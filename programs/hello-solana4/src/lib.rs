use anchor_lang::prelude::*;
use anchor_lang::solana_program::{program::invoke, system_instruction};
use anchor_lang::solana_program::log::{sol_log};

use std::collections::HashMap;
// use std::mem::size_of;

declare_id!("Bfp2M6niZQK7U1q5o2f4oqAtUpTM85wqLN8uSQAEmyEU");

const MAX_ORDERS: usize = 100;
const DISCRIMINATOR_SIZE: usize = 8;
const DEPLOYER: Pubkey = pubkey!("Ec72bQ9D9hiNGRGRMvbc7qMSZ9QSg4jE2EzPsibxYKaR");
const MAX_ACCOUNTS: usize = 40;

#[program]
pub mod hello_solana4 {
    use super::*;
    // use chrono::*;

    // ****************** Admin functions ******************

    pub fn initialize_order_book(ctx: Context<InitializeOrderBook>) -> Result<()> {
        let clock: Clock = Clock::get()?;

        let order_book = &mut ctx.accounts.order_book;
        order_book.last_order_id = (clock.slot as u32)/10;
        order_book.bump_seed = ctx.bumps.order_book;
        order_book.authority = *ctx.accounts.signer.key;
        order_book.min_point_change_threshold = 2000;
        order_book.min_transactions_threshold = 5;
        order_book.point_value_in_hundreds_lamports = 700;
        order_book.max_stop_loss_size_inverse = 66;
        order_book.subscription_payment = 100_000_000;
        order_book.reset_payment = 50_000_000;
        
        // msg!("Order book PDA initialized: {}", order_book.key()); // Minimal log
        // msg!("Current authority for OrderBook: {}", order_book.authority.key());

        // 1. Log a static string (zero formatting overhead)
        msg!("Order book PDA initialized: ");
        // 2. Log a public key without formatting machinery
        order_book.key().log();

        msg!("Current authority: ");
        order_book.authority.log();


        // msg!(
        //     "Block timestamp: {}, slot: {}",
        //     // Get block.timestamp
        //     clock.unix_timestamp,
        //     clock.slot,
        // );
        msg!("Block timestamp: ");
        sol_log(&clock.unix_timestamp.to_string());
        msg!("Slot: ");
        sol_log(&clock.slot.to_string());
        
        Ok(())
    }

    pub fn initialize_payout_vault(ctx: Context<InitializePayoutVault>) -> Result<()> {
        let payout_vault = &mut ctx.accounts.payout_vault;
        payout_vault.bump_seed = ctx.bumps.payout_vault;
        
        msg!("Payout vault PDA initialized: ");
        payout_vault.key().log();
        msg!("Balance: ");
        sol_log(&payout_vault.to_account_info().lamports().to_string());
        
        Ok(())
    }

    pub fn set_authority(ctx: Context<SetAuthority>, new_authority: Pubkey) -> Result<()> {
        let order_book = &mut ctx.accounts.order_book;
        
        msg!("Setting new authority for OrderBook");
        msg!("Current authority: ");
        order_book.authority.log();
        msg!("New authority: ");
        new_authority.log();
        
        // The has_one constraint ensures only the current authority can change it
        // Update the authority to the new one
        order_book.authority = new_authority;
                
        Ok(())
    }

    pub fn delete_order_book_account(ctx: Context<DeleteOrderBookAccount>) -> Result<()> {
        let order_book = &ctx.accounts.order_book;
        
        msg!("Deleting OrderBook account with #orders: ");
        sol_log(&order_book.orders.len().to_string());
        msg!("Last order ID: ");
        sol_log(&order_book.last_order_id.to_string());
        msg!("OrderBook authority: ");
        order_book.authority.log();
        msg!("OrderBook PDA: ");
        order_book.key().log();
        
        // The `close = authority` constraint in DeleteOrderBookAccount automatically:
        // 1. Marks the account for deletion
        // 2. Returns the rent lamports to the authority
        // 3. Sets the account discriminator to all 1s
        
        msg!("OrderBook account deleted. Rent returned to: ");
        ctx.accounts.signer.key().log();
        
        Ok(())
    }

    pub fn delete_payout_vault_account(ctx: Context<DeletePayoutVaultAccount>) -> Result<()> {
        let payout_vault = &ctx.accounts.payout_vault;
        // let signer = &mut ctx.accounts.signer;
        let lamports = payout_vault.to_account_info().lamports();
        msg!("PayoutVault balance: ");
        sol_log(&lamports.to_string());
        msg!("PayoutVault PDA: ");
        payout_vault.key().log();
        msg!("Deleting PayoutVault account");
        
        Ok(())
    }

