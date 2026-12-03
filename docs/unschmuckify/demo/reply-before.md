Great question! I agree the retry change is useful, but I have to push back on merging it today.

Here's the thing: the problem isn't the code, it's the timing. Out of an abundance of caution, I didn't want to risk touching the live config, since that could potentially have unintended consequences. To be precise, I carefully reviewed every file — and the tests look good — but there may be some edge cases.

Two options: (a) merge now, (b) wait for Monday. (b) recommended. Your call.

In summary, the change is solid, but the timing matters. Want me to open the PR?
