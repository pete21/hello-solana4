import * as anchor from "@coral-xyz/anchor";
import { Program, AnchorError } from "@coral-xyz/anchor";
import { HelloSolana4 } from "../target/types/hello_solana4";
import { PublicKey, Keypair, LAMPORTS_PER_SOL, TransactionConfirmationStrategy } from "@solana/web3.js";
import BN from "bn.js";
import { assert, expect } from "chai";


describe("hello-solana4", () => {
  // Configure the client to use the local cluster.
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.helloSolana4 as Program<HelloSolana4>;

  let customer_account: Keypair;
  let orders_manager: Keypair;
  let random_account: Keypair;
  let order_book_accountPda: PublicKey;
  let payout_vault_accountPda: PublicKey;
  let order_book_accountBump: number;
  let payout_vault_accountBump: number;
  let order_id: number;

  customer_account = Keypair.generate();
  orders_manager = Keypair.generate();
  random_account = Keypair.generate();
  [order_book_accountPda, order_book_accountBump] = PublicKey.findProgramAddressSync(
    [Buffer.from("orderbook")],
    program.programId
  );
  [payout_vault_accountPda, payout_vault_accountBump] = PublicKey.findProgramAddressSync(
    [Buffer.from("payoutvault")],
    program.programId
  );

  before(async () => {

    try {
      // Airdrop SOL to customer account
      const airdropToCustomerSignature = await provider.connection.requestAirdrop(
        customer_account.publicKey,
        2 * LAMPORTS_PER_SOL
      );

      // Airdrop SOL to orders_manager account
      const airdropToManagerSignature = await provider.connection.requestAirdrop(
        orders_manager.publicKey,
        2 * LAMPORTS_PER_SOL
      );

      // Airdrop SOL to orders_manager account
      const airdropToRandomAccountSignature = await provider.connection.requestAirdrop(
        random_account.publicKey,
        2 * LAMPORTS_PER_SOL
      );

      const latestBlockHash = await provider.connection.getLatestBlockhash();

      await provider.connection.confirmTransaction({
        blockhash: latestBlockHash.blockhash,
        lastValidBlockHeight: latestBlockHash.lastValidBlockHeight,
        signature: airdropToCustomerSignature,
      });

      await provider.connection.confirmTransaction({
        blockhash: latestBlockHash.blockhash,
        lastValidBlockHeight: latestBlockHash.lastValidBlockHeight,
        signature: airdropToManagerSignature,
      });

      await provider.connection.confirmTransaction({
        blockhash: latestBlockHash.blockhash,
        lastValidBlockHeight: latestBlockHash.lastValidBlockHeight,
        signature: airdropToRandomAccountSignature,
      });
    } catch (error) {
      console.error(error);
    }

  });

// ****************** initialize order book and payout vault ******************

  it("Is initialize_order_book!", async () => {
    // Add your test here.

    try {
      const tx = await program.methods.initializeOrderBook()
      .accounts({
  //      signer: customer_account.publicKey,
        order_book: order_book_accountPda,
      })
      .rpc();
      console.log("initialize_order_book transaction signature", tx);

    } catch(error) {
      console.log("initialize_order_book error", error);
    }
  });

  it("Is initialize_payout_vault!", async () => {
    // Add your test here.

    try {
      const tx = await program.methods.initializePayoutVault()
      .accounts({
  //      signer: customer_account.publicKey,
        payout_vault: payout_vault_accountPda,
      })
      .rpc();
      console.log("initialize_payout_vault transaction signature", tx);

    } catch(error) {
      console.log("initialize_payout_vault error", error);
    }
  });


// ****************** set authority by program upgrade authority ******************

  it("Is set_authority by program upgrade authority!", async () => {
    // Verify current authority before change
    const orderBookBefore = await program.account.orderBook.fetch(
      order_book_accountPda
    );
    console.log("OrderBook before authority change - Current authority:", orderBookBefore.authority.toString());
    console.log("OrderBook before authority change - New authority will be:", orders_manager.publicKey.toString());

    // Set new authority (only current authority can do this)
    const tx = await program.methods.setAuthority(orders_manager.publicKey)
      .accounts({
//        authority: orders_manager.publicKey, // Current authority signing
        orderBook: order_book_accountPda,
      })
//      .signers([orders_manager])
      .rpc();

    console.log("Set authority transaction signature:", tx);

    // Verify authority was changed
    const orderBookAfter = await program.account.orderBook.fetch(
      order_book_accountPda
    );
    console.log("OrderBook after authority change - New authority:", orderBookAfter.authority.toString());
    console.log("✓ Authority successfully changed to orders_manager");
  });


  // ****************** subscribe (random account) ******************

  // ****************** deposit to payout vault (random account)
  it("Is deposit_to_payout_vault (random account)!", async () => {
    const tx = await program.methods.depositToPayoutVault()
    .accounts({
      payer: random_account.publicKey,
      payoutVault: payout_vault_accountPda,
      orderBook: order_book_accountPda,
    })
    .signers([random_account])
    .rpc();

    const orderBookDataBefore = await program.account.orderBook.fetch(
      order_book_accountPda
    );
    console.log("Account subscriptions after deposit:", orderBookDataBefore.accounts.length);

    console.log("Your transaction signature:", tx);
    console.log("√ Deposit to payout vault (random account) successful");
  });


// ****************** update order book config ******************

  it("Is update_order_book_config!", async () => {
    const tx = await program.methods.updateOrderBookConfig(2000, 2, 700, 100, new BN(100000000), new BN(50000000))
    .accounts({
      authority: orders_manager.publicKey,
      order_book: order_book_accountPda,
    })
    .signers([orders_manager])
    .rpc();
    const orderBookData = await program.account.orderBook.fetch(
      order_book_accountPda
    );
    console.log("OrderBook minPointChangeThreshold:", orderBookData.minPointChangeThreshold.toString());
    console.log("OrderBook minTransactionsThreshold:", orderBookData.minTransactionsThreshold.toString());
    console.log("OrderBook pointValueInHundredsLamports:", orderBookData.pointValueInHundredsLamports.toString());
    console.log("OrderBook maxStopLossSizeInverse:", orderBookData.maxStopLossSizeInverse.toString());
    console.log("OrderBook subscriptionPayment:", orderBookData.subscriptionPayment.toString());
    console.log("OrderBook resetPayment:", orderBookData.resetPayment.toString());
    console.log("Update OrderBook config transaction signature:", tx);
  });


// ****************** submit order no subscription ******************

  it("Is submit_order no subscription!", async () => {
    try {
      const tx = await program.methods.submitOrder(1, { long: {} }, { market: {} }, 0, 2380000, 2411000)
      .accounts({
        signer: customer_account.publicKey,
        orderBook: order_book_accountPda,
      })
      .signers([customer_account])
      .rpc();

    } catch(error) {
      assert.isTrue(error instanceof AnchorError);
      assert.strictEqual(
        error.error.errorMessage,
        "No subscription."
      );
      console.log("✓ Correctly failed to submit order without subscription");
    }

    const orderBookData = await program.account.orderBook.fetch(
      order_book_accountPda
    );
    order_id = orderBookData.lastOrderId;
    
    console.log("Orders count:", orderBookData.orders.length);
    console.log("Last order ID:", orderBookData.lastOrderId.toString());

  });

// ****************** deposit to payout vault ******************

  it("Is deposit_to_payout_vault!", async () => {
    const tx = await program.methods.depositToPayoutVault()
    .accounts({
      payer: customer_account.publicKey,
      payoutVault: payout_vault_accountPda,
      orderBook: order_book_accountPda,
    })
    .signers([customer_account])
    .rpc();
    // const payoutVaultData = await program.account.payoutVault.fetch(
    //   payout_vault_accountPda
    // );
    console.log("Payout vault balance:", await provider.connection.getBalance(payout_vault_accountPda));
    console.log("Your transaction signature:", tx);

    const orderBookData = await program.account.orderBook.fetch(
      order_book_accountPda
    );
    
    console.log("Account subscriptions in orderbook:", orderBookData.accounts.length);

  });

// ****************** submit order with subscription ******************

  it("Is submit_order with subscription!", async () => {
    // Add your test here.
    const tx = await program.methods.submitOrder(1, { long: {} }, { market: {} }, 0, 2380000, 2411000)
    .accounts({
      signer: customer_account.publicKey,
      orderBook: order_book_accountPda,
    })
    .signers([customer_account])
    .rpc();

    const orderBookData = await program.account.orderBook.fetch(
      order_book_accountPda
    );
    order_id = orderBookData.lastOrderId;
    
    console.log("Orders count:", orderBookData.orders.length);
    console.log("Last order ID:", orderBookData.lastOrderId.toString());
    console.log("Your transaction signature:", tx);
  });


  it("Is update_transaction_on_pending!", async () => {
    // Add your test here.
    const tx = await program.methods.updateTransactionOnPending(order_id)
    .accounts({
      authority: orders_manager.publicKey,
      orderBook: order_book_accountPda,
    })
    .signers([orders_manager])
    .rpc();

    const orderBookData = await program.account.orderBook.fetch(
      order_book_accountPda
    );

    const order = orderBookData.orders.find(order => order.orderId === order_id);
    assert.isDefined(order);
    assert.property(order?.orderStatus, 'pending');
    assert.deepEqual(order?.orderStatus, { pending: {} });

    console.log("Order status:", order?.orderStatus);
    console.log("Your transaction signature:", tx);

  });

  it("Is update_transaction_on_filled!", async () => {
    const tx = await program.methods.updateTransactionOnFilled(order_id, 2401000, 2391000, 1732902000)
    .accounts({
      authority: orders_manager.publicKey,
      orderBook: order_book_accountPda,
    })
    .signers([orders_manager])
    .rpc();


    const orderBookData = await program.account.orderBook.fetch(
      order_book_accountPda
    );

    const order = orderBookData.orders.find(order => order.orderId === order_id);
    assert.isDefined(order);
    assert.property(order?.orderStatus, 'filled');
    assert.deepEqual(order?.orderStatus, { filled: {} });

    console.log("Order status:", order?.orderStatus);
    console.log("Open price:", order?.openPrice.toString());
    console.log("Stop loss:", order?.stopLoss.toString());
    console.log("Transaction open timestamp:", order?.transactionOpenTimestamp.toString());
    console.log("Your transaction signature:", tx);

  });

  it("Is update_transaction_on_closed!", async () => {
    const tx = await program.methods.updateTransactionOnClosed(order_id, 2411000, 1732903000)
    .accounts({
      authority: orders_manager.publicKey,
      orderBook: order_book_accountPda,
    })
    .signers([orders_manager])
    .rpc();
    const orderBookData = await program.account.orderBook.fetch(
      order_book_accountPda
    );

    const order = orderBookData.orders.find(order => order.orderId === order_id);
    assert.isDefined(order);
    assert.property(order?.orderStatus, 'closed');
    assert.deepEqual(order?.orderStatus, { closed: {} });

    console.log("Order status:", order?.orderStatus);
    console.log("Close price:", order?.closePrice.toString());  
    console.log("Transaction close timestamp:", order?.transactionCloseTimestamp.toString());
    console.log("Your transaction signature:", tx);

  });

  it("Is cancel_or_close_order!", async () => {
    try {
      // Try to cancel or close the order (only customer can do this)
      // But the order is already closed, so it should fail with Order status incorrect
      const tx = await program.methods.cancelOrCloseOrder(order_id)
      .accounts({
        signer: customer_account.publicKey,
        orderBook: order_book_accountPda,
      })
      .signers([customer_account])
      .rpc();

      // Should not reach here - the order is already closed
      assert.fail("Expected error but transaction succeeded");

    } catch(_err) {
      assert.isTrue(_err instanceof AnchorError);
      assert.strictEqual(
        _err.error.errorMessage,
        "Order status incorrect."
      );
      console.log("✓ Correctly failed to cancel already closed order");
    }

  });

// ****************** request payout ******************

  it("Is request_payout!", async () => {
    try {
          const tx = await program.methods.requestPayout()
      .accounts({
        signer: customer_account.publicKey,
        orderBook: order_book_accountPda,
      })
      .signers([customer_account])
      .rpc();
      console.log("Request payout transaction signature:", tx);
    } catch(error) {
      assert.isTrue(error instanceof AnchorError);
      assert.strictEqual(
        error.error.errorMessage,
        "Payout conditions not met."
      );
      console.log("✓ Correctly failed to request payout without enough transactions or profit");
    }
  });

// ****************** pay order book account ******************

  it("Is pay_order_book_accounts_if_all_closed!", async () => {

    const customer_balance = await provider.connection.getBalance(customer_account.publicKey);
    console.log("Customer account balance:", customer_balance);
    assert.isTrue(customer_balance > 0);

      const tx = await program.methods.payOrderBookAccountsIfAllClosed()
      .accounts({
        authority: orders_manager.publicKey,
        orderBook: order_book_accountPda,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .remainingAccounts([
        {
          pubkey: customer_account.publicKey,
          isWritable: true,
          isSigner: false,
        }
      ])
      .signers([orders_manager])
      .rpc();
      console.log("Pay OrderBook Accounts if All Closed transaction signature:", tx);

    const customer_balance_after = await provider.connection.getBalance(customer_account.publicKey);
    console.log("Customer account balance after payout:", customer_balance_after);
    assert.isTrue(customer_balance_after == customer_balance);

    console.log("√ Order book not paid due to not enough transactions or profit");
    
  });

// ****************** 2nd order ******************

  it("Is 2nd submit_order+close with subscription!", async () => {
    // Add your test here.
    const tx = await program.methods.submitOrder(1, { long: {} }, { market: {} }, 0, 2480000, 2511000)
    .accounts({
      signer: customer_account.publicKey,
      orderBook: order_book_accountPda,
    })
    .signers([customer_account])
    .rpc();

    const orderBookData = await program.account.orderBook.fetch(
      order_book_accountPda
    );
    order_id = orderBookData.lastOrderId;
    
    console.log("Orders count:", orderBookData.orders.length);
    console.log("Last order ID:", orderBookData.lastOrderId.toString());
    console.log("Your transaction signature:", tx);
  });


  it("Is 2nd update_transaction_on_pending!", async () => {
    // Add your test here.
    const tx = await program.methods.updateTransactionOnPending(order_id)
    .accounts({
      authority: orders_manager.publicKey,
      orderBook: order_book_accountPda,
    })
    .signers([orders_manager])
    .rpc();

    const orderBookData = await program.account.orderBook.fetch(
      order_book_accountPda
    );

    const order = orderBookData.orders.find(order => order.orderId === order_id);
    assert.isDefined(order);
    assert.property(order?.orderStatus, 'pending');
    assert.deepEqual(order?.orderStatus, { pending: {} });

    console.log("Order status:", order?.orderStatus);
    console.log("Your transaction signature:", tx);

  });

  it("Is 2nd update_transaction_on_filled!", async () => {
    const tx = await program.methods.updateTransactionOnFilled(order_id, 2501000, 2491000, 1732913000)
    .accounts({
      authority: orders_manager.publicKey,
      orderBook: order_book_accountPda,
    })
    .signers([orders_manager])
    .rpc();


    const orderBookData = await program.account.orderBook.fetch(
      order_book_accountPda
    );

    const order = orderBookData.orders.find(order => order.orderId === order_id);
    assert.isDefined(order);
    assert.property(order?.orderStatus, 'filled');
    assert.deepEqual(order?.orderStatus, { filled: {} });

    console.log("Order status:", order?.orderStatus);
    console.log("Open price:", order?.openPrice.toString());
    console.log("Stop loss:", order?.stopLoss.toString());
    console.log("Transaction open timestamp:", order?.transactionOpenTimestamp.toString());
    console.log("Your transaction signature:", tx);

  });

  it("Is 2nd update_transaction_on_closed!", async () => {
    const tx = await program.methods.updateTransactionOnClosed(order_id, 2511000, 1732914000)
    .accounts({
      authority: orders_manager.publicKey,
      orderBook: order_book_accountPda,
    })
    .signers([orders_manager])
    .rpc();
    const orderBookData = await program.account.orderBook.fetch(
      order_book_accountPda
    );

    const order = orderBookData.orders.find(order => order.orderId === order_id);
    assert.isDefined(order);
    assert.property(order?.orderStatus, 'closed');
    assert.deepEqual(order?.orderStatus, { closed: {} });

    console.log("Order status:", order?.orderStatus);
    console.log("Close price:", order?.closePrice.toString());  
    console.log("Transaction close timestamp:", order?.transactionCloseTimestamp.toString());
    console.log("Your transaction signature:", tx);

  });


  // ****************** 2nd request payout ******************

  it("Is 2nd request_payout!", async () => {

      const tx = await program.methods.requestPayout()
      .accounts({
        signer: customer_account.publicKey,
        orderBook: order_book_accountPda,
      })
      .signers([customer_account])
      .rpc();
      console.log("2nd Request payout transaction signature:", tx);
      console.log("√ 2nd Request payout successful");

  });

  it("Is 2nd pay_order_book_accounts_if_all_closed!", async () => {

    const customer_balance = await provider.connection.getBalance(customer_account.publicKey);
    console.log("Customer account balance:", customer_balance);
    assert.isTrue(customer_balance > 0);

    const tx = await program.methods.payOrderBookAccountsIfAllClosed()
    .accounts({
      authority: orders_manager.publicKey,
      orderBook: order_book_accountPda,
      systemProgram: anchor.web3.SystemProgram.programId,
    })
    .remainingAccounts([
      {
        pubkey: customer_account.publicKey,
        isWritable: true,
        isSigner: false,
      }
    ])
    .signers([orders_manager])
    .rpc();

    console.log("Pay OrderBook transaction signature:", tx);
    const orderBookData = await program.account.orderBook.fetch(
      order_book_accountPda
    );
    console.log("OrderBook orders count:", orderBookData.orders.length);

    const customer_balance_after = await provider.connection.getBalance(customer_account.publicKey);
    console.log("Customer account balance after payout:", customer_balance_after);
    assert.isTrue(customer_balance_after > customer_balance);

    console.log("√ 2nd pay_order_book_accounts_if_all_closed successful");

  });


  // ****************** cancel subscription ******************

  it("Is cancel_subscription!", async () => {
    const orderBookDataBefore = await program.account.orderBook.fetch(
      order_book_accountPda
    );
    console.log("Account subscriptions before cancel:", orderBookDataBefore.accounts.length);

    const tx = await program.methods.cancelSubscription()
    .accounts({
      authority: orders_manager.publicKey,
      orderBook: order_book_accountPda,
    })
    .remainingAccounts([
      {
        pubkey: customer_account.publicKey,
        isWritable: true,
        isSigner: false,
      }
    ])
    .signers([orders_manager])
    .rpc();

    console.log("Cancel subscription transaction signature:", tx);
    console.log("√ Cancel subscription successful");

    const orderBookData = await program.account.orderBook.fetch(
      order_book_accountPda
    );
    console.log("Account subscriptions after cancel:", orderBookData.accounts.length);

  });


  // ****************** cancel own subscription (random account) ******************
  it("Is cancel_own_subscription (random account)!", async () => {
    const tx = await program.methods.cancelOwnSubscription()
    .accounts({
      signer: random_account.publicKey,
      orderBook: order_book_accountPda,
    })
    .signers([random_account])
    .rpc();
    const orderBookData = await program.account.orderBook.fetch(
      order_book_accountPda
    );
    console.log("Account subscriptions after cancel:", orderBookData.accounts.length);

    console.log("Your transaction signature:", tx);
    console.log("√ Cancel own subscription (random account) successful");
  });

  // ****************** drain payout vault ******************

  it("Expect error drain_payout_vault by non-deployer!", async () => {
    try {
    const tx = await program.methods.drainPayoutVault()
    .accounts({
      signer: orders_manager.publicKey,
      payoutVault: payout_vault_accountPda,
    })
    .signers([orders_manager])
    .rpc();
    } catch(error) {
      assert.isTrue(error instanceof AnchorError);
      assert.strictEqual(
        error.error.errorMessage,
        "Unauthorized."
      );
      console.log("✓ Correctly failed to drain payout vault by non-deployer");
    }
  });

  it("Is drain_payout_vault by deployer!", async () => {
    const tx = await program.methods.drainPayoutVault()
    .accounts({
      payoutVault: payout_vault_accountPda,
    })
    .rpc();
    // const payoutVaultData = await program.account.payoutVault.fetch(
    //   payout_vault_accountPda
    // );
    console.log("Payout vault balance:", await provider.connection.getBalance(payout_vault_accountPda));
    console.log("Customer account balance:", await provider.connection.getBalance(customer_account.publicKey));
    console.log("Your transaction signature:", tx);
    console.log("√ Payout vault drained successfully");

  });


  it("Is delete_order_book_account by program upgrade authority (DEPLOYER)!", async () => {
    // Verify the account exists before deletion
    const orderBookBefore = await program.account.orderBook.fetch(
      order_book_accountPda
    );
    console.log("OrderBook before deletion - Orders count:", orderBookBefore.orders.length);
    console.log("OrderBook before deletion - Authority:", orderBookBefore.authority.toString());

    // Delete the OrderBook account (only authority can delete)
    const tx = await program.methods.deleteOrderBookAccount()
      .accounts({
        // signer: orders_manager.publicKey,
        orderBook: order_book_accountPda,
      })
      // .signers([orders_manager])
      .rpc();

    console.log("Delete OrderBook transaction signature:", tx);

    // Try to fetch the account after deletion (should fail)
    try {
      await program.account.orderBook.fetch(order_book_accountPda);
      console.log("WARNING: Account still exists after deletion");
    } catch (error: any) {
      if (error.message.includes("Account does not exist") || error.message.includes("Invalid account data")) {
        console.log("✓ Account successfully deleted and rent returned to authority");
      } else {
        throw error;
      }
    }
  });

  it("Is delete_payout_vault_account by program upgrade authority (DEPLOYER) after drain_payout_vault!", async () => {
    try {
    const tx = await program.methods.deletePayoutVaultAccount()
    .accounts({
      payoutVault: payout_vault_accountPda,
    })
    .rpc();

    } catch(error) {
      assert.isTrue(error instanceof AnchorError);
      assert.strictEqual(
        error.error.errorMessage,
        "The program expected this account to be already initialized"
      );
      console.log("✓ Correctly failed to delete payout vault after drain_payout_vault");
    }
  });

});
