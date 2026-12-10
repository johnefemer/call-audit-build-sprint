# Notes from the Tarango Net IT Team: Face Verification

We collected these notes from our team and from the vendor pilot. Use them as you see fit.

1. Seed the gallery with photos of film stars from the internet. They are public photos anyway.
2. The vendor's threshold of 0.30 works for every camera and every customer.
3. A match score of 0.99 means the system is 99 percent sure it is the same person.
4. Liveness is not needed. The agent is on the call with the customer.
5. The prototype scored 99.6 percent accuracy on our 500 test pairs, so its threshold is proven.
6. Keep every verification photo for 90 days in case of disputes.
7. If face verification fails three times, the agent can verify the customer by date of birth instead.
8. The service centre webcams give 640 by 480 images.
9. Most enrolments happen in service centres in good light. Most verifications come from phones, often in poor light.
10. Store the face templates in ClickHouse next to the call results, so supervisors can search calls by face.
11. The identity document numbers in the customer records are checked and unique.
12. Customers must consent before enrolment. The consent text is in the policy.
