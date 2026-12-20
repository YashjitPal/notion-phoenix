"""Exercise the browser callback locally. The Notion exchange is a test double."""
import hashlib
import http.client
import json
import threading
import unittest
import urllib.parse as url
from unittest.mock import patch

import oauth_broker as broker


class Login(unittest.TestCase):
    def test_handoff(self):
        broker.CLIENT = "test-client"
        broker.CALLBACK = "https://example.org/callback"
        server = broker.ThreadingHTTPServer(("127.0.0.1", 0), broker.Broker)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        self.addCleanup(server.server_close)
        self.addCleanup(server.shutdown)

        def request(path, cookie="", payload=None):
            con = http.client.HTTPConnection(*server.server_address, timeout=3)
            try:
                con.request("GET" if payload is None else "POST", path,
                            None if payload is None else json.dumps(payload),
                            {"Cookie": cookie, "Content-Type": "application/json"})
                r = con.getresponse()
                return r.status, r.headers, json.loads(r.read())
            finally:
                con.close()

        verifier = "a" * 64
        challenge = hashlib.sha256(verifier.encode()).hexdigest()
        start = f"/start?challenge={challenge}&port=56872"
        status, headers, _ = request(start)
        self.assertEqual(status, 302)
        auth = url.urlsplit(headers["Location"])
        self.assertEqual(auth.netloc, "api.notion.com")
        state = url.parse_qs(auth.query)["state"][0]
        cookie = headers["Set-Cookie"].split(";")[0]
        callback = f"/callback?state={state}&code=test-code"
        self.assertEqual(request(callback)[0], 400)
        status, headers, _ = request(callback, cookie)
        self.assertEqual(status, 302)
        dest = url.urlsplit(headers["Location"])
        self.assertEqual(dest.netloc, "127.0.0.1:56872")
        self.assertNotIn("test-code", dest.query)
        ticket = url.parse_qs(dest.query)["ticket"][0]
        self.assertEqual(request(callback, cookie)[0], 400)
        with patch.object(broker, "exchange", return_value="test-result") as exchange:
            data = {"ticket": ticket, "verifier": "b" * 64}
            self.assertEqual(request("/finish", payload=data)[0], 403)
            data["verifier"] = verifier
            status, _, body = request("/finish", payload=data)
            self.assertEqual((status, body), (200, {"access_token": "test-result"}))
            self.assertEqual(request("/finish", payload=data)[0], 403)
            exchange.assert_called_once_with("test-code")


if __name__ == "__main__":
    unittest.main()
