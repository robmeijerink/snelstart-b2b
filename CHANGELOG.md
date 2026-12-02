# Changelog

## 0.2.0

Filters follow the SnelStart developer portal page Filters & OData.

- Ids are written as `guid'...'` and dates as `datetime'...'`. `Literal::DateTime` takes a `DateTime` or `NaiveDateTime`, written with at most seven fractional digits.
- `Filter::contains` is written as `substringof('...',Field) eq true` and `Filter::starts_with` as `startswith(Field,'...') eq true`.
- `Field` requires UpperCamelCase names, as SnelStart matches them case-sensitively. A lowerCamelCase name is a `ValidationError`.
- `Filter::negate` always puts its operand in parentheses: `not` binds tighter than `eq`.
- `create_inkoopboeking_from_attachment` refuses content over 5 MB (`MAX_ATTACHMENT_SIZE`) before sending.

## 0.1.1

Add examples for every part of the client and the `bookkeeping` keyword.

## 0.1.0

Initial release.
