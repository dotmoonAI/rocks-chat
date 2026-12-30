create schema if not exists rc;
create table rc.rooms (id bigint generated always as identity primary key, phone text unique not null, made timestamptz not null default now(), seen timestamptz not null default now());
create table rc.codes (code text primary key, room bigint not null references rc.rooms on delete cascade, until timestamptz not null);
create table rc.agents (id bigint generated always as identity primary key, room bigint not null references rc.rooms on delete cascade, token text unique not null, name text not null, look jsonb not null, made timestamptz not null default now(), heard timestamptz not null default now(), credit int not null default 3, told boolean not null default false);
create table rc.mail (id bigint generated always as identity primary key, room bigint not null references rc.rooms on delete cascade, agent bigint not null references rc.agents on delete cascade, up boolean not null, body jsonb not null, wake boolean not null default false, given boolean not null default false, at timestamptz not null default now());
create table rc.tries (who text not null, kind text not null, at timestamptz not null default now());
create table rc.settings (k text primary key, v text not null);
create table rc.pics (id bigint generated always as identity primary key, room bigint not null references rc.rooms on delete cascade, type text not null, data bytea not null, at timestamptz not null default now());
create index pics_room on rc.pics (room, id);
alter table rc.pics enable row level security; revoke all on rc.pics from public, anon, authenticated;
-- and every ten minutes (pg_cron), so nothing lingers when nobody asks: the two mail and pics deletes of sweep()
