# 💊 vitals

A private, offline health habit tracker for the command line — built with Rust 🦀

## The Problem
As a Health Informatics student, I study patient adherence every day — yet I personally forget to drink water, take my vitamins, and log my sleep. Every tracking app wants my data in the cloud. I wanted something simple, private, and fast.

## Usage

```bash
vitals log water 500ml
vitals log sleep 7.5h
vitals log med aspirin
vitals summary today
vitals summary week
```

## Features
- 💧 Track water, sleep, medications, food, steps
- 📋 Daily and weekly summaries
- 🔒 100% offline — data stays on your machine
- ⚡ Single binary — no installation, no account

## Download
Grab the latest statically linked Linux binary from [GitHub Actions](https://github.com/temitopeabejide/vitals/actions).

## Business Model
See the full Lean Canvas at [temitopeabejide.github.io/vitals](https://temitopeabejide.github.io/vitals)

## Built With
- [Rust](https://rustlang.org)
- [clap](https://crates.io/crates/clap) — CLI argument parsing
- [serde](https://crates.io/crates/serde) — JSON serialization
- [chrono](https://crates.io/crates/chrono) — Date and time

## Author
Health Informatics Student — Deggendorf Institute of Technology
