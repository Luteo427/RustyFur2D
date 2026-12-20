# Записи 1863001–1864000

[По модулям](README.md) · [Предыдущий том](symbols-1863.md) · [Следующий том](symbols-1865.md)

<a id="sym-1863001"></a>

## SRP_Calc_B

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/srp.h, строка 116 · prototype

```
BIGNUM * SRP_Calc_B(const BIGNUM * b,const BIGNUM * N,const BIGNUM * g,const BIGNUM * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863002"></a>

## SRP_Verify_A_mod_N

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/srp.h, строка 118 · prototype

```
int SRP_Verify_A_mod_N(const BIGNUM * A,const BIGNUM * N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863003"></a>

## SRP_Calc_u

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/srp.h, строка 119 · prototype

```
BIGNUM * SRP_Calc_u(const BIGNUM * A,const BIGNUM * B,const BIGNUM * N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863004"></a>

## SRP_Calc_x

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/srp.h, строка 122 · prototype

```
BIGNUM * SRP_Calc_x(const BIGNUM * s,const char * user,const char * pass)
```

Комментарий исходника

```
client side ....
```

<a id="sym-1863005"></a>

## SRP_Calc_A

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/srp.h, строка 123 · prototype

```
BIGNUM * SRP_Calc_A(const BIGNUM * a,const BIGNUM * N,const BIGNUM * g)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863006"></a>

## SRP_Calc_client_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/srp.h, строка 124 · prototype

```
BIGNUM * SRP_Calc_client_key(const BIGNUM * N,const BIGNUM * B,const BIGNUM * g,const BIGNUM * x,const BIGNUM * a,const BIGNUM * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863007"></a>

## SRP_Verify_B_mod_N

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/srp.h, строка 126 · prototype

```
int SRP_Verify_B_mod_N(const BIGNUM * B,const BIGNUM * N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863008"></a>

## SSL_CTX_set_tlsext_use_srtp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/srtp.h, строка 38 · prototype

```
__owur int SSL_CTX_set_tlsext_use_srtp(SSL_CTX * ctx,const char * profiles)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863009"></a>

## SSL_set_tlsext_use_srtp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/srtp.h, строка 39 · prototype

```
__owur int SSL_set_tlsext_use_srtp(SSL * ssl,const char * profiles)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863010"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/srtp.h, строка 41 · prototype

```
__owur STACK_OF(SRTP_PROTECTION_PROFILE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1863011"></a>

## SSL_get_selected_srtp_profile

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/srtp.h, строка 42 · prototype

```
__owur SRTP_PROTECTION_PROFILE * SSL_get_selected_srtp_profile(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863012"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 218 · prototype

```
STACK_OF(SSL_CIPHER)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1863013"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 219 · prototype

```
STACK_OF(SSL_COMP)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1863014"></a>

## SSL_CTX_get_options

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 583 · prototype

```
unsigned long SSL_CTX_get_options(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863015"></a>

## SSL_get_options

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 584 · prototype

```
unsigned long SSL_get_options(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863016"></a>

## SSL_CTX_clear_options

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 585 · prototype

```
unsigned long SSL_CTX_clear_options(SSL_CTX * ctx,unsigned long op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863017"></a>

## SSL_clear_options

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 586 · prototype

```
unsigned long SSL_clear_options(SSL * s,unsigned long op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863018"></a>

## SSL_CTX_set_options

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 587 · prototype

```
unsigned long SSL_CTX_set_options(SSL_CTX * ctx,unsigned long op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863019"></a>

## SSL_set_options

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 588 · prototype

```
unsigned long SSL_set_options(SSL * s,unsigned long op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863020"></a>

## SSL_CTX_set_msg_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 626 · prototype

```
void SSL_CTX_set_msg_callback(SSL_CTX * ctx,void (* cb)(int write_p,int version,int content_type,const void * buf,size_t len,SSL * ssl,void * arg))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863021"></a>

## SSL_set_msg_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 630 · prototype

```
void SSL_set_msg_callback(SSL * ssl,void (* cb)(int write_p,int version,int content_type,const void * buf,size_t len,SSL * ssl,void * arg))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863022"></a>

## SSL_SRP_CTX_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 643 · prototype

```
__owur int SSL_SRP_CTX_init(SSL * s)
```

Комментарий исходника

```
see tls_srp.c
```

<a id="sym-1863023"></a>

## SSL_CTX_SRP_CTX_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 644 · prototype

```
__owur int SSL_CTX_SRP_CTX_init(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863024"></a>

## SSL_SRP_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 645 · prototype

```
int SSL_SRP_CTX_free(SSL * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863025"></a>

## SSL_CTX_SRP_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 646 · prototype

```
int SSL_CTX_SRP_CTX_free(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863026"></a>

## SSL_srp_server_param_with_username

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 647 · prototype

```
__owur int SSL_srp_server_param_with_username(SSL * s,int * ad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863027"></a>

## SRP_Calc_A_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 648 · prototype

```
__owur int SRP_Calc_A_param(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863028"></a>

## LHASH_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 683 · prototype

```
LHASH_OF(SSL_SESSION)
```

[Одноимённые определения макроса](macros.md#macro-1521)

<a id="sym-1863029"></a>

## SSL_CTX_sess_set_new_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 709 · prototype

```
void SSL_CTX_sess_set_new_cb(SSL_CTX * ctx,int (* new_session_cb)(struct ssl_st * ssl,SSL_SESSION * sess))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863030"></a>

## SSL_CTX_sess_get_new_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 712 · prototype

```
int (*)(struct ssl_st * ssl,SSL_SESSION * sess) SSL_CTX_sess_get_new_cb(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863031"></a>

## SSL_CTX_sess_set_remove_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 714 · prototype

```
void SSL_CTX_sess_set_remove_cb(SSL_CTX * ctx,void (* remove_session_cb)(struct ssl_ctx_st * ctx,SSL_SESSION * sess))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863032"></a>

## SSL_CTX_sess_get_remove_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 718 · prototype

```
void (*)(struct ssl_ctx_st * ctx,SSL_SESSION * sess) SSL_CTX_sess_get_remove_cb(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863033"></a>

## SSL_CTX_sess_set_get_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 720 · prototype

```
void SSL_CTX_sess_set_get_cb(SSL_CTX * ctx,SSL_SESSION * (* get_session_cb)(struct ssl_st * ssl,const unsigned char * data,int len,int * copy))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863034"></a>

## SSL_CTX_sess_get_get_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 726 · prototype

```
SSL_SESSION * (*)(struct ssl_st * ssl,const unsigned char * data,int len,int * copy) SSL_CTX_sess_get_get_cb(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863035"></a>

## SSL_CTX_set_info_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 729 · prototype

```
void SSL_CTX_set_info_callback(SSL_CTX * ctx,void (* cb)(const SSL * ssl,int type,int val))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863036"></a>

## SSL_CTX_get_info_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 731 · prototype

```
void (*)(const SSL * ssl,int type,int val) SSL_CTX_get_info_callback(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863037"></a>

## SSL_CTX_set_client_cert_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 733 · prototype

```
void SSL_CTX_set_client_cert_cb(SSL_CTX * ctx,int (* client_cert_cb)(SSL * ssl,X509 ** x509,EVP_PKEY ** pkey))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863038"></a>

## SSL_CTX_get_client_cert_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 736 · prototype

```
int (*)(SSL * ssl,X509 ** x509,EVP_PKEY ** pkey) SSL_CTX_get_client_cert_cb(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863039"></a>

## SSL_CTX_set_client_cert_engine

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 739 · prototype

```
__owur int SSL_CTX_set_client_cert_engine(SSL_CTX * ctx,ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863040"></a>

## SSL_CTX_set_cookie_generate_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 741 · prototype

```
void SSL_CTX_set_cookie_generate_cb(SSL_CTX * ctx,int (* app_gen_cookie_cb)(SSL * ssl,unsigned char * cookie,unsigned int * cookie_len))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863041"></a>

## SSL_CTX_set_cookie_verify_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 747 · prototype

```
void SSL_CTX_set_cookie_verify_cb(SSL_CTX * ctx,int (* app_verify_cookie_cb)(SSL * ssl,const unsigned char * cookie,unsigned int cookie_len))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863042"></a>

## SSL_CTX_set_stateless_cookie_generate_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 754 · prototype

```
void SSL_CTX_set_stateless_cookie_generate_cb(SSL_CTX * ctx,int (* gen_stateless_cookie_cb)(SSL * ssl,unsigned char * cookie,size_t * cookie_len))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863043"></a>

## SSL_CTX_set_stateless_cookie_verify_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 759 · prototype

```
void SSL_CTX_set_stateless_cookie_verify_cb(SSL_CTX * ctx,int (* verify_stateless_cookie_cb)(SSL * ssl,const unsigned char * cookie,size_t cookie_len))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863044"></a>

## SSL_CTX_set_next_protos_advertised_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 770 · prototype

```
void SSL_CTX_set_next_protos_advertised_cb(SSL_CTX * s,SSL_CTX_npn_advertised_cb_func cb,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863045"></a>

## SSL_CTX_set_next_proto_select_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 781 · prototype

```
void SSL_CTX_set_next_proto_select_cb(SSL_CTX * s,SSL_CTX_npn_select_cb_func cb,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863046"></a>

## SSL_get0_next_proto_negotiated

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 786 · prototype

```
void SSL_get0_next_proto_negotiated(const SSL * s,const unsigned char ** data,unsigned * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863047"></a>

## SSL_select_next_proto

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 791 · prototype

```
__owur int SSL_select_next_proto(unsigned char ** out,unsigned char * outlen,const unsigned char * in,unsigned int inlen,const unsigned char * client,unsigned int client_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863048"></a>

## SSL_CTX_set_alpn_protos

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 800 · prototype

```
__owur int SSL_CTX_set_alpn_protos(SSL_CTX * ctx,const unsigned char * protos,unsigned int protos_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863049"></a>

## SSL_set_alpn_protos

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 802 · prototype

```
__owur int SSL_set_alpn_protos(SSL * ssl,const unsigned char * protos,unsigned int protos_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863050"></a>

## SSL_CTX_set_alpn_select_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 810 · prototype

```
void SSL_CTX_set_alpn_select_cb(SSL_CTX * ctx,SSL_CTX_alpn_select_cb_func cb,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863051"></a>

## SSL_get0_alpn_selected

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 813 · prototype

```
void SSL_get0_alpn_selected(const SSL * ssl,const unsigned char ** data,unsigned int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863052"></a>

## SSL_CTX_set_psk_client_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 829 · prototype

```
void SSL_CTX_set_psk_client_callback(SSL_CTX * ctx,SSL_psk_client_cb_func cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863053"></a>

## SSL_set_psk_client_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 830 · prototype

```
void SSL_set_psk_client_callback(SSL * ssl,SSL_psk_client_cb_func cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863054"></a>

## SSL_CTX_set_psk_server_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 836 · prototype

```
void SSL_CTX_set_psk_server_callback(SSL_CTX * ctx,SSL_psk_server_cb_func cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863055"></a>

## SSL_set_psk_server_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 837 · prototype

```
void SSL_set_psk_server_callback(SSL * ssl,SSL_psk_server_cb_func cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863056"></a>

## SSL_CTX_use_psk_identity_hint

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 839 · prototype

```
__owur int SSL_CTX_use_psk_identity_hint(SSL_CTX * ctx,const char * identity_hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863057"></a>

## SSL_use_psk_identity_hint

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 840 · prototype

```
__owur int SSL_use_psk_identity_hint(SSL * s,const char * identity_hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863058"></a>

## SSL_get_psk_identity_hint

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 841 · prototype

```
const char * SSL_get_psk_identity_hint(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863059"></a>

## SSL_get_psk_identity

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 842 · prototype

```
const char * SSL_get_psk_identity(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863060"></a>

## SSL_set_psk_find_session_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 854 · prototype

```
void SSL_set_psk_find_session_callback(SSL * s,SSL_psk_find_session_cb_func cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863061"></a>

## SSL_CTX_set_psk_find_session_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 855 · prototype

```
void SSL_CTX_set_psk_find_session_callback(SSL_CTX * ctx,SSL_psk_find_session_cb_func cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863062"></a>

## SSL_set_psk_use_session_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 857 · prototype

```
void SSL_set_psk_use_session_callback(SSL * s,SSL_psk_use_session_cb_func cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863063"></a>

## SSL_CTX_set_psk_use_session_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 858 · prototype

```
void SSL_CTX_set_psk_use_session_callback(SSL_CTX * ctx,SSL_psk_use_session_cb_func cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863064"></a>

## SSL_CTX_has_client_custom_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 863 · prototype

```
__owur int SSL_CTX_has_client_custom_ext(const SSL_CTX * ctx,unsigned int ext_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863065"></a>

## SSL_CTX_add_client_custom_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 866 · prototype

```
__owur int SSL_CTX_add_client_custom_ext(SSL_CTX * ctx,unsigned int ext_type,custom_ext_add_cb add_cb,custom_ext_free_cb free_cb,void * add_arg,custom_ext_parse_cb parse_cb,void * parse_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863066"></a>

## SSL_CTX_add_server_custom_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 874 · prototype

```
__owur int SSL_CTX_add_server_custom_ext(SSL_CTX * ctx,unsigned int ext_type,custom_ext_add_cb add_cb,custom_ext_free_cb free_cb,void * add_arg,custom_ext_parse_cb parse_cb,void * parse_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863067"></a>

## SSL_CTX_add_custom_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 882 · prototype

```
__owur int SSL_CTX_add_custom_ext(SSL_CTX * ctx,unsigned int ext_type,unsigned int context,SSL_custom_ext_add_cb_ex add_cb,SSL_custom_ext_free_cb_ex free_cb,void * add_arg,SSL_custom_ext_parse_cb_ex parse_cb,void * parse_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863068"></a>

## SSL_extension_supported

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 890 · prototype

```
__owur int SSL_extension_supported(unsigned int ext_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863069"></a>

## SSL_CTX_set_keylog_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 923 · prototype

```
void SSL_CTX_set_keylog_callback(SSL_CTX * ctx,SSL_CTX_keylog_cb_func cb)
```

Комментарий исходника

```
SSL_CTX_set_keylog_callback configures a callback to log key material. This
is intended for debugging use with tools like Wireshark. The cb function
should log line followed by a newline.
```

<a id="sym-1863070"></a>

## SSL_CTX_get_keylog_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 929 · prototype

```
SSL_CTX_keylog_cb_func SSL_CTX_get_keylog_callback(const SSL_CTX * ctx)
```

Комментарий исходника

```
SSL_CTX_get_keylog_callback returns the callback configured by
SSL_CTX_set_keylog_callback.
```

<a id="sym-1863071"></a>

## SSL_CTX_set_max_early_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 931 · prototype

```
int SSL_CTX_set_max_early_data(SSL_CTX * ctx,uint32_t max_early_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863072"></a>

## SSL_CTX_get_max_early_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 932 · prototype

```
uint32_t SSL_CTX_get_max_early_data(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863073"></a>

## SSL_set_max_early_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 933 · prototype

```
int SSL_set_max_early_data(SSL * s,uint32_t max_early_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863074"></a>

## SSL_get_max_early_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 934 · prototype

```
uint32_t SSL_get_max_early_data(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863075"></a>

## SSL_CTX_set_recv_max_early_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 935 · prototype

```
int SSL_CTX_set_recv_max_early_data(SSL_CTX * ctx,uint32_t recv_max_early_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863076"></a>

## SSL_CTX_get_recv_max_early_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 936 · prototype

```
uint32_t SSL_CTX_get_recv_max_early_data(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863077"></a>

## SSL_set_recv_max_early_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 937 · prototype

```
int SSL_set_recv_max_early_data(SSL * s,uint32_t recv_max_early_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863078"></a>

## SSL_get_recv_max_early_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 938 · prototype

```
uint32_t SSL_get_recv_max_early_data(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863079"></a>

## SSL_in_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1074 · prototype

```
int SSL_in_init(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863080"></a>

## SSL_in_before

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1075 · prototype

```
int SSL_in_before(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863081"></a>

## SSL_is_init_finished

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1076 · prototype

```
int SSL_is_init_finished(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863082"></a>

## SSL_get_finished

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1092 · prototype

```
size_t SSL_get_finished(const SSL * s,void * buf,size_t count)
```

Комментарий исходника

```
-
Obtain latest Finished message
  -- that we sent (SSL_get_finished)
  -- that we expected from peer (SSL_get_peer_finished).
Returns length (0 == no Finished so far), copies up to 'count' bytes.
```

<a id="sym-1863083"></a>

## SSL_get_peer_finished

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1093 · prototype

```
size_t SSL_get_peer_finished(const SSL * s,void * buf,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863084"></a>

## DECLARE_PEM_rw

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1127 · prototype

```
DECLARE_PEM_rw(SSL_SESSION,SSL_SESSION)
```

[Одноимённые определения макроса](macros.md#macro-350)

<a id="sym-1863085"></a>

## BIO_new_ssl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1506 · prototype

```
__owur BIO * BIO_new_ssl(SSL_CTX * ctx,int client)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863086"></a>

## BIO_new_ssl_connect

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1507 · prototype

```
__owur BIO * BIO_new_ssl_connect(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863087"></a>

## BIO_new_buffer_ssl_connect

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1508 · prototype

```
__owur BIO * BIO_new_buffer_ssl_connect(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863088"></a>

## BIO_ssl_copy_session_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1509 · prototype

```
__owur int BIO_ssl_copy_session_id(BIO * to,BIO * from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863089"></a>

## BIO_ssl_shutdown

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1510 · prototype

```
void BIO_ssl_shutdown(BIO * ssl_bio)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863090"></a>

## SSL_CTX_set_cipher_list

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1512 · prototype

```
__owur int SSL_CTX_set_cipher_list(SSL_CTX *,const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863091"></a>

## SSL_CTX_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1513 · prototype

```
__owur SSL_CTX * SSL_CTX_new(const SSL_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863092"></a>

## SSL_CTX_up_ref

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1514 · prototype

```
int SSL_CTX_up_ref(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863093"></a>

## SSL_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1515 · prototype

```
void SSL_CTX_free(SSL_CTX *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863094"></a>

## SSL_CTX_set_timeout

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1516 · prototype

```
__owur long SSL_CTX_set_timeout(SSL_CTX * ctx,long t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863095"></a>

## SSL_CTX_get_timeout

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1517 · prototype

```
__owur long SSL_CTX_get_timeout(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863096"></a>

## SSL_CTX_get_cert_store

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1518 · prototype

```
__owur X509_STORE * SSL_CTX_get_cert_store(const SSL_CTX *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863097"></a>

## SSL_CTX_set_cert_store

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1519 · prototype

```
void SSL_CTX_set_cert_store(SSL_CTX *,X509_STORE *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863098"></a>

## SSL_CTX_set1_cert_store

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1520 · prototype

```
void SSL_CTX_set1_cert_store(SSL_CTX *,X509_STORE *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863099"></a>

## SSL_want

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1521 · prototype

```
__owur int SSL_want(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863100"></a>

## SSL_clear

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1522 · prototype

```
__owur int SSL_clear(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863101"></a>

## SSL_CTX_flush_sessions

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1524 · prototype

```
void SSL_CTX_flush_sessions(SSL_CTX * ctx,long tm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863102"></a>

## SSL_get_current_cipher

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1526 · prototype

```
__owur const SSL_CIPHER * SSL_get_current_cipher(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863103"></a>

## SSL_get_pending_cipher

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1527 · prototype

```
__owur const SSL_CIPHER * SSL_get_pending_cipher(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863104"></a>

## SSL_CIPHER_get_bits

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1528 · prototype

```
__owur int SSL_CIPHER_get_bits(const SSL_CIPHER * c,int * alg_bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863105"></a>

## SSL_CIPHER_get_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1529 · prototype

```
__owur const char * SSL_CIPHER_get_version(const SSL_CIPHER * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863106"></a>

## SSL_CIPHER_get_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1530 · prototype

```
__owur const char * SSL_CIPHER_get_name(const SSL_CIPHER * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863107"></a>

## SSL_CIPHER_standard_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1531 · prototype

```
__owur const char * SSL_CIPHER_standard_name(const SSL_CIPHER * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863108"></a>

## OPENSSL_cipher_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1532 · prototype

```
__owur const char * OPENSSL_cipher_name(const char * rfc_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863109"></a>

## SSL_CIPHER_get_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1533 · prototype

```
__owur uint32_t SSL_CIPHER_get_id(const SSL_CIPHER * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863110"></a>

## SSL_CIPHER_get_protocol_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1534 · prototype

```
__owur uint16_t SSL_CIPHER_get_protocol_id(const SSL_CIPHER * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863111"></a>

## SSL_CIPHER_get_kx_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1535 · prototype

```
__owur int SSL_CIPHER_get_kx_nid(const SSL_CIPHER * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863112"></a>

## SSL_CIPHER_get_auth_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1536 · prototype

```
__owur int SSL_CIPHER_get_auth_nid(const SSL_CIPHER * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863113"></a>

## SSL_CIPHER_get_handshake_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1537 · prototype

```
__owur const EVP_MD * SSL_CIPHER_get_handshake_digest(const SSL_CIPHER * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863114"></a>

## SSL_CIPHER_is_aead

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1538 · prototype

```
__owur int SSL_CIPHER_is_aead(const SSL_CIPHER * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863115"></a>

## SSL_get_fd

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1540 · prototype

```
__owur int SSL_get_fd(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863116"></a>

## SSL_get_rfd

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1541 · prototype

```
__owur int SSL_get_rfd(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863117"></a>

## SSL_get_wfd

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1542 · prototype

```
__owur int SSL_get_wfd(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863118"></a>

## SSL_get_cipher_list

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1543 · prototype

```
__owur const char * SSL_get_cipher_list(const SSL * s,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863119"></a>

## SSL_get_shared_ciphers

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1544 · prototype

```
__owur char * SSL_get_shared_ciphers(const SSL * s,char * buf,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863120"></a>

## SSL_get_read_ahead

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1545 · prototype

```
__owur int SSL_get_read_ahead(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863121"></a>

## SSL_pending

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1546 · prototype

```
__owur int SSL_pending(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863122"></a>

## SSL_has_pending

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1547 · prototype

```
__owur int SSL_has_pending(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863123"></a>

## SSL_set_fd

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1549 · prototype

```
__owur int SSL_set_fd(SSL * s,int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863124"></a>

## SSL_set_rfd

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1550 · prototype

```
__owur int SSL_set_rfd(SSL * s,int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863125"></a>

## SSL_set_wfd

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1551 · prototype

```
__owur int SSL_set_wfd(SSL * s,int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863126"></a>

## SSL_set0_rbio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1553 · prototype

```
void SSL_set0_rbio(SSL * s,BIO * rbio)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863127"></a>

## SSL_set0_wbio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1554 · prototype

```
void SSL_set0_wbio(SSL * s,BIO * wbio)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863128"></a>

## SSL_set_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1555 · prototype

```
void SSL_set_bio(SSL * s,BIO * rbio,BIO * wbio)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863129"></a>

## SSL_get_rbio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1556 · prototype

```
__owur BIO * SSL_get_rbio(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863130"></a>

## SSL_get_wbio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1557 · prototype

```
__owur BIO * SSL_get_wbio(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863131"></a>

## SSL_set_cipher_list

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1558 · prototype

```
__owur int SSL_set_cipher_list(SSL * s,const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863132"></a>

## SSL_CTX_set_ciphersuites

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1559 · prototype

```
__owur int SSL_CTX_set_ciphersuites(SSL_CTX * ctx,const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863133"></a>

## SSL_set_ciphersuites

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1560 · prototype

```
__owur int SSL_set_ciphersuites(SSL * s,const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863134"></a>

## SSL_set_read_ahead

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1561 · prototype

```
void SSL_set_read_ahead(SSL * s,int yes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863135"></a>

## SSL_get_verify_mode

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1562 · prototype

```
__owur int SSL_get_verify_mode(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863136"></a>

## SSL_get_verify_depth

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1563 · prototype

```
__owur int SSL_get_verify_depth(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863137"></a>

## SSL_get_verify_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1564 · prototype

```
__owur SSL_verify_cb SSL_get_verify_callback(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863138"></a>

## SSL_set_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1565 · prototype

```
void SSL_set_verify(SSL * s,int mode,SSL_verify_cb callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863139"></a>

## SSL_set_verify_depth

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1566 · prototype

```
void SSL_set_verify_depth(SSL * s,int depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863140"></a>

## SSL_set_cert_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1567 · prototype

```
void SSL_set_cert_cb(SSL * s,int (* cb)(SSL * ssl,void * arg),void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863141"></a>

## SSL_use_RSAPrivateKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1569 · prototype

```
__owur int SSL_use_RSAPrivateKey(SSL * ssl,RSA * rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863142"></a>

## SSL_use_RSAPrivateKey_ASN1

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1570 · prototype

```
__owur int SSL_use_RSAPrivateKey_ASN1(SSL * ssl,const unsigned char * d,long len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863143"></a>

## SSL_use_PrivateKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1573 · prototype

```
__owur int SSL_use_PrivateKey(SSL * ssl,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863144"></a>

## SSL_use_PrivateKey_ASN1

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1574 · prototype

```
__owur int SSL_use_PrivateKey_ASN1(int pk,SSL * ssl,const unsigned char * d,long len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863145"></a>

## SSL_use_certificate

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1576 · prototype

```
__owur int SSL_use_certificate(SSL * ssl,X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863146"></a>

## SSL_use_certificate_ASN1

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1577 · prototype

```
__owur int SSL_use_certificate_ASN1(SSL * ssl,const unsigned char * d,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863147"></a>

## SSL_use_cert_and_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1578 · prototype

```
__owur int SSL_use_cert_and_key(SSL * ssl,X509 * x509,EVP_PKEY * privatekey,STACK_OF (X509)* chain,int override)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863148"></a>

## SSL_CTX_use_serverinfo

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1587 · prototype

```
__owur int SSL_CTX_use_serverinfo(SSL_CTX * ctx,const unsigned char * serverinfo,size_t serverinfo_length)
```

Комментарий исходника

```
Set serverinfo data for the current active cert.
```

<a id="sym-1863149"></a>

## SSL_CTX_use_serverinfo_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1589 · prototype

```
__owur int SSL_CTX_use_serverinfo_ex(SSL_CTX * ctx,unsigned int version,const unsigned char * serverinfo,size_t serverinfo_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863150"></a>

## SSL_CTX_use_serverinfo_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1592 · prototype

```
__owur int SSL_CTX_use_serverinfo_file(SSL_CTX * ctx,const char * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863151"></a>

## SSL_use_RSAPrivateKey_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1595 · prototype

```
__owur int SSL_use_RSAPrivateKey_file(SSL * ssl,const char * file,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863152"></a>

## SSL_use_PrivateKey_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1598 · prototype

```
__owur int SSL_use_PrivateKey_file(SSL * ssl,const char * file,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863153"></a>

## SSL_use_certificate_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1599 · prototype

```
__owur int SSL_use_certificate_file(SSL * ssl,const char * file,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863154"></a>

## SSL_CTX_use_RSAPrivateKey_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1602 · prototype

```
__owur int SSL_CTX_use_RSAPrivateKey_file(SSL_CTX * ctx,const char * file,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863155"></a>

## SSL_CTX_use_PrivateKey_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1605 · prototype

```
__owur int SSL_CTX_use_PrivateKey_file(SSL_CTX * ctx,const char * file,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863156"></a>

## SSL_CTX_use_certificate_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1607 · prototype

```
__owur int SSL_CTX_use_certificate_file(SSL_CTX * ctx,const char * file,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863157"></a>

## SSL_CTX_use_certificate_chain_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1610 · prototype

```
__owur int SSL_CTX_use_certificate_chain_file(SSL_CTX * ctx,const char * file)
```

Комментарий исходника

```
PEM type
```

<a id="sym-1863158"></a>

## SSL_use_certificate_chain_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1611 · prototype

```
__owur int SSL_use_certificate_chain_file(SSL * ssl,const char * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863159"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1612 · prototype

```
__owur STACK_OF(X509_NAME)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1863160"></a>

## SSL_add_file_cert_subjects_to_stack

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1613 · prototype

```
__owur int SSL_add_file_cert_subjects_to_stack(STACK_OF (X509_NAME)* stackCAs,const char * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863161"></a>

## SSL_add_dir_cert_subjects_to_stack

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1615 · prototype

```
int SSL_add_dir_cert_subjects_to_stack(STACK_OF (X509_NAME)* stackCAs,const char * dir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863162"></a>

## SSL_state_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1624 · prototype

```
__owur const char * SSL_state_string(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863163"></a>

## SSL_rstate_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1625 · prototype

```
__owur const char * SSL_rstate_string(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863164"></a>

## SSL_state_string_long

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1626 · prototype

```
__owur const char * SSL_state_string_long(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863165"></a>

## SSL_rstate_string_long

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1627 · prototype

```
__owur const char * SSL_rstate_string_long(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863166"></a>

## SSL_SESSION_get_time

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1628 · prototype

```
__owur long SSL_SESSION_get_time(const SSL_SESSION * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863167"></a>

## SSL_SESSION_set_time

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1629 · prototype

```
__owur long SSL_SESSION_set_time(SSL_SESSION * s,long t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863168"></a>

## SSL_SESSION_get_timeout

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1630 · prototype

```
__owur long SSL_SESSION_get_timeout(const SSL_SESSION * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863169"></a>

## SSL_SESSION_set_timeout

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1631 · prototype

```
__owur long SSL_SESSION_set_timeout(SSL_SESSION * s,long t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863170"></a>

## SSL_SESSION_get_protocol_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1632 · prototype

```
__owur int SSL_SESSION_get_protocol_version(const SSL_SESSION * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863171"></a>

## SSL_SESSION_set_protocol_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1633 · prototype

```
__owur int SSL_SESSION_set_protocol_version(SSL_SESSION * s,int version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863172"></a>

## SSL_SESSION_get0_hostname

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1635 · prototype

```
__owur const char * SSL_SESSION_get0_hostname(const SSL_SESSION * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863173"></a>

## SSL_SESSION_set1_hostname

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1636 · prototype

```
__owur int SSL_SESSION_set1_hostname(SSL_SESSION * s,const char * hostname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863174"></a>

## SSL_SESSION_get0_alpn_selected

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1637 · prototype

```
void SSL_SESSION_get0_alpn_selected(const SSL_SESSION * s,const unsigned char ** alpn,size_t * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863175"></a>

## SSL_SESSION_set1_alpn_selected

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1640 · prototype

```
__owur int SSL_SESSION_set1_alpn_selected(SSL_SESSION * s,const unsigned char * alpn,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863176"></a>

## SSL_SESSION_get0_cipher

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1643 · prototype

```
__owur const SSL_CIPHER * SSL_SESSION_get0_cipher(const SSL_SESSION * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863177"></a>

## SSL_SESSION_set_cipher

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1644 · prototype

```
__owur int SSL_SESSION_set_cipher(SSL_SESSION * s,const SSL_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863178"></a>

## SSL_SESSION_has_ticket

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1645 · prototype

```
__owur int SSL_SESSION_has_ticket(const SSL_SESSION * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863179"></a>

## SSL_SESSION_get_ticket_lifetime_hint

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1646 · prototype

```
__owur unsigned long SSL_SESSION_get_ticket_lifetime_hint(const SSL_SESSION * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863180"></a>

## SSL_SESSION_get0_ticket

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1647 · prototype

```
void SSL_SESSION_get0_ticket(const SSL_SESSION * s,const unsigned char ** tick,size_t * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863181"></a>

## SSL_SESSION_get_max_early_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1649 · prototype

```
__owur uint32_t SSL_SESSION_get_max_early_data(const SSL_SESSION * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863182"></a>

## SSL_SESSION_set_max_early_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1650 · prototype

```
__owur int SSL_SESSION_set_max_early_data(SSL_SESSION * s,uint32_t max_early_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863183"></a>

## SSL_copy_session_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1652 · prototype

```
__owur int SSL_copy_session_id(SSL * to,const SSL * from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863184"></a>

## SSL_SESSION_get0_peer

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1653 · prototype

```
__owur X509 * SSL_SESSION_get0_peer(SSL_SESSION * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863185"></a>

## SSL_SESSION_set1_id_context

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1654 · prototype

```
__owur int SSL_SESSION_set1_id_context(SSL_SESSION * s,const unsigned char * sid_ctx,unsigned int sid_ctx_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863186"></a>

## SSL_SESSION_set1_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1657 · prototype

```
__owur int SSL_SESSION_set1_id(SSL_SESSION * s,const unsigned char * sid,unsigned int sid_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863187"></a>

## SSL_SESSION_is_resumable

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1659 · prototype

```
__owur int SSL_SESSION_is_resumable(const SSL_SESSION * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863188"></a>

## SSL_SESSION_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1661 · prototype

```
__owur SSL_SESSION * SSL_SESSION_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863189"></a>

## SSL_SESSION_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1662 · prototype

```
__owur SSL_SESSION * SSL_SESSION_dup(SSL_SESSION * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863190"></a>

## SSL_SESSION_get_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1663 · prototype

```
const unsigned char * SSL_SESSION_get_id(const SSL_SESSION * s,unsigned int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863191"></a>

## SSL_SESSION_get0_id_context

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1665 · prototype

```
const unsigned char * SSL_SESSION_get0_id_context(const SSL_SESSION * s,unsigned int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863192"></a>

## SSL_SESSION_get_compress_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1667 · prototype

```
__owur unsigned int SSL_SESSION_get_compress_id(const SSL_SESSION * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863193"></a>

## SSL_SESSION_print_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1669 · prototype

```
int SSL_SESSION_print_fp(FILE * fp,const SSL_SESSION * ses)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863194"></a>

## SSL_SESSION_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1671 · prototype

```
int SSL_SESSION_print(BIO * fp,const SSL_SESSION * ses)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863195"></a>

## SSL_SESSION_print_keylog

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1672 · prototype

```
int SSL_SESSION_print_keylog(BIO * bp,const SSL_SESSION * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863196"></a>

## SSL_SESSION_up_ref

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1673 · prototype

```
int SSL_SESSION_up_ref(SSL_SESSION * ses)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863197"></a>

## SSL_SESSION_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1674 · prototype

```
void SSL_SESSION_free(SSL_SESSION * ses)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863198"></a>

## i2d_SSL_SESSION

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1675 · prototype

```
__owur int i2d_SSL_SESSION(SSL_SESSION * in,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863199"></a>

## SSL_set_session

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1676 · prototype

```
__owur int SSL_set_session(SSL * to,SSL_SESSION * session)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863200"></a>

## SSL_CTX_add_session

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1677 · prototype

```
int SSL_CTX_add_session(SSL_CTX * ctx,SSL_SESSION * session)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863201"></a>

## SSL_CTX_remove_session

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1678 · prototype

```
int SSL_CTX_remove_session(SSL_CTX * ctx,SSL_SESSION * session)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863202"></a>

## SSL_CTX_set_generate_session_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1679 · prototype

```
__owur int SSL_CTX_set_generate_session_id(SSL_CTX * ctx,GEN_SESSION_CB cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863203"></a>

## SSL_set_generate_session_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1680 · prototype

```
__owur int SSL_set_generate_session_id(SSL * s,GEN_SESSION_CB cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863204"></a>

## SSL_has_matching_session_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1681 · prototype

```
__owur int SSL_has_matching_session_id(const SSL * s,const unsigned char * id,unsigned int id_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863205"></a>

## d2i_SSL_SESSION

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1684 · prototype

```
SSL_SESSION * d2i_SSL_SESSION(SSL_SESSION ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863206"></a>

## SSL_get_peer_certificate

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1688 · prototype

```
__owur X509 * SSL_get_peer_certificate(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863207"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1691 · prototype

```
__owur STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1863208"></a>

## SSL_CTX_get_verify_mode

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1693 · prototype

```
__owur int SSL_CTX_get_verify_mode(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863209"></a>

## SSL_CTX_get_verify_depth

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1694 · prototype

```
__owur int SSL_CTX_get_verify_depth(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863210"></a>

## SSL_CTX_get_verify_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1695 · prototype

```
__owur SSL_verify_cb SSL_CTX_get_verify_callback(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863211"></a>

## SSL_CTX_set_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1696 · prototype

```
void SSL_CTX_set_verify(SSL_CTX * ctx,int mode,SSL_verify_cb callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863212"></a>

## SSL_CTX_set_verify_depth

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1697 · prototype

```
void SSL_CTX_set_verify_depth(SSL_CTX * ctx,int depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863213"></a>

## SSL_CTX_set_cert_verify_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1698 · prototype

```
void SSL_CTX_set_cert_verify_callback(SSL_CTX * ctx,int (* cb)(X509_STORE_CTX *,void *),void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863214"></a>

## SSL_CTX_set_cert_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1701 · prototype

```
void SSL_CTX_set_cert_cb(SSL_CTX * c,int (* cb)(SSL * ssl,void * arg),void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863215"></a>

## SSL_CTX_use_RSAPrivateKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1704 · prototype

```
__owur int SSL_CTX_use_RSAPrivateKey(SSL_CTX * ctx,RSA * rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863216"></a>

## SSL_CTX_use_RSAPrivateKey_ASN1

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1705 · prototype

```
__owur int SSL_CTX_use_RSAPrivateKey_ASN1(SSL_CTX * ctx,const unsigned char * d,long len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863217"></a>

## SSL_CTX_use_PrivateKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1708 · prototype

```
__owur int SSL_CTX_use_PrivateKey(SSL_CTX * ctx,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863218"></a>

## SSL_CTX_use_PrivateKey_ASN1

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1709 · prototype

```
__owur int SSL_CTX_use_PrivateKey_ASN1(int pk,SSL_CTX * ctx,const unsigned char * d,long len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863219"></a>

## SSL_CTX_use_certificate

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1711 · prototype

```
__owur int SSL_CTX_use_certificate(SSL_CTX * ctx,X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863220"></a>

## SSL_CTX_use_certificate_ASN1

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1712 · prototype

```
__owur int SSL_CTX_use_certificate_ASN1(SSL_CTX * ctx,int len,const unsigned char * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863221"></a>

## SSL_CTX_use_cert_and_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1714 · prototype

```
__owur int SSL_CTX_use_cert_and_key(SSL_CTX * ctx,X509 * x509,EVP_PKEY * privatekey,STACK_OF (X509)* chain,int override)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863222"></a>

## SSL_CTX_set_default_passwd_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1717 · prototype

```
void SSL_CTX_set_default_passwd_cb(SSL_CTX * ctx,pem_password_cb * cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863223"></a>

## SSL_CTX_set_default_passwd_cb_userdata

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1718 · prototype

```
void SSL_CTX_set_default_passwd_cb_userdata(SSL_CTX * ctx,void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863224"></a>

## SSL_CTX_get_default_passwd_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1719 · prototype

```
pem_password_cb * SSL_CTX_get_default_passwd_cb(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863225"></a>

## SSL_CTX_get_default_passwd_cb_userdata

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1720 · prototype

```
void * SSL_CTX_get_default_passwd_cb_userdata(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863226"></a>

## SSL_set_default_passwd_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1721 · prototype

```
void SSL_set_default_passwd_cb(SSL * s,pem_password_cb * cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863227"></a>

## SSL_set_default_passwd_cb_userdata

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1722 · prototype

```
void SSL_set_default_passwd_cb_userdata(SSL * s,void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863228"></a>

## SSL_get_default_passwd_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1723 · prototype

```
pem_password_cb * SSL_get_default_passwd_cb(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863229"></a>

## SSL_get_default_passwd_cb_userdata

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1724 · prototype

```
void * SSL_get_default_passwd_cb_userdata(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863230"></a>

## SSL_CTX_check_private_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1726 · prototype

```
__owur int SSL_CTX_check_private_key(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863231"></a>

## SSL_check_private_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1727 · prototype

```
__owur int SSL_check_private_key(const SSL * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863232"></a>

## SSL_CTX_set_session_id_context

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1729 · prototype

```
__owur int SSL_CTX_set_session_id_context(SSL_CTX * ctx,const unsigned char * sid_ctx,unsigned int sid_ctx_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863233"></a>

## SSL_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1733 · prototype

```
SSL * SSL_new(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863234"></a>

## SSL_up_ref

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1734 · prototype

```
int SSL_up_ref(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863235"></a>

## SSL_is_dtls

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1735 · prototype

```
int SSL_is_dtls(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863236"></a>

## SSL_set_session_id_context

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1736 · prototype

```
__owur int SSL_set_session_id_context(SSL * ssl,const unsigned char * sid_ctx,unsigned int sid_ctx_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863237"></a>

## SSL_CTX_set_purpose

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1739 · prototype

```
__owur int SSL_CTX_set_purpose(SSL_CTX * ctx,int purpose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863238"></a>

## SSL_set_purpose

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1740 · prototype

```
__owur int SSL_set_purpose(SSL * ssl,int purpose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863239"></a>

## SSL_CTX_set_trust

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1741 · prototype

```
__owur int SSL_CTX_set_trust(SSL_CTX * ctx,int trust)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863240"></a>

## SSL_set_trust

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1742 · prototype

```
__owur int SSL_set_trust(SSL * ssl,int trust)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863241"></a>

## SSL_set1_host

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1744 · prototype

```
__owur int SSL_set1_host(SSL * s,const char * hostname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863242"></a>

## SSL_add1_host

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1745 · prototype

```
__owur int SSL_add1_host(SSL * s,const char * hostname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863243"></a>

## SSL_get0_peername

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1746 · prototype

```
__owur const char * SSL_get0_peername(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863244"></a>

## SSL_set_hostflags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1747 · prototype

```
void SSL_set_hostflags(SSL * s,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863245"></a>

## SSL_CTX_dane_enable

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1749 · prototype

```
__owur int SSL_CTX_dane_enable(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863246"></a>

## SSL_CTX_dane_mtype_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1750 · prototype

```
__owur int SSL_CTX_dane_mtype_set(SSL_CTX * ctx,const EVP_MD * md,uint8_t mtype,uint8_t ord)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863247"></a>

## SSL_dane_enable

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1752 · prototype

```
__owur int SSL_dane_enable(SSL * s,const char * basedomain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863248"></a>

## SSL_dane_tlsa_add

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1753 · prototype

```
__owur int SSL_dane_tlsa_add(SSL * s,uint8_t usage,uint8_t selector,uint8_t mtype,unsigned const char * data,size_t dlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863249"></a>

## SSL_get0_dane_authority

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1755 · prototype

```
__owur int SSL_get0_dane_authority(SSL * s,X509 ** mcert,EVP_PKEY ** mspki)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863250"></a>

## SSL_get0_dane_tlsa

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1756 · prototype

```
__owur int SSL_get0_dane_tlsa(SSL * s,uint8_t * usage,uint8_t * selector,uint8_t * mtype,unsigned const char ** data,size_t * dlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863251"></a>

## SSL_get0_dane

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1763 · prototype

```
SSL_DANE * SSL_get0_dane(SSL * ssl)
```

Комментарий исходника

```
Bridge opacity barrier between libcrypt and libssl, also needed to support
offline testing in test/danetest.c
```

<a id="sym-1863252"></a>

## SSL_CTX_dane_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1767 · prototype

```
unsigned long SSL_CTX_dane_set_flags(SSL_CTX * ctx,unsigned long flags)
```

Комментарий исходника

```
DANE flags
```

<a id="sym-1863253"></a>

## SSL_CTX_dane_clear_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1768 · prototype

```
unsigned long SSL_CTX_dane_clear_flags(SSL_CTX * ctx,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863254"></a>

## SSL_dane_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1769 · prototype

```
unsigned long SSL_dane_set_flags(SSL * ssl,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863255"></a>

## SSL_dane_clear_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1770 · prototype

```
unsigned long SSL_dane_clear_flags(SSL * ssl,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863256"></a>

## SSL_CTX_set1_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1772 · prototype

```
__owur int SSL_CTX_set1_param(SSL_CTX * ctx,X509_VERIFY_PARAM * vpm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863257"></a>

## SSL_set1_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1773 · prototype

```
__owur int SSL_set1_param(SSL * ssl,X509_VERIFY_PARAM * vpm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863258"></a>

## SSL_CTX_get0_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1775 · prototype

```
__owur X509_VERIFY_PARAM * SSL_CTX_get0_param(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863259"></a>

## SSL_get0_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1776 · prototype

```
__owur X509_VERIFY_PARAM * SSL_get0_param(SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863260"></a>

## SSL_CTX_set_srp_username

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1779 · prototype

```
int SSL_CTX_set_srp_username(SSL_CTX * ctx,char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863261"></a>

## SSL_CTX_set_srp_password

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1780 · prototype

```
int SSL_CTX_set_srp_password(SSL_CTX * ctx,char * password)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863262"></a>

## SSL_CTX_set_srp_strength

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1781 · prototype

```
int SSL_CTX_set_srp_strength(SSL_CTX * ctx,int strength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863263"></a>

## SSL_CTX_set_srp_client_pwd_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1782 · prototype

```
int SSL_CTX_set_srp_client_pwd_callback(SSL_CTX * ctx,char * (* cb)(SSL *,void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863264"></a>

## SSL_CTX_set_srp_verify_param_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1784 · prototype

```
int SSL_CTX_set_srp_verify_param_callback(SSL_CTX * ctx,int (* cb)(SSL *,void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863265"></a>

## SSL_CTX_set_srp_username_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1786 · prototype

```
int SSL_CTX_set_srp_username_callback(SSL_CTX * ctx,int (* cb)(SSL *,int *,void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863266"></a>

## SSL_CTX_set_srp_cb_arg

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1788 · prototype

```
int SSL_CTX_set_srp_cb_arg(SSL_CTX * ctx,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863267"></a>

## SSL_set_srp_server_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1790 · prototype

```
int SSL_set_srp_server_param(SSL * s,const BIGNUM * N,const BIGNUM * g,BIGNUM * sa,BIGNUM * v,char * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863268"></a>

## SSL_set_srp_server_param_pw

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1792 · prototype

```
int SSL_set_srp_server_param_pw(SSL * s,const char * user,const char * pass,const char * grp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863269"></a>

## SSL_get_srp_g

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1795 · prototype

```
__owur BIGNUM * SSL_get_srp_g(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863270"></a>

## SSL_get_srp_N

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1796 · prototype

```
__owur BIGNUM * SSL_get_srp_N(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863271"></a>

## SSL_get_srp_username

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1798 · prototype

```
__owur char * SSL_get_srp_username(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863272"></a>

## SSL_get_srp_userinfo

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1799 · prototype

```
__owur char * SSL_get_srp_userinfo(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863273"></a>

## SSL_CTX_set_client_hello_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1811 · prototype

```
void SSL_CTX_set_client_hello_cb(SSL_CTX * c,SSL_client_hello_cb_fn cb,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863274"></a>

## SSL_client_hello_isv2

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1813 · prototype

```
int SSL_client_hello_isv2(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863275"></a>

## SSL_client_hello_get0_legacy_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1814 · prototype

```
unsigned int SSL_client_hello_get0_legacy_version(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863276"></a>

## SSL_client_hello_get0_random

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1815 · prototype

```
size_t SSL_client_hello_get0_random(SSL * s,const unsigned char ** out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863277"></a>

## SSL_client_hello_get0_session_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1816 · prototype

```
size_t SSL_client_hello_get0_session_id(SSL * s,const unsigned char ** out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863278"></a>

## SSL_client_hello_get0_ciphers

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1817 · prototype

```
size_t SSL_client_hello_get0_ciphers(SSL * s,const unsigned char ** out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863279"></a>

## SSL_client_hello_get0_compression_methods

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1818 · prototype

```
size_t SSL_client_hello_get0_compression_methods(SSL * s,const unsigned char ** out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863280"></a>

## SSL_client_hello_get1_extensions_present

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1820 · prototype

```
int SSL_client_hello_get1_extensions_present(SSL * s,int ** out,size_t * outlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863281"></a>

## SSL_client_hello_get0_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1821 · prototype

```
int SSL_client_hello_get0_ext(SSL * s,unsigned int type,const unsigned char ** out,size_t * outlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863282"></a>

## SSL_certs_clear

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1824 · prototype

```
void SSL_certs_clear(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863283"></a>

## SSL_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1825 · prototype

```
void SSL_free(SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863284"></a>

## SSL_waiting_for_async

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1830 · prototype

```
__owur int SSL_waiting_for_async(SSL * s)
```

Комментарий исходника

```
Windows application developer has to include windows.h to use these.
```

<a id="sym-1863285"></a>

## SSL_get_all_async_fds

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1831 · prototype

```
__owur int SSL_get_all_async_fds(SSL * s,OSSL_ASYNC_FD * fds,size_t * numfds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863286"></a>

## SSL_get_changed_async_fds

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1832 · prototype

```
__owur int SSL_get_changed_async_fds(SSL * s,OSSL_ASYNC_FD * addfd,size_t * numaddfds,OSSL_ASYNC_FD * delfd,size_t * numdelfds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863287"></a>

## SSL_accept

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1836 · prototype

```
__owur int SSL_accept(SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863288"></a>

## SSL_stateless

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1837 · prototype

```
__owur int SSL_stateless(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863289"></a>

## SSL_connect

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1838 · prototype

```
__owur int SSL_connect(SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863290"></a>

## SSL_read

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1839 · prototype

```
__owur int SSL_read(SSL * ssl,void * buf,int num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863291"></a>

## SSL_read_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1840 · prototype

```
__owur int SSL_read_ex(SSL * ssl,void * buf,size_t num,size_t * readbytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863292"></a>

## SSL_read_early_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1846 · prototype

```
__owur int SSL_read_early_data(SSL * s,void * buf,size_t num,size_t * readbytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863293"></a>

## SSL_peek

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1848 · prototype

```
__owur int SSL_peek(SSL * ssl,void * buf,int num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863294"></a>

## SSL_peek_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1849 · prototype

```
__owur int SSL_peek_ex(SSL * ssl,void * buf,size_t num,size_t * readbytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863295"></a>

## SSL_write

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1850 · prototype

```
__owur int SSL_write(SSL * ssl,const void * buf,int num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863296"></a>

## SSL_write_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1851 · prototype

```
__owur int SSL_write_ex(SSL * s,const void * buf,size_t num,size_t * written)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863297"></a>

## SSL_write_early_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1852 · prototype

```
__owur int SSL_write_early_data(SSL * s,const void * buf,size_t num,size_t * written)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863298"></a>

## SSL_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1854 · prototype

```
long SSL_ctrl(SSL * ssl,int cmd,long larg,void * parg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863299"></a>

## SSL_callback_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1855 · prototype

```
long SSL_callback_ctrl(SSL *,int,void (*)(void))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863300"></a>

## SSL_CTX_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1856 · prototype

```
long SSL_CTX_ctrl(SSL_CTX * ctx,int cmd,long larg,void * parg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863301"></a>

## SSL_CTX_callback_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1857 · prototype

```
long SSL_CTX_callback_ctrl(SSL_CTX *,int,void (*)(void))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863302"></a>

## SSL_get_early_data_status

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1863 · prototype

```
__owur int SSL_get_early_data_status(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863303"></a>

## SSL_get_error

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1865 · prototype

```
__owur int SSL_get_error(const SSL * s,int ret_code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863304"></a>

## SSL_get_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1866 · prototype

```
__owur const char * SSL_get_version(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863305"></a>

## SSL_CTX_set_ssl_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1869 · prototype

```
__owur int SSL_CTX_set_ssl_version(SSL_CTX * ctx,const SSL_METHOD * meth)
```

Комментарий исходника

```
This sets the 'default' SSL version that SSL_new() will create
```

<a id="sym-1863306"></a>

## DEPRECATEDIN_1_1_0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1873 · prototype

```
__owur const SSL_METHOD * SSLv3_method (void) DEPRECATEDIN_1_1_0(__owur const SSL_METHOD * SSLv3_server_method (void))
```

[Одноимённые определения макроса](macros.md#macro-461)

<a id="sym-1863307"></a>

## TLS_server_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1883 · prototype

```
__owur const SSL_METHOD * TLS_server_method(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863308"></a>

## TLS_client_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1884 · prototype

```
__owur const SSL_METHOD * TLS_client_method(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863309"></a>

## DEPRECATEDIN_1_1_0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1888 · prototype

```
__owur const SSL_METHOD * TLSv1_method (void) DEPRECATEDIN_1_1_0(__owur const SSL_METHOD * TLSv1_server_method (void))
```

[Одноимённые определения макроса](macros.md#macro-461)

<a id="sym-1863310"></a>

## DTLS_server_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1918 · prototype

```
__owur const SSL_METHOD * DTLS_server_method(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863311"></a>

## DTLS_client_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1919 · prototype

```
__owur const SSL_METHOD * DTLS_client_method(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863312"></a>

## DTLS_get_data_mtu

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1921 · prototype

```
__owur size_t DTLS_get_data_mtu(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863313"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1923 · prototype

```
__owur STACK_OF(SSL_CIPHER)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1863314"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1924 · prototype

```
__owur STACK_OF(SSL_CIPHER)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1863315"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1925 · prototype

```
__owur STACK_OF(SSL_CIPHER)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1863316"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1926 · prototype

```
__owur STACK_OF(SSL_CIPHER)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1863317"></a>

## SSL_do_handshake

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1928 · prototype

```
__owur int SSL_do_handshake(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863318"></a>

## SSL_key_update

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1929 · prototype

```
int SSL_key_update(SSL * s,int updatetype)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863319"></a>

## SSL_get_key_update_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1930 · prototype

```
int SSL_get_key_update_type(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863320"></a>

## SSL_renegotiate

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1931 · prototype

```
int SSL_renegotiate(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863321"></a>

## SSL_renegotiate_abbreviated

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1932 · prototype

```
int SSL_renegotiate_abbreviated(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863322"></a>

## SSL_renegotiate_pending

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1933 · prototype

```
__owur int SSL_renegotiate_pending(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863323"></a>

## SSL_shutdown

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1934 · prototype

```
int SSL_shutdown(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863324"></a>

## SSL_verify_client_post_handshake

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1935 · prototype

```
__owur int SSL_verify_client_post_handshake(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863325"></a>

## SSL_CTX_set_post_handshake_auth

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1936 · prototype

```
void SSL_CTX_set_post_handshake_auth(SSL_CTX * ctx,int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863326"></a>

## SSL_set_post_handshake_auth

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1937 · prototype

```
void SSL_set_post_handshake_auth(SSL * s,int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863327"></a>

## SSL_CTX_get_ssl_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1939 · prototype

```
__owur const SSL_METHOD * SSL_CTX_get_ssl_method(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863328"></a>

## SSL_get_ssl_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1940 · prototype

```
__owur const SSL_METHOD * SSL_get_ssl_method(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863329"></a>

## SSL_set_ssl_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1941 · prototype

```
__owur int SSL_set_ssl_method(SSL * s,const SSL_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863330"></a>

## SSL_alert_type_string_long

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1942 · prototype

```
__owur const char * SSL_alert_type_string_long(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863331"></a>

## SSL_alert_type_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1943 · prototype

```
__owur const char * SSL_alert_type_string(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863332"></a>

## SSL_alert_desc_string_long

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1944 · prototype

```
__owur const char * SSL_alert_desc_string_long(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863333"></a>

## SSL_alert_desc_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1945 · prototype

```
__owur const char * SSL_alert_desc_string(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863334"></a>

## SSL_set0_CA_list

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1947 · prototype

```
void SSL_set0_CA_list(SSL * s,STACK_OF (X509_NAME)* name_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863335"></a>

## SSL_CTX_set0_CA_list

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1948 · prototype

```
void SSL_CTX_set0_CA_list(SSL_CTX * ctx,STACK_OF (X509_NAME)* name_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863336"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1949 · prototype

```
__owur const STACK_OF(X509_NAME)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1863337"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1950 · prototype

```
__owur const STACK_OF(X509_NAME)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1863338"></a>

## SSL_add1_to_CA_list

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1951 · prototype

```
__owur int SSL_add1_to_CA_list(SSL * ssl,const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863339"></a>

## SSL_CTX_add1_to_CA_list

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1952 · prototype

```
__owur int SSL_CTX_add1_to_CA_list(SSL_CTX * ctx,const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863340"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1953 · prototype

```
__owur const STACK_OF(X509_NAME)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1863341"></a>

## SSL_set_client_CA_list

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1955 · prototype

```
void SSL_set_client_CA_list(SSL * s,STACK_OF (X509_NAME)* name_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863342"></a>

## SSL_CTX_set_client_CA_list

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1956 · prototype

```
void SSL_CTX_set_client_CA_list(SSL_CTX * ctx,STACK_OF (X509_NAME)* name_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863343"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1957 · prototype

```
__owur STACK_OF(X509_NAME)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1863344"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1958 · prototype

```
__owur STACK_OF(X509_NAME)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1863345"></a>

## SSL_add_client_CA

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1959 · prototype

```
__owur int SSL_add_client_CA(SSL * ssl,X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863346"></a>

## SSL_CTX_add_client_CA

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1960 · prototype

```
__owur int SSL_CTX_add_client_CA(SSL_CTX * ctx,X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863347"></a>

## SSL_set_connect_state

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1962 · prototype

```
void SSL_set_connect_state(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863348"></a>

## SSL_set_accept_state

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1963 · prototype

```
void SSL_set_accept_state(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863349"></a>

## SSL_get_default_timeout

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1965 · prototype

```
__owur long SSL_get_default_timeout(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863350"></a>

## SSL_CIPHER_description

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1971 · prototype

```
__owur char * SSL_CIPHER_description(const SSL_CIPHER *,char * buf,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863351"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1972 · prototype

```
__owur STACK_OF(X509_NAME)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1863352"></a>

## SSL_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1974 · prototype

```
__owur SSL * SSL_dup(SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863353"></a>

## SSL_get_certificate

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1976 · prototype

```
__owur X509 * SSL_get_certificate(const SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863354"></a>

## SSL_get_privatekey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1980 · prototype

```
struct:evp_pkey_st * SSL_get_privatekey(const SSL * ssl)
```

Комментарий исходника

```
EVP_PKEY
```

<a id="sym-1863355"></a>

## SSL_CTX_get0_certificate

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1982 · prototype

```
__owur X509 * SSL_CTX_get0_certificate(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863356"></a>

## SSL_CTX_get0_privatekey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1983 · prototype

```
__owur EVP_PKEY * SSL_CTX_get0_privatekey(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863357"></a>

## SSL_CTX_set_quiet_shutdown

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1985 · prototype

```
void SSL_CTX_set_quiet_shutdown(SSL_CTX * ctx,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863358"></a>

## SSL_CTX_get_quiet_shutdown

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1986 · prototype

```
__owur int SSL_CTX_get_quiet_shutdown(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863359"></a>

## SSL_set_quiet_shutdown

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1987 · prototype

```
void SSL_set_quiet_shutdown(SSL * ssl,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863360"></a>

## SSL_get_quiet_shutdown

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1988 · prototype

```
__owur int SSL_get_quiet_shutdown(const SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863361"></a>

## SSL_set_shutdown

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1989 · prototype

```
void SSL_set_shutdown(SSL * ssl,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863362"></a>

## SSL_get_shutdown

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1990 · prototype

```
__owur int SSL_get_shutdown(const SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863363"></a>

## SSL_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1991 · prototype

```
__owur int SSL_version(const SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863364"></a>

## SSL_client_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1992 · prototype

```
__owur int SSL_client_version(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863365"></a>

## SSL_CTX_set_default_verify_paths

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1993 · prototype

```
__owur int SSL_CTX_set_default_verify_paths(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863366"></a>

## SSL_CTX_set_default_verify_dir

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1994 · prototype

```
__owur int SSL_CTX_set_default_verify_dir(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863367"></a>

## SSL_CTX_set_default_verify_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1995 · prototype

```
__owur int SSL_CTX_set_default_verify_file(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863368"></a>

## SSL_CTX_load_verify_locations

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1996 · prototype

```
__owur int SSL_CTX_load_verify_locations(SSL_CTX * ctx,const char * CAfile,const char * CApath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863369"></a>

## SSL_get_session

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 1999 · prototype

```
__owur SSL_SESSION * SSL_get_session(const SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863370"></a>

## SSL_get1_session

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2000 · prototype

```
__owur SSL_SESSION * SSL_get1_session(SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863371"></a>

## SSL_get_SSL_CTX

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2001 · prototype

```
__owur SSL_CTX * SSL_get_SSL_CTX(const SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863372"></a>

## SSL_set_SSL_CTX

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2002 · prototype

```
SSL_CTX * SSL_set_SSL_CTX(SSL * ssl,SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863373"></a>

## SSL_set_info_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2003 · prototype

```
void SSL_set_info_callback(SSL * ssl,void (* cb)(const SSL * ssl,int type,int val))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863374"></a>

## SSL_get_info_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2005 · prototype

```
void (*)(const SSL * ssl,int type,int val) SSL_get_info_callback(const SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863375"></a>

## SSL_get_state

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2007 · prototype

```
__owur OSSL_HANDSHAKE_STATE SSL_get_state(const SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863376"></a>

## SSL_set_verify_result

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2009 · prototype

```
void SSL_set_verify_result(SSL * ssl,long v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863377"></a>

## SSL_get_verify_result

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2010 · prototype

```
__owur long SSL_get_verify_result(const SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863378"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2011 · prototype

```
__owur STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1863379"></a>

## SSL_get_client_random

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2013 · prototype

```
__owur size_t SSL_get_client_random(const SSL * ssl,unsigned char * out,size_t outlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863380"></a>

## SSL_get_server_random

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2015 · prototype

```
__owur size_t SSL_get_server_random(const SSL * ssl,unsigned char * out,size_t outlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863381"></a>

## SSL_SESSION_get_master_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2017 · prototype

```
__owur size_t SSL_SESSION_get_master_key(const SSL_SESSION * sess,unsigned char * out,size_t outlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863382"></a>

## SSL_SESSION_set1_master_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2019 · prototype

```
__owur int SSL_SESSION_set1_master_key(SSL_SESSION * sess,const unsigned char * in,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863383"></a>

## SSL_SESSION_get_max_fragment_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2021 · prototype

```
uint8_t SSL_SESSION_get_max_fragment_length(const SSL_SESSION * sess)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863384"></a>

## SSL_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2025 · prototype

```
__owur int SSL_set_ex_data(SSL * ssl,int idx,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863385"></a>

## SSL_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2026 · prototype

```
void * SSL_get_ex_data(const SSL * ssl,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863386"></a>

## SSL_SESSION_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2029 · prototype

```
__owur int SSL_SESSION_set_ex_data(SSL_SESSION * ss,int idx,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863387"></a>

## SSL_SESSION_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2030 · prototype

```
void * SSL_SESSION_get_ex_data(const SSL_SESSION * ss,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863388"></a>

## SSL_CTX_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2033 · prototype

```
__owur int SSL_CTX_set_ex_data(SSL_CTX * ssl,int idx,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863389"></a>

## SSL_CTX_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2034 · prototype

```
void * SSL_CTX_get_ex_data(const SSL_CTX * ssl,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863390"></a>

## SSL_get_ex_data_X509_STORE_CTX_idx

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2036 · prototype

```
__owur int SSL_get_ex_data_X509_STORE_CTX_idx(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863391"></a>

## SSL_CTX_set_default_read_buffer_len

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2075 · prototype

```
void SSL_CTX_set_default_read_buffer_len(SSL_CTX * ctx,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863392"></a>

## SSL_set_default_read_buffer_len

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2076 · prototype

```
void SSL_set_default_read_buffer_len(SSL * s,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863393"></a>

## SSL_CTX_set_tmp_dh_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2080 · prototype

```
void SSL_CTX_set_tmp_dh_callback(SSL_CTX * ctx,DH * (* dh)(SSL * ssl,int is_export,int keylength))
```

Комментарий исходника

```
NB: the |keylength| is only applicable when is_export is true
```

<a id="sym-1863394"></a>

## SSL_set_tmp_dh_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2083 · prototype

```
void SSL_set_tmp_dh_callback(SSL * ssl,DH * (* dh)(SSL * ssl,int is_export,int keylength))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863395"></a>

## SSL_get_current_compression

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2088 · prototype

```
__owur const COMP_METHOD * SSL_get_current_compression(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863396"></a>

## SSL_get_current_expansion

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2089 · prototype

```
__owur const COMP_METHOD * SSL_get_current_expansion(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863397"></a>

## SSL_COMP_get_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2090 · prototype

```
__owur const char * SSL_COMP_get_name(const COMP_METHOD * comp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863398"></a>

## SSL_COMP_get0_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2091 · prototype

```
__owur const char * SSL_COMP_get0_name(const SSL_COMP * comp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863399"></a>

## SSL_COMP_get_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2092 · prototype

```
__owur int SSL_COMP_get_id(const SSL_COMP * comp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863400"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2093 · prototype

```
STACK_OF(SSL_COMP)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1863401"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2094 · prototype

```
__owur STACK_OF(SSL_COMP)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1863402"></a>

## SSL_COMP_add_compression_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2099 · prototype

```
__owur int SSL_COMP_add_compression_method(int id,COMP_METHOD * cm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863403"></a>

## SSL_CIPHER_find

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2101 · prototype

```
const SSL_CIPHER * SSL_CIPHER_find(SSL * ssl,const unsigned char * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863404"></a>

## SSL_CIPHER_get_cipher_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2102 · prototype

```
int SSL_CIPHER_get_cipher_nid(const SSL_CIPHER * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863405"></a>

## SSL_CIPHER_get_digest_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2103 · prototype

```
int SSL_CIPHER_get_digest_nid(const SSL_CIPHER * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863406"></a>

## SSL_bytes_to_cipher_list

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2104 · prototype

```
int SSL_bytes_to_cipher_list(SSL * s,const unsigned char * bytes,size_t len,int isv2format,STACK_OF (SSL_CIPHER)** sk,STACK_OF (SSL_CIPHER)** scsvs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863407"></a>

## SSL_set_session_ticket_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2109 · prototype

```
__owur int SSL_set_session_ticket_ext(SSL * s,void * ext_data,int ext_len)
```

Комментарий исходника

```
TLS extensions functions
```

<a id="sym-1863408"></a>

## SSL_set_session_ticket_ext_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2111 · prototype

```
__owur int SSL_set_session_ticket_ext_cb(SSL * s,tls_session_ticket_ext_cb_fn cb,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863409"></a>

## SSL_set_session_secret_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2116 · prototype

```
__owur int SSL_set_session_secret_cb(SSL * s,tls_session_secret_cb_fn session_secret_cb,void * arg)
```

Комментарий исходника

```
Pre-shared secret session resumption functions
```

<a id="sym-1863410"></a>

## SSL_CTX_set_not_resumable_session_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2120 · prototype

```
void SSL_CTX_set_not_resumable_session_callback(SSL_CTX * ctx,int (* cb)(SSL * ssl,int is_forward_secure))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863411"></a>

## SSL_set_not_resumable_session_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2125 · prototype

```
void SSL_set_not_resumable_session_callback(SSL * ssl,int (* cb)(SSL * ssl,int is_forward_secure))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863412"></a>

## SSL_CTX_set_record_padding_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2129 · prototype

```
void SSL_CTX_set_record_padding_callback(SSL_CTX * ctx,size_t (* cb)(SSL * ssl,int type,size_t len,void * arg))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863413"></a>

## SSL_CTX_set_record_padding_callback_arg

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2132 · prototype

```
void SSL_CTX_set_record_padding_callback_arg(SSL_CTX * ctx,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863414"></a>

## SSL_CTX_get_record_padding_callback_arg

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2133 · prototype

```
void * SSL_CTX_get_record_padding_callback_arg(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863415"></a>

## SSL_CTX_set_block_padding

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2134 · prototype

```
int SSL_CTX_set_block_padding(SSL_CTX * ctx,size_t block_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863416"></a>

## SSL_set_record_padding_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2136 · prototype

```
void SSL_set_record_padding_callback(SSL * ssl,size_t (* cb)(SSL * ssl,int type,size_t len,void * arg))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863417"></a>

## SSL_set_record_padding_callback_arg

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2139 · prototype

```
void SSL_set_record_padding_callback_arg(SSL * ssl,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863418"></a>

## SSL_get_record_padding_callback_arg

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2140 · prototype

```
void * SSL_get_record_padding_callback_arg(const SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863419"></a>

## SSL_set_block_padding

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2141 · prototype

```
int SSL_set_block_padding(SSL * ssl,size_t block_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863420"></a>

## SSL_set_num_tickets

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2143 · prototype

```
int SSL_set_num_tickets(SSL * s,size_t num_tickets)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863421"></a>

## SSL_get_num_tickets

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2144 · prototype

```
size_t SSL_get_num_tickets(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863422"></a>

## SSL_CTX_set_num_tickets

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2145 · prototype

```
int SSL_CTX_set_num_tickets(SSL_CTX * ctx,size_t num_tickets)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863423"></a>

## SSL_CTX_get_num_tickets

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2146 · prototype

```
size_t SSL_CTX_get_num_tickets(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863424"></a>

## SSL_session_reused

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2152 · prototype

```
__owur int SSL_session_reused(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863425"></a>

## SSL_is_server

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2153 · prototype

```
__owur int SSL_is_server(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863426"></a>

## SSL_CONF_CTX_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2155 · prototype

```
__owur __owur SSL_CONF_CTX * SSL_CONF_CTX_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863427"></a>

## SSL_CONF_CTX_finish

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2156 · prototype

```
int SSL_CONF_CTX_finish(SSL_CONF_CTX * cctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863428"></a>

## SSL_CONF_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2157 · prototype

```
void SSL_CONF_CTX_free(SSL_CONF_CTX * cctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863429"></a>

## SSL_CONF_CTX_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2158 · prototype

```
unsigned int SSL_CONF_CTX_set_flags(SSL_CONF_CTX * cctx,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863430"></a>

## SSL_CONF_CTX_clear_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2159 · prototype

```
__owur unsigned int SSL_CONF_CTX_clear_flags(SSL_CONF_CTX * cctx,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863431"></a>

## SSL_CONF_CTX_set1_prefix

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2161 · prototype

```
__owur int SSL_CONF_CTX_set1_prefix(SSL_CONF_CTX * cctx,const char * pre)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863432"></a>

## SSL_CONF_CTX_set_ssl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2163 · prototype

```
void SSL_CONF_CTX_set_ssl(SSL_CONF_CTX * cctx,SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863433"></a>

## SSL_CONF_CTX_set_ssl_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2164 · prototype

```
void SSL_CONF_CTX_set_ssl_ctx(SSL_CONF_CTX * cctx,SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863434"></a>

## SSL_CONF_cmd

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2166 · prototype

```
__owur int SSL_CONF_cmd(SSL_CONF_CTX * cctx,const char * cmd,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863435"></a>

## SSL_CONF_cmd_argv

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2167 · prototype

```
__owur int SSL_CONF_cmd_argv(SSL_CONF_CTX * cctx,int * pargc,char *** pargv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863436"></a>

## SSL_CONF_cmd_value_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2168 · prototype

```
__owur int SSL_CONF_cmd_value_type(SSL_CONF_CTX * cctx,const char * cmd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863437"></a>

## SSL_add_ssl_module

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2170 · prototype

```
void SSL_add_ssl_module(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863438"></a>

## SSL_config

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2171 · prototype

```
int SSL_config(SSL * s,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863439"></a>

## SSL_CTX_config

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2172 · prototype

```
int SSL_CTX_config(SSL_CTX * ctx,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863440"></a>

## SSL_trace

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2175 · prototype

```
void SSL_trace(int write_p,int version,int content_type,const void * buf,size_t len,SSL * ssl,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863441"></a>

## DTLSv1_listen

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2180 · prototype

```
int DTLSv1_listen(SSL * s,BIO_ADDR * client)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863442"></a>

## SSL_set_ct_validation_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2206 · prototype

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

<a id="sym-1863443"></a>

## SSL_CTX_set_ct_validation_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2208 · prototype

```
int SSL_CTX_set_ct_validation_callback(SSL_CTX * ctx,ssl_ct_validation_cb callback,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863444"></a>

## SSL_enable_ct

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2234 · prototype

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

<a id="sym-1863445"></a>

## SSL_CTX_enable_ct

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2235 · prototype

```
int SSL_CTX_enable_ct(SSL_CTX * ctx,int validation_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863446"></a>

## SSL_ct_is_enabled

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2240 · prototype

```
int SSL_ct_is_enabled(const SSL * s)
```

Комментарий исходника

```
Report whether a non-NULL callback is enabled.
```

<a id="sym-1863447"></a>

## SSL_CTX_ct_is_enabled

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2241 · prototype

```
int SSL_CTX_ct_is_enabled(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863448"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2244 · prototype

```
const STACK_OF(SCT)
```

[Одноимённые определения макроса](macros.md#macro-1830)

Комментарий исходника

```
Gets the SCTs received from a connection
```

<a id="sym-1863449"></a>

## SSL_CTX_set_default_ctlog_list_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2253 · prototype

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

<a id="sym-1863450"></a>

## SSL_CTX_set_ctlog_list_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2262 · prototype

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

<a id="sym-1863451"></a>

## SSL_CTX_set0_ctlog_store

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2268 · prototype

```
void SSL_CTX_set0_ctlog_store(SSL_CTX * ctx,CTLOG_STORE * logs)
```

Комментарий исходника

```
Sets the CT log list used by all SSL connections created from this SSL_CTX.
Ownership of the CTLOG_STORE is transferred to the SSL_CTX.
```

<a id="sym-1863452"></a>

## SSL_CTX_get0_ctlog_store

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2277 · prototype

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

<a id="sym-1863453"></a>

## SSL_set_security_level

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2339 · prototype

```
void SSL_set_security_level(SSL * s,int level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863454"></a>

## SSL_get_security_level

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2340 · prototype

```
__owur int SSL_get_security_level(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863455"></a>

## SSL_set_security_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2341 · prototype

```
void SSL_set_security_callback(SSL * s,int (* cb)(const SSL * s,const SSL_CTX * ctx,int op,int bits,int nid,void * other,void * ex))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863456"></a>

## SSL_get_security_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2345 · prototype

```
int (*)(const SSL * s,const SSL_CTX * ctx,int op,int bits,int nid,void * other,void * ex) SSL_get_security_callback(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863457"></a>

## SSL_set0_security_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2349 · prototype

```
void SSL_set0_security_ex_data(SSL * s,void * ex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863458"></a>

## SSL_get0_security_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2350 · prototype

```
__owur void * SSL_get0_security_ex_data(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863459"></a>

## SSL_CTX_set_security_level

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2352 · prototype

```
void SSL_CTX_set_security_level(SSL_CTX * ctx,int level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863460"></a>

## SSL_CTX_get_security_level

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2353 · prototype

```
__owur int SSL_CTX_get_security_level(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863461"></a>

## SSL_CTX_set_security_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2354 · prototype

```
void SSL_CTX_set_security_callback(SSL_CTX * ctx,int (* cb)(const SSL * s,const SSL_CTX * ctx,int op,int bits,int nid,void * other,void * ex))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863462"></a>

## SSL_CTX_get_security_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2358 · prototype

```
int (*)(const SSL * s,const SSL_CTX * ctx,int op,int bits,int nid,void * other,void * ex) SSL_CTX_get_security_callback(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863463"></a>

## SSL_CTX_set0_security_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2364 · prototype

```
void SSL_CTX_set0_security_ex_data(SSL_CTX * ctx,void * ex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863464"></a>

## SSL_CTX_get0_security_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2365 · prototype

```
__owur void * SSL_CTX_get0_security_ex_data(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863465"></a>

## OPENSSL_init_ssl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2374 · prototype

```
int OPENSSL_init_ssl(uint64_t opts,const OPENSSL_INIT_SETTINGS * settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863466"></a>

## SSL_test_functions

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2377 · prototype

```
__owur const struct openssl_ssl_test_functions * SSL_test_functions(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863467"></a>

## SSL_free_buffers

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2380 · prototype

```
__owur int SSL_free_buffers(SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863468"></a>

## SSL_alloc_buffers

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2381 · prototype

```
__owur int SSL_alloc_buffers(SSL * ssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863469"></a>

## SSL_CTX_set_session_ticket_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2423 · prototype

```
int SSL_CTX_set_session_ticket_cb(SSL_CTX * ctx,SSL_CTX_generate_session_ticket_fn gen_cb,SSL_CTX_decrypt_session_ticket_fn dec_cb,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863470"></a>

## SSL_SESSION_set1_ticket_appdata

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2427 · prototype

```
int SSL_SESSION_set1_ticket_appdata(SSL_SESSION * ss,const void * data,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863471"></a>

## SSL_SESSION_get0_ticket_appdata

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2428 · prototype

```
int SSL_SESSION_get0_ticket_appdata(SSL_SESSION * ss,void ** data,size_t * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863472"></a>

## DTLS_set_timer_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2434 · prototype

```
void DTLS_set_timer_cb(SSL * s,DTLS_timer_cb cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863473"></a>

## SSL_CTX_set_allow_early_data_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2438 · prototype

```
void SSL_CTX_set_allow_early_data_cb(SSL_CTX * ctx,SSL_allow_early_data_cb_fn cb,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863474"></a>

## SSL_set_allow_early_data_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ssl.h, строка 2441 · prototype

```
void SSL_set_allow_early_data_cb(SSL * s,SSL_allow_early_data_cb_fn cb,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863475"></a>

## ERR_load_SSL_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/sslerr.h, строка 21 · prototype

```
int ERR_load_SSL_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863476"></a>

## OPENSSL_sk_num

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/stack.h, строка 23 · prototype

```
int OPENSSL_sk_num(const OPENSSL_STACK *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863477"></a>

## OPENSSL_sk_value

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/stack.h, строка 24 · prototype

```
void * OPENSSL_sk_value(const OPENSSL_STACK *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863478"></a>

## OPENSSL_sk_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/stack.h, строка 26 · prototype

```
void * OPENSSL_sk_set(OPENSSL_STACK * st,int i,const void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863479"></a>

## OPENSSL_sk_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/stack.h, строка 28 · prototype

```
OPENSSL_STACK * OPENSSL_sk_new(OPENSSL_sk_compfunc cmp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863480"></a>

## OPENSSL_sk_new_null

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/stack.h, строка 29 · prototype

```
OPENSSL_STACK * OPENSSL_sk_new_null(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863481"></a>

## OPENSSL_sk_new_reserve

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/stack.h, строка 30 · prototype

```
OPENSSL_STACK * OPENSSL_sk_new_reserve(OPENSSL_sk_compfunc c,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863482"></a>

## OPENSSL_sk_reserve

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/stack.h, строка 31 · prototype

```
int OPENSSL_sk_reserve(OPENSSL_STACK * st,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863483"></a>

## OPENSSL_sk_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/stack.h, строка 32 · prototype

```
void OPENSSL_sk_free(OPENSSL_STACK *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863484"></a>

## OPENSSL_sk_pop_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/stack.h, строка 33 · prototype

```
void OPENSSL_sk_pop_free(OPENSSL_STACK * st,void (* func)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863485"></a>

## OPENSSL_sk_deep_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/stack.h, строка 34 · prototype

```
OPENSSL_STACK * OPENSSL_sk_deep_copy(const OPENSSL_STACK *,OPENSSL_sk_copyfunc c,OPENSSL_sk_freefunc f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863486"></a>

## OPENSSL_sk_insert

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/stack.h, строка 37 · prototype

```
int OPENSSL_sk_insert(OPENSSL_STACK * sk,const void * data,int where)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863487"></a>

## OPENSSL_sk_delete

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/stack.h, строка 38 · prototype

```
void * OPENSSL_sk_delete(OPENSSL_STACK * st,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863488"></a>

## OPENSSL_sk_delete_ptr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/stack.h, строка 39 · prototype

```
void * OPENSSL_sk_delete_ptr(OPENSSL_STACK * st,const void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863489"></a>

## OPENSSL_sk_find

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/stack.h, строка 40 · prototype

```
int OPENSSL_sk_find(OPENSSL_STACK * st,const void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863490"></a>

## OPENSSL_sk_find_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/stack.h, строка 41 · prototype

```
int OPENSSL_sk_find_ex(OPENSSL_STACK * st,const void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863491"></a>

## OPENSSL_sk_push

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/stack.h, строка 42 · prototype

```
int OPENSSL_sk_push(OPENSSL_STACK * st,const void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863492"></a>

## OPENSSL_sk_unshift

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/stack.h, строка 43 · prototype

```
int OPENSSL_sk_unshift(OPENSSL_STACK * st,const void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863493"></a>

## OPENSSL_sk_shift

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/stack.h, строка 44 · prototype

```
void * OPENSSL_sk_shift(OPENSSL_STACK * st)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863494"></a>

## OPENSSL_sk_pop

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/stack.h, строка 45 · prototype

```
void * OPENSSL_sk_pop(OPENSSL_STACK * st)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863495"></a>

## OPENSSL_sk_zero

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/stack.h, строка 46 · prototype

```
void OPENSSL_sk_zero(OPENSSL_STACK * st)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863496"></a>

## OPENSSL_sk_set_cmp_func

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/stack.h, строка 47 · prototype

```
OPENSSL_sk_compfunc OPENSSL_sk_set_cmp_func(OPENSSL_STACK * sk,OPENSSL_sk_compfunc cmp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863497"></a>

## OPENSSL_sk_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/stack.h, строка 49 · prototype

```
OPENSSL_STACK * OPENSSL_sk_dup(const OPENSSL_STACK * st)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863498"></a>

## OPENSSL_sk_sort

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/stack.h, строка 50 · prototype

```
void OPENSSL_sk_sort(OPENSSL_STACK * st)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863499"></a>

## OPENSSL_sk_is_sorted

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/stack.h, строка 51 · prototype

```
int OPENSSL_sk_is_sorted(const OPENSSL_STACK * st)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863500"></a>

## OSSL_STORE_open

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 49 · prototype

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

<a id="sym-1863501"></a>

## OSSL_STORE_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 60 · prototype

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

<a id="sym-1863502"></a>

## OSSL_STORE_vctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 61 · prototype

```
int OSSL_STORE_vctrl(OSSL_STORE_CTX * ctx,int cmd,va_list args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863503"></a>

## OSSL_STORE_load

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 79 · prototype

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

<a id="sym-1863504"></a>

## OSSL_STORE_eof

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 85 · prototype

```
int OSSL_STORE_eof(OSSL_STORE_CTX * ctx)
```

Комментарий исходника

```
Check if end of data (end of file) is reached
Returns 1 on end, 0 otherwise.
```

<a id="sym-1863505"></a>

## OSSL_STORE_error

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 91 · prototype

```
int OSSL_STORE_error(OSSL_STORE_CTX * ctx)
```

Комментарий исходника

```
Check if an error occurred
Returns 1 if it did, 0 otherwise.
```

<a id="sym-1863506"></a>

## OSSL_STORE_close

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 97 · prototype

```
int OSSL_STORE_close(OSSL_STORE_CTX * ctx)
```

Комментарий исходника

```
Close the channel
Returns 1 on success, 0 on error.
```

<a id="sym-1863507"></a>

## OSSL_STORE_INFO_new_NAME

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 123 · prototype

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

<a id="sym-1863508"></a>

## OSSL_STORE_INFO_set0_NAME_description

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 124 · prototype

```
int OSSL_STORE_INFO_set0_NAME_description(OSSL_STORE_INFO * info,char * desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863509"></a>

## OSSL_STORE_INFO_new_PARAMS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 125 · prototype

```
OSSL_STORE_INFO * OSSL_STORE_INFO_new_PARAMS(EVP_PKEY * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863510"></a>

## OSSL_STORE_INFO_new_PKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 126 · prototype

```
OSSL_STORE_INFO * OSSL_STORE_INFO_new_PKEY(EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863511"></a>

## OSSL_STORE_INFO_new_CERT

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 127 · prototype

```
OSSL_STORE_INFO * OSSL_STORE_INFO_new_CERT(X509 * x509)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863512"></a>

## OSSL_STORE_INFO_new_CRL

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 128 · prototype

```
OSSL_STORE_INFO * OSSL_STORE_INFO_new_CRL(X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863513"></a>

## OSSL_STORE_INFO_get_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 133 · prototype

```
int OSSL_STORE_INFO_get_type(const OSSL_STORE_INFO * info)
```

Комментарий исходника

```
Functions to try to extract data from a OSSL_STORE_INFO.
```

<a id="sym-1863514"></a>

## OSSL_STORE_INFO_get0_NAME

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 134 · prototype

```
const char * OSSL_STORE_INFO_get0_NAME(const OSSL_STORE_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863515"></a>

## OSSL_STORE_INFO_get1_NAME

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 135 · prototype

```
char * OSSL_STORE_INFO_get1_NAME(const OSSL_STORE_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863516"></a>

## OSSL_STORE_INFO_get0_NAME_description

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 136 · prototype

```
const char * OSSL_STORE_INFO_get0_NAME_description(const OSSL_STORE_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863517"></a>

## OSSL_STORE_INFO_get1_NAME_description

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 137 · prototype

```
char * OSSL_STORE_INFO_get1_NAME_description(const OSSL_STORE_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863518"></a>

## OSSL_STORE_INFO_get0_PARAMS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 138 · prototype

```
EVP_PKEY * OSSL_STORE_INFO_get0_PARAMS(const OSSL_STORE_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863519"></a>

## OSSL_STORE_INFO_get1_PARAMS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 139 · prototype

```
EVP_PKEY * OSSL_STORE_INFO_get1_PARAMS(const OSSL_STORE_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863520"></a>

## OSSL_STORE_INFO_get0_PKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 140 · prototype

```
EVP_PKEY * OSSL_STORE_INFO_get0_PKEY(const OSSL_STORE_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863521"></a>

## OSSL_STORE_INFO_get1_PKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 141 · prototype

```
EVP_PKEY * OSSL_STORE_INFO_get1_PKEY(const OSSL_STORE_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863522"></a>

## OSSL_STORE_INFO_get0_CERT

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 142 · prototype

```
X509 * OSSL_STORE_INFO_get0_CERT(const OSSL_STORE_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863523"></a>

## OSSL_STORE_INFO_get1_CERT

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 143 · prototype

```
X509 * OSSL_STORE_INFO_get1_CERT(const OSSL_STORE_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863524"></a>

## OSSL_STORE_INFO_get0_CRL

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 144 · prototype

```
X509_CRL * OSSL_STORE_INFO_get0_CRL(const OSSL_STORE_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863525"></a>

## OSSL_STORE_INFO_get1_CRL

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 145 · prototype

```
X509_CRL * OSSL_STORE_INFO_get1_CRL(const OSSL_STORE_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863526"></a>

## OSSL_STORE_INFO_type_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 147 · prototype

```
const char * OSSL_STORE_INFO_type_string(int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863527"></a>

## OSSL_STORE_INFO_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 152 · prototype

```
void OSSL_STORE_INFO_free(OSSL_STORE_INFO * info)
```

Комментарий исходника

```
Free the OSSL_STORE_INFO
```

<a id="sym-1863528"></a>

## OSSL_STORE_supports_search

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 167 · prototype

```
int OSSL_STORE_supports_search(OSSL_STORE_CTX * ctx,int search_type)
```

Комментарий исходника

```
To check what search types the scheme handler supports
```

<a id="sym-1863529"></a>

## OSSL_STORE_SEARCH_by_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 174 · prototype

```
OSSL_STORE_SEARCH * OSSL_STORE_SEARCH_by_name(X509_NAME * name)
```

Комментарий исходника

```
The input is considered to be owned by the caller, and must therefore
remain present throughout the lifetime of the returned OSSL_STORE_SEARCH
```

<a id="sym-1863530"></a>

## OSSL_STORE_SEARCH_by_issuer_serial

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 175 · prototype

```
OSSL_STORE_SEARCH * OSSL_STORE_SEARCH_by_issuer_serial(X509_NAME * name,const ASN1_INTEGER * serial)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863531"></a>

## OSSL_STORE_SEARCH_by_key_fingerprint

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 178 · prototype

```
OSSL_STORE_SEARCH * OSSL_STORE_SEARCH_by_key_fingerprint(const EVP_MD * digest,const unsigned char * bytes,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863532"></a>

## OSSL_STORE_SEARCH_by_alias

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 181 · prototype

```
OSSL_STORE_SEARCH * OSSL_STORE_SEARCH_by_alias(const char * alias)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863533"></a>

## OSSL_STORE_SEARCH_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 184 · prototype

```
void OSSL_STORE_SEARCH_free(OSSL_STORE_SEARCH * search)
```

Комментарий исходника

```
Search term destructor
```

<a id="sym-1863534"></a>

## OSSL_STORE_SEARCH_get_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 187 · prototype

```
int OSSL_STORE_SEARCH_get_type(const OSSL_STORE_SEARCH * criterion)
```

Комментарий исходника

```
Search term accessors
```

<a id="sym-1863535"></a>

## OSSL_STORE_SEARCH_get0_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 188 · prototype

```
X509_NAME * OSSL_STORE_SEARCH_get0_name(OSSL_STORE_SEARCH * criterion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863536"></a>

## OSSL_STORE_SEARCH_get0_serial

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 189 · prototype

```
const ASN1_INTEGER * OSSL_STORE_SEARCH_get0_serial(const OSSL_STORE_SEARCH * criterion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863537"></a>

## OSSL_STORE_SEARCH_get0_bytes

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 191 · prototype

```
const unsigned char * OSSL_STORE_SEARCH_get0_bytes(const OSSL_STORE_SEARCH * criterion,size_t * length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863538"></a>

## OSSL_STORE_SEARCH_get0_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 193 · prototype

```
const char * OSSL_STORE_SEARCH_get0_string(const OSSL_STORE_SEARCH * criterion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863539"></a>

## OSSL_STORE_SEARCH_get0_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 194 · prototype

```
const EVP_MD * OSSL_STORE_SEARCH_get0_digest(const OSSL_STORE_SEARCH * criterion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863540"></a>

## OSSL_STORE_expect

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 200 · prototype

```
int OSSL_STORE_expect(OSSL_STORE_CTX * ctx,int expected_type)
```

Комментарий исходника

```
Add search criterion and expected return type (which can be unspecified)
to the loading channel.  This MUST happen before the first OSSL_STORE_load().
```

<a id="sym-1863541"></a>

## OSSL_STORE_find

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 201 · prototype

```
int OSSL_STORE_find(OSSL_STORE_CTX * ctx,OSSL_STORE_SEARCH * search)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863542"></a>

## OSSL_STORE_LOADER_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 213 · prototype

```
OSSL_STORE_LOADER * OSSL_STORE_LOADER_new(ENGINE * e,const char * scheme)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863543"></a>

## OSSL_STORE_LOADER_get0_engine

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 214 · prototype

```
const ENGINE * OSSL_STORE_LOADER_get0_engine(const OSSL_STORE_LOADER * loader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863544"></a>

## OSSL_STORE_LOADER_get0_scheme

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 215 · prototype

```
const char * OSSL_STORE_LOADER_get0_scheme(const OSSL_STORE_LOADER * loader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863545"></a>

## OSSL_STORE_LOADER_set_open

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 223 · prototype

```
int OSSL_STORE_LOADER_set_open(OSSL_STORE_LOADER * loader,OSSL_STORE_open_fn open_function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863546"></a>

## OSSL_STORE_LOADER_set_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 227 · prototype

```
int OSSL_STORE_LOADER_set_ctrl(OSSL_STORE_LOADER * loader,OSSL_STORE_ctrl_fn ctrl_function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863547"></a>

## OSSL_STORE_LOADER_set_expect

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 230 · prototype

```
int OSSL_STORE_LOADER_set_expect(OSSL_STORE_LOADER * loader,OSSL_STORE_expect_fn expect_function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863548"></a>

## OSSL_STORE_LOADER_set_find

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 234 · prototype

```
int OSSL_STORE_LOADER_set_find(OSSL_STORE_LOADER * loader,OSSL_STORE_find_fn find_function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863549"></a>

## OSSL_STORE_LOADER_set_load

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 239 · prototype

```
int OSSL_STORE_LOADER_set_load(OSSL_STORE_LOADER * loader,OSSL_STORE_load_fn load_function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863550"></a>

## OSSL_STORE_LOADER_set_eof

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 242 · prototype

```
int OSSL_STORE_LOADER_set_eof(OSSL_STORE_LOADER * loader,OSSL_STORE_eof_fn eof_function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863551"></a>

## OSSL_STORE_LOADER_set_error

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 245 · prototype

```
int OSSL_STORE_LOADER_set_error(OSSL_STORE_LOADER * loader,OSSL_STORE_error_fn error_function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863552"></a>

## OSSL_STORE_LOADER_set_close

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 248 · prototype

```
int OSSL_STORE_LOADER_set_close(OSSL_STORE_LOADER * loader,OSSL_STORE_close_fn close_function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863553"></a>

## OSSL_STORE_LOADER_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 250 · prototype

```
void OSSL_STORE_LOADER_free(OSSL_STORE_LOADER * loader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863554"></a>

## OSSL_STORE_register_loader

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 252 · prototype

```
int OSSL_STORE_register_loader(OSSL_STORE_LOADER * loader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863555"></a>

## OSSL_STORE_unregister_loader

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 253 · prototype

```
OSSL_STORE_LOADER * OSSL_STORE_unregister_loader(const char * scheme)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863556"></a>

## OSSL_STORE_do_all_loaders

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/store.h, строка 259 · prototype

```
int OSSL_STORE_do_all_loaders(void (* do_function)(const OSSL_STORE_LOADER * loader,void * do_arg),void * do_arg)
```

Комментарий исходника

```
-
 Functions to list STORE loaders
 -------------------------------
```

<a id="sym-1863557"></a>

## ERR_load_OSSL_STORE_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/storeerr.h, строка 21 · prototype

```
int ERR_load_OSSL_STORE_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863558"></a>

## SSL_CTX_set_tlsext_max_fragment_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/tls1.h, строка 211 · prototype

```
int SSL_CTX_set_tlsext_max_fragment_length(SSL_CTX * ctx,uint8_t mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863559"></a>

## SSL_set_tlsext_max_fragment_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/tls1.h, строка 212 · prototype

```
int SSL_set_tlsext_max_fragment_length(SSL * ssl,uint8_t mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863560"></a>

## SSL_get_servername

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/tls1.h, строка 216 · prototype

```
__owur const char * SSL_get_servername(const SSL * s,const int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863561"></a>

## SSL_get_servername_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/tls1.h, строка 217 · prototype

```
__owur int SSL_get_servername_type(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863562"></a>

## SSL_export_keying_material

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/tls1.h, строка 225 · prototype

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

<a id="sym-1863563"></a>

## SSL_export_keying_material_early

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/tls1.h, строка 237 · prototype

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

<a id="sym-1863564"></a>

## SSL_get_peer_signature_type_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/tls1.h, строка 243 · prototype

```
int SSL_get_peer_signature_type_nid(const SSL * s,int * pnid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863565"></a>

## SSL_get_signature_type_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/tls1.h, строка 244 · prototype

```
int SSL_get_signature_type_nid(const SSL * s,int * pnid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863566"></a>

## SSL_get_sigalgs

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/tls1.h, строка 246 · prototype

```
int SSL_get_sigalgs(SSL * s,int idx,int * psign,int * phash,int * psignandhash,unsigned char * rsig,unsigned char * rhash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863567"></a>

## SSL_get_shared_sigalgs

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/tls1.h, строка 250 · prototype

```
int SSL_get_shared_sigalgs(SSL * s,int idx,int * psign,int * phash,int * psignandhash,unsigned char * rsig,unsigned char * rhash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863568"></a>

## SSL_check_chain

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/tls1.h, строка 254 · prototype

```
__owur int SSL_check_chain(SSL * s,X509 * x,EVP_PKEY * pk,STACK_OF (X509)* chain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863569"></a>

## TS_REQ_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 71 · prototype

```
TS_REQ * TS_REQ_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863570"></a>

## TS_REQ_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 72 · prototype

```
void TS_REQ_free(TS_REQ * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863571"></a>

## i2d_TS_REQ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 73 · prototype

```
int i2d_TS_REQ(const TS_REQ * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863572"></a>

## d2i_TS_REQ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 74 · prototype

```
TS_REQ * d2i_TS_REQ(TS_REQ ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863573"></a>

## TS_REQ_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 76 · prototype

```
TS_REQ * TS_REQ_dup(TS_REQ * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863574"></a>

## d2i_TS_REQ_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 79 · prototype

```
TS_REQ * d2i_TS_REQ_fp(FILE * fp,TS_REQ ** a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863575"></a>

## i2d_TS_REQ_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 80 · prototype

```
int i2d_TS_REQ_fp(FILE * fp,TS_REQ * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863576"></a>

## d2i_TS_REQ_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 82 · prototype

```
TS_REQ * d2i_TS_REQ_bio(BIO * fp,TS_REQ ** a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863577"></a>

## i2d_TS_REQ_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 83 · prototype

```
int i2d_TS_REQ_bio(BIO * fp,TS_REQ * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863578"></a>

## TS_MSG_IMPRINT_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 85 · prototype

```
TS_MSG_IMPRINT * TS_MSG_IMPRINT_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863579"></a>

## TS_MSG_IMPRINT_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 86 · prototype

```
void TS_MSG_IMPRINT_free(TS_MSG_IMPRINT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863580"></a>

## i2d_TS_MSG_IMPRINT

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 87 · prototype

```
int i2d_TS_MSG_IMPRINT(const TS_MSG_IMPRINT * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863581"></a>

## d2i_TS_MSG_IMPRINT

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 88 · prototype

```
TS_MSG_IMPRINT * d2i_TS_MSG_IMPRINT(TS_MSG_IMPRINT ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863582"></a>

## TS_MSG_IMPRINT_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 91 · prototype

```
TS_MSG_IMPRINT * TS_MSG_IMPRINT_dup(TS_MSG_IMPRINT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863583"></a>

## d2i_TS_MSG_IMPRINT_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 94 · prototype

```
TS_MSG_IMPRINT * d2i_TS_MSG_IMPRINT_fp(FILE * fp,TS_MSG_IMPRINT ** a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863584"></a>

## i2d_TS_MSG_IMPRINT_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 95 · prototype

```
int i2d_TS_MSG_IMPRINT_fp(FILE * fp,TS_MSG_IMPRINT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863585"></a>

## d2i_TS_MSG_IMPRINT_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 97 · prototype

```
TS_MSG_IMPRINT * d2i_TS_MSG_IMPRINT_bio(BIO * bio,TS_MSG_IMPRINT ** a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863586"></a>

## i2d_TS_MSG_IMPRINT_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 98 · prototype

```
int i2d_TS_MSG_IMPRINT_bio(BIO * bio,TS_MSG_IMPRINT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863587"></a>

## TS_RESP_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 100 · prototype

```
TS_RESP * TS_RESP_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863588"></a>

## TS_RESP_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 101 · prototype

```
void TS_RESP_free(TS_RESP * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863589"></a>

## i2d_TS_RESP

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 102 · prototype

```
int i2d_TS_RESP(const TS_RESP * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863590"></a>

## d2i_TS_RESP

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 103 · prototype

```
TS_RESP * d2i_TS_RESP(TS_RESP ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863591"></a>

## PKCS7_to_TS_TST_INFO

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 104 · prototype

```
TS_TST_INFO * PKCS7_to_TS_TST_INFO(PKCS7 * token)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863592"></a>

## TS_RESP_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 105 · prototype

```
TS_RESP * TS_RESP_dup(TS_RESP * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863593"></a>

## d2i_TS_RESP_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 108 · prototype

```
TS_RESP * d2i_TS_RESP_fp(FILE * fp,TS_RESP ** a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863594"></a>

## i2d_TS_RESP_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 109 · prototype

```
int i2d_TS_RESP_fp(FILE * fp,TS_RESP * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863595"></a>

## d2i_TS_RESP_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 111 · prototype

```
TS_RESP * d2i_TS_RESP_bio(BIO * bio,TS_RESP ** a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863596"></a>

## i2d_TS_RESP_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 112 · prototype

```
int i2d_TS_RESP_bio(BIO * bio,TS_RESP * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863597"></a>

## TS_STATUS_INFO_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 114 · prototype

```
TS_STATUS_INFO * TS_STATUS_INFO_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863598"></a>

## TS_STATUS_INFO_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 115 · prototype

```
void TS_STATUS_INFO_free(TS_STATUS_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863599"></a>

## i2d_TS_STATUS_INFO

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 116 · prototype

```
int i2d_TS_STATUS_INFO(const TS_STATUS_INFO * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863600"></a>

## d2i_TS_STATUS_INFO

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 117 · prototype

```
TS_STATUS_INFO * d2i_TS_STATUS_INFO(TS_STATUS_INFO ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863601"></a>

## TS_STATUS_INFO_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 119 · prototype

```
TS_STATUS_INFO * TS_STATUS_INFO_dup(TS_STATUS_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863602"></a>

## TS_TST_INFO_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 121 · prototype

```
TS_TST_INFO * TS_TST_INFO_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863603"></a>

## TS_TST_INFO_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 122 · prototype

```
void TS_TST_INFO_free(TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863604"></a>

## i2d_TS_TST_INFO

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 123 · prototype

```
int i2d_TS_TST_INFO(const TS_TST_INFO * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863605"></a>

## d2i_TS_TST_INFO

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 124 · prototype

```
TS_TST_INFO * d2i_TS_TST_INFO(TS_TST_INFO ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863606"></a>

## TS_TST_INFO_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 126 · prototype

```
TS_TST_INFO * TS_TST_INFO_dup(TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863607"></a>

## d2i_TS_TST_INFO_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 129 · prototype

```
TS_TST_INFO * d2i_TS_TST_INFO_fp(FILE * fp,TS_TST_INFO ** a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863608"></a>

## i2d_TS_TST_INFO_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 130 · prototype

```
int i2d_TS_TST_INFO_fp(FILE * fp,TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863609"></a>

## d2i_TS_TST_INFO_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 132 · prototype

```
TS_TST_INFO * d2i_TS_TST_INFO_bio(BIO * bio,TS_TST_INFO ** a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863610"></a>

## i2d_TS_TST_INFO_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 133 · prototype

```
int i2d_TS_TST_INFO_bio(BIO * bio,TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863611"></a>

## TS_ACCURACY_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 135 · prototype

```
TS_ACCURACY * TS_ACCURACY_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863612"></a>

## TS_ACCURACY_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 136 · prototype

```
void TS_ACCURACY_free(TS_ACCURACY * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863613"></a>

## i2d_TS_ACCURACY

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 137 · prototype

```
int i2d_TS_ACCURACY(const TS_ACCURACY * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863614"></a>

## d2i_TS_ACCURACY

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 138 · prototype

```
TS_ACCURACY * d2i_TS_ACCURACY(TS_ACCURACY ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863615"></a>

## TS_ACCURACY_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 140 · prototype

```
TS_ACCURACY * TS_ACCURACY_dup(TS_ACCURACY * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863616"></a>

## ESS_ISSUER_SERIAL_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 142 · prototype

```
ESS_ISSUER_SERIAL * ESS_ISSUER_SERIAL_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863617"></a>

## ESS_ISSUER_SERIAL_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 143 · prototype

```
void ESS_ISSUER_SERIAL_free(ESS_ISSUER_SERIAL * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863618"></a>

## i2d_ESS_ISSUER_SERIAL

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 144 · prototype

```
int i2d_ESS_ISSUER_SERIAL(const ESS_ISSUER_SERIAL * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863619"></a>

## d2i_ESS_ISSUER_SERIAL

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 145 · prototype

```
ESS_ISSUER_SERIAL * d2i_ESS_ISSUER_SERIAL(ESS_ISSUER_SERIAL ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863620"></a>

## ESS_ISSUER_SERIAL_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 148 · prototype

```
ESS_ISSUER_SERIAL * ESS_ISSUER_SERIAL_dup(ESS_ISSUER_SERIAL * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863621"></a>

## ESS_CERT_ID_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 150 · prototype

```
ESS_CERT_ID * ESS_CERT_ID_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863622"></a>

## ESS_CERT_ID_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 151 · prototype

```
void ESS_CERT_ID_free(ESS_CERT_ID * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863623"></a>

## i2d_ESS_CERT_ID

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 152 · prototype

```
int i2d_ESS_CERT_ID(const ESS_CERT_ID * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863624"></a>

## d2i_ESS_CERT_ID

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 153 · prototype

```
ESS_CERT_ID * d2i_ESS_CERT_ID(ESS_CERT_ID ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863625"></a>

## ESS_CERT_ID_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 155 · prototype

```
ESS_CERT_ID * ESS_CERT_ID_dup(ESS_CERT_ID * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863626"></a>

## ESS_SIGNING_CERT_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 157 · prototype

```
ESS_SIGNING_CERT * ESS_SIGNING_CERT_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863627"></a>

## ESS_SIGNING_CERT_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 158 · prototype

```
void ESS_SIGNING_CERT_free(ESS_SIGNING_CERT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863628"></a>

## i2d_ESS_SIGNING_CERT

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 159 · prototype

```
int i2d_ESS_SIGNING_CERT(const ESS_SIGNING_CERT * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863629"></a>

## d2i_ESS_SIGNING_CERT

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 160 · prototype

```
ESS_SIGNING_CERT * d2i_ESS_SIGNING_CERT(ESS_SIGNING_CERT ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863630"></a>

## ESS_SIGNING_CERT_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 162 · prototype

```
ESS_SIGNING_CERT * ESS_SIGNING_CERT_dup(ESS_SIGNING_CERT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863631"></a>

## ESS_CERT_ID_V2_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 164 · prototype

```
ESS_CERT_ID_V2 * ESS_CERT_ID_V2_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863632"></a>

## ESS_CERT_ID_V2_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 165 · prototype

```
void ESS_CERT_ID_V2_free(ESS_CERT_ID_V2 * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863633"></a>

## i2d_ESS_CERT_ID_V2

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 166 · prototype

```
int i2d_ESS_CERT_ID_V2(const ESS_CERT_ID_V2 * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863634"></a>

## d2i_ESS_CERT_ID_V2

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 167 · prototype

```
ESS_CERT_ID_V2 * d2i_ESS_CERT_ID_V2(ESS_CERT_ID_V2 ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863635"></a>

## ESS_CERT_ID_V2_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 169 · prototype

```
ESS_CERT_ID_V2 * ESS_CERT_ID_V2_dup(ESS_CERT_ID_V2 * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863636"></a>

## ESS_SIGNING_CERT_V2_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 171 · prototype

```
ESS_SIGNING_CERT_V2 * ESS_SIGNING_CERT_V2_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863637"></a>

## ESS_SIGNING_CERT_V2_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 172 · prototype

```
void ESS_SIGNING_CERT_V2_free(ESS_SIGNING_CERT_V2 * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863638"></a>

## i2d_ESS_SIGNING_CERT_V2

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 173 · prototype

```
int i2d_ESS_SIGNING_CERT_V2(const ESS_SIGNING_CERT_V2 * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863639"></a>

## d2i_ESS_SIGNING_CERT_V2

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 174 · prototype

```
ESS_SIGNING_CERT_V2 * d2i_ESS_SIGNING_CERT_V2(ESS_SIGNING_CERT_V2 ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863640"></a>

## ESS_SIGNING_CERT_V2_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 177 · prototype

```
ESS_SIGNING_CERT_V2 * ESS_SIGNING_CERT_V2_dup(ESS_SIGNING_CERT_V2 * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863641"></a>

## TS_REQ_set_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 179 · prototype

```
int TS_REQ_set_version(TS_REQ * a,long version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863642"></a>

## TS_REQ_get_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 180 · prototype

```
long TS_REQ_get_version(const TS_REQ * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863643"></a>

## TS_STATUS_INFO_set_status

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 182 · prototype

```
int TS_STATUS_INFO_set_status(TS_STATUS_INFO * a,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863644"></a>

## TS_STATUS_INFO_get0_status

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 183 · prototype

```
const ASN1_INTEGER * TS_STATUS_INFO_get0_status(const TS_STATUS_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863645"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 185 · prototype

```
const STACK_OF(ASN1_UTF8STRING)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1863646"></a>

## TS_STATUS_INFO_get0_failure_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 189 · prototype

```
const ASN1_BIT_STRING * TS_STATUS_INFO_get0_failure_info(const TS_STATUS_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863647"></a>

## TS_REQ_set_msg_imprint

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 191 · prototype

```
int TS_REQ_set_msg_imprint(TS_REQ * a,TS_MSG_IMPRINT * msg_imprint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863648"></a>

## TS_REQ_get_msg_imprint

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 192 · prototype

```
TS_MSG_IMPRINT * TS_REQ_get_msg_imprint(TS_REQ * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863649"></a>

## TS_MSG_IMPRINT_set_algo

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 194 · prototype

```
int TS_MSG_IMPRINT_set_algo(TS_MSG_IMPRINT * a,X509_ALGOR * alg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863650"></a>

## TS_MSG_IMPRINT_get_algo

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 195 · prototype

```
X509_ALGOR * TS_MSG_IMPRINT_get_algo(TS_MSG_IMPRINT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863651"></a>

## TS_MSG_IMPRINT_set_msg

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 197 · prototype

```
int TS_MSG_IMPRINT_set_msg(TS_MSG_IMPRINT * a,unsigned char * d,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863652"></a>

## TS_MSG_IMPRINT_get_msg

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 198 · prototype

```
ASN1_OCTET_STRING * TS_MSG_IMPRINT_get_msg(TS_MSG_IMPRINT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863653"></a>

## TS_REQ_set_policy_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 200 · prototype

```
int TS_REQ_set_policy_id(TS_REQ * a,const ASN1_OBJECT * policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863654"></a>

## TS_REQ_get_policy_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 201 · prototype

```
ASN1_OBJECT * TS_REQ_get_policy_id(TS_REQ * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863655"></a>

## TS_REQ_set_nonce

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 203 · prototype

```
int TS_REQ_set_nonce(TS_REQ * a,const ASN1_INTEGER * nonce)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863656"></a>

## TS_REQ_get_nonce

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 204 · prototype

```
const ASN1_INTEGER * TS_REQ_get_nonce(const TS_REQ * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863657"></a>

## TS_REQ_set_cert_req

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 206 · prototype

```
int TS_REQ_set_cert_req(TS_REQ * a,int cert_req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863658"></a>

## TS_REQ_get_cert_req

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 207 · prototype

```
int TS_REQ_get_cert_req(const TS_REQ * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863659"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 209 · prototype

```
STACK_OF(X509_EXTENSION)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1863660"></a>

## TS_REQ_ext_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 210 · prototype

```
void TS_REQ_ext_free(TS_REQ * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863661"></a>

## TS_REQ_get_ext_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 211 · prototype

```
int TS_REQ_get_ext_count(TS_REQ * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863662"></a>

## TS_REQ_get_ext_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 212 · prototype

```
int TS_REQ_get_ext_by_NID(TS_REQ * a,int nid,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863663"></a>

## TS_REQ_get_ext_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 213 · prototype

```
int TS_REQ_get_ext_by_OBJ(TS_REQ * a,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863664"></a>

## TS_REQ_get_ext_by_critical

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 214 · prototype

```
int TS_REQ_get_ext_by_critical(TS_REQ * a,int crit,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863665"></a>

## TS_REQ_get_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 215 · prototype

```
X509_EXTENSION * TS_REQ_get_ext(TS_REQ * a,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863666"></a>

## TS_REQ_delete_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 216 · prototype

```
X509_EXTENSION * TS_REQ_delete_ext(TS_REQ * a,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863667"></a>

## TS_REQ_add_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 217 · prototype

```
int TS_REQ_add_ext(TS_REQ * a,X509_EXTENSION * ex,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863668"></a>

## TS_REQ_get_ext_d2i

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 218 · prototype

```
void * TS_REQ_get_ext_d2i(TS_REQ * a,int nid,int * crit,int * idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863669"></a>

## TS_REQ_print_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 222 · prototype

```
int TS_REQ_print_bio(BIO * bio,TS_REQ * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863670"></a>

## TS_RESP_set_status_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 226 · prototype

```
int TS_RESP_set_status_info(TS_RESP * a,TS_STATUS_INFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863671"></a>

## TS_RESP_get_status_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 227 · prototype

```
TS_STATUS_INFO * TS_RESP_get_status_info(TS_RESP * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863672"></a>

## TS_RESP_set_tst_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 230 · prototype

```
void TS_RESP_set_tst_info(TS_RESP * a,PKCS7 * p7,TS_TST_INFO * tst_info)
```

Комментарий исходника

```
Caller loses ownership of PKCS7 and TS_TST_INFO objects.
```

<a id="sym-1863673"></a>

## TS_RESP_get_token

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 231 · prototype

```
PKCS7 * TS_RESP_get_token(TS_RESP * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863674"></a>

## TS_RESP_get_tst_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 232 · prototype

```
TS_TST_INFO * TS_RESP_get_tst_info(TS_RESP * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863675"></a>

## TS_TST_INFO_set_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 234 · prototype

```
int TS_TST_INFO_set_version(TS_TST_INFO * a,long version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863676"></a>

## TS_TST_INFO_get_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 235 · prototype

```
long TS_TST_INFO_get_version(const TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863677"></a>

## TS_TST_INFO_set_policy_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 237 · prototype

```
int TS_TST_INFO_set_policy_id(TS_TST_INFO * a,ASN1_OBJECT * policy_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863678"></a>

## TS_TST_INFO_get_policy_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 238 · prototype

```
ASN1_OBJECT * TS_TST_INFO_get_policy_id(TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863679"></a>

## TS_TST_INFO_set_msg_imprint

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 240 · prototype

```
int TS_TST_INFO_set_msg_imprint(TS_TST_INFO * a,TS_MSG_IMPRINT * msg_imprint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863680"></a>

## TS_TST_INFO_get_msg_imprint

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 241 · prototype

```
TS_MSG_IMPRINT * TS_TST_INFO_get_msg_imprint(TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863681"></a>

## TS_TST_INFO_set_serial

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 243 · prototype

```
int TS_TST_INFO_set_serial(TS_TST_INFO * a,const ASN1_INTEGER * serial)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863682"></a>

## TS_TST_INFO_get_serial

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 244 · prototype

```
const ASN1_INTEGER * TS_TST_INFO_get_serial(const TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863683"></a>

## TS_TST_INFO_set_time

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 246 · prototype

```
int TS_TST_INFO_set_time(TS_TST_INFO * a,const ASN1_GENERALIZEDTIME * gtime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863684"></a>

## TS_TST_INFO_get_time

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 247 · prototype

```
const ASN1_GENERALIZEDTIME * TS_TST_INFO_get_time(const TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863685"></a>

## TS_TST_INFO_set_accuracy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 249 · prototype

```
int TS_TST_INFO_set_accuracy(TS_TST_INFO * a,TS_ACCURACY * accuracy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863686"></a>

## TS_TST_INFO_get_accuracy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 250 · prototype

```
TS_ACCURACY * TS_TST_INFO_get_accuracy(TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863687"></a>

## TS_ACCURACY_set_seconds

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 252 · prototype

```
int TS_ACCURACY_set_seconds(TS_ACCURACY * a,const ASN1_INTEGER * seconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863688"></a>

## TS_ACCURACY_get_seconds

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 253 · prototype

```
const ASN1_INTEGER * TS_ACCURACY_get_seconds(const TS_ACCURACY * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863689"></a>

## TS_ACCURACY_set_millis

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 255 · prototype

```
int TS_ACCURACY_set_millis(TS_ACCURACY * a,const ASN1_INTEGER * millis)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863690"></a>

## TS_ACCURACY_get_millis

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 256 · prototype

```
const ASN1_INTEGER * TS_ACCURACY_get_millis(const TS_ACCURACY * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863691"></a>

## TS_ACCURACY_set_micros

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 258 · prototype

```
int TS_ACCURACY_set_micros(TS_ACCURACY * a,const ASN1_INTEGER * micros)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863692"></a>

## TS_ACCURACY_get_micros

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 259 · prototype

```
const ASN1_INTEGER * TS_ACCURACY_get_micros(const TS_ACCURACY * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863693"></a>

## TS_TST_INFO_set_ordering

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 261 · prototype

```
int TS_TST_INFO_set_ordering(TS_TST_INFO * a,int ordering)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863694"></a>

## TS_TST_INFO_get_ordering

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 262 · prototype

```
int TS_TST_INFO_get_ordering(const TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863695"></a>

## TS_TST_INFO_set_nonce

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 264 · prototype

```
int TS_TST_INFO_set_nonce(TS_TST_INFO * a,const ASN1_INTEGER * nonce)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863696"></a>

## TS_TST_INFO_get_nonce

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 265 · prototype

```
const ASN1_INTEGER * TS_TST_INFO_get_nonce(const TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863697"></a>

## TS_TST_INFO_set_tsa

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 267 · prototype

```
int TS_TST_INFO_set_tsa(TS_TST_INFO * a,GENERAL_NAME * tsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863698"></a>

## TS_TST_INFO_get_tsa

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 268 · prototype

```
GENERAL_NAME * TS_TST_INFO_get_tsa(TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863699"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 270 · prototype

```
STACK_OF(X509_EXTENSION)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1863700"></a>

## TS_TST_INFO_ext_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 271 · prototype

```
void TS_TST_INFO_ext_free(TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863701"></a>

## TS_TST_INFO_get_ext_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 272 · prototype

```
int TS_TST_INFO_get_ext_count(TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863702"></a>

## TS_TST_INFO_get_ext_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 273 · prototype

```
int TS_TST_INFO_get_ext_by_NID(TS_TST_INFO * a,int nid,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863703"></a>

## TS_TST_INFO_get_ext_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 274 · prototype

```
int TS_TST_INFO_get_ext_by_OBJ(TS_TST_INFO * a,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863704"></a>

## TS_TST_INFO_get_ext_by_critical

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 276 · prototype

```
int TS_TST_INFO_get_ext_by_critical(TS_TST_INFO * a,int crit,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863705"></a>

## TS_TST_INFO_get_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 277 · prototype

```
X509_EXTENSION * TS_TST_INFO_get_ext(TS_TST_INFO * a,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863706"></a>

## TS_TST_INFO_delete_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 278 · prototype

```
X509_EXTENSION * TS_TST_INFO_delete_ext(TS_TST_INFO * a,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863707"></a>

## TS_TST_INFO_add_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 279 · prototype

```
int TS_TST_INFO_add_ext(TS_TST_INFO * a,X509_EXTENSION * ex,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863708"></a>

## TS_TST_INFO_get_ext_d2i

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 280 · prototype

```
void * TS_TST_INFO_get_ext_d2i(TS_TST_INFO * a,int nid,int * crit,int * idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863709"></a>

## DEFINE_STACK_OF_CONST

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 325 · prototype

```
DEFINE_STACK_OF_CONST(EVP_MD)
```

[Одноимённые определения макроса](macros.md#macro-450)

<a id="sym-1863710"></a>

## TS_RESP_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 329 · prototype

```
void TS_RESP_CTX_free(TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863711"></a>

## TS_RESP_CTX_set_signer_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 332 · prototype

```
int TS_RESP_CTX_set_signer_cert(TS_RESP_CTX * ctx,X509 * signer)
```

Комментарий исходника

```
This parameter must be set.
```

<a id="sym-1863712"></a>

## TS_RESP_CTX_set_signer_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 335 · prototype

```
int TS_RESP_CTX_set_signer_key(TS_RESP_CTX * ctx,EVP_PKEY * key)
```

Комментарий исходника

```
This parameter must be set.
```

<a id="sym-1863713"></a>

## TS_RESP_CTX_set_signer_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 337 · prototype

```
int TS_RESP_CTX_set_signer_digest(TS_RESP_CTX * ctx,const EVP_MD * signer_digest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863714"></a>

## TS_RESP_CTX_set_ess_cert_id_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 339 · prototype

```
int TS_RESP_CTX_set_ess_cert_id_digest(TS_RESP_CTX * ctx,const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863715"></a>

## TS_RESP_CTX_set_def_policy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 342 · prototype

```
int TS_RESP_CTX_set_def_policy(TS_RESP_CTX * ctx,const ASN1_OBJECT * def_policy)
```

Комментарий исходника

```
This parameter must be set.
```

<a id="sym-1863716"></a>

## TS_RESP_CTX_set_certs

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 345 · prototype

```
int TS_RESP_CTX_set_certs(TS_RESP_CTX * ctx,STACK_OF (X509)* certs)
```

Комментарий исходника

```
No additional certs are included in the response by default.
```

<a id="sym-1863717"></a>

## TS_RESP_CTX_add_policy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 351 · prototype

```
int TS_RESP_CTX_add_policy(TS_RESP_CTX * ctx,const ASN1_OBJECT * policy)
```

Комментарий исходника

```
Adds a new acceptable policy, only the default policy is accepted by
default.
```

<a id="sym-1863718"></a>

## TS_RESP_CTX_add_md

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 357 · prototype

```
int TS_RESP_CTX_add_md(TS_RESP_CTX * ctx,const EVP_MD * md)
```

Комментарий исходника

```
Adds a new acceptable message digest. Note that no message digests are
accepted by default. The md argument is shared with the caller.
```

<a id="sym-1863719"></a>

## TS_RESP_CTX_set_accuracy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 360 · prototype

```
int TS_RESP_CTX_set_accuracy(TS_RESP_CTX * ctx,int secs,int millis,int micros)
```

Комментарий исходника

```
Accuracy is not included by default.
```

<a id="sym-1863720"></a>

## TS_RESP_CTX_set_clock_precision_digits

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 367 · prototype

```
int TS_RESP_CTX_set_clock_precision_digits(TS_RESP_CTX * ctx,unsigned clock_precision_digits)
```

Комментарий исходника

```
Clock precision digits, i.e. the number of decimal digits: '0' means sec,
'3' msec, '6' usec, and so on. Default is 0.
```

<a id="sym-1863721"></a>

## TS_RESP_CTX_add_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 376 · prototype

```
void TS_RESP_CTX_add_flags(TS_RESP_CTX * ctx,int flags)
```

Комментарий исходника

```
No flags are set by default.
```

<a id="sym-1863722"></a>

## TS_RESP_CTX_set_serial_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 379 · prototype

```
void TS_RESP_CTX_set_serial_cb(TS_RESP_CTX * ctx,TS_serial_cb cb,void * data)
```

Комментарий исходника

```
Default callback always returns a constant.
```

<a id="sym-1863723"></a>

## TS_RESP_CTX_set_time_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 382 · prototype

```
void TS_RESP_CTX_set_time_cb(TS_RESP_CTX * ctx,TS_time_cb cb,void * data)
```

Комментарий исходника

```
Default callback uses the gettimeofday() and gmtime() system calls.
```

<a id="sym-1863724"></a>

## TS_RESP_CTX_set_extension_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 389 · prototype

```
void TS_RESP_CTX_set_extension_cb(TS_RESP_CTX * ctx,TS_extension_cb cb,void * data)
```

Комментарий исходника

```
FIXME: extension handling is not tested yet.
```

<a id="sym-1863725"></a>

## TS_RESP_CTX_set_status_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 393 · prototype

```
int TS_RESP_CTX_set_status_info(TS_RESP_CTX * ctx,int status,const char * text)
```

Комментарий исходника

```
The following methods can be used in the callbacks.
```

<a id="sym-1863726"></a>

## TS_RESP_CTX_set_status_info_cond

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 397 · prototype

```
int TS_RESP_CTX_set_status_info_cond(TS_RESP_CTX * ctx,int status,const char * text)
```

Комментарий исходника

```
Sets the status info only if it is still TS_STATUS_GRANTED.
```

<a id="sym-1863727"></a>

## TS_RESP_CTX_add_failure_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 400 · prototype

```
int TS_RESP_CTX_add_failure_info(TS_RESP_CTX * ctx,int failure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863728"></a>

## TS_RESP_CTX_get_request

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 403 · prototype

```
TS_REQ * TS_RESP_CTX_get_request(TS_RESP_CTX * ctx)
```

Комментарий исходника

```
The get methods below can be used in the extension callback.
```

<a id="sym-1863729"></a>

## TS_RESP_CTX_get_tst_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 405 · prototype

```
TS_TST_INFO * TS_RESP_CTX_get_tst_info(TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863730"></a>

## TS_RESP_create_response

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 412 · prototype

```
TS_RESP * TS_RESP_create_response(TS_RESP_CTX * ctx,BIO * req_bio)
```

Комментарий исходника

```
Creates the signed TS_TST_INFO and puts it in TS_RESP.
In case of errors it sets the status info properly.
Returns NULL only in case of memory allocation/fatal error.
```

<a id="sym-1863731"></a>

## TS_RESP_verify_signature

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 419 · prototype

```
int TS_RESP_verify_signature(PKCS7 * token,STACK_OF (X509)* certs,X509_STORE * store,X509 ** signer_out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863732"></a>

## TS_RESP_verify_response

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 466 · prototype

```
int TS_RESP_verify_response(TS_VERIFY_CTX * ctx,TS_RESP * response)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863733"></a>

## TS_RESP_verify_token

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 467 · prototype

```
int TS_RESP_verify_token(TS_VERIFY_CTX * ctx,PKCS7 * token)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863734"></a>

## TS_VERIFY_CTX_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 472 · prototype

```
TS_VERIFY_CTX * TS_VERIFY_CTX_new(void)
```

Комментарий исходника

```
Declarations related to response verification context,
```

<a id="sym-1863735"></a>

## TS_VERIFY_CTX_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 473 · prototype

```
void TS_VERIFY_CTX_init(TS_VERIFY_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863736"></a>

## TS_VERIFY_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 474 · prototype

```
void TS_VERIFY_CTX_free(TS_VERIFY_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863737"></a>

## TS_VERIFY_CTX_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 475 · prototype

```
void TS_VERIFY_CTX_cleanup(TS_VERIFY_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863738"></a>

## TS_VERIFY_CTX_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 476 · prototype

```
int TS_VERIFY_CTX_set_flags(TS_VERIFY_CTX * ctx,int f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863739"></a>

## TS_VERIFY_CTX_add_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 477 · prototype

```
int TS_VERIFY_CTX_add_flags(TS_VERIFY_CTX * ctx,int f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863740"></a>

## TS_VERIFY_CTX_set_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 478 · prototype

```
BIO * TS_VERIFY_CTX_set_data(TS_VERIFY_CTX * ctx,BIO * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863741"></a>

## TS_VERIFY_CTX_set_imprint

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 479 · prototype

```
unsigned char * TS_VERIFY_CTX_set_imprint(TS_VERIFY_CTX * ctx,unsigned char * hexstr,long len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863742"></a>

## TS_VERIFY_CTX_set_store

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 481 · prototype

```
X509_STORE * TS_VERIFY_CTX_set_store(TS_VERIFY_CTX * ctx,X509_STORE * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863743"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 482 · prototype

```
STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1863744"></a>

## TS_REQ_to_TS_VERIFY_CTX

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 500 · prototype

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

<a id="sym-1863745"></a>

## TS_RESP_print_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 504 · prototype

```
int TS_RESP_print_bio(BIO * bio,TS_RESP * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863746"></a>

## TS_STATUS_INFO_print_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 505 · prototype

```
int TS_STATUS_INFO_print_bio(BIO * bio,TS_STATUS_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863747"></a>

## TS_TST_INFO_print_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 506 · prototype

```
int TS_TST_INFO_print_bio(BIO * bio,TS_TST_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863748"></a>

## TS_ASN1_INTEGER_print_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 510 · prototype

```
int TS_ASN1_INTEGER_print_bio(BIO * bio,const ASN1_INTEGER * num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863749"></a>

## TS_OBJ_print_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 511 · prototype

```
int TS_OBJ_print_bio(BIO * bio,const ASN1_OBJECT * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863750"></a>

## TS_ext_print_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 512 · prototype

```
int TS_ext_print_bio(BIO * bio,const STACK_OF (X509_EXTENSION)* extensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863751"></a>

## TS_X509_ALGOR_print_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 513 · prototype

```
int TS_X509_ALGOR_print_bio(BIO * bio,const X509_ALGOR * alg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863752"></a>

## TS_MSG_IMPRINT_print_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 514 · prototype

```
int TS_MSG_IMPRINT_print_bio(BIO * bio,TS_MSG_IMPRINT * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863753"></a>

## TS_CONF_load_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 521 · prototype

```
X509 * TS_CONF_load_cert(const char * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863754"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 522 · prototype

```
STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1863755"></a>

## TS_CONF_load_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 523 · prototype

```
EVP_PKEY * TS_CONF_load_key(const char * file,const char * pass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863756"></a>

## TS_CONF_get_tsa_section

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 524 · prototype

```
const char * TS_CONF_get_tsa_section(CONF * conf,const char * section)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863757"></a>

## TS_CONF_set_serial

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 525 · prototype

```
int TS_CONF_set_serial(CONF * conf,const char * section,TS_serial_cb cb,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863758"></a>

## TS_CONF_set_crypto_device

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 528 · prototype

```
int TS_CONF_set_crypto_device(CONF * conf,const char * section,const char * device)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863759"></a>

## TS_CONF_set_default_engine

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 530 · prototype

```
int TS_CONF_set_default_engine(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863760"></a>

## TS_CONF_set_signer_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 532 · prototype

```
int TS_CONF_set_signer_cert(CONF * conf,const char * section,const char * cert,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863761"></a>

## TS_CONF_set_certs

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 534 · prototype

```
int TS_CONF_set_certs(CONF * conf,const char * section,const char * certs,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863762"></a>

## TS_CONF_set_signer_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 536 · prototype

```
int TS_CONF_set_signer_key(CONF * conf,const char * section,const char * key,const char * pass,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863763"></a>

## TS_CONF_set_signer_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 539 · prototype

```
int TS_CONF_set_signer_digest(CONF * conf,const char * section,const char * md,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863764"></a>

## TS_CONF_set_def_policy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 541 · prototype

```
int TS_CONF_set_def_policy(CONF * conf,const char * section,const char * policy,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863765"></a>

## TS_CONF_set_policies

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 543 · prototype

```
int TS_CONF_set_policies(CONF * conf,const char * section,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863766"></a>

## TS_CONF_set_digests

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 544 · prototype

```
int TS_CONF_set_digests(CONF * conf,const char * section,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863767"></a>

## TS_CONF_set_accuracy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 545 · prototype

```
int TS_CONF_set_accuracy(CONF * conf,const char * section,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863768"></a>

## TS_CONF_set_clock_precision_digits

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 546 · prototype

```
int TS_CONF_set_clock_precision_digits(CONF * conf,const char * section,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863769"></a>

## TS_CONF_set_ordering

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 548 · prototype

```
int TS_CONF_set_ordering(CONF * conf,const char * section,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863770"></a>

## TS_CONF_set_tsa_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 549 · prototype

```
int TS_CONF_set_tsa_name(CONF * conf,const char * section,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863771"></a>

## TS_CONF_set_ess_cert_id_chain

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 550 · prototype

```
int TS_CONF_set_ess_cert_id_chain(CONF * conf,const char * section,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863772"></a>

## TS_CONF_set_ess_cert_id_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ts.h, строка 552 · prototype

```
int TS_CONF_set_ess_cert_id_digest(CONF * conf,const char * section,TS_RESP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863773"></a>

## ERR_load_TS_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/tserr.h, строка 25 · prototype

```
int ERR_load_TS_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863774"></a>

## txt_db_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/txt_db.h, строка 35 · prototype

```
txt_db_st::STACK_OF(OPENSSL_PSTRING)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1863775"></a>

## txt_db_st::LHASH_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/txt_db.h, строка 36 · prototype

```
txt_db_st::LHASH_OF(OPENSSL_STRING)
```

[Одноимённые определения макроса](macros.md#macro-1521)

<a id="sym-1863776"></a>

## TXT_DB_read

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/txt_db.h, строка 44 · prototype

```
TXT_DB * TXT_DB_read(BIO * in,int num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863777"></a>

## TXT_DB_write

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/txt_db.h, строка 45 · prototype

```
long TXT_DB_write(BIO * out,TXT_DB * db)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863778"></a>

## TXT_DB_create_index

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/txt_db.h, строка 46 · prototype

```
int TXT_DB_create_index(TXT_DB * db,int field,int (* qual)(OPENSSL_STRING *),OPENSSL_LH_HASHFUNC hash,OPENSSL_LH_COMPFUNC cmp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863779"></a>

## TXT_DB_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/txt_db.h, строка 48 · prototype

```
void TXT_DB_free(TXT_DB * db)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863780"></a>

## TXT_DB_get_by_index

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/txt_db.h, строка 49 · prototype

```
OPENSSL_STRING * TXT_DB_get_by_index(TXT_DB * db,int idx,OPENSSL_STRING * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863781"></a>

## TXT_DB_insert

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/txt_db.h, строка 51 · prototype

```
int TXT_DB_insert(TXT_DB * db,OPENSSL_STRING * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863782"></a>

## UI_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 42 · prototype

```
UI * UI_new(void)
```

Комментарий исходника

```
Creators and destructor.
```

<a id="sym-1863783"></a>

## UI_new_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 43 · prototype

```
UI * UI_new_method(const UI_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863784"></a>

## UI_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 44 · prototype

```
void UI_free(UI * ui)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863785"></a>

## UI_add_input_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 89 · prototype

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

<a id="sym-1863786"></a>

## UI_dup_input_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 91 · prototype

```
int UI_dup_input_string(UI * ui,const char * prompt,int flags,char * result_buf,int minsize,int maxsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863787"></a>

## UI_add_verify_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 93 · prototype

```
int UI_add_verify_string(UI * ui,const char * prompt,int flags,char * result_buf,int minsize,int maxsize,const char * test_buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863788"></a>

## UI_dup_verify_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 96 · prototype

```
int UI_dup_verify_string(UI * ui,const char * prompt,int flags,char * result_buf,int minsize,int maxsize,const char * test_buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863789"></a>

## UI_add_input_boolean

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 99 · prototype

```
int UI_add_input_boolean(UI * ui,const char * prompt,const char * action_desc,const char * ok_chars,const char * cancel_chars,int flags,char * result_buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863790"></a>

## UI_dup_input_boolean

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 102 · prototype

```
int UI_dup_input_boolean(UI * ui,const char * prompt,const char * action_desc,const char * ok_chars,const char * cancel_chars,int flags,char * result_buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863791"></a>

## UI_add_info_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 105 · prototype

```
int UI_add_info_string(UI * ui,const char * text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863792"></a>

## UI_dup_info_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 106 · prototype

```
int UI_dup_info_string(UI * ui,const char * text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863793"></a>

## UI_add_error_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 107 · prototype

```
int UI_add_error_string(UI * ui,const char * text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863794"></a>

## UI_dup_error_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 108 · prototype

```
int UI_dup_error_string(UI * ui,const char * text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863795"></a>

## UI_construct_prompt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 152 · prototype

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

<a id="sym-1863796"></a>

## UI_add_user_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 166 · prototype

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

<a id="sym-1863797"></a>

## UI_dup_user_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 172 · prototype

```
int UI_dup_user_data(UI * ui,void * user_data)
```

Комментарий исходника

```
Alternatively, this function is used to duplicate the user data.
This uses the duplicator method function.  The destroy function will
be used to free the user data in this case.
```

<a id="sym-1863798"></a>

## UI_get0_user_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 174 · prototype

```
void * UI_get0_user_data(UI * ui)
```

Комментарий исходника

```
We need a user data retrieving function as well.
```

<a id="sym-1863799"></a>

## UI_get0_result

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 177 · prototype

```
const char * UI_get0_result(UI * ui,int i)
```

Комментарий исходника

```
Return the result associated with a prompt given with the index i.
```

<a id="sym-1863800"></a>

## UI_get_result_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 178 · prototype

```
int UI_get_result_length(UI * ui,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863801"></a>

## UI_process

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 181 · prototype

```
int UI_process(UI * ui)
```

Комментарий исходника

```
When all strings have been added, process the whole thing.
```

<a id="sym-1863802"></a>

## UI_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 188 · prototype

```
int UI_ctrl(UI * ui,int cmd,long i,void * p,void (* f)(void))
```

Комментарий исходника

```
Give a user interface parameterised control commands.  This can be used to
send down an integer, a data pointer or a function pointer, as well as be
used to get information from a UI.
```

<a id="sym-1863803"></a>

## UI_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 210 · prototype

```
int UI_set_ex_data(UI * r,int idx,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863804"></a>

## UI_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 211 · prototype

```
void * UI_get_ex_data(UI * r,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863805"></a>

## UI_set_default_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 214 · prototype

```
void UI_set_default_method(const UI_METHOD * meth)
```

Комментарий исходника

```
Use specific methods instead of the built-in one
```

<a id="sym-1863806"></a>

## UI_get_default_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 215 · prototype

```
const UI_METHOD * UI_get_default_method(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863807"></a>

## UI_get_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 216 · prototype

```
const UI_METHOD * UI_get_method(UI * ui)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863808"></a>

## UI_set_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 217 · prototype

```
const UI_METHOD * UI_set_method(UI * ui,const UI_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863809"></a>

## UI_OpenSSL

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 222 · prototype

```
UI_METHOD * UI_OpenSSL(void)
```

Комментарий исходника

```
The method with all the built-in thingies
```

<a id="sym-1863810"></a>

## UI_null

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 230 · prototype

```
const UI_METHOD * UI_null(void)
```

Комментарий исходника

```
NULL method.  Literally does nothing, but may serve as a placeholder
to avoid internal default.
```

<a id="sym-1863811"></a>

## UI_create_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 296 · prototype

```
UI_METHOD * UI_create_method(const char * name)
```

Комментарий исходника

```
Create and manipulate methods
```

<a id="sym-1863812"></a>

## UI_destroy_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 297 · prototype

```
void UI_destroy_method(UI_METHOD * ui_method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863813"></a>

## UI_method_set_opener

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 298 · prototype

```
int UI_method_set_opener(UI_METHOD * method,int (* opener)(UI * ui))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863814"></a>

## UI_method_set_writer

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 299 · prototype

```
int UI_method_set_writer(UI_METHOD * method,int (* writer)(UI * ui,UI_STRING * uis))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863815"></a>

## UI_method_set_flusher

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 301 · prototype

```
int UI_method_set_flusher(UI_METHOD * method,int (* flusher)(UI * ui))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863816"></a>

## UI_method_set_reader

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 302 · prototype

```
int UI_method_set_reader(UI_METHOD * method,int (* reader)(UI * ui,UI_STRING * uis))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863817"></a>

## UI_method_set_closer

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 304 · prototype

```
int UI_method_set_closer(UI_METHOD * method,int (* closer)(UI * ui))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863818"></a>

## UI_method_set_data_duplicator

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 305 · prototype

```
int UI_method_set_data_duplicator(UI_METHOD * method,void * (* duplicator)(UI * ui,void * ui_data),void (* destructor)(UI * ui,void * ui_data))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863819"></a>

## UI_method_set_prompt_constructor

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 308 · prototype

```
int UI_method_set_prompt_constructor(UI_METHOD * method,char * (* prompt_constructor)(UI * ui,const char * object_desc,const char * object_name))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863820"></a>

## UI_method_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 314 · prototype

```
int UI_method_set_ex_data(UI_METHOD * method,int idx,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863821"></a>

## UI_method_get_opener

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 315 · prototype

```
int (*)(UI *) UI_method_get_opener(const UI_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863822"></a>

## UI_method_get_writer

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 316 · prototype

```
int (*)(UI *,UI_STRING *) UI_method_get_writer(const UI_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863823"></a>

## UI_method_get_flusher

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 317 · prototype

```
int (*)(UI *) UI_method_get_flusher(const UI_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863824"></a>

## UI_method_get_reader

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 318 · prototype

```
int (*)(UI *,UI_STRING *) UI_method_get_reader(const UI_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863825"></a>

## UI_method_get_closer

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 319 · prototype

```
int (*)(UI *) UI_method_get_closer(const UI_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863826"></a>

## UI_method_get_prompt_constructor

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 320 · prototype

```
char * (*)(UI *,const char *,const char *) UI_method_get_prompt_constructor(const UI_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863827"></a>

## UI_method_get_data_duplicator

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 322 · prototype

```
void * (*)(UI *,void *) UI_method_get_data_duplicator(const UI_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863828"></a>

## UI_method_get_data_destructor

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 323 · prototype

```
void (*)(UI *,void *) UI_method_get_data_destructor(const UI_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863829"></a>

## UI_method_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 324 · prototype

```
const void * UI_method_get_ex_data(const UI_METHOD * method,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863830"></a>

## UI_get_string_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 332 · prototype

```
enum:UI_string_types UI_get_string_type(UI_STRING * uis)
```

Комментарий исходника

```
Return type of the UI_STRING
```

<a id="sym-1863831"></a>

## UI_get_input_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 334 · prototype

```
int UI_get_input_flags(UI_STRING * uis)
```

Комментарий исходника

```
Return input flags of the UI_STRING
```

<a id="sym-1863832"></a>

## UI_get0_output_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 336 · prototype

```
const char * UI_get0_output_string(UI_STRING * uis)
```

Комментарий исходника

```
Return the actual string to output (the prompt, info or error)
```

<a id="sym-1863833"></a>

## UI_get0_action_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 341 · prototype

```
const char * UI_get0_action_string(UI_STRING * uis)
```

Комментарий исходника

```
Return the optional action string to output (the boolean prompt
instruction)
```

<a id="sym-1863834"></a>

## UI_get0_result_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 343 · prototype

```
const char * UI_get0_result_string(UI_STRING * uis)
```

Комментарий исходника

```
Return the result of a prompt
```

<a id="sym-1863835"></a>

## UI_get_result_string_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 344 · prototype

```
int UI_get_result_string_length(UI_STRING * uis)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863836"></a>

## UI_get0_test_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 348 · prototype

```
const char * UI_get0_test_string(UI_STRING * uis)
```

Комментарий исходника

```
Return the string to test the result against.  Only useful with verifies.
```

<a id="sym-1863837"></a>

## UI_get_result_minsize

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 350 · prototype

```
int UI_get_result_minsize(UI_STRING * uis)
```

Комментарий исходника

```
Return the required minimum size of the result
```

<a id="sym-1863838"></a>

## UI_get_result_maxsize

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 352 · prototype

```
int UI_get_result_maxsize(UI_STRING * uis)
```

Комментарий исходника

```
Return the required maximum size of the result
```

<a id="sym-1863839"></a>

## UI_set_result

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 354 · prototype

```
int UI_set_result(UI * ui,UI_STRING * uis,const char * result)
```

Комментарий исходника

```
Set the result of a UI_STRING.
```

<a id="sym-1863840"></a>

## UI_set_result_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 355 · prototype

```
int UI_set_result_ex(UI * ui,UI_STRING * uis,const char * result,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863841"></a>

## UI_UTIL_read_pw_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 358 · prototype

```
int UI_UTIL_read_pw_string(char * buf,int length,const char * prompt,int verify)
```

Комментарий исходника

```
A couple of popular utility functions
```

<a id="sym-1863842"></a>

## UI_UTIL_read_pw

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 360 · prototype

```
int UI_UTIL_read_pw(char * buf,char * buff,int size,const char * prompt,int verify)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863843"></a>

## UI_UTIL_wrap_read_pem_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ui.h, строка 362 · prototype

```
UI_METHOD * UI_UTIL_wrap_read_pem_callback(pem_password_cb * cb,int rwflag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863844"></a>

## ERR_load_UI_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/uierr.h, строка 21 · prototype

```
int ERR_load_UI_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863845"></a>

## WHIRLPOOL_Init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/whrlpool.h, строка 37 · prototype

```
int WHIRLPOOL_Init(WHIRLPOOL_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863846"></a>

## WHIRLPOOL_Update

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/whrlpool.h, строка 38 · prototype

```
int WHIRLPOOL_Update(WHIRLPOOL_CTX * c,const void * inp,size_t bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863847"></a>

## WHIRLPOOL_BitUpdate

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/whrlpool.h, строка 39 · prototype

```
void WHIRLPOOL_BitUpdate(WHIRLPOOL_CTX * c,const void * inp,size_t bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863848"></a>

## WHIRLPOOL_Final

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/whrlpool.h, строка 40 · prototype

```
int WHIRLPOOL_Final(unsigned char * md,WHIRLPOOL_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863849"></a>

## WHIRLPOOL

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/whrlpool.h, строка 41 · prototype

```
unsigned char * WHIRLPOOL(const void * inp,size_t bytes,unsigned char * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863850"></a>

## Netscape_certificate_sequence::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 274 · prototype

```
Netscape_certificate_sequence::STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1863851"></a>

## X509_CRL_set_default_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 334 · prototype

```
void X509_CRL_set_default_method(const X509_CRL_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863852"></a>

## X509_CRL_METHOD_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 335 · prototype

```
X509_CRL_METHOD * X509_CRL_METHOD_new(int (* crl_init)(X509_CRL * crl),int (* crl_free)(X509_CRL * crl),int (* crl_lookup)(X509_CRL * crl,X509_REVOKED ** ret,ASN1_INTEGER * ser,X509_NAME * issuer),int (* crl_verify)(X509_CRL * crl,EVP_PKEY * pk))
```

Реализация для этой записи пока не установлена.

<a id="sym-1863853"></a>

## X509_CRL_METHOD_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 343 · prototype

```
void X509_CRL_METHOD_free(X509_CRL_METHOD * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863854"></a>

## X509_CRL_set_meth_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 345 · prototype

```
void X509_CRL_set_meth_data(X509_CRL * crl,void * dat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863855"></a>

## X509_CRL_get_meth_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 346 · prototype

```
void * X509_CRL_get_meth_data(X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863856"></a>

## X509_verify_cert_error_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 348 · prototype

```
const char * X509_verify_cert_error_string(long n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863857"></a>

## X509_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 350 · prototype

```
int X509_verify(X509 * a,EVP_PKEY * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863858"></a>

## X509_REQ_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 352 · prototype

```
int X509_REQ_verify(X509_REQ * a,EVP_PKEY * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863859"></a>

## X509_CRL_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 353 · prototype

```
int X509_CRL_verify(X509_CRL * a,EVP_PKEY * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863860"></a>

## NETSCAPE_SPKI_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 354 · prototype

```
int NETSCAPE_SPKI_verify(NETSCAPE_SPKI * a,EVP_PKEY * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863861"></a>

## NETSCAPE_SPKI_b64_decode

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 356 · prototype

```
NETSCAPE_SPKI * NETSCAPE_SPKI_b64_decode(const char * str,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863862"></a>

## NETSCAPE_SPKI_b64_encode

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 357 · prototype

```
char * NETSCAPE_SPKI_b64_encode(NETSCAPE_SPKI * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863863"></a>

## NETSCAPE_SPKI_get_pubkey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 358 · prototype

```
EVP_PKEY * NETSCAPE_SPKI_get_pubkey(NETSCAPE_SPKI * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863864"></a>

## NETSCAPE_SPKI_set_pubkey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 359 · prototype

```
int NETSCAPE_SPKI_set_pubkey(NETSCAPE_SPKI * x,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863865"></a>

## NETSCAPE_SPKI_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 361 · prototype

```
int NETSCAPE_SPKI_print(BIO * out,NETSCAPE_SPKI * spki)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863866"></a>

## X509_signature_dump

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 363 · prototype

```
int X509_signature_dump(BIO * bp,const ASN1_STRING * sig,int indent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863867"></a>

## X509_signature_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 364 · prototype

```
int X509_signature_print(BIO * bp,const X509_ALGOR * alg,const ASN1_STRING * sig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863868"></a>

## X509_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 367 · prototype

```
int X509_sign(X509 * x,EVP_PKEY * pkey,const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863869"></a>

## X509_sign_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 368 · prototype

```
int X509_sign_ctx(X509 * x,EVP_MD_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863870"></a>

## X509_http_nbio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 370 · prototype

```
int X509_http_nbio(OCSP_REQ_CTX * rctx,X509 ** pcert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863871"></a>

## X509_REQ_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 372 · prototype

```
int X509_REQ_sign(X509_REQ * x,EVP_PKEY * pkey,const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863872"></a>

## X509_REQ_sign_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 373 · prototype

```
int X509_REQ_sign_ctx(X509_REQ * x,EVP_MD_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863873"></a>

## X509_CRL_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 374 · prototype

```
int X509_CRL_sign(X509_CRL * x,EVP_PKEY * pkey,const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863874"></a>

## X509_CRL_sign_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 375 · prototype

```
int X509_CRL_sign_ctx(X509_CRL * x,EVP_MD_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863875"></a>

## X509_CRL_http_nbio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 377 · prototype

```
int X509_CRL_http_nbio(OCSP_REQ_CTX * rctx,X509_CRL ** pcrl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863876"></a>

## NETSCAPE_SPKI_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 379 · prototype

```
int NETSCAPE_SPKI_sign(NETSCAPE_SPKI * x,EVP_PKEY * pkey,const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863877"></a>

## X509_pubkey_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 381 · prototype

```
int X509_pubkey_digest(const X509 * data,const EVP_MD * type,unsigned char * md,unsigned int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863878"></a>

## X509_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 383 · prototype

```
int X509_digest(const X509 * data,const EVP_MD * type,unsigned char * md,unsigned int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863879"></a>

## X509_CRL_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 385 · prototype

```
int X509_CRL_digest(const X509_CRL * data,const EVP_MD * type,unsigned char * md,unsigned int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863880"></a>

## X509_REQ_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 387 · prototype

```
int X509_REQ_digest(const X509_REQ * data,const EVP_MD * type,unsigned char * md,unsigned int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863881"></a>

## X509_NAME_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 389 · prototype

```
int X509_NAME_digest(const X509_NAME * data,const EVP_MD * type,unsigned char * md,unsigned int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863882"></a>

## d2i_X509_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 393 · prototype

```
X509 * d2i_X509_fp(FILE * fp,X509 ** x509)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863883"></a>

## i2d_X509_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 394 · prototype

```
int i2d_X509_fp(FILE * fp,X509 * x509)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863884"></a>

## d2i_X509_CRL_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 395 · prototype

```
X509_CRL * d2i_X509_CRL_fp(FILE * fp,X509_CRL ** crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863885"></a>

## i2d_X509_CRL_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 396 · prototype

```
int i2d_X509_CRL_fp(FILE * fp,X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863886"></a>

## d2i_X509_REQ_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 397 · prototype

```
X509_REQ * d2i_X509_REQ_fp(FILE * fp,X509_REQ ** req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863887"></a>

## i2d_X509_REQ_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 398 · prototype

```
int i2d_X509_REQ_fp(FILE * fp,X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863888"></a>

## d2i_RSAPrivateKey_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 400 · prototype

```
RSA * d2i_RSAPrivateKey_fp(FILE * fp,RSA ** rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863889"></a>

## i2d_RSAPrivateKey_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 401 · prototype

```
int i2d_RSAPrivateKey_fp(FILE * fp,RSA * rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863890"></a>

## d2i_RSAPublicKey_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 402 · prototype

```
RSA * d2i_RSAPublicKey_fp(FILE * fp,RSA ** rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863891"></a>

## i2d_RSAPublicKey_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 403 · prototype

```
int i2d_RSAPublicKey_fp(FILE * fp,RSA * rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863892"></a>

## d2i_RSA_PUBKEY_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 404 · prototype

```
RSA * d2i_RSA_PUBKEY_fp(FILE * fp,RSA ** rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863893"></a>

## i2d_RSA_PUBKEY_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 405 · prototype

```
int i2d_RSA_PUBKEY_fp(FILE * fp,RSA * rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863894"></a>

## d2i_DSA_PUBKEY_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 408 · prototype

```
DSA * d2i_DSA_PUBKEY_fp(FILE * fp,DSA ** dsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863895"></a>

## i2d_DSA_PUBKEY_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 409 · prototype

```
int i2d_DSA_PUBKEY_fp(FILE * fp,DSA * dsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863896"></a>

## d2i_DSAPrivateKey_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 410 · prototype

```
DSA * d2i_DSAPrivateKey_fp(FILE * fp,DSA ** dsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863897"></a>

## i2d_DSAPrivateKey_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 411 · prototype

```
int i2d_DSAPrivateKey_fp(FILE * fp,DSA * dsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863898"></a>

## d2i_EC_PUBKEY_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 414 · prototype

```
EC_KEY * d2i_EC_PUBKEY_fp(FILE * fp,EC_KEY ** eckey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863899"></a>

## i2d_EC_PUBKEY_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 415 · prototype

```
int i2d_EC_PUBKEY_fp(FILE * fp,EC_KEY * eckey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863900"></a>

## d2i_ECPrivateKey_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 416 · prototype

```
EC_KEY * d2i_ECPrivateKey_fp(FILE * fp,EC_KEY ** eckey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863901"></a>

## i2d_ECPrivateKey_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 417 · prototype

```
int i2d_ECPrivateKey_fp(FILE * fp,EC_KEY * eckey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863902"></a>

## d2i_PKCS8_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 419 · prototype

```
X509_SIG * d2i_PKCS8_fp(FILE * fp,X509_SIG ** p8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863903"></a>

## i2d_PKCS8_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 420 · prototype

```
int i2d_PKCS8_fp(FILE * fp,X509_SIG * p8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863904"></a>

## d2i_PKCS8_PRIV_KEY_INFO_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 421 · prototype

```
PKCS8_PRIV_KEY_INFO * d2i_PKCS8_PRIV_KEY_INFO_fp(FILE * fp,PKCS8_PRIV_KEY_INFO ** p8inf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863905"></a>

## i2d_PKCS8_PRIV_KEY_INFO_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 423 · prototype

```
int i2d_PKCS8_PRIV_KEY_INFO_fp(FILE * fp,PKCS8_PRIV_KEY_INFO * p8inf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863906"></a>

## i2d_PKCS8PrivateKeyInfo_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 424 · prototype

```
int i2d_PKCS8PrivateKeyInfo_fp(FILE * fp,EVP_PKEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863907"></a>

## i2d_PrivateKey_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 425 · prototype

```
int i2d_PrivateKey_fp(FILE * fp,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863908"></a>

## d2i_PrivateKey_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 426 · prototype

```
EVP_PKEY * d2i_PrivateKey_fp(FILE * fp,EVP_PKEY ** a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863909"></a>

## i2d_PUBKEY_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 427 · prototype

```
int i2d_PUBKEY_fp(FILE * fp,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863910"></a>

## d2i_PUBKEY_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 428 · prototype

```
EVP_PKEY * d2i_PUBKEY_fp(FILE * fp,EVP_PKEY ** a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863911"></a>

## d2i_X509_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 431 · prototype

```
X509 * d2i_X509_bio(BIO * bp,X509 ** x509)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863912"></a>

## i2d_X509_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 432 · prototype

```
int i2d_X509_bio(BIO * bp,X509 * x509)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863913"></a>

## d2i_X509_CRL_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 433 · prototype

```
X509_CRL * d2i_X509_CRL_bio(BIO * bp,X509_CRL ** crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863914"></a>

## i2d_X509_CRL_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 434 · prototype

```
int i2d_X509_CRL_bio(BIO * bp,X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863915"></a>

## d2i_X509_REQ_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 435 · prototype

```
X509_REQ * d2i_X509_REQ_bio(BIO * bp,X509_REQ ** req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863916"></a>

## i2d_X509_REQ_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 436 · prototype

```
int i2d_X509_REQ_bio(BIO * bp,X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863917"></a>

## d2i_RSAPrivateKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 438 · prototype

```
RSA * d2i_RSAPrivateKey_bio(BIO * bp,RSA ** rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863918"></a>

## i2d_RSAPrivateKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 439 · prototype

```
int i2d_RSAPrivateKey_bio(BIO * bp,RSA * rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863919"></a>

## d2i_RSAPublicKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 440 · prototype

```
RSA * d2i_RSAPublicKey_bio(BIO * bp,RSA ** rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863920"></a>

## i2d_RSAPublicKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 441 · prototype

```
int i2d_RSAPublicKey_bio(BIO * bp,RSA * rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863921"></a>

## d2i_RSA_PUBKEY_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 442 · prototype

```
RSA * d2i_RSA_PUBKEY_bio(BIO * bp,RSA ** rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863922"></a>

## i2d_RSA_PUBKEY_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 443 · prototype

```
int i2d_RSA_PUBKEY_bio(BIO * bp,RSA * rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863923"></a>

## d2i_DSA_PUBKEY_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 446 · prototype

```
DSA * d2i_DSA_PUBKEY_bio(BIO * bp,DSA ** dsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863924"></a>

## i2d_DSA_PUBKEY_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 447 · prototype

```
int i2d_DSA_PUBKEY_bio(BIO * bp,DSA * dsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863925"></a>

## d2i_DSAPrivateKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 448 · prototype

```
DSA * d2i_DSAPrivateKey_bio(BIO * bp,DSA ** dsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863926"></a>

## i2d_DSAPrivateKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 449 · prototype

```
int i2d_DSAPrivateKey_bio(BIO * bp,DSA * dsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863927"></a>

## d2i_EC_PUBKEY_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 452 · prototype

```
EC_KEY * d2i_EC_PUBKEY_bio(BIO * bp,EC_KEY ** eckey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863928"></a>

## i2d_EC_PUBKEY_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 453 · prototype

```
int i2d_EC_PUBKEY_bio(BIO * bp,EC_KEY * eckey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863929"></a>

## d2i_ECPrivateKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 454 · prototype

```
EC_KEY * d2i_ECPrivateKey_bio(BIO * bp,EC_KEY ** eckey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863930"></a>

## i2d_ECPrivateKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 455 · prototype

```
int i2d_ECPrivateKey_bio(BIO * bp,EC_KEY * eckey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863931"></a>

## d2i_PKCS8_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 457 · prototype

```
X509_SIG * d2i_PKCS8_bio(BIO * bp,X509_SIG ** p8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863932"></a>

## i2d_PKCS8_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 458 · prototype

```
int i2d_PKCS8_bio(BIO * bp,X509_SIG * p8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863933"></a>

## d2i_PKCS8_PRIV_KEY_INFO_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 459 · prototype

```
PKCS8_PRIV_KEY_INFO * d2i_PKCS8_PRIV_KEY_INFO_bio(BIO * bp,PKCS8_PRIV_KEY_INFO ** p8inf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863934"></a>

## i2d_PKCS8_PRIV_KEY_INFO_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 461 · prototype

```
int i2d_PKCS8_PRIV_KEY_INFO_bio(BIO * bp,PKCS8_PRIV_KEY_INFO * p8inf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863935"></a>

## i2d_PKCS8PrivateKeyInfo_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 462 · prototype

```
int i2d_PKCS8PrivateKeyInfo_bio(BIO * bp,EVP_PKEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863936"></a>

## i2d_PrivateKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 463 · prototype

```
int i2d_PrivateKey_bio(BIO * bp,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863937"></a>

## d2i_PrivateKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 464 · prototype

```
EVP_PKEY * d2i_PrivateKey_bio(BIO * bp,EVP_PKEY ** a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863938"></a>

## i2d_PUBKEY_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 465 · prototype

```
int i2d_PUBKEY_bio(BIO * bp,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863939"></a>

## d2i_PUBKEY_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 466 · prototype

```
EVP_PKEY * d2i_PUBKEY_bio(BIO * bp,EVP_PKEY ** a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863940"></a>

## X509_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 468 · prototype

```
X509 * X509_dup(X509 * x509)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863941"></a>

## X509_ATTRIBUTE_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 469 · prototype

```
X509_ATTRIBUTE * X509_ATTRIBUTE_dup(X509_ATTRIBUTE * xa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863942"></a>

## X509_EXTENSION_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 470 · prototype

```
X509_EXTENSION * X509_EXTENSION_dup(X509_EXTENSION * ex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863943"></a>

## X509_CRL_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 471 · prototype

```
X509_CRL * X509_CRL_dup(X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863944"></a>

## X509_REVOKED_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 472 · prototype

```
X509_REVOKED * X509_REVOKED_dup(X509_REVOKED * rev)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863945"></a>

## X509_REQ_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 473 · prototype

```
X509_REQ * X509_REQ_dup(X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863946"></a>

## X509_ALGOR_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 474 · prototype

```
X509_ALGOR * X509_ALGOR_dup(X509_ALGOR * xn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863947"></a>

## X509_ALGOR_set0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 475 · prototype

```
int X509_ALGOR_set0(X509_ALGOR * alg,ASN1_OBJECT * aobj,int ptype,void * pval)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863948"></a>

## X509_ALGOR_get0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 477 · prototype

```
void X509_ALGOR_get0(const ASN1_OBJECT ** paobj,int * pptype,const void ** ppval,const X509_ALGOR * algor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863949"></a>

## X509_ALGOR_set_md

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 479 · prototype

```
void X509_ALGOR_set_md(X509_ALGOR * alg,const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863950"></a>

## X509_ALGOR_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 480 · prototype

```
int X509_ALGOR_cmp(const X509_ALGOR * a,const X509_ALGOR * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863951"></a>

## X509_ALGOR_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 481 · prototype

```
int X509_ALGOR_copy(X509_ALGOR * dest,const X509_ALGOR * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863952"></a>

## X509_NAME_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 483 · prototype

```
X509_NAME * X509_NAME_dup(X509_NAME * xn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863953"></a>

## X509_NAME_ENTRY_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 484 · prototype

```
X509_NAME_ENTRY * X509_NAME_ENTRY_dup(X509_NAME_ENTRY * ne)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863954"></a>

## X509_cmp_time

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 486 · prototype

```
int X509_cmp_time(const ASN1_TIME * s,time_t * t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863955"></a>

## X509_cmp_current_time

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 487 · prototype

```
int X509_cmp_current_time(const ASN1_TIME * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863956"></a>

## X509_time_adj

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 488 · prototype

```
ASN1_TIME * X509_time_adj(ASN1_TIME * s,long adj,time_t * t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863957"></a>

## X509_time_adj_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 489 · prototype

```
ASN1_TIME * X509_time_adj_ex(ASN1_TIME * s,int offset_day,long offset_sec,time_t * t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863958"></a>

## X509_gmtime_adj

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 491 · prototype

```
ASN1_TIME * X509_gmtime_adj(ASN1_TIME * s,long adj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863959"></a>

## X509_get_default_cert_area

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 493 · prototype

```
const char * X509_get_default_cert_area(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863960"></a>

## X509_get_default_cert_dir

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 494 · prototype

```
const char * X509_get_default_cert_dir(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863961"></a>

## X509_get_default_cert_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 495 · prototype

```
const char * X509_get_default_cert_file(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863962"></a>

## X509_get_default_cert_dir_env

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 496 · prototype

```
const char * X509_get_default_cert_dir_env(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863963"></a>

## X509_get_default_cert_file_env

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 497 · prototype

```
const char * X509_get_default_cert_file_env(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863964"></a>

## X509_get_default_private_dir

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 498 · prototype

```
const char * X509_get_default_private_dir(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863965"></a>

## X509_to_X509_REQ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 500 · prototype

```
X509_REQ * X509_to_X509_REQ(X509 * x,EVP_PKEY * pkey,const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863966"></a>

## X509_REQ_to_X509

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 501 · prototype

```
X509 * X509_REQ_to_X509(X509_REQ * r,int days,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863967"></a>

## DECLARE_ASN1_ENCODE_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 504 · prototype

```
X509_ALGOR DECLARE_ASN1_ENCODE_FUNCTIONS(X509_ALGORS,X509_ALGORS,X509_ALGORS)
```

[Одноимённые определения макроса](macros.md#macro-234)

<a id="sym-1863968"></a>

## X509_PUBKEY_get0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 510 · prototype

```
EVP_PKEY * X509_PUBKEY_get0(X509_PUBKEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863969"></a>

## X509_PUBKEY_get

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 511 · prototype

```
EVP_PKEY * X509_PUBKEY_get(X509_PUBKEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863970"></a>

## X509_get_pubkey_parameters

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 512 · prototype

```
int X509_get_pubkey_parameters(EVP_PKEY * pkey,STACK_OF (X509)* chain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863971"></a>

## X509_get_pathlen

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 513 · prototype

```
long X509_get_pathlen(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863972"></a>

## i2d_PUBKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 514 · prototype

```
int i2d_PUBKEY(EVP_PKEY * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863973"></a>

## d2i_PUBKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 515 · prototype

```
EVP_PKEY * d2i_PUBKEY(EVP_PKEY ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863974"></a>

## i2d_RSA_PUBKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 517 · prototype

```
int i2d_RSA_PUBKEY(RSA * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863975"></a>

## d2i_RSA_PUBKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 518 · prototype

```
RSA * d2i_RSA_PUBKEY(RSA ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863976"></a>

## i2d_DSA_PUBKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 521 · prototype

```
int i2d_DSA_PUBKEY(DSA * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863977"></a>

## d2i_DSA_PUBKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 522 · prototype

```
DSA * d2i_DSA_PUBKEY(DSA ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863978"></a>

## i2d_EC_PUBKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 525 · prototype

```
int i2d_EC_PUBKEY(EC_KEY * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863979"></a>

## d2i_EC_PUBKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 526 · prototype

```
EC_KEY * d2i_EC_PUBKEY(EC_KEY ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863980"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 529 · prototype

```
DECLARE_ASN1_FUNCTIONS(X509_SIG)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1863981"></a>

## X509_SIG_getm

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 532 · prototype

```
void X509_SIG_getm(X509_SIG * sig,X509_ALGOR ** palg,ASN1_OCTET_STRING ** pdigest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863982"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 536 · prototype

```
X509_REQ_INFO DECLARE_ASN1_FUNCTIONS(X509_REQ)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1863983"></a>

## DECLARE_ASN1_ENCODE_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 542 · prototype

```
X509_EXTENSION DECLARE_ASN1_ENCODE_FUNCTIONS(X509_EXTENSIONS,X509_EXTENSIONS,X509_EXTENSIONS)
```

[Одноимённые определения макроса](macros.md#macro-234)

<a id="sym-1863984"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 552 · prototype

```
X509_CINF DECLARE_ASN1_FUNCTIONS(X509)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1863985"></a>

## X509_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 558 · prototype

```
void * X509_get_ex_data(X509 * r,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863986"></a>

## i2d_X509_AUX

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 559 · prototype

```
int i2d_X509_AUX(X509 * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863987"></a>

## d2i_X509_AUX

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 560 · prototype

```
X509 * d2i_X509_AUX(X509 ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863988"></a>

## i2d_re_X509_tbs

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 562 · prototype

```
int i2d_re_X509_tbs(X509 * x,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863989"></a>

## X509_SIG_INFO_get

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 564 · prototype

```
int X509_SIG_INFO_get(const X509_SIG_INFO * siginf,int * mdnid,int * pknid,int * secbits,uint32_t * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863990"></a>

## X509_SIG_INFO_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 566 · prototype

```
void X509_SIG_INFO_set(X509_SIG_INFO * siginf,int mdnid,int pknid,int secbits,uint32_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863991"></a>

## X509_get_signature_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 569 · prototype

```
int X509_get_signature_info(X509 * x,int * mdnid,int * pknid,int * secbits,uint32_t * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863992"></a>

## X509_get0_signature

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 572 · prototype

```
void X509_get0_signature(const ASN1_BIT_STRING ** psig,const X509_ALGOR ** palg,const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863993"></a>

## X509_get_signature_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 574 · prototype

```
int X509_get_signature_nid(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863994"></a>

## X509_trusted

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 576 · prototype

```
int X509_trusted(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863995"></a>

## X509_alias_set1

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 577 · prototype

```
int X509_alias_set1(X509 * x,const unsigned char * name,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863996"></a>

## X509_keyid_set1

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 578 · prototype

```
int X509_keyid_set1(X509 * x,const unsigned char * id,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863997"></a>

## X509_alias_get0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 579 · prototype

```
unsigned char * X509_alias_get0(X509 * x,int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863998"></a>

## X509_keyid_get0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 580 · prototype

```
unsigned char * X509_keyid_get0(X509 * x,int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1863999"></a>

## X509_TRUST_set_default

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 581 · prototype

```
int (*)(int,X509 *,int) X509_TRUST_set_default(int (* trust)(int,X509 *,int))
```

Реализация для этой записи пока не установлена.

<a id="sym-1864000"></a>

## X509_TRUST_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 583 · prototype

```
int X509_TRUST_set(int * t,int trust)
```

Реализация для этой записи пока не установлена.

