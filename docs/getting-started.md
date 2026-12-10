# Getting started with Rerail

Start with what frustrates you. [Architectural rules](architecture-rule-examples.md) are the most powerful. We are
still learning how our users can best use Rerail, and we would love to work with you to make that happen and learn
from your experience.

## Why Rerail works

Agents are not reliable at maintaining architectural constraints and codebase invariants, meaning the things that must
always be true in your code. When prompting and Markdown files fail, encode those rules in Rerail, and your agent will
respect them.

Expect agents to work around any architecture they aren't used to. For example, a codebase might have an ORM layer
that rewrites SQL queries to meet enterprise security requirements and builds the SQL lazily when a result is read
(just like PyTorch, but for SQL). Agents will try to get around it by reaching in and accessing the database directly
with their own hand-written, insecure SQL. That doesn't work, and the agent gets stuck until you steer it in the right
direction. A Rerail rule stops that from happening again.

Rules like this let you:

- push through the wall of complexity that stops most LLM-written codebases
- make progress past what would otherwise be a dead-end and rewrite
- complete large refactorings by encoding the new invariant as a rule

> "I have around 700 rules on a 2M-line, LLM-written but human-architected Python codebase. I can't overstate this
> enough: developing that code isn't possible without Rerail."
>
> — Jeremy, CTO at Nera

Rerail can already execute many architectural rules, though some only approximately. We are improving the engine so
that it can cover the rest.

## 1. Find your rules

- **Note your own frustration.** Use Rerail to get your agent out of bias-induced ruts, or when you discover it has
  completely ignored your instructions. Then you won't have to correct it for the same thing more than once.
- **Mine your session history.** Ask your agent to look at your sessions and find the things you're consistently
  correcting. Ask it to look at CI and see which tests keep failing. Look at anything else you or your team know are
  friction points. Many of these are obvious Rerail candidates, and your agent can write rules for them.
- **Start from a real review comment.** Take the problem a reviewer actually raised, not a general idea of good style.

A GitHub PR history survey is a good starting point. Your local session history is another. Most agent tools keep one.
Cursor, for example, stores it in a sqlite database, so you can search it for the times you stepped in to correct the
agent. Rerail keeps its own record too: [`rerail rules evidence`](writing-rules.md#evidence-from-your-sessions) lists
what it saw that could become rules.

## 2. Write your rules

You can ask your agent to do this, with [`/rerail-create`](writing-rules.md).

- **Know your architecture.** Rerail can help with linting, but its real power is in architectural rules. Have opinions
  on your architecture to make the most of it.
- **Check architectural invariants.** These can be simple (no md5) or complex (don't nest React handlers), and they're
  most useful when they're specific to your codebase. Most agents can figure out how to write the rules, because the
  syntax is based on things they already know. The important thing is to test the rules and have your agent help you
  harden them.
- **Write one rule per point.** If a reviewer made three points, write three rules. The agent fixes the point it's told
  about and repeats the ones it isn't.
- **Make the message name the problem plainly**, in one or two sentences: what's wrong and where. Check it against the
  reviewer's words so it describes their problem and not a nearby one.

## 3. Test and tune your rules

- **Simulate prior PRs or start in log mode.** In [log mode](writing-rules.md#steer-or-log), Rerail only records what
  it finds. Switch to steer mode, where it actively corrects the agent, once the rule is catching real problems on PRs
  it wasn't written from. [Testing a draft](writing-rules.md#testing-a-draft) shows how to run a rule against its
  tests first.
- **Watch your rules as they run.** Some help a lot, some a little, and some can be harmful because agents can take
  their output too seriously.
- **Pay attention to the steering messages**, the messages your agent sees when a rule fires. If they're too weak, the
  agent will ignore them. If they're too strong, it can over-react and forget what it was doing.
- **Narrow the match, not the message.** If a rule fires on things it shouldn't, tighten the rule's pattern instead of
  changing the message. Otherwise your agent can get confused about what it's being told to do and correct the wrong
  thing.

## Keep us in the loop

Rerail is developing fast, and we're learning from our users. Tell us what works for you and where you hit limits by
[reporting an issue or sharing feedback on GitHub](https://github.com/neralabs/rerail/issues).
