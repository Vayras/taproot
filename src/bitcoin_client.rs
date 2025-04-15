#![allow(unused_variables)]
use bitcoin::{address, secp256k1::{Keypair, Secp256k1}, Network, XOnlyPublicKey};

//master node 
// purpose node  = p2pk/p2wpkh/p2sh/p2tr
//cointype = testnet/mainnet/regnet
//receive address

pub fn generate_wallet(){

   let elliptic_curve_fun = Secp256k1::new();
   let network: Network = Network::Testnet4;

   let (secret_key, public_key) = elliptic_curve_fun.generate_keypair(&mut rand::thread_rng());

   let key_pair = Keypair::from_secret_key(&elliptic_curve_fun, &secret_key);

   let (x_only_public_key,parity) = XOnlyPublicKey::from_keypair(&key_pair);

   let taproot_address = address::Address::p2tr(&elliptic_curve_fun, x_only_public_key, None, network);
   let segwit_address =  address::Address::p2wpkh(&bitcoin::CompressedPublicKey(public_key), network);

   println!("taproot address {:#?}", taproot_address );
   println!("segwit address {:#?}", segwit_address );
}