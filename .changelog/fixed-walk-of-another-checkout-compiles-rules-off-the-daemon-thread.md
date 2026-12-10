A check of another checkout of the repository no longer compiles that checkout's rules on the daemon's thread while they are still being compiled in the background, so hooks no longer wait on it.
