## Naming Convention Format Table

- [Naming Convention Resource](https://rust-lang.github.io/api-guidelines/naming.html)

| Item                    | Convention                                                 |
| ----------------------- | ---------------------------------------------------------- |
| Local variables         | snake_case                                                 |
| Types                   | UpperCamelCase                                             |
| Enum variants           | UpperCamelCase                                             |
| Functions               | snake_case                                                 |
| Methods                 | snake_case                                                 |
| General constructors    | new or with_more_details                                   |
| Conversion constructors | from_some_other_type                                       |
| Macros                  | snake_case!                                                |
| Statics                 | SCREAMING_SNAKE_CASE                                       |
| Constants               | SCREAMING_SNAKE_CASE                                       |
| Modules                 | snake_case                                                 |
| Traits                  | UpperCamelCase                                             |
| Type parameters         | concise UpperCamelCase, usually single uppercase letter: T |
| Crates                  | unclear                                                    |
| Lifetimes               | short lowercase, usually a single letter: 'a, 'de, 'src    |
| Features                | unclear but see C-FEATURE                                  |


## Ad-hoc conversions follow as_, to_, into_ conventions (C-CONV)

| Prefix | Cost      | Ownership                                                                                     |
| ------ | --------- | --------------------------------------------------------------------------------------------- |
| as_    | Free      | borrowed -> borrowed                                                                          |
| to_    | Expensive | borrowed -> borrowed <br> borrowed -> owned (non-Copy types) <br> owned -> owned (Copy types) |
| into_  | Variable  | owned -> owned (non-Copy types)                                                               |
