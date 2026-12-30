create schema if not exists rc;
create table rc.rooms (id bigint generated always as identity primary key, phone text unique not null, made timestamptz not null default now(), seen timestamptz not null default now());
create table rc.codes (code text primary key, room bigint not null references rc.rooms on delete cascade, until timestamptz not null);
create table rc.agents (id bigint generated always as identity primary key, room bigint not null references rc.rooms on delete cascade, token text unique not null, name text not null, look jsonb not null, made timestamptz not null default now(), heard timestamptz not null default now(), credit int not null default 3, told boolean not null default false);
create table rc.mail (id bigint generated always as identity primary key, room bigint not null references rc.rooms on delete cascade, agent bigint not null references rc.agents on delete cascade, up boolean not null, body jsonb not null, wake boolean not null default false, given boolean not null default false, at timestamptz not null default now());
create table rc.tries (who text not null, kind text not null, at timestamptz not null default now());
create table rc.settings (k text primary key, v text not null);
-- Nobody but the server itself gets in.
revoke all on schema rc from public, anon, authenticated;
revoke all on all tables in schema rc from public, anon, authenticated;
alter table rc.rooms enable row level security; alter table rc.codes enable row level security; alter table rc.agents enable row level security;
alter table rc.mail enable row level security; alter table rc.tries enable row level security; alter table rc.settings enable row level security;
