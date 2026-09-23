# Understanding `sdkconfig`

```
$ just build
```

So... what *exactly* did I build?

Let's have a look at the `sdkconfig` file.

The author finds it good to `cp` the file (with another name!) to the project folder. This way, you can browser it in your IDE.

```
$ cp /home/lima/target/riscv32imac-esp-espidf/release/build/esp-idf-sys-01651effa4087743/out/sdkconfig abc
```

>The file's exact location will be different. Use `find ~/target -name sdkconfig` to find it.

## Places of interest

```
#
# Ethernet
#
# default:
CONFIG_ETH_ENABLED=y
# default:
CONFIG_ETH_USE_SPI_ETHERNET=y
# default:
# CONFIG_ETH_USE_OPENETH is not set
# default:
# CONFIG_ETH_TRANSMIT_MUTEX is not set
# end of Ethernet
```

Looks good.

```
#
# LWIP
#
# default:
CONFIG_LWIP_ENABLE=y
# default:
CONFIG_LWIP_LOCAL_HOSTNAME="espressif"
# default:
CONFIG_LWIP_TCPIP_TASK_PRIO=18
# default:
# CONFIG_LWIP_TCPIP_CORE_LOCKING is not set
CONFIG_LWIP_CHECK_THREAD_SAFETY=y
# default:
CONFIG_LWIP_DNS_SUPPORT_MDNS_QUERIES=y
# default:
# CONFIG_LWIP_L2_TO_L3_COPY is not set
# default:
# CONFIG_LWIP_IRAM_OPTIMIZATION is not set
# default:
# CONFIG_LWIP_EXTRA_IRAM_OPTIMIZATION is not set
# default:
CONFIG_LWIP_TIMERS_ONDEMAND=y
# default:
CONFIG_LWIP_MAX_SOCKETS=10
# default:
# CONFIG_LWIP_USE_ONLY_LWIP_SELECT is not set
# default:
# CONFIG_LWIP_SO_LINGER is not set
# default:
CONFIG_LWIP_SO_REUSE=y
# default:
CONFIG_LWIP_SO_REUSE_RXTOALL=y
# default:
# CONFIG_LWIP_SO_RCVBUF is not set
# default:
# CONFIG_LWIP_NETBUF_RECVINFO is not set
# default:
CONFIG_LWIP_IP_DEFAULT_TTL=64
# default:
CONFIG_LWIP_IP4_FRAG=y
# default:
# CONFIG_LWIP_IP4_REASSEMBLY is not set
# default:
CONFIG_LWIP_IP_REASS_MAX_PBUFS=10
# default:
# CONFIG_LWIP_IP_FORWARD is not set
# default:
# CONFIG_LWIP_STATS is not set
# default:
CONFIG_LWIP_ESP_GRATUITOUS_ARP=y
# default:
CONFIG_LWIP_GARP_TMR_INTERVAL=60
# default:
CONFIG_LWIP_TCPIP_RECVMBOX_SIZE=32
# default:
CONFIG_LWIP_DHCP_DOES_ARP_CHECK=y
# default:
# CONFIG_LWIP_DHCP_DOES_ACD_CHECK is not set
# default:
# CONFIG_LWIP_DHCP_DOES_NOT_CHECK_OFFERED_IP is not set
# default:
# CONFIG_LWIP_DHCP_DISABLE_CLIENT_ID is not set
# default:
CONFIG_LWIP_DHCP_DISABLE_VENDOR_CLASS_ID=y
# default:
# CONFIG_LWIP_DHCP_RESTORE_LAST_IP is not set
# default:
CONFIG_LWIP_DHCP_OPTIONS_LEN=69
# default:
CONFIG_LWIP_NUM_NETIF_CLIENT_DATA=0
# default:
CONFIG_LWIP_DHCP_COARSE_TIMER_SECS=1
```

That's a Bunch!

Actually, it's *just a start* of what LWIP configurations there are, but you get the jist.

Use these to:

- check whether your config keys actually made a dent in the build

e.g. AI agents often hallucinate keys that don't... exist. Don't blame them, correct them. Push them a bit.


## No need for `menuconfig`

Within the ESP-IDF ecosystem, you'd use a tool called `menuconfig` to view and edit such keys.

It can still be useful for debugging *why* a certain key got the value it did, but you'll likely need it very seldom.

<!--
This repo *might* carry a `_mc` folder, later, for using `menuconfig` when need be.

IF I do that, do it in a way that utilizes the already installed version within `~/.espressif`.
-->

