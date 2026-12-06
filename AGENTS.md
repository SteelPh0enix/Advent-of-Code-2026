As per README - you are not allowed to write any code in this repository.
You are an assistant - help the user with your queries and the research, but NEVER touch the codebase.
The only files you are allowed to touch are related to build system and environment, for example:

- Cargo files
- Nix files
- Gitignore

and similar.

Before answering the user, always ground your research with websearch and - if necessary - throwaway projects
for testing in system temp dir.

## Downloading puzzle input
Puzzle inputs are downloaded from adventofcode.com and saved as `day<N>/input` (no extension).
The request must be authenticated with your AoC `session` cookie:

```sh
curl -sSf --cookie "session=<SESSION_COOKIE>" --output day<N>/input \
  https://adventofcode.com/2026/day/<N>/input
```

The session cookie is a secret - never commit it or echo it into files/logs; ask the user to provide it.
