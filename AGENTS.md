# Resend: notes

OxidStore plugin of type `email`. It sends the store's transactional e-mail (orders, account,
password recovery) through Resend. It replaces SMTP while it is active.

- Setting: `api_key` (secret, stored encrypted). The sender domain must be verified in Resend.
- The sender address and name are settings of this plugin (`from_email`, `from_name`). When they are empty, the store's e-mail settings in the Admin are used.
- Only `api.resend.com` is allowed. Messages are never logged, because they can hold sign-in codes
  and reset links, and error text never repeats the message.
- A failed send reaches the Admin with a reason: wrong key, rejected message, rate limit or outage.
- The Test tab of the plugin in the Admin sends a test message with the saved settings, even before
  the plugin is active, so a wrong key or an unverified sender shows up before it matters.
- The message goes as text and as HTML (`html`, with the store's logo and color). A core that does not send `html` gets a text-only message.
