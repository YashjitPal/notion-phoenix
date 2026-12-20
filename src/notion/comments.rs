//! Explicitly shared discussions are separate from Nori's private annotations.
//! Never send local thread text or replay a POST after an ambiguous response.
use super::*;
use serde_json::json;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Comment {
    pub id: String,
    pub discussion: String,
    pub author: String,
    pub created: String,
    pub body: String,
    pub attachments: usize,
    pub edited: bool,
}

#[derive(Clone, PartialEq)]
pub struct Target {
    pub page: String,
    pub id: String,
    bot: String,
}

impl Link {
    pub fn comment_target(&self, key: Option<BlockId>) -> Result<Target> {
        ensure!(
            self.database.is_none(),
            "Open a database row to see its comments."
        );
        let id = if let Some(key) = key {
            self.keys
                .iter()
                .find_map(|(id, k)| (*k == key && !id.is_empty()).then_some(id))
                .context("Send this block to Notion first.")?
        } else {
            &self.remote
        };
        Ok(Target {
            page: api::id(&self.remote)?,
            id: api::id(id)?,
            bot: self.bot.clone(),
        })
    }

    pub fn includes(&self, target: &Target) -> bool {
        self.remote == target.page
            && self.bot == target.bot
            && self.database.is_none()
            && (target.id == self.remote || self.keys.contains_key(&target.id))
    }
}

impl Target {
    pub fn is_page(&self) -> bool {
        self.page == self.id
    }

    fn parse(&self, v: &Value) -> Result<Comment> {
        ensure!(v["object"] == "comment", "Unexpected comment response.");
        let kind = v["parent"]["type"]
            .as_str()
            .context("Missing discussion parent.")?;
        ensure!(
            matches!(kind, "page_id" | "block_id")
                && api::id(v["parent"][kind].as_str().unwrap_or_default())? == self.id,
            "Unexpected discussion parent."
        );
        let text = v["rich_text"]
            .as_array()
            .context("Incomplete Notion comment.")?
            .iter()
            .map(|part| {
                part["plain_text"]
                    .as_str()
                    .or_else(|| part["text"]["content"].as_str())
                    .context("Incomplete comment text.")
            })
            .collect::<Result<String>>()?;
        Ok(Comment {
            id: api::id(v["id"].as_str().unwrap_or_default())?,
            discussion: api::id(v["discussion_id"].as_str().unwrap_or_default())?,
            author: v["display_name"]["resolved_name"]
                .as_str()
                .or_else(|| v["created_by"]["name"].as_str())
                .filter(|name| !name.trim().is_empty())
                .unwrap_or("Notion user")
                .to_string(),
            created: v["created_time"].as_str().unwrap_or_default().to_owned(),
            body: text,
            attachments: v["attachments"].as_array().map_or(0, Vec::len),
            edited: v["last_edited_time"].is_string() && v["last_edited_time"] != v["created_time"],
        })
    }

    pub fn read(&self, token: String, bot: String) -> Result<Vec<Comment>> {
        ensure!(
            bot == self.bot,
            "Reconnect to the original Notion account to read comments."
        );
        self.read_with(&mut api::Notion::connect(token)?)
    }

    fn read_with(&self, client: &mut impl Api) -> Result<Vec<Comment>> {
        let base = format!("comments?block_id={}&page_size=100", self.id);
        let mut path = base.clone();
        let mut result = vec![];
        let mut cursors = HashSet::new();
        let mut seen = HashSet::new();
        loop {
            let list = client.get(&path)?;
            for item in list["results"]
                .as_array()
                .context("Missing discussion list.")?
            {
                let c = self.parse(item)?;
                if seen.insert(c.id.clone()) {
                    result.push(c);
                }
            }
            ensure!(
                result.len() <= 10000,
                "Too many comments for this discussion."
            );
            if !list["has_more"]
                .as_bool()
                .context("Missing comment pagination.")?
            {
                return Ok(result);
            }
            let next = list["next_cursor"]
                .as_str()
                .context("Missing comment cursor.")?;
            ensure!(
                !next.is_empty() && cursors.insert(next.to_owned()) && cursors.len() <= 150,
                "Invalid comment pagination."
            );
            path = format!(
                "{base}&start_cursor={}",
                url::form_urlencoded::byte_serialize(next.as_bytes()).collect::<String>()
            );
        }
    }

    pub fn post(
        &self,
        token: String,
        bot: String,
        reply: Option<String>,
        body: String,
    ) -> Result<Comment> {
        ensure!(
            bot == self.bot,
            "Reconnect to the original Notion account before posting."
        );
        self.post_with(&mut api::Notion::connect(token)?, reply.as_deref(), &body)
    }