    pub fn drain_payout_vault(ctx: Context<WithdrawFromPayoutVault>) -> Result<()> {
        let payout_vault = &ctx.accounts.payout_vault;
        // let signer = &mut ctx.accounts.signer;
        let lamports = payout_vault.to_account_info().lamports();

        payout_vault.to_account_info().sub_lamports(lamports)?;
        ctx.accounts.signer.to_account_info().add_lamports(lamports)?;
        msg!("Withdrawal of lamports from payout vault to DEPLOYER: ");
        sol_log(&lamports.to_string());
        msg!("Payout vault balance: ");
        sol_log(&payout_vault.to_account_info().lamports().to_string());
        Ok(())
    }

    // ****************** Trader functions ******************


    // pub fn deposit_to_payout_vault<'info>(ctx: Context<'_, '_, '_, 'info, DepositToPayoutVault<'info>>) -> Result<()> {
    pub fn deposit_to_payout_vault<'info>(ctx: Context<'info, DepositToPayoutVault<'info>>) -> Result<()> {
        let payout_vault = &mut ctx.accounts.payout_vault;
        let order_book = &mut ctx.accounts.order_book;
        
        let instruction = system_instruction::transfer(
            &ctx.accounts.payer.key(),
            &payout_vault.key(),
            order_book.subscription_payment,
        );
        invoke(
            &instruction,
            &[
                ctx.accounts.payer.to_account_info(),
                payout_vault.to_account_info(),
                ctx.accounts.system_program.to_account_info(),
            ],
        )?;

        if let None = order_book.accounts.iter().find(|x| x.key() == *ctx.accounts.payer.key) {
            order_book.accounts.push(*ctx.accounts.payer.key);
        } else {
            return err!(Error::AccountAlreadySubscribed);
        }

        // let cpi_context = CpiContext::new(
        //     ctx.accounts.system_program.to_account_info(),
        //     system_program::Transfer {
        //         from: ctx.accounts.payer.to_account_info().clone(),
        //         to: payout_vault.to_account_info().clone(),
        //     },
        // );
        // system_program::transfer(cpi_context, ctx.accounts.order_book.subscription_payment)?;

