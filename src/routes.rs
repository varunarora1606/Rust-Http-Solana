use std::str::FromStr;

use actix_web::{HttpResponse, web::Json};
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use serde_json::json;
use solana_sdk::{
    pubkey::Pubkey,
    signature::{Keypair, Signature},
    signer::Signer,
};
use solana_system_interface::instruction as system_instruction;
use spl_associated_token_account_interface::address::get_associated_token_address;
use spl_token_interface::instruction;

use crate::{
    outputs::{error_response, success_response},
    request::{
        CreateTokenReq, MintTokenReq, SendSolReq, SendTokenReq, SignMessageReq, VerifyMessageReq,
    },
};

pub async fn generate_keypair() -> HttpResponse {
    let keypair = Keypair::new();
    let pubkey = bs58::encode(keypair.pubkey().to_bytes()).into_string();
    let secret = bs58::encode(keypair.to_bytes()).into_string();

    success_response(json!({
        "pubkey": pubkey,
        "secret": secret
    }))
}

pub async fn create_token(req: Json<CreateTokenReq>) -> HttpResponse {
    if req.mint_authority.is_empty() || req.mint.is_empty() {
        return error_response("Some fields are missing");
    }

    let mint_authority = match Pubkey::from_str(&req.mint_authority) {
        Ok(pubkey) => pubkey,
        Err(_) => return error_response("Enter a valid mint authority address"),
    };
    let mint = match Pubkey::from_str(&req.mint) {
        Ok(pubkey) => pubkey,
        Err(_) => return error_response("Enter a valid mint address"),
    };

    let ix = match instruction::initialize_mint(
        &spl_token::id(),
        &mint,
        &mint_authority,
        None,
        req.decimals,
    ) {
        Ok(ix) => ix,
        Err(_) => return error_response("Failed to create initialize mint instruction"),
    };

    let accounts: Vec<serde_json::Value> = ix
        .accounts
        .iter()
        .map(|acc| {
            json!({
                "pubkey": acc.pubkey.to_string(),
                "is_writable": acc.is_writable,
                "is_signer": acc.is_signer
            })
        })
        .collect();

    let ix_data = BASE64.encode(&ix.data);
    success_response(json!({
        "success": true,
        "data": {
            "program_id": ix.program_id.to_string(),
            "accounts": accounts,
            "instruction_data": ix_data
        }
    }))
}

pub async fn mint_token(req: Json<MintTokenReq>) -> HttpResponse {
    if req.mint.is_empty() || req.authority.is_empty() || req.destination.is_empty() {
        return error_response("Some fields are missing");
    }

    if req.amount > !0 {
        return error_response("Amount should be greater than 0");
    }

    let mint = match Pubkey::from_str(&req.mint) {
        Ok(mint) => mint,
        Err(_) => return error_response("Enter a vaild mint address"),
    };
    let authority = match Pubkey::from_str(&req.authority) {
        Ok(authority) => authority,
        Err(_) => return error_response("Enter a vaild authority address"),
    };
    let destination = match Pubkey::from_str(&req.destination) {
        Ok(destination) => destination,
        Err(_) => return error_response("Enter a vaild mint address"),
    };

    let ix = match instruction::mint_to(
        &spl_token::id(),
        &mint,
        &destination,
        &authority,
        &[],
        req.amount,
    ) {
        Ok(ix) => ix,
        Err(_) => return error_response("Failed to create mint to instruction"),
    };

    let accounts: Vec<serde_json::Value> = ix
        .accounts
        .iter()
        .map(|acc| {
            json!({
                "pubKey": acc.pubkey.to_string(),
                "is_writable": acc.is_writable,
                "is_signer": acc.is_signer
            })
        })
        .collect();

    let ix_data = BASE64.encode(ix.data);

    success_response(json!({
        "accounts": accounts,
        "instruction_data": ix_data,
        "program_id": ix.program_id
    }))
}

