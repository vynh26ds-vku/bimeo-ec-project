# Project Title

**ClubTicket – Decentralized Event Ticketing Smart Contract**

# Project Description

ClubTicket is a decentralized event ticketing smart contract built on the Stellar blockchain using Soroban.

The project provides an on-chain system for event organizers to create events, set ticket limits, and manage attendee check-ins. Students can claim tickets for available events, while organizers can verify attendance through the smart contract.

By storing event and ticket information on the blockchain, ClubTicket provides transparent and verifiable records of ticket issuance and attendance.

# Project Vision

Our vision is to make event ticket management more transparent, reliable, and accessible through blockchain technology.

ClubTicket aims to reduce common ticketing issues such as exceeding ticket limits, duplicate registrations, and unauthorized check-ins. By using Soroban smart contracts, the project establishes clear rules that are enforced directly on-chain.

In the future, ClubTicket aims to become a more comprehensive event management platform for universities, student organizations, and community events.

# Key Features

- **Event Creation:** Organizers can create events, specify event names, and set maximum ticket quantities.
- **Automatic Event ID Generation:** Each event receives a unique sequential ID.
- **Ticket Claiming:** Students can claim one ticket per event using their authenticated Stellar accounts.
- **Ticket Limit Enforcement:** The contract prevents ticket issuance from exceeding the event's maximum capacity.
- **Duplicate Claim Prevention:** Each student can only claim one ticket for a specific event.
- **Organizer Authorization:** Only the registered event organizer can perform check-ins.
- **Attendance Check-in:** Organizers can mark ticket holders as checked in.
- **Duplicate Check-in Prevention:** A ticket cannot be checked in more than once.
- **On-chain Data Querying:** Users can retrieve event information, ticket availability, and individual ticket status.
- **Timestamp Recording:** The contract records event creation, ticket issuance, and check-in timestamps using the Stellar ledger timestamp.

# Usage Instructions

### Prerequisites

- Stellar CLI
- Rust toolchain
- Soroban SDK
- A Stellar Testnet account with sufficient test funds

### 1. Build the Contract

Run the following command from the project directory:

```bash
stellar contract build
```

### 2. Deploy the Contract

Deploy the compiled WebAssembly (WASM) contract to the Stellar Testnet using Stellar CLI.

### 3. Create an Event

The organizer calls `create_event` with the following parameters:

- `organizer`: The organizer's Stellar address.
- `name`: The event name.
- `max_tickets`: The maximum number of tickets available.

The contract returns a unique event ID.

### 4. Claim a Ticket

A student calls `claim_ticket` with:

- `event_id`: The ID of the event.
- `student`: The student's Stellar address.

The contract verifies authorization, ticket availability, and whether the student has already claimed a ticket.

### 5. Check Event Information

Call `get_event` with an event ID to retrieve:

- Event name
- Organizer address
- Maximum ticket capacity
- Number of issued tickets
- Remaining tickets
- Event creation timestamp

### 6. Check Ticket Status

Call `get_ticket_status` with an event ID and student address to retrieve:

- Check-in status
- Ticket issuance timestamp
- Check-in timestamp

### 7. Check In an Attendee

The event organizer calls `check_in` with:

- `event_id`: The event ID.
- `organizer`: The organizer's Stellar address.
- `attendee`: The attendee's Stellar address.

The contract verifies organizer authorization and ticket validity before updating the check-in status.

# Future Scope

The following features are planned for future development and are not currently implemented in the smart contract:

- **Web-based Interface:** Develop a website for event creation, ticket registration, and event information management.
- **Mobile Application:** Provide a user-friendly mobile experience for students and organizers.
- **QR Code Ticket Verification:** Generate QR codes for tickets to simplify the check-in process.
- **Event Cancellation and Modification:** Allow authorized organizers to update or cancel events.
- **Ticket Transfer:** Enable secure ticket transfers between users.
- **Refund Management:** Support ticket cancellation and refund workflows.
- **Enhanced Event Analytics:** Provide attendance statistics and event participation reports.
- **Integration with Stellar Payments:** Explore payment functionality for paid events.

# Technology Stack

- **Blockchain Network:** Stellar
- **Smart Contract Platform:** Soroban
- **Programming Language:** Rust
- **Smart Contract SDK:** Soroban SDK
- **Contract Compilation:** WebAssembly (WASM)
- **Development and Deployment Tool:** Stellar CLI
- **Testing Environment:** Stellar Testnet

# Contract Detail

- **Contract ID:** 
- **Deployer:** 

![Contract on Stellar Expert](image.png)