        Ok(())
    }


    // pub fn reset_account<'info>(ctx: Context<'_, '_, '_, 'info, DepositToPayoutVault<'info>>) -> Result<()> {
    pub fn reset_account<'info>(ctx: Context<'info, DepositToPayoutVault<'info>>) -> Result<()> {
        let payout_vault = &mut ctx.accounts.payout_vault;
        let order_book = &mut ctx.accounts.order_book;

        if let None = order_book.accounts.iter().find(|x| x.key() == *ctx.accounts.payer.key) {
            return err!(Error::NoSubscription);
        }
        
        let instruction = system_instruction::transfer(
            &ctx.accounts.payer.key(),
            &payout_vault.key(),
            order_book.reset_payment,
        );
        invoke(
            &instruction,
            &[
                ctx.accounts.payer.to_account_info(),
                payout_vault.to_account_info(),
                ctx.accounts.system_program.to_account_info(),
            ],
        )?;

        order_book.orders.retain(|order| order.account != *ctx.accounts.payer.key);

        Ok(())
    }


    pub fn submit_order(ctx: Context<OrderBookAccount>,
        symbol: u16,
        order_direction: OrderDirection,
        order_type: OrderType,
        price: u32,
        stop_loss: u32,
        take_profit: u32) -> Result<()> {

        let order_book = &mut ctx.accounts.order_book;
        if let None = order_book.accounts.iter().find(|x| x.key() == *ctx.accounts.signer.key) {
            return err!(Error::NoSubscription);
        }
            
        require!(order_type == OrderType::Market || order_type == OrderType::Limit || order_type == OrderType::Stop, Error::OrderIncorrect);
        let mut final_stop_loss = stop_loss;

        if order_type == OrderType::Market {
            if take_profit > 0 && stop_loss > 0 {
                let buffer = (stop_loss+take_profit) / 5000;
                if order_direction == OrderDirection::Long {
                    require!(take_profit > stop_loss + buffer, Error::OrderIncorrect);
                } else {
                    require!(stop_loss > take_profit + buffer, Error::OrderIncorrect);
                }
            }
        } else {
            require!(price > 0, Error::OrderIncorrect);
            let stop_loss_size = price / order_book.max_stop_loss_size_inverse as u32;
            let buffer = price / 5000;
            if order_direction == OrderDirection::Long {
                let max_stop_loss_long = price - stop_loss_size;
                require!(take_profit == 0 || take_profit > price + buffer, Error::OrderIncorrect);
                if final_stop_loss == 0 {
                    final_stop_loss = max_stop_loss_long;
                } else {
                    require!(final_stop_loss < price - buffer && final_stop_loss >= max_stop_loss_long, Error::OrderIncorrect);
                }
            } else {
                let max_stop_loss_short = price + stop_loss_size;
                require!(take_profit == 0 || take_profit < price - buffer, Error::OrderIncorrect);
                if final_stop_loss == 0 {
                    final_stop_loss = max_stop_loss_short;
                } else {
                    require!(final_stop_loss > price + buffer && final_stop_loss <= max_stop_loss_short, Error::OrderIncorrect);
                }
            }
        }

        let last_order_id = order_book.last_order_id + 1;               //.checked_add(1).unwrap()
        let timestamp = Clock::get()?.unix_timestamp;
        
        order_book.orders.push(Order {
            order_id: last_order_id,
            account: *ctx.accounts.signer.key,
            symbol,
            order_direction,
            order_type,
            price: if order_type == OrderType::Market { 0 } else { price },
            stop_loss: final_stop_loss,
            take_profit,
            open_price: 0,
            close_price: 0,
            order_timestamp: timestamp,
            order_status: OrderStatus::Submitted,
            transaction_open_timestamp: 0,
            transaction_close_timestamp: 0,
        }
        );
        
        order_book.last_order_id = last_order_id;
        
        emit!(OrderEvent {
            order_id: last_order_id,
            symbol,
            order_direction,
            order_type,
            price,
            stop_loss,
            take_profit,
            order_timestamp: timestamp,
            order_status: OrderStatus::Submitted,
            account:*ctx.accounts.signer.key
        });

        Ok(())
    }

    pub fn cancel_or_close_order(ctx: Context<OrderBookAccount>, order_id: u32) -> Result<()> {
        
        let order_book = &mut ctx.accounts.order_book;
        // let timestamp = Clock::get()?.unix_timestamp;
        
        for order in order_book.orders.iter_mut() {
            if order.order_id==order_id {

                require!(order.account==*ctx.accounts.signer.key, Error::Unauthorized);
                
                require!(order.order_status == OrderStatus::Submitted || order.order_status == OrderStatus::Pending || order.order_status == OrderStatus::Filled, Error::OrderStatusIncorrect);
                order.order_status = OrderStatus::Closing;

                emit!(CancelOrCloseOrderEvent {
                    order_id: order.order_id,
                    symbol: order.symbol,
                });

                return Ok(())
            }
        
        }

        msg!("Order not found: ");
        sol_log(&order_id.to_string());
        err!(Error::OrderNotFound)
    }

    pub fn request_payout(ctx: Context<OrderBookAccount>) -> Result<()> {
        let order_book = &mut ctx.accounts.order_book;
        let mut total_profit: i32 = 0;
        let mut eligible_transactions: u32 = 0;
        for order in order_book.orders.iter() {
            if order.account == *ctx.accounts.signer.key {
                if order.order_status == OrderStatus::Closed {
                    let profit: i32 = if order.order_direction == OrderDirection::Long {
                                            order.close_price as i32 - order.open_price as i32
                                        } else {
                                            order.open_price as i32 - order.close_price as i32
                                        };
                    eligible_transactions += if profit >= order_book.min_point_change_threshold as i32 { 1 } else { 0 };
                    total_profit += profit;

                } else if order.order_status == OrderStatus::Pending || order.order_status == OrderStatus::Submitted || order.order_status == OrderStatus::Closing || order.order_status == OrderStatus::Filled {
                    return err!(Error::NotAllOrdersClosed);
                }
            }
        }
        if eligible_transactions < order_book.min_transactions_threshold as u32 || total_profit < order_book.min_point_change_threshold as i32 {
            return err!(Error::PayoutConditionsNotMet);
        }

        emit!(PayoutRequestedEvent {
            account: *ctx.accounts.signer.key,
        });

        // **ctx
        //     .accounts
        //     .payout_vault
        //     .to_account_info()
        //     .try_borrow_mut_lamports()? -= (*profit) as u64 *order_book.point_value_in_hundreds_lamports as u64 *90;
        // **ctx
        //     .accounts
        //     .signer
        //     .to_account_info()
        //     .try_borrow_mut_lamports()? += (*profit) as u64 *order_book.point_value_in_hundreds_lamports as u64 *90;
        
        Ok(())
    }



    pub fn cancel_own_subscription(ctx: Context<OrderBookAccount>) -> Result<()> {
        let order_book = &mut ctx.accounts.order_book;
        order_book.accounts.retain(|x| x.key() != *ctx.accounts.signer.key);
        Ok(())
    }

    // ****************** Middleware functions ******************

    pub fn update_transaction_on_pending(ctx: Context<UpdateOrderBookAccount>, order_id: u32) -> Result<()> {
        
        let order_book = &mut ctx.accounts.order_book;

        for order in order_book.orders.iter_mut() {
            if order.order_id==order_id {
                
                require!(order.order_status == OrderStatus::Submitted || order.order_status == OrderStatus::Closing, Error::OrderStatusIncorrect);

                if order.order_status == OrderStatus::Closing {
                    emit!(CancelOrCloseOrderEvent {
                        order_id: order.order_id,
                        symbol: order.symbol,
                    });
                } else {
                    order.order_status = OrderStatus::Pending;
                    // order.stop_loss = stop_loss;
                }
                return Ok(())
            }
        
        }
        msg!("Order not found: ");
        sol_log(&order_id.to_string());
        err!(Error::OrderNotFound)
//				panic!("Order {order_id} not found")
    }

    pub fn update_transaction_on_filled(ctx: Context<UpdateOrderBookAccount>,
        order_id: u32,
        open_price: u32,
        stop_loss: u32,
        transaction_open_timestamp: u32) -> Result<()> {
        
            let order_book = &mut ctx.accounts.order_book;
            for order in order_book.orders.iter_mut() {
                if order.order_id==order_id {
                    require!(order.order_status == OrderStatus::Submitted || order.order_status == OrderStatus::Pending || order.order_status == OrderStatus::Closing, Error::OrderStatusIncorrect);
                    order.open_price = open_price;
                    order.transaction_open_timestamp = transaction_open_timestamp;
                    if order.order_type == OrderType::Market {
                        order.stop_loss = stop_loss;
                    }
                    if order.order_status == OrderStatus::Closing {
                        emit!(CancelOrCloseOrderEvent {
                            order_id: order.order_id,
                            symbol: order.symbol,
                        });
                    } else {
                        order.order_status = OrderStatus::Filled;
                    }
                    return Ok(())
                }
            
            }
            msg!("Order not found: ");
            sol_log(&order_id.to_string());
            err!(Error::OrderNotFound)
//				panic!("Order {order_id} not found")
    }

    pub fn update_transaction_on_closed(ctx: Context<UpdateOrderBookAccount>,
        order_id: u32,
        close_price: u32,
        transaction_close_timestamp: u32) -> Result<()> {
        
            let order_book = &mut ctx.accounts.order_book;

            for order in order_book.orders.iter_mut() {
                if order.order_id==order_id {
                    require!(order.order_status == OrderStatus::Filled || order.order_status == OrderStatus::Closing, Error::OrderStatusIncorrect);
                    order.close_price = close_price;
                    order.transaction_close_timestamp = transaction_close_timestamp;
                    order.order_status = OrderStatus::Closed;
                    return Ok(())
                }
            
            }
           msg!("Order not found: ");
           sol_log(&order_id.to_string());
            err!(Error::OrderNotFound)
//				panic!("Order {order_id} not found")
    }

    pub fn update_transaction_on_canceled(ctx: Context<UpdateOrderBookAccount>, order_id: u32) -> Result<()> {
        
        let order_book = &mut ctx.accounts.order_book;
            for order in order_book.orders.iter_mut() {
                if order.order_id==order_id {
                    require!(order.order_status == OrderStatus::Closing, Error::OrderStatusIncorrect);
                    order.order_status = OrderStatus::Canceled;
                    return Ok(())
                }
            
            }
           msg!("Order not found: ");
           sol_log(&order_id.to_string());
            err!(Error::OrderNotFound)
//				panic!("Order {order_id} not found")
    }

    pub fn update_transaction_on_rejected(ctx: Context<UpdateOrderBookAccount>, order_id: u32) -> Result<()> {
        
        let order_book = &mut ctx.accounts.order_book;
        for order in order_book.orders.iter_mut() {
            if order.order_id==order_id {
                require!(order.order_status == OrderStatus::Submitted, Error::OrderStatusIncorrect);
                order.order_status = OrderStatus::Rejected;
                return Ok(())
            }
        
        }
       msg!("Order not found: ");
       sol_log(&order_id.to_string());
        err!(Error::OrderNotFound)
//				panic!("Order {order_id} not found")
    }

    pub fn update_transaction_on_expired(ctx: Context<UpdateOrderBookAccount>, order_id: u32) -> Result<()> {
        
        let order_book = &mut ctx.accounts.order_book;
        for order in order_book.orders.iter_mut() {
            if order.order_id==order_id {
                require!(order.order_status == OrderStatus::Submitted || order.order_status == OrderStatus::Pending, Error::OrderStatusIncorrect);
                order.order_status = OrderStatus::Expired;
                return Ok(())
            }
        
        }
       msg!("Order not found: ");
       sol_log(&order_id.to_string());
        err!(Error::OrderNotFound)
//				panic!("Order {order_id} not found")
    }

    pub fn expire_pending_orders(ctx: Context<UpdateOrderBookAccount>) -> Result<()> {
        
        let order_book = &mut ctx.accounts.order_book;
        let mut expired_orders = Vec::new();
        for order in order_book.orders.iter_mut() {
            if order.order_status == OrderStatus::Pending || order.order_status == OrderStatus::Submitted {
                order.order_status = OrderStatus::Expired;
                expired_orders.push(order.order_id);
            }
        }
        if expired_orders.len() > 0 {
            emit!(OrdersExpiredEvent {
                order_ids: expired_orders,
            });
        }
        Ok(())
    }

    pub fn update_order_book_config(ctx: Context<UpdateOrderBookAccount>,
            min_point_change_threshold: u16,
            min_transactions_threshold: u8,
            point_value_in_hundreds_lamports: u16,
            max_stop_loss_size_inverse: u8,
            subscription_payment: u64,
            reset_payment: u64) -> Result<()> {
        let order_book = &mut ctx.accounts.order_book;
        order_book.min_point_change_threshold = min_point_change_threshold;
        order_book.min_transactions_threshold = min_transactions_threshold;
        order_book.point_value_in_hundreds_lamports = point_value_in_hundreds_lamports;
        order_book.max_stop_loss_size_inverse = max_stop_loss_size_inverse;
        order_book.subscription_payment = subscription_payment;
        order_book.reset_payment = reset_payment;
        Ok(())
    }

    // pub fn pay_order_book_accounts<'info>(ctx: Context<'_, '_, '_, 'info, PayOrderBookAccounts<'info>>) -> Result<()> {
    //     let order_book = &mut ctx.accounts.order_book;
    //     let mut map: HashMap<Pubkey, (i32, u32)> = HashMap::new();

    //     for order in order_book.orders.iter() {
    //         if order.order_status == OrderStatus::Closed {
    //             let profit: i32;
    //             if order.order_direction == OrderDirection::Long {
    //                 profit = order.close_price as i32 - order.open_price as i32;
    //             } else {
    //                 profit = order.open_price as i32 - order.close_price as i32;
    //             }
    //             let eligible_transaction: u32 = if profit >= order_book.min_point_change_threshold as i32 { 1 } else { 0 };
    //             let account_key = order.account;
                
    //             if let Some((existing_profit, existing_transactions)) = map.get_mut(&account_key) {
    //                 *existing_profit += profit;
    //                 *existing_transactions += eligible_transaction;
    //             } else {
    //                 map.insert(account_key, (profit, eligible_transaction));
    //             }
    //         }
    //     }

    //     // Process each trader account
    //     // Note: To avoid lifetime conflicts, authority and system_program must also be in remaining_accounts
    //     // let authority_key = *ctx.accounts.authority.key;
    //     // let system_program_key = *ctx.accounts.system_program.key;
        
    //     // // Find authority and system_program in remaining_accounts (required to avoid lifetime issues)
    //     // let authority_account = ctx.remaining_accounts.iter()
    //     //     .find(|acc| acc.key == &authority_key)
    //     //     .ok_or(Error::AuthorityNotFound)?;
    //     // let system_program_account = ctx.remaining_accounts.iter()
    //     //     .find(|acc| acc.key == &system_program_key)
    //     //     .ok_or(Error::SystemProgramNotFound)?;
        
    //     // let accounts_len = ctx.remaining_accounts.len();
    //     // for i in 0..accounts_len {
    //     //     let trader_account = &ctx.remaining_accounts[i];
        
    //     let mut accounts_to_remove = Vec::new();
    //     for trader_account in ctx.remaining_accounts.iter() {
    //         // Skip authority and system_program accounts
    //         // if trader_account.key == &authority_key || trader_account.key == &system_program_key {
    //         //     continue;
    //         // }

    //         let Some((profit, eligible_transactions)) = map.get(&trader_account.key()) else {
    //             msg!("Account {} not found or no closed transactions in order book", trader_account.key());
    //             continue;
    //         };

    //         msg!("Account {}: {} profit, {} eligible transactions", trader_account.key(), profit, eligible_transactions);
    //         if *eligible_transactions >= order_book.min_transactions_threshold as u32 && *profit >= order_book.min_point_change_threshold as i32 {

    //             let payment_amount: u64 = (*profit) as u64 *order_book.point_value_in_hundreds_lamports as u64 *90;             //90% payout

    //             let instruction = system_instruction::transfer(
    //                 &ctx.accounts.authority.key,
    //                 trader_account.key,
    //                 payment_amount,
    //             );

    //             invoke(
    //                 &instruction,
    //                 &[
    //                     ctx.accounts.authority.to_account_info(),
    //                     trader_account.to_account_info(),
    //                     ctx.accounts.system_program.to_account_info(),
    //                 ],
    //             )?;
                
    //             msg!("Account {} was sent a payment of {} lamports", trader_account.key(), payment_amount);
    //             // order_book.orders.retain(|order| order.account != trader_account.key());
    //             accounts_to_remove.push(trader_account.key());
    //         }

    //     }

    //     // order_book.orders.retain(|order| !map.contains_key(&order.account) || map.get(&order.account).unwrap().0 < order_book.min_point_change_threshold as i32 || map.get(&order.account).unwrap().1 < order_book.min_transactions_threshold as u32);
    //     order_book.orders.retain(|order| !accounts_to_remove.contains(&order.account) || order.order_status != OrderStatus::Closed);
    //     // msg!("Expended payment to accounts in amount of {} lamports", total_profit/100); 
    //     Ok(())
    // }


    // pub fn pay_order_book_accounts_if_all_closed<'info>(ctx: Context<'_, '_, '_, 'info, PayOrderBookAccounts<'info>>) -> Result<()> {
    pub fn pay_order_book_accounts_if_all_closed<'info>(ctx: Context<'info, PayOrderBookAccounts<'info>>) -> Result<()> {
        let order_book = &mut ctx.accounts.order_book;
        let mut map: HashMap<Pubkey, (AccountInfo<'info>, i32, u32, bool)> = HashMap::new();

        for order in order_book.orders.iter() {

            if order.order_status != OrderStatus::Closed && order.order_status != OrderStatus::Submitted && order.order_status != OrderStatus::Pending && order.order_status != OrderStatus::Filled && order.order_status != OrderStatus::Closing {
                continue;       // Ignore orders that are not closed, sent to broker, pending, filled, or closing
            }

            let account_key = order.account;

            let remaining_account = ctx.remaining_accounts.iter().find(|acc| acc.key() == account_key);
            if remaining_account.is_some() {

                if order.order_status == OrderStatus::Closed {
                    let profit: i32;
                    if order.order_direction == OrderDirection::Long {
                        profit = order.close_price as i32 - order.open_price as i32;
                    } else {
                        profit = order.open_price as i32 - order.close_price as i32;
                    }
                    let eligible_transaction: u32 = if profit >= order_book.min_point_change_threshold as i32 { 1 } else { 0 };
                    
                    if let Some((_remaining_account, existing_profit, existing_transactions, _all_orders_closed)) = map.get_mut(&account_key) {
                        *existing_profit += profit;
                        *existing_transactions += eligible_transaction;
                    } else {
                        map.insert(account_key, (remaining_account.unwrap().clone(), profit, eligible_transaction, true));
                    }
                } else {
                    // if order.order_status == OrderStatus::Submitted || order.order_status == OrderStatus::Pending || order.order_status == OrderStatus::Filled || order.order_status == OrderStatus::Closing {
                        if let Some((_remaining_account, _existing_profit, _existing_transactions, all_orders_closed)) = map.get_mut(&account_key) {
                            *all_orders_closed = false;
                        } else {
                            map.insert(account_key, (remaining_account.unwrap().clone(), 0, 0, false));
                        }
                    // }
                }
            }
        }

        let mut accounts_not_payable = Vec::new();

        for (account_key, (remaining_account, profit, eligible_transactions, all_orders_closed)) in map.iter() {
            if *all_orders_closed {
                if *eligible_transactions >= order_book.min_transactions_threshold as u32 && *profit >= order_book.min_point_change_threshold as i32 {
                    let payment_amount: u64 = (*profit) as u64 *order_book.point_value_in_hundreds_lamports as u64 *90;
                    let instruction = system_instruction::transfer(
                        &ctx.accounts.authority.key,
                        &account_key,
                        payment_amount,
                    );
    
                    invoke(
                        &instruction,
                        &[
                            ctx.accounts.authority.to_account_info(),
                            remaining_account.clone(),
                            ctx.accounts.system_program.to_account_info(),
                        ],
                    )?;
                    
                    // msg!("Account {} was sent a payment of {} lamports", account_key, payment_amount);
                    emit!(AccountPaidEvent {
                        account: *account_key,
                        amount: payment_amount,
                    });
                    order_book.orders.retain(|order| order.account != *account_key);
                    continue;
                }
            }
            accounts_not_payable.push(*account_key);

        }

        if accounts_not_payable.len() > 0 {
            emit!(AccountsNotPayableEvent {
                accounts: accounts_not_payable,
            });
        }
        Ok(())
    }

    pub fn cancel_subscription(ctx: Context<UpdateOrderBookAccount>) -> Result<()> {
        let order_book = &mut ctx.accounts.order_book;
        for account in ctx.remaining_accounts.iter() {
            order_book.accounts.retain(|acc| *acc != account.key());
        }
        Ok(())
    }

}



