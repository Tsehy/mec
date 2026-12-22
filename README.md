# Mahjong Elo Calculator by Tsehy

This CLI tool is for tracking our regular mahjong game nights based on an ELO system.
To calculate the ranking of a four player game the software generates and evaluates six simultaneous 1v1 games.

## Features/Commands

- Create or Init Season
- App player to a season
- Add game to a season
- Display quick information
- Export summary to JSON (For [carl.gg](https://carl.gg) discord embed)
- Show command history
- Undo and redo commands

## New folder structure (0.2.0)

The idea is to work similarly like git, the current folder is a "Season" if the necessary files are present (`season.json` and `history.json`).

```
root/
├── Season1/ (Working directory)
│   ├── season.json (Old: Season1.json)
│   └── history.json (Old: .mec/Season1/history + state)
└── Season2/
    ├── season.json (Old: Season2.json)
    └── history.json (Old: .mec/Season2/history + state)
```

season_name.json
```json
{
  "date":"1997-07-07",
  "start_elo":1500,
  "players": [
    {"name":"Player1","elo":1530},
    {"name":"Player2","elo":1510},
    {"name":"Player3","elo":1490},
    {"name":"Player4","elo":1470}
  ],
  "games":[
    {
      "date":"2026-12-21",
      "players":[
        {"name":"Player1","elo_before":1500,"elo_after":1530},
        {"name":"Player2","elo_before":1500,"elo_after":1510},
        {"name":"Player3","elo_before":1500,"elo_after":1490},
        {"name":"Player4","elo_before":1500,"elo_after":1470}
      ]
    }
  ]
}
```

history.json
```json
{
  "state":5,
  "events":[
    "Init",
    "PlayerCreated Player1",
    "PlayerCreated Player2",
    "PlayerCreated Player3",
    "PlayerCreated Player4",
    "GameCreated 2026-12-21 Player1 Player2 Player3 Player4"
  ]
}
```
