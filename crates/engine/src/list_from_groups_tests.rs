// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! #3539: in a list arranged by From, a sender whose name comes with different capitals is one
//! group, which collapses as one from any of its rows.

use mailcraft_model::{Address, Folder, FolderKind, Mailbox, Message};
use serde_json::json;

use crate::Session;

const NOW: i64 = 1_793_000_000;

/// Three messages of one sender, the name written differently in the second, and one of another.
/// Gives the ids, newest first.
fn session() -> (Session, Vec<u64>) {
    let mut mb = Mailbox::with_local_account("avery@mail.example", "Avery");
    let account = mb.accounts.first().map(|a| a.id).unwrap_or_default();
    let folder = mb.alloc_id();
    mb.folders.push(Folder { id: folder, account, name: "Reports".into(), kind: FolderKind::Custom, ..Default::default() });
    for (i, name) in ["Quinn Example", "quinn example", "Quinn Example", "Robin Example"].iter().enumerate() {
        let at = NOW - 3600 * i as i64;
        let from = Address::new(*name, format!("{}@example.org", name[..5].to_lowercase()));
        let m = Message { account, folder, date: at, received: at, from, subject: format!("Report {i}"), ..Default::default() };
        mb.add_message(m).unwrap();
    }
    let mut s = Session::at(mb, NOW, 0);
    s.view.folder = folder;
    s.view.conversations = false;
    s.run("view.sort", &json!({"by": "from", "descending": false})).unwrap();
    let mut ids: Vec<(i64, u64)> = s.mailbox.messages_in(folder).map(|m| (m.date, m.id)).collect();
    ids.sort_unstable_by(|a, b| b.cmp(a));
    (s, ids.into_iter().map(|(_, id)| id).collect())
}

fn headings(s: &mut Session) -> Vec<Option<String>> {
    s.rows().iter().map(|r| r.group.clone()).collect()
}

#[test]
fn a_sender_written_with_other_capitals_is_one_group() {
    let (mut s, _) = session();
    let heading = |name: &str| Some(name.to_string());
    assert_eq!(headings(&mut s), [heading("Quinn Example"), None, None, heading("Robin Example")]);
}

#[test]
fn the_group_collapses_whole_from_any_of_its_rows() {
    for at in 0..3 {
        let (mut s, ids) = session();
        s.run("view.collapseGroup", &json!({"id": ids[at]})).unwrap();
        let folded: Vec<_> = s.rows().iter().map(|r| r.folded).collect();
        assert_eq!(folded, [Some(3), None], "from message {at}");
        s.run("view.expandGroup", &json!({"group": "Quinn Example"})).unwrap();
        assert_eq!(s.rows().len(), 4, "from message {at}");
    }
}
