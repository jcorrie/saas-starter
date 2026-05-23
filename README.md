# SAAS template

This project is a template for building a SAAS project based on the following stack:

- Sveltekit + Tailwind for the frontend
- Loco (Rails for Rust) for the backend
- Stripe for payments
- Supertokens for authentication
- Postgres for database

## Sveltekit

The usual npm commands. Note that you need a node server (not just static files) for supertokens.

## Supertokens

To get up and running, create the Supertokens core service using the docker-compose.yaml build.

Supertokens also relies on the node server.

## Postgres

The usual - you'll need one db for Loco and one for Supertokens.

## Loco

cargo loco start

## Stripe

Sign up

Test webhook locally with CLI:

```bash
# Install Stripe CLI if you haven't
brew install stripe/stripe-cli/stripe
# Login
stripe login
# Forward webhooks to your local backend
stripe listen \
  --events checkout.session.completed,customer.subscription.deleted,customer.subscription.updated \
  --forward-to localhost:5150/api/webhooks/stripe
```

The above will also print the `STRIPE_WEBHOOK_SECRET` (`whsec_...`) that you need in your `.env`.

Set `STRIPE_PREMIUM_PRODUCT_ID` to the product ID from the Stripe dashboard — the code will automatically resolve the active price at checkout time.

## Socials login

Visit GCP and GitHub (using OAuth App) for credentials.
# saas-starter