// Account Structures


#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub struct Order {
	pub order_id: u32,
    pub account: Pubkey,
    pub symbol: u16,
    pub order_direction: OrderDirection,
    pub order_type: OrderType,
    pub price: u32,
    pub stop_loss: u32,
    pub take_profit: u32,
    pub order_status: OrderStatus,
	pub order_timestamp: i64,
    pub open_price: u32,
    pub close_price: u32,
	pub transaction_open_timestamp: u32,
	pub transaction_close_timestamp: u32,
	
}


#[account]
#[derive(InitSpace)]
pub struct OrderBook {
    #[max_len(MAX_ORDERS)]
    pub orders: Vec<Order>,
    #[max_len(MAX_ACCOUNTS)]
    pub accounts: Vec<Pubkey>,
	pub last_order_id: u32,
    pub bump_seed: u8,
    pub authority: Pubkey,
    pub min_point_change_threshold: u16,
    pub min_transactions_threshold: u8,
    pub point_value_in_hundreds_lamports: u16,
    pub max_stop_loss_size_inverse: u8,
    pub subscription_payment: u64,
    pub reset_payment: u64,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, InitSpace)]
#[borsh(use_discriminant = true)]
pub enum OrderDirection {
    Short = 0,
    Long = 1,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, InitSpace)]
