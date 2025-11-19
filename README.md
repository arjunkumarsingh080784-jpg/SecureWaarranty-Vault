# SharedBill Splitter

## Project Title

**SharedBill Splitter** - Decentralized Expense Management for Groups

## Project Description

SharedBill Splitter is a blockchain-based expense management platform built on the Stellar network using Soroban smart contracts. It provides a transparent, trustless, and automated way to split household bills, friend group expenses, and shared costs among multiple people.

The platform eliminates the awkwardness of asking friends for money, the complexity of manual calculations, and the trust issues that can arise when splitting expenses. By leveraging blockchain technology, SharedBill Splitter creates an immutable record of who paid what, when, and how much is owed, ensuring complete transparency and accountability.

Users can create shared expenses (like rent, utilities, group dinners, vacation costs), specify the number of members, and the smart contract automatically calculates each person's share. Members can record their payments on-chain, and the expense creator can settle the bill once everyone has paid. All transactions are transparent, verifiable, and cannot be disputed.

Whether you're sharing an apartment with roommates, going on a group trip with friends, organizing office parties, or managing family expenses, SharedBill Splitter makes the process seamless, fair, and transparent.

## Project Vision

Our vision is to eliminate financial friction in shared living and group activities by providing a trustless, transparent platform for expense management. We aim to:

- **Remove Awkwardness**: Make it easy to request money without uncomfortable conversations
- **Ensure Fairness**: Automatically calculate fair splits with transparent records
- **Build Trust**: Create immutable proof of payments and contributions
- **Save Time**: Automate expense tracking and payment verification
- **Prevent Disputes**: Maintain clear records that prevent arguments over money
- **Foster Community**: Enable groups to focus on relationships, not finances
- **Promote Transparency**: Make all financial contributions visible and verifiable
- **Global Accessibility**: Support expense splitting across borders and currencies

SharedBill Splitter envisions a world where shared expenses are never a source of tension, where every contribution is acknowledged, and where financial transparency strengthens rather than strains relationships.

## Key Features

### 1. **Automated Expense Creation**

- Create shared expenses with detailed descriptions
- Specify total amount and number of participants
- Automatic per-person calculation
- Timestamp recording for audit trails
- Unique expense ID generation
- Creator authentication for security

### 2. **Fair Split Calculation**

- Automatic equal division among all members
- Precise calculation without rounding errors
- Transparent display of individual shares
- Support for any expense amount
- Flexible member count (2 to unlimited)

### 3. **Payment Tracking**

- Members can record their share payments on-chain
- Duplicate payment prevention
- Real-time payment status tracking
- Complete payment history
- Verification that payment was recorded
- Authentication required for payment recording

### 4. **Payment Verification**

- Check if specific members have paid
- View who has and hasn't contributed
- Transparent payment records
- Public verification available to all participants
- Cannot fake or manipulate payment records

### 5. **Expense Settlement**

- Only expense creator can mark as settled
- Prevents premature closure
- Clear settled vs. active status
- Automatic statistics updates
- Permanent settlement record

### 6. **Comprehensive Statistics**

- Track total number of expenses created
- Monitor total amount split across all expenses
- View active vs. settled expenses
- System-wide analytics
- Historical data preservation

### 7. **Security & Authentication**

- Cryptographic authentication for all actions
- Only authorized members can record payments
- Creator-only settlement permissions
- Immutable expense records
- Extended TTL for long-term data availability

### 8. **Transparency & Immutability**

- All expenses stored permanently on blockchain
- Cannot alter or delete expense records
- Public verification of all payments
- Complete audit trail
- Tamper-proof payment history

## Contract Details
- Contract Address: CBYKEPL2ODCTVE5QWAMHLGF2ITQVOU52ZOJO4LP7HZUKFJKWX6WUH4VS
![alt text](image.png)
## Future Scope

### Short-term Enhancements

- **Unequal Splits**: Support custom amounts for each member (e.g., some pay more)
- **Expense Categories**: Categorize expenses (rent, utilities, food, entertainment)
- **Reminders**: Automated payment reminders for members who haven't paid
- **Group Management**: Create permanent groups with member lists
- **Recurring Expenses**: Set up monthly recurring bills (rent, utilities)
- **Payment Deadlines**: Set due dates for expense payments
- **Notes & Attachments**: Add receipts or notes to expenses
- **Currency Support**: Multi-currency expense tracking

### Medium-term Development

- **Percentage-based Splits**: Split by percentage instead of equal amounts
- **Sub-expense Tracking**: Break down expenses into itemized components
- **Expense Templates**: Save frequently used expense types
- **Payment Integration**: Direct payment processing through smart contracts
- **Multi-token Support**: Accept various cryptocurrencies
- **Expense History Dashboard**: Visual analytics of spending patterns
- **Export Reports**: Generate PDF reports for tax or accounting
- **Member Reputation**: Build trust scores based on payment history
- **Dispute Resolution**: On-chain arbitration for expense disagreements
- **Mobile Notifications**: Push notifications for new expenses and payments

