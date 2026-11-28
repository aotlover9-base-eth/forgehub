# ForgeHub

**Save a command once. Run it anywhere. Safely.**

You know that long, painful command you spent an hour getting right? ForgeHub keeps it for you, checks it for leaked passwords, and lets you run it again on any computer, in one step.

*Built by Team "Tactic" for the Codeverse Hackathon, Round 1: Aashi Jain, Nikhil Gupta and Naeva.*

---

## What is it?

Think of ForgeHub as a **recipe book for your computer commands**.

- You write a command (or a few steps) once and give it a name.
- ForgeHub saves it.
- Later, you type the name and it runs. On your laptop, your work machine, or a teammate's.

No more digging through old terminal history. No more "where did I paste that command?"

---

## Why would I want it?

| The everyday headache | What ForgeHub does |
|---|---|
| You can't remember that long command from last month | You saved it with a name. Just type the name. |
| You switched computers and lost everything | Your saved commands travel with you. |
| You almost pasted a password or secret key into your notes | ForgeHub spots it and **refuses to save it**. |
| Someone shared a command and you're not sure it's safe | ForgeHub shows you exactly what it will do **before** it runs. |
| That shared command quietly changed since last time | ForgeHub notices and **stops**, so nothing sneaky runs. |
| You want to share useful commands with your team | Put them on your own private server. Free. |

---

## How it feels to use

**1. Save a command (nothing runs while you save)**

```
$ fg record prod-check
Step 1> docker compose ps
Step 2> df -h
Step 3>            (press Enter to finish)

Saved `prod-check` (2 steps)
```

**2. Try to save a secret and it says no**

```
Blocked: potential Bearer token detected in step 1 (nothing was saved).
```

**3. Run it any time**

```
$ fg prod-check
```

ForgeHub shows you what's about to happen, asks "are you sure?", and then does it.

---

## See it in action

<p align="center">
  <img src="docs/screenshots/collage-overview.jpg" alt="Landing, Home, Library and Explore pages" width="100%" />
</p>

<p align="center">
  <img src="docs/screenshots/collage-workflow.jpg" alt="Editor, Snippet Detail, Collections and Public Page" width="100%" />
</p>

<p align="center">
  <img src="docs/screenshots/collage-account.jpg" alt="Profile and Security Settings" width="100%" />
</p>

<details>
<summary><strong>See every screen full-size</strong></summary>

<br/>

**Landing**  
<img src="docs/screenshots/landing.jpg" alt="Landing page" width="100%" />

**Home Dashboard**  
<img src="docs/screenshots/home.jpg" alt="Home page" width="100%" />

**Snippet Library**  
<img src="docs/screenshots/library.jpg" alt="Library page" width="100%" />

**Explore Public Runbooks**  
<img src="docs/screenshots/explore.jpg" alt="Explore page" width="100%" />

**New Snippet Editor**  
<img src="docs/screenshots/editor.jpg" alt="Editor page" width="100%" />

**Snippet Detail & Danger Warnings**  
<img src="docs/screenshots/snippet.jpg" alt="Snippet page" width="100%" />

**Collections & Read-Only Share Links**  
<img src="docs/screenshots/collection.jpg" alt="Collection page" width="100%" />

**Public Snippet Page**  
<img src="docs/screenshots/public-page.jpg" alt="Public page" width="100%" />

**User Profile**  
<img src="docs/screenshots/profile.jpg" alt="Profile page" width="100%" />

**Security Settings**  
<img src="docs/screenshots/settings.jpg" alt="Settings page" width="100%" />

</details>

---

## Get started

**Just for you, on your own computer:**

```
cargo install --path crates/forge-cli
forgehub alias install
fg init
fg record hello
fg hello
```

**Want to share with others? Run your own server:**

```
git clone https://github.com/aotlover9-base-eth/forgehub.git
cd forgehub
cp .env.example .env
docker compose up -d --build
```

Then connect with `fg login`, and share with `fg push hello --public`.

Need more help? Start with the [User Guide](docs/user-guide.md) or the [FAQ](docs/faq.md). The technical details live in the [docs](docs/) folder.

---

## Why it's special

ForgeHub is built around one simple rule: **nothing runs that you haven't seen first.**

Your secrets stay out. Your commands stay yours. Your server stays yours. No subscriptions, no tracking, no surprises.

It's free and open source under the [MIT License](LICENSE).

---

## Final word

Most tools help you save commands. ForgeHub is the one that **protects you while you do it**.

It blocks your secrets before they leak. It catches shared commands that quietly changed. It never runs anything behind your back. It works offline, moves with you from machine to machine, and costs nothing to host.

All of that, built in a hackathon, by three people. Shell history never stood a chance.

**Save it once. Trust it forever. Run it anywhere.**
