# bm — Directory bookmarks for your terminal

`bm` is a CLI tool to bookmark directories and quickly recall them
by name. Bookmarks persist as JSON at `$XDG_DATA_HOME/bm/bm.json`.

## Usage

```text
bm new <name>    Create a bookmark for the current directory
bm delete <name> Delete a bookmark by name
bm list          List all bookmarks (tab-separated name and path)
```

### Examples

```sh
$ cd ~/code/my-project
$ bm new myproj

$ cd /
$ bm list
myproj  /Users/you/code/my-project

$ bm delete myproj
```

## Install

```sh
cargo install --path .
```

## Run tests

```sh
cargo test
```
