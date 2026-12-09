# C · Entropy and Uncertainty

## C.1 Define the evidence before computing a probability

Joint probability concerns both events occurring; conditional probability restricts attention to cases where the conditioning event holds. Its denominator must be nonzero. Confusing those events can make an operational success rate appear larger than it actually is in the population of interest.

## C.2 Measure expected information, not worst-case unpredictability

Shannon entropy averages the information of each possible outcome in bits when using base two. A fair bit gives one bit of entropy; a heavily biased bit gives less. Some security decisions need a bound on the most likely outcome instead of this average.

## C.3 Separate uncertainty about pairs and uncertainty after observation

Two variables may have individual uncertainty but share the same underlying information. Joint entropy counts both together; conditional entropy describes what remains about one after the other is observed. Distinguishing them prevents double-counting correlated sources of uncertainty.

### C.3.1 Sum over the joint distribution

Compute entropy of pairs using their joint probabilities, not by adding two marginal entropies automatically. Adding marginals is correct for independent variables. In measurements, verify the paired sampling scheme before assuming that two sensors or repeated events offer independent evidence.

### C.3.2 Average remaining uncertainty over possible evidence

Conditional entropy averages the entropy of each conditional distribution, weighted by the corresponding evidence probability. A particular observation can be unusual and uninformative even if the average reduction is large. Specify which event is observed before interpreting the number.

### C.3.3 State the ideal secrecy property exactly

Perfect secrecy says observing a ciphertext leaves the message distribution unchanged under the model. This is stronger than an assertion that a computation is hard. It gives a useful mathematical comparison, but does not by itself model devices, operational mistakes or disclosure by other channels.

## C.4 Check what repeated evidence adds

Let X be a fair bit and Y an exact copy. The joint entropy is one bit, not two; given Y, the entropy of X is zero. Copying the bit creates another observation, not another independent source of randomness.

