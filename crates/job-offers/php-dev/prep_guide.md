# Interview Preparation Guide - Senior PHP Developer

This guide is designed to prepare you for the Senior PHP Developer position at **Switch Telecom**, specializing in database-driven web applications and telecommunications/VoIP integrations.

---

## 1. Domain Context: Switch Telecom & VoIP

Switch Telecom provides business and residential communication solutions: VoIP lines, hosted switchboards (hosted PBX), SIP trunks, call recording, and teleconferencing.

* **SIP (Session Initiation Protocol):** The protocol used to establish, modify, and terminate multimedia sessions (like VoIP calls). It handles signaling (negotiating connection parameters), while **RTP (Real-time Transport Protocol)** carries the actual voice audio.
* **Asterisk PBX:** An open-source private branch exchange (PBX) and telephony server. It handles telephone calls, call routing, and conference bridge services.
* **AGI (Asterisk Gateway Interface):** A protocol that allows Asterisk to launch external scripts (written in PHP, Python, or bash) to control call flow. The script reads inputs from Asterisk via standard input (`stdin`) and writes commands back via standard output (`stdout`).

---

## 2. Advanced PHP & Laravel Concepts

* **PHP 8.x Features:** Be ready to talk about modern PHP features like constructor property promotion, union types, match expressions, attributes, read-only classes, and the JIT (Just-In-Time) compiler.
* **Laravel Performance:** Under high load, avoid heavy Eloquent models for bulk operations. Use raw query builds or database transactions (`DB::transaction`) to ensure atomicity. Cache frequent queries using Redis or Memcached.
* **OOP and Design Patterns:** Understand Dependency Injection (DI) / Service Container, Repository Pattern, Singleton, and Factory Pattern.

---

## 3. Database & Query Optimization (MySQL)

* **EXPLAIN Plan:** Always check queries with `EXPLAIN`. Look for table scans (`type = ALL`), missing indices, or filesorts.
* **Indexes:** Create compound/composite indexes for fields queried together. Order fields from most selective to least selective.
* **Query Refactoring:** Avoid `SELECT *`. Select only required columns. Avoid subqueries in `WHERE` clauses where a `JOIN` is more efficient. Use pagination or chunking (`chunk` or `lazy` in Laravel) for large data exports.

---

## 4. LAMP Administration & Troubleshooting

* **Apache Performance:** Be ready to discuss configuring `mpm_event` or `mpm_prefork` modules, setting up keep-alives, and configuring max connections.
* **Linux Security:** Hardening Apache configurations (disabling directory listing, hiding server signature), configuring iptables/fail2ban, and setting file permissions (web server user `www-data` should only write to directories like `storage/` or `bootstrap/cache/` in Laravel).
* **Troubleshooting Logs:** Know where to find logs: Apache logs (`/var/log/apache2/error.log`), PHP logs (`/var/log/php-fpm.log`), MySQL logs (`/var/log/mysql/error.log`), and application logs (`storage/logs/laravel.log`).

---

## 5. Targeted Technical Scenarios & Q&As

### Q1: Explain how you write and execute a PHP AGI script in Asterisk.
* **Sample Response:** *"An AGI script allows Asterisk to delegate call control to an external PHP script. When a call triggers an AGI execution in the dialplan (e.g., `exten => 100,1,AGI(auth_caller.php)`), Asterisk launches the script and passes variables like channel, caller ID, and unique ID through standard input. In the PHP script, we parse these variables from `fgets(STDIN)`. We then execute commands like verifying credentials against a MySQL database. To instruct Asterisk, we write commands to standard output, such as `echo "STREAM FILE welcome-message \"\"\n";` or `echo "SET VARIABLE CALLER_VALIDATED 1\n";` and read Asterisk's response from `STDIN` to verify it executed successfully."*

### Q2: How do you optimize a slow-running MySQL query that is locking tables?
* **Sample Response:** *"First, I check the MySQL process list (`SHOW PROCESSLIST;`) to identify the exact query and run `EXPLAIN` to inspect its execution plan. If it's a table scan, I create the missing index. If it is a heavy update or write operation locking tables under InnoDB, I rewrite it to perform updates in batches or chunks to prevent holding a long lock. For complex reporting queries, I avoid live execution and instead build summary tables/materialized views updated asynchronously, or cache the result in Redis. I also check that my transactions are as brief as possible, avoiding network calls inside the transaction block."*

### Q3: How do you secure database-driven web applications in PHP?
* **Sample Response:** *"For database security, I always use PDO with prepared statements and parameterized queries to prevent SQL Injection. I never concatenate variables into SQL strings. For web interfaces, I sanitize inputs and use template escaping (like Blade's double curly braces `{{ }}` in Laravel) to prevent Cross-Site Scripting (XSS). Additionally, I secure session cookies with `HttpOnly` and `Secure` flags, implement CSRF protection on all forms, and verify that the application operates over HTTPS with strict TLS configurations. On the hosting OS, I run php-fpm under a dedicated, low-privilege user and isolate configurations."*

---

## 6. Key Questions to Ask the Interviewer
* *"Are your PHP applications hosted on on-premise Linux environments, AWS, or a hybrid setup?"*
* *"What version of Asterisk and PHP is currently running in production, and are there active plans for modernization?"*
* *"How do you monitor and handle call congestion or database bottlenecks during peak communication traffic hours?"*
