CC      = clang
CFLAGS  = -O2 -Wall -Wextra
TARGETS = cas mutex cas_usage

.PHONY: all run run-cas run-mutex run-cas-usage clean

all: $(TARGETS)

cas: cas.c atomic.S atomic.h
	$(CC) $(CFLAGS) -o $@ cas.c atomic.S

mutex: mutex.c atomic.S atomic.h
	$(CC) $(CFLAGS) -pthread -o $@ mutex.c atomic.S

cas_usage: cas_usage.c atomic.S atomic.h
	$(CC) $(CFLAGS) -pthread -o $@ cas_usage.c atomic.S

run: run-cas run-mutex run-cas-usage

run-cas: cas
	./cas

run-mutex: mutex
	./mutex

run-cas-usage: cas_usage
	./cas_usage

clean:
	rm -f $(TARGETS) cas_mutex
