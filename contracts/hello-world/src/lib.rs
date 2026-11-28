#![no_std]

use soroban_sdk::{
    contract,
    contracterror,
    contractimpl,
    contracttype,
    Address,
    Env,
    String,
};

// Các lỗi có thể xảy ra trong contract.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    EventNotFound = 1,
    InvalidTicketLimit = 2,
    TicketSoldOut = 3,
    AlreadyHasTicket = 4,
    NotOrganizer = 5,
    TicketNotFound = 6,
    AlreadyCheckedIn = 7,
    ArithmeticOverflow = 8,
}

// Cấu trúc lưu thông tin sự kiện.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EventData {
    pub name: String,
    pub organizer: Address,
    pub max_tickets: u32,
    pub issued_tickets: u32,
    pub created_at: u64,
}

// Cấu trúc thông tin sự kiện trả về khi truy vấn.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EventInfo {
    pub name: String,
    pub organizer: Address,
    pub max_tickets: u32,
    pub issued_tickets: u32,
    pub remaining_tickets: u32,
    pub created_at: u64,
}

// Cấu trúc lưu trạng thái vé của sinh viên.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TicketData {
    pub checked_in: bool,
    pub issued_at: u64,
    pub checked_in_at: u64,
}

// Các khóa dùng để lưu trữ dữ liệu.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    EventCounter,
    Event(u32),
    Ticket(u32, Address),
}

#[contract]
pub struct ClubTicket;

#[contractimpl]
impl ClubTicket {

    // Ban tổ chức tạo sự kiện và thiết lập số vé tối đa.
    pub fn create_event(
        env: Env,
        organizer: Address,
        name: String,
        max_tickets: u32,
    ) -> Result<u32, Error> {
        organizer.require_auth();

        if max_tickets == 0 {
            return Err(Error::InvalidTicketLimit);
        }

        let counter_key = DataKey::EventCounter;

        let event_id = match env.storage().persistent().get::<_, u32>(&counter_key) {
            Some(id) => id.checked_add(1).ok_or(Error::ArithmeticOverflow)?,
            None => 1,
        };

        let event = EventData {
            name,
            organizer,
            max_tickets,
            issued_tickets: 0,
            created_at: env.ledger().timestamp(),
        };

        env.storage()
            .persistent()
            .set(&DataKey::Event(event_id), &event);

        env.storage()
            .persistent()
            .set(&counter_key, &event_id);

        Ok(event_id)
    }

    // Sinh viên đăng ký nhận một vé cho sự kiện.
    pub fn claim_ticket(
        env: Env,
        event_id: u32,
        student: Address,
    ) -> Result<(), Error> {
        student.require_auth();

        let event_key = DataKey::Event(event_id);

        let mut event: EventData = env.storage()
            .persistent()
            .get(&event_key)
            .ok_or(Error::EventNotFound)?;

        let ticket_key = DataKey::Ticket(event_id, student.clone());

        if env.storage().persistent().has(&ticket_key) {
            return Err(Error::AlreadyHasTicket);
        }

        if event.issued_tickets >= event.max_tickets {
            return Err(Error::TicketSoldOut);
        }

        let next_issued = event.issued_tickets
            .checked_add(1)
            .ok_or(Error::ArithmeticOverflow)?;

        let ticket = TicketData {
            checked_in: false,
            issued_at: env.ledger().timestamp(),
            checked_in_at: 0,
        };

        event.issued_tickets = next_issued;

        env.storage()
            .persistent()
            .set(&ticket_key, &ticket);

        env.storage()
            .persistent()
            .set(&event_key, &event);

        Ok(())
    }

    // Ban tổ chức xác nhận vé của sinh viên khi tham gia sự kiện.
    pub fn check_in(
        env: Env,
        event_id: u32,
        organizer: Address,
        attendee: Address,
    ) -> Result<(), Error> {
        organizer.require_auth();

        let event_key = DataKey::Event(event_id);

        let event: EventData = env.storage()
            .persistent()
            .get(&event_key)
            .ok_or(Error::EventNotFound)?;

        if event.organizer != organizer {
            return Err(Error::NotOrganizer);
        }

        let ticket_key = DataKey::Ticket(event_id, attendee);

        let mut ticket: TicketData = env.storage()
            .persistent()
            .get(&ticket_key)
            .ok_or(Error::TicketNotFound)?;

        if ticket.checked_in {
            return Err(Error::AlreadyCheckedIn);
        }

        ticket.checked_in = true;
        ticket.checked_in_at = env.ledger().timestamp();

        env.storage()
            .persistent()
            .set(&ticket_key, &ticket);

        Ok(())
    }

    // Truy vấn thông tin sự kiện và số vé còn lại.
    pub fn get_event(
        env: Env,
        event_id: u32,
    ) -> Result<EventInfo, Error> {
        let event: EventData = env.storage()
            .persistent()
            .get(&DataKey::Event(event_id))
            .ok_or(Error::EventNotFound)?;

        let remaining = event.max_tickets - event.issued_tickets;

        Ok(EventInfo {
            name: event.name,
            organizer: event.organizer,
            max_tickets: event.max_tickets,
            issued_tickets: event.issued_tickets,
            remaining_tickets: remaining,
            created_at: event.created_at,
        })
    }

    // Kiểm tra sinh viên đã có vé và đã check-in hay chưa.
    pub fn get_ticket_status(
        env: Env,
        event_id: u32,
        student: Address,
    ) -> Result<TicketData, Error> {
        let ticket_key = DataKey::Ticket(event_id, student);

        let ticket: TicketData = env.storage()
            .persistent()
            .get(&ticket_key)
            .ok_or(Error::TicketNotFound)?;

        Ok(ticket)
    }
}