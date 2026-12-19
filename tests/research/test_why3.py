import unittest
from why3 import complete


class Obligations(unittest.TestCase):
    def test_requires_all_current_goals(self):
        goals = ["sum.overflow", "sum.postcondition"]
        first, second = [dict(goal=g, answer="Valid", obsolete=False) for g in goals]
        self.assertTrue(complete(goals, [second, first]))
        self.assertFalse(complete([], []))
        for rows in [[], [first], [first, first], [first, second, first],
                     [first, dict(second, goal="extra")], [first, dict(second, obsolete=True)],
                     [first, {"goal": goals[1], "answer": "Valid"}]]:
            self.assertFalse(complete(goals, rows))
        for answer in ["Unknown", "Timeout", "Invalid", "Failure", "OutOfMemory", None]:
            self.assertFalse(complete(goals, [first, dict(second, answer=answer)]))