### Long-term Vision

- **AI-powered Expense Suggestions**: Automatically categorize and suggest fair splits
- **Bank Integration**: Connect bank accounts for automatic payment detection
- **Credit System**: Allow temporary credit for trusted members
- **Interest Calculations**: Optional interest on late payments
- **Group Budgets**: Set spending limits for categories
- **Spending Analytics**: Insights into group spending patterns
- **Social Features**: Activity feeds and expense discussions
- **DAO Governance**: Community-driven platform improvements
- **Cross-platform Sync**: Sync across web, mobile, and desktop
- **Smart Contracts for Loans**: Peer-to-peer lending within groups
- **Tax Documentation**: Automatic generation of tax-related documents
- **Integration with Accounting Software**: QuickBooks, Xero integration
- **Multi-group Management**: Manage multiple groups simultaneously
- **Automatic Bill Payments**: Direct integration with utility companies

### Additional Features Under Consideration

- **Receipt Scanning**: OCR technology to scan and parse receipts
- **Location-based Expenses**: GPS tagging for expenses
- **Expense Voting**: Members vote to approve large expenses
- **Savings Goals**: Collective saving for group purchases
- **Expense Sharing**: Share expense links via social media
- **Family Plans**: Special features for household management
- **Student Discounts**: Reduced fees for student groups
- **Business Expense Tracking**: Enhanced features for work teams
- **Charity Integration**: Split donations among group members
- **Gift Registry**: Collective gift purchases for group events
- **Event Planning**: Integrated event cost management
- **Travel Expense Management**: Special features for group trips
- **Vendor Payments**: Pay service providers directly from group funds
- **Escrow Services**: Hold funds until service completion

### Technical Improvements

- **Gas Optimization**: Reduce transaction costs
- **Batch Operations**: Process multiple payments at once
- **Off-chain Computation**: Use oracles for complex calculations
- **Layer-2 Scaling**: Handle thousands of concurrent expenses
- **Privacy Features**: Optional private expense details
- **Cross-chain Support**: Work across multiple blockchains
- **API Development**: RESTful API for third-party integrations
- **Webhook Support**: Real-time notifications via webhooks
- **GraphQL Interface**: Advanced querying capabilities
- **Smart Contract Upgradability**: Safe upgrade mechanisms

---

## Getting Started

### Prerequisites

- Rust programming language
- Soroban CLI tools
- Stellar account with funds
- Basic understanding of blockchain

### Installation

```bash
# Clone the repository
git clone <repository-url>
cd sharedbill-splitter

# Build the contract
soroban contract build

# Run tests
cargo test

# Deploy to Stellar testnet
soroban contract deploy \
    --wasm target/wasm32-unknown-unknown/release/sharedbill.wasm \
    --network testnet
```

### Basic Usage

#### Create a New Expense

```bash
# Example: Splitting a $240 dinner among 4 friends
soroban contract invoke \
    --id <CONTRACT_ID> \
    --network testnet \
    -- create_expense \
    --paid_by <PAYER_ADDRESS> \
    --title "Group Dinner at Restaurant" \
    --total_amount 240 \
    --num_members 4

# Output: Each person owes $60
```

#### Record Your Payment

```bash
soroban contract invoke \
    --id <CONTRACT_ID> \
    --network testnet \
    -- pay_share \
    --payer <YOUR_ADDRESS> \
    --expense_id 1
```

#### Check if Someone Has Paid

```bash
soroban contract invoke \
    --id <CONTRACT_ID> \
    --network testnet \
    -- has_paid \
    --expense_id 1 \
    --member <MEMBER_ADDRESS>
```

#### Settle the Expense

```bash
# Only the person who created the expense can settle it
soroban contract invoke \
    --id <CONTRACT_ID> \
    --network testnet \
    -- settle_expense \
    --settler <CREATOR_ADDRESS> \
    --expense_id 1
```

#### Get Expense Details

```bash
soroban contract invoke \
    --id <CONTRACT_ID> \
    --network testnet \
    -- get_expense \
    --expense_id 1
```

#### View System Statistics

```bash
soroban contract invoke \
    --id <CONTRACT_ID> \
    --network testnet \
    -- get_expense_stats
```

---

## Use Cases

### 🏠 **Roommate Expenses**

- Split rent, utilities, groceries, and household supplies
- Track monthly recurring bills
- Maintain transparent records of contributions
- Settle accounts when someone moves out

### 🎉 **Friend Group Activities**

- Split costs for group dinners, movies, concerts
- Manage vacation expenses fairly
- Track party or event costs
- Handle gift purchases for mutual friends

