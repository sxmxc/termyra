# Provisional mechanics for playtesting

Try 1d20 plus attribute modifiers and proficiency against difficulty. Consider Strength, Dexterity, Constitution, Intelligence, Wisdom and Charisma. Compare binary outcomes with critical failure, failure, partial success, success and critical success. Apply only meaningful degrees. Explore opposed checks, saves, advantage and disadvantage, damage dice and turn-based combat.

Reserve rolls for meaningful uncertainty with consequences. Provide alternative paths around essential checks. Compare fixed-seed command transcripts for fairness, clarity and replayability before approving thresholds or class abilities.

The future dice library should parse bounded NdS with an optional signed modifier, including 1d4, 1d6, 1d8, 1d10, 1d12, 1d20, 1d100, 2d6, 3d8+4 and 2d10-2. Reject malformed expressions, unsafe counts, die sizes and arithmetic overflow. Return individual rolls, modifier and total without presentation. Test boundaries, deterministic sequences and resumed RNG. No dice code ships in the bootstrap.