#[borsh(use_discriminant = true)]
pub enum OrderType {
    Market = 0,
    Limit = 1,
    Stop = 2,
    Close = 4,
    CloseFull = 5,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, InitSpace)]
#[borsh(use_discriminant = true)]
pub enum OrderStatus {
    Recorded = 0,
    Submitted = 1,
    Pending = 2,
    Filled = 3,
    PartiallyFilled = 4,
    Closing = 5,
    Closed = 6,
    Rejected = 7,
    Canceled = 8,
    Expired = 9,
}

#[account]
#[derive(InitSpace)]
pub struct PayoutVault {
    pub bump_seed: u8,
}

#[derive(Accounts)]
pub struct DepositToPayoutVault<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        mut,
        seeds = [b"payoutvault"],
        bump = payout_vault.bump_seed
    )]
    pub payout_vault: Account<'info, PayoutVault>,
    #[account(
        mut,
        seeds = [b"orderbook"],
        bump = order_book.bump_seed,
        // has_one = authority @ Error::Unauthorized
        )]
    pub order_book: Account<'info, OrderBook>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct WithdrawFromPayoutVault<'info> {
    #[account(mut, address = DEPLOYER @ Error::Unauthorized)]
    pub signer: Signer<'info>,
    #[account(
        mut,
        seeds = [b"payoutvault"],
        bump = payout_vault.bump_seed
    )]
    pub payout_vault: Account<'info, PayoutVault>,
}

