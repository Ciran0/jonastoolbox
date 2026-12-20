# Introduction

JonasToolbox is a web app for one secondary school teacher (and possibly colleagues later)
that brings classroom tools together behind one login.

## Goals

1. **One place for students.** A student signs in once and sees the tools their class uses.
2. **Teacher control.** The teacher creates classes and student accounts, decides which
   tools each class can open, and follows progress per student, per class and per tool.
3. **Easy to grow.** Adding a tool must not require touching authentication, the database
   layer or the dashboard code beyond registering it. See [Adding a tool](adding-a-tool.md).
4. **Maintainable by one person.** Organized, tested, commented and documented code; a CI/CD
   pipeline that catches mistakes before students see them; cheap, boring hosting.
5. **Respect for students' data.** Minors' data stays in the EU, is kept to a minimum and is
   never shared with third parties. See [Accounts, security and privacy](security-privacy.md).

## Non-goals (for now)

- Public sign-up, or accounts for anyone other than the teacher and their students.
- A general learning management system (assignments, grades, messaging). JonasToolbox hosts
  *tools* and reports progress in them.
- Offline or mobile-native apps. The target is a desktop browser on school or home computers.

## Two roles

| Role | Who | Can |
|---|---|---|
| **Teacher** | Jonas (later possibly colleagues) | Manage classes, student accounts, tool access per class, tool settings; view all statistics |
| **Student** | Pupils | Use the tools enabled for their class(es); see their own progress |

The words *admin* and *teacher* mean the same account in this project. The data model keeps
room for more than one teacher (each class has an owner), but the first version has one.

## How to read this book

- Start with [Architecture](architecture.md) for the big picture.
- [Technology choices](tech-stack.md) and the [decision records](adr/README.md) explain *why*.
- Each tool has its own page describing its scope, engine and the statistics it reports.
