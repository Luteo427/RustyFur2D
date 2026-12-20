# Записи 2087001–2088000

[По модулям](README.md) · [Предыдущий том](symbols-2087.md) · [Следующий том](symbols-2089.md)

<a id="sym-2087001"></a>

## lws_genhmac_size

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 1704 · prototype

```
LWS_VISIBLE LWS_EXTERN size_t LWS_WARN_UNUSED_RESULT lws_genhmac_size(enum lws_genhmac_types type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087002"></a>

## lws_genhash_init

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 1714 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_genhash_init(struct lws_genhash_ctx * ctx,enum lws_genhash_types type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087003"></a>

## lws_genhash_update

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 1725 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_genhash_update(struct lws_genhash_ctx * ctx,const void * in,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087004"></a>

## lws_genhash_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 1739 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_genhash_destroy(struct lws_genhash_ctx * ctx,void * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087005"></a>

## lws_genhmac_init

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 1754 · prototype

```
int lws_genhmac_init(struct lws_genhmac_ctx * ctx,enum lws_genhmac_types type,const uint8_t * key,size_t key_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087006"></a>

## lws_genhmac_update

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 1768 · prototype

```
int lws_genhmac_update(struct lws_genhmac_ctx * ctx,const void * in,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087007"></a>

## lws_genhmac_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 1782 · prototype

```
int lws_genhmac_destroy(struct lws_genhmac_ctx * ctx,void * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087008"></a>

## lws_jwk_destroy_genrsa_elements

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 1841 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_jwk_destroy_genrsa_elements(struct lws_genrsa_elements * el)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087009"></a>

## lws_genrsa_create

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 1856 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_genrsa_create(struct lws_genrsa_ctx * ctx,struct lws_genrsa_elements * el)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087010"></a>

## lws_genrsa_new_keypair

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 1873 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_genrsa_new_keypair(struct lws_context * context,struct lws_genrsa_ctx * ctx,struct lws_genrsa_elements * el,int bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087011"></a>

## lws_genrsa_public_decrypt

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 1891 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_genrsa_public_decrypt(struct lws_genrsa_ctx * ctx,const uint8_t * in,size_t in_len,uint8_t * out,size_t out_max)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087012"></a>

## lws_genrsa_public_verify

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 1907 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_genrsa_public_verify(struct lws_genrsa_ctx * ctx,const uint8_t * in,enum lws_genhash_types hash_type,const uint8_t * sig,size_t sig_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087013"></a>

## lws_genrsa_public_sign

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 1924 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_genrsa_public_sign(struct lws_genrsa_ctx * ctx,const uint8_t * in,enum lws_genhash_types hash_type,uint8_t * sig,size_t sig_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087014"></a>

## lws_genrsa_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 1937 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_genrsa_destroy(struct lws_genrsa_ctx * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087015"></a>

## lws_genrsa_render_pkey_asn1

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 1949 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_genrsa_render_pkey_asn1(struct lws_genrsa_ctx * ctx,int _private,uint8_t * pkey_asn1,size_t pkey_asn1_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087016"></a>

## lws_jwk_import

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 1984 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_jwk_import(struct lws_jwk * s,const char * in,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087017"></a>

## lws_jwk_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 1993 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_jwk_destroy(struct lws_jwk * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087018"></a>

## lws_jwk_export

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 2007 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_jwk_export(struct lws_jwk * s,int _private,char * p,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087019"></a>

## lws_jwk_load

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 2017 · prototype

```
LWS_VISIBLE int lws_jwk_load(struct lws_jwk * s,const char * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087020"></a>

## lws_jwk_save

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 2027 · prototype

```
LWS_VISIBLE int lws_jwk_save(struct lws_jwk * s,const char * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087021"></a>

## lws_jwk_rfc7638_fingerprint

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 2037 · prototype

```
LWS_VISIBLE int lws_jwk_rfc7638_fingerprint(struct lws_jwk * s,char * digest32)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087022"></a>

## lws_jws_confirm_sig

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 2054 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_jws_confirm_sig(const char * in,size_t len,struct lws_jwk * jwk)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087023"></a>

## lws_jws_sign_from_b64

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 2080 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_jws_sign_from_b64(const char * b64_hdr,size_t hdr_len,const char * b64_pay,size_t pay_len,char * b64_sig,size_t sig_len,enum lws_genhash_types hash_type,struct lws_jwk * jwk)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087024"></a>

## lws_jws_create_packet

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 2103 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_jws_create_packet(struct lws_jwk * jwk,const char * payload,size_t len,const char * nonce,char * out,size_t out_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087025"></a>

## lws_jws_base64_enc

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 2117 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_jws_base64_enc(const char * in,size_t in_len,char * out,size_t out_max)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087026"></a>

## lws_set_extension_option

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 2253 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_set_extension_option(struct lws * wsi,const char * ext_name,const char * opt_name,const char * opt_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087027"></a>

## lws_ext_parse_options

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 2267 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_ext_parse_options(const struct lws_extension * ext,struct lws * wsi,void * ext_user,const struct lws_ext_options * opts,const char * o,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087028"></a>

## lws_extension_callback_pm_deflate

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 2284 · prototype

```
LWS_EXTERN int lws_extension_callback_pm_deflate(struct lws_context * context,const struct lws_extension * ext,struct lws * wsi,enum lws_extension_callback_reasons reason,void * user,void * in,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087029"></a>

## lws_vhost_name_to_protocol

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 2368 · prototype

```
LWS_VISIBLE LWS_EXTERN const struct lws_protocols * lws_vhost_name_to_protocol(struct lws_vhost * vh,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087030"></a>

## lws_get_protocol

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 2380 · prototype

```
LWS_VISIBLE LWS_EXTERN const struct lws_protocols * lws_get_protocol(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087031"></a>

## lws_protocol_get

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 2384 · prototype

```
LWS_VISIBLE LWS_EXTERN const struct lws_protocols * lws_protocol_get(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087032"></a>

## lws_protocol_vh_priv_zalloc

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 2397 · prototype

```
LWS_VISIBLE LWS_EXTERN void * lws_protocol_vh_priv_zalloc(struct lws_vhost * vhost,const struct lws_protocols * prot,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087033"></a>

## lws_protocol_vh_priv_get

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 2410 · prototype

```
LWS_VISIBLE LWS_EXTERN void * lws_protocol_vh_priv_get(struct lws_vhost * vhost,const struct lws_protocols * prot)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087034"></a>

## lws_adjust_protocol_psds

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 2427 · prototype

```
LWS_VISIBLE LWS_EXTERN void * lws_adjust_protocol_psds(struct lws * wsi,size_t new_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087035"></a>

## lws_finalize_startup

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 2438 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_finalize_startup(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087036"></a>

## lws_pvo_search

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 2449 · prototype

```
LWS_VISIBLE LWS_EXTERN const struct lws_protocol_vhost_options * lws_pvo_search(const struct lws_protocol_vhost_options * pvo,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087037"></a>

## lws_protocol_init

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 2452 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_protocol_init(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087038"></a>

## lws_create_context

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3034 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws_context * lws_create_context(const struct lws_context_creation_info * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087039"></a>

## lws_context_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3046 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_context_destroy(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087040"></a>

## lws_context_deprecate

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3077 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_context_deprecate(struct lws_context * context,lws_reload_func cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087041"></a>

## lws_context_is_deprecated

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3080 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_context_is_deprecated(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087042"></a>

## lws_set_proxy

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3100 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_set_proxy(struct lws_vhost * vhost,const char * proxy)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087043"></a>

## lws_set_socks

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3120 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_set_socks(struct lws_vhost * vhost,const char * socks)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087044"></a>

## lws_create_vhost

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3134 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws_vhost * lws_create_vhost(struct lws_context * context,const struct lws_context_creation_info * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087045"></a>

## lws_vhost_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3151 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_vhost_destroy(struct lws_vhost * vh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087046"></a>

## lwsws_get_config_globals

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3168 · prototype

```
LWS_VISIBLE LWS_EXTERN int lwsws_get_config_globals(struct lws_context_creation_info * info,const char * d,char ** config_strings,int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087047"></a>

## lwsws_get_config_vhosts

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3187 · prototype

```
LWS_VISIBLE LWS_EXTERN int lwsws_get_config_vhosts(struct lws_context * context,struct lws_context_creation_info * info,const char * d,char ** config_strings,int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087048"></a>

## lws_vhost_get

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3193 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws_vhost * lws_vhost_get(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087049"></a>

## lws_get_vhost

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3201 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws_vhost * lws_get_vhost(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087050"></a>

## lws_get_vhost_name

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3209 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_get_vhost_name(struct lws_vhost * vhost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087051"></a>

## lws_get_vhost_port

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3217 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_get_vhost_port(struct lws_vhost * vhost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087052"></a>

## lws_get_vhost_user

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3225 · prototype

```
LWS_VISIBLE LWS_EXTERN void * lws_get_vhost_user(struct lws_vhost * vhost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087053"></a>

## lws_get_vhost_iface

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3233 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_get_vhost_iface(struct lws_vhost * vhost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087054"></a>

## lws_json_dump_vhost

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3243 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_json_dump_vhost(const struct lws_vhost * vh,char * buf,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087055"></a>

## lws_json_dump_context

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3256 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_json_dump_context(const struct lws_context * context,char * buf,int len,int hide_vhosts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087056"></a>

## lws_vhost_user

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3268 · prototype

```
LWS_VISIBLE LWS_EXTERN void * lws_vhost_user(struct lws_vhost * vhost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087057"></a>

## lws_context_user

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3280 · prototype

```
LWS_VISIBLE LWS_EXTERN void * lws_context_user(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087058"></a>

## lws_client_connect_via_info

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3487 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_client_connect_via_info(struct lws_client_connect_info * ccinfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087059"></a>

## lws_client_connect

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3511 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * LWS_WARN_UNUSED_RESULT lws_client_connect(struct lws_context * clients,const char * address,int port,int ssl_connection,const char * path,const char * host,const char * origin,const char * protocol,int ietf_version_or_minus_one)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087060"></a>

## lws_client_connect_extended

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3537 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * LWS_WARN_UNUSED_RESULT lws_client_connect_extended(struct lws_context * clients,const char * address,int port,int ssl_connection,const char * path,const char * host,const char * origin,const char * protocol,int ietf_version_or_minus_one,void * userdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087061"></a>

## lws_init_vhost_client_ssl

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3569 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_init_vhost_client_ssl(const struct lws_context_creation_info * info,struct lws_vhost * vhost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087062"></a>

## lws_http_client_read

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3592 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_http_client_read(struct lws * wsi,char ** buf,int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087063"></a>

## lws_http_client_http_response

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3606 · prototype

```
LWS_VISIBLE LWS_EXTERN unsigned int lws_http_client_http_response(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087064"></a>

## lws_client_http_body_pending

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3609 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_client_http_body_pending(struct lws * wsi,int something_left_to_send)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087065"></a>

## lws_service

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3674 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_service(struct lws_context * context,int timeout_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087066"></a>

## lws_service_tsi

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3689 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_service_tsi(struct lws_context * context,int timeout_ms,int tsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087067"></a>

## lws_cancel_service_pt

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3700 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_cancel_service_pt(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087068"></a>

## lws_cancel_service

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3715 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_cancel_service(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087069"></a>

## lws_service_fd

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3744 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_service_fd(struct lws_context * context,struct lws_pollfd * pollfd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087070"></a>

## lws_service_fd_tsi

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3756 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_service_fd_tsi(struct lws_context * context,struct lws_pollfd * pollfd,int tsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087071"></a>

## lws_service_adjust_timeout

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3777 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_service_adjust_timeout(struct lws_context * context,int timeout_ms,int tsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087072"></a>

## lws_handle_POLLOUT_event

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3783 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_handle_POLLOUT_event(struct lws * wsi,struct lws_pollfd * pollfd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087073"></a>

## lws_get_mimetype

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3812 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_get_mimetype(const char * file,const struct lws_http_mount * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087074"></a>

## lws_serve_http_file

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3833 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_serve_http_file(struct lws * wsi,const char * file,const char * content_type,const char * other_headers,int other_headers_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087075"></a>

## lws_serve_http_file_fragment

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3837 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_serve_http_file_fragment(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087076"></a>

## lws_chunked_html_process

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 3916 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_chunked_html_process(struct lws_process_html_args * args,struct lws_process_html_state * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087077"></a>

## lws_token_to_string

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4099 · prototype

```
LWS_VISIBLE LWS_EXTERN const unsigned char * lws_token_to_string(enum lws_token_indexes token)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087078"></a>

## lws_hdr_total_length

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4110 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_hdr_total_length(struct lws * wsi,enum lws_token_indexes h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087079"></a>

## lws_hdr_fragment_length

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4122 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_hdr_fragment_length(struct lws * wsi,enum lws_token_indexes h,int frag_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087080"></a>

## lws_hdr_copy

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4138 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_hdr_copy(struct lws * wsi,char * dest,int len,enum lws_token_indexes h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087081"></a>

## lws_hdr_copy_fragment

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4158 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_hdr_copy_fragment(struct lws * wsi,char * dest,int len,enum lws_token_indexes h,int frag_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087082"></a>

## lws_get_urlarg_by_name

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4172 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_get_urlarg_by_name(struct lws * wsi,const char * name,char * buf,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087083"></a>

## lws_add_http_header_status

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4209 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_add_http_header_status(struct lws * wsi,unsigned int code,unsigned char ** p,unsigned char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087084"></a>

## lws_add_http_header_by_name

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4225 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_add_http_header_by_name(struct lws * wsi,const unsigned char * name,const unsigned char * value,int length,unsigned char ** p,unsigned char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087085"></a>

## lws_add_http_header_by_token

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4242 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_add_http_header_by_token(struct lws * wsi,enum lws_token_indexes token,const unsigned char * value,int length,unsigned char ** p,unsigned char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087086"></a>

## lws_add_http_header_content_length

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4256 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_add_http_header_content_length(struct lws * wsi,lws_filepos_t content_length,unsigned char ** p,unsigned char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087087"></a>

## lws_finalize_http_header

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4269 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_finalize_http_header(struct lws * wsi,unsigned char ** p,unsigned char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087088"></a>

## lws_finalize_write_http_header

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4284 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_finalize_write_http_header(struct lws * wsi,unsigned char * start,unsigned char ** p,unsigned char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087089"></a>

## lws_add_http_common_headers

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4316 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_add_http_common_headers(struct lws * wsi,unsigned int code,const char * content_type,lws_filepos_t content_len,unsigned char ** p,unsigned char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087090"></a>

## lws_spa_create

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4391 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws_spa * lws_spa_create(struct lws * wsi,const char * const * param_names,int count_params,int max_storage,lws_spa_fileupload_cb opt_cb,void * opt_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087091"></a>

## lws_spa_process

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4403 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_spa_process(struct lws_spa * spa,const char * in,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087092"></a>

## lws_spa_finalize

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4411 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_spa_finalize(struct lws_spa * spa)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087093"></a>

## lws_spa_get_length

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4420 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_spa_get_length(struct lws_spa * spa,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087094"></a>

## lws_spa_get_string

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4428 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_spa_get_string(struct lws_spa * spa,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087095"></a>

## lws_spa_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4436 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_spa_destroy(struct lws_spa * spa)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087096"></a>

## lws_urlencode

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4461 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_urlencode(char * escaped,const char * string,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087097"></a>

## lws_urldecode

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4485 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_urldecode(char * string,const char * escaped,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087098"></a>

## lws_return_http_status

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4497 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_return_http_status(struct lws * wsi,unsigned int code,const char * html_body)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087099"></a>

## lws_http_redirect

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4513 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_http_redirect(struct lws * wsi,int code,const unsigned char * loc,int len,unsigned char ** p,unsigned char * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087100"></a>

## lws_http_transaction_completed

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4525 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_http_transaction_completed(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087101"></a>

## lws_sql_purify

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4547 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_sql_purify(char * escaped,const char * string,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087102"></a>

## lws_json_purify

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4560 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_json_purify(char * escaped,const char * string,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087103"></a>

## lws_filename_purify_inplace

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4571 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_filename_purify_inplace(char * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087104"></a>

## lws_plat_write_cert

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4574 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_plat_write_cert(struct lws_vhost * vhost,int is_key,int fd,void * buf,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087105"></a>

## lws_plat_write_file

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4577 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_plat_write_file(const char * filename,void * buf,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087106"></a>

## lws_plat_read_file

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4580 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_plat_read_file(const char * filename,void * buf,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087107"></a>

## lws_plat_recommended_rsa_bits

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4583 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_plat_recommended_rsa_bits(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087108"></a>

## lws_uv_getloop

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4609 · prototype

```
LWS_VISIBLE LWS_EXTERN uv_loop_t * lws_uv_getloop(struct lws_context * context,int tsi)
```

[Одноимённые определения макроса](macros.md#macro-2321)

<a id="sym-2087109"></a>

## lws_libuv_static_refcount_add

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4612 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_libuv_static_refcount_add(uv_handle_t *,struct lws_context * context)
```

[Одноимённые определения макроса](macros.md#macro-2320)

<a id="sym-2087110"></a>

## lws_libuv_static_refcount_del

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4615 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_libuv_static_refcount_del(uv_handle_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087111"></a>

## lws_set_timeout

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4698 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_set_timeout(struct lws * wsi,enum pending_timeout reason,int secs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087112"></a>

## lws_set_timer_usecs

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4731 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_set_timer_usecs(struct lws * wsi,lws_usec_t usecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087113"></a>

## lws_timed_callback_vh_protocol

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4750 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_timed_callback_vh_protocol(struct lws_vhost * vh,const struct lws_protocols * prot,int reason,int secs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087114"></a>

## lws_write

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4931 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_write(struct lws * wsi,unsigned char * buf,size_t len,enum lws_write_protocol protocol)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087115"></a>

## lws_write_ws_flags

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4940 · function

```
LWS_INLINE int lws_write_ws_flags(int initial,int is_start,int is_end)
```

AST · строки 4940–4953

```
4942 Объявляет — int r;
4944 Если (is_start)
4945   Записывает в r значение initial
4946 Иначе
4947   Записывает в r значение LWS_WRITE_CONTINUATION
4949 Если (!is_end)
4950   Обновляет r операцией |= с LWS_WRITE_NO_FIN
4952 Возвращает r
```

<a id="sym-2087116"></a>

## lws_callback_on_writable

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 4988 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_callback_on_writable(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087117"></a>

## lws_callback_on_writable_all_protocol

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5004 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_callback_on_writable_all_protocol(const struct lws_context * context,const struct lws_protocols * protocol)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087118"></a>

## lws_callback_on_writable_all_protocol_vhost

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5021 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_callback_on_writable_all_protocol_vhost(const struct lws_vhost * vhost,const struct lws_protocols * protocol)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087119"></a>

## lws_callback_all_protocol

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5041 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_callback_all_protocol(struct lws_context * context,const struct lws_protocols * protocol,int reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087120"></a>

## lws_callback_all_protocol_vhost

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5058 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_callback_all_protocol_vhost(struct lws_vhost * vh,const struct lws_protocols * protocol,int reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087121"></a>

## lws_callback_all_protocol_vhost_args

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5077 · prototype

```
LWS_VISIBLE int lws_callback_all_protocol_vhost_args(struct lws_vhost * vh,const struct lws_protocols * protocol,int reason,void * argp,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087122"></a>

## lws_callback_vhost_protocols

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5099 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_callback_vhost_protocols(struct lws * wsi,int reason,void * in,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087123"></a>

## lws_callback_vhost_protocols_vhost

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5116 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_callback_vhost_protocols_vhost(struct lws_vhost * vh,int reason,void * in,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087124"></a>

## lws_callback_http_dummy

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5120 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_callback_http_dummy(struct lws * wsi,enum lws_callback_reasons reason,void * user,void * in,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087125"></a>

## lws_get_socket_fd

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5131 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_sockfd_type lws_get_socket_fd(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087126"></a>

## lws_get_peer_write_allowance

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5155 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_fileofs_t lws_get_peer_write_allowance(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087127"></a>

## lws_rx_flow_control

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5196 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_rx_flow_control(struct lws * wsi,int enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087128"></a>

## lws_rx_flow_allow_all_protocol

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5208 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_rx_flow_allow_all_protocol(const struct lws_context * context,const struct lws_protocols * protocol)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087129"></a>

## lws_remaining_packet_payload

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5231 · prototype

```
LWS_VISIBLE LWS_EXTERN size_t lws_remaining_packet_payload(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087130"></a>

## lws_adopt_socket

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5258 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_adopt_socket(struct lws_context * context,lws_sockfd_type accept_fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087131"></a>

## lws_adopt_socket_vhost

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5273 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_adopt_socket_vhost(struct lws_vhost * vh,lws_sockfd_type accept_fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087132"></a>

## lws_adopt_descriptor_vhost

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5323 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_adopt_descriptor_vhost(struct lws_vhost * vh,lws_adoption_type type,lws_sock_file_fd_type fd,const char * vh_prot_name,struct lws * parent)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087133"></a>

## lws_adopt_socket_readbuf

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5351 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_adopt_socket_readbuf(struct lws_context * context,lws_sockfd_type accept_fd,const char * readbuf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087134"></a>

## lws_adopt_socket_vhost_readbuf

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5377 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_adopt_socket_vhost_readbuf(struct lws_vhost * vhost,lws_sockfd_type accept_fd,const char * readbuf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087135"></a>

## lws_create_adopt_udp

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5395 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_create_adopt_udp(struct lws_vhost * vhost,int port,int flags,const char * protocol_name,struct lws * parent_wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087136"></a>

## lws_canonical_hostname

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5416 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * LWS_WARN_UNUSED_RESULT lws_canonical_hostname(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087137"></a>

## lws_get_peer_addresses

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5433 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_get_peer_addresses(struct lws * wsi,lws_sockfd_type fd,char * name,int name_len,char * rip,int rip_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087138"></a>

## lws_get_peer_simple

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5447 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_get_peer_simple(struct lws * wsi,char * name,int namelen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087139"></a>

## lws_interface_to_sa

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5475 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_interface_to_sa(int ipv6,const char * ifname,struct sockaddr_in * addr,size_t addrlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087140"></a>

## lws_dll_add_front

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5605 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_dll_add_front(struct lws_dll * d,struct lws_dll * phead)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5621](symbols-2087.md#sym-2086590) · [строка 5621](symbols-2087.md#sym-2086866) · [строка 5620](symbols-2088.md#sym-2087142)

<a id="sym-2087141"></a>

## lws_dll_remove

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5608 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_dll_remove(struct lws_dll * d)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5627](symbols-2087.md#sym-2086591) · [строка 5627](symbols-2087.md#sym-2086867) · [строка 5626](symbols-2088.md#sym-2087143)

<a id="sym-2087142"></a>

## lws_dll_lws_add_front

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5618 · function

```
LWS_INLINE void lws_dll_lws_add_front(struct lws_dll_lws * _a,struct lws_dll_lws * _head)
```

AST · строки 5618–5621

```
5620 Вызывает lws_dll_add_front((struct lws_dll *)_a, (struct lws_dll *)_head)
```

<a id="sym-2087143"></a>

## lws_dll_lws_remove

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5624 · function

```
LWS_INLINE void lws_dll_lws_remove(struct lws_dll_lws * _a)
```

AST · строки 5624–5627

```
5626 Вызывает lws_dll_remove((struct lws_dll *)_a)
```

<a id="sym-2087144"></a>

## lws_buflist_append_segment

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5669 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_buflist_append_segment(struct lws_buflist ** head,const uint8_t * buf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087145"></a>

## lws_buflist_next_segment_len

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5682 · prototype

```
LWS_VISIBLE LWS_EXTERN size_t lws_buflist_next_segment_len(struct lws_buflist ** head,uint8_t ** buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087146"></a>

## lws_buflist_use_segment

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5699 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_buflist_use_segment(struct lws_buflist ** head,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087147"></a>

## lws_buflist_destroy_all_segments

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5709 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_buflist_destroy_all_segments(struct lws_buflist ** head)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087148"></a>

## lws_buflist_describe

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5712 · prototype

```
void lws_buflist_describe(struct lws_buflist ** head,void * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087149"></a>

## lws_snprintf

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5738 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_snprintf(char * str,size_t size,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087150"></a>

## lws_strncpy

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5751 · prototype

```
LWS_VISIBLE LWS_EXTERN char * lws_strncpy(char * dest,const char * src,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087151"></a>

## lws_get_random

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5765 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_get_random(struct lws_context * context,void * buf,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087152"></a>

## lws_daemonize

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5774 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_daemonize(const char * _lock_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087153"></a>

## lws_get_library_version

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5781 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * LWS_WARN_UNUSED_RESULT lws_get_library_version(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087154"></a>

## lws_wsi_user

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5790 · prototype

```
LWS_VISIBLE LWS_EXTERN void * lws_wsi_user(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087155"></a>

## lws_set_wsi_user

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5803 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_set_wsi_user(struct lws * wsi,void * user)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087156"></a>

## lws_parse_uri

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5817 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_parse_uri(char * p,const char ** prot,const char ** ads,int * port,const char ** path)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087157"></a>

## lws_cmdline_option

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5837 · prototype

```
LWS_VISIBLE LWS_EXTERN const char * lws_cmdline_option(int argc,const char ** argv,const char * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087158"></a>

## lws_now_secs

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5843 · prototype

```
LWS_VISIBLE LWS_EXTERN unsigned long lws_now_secs(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087159"></a>

## lws_compare_time_t

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5863 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_compare_time_t(struct lws_context * context,time_t t1,time_t t2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087160"></a>

## lws_get_context

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5875 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws_context * LWS_WARN_UNUSED_RESULT lws_get_context(const struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087161"></a>

## lws_get_vhost_listen_port

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5887 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_get_vhost_listen_port(struct lws_vhost * vhost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087162"></a>

## lws_get_count_threads

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5899 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_get_count_threads(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087163"></a>

## lws_get_parent

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5909 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * LWS_WARN_UNUSED_RESULT lws_get_parent(const struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087164"></a>

## lws_get_child

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5918 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * LWS_WARN_UNUSED_RESULT lws_get_child(const struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087165"></a>

## lws_get_udp

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5928 · prototype

```
LWS_VISIBLE LWS_EXTERN const struct lws_udp * LWS_WARN_UNUSED_RESULT lws_get_udp(const struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087166"></a>

## lws_set_parent_carries_io

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5937 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_set_parent_carries_io(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087167"></a>

## lws_get_opaque_parent_data

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5940 · prototype

```
LWS_VISIBLE LWS_EXTERN void * lws_get_opaque_parent_data(const struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087168"></a>

## lws_set_opaque_parent_data

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5943 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_set_opaque_parent_data(struct lws * wsi,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087169"></a>

## lws_get_child_pending_on_writable

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5946 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_get_child_pending_on_writable(const struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087170"></a>

## lws_clear_child_pending_on_writable

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5949 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_clear_child_pending_on_writable(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087171"></a>

## lws_get_close_length

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5952 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_get_close_length(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087172"></a>

## lws_get_close_payload

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5955 · prototype

```
LWS_VISIBLE LWS_EXTERN unsigned char * lws_get_close_payload(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087173"></a>

## lws_get_network_wsi

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5968 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_get_network_wsi(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087174"></a>

## lws_set_allocator

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5978 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_set_allocator(void * (* realloc)(void * ptr,size_t size,const char * reason))
```

Реализация для этой записи пока не установлена.

<a id="sym-2087175"></a>

## lws_send_pipe_choked

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 5994 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_send_pipe_choked(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087176"></a>

## lws_is_final_fragment

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6002 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_is_final_fragment(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087177"></a>

## lws_is_first_fragment

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6010 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_is_first_fragment(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087178"></a>

## lws_get_reserved_bits

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6017 · prototype

```
LWS_VISIBLE LWS_EXTERN unsigned char lws_get_reserved_bits(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087179"></a>

## lws_partial_buffered

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6036 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_partial_buffered(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087180"></a>

## lws_frame_is_binary

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6048 · prototype

```
LWS_VISIBLE LWS_EXTERN int LWS_WARN_UNUSED_RESULT lws_frame_is_binary(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087181"></a>

## lws_is_ssl

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6059 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_is_ssl(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087182"></a>

## lws_is_cgi

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6065 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_is_cgi(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087183"></a>

## lws_get_ssl

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6086 · prototype

```
LWS_VISIBLE LWS_EXTERN SSL * lws_get_ssl(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087184"></a>

## lws_tls_peer_cert_info

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6151 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_tls_peer_cert_info(struct lws * wsi,enum lws_tls_cert_info type,union lws_tls_cert_info_results * buf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087185"></a>

## lws_tls_vhost_cert_info

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6172 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_tls_vhost_cert_info(struct lws_vhost * vhost,enum lws_tls_cert_info type,union lws_tls_cert_info_results * buf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087186"></a>

## lws_tls_acme_sni_cert_create

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6190 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_tls_acme_sni_cert_create(struct lws_vhost * vhost,const char * san_a,const char * san_b)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087187"></a>

## lws_tls_acme_sni_csr_create

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6216 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_tls_acme_sni_csr_create(struct lws_context * context,const char * elements[],uint8_t * csr,size_t csr_len,char ** privkey_pem,size_t * privkey_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087188"></a>

## lws_tls_cert_updated

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6238 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_tls_cert_updated(struct lws_context * context,const char * certpath,const char * keypath,const char * mem_cert,size_t len_mem_cert,const char * mem_privkey,size_t len_mem_privkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087189"></a>

## lws_ring_create

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6319 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws_ring * lws_ring_create(size_t element_len,size_t count,void (* destroy_element)(void * element))
```

Реализация для этой записи пока не установлена.

<a id="sym-2087190"></a>

## lws_ring_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6330 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_ring_destroy(struct lws_ring * ring)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087191"></a>

## lws_ring_get_count_free_elements

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6341 · prototype

```
LWS_VISIBLE LWS_EXTERN size_t lws_ring_get_count_free_elements(struct lws_ring * ring)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087192"></a>

## lws_ring_get_count_waiting_elements

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6353 · prototype

```
LWS_VISIBLE LWS_EXTERN size_t lws_ring_get_count_waiting_elements(struct lws_ring * ring,uint32_t * tail)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087193"></a>

## lws_ring_insert

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6366 · prototype

```
LWS_VISIBLE LWS_EXTERN size_t lws_ring_insert(struct lws_ring * ring,const void * src,size_t max_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087194"></a>

## lws_ring_consume

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6390 · prototype

```
LWS_VISIBLE LWS_EXTERN size_t lws_ring_consume(struct lws_ring * ring,uint32_t * tail,void * dest,size_t max_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087195"></a>

## lws_ring_get_element

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6410 · prototype

```
LWS_VISIBLE LWS_EXTERN const void * lws_ring_get_element(struct lws_ring * ring,uint32_t * tail)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087196"></a>

## lws_ring_update_oldest_tail

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6423 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_ring_update_oldest_tail(struct lws_ring * ring,uint32_t tail)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087197"></a>

## lws_ring_get_oldest_tail

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6434 · prototype

```
LWS_VISIBLE LWS_EXTERN uint32_t lws_ring_get_oldest_tail(struct lws_ring * ring)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087198"></a>

## lws_ring_next_linear_insert_range

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6455 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_ring_next_linear_insert_range(struct lws_ring * ring,void ** start,size_t * bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087199"></a>

## lws_ring_bump_head

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6465 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_ring_bump_head(struct lws_ring * ring,size_t bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087200"></a>

## lws_ring_dump

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6468 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_ring_dump(struct lws_ring * ring,uint32_t * tail)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087201"></a>

## lws_SHA1

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6546 · prototype

```
LWS_VISIBLE LWS_EXTERN unsigned char * lws_SHA1(const unsigned char * d,size_t n,unsigned char * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087202"></a>

## lws_b64_encode_string

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6559 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_b64_encode_string(const char * in,int in_len,char * out,int out_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087203"></a>

## lws_b64_encode_string_url

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6571 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_b64_encode_string_url(const char * in,int in_len,char * out,int out_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087204"></a>

## lws_b64_decode_string

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6582 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_b64_decode_string(const char * in,char * out,int out_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087205"></a>

## lws_b64_decode_string_len

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6594 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_b64_decode_string_len(const char * in,int in_len,char * out,int out_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087206"></a>

## lws_cgi

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6646 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_cgi(struct lws * wsi,const char * const * exec_array,int script_uri_path_len,int timeout_secs,const struct lws_protocol_vhost_options * mp_cgienv)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087207"></a>

## lws_cgi_write_split_stdout_headers

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6656 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_cgi_write_split_stdout_headers(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087208"></a>

## lws_cgi_kill

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6664 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_cgi_kill(struct lws * wsi)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087209"></a>

## lws_cgi_get_stdwsi

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6673 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws * lws_cgi_get_stdwsi(struct lws * wsi,enum lws_enum_stdinouterr ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087210"></a>

## lws_get_fops

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6790 · prototype

```
LWS_VISIBLE LWS_EXTERN struct lws_plat_file_ops * LWS_WARN_UNUSED_RESULT lws_get_fops(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087211"></a>

## lws_set_fops

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6792 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_set_fops(struct lws_context * context,const struct lws_plat_file_ops * fops)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087212"></a>

## lws_vfs_tell

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6799 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_filepos_t LWS_WARN_UNUSED_RESULT lws_vfs_tell(lws_fop_fd_t fop_fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087213"></a>

## lws_vfs_get_length

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6806 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_filepos_t LWS_WARN_UNUSED_RESULT lws_vfs_get_length(lws_fop_fd_t fop_fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087214"></a>

## lws_vfs_get_mod_time

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6813 · prototype

```
LWS_VISIBLE LWS_EXTERN uint32_t LWS_WARN_UNUSED_RESULT lws_vfs_get_mod_time(lws_fop_fd_t fop_fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087215"></a>

## lws_vfs_file_seek_set

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6821 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_fileofs_t lws_vfs_file_seek_set(lws_fop_fd_t fop_fd,lws_fileofs_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087216"></a>

## lws_vfs_file_seek_end

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6829 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_fileofs_t lws_vfs_file_seek_end(lws_fop_fd_t fop_fd,lws_fileofs_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087217"></a>

## lws_vfs_file_open

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6848 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_fop_fd_t LWS_WARN_UNUSED_RESULT lws_vfs_file_open(const struct lws_plat_file_ops * fops,const char * vfs_path,lws_fop_flags_t * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087218"></a>

## lws_vfs_file_close

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6857 · function

```
LWS_INLINE int lws_vfs_file_close(lws_fop_fd_t * fop_fd)
```

AST · строки 6857–6860

```
6859 Возвращает (*fop_fd)->fops->LWS_FOP_CLOSE(fop_fd)
```

<a id="sym-2087219"></a>

## lws_vfs_file_seek_cur

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6870 · function

```
LWS_INLINE lws_fileofs_t lws_vfs_file_seek_cur(lws_fop_fd_t fop_fd,lws_fileofs_t offset)
```

Возвращает результат fop_fd->fops->LWS_FOP_SEEK_CUR с аргументами fop_fd, offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6870–6873

```
6872 Возвращает fop_fd->fops->LWS_FOP_SEEK_CUR(fop_fd, offset)
```

<a id="sym-2087220"></a>

## lws_vfs_file_read

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6883 · function

```
LWS_INLINE int LWS_WARN_UNUSED_RESULT lws_vfs_file_read(lws_fop_fd_t fop_fd,lws_filepos_t * amount,uint8_t * buf,lws_filepos_t len)
```

Возвращает результат fop_fd->fops->LWS_FOP_READ с аргументами fop_fd, amount, buf, len. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6883–6887

```
6886 Возвращает fop_fd->fops->LWS_FOP_READ(fop_fd, amount, buf, len)
```

<a id="sym-2087221"></a>

## lws_vfs_file_write

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6897 · function

```
LWS_INLINE int LWS_WARN_UNUSED_RESULT lws_vfs_file_write(lws_fop_fd_t fop_fd,lws_filepos_t * amount,uint8_t * buf,lws_filepos_t len)
```

Возвращает результат fop_fd->fops->LWS_FOP_WRITE с аргументами fop_fd, amount, buf, len. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6897–6901

```
6900 Возвращает fop_fd->fops->LWS_FOP_WRITE(fop_fd, amount, buf, len)
```

<a id="sym-2087222"></a>

## _lws_plat_file_open

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6908 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_fop_fd_t _lws_plat_file_open(const struct lws_plat_file_ops * fops,const char * filename,const char * vpath,lws_fop_flags_t * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087223"></a>

## _lws_plat_file_close

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6911 · prototype

```
LWS_VISIBLE LWS_EXTERN int _lws_plat_file_close(lws_fop_fd_t * fop_fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087224"></a>

## _lws_plat_file_seek_cur

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6913 · prototype

```
LWS_VISIBLE LWS_EXTERN lws_fileofs_t _lws_plat_file_seek_cur(lws_fop_fd_t fop_fd,lws_fileofs_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087225"></a>

## _lws_plat_file_read

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6915 · prototype

```
LWS_VISIBLE LWS_EXTERN int _lws_plat_file_read(lws_fop_fd_t fop_fd,lws_filepos_t * amount,uint8_t * buf,lws_filepos_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087226"></a>

## _lws_plat_file_write

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6918 · prototype

```
LWS_VISIBLE LWS_EXTERN int _lws_plat_file_write(lws_fop_fd_t fop_fd,lws_filepos_t * amount,uint8_t * buf,lws_filepos_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087227"></a>

## lws_alloc_vfs_file

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 6922 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_alloc_vfs_file(struct lws_context * context,const char * filename,uint8_t ** buf,lws_filepos_t * amount)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087228"></a>

## lws_email_init

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 7025 · prototype

```
LWS_VISIBLE LWS_EXTERN int lws_email_init(struct lws_email * email,uv_loop_t * loop,int max_content)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087229"></a>

## lws_email_check

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 7036 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_email_check(struct lws_email * email)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087230"></a>

## lws_email_destroy

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 7045 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_email_destroy(struct lws_email * email)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087231"></a>

## _lejp_callback

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 7197 · prototype

```
LWS_EXTERN signed char _lejp_callback(struct lejp_ctx * ctx,char reason)
```

Комментарий исходника

```
_lejp_callback() - User parser actions
\param ctx:	LEJP context
\param reason:	Callback reason

Your user callback is associated with the context at construction time,
and receives calls as the parsing progresses.

All of the callbacks may be ignored and just return 0.

The reasons it might get called, found in @reason, are:

 LEJPCB_CONSTRUCTED:  The context was just constructed... you might want to
	perform one-time allocation for the life of the context.

 LEJPCB_DESTRUCTED:	The context is being destructed... if you made any
	allocations at construction-time, you can free them now

 LEJPCB_START:	Parsing is beginning at the first byte of input

 LEJPCB_COMPLETE:	Parsing has completed successfully.  You'll get a 0 or
		positive return code from lejp_parse indicating the
		amount of unused bytes left in the input buffer

 LEJPCB_FAILED:	Parsing failed.  You'll get a negative error code
 			returned from lejp_parse

 LEJPCB_PAIR_NAME:	When a "name":"value" pair has had the name parsed,
		this callback occurs.  You can find the new name at
		the end of ctx->path[]

 LEJPCB_VAL_TRUE:	The "true" value appeared

 LEJPCB_VAL_FALSE:	The "false" value appeared

 LEJPCB_VAL_NULL:	The "null" value appeared

 LEJPCB_VAL_NUM_INT:	A string representing an integer is in ctx->buf

 LEJPCB_VAL_NUM_FLOAT: A string representing a float is in ctx->buf

 LEJPCB_VAL_STR_START: We are starting to parse a string, no data yet

 LEJPCB_VAL_STR_CHUNK: We parsed LEJP_STRING_CHUNK -1 bytes of string data in
		ctx->buf, which is as much as we can buffer, so we are
		spilling it.  If all your strings are less than
		LEJP_STRING_CHUNK - 1 bytes, you will never see this
		callback.

 LEJPCB_VAL_STR_END:	String parsing has completed, the last chunk of the
		string is in ctx->buf.

 LEJPCB_ARRAY_START:	An array started

 LEJPCB_ARRAY_END:	An array ended

 LEJPCB_OBJECT_START: An object started

 LEJPCB_OBJECT_END:	An object ended
```

<a id="sym-2087232"></a>

## lejp_construct

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 7271 · prototype

```
LWS_VISIBLE LWS_EXTERN void lejp_construct(struct lejp_ctx * ctx,signed char (* callback)(struct lejp_ctx * ctx,char reason),void * user,const char * const * paths,unsigned char paths_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087233"></a>

## lejp_destruct

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 7276 · prototype

```
LWS_VISIBLE LWS_EXTERN void lejp_destruct(struct lejp_ctx * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087234"></a>

## lejp_parse

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 7279 · prototype

```
LWS_VISIBLE LWS_EXTERN int lejp_parse(struct lejp_ctx * ctx,const unsigned char * json,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087235"></a>

## lejp_change_callback

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 7282 · prototype

```
LWS_VISIBLE LWS_EXTERN void lejp_change_callback(struct lejp_ctx * ctx,signed char (* callback)(struct lejp_ctx * ctx,char reason))
```

Реализация для этой записи пока не установлена.

<a id="sym-2087236"></a>

## lejp_get_wildcard

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 7286 · prototype

```
LWS_VISIBLE LWS_EXTERN int lejp_get_wildcard(struct lejp_ctx * ctx,int wildcard,char * dest,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087237"></a>

## lws_stats_get

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 7332 · prototype

```
LWS_VISIBLE LWS_EXTERN uint64_t lws_stats_get(struct lws_context * context,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087238"></a>

## lws_stats_log_dump

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 7334 · prototype

```
LWS_VISIBLE LWS_EXTERN void lws_stats_log_dump(struct lws_context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087239"></a>

## lws_stats_get

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 7337 · function

```
LWS_INLINE uint64_t lws_stats_get(struct lws_context * context,int index)
```

AST · строки 7337–7337

```
7337 Операция — (void)context
7337 Операция — (void)index
7337 Возвращает 0
```

<a id="sym-2087240"></a>

## lws_stats_log_dump

Source/ThirdParty/libWebSockets/libwebsockets/include/Win64/VS2015/libwebsockets.h, строка 7339 · function

```
LWS_INLINE void lws_stats_log_dump(struct lws_context * context)
```

AST · строки 7339–7339

```
7339 Операция — (void)context
```

<a id="sym-2087241"></a>

## ILibavDecoderAAC::IsAvailable

Source/ThirdParty/libav/Public/libav_Decoder_AAC.h, строка 13 · prototype

```
bool ILibavDecoderAAC::IsAvailable()
```

Комментарий исходника

```
Checks if the AAC decoder is available.
```

<a id="sym-2087242"></a>

## ILibavDecoderAAC::Create

Source/ThirdParty/libav/Public/libav_Decoder_AAC.h, строка 16 · prototype

```
TSharedPtr<ILibavDecoderAAC,ESPMode::ThreadSafe> ILibavDecoderAAC::Create(const TArray<uint8> & InCodecSpecificData)
```

Комментарий исходника

```
Create an instance of the decoder. If not available nullptr is returned.
```

<a id="sym-2087243"></a>

## ILibavDecoderAAC::~ILibavDecoderAAC

Source/ThirdParty/libav/Public/libav_Decoder_AAC.h, строка 18 · prototype

```
ILibavDecoderAAC::~ILibavDecoderAAC()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2087244"></a>

## ILibavDecoderAAC::DecodeAccessUnit

Source/ThirdParty/libav/Public/libav_Decoder_AAC.h, строка 34 · prototype

```
EDecoderError ILibavDecoderAAC::DecodeAccessUnit(const FInputAU & InInputAccessUnit)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2087245"></a>

## ILibavDecoderAAC::SendEndOfData

Source/ThirdParty/libav/Public/libav_Decoder_AAC.h, строка 35 · prototype

```
EDecoderError ILibavDecoderAAC::SendEndOfData()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2087246"></a>

## ILibavDecoderAAC::Reset

Source/ThirdParty/libav/Public/libav_Decoder_AAC.h, строка 36 · prototype

```
void ILibavDecoderAAC::Reset()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2087247"></a>

## ILibavDecoderAAC::HaveOutput

Source/ThirdParty/libav/Public/libav_Decoder_AAC.h, строка 37 · prototype

```
EOutputStatus ILibavDecoderAAC::HaveOutput(FOutputInfo & OutInfo)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2087248"></a>

## ILibavDecoderAAC::GetOutputAsS16

Source/ThirdParty/libav/Public/libav_Decoder_AAC.h, строка 38 · prototype

```
bool ILibavDecoderAAC::GetOutputAsS16(int16 * OutInterleavedBuffer,int32 OutBufferSizeInBytes)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2087249"></a>

## ILibavDecoderAAC::GetOutputAsF32

Source/ThirdParty/libav/Public/libav_Decoder_AAC.h, строка 39 · prototype

```
bool ILibavDecoderAAC::GetOutputAsF32(float * OutInterleavedBuffer,int32 OutBufferSizeInBytes)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2087250"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/ThirdParty/libav/Public/libav_Decoder_Common.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLibAV,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-2087251"></a>

## ILibavDecoder::Startup

Source/ThirdParty/libav/Public/libav_Decoder_Common.h, строка 18 · prototype

```
void ILibavDecoder::Startup()
```

Реализация для этой записи пока не установлена.

<a id="sym-2087252"></a>

## ILibavDecoder::Shutdown

Source/ThirdParty/libav/Public/libav_Decoder_Common.h, строка 19 · prototype

```
void ILibavDecoder::Shutdown()
```

Реализация для этой записи пока не установлена.

<a id="sym-2087253"></a>

## ILibavDecoder::IsLibAvAvailable

Source/ThirdParty/libav/Public/libav_Decoder_Common.h, строка 20 · prototype

```
bool ILibavDecoder::IsLibAvAvailable()
```

Реализация для этой записи пока не установлена.

<a id="sym-2087254"></a>

## ILibavDecoder::LogLibraryNeeded

Source/ThirdParty/libav/Public/libav_Decoder_Common.h, строка 21 · prototype

```
void ILibavDecoder::LogLibraryNeeded()
```

Реализация для этой записи пока не установлена.

<a id="sym-2087255"></a>

## ILibavDecoder::~ILibavDecoder

Source/ThirdParty/libav/Public/libav_Decoder_Common.h, строка 23 · prototype

```
ILibavDecoder::~ILibavDecoder()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2087256"></a>

## ILibavDecoder::GetLastLibraryError

Source/ThirdParty/libav/Public/libav_Decoder_Common.h, строка 59 · prototype

```
int32 ILibavDecoder::GetLastLibraryError() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2087257"></a>

## ILibavDecoderVideoCommon::IsAvailable

Source/ThirdParty/libav/Public/libav_Decoder_Common_Video.h, строка 65 · prototype

```
bool ILibavDecoderVideoCommon::IsAvailable(int64 CodecID)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087258"></a>

## ILibavDecoderVideoCommon::Create

Source/ThirdParty/libav/Public/libav_Decoder_Common_Video.h, строка 75 · prototype

```
TSharedPtr<ILibavDecoderVideoCommon,ESPMode::ThreadSafe> ILibavDecoderVideoCommon::Create(int64 CodecID,ILibavDecoderVideoResourceAllocator * InVideoResourceAllocator,const TMap<FString,FVariant> & InOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087259"></a>

## ILibavDecoderVideoCommon::~ILibavDecoderVideoCommon

Source/ThirdParty/libav/Public/libav_Decoder_Common_Video.h, строка 77 · prototype

```
ILibavDecoderVideoCommon::~ILibavDecoderVideoCommon()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2087260"></a>

## ILibavDecoderVideoCommon::DecodeAccessUnit

Source/ThirdParty/libav/Public/libav_Decoder_Common_Video.h, строка 79 · prototype

```
EDecoderError ILibavDecoderVideoCommon::DecodeAccessUnit(const FInputAU & InInputAccessUnit)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2087261"></a>

## ILibavDecoderVideoCommon::SendEndOfData

Source/ThirdParty/libav/Public/libav_Decoder_Common_Video.h, строка 80 · prototype

```
EDecoderError ILibavDecoderVideoCommon::SendEndOfData()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2087262"></a>

## ILibavDecoderVideoCommon::Reset

Source/ThirdParty/libav/Public/libav_Decoder_Common_Video.h, строка 81 · prototype

```
void ILibavDecoderVideoCommon::Reset()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2087263"></a>

## ILibavDecoderVideoCommon::HaveOutput

Source/ThirdParty/libav/Public/libav_Decoder_Common_Video.h, строка 82 · prototype

```
EOutputStatus ILibavDecoderVideoCommon::HaveOutput(FOutputInfo & OutInfo)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2087264"></a>

## ILibavDecoderVideoCommon::GetOutput

Source/ThirdParty/libav/Public/libav_Decoder_Common_Video.h, строка 83 · prototype

```
TSharedPtr<ILibavDecoderDecodedImage,ESPMode::ThreadSafe> ILibavDecoderVideoCommon::GetOutput()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2087265"></a>

## ILibavDecoderDecodedImage::~ILibavDecoderDecodedImage

Source/ThirdParty/libav/Public/libav_Decoder_Common_Video.h, строка 89 · prototype

```
ILibavDecoderDecodedImage::~ILibavDecoderDecodedImage()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2087266"></a>

## ILibavDecoderDecodedImage::GetOutputInfo

Source/ThirdParty/libav/Public/libav_Decoder_Common_Video.h, строка 91 · prototype

```
const ILibavDecoderVideoCommon::FOutputInfo & ILibavDecoderDecodedImage::GetOutputInfo() const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2087267"></a>

## ILibavDecoderVideoResourceAllocator::~ILibavDecoderVideoResourceAllocator

Source/ThirdParty/libav/Public/libav_Decoder_Common_Video.h, строка 102 · prototype

```
ILibavDecoderVideoResourceAllocator::~ILibavDecoderVideoResourceAllocator()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2087268"></a>

## ILibavDecoderH264::IsAvailable

Source/ThirdParty/libav/Public/libav_Decoder_H264.h, строка 13 · prototype

```
bool ILibavDecoderH264::IsAvailable()
```

Комментарий исходника

```
Checks if the H.264 decoder is available.
```

<a id="sym-2087269"></a>

## ILibavDecoderH264::Create

Source/ThirdParty/libav/Public/libav_Decoder_H264.h, строка 16 · prototype

```
TSharedPtr<ILibavDecoderVideoCommon,ESPMode::ThreadSafe> ILibavDecoderH264::Create(ILibavDecoderVideoResourceAllocator * InVideoResourceAllocator,const TMap<FString,FVariant> & InOptions)
```

Комментарий исходника

```
Create an instance of the decoder. If not available nullptr is returned.
```

<a id="sym-2087270"></a>

## ILibavDecoderH265::IsAvailable

Source/ThirdParty/libav/Public/libav_Decoder_H265.h, строка 13 · prototype

```
bool ILibavDecoderH265::IsAvailable()
```

Комментарий исходника

```
Checks if the H.265 decoder is available.
```

<a id="sym-2087271"></a>

## ILibavDecoderH265::Create

Source/ThirdParty/libav/Public/libav_Decoder_H265.h, строка 16 · prototype

```
TSharedPtr<ILibavDecoderVideoCommon,ESPMode::ThreadSafe> ILibavDecoderH265::Create(ILibavDecoderVideoResourceAllocator * InVideoResourceAllocator,const TMap<FString,FVariant> & InOptions)
```

Комментарий исходника

```
Create an instance of the decoder. If not available nullptr is returned.
```

<a id="sym-2087272"></a>

## ILibavDecoderVP8::IsAvailable

Source/ThirdParty/libav/Public/libav_Decoder_VP8.h, строка 13 · prototype

```
bool ILibavDecoderVP8::IsAvailable()
```

Комментарий исходника

```
Checks if the VP8 decoder is available.
```

<a id="sym-2087273"></a>

## ILibavDecoderVP8::Create

Source/ThirdParty/libav/Public/libav_Decoder_VP8.h, строка 16 · prototype

```
TSharedPtr<ILibavDecoderVideoCommon,ESPMode::ThreadSafe> ILibavDecoderVP8::Create(ILibavDecoderVideoResourceAllocator * InVideoResourceAllocator,const TMap<FString,FVariant> & InOptions)
```

Комментарий исходника

```
Create an instance of the decoder. If not available nullptr is returned.
```

<a id="sym-2087274"></a>

## ILibavDecoderVP9::IsAvailable

Source/ThirdParty/libav/Public/libav_Decoder_VP9.h, строка 13 · prototype

```
bool ILibavDecoderVP9::IsAvailable()
```

Комментарий исходника

```
Checks if the VP9 decoder is available.
```

<a id="sym-2087275"></a>

## ILibavDecoderVP9::Create

Source/ThirdParty/libav/Public/libav_Decoder_VP9.h, строка 16 · prototype

```
TSharedPtr<ILibavDecoderVideoCommon,ESPMode::ThreadSafe> ILibavDecoderVP9::Create(ILibavDecoderVideoResourceAllocator * InVideoResourceAllocator,const TMap<FString,FVariant> & InOptions)
```

Комментарий исходника

```
Create an instance of the decoder. If not available nullptr is returned.
```

<a id="sym-2087276"></a>

## curl_strequal

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2416 · prototype

```
CURL_EXTERN int curl_strequal(const char * s1,const char * s2)
```

Комментарий исходника

```
curl_strequal() and curl_strnequal() are subject for removal in a future
release
```

<a id="sym-2087277"></a>

## curl_strnequal

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2417 · prototype

```
CURL_EXTERN int curl_strnequal(const char * s1,const char * s2,size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087278"></a>

## curl_mime_init

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2434 · prototype

```
CURL_EXTERN curl_mime * curl_mime_init(CURL * easy)
```

Комментарий исходника

```
NAME curl_mime_init()

DESCRIPTION

Create a mime context and return its handle. The easy parameter is the
target handle.
```

<a id="sym-2087279"></a>

## curl_mime_free

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2443 · prototype

```
CURL_EXTERN void curl_mime_free(curl_mime * mime)
```

Комментарий исходника

```
NAME curl_mime_free()

DESCRIPTION

release a mime handle and its substructures.
```

<a id="sym-2087280"></a>

## curl_mime_addpart

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2453 · prototype

```
CURL_EXTERN curl_mimepart * curl_mime_addpart(curl_mime * mime)
```

Комментарий исходника

```
NAME curl_mime_addpart()

DESCRIPTION

Append a new empty part to the given mime context and return a handle to
the created part.
```

<a id="sym-2087281"></a>

## curl_mime_name

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2462 · prototype

```
CURL_EXTERN CURLcode curl_mime_name(curl_mimepart * part,const char * name)
```

Комментарий исходника

```
NAME curl_mime_name()

DESCRIPTION

Set mime/form part name.
```

<a id="sym-2087282"></a>

## curl_mime_filename

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2471 · prototype

```
CURL_EXTERN CURLcode curl_mime_filename(curl_mimepart * part,const char * filename)
```

Комментарий исходника

```
NAME curl_mime_filename()

DESCRIPTION

Set mime part remote filename.
```

<a id="sym-2087283"></a>

## curl_mime_type

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2481 · prototype

```
CURL_EXTERN CURLcode curl_mime_type(curl_mimepart * part,const char * mimetype)
```

Комментарий исходника

```
NAME curl_mime_type()

DESCRIPTION

Set mime part type.
```

<a id="sym-2087284"></a>

## curl_mime_encoder

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2490 · prototype

```
CURL_EXTERN CURLcode curl_mime_encoder(curl_mimepart * part,const char * encoding)
```

Комментарий исходника

```
NAME curl_mime_encoder()

DESCRIPTION

Set mime data transfer encoder.
```

<a id="sym-2087285"></a>

## curl_mime_data

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2500 · prototype

```
CURL_EXTERN CURLcode curl_mime_data(curl_mimepart * part,const char * data,size_t datasize)
```

Комментарий исходника

```
NAME curl_mime_data()

DESCRIPTION

Set mime part data source from memory data,
```

<a id="sym-2087286"></a>

## curl_mime_filedata

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2510 · prototype

```
CURL_EXTERN CURLcode curl_mime_filedata(curl_mimepart * part,const char * filename)
```

Комментарий исходника

```
NAME curl_mime_filedata()

DESCRIPTION

Set mime part data source from named file.
```

<a id="sym-2087287"></a>

## curl_mime_data_cb

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2520 · prototype

```
CURL_EXTERN CURLcode curl_mime_data_cb(curl_mimepart * part,curl_off_t datasize,curl_read_callback readfunc,curl_seek_callback seekfunc,curl_free_callback freefunc,void * arg)
```

Комментарий исходника

```
NAME curl_mime_data_cb()

DESCRIPTION

Set mime part data source from callback function.
```

<a id="sym-2087288"></a>

## curl_mime_subparts

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2534 · prototype

```
CURL_EXTERN CURLcode curl_mime_subparts(curl_mimepart * part,curl_mime * subparts)
```

Комментарий исходника

```
NAME curl_mime_subparts()

DESCRIPTION

Set mime part data source from subparts.
```

<a id="sym-2087289"></a>

## curl_mime_headers

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2543 · prototype

```
CURL_EXTERN CURLcode curl_mime_headers(curl_mimepart * part,struct curl_slist * headers,int take_ownership)
```

Комментарий исходника

```
NAME curl_mime_headers()

DESCRIPTION

Set mime part headers.
```

<a id="sym-2087290"></a>

## curl_formadd

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2625 · prototype

```
CURL_EXTERN CURLFORMcode CURL_DEPRECATED (7.56.0,"Use curl_mime_init()") curl_formadd(struct curl_httppost ** httppost,struct curl_httppost ** last_post,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087291"></a>

## curl_formget

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2651 · prototype

```
CURL_EXTERN int CURL_DEPRECATED (7.56.0,"") curl_formget(struct curl_httppost * form,void * arg,curl_formget_callback append)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087292"></a>

## curl_formfree

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2661 · prototype

```
CURL_EXTERN void CURL_DEPRECATED (7.56.0,"Use curl_mime_free()") curl_formfree(struct curl_httppost * form)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087293"></a>

## curl_getenv

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2671 · prototype

```
CURL_EXTERN char * curl_getenv(const char * variable)
```

Комментарий исходника

```
NAME curl_getenv()

DESCRIPTION

Returns a malloc()'ed string that MUST be curl_free()ed after usage is
complete. DEPRECATED - see lib/README.curlx
```

<a id="sym-2087294"></a>

## curl_version

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2680 · prototype

```
CURL_EXTERN char * curl_version(void)
```

Комментарий исходника

```
NAME curl_version()

DESCRIPTION

Returns a static ASCII string of the libcurl version.
```

<a id="sym-2087295"></a>

## curl_easy_escape

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2691 · prototype

```
CURL_EXTERN char * curl_easy_escape(CURL * handle,const char * string,int length)
```

Комментарий исходника

```
NAME curl_easy_escape()

DESCRIPTION

Escapes URL strings (converts all letters consider illegal in URLs to their
%XX versions). This function returns a new allocated string or NULL if an
error occurred.
```

<a id="sym-2087296"></a>

## curl_escape

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2696 · prototype

```
CURL_EXTERN char * curl_escape(const char * string,int length)
```

Комментарий исходника

```
the previous version:
```

<a id="sym-2087297"></a>

## curl_easy_unescape

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2711 · prototype

```
CURL_EXTERN char * curl_easy_unescape(CURL * handle,const char * string,int length,int * outlength)
```

Комментарий исходника

```
NAME curl_easy_unescape()

DESCRIPTION

Unescapes URL encoding in strings (converts all %XX codes to their 8bit
versions). This function returns a new allocated string or NULL if an error
occurred.
Conversion Note: On non-ASCII platforms the ASCII %XX codes are
converted into the host encoding.
```

<a id="sym-2087298"></a>

## curl_unescape

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2717 · prototype

```
CURL_EXTERN char * curl_unescape(const char * string,int length)
```

Комментарий исходника

```
the previous version
```

<a id="sym-2087299"></a>

## curl_free

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2728 · prototype

```
CURL_EXTERN void curl_free(void * p)
```

Комментарий исходника

```
NAME curl_free()

DESCRIPTION

Provided for de-allocation in the same translation unit that did the
allocation. Added in libcurl 7.10
```

<a id="sym-2087300"></a>

## curl_global_init

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2742 · prototype

```
CURL_EXTERN CURLcode curl_global_init(long flags)
```

Комментарий исходника

```
NAME curl_global_init()

DESCRIPTION

curl_global_init() should be invoked exactly once for each application that
uses libcurl and before any call of other libcurl functions.

This function is thread-safe if CURL_VERSION_THREADSAFE is set in the
curl_version_info_data.features flag (fetch by curl_version_info()).
```

<a id="sym-2087301"></a>

## curl_global_init_mem

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2757 · prototype

```
CURL_EXTERN CURLcode curl_global_init_mem(long flags,curl_malloc_callback m,curl_free_callback f,curl_realloc_callback r,curl_strdup_callback s,curl_calloc_callback c)
```

Комментарий исходника

```
NAME curl_global_init_mem()

DESCRIPTION

curl_global_init() or curl_global_init_mem() should be invoked exactly once
for each application that uses libcurl. This function can be used to
initialize libcurl and set user defined memory management callback
functions. Users can implement memory management routines to check for
memory leaks, check for mis-use of the curl library etc. User registered
callback routines will be invoked by this library instead of the system
memory management routines like malloc, free etc.
```

<a id="sym-2087302"></a>

## curl_global_cleanup

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2772 · prototype

```
CURL_EXTERN void curl_global_cleanup(void)
```

Комментарий исходника

```
NAME curl_global_cleanup()

DESCRIPTION

curl_global_cleanup() should be invoked exactly once for each application
that uses libcurl
```

<a id="sym-2087303"></a>

## curl_global_trace

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2786 · prototype

```
CURL_EXTERN CURLcode curl_global_trace(const char * config)
```

Комментарий исходника

```
NAME curl_global_trace()

DESCRIPTION

curl_global_trace() can be invoked at application start to
configure which components in curl should participate in tracing.

This function is thread-safe if CURL_VERSION_THREADSAFE is set in the
curl_version_info_data.features flag (fetch by curl_version_info()).
```

<a id="sym-2087304"></a>

## curl_global_sslset

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2833 · prototype

```
CURL_EXTERN CURLsslset curl_global_sslset(curl_sslbackend id,const char * name,const curl_ssl_backend *** avail)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087305"></a>

## curl_slist_append

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2844 · prototype

```
CURL_EXTERN struct curl_slist * curl_slist_append(struct curl_slist * list,const char * data)
```

Комментарий исходника

```
NAME curl_slist_append()

DESCRIPTION

Appends a string to a linked list. If no list exists, it will be created
first. Returns the new list, after appending.
```

<a id="sym-2087306"></a>

## curl_slist_free_all

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2854 · prototype

```
CURL_EXTERN void curl_slist_free_all(struct curl_slist * list)
```

Комментарий исходника

```
NAME curl_slist_free_all()

DESCRIPTION

free a previously built curl_slist.
```

<a id="sym-2087307"></a>

## curl_getdate

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 2865 · prototype

```
CURL_EXTERN time_t curl_getdate(const char * p,const time_t * unused)
```

Комментарий исходника

```
NAME curl_getdate()

DESCRIPTION

Returns the time, in seconds since 1 Jan 1970 of the time string given in
the first argument. The time argument in the second parameter is unused
and should be set to NULL.
```

<a id="sym-2087308"></a>

## curl_set_disallowmultithreadedlock

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 3058 · prototype

```
CURL_EXTERN void curl_set_disallowmultithreadedlock(curl_disallowmultithreadedlock_allocate_function,curl_disallowmultithreadedlock_free_function,curl_disallowmultithreadedlock_lock_function,curl_disallowmultithreadedlock_unlock_function)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087309"></a>

## curl_set_settimetree

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 3066 · prototype

```
CURL_EXTERN void curl_set_settimetree(curl_settimetree_func)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087310"></a>

## curl_share_init

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 3089 · prototype

```
CURL_EXTERN CURLSH * curl_share_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087311"></a>

## curl_share_setopt

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 3090 · prototype

```
CURL_EXTERN CURLSHcode curl_share_setopt(CURLSH * share,CURLSHoption option,...)
```

[Одноимённые определения макроса](macros.md#macro-2285)

<a id="sym-2087312"></a>

## curl_share_cleanup

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 3092 · prototype

```
CURL_EXTERN CURLSHcode curl_share_cleanup(CURLSH * share)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087313"></a>

## curl_version_info

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 3230 · prototype

```
CURL_EXTERN curl_version_info_data * curl_version_info(CURLversion)
```

Комментарий исходника

```
NAME curl_version_info()

DESCRIPTION

This function returns a pointer to a static copy of the version info
struct. See above.
```

<a id="sym-2087314"></a>

## curl_easy_strerror

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 3241 · prototype

```
CURL_EXTERN const char * curl_easy_strerror(CURLcode)
```

Комментарий исходника

```
NAME curl_easy_strerror()

DESCRIPTION

The curl_easy_strerror function may be used to turn a CURLcode value
into the equivalent human readable error string. This is useful
for printing meaningful error messages.
```

<a id="sym-2087315"></a>

## curl_share_strerror

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 3252 · prototype

```
CURL_EXTERN const char * curl_share_strerror(CURLSHcode)
```

Комментарий исходника

```
NAME curl_share_strerror()

DESCRIPTION

The curl_share_strerror function may be used to turn a CURLSHcode value
into the equivalent human readable error string. This is useful
for printing meaningful error messages.
```

<a id="sym-2087316"></a>

## curl_easy_pause

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 3263 · prototype

```
CURL_EXTERN CURLcode curl_easy_pause(CURL * handle,int bitmask)
```

Комментарий исходника

```
NAME curl_easy_pause()

DESCRIPTION

The curl_easy_pause function pauses or unpauses transfers. Select the new
state by setting the bitmask, use the convenience defines below.
```

<a id="sym-2087317"></a>

## curl_easy_ssls_import

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 3282 · prototype

```
CURL_EXTERN CURLcode curl_easy_ssls_import(CURL * handle,const char * session_key,const unsigned char * shmac,size_t shmac_len,const unsigned char * sdata,size_t sdata_len)
```

Комментарий исходника

```
NAME curl_easy_ssls_import()

DESCRIPTION

The curl_easy_ssls_import function adds a previously exported SSL session
to the SSL session cache of the easy handle (or the underlying share).
```

<a id="sym-2087318"></a>

## curl_easy_ssls_export

Source/ThirdParty/libcurl/8.15.0/include/curl/curl.h, строка 3313 · prototype

```
CURL_EXTERN CURLcode curl_easy_ssls_export(CURL * handle,curl_ssls_export_cb * export_fn,void * userptr)
```

Комментарий исходника

```
NAME curl_easy_ssls_export()

DESCRIPTION

The curl_easy_ssls_export function iterates over all SSL sessions stored
in the easy handle (or underlying share) and invokes the passed
callback.
```

<a id="sym-2087319"></a>

## curl_easy_init

Source/ThirdParty/libcurl/8.15.0/include/curl/easy.h, строка 41 · prototype

```
CURL_EXTERN CURL * curl_easy_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087320"></a>

## curl_easy_setopt

Source/ThirdParty/libcurl/8.15.0/include/curl/easy.h, строка 42 · prototype

```
CURL_EXTERN CURLcode curl_easy_setopt(CURL * curl,CURLoption option,...)
```

[Одноимённые определения макроса](macros.md#macro-2282)

<a id="sym-2087321"></a>

## curl_easy_perform

Source/ThirdParty/libcurl/8.15.0/include/curl/easy.h, строка 43 · prototype

```
CURL_EXTERN CURLcode curl_easy_perform(CURL * curl)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087322"></a>

## curl_easy_cleanup

Source/ThirdParty/libcurl/8.15.0/include/curl/easy.h, строка 44 · prototype

```
CURL_EXTERN void curl_easy_cleanup(CURL * curl)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087323"></a>

## curl_easy_getinfo

Source/ThirdParty/libcurl/8.15.0/include/curl/easy.h, строка 59 · prototype

```
CURL_EXTERN CURLcode curl_easy_getinfo(CURL * curl,CURLINFO info,...)
```

[Одноимённые определения макроса](macros.md#macro-2281)

Комментарий исходника

```
NAME curl_easy_getinfo()

DESCRIPTION

Request internal information from the curl session with this function.
The third argument MUST be pointing to the specific type of the used option
which is documented in each manpage of the option. The data pointed to
will be filled in accordingly and can be relied upon only if the function
returns CURLE_OK. This function is intended to get used *AFTER* a performed
transfer, all results from this function are undefined until the transfer
is completed.
```

<a id="sym-2087324"></a>

## curl_easy_duphandle

Source/ThirdParty/libcurl/8.15.0/include/curl/easy.h, строка 74 · prototype

```
CURL_EXTERN CURL * curl_easy_duphandle(CURL * curl)
```

Комментарий исходника

```
NAME curl_easy_duphandle()

DESCRIPTION

Creates a new curl session handle with the same options set for the handle
passed in. Duplicating a handle could only be a matter of cloning data and
options, internal state info and things like persistent connections cannot
be transferred. It is useful in multithreaded applications when you can run
curl_easy_duphandle() for each new thread to avoid a series of identical
curl_easy_setopt() invokes in every thread.
```

<a id="sym-2087325"></a>

## curl_easy_reset

Source/ThirdParty/libcurl/8.15.0/include/curl/easy.h, строка 87 · prototype

```
CURL_EXTERN void curl_easy_reset(CURL * curl)
```

Комментарий исходника

```
NAME curl_easy_reset()

DESCRIPTION

Re-initializes a curl handle to the default values. This puts back the
handle to the same state as it was in when it was just created.

It does keep: live connections, the Session ID cache, the DNS cache and the
cookies.
```

<a id="sym-2087326"></a>

## curl_easy_recv

Source/ThirdParty/libcurl/8.15.0/include/curl/easy.h, строка 97 · prototype

```
CURL_EXTERN CURLcode curl_easy_recv(CURL * curl,void * buffer,size_t buflen,size_t * n)
```

Комментарий исходника

```
NAME curl_easy_recv()

DESCRIPTION

Receives data from the connected socket. Use after successful
curl_easy_perform() with CURLOPT_CONNECT_ONLY option.
```

<a id="sym-2087327"></a>

## curl_easy_send

Source/ThirdParty/libcurl/8.15.0/include/curl/easy.h, строка 108 · prototype

```
CURL_EXTERN CURLcode curl_easy_send(CURL * curl,const void * buffer,size_t buflen,size_t * n)
```

Комментарий исходника

```
NAME curl_easy_send()

DESCRIPTION

Sends data over the connected socket. Use after successful
curl_easy_perform() with CURLOPT_CONNECT_ONLY option.
```

<a id="sym-2087328"></a>

## curl_easy_upkeep

Source/ThirdParty/libcurl/8.15.0/include/curl/easy.h, строка 119 · prototype

```
CURL_EXTERN CURLcode curl_easy_upkeep(CURL * curl)
```

Комментарий исходника

```
NAME curl_easy_upkeep()

DESCRIPTION

Performs connection upkeep for the given session handle.
```

<a id="sym-2087329"></a>

## curl_easy_header

Source/ThirdParty/libcurl/8.15.0/include/curl/header.h, строка 58 · prototype

```
CURL_EXTERN CURLHcode curl_easy_header(CURL * easy,const char * name,size_t index,unsigned int origin,int request,struct curl_header ** hout)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087330"></a>

## curl_easy_nextheader

Source/ThirdParty/libcurl/8.15.0/include/curl/header.h, строка 65 · prototype

```
CURL_EXTERN struct curl_header * curl_easy_nextheader(CURL * easy,unsigned int origin,int request,struct curl_header * prev)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087331"></a>

## curl_mprintf

Source/ThirdParty/libcurl/8.15.0/include/curl/mprintf.h, строка 56 · prototype

```
CURL_EXTERN int curl_mprintf(const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087332"></a>

## curl_mfprintf

Source/ThirdParty/libcurl/8.15.0/include/curl/mprintf.h, строка 58 · prototype

```
CURL_EXTERN int curl_mfprintf(FILE * fd,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087333"></a>

## curl_msprintf

Source/ThirdParty/libcurl/8.15.0/include/curl/mprintf.h, строка 60 · prototype

```
CURL_EXTERN int curl_msprintf(char * buffer,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087334"></a>

## curl_msnprintf

Source/ThirdParty/libcurl/8.15.0/include/curl/mprintf.h, строка 62 · prototype

```
CURL_EXTERN int curl_msnprintf(char * buffer,size_t maxlength,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087335"></a>

## curl_mvprintf

Source/ThirdParty/libcurl/8.15.0/include/curl/mprintf.h, строка 65 · prototype

```
CURL_EXTERN int curl_mvprintf(const char * format,va_list args)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087336"></a>

## curl_mvfprintf

Source/ThirdParty/libcurl/8.15.0/include/curl/mprintf.h, строка 67 · prototype

```
CURL_EXTERN int curl_mvfprintf(FILE * fd,const char * format,va_list args)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087337"></a>

## curl_mvsprintf

Source/ThirdParty/libcurl/8.15.0/include/curl/mprintf.h, строка 69 · prototype

```
CURL_EXTERN int curl_mvsprintf(char * buffer,const char * format,va_list args)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087338"></a>

## curl_mvsnprintf

Source/ThirdParty/libcurl/8.15.0/include/curl/mprintf.h, строка 71 · prototype

```
CURL_EXTERN int curl_mvsnprintf(char * buffer,size_t maxlength,const char * format,va_list args)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087339"></a>

## curl_maprintf

Source/ThirdParty/libcurl/8.15.0/include/curl/mprintf.h, строка 74 · prototype

```
CURL_EXTERN char * curl_maprintf(const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087340"></a>

## curl_mvaprintf

Source/ThirdParty/libcurl/8.15.0/include/curl/mprintf.h, строка 76 · prototype

```
CURL_EXTERN char * curl_mvaprintf(const char * format,va_list args)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087341"></a>

## curl_multi_init

Source/ThirdParty/libcurl/8.15.0/include/curl/multi.h, строка 127 · prototype

```
CURL_EXTERN CURLM * curl_multi_init(void)
```

Комментарий исходника

```
Name:    curl_multi_init()

Desc:    initialize multi-style curl usage

Returns: a new CURLM handle to use in all 'curl_multi' functions.
```

<a id="sym-2087342"></a>

## curl_multi_add_handle

Source/ThirdParty/libcurl/8.15.0/include/curl/multi.h, строка 136 · prototype

```
CURL_EXTERN CURLMcode curl_multi_add_handle(CURLM * multi_handle,CURL * curl_handle)
```

Комментарий исходника

```
Name:    curl_multi_add_handle()

Desc:    add a standard curl handle to the multi stack

Returns: CURLMcode type, general multi error code.
```

<a id="sym-2087343"></a>

## curl_multi_remove_handle

Source/ThirdParty/libcurl/8.15.0/include/curl/multi.h, строка 146 · prototype

```
CURL_EXTERN CURLMcode curl_multi_remove_handle(CURLM * multi_handle,CURL * curl_handle)
```

Комментарий исходника

```
Name:    curl_multi_remove_handle()

Desc:    removes a curl handle from the multi stack again

Returns: CURLMcode type, general multi error code.
```

<a id="sym-2087344"></a>

## curl_multi_fdset

Source/ThirdParty/libcurl/8.15.0/include/curl/multi.h, строка 158 · prototype

```
CURL_EXTERN CURLMcode curl_multi_fdset(CURLM * multi_handle,fd_set * read_fd_set,fd_set * write_fd_set,fd_set * exc_fd_set,int * max_fd)
```

Комментарий исходника

```
Name:    curl_multi_fdset()

Desc:    Ask curl for its fd_set sets. The app can use these to select() or
         poll() on. We want curl_multi_perform() called as soon as one of
         them are ready.

Returns: CURLMcode type, general multi error code.
```

<a id="sym-2087345"></a>

## curl_multi_wait

Source/ThirdParty/libcurl/8.15.0/include/curl/multi.h, строка 172 · prototype

```
CURL_EXTERN CURLMcode curl_multi_wait(CURLM * multi_handle,struct curl_waitfd extra_fds[],unsigned int extra_nfds,int timeout_ms,int * ret)
```

Комментарий исходника

```
Name:     curl_multi_wait()

Desc:     Poll on all fds within a CURLM set as well as any
          additional fds passed to the function.

Returns:  CURLMcode type, general multi error code.
```

<a id="sym-2087346"></a>

## curl_multi_poll

Source/ThirdParty/libcurl/8.15.0/include/curl/multi.h, строка 186 · prototype

```
CURL_EXTERN CURLMcode curl_multi_poll(CURLM * multi_handle,struct curl_waitfd extra_fds[],unsigned int extra_nfds,int timeout_ms,int * ret)
```

Комментарий исходника

```
Name:     curl_multi_poll()

Desc:     Poll on all fds within a CURLM set as well as any
          additional fds passed to the function.

Returns:  CURLMcode type, general multi error code.
```

<a id="sym-2087347"></a>

## curl_multi_wakeup

Source/ThirdParty/libcurl/8.15.0/include/curl/multi.h, строка 199 · prototype

```
CURL_EXTERN CURLMcode curl_multi_wakeup(CURLM * multi_handle)
```

Комментарий исходника

```
Name:     curl_multi_wakeup()

Desc:     wakes up a sleeping curl_multi_poll call.

Returns:  CURLMcode type, general multi error code.
```

<a id="sym-2087348"></a>

## curl_multi_perform

Source/ThirdParty/libcurl/8.15.0/include/curl/multi.h, строка 217 · prototype

```
CURL_EXTERN CURLMcode curl_multi_perform(CURLM * multi_handle,int * running_handles)
```

Комментарий исходника

```
Name:    curl_multi_perform()

Desc:    When the app thinks there is data available for curl it calls this
         function to read/write whatever there is right now. This returns
         as soon as the reads and writes are done. This function does not
         require that there actually is data available for reading or that
         data can be written, it can be called just in case. It returns
         the number of handles that still transfer data in the second
         argument's integer-pointer.

Returns: CURLMcode type, general multi error code. *NOTE* that this only
         returns errors etc regarding the whole multi stack. There might
         still have occurred problems on individual transfers even when
         this returns OK.
```

<a id="sym-2087349"></a>

## curl_multi_cleanup

Source/ThirdParty/libcurl/8.15.0/include/curl/multi.h, строка 230 · prototype

```
CURL_EXTERN CURLMcode curl_multi_cleanup(CURLM * multi_handle)
```

Комментарий исходника

```
Name:    curl_multi_cleanup()

Desc:    Cleans up and removes a whole multi stack. It does not free or
         touch any individual easy handles in any way. We need to define
         in what state those handles will be if this function is called
         in the middle of a transfer.

Returns: CURLMcode type, general multi error code.
```

<a id="sym-2087350"></a>

## curl_multi_info_read

Source/ThirdParty/libcurl/8.15.0/include/curl/multi.h, строка 260 · prototype

```
CURL_EXTERN CURLMsg * curl_multi_info_read(CURLM * multi_handle,int * msgs_in_queue)
```

Комментарий исходника

```
Name:    curl_multi_info_read()

Desc:    Ask the multi handle if there is any messages/informationals from
         the individual transfers. Messages include informationals such as
         error code from the transfer or just the fact that a transfer is
         completed. More details on these should be written down as well.

         Repeated calls to this function will return a new struct each
         time, until a special "end of msgs" struct is returned as a signal
         that there is no more to get at this point.

         The data the returned pointer points to will not survive calling
         curl_multi_cleanup().

         The 'CURLMsg' struct is meant to be simple and only contain basic
         information. If more involved information is wanted, we will
         provide the particular "transfer handle" in that struct and that
         should/could/would be used in subsequent curl_easy_getinfo() calls
         (or similar). The point being that we must never expose complex
         structs to applications, as then we will undoubtably get backwards
         compatibility problems in the future.

Returns: A pointer to a filled-in struct, or NULL if it failed or ran out
         of structs. It also writes the number of messages left in the
         queue (after this read) in the integer the second argument points
         to.
```

<a id="sym-2087351"></a>

## curl_multi_strerror

Source/ThirdParty/libcurl/8.15.0/include/curl/multi.h, строка 272 · prototype

```
CURL_EXTERN const char * curl_multi_strerror(CURLMcode)
```

Комментарий исходника

```
Name:    curl_multi_strerror()

Desc:    The curl_multi_strerror function may be used to turn a CURLMcode
         value into the equivalent human readable error string. This is
         useful for printing meaningful error messages.

Returns: A pointer to a null-terminated error message.
```

<a id="sym-2087352"></a>

## curl_multi_socket

Source/ThirdParty/libcurl/8.15.0/include/curl/multi.h, строка 318 · prototype

```
CURL_EXTERN CURLMcode CURL_DEPRECATED (7.19.5,"Use curl_multi_socket_action()") curl_multi_socket(CURLM * multi_handle,curl_socket_t s,int * running_handles)
```

[Одноимённые определения макроса](macros.md#macro-2284)

<a id="sym-2087353"></a>

## curl_multi_socket_action

Source/ThirdParty/libcurl/8.15.0/include/curl/multi.h, строка 320 · prototype

```
CURL_EXTERN CURLMcode curl_multi_socket_action(CURLM * multi_handle,curl_socket_t s,int ev_bitmask,int * running_handles)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087354"></a>

## curl_multi_socket_all

Source/ThirdParty/libcurl/8.15.0/include/curl/multi.h, строка 326 · prototype

```
CURL_EXTERN CURLMcode CURL_DEPRECATED (7.19.5,"Use curl_multi_socket_action()") curl_multi_socket_all(CURLM * multi_handle,int * running_handles)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087355"></a>

## curl_multi_timeout

Source/ThirdParty/libcurl/8.15.0/include/curl/multi.h, строка 344 · prototype

```
CURL_EXTERN CURLMcode curl_multi_timeout(CURLM * multi_handle,long * milliseconds)
```

Комментарий исходника

```
Name:    curl_multi_timeout()

Desc:    Returns the maximum number of milliseconds the app is allowed to
         wait before curl_multi_socket() or curl_multi_perform() must be
         called (to allow libcurl's timed events to take place).

Returns: CURLM error code.
```

<a id="sym-2087356"></a>

## curl_multi_setopt

Source/ThirdParty/libcurl/8.15.0/include/curl/multi.h, строка 409 · prototype

```
CURL_EXTERN CURLMcode curl_multi_setopt(CURLM * multi_handle,CURLMoption option,...)
```

[Одноимённые определения макроса](macros.md#macro-2283)

Комментарий исходника

```
Name:    curl_multi_setopt()

Desc:    Sets options for the multi handle.

Returns: CURLM error code.
```

<a id="sym-2087357"></a>

## curl_multi_assign

Source/ThirdParty/libcurl/8.15.0/include/curl/multi.h, строка 422 · prototype

```
CURL_EXTERN CURLMcode curl_multi_assign(CURLM * multi_handle,curl_socket_t sockfd,void * sockp)
```

Комментарий исходника

```
Name:    curl_multi_assign()

Desc:    This function sets an association in the multi handle between the
         given socket and a private pointer of the application. This is
         (only) useful for curl_multi_socket uses.

Returns: CURLM error code.
```

<a id="sym-2087358"></a>

## curl_multi_get_handles

Source/ThirdParty/libcurl/8.15.0/include/curl/multi.h, строка 435 · prototype

```
CURL_EXTERN CURL ** curl_multi_get_handles(CURLM * multi_handle)
```

Комментарий исходника

```
Name:    curl_multi_get_handles()

Desc:    Returns an allocated array holding all handles currently added to
         the multi handle. Marks the final entry with a NULL pointer. If
         there is no easy handle added to the multi handle, this function
         returns an array with the first entry as a NULL pointer.

Returns: NULL on failure, otherwise a CURL **array pointer
```

<a id="sym-2087359"></a>

## curl_pushheader_bynum

Source/ThirdParty/libcurl/8.15.0/include/curl/multi.h, строка 452 · prototype

```
CURL_EXTERN char * curl_pushheader_bynum(struct curl_pushheaders * h,size_t num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087360"></a>

## curl_pushheader_byname

Source/ThirdParty/libcurl/8.15.0/include/curl/multi.h, строка 454 · prototype

```
CURL_EXTERN char * curl_pushheader_byname(struct curl_pushheaders * h,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087361"></a>

## curl_multi_waitfds

Source/ThirdParty/libcurl/8.15.0/include/curl/multi.h, строка 472 · prototype

```
CURL_EXTERN CURLMcode curl_multi_waitfds(CURLM * multi,struct curl_waitfd * ufds,unsigned int size,unsigned int * fd_count)
```

Комментарий исходника

```
Name:    curl_multi_waitfds()

Desc:    Ask curl for fds for polling. The app can use these to poll on.
         We want curl_multi_perform() called as soon as one of them are
         ready. Passing zero size allows to get just a number of fds.

Returns: CURLMcode type, general multi error code.
```

<a id="sym-2087362"></a>

## curl_easy_option_by_name

Source/ThirdParty/libcurl/8.15.0/include/curl/options.h, строка 59 · prototype

```
CURL_EXTERN const struct curl_easyoption * curl_easy_option_by_name(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087363"></a>

## curl_easy_option_by_id

Source/ThirdParty/libcurl/8.15.0/include/curl/options.h, строка 62 · prototype

```
CURL_EXTERN const struct curl_easyoption * curl_easy_option_by_id(CURLoption id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087364"></a>

## curl_easy_option_next

Source/ThirdParty/libcurl/8.15.0/include/curl/options.h, строка 65 · prototype

```
CURL_EXTERN const struct curl_easyoption * curl_easy_option_next(const struct curl_easyoption * prev)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087365"></a>

## fread

Source/ThirdParty/libcurl/8.15.0/include/curl/stdcheaders.h, строка 29 · prototype

```
size_t fread(void *,size_t,size_t,FILE *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087366"></a>

## fwrite

Source/ThirdParty/libcurl/8.15.0/include/curl/stdcheaders.h, строка 30 · prototype

```
size_t fwrite(const void *,size_t,size_t,FILE *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087367"></a>

## strcasecmp

Source/ThirdParty/libcurl/8.15.0/include/curl/stdcheaders.h, строка 32 · prototype

```
int strcasecmp(const char *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087368"></a>

## strncasecmp

Source/ThirdParty/libcurl/8.15.0/include/curl/stdcheaders.h, строка 33 · prototype

```
int strncasecmp(const char *,const char *,size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087369"></a>

## curl_url

Source/ThirdParty/libcurl/8.15.0/include/curl/urlapi.h, строка 113 · prototype

```
CURL_EXTERN CURLU * curl_url(void)
```

Комментарий исходника

```
curl_url() creates a new CURLU handle and returns a pointer to it.
Must be freed with curl_url_cleanup().
```

<a id="sym-2087370"></a>

## curl_url_cleanup

Source/ThirdParty/libcurl/8.15.0/include/curl/urlapi.h, строка 120 · prototype

```
CURL_EXTERN void curl_url_cleanup(CURLU * handle)
```

Комментарий исходника

```
curl_url_cleanup() frees the CURLU handle and related resources used for
the URL parsing. It will not free strings previously returned with the URL
API.
```

<a id="sym-2087371"></a>

## curl_url_dup

Source/ThirdParty/libcurl/8.15.0/include/curl/urlapi.h, строка 126 · prototype

```
CURL_EXTERN CURLU * curl_url_dup(const CURLU * in)
```

Комментарий исходника

```
curl_url_dup() duplicates a CURLU handle and returns a new copy. The new
handle must also be freed with curl_url_cleanup().
```

<a id="sym-2087372"></a>

## curl_url_get

Source/ThirdParty/libcurl/8.15.0/include/curl/urlapi.h, строка 133 · prototype

```
CURL_EXTERN CURLUcode curl_url_get(const CURLU * handle,CURLUPart what,char ** part,unsigned int flags)
```

Комментарий исходника

```
curl_url_get() extracts a specific part of the URL from a CURLU
handle. Returns error code. The returned pointer MUST be freed with
curl_free() afterwards.
```

<a id="sym-2087373"></a>

## curl_url_set

Source/ThirdParty/libcurl/8.15.0/include/curl/urlapi.h, строка 141 · prototype

```
CURL_EXTERN CURLUcode curl_url_set(CURLU * handle,CURLUPart what,const char * part,unsigned int flags)
```

Комментарий исходника

```
curl_url_set() sets a specific part of the URL in a CURLU handle. Returns
error code. The passed in string will be copied. Passing a NULL instead of
a part string, clears that part.
```

<a id="sym-2087374"></a>

## curl_url_strerror

Source/ThirdParty/libcurl/8.15.0/include/curl/urlapi.h, строка 149 · prototype

```
CURL_EXTERN const char * curl_url_strerror(CURLUcode)
```

Комментарий исходника

```
curl_url_strerror() turns a CURLUcode value into the equivalent human
readable error string. This is useful for printing meaningful error
messages.
```

<a id="sym-2087375"></a>

## curl_ws_recv

Source/ThirdParty/libcurl/8.15.0/include/curl/websockets.h, строка 55 · prototype

```
CURL_EXTERN CURLcode curl_ws_recv(CURL * curl,void * buffer,size_t buflen,size_t * recv,const struct curl_ws_frame ** metap)
```

Комментарий исходника

```
NAME curl_ws_recv()

DESCRIPTION

Receives data from the websocket connection. Use after successful
curl_easy_perform() with CURLOPT_CONNECT_ONLY option.
```

<a id="sym-2087376"></a>

## curl_ws_send

Source/ThirdParty/libcurl/8.15.0/include/curl/websockets.h, строка 70 · prototype

```
CURL_EXTERN CURLcode curl_ws_send(CURL * curl,const void * buffer,size_t buflen,size_t * sent,curl_off_t fragsize,unsigned int flags)
```

Комментарий исходника

```
NAME curl_ws_send()

DESCRIPTION

Sends data over the websocket connection. Use after successful
curl_easy_perform() with CURLOPT_CONNECT_ONLY option.
```

<a id="sym-2087377"></a>

## curl_ws_meta

Source/ThirdParty/libcurl/8.15.0/include/curl/websockets.h, строка 79 · prototype

```
CURL_EXTERN const struct curl_ws_frame * curl_ws_meta(CURL * curl)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087378"></a>

## dav1d_data_props_unref

Source/ThirdParty/libdav1d/v1.5.1/include/common.h, строка 88 · prototype

```
DAV1D_API void dav1d_data_props_unref(Dav1dDataProps * props)
```

Комментарий исходника

```
Release reference to a Dav1dDataProps.
```

<a id="sym-2087379"></a>

## dav1d_data_create

Source/ThirdParty/libdav1d/v1.5.1/include/data.h, строка 55 · prototype

```
DAV1D_API uint8_t * dav1d_data_create(Dav1dData * data,size_t sz)
```

Комментарий исходника

```
Allocate data.

@param data Input context.
@param   sz Size of the data that should be allocated.

@return Pointer to the allocated buffer on success. NULL on error.
```

<a id="sym-2087380"></a>

## dav1d_data_wrap

Source/ThirdParty/libdav1d/v1.5.1/include/data.h, строка 71 · prototype

```
DAV1D_API int dav1d_data_wrap(Dav1dData * data,const uint8_t * buf,size_t sz,void (* free_callback)(const uint8_t * buf,void * cookie),void * cookie)
```

Комментарий исходника

```
Wrap an existing data array.

@param          data Input context.
@param           buf The data to be wrapped.
@param            sz Size of the data.
@param free_callback Function to be called when we release our last
                     reference to this data. In this callback, $buf will be
                     the $buf argument to this function, and $cookie will
                     be the $cookie input argument to this function.
@param        cookie Opaque parameter passed to free_callback().

@return 0 on success. A negative DAV1D_ERR value on error.
```

<a id="sym-2087381"></a>

## dav1d_data_wrap_user_data

Source/ThirdParty/libdav1d/v1.5.1/include/data.h, строка 96 · prototype

```
DAV1D_API int dav1d_data_wrap_user_data(Dav1dData * data,const uint8_t * user_data,void (* free_callback)(const uint8_t * user_data,void * cookie),void * cookie)
```

Комментарий исходника

```
Wrap a user-provided data pointer into a reference counted object.

data->m.user_data field will initialized to wrap the provided $user_data
pointer.

$free_callback will be called on the same thread that released the last
reference. If frame threading is used, make sure $free_callback is
thread-safe.

@param          data Input context.
@param     user_data The user data to be wrapped.
@param free_callback Function to be called when we release our last
                     reference to this data. In this callback, $user_data
                     will be the $user_data argument to this function, and
                     $cookie will be the $cookie input argument to this
                     function.
@param        cookie Opaque parameter passed to $free_callback.

@return 0 on success. A negative DAV1D_ERR value on error.
```

<a id="sym-2087382"></a>

## dav1d_data_unref

Source/ThirdParty/libdav1d/v1.5.1/include/data.h, строка 111 · prototype

```
DAV1D_API void dav1d_data_unref(Dav1dData * data)
```

Комментарий исходника

```
Free the data reference.

The reference count for data->m.user_data will be decremented (if it has been
initialized with dav1d_data_wrap_user_data). The $data object will be memset
to 0.

@param data Input context.
```

<a id="sym-2087383"></a>

## dav1d_version

Source/ThirdParty/libdav1d/v1.5.1/include/dav1d.h, строка 104 · prototype

```
DAV1D_API const char * dav1d_version(void)
```

Комментарий исходника

```
Get library version.
```

<a id="sym-2087384"></a>

## dav1d_version_api

Source/ThirdParty/libdav1d/v1.5.1/include/dav1d.h, строка 113 · prototype

```
DAV1D_API unsigned dav1d_version_api(void)
```

Комментарий исходника

```
Get library API version.

@return A value in the format 0x00XXYYZZ, where XX is the major version,
        YY the minor version, and ZZ the patch version.
@see DAV1D_API_MAJOR, DAV1D_API_MINOR, DAV1D_API_PATCH
```

<a id="sym-2087385"></a>

## dav1d_default_settings

Source/ThirdParty/libdav1d/v1.5.1/include/dav1d.h, строка 120 · prototype

```
DAV1D_API void dav1d_default_settings(Dav1dSettings * s)
```

Комментарий исходника

```
Initialize settings to default values.

@param s Input settings context.
```

<a id="sym-2087386"></a>

## dav1d_open

Source/ThirdParty/libdav1d/v1.5.1/include/dav1d.h, строка 134 · prototype

```
DAV1D_API int dav1d_open(Dav1dContext ** c_out,const Dav1dSettings * s)
```

Комментарий исходника

```
Allocate and open a decoder instance.

@param c_out The decoder instance to open. *c_out will be set to the
             allocated context.
@param     s Input settings context.

@note The context must be freed using dav1d_close() when decoding is
      finished.

@return 0 on success, or < 0 (a negative DAV1D_ERR code) on error.
```

<a id="sym-2087387"></a>

## dav1d_parse_sequence_header

Source/ThirdParty/libdav1d/v1.5.1/include/dav1d.h, строка 154 · prototype

```
DAV1D_API int dav1d_parse_sequence_header(Dav1dSequenceHeader * out,const uint8_t * buf,const size_t sz)
```

Комментарий исходника

```
Parse a Sequence Header OBU from bitstream data.

@param out Output Sequence Header.
@param buf The data to be parser.
@param sz  Size of the data.

@return
                 0: Success, and out is filled with the parsed Sequence Header
                    OBU parameters.
 DAV1D_ERR(ENOENT): No Sequence Header OBUs were found in the buffer.
 Other negative DAV1D_ERR codes: Invalid data in the buffer, invalid passed-in
                                 arguments, and other errors during parsing.

@note It is safe to feed this function data containing other OBUs than a
      Sequence Header, as they will simply be ignored. If there is more than
      one Sequence Header OBU present, only the last will be returned.
```

<a id="sym-2087388"></a>

## dav1d_send_data

Source/ThirdParty/libdav1d/v1.5.1/include/dav1d.h, строка 174 · prototype

```
DAV1D_API int dav1d_send_data(Dav1dContext * c,Dav1dData * in)
```

Комментарий исходника

```
Feed bitstream data to the decoder, in the form of one or multiple AV1
Open Bitstream Units (OBUs).

@param   c Input decoder instance.
@param  in Input bitstream data. On success, ownership of the reference is
           passed to the library.

@return
        0: Success, and the data was consumed.
 DAV1D_ERR(EAGAIN): The data can't be consumed. dav1d_get_picture() should
                    be called to get one or more frames before the function
                    can consume new data.
 Other negative DAV1D_ERR codes: Error during decoding or because of invalid
                                 passed-in arguments. The reference remains
                                 owned by the caller.
```

<a id="sym-2087389"></a>

## dav1d_get_picture

Source/ThirdParty/libdav1d/v1.5.1/include/dav1d.h, строка 226 · prototype

```
DAV1D_API int dav1d_get_picture(Dav1dContext * c,Dav1dPicture * out)
```

Комментарий исходника

```
Return a decoded picture.

@param   c Input decoder instance.
@param out Output frame. The caller assumes ownership of the returned
           reference.

@return
        0: Success, and a frame is returned.
 DAV1D_ERR(EAGAIN): Not enough data to output a frame. dav1d_send_data()
                    should be called with new input.
 Other negative DAV1D_ERR codes: Error during decoding or because of invalid
                                 passed-in arguments.

@note To drain buffered frames from the decoder (i.e. on end of stream),
      call this function until it returns DAV1D_ERR(EAGAIN).

@code{.c}
 Dav1dData data = { 0 };
 Dav1dPicture p = { 0 };
 int res;

 read_data(&data);
 do {
     res = dav1d_send_data(c, &data);
     // Keep going even if the function can't consume the current data
        packet. It eventually will after one or more frames have been
        returned in this loop.
     if (res < 0 && res != DAV1D_ERR(EAGAIN))
         free_and_abort();
     res = dav1d_get_picture(c, &p);
     if (res < 0) {
         if (res != DAV1D_ERR(EAGAIN))
             free_and_abort();
     } else
         output_and_unref_picture(&p);
 // Stay in the loop as long as there's data to consume.
 } while (data.sz || read_data(&data) == SUCCESS);

 // Handle EOS by draining all buffered frames.
 do {
     res = dav1d_get_picture(c, &p);
     if (res < 0) {
         if (res != DAV1D_ERR(EAGAIN))
             free_and_abort();
     } else
         output_and_unref_picture(&p);
 } while (res == 0);
@endcode
```

<a id="sym-2087390"></a>

## dav1d_apply_grain

Source/ThirdParty/libdav1d/v1.5.1/include/dav1d.h, строка 246 · prototype

```
DAV1D_API int dav1d_apply_grain(Dav1dContext * c,Dav1dPicture * out,const Dav1dPicture * in)
```

Комментарий исходника

```
Apply film grain to a previously decoded picture. If the picture contains no
film grain metadata, then this function merely returns a new reference.

@param   c Input decoder instance.
@param out Output frame. The caller assumes ownership of the returned
           reference.
@param  in Input frame. No ownership is transferred.

@return
        0: Success, and a frame is returned.
 Other negative DAV1D_ERR codes: Error due to lack of memory or because of
                                 invalid passed-in arguments.

@note If `Dav1dSettings.apply_grain` is true, film grain was already applied
      by `dav1d_get_picture`, and so calling this function leads to double
      application of film grain. Users should only call this when needed.
```

<a id="sym-2087391"></a>

## dav1d_close

Source/ThirdParty/libdav1d/v1.5.1/include/dav1d.h, строка 254 · prototype

```
DAV1D_API void dav1d_close(Dav1dContext ** c_out)
```

Комментарий исходника

```
Close a decoder instance and free all associated memory.

@param c_out The decoder instance to close. *c_out will be set to NULL.
```

<a id="sym-2087392"></a>

## dav1d_flush

Source/ThirdParty/libdav1d/v1.5.1/include/dav1d.h, строка 266 · prototype

```
DAV1D_API void dav1d_flush(Dav1dContext * c)
```

Комментарий исходника

```
Flush all delayed frames in decoder and clear internal decoder state,
to be used when seeking.

@param c Input decoder instance.

@note Decoding will start only after a valid sequence header OBU is
      delivered to dav1d_send_data().
```

<a id="sym-2087393"></a>

## dav1d_get_event_flags

Source/ThirdParty/libdav1d/v1.5.1/include/dav1d.h, строка 295 · prototype

```
DAV1D_API int dav1d_get_event_flags(Dav1dContext * c,enum Dav1dEventFlags * flags)
```

Комментарий исходника

```
Fetch a combination of DAV1D_EVENT_FLAG_* event flags generated by the decoding
process.

@param c Input decoder instance.
@param flags Where to write the flags.

@return 0 on success, or < 0 (a negative DAV1D_ERR code) on error.

@note Calling this function will clear all the event flags currently stored in
      the decoder.
```

<a id="sym-2087394"></a>

## dav1d_get_decode_error_data_props

Source/ThirdParty/libdav1d/v1.5.1/include/dav1d.h, строка 308 · prototype

```
DAV1D_API int dav1d_get_decode_error_data_props(Dav1dContext * c,Dav1dDataProps * out)
```

Комментарий исходника

```
Retrieve the user-provided metadata associated with the input data packet
for the last decoding error reported to the user, i.e. a negative return
value (not EAGAIN) from dav1d_send_data() or dav1d_get_picture().

@param   c Input decoder instance.
@param out Output Dav1dDataProps. On success, the caller assumes ownership of
           the returned reference.

@return 0 on success, or < 0 (a negative DAV1D_ERR code) on error.
```

<a id="sym-2087395"></a>

## dav1d_get_frame_delay

Source/ThirdParty/libdav1d/v1.5.1/include/dav1d.h, строка 323 · prototype

```
DAV1D_API int dav1d_get_frame_delay(const Dav1dSettings * s)
```

Комментарий исходника

```
Get the decoder delay, which is the number of internally buffered frames, not
including reference frames.
This value is guaranteed to be >= 1 and <= max_frame_delay.

@param s Input settings context.

@return Decoder frame delay on success, or < 0 (a negative DAV1D_ERR code) on
        error.

@note The returned delay is valid only for a Dav1dContext initialized with the
      provided Dav1dSettings.
```

<a id="sym-2087396"></a>

## dav1d_picture_unref

Source/ThirdParty/libdav1d/v1.5.1/include/picture.h, строка 151 · prototype

```
DAV1D_API void dav1d_picture_unref(Dav1dPicture * p)
```

Комментарий исходника

```
Release reference to a picture.
```

<a id="sym-2087397"></a>

## tj3Init

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1046 · prototype

```
DLLEXPORT tjhandle tj3Init(int initType)
```

Комментарий исходника

```
Create a new TurboJPEG instance.

@param initType one of the @ref TJINIT "initialization options"

@return a handle to the newly-created instance, or NULL if an error occurred
(see #tj3GetErrorStr().)
```

<a id="sym-2087398"></a>

## tj3Set

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1061 · prototype

```
DLLEXPORT int tj3Set(tjhandle handle,int param,int value)
```

Комментарий исходника

```
Set the value of a parameter.

@param handle handle to a TurboJPEG instance

@param param one of the @ref TJPARAM "parameters"

@param value value of the parameter (refer to @ref TJPARAM
"parameter documentation")

@return 0 if successful, or -1 if an error occurred (see #tj3GetErrorStr().)
```

<a id="sym-2087399"></a>

## tj3Get

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1073 · prototype

```
DLLEXPORT int tj3Get(tjhandle handle,int param)
```

Комментарий исходника

```
Get the value of a parameter.

@param handle handle to a TurboJPEG instance

@param param one of the @ref TJPARAM "parameters"

@return the value of the specified parameter, or -1 if the value is unknown.
```

<a id="sym-2087400"></a>

## tj3Compress8

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1128 · prototype

```
DLLEXPORT int tj3Compress8(tjhandle handle,const unsigned char * srcBuf,int width,int pitch,int height,int pixelFormat,unsigned char ** jpegBuf,size_t * jpegSize)
```

Комментарий исходника

```
Compress an 8-bit-per-sample packed-pixel RGB, grayscale, or CMYK image into
an 8-bit-per-sample JPEG image.

@param handle handle to a TurboJPEG instance that has been initialized for
compression

@param srcBuf pointer to a buffer containing a packed-pixel RGB, grayscale,
or CMYK source image to be compressed.  This buffer should normally be
`pitch * height` samples in size.  However, you can also use this parameter
to compress from a specific region of a larger buffer.

@param width width (in pixels) of the source image

@param pitch samples per row in the source image.  Normally this should be
<tt>width * #tjPixelSize[pixelFormat]</tt>, if the image is unpadded.
(Setting this parameter to 0 is the equivalent of setting it to
<tt>width * #tjPixelSize[pixelFormat]</tt>.)  However, you can also use this
parameter to specify the row alignment/padding of the source image, to skip
rows, or to compress from a specific region of a larger buffer.

@param height height (in pixels) of the source image

@param pixelFormat pixel format of the source image (see @ref TJPF
"Pixel formats".)

@param jpegBuf address of a pointer to a byte buffer that will receive the
JPEG image.  TurboJPEG has the ability to reallocate the JPEG buffer to
accommodate the size of the JPEG image.  Thus, you can choose to:
-# pre-allocate the JPEG buffer with an arbitrary size using #tj3Alloc() and
let TurboJPEG grow the buffer as needed,
-# set `*jpegBuf` to NULL to tell TurboJPEG to allocate the buffer for you,
or
-# pre-allocate the buffer to a "worst case" size determined by calling
#tj3JPEGBufSize().  This should ensure that the buffer never has to be
re-allocated.  (Setting #TJPARAM_NOREALLOC guarantees that it won't be.)
.
If you choose option 1, then `*jpegSize` should be set to the size of your
pre-allocated buffer.  In any case, unless you have set #TJPARAM_NOREALLOC,
you should always check `*jpegBuf` upon return from this function, as it may
have changed.

@param jpegSize pointer to a size_t variable that holds the size of the JPEG
buffer.  If `*jpegBuf` points to a pre-allocated buffer, then `*jpegSize`
should be set to the size of the buffer.  Upon return, `*jpegSize` will
contain the size of the JPEG image (in bytes.)  If `*jpegBuf` points to a
JPEG buffer that is being reused from a previous call to one of the JPEG
compression functions, then `*jpegSize` is ignored.

@return 0 if successful, or -1 if an error occurred (see #tj3GetErrorStr()
and #tj3GetErrorCode().)
```

<a id="sym-2087401"></a>

## tj3Compress12

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1138 · prototype

```
DLLEXPORT int tj3Compress12(tjhandle handle,const short * srcBuf,int width,int pitch,int height,int pixelFormat,unsigned char ** jpegBuf,size_t * jpegSize)
```

Комментарий исходника

```
Compress a 12-bit-per-sample packed-pixel RGB, grayscale, or CMYK image into
a 12-bit-per-sample JPEG image.

\details \copydetails tj3Compress8()
```

<a id="sym-2087402"></a>

## tj3Compress16

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1148 · prototype

```
DLLEXPORT int tj3Compress16(tjhandle handle,const unsigned short * srcBuf,int width,int pitch,int height,int pixelFormat,unsigned char ** jpegBuf,size_t * jpegSize)
```

Комментарий исходника

```
Compress a 16-bit-per-sample packed-pixel RGB, grayscale, or CMYK image into
a 16-bit-per-sample lossless JPEG image.

\details \copydetails tj3Compress8()
```

<a id="sym-2087403"></a>

## tj3CompressFromYUV8

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1206 · prototype

```
DLLEXPORT int tj3CompressFromYUV8(tjhandle handle,const unsigned char * srcBuf,int width,int align,int height,unsigned char ** jpegBuf,size_t * jpegSize)
```

Комментарий исходника

```
Compress an 8-bit-per-sample unified planar YUV image into an
8-bit-per-sample JPEG image.

@param handle handle to a TurboJPEG instance that has been initialized for
compression

@param srcBuf pointer to a buffer containing a unified planar YUV source
image to be compressed.  The size of this buffer should match the value
returned by #tj3YUVBufSize() for the given image width, height, row
alignment, and level of chrominance subsampling (see #TJPARAM_SUBSAMP.)  The
Y, U (Cb), and V (Cr) image planes should be stored sequentially in the
buffer.  (Refer to @ref YUVnotes "YUV Image Format Notes".)

@param width width (in pixels) of the source image.  If the width is not an
even multiple of the MCU block width (see #tjMCUWidth), then an intermediate
buffer copy will be performed.

@param align row alignment (in bytes) of the source image (must be a power
of 2.)  Setting this parameter to n indicates that each row in each plane of
the source image is padded to the nearest multiple of n bytes
(1 = unpadded.)

@param height height (in pixels) of the source image.  If the height is not
an even multiple of the MCU block height (see #tjMCUHeight), then an
intermediate buffer copy will be performed.

@param jpegBuf address of a pointer to a byte buffer that will receive the
JPEG image.  TurboJPEG has the ability to reallocate the JPEG buffer to
accommodate the size of the JPEG image.  Thus, you can choose to:
-# pre-allocate the JPEG buffer with an arbitrary size using #tj3Alloc() and
let TurboJPEG grow the buffer as needed,
-# set `*jpegBuf` to NULL to tell TurboJPEG to allocate the buffer for you,
or
-# pre-allocate the buffer to a "worst case" size determined by calling
#tj3JPEGBufSize().  This should ensure that the buffer never has to be
re-allocated.  (Setting #TJPARAM_NOREALLOC guarantees that it won't be.)
.
If you choose option 1, then `*jpegSize` should be set to the size of your
pre-allocated buffer.  In any case, unless you have set #TJPARAM_NOREALLOC,
you should always check `*jpegBuf` upon return from this function, as it may
have changed.

@param jpegSize pointer to a size_t variable that holds the size of the JPEG
buffer.  If `*jpegBuf` points to a pre-allocated buffer, then `*jpegSize`
should be set to the size of the buffer.  Upon return, `*jpegSize` will
contain the size of the JPEG image (in bytes.)  If `*jpegBuf` points to a
JPEG buffer that is being reused from a previous call to one of the JPEG
compression functions, then `*jpegSize` is ignored.

@return 0 if successful, or -1 if an error occurred (see #tj3GetErrorStr()
and #tj3GetErrorCode().)
```

<a id="sym-2087404"></a>

## tj3CompressFromYUVPlanes8

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1270 · prototype

```
DLLEXPORT int tj3CompressFromYUVPlanes8(tjhandle handle,const unsigned char * const * srcPlanes,int width,const int * strides,int height,unsigned char ** jpegBuf,size_t * jpegSize)
```

Комментарий исходника

```
Compress a set of 8-bit-per-sample Y, U (Cb), and V (Cr) image planes into
an 8-bit-per-sample JPEG image.

@param handle handle to a TurboJPEG instance that has been initialized for
compression

@param srcPlanes an array of pointers to Y, U (Cb), and V (Cr) image planes
(or just a Y plane, if compressing a grayscale image) that contain a YUV
source image to be compressed.  These planes can be contiguous or
non-contiguous in memory.  The size of each plane should match the value
returned by #tj3YUVPlaneSize() for the given image width, height, strides,
and level of chrominance subsampling (see #TJPARAM_SUBSAMP.)  Refer to
@ref YUVnotes "YUV Image Format Notes" for more details.

@param width width (in pixels) of the source image.  If the width is not an
even multiple of the MCU block width (see #tjMCUWidth), then an intermediate
buffer copy will be performed.

@param strides an array of integers, each specifying the number of bytes per
row in the corresponding plane of the YUV source image.  Setting the stride
for any plane to 0 is the same as setting it to the plane width (see
@ref YUVnotes "YUV Image Format Notes".)  If `strides` is NULL, then the
strides for all planes will be set to their respective plane widths.  You
can adjust the strides in order to specify an arbitrary amount of row
padding in each plane or to create a JPEG image from a subregion of a larger
planar YUV image.

@param height height (in pixels) of the source image.  If the height is not
an even multiple of the MCU block height (see #tjMCUHeight), then an
intermediate buffer copy will be performed.

@param jpegBuf address of a pointer to a byte buffer that will receive the
JPEG image.  TurboJPEG has the ability to reallocate the JPEG buffer to
accommodate the size of the JPEG image.  Thus, you can choose to:
-# pre-allocate the JPEG buffer with an arbitrary size using #tj3Alloc() and
let TurboJPEG grow the buffer as needed,
-# set `*jpegBuf` to NULL to tell TurboJPEG to allocate the buffer for you,
or
-# pre-allocate the buffer to a "worst case" size determined by calling
#tj3JPEGBufSize().  This should ensure that the buffer never has to be
re-allocated.  (Setting #TJPARAM_NOREALLOC guarantees that it won't be.)
.
If you choose option 1, then `*jpegSize` should be set to the size of your
pre-allocated buffer.  In any case, unless you have set #TJPARAM_NOREALLOC,
you should always check `*jpegBuf` upon return from this function, as it may
have changed.

@param jpegSize pointer to a size_t variable that holds the size of the JPEG
buffer.  If `*jpegBuf` points to a pre-allocated buffer, then `*jpegSize`
should be set to the size of the buffer.  Upon return, `*jpegSize` will
contain the size of the JPEG image (in bytes.)  If `*jpegBuf` points to a
JPEG buffer that is being reused from a previous call to one of the JPEG
compression functions, then `*jpegSize` is ignored.

@return 0 if successful, or -1 if an error occurred (see #tj3GetErrorStr()
and #tj3GetErrorCode().)
```

<a id="sym-2087405"></a>

## tj3JPEGBufSize

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1303 · prototype

```
DLLEXPORT size_t tj3JPEGBufSize(int width,int height,int jpegSubsamp)
```

Комментарий исходника

```
The maximum size of the buffer (in bytes) required to hold a JPEG image with
the given parameters.  The number of bytes returned by this function is
larger than the size of the uncompressed source image.  The reason for this
is that the JPEG format uses 16-bit coefficients, so it is possible for a
very high-quality source image with very high-frequency content to expand
rather than compress when converted to the JPEG format.  Such images
represent very rare corner cases, but since there is no way to predict the
size of a JPEG image prior to compression, the corner cases have to be
handled.

@param width width (in pixels) of the image

@param height height (in pixels) of the image

@param jpegSubsamp the level of chrominance subsampling to be used when
generating the JPEG image (see @ref TJSAMP
"Chrominance subsampling options".)  #TJSAMP_UNKNOWN is treated like
#TJSAMP_444, since a buffer large enough to hold a JPEG image with no
subsampling should also be large enough to hold a JPEG image with an
arbitrary level of subsampling.  Note that lossless JPEG images always
use #TJSAMP_444.

@return the maximum size of the buffer (in bytes) required to hold the
image, or 0 if the arguments are out of bounds.
```

<a id="sym-2087406"></a>

## tj3YUVBufSize

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1324 · prototype

```
DLLEXPORT size_t tj3YUVBufSize(int width,int align,int height,int subsamp)
```

Комментарий исходника

```
The size of the buffer (in bytes) required to hold a unified planar YUV
image with the given parameters.

@param width width (in pixels) of the image

@param align row alignment (in bytes) of the image (must be a power of 2.)
Setting this parameter to n specifies that each row in each plane of the
image will be padded to the nearest multiple of n bytes (1 = unpadded.)

@param height height (in pixels) of the image

@param subsamp level of chrominance subsampling in the image (see
@ref TJSAMP "Chrominance subsampling options".)

@return the size of the buffer (in bytes) required to hold the image, or 0
if the arguments are out of bounds.
```

<a id="sym-2087407"></a>

## tj3YUVPlaneSize

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1348 · prototype

```
DLLEXPORT size_t tj3YUVPlaneSize(int componentID,int width,int stride,int height,int subsamp)
```

Комментарий исходника

```
The size of the buffer (in bytes) required to hold a YUV image plane with
the given parameters.

@param componentID ID number of the image plane (0 = Y, 1 = U/Cb, 2 = V/Cr)

@param width width (in pixels) of the YUV image.  NOTE: this is the width of
the whole image, not the plane width.

@param stride bytes per row in the image plane.  Setting this to 0 is the
equivalent of setting it to the plane width.

@param height height (in pixels) of the YUV image.  NOTE: this is the height
of the whole image, not the plane height.

@param subsamp level of chrominance subsampling in the image (see
@ref TJSAMP "Chrominance subsampling options".)

@return the size of the buffer (in bytes) required to hold the YUV image
plane, or 0 if the arguments are out of bounds.
```

<a id="sym-2087408"></a>

## tj3YUVPlaneWidth

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1366 · prototype

```
DLLEXPORT int tj3YUVPlaneWidth(int componentID,int width,int subsamp)
```

Комментарий исходника

```
The plane width of a YUV image plane with the given parameters.  Refer to
@ref YUVnotes "YUV Image Format Notes" for a description of plane width.

@param componentID ID number of the image plane (0 = Y, 1 = U/Cb, 2 = V/Cr)

@param width width (in pixels) of the YUV image

@param subsamp level of chrominance subsampling in the image (see
@ref TJSAMP "Chrominance subsampling options".)

@return the plane width of a YUV image plane with the given parameters, or 0
if the arguments are out of bounds.
```

<a id="sym-2087409"></a>

## tj3YUVPlaneHeight

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1383 · prototype

```
DLLEXPORT int tj3YUVPlaneHeight(int componentID,int height,int subsamp)
```

Комментарий исходника

```
The plane height of a YUV image plane with the given parameters.  Refer to
@ref YUVnotes "YUV Image Format Notes" for a description of plane height.

@param componentID ID number of the image plane (0 = Y, 1 = U/Cb, 2 = V/Cr)

@param height height (in pixels) of the YUV image

@param subsamp level of chrominance subsampling in the image (see
@ref TJSAMP "Chrominance subsampling options".)

@return the plane height of a YUV image plane with the given parameters, or
0 if the arguments are out of bounds.
```

<a id="sym-2087410"></a>

## tj3EncodeYUV8

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1429 · prototype

```
DLLEXPORT int tj3EncodeYUV8(tjhandle handle,const unsigned char * srcBuf,int width,int pitch,int height,int pixelFormat,unsigned char * dstBuf,int align)
```

Комментарий исходника

```
Encode an 8-bit-per-sample packed-pixel RGB or grayscale image into an
8-bit-per-sample unified planar YUV image.  This function performs color
conversion (which is accelerated in the libjpeg-turbo implementation) but
does not execute any of the other steps in the JPEG compression process.

@param handle handle to a TurboJPEG instance that has been initialized for
compression

@param srcBuf pointer to a buffer containing a packed-pixel RGB or grayscale
source image to be encoded.  This buffer should normally be `pitch * height`
bytes in size.  However, you can also use this parameter to encode from a
specific region of a larger buffer.

@param width width (in pixels) of the source image

@param pitch bytes per row in the source image.  Normally this should be
<tt>width * #tjPixelSize[pixelFormat]</tt>, if the image is unpadded.
(Setting this parameter to 0 is the equivalent of setting it to
<tt>width * #tjPixelSize[pixelFormat]</tt>.)  However, you can also use this
parameter to specify the row alignment/padding of the source image, to skip
rows, or to encode from a specific region of a larger packed-pixel image.

@param height height (in pixels) of the source image

@param pixelFormat pixel format of the source image (see @ref TJPF
"Pixel formats".)

@param dstBuf pointer to a buffer that will receive the unified planar YUV
image.  Use #tj3YUVBufSize() to determine the appropriate size for this
buffer based on the image width, height, row alignment, and level of
chrominance subsampling (see #TJPARAM_SUBSAMP.)  The Y, U (Cb), and V (Cr)
image planes will be stored sequentially in the buffer.  (Refer to
@ref YUVnotes "YUV Image Format Notes".)

@param align row alignment (in bytes) of the YUV image (must be a power of
2.)  Setting this parameter to n will cause each row in each plane of the
YUV image to be padded to the nearest multiple of n bytes (1 = unpadded.)
To generate images suitable for X Video, `align` should be set to 4.

@return 0 if successful, or -1 if an error occurred (see #tj3GetErrorStr()
and #tj3GetErrorCode().)
```

<a id="sym-2087411"></a>

## tj3EncodeYUVPlanes8

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1483 · prototype

```
DLLEXPORT int tj3EncodeYUVPlanes8(tjhandle handle,const unsigned char * srcBuf,int width,int pitch,int height,int pixelFormat,unsigned char ** dstPlanes,int * strides)
```

Комментарий исходника

```
Encode an 8-bit-per-sample packed-pixel RGB or grayscale image into separate
8-bit-per-sample Y, U (Cb), and V (Cr) image planes.  This function performs
color conversion (which is accelerated in the libjpeg-turbo implementation)
but does not execute any of the other steps in the JPEG compression process.

@param handle handle to a TurboJPEG instance that has been initialized for
compression

@param srcBuf pointer to a buffer containing a packed-pixel RGB or grayscale
source image to be encoded.  This buffer should normally be `pitch * height`
bytes in size.  However, you can also use this parameter to encode from a
specific region of a larger buffer.


@param width width (in pixels) of the source image

@param pitch bytes per row in the source image.  Normally this should be
<tt>width * #tjPixelSize[pixelFormat]</tt>, if the image is unpadded.
(Setting this parameter to 0 is the equivalent of setting it to
<tt>width * #tjPixelSize[pixelFormat]</tt>.)  However, you can also use this
parameter to specify the row alignment/padding of the source image, to skip
rows, or to encode from a specific region of a larger packed-pixel image.

@param height height (in pixels) of the source image

@param pixelFormat pixel format of the source image (see @ref TJPF
"Pixel formats".)

@param dstPlanes an array of pointers to Y, U (Cb), and V (Cr) image planes
(or just a Y plane, if generating a grayscale image) that will receive the
encoded image.  These planes can be contiguous or non-contiguous in memory.
Use #tj3YUVPlaneSize() to determine the appropriate size for each plane
based on the image width, height, strides, and level of chrominance
subsampling (see #TJPARAM_SUBSAMP.)  Refer to @ref YUVnotes
"YUV Image Format Notes" for more details.

@param strides an array of integers, each specifying the number of bytes per
row in the corresponding plane of the YUV image.  Setting the stride for any
plane to 0 is the same as setting it to the plane width (see @ref YUVnotes
"YUV Image Format Notes".)  If `strides` is NULL, then the strides for all
planes will be set to their respective plane widths.  You can adjust the
strides in order to add an arbitrary amount of row padding to each plane or
to encode an RGB or grayscale image into a subregion of a larger planar YUV
image.

@return 0 if successful, or -1 if an error occurred (see #tj3GetErrorStr()
and #tj3GetErrorCode().)
```

<a id="sym-2087412"></a>

## tj3DecompressHeader

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1511 · prototype

```
DLLEXPORT int tj3DecompressHeader(tjhandle handle,const unsigned char * jpegBuf,size_t jpegSize)
```

Комментарий исходника

```
Retrieve information about a JPEG image without decompressing it, or prime
the decompressor with quantization and Huffman tables.  If a JPEG image is
passed to this function, then the @ref TJPARAM "parameters" that describe
the JPEG image will be set when the function returns.

@param handle handle to a TurboJPEG instance that has been initialized for
decompression

@param jpegBuf pointer to a byte buffer containing a JPEG image or an
"abbreviated table specification" (AKA "tables-only") datastream.  Passing a
tables-only datastream to this function primes the decompressor with
quantization and Huffman tables that can be used when decompressing
subsequent "abbreviated image" datastreams.  This is useful, for instance,
when decompressing video streams in which all frames share the same
quantization and Huffman tables.

@param jpegSize size of the JPEG image or tables-only datastream (in bytes)

@return 0 if successful, or -1 if an error occurred (see #tj3GetErrorStr()
and #tj3GetErrorCode().)
```

<a id="sym-2087413"></a>

## tj3GetScalingFactors

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1526 · prototype

```
DLLEXPORT tjscalingfactor * tj3GetScalingFactors(int * numScalingFactors)
```

Комментарий исходника

```
Returns a list of fractional scaling factors that the JPEG decompressor
supports.

@param numScalingFactors pointer to an integer variable that will receive
the number of elements in the list

@return a pointer to a list of fractional scaling factors, or NULL if an
error is encountered (see #tj3GetErrorStr().)
```

<a id="sym-2087414"></a>

## tj3SetScalingFactor

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1553 · prototype

```
DLLEXPORT int tj3SetScalingFactor(tjhandle handle,tjscalingfactor scalingFactor)
```

Комментарий исходника

```
Set the scaling factor for subsequent lossy decompression operations.

@param handle handle to a TurboJPEG instance that has been initialized for
decompression

@param scalingFactor #tjscalingfactor structure that specifies a fractional
scaling factor that the decompressor supports (see #tj3GetScalingFactors()),
or <tt>#TJUNSCALED</tt> for no scaling.  Decompression scaling is a function
of the IDCT algorithm, so scaling factors are generally limited to multiples
of 1/8.  If the entire JPEG image will be decompressed, then the width and
height of the scaled destination image can be determined by calling
#TJSCALED() with the JPEG width and height (see #TJPARAM_JPEGWIDTH and
#TJPARAM_JPEGHEIGHT) and the specified scaling factor.  When decompressing
into a planar YUV image, an intermediate buffer copy will be performed if
the width or height of the scaled destination image is not an even multiple
of the MCU block size (see #tjMCUWidth and #tjMCUHeight.)  Note that
decompression scaling is not available (and the specified scaling factor is
ignored) when decompressing lossless JPEG images (see #TJPARAM_LOSSLESS),
since the IDCT algorithm is not used with those images.  Note also that
#TJPARAM_FASTDCT is ignored when decompression scaling is enabled.

@return 0 if successful, or -1 if an error occurred (see #tj3GetErrorStr().)
```

<a id="sym-2087415"></a>

## tj3SetCroppingRegion

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1577 · prototype

```
DLLEXPORT int tj3SetCroppingRegion(tjhandle handle,tjregion croppingRegion)
```

Комментарий исходника

```
Set the cropping region for partially decompressing a lossy JPEG image into
a packed-pixel image

@param handle handle to a TurboJPEG instance that has been initialized for
decompression

@param croppingRegion #tjregion structure that specifies a subregion of the
JPEG image to decompress, or <tt>#TJUNCROPPED</tt> for no cropping.  The
left boundary of the cropping region must be evenly divisible by the scaled
MCU block width (<tt>#TJSCALED(#tjMCUWidth[subsamp], scalingFactor)</tt>,
where `subsamp` is the level of chrominance subsampling in the JPEG image
(see #TJPARAM_SUBSAMP) and `scalingFactor` is the decompression scaling
factor (see #tj3SetScalingFactor().)  The cropping region should be
specified relative to the scaled image dimensions.  Unless `croppingRegion`
is <tt>#TJUNCROPPED</tt>, the JPEG header must be read (see
#tj3DecompressHeader()) prior to calling this function.

@return 0 if successful, or -1 if an error occurred (see #tj3GetErrorStr().)
```

<a id="sym-2087416"></a>

## tj3Decompress8

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1622 · prototype

```
DLLEXPORT int tj3Decompress8(tjhandle handle,const unsigned char * jpegBuf,size_t jpegSize,unsigned char * dstBuf,int pitch,int pixelFormat)
```

Комментарий исходника

```
Decompress an 8-bit-per-sample JPEG image into an 8-bit-per-sample
packed-pixel RGB, grayscale, or CMYK image.  The @ref TJPARAM "parameters"
that describe the JPEG image will be set when this function returns.

@param handle handle to a TurboJPEG instance that has been initialized for
decompression

@param jpegBuf pointer to a byte buffer containing the JPEG image to
decompress

@param jpegSize size of the JPEG image (in bytes)

@param dstBuf pointer to a buffer that will receive the packed-pixel
decompressed image.  This buffer should normally be
`pitch * destinationHeight` samples in size.  However, you can also use this
parameter to decompress into a specific region of a larger buffer.  NOTE:
If the JPEG image is lossy, then `destinationHeight` is either the scaled
JPEG height (see #TJSCALED(), #TJPARAM_JPEGHEIGHT, and
#tj3SetScalingFactor()) or the height of the cropping region (see
#tj3SetCroppingRegion().)  If the JPEG image is lossless, then
`destinationHeight` is the JPEG height.

@param pitch samples per row in the destination image.  Normally this should
be set to <tt>destinationWidth * #tjPixelSize[pixelFormat]</tt>, if the
destination image should be unpadded.  (Setting this parameter to 0 is the
equivalent of setting it to
<tt>destinationWidth * #tjPixelSize[pixelFormat]</tt>.)  However, you can
also use this parameter to specify the row alignment/padding of the
destination image, to skip rows, or to decompress into a specific region of
a larger buffer.  NOTE: If the JPEG image is lossy, then `destinationWidth`
is either the scaled JPEG width (see #TJSCALED(), #TJPARAM_JPEGWIDTH, and
#tj3SetScalingFactor()) or the width of the cropping region (see
#tj3SetCroppingRegion().)  If the JPEG image is lossless, then
`destinationWidth` is the JPEG width.

@param pixelFormat pixel format of the destination image (see @ref
TJPF "Pixel formats".)

@return 0 if successful, or -1 if an error occurred (see #tj3GetErrorStr()
and #tj3GetErrorCode().)
```

<a id="sym-2087417"></a>

## tj3Decompress12

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1632 · prototype

```
DLLEXPORT int tj3Decompress12(tjhandle handle,const unsigned char * jpegBuf,size_t jpegSize,short * dstBuf,int pitch,int pixelFormat)
```

Комментарий исходника

```
Decompress a 12-bit-per-sample JPEG image into a 12-bit-per-sample
packed-pixel RGB, grayscale, or CMYK image.

\details \copydetails tj3Decompress8()
```

<a id="sym-2087418"></a>

## tj3Decompress16

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1642 · prototype

```
DLLEXPORT int tj3Decompress16(tjhandle handle,const unsigned char * jpegBuf,size_t jpegSize,unsigned short * dstBuf,int pitch,int pixelFormat)
```

Комментарий исходника

```
Decompress a 16-bit-per-sample lossless JPEG image into a 16-bit-per-sample
packed-pixel RGB, grayscale, or CMYK image.

\details \copydetails tj3Decompress8()
```

<a id="sym-2087419"></a>

## tj3DecompressToYUV8

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1678 · prototype

```
DLLEXPORT int tj3DecompressToYUV8(tjhandle handle,const unsigned char * jpegBuf,size_t jpegSize,unsigned char * dstBuf,int align)
```

Комментарий исходника

```
Decompress an 8-bit-per-sample JPEG image into an 8-bit-per-sample unified
planar YUV image.  This function performs JPEG decompression but leaves out
the color conversion step, so a planar YUV image is generated instead of a
packed-pixel image.  The @ref TJPARAM "parameters" that describe the JPEG
image will be set when this function returns.

@param handle handle to a TurboJPEG instance that has been initialized for
decompression

@param jpegBuf pointer to a byte buffer containing the JPEG image to
decompress

@param jpegSize size of the JPEG image (in bytes)

@param dstBuf pointer to a buffer that will receive the unified planar YUV
decompressed image.  Use #tj3YUVBufSize() to determine the appropriate size
for this buffer based on the scaled JPEG width and height (see #TJSCALED(),
#TJPARAM_JPEGWIDTH, #TJPARAM_JPEGHEIGHT, and #tj3SetScalingFactor()), row
alignment, and level of chrominance subsampling (see #TJPARAM_SUBSAMP.)  The
Y, U (Cb), and V (Cr) image planes will be stored sequentially in the
buffer.  (Refer to @ref YUVnotes "YUV Image Format Notes".)

@param align row alignment (in bytes) of the YUV image (must be a power of
2.)  Setting this parameter to n will cause each row in each plane of the
YUV image to be padded to the nearest multiple of n bytes (1 = unpadded.)
To generate images suitable for X Video, `align` should be set to 4.

@return 0 if successful, or -1 if an error occurred (see #tj3GetErrorStr()
and #tj3GetErrorCode().)
```

<a id="sym-2087420"></a>

## tj3DecompressToYUVPlanes8

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1720 · prototype

```
DLLEXPORT int tj3DecompressToYUVPlanes8(tjhandle handle,const unsigned char * jpegBuf,size_t jpegSize,unsigned char ** dstPlanes,int * strides)
```

Комментарий исходника

```
Decompress an 8-bit-per-sample JPEG image into separate 8-bit-per-sample Y,
U (Cb), and V (Cr) image planes.  This function performs JPEG decompression
but leaves out the color conversion step, so a planar YUV image is generated
instead of a packed-pixel image.  The @ref TJPARAM "parameters" that
describe the JPEG image will be set when this function returns.

@param handle handle to a TurboJPEG instance that has been initialized for
decompression

@param jpegBuf pointer to a byte buffer containing the JPEG image to
decompress

@param jpegSize size of the JPEG image (in bytes)

@param dstPlanes an array of pointers to Y, U (Cb), and V (Cr) image planes
(or just a Y plane, if decompressing a grayscale image) that will receive
the decompressed image.  These planes can be contiguous or non-contiguous in
memory.  Use #tj3YUVPlaneSize() to determine the appropriate size for each
plane based on the scaled JPEG width and height (see #TJSCALED(),
#TJPARAM_JPEGWIDTH, #TJPARAM_JPEGHEIGHT, and #tj3SetScalingFactor()),
strides, and level of chrominance subsampling (see #TJPARAM_SUBSAMP.)  Refer
to @ref YUVnotes "YUV Image Format Notes" for more details.

@param strides an array of integers, each specifying the number of bytes per
row in the corresponding plane of the YUV image.  Setting the stride for any
plane to 0 is the same as setting it to the scaled plane width (see
@ref YUVnotes "YUV Image Format Notes".)  If `strides` is NULL, then the
strides for all planes will be set to their respective scaled plane widths.
You can adjust the strides in order to add an arbitrary amount of row
padding to each plane or to decompress the JPEG image into a subregion of a
larger planar YUV image.

@return 0 if successful, or -1 if an error occurred (see #tj3GetErrorStr()
and #tj3GetErrorCode().)
```

<a id="sym-2087421"></a>

## tj3DecodeYUV8

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1771 · prototype

```
DLLEXPORT int tj3DecodeYUV8(tjhandle handle,const unsigned char * srcBuf,int align,unsigned char * dstBuf,int width,int pitch,int height,int pixelFormat)
```

Комментарий исходника

```
Decode an 8-bit-per-sample unified planar YUV image into an 8-bit-per-sample
packed-pixel RGB or grayscale image.  This function performs color
conversion (which is accelerated in the libjpeg-turbo implementation) but
does not execute any of the other steps in the JPEG decompression process.

@param handle handle to a TurboJPEG instance that has been initialized for
decompression

@param srcBuf pointer to a buffer containing a unified planar YUV source
image to be decoded.  The size of this buffer should match the value
returned by #tj3YUVBufSize() for the given image width, height, row
alignment, and level of chrominance subsampling (see #TJPARAM_SUBSAMP.)  The
Y, U (Cb), and V (Cr) image planes should be stored sequentially in the
source buffer.  (Refer to @ref YUVnotes "YUV Image Format Notes".)

@param align row alignment (in bytes) of the YUV source image (must be a
power of 2.)  Setting this parameter to n indicates that each row in each
plane of the YUV source image is padded to the nearest multiple of n bytes
(1 = unpadded.)

@param dstBuf pointer to a buffer that will receive the packed-pixel decoded
image.  This buffer should normally be `pitch * height` bytes in size.
However, you can also use this parameter to decode into a specific region of
a larger buffer.

@param width width (in pixels) of the source and destination images

@param pitch bytes per row in the destination image.  Normally this should
be set to <tt>width * #tjPixelSize[pixelFormat]</tt>, if the destination
image should be unpadded.  (Setting this parameter to 0 is the equivalent of
setting it to <tt>width * #tjPixelSize[pixelFormat]</tt>.)  However, you can
also use this parameter to specify the row alignment/padding of the
destination image, to skip rows, or to decode into a specific region of a
larger buffer.

@param height height (in pixels) of the source and destination images

@param pixelFormat pixel format of the destination image (see @ref TJPF
"Pixel formats".)

@return 0 if successful, or -1 if an error occurred (see #tj3GetErrorStr()
and #tj3GetErrorCode().)
```

<a id="sym-2087422"></a>

## tj3DecodeYUVPlanes8

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1825 · prototype

```
DLLEXPORT int tj3DecodeYUVPlanes8(tjhandle handle,const unsigned char * const * srcPlanes,const int * strides,unsigned char * dstBuf,int width,int pitch,int height,int pixelFormat)
```

Комментарий исходника

```
Decode a set of 8-bit-per-sample Y, U (Cb), and V (Cr) image planes into an
8-bit-per-sample packed-pixel RGB or grayscale image.  This function
performs color conversion (which is accelerated in the libjpeg-turbo
implementation) but does not execute any of the other steps in the JPEG
decompression process.

@param handle handle to a TurboJPEG instance that has been initialized for
decompression

@param srcPlanes an array of pointers to Y, U (Cb), and V (Cr) image planes
(or just a Y plane, if decoding a grayscale image) that contain a YUV image
to be decoded.  These planes can be contiguous or non-contiguous in memory.
The size of each plane should match the value returned by #tj3YUVPlaneSize()
for the given image width, height, strides, and level of chrominance
subsampling (see #TJPARAM_SUBSAMP.)  Refer to @ref YUVnotes
"YUV Image Format Notes" for more details.

@param strides an array of integers, each specifying the number of bytes per
row in the corresponding plane of the YUV source image.  Setting the stride
for any plane to 0 is the same as setting it to the plane width (see
@ref YUVnotes "YUV Image Format Notes".)  If `strides` is NULL, then the
strides for all planes will be set to their respective plane widths.  You
can adjust the strides in order to specify an arbitrary amount of row
padding in each plane or to decode a subregion of a larger planar YUV image.

@param dstBuf pointer to a buffer that will receive the packed-pixel decoded
image.  This buffer should normally be `pitch * height` bytes in size.
However, you can also use this parameter to decode into a specific region of
a larger buffer.

@param width width (in pixels) of the source and destination images

@param pitch bytes per row in the destination image.  Normally this should
be set to <tt>width * #tjPixelSize[pixelFormat]</tt>, if the destination
image should be unpadded.  (Setting this parameter to 0 is the equivalent of
setting it to <tt>width * #tjPixelSize[pixelFormat]</tt>.)  However, you can
also use this parameter to specify the row alignment/padding of the
destination image, to skip rows, or to decode into a specific region of a
larger buffer.

@param height height (in pixels) of the source and destination images

@param pixelFormat pixel format of the destination image (see @ref TJPF
"Pixel formats".)

@return 0 if successful, or -1 if an error occurred (see #tj3GetErrorStr()
and #tj3GetErrorCode().)
```

<a id="sym-2087423"></a>

## tj3Transform

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1891 · prototype

```
DLLEXPORT int tj3Transform(tjhandle handle,const unsigned char * jpegBuf,size_t jpegSize,int n,unsigned char ** dstBufs,size_t * dstSizes,const tjtransform * transforms)
```

Комментарий исходника

```
Losslessly transform a JPEG image into another JPEG image.  Lossless
transforms work by moving the raw DCT coefficients from one JPEG image
structure to another without altering the values of the coefficients.  While
this is typically faster than decompressing the image, transforming it, and
re-compressing it, lossless transforms are not free.  Each lossless
transform requires reading and performing entropy decoding on all of the
coefficients in the source image, regardless of the size of the destination
image.  Thus, this function provides a means of generating multiple
transformed images from the same source or applying multiple transformations
simultaneously, in order to eliminate the need to read the source
coefficients multiple times.

@param handle handle to a TurboJPEG instance that has been initialized for
lossless transformation

@param jpegBuf pointer to a byte buffer containing the JPEG source image to
transform

@param jpegSize size of the JPEG source image (in bytes)

@param n the number of transformed JPEG images to generate

@param dstBufs pointer to an array of n byte buffers.  `dstBufs[i]` will
receive a JPEG image that has been transformed using the parameters in
`transforms[i]`.  TurboJPEG has the ability to reallocate the JPEG
destination buffer to accommodate the size of the transformed JPEG image.
Thus, you can choose to:
-# pre-allocate the JPEG destination buffer with an arbitrary size using
#tj3Alloc() and let TurboJPEG grow the buffer as needed,
-# set `dstBufs[i]` to NULL to tell TurboJPEG to allocate the buffer for
you, or
-# pre-allocate the buffer to a "worst case" size determined by calling
#tj3JPEGBufSize() with the transformed or cropped width and height.  Under
normal circumstances, this should ensure that the buffer never has to be
re-allocated.  (Setting #TJPARAM_NOREALLOC guarantees that it won't be.)
Note, however, that there are some rare cases (such as transforming images
with a large amount of embedded EXIF or ICC profile data) in which the
transformed JPEG image will be larger than the worst-case size, and
#TJPARAM_NOREALLOC cannot be used in those cases.
.
If you choose option 1, then `dstSizes[i]` should be set to the size of your
pre-allocated buffer.  In any case, unless you have set #TJPARAM_NOREALLOC,
you should always check `dstBufs[i]` upon return from this function, as it
may have changed.

@param dstSizes pointer to an array of n size_t variables that will receive
the actual sizes (in bytes) of each transformed JPEG image.  If `dstBufs[i]`
points to a pre-allocated buffer, then `dstSizes[i]` should be set to the
size of the buffer.  Upon return, `dstSizes[i]` will contain the size of the
transformed JPEG image (in bytes.)

@param transforms pointer to an array of n #tjtransform structures, each of
which specifies the transform parameters and/or cropping region for the
corresponding transformed JPEG image.

@return 0 if successful, or -1 if an error occurred (see #tj3GetErrorStr()
and #tj3GetErrorCode().)
```

<a id="sym-2087424"></a>

## tj3Destroy

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1902 · prototype

```
DLLEXPORT void tj3Destroy(tjhandle handle)
```

Комментарий исходника

```
Destroy a TurboJPEG instance.

@param handle handle to a TurboJPEG instance.  If the handle is NULL, then
this function has no effect.
```

<a id="sym-2087425"></a>

## tj3Alloc

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1918 · prototype

```
DLLEXPORT void * tj3Alloc(size_t bytes)
```

Комментарий исходника

```
Allocate a byte buffer for use with TurboJPEG.  You should always use this
function to allocate the JPEG destination buffer(s) for the compression and
transform functions unless you are disabling automatic buffer (re)allocation
(by setting #TJPARAM_NOREALLOC.)

@param bytes the number of bytes to allocate

@return a pointer to a newly-allocated buffer with the specified number of
bytes.

@see tj3Free()
```

<a id="sym-2087426"></a>

## tj3LoadImage8

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1966 · prototype

```
DLLEXPORT unsigned char * tj3LoadImage8(tjhandle handle,const char * filename,int * width,int align,int * height,int * pixelFormat)
```

Комментарий исходника

```
Load an 8-bit-per-sample packed-pixel image from disk into memory.

@param handle handle to a TurboJPEG instance

@param filename name of a file containing a packed-pixel image in Windows
BMP or PBMPLUS (PPM/PGM) format.  Windows BMP files require 8-bit-per-sample
data precision.  If the data precision of the PBMPLUS file does not match
the target data precision, then upconverting or downconverting will be
performed.

@param width pointer to an integer variable that will receive the width (in
pixels) of the packed-pixel image

@param align row alignment (in samples) of the packed-pixel buffer to be
returned (must be a power of 2.)  Setting this parameter to n will cause all
rows in the buffer to be padded to the nearest multiple of n samples
(1 = unpadded.)

@param height pointer to an integer variable that will receive the height
(in pixels) of the packed-pixel image

@param pixelFormat pointer to an integer variable that specifies or will
receive the pixel format of the packed-pixel buffer.  The behavior of this
function will vary depending on the value of `*pixelFormat` passed to the
function:
- @ref TJPF_UNKNOWN : The packed-pixel buffer returned by this function will
use the most optimal pixel format for the file type, and `*pixelFormat` will
contain the ID of that pixel format upon successful return from this
function.
- @ref TJPF_GRAY : Only PGM files and 8-bit-per-pixel BMP files with a
grayscale colormap can be loaded.
- @ref TJPF_CMYK : The RGB or grayscale pixels stored in the file will be
converted using a quick & dirty algorithm that is suitable only for testing
purposes.  (Proper conversion between CMYK and other formats requires a
color management system.)
- Other @ref TJPF "pixel formats" : The packed-pixel buffer will use the
specified pixel format, and pixel format conversion will be performed if
necessary.

@return a pointer to a newly-allocated buffer containing the packed-pixel
image, converted to the chosen pixel format and with the chosen row
alignment, or NULL if an error occurred (see #tj3GetErrorStr().)  This
buffer should be freed using #tj3Free().
```

<a id="sym-2087427"></a>

## tj3LoadImage12

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1975 · prototype

```
DLLEXPORT short * tj3LoadImage12(tjhandle handle,const char * filename,int * width,int align,int * height,int * pixelFormat)
```

Комментарий исходника

```
Load a 12-bit-per-sample packed-pixel image from disk into memory.

\details \copydetails tj3LoadImage8()
```

<a id="sym-2087428"></a>

## tj3LoadImage16

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 1984 · prototype

```
DLLEXPORT unsigned short * tj3LoadImage16(tjhandle handle,const char * filename,int * width,int align,int * height,int * pixelFormat)
```

Комментарий исходника

```
Load a 16-bit-per-sample packed-pixel image from disk into memory.

\details \copydetails tj3LoadImage8()
```

<a id="sym-2087429"></a>

## tj3SaveImage8

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2021 · prototype

```
DLLEXPORT int tj3SaveImage8(tjhandle handle,const char * filename,const unsigned char * buffer,int width,int pitch,int height,int pixelFormat)
```

Комментарий исходника

```
Save an 8-bit-per-sample packed-pixel image from memory to disk.

@param handle handle to a TurboJPEG instance

@param filename name of a file to which to save the packed-pixel image.  The
image will be stored in Windows BMP or PBMPLUS (PPM/PGM) format, depending
on the file extension.  Windows BMP files require 8-bit-per-sample data
precision.

@param buffer pointer to a buffer containing a packed-pixel RGB, grayscale,
or CMYK image to be saved

@param width width (in pixels) of the packed-pixel image

@param pitch samples per row in the packed-pixel image.  Setting this
parameter to 0 is the equivalent of setting it to
<tt>width * #tjPixelSize[pixelFormat]</tt>.

@param height height (in pixels) of the packed-pixel image

@param pixelFormat pixel format of the packed-pixel image (see @ref TJPF
"Pixel formats".)  If this parameter is set to @ref TJPF_GRAY, then the
image will be stored in PGM or 8-bit-per-pixel (indexed color) BMP format.
Otherwise, the image will be stored in PPM or 24-bit-per-pixel BMP format.
If this parameter is set to @ref TJPF_CMYK, then the CMYK pixels will be
converted to RGB using a quick & dirty algorithm that is suitable only for
testing purposes.  (Proper conversion between CMYK and other formats
requires a color management system.)

@return 0 if successful, or -1 if an error occurred (see #tj3GetErrorStr().)
```

<a id="sym-2087430"></a>

## tj3SaveImage12

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2030 · prototype

```
DLLEXPORT int tj3SaveImage12(tjhandle handle,const char * filename,const short * buffer,int width,int pitch,int height,int pixelFormat)
```

Комментарий исходника

```
Save a 12-bit-per-sample packed-pixel image from memory to disk.

\details \copydetails tj3SaveImage8()
```

<a id="sym-2087431"></a>

## tj3SaveImage16

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2039 · prototype

```
DLLEXPORT int tj3SaveImage16(tjhandle handle,const char * filename,const unsigned short * buffer,int width,int pitch,int height,int pixelFormat)
```

Комментарий исходника

```
Save a 16-bit-per-sample packed-pixel image from memory to disk.

\details \copydetails tj3SaveImage8()
```

<a id="sym-2087432"></a>

## tj3Free

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2055 · prototype

```
DLLEXPORT void tj3Free(void * buffer)
```

Комментарий исходника

```
Free a byte buffer previously allocated by TurboJPEG.  You should always use
this function to free JPEG destination buffer(s) that were automatically
(re)allocated by the compression and transform functions or that were
manually allocated using #tj3Alloc().

@param buffer address of the buffer to free.  If the address is NULL, then
this function has no effect.

@see tj3Alloc()
```

<a id="sym-2087433"></a>

## tj3GetErrorStr

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2068 · prototype

```
DLLEXPORT char * tj3GetErrorStr(tjhandle handle)
```

Комментарий исходника

```
Returns a descriptive error message explaining why the last command failed.

@param handle handle to a TurboJPEG instance, or NULL if the error was
generated by a global function (but note that retrieving the error message
for a global function is thread-safe only on platforms that support
thread-local storage.)

@return a descriptive error message explaining why the last command failed.
```

<a id="sym-2087434"></a>

## tj3GetErrorCode

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2080 · prototype

```
DLLEXPORT int tj3GetErrorCode(tjhandle handle)
```

Комментарий исходника

```
Returns a code indicating the severity of the last error.  See
@ref TJERR "Error codes".

@param handle handle to a TurboJPEG instance

@return a code indicating the severity of the last error.  See
@ref TJERR "Error codes".
```

<a id="sym-2087435"></a>

## TJBUFSIZE

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2105 · prototype

```
DLLEXPORT unsigned long TJBUFSIZE(int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087436"></a>

## tjCompress

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2107 · prototype

```
DLLEXPORT int tjCompress(tjhandle handle,unsigned char * srcBuf,int width,int pitch,int height,int pixelSize,unsigned char * dstBuf,unsigned long * compressedSize,int jpegSubsamp,int jpegQual,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087437"></a>

## tjDecompress

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2112 · prototype

```
DLLEXPORT int tjDecompress(tjhandle handle,unsigned char * jpegBuf,unsigned long jpegSize,unsigned char * dstBuf,int width,int pitch,int height,int pixelSize,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087438"></a>

## tjDecompressHeader

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2117 · prototype

```
DLLEXPORT int tjDecompressHeader(tjhandle handle,unsigned char * jpegBuf,unsigned long jpegSize,int * width,int * height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087439"></a>

## tjDestroy

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2121 · prototype

```
DLLEXPORT int tjDestroy(tjhandle handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087440"></a>

## tjGetErrorStr

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2123 · prototype

```
DLLEXPORT char * tjGetErrorStr(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087441"></a>

## tjInitCompress

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2125 · prototype

```
DLLEXPORT tjhandle tjInitCompress(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087442"></a>

## tjInitDecompress

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2127 · prototype

```
DLLEXPORT tjhandle tjInitDecompress(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087443"></a>

## TJBUFSIZEYUV

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2133 · prototype

```
DLLEXPORT unsigned long TJBUFSIZEYUV(int width,int height,int jpegSubsamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087444"></a>

## tjDecompressHeader2

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2135 · prototype

```
DLLEXPORT int tjDecompressHeader2(tjhandle handle,unsigned char * jpegBuf,unsigned long jpegSize,int * width,int * height,int * jpegSubsamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087445"></a>

## tjDecompressToYUV

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2139 · prototype

```
DLLEXPORT int tjDecompressToYUV(tjhandle handle,unsigned char * jpegBuf,unsigned long jpegSize,unsigned char * dstBuf,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087446"></a>

## tjEncodeYUV

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2143 · prototype

```
DLLEXPORT int tjEncodeYUV(tjhandle handle,unsigned char * srcBuf,int width,int pitch,int height,int pixelSize,unsigned char * dstBuf,int subsamp,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087447"></a>

## tjAlloc

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2157 · prototype

```
DLLEXPORT unsigned char * tjAlloc(int bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087448"></a>

## tjBufSize

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2159 · prototype

```
DLLEXPORT unsigned long tjBufSize(int width,int height,int jpegSubsamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087449"></a>

## tjBufSizeYUV

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2161 · prototype

```
DLLEXPORT unsigned long tjBufSizeYUV(int width,int height,int subsamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087450"></a>

## tjCompress2

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2163 · prototype

```
DLLEXPORT int tjCompress2(tjhandle handle,const unsigned char * srcBuf,int width,int pitch,int height,int pixelFormat,unsigned char ** jpegBuf,unsigned long * jpegSize,int jpegSubsamp,int jpegQual,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087451"></a>

## tjDecompress2

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2168 · prototype

```
DLLEXPORT int tjDecompress2(tjhandle handle,const unsigned char * jpegBuf,unsigned long jpegSize,unsigned char * dstBuf,int width,int pitch,int height,int pixelFormat,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087452"></a>

## tjEncodeYUV2

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2173 · prototype

```
DLLEXPORT int tjEncodeYUV2(tjhandle handle,unsigned char * srcBuf,int width,int pitch,int height,int pixelFormat,unsigned char * dstBuf,int subsamp,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087453"></a>

## tjFree

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2177 · prototype

```
DLLEXPORT void tjFree(unsigned char * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087454"></a>

## tjGetScalingFactors

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2179 · prototype

```
DLLEXPORT tjscalingfactor * tjGetScalingFactors(int * numscalingfactors)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087455"></a>

## tjInitTransform

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2181 · prototype

```
DLLEXPORT tjhandle tjInitTransform(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087456"></a>

## tjTransform

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2183 · prototype

```
DLLEXPORT int tjTransform(tjhandle handle,const unsigned char * jpegBuf,unsigned long jpegSize,int n,unsigned char ** dstBufs,unsigned long * dstSizes,tjtransform * transforms,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087457"></a>

## tjBufSizeYUV2

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2195 · prototype

```
DLLEXPORT unsigned long tjBufSizeYUV2(int width,int align,int height,int subsamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087458"></a>

## tjCompressFromYUV

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2198 · prototype

```
DLLEXPORT int tjCompressFromYUV(tjhandle handle,const unsigned char * srcBuf,int width,int align,int height,int subsamp,unsigned char ** jpegBuf,unsigned long * jpegSize,int jpegQual,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087459"></a>

## tjCompressFromYUVPlanes

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2204 · prototype

```
DLLEXPORT int tjCompressFromYUVPlanes(tjhandle handle,const unsigned char ** srcPlanes,int width,const int * strides,int height,int subsamp,unsigned char ** jpegBuf,unsigned long * jpegSize,int jpegQual,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087460"></a>

## tjDecodeYUV

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2212 · prototype

```
DLLEXPORT int tjDecodeYUV(tjhandle handle,const unsigned char * srcBuf,int align,int subsamp,unsigned char * dstBuf,int width,int pitch,int height,int pixelFormat,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087461"></a>

## tjDecodeYUVPlanes

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2217 · prototype

```
DLLEXPORT int tjDecodeYUVPlanes(tjhandle handle,const unsigned char ** srcPlanes,const int * strides,int subsamp,unsigned char * dstBuf,int width,int pitch,int height,int pixelFormat,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087462"></a>

## tjDecompressHeader3

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2223 · prototype

```
DLLEXPORT int tjDecompressHeader3(tjhandle handle,const unsigned char * jpegBuf,unsigned long jpegSize,int * width,int * height,int * jpegSubsamp,int * jpegColorspace)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087463"></a>

## tjDecompressToYUV2

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2229 · prototype

```
DLLEXPORT int tjDecompressToYUV2(tjhandle handle,const unsigned char * jpegBuf,unsigned long jpegSize,unsigned char * dstBuf,int width,int align,int height,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087464"></a>

## tjDecompressToYUVPlanes

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2233 · prototype

```
DLLEXPORT int tjDecompressToYUVPlanes(tjhandle handle,const unsigned char * jpegBuf,unsigned long jpegSize,unsigned char ** dstPlanes,int width,int * strides,int height,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087465"></a>

## tjEncodeYUV3

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2239 · prototype

```
DLLEXPORT int tjEncodeYUV3(tjhandle handle,const unsigned char * srcBuf,int width,int pitch,int height,int pixelFormat,unsigned char * dstBuf,int align,int subsamp,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087466"></a>

## tjEncodeYUVPlanes

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2244 · prototype

```
DLLEXPORT int tjEncodeYUVPlanes(tjhandle handle,const unsigned char * srcBuf,int width,int pitch,int height,int pixelFormat,unsigned char ** dstPlanes,int * strides,int subsamp,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087467"></a>

## tjPlaneHeight

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2249 · prototype

```
DLLEXPORT int tjPlaneHeight(int componentID,int height,int subsamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087468"></a>

## tjPlaneSizeYUV

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2251 · prototype

```
DLLEXPORT unsigned long tjPlaneSizeYUV(int componentID,int width,int stride,int height,int subsamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087469"></a>

## tjPlaneWidth

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2254 · prototype

```
DLLEXPORT int tjPlaneWidth(int componentID,int width,int subsamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087470"></a>

## tjGetErrorCode

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2261 · prototype

```
DLLEXPORT int tjGetErrorCode(tjhandle handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087471"></a>

## tjGetErrorStr2

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2263 · prototype

```
DLLEXPORT char * tjGetErrorStr2(tjhandle handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087472"></a>

## tjLoadImage

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2265 · prototype

```
DLLEXPORT unsigned char * tjLoadImage(const char * filename,int * width,int align,int * height,int * pixelFormat,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087473"></a>

## tjSaveImage

Source/ThirdParty/libjpeg-turbo/3.0.0/include/turbojpeg.h, строка 2269 · prototype

```
DLLEXPORT int tjSaveImage(const char * filename,unsigned char * buffer,int width,int pitch,int height,int pixelFormat,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087474"></a>

## bmalloc_allocate

Source/ThirdParty/libpas/src/libpas/ue_include/bmalloc_heap_ue.h, строка 35 · prototype

```
PAS_API void * bmalloc_allocate(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087475"></a>

## bmalloc_try_allocate_with_alignment

Source/ThirdParty/libpas/src/libpas/ue_include/bmalloc_heap_ue.h, строка 37 · prototype

```
PAS_API void * bmalloc_try_allocate_with_alignment(size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087476"></a>

## bmalloc_allocate_with_alignment

Source/ThirdParty/libpas/src/libpas/ue_include/bmalloc_heap_ue.h, строка 39 · prototype

```
PAS_API void * bmalloc_allocate_with_alignment(size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087477"></a>

## bmalloc_try_reallocate_with_alignment

Source/ThirdParty/libpas/src/libpas/ue_include/bmalloc_heap_ue.h, строка 42 · prototype

```
PAS_API void * bmalloc_try_reallocate_with_alignment(void * old_ptr,size_t new_size,size_t alignment,pas_reallocate_free_mode free_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087478"></a>

## bmalloc_reallocate_with_alignment

Source/ThirdParty/libpas/src/libpas/ue_include/bmalloc_heap_ue.h, строка 45 · prototype

```
PAS_API void * bmalloc_reallocate_with_alignment(void * old_ptr,size_t new_size,size_t alignment,pas_reallocate_free_mode free_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087479"></a>

## bmalloc_deallocate

Source/ThirdParty/libpas/src/libpas/ue_include/bmalloc_heap_ue.h, строка 48 · prototype

```
PAS_API void bmalloc_deallocate(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087480"></a>

## bmalloc_get_allocation_size

Source/ThirdParty/libpas/src/libpas/ue_include/bmalloc_heap_ue.h, строка 50 · prototype

```
PAS_BAPI size_t bmalloc_get_allocation_size(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087481"></a>

## jit_heap_add_fresh_memory

Source/ThirdParty/libpas/src/libpas/ue_include/jit_heap_ue.h, строка 35 · prototype

```
PAS_API void jit_heap_add_fresh_memory(pas_range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087482"></a>

## jit_heap_try_allocate

Source/ThirdParty/libpas/src/libpas/ue_include/jit_heap_ue.h, строка 37 · prototype

```
PAS_API void * jit_heap_try_allocate(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087483"></a>

## jit_heap_deallocate

Source/ThirdParty/libpas/src/libpas/ue_include/jit_heap_ue.h, строка 38 · prototype

```
PAS_API void jit_heap_deallocate(void * object)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087484"></a>

## pas_all_heaps_lock_and_compute_total_non_utility_summary

Source/ThirdParty/libpas/src/libpas/ue_include/pas_all_heaps_ue.h, строка 36 · prototype

```
PAS_API pas_heap_summary pas_all_heaps_lock_and_compute_total_non_utility_summary(pas_lock_hold_mode heap_lock_hold_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087485"></a>

## pas_heap_summary_validate

Source/ThirdParty/libpas/src/libpas/ue_include/pas_heap_summary_ue.h, строка 52 · prototype

```
PAS_API void pas_heap_summary_validate(pas_heap_summary * summary)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087486"></a>

## pas_range_create

Source/ThirdParty/libpas/src/libpas/ue_include/pas_range_ue.h, строка 41 · function

```
pas_range pas_range_create(uintptr_t begin,uintptr_t end)
```

AST · строки 41–47

```
43 Объявляет — pas_range result;
44 Записывает в result.begin значение begin
45 Записывает в result.end значение end
46 Возвращает result
```

<a id="sym-2087487"></a>

## pas_range_create_empty

Source/ThirdParty/libpas/src/libpas/ue_include/pas_range_ue.h, строка 49 · function

```
pas_range pas_range_create_empty(void)
```

Возвращает результат pas_range_create с аргументами 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает pas_range_create(0, 0)
```

<a id="sym-2087488"></a>

## pas_scavenger_suspend

Source/ThirdParty/libpas/src/libpas/ue_include/pas_scavenger_ue.h, строка 35 · prototype

```
PAS_API void pas_scavenger_suspend(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087489"></a>

## pas_scavenger_resume

Source/ThirdParty/libpas/src/libpas/ue_include/pas_scavenger_ue.h, строка 36 · prototype

```
PAS_API void pas_scavenger_resume(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087490"></a>

## pas_scavenger_clear_local_tlcs

Source/ThirdParty/libpas/src/libpas/ue_include/pas_scavenger_ue.h, строка 38 · prototype

```
PAS_API void pas_scavenger_clear_local_tlcs(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087491"></a>

## pas_scavenger_do_everything_except_remote_tlcs

Source/ThirdParty/libpas/src/libpas/ue_include/pas_scavenger_ue.h, строка 39 · prototype

```
PAS_API void pas_scavenger_do_everything_except_remote_tlcs(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087492"></a>

## pas_scavenger_run_synchronously_now

Source/ThirdParty/libpas/src/libpas/ue_include/pas_scavenger_ue.h, строка 40 · prototype

```
PAS_API void pas_scavenger_run_synchronously_now(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087493"></a>

## pas_status_reporter_print_everything

Source/ThirdParty/libpas/src/libpas/ue_include/pas_status_reporter_ue.h, строка 33 · prototype

```
PAS_API void pas_status_reporter_print_everything(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087494"></a>

## pas_thread_local_cache_node_version

Source/ThirdParty/libpas/src/libpas/ue_include/pas_thread_local_cache_node_ue.h, строка 38 · prototype

```
PAS_API uint64_t pas_thread_local_cache_node_version(pas_thread_local_cache_node * node)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087495"></a>

## pas_set_assertion_failure_callback

Source/ThirdParty/libpas/src/libpas/ue_include/pas_utils_ue.h, строка 38 · prototype

```
PAS_API void pas_set_assertion_failure_callback(pas_assertion_failure_callback_t handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087496"></a>

## pas_set_panic_callback

Source/ThirdParty/libpas/src/libpas/ue_include/pas_utils_ue.h, строка 41 · prototype

```
PAS_API void pas_set_panic_callback(pas_panic_callback_t handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087497"></a>

## pas_set_oom_callback

Source/ThirdParty/libpas/src/libpas/ue_include/pas_utils_ue.h, строка 44 · prototype

```
PAS_API void pas_set_oom_callback(pas_oom_callback_t handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087498"></a>

## verse_heap_mark_bits_page_commit_controller_lock

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_mark_bits_page_commit_controller_ue.h, строка 34 · prototype

```
PAS_API void verse_heap_mark_bits_page_commit_controller_lock(void)
```

Комментарий исходника

```
Forces all mark bit pages to be committed and ensures that they cannot become decommitted.
```

<a id="sym-2087499"></a>

## verse_heap_mark_bits_page_commit_controller_unlock

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_mark_bits_page_commit_controller_ue.h, строка 37 · prototype

```
PAS_API void verse_heap_mark_bits_page_commit_controller_unlock(void)
```

Комментарий исходника

```
Relinquishes the requirement that mark bit pages are committed.
```

<a id="sym-2087500"></a>

## verse_heap_object_set_create

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_object_set_ue.h, строка 39 · prototype

```
PAS_API verse_heap_object_set * verse_heap_object_set_create(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087501"></a>

## verse_heap_object_set_start_iterate_before_handshake

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_object_set_ue.h, строка 41 · prototype

```
PAS_API void verse_heap_object_set_start_iterate_before_handshake(verse_heap_object_set * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087502"></a>

## verse_heap_object_set_start_iterate_after_handshake

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_object_set_ue.h, строка 42 · prototype

```
PAS_API size_t verse_heap_object_set_start_iterate_after_handshake(verse_heap_object_set * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087503"></a>

## verse_heap_object_set_iterate_range

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_object_set_ue.h, строка 43 · prototype

```
PAS_API void verse_heap_object_set_iterate_range(verse_heap_object_set * set,size_t begin,size_t end,verse_heap_iterate_filter filter,void (* callback)(void * object,void * arg),void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087504"></a>

## verse_heap_object_set_end_iterate

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_object_set_ue.h, строка 50 · prototype

```
PAS_API void verse_heap_object_set_end_iterate(verse_heap_object_set * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087505"></a>

## verse_heap_page_header_lock_client_data

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_page_header_ue.h, строка 36 · prototype

```
PAS_API void ** verse_heap_page_header_lock_client_data(verse_heap_page_header * header)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087506"></a>

## verse_heap_page_header_unlock_client_data

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_page_header_ue.h, строка 37 · prototype

```
PAS_API void verse_heap_page_header_unlock_client_data(verse_heap_page_header * header)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087507"></a>

## verse_heap_create

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_ue.h, строка 69 · prototype

```
PAS_API pas_heap * verse_heap_create(size_t min_align,size_t size,size_t alignment)
```

Комментарий исходника

```
Creates a heap with the requested minalign and optionally size and alignment.

Heaps cannot be destroyed.

If the min_align argument is smaller than VERSE_HEAP_MIN_ALIGN then the behavior is as if it was
VERSE_HEAP_MIN_ALIGN, but it must be at least 1.

If the size is 0, then:
- Alignment is ignored.
- This heap has no special virtual memory reservation; it just uses the global page cache.

If the size is not zero, then:
- Size must be at least VERSE_HEAP_CHUNK_SIZE.
- Alignment must be a power of 2 and at least 1.
- Size must be aligned to alignment.
- The heap uses a virtual memory reservation of that size and alignment.
```

<a id="sym-2087508"></a>

## verse_heap_did_become_ready_for_allocation

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_ue.h, строка 71 · prototype

```
PAS_API void verse_heap_did_become_ready_for_allocation(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087509"></a>

## verse_heap_get_base

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_ue.h, строка 73 · prototype

```
PAS_API void * verse_heap_get_base(pas_heap * heap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087510"></a>

## verse_heap_add_to_set

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_ue.h, строка 74 · prototype

```
PAS_API void verse_heap_add_to_set(pas_heap * heap,verse_heap_object_set * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087511"></a>

## verse_heap_try_allocate

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_ue.h, строка 81 · prototype

```
PAS_API void * verse_heap_try_allocate(pas_heap * heap,size_t size)
```

Комментарий исходника

```
This is meant to be called as the casual case of the Verse VM allocator. It can handle any size. Note that
this is a different algorithm from pas_try_allocate_common.

For fast case allocation, the Verse VM should maintain its own table of local allocators for the sizes and
heaps it wants to use.
```

<a id="sym-2087512"></a>

## verse_heap_allocate

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_ue.h, строка 82 · prototype

```
PAS_API void * verse_heap_allocate(pas_heap * heap,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087513"></a>

## verse_heap_try_allocate_with_alignment

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_ue.h, строка 85 · prototype

```
PAS_API void * verse_heap_try_allocate_with_alignment(pas_heap * heap,size_t size,size_t alignment)
```

Комментарий исходника

```
This is mean to be called as the fast case of aligned allocation.
```

<a id="sym-2087514"></a>

## verse_heap_allocate_with_alignment

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_ue.h, строка 86 · prototype

```
PAS_API void * verse_heap_allocate_with_alignment(pas_heap * heap,size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087515"></a>

## verse_heap_start_allocating_black_before_handshake

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_ue.h, строка 89 · prototype

```
PAS_API void verse_heap_start_allocating_black_before_handshake(void)
```

Комментарий исходника

```
Call this from one thread to start sweep and then do a handshake and then call the second function.
```

<a id="sym-2087516"></a>

## verse_heap_start_sweep_before_handshake

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_ue.h, строка 90 · prototype

```
PAS_API void verse_heap_start_sweep_before_handshake(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087517"></a>

## verse_heap_start_sweep_after_handshake

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_ue.h, строка 91 · prototype

```
PAS_API size_t verse_heap_start_sweep_after_handshake(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087518"></a>

## verse_heap_sweep_range

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_ue.h, строка 93 · prototype

```
PAS_API void verse_heap_sweep_range(size_t begin,size_t end)
```

Комментарий исходника

```
Use this to sweep in parallel (each thread calls this with a different range).
```

<a id="sym-2087519"></a>

## verse_heap_end_sweep

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_ue.h, строка 95 · prototype

```
PAS_API void verse_heap_end_sweep(void)
```

Комментарий исходника

```
Call this from one thread to end the sweep.
```

<a id="sym-2087520"></a>

## verse_heap_get_thread_local_cache_node

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_ue.h, строка 97 · prototype

```
PAS_API pas_thread_local_cache_node * verse_heap_get_thread_local_cache_node(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087521"></a>

## verse_heap_thread_local_cache_node_stop_local_allocators

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_ue.h, строка 98 · prototype

```
PAS_API void verse_heap_thread_local_cache_node_stop_local_allocators(pas_thread_local_cache_node * node,uint64_t expected_version)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087522"></a>

## verse_heap_find_allocated_object_start

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_ue.h, строка 101 · prototype

```
PAS_API uintptr_t verse_heap_find_allocated_object_start(uintptr_t inner_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087523"></a>

## verse_heap_get_allocation_size

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_ue.h, строка 102 · prototype

```
PAS_API size_t verse_heap_get_allocation_size(uintptr_t inner_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087524"></a>

## verse_heap_owns_address

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_ue.h, строка 104 · prototype

```
PAS_API bool verse_heap_owns_address(uintptr_t ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087525"></a>

## verse_heap_get_page_header

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_ue.h, строка 106 · prototype

```
PAS_API verse_heap_page_header * verse_heap_get_page_header(uintptr_t inner_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087526"></a>

## verse_heap_get_heap

Source/ThirdParty/libpas/src/libpas/ue_include/verse_heap_ue.h, строка 107 · prototype

```
PAS_API pas_heap * verse_heap_get_heap(uintptr_t inner_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087527"></a>

## verse_local_allocator_construct

Source/ThirdParty/libpas/src/libpas/ue_include/verse_local_allocator_ue.h, строка 44 · prototype

```
PAS_API void verse_local_allocator_construct(pas_local_allocator * allocator,pas_heap * heap,size_t object_size,size_t allocator_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087528"></a>

## verse_local_allocator_stop

Source/ThirdParty/libpas/src/libpas/ue_include/verse_local_allocator_ue.h, строка 45 · prototype

```
PAS_API void verse_local_allocator_stop(pas_local_allocator * allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087529"></a>

## verse_local_allocator_allocate

Source/ThirdParty/libpas/src/libpas/ue_include/verse_local_allocator_ue.h, строка 46 · prototype

```
PAS_API void * verse_local_allocator_allocate(pas_local_allocator * allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087530"></a>

## verse_local_allocator_try_allocate

Source/ThirdParty/libpas/src/libpas/ue_include/verse_local_allocator_ue.h, строка 47 · prototype

```
PAS_API void * verse_local_allocator_try_allocate(pas_local_allocator * allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087531"></a>

## xmpp_alloc

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 59 · prototype

```
void * xmpp_alloc(const xmpp_ctx_t * const ctx,const size_t size)
```

Комментарий исходника

```
convenience functions for accessing the context
```

<a id="sym-2087532"></a>

## xmpp_realloc

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 60 · prototype

```
void * xmpp_realloc(const xmpp_ctx_t * const ctx,void * p,const size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087533"></a>

## xmpp_strdup

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 62 · prototype

```
char * xmpp_strdup(const xmpp_ctx_t * const ctx,const char * const s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087534"></a>

## xmpp_log

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 64 · prototype

```
void xmpp_log(const xmpp_ctx_t * const ctx,const xmpp_log_level_t level,const char * const area,const char * const fmt,va_list ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087535"></a>

## xmpp_error

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 71 · prototype

```
void xmpp_error(const xmpp_ctx_t * const ctx,const char * const area,const char * const fmt,...)
```

Комментарий исходника

```
wrappers for xmpp_log at specific levels
```

<a id="sym-2087536"></a>

## xmpp_warn

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 75 · prototype

```
void xmpp_warn(const xmpp_ctx_t * const ctx,const char * const area,const char * const fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087537"></a>

## xmpp_info

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 79 · prototype

```
void xmpp_info(const xmpp_ctx_t * const ctx,const char * const area,const char * const fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087538"></a>

## xmpp_debug

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 83 · prototype

```
void xmpp_debug(const xmpp_ctx_t * const ctx,const char * const area,const char * const fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087539"></a>

## conn_disconnect

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 224 · prototype

```
void conn_disconnect(xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087540"></a>

## conn_disconnect_clean

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 225 · prototype

```
void conn_disconnect_clean(xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087541"></a>

## conn_established

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 226 · prototype

```
void conn_established(xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087542"></a>

## conn_open_stream

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 227 · prototype

```
void conn_open_stream(xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087543"></a>

## conn_tls_start

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 228 · prototype

```
int conn_tls_start(xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087544"></a>

## conn_prepare_reset

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 229 · prototype

```
void conn_prepare_reset(xmpp_conn_t * const conn,xmpp_open_handler handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087545"></a>

## conn_parser_reset

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 230 · prototype

```
void conn_parser_reset(xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087546"></a>

## handler_fire_stanza

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 256 · prototype

```
void handler_fire_stanza(xmpp_conn_t * const conn,xmpp_stanza_t * const stanza)
```

Комментарий исходника

```
handler management
```

<a id="sym-2087547"></a>

## handler_fire_timed

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 258 · prototype

```
uint64_t handler_fire_timed(xmpp_ctx_t * const ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087548"></a>

## handler_reset_timed

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 259 · prototype

```
void handler_reset_timed(xmpp_conn_t * conn,int user_only)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087549"></a>

## handler_add_timed

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 260 · prototype

```
void handler_add_timed(xmpp_conn_t * const conn,xmpp_timed_handler handler,const unsigned long period,void * const userdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087550"></a>

## handler_add_id

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 264 · prototype

```
void handler_add_id(xmpp_conn_t * const conn,xmpp_handler handler,const char * const id,void * const userdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087551"></a>

## handler_add

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 268 · prototype

```
void handler_add(xmpp_conn_t * const conn,xmpp_handler handler,const char * const ns,const char * const name,const char * const type,void * const userdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087552"></a>

## handler_system_delete_all

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 274 · prototype

```
void handler_system_delete_all(xmpp_conn_t * conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087553"></a>

## disconnect_mem_error

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 277 · prototype

```
void disconnect_mem_error(xmpp_conn_t * const conn)
```

Комментарий исходника

```
utility functions
```

<a id="sym-2087554"></a>

## auth_handle_open

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 280 · prototype

```
void auth_handle_open(xmpp_conn_t * const conn)
```

Комментарий исходника

```
auth functions
```

<a id="sym-2087555"></a>

## auth_handle_component_open

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 281 · prototype

```
void auth_handle_component_open(xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087556"></a>

## auth_handle_open_raw

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 282 · prototype

```
void auth_handle_open_raw(xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087557"></a>

## auth_handle_open_stub

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/common.h, строка 283 · prototype

```
void auth_handle_open_stub(xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087558"></a>

## hash_new

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/hash.h, строка 24 · prototype

```
hash_t * hash_new(xmpp_ctx_t * const ctx,const int size,hash_free_func free_func)
```

Комментарий исходника

```
allocate and initialize a new hash table
```

<a id="sym-2087559"></a>

## hash_clone

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/hash.h, строка 28 · prototype

```
hash_t * hash_clone(hash_t * const table)
```

Комментарий исходника

```
allocate a new reference to an existing hash table
```

<a id="sym-2087560"></a>

## hash_release

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/hash.h, строка 31 · prototype

```
void hash_release(hash_t * const table)
```

Комментарий исходника

```
release a hash table when no longer needed
```

<a id="sym-2087561"></a>

## hash_add

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/hash.h, строка 37 · prototype

```
int hash_add(hash_t * table,const char * const key,void * data)
```

Комментарий исходника

```
add a key, value pair to a hash table.
 each key can appear only once; the value of any
 identical key will be replaced
```

<a id="sym-2087562"></a>

## hash_get

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/hash.h, строка 40 · prototype

```
void * hash_get(hash_t * table,const char * key)
```

Комментарий исходника

```
look up a key in a hash table
```

<a id="sym-2087563"></a>

## hash_drop

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/hash.h, строка 43 · prototype

```
int hash_drop(hash_t * table,const char * key)
```

Комментарий исходника

```
delete a key from a hash table
```

<a id="sym-2087564"></a>

## hash_num_keys

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/hash.h, строка 46 · prototype

```
int hash_num_keys(hash_t * table)
```

Комментарий исходника

```
return the number of keys in a hash
```

<a id="sym-2087565"></a>

## hash_iter_new

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/hash.h, строка 52 · prototype

```
hash_iterator_t * hash_iter_new(hash_t * table)
```

Комментарий исходника

```
allocate and initialize a new iterator
```

<a id="sym-2087566"></a>

## hash_iter_release

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/hash.h, строка 55 · prototype

```
void hash_iter_release(hash_iterator_t * iter)
```

Комментарий исходника

```
release an iterator that is no longer needed
```

<a id="sym-2087567"></a>

## hash_iter_next

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/hash.h, строка 59 · prototype

```
const char * hash_iter_next(hash_iterator_t * iter)
```

Комментарий исходника

```
return the next hash table key from the iterator.
the returned key should not be freed
```

<a id="sym-2087568"></a>

## MD5Init

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/md5.h, строка 23 · prototype

```
void MD5Init(struct MD5Context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087569"></a>

## MD5Update

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/md5.h, строка 24 · prototype

```
void MD5Update(struct MD5Context * context,unsigned char const * buf,uint32_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087570"></a>

## MD5Final

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/md5.h, строка 26 · prototype

```
void MD5Final(unsigned char digest[16],struct MD5Context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087571"></a>

## parser_new

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/parser.h, строка 31 · prototype

```
parser_t * parser_new(xmpp_ctx_t * ctx,parser_start_callback startcb,parser_end_callback endcb,parser_stanza_callback stanzacb,void * userdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087572"></a>

## parser_free

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/parser.h, строка 36 · prototype

```
void parser_free(parser_t * parser)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087573"></a>

## parser_attr_name

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/parser.h, строка 37 · prototype

```
char * parser_attr_name(xmpp_ctx_t * ctx,char * nsname)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087574"></a>

## parser_reset

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/parser.h, строка 38 · prototype

```
int parser_reset(parser_t * parser,int depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087575"></a>

## parser_feed

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/parser.h, строка 39 · prototype

```
int parser_feed(parser_t * parser,char * chunk,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087576"></a>

## xmpp_rand_new

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/rand.h, строка 30 · prototype

```
xmpp_rand_t * xmpp_rand_new(xmpp_ctx_t * ctx)
```

Комментарий исходника

```
Create new xmpp_rand_t object.

 @param ctx A Strophe context object

 @ingroup Random
```

<a id="sym-2087577"></a>

## xmpp_rand_free

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/rand.h, строка 37 · prototype

```
void xmpp_rand_free(xmpp_ctx_t * ctx,xmpp_rand_t * rand)
```

Комментарий исходника

```
Destroy an xmpp_rand_t object.

 @param ctx A Strophe context object

 @ingroup Random
```

<a id="sym-2087578"></a>

## xmpp_rand

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/rand.h, строка 44 · prototype

```
int xmpp_rand(xmpp_rand_t * rand)
```

Комментарий исходника

```
Generate random integer.
 Analogue of rand(3).

 @ingroup Random
```

<a id="sym-2087579"></a>

## xmpp_rand_bytes

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/rand.h, строка 51 · prototype

```
void xmpp_rand_bytes(xmpp_rand_t * rand,unsigned char * output,size_t len)
```

Комментарий исходника

```
Generate random bytes.
 Generates len bytes and stores them to the output buffer.

 @ingroup Random
```

<a id="sym-2087580"></a>

## xmpp_rand_nonce

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/rand.h, строка 63 · prototype

```
void xmpp_rand_nonce(xmpp_rand_t * rand,char * output,size_t len)
```

Комментарий исходника

```
Generate a nonce that is printable randomized string.
 This function doesn't allocate memory and doesn't fail.

 @param output A buffer where a NULL-terminated string will be placed.
               The string will contain len-1 printable symbols.
 @param len Number of bytes reserved for the output string, including
            end of line '\0'.

 @ingroup Random
```

<a id="sym-2087581"></a>

## resolver_srv_lookup_buf

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/resolver.h, строка 48 · prototype

```
int resolver_srv_lookup_buf(xmpp_ctx_t * ctx,const unsigned char * buf,size_t len,resolver_srv_rr_t ** srv_rr_list)
```

Комментарий исходника

```
Perform lookup for RFC1035 message format.
 This function allocates all elements.

 @param ctx a Strophe context object
 @param buf message in RFC1035 format
 @param len length of the message
 @param srv_rr_list is the result

 @return XMPP_DOMAIN_FOUND on success or XMPP_DOMAIN_NOT_FOUND on fail
```

<a id="sym-2087582"></a>

## resolver_srv_lookup

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/resolver.h, строка 60 · prototype

```
int resolver_srv_lookup(xmpp_ctx_t * ctx,const char * service,const char * proto,const char * domain,resolver_srv_rr_t ** srv_rr_list)
```

Комментарий исходника

```
Resolve SRV record.

 @param ctx a Strophe context object
 @param service service of the SRV record
 @param proto protocol of the SRV record
 @param domain resolving domain
 @param srv_rr_list is the result

 @return XMPP_DOMAIN_FOUND on success or XMPP_DOMAIN_NOT_FOUND on fail
```

<a id="sym-2087583"></a>

## resolver_srv_free

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/resolver.h, строка 69 · prototype

```
void resolver_srv_free(xmpp_ctx_t * ctx,resolver_srv_rr_t * srv_rr_list)
```

Комментарий исходника

```
Release a list returned by resolver_srv_lookup() or
 resolver_srv_lookup_buf().

 @param ctx a Strophe context object
 @param srv_rr_list a list allocated by lookup functions
```

<a id="sym-2087584"></a>

## sasl_plain

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/sasl.h, строка 23 · prototype

```
char * sasl_plain(xmpp_ctx_t * ctx,const char * authid,const char * password)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087585"></a>

## sasl_digest_md5

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/sasl.h, строка 24 · prototype

```
char * sasl_digest_md5(xmpp_ctx_t * ctx,const char * challenge,const char * jid,const char * password)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087586"></a>

## sasl_scram_sha1

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/sasl.h, строка 26 · prototype

```
char * sasl_scram_sha1(xmpp_ctx_t * ctx,const char * challenge,const char * first_bare,const char * jid,const char * password)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087587"></a>

## SCRAM_SHA1_ClientKey

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/scram.h, строка 24 · prototype

```
void SCRAM_SHA1_ClientKey(const uint8_t * password,size_t len,const uint8_t * salt,size_t salt_len,uint32_t i,uint8_t * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087588"></a>

## SCRAM_SHA1_ClientSignature

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/scram.h, строка 28 · prototype

```
void SCRAM_SHA1_ClientSignature(const uint8_t * ClientKey,const uint8_t * AuthMessage,size_t len,uint8_t * sign)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087589"></a>

## SCRAM_SHA1_ClientProof

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/scram.h, строка 32 · prototype

```
void SCRAM_SHA1_ClientProof(const uint8_t * ClientKey,const uint8_t * ClientSignature,uint8_t * proof)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087590"></a>

## crypto_SHA1_Init

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/sha1.h, строка 26 · prototype

```
void crypto_SHA1_Init(SHA1_CTX * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087591"></a>

## crypto_SHA1_Update

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/sha1.h, строка 27 · prototype

```
void crypto_SHA1_Update(SHA1_CTX * context,const uint8_t * data,const size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087592"></a>

## crypto_SHA1_Final

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/sha1.h, строка 29 · prototype

```
void crypto_SHA1_Final(SHA1_CTX * context,uint8_t * digest)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087593"></a>

## crypto_SHA1

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/sha1.h, строка 30 · prototype

```
void crypto_SHA1(const uint8_t * data,size_t len,uint8_t * digest)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087594"></a>

## xmpp_snprintf

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/snprintf.h, строка 25 · prototype

```
int xmpp_snprintf(char * str,size_t count,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087595"></a>

## xmpp_vsnprintf

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/snprintf.h, строка 31 · prototype

```
int xmpp_vsnprintf(char * str,size_t count,const char * fmt,va_list arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087596"></a>

## sockets_ready

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/sock.h, строка 35 · prototype

```
int sockets_ready(fd_set * read_set,fd_set * write_set)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087597"></a>

## sock_initialize

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/sock.h, строка 38 · prototype

```
void sock_initialize(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087598"></a>

## sock_shutdown

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/sock.h, строка 39 · prototype

```
void sock_shutdown(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087599"></a>

## sock_error

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/sock.h, строка 41 · prototype

```
int sock_error(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087600"></a>

## sock_connect

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/sock.h, строка 43 · prototype

```
sock_t sock_connect(const char * const host,const unsigned short port)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087601"></a>

## sock_close

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/sock.h, строка 44 · prototype

```
int sock_close(const sock_t sock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087602"></a>

## sock_set_blocking

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/sock.h, строка 46 · prototype

```
int sock_set_blocking(const sock_t sock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087603"></a>

## sock_set_nonblocking

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/sock.h, строка 47 · prototype

```
int sock_set_nonblocking(const sock_t sock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087604"></a>

## sock_read

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/sock.h, строка 48 · prototype

```
int sock_read(const sock_t sock,void * const buff,const size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087605"></a>

## sock_write

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/sock.h, строка 49 · prototype

```
int sock_write(const sock_t sock,const void * const buff,const size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087606"></a>

## sock_is_recoverable

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/sock.h, строка 50 · prototype

```
int sock_is_recoverable(const int error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087607"></a>

## sock_connect_error

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/sock.h, строка 52 · prototype

```
int sock_connect_error(const sock_t sock)
```

Комментарий исходника

```
checks for an error after connect, return 0 if connect successful
```

<a id="sym-2087608"></a>

## sock_set_keepalive

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/sock.h, строка 53 · prototype

```
int sock_set_keepalive(const sock_t sock,int timeout,int interval)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087609"></a>

## tls_initialize

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/tls.h, строка 24 · prototype

```
void tls_initialize(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087610"></a>

## tls_shutdown

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/tls.h, строка 25 · prototype

```
void tls_shutdown(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087611"></a>

## tls_new

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/tls.h, строка 27 · prototype

```
tls_t * tls_new(xmpp_conn_t * conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087612"></a>

## tls_free

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/tls.h, строка 28 · prototype

```
void tls_free(tls_t * tls)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087613"></a>

## tls_set_credentials

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/tls.h, строка 30 · prototype

```
int tls_set_credentials(tls_t * tls,const char * cafilename)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087614"></a>

## tls_set_hostname

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/tls.h, строка 32 · prototype

```
int tls_set_hostname(tls_t * tls,const char * hostname)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087615"></a>

## tls_start

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/tls.h, строка 35 · prototype

```
int tls_start(tls_t * tls)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087616"></a>

## tls_stop

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/tls.h, строка 36 · prototype

```
int tls_stop(tls_t * tls)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087617"></a>

## tls_error

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/tls.h, строка 38 · prototype

```
int tls_error(tls_t * tls)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087618"></a>

## tls_pending

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/tls.h, строка 40 · prototype

```
int tls_pending(tls_t * tls)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087619"></a>

## tls_read

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/tls.h, строка 41 · prototype

```
int tls_read(tls_t * tls,void * const buff,const size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087620"></a>

## tls_write

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/tls.h, строка 42 · prototype

```
int tls_write(tls_t * tls,const void * const buff,const size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087621"></a>

## tls_clear_pending_write

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/tls.h, строка 44 · prototype

```
int tls_clear_pending_write(tls_t * tls)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087622"></a>

## tls_is_recoverable

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/tls.h, строка 45 · prototype

```
int tls_is_recoverable(int error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087623"></a>

## xmpp_strtok_r

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/util.h, строка 25 · prototype

```
char * xmpp_strtok_r(char * s,const char * delim,char ** saveptr)
```

Комментарий исходника

```
string functions
```

<a id="sym-2087624"></a>

## time_stamp

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/util.h, строка 28 · prototype

```
uint64_t time_stamp(void)
```

Комментарий исходника

```
timing functions
```

<a id="sym-2087625"></a>

## time_elapsed

Source/ThirdParty/libstrophe/libstrophe-0.9.3/src/util.h, строка 29 · prototype

```
uint64_t time_elapsed(uint64_t t1,uint64_t t2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087626"></a>

## xmpp_initialize

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 104 · prototype

```
void xmpp_initialize(void)
```

Комментарий исходника

```
initialization and shutdown
```

<a id="sym-2087627"></a>

## xmpp_shutdown

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 105 · prototype

```
void xmpp_shutdown(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087628"></a>

## xmpp_version_check

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 108 · prototype

```
int xmpp_version_check(int major,int minor)
```

Комментарий исходника

```
version
```

<a id="sym-2087629"></a>

## xmpp_ctx_new

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 121 · prototype

```
xmpp_ctx_t * xmpp_ctx_new(const xmpp_mem_t * const mem,const xmpp_log_t * const log)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087630"></a>

## xmpp_ctx_free

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 123 · prototype

```
void xmpp_ctx_free(xmpp_ctx_t * const ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087631"></a>

## xmpp_free

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 127 · prototype

```
void xmpp_free(const xmpp_ctx_t * const ctx,void * p)
```

Комментарий исходника

```
free some blocks returned by other APIs, for example the
buffer you get from xmpp_stanza_to_text
```

<a id="sym-2087632"></a>

## xmpp_get_default_logger

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 160 · prototype

```
xmpp_log_t * xmpp_get_default_logger(xmpp_log_level_t level)
```

Комментарий исходника

```
return a default logger filtering at a given level
```

<a id="sym-2087633"></a>

## xmpp_send_error

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 228 · prototype

```
void xmpp_send_error(xmpp_conn_t * const conn,xmpp_error_type_t const type,char * const text)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087634"></a>

## xmpp_conn_new

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 229 · prototype

```
xmpp_conn_t * xmpp_conn_new(xmpp_ctx_t * const ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087635"></a>

## xmpp_conn_clone

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 230 · prototype

```
xmpp_conn_t * xmpp_conn_clone(xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087636"></a>

## xmpp_conn_release

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 231 · prototype

```
int xmpp_conn_release(xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087637"></a>

## xmpp_conn_get_flags

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 233 · prototype

```
long xmpp_conn_get_flags(const xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087638"></a>

## xmpp_conn_set_flags

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 234 · prototype

```
int xmpp_conn_set_flags(xmpp_conn_t * const conn,long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087639"></a>

## xmpp_conn_get_jid

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 235 · prototype

```
const char * xmpp_conn_get_jid(const xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087640"></a>

## xmpp_conn_get_bound_jid

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 236 · prototype

```
const char * xmpp_conn_get_bound_jid(const xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087641"></a>

## xmpp_conn_set_jid

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 237 · prototype

```
void xmpp_conn_set_jid(xmpp_conn_t * const conn,const char * const jid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087642"></a>

## xmpp_conn_get_pass

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 238 · prototype

```
const char * xmpp_conn_get_pass(const xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087643"></a>

## xmpp_conn_set_pass

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 239 · prototype

```
void xmpp_conn_set_pass(xmpp_conn_t * const conn,const char * const pass)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087644"></a>

## xmpp_conn_get_context

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 240 · prototype

```
xmpp_ctx_t * xmpp_conn_get_context(xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087645"></a>

## xmpp_conn_disable_tls

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 241 · prototype

```
void xmpp_conn_disable_tls(xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087646"></a>

## xmpp_conn_is_secured

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 242 · prototype

```
int xmpp_conn_is_secured(xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087647"></a>

## xmpp_conn_set_keepalive

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 243 · prototype

```
void xmpp_conn_set_keepalive(xmpp_conn_t * const conn,int timeout,int interval)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087648"></a>

## xmpp_conn_is_connecting

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 244 · prototype

```
int xmpp_conn_is_connecting(xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087649"></a>

## xmpp_conn_is_connected

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 245 · prototype

```
int xmpp_conn_is_connected(xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087650"></a>

## xmpp_conn_is_disconnected

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 246 · prototype

```
int xmpp_conn_is_disconnected(xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087651"></a>

## xmpp_connect_client

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 248 · prototype

```
int xmpp_connect_client(xmpp_conn_t * const conn,const char * const altdomain,unsigned short altport,xmpp_conn_handler callback,void * const userdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087652"></a>

## xmpp_connect_component

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 254 · prototype

```
int xmpp_connect_component(xmpp_conn_t * const conn,const char * const server,unsigned short port,xmpp_conn_handler callback,void * const userdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087653"></a>

## xmpp_connect_raw

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 258 · prototype

```
int xmpp_connect_raw(xmpp_conn_t * const conn,const char * const altdomain,unsigned short altport,xmpp_conn_handler callback,void * const userdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087654"></a>

## xmpp_conn_open_stream_default

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 263 · prototype

```
int xmpp_conn_open_stream_default(xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087655"></a>

## xmpp_conn_open_stream

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 264 · prototype

```
int xmpp_conn_open_stream(xmpp_conn_t * const conn,char ** attributes,size_t attributes_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087656"></a>

## xmpp_conn_tls_start

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 266 · prototype

```
int xmpp_conn_tls_start(xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087657"></a>

## xmpp_disconnect

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 268 · prototype

```
void xmpp_disconnect(xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087658"></a>

## xmpp_send

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 270 · prototype

```
void xmpp_send(xmpp_conn_t * const conn,xmpp_stanza_t * const stanza)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087659"></a>

## xmpp_send_raw_string

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 273 · prototype

```
void xmpp_send_raw_string(xmpp_conn_t * const conn,const char * const fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087660"></a>

## xmpp_send_raw

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 275 · prototype

```
void xmpp_send_raw(xmpp_conn_t * const conn,const char * const data,const size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087661"></a>

## xmpp_conn_set_extsock_handlers

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 291 · prototype

```
void xmpp_conn_set_extsock_handlers(xmpp_conn_t * const conn,const xmpp_conn_extsock_t * const handlers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087662"></a>

## xmpp_extsock_connect_client

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 292 · prototype

```
int xmpp_extsock_connect_client(xmpp_conn_t * const conn,xmpp_conn_handler callbask,void * const userdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087663"></a>

## xmpp_extsock_connected

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 293 · prototype

```
void xmpp_extsock_connected(xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087664"></a>

## xmpp_extsock_connection_error

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 294 · prototype

```
void xmpp_extsock_connection_error(xmpp_conn_t * const conn,const char * const reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087665"></a>

## xmpp_extsock_receive

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 295 · prototype

```
void xmpp_extsock_receive(xmpp_conn_t * const conn,const char * const data,const size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087666"></a>

## xmpp_extsock_parser_reset

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 296 · prototype

```
void xmpp_extsock_parser_reset(xmpp_conn_t * const conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087667"></a>

## xmpp_timed_handler_add

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 304 · prototype

```
void xmpp_timed_handler_add(xmpp_conn_t * const conn,xmpp_timed_handler handler,const unsigned long period,void * const userdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087668"></a>

## xmpp_timed_handler_delete

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 308 · prototype

```
void xmpp_timed_handler_delete(xmpp_conn_t * const conn,xmpp_timed_handler handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087669"></a>

## xmpp_handler_add

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 317 · prototype

```
void xmpp_handler_add(xmpp_conn_t * const conn,xmpp_handler handler,const char * const ns,const char * const name,const char * const type,void * const userdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087670"></a>

## xmpp_handler_delete

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 323 · prototype

```
void xmpp_handler_delete(xmpp_conn_t * const conn,xmpp_handler handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087671"></a>

## xmpp_id_handler_add

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 326 · prototype

```
void xmpp_id_handler_add(xmpp_conn_t * const conn,xmpp_handler handler,const char * const id,void * const userdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087672"></a>

## xmpp_id_handler_delete

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 330 · prototype

```
void xmpp_id_handler_delete(xmpp_conn_t * const conn,xmpp_handler handler,const char * const id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087673"></a>

## xmpp_stanza_new

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 341 · prototype

```
xmpp_stanza_t * xmpp_stanza_new(xmpp_ctx_t * ctx)
```

Комментарий исходника

```
allocate and initialize a blank stanza
```

<a id="sym-2087674"></a>

## xmpp_stanza_clone

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 344 · prototype

```
xmpp_stanza_t * xmpp_stanza_clone(xmpp_stanza_t * const stanza)
```

Комментарий исходника

```
clone a stanza
```

<a id="sym-2087675"></a>

## xmpp_stanza_copy

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 347 · prototype

```
xmpp_stanza_t * xmpp_stanza_copy(const xmpp_stanza_t * const stanza)
```

Комментарий исходника

```
copies a stanza and all children
```

<a id="sym-2087676"></a>

## xmpp_stanza_release

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 350 · prototype

```
int xmpp_stanza_release(xmpp_stanza_t * const stanza)
```

Комментарий исходника

```
free a stanza object and it's contents
```

<a id="sym-2087677"></a>

## xmpp_stanza_get_context

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 353 · prototype

```
xmpp_ctx_t * xmpp_stanza_get_context(const xmpp_stanza_t * const stanza)
```

Комментарий исходника

```
get context from stanza object
```

<a id="sym-2087678"></a>

## xmpp_stanza_is_text

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 355 · prototype

```
int xmpp_stanza_is_text(xmpp_stanza_t * const stanza)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087679"></a>

## xmpp_stanza_is_tag

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 356 · prototype

```
int xmpp_stanza_is_tag(xmpp_stanza_t * const stanza)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087680"></a>

## xmpp_stanza_to_text

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 359 · prototype

```
int xmpp_stanza_to_text(xmpp_stanza_t * stanza,char ** const buf,size_t * const buflen)
```

Комментарий исходника

```
marshall a stanza into text for transmission or display
```

<a id="sym-2087681"></a>

## xmpp_stanza_get_children

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 362 · prototype

```
xmpp_stanza_t * xmpp_stanza_get_children(xmpp_stanza_t * const stanza)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087682"></a>

## xmpp_stanza_get_child_by_name

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 363 · prototype

```
xmpp_stanza_t * xmpp_stanza_get_child_by_name(xmpp_stanza_t * const stanza,const char * const name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087683"></a>

## xmpp_stanza_get_child_by_ns

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 365 · prototype

```
xmpp_stanza_t * xmpp_stanza_get_child_by_ns(xmpp_stanza_t * const stanza,const char * const ns)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087684"></a>

## xmpp_stanza_get_next

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 367 · prototype

```
xmpp_stanza_t * xmpp_stanza_get_next(xmpp_stanza_t * const stanza)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087685"></a>

## xmpp_stanza_add_child

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 368 · prototype

```
int xmpp_stanza_add_child(xmpp_stanza_t * stanza,xmpp_stanza_t * child)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087686"></a>

## xmpp_stanza_get_attribute

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 370 · prototype

```
const char * xmpp_stanza_get_attribute(xmpp_stanza_t * const stanza,const char * const name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087687"></a>

## xmpp_stanza_get_attribute_count

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 372 · prototype

```
int xmpp_stanza_get_attribute_count(xmpp_stanza_t * const stanza)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087688"></a>

## xmpp_stanza_get_attributes

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 373 · prototype

```
int xmpp_stanza_get_attributes(xmpp_stanza_t * const stanza,const char ** attr,int attrlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087689"></a>

## xmpp_stanza_get_text

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 377 · prototype

```
char * xmpp_stanza_get_text(xmpp_stanza_t * const stanza)
```

Комментарий исходника

```
concatenate all child text nodes.  this function
returns a string that must be freed by the caller
```

<a id="sym-2087690"></a>

## xmpp_stanza_get_text_ptr

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 378 · prototype

```
const char * xmpp_stanza_get_text_ptr(xmpp_stanza_t * const stanza)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087691"></a>

## xmpp_stanza_get_name

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 379 · prototype

```
const char * xmpp_stanza_get_name(xmpp_stanza_t * const stanza)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087692"></a>

## xmpp_stanza_set_attribute

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 381 · prototype

```
int xmpp_stanza_set_attribute(xmpp_stanza_t * const stanza,const char * const key,const char * const value)
```

Комментарий исходника

```
set_attribute adds/replaces attributes
```

<a id="sym-2087693"></a>

## xmpp_stanza_set_name

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 384 · prototype

```
int xmpp_stanza_set_name(xmpp_stanza_t * stanza,const char * const name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087694"></a>

## xmpp_stanza_set_text

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 386 · prototype

```
int xmpp_stanza_set_text(xmpp_stanza_t * stanza,const char * const text)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087695"></a>

## xmpp_stanza_set_text_with_size

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 388 · prototype

```
int xmpp_stanza_set_text_with_size(xmpp_stanza_t * stanza,const char * const text,const size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087696"></a>

## xmpp_stanza_del_attribute

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 391 · prototype

```
int xmpp_stanza_del_attribute(xmpp_stanza_t * const stanza,const char * const name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087697"></a>

## xmpp_stanza_get_ns

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 395 · prototype

```
const char * xmpp_stanza_get_ns(xmpp_stanza_t * const stanza)
```

Комментарий исходника

```
common stanza helpers
```

<a id="sym-2087698"></a>

## xmpp_stanza_get_type

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 396 · prototype

```
const char * xmpp_stanza_get_type(xmpp_stanza_t * const stanza)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087699"></a>

## xmpp_stanza_get_id

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 397 · prototype

```
const char * xmpp_stanza_get_id(xmpp_stanza_t * const stanza)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087700"></a>

## xmpp_stanza_get_to

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 398 · prototype

```
const char * xmpp_stanza_get_to(xmpp_stanza_t * const stanza)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087701"></a>

## xmpp_stanza_get_from

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 399 · prototype

```
const char * xmpp_stanza_get_from(xmpp_stanza_t * const stanza)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087702"></a>

## xmpp_stanza_set_ns

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 400 · prototype

```
int xmpp_stanza_set_ns(xmpp_stanza_t * const stanza,const char * const ns)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087703"></a>

## xmpp_stanza_set_id

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 401 · prototype

```
int xmpp_stanza_set_id(xmpp_stanza_t * const stanza,const char * const id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087704"></a>

## xmpp_stanza_set_type

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 402 · prototype

```
int xmpp_stanza_set_type(xmpp_stanza_t * const stanza,const char * const type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087705"></a>

## xmpp_stanza_set_to

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 403 · prototype

```
int xmpp_stanza_set_to(xmpp_stanza_t * const stanza,const char * const to)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087706"></a>

## xmpp_stanza_set_from

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 404 · prototype

```
int xmpp_stanza_set_from(xmpp_stanza_t * const stanza,const char * const from)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087707"></a>

## xmpp_stanza_reply

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 407 · prototype

```
xmpp_stanza_t * xmpp_stanza_reply(xmpp_stanza_t * const stanza)
```

Комментарий исходника

```
allocate and initialize a stanza in reply to another
```

<a id="sym-2087708"></a>

## xmpp_message_new

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 410 · prototype

```
xmpp_stanza_t * xmpp_message_new(xmpp_ctx_t * ctx,const char * const type,const char * const to,const char * const id)
```

Комментарий исходника

```
stanza subclasses
```

<a id="sym-2087709"></a>

## xmpp_message_get_body

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 412 · prototype

```
char * xmpp_message_get_body(xmpp_stanza_t * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087710"></a>

## xmpp_message_set_body

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 413 · prototype

```
int xmpp_message_set_body(xmpp_stanza_t * msg,const char * const text)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087711"></a>

## xmpp_iq_new

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 415 · prototype

```
xmpp_stanza_t * xmpp_iq_new(xmpp_ctx_t * ctx,const char * const type,const char * const id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087712"></a>

## xmpp_presence_new

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 417 · prototype

```
xmpp_stanza_t * xmpp_presence_new(xmpp_ctx_t * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087713"></a>

## xmpp_error_new

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 418 · prototype

```
xmpp_stanza_t * xmpp_error_new(xmpp_ctx_t * ctx,xmpp_error_type_t const type,const char * const text)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087714"></a>

## xmpp_jid_new

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 424 · prototype

```
char * xmpp_jid_new(xmpp_ctx_t * ctx,const char * node,const char * domain,const char * resource)
```

Комментарий исходника

```
these return new strings that must be xmpp_free()'d
```

<a id="sym-2087715"></a>

## xmpp_jid_bare

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 427 · prototype

```
char * xmpp_jid_bare(xmpp_ctx_t * ctx,const char * jid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087716"></a>

## xmpp_jid_node

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 428 · prototype

```
char * xmpp_jid_node(xmpp_ctx_t * ctx,const char * jid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087717"></a>

## xmpp_jid_domain

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 429 · prototype

```
char * xmpp_jid_domain(xmpp_ctx_t * ctx,const char * jid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087718"></a>

## xmpp_jid_resource

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 430 · prototype

```
char * xmpp_jid_resource(xmpp_ctx_t * ctx,const char * jid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087719"></a>

## xmpp_run_once

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 434 · prototype

```
void xmpp_run_once(xmpp_ctx_t * ctx,const unsigned long timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087720"></a>

## xmpp_run

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 435 · prototype

```
void xmpp_run(xmpp_ctx_t * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087721"></a>

## xmpp_stop

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 436 · prototype

```
void xmpp_stop(xmpp_ctx_t * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087722"></a>

## xmpp_ctx_set_timeout

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 437 · prototype

```
void xmpp_ctx_set_timeout(xmpp_ctx_t * const ctx,const unsigned long timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087723"></a>

## xmpp_uuid_gen

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 441 · prototype

```
char * xmpp_uuid_gen(xmpp_ctx_t * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087724"></a>

## xmpp_sha1

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 452 · prototype

```
char * xmpp_sha1(xmpp_ctx_t * ctx,const unsigned char * data,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087725"></a>

## xmpp_sha1_digest

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 453 · prototype

```
void xmpp_sha1_digest(const unsigned char * data,size_t len,unsigned char * digest)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087726"></a>

## xmpp_sha1_new

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 456 · prototype

```
xmpp_sha1_t * xmpp_sha1_new(xmpp_ctx_t * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087727"></a>

## xmpp_sha1_free

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 457 · prototype

```
void xmpp_sha1_free(xmpp_sha1_t * sha1)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087728"></a>

## xmpp_sha1_update

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 458 · prototype

```
void xmpp_sha1_update(xmpp_sha1_t * sha1,const unsigned char * data,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087729"></a>

## xmpp_sha1_final

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 459 · prototype

```
void xmpp_sha1_final(xmpp_sha1_t * sha1)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087730"></a>

## xmpp_sha1_to_string

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 460 · prototype

```
char * xmpp_sha1_to_string(xmpp_sha1_t * sha1,char * s,size_t slen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087731"></a>

## xmpp_sha1_to_string_alloc

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 461 · prototype

```
char * xmpp_sha1_to_string_alloc(xmpp_sha1_t * sha1)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087732"></a>

## xmpp_sha1_to_digest

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 462 · prototype

```
void xmpp_sha1_to_digest(xmpp_sha1_t * sha1,unsigned char * digest)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087733"></a>

## xmpp_base64_encode

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 466 · prototype

```
char * xmpp_base64_encode(xmpp_ctx_t * ctx,const unsigned char * data,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087734"></a>

## xmpp_base64_decode_str

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 467 · prototype

```
char * xmpp_base64_decode_str(xmpp_ctx_t * ctx,const char * base64,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087735"></a>

## xmpp_base64_decode_bin

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophe.h, строка 468 · prototype

```
void xmpp_base64_decode_bin(xmpp_ctx_t * ctx,const char * base64,size_t len,unsigned char ** out,size_t * outlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087736"></a>

## XMPP::Context::Context

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 29 · prototype

```
XMPP::Context::Context()
```

Реализация для этой записи пока не установлена.

<a id="sym-2087737"></a>

## XMPP::Context::~Context

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 30 · prototype

```
XMPP::Context::~Context()
```

Реализация для этой записи пока не установлена.

<a id="sym-2087738"></a>

## XMPP::Context::alloc

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 32 · prototype

```
void * XMPP::Context::alloc(const size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087739"></a>

## XMPP::Context::realloc

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 33 · prototype

```
void * XMPP::Context::realloc(void * p,const size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087740"></a>

## XMPP::Context::free

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 34 · prototype

```
void XMPP::Context::free(void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087741"></a>

## XMPP::Context::log

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 35 · prototype

```
void XMPP::Context::log(const xmpp_log_level_t level,const char * const area,const char * const msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087742"></a>

## XMPP::Context::getContext

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 39 · prototype

```
xmpp_ctx_t * XMPP::Context::getContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-2087743"></a>

## XMPP::Context::callAlloc

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 42 · prototype

```
void * XMPP::Context::callAlloc(const size_t size,void * const userdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087744"></a>

## XMPP::Context::callRealloc

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 43 · prototype

```
void * XMPP::Context::callRealloc(void * p,const size_t size,void * const userdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087745"></a>

## XMPP::Context::callFree

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 45 · prototype

```
void XMPP::Context::callFree(void * p,void * const userdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087746"></a>

## XMPP::Context::callLog

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 46 · prototype

```
void XMPP::Context::callLog(void * const userdata,const xmpp_log_level_t level,const char * const area,const char * const msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087747"></a>

## XMPP::Stanza::operator new

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 57 · prototype

```
void * XMPP::Stanza::operator new(size_t size,Context * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087748"></a>

## XMPP::Stanza::operator delete

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 58 · prototype

```
void XMPP::Stanza::operator delete(void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087749"></a>

## XMPP::Stanza::Stanza

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 59 · prototype

```
XMPP::Stanza::Stanza(Context * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087750"></a>

## XMPP::Stanza::~Stanza

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 60 · prototype

```
XMPP::Stanza::~Stanza()
```

Реализация для этой записи пока не установлена.

<a id="sym-2087751"></a>

## XMPP::Stanza::create

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 63 · prototype

```
Stanza * XMPP::Stanza::create(Context * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087752"></a>

## XMPP::Stanza::release

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 64 · prototype

```
void XMPP::Stanza::release()
```

Реализация для этой записи пока не установлена.

<a id="sym-2087753"></a>

## XMPP::Stanza::clone

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 65 · prototype

```
Stanza * XMPP::Stanza::clone()
```

Реализация для этой записи пока не установлена.

<a id="sym-2087754"></a>

## XMPP::Stanza::copy

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 66 · prototype

```
Stanza * XMPP::Stanza::copy()
```

Реализация для этой записи пока не установлена.

<a id="sym-2087755"></a>

## XMPP::Stanza::toText

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 68 · prototype

```
int XMPP::Stanza::toText(const char ** const buf,size_t * const buflen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087756"></a>

## XMPP::Stanza::getChildren

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 69 · prototype

```
Stanza * XMPP::Stanza::getChildren()
```

Реализация для этой записи пока не установлена.

<a id="sym-2087757"></a>

## XMPP::Stanza::getChildByName

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 70 · prototype

```
Stanza * XMPP::Stanza::getChildByName(const char * const name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087758"></a>

## XMPP::Stanza::getNext

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 71 · prototype

```
Stanza * XMPP::Stanza::getNext()
```

Реализация для этой записи пока не установлена.

<a id="sym-2087759"></a>

## XMPP::Stanza::getAttribute

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 72 · prototype

```
char * XMPP::Stanza::getAttribute(const char * const name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087760"></a>

## XMPP::Stanza::getNamespace

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 73 · prototype

```
char * XMPP::Stanza::getNamespace()
```

Реализация для этой записи пока не установлена.

<a id="sym-2087761"></a>

## XMPP::Stanza::getText

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 74 · prototype

```
char * XMPP::Stanza::getText()
```

Реализация для этой записи пока не установлена.

<a id="sym-2087762"></a>

## XMPP::Stanza::getName

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 75 · prototype

```
char * XMPP::Stanza::getName()
```

Реализация для этой записи пока не установлена.

<a id="sym-2087763"></a>

## XMPP::Stanza::addChild

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 76 · prototype

```
void XMPP::Stanza::addChild(Stanza * child)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087764"></a>

## XMPP::Stanza::setNamespace

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 77 · prototype

```
void XMPP::Stanza::setNamespace(const char * const ns)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087765"></a>

## XMPP::Stanza::setAttribute

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 78 · prototype

```
void XMPP::Stanza::setAttribute(const char * const key,const char * const value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087766"></a>

## XMPP::Stanza::setName

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 79 · prototype

```
void XMPP::Stanza::setName(const char * const name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087767"></a>

## XMPP::Stanza::setText

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 80 · prototype

```
void XMPP::Stanza::setText(const char * const text)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087768"></a>

## XMPP::Stanza::setText

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 81 · prototype

```
void XMPP::Stanza::setText(const char * const text,const size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087769"></a>

## XMPP::Stanza::getType

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 82 · prototype

```
char * XMPP::Stanza::getType()
```

Реализация для этой записи пока не установлена.

<a id="sym-2087770"></a>

## XMPP::Stanza::getId

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 83 · prototype

```
char * XMPP::Stanza::getId()
```

Реализация для этой записи пока не установлена.

<a id="sym-2087771"></a>

## XMPP::Stanza::getTo

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 84 · prototype

```
char * XMPP::Stanza::getTo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2087772"></a>

## XMPP::Stanza::getFrom

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 85 · prototype

```
char * XMPP::Stanza::getFrom()
```

Реализация для этой записи пока не установлена.

<a id="sym-2087773"></a>

## XMPP::Stanza::setType

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 86 · prototype

```
void XMPP::Stanza::setType(const char * const type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087774"></a>

## XMPP::Stanza::setId

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 87 · prototype

```
void XMPP::Stanza::setId(const char * const id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087775"></a>

## XMPP::Stanza::setTo

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 88 · prototype

```
void XMPP::Stanza::setTo(const char * const to)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087776"></a>

## XMPP::Stanza::setFrom

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 89 · prototype

```
void XMPP::Stanza::setFrom(const char * const from)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087777"></a>

## XMPP::Connection::operator new

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 97 · prototype

```
void * XMPP::Connection::operator new(size_t size,Context * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087778"></a>

## XMPP::Connection::Connection

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 98 · prototype

```
XMPP::Connection::Connection(Context * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087779"></a>

## XMPP::Connection::create

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 101 · prototype

```
Connection * XMPP::Connection::create(Context * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087780"></a>

## XMPP::Connection::~Connection

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 102 · prototype

```
XMPP::Connection::~Connection()
```

Реализация для этой записи пока не установлена.

<a id="sym-2087781"></a>

## XMPP::Connection::clone

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 103 · prototype

```
Connection * XMPP::Connection::clone()
```

Реализация для этой записи пока не установлена.

<a id="sym-2087782"></a>

## XMPP::Connection::operator delete

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 104 · prototype

```
void XMPP::Connection::operator delete(void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087783"></a>

## XMPP::Connection::getJID

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 106 · prototype

```
const char * XMPP::Connection::getJID()
```

Реализация для этой записи пока не установлена.

<a id="sym-2087784"></a>

## XMPP::Connection::setJID

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 107 · prototype

```
void XMPP::Connection::setJID(const char * const jid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087785"></a>

## XMPP::Connection::getPass

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 108 · prototype

```
const char * XMPP::Connection::getPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-2087786"></a>

## XMPP::Connection::setPass

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 109 · prototype

```
void XMPP::Connection::setPass(const char * const pass)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087787"></a>

## XMPP::Connection::connectClient

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 110 · prototype

```
bool XMPP::Connection::connectClient(const char * const domain,xmpp_conn_handler callback,void * const userdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087788"></a>

## XMPP::Connection::disconnect

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 113 · prototype

```
void XMPP::Connection::disconnect()
```

Реализация для этой записи пока не установлена.

<a id="sym-2087789"></a>

## XMPP::Connection::send

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 114 · prototype

```
void XMPP::Connection::send(Stanza * stanza)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087790"></a>

## XMPP::Connection::addTimedHandler

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 116 · prototype

```
void XMPP::Connection::addTimedHandler(xmpp_timed_handler handler,const unsigned long perdio,void * const userdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087791"></a>

## XMPP::Connection::deleteTimedHandler

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 119 · prototype

```
void XMPP::Connection::deleteTimedHandler(xmpp_timed_handler handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087792"></a>

## XMPP::Connection::addHandler

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 120 · prototype

```
void XMPP::Connection::addHandler(xmpp_handler handler,const char * const ns,const char * const name,const char * const type,void * const userdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087793"></a>

## XMPP::Connection::deleteHandler

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 125 · prototype

```
void XMPP::Connection::deleteHandler(xmpp_handler handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087794"></a>

## XMPP::Connection::addIdHandler

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 126 · prototype

```
void XMPP::Connection::addIdHandler(xmpp_handler handler,const char * const id,void * const userdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087795"></a>

## XMPP::Connection::deleteIdHandler

Source/ThirdParty/libstrophe/libstrophe-0.9.3/strophepp.h, строка 129 · prototype

```
void XMPP::Connection::deleteIdHandler(xmpp_handler handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087796"></a>

## test_hex_to_bin

Source/ThirdParty/libstrophe/libstrophe-0.9.3/tests/test.h, строка 66 · prototype

```
void test_hex_to_bin(const char * hex,uint8_t * bin,size_t * bin_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087797"></a>

## test_bin_to_hex

Source/ThirdParty/libstrophe/libstrophe-0.9.3/tests/test.h, строка 67 · prototype

```
const char * test_bin_to_hex(const uint8_t * bin,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087798"></a>

## vpx_codec_vp8_cx

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vp8cx.h, строка 45 · prototype

```
vpx_codec_iface_t * vpx_codec_vp8_cx(void)
```

Комментарий исходника

```
!\brief The interface to the VP8 encoder.
```

<a id="sym-2087799"></a>

## vpx_codec_vp9_cx

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vp8cx.h, строка 62 · prototype

```
vpx_codec_iface_t * vpx_codec_vp9_cx(void)
```

Комментарий исходника

```
!\brief The interface to the VP9 encoder.
```

<a id="sym-2087800"></a>

## vpx_codec_vp8_dx

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vp8dx.h, строка 44 · prototype

```
vpx_codec_iface_t * vpx_codec_vp8_dx(void)
```

Комментарий исходника

```
!\brief The interface to the VP8 decoder.
```

<a id="sym-2087801"></a>

## vpx_codec_vp9_dx

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vp8dx.h, строка 61 · prototype

```
vpx_codec_iface_t * vpx_codec_vp9_dx(void)
```

Комментарий исходника

```
!\brief The interface to the VP9 decoder.
```

<a id="sym-2087802"></a>

## vpx_codec_vp8_cx

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vp8cx.h, строка 45 · prototype

```
vpx_codec_iface_t * vpx_codec_vp8_cx(void)
```

Комментарий исходника

```
!\brief The interface to the VP8 encoder.
```

<a id="sym-2087803"></a>

## vpx_codec_vp9_cx

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vp8cx.h, строка 62 · prototype

```
vpx_codec_iface_t * vpx_codec_vp9_cx(void)
```

Комментарий исходника

```
!\brief The interface to the VP9 encoder.
```

<a id="sym-2087804"></a>

## vpx_codec_vp8_dx

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vp8dx.h, строка 44 · prototype

```
vpx_codec_iface_t * vpx_codec_vp8_dx(void)
```

Комментарий исходника

```
!\brief The interface to the VP8 decoder.
```

<a id="sym-2087805"></a>

## vpx_codec_vp9_dx

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vp8dx.h, строка 61 · prototype

```
vpx_codec_iface_t * vpx_codec_vp9_dx(void)
```

Комментарий исходника

```
!\brief The interface to the VP9 decoder.
```

<a id="sym-2087806"></a>

## vpx_codec_version

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_codec.h, строка 245 · prototype

```
int vpx_codec_version(void)
```

Комментарий исходника

```
!\brief Return the version information (as an integer)

Returns a packed encoding of the library version number. This will only
include
the major.minor.patch component of the version number. Note that this encoded
value should be accessed through the macros provided, as the encoding may
change
in the future.
```

<a id="sym-2087807"></a>

## vpx_codec_version_str

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_codec.h, строка 271 · prototype

```
const char * vpx_codec_version_str(void)
```

Комментарий исходника

```
!\brief Return the version information (as a string)

Returns a printable string containing the full library version number. This
may
contain additional text following the three digit version number, as to
indicate
release candidates, prerelease versions, etc.
```

<a id="sym-2087808"></a>

## vpx_codec_version_extra_str

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_codec.h, строка 280 · prototype

```
const char * vpx_codec_version_extra_str(void)
```

Комментарий исходника

```
!\brief Return the version information (as a string)

Returns a printable "extra string". This is the component of the string
returned
by vpx_codec_version_str() following the three digit version number.
```

<a id="sym-2087809"></a>

## vpx_codec_build_config

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_codec.h, строка 288 · prototype

```
const char * vpx_codec_build_config(void)
```

Комментарий исходника

```
!\brief Return the build configuration

Returns a printable string containing an encoded version of the build
configuration. This may be useful to vpx support.
```

<a id="sym-2087810"></a>

## vpx_codec_iface_name

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_codec.h, строка 297 · prototype

```
const char * vpx_codec_iface_name(vpx_codec_iface_t * iface)
```

Комментарий исходника

```
!\brief Return the name for a given interface

Returns a human readable string for name of the given codec interface.

\param[in]    iface     Interface pointer
```

<a id="sym-2087811"></a>

## vpx_codec_err_to_string

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_codec.h, строка 309 · prototype

```
const char * vpx_codec_err_to_string(vpx_codec_err_t err)
```

Комментарий исходника

```
!\brief Convert error number to printable string

Returns a human readable string for the last error returned by the
algorithm. The returned error will be one line and will not contain
any newline characters.


\param[in]    err     Error number.
```

<a id="sym-2087812"></a>

## vpx_codec_error

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_codec.h, строка 321 · prototype

```
const char * vpx_codec_error(const vpx_codec_ctx_t * ctx)
```

Комментарий исходника

```
!\brief Retrieve error synopsis for codec context

Returns a human readable string for the last error returned by the
algorithm. The returned error will be one line and will not contain
any newline characters.


\param[in]    ctx     Pointer to this instance's context.
```

<a id="sym-2087813"></a>

## vpx_codec_error_detail

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_codec.h, строка 335 · prototype

```
const char * vpx_codec_error_detail(const vpx_codec_ctx_t * ctx)
```

Комментарий исходника

```
!\brief Retrieve detailed error information for codec context

Returns a human readable string providing detailed information about
the last error. The returned string is only valid until the next
vpx_codec_* function call (except vpx_codec_error and
vpx_codec_error_detail) on the codec context.

\param[in]    ctx     Pointer to this instance's context.

\retval NULL
    No detailed information is available.
```

<a id="sym-2087814"></a>

## vpx_codec_destroy

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_codec.h, строка 356 · prototype

```
vpx_codec_err_t vpx_codec_destroy(vpx_codec_ctx_t * ctx)
```

Комментарий исходника

```
!\brief Destroy a codec instance

Destroys a codec context, freeing any associated memory buffers.

\param[in] ctx   Pointer to this instance's context

\retval #VPX_CODEC_OK
    The codec instance has been destroyed.
\retval #VPX_CODEC_INVALID_PARAM
    ctx is a null pointer.
\retval #VPX_CODEC_ERROR
    Codec context not initialized.
```

<a id="sym-2087815"></a>

## vpx_codec_get_caps

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_codec.h, строка 365 · prototype

```
vpx_codec_caps_t vpx_codec_get_caps(vpx_codec_iface_t * iface)
```

Комментарий исходника

```
!\brief Get the capabilities of an algorithm.

Retrieves the capabilities bitfield from the algorithm's interface.

\param[in] iface   Pointer to the algorithm interface
```

<a id="sym-2087816"></a>

## vpx_codec_control_

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_codec.h, строка 391 · prototype

```
vpx_codec_err_t vpx_codec_control_(vpx_codec_ctx_t * ctx,int ctrl_id,...)
```

Комментарий исходника

```
!\brief Control algorithm

This function is used to exchange algorithm specific data with the codec
instance. This can be used to implement features specific to a particular
algorithm.

This wrapper function dispatches the request to the helper function
associated with the given ctrl_id. It tries to call this function
transparently, but will return #VPX_CODEC_ERROR if the request could not
be dispatched.

Note that this function should not be used directly. Call the
#vpx_codec_control wrapper macro instead.

\param[in]     ctx              Pointer to this instance's context
\param[in]     ctrl_id          Algorithm specific control identifier

\retval #VPX_CODEC_OK
    The control request was processed.
\retval #VPX_CODEC_ERROR
    The control request was not processed.
\retval #VPX_CODEC_INVALID_PARAM
    The data was not valid.
```

<a id="sym-2087817"></a>

## vpx_codec_dec_init_ver

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_decoder.h, строка 134 · prototype

```
vpx_codec_err_t vpx_codec_dec_init_ver(vpx_codec_ctx_t * ctx,vpx_codec_iface_t * iface,const vpx_codec_dec_cfg_t * cfg,vpx_codec_flags_t flags,int ver)
```

Комментарий исходника

```
!\brief Initialize a decoder instance

Initializes a decoder context using the given interface. Applications
should call the vpx_codec_dec_init convenience macro instead of this
function directly, to ensure that the ABI version number parameter
is properly initialized.

If the library was configured with --disable-multithread, this call
is not thread safe and should be guarded with a lock if being used
in a multithreaded context.

\param[in]    ctx     Pointer to this instance's context.
\param[in]    iface   Pointer to the algorithm interface to use.
\param[in]    cfg     Configuration to use, if known. May be NULL.
\param[in]    flags   Bitfield of VPX_CODEC_USE_* flags
\param[in]    ver     ABI version number. Must be set to
                      VPX_DECODER_ABI_VERSION
\retval #VPX_CODEC_OK
    The decoder algorithm has been initialized.
\retval #VPX_CODEC_MEM_ERROR
    Memory allocation failed.
```

<a id="sym-2087818"></a>

## vpx_codec_peek_stream_info

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_decoder.h, строка 163 · prototype

```
vpx_codec_err_t vpx_codec_peek_stream_info(vpx_codec_iface_t * iface,const uint8_t * data,unsigned int data_sz,vpx_codec_stream_info_t * si)
```

Комментарий исходника

```
!\brief Parse stream info from a buffer

Performs high level parsing of the bitstream. Construction of a decoder
context is not necessary. Can be used to determine if the bitstream is
of the proper format, and to extract information from the stream.

\param[in]      iface   Pointer to the algorithm interface
\param[in]      data    Pointer to a block of data to parse
\param[in]      data_sz Size of the data buffer
\param[in,out]  si      Pointer to stream info to update. The size member
                        \ref MUST be properly initialized, but \ref MAY be
                        clobbered by the algorithm. This parameter \ref MAY
                        be NULL.

\retval #VPX_CODEC_OK
    Bitstream is parsable and stream information updated
```

<a id="sym-2087819"></a>

## vpx_codec_get_stream_info

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_decoder.h, строка 181 · prototype

```
vpx_codec_err_t vpx_codec_get_stream_info(vpx_codec_ctx_t * ctx,vpx_codec_stream_info_t * si)
```

Комментарий исходника

```
!\brief Return information about the current stream.

Returns information about the stream that has been parsed during decoding.

\param[in]      ctx     Pointer to this instance's context
\param[in,out]  si      Pointer to stream info to update. The size member
                        \ref MUST be properly initialized, but \ref MAY be
                        clobbered by the algorithm. This parameter \ref MAY
                        be NULL.

\retval #VPX_CODEC_OK
    Bitstream is parsable and stream information updated
```

<a id="sym-2087820"></a>

## vpx_codec_decode

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_decoder.h, строка 214 · prototype

```
vpx_codec_err_t vpx_codec_decode(vpx_codec_ctx_t * ctx,const uint8_t * data,unsigned int data_sz,void * user_priv,long deadline)
```

Комментарий исходника

```
!\brief Decode data

Processes a buffer of coded data. If the processing results in a new
decoded frame becoming available, put_slice and put_frame callbacks may be
invoked, as appropriate. Encoded data \ref MUST be passed in DTS (decode
time stamp) order. Frames produced will always be in PTS (presentation
time stamp) order.
If the decoder is configured with VPX_CODEC_USE_INPUT_FRAGMENTS enabled,
data and data_sz can contain a fragment of the encoded frame. Fragment
\#n must contain at least partition \#n, but can also contain subsequent
partitions (\#n+1 - \#n+i), and if so, fragments \#n+1, .., \#n+i must
be empty. When no more data is available, this function should be called
with NULL as data and 0 as data_sz. The memory passed to this function
must be available until the frame has been decoded.

\param[in] ctx          Pointer to this instance's context
\param[in] data         Pointer to this block of new coded data. If
                        NULL, the put_frame callback is invoked for
                        the previously decoded frame.
\param[in] data_sz      Size of the coded data, in bytes.
\param[in] user_priv    Application specific data to associate with
                        this frame.
\param[in] deadline     Soft deadline the decoder should attempt to meet,
                        in us. Set to zero for unlimited.

\return Returns #VPX_CODEC_OK if the coded data was processed completely
        and future pictures can be decoded without error. Otherwise,
        see the descriptions of the other error codes in ::vpx_codec_err_t
        for recoverability capabilities.
```

<a id="sym-2087821"></a>

## vpx_codec_get_frame

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_decoder.h, строка 234 · prototype

```
vpx_image_t * vpx_codec_get_frame(vpx_codec_ctx_t * ctx,vpx_codec_iter_t * iter)
```

Комментарий исходника

```
!\brief Decoded frames iterator

Iterates over a list of the frames available for display. The iterator
storage should be initialized to NULL to start the iteration. Iteration is
complete when this function returns NULL.

The list of available frames becomes valid upon completion of the
vpx_codec_decode call, and remains valid until the next call to
vpx_codec_decode.

\param[in]     ctx      Pointer to this instance's context
\param[in,out] iter     Iterator storage, initialized to NULL

\return Returns a pointer to an image, if one is ready for display. Frames
        produced will always be in PTS (presentation time stamp) order.
```

<a id="sym-2087822"></a>

## vpx_codec_register_put_frame_cb

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_decoder.h, строка 269 · prototype

```
vpx_codec_err_t vpx_codec_register_put_frame_cb(vpx_codec_ctx_t * ctx,vpx_codec_put_frame_cb_fn_t cb,void * user_priv)
```

Комментарий исходника

```
!\brief Register for notification of frame completion.

Registers a given function to be called when a decoded frame is
available.

\param[in] ctx          Pointer to this instance's context
\param[in] cb           Pointer to the callback function
\param[in] user_priv    User's private data

\retval #VPX_CODEC_OK
    Callback successfully registered.
\retval #VPX_CODEC_ERROR
    Decoder context not initialized.
\retval #VPX_CODEC_INCAPABLE
    Algorithm not capable of posting frame completion.
```

<a id="sym-2087823"></a>

## vpx_codec_register_put_slice_cb

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_decoder.h, строка 310 · prototype

```
vpx_codec_err_t vpx_codec_register_put_slice_cb(vpx_codec_ctx_t * ctx,vpx_codec_put_slice_cb_fn_t cb,void * user_priv)
```

Комментарий исходника

```
!\brief Register for notification of slice completion.

Registers a given function to be called when a decoded slice is
available.

\param[in] ctx          Pointer to this instance's context
\param[in] cb           Pointer to the callback function
\param[in] user_priv    User's private data

\retval #VPX_CODEC_OK
    Callback successfully registered.
\retval #VPX_CODEC_ERROR
    Decoder context not initialized.
\retval #VPX_CODEC_INCAPABLE
    Algorithm not capable of posting slice completion.
```

<a id="sym-2087824"></a>

## vpx_codec_set_frame_buffer_functions

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_decoder.h, строка 355 · prototype

```
vpx_codec_err_t vpx_codec_set_frame_buffer_functions(vpx_codec_ctx_t * ctx,vpx_get_frame_buffer_cb_fn_t cb_get,vpx_release_frame_buffer_cb_fn_t cb_release,void * cb_priv)
```

Комментарий исходника

```
!\brief Pass in external frame buffers for the decoder to use.

Registers functions to be called when libvpx needs a frame buffer
to decode the current frame and a function to be called when libvpx does
not internally reference the frame buffer. This set function must
be called before the first call to decode or libvpx will assume the
default behavior of allocating frame buffers internally.

\param[in] ctx          Pointer to this instance's context
\param[in] cb_get       Pointer to the get callback function
\param[in] cb_release   Pointer to the release callback function
\param[in] cb_priv      Callback's private data

\retval #VPX_CODEC_OK
    External frame buffers will be used by libvpx.
\retval #VPX_CODEC_INVALID_PARAM
    One or more of the callbacks were NULL.
\retval #VPX_CODEC_ERROR
    Decoder context not initialized.
\retval #VPX_CODEC_INCAPABLE
    Algorithm not capable of using external frame buffers.

\note
When decoding VP9, the application may be required to pass in at least
#VP9_MAXIMUM_REF_BUFFERS + #VPX_MAXIMUM_WORK_BUFFERS external frame
buffers.
```

<a id="sym-2087825"></a>

## vpx_codec_enc_init_ver

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_encoder.h, строка 885 · prototype

```
vpx_codec_err_t vpx_codec_enc_init_ver(vpx_codec_ctx_t * ctx,vpx_codec_iface_t * iface,const vpx_codec_enc_cfg_t * cfg,vpx_codec_flags_t flags,int ver)
```

Комментарий исходника

```
!\brief Initialize an encoder instance

Initializes an encoder context using the given interface. Applications
should call the vpx_codec_enc_init convenience macro instead of this
function directly, to ensure that the ABI version number parameter
is properly initialized.

If the library was configured with --disable-multithread, this call
is not thread safe and should be guarded with a lock if being used
in a multithreaded context.

If vpx_codec_enc_init_ver() fails, it is not necessary to call
vpx_codec_destroy() on the encoder context.

\param[in]    ctx     Pointer to this instance's context.
\param[in]    iface   Pointer to the algorithm interface to use.
\param[in]    cfg     Configuration to use, if known. May be NULL.
\param[in]    flags   Bitfield of VPX_CODEC_USE_* flags
\param[in]    ver     ABI version number. Must be set to
                      VPX_ENCODER_ABI_VERSION
\retval #VPX_CODEC_OK
    The decoder algorithm initialized.
\retval #VPX_CODEC_MEM_ERROR
    Memory allocation failed.
```

<a id="sym-2087826"></a>

## vpx_codec_enc_init_multi_ver

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_encoder.h, строка 917 · prototype

```
vpx_codec_err_t vpx_codec_enc_init_multi_ver(vpx_codec_ctx_t * ctx,vpx_codec_iface_t * iface,vpx_codec_enc_cfg_t * cfg,int num_enc,vpx_codec_flags_t flags,vpx_rational_t * dsf,int ver)
```

Комментарий исходника

```
!\brief Initialize multi-encoder instance

Initializes multi-encoder context using the given interface.
Applications should call the vpx_codec_enc_init_multi convenience macro
instead of this function directly, to ensure that the ABI version number
parameter is properly initialized.

\param[in]    ctx     Pointer to this instance's context.
\param[in]    iface   Pointer to the algorithm interface to use.
\param[in]    cfg     Configuration to use, if known. May be NULL.
\param[in]    num_enc Total number of encoders.
\param[in]    flags   Bitfield of VPX_CODEC_USE_* flags
\param[in]    dsf     Pointer to down-sampling factors.
\param[in]    ver     ABI version number. Must be set to
                      VPX_ENCODER_ABI_VERSION
\retval #VPX_CODEC_OK
    The encoder algorithm has been initialized.
\retval #VPX_CODEC_MEM_ERROR
    Memory allocation failed.
```

<a id="sym-2087827"></a>

## vpx_codec_enc_config_default

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_encoder.h, строка 948 · prototype

```
vpx_codec_err_t vpx_codec_enc_config_default(vpx_codec_iface_t * iface,vpx_codec_enc_cfg_t * cfg,unsigned int usage)
```

Комментарий исходника

```
!\brief Get a default configuration

Initializes a encoder configuration structure with default values. Supports
the notion of "usages" so that an algorithm may offer different default
settings depending on the user's intended goal. This function \ref SHOULD
be called by all applications to initialize the configuration structure
before specializing the configuration with application specific values.

\param[in]    iface     Pointer to the algorithm interface to use.
\param[out]   cfg       Configuration buffer to populate.
\param[in]    usage     Must be set to 0.

\retval #VPX_CODEC_OK
    The configuration was populated.
\retval #VPX_CODEC_INCAPABLE
    Interface is not an encoder interface.
\retval #VPX_CODEC_INVALID_PARAM
    A parameter was NULL, or the usage value was not recognized.
```

<a id="sym-2087828"></a>

## vpx_codec_enc_config_set

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_encoder.h, строка 966 · prototype

```
vpx_codec_err_t vpx_codec_enc_config_set(vpx_codec_ctx_t * ctx,const vpx_codec_enc_cfg_t * cfg)
```

Комментарий исходника

```
!\brief Set or change configuration

Reconfigures an encoder instance according to the given configuration.

\param[in]    ctx     Pointer to this instance's context
\param[in]    cfg     Configuration buffer to use

\retval #VPX_CODEC_OK
    The configuration was populated.
\retval #VPX_CODEC_INCAPABLE
    Interface is not an encoder interface.
\retval #VPX_CODEC_INVALID_PARAM
    A parameter was NULL, or the usage value was not recognized.
```

<a id="sym-2087829"></a>

## vpx_codec_get_global_headers

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_encoder.h, строка 989 · prototype

```
vpx_fixed_buf_t * vpx_codec_get_global_headers(vpx_codec_ctx_t * ctx)
```

Комментарий исходника

```
!\brief Get global stream headers

Retrieves a stream level global header packet, if supported by the codec.

\li VP8: Unsupported
\li VP9: Returns a buffer of <tt>ID (1 byte)|Length (1 byte)|Length
bytes</tt> values. The function should be called after encoding to retrieve
the most accurate information.

\param[in]    ctx     Pointer to this instance's context

\retval NULL
    Encoder does not support global header
\retval Non-NULL
    Pointer to buffer containing global header packet. The buffer pointer
    and its contents are only valid for the lifetime of \a ctx. The contents
    may change in subsequent calls to the function.
\sa
https://www.webmproject.org/docs/container/#vp9-codec-feature-metadata-codecprivate
```

<a id="sym-2087830"></a>

## vpx_codec_encode

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_encoder.h, строка 1033 · prototype

```
vpx_codec_err_t vpx_codec_encode(vpx_codec_ctx_t * ctx,const vpx_image_t * img,vpx_codec_pts_t pts,unsigned long duration,vpx_enc_frame_flags_t flags,unsigned long deadline)
```

Комментарий исходника

```
!\brief Encode a frame

Encodes a video frame at the given "presentation time." The presentation
time stamp (PTS) \ref MUST be strictly increasing.

The encoder supports the notion of a soft real-time deadline. Given a
non-zero value to the deadline parameter, the encoder will make a "best
effort" guarantee to  return before the given time slice expires. It is
implicit that limiting the available time to encode will degrade the
output quality. The encoder can be given an unlimited time to produce the
best possible frame by specifying a deadline of '0'. This deadline
supersedes the VPx notion of "best quality, good quality, realtime".
Applications that wish to map these former settings to the new deadline
based system can use the symbols #VPX_DL_REALTIME, #VPX_DL_GOOD_QUALITY,
and #VPX_DL_BEST_QUALITY.

When the last frame has been passed to the encoder, this function should
continue to be called, with the img parameter set to NULL. This will
signal the end-of-stream condition to the encoder and allow it to encode
any held buffers. Encoding is complete when vpx_codec_encode() is called
and vpx_codec_get_cx_data() returns no data.

\param[in]    ctx       Pointer to this instance's context
\param[in]    img       Image data to encode, NULL to flush.
\param[in]    pts       Presentation time stamp, in timebase units.
\param[in]    duration  Duration to show frame, in timebase units.
\param[in]    flags     Flags to use for encoding this frame.
\param[in]    deadline  Time to spend encoding, in microseconds. (0=infinite)

\retval #VPX_CODEC_OK
    The configuration was populated.
\retval #VPX_CODEC_INCAPABLE
    Interface is not an encoder interface.
\retval #VPX_CODEC_INVALID_PARAM
    A parameter was NULL, the image format is unsupported, etc.
```

<a id="sym-2087831"></a>

## vpx_codec_set_cx_data_buf

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_encoder.h, строка 1081 · prototype

```
vpx_codec_err_t vpx_codec_set_cx_data_buf(vpx_codec_ctx_t * ctx,const vpx_fixed_buf_t * buf,unsigned int pad_before,unsigned int pad_after)
```

Комментарий исходника

```
!\brief Set compressed data output buffer

Sets the buffer that the codec should output the compressed data
into. This call effectively sets the buffer pointer returned in the
next VPX_CODEC_CX_FRAME_PKT packet. Subsequent packets will be
appended into this buffer. The buffer is preserved across frames,
so applications must periodically call this function after flushing
the accumulated compressed data to disk or to the network to reset
the pointer to the buffer's head.

`pad_before` bytes will be skipped before writing the compressed
data, and `pad_after` bytes will be appended to the packet. The size
of the packet will be the sum of the size of the actual compressed
data, pad_before, and pad_after. The padding bytes will be preserved
(not overwritten).

Note that calling this function does not guarantee that the returned
compressed data will be placed into the specified buffer. In the
event that the encoded data will not fit into the buffer provided,
the returned packet \ref MAY point to an internal buffer, as it would
if this call were never used. In this event, the output packet will
NOT have any padding, and the application must free space and copy it
to the proper place. This is of particular note in configurations
that may output multiple packets for a single encoded frame (e.g., lagged
encoding) or if the application does not reset the buffer periodically.

Applications may restore the default behavior of the codec providing
the compressed data buffer by calling this function with a NULL
buffer.

Applications \ref MUSTNOT call this function during iteration of
vpx_codec_get_cx_data().

\param[in]    ctx         Pointer to this instance's context
\param[in]    buf         Buffer to store compressed data into
\param[in]    pad_before  Bytes to skip before writing compressed data
\param[in]    pad_after   Bytes to skip after writing compressed data

\retval #VPX_CODEC_OK
    The buffer was set successfully.
\retval #VPX_CODEC_INVALID_PARAM
    A parameter was NULL, the image format is unsupported, etc.
```

<a id="sym-2087832"></a>

## vpx_codec_get_cx_data

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_encoder.h, строка 1109 · prototype

```
const vpx_codec_cx_pkt_t * vpx_codec_get_cx_data(vpx_codec_ctx_t * ctx,vpx_codec_iter_t * iter)
```

Комментарий исходника

```
!\brief Encoded data iterator

Iterates over a list of data packets to be passed from the encoder to the
application. The different kinds of packets available are enumerated in
#vpx_codec_cx_pkt_kind.

#VPX_CODEC_CX_FRAME_PKT packets should be passed to the application's
muxer. Multiple compressed frames may be in the list.
#VPX_CODEC_STATS_PKT packets should be appended to a global buffer.

The application \ref MUST silently ignore any packet kinds that it does
not recognize or support.

The data buffers returned from this function are only guaranteed to be
valid until the application makes another call to any vpx_codec_* function.

\param[in]     ctx      Pointer to this instance's context
\param[in,out] iter     Iterator storage, initialized to NULL

\return Returns a pointer to an output data packet (compressed frame data,
        two-pass statistics, etc.) or NULL to signal end-of-list.
```

<a id="sym-2087833"></a>

## vpx_codec_get_preview_frame

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_encoder.h, строка 1124 · prototype

```
const vpx_image_t * vpx_codec_get_preview_frame(vpx_codec_ctx_t * ctx)
```

Комментарий исходника

```
!\brief Get Preview Frame

Returns an image that can be used as a preview. Shows the image as it would
exist at the decompressor. The application \ref MUST NOT write into this
image buffer.

\param[in]     ctx      Pointer to this instance's context

\return Returns a pointer to a preview image, or NULL if no image is
        available.
```

<a id="sym-2087834"></a>

## vpx_img_alloc

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_image.h, строка 147 · prototype

```
vpx_image_t * vpx_img_alloc(vpx_image_t * img,vpx_img_fmt_t fmt,unsigned int d_w,unsigned int d_h,unsigned int align)
```

Комментарий исходника

```
!\brief Open a descriptor, allocating storage for the underlying image

Returns a descriptor for storing an image of the given format. The
storage for the descriptor is allocated on the heap.

\param[in]    img       Pointer to storage for descriptor. If this parameter
                        is NULL, the storage for the descriptor will be
                        allocated on the heap.
\param[in]    fmt       Format for the image
\param[in]    d_w       Width of the image. Must not exceed 0x08000000
                        (2^27).
\param[in]    d_h       Height of the image. Must not exceed 0x08000000
                        (2^27).
\param[in]    align     Alignment, in bytes, of the image buffer and
                        each row in the image (stride). Must not exceed
                        65536.

\return Returns a pointer to the initialized image descriptor. If the img
        parameter is non-null, the value of the img parameter will be
        returned.
```

<a id="sym-2087835"></a>

## vpx_img_wrap

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_image.h, строка 173 · prototype

```
vpx_image_t * vpx_img_wrap(vpx_image_t * img,vpx_img_fmt_t fmt,unsigned int d_w,unsigned int d_h,unsigned int stride_align,unsigned char * img_data)
```

Комментарий исходника

```
!\brief Open a descriptor, using existing storage for the underlying image

Returns a descriptor for storing an image of the given format. The
storage for descriptor has been allocated elsewhere, and a descriptor is
desired to "wrap" that storage.

\param[in]    img           Pointer to storage for descriptor. If this
                            parameter is NULL, the storage for the descriptor
                            will be allocated on the heap.
\param[in]    fmt           Format for the image
\param[in]    d_w           Width of the image. Must not exceed 0x08000000
                            (2^27).
\param[in]    d_h           Height of the image. Must not exceed 0x08000000
                            (2^27).
\param[in]    stride_align  Alignment, in bytes, of each row in the image
                            (stride). Must not exceed 65536.
\param[in]    img_data      Storage to use for the image

\return Returns a pointer to the initialized image descriptor. If the img
        parameter is non-null, the value of the img parameter will be
        returned.
```

<a id="sym-2087836"></a>

## vpx_img_set_rect

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_image.h, строка 191 · prototype

```
int vpx_img_set_rect(vpx_image_t * img,unsigned int x,unsigned int y,unsigned int w,unsigned int h)
```

Комментарий исходника

```
!\brief Set the rectangle identifying the displayed portion of the image

Updates the displayed rectangle (aka viewport) on the image surface to
match the specified coordinates and size. Specifically, sets img->d_w,
img->d_h, and elements of the img->planes[] array.

\param[in]    img       Image descriptor
\param[in]    x         leftmost column
\param[in]    y         topmost row
\param[in]    w         width
\param[in]    h         height

\return 0 if the requested rectangle is valid, nonzero (-1) otherwise.
```

<a id="sym-2087837"></a>

## vpx_img_flip

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_image.h, строка 201 · prototype

```
void vpx_img_flip(vpx_image_t * img)
```

Комментарий исходника

```
!\brief Flip the image vertically (top for bottom)

Adjusts the image descriptor's pointers and strides to make the image
be referenced upside-down.

\param[in]    img       Image descriptor
```

<a id="sym-2087838"></a>

## vpx_img_free

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_image.h, строка 209 · prototype

```
void vpx_img_free(vpx_image_t * img)
```

Комментарий исходника

```
!\brief Close an image descriptor

Frees all allocated storage associated with an image descriptor.

\param[in]    img       Image descriptor
```

<a id="sym-2087839"></a>

## vpx_write_tpl_gop_stats

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_tpl.h, строка 74 · prototype

```
vpx_codec_err_t vpx_write_tpl_gop_stats(FILE * tpl_file,const VpxTplGopStats * tpl_gop_stats)
```

Комментарий исходника

```
!\brief Write VpxTplGopStats to file

Accepts an opened file handle and writes \p tpl_gop_stats.

\param[in]    tpl_file       A FILE pointer that's already been opened.
\param[in]    tpl_gop_stats  VpxTplGopStats that contains TPL stats for the
                             whole GOP.

\return VPX_CODEC_OK if TPL stats are successfully written.
```

<a id="sym-2087840"></a>

## vpx_read_tpl_gop_stats

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_tpl.h, строка 88 · prototype

```
vpx_codec_err_t vpx_read_tpl_gop_stats(FILE * tpl_file,VpxTplGopStats * tpl_gop_stats)
```

Комментарий исходника

```
!\brief Read VpxTplGopStats from file

Accepts an opened file handle and reads TPL stats and stores them into
\p tpl_gop_stats. Allocates memory for TPL stats.

\param[in]     tpl_file       A FILE pointer that's already been opened.
\param[out]    tpl_gop_stats  VpxTplGopStats that contains TPL stats for the
                              whole GOP.

\return VPX_CODEC_OK if TPL stats are successfully read from file.
```

<a id="sym-2087841"></a>

## vpx_free_tpl_gop_stats

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx/vpx_tpl.h, строка 96 · prototype

```
void vpx_free_tpl_gop_stats(VpxTplGopStats * tpl_gop_stats)
```

Комментарий исходника

```
!\brief Free the memory allocated for VpxTplGopStats

\param[in]    tpl_gop_stats  VpxTplGopStats that contains TPL stats for the
                             whole GOP.
```

<a id="sym-2087842"></a>

## vpx_codec_version

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_codec.h, строка 245 · prototype

```
int vpx_codec_version(void)
```

Комментарий исходника

```
!\brief Return the version information (as an integer)

Returns a packed encoding of the library version number. This will only
include
the major.minor.patch component of the version number. Note that this encoded
value should be accessed through the macros provided, as the encoding may
change
in the future.
```

<a id="sym-2087843"></a>

## vpx_codec_version_str

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_codec.h, строка 271 · prototype

```
const char * vpx_codec_version_str(void)
```

Комментарий исходника

```
!\brief Return the version information (as a string)

Returns a printable string containing the full library version number. This
may
contain additional text following the three digit version number, as to
indicate
release candidates, prerelease versions, etc.
```

<a id="sym-2087844"></a>

## vpx_codec_version_extra_str

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_codec.h, строка 280 · prototype

```
const char * vpx_codec_version_extra_str(void)
```

Комментарий исходника

```
!\brief Return the version information (as a string)

Returns a printable "extra string". This is the component of the string
returned
by vpx_codec_version_str() following the three digit version number.
```

<a id="sym-2087845"></a>

## vpx_codec_build_config

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_codec.h, строка 288 · prototype

```
const char * vpx_codec_build_config(void)
```

Комментарий исходника

```
!\brief Return the build configuration

Returns a printable string containing an encoded version of the build
configuration. This may be useful to vpx support.
```

<a id="sym-2087846"></a>

## vpx_codec_iface_name

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_codec.h, строка 297 · prototype

```
const char * vpx_codec_iface_name(vpx_codec_iface_t * iface)
```

Комментарий исходника

```
!\brief Return the name for a given interface

Returns a human readable string for name of the given codec interface.

\param[in]    iface     Interface pointer
```

<a id="sym-2087847"></a>

## vpx_codec_err_to_string

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_codec.h, строка 309 · prototype

```
const char * vpx_codec_err_to_string(vpx_codec_err_t err)
```

Комментарий исходника

```
!\brief Convert error number to printable string

Returns a human readable string for the last error returned by the
algorithm. The returned error will be one line and will not contain
any newline characters.


\param[in]    err     Error number.
```

<a id="sym-2087848"></a>

## vpx_codec_error

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_codec.h, строка 321 · prototype

```
const char * vpx_codec_error(const vpx_codec_ctx_t * ctx)
```

Комментарий исходника

```
!\brief Retrieve error synopsis for codec context

Returns a human readable string for the last error returned by the
algorithm. The returned error will be one line and will not contain
any newline characters.


\param[in]    ctx     Pointer to this instance's context.
```

<a id="sym-2087849"></a>

## vpx_codec_error_detail

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_codec.h, строка 335 · prototype

```
const char * vpx_codec_error_detail(const vpx_codec_ctx_t * ctx)
```

Комментарий исходника

```
!\brief Retrieve detailed error information for codec context

Returns a human readable string providing detailed information about
the last error. The returned string is only valid until the next
vpx_codec_* function call (except vpx_codec_error and
vpx_codec_error_detail) on the codec context.

\param[in]    ctx     Pointer to this instance's context.

\retval NULL
    No detailed information is available.
```

<a id="sym-2087850"></a>

## vpx_codec_destroy

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_codec.h, строка 356 · prototype

```
vpx_codec_err_t vpx_codec_destroy(vpx_codec_ctx_t * ctx)
```

Комментарий исходника

```
!\brief Destroy a codec instance

Destroys a codec context, freeing any associated memory buffers.

\param[in] ctx   Pointer to this instance's context

\retval #VPX_CODEC_OK
    The codec instance has been destroyed.
\retval #VPX_CODEC_INVALID_PARAM
    ctx is a null pointer.
\retval #VPX_CODEC_ERROR
    Codec context not initialized.
```

<a id="sym-2087851"></a>

## vpx_codec_get_caps

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_codec.h, строка 365 · prototype

```
vpx_codec_caps_t vpx_codec_get_caps(vpx_codec_iface_t * iface)
```

Комментарий исходника

```
!\brief Get the capabilities of an algorithm.

Retrieves the capabilities bitfield from the algorithm's interface.

\param[in] iface   Pointer to the algorithm interface
```

<a id="sym-2087852"></a>

## vpx_codec_control_

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_codec.h, строка 391 · prototype

```
vpx_codec_err_t vpx_codec_control_(vpx_codec_ctx_t * ctx,int ctrl_id,...)
```

Комментарий исходника

```
!\brief Control algorithm

This function is used to exchange algorithm specific data with the codec
instance. This can be used to implement features specific to a particular
algorithm.

This wrapper function dispatches the request to the helper function
associated with the given ctrl_id. It tries to call this function
transparently, but will return #VPX_CODEC_ERROR if the request could not
be dispatched.

Note that this function should not be used directly. Call the
#vpx_codec_control wrapper macro instead.

\param[in]     ctx              Pointer to this instance's context
\param[in]     ctrl_id          Algorithm specific control identifier

\retval #VPX_CODEC_OK
    The control request was processed.
\retval #VPX_CODEC_ERROR
    The control request was not processed.
\retval #VPX_CODEC_INVALID_PARAM
    The data was not valid.
```

<a id="sym-2087853"></a>

## vpx_codec_dec_init_ver

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_decoder.h, строка 134 · prototype

```
vpx_codec_err_t vpx_codec_dec_init_ver(vpx_codec_ctx_t * ctx,vpx_codec_iface_t * iface,const vpx_codec_dec_cfg_t * cfg,vpx_codec_flags_t flags,int ver)
```

Комментарий исходника

```
!\brief Initialize a decoder instance

Initializes a decoder context using the given interface. Applications
should call the vpx_codec_dec_init convenience macro instead of this
function directly, to ensure that the ABI version number parameter
is properly initialized.

If the library was configured with --disable-multithread, this call
is not thread safe and should be guarded with a lock if being used
in a multithreaded context.

\param[in]    ctx     Pointer to this instance's context.
\param[in]    iface   Pointer to the algorithm interface to use.
\param[in]    cfg     Configuration to use, if known. May be NULL.
\param[in]    flags   Bitfield of VPX_CODEC_USE_* flags
\param[in]    ver     ABI version number. Must be set to
                      VPX_DECODER_ABI_VERSION
\retval #VPX_CODEC_OK
    The decoder algorithm has been initialized.
\retval #VPX_CODEC_MEM_ERROR
    Memory allocation failed.
```

<a id="sym-2087854"></a>

## vpx_codec_peek_stream_info

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_decoder.h, строка 163 · prototype

```
vpx_codec_err_t vpx_codec_peek_stream_info(vpx_codec_iface_t * iface,const uint8_t * data,unsigned int data_sz,vpx_codec_stream_info_t * si)
```

Комментарий исходника

```
!\brief Parse stream info from a buffer

Performs high level parsing of the bitstream. Construction of a decoder
context is not necessary. Can be used to determine if the bitstream is
of the proper format, and to extract information from the stream.

\param[in]      iface   Pointer to the algorithm interface
\param[in]      data    Pointer to a block of data to parse
\param[in]      data_sz Size of the data buffer
\param[in,out]  si      Pointer to stream info to update. The size member
                        \ref MUST be properly initialized, but \ref MAY be
                        clobbered by the algorithm. This parameter \ref MAY
                        be NULL.

\retval #VPX_CODEC_OK
    Bitstream is parsable and stream information updated
```

<a id="sym-2087855"></a>

## vpx_codec_get_stream_info

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_decoder.h, строка 181 · prototype

```
vpx_codec_err_t vpx_codec_get_stream_info(vpx_codec_ctx_t * ctx,vpx_codec_stream_info_t * si)
```

Комментарий исходника

```
!\brief Return information about the current stream.

Returns information about the stream that has been parsed during decoding.

\param[in]      ctx     Pointer to this instance's context
\param[in,out]  si      Pointer to stream info to update. The size member
                        \ref MUST be properly initialized, but \ref MAY be
                        clobbered by the algorithm. This parameter \ref MAY
                        be NULL.

\retval #VPX_CODEC_OK
    Bitstream is parsable and stream information updated
```

<a id="sym-2087856"></a>

## vpx_codec_decode

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_decoder.h, строка 214 · prototype

```
vpx_codec_err_t vpx_codec_decode(vpx_codec_ctx_t * ctx,const uint8_t * data,unsigned int data_sz,void * user_priv,long deadline)
```

Комментарий исходника

```
!\brief Decode data

Processes a buffer of coded data. If the processing results in a new
decoded frame becoming available, put_slice and put_frame callbacks may be
invoked, as appropriate. Encoded data \ref MUST be passed in DTS (decode
time stamp) order. Frames produced will always be in PTS (presentation
time stamp) order.
If the decoder is configured with VPX_CODEC_USE_INPUT_FRAGMENTS enabled,
data and data_sz can contain a fragment of the encoded frame. Fragment
\#n must contain at least partition \#n, but can also contain subsequent
partitions (\#n+1 - \#n+i), and if so, fragments \#n+1, .., \#n+i must
be empty. When no more data is available, this function should be called
with NULL as data and 0 as data_sz. The memory passed to this function
must be available until the frame has been decoded.

\param[in] ctx          Pointer to this instance's context
\param[in] data         Pointer to this block of new coded data. If
                        NULL, the put_frame callback is invoked for
                        the previously decoded frame.
\param[in] data_sz      Size of the coded data, in bytes.
\param[in] user_priv    Application specific data to associate with
                        this frame.
\param[in] deadline     Soft deadline the decoder should attempt to meet,
                        in us. Set to zero for unlimited.

\return Returns #VPX_CODEC_OK if the coded data was processed completely
        and future pictures can be decoded without error. Otherwise,
        see the descriptions of the other error codes in ::vpx_codec_err_t
        for recoverability capabilities.
```

<a id="sym-2087857"></a>

## vpx_codec_get_frame

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_decoder.h, строка 234 · prototype

```
vpx_image_t * vpx_codec_get_frame(vpx_codec_ctx_t * ctx,vpx_codec_iter_t * iter)
```

Комментарий исходника

```
!\brief Decoded frames iterator

Iterates over a list of the frames available for display. The iterator
storage should be initialized to NULL to start the iteration. Iteration is
complete when this function returns NULL.

The list of available frames becomes valid upon completion of the
vpx_codec_decode call, and remains valid until the next call to
vpx_codec_decode.

\param[in]     ctx      Pointer to this instance's context
\param[in,out] iter     Iterator storage, initialized to NULL

\return Returns a pointer to an image, if one is ready for display. Frames
        produced will always be in PTS (presentation time stamp) order.
```

<a id="sym-2087858"></a>

## vpx_codec_register_put_frame_cb

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_decoder.h, строка 269 · prototype

```
vpx_codec_err_t vpx_codec_register_put_frame_cb(vpx_codec_ctx_t * ctx,vpx_codec_put_frame_cb_fn_t cb,void * user_priv)
```

Комментарий исходника

```
!\brief Register for notification of frame completion.

Registers a given function to be called when a decoded frame is
available.

\param[in] ctx          Pointer to this instance's context
\param[in] cb           Pointer to the callback function
\param[in] user_priv    User's private data

\retval #VPX_CODEC_OK
    Callback successfully registered.
\retval #VPX_CODEC_ERROR
    Decoder context not initialized.
\retval #VPX_CODEC_INCAPABLE
    Algorithm not capable of posting frame completion.
```

<a id="sym-2087859"></a>

## vpx_codec_register_put_slice_cb

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_decoder.h, строка 310 · prototype

```
vpx_codec_err_t vpx_codec_register_put_slice_cb(vpx_codec_ctx_t * ctx,vpx_codec_put_slice_cb_fn_t cb,void * user_priv)
```

Комментарий исходника

```
!\brief Register for notification of slice completion.

Registers a given function to be called when a decoded slice is
available.

\param[in] ctx          Pointer to this instance's context
\param[in] cb           Pointer to the callback function
\param[in] user_priv    User's private data

\retval #VPX_CODEC_OK
    Callback successfully registered.
\retval #VPX_CODEC_ERROR
    Decoder context not initialized.
\retval #VPX_CODEC_INCAPABLE
    Algorithm not capable of posting slice completion.
```

<a id="sym-2087860"></a>

## vpx_codec_set_frame_buffer_functions

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_decoder.h, строка 355 · prototype

```
vpx_codec_err_t vpx_codec_set_frame_buffer_functions(vpx_codec_ctx_t * ctx,vpx_get_frame_buffer_cb_fn_t cb_get,vpx_release_frame_buffer_cb_fn_t cb_release,void * cb_priv)
```

Комментарий исходника

```
!\brief Pass in external frame buffers for the decoder to use.

Registers functions to be called when libvpx needs a frame buffer
to decode the current frame and a function to be called when libvpx does
not internally reference the frame buffer. This set function must
be called before the first call to decode or libvpx will assume the
default behavior of allocating frame buffers internally.

\param[in] ctx          Pointer to this instance's context
\param[in] cb_get       Pointer to the get callback function
\param[in] cb_release   Pointer to the release callback function
\param[in] cb_priv      Callback's private data

\retval #VPX_CODEC_OK
    External frame buffers will be used by libvpx.
\retval #VPX_CODEC_INVALID_PARAM
    One or more of the callbacks were NULL.
\retval #VPX_CODEC_ERROR
    Decoder context not initialized.
\retval #VPX_CODEC_INCAPABLE
    Algorithm not capable of using external frame buffers.

\note
When decoding VP9, the application may be required to pass in at least
#VP9_MAXIMUM_REF_BUFFERS + #VPX_MAXIMUM_WORK_BUFFERS external frame
buffers.
```

<a id="sym-2087861"></a>

## vpx_codec_enc_init_ver

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_encoder.h, строка 885 · prototype

```
vpx_codec_err_t vpx_codec_enc_init_ver(vpx_codec_ctx_t * ctx,vpx_codec_iface_t * iface,const vpx_codec_enc_cfg_t * cfg,vpx_codec_flags_t flags,int ver)
```

Комментарий исходника

```
!\brief Initialize an encoder instance

Initializes an encoder context using the given interface. Applications
should call the vpx_codec_enc_init convenience macro instead of this
function directly, to ensure that the ABI version number parameter
is properly initialized.

If the library was configured with --disable-multithread, this call
is not thread safe and should be guarded with a lock if being used
in a multithreaded context.

If vpx_codec_enc_init_ver() fails, it is not necessary to call
vpx_codec_destroy() on the encoder context.

\param[in]    ctx     Pointer to this instance's context.
\param[in]    iface   Pointer to the algorithm interface to use.
\param[in]    cfg     Configuration to use, if known. May be NULL.
\param[in]    flags   Bitfield of VPX_CODEC_USE_* flags
\param[in]    ver     ABI version number. Must be set to
                      VPX_ENCODER_ABI_VERSION
\retval #VPX_CODEC_OK
    The decoder algorithm initialized.
\retval #VPX_CODEC_MEM_ERROR
    Memory allocation failed.
```

<a id="sym-2087862"></a>

## vpx_codec_enc_init_multi_ver

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_encoder.h, строка 917 · prototype

```
vpx_codec_err_t vpx_codec_enc_init_multi_ver(vpx_codec_ctx_t * ctx,vpx_codec_iface_t * iface,vpx_codec_enc_cfg_t * cfg,int num_enc,vpx_codec_flags_t flags,vpx_rational_t * dsf,int ver)
```

Комментарий исходника

```
!\brief Initialize multi-encoder instance

Initializes multi-encoder context using the given interface.
Applications should call the vpx_codec_enc_init_multi convenience macro
instead of this function directly, to ensure that the ABI version number
parameter is properly initialized.

\param[in]    ctx     Pointer to this instance's context.
\param[in]    iface   Pointer to the algorithm interface to use.
\param[in]    cfg     Configuration to use, if known. May be NULL.
\param[in]    num_enc Total number of encoders.
\param[in]    flags   Bitfield of VPX_CODEC_USE_* flags
\param[in]    dsf     Pointer to down-sampling factors.
\param[in]    ver     ABI version number. Must be set to
                      VPX_ENCODER_ABI_VERSION
\retval #VPX_CODEC_OK
    The encoder algorithm has been initialized.
\retval #VPX_CODEC_MEM_ERROR
    Memory allocation failed.
```

<a id="sym-2087863"></a>

## vpx_codec_enc_config_default

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_encoder.h, строка 948 · prototype

```
vpx_codec_err_t vpx_codec_enc_config_default(vpx_codec_iface_t * iface,vpx_codec_enc_cfg_t * cfg,unsigned int usage)
```

Комментарий исходника

```
!\brief Get a default configuration

Initializes a encoder configuration structure with default values. Supports
the notion of "usages" so that an algorithm may offer different default
settings depending on the user's intended goal. This function \ref SHOULD
be called by all applications to initialize the configuration structure
before specializing the configuration with application specific values.

\param[in]    iface     Pointer to the algorithm interface to use.
\param[out]   cfg       Configuration buffer to populate.
\param[in]    usage     Must be set to 0.

\retval #VPX_CODEC_OK
    The configuration was populated.
\retval #VPX_CODEC_INCAPABLE
    Interface is not an encoder interface.
\retval #VPX_CODEC_INVALID_PARAM
    A parameter was NULL, or the usage value was not recognized.
```

<a id="sym-2087864"></a>

## vpx_codec_enc_config_set

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_encoder.h, строка 966 · prototype

```
vpx_codec_err_t vpx_codec_enc_config_set(vpx_codec_ctx_t * ctx,const vpx_codec_enc_cfg_t * cfg)
```

Комментарий исходника

```
!\brief Set or change configuration

Reconfigures an encoder instance according to the given configuration.

\param[in]    ctx     Pointer to this instance's context
\param[in]    cfg     Configuration buffer to use

\retval #VPX_CODEC_OK
    The configuration was populated.
\retval #VPX_CODEC_INCAPABLE
    Interface is not an encoder interface.
\retval #VPX_CODEC_INVALID_PARAM
    A parameter was NULL, or the usage value was not recognized.
```

<a id="sym-2087865"></a>

## vpx_codec_get_global_headers

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_encoder.h, строка 989 · prototype

```
vpx_fixed_buf_t * vpx_codec_get_global_headers(vpx_codec_ctx_t * ctx)
```

Комментарий исходника

```
!\brief Get global stream headers

Retrieves a stream level global header packet, if supported by the codec.

\li VP8: Unsupported
\li VP9: Returns a buffer of <tt>ID (1 byte)|Length (1 byte)|Length
bytes</tt> values. The function should be called after encoding to retrieve
the most accurate information.

\param[in]    ctx     Pointer to this instance's context

\retval NULL
    Encoder does not support global header
\retval Non-NULL
    Pointer to buffer containing global header packet. The buffer pointer
    and its contents are only valid for the lifetime of \a ctx. The contents
    may change in subsequent calls to the function.
\sa
https://www.webmproject.org/docs/container/#vp9-codec-feature-metadata-codecprivate
```

<a id="sym-2087866"></a>

## vpx_codec_encode

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_encoder.h, строка 1033 · prototype

```
vpx_codec_err_t vpx_codec_encode(vpx_codec_ctx_t * ctx,const vpx_image_t * img,vpx_codec_pts_t pts,unsigned long duration,vpx_enc_frame_flags_t flags,unsigned long deadline)
```

Комментарий исходника

```
!\brief Encode a frame

Encodes a video frame at the given "presentation time." The presentation
time stamp (PTS) \ref MUST be strictly increasing.

The encoder supports the notion of a soft real-time deadline. Given a
non-zero value to the deadline parameter, the encoder will make a "best
effort" guarantee to  return before the given time slice expires. It is
implicit that limiting the available time to encode will degrade the
output quality. The encoder can be given an unlimited time to produce the
best possible frame by specifying a deadline of '0'. This deadline
supersedes the VPx notion of "best quality, good quality, realtime".
Applications that wish to map these former settings to the new deadline
based system can use the symbols #VPX_DL_REALTIME, #VPX_DL_GOOD_QUALITY,
and #VPX_DL_BEST_QUALITY.

When the last frame has been passed to the encoder, this function should
continue to be called, with the img parameter set to NULL. This will
signal the end-of-stream condition to the encoder and allow it to encode
any held buffers. Encoding is complete when vpx_codec_encode() is called
and vpx_codec_get_cx_data() returns no data.

\param[in]    ctx       Pointer to this instance's context
\param[in]    img       Image data to encode, NULL to flush.
\param[in]    pts       Presentation time stamp, in timebase units.
\param[in]    duration  Duration to show frame, in timebase units.
\param[in]    flags     Flags to use for encoding this frame.
\param[in]    deadline  Time to spend encoding, in microseconds. (0=infinite)

\retval #VPX_CODEC_OK
    The configuration was populated.
\retval #VPX_CODEC_INCAPABLE
    Interface is not an encoder interface.
\retval #VPX_CODEC_INVALID_PARAM
    A parameter was NULL, the image format is unsupported, etc.
```

<a id="sym-2087867"></a>

## vpx_codec_set_cx_data_buf

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_encoder.h, строка 1081 · prototype

```
vpx_codec_err_t vpx_codec_set_cx_data_buf(vpx_codec_ctx_t * ctx,const vpx_fixed_buf_t * buf,unsigned int pad_before,unsigned int pad_after)
```

Комментарий исходника

```
!\brief Set compressed data output buffer

Sets the buffer that the codec should output the compressed data
into. This call effectively sets the buffer pointer returned in the
next VPX_CODEC_CX_FRAME_PKT packet. Subsequent packets will be
appended into this buffer. The buffer is preserved across frames,
so applications must periodically call this function after flushing
the accumulated compressed data to disk or to the network to reset
the pointer to the buffer's head.

`pad_before` bytes will be skipped before writing the compressed
data, and `pad_after` bytes will be appended to the packet. The size
of the packet will be the sum of the size of the actual compressed
data, pad_before, and pad_after. The padding bytes will be preserved
(not overwritten).

Note that calling this function does not guarantee that the returned
compressed data will be placed into the specified buffer. In the
event that the encoded data will not fit into the buffer provided,
the returned packet \ref MAY point to an internal buffer, as it would
if this call were never used. In this event, the output packet will
NOT have any padding, and the application must free space and copy it
to the proper place. This is of particular note in configurations
that may output multiple packets for a single encoded frame (e.g., lagged
encoding) or if the application does not reset the buffer periodically.

Applications may restore the default behavior of the codec providing
the compressed data buffer by calling this function with a NULL
buffer.

Applications \ref MUSTNOT call this function during iteration of
vpx_codec_get_cx_data().

\param[in]    ctx         Pointer to this instance's context
\param[in]    buf         Buffer to store compressed data into
\param[in]    pad_before  Bytes to skip before writing compressed data
\param[in]    pad_after   Bytes to skip after writing compressed data

\retval #VPX_CODEC_OK
    The buffer was set successfully.
\retval #VPX_CODEC_INVALID_PARAM
    A parameter was NULL, the image format is unsupported, etc.
```

<a id="sym-2087868"></a>

## vpx_codec_get_cx_data

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_encoder.h, строка 1109 · prototype

```
const vpx_codec_cx_pkt_t * vpx_codec_get_cx_data(vpx_codec_ctx_t * ctx,vpx_codec_iter_t * iter)
```

Комментарий исходника

```
!\brief Encoded data iterator

Iterates over a list of data packets to be passed from the encoder to the
application. The different kinds of packets available are enumerated in
#vpx_codec_cx_pkt_kind.

#VPX_CODEC_CX_FRAME_PKT packets should be passed to the application's
muxer. Multiple compressed frames may be in the list.
#VPX_CODEC_STATS_PKT packets should be appended to a global buffer.

The application \ref MUST silently ignore any packet kinds that it does
not recognize or support.

The data buffers returned from this function are only guaranteed to be
valid until the application makes another call to any vpx_codec_* function.

\param[in]     ctx      Pointer to this instance's context
\param[in,out] iter     Iterator storage, initialized to NULL

\return Returns a pointer to an output data packet (compressed frame data,
        two-pass statistics, etc.) or NULL to signal end-of-list.
```

<a id="sym-2087869"></a>

## vpx_codec_get_preview_frame

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_encoder.h, строка 1124 · prototype

```
const vpx_image_t * vpx_codec_get_preview_frame(vpx_codec_ctx_t * ctx)
```

Комментарий исходника

```
!\brief Get Preview Frame

Returns an image that can be used as a preview. Shows the image as it would
exist at the decompressor. The application \ref MUST NOT write into this
image buffer.

\param[in]     ctx      Pointer to this instance's context

\return Returns a pointer to a preview image, or NULL if no image is
        available.
```

<a id="sym-2087870"></a>

## vpx_img_alloc

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_image.h, строка 147 · prototype

```
vpx_image_t * vpx_img_alloc(vpx_image_t * img,vpx_img_fmt_t fmt,unsigned int d_w,unsigned int d_h,unsigned int align)
```

Комментарий исходника

```
!\brief Open a descriptor, allocating storage for the underlying image

Returns a descriptor for storing an image of the given format. The
storage for the descriptor is allocated on the heap.

\param[in]    img       Pointer to storage for descriptor. If this parameter
                        is NULL, the storage for the descriptor will be
                        allocated on the heap.
\param[in]    fmt       Format for the image
\param[in]    d_w       Width of the image. Must not exceed 0x08000000
                        (2^27).
\param[in]    d_h       Height of the image. Must not exceed 0x08000000
                        (2^27).
\param[in]    align     Alignment, in bytes, of the image buffer and
                        each row in the image (stride). Must not exceed
                        65536.

\return Returns a pointer to the initialized image descriptor. If the img
        parameter is non-null, the value of the img parameter will be
        returned.
```

<a id="sym-2087871"></a>

## vpx_img_wrap

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_image.h, строка 173 · prototype

```
vpx_image_t * vpx_img_wrap(vpx_image_t * img,vpx_img_fmt_t fmt,unsigned int d_w,unsigned int d_h,unsigned int stride_align,unsigned char * img_data)
```

Комментарий исходника

```
!\brief Open a descriptor, using existing storage for the underlying image

Returns a descriptor for storing an image of the given format. The
storage for descriptor has been allocated elsewhere, and a descriptor is
desired to "wrap" that storage.

\param[in]    img           Pointer to storage for descriptor. If this
                            parameter is NULL, the storage for the descriptor
                            will be allocated on the heap.
\param[in]    fmt           Format for the image
\param[in]    d_w           Width of the image. Must not exceed 0x08000000
                            (2^27).
\param[in]    d_h           Height of the image. Must not exceed 0x08000000
                            (2^27).
\param[in]    stride_align  Alignment, in bytes, of each row in the image
                            (stride). Must not exceed 65536.
\param[in]    img_data      Storage to use for the image

\return Returns a pointer to the initialized image descriptor. If the img
        parameter is non-null, the value of the img parameter will be
        returned.
```

<a id="sym-2087872"></a>

## vpx_img_set_rect

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_image.h, строка 191 · prototype

```
int vpx_img_set_rect(vpx_image_t * img,unsigned int x,unsigned int y,unsigned int w,unsigned int h)
```

Комментарий исходника

```
!\brief Set the rectangle identifying the displayed portion of the image

Updates the displayed rectangle (aka viewport) on the image surface to
match the specified coordinates and size. Specifically, sets img->d_w,
img->d_h, and elements of the img->planes[] array.

\param[in]    img       Image descriptor
\param[in]    x         leftmost column
\param[in]    y         topmost row
\param[in]    w         width
\param[in]    h         height

\return 0 if the requested rectangle is valid, nonzero (-1) otherwise.
```

<a id="sym-2087873"></a>

## vpx_img_flip

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_image.h, строка 201 · prototype

```
void vpx_img_flip(vpx_image_t * img)
```

Комментарий исходника

```
!\brief Flip the image vertically (top for bottom)

Adjusts the image descriptor's pointers and strides to make the image
be referenced upside-down.

\param[in]    img       Image descriptor
```

<a id="sym-2087874"></a>

## vpx_img_free

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_image.h, строка 209 · prototype

```
void vpx_img_free(vpx_image_t * img)
```

Комментарий исходника

```
!\brief Close an image descriptor

Frees all allocated storage associated with an image descriptor.

\param[in]    img       Image descriptor
```

<a id="sym-2087875"></a>

## vpx_write_tpl_gop_stats

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_tpl.h, строка 74 · prototype

```
vpx_codec_err_t vpx_write_tpl_gop_stats(FILE * tpl_file,const VpxTplGopStats * tpl_gop_stats)
```

Комментарий исходника

```
!\brief Write VpxTplGopStats to file

Accepts an opened file handle and writes \p tpl_gop_stats.

\param[in]    tpl_file       A FILE pointer that's already been opened.
\param[in]    tpl_gop_stats  VpxTplGopStats that contains TPL stats for the
                             whole GOP.

\return VPX_CODEC_OK if TPL stats are successfully written.
```

<a id="sym-2087876"></a>

## vpx_read_tpl_gop_stats

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_tpl.h, строка 88 · prototype

```
vpx_codec_err_t vpx_read_tpl_gop_stats(FILE * tpl_file,VpxTplGopStats * tpl_gop_stats)
```

Комментарий исходника

```
!\brief Read VpxTplGopStats from file

Accepts an opened file handle and reads TPL stats and stores them into
\p tpl_gop_stats. Allocates memory for TPL stats.

\param[in]     tpl_file       A FILE pointer that's already been opened.
\param[out]    tpl_gop_stats  VpxTplGopStats that contains TPL stats for the
                              whole GOP.

\return VPX_CODEC_OK if TPL stats are successfully read from file.
```

<a id="sym-2087877"></a>

## vpx_free_tpl_gop_stats

Source/ThirdParty/libvpx/libvpx-1.14.1/include/vpx_tpl.h, строка 96 · prototype

```
void vpx_free_tpl_gop_stats(VpxTplGopStats * tpl_gop_stats)
```

Комментарий исходника

```
!\brief Free the memory allocated for VpxTplGopStats

\param[in]    tpl_gop_stats  VpxTplGopStats that contains TPL stats for the
                             whole GOP.
```

<a id="sym-2087878"></a>

## zip_register_progress_callback

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 360 · prototype

```
ZIP_EXTERN void zip_register_progress_callback(zip_t * _Nonnull,zip_progress_callback_t _Nullable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087879"></a>

## zip_add

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 362 · prototype

```
ZIP_EXTERN zip_int64_t zip_add(zip_t * _Nonnull,const char * _Nonnull,zip_source_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087880"></a>

## zip_add_dir

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 363 · prototype

```
ZIP_EXTERN zip_int64_t zip_add_dir(zip_t * _Nonnull,const char * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087881"></a>

## zip_get_file_comment

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 364 · prototype

```
ZIP_EXTERN const char * _Nullable zip_get_file_comment(zip_t * _Nonnull,zip_uint64_t,int * _Nullable,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087882"></a>

## zip_get_num_files

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 365 · prototype

```
ZIP_EXTERN int zip_get_num_files(zip_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087883"></a>

## zip_rename

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 366 · prototype

```
ZIP_EXTERN int zip_rename(zip_t * _Nonnull,zip_uint64_t,const char * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087884"></a>

## zip_replace

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 367 · prototype

```
ZIP_EXTERN int zip_replace(zip_t * _Nonnull,zip_uint64_t,zip_source_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087885"></a>

## zip_set_file_comment

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 368 · prototype

```
ZIP_EXTERN int zip_set_file_comment(zip_t * _Nonnull,zip_uint64_t,const char * _Nullable,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087886"></a>

## zip_error_get_sys_type

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 369 · prototype

```
ZIP_EXTERN int zip_error_get_sys_type(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087887"></a>

## zip_error_get

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 370 · prototype

```
ZIP_EXTERN void zip_error_get(zip_t * _Nonnull,int * _Nullable,int * _Nullable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087888"></a>

## zip_error_to_str

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 371 · prototype

```
ZIP_EXTERN int zip_error_to_str(char * _Nonnull,zip_uint64_t,int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087889"></a>

## zip_file_error_get

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 372 · prototype

```
ZIP_EXTERN void zip_file_error_get(zip_file_t * _Nonnull,int * _Nullable,int * _Nullable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087890"></a>

## zip_close

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 375 · prototype

```
ZIP_EXTERN int zip_close(zip_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087891"></a>

## zip_delete

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 376 · prototype

```
ZIP_EXTERN int zip_delete(zip_t * _Nonnull,zip_uint64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087892"></a>

## zip_dir_add

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 377 · prototype

```
ZIP_EXTERN zip_int64_t zip_dir_add(zip_t * _Nonnull,const char * _Nonnull,zip_flags_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087893"></a>

## zip_discard

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 378 · prototype

```
ZIP_EXTERN void zip_discard(zip_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087894"></a>

## zip_get_error

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 380 · prototype

```
ZIP_EXTERN zip_error_t * _Nonnull zip_get_error(zip_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087895"></a>

## zip_error_clear

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 381 · prototype

```
ZIP_EXTERN void zip_error_clear(zip_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087896"></a>

## zip_error_code_zip

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 382 · prototype

```
ZIP_EXTERN int zip_error_code_zip(const zip_error_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087897"></a>

## zip_error_code_system

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 383 · prototype

```
ZIP_EXTERN int zip_error_code_system(const zip_error_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087898"></a>

## zip_error_fini

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 384 · prototype

```
ZIP_EXTERN void zip_error_fini(zip_error_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087899"></a>

## zip_error_init

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 385 · prototype

```
ZIP_EXTERN void zip_error_init(zip_error_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087900"></a>

## zip_error_init_with_code

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 386 · prototype

```
ZIP_EXTERN void zip_error_init_with_code(zip_error_t * _Nonnull,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087901"></a>

## zip_error_set

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 387 · prototype

```
ZIP_EXTERN void zip_error_set(zip_error_t * _Nullable,int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087902"></a>

## zip_error_strerror

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 388 · prototype

```
ZIP_EXTERN const char * _Nonnull zip_error_strerror(zip_error_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087903"></a>

## zip_error_system_type

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 389 · prototype

```
ZIP_EXTERN int zip_error_system_type(const zip_error_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087904"></a>

## zip_error_to_data

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 390 · prototype

```
ZIP_EXTERN zip_int64_t zip_error_to_data(const zip_error_t * _Nonnull,void * _Nonnull,zip_uint64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087905"></a>

## zip_fclose

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 392 · prototype

```
ZIP_EXTERN int zip_fclose(zip_file_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087906"></a>

## zip_fdopen

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 393 · prototype

```
ZIP_EXTERN zip_t * _Nullable zip_fdopen(int,int,int * _Nullable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087907"></a>

## zip_file_add

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 394 · prototype

```
ZIP_EXTERN zip_int64_t zip_file_add(zip_t * _Nonnull,const char * _Nonnull,zip_source_t * _Nonnull,zip_flags_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087908"></a>

## zip_file_attributes_init

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 395 · prototype

```
ZIP_EXTERN void zip_file_attributes_init(zip_file_attributes_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087909"></a>

## zip_file_error_clear

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 396 · prototype

```
ZIP_EXTERN void zip_file_error_clear(zip_file_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087910"></a>

## zip_file_extra_field_delete

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 397 · prototype

```
ZIP_EXTERN int zip_file_extra_field_delete(zip_t * _Nonnull,zip_uint64_t,zip_uint16_t,zip_flags_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087911"></a>

## zip_file_extra_field_delete_by_id

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 398 · prototype

```
ZIP_EXTERN int zip_file_extra_field_delete_by_id(zip_t * _Nonnull,zip_uint64_t,zip_uint16_t,zip_uint16_t,zip_flags_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087912"></a>

## zip_file_extra_field_set

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 399 · prototype

```
ZIP_EXTERN int zip_file_extra_field_set(zip_t * _Nonnull,zip_uint64_t,zip_uint16_t,zip_uint16_t,const zip_uint8_t * _Nullable,zip_uint16_t,zip_flags_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087913"></a>

## zip_file_extra_fields_count

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 400 · prototype

```
ZIP_EXTERN zip_int16_t zip_file_extra_fields_count(zip_t * _Nonnull,zip_uint64_t,zip_flags_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087914"></a>

## zip_file_extra_fields_count_by_id

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 401 · prototype

```
ZIP_EXTERN zip_int16_t zip_file_extra_fields_count_by_id(zip_t * _Nonnull,zip_uint64_t,zip_uint16_t,zip_flags_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087915"></a>

## zip_file_extra_field_get

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 402 · prototype

```
ZIP_EXTERN const zip_uint8_t * _Nullable zip_file_extra_field_get(zip_t * _Nonnull,zip_uint64_t,zip_uint16_t,zip_uint16_t * _Nullable,zip_uint16_t * _Nullable,zip_flags_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087916"></a>

## zip_file_extra_field_get_by_id

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 403 · prototype

```
ZIP_EXTERN const zip_uint8_t * _Nullable zip_file_extra_field_get_by_id(zip_t * _Nonnull,zip_uint64_t,zip_uint16_t,zip_uint16_t,zip_uint16_t * _Nullable,zip_flags_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087917"></a>

## zip_file_get_comment

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 404 · prototype

```
ZIP_EXTERN const char * _Nullable zip_file_get_comment(zip_t * _Nonnull,zip_uint64_t,zip_uint32_t * _Nullable,zip_flags_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087918"></a>

## zip_file_get_error

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 405 · prototype

```
ZIP_EXTERN zip_error_t * _Nonnull zip_file_get_error(zip_file_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087919"></a>

## zip_file_get_external_attributes

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 406 · prototype

```
ZIP_EXTERN int zip_file_get_external_attributes(zip_t * _Nonnull,zip_uint64_t,zip_flags_t,zip_uint8_t * _Nullable,zip_uint32_t * _Nullable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087920"></a>

## zip_file_is_seekable

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 407 · prototype

```
ZIP_EXTERN int zip_file_is_seekable(zip_file_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087921"></a>

## zip_file_rename

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 408 · prototype

```
ZIP_EXTERN int zip_file_rename(zip_t * _Nonnull,zip_uint64_t,const char * _Nonnull,zip_flags_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087922"></a>

## zip_file_replace

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 409 · prototype

```
ZIP_EXTERN int zip_file_replace(zip_t * _Nonnull,zip_uint64_t,zip_source_t * _Nonnull,zip_flags_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087923"></a>

## zip_file_set_comment

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 410 · prototype

```
ZIP_EXTERN int zip_file_set_comment(zip_t * _Nonnull,zip_uint64_t,const char * _Nullable,zip_uint16_t,zip_flags_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087924"></a>

## zip_file_set_dostime

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 411 · prototype

```
ZIP_EXTERN int zip_file_set_dostime(zip_t * _Nonnull,zip_uint64_t,zip_uint16_t,zip_uint16_t,zip_flags_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087925"></a>

## zip_file_set_encryption

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 412 · prototype

```
ZIP_EXTERN int zip_file_set_encryption(zip_t * _Nonnull,zip_uint64_t,zip_uint16_t,const char * _Nullable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087926"></a>

## zip_file_set_external_attributes

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 413 · prototype

```
ZIP_EXTERN int zip_file_set_external_attributes(zip_t * _Nonnull,zip_uint64_t,zip_flags_t,zip_uint8_t,zip_uint32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087927"></a>

## zip_file_set_mtime

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 414 · prototype

```
ZIP_EXTERN int zip_file_set_mtime(zip_t * _Nonnull,zip_uint64_t,time_t,zip_flags_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087928"></a>

## zip_file_strerror

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 415 · prototype

```
ZIP_EXTERN const char * _Nonnull zip_file_strerror(zip_file_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087929"></a>

## zip_fopen

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 416 · prototype

```
ZIP_EXTERN zip_file_t * _Nullable zip_fopen(zip_t * _Nonnull,const char * _Nonnull,zip_flags_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087930"></a>

## zip_fopen_encrypted

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 417 · prototype

```
ZIP_EXTERN zip_file_t * _Nullable zip_fopen_encrypted(zip_t * _Nonnull,const char * _Nonnull,zip_flags_t,const char * _Nullable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087931"></a>

## zip_fopen_index

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 418 · prototype

```
ZIP_EXTERN zip_file_t * _Nullable zip_fopen_index(zip_t * _Nonnull,zip_uint64_t,zip_flags_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087932"></a>

## zip_fopen_index_encrypted

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 419 · prototype

```
ZIP_EXTERN zip_file_t * _Nullable zip_fopen_index_encrypted(zip_t * _Nonnull,zip_uint64_t,zip_flags_t,const char * _Nullable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087933"></a>

## zip_fread

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 420 · prototype

```
ZIP_EXTERN zip_int64_t zip_fread(zip_file_t * _Nonnull,void * _Nonnull,zip_uint64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087934"></a>

## zip_fseek

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 421 · prototype

```
ZIP_EXTERN zip_int8_t zip_fseek(zip_file_t * _Nonnull,zip_int64_t,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087935"></a>

## zip_ftell

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 422 · prototype

```
ZIP_EXTERN zip_int64_t zip_ftell(zip_file_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087936"></a>

## zip_get_archive_comment

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 423 · prototype

```
ZIP_EXTERN const char * _Nullable zip_get_archive_comment(zip_t * _Nonnull,int * _Nullable,zip_flags_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087937"></a>

## zip_get_archive_flag

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 424 · prototype

```
ZIP_EXTERN int zip_get_archive_flag(zip_t * _Nonnull,zip_flags_t,zip_flags_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087938"></a>

## zip_get_name

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 425 · prototype

```
ZIP_EXTERN const char * _Nullable zip_get_name(zip_t * _Nonnull,zip_uint64_t,zip_flags_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087939"></a>

## zip_get_num_entries

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 426 · prototype

```
ZIP_EXTERN zip_int64_t zip_get_num_entries(zip_t * _Nonnull,zip_flags_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087940"></a>

## zip_libzip_version

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 427 · prototype

```
ZIP_EXTERN const char * _Nonnull zip_libzip_version(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087941"></a>

## zip_name_locate

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 428 · prototype

```
ZIP_EXTERN zip_int64_t zip_name_locate(zip_t * _Nonnull,const char * _Nonnull,zip_flags_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087942"></a>

## zip_open

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 429 · prototype

```
ZIP_EXTERN zip_t * _Nullable zip_open(const char * _Nonnull,int,int * _Nullable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087943"></a>

## zip_open_from_source

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 430 · prototype

```
ZIP_EXTERN zip_t * _Nullable zip_open_from_source(zip_source_t * _Nonnull,int,zip_error_t * _Nullable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087944"></a>

## zip_register_progress_callback_with_state

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 431 · prototype

```
ZIP_EXTERN int zip_register_progress_callback_with_state(zip_t * _Nonnull,double,zip_progress_callback _Nullable,void (* _Nullable)(void * _Nullable),void * _Nullable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087945"></a>

## zip_register_cancel_callback_with_state

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 432 · prototype

```
ZIP_EXTERN int zip_register_cancel_callback_with_state(zip_t * _Nonnull,zip_cancel_callback _Nullable,void (* _Nullable)(void * _Nullable),void * _Nullable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087946"></a>

## zip_set_archive_comment

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 433 · prototype

```
ZIP_EXTERN int zip_set_archive_comment(zip_t * _Nonnull,const char * _Nullable,zip_uint16_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087947"></a>

## zip_set_archive_flag

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 434 · prototype

```
ZIP_EXTERN int zip_set_archive_flag(zip_t * _Nonnull,zip_flags_t,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087948"></a>

## zip_set_default_password

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 435 · prototype

```
ZIP_EXTERN int zip_set_default_password(zip_t * _Nonnull,const char * _Nullable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087949"></a>

## zip_set_file_compression

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 436 · prototype

```
ZIP_EXTERN int zip_set_file_compression(zip_t * _Nonnull,zip_uint64_t,zip_int32_t,zip_uint32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087950"></a>

## zip_source_begin_write

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 437 · prototype

```
ZIP_EXTERN int zip_source_begin_write(zip_source_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087951"></a>

## zip_source_begin_write_cloning

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 438 · prototype

```
ZIP_EXTERN int zip_source_begin_write_cloning(zip_source_t * _Nonnull,zip_uint64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087952"></a>

## zip_source_buffer

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 439 · prototype

```
ZIP_EXTERN zip_source_t * _Nullable zip_source_buffer(zip_t * _Nonnull,const void * _Nullable,zip_uint64_t,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087953"></a>

## zip_source_buffer_create

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 440 · prototype

```
ZIP_EXTERN zip_source_t * _Nullable zip_source_buffer_create(const void * _Nullable,zip_uint64_t,int,zip_error_t * _Nullable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087954"></a>

## zip_source_buffer_fragment

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 441 · prototype

```
ZIP_EXTERN zip_source_t * _Nullable zip_source_buffer_fragment(zip_t * _Nonnull,const zip_buffer_fragment_t * _Nonnull,zip_uint64_t,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087955"></a>

## zip_source_buffer_fragment_create

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 442 · prototype

```
ZIP_EXTERN zip_source_t * _Nullable zip_source_buffer_fragment_create(const zip_buffer_fragment_t * _Nullable,zip_uint64_t,int,zip_error_t * _Nullable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087956"></a>

## zip_source_close

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 443 · prototype

```
ZIP_EXTERN int zip_source_close(zip_source_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087957"></a>

## zip_source_commit_write

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 444 · prototype

```
ZIP_EXTERN int zip_source_commit_write(zip_source_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087958"></a>

## zip_source_error

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 445 · prototype

```
ZIP_EXTERN zip_error_t * _Nonnull zip_source_error(zip_source_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087959"></a>

## zip_source_file

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 446 · prototype

```
ZIP_EXTERN zip_source_t * _Nullable zip_source_file(zip_t * _Nonnull,const char * _Nonnull,zip_uint64_t,zip_int64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087960"></a>

## zip_source_file_create

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 447 · prototype

```
ZIP_EXTERN zip_source_t * _Nullable zip_source_file_create(const char * _Nonnull,zip_uint64_t,zip_int64_t,zip_error_t * _Nullable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087961"></a>

## zip_source_filep

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 448 · prototype

```
ZIP_EXTERN zip_source_t * _Nullable zip_source_filep(zip_t * _Nonnull,FILE * _Nonnull,zip_uint64_t,zip_int64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087962"></a>

## zip_source_filep_create

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 449 · prototype

```
ZIP_EXTERN zip_source_t * _Nullable zip_source_filep_create(FILE * _Nonnull,zip_uint64_t,zip_int64_t,zip_error_t * _Nullable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087963"></a>

## zip_source_free

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 450 · prototype

```
ZIP_EXTERN void zip_source_free(zip_source_t * _Nullable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087964"></a>

## zip_source_function

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 451 · prototype

```
ZIP_EXTERN zip_source_t * _Nullable zip_source_function(zip_t * _Nonnull,zip_source_callback _Nonnull,void * _Nullable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087965"></a>

## zip_source_function_create

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 452 · prototype

```
ZIP_EXTERN zip_source_t * _Nullable zip_source_function_create(zip_source_callback _Nonnull,void * _Nullable,zip_error_t * _Nullable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087966"></a>

## zip_source_get_file_attributes

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 453 · prototype

```
ZIP_EXTERN int zip_source_get_file_attributes(zip_source_t * _Nonnull,zip_file_attributes_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087967"></a>

## zip_source_is_deleted

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 454 · prototype

```
ZIP_EXTERN int zip_source_is_deleted(zip_source_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087968"></a>

## zip_source_keep

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 455 · prototype

```
ZIP_EXTERN void zip_source_keep(zip_source_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087969"></a>

## zip_source_make_command_bitmap

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 456 · prototype

```
ZIP_EXTERN zip_int64_t zip_source_make_command_bitmap(zip_source_cmd_t,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087970"></a>

## zip_source_open

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 457 · prototype

```
ZIP_EXTERN int zip_source_open(zip_source_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087971"></a>

## zip_source_read

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 458 · prototype

```
ZIP_EXTERN zip_int64_t zip_source_read(zip_source_t * _Nonnull,void * _Nonnull,zip_uint64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087972"></a>

## zip_source_rollback_write

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 459 · prototype

```
ZIP_EXTERN void zip_source_rollback_write(zip_source_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087973"></a>

## zip_source_seek

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 460 · prototype

```
ZIP_EXTERN int zip_source_seek(zip_source_t * _Nonnull,zip_int64_t,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087974"></a>

## zip_source_seek_compute_offset

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 461 · prototype

```
ZIP_EXTERN zip_int64_t zip_source_seek_compute_offset(zip_uint64_t,zip_uint64_t,void * _Nonnull,zip_uint64_t,zip_error_t * _Nullable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087975"></a>

## zip_source_seek_write

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 462 · prototype

```
ZIP_EXTERN int zip_source_seek_write(zip_source_t * _Nonnull,zip_int64_t,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087976"></a>

## zip_source_stat

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 463 · prototype

```
ZIP_EXTERN int zip_source_stat(zip_source_t * _Nonnull,zip_stat_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087977"></a>

## zip_source_tell

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 464 · prototype

```
ZIP_EXTERN zip_int64_t zip_source_tell(zip_source_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087978"></a>

## zip_source_tell_write

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 465 · prototype

```
ZIP_EXTERN zip_int64_t zip_source_tell_write(zip_source_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087979"></a>

## zip_source_win32a

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 467 · prototype

```
ZIP_EXTERN zip_source_t * zip_source_win32a(zip_t *,const char *,zip_uint64_t,zip_int64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087980"></a>

## zip_source_win32a_create

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 468 · prototype

```
ZIP_EXTERN zip_source_t * zip_source_win32a_create(const char *,zip_uint64_t,zip_int64_t,zip_error_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087981"></a>

## zip_source_win32handle

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 469 · prototype

```
ZIP_EXTERN zip_source_t * zip_source_win32handle(zip_t *,void *,zip_uint64_t,zip_int64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087982"></a>

## zip_source_win32handle_create

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 470 · prototype

```
ZIP_EXTERN zip_source_t * zip_source_win32handle_create(void *,zip_uint64_t,zip_int64_t,zip_error_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087983"></a>

## zip_source_win32w

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 471 · prototype

```
ZIP_EXTERN zip_source_t * zip_source_win32w(zip_t *,const wchar_t *,zip_uint64_t,zip_int64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087984"></a>

## zip_source_win32w_create

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 472 · prototype

```
ZIP_EXTERN zip_source_t * zip_source_win32w_create(const wchar_t *,zip_uint64_t,zip_int64_t,zip_error_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087985"></a>

## zip_source_window_create

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 474 · prototype

```
ZIP_EXTERN zip_source_t * _Nullable zip_source_window_create(zip_source_t * _Nonnull,zip_uint64_t,zip_int64_t,zip_error_t * _Nullable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087986"></a>

## zip_source_write

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 475 · prototype

```
ZIP_EXTERN zip_int64_t zip_source_write(zip_source_t * _Nonnull,const void * _Nullable,zip_uint64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087987"></a>

## zip_source_zip

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 476 · prototype

```
ZIP_EXTERN zip_source_t * _Nullable zip_source_zip(zip_t * _Nonnull,zip_t * _Nonnull,zip_uint64_t,zip_flags_t,zip_uint64_t,zip_int64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087988"></a>

## zip_source_zip_create

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 477 · prototype

```
ZIP_EXTERN zip_source_t * _Nullable zip_source_zip_create(zip_t * _Nonnull,zip_uint64_t,zip_flags_t,zip_uint64_t,zip_int64_t,zip_error_t * _Nullable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087989"></a>

## zip_stat

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 478 · prototype

```
ZIP_EXTERN int zip_stat(zip_t * _Nonnull,const char * _Nonnull,zip_flags_t,zip_stat_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087990"></a>

## zip_stat_index

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 479 · prototype

```
ZIP_EXTERN int zip_stat_index(zip_t * _Nonnull,zip_uint64_t,zip_flags_t,zip_stat_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087991"></a>

## zip_stat_init

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 480 · prototype

```
ZIP_EXTERN void zip_stat_init(zip_stat_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087992"></a>

## zip_strerror

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 481 · prototype

```
ZIP_EXTERN const char * _Nonnull zip_strerror(zip_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087993"></a>

## zip_unchange

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 482 · prototype

```
ZIP_EXTERN int zip_unchange(zip_t * _Nonnull,zip_uint64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087994"></a>

## zip_unchange_all

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 483 · prototype

```
ZIP_EXTERN int zip_unchange_all(zip_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087995"></a>

## zip_unchange_archive

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 484 · prototype

```
ZIP_EXTERN int zip_unchange_archive(zip_t * _Nonnull)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087996"></a>

## zip_compression_method_supported

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 485 · prototype

```
ZIP_EXTERN int zip_compression_method_supported(zip_int32_t method,int compress)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087997"></a>

## zip_encryption_method_supported

Source/ThirdParty/libzip/1.9.2/include/libzip/zip.h, строка 486 · prototype

```
ZIP_EXTERN int zip_encryption_method_supported(zip_uint16_t method,int encode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087998"></a>

## mi_atomic_yield

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 69 · prototype

```
void mi_atomic_yield(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2087999"></a>

## mi_atomic_addi

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 70 · prototype

```
intptr_t mi_atomic_addi(_Atomic (intptr_t)* p,intptr_t add)
```

[Разбор связанной реализации](symbols-2089.md#sym-2088017)

<a id="sym-2088000"></a>

## mi_atomic_subi

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 71 · prototype

```
intptr_t mi_atomic_subi(_Atomic (intptr_t)* p,intptr_t sub)
```

[Разбор связанной реализации](symbols-2089.md#sym-2088018)