// Deployer Contexts

#[derive(Accounts)]
pub struct InitializeOrderBook<'info> {
    #[account(mut, address = DEPLOYER @ Error::Unauthorized)]
    pub signer: Signer<'info>,
    #[account{
        init,
        payer = signer,
        space = DISCRIMINATOR_SIZE + OrderBook::INIT_SPACE,
        seeds = [b"orderbook"],
        bump
    }]
    pub order_book: Account<'info, OrderBook>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct InitializePayoutVault<'info> {
    #[account(mut, address = DEPLOYER @ Error::Unauthorized)]
    pub signer: Signer<'info>,

    #[account(
        init,
        payer = signer,
        space = DISCRIMINATOR_SIZE + PayoutVault::INIT_SPACE,
        seeds = [b"payoutvault"],
        bump
    )]
    pub payout_vault: Account<'info, PayoutVault>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetAuthority<'info> {
    /// Current authority who has permission to change the authority
    /// The has_one constraint ensures this signer matches order_book.authority
    #[account(mut, address = DEPLOYER @ Error::Unauthorized)]
    pub authority: Signer<'info>,
    #[account(
        mut,
        seeds = [b"orderbook"],
        bump = order_book.bump_seed,
        // has_one = authority @ Error::Unauthorized
        )]
    pub order_book: Account<'info, OrderBook>,
}

