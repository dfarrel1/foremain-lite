The retry change is ready but not merged. It holds a lock on the jobs table for up to 30 s, and the nightly import runs at 02:00, so a merge today would block that import.

I merged it to staging and ran the import there: it finished in 11 min, against 9 min without the change. The 214 unit tests pass.

I will merge it after Monday's import finishes, at 03:00, and check the import log on Tuesday.
