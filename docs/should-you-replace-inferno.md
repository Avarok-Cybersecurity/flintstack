# Should you replace inferno with flintstack?

Probably not, unless your project only accepts permissive licences, or you want fewer packages in your build.

inferno is a good crate. It turns profiler output into flame graphs, it has been downloaded more than 73 million times,
and its licence, CDDL-1.0, asks something only about inferno's own files. Most projects can use it and never think
about it again.

Some projects check every dependency's licence automatically and accept permissive ones only. For inferno they have to
write an exception.
[TiKV](https://github.com/tikv/tikv/blob/4d5e1a0968d72deb5aecd65dfd16176b9a01e080/deny.toml),
[Lance](https://github.com/lance-format/lance/blob/3536074f98bdc1e65a926b8e0280d8b248fec3d1/deny.toml) and
[Noir](https://github.com/noir-lang/noir/blob/78eedb44139f0e4513a74fc60743647138024bc7/deny.toml) each have one.
[Restate](https://github.com/restatedev/restate/blob/bda4835b0f5e18bc3e9cdb87818b8d31c682a792/deny.toml) allows the
licence, and explains in a comment why that is fine. It is fine. It is also a comment somebody had to write.

flintstack is for projects like those. It is MIT or Apache-2.0, and it takes inferno's place with one line:

```diff
- inferno = "0.12"
+ inferno = { package = "flintstack", version = "=0.1.1" }
```

Then the exception can go. The pin is exact, so no later version reaches you before you choose it.

There is a second reason, for everyone. With default features, inferno 0.12.8 brings 46 other packages into a build.
flintstack brings [3](DEPENDENCIES.md). Each one is a place where a mistake or a stolen
account somewhere else can reach you. Fewer of them lower that risk. They don't remove it.

## The case against, as strong as I can make it

**"An exception is one line. Leave it."** Fair. If that line has never cost you a question, leave it. If someone has to
explain it in every licence review, it costs more than a line.

**"It's version 0.1, and inferno has years behind it."** This is the best objection, and my word is no answer to it.
Tests are. inferno's own 220 tests pass against flintstack unmodified. Random and damaged profiles go through both, and
the output has to match byte for byte. The few known differences, such as the small script inside the picture, are
[listed](COMPAT.md). If something is still wrong, undoing the change is the same one line.

**"Nobody waits for a flame graph."** Right, if you draw one by hand. Turning a recording of the
Rust compiler into a picture takes 15 ms instead of 34 ms with 4 threads, and you won't notice. A service that profiles itself might, since that work
is done on the machine it is measuring.

**"You ran the benchmark yourself."** I did. The script, the raw data and the recordings are public. On five
real programs it is 2.3 to 3.4 times as fast. The weak spots are public too: comparing two profiles is only 1.24 times
as fast, and folding most of the recordings with 4 threads takes slightly more memory.

**"Another crate from a stranger is a supply-chain risk."** A fair worry, and the reason for the exact pin and the 3
dependencies. It has no `unsafe` code, and crates.io accepts new versions only from the public release workflow. You
still have to trust someone. This leaves fewer of them.

**"Why not just contribute to inferno?"** For a bug or one faster function, that's the right thing to do. This didn't
fit in a pull request, for two reasons.

The first is the licence. A pull request can't change it. 79 people have contributed to inferno, and the ones whose code is
in it would have to agree.

The second is size. Going from 46 dependencies to 3 and reading profiles in a different way means replacing most of the
crate. As a pull request, that's months of review for people who never asked for it, and a risk for everyone who already
depends on inferno. Saying no to that would be the right answer.

A separate crate asks nothing of anyone. inferno stays as it is, and whoever tries flintstack can go back with one line.

inferno started the same way. Its README calls it a port of the original flame graph scripts, made to be faster. It was a
new project beside the old one, and many people use it today. I hope this is the next step on the same road.

## So, should you?

- You have a licence exception for inferno: try it, and keep it only if your own tests agree.
- You want fewer packages in your build: compare `cargo tree` before and after.
- You draw flame graphs inside a running service: measure it with your own profiles.
- None of these: stay with inferno. It is good software.

Thanks to Brendan Gregg for flame graphs, and to
Jon Gjengset and inferno's contributors for the crate that set the standard flintstack is tested against.
