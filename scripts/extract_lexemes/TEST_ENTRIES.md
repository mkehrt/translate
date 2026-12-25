# LSJ entries for checking rendering

Entries chosen so that, together, they use every feature a renderer has to
handle, for comparison with Perseus's own rendering.

A "feature" is one of: an element type; an element inside a particular parent
(`<tr>` in `<cit>` vs. `<tr>` in `<sense>`); a value of an enumerated
attribute (entry `type`, `orth/pron extent`, `gram type`, `sense level`,
`hi rend`, `tr lang`, `note resp`); or text mixed into `<bibl>`/`<cit>`, which
are otherwise tag-only. There are 130 such features across the 116,497
entries in `data/lsj/`.

Perseus URLs have the form
`https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=<key>`,
with the key URL-encoded.

## Core set: 13 entries, all 101 features that occur 50+ times

| Key | Size | File | Perseus |
|---|---|---|---|
| `o)gkopeleqi/an` | 339 B | eng16 | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=o%29gkopeleqi%2Fan) |
| `e)swte/rw` | 410 B | eng5 | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=e%29swte%2Frw) |
| `strobu/los` | 559 B | eng21 | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=strobu%2Flos) |
| `a)ntestramme/nws` | 568 B | eng1 | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=a%29ntestramme%2Fnws) |
| `a)ndria/ntion` | 784 B | eng1 | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=a%29ndria%2Fntion) |
| `a)rouraba/ths` | 861 B | eng1 | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=a%29rouraba%2Fths) |
| `a)ntidihge/omai` | 1036 B | eng1 | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=a%29ntidihge%2Fomai) |
| `i)/asi^` | 1063 B | eng10 | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=i%29%2Fasi%5E) |
| `kollh/simos` | 1064 B | eng11 | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=kollh%2Fsimos) |
| `au)to/xroos` | 1208 B | eng1 | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=au%29to%2Fxroos) |
| `r(ombi/on` | 1326 B | eng20 | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=r%28ombi%2Fon) |
| `e(/rmasis` | 1488 B | eng5 | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=e%28%2Frmasis) |
| `e)panapera/w` | 1556 B | eng5 | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=e%29panapera%2Fw) |

## Rare features: smallest entry with each

Features that occur fewer than 50 times in all of LSJ. Several occur once and
look like encoding slips (`rend="italic"` beside the usual `rend="ital"`).

| Feature | Times | Key | Size | Perseus |
|---|---|---|---|---|
| `<tr lang="la">` | 1 | `a)nali/skw` | 24591 B | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=a%29nali%2Fskw) |
| `<pb>` in `<foreign>` | 1 | `a)pauda/w` | 9092 B | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=a%29pauda%2Fw) |
| `<sic>`/`<corr>` in `<tr>` | 1 | `kunoraisth/s` | 1354 B | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=kunoraisth%2Fs) |
| `<pb>` in `<bibl>` | 1 | `r(iph/` | 13539 B | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=r%28iph%2F) |
| `<hi rend="underline">` in `<foreign>` | 1 | `sunta/ssw` | 41117 B | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=sunta%2Fssw) |
| `<hi rend="italic">` | 1 | `ti/qhmi` | 240239 B | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=ti%2Fqhmi) |
| `<sic>` in `<entryFree>` | 1 | `foi=bos` | 4477 B | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=foi%3Dbos) |
| `<name>` in `<bibl>` | 1 | `xali/krhtos` | 2156 B | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=xali%2Fkrhtos) |
| `<name>` in `<entryFree>` | 2 | `stu/pph` | 402 B | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=stu%2Fpph) |
| `<note resp="perseus">` in `<sense>` | 2 | `e)qisto/s` | 1577 B | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=e%29qisto%2Fs) |
| `<tr>` in `<entryFree>` | 2 | `e)nno/hma` | 2177 B | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=e%29nno%2Fhma) |
| `<cit>` in `<entryFree>` | 4 | `o)/neiros` | 14091 B | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=o%29%2Fneiros) |
| `<foreign>` in `<title>` | 7 | `u(drofo/ria2` | 1482 B | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=u%28drofo%2Fria2) |
| `<hi>` in `<sense>` | 8 | `*xe/rnasos` | 819 B | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=%2Axe%2Frnasos) |
| `<sense level="0">` | 10 | `te/ru` | 1798 B | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=te%2Fru) |
| `<subc>` in `<sense>` | 12 | `a)ntepiteixi/zw` | 1413 B | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=a%29ntepiteixi%2Fzw) |
| `<num>` in `<foreign>` | 19 | `n` | 1198 B | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=n) |
| `<name>` in `<sense>` | 30 | `penthkontatalanti/a` | 599 B | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=penthkontatalanti%2Fa) |
| `<subc>` in `<entryFree>` | 35 | `a)mfibo/skomai` | 656 B | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=a%29mfibo%2Fskomai) |
| text mixed into `<cit>` | 39 | `xamai/leos` | 752 B | [link](https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=xamai%2Fleos) |
