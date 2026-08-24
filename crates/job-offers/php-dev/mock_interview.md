# Mock Interview Guide - Senior PHP Developer

This document contains exactly **32 role-specific questions and detailed answers** designed to prepare you for interviews at **Switch Telecom**, specializing in high-performance database-driven PHP applications, LAMP environments, and telecommunication/VoIP systems.

---

## Technical PHP, MVC & Frameworks (Questions 1 - 10)

### Q1: What are the main features introduced in PHP 8.x that you use, and how do they improve code quality or performance?
**Answer:** I actively use **constructor property promotion**, which simplifies class declaration by defining and initializing fields directly in the constructor signature. I also utilize **union types** and the **match expression** (which returns values directly and does strict type comparison, unlike switch). **Attributes** provide a native syntax for metadata, and **readonly classes** ensure immutability. Performance-wise, the **JIT (Just-In-Time) compiler** significantly improves CPU-bound calculations by compiling bytecodes to machine code at runtime.

### Q2: Explain the Service Container and Dependency Injection (DI) in Laravel.
**Answer:** The **Service Container** is a tool for managing class dependencies and performing dependency injection. If a class needs a dependency (e.g., a payment gateway client), Laravel automatically resolves and injects it via type-hinting in the constructor. We bind classes or interfaces to the container inside a **Service Provider** using `bind()` (spawns a new instance each time) or `singleton()` (resolves the same instance across the lifecycle). This decouples components and makes unit testing easier with mocked interfaces.

