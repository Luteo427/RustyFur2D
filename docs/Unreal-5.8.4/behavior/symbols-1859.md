# Записи 1858001–1859000

[По модулям](README.md) · [Предыдущий том](symbols-1858.md) · [Следующий том](symbols-1860.md)

<a id="sym-1858001"></a>

## EVP_PKEY_set1_DH

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1028 · prototype

```
int EVP_PKEY_set1_DH(EVP_PKEY * pkey,struct dh_st * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858002"></a>

## EVP_PKEY_get0_DH

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1029 · prototype

```
struct:dh_st * EVP_PKEY_get0_DH(EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858003"></a>

## EVP_PKEY_get1_DH

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1030 · prototype

```
struct:dh_st * EVP_PKEY_get1_DH(EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858004"></a>

## EVP_PKEY_set1_EC_KEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1034 · prototype

```
int EVP_PKEY_set1_EC_KEY(EVP_PKEY * pkey,struct ec_key_st * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858005"></a>

## EVP_PKEY_get0_EC_KEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1035 · prototype

```
struct:ec_key_st * EVP_PKEY_get0_EC_KEY(EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858006"></a>

## EVP_PKEY_get1_EC_KEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1036 · prototype

```
struct:ec_key_st * EVP_PKEY_get1_EC_KEY(EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858007"></a>

## EVP_PKEY_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1039 · prototype

```
EVP_PKEY * EVP_PKEY_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858008"></a>

## EVP_PKEY_up_ref

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1040 · prototype

```
int EVP_PKEY_up_ref(EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858009"></a>

## EVP_PKEY_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1041 · prototype

```
void EVP_PKEY_free(EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858010"></a>

## d2i_PublicKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1043 · prototype

```
EVP_PKEY * d2i_PublicKey(int type,EVP_PKEY ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858011"></a>

## i2d_PublicKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1045 · prototype

```
int i2d_PublicKey(EVP_PKEY * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858012"></a>

## d2i_PrivateKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1047 · prototype

```
EVP_PKEY * d2i_PrivateKey(int type,EVP_PKEY ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858013"></a>

## d2i_AutoPrivateKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1049 · prototype

```
EVP_PKEY * d2i_AutoPrivateKey(EVP_PKEY ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858014"></a>

## i2d_PrivateKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1051 · prototype

```
int i2d_PrivateKey(EVP_PKEY * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858015"></a>

## EVP_PKEY_copy_parameters

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1053 · prototype

```
int EVP_PKEY_copy_parameters(EVP_PKEY * to,const EVP_PKEY * from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858016"></a>

## EVP_PKEY_missing_parameters

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1054 · prototype

```
int EVP_PKEY_missing_parameters(const EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858017"></a>

## EVP_PKEY_save_parameters

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1055 · prototype

```
int EVP_PKEY_save_parameters(EVP_PKEY * pkey,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858018"></a>

## EVP_PKEY_cmp_parameters

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1056 · prototype

```
int EVP_PKEY_cmp_parameters(const EVP_PKEY * a,const EVP_PKEY * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858019"></a>

## EVP_PKEY_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1058 · prototype

```
int EVP_PKEY_cmp(const EVP_PKEY * a,const EVP_PKEY * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858020"></a>

## EVP_PKEY_print_public

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1060 · prototype

```
int EVP_PKEY_print_public(BIO * out,const EVP_PKEY * pkey,int indent,ASN1_PCTX * pctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858021"></a>

## EVP_PKEY_print_private

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1062 · prototype

```
int EVP_PKEY_print_private(BIO * out,const EVP_PKEY * pkey,int indent,ASN1_PCTX * pctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858022"></a>

## EVP_PKEY_print_params

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1064 · prototype

```
int EVP_PKEY_print_params(BIO * out,const EVP_PKEY * pkey,int indent,ASN1_PCTX * pctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858023"></a>

## EVP_PKEY_get_default_digest_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1067 · prototype

```
int EVP_PKEY_get_default_digest_nid(EVP_PKEY * pkey,int * pnid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858024"></a>

## EVP_PKEY_set1_tls_encodedpoint

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1069 · prototype

```
int EVP_PKEY_set1_tls_encodedpoint(EVP_PKEY * pkey,const unsigned char * pt,size_t ptlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858025"></a>

## EVP_PKEY_get1_tls_encodedpoint

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1071 · prototype

```
size_t EVP_PKEY_get1_tls_encodedpoint(EVP_PKEY * pkey,unsigned char ** ppt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858026"></a>

## EVP_CIPHER_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1073 · prototype

```
int EVP_CIPHER_type(const EVP_CIPHER * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858027"></a>

## EVP_CIPHER_param_to_asn1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1076 · prototype

```
int EVP_CIPHER_param_to_asn1(EVP_CIPHER_CTX * c,ASN1_TYPE * type)
```

Комментарий исходника

```
calls methods
```

<a id="sym-1858028"></a>

## EVP_CIPHER_asn1_to_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1077 · prototype

```
int EVP_CIPHER_asn1_to_param(EVP_CIPHER_CTX * c,ASN1_TYPE * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858029"></a>

## EVP_CIPHER_set_asn1_iv

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1080 · prototype

```
int EVP_CIPHER_set_asn1_iv(EVP_CIPHER_CTX * c,ASN1_TYPE * type)
```

Комментарий исходника

```
These are used by EVP_CIPHER methods
```

<a id="sym-1858030"></a>

## EVP_CIPHER_get_asn1_iv

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1081 · prototype

```
int EVP_CIPHER_get_asn1_iv(EVP_CIPHER_CTX * c,ASN1_TYPE * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858031"></a>

## PKCS5_PBE_keyivgen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1084 · prototype

```
int PKCS5_PBE_keyivgen(EVP_CIPHER_CTX * ctx,const char * pass,int passlen,ASN1_TYPE * param,const EVP_CIPHER * cipher,const EVP_MD * md,int en_de)
```

Комментарий исходника

```
PKCS5 password based encryption
```

<a id="sym-1858032"></a>

## PKCS5_PBKDF2_HMAC_SHA1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1087 · prototype

```
int PKCS5_PBKDF2_HMAC_SHA1(const char * pass,int passlen,const unsigned char * salt,int saltlen,int iter,int keylen,unsigned char * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858033"></a>

## PKCS5_PBKDF2_HMAC

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1090 · prototype

```
int PKCS5_PBKDF2_HMAC(const char * pass,int passlen,const unsigned char * salt,int saltlen,int iter,const EVP_MD * digest,int keylen,unsigned char * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858034"></a>

## PKCS5_v2_PBE_keyivgen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1093 · prototype

```
int PKCS5_v2_PBE_keyivgen(EVP_CIPHER_CTX * ctx,const char * pass,int passlen,ASN1_TYPE * param,const EVP_CIPHER * cipher,const EVP_MD * md,int en_de)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858035"></a>

## EVP_PBE_scrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1098 · prototype

```
int EVP_PBE_scrypt(const char * pass,size_t passlen,const unsigned char * salt,size_t saltlen,uint64_t N,uint64_t r,uint64_t p,uint64_t maxmem,unsigned char * key,size_t keylen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858036"></a>

## PKCS5_v2_scrypt_keyivgen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1103 · prototype

```
int PKCS5_v2_scrypt_keyivgen(EVP_CIPHER_CTX * ctx,const char * pass,int passlen,ASN1_TYPE * param,const EVP_CIPHER * c,const EVP_MD * md,int en_de)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858037"></a>

## PKCS5_PBE_add

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1108 · prototype

```
void PKCS5_PBE_add(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858038"></a>

## EVP_PBE_CipherInit

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1110 · prototype

```
int EVP_PBE_CipherInit(ASN1_OBJECT * pbe_obj,const char * pass,int passlen,ASN1_TYPE * param,EVP_CIPHER_CTX * ctx,int en_de)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858039"></a>

## EVP_PBE_alg_add_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1122 · prototype

```
int EVP_PBE_alg_add_type(int pbe_type,int pbe_nid,int cipher_nid,int md_nid,EVP_PBE_KEYGEN * keygen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858040"></a>

## EVP_PBE_alg_add

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1124 · prototype

```
int EVP_PBE_alg_add(int nid,const EVP_CIPHER * cipher,const EVP_MD * md,EVP_PBE_KEYGEN * keygen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858041"></a>

## EVP_PBE_find

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1126 · prototype

```
int EVP_PBE_find(int type,int pbe_nid,int * pcnid,int * pmnid,EVP_PBE_KEYGEN ** pkeygen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858042"></a>

## EVP_PBE_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1128 · prototype

```
void EVP_PBE_cleanup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858043"></a>

## EVP_PBE_get

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1129 · prototype

```
int EVP_PBE_get(int * ptype,int * ppbe_nid,size_t num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858044"></a>

## EVP_PKEY_asn1_get_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1145 · prototype

```
int EVP_PKEY_asn1_get_count(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858045"></a>

## EVP_PKEY_asn1_get0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1146 · prototype

```
const EVP_PKEY_ASN1_METHOD * EVP_PKEY_asn1_get0(int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858046"></a>

## EVP_PKEY_asn1_find

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1147 · prototype

```
const EVP_PKEY_ASN1_METHOD * EVP_PKEY_asn1_find(ENGINE ** pe,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858047"></a>

## EVP_PKEY_asn1_find_str

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1148 · prototype

```
const EVP_PKEY_ASN1_METHOD * EVP_PKEY_asn1_find_str(ENGINE ** pe,const char * str,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858048"></a>

## EVP_PKEY_asn1_add0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1150 · prototype

```
int EVP_PKEY_asn1_add0(const EVP_PKEY_ASN1_METHOD * ameth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858049"></a>

## EVP_PKEY_asn1_add_alias

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1151 · prototype

```
int EVP_PKEY_asn1_add_alias(int to,int from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858050"></a>

## EVP_PKEY_asn1_get0_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1152 · prototype

```
int EVP_PKEY_asn1_get0_info(int * ppkey_id,int * pkey_base_id,int * ppkey_flags,const char ** pinfo,const char ** ppem_str,const EVP_PKEY_ASN1_METHOD * ameth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858051"></a>

## EVP_PKEY_get0_asn1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1157 · prototype

```
const EVP_PKEY_ASN1_METHOD * EVP_PKEY_get0_asn1(const EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858052"></a>

## EVP_PKEY_asn1_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1158 · prototype

```
EVP_PKEY_ASN1_METHOD * EVP_PKEY_asn1_new(int id,int flags,const char * pem_str,const char * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858053"></a>

## EVP_PKEY_asn1_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1161 · prototype

```
void EVP_PKEY_asn1_copy(EVP_PKEY_ASN1_METHOD * dst,const EVP_PKEY_ASN1_METHOD * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858054"></a>

## EVP_PKEY_asn1_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1163 · prototype

```
void EVP_PKEY_asn1_free(EVP_PKEY_ASN1_METHOD * ameth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858055"></a>

## EVP_PKEY_asn1_set_public

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1164 · prototype

```
void EVP_PKEY_asn1_set_public(EVP_PKEY_ASN1_METHOD * ameth,int (* pub_decode)(EVP_PKEY * pk,X509_PUBKEY * pub),int (* pub_encode)(X509_PUBKEY * pub,const EVP_PKEY * pk),int (* pub_cmp)(const EVP_PKEY * a,const EVP_PKEY * b),int (* pub_print)(BIO * out,const EVP_PKEY * pkey,int indent,ASN1_PCTX * pctx),int (* pkey_size)(const EVP_PKEY * pk),int (* pkey_bits)(const EVP_PKEY * pk))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858056"></a>

## EVP_PKEY_asn1_set_private

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1176 · prototype

```
void EVP_PKEY_asn1_set_private(EVP_PKEY_ASN1_METHOD * ameth,int (* priv_decode)(EVP_PKEY * pk,const PKCS8_PRIV_KEY_INFO * p8inf),int (* priv_encode)(PKCS8_PRIV_KEY_INFO * p8,const EVP_PKEY * pk),int (* priv_print)(BIO * out,const EVP_PKEY * pkey,int indent,ASN1_PCTX * pctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858057"></a>

## EVP_PKEY_asn1_set_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1186 · prototype

```
void EVP_PKEY_asn1_set_param(EVP_PKEY_ASN1_METHOD * ameth,int (* param_decode)(EVP_PKEY * pkey,const unsigned char ** pder,int derlen),int (* param_encode)(const EVP_PKEY * pkey,unsigned char ** pder),int (* param_missing)(const EVP_PKEY * pk),int (* param_copy)(EVP_PKEY * to,const EVP_PKEY * from),int (* param_cmp)(const EVP_PKEY * a,const EVP_PKEY * b),int (* param_print)(BIO * out,const EVP_PKEY * pkey,int indent,ASN1_PCTX * pctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858058"></a>

## EVP_PKEY_asn1_set_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1202 · prototype

```
void EVP_PKEY_asn1_set_free(EVP_PKEY_ASN1_METHOD * ameth,void (* pkey_free)(EVP_PKEY * pkey))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858059"></a>

## EVP_PKEY_asn1_set_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1204 · prototype

```
void EVP_PKEY_asn1_set_ctrl(EVP_PKEY_ASN1_METHOD * ameth,int (* pkey_ctrl)(EVP_PKEY * pkey,int op,long arg1,void * arg2))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858060"></a>

## EVP_PKEY_asn1_set_item

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1207 · prototype

```
void EVP_PKEY_asn1_set_item(EVP_PKEY_ASN1_METHOD * ameth,int (* item_verify)(EVP_MD_CTX * ctx,const ASN1_ITEM * it,void * asn,X509_ALGOR * a,ASN1_BIT_STRING * sig,EVP_PKEY * pkey),int (* item_sign)(EVP_MD_CTX * ctx,const ASN1_ITEM * it,void * asn,X509_ALGOR * alg1,X509_ALGOR * alg2,ASN1_BIT_STRING * sig))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858061"></a>

## EVP_PKEY_asn1_set_siginf

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1221 · prototype

```
void EVP_PKEY_asn1_set_siginf(EVP_PKEY_ASN1_METHOD * ameth,int (* siginf_set)(X509_SIG_INFO * siginf,const X509_ALGOR * alg,const ASN1_STRING * sig))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858062"></a>

## EVP_PKEY_asn1_set_check

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1226 · prototype

```
void EVP_PKEY_asn1_set_check(EVP_PKEY_ASN1_METHOD * ameth,int (* pkey_check)(const EVP_PKEY * pk))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858063"></a>

## EVP_PKEY_asn1_set_public_check

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1229 · prototype

```
void EVP_PKEY_asn1_set_public_check(EVP_PKEY_ASN1_METHOD * ameth,int (* pkey_pub_check)(const EVP_PKEY * pk))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858064"></a>

## EVP_PKEY_asn1_set_param_check

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1232 · prototype

```
void EVP_PKEY_asn1_set_param_check(EVP_PKEY_ASN1_METHOD * ameth,int (* pkey_param_check)(const EVP_PKEY * pk))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858065"></a>

## EVP_PKEY_asn1_set_set_priv_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1235 · prototype

```
void EVP_PKEY_asn1_set_set_priv_key(EVP_PKEY_ASN1_METHOD * ameth,int (* set_priv_key)(EVP_PKEY * pk,const unsigned char * priv,size_t len))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858066"></a>

## EVP_PKEY_asn1_set_set_pub_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1240 · prototype

```
void EVP_PKEY_asn1_set_set_pub_key(EVP_PKEY_ASN1_METHOD * ameth,int (* set_pub_key)(EVP_PKEY * pk,const unsigned char * pub,size_t len))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858067"></a>

## EVP_PKEY_asn1_set_get_priv_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1244 · prototype

```
void EVP_PKEY_asn1_set_get_priv_key(EVP_PKEY_ASN1_METHOD * ameth,int (* get_priv_key)(const EVP_PKEY * pk,unsigned char * priv,size_t * len))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858068"></a>

## EVP_PKEY_asn1_set_get_pub_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1248 · prototype

```
void EVP_PKEY_asn1_set_get_pub_key(EVP_PKEY_ASN1_METHOD * ameth,int (* get_pub_key)(const EVP_PKEY * pk,unsigned char * pub,size_t * len))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858069"></a>

## EVP_PKEY_asn1_set_security_bits

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1253 · prototype

```
void EVP_PKEY_asn1_set_security_bits(EVP_PKEY_ASN1_METHOD * ameth,int (* pkey_security_bits)(const EVP_PKEY * pk))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858070"></a>

## EVP_PKEY_meth_find

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1327 · prototype

```
const EVP_PKEY_METHOD * EVP_PKEY_meth_find(int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858071"></a>

## EVP_PKEY_meth_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1328 · prototype

```
EVP_PKEY_METHOD * EVP_PKEY_meth_new(int id,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858072"></a>

## EVP_PKEY_meth_get0_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1329 · prototype

```
void EVP_PKEY_meth_get0_info(int * ppkey_id,int * pflags,const EVP_PKEY_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858073"></a>

## EVP_PKEY_meth_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1331 · prototype

```
void EVP_PKEY_meth_copy(EVP_PKEY_METHOD * dst,const EVP_PKEY_METHOD * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858074"></a>

## EVP_PKEY_meth_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1332 · prototype

```
void EVP_PKEY_meth_free(EVP_PKEY_METHOD * pmeth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858075"></a>

## EVP_PKEY_meth_add0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1333 · prototype

```
int EVP_PKEY_meth_add0(const EVP_PKEY_METHOD * pmeth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858076"></a>

## EVP_PKEY_meth_remove

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1334 · prototype

```
int EVP_PKEY_meth_remove(const EVP_PKEY_METHOD * pmeth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858077"></a>

## EVP_PKEY_meth_get_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1335 · prototype

```
size_t EVP_PKEY_meth_get_count(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858078"></a>

## EVP_PKEY_meth_get0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1336 · prototype

```
const EVP_PKEY_METHOD * EVP_PKEY_meth_get0(size_t idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858079"></a>

## EVP_PKEY_CTX_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1338 · prototype

```
EVP_PKEY_CTX * EVP_PKEY_CTX_new(EVP_PKEY * pkey,ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858080"></a>

## EVP_PKEY_CTX_new_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1339 · prototype

```
EVP_PKEY_CTX * EVP_PKEY_CTX_new_id(int id,ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858081"></a>

## EVP_PKEY_CTX_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1340 · prototype

```
EVP_PKEY_CTX * EVP_PKEY_CTX_dup(EVP_PKEY_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858082"></a>

## EVP_PKEY_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1341 · prototype

```
void EVP_PKEY_CTX_free(EVP_PKEY_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858083"></a>

## EVP_PKEY_CTX_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1343 · prototype

```
int EVP_PKEY_CTX_ctrl(EVP_PKEY_CTX * ctx,int keytype,int optype,int cmd,int p1,void * p2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858084"></a>

## EVP_PKEY_CTX_ctrl_str

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1345 · prototype

```
int EVP_PKEY_CTX_ctrl_str(EVP_PKEY_CTX * ctx,const char * type,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858085"></a>

## EVP_PKEY_CTX_ctrl_uint64

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1347 · prototype

```
int EVP_PKEY_CTX_ctrl_uint64(EVP_PKEY_CTX * ctx,int keytype,int optype,int cmd,uint64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858086"></a>

## EVP_PKEY_CTX_str2ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1350 · prototype

```
int EVP_PKEY_CTX_str2ctrl(EVP_PKEY_CTX * ctx,int cmd,const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858087"></a>

## EVP_PKEY_CTX_hex2ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1351 · prototype

```
int EVP_PKEY_CTX_hex2ctrl(EVP_PKEY_CTX * ctx,int cmd,const char * hex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858088"></a>

## EVP_PKEY_CTX_md

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1353 · prototype

```
int EVP_PKEY_CTX_md(EVP_PKEY_CTX * ctx,int optype,int cmd,const char * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858089"></a>

## EVP_PKEY_CTX_get_operation

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1355 · prototype

```
int EVP_PKEY_CTX_get_operation(EVP_PKEY_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858090"></a>

## EVP_PKEY_CTX_set0_keygen_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1356 · prototype

```
void EVP_PKEY_CTX_set0_keygen_info(EVP_PKEY_CTX * ctx,int * dat,int datlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858091"></a>

## EVP_PKEY_new_mac_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1358 · prototype

```
EVP_PKEY * EVP_PKEY_new_mac_key(int type,ENGINE * e,const unsigned char * key,int keylen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858092"></a>

## EVP_PKEY_new_raw_private_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1360 · prototype

```
EVP_PKEY * EVP_PKEY_new_raw_private_key(int type,ENGINE * e,const unsigned char * priv,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858093"></a>

## EVP_PKEY_new_raw_public_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1363 · prototype

```
EVP_PKEY * EVP_PKEY_new_raw_public_key(int type,ENGINE * e,const unsigned char * pub,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858094"></a>

## EVP_PKEY_get_raw_private_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1366 · prototype

```
int EVP_PKEY_get_raw_private_key(const EVP_PKEY * pkey,unsigned char * priv,size_t * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858095"></a>

## EVP_PKEY_get_raw_public_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1368 · prototype

```
int EVP_PKEY_get_raw_public_key(const EVP_PKEY * pkey,unsigned char * pub,size_t * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858096"></a>

## EVP_PKEY_new_CMAC_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1371 · prototype

```
EVP_PKEY * EVP_PKEY_new_CMAC_key(ENGINE * e,const unsigned char * priv,size_t len,const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858097"></a>

## EVP_PKEY_CTX_set_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1374 · prototype

```
void EVP_PKEY_CTX_set_data(EVP_PKEY_CTX * ctx,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858098"></a>

## EVP_PKEY_CTX_get_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1375 · prototype

```
void * EVP_PKEY_CTX_get_data(EVP_PKEY_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858099"></a>

## EVP_PKEY_CTX_get0_pkey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1376 · prototype

```
EVP_PKEY * EVP_PKEY_CTX_get0_pkey(EVP_PKEY_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858100"></a>

## EVP_PKEY_CTX_get0_peerkey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1378 · prototype

```
EVP_PKEY * EVP_PKEY_CTX_get0_peerkey(EVP_PKEY_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858101"></a>

## EVP_PKEY_CTX_set_app_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1380 · prototype

```
void EVP_PKEY_CTX_set_app_data(EVP_PKEY_CTX * ctx,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858102"></a>

## EVP_PKEY_CTX_get_app_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1381 · prototype

```
void * EVP_PKEY_CTX_get_app_data(EVP_PKEY_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858103"></a>

## EVP_PKEY_sign_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1383 · prototype

```
int EVP_PKEY_sign_init(EVP_PKEY_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858104"></a>

## EVP_PKEY_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1384 · prototype

```
int EVP_PKEY_sign(EVP_PKEY_CTX * ctx,unsigned char * sig,size_t * siglen,const unsigned char * tbs,size_t tbslen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858105"></a>

## EVP_PKEY_verify_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1387 · prototype

```
int EVP_PKEY_verify_init(EVP_PKEY_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858106"></a>

## EVP_PKEY_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1388 · prototype

```
int EVP_PKEY_verify(EVP_PKEY_CTX * ctx,const unsigned char * sig,size_t siglen,const unsigned char * tbs,size_t tbslen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858107"></a>

## EVP_PKEY_verify_recover_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1391 · prototype

```
int EVP_PKEY_verify_recover_init(EVP_PKEY_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858108"></a>

## EVP_PKEY_verify_recover

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1392 · prototype

```
int EVP_PKEY_verify_recover(EVP_PKEY_CTX * ctx,unsigned char * rout,size_t * routlen,const unsigned char * sig,size_t siglen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858109"></a>

## EVP_PKEY_encrypt_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1395 · prototype

```
int EVP_PKEY_encrypt_init(EVP_PKEY_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858110"></a>

## EVP_PKEY_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1396 · prototype

```
int EVP_PKEY_encrypt(EVP_PKEY_CTX * ctx,unsigned char * out,size_t * outlen,const unsigned char * in,size_t inlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858111"></a>

## EVP_PKEY_decrypt_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1399 · prototype

```
int EVP_PKEY_decrypt_init(EVP_PKEY_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858112"></a>

## EVP_PKEY_decrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1400 · prototype

```
int EVP_PKEY_decrypt(EVP_PKEY_CTX * ctx,unsigned char * out,size_t * outlen,const unsigned char * in,size_t inlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858113"></a>

## EVP_PKEY_derive_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1404 · prototype

```
int EVP_PKEY_derive_init(EVP_PKEY_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858114"></a>

## EVP_PKEY_derive_set_peer

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1405 · prototype

```
int EVP_PKEY_derive_set_peer(EVP_PKEY_CTX * ctx,EVP_PKEY * peer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858115"></a>

## EVP_PKEY_derive

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1406 · prototype

```
int EVP_PKEY_derive(EVP_PKEY_CTX * ctx,unsigned char * key,size_t * keylen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858116"></a>

## EVP_PKEY_paramgen_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1410 · prototype

```
int EVP_PKEY_paramgen_init(EVP_PKEY_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858117"></a>

## EVP_PKEY_paramgen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1411 · prototype

```
int EVP_PKEY_paramgen(EVP_PKEY_CTX * ctx,EVP_PKEY ** ppkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858118"></a>

## EVP_PKEY_keygen_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1412 · prototype

```
int EVP_PKEY_keygen_init(EVP_PKEY_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858119"></a>

## EVP_PKEY_keygen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1413 · prototype

```
int EVP_PKEY_keygen(EVP_PKEY_CTX * ctx,EVP_PKEY ** ppkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858120"></a>

## EVP_PKEY_check

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1414 · prototype

```
int EVP_PKEY_check(EVP_PKEY_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858121"></a>

## EVP_PKEY_public_check

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1415 · prototype

```
int EVP_PKEY_public_check(EVP_PKEY_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858122"></a>

## EVP_PKEY_param_check

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1416 · prototype

```
int EVP_PKEY_param_check(EVP_PKEY_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858123"></a>

## EVP_PKEY_CTX_set_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1418 · prototype

```
void EVP_PKEY_CTX_set_cb(EVP_PKEY_CTX * ctx,EVP_PKEY_gen_cb * cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858124"></a>

## EVP_PKEY_CTX_get_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1419 · prototype

```
EVP_PKEY_gen_cb * EVP_PKEY_CTX_get_cb(EVP_PKEY_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858125"></a>

## EVP_PKEY_CTX_get_keygen_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1421 · prototype

```
int EVP_PKEY_CTX_get_keygen_info(EVP_PKEY_CTX * ctx,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858126"></a>

## EVP_PKEY_meth_set_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1423 · prototype

```
void EVP_PKEY_meth_set_init(EVP_PKEY_METHOD * pmeth,int (* init)(EVP_PKEY_CTX * ctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858127"></a>

## EVP_PKEY_meth_set_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1426 · prototype

```
void EVP_PKEY_meth_set_copy(EVP_PKEY_METHOD * pmeth,int (* copy)(EVP_PKEY_CTX * dst,EVP_PKEY_CTX * src))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858128"></a>

## EVP_PKEY_meth_set_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1430 · prototype

```
void EVP_PKEY_meth_set_cleanup(EVP_PKEY_METHOD * pmeth,void (* cleanup)(EVP_PKEY_CTX * ctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858129"></a>

## EVP_PKEY_meth_set_paramgen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1433 · prototype

```
void EVP_PKEY_meth_set_paramgen(EVP_PKEY_METHOD * pmeth,int (* paramgen_init)(EVP_PKEY_CTX * ctx),int (* paramgen)(EVP_PKEY_CTX * ctx,EVP_PKEY * pkey))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858130"></a>

## EVP_PKEY_meth_set_keygen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1438 · prototype

```
void EVP_PKEY_meth_set_keygen(EVP_PKEY_METHOD * pmeth,int (* keygen_init)(EVP_PKEY_CTX * ctx),int (* keygen)(EVP_PKEY_CTX * ctx,EVP_PKEY * pkey))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858131"></a>

## EVP_PKEY_meth_set_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1443 · prototype

```
void EVP_PKEY_meth_set_sign(EVP_PKEY_METHOD * pmeth,int (* sign_init)(EVP_PKEY_CTX * ctx),int (* sign)(EVP_PKEY_CTX * ctx,unsigned char * sig,size_t * siglen,const unsigned char * tbs,size_t tbslen))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858132"></a>

## EVP_PKEY_meth_set_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1450 · prototype

```
void EVP_PKEY_meth_set_verify(EVP_PKEY_METHOD * pmeth,int (* verify_init)(EVP_PKEY_CTX * ctx),int (* verify)(EVP_PKEY_CTX * ctx,const unsigned char * sig,size_t siglen,const unsigned char * tbs,size_t tbslen))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858133"></a>

## EVP_PKEY_meth_set_verify_recover

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1458 · prototype

```
void EVP_PKEY_meth_set_verify_recover(EVP_PKEY_METHOD * pmeth,int (* verify_recover_init)(EVP_PKEY_CTX * ctx),int (* verify_recover)(EVP_PKEY_CTX * ctx,unsigned char * sig,size_t * siglen,const unsigned char * tbs,size_t tbslen))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858134"></a>

## EVP_PKEY_meth_set_signctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1470 · prototype

```
void EVP_PKEY_meth_set_signctx(EVP_PKEY_METHOD * pmeth,int (* signctx_init)(EVP_PKEY_CTX * ctx,EVP_MD_CTX * mctx),int (* signctx)(EVP_PKEY_CTX * ctx,unsigned char * sig,size_t * siglen,EVP_MD_CTX * mctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858135"></a>

## EVP_PKEY_meth_set_verifyctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1478 · prototype

```
void EVP_PKEY_meth_set_verifyctx(EVP_PKEY_METHOD * pmeth,int (* verifyctx_init)(EVP_PKEY_CTX * ctx,EVP_MD_CTX * mctx),int (* verifyctx)(EVP_PKEY_CTX * ctx,const unsigned char * sig,int siglen,EVP_MD_CTX * mctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858136"></a>

## EVP_PKEY_meth_set_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1486 · prototype

```
void EVP_PKEY_meth_set_encrypt(EVP_PKEY_METHOD * pmeth,int (* encrypt_init)(EVP_PKEY_CTX * ctx),int (* encryptfn)(EVP_PKEY_CTX * ctx,unsigned char * out,size_t * outlen,const unsigned char * in,size_t inlen))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858137"></a>

## EVP_PKEY_meth_set_decrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1494 · prototype

```
void EVP_PKEY_meth_set_decrypt(EVP_PKEY_METHOD * pmeth,int (* decrypt_init)(EVP_PKEY_CTX * ctx),int (* decrypt)(EVP_PKEY_CTX * ctx,unsigned char * out,size_t * outlen,const unsigned char * in,size_t inlen))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858138"></a>

## EVP_PKEY_meth_set_derive

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1502 · prototype

```
void EVP_PKEY_meth_set_derive(EVP_PKEY_METHOD * pmeth,int (* derive_init)(EVP_PKEY_CTX * ctx),int (* derive)(EVP_PKEY_CTX * ctx,unsigned char * key,size_t * keylen))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858139"></a>

## EVP_PKEY_meth_set_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1508 · prototype

```
void EVP_PKEY_meth_set_ctrl(EVP_PKEY_METHOD * pmeth,int (* ctrl)(EVP_PKEY_CTX * ctx,int type,int p1,void * p2),int (* ctrl_str)(EVP_PKEY_CTX * ctx,const char * type,const char * value))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858140"></a>

## EVP_PKEY_meth_set_digestsign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1515 · prototype

```
void EVP_PKEY_meth_set_digestsign(EVP_PKEY_METHOD * pmeth,int (* digestsign)(EVP_MD_CTX * ctx,unsigned char * sig,size_t * siglen,const unsigned char * tbs,size_t tbslen))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858141"></a>

## EVP_PKEY_meth_set_digestverify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1522 · prototype

```
void EVP_PKEY_meth_set_digestverify(EVP_PKEY_METHOD * pmeth,int (* digestverify)(EVP_MD_CTX * ctx,const unsigned char * sig,size_t siglen,const unsigned char * tbs,size_t tbslen))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858142"></a>

## EVP_PKEY_meth_set_check

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1529 · prototype

```
void EVP_PKEY_meth_set_check(EVP_PKEY_METHOD * pmeth,int (* check)(EVP_PKEY * pkey))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858143"></a>

## EVP_PKEY_meth_set_public_check

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1532 · prototype

```
void EVP_PKEY_meth_set_public_check(EVP_PKEY_METHOD * pmeth,int (* check)(EVP_PKEY * pkey))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858144"></a>

## EVP_PKEY_meth_set_param_check

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1535 · prototype

```
void EVP_PKEY_meth_set_param_check(EVP_PKEY_METHOD * pmeth,int (* check)(EVP_PKEY * pkey))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858145"></a>

## EVP_PKEY_meth_set_digest_custom

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1538 · prototype

```
void EVP_PKEY_meth_set_digest_custom(EVP_PKEY_METHOD * pmeth,int (* digest_custom)(EVP_PKEY_CTX * ctx,EVP_MD_CTX * mctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858146"></a>

## EVP_PKEY_meth_get_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1542 · prototype

```
void EVP_PKEY_meth_get_init(const EVP_PKEY_METHOD * pmeth,int (** pinit)(EVP_PKEY_CTX * ctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858147"></a>

## EVP_PKEY_meth_get_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1545 · prototype

```
void EVP_PKEY_meth_get_copy(const EVP_PKEY_METHOD * pmeth,int (** pcopy)(EVP_PKEY_CTX * dst,EVP_PKEY_CTX * src))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858148"></a>

## EVP_PKEY_meth_get_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1549 · prototype

```
void EVP_PKEY_meth_get_cleanup(const EVP_PKEY_METHOD * pmeth,void (** pcleanup)(EVP_PKEY_CTX * ctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858149"></a>

## EVP_PKEY_meth_get_paramgen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1552 · prototype

```
void EVP_PKEY_meth_get_paramgen(const EVP_PKEY_METHOD * pmeth,int (** pparamgen_init)(EVP_PKEY_CTX * ctx),int (** pparamgen)(EVP_PKEY_CTX * ctx,EVP_PKEY * pkey))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858150"></a>

## EVP_PKEY_meth_get_keygen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1557 · prototype

```
void EVP_PKEY_meth_get_keygen(const EVP_PKEY_METHOD * pmeth,int (** pkeygen_init)(EVP_PKEY_CTX * ctx),int (** pkeygen)(EVP_PKEY_CTX * ctx,EVP_PKEY * pkey))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858151"></a>

## EVP_PKEY_meth_get_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1562 · prototype

```
void EVP_PKEY_meth_get_sign(const EVP_PKEY_METHOD * pmeth,int (** psign_init)(EVP_PKEY_CTX * ctx),int (** psign)(EVP_PKEY_CTX * ctx,unsigned char * sig,size_t * siglen,const unsigned char * tbs,size_t tbslen))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858152"></a>

## EVP_PKEY_meth_get_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1569 · prototype

```
void EVP_PKEY_meth_get_verify(const EVP_PKEY_METHOD * pmeth,int (** pverify_init)(EVP_PKEY_CTX * ctx),int (** pverify)(EVP_PKEY_CTX * ctx,const unsigned char * sig,size_t siglen,const unsigned char * tbs,size_t tbslen))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858153"></a>

## EVP_PKEY_meth_get_verify_recover

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1577 · prototype

```
void EVP_PKEY_meth_get_verify_recover(const EVP_PKEY_METHOD * pmeth,int (** pverify_recover_init)(EVP_PKEY_CTX * ctx),int (** pverify_recover)(EVP_PKEY_CTX * ctx,unsigned char * sig,size_t * siglen,const unsigned char * tbs,size_t tbslen))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858154"></a>

## EVP_PKEY_meth_get_signctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1589 · prototype

```
void EVP_PKEY_meth_get_signctx(const EVP_PKEY_METHOD * pmeth,int (** psignctx_init)(EVP_PKEY_CTX * ctx,EVP_MD_CTX * mctx),int (** psignctx)(EVP_PKEY_CTX * ctx,unsigned char * sig,size_t * siglen,EVP_MD_CTX * mctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858155"></a>

## EVP_PKEY_meth_get_verifyctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1597 · prototype

```
void EVP_PKEY_meth_get_verifyctx(const EVP_PKEY_METHOD * pmeth,int (** pverifyctx_init)(EVP_PKEY_CTX * ctx,EVP_MD_CTX * mctx),int (** pverifyctx)(EVP_PKEY_CTX * ctx,const unsigned char * sig,int siglen,EVP_MD_CTX * mctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858156"></a>

## EVP_PKEY_meth_get_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1605 · prototype

```
void EVP_PKEY_meth_get_encrypt(const EVP_PKEY_METHOD * pmeth,int (** pencrypt_init)(EVP_PKEY_CTX * ctx),int (** pencryptfn)(EVP_PKEY_CTX * ctx,unsigned char * out,size_t * outlen,const unsigned char * in,size_t inlen))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858157"></a>

## EVP_PKEY_meth_get_decrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1613 · prototype

```
void EVP_PKEY_meth_get_decrypt(const EVP_PKEY_METHOD * pmeth,int (** pdecrypt_init)(EVP_PKEY_CTX * ctx),int (** pdecrypt)(EVP_PKEY_CTX * ctx,unsigned char * out,size_t * outlen,const unsigned char * in,size_t inlen))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858158"></a>

## EVP_PKEY_meth_get_derive

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1621 · prototype

```
void EVP_PKEY_meth_get_derive(const EVP_PKEY_METHOD * pmeth,int (** pderive_init)(EVP_PKEY_CTX * ctx),int (** pderive)(EVP_PKEY_CTX * ctx,unsigned char * key,size_t * keylen))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858159"></a>

## EVP_PKEY_meth_get_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1627 · prototype

```
void EVP_PKEY_meth_get_ctrl(const EVP_PKEY_METHOD * pmeth,int (** pctrl)(EVP_PKEY_CTX * ctx,int type,int p1,void * p2),int (** pctrl_str)(EVP_PKEY_CTX * ctx,const char * type,const char * value))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858160"></a>

## EVP_PKEY_meth_get_digestsign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1634 · prototype

```
void EVP_PKEY_meth_get_digestsign(EVP_PKEY_METHOD * pmeth,int (** digestsign)(EVP_MD_CTX * ctx,unsigned char * sig,size_t * siglen,const unsigned char * tbs,size_t tbslen))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858161"></a>

## EVP_PKEY_meth_get_digestverify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1641 · prototype

```
void EVP_PKEY_meth_get_digestverify(EVP_PKEY_METHOD * pmeth,int (** digestverify)(EVP_MD_CTX * ctx,const unsigned char * sig,size_t siglen,const unsigned char * tbs,size_t tbslen))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858162"></a>

## EVP_PKEY_meth_get_check

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1648 · prototype

```
void EVP_PKEY_meth_get_check(const EVP_PKEY_METHOD * pmeth,int (** pcheck)(EVP_PKEY * pkey))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858163"></a>

## EVP_PKEY_meth_get_public_check

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1651 · prototype

```
void EVP_PKEY_meth_get_public_check(const EVP_PKEY_METHOD * pmeth,int (** pcheck)(EVP_PKEY * pkey))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858164"></a>

## EVP_PKEY_meth_get_param_check

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1654 · prototype

```
void EVP_PKEY_meth_get_param_check(const EVP_PKEY_METHOD * pmeth,int (** pcheck)(EVP_PKEY * pkey))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858165"></a>

## EVP_PKEY_meth_get_digest_custom

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1657 · prototype

```
void EVP_PKEY_meth_get_digest_custom(EVP_PKEY_METHOD * pmeth,int (** pdigest_custom)(EVP_PKEY_CTX * ctx,EVP_MD_CTX * mctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858166"></a>

## EVP_add_alg_module

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1660 · prototype

```
void EVP_add_alg_module(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858167"></a>

## ERR_load_EVP_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evperr.h, строка 19 · prototype

```
int ERR_load_EVP_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858168"></a>

## HMAC_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/hmac.h, строка 25 · prototype

```
size_t HMAC_size(const HMAC_CTX * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858169"></a>

## HMAC_CTX_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/hmac.h, строка 26 · prototype

```
HMAC_CTX * HMAC_CTX_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858170"></a>

## HMAC_CTX_reset

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/hmac.h, строка 27 · prototype

```
int HMAC_CTX_reset(HMAC_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858171"></a>

## HMAC_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/hmac.h, строка 28 · prototype

```
void HMAC_CTX_free(HMAC_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858172"></a>

## DEPRECATEDIN_1_1_0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/hmac.h, строка 30 · prototype

```
DEPRECATEDIN_1_1_0(__owur int HMAC_Init (HMAC_CTX * ctx,const void * key,int len,const EVP_MD * md))
```

[Одноимённые определения макроса](macros.md#macro-461)

<a id="sym-1858173"></a>

## HMAC_Update

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/hmac.h, строка 35 · prototype

```
int HMAC_Update(HMAC_CTX * ctx,const unsigned char * data,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858174"></a>

## HMAC_Final

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/hmac.h, строка 37 · prototype

```
int HMAC_Final(HMAC_CTX * ctx,unsigned char * md,unsigned int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858175"></a>

## HMAC

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/hmac.h, строка 39 · prototype

```
unsigned char * HMAC(const EVP_MD * evp_md,const void * key,int key_len,const unsigned char * d,size_t n,unsigned char * md,unsigned int * md_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858176"></a>

## HMAC_CTX_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/hmac.h, строка 42 · prototype

```
__owur int HMAC_CTX_copy(HMAC_CTX * dctx,HMAC_CTX * sctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858177"></a>

## HMAC_CTX_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/hmac.h, строка 44 · prototype

```
void HMAC_CTX_set_flags(HMAC_CTX * ctx,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858178"></a>

## HMAC_CTX_get_md

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/hmac.h, строка 45 · prototype

```
const EVP_MD * HMAC_CTX_get_md(const HMAC_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858179"></a>

## IDEA_options

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/idea.h, строка 32 · prototype

```
const char * IDEA_options(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858180"></a>

## IDEA_ecb_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/idea.h, строка 33 · prototype

```
void IDEA_ecb_encrypt(const unsigned char * in,unsigned char * out,IDEA_KEY_SCHEDULE * ks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858181"></a>

## IDEA_set_encrypt_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/idea.h, строка 35 · prototype

```
void IDEA_set_encrypt_key(const unsigned char * key,IDEA_KEY_SCHEDULE * ks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858182"></a>

## IDEA_set_decrypt_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/idea.h, строка 36 · prototype

```
void IDEA_set_decrypt_key(IDEA_KEY_SCHEDULE * ek,IDEA_KEY_SCHEDULE * dk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858183"></a>

## IDEA_cbc_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/idea.h, строка 37 · prototype

```
void IDEA_cbc_encrypt(const unsigned char * in,unsigned char * out,long length,IDEA_KEY_SCHEDULE * ks,unsigned char * iv,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858184"></a>

## IDEA_cfb64_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/idea.h, строка 40 · prototype

```
void IDEA_cfb64_encrypt(const unsigned char * in,unsigned char * out,long length,IDEA_KEY_SCHEDULE * ks,unsigned char * iv,int * num,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858185"></a>

## IDEA_ofb64_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/idea.h, строка 43 · prototype

```
void IDEA_ofb64_encrypt(const unsigned char * in,unsigned char * out,long length,IDEA_KEY_SCHEDULE * ks,unsigned char * iv,int * num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858186"></a>

## IDEA_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/idea.h, строка 46 · prototype

```
void IDEA_encrypt(unsigned long * in,IDEA_KEY_SCHEDULE * ks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858187"></a>

## ERR_load_KDF_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/kdferr.h, строка 21 · prototype

```
int ERR_load_KDF_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858188"></a>

## OPENSSL_LH_error

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/lhash.h, строка 72 · prototype

```
int OPENSSL_LH_error(OPENSSL_LHASH * lh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858189"></a>

## OPENSSL_LH_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/lhash.h, строка 73 · prototype

```
OPENSSL_LHASH * OPENSSL_LH_new(OPENSSL_LH_HASHFUNC h,OPENSSL_LH_COMPFUNC c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858190"></a>

## OPENSSL_LH_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/lhash.h, строка 74 · prototype

```
void OPENSSL_LH_free(OPENSSL_LHASH * lh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858191"></a>

## OPENSSL_LH_insert

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/lhash.h, строка 75 · prototype

```
void * OPENSSL_LH_insert(OPENSSL_LHASH * lh,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858192"></a>

## OPENSSL_LH_delete

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/lhash.h, строка 76 · prototype

```
void * OPENSSL_LH_delete(OPENSSL_LHASH * lh,const void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858193"></a>

## OPENSSL_LH_retrieve

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/lhash.h, строка 77 · prototype

```
void * OPENSSL_LH_retrieve(OPENSSL_LHASH * lh,const void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858194"></a>

## OPENSSL_LH_doall

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/lhash.h, строка 78 · prototype

```
void OPENSSL_LH_doall(OPENSSL_LHASH * lh,OPENSSL_LH_DOALL_FUNC func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858195"></a>

## OPENSSL_LH_doall_arg

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/lhash.h, строка 79 · prototype

```
void OPENSSL_LH_doall_arg(OPENSSL_LHASH * lh,OPENSSL_LH_DOALL_FUNCARG func,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858196"></a>

## OPENSSL_LH_strhash

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/lhash.h, строка 80 · prototype

```
unsigned long OPENSSL_LH_strhash(const char * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858197"></a>

## OPENSSL_LH_num_items

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/lhash.h, строка 81 · prototype

```
unsigned long OPENSSL_LH_num_items(const OPENSSL_LHASH * lh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858198"></a>

## OPENSSL_LH_get_down_load

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/lhash.h, строка 82 · prototype

```
unsigned long OPENSSL_LH_get_down_load(const OPENSSL_LHASH * lh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858199"></a>

## OPENSSL_LH_set_down_load

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/lhash.h, строка 83 · prototype

```
void OPENSSL_LH_set_down_load(OPENSSL_LHASH * lh,unsigned long down_load)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858200"></a>

## OPENSSL_LH_stats

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/lhash.h, строка 86 · prototype

```
void OPENSSL_LH_stats(const OPENSSL_LHASH * lh,FILE * fp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858201"></a>

## OPENSSL_LH_node_stats

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/lhash.h, строка 87 · prototype

```
void OPENSSL_LH_node_stats(const OPENSSL_LHASH * lh,FILE * fp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858202"></a>

## OPENSSL_LH_node_usage_stats

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/lhash.h, строка 88 · prototype

```
void OPENSSL_LH_node_usage_stats(const OPENSSL_LHASH * lh,FILE * fp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858203"></a>

## OPENSSL_LH_stats_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/lhash.h, строка 90 · prototype

```
void OPENSSL_LH_stats_bio(const OPENSSL_LHASH * lh,BIO * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858204"></a>

## OPENSSL_LH_node_stats_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/lhash.h, строка 91 · prototype

```
void OPENSSL_LH_node_stats_bio(const OPENSSL_LHASH * lh,BIO * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858205"></a>

## OPENSSL_LH_node_usage_stats_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/lhash.h, строка 92 · prototype

```
void OPENSSL_LH_node_usage_stats_bio(const OPENSSL_LHASH * lh,BIO * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858206"></a>

## DEFINE_LHASH_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/lhash.h, строка 196 · prototype

```
DEFINE_LHASH_OF(OPENSSL_STRING)
```

[Одноимённые определения макроса](macros.md#macro-421)

<a id="sym-1858207"></a>

## DEFINE_LHASH_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/lhash.h, строка 206 · prototype

```
DEFINE_LHASH_OF(OPENSSL_CSTRING)
```

[Одноимённые определения макроса](macros.md#macro-421)

<a id="sym-1858208"></a>

## MD2_options

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/md2.h, строка 33 · prototype

```
const char * MD2_options(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858209"></a>

## MD2_Init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/md2.h, строка 34 · prototype

```
int MD2_Init(MD2_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858210"></a>

## MD2_Update

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/md2.h, строка 35 · prototype

```
int MD2_Update(MD2_CTX * c,const unsigned char * data,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858211"></a>

## MD2_Final

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/md2.h, строка 36 · prototype

```
int MD2_Final(unsigned char * md,MD2_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858212"></a>

## MD2

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/md2.h, строка 37 · prototype

```
unsigned char * MD2(const unsigned char * d,size_t n,unsigned char * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858213"></a>

## MD4_Init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/md4.h, строка 40 · prototype

```
int MD4_Init(MD4_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858214"></a>

## MD4_Update

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/md4.h, строка 41 · prototype

```
int MD4_Update(MD4_CTX * c,const void * data,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858215"></a>

## MD4_Final

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/md4.h, строка 42 · prototype

```
int MD4_Final(unsigned char * md,MD4_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858216"></a>

## MD4

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/md4.h, строка 43 · prototype

```
unsigned char * MD4(const unsigned char * d,size_t n,unsigned char * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858217"></a>

## MD4_Transform

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/md4.h, строка 44 · prototype

```
void MD4_Transform(MD4_CTX * c,const unsigned char * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858218"></a>

## MD5_Init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/md5.h, строка 40 · prototype

```
int MD5_Init(MD5_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858219"></a>

## MD5_Update

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/md5.h, строка 41 · prototype

```
int MD5_Update(MD5_CTX * c,const void * data,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858220"></a>

## MD5_Final

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/md5.h, строка 42 · prototype

```
int MD5_Final(unsigned char * md,MD5_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858221"></a>

## MD5

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/md5.h, строка 43 · prototype

```
unsigned char * MD5(const unsigned char * d,size_t n,unsigned char * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858222"></a>

## MD5_Transform

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/md5.h, строка 44 · prototype

```
void MD5_Transform(MD5_CTX * c,const unsigned char * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858223"></a>

## MDC2_Init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/mdc2.h, строка 32 · prototype

```
int MDC2_Init(MDC2_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858224"></a>

## MDC2_Update

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/mdc2.h, строка 33 · prototype

```
int MDC2_Update(MDC2_CTX * c,const unsigned char * data,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858225"></a>

## MDC2_Final

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/mdc2.h, строка 34 · prototype

```
int MDC2_Final(unsigned char * md,MDC2_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858226"></a>

## MDC2

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/mdc2.h, строка 35 · prototype

```
unsigned char * MDC2(const unsigned char * d,size_t n,unsigned char * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858227"></a>

## CRYPTO_cbc128_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 34 · prototype

```
void CRYPTO_cbc128_encrypt(const unsigned char * in,unsigned char * out,size_t len,const void * key,unsigned char ivec[16],block128_f block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858228"></a>

## CRYPTO_cbc128_decrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 37 · prototype

```
void CRYPTO_cbc128_decrypt(const unsigned char * in,unsigned char * out,size_t len,const void * key,unsigned char ivec[16],block128_f block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858229"></a>

## CRYPTO_ctr128_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 41 · prototype

```
void CRYPTO_ctr128_encrypt(const unsigned char * in,unsigned char * out,size_t len,const void * key,unsigned char ivec[16],unsigned char ecount_buf[16],unsigned int * num,block128_f block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858230"></a>

## CRYPTO_ctr128_encrypt_ctr32

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 47 · prototype

```
void CRYPTO_ctr128_encrypt_ctr32(const unsigned char * in,unsigned char * out,size_t len,const void * key,unsigned char ivec[16],unsigned char ecount_buf[16],unsigned int * num,ctr128_f ctr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858231"></a>

## CRYPTO_ofb128_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 53 · prototype

```
void CRYPTO_ofb128_encrypt(const unsigned char * in,unsigned char * out,size_t len,const void * key,unsigned char ivec[16],int * num,block128_f block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858232"></a>

## CRYPTO_cfb128_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 58 · prototype

```
void CRYPTO_cfb128_encrypt(const unsigned char * in,unsigned char * out,size_t len,const void * key,unsigned char ivec[16],int * num,int enc,block128_f block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858233"></a>

## CRYPTO_cfb128_8_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 62 · prototype

```
void CRYPTO_cfb128_8_encrypt(const unsigned char * in,unsigned char * out,size_t length,const void * key,unsigned char ivec[16],int * num,int enc,block128_f block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858234"></a>

## CRYPTO_cfb128_1_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 66 · prototype

```
void CRYPTO_cfb128_1_encrypt(const unsigned char * in,unsigned char * out,size_t bits,const void * key,unsigned char ivec[16],int * num,int enc,block128_f block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858235"></a>

## CRYPTO_cts128_encrypt_block

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 71 · prototype

```
size_t CRYPTO_cts128_encrypt_block(const unsigned char * in,unsigned char * out,size_t len,const void * key,unsigned char ivec[16],block128_f block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858236"></a>

## CRYPTO_cts128_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 75 · prototype

```
size_t CRYPTO_cts128_encrypt(const unsigned char * in,unsigned char * out,size_t len,const void * key,unsigned char ivec[16],cbc128_f cbc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858237"></a>

## CRYPTO_cts128_decrypt_block

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 78 · prototype

```
size_t CRYPTO_cts128_decrypt_block(const unsigned char * in,unsigned char * out,size_t len,const void * key,unsigned char ivec[16],block128_f block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858238"></a>

## CRYPTO_cts128_decrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 82 · prototype

```
size_t CRYPTO_cts128_decrypt(const unsigned char * in,unsigned char * out,size_t len,const void * key,unsigned char ivec[16],cbc128_f cbc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858239"></a>

## CRYPTO_nistcts128_encrypt_block

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 86 · prototype

```
size_t CRYPTO_nistcts128_encrypt_block(const unsigned char * in,unsigned char * out,size_t len,const void * key,unsigned char ivec[16],block128_f block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858240"></a>

## CRYPTO_nistcts128_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 91 · prototype

```
size_t CRYPTO_nistcts128_encrypt(const unsigned char * in,unsigned char * out,size_t len,const void * key,unsigned char ivec[16],cbc128_f cbc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858241"></a>

## CRYPTO_nistcts128_decrypt_block

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 94 · prototype

```
size_t CRYPTO_nistcts128_decrypt_block(const unsigned char * in,unsigned char * out,size_t len,const void * key,unsigned char ivec[16],block128_f block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858242"></a>

## CRYPTO_nistcts128_decrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 99 · prototype

```
size_t CRYPTO_nistcts128_decrypt(const unsigned char * in,unsigned char * out,size_t len,const void * key,unsigned char ivec[16],cbc128_f cbc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858243"></a>

## CRYPTO_gcm128_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 105 · prototype

```
GCM128_CONTEXT * CRYPTO_gcm128_new(void * key,block128_f block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858244"></a>

## CRYPTO_gcm128_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 106 · prototype

```
void CRYPTO_gcm128_init(GCM128_CONTEXT * ctx,void * key,block128_f block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858245"></a>

## CRYPTO_gcm128_setiv

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 107 · prototype

```
void CRYPTO_gcm128_setiv(GCM128_CONTEXT * ctx,const unsigned char * iv,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858246"></a>

## CRYPTO_gcm128_aad

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 109 · prototype

```
int CRYPTO_gcm128_aad(GCM128_CONTEXT * ctx,const unsigned char * aad,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858247"></a>

## CRYPTO_gcm128_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 111 · prototype

```
int CRYPTO_gcm128_encrypt(GCM128_CONTEXT * ctx,const unsigned char * in,unsigned char * out,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858248"></a>

## CRYPTO_gcm128_decrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 114 · prototype

```
int CRYPTO_gcm128_decrypt(GCM128_CONTEXT * ctx,const unsigned char * in,unsigned char * out,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858249"></a>

## CRYPTO_gcm128_encrypt_ctr32

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 117 · prototype

```
int CRYPTO_gcm128_encrypt_ctr32(GCM128_CONTEXT * ctx,const unsigned char * in,unsigned char * out,size_t len,ctr128_f stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858250"></a>

## CRYPTO_gcm128_decrypt_ctr32

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 120 · prototype

```
int CRYPTO_gcm128_decrypt_ctr32(GCM128_CONTEXT * ctx,const unsigned char * in,unsigned char * out,size_t len,ctr128_f stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858251"></a>

## CRYPTO_gcm128_finish

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 123 · prototype

```
int CRYPTO_gcm128_finish(GCM128_CONTEXT * ctx,const unsigned char * tag,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858252"></a>

## CRYPTO_gcm128_tag

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 125 · prototype

```
void CRYPTO_gcm128_tag(GCM128_CONTEXT * ctx,unsigned char * tag,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858253"></a>

## CRYPTO_gcm128_release

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 126 · prototype

```
void CRYPTO_gcm128_release(GCM128_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858254"></a>

## CRYPTO_ccm128_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 130 · prototype

```
void CRYPTO_ccm128_init(CCM128_CONTEXT * ctx,unsigned int M,unsigned int L,void * key,block128_f block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858255"></a>

## CRYPTO_ccm128_setiv

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 133 · prototype

```
int CRYPTO_ccm128_setiv(CCM128_CONTEXT * ctx,const unsigned char * nonce,size_t nlen,size_t mlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858256"></a>

## CRYPTO_ccm128_aad

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 135 · prototype

```
void CRYPTO_ccm128_aad(CCM128_CONTEXT * ctx,const unsigned char * aad,size_t alen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858257"></a>

## CRYPTO_ccm128_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 137 · prototype

```
int CRYPTO_ccm128_encrypt(CCM128_CONTEXT * ctx,const unsigned char * inp,unsigned char * out,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858258"></a>

## CRYPTO_ccm128_decrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 139 · prototype

```
int CRYPTO_ccm128_decrypt(CCM128_CONTEXT * ctx,const unsigned char * inp,unsigned char * out,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858259"></a>

## CRYPTO_ccm128_encrypt_ccm64

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 141 · prototype

```
int CRYPTO_ccm128_encrypt_ccm64(CCM128_CONTEXT * ctx,const unsigned char * inp,unsigned char * out,size_t len,ccm128_f stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858260"></a>

## CRYPTO_ccm128_decrypt_ccm64

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 144 · prototype

```
int CRYPTO_ccm128_decrypt_ccm64(CCM128_CONTEXT * ctx,const unsigned char * inp,unsigned char * out,size_t len,ccm128_f stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858261"></a>

## CRYPTO_ccm128_tag

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 147 · prototype

```
size_t CRYPTO_ccm128_tag(CCM128_CONTEXT * ctx,unsigned char * tag,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858262"></a>

## CRYPTO_xts128_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 151 · prototype

```
int CRYPTO_xts128_encrypt(const XTS128_CONTEXT * ctx,const unsigned char iv[16],const unsigned char * inp,unsigned char * out,size_t len,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858263"></a>

## CRYPTO_128_wrap

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 156 · prototype

```
size_t CRYPTO_128_wrap(void * key,const unsigned char * iv,unsigned char * out,const unsigned char * in,size_t inlen,block128_f block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858264"></a>

## CRYPTO_128_unwrap

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 161 · prototype

```
size_t CRYPTO_128_unwrap(void * key,const unsigned char * iv,unsigned char * out,const unsigned char * in,size_t inlen,block128_f block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858265"></a>

## CRYPTO_128_wrap_pad

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 165 · prototype

```
size_t CRYPTO_128_wrap_pad(void * key,const unsigned char * icv,unsigned char * out,const unsigned char * in,size_t inlen,block128_f block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858266"></a>

## CRYPTO_128_unwrap_pad

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 168 · prototype

```
size_t CRYPTO_128_unwrap_pad(void * key,const unsigned char * icv,unsigned char * out,const unsigned char * in,size_t inlen,block128_f block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858267"></a>

## CRYPTO_ocb128_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 182 · prototype

```
OCB128_CONTEXT * CRYPTO_ocb128_new(void * keyenc,void * keydec,block128_f encrypt,block128_f decrypt,ocb128_f stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858268"></a>

## CRYPTO_ocb128_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 185 · prototype

```
int CRYPTO_ocb128_init(OCB128_CONTEXT * ctx,void * keyenc,void * keydec,block128_f encrypt,block128_f decrypt,ocb128_f stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858269"></a>

## CRYPTO_ocb128_copy_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 188 · prototype

```
int CRYPTO_ocb128_copy_ctx(OCB128_CONTEXT * dest,OCB128_CONTEXT * src,void * keyenc,void * keydec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858270"></a>

## CRYPTO_ocb128_setiv

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 190 · prototype

```
int CRYPTO_ocb128_setiv(OCB128_CONTEXT * ctx,const unsigned char * iv,size_t len,size_t taglen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858271"></a>

## CRYPTO_ocb128_aad

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 192 · prototype

```
int CRYPTO_ocb128_aad(OCB128_CONTEXT * ctx,const unsigned char * aad,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858272"></a>

## CRYPTO_ocb128_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 194 · prototype

```
int CRYPTO_ocb128_encrypt(OCB128_CONTEXT * ctx,const unsigned char * in,unsigned char * out,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858273"></a>

## CRYPTO_ocb128_decrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 196 · prototype

```
int CRYPTO_ocb128_decrypt(OCB128_CONTEXT * ctx,const unsigned char * in,unsigned char * out,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858274"></a>

## CRYPTO_ocb128_finish

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 198 · prototype

```
int CRYPTO_ocb128_finish(OCB128_CONTEXT * ctx,const unsigned char * tag,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858275"></a>

## CRYPTO_ocb128_tag

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 200 · prototype

```
int CRYPTO_ocb128_tag(OCB128_CONTEXT * ctx,unsigned char * tag,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858276"></a>

## CRYPTO_ocb128_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/modes.h, строка 201 · prototype

```
void CRYPTO_ocb128_cleanup(OCB128_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858277"></a>

## OBJ_NAME_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 44 · prototype

```
int OBJ_NAME_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858278"></a>

## OBJ_NAME_new_index

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 45 · prototype

```
int OBJ_NAME_new_index(unsigned long (* hash_func)(const char *),int (* cmp_func)(const char *,const char *),void (* free_func)(const char *,int,const char *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858279"></a>

## OBJ_NAME_get

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 48 · prototype

```
const char * OBJ_NAME_get(const char * name,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858280"></a>

## OBJ_NAME_add

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 49 · prototype

```
int OBJ_NAME_add(const char * name,int type,const char * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858281"></a>

## OBJ_NAME_remove

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 50 · prototype

```
int OBJ_NAME_remove(const char * name,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858282"></a>

## OBJ_NAME_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 51 · prototype

```
void OBJ_NAME_cleanup(int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858283"></a>

## OBJ_NAME_do_all

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 52 · prototype

```
void OBJ_NAME_do_all(int type,void (* fn)(const OBJ_NAME *,void * arg),void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858284"></a>

## OBJ_NAME_do_all_sorted

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 54 · prototype

```
void OBJ_NAME_do_all_sorted(int type,void (* fn)(const OBJ_NAME *,void * arg),void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858285"></a>

## OBJ_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 58 · prototype

```
ASN1_OBJECT * OBJ_dup(const ASN1_OBJECT * o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858286"></a>

## OBJ_nid2obj

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 59 · prototype

```
ASN1_OBJECT * OBJ_nid2obj(int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858287"></a>

## OBJ_nid2ln

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 60 · prototype

```
const char * OBJ_nid2ln(int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858288"></a>

## OBJ_nid2sn

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 61 · prototype

```
const char * OBJ_nid2sn(int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858289"></a>

## OBJ_obj2nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 62 · prototype

```
int OBJ_obj2nid(const ASN1_OBJECT * o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858290"></a>

## OBJ_txt2obj

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 63 · prototype

```
ASN1_OBJECT * OBJ_txt2obj(const char * s,int no_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858291"></a>

## OBJ_obj2txt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 64 · prototype

```
int OBJ_obj2txt(char * buf,int buf_len,const ASN1_OBJECT * a,int no_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858292"></a>

## OBJ_txt2nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 65 · prototype

```
int OBJ_txt2nid(const char * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858293"></a>

## OBJ_ln2nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 66 · prototype

```
int OBJ_ln2nid(const char * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858294"></a>

## OBJ_sn2nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 67 · prototype

```
int OBJ_sn2nid(const char * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858295"></a>

## OBJ_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 68 · prototype

```
int OBJ_cmp(const ASN1_OBJECT * a,const ASN1_OBJECT * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858296"></a>

## OBJ_bsearch_

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 69 · prototype

```
const void * OBJ_bsearch_(const void * key,const void * base,int num,int size,int (* cmp)(const void *,const void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858297"></a>

## OBJ_bsearch_ex_

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 71 · prototype

```
const void * OBJ_bsearch_ex_(const void * key,const void * base,int num,int size,int (* cmp)(const void *,const void *),int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858298"></a>

## OBJ_new_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 155 · prototype

```
int OBJ_new_nid(int num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858299"></a>

## OBJ_add_object

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 156 · prototype

```
int OBJ_add_object(const ASN1_OBJECT * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858300"></a>

## OBJ_create

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 157 · prototype

```
int OBJ_create(const char * oid,const char * sn,const char * ln)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858301"></a>

## OBJ_create_objects

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 161 · prototype

```
int OBJ_create_objects(BIO * in)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858302"></a>

## OBJ_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 163 · prototype

```
size_t OBJ_length(const ASN1_OBJECT * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858303"></a>

## OBJ_get0_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 164 · prototype

```
const unsigned char * OBJ_get0_data(const ASN1_OBJECT * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858304"></a>

## OBJ_find_sigid_algs

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 166 · prototype

```
int OBJ_find_sigid_algs(int signid,int * pdig_nid,int * ppkey_nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858305"></a>

## OBJ_find_sigid_by_algs

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 167 · prototype

```
int OBJ_find_sigid_by_algs(int * psignid,int dig_nid,int pkey_nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858306"></a>

## OBJ_add_sigid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 168 · prototype

```
int OBJ_add_sigid(int signid,int dig_id,int pkey_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858307"></a>

## OBJ_sigid_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objects.h, строка 169 · prototype

```
void OBJ_sigid_free(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858308"></a>

## ERR_load_OBJ_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/objectserr.h, строка 21 · prototype

```
int ERR_load_OBJ_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858309"></a>

## OCSP_CERTID_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 149 · prototype

```
OCSP_CERTID * OCSP_CERTID_dup(OCSP_CERTID * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858310"></a>

## OCSP_sendreq_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 151 · prototype

```
OCSP_RESPONSE * OCSP_sendreq_bio(BIO * b,const char * path,OCSP_REQUEST * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858311"></a>

## OCSP_sendreq_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 152 · prototype

```
OCSP_REQ_CTX * OCSP_sendreq_new(BIO * io,const char * path,OCSP_REQUEST * req,int maxline)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858312"></a>

## OCSP_REQ_CTX_nbio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 154 · prototype

```
int OCSP_REQ_CTX_nbio(OCSP_REQ_CTX * rctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858313"></a>

## OCSP_sendreq_nbio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 155 · prototype

```
int OCSP_sendreq_nbio(OCSP_RESPONSE ** presp,OCSP_REQ_CTX * rctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858314"></a>

## OCSP_REQ_CTX_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 156 · prototype

```
OCSP_REQ_CTX * OCSP_REQ_CTX_new(BIO * io,int maxline)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858315"></a>

## OCSP_REQ_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 157 · prototype

```
void OCSP_REQ_CTX_free(OCSP_REQ_CTX * rctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858316"></a>

## OCSP_set_max_response_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 158 · prototype

```
void OCSP_set_max_response_length(OCSP_REQ_CTX * rctx,unsigned long len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858317"></a>

## OCSP_REQ_CTX_i2d

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 159 · prototype

```
int OCSP_REQ_CTX_i2d(OCSP_REQ_CTX * rctx,const ASN1_ITEM * it,ASN1_VALUE * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858318"></a>

## OCSP_REQ_CTX_nbio_d2i

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 161 · prototype

```
int OCSP_REQ_CTX_nbio_d2i(OCSP_REQ_CTX * rctx,ASN1_VALUE ** pval,const ASN1_ITEM * it)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858319"></a>

## OCSP_REQ_CTX_get0_mem_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 163 · prototype

```
BIO * OCSP_REQ_CTX_get0_mem_bio(OCSP_REQ_CTX * rctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858320"></a>

## OCSP_REQ_CTX_http

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 164 · prototype

```
int OCSP_REQ_CTX_http(OCSP_REQ_CTX * rctx,const char * op,const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858321"></a>

## OCSP_REQ_CTX_set1_req

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 165 · prototype

```
int OCSP_REQ_CTX_set1_req(OCSP_REQ_CTX * rctx,OCSP_REQUEST * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858322"></a>

## OCSP_REQ_CTX_add1_header

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 166 · prototype

```
int OCSP_REQ_CTX_add1_header(OCSP_REQ_CTX * rctx,const char * name,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858323"></a>

## OCSP_cert_to_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 169 · prototype

```
OCSP_CERTID * OCSP_cert_to_id(const EVP_MD * dgst,const X509 * subject,const X509 * issuer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858324"></a>

## OCSP_cert_id_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 172 · prototype

```
OCSP_CERTID * OCSP_cert_id_new(const EVP_MD * dgst,const X509_NAME * issuerName,const ASN1_BIT_STRING * issuerKey,const ASN1_INTEGER * serialNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858325"></a>

## OCSP_request_add0_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 177 · prototype

```
OCSP_ONEREQ * OCSP_request_add0_id(OCSP_REQUEST * req,OCSP_CERTID * cid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858326"></a>

## OCSP_request_add1_nonce

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 179 · prototype

```
int OCSP_request_add1_nonce(OCSP_REQUEST * req,unsigned char * val,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858327"></a>

## OCSP_basic_add1_nonce

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 180 · prototype

```
int OCSP_basic_add1_nonce(OCSP_BASICRESP * resp,unsigned char * val,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858328"></a>

## OCSP_check_nonce

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 181 · prototype

```
int OCSP_check_nonce(OCSP_REQUEST * req,OCSP_BASICRESP * bs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858329"></a>

## OCSP_copy_nonce

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 182 · prototype

```
int OCSP_copy_nonce(OCSP_BASICRESP * resp,OCSP_REQUEST * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858330"></a>

## OCSP_request_set1_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 184 · prototype

```
int OCSP_request_set1_name(OCSP_REQUEST * req,X509_NAME * nm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858331"></a>

## OCSP_request_add1_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 185 · prototype

```
int OCSP_request_add1_cert(OCSP_REQUEST * req,X509 * cert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858332"></a>

## OCSP_request_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 187 · prototype

```
int OCSP_request_sign(OCSP_REQUEST * req,X509 * signer,EVP_PKEY * key,const EVP_MD * dgst,STACK_OF (X509)* certs,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858333"></a>

## OCSP_response_status

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 193 · prototype

```
int OCSP_response_status(OCSP_RESPONSE * resp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858334"></a>

## OCSP_response_get1_basic

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 194 · prototype

```
OCSP_BASICRESP * OCSP_response_get1_basic(OCSP_RESPONSE * resp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858335"></a>

## OCSP_resp_get0_signature

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 196 · prototype

```
const ASN1_OCTET_STRING * OCSP_resp_get0_signature(const OCSP_BASICRESP * bs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858336"></a>

## OCSP_resp_get0_tbs_sigalg

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 197 · prototype

```
const X509_ALGOR * OCSP_resp_get0_tbs_sigalg(const OCSP_BASICRESP * bs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858337"></a>

## OCSP_resp_get0_respdata

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 198 · prototype

```
const OCSP_RESPDATA * OCSP_resp_get0_respdata(const OCSP_BASICRESP * bs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858338"></a>

## OCSP_resp_get0_signer

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 199 · prototype

```
int OCSP_resp_get0_signer(OCSP_BASICRESP * bs,X509 ** signer,STACK_OF (X509)* extra_certs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858339"></a>

## OCSP_resp_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 202 · prototype

```
int OCSP_resp_count(OCSP_BASICRESP * bs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858340"></a>

## OCSP_resp_get0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 203 · prototype

```
OCSP_SINGLERESP * OCSP_resp_get0(OCSP_BASICRESP * bs,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858341"></a>

## OCSP_resp_get0_produced_at

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 204 · prototype

```
const ASN1_GENERALIZEDTIME * OCSP_resp_get0_produced_at(const OCSP_BASICRESP * bs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858342"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 205 · prototype

```
const STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858343"></a>

## OCSP_resp_get0_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 206 · prototype

```
int OCSP_resp_get0_id(const OCSP_BASICRESP * bs,const ASN1_OCTET_STRING ** pid,const X509_NAME ** pname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858344"></a>

## OCSP_resp_get1_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 209 · prototype

```
int OCSP_resp_get1_id(const OCSP_BASICRESP * bs,ASN1_OCTET_STRING ** pid,X509_NAME ** pname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858345"></a>

## OCSP_resp_find

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 213 · prototype

```
int OCSP_resp_find(OCSP_BASICRESP * bs,OCSP_CERTID * id,int last)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858346"></a>

## OCSP_single_get0_status

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 214 · prototype

```
int OCSP_single_get0_status(OCSP_SINGLERESP * single,int * reason,ASN1_GENERALIZEDTIME ** revtime,ASN1_GENERALIZEDTIME ** thisupd,ASN1_GENERALIZEDTIME ** nextupd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858347"></a>

## OCSP_resp_find_status

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 218 · prototype

```
int OCSP_resp_find_status(OCSP_BASICRESP * bs,OCSP_CERTID * id,int * status,int * reason,ASN1_GENERALIZEDTIME ** revtime,ASN1_GENERALIZEDTIME ** thisupd,ASN1_GENERALIZEDTIME ** nextupd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858348"></a>

## OCSP_check_validity

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 223 · prototype

```
int OCSP_check_validity(ASN1_GENERALIZEDTIME * thisupd,ASN1_GENERALIZEDTIME * nextupd,long sec,long maxsec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858349"></a>

## OCSP_request_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 226 · prototype

```
int OCSP_request_verify(OCSP_REQUEST * req,STACK_OF (X509)* certs,X509_STORE * store,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858350"></a>

## OCSP_parse_url

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 229 · prototype

```
int OCSP_parse_url(const char * url,char ** phost,char ** pport,char ** ppath,int * pssl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858351"></a>

## OCSP_id_issuer_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 232 · prototype

```
int OCSP_id_issuer_cmp(const OCSP_CERTID * a,const OCSP_CERTID * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858352"></a>

## OCSP_id_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 233 · prototype

```
int OCSP_id_cmp(const OCSP_CERTID * a,const OCSP_CERTID * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858353"></a>

## OCSP_request_onereq_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 235 · prototype

```
int OCSP_request_onereq_count(OCSP_REQUEST * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858354"></a>

## OCSP_request_onereq_get0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 236 · prototype

```
OCSP_ONEREQ * OCSP_request_onereq_get0(OCSP_REQUEST * req,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858355"></a>

## OCSP_onereq_get0_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 237 · prototype

```
OCSP_CERTID * OCSP_onereq_get0_id(OCSP_ONEREQ * one)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858356"></a>

## OCSP_id_get0_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 238 · prototype

```
int OCSP_id_get0_info(ASN1_OCTET_STRING ** piNameHash,ASN1_OBJECT ** pmd,ASN1_OCTET_STRING ** pikeyHash,ASN1_INTEGER ** pserial,OCSP_CERTID * cid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858357"></a>

## OCSP_request_is_signed

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 241 · prototype

```
int OCSP_request_is_signed(OCSP_REQUEST * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858358"></a>

## OCSP_response_create

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 242 · prototype

```
OCSP_RESPONSE * OCSP_response_create(int status,OCSP_BASICRESP * bs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858359"></a>

## OCSP_basic_add1_status

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 243 · prototype

```
OCSP_SINGLERESP * OCSP_basic_add1_status(OCSP_BASICRESP * rsp,OCSP_CERTID * cid,int status,int reason,ASN1_TIME * revtime,ASN1_TIME * thisupd,ASN1_TIME * nextupd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858360"></a>

## OCSP_basic_add1_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 249 · prototype

```
int OCSP_basic_add1_cert(OCSP_BASICRESP * resp,X509 * cert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858361"></a>

## OCSP_basic_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 250 · prototype

```
int OCSP_basic_sign(OCSP_BASICRESP * brsp,X509 * signer,EVP_PKEY * key,const EVP_MD * dgst,STACK_OF (X509)* certs,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858362"></a>

## OCSP_basic_sign_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 253 · prototype

```
int OCSP_basic_sign_ctx(OCSP_BASICRESP * brsp,X509 * signer,EVP_MD_CTX * ctx,STACK_OF (X509)* certs,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858363"></a>

## OCSP_RESPID_set_by_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 256 · prototype

```
int OCSP_RESPID_set_by_name(OCSP_RESPID * respid,X509 * cert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858364"></a>

## OCSP_RESPID_set_by_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 257 · prototype

```
int OCSP_RESPID_set_by_key(OCSP_RESPID * respid,X509 * cert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858365"></a>

## OCSP_RESPID_match

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 258 · prototype

```
int OCSP_RESPID_match(OCSP_RESPID * respid,X509 * cert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858366"></a>

## OCSP_crlID_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 260 · prototype

```
X509_EXTENSION * OCSP_crlID_new(const char * url,long * n,char * tim)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858367"></a>

## OCSP_accept_responses_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 262 · prototype

```
X509_EXTENSION * OCSP_accept_responses_new(char ** oids)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858368"></a>

## OCSP_archive_cutoff_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 264 · prototype

```
X509_EXTENSION * OCSP_archive_cutoff_new(char * tim)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858369"></a>

## OCSP_url_svcloc_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 266 · prototype

```
X509_EXTENSION * OCSP_url_svcloc_new(X509_NAME * issuer,const char ** urls)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858370"></a>

## OCSP_REQUEST_get_ext_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 268 · prototype

```
int OCSP_REQUEST_get_ext_count(OCSP_REQUEST * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858371"></a>

## OCSP_REQUEST_get_ext_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 269 · prototype

```
int OCSP_REQUEST_get_ext_by_NID(OCSP_REQUEST * x,int nid,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858372"></a>

## OCSP_REQUEST_get_ext_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 270 · prototype

```
int OCSP_REQUEST_get_ext_by_OBJ(OCSP_REQUEST * x,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858373"></a>

## OCSP_REQUEST_get_ext_by_critical

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 272 · prototype

```
int OCSP_REQUEST_get_ext_by_critical(OCSP_REQUEST * x,int crit,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858374"></a>

## OCSP_REQUEST_get_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 273 · prototype

```
X509_EXTENSION * OCSP_REQUEST_get_ext(OCSP_REQUEST * x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858375"></a>

## OCSP_REQUEST_delete_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 274 · prototype

```
X509_EXTENSION * OCSP_REQUEST_delete_ext(OCSP_REQUEST * x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858376"></a>

## OCSP_REQUEST_get1_ext_d2i

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 275 · prototype

```
void * OCSP_REQUEST_get1_ext_d2i(OCSP_REQUEST * x,int nid,int * crit,int * idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858377"></a>

## OCSP_REQUEST_add1_ext_i2d

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 277 · prototype

```
int OCSP_REQUEST_add1_ext_i2d(OCSP_REQUEST * x,int nid,void * value,int crit,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858378"></a>

## OCSP_REQUEST_add_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 279 · prototype

```
int OCSP_REQUEST_add_ext(OCSP_REQUEST * x,X509_EXTENSION * ex,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858379"></a>

## OCSP_ONEREQ_get_ext_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 281 · prototype

```
int OCSP_ONEREQ_get_ext_count(OCSP_ONEREQ * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858380"></a>

## OCSP_ONEREQ_get_ext_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 282 · prototype

```
int OCSP_ONEREQ_get_ext_by_NID(OCSP_ONEREQ * x,int nid,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858381"></a>

## OCSP_ONEREQ_get_ext_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 283 · prototype

```
int OCSP_ONEREQ_get_ext_by_OBJ(OCSP_ONEREQ * x,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858382"></a>

## OCSP_ONEREQ_get_ext_by_critical

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 284 · prototype

```
int OCSP_ONEREQ_get_ext_by_critical(OCSP_ONEREQ * x,int crit,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858383"></a>

## OCSP_ONEREQ_get_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 285 · prototype

```
X509_EXTENSION * OCSP_ONEREQ_get_ext(OCSP_ONEREQ * x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858384"></a>

## OCSP_ONEREQ_delete_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 286 · prototype

```
X509_EXTENSION * OCSP_ONEREQ_delete_ext(OCSP_ONEREQ * x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858385"></a>

## OCSP_ONEREQ_get1_ext_d2i

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 287 · prototype

```
void * OCSP_ONEREQ_get1_ext_d2i(OCSP_ONEREQ * x,int nid,int * crit,int * idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858386"></a>

## OCSP_ONEREQ_add1_ext_i2d

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 288 · prototype

```
int OCSP_ONEREQ_add1_ext_i2d(OCSP_ONEREQ * x,int nid,void * value,int crit,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858387"></a>

## OCSP_ONEREQ_add_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 290 · prototype

```
int OCSP_ONEREQ_add_ext(OCSP_ONEREQ * x,X509_EXTENSION * ex,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858388"></a>

## OCSP_BASICRESP_get_ext_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 292 · prototype

```
int OCSP_BASICRESP_get_ext_count(OCSP_BASICRESP * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858389"></a>

## OCSP_BASICRESP_get_ext_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 293 · prototype

```
int OCSP_BASICRESP_get_ext_by_NID(OCSP_BASICRESP * x,int nid,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858390"></a>

## OCSP_BASICRESP_get_ext_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 294 · prototype

```
int OCSP_BASICRESP_get_ext_by_OBJ(OCSP_BASICRESP * x,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858391"></a>

## OCSP_BASICRESP_get_ext_by_critical

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 296 · prototype

```
int OCSP_BASICRESP_get_ext_by_critical(OCSP_BASICRESP * x,int crit,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858392"></a>

## OCSP_BASICRESP_get_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 298 · prototype

```
X509_EXTENSION * OCSP_BASICRESP_get_ext(OCSP_BASICRESP * x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858393"></a>

## OCSP_BASICRESP_delete_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 299 · prototype

```
X509_EXTENSION * OCSP_BASICRESP_delete_ext(OCSP_BASICRESP * x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858394"></a>

## OCSP_BASICRESP_get1_ext_d2i

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 300 · prototype

```
void * OCSP_BASICRESP_get1_ext_d2i(OCSP_BASICRESP * x,int nid,int * crit,int * idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858395"></a>

## OCSP_BASICRESP_add1_ext_i2d

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 302 · prototype

```
int OCSP_BASICRESP_add1_ext_i2d(OCSP_BASICRESP * x,int nid,void * value,int crit,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858396"></a>

## OCSP_BASICRESP_add_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 304 · prototype

```
int OCSP_BASICRESP_add_ext(OCSP_BASICRESP * x,X509_EXTENSION * ex,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858397"></a>

## OCSP_SINGLERESP_get_ext_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 306 · prototype

```
int OCSP_SINGLERESP_get_ext_count(OCSP_SINGLERESP * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858398"></a>

## OCSP_SINGLERESP_get_ext_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 307 · prototype

```
int OCSP_SINGLERESP_get_ext_by_NID(OCSP_SINGLERESP * x,int nid,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858399"></a>

## OCSP_SINGLERESP_get_ext_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 308 · prototype

```
int OCSP_SINGLERESP_get_ext_by_OBJ(OCSP_SINGLERESP * x,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858400"></a>

## OCSP_SINGLERESP_get_ext_by_critical

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 310 · prototype

```
int OCSP_SINGLERESP_get_ext_by_critical(OCSP_SINGLERESP * x,int crit,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858401"></a>

## OCSP_SINGLERESP_get_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 312 · prototype

```
X509_EXTENSION * OCSP_SINGLERESP_get_ext(OCSP_SINGLERESP * x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858402"></a>

## OCSP_SINGLERESP_delete_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 313 · prototype

```
X509_EXTENSION * OCSP_SINGLERESP_delete_ext(OCSP_SINGLERESP * x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858403"></a>

## OCSP_SINGLERESP_get1_ext_d2i

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 314 · prototype

```
void * OCSP_SINGLERESP_get1_ext_d2i(OCSP_SINGLERESP * x,int nid,int * crit,int * idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858404"></a>

## OCSP_SINGLERESP_add1_ext_i2d

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 316 · prototype

```
int OCSP_SINGLERESP_add1_ext_i2d(OCSP_SINGLERESP * x,int nid,void * value,int crit,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858405"></a>

## OCSP_SINGLERESP_add_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 318 · prototype

```
int OCSP_SINGLERESP_add_ext(OCSP_SINGLERESP * x,X509_EXTENSION * ex,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858406"></a>

## OCSP_SINGLERESP_get0_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 319 · prototype

```
const OCSP_CERTID * OCSP_SINGLERESP_get0_id(const OCSP_SINGLERESP * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858407"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 322 · prototype

```
OCSP_SINGLERESP DECLARE_ASN1_FUNCTIONS(OCSP_CERTSTATUS)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1858408"></a>

## OCSP_cert_status_str

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 338 · prototype

```
const char * OCSP_cert_status_str(long s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858409"></a>

## OCSP_crl_reason_str

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 339 · prototype

```
const char * OCSP_crl_reason_str(long s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858410"></a>

## OCSP_REQUEST_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 341 · prototype

```
int OCSP_REQUEST_print(BIO * bp,OCSP_REQUEST * a,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858411"></a>

## OCSP_RESPONSE_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 342 · prototype

```
int OCSP_RESPONSE_print(BIO * bp,OCSP_RESPONSE * o,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858412"></a>

## OCSP_basic_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsp.h, строка 344 · prototype

```
int OCSP_basic_verify(OCSP_BASICRESP * bs,STACK_OF (X509)* certs,X509_STORE * st,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858413"></a>

## ERR_load_OCSP_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ocsperr.h, строка 25 · prototype

```
int ERR_load_OCSP_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858414"></a>

## PEM_get_EVP_CIPHER_INFO

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 233 · prototype

```
int PEM_get_EVP_CIPHER_INFO(char * header,EVP_CIPHER_INFO * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858415"></a>

## PEM_do_header

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 234 · prototype

```
int PEM_do_header(EVP_CIPHER_INFO * cipher,unsigned char * data,long * len,pem_password_cb * callback,void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858416"></a>

## PEM_read_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 237 · prototype

```
int PEM_read_bio(BIO * bp,char ** name,char ** header,unsigned char ** data,long * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858417"></a>

## PEM_read_bio_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 242 · prototype

```
int PEM_read_bio_ex(BIO * bp,char ** name,char ** header,unsigned char ** data,long * len,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858418"></a>

## PEM_bytes_read_bio_secmem

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 244 · prototype

```
int PEM_bytes_read_bio_secmem(unsigned char ** pdata,long * plen,char ** pnm,const char * name,BIO * bp,pem_password_cb * cb,void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858419"></a>

## PEM_write_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 247 · prototype

```
int PEM_write_bio(BIO * bp,const char * name,const char * hdr,const unsigned char * data,long len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858420"></a>

## PEM_bytes_read_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 249 · prototype

```
int PEM_bytes_read_bio(unsigned char ** pdata,long * plen,char ** pnm,const char * name,BIO * bp,pem_password_cb * cb,void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858421"></a>

## PEM_ASN1_read_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 252 · prototype

```
void * PEM_ASN1_read_bio(d2i_of_void * d2i,const char * name,BIO * bp,void ** x,pem_password_cb * cb,void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858422"></a>

## PEM_ASN1_write_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 254 · prototype

```
int PEM_ASN1_write_bio(i2d_of_void * i2d,const char * name,BIO * bp,void * x,const EVP_CIPHER * enc,unsigned char * kstr,int klen,pem_password_cb * cb,void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858423"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 258 · prototype

```
STACK_OF(X509_INFO)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858424"></a>

## PEM_X509_INFO_write_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 260 · prototype

```
int PEM_X509_INFO_write_bio(BIO * bp,X509_INFO * xi,EVP_CIPHER * enc,unsigned char * kstr,int klen,pem_password_cb * cd,void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858425"></a>

## PEM_read

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 265 · prototype

```
int PEM_read(FILE * fp,char ** name,char ** header,unsigned char ** data,long * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858426"></a>

## PEM_write

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 267 · prototype

```
int PEM_write(FILE * fp,const char * name,const char * hdr,const unsigned char * data,long len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858427"></a>

## PEM_ASN1_read

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 269 · prototype

```
void * PEM_ASN1_read(d2i_of_void * d2i,const char * name,FILE * fp,void ** x,pem_password_cb * cb,void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858428"></a>

## PEM_ASN1_write

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 271 · prototype

```
int PEM_ASN1_write(i2d_of_void * i2d,const char * name,FILE * fp,void * x,const EVP_CIPHER * enc,unsigned char * kstr,int klen,pem_password_cb * callback,void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858429"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 274 · prototype

```
STACK_OF(X509_INFO)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858430"></a>

## PEM_SignInit

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 278 · prototype

```
int PEM_SignInit(EVP_MD_CTX * ctx,EVP_MD * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858431"></a>

## PEM_SignUpdate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 279 · prototype

```
int PEM_SignUpdate(EVP_MD_CTX * ctx,unsigned char * d,unsigned int cnt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858432"></a>

## PEM_SignFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 280 · prototype

```
int PEM_SignFinal(EVP_MD_CTX * ctx,unsigned char * sigret,unsigned int * siglen,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858433"></a>

## PEM_def_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 284 · prototype

```
int PEM_def_callback(char * buf,int num,int rwflag,void * userdata)
```

Комментарий исходника

```
The default pem_password_cb that's used internally
```

<a id="sym-1858434"></a>

## PEM_proc_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 285 · prototype

```
void PEM_proc_type(char * buf,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858435"></a>

## PEM_dek_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 286 · prototype

```
void PEM_dek_info(char * buf,const char * type,int len,char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858436"></a>

## DECLARE_PEM_rw

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 290 · prototype

```
DECLARE_PEM_rw(X509,X509)
```

[Одноимённые определения макроса](macros.md#macro-350)

<a id="sym-1858437"></a>

## PEM_write_bio_PKCS8PrivateKey_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 326 · prototype

```
int PEM_write_bio_PKCS8PrivateKey_nid(BIO * bp,EVP_PKEY * x,int nid,char * kstr,int klen,pem_password_cb * cb,void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858438"></a>

## PEM_write_bio_PKCS8PrivateKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 329 · prototype

```
int PEM_write_bio_PKCS8PrivateKey(BIO *,EVP_PKEY *,const EVP_CIPHER *,char *,int,pem_password_cb *,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858439"></a>

## i2d_PKCS8PrivateKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 331 · prototype

```
int i2d_PKCS8PrivateKey_bio(BIO * bp,EVP_PKEY * x,const EVP_CIPHER * enc,char * kstr,int klen,pem_password_cb * cb,void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858440"></a>

## i2d_PKCS8PrivateKey_nid_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 334 · prototype

```
int i2d_PKCS8PrivateKey_nid_bio(BIO * bp,EVP_PKEY * x,int nid,char * kstr,int klen,pem_password_cb * cb,void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858441"></a>

## d2i_PKCS8PrivateKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 337 · prototype

```
EVP_PKEY * d2i_PKCS8PrivateKey_bio(BIO * bp,EVP_PKEY ** x,pem_password_cb * cb,void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858442"></a>

## i2d_PKCS8PrivateKey_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 341 · prototype

```
int i2d_PKCS8PrivateKey_fp(FILE * fp,EVP_PKEY * x,const EVP_CIPHER * enc,char * kstr,int klen,pem_password_cb * cb,void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858443"></a>

## i2d_PKCS8PrivateKey_nid_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 344 · prototype

```
int i2d_PKCS8PrivateKey_nid_fp(FILE * fp,EVP_PKEY * x,int nid,char * kstr,int klen,pem_password_cb * cb,void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858444"></a>

## PEM_write_PKCS8PrivateKey_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 347 · prototype

```
int PEM_write_PKCS8PrivateKey_nid(FILE * fp,EVP_PKEY * x,int nid,char * kstr,int klen,pem_password_cb * cb,void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858445"></a>

## d2i_PKCS8PrivateKey_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 351 · prototype

```
EVP_PKEY * d2i_PKCS8PrivateKey_fp(FILE * fp,EVP_PKEY ** x,pem_password_cb * cb,void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858446"></a>

## PEM_write_PKCS8PrivateKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 354 · prototype

```
int PEM_write_PKCS8PrivateKey(FILE * fp,EVP_PKEY * x,const EVP_CIPHER * enc,char * kstr,int klen,pem_password_cb * cd,void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858447"></a>

## PEM_read_bio_Parameters

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 358 · prototype

```
EVP_PKEY * PEM_read_bio_Parameters(BIO * bp,EVP_PKEY ** x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858448"></a>

## PEM_write_bio_Parameters

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 359 · prototype

```
int PEM_write_bio_Parameters(BIO * bp,EVP_PKEY * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858449"></a>

## b2i_PrivateKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 362 · prototype

```
EVP_PKEY * b2i_PrivateKey(const unsigned char ** in,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858450"></a>

## b2i_PublicKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 363 · prototype

```
EVP_PKEY * b2i_PublicKey(const unsigned char ** in,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858451"></a>

## b2i_PrivateKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 364 · prototype

```
EVP_PKEY * b2i_PrivateKey_bio(BIO * in)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858452"></a>

## b2i_PublicKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 365 · prototype

```
EVP_PKEY * b2i_PublicKey_bio(BIO * in)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858453"></a>

## i2b_PrivateKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 366 · prototype

```
int i2b_PrivateKey_bio(BIO * out,EVP_PKEY * pk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858454"></a>

## i2b_PublicKey_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 367 · prototype

```
int i2b_PublicKey_bio(BIO * out,EVP_PKEY * pk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858455"></a>

## b2i_PVK_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 369 · prototype

```
EVP_PKEY * b2i_PVK_bio(BIO * in,pem_password_cb * cb,void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858456"></a>

## i2b_PVK_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pem.h, строка 370 · prototype

```
int i2b_PVK_bio(BIO * out,EVP_PKEY * pk,int enclevel,pem_password_cb * cb,void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858457"></a>

## ERR_load_PEM_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pemerr.h, строка 21 · prototype

```
int ERR_load_PEM_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858458"></a>

## DEPRECATEDIN_1_1_0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 75 · prototype

```
DEPRECATEDIN_1_1_0(ASN1_TYPE * PKCS12_get_attr (const PKCS12_SAFEBAG * bag,int attr_nid))
```

[Одноимённые определения макроса](macros.md#macro-461)

<a id="sym-1858459"></a>

## PKCS12_mac_present

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 78 · prototype

```
int PKCS12_mac_present(const PKCS12 * p12)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858460"></a>

## PKCS12_get0_mac

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 79 · prototype

```
void PKCS12_get0_mac(const ASN1_OCTET_STRING ** pmac,const X509_ALGOR ** pmacalg,const ASN1_OCTET_STRING ** psalt,const ASN1_INTEGER ** piter,const PKCS12 * p12)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858461"></a>

## PKCS12_SAFEBAG_get0_attr

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 85 · prototype

```
const ASN1_TYPE * PKCS12_SAFEBAG_get0_attr(const PKCS12_SAFEBAG * bag,int attr_nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858462"></a>

## PKCS12_SAFEBAG_get0_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 87 · prototype

```
const ASN1_OBJECT * PKCS12_SAFEBAG_get0_type(const PKCS12_SAFEBAG * bag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858463"></a>

## PKCS12_SAFEBAG_get_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 88 · prototype

```
int PKCS12_SAFEBAG_get_nid(const PKCS12_SAFEBAG * bag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858464"></a>

## PKCS12_SAFEBAG_get_bag_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 89 · prototype

```
int PKCS12_SAFEBAG_get_bag_nid(const PKCS12_SAFEBAG * bag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858465"></a>

## PKCS12_SAFEBAG_get1_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 91 · prototype

```
X509 * PKCS12_SAFEBAG_get1_cert(const PKCS12_SAFEBAG * bag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858466"></a>

## PKCS12_SAFEBAG_get1_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 92 · prototype

```
X509_CRL * PKCS12_SAFEBAG_get1_crl(const PKCS12_SAFEBAG * bag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858467"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 93 · prototype

```
const STACK_OF(PKCS12_SAFEBAG)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858468"></a>

## PKCS12_SAFEBAG_get0_p8inf

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 95 · prototype

```
const PKCS8_PRIV_KEY_INFO * PKCS12_SAFEBAG_get0_p8inf(const PKCS12_SAFEBAG * bag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858469"></a>

## PKCS12_SAFEBAG_get0_pkcs8

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 96 · prototype

```
const X509_SIG * PKCS12_SAFEBAG_get0_pkcs8(const PKCS12_SAFEBAG * bag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858470"></a>

## PKCS12_SAFEBAG_create_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 98 · prototype

```
PKCS12_SAFEBAG * PKCS12_SAFEBAG_create_cert(X509 * x509)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858471"></a>

## PKCS12_SAFEBAG_create_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 99 · prototype

```
PKCS12_SAFEBAG * PKCS12_SAFEBAG_create_crl(X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858472"></a>

## PKCS12_SAFEBAG_create0_p8inf

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 100 · prototype

```
PKCS12_SAFEBAG * PKCS12_SAFEBAG_create0_p8inf(PKCS8_PRIV_KEY_INFO * p8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858473"></a>

## PKCS12_SAFEBAG_create0_pkcs8

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 101 · prototype

```
PKCS12_SAFEBAG * PKCS12_SAFEBAG_create0_pkcs8(X509_SIG * p8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858474"></a>

## PKCS12_SAFEBAG_create_pkcs8_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 102 · prototype

```
PKCS12_SAFEBAG * PKCS12_SAFEBAG_create_pkcs8_encrypt(int pbe_nid,const char * pass,int passlen,unsigned char * salt,int saltlen,int iter,PKCS8_PRIV_KEY_INFO * p8inf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858475"></a>

## PKCS12_item_pack_safebag

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 109 · prototype

```
PKCS12_SAFEBAG * PKCS12_item_pack_safebag(void * obj,const ASN1_ITEM * it,int nid1,int nid2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858476"></a>

## PKCS8_decrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 111 · prototype

```
PKCS8_PRIV_KEY_INFO * PKCS8_decrypt(const X509_SIG * p8,const char * pass,int passlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858477"></a>

## PKCS12_decrypt_skey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 113 · prototype

```
PKCS8_PRIV_KEY_INFO * PKCS12_decrypt_skey(const PKCS12_SAFEBAG * bag,const char * pass,int passlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858478"></a>

## PKCS8_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 115 · prototype

```
X509_SIG * PKCS8_encrypt(int pbe_nid,const EVP_CIPHER * cipher,const char * pass,int passlen,unsigned char * salt,int saltlen,int iter,PKCS8_PRIV_KEY_INFO * p8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858479"></a>

## PKCS8_set0_pbe

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 118 · prototype

```
X509_SIG * PKCS8_set0_pbe(const char * pass,int passlen,PKCS8_PRIV_KEY_INFO * p8inf,X509_ALGOR * pbe)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858480"></a>

## PKCS12_pack_p7data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 120 · prototype

```
PKCS7 * PKCS12_pack_p7data(STACK_OF (PKCS12_SAFEBAG)* sk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858481"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 121 · prototype

```
STACK_OF(PKCS12_SAFEBAG)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858482"></a>

## PKCS12_pack_p7encdata

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 122 · prototype

```
PKCS7 * PKCS12_pack_p7encdata(int pbe_nid,const char * pass,int passlen,unsigned char * salt,int saltlen,int iter,STACK_OF (PKCS12_SAFEBAG)* bags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858483"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 125 · prototype

```
STACK_OF(PKCS12_SAFEBAG)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858484"></a>

## PKCS12_pack_authsafes

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 128 · prototype

```
int PKCS12_pack_authsafes(PKCS12 * p12,STACK_OF (PKCS7)* safes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858485"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 129 · prototype

```
STACK_OF(PKCS7)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858486"></a>

## PKCS12_add_localkeyid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 131 · prototype

```
int PKCS12_add_localkeyid(PKCS12_SAFEBAG * bag,unsigned char * name,int namelen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858487"></a>

## PKCS12_add_friendlyname_asc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 133 · prototype

```
int PKCS12_add_friendlyname_asc(PKCS12_SAFEBAG * bag,const char * name,int namelen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858488"></a>

## PKCS12_add_friendlyname_utf8

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 135 · prototype

```
int PKCS12_add_friendlyname_utf8(PKCS12_SAFEBAG * bag,const char * name,int namelen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858489"></a>

## PKCS12_add_CSPName_asc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 137 · prototype

```
int PKCS12_add_CSPName_asc(PKCS12_SAFEBAG * bag,const char * name,int namelen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858490"></a>

## PKCS12_add_friendlyname_uni

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 139 · prototype

```
int PKCS12_add_friendlyname_uni(PKCS12_SAFEBAG * bag,const unsigned char * name,int namelen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858491"></a>

## PKCS8_add_keyusage

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 141 · prototype

```
int PKCS8_add_keyusage(PKCS8_PRIV_KEY_INFO * p8,int usage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858492"></a>

## PKCS12_get_attr_gen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 142 · prototype

```
ASN1_TYPE * PKCS12_get_attr_gen(const STACK_OF (X509_ATTRIBUTE)* attrs,int attr_nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858493"></a>

## PKCS12_get_friendlyname

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 144 · prototype

```
char * PKCS12_get_friendlyname(PKCS12_SAFEBAG * bag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858494"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 145 · prototype

```
const STACK_OF(X509_ATTRIBUTE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858495"></a>

## PKCS12_pbe_crypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 147 · prototype

```
unsigned char * PKCS12_pbe_crypt(const X509_ALGOR * algor,const char * pass,int passlen,const unsigned char * in,int inlen,unsigned char ** data,int * datalen,int en_de)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858496"></a>

## PKCS12_item_decrypt_d2i

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 152 · prototype

```
void * PKCS12_item_decrypt_d2i(const X509_ALGOR * algor,const ASN1_ITEM * it,const char * pass,int passlen,const ASN1_OCTET_STRING * oct,int zbuf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858497"></a>

## PKCS12_item_i2d_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 155 · prototype

```
ASN1_OCTET_STRING * PKCS12_item_i2d_encrypt(X509_ALGOR * algor,const ASN1_ITEM * it,const char * pass,int passlen,void * obj,int zbuf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858498"></a>

## PKCS12_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 159 · prototype

```
PKCS12 * PKCS12_init(int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858499"></a>

## PKCS12_key_gen_asc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 160 · prototype

```
int PKCS12_key_gen_asc(const char * pass,int passlen,unsigned char * salt,int saltlen,int id,int iter,int n,unsigned char * out,const EVP_MD * md_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858500"></a>

## PKCS12_key_gen_uni

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 163 · prototype

```
int PKCS12_key_gen_uni(unsigned char * pass,int passlen,unsigned char * salt,int saltlen,int id,int iter,int n,unsigned char * out,const EVP_MD * md_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858501"></a>

## PKCS12_key_gen_utf8

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 166 · prototype

```
int PKCS12_key_gen_utf8(const char * pass,int passlen,unsigned char * salt,int saltlen,int id,int iter,int n,unsigned char * out,const EVP_MD * md_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858502"></a>

## PKCS12_PBE_keyivgen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 169 · prototype

```
int PKCS12_PBE_keyivgen(EVP_CIPHER_CTX * ctx,const char * pass,int passlen,ASN1_TYPE * param,const EVP_CIPHER * cipher,const EVP_MD * md_type,int en_de)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858503"></a>

## PKCS12_gen_mac

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 172 · prototype

```
int PKCS12_gen_mac(PKCS12 * p12,const char * pass,int passlen,unsigned char * mac,unsigned int * maclen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858504"></a>

## PKCS12_verify_mac

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 174 · prototype

```
int PKCS12_verify_mac(PKCS12 * p12,const char * pass,int passlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858505"></a>

## PKCS12_set_mac

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 175 · prototype

```
int PKCS12_set_mac(PKCS12 * p12,const char * pass,int passlen,unsigned char * salt,int saltlen,int iter,const EVP_MD * md_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858506"></a>

## PKCS12_setup_mac

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 178 · prototype

```
int PKCS12_setup_mac(PKCS12 * p12,int iter,unsigned char * salt,int saltlen,const EVP_MD * md_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858507"></a>

## OPENSSL_asc2uni

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 180 · prototype

```
unsigned char * OPENSSL_asc2uni(const char * asc,int asclen,unsigned char ** uni,int * unilen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858508"></a>

## OPENSSL_uni2asc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 182 · prototype

```
char * OPENSSL_uni2asc(const unsigned char * uni,int unilen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858509"></a>

## OPENSSL_utf82uni

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 183 · prototype

```
unsigned char * OPENSSL_utf82uni(const char * asc,int asclen,unsigned char ** uni,int * unilen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858510"></a>

## OPENSSL_uni2utf8

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 185 · prototype

```
char * OPENSSL_uni2utf8(const unsigned char * uni,int unilen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858511"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 188 · prototype

```
PKCS12 DECLARE_ASN1_FUNCTIONS(PKCS12_MAC_DATA)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1858512"></a>

## PKCS12_parse

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 196 · prototype

```
int PKCS12_parse(PKCS12 * p12,const char * pass,EVP_PKEY ** pkey,X509 ** cert,STACK_OF (X509)** ca)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858513"></a>

## PKCS12_create

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 198 · prototype

```
PKCS12 * PKCS12_create(const char * pass,const char * name,EVP_PKEY * pkey,X509 * cert,STACK_OF (X509)* ca,int nid_key,int nid_cert,int iter,int mac_iter,int keytype)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858514"></a>

## PKCS12_add_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 202 · prototype

```
PKCS12_SAFEBAG * PKCS12_add_cert(STACK_OF (PKCS12_SAFEBAG)** pbags,X509 * cert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858515"></a>

## PKCS12_add_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 203 · prototype

```
PKCS12_SAFEBAG * PKCS12_add_key(STACK_OF (PKCS12_SAFEBAG)** pbags,EVP_PKEY * key,int key_usage,int iter,int key_nid,const char * pass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858516"></a>

## PKCS12_add_safe

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 206 · prototype

```
int PKCS12_add_safe(STACK_OF (PKCS7)** psafes,STACK_OF (PKCS12_SAFEBAG)* bags,int safe_nid,int iter,const char * pass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858517"></a>

## PKCS12_add_safes

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 208 · prototype

```
PKCS12 * PKCS12_add_safes(STACK_OF (PKCS7)* safes,int p7_nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858518"></a>

## i2d_PKCS12_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 210 · prototype

```
int i2d_PKCS12_bio(BIO * bp,PKCS12 * p12)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858519"></a>

## i2d_PKCS12_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 212 · prototype

```
int i2d_PKCS12_fp(FILE * fp,PKCS12 * p12)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858520"></a>

## d2i_PKCS12_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 214 · prototype

```
PKCS12 * d2i_PKCS12_bio(BIO * bp,PKCS12 ** p12)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858521"></a>

## d2i_PKCS12_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 216 · prototype

```
PKCS12 * d2i_PKCS12_fp(FILE * fp,PKCS12 ** p12)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858522"></a>

## PKCS12_newpass

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12.h, строка 218 · prototype

```
int PKCS12_newpass(PKCS12 * p12,const char * oldpass,const char * newpass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858523"></a>

## ERR_load_PKCS12_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs12err.h, строка 21 · prototype

```
int ERR_load_PKCS12_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858524"></a>

## pkcs7_signer_info_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 41 · prototype

```
pkcs7_signer_info_st::STACK_OF(X509_ATTRIBUTE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858525"></a>

## pkcs7_signer_info_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 44 · prototype

```
pkcs7_signer_info_st::STACK_OF(X509_ATTRIBUTE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858526"></a>

## pkcs7_signed_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 63 · prototype

```
pkcs7_signed_st::STACK_OF(X509_ALGOR)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858527"></a>

## pkcs7_signed_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 64 · prototype

```
pkcs7_signed_st::STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858528"></a>

## pkcs7_signed_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 65 · prototype

```
pkcs7_signed_st::STACK_OF(X509_CRL)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858529"></a>

## pkcs7_signed_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 66 · prototype

```
pkcs7_signed_st::STACK_OF(PKCS7_SIGNER_INFO)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858530"></a>

## pkcs7_enveloped_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 83 · prototype

```
pkcs7_enveloped_st::STACK_OF(PKCS7_RECIP_INFO)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858531"></a>

## pkcs7_signedandenveloped_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 89 · prototype

```
pkcs7_signedandenveloped_st::STACK_OF(X509_ALGOR)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858532"></a>

## pkcs7_signedandenveloped_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 90 · prototype

```
pkcs7_signedandenveloped_st::STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858533"></a>

## pkcs7_signedandenveloped_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 91 · prototype

```
pkcs7_signedandenveloped_st::STACK_OF(X509_CRL)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858534"></a>

## pkcs7_signedandenveloped_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 92 · prototype

```
pkcs7_signedandenveloped_st::STACK_OF(PKCS7_SIGNER_INFO)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858535"></a>

## pkcs7_signedandenveloped_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 94 · prototype

```
pkcs7_signedandenveloped_st::STACK_OF(PKCS7_RECIP_INFO)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858536"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 204 · prototype

```
PKCS7 DECLARE_ASN1_FUNCTIONS(PKCS7_ISSUER_AND_SERIAL)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1858537"></a>

## d2i_PKCS7_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 210 · prototype

```
PKCS7 * d2i_PKCS7_fp(FILE * fp,PKCS7 ** p7)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858538"></a>

## i2d_PKCS7_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 211 · prototype

```
int i2d_PKCS7_fp(FILE * fp,PKCS7 * p7)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858539"></a>

## PKCS7_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 213 · prototype

```
PKCS7 * PKCS7_dup(PKCS7 * p7)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858540"></a>

## d2i_PKCS7_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 214 · prototype

```
PKCS7 * d2i_PKCS7_bio(BIO * bp,PKCS7 ** p7)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858541"></a>

## i2d_PKCS7_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 215 · prototype

```
int i2d_PKCS7_bio(BIO * bp,PKCS7 * p7)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858542"></a>

## i2d_PKCS7_bio_stream

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 216 · prototype

```
int i2d_PKCS7_bio_stream(BIO * out,PKCS7 * p7,BIO * in,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858543"></a>

## PEM_write_bio_PKCS7_stream

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 217 · prototype

```
int PEM_write_bio_PKCS7_stream(BIO * out,PKCS7 * p7,BIO * in,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858544"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 220 · prototype

```
PKCS7_SIGNER_INFO DECLARE_ASN1_FUNCTIONS(PKCS7_RECIP_INFO)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1858545"></a>

## PKCS7_set_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 237 · prototype

```
int PKCS7_set_type(PKCS7 * p7,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858546"></a>

## PKCS7_set0_type_other

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 238 · prototype

```
int PKCS7_set0_type_other(PKCS7 * p7,int type,ASN1_TYPE * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858547"></a>

## PKCS7_set_content

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 239 · prototype

```
int PKCS7_set_content(PKCS7 * p7,PKCS7 * p7_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858548"></a>

## PKCS7_SIGNER_INFO_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 240 · prototype

```
int PKCS7_SIGNER_INFO_set(PKCS7_SIGNER_INFO * p7i,X509 * x509,EVP_PKEY * pkey,const EVP_MD * dgst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858549"></a>

## PKCS7_SIGNER_INFO_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 242 · prototype

```
int PKCS7_SIGNER_INFO_sign(PKCS7_SIGNER_INFO * si)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858550"></a>

## PKCS7_add_signer

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 243 · prototype

```
int PKCS7_add_signer(PKCS7 * p7,PKCS7_SIGNER_INFO * p7i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858551"></a>

## PKCS7_add_certificate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 244 · prototype

```
int PKCS7_add_certificate(PKCS7 * p7,X509 * x509)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858552"></a>

## PKCS7_add_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 245 · prototype

```
int PKCS7_add_crl(PKCS7 * p7,X509_CRL * x509)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858553"></a>

## PKCS7_content_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 246 · prototype

```
int PKCS7_content_new(PKCS7 * p7,int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858554"></a>

## PKCS7_dataVerify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 247 · prototype

```
int PKCS7_dataVerify(X509_STORE * cert_store,X509_STORE_CTX * ctx,BIO * bio,PKCS7 * p7,PKCS7_SIGNER_INFO * si)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858555"></a>

## PKCS7_signatureVerify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 249 · prototype

```
int PKCS7_signatureVerify(BIO * bio,PKCS7 * p7,PKCS7_SIGNER_INFO * si,X509 * x509)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858556"></a>

## PKCS7_dataInit

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 252 · prototype

```
BIO * PKCS7_dataInit(PKCS7 * p7,BIO * bio)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858557"></a>

## PKCS7_dataFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 253 · prototype

```
int PKCS7_dataFinal(PKCS7 * p7,BIO * bio)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858558"></a>

## PKCS7_dataDecode

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 254 · prototype

```
BIO * PKCS7_dataDecode(PKCS7 * p7,EVP_PKEY * pkey,BIO * in_bio,X509 * pcert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858559"></a>

## PKCS7_add_signature

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 256 · prototype

```
PKCS7_SIGNER_INFO * PKCS7_add_signature(PKCS7 * p7,X509 * x509,EVP_PKEY * pkey,const EVP_MD * dgst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858560"></a>

## PKCS7_cert_from_signer_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 258 · prototype

```
X509 * PKCS7_cert_from_signer_info(PKCS7 * p7,PKCS7_SIGNER_INFO * si)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858561"></a>

## PKCS7_set_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 259 · prototype

```
int PKCS7_set_digest(PKCS7 * p7,const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858562"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 260 · prototype

```
STACK_OF(PKCS7_SIGNER_INFO)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858563"></a>

## PKCS7_add_recipient

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 262 · prototype

```
PKCS7_RECIP_INFO * PKCS7_add_recipient(PKCS7 * p7,X509 * x509)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858564"></a>

## PKCS7_SIGNER_INFO_get0_algs

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 263 · prototype

```
void PKCS7_SIGNER_INFO_get0_algs(PKCS7_SIGNER_INFO * si,EVP_PKEY ** pk,X509_ALGOR ** pdig,X509_ALGOR ** psig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858565"></a>

## PKCS7_RECIP_INFO_get0_alg

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 265 · prototype

```
void PKCS7_RECIP_INFO_get0_alg(PKCS7_RECIP_INFO * ri,X509_ALGOR ** penc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858566"></a>

## PKCS7_add_recipient_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 266 · prototype

```
int PKCS7_add_recipient_info(PKCS7 * p7,PKCS7_RECIP_INFO * ri)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858567"></a>

## PKCS7_RECIP_INFO_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 267 · prototype

```
int PKCS7_RECIP_INFO_set(PKCS7_RECIP_INFO * p7i,X509 * x509)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858568"></a>

## PKCS7_set_cipher

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 268 · prototype

```
int PKCS7_set_cipher(PKCS7 * p7,const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858569"></a>

## PKCS7_stream

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 269 · prototype

```
int PKCS7_stream(unsigned char *** boundary,PKCS7 * p7)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858570"></a>

## PKCS7_get_issuer_and_serial

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 271 · prototype

```
PKCS7_ISSUER_AND_SERIAL * PKCS7_get_issuer_and_serial(PKCS7 * p7,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858571"></a>

## PKCS7_digest_from_attributes

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 272 · prototype

```
ASN1_OCTET_STRING * PKCS7_digest_from_attributes(STACK_OF (X509_ATTRIBUTE)* sk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858572"></a>

## PKCS7_add_signed_attribute

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 273 · prototype

```
int PKCS7_add_signed_attribute(PKCS7_SIGNER_INFO * p7si,int nid,int type,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858573"></a>

## PKCS7_add_attribute

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 275 · prototype

```
int PKCS7_add_attribute(PKCS7_SIGNER_INFO * p7si,int nid,int atrtype,void * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858574"></a>

## PKCS7_get_attribute

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 277 · prototype

```
ASN1_TYPE * PKCS7_get_attribute(PKCS7_SIGNER_INFO * si,int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858575"></a>

## PKCS7_get_signed_attribute

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 278 · prototype

```
ASN1_TYPE * PKCS7_get_signed_attribute(PKCS7_SIGNER_INFO * si,int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858576"></a>

## PKCS7_set_signed_attributes

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 279 · prototype

```
int PKCS7_set_signed_attributes(PKCS7_SIGNER_INFO * p7si,STACK_OF (X509_ATTRIBUTE)* sk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858577"></a>

## PKCS7_set_attributes

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 281 · prototype

```
int PKCS7_set_attributes(PKCS7_SIGNER_INFO * p7si,STACK_OF (X509_ATTRIBUTE)* sk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858578"></a>

## PKCS7_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 284 · prototype

```
PKCS7 * PKCS7_sign(X509 * signcert,EVP_PKEY * pkey,STACK_OF (X509)* certs,BIO * data,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858579"></a>

## PKCS7_sign_add_signer

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 287 · prototype

```
PKCS7_SIGNER_INFO * PKCS7_sign_add_signer(PKCS7 * p7,X509 * signcert,EVP_PKEY * pkey,const EVP_MD * md,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858580"></a>

## PKCS7_final

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 291 · prototype

```
int PKCS7_final(PKCS7 * p7,BIO * data,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858581"></a>

## PKCS7_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 292 · prototype

```
int PKCS7_verify(PKCS7 * p7,STACK_OF (X509)* certs,X509_STORE * store,BIO * indata,BIO * out,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858582"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 294 · prototype

```
STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858583"></a>

## PKCS7_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 296 · prototype

```
PKCS7 * PKCS7_encrypt(STACK_OF (X509)* certs,BIO * in,const EVP_CIPHER * cipher,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858584"></a>

## PKCS7_decrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 298 · prototype

```
int PKCS7_decrypt(PKCS7 * p7,EVP_PKEY * pkey,X509 * cert,BIO * data,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858585"></a>

## PKCS7_add_attrib_smimecap

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 301 · prototype

```
int PKCS7_add_attrib_smimecap(PKCS7_SIGNER_INFO * si,STACK_OF (X509_ALGOR)* cap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858586"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 303 · prototype

```
STACK_OF(X509_ALGOR)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858587"></a>

## PKCS7_simple_smimecap

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 304 · prototype

```
int PKCS7_simple_smimecap(STACK_OF (X509_ALGOR)* sk,int nid,int arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858588"></a>

## PKCS7_add_attrib_content_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 306 · prototype

```
int PKCS7_add_attrib_content_type(PKCS7_SIGNER_INFO * si,ASN1_OBJECT * coid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858589"></a>

## PKCS7_add0_attrib_signing_time

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 307 · prototype

```
int PKCS7_add0_attrib_signing_time(PKCS7_SIGNER_INFO * si,ASN1_TIME * t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858590"></a>

## PKCS7_add1_attrib_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 308 · prototype

```
int PKCS7_add1_attrib_digest(PKCS7_SIGNER_INFO * si,const unsigned char * md,int mdlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858591"></a>

## SMIME_write_PKCS7

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 311 · prototype

```
int SMIME_write_PKCS7(BIO * bio,PKCS7 * p7,BIO * data,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858592"></a>

## SMIME_read_PKCS7

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 312 · prototype

```
PKCS7 * SMIME_read_PKCS7(BIO * bio,BIO ** bcont)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858593"></a>

## BIO_new_PKCS7

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7.h, строка 314 · prototype

```
BIO * BIO_new_PKCS7(BIO * out,PKCS7 * p7)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858594"></a>

## ERR_load_PKCS7_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/pkcs7err.h, строка 21 · prototype

```
int ERR_load_PKCS7_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858595"></a>

## RAND_set_rand_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand.h, строка 31 · prototype

```
int RAND_set_rand_method(const RAND_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858596"></a>

## RAND_get_rand_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand.h, строка 32 · prototype

```
const RAND_METHOD * RAND_get_rand_method(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858597"></a>

## RAND_set_rand_engine

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand.h, строка 34 · prototype

```
int RAND_set_rand_engine(ENGINE * engine)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858598"></a>

## RAND_OpenSSL

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand.h, строка 37 · prototype

```
RAND_METHOD * RAND_OpenSSL(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858599"></a>

## RAND_bytes

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand.h, строка 42 · prototype

```
int RAND_bytes(unsigned char * buf,int num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858600"></a>

## RAND_priv_bytes

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand.h, строка 43 · prototype

```
int RAND_priv_bytes(unsigned char * buf,int num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858601"></a>

## DEPRECATEDIN_1_1_0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand.h, строка 44 · prototype

```
DEPRECATEDIN_1_1_0(int RAND_pseudo_bytes (unsigned char * buf,int num))
```

[Одноимённые определения макроса](macros.md#macro-461)

<a id="sym-1858602"></a>

## RAND_keep_random_devices_open

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand.h, строка 47 · prototype

```
void RAND_keep_random_devices_open(int keep)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858603"></a>

## RAND_add

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand.h, строка 52 · prototype

```
__NDK_FPABI__ void RAND_add(const void * buf,int num,double randomness)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858604"></a>

## RAND_load_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand.h, строка 53 · prototype

```
int RAND_load_file(const char * file,long max_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858605"></a>

## RAND_write_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand.h, строка 54 · prototype

```
int RAND_write_file(const char * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858606"></a>

## RAND_file_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand.h, строка 55 · prototype

```
const char * RAND_file_name(char * file,size_t num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858607"></a>

## RAND_status

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand.h, строка 56 · prototype

```
int RAND_status(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858608"></a>

## RAND_query_egd_bytes

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand.h, строка 59 · prototype

```
int RAND_query_egd_bytes(const char * path,unsigned char * buf,int bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858609"></a>

## RAND_egd

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand.h, строка 60 · prototype

```
int RAND_egd(const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858610"></a>

## RAND_egd_bytes

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand.h, строка 61 · prototype

```
int RAND_egd_bytes(const char * path,int bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858611"></a>

## RAND_poll

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand.h, строка 64 · prototype

```
int RAND_poll(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858612"></a>

## RAND_DRBG_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand_drbg.h, строка 61 · prototype

```
RAND_DRBG * RAND_DRBG_new(int type,unsigned int flags,RAND_DRBG * parent)
```

Комментарий исходника

```
Object lifetime functions.
```

<a id="sym-1858613"></a>

## RAND_DRBG_secure_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand_drbg.h, строка 62 · prototype

```
RAND_DRBG * RAND_DRBG_secure_new(int type,unsigned int flags,RAND_DRBG * parent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858614"></a>

## RAND_DRBG_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand_drbg.h, строка 63 · prototype

```
int RAND_DRBG_set(RAND_DRBG * drbg,int type,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858615"></a>

## RAND_DRBG_set_defaults

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand_drbg.h, строка 64 · prototype

```
int RAND_DRBG_set_defaults(int type,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858616"></a>

## RAND_DRBG_instantiate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand_drbg.h, строка 65 · prototype

```
int RAND_DRBG_instantiate(RAND_DRBG * drbg,const unsigned char * pers,size_t perslen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858617"></a>

## RAND_DRBG_uninstantiate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand_drbg.h, строка 67 · prototype

```
int RAND_DRBG_uninstantiate(RAND_DRBG * drbg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858618"></a>

## RAND_DRBG_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand_drbg.h, строка 68 · prototype

```
void RAND_DRBG_free(RAND_DRBG * drbg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858619"></a>

## RAND_DRBG_reseed

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand_drbg.h, строка 73 · prototype

```
int RAND_DRBG_reseed(RAND_DRBG * drbg,const unsigned char * adin,size_t adinlen,int prediction_resistance)
```

Комментарий исходника

```
Object "use" functions.
```

<a id="sym-1858620"></a>

## RAND_DRBG_generate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand_drbg.h, строка 76 · prototype

```
int RAND_DRBG_generate(RAND_DRBG * drbg,unsigned char * out,size_t outlen,int prediction_resistance,const unsigned char * adin,size_t adinlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858621"></a>

## RAND_DRBG_bytes

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand_drbg.h, строка 79 · prototype

```
int RAND_DRBG_bytes(RAND_DRBG * drbg,unsigned char * out,size_t outlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858622"></a>

## RAND_DRBG_set_reseed_interval

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand_drbg.h, строка 81 · prototype

```
int RAND_DRBG_set_reseed_interval(RAND_DRBG * drbg,unsigned int interval)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858623"></a>

## RAND_DRBG_set_reseed_time_interval

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand_drbg.h, строка 82 · prototype

```
int RAND_DRBG_set_reseed_time_interval(RAND_DRBG * drbg,time_t interval)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858624"></a>

## RAND_DRBG_set_reseed_defaults

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand_drbg.h, строка 84 · prototype

```
int RAND_DRBG_set_reseed_defaults(unsigned int master_reseed_interval,unsigned int slave_reseed_interval,time_t master_reseed_time_interval,time_t slave_reseed_time_interval)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858625"></a>

## RAND_DRBG_get0_master

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand_drbg.h, строка 91 · prototype

```
RAND_DRBG * RAND_DRBG_get0_master(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858626"></a>

## RAND_DRBG_get0_public

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand_drbg.h, строка 92 · prototype

```
RAND_DRBG * RAND_DRBG_get0_public(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858627"></a>

## RAND_DRBG_get0_private

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand_drbg.h, строка 93 · prototype

```
RAND_DRBG * RAND_DRBG_get0_private(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858628"></a>

## RAND_DRBG_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand_drbg.h, строка 100 · prototype

```
int RAND_DRBG_set_ex_data(RAND_DRBG * drbg,int idx,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858629"></a>

## RAND_DRBG_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand_drbg.h, строка 101 · prototype

```
void * RAND_DRBG_get_ex_data(const RAND_DRBG * drbg,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858630"></a>

## RAND_DRBG_set_callbacks

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rand_drbg.h, строка 119 · prototype

```
int RAND_DRBG_set_callbacks(RAND_DRBG * drbg,RAND_DRBG_get_entropy_fn get_entropy,RAND_DRBG_cleanup_entropy_fn cleanup_entropy,RAND_DRBG_get_nonce_fn get_nonce,RAND_DRBG_cleanup_nonce_fn cleanup_nonce)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858631"></a>

## ERR_load_RAND_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/randerr.h, строка 19 · prototype

```
int ERR_load_RAND_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858632"></a>

## RC2_set_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rc2.h, строка 32 · prototype

```
void RC2_set_key(RC2_KEY * key,int len,const unsigned char * data,int bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858633"></a>

## RC2_ecb_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rc2.h, строка 33 · prototype

```
void RC2_ecb_encrypt(const unsigned char * in,unsigned char * out,RC2_KEY * key,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858634"></a>

## RC2_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rc2.h, строка 35 · prototype

```
void RC2_encrypt(unsigned long * data,RC2_KEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858635"></a>

## RC2_decrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rc2.h, строка 36 · prototype

```
void RC2_decrypt(unsigned long * data,RC2_KEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858636"></a>

## RC2_cbc_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rc2.h, строка 37 · prototype

```
void RC2_cbc_encrypt(const unsigned char * in,unsigned char * out,long length,RC2_KEY * ks,unsigned char * iv,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858637"></a>

## RC2_cfb64_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rc2.h, строка 39 · prototype

```
void RC2_cfb64_encrypt(const unsigned char * in,unsigned char * out,long length,RC2_KEY * schedule,unsigned char * ivec,int * num,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858638"></a>

## RC2_ofb64_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rc2.h, строка 42 · prototype

```
void RC2_ofb64_encrypt(const unsigned char * in,unsigned char * out,long length,RC2_KEY * schedule,unsigned char * ivec,int * num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858639"></a>

## RC4_options

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rc4.h, строка 26 · prototype

```
const char * RC4_options(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858640"></a>

## RC4_set_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rc4.h, строка 27 · prototype

```
void RC4_set_key(RC4_KEY * key,int len,const unsigned char * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858641"></a>

## RC4

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rc4.h, строка 28 · prototype

```
void RC4(RC4_KEY * key,size_t len,const unsigned char * indata,unsigned char * outdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858642"></a>

## RC5_32_set_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rc5.h, строка 42 · prototype

```
void RC5_32_set_key(RC5_32_KEY * key,int len,const unsigned char * data,int rounds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858643"></a>

## RC5_32_ecb_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rc5.h, строка 44 · prototype

```
void RC5_32_ecb_encrypt(const unsigned char * in,unsigned char * out,RC5_32_KEY * key,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858644"></a>

## RC5_32_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rc5.h, строка 46 · prototype

```
void RC5_32_encrypt(unsigned long * data,RC5_32_KEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858645"></a>

## RC5_32_decrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rc5.h, строка 47 · prototype

```
void RC5_32_decrypt(unsigned long * data,RC5_32_KEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858646"></a>

## RC5_32_cbc_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rc5.h, строка 48 · prototype

```
void RC5_32_cbc_encrypt(const unsigned char * in,unsigned char * out,long length,RC5_32_KEY * ks,unsigned char * iv,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858647"></a>

## RC5_32_cfb64_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rc5.h, строка 51 · prototype

```
void RC5_32_cfb64_encrypt(const unsigned char * in,unsigned char * out,long length,RC5_32_KEY * schedule,unsigned char * ivec,int * num,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858648"></a>

## RC5_32_ofb64_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rc5.h, строка 54 · prototype

```
void RC5_32_ofb64_encrypt(const unsigned char * in,unsigned char * out,long length,RC5_32_KEY * schedule,unsigned char * ivec,int * num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858649"></a>

## RIPEMD160_Init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ripemd.h, строка 35 · prototype

```
int RIPEMD160_Init(RIPEMD160_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858650"></a>

## RIPEMD160_Update

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ripemd.h, строка 36 · prototype

```
int RIPEMD160_Update(RIPEMD160_CTX * c,const void * data,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858651"></a>

## RIPEMD160_Final

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ripemd.h, строка 37 · prototype

```
int RIPEMD160_Final(unsigned char * md,RIPEMD160_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858652"></a>

## RIPEMD160

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ripemd.h, строка 38 · prototype

```
unsigned char * RIPEMD160(const unsigned char * d,size_t n,unsigned char * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858653"></a>

## RIPEMD160_Transform

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ripemd.h, строка 39 · prototype

```
void RIPEMD160_Transform(RIPEMD160_CTX * c,const unsigned char * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858654"></a>

## RSA_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 198 · prototype

```
RSA * RSA_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858655"></a>

## RSA_new_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 199 · prototype

```
RSA * RSA_new_method(ENGINE * engine)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858656"></a>

## RSA_bits

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 200 · prototype

```
int RSA_bits(const RSA * rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858657"></a>

## RSA_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 201 · prototype

```
int RSA_size(const RSA * rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858658"></a>

## RSA_security_bits

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 202 · prototype

```
int RSA_security_bits(const RSA * rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858659"></a>

## RSA_set0_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 204 · prototype

```
int RSA_set0_key(RSA * r,BIGNUM * n,BIGNUM * e,BIGNUM * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858660"></a>

## RSA_set0_factors

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 205 · prototype

```
int RSA_set0_factors(RSA * r,BIGNUM * p,BIGNUM * q)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858661"></a>

## RSA_set0_crt_params

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 206 · prototype

```
int RSA_set0_crt_params(RSA * r,BIGNUM * dmp1,BIGNUM * dmq1,BIGNUM * iqmp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858662"></a>

## RSA_set0_multi_prime_params

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 207 · prototype

```
int RSA_set0_multi_prime_params(RSA * r,BIGNUM * primes[],BIGNUM * exps[],BIGNUM * coeffs[],int pnum)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858663"></a>

## RSA_get0_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 209 · prototype

```
void RSA_get0_key(const RSA * r,const BIGNUM ** n,const BIGNUM ** e,const BIGNUM ** d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858664"></a>

## RSA_get0_factors

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 211 · prototype

```
void RSA_get0_factors(const RSA * r,const BIGNUM ** p,const BIGNUM ** q)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858665"></a>

## RSA_get_multi_prime_extra_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 212 · prototype

```
int RSA_get_multi_prime_extra_count(const RSA * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858666"></a>

## RSA_get0_multi_prime_factors

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 213 · prototype

```
int RSA_get0_multi_prime_factors(const RSA * r,const BIGNUM * primes[])
```

Реализация для этой записи пока не установлена.

<a id="sym-1858667"></a>

## RSA_get0_crt_params

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 214 · prototype

```
void RSA_get0_crt_params(const RSA * r,const BIGNUM ** dmp1,const BIGNUM ** dmq1,const BIGNUM ** iqmp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858668"></a>

## RSA_get0_multi_prime_crt_params

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 217 · prototype

```
int RSA_get0_multi_prime_crt_params(const RSA * r,const BIGNUM * exps[],const BIGNUM * coeffs[])
```

Реализация для этой записи пока не установлена.

<a id="sym-1858669"></a>

## RSA_get0_n

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 219 · prototype

```
const BIGNUM * RSA_get0_n(const RSA * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858670"></a>

## RSA_get0_e

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 220 · prototype

```
const BIGNUM * RSA_get0_e(const RSA * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858671"></a>

## RSA_get0_d

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 221 · prototype

```
const BIGNUM * RSA_get0_d(const RSA * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858672"></a>

## RSA_get0_p

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 222 · prototype

```
const BIGNUM * RSA_get0_p(const RSA * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858673"></a>

## RSA_get0_q

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 223 · prototype

```
const BIGNUM * RSA_get0_q(const RSA * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858674"></a>

## RSA_get0_dmp1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 224 · prototype

```
const BIGNUM * RSA_get0_dmp1(const RSA * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858675"></a>

## RSA_get0_dmq1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 225 · prototype

```
const BIGNUM * RSA_get0_dmq1(const RSA * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858676"></a>

## RSA_get0_iqmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 226 · prototype

```
const BIGNUM * RSA_get0_iqmp(const RSA * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858677"></a>

## RSA_get0_pss_params

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 227 · prototype

```
const RSA_PSS_PARAMS * RSA_get0_pss_params(const RSA * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858678"></a>

## RSA_clear_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 228 · prototype

```
void RSA_clear_flags(RSA * r,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858679"></a>

## RSA_test_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 229 · prototype

```
int RSA_test_flags(const RSA * r,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858680"></a>

## RSA_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 230 · prototype

```
void RSA_set_flags(RSA * r,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858681"></a>

## RSA_get_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 231 · prototype

```
int RSA_get_version(RSA * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858682"></a>

## RSA_get0_engine

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 232 · prototype

```
ENGINE * RSA_get0_engine(const RSA * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858683"></a>

## DEPRECATEDIN_0_9_8

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 235 · prototype

```
DEPRECATEDIN_0_9_8(RSA * RSA_generate_key (int bits,unsigned long e,void (* callback)(int,int,void *),void * cb_arg))
```

[Одноимённые определения макроса](macros.md#macro-459)

Комментарий исходника

```
Deprecated version
```

<a id="sym-1858684"></a>

## RSA_generate_multi_prime_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 242 · prototype

```
int RSA_generate_multi_prime_key(RSA * rsa,int bits,int primes,BIGNUM * e,BN_GENCB * cb)
```

Комментарий исходника

```
Multi-prime version
```

<a id="sym-1858685"></a>

## RSA_X931_derive_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 245 · prototype

```
int RSA_X931_derive_ex(RSA * rsa,BIGNUM * p1,BIGNUM * p2,BIGNUM * q1,BIGNUM * q2,const BIGNUM * Xp1,const BIGNUM * Xp2,const BIGNUM * Xp,const BIGNUM * Xq1,const BIGNUM * Xq2,const BIGNUM * Xq,const BIGNUM * e,BN_GENCB * cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858686"></a>

## RSA_X931_generate_key_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 249 · prototype

```
int RSA_X931_generate_key_ex(RSA * rsa,int bits,const BIGNUM * e,BN_GENCB * cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858687"></a>

## RSA_check_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 252 · prototype

```
int RSA_check_key(const RSA *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858688"></a>

## RSA_check_key_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 253 · prototype

```
int RSA_check_key_ex(const RSA *,BN_GENCB * cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858689"></a>

## RSA_public_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 255 · prototype

```
int RSA_public_encrypt(int flen,const unsigned char * from,unsigned char * to,RSA * rsa,int padding)
```

Комментарий исходника

```
next 4 return -1 on error
```

<a id="sym-1858690"></a>

## RSA_private_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 257 · prototype

```
int RSA_private_encrypt(int flen,const unsigned char * from,unsigned char * to,RSA * rsa,int padding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858691"></a>

## RSA_public_decrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 259 · prototype

```
int RSA_public_decrypt(int flen,const unsigned char * from,unsigned char * to,RSA * rsa,int padding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858692"></a>

## RSA_private_decrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 261 · prototype

```
int RSA_private_decrypt(int flen,const unsigned char * from,unsigned char * to,RSA * rsa,int padding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858693"></a>

## RSA_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 263 · prototype

```
void RSA_free(RSA * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858694"></a>

## RSA_up_ref

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 265 · prototype

```
int RSA_up_ref(RSA * r)
```

Комментарий исходника

```
"up" the RSA object's reference count
```

<a id="sym-1858695"></a>

## RSA_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 267 · prototype

```
int RSA_flags(const RSA * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858696"></a>

## RSA_set_default_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 269 · prototype

```
void RSA_set_default_method(const RSA_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858697"></a>

## RSA_get_default_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 270 · prototype

```
const RSA_METHOD * RSA_get_default_method(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858698"></a>

## RSA_null_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 271 · prototype

```
const RSA_METHOD * RSA_null_method(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858699"></a>

## RSA_get_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 272 · prototype

```
const RSA_METHOD * RSA_get_method(const RSA * rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858700"></a>

## RSA_set_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 273 · prototype

```
int RSA_set_method(RSA * rsa,const RSA_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858701"></a>

## RSA_PKCS1_OpenSSL

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 276 · prototype

```
const RSA_METHOD * RSA_PKCS1_OpenSSL(void)
```

Комментарий исходника

```
these are the actual RSA functions
```

<a id="sym-1858702"></a>

## RSA_pkey_ctx_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 278 · prototype

```
int RSA_pkey_ctx_ctrl(EVP_PKEY_CTX * ctx,int optype,int cmd,int p1,void * p2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858703"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 302 · prototype

```
DECLARE_ASN1_FUNCTIONS(RSA_OAEP_PARAMS)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1858704"></a>

## RSA_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 308 · prototype

```
int RSA_print(BIO * bp,const RSA * r,int offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858705"></a>

## RSA_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 314 · prototype

```
int RSA_sign(int type,const unsigned char * m,unsigned int m_length,unsigned char * sigret,unsigned int * siglen,RSA * rsa)
```

Комментарий исходника

```
The following 2 functions sign and verify a X509_SIG ASN1 object inside
PKCS#1 padded RSA encryption
```

<a id="sym-1858706"></a>

## RSA_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 316 · prototype

```
int RSA_verify(int type,const unsigned char * m,unsigned int m_length,const unsigned char * sigbuf,unsigned int siglen,RSA * rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858707"></a>

## RSA_sign_ASN1_OCTET_STRING

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 323 · prototype

```
int RSA_sign_ASN1_OCTET_STRING(int type,const unsigned char * m,unsigned int m_length,unsigned char * sigret,unsigned int * siglen,RSA * rsa)
```

Комментарий исходника

```
The following 2 function sign and verify a ASN1_OCTET_STRING object inside
PKCS#1 padded RSA encryption
```

<a id="sym-1858708"></a>

## RSA_verify_ASN1_OCTET_STRING

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 327 · prototype

```
int RSA_verify_ASN1_OCTET_STRING(int type,const unsigned char * m,unsigned int m_length,unsigned char * sigbuf,unsigned int siglen,RSA * rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858709"></a>

## RSA_blinding_on

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 331 · prototype

```
int RSA_blinding_on(RSA * rsa,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858710"></a>

## RSA_blinding_off

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 332 · prototype

```
void RSA_blinding_off(RSA * rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858711"></a>

## RSA_setup_blinding

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 333 · prototype

```
BN_BLINDING * RSA_setup_blinding(RSA * rsa,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858712"></a>

## RSA_padding_add_PKCS1_type_1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 335 · prototype

```
int RSA_padding_add_PKCS1_type_1(unsigned char * to,int tlen,const unsigned char * f,int fl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858713"></a>

## RSA_padding_check_PKCS1_type_1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 337 · prototype

```
int RSA_padding_check_PKCS1_type_1(unsigned char * to,int tlen,const unsigned char * f,int fl,int rsa_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858714"></a>

## RSA_padding_add_PKCS1_type_2

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 340 · prototype

```
int RSA_padding_add_PKCS1_type_2(unsigned char * to,int tlen,const unsigned char * f,int fl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858715"></a>

## RSA_padding_check_PKCS1_type_2

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 342 · prototype

```
int RSA_padding_check_PKCS1_type_2(unsigned char * to,int tlen,const unsigned char * f,int fl,int rsa_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858716"></a>

## PKCS1_MGF1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 345 · prototype

```
int PKCS1_MGF1(unsigned char * mask,long len,const unsigned char * seed,long seedlen,const EVP_MD * dgst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858717"></a>

## RSA_padding_add_PKCS1_OAEP

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 347 · prototype

```
int RSA_padding_add_PKCS1_OAEP(unsigned char * to,int tlen,const unsigned char * f,int fl,const unsigned char * p,int pl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858718"></a>

## RSA_padding_check_PKCS1_OAEP

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 350 · prototype

```
int RSA_padding_check_PKCS1_OAEP(unsigned char * to,int tlen,const unsigned char * f,int fl,int rsa_len,const unsigned char * p,int pl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858719"></a>

## RSA_padding_add_PKCS1_OAEP_mgf1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 353 · prototype

```
int RSA_padding_add_PKCS1_OAEP_mgf1(unsigned char * to,int tlen,const unsigned char * from,int flen,const unsigned char * param,int plen,const EVP_MD * md,const EVP_MD * mgf1md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858720"></a>

## RSA_padding_check_PKCS1_OAEP_mgf1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 357 · prototype

```
int RSA_padding_check_PKCS1_OAEP_mgf1(unsigned char * to,int tlen,const unsigned char * from,int flen,int num,const unsigned char * param,int plen,const EVP_MD * md,const EVP_MD * mgf1md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858721"></a>

## RSA_padding_add_SSLv23

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 362 · prototype

```
int RSA_padding_add_SSLv23(unsigned char * to,int tlen,const unsigned char * f,int fl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858722"></a>

## RSA_padding_check_SSLv23

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 364 · prototype

```
int RSA_padding_check_SSLv23(unsigned char * to,int tlen,const unsigned char * f,int fl,int rsa_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858723"></a>

## RSA_padding_add_none

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 366 · prototype

```
int RSA_padding_add_none(unsigned char * to,int tlen,const unsigned char * f,int fl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858724"></a>

## RSA_padding_check_none

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 368 · prototype

```
int RSA_padding_check_none(unsigned char * to,int tlen,const unsigned char * f,int fl,int rsa_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858725"></a>

## RSA_padding_add_X931

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 370 · prototype

```
int RSA_padding_add_X931(unsigned char * to,int tlen,const unsigned char * f,int fl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858726"></a>

## RSA_padding_check_X931

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 372 · prototype

```
int RSA_padding_check_X931(unsigned char * to,int tlen,const unsigned char * f,int fl,int rsa_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858727"></a>

## RSA_X931_hash_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 374 · prototype

```
int RSA_X931_hash_id(int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858728"></a>

## RSA_verify_PKCS1_PSS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 376 · prototype

```
int RSA_verify_PKCS1_PSS(RSA * rsa,const unsigned char * mHash,const EVP_MD * Hash,const unsigned char * EM,int sLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858729"></a>

## RSA_padding_add_PKCS1_PSS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 379 · prototype

```
int RSA_padding_add_PKCS1_PSS(RSA * rsa,unsigned char * EM,const unsigned char * mHash,const EVP_MD * Hash,int sLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858730"></a>

## RSA_verify_PKCS1_PSS_mgf1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 383 · prototype

```
int RSA_verify_PKCS1_PSS_mgf1(RSA * rsa,const unsigned char * mHash,const EVP_MD * Hash,const EVP_MD * mgf1Hash,const unsigned char * EM,int sLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858731"></a>

## RSA_padding_add_PKCS1_PSS_mgf1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 387 · prototype

```
int RSA_padding_add_PKCS1_PSS_mgf1(RSA * rsa,unsigned char * EM,const unsigned char * mHash,const EVP_MD * Hash,const EVP_MD * mgf1Hash,int sLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858732"></a>

## RSA_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 394 · prototype

```
int RSA_set_ex_data(RSA * r,int idx,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858733"></a>

## RSA_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 395 · prototype

```
void * RSA_get_ex_data(const RSA * r,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858734"></a>

## RSAPublicKey_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 397 · prototype

```
RSA * RSAPublicKey_dup(RSA * rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858735"></a>

## RSAPrivateKey_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 398 · prototype

```
RSA * RSAPrivateKey_dup(RSA * rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858736"></a>

## RSA_meth_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 422 · prototype

```
RSA_METHOD * RSA_meth_new(const char * name,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858737"></a>

## RSA_meth_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 423 · prototype

```
void RSA_meth_free(RSA_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858738"></a>

## RSA_meth_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 424 · prototype

```
RSA_METHOD * RSA_meth_dup(const RSA_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858739"></a>

## RSA_meth_get0_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 425 · prototype

```
const char * RSA_meth_get0_name(const RSA_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858740"></a>

## RSA_meth_set1_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 426 · prototype

```
int RSA_meth_set1_name(RSA_METHOD * meth,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858741"></a>

## RSA_meth_get_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 427 · prototype

```
int RSA_meth_get_flags(const RSA_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858742"></a>

## RSA_meth_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 428 · prototype

```
int RSA_meth_set_flags(RSA_METHOD * meth,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858743"></a>

## RSA_meth_get0_app_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 429 · prototype

```
void * RSA_meth_get0_app_data(const RSA_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858744"></a>

## RSA_meth_set0_app_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 430 · prototype

```
int RSA_meth_set0_app_data(RSA_METHOD * meth,void * app_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858745"></a>

## RSA_meth_get_pub_enc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 431 · prototype

```
int (*)(int flen,const unsigned char * from,unsigned char * to,RSA * rsa,int padding) RSA_meth_get_pub_enc(const RSA_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858746"></a>

## RSA_meth_set_pub_enc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 434 · prototype

```
int RSA_meth_set_pub_enc(RSA_METHOD * rsa,int (* pub_enc)(int flen,const unsigned char * from,unsigned char * to,RSA * rsa,int padding))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858747"></a>

## RSA_meth_get_pub_dec

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 438 · prototype

```
int (*)(int flen,const unsigned char * from,unsigned char * to,RSA * rsa,int padding) RSA_meth_get_pub_dec(const RSA_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858748"></a>

## RSA_meth_set_pub_dec

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 441 · prototype

```
int RSA_meth_set_pub_dec(RSA_METHOD * rsa,int (* pub_dec)(int flen,const unsigned char * from,unsigned char * to,RSA * rsa,int padding))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858749"></a>

## RSA_meth_get_priv_enc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 445 · prototype

```
int (*)(int flen,const unsigned char * from,unsigned char * to,RSA * rsa,int padding) RSA_meth_get_priv_enc(const RSA_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858750"></a>

## RSA_meth_set_priv_enc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 448 · prototype

```
int RSA_meth_set_priv_enc(RSA_METHOD * rsa,int (* priv_enc)(int flen,const unsigned char * from,unsigned char * to,RSA * rsa,int padding))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858751"></a>

## RSA_meth_get_priv_dec

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 452 · prototype

```
int (*)(int flen,const unsigned char * from,unsigned char * to,RSA * rsa,int padding) RSA_meth_get_priv_dec(const RSA_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858752"></a>

## RSA_meth_set_priv_dec

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 455 · prototype

```
int RSA_meth_set_priv_dec(RSA_METHOD * rsa,int (* priv_dec)(int flen,const unsigned char * from,unsigned char * to,RSA * rsa,int padding))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858753"></a>

## RSA_meth_get_mod_exp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 459 · prototype

```
int (*)(BIGNUM * r0,const BIGNUM * i,RSA * rsa,BN_CTX * ctx) RSA_meth_get_mod_exp(const RSA_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858754"></a>

## RSA_meth_set_mod_exp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 461 · prototype

```
int RSA_meth_set_mod_exp(RSA_METHOD * rsa,int (* mod_exp)(BIGNUM * r0,const BIGNUM * i,RSA * rsa,BN_CTX * ctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858755"></a>

## RSA_meth_get_bn_mod_exp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 464 · prototype

```
int (*)(BIGNUM * r,const BIGNUM * a,const BIGNUM * p,const BIGNUM * m,BN_CTX * ctx,BN_MONT_CTX * m_ctx) RSA_meth_get_bn_mod_exp(const RSA_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858756"></a>

## RSA_meth_set_bn_mod_exp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 467 · prototype

```
int RSA_meth_set_bn_mod_exp(RSA_METHOD * rsa,int (* bn_mod_exp)(BIGNUM * r,const BIGNUM * a,const BIGNUM * p,const BIGNUM * m,BN_CTX * ctx,BN_MONT_CTX * m_ctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858757"></a>

## RSA_meth_get_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 474 · prototype

```
int (*)(RSA * rsa) RSA_meth_get_init(const RSA_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858758"></a>

## RSA_meth_set_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 475 · prototype

```
int RSA_meth_set_init(RSA_METHOD * rsa,int (* init)(RSA * rsa))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858759"></a>

## RSA_meth_get_finish

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 476 · prototype

```
int (*)(RSA * rsa) RSA_meth_get_finish(const RSA_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858760"></a>

## RSA_meth_set_finish

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 477 · prototype

```
int RSA_meth_set_finish(RSA_METHOD * rsa,int (* finish)(RSA * rsa))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858761"></a>

## RSA_meth_get_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 478 · prototype

```
int (*)(int type,const unsigned char * m,unsigned int m_length,unsigned char * sigret,unsigned int * siglen,const RSA * rsa) RSA_meth_get_sign(const RSA_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858762"></a>

## RSA_meth_set_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 483 · prototype

```
int RSA_meth_set_sign(RSA_METHOD * rsa,int (* sign)(int type,const unsigned char * m,unsigned int m_length,unsigned char * sigret,unsigned int * siglen,const RSA * rsa))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858763"></a>

## RSA_meth_get_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 488 · prototype

```
int (*)(int dtype,const unsigned char * m,unsigned int m_length,const unsigned char * sigbuf,unsigned int siglen,const RSA * rsa) RSA_meth_get_verify(const RSA_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858764"></a>

## RSA_meth_set_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 492 · prototype

```
int RSA_meth_set_verify(RSA_METHOD * rsa,int (* verify)(int dtype,const unsigned char * m,unsigned int m_length,const unsigned char * sigbuf,unsigned int siglen,const RSA * rsa))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858765"></a>

## RSA_meth_get_keygen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 497 · prototype

```
int (*)(RSA * rsa,int bits,BIGNUM * e,BN_GENCB * cb) RSA_meth_get_keygen(const RSA_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858766"></a>

## RSA_meth_set_keygen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 499 · prototype

```
int RSA_meth_set_keygen(RSA_METHOD * rsa,int (* keygen)(RSA * rsa,int bits,BIGNUM * e,BN_GENCB * cb))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858767"></a>

## RSA_meth_get_multi_prime_keygen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 502 · prototype

```
int (*)(RSA * rsa,int bits,int primes,BIGNUM * e,BN_GENCB * cb) RSA_meth_get_multi_prime_keygen(const RSA_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858768"></a>

## RSA_meth_set_multi_prime_keygen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsa.h, строка 504 · prototype

```
int RSA_meth_set_multi_prime_keygen(RSA_METHOD * meth,int (* keygen)(RSA * rsa,int bits,int primes,BIGNUM * e,BN_GENCB * cb))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858769"></a>

## ERR_load_RSA_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/rsaerr.h, строка 21 · prototype

```
int ERR_load_RSA_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858770"></a>

## SEED_set_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/seed.h, строка 68 · prototype

```
void SEED_set_key(const unsigned char rawkey[SEED_KEY_LENGTH],SEED_KEY_SCHEDULE * ks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858771"></a>

## SEED_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/seed.h, строка 71 · prototype

```
void SEED_encrypt(const unsigned char s[SEED_BLOCK_SIZE],unsigned char d[SEED_BLOCK_SIZE],const SEED_KEY_SCHEDULE * ks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858772"></a>

## SEED_decrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/seed.h, строка 74 · prototype

```
void SEED_decrypt(const unsigned char s[SEED_BLOCK_SIZE],unsigned char d[SEED_BLOCK_SIZE],const SEED_KEY_SCHEDULE * ks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858773"></a>

## SEED_ecb_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/seed.h, строка 78 · prototype

```
void SEED_ecb_encrypt(const unsigned char * in,unsigned char * out,const SEED_KEY_SCHEDULE * ks,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858774"></a>

## SEED_cbc_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/seed.h, строка 80 · prototype

```
void SEED_cbc_encrypt(const unsigned char * in,unsigned char * out,size_t len,const SEED_KEY_SCHEDULE * ks,unsigned char ivec[SEED_BLOCK_SIZE],int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858775"></a>

## SEED_cfb128_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/seed.h, строка 83 · prototype

```
void SEED_cfb128_encrypt(const unsigned char * in,unsigned char * out,size_t len,const SEED_KEY_SCHEDULE * ks,unsigned char ivec[SEED_BLOCK_SIZE],int * num,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858776"></a>

## SEED_ofb128_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/seed.h, строка 87 · prototype

```
void SEED_ofb128_encrypt(const unsigned char * in,unsigned char * out,size_t len,const SEED_KEY_SCHEDULE * ks,unsigned char ivec[SEED_BLOCK_SIZE],int * num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858777"></a>

## SHA1_Init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/sha.h, строка 41 · prototype

```
int SHA1_Init(SHA_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858778"></a>

## SHA1_Update

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/sha.h, строка 42 · prototype

```
int SHA1_Update(SHA_CTX * c,const void * data,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858779"></a>

## SHA1_Final

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/sha.h, строка 43 · prototype

```
int SHA1_Final(unsigned char * md,SHA_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858780"></a>

## SHA1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/sha.h, строка 44 · prototype

```
unsigned char * SHA1(const unsigned char * d,size_t n,unsigned char * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858781"></a>

## SHA1_Transform

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/sha.h, строка 45 · prototype

```
void SHA1_Transform(SHA_CTX * c,const unsigned char * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858782"></a>

## SHA224_Init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/sha.h, строка 58 · prototype

```
int SHA224_Init(SHA256_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858783"></a>

## SHA224_Update

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/sha.h, строка 59 · prototype

```
int SHA224_Update(SHA256_CTX * c,const void * data,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858784"></a>

## SHA224_Final

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/sha.h, строка 60 · prototype

```
int SHA224_Final(unsigned char * md,SHA256_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858785"></a>

## SHA224

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/sha.h, строка 61 · prototype

```
unsigned char * SHA224(const unsigned char * d,size_t n,unsigned char * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858786"></a>

## SHA256_Init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/sha.h, строка 62 · prototype

```
int SHA256_Init(SHA256_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858787"></a>

## SHA256_Update

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/sha.h, строка 63 · prototype

```
int SHA256_Update(SHA256_CTX * c,const void * data,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858788"></a>

## SHA256_Final

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/sha.h, строка 64 · prototype

```
int SHA256_Final(unsigned char * md,SHA256_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858789"></a>

## SHA256

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/sha.h, строка 65 · prototype

```
unsigned char * SHA256(const unsigned char * d,size_t n,unsigned char * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858790"></a>

## SHA256_Transform

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/sha.h, строка 66 · prototype

```
void SHA256_Transform(SHA256_CTX * c,const unsigned char * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858791"></a>

## SHA384_Init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/sha.h, строка 105 · prototype

```
int SHA384_Init(SHA512_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858792"></a>

## SHA384_Update

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/sha.h, строка 106 · prototype

```
int SHA384_Update(SHA512_CTX * c,const void * data,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858793"></a>

## SHA384_Final

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/sha.h, строка 107 · prototype

```
int SHA384_Final(unsigned char * md,SHA512_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858794"></a>

## SHA384

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/sha.h, строка 108 · prototype

```
unsigned char * SHA384(const unsigned char * d,size_t n,unsigned char * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858795"></a>

## SHA512_Init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/sha.h, строка 109 · prototype

```
int SHA512_Init(SHA512_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858796"></a>

## SHA512_Update

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/sha.h, строка 110 · prototype

```
int SHA512_Update(SHA512_CTX * c,const void * data,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858797"></a>

## SHA512_Final

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/sha.h, строка 111 · prototype

```
int SHA512_Final(unsigned char * md,SHA512_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858798"></a>

## SHA512

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/sha.h, строка 112 · prototype

```
unsigned char * SHA512(const unsigned char * d,size_t n,unsigned char * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858799"></a>

## SHA512_Transform

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/sha.h, строка 113 · prototype

```
void SHA512_Transform(SHA512_CTX * c,const unsigned char * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858800"></a>

## SRP_user_pwd_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/srp.h, строка 50 · prototype

```
void SRP_user_pwd_free(SRP_user_pwd * user_pwd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858801"></a>

## SRP_VBASE_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/srp.h, строка 55 · prototype

```
SRP_VBASE_st::STACK_OF(SRP_user_pwd)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858802"></a>

## SRP_VBASE_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/srp.h, строка 56 · prototype

```
SRP_VBASE_st::STACK_OF(SRP_gN_cache)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858803"></a>

## DEFINE_STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/srp.h, строка 72 · prototype

```
DEFINE_STACK_OF(SRP_gN)
```

[Одноимённые определения макроса](macros.md#macro-449)

<a id="sym-1858804"></a>

## SRP_VBASE_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/srp.h, строка 75 · prototype

```
void SRP_VBASE_free(SRP_VBASE * vb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858805"></a>

## SRP_VBASE_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/srp.h, строка 76 · prototype

```
int SRP_VBASE_init(SRP_VBASE * vb,char * verifier_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858806"></a>

## DEPRECATEDIN_1_1_0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/srp.h, строка 79 · prototype

```
DEPRECATEDIN_1_1_0(SRP_user_pwd * SRP_VBASE_get_by_user (SRP_VBASE * vb,char * username))
```

[Одноимённые определения макроса](macros.md#macro-461)

Комментарий исходника

```
This method ignores the configured seed and fails for an unknown user.
```

<a id="sym-1858807"></a>

## SRP_create_verifier

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/srp.h, строка 83 · prototype

```
char * SRP_create_verifier(const char * user,const char * pass,char ** salt,char ** verifier,const char * N,const char * g)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858808"></a>

## SRP_create_verifier_BN

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/srp.h, строка 85 · prototype

```
int SRP_create_verifier_BN(const char * user,const char * pass,BIGNUM ** salt,BIGNUM ** verifier,const BIGNUM * N,const BIGNUM * g)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858809"></a>

## SRP_check_known_gN_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/srp.h, строка 110 · prototype

```
char * SRP_check_known_gN_param(const BIGNUM * g,const BIGNUM * N)
```

Комментарий исходника

```
see srp.c
```

<a id="sym-1858810"></a>

## SRP_get_default_gN

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/srp.h, строка 111 · prototype

```
SRP_gN * SRP_get_default_gN(const char * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858811"></a>

## SRP_Calc_server_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/srp.h, строка 114 · prototype

```
BIGNUM * SRP_Calc_server_key(const BIGNUM * A,const BIGNUM * v,const BIGNUM * u,const BIGNUM * b,const BIGNUM * N)
```

Комментарий исходника

```
server side ....
```

<a id="sym-1858812"></a>

## SRP_Calc_B

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/srp.h, строка 116 · prototype

```
BIGNUM * SRP_Calc_B(const BIGNUM * b,const BIGNUM * N,const BIGNUM * g,const BIGNUM * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858813"></a>

## SRP_Verify_A_mod_N

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/srp.h, строка 118 · prototype

```
int SRP_Verify_A_mod_N(const BIGNUM * A,const BIGNUM * N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858814"></a>

## SRP_Calc_u

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/srp.h, строка 119 · prototype

```
BIGNUM * SRP_Calc_u(const BIGNUM * A,const BIGNUM * B,const BIGNUM * N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858815"></a>

## SRP_Calc_x

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/srp.h, строка 122 · prototype

```
BIGNUM * SRP_Calc_x(const BIGNUM * s,const char * user,const char * pass)
```

Комментарий исходника

```
client side ....
```

<a id="sym-1858816"></a>

## SRP_Calc_A

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/srp.h, строка 123 · prototype

```
BIGNUM * SRP_Calc_A(const BIGNUM * a,const BIGNUM * N,const BIGNUM * g)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858817"></a>

## SRP_Calc_client_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/srp.h, строка 124 · prototype

```
BIGNUM * SRP_Calc_client_key(const BIGNUM * N,const BIGNUM * B,const BIGNUM * g,const BIGNUM * x,const BIGNUM * a,const BIGNUM * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858818"></a>

## SRP_Verify_B_mod_N

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/srp.h, строка 126 · prototype

```
int SRP_Verify_B_mod_N(const BIGNUM * B,const BIGNUM * N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858819"></a>

## SSL_CTX_set_tlsext_use_srtp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/srtp.h, строка 38 · prototype

```
__owur int SSL_CTX_set_tlsext_use_srtp(SSL_CTX * ctx,const char * profiles)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858820"></a>

## SSL_set_tlsext_use_srtp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/srtp.h, строка 39 · prototype

```
__owur int SSL_set_tlsext_use_srtp(SSL * ssl,const char * profiles)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858821"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/srtp.h, строка 41 · prototype

```
__owur STACK_OF(SRTP_PROTECTION_PROFILE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858822"></a>

## SSL_get_selected_srtp_profile

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/srtp.h, строка 42 · prototype

```
__owur SRTP_PROTECTION_PROFILE * SSL_get_selected_srtp_profile(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858823"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 218 · prototype

```
STACK_OF(SSL_CIPHER)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858824"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 219 · prototype

```
STACK_OF(SSL_COMP)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858825"></a>

## SSL_CTX_get_options

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 583 · prototype

```
unsigned long SSL_CTX_get_options(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858826"></a>

## SSL_get_options

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 584 · prototype

```
unsigned long SSL_get_options(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858827"></a>

## SSL_CTX_clear_options

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 585 · prototype

```
unsigned long SSL_CTX_clear_options(SSL_CTX * ctx,unsigned long op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858828"></a>

## SSL_clear_options

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 586 · prototype

```
unsigned long SSL_clear_options(SSL * s,unsigned long op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858829"></a>

## SSL_CTX_set_options

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 587 · prototype

```
unsigned long SSL_CTX_set_options(SSL_CTX * ctx,unsigned long op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858830"></a>

## SSL_set_options

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 588 · prototype

```
unsigned long SSL_set_options(SSL * s,unsigned long op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858831"></a>

## SSL_CTX_set_msg_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 626 · prototype

```
void SSL_CTX_set_msg_callback(SSL_CTX * ctx,void (* cb)(int write_p,int version,int content_type,const void * buf,size_t len,SSL * ssl,void * arg))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858832"></a>

## SSL_set_msg_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 630 · prototype

```
void SSL_set_msg_callback(SSL * ssl,void (* cb)(int write_p,int version,int content_type,const void * buf,size_t len,SSL * ssl,void * arg))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858833"></a>

## SSL_SRP_CTX_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 643 · prototype

```
__owur int SSL_SRP_CTX_init(SSL * s)
```

Комментарий исходника

```
see tls_srp.c
```

<a id="sym-1858834"></a>

## SSL_CTX_SRP_CTX_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 644 · prototype

```
__owur int SSL_CTX_SRP_CTX_init(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858835"></a>

## SSL_SRP_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 645 · prototype

```
int SSL_SRP_CTX_free(SSL * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858836"></a>

## SSL_CTX_SRP_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 646 · prototype

```
int SSL_CTX_SRP_CTX_free(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858837"></a>

## SSL_srp_server_param_with_username

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 647 · prototype

```
__owur int SSL_srp_server_param_with_username(SSL * s,int * ad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858838"></a>

## SRP_Calc_A_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 648 · prototype

```
__owur int SRP_Calc_A_param(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858839"></a>

## LHASH_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 683 · prototype

```
LHASH_OF(SSL_SESSION)
```

[Одноимённые определения макроса](macros.md#macro-1521)

<a id="sym-1858840"></a>

## SSL_CTX_sess_set_new_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 709 · prototype

```
void SSL_CTX_sess_set_new_cb(SSL_CTX * ctx,int (* new_session_cb)(struct ssl_st * ssl,SSL_SESSION * sess))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858841"></a>

## SSL_CTX_sess_get_new_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 712 · prototype

```
int (*)(struct ssl_st * ssl,SSL_SESSION * sess) SSL_CTX_sess_get_new_cb(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858842"></a>

## SSL_CTX_sess_set_remove_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 714 · prototype

```
void SSL_CTX_sess_set_remove_cb(SSL_CTX * ctx,void (* remove_session_cb)(struct ssl_ctx_st * ctx,SSL_SESSION * sess))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858843"></a>

## SSL_CTX_sess_get_remove_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 718 · prototype

```
void (*)(struct ssl_ctx_st * ctx,SSL_SESSION * sess) SSL_CTX_sess_get_remove_cb(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858844"></a>

## SSL_CTX_sess_set_get_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 720 · prototype

```
void SSL_CTX_sess_set_get_cb(SSL_CTX * ctx,SSL_SESSION * (* get_session_cb)(struct ssl_st * ssl,const unsigned char * data,int len,int * copy))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858845"></a>

## SSL_CTX_sess_get_get_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 726 · prototype

```
SSL_SESSION * (*)(struct ssl_st * ssl,const unsigned char * data,int len,int * copy) SSL_CTX_sess_get_get_cb(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858846"></a>

## SSL_CTX_set_info_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 729 · prototype

```
void SSL_CTX_set_info_callback(SSL_CTX * ctx,void (* cb)(const SSL * ssl,int type,int val))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858847"></a>

## SSL_CTX_get_info_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 731 · prototype

```
void (*)(const SSL * ssl,int type,int val) SSL_CTX_get_info_callback(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858848"></a>

## SSL_CTX_set_client_cert_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 733 · prototype

```
void SSL_CTX_set_client_cert_cb(SSL_CTX * ctx,int (* client_cert_cb)(SSL * ssl,X509 ** x509,EVP_PKEY ** pkey))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858849"></a>

## SSL_CTX_get_client_cert_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 736 · prototype

```
int (*)(SSL * ssl,X509 ** x509,EVP_PKEY ** pkey) SSL_CTX_get_client_cert_cb(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858850"></a>

## SSL_CTX_set_client_cert_engine

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 739 · prototype

```
__owur int SSL_CTX_set_client_cert_engine(SSL_CTX * ctx,ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858851"></a>

## SSL_CTX_set_cookie_generate_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 741 · prototype

```
void SSL_CTX_set_cookie_generate_cb(SSL_CTX * ctx,int (* app_gen_cookie_cb)(SSL * ssl,unsigned char * cookie,unsigned int * cookie_len))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858852"></a>

## SSL_CTX_set_cookie_verify_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 747 · prototype

```
void SSL_CTX_set_cookie_verify_cb(SSL_CTX * ctx,int (* app_verify_cookie_cb)(SSL * ssl,const unsigned char * cookie,unsigned int cookie_len))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858853"></a>

## SSL_CTX_set_stateless_cookie_generate_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 754 · prototype

```
void SSL_CTX_set_stateless_cookie_generate_cb(SSL_CTX * ctx,int (* gen_stateless_cookie_cb)(SSL * ssl,unsigned char * cookie,size_t * cookie_len))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858854"></a>

## SSL_CTX_set_stateless_cookie_verify_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 759 · prototype

```
void SSL_CTX_set_stateless_cookie_verify_cb(SSL_CTX * ctx,int (* verify_stateless_cookie_cb)(SSL * ssl,const unsigned char * cookie,size_t cookie_len))
```

Реализация для этой записи пока не установлена.

<a id="sym-1858855"></a>

## SSL_CTX_set_next_protos_advertised_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 770 · prototype

```
void SSL_CTX_set_next_protos_advertised_cb(SSL_CTX * s,SSL_CTX_npn_advertised_cb_func cb,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858856"></a>

## SSL_CTX_set_next_proto_select_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 781 · prototype

```
void SSL_CTX_set_next_proto_select_cb(SSL_CTX * s,SSL_CTX_npn_select_cb_func cb,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858857"></a>

## SSL_get0_next_proto_negotiated

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 786 · prototype

```
void SSL_get0_next_proto_negotiated(const SSL * s,const unsigned char ** data,unsigned * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858858"></a>

## SSL_select_next_proto

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 791 · prototype

```
__owur int SSL_select_next_proto(unsigned char ** out,unsigned char * outlen,const unsigned char * in,unsigned int inlen,const unsigned char * client,unsigned int client_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858859"></a>

## SSL_CTX_set_alpn_protos

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 800 · prototype

```
__owur int SSL_CTX_set_alpn_protos(SSL_CTX * ctx,const unsigned char * protos,unsigned int protos_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858860"></a>

## SSL_set_alpn_protos

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 802 · prototype

```
__owur int SSL_set_alpn_protos(SSL * ssl,const unsigned char * protos,unsigned int protos_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858861"></a>

## SSL_CTX_set_alpn_select_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 810 · prototype

```
void SSL_CTX_set_alpn_select_cb(SSL_CTX * ctx,SSL_CTX_alpn_select_cb_func cb,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858862"></a>

## SSL_get0_alpn_selected

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 813 · prototype

```
void SSL_get0_alpn_selected(const SSL * ssl,const unsigned char ** data,unsigned int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858863"></a>

## SSL_CTX_set_psk_client_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 829 · prototype

```
void SSL_CTX_set_psk_client_callback(SSL_CTX * ctx,SSL_psk_client_cb_func cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858864"></a>

## SSL_set_psk_client_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 830 · prototype

```
void SSL_set_psk_client_callback(SSL * ssl,SSL_psk_client_cb_func cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858865"></a>

## SSL_CTX_set_psk_server_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 836 · prototype

```
void SSL_CTX_set_psk_server_callback(SSL_CTX * ctx,SSL_psk_server_cb_func cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858866"></a>

## SSL_set_psk_server_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 837 · prototype

```
void SSL_set_psk_server_callback(SSL * ssl,SSL_psk_server_cb_func cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858867"></a>

## SSL_CTX_use_psk_identity_hint

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 839 · prototype

```
__owur int SSL_CTX_use_psk_identity_hint(SSL_CTX * ctx,const char * identity_hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858868"></a>

## SSL_use_psk_identity_hint

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 840 · prototype

```
__owur int SSL_use_psk_identity_hint(SSL * s,const char * identity_hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858869"></a>

## SSL_get_psk_identity_hint

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 841 · prototype

```
const char * SSL_get_psk_identity_hint(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858870"></a>

## SSL_get_psk_identity

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 842 · prototype

```
const char * SSL_get_psk_identity(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858871"></a>

## SSL_set_psk_find_session_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 854 · prototype

```
void SSL_set_psk_find_session_callback(SSL * s,SSL_psk_find_session_cb_func cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858872"></a>

## SSL_CTX_set_psk_find_session_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 855 · prototype

```
void SSL_CTX_set_psk_find_session_callback(SSL_CTX * ctx,SSL_psk_find_session_cb_func cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858873"></a>

## SSL_set_psk_use_session_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 857 · prototype

```
void SSL_set_psk_use_session_callback(SSL * s,SSL_psk_use_session_cb_func cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858874"></a>

## SSL_CTX_set_psk_use_session_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 858 · prototype

```
void SSL_CTX_set_psk_use_session_callback(SSL_CTX * ctx,SSL_psk_use_session_cb_func cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858875"></a>

## SSL_CTX_has_client_custom_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 863 · prototype

```
__owur int SSL_CTX_has_client_custom_ext(const SSL_CTX * ctx,unsigned int ext_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858876"></a>

## SSL_CTX_add_client_custom_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 866 · prototype

```
__owur int SSL_CTX_add_client_custom_ext(SSL_CTX * ctx,unsigned int ext_type,custom_ext_add_cb add_cb,custom_ext_free_cb free_cb,void * add_arg,custom_ext_parse_cb parse_cb,void * parse_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858877"></a>

## SSL_CTX_add_server_custom_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 874 · prototype

```
__owur int SSL_CTX_add_server_custom_ext(SSL_CTX * ctx,unsigned int ext_type,custom_ext_add_cb add_cb,custom_ext_free_cb free_cb,void * add_arg,custom_ext_parse_cb parse_cb,void * parse_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858878"></a>

## SSL_CTX_add_custom_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 882 · prototype

```
__owur int SSL_CTX_add_custom_ext(SSL_CTX * ctx,unsigned int ext_type,unsigned int context,SSL_custom_ext_add_cb_ex add_cb,SSL_custom_ext_free_cb_ex free_cb,void * add_arg,SSL_custom_ext_parse_cb_ex parse_cb,void * parse_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858879"></a>

## SSL_extension_supported

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 890 · prototype

```
__owur int SSL_extension_supported(unsigned int ext_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858880"></a>

## SSL_CTX_set_keylog_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 923 · prototype

```
void SSL_CTX_set_keylog_callback(SSL_CTX * ctx,SSL_CTX_keylog_cb_func cb)
```

Комментарий исходника

```
SSL_CTX_set_keylog_callback configures a callback to log key material. This
is intended for debugging use with tools like Wireshark. The cb function
should log line followed by a newline.
```

<a id="sym-1858881"></a>

## SSL_CTX_get_keylog_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 929 · prototype

```
SSL_CTX_keylog_cb_func SSL_CTX_get_keylog_callback(const SSL_CTX * ctx)
```

Комментарий исходника

```
SSL_CTX_get_keylog_callback returns the callback configured by
SSL_CTX_set_keylog_callback.
```

<a id="sym-1858882"></a>

## SSL_CTX_set_max_early_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 931 · prototype

```
int SSL_CTX_set_max_early_data(SSL_CTX * ctx,uint32_t max_early_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858883"></a>

## SSL_CTX_get_max_early_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 932 · prototype

```
uint32_t SSL_CTX_get_max_early_data(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858884"></a>

## SSL_set_max_early_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 933 · prototype

```
int SSL_set_max_early_data(SSL * s,uint32_t max_early_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858885"></a>

## SSL_get_max_early_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 934 · prototype

```
uint32_t SSL_get_max_early_data(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858886"></a>

## SSL_CTX_set_recv_max_early_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 935 · prototype

```
int SSL_CTX_set_recv_max_early_data(SSL_CTX * ctx,uint32_t recv_max_early_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858887"></a>

## SSL_CTX_get_recv_max_early_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 936 · prototype

```
uint32_t SSL_CTX_get_recv_max_early_data(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858888"></a>

## SSL_set_recv_max_early_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 937 · prototype

```
int SSL_set_recv_max_early_data(SSL * s,uint32_t recv_max_early_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858889"></a>

## SSL_get_recv_max_early_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 938 · prototype

```
uint32_t SSL_get_recv_max_early_data(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858890"></a>

## SSL_in_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1074 · prototype

```
int SSL_in_init(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858891"></a>

## SSL_in_before

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1075 · prototype

```
int SSL_in_before(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858892"></a>

## SSL_is_init_finished

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1076 · prototype

```
int SSL_is_init_finished(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858893"></a>

## SSL_get_finished

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1092 · prototype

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

<a id="sym-1858894"></a>

## SSL_get_peer_finished

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1093 · prototype

```
size_t SSL_get_peer_finished(const SSL * s,void * buf,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858895"></a>

## DECLARE_PEM_rw

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1127 · prototype

```
DECLARE_PEM_rw(SSL_SESSION,SSL_SESSION)
```

[Одноимённые определения макроса](macros.md#macro-350)

<a id="sym-1858896"></a>

## BIO_new_ssl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1506 · prototype

```
__owur BIO * BIO_new_ssl(SSL_CTX * ctx,int client)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858897"></a>

## BIO_new_ssl_connect

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1507 · prototype

```
__owur BIO * BIO_new_ssl_connect(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858898"></a>

## BIO_new_buffer_ssl_connect

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1508 · prototype

```
__owur BIO * BIO_new_buffer_ssl_connect(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858899"></a>

## BIO_ssl_copy_session_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1509 · prototype

```
__owur int BIO_ssl_copy_session_id(BIO * to,BIO * from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858900"></a>

## BIO_ssl_shutdown

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1510 · prototype

```
void BIO_ssl_shutdown(BIO * ssl_bio)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858901"></a>

## SSL_CTX_set_cipher_list

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1512 · prototype

```
__owur int SSL_CTX_set_cipher_list(SSL_CTX *,const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858902"></a>

## SSL_CTX_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1513 · prototype

```
__owur SSL_CTX * SSL_CTX_new(const SSL_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858903"></a>

## SSL_CTX_up_ref

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1514 · prototype

```
int SSL_CTX_up_ref(SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858904"></a>

## SSL_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1515 · prototype

```
void SSL_CTX_free(SSL_CTX *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858905"></a>

## SSL_CTX_set_timeout

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1516 · prototype

```
__owur long SSL_CTX_set_timeout(SSL_CTX * ctx,long t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858906"></a>

## SSL_CTX_get_timeout

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1517 · prototype

```
__owur long SSL_CTX_get_timeout(const SSL_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858907"></a>

## SSL_CTX_get_cert_store

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1518 · prototype

```
__owur X509_STORE * SSL_CTX_get_cert_store(const SSL_CTX *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858908"></a>

## SSL_CTX_set_cert_store

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1519 · prototype

```
void SSL_CTX_set_cert_store(SSL_CTX *,X509_STORE *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858909"></a>

## SSL_CTX_set1_cert_store

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1520 · prototype

```
void SSL_CTX_set1_cert_store(SSL_CTX *,X509_STORE *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858910"></a>

## SSL_want

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1521 · prototype

```
__owur int SSL_want(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858911"></a>

## SSL_clear

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1522 · prototype

```
__owur int SSL_clear(SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858912"></a>

## SSL_CTX_flush_sessions

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1524 · prototype

```
void SSL_CTX_flush_sessions(SSL_CTX * ctx,long tm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858913"></a>

## SSL_get_current_cipher

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1526 · prototype

```
__owur const SSL_CIPHER * SSL_get_current_cipher(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858914"></a>

## SSL_get_pending_cipher

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1527 · prototype

```
__owur const SSL_CIPHER * SSL_get_pending_cipher(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858915"></a>

## SSL_CIPHER_get_bits

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1528 · prototype

```
__owur int SSL_CIPHER_get_bits(const SSL_CIPHER * c,int * alg_bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858916"></a>

## SSL_CIPHER_get_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1529 · prototype

```
__owur const char * SSL_CIPHER_get_version(const SSL_CIPHER * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858917"></a>

## SSL_CIPHER_get_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1530 · prototype

```
__owur const char * SSL_CIPHER_get_name(const SSL_CIPHER * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858918"></a>

## SSL_CIPHER_standard_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1531 · prototype

```
__owur const char * SSL_CIPHER_standard_name(const SSL_CIPHER * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858919"></a>

## OPENSSL_cipher_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1532 · prototype

```
__owur const char * OPENSSL_cipher_name(const char * rfc_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858920"></a>

## SSL_CIPHER_get_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1533 · prototype

```
__owur uint32_t SSL_CIPHER_get_id(const SSL_CIPHER * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858921"></a>

## SSL_CIPHER_get_protocol_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1534 · prototype

```
__owur uint16_t SSL_CIPHER_get_protocol_id(const SSL_CIPHER * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858922"></a>

## SSL_CIPHER_get_kx_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1535 · prototype

```
__owur int SSL_CIPHER_get_kx_nid(const SSL_CIPHER * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858923"></a>

## SSL_CIPHER_get_auth_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1536 · prototype

```
__owur int SSL_CIPHER_get_auth_nid(const SSL_CIPHER * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858924"></a>

## SSL_CIPHER_get_handshake_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1537 · prototype

```
__owur const EVP_MD * SSL_CIPHER_get_handshake_digest(const SSL_CIPHER * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858925"></a>

## SSL_CIPHER_is_aead

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1538 · prototype

```
__owur int SSL_CIPHER_is_aead(const SSL_CIPHER * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858926"></a>

## SSL_get_fd

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1540 · prototype

```
__owur int SSL_get_fd(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858927"></a>

## SSL_get_rfd

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1541 · prototype

```
__owur int SSL_get_rfd(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858928"></a>

## SSL_get_wfd

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1542 · prototype

```
__owur int SSL_get_wfd(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858929"></a>

## SSL_get_cipher_list

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1543 · prototype

```
__owur const char * SSL_get_cipher_list(const SSL * s,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858930"></a>

## SSL_get_shared_ciphers

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1544 · prototype

```
__owur char * SSL_get_shared_ciphers(const SSL * s,char * buf,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858931"></a>

## SSL_get_read_ahead

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1545 · prototype

```
__owur int SSL_get_read_ahead(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858932"></a>

## SSL_pending

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1546 · prototype

```
__owur int SSL_pending(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858933"></a>

## SSL_has_pending

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1547 · prototype

```
__owur int SSL_has_pending(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858934"></a>

## SSL_set_fd

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1549 · prototype

```
__owur int SSL_set_fd(SSL * s,int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858935"></a>

## SSL_set_rfd

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1550 · prototype

```
__owur int SSL_set_rfd(SSL * s,int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858936"></a>

## SSL_set_wfd

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1551 · prototype

```
__owur int SSL_set_wfd(SSL * s,int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858937"></a>

## SSL_set0_rbio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1553 · prototype

```
void SSL_set0_rbio(SSL * s,BIO * rbio)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858938"></a>

## SSL_set0_wbio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1554 · prototype

```
void SSL_set0_wbio(SSL * s,BIO * wbio)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858939"></a>

## SSL_set_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1555 · prototype

```
void SSL_set_bio(SSL * s,BIO * rbio,BIO * wbio)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858940"></a>

## SSL_get_rbio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1556 · prototype

```
__owur BIO * SSL_get_rbio(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858941"></a>

## SSL_get_wbio

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1557 · prototype

```
__owur BIO * SSL_get_wbio(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858942"></a>

## SSL_set_cipher_list

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1558 · prototype

```
__owur int SSL_set_cipher_list(SSL * s,const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858943"></a>

## SSL_CTX_set_ciphersuites

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1559 · prototype

```
__owur int SSL_CTX_set_ciphersuites(SSL_CTX * ctx,const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858944"></a>

## SSL_set_ciphersuites

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1560 · prototype

```
__owur int SSL_set_ciphersuites(SSL * s,const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858945"></a>

## SSL_set_read_ahead

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1561 · prototype

```
void SSL_set_read_ahead(SSL * s,int yes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858946"></a>

## SSL_get_verify_mode

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1562 · prototype

```
__owur int SSL_get_verify_mode(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858947"></a>

## SSL_get_verify_depth

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1563 · prototype

```
__owur int SSL_get_verify_depth(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858948"></a>

## SSL_get_verify_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1564 · prototype

```
__owur SSL_verify_cb SSL_get_verify_callback(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858949"></a>

## SSL_set_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1565 · prototype

```
void SSL_set_verify(SSL * s,int mode,SSL_verify_cb callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858950"></a>

## SSL_set_verify_depth

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1566 · prototype

```
void SSL_set_verify_depth(SSL * s,int depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858951"></a>

## SSL_set_cert_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1567 · prototype

```
void SSL_set_cert_cb(SSL * s,int (* cb)(SSL * ssl,void * arg),void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858952"></a>

## SSL_use_RSAPrivateKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1569 · prototype

```
__owur int SSL_use_RSAPrivateKey(SSL * ssl,RSA * rsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858953"></a>

## SSL_use_RSAPrivateKey_ASN1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1570 · prototype

```
__owur int SSL_use_RSAPrivateKey_ASN1(SSL * ssl,const unsigned char * d,long len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858954"></a>

## SSL_use_PrivateKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1573 · prototype

```
__owur int SSL_use_PrivateKey(SSL * ssl,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858955"></a>

## SSL_use_PrivateKey_ASN1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1574 · prototype

```
__owur int SSL_use_PrivateKey_ASN1(int pk,SSL * ssl,const unsigned char * d,long len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858956"></a>

## SSL_use_certificate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1576 · prototype

```
__owur int SSL_use_certificate(SSL * ssl,X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858957"></a>

## SSL_use_certificate_ASN1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1577 · prototype

```
__owur int SSL_use_certificate_ASN1(SSL * ssl,const unsigned char * d,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858958"></a>

## SSL_use_cert_and_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1578 · prototype

```
__owur int SSL_use_cert_and_key(SSL * ssl,X509 * x509,EVP_PKEY * privatekey,STACK_OF (X509)* chain,int override)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858959"></a>

## SSL_CTX_use_serverinfo

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1587 · prototype

```
__owur int SSL_CTX_use_serverinfo(SSL_CTX * ctx,const unsigned char * serverinfo,size_t serverinfo_length)
```

Комментарий исходника

```
Set serverinfo data for the current active cert.
```

<a id="sym-1858960"></a>

## SSL_CTX_use_serverinfo_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1589 · prototype

```
__owur int SSL_CTX_use_serverinfo_ex(SSL_CTX * ctx,unsigned int version,const unsigned char * serverinfo,size_t serverinfo_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858961"></a>

## SSL_CTX_use_serverinfo_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1592 · prototype

```
__owur int SSL_CTX_use_serverinfo_file(SSL_CTX * ctx,const char * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858962"></a>

## SSL_use_RSAPrivateKey_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1595 · prototype

```
__owur int SSL_use_RSAPrivateKey_file(SSL * ssl,const char * file,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858963"></a>

## SSL_use_PrivateKey_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1598 · prototype

```
__owur int SSL_use_PrivateKey_file(SSL * ssl,const char * file,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858964"></a>

## SSL_use_certificate_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1599 · prototype

```
__owur int SSL_use_certificate_file(SSL * ssl,const char * file,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858965"></a>

## SSL_CTX_use_RSAPrivateKey_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1602 · prototype

```
__owur int SSL_CTX_use_RSAPrivateKey_file(SSL_CTX * ctx,const char * file,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858966"></a>

## SSL_CTX_use_PrivateKey_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1605 · prototype

```
__owur int SSL_CTX_use_PrivateKey_file(SSL_CTX * ctx,const char * file,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858967"></a>

## SSL_CTX_use_certificate_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1607 · prototype

```
__owur int SSL_CTX_use_certificate_file(SSL_CTX * ctx,const char * file,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858968"></a>

## SSL_CTX_use_certificate_chain_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1610 · prototype

```
__owur int SSL_CTX_use_certificate_chain_file(SSL_CTX * ctx,const char * file)
```

Комментарий исходника

```
PEM type
```

<a id="sym-1858969"></a>

## SSL_use_certificate_chain_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1611 · prototype

```
__owur int SSL_use_certificate_chain_file(SSL * ssl,const char * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858970"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1612 · prototype

```
__owur STACK_OF(X509_NAME)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1858971"></a>

## SSL_add_file_cert_subjects_to_stack

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1613 · prototype

```
__owur int SSL_add_file_cert_subjects_to_stack(STACK_OF (X509_NAME)* stackCAs,const char * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858972"></a>

## SSL_add_dir_cert_subjects_to_stack

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1615 · prototype

```
int SSL_add_dir_cert_subjects_to_stack(STACK_OF (X509_NAME)* stackCAs,const char * dir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858973"></a>

## SSL_state_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1624 · prototype

```
__owur const char * SSL_state_string(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858974"></a>

## SSL_rstate_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1625 · prototype

```
__owur const char * SSL_rstate_string(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858975"></a>

## SSL_state_string_long

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1626 · prototype

```
__owur const char * SSL_state_string_long(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858976"></a>

## SSL_rstate_string_long

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1627 · prototype

```
__owur const char * SSL_rstate_string_long(const SSL * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858977"></a>

## SSL_SESSION_get_time

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1628 · prototype

```
__owur long SSL_SESSION_get_time(const SSL_SESSION * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858978"></a>

## SSL_SESSION_set_time

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1629 · prototype

```
__owur long SSL_SESSION_set_time(SSL_SESSION * s,long t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858979"></a>

## SSL_SESSION_get_timeout

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1630 · prototype

```
__owur long SSL_SESSION_get_timeout(const SSL_SESSION * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858980"></a>

## SSL_SESSION_set_timeout

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1631 · prototype

```
__owur long SSL_SESSION_set_timeout(SSL_SESSION * s,long t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858981"></a>

## SSL_SESSION_get_protocol_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1632 · prototype

```
__owur int SSL_SESSION_get_protocol_version(const SSL_SESSION * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858982"></a>

## SSL_SESSION_set_protocol_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1633 · prototype

```
__owur int SSL_SESSION_set_protocol_version(SSL_SESSION * s,int version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858983"></a>

## SSL_SESSION_get0_hostname

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1635 · prototype

```
__owur const char * SSL_SESSION_get0_hostname(const SSL_SESSION * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858984"></a>

## SSL_SESSION_set1_hostname

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1636 · prototype

```
__owur int SSL_SESSION_set1_hostname(SSL_SESSION * s,const char * hostname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858985"></a>

## SSL_SESSION_get0_alpn_selected

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1637 · prototype

```
void SSL_SESSION_get0_alpn_selected(const SSL_SESSION * s,const unsigned char ** alpn,size_t * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858986"></a>

## SSL_SESSION_set1_alpn_selected

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1640 · prototype

```
__owur int SSL_SESSION_set1_alpn_selected(SSL_SESSION * s,const unsigned char * alpn,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858987"></a>

## SSL_SESSION_get0_cipher

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1643 · prototype

```
__owur const SSL_CIPHER * SSL_SESSION_get0_cipher(const SSL_SESSION * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858988"></a>

## SSL_SESSION_set_cipher

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1644 · prototype

```
__owur int SSL_SESSION_set_cipher(SSL_SESSION * s,const SSL_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858989"></a>

## SSL_SESSION_has_ticket

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1645 · prototype

```
__owur int SSL_SESSION_has_ticket(const SSL_SESSION * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858990"></a>

## SSL_SESSION_get_ticket_lifetime_hint

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1646 · prototype

```
__owur unsigned long SSL_SESSION_get_ticket_lifetime_hint(const SSL_SESSION * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858991"></a>

## SSL_SESSION_get0_ticket

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1647 · prototype

```
void SSL_SESSION_get0_ticket(const SSL_SESSION * s,const unsigned char ** tick,size_t * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858992"></a>

## SSL_SESSION_get_max_early_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1649 · prototype

```
__owur uint32_t SSL_SESSION_get_max_early_data(const SSL_SESSION * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858993"></a>

## SSL_SESSION_set_max_early_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1650 · prototype

```
__owur int SSL_SESSION_set_max_early_data(SSL_SESSION * s,uint32_t max_early_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858994"></a>

## SSL_copy_session_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1652 · prototype

```
__owur int SSL_copy_session_id(SSL * to,const SSL * from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858995"></a>

## SSL_SESSION_get0_peer

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1653 · prototype

```
__owur X509 * SSL_SESSION_get0_peer(SSL_SESSION * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858996"></a>

## SSL_SESSION_set1_id_context

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1654 · prototype

```
__owur int SSL_SESSION_set1_id_context(SSL_SESSION * s,const unsigned char * sid_ctx,unsigned int sid_ctx_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858997"></a>

## SSL_SESSION_set1_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1657 · prototype

```
__owur int SSL_SESSION_set1_id(SSL_SESSION * s,const unsigned char * sid,unsigned int sid_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858998"></a>

## SSL_SESSION_is_resumable

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1659 · prototype

```
__owur int SSL_SESSION_is_resumable(const SSL_SESSION * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858999"></a>

## SSL_SESSION_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1661 · prototype

```
__owur SSL_SESSION * SSL_SESSION_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1859000"></a>

## SSL_SESSION_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ssl.h, строка 1662 · prototype

```
__owur SSL_SESSION * SSL_SESSION_dup(SSL_SESSION * src)
```

Реализация для этой записи пока не установлена.

