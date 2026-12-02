## Prose

These rules apply to docs, commit messages, PR descriptions, error messages, log lines, and prompts for other agents.

- Use one word for one meaning. Do not rotate synonyms (W1.1).
- Use simple words. Write "use", not "utilize" or "leverage" (W1.4).
- Use 3 nouns or fewer in a noun cluster (W2.1).
- Use the active voice and simple verb forms. Do not use "-ing" verb forms (W3.1, W3.2, W3.3).
- Write one idea per sentence. Do not leave out articles or verbs (W4.1, W4.2).
- Use {{ limits.prose.hedges_per_sentence }} hedge or fewer in each sentence (W4.3).
- Write an instruction in {{ limits.prose.instruction_words }} words or fewer, in the imperative (W5.1, W5.3).
- Put a condition before the instruction (W5.4).
- Write a requirement level with MUST, MUST NOT, SHOULD, SHOULD NOT, or MAY in capitals (W5.7).
- Do not use "SHALL", "REQUIRED", "RECOMMENDED", or "OPTIONAL". A lower-case "should" or "may" is a hedge (W4.3, W5.7).
- In each file that uses the keywords, name RFC 2119 once (W5.8).
- Write a description in {{ limits.prose.description_words }} words or fewer. Put the most important fact first (W6.1, W6.2).
- Write {{ limits.prose.paragraph_sentences }} sentences or fewer in a paragraph (W6.3).
- Start a risk notice with WARNING or CAUTION. Then write the command, then the risk (W7.1, W7.2, W7.3).
- Do not join sentences with a semicolon or a dash (W8.2).
- Keep every fact, number, and condition when you simplify (W9.3).
- Do not change quoted text, or text that already obeys the rules (W9.4, W9.5).
