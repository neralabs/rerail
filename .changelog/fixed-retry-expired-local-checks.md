<<<<<<< daf2919b79ac2546af7baa3f094fa2635a28096a
Rerail retries missed edit checks without another write and recovers dropped warnings, including problems an edit caused in another file. Up to eight file-local workers run, one per core, and check files separately after a batch hits its limit. Native checks follow rule changes and retry a timeout once.
||||||| 0f2b170b0aee936120897143493f140df2c58f14
Rerail retries missed edit checks without another write, checks files separately after a batch hits its limit and refreshes dropped warnings. Native checks follow rule changes and retry a timeout once. Up to eight file-local workers run, one per core.
=======
Rerail retries missed checks without another edit, checks files separately after a batch hits its limit and refreshes dropped warnings. Native checks follow rule changes and retry a timeout once. Up to eight workers share large file-local rule packs so quick warnings can reach the agent in the edit's own answer while slower checks finish.
>>>>>>> a2b2c54095f699cc53f9acdb4d1fcb404c8db1f0
