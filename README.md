# Mahjong Elo Calculator by Tsehy

This CLI tool is for tracking our regular mahjong game nights based on an ELO system.
To calculate the ranking of a four player game the software generates and evaluates six simultaneous 1v1 games.

## Features/Commands

- Init Season
- App player to a season
- Add game to a season
- Display quick information
- Export summary to JSON (For [carl.gg](https://carl.gg) discord embed)
- Undo and redo commands

## Old folder structure (0.1.0)

```
root/ (Working directory)
├── .mec/
│   ├── Season1/
│   │   ├── history
│   │   └── state
│   └── Season2/
│       ├── history
│       └── state
├── Season1.json
└── Season2.json
```

season_name.json (unchanged)
```json
{
  "name": "season_name",
  "date": "1997-07-07",
  "start_elo": 1500,
  "players": [
    { "name": "Player1", "elo": 1500 },
    { "name": "Player2", "elo": 1500 },
    { "name": "Player3", "elo": 1500 },
    { "name": "Player4", "elo": 1500 }
  ],
  "games": [
    {
      "date": "1997-07-08"
      "players": [
        { "name": "Player1", "elo_before": 1500, "elo_after": 1500 },
        { "name": "Player1", "elo_before": 1500, "elo_after": 1500 },
        { "name": "Player1", "elo_before": 1500, "elo_after": 1500 },
        { "name": "Player1", "elo_before": 1500, "elo_after": 1500 }
      ]
    }
  ]
}
```

## New folder structure (0.2.0)

The idea is to work similarly like git, the current folder is a "Season" if the necessary files are present (`season.json` and `history.json`).

Note: Maybe there should be a single file, used for checking?

```
root/
├── Season1/ (Working directory)
│   ├── season.json (Old: Season1.json)
│   └── history.json (Old: .mec/Season1/history + state)
└── Season2/
    ├── season.json (Old: Season2.json)
    └── history.json (Old: .mec/Season2/history + state)
```

history.json
```json
{
  "state": 1,
  "events": [
    "Event0",
    "Event1",
    "Event2"
  ]
}
```

## ToDo list

- `new` command: create a folder with the season's name, and all the necessary files
- `history` command: display current season's history, like `git log`
