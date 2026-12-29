default:
  @just --list

test:
  cd blood && blood test --all-reaching

check:
  cd blood && blood check
  cd blood && blood test --all-reaching
  cd blood && blood lint

build:
  mkdir -p dist
  cd blood && nice -n 19 ionice -c 3 blood build -o ../dist/trash

release-check:
  just check
  just build

version:
  @sed -n 's/.*version: "\([^"]*\)".*/\1/p' blood/package.blood | head -n 1
