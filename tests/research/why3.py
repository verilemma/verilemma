"""Experimental reconciliation of normalized Why3 goals, independent of solver I/O."""


def complete(expected, observations):
    if not expected or len(expected) != len(set(expected)):
        return False
    remaining = set(expected)
    for record in observations:
        if not isinstance(record, dict) or set(record) != {"goal", "answer", "obsolete"}:
            return False
        goal = record["goal"]
        if not isinstance(goal, str) or goal not in remaining:
            return False
        if record["answer"] != "Valid" or record["obsolete"] is not False:
            return False
        remaining.remove(goal)
    return not remaining