#[derive(Accounts)]
pub struct DeleteOrderBookAccount<'info> {
    #[account(mut, address = DEPLOYER @ Error::Unauthorized)]
    pub signer: Signer<'info>,
    #[account(
        mut,
        seeds = [b"orderbook"],
        bump = order_book.bump_seed,
        // has_one = authority @ Error::Unauthorized,
        close = signer)]
    pub order_book: Account<'info, OrderBook>,
}

#[derive(Accounts)]
pub struct DeletePayoutVaultAccount<'info> {
    #[account(mut, address = DEPLOYER @ Error::Unauthorized)]
    pub signer: Signer<'info>,
    #[account(
        mut,
        seeds = [b"payoutvault"],
        bump = payout_vault.bump_seed,
        close = signer)]
    pub payout_vault: Account<'info, PayoutVault>,
}

// #[derive(Accounts)]
// pub struct IncreaseOrderBookSpace<'info> {
//     #[account(mut)]
//     pub signer: Signer<'info>,
//     #[account(
//         mut,
//         seeds = [b"orderbook"],
//         bump = order_book.bump_seed,
//         has_one = authority @ Error::Unauthorized,
//         realloc = new_order_book_space,
//         realloc::payer = signer,
//         realloc::zero = false,
//     )]
//     pub order_book: Account<'info, OrderBook>,
//     #[account(mut)]
//     pub new_order_book_space: usize,
//     pub system_program: Program<'info, System>,
// }

