# Записи 1859001–1860000

[По модулям](README.md) · [Предыдущий том](symbols-1859.md) · [Следующий том](symbols-1861.md)

<a id="sym-1859001"></a>

## SSL_SESSION_get_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1663 · prototype

```
const unsigned char * SSL_SESSION_get_id(const SSL_SESSION * s,unsigned int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859002"></a>

## SSL_SESSION_get0_id_context

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1665 · prototype

```
const unsigned char * SSL_SESSION_get0_id_context(const SSL_SESSION * s,unsigned int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859003"></a>

## SSL_SESSION_get_compress_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1667 · prototype

```
__owur unsigned int SSL_SESSION_get_compress_id(const SSL_SESSION * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859004"></a>

## SSL_SESSION_print_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1669 · prototype

```
int SSL_SESSION_print_fp(FILE * fp,const SSL_SESSION * ses)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859005"></a>

## SSL_SESSION_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1671 · prototype

```
int SSL_SESSION_print(BIO * fp,const SSL_SESSION * ses)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859006"></a>

## SSL_SESSION_print_keylog

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1672 · prototype

```
int SSL_SESSION_print_keylog(BIO * bp,const SSL_SESSION * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859007"></a>

## SSL_SESSION_up_ref

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1673 · prototype

```
int SSL_SESSION_up_ref(SSL_SESSION * ses)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859008"></a>

## SSL_SESSION_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1674 · prototype

```
void SSL_SESSION_free(SSL_SESSION * ses)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859009"></a>

## i2d_SSL_SESSION

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1675 · prototype

```
__owur int i2d_SSL_SESSION(SSL_SESSION * in,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859010"></a>

## SSL_set_session

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1676 · prototype

```
__owur int SSL_set_session(SSL * to,SSL_SESSION * session)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859011"></a>

## SSL_CTX_add_session

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1677 · prototype

```
int SSL_CTX_add_session(SSL_CTX * ctx,SSL_SESSION * session)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859012"></a>

## SSL_CTX_remove_session

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1678 · prototype

```
int SSL_CTX_remove_session(SSL_CTX * ctx,SSL_SESSION * session)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859013"></a>

## SSL_CTX_set_generate_session_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1679 · prototype

```
__owur int SSL_CTX_set_generate_session_id(SSL_CTX * ctx,GEN_SESSION_CB cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859014"></a>

## SSL_set_generate_session_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1680 · prototype

```
__owur int SSL_set_generate_session_id(SSL * s,GEN_SESSION_CB cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859015"></a>

## SSL_has_matching_session_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1681 · prototype

```
__owur int SSL_has_matching_session_id(const SSL * s,const unsigned char * id,unsigned int id_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859016"></a>

## d2i_SSL_SESSION

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1684 · prototype

```
SSL_SESSION * d2i_SSL_SESSION(SSL_SESSION ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859017"></a>

## SSL_get_peer_certificate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1688 · prototype

```
__owur X509 * SSL_get_peer_certificate(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859018"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1691 · prototype

```
__owur STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859019"></a>

## SSL_CTX_get_verify_mode

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1693 · prototype

```
__owur int SSL_CTX_get_verify_mode(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859020"></a>

## SSL_CTX_get_verify_depth

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1694 · prototype

```
__owur int SSL_CTX_get_verify_depth(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859021"></a>

## SSL_CTX_get_verify_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1695 · prototype

```
__owur SSL_verify_cb SSL_CTX_get_verify_callback(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859022"></a>

## SSL_CTX_set_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1696 · prototype

```
void SSL_CTX_set_verify(SSL_CTX * ctx,int mode,SSL_verify_cb callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859023"></a>

## SSL_CTX_set_verify_depth

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1697 · prototype

```
void SSL_CTX_set_verify_depth(SSL_CTX * ctx,int depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859024"></a>

## SSL_CTX_set_cert_verify_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1698 · prototype

```
void SSL_CTX_set_cert_verify_callback(SSL_CTX * ctx,int (* cb)(X509_STORE_CTX *,void *),void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859025"></a>

## SSL_CTX_set_cert_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1701 · prototype

```
void SSL_CTX_set_cert_cb(SSL_CTX * c,int (* cb)(SSL * ssl,void * arg),void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859026"></a>

## SSL_CTX_use_RSAPrivateKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1704 · prototype

```
__owur int SSL_CTX_use_RSAPrivateKey(SSL_CTX * ctx,RSA * rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859027"></a>

## SSL_CTX_use_RSAPrivateKey_ASN1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1705 · prototype

```
__owur int SSL_CTX_use_RSAPrivateKey_ASN1(SSL_CTX * ctx,const unsigned char * d,long len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859028"></a>

## SSL_CTX_use_PrivateKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1708 · prototype

```
__owur int SSL_CTX_use_PrivateKey(SSL_CTX * ctx,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859029"></a>

## SSL_CTX_use_PrivateKey_ASN1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1709 · prototype

```
__owur int SSL_CTX_use_PrivateKey_ASN1(int pk,SSL_CTX * ctx,const unsigned char * d,long len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859030"></a>

## SSL_CTX_use_certificate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1711 · prototype

```
__owur int SSL_CTX_use_certificate(SSL_CTX * ctx,X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859031"></a>

## SSL_CTX_use_certificate_ASN1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1712 · prototype

```
__owur int SSL_CTX_use_certificate_ASN1(SSL_CTX * ctx,int len,const unsigned char * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859032"></a>

## SSL_CTX_use_cert_and_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1714 · prototype

```
__owur int SSL_CTX_use_cert_and_key(SSL_CTX * ctx,X509 * x509,EVP_PKEY * privatekey,STACK_OF (X509)* chain,int override)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859033"></a>

## SSL_CTX_set_default_passwd_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1717 · prototype

```
void SSL_CTX_set_default_passwd_cb(SSL_CTX * ctx,pem_password_cb * cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859034"></a>

## SSL_CTX_set_default_passwd_cb_userdata

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1718 · prototype

```
void SSL_CTX_set_default_passwd_cb_userdata(SSL_CTX * ctx,void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859035"></a>

## SSL_CTX_get_default_passwd_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1719 · prototype

```
pem_password_cb * SSL_CTX_get_default_passwd_cb(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859036"></a>

## SSL_CTX_get_default_passwd_cb_userdata

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1720 · prototype

```
void * SSL_CTX_get_default_passwd_cb_userdata(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859037"></a>

## SSL_set_default_passwd_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1721 · prototype

```
void SSL_set_default_passwd_cb(SSL * s,pem_password_cb * cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859038"></a>

## SSL_set_default_passwd_cb_userdata

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1722 · prototype

```
void SSL_set_default_passwd_cb_userdata(SSL * s,void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859039"></a>

## SSL_get_default_passwd_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1723 · prototype

```
pem_password_cb * SSL_get_default_passwd_cb(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859040"></a>

## SSL_get_default_passwd_cb_userdata

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1724 · prototype

```
void * SSL_get_default_passwd_cb_userdata(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859041"></a>

## SSL_CTX_check_private_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1726 · prototype

```
__owur int SSL_CTX_check_private_key(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859042"></a>

## SSL_check_private_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1727 · prototype

```
__owur int SSL_check_private_key(const SSL * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859043"></a>

## SSL_CTX_set_session_id_context

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1729 · prototype

```
__owur int SSL_CTX_set_session_id_context(SSL_CTX * ctx,const unsigned char * sid_ctx,unsigned int sid_ctx_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859044"></a>

## SSL_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1733 · prototype

```
SSL * SSL_new(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859045"></a>

## SSL_up_ref

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1734 · prototype

```
int SSL_up_ref(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859046"></a>

## SSL_is_dtls

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1735 · prototype

```
int SSL_is_dtls(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859047"></a>

## SSL_set_session_id_context

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1736 · prototype

```
__owur int SSL_set_session_id_context(SSL * ssl,const unsigned char * sid_ctx,unsigned int sid_ctx_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859048"></a>

## SSL_CTX_set_purpose

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1739 · prototype

```
__owur int SSL_CTX_set_purpose(SSL_CTX * ctx,int purpose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859049"></a>

## SSL_set_purpose

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1740 · prototype

```
__owur int SSL_set_purpose(SSL * ssl,int purpose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859050"></a>

## SSL_CTX_set_trust

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1741 · prototype

```
__owur int SSL_CTX_set_trust(SSL_CTX * ctx,int trust)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859051"></a>

## SSL_set_trust

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1742 · prototype

```
__owur int SSL_set_trust(SSL * ssl,int trust)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859052"></a>

## SSL_set1_host

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1744 · prototype

```
__owur int SSL_set1_host(SSL * s,const char * hostname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859053"></a>

## SSL_add1_host

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1745 · prototype

```
__owur int SSL_add1_host(SSL * s,const char * hostname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859054"></a>

## SSL_get0_peername

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1746 · prototype

```
__owur const char * SSL_get0_peername(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859055"></a>

## SSL_set_hostflags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1747 · prototype

```
void SSL_set_hostflags(SSL * s,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859056"></a>

## SSL_CTX_dane_enable

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1749 · prototype

```
__owur int SSL_CTX_dane_enable(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859057"></a>

## SSL_CTX_dane_mtype_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1750 · prototype

```
__owur int SSL_CTX_dane_mtype_set(SSL_CTX * ctx,const EVP_MD * md,uint8_t mtype,uint8_t ord)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859058"></a>

## SSL_dane_enable

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1752 · prototype

```
__owur int SSL_dane_enable(SSL * s,const char * basedomain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859059"></a>

## SSL_dane_tlsa_add

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1753 · prototype

```
__owur int SSL_dane_tlsa_add(SSL * s,uint8_t usage,uint8_t selector,uint8_t mtype,unsigned const char * data,size_t dlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859060"></a>

## SSL_get0_dane_authority

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1755 · prototype

```
__owur int SSL_get0_dane_authority(SSL * s,X509 ** mcert,EVP_PKEY ** mspki)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859061"></a>

## SSL_get0_dane_tlsa

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1756 · prototype

```
__owur int SSL_get0_dane_tlsa(SSL * s,uint8_t * usage,uint8_t * selector,uint8_t * mtype,unsigned const char ** data,size_t * dlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859062"></a>

## SSL_get0_dane

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1763 · prototype

```
SSL_DANE * SSL_get0_dane(SSL * ssl)
```

Комментарий исходника

```
Bridge opacity barrier between libcrypt and libssl, also needed to support
offline testing in test/danetest.c
```

<a id="sym-1859063"></a>

## SSL_CTX_dane_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1767 · prototype

```
unsigned long SSL_CTX_dane_set_flags(SSL_CTX * ctx,unsigned long flags)
```

Комментарий исходника

```
DANE flags
```

<a id="sym-1859064"></a>

## SSL_CTX_dane_clear_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1768 · prototype

```
unsigned long SSL_CTX_dane_clear_flags(SSL_CTX * ctx,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859065"></a>

## SSL_dane_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1769 · prototype

```
unsigned long SSL_dane_set_flags(SSL * ssl,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859066"></a>

## SSL_dane_clear_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1770 · prototype

```
unsigned long SSL_dane_clear_flags(SSL * ssl,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859067"></a>

## SSL_CTX_set1_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1772 · prototype

```
__owur int SSL_CTX_set1_param(SSL_CTX * ctx,X509_VERIFY_PARAM * vpm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859068"></a>

## SSL_set1_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1773 · prototype

```
__owur int SSL_set1_param(SSL * ssl,X509_VERIFY_PARAM * vpm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859069"></a>

## SSL_CTX_get0_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1775 · prototype

```
__owur X509_VERIFY_PARAM * SSL_CTX_get0_param(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859070"></a>

## SSL_get0_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1776 · prototype

```
__owur X509_VERIFY_PARAM * SSL_get0_param(SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859071"></a>

## SSL_CTX_set_srp_username

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1779 · prototype

```
int SSL_CTX_set_srp_username(SSL_CTX * ctx,char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859072"></a>

## SSL_CTX_set_srp_password

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1780 · prototype

```
int SSL_CTX_set_srp_password(SSL_CTX * ctx,char * password)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859073"></a>

## SSL_CTX_set_srp_strength

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1781 · prototype

```
int SSL_CTX_set_srp_strength(SSL_CTX * ctx,int strength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859074"></a>

## SSL_CTX_set_srp_client_pwd_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1782 · prototype

```
int SSL_CTX_set_srp_client_pwd_callback(SSL_CTX * ctx,char * (* cb)(SSL *,void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1859075"></a>

## SSL_CTX_set_srp_verify_param_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1784 · prototype

```
int SSL_CTX_set_srp_verify_param_callback(SSL_CTX * ctx,int (* cb)(SSL *,void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1859076"></a>

## SSL_CTX_set_srp_username_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1786 · prototype

```
int SSL_CTX_set_srp_username_callback(SSL_CTX * ctx,int (* cb)(SSL *,int *,void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1859077"></a>

## SSL_CTX_set_srp_cb_arg

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1788 · prototype

```
int SSL_CTX_set_srp_cb_arg(SSL_CTX * ctx,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859078"></a>

## SSL_set_srp_server_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1790 · prototype

```
int SSL_set_srp_server_param(SSL * s,const BIGNUM * N,const BIGNUM * g,BIGNUM * sa,BIGNUM * v,char * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859079"></a>

## SSL_set_srp_server_param_pw

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1792 · prototype

```
int SSL_set_srp_server_param_pw(SSL * s,const char * user,const char * pass,const char * grp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859080"></a>

## SSL_get_srp_g

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1795 · prototype

```
__owur BIGNUM * SSL_get_srp_g(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859081"></a>

## SSL_get_srp_N

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1796 · prototype

```
__owur BIGNUM * SSL_get_srp_N(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859082"></a>

## SSL_get_srp_username

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1798 · prototype

```
__owur char * SSL_get_srp_username(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859083"></a>

## SSL_get_srp_userinfo

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1799 · prototype

```
__owur char * SSL_get_srp_userinfo(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859084"></a>

## SSL_CTX_set_client_hello_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1811 · prototype

```
void SSL_CTX_set_client_hello_cb(SSL_CTX * c,SSL_client_hello_cb_fn cb,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859085"></a>

## SSL_client_hello_isv2

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1813 · prototype

```
int SSL_client_hello_isv2(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859086"></a>

## SSL_client_hello_get0_legacy_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1814 · prototype

```
unsigned int SSL_client_hello_get0_legacy_version(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859087"></a>

## SSL_client_hello_get0_random

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1815 · prototype

```
size_t SSL_client_hello_get0_random(SSL * s,const unsigned char ** out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859088"></a>

## SSL_client_hello_get0_session_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1816 · prototype

```
size_t SSL_client_hello_get0_session_id(SSL * s,const unsigned char ** out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859089"></a>

## SSL_client_hello_get0_ciphers

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1817 · prototype

```
size_t SSL_client_hello_get0_ciphers(SSL * s,const unsigned char ** out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859090"></a>

## SSL_client_hello_get0_compression_methods

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1818 · prototype

```
size_t SSL_client_hello_get0_compression_methods(SSL * s,const unsigned char ** out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859091"></a>

## SSL_client_hello_get1_extensions_present

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1820 · prototype

```
int SSL_client_hello_get1_extensions_present(SSL * s,int ** out,size_t * outlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859092"></a>

## SSL_client_hello_get0_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1821 · prototype

```
int SSL_client_hello_get0_ext(SSL * s,unsigned int type,const unsigned char ** out,size_t * outlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859093"></a>

## SSL_certs_clear

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1824 · prototype

```
void SSL_certs_clear(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859094"></a>

## SSL_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1825 · prototype

```
void SSL_free(SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859095"></a>

## SSL_waiting_for_async

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1830 · prototype

```
__owur int SSL_waiting_for_async(SSL * s)
```

Комментарий исходника

```
Windows application developer has to include windows.h to use these.
```

<a id="sym-1859096"></a>

## SSL_get_all_async_fds

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1831 · prototype

```
__owur int SSL_get_all_async_fds(SSL * s,OSSL_ASYNC_FD * fds,size_t * numfds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859097"></a>

## SSL_get_changed_async_fds

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1832 · prototype

```
__owur int SSL_get_changed_async_fds(SSL * s,OSSL_ASYNC_FD * addfd,size_t * numaddfds,OSSL_ASYNC_FD * delfd,size_t * numdelfds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859098"></a>

## SSL_accept

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1836 · prototype

```
__owur int SSL_accept(SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859099"></a>

## SSL_stateless

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1837 · prototype

```
__owur int SSL_stateless(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859100"></a>

## SSL_connect

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1838 · prototype

```
__owur int SSL_connect(SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859101"></a>

## SSL_read

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1839 · prototype

```
__owur int SSL_read(SSL * ssl,void * buf,int num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859102"></a>

## SSL_read_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1840 · prototype

```
__owur int SSL_read_ex(SSL * ssl,void * buf,size_t num,size_t * readbytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859103"></a>

## SSL_read_early_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1846 · prototype

```
__owur int SSL_read_early_data(SSL * s,void * buf,size_t num,size_t * readbytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859104"></a>

## SSL_peek

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1848 · prototype

```
__owur int SSL_peek(SSL * ssl,void * buf,int num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859105"></a>

## SSL_peek_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1849 · prototype

```
__owur int SSL_peek_ex(SSL * ssl,void * buf,size_t num,size_t * readbytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859106"></a>

## SSL_write

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1850 · prototype

```
__owur int SSL_write(SSL * ssl,const void * buf,int num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859107"></a>

## SSL_write_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1851 · prototype

```
__owur int SSL_write_ex(SSL * s,const void * buf,size_t num,size_t * written)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859108"></a>

## SSL_write_early_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1852 · prototype

```
__owur int SSL_write_early_data(SSL * s,const void * buf,size_t num,size_t * written)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859109"></a>

## SSL_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1854 · prototype

```
long SSL_ctrl(SSL * ssl,int cmd,long larg,void * parg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859110"></a>

## SSL_callback_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1855 · prototype

```
long SSL_callback_ctrl(SSL *,int,void (*)(void))
```

Реализация для этой записи пока не установлена.

<a id="sym-1859111"></a>

## SSL_CTX_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1856 · prototype

```
long SSL_CTX_ctrl(SSL_CTX * ctx,int cmd,long larg,void * parg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859112"></a>

## SSL_CTX_callback_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1857 · prototype

```
long SSL_CTX_callback_ctrl(SSL_CTX *,int,void (*)(void))
```

Реализация для этой записи пока не установлена.

<a id="sym-1859113"></a>

## SSL_get_early_data_status

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1863 · prototype

```
__owur int SSL_get_early_data_status(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859114"></a>

## SSL_get_error

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1865 · prototype

```
__owur int SSL_get_error(const SSL * s,int ret_code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859115"></a>

## SSL_get_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1866 · prototype

```
__owur const char * SSL_get_version(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859116"></a>

## SSL_CTX_set_ssl_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1869 · prototype

```
__owur int SSL_CTX_set_ssl_version(SSL_CTX * ctx,const SSL_METHOD * meth)
```

Комментарий исходника

```
This sets the 'default' SSL version that SSL_new() will create
```

<a id="sym-1859117"></a>

## DEPRECATEDIN_1_1_0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1873 · prototype

```
__owur const SSL_METHOD * SSLv3_method (void) DEPRECATEDIN_1_1_0(__owur const SSL_METHOD * SSLv3_server_method (void))
```

[Одноимённые определения макроса](macros.md#macro-461)

<a id="sym-1859118"></a>

## TLS_server_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1883 · prototype

```
__owur const SSL_METHOD * TLS_server_method(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859119"></a>

## TLS_client_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1884 · prototype

```
__owur const SSL_METHOD * TLS_client_method(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859120"></a>

## DEPRECATEDIN_1_1_0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1888 · prototype

```
__owur const SSL_METHOD * TLSv1_method (void) DEPRECATEDIN_1_1_0(__owur const SSL_METHOD * TLSv1_server_method (void))
```

[Одноимённые определения макроса](macros.md#macro-461)

<a id="sym-1859121"></a>

## DTLS_server_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1918 · prototype

```
__owur const SSL_METHOD * DTLS_server_method(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859122"></a>

## DTLS_client_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1919 · prototype

```
__owur const SSL_METHOD * DTLS_client_method(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859123"></a>

## DTLS_get_data_mtu

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1921 · prototype

```
__owur size_t DTLS_get_data_mtu(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859124"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1923 · prototype

```
__owur STACK_OF(SSL_CIPHER)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859125"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1924 · prototype

```
__owur STACK_OF(SSL_CIPHER)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859126"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1925 · prototype

```
__owur STACK_OF(SSL_CIPHER)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859127"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1926 · prototype

```
__owur STACK_OF(SSL_CIPHER)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859128"></a>

## SSL_do_handshake

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1928 · prototype

```
__owur int SSL_do_handshake(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859129"></a>

## SSL_key_update

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1929 · prototype

```
int SSL_key_update(SSL * s,int updatetype)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859130"></a>

## SSL_get_key_update_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1930 · prototype

```
int SSL_get_key_update_type(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859131"></a>

## SSL_renegotiate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1931 · prototype

```
int SSL_renegotiate(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859132"></a>

## SSL_renegotiate_abbreviated

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1932 · prototype

```
int SSL_renegotiate_abbreviated(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859133"></a>

## SSL_renegotiate_pending

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1933 · prototype

```
__owur int SSL_renegotiate_pending(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859134"></a>

## SSL_shutdown

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1934 · prototype

```
int SSL_shutdown(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859135"></a>

## SSL_verify_client_post_handshake

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1935 · prototype

```
__owur int SSL_verify_client_post_handshake(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859136"></a>

## SSL_CTX_set_post_handshake_auth

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1936 · prototype

```
void SSL_CTX_set_post_handshake_auth(SSL_CTX * ctx,int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859137"></a>

## SSL_set_post_handshake_auth

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1937 · prototype

```
void SSL_set_post_handshake_auth(SSL * s,int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859138"></a>

## SSL_CTX_get_ssl_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1939 · prototype

```
__owur const SSL_METHOD * SSL_CTX_get_ssl_method(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859139"></a>

## SSL_get_ssl_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1940 · prototype

```
__owur const SSL_METHOD * SSL_get_ssl_method(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859140"></a>

## SSL_set_ssl_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1941 · prototype

```
__owur int SSL_set_ssl_method(SSL * s,const SSL_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859141"></a>

## SSL_alert_type_string_long

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1942 · prototype

```
__owur const char * SSL_alert_type_string_long(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859142"></a>

## SSL_alert_type_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1943 · prototype

```
__owur const char * SSL_alert_type_string(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859143"></a>

## SSL_alert_desc_string_long

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1944 · prototype

```
__owur const char * SSL_alert_desc_string_long(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859144"></a>

## SSL_alert_desc_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1945 · prototype

```
__owur const char * SSL_alert_desc_string(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859145"></a>

## SSL_set0_CA_list

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1947 · prototype

```
void SSL_set0_CA_list(SSL * s,STACK_OF (X509_NAME)* name_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859146"></a>

## SSL_CTX_set0_CA_list

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1948 · prototype

```
void SSL_CTX_set0_CA_list(SSL_CTX * ctx,STACK_OF (X509_NAME)* name_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859147"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1949 · prototype

```
__owur const STACK_OF(X509_NAME)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859148"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1950 · prototype

```
__owur const STACK_OF(X509_NAME)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859149"></a>

## SSL_add1_to_CA_list

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1951 · prototype

```
__owur int SSL_add1_to_CA_list(SSL * ssl,const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859150"></a>

## SSL_CTX_add1_to_CA_list

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1952 · prototype

```
__owur int SSL_CTX_add1_to_CA_list(SSL_CTX * ctx,const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859151"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1953 · prototype

```
__owur const STACK_OF(X509_NAME)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859152"></a>

## SSL_set_client_CA_list

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1955 · prototype

```
void SSL_set_client_CA_list(SSL * s,STACK_OF (X509_NAME)* name_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859153"></a>

## SSL_CTX_set_client_CA_list

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1956 · prototype

```
void SSL_CTX_set_client_CA_list(SSL_CTX * ctx,STACK_OF (X509_NAME)* name_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859154"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1957 · prototype

```
__owur STACK_OF(X509_NAME)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859155"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1958 · prototype

```
__owur STACK_OF(X509_NAME)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859156"></a>

## SSL_add_client_CA

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1959 · prototype

```
__owur int SSL_add_client_CA(SSL * ssl,X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859157"></a>

## SSL_CTX_add_client_CA

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1960 · prototype

```
__owur int SSL_CTX_add_client_CA(SSL_CTX * ctx,X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859158"></a>

## SSL_set_connect_state

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1962 · prototype

```
void SSL_set_connect_state(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859159"></a>

## SSL_set_accept_state

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1963 · prototype

```
void SSL_set_accept_state(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859160"></a>

## SSL_get_default_timeout

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1965 · prototype

```
__owur long SSL_get_default_timeout(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859161"></a>

## SSL_CIPHER_description

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1971 · prototype

```
__owur char * SSL_CIPHER_description(const SSL_CIPHER *,char * buf,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859162"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1972 · prototype

```
__owur STACK_OF(X509_NAME)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859163"></a>

## SSL_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1974 · prototype

```
__owur SSL * SSL_dup(SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859164"></a>

## SSL_get_certificate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1976 · prototype

```
__owur X509 * SSL_get_certificate(const SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859165"></a>

## SSL_get_privatekey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1980 · prototype

```
struct:evp_pkey_st * SSL_get_privatekey(const SSL * ssl)
```

Комментарий исходника

```
EVP_PKEY
```

<a id="sym-1859166"></a>

## SSL_CTX_get0_certificate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1982 · prototype

```
__owur X509 * SSL_CTX_get0_certificate(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859167"></a>

## SSL_CTX_get0_privatekey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1983 · prototype

```
__owur EVP_PKEY * SSL_CTX_get0_privatekey(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859168"></a>

## SSL_CTX_set_quiet_shutdown

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1985 · prototype

```
void SSL_CTX_set_quiet_shutdown(SSL_CTX * ctx,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859169"></a>

## SSL_CTX_get_quiet_shutdown

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1986 · prototype

```
__owur int SSL_CTX_get_quiet_shutdown(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859170"></a>

## SSL_set_quiet_shutdown

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1987 · prototype

```
void SSL_set_quiet_shutdown(SSL * ssl,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859171"></a>

## SSL_get_quiet_shutdown

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1988 · prototype

```
__owur int SSL_get_quiet_shutdown(const SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859172"></a>

## SSL_set_shutdown

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1989 · prototype

```
void SSL_set_shutdown(SSL * ssl,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859173"></a>

## SSL_get_shutdown

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1990 · prototype

```
__owur int SSL_get_shutdown(const SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859174"></a>

## SSL_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1991 · prototype

```
__owur int SSL_version(const SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859175"></a>

## SSL_client_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1992 · prototype

```
__owur int SSL_client_version(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859176"></a>

## SSL_CTX_set_default_verify_paths

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1993 · prototype

```
__owur int SSL_CTX_set_default_verify_paths(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859177"></a>

## SSL_CTX_set_default_verify_dir

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1994 · prototype

```
__owur int SSL_CTX_set_default_verify_dir(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859178"></a>

## SSL_CTX_set_default_verify_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1995 · prototype

```
__owur int SSL_CTX_set_default_verify_file(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859179"></a>

## SSL_CTX_load_verify_locations

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1996 · prototype

```
__owur int SSL_CTX_load_verify_locations(SSL_CTX * ctx,const char * CAfile,const char * CApath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859180"></a>

## SSL_get_session

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1999 · prototype

```
__owur SSL_SESSION * SSL_get_session(const SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859181"></a>

## SSL_get1_session

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2000 · prototype

```
__owur SSL_SESSION * SSL_get1_session(SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859182"></a>

## SSL_get_SSL_CTX

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2001 · prototype

```
__owur SSL_CTX * SSL_get_SSL_CTX(const SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859183"></a>

## SSL_set_SSL_CTX

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2002 · prototype

```
SSL_CTX * SSL_set_SSL_CTX(SSL * ssl,SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859184"></a>

## SSL_set_info_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2003 · prototype

```
void SSL_set_info_callback(SSL * ssl,void (* cb)(const SSL * ssl,int type,int val))
```

Реализация для этой записи пока не установлена.

<a id="sym-1859185"></a>

## SSL_get_info_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2005 · prototype

```
void (*)(const SSL * ssl,int type,int val) SSL_get_info_callback(const SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859186"></a>

## SSL_get_state

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2007 · prototype

```
__owur OSSL_HANDSHAKE_STATE SSL_get_state(const SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859187"></a>

## SSL_set_verify_result

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2009 · prototype

```
void SSL_set_verify_result(SSL * ssl,long v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859188"></a>

## SSL_get_verify_result

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2010 · prototype

```
__owur long SSL_get_verify_result(const SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859189"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2011 · prototype

```
__owur STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859190"></a>

## SSL_get_client_random

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2013 · prototype

```
__owur size_t SSL_get_client_random(const SSL * ssl,unsigned char * out,size_t outlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859191"></a>

## SSL_get_server_random

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2015 · prototype

```
__owur size_t SSL_get_server_random(const SSL * ssl,unsigned char * out,size_t outlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859192"></a>

## SSL_SESSION_get_master_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2017 · prototype

```
__owur size_t SSL_SESSION_get_master_key(const SSL_SESSION * sess,unsigned char * out,size_t outlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859193"></a>

## SSL_SESSION_set1_master_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2019 · prototype

```
__owur int SSL_SESSION_set1_master_key(SSL_SESSION * sess,const unsigned char * in,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859194"></a>

## SSL_SESSION_get_max_fragment_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2021 · prototype

```
uint8_t SSL_SESSION_get_max_fragment_length(const SSL_SESSION * sess)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859195"></a>

## SSL_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2025 · prototype

```
__owur int SSL_set_ex_data(SSL * ssl,int idx,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859196"></a>

## SSL_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2026 · prototype

```
void * SSL_get_ex_data(const SSL * ssl,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859197"></a>

## SSL_SESSION_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2029 · prototype

```
__owur int SSL_SESSION_set_ex_data(SSL_SESSION * ss,int idx,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859198"></a>

## SSL_SESSION_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2030 · prototype

```
void * SSL_SESSION_get_ex_data(const SSL_SESSION * ss,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859199"></a>

## SSL_CTX_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2033 · prototype

```
__owur int SSL_CTX_set_ex_data(SSL_CTX * ssl,int idx,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859200"></a>

## SSL_CTX_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2034 · prototype

```
void * SSL_CTX_get_ex_data(const SSL_CTX * ssl,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859201"></a>

## SSL_get_ex_data_X509_STORE_CTX_idx

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2036 · prototype

```
__owur int SSL_get_ex_data_X509_STORE_CTX_idx(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859202"></a>

## SSL_CTX_set_default_read_buffer_len

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2075 · prototype

```
void SSL_CTX_set_default_read_buffer_len(SSL_CTX * ctx,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859203"></a>

## SSL_set_default_read_buffer_len

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2076 · prototype

```
void SSL_set_default_read_buffer_len(SSL * s,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859204"></a>

## SSL_CTX_set_tmp_dh_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2080 · prototype

```
void SSL_CTX_set_tmp_dh_callback(SSL_CTX * ctx,DH * (* dh)(SSL * ssl,int is_export,int keylength))
```

Комментарий исходника

```
NB: the |keylength| is only applicable when is_export is true
```

<a id="sym-1859205"></a>

## SSL_set_tmp_dh_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2083 · prototype

```
void SSL_set_tmp_dh_callback(SSL * ssl,DH * (* dh)(SSL * ssl,int is_export,int keylength))
```

Реализация для этой записи пока не установлена.

<a id="sym-1859206"></a>

## SSL_get_current_compression

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2088 · prototype

```
__owur const COMP_METHOD * SSL_get_current_compression(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859207"></a>

## SSL_get_current_expansion

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2089 · prototype

```
__owur const COMP_METHOD * SSL_get_current_expansion(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859208"></a>

## SSL_COMP_get_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2090 · prototype

```
__owur const char * SSL_COMP_get_name(const COMP_METHOD * comp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859209"></a>

## SSL_COMP_get0_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2091 · prototype

```
__owur const char * SSL_COMP_get0_name(const SSL_COMP * comp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859210"></a>

## SSL_COMP_get_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2092 · prototype

```
__owur int SSL_COMP_get_id(const SSL_COMP * comp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859211"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2093 · prototype

```
STACK_OF(SSL_COMP)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859212"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2094 · prototype

```
__owur STACK_OF(SSL_COMP)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859213"></a>

## SSL_COMP_add_compression_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2099 · prototype

```
__owur int SSL_COMP_add_compression_method(int id,COMP_METHOD * cm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859214"></a>

## SSL_CIPHER_find

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2101 · prototype

```
const SSL_CIPHER * SSL_CIPHER_find(SSL * ssl,const unsigned char * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859215"></a>

## SSL_CIPHER_get_cipher_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2102 · prototype

```
int SSL_CIPHER_get_cipher_nid(const SSL_CIPHER * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859216"></a>

## SSL_CIPHER_get_digest_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2103 · prototype

```
int SSL_CIPHER_get_digest_nid(const SSL_CIPHER * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859217"></a>

## SSL_bytes_to_cipher_list

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2104 · prototype

```
int SSL_bytes_to_cipher_list(SSL * s,const unsigned char * bytes,size_t len,int isv2format,STACK_OF (SSL_CIPHER)** sk,STACK_OF (SSL_CIPHER)** scsvs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859218"></a>

## SSL_set_session_ticket_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2109 · prototype

```
__owur int SSL_set_session_ticket_ext(SSL * s,void * ext_data,int ext_len)
```

Комментарий исходника

```
TLS extensions functions
```

<a id="sym-1859219"></a>

## SSL_set_session_ticket_ext_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2111 · prototype

```
__owur int SSL_set_session_ticket_ext_cb(SSL * s,tls_session_ticket_ext_cb_fn cb,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859220"></a>

## SSL_set_session_secret_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2116 · prototype

```
__owur int SSL_set_session_secret_cb(SSL * s,tls_session_secret_cb_fn session_secret_cb,void * arg)
```

Комментарий исходника

```
Pre-shared secret session resumption functions
```

<a id="sym-1859221"></a>

## SSL_CTX_set_not_resumable_session_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2120 · prototype

```
void SSL_CTX_set_not_resumable_session_callback(SSL_CTX * ctx,int (* cb)(SSL * ssl,int is_forward_secure))
```

Реализация для этой записи пока не установлена.

<a id="sym-1859222"></a>

## SSL_set_not_resumable_session_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2125 · prototype

```
void SSL_set_not_resumable_session_callback(SSL * ssl,int (* cb)(SSL * ssl,int is_forward_secure))
```

Реализация для этой записи пока не установлена.

<a id="sym-1859223"></a>

## SSL_CTX_set_record_padding_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2129 · prototype

```
void SSL_CTX_set_record_padding_callback(SSL_CTX * ctx,size_t (* cb)(SSL * ssl,int type,size_t len,void * arg))
```

Реализация для этой записи пока не установлена.

<a id="sym-1859224"></a>

## SSL_CTX_set_record_padding_callback_arg

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2132 · prototype

```
void SSL_CTX_set_record_padding_callback_arg(SSL_CTX * ctx,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859225"></a>

## SSL_CTX_get_record_padding_callback_arg

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2133 · prototype

```
void * SSL_CTX_get_record_padding_callback_arg(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859226"></a>

## SSL_CTX_set_block_padding

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2134 · prototype

```
int SSL_CTX_set_block_padding(SSL_CTX * ctx,size_t block_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859227"></a>

## SSL_set_record_padding_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2136 · prototype

```
void SSL_set_record_padding_callback(SSL * ssl,size_t (* cb)(SSL * ssl,int type,size_t len,void * arg))
```

Реализация для этой записи пока не установлена.

<a id="sym-1859228"></a>

## SSL_set_record_padding_callback_arg

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2139 · prototype

```
void SSL_set_record_padding_callback_arg(SSL * ssl,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859229"></a>

## SSL_get_record_padding_callback_arg

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2140 · prototype

```
void * SSL_get_record_padding_callback_arg(const SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859230"></a>

## SSL_set_block_padding

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2141 · prototype

```
int SSL_set_block_padding(SSL * ssl,size_t block_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859231"></a>

## SSL_set_num_tickets

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2143 · prototype

```
int SSL_set_num_tickets(SSL * s,size_t num_tickets)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859232"></a>

## SSL_get_num_tickets

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2144 · prototype

```
size_t SSL_get_num_tickets(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859233"></a>

## SSL_CTX_set_num_tickets

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2145 · prototype

```
int SSL_CTX_set_num_tickets(SSL_CTX * ctx,size_t num_tickets)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859234"></a>

## SSL_CTX_get_num_tickets

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2146 · prototype

```
size_t SSL_CTX_get_num_tickets(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859235"></a>

## SSL_session_reused

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2152 · prototype

```
__owur int SSL_session_reused(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859236"></a>

## SSL_is_server

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2153 · prototype

```
__owur int SSL_is_server(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859237"></a>

## SSL_CONF_CTX_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2155 · prototype

```
__owur __owur SSL_CONF_CTX * SSL_CONF_CTX_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859238"></a>

## SSL_CONF_CTX_finish

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2156 · prototype

```
int SSL_CONF_CTX_finish(SSL_CONF_CTX * cctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859239"></a>

## SSL_CONF_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2157 · prototype

```
void SSL_CONF_CTX_free(SSL_CONF_CTX * cctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859240"></a>

## SSL_CONF_CTX_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2158 · prototype

```
unsigned int SSL_CONF_CTX_set_flags(SSL_CONF_CTX * cctx,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859241"></a>

## SSL_CONF_CTX_clear_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2159 · prototype

```
__owur unsigned int SSL_CONF_CTX_clear_flags(SSL_CONF_CTX * cctx,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859242"></a>

## SSL_CONF_CTX_set1_prefix

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2161 · prototype

```
__owur int SSL_CONF_CTX_set1_prefix(SSL_CONF_CTX * cctx,const char * pre)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859243"></a>

## SSL_CONF_CTX_set_ssl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2163 · prototype

```
void SSL_CONF_CTX_set_ssl(SSL_CONF_CTX * cctx,SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859244"></a>

## SSL_CONF_CTX_set_ssl_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2164 · prototype

```
void SSL_CONF_CTX_set_ssl_ctx(SSL_CONF_CTX * cctx,SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859245"></a>

## SSL_CONF_cmd

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2166 · prototype

```
__owur int SSL_CONF_cmd(SSL_CONF_CTX * cctx,const char * cmd,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859246"></a>

## SSL_CONF_cmd_argv

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2167 · prototype

```
__owur int SSL_CONF_cmd_argv(SSL_CONF_CTX * cctx,int * pargc,char *** pargv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859247"></a>

## SSL_CONF_cmd_value_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2168 · prototype

```
__owur int SSL_CONF_cmd_value_type(SSL_CONF_CTX * cctx,const char * cmd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859248"></a>

## SSL_add_ssl_module

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2170 · prototype

```
void SSL_add_ssl_module(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859249"></a>

## SSL_config

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2171 · prototype

```
int SSL_config(SSL * s,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859250"></a>

## SSL_CTX_config

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2172 · prototype

```
int SSL_CTX_config(SSL_CTX * ctx,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859251"></a>

## SSL_trace

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2175 · prototype

```
void SSL_trace(int write_p,int version,int content_type,const void * buf,size_t len,SSL * ssl,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859252"></a>

## DTLSv1_listen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2180 · prototype

```
int DTLSv1_listen(SSL * s,BIO_ADDR * client)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859253"></a>

## SSL_set_ct_validation_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2206 · prototype

```
int SSL_set_ct_validation_callback(SSL * s,ssl_ct_validation_cb callback,void * arg)
```

Комментарий исходника

```
Sets a |callback| that is invoked upon receipt of ServerHelloDone to validate
the received SCTs.
If the callback returns a non-positive result, the connection is terminated.
Call this function before beginning a handshake.
If a NULL |callback| is provided, SCT validation is disabled.
|arg| is arbitrary userdata that will be passed to the callback whenever it
is invoked. Ownership of |arg| remains with the caller.

NOTE: A side-effect of setting a CT callback is that an OCSP stapled response
      will be requested.
```

<a id="sym-1859254"></a>

## SSL_CTX_set_ct_validation_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2208 · prototype

```
int SSL_CTX_set_ct_validation_callback(SSL_CTX * ctx,ssl_ct_validation_cb callback,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859255"></a>

## SSL_enable_ct

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2234 · prototype

```
int SSL_enable_ct(SSL * s,int validation_mode)
```

Комментарий исходника

```
Enable CT by setting up a callback that implements one of the built-in
validation variants.  The SSL_CT_VALIDATION_PERMISSIVE variant always
continues the handshake, the application can make appropriate decisions at
handshake completion.  The SSL_CT_VALIDATION_STRICT variant requires at
least one valid SCT, or else handshake termination will be requested.  The
handshake may continue anyway if SSL_VERIFY_NONE is in effect.
```

<a id="sym-1859256"></a>

## SSL_CTX_enable_ct

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2235 · prototype

```
int SSL_CTX_enable_ct(SSL_CTX * ctx,int validation_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859257"></a>

## SSL_ct_is_enabled

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2240 · prototype

```
int SSL_ct_is_enabled(const SSL * s)
```

Комментарий исходника

```
Report whether a non-NULL callback is enabled.
```

<a id="sym-1859258"></a>

## SSL_CTX_ct_is_enabled

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2241 · prototype

```
int SSL_CTX_ct_is_enabled(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859259"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2244 · prototype

```
const STACK_OF(SCT)
```

[Одноимённые определения макроса](macros.md#macro-1830)

Комментарий исходника

```
Gets the SCTs received from a connection
```

<a id="sym-1859260"></a>

## SSL_CTX_set_default_ctlog_list_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2253 · prototype

```
int SSL_CTX_set_default_ctlog_list_file(SSL_CTX * ctx)
```

Комментарий исходника

```
Loads the CT log list from the default location.
If a CTLOG_STORE has previously been set using SSL_CTX_set_ctlog_store,
the log information loaded from this file will be appended to the
CTLOG_STORE.
Returns 1 on success, 0 otherwise.
```

<a id="sym-1859261"></a>

## SSL_CTX_set_ctlog_list_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2262 · prototype

```
int SSL_CTX_set_ctlog_list_file(SSL_CTX * ctx,const char * path)
```

Комментарий исходника

```
Loads the CT log list from the specified file path.
If a CTLOG_STORE has previously been set using SSL_CTX_set_ctlog_store,
the log information loaded from this file will be appended to the
CTLOG_STORE.
Returns 1 on success, 0 otherwise.
```

<a id="sym-1859262"></a>

## SSL_CTX_set0_ctlog_store

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2268 · prototype

```
void SSL_CTX_set0_ctlog_store(SSL_CTX * ctx,CTLOG_STORE * logs)
```

Комментарий исходника

```
Sets the CT log list used by all SSL connections created from this SSL_CTX.
Ownership of the CTLOG_STORE is transferred to the SSL_CTX.
```

<a id="sym-1859263"></a>

## SSL_CTX_get0_ctlog_store

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2277 · prototype

```
const CTLOG_STORE * SSL_CTX_get0_ctlog_store(const SSL_CTX * ctx)
```

Комментарий исходника

```
Gets the CT log list used by all SSL connections created from this SSL_CTX.
This will be NULL unless one of the following functions has been called:
- SSL_CTX_set_default_ctlog_list_file
- SSL_CTX_set_ctlog_list_file
- SSL_CTX_set_ctlog_store
```

<a id="sym-1859264"></a>

## SSL_set_security_level

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2339 · prototype

```
void SSL_set_security_level(SSL * s,int level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859265"></a>

## SSL_get_security_level

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2340 · prototype

```
__owur int SSL_get_security_level(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859266"></a>

## SSL_set_security_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2341 · prototype

```
void SSL_set_security_callback(SSL * s,int (* cb)(const SSL * s,const SSL_CTX * ctx,int op,int bits,int nid,void * other,void * ex))
```

Реализация для этой записи пока не установлена.

<a id="sym-1859267"></a>

## SSL_get_security_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2345 · prototype

```
int (*)(const SSL * s,const SSL_CTX * ctx,int op,int bits,int nid,void * other,void * ex) SSL_get_security_callback(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859268"></a>

## SSL_set0_security_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2349 · prototype

```
void SSL_set0_security_ex_data(SSL * s,void * ex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859269"></a>

## SSL_get0_security_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2350 · prototype

```
__owur void * SSL_get0_security_ex_data(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859270"></a>

## SSL_CTX_set_security_level

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2352 · prototype

```
void SSL_CTX_set_security_level(SSL_CTX * ctx,int level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859271"></a>

## SSL_CTX_get_security_level

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2353 · prototype

```
__owur int SSL_CTX_get_security_level(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859272"></a>

## SSL_CTX_set_security_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2354 · prototype

```
void SSL_CTX_set_security_callback(SSL_CTX * ctx,int (* cb)(const SSL * s,const SSL_CTX * ctx,int op,int bits,int nid,void * other,void * ex))
```

Реализация для этой записи пока не установлена.

<a id="sym-1859273"></a>

## SSL_CTX_get_security_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2358 · prototype

```
int (*)(const SSL * s,const SSL_CTX * ctx,int op,int bits,int nid,void * other,void * ex) SSL_CTX_get_security_callback(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859274"></a>

## SSL_CTX_set0_security_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2364 · prototype

```
void SSL_CTX_set0_security_ex_data(SSL_CTX * ctx,void * ex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859275"></a>

## SSL_CTX_get0_security_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2365 · prototype

```
__owur void * SSL_CTX_get0_security_ex_data(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859276"></a>

## OPENSSL_init_ssl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2374 · prototype

```
int OPENSSL_init_ssl(uint64_t opts,const OPENSSL_INIT_SETTINGS * settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859277"></a>

## SSL_test_functions

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2377 · prototype

```
__owur const struct openssl_ssl_test_functions * SSL_test_functions(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859278"></a>

## SSL_free_buffers

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2380 · prototype

```
__owur int SSL_free_buffers(SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859279"></a>

## SSL_alloc_buffers

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2381 · prototype

```
__owur int SSL_alloc_buffers(SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859280"></a>

## SSL_CTX_set_session_ticket_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2423 · prototype

```
int SSL_CTX_set_session_ticket_cb(SSL_CTX * ctx,SSL_CTX_generate_session_ticket_fn gen_cb,SSL_CTX_decrypt_session_ticket_fn dec_cb,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859281"></a>

## SSL_SESSION_set1_ticket_appdata

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2427 · prototype

```
int SSL_SESSION_set1_ticket_appdata(SSL_SESSION * ss,const void * data,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859282"></a>

## SSL_SESSION_get0_ticket_appdata

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2428 · prototype

```
int SSL_SESSION_get0_ticket_appdata(SSL_SESSION * ss,void ** data,size_t * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859283"></a>

## DTLS_set_timer_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2434 · prototype

```
void DTLS_set_timer_cb(SSL * s,DTLS_timer_cb cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859284"></a>

## SSL_CTX_set_allow_early_data_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2438 · prototype

```
void SSL_CTX_set_allow_early_data_cb(SSL_CTX * ctx,SSL_allow_early_data_cb_fn cb,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859285"></a>

## SSL_set_allow_early_data_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 2441 · prototype

```
void SSL_set_allow_early_data_cb(SSL * s,SSL_allow_early_data_cb_fn cb,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859286"></a>

## ERR_load_SSL_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/sslerr.h, строка 21 · prototype

```
int ERR_load_SSL_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859287"></a>

## OPENSSL_sk_num

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/stack.h, строка 23 · prototype

```
int OPENSSL_sk_num(const OPENSSL_STACK *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859288"></a>

## OPENSSL_sk_value

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/stack.h, строка 24 · prototype

```
void * OPENSSL_sk_value(const OPENSSL_STACK *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859289"></a>

## OPENSSL_sk_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/stack.h, строка 26 · prototype

```
void * OPENSSL_sk_set(OPENSSL_STACK * st,int i,const void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859290"></a>

## OPENSSL_sk_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/stack.h, строка 28 · prototype

```
OPENSSL_STACK * OPENSSL_sk_new(OPENSSL_sk_compfunc cmp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859291"></a>

## OPENSSL_sk_new_null

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/stack.h, строка 29 · prototype

```
OPENSSL_STACK * OPENSSL_sk_new_null(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859292"></a>

## OPENSSL_sk_new_reserve

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/stack.h, строка 30 · prototype

```
OPENSSL_STACK * OPENSSL_sk_new_reserve(OPENSSL_sk_compfunc c,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859293"></a>

## OPENSSL_sk_reserve

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/stack.h, строка 31 · prototype

```
int OPENSSL_sk_reserve(OPENSSL_STACK * st,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859294"></a>

## OPENSSL_sk_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/stack.h, строка 32 · prototype

```
void OPENSSL_sk_free(OPENSSL_STACK *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859295"></a>

## OPENSSL_sk_pop_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/stack.h, строка 33 · prototype

```
void OPENSSL_sk_pop_free(OPENSSL_STACK * st,void (* func)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1859296"></a>

## OPENSSL_sk_deep_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/stack.h, строка 34 · prototype

```
OPENSSL_STACK * OPENSSL_sk_deep_copy(const OPENSSL_STACK *,OPENSSL_sk_copyfunc c,OPENSSL_sk_freefunc f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859297"></a>

## OPENSSL_sk_insert

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/stack.h, строка 37 · prototype

```
int OPENSSL_sk_insert(OPENSSL_STACK * sk,const void * data,int where)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859298"></a>

## OPENSSL_sk_delete

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/stack.h, строка 38 · prototype

```
void * OPENSSL_sk_delete(OPENSSL_STACK * st,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859299"></a>

## OPENSSL_sk_delete_ptr

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/stack.h, строка 39 · prototype

```
void * OPENSSL_sk_delete_ptr(OPENSSL_STACK * st,const void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859300"></a>

## OPENSSL_sk_find

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/stack.h, строка 40 · prototype

```
int OPENSSL_sk_find(OPENSSL_STACK * st,const void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859301"></a>

## OPENSSL_sk_find_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/stack.h, строка 41 · prototype

```
int OPENSSL_sk_find_ex(OPENSSL_STACK * st,const void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859302"></a>

## OPENSSL_sk_push

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/stack.h, строка 42 · prototype

```
int OPENSSL_sk_push(OPENSSL_STACK * st,const void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859303"></a>

## OPENSSL_sk_unshift

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/stack.h, строка 43 · prototype

```
int OPENSSL_sk_unshift(OPENSSL_STACK * st,const void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859304"></a>

## OPENSSL_sk_shift

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/stack.h, строка 44 · prototype

```
void * OPENSSL_sk_shift(OPENSSL_STACK * st)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859305"></a>

## OPENSSL_sk_pop

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/stack.h, строка 45 · prototype

```
void * OPENSSL_sk_pop(OPENSSL_STACK * st)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859306"></a>

## OPENSSL_sk_zero

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/stack.h, строка 46 · prototype

```
void OPENSSL_sk_zero(OPENSSL_STACK * st)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859307"></a>

## OPENSSL_sk_set_cmp_func

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/stack.h, строка 47 · prototype

```
OPENSSL_sk_compfunc OPENSSL_sk_set_cmp_func(OPENSSL_STACK * sk,OPENSSL_sk_compfunc cmp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859308"></a>

## OPENSSL_sk_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/stack.h, строка 49 · prototype

```
OPENSSL_STACK * OPENSSL_sk_dup(const OPENSSL_STACK * st)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859309"></a>

## OPENSSL_sk_sort

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/stack.h, строка 50 · prototype

```
void OPENSSL_sk_sort(OPENSSL_STACK * st)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859310"></a>

## OPENSSL_sk_is_sorted

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/stack.h, строка 51 · prototype

```
int OPENSSL_sk_is_sorted(const OPENSSL_STACK * st)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859311"></a>

## OSSL_STORE_open

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 49 · prototype

```
OSSL_STORE_CTX * OSSL_STORE_open(const char * uri,const UI_METHOD * ui_method,void * ui_data,OSSL_STORE_post_process_info_fn post_process,void * post_process_data)
```

Комментарий исходника

```
Open a channel given a URI.  The given UI method will be used any time the
loader needs extra input, for example when a password or pin is needed, and
will be passed the same user data every time it's needed in this context.

Returns a context reference which represents the channel to communicate
through.
```

<a id="sym-1859312"></a>

## OSSL_STORE_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 60 · prototype

```
int OSSL_STORE_ctrl(OSSL_STORE_CTX * ctx,int cmd,...)
```

Комментарий исходника

```
Control / fine tune the OSSL_STORE channel.  |cmd| determines what is to be
done, and depends on the underlying loader (use OSSL_STORE_get0_scheme to
determine which loader is used), except for common commands (see below).
Each command takes different arguments.
```

<a id="sym-1859313"></a>

## OSSL_STORE_vctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 61 · prototype

```
int OSSL_STORE_vctrl(OSSL_STORE_CTX * ctx,int cmd,va_list args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859314"></a>

## OSSL_STORE_load

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 79 · prototype

```
OSSL_STORE_INFO * OSSL_STORE_load(OSSL_STORE_CTX * ctx)
```

Комментарий исходника

```
Read one data item (a key, a cert, a CRL) that is supported by the OSSL_STORE
functionality, given a context.
Returns a OSSL_STORE_INFO pointer, from which OpenSSL typed data can be
extracted with OSSL_STORE_INFO_get0_PKEY(), OSSL_STORE_INFO_get0_CERT(), ...
NULL is returned on error, which may include that the data found at the URI
can't be figured out for certain or is ambiguous.
```

<a id="sym-1859315"></a>

## OSSL_STORE_eof

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 85 · prototype

```
int OSSL_STORE_eof(OSSL_STORE_CTX * ctx)
```

Комментарий исходника

```
Check if end of data (end of file) is reached
Returns 1 on end, 0 otherwise.
```

<a id="sym-1859316"></a>

## OSSL_STORE_error

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 91 · prototype

```
int OSSL_STORE_error(OSSL_STORE_CTX * ctx)
```

Комментарий исходника

```
Check if an error occurred
Returns 1 if it did, 0 otherwise.
```

<a id="sym-1859317"></a>

## OSSL_STORE_close

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 97 · prototype

```
int OSSL_STORE_close(OSSL_STORE_CTX * ctx)
```

Комментарий исходника

```
Close the channel
Returns 1 on success, 0 on error.
```

<a id="sym-1859318"></a>

## OSSL_STORE_INFO_new_NAME

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 123 · prototype

```
OSSL_STORE_INFO * OSSL_STORE_INFO_new_NAME(char * name)
```

Комментарий исходника

```
Functions to generate OSSL_STORE_INFOs, one function for each type we
support having in them, as well as a generic constructor.

In all cases, ownership of the object is transferred to the OSSL_STORE_INFO
and will therefore be freed when the OSSL_STORE_INFO is freed.
```

<a id="sym-1859319"></a>

## OSSL_STORE_INFO_set0_NAME_description

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 124 · prototype

```
int OSSL_STORE_INFO_set0_NAME_description(OSSL_STORE_INFO * info,char * desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859320"></a>

## OSSL_STORE_INFO_new_PARAMS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 125 · prototype

```
OSSL_STORE_INFO * OSSL_STORE_INFO_new_PARAMS(EVP_PKEY * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859321"></a>

## OSSL_STORE_INFO_new_PKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 126 · prototype

```
OSSL_STORE_INFO * OSSL_STORE_INFO_new_PKEY(EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859322"></a>

## OSSL_STORE_INFO_new_CERT

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 127 · prototype

```
OSSL_STORE_INFO * OSSL_STORE_INFO_new_CERT(X509 * x509)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859323"></a>

## OSSL_STORE_INFO_new_CRL

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 128 · prototype

```
OSSL_STORE_INFO * OSSL_STORE_INFO_new_CRL(X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859324"></a>

## OSSL_STORE_INFO_get_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 133 · prototype

```
int OSSL_STORE_INFO_get_type(const OSSL_STORE_INFO * info)
```

Комментарий исходника

```
Functions to try to extract data from a OSSL_STORE_INFO.
```

<a id="sym-1859325"></a>

## OSSL_STORE_INFO_get0_NAME

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 134 · prototype

```
const char * OSSL_STORE_INFO_get0_NAME(const OSSL_STORE_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859326"></a>

## OSSL_STORE_INFO_get1_NAME

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 135 · prototype

```
char * OSSL_STORE_INFO_get1_NAME(const OSSL_STORE_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859327"></a>

## OSSL_STORE_INFO_get0_NAME_description

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 136 · prototype

```
const char * OSSL_STORE_INFO_get0_NAME_description(const OSSL_STORE_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859328"></a>

## OSSL_STORE_INFO_get1_NAME_description

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 137 · prototype

```
char * OSSL_STORE_INFO_get1_NAME_description(const OSSL_STORE_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859329"></a>

## OSSL_STORE_INFO_get0_PARAMS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 138 · prototype

```
EVP_PKEY * OSSL_STORE_INFO_get0_PARAMS(const OSSL_STORE_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859330"></a>

## OSSL_STORE_INFO_get1_PARAMS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 139 · prototype

```
EVP_PKEY * OSSL_STORE_INFO_get1_PARAMS(const OSSL_STORE_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859331"></a>

## OSSL_STORE_INFO_get0_PKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 140 · prototype

```
EVP_PKEY * OSSL_STORE_INFO_get0_PKEY(const OSSL_STORE_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859332"></a>

## OSSL_STORE_INFO_get1_PKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 141 · prototype

```
EVP_PKEY * OSSL_STORE_INFO_get1_PKEY(const OSSL_STORE_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859333"></a>

## OSSL_STORE_INFO_get0_CERT

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 142 · prototype

```
X509 * OSSL_STORE_INFO_get0_CERT(const OSSL_STORE_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859334"></a>

## OSSL_STORE_INFO_get1_CERT

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 143 · prototype

```
X509 * OSSL_STORE_INFO_get1_CERT(const OSSL_STORE_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859335"></a>

## OSSL_STORE_INFO_get0_CRL

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 144 · prototype

```
X509_CRL * OSSL_STORE_INFO_get0_CRL(const OSSL_STORE_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859336"></a>

## OSSL_STORE_INFO_get1_CRL

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 145 · prototype

```
X509_CRL * OSSL_STORE_INFO_get1_CRL(const OSSL_STORE_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859337"></a>

## OSSL_STORE_INFO_type_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 147 · prototype

```
const char * OSSL_STORE_INFO_type_string(int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859338"></a>

## OSSL_STORE_INFO_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 152 · prototype

```
void OSSL_STORE_INFO_free(OSSL_STORE_INFO * info)
```

Комментарий исходника

```
Free the OSSL_STORE_INFO
```

<a id="sym-1859339"></a>

## OSSL_STORE_supports_search

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 167 · prototype

```
int OSSL_STORE_supports_search(OSSL_STORE_CTX * ctx,int search_type)
```

Комментарий исходника

```
To check what search types the scheme handler supports
```

<a id="sym-1859340"></a>

## OSSL_STORE_SEARCH_by_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 174 · prototype

```
OSSL_STORE_SEARCH * OSSL_STORE_SEARCH_by_name(X509_NAME * name)
```

Комментарий исходника

```
The input is considered to be owned by the caller, and must therefore
remain present throughout the lifetime of the returned OSSL_STORE_SEARCH
```

<a id="sym-1859341"></a>

## OSSL_STORE_SEARCH_by_issuer_serial

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 175 · prototype

```
OSSL_STORE_SEARCH * OSSL_STORE_SEARCH_by_issuer_serial(X509_NAME * name,const ASN1_INTEGER * serial)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859342"></a>

## OSSL_STORE_SEARCH_by_key_fingerprint

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 178 · prototype

```
OSSL_STORE_SEARCH * OSSL_STORE_SEARCH_by_key_fingerprint(const EVP_MD * digest,const unsigned char * bytes,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859343"></a>

## OSSL_STORE_SEARCH_by_alias

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 181 · prototype

```
OSSL_STORE_SEARCH * OSSL_STORE_SEARCH_by_alias(const char * alias)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859344"></a>

## OSSL_STORE_SEARCH_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 184 · prototype

```
void OSSL_STORE_SEARCH_free(OSSL_STORE_SEARCH * search)
```

Комментарий исходника

```
Search term destructor
```

<a id="sym-1859345"></a>

## OSSL_STORE_SEARCH_get_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 187 · prototype

```
int OSSL_STORE_SEARCH_get_type(const OSSL_STORE_SEARCH * criterion)
```

Комментарий исходника

```
Search term accessors
```

<a id="sym-1859346"></a>

## OSSL_STORE_SEARCH_get0_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 188 · prototype

```
X509_NAME * OSSL_STORE_SEARCH_get0_name(OSSL_STORE_SEARCH * criterion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859347"></a>

## OSSL_STORE_SEARCH_get0_serial

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 189 · prototype

```
const ASN1_INTEGER * OSSL_STORE_SEARCH_get0_serial(const OSSL_STORE_SEARCH * criterion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859348"></a>

## OSSL_STORE_SEARCH_get0_bytes

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 191 · prototype

```
const unsigned char * OSSL_STORE_SEARCH_get0_bytes(const OSSL_STORE_SEARCH * criterion,size_t * length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859349"></a>

## OSSL_STORE_SEARCH_get0_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 193 · prototype

```
const char * OSSL_STORE_SEARCH_get0_string(const OSSL_STORE_SEARCH * criterion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859350"></a>

## OSSL_STORE_SEARCH_get0_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 194 · prototype

```
const EVP_MD * OSSL_STORE_SEARCH_get0_digest(const OSSL_STORE_SEARCH * criterion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859351"></a>

## OSSL_STORE_expect

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 200 · prototype

```
int OSSL_STORE_expect(OSSL_STORE_CTX * ctx,int expected_type)
```

Комментарий исходника

```
Add search criterion and expected return type (which can be unspecified)
to the loading channel.  This MUST happen before the first OSSL_STORE_load().
```

<a id="sym-1859352"></a>

## OSSL_STORE_find

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 201 · prototype

```
int OSSL_STORE_find(OSSL_STORE_CTX * ctx,OSSL_STORE_SEARCH * search)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859353"></a>

## OSSL_STORE_LOADER_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 213 · prototype

```
OSSL_STORE_LOADER * OSSL_STORE_LOADER_new(ENGINE * e,const char * scheme)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859354"></a>

## OSSL_STORE_LOADER_get0_engine

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 214 · prototype

```
const ENGINE * OSSL_STORE_LOADER_get0_engine(const OSSL_STORE_LOADER * loader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859355"></a>

## OSSL_STORE_LOADER_get0_scheme

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 215 · prototype

```
const char * OSSL_STORE_LOADER_get0_scheme(const OSSL_STORE_LOADER * loader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859356"></a>

## OSSL_STORE_LOADER_set_open

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 223 · prototype

```
int OSSL_STORE_LOADER_set_open(OSSL_STORE_LOADER * loader,OSSL_STORE_open_fn open_function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859357"></a>

## OSSL_STORE_LOADER_set_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 227 · prototype

```
int OSSL_STORE_LOADER_set_ctrl(OSSL_STORE_LOADER * loader,OSSL_STORE_ctrl_fn ctrl_function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859358"></a>

## OSSL_STORE_LOADER_set_expect

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 230 · prototype

```
int OSSL_STORE_LOADER_set_expect(OSSL_STORE_LOADER * loader,OSSL_STORE_expect_fn expect_function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859359"></a>

## OSSL_STORE_LOADER_set_find

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 234 · prototype

```
int OSSL_STORE_LOADER_set_find(OSSL_STORE_LOADER * loader,OSSL_STORE_find_fn find_function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859360"></a>

## OSSL_STORE_LOADER_set_load

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 239 · prototype

```
int OSSL_STORE_LOADER_set_load(OSSL_STORE_LOADER * loader,OSSL_STORE_load_fn load_function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859361"></a>

## OSSL_STORE_LOADER_set_eof

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 242 · prototype

```
int OSSL_STORE_LOADER_set_eof(OSSL_STORE_LOADER * loader,OSSL_STORE_eof_fn eof_function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859362"></a>

## OSSL_STORE_LOADER_set_error

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 245 · prototype

```
int OSSL_STORE_LOADER_set_error(OSSL_STORE_LOADER * loader,OSSL_STORE_error_fn error_function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859363"></a>

## OSSL_STORE_LOADER_set_close

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 248 · prototype

```
int OSSL_STORE_LOADER_set_close(OSSL_STORE_LOADER * loader,OSSL_STORE_close_fn close_function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859364"></a>

## OSSL_STORE_LOADER_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 250 · prototype

```
void OSSL_STORE_LOADER_free(OSSL_STORE_LOADER * loader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859365"></a>

## OSSL_STORE_register_loader

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 252 · prototype

```
int OSSL_STORE_register_loader(OSSL_STORE_LOADER * loader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859366"></a>

## OSSL_STORE_unregister_loader

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 253 · prototype

```
OSSL_STORE_LOADER * OSSL_STORE_unregister_loader(const char * scheme)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859367"></a>

## OSSL_STORE_do_all_loaders

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/store.h, строка 259 · prototype

```
int OSSL_STORE_do_all_loaders(void (* do_function)(const OSSL_STORE_LOADER * loader,void * do_arg),void * do_arg)
```

Комментарий исходника

```
-
 Functions to list STORE loaders
 -------------------------------
```

<a id="sym-1859368"></a>

## ERR_load_OSSL_STORE_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/storeerr.h, строка 21 · prototype

```
int ERR_load_OSSL_STORE_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859369"></a>

## SSL_CTX_set_tlsext_max_fragment_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/tls1.h, строка 211 · prototype

```
int SSL_CTX_set_tlsext_max_fragment_length(SSL_CTX * ctx,uint8_t mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859370"></a>

## SSL_set_tlsext_max_fragment_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/tls1.h, строка 212 · prototype

```
int SSL_set_tlsext_max_fragment_length(SSL * ssl,uint8_t mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859371"></a>

## SSL_get_servername

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/tls1.h, строка 216 · prototype

```
__owur const char * SSL_get_servername(const SSL * s,const int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859372"></a>

## SSL_get_servername_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/tls1.h, строка 217 · prototype

```
__owur int SSL_get_servername_type(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859373"></a>

## SSL_export_keying_material

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/tls1.h, строка 225 · prototype

```
__owur int SSL_export_keying_material(SSL * s,unsigned char * out,size_t olen,const char * label,size_t llen,const unsigned char * context,size_t contextlen,int use_context)
```

Комментарий исходника

```
SSL_export_keying_material exports a value derived from the master secret,
as specified in RFC 5705. It writes |olen| bytes to |out| given a label and
optional context. (Since a zero length context is allowed, the |use_context|
flag controls whether a context is included.) It returns 1 on success and
0 or -1 otherwise.
```

<a id="sym-1859374"></a>

## SSL_export_keying_material_early

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/tls1.h, строка 237 · prototype

```
__owur int SSL_export_keying_material_early(SSL * s,unsigned char * out,size_t olen,const char * label,size_t llen,const unsigned char * context,size_t contextlen)
```

Комментарий исходника

```
SSL_export_keying_material_early exports a value derived from the
early exporter master secret, as specified in
https://tools.ietf.org/html/draft-ietf-tls-tls13-23. It writes
|olen| bytes to |out| given a label and optional context. It
returns 1 on success and 0 otherwise.
```

<a id="sym-1859375"></a>

## SSL_get_peer_signature_type_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/tls1.h, строка 243 · prototype

```
int SSL_get_peer_signature_type_nid(const SSL * s,int * pnid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859376"></a>

## SSL_get_signature_type_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/tls1.h, строка 244 · prototype

```
int SSL_get_signature_type_nid(const SSL * s,int * pnid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859377"></a>

## SSL_get_sigalgs

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/tls1.h, строка 246 · prototype

```
int SSL_get_sigalgs(SSL * s,int idx,int * psign,int * phash,int * psignandhash,unsigned char * rsig,unsigned char * rhash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859378"></a>

## SSL_get_shared_sigalgs

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/tls1.h, строка 250 · prototype

```
int SSL_get_shared_sigalgs(SSL * s,int idx,int * psign,int * phash,int * psignandhash,unsigned char * rsig,unsigned char * rhash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859379"></a>

## SSL_check_chain

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/tls1.h, строка 254 · prototype

```
__owur int SSL_check_chain(SSL * s,X509 * x,EVP_PKEY * pk,STACK_OF (X509)* chain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859380"></a>

## TS_REQ_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 71 · prototype

```
TS_REQ * TS_REQ_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859381"></a>

## TS_REQ_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 72 · prototype

```
void TS_REQ_free(TS_REQ * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859382"></a>

## i2d_TS_REQ

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 73 · prototype

```
int i2d_TS_REQ(const TS_REQ * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859383"></a>

## d2i_TS_REQ

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 74 · prototype

```
TS_REQ * d2i_TS_REQ(TS_REQ ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859384"></a>

## TS_REQ_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 76 · prototype

```
TS_REQ * TS_REQ_dup(TS_REQ * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859385"></a>

## d2i_TS_REQ_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 79 · prototype

```
TS_REQ * d2i_TS_REQ_fp(FILE * fp,TS_REQ ** a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859386"></a>

## i2d_TS_REQ_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 80 · prototype

```
int i2d_TS_REQ_fp(FILE * fp,TS_REQ * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859387"></a>

## d2i_TS_REQ_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 82 · prototype

```
TS_REQ * d2i_TS_REQ_bio(BIO * fp,TS_REQ ** a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859388"></a>

## i2d_TS_REQ_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 83 · prototype

```
int i2d_TS_REQ_bio(BIO * fp,TS_REQ * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859389"></a>

## TS_MSG_IMPRINT_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 85 · prototype

```
TS_MSG_IMPRINT * TS_MSG_IMPRINT_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859390"></a>

## TS_MSG_IMPRINT_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 86 · prototype

```
void TS_MSG_IMPRINT_free(TS_MSG_IMPRINT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859391"></a>

## i2d_TS_MSG_IMPRINT

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 87 · prototype

```
int i2d_TS_MSG_IMPRINT(const TS_MSG_IMPRINT * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859392"></a>

## d2i_TS_MSG_IMPRINT

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 88 · prototype

```
TS_MSG_IMPRINT * d2i_TS_MSG_IMPRINT(TS_MSG_IMPRINT ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859393"></a>

## TS_MSG_IMPRINT_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 91 · prototype

```
TS_MSG_IMPRINT * TS_MSG_IMPRINT_dup(TS_MSG_IMPRINT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859394"></a>

## d2i_TS_MSG_IMPRINT_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 94 · prototype

```
TS_MSG_IMPRINT * d2i_TS_MSG_IMPRINT_fp(FILE * fp,TS_MSG_IMPRINT ** a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859395"></a>

## i2d_TS_MSG_IMPRINT_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 95 · prototype

```
int i2d_TS_MSG_IMPRINT_fp(FILE * fp,TS_MSG_IMPRINT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859396"></a>

## d2i_TS_MSG_IMPRINT_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 97 · prototype

```
TS_MSG_IMPRINT * d2i_TS_MSG_IMPRINT_bio(BIO * bio,TS_MSG_IMPRINT ** a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859397"></a>

## i2d_TS_MSG_IMPRINT_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 98 · prototype

```
int i2d_TS_MSG_IMPRINT_bio(BIO * bio,TS_MSG_IMPRINT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859398"></a>

## TS_RESP_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 100 · prototype

```
TS_RESP * TS_RESP_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859399"></a>

## TS_RESP_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 101 · prototype

```
void TS_RESP_free(TS_RESP * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859400"></a>

## i2d_TS_RESP

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 102 · prototype

```
int i2d_TS_RESP(const TS_RESP * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859401"></a>

## d2i_TS_RESP

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 103 · prototype

```
TS_RESP * d2i_TS_RESP(TS_RESP ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859402"></a>

## PKCS7_to_TS_TST_INFO

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 104 · prototype

```
TS_TST_INFO * PKCS7_to_TS_TST_INFO(PKCS7 * token)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859403"></a>

## TS_RESP_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 105 · prototype

```
TS_RESP * TS_RESP_dup(TS_RESP * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859404"></a>

## d2i_TS_RESP_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 108 · prototype

```
TS_RESP * d2i_TS_RESP_fp(FILE * fp,TS_RESP ** a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859405"></a>

## i2d_TS_RESP_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 109 · prototype

```
int i2d_TS_RESP_fp(FILE * fp,TS_RESP * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859406"></a>

## d2i_TS_RESP_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 111 · prototype

```
TS_RESP * d2i_TS_RESP_bio(BIO * bio,TS_RESP ** a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859407"></a>

## i2d_TS_RESP_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 112 · prototype

```
int i2d_TS_RESP_bio(BIO * bio,TS_RESP * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859408"></a>

## TS_STATUS_INFO_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 114 · prototype

```
TS_STATUS_INFO * TS_STATUS_INFO_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859409"></a>

## TS_STATUS_INFO_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 115 · prototype

```
void TS_STATUS_INFO_free(TS_STATUS_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859410"></a>

## i2d_TS_STATUS_INFO

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 116 · prototype

```
int i2d_TS_STATUS_INFO(const TS_STATUS_INFO * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859411"></a>

## d2i_TS_STATUS_INFO

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 117 · prototype

```
TS_STATUS_INFO * d2i_TS_STATUS_INFO(TS_STATUS_INFO ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859412"></a>

## TS_STATUS_INFO_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 119 · prototype

```
TS_STATUS_INFO * TS_STATUS_INFO_dup(TS_STATUS_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859413"></a>

## TS_TST_INFO_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 121 · prototype

```
TS_TST_INFO * TS_TST_INFO_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859414"></a>

## TS_TST_INFO_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 122 · prototype

```
void TS_TST_INFO_free(TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859415"></a>

## i2d_TS_TST_INFO

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 123 · prototype

```
int i2d_TS_TST_INFO(const TS_TST_INFO * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859416"></a>

## d2i_TS_TST_INFO

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 124 · prototype

```
TS_TST_INFO * d2i_TS_TST_INFO(TS_TST_INFO ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859417"></a>

## TS_TST_INFO_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 126 · prototype

```
TS_TST_INFO * TS_TST_INFO_dup(TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859418"></a>

## d2i_TS_TST_INFO_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 129 · prototype

```
TS_TST_INFO * d2i_TS_TST_INFO_fp(FILE * fp,TS_TST_INFO ** a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859419"></a>

## i2d_TS_TST_INFO_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 130 · prototype

```
int i2d_TS_TST_INFO_fp(FILE * fp,TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859420"></a>

## d2i_TS_TST_INFO_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 132 · prototype

```
TS_TST_INFO * d2i_TS_TST_INFO_bio(BIO * bio,TS_TST_INFO ** a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859421"></a>

## i2d_TS_TST_INFO_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 133 · prototype

```
int i2d_TS_TST_INFO_bio(BIO * bio,TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859422"></a>

## TS_ACCURACY_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 135 · prototype

```
TS_ACCURACY * TS_ACCURACY_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859423"></a>

## TS_ACCURACY_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 136 · prototype

```
void TS_ACCURACY_free(TS_ACCURACY * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859424"></a>

## i2d_TS_ACCURACY

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 137 · prototype

```
int i2d_TS_ACCURACY(const TS_ACCURACY * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859425"></a>

## d2i_TS_ACCURACY

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 138 · prototype

```
TS_ACCURACY * d2i_TS_ACCURACY(TS_ACCURACY ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859426"></a>

## TS_ACCURACY_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 140 · prototype

```
TS_ACCURACY * TS_ACCURACY_dup(TS_ACCURACY * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859427"></a>

## ESS_ISSUER_SERIAL_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 142 · prototype

```
ESS_ISSUER_SERIAL * ESS_ISSUER_SERIAL_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859428"></a>

## ESS_ISSUER_SERIAL_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 143 · prototype

```
void ESS_ISSUER_SERIAL_free(ESS_ISSUER_SERIAL * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859429"></a>

## i2d_ESS_ISSUER_SERIAL

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 144 · prototype

```
int i2d_ESS_ISSUER_SERIAL(const ESS_ISSUER_SERIAL * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859430"></a>

## d2i_ESS_ISSUER_SERIAL

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 145 · prototype

```
ESS_ISSUER_SERIAL * d2i_ESS_ISSUER_SERIAL(ESS_ISSUER_SERIAL ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859431"></a>

## ESS_ISSUER_SERIAL_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 148 · prototype

```
ESS_ISSUER_SERIAL * ESS_ISSUER_SERIAL_dup(ESS_ISSUER_SERIAL * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859432"></a>

## ESS_CERT_ID_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 150 · prototype

```
ESS_CERT_ID * ESS_CERT_ID_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859433"></a>

## ESS_CERT_ID_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 151 · prototype

```
void ESS_CERT_ID_free(ESS_CERT_ID * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859434"></a>

## i2d_ESS_CERT_ID

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 152 · prototype

```
int i2d_ESS_CERT_ID(const ESS_CERT_ID * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859435"></a>

## d2i_ESS_CERT_ID

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 153 · prototype

```
ESS_CERT_ID * d2i_ESS_CERT_ID(ESS_CERT_ID ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859436"></a>

## ESS_CERT_ID_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 155 · prototype

```
ESS_CERT_ID * ESS_CERT_ID_dup(ESS_CERT_ID * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859437"></a>

## ESS_SIGNING_CERT_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 157 · prototype

```
ESS_SIGNING_CERT * ESS_SIGNING_CERT_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859438"></a>

## ESS_SIGNING_CERT_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 158 · prototype

```
void ESS_SIGNING_CERT_free(ESS_SIGNING_CERT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859439"></a>

## i2d_ESS_SIGNING_CERT

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 159 · prototype

```
int i2d_ESS_SIGNING_CERT(const ESS_SIGNING_CERT * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859440"></a>

## d2i_ESS_SIGNING_CERT

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 160 · prototype

```
ESS_SIGNING_CERT * d2i_ESS_SIGNING_CERT(ESS_SIGNING_CERT ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859441"></a>

## ESS_SIGNING_CERT_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 162 · prototype

```
ESS_SIGNING_CERT * ESS_SIGNING_CERT_dup(ESS_SIGNING_CERT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859442"></a>

## ESS_CERT_ID_V2_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 164 · prototype

```
ESS_CERT_ID_V2 * ESS_CERT_ID_V2_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859443"></a>

## ESS_CERT_ID_V2_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 165 · prototype

```
void ESS_CERT_ID_V2_free(ESS_CERT_ID_V2 * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859444"></a>

## i2d_ESS_CERT_ID_V2

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 166 · prototype

```
int i2d_ESS_CERT_ID_V2(const ESS_CERT_ID_V2 * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859445"></a>

## d2i_ESS_CERT_ID_V2

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 167 · prototype

```
ESS_CERT_ID_V2 * d2i_ESS_CERT_ID_V2(ESS_CERT_ID_V2 ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859446"></a>

## ESS_CERT_ID_V2_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 169 · prototype

```
ESS_CERT_ID_V2 * ESS_CERT_ID_V2_dup(ESS_CERT_ID_V2 * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859447"></a>

## ESS_SIGNING_CERT_V2_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 171 · prototype

```
ESS_SIGNING_CERT_V2 * ESS_SIGNING_CERT_V2_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859448"></a>

## ESS_SIGNING_CERT_V2_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 172 · prototype

```
void ESS_SIGNING_CERT_V2_free(ESS_SIGNING_CERT_V2 * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859449"></a>

## i2d_ESS_SIGNING_CERT_V2

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 173 · prototype

```
int i2d_ESS_SIGNING_CERT_V2(const ESS_SIGNING_CERT_V2 * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859450"></a>

## d2i_ESS_SIGNING_CERT_V2

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 174 · prototype

```
ESS_SIGNING_CERT_V2 * d2i_ESS_SIGNING_CERT_V2(ESS_SIGNING_CERT_V2 ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859451"></a>

## ESS_SIGNING_CERT_V2_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 177 · prototype

```
ESS_SIGNING_CERT_V2 * ESS_SIGNING_CERT_V2_dup(ESS_SIGNING_CERT_V2 * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859452"></a>

## TS_REQ_set_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 179 · prototype

```
int TS_REQ_set_version(TS_REQ * a,long version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859453"></a>

## TS_REQ_get_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 180 · prototype

```
long TS_REQ_get_version(const TS_REQ * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859454"></a>

## TS_STATUS_INFO_set_status

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 182 · prototype

```
int TS_STATUS_INFO_set_status(TS_STATUS_INFO * a,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859455"></a>

## TS_STATUS_INFO_get0_status

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 183 · prototype

```
const ASN1_INTEGER * TS_STATUS_INFO_get0_status(const TS_STATUS_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859456"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 185 · prototype

```
const STACK_OF(ASN1_UTF8STRING)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859457"></a>

## TS_STATUS_INFO_get0_failure_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 189 · prototype

```
const ASN1_BIT_STRING * TS_STATUS_INFO_get0_failure_info(const TS_STATUS_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859458"></a>

## TS_REQ_set_msg_imprint

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 191 · prototype

```
int TS_REQ_set_msg_imprint(TS_REQ * a,TS_MSG_IMPRINT * msg_imprint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859459"></a>

## TS_REQ_get_msg_imprint

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 192 · prototype

```
TS_MSG_IMPRINT * TS_REQ_get_msg_imprint(TS_REQ * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859460"></a>

## TS_MSG_IMPRINT_set_algo

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 194 · prototype

```
int TS_MSG_IMPRINT_set_algo(TS_MSG_IMPRINT * a,X509_ALGOR * alg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859461"></a>

## TS_MSG_IMPRINT_get_algo

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 195 · prototype

```
X509_ALGOR * TS_MSG_IMPRINT_get_algo(TS_MSG_IMPRINT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859462"></a>

## TS_MSG_IMPRINT_set_msg

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 197 · prototype

```
int TS_MSG_IMPRINT_set_msg(TS_MSG_IMPRINT * a,unsigned char * d,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859463"></a>

## TS_MSG_IMPRINT_get_msg

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 198 · prototype

```
ASN1_OCTET_STRING * TS_MSG_IMPRINT_get_msg(TS_MSG_IMPRINT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859464"></a>

## TS_REQ_set_policy_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 200 · prototype

```
int TS_REQ_set_policy_id(TS_REQ * a,const ASN1_OBJECT * policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859465"></a>

## TS_REQ_get_policy_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 201 · prototype

```
ASN1_OBJECT * TS_REQ_get_policy_id(TS_REQ * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859466"></a>

## TS_REQ_set_nonce

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 203 · prototype

```
int TS_REQ_set_nonce(TS_REQ * a,const ASN1_INTEGER * nonce)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859467"></a>

## TS_REQ_get_nonce

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 204 · prototype

```
const ASN1_INTEGER * TS_REQ_get_nonce(const TS_REQ * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859468"></a>

## TS_REQ_set_cert_req

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 206 · prototype

```
int TS_REQ_set_cert_req(TS_REQ * a,int cert_req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859469"></a>

## TS_REQ_get_cert_req

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 207 · prototype

```
int TS_REQ_get_cert_req(const TS_REQ * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859470"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 209 · prototype

```
STACK_OF(X509_EXTENSION)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859471"></a>

## TS_REQ_ext_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 210 · prototype

```
void TS_REQ_ext_free(TS_REQ * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859472"></a>

## TS_REQ_get_ext_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 211 · prototype

```
int TS_REQ_get_ext_count(TS_REQ * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859473"></a>

## TS_REQ_get_ext_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 212 · prototype

```
int TS_REQ_get_ext_by_NID(TS_REQ * a,int nid,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859474"></a>

## TS_REQ_get_ext_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 213 · prototype

```
int TS_REQ_get_ext_by_OBJ(TS_REQ * a,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859475"></a>

## TS_REQ_get_ext_by_critical

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 214 · prototype

```
int TS_REQ_get_ext_by_critical(TS_REQ * a,int crit,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859476"></a>

## TS_REQ_get_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 215 · prototype

```
X509_EXTENSION * TS_REQ_get_ext(TS_REQ * a,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859477"></a>

## TS_REQ_delete_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 216 · prototype

```
X509_EXTENSION * TS_REQ_delete_ext(TS_REQ * a,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859478"></a>

## TS_REQ_add_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 217 · prototype

```
int TS_REQ_add_ext(TS_REQ * a,X509_EXTENSION * ex,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859479"></a>

## TS_REQ_get_ext_d2i

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 218 · prototype

```
void * TS_REQ_get_ext_d2i(TS_REQ * a,int nid,int * crit,int * idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859480"></a>

## TS_REQ_print_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 222 · prototype

```
int TS_REQ_print_bio(BIO * bio,TS_REQ * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859481"></a>

## TS_RESP_set_status_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 226 · prototype

```
int TS_RESP_set_status_info(TS_RESP * a,TS_STATUS_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859482"></a>

## TS_RESP_get_status_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 227 · prototype

```
TS_STATUS_INFO * TS_RESP_get_status_info(TS_RESP * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859483"></a>

## TS_RESP_set_tst_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 230 · prototype

```
void TS_RESP_set_tst_info(TS_RESP * a,PKCS7 * p7,TS_TST_INFO * tst_info)
```

Комментарий исходника

```
Caller loses ownership of PKCS7 and TS_TST_INFO objects.
```

<a id="sym-1859484"></a>

## TS_RESP_get_token

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 231 · prototype

```
PKCS7 * TS_RESP_get_token(TS_RESP * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859485"></a>

## TS_RESP_get_tst_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 232 · prototype

```
TS_TST_INFO * TS_RESP_get_tst_info(TS_RESP * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859486"></a>

## TS_TST_INFO_set_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 234 · prototype

```
int TS_TST_INFO_set_version(TS_TST_INFO * a,long version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859487"></a>

## TS_TST_INFO_get_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 235 · prototype

```
long TS_TST_INFO_get_version(const TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859488"></a>

## TS_TST_INFO_set_policy_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 237 · prototype

```
int TS_TST_INFO_set_policy_id(TS_TST_INFO * a,ASN1_OBJECT * policy_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859489"></a>

## TS_TST_INFO_get_policy_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 238 · prototype

```
ASN1_OBJECT * TS_TST_INFO_get_policy_id(TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859490"></a>

## TS_TST_INFO_set_msg_imprint

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 240 · prototype

```
int TS_TST_INFO_set_msg_imprint(TS_TST_INFO * a,TS_MSG_IMPRINT * msg_imprint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859491"></a>

## TS_TST_INFO_get_msg_imprint

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 241 · prototype

```
TS_MSG_IMPRINT * TS_TST_INFO_get_msg_imprint(TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859492"></a>

## TS_TST_INFO_set_serial

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 243 · prototype

```
int TS_TST_INFO_set_serial(TS_TST_INFO * a,const ASN1_INTEGER * serial)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859493"></a>

## TS_TST_INFO_get_serial

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 244 · prototype

```
const ASN1_INTEGER * TS_TST_INFO_get_serial(const TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859494"></a>

## TS_TST_INFO_set_time

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 246 · prototype

```
int TS_TST_INFO_set_time(TS_TST_INFO * a,const ASN1_GENERALIZEDTIME * gtime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859495"></a>

## TS_TST_INFO_get_time

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 247 · prototype

```
const ASN1_GENERALIZEDTIME * TS_TST_INFO_get_time(const TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859496"></a>

## TS_TST_INFO_set_accuracy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 249 · prototype

```
int TS_TST_INFO_set_accuracy(TS_TST_INFO * a,TS_ACCURACY * accuracy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859497"></a>

## TS_TST_INFO_get_accuracy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 250 · prototype

```
TS_ACCURACY * TS_TST_INFO_get_accuracy(TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859498"></a>

## TS_ACCURACY_set_seconds

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 252 · prototype

```
int TS_ACCURACY_set_seconds(TS_ACCURACY * a,const ASN1_INTEGER * seconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859499"></a>

## TS_ACCURACY_get_seconds

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 253 · prototype

```
const ASN1_INTEGER * TS_ACCURACY_get_seconds(const TS_ACCURACY * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859500"></a>

## TS_ACCURACY_set_millis

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 255 · prototype

```
int TS_ACCURACY_set_millis(TS_ACCURACY * a,const ASN1_INTEGER * millis)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859501"></a>

## TS_ACCURACY_get_millis

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 256 · prototype

```
const ASN1_INTEGER * TS_ACCURACY_get_millis(const TS_ACCURACY * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859502"></a>

## TS_ACCURACY_set_micros

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 258 · prototype

```
int TS_ACCURACY_set_micros(TS_ACCURACY * a,const ASN1_INTEGER * micros)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859503"></a>

## TS_ACCURACY_get_micros

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 259 · prototype

```
const ASN1_INTEGER * TS_ACCURACY_get_micros(const TS_ACCURACY * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859504"></a>

## TS_TST_INFO_set_ordering

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 261 · prototype

```
int TS_TST_INFO_set_ordering(TS_TST_INFO * a,int ordering)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859505"></a>

## TS_TST_INFO_get_ordering

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 262 · prototype

```
int TS_TST_INFO_get_ordering(const TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859506"></a>

## TS_TST_INFO_set_nonce

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 264 · prototype

```
int TS_TST_INFO_set_nonce(TS_TST_INFO * a,const ASN1_INTEGER * nonce)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859507"></a>

## TS_TST_INFO_get_nonce

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 265 · prototype

```
const ASN1_INTEGER * TS_TST_INFO_get_nonce(const TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859508"></a>

## TS_TST_INFO_set_tsa

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 267 · prototype

```
int TS_TST_INFO_set_tsa(TS_TST_INFO * a,GENERAL_NAME * tsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859509"></a>

## TS_TST_INFO_get_tsa

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 268 · prototype

```
GENERAL_NAME * TS_TST_INFO_get_tsa(TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859510"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 270 · prototype

```
STACK_OF(X509_EXTENSION)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859511"></a>

## TS_TST_INFO_ext_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 271 · prototype

```
void TS_TST_INFO_ext_free(TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859512"></a>

## TS_TST_INFO_get_ext_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 272 · prototype

```
int TS_TST_INFO_get_ext_count(TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859513"></a>

## TS_TST_INFO_get_ext_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 273 · prototype

```
int TS_TST_INFO_get_ext_by_NID(TS_TST_INFO * a,int nid,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859514"></a>

## TS_TST_INFO_get_ext_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 274 · prototype

```
int TS_TST_INFO_get_ext_by_OBJ(TS_TST_INFO * a,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859515"></a>

## TS_TST_INFO_get_ext_by_critical

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 276 · prototype

```
int TS_TST_INFO_get_ext_by_critical(TS_TST_INFO * a,int crit,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859516"></a>

## TS_TST_INFO_get_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 277 · prototype

```
X509_EXTENSION * TS_TST_INFO_get_ext(TS_TST_INFO * a,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859517"></a>

## TS_TST_INFO_delete_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 278 · prototype

```
X509_EXTENSION * TS_TST_INFO_delete_ext(TS_TST_INFO * a,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859518"></a>

## TS_TST_INFO_add_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 279 · prototype

```
int TS_TST_INFO_add_ext(TS_TST_INFO * a,X509_EXTENSION * ex,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859519"></a>

## TS_TST_INFO_get_ext_d2i

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 280 · prototype

```
void * TS_TST_INFO_get_ext_d2i(TS_TST_INFO * a,int nid,int * crit,int * idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859520"></a>

## DEFINE_STACK_OF_CONST

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 325 · prototype

```
DEFINE_STACK_OF_CONST(EVP_MD)
```

[Одноимённые определения макроса](macros.md#macro-450)

<a id="sym-1859521"></a>

## TS_RESP_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 329 · prototype

```
void TS_RESP_CTX_free(TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859522"></a>

## TS_RESP_CTX_set_signer_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 332 · prototype

```
int TS_RESP_CTX_set_signer_cert(TS_RESP_CTX * ctx,X509 * signer)
```

Комментарий исходника

```
This parameter must be set.
```

<a id="sym-1859523"></a>

## TS_RESP_CTX_set_signer_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 335 · prototype

```
int TS_RESP_CTX_set_signer_key(TS_RESP_CTX * ctx,EVP_PKEY * key)
```

Комментарий исходника

```
This parameter must be set.
```

<a id="sym-1859524"></a>

## TS_RESP_CTX_set_signer_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 337 · prototype

```
int TS_RESP_CTX_set_signer_digest(TS_RESP_CTX * ctx,const EVP_MD * signer_digest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859525"></a>

## TS_RESP_CTX_set_ess_cert_id_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 339 · prototype

```
int TS_RESP_CTX_set_ess_cert_id_digest(TS_RESP_CTX * ctx,const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859526"></a>

## TS_RESP_CTX_set_def_policy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 342 · prototype

```
int TS_RESP_CTX_set_def_policy(TS_RESP_CTX * ctx,const ASN1_OBJECT * def_policy)
```

Комментарий исходника

```
This parameter must be set.
```

<a id="sym-1859527"></a>

## TS_RESP_CTX_set_certs

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 345 · prototype

```
int TS_RESP_CTX_set_certs(TS_RESP_CTX * ctx,STACK_OF (X509)* certs)
```

Комментарий исходника

```
No additional certs are included in the response by default.
```

<a id="sym-1859528"></a>

## TS_RESP_CTX_add_policy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 351 · prototype

```
int TS_RESP_CTX_add_policy(TS_RESP_CTX * ctx,const ASN1_OBJECT * policy)
```

Комментарий исходника

```
Adds a new acceptable policy, only the default policy is accepted by
default.
```

<a id="sym-1859529"></a>

## TS_RESP_CTX_add_md

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 357 · prototype

```
int TS_RESP_CTX_add_md(TS_RESP_CTX * ctx,const EVP_MD * md)
```

Комментарий исходника

```
Adds a new acceptable message digest. Note that no message digests are
accepted by default. The md argument is shared with the caller.
```

<a id="sym-1859530"></a>

## TS_RESP_CTX_set_accuracy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 360 · prototype

```
int TS_RESP_CTX_set_accuracy(TS_RESP_CTX * ctx,int secs,int millis,int micros)
```

Комментарий исходника

```
Accuracy is not included by default.
```

<a id="sym-1859531"></a>

## TS_RESP_CTX_set_clock_precision_digits

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 367 · prototype

```
int TS_RESP_CTX_set_clock_precision_digits(TS_RESP_CTX * ctx,unsigned clock_precision_digits)
```

Комментарий исходника

```
Clock precision digits, i.e. the number of decimal digits: '0' means sec,
'3' msec, '6' usec, and so on. Default is 0.
```

<a id="sym-1859532"></a>

## TS_RESP_CTX_add_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 376 · prototype

```
void TS_RESP_CTX_add_flags(TS_RESP_CTX * ctx,int flags)
```

Комментарий исходника

```
No flags are set by default.
```

<a id="sym-1859533"></a>

## TS_RESP_CTX_set_serial_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 379 · prototype

```
void TS_RESP_CTX_set_serial_cb(TS_RESP_CTX * ctx,TS_serial_cb cb,void * data)
```

Комментарий исходника

```
Default callback always returns a constant.
```

<a id="sym-1859534"></a>

## TS_RESP_CTX_set_time_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 382 · prototype

```
void TS_RESP_CTX_set_time_cb(TS_RESP_CTX * ctx,TS_time_cb cb,void * data)
```

Комментарий исходника

```
Default callback uses the gettimeofday() and gmtime() system calls.
```

<a id="sym-1859535"></a>

## TS_RESP_CTX_set_extension_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 389 · prototype

```
void TS_RESP_CTX_set_extension_cb(TS_RESP_CTX * ctx,TS_extension_cb cb,void * data)
```

Комментарий исходника

```
FIXME: extension handling is not tested yet.
```

<a id="sym-1859536"></a>

## TS_RESP_CTX_set_status_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 393 · prototype

```
int TS_RESP_CTX_set_status_info(TS_RESP_CTX * ctx,int status,const char * text)
```

Комментарий исходника

```
The following methods can be used in the callbacks.
```

<a id="sym-1859537"></a>

## TS_RESP_CTX_set_status_info_cond

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 397 · prototype

```
int TS_RESP_CTX_set_status_info_cond(TS_RESP_CTX * ctx,int status,const char * text)
```

Комментарий исходника

```
Sets the status info only if it is still TS_STATUS_GRANTED.
```

<a id="sym-1859538"></a>

## TS_RESP_CTX_add_failure_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 400 · prototype

```
int TS_RESP_CTX_add_failure_info(TS_RESP_CTX * ctx,int failure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859539"></a>

## TS_RESP_CTX_get_request

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 403 · prototype

```
TS_REQ * TS_RESP_CTX_get_request(TS_RESP_CTX * ctx)
```

Комментарий исходника

```
The get methods below can be used in the extension callback.
```

<a id="sym-1859540"></a>

## TS_RESP_CTX_get_tst_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 405 · prototype

```
TS_TST_INFO * TS_RESP_CTX_get_tst_info(TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859541"></a>

## TS_RESP_create_response

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 412 · prototype

```
TS_RESP * TS_RESP_create_response(TS_RESP_CTX * ctx,BIO * req_bio)
```

Комментарий исходника

```
Creates the signed TS_TST_INFO and puts it in TS_RESP.
In case of errors it sets the status info properly.
Returns NULL only in case of memory allocation/fatal error.
```

<a id="sym-1859542"></a>

## TS_RESP_verify_signature

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 419 · prototype

```
int TS_RESP_verify_signature(PKCS7 * token,STACK_OF (X509)* certs,X509_STORE * store,X509 ** signer_out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859543"></a>

## TS_RESP_verify_response

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 466 · prototype

```
int TS_RESP_verify_response(TS_VERIFY_CTX * ctx,TS_RESP * response)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859544"></a>

## TS_RESP_verify_token

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 467 · prototype

```
int TS_RESP_verify_token(TS_VERIFY_CTX * ctx,PKCS7 * token)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859545"></a>

## TS_VERIFY_CTX_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 472 · prototype

```
TS_VERIFY_CTX * TS_VERIFY_CTX_new(void)
```

Комментарий исходника

```
Declarations related to response verification context,
```

<a id="sym-1859546"></a>

## TS_VERIFY_CTX_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 473 · prototype

```
void TS_VERIFY_CTX_init(TS_VERIFY_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859547"></a>

## TS_VERIFY_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 474 · prototype

```
void TS_VERIFY_CTX_free(TS_VERIFY_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859548"></a>

## TS_VERIFY_CTX_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 475 · prototype

```
void TS_VERIFY_CTX_cleanup(TS_VERIFY_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859549"></a>

## TS_VERIFY_CTX_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 476 · prototype

```
int TS_VERIFY_CTX_set_flags(TS_VERIFY_CTX * ctx,int f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859550"></a>

## TS_VERIFY_CTX_add_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 477 · prototype

```
int TS_VERIFY_CTX_add_flags(TS_VERIFY_CTX * ctx,int f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859551"></a>

## TS_VERIFY_CTX_set_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 478 · prototype

```
BIO * TS_VERIFY_CTX_set_data(TS_VERIFY_CTX * ctx,BIO * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859552"></a>

## TS_VERIFY_CTX_set_imprint

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 479 · prototype

```
unsigned char * TS_VERIFY_CTX_set_imprint(TS_VERIFY_CTX * ctx,unsigned char * hexstr,long len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859553"></a>

## TS_VERIFY_CTX_set_store

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 481 · prototype

```
X509_STORE * TS_VERIFY_CTX_set_store(TS_VERIFY_CTX * ctx,X509_STORE * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859554"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 482 · prototype

```
STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859555"></a>

## TS_REQ_to_TS_VERIFY_CTX

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 500 · prototype

```
TS_VERIFY_CTX * TS_REQ_to_TS_VERIFY_CTX(TS_REQ * req,TS_VERIFY_CTX * ctx)
```

Комментарий исходника

```
-
If ctx is NULL, it allocates and returns a new object, otherwise
it returns ctx. It initialises all the members as follows:
flags = TS_VFY_ALL_IMPRINT & ~(TS_VFY_TSA_NAME | TS_VFY_SIGNATURE)
certs = NULL
store = NULL
policy = policy from the request or NULL if absent (in this case
     TS_VFY_POLICY is cleared from flags as well)
md_alg = MD algorithm from request
imprint, imprint_len = imprint from request
data = NULL
nonce, nonce_len = nonce from the request or NULL if absent (in this case
     TS_VFY_NONCE is cleared from flags as well)
tsa_name = NULL
Important: after calling this method TS_VFY_SIGNATURE should be added!
```

<a id="sym-1859556"></a>

## TS_RESP_print_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 504 · prototype

```
int TS_RESP_print_bio(BIO * bio,TS_RESP * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859557"></a>

## TS_STATUS_INFO_print_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 505 · prototype

```
int TS_STATUS_INFO_print_bio(BIO * bio,TS_STATUS_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859558"></a>

## TS_TST_INFO_print_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 506 · prototype

```
int TS_TST_INFO_print_bio(BIO * bio,TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859559"></a>

## TS_ASN1_INTEGER_print_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 510 · prototype

```
int TS_ASN1_INTEGER_print_bio(BIO * bio,const ASN1_INTEGER * num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859560"></a>

## TS_OBJ_print_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 511 · prototype

```
int TS_OBJ_print_bio(BIO * bio,const ASN1_OBJECT * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859561"></a>

## TS_ext_print_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 512 · prototype

```
int TS_ext_print_bio(BIO * bio,const STACK_OF (X509_EXTENSION)* extensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859562"></a>

## TS_X509_ALGOR_print_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 513 · prototype

```
int TS_X509_ALGOR_print_bio(BIO * bio,const X509_ALGOR * alg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859563"></a>

## TS_MSG_IMPRINT_print_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 514 · prototype

```
int TS_MSG_IMPRINT_print_bio(BIO * bio,TS_MSG_IMPRINT * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859564"></a>

## TS_CONF_load_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 521 · prototype

```
X509 * TS_CONF_load_cert(const char * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859565"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 522 · prototype

```
STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859566"></a>

## TS_CONF_load_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 523 · prototype

```
EVP_PKEY * TS_CONF_load_key(const char * file,const char * pass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859567"></a>

## TS_CONF_get_tsa_section

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 524 · prototype

```
const char * TS_CONF_get_tsa_section(CONF * conf,const char * section)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859568"></a>

## TS_CONF_set_serial

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 525 · prototype

```
int TS_CONF_set_serial(CONF * conf,const char * section,TS_serial_cb cb,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859569"></a>

## TS_CONF_set_crypto_device

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 528 · prototype

```
int TS_CONF_set_crypto_device(CONF * conf,const char * section,const char * device)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859570"></a>

## TS_CONF_set_default_engine

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 530 · prototype

```
int TS_CONF_set_default_engine(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859571"></a>

## TS_CONF_set_signer_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 532 · prototype

```
int TS_CONF_set_signer_cert(CONF * conf,const char * section,const char * cert,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859572"></a>

## TS_CONF_set_certs

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 534 · prototype

```
int TS_CONF_set_certs(CONF * conf,const char * section,const char * certs,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859573"></a>

## TS_CONF_set_signer_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 536 · prototype

```
int TS_CONF_set_signer_key(CONF * conf,const char * section,const char * key,const char * pass,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859574"></a>

## TS_CONF_set_signer_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 539 · prototype

```
int TS_CONF_set_signer_digest(CONF * conf,const char * section,const char * md,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859575"></a>

## TS_CONF_set_def_policy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 541 · prototype

```
int TS_CONF_set_def_policy(CONF * conf,const char * section,const char * policy,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859576"></a>

## TS_CONF_set_policies

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 543 · prototype

```
int TS_CONF_set_policies(CONF * conf,const char * section,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859577"></a>

## TS_CONF_set_digests

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 544 · prototype

```
int TS_CONF_set_digests(CONF * conf,const char * section,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859578"></a>

## TS_CONF_set_accuracy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 545 · prototype

```
int TS_CONF_set_accuracy(CONF * conf,const char * section,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859579"></a>

## TS_CONF_set_clock_precision_digits

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 546 · prototype

```
int TS_CONF_set_clock_precision_digits(CONF * conf,const char * section,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859580"></a>

## TS_CONF_set_ordering

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 548 · prototype

```
int TS_CONF_set_ordering(CONF * conf,const char * section,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859581"></a>

## TS_CONF_set_tsa_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 549 · prototype

```
int TS_CONF_set_tsa_name(CONF * conf,const char * section,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859582"></a>

## TS_CONF_set_ess_cert_id_chain

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 550 · prototype

```
int TS_CONF_set_ess_cert_id_chain(CONF * conf,const char * section,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859583"></a>

## TS_CONF_set_ess_cert_id_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ts.h, строка 552 · prototype

```
int TS_CONF_set_ess_cert_id_digest(CONF * conf,const char * section,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859584"></a>

## ERR_load_TS_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/tserr.h, строка 25 · prototype

```
int ERR_load_TS_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859585"></a>

## txt_db_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/txt_db.h, строка 35 · prototype

```
txt_db_st::STACK_OF(OPENSSL_PSTRING)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859586"></a>

## txt_db_st::LHASH_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/txt_db.h, строка 36 · prototype

```
txt_db_st::LHASH_OF(OPENSSL_STRING)
```

[Одноимённые определения макроса](macros.md#macro-1521)

<a id="sym-1859587"></a>

## TXT_DB_read

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/txt_db.h, строка 44 · prototype

```
TXT_DB * TXT_DB_read(BIO * in,int num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859588"></a>

## TXT_DB_write

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/txt_db.h, строка 45 · prototype

```
long TXT_DB_write(BIO * out,TXT_DB * db)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859589"></a>

## TXT_DB_create_index

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/txt_db.h, строка 46 · prototype

```
int TXT_DB_create_index(TXT_DB * db,int field,int (* qual)(OPENSSL_STRING *),OPENSSL_LH_HASHFUNC hash,OPENSSL_LH_COMPFUNC cmp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859590"></a>

## TXT_DB_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/txt_db.h, строка 48 · prototype

```
void TXT_DB_free(TXT_DB * db)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859591"></a>

## TXT_DB_get_by_index

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/txt_db.h, строка 49 · prototype

```
OPENSSL_STRING * TXT_DB_get_by_index(TXT_DB * db,int idx,OPENSSL_STRING * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859592"></a>

## TXT_DB_insert

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/txt_db.h, строка 51 · prototype

```
int TXT_DB_insert(TXT_DB * db,OPENSSL_STRING * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859593"></a>

## UI_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 42 · prototype

```
UI * UI_new(void)
```

Комментарий исходника

```
Creators and destructor.
```

<a id="sym-1859594"></a>

## UI_new_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 43 · prototype

```
UI * UI_new_method(const UI_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859595"></a>

## UI_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 44 · prototype

```
void UI_free(UI * ui)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859596"></a>

## UI_add_input_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 89 · prototype

```
int UI_add_input_string(UI * ui,const char * prompt,int flags,char * result_buf,int minsize,int maxsize)
```

Комментарий исходника

```
-
The following functions are used to add strings to be printed and prompt
strings to prompt for data.  The names are UI_{add,dup}_<function>_string
and UI_{add,dup}_input_boolean.

UI_{add,dup}_<function>_string have the following meanings:
add     add a text or prompt string.  The pointers given to these
functions are used verbatim, no copying is done.
dup     make a copy of the text or prompt string, then add the copy
to the collection of strings in the user interface.
<function>
The function is a name for the functionality that the given
string shall be used for.  It can be one of:
input   use the string as data prompt.
verify  use the string as verification prompt.  This
is used to verify a previous input.
info    use the string for informational output.
error   use the string for error output.
Honestly, there's currently no difference between info and error for the
moment.

UI_{add,dup}_input_boolean have the same semantics for "add" and "dup",
and are typically used when one wants to prompt for a yes/no response.

All of the functions in this group take a UI and a prompt string.
The string input and verify addition functions also take a flag argument,
a buffer for the result to end up with, a minimum input size and a maximum
input size (the result buffer MUST be large enough to be able to contain
the maximum number of characters).  Additionally, the verify addition
functions takes another buffer to compare the result against.
The boolean input functions take an action description string (which should
be safe to ignore if the expected user action is obvious, for example with
a dialog box with an OK button and a Cancel button), a string of acceptable
characters to mean OK and to mean Cancel.  The two last strings are checked
to make sure they don't have common characters.  Additionally, the same
flag argument as for the string input is taken, as well as a result buffer.
The result buffer is required to be at least one byte long.  Depending on
the answer, the first character from the OK or the Cancel character strings
will be stored in the first byte of the result buffer.  No NUL will be
added, so the result is *not* a string.

On success, the all return an index of the added information.  That index
is useful when retrieving results with UI_get0_result().
```

<a id="sym-1859597"></a>

## UI_dup_input_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 91 · prototype

```
int UI_dup_input_string(UI * ui,const char * prompt,int flags,char * result_buf,int minsize,int maxsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859598"></a>

## UI_add_verify_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 93 · prototype

```
int UI_add_verify_string(UI * ui,const char * prompt,int flags,char * result_buf,int minsize,int maxsize,const char * test_buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859599"></a>

## UI_dup_verify_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 96 · prototype

```
int UI_dup_verify_string(UI * ui,const char * prompt,int flags,char * result_buf,int minsize,int maxsize,const char * test_buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859600"></a>

## UI_add_input_boolean

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 99 · prototype

```
int UI_add_input_boolean(UI * ui,const char * prompt,const char * action_desc,const char * ok_chars,const char * cancel_chars,int flags,char * result_buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859601"></a>

## UI_dup_input_boolean

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 102 · prototype

```
int UI_dup_input_boolean(UI * ui,const char * prompt,const char * action_desc,const char * ok_chars,const char * cancel_chars,int flags,char * result_buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859602"></a>

## UI_add_info_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 105 · prototype

```
int UI_add_info_string(UI * ui,const char * text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859603"></a>

## UI_dup_info_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 106 · prototype

```
int UI_dup_info_string(UI * ui,const char * text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859604"></a>

## UI_add_error_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 107 · prototype

```
int UI_add_error_string(UI * ui,const char * text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859605"></a>

## UI_dup_error_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 108 · prototype

```
int UI_dup_error_string(UI * ui,const char * text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859606"></a>

## UI_construct_prompt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 152 · prototype

```
char * UI_construct_prompt(UI * ui_method,const char * object_desc,const char * object_name)
```

Комментарий исходника

```
-
The following function helps construct a prompt.  object_desc is a
textual short description of the object, for example "pass phrase",
and object_name is the name of the object (might be a card name or
a file name.
The returned string shall always be allocated on the heap with
OPENSSL_malloc(), and need to be free'd with OPENSSL_free().

If the ui_method doesn't contain a pointer to a user-defined prompt
constructor, a default string is built, looking like this:

      "Enter {object_desc} for {object_name}:"

So, if object_desc has the value "pass phrase" and object_name has
the value "foo.key", the resulting string is:

      "Enter pass phrase for foo.key:"
```

<a id="sym-1859607"></a>

## UI_add_user_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 166 · prototype

```
void * UI_add_user_data(UI * ui,void * user_data)
```

Комментарий исходника

```
The following function is used to store a pointer to user-specific data.
Any previous such pointer will be returned and replaced.

For callback purposes, this function makes a lot more sense than using
ex_data, since the latter requires that different parts of OpenSSL or
applications share the same ex_data index.

Note that the UI_OpenSSL() method completely ignores the user data. Other
methods may not, however.
```

<a id="sym-1859608"></a>

## UI_dup_user_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 172 · prototype

```
int UI_dup_user_data(UI * ui,void * user_data)
```

Комментарий исходника

```
Alternatively, this function is used to duplicate the user data.
This uses the duplicator method function.  The destroy function will
be used to free the user data in this case.
```

<a id="sym-1859609"></a>

## UI_get0_user_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 174 · prototype

```
void * UI_get0_user_data(UI * ui)
```

Комментарий исходника

```
We need a user data retrieving function as well.
```

<a id="sym-1859610"></a>

## UI_get0_result

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 177 · prototype

```
const char * UI_get0_result(UI * ui,int i)
```

Комментарий исходника

```
Return the result associated with a prompt given with the index i.
```

<a id="sym-1859611"></a>

## UI_get_result_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 178 · prototype

```
int UI_get_result_length(UI * ui,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859612"></a>

## UI_process

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 181 · prototype

```
int UI_process(UI * ui)
```

Комментарий исходника

```
When all strings have been added, process the whole thing.
```

<a id="sym-1859613"></a>

## UI_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 188 · prototype

```
int UI_ctrl(UI * ui,int cmd,long i,void * p,void (* f)(void))
```

Комментарий исходника

```
Give a user interface parameterised control commands.  This can be used to
send down an integer, a data pointer or a function pointer, as well as be
used to get information from a UI.
```

<a id="sym-1859614"></a>

## UI_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 210 · prototype

```
int UI_set_ex_data(UI * r,int idx,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859615"></a>

## UI_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 211 · prototype

```
void * UI_get_ex_data(UI * r,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859616"></a>

## UI_set_default_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 214 · prototype

```
void UI_set_default_method(const UI_METHOD * meth)
```

Комментарий исходника

```
Use specific methods instead of the built-in one
```

<a id="sym-1859617"></a>

## UI_get_default_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 215 · prototype

```
const UI_METHOD * UI_get_default_method(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859618"></a>

## UI_get_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 216 · prototype

```
const UI_METHOD * UI_get_method(UI * ui)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859619"></a>

## UI_set_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 217 · prototype

```
const UI_METHOD * UI_set_method(UI * ui,const UI_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859620"></a>

## UI_OpenSSL

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 222 · prototype

```
UI_METHOD * UI_OpenSSL(void)
```

Комментарий исходника

```
The method with all the built-in thingies
```

<a id="sym-1859621"></a>

## UI_null

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 230 · prototype

```
const UI_METHOD * UI_null(void)
```

Комментарий исходника

```
NULL method.  Literally does nothing, but may serve as a placeholder
to avoid internal default.
```

<a id="sym-1859622"></a>

## UI_create_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 296 · prototype

```
UI_METHOD * UI_create_method(const char * name)
```

Комментарий исходника

```
Create and manipulate methods
```

<a id="sym-1859623"></a>

## UI_destroy_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 297 · prototype

```
void UI_destroy_method(UI_METHOD * ui_method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859624"></a>

## UI_method_set_opener

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 298 · prototype

```
int UI_method_set_opener(UI_METHOD * method,int (* opener)(UI * ui))
```

Реализация для этой записи пока не установлена.

<a id="sym-1859625"></a>

## UI_method_set_writer

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 299 · prototype

```
int UI_method_set_writer(UI_METHOD * method,int (* writer)(UI * ui,UI_STRING * uis))
```

Реализация для этой записи пока не установлена.

<a id="sym-1859626"></a>

## UI_method_set_flusher

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 301 · prototype

```
int UI_method_set_flusher(UI_METHOD * method,int (* flusher)(UI * ui))
```

Реализация для этой записи пока не установлена.

<a id="sym-1859627"></a>

## UI_method_set_reader

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 302 · prototype

```
int UI_method_set_reader(UI_METHOD * method,int (* reader)(UI * ui,UI_STRING * uis))
```

Реализация для этой записи пока не установлена.

<a id="sym-1859628"></a>

## UI_method_set_closer

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 304 · prototype

```
int UI_method_set_closer(UI_METHOD * method,int (* closer)(UI * ui))
```

Реализация для этой записи пока не установлена.

<a id="sym-1859629"></a>

## UI_method_set_data_duplicator

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 305 · prototype

```
int UI_method_set_data_duplicator(UI_METHOD * method,void * (* duplicator)(UI * ui,void * ui_data),void (* destructor)(UI * ui,void * ui_data))
```

Реализация для этой записи пока не установлена.

<a id="sym-1859630"></a>

## UI_method_set_prompt_constructor

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 308 · prototype

```
int UI_method_set_prompt_constructor(UI_METHOD * method,char * (* prompt_constructor)(UI * ui,const char * object_desc,const char * object_name))
```

Реализация для этой записи пока не установлена.

<a id="sym-1859631"></a>

## UI_method_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 314 · prototype

```
int UI_method_set_ex_data(UI_METHOD * method,int idx,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859632"></a>

## UI_method_get_opener

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 315 · prototype

```
int (*)(UI *) UI_method_get_opener(const UI_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859633"></a>

## UI_method_get_writer

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 316 · prototype

```
int (*)(UI *,UI_STRING *) UI_method_get_writer(const UI_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859634"></a>

## UI_method_get_flusher

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 317 · prototype

```
int (*)(UI *) UI_method_get_flusher(const UI_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859635"></a>

## UI_method_get_reader

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 318 · prototype

```
int (*)(UI *,UI_STRING *) UI_method_get_reader(const UI_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859636"></a>

## UI_method_get_closer

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 319 · prototype

```
int (*)(UI *) UI_method_get_closer(const UI_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859637"></a>

## UI_method_get_prompt_constructor

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 320 · prototype

```
char * (*)(UI *,const char *,const char *) UI_method_get_prompt_constructor(const UI_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859638"></a>

## UI_method_get_data_duplicator

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 322 · prototype

```
void * (*)(UI *,void *) UI_method_get_data_duplicator(const UI_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859639"></a>

## UI_method_get_data_destructor

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 323 · prototype

```
void (*)(UI *,void *) UI_method_get_data_destructor(const UI_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859640"></a>

## UI_method_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 324 · prototype

```
const void * UI_method_get_ex_data(const UI_METHOD * method,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859641"></a>

## UI_get_string_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 332 · prototype

```
enum:UI_string_types UI_get_string_type(UI_STRING * uis)
```

Комментарий исходника

```
Return type of the UI_STRING
```

<a id="sym-1859642"></a>

## UI_get_input_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 334 · prototype

```
int UI_get_input_flags(UI_STRING * uis)
```

Комментарий исходника

```
Return input flags of the UI_STRING
```

<a id="sym-1859643"></a>

## UI_get0_output_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 336 · prototype

```
const char * UI_get0_output_string(UI_STRING * uis)
```

Комментарий исходника

```
Return the actual string to output (the prompt, info or error)
```

<a id="sym-1859644"></a>

## UI_get0_action_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 341 · prototype

```
const char * UI_get0_action_string(UI_STRING * uis)
```

Комментарий исходника

```
Return the optional action string to output (the boolean prompt
instruction)
```

<a id="sym-1859645"></a>

## UI_get0_result_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 343 · prototype

```
const char * UI_get0_result_string(UI_STRING * uis)
```

Комментарий исходника

```
Return the result of a prompt
```

<a id="sym-1859646"></a>

## UI_get_result_string_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 344 · prototype

```
int UI_get_result_string_length(UI_STRING * uis)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859647"></a>

## UI_get0_test_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 348 · prototype

```
const char * UI_get0_test_string(UI_STRING * uis)
```

Комментарий исходника

```
Return the string to test the result against.  Only useful with verifies.
```

<a id="sym-1859648"></a>

## UI_get_result_minsize

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 350 · prototype

```
int UI_get_result_minsize(UI_STRING * uis)
```

Комментарий исходника

```
Return the required minimum size of the result
```

<a id="sym-1859649"></a>

## UI_get_result_maxsize

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 352 · prototype

```
int UI_get_result_maxsize(UI_STRING * uis)
```

Комментарий исходника

```
Return the required maximum size of the result
```

<a id="sym-1859650"></a>

## UI_set_result

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 354 · prototype

```
int UI_set_result(UI * ui,UI_STRING * uis,const char * result)
```

Комментарий исходника

```
Set the result of a UI_STRING.
```

<a id="sym-1859651"></a>

## UI_set_result_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 355 · prototype

```
int UI_set_result_ex(UI * ui,UI_STRING * uis,const char * result,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859652"></a>

## UI_UTIL_read_pw_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 358 · prototype

```
int UI_UTIL_read_pw_string(char * buf,int length,const char * prompt,int verify)
```

Комментарий исходника

```
A couple of popular utility functions
```

<a id="sym-1859653"></a>

## UI_UTIL_read_pw

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 360 · prototype

```
int UI_UTIL_read_pw(char * buf,char * buff,int size,const char * prompt,int verify)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859654"></a>

## UI_UTIL_wrap_read_pem_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ui.h, строка 362 · prototype

```
UI_METHOD * UI_UTIL_wrap_read_pem_callback(pem_password_cb * cb,int rwflag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859655"></a>

## ERR_load_UI_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/uierr.h, строка 21 · prototype

```
int ERR_load_UI_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859656"></a>

## WHIRLPOOL_Init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/whrlpool.h, строка 37 · prototype

```
int WHIRLPOOL_Init(WHIRLPOOL_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859657"></a>

## WHIRLPOOL_Update

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/whrlpool.h, строка 38 · prototype

```
int WHIRLPOOL_Update(WHIRLPOOL_CTX * c,const void * inp,size_t bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859658"></a>

## WHIRLPOOL_BitUpdate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/whrlpool.h, строка 39 · prototype

```
void WHIRLPOOL_BitUpdate(WHIRLPOOL_CTX * c,const void * inp,size_t bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859659"></a>

## WHIRLPOOL_Final

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/whrlpool.h, строка 40 · prototype

```
int WHIRLPOOL_Final(unsigned char * md,WHIRLPOOL_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859660"></a>

## WHIRLPOOL

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/whrlpool.h, строка 41 · prototype

```
unsigned char * WHIRLPOOL(const void * inp,size_t bytes,unsigned char * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859661"></a>

## Netscape_certificate_sequence::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 274 · prototype

```
Netscape_certificate_sequence::STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859662"></a>

## X509_CRL_set_default_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 334 · prototype

```
void X509_CRL_set_default_method(const X509_CRL_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859663"></a>

## X509_CRL_METHOD_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 335 · prototype

```
X509_CRL_METHOD * X509_CRL_METHOD_new(int (* crl_init)(X509_CRL * crl),int (* crl_free)(X509_CRL * crl),int (* crl_lookup)(X509_CRL * crl,X509_REVOKED ** ret,ASN1_INTEGER * ser,X509_NAME * issuer),int (* crl_verify)(X509_CRL * crl,EVP_PKEY * pk))
```

Реализация для этой записи пока не установлена.

<a id="sym-1859664"></a>

## X509_CRL_METHOD_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 343 · prototype

```
void X509_CRL_METHOD_free(X509_CRL_METHOD * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859665"></a>

## X509_CRL_set_meth_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 345 · prototype

```
void X509_CRL_set_meth_data(X509_CRL * crl,void * dat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859666"></a>

## X509_CRL_get_meth_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 346 · prototype

```
void * X509_CRL_get_meth_data(X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859667"></a>

## X509_verify_cert_error_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 348 · prototype

```
const char * X509_verify_cert_error_string(long n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859668"></a>

## X509_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 350 · prototype

```
int X509_verify(X509 * a,EVP_PKEY * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859669"></a>

## X509_REQ_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 352 · prototype

```
int X509_REQ_verify(X509_REQ * a,EVP_PKEY * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859670"></a>

## X509_CRL_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 353 · prototype

```
int X509_CRL_verify(X509_CRL * a,EVP_PKEY * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859671"></a>

## NETSCAPE_SPKI_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 354 · prototype

```
int NETSCAPE_SPKI_verify(NETSCAPE_SPKI * a,EVP_PKEY * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859672"></a>

## NETSCAPE_SPKI_b64_decode

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 356 · prototype

```
NETSCAPE_SPKI * NETSCAPE_SPKI_b64_decode(const char * str,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859673"></a>

## NETSCAPE_SPKI_b64_encode

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 357 · prototype

```
char * NETSCAPE_SPKI_b64_encode(NETSCAPE_SPKI * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859674"></a>

## NETSCAPE_SPKI_get_pubkey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 358 · prototype

```
EVP_PKEY * NETSCAPE_SPKI_get_pubkey(NETSCAPE_SPKI * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859675"></a>

## NETSCAPE_SPKI_set_pubkey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 359 · prototype

```
int NETSCAPE_SPKI_set_pubkey(NETSCAPE_SPKI * x,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859676"></a>

## NETSCAPE_SPKI_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 361 · prototype

```
int NETSCAPE_SPKI_print(BIO * out,NETSCAPE_SPKI * spki)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859677"></a>

## X509_signature_dump

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 363 · prototype

```
int X509_signature_dump(BIO * bp,const ASN1_STRING * sig,int indent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859678"></a>

## X509_signature_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 364 · prototype

```
int X509_signature_print(BIO * bp,const X509_ALGOR * alg,const ASN1_STRING * sig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859679"></a>

## X509_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 367 · prototype

```
int X509_sign(X509 * x,EVP_PKEY * pkey,const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859680"></a>

## X509_sign_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 368 · prototype

```
int X509_sign_ctx(X509 * x,EVP_MD_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859681"></a>

## X509_http_nbio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 370 · prototype

```
int X509_http_nbio(OCSP_REQ_CTX * rctx,X509 ** pcert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859682"></a>

## X509_REQ_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 372 · prototype

```
int X509_REQ_sign(X509_REQ * x,EVP_PKEY * pkey,const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859683"></a>

## X509_REQ_sign_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 373 · prototype

```
int X509_REQ_sign_ctx(X509_REQ * x,EVP_MD_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859684"></a>

## X509_CRL_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 374 · prototype

```
int X509_CRL_sign(X509_CRL * x,EVP_PKEY * pkey,const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859685"></a>

## X509_CRL_sign_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 375 · prototype

```
int X509_CRL_sign_ctx(X509_CRL * x,EVP_MD_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859686"></a>

## X509_CRL_http_nbio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 377 · prototype

```
int X509_CRL_http_nbio(OCSP_REQ_CTX * rctx,X509_CRL ** pcrl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859687"></a>

## NETSCAPE_SPKI_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 379 · prototype

```
int NETSCAPE_SPKI_sign(NETSCAPE_SPKI * x,EVP_PKEY * pkey,const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859688"></a>

## X509_pubkey_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 381 · prototype

```
int X509_pubkey_digest(const X509 * data,const EVP_MD * type,unsigned char * md,unsigned int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859689"></a>

## X509_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 383 · prototype

```
int X509_digest(const X509 * data,const EVP_MD * type,unsigned char * md,unsigned int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859690"></a>

## X509_CRL_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 385 · prototype

```
int X509_CRL_digest(const X509_CRL * data,const EVP_MD * type,unsigned char * md,unsigned int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859691"></a>

## X509_REQ_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 387 · prototype

```
int X509_REQ_digest(const X509_REQ * data,const EVP_MD * type,unsigned char * md,unsigned int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859692"></a>

## X509_NAME_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 389 · prototype

```
int X509_NAME_digest(const X509_NAME * data,const EVP_MD * type,unsigned char * md,unsigned int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859693"></a>

## d2i_X509_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 393 · prototype

```
X509 * d2i_X509_fp(FILE * fp,X509 ** x509)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859694"></a>

## i2d_X509_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 394 · prototype

```
int i2d_X509_fp(FILE * fp,X509 * x509)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859695"></a>

## d2i_X509_CRL_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 395 · prototype

```
X509_CRL * d2i_X509_CRL_fp(FILE * fp,X509_CRL ** crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859696"></a>

## i2d_X509_CRL_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 396 · prototype

```
int i2d_X509_CRL_fp(FILE * fp,X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859697"></a>

## d2i_X509_REQ_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 397 · prototype

```
X509_REQ * d2i_X509_REQ_fp(FILE * fp,X509_REQ ** req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859698"></a>

## i2d_X509_REQ_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 398 · prototype

```
int i2d_X509_REQ_fp(FILE * fp,X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859699"></a>

## d2i_RSAPrivateKey_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 400 · prototype

```
RSA * d2i_RSAPrivateKey_fp(FILE * fp,RSA ** rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859700"></a>

## i2d_RSAPrivateKey_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 401 · prototype

```
int i2d_RSAPrivateKey_fp(FILE * fp,RSA * rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859701"></a>

## d2i_RSAPublicKey_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 402 · prototype

```
RSA * d2i_RSAPublicKey_fp(FILE * fp,RSA ** rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859702"></a>

## i2d_RSAPublicKey_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 403 · prototype

```
int i2d_RSAPublicKey_fp(FILE * fp,RSA * rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859703"></a>

## d2i_RSA_PUBKEY_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 404 · prototype

```
RSA * d2i_RSA_PUBKEY_fp(FILE * fp,RSA ** rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859704"></a>

## i2d_RSA_PUBKEY_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 405 · prototype

```
int i2d_RSA_PUBKEY_fp(FILE * fp,RSA * rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859705"></a>

## d2i_DSA_PUBKEY_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 408 · prototype

```
DSA * d2i_DSA_PUBKEY_fp(FILE * fp,DSA ** dsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859706"></a>

## i2d_DSA_PUBKEY_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 409 · prototype

```
int i2d_DSA_PUBKEY_fp(FILE * fp,DSA * dsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859707"></a>

## d2i_DSAPrivateKey_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 410 · prototype

```
DSA * d2i_DSAPrivateKey_fp(FILE * fp,DSA ** dsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859708"></a>

## i2d_DSAPrivateKey_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 411 · prototype

```
int i2d_DSAPrivateKey_fp(FILE * fp,DSA * dsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859709"></a>

## d2i_EC_PUBKEY_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 414 · prototype

```
EC_KEY * d2i_EC_PUBKEY_fp(FILE * fp,EC_KEY ** eckey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859710"></a>

## i2d_EC_PUBKEY_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 415 · prototype

```
int i2d_EC_PUBKEY_fp(FILE * fp,EC_KEY * eckey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859711"></a>

## d2i_ECPrivateKey_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 416 · prototype

```
EC_KEY * d2i_ECPrivateKey_fp(FILE * fp,EC_KEY ** eckey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859712"></a>

## i2d_ECPrivateKey_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 417 · prototype

```
int i2d_ECPrivateKey_fp(FILE * fp,EC_KEY * eckey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859713"></a>

## d2i_PKCS8_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 419 · prototype

```
X509_SIG * d2i_PKCS8_fp(FILE * fp,X509_SIG ** p8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859714"></a>

## i2d_PKCS8_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 420 · prototype

```
int i2d_PKCS8_fp(FILE * fp,X509_SIG * p8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859715"></a>

## d2i_PKCS8_PRIV_KEY_INFO_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 421 · prototype

```
PKCS8_PRIV_KEY_INFO * d2i_PKCS8_PRIV_KEY_INFO_fp(FILE * fp,PKCS8_PRIV_KEY_INFO ** p8inf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859716"></a>

## i2d_PKCS8_PRIV_KEY_INFO_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 423 · prototype

```
int i2d_PKCS8_PRIV_KEY_INFO_fp(FILE * fp,PKCS8_PRIV_KEY_INFO * p8inf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859717"></a>

## i2d_PKCS8PrivateKeyInfo_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 424 · prototype

```
int i2d_PKCS8PrivateKeyInfo_fp(FILE * fp,EVP_PKEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859718"></a>

## i2d_PrivateKey_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 425 · prototype

```
int i2d_PrivateKey_fp(FILE * fp,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859719"></a>

## d2i_PrivateKey_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 426 · prototype

```
EVP_PKEY * d2i_PrivateKey_fp(FILE * fp,EVP_PKEY ** a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859720"></a>

## i2d_PUBKEY_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 427 · prototype

```
int i2d_PUBKEY_fp(FILE * fp,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859721"></a>

## d2i_PUBKEY_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 428 · prototype

```
EVP_PKEY * d2i_PUBKEY_fp(FILE * fp,EVP_PKEY ** a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859722"></a>

## d2i_X509_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 431 · prototype

```
X509 * d2i_X509_bio(BIO * bp,X509 ** x509)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859723"></a>

## i2d_X509_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 432 · prototype

```
int i2d_X509_bio(BIO * bp,X509 * x509)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859724"></a>

## d2i_X509_CRL_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 433 · prototype

```
X509_CRL * d2i_X509_CRL_bio(BIO * bp,X509_CRL ** crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859725"></a>

## i2d_X509_CRL_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 434 · prototype

```
int i2d_X509_CRL_bio(BIO * bp,X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859726"></a>

## d2i_X509_REQ_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 435 · prototype

```
X509_REQ * d2i_X509_REQ_bio(BIO * bp,X509_REQ ** req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859727"></a>

## i2d_X509_REQ_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 436 · prototype

```
int i2d_X509_REQ_bio(BIO * bp,X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859728"></a>

## d2i_RSAPrivateKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 438 · prototype

```
RSA * d2i_RSAPrivateKey_bio(BIO * bp,RSA ** rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859729"></a>

## i2d_RSAPrivateKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 439 · prototype

```
int i2d_RSAPrivateKey_bio(BIO * bp,RSA * rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859730"></a>

## d2i_RSAPublicKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 440 · prototype

```
RSA * d2i_RSAPublicKey_bio(BIO * bp,RSA ** rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859731"></a>

## i2d_RSAPublicKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 441 · prototype

```
int i2d_RSAPublicKey_bio(BIO * bp,RSA * rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859732"></a>

## d2i_RSA_PUBKEY_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 442 · prototype

```
RSA * d2i_RSA_PUBKEY_bio(BIO * bp,RSA ** rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859733"></a>

## i2d_RSA_PUBKEY_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 443 · prototype

```
int i2d_RSA_PUBKEY_bio(BIO * bp,RSA * rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859734"></a>

## d2i_DSA_PUBKEY_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 446 · prototype

```
DSA * d2i_DSA_PUBKEY_bio(BIO * bp,DSA ** dsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859735"></a>

## i2d_DSA_PUBKEY_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 447 · prototype

```
int i2d_DSA_PUBKEY_bio(BIO * bp,DSA * dsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859736"></a>

## d2i_DSAPrivateKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 448 · prototype

```
DSA * d2i_DSAPrivateKey_bio(BIO * bp,DSA ** dsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859737"></a>

## i2d_DSAPrivateKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 449 · prototype

```
int i2d_DSAPrivateKey_bio(BIO * bp,DSA * dsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859738"></a>

## d2i_EC_PUBKEY_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 452 · prototype

```
EC_KEY * d2i_EC_PUBKEY_bio(BIO * bp,EC_KEY ** eckey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859739"></a>

## i2d_EC_PUBKEY_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 453 · prototype

```
int i2d_EC_PUBKEY_bio(BIO * bp,EC_KEY * eckey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859740"></a>

## d2i_ECPrivateKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 454 · prototype

```
EC_KEY * d2i_ECPrivateKey_bio(BIO * bp,EC_KEY ** eckey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859741"></a>

## i2d_ECPrivateKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 455 · prototype

```
int i2d_ECPrivateKey_bio(BIO * bp,EC_KEY * eckey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859742"></a>

## d2i_PKCS8_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 457 · prototype

```
X509_SIG * d2i_PKCS8_bio(BIO * bp,X509_SIG ** p8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859743"></a>

## i2d_PKCS8_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 458 · prototype

```
int i2d_PKCS8_bio(BIO * bp,X509_SIG * p8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859744"></a>

## d2i_PKCS8_PRIV_KEY_INFO_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 459 · prototype

```
PKCS8_PRIV_KEY_INFO * d2i_PKCS8_PRIV_KEY_INFO_bio(BIO * bp,PKCS8_PRIV_KEY_INFO ** p8inf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859745"></a>

## i2d_PKCS8_PRIV_KEY_INFO_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 461 · prototype

```
int i2d_PKCS8_PRIV_KEY_INFO_bio(BIO * bp,PKCS8_PRIV_KEY_INFO * p8inf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859746"></a>

## i2d_PKCS8PrivateKeyInfo_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 462 · prototype

```
int i2d_PKCS8PrivateKeyInfo_bio(BIO * bp,EVP_PKEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859747"></a>

## i2d_PrivateKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 463 · prototype

```
int i2d_PrivateKey_bio(BIO * bp,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859748"></a>

## d2i_PrivateKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 464 · prototype

```
EVP_PKEY * d2i_PrivateKey_bio(BIO * bp,EVP_PKEY ** a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859749"></a>

## i2d_PUBKEY_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 465 · prototype

```
int i2d_PUBKEY_bio(BIO * bp,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859750"></a>

## d2i_PUBKEY_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 466 · prototype

```
EVP_PKEY * d2i_PUBKEY_bio(BIO * bp,EVP_PKEY ** a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859751"></a>

## X509_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 468 · prototype

```
X509 * X509_dup(X509 * x509)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859752"></a>

## X509_ATTRIBUTE_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 469 · prototype

```
X509_ATTRIBUTE * X509_ATTRIBUTE_dup(X509_ATTRIBUTE * xa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859753"></a>

## X509_EXTENSION_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 470 · prototype

```
X509_EXTENSION * X509_EXTENSION_dup(X509_EXTENSION * ex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859754"></a>

## X509_CRL_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 471 · prototype

```
X509_CRL * X509_CRL_dup(X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859755"></a>

## X509_REVOKED_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 472 · prototype

```
X509_REVOKED * X509_REVOKED_dup(X509_REVOKED * rev)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859756"></a>

## X509_REQ_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 473 · prototype

```
X509_REQ * X509_REQ_dup(X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859757"></a>

## X509_ALGOR_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 474 · prototype

```
X509_ALGOR * X509_ALGOR_dup(X509_ALGOR * xn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859758"></a>

## X509_ALGOR_set0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 475 · prototype

```
int X509_ALGOR_set0(X509_ALGOR * alg,ASN1_OBJECT * aobj,int ptype,void * pval)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859759"></a>

## X509_ALGOR_get0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 477 · prototype

```
void X509_ALGOR_get0(const ASN1_OBJECT ** paobj,int * pptype,const void ** ppval,const X509_ALGOR * algor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859760"></a>

## X509_ALGOR_set_md

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 479 · prototype

```
void X509_ALGOR_set_md(X509_ALGOR * alg,const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859761"></a>

## X509_ALGOR_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 480 · prototype

```
int X509_ALGOR_cmp(const X509_ALGOR * a,const X509_ALGOR * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859762"></a>

## X509_ALGOR_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 481 · prototype

```
int X509_ALGOR_copy(X509_ALGOR * dest,const X509_ALGOR * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859763"></a>

## X509_NAME_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 483 · prototype

```
X509_NAME * X509_NAME_dup(X509_NAME * xn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859764"></a>

## X509_NAME_ENTRY_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 484 · prototype

```
X509_NAME_ENTRY * X509_NAME_ENTRY_dup(X509_NAME_ENTRY * ne)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859765"></a>

## X509_cmp_time

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 486 · prototype

```
int X509_cmp_time(const ASN1_TIME * s,time_t * t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859766"></a>

## X509_cmp_current_time

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 487 · prototype

```
int X509_cmp_current_time(const ASN1_TIME * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859767"></a>

## X509_time_adj

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 488 · prototype

```
ASN1_TIME * X509_time_adj(ASN1_TIME * s,long adj,time_t * t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859768"></a>

## X509_time_adj_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 489 · prototype

```
ASN1_TIME * X509_time_adj_ex(ASN1_TIME * s,int offset_day,long offset_sec,time_t * t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859769"></a>

## X509_gmtime_adj

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 491 · prototype

```
ASN1_TIME * X509_gmtime_adj(ASN1_TIME * s,long adj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859770"></a>

## X509_get_default_cert_area

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 493 · prototype

```
const char * X509_get_default_cert_area(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859771"></a>

## X509_get_default_cert_dir

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 494 · prototype

```
const char * X509_get_default_cert_dir(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859772"></a>

## X509_get_default_cert_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 495 · prototype

```
const char * X509_get_default_cert_file(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859773"></a>

## X509_get_default_cert_dir_env

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 496 · prototype

```
const char * X509_get_default_cert_dir_env(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859774"></a>

## X509_get_default_cert_file_env

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 497 · prototype

```
const char * X509_get_default_cert_file_env(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859775"></a>

## X509_get_default_private_dir

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 498 · prototype

```
const char * X509_get_default_private_dir(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859776"></a>

## X509_to_X509_REQ

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 500 · prototype

```
X509_REQ * X509_to_X509_REQ(X509 * x,EVP_PKEY * pkey,const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859777"></a>

## X509_REQ_to_X509

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 501 · prototype

```
X509 * X509_REQ_to_X509(X509_REQ * r,int days,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859778"></a>

## DECLARE_ASN1_ENCODE_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 504 · prototype

```
X509_ALGOR DECLARE_ASN1_ENCODE_FUNCTIONS(X509_ALGORS,X509_ALGORS,X509_ALGORS)
```

[Одноимённые определения макроса](macros.md#macro-234)

<a id="sym-1859779"></a>

## X509_PUBKEY_get0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 510 · prototype

```
EVP_PKEY * X509_PUBKEY_get0(X509_PUBKEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859780"></a>

## X509_PUBKEY_get

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 511 · prototype

```
EVP_PKEY * X509_PUBKEY_get(X509_PUBKEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859781"></a>

## X509_get_pubkey_parameters

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 512 · prototype

```
int X509_get_pubkey_parameters(EVP_PKEY * pkey,STACK_OF (X509)* chain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859782"></a>

## X509_get_pathlen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 513 · prototype

```
long X509_get_pathlen(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859783"></a>

## i2d_PUBKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 514 · prototype

```
int i2d_PUBKEY(EVP_PKEY * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859784"></a>

## d2i_PUBKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 515 · prototype

```
EVP_PKEY * d2i_PUBKEY(EVP_PKEY ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859785"></a>

## i2d_RSA_PUBKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 517 · prototype

```
int i2d_RSA_PUBKEY(RSA * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859786"></a>

## d2i_RSA_PUBKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 518 · prototype

```
RSA * d2i_RSA_PUBKEY(RSA ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859787"></a>

## i2d_DSA_PUBKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 521 · prototype

```
int i2d_DSA_PUBKEY(DSA * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859788"></a>

## d2i_DSA_PUBKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 522 · prototype

```
DSA * d2i_DSA_PUBKEY(DSA ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859789"></a>

## i2d_EC_PUBKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 525 · prototype

```
int i2d_EC_PUBKEY(EC_KEY * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859790"></a>

## d2i_EC_PUBKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 526 · prototype

```
EC_KEY * d2i_EC_PUBKEY(EC_KEY ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859791"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 529 · prototype

```
DECLARE_ASN1_FUNCTIONS(X509_SIG)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1859792"></a>

## X509_SIG_getm

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 532 · prototype

```
void X509_SIG_getm(X509_SIG * sig,X509_ALGOR ** palg,ASN1_OCTET_STRING ** pdigest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859793"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 536 · prototype

```
X509_REQ_INFO DECLARE_ASN1_FUNCTIONS(X509_REQ)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1859794"></a>

## DECLARE_ASN1_ENCODE_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 542 · prototype

```
X509_EXTENSION DECLARE_ASN1_ENCODE_FUNCTIONS(X509_EXTENSIONS,X509_EXTENSIONS,X509_EXTENSIONS)
```

[Одноимённые определения макроса](macros.md#macro-234)

<a id="sym-1859795"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 552 · prototype

```
X509_CINF DECLARE_ASN1_FUNCTIONS(X509)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1859796"></a>

## X509_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 558 · prototype

```
void * X509_get_ex_data(X509 * r,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859797"></a>

## i2d_X509_AUX

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 559 · prototype

```
int i2d_X509_AUX(X509 * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859798"></a>

## d2i_X509_AUX

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 560 · prototype

```
X509 * d2i_X509_AUX(X509 ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859799"></a>

## i2d_re_X509_tbs

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 562 · prototype

```
int i2d_re_X509_tbs(X509 * x,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859800"></a>

## X509_SIG_INFO_get

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 564 · prototype

```
int X509_SIG_INFO_get(const X509_SIG_INFO * siginf,int * mdnid,int * pknid,int * secbits,uint32_t * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859801"></a>

## X509_SIG_INFO_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 566 · prototype

```
void X509_SIG_INFO_set(X509_SIG_INFO * siginf,int mdnid,int pknid,int secbits,uint32_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859802"></a>

## X509_get_signature_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 569 · prototype

```
int X509_get_signature_info(X509 * x,int * mdnid,int * pknid,int * secbits,uint32_t * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859803"></a>

## X509_get0_signature

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 572 · prototype

```
void X509_get0_signature(const ASN1_BIT_STRING ** psig,const X509_ALGOR ** palg,const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859804"></a>

## X509_get_signature_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 574 · prototype

```
int X509_get_signature_nid(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859805"></a>

## X509_trusted

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 576 · prototype

```
int X509_trusted(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859806"></a>

## X509_alias_set1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 577 · prototype

```
int X509_alias_set1(X509 * x,const unsigned char * name,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859807"></a>

## X509_keyid_set1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 578 · prototype

```
int X509_keyid_set1(X509 * x,const unsigned char * id,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859808"></a>

## X509_alias_get0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 579 · prototype

```
unsigned char * X509_alias_get0(X509 * x,int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859809"></a>

## X509_keyid_get0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 580 · prototype

```
unsigned char * X509_keyid_get0(X509 * x,int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859810"></a>

## X509_TRUST_set_default

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 581 · prototype

```
int (*)(int,X509 *,int) X509_TRUST_set_default(int (* trust)(int,X509 *,int))
```

Реализация для этой записи пока не установлена.

<a id="sym-1859811"></a>

## X509_TRUST_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 583 · prototype

```
int X509_TRUST_set(int * t,int trust)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859812"></a>

## X509_add1_trust_object

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 584 · prototype

```
int X509_add1_trust_object(X509 * x,const ASN1_OBJECT * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859813"></a>

## X509_add1_reject_object

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 585 · prototype

```
int X509_add1_reject_object(X509 * x,const ASN1_OBJECT * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859814"></a>

## X509_trust_clear

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 586 · prototype

```
void X509_trust_clear(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859815"></a>

## X509_reject_clear

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 587 · prototype

```
void X509_reject_clear(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859816"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 589 · prototype

```
STACK_OF(ASN1_OBJECT)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859817"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 590 · prototype

```
STACK_OF(ASN1_OBJECT)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859818"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 593 · prototype

```
X509_REVOKED DECLARE_ASN1_FUNCTIONS(X509_CRL_INFO)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1859819"></a>

## X509_CRL_get0_by_serial

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 597 · prototype

```
int X509_CRL_get0_by_serial(X509_CRL * crl,X509_REVOKED ** ret,ASN1_INTEGER * serial)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859820"></a>

## X509_CRL_get0_by_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 599 · prototype

```
int X509_CRL_get0_by_cert(X509_CRL * crl,X509_REVOKED ** ret,X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859821"></a>

## X509_PKEY_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 601 · prototype

```
X509_PKEY * X509_PKEY_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859822"></a>

## X509_PKEY_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 602 · prototype

```
void X509_PKEY_free(X509_PKEY * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859823"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 605 · prototype

```
NETSCAPE_SPKI DECLARE_ASN1_FUNCTIONS(NETSCAPE_SPKAC)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1859824"></a>

## X509_INFO_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 609 · prototype

```
void X509_INFO_free(X509_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859825"></a>

## X509_NAME_oneline

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 610 · prototype

```
char * X509_NAME_oneline(const X509_NAME * a,char * buf,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859826"></a>

## ASN1_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 612 · prototype

```
int ASN1_verify(i2d_of_void * i2d,X509_ALGOR * algor1,ASN1_BIT_STRING * signature,char * data,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859827"></a>

## ASN1_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 615 · prototype

```
int ASN1_digest(i2d_of_void * i2d,const EVP_MD * type,char * data,unsigned char * md,unsigned int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859828"></a>

## ASN1_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 618 · prototype

```
int ASN1_sign(i2d_of_void * i2d,X509_ALGOR * algor1,X509_ALGOR * algor2,ASN1_BIT_STRING * signature,char * data,EVP_PKEY * pkey,const EVP_MD * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859829"></a>

## ASN1_item_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 622 · prototype

```
int ASN1_item_digest(const ASN1_ITEM * it,const EVP_MD * type,void * data,unsigned char * md,unsigned int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859830"></a>

## ASN1_item_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 625 · prototype

```
int ASN1_item_verify(const ASN1_ITEM * it,X509_ALGOR * algor1,ASN1_BIT_STRING * signature,void * data,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859831"></a>

## ASN1_item_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 628 · prototype

```
int ASN1_item_sign(const ASN1_ITEM * it,X509_ALGOR * algor1,X509_ALGOR * algor2,ASN1_BIT_STRING * signature,void * data,EVP_PKEY * pkey,const EVP_MD * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859832"></a>

## ASN1_item_sign_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 631 · prototype

```
int ASN1_item_sign_ctx(const ASN1_ITEM * it,X509_ALGOR * algor1,X509_ALGOR * algor2,ASN1_BIT_STRING * signature,void * asn,EVP_MD_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859833"></a>

## X509_get_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 635 · prototype

```
long X509_get_version(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859834"></a>

## X509_set_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 636 · prototype

```
int X509_set_version(X509 * x,long version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859835"></a>

## X509_set_serialNumber

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 637 · prototype

```
int X509_set_serialNumber(X509 * x,ASN1_INTEGER * serial)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859836"></a>

## X509_get_serialNumber

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 638 · prototype

```
ASN1_INTEGER * X509_get_serialNumber(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859837"></a>

## X509_get0_serialNumber

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 639 · prototype

```
const ASN1_INTEGER * X509_get0_serialNumber(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859838"></a>

## X509_set_issuer_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 640 · prototype

```
int X509_set_issuer_name(X509 * x,X509_NAME * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859839"></a>

## X509_get_issuer_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 641 · prototype

```
X509_NAME * X509_get_issuer_name(const X509 * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859840"></a>

## X509_set_subject_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 642 · prototype

```
int X509_set_subject_name(X509 * x,X509_NAME * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859841"></a>

## X509_get_subject_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 643 · prototype

```
X509_NAME * X509_get_subject_name(const X509 * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859842"></a>

## X509_get0_notBefore

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 644 · prototype

```
const ASN1_TIME * X509_get0_notBefore(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859843"></a>

## X509_getm_notBefore

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 645 · prototype

```
ASN1_TIME * X509_getm_notBefore(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859844"></a>

## X509_set1_notBefore

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 646 · prototype

```
int X509_set1_notBefore(X509 * x,const ASN1_TIME * tm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859845"></a>

## X509_get0_notAfter

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 647 · prototype

```
const ASN1_TIME * X509_get0_notAfter(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859846"></a>

## X509_getm_notAfter

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 648 · prototype

```
ASN1_TIME * X509_getm_notAfter(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859847"></a>

## X509_set1_notAfter

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 649 · prototype

```
int X509_set1_notAfter(X509 * x,const ASN1_TIME * tm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859848"></a>

## X509_set_pubkey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 650 · prototype

```
int X509_set_pubkey(X509 * x,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859849"></a>

## X509_up_ref

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 651 · prototype

```
int X509_up_ref(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859850"></a>

## X509_get_signature_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 652 · prototype

```
int X509_get_signature_type(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859851"></a>

## X509_get_X509_PUBKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 666 · prototype

```
X509_PUBKEY * X509_get_X509_PUBKEY(const X509 * x)
```

Комментарий исходника

```
This one is only used so that a binary form can output, as in
i2d_X509_PUBKEY(X509_get_X509_PUBKEY(x), &buf)
```

<a id="sym-1859852"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 667 · prototype

```
const STACK_OF(X509_EXTENSION)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859853"></a>

## X509_get0_uids

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 668 · prototype

```
void X509_get0_uids(const X509 * x,const ASN1_BIT_STRING ** piuid,const ASN1_BIT_STRING ** psuid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859854"></a>

## X509_get0_tbs_sigalg

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 670 · prototype

```
const X509_ALGOR * X509_get0_tbs_sigalg(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859855"></a>

## X509_get0_pubkey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 672 · prototype

```
EVP_PKEY * X509_get0_pubkey(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859856"></a>

## X509_get_pubkey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 673 · prototype

```
EVP_PKEY * X509_get_pubkey(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859857"></a>

## X509_get0_pubkey_bitstr

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 674 · prototype

```
ASN1_BIT_STRING * X509_get0_pubkey_bitstr(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859858"></a>

## X509_certificate_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 675 · prototype

```
int X509_certificate_type(const X509 * x,const EVP_PKEY * pubkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859859"></a>

## X509_REQ_get_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 677 · prototype

```
long X509_REQ_get_version(const X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859860"></a>

## X509_REQ_set_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 678 · prototype

```
int X509_REQ_set_version(X509_REQ * x,long version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859861"></a>

## X509_REQ_get_subject_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 679 · prototype

```
X509_NAME * X509_REQ_get_subject_name(const X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859862"></a>

## X509_REQ_set_subject_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 680 · prototype

```
int X509_REQ_set_subject_name(X509_REQ * req,X509_NAME * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859863"></a>

## X509_REQ_get0_signature

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 681 · prototype

```
void X509_REQ_get0_signature(const X509_REQ * req,const ASN1_BIT_STRING ** psig,const X509_ALGOR ** palg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859864"></a>

## X509_REQ_set0_signature

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 683 · prototype

```
void X509_REQ_set0_signature(X509_REQ * req,ASN1_BIT_STRING * psig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859865"></a>

## X509_REQ_set1_signature_algo

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 684 · prototype

```
int X509_REQ_set1_signature_algo(X509_REQ * req,X509_ALGOR * palg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859866"></a>

## X509_REQ_get_signature_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 685 · prototype

```
int X509_REQ_get_signature_nid(const X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859867"></a>

## i2d_re_X509_REQ_tbs

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 686 · prototype

```
int i2d_re_X509_REQ_tbs(X509_REQ * req,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859868"></a>

## X509_REQ_set_pubkey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 687 · prototype

```
int X509_REQ_set_pubkey(X509_REQ * x,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859869"></a>

## X509_REQ_get_pubkey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 688 · prototype

```
EVP_PKEY * X509_REQ_get_pubkey(X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859870"></a>

## X509_REQ_get0_pubkey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 689 · prototype

```
EVP_PKEY * X509_REQ_get0_pubkey(X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859871"></a>

## X509_REQ_get_X509_PUBKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 690 · prototype

```
X509_PUBKEY * X509_REQ_get_X509_PUBKEY(X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859872"></a>

## X509_REQ_extension_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 691 · prototype

```
int X509_REQ_extension_nid(int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859873"></a>

## X509_REQ_get_extension_nids

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 692 · prototype

```
int * X509_REQ_get_extension_nids(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859874"></a>

## X509_REQ_set_extension_nids

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 693 · prototype

```
void X509_REQ_set_extension_nids(int * nids)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859875"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 694 · prototype

```
STACK_OF(X509_EXTENSION)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859876"></a>

## X509_REQ_add_extensions_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 695 · prototype

```
int X509_REQ_add_extensions_nid(X509_REQ * req,STACK_OF (X509_EXTENSION)* exts,int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859877"></a>

## X509_REQ_add_extensions

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 697 · prototype

```
int X509_REQ_add_extensions(X509_REQ * req,STACK_OF (X509_EXTENSION)* exts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859878"></a>

## X509_REQ_get_attr_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 698 · prototype

```
int X509_REQ_get_attr_count(const X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859879"></a>

## X509_REQ_get_attr_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 699 · prototype

```
int X509_REQ_get_attr_by_NID(const X509_REQ * req,int nid,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859880"></a>

## X509_REQ_get_attr_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 700 · prototype

```
int X509_REQ_get_attr_by_OBJ(const X509_REQ * req,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859881"></a>

## X509_REQ_get_attr

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 702 · prototype

```
X509_ATTRIBUTE * X509_REQ_get_attr(const X509_REQ * req,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859882"></a>

## X509_REQ_delete_attr

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 703 · prototype

```
X509_ATTRIBUTE * X509_REQ_delete_attr(X509_REQ * req,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859883"></a>

## X509_REQ_add1_attr

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 704 · prototype

```
int X509_REQ_add1_attr(X509_REQ * req,X509_ATTRIBUTE * attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859884"></a>

## X509_REQ_add1_attr_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 705 · prototype

```
int X509_REQ_add1_attr_by_OBJ(X509_REQ * req,const ASN1_OBJECT * obj,int type,const unsigned char * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859885"></a>

## X509_REQ_add1_attr_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 708 · prototype

```
int X509_REQ_add1_attr_by_NID(X509_REQ * req,int nid,int type,const unsigned char * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859886"></a>

## X509_REQ_add1_attr_by_txt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 711 · prototype

```
int X509_REQ_add1_attr_by_txt(X509_REQ * req,const char * attrname,int type,const unsigned char * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859887"></a>

## X509_CRL_set_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 715 · prototype

```
int X509_CRL_set_version(X509_CRL * x,long version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859888"></a>

## X509_CRL_set_issuer_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 716 · prototype

```
int X509_CRL_set_issuer_name(X509_CRL * x,X509_NAME * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859889"></a>

## X509_CRL_set1_lastUpdate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 717 · prototype

```
int X509_CRL_set1_lastUpdate(X509_CRL * x,const ASN1_TIME * tm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859890"></a>

## X509_CRL_set1_nextUpdate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 718 · prototype

```
int X509_CRL_set1_nextUpdate(X509_CRL * x,const ASN1_TIME * tm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859891"></a>

## X509_CRL_sort

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 719 · prototype

```
int X509_CRL_sort(X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859892"></a>

## X509_CRL_up_ref

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 720 · prototype

```
int X509_CRL_up_ref(X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859893"></a>

## X509_CRL_get_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 727 · prototype

```
long X509_CRL_get_version(const X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859894"></a>

## X509_CRL_get0_lastUpdate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 728 · prototype

```
const ASN1_TIME * X509_CRL_get0_lastUpdate(const X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859895"></a>

## X509_CRL_get0_nextUpdate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 729 · prototype

```
const ASN1_TIME * X509_CRL_get0_nextUpdate(const X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859896"></a>

## DEPRECATEDIN_1_1_0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 731 · prototype

```
ASN1_TIME * X509_CRL_get_lastUpdate (X509_CRL * crl) DEPRECATEDIN_1_1_0(ASN1_TIME * X509_CRL_get_nextUpdate (X509_CRL * crl))
```

[Одноимённые определения макроса](macros.md#macro-461)

<a id="sym-1859897"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 733 · prototype

```
const STACK_OF(X509_EXTENSION)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859898"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 734 · prototype

```
STACK_OF(X509_REVOKED)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859899"></a>

## X509_CRL_get0_signature

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 735 · prototype

```
void X509_CRL_get0_signature(const X509_CRL * crl,const ASN1_BIT_STRING ** psig,const X509_ALGOR ** palg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859900"></a>

## X509_CRL_get_signature_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 737 · prototype

```
int X509_CRL_get_signature_nid(const X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859901"></a>

## i2d_re_X509_CRL_tbs

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 738 · prototype

```
int i2d_re_X509_CRL_tbs(X509_CRL * req,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859902"></a>

## X509_REVOKED_get0_serialNumber

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 740 · prototype

```
const ASN1_INTEGER * X509_REVOKED_get0_serialNumber(const X509_REVOKED * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859903"></a>

## X509_REVOKED_set_serialNumber

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 741 · prototype

```
int X509_REVOKED_set_serialNumber(X509_REVOKED * x,ASN1_INTEGER * serial)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859904"></a>

## X509_REVOKED_get0_revocationDate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 742 · prototype

```
const ASN1_TIME * X509_REVOKED_get0_revocationDate(const X509_REVOKED * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859905"></a>

## X509_REVOKED_set_revocationDate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 743 · prototype

```
int X509_REVOKED_set_revocationDate(X509_REVOKED * r,ASN1_TIME * tm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859906"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 744 · prototype

```
const STACK_OF(X509_EXTENSION)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859907"></a>

## X509_CRL_diff

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 747 · prototype

```
X509_CRL * X509_CRL_diff(X509_CRL * base,X509_CRL * newer,EVP_PKEY * skey,const EVP_MD * md,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859908"></a>

## X509_REQ_check_private_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 750 · prototype

```
int X509_REQ_check_private_key(X509_REQ * x509,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859909"></a>

## X509_check_private_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 752 · prototype

```
int X509_check_private_key(const X509 * x509,const EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859910"></a>

## X509_chain_check_suiteb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 753 · prototype

```
int X509_chain_check_suiteb(int * perror_depth,X509 * x,STACK_OF (X509)* chain,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859911"></a>

## X509_CRL_check_suiteb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 756 · prototype

```
int X509_CRL_check_suiteb(X509_CRL * crl,EVP_PKEY * pk,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859912"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 757 · prototype

```
STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859913"></a>

## X509_issuer_and_serial_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 759 · prototype

```
int X509_issuer_and_serial_cmp(const X509 * a,const X509 * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859914"></a>

## X509_issuer_and_serial_hash

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 760 · prototype

```
unsigned long X509_issuer_and_serial_hash(X509 * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859915"></a>

## X509_issuer_name_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 762 · prototype

```
int X509_issuer_name_cmp(const X509 * a,const X509 * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859916"></a>

## X509_issuer_name_hash

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 763 · prototype

```
unsigned long X509_issuer_name_hash(X509 * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859917"></a>

## X509_subject_name_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 765 · prototype

```
int X509_subject_name_cmp(const X509 * a,const X509 * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859918"></a>

## X509_subject_name_hash

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 766 · prototype

```
unsigned long X509_subject_name_hash(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859919"></a>

## X509_issuer_name_hash_old

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 769 · prototype

```
unsigned long X509_issuer_name_hash_old(X509 * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859920"></a>

## X509_subject_name_hash_old

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 770 · prototype

```
unsigned long X509_subject_name_hash_old(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859921"></a>

## X509_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 773 · prototype

```
int X509_cmp(const X509 * a,const X509 * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859922"></a>

## X509_NAME_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 774 · prototype

```
int X509_NAME_cmp(const X509_NAME * a,const X509_NAME * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859923"></a>

## X509_NAME_hash

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 775 · prototype

```
unsigned long X509_NAME_hash(X509_NAME * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859924"></a>

## X509_NAME_hash_old

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 776 · prototype

```
unsigned long X509_NAME_hash_old(X509_NAME * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859925"></a>

## X509_CRL_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 778 · prototype

```
int X509_CRL_cmp(const X509_CRL * a,const X509_CRL * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859926"></a>

## X509_CRL_match

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 779 · prototype

```
int X509_CRL_match(const X509_CRL * a,const X509_CRL * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859927"></a>

## X509_aux_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 780 · prototype

```
int X509_aux_print(BIO * out,X509 * x,int indent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859928"></a>

## X509_print_ex_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 782 · prototype

```
int X509_print_ex_fp(FILE * bp,X509 * x,unsigned long nmflag,unsigned long cflag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859929"></a>

## X509_print_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 784 · prototype

```
int X509_print_fp(FILE * bp,X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859930"></a>

## X509_CRL_print_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 785 · prototype

```
int X509_CRL_print_fp(FILE * bp,X509_CRL * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859931"></a>

## X509_REQ_print_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 786 · prototype

```
int X509_REQ_print_fp(FILE * bp,X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859932"></a>

## X509_NAME_print_ex_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 787 · prototype

```
int X509_NAME_print_ex_fp(FILE * fp,const X509_NAME * nm,int indent,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859933"></a>

## X509_NAME_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 791 · prototype

```
int X509_NAME_print(BIO * bp,const X509_NAME * name,int obase)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859934"></a>

## X509_NAME_print_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 792 · prototype

```
int X509_NAME_print_ex(BIO * out,const X509_NAME * nm,int indent,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859935"></a>

## X509_print_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 794 · prototype

```
int X509_print_ex(BIO * bp,X509 * x,unsigned long nmflag,unsigned long cflag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859936"></a>

## X509_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 796 · prototype

```
int X509_print(BIO * bp,X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859937"></a>

## X509_ocspid_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 797 · prototype

```
int X509_ocspid_print(BIO * bp,X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859938"></a>

## X509_CRL_print_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 798 · prototype

```
int X509_CRL_print_ex(BIO * out,X509_CRL * x,unsigned long nmflag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859939"></a>

## X509_CRL_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 799 · prototype

```
int X509_CRL_print(BIO * bp,X509_CRL * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859940"></a>

## X509_REQ_print_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 800 · prototype

```
int X509_REQ_print_ex(BIO * bp,X509_REQ * x,unsigned long nmflag,unsigned long cflag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859941"></a>

## X509_REQ_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 802 · prototype

```
int X509_REQ_print(BIO * bp,X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859942"></a>

## X509_NAME_entry_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 804 · prototype

```
int X509_NAME_entry_count(const X509_NAME * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859943"></a>

## X509_NAME_get_text_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 805 · prototype

```
int X509_NAME_get_text_by_NID(X509_NAME * name,int nid,char * buf,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859944"></a>

## X509_NAME_get_text_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 806 · prototype

```
int X509_NAME_get_text_by_OBJ(X509_NAME * name,const ASN1_OBJECT * obj,char * buf,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859945"></a>

## X509_NAME_get_index_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 813 · prototype

```
int X509_NAME_get_index_by_NID(X509_NAME * name,int nid,int lastpos)
```

Комментарий исходника

```
NOTE: you should be passing -1, not 0 as lastpos. The functions that use
lastpos, search after that position on.
```

<a id="sym-1859946"></a>

## X509_NAME_get_index_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 814 · prototype

```
int X509_NAME_get_index_by_OBJ(X509_NAME * name,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859947"></a>

## X509_NAME_get_entry

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 816 · prototype

```
X509_NAME_ENTRY * X509_NAME_get_entry(const X509_NAME * name,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859948"></a>

## X509_NAME_delete_entry

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 817 · prototype

```
X509_NAME_ENTRY * X509_NAME_delete_entry(X509_NAME * name,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859949"></a>

## X509_NAME_add_entry

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 818 · prototype

```
int X509_NAME_add_entry(X509_NAME * name,const X509_NAME_ENTRY * ne,int loc,int set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859950"></a>

## X509_NAME_add_entry_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 820 · prototype

```
int X509_NAME_add_entry_by_OBJ(X509_NAME * name,const ASN1_OBJECT * obj,int type,const unsigned char * bytes,int len,int loc,int set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859951"></a>

## X509_NAME_add_entry_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 823 · prototype

```
int X509_NAME_add_entry_by_NID(X509_NAME * name,int nid,int type,const unsigned char * bytes,int len,int loc,int set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859952"></a>

## X509_NAME_ENTRY_create_by_txt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 826 · prototype

```
X509_NAME_ENTRY * X509_NAME_ENTRY_create_by_txt(X509_NAME_ENTRY ** ne,const char * field,int type,const unsigned char * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859953"></a>

## X509_NAME_ENTRY_create_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 830 · prototype

```
X509_NAME_ENTRY * X509_NAME_ENTRY_create_by_NID(X509_NAME_ENTRY ** ne,int nid,int type,const unsigned char * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859954"></a>

## X509_NAME_add_entry_by_txt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 834 · prototype

```
int X509_NAME_add_entry_by_txt(X509_NAME * name,const char * field,int type,const unsigned char * bytes,int len,int loc,int set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859955"></a>

## X509_NAME_ENTRY_create_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 837 · prototype

```
X509_NAME_ENTRY * X509_NAME_ENTRY_create_by_OBJ(X509_NAME_ENTRY ** ne,const ASN1_OBJECT * obj,int type,const unsigned char * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859956"></a>

## X509_NAME_ENTRY_set_object

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 841 · prototype

```
int X509_NAME_ENTRY_set_object(X509_NAME_ENTRY * ne,const ASN1_OBJECT * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859957"></a>

## X509_NAME_ENTRY_set_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 842 · prototype

```
int X509_NAME_ENTRY_set_data(X509_NAME_ENTRY * ne,int type,const unsigned char * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859958"></a>

## X509_NAME_ENTRY_get_object

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 844 · prototype

```
ASN1_OBJECT * X509_NAME_ENTRY_get_object(const X509_NAME_ENTRY * ne)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859959"></a>

## X509_NAME_ENTRY_get_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 845 · prototype

```
ASN1_STRING * X509_NAME_ENTRY_get_data(const X509_NAME_ENTRY * ne)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859960"></a>

## X509_NAME_ENTRY_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 846 · prototype

```
int X509_NAME_ENTRY_set(const X509_NAME_ENTRY * ne)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859961"></a>

## X509_NAME_get0_der

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 848 · prototype

```
int X509_NAME_get0_der(X509_NAME * nm,const unsigned char ** pder,size_t * pderlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859962"></a>

## X509v3_get_ext_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 851 · prototype

```
int X509v3_get_ext_count(const STACK_OF (X509_EXTENSION)* x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859963"></a>

## X509v3_get_ext_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 852 · prototype

```
int X509v3_get_ext_by_NID(const STACK_OF (X509_EXTENSION)* x,int nid,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859964"></a>

## X509v3_get_ext_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 854 · prototype

```
int X509v3_get_ext_by_OBJ(const STACK_OF (X509_EXTENSION)* x,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859965"></a>

## X509v3_get_ext_by_critical

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 856 · prototype

```
int X509v3_get_ext_by_critical(const STACK_OF (X509_EXTENSION)* x,int crit,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859966"></a>

## X509v3_get_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 858 · prototype

```
X509_EXTENSION * X509v3_get_ext(const STACK_OF (X509_EXTENSION)* x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859967"></a>

## X509v3_delete_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 859 · prototype

```
X509_EXTENSION * X509v3_delete_ext(STACK_OF (X509_EXTENSION)* x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859968"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 860 · prototype

```
STACK_OF(X509_EXTENSION)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1859969"></a>

## X509_get_ext_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 863 · prototype

```
int X509_get_ext_count(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859970"></a>

## X509_get_ext_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 864 · prototype

```
int X509_get_ext_by_NID(const X509 * x,int nid,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859971"></a>

## X509_get_ext_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 865 · prototype

```
int X509_get_ext_by_OBJ(const X509 * x,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859972"></a>

## X509_get_ext_by_critical

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 866 · prototype

```
int X509_get_ext_by_critical(const X509 * x,int crit,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859973"></a>

## X509_get_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 867 · prototype

```
X509_EXTENSION * X509_get_ext(const X509 * x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859974"></a>

## X509_delete_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 868 · prototype

```
X509_EXTENSION * X509_delete_ext(X509 * x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859975"></a>

## X509_add_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 869 · prototype

```
int X509_add_ext(X509 * x,X509_EXTENSION * ex,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859976"></a>

## X509_get_ext_d2i

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 870 · prototype

```
void * X509_get_ext_d2i(const X509 * x,int nid,int * crit,int * idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859977"></a>

## X509_add1_ext_i2d

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 871 · prototype

```
int X509_add1_ext_i2d(X509 * x,int nid,void * value,int crit,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859978"></a>

## X509_CRL_get_ext_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 874 · prototype

```
int X509_CRL_get_ext_count(const X509_CRL * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859979"></a>

## X509_CRL_get_ext_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 875 · prototype

```
int X509_CRL_get_ext_by_NID(const X509_CRL * x,int nid,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859980"></a>

## X509_CRL_get_ext_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 876 · prototype

```
int X509_CRL_get_ext_by_OBJ(const X509_CRL * x,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859981"></a>

## X509_CRL_get_ext_by_critical

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 878 · prototype

```
int X509_CRL_get_ext_by_critical(const X509_CRL * x,int crit,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859982"></a>

## X509_CRL_get_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 879 · prototype

```
X509_EXTENSION * X509_CRL_get_ext(const X509_CRL * x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859983"></a>

## X509_CRL_delete_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 880 · prototype

```
X509_EXTENSION * X509_CRL_delete_ext(X509_CRL * x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859984"></a>

## X509_CRL_add_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 881 · prototype

```
int X509_CRL_add_ext(X509_CRL * x,X509_EXTENSION * ex,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859985"></a>

## X509_CRL_get_ext_d2i

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 882 · prototype

```
void * X509_CRL_get_ext_d2i(const X509_CRL * x,int nid,int * crit,int * idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859986"></a>

## X509_CRL_add1_ext_i2d

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 883 · prototype

```
int X509_CRL_add1_ext_i2d(X509_CRL * x,int nid,void * value,int crit,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859987"></a>

## X509_REVOKED_get_ext_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 886 · prototype

```
int X509_REVOKED_get_ext_count(const X509_REVOKED * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859988"></a>

## X509_REVOKED_get_ext_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 887 · prototype

```
int X509_REVOKED_get_ext_by_NID(const X509_REVOKED * x,int nid,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859989"></a>

## X509_REVOKED_get_ext_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 888 · prototype

```
int X509_REVOKED_get_ext_by_OBJ(const X509_REVOKED * x,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859990"></a>

## X509_REVOKED_get_ext_by_critical

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 890 · prototype

```
int X509_REVOKED_get_ext_by_critical(const X509_REVOKED * x,int crit,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859991"></a>

## X509_REVOKED_get_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 892 · prototype

```
X509_EXTENSION * X509_REVOKED_get_ext(const X509_REVOKED * x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859992"></a>

## X509_REVOKED_delete_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 893 · prototype

```
X509_EXTENSION * X509_REVOKED_delete_ext(X509_REVOKED * x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859993"></a>

## X509_REVOKED_add_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 894 · prototype

```
int X509_REVOKED_add_ext(X509_REVOKED * x,X509_EXTENSION * ex,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859994"></a>

## X509_REVOKED_get_ext_d2i

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 895 · prototype

```
void * X509_REVOKED_get_ext_d2i(const X509_REVOKED * x,int nid,int * crit,int * idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859995"></a>

## X509_REVOKED_add1_ext_i2d

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 897 · prototype

```
int X509_REVOKED_add1_ext_i2d(X509_REVOKED * x,int nid,void * value,int crit,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859996"></a>

## X509_EXTENSION_create_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 900 · prototype

```
X509_EXTENSION * X509_EXTENSION_create_by_NID(X509_EXTENSION ** ex,int nid,int crit,ASN1_OCTET_STRING * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859997"></a>

## X509_EXTENSION_create_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 903 · prototype

```
X509_EXTENSION * X509_EXTENSION_create_by_OBJ(X509_EXTENSION ** ex,const ASN1_OBJECT * obj,int crit,ASN1_OCTET_STRING * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859998"></a>

## X509_EXTENSION_set_object

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 906 · prototype

```
int X509_EXTENSION_set_object(X509_EXTENSION * ex,const ASN1_OBJECT * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859999"></a>

## X509_EXTENSION_set_critical

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 907 · prototype

```
int X509_EXTENSION_set_critical(X509_EXTENSION * ex,int crit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860000"></a>

## X509_EXTENSION_set_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 908 · prototype

```
int X509_EXTENSION_set_data(X509_EXTENSION * ex,ASN1_OCTET_STRING * data)
```

Реализация для этой записи пока не установлена.

