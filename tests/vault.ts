import * as anchor from "@anchor-lang/core";
import { Program } from "@anchor-lang/core";
import { assert } from "chai";
import { Vault } from "../target/types/vault";

describe("vault", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.vault as Program<Vault>;
  const connection = provider.connection;
  const owner = provider.wallet.publicKey;
  const [vaultPda] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("vault"), owner.toBuffer()],
    program.programId
  );

  it("initializes the vault", async () => {
    await program.methods
      .initialize()
      .accountsPartial({ owner, vault: vaultPda })
      .rpc();

    const vault = await program.account.vault.fetch(vaultPda);
    assert.equal(vault.owner.toBase58(), owner.toBase58());
    assert.equal(vault.totalDeposited.toNumber(), 0);
  });

  it("deposits SOL and updates the balance and total", async () => {
    const amount = new anchor.BN(250_000_000);
    const balanceBefore = await connection.getBalance(vaultPda);

    await program.methods
      .deposit(amount)
      .accountsPartial({ payer: owner, vault: vaultPda })
      .rpc();

    const balanceAfter = await connection.getBalance(vaultPda);
    const vault = await program.account.vault.fetch(vaultPda);
    assert.equal(balanceAfter - balanceBefore, amount.toNumber());
    assert.isTrue(vault.totalDeposited.eq(amount));
  });

  it("rejects a zero deposit with ZeroAmount", async () => {
    let caught: any;
    try {
      await program.methods
        .deposit(new anchor.BN(0))
        .accountsPartial({ payer: owner, vault: vaultPda })
        .rpc();
    } catch (error) {
      caught = error;
    }

    assert.exists(caught);
    assert.equal(caught.error?.errorCode?.code, "ZeroAmount");
  });

  it("lets a second user deposit into someone else's vault", async () => {
    const secondUser = anchor.web3.Keypair.generate();
    const amount = new anchor.BN(100_000_000);
    const airdrop = await connection.requestAirdrop(
      secondUser.publicKey,
      anchor.web3.LAMPORTS_PER_SOL
    );
    await connection.confirmTransaction(airdrop, "confirmed");

    const totalBefore = (await program.account.vault.fetch(vaultPda)).totalDeposited;
    const balanceBefore = await connection.getBalance(vaultPda);

    await program.methods
      .deposit(amount)
      .accountsPartial({ payer: secondUser.publicKey, vault: vaultPda })
      .signers([secondUser])
      .rpc();

    const balanceAfter = await connection.getBalance(vaultPda);
    const vault = await program.account.vault.fetch(vaultPda);
    assert.equal(balanceAfter - balanceBefore, amount.toNumber());
    assert.equal(vault.totalDeposited.toNumber(), totalBefore.add(amount).toNumber());
  });
});
