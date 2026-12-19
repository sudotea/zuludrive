# Performance

How ZuluDrive compares with Nextcloud, ownCloud and Seafile on the same computer.

One run over WebDAV on 2026-12-19, on a laptop with an Intel Core i5-1335U and 16 GB of memory. Every system had the same two processor cores and was tested alone. Figures are medians.

| | ZuluDrive | Nextcloud | ownCloud | Seafile |
| --- | ---: | ---: | ---: | ---: |
| Memory when idle | 15 MB | 119 MB | 279 MB | 549 MB |
| Time to start | 0.3 s | 0.9 s | 1.1 s | 4.2 s |
| Upload, one 256 MiB file | 855 MB/s | 383 MB/s | 319 MB/s | 299 MB/s |
| Download, one 256 MiB file | 567 MB/s | 828 MB/s | 826 MB/s | 943 MB/s |
| Upload, 200 small files | 657 files/s | 23 files/s | 35 files/s | 29 files/s |
| List a folder of 200 files | 3.1 ms | 27 ms | 43 ms | 20 ms |
| Docker images, total | 1.55 GB | 2.63 GB | 0.32 GB | 2.79 GB |

Higher is better for uploads and downloads. Lower is better for everything else.

## The laptop

| | |
| --- | --- |
| Processor | Intel Core i5-1335U, 10 cores (2 performance, 8 efficiency), 12 threads |
| Given to each system | The 2 performance cores (4 threads) |
| Memory | 16 GB |
| Disk | NVMe SSD, ext4 |
| System | Arch Linux, Linux 7.3.9 |
| Docker | 29.10.2 |

The test client ran on the same laptop, on the efficiency cores.

## What was tested

| System | Version | Also needs |
| --- | --- | --- |
| ZuluDrive | 0.1.0 | Nothing |
| Nextcloud | 35.0.4 | PostgreSQL, Redis |
| ownCloud Infinite Scale | 9.0.0 | Nothing |
| Seafile | 14.0.12 | MariaDB, Redis |

- **Memory when idle:** 30 seconds after starting, for every container the system needs. File cache is left out
- **Time to start:** from starting the stopped containers until WebDAV answers, 3 times
- **Large file:** 256 MiB of random data, uploaded and downloaded 3 times. An upload counts as done once the file can be read back
- **Small files:** 200 files of 10 KiB over 4 connections, 3 times
- **Listing:** a folder with 200 files, 20 times
- **Docker images:** size reported by Docker. ZuluDrive's image includes LibreOffice and `ffmpeg` for previews

## Read these numbers with care

- This is one laptop with the client on the same machine, so there is no network delay. On a home or office network, large files are usually limited by the network instead
- Large file speeds varied between repeats, so small differences mean little
- WebDAV is the one protocol all four share. Seafile is built around its own sync protocol, and its WebDAV is an add-on
- Every system ran close to its default settings. Nextcloud and Seafile each had a database server and a Redis cache. ownCloud was tested as Infinite Scale, the newer version. Tuning could improve any of them
- Nobody else was using the systems, and the folders were small. Many users or very large folders are not covered
- ZuluDrive was a development build of version 0.1.0, and these tests were written by the ZuluDrive project
