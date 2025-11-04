## Flock harness for g3

The flock harness runs multiple g3 instances in parallel by first decomposing an overall requirements doc into multiple smaller, largely non-overlapping chunks that can be worked on in parallel.

## workflow

- first, flock reads a file named `flock_requirements.md` file in the dir specified by a --workspace flag
- it then calls g3 with a detailed prompt asking it to decompose the requirements specified in the file into multiple parallelizable, non-overlapping chunks that can be worked on in parallel. it should ask g3 to ensure that these chunks are complete requirements documents that preserve any foundational instructions.
- determine the name of the project from the title inside the overall requirements file
- the number of chunks is specified to flock via the --chunks flag
- then, for each chunk, it should create a fresh copy of the entire workspace in `~/workspaces/flock/{name_of_project}`
  - in each of these copies it should:
    - copy one of produced decomposed requirements files and name it `requirements.md`
    - it should change working dir to each chunk dir and run g3 with the --autonomous flag
    - it should tail and aggregage progress from each of these g3 instances, printing regular summaries to the cli
    - when all chunks are done, it should terminate with a detailed report on what happened, including any errors encountered

**IMPORTANT** Ensure that for each chunk, the g3 instances are run asynchronously and in parallel, so that progress is made simultaneously. flock should also print some basic summary info on number and summary of each chunk requirements before beginning the parallel run.


## technical requirements

build flock as a rust cli application that maintains its own log of what occured in a log file. flock should invoke g3 from the source in `~/src/g3`. if there is no `dist/g3` bin, first build one and then use that.

## observability

in addition to the log tailing, flock should also log all events as a sequence of json messages in a single overall logfile in `~/.g3` named for the project and timestamp.

## testing

add thorough integration tests to ensure the chunking works correctly, as well as the parallel execution of g3 instances in autonomous mode **ONLY** in each chunk dir. Ensure that there is a valid git diff in each dir at the end of each successful run 

flock should show an error if the original workspace dir is not a git repo.
-
