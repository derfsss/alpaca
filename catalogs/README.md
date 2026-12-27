# Translating Alpaca

Alpaca's own words (buttons, questions, messages) are built in, in English and German. For any other language, AmigaOS
takes them from a catalog, as with other programs:

    LOCALE:Catalogs/<language>/Alpaca.catalog

`<language>` is the English name that AmigaOS uses, such as `dutch` or `french`. One catalog serves all installers made with
Alpaca, and the copy in `SYS:Alpaca`. A catalog in German comes before the German words that are built in.

`Alpaca.cd` has all texts. To make a catalog with FlexCat:

    flexcat Alpaca.cd NEWCTFILE dutch.ct                  makes a file for your translation
    flexcat Alpaca.cd dutch.ct CATALOG Alpaca.catalog     makes the catalog

- Fill in `## version`, `## language dutch` and `## codeset` (the number of the character set, such as 4 for ISO-8859-1).
  AmigaOS converts the catalog to the character set of each Amiga.
- Keep every `%` sign with what follows it, in the same order. A text where they differ is ignored.
- `_` marks the key of a button. No key may be used twice in one window.
- The numbers come from the English texts, so a catalog fits every version of Alpaca. A text that is missing, or that has
  changed since, comes in English.

The texts of a program that is installed belong to its package: see `[[language]]` in the main README.
