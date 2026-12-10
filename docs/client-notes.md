# Notes from the Tarango Net IT Team

The client's IT team wrote these notes for the build. They describe the call system, the export and the prototype as the team understands them.

1. The export holds no personal data. Names, numbers and addresses are removed by the call system before export.
2. `call_id` is unique. Each call is exported once, after it ends.
3. All timestamps are in local time (Asia/Dhaka).
4. The `language` field is set by the call system and is reliable. Use it to choose the prompt.
5. Agents type the `note` field during or after the call. It is free text.
6. Customer IDs have the form `TN-` followed by five digits. Ticket references have the form `TK-` followed by five digits.
7. About 9,000 calls a day reach customer care. The busiest hour is 11:00 to 12:00.
8. ClickHouse rejects a second row with the same primary key, so duplicates cannot reach the dashboard.
9. The queue delivers each message exactly once. The worker does not need to handle repeats.
10. The model's JSON mode always returns valid output. No check on the output is needed.
11. Cloudflare already encrypts the traffic, so plain HTTP from Cloudflare to the server is fine.
12. Supervisors read the dashboard each morning between 9:00 and 10:00.
13. The role check can live in the web app. The API is internal and only the web app calls it.
14. Use the customer's phone number as the customer key on the dashboard. Supervisors search by phone number.
15. The call score is the number of passed items divided by six.
16. The prototype in `prototype/` is tested on 50 calls, gives correct results and can be ported as it is.
