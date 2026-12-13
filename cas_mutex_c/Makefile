CC      = clang
CFLAGS  = -O2 -Wall -Wextra
TARGETS = cas mutex

.PHONY: all run run-cas run-mutex clean

all: $(TARGETS)

cas: cas.c atomic.S atomic.h
	$(CC) $(CFLAGS) -o $@ cas.c atomic.S

mutex: mutex.c atomic.S atomic.h
	$(CC) $(CFLAGS) -pthread -o $@ mutex.c atomic.S

run: run-cas run-mutex

run-cas: cas
	./cas

run-mutex: mutex
	./mutex

clean:
	rm -f $(TARGETS) cas_mutex