### 👨‍👩‍👧‍👦 **Family Management**

- Share household expenses among adult family members
- Split costs for family events and reunions
- Manage shared subscriptions (Netflix, Spotify, etc.)
- Track contributions to family savings goals

### 💼 **Work Teams**

- Split costs for team lunches and activities
- Manage office supply purchases
- Handle conference or travel expenses
- Track department budget spending

### ✈️ **Travel Groups**

- Split accommodation costs
- Share transportation expenses
- Divide meal and activity costs
- Track currency exchanges fairly

### 🏢 **Co-working Spaces**

- Share office rent and utilities
- Split cleaning service costs
- Divide equipment purchases
- Manage shared resource expenses

---

## Contract Architecture

### Data Structures

**Expense Struct**

- `expense_id`: Unique identifier for each expense
- `title`: Description of the expense
- `total_amount`: Total amount to be split
- `paid_by`: Address of person who paid initially
- `created_at`: Timestamp of expense creation
- `num_members`: Number of people sharing the expense
- `amount_per_person`: Automatically calculated share
- `is_settled`: Whether the expense has been fully settled

**ExpenseStats Struct**

- `total_expenses`: Total number of expenses created
- `total_amount_split`: Cumulative amount split
- `active_expenses`: Currently unsettled expenses
- `settled_expenses`: Fully settled expenses

### Core Functions

1. **create_expense()** - Create new shared expense
2. **pay_share()** - Record member payment
3. **settle_expense()** - Mark expense as settled (creator only)
4. **get_expense()** - Retrieve expense details
5. **get_expense_stats()** - View system statistics
6. **has_paid()** - Check payment status for specific member

---

## Example Scenarios

### Scenario 1: Monthly Rent Split

```
Expense: "September Rent"
Total: $2,400
Members: 3 roommates
Each owes: $800

Roommate A creates expense → Records their payment
Roommate B records payment
Roommate C records payment
Roommate A settles expense
```

### Scenario 2: Group Vacation

```
Expense: "Beach House Weekend"
Total: $1,500
Members: 5 friends
Each owes: $300

Friend who booked creates expense
Each friend records their payment as they pay
Creator settles once everyone has paid
```

### Scenario 3: Office Lunch

```
Expense: "Team Lunch Friday"
Total: $150
Members: 6 team members
Each owes: $25

Manager creates expense and pays upfront
Team members reimburse throughout the week
Manager settles when all payments received
```

---

## Testing

```bash
# Run all tests
cargo test

# Test expense creation
cargo test test_create_expense

# Test payment recording
cargo test test_pay_share

# Test settlement
cargo test test_settle_expense

# Run with verbose output
cargo test -- --nocapture
```

---

## Security Considerations

- **Authentication Required**: All actions require cryptographic authentication
- **Duplicate Prevention**: Cannot record payment twice for same expense
- **Authorization Checks**: Only creators can settle expenses
- **Input Validation**: Validates amounts and member counts
- **Immutable Records**: Cannot alter historical data
- **Transparent Operations**: All actions are publicly verifiable

---

## Contributing

We welcome contributions! Here's how you can help:

### Ways to Contribute

- Report bugs and issues
- Suggest new features
- Improve documentation
- Submit pull requests
- Write tests
- Optimize gas costs

### Development Process

1. Fork the repository
2. Create feature branch (`git checkout -b feature/YourFeature`)
3. Write tests for new features
4. Ensure all tests pass (`cargo test`)
5. Commit changes (`git commit -m 'Add YourFeature'`)
6. Push to branch (`git push origin feature/YourFeature`)
7. Open Pull Request

---

## FAQ

**Q: Can I change an expense after creating it?**
A: Currently, expenses are immutable once created. Future versions will support amendments.

**Q: What happens if someone doesn't pay?**
A: The expense remains active until the creator manually settles it. Future versions will add payment enforcement.

**Q: Can I split expenses unequally?**
A: Currently, only equal splits are supported. Unequal splits are planned for future releases.

**Q: Is my data private?**
A: All expense data is stored on-chain and publicly visible. Privacy features are planned for future versions.

**Q: Can I delete an expense?**
A: No, blockchain records are immutable. You can only mark expenses as settled.

---

## Support & Resources

- **Documentation**: [Full Documentation]
- **GitHub**: [Repository Link]
- **Discord**: [Community Server]
- **Twitter**: [@SharedBillSplit]
- **Email**: support@sharedbill.io

---

## License

This project is licensed under the MIT License - see LICENSE file for details.

---

## Acknowledgments

- Built with Soroban SDK on Stellar blockchain
- Inspired by Splitwise and other expense-sharing apps
- Thanks to the Stellar developer community

---

**Split Bills. Build Trust. Stay Friends. 💰🤝**
