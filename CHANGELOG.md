# Changelog

## 0.2.0

- `register` no longer overwrites an agent added with `register_agent`; `register_agent` with a docked id replaces it.
- `due_agents` includes agents on the default interval, sorted.
- NaN health is diagnosed as an emergency.