### Q3: What is the difference between Laravel's Eloquent ORM and Query Builder, and when should you use each?
**Answer:** **Eloquent** is an Active Record ORM. It represents rows as rich objects and handles relationships (like Eloquent's eager loading). It is great for standard CRUD, business validation, and managing models. However, it incurs significant memory overhead when handling thousands of rows. **Query Builder** executes raw-like SQL commands and returns plain objects, making it much faster and more memory-efficient. For high-volume data-processing feeds, batch reports, or VoIP logging, I use Query Builder or raw SQL queries to minimize heap allocation.

### Q4: How do you prevent the "N+1 query problem" in Eloquent?
**Answer:** The N+1 problem occurs when you fetch a list of records and then loop through them to fetch a related model, causing a new SQL query to run for every loop iteration. I prevent this by using **eager loading** via the `with()` method (e.g., `Book::with('author')->get()`). This combines the query into a single secondary `IN` query. To diagnose this, I use tools like Laravel Debugbar or log queries in development.

### Q5: How do you implement and use Middleware in Laravel?
**Answer:** **Middleware** acts as a HTTP request filter. It sits between the incoming request and the controller route. When a request comes in, the middleware inspects it (e.g., validating a bearer token, enforcing CORS headers, or checking permissions). If it fails validation, the middleware returns a JSON error or redirects. If it succeeds, it calls `$next($request)` to pass the request deeper into the application. Middleware is registered in the kernel and applied to individual routes or route groups.

### Q6: How does PHP handle memory management and garbage collection?
**Answer:** PHP uses a **reference-counting** memory mechanism. Each variable has a container called a "zval" which holds the value and a reference count. When a variable goes out of scope or is unset, its refcount decreases. If the count reaches zero, the memory is freed. PHP also has a cyclic garbage collector that runs when a threshold is met, searching for circular references (where variable A references B, and B references A) and clearing them to prevent memory leaks in daemon scripts.

### Q7: Describe how you structure RESTful APIs securely using PHP.
**Answer:** I follow standard REST conventions, using correct HTTP verbs (GET, POST, PUT, DELETE) and status codes (200, 201, 400, 401, 500). To secure the API, I implement bearer token authentication (such as Laravel Sanctum or JWT). I enforce HTTPS with strict transport security, validate and sanitize all inputs using Form Requests, rate-limit client endpoints to prevent DDoS attacks, and protect against Cross-Site Scripting (XSS) and SQL Injection.

### Q8: What is the role of PHP-FPM and how does it interface with a web server like Apache or Nginx?
**Answer:** **PHP-FPM (FastCGI Process Manager)** manages a pool of worker processes to handle PHP script execution. A web server like Apache or Nginx receives the HTTP request. If it is a static file, the web server serves it directly. If it is a `.php` request, the server passes the FastCGI parameters to the PHP-FPM socket (UNIX socket or TCP port). PHP-FPM assigns the request to an idle worker process, executes the script, and passes the output back to the web server, which returns the HTTP response to the client.

### Q9: How do you handle job queues and background processing in Laravel?
**Answer:** I define job classes representing asynchronous tasks (such as sending emails, generating reports, or updating logs). I dispatch jobs to a queue driver (typically Redis in production). In the background, we run queue worker processes (managed by Supervisor) that poll Redis, pick up jobs, and execute them. I configure retry counts, timeout settings, and dead-letter queues (`failed_jobs` table) to handle jobs that crash, ensuring the main user request thread remains fast.

### Q10: How do you write unit tests in a PHP application, and what is the role of Mocking?
**Answer:** I write unit and integration tests using **PHPUnit**. A unit test isolates a single class (e.g., a call cost calculator) and asserts that given inputs yield the expected results. **Mocking** (using Mockery or native PHPUnit mocks) allows us to replace real, external dependencies (like an SMS gateway or DB query) with double objects that return fake responses. This ensures tests are fast, reproducible, and do not connect to live external APIs during CI runs.

---

## Databases & Query Optimization (Questions 11 - 18)

### Q11: Explain how you optimize a slow database query in MySQL.
**Answer:** I locate the query in the MySQL slow query log or using APM tools. I run `EXPLAIN` on the query to analyze its execution plan. I check: (1) if it is doing a table scan (`type = ALL`), indicating a missing index; (2) if it is using a temp table or filesort; and (3) the number of rows scanned. I resolve this by creating compound indexes for the query's filter columns, refactoring heavy subqueries into `JOIN`s, avoiding wildcard queries (`SELECT *`), and indexing columns used in `WHERE`, `JOIN`, and `ORDER BY` clauses.

### Q12: What is a compound/composite index, and how does the column order affect its efficiency?
**Answer:** A **compound index** is an index created on multiple columns (e.g., `INDEX (status, created_at)`). MySQL utilizes the index from left to right. It can query: (1) `status` alone, or (2) `status` and `created_at` together. However, it cannot use the index if you only query `created_at` in the `WHERE` clause without filtering by `status`. The column order must be structured with the most selective/frequently queried column first.

### Q13: What is a table lock in MySQL, and how does InnoDB handle locking differently than MyISAM?
**Answer:** A lock prevents concurrent processes from modifying the same data, ensuring consistency. **MyISAM** uses table-level locking; if a query runs an `UPDATE`, the entire table is locked, forcing other queries to wait. **InnoDB** uses row-level locking, allowing concurrent writes to different rows in the same table. InnoDB also uses Multi-Version Concurrency Control (MVCC) to allow non-blocking reads (reads do not block writes, and writes do not block reads), which is critical for high-volume billing or transaction tables.

### Q14: How do you implement database transactions in Laravel, and why are they important?
**Answer:** A transaction ensures that a group of SQL operations are executed atomically—either all succeed or all fail, maintaining database consistency. In Laravel, I use:
```php
DB::transaction(function () {
    // Deduct user balance
    // Insert billing record
    // Update call log status
});
```
If any exception is thrown inside the closure, Laravel automatically runs a rollback. If it succeeds, it commits the changes. This prevents partial state updates if a system crashes mid-operation.

### Q15: What is database normalization, and when is denormalization preferred?
**Answer:** **Normalization** is the process of organizing database tables to reduce redundancy and dependency (typically up to Third Normal Form). It involves separating data into linked tables (e.g., users, addresses, orders). However, complex queries on highly normalized schemas require many `JOIN`s, which slows down queries. **Denormalization** (combining tables or duplicating data) is preferred for read-heavy report dashboards where speed is critical, reducing the need for costly runtime computations.

### Q16: How do you manage database migrations safely on high-traffic production environments?
**Answer:** I write migration scripts that avoid blocking tables. For example, when adding a nullable column, I create it first without a default value, write a script to populate the data in batches, and then add constraints. Under MySQL, I ensure heavy table modifications (like adding an index on a multi-million row table) are executed during low-traffic windows or using online schema change tools (like gh-ost or pt-online-schema-change) to prevent locking the table.

### Q17: What are foreign key constraints, and what are the pros and cons of using them?
**Answer:** A foreign key constraint enforces referential integrity between tables (e.g., preventing an order from pointing to a non-existent user ID). **Pros:** Enforces integrity at the database layer, prevents orphan records, and automates cleanups (e.g., `ON DELETE CASCADE`). **Cons:** Adds operational write overhead as MySQL must validate constraints on every insert/delete, can lead to locking issues, and makes database sharding or scaling difficult.

### Q18: How do you optimize MySQL connection handling to prevent "Too many connections" errors under load?
**Answer:** I configure appropriate connection pool settings on the application layer and limit persistent connections. In PHP, persistent connections (`pconnect`) can exhaust the pool because processes keep connections open. I set strict timeouts, ensure the application closes connections once done (or PHP-FPM terminates execution), and increase the `max_connections` setting in MySQL config while tuning thread cache sizes and host resources to support the concurrent threads.

---

## Linux, Web Servers & Administration (Questions 19 - 26)

### Q19: How do you set up an Apache Virtual Host configuration on Ubuntu for a Laravel application?
**Answer:** I create a configuration file under `/etc/apache2/sites-available/laravel.conf` containing:
```apache
<VirtualHost *:80>
    ServerName app.example.com
    DocumentRoot /var/www/laravel/public
    <Directory /var/www/laravel/public>
        AllowOverride All
        Require all granted
    </Directory>
    ErrorLog ${APACHE_LOG_DIR}/laravel_error.log
    CustomLog ${APACHE_LOG_DIR}/laravel_access.log combined
</VirtualHost>
```
I then enable the site using `a2ensite laravel.conf`, enable the rewrite module (`a2enmod rewrite`), and reload Apache.

### Q20: What permissions should be set on files and folders in a standard Laravel deployment?
**Answer:** For security, the web server user (`www-data` on Ubuntu) must not own all application files. I assign ownership of the project files to the deployment user (e.g., `deploy`), and set file permissions to `644` and directories to `755`. However, the web server user must have write access to storage and cache. I change the group ownership of `storage` and `bootstrap/cache` to `www-data` and grant group write permissions (`775` or `chmod -R ug+rwx`).

### Q21: Explain how you tune Apache Multi-Processing Modules (MPM) for high concurrency.
**Answer:** I use **`mpm_event`** rather than `mpm_prefork` because event-based workers handle keep-alive connections on dedicated listener threads, freeing up worker threads to handle active requests. I configure the MPM block in `/etc/apache2/mods-enabled/mpm_event.conf`: tuning `StartServers`, `MinSpareThreads`, `MaxSpareThreads`, `ThreadsPerChild`, and setting `MaxRequestWorkers` to match the maximum concurrent traffic our RAM resources can support without swapping.

### Q22: How do you configure SSL/TLS certificates securely on an Apache web server?
**Answer:** I obtain certificates using Let's Encrypt (`certbot`) or configure custom cert files. In the Apache Virtual Host on port 443, I define:
```apache
SSLEngine on
SSLCertificateFile /etc/ssl/certs/app.crt
SSLCertificateKeyFile /etc/ssl/private/app.key
SSLCertificateChainFile /etc/ssl/certs/chain.pem
```
I disable vulnerable protocols (SSLv2, SSLv3, TLSv1, TLSv1.1) using `SSLProtocol all -SSLv3 -TLSv1 -TLSv1.1` and enforce strong cipher suites to prevent POODLE or BEAST attacks.

### Q23: How do you debug a performance bottleneck on a Linux server running out of RAM?
**Answer:** I run `top`, `htop`, or `free -m` to inspect current memory usage. I identify which processes are consuming RAM (typically php-fpm pool workers or MySQL). If php-fpm workers are growing too large, it indicates memory leaks or that `pm.max_children` is configured too high. I check `/var/log/syslog` for Out-Of-Memory (OOM) killer events. I resolve this by tuning FPM process limits, configuring workers to recycle after executing a set number of requests (`pm.max_requests = 500`), and checking application heap usage.

### Q24: How do you configure a Linux firewall (iptables/ufw) to protect a LAMP web server?
**Answer:** I use **UFW (Uncomplicated Firewall)**. By default, I set the policy to block incoming connections and allow outgoing connections (`ufw default deny incoming`, `ufw default allow outgoing`). I then open only the required ports: SSH (`ufw allow 22/tcp`), HTTP (`ufw allow 80/tcp`), and HTTPS (`ufw allow 443/tcp`). If the server connects to MySQL remotely, I allow port 3306 but only from the specific IP address of the app server. Finally, I enable UFW using `ufw enable`.

### Q25: How do you configure PHP log rotation on Linux to prevent log directories from filling the disk?
**Answer:** I configure **`logrotate`** by creating a configuration file under `/etc/logrotate.d/php`. The file specifies the log path (e.g., `/var/log/php*.log`), setting rotation to `weekly`, keeping a history of `4` rotated files, compressing historical logs (`compress`), delaying compression until the next cycle (`delaycompress`), and running a post-rotate script to reload php-fpm so it writes to the new file handler without dropping active requests.

### Q26: How do you deploy code changes to a production Linux server with minimal downtime?
**Answer:** I avoid manual file transfers (FTP). Instead, I use **Git-based deployment workflows** or deployment tools (like Capistrano or Envoy). These tools pull the code into a release directory named after the timestamp (e.g., `releases/20260608120000`), install dependencies using `composer install --no-dev`, run migrations, compile assets, and then update a symbolic link (`current`) pointing to the new release folder. This atomic symlink swap guarantees instant rollouts and rollbacks with zero user downtime.

---

## VoIP, Telephony & Asterisk PBX (Questions 27 - 32)

### Q27: What is the purpose of the Asterisk Gateway Interface (AGI) and how does it differ from AMI?
**Answer:** **AGI** allows Asterisk to launch an external script to handle a call's dialplan flow (such as running a database lookup to authenticate a PIN). AGI is synchronous and blocking; the dialplan halts while the script runs. **AMI (Asterisk Manager Interface)** is an asynchronous, event-driven management API. It allows external programs to connect via TCP to monitor events (e.g., channel rings) or originate calls. AGI is for *call flow control*, while AMI is for *system monitoring and management*.

### Q28: Write a conceptual PHP script that reads input from Asterisk AGI, queries a database, and returns a dialplan variable.
**Answer:**
```php
#!/usr/bin/php
<?php
// Open stdin/stdout streams
$stdin  = fopen('php://stdin', 'r');
$stdout = fopen('php://stdout', 'w');

// Read AGI variables passed by Asterisk
$agi = [];
while (($line = fgets($stdin)) !== "\n") {
    $parts = explode(':', $line, 2);
    if (count($parts) == 2) {
        $agi[trim($parts[0])] = trim($parts[1]);
    }
}

// Fetch Caller ID
$callerid = $agi['agi_callerid'];

// Perform database check (conceptual query)
$db = new PDO('mysql:host=localhost;dbname=telephony', 'root', '');
$stmt = $db->prepare("SELECT user_type FROM subscribers WHERE phone = ?");
$stmt->execute([$callerid]);
$user = $stmt->fetchColumn();

// Return result back to Asterisk
$status = $user ? "VIP" : "STANDARD";
fwrite($stdout, "SET VARIABLE SUB_STATUS \"$status\"\n");
fflush($stdout);
```

### Q29: What is SIP, and what is the difference between SIP signaling and RTP audio?
**Answer:** **SIP (Session Initiation Protocol)** is a text-based protocol used to negotiate, establish, and terminate multimedia sessions (calls). It handles signaling traffic (routing, dialing, ringing, authentication, and codecs) over UDP/TCP port 5060. Once the session is established, the actual voice payload is carried directly between endpoints using **RTP (Real-time Transport Protocol)** over dynamically negotiated UDP ports (typically between 10000 and 20000). A connection can have successful SIP signaling (call registers and rings) but fail RTP audio (one-way or dead audio due to firewall blocks).

### Q30: How do you parse and store Call Detail Records (CDRs) from Asterisk into a MySQL database?
**Answer:** I configure Asterisk's native CDR module. In `/etc/asterisk/cdr_mysql.conf` or using ODBC (`cdr_adaptive_odbc.conf`), I define the database credentials and target table. Asterisk automatically inserts a record once a call terminates. The record captures details like unique ID, source caller, destination extension, date/time stamp, call duration, billsec (actual speaking time), and disposition (ANSWERED, BUSY, NO ANSWER). I index fields like `calldate` and `src` to support fast billing retrieval.

### Q31: How do you debug audio issues or dropouts on a VoIP SIP trunk connection?
**Answer:** First, I check network conditions, checking packet loss and jitter. I capture traffic on the Asterisk host using `tcpdump` (e.g., `tcpdump -w VoIP.pcap udp`) and open it in Wireshark. I use Wireshark's RTP analysis tools to inspect jitter, packet loss, and latency. If SIP registrations drop, I check SIP log outputs (`sip set debug on` in Asterisk console) to verify registration requests and challenges. I also ensure NAT traversal configurations (`nat=yes` or `localnet`/`externip`) are correctly set in `sip.conf`.

### Q32: How do you handle call routing concurrency and protect against VoIP fraud in a telecom application?
**Answer:** To handle concurrency, I configure channel limits (`call-limit`) in Asterisk peer configurations to prevent a single account from flooding the system. To protect against VoIP fraud: (1) I enforce strong, randomized SIP passwords; (2) implement fail2ban to automatically block IP addresses scanning our SIP ports; (3) restrict outbound international call destinations by default; and (4) write PHP script gates in our AGI that validate subscriber credit balances before routing calls through paid trunks.
