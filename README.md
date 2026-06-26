# Blockchain-Based Product Warranty Verification System

A decentralized, tamper-resistant web application that allows manufacturers, retailers, and customers to securely register and verify product warranties. By offloading critical warranty verification receipts onto a blockchain, this system completely removes the vulnerabilities associated with traditional paper tracking.

---

## Problem Statement
Traditional warranty cards face significant friction in the physical world:
* They are easily lost or damaged.
* They can be easily forged, duplicated, or altered.
* They are difficult for retail workers to verify instantly.
* They force customers to collect and organize paper receipts.

This system solves these issues by creating immutable, cryptographic records of product warranties on a distributed ledger.

## Solution & Architecture
VeriTrust utilizes a hybrid storage strategy to maintain high integrity while keeping operating costs remarkably low:

* **On-Chain (Blockchain Storage):** Stores critical identification hashes and validation timestamps, including the unique Warranty ID, Product Serial Number, Warranty Start/End dates, Manufacturer ID, and transaction timestamps.
* **Off-Chain (Traditional Database):** Stores heavier application resources, including user account credentials, detailed product catalog images, claim text descriptions, and auxiliary uploaded files.

---

## Core System Features
1. **Multi-Role Login System:** Tailored portals for System Administrators, Manufacturers, and Customers.
2. **Product & Warranty Registration:** Manufacturers can log product data (Model number, Serial number, Manufacturing date) and commit a transaction hash to the blockchain.
3. **QR Code Generation:** Automatically bundles the on-chain Warranty ID and verification landing URL into a scannable QR code.
4. **Instant Warranty Verification:** Customers or store clerks can scan the QR code or manually query a Warranty ID to fetch live status, manufacture origins, and exact expiration metrics.
5. **Warranty Claim Management:** Customers can submit digital repair/replace claim tickets directly to administrators with optional image uploads.
6. **Ownership Transfer (Optional):** Supports transferring the digital certificate to a secondary owner if the product is resold, keeping the historical ledger chain intact.

---

## Tech Stack
* **Frontend:** HTML, CSS, JavaScript
* **Backend:** Node.js, Express.js
* **Database:** MySQL or MongoDB
* **Blockchain Ecosystem:** Solidity (Smart Contracts), Ganache (Local Sandbox Network), MetaMask (Testing Wallet / Provider)

## Deployed Contract

| Field | Value |
|-------|-------|
| Contract ID | `CBYTQ5YSRD4CV3Q4WZTKEPNVA4XCSJ6CGSHQGBT7KSP3MVWFOWUVNTAJ` |
| Network | testnet |
| Explorer | [View on stellar.expert](https://stellar.expert/explorer/testnet/contract/CBYTQ5YSRD4CV3Q4WZTKEPNVA4XCSJ6CGSHQGBT7KSP3MVWFOWUVNTAJ) |
| Deploy Tx | [View transaction](https://stellar.expert/explorer/testnet/tx/c0121b7c57117ad30533117b8f079bc91af844eec5df90de58267045e9e87fea) |
| Deployed | 2026-06-26 08:04:55 UTC |
| Wallet | freighter (`GBIL…ER75`) |
![Screenshot 2026-06-26 160740.png](./assets/Screenshot%202026-06-26%20160740.png)