# The sync file (`suppa-vault.json`)

BrowserCraft for Windows (Settings → Passwords → *Sync and share with Dropbox or Google Drive*) and AndroidCraft keep passwords, addresses, cards, PayPal accounts and the saved tabs (bookmarks) in one shared file. This page describes that file, so other apps (AndroidCraft) can read and write it the same way. The code is in [`src/sync.rs`](../src/sync.rs), [`src/vault.rs`](../src/vault.rs) and [`src/bookmark_sync.rs`](../src/bookmark_sync.rs).

## Where

- Dropbox: `<Dropbox>\Apps\BrowserCraft\suppa-vault.json`
- Google Drive: `<Google Drive>\My Drive\BrowserCraft\suppa-vault.json`
- or `suppa-vault.json` in a folder you choose.

BrowserCraft only writes the file. The Dropbox or Google Drive app uploads it.

## Encryption

The file is JSON:

```json
{ "suppa": "vault", "v": 1, "kdf": "pbkdf2-sha256", "rounds": 310000,
  "salt": "<base64, 16 bytes>", "nonce": "<base64, 12 bytes>", "data": "<base64>" }
```

- key = PBKDF2-HMAC-SHA256(passphrase as UTF-8, salt, rounds, 32 bytes)
- `data` = AES-256-GCM(key, nonce, plain text) followed by the 16-byte tag, with no additional data.
- Each write uses a new nonce. The salt stays the same for the life of the file.

## The plain text

The decrypted text is one JSON object with one list per kind:

```json
{ "logins": [...], "addresses": [...], "cards": [...], "paypal": [...], "bookmarks": [...] }
```

Every entry is an object with:

- `"id"` (string, required);
- `"t"`: when it was last changed, in ms since 1970;
- `"del": true` if it was deleted. Deleted entries keep only `id`, `del` and `t`, so the deletion reaches the other devices.

**Merging:** an app reads the file, merges each list per `id` (the entry with the larger `t` wins; an id it doesn't know yet is added), and writes the result back.

**Unknown data:** keep lists you don't know as they are. Keep unknown fields of an entry too. BrowserCraft keeps unknown lists. If an app drops the `bookmarks` list, nothing is lost: each BrowserCraft PC writes its own copy back at its next sync.

### logins
- `origin`: `https://example.com`
- `user`
- `password`
- `generated` (bool)
- id: `<origin>\u0001<user>`

### addresses
- `label`, `name`, `company`, `street1`, `street2`, `city`, `region`, `zip`, `country`, `phone`, `email`

### cards
- `label`, `name`, `number` (digits only), `exp`
- The security code (CVC) is never stored.

### paypal
- `email`, `name`

### bookmarks (the saved tabs bar)

Each link and each folder is one entry:

```json
{ "id": "L\u0001Work\u0001https://example.com/", "t": 1765800000000, "kind": "link",
  "title": "Example", "url": "https://example.com/", "icon": "https://example.com/favicon.ico",
  "folder": "Work", "pos": 2.5 }
{ "id": "F\u0001Work", "t": 1765800000000, "kind": "folder", "title": "Work", "pos": 1 }
```

**Fields:**
- `kind`: `"link"` or `"folder"`.
- `folder`: the `title` of the folder the link is in, or `""` if the link is on the bar itself. Folders are always on the bar, have a name, and can't contain other folders. A link whose folder has no entry, or only a deleted one, is moved onto the bar.
- `pos`: a number. On the bar, and inside each folder, items are shown smallest `pos` first. Equal `pos`: folders first, then by title (folders) or by folder and address (links).
- `icon`: an `http(s)` address of the site's icon, or `""`.

**Identity:** an item is known by what it is and where it is:
- a folder by its title;
- a link by its folder and address.
The same site saved on two devices is therefore one entry.

**Ids:**
- BrowserCraft makes ids as `F\u0001<title>` for folders and `L\u0001<folder>\u0001<url>` for links.
- Entries made elsewhere can have any id. BrowserCraft keeps it.
- If two entries describe the same item, the newer one is kept and the other is deleted.

**Changes:**
- Renaming a folder, or moving a link into another folder, deletes the old entries and adds new ones.
- Moving an item gives only that item a new `pos`, between its neighbours, so a move on one device doesn't overwrite changes made on another.

**Finding what changed on a device:** compare the bar with how it looked after that device's last sync, not with the file. Items that other devices added since then are not on the bar yet. They are not deletions.
