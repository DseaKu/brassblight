#!/usr/bin/env python3
"""Play Brassblight by hand in a terminal.

It starts the headless game (the same MCP server the player agents use)
and sends your commands to it.

Usage (on the dev PC, from the repository root):
    cargo build --release -p brassblight-headless
    python3 tools/play.py [--seed N]

Commands:
    o            observe (full state)
    a            list legal actions
    l [n]        show the last n events (default 20)
    q            quit
    anything else is sent to the act tool, e.g. "move 1 0", "attack 4", "end_turn"
"""

import argparse
import json
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BIN = os.path.join(ROOT, "target", "release", "brassblight-headless")


class Game:
    def __init__(self, seed, log):
        args = [BIN, "--seed", str(seed)]
        if log:
            args += ["--log", log]
        self.proc = subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        self.next_id = 1
        self.request("initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                                    "clientInfo": {"name": "play.py", "version": "1"}})
        self.send({"jsonrpc": "2.0", "method": "notifications/initialized"})

    def send(self, msg):
        self.proc.stdin.write(json.dumps(msg) + "\n")
        self.proc.stdin.flush()

    def request(self, method, params):
        msg_id = self.next_id
        self.next_id += 1
        self.send({"jsonrpc": "2.0", "id": msg_id, "method": method, "params": params})
        line = self.proc.stdout.readline()
        if not line:
            sys.exit("The game process stopped.")
        reply = json.loads(line)
        if "error" in reply:
            return "PROTOCOL ERROR: " + reply["error"].get("message", "")
        return reply["result"]

    def tool(self, name, arguments=None):
        result = self.request("tools/call", {"name": name, "arguments": arguments or {}})
        if isinstance(result, str):
            return result
        return "\n".join(c.get("text", "") for c in result.get("content", []))

    def close(self):
        self.proc.stdin.close()
        self.proc.wait(timeout=5)


def observe_text(text):
    # Hide the long JSON block for humans.
    return text.split("\nJSON STATE\n")[0]


def main():
    parser = argparse.ArgumentParser(description="Play Brassblight in the terminal.")
    parser.add_argument("--seed", type=int, default=1)
    parser.add_argument("--log", help="write the session log (jsonl) to this path")
    parser.add_argument("--json", action="store_true", help="also show the JSON state in observe")
    args = parser.parse_args()

    if not os.path.exists(BIN):
        sys.exit("Build the game first: cargo build --release -p brassblight-headless")

    game = Game(args.seed, args.log)
    print(observe_text(game.tool("observe")) if not args.json else game.tool("observe"))
    print("\nCommands: o observe | a actions | l [n] log | q quit | or an action, e.g. 'move 1 0'")
    try:
        while True:
            try:
                cmd = input("\n> ").strip()
            except EOFError:
                break
            if not cmd:
                continue
            if cmd == "q":
                break
            if cmd == "o":
                text = game.tool("observe")
                print(text if args.json else observe_text(text))
            elif cmd == "a":
                print(game.tool("actions"))
            elif cmd == "l" or cmd.startswith("l "):
                parts = cmd.split()
                n = int(parts[1]) if len(parts) > 1 and parts[1].isdigit() else 20
                print(game.tool("log", {"n": n}))
            else:
                print(game.tool("act", {"action": cmd}))
    finally:
        game.close()


if __name__ == "__main__":
    main()
