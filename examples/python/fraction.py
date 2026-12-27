# Reads a list of numbers in JSON, and answers each one as a simple fraction.
import json
import sys
from fractions import Fraction

numbers = json.load(sys.stdin)
print(json.dumps([str(Fraction(x).limit_denominator(100)) for x in numbers]))
