import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { ExampleNttWithExecutorSvm } from "../target/types/example_ntt_with_executor_svm";

describe("example-ntt-with-executor-svm", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.exampleNttWithExecutorSvm as Program<ExampleNttWithExecutorSvm>;

  it("Is initialized!", async () => {
    // Add your test here.
    const tx = await program.methods.initialize().rpc();
    console.log("Your transaction signature", tx);
  });
});
