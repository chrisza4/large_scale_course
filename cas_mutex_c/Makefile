CC      = clang
CFLAGS  = -O2 -Wall -Wextra
TARGETS = cas mutex

.PHONY: all run run-cas run-mutex clean

all: $(TARGETS)

cas: cas.c
	$(CC) $(CFLAGS) -o $@ $<

mutex: mutex.c
	$(CC) $(CFLAGS) -pthread -o $@ $<

run: run-cas run-mutex

run-cas: cas
	./cas

run-mutex: mutex
	./mutex

clean:
	rm -f $(TARGETS) cas_mutex
