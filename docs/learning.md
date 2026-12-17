# Financial Study

## Bond terms

* `Face value`: the amount the bond issuer promises to repay when the bond matures.
* `Current price`: the amount investors are willing to pay for the bond today.

## Bond and market interest rate

### The intuition

Current market interest is 6%

Imagine I have two contracts paying me below-market interest, e.g. 5%.

* One locks me into that lower intereset rate for 3 years.
* The other locks me into it for 10 years.

Then I would like to sell these contracts to other people: The one which **locks the owner for longer years** would require a bigger discount to make it more interesting to the buyer.

## Bond prices and the asymmetry of 1/x

It's 'convexity'. For example the equation of: `100/x`.

If we use `x=10` as the base case i.e, `100/10 = 10`

Moving the denominator down by 5 adds 10 from the base (`100/(10-5) = 20`), while moving it up by 5 subtracts only 3.33 from the base (`100/(10+5) = 6.67`).

It is why bond prices gain more from a rate fall than they lose from an equal rise.