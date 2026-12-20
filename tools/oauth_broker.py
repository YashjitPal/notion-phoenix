"""Optional server-side OAuth broker sample for a shared integration.

The desktop app's personal sign-in flow uses a local loopback callback and does
not call this service. A distributed app that shares one OAuth client secret
needs a trusted server-side exchange instead. Run behind an HTTPS reverse proxy.
One process, short-lived in-memory requests, no database or access logs.
"""
import base64
import hashlib
import json
import os
import re
import secrets
import threading
import time
import urllib.parse as url
import urllib.request as http
from http.cookies import SimpleCookie
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

HEX = re.compile(r"[0-9a-f]{64}")
pending = {}
tickets = {}
lock = threading.Lock()
COOKIE = "__Host-nori-state"


class NoRedirect(http.HTTPRedirectHandler):
    def redirect_request(self, *args):
        return None


def exchange(code):
    basic = base64.b64encode(f"{CLIENT}:{SECRET}".encode()).decode()
    req = http.Request("https://api.notion.com/v1/oauth/token",
                       json.dumps({"grant_type": "authorization_code",
                                   "code": code, "redirect_uri": CALLBACK}).encode(),
                       {"Authorization": "Basic " + basic, "Content-Type": "application/json",
                        "Notion-Version": "2026-12-01"})
    with http.build_opener(NoRedirect()).open(req, timeout=20) as response:
        return json.loads(response.read(65536))["access_token"]


def expire():
    for table in (pending, tickets):
        for key, value in list(table.items()):
            if value[0] <= time.monotonic():
                del table[key]


class Broker(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass  # The request target may include a temporary OAuth code.

    def reply(self, status, payload=None, location=None, cookie=None):
        self.send_response(status)
        self.send_header("Cache-Control", "no-store")
        self.send_header("Referrer-Policy", "no-referrer")
        self.send_header("Content-Type", "application/json")
        if location:
            self.send_header("Location", location)
        if cookie:
            self.send_header("Set-Cookie", cookie)
        self.end_headers()
        self.wfile.write(json.dumps(payload or {}).encode())

    def do_GET(self):
        path = url.urlsplit(self.path)
        params = dict(url.parse_qsl(path.query))
        with lock:
            expire()
            if path.path == "/start":
                challenge, port = params.get("challenge", ""), params.get("port", "")
                if not HEX.fullmatch(challenge) or not re.fullmatch(r"[0-9]{4,5}", port) or not 1024 <= int(port) <= 65535:
                    return self.reply(400)
                if len(pending) + len(tickets) >= 1024:
                    return self.reply(429)
                state = secrets.token_hex(32)
                pending[state] = (time.monotonic() + 180, challenge, port)
                dest = "https://api.notion.com/v1/oauth/authorize?" + url.urlencode(
                    dict(owner="user", client_id=CLIENT, redirect_uri=CALLBACK,
                         response_type="code", state=state))
                cookie = f"{COOKIE}={state}; Secure; HttpOnly; Path=/; SameSite=Lax; Max-Age=180"
                return self.reply(302, location=dest, cookie=cookie)
            if path.path == "/callback":
                state = params.get("state", "")
                cookie = SimpleCookie(self.headers.get("Cookie", "")).get(COOKIE)
                if not cookie or state != cookie.value or state not in pending:
                    return self.reply(400)
                _, challenge, port = pending.pop(state)
                if not params.get("code"):
                    return self.reply(403, {"error": "Notion sign-in was cancelled."})
                ticket = secrets.token_hex(32)
                tickets[ticket] = (time.monotonic() + 45, challenge, params["code"])
                dest = f"http://127.0.0.1:{port}/nori?ticket={ticket}"
                return self.reply(302, location=dest)
        self.reply(404)

    def do_POST(self):
        if self.path != "/finish" or self.headers.get_content_type() != "application/json":
            return self.reply(400)
        try:
            length = int(self.headers["Content-Length"])
            if not 0 < length <= 2048:
                return self.reply(400)
            data = json.loads(self.rfile.read(length))
            ticket, verifier = data["ticket"], data["verifier"]
            if not HEX.fullmatch(ticket) or not HEX.fullmatch(verifier):
                return self.reply(400)
        except (KeyError, TypeError, ValueError):
            return self.reply(400)
        with lock:
            expire()
            if ticket not in tickets or not secrets.compare_digest(
                    tickets[ticket][1], hashlib.sha256(verifier.encode()).hexdigest()):
                return self.reply(403)
            _, _, code = tickets.pop(ticket)
        try:
            token = exchange(code)
        except Exception:
            return self.reply(502)
        self.reply(200, {"access_token": token})


if __name__ == "__main__":
    CLIENT = os.environ["NOTION_CLIENT_ID"]
    SECRET = os.environ["NOTION_CLIENT_SECRET"]
    origin = os.environ["NORI_OAUTH_ORIGIN"].rstrip("/")
    if not re.fullmatch(r"https://[A-Za-z0-9.-]+(:[0-9]+)?", origin):
        raise SystemExit("NORI_OAUTH_ORIGIN must be a bare HTTPS origin.")
    CALLBACK = origin + "/callback"
    ThreadingHTTPServer(("127.0.0.1", 8787), Broker).serve_forever()
