Implementing a solution to the challenge mentioned in the video [Someone
improved my code by
40,832,277,770%](https://www.youtube.com/watch?v=c33AZBnRHks).

My solution: 
- ~70 seconds to find 538 solutions.
- 8min to find all 5000+ solutions present in my dictionary file.

## Remaining optimizations
- Use sorted dictionary to get better pruning, currently it is working with an unsorted one.
- Use SIMD wherever possible.
