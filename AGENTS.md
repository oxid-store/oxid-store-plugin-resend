# Resend: notes

OxidStore plugin of type `email`. It sends the store's transactional e-mail (orders, account,
password recovery) through Resend. It replaces SMTP while it is active.

- Setting: `api_key` (secret, stored encrypted). The sender domain must be verified in Resend.
- The sender address and name come from the store's e-mail settings in the Admin.
- Only `api.resend.com` is allowed. Messages are never logged, because they can hold sign-in codes
  and reset links, and error text never repeats the message.
- A failed send reaches the Admin with a reason: wrong key, rejected message, rate limit or outage.