    fn post_with(&self, client: &mut impl Api, reply: Option<&str>, body: &str) -> Result<Comment> {
        let body = body.trim();
        ensure!(!body.is_empty(), "Enter a comment.");
        let mut patch = json!({"rich_text":blocks::plain(body)?});
        let reply = reply.map(api::id).transpose()?;
        if let Some(thread) = &reply {
            ensure!(
                self.read_with(client)?
                    .iter()
                    .any(|c| &c.discussion == thread),
                "This discussion has closed. Refresh to see active comments."
            );
            patch["discussion_id"] = json!(thread);
        } else if self.is_page() {
            patch["parent"] = json!({"page_id":self.page});
        } else {
            patch["parent"] = json!({"block_id":self.id});
        }
        api::validate_size(&patch)?;
        let result = client
            .request("comments", Some(&patch))
            .context("Post unconfirmed. Refresh before posting again.")?;
        let saved = self
            .parse(&result)
            .context("Post unconfirmed. Refresh before posting again.")?;
        ensure!(
            reply.is_none_or(|thread| thread == saved.discussion),
            "Unexpected reply. Refresh before posting again."
        );
        Ok(saved)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn page_comment_target_requires_the_original_connection() {
        let mut link: Link = serde_json::from_value(json!({
            "remote":"11111111111111111111111111111111", "bot":"first", "automatic":false,
            "synced":0, "baseline":"", "keys":{}, "originals":{}
        }))
        .unwrap();
        let target = link.comment_target(None).unwrap();
        assert!(link.includes(&target));
        link.bot = "second".into();
        assert!(!link.includes(&target));
        assert!(
            target
                .post(String::new(), link.bot, None, "hello".into())
                .is_err()
        );
    }

    use super::*;
    const PAGE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const BLOCK: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const THREAD: &str = "cccccccccccccccccccccccccccccccc";
    const FIRST: &str = "dddddddddddddddddddddddddddddddd";
    const SECOND: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
    struct Comments {
        target: Target,
        writes: Vec<Value>,
        lost: bool,
    }
    impl Comments {
        fn new(id: &str) -> Self {
            Self {
                target: Target {
                    page: PAGE.into(),
                    id: id.into(),
                    bot: "bot".into(),
                },
                writes: vec![],
                lost: false,
            }
        }
        fn item(&self, id: &str, text: &str) -> Value {
            let parent = if self.target.is_page() {
                "page_id"
            } else {
                "block_id"
            };
            json!({"object":"comment","id":id,"discussion_id":THREAD,"parent":{"type":parent,(parent):self.target.id},
                "display_name":{"resolved_name":"Morgan"},"rich_text":[{"plain_text":text}],
                "attachments":[{"file":{"url":"https://example.org/private"}}]})
        }
    }
    impl Api for Comments {
        fn request(&mut self, path: &str, body: Option<&Value>) -> Result<Value> {
            if let Some(patch) = body {
                assert_eq!(path, "comments");
                self.writes.push(patch.clone());
                ensure!(!self.lost, "lost response");
                return Ok(self.item(
                    SECOND,
                    patch["rich_text"][0]["text"]["content"].as_str().unwrap(),
                ));
            }
            let base = format!("comments?block_id={}&page_size=100", self.target.id);
            Ok(if path == base {
                json!({"results":[self.item(FIRST,"Let's go")],"has_more":true,"next_cursor":"3/4"})
            } else {
                assert_eq!(path, format!("{base}&start_cursor=3%2F4"));
                json!({"results":[self.item(FIRST,"Let's go"),self.item(SECOND,"OK")],"has_more":false})
            })
        }
    }
    #[test]
    fn deduplicates_unresolved_comments_and_omits_attachment_urls() -> Result<()> {
        let mut c = Comments::new(PAGE);
        let t = c.target.clone();
        let entries = t.read_with(&mut c)?;
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].author, "Morgan");
        assert_eq!(entries[0].attachments, 1);
        assert!(!serde_json::to_string(&entries)?.contains("private"));
        assert!(t.parse(&Comments::new(BLOCK).item(FIRST, "other")).is_err());
        assert!(t.read(String::new(), "different".into()).is_err());
        Ok(())
    }
    #[test]
    fn page_block_and_discussion_have_distinct_targets() -> Result<()> {
        for id in [PAGE, BLOCK] {
            let mut c = Comments::new(id);
            let t = c.target.clone();
            assert!(t.post_with(&mut c, None, "   ").is_err());
            t.post_with(&mut c, None, " Hello ")?;
            assert_eq!(
                c.writes[0]["parent"],
                if id == PAGE {
                    json!({"page_id":PAGE})
                } else {
                    json!({"block_id":BLOCK})
                }
            );
            assert_eq!(c.writes[0]["rich_text"][0]["text"]["content"], "Hello");
            assert!(t.post_with(&mut c, Some(FIRST), "unknown thread").is_err());
            t.post_with(&mut c, Some(THREAD), "reply")?;
            assert_eq!(c.writes[1]["discussion_id"], THREAD);
            assert!(c.writes[1].get("parent").is_none());
            c.lost = true;
            assert!(t.post_with(&mut c, None, "once").is_err());
            assert_eq!(c.writes.len(), 3);
        }
        Ok(())
    }
}
