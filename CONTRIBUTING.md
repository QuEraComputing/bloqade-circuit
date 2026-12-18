# Contributing

For SDK installation, see the [Bloqade installation guide](https://bloqade.quera.com/docs/start/installation/).
To work on Bloqade Circuit itself, run `uv sync` from the root of this repository.

## AI policy

We welcome contributions that use AI assistance. However, **we ask that first-time contributors do not submit AI-generated PRs**. We want to get to know you and your understanding of the project before AI-assisted contributions enter the mix. Once you have made a few contributions, feel free to use AI tools as you see fit.

## Pre-commit hooks

We use `pre-commit` to run the linter checks before you commit your changes. The pre-commit hooks are installed as part of the development dependencies. You can setup `pre-commit` using the following command:

```bash
pre-commit install
```

This will run the linter checks before you commit your changes. If the checks fail, the commit will be
rejected. Most of the following sections can be checked by the pre-commit hooks.

## Running the tests

We use `pytest` for testing. To run the tests, simply run:

```bash
pytest
```

or for a specific test file with the `-s` flag to show the output of the program:

```bash
pytest -s tests/test_program.py
```

lots of tests contain pretty printing of the IR themselves, so it's useful to see the output.

## Code style

We use `black` for code formatting. Besides the linter requirements, we also require the following
good-to-have practices:

### Naming

- try not to use abbreviation as names, unless it's a common abbreviation like `idx` for `index`
- try not to create a lot of duplicated name prefix unless the extra information is necessary when accessing the class object.
- try to use `snake_case` for naming variables and functions, and `CamelCase` for classes.

### Comments

- try not to write comments, unless it's really necessary. The code should be self-explanatory.
- if you have to write comments, try to use `NOTE:`, `TODO:` `FIXME:` tags to make it easier to search for them.

## Documentation

The [programming guide](https://bloqade.quera.com/docs/program/) and
[circuit API reference](https://bloqade.quera.com/docs/reference/bloqade/stable/express/)
are published with the Bloqade SDK. To correct a generated API entry, edit the
corresponding docstring in this repository. See the
[documentation contribution guide](https://bloqade.quera.com/docs/start/contributing/#documentation)
for reporting issues and previewing website changes.

## License

By contributing to this project, you agree to license your contributions under the Apache License 2.0 with LLVM Exceptions.
