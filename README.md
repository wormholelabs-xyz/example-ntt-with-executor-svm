# Example NTT SVM Address Lookup Table Program

This Solana program is intended to be called following a NTT version 1 transfer and request that the executor relay the message to the destination domain.

In addition to generating the execution request on-chain, this helper specifically takes several of the arguments as accounts to save on overall transaction size.

⚠ **This software is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
implied. See the License for the specific language governing permissions and limitations under the License.** Or plainly
spoken - this is a very complex piece of software which targets a bleeding-edge, experimental smart contract runtime.
Mistakes happen, and no matter how hard you try and whether you pay someone to audit it, it may eat your tokens, set
your printer on fire or startle your cat. Cryptocurrencies are a high-risk investment, no matter how fancy.

## Test

```bash
anchor test
```

## Build

Ensure that `OUR_CHAIN` in [lib.rs](./programs/example-ntt-with-executor-svm/src/lib.rs) is set to the appropriate Wormhole chain ID.

```bash
solana-verify build
```

## Deploy

```bash
solana program deploy -u <NETWORK> target/deploy/example_ntt_with_executor_svm.so --program-id target/deploy/example_ntt_with_executor_svm-keypair.json --with-compute-unit-price 1 --max-sign-attempts 100 --use-rpc -k ~/.config/solana/<KEYPAIR>.json
```

## Verify

As of this writing, verification is only supported on mainnet.

```bash
solana-verify verify-from-repo --skip-build -u <NETWORK> --program-id nex1gkSWtRBheEJuQZMqHhbMG5A45qPU76KqnCZNVHR https://github.com/wormholelabs-xyz/example-ntt-with-executor-svm --commit-hash <COMMIT> --library-name example_ntt_with_executor_svm -k ~/.config/solana/<KEYPAIR>.json
solana-verify verify-from-repo --remote -u <NETWORK> --program-id nex1gkSWtRBheEJuQZMqHhbMG5A45qPU76KqnCZNVHR https://github.com/wormholelabs-xyz/example-ntt-with-executor-svm --commit-hash <COMMIT> --library-name example_ntt_with_executor_svm -k ~/.config/solana/<KEYPAIR>.json
```

Then init the IDL

```bash
anchor build
anchor idl init --provider.cluster <NETWORK> --provider.wallet ~/.config/solana/<KEYPAIR>.json -f target/idl/example_ntt_with_executor_svm.json nex1gkSWtRBheEJuQZMqHhbMG5A45qPU76KqnCZNVHR
```

> ⚠️ Only drop the upgrade authority after verifying the program is verified and the IDL has been uploaded! If devnet, you may want to keep these

```bash
anchor idl erase-authority --provider.cluster <NETWORK> --provider.wallet ~/.config/solana/<KEYPAIR>.json -p nex1gkSWtRBheEJuQZMqHhbMG5A45qPU76KqnCZNVHR
solana program set-upgrade-authority -u <NETWORK> -k ~/.config/solana/<KEYPAIR>.json nex1gkSWtRBheEJuQZMqHhbMG5A45qPU76KqnCZNVHR --final
```
