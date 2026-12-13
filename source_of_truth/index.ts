type ContactData = {
  firstName: string;
  lastName: string;
  phone: string;
};

class Lead {
  user: ActualUser | undefined;

  constructor(
    public firstName: string,
    public lastName: string,
    public phone: string,
    public email: string,
    public opportunity_value: number,
  ) {}

  sync(email: string, data: ContactData) {
    if (this.email !== email) return;

    this.firstName = data.firstName;
    this.lastName = data.lastName;
    this.phone = data.phone;
  }

  update(data: ContactData) {
    this.sync(this.email, data);
    this.user?.sync(this.email, data);
  }
}

class ActualUser {
  lead: Lead | undefined;
  status: "Active" | "InActive" = "Active";

  constructor(
    public firstName: string,
    public lastName: string,
    public phone: string,
    public email: string,
  ) {}

  sync(email: string, data: ContactData) {
    if (this.email !== email) return;

    this.firstName = data.firstName;
    this.lastName = data.lastName;
    this.phone = data.phone;
  }

  update(data: ContactData) {
    this.sync(this.email, data);
    this.lead?.sync(this.email, data);
  }
}

function main() {
  const lead = new Lead("Alex", "Smith", "0812345678", "alex@example.com", 50000);
  const user = new ActualUser("Alex", "Smith", "0812345678", "alex@example.com");

  lead.user = user;
  user.lead = lead;

  console.log("Current values:");
  printValues(lead, user);

  const choice = prompt("Do you want to update CRM or User?")?.trim().toLowerCase();

  if (choice !== "crm" && choice !== "user") {
    console.log("Please choose CRM or User.");
    return;
  }

  const firstName = prompt("New first name:");
  const lastName = prompt("New last name:");
  const phone = prompt("New phone:");

  if (firstName === null || lastName === null || phone === null) return;

  const data = { firstName, lastName, phone };

  if (choice === "crm") {
    lead.update(data);
  } else {
    user.update(data);
  }

  console.log("Updated values:");
  printValues(lead, user);
}

function printValues(lead: Lead, user: ActualUser) {
  const table = Bun.inspect.table([
    {
      instance: "CRM (Lead)",
      firstName: lead.firstName,
      lastName: lead.lastName,
      phone: lead.phone,
      email: lead.email,
      "opportunity_value (THB)": lead.opportunity_value,
    },
    {
      instance: "ActualUser",
      status: user.status,
      firstName: user.firstName,
      lastName: user.lastName,
      phone: user.phone,
      email: user.email,
    },
  ], undefined, { colors: false });

  console.log(
    table
      .replace(/^│[^│]*│/gm, "│")
      .replace(/^([┌├└])[^┬┼┴]*[┬┼┴]/gm, "$1"),
  );
}

main();
