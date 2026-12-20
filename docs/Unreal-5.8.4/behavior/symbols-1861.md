# Записи 1860001–1861000

[По модулям](README.md) · [Предыдущий том](symbols-1860.md) · [Следующий том](symbols-1862.md)

<a id="sym-1860001"></a>

## X509_EXTENSION_get_object

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 909 · prototype

```
ASN1_OBJECT * X509_EXTENSION_get_object(X509_EXTENSION * ex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860002"></a>

## X509_EXTENSION_get_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 910 · prototype

```
ASN1_OCTET_STRING * X509_EXTENSION_get_data(X509_EXTENSION * ne)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860003"></a>

## X509_EXTENSION_get_critical

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 911 · prototype

```
int X509_EXTENSION_get_critical(const X509_EXTENSION * ex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860004"></a>

## X509at_get_attr_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 913 · prototype

```
int X509at_get_attr_count(const STACK_OF (X509_ATTRIBUTE)* x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860005"></a>

## X509at_get_attr_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 914 · prototype

```
int X509at_get_attr_by_NID(const STACK_OF (X509_ATTRIBUTE)* x,int nid,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860006"></a>

## X509at_get_attr_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 916 · prototype

```
int X509at_get_attr_by_OBJ(const STACK_OF (X509_ATTRIBUTE)* sk,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860007"></a>

## X509at_get_attr

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 918 · prototype

```
X509_ATTRIBUTE * X509at_get_attr(const STACK_OF (X509_ATTRIBUTE)* x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860008"></a>

## X509at_delete_attr

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 919 · prototype

```
X509_ATTRIBUTE * X509at_delete_attr(STACK_OF (X509_ATTRIBUTE)* x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860009"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 920 · prototype

```
STACK_OF(X509_ATTRIBUTE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860010"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 922 · prototype

```
STACK_OF(X509_ATTRIBUTE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860011"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 927 · prototype

```
STACK_OF(X509_ATTRIBUTE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860012"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 931 · prototype

```
STACK_OF(X509_ATTRIBUTE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860013"></a>

## X509at_get0_data_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 936 · prototype

```
void * X509at_get0_data_by_OBJ(const STACK_OF (X509_ATTRIBUTE)* x,const ASN1_OBJECT * obj,int lastpos,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860014"></a>

## X509_ATTRIBUTE_create_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 938 · prototype

```
X509_ATTRIBUTE * X509_ATTRIBUTE_create_by_NID(X509_ATTRIBUTE ** attr,int nid,int atrtype,const void * data,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860015"></a>

## X509_ATTRIBUTE_create_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 941 · prototype

```
X509_ATTRIBUTE * X509_ATTRIBUTE_create_by_OBJ(X509_ATTRIBUTE ** attr,const ASN1_OBJECT * obj,int atrtype,const void * data,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860016"></a>

## X509_ATTRIBUTE_create_by_txt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 945 · prototype

```
X509_ATTRIBUTE * X509_ATTRIBUTE_create_by_txt(X509_ATTRIBUTE ** attr,const char * atrname,int type,const unsigned char * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860017"></a>

## X509_ATTRIBUTE_set1_object

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 949 · prototype

```
int X509_ATTRIBUTE_set1_object(X509_ATTRIBUTE * attr,const ASN1_OBJECT * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860018"></a>

## X509_ATTRIBUTE_set1_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 950 · prototype

```
int X509_ATTRIBUTE_set1_data(X509_ATTRIBUTE * attr,int attrtype,const void * data,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860019"></a>

## X509_ATTRIBUTE_get0_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 952 · prototype

```
void * X509_ATTRIBUTE_get0_data(X509_ATTRIBUTE * attr,int idx,int atrtype,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860020"></a>

## X509_ATTRIBUTE_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 954 · prototype

```
int X509_ATTRIBUTE_count(const X509_ATTRIBUTE * attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860021"></a>

## X509_ATTRIBUTE_get0_object

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 955 · prototype

```
ASN1_OBJECT * X509_ATTRIBUTE_get0_object(X509_ATTRIBUTE * attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860022"></a>

## X509_ATTRIBUTE_get0_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 956 · prototype

```
ASN1_TYPE * X509_ATTRIBUTE_get0_type(X509_ATTRIBUTE * attr,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860023"></a>

## EVP_PKEY_get_attr_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 958 · prototype

```
int EVP_PKEY_get_attr_count(const EVP_PKEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860024"></a>

## EVP_PKEY_get_attr_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 959 · prototype

```
int EVP_PKEY_get_attr_by_NID(const EVP_PKEY * key,int nid,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860025"></a>

## EVP_PKEY_get_attr_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 960 · prototype

```
int EVP_PKEY_get_attr_by_OBJ(const EVP_PKEY * key,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860026"></a>

## EVP_PKEY_get_attr

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 962 · prototype

```
X509_ATTRIBUTE * EVP_PKEY_get_attr(const EVP_PKEY * key,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860027"></a>

## EVP_PKEY_delete_attr

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 963 · prototype

```
X509_ATTRIBUTE * EVP_PKEY_delete_attr(EVP_PKEY * key,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860028"></a>

## EVP_PKEY_add1_attr

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 964 · prototype

```
int EVP_PKEY_add1_attr(EVP_PKEY * key,X509_ATTRIBUTE * attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860029"></a>

## EVP_PKEY_add1_attr_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 965 · prototype

```
int EVP_PKEY_add1_attr_by_OBJ(EVP_PKEY * key,const ASN1_OBJECT * obj,int type,const unsigned char * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860030"></a>

## EVP_PKEY_add1_attr_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 968 · prototype

```
int EVP_PKEY_add1_attr_by_NID(EVP_PKEY * key,int nid,int type,const unsigned char * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860031"></a>

## EVP_PKEY_add1_attr_by_txt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 971 · prototype

```
int EVP_PKEY_add1_attr_by_txt(EVP_PKEY * key,const char * attrname,int type,const unsigned char * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860032"></a>

## X509_verify_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 975 · prototype

```
int X509_verify_cert(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860033"></a>

## X509_find_by_issuer_and_serial

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 978 · prototype

```
X509 * X509_find_by_issuer_and_serial(STACK_OF (X509)* sk,X509_NAME * name,ASN1_INTEGER * serial)
```

Комментарий исходника

```
lookup a cert from a X509 STACK
```

<a id="sym-1860034"></a>

## X509_find_by_subject

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 980 · prototype

```
X509 * X509_find_by_subject(STACK_OF (X509)* sk,X509_NAME * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860035"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 983 · prototype

```
PBEPARAM DECLARE_ASN1_FUNCTIONS(PBE2PARAM)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1860036"></a>

## PKCS5_pbe_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 992 · prototype

```
X509_ALGOR * PKCS5_pbe_set(int alg,int iter,const unsigned char * salt,int saltlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860037"></a>

## PKCS5_pbe2_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 994 · prototype

```
X509_ALGOR * PKCS5_pbe2_set(const EVP_CIPHER * cipher,int iter,unsigned char * salt,int saltlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860038"></a>

## PKCS5_pbe2_set_iv

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 996 · prototype

```
X509_ALGOR * PKCS5_pbe2_set_iv(const EVP_CIPHER * cipher,int iter,unsigned char * salt,int saltlen,unsigned char * aiv,int prf_nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860039"></a>

## PKCS5_pbe2_set_scrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 1001 · prototype

```
X509_ALGOR * PKCS5_pbe2_set_scrypt(const EVP_CIPHER * cipher,const unsigned char * salt,int saltlen,unsigned char * aiv,uint64_t N,uint64_t r,uint64_t p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860040"></a>

## PKCS5_pbkdf2_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 1007 · prototype

```
X509_ALGOR * PKCS5_pbkdf2_set(int iter,unsigned char * salt,int saltlen,int prf_nid,int keylen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860041"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 1012 · prototype

```
DECLARE_ASN1_FUNCTIONS(PKCS8_PRIV_KEY_INFO)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1860042"></a>

## EVP_PKEY2PKCS8

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 1015 · prototype

```
PKCS8_PRIV_KEY_INFO * EVP_PKEY2PKCS8(EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860043"></a>

## PKCS8_pkey_set0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 1017 · prototype

```
int PKCS8_pkey_set0(PKCS8_PRIV_KEY_INFO * priv,ASN1_OBJECT * aobj,int version,int ptype,void * pval,unsigned char * penc,int penclen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860044"></a>

## PKCS8_pkey_get0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 1020 · prototype

```
int PKCS8_pkey_get0(const ASN1_OBJECT ** ppkalg,const unsigned char ** pk,int * ppklen,const X509_ALGOR ** pa,const PKCS8_PRIV_KEY_INFO * p8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860045"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 1024 · prototype

```
const STACK_OF(X509_ATTRIBUTE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860046"></a>

## PKCS8_pkey_add1_attr_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 1026 · prototype

```
int PKCS8_pkey_add1_attr_by_NID(PKCS8_PRIV_KEY_INFO * p8,int nid,int type,const unsigned char * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860047"></a>

## X509_PUBKEY_set0_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 1029 · prototype

```
int X509_PUBKEY_set0_param(X509_PUBKEY * pub,ASN1_OBJECT * aobj,int ptype,void * pval,unsigned char * penc,int penclen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860048"></a>

## X509_PUBKEY_get0_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 1032 · prototype

```
int X509_PUBKEY_get0_param(ASN1_OBJECT ** ppkalg,const unsigned char ** pk,int * ppklen,X509_ALGOR ** pa,X509_PUBKEY * pub)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860049"></a>

## X509_check_trust

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 1036 · prototype

```
int X509_check_trust(X509 * x,int id,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860050"></a>

## X509_TRUST_get_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 1037 · prototype

```
int X509_TRUST_get_count(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860051"></a>

## X509_TRUST_get0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 1038 · prototype

```
X509_TRUST * X509_TRUST_get0(int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860052"></a>

## X509_TRUST_get_by_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 1039 · prototype

```
int X509_TRUST_get_by_id(int id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860053"></a>

## X509_TRUST_add

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 1040 · prototype

```
int X509_TRUST_add(int id,int flags,int (* ck)(X509_TRUST *,X509 *,int),const char * name,int arg1,void * arg2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860054"></a>

## X509_TRUST_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 1042 · prototype

```
void X509_TRUST_cleanup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860055"></a>

## X509_TRUST_get_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 1043 · prototype

```
int X509_TRUST_get_flags(const X509_TRUST * xp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860056"></a>

## X509_TRUST_get0_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 1044 · prototype

```
char * X509_TRUST_get0_name(const X509_TRUST * xp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860057"></a>

## X509_TRUST_get_trust

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509.h, строка 1045 · prototype

```
int X509_TRUST_get_trust(const X509_TRUST * xp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860058"></a>

## DEFINE_STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 58 · prototype

```
X509_LOOKUP DEFINE_STACK_OF(X509_OBJECT)
```

[Одноимённые определения макроса](macros.md#macro-449)

<a id="sym-1860059"></a>

## X509_STORE_CTX_set_depth

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 83 · prototype

```
void X509_STORE_CTX_set_depth(X509_STORE_CTX * ctx,int depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860060"></a>

## X509_OBJECT_idx_by_subject

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 256 · prototype

```
int X509_OBJECT_idx_by_subject(STACK_OF (X509_OBJECT)* h,X509_LOOKUP_TYPE type,X509_NAME * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860061"></a>

## X509_OBJECT_retrieve_by_subject

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 258 · prototype

```
X509_OBJECT * X509_OBJECT_retrieve_by_subject(STACK_OF (X509_OBJECT)* h,X509_LOOKUP_TYPE type,X509_NAME * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860062"></a>

## X509_OBJECT_retrieve_match

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 261 · prototype

```
X509_OBJECT * X509_OBJECT_retrieve_match(STACK_OF (X509_OBJECT)* h,X509_OBJECT * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860063"></a>

## X509_OBJECT_up_ref_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 263 · prototype

```
int X509_OBJECT_up_ref_count(X509_OBJECT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860064"></a>

## X509_OBJECT_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 264 · prototype

```
X509_OBJECT * X509_OBJECT_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860065"></a>

## X509_OBJECT_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 265 · prototype

```
void X509_OBJECT_free(X509_OBJECT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860066"></a>

## X509_OBJECT_get_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 266 · prototype

```
X509_LOOKUP_TYPE X509_OBJECT_get_type(const X509_OBJECT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860067"></a>

## X509_OBJECT_get0_X509

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 267 · prototype

```
X509 * X509_OBJECT_get0_X509(const X509_OBJECT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860068"></a>

## X509_OBJECT_set1_X509

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 268 · prototype

```
int X509_OBJECT_set1_X509(X509_OBJECT * a,X509 * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860069"></a>

## X509_OBJECT_get0_X509_CRL

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 269 · prototype

```
X509_CRL * X509_OBJECT_get0_X509_CRL(X509_OBJECT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860070"></a>

## X509_OBJECT_set1_X509_CRL

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 270 · prototype

```
int X509_OBJECT_set1_X509_CRL(X509_OBJECT * a,X509_CRL * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860071"></a>

## X509_STORE_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 271 · prototype

```
X509_STORE * X509_STORE_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860072"></a>

## X509_STORE_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 272 · prototype

```
void X509_STORE_free(X509_STORE * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860073"></a>

## X509_STORE_lock

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 273 · prototype

```
int X509_STORE_lock(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860074"></a>

## X509_STORE_unlock

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 274 · prototype

```
int X509_STORE_unlock(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860075"></a>

## X509_STORE_up_ref

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 275 · prototype

```
int X509_STORE_up_ref(X509_STORE * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860076"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 276 · prototype

```
STACK_OF(X509_OBJECT)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860077"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 278 · prototype

```
STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860078"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 279 · prototype

```
STACK_OF(X509_CRL)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860079"></a>

## X509_STORE_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 280 · prototype

```
int X509_STORE_set_flags(X509_STORE * ctx,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860080"></a>

## X509_STORE_set_purpose

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 281 · prototype

```
int X509_STORE_set_purpose(X509_STORE * ctx,int purpose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860081"></a>

## X509_STORE_set_trust

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 282 · prototype

```
int X509_STORE_set_trust(X509_STORE * ctx,int trust)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860082"></a>

## X509_STORE_set1_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 283 · prototype

```
int X509_STORE_set1_param(X509_STORE * ctx,X509_VERIFY_PARAM * pm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860083"></a>

## X509_STORE_get0_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 284 · prototype

```
X509_VERIFY_PARAM * X509_STORE_get0_param(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860084"></a>

## X509_STORE_set_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 286 · prototype

```
void X509_STORE_set_verify(X509_STORE * ctx,X509_STORE_CTX_verify_fn verify)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860085"></a>

## X509_STORE_CTX_set_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 289 · prototype

```
void X509_STORE_CTX_set_verify(X509_STORE_CTX * ctx,X509_STORE_CTX_verify_fn verify)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860086"></a>

## X509_STORE_get_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 291 · prototype

```
X509_STORE_CTX_verify_fn X509_STORE_get_verify(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860087"></a>

## X509_STORE_set_verify_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 292 · prototype

```
void X509_STORE_set_verify_cb(X509_STORE * ctx,X509_STORE_CTX_verify_cb verify_cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860088"></a>

## X509_STORE_get_verify_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 296 · prototype

```
X509_STORE_CTX_verify_cb X509_STORE_get_verify_cb(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860089"></a>

## X509_STORE_set_get_issuer

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 297 · prototype

```
void X509_STORE_set_get_issuer(X509_STORE * ctx,X509_STORE_CTX_get_issuer_fn get_issuer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860090"></a>

## X509_STORE_get_get_issuer

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 299 · prototype

```
X509_STORE_CTX_get_issuer_fn X509_STORE_get_get_issuer(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860091"></a>

## X509_STORE_set_check_issued

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 300 · prototype

```
void X509_STORE_set_check_issued(X509_STORE * ctx,X509_STORE_CTX_check_issued_fn check_issued)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860092"></a>

## X509_STORE_get_check_issued

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 302 · prototype

```
X509_STORE_CTX_check_issued_fn X509_STORE_get_check_issued(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860093"></a>

## X509_STORE_set_check_revocation

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 303 · prototype

```
void X509_STORE_set_check_revocation(X509_STORE * ctx,X509_STORE_CTX_check_revocation_fn check_revocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860094"></a>

## X509_STORE_get_check_revocation

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 305 · prototype

```
X509_STORE_CTX_check_revocation_fn X509_STORE_get_check_revocation(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860095"></a>

## X509_STORE_set_get_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 306 · prototype

```
void X509_STORE_set_get_crl(X509_STORE * ctx,X509_STORE_CTX_get_crl_fn get_crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860096"></a>

## X509_STORE_get_get_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 308 · prototype

```
X509_STORE_CTX_get_crl_fn X509_STORE_get_get_crl(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860097"></a>

## X509_STORE_set_check_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 309 · prototype

```
void X509_STORE_set_check_crl(X509_STORE * ctx,X509_STORE_CTX_check_crl_fn check_crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860098"></a>

## X509_STORE_get_check_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 311 · prototype

```
X509_STORE_CTX_check_crl_fn X509_STORE_get_check_crl(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860099"></a>

## X509_STORE_set_cert_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 312 · prototype

```
void X509_STORE_set_cert_crl(X509_STORE * ctx,X509_STORE_CTX_cert_crl_fn cert_crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860100"></a>

## X509_STORE_get_cert_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 314 · prototype

```
X509_STORE_CTX_cert_crl_fn X509_STORE_get_cert_crl(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860101"></a>

## X509_STORE_set_check_policy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 315 · prototype

```
void X509_STORE_set_check_policy(X509_STORE * ctx,X509_STORE_CTX_check_policy_fn check_policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860102"></a>

## X509_STORE_get_check_policy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 317 · prototype

```
X509_STORE_CTX_check_policy_fn X509_STORE_get_check_policy(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860103"></a>

## X509_STORE_set_lookup_certs

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 318 · prototype

```
void X509_STORE_set_lookup_certs(X509_STORE * ctx,X509_STORE_CTX_lookup_certs_fn lookup_certs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860104"></a>

## X509_STORE_get_lookup_certs

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 320 · prototype

```
X509_STORE_CTX_lookup_certs_fn X509_STORE_get_lookup_certs(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860105"></a>

## X509_STORE_set_lookup_crls

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 321 · prototype

```
void X509_STORE_set_lookup_crls(X509_STORE * ctx,X509_STORE_CTX_lookup_crls_fn lookup_crls)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860106"></a>

## X509_STORE_get_lookup_crls

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 325 · prototype

```
X509_STORE_CTX_lookup_crls_fn X509_STORE_get_lookup_crls(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860107"></a>

## X509_STORE_set_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 326 · prototype

```
void X509_STORE_set_cleanup(X509_STORE * ctx,X509_STORE_CTX_cleanup_fn cleanup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860108"></a>

## X509_STORE_get_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 328 · prototype

```
X509_STORE_CTX_cleanup_fn X509_STORE_get_cleanup(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860109"></a>

## X509_STORE_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 332 · prototype

```
int X509_STORE_set_ex_data(X509_STORE * ctx,int idx,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860110"></a>

## X509_STORE_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 333 · prototype

```
void * X509_STORE_get_ex_data(X509_STORE * ctx,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860111"></a>

## X509_STORE_CTX_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 335 · prototype

```
X509_STORE_CTX * X509_STORE_CTX_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860112"></a>

## X509_STORE_CTX_get1_issuer

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 337 · prototype

```
int X509_STORE_CTX_get1_issuer(X509 ** issuer,X509_STORE_CTX * ctx,X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860113"></a>

## X509_STORE_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 339 · prototype

```
void X509_STORE_CTX_free(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860114"></a>

## X509_STORE_CTX_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 340 · prototype

```
int X509_STORE_CTX_init(X509_STORE_CTX * ctx,X509_STORE * store,X509 * x509,STACK_OF (X509)* chain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860115"></a>

## X509_STORE_CTX_set0_trusted_stack

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 342 · prototype

```
void X509_STORE_CTX_set0_trusted_stack(X509_STORE_CTX * ctx,STACK_OF (X509)* sk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860116"></a>

## X509_STORE_CTX_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 343 · prototype

```
void X509_STORE_CTX_cleanup(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860117"></a>

## X509_STORE_CTX_get0_store

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 345 · prototype

```
X509_STORE * X509_STORE_CTX_get0_store(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860118"></a>

## X509_STORE_CTX_get0_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 346 · prototype

```
X509 * X509_STORE_CTX_get0_cert(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860119"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 347 · prototype

```
STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860120"></a>

## X509_STORE_CTX_set0_untrusted

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 348 · prototype

```
void X509_STORE_CTX_set0_untrusted(X509_STORE_CTX * ctx,STACK_OF (X509)* sk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860121"></a>

## X509_STORE_CTX_set_verify_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 349 · prototype

```
void X509_STORE_CTX_set_verify_cb(X509_STORE_CTX * ctx,X509_STORE_CTX_verify_cb verify)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860122"></a>

## X509_STORE_CTX_get_verify_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 351 · prototype

```
X509_STORE_CTX_verify_cb X509_STORE_CTX_get_verify_cb(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860123"></a>

## X509_STORE_CTX_get_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 352 · prototype

```
X509_STORE_CTX_verify_fn X509_STORE_CTX_get_verify(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860124"></a>

## X509_STORE_CTX_get_get_issuer

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 353 · prototype

```
X509_STORE_CTX_get_issuer_fn X509_STORE_CTX_get_get_issuer(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860125"></a>

## X509_STORE_CTX_get_check_issued

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 354 · prototype

```
X509_STORE_CTX_check_issued_fn X509_STORE_CTX_get_check_issued(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860126"></a>

## X509_STORE_CTX_get_check_revocation

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 355 · prototype

```
X509_STORE_CTX_check_revocation_fn X509_STORE_CTX_get_check_revocation(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860127"></a>

## X509_STORE_CTX_get_get_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 356 · prototype

```
X509_STORE_CTX_get_crl_fn X509_STORE_CTX_get_get_crl(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860128"></a>

## X509_STORE_CTX_get_check_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 357 · prototype

```
X509_STORE_CTX_check_crl_fn X509_STORE_CTX_get_check_crl(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860129"></a>

## X509_STORE_CTX_get_cert_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 358 · prototype

```
X509_STORE_CTX_cert_crl_fn X509_STORE_CTX_get_cert_crl(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860130"></a>

## X509_STORE_CTX_get_check_policy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 359 · prototype

```
X509_STORE_CTX_check_policy_fn X509_STORE_CTX_get_check_policy(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860131"></a>

## X509_STORE_CTX_get_lookup_certs

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 360 · prototype

```
X509_STORE_CTX_lookup_certs_fn X509_STORE_CTX_get_lookup_certs(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860132"></a>

## X509_STORE_CTX_get_lookup_crls

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 361 · prototype

```
X509_STORE_CTX_lookup_crls_fn X509_STORE_CTX_get_lookup_crls(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860133"></a>

## X509_STORE_CTX_get_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 362 · prototype

```
X509_STORE_CTX_cleanup_fn X509_STORE_CTX_get_cleanup(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860134"></a>

## X509_STORE_add_lookup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 377 · prototype

```
X509_LOOKUP * X509_STORE_add_lookup(X509_STORE * v,X509_LOOKUP_METHOD * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860135"></a>

## X509_LOOKUP_hash_dir

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 378 · prototype

```
X509_LOOKUP_METHOD * X509_LOOKUP_hash_dir(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860136"></a>

## X509_LOOKUP_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 379 · prototype

```
X509_LOOKUP_METHOD * X509_LOOKUP_file(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860137"></a>

## X509_LOOKUP_meth_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 403 · prototype

```
X509_LOOKUP_METHOD * X509_LOOKUP_meth_new(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860138"></a>

## X509_LOOKUP_meth_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 404 · prototype

```
void X509_LOOKUP_meth_free(X509_LOOKUP_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860139"></a>

## X509_LOOKUP_meth_set_new_item

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 406 · prototype

```
int X509_LOOKUP_meth_set_new_item(X509_LOOKUP_METHOD * method,int (* new_item)(X509_LOOKUP * ctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1860140"></a>

## X509_LOOKUP_meth_get_new_item

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 408 · prototype

```
int (*)(X509_LOOKUP * ctx) X509_LOOKUP_meth_get_new_item(const X509_LOOKUP_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860141"></a>

## X509_LOOKUP_meth_set_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 411 · prototype

```
int X509_LOOKUP_meth_set_free(X509_LOOKUP_METHOD * method,void (* free_fn)(X509_LOOKUP * ctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1860142"></a>

## X509_LOOKUP_meth_get_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 413 · prototype

```
void (*)(X509_LOOKUP * ctx) X509_LOOKUP_meth_get_free(const X509_LOOKUP_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860143"></a>

## X509_LOOKUP_meth_set_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 416 · prototype

```
int X509_LOOKUP_meth_set_init(X509_LOOKUP_METHOD * method,int (* init)(X509_LOOKUP * ctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1860144"></a>

## X509_LOOKUP_meth_get_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 418 · prototype

```
int (*)(X509_LOOKUP * ctx) X509_LOOKUP_meth_get_init(const X509_LOOKUP_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860145"></a>

## X509_LOOKUP_meth_set_shutdown

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 421 · prototype

```
int X509_LOOKUP_meth_set_shutdown(X509_LOOKUP_METHOD * method,int (* shutdown)(X509_LOOKUP * ctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1860146"></a>

## X509_LOOKUP_meth_get_shutdown

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 423 · prototype

```
int (*)(X509_LOOKUP * ctx) X509_LOOKUP_meth_get_shutdown(const X509_LOOKUP_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860147"></a>

## X509_LOOKUP_meth_set_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 426 · prototype

```
int X509_LOOKUP_meth_set_ctrl(X509_LOOKUP_METHOD * method,X509_LOOKUP_ctrl_fn ctrl_fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860148"></a>

## X509_LOOKUP_meth_get_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 428 · prototype

```
X509_LOOKUP_ctrl_fn X509_LOOKUP_meth_get_ctrl(const X509_LOOKUP_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860149"></a>

## X509_LOOKUP_meth_set_get_by_subject

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 430 · prototype

```
int X509_LOOKUP_meth_set_get_by_subject(X509_LOOKUP_METHOD * method,X509_LOOKUP_get_by_subject_fn fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860150"></a>

## X509_LOOKUP_meth_get_get_by_subject

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 432 · prototype

```
X509_LOOKUP_get_by_subject_fn X509_LOOKUP_meth_get_get_by_subject(const X509_LOOKUP_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860151"></a>

## X509_LOOKUP_meth_set_get_by_issuer_serial

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 435 · prototype

```
int X509_LOOKUP_meth_set_get_by_issuer_serial(X509_LOOKUP_METHOD * method,X509_LOOKUP_get_by_issuer_serial_fn fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860152"></a>

## X509_LOOKUP_meth_get_get_by_issuer_serial

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 437 · prototype

```
X509_LOOKUP_get_by_issuer_serial_fn X509_LOOKUP_meth_get_get_by_issuer_serial(const X509_LOOKUP_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860153"></a>

## X509_LOOKUP_meth_set_get_by_fingerprint

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 440 · prototype

```
int X509_LOOKUP_meth_set_get_by_fingerprint(X509_LOOKUP_METHOD * method,X509_LOOKUP_get_by_fingerprint_fn fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860154"></a>

## X509_LOOKUP_meth_get_get_by_fingerprint

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 442 · prototype

```
X509_LOOKUP_get_by_fingerprint_fn X509_LOOKUP_meth_get_get_by_fingerprint(const X509_LOOKUP_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860155"></a>

## X509_LOOKUP_meth_set_get_by_alias

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 445 · prototype

```
int X509_LOOKUP_meth_set_get_by_alias(X509_LOOKUP_METHOD * method,X509_LOOKUP_get_by_alias_fn fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860156"></a>

## X509_LOOKUP_meth_get_get_by_alias

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 447 · prototype

```
X509_LOOKUP_get_by_alias_fn X509_LOOKUP_meth_get_get_by_alias(const X509_LOOKUP_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860157"></a>

## X509_STORE_add_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 451 · prototype

```
int X509_STORE_add_cert(X509_STORE * ctx,X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860158"></a>

## X509_STORE_add_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 452 · prototype

```
int X509_STORE_add_crl(X509_STORE * ctx,X509_CRL * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860159"></a>

## X509_STORE_CTX_get_by_subject

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 454 · prototype

```
int X509_STORE_CTX_get_by_subject(X509_STORE_CTX * vs,X509_LOOKUP_TYPE type,X509_NAME * name,X509_OBJECT * ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860160"></a>

## X509_STORE_CTX_get_obj_by_subject

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 456 · prototype

```
X509_OBJECT * X509_STORE_CTX_get_obj_by_subject(X509_STORE_CTX * vs,X509_LOOKUP_TYPE type,X509_NAME * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860161"></a>

## X509_LOOKUP_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 460 · prototype

```
int X509_LOOKUP_ctrl(X509_LOOKUP * ctx,int cmd,const char * argc,long argl,char ** ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860162"></a>

## X509_load_cert_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 463 · prototype

```
int X509_load_cert_file(X509_LOOKUP * ctx,const char * file,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860163"></a>

## X509_load_crl_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 464 · prototype

```
int X509_load_crl_file(X509_LOOKUP * ctx,const char * file,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860164"></a>

## X509_load_cert_crl_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 465 · prototype

```
int X509_load_cert_crl_file(X509_LOOKUP * ctx,const char * file,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860165"></a>

## X509_LOOKUP_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 467 · prototype

```
X509_LOOKUP * X509_LOOKUP_new(X509_LOOKUP_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860166"></a>

## X509_LOOKUP_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 468 · prototype

```
void X509_LOOKUP_free(X509_LOOKUP * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860167"></a>

## X509_LOOKUP_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 469 · prototype

```
int X509_LOOKUP_init(X509_LOOKUP * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860168"></a>

## X509_LOOKUP_by_subject

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 470 · prototype

```
int X509_LOOKUP_by_subject(X509_LOOKUP * ctx,X509_LOOKUP_TYPE type,X509_NAME * name,X509_OBJECT * ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860169"></a>

## X509_LOOKUP_by_issuer_serial

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 472 · prototype

```
int X509_LOOKUP_by_issuer_serial(X509_LOOKUP * ctx,X509_LOOKUP_TYPE type,X509_NAME * name,ASN1_INTEGER * serial,X509_OBJECT * ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860170"></a>

## X509_LOOKUP_by_fingerprint

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 475 · prototype

```
int X509_LOOKUP_by_fingerprint(X509_LOOKUP * ctx,X509_LOOKUP_TYPE type,const unsigned char * bytes,int len,X509_OBJECT * ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860171"></a>

## X509_LOOKUP_by_alias

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 478 · prototype

```
int X509_LOOKUP_by_alias(X509_LOOKUP * ctx,X509_LOOKUP_TYPE type,const char * str,int len,X509_OBJECT * ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860172"></a>

## X509_LOOKUP_set_method_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 480 · prototype

```
int X509_LOOKUP_set_method_data(X509_LOOKUP * ctx,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860173"></a>

## X509_LOOKUP_get_method_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 481 · prototype

```
void * X509_LOOKUP_get_method_data(const X509_LOOKUP * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860174"></a>

## X509_LOOKUP_get_store

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 482 · prototype

```
X509_STORE * X509_LOOKUP_get_store(const X509_LOOKUP * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860175"></a>

## X509_LOOKUP_shutdown

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 483 · prototype

```
int X509_LOOKUP_shutdown(X509_LOOKUP * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860176"></a>

## X509_STORE_load_locations

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 485 · prototype

```
int X509_STORE_load_locations(X509_STORE * ctx,const char * file,const char * dir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860177"></a>

## X509_STORE_set_default_paths

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 487 · prototype

```
int X509_STORE_set_default_paths(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860178"></a>

## X509_STORE_CTX_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 491 · prototype

```
int X509_STORE_CTX_set_ex_data(X509_STORE_CTX * ctx,int idx,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860179"></a>

## X509_STORE_CTX_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 492 · prototype

```
void * X509_STORE_CTX_get_ex_data(X509_STORE_CTX * ctx,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860180"></a>

## X509_STORE_CTX_get_error

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 493 · prototype

```
int X509_STORE_CTX_get_error(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860181"></a>

## X509_STORE_CTX_set_error

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 494 · prototype

```
void X509_STORE_CTX_set_error(X509_STORE_CTX * ctx,int s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860182"></a>

## X509_STORE_CTX_get_error_depth

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 495 · prototype

```
int X509_STORE_CTX_get_error_depth(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860183"></a>

## X509_STORE_CTX_set_error_depth

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 496 · prototype

```
void X509_STORE_CTX_set_error_depth(X509_STORE_CTX * ctx,int depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860184"></a>

## X509_STORE_CTX_get_current_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 497 · prototype

```
X509 * X509_STORE_CTX_get_current_cert(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860185"></a>

## X509_STORE_CTX_set_current_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 498 · prototype

```
void X509_STORE_CTX_set_current_cert(X509_STORE_CTX * ctx,X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860186"></a>

## X509_STORE_CTX_get0_current_issuer

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 499 · prototype

```
X509 * X509_STORE_CTX_get0_current_issuer(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860187"></a>

## X509_STORE_CTX_get0_current_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 500 · prototype

```
X509_CRL * X509_STORE_CTX_get0_current_crl(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860188"></a>

## X509_STORE_CTX_get0_parent_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 501 · prototype

```
X509_STORE_CTX * X509_STORE_CTX_get0_parent_ctx(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860189"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 502 · prototype

```
STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860190"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 503 · prototype

```
STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860191"></a>

## X509_STORE_CTX_set_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 504 · prototype

```
void X509_STORE_CTX_set_cert(X509_STORE_CTX * c,X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860192"></a>

## X509_STORE_CTX_set0_verified_chain

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 505 · prototype

```
void X509_STORE_CTX_set0_verified_chain(X509_STORE_CTX * c,STACK_OF (X509)* sk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860193"></a>

## X509_STORE_CTX_set0_crls

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 506 · prototype

```
void X509_STORE_CTX_set0_crls(X509_STORE_CTX * c,STACK_OF (X509_CRL)* sk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860194"></a>

## X509_STORE_CTX_set_purpose

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 507 · prototype

```
int X509_STORE_CTX_set_purpose(X509_STORE_CTX * ctx,int purpose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860195"></a>

## X509_STORE_CTX_set_trust

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 508 · prototype

```
int X509_STORE_CTX_set_trust(X509_STORE_CTX * ctx,int trust)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860196"></a>

## X509_STORE_CTX_purpose_inherit

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 509 · prototype

```
int X509_STORE_CTX_purpose_inherit(X509_STORE_CTX * ctx,int def_purpose,int purpose,int trust)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860197"></a>

## X509_STORE_CTX_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 511 · prototype

```
void X509_STORE_CTX_set_flags(X509_STORE_CTX * ctx,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860198"></a>

## X509_STORE_CTX_set_time

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 512 · prototype

```
void X509_STORE_CTX_set_time(X509_STORE_CTX * ctx,unsigned long flags,time_t t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860199"></a>

## X509_STORE_CTX_get0_policy_tree

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 515 · prototype

```
X509_POLICY_TREE * X509_STORE_CTX_get0_policy_tree(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860200"></a>

## X509_STORE_CTX_get_explicit_policy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 516 · prototype

```
int X509_STORE_CTX_get_explicit_policy(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860201"></a>

## X509_STORE_CTX_get_num_untrusted

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 517 · prototype

```
int X509_STORE_CTX_get_num_untrusted(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860202"></a>

## X509_STORE_CTX_get0_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 519 · prototype

```
X509_VERIFY_PARAM * X509_STORE_CTX_get0_param(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860203"></a>

## X509_STORE_CTX_set0_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 520 · prototype

```
void X509_STORE_CTX_set0_param(X509_STORE_CTX * ctx,X509_VERIFY_PARAM * param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860204"></a>

## X509_STORE_CTX_set_default

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 521 · prototype

```
int X509_STORE_CTX_set_default(X509_STORE_CTX * ctx,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860205"></a>

## X509_STORE_CTX_set0_dane

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 527 · prototype

```
void X509_STORE_CTX_set0_dane(X509_STORE_CTX * ctx,SSL_DANE * dane)
```

Комментарий исходника

```
Bridge opacity barrier between libcrypt and libssl, also needed to support
offline testing in test/danetest.c
```

<a id="sym-1860206"></a>

## X509_VERIFY_PARAM_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 532 · prototype

```
X509_VERIFY_PARAM * X509_VERIFY_PARAM_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860207"></a>

## X509_VERIFY_PARAM_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 533 · prototype

```
void X509_VERIFY_PARAM_free(X509_VERIFY_PARAM * param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860208"></a>

## X509_VERIFY_PARAM_inherit

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 534 · prototype

```
int X509_VERIFY_PARAM_inherit(X509_VERIFY_PARAM * to,const X509_VERIFY_PARAM * from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860209"></a>

## X509_VERIFY_PARAM_set1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 536 · prototype

```
int X509_VERIFY_PARAM_set1(X509_VERIFY_PARAM * to,const X509_VERIFY_PARAM * from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860210"></a>

## X509_VERIFY_PARAM_set1_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 538 · prototype

```
int X509_VERIFY_PARAM_set1_name(X509_VERIFY_PARAM * param,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860211"></a>

## X509_VERIFY_PARAM_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 539 · prototype

```
int X509_VERIFY_PARAM_set_flags(X509_VERIFY_PARAM * param,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860212"></a>

## X509_VERIFY_PARAM_clear_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 541 · prototype

```
int X509_VERIFY_PARAM_clear_flags(X509_VERIFY_PARAM * param,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860213"></a>

## X509_VERIFY_PARAM_get_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 543 · prototype

```
unsigned long X509_VERIFY_PARAM_get_flags(X509_VERIFY_PARAM * param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860214"></a>

## X509_VERIFY_PARAM_set_purpose

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 544 · prototype

```
int X509_VERIFY_PARAM_set_purpose(X509_VERIFY_PARAM * param,int purpose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860215"></a>

## X509_VERIFY_PARAM_set_trust

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 545 · prototype

```
int X509_VERIFY_PARAM_set_trust(X509_VERIFY_PARAM * param,int trust)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860216"></a>

## X509_VERIFY_PARAM_set_depth

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 546 · prototype

```
void X509_VERIFY_PARAM_set_depth(X509_VERIFY_PARAM * param,int depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860217"></a>

## X509_VERIFY_PARAM_set_auth_level

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 547 · prototype

```
void X509_VERIFY_PARAM_set_auth_level(X509_VERIFY_PARAM * param,int auth_level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860218"></a>

## X509_VERIFY_PARAM_get_time

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 548 · prototype

```
time_t X509_VERIFY_PARAM_get_time(const X509_VERIFY_PARAM * param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860219"></a>

## X509_VERIFY_PARAM_set_time

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 549 · prototype

```
void X509_VERIFY_PARAM_set_time(X509_VERIFY_PARAM * param,time_t t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860220"></a>

## X509_VERIFY_PARAM_add0_policy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 550 · prototype

```
int X509_VERIFY_PARAM_add0_policy(X509_VERIFY_PARAM * param,ASN1_OBJECT * policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860221"></a>

## X509_VERIFY_PARAM_set1_policies

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 552 · prototype

```
int X509_VERIFY_PARAM_set1_policies(X509_VERIFY_PARAM * param,STACK_OF (ASN1_OBJECT)* policies)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860222"></a>

## X509_VERIFY_PARAM_set_inh_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 555 · prototype

```
int X509_VERIFY_PARAM_set_inh_flags(X509_VERIFY_PARAM * param,uint32_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860223"></a>

## X509_VERIFY_PARAM_get_inh_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 557 · prototype

```
uint32_t X509_VERIFY_PARAM_get_inh_flags(const X509_VERIFY_PARAM * param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860224"></a>

## X509_VERIFY_PARAM_set1_host

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 559 · prototype

```
int X509_VERIFY_PARAM_set1_host(X509_VERIFY_PARAM * param,const char * name,size_t namelen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860225"></a>

## X509_VERIFY_PARAM_add1_host

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 561 · prototype

```
int X509_VERIFY_PARAM_add1_host(X509_VERIFY_PARAM * param,const char * name,size_t namelen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860226"></a>

## X509_VERIFY_PARAM_set_hostflags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 563 · prototype

```
void X509_VERIFY_PARAM_set_hostflags(X509_VERIFY_PARAM * param,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860227"></a>

## X509_VERIFY_PARAM_get_hostflags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 565 · prototype

```
unsigned int X509_VERIFY_PARAM_get_hostflags(const X509_VERIFY_PARAM * param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860228"></a>

## X509_VERIFY_PARAM_get0_peername

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 566 · prototype

```
char * X509_VERIFY_PARAM_get0_peername(X509_VERIFY_PARAM *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860229"></a>

## X509_VERIFY_PARAM_move_peername

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 567 · prototype

```
void X509_VERIFY_PARAM_move_peername(X509_VERIFY_PARAM *,X509_VERIFY_PARAM *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860230"></a>

## X509_VERIFY_PARAM_set1_email

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 568 · prototype

```
int X509_VERIFY_PARAM_set1_email(X509_VERIFY_PARAM * param,const char * email,size_t emaillen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860231"></a>

## X509_VERIFY_PARAM_set1_ip

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 570 · prototype

```
int X509_VERIFY_PARAM_set1_ip(X509_VERIFY_PARAM * param,const unsigned char * ip,size_t iplen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860232"></a>

## X509_VERIFY_PARAM_set1_ip_asc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 572 · prototype

```
int X509_VERIFY_PARAM_set1_ip_asc(X509_VERIFY_PARAM * param,const char * ipasc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860233"></a>

## X509_VERIFY_PARAM_get_depth

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 575 · prototype

```
int X509_VERIFY_PARAM_get_depth(const X509_VERIFY_PARAM * param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860234"></a>

## X509_VERIFY_PARAM_get_auth_level

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 576 · prototype

```
int X509_VERIFY_PARAM_get_auth_level(const X509_VERIFY_PARAM * param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860235"></a>

## X509_VERIFY_PARAM_get0_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 577 · prototype

```
const char * X509_VERIFY_PARAM_get0_name(const X509_VERIFY_PARAM * param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860236"></a>

## X509_VERIFY_PARAM_add0_table

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 579 · prototype

```
int X509_VERIFY_PARAM_add0_table(X509_VERIFY_PARAM * param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860237"></a>

## X509_VERIFY_PARAM_get_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 580 · prototype

```
int X509_VERIFY_PARAM_get_count(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860238"></a>

## X509_VERIFY_PARAM_get0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 581 · prototype

```
const X509_VERIFY_PARAM * X509_VERIFY_PARAM_get0(int id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860239"></a>

## X509_VERIFY_PARAM_lookup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 582 · prototype

```
const X509_VERIFY_PARAM * X509_VERIFY_PARAM_lookup(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860240"></a>

## X509_VERIFY_PARAM_table_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 583 · prototype

```
void X509_VERIFY_PARAM_table_cleanup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860241"></a>

## X509_policy_check

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 598 · prototype

```
int X509_policy_check(X509_POLICY_TREE ** ptree,int * pexplicit_policy,STACK_OF (X509)* certs,STACK_OF (ASN1_OBJECT)* policy_oids,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860242"></a>

## X509_policy_tree_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 602 · prototype

```
void X509_policy_tree_free(X509_POLICY_TREE * tree)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860243"></a>

## X509_policy_tree_level_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 604 · prototype

```
int X509_policy_tree_level_count(const X509_POLICY_TREE * tree)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860244"></a>

## X509_policy_tree_get0_level

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 605 · prototype

```
X509_POLICY_LEVEL * X509_policy_tree_get0_level(const X509_POLICY_TREE * tree,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860245"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 608 · prototype

```
STACK_OF(X509_POLICY_NODE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860246"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 612 · prototype

```
STACK_OF(X509_POLICY_NODE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860247"></a>

## X509_policy_level_node_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 616 · prototype

```
int X509_policy_level_node_count(X509_POLICY_LEVEL * level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860248"></a>

## X509_policy_level_get0_node

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 618 · prototype

```
X509_POLICY_NODE * X509_policy_level_get0_node(X509_POLICY_LEVEL * level,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860249"></a>

## X509_policy_node_get0_policy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 621 · prototype

```
const ASN1_OBJECT * X509_policy_node_get0_policy(const X509_POLICY_NODE * node)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860250"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 623 · prototype

```
STACK_OF(POLICYQUALINFO)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860251"></a>

## X509_policy_node_get0_parent

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509_vfy.h, строка 626 · prototype

```
const X509_POLICY_NODE * X509_policy_node_get0_parent(const X509_POLICY_NODE * node)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860252"></a>

## ERR_load_X509_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509err.h, строка 19 · prototype

```
int ERR_load_X509_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860253"></a>

## X509V3_CONF_METHOD_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 73 · prototype

```
X509V3_CONF_METHOD_st::STACK_OF(CONF_VALUE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860254"></a>

## DIST_POINT_NAME_st::__anon4b705952020a::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 176 · prototype

```
DIST_POINT_NAME_st::__anon4b705952020a::STACK_OF(X509_NAME_ENTRY)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860255"></a>

## SXNET_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 224 · prototype

```
SXNET_st::STACK_OF(SXNETID)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860256"></a>

## NOTICEREF_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 229 · prototype

```
NOTICEREF_st::STACK_OF(ASN1_INTEGER)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860257"></a>

## POLICYINFO_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 250 · prototype

```
POLICYINFO_st::STACK_OF(POLICYQUALINFO)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860258"></a>

## NAME_CONSTRAINTS_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 275 · prototype

```
NAME_CONSTRAINTS_st::STACK_OF(GENERAL_SUBTREE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860259"></a>

## NAME_CONSTRAINTS_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 276 · prototype

```
NAME_CONSTRAINTS_st::STACK_OF(GENERAL_SUBTREE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860260"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 451 · prototype

```
X509_PURPOSE DECLARE_ASN1_FUNCTIONS(BASIC_CONSTRAINTS)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1860261"></a>

## SXNET_add_id_ulong

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 457 · prototype

```
int SXNET_add_id_ulong(SXNET ** psx,unsigned long lzone,const char * user,int userlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860262"></a>

## SXNET_add_id_INTEGER

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 459 · prototype

```
int SXNET_add_id_INTEGER(SXNET ** psx,ASN1_INTEGER * izone,const char * user,int userlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860263"></a>

## SXNET_get_id_asc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 462 · prototype

```
ASN1_OCTET_STRING * SXNET_get_id_asc(SXNET * sx,const char * zone)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860264"></a>

## SXNET_get_id_ulong

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 463 · prototype

```
ASN1_OCTET_STRING * SXNET_get_id_ulong(SXNET * sx,unsigned long lzone)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860265"></a>

## SXNET_get_id_INTEGER

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 464 · prototype

```
ASN1_OCTET_STRING * SXNET_get_id_INTEGER(SXNET * sx,ASN1_INTEGER * zone)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860266"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 468 · prototype

```
AUTHORITY_KEYID DECLARE_ASN1_FUNCTIONS(PKEY_USAGE_PERIOD)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1860267"></a>

## GENERAL_NAME_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 472 · prototype

```
int GENERAL_NAME_cmp(GENERAL_NAME * a,GENERAL_NAME * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860268"></a>

## v2i_ASN1_BIT_STRING

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 474 · prototype

```
ASN1_BIT_STRING * v2i_ASN1_BIT_STRING(X509V3_EXT_METHOD * method,X509V3_CTX * ctx,STACK_OF (CONF_VALUE)* nval)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860269"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 477 · prototype

```
STACK_OF(CONF_VALUE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860270"></a>

## i2s_ASN1_IA5STRING

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 480 · prototype

```
char * i2s_ASN1_IA5STRING(X509V3_EXT_METHOD * method,ASN1_IA5STRING * ia5)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860271"></a>

## s2i_ASN1_IA5STRING

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 481 · prototype

```
ASN1_IA5STRING * s2i_ASN1_IA5STRING(X509V3_EXT_METHOD * method,X509V3_CTX * ctx,const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860272"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 484 · prototype

```
STACK_OF(CONF_VALUE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860273"></a>

## GENERAL_NAME_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 487 · prototype

```
int GENERAL_NAME_print(BIO * out,GENERAL_NAME * gen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860274"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 491 · prototype

```
GENERAL_NAMES STACK_OF(CONF_VALUE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860275"></a>

## v2i_GENERAL_NAMES

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 494 · prototype

```
GENERAL_NAMES * v2i_GENERAL_NAMES(const X509V3_EXT_METHOD * method,X509V3_CTX * ctx,STACK_OF (CONF_VALUE)* nval)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860276"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 498 · prototype

```
OTHERNAME DECLARE_ASN1_FUNCTIONS(EDIPARTYNAME)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1860277"></a>

## GENERAL_NAME_set0_value

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 500 · prototype

```
void GENERAL_NAME_set0_value(GENERAL_NAME * a,int type,void * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860278"></a>

## GENERAL_NAME_get0_value

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 501 · prototype

```
void * GENERAL_NAME_get0_value(const GENERAL_NAME * a,int * ptype)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860279"></a>

## GENERAL_NAME_set0_othername

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 502 · prototype

```
int GENERAL_NAME_set0_othername(GENERAL_NAME * gen,ASN1_OBJECT * oid,ASN1_TYPE * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860280"></a>

## GENERAL_NAME_get0_otherName

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 504 · prototype

```
int GENERAL_NAME_get0_otherName(const GENERAL_NAME * gen,ASN1_OBJECT ** poid,ASN1_TYPE ** pvalue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860281"></a>

## i2s_ASN1_OCTET_STRING

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 507 · prototype

```
char * i2s_ASN1_OCTET_STRING(X509V3_EXT_METHOD * method,const ASN1_OCTET_STRING * ia5)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860282"></a>

## s2i_ASN1_OCTET_STRING

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 509 · prototype

```
ASN1_OCTET_STRING * s2i_ASN1_OCTET_STRING(X509V3_EXT_METHOD * method,X509V3_CTX * ctx,const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860283"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 512 · prototype

```
DECLARE_ASN1_FUNCTIONS(EXTENDED_KEY_USAGE)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1860284"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 517 · prototype

```
TLS_FEATURE DECLARE_ASN1_FUNCTIONS(CERTIFICATEPOLICIES)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1860285"></a>

## NAME_CONSTRAINTS_check

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 530 · prototype

```
int NAME_CONSTRAINTS_check(X509 * x,NAME_CONSTRAINTS * nc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860286"></a>

## NAME_CONSTRAINTS_check_CN

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 531 · prototype

```
int NAME_CONSTRAINTS_check_CN(X509 * x,NAME_CONSTRAINTS * nc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860287"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 534 · prototype

```
ACCESS_DESCRIPTION DECLARE_ASN1_FUNCTIONS(AUTHORITY_INFO_ACCESS)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1860288"></a>

## v2i_GENERAL_NAME

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 555 · prototype

```
GENERAL_NAME * v2i_GENERAL_NAME(const X509V3_EXT_METHOD * method,X509V3_CTX * ctx,CONF_VALUE * cnf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860289"></a>

## v2i_GENERAL_NAME_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 557 · prototype

```
GENERAL_NAME * v2i_GENERAL_NAME_ex(GENERAL_NAME * out,const X509V3_EXT_METHOD * method,X509V3_CTX * ctx,CONF_VALUE * cnf,int is_nc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860290"></a>

## X509V3_conf_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 561 · prototype

```
void X509V3_conf_free(CONF_VALUE * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860291"></a>

## X509V3_EXT_nconf_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 563 · prototype

```
X509_EXTENSION * X509V3_EXT_nconf_nid(CONF * conf,X509V3_CTX * ctx,int ext_nid,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860292"></a>

## X509V3_EXT_nconf

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 565 · prototype

```
X509_EXTENSION * X509V3_EXT_nconf(CONF * conf,X509V3_CTX * ctx,const char * name,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860293"></a>

## X509V3_EXT_add_nconf_sk

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 567 · prototype

```
int X509V3_EXT_add_nconf_sk(CONF * conf,X509V3_CTX * ctx,const char * section,STACK_OF (X509_EXTENSION)** sk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860294"></a>

## X509V3_EXT_add_nconf

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 569 · prototype

```
int X509V3_EXT_add_nconf(CONF * conf,X509V3_CTX * ctx,const char * section,X509 * cert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860295"></a>

## X509V3_EXT_REQ_add_nconf

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 571 · prototype

```
int X509V3_EXT_REQ_add_nconf(CONF * conf,X509V3_CTX * ctx,const char * section,X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860296"></a>

## X509V3_EXT_CRL_add_nconf

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 573 · prototype

```
int X509V3_EXT_CRL_add_nconf(CONF * conf,X509V3_CTX * ctx,const char * section,X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860297"></a>

## X509V3_EXT_conf_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 576 · prototype

```
X509_EXTENSION * X509V3_EXT_conf_nid(LHASH_OF (CONF_VALUE)* conf,X509V3_CTX * ctx,int ext_nid,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860298"></a>

## X509V3_EXT_conf

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 579 · prototype

```
X509_EXTENSION * X509V3_EXT_conf(LHASH_OF (CONF_VALUE)* conf,X509V3_CTX * ctx,const char * name,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860299"></a>

## X509V3_EXT_add_conf

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 581 · prototype

```
int X509V3_EXT_add_conf(LHASH_OF (CONF_VALUE)* conf,X509V3_CTX * ctx,const char * section,X509 * cert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860300"></a>

## X509V3_EXT_REQ_add_conf

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 583 · prototype

```
int X509V3_EXT_REQ_add_conf(LHASH_OF (CONF_VALUE)* conf,X509V3_CTX * ctx,const char * section,X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860301"></a>

## X509V3_EXT_CRL_add_conf

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 585 · prototype

```
int X509V3_EXT_CRL_add_conf(LHASH_OF (CONF_VALUE)* conf,X509V3_CTX * ctx,const char * section,X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860302"></a>

## X509V3_add_value_bool_nf

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 588 · prototype

```
int X509V3_add_value_bool_nf(const char * name,int asn1_bool,STACK_OF (CONF_VALUE)** extlist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860303"></a>

## X509V3_get_value_bool

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 590 · prototype

```
int X509V3_get_value_bool(const CONF_VALUE * value,int * asn1_bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860304"></a>

## X509V3_get_value_int

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 591 · prototype

```
int X509V3_get_value_int(const CONF_VALUE * value,ASN1_INTEGER ** aint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860305"></a>

## X509V3_set_nconf

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 592 · prototype

```
void X509V3_set_nconf(X509V3_CTX * ctx,CONF * conf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860306"></a>

## X509V3_set_conf_lhash

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 593 · prototype

```
void X509V3_set_conf_lhash(X509V3_CTX * ctx,LHASH_OF (CONF_VALUE)* lhash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860307"></a>

## X509V3_get_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 596 · prototype

```
char * X509V3_get_string(X509V3_CTX * ctx,const char * name,const char * section)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860308"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 597 · prototype

```
STACK_OF(CONF_VALUE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860309"></a>

## X509V3_string_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 598 · prototype

```
void X509V3_string_free(X509V3_CTX * ctx,char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860310"></a>

## X509V3_section_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 599 · prototype

```
void X509V3_section_free(X509V3_CTX * ctx,STACK_OF (CONF_VALUE)* section)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860311"></a>

## X509V3_set_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 600 · prototype

```
void X509V3_set_ctx(X509V3_CTX * ctx,X509 * issuer,X509 * subject,X509_REQ * req,X509_CRL * crl,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860312"></a>

## X509V3_add_value

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 603 · prototype

```
int X509V3_add_value(const char * name,const char * value,STACK_OF (CONF_VALUE)** extlist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860313"></a>

## X509V3_add_value_uchar

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 605 · prototype

```
int X509V3_add_value_uchar(const char * name,const unsigned char * value,STACK_OF (CONF_VALUE)** extlist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860314"></a>

## X509V3_add_value_bool

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 607 · prototype

```
int X509V3_add_value_bool(const char * name,int asn1_bool,STACK_OF (CONF_VALUE)** extlist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860315"></a>

## X509V3_add_value_int

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 609 · prototype

```
int X509V3_add_value_int(const char * name,const ASN1_INTEGER * aint,STACK_OF (CONF_VALUE)** extlist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860316"></a>

## i2s_ASN1_INTEGER

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 611 · prototype

```
char * i2s_ASN1_INTEGER(X509V3_EXT_METHOD * meth,const ASN1_INTEGER * aint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860317"></a>

## s2i_ASN1_INTEGER

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 612 · prototype

```
ASN1_INTEGER * s2i_ASN1_INTEGER(X509V3_EXT_METHOD * meth,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860318"></a>

## i2s_ASN1_ENUMERATED

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 613 · prototype

```
char * i2s_ASN1_ENUMERATED(X509V3_EXT_METHOD * meth,const ASN1_ENUMERATED * aint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860319"></a>

## i2s_ASN1_ENUMERATED_TABLE

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 614 · prototype

```
char * i2s_ASN1_ENUMERATED_TABLE(X509V3_EXT_METHOD * meth,const ASN1_ENUMERATED * aint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860320"></a>

## X509V3_EXT_add

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 616 · prototype

```
int X509V3_EXT_add(X509V3_EXT_METHOD * ext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860321"></a>

## X509V3_EXT_add_list

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 617 · prototype

```
int X509V3_EXT_add_list(X509V3_EXT_METHOD * extlist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860322"></a>

## X509V3_EXT_add_alias

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 618 · prototype

```
int X509V3_EXT_add_alias(int nid_to,int nid_from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860323"></a>

## X509V3_EXT_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 619 · prototype

```
void X509V3_EXT_cleanup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860324"></a>

## X509V3_EXT_get

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 621 · prototype

```
const X509V3_EXT_METHOD * X509V3_EXT_get(X509_EXTENSION * ext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860325"></a>

## X509V3_EXT_get_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 622 · prototype

```
const X509V3_EXT_METHOD * X509V3_EXT_get_nid(int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860326"></a>

## X509V3_add_standard_extensions

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 623 · prototype

```
int X509V3_add_standard_extensions(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860327"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 624 · prototype

```
STACK_OF(CONF_VALUE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860328"></a>

## X509V3_EXT_d2i

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 625 · prototype

```
void * X509V3_EXT_d2i(X509_EXTENSION * ext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860329"></a>

## X509V3_get_d2i

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 626 · prototype

```
void * X509V3_get_d2i(const STACK_OF (X509_EXTENSION)* x,int nid,int * crit,int * idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860330"></a>

## X509V3_EXT_i2d

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 629 · prototype

```
X509_EXTENSION * X509V3_EXT_i2d(int ext_nid,int crit,void * ext_struc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860331"></a>

## X509V3_add1_i2d

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 630 · prototype

```
int X509V3_add1_i2d(STACK_OF (X509_EXTENSION)** x,int nid,void * value,int crit,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860332"></a>

## X509V3_EXT_val_prn

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 639 · prototype

```
void X509V3_EXT_val_prn(BIO * out,STACK_OF (CONF_VALUE)* val,int indent,int ml)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860333"></a>

## X509V3_EXT_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 641 · prototype

```
int X509V3_EXT_print(BIO * out,X509_EXTENSION * ext,unsigned long flag,int indent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860334"></a>

## X509V3_EXT_print_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 644 · prototype

```
int X509V3_EXT_print_fp(FILE * out,X509_EXTENSION * ext,int flag,int indent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860335"></a>

## X509V3_extensions_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 646 · prototype

```
int X509V3_extensions_print(BIO * out,const char * title,const STACK_OF (X509_EXTENSION)* exts,unsigned long flag,int indent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860336"></a>

## X509_check_ca

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 650 · prototype

```
int X509_check_ca(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860337"></a>

## X509_check_purpose

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 651 · prototype

```
int X509_check_purpose(X509 * x,int id,int ca)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860338"></a>

## X509_supported_extension

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 652 · prototype

```
int X509_supported_extension(X509_EXTENSION * ex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860339"></a>

## X509_PURPOSE_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 653 · prototype

```
int X509_PURPOSE_set(int * p,int purpose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860340"></a>

## X509_check_issued

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 654 · prototype

```
int X509_check_issued(X509 * issuer,X509 * subject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860341"></a>

## X509_check_akid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 655 · prototype

```
int X509_check_akid(X509 * issuer,AUTHORITY_KEYID * akid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860342"></a>

## X509_set_proxy_flag

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 656 · prototype

```
void X509_set_proxy_flag(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860343"></a>

## X509_set_proxy_pathlen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 657 · prototype

```
void X509_set_proxy_pathlen(X509 * x,long l)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860344"></a>

## X509_get_proxy_pathlen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 658 · prototype

```
long X509_get_proxy_pathlen(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860345"></a>

## X509_get_extension_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 660 · prototype

```
uint32_t X509_get_extension_flags(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860346"></a>

## X509_get_key_usage

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 661 · prototype

```
uint32_t X509_get_key_usage(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860347"></a>

## X509_get_extended_key_usage

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 662 · prototype

```
uint32_t X509_get_extended_key_usage(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860348"></a>

## X509_get0_subject_key_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 663 · prototype

```
const ASN1_OCTET_STRING * X509_get0_subject_key_id(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860349"></a>

## X509_get0_authority_key_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 664 · prototype

```
const ASN1_OCTET_STRING * X509_get0_authority_key_id(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860350"></a>

## X509_get0_authority_issuer

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 665 · prototype

```
const GENERAL_NAMES * X509_get0_authority_issuer(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860351"></a>

## X509_get0_authority_serial

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 666 · prototype

```
const ASN1_INTEGER * X509_get0_authority_serial(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860352"></a>

## X509_PURPOSE_get_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 668 · prototype

```
int X509_PURPOSE_get_count(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860353"></a>

## X509_PURPOSE_get0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 669 · prototype

```
X509_PURPOSE * X509_PURPOSE_get0(int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860354"></a>

## X509_PURPOSE_get_by_sname

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 670 · prototype

```
int X509_PURPOSE_get_by_sname(const char * sname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860355"></a>

## X509_PURPOSE_get_by_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 671 · prototype

```
int X509_PURPOSE_get_by_id(int id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860356"></a>

## X509_PURPOSE_add

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 672 · prototype

```
int X509_PURPOSE_add(int id,int trust,int flags,int (* ck)(const X509_PURPOSE *,const X509 *,int),const char * name,const char * sname,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860357"></a>

## X509_PURPOSE_get0_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 675 · prototype

```
char * X509_PURPOSE_get0_name(const X509_PURPOSE * xp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860358"></a>

## X509_PURPOSE_get0_sname

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 676 · prototype

```
char * X509_PURPOSE_get0_sname(const X509_PURPOSE * xp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860359"></a>

## X509_PURPOSE_get_trust

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 677 · prototype

```
int X509_PURPOSE_get_trust(const X509_PURPOSE * xp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860360"></a>

## X509_PURPOSE_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 678 · prototype

```
void X509_PURPOSE_cleanup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860361"></a>

## X509_PURPOSE_get_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 679 · prototype

```
int X509_PURPOSE_get_id(const X509_PURPOSE *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860362"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 681 · prototype

```
STACK_OF(OPENSSL_STRING)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860363"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 682 · prototype

```
STACK_OF(OPENSSL_STRING)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860364"></a>

## X509_email_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 683 · prototype

```
void X509_email_free(STACK_OF (OPENSSL_STRING)* sk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860365"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 684 · prototype

```
STACK_OF(OPENSSL_STRING)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860366"></a>

## X509_check_host

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 708 · prototype

```
int X509_check_host(X509 * x,const char * chk,size_t chklen,unsigned int flags,char ** peername)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860367"></a>

## X509_check_email

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 710 · prototype

```
int X509_check_email(X509 * x,const char * chk,size_t chklen,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860368"></a>

## X509_check_ip

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 712 · prototype

```
int X509_check_ip(X509 * x,const unsigned char * chk,size_t chklen,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860369"></a>

## X509_check_ip_asc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 714 · prototype

```
int X509_check_ip_asc(X509 * x,const char * ipasc,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860370"></a>

## a2i_IPADDRESS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 716 · prototype

```
ASN1_OCTET_STRING * a2i_IPADDRESS(const char * ipasc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860371"></a>

## a2i_IPADDRESS_NC

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 717 · prototype

```
ASN1_OCTET_STRING * a2i_IPADDRESS_NC(const char * ipasc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860372"></a>

## X509V3_NAME_from_section

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 718 · prototype

```
int X509V3_NAME_from_section(X509_NAME * nm,STACK_OF (CONF_VALUE)* dn_sk,unsigned long chtype)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860373"></a>

## X509_POLICY_NODE_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 721 · prototype

```
void X509_POLICY_NODE_print(BIO * out,X509_POLICY_NODE * node,int indent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860374"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 800 · prototype

```
IPAddressFamily DECLARE_ASN1_FUNCTIONS(IPAddressRange)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1860375"></a>

## X509v3_asid_add_id_or_range

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 826 · prototype

```
int X509v3_asid_add_id_or_range(ASIdentifiers * asid,int which,ASN1_INTEGER * min,ASN1_INTEGER * max)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860376"></a>

## X509v3_addr_add_inherit

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 828 · prototype

```
int X509v3_addr_add_inherit(IPAddrBlocks * addr,const unsigned afi,const unsigned * safi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860377"></a>

## X509v3_addr_add_prefix

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 830 · prototype

```
int X509v3_addr_add_prefix(IPAddrBlocks * addr,const unsigned afi,const unsigned * safi,unsigned char * a,const int prefixlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860378"></a>

## X509v3_addr_add_range

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 833 · prototype

```
int X509v3_addr_add_range(IPAddrBlocks * addr,const unsigned afi,const unsigned * safi,unsigned char * min,unsigned char * max)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860379"></a>

## X509v3_addr_get_afi

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 836 · prototype

```
unsigned X509v3_addr_get_afi(const IPAddressFamily * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860380"></a>

## X509v3_addr_get_range

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 837 · prototype

```
int X509v3_addr_get_range(IPAddressOrRange * aor,const unsigned afi,unsigned char * min,unsigned char * max,const int length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860381"></a>

## X509v3_asid_is_canonical

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 844 · prototype

```
int X509v3_asid_is_canonical(ASIdentifiers * asid)
```

Комментарий исходника

```
Canonical forms.
```

<a id="sym-1860382"></a>

## X509v3_addr_is_canonical

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 845 · prototype

```
int X509v3_addr_is_canonical(IPAddrBlocks * addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860383"></a>

## X509v3_asid_canonize

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 846 · prototype

```
int X509v3_asid_canonize(ASIdentifiers * asid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860384"></a>

## X509v3_addr_canonize

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 847 · prototype

```
int X509v3_addr_canonize(IPAddrBlocks * addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860385"></a>

## X509v3_asid_inherits

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 852 · prototype

```
int X509v3_asid_inherits(ASIdentifiers * asid)
```

Комментарий исходника

```
Tests for inheritance and containment.
```

<a id="sym-1860386"></a>

## X509v3_addr_inherits

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 853 · prototype

```
int X509v3_addr_inherits(IPAddrBlocks * addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860387"></a>

## X509v3_asid_subset

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 854 · prototype

```
int X509v3_asid_subset(ASIdentifiers * a,ASIdentifiers * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860388"></a>

## X509v3_addr_subset

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 855 · prototype

```
int X509v3_addr_subset(IPAddrBlocks * a,IPAddrBlocks * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860389"></a>

## X509v3_asid_validate_path

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 860 · prototype

```
int X509v3_asid_validate_path(X509_STORE_CTX *)
```

Комментарий исходника

```
Check whether RFC 3779 extensions nest properly in chains.
```

<a id="sym-1860390"></a>

## X509v3_addr_validate_path

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 861 · prototype

```
int X509v3_addr_validate_path(X509_STORE_CTX *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860391"></a>

## X509v3_asid_validate_resource_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 862 · prototype

```
int X509v3_asid_validate_resource_set(STACK_OF (X509)* chain,ASIdentifiers * ext,int allow_inheritance)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860392"></a>

## X509v3_addr_validate_resource_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 865 · prototype

```
int X509v3_addr_validate_resource_set(STACK_OF (X509)* chain,IPAddrBlocks * ext,int allow_inheritance)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860393"></a>

## NAMING_AUTHORITY_get0_authorityId

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 887 · prototype

```
const ASN1_OBJECT * NAMING_AUTHORITY_get0_authorityId(const NAMING_AUTHORITY * n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860394"></a>

## NAMING_AUTHORITY_get0_authorityURL

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 889 · prototype

```
const ASN1_IA5STRING * NAMING_AUTHORITY_get0_authorityURL(const NAMING_AUTHORITY * n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860395"></a>

## NAMING_AUTHORITY_get0_authorityText

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 891 · prototype

```
const ASN1_STRING * NAMING_AUTHORITY_get0_authorityText(const NAMING_AUTHORITY * n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860396"></a>

## NAMING_AUTHORITY_set0_authorityId

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 893 · prototype

```
void NAMING_AUTHORITY_set0_authorityId(NAMING_AUTHORITY * n,ASN1_OBJECT * namingAuthorityId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860397"></a>

## NAMING_AUTHORITY_set0_authorityURL

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 895 · prototype

```
void NAMING_AUTHORITY_set0_authorityURL(NAMING_AUTHORITY * n,ASN1_IA5STRING * namingAuthorityUrl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860398"></a>

## NAMING_AUTHORITY_set0_authorityText

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 897 · prototype

```
void NAMING_AUTHORITY_set0_authorityText(NAMING_AUTHORITY * n,ASN1_STRING * namingAuthorityText)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860399"></a>

## ADMISSION_SYNTAX_get0_admissionAuthority

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 900 · prototype

```
const GENERAL_NAME * ADMISSION_SYNTAX_get0_admissionAuthority(const ADMISSION_SYNTAX * as)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860400"></a>

## ADMISSION_SYNTAX_set0_admissionAuthority

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 902 · prototype

```
void ADMISSION_SYNTAX_set0_admissionAuthority(ADMISSION_SYNTAX * as,GENERAL_NAME * aa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860401"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 904 · prototype

```
const STACK_OF(ADMISSIONS)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860402"></a>

## ADMISSION_SYNTAX_set0_contentsOfAdmissions

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 906 · prototype

```
void ADMISSION_SYNTAX_set0_contentsOfAdmissions(ADMISSION_SYNTAX * as,STACK_OF (ADMISSIONS)* a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860403"></a>

## ADMISSIONS_get0_admissionAuthority

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 908 · prototype

```
const GENERAL_NAME * ADMISSIONS_get0_admissionAuthority(const ADMISSIONS * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860404"></a>

## ADMISSIONS_set0_admissionAuthority

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 909 · prototype

```
void ADMISSIONS_set0_admissionAuthority(ADMISSIONS * a,GENERAL_NAME * aa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860405"></a>

## ADMISSIONS_get0_namingAuthority

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 910 · prototype

```
const NAMING_AUTHORITY * ADMISSIONS_get0_namingAuthority(const ADMISSIONS * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860406"></a>

## ADMISSIONS_set0_namingAuthority

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 911 · prototype

```
void ADMISSIONS_set0_namingAuthority(ADMISSIONS * a,NAMING_AUTHORITY * na)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860407"></a>

## ADMISSIONS_get0_professionInfos

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 912 · prototype

```
const PROFESSION_INFOS * ADMISSIONS_get0_professionInfos(const ADMISSIONS * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860408"></a>

## ADMISSIONS_set0_professionInfos

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 913 · prototype

```
void ADMISSIONS_set0_professionInfos(ADMISSIONS * a,PROFESSION_INFOS * pi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860409"></a>

## PROFESSION_INFO_get0_addProfessionInfo

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 914 · prototype

```
const ASN1_OCTET_STRING * PROFESSION_INFO_get0_addProfessionInfo(const PROFESSION_INFO * pi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860410"></a>

## PROFESSION_INFO_set0_addProfessionInfo

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 916 · prototype

```
void PROFESSION_INFO_set0_addProfessionInfo(PROFESSION_INFO * pi,ASN1_OCTET_STRING * aos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860411"></a>

## PROFESSION_INFO_get0_namingAuthority

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 918 · prototype

```
const NAMING_AUTHORITY * PROFESSION_INFO_get0_namingAuthority(const PROFESSION_INFO * pi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860412"></a>

## PROFESSION_INFO_set0_namingAuthority

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 920 · prototype

```
void PROFESSION_INFO_set0_namingAuthority(PROFESSION_INFO * pi,NAMING_AUTHORITY * na)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860413"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 922 · prototype

```
const STACK_OF(ASN1_STRING)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860414"></a>

## PROFESSION_INFO_set0_professionItems

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 924 · prototype

```
void PROFESSION_INFO_set0_professionItems(PROFESSION_INFO * pi,STACK_OF (ASN1_STRING)* as)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860415"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 926 · prototype

```
const STACK_OF(ASN1_OBJECT)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1860416"></a>

## PROFESSION_INFO_set0_professionOIDs

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 928 · prototype

```
void PROFESSION_INFO_set0_professionOIDs(PROFESSION_INFO * pi,STACK_OF (ASN1_OBJECT)* po)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860417"></a>

## PROFESSION_INFO_get0_registrationNumber

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 930 · prototype

```
const ASN1_PRINTABLESTRING * PROFESSION_INFO_get0_registrationNumber(const PROFESSION_INFO * pi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860418"></a>

## PROFESSION_INFO_set0_registrationNumber

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3.h, строка 932 · prototype

```
void PROFESSION_INFO_set0_registrationNumber(PROFESSION_INFO * pi,ASN1_PRINTABLESTRING * rn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860419"></a>

## ERR_load_X509V3_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/x509v3err.h, строка 21 · prototype

```
int ERR_load_X509V3_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860420"></a>

## AES_options

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/aes.h, строка 41 · prototype

```
const char * AES_options(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860421"></a>

## AES_set_encrypt_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/aes.h, строка 43 · prototype

```
int AES_set_encrypt_key(const unsigned char * userKey,const int bits,AES_KEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860422"></a>

## AES_set_decrypt_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/aes.h, строка 45 · prototype

```
int AES_set_decrypt_key(const unsigned char * userKey,const int bits,AES_KEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860423"></a>

## AES_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/aes.h, строка 48 · prototype

```
void AES_encrypt(const unsigned char * in,unsigned char * out,const AES_KEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860424"></a>

## AES_decrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/aes.h, строка 50 · prototype

```
void AES_decrypt(const unsigned char * in,unsigned char * out,const AES_KEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860425"></a>

## AES_ecb_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/aes.h, строка 53 · prototype

```
void AES_ecb_encrypt(const unsigned char * in,unsigned char * out,const AES_KEY * key,const int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860426"></a>

## AES_cbc_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/aes.h, строка 55 · prototype

```
void AES_cbc_encrypt(const unsigned char * in,unsigned char * out,size_t length,const AES_KEY * key,unsigned char * ivec,const int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860427"></a>

## AES_cfb128_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/aes.h, строка 58 · prototype

```
void AES_cfb128_encrypt(const unsigned char * in,unsigned char * out,size_t length,const AES_KEY * key,unsigned char * ivec,int * num,const int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860428"></a>

## AES_cfb1_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/aes.h, строка 61 · prototype

```
void AES_cfb1_encrypt(const unsigned char * in,unsigned char * out,size_t length,const AES_KEY * key,unsigned char * ivec,int * num,const int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860429"></a>

## AES_cfb8_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/aes.h, строка 64 · prototype

```
void AES_cfb8_encrypt(const unsigned char * in,unsigned char * out,size_t length,const AES_KEY * key,unsigned char * ivec,int * num,const int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860430"></a>

## AES_ofb128_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/aes.h, строка 67 · prototype

```
void AES_ofb128_encrypt(const unsigned char * in,unsigned char * out,size_t length,const AES_KEY * key,unsigned char * ivec,int * num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860431"></a>

## AES_ige_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/aes.h, строка 71 · prototype

```
void AES_ige_encrypt(const unsigned char * in,unsigned char * out,size_t length,const AES_KEY * key,unsigned char * ivec,const int enc)
```

Комментарий исходника

```
NB: the IV is _two_ blocks long
```

<a id="sym-1860432"></a>

## AES_bi_ige_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/aes.h, строка 75 · prototype

```
void AES_bi_ige_encrypt(const unsigned char * in,unsigned char * out,size_t length,const AES_KEY * key,const AES_KEY * key2,const unsigned char * ivec,const int enc)
```

Комментарий исходника

```
NB: the IV is _four_ blocks long
```

<a id="sym-1860433"></a>

## AES_wrap_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/aes.h, строка 80 · prototype

```
int AES_wrap_key(AES_KEY * key,const unsigned char * iv,unsigned char * out,const unsigned char * in,unsigned int inlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860434"></a>

## AES_unwrap_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/aes.h, строка 83 · prototype

```
int AES_unwrap_key(AES_KEY * key,const unsigned char * iv,unsigned char * out,const unsigned char * in,unsigned int inlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860435"></a>

## TYPEDEF_D2I2D_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 277 · prototype

```
TYPEDEF_D2I2D_OF(void)
```

[Одноимённые определения макроса](macros.md#macro-1886)

<a id="sym-1860436"></a>

## DECLARE_ASN1_FUNCTIONS_fname

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 518 · prototype

```
DECLARE_ASN1_FUNCTIONS_fname(ASN1_TYPE,ASN1_ANY,ASN1_TYPE)
```

[Одноимённые определения макроса](macros.md#macro-236)

<a id="sym-1860437"></a>

## ASN1_TYPE_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 521 · prototype

```
void ASN1_TYPE_set(ASN1_TYPE * a,int type,void * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860438"></a>

## ASN1_TYPE_set1

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 522 · prototype

```
int ASN1_TYPE_set1(ASN1_TYPE * a,int type,const void * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860439"></a>

## ASN1_TYPE_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 523 · prototype

```
int ASN1_TYPE_cmp(const ASN1_TYPE * a,const ASN1_TYPE * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860440"></a>

## ASN1_TYPE_pack_sequence

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 525 · prototype

```
ASN1_TYPE * ASN1_TYPE_pack_sequence(const ASN1_ITEM * it,void * s,ASN1_TYPE ** t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860441"></a>

## ASN1_TYPE_unpack_sequence

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 526 · prototype

```
void * ASN1_TYPE_unpack_sequence(const ASN1_ITEM * it,const ASN1_TYPE * t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860442"></a>

## ASN1_OBJECT_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 528 · prototype

```
ASN1_OBJECT * ASN1_OBJECT_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860443"></a>

## ASN1_OBJECT_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 529 · prototype

```
void ASN1_OBJECT_free(ASN1_OBJECT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860444"></a>

## i2d_ASN1_OBJECT

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 530 · prototype

```
int i2d_ASN1_OBJECT(const ASN1_OBJECT * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860445"></a>

## d2i_ASN1_OBJECT

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 531 · prototype

```
ASN1_OBJECT * d2i_ASN1_OBJECT(ASN1_OBJECT ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860446"></a>

## DEFINE_STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 536 · prototype

```
ASN1_OBJECT DEFINE_STACK_OF(ASN1_OBJECT)
```

[Одноимённые определения макроса](macros.md#macro-449)

<a id="sym-1860447"></a>

## ASN1_STRING_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 539 · prototype

```
void ASN1_STRING_free(ASN1_STRING * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860448"></a>

## ASN1_STRING_clear_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 540 · prototype

```
void ASN1_STRING_clear_free(ASN1_STRING * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860449"></a>

## ASN1_STRING_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 541 · prototype

```
int ASN1_STRING_copy(ASN1_STRING * dst,const ASN1_STRING * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860450"></a>

## ASN1_STRING_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 542 · prototype

```
ASN1_STRING * ASN1_STRING_dup(const ASN1_STRING * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860451"></a>

## ASN1_STRING_type_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 543 · prototype

```
ASN1_STRING * ASN1_STRING_type_new(int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860452"></a>

## ASN1_STRING_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 544 · prototype

```
int ASN1_STRING_cmp(const ASN1_STRING * a,const ASN1_STRING * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860453"></a>

## ASN1_STRING_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 549 · prototype

```
int ASN1_STRING_set(ASN1_STRING * str,const void * data,int len)
```

Комментарий исходника

```
Since this is used to store all sorts of things, via macros, for now,
make its data void *
```

<a id="sym-1860454"></a>

## ASN1_STRING_set0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 550 · prototype

```
void ASN1_STRING_set0(ASN1_STRING * str,void * data,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860455"></a>

## ASN1_STRING_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 551 · prototype

```
int ASN1_STRING_length(const ASN1_STRING * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860456"></a>

## ASN1_STRING_length_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 552 · prototype

```
void ASN1_STRING_length_set(ASN1_STRING * x,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860457"></a>

## ASN1_STRING_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 553 · prototype

```
int ASN1_STRING_type(const ASN1_STRING * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860458"></a>

## DEPRECATEDIN_1_1_0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 554 · prototype

```
DEPRECATEDIN_1_1_0(unsigned char * ASN1_STRING_data (ASN1_STRING * x)) const
```

[Одноимённые определения макроса](macros.md#macro-461)

<a id="sym-1860459"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 557 · prototype

```
DECLARE_ASN1_FUNCTIONS(ASN1_BIT_STRING)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1860460"></a>

## ASN1_BIT_STRING_set_bit

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 559 · prototype

```
int ASN1_BIT_STRING_set_bit(ASN1_BIT_STRING * a,int n,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860461"></a>

## ASN1_BIT_STRING_get_bit

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 560 · prototype

```
int ASN1_BIT_STRING_get_bit(const ASN1_BIT_STRING * a,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860462"></a>

## ASN1_BIT_STRING_check

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 561 · prototype

```
int ASN1_BIT_STRING_check(const ASN1_BIT_STRING * a,const unsigned char * flags,int flags_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860463"></a>

## ASN1_BIT_STRING_name_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 564 · prototype

```
int ASN1_BIT_STRING_name_print(BIO * out,ASN1_BIT_STRING * bs,BIT_STRING_BITNAME * tbl,int indent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860464"></a>

## ASN1_BIT_STRING_num_asc

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 566 · prototype

```
int ASN1_BIT_STRING_num_asc(const char * name,BIT_STRING_BITNAME * tbl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860465"></a>

## ASN1_BIT_STRING_set_asc

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 567 · prototype

```
int ASN1_BIT_STRING_set_asc(ASN1_BIT_STRING * bs,const char * name,int value,BIT_STRING_BITNAME * tbl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860466"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 570 · prototype

```
DECLARE_ASN1_FUNCTIONS(ASN1_INTEGER)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1860467"></a>

## ASN1_INTEGER_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 573 · prototype

```
ASN1_INTEGER * ASN1_INTEGER_dup(const ASN1_INTEGER * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860468"></a>

## ASN1_INTEGER_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 574 · prototype

```
int ASN1_INTEGER_cmp(const ASN1_INTEGER * x,const ASN1_INTEGER * y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860469"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 576 · prototype

```
DECLARE_ASN1_FUNCTIONS(ASN1_ENUMERATED)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1860470"></a>

## ASN1_UTCTIME_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 579 · prototype

```
ASN1_UTCTIME * ASN1_UTCTIME_set(ASN1_UTCTIME * s,time_t t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860471"></a>

## ASN1_UTCTIME_adj

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 580 · prototype

```
ASN1_UTCTIME * ASN1_UTCTIME_adj(ASN1_UTCTIME * s,time_t t,int offset_day,long offset_sec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860472"></a>

## ASN1_UTCTIME_set_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 582 · prototype

```
int ASN1_UTCTIME_set_string(ASN1_UTCTIME * s,const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860473"></a>

## ASN1_UTCTIME_cmp_time_t

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 583 · prototype

```
int ASN1_UTCTIME_cmp_time_t(const ASN1_UTCTIME * s,time_t t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860474"></a>

## ASN1_GENERALIZEDTIME_check

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 585 · prototype

```
int ASN1_GENERALIZEDTIME_check(const ASN1_GENERALIZEDTIME * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860475"></a>

## ASN1_GENERALIZEDTIME_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 586 · prototype

```
ASN1_GENERALIZEDTIME * ASN1_GENERALIZEDTIME_set(ASN1_GENERALIZEDTIME * s,time_t t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860476"></a>

## ASN1_GENERALIZEDTIME_adj

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 588 · prototype

```
ASN1_GENERALIZEDTIME * ASN1_GENERALIZEDTIME_adj(ASN1_GENERALIZEDTIME * s,time_t t,int offset_day,long offset_sec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860477"></a>

## ASN1_GENERALIZEDTIME_set_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 591 · prototype

```
int ASN1_GENERALIZEDTIME_set_string(ASN1_GENERALIZEDTIME * s,const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860478"></a>

## ASN1_TIME_diff

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 593 · prototype

```
int ASN1_TIME_diff(int * pday,int * psec,const ASN1_TIME * from,const ASN1_TIME * to)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860479"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 596 · prototype

```
DECLARE_ASN1_FUNCTIONS(ASN1_OCTET_STRING)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1860480"></a>

## ASN1_OCTET_STRING_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 598 · prototype

```
int ASN1_OCTET_STRING_cmp(const ASN1_OCTET_STRING * a,const ASN1_OCTET_STRING * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860481"></a>

## ASN1_OCTET_STRING_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 600 · prototype

```
int ASN1_OCTET_STRING_set(ASN1_OCTET_STRING * str,const unsigned char * data,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860482"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 604 · prototype

```
ASN1_VISIBLESTRING DECLARE_ASN1_FUNCTIONS(ASN1_UNIVERSALSTRING)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1860483"></a>

## UTF8_putc

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 610 · prototype

```
int UTF8_putc(unsigned char * str,int len,unsigned long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860484"></a>

## DECLARE_ASN1_FUNCTIONS_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 612 · prototype

```
DECLARE_ASN1_FUNCTIONS_name(ASN1_STRING,ASN1_PRINTABLE)
```

[Одноимённые определения макроса](macros.md#macro-237)

<a id="sym-1860485"></a>

## ASN1_TIME_adj

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 627 · prototype

```
ASN1_TIME * ASN1_TIME_adj(ASN1_TIME * s,time_t t,int offset_day,long offset_sec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860486"></a>

## ASN1_TIME_check

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 629 · prototype

```
int ASN1_TIME_check(const ASN1_TIME * t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860487"></a>

## ASN1_TIME_to_generalizedtime

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 630 · prototype

```
ASN1_GENERALIZEDTIME * ASN1_TIME_to_generalizedtime(const ASN1_TIME * t,ASN1_GENERALIZEDTIME ** out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860488"></a>

## ASN1_TIME_set_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 632 · prototype

```
int ASN1_TIME_set_string(ASN1_TIME * s,const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860489"></a>

## ASN1_TIME_set_string_X509

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 633 · prototype

```
int ASN1_TIME_set_string_X509(ASN1_TIME * s,const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860490"></a>

## ASN1_TIME_to_tm

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 634 · prototype

```
int ASN1_TIME_to_tm(const ASN1_TIME * s,struct tm * tm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860491"></a>

## ASN1_TIME_normalize

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 635 · prototype

```
int ASN1_TIME_normalize(ASN1_TIME * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860492"></a>

## ASN1_TIME_cmp_time_t

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 636 · prototype

```
int ASN1_TIME_cmp_time_t(const ASN1_TIME * s,time_t t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860493"></a>

## ASN1_TIME_compare

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 637 · prototype

```
int ASN1_TIME_compare(const ASN1_TIME * a,const ASN1_TIME * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860494"></a>

## i2a_ASN1_INTEGER

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 639 · prototype

```
int i2a_ASN1_INTEGER(BIO * bp,const ASN1_INTEGER * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860495"></a>

## a2i_ASN1_INTEGER

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 640 · prototype

```
int a2i_ASN1_INTEGER(BIO * bp,ASN1_INTEGER * bs,char * buf,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860496"></a>

## i2a_ASN1_ENUMERATED

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 641 · prototype

```
int i2a_ASN1_ENUMERATED(BIO * bp,const ASN1_ENUMERATED * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860497"></a>

## a2i_ASN1_ENUMERATED

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 642 · prototype

```
int a2i_ASN1_ENUMERATED(BIO * bp,ASN1_ENUMERATED * bs,char * buf,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860498"></a>

## i2a_ASN1_OBJECT

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 643 · prototype

```
int i2a_ASN1_OBJECT(BIO * bp,const ASN1_OBJECT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860499"></a>

## a2i_ASN1_STRING

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 644 · prototype

```
int a2i_ASN1_STRING(BIO * bp,ASN1_STRING * bs,char * buf,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860500"></a>

## i2a_ASN1_STRING

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 645 · prototype

```
int i2a_ASN1_STRING(BIO * bp,const ASN1_STRING * a,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860501"></a>

## i2t_ASN1_OBJECT

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 646 · prototype

```
int i2t_ASN1_OBJECT(char * buf,int buf_len,const ASN1_OBJECT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860502"></a>

## a2d_ASN1_OBJECT

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 648 · prototype

```
int a2d_ASN1_OBJECT(unsigned char * out,int olen,const char * buf,int num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860503"></a>

## ASN1_OBJECT_create

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 649 · prototype

```
ASN1_OBJECT * ASN1_OBJECT_create(int nid,unsigned char * data,int len,const char * sn,const char * ln)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860504"></a>

## ASN1_INTEGER_get_int64

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 652 · prototype

```
int ASN1_INTEGER_get_int64(int64_t * pr,const ASN1_INTEGER * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860505"></a>

## ASN1_INTEGER_set_int64

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 653 · prototype

```
int ASN1_INTEGER_set_int64(ASN1_INTEGER * a,int64_t r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860506"></a>

## ASN1_INTEGER_get_uint64

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 654 · prototype

```
int ASN1_INTEGER_get_uint64(uint64_t * pr,const ASN1_INTEGER * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860507"></a>

## ASN1_INTEGER_set_uint64

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 655 · prototype

```
int ASN1_INTEGER_set_uint64(ASN1_INTEGER * a,uint64_t r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860508"></a>

## ASN1_INTEGER_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 657 · prototype

```
int ASN1_INTEGER_set(ASN1_INTEGER * a,long v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860509"></a>

## ASN1_INTEGER_get

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 658 · prototype

```
long ASN1_INTEGER_get(const ASN1_INTEGER * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860510"></a>

## BN_to_ASN1_INTEGER

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 659 · prototype

```
ASN1_INTEGER * BN_to_ASN1_INTEGER(const BIGNUM * bn,ASN1_INTEGER * ai)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860511"></a>

## ASN1_INTEGER_to_BN

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 660 · prototype

```
BIGNUM * ASN1_INTEGER_to_BN(const ASN1_INTEGER * ai,BIGNUM * bn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860512"></a>

## ASN1_ENUMERATED_get_int64

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 662 · prototype

```
int ASN1_ENUMERATED_get_int64(int64_t * pr,const ASN1_ENUMERATED * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860513"></a>

## ASN1_ENUMERATED_set_int64

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 663 · prototype

```
int ASN1_ENUMERATED_set_int64(ASN1_ENUMERATED * a,int64_t r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860514"></a>

## ASN1_ENUMERATED_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 666 · prototype

```
int ASN1_ENUMERATED_set(ASN1_ENUMERATED * a,long v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860515"></a>

## ASN1_ENUMERATED_get

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 667 · prototype

```
long ASN1_ENUMERATED_get(const ASN1_ENUMERATED * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860516"></a>

## BN_to_ASN1_ENUMERATED

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 668 · prototype

```
ASN1_ENUMERATED * BN_to_ASN1_ENUMERATED(const BIGNUM * bn,ASN1_ENUMERATED * ai)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860517"></a>

## ASN1_ENUMERATED_to_BN

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 669 · prototype

```
BIGNUM * ASN1_ENUMERATED_to_BN(const ASN1_ENUMERATED * ai,BIGNUM * bn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860518"></a>

## ASN1_PRINTABLE_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 673 · prototype

```
int ASN1_PRINTABLE_type(const unsigned char * s,int max)
```

Комментарий исходника

```
given a string, return the correct type, max is the maximum length
```

<a id="sym-1860519"></a>

## ASN1_tag2bit

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 675 · prototype

```
unsigned long ASN1_tag2bit(int tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860520"></a>

## ASN1_get_object

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 678 · prototype

```
int ASN1_get_object(const unsigned char ** pp,long * plength,int * ptag,int * pclass,long omax)
```

Комментарий исходника

```
SPECIALS
```

<a id="sym-1860521"></a>

## ASN1_check_infinite_end

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 680 · prototype

```
int ASN1_check_infinite_end(unsigned char ** p,long len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860522"></a>

## ASN1_const_check_infinite_end

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 681 · prototype

```
int ASN1_const_check_infinite_end(const unsigned char ** p,long len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860523"></a>

## ASN1_put_object

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 682 · prototype

```
void ASN1_put_object(unsigned char ** pp,int constructed,int length,int tag,int xclass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860524"></a>

## ASN1_put_eoc

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 684 · prototype

```
int ASN1_put_eoc(unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860525"></a>

## ASN1_object_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 685 · prototype

```
int ASN1_object_size(int constructed,int length,int tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860526"></a>

## ASN1_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 688 · prototype

```
void * ASN1_dup(i2d_of_void * i2d,d2i_of_void * d2i,void * x)
```

Комментарий исходника

```
Used to implement other functions
```

<a id="sym-1860527"></a>

## ASN1_item_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 700 · prototype

```
void * ASN1_item_dup(const ASN1_ITEM * it,void * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860528"></a>

## ASN1_d2i_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 709 · prototype

```
void * ASN1_d2i_fp(void * (* xnew)(void),d2i_of_void * d2i,FILE * in,void ** x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860529"></a>

## ASN1_item_d2i_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 717 · prototype

```
void * ASN1_item_d2i_fp(const ASN1_ITEM * it,FILE * in,void * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860530"></a>

## ASN1_i2d_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 718 · prototype

```
int ASN1_i2d_fp(i2d_of_void * i2d,FILE * out,void * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860531"></a>

## ASN1_item_i2d_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 730 · prototype

```
int ASN1_item_i2d_fp(const ASN1_ITEM * it,FILE * out,void * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860532"></a>

## ASN1_STRING_print_ex_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 731 · prototype

```
int ASN1_STRING_print_ex_fp(FILE * fp,const ASN1_STRING * str,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860533"></a>

## ASN1_STRING_to_UTF8

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 734 · prototype

```
int ASN1_STRING_to_UTF8(unsigned char ** out,const ASN1_STRING * in)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860534"></a>

## ASN1_d2i_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 736 · prototype

```
void * ASN1_d2i_bio(void * (* xnew)(void),d2i_of_void * d2i,BIO * in,void ** x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860535"></a>

## ASN1_item_d2i_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 744 · prototype

```
void * ASN1_item_d2i_bio(const ASN1_ITEM * it,BIO * in,void * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860536"></a>

## ASN1_i2d_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 745 · prototype

```
int ASN1_i2d_bio(i2d_of_void * i2d,BIO * out,unsigned char * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860537"></a>

## ASN1_item_i2d_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 757 · prototype

```
int ASN1_item_i2d_bio(const ASN1_ITEM * it,BIO * out,void * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860538"></a>

## ASN1_UTCTIME_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 758 · prototype

```
int ASN1_UTCTIME_print(BIO * fp,const ASN1_UTCTIME * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860539"></a>

## ASN1_GENERALIZEDTIME_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 759 · prototype

```
int ASN1_GENERALIZEDTIME_print(BIO * fp,const ASN1_GENERALIZEDTIME * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860540"></a>

## ASN1_TIME_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 760 · prototype

```
int ASN1_TIME_print(BIO * fp,const ASN1_TIME * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860541"></a>

## ASN1_STRING_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 761 · prototype

```
int ASN1_STRING_print(BIO * bp,const ASN1_STRING * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860542"></a>

## ASN1_STRING_print_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 762 · prototype

```
int ASN1_STRING_print_ex(BIO * out,const ASN1_STRING * str,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860543"></a>

## ASN1_buf_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 763 · prototype

```
int ASN1_buf_print(BIO * bp,const unsigned char * buf,size_t buflen,int off)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860544"></a>

## ASN1_bn_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 764 · prototype

```
int ASN1_bn_print(BIO * bp,const char * number,const BIGNUM * num,unsigned char * buf,int off)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860545"></a>

## ASN1_parse

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 766 · prototype

```
int ASN1_parse(BIO * bp,const unsigned char * pp,long len,int indent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860546"></a>

## ASN1_parse_dump

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 767 · prototype

```
int ASN1_parse_dump(BIO * bp,const unsigned char * pp,long len,int indent,int dump)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860547"></a>

## ASN1_tag2str

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 769 · prototype

```
const char * ASN1_tag2str(int tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860548"></a>

## ASN1_UNIVERSALSTRING_to_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 773 · prototype

```
int ASN1_UNIVERSALSTRING_to_string(ASN1_UNIVERSALSTRING * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860549"></a>

## ASN1_TYPE_set_octetstring

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 775 · prototype

```
int ASN1_TYPE_set_octetstring(ASN1_TYPE * a,unsigned char * data,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860550"></a>

## ASN1_TYPE_get_octetstring

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 776 · prototype

```
int ASN1_TYPE_get_octetstring(const ASN1_TYPE * a,unsigned char * data,int max_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860551"></a>

## ASN1_TYPE_set_int_octetstring

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 777 · prototype

```
int ASN1_TYPE_set_int_octetstring(ASN1_TYPE * a,long num,unsigned char * data,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860552"></a>

## ASN1_TYPE_get_int_octetstring

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 779 · prototype

```
int ASN1_TYPE_get_int_octetstring(const ASN1_TYPE * a,long * num,unsigned char * data,int max_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860553"></a>

## ASN1_item_unpack

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 782 · prototype

```
void * ASN1_item_unpack(const ASN1_STRING * oct,const ASN1_ITEM * it)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860554"></a>

## ASN1_item_pack

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 784 · prototype

```
ASN1_STRING * ASN1_item_pack(void * obj,const ASN1_ITEM * it,ASN1_OCTET_STRING ** oct)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860555"></a>

## ASN1_STRING_set_default_mask

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 787 · prototype

```
void ASN1_STRING_set_default_mask(unsigned long mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860556"></a>

## ASN1_STRING_set_default_mask_asc

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 788 · prototype

```
int ASN1_STRING_set_default_mask_asc(const char * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860557"></a>

## ASN1_STRING_get_default_mask

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 789 · prototype

```
unsigned long ASN1_STRING_get_default_mask(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860558"></a>

## ASN1_mbstring_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 790 · prototype

```
int ASN1_mbstring_copy(ASN1_STRING ** out,const unsigned char * in,int len,int inform,unsigned long mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860559"></a>

## ASN1_mbstring_ncopy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 792 · prototype

```
int ASN1_mbstring_ncopy(ASN1_STRING ** out,const unsigned char * in,int len,int inform,unsigned long mask,long minsize,long maxsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860560"></a>

## ASN1_STRING_set_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 796 · prototype

```
ASN1_STRING * ASN1_STRING_set_by_NID(ASN1_STRING ** out,const unsigned char * in,int inlen,int inform,int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860561"></a>

## ASN1_STRING_TABLE_get

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 799 · prototype

```
ASN1_STRING_TABLE * ASN1_STRING_TABLE_get(int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860562"></a>

## ASN1_STRING_TABLE_add

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 800 · prototype

```
int ASN1_STRING_TABLE_add(int,long,long,unsigned long,unsigned long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860563"></a>

## ASN1_STRING_TABLE_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 801 · prototype

```
void ASN1_STRING_TABLE_cleanup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860564"></a>

## ASN1_item_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 806 · prototype

```
ASN1_VALUE * ASN1_item_new(const ASN1_ITEM * it)
```

Комментарий исходника

```
Old API compatible functions
```

<a id="sym-1860565"></a>

## ASN1_item_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 807 · prototype

```
void ASN1_item_free(ASN1_VALUE * val,const ASN1_ITEM * it)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860566"></a>

## ASN1_item_d2i

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 808 · prototype

```
ASN1_VALUE * ASN1_item_d2i(ASN1_VALUE ** val,const unsigned char ** in,long len,const ASN1_ITEM * it)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860567"></a>

## ASN1_item_i2d

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 810 · prototype

```
int ASN1_item_i2d(ASN1_VALUE * val,unsigned char ** out,const ASN1_ITEM * it)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860568"></a>

## ASN1_item_ndef_i2d

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 811 · prototype

```
int ASN1_item_ndef_i2d(ASN1_VALUE * val,unsigned char ** out,const ASN1_ITEM * it)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860569"></a>

## ASN1_add_oid_module

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 814 · prototype

```
void ASN1_add_oid_module(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860570"></a>

## ASN1_add_stable_module

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 815 · prototype

```
void ASN1_add_stable_module(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860571"></a>

## ASN1_generate_nconf

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 817 · prototype

```
ASN1_TYPE * ASN1_generate_nconf(const char * str,CONF * nconf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860572"></a>

## ASN1_generate_v3

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 818 · prototype

```
ASN1_TYPE * ASN1_generate_v3(const char * str,X509V3_CTX * cnf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860573"></a>

## ASN1_str2mask

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 819 · prototype

```
int ASN1_str2mask(const char * str,unsigned long * pmask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860574"></a>

## ASN1_item_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 842 · prototype

```
int ASN1_item_print(BIO * out,ASN1_VALUE * ifld,int indent,const ASN1_ITEM * it,const ASN1_PCTX * pctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860575"></a>

## ASN1_PCTX_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 844 · prototype

```
ASN1_PCTX * ASN1_PCTX_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860576"></a>

## ASN1_PCTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 845 · prototype

```
void ASN1_PCTX_free(ASN1_PCTX * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860577"></a>

## ASN1_PCTX_get_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 846 · prototype

```
unsigned long ASN1_PCTX_get_flags(const ASN1_PCTX * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860578"></a>

## ASN1_PCTX_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 847 · prototype

```
void ASN1_PCTX_set_flags(ASN1_PCTX * p,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860579"></a>

## ASN1_PCTX_get_nm_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 848 · prototype

```
unsigned long ASN1_PCTX_get_nm_flags(const ASN1_PCTX * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860580"></a>

## ASN1_PCTX_set_nm_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 849 · prototype

```
void ASN1_PCTX_set_nm_flags(ASN1_PCTX * p,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860581"></a>

## ASN1_PCTX_get_cert_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 850 · prototype

```
unsigned long ASN1_PCTX_get_cert_flags(const ASN1_PCTX * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860582"></a>

## ASN1_PCTX_set_cert_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 851 · prototype

```
void ASN1_PCTX_set_cert_flags(ASN1_PCTX * p,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860583"></a>

## ASN1_PCTX_get_oid_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 852 · prototype

```
unsigned long ASN1_PCTX_get_oid_flags(const ASN1_PCTX * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860584"></a>

## ASN1_PCTX_set_oid_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 853 · prototype

```
void ASN1_PCTX_set_oid_flags(ASN1_PCTX * p,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860585"></a>

## ASN1_PCTX_get_str_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 854 · prototype

```
unsigned long ASN1_PCTX_get_str_flags(const ASN1_PCTX * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860586"></a>

## ASN1_PCTX_set_str_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 855 · prototype

```
void ASN1_PCTX_set_str_flags(ASN1_PCTX * p,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860587"></a>

## ASN1_SCTX_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 857 · prototype

```
ASN1_SCTX * ASN1_SCTX_new(int (* scan_cb)(ASN1_SCTX * ctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1860588"></a>

## ASN1_SCTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 858 · prototype

```
void ASN1_SCTX_free(ASN1_SCTX * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860589"></a>

## ASN1_SCTX_get_item

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 859 · prototype

```
const ASN1_ITEM * ASN1_SCTX_get_item(ASN1_SCTX * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860590"></a>

## ASN1_SCTX_get_template

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 860 · prototype

```
const ASN1_TEMPLATE * ASN1_SCTX_get_template(ASN1_SCTX * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860591"></a>

## ASN1_SCTX_get_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 861 · prototype

```
unsigned long ASN1_SCTX_get_flags(ASN1_SCTX * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860592"></a>

## ASN1_SCTX_set_app_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 862 · prototype

```
void ASN1_SCTX_set_app_data(ASN1_SCTX * p,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860593"></a>

## ASN1_SCTX_get_app_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 863 · prototype

```
void * ASN1_SCTX_get_app_data(ASN1_SCTX * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860594"></a>

## BIO_f_asn1

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 865 · prototype

```
const BIO_METHOD * BIO_f_asn1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860595"></a>

## BIO_new_NDEF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 867 · prototype

```
BIO * BIO_new_NDEF(BIO * out,ASN1_VALUE * val,const ASN1_ITEM * it)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860596"></a>

## i2d_ASN1_bio_stream

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 869 · prototype

```
int i2d_ASN1_bio_stream(BIO * out,ASN1_VALUE * val,BIO * in,int flags,const ASN1_ITEM * it)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860597"></a>

## PEM_write_bio_ASN1_stream

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 871 · prototype

```
int PEM_write_bio_ASN1_stream(BIO * out,ASN1_VALUE * val,BIO * in,int flags,const char * hdr,const ASN1_ITEM * it)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860598"></a>

## SMIME_write_ASN1

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 873 · prototype

```
int SMIME_write_ASN1(BIO * bio,ASN1_VALUE * val,BIO * data,int flags,int ctype_nid,int econt_nid,STACK_OF (X509_ALGOR)* mdalgs,const ASN1_ITEM * it)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860599"></a>

## SMIME_read_ASN1

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 876 · prototype

```
ASN1_VALUE * SMIME_read_ASN1(BIO * bio,BIO ** bcont,const ASN1_ITEM * it)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860600"></a>

## SMIME_crlf_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 877 · prototype

```
int SMIME_crlf_copy(BIO * in,BIO * out,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860601"></a>

## SMIME_text

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 878 · prototype

```
int SMIME_text(BIO * in,BIO * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860602"></a>

## ASN1_ITEM_lookup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 880 · prototype

```
const ASN1_ITEM * ASN1_ITEM_lookup(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860603"></a>

## ASN1_ITEM_get

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1.h, строка 881 · prototype

```
const ASN1_ITEM * ASN1_ITEM_get(size_t i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860604"></a>

## ERR_load_ASN1_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1err.h, строка 19 · prototype

```
int ERR_load_ASN1_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860605"></a>

## DECLARE_ASN1_ITEM

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1t.h, строка 904 · prototype

```
ASN1_BOOLEAN DECLARE_ASN1_ITEM(ASN1_TBOOLEAN)
```

[Одноимённые определения макроса](macros.md#macro-238)

<a id="sym-1860606"></a>

## ASN1_item_ex_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1t.h, строка 933 · prototype

```
void ASN1_item_ex_free(ASN1_VALUE ** pval,const ASN1_ITEM * it)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860607"></a>

## ASN1_item_ex_d2i

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1t.h, строка 935 · prototype

```
int ASN1_item_ex_d2i(ASN1_VALUE ** pval,const unsigned char ** in,long len,const ASN1_ITEM * it,int tag,int aclass,char opt,ASN1_TLC * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860608"></a>

## ASN1_item_ex_i2d

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asn1t.h, строка 939 · prototype

```
int ASN1_item_ex_i2d(ASN1_VALUE ** pval,unsigned char ** out,const ASN1_ITEM * it,int tag,int aclass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860609"></a>

## ASYNC_init_thread

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/async.h, строка 40 · prototype

```
int ASYNC_init_thread(size_t max_size,size_t init_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860610"></a>

## ASYNC_cleanup_thread

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/async.h, строка 41 · prototype

```
void ASYNC_cleanup_thread(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860611"></a>

## ASYNC_WAIT_CTX_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/async.h, строка 44 · prototype

```
ASYNC_WAIT_CTX * ASYNC_WAIT_CTX_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860612"></a>

## ASYNC_WAIT_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/async.h, строка 45 · prototype

```
void ASYNC_WAIT_CTX_free(ASYNC_WAIT_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860613"></a>

## ASYNC_WAIT_CTX_set_wait_fd

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/async.h, строка 46 · prototype

```
int ASYNC_WAIT_CTX_set_wait_fd(ASYNC_WAIT_CTX * ctx,const void * key,OSSL_ASYNC_FD fd,void * custom_data,void (* cleanup)(ASYNC_WAIT_CTX *,const void *,OSSL_ASYNC_FD,void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1860614"></a>

## ASYNC_WAIT_CTX_get_fd

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/async.h, строка 51 · prototype

```
int ASYNC_WAIT_CTX_get_fd(ASYNC_WAIT_CTX * ctx,const void * key,OSSL_ASYNC_FD * fd,void ** custom_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860615"></a>

## ASYNC_WAIT_CTX_get_all_fds

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/async.h, строка 53 · prototype

```
int ASYNC_WAIT_CTX_get_all_fds(ASYNC_WAIT_CTX * ctx,OSSL_ASYNC_FD * fd,size_t * numfds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860616"></a>

## ASYNC_WAIT_CTX_get_changed_fds

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/async.h, строка 55 · prototype

```
int ASYNC_WAIT_CTX_get_changed_fds(ASYNC_WAIT_CTX * ctx,OSSL_ASYNC_FD * addfd,size_t * numaddfds,OSSL_ASYNC_FD * delfd,size_t * numdelfds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860617"></a>

## ASYNC_WAIT_CTX_clear_fd

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/async.h, строка 58 · prototype

```
int ASYNC_WAIT_CTX_clear_fd(ASYNC_WAIT_CTX * ctx,const void * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860618"></a>

## ASYNC_is_capable

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/async.h, строка 61 · prototype

```
int ASYNC_is_capable(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860619"></a>

## ASYNC_start_job

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/async.h, строка 63 · prototype

```
int ASYNC_start_job(ASYNC_JOB ** job,ASYNC_WAIT_CTX * ctx,int * ret,int (* func)(void *),void * args,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860620"></a>

## ASYNC_pause_job

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/async.h, строка 65 · prototype

```
int ASYNC_pause_job(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860621"></a>

## ASYNC_get_current_job

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/async.h, строка 67 · prototype

```
ASYNC_JOB * ASYNC_get_current_job(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860622"></a>

## ASYNC_get_wait_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/async.h, строка 68 · prototype

```
ASYNC_WAIT_CTX * ASYNC_get_wait_ctx(ASYNC_JOB * job)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860623"></a>

## ASYNC_block_pause

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/async.h, строка 69 · prototype

```
void ASYNC_block_pause(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860624"></a>

## ASYNC_unblock_pause

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/async.h, строка 70 · prototype

```
void ASYNC_unblock_pause(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860625"></a>

## ERR_load_ASYNC_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/asyncerr.h, строка 21 · prototype

```
int ERR_load_ASYNC_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860626"></a>

## BIO_get_new_index

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 177 · prototype

```
int BIO_get_new_index(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860627"></a>

## BIO_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 178 · prototype

```
void BIO_set_flags(BIO * b,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860628"></a>

## BIO_test_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 179 · prototype

```
int BIO_test_flags(const BIO * b,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860629"></a>

## BIO_clear_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 180 · prototype

```
void BIO_clear_flags(BIO * b,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860630"></a>

## BIO_get_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 241 · prototype

```
BIO_callback_fn BIO_get_callback(const BIO * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860631"></a>

## BIO_set_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 242 · prototype

```
void BIO_set_callback(BIO * b,BIO_callback_fn callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860632"></a>

## BIO_get_callback_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 244 · prototype

```
BIO_callback_fn_ex BIO_get_callback_ex(const BIO * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860633"></a>

## BIO_set_callback_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 245 · prototype

```
void BIO_set_callback_ex(BIO * b,BIO_callback_fn_ex callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860634"></a>

## BIO_get_callback_arg

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 247 · prototype

```
char * BIO_get_callback_arg(const BIO * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860635"></a>

## BIO_set_callback_arg

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 248 · prototype

```
void BIO_set_callback_arg(BIO * b,char * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860636"></a>

## BIO_method_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 252 · prototype

```
const char * BIO_method_name(const BIO * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860637"></a>

## BIO_method_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 253 · prototype

```
int BIO_method_type(const BIO * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860638"></a>

## BIO_read_filename

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 432 · prototype

```
int BIO_read_filename(BIO * b,const char * name)
```

[Одноимённые определения макроса](macros.md#macro-43)

Комментарий исходника

```
If you are wondering why this isn't defined, its because CONST_STRICT is
purely a compile-time kludge to allow const to be checked.
```

<a id="sym-1860639"></a>

## BIO_ctrl_pending

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 487 · prototype

```
size_t BIO_ctrl_pending(BIO * b)
```

Комментарий исходника

```
...pending macros have inappropriate return type
```

<a id="sym-1860640"></a>

## BIO_ctrl_wpending

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 488 · prototype

```
size_t BIO_ctrl_wpending(BIO * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860641"></a>

## BIO_ctrl_get_write_guarantee

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 507 · prototype

```
size_t BIO_ctrl_get_write_guarantee(BIO * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860642"></a>

## BIO_ctrl_get_read_request

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 508 · prototype

```
size_t BIO_ctrl_get_read_request(BIO * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860643"></a>

## BIO_ctrl_reset_read_request

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 509 · prototype

```
int BIO_ctrl_reset_read_request(BIO * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860644"></a>

## BIO_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 529 · prototype

```
int BIO_set_ex_data(BIO * bio,int idx,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860645"></a>

## BIO_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 530 · prototype

```
void * BIO_get_ex_data(BIO * bio,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860646"></a>

## BIO_number_read

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 531 · prototype

```
uint64_t BIO_number_read(BIO * bio)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860647"></a>

## BIO_number_written

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 532 · prototype

```
uint64_t BIO_number_written(BIO * bio)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860648"></a>

## BIO_asn1_set_prefix

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 535 · prototype

```
int BIO_asn1_set_prefix(BIO * b,asn1_ps_func * prefix,asn1_ps_func * prefix_free)
```

Комментарий исходника

```
For BIO_f_asn1()
```

<a id="sym-1860649"></a>

## BIO_asn1_get_prefix

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 537 · prototype

```
int BIO_asn1_get_prefix(BIO * b,asn1_ps_func ** pprefix,asn1_ps_func ** pprefix_free)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860650"></a>

## BIO_asn1_set_suffix

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 539 · prototype

```
int BIO_asn1_set_suffix(BIO * b,asn1_ps_func * suffix,asn1_ps_func * suffix_free)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860651"></a>

## BIO_asn1_get_suffix

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 541 · prototype

```
int BIO_asn1_get_suffix(BIO * b,asn1_ps_func ** psuffix,asn1_ps_func ** psuffix_free)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860652"></a>

## BIO_s_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 544 · prototype

```
const BIO_METHOD * BIO_s_file(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860653"></a>

## BIO_new_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 545 · prototype

```
BIO * BIO_new_file(const char * filename,const char * mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860654"></a>

## BIO_new_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 547 · prototype

```
BIO * BIO_new_fp(FILE * stream,int close_flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860655"></a>

## BIO_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 549 · prototype

```
BIO * BIO_new(const BIO_METHOD * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860656"></a>

## BIO_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 550 · prototype

```
int BIO_free(BIO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860657"></a>

## BIO_set_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 551 · prototype

```
void BIO_set_data(BIO * a,void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860658"></a>

## BIO_get_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 552 · prototype

```
void * BIO_get_data(BIO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860659"></a>

## BIO_set_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 553 · prototype

```
void BIO_set_init(BIO * a,int init)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860660"></a>

## BIO_get_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 554 · prototype

```
int BIO_get_init(BIO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860661"></a>

## BIO_set_shutdown

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 555 · prototype

```
void BIO_set_shutdown(BIO * a,int shut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860662"></a>

## BIO_get_shutdown

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 556 · prototype

```
int BIO_get_shutdown(BIO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860663"></a>

## BIO_vfree

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 557 · prototype

```
void BIO_vfree(BIO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860664"></a>

## BIO_up_ref

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 558 · prototype

```
int BIO_up_ref(BIO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860665"></a>

## BIO_read

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 559 · prototype

```
int BIO_read(BIO * b,void * data,int dlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860666"></a>

## BIO_read_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 560 · prototype

```
int BIO_read_ex(BIO * b,void * data,size_t dlen,size_t * readbytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860667"></a>

## BIO_gets

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 561 · prototype

```
int BIO_gets(BIO * bp,char * buf,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860668"></a>

## BIO_write

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 562 · prototype

```
int BIO_write(BIO * b,const void * data,int dlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860669"></a>

## BIO_write_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 563 · prototype

```
int BIO_write_ex(BIO * b,const void * data,size_t dlen,size_t * written)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860670"></a>

## BIO_puts

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 564 · prototype

```
int BIO_puts(BIO * bp,const char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860671"></a>

## BIO_indent

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 565 · prototype

```
int BIO_indent(BIO * b,int indent,int max)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860672"></a>

## BIO_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 566 · prototype

```
long BIO_ctrl(BIO * bp,int cmd,long larg,void * parg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860673"></a>

## BIO_callback_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 567 · prototype

```
long BIO_callback_ctrl(BIO * b,int cmd,BIO_info_cb * fp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860674"></a>

## BIO_ptr_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 568 · prototype

```
void * BIO_ptr_ctrl(BIO * bp,int cmd,long larg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860675"></a>

## BIO_int_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 569 · prototype

```
long BIO_int_ctrl(BIO * bp,int cmd,long larg,int iarg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860676"></a>

## BIO_push

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 570 · prototype

```
BIO * BIO_push(BIO * b,BIO * append)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860677"></a>

## BIO_pop

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 571 · prototype

```
BIO * BIO_pop(BIO * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860678"></a>

## BIO_free_all

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 572 · prototype

```
void BIO_free_all(BIO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860679"></a>

## BIO_find_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 573 · prototype

```
BIO * BIO_find_type(BIO * b,int bio_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860680"></a>

## BIO_next

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 574 · prototype

```
BIO * BIO_next(BIO * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860681"></a>

## BIO_set_next

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 575 · prototype

```
void BIO_set_next(BIO * b,BIO * next)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860682"></a>

## BIO_get_retry_BIO

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 576 · prototype

```
BIO * BIO_get_retry_BIO(BIO * bio,int * reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860683"></a>

## BIO_get_retry_reason

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 577 · prototype

```
int BIO_get_retry_reason(BIO * bio)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860684"></a>

## BIO_set_retry_reason

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 578 · prototype

```
void BIO_set_retry_reason(BIO * bio,int reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860685"></a>

## BIO_dup_chain

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 579 · prototype

```
BIO * BIO_dup_chain(BIO * in)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860686"></a>

## BIO_nread0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 581 · prototype

```
int BIO_nread0(BIO * bio,char ** buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860687"></a>

## BIO_nread

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 582 · prototype

```
int BIO_nread(BIO * bio,char ** buf,int num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860688"></a>

## BIO_nwrite0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 583 · prototype

```
int BIO_nwrite0(BIO * bio,char ** buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860689"></a>

## BIO_nwrite

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 584 · prototype

```
int BIO_nwrite(BIO * bio,char ** buf,int num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860690"></a>

## BIO_debug_callback

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 586 · prototype

```
long BIO_debug_callback(BIO * bio,int cmd,const char * argp,int argi,long argl,long ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860691"></a>

## BIO_s_mem

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 589 · prototype

```
const BIO_METHOD * BIO_s_mem(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860692"></a>

## BIO_s_secmem

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 590 · prototype

```
const BIO_METHOD * BIO_s_secmem(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860693"></a>

## BIO_new_mem_buf

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 591 · prototype

```
BIO * BIO_new_mem_buf(const void * buf,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860694"></a>

## BIO_s_socket

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 593 · prototype

```
const BIO_METHOD * BIO_s_socket(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860695"></a>

## BIO_s_connect

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 594 · prototype

```
const BIO_METHOD * BIO_s_connect(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860696"></a>

## BIO_s_accept

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 595 · prototype

```
const BIO_METHOD * BIO_s_accept(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860697"></a>

## BIO_s_fd

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 597 · prototype

```
const BIO_METHOD * BIO_s_fd(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860698"></a>

## BIO_s_log

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 598 · prototype

```
const BIO_METHOD * BIO_s_log(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860699"></a>

## BIO_s_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 599 · prototype

```
const BIO_METHOD * BIO_s_bio(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860700"></a>

## BIO_s_null

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 600 · prototype

```
const BIO_METHOD * BIO_s_null(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860701"></a>

## BIO_f_null

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 601 · prototype

```
const BIO_METHOD * BIO_f_null(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860702"></a>

## BIO_f_buffer

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 602 · prototype

```
const BIO_METHOD * BIO_f_buffer(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860703"></a>

## BIO_f_linebuffer

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 603 · prototype

```
const BIO_METHOD * BIO_f_linebuffer(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860704"></a>

## BIO_f_nbio_test

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 604 · prototype

```
const BIO_METHOD * BIO_f_nbio_test(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860705"></a>

## BIO_s_datagram

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 606 · prototype

```
const BIO_METHOD * BIO_s_datagram(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860706"></a>

## BIO_dgram_non_fatal_error

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 607 · prototype

```
int BIO_dgram_non_fatal_error(int error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860707"></a>

## BIO_new_dgram

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 608 · prototype

```
BIO * BIO_new_dgram(int fd,int close_flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860708"></a>

## BIO_s_datagram_sctp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 610 · prototype

```
const BIO_METHOD * BIO_s_datagram_sctp(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860709"></a>

## BIO_new_dgram_sctp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 611 · prototype

```
BIO * BIO_new_dgram_sctp(int fd,int close_flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860710"></a>

## BIO_dgram_is_sctp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 612 · prototype

```
int BIO_dgram_is_sctp(BIO * bio)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860711"></a>

## BIO_dgram_sctp_notification_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 613 · prototype

```
int BIO_dgram_sctp_notification_cb(BIO * b,void (* handle_notifications)(BIO * bio,void * context,void * buf),void * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860712"></a>

## BIO_dgram_sctp_wait_for_dry

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 618 · prototype

```
int BIO_dgram_sctp_wait_for_dry(BIO * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860713"></a>

## BIO_dgram_sctp_msg_waiting

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 619 · prototype

```
int BIO_dgram_sctp_msg_waiting(BIO * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860714"></a>

## BIO_sock_should_retry

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 624 · prototype

```
int BIO_sock_should_retry(int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860715"></a>

## BIO_sock_non_fatal_error

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 625 · prototype

```
int BIO_sock_non_fatal_error(int error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860716"></a>

## BIO_fd_should_retry

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 628 · prototype

```
int BIO_fd_should_retry(int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860717"></a>

## BIO_fd_non_fatal_error

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 629 · prototype

```
int BIO_fd_non_fatal_error(int error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860718"></a>

## BIO_dump_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 630 · prototype

```
int BIO_dump_cb(int (* cb)(const void * data,size_t len,void * u),void * u,const char * s,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860719"></a>

## BIO_dump_indent_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 632 · prototype

```
int BIO_dump_indent_cb(int (* cb)(const void * data,size_t len,void * u),void * u,const char * s,int len,int indent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860720"></a>

## BIO_dump

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 634 · prototype

```
int BIO_dump(BIO * b,const char * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860721"></a>

## BIO_dump_indent

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 635 · prototype

```
int BIO_dump_indent(BIO * b,const char * bytes,int len,int indent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860722"></a>

## BIO_dump_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 637 · prototype

```
int BIO_dump_fp(FILE * fp,const char * s,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860723"></a>

## BIO_dump_indent_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 638 · prototype

```
int BIO_dump_indent_fp(FILE * fp,const char * s,int len,int indent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860724"></a>

## BIO_hex_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 640 · prototype

```
int BIO_hex_string(BIO * out,int indent,int width,unsigned char * data,int datalen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860725"></a>

## BIO_ADDR_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 644 · prototype

```
BIO_ADDR * BIO_ADDR_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860726"></a>

## BIO_ADDR_rawmake

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 645 · prototype

```
int BIO_ADDR_rawmake(BIO_ADDR * ap,int family,const void * where,size_t wherelen,unsigned short port)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860727"></a>

## BIO_ADDR_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 647 · prototype

```
void BIO_ADDR_free(BIO_ADDR *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860728"></a>

## BIO_ADDR_clear

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 648 · prototype

```
void BIO_ADDR_clear(BIO_ADDR * ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860729"></a>

## BIO_ADDR_family

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 649 · prototype

```
int BIO_ADDR_family(const BIO_ADDR * ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860730"></a>

## BIO_ADDR_rawaddress

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 650 · prototype

```
int BIO_ADDR_rawaddress(const BIO_ADDR * ap,void * p,size_t * l)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860731"></a>

## BIO_ADDR_rawport

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 651 · prototype

```
unsigned short BIO_ADDR_rawport(const BIO_ADDR * ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860732"></a>

## BIO_ADDR_hostname_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 652 · prototype

```
char * BIO_ADDR_hostname_string(const BIO_ADDR * ap,int numeric)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860733"></a>

## BIO_ADDR_service_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 653 · prototype

```
char * BIO_ADDR_service_string(const BIO_ADDR * ap,int numeric)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860734"></a>

## BIO_ADDR_path_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 654 · prototype

```
char * BIO_ADDR_path_string(const BIO_ADDR * ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860735"></a>

## BIO_ADDRINFO_next

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 656 · prototype

```
const BIO_ADDRINFO * BIO_ADDRINFO_next(const BIO_ADDRINFO * bai)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860736"></a>

## BIO_ADDRINFO_family

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 657 · prototype

```
int BIO_ADDRINFO_family(const BIO_ADDRINFO * bai)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860737"></a>

## BIO_ADDRINFO_socktype

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 658 · prototype

```
int BIO_ADDRINFO_socktype(const BIO_ADDRINFO * bai)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860738"></a>

## BIO_ADDRINFO_protocol

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 659 · prototype

```
int BIO_ADDRINFO_protocol(const BIO_ADDRINFO * bai)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860739"></a>

## BIO_ADDRINFO_address

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 660 · prototype

```
const BIO_ADDR * BIO_ADDRINFO_address(const BIO_ADDRINFO * bai)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860740"></a>

## BIO_ADDRINFO_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 661 · prototype

```
void BIO_ADDRINFO_free(BIO_ADDRINFO * bai)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860741"></a>

## BIO_parse_hostserv

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 666 · prototype

```
int BIO_parse_hostserv(const char * hostserv,char ** host,char ** service,enum BIO_hostserv_priorities hostserv_prio)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860742"></a>

## BIO_lookup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 671 · prototype

```
int BIO_lookup(const char * host,const char * service,enum BIO_lookup_type lookup_type,int family,int socktype,BIO_ADDRINFO ** res)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860743"></a>

## BIO_lookup_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 674 · prototype

```
int BIO_lookup_ex(const char * host,const char * service,int lookup_type,int family,int socktype,int protocol,BIO_ADDRINFO ** res)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860744"></a>

## BIO_sock_error

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 677 · prototype

```
int BIO_sock_error(int sock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860745"></a>

## BIO_socket_ioctl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 678 · prototype

```
int BIO_socket_ioctl(int fd,long type,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860746"></a>

## BIO_socket_nbio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 679 · prototype

```
int BIO_socket_nbio(int fd,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860747"></a>

## BIO_sock_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 680 · prototype

```
int BIO_sock_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860748"></a>

## BIO_set_tcp_ndelay

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 684 · prototype

```
int BIO_set_tcp_ndelay(int sock,int turn_on)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860749"></a>

## BIO_sock_info

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 698 · prototype

```
int BIO_sock_info(int sock,enum BIO_sock_info_type type,union BIO_sock_info_u * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860750"></a>

## BIO_socket

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 707 · prototype

```
int BIO_socket(int domain,int socktype,int protocol,int options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860751"></a>

## BIO_connect

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 708 · prototype

```
int BIO_connect(int sock,const BIO_ADDR * addr,int options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860752"></a>

## BIO_bind

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 709 · prototype

```
int BIO_bind(int sock,const BIO_ADDR * addr,int options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860753"></a>

## BIO_listen

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 710 · prototype

```
int BIO_listen(int sock,const BIO_ADDR * addr,int options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860754"></a>

## BIO_accept_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 711 · prototype

```
int BIO_accept_ex(int accept_sock,BIO_ADDR * addr,int options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860755"></a>

## BIO_closesocket

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 712 · prototype

```
int BIO_closesocket(int sock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860756"></a>

## BIO_new_socket

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 714 · prototype

```
BIO * BIO_new_socket(int sock,int close_flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860757"></a>

## BIO_new_connect

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 715 · prototype

```
BIO * BIO_new_connect(const char * host_port)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860758"></a>

## BIO_new_accept

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 716 · prototype

```
BIO * BIO_new_accept(const char * host_port)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860759"></a>

## BIO_new_fd

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 719 · prototype

```
BIO * BIO_new_fd(int fd,int close_flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860760"></a>

## BIO_new_bio_pair

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 721 · prototype

```
int BIO_new_bio_pair(BIO ** bio1,size_t writebuf1,BIO ** bio2,size_t writebuf2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860761"></a>

## BIO_copy_next_retry

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 729 · prototype

```
void BIO_copy_next_retry(BIO * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860762"></a>

## BIO_printf

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 752 · prototype

```
int BIO_printf(BIO * bio,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860763"></a>

## BIO_vprintf

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 754 · prototype

```
int BIO_vprintf(BIO * bio,const char * format,va_list args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860764"></a>

## BIO_snprintf

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 756 · prototype

```
int BIO_snprintf(char * buf,size_t n,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860765"></a>

## BIO_vsnprintf

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 758 · prototype

```
int BIO_vsnprintf(char * buf,size_t n,const char * format,va_list args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860766"></a>

## BIO_meth_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 764 · prototype

```
BIO_METHOD * BIO_meth_new(int type,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860767"></a>

## BIO_meth_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 765 · prototype

```
void BIO_meth_free(BIO_METHOD * biom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860768"></a>

## BIO_meth_get_write

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 766 · prototype

```
int (*)(BIO *,const char *,int) BIO_meth_get_write(const BIO_METHOD * biom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860769"></a>

## BIO_meth_get_write_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 767 · prototype

```
int (*)(BIO *,const char *,size_t,size_t *) BIO_meth_get_write_ex(const BIO_METHOD * biom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860770"></a>

## BIO_meth_set_write

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 769 · prototype

```
int BIO_meth_set_write(BIO_METHOD * biom,int (* write)(BIO *,const char *,int))
```

Реализация для этой записи пока не установлена.

<a id="sym-1860771"></a>

## BIO_meth_set_write_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 771 · prototype

```
int BIO_meth_set_write_ex(BIO_METHOD * biom,int (* bwrite)(BIO *,const char *,size_t,size_t *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1860772"></a>

## BIO_meth_get_read

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 773 · prototype

```
int (*)(BIO *,char *,int) BIO_meth_get_read(const BIO_METHOD * biom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860773"></a>

## BIO_meth_get_read_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 774 · prototype

```
int (*)(BIO *,char *,size_t,size_t *) BIO_meth_get_read_ex(const BIO_METHOD * biom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860774"></a>

## BIO_meth_set_read

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 775 · prototype

```
int BIO_meth_set_read(BIO_METHOD * biom,int (* read)(BIO *,char *,int))
```

Реализация для этой записи пока не установлена.

<a id="sym-1860775"></a>

## BIO_meth_set_read_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 777 · prototype

```
int BIO_meth_set_read_ex(BIO_METHOD * biom,int (* bread)(BIO *,char *,size_t,size_t *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1860776"></a>

## BIO_meth_get_puts

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 779 · prototype

```
int (*)(BIO *,const char *) BIO_meth_get_puts(const BIO_METHOD * biom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860777"></a>

## BIO_meth_set_puts

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 780 · prototype

```
int BIO_meth_set_puts(BIO_METHOD * biom,int (* puts)(BIO *,const char *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1860778"></a>

## BIO_meth_get_gets

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 782 · prototype

```
int (*)(BIO *,char *,int) BIO_meth_get_gets(const BIO_METHOD * biom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860779"></a>

## BIO_meth_set_gets

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 783 · prototype

```
int BIO_meth_set_gets(BIO_METHOD * biom,int (* gets)(BIO *,char *,int))
```

Реализация для этой записи пока не установлена.

<a id="sym-1860780"></a>

## BIO_meth_get_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 785 · prototype

```
long (*)(BIO *,int,long,void *) BIO_meth_get_ctrl(const BIO_METHOD * biom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860781"></a>

## BIO_meth_set_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 786 · prototype

```
int BIO_meth_set_ctrl(BIO_METHOD * biom,long (* ctrl)(BIO *,int,long,void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1860782"></a>

## BIO_meth_get_create

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 788 · prototype

```
int (*)(BIO *) BIO_meth_get_create(const BIO_METHOD * bion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860783"></a>

## BIO_meth_set_create

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 789 · prototype

```
int BIO_meth_set_create(BIO_METHOD * biom,int (* create)(BIO *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1860784"></a>

## BIO_meth_get_destroy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 790 · prototype

```
int (*)(BIO *) BIO_meth_get_destroy(const BIO_METHOD * biom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860785"></a>

## BIO_meth_set_destroy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 791 · prototype

```
int BIO_meth_set_destroy(BIO_METHOD * biom,int (* destroy)(BIO *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1860786"></a>

## BIO_meth_get_callback_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 792 · prototype

```
long (*)(BIO *,int,BIO_info_cb *) BIO_meth_get_callback_ctrl(const BIO_METHOD * biom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860787"></a>

## BIO_meth_set_callback_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bio.h, строка 794 · prototype

```
int BIO_meth_set_callback_ctrl(BIO_METHOD * biom,long (* callback_ctrl)(BIO *,int,BIO_info_cb *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1860788"></a>

## ERR_load_BIO_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bioerr.h, строка 21 · prototype

```
int ERR_load_BIO_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860789"></a>

## BF_set_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/blowfish.h, строка 39 · prototype

```
void BF_set_key(BF_KEY * key,int len,const unsigned char * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860790"></a>

## BF_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/blowfish.h, строка 41 · prototype

```
void BF_encrypt(BF_LONG * data,const BF_KEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860791"></a>

## BF_decrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/blowfish.h, строка 42 · prototype

```
void BF_decrypt(BF_LONG * data,const BF_KEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860792"></a>

## BF_ecb_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/blowfish.h, строка 44 · prototype

```
void BF_ecb_encrypt(const unsigned char * in,unsigned char * out,const BF_KEY * key,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860793"></a>

## BF_cbc_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/blowfish.h, строка 46 · prototype

```
void BF_cbc_encrypt(const unsigned char * in,unsigned char * out,long length,const BF_KEY * schedule,unsigned char * ivec,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860794"></a>

## BF_cfb64_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/blowfish.h, строка 48 · prototype

```
void BF_cfb64_encrypt(const unsigned char * in,unsigned char * out,long length,const BF_KEY * schedule,unsigned char * ivec,int * num,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860795"></a>

## BF_ofb64_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/blowfish.h, строка 51 · prototype

```
void BF_ofb64_encrypt(const unsigned char * in,unsigned char * out,long length,const BF_KEY * schedule,unsigned char * ivec,int * num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860796"></a>

## BF_options

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/blowfish.h, строка 54 · prototype

```
const char * BF_options(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860797"></a>

## BN_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 70 · prototype

```
void BN_set_flags(BIGNUM * b,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860798"></a>

## BN_get_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 71 · prototype

```
int BN_get_flags(const BIGNUM * b,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860799"></a>

## BN_with_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 88 · prototype

```
void BN_with_flags(BIGNUM * dest,const BIGNUM * b,int flags)
```

Комментарий исходника

```
get a clone of a BIGNUM with changed flags, for *temporary* use only (the
two BIGNUMs cannot be used in parallel!). Also only for *read only* use. The
value |dest| should be a newly allocated BIGNUM obtained via BN_new() that
has not been otherwise initialised or used.
```

<a id="sym-1860800"></a>

## BN_GENCB_call

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 91 · prototype

```
int BN_GENCB_call(BN_GENCB * cb,int a,int b)
```

Комментарий исходника

```
Wrapper function to make using BN_GENCB easier
```

<a id="sym-1860801"></a>

## BN_GENCB_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 93 · prototype

```
BN_GENCB * BN_GENCB_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860802"></a>

## BN_GENCB_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 94 · prototype

```
void BN_GENCB_free(BN_GENCB * cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860803"></a>

## BN_GENCB_set_old

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 97 · prototype

```
void BN_GENCB_set_old(BN_GENCB * gencb,void (* callback)(int,int,void *),void * cb_arg)
```

Комментарий исходника

```
Populate a BN_GENCB structure with an "old"-style callback
```

<a id="sym-1860804"></a>

## BN_GENCB_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 101 · prototype

```
void BN_GENCB_set(BN_GENCB * gencb,int (* callback)(int,int,BN_GENCB *),void * cb_arg)
```

Комментарий исходника

```
Populate a BN_GENCB structure with a "new"-style callback
```

<a id="sym-1860805"></a>

## BN_GENCB_get_arg

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 104 · prototype

```
void * BN_GENCB_get_arg(BN_GENCB * cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860806"></a>

## BN_abs_is_word

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 183 · prototype

```
int BN_abs_is_word(const BIGNUM * a,const BN_ULONG w)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860807"></a>

## BN_is_zero

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 184 · prototype

```
int BN_is_zero(const BIGNUM * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860808"></a>

## BN_is_one

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 185 · prototype

```
int BN_is_one(const BIGNUM * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860809"></a>

## BN_is_word

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 186 · prototype

```
int BN_is_word(const BIGNUM * a,const BN_ULONG w)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860810"></a>

## BN_is_odd

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 187 · prototype

```
int BN_is_odd(const BIGNUM * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860811"></a>

## BN_zero_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 191 · prototype

```
void BN_zero_ex(BIGNUM * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860812"></a>

## BN_value_one

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 199 · prototype

```
const BIGNUM * BN_value_one(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860813"></a>

## BN_options

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 200 · prototype

```
char * BN_options(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860814"></a>

## BN_CTX_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 201 · prototype

```
BN_CTX * BN_CTX_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860815"></a>

## BN_CTX_secure_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 202 · prototype

```
BN_CTX * BN_CTX_secure_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860816"></a>

## BN_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 203 · prototype

```
void BN_CTX_free(BN_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860817"></a>

## BN_CTX_start

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 204 · prototype

```
void BN_CTX_start(BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860818"></a>

## BN_CTX_get

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 205 · prototype

```
BIGNUM * BN_CTX_get(BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860819"></a>

## BN_CTX_end

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 206 · prototype

```
void BN_CTX_end(BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860820"></a>

## BN_rand

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 207 · prototype

```
int BN_rand(BIGNUM * rnd,int bits,int top,int bottom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860821"></a>

## BN_priv_rand

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 208 · prototype

```
int BN_priv_rand(BIGNUM * rnd,int bits,int top,int bottom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860822"></a>

## BN_rand_range

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 209 · prototype

```
int BN_rand_range(BIGNUM * rnd,const BIGNUM * range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860823"></a>

## BN_priv_rand_range

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 210 · prototype

```
int BN_priv_rand_range(BIGNUM * rnd,const BIGNUM * range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860824"></a>

## BN_pseudo_rand

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 211 · prototype

```
int BN_pseudo_rand(BIGNUM * rnd,int bits,int top,int bottom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860825"></a>

## BN_pseudo_rand_range

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 212 · prototype

```
int BN_pseudo_rand_range(BIGNUM * rnd,const BIGNUM * range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860826"></a>

## BN_num_bits

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 213 · prototype

```
int BN_num_bits(const BIGNUM * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860827"></a>

## BN_num_bits_word

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 214 · prototype

```
int BN_num_bits_word(BN_ULONG l)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860828"></a>

## BN_security_bits

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 215 · prototype

```
int BN_security_bits(int L,int N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860829"></a>

## BN_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 216 · prototype

```
BIGNUM * BN_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860830"></a>

## BN_secure_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 217 · prototype

```
BIGNUM * BN_secure_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860831"></a>

## BN_clear_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 218 · prototype

```
void BN_clear_free(BIGNUM * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860832"></a>

## BN_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 219 · prototype

```
BIGNUM * BN_copy(BIGNUM * a,const BIGNUM * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860833"></a>

## BN_swap

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 220 · prototype

```
void BN_swap(BIGNUM * a,BIGNUM * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860834"></a>

## BN_bin2bn

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 221 · prototype

```
BIGNUM * BN_bin2bn(const unsigned char * s,int len,BIGNUM * ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860835"></a>

## BN_bn2bin

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 222 · prototype

```
int BN_bn2bin(const BIGNUM * a,unsigned char * to)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860836"></a>

## BN_bn2binpad

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 223 · prototype

```
int BN_bn2binpad(const BIGNUM * a,unsigned char * to,int tolen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860837"></a>

## BN_lebin2bn

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 224 · prototype

```
BIGNUM * BN_lebin2bn(const unsigned char * s,int len,BIGNUM * ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860838"></a>

## BN_bn2lebinpad

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 225 · prototype

```
int BN_bn2lebinpad(const BIGNUM * a,unsigned char * to,int tolen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860839"></a>

## BN_mpi2bn

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 226 · prototype

```
BIGNUM * BN_mpi2bn(const unsigned char * s,int len,BIGNUM * ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860840"></a>

## BN_bn2mpi

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 227 · prototype

```
int BN_bn2mpi(const BIGNUM * a,unsigned char * to)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860841"></a>

## BN_sub

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 228 · prototype

```
int BN_sub(BIGNUM * r,const BIGNUM * a,const BIGNUM * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860842"></a>

## BN_usub

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 229 · prototype

```
int BN_usub(BIGNUM * r,const BIGNUM * a,const BIGNUM * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860843"></a>

## BN_uadd

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 230 · prototype

```
int BN_uadd(BIGNUM * r,const BIGNUM * a,const BIGNUM * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860844"></a>

## BN_add

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 231 · prototype

```
int BN_add(BIGNUM * r,const BIGNUM * a,const BIGNUM * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860845"></a>

## BN_mul

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 232 · prototype

```
int BN_mul(BIGNUM * r,const BIGNUM * a,const BIGNUM * b,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860846"></a>

## BN_sqr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 233 · prototype

```
int BN_sqr(BIGNUM * r,const BIGNUM * a,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860847"></a>

## BN_set_negative

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 238 · prototype

```
void BN_set_negative(BIGNUM * b,int n)
```

Комментарий исходника

```
BN_set_negative sets sign of a BIGNUM
\param  b  pointer to the BIGNUM object
\param  n  0 if the BIGNUM b should be positive and a value != 0 otherwise
```

<a id="sym-1860848"></a>

## BN_is_negative

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 243 · prototype

```
int BN_is_negative(const BIGNUM * b)
```

Комментарий исходника

```
BN_is_negative returns 1 if the BIGNUM is negative
\param  b  pointer to the BIGNUM object
\return 1 if a < 0 and 0 otherwise
```

<a id="sym-1860849"></a>

## BN_div

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 245 · prototype

```
int BN_div(BIGNUM * dv,BIGNUM * rem,const BIGNUM * m,const BIGNUM * d,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860850"></a>

## BN_nnmod

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 248 · prototype

```
int BN_nnmod(BIGNUM * r,const BIGNUM * m,const BIGNUM * d,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860851"></a>

## BN_mod_add

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 249 · prototype

```
int BN_mod_add(BIGNUM * r,const BIGNUM * a,const BIGNUM * b,const BIGNUM * m,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860852"></a>

## BN_mod_add_quick

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 251 · prototype

```
int BN_mod_add_quick(BIGNUM * r,const BIGNUM * a,const BIGNUM * b,const BIGNUM * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860853"></a>

## BN_mod_sub

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 253 · prototype

```
int BN_mod_sub(BIGNUM * r,const BIGNUM * a,const BIGNUM * b,const BIGNUM * m,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860854"></a>

## BN_mod_sub_quick

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 255 · prototype

```
int BN_mod_sub_quick(BIGNUM * r,const BIGNUM * a,const BIGNUM * b,const BIGNUM * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860855"></a>

## BN_mod_mul

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 257 · prototype

```
int BN_mod_mul(BIGNUM * r,const BIGNUM * a,const BIGNUM * b,const BIGNUM * m,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860856"></a>

## BN_mod_sqr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 259 · prototype

```
int BN_mod_sqr(BIGNUM * r,const BIGNUM * a,const BIGNUM * m,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860857"></a>

## BN_mod_lshift1

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 260 · prototype

```
int BN_mod_lshift1(BIGNUM * r,const BIGNUM * a,const BIGNUM * m,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860858"></a>

## BN_mod_lshift1_quick

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 261 · prototype

```
int BN_mod_lshift1_quick(BIGNUM * r,const BIGNUM * a,const BIGNUM * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860859"></a>

## BN_mod_lshift

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 262 · prototype

```
int BN_mod_lshift(BIGNUM * r,const BIGNUM * a,int n,const BIGNUM * m,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860860"></a>

## BN_mod_lshift_quick

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 264 · prototype

```
int BN_mod_lshift_quick(BIGNUM * r,const BIGNUM * a,int n,const BIGNUM * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860861"></a>

## BN_mod_word

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 266 · prototype

```
BN_ULONG BN_mod_word(const BIGNUM * a,BN_ULONG w)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860862"></a>

## BN_div_word

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 267 · prototype

```
BN_ULONG BN_div_word(BIGNUM * a,BN_ULONG w)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860863"></a>

## BN_mul_word

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 268 · prototype

```
int BN_mul_word(BIGNUM * a,BN_ULONG w)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860864"></a>

## BN_add_word

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 269 · prototype

```
int BN_add_word(BIGNUM * a,BN_ULONG w)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860865"></a>

## BN_sub_word

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 270 · prototype

```
int BN_sub_word(BIGNUM * a,BN_ULONG w)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860866"></a>

## BN_set_word

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 271 · prototype

```
int BN_set_word(BIGNUM * a,BN_ULONG w)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860867"></a>

## BN_get_word

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 272 · prototype

```
BN_ULONG BN_get_word(const BIGNUM * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860868"></a>

## BN_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 274 · prototype

```
int BN_cmp(const BIGNUM * a,const BIGNUM * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860869"></a>

## BN_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 275 · prototype

```
void BN_free(BIGNUM * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860870"></a>

## BN_is_bit_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 276 · prototype

```
int BN_is_bit_set(const BIGNUM * a,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860871"></a>

## BN_lshift

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 277 · prototype

```
int BN_lshift(BIGNUM * r,const BIGNUM * a,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860872"></a>

## BN_lshift1

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 278 · prototype

```
int BN_lshift1(BIGNUM * r,const BIGNUM * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860873"></a>

## BN_exp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 279 · prototype

```
int BN_exp(BIGNUM * r,const BIGNUM * a,const BIGNUM * p,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860874"></a>

## BN_mod_exp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 281 · prototype

```
int BN_mod_exp(BIGNUM * r,const BIGNUM * a,const BIGNUM * p,const BIGNUM * m,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860875"></a>

## BN_mod_exp_mont

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 283 · prototype

```
int BN_mod_exp_mont(BIGNUM * r,const BIGNUM * a,const BIGNUM * p,const BIGNUM * m,BN_CTX * ctx,BN_MONT_CTX * m_ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860876"></a>

## BN_mod_exp_mont_consttime

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 285 · prototype

```
int BN_mod_exp_mont_consttime(BIGNUM * rr,const BIGNUM * a,const BIGNUM * p,const BIGNUM * m,BN_CTX * ctx,BN_MONT_CTX * in_mont)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860877"></a>

## BN_mod_exp_mont_word

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 288 · prototype

```
int BN_mod_exp_mont_word(BIGNUM * r,BN_ULONG a,const BIGNUM * p,const BIGNUM * m,BN_CTX * ctx,BN_MONT_CTX * m_ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860878"></a>

## BN_mod_exp2_mont

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 290 · prototype

```
int BN_mod_exp2_mont(BIGNUM * r,const BIGNUM * a1,const BIGNUM * p1,const BIGNUM * a2,const BIGNUM * p2,const BIGNUM * m,BN_CTX * ctx,BN_MONT_CTX * m_ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860879"></a>

## BN_mod_exp_simple

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 293 · prototype

```
int BN_mod_exp_simple(BIGNUM * r,const BIGNUM * a,const BIGNUM * p,const BIGNUM * m,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860880"></a>

## BN_mask_bits

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 296 · prototype

```
int BN_mask_bits(BIGNUM * a,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860881"></a>

## BN_print_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 298 · prototype

```
int BN_print_fp(FILE * fp,const BIGNUM * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860882"></a>

## BN_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 300 · prototype

```
int BN_print(BIO * bio,const BIGNUM * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860883"></a>

## BN_reciprocal

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 301 · prototype

```
int BN_reciprocal(BIGNUM * r,const BIGNUM * m,int len,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860884"></a>

## BN_rshift

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 302 · prototype

```
int BN_rshift(BIGNUM * r,const BIGNUM * a,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860885"></a>

## BN_rshift1

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 303 · prototype

```
int BN_rshift1(BIGNUM * r,const BIGNUM * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860886"></a>

## BN_clear

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 304 · prototype

```
void BN_clear(BIGNUM * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860887"></a>

## BN_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 305 · prototype

```
BIGNUM * BN_dup(const BIGNUM * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860888"></a>

## BN_ucmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 306 · prototype

```
int BN_ucmp(const BIGNUM * a,const BIGNUM * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860889"></a>

## BN_set_bit

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 307 · prototype

```
int BN_set_bit(BIGNUM * a,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860890"></a>

## BN_clear_bit

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 308 · prototype

```
int BN_clear_bit(BIGNUM * a,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860891"></a>

## BN_bn2hex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 309 · prototype

```
char * BN_bn2hex(const BIGNUM * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860892"></a>

## BN_bn2dec

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 310 · prototype

```
char * BN_bn2dec(const BIGNUM * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860893"></a>

## BN_hex2bn

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 311 · prototype

```
int BN_hex2bn(BIGNUM ** a,const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860894"></a>

## BN_dec2bn

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 312 · prototype

```
int BN_dec2bn(BIGNUM ** a,const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860895"></a>

## BN_asc2bn

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 313 · prototype

```
int BN_asc2bn(BIGNUM ** a,const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860896"></a>

## BN_gcd

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 314 · prototype

```
int BN_gcd(BIGNUM * r,const BIGNUM * a,const BIGNUM * b,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860897"></a>

## BN_kronecker

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 315 · prototype

```
int BN_kronecker(const BIGNUM * a,const BIGNUM * b,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860898"></a>

## BN_mod_inverse

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 318 · prototype

```
BIGNUM * BN_mod_inverse(BIGNUM * ret,const BIGNUM * a,const BIGNUM * n,BN_CTX * ctx)
```

Комментарий исходника

```
* -2 for
* error */
```

<a id="sym-1860899"></a>

## BN_mod_sqrt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 320 · prototype

```
BIGNUM * BN_mod_sqrt(BIGNUM * ret,const BIGNUM * a,const BIGNUM * n,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860900"></a>

## BN_consttime_swap

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 323 · prototype

```
void BN_consttime_swap(BN_ULONG swap,BIGNUM * a,BIGNUM * b,int nwords)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860901"></a>

## DEPRECATEDIN_0_9_8

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 332 · prototype

```
BIGNUM * BN_generate_prime (BIGNUM * ret,int bits,int safe,const BIGNUM * add,const BIGNUM * rem,void (* callback)(int,int,void *),void * cb_arg) DEPRECATEDIN_0_9_8(int BN_is_prime (const BIGNUM * p,int nchecks,void (* callback)(int,int,void *),BN_CTX * ctx,void * cb_arg))
```

[Одноимённые определения макроса](macros.md#macro-459)

<a id="sym-1860902"></a>

## BN_is_prime_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 345 · prototype

```
int BN_is_prime_ex(const BIGNUM * p,int nchecks,BN_CTX * ctx,BN_GENCB * cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860903"></a>

## BN_is_prime_fasttest_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 346 · prototype

```
int BN_is_prime_fasttest_ex(const BIGNUM * p,int nchecks,BN_CTX * ctx,int do_trial_division,BN_GENCB * cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860904"></a>

## BN_X931_generate_Xpq

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 349 · prototype

```
int BN_X931_generate_Xpq(BIGNUM * Xp,BIGNUM * Xq,int nbits,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860905"></a>

## BN_X931_derive_prime_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 351 · prototype

```
int BN_X931_derive_prime_ex(BIGNUM * p,BIGNUM * p1,BIGNUM * p2,const BIGNUM * Xp,const BIGNUM * Xp1,const BIGNUM * Xp2,const BIGNUM * e,BN_CTX * ctx,BN_GENCB * cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860906"></a>

## BN_X931_generate_prime_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 355 · prototype

```
int BN_X931_generate_prime_ex(BIGNUM * p,BIGNUM * p1,BIGNUM * p2,BIGNUM * Xp1,BIGNUM * Xp2,const BIGNUM * Xp,const BIGNUM * e,BN_CTX * ctx,BN_GENCB * cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860907"></a>

## BN_MONT_CTX_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 359 · prototype

```
BN_MONT_CTX * BN_MONT_CTX_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860908"></a>

## BN_mod_mul_montgomery

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 360 · prototype

```
int BN_mod_mul_montgomery(BIGNUM * r,const BIGNUM * a,const BIGNUM * b,BN_MONT_CTX * mont,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860909"></a>

## BN_to_montgomery

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 362 · prototype

```
int BN_to_montgomery(BIGNUM * r,const BIGNUM * a,BN_MONT_CTX * mont,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860910"></a>

## BN_from_montgomery

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 364 · prototype

```
int BN_from_montgomery(BIGNUM * r,const BIGNUM * a,BN_MONT_CTX * mont,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860911"></a>

## BN_MONT_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 366 · prototype

```
void BN_MONT_CTX_free(BN_MONT_CTX * mont)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860912"></a>

## BN_MONT_CTX_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 367 · prototype

```
int BN_MONT_CTX_set(BN_MONT_CTX * mont,const BIGNUM * mod,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860913"></a>

## BN_MONT_CTX_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 368 · prototype

```
BN_MONT_CTX * BN_MONT_CTX_copy(BN_MONT_CTX * to,BN_MONT_CTX * from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860914"></a>

## BN_MONT_CTX_set_locked

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 369 · prototype

```
BN_MONT_CTX * BN_MONT_CTX_set_locked(BN_MONT_CTX ** pmont,CRYPTO_RWLOCK * lock,const BIGNUM * mod,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860915"></a>

## BN_BLINDING_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 376 · prototype

```
BN_BLINDING * BN_BLINDING_new(const BIGNUM * A,const BIGNUM * Ai,BIGNUM * mod)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860916"></a>

## BN_BLINDING_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 377 · prototype

```
void BN_BLINDING_free(BN_BLINDING * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860917"></a>

## BN_BLINDING_update

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 378 · prototype

```
int BN_BLINDING_update(BN_BLINDING * b,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860918"></a>

## BN_BLINDING_convert

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 379 · prototype

```
int BN_BLINDING_convert(BIGNUM * n,BN_BLINDING * b,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860919"></a>

## BN_BLINDING_invert

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 380 · prototype

```
int BN_BLINDING_invert(BIGNUM * n,BN_BLINDING * b,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860920"></a>

## BN_BLINDING_convert_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 381 · prototype

```
int BN_BLINDING_convert_ex(BIGNUM * n,BIGNUM * r,BN_BLINDING * b,BN_CTX *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860921"></a>

## BN_BLINDING_invert_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 382 · prototype

```
int BN_BLINDING_invert_ex(BIGNUM * n,const BIGNUM * r,BN_BLINDING * b,BN_CTX *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860922"></a>

## BN_BLINDING_is_current_thread

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 385 · prototype

```
int BN_BLINDING_is_current_thread(BN_BLINDING * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860923"></a>

## BN_BLINDING_set_current_thread

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 386 · prototype

```
void BN_BLINDING_set_current_thread(BN_BLINDING * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860924"></a>

## BN_BLINDING_lock

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 387 · prototype

```
int BN_BLINDING_lock(BN_BLINDING * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860925"></a>

## BN_BLINDING_unlock

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 388 · prototype

```
int BN_BLINDING_unlock(BN_BLINDING * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860926"></a>

## BN_BLINDING_get_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 390 · prototype

```
unsigned long BN_BLINDING_get_flags(const BN_BLINDING *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860927"></a>

## BN_BLINDING_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 391 · prototype

```
void BN_BLINDING_set_flags(BN_BLINDING *,unsigned long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860928"></a>

## BN_BLINDING_create_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 392 · prototype

```
BN_BLINDING * BN_BLINDING_create_param(BN_BLINDING * b,const BIGNUM * e,BIGNUM * m,BN_CTX * ctx,int (* bn_mod_exp)(BIGNUM * r,const BIGNUM * a,const BIGNUM * p,const BIGNUM * m,BN_CTX * ctx,BN_MONT_CTX * m_ctx),BN_MONT_CTX * m_ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860929"></a>

## DEPRECATEDIN_0_9_8

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 403 · prototype

```
void BN_set_params (int mul,int high,int low,int mont) DEPRECATEDIN_0_9_8(int BN_get_params (int which))
```

[Одноимённые определения макроса](macros.md#macro-459)

<a id="sym-1860930"></a>

## BN_RECP_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 407 · prototype

```
void BN_RECP_CTX_free(BN_RECP_CTX * recp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860931"></a>

## BN_RECP_CTX_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 408 · prototype

```
int BN_RECP_CTX_set(BN_RECP_CTX * recp,const BIGNUM * rdiv,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860932"></a>

## BN_mod_mul_reciprocal

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 409 · prototype

```
int BN_mod_mul_reciprocal(BIGNUM * r,const BIGNUM * x,const BIGNUM * y,BN_RECP_CTX * recp,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860933"></a>

## BN_mod_exp_recp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 411 · prototype

```
int BN_mod_exp_recp(BIGNUM * r,const BIGNUM * a,const BIGNUM * p,const BIGNUM * m,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860934"></a>

## BN_div_recp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 413 · prototype

```
int BN_div_recp(BIGNUM * dv,BIGNUM * rem,const BIGNUM * m,BN_RECP_CTX * recp,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860935"></a>

## BN_GF2m_add

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 428 · prototype

```
int BN_GF2m_add(BIGNUM * r,const BIGNUM * a,const BIGNUM * b)
```

Комментарий исходника

```
r = a + b
```

<a id="sym-1860936"></a>

## BN_GF2m_mod

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 433 · prototype

```
int BN_GF2m_mod(BIGNUM * r,const BIGNUM * a,const BIGNUM * p)
```

Комментарий исходника

```
r=a mod p
```

<a id="sym-1860937"></a>

## BN_GF2m_mod_mul

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 435 · prototype

```
int BN_GF2m_mod_mul(BIGNUM * r,const BIGNUM * a,const BIGNUM * b,const BIGNUM * p,BN_CTX * ctx)
```

Комментарий исходника

```
r = (a * b) mod p
```

<a id="sym-1860938"></a>

## BN_GF2m_mod_sqr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 438 · prototype

```
int BN_GF2m_mod_sqr(BIGNUM * r,const BIGNUM * a,const BIGNUM * p,BN_CTX * ctx)
```

Комментарий исходника

```
r = (a * a) mod p
```

<a id="sym-1860939"></a>

## BN_GF2m_mod_inv

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 440 · prototype

```
int BN_GF2m_mod_inv(BIGNUM * r,const BIGNUM * b,const BIGNUM * p,BN_CTX * ctx)
```

Комментарий исходника

```
r = (1 / b) mod p
```

<a id="sym-1860940"></a>

## BN_GF2m_mod_div

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 442 · prototype

```
int BN_GF2m_mod_div(BIGNUM * r,const BIGNUM * a,const BIGNUM * b,const BIGNUM * p,BN_CTX * ctx)
```

Комментарий исходника

```
r = (a / b) mod p
```

<a id="sym-1860941"></a>

## BN_GF2m_mod_exp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 445 · prototype

```
int BN_GF2m_mod_exp(BIGNUM * r,const BIGNUM * a,const BIGNUM * b,const BIGNUM * p,BN_CTX * ctx)
```

Комментарий исходника

```
r = (a ^ b) mod p
```

<a id="sym-1860942"></a>

## BN_GF2m_mod_sqrt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 448 · prototype

```
int BN_GF2m_mod_sqrt(BIGNUM * r,const BIGNUM * a,const BIGNUM * p,BN_CTX * ctx)
```

Комментарий исходника

```
r = sqrt(a) mod p
```

<a id="sym-1860943"></a>

## BN_GF2m_mod_solve_quad

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 451 · prototype

```
int BN_GF2m_mod_solve_quad(BIGNUM * r,const BIGNUM * a,const BIGNUM * p,BN_CTX * ctx)
```

Комментарий исходника

```
r^2 + r = a mod p
```

<a id="sym-1860944"></a>

## BN_GF2m_mod_arr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 461 · prototype

```
int BN_GF2m_mod_arr(BIGNUM * r,const BIGNUM * a,const int p[])
```

Комментарий исходника

```
r = a mod p
```

<a id="sym-1860945"></a>

## BN_GF2m_mod_mul_arr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 463 · prototype

```
int BN_GF2m_mod_mul_arr(BIGNUM * r,const BIGNUM * a,const BIGNUM * b,const int p[],BN_CTX * ctx)
```

Комментарий исходника

```
r = (a * b) mod p
```

<a id="sym-1860946"></a>

## BN_GF2m_mod_sqr_arr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 466 · prototype

```
int BN_GF2m_mod_sqr_arr(BIGNUM * r,const BIGNUM * a,const int p[],BN_CTX * ctx)
```

Комментарий исходника

```
r = (a * a) mod p
```

<a id="sym-1860947"></a>

## BN_GF2m_mod_inv_arr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 469 · prototype

```
int BN_GF2m_mod_inv_arr(BIGNUM * r,const BIGNUM * b,const int p[],BN_CTX * ctx)
```

Комментарий исходника

```
r = (1 / b) mod p
```

<a id="sym-1860948"></a>

## BN_GF2m_mod_div_arr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 472 · prototype

```
int BN_GF2m_mod_div_arr(BIGNUM * r,const BIGNUM * a,const BIGNUM * b,const int p[],BN_CTX * ctx)
```

Комментарий исходника

```
r = (a / b) mod p
```

<a id="sym-1860949"></a>

## BN_GF2m_mod_exp_arr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 475 · prototype

```
int BN_GF2m_mod_exp_arr(BIGNUM * r,const BIGNUM * a,const BIGNUM * b,const int p[],BN_CTX * ctx)
```

Комментарий исходника

```
r = (a ^ b) mod p
```

<a id="sym-1860950"></a>

## BN_GF2m_mod_sqrt_arr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 478 · prototype

```
int BN_GF2m_mod_sqrt_arr(BIGNUM * r,const BIGNUM * a,const int p[],BN_CTX * ctx)
```

Комментарий исходника

```
r = sqrt(a) mod p
```

<a id="sym-1860951"></a>

## BN_GF2m_mod_solve_quad_arr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 481 · prototype

```
int BN_GF2m_mod_solve_quad_arr(BIGNUM * r,const BIGNUM * a,const int p[],BN_CTX * ctx)
```

Комментарий исходника

```
r^2 + r = a mod p
```

<a id="sym-1860952"></a>

## BN_GF2m_poly2arr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 483 · prototype

```
int BN_GF2m_poly2arr(const BIGNUM * a,int p[],int max)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860953"></a>

## BN_GF2m_arr2poly

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 484 · prototype

```
int BN_GF2m_arr2poly(const int p[],BIGNUM * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860954"></a>

## BN_nist_mod_192

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 491 · prototype

```
int BN_nist_mod_192(BIGNUM * r,const BIGNUM * a,const BIGNUM * p,BN_CTX * ctx)
```

Комментарий исходника

```
faster mod functions for the 'NIST primes' 0 <= a < p^2
```

<a id="sym-1860955"></a>

## BN_nist_mod_224

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 492 · prototype

```
int BN_nist_mod_224(BIGNUM * r,const BIGNUM * a,const BIGNUM * p,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860956"></a>

## BN_nist_mod_256

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 493 · prototype

```
int BN_nist_mod_256(BIGNUM * r,const BIGNUM * a,const BIGNUM * p,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860957"></a>

## BN_nist_mod_384

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 494 · prototype

```
int BN_nist_mod_384(BIGNUM * r,const BIGNUM * a,const BIGNUM * p,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860958"></a>

## BN_nist_mod_521

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 495 · prototype

```
int BN_nist_mod_521(BIGNUM * r,const BIGNUM * a,const BIGNUM * p,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860959"></a>

## BN_get0_nist_prime_192

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 497 · prototype

```
const BIGNUM * BN_get0_nist_prime_192(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860960"></a>

## BN_get0_nist_prime_224

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 498 · prototype

```
const BIGNUM * BN_get0_nist_prime_224(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860961"></a>

## BN_get0_nist_prime_256

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 499 · prototype

```
const BIGNUM * BN_get0_nist_prime_256(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860962"></a>

## BN_get0_nist_prime_384

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 500 · prototype

```
const BIGNUM * BN_get0_nist_prime_384(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860963"></a>

## BN_get0_nist_prime_521

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 501 · prototype

```
const BIGNUM * BN_get0_nist_prime_521(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860964"></a>

## BN_nist_mod_func

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 503 · prototype

```
int (*)(BIGNUM * r,const BIGNUM * a,const BIGNUM * field,BN_CTX * ctx) BN_nist_mod_func(const BIGNUM * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860965"></a>

## BN_generate_dsa_nonce

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 506 · prototype

```
int BN_generate_dsa_nonce(BIGNUM * out,const BIGNUM * range,const BIGNUM * priv,const unsigned char * message,size_t message_len,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860966"></a>

## BN_get_rfc2409_prime_768

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 511 · prototype

```
BIGNUM * BN_get_rfc2409_prime_768(BIGNUM * bn)
```

Комментарий исходника

```
Primes from RFC 2409
```

<a id="sym-1860967"></a>

## BN_get_rfc2409_prime_1024

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 512 · prototype

```
BIGNUM * BN_get_rfc2409_prime_1024(BIGNUM * bn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860968"></a>

## BN_get_rfc3526_prime_1536

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 515 · prototype

```
BIGNUM * BN_get_rfc3526_prime_1536(BIGNUM * bn)
```

Комментарий исходника

```
Primes from RFC 3526
```

<a id="sym-1860969"></a>

## BN_get_rfc3526_prime_2048

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 516 · prototype

```
BIGNUM * BN_get_rfc3526_prime_2048(BIGNUM * bn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860970"></a>

## BN_get_rfc3526_prime_3072

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 517 · prototype

```
BIGNUM * BN_get_rfc3526_prime_3072(BIGNUM * bn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860971"></a>

## BN_get_rfc3526_prime_4096

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 518 · prototype

```
BIGNUM * BN_get_rfc3526_prime_4096(BIGNUM * bn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860972"></a>

## BN_get_rfc3526_prime_6144

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 519 · prototype

```
BIGNUM * BN_get_rfc3526_prime_6144(BIGNUM * bn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860973"></a>

## BN_get_rfc3526_prime_8192

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 520 · prototype

```
BIGNUM * BN_get_rfc3526_prime_8192(BIGNUM * bn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860974"></a>

## BN_bntest_rand

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bn.h, строка 533 · prototype

```
int BN_bntest_rand(BIGNUM * rnd,int bits,int top,int bottom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860975"></a>

## ERR_load_BN_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/bnerr.h, строка 21 · prototype

```
int ERR_load_BN_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860976"></a>

## BUF_MEM_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/buffer.h, строка 47 · prototype

```
BUF_MEM * BUF_MEM_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860977"></a>

## BUF_MEM_new_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/buffer.h, строка 48 · prototype

```
BUF_MEM * BUF_MEM_new_ex(unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860978"></a>

## BUF_MEM_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/buffer.h, строка 49 · prototype

```
void BUF_MEM_free(BUF_MEM * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860979"></a>

## BUF_MEM_grow

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/buffer.h, строка 50 · prototype

```
size_t BUF_MEM_grow(BUF_MEM * str,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860980"></a>

## BUF_MEM_grow_clean

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/buffer.h, строка 51 · prototype

```
size_t BUF_MEM_grow_clean(BUF_MEM * str,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860981"></a>

## BUF_reverse

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/buffer.h, строка 52 · prototype

```
void BUF_reverse(unsigned char * out,const unsigned char * in,size_t siz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860982"></a>

## ERR_load_BUF_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/buffererr.h, строка 21 · prototype

```
int ERR_load_BUF_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860983"></a>

## Camellia_set_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/camellia.h, строка 47 · prototype

```
int Camellia_set_key(const unsigned char * userKey,const int bits,CAMELLIA_KEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860984"></a>

## Camellia_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/camellia.h, строка 50 · prototype

```
void Camellia_encrypt(const unsigned char * in,unsigned char * out,const CAMELLIA_KEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860985"></a>

## Camellia_decrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/camellia.h, строка 52 · prototype

```
void Camellia_decrypt(const unsigned char * in,unsigned char * out,const CAMELLIA_KEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860986"></a>

## Camellia_ecb_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/camellia.h, строка 55 · prototype

```
void Camellia_ecb_encrypt(const unsigned char * in,unsigned char * out,const CAMELLIA_KEY * key,const int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860987"></a>

## Camellia_cbc_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/camellia.h, строка 57 · prototype

```
void Camellia_cbc_encrypt(const unsigned char * in,unsigned char * out,size_t length,const CAMELLIA_KEY * key,unsigned char * ivec,const int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860988"></a>

## Camellia_cfb128_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/camellia.h, строка 60 · prototype

```
void Camellia_cfb128_encrypt(const unsigned char * in,unsigned char * out,size_t length,const CAMELLIA_KEY * key,unsigned char * ivec,int * num,const int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860989"></a>

## Camellia_cfb1_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/camellia.h, строка 63 · prototype

```
void Camellia_cfb1_encrypt(const unsigned char * in,unsigned char * out,size_t length,const CAMELLIA_KEY * key,unsigned char * ivec,int * num,const int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860990"></a>

## Camellia_cfb8_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/camellia.h, строка 66 · prototype

```
void Camellia_cfb8_encrypt(const unsigned char * in,unsigned char * out,size_t length,const CAMELLIA_KEY * key,unsigned char * ivec,int * num,const int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860991"></a>

## Camellia_ofb128_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/camellia.h, строка 69 · prototype

```
void Camellia_ofb128_encrypt(const unsigned char * in,unsigned char * out,size_t length,const CAMELLIA_KEY * key,unsigned char * ivec,int * num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860992"></a>

## Camellia_ctr128_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/camellia.h, строка 72 · prototype

```
void Camellia_ctr128_encrypt(const unsigned char * in,unsigned char * out,size_t length,const CAMELLIA_KEY * key,unsigned char ivec[CAMELLIA_BLOCK_SIZE],unsigned char ecount_buf[CAMELLIA_BLOCK_SIZE],unsigned int * num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860993"></a>

## CAST_set_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cast.h, строка 33 · prototype

```
void CAST_set_key(CAST_KEY * key,int len,const unsigned char * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860994"></a>

## CAST_ecb_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cast.h, строка 34 · prototype

```
void CAST_ecb_encrypt(const unsigned char * in,unsigned char * out,const CAST_KEY * key,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860995"></a>

## CAST_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cast.h, строка 36 · prototype

```
void CAST_encrypt(CAST_LONG * data,const CAST_KEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860996"></a>

## CAST_decrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cast.h, строка 37 · prototype

```
void CAST_decrypt(CAST_LONG * data,const CAST_KEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860997"></a>

## CAST_cbc_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cast.h, строка 38 · prototype

```
void CAST_cbc_encrypt(const unsigned char * in,unsigned char * out,long length,const CAST_KEY * ks,unsigned char * iv,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860998"></a>

## CAST_cfb64_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cast.h, строка 41 · prototype

```
void CAST_cfb64_encrypt(const unsigned char * in,unsigned char * out,long length,const CAST_KEY * schedule,unsigned char * ivec,int * num,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1860999"></a>

## CAST_ofb64_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cast.h, строка 44 · prototype

```
void CAST_ofb64_encrypt(const unsigned char * in,unsigned char * out,long length,const CAST_KEY * schedule,unsigned char * ivec,int * num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861000"></a>

## CMAC_CTX_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cmac.h, строка 24 · prototype

```
CMAC_CTX * CMAC_CTX_new(void)
```

Реализация для этой записи пока не установлена.

