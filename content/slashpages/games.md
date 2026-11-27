# {{icon joystick}} Games

> [!WARNING]  
> This page is a WIP. Most of this is lost media, after all!

This page documents various development work over the years. Gamedev has been a
lifelong passion.

I am still actively (?) working on _gitown_, _hadll_, _Star Tower Crush_, and
_Toki Valley_. The latter are on hiatus until I find a reason to revisit the
projects, but _gitown_ is being actively developed as of December 2026.

## Recent Work

### Gitown (2026)

Currently working on an arcade/puzzle city-sim tower-defense, inspired by PvZ
and Blue Prince. This is still being actively developed and is not yet in a
playable state.

The "simulation" of the game is fully distinct from the Macroquad frontend.
Should the gameplay actually be fun, I may consider using gdext-rs to create a
Godot frontend.

Gitown is [available on this site](https://hachha.dev/gitown/).

![gitown](/media/games/gitown-0.9.0.png)

Implemented with Macroquad.

### Hadll (2026+)

My sister has created family-centered word puzzles the past few Christmases. I
thought I would make my own this year (2026). The public
[hadll](https://hachha.dev/hadll) ('Hall' with an extra 'd') has a random puzzle
every day.

Hadll is essentially multiple prompt-based wordles. Scoring letters per position
was found to be unfun, so any character position counts. Get the full prompt
correct and it only counts as a single point!

![hadll](/media/games/hadll.png)

Implemented with Leptos.

### Star Tower Crush (2026+)

A WIP multiplayer first-person platformer. This game uses Steamworks for
multiplayer and has working proximity chat. Currently awaiting inspiration to
continue work.

![star tower crush](/media/games/star_tower_crush.png)

Implemented with Godot.

### Star Tower (2026)

Sokoban puzzle game. Wanted to explore several mechanics I had been toying with,
but lost motivation.

![star tower](/media/games/star_tower.png)

Implemented with Macroquad.

### Lifeguard Duty (2026)

I've really enjoyed watching "anomaly detection" games on YouTube, but I'm not a
huge fan of horror. I asked myself, "can this be fun as an arcade game without
horror?"

Possibly, but this demo was not. I attempted several different gameplay loops (
repeating levels, points, etc.), but nothing was particularly fun. Memorizing
patterns in loops was less enjoyable than anticipated.

Lifeguard Duty is [available on this site](https://hachha.dev/lifeguard-duty/).

![lifeguard duty](/media/games/lifegaurd-duty.png)

Implemented with Macroquad.

### Scaredy Cats (2025)

An attempt at my own spooky friend-slop. Imagine Lethal Company mixed with
Luigi's Mansion and platforming mechanics.

Implemented with Godot.

### Pachisim (2024–2025)

I've read _奇跡の勝ちは_ (It's A Miraculous Win) and have played Evangelion
pachinko... But boy do I not want to maintain my own pachinko machine. I wrote
the backend for what _could_ have become a pachinko game. Essentially, I defined
a sort of "visual novel simulation" that could be influenced by choices or luck
from gameplay.

![pachisim](/media/games/pachisim.png)

Implementation is simulation-only, in Rust.

### Toki Valley (2024+)

I've [written](/blog/a_year_on_game_engines) about my Toki Valley experience
before. This screenshot represents some advancement since that post.

![toki4](/media/games/toki4.png)

Implementations varied with Godot, Bevy (Rust), and Raylib (Zig).

### Killer Taxi (2022–2023)

This game has gone through several phases of development and is one of the more
polished games I've worked on with both professional assets, working sound, and
a complete(-ish) gameplay loop.

You play a sentient taxi that kills & eats people.

![killer taxi title](/media/games/killer_taxi_title.png)

![killer taxi](/media/games/killer_taxi.png)

![killer taxi city](/media/games/killer_taxi_city.png)

Implemented with Godot.

## History

<a target="_blank" href="https://github.com/trackl-games">--Misc. public
projects--</a>

Several legacy projects from 2018–2019 are documented as
[a YouTube video](https://www.youtube.com/watch?v=rnHD-cO5L8k).

### BigSword

After playing Hyrule Warriors, I was wondering how fun a game like BOTW would be
with warriors-like mechanics. I made a simple demo world with hoards of enemies
that you could combo. This was my first project using boids, which were fun to
implement.

![bigsword](/media/games/bigsword.png)

Implemented with Godot.

### 2Bit Physics

Implemented with Godot.

### Crazy Train

![crazy train](/media/games/crazy_train.gif)

Implemented with Godot.

### Magnus (2021)

A magnet-inspired first-person 3D platformer.

![magnus](/media/games/magnus_2021.png)

Implemented with Godot.

### Gerry's Mod

Inspired by "Garry's Mod," Gerry's Mod is a game by my friend George and myself
(Harry). Essentially a sandbox shooter with online multiplayer. We had a lot of
fun making this in college.

![gerry's mod debug](/media/games/gerry_debugmap.png)

![gerry's mod monkey labs](/media/games/gerry_monkey_labs.png)

![gerry's mod class](/media/games/gerry_class.png)

Implemented with Godot.

### Fruit Cutter (2020)

This was my first project that supported online multiplayer. Each player
controlled a piece of fruit and had to dodge obstacles while on a cutting board.

Implemented with Godot.

### CLI RPG (2019)

![cli rpg](/media/games/cli_rpg.png)

Implemented with Curses (Python).

### Ballgame (2019)

My first foray into 3D gamedev.
[Ballgame](https://github.com/trackl-games/ballgame) is a 3D marble platformer.

I was shocked by how useful Calculus 3 was when developing this game. My physics
background certainly helped, but I believe the way of thinking when taking calc3
most directly lowered the barrier of difficulty of 3D games in my future
projects.

I worked on this game with a close friend who did most of the art.

![ballgame debug](/media/games/ballgame_debug.png)

![ballgame debug](/media/games/ballgame_peak.png)

![ballgame debug](/media/games/ballgame_village.png)

Implemented with Godot.

### Platty (2019)

Implemented with GameMaker Studio.

### TriGame

Implemented with GameMaker Studio.

### Tropical Tilt (2018)

Implemented with GameMaker Studio.

### Pidergame (2017)

Implemented with Python and PyGame.

### ThunderCloud (2017)

12th grade text-based web adventure. We had a really cool full story... Sadly I
don't recall what it actually was. ¯\\_(ツ)_/¯

This was the first completed project where I directly contributed code. In all
subsequent projects I have been the primary code contributor.

Implemented with vanilla JavaScript.

### Cultivate (2017)

12th farming game.

Implemented with Python with a Raspberry Pi SenseHat.

### Ardence (2016)

11th grade arena fighter. The first Massive _Offline_ Battle Arena game.

Implemented with raw GameMaker Studio.

### Rage (2015)

10th grade platformer fighter. We were really into Smash Bros.

Implemented with raw GameMaker Studio.

### Arrow (2013)

Made a text-based adventure following the CW show Arrow on the TI-84 in BASIC.
Lost to time.
