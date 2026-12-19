# Search

Type words in the search bar to find files and folders by name. With content search turned on, ZuluDrive also finds words inside documents, PDFs, spreadsheets, presentations and text files, and shows the matching text under each result.

Words of three letters or more use the search index. Shorter words match any part of a name.

## Filters

Add filters to the search, such as `report type:pdf modified:>2024-01-01`.

| Filter | Example | Finds |
| --- | --- | --- |
| `type:` | `type:pdf`, `type:image,video`, `type:folder` | Files of a kind, or only files or folders |
| `ext:` | `ext:md,txt` | Files with these extensions |
| `size:` | `size:>10mb`, `size:<500kb` | Files larger or smaller than a size |
| `larger:`, `smaller:` | `larger:1gb` | The same, as words |
| `modified:` | `modified:today`, `modified:>2024-01-01` | Changed in a time range |
| `created:` | `created:week` | Added in a time range |
| `opened:` | `opened:month` | Opened by you in a time range |
| `on:`, `before:`, `after:` | `before:2024-06-01` | Changed on, before or after a day |
| `is:`, `has:` | `is:starred`, `is:shared`, `is:trashed`, `has:versions` | Starred, shared, trashed or with old versions |
| `tag:` | `tag:taxes` | Items with a tag |
| `in:` | `in:"Work projects"` | Items inside a folder |
| `owner:` | `owner:me`, `owner:anyone` | Only your items, or everything you can see |
| `doc:` | `doc:"quarterly budget"` | Words inside files only |
| `sort:` | `sort:name`, `sort:size`, `sort:modified` | Order of results |
| `-word` | `report -draft` | Leave out names with a word |

## Kinds for `type:`

`document`, `spreadsheet`, `presentation`, `drawing`, `pdf`, `image`, `video`, `audio`, `archive`, `code`, `text`, plus `file` and `folder`. Plural forms such as `images` and short forms such as `doc` work too.

## Sizes and dates

- Sizes: `b`, `kb`, `mb`, `gb`, `tb`
- Relative dates: `today`, `yesterday`, `week`, `month`, `year`, or an age such as `12h`, `3d`, `2w`, `6mo`, `1y`
- Exact days: `2024-06-01`, with `>` or `<` for after or before

## Saved searches

Save a search to run it again later. Recent searches are kept too.

## Rebuilding the index

If search results look out of date, rebuild the index in the admin panel under Maintenance, or run:

```sh
zuludrive rebuild-search-index
```
