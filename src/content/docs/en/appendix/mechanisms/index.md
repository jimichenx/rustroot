---
title: Mechanisms in depth
description: Deep dives into place expressions and temporaries, string operations, for-loop expansion, niche optimization, compiler-hook traits, and the design of thread::scope.
sidebar:
  order: 2
---

Several constructs and compiler mechanisms introduced in the main track benefit from inspecting full code expansions and layout measurements side by side. This chapter unpacks indexing desugaring and temporary lifetime extension, common string conversions and `+` reuse, `for` loop expansion, enum niche compression, compiler-hook lang items, and the dual-lifetime design behind `thread::scope`.

Read these sections in any order as reference material; whenever an unfamiliar concept comes up, trace it back to the corresponding main-track section first.