pub async fn sign_message(req: Json<SignMessageReq>) -> HttpResponse {
    if req.message.is_empty() || req.secret.is_empty() {
        return error_response("Some fields are missing");
    }

    let secret_bytes = match bs58::decode(&req.secret).into_vec() {
        Ok(bytes) => bytes,
        Err(_) => return error_response("error"),
    };
    let secret = match Keypair::try_from(secret_bytes.as_slice()) {
        Ok(secret) => secret,
        Err(_) => return error_response("Enter a valid secret address"),
    };

    let signature = secret.sign_message(req.message.as_bytes());

    let signed_msg = BASE64.encode(signature.as_ref());

    success_response(json!({
        "signature": signed_msg,
        "public_key": secret.pubkey().to_string(),
        "message": req.message,
    }))
}

pub async fn verify_message(req: Json<VerifyMessageReq>) -> HttpResponse {
    if req.message.is_empty() || req.pubkey.is_empty() || req.signature.is_empty() {
        return error_response("Some fields are missing");
    }

    let pubkey = match Pubkey::from_str(&req.pubkey) {
        Ok(pubkey) => pubkey,
        Err(_) => return error_response("Enter a valid pubkey address"),
    };

    let sign_bytes = match BASE64.decode(&req.signature) {
        Ok(sign_bytes) => sign_bytes,
        Err(_) => return error_response("Failed to decode signature into bytes"),
    };
    let sign = match Signature::try_from(sign_bytes) {
        Ok(signature) => signature,
        Err(_) => return error_response("Enter a valid signature"),
    };

    let verify = sign.verify(&pubkey.to_bytes(), req.message.as_bytes());

    if verify == false {
        return error_response("Signature not valid");
    }

    success_response(json!({
        "valid": true,
        "message": req.message,
        "pubkey": req.pubkey
    }))
}

pub async fn send_sol(req: Json<SendSolReq>) -> HttpResponse {
    if req.from.is_empty() || req.to.is_empty() {
        return error_response("Some fields are missing");
    }
    if req.amount > !0 {
        return error_response("Amount should be greater than 0");
    }

    let from = match Pubkey::from_str(&req.from) {
        Ok(from) => from,
        Err(_) => return error_response("Enter valid from address"),
    };
    let to = match Pubkey::from_str(&req.to) {
        Ok(to) => to,
        Err(_) => return error_response("Enter valid from address"),
    };

    if from == to {
        return error_response("Both from and to address are same");
    }

    let ix = system_instruction::transfer(&from, &to, req.amount);

    let accounts: Vec<serde_json::Value> = ix
        .accounts
        .iter()
        .map(|acc| {
            json!({
                "pubkey": acc.pubkey,
                "is_signer": acc.is_signer,
                "is_writable": acc.is_writable
            })
        })
        .collect();

    let ix_data = BASE64.encode(ix.data);

    success_response(json!({
        "pubkey": ix.program_id,
        "accounts": accounts,
        "instruction_data": ix_data
    }))
}

pub async fn send_token(req: Json<SendTokenReq>) -> HttpResponse {
    if req.destination.is_empty() || req.mint.is_empty() || req.owner.is_empty() {
        return error_response("Some fields are missing");
    }
    if req.amount > !0 {
        return error_response("Amount should be greater than 0");
    }

    let destination = match Pubkey::from_str(&req.destination) {
        Ok(destination) => destination,
        Err(_) => return error_response("Enter a valid destination address"),
    };
    let mint = match Pubkey::from_str(&req.mint) {
        Ok(mint) => mint,
        Err(_) => return error_response("Enter a valid mint address"),
    };
    let owner = match Pubkey::from_str(&req.owner) {
        Ok(owner) => owner,
        Err(_) => return error_response("Enter a valid owner address"),
    };

    let destination_ata = get_associated_token_address(&destination, &mint);
    let owner_ata = get_associated_token_address(&owner, &mint);

    let ix = match instruction::transfer(
        &spl_token::id(),
        &owner_ata,
        &destination_ata,
        &owner,
        &[],
        req.amount,
    ) {
        Ok(ix) => ix,
        Err(_) => return error_response("Failed to create send token instruction"),
    };

    let accounts: Vec<serde_json::Value> = ix.accounts.iter().map(|acc| {
        json!({
            "pubkey": acc.pubkey,
            "isSigner": acc.is_signer
        })
    }).collect();

    let ix_data = BASE64.encode(&ix.data);

    success_response(json!({
        "program_id": ix.program_id,
        "accounts": accounts,
        "instruction_data": ix_data
    }))
}
