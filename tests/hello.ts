import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { PublicKey } from "@solana/web3.js";
import { expect } from "chai";

describe("hello", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  // Pulled from target/idl after `anchor build`. Typed at runtime
  // — strict typing requires generated types in target/types/, which
  // ts-mocha can pick up if you wire them in.
  const program = anchor.workspace.Hello as Program<any>;

  const user = provider.wallet;

  const [counterPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("counter"), user.publicKey.toBuffer()],
    program.programId
  );

  it("initializes a counter", async () => {
    await program.methods
      .initialize()
      .accounts({
        counter: counterPda,
        user: user.publicKey,
      })
      .rpc();

    const counter = await program.account.counter.fetch(counterPda);
    expect(counter.owner.toBase58()).to.equal(user.publicKey.toBase58());
    expect(counter.greetings.toNumber()).to.equal(0);
  });

  it("greets and increments the counter", async () => {
    await program.methods
      .sayHello("world")
      .accounts({
        counter: counterPda,
        owner: user.publicKey,
        user: user.publicKey,
      })
      .rpc();

    const counter = await program.account.counter.fetch(counterPda);
    expect(counter.greetings.toNumber()).to.equal(1);
  });

  it("rejects a name over 32 bytes", async () => {
    const tooLong = "x".repeat(33);
    try {
      await program.methods
        .sayHello(tooLong)
        .accounts({
          counter: counterPda,
          owner: user.publicKey,
          user: user.publicKey,
        })
        .rpc();
      expect.fail("expected NameTooLong");
    } catch (e: any) {
      expect(String(e)).to.include("NameTooLong");
    }
  });
});
