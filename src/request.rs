use serde::Deserialize;

#[derive(Deserialize)]
pub struct CreateTokenReq {
    #[serde(alias = "mintAuthority")]
    pub mint_authority: String,
    pub mint: String,
    pub decimals: u8    
}

#[derive(Deserialize)]
pub struct MintTokenReq {
    pub mint: String,
    pub destination: String,
    pub authority: String,
    pub amount: u64
}

#[derive(Deserialize)]
pub struct SignMessageReq {
    pub message: String,
    pub secret: String
}

#[derive(Deserialize)]
pub struct VerifyMessageReq {
    pub message: String,
    pub signature: String,
    pub pubkey: String,
}

#[derive(Deserialize)]
pub struct SendSolReq {
    pub from: String,
    pub to: String,
    pub amount: u64
}

#[derive(Deserialize)]
pub struct SendTokenReq {
    pub destination: String,
    pub mint: String,
    pub owner: String,
    pub amount: u64,
}