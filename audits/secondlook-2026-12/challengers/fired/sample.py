# seeded sample of 12 of the "not fired" verdicts in the four event reports (74 by their own tallies)
import random
a=["daemon:53","daemon:54","daemon:55","daemon:57","daemon:58","daemon:66","network:41","store:35","store:36","store:37","store:38","plans:21","plans:22","process:42","process:45"]
b=["fe:41","fe:43","fe:44","fe:45","fe:47","fe:48","fe:50","fe:52","fe:53","fe:54","fe:55","fe:56","search:34","search:37","search:38","search:39","search:40","search:41","trade:19","trade:20","pricing:25","pricing:26"]
u=[5,24,28,29,31,39,40,41,159,177,263,311,364,415,427,428,455,457,487,502,583,631,633]
e=[590,481,475,423,207,67,66,43,33,27,272,48,8,477]
pop=a+b+["#%d"%n for n in u]+["#%d"%n for n in e]
print(len(a),len(b),len(u),len(e),len(pop))
random.seed(20261223)
print(random.sample(pop,12))
