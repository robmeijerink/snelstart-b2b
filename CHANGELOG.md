# Changelog

## 0.2.0

Filters follow the SnelStart developer portal page Filters & OData, and `chrono`, which is unmaintained (RUSTSEC-2026-0543), is replaced by `jiff`.

- Ids are written as `guid'...'` and dates as `datetime'...'`. `Literal::DateTime` takes a `DateTime` or a `jiff::civil::DateTime`, written with at most seven fractional digits.
- `Filter::contains` is written as `substringof('...',Field) eq true` and `Filter::starts_with` as `startswith(Field,'...') eq true`.
- `Field` requires UpperCamelCase names, as SnelStart matches them case-sensitively. A lowerCamelCase name is a `ValidationError`.
- `Filter::negate` always puts its operand in parentheses: `not` binds tighter than `eq`.
- `create_inkoopboeking_from_attachment` refuses content over 5 MB (`MAX_ATTACHMENT_SIZE`) before sending.
- `DateTime::new`, `DateTime::value`, `DateTime::date` and the `From` impls take and return `jiff::civil::DateTime` and `jiff::civil::Date` instead of the `chrono` types. `Literal::Date` follows.
- `DateTime` is written with only the fractional digits it has: `2018-08-07T06:24:48.12` instead of `2018-08-07T06:24:48.120`.
- A date-time with a UTC marker (`Z`) is still read as its UTC wall-clock time, and one with an offset keeps its local time. A date-time with a space instead of `T` is now accepted too.

## 0.1.1

Add examples for every part of the client and the `bookkeeping` keyword.

## 0.1.0

Initial release.