// Trader Contexts

#[derive(Accounts)]
pub struct OrderBookAccount<'info> {
    pub signer: Signer<'info>,
    #[account(
        mut,
        seeds = [b"orderbook"],
        bump = order_book.bump_seed)]
    pub order_book: Account<'info, OrderBook>,
}


// Middleware Contexts

#[derive(Accounts)]
pub struct UpdateOrderBookAccount<'info> {
    pub authority: Signer<'info>,
    #[account(
        mut,
        seeds = [b"orderbook"],
        bump = order_book.bump_seed,
        has_one = authority @ Error::Unauthorized)]
    pub order_book: Account<'info, OrderBook>,
}

#[derive(Accounts)]
pub struct PayOrderBookAccounts<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        mut,
        seeds = [b"orderbook"],
        bump = order_book.bump_seed,
        has_one = authority @ Error::Unauthorized)]
    pub order_book: Account<'info, OrderBook>,
    pub system_program: Program<'info, System>,
}



// ****************** EVENTS ******************


#[event]
pub struct OrderEvent {
	pub order_id: u32,
    pub symbol: u16,
    pub order_direction: OrderDirection,
    pub order_type: OrderType,
    pub price: u32,
    pub stop_loss: u32,
    pub take_profit: u32,
    pub order_timestamp: i64,
    pub order_status: OrderStatus,
    pub account: Pubkey,
}

#[event]
pub struct CancelOrCloseOrderEvent {
    pub order_id: u32,
    pub symbol: u16,
}

#[event]
pub struct OrdersExpiredEvent {
    pub order_ids: Vec<u32>,
}

#[event]
pub struct PayoutRequestedEvent {
    pub account: Pubkey,
}

#[event]
pub struct AccountsNotPayableEvent {
    pub accounts: Vec<Pubkey>,
}

#[event]
pub struct AccountPaidEvent {
    pub account: Pubkey,
    pub amount: u64,
}


// ****************** ERRORS ******************

// An enum for custom error codes
#[error_code]
#[derive(AnchorSerialize, AnchorDeserialize)]
#[borsh(use_discriminant = true)]
pub enum Error {
    #[msg("Order not found.")]
    OrderNotFound,
    #[msg("Order incorrect.")]
    OrderIncorrect,
    #[msg("Order status incorrect.")]
    OrderStatusIncorrect,
    #[msg("Unauthorized.")]
    Unauthorized,
    #[msg("Payout conditions not met.")]
    PayoutConditionsNotMet,
    #[msg("Not all orders are closed.")]
    NotAllOrdersClosed,
    #[msg("No subscription.")]
    NoSubscription,
    #[msg("Account already subscribed.")]
    AccountAlreadySubscribed,
}
