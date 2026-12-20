# Записи 1864001–1865000

[По модулям](README.md) · [Предыдущий том](symbols-1864.md) · [Следующий том](symbols-1866.md)

<a id="sym-1864001"></a>

## X509_add1_trust_object

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 584 · prototype

```
int X509_add1_trust_object(X509 * x,const ASN1_OBJECT * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864002"></a>

## X509_add1_reject_object

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 585 · prototype

```
int X509_add1_reject_object(X509 * x,const ASN1_OBJECT * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864003"></a>

## X509_trust_clear

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 586 · prototype

```
void X509_trust_clear(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864004"></a>

## X509_reject_clear

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 587 · prototype

```
void X509_reject_clear(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864005"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 589 · prototype

```
STACK_OF(ASN1_OBJECT)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864006"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 590 · prototype

```
STACK_OF(ASN1_OBJECT)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864007"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 593 · prototype

```
X509_REVOKED DECLARE_ASN1_FUNCTIONS(X509_CRL_INFO)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1864008"></a>

## X509_CRL_get0_by_serial

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 597 · prototype

```
int X509_CRL_get0_by_serial(X509_CRL * crl,X509_REVOKED ** ret,ASN1_INTEGER * serial)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864009"></a>

## X509_CRL_get0_by_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 599 · prototype

```
int X509_CRL_get0_by_cert(X509_CRL * crl,X509_REVOKED ** ret,X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864010"></a>

## X509_PKEY_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 601 · prototype

```
X509_PKEY * X509_PKEY_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864011"></a>

## X509_PKEY_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 602 · prototype

```
void X509_PKEY_free(X509_PKEY * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864012"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 605 · prototype

```
NETSCAPE_SPKI DECLARE_ASN1_FUNCTIONS(NETSCAPE_SPKAC)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1864013"></a>

## X509_INFO_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 609 · prototype

```
void X509_INFO_free(X509_INFO * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864014"></a>

## X509_NAME_oneline

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 610 · prototype

```
char * X509_NAME_oneline(const X509_NAME * a,char * buf,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864015"></a>

## ASN1_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 612 · prototype

```
int ASN1_verify(i2d_of_void * i2d,X509_ALGOR * algor1,ASN1_BIT_STRING * signature,char * data,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864016"></a>

## ASN1_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 615 · prototype

```
int ASN1_digest(i2d_of_void * i2d,const EVP_MD * type,char * data,unsigned char * md,unsigned int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864017"></a>

## ASN1_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 618 · prototype

```
int ASN1_sign(i2d_of_void * i2d,X509_ALGOR * algor1,X509_ALGOR * algor2,ASN1_BIT_STRING * signature,char * data,EVP_PKEY * pkey,const EVP_MD * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864018"></a>

## ASN1_item_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 622 · prototype

```
int ASN1_item_digest(const ASN1_ITEM * it,const EVP_MD * type,void * data,unsigned char * md,unsigned int * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864019"></a>

## ASN1_item_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 625 · prototype

```
int ASN1_item_verify(const ASN1_ITEM * it,X509_ALGOR * algor1,ASN1_BIT_STRING * signature,void * data,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864020"></a>

## ASN1_item_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 628 · prototype

```
int ASN1_item_sign(const ASN1_ITEM * it,X509_ALGOR * algor1,X509_ALGOR * algor2,ASN1_BIT_STRING * signature,void * data,EVP_PKEY * pkey,const EVP_MD * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864021"></a>

## ASN1_item_sign_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 631 · prototype

```
int ASN1_item_sign_ctx(const ASN1_ITEM * it,X509_ALGOR * algor1,X509_ALGOR * algor2,ASN1_BIT_STRING * signature,void * asn,EVP_MD_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864022"></a>

## X509_get_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 635 · prototype

```
long X509_get_version(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864023"></a>

## X509_set_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 636 · prototype

```
int X509_set_version(X509 * x,long version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864024"></a>

## X509_set_serialNumber

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 637 · prototype

```
int X509_set_serialNumber(X509 * x,ASN1_INTEGER * serial)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864025"></a>

## X509_get_serialNumber

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 638 · prototype

```
ASN1_INTEGER * X509_get_serialNumber(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864026"></a>

## X509_get0_serialNumber

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 639 · prototype

```
const ASN1_INTEGER * X509_get0_serialNumber(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864027"></a>

## X509_set_issuer_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 640 · prototype

```
int X509_set_issuer_name(X509 * x,X509_NAME * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864028"></a>

## X509_get_issuer_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 641 · prototype

```
X509_NAME * X509_get_issuer_name(const X509 * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864029"></a>

## X509_set_subject_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 642 · prototype

```
int X509_set_subject_name(X509 * x,X509_NAME * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864030"></a>

## X509_get_subject_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 643 · prototype

```
X509_NAME * X509_get_subject_name(const X509 * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864031"></a>

## X509_get0_notBefore

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 644 · prototype

```
const ASN1_TIME * X509_get0_notBefore(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864032"></a>

## X509_getm_notBefore

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 645 · prototype

```
ASN1_TIME * X509_getm_notBefore(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864033"></a>

## X509_set1_notBefore

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 646 · prototype

```
int X509_set1_notBefore(X509 * x,const ASN1_TIME * tm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864034"></a>

## X509_get0_notAfter

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 647 · prototype

```
const ASN1_TIME * X509_get0_notAfter(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864035"></a>

## X509_getm_notAfter

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 648 · prototype

```
ASN1_TIME * X509_getm_notAfter(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864036"></a>

## X509_set1_notAfter

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 649 · prototype

```
int X509_set1_notAfter(X509 * x,const ASN1_TIME * tm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864037"></a>

## X509_set_pubkey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 650 · prototype

```
int X509_set_pubkey(X509 * x,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864038"></a>

## X509_up_ref

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 651 · prototype

```
int X509_up_ref(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864039"></a>

## X509_get_signature_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 652 · prototype

```
int X509_get_signature_type(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864040"></a>

## X509_get_X509_PUBKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 666 · prototype

```
X509_PUBKEY * X509_get_X509_PUBKEY(const X509 * x)
```

Комментарий исходника

```
This one is only used so that a binary form can output, as in
i2d_X509_PUBKEY(X509_get_X509_PUBKEY(x), &buf)
```

<a id="sym-1864041"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 667 · prototype

```
const STACK_OF(X509_EXTENSION)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864042"></a>

## X509_get0_uids

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 668 · prototype

```
void X509_get0_uids(const X509 * x,const ASN1_BIT_STRING ** piuid,const ASN1_BIT_STRING ** psuid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864043"></a>

## X509_get0_tbs_sigalg

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 670 · prototype

```
const X509_ALGOR * X509_get0_tbs_sigalg(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864044"></a>

## X509_get0_pubkey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 672 · prototype

```
EVP_PKEY * X509_get0_pubkey(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864045"></a>

## X509_get_pubkey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 673 · prototype

```
EVP_PKEY * X509_get_pubkey(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864046"></a>

## X509_get0_pubkey_bitstr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 674 · prototype

```
ASN1_BIT_STRING * X509_get0_pubkey_bitstr(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864047"></a>

## X509_certificate_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 675 · prototype

```
int X509_certificate_type(const X509 * x,const EVP_PKEY * pubkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864048"></a>

## X509_REQ_get_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 677 · prototype

```
long X509_REQ_get_version(const X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864049"></a>

## X509_REQ_set_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 678 · prototype

```
int X509_REQ_set_version(X509_REQ * x,long version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864050"></a>

## X509_REQ_get_subject_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 679 · prototype

```
X509_NAME * X509_REQ_get_subject_name(const X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864051"></a>

## X509_REQ_set_subject_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 680 · prototype

```
int X509_REQ_set_subject_name(X509_REQ * req,X509_NAME * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864052"></a>

## X509_REQ_get0_signature

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 681 · prototype

```
void X509_REQ_get0_signature(const X509_REQ * req,const ASN1_BIT_STRING ** psig,const X509_ALGOR ** palg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864053"></a>

## X509_REQ_set0_signature

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 683 · prototype

```
void X509_REQ_set0_signature(X509_REQ * req,ASN1_BIT_STRING * psig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864054"></a>

## X509_REQ_set1_signature_algo

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 684 · prototype

```
int X509_REQ_set1_signature_algo(X509_REQ * req,X509_ALGOR * palg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864055"></a>

## X509_REQ_get_signature_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 685 · prototype

```
int X509_REQ_get_signature_nid(const X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864056"></a>

## i2d_re_X509_REQ_tbs

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 686 · prototype

```
int i2d_re_X509_REQ_tbs(X509_REQ * req,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864057"></a>

## X509_REQ_set_pubkey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 687 · prototype

```
int X509_REQ_set_pubkey(X509_REQ * x,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864058"></a>

## X509_REQ_get_pubkey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 688 · prototype

```
EVP_PKEY * X509_REQ_get_pubkey(X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864059"></a>

## X509_REQ_get0_pubkey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 689 · prototype

```
EVP_PKEY * X509_REQ_get0_pubkey(X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864060"></a>

## X509_REQ_get_X509_PUBKEY

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 690 · prototype

```
X509_PUBKEY * X509_REQ_get_X509_PUBKEY(X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864061"></a>

## X509_REQ_extension_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 691 · prototype

```
int X509_REQ_extension_nid(int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864062"></a>

## X509_REQ_get_extension_nids

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 692 · prototype

```
int * X509_REQ_get_extension_nids(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864063"></a>

## X509_REQ_set_extension_nids

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 693 · prototype

```
void X509_REQ_set_extension_nids(int * nids)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864064"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 694 · prototype

```
STACK_OF(X509_EXTENSION)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864065"></a>

## X509_REQ_add_extensions_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 695 · prototype

```
int X509_REQ_add_extensions_nid(X509_REQ * req,STACK_OF (X509_EXTENSION)* exts,int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864066"></a>

## X509_REQ_add_extensions

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 697 · prototype

```
int X509_REQ_add_extensions(X509_REQ * req,STACK_OF (X509_EXTENSION)* exts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864067"></a>

## X509_REQ_get_attr_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 698 · prototype

```
int X509_REQ_get_attr_count(const X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864068"></a>

## X509_REQ_get_attr_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 699 · prototype

```
int X509_REQ_get_attr_by_NID(const X509_REQ * req,int nid,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864069"></a>

## X509_REQ_get_attr_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 700 · prototype

```
int X509_REQ_get_attr_by_OBJ(const X509_REQ * req,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864070"></a>

## X509_REQ_get_attr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 702 · prototype

```
X509_ATTRIBUTE * X509_REQ_get_attr(const X509_REQ * req,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864071"></a>

## X509_REQ_delete_attr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 703 · prototype

```
X509_ATTRIBUTE * X509_REQ_delete_attr(X509_REQ * req,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864072"></a>

## X509_REQ_add1_attr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 704 · prototype

```
int X509_REQ_add1_attr(X509_REQ * req,X509_ATTRIBUTE * attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864073"></a>

## X509_REQ_add1_attr_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 705 · prototype

```
int X509_REQ_add1_attr_by_OBJ(X509_REQ * req,const ASN1_OBJECT * obj,int type,const unsigned char * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864074"></a>

## X509_REQ_add1_attr_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 708 · prototype

```
int X509_REQ_add1_attr_by_NID(X509_REQ * req,int nid,int type,const unsigned char * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864075"></a>

## X509_REQ_add1_attr_by_txt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 711 · prototype

```
int X509_REQ_add1_attr_by_txt(X509_REQ * req,const char * attrname,int type,const unsigned char * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864076"></a>

## X509_CRL_set_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 715 · prototype

```
int X509_CRL_set_version(X509_CRL * x,long version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864077"></a>

## X509_CRL_set_issuer_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 716 · prototype

```
int X509_CRL_set_issuer_name(X509_CRL * x,X509_NAME * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864078"></a>

## X509_CRL_set1_lastUpdate

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 717 · prototype

```
int X509_CRL_set1_lastUpdate(X509_CRL * x,const ASN1_TIME * tm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864079"></a>

## X509_CRL_set1_nextUpdate

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 718 · prototype

```
int X509_CRL_set1_nextUpdate(X509_CRL * x,const ASN1_TIME * tm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864080"></a>

## X509_CRL_sort

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 719 · prototype

```
int X509_CRL_sort(X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864081"></a>

## X509_CRL_up_ref

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 720 · prototype

```
int X509_CRL_up_ref(X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864082"></a>

## X509_CRL_get_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 727 · prototype

```
long X509_CRL_get_version(const X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864083"></a>

## X509_CRL_get0_lastUpdate

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 728 · prototype

```
const ASN1_TIME * X509_CRL_get0_lastUpdate(const X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864084"></a>

## X509_CRL_get0_nextUpdate

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 729 · prototype

```
const ASN1_TIME * X509_CRL_get0_nextUpdate(const X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864085"></a>

## DEPRECATEDIN_1_1_0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 731 · prototype

```
ASN1_TIME * X509_CRL_get_lastUpdate (X509_CRL * crl) DEPRECATEDIN_1_1_0(ASN1_TIME * X509_CRL_get_nextUpdate (X509_CRL * crl))
```

[Одноимённые определения макроса](macros.md#macro-461)

<a id="sym-1864086"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 733 · prototype

```
const STACK_OF(X509_EXTENSION)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864087"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 734 · prototype

```
STACK_OF(X509_REVOKED)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864088"></a>

## X509_CRL_get0_signature

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 735 · prototype

```
void X509_CRL_get0_signature(const X509_CRL * crl,const ASN1_BIT_STRING ** psig,const X509_ALGOR ** palg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864089"></a>

## X509_CRL_get_signature_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 737 · prototype

```
int X509_CRL_get_signature_nid(const X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864090"></a>

## i2d_re_X509_CRL_tbs

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 738 · prototype

```
int i2d_re_X509_CRL_tbs(X509_CRL * req,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864091"></a>

## X509_REVOKED_get0_serialNumber

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 740 · prototype

```
const ASN1_INTEGER * X509_REVOKED_get0_serialNumber(const X509_REVOKED * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864092"></a>

## X509_REVOKED_set_serialNumber

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 741 · prototype

```
int X509_REVOKED_set_serialNumber(X509_REVOKED * x,ASN1_INTEGER * serial)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864093"></a>

## X509_REVOKED_get0_revocationDate

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 742 · prototype

```
const ASN1_TIME * X509_REVOKED_get0_revocationDate(const X509_REVOKED * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864094"></a>

## X509_REVOKED_set_revocationDate

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 743 · prototype

```
int X509_REVOKED_set_revocationDate(X509_REVOKED * r,ASN1_TIME * tm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864095"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 744 · prototype

```
const STACK_OF(X509_EXTENSION)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864096"></a>

## X509_CRL_diff

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 747 · prototype

```
X509_CRL * X509_CRL_diff(X509_CRL * base,X509_CRL * newer,EVP_PKEY * skey,const EVP_MD * md,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864097"></a>

## X509_REQ_check_private_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 750 · prototype

```
int X509_REQ_check_private_key(X509_REQ * x509,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864098"></a>

## X509_check_private_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 752 · prototype

```
int X509_check_private_key(const X509 * x509,const EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864099"></a>

## X509_chain_check_suiteb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 753 · prototype

```
int X509_chain_check_suiteb(int * perror_depth,X509 * x,STACK_OF (X509)* chain,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864100"></a>

## X509_CRL_check_suiteb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 756 · prototype

```
int X509_CRL_check_suiteb(X509_CRL * crl,EVP_PKEY * pk,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864101"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 757 · prototype

```
STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864102"></a>

## X509_issuer_and_serial_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 759 · prototype

```
int X509_issuer_and_serial_cmp(const X509 * a,const X509 * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864103"></a>

## X509_issuer_and_serial_hash

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 760 · prototype

```
unsigned long X509_issuer_and_serial_hash(X509 * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864104"></a>

## X509_issuer_name_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 762 · prototype

```
int X509_issuer_name_cmp(const X509 * a,const X509 * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864105"></a>

## X509_issuer_name_hash

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 763 · prototype

```
unsigned long X509_issuer_name_hash(X509 * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864106"></a>

## X509_subject_name_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 765 · prototype

```
int X509_subject_name_cmp(const X509 * a,const X509 * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864107"></a>

## X509_subject_name_hash

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 766 · prototype

```
unsigned long X509_subject_name_hash(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864108"></a>

## X509_issuer_name_hash_old

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 769 · prototype

```
unsigned long X509_issuer_name_hash_old(X509 * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864109"></a>

## X509_subject_name_hash_old

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 770 · prototype

```
unsigned long X509_subject_name_hash_old(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864110"></a>

## X509_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 773 · prototype

```
int X509_cmp(const X509 * a,const X509 * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864111"></a>

## X509_NAME_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 774 · prototype

```
int X509_NAME_cmp(const X509_NAME * a,const X509_NAME * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864112"></a>

## X509_NAME_hash

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 775 · prototype

```
unsigned long X509_NAME_hash(X509_NAME * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864113"></a>

## X509_NAME_hash_old

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 776 · prototype

```
unsigned long X509_NAME_hash_old(X509_NAME * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864114"></a>

## X509_CRL_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 778 · prototype

```
int X509_CRL_cmp(const X509_CRL * a,const X509_CRL * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864115"></a>

## X509_CRL_match

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 779 · prototype

```
int X509_CRL_match(const X509_CRL * a,const X509_CRL * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864116"></a>

## X509_aux_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 780 · prototype

```
int X509_aux_print(BIO * out,X509 * x,int indent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864117"></a>

## X509_print_ex_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 782 · prototype

```
int X509_print_ex_fp(FILE * bp,X509 * x,unsigned long nmflag,unsigned long cflag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864118"></a>

## X509_print_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 784 · prototype

```
int X509_print_fp(FILE * bp,X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864119"></a>

## X509_CRL_print_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 785 · prototype

```
int X509_CRL_print_fp(FILE * bp,X509_CRL * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864120"></a>

## X509_REQ_print_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 786 · prototype

```
int X509_REQ_print_fp(FILE * bp,X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864121"></a>

## X509_NAME_print_ex_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 787 · prototype

```
int X509_NAME_print_ex_fp(FILE * fp,const X509_NAME * nm,int indent,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864122"></a>

## X509_NAME_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 791 · prototype

```
int X509_NAME_print(BIO * bp,const X509_NAME * name,int obase)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864123"></a>

## X509_NAME_print_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 792 · prototype

```
int X509_NAME_print_ex(BIO * out,const X509_NAME * nm,int indent,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864124"></a>

## X509_print_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 794 · prototype

```
int X509_print_ex(BIO * bp,X509 * x,unsigned long nmflag,unsigned long cflag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864125"></a>

## X509_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 796 · prototype

```
int X509_print(BIO * bp,X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864126"></a>

## X509_ocspid_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 797 · prototype

```
int X509_ocspid_print(BIO * bp,X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864127"></a>

## X509_CRL_print_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 798 · prototype

```
int X509_CRL_print_ex(BIO * out,X509_CRL * x,unsigned long nmflag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864128"></a>

## X509_CRL_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 799 · prototype

```
int X509_CRL_print(BIO * bp,X509_CRL * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864129"></a>

## X509_REQ_print_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 800 · prototype

```
int X509_REQ_print_ex(BIO * bp,X509_REQ * x,unsigned long nmflag,unsigned long cflag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864130"></a>

## X509_REQ_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 802 · prototype

```
int X509_REQ_print(BIO * bp,X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864131"></a>

## X509_NAME_entry_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 804 · prototype

```
int X509_NAME_entry_count(const X509_NAME * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864132"></a>

## X509_NAME_get_text_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 805 · prototype

```
int X509_NAME_get_text_by_NID(X509_NAME * name,int nid,char * buf,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864133"></a>

## X509_NAME_get_text_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 806 · prototype

```
int X509_NAME_get_text_by_OBJ(X509_NAME * name,const ASN1_OBJECT * obj,char * buf,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864134"></a>

## X509_NAME_get_index_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 813 · prototype

```
int X509_NAME_get_index_by_NID(X509_NAME * name,int nid,int lastpos)
```

Комментарий исходника

```
NOTE: you should be passing -1, not 0 as lastpos. The functions that use
lastpos, search after that position on.
```

<a id="sym-1864135"></a>

## X509_NAME_get_index_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 814 · prototype

```
int X509_NAME_get_index_by_OBJ(X509_NAME * name,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864136"></a>

## X509_NAME_get_entry

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 816 · prototype

```
X509_NAME_ENTRY * X509_NAME_get_entry(const X509_NAME * name,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864137"></a>

## X509_NAME_delete_entry

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 817 · prototype

```
X509_NAME_ENTRY * X509_NAME_delete_entry(X509_NAME * name,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864138"></a>

## X509_NAME_add_entry

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 818 · prototype

```
int X509_NAME_add_entry(X509_NAME * name,const X509_NAME_ENTRY * ne,int loc,int set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864139"></a>

## X509_NAME_add_entry_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 820 · prototype

```
int X509_NAME_add_entry_by_OBJ(X509_NAME * name,const ASN1_OBJECT * obj,int type,const unsigned char * bytes,int len,int loc,int set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864140"></a>

## X509_NAME_add_entry_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 823 · prototype

```
int X509_NAME_add_entry_by_NID(X509_NAME * name,int nid,int type,const unsigned char * bytes,int len,int loc,int set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864141"></a>

## X509_NAME_ENTRY_create_by_txt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 826 · prototype

```
X509_NAME_ENTRY * X509_NAME_ENTRY_create_by_txt(X509_NAME_ENTRY ** ne,const char * field,int type,const unsigned char * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864142"></a>

## X509_NAME_ENTRY_create_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 830 · prototype

```
X509_NAME_ENTRY * X509_NAME_ENTRY_create_by_NID(X509_NAME_ENTRY ** ne,int nid,int type,const unsigned char * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864143"></a>

## X509_NAME_add_entry_by_txt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 834 · prototype

```
int X509_NAME_add_entry_by_txt(X509_NAME * name,const char * field,int type,const unsigned char * bytes,int len,int loc,int set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864144"></a>

## X509_NAME_ENTRY_create_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 837 · prototype

```
X509_NAME_ENTRY * X509_NAME_ENTRY_create_by_OBJ(X509_NAME_ENTRY ** ne,const ASN1_OBJECT * obj,int type,const unsigned char * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864145"></a>

## X509_NAME_ENTRY_set_object

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 841 · prototype

```
int X509_NAME_ENTRY_set_object(X509_NAME_ENTRY * ne,const ASN1_OBJECT * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864146"></a>

## X509_NAME_ENTRY_set_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 842 · prototype

```
int X509_NAME_ENTRY_set_data(X509_NAME_ENTRY * ne,int type,const unsigned char * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864147"></a>

## X509_NAME_ENTRY_get_object

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 844 · prototype

```
ASN1_OBJECT * X509_NAME_ENTRY_get_object(const X509_NAME_ENTRY * ne)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864148"></a>

## X509_NAME_ENTRY_get_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 845 · prototype

```
ASN1_STRING * X509_NAME_ENTRY_get_data(const X509_NAME_ENTRY * ne)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864149"></a>

## X509_NAME_ENTRY_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 846 · prototype

```
int X509_NAME_ENTRY_set(const X509_NAME_ENTRY * ne)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864150"></a>

## X509_NAME_get0_der

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 848 · prototype

```
int X509_NAME_get0_der(X509_NAME * nm,const unsigned char ** pder,size_t * pderlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864151"></a>

## X509v3_get_ext_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 851 · prototype

```
int X509v3_get_ext_count(const STACK_OF (X509_EXTENSION)* x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864152"></a>

## X509v3_get_ext_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 852 · prototype

```
int X509v3_get_ext_by_NID(const STACK_OF (X509_EXTENSION)* x,int nid,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864153"></a>

## X509v3_get_ext_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 854 · prototype

```
int X509v3_get_ext_by_OBJ(const STACK_OF (X509_EXTENSION)* x,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864154"></a>

## X509v3_get_ext_by_critical

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 856 · prototype

```
int X509v3_get_ext_by_critical(const STACK_OF (X509_EXTENSION)* x,int crit,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864155"></a>

## X509v3_get_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 858 · prototype

```
X509_EXTENSION * X509v3_get_ext(const STACK_OF (X509_EXTENSION)* x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864156"></a>

## X509v3_delete_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 859 · prototype

```
X509_EXTENSION * X509v3_delete_ext(STACK_OF (X509_EXTENSION)* x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864157"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 860 · prototype

```
STACK_OF(X509_EXTENSION)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864158"></a>

## X509_get_ext_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 863 · prototype

```
int X509_get_ext_count(const X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864159"></a>

## X509_get_ext_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 864 · prototype

```
int X509_get_ext_by_NID(const X509 * x,int nid,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864160"></a>

## X509_get_ext_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 865 · prototype

```
int X509_get_ext_by_OBJ(const X509 * x,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864161"></a>

## X509_get_ext_by_critical

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 866 · prototype

```
int X509_get_ext_by_critical(const X509 * x,int crit,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864162"></a>

## X509_get_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 867 · prototype

```
X509_EXTENSION * X509_get_ext(const X509 * x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864163"></a>

## X509_delete_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 868 · prototype

```
X509_EXTENSION * X509_delete_ext(X509 * x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864164"></a>

## X509_add_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 869 · prototype

```
int X509_add_ext(X509 * x,X509_EXTENSION * ex,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864165"></a>

## X509_get_ext_d2i

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 870 · prototype

```
void * X509_get_ext_d2i(const X509 * x,int nid,int * crit,int * idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864166"></a>

## X509_add1_ext_i2d

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 871 · prototype

```
int X509_add1_ext_i2d(X509 * x,int nid,void * value,int crit,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864167"></a>

## X509_CRL_get_ext_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 874 · prototype

```
int X509_CRL_get_ext_count(const X509_CRL * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864168"></a>

## X509_CRL_get_ext_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 875 · prototype

```
int X509_CRL_get_ext_by_NID(const X509_CRL * x,int nid,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864169"></a>

## X509_CRL_get_ext_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 876 · prototype

```
int X509_CRL_get_ext_by_OBJ(const X509_CRL * x,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864170"></a>

## X509_CRL_get_ext_by_critical

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 878 · prototype

```
int X509_CRL_get_ext_by_critical(const X509_CRL * x,int crit,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864171"></a>

## X509_CRL_get_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 879 · prototype

```
X509_EXTENSION * X509_CRL_get_ext(const X509_CRL * x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864172"></a>

## X509_CRL_delete_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 880 · prototype

```
X509_EXTENSION * X509_CRL_delete_ext(X509_CRL * x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864173"></a>

## X509_CRL_add_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 881 · prototype

```
int X509_CRL_add_ext(X509_CRL * x,X509_EXTENSION * ex,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864174"></a>

## X509_CRL_get_ext_d2i

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 882 · prototype

```
void * X509_CRL_get_ext_d2i(const X509_CRL * x,int nid,int * crit,int * idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864175"></a>

## X509_CRL_add1_ext_i2d

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 883 · prototype

```
int X509_CRL_add1_ext_i2d(X509_CRL * x,int nid,void * value,int crit,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864176"></a>

## X509_REVOKED_get_ext_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 886 · prototype

```
int X509_REVOKED_get_ext_count(const X509_REVOKED * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864177"></a>

## X509_REVOKED_get_ext_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 887 · prototype

```
int X509_REVOKED_get_ext_by_NID(const X509_REVOKED * x,int nid,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864178"></a>

## X509_REVOKED_get_ext_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 888 · prototype

```
int X509_REVOKED_get_ext_by_OBJ(const X509_REVOKED * x,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864179"></a>

## X509_REVOKED_get_ext_by_critical

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 890 · prototype

```
int X509_REVOKED_get_ext_by_critical(const X509_REVOKED * x,int crit,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864180"></a>

## X509_REVOKED_get_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 892 · prototype

```
X509_EXTENSION * X509_REVOKED_get_ext(const X509_REVOKED * x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864181"></a>

## X509_REVOKED_delete_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 893 · prototype

```
X509_EXTENSION * X509_REVOKED_delete_ext(X509_REVOKED * x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864182"></a>

## X509_REVOKED_add_ext

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 894 · prototype

```
int X509_REVOKED_add_ext(X509_REVOKED * x,X509_EXTENSION * ex,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864183"></a>

## X509_REVOKED_get_ext_d2i

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 895 · prototype

```
void * X509_REVOKED_get_ext_d2i(const X509_REVOKED * x,int nid,int * crit,int * idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864184"></a>

## X509_REVOKED_add1_ext_i2d

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 897 · prototype

```
int X509_REVOKED_add1_ext_i2d(X509_REVOKED * x,int nid,void * value,int crit,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864185"></a>

## X509_EXTENSION_create_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 900 · prototype

```
X509_EXTENSION * X509_EXTENSION_create_by_NID(X509_EXTENSION ** ex,int nid,int crit,ASN1_OCTET_STRING * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864186"></a>

## X509_EXTENSION_create_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 903 · prototype

```
X509_EXTENSION * X509_EXTENSION_create_by_OBJ(X509_EXTENSION ** ex,const ASN1_OBJECT * obj,int crit,ASN1_OCTET_STRING * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864187"></a>

## X509_EXTENSION_set_object

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 906 · prototype

```
int X509_EXTENSION_set_object(X509_EXTENSION * ex,const ASN1_OBJECT * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864188"></a>

## X509_EXTENSION_set_critical

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 907 · prototype

```
int X509_EXTENSION_set_critical(X509_EXTENSION * ex,int crit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864189"></a>

## X509_EXTENSION_set_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 908 · prototype

```
int X509_EXTENSION_set_data(X509_EXTENSION * ex,ASN1_OCTET_STRING * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864190"></a>

## X509_EXTENSION_get_object

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 909 · prototype

```
ASN1_OBJECT * X509_EXTENSION_get_object(X509_EXTENSION * ex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864191"></a>

## X509_EXTENSION_get_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 910 · prototype

```
ASN1_OCTET_STRING * X509_EXTENSION_get_data(X509_EXTENSION * ne)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864192"></a>

## X509_EXTENSION_get_critical

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 911 · prototype

```
int X509_EXTENSION_get_critical(const X509_EXTENSION * ex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864193"></a>

## X509at_get_attr_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 913 · prototype

```
int X509at_get_attr_count(const STACK_OF (X509_ATTRIBUTE)* x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864194"></a>

## X509at_get_attr_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 914 · prototype

```
int X509at_get_attr_by_NID(const STACK_OF (X509_ATTRIBUTE)* x,int nid,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864195"></a>

## X509at_get_attr_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 916 · prototype

```
int X509at_get_attr_by_OBJ(const STACK_OF (X509_ATTRIBUTE)* sk,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864196"></a>

## X509at_get_attr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 918 · prototype

```
X509_ATTRIBUTE * X509at_get_attr(const STACK_OF (X509_ATTRIBUTE)* x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864197"></a>

## X509at_delete_attr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 919 · prototype

```
X509_ATTRIBUTE * X509at_delete_attr(STACK_OF (X509_ATTRIBUTE)* x,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864198"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 920 · prototype

```
STACK_OF(X509_ATTRIBUTE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864199"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 922 · prototype

```
STACK_OF(X509_ATTRIBUTE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864200"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 927 · prototype

```
STACK_OF(X509_ATTRIBUTE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864201"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 931 · prototype

```
STACK_OF(X509_ATTRIBUTE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864202"></a>

## X509at_get0_data_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 936 · prototype

```
void * X509at_get0_data_by_OBJ(const STACK_OF (X509_ATTRIBUTE)* x,const ASN1_OBJECT * obj,int lastpos,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864203"></a>

## X509_ATTRIBUTE_create_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 938 · prototype

```
X509_ATTRIBUTE * X509_ATTRIBUTE_create_by_NID(X509_ATTRIBUTE ** attr,int nid,int atrtype,const void * data,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864204"></a>

## X509_ATTRIBUTE_create_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 941 · prototype

```
X509_ATTRIBUTE * X509_ATTRIBUTE_create_by_OBJ(X509_ATTRIBUTE ** attr,const ASN1_OBJECT * obj,int atrtype,const void * data,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864205"></a>

## X509_ATTRIBUTE_create_by_txt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 945 · prototype

```
X509_ATTRIBUTE * X509_ATTRIBUTE_create_by_txt(X509_ATTRIBUTE ** attr,const char * atrname,int type,const unsigned char * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864206"></a>

## X509_ATTRIBUTE_set1_object

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 949 · prototype

```
int X509_ATTRIBUTE_set1_object(X509_ATTRIBUTE * attr,const ASN1_OBJECT * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864207"></a>

## X509_ATTRIBUTE_set1_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 950 · prototype

```
int X509_ATTRIBUTE_set1_data(X509_ATTRIBUTE * attr,int attrtype,const void * data,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864208"></a>

## X509_ATTRIBUTE_get0_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 952 · prototype

```
void * X509_ATTRIBUTE_get0_data(X509_ATTRIBUTE * attr,int idx,int atrtype,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864209"></a>

## X509_ATTRIBUTE_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 954 · prototype

```
int X509_ATTRIBUTE_count(const X509_ATTRIBUTE * attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864210"></a>

## X509_ATTRIBUTE_get0_object

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 955 · prototype

```
ASN1_OBJECT * X509_ATTRIBUTE_get0_object(X509_ATTRIBUTE * attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864211"></a>

## X509_ATTRIBUTE_get0_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 956 · prototype

```
ASN1_TYPE * X509_ATTRIBUTE_get0_type(X509_ATTRIBUTE * attr,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864212"></a>

## EVP_PKEY_get_attr_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 958 · prototype

```
int EVP_PKEY_get_attr_count(const EVP_PKEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864213"></a>

## EVP_PKEY_get_attr_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 959 · prototype

```
int EVP_PKEY_get_attr_by_NID(const EVP_PKEY * key,int nid,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864214"></a>

## EVP_PKEY_get_attr_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 960 · prototype

```
int EVP_PKEY_get_attr_by_OBJ(const EVP_PKEY * key,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864215"></a>

## EVP_PKEY_get_attr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 962 · prototype

```
X509_ATTRIBUTE * EVP_PKEY_get_attr(const EVP_PKEY * key,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864216"></a>

## EVP_PKEY_delete_attr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 963 · prototype

```
X509_ATTRIBUTE * EVP_PKEY_delete_attr(EVP_PKEY * key,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864217"></a>

## EVP_PKEY_add1_attr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 964 · prototype

```
int EVP_PKEY_add1_attr(EVP_PKEY * key,X509_ATTRIBUTE * attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864218"></a>

## EVP_PKEY_add1_attr_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 965 · prototype

```
int EVP_PKEY_add1_attr_by_OBJ(EVP_PKEY * key,const ASN1_OBJECT * obj,int type,const unsigned char * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864219"></a>

## EVP_PKEY_add1_attr_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 968 · prototype

```
int EVP_PKEY_add1_attr_by_NID(EVP_PKEY * key,int nid,int type,const unsigned char * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864220"></a>

## EVP_PKEY_add1_attr_by_txt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 971 · prototype

```
int EVP_PKEY_add1_attr_by_txt(EVP_PKEY * key,const char * attrname,int type,const unsigned char * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864221"></a>

## X509_verify_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 975 · prototype

```
int X509_verify_cert(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864222"></a>

## X509_find_by_issuer_and_serial

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 978 · prototype

```
X509 * X509_find_by_issuer_and_serial(STACK_OF (X509)* sk,X509_NAME * name,ASN1_INTEGER * serial)
```

Комментарий исходника

```
lookup a cert from a X509 STACK
```

<a id="sym-1864223"></a>

## X509_find_by_subject

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 980 · prototype

```
X509 * X509_find_by_subject(STACK_OF (X509)* sk,X509_NAME * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864224"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 983 · prototype

```
PBEPARAM DECLARE_ASN1_FUNCTIONS(PBE2PARAM)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1864225"></a>

## PKCS5_pbe_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 992 · prototype

```
X509_ALGOR * PKCS5_pbe_set(int alg,int iter,const unsigned char * salt,int saltlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864226"></a>

## PKCS5_pbe2_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 994 · prototype

```
X509_ALGOR * PKCS5_pbe2_set(const EVP_CIPHER * cipher,int iter,unsigned char * salt,int saltlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864227"></a>

## PKCS5_pbe2_set_iv

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 996 · prototype

```
X509_ALGOR * PKCS5_pbe2_set_iv(const EVP_CIPHER * cipher,int iter,unsigned char * salt,int saltlen,unsigned char * aiv,int prf_nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864228"></a>

## PKCS5_pbe2_set_scrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 1001 · prototype

```
X509_ALGOR * PKCS5_pbe2_set_scrypt(const EVP_CIPHER * cipher,const unsigned char * salt,int saltlen,unsigned char * aiv,uint64_t N,uint64_t r,uint64_t p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864229"></a>

## PKCS5_pbkdf2_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 1007 · prototype

```
X509_ALGOR * PKCS5_pbkdf2_set(int iter,unsigned char * salt,int saltlen,int prf_nid,int keylen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864230"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 1012 · prototype

```
DECLARE_ASN1_FUNCTIONS(PKCS8_PRIV_KEY_INFO)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1864231"></a>

## EVP_PKEY2PKCS8

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 1015 · prototype

```
PKCS8_PRIV_KEY_INFO * EVP_PKEY2PKCS8(EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864232"></a>

## PKCS8_pkey_set0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 1017 · prototype

```
int PKCS8_pkey_set0(PKCS8_PRIV_KEY_INFO * priv,ASN1_OBJECT * aobj,int version,int ptype,void * pval,unsigned char * penc,int penclen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864233"></a>

## PKCS8_pkey_get0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 1020 · prototype

```
int PKCS8_pkey_get0(const ASN1_OBJECT ** ppkalg,const unsigned char ** pk,int * ppklen,const X509_ALGOR ** pa,const PKCS8_PRIV_KEY_INFO * p8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864234"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 1024 · prototype

```
const STACK_OF(X509_ATTRIBUTE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864235"></a>

## PKCS8_pkey_add1_attr_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 1026 · prototype

```
int PKCS8_pkey_add1_attr_by_NID(PKCS8_PRIV_KEY_INFO * p8,int nid,int type,const unsigned char * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864236"></a>

## X509_PUBKEY_set0_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 1029 · prototype

```
int X509_PUBKEY_set0_param(X509_PUBKEY * pub,ASN1_OBJECT * aobj,int ptype,void * pval,unsigned char * penc,int penclen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864237"></a>

## X509_PUBKEY_get0_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 1032 · prototype

```
int X509_PUBKEY_get0_param(ASN1_OBJECT ** ppkalg,const unsigned char ** pk,int * ppklen,X509_ALGOR ** pa,X509_PUBKEY * pub)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864238"></a>

## X509_check_trust

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 1036 · prototype

```
int X509_check_trust(X509 * x,int id,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864239"></a>

## X509_TRUST_get_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 1037 · prototype

```
int X509_TRUST_get_count(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864240"></a>

## X509_TRUST_get0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 1038 · prototype

```
X509_TRUST * X509_TRUST_get0(int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864241"></a>

## X509_TRUST_get_by_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 1039 · prototype

```
int X509_TRUST_get_by_id(int id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864242"></a>

## X509_TRUST_add

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 1040 · prototype

```
int X509_TRUST_add(int id,int flags,int (* ck)(X509_TRUST *,X509 *,int),const char * name,int arg1,void * arg2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864243"></a>

## X509_TRUST_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 1042 · prototype

```
void X509_TRUST_cleanup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864244"></a>

## X509_TRUST_get_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 1043 · prototype

```
int X509_TRUST_get_flags(const X509_TRUST * xp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864245"></a>

## X509_TRUST_get0_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 1044 · prototype

```
char * X509_TRUST_get0_name(const X509_TRUST * xp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864246"></a>

## X509_TRUST_get_trust

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509.h, строка 1045 · prototype

```
int X509_TRUST_get_trust(const X509_TRUST * xp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864247"></a>

## DEFINE_STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 58 · prototype

```
X509_LOOKUP DEFINE_STACK_OF(X509_OBJECT)
```

[Одноимённые определения макроса](macros.md#macro-449)

<a id="sym-1864248"></a>

## X509_STORE_CTX_set_depth

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 83 · prototype

```
void X509_STORE_CTX_set_depth(X509_STORE_CTX * ctx,int depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864249"></a>

## X509_OBJECT_idx_by_subject

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 256 · prototype

```
int X509_OBJECT_idx_by_subject(STACK_OF (X509_OBJECT)* h,X509_LOOKUP_TYPE type,X509_NAME * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864250"></a>

## X509_OBJECT_retrieve_by_subject

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 258 · prototype

```
X509_OBJECT * X509_OBJECT_retrieve_by_subject(STACK_OF (X509_OBJECT)* h,X509_LOOKUP_TYPE type,X509_NAME * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864251"></a>

## X509_OBJECT_retrieve_match

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 261 · prototype

```
X509_OBJECT * X509_OBJECT_retrieve_match(STACK_OF (X509_OBJECT)* h,X509_OBJECT * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864252"></a>

## X509_OBJECT_up_ref_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 263 · prototype

```
int X509_OBJECT_up_ref_count(X509_OBJECT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864253"></a>

## X509_OBJECT_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 264 · prototype

```
X509_OBJECT * X509_OBJECT_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864254"></a>

## X509_OBJECT_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 265 · prototype

```
void X509_OBJECT_free(X509_OBJECT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864255"></a>

## X509_OBJECT_get_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 266 · prototype

```
X509_LOOKUP_TYPE X509_OBJECT_get_type(const X509_OBJECT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864256"></a>

## X509_OBJECT_get0_X509

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 267 · prototype

```
X509 * X509_OBJECT_get0_X509(const X509_OBJECT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864257"></a>

## X509_OBJECT_set1_X509

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 268 · prototype

```
int X509_OBJECT_set1_X509(X509_OBJECT * a,X509 * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864258"></a>

## X509_OBJECT_get0_X509_CRL

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 269 · prototype

```
X509_CRL * X509_OBJECT_get0_X509_CRL(X509_OBJECT * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864259"></a>

## X509_OBJECT_set1_X509_CRL

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 270 · prototype

```
int X509_OBJECT_set1_X509_CRL(X509_OBJECT * a,X509_CRL * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864260"></a>

## X509_STORE_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 271 · prototype

```
X509_STORE * X509_STORE_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864261"></a>

## X509_STORE_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 272 · prototype

```
void X509_STORE_free(X509_STORE * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864262"></a>

## X509_STORE_lock

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 273 · prototype

```
int X509_STORE_lock(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864263"></a>

## X509_STORE_unlock

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 274 · prototype

```
int X509_STORE_unlock(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864264"></a>

## X509_STORE_up_ref

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 275 · prototype

```
int X509_STORE_up_ref(X509_STORE * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864265"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 276 · prototype

```
STACK_OF(X509_OBJECT)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864266"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 278 · prototype

```
STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864267"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 279 · prototype

```
STACK_OF(X509_CRL)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864268"></a>

## X509_STORE_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 280 · prototype

```
int X509_STORE_set_flags(X509_STORE * ctx,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864269"></a>

## X509_STORE_set_purpose

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 281 · prototype

```
int X509_STORE_set_purpose(X509_STORE * ctx,int purpose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864270"></a>

## X509_STORE_set_trust

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 282 · prototype

```
int X509_STORE_set_trust(X509_STORE * ctx,int trust)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864271"></a>

## X509_STORE_set1_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 283 · prototype

```
int X509_STORE_set1_param(X509_STORE * ctx,X509_VERIFY_PARAM * pm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864272"></a>

## X509_STORE_get0_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 284 · prototype

```
X509_VERIFY_PARAM * X509_STORE_get0_param(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864273"></a>

## X509_STORE_set_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 286 · prototype

```
void X509_STORE_set_verify(X509_STORE * ctx,X509_STORE_CTX_verify_fn verify)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864274"></a>

## X509_STORE_CTX_set_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 289 · prototype

```
void X509_STORE_CTX_set_verify(X509_STORE_CTX * ctx,X509_STORE_CTX_verify_fn verify)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864275"></a>

## X509_STORE_get_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 291 · prototype

```
X509_STORE_CTX_verify_fn X509_STORE_get_verify(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864276"></a>

## X509_STORE_set_verify_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 292 · prototype

```
void X509_STORE_set_verify_cb(X509_STORE * ctx,X509_STORE_CTX_verify_cb verify_cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864277"></a>

## X509_STORE_get_verify_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 296 · prototype

```
X509_STORE_CTX_verify_cb X509_STORE_get_verify_cb(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864278"></a>

## X509_STORE_set_get_issuer

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 297 · prototype

```
void X509_STORE_set_get_issuer(X509_STORE * ctx,X509_STORE_CTX_get_issuer_fn get_issuer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864279"></a>

## X509_STORE_get_get_issuer

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 299 · prototype

```
X509_STORE_CTX_get_issuer_fn X509_STORE_get_get_issuer(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864280"></a>

## X509_STORE_set_check_issued

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 300 · prototype

```
void X509_STORE_set_check_issued(X509_STORE * ctx,X509_STORE_CTX_check_issued_fn check_issued)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864281"></a>

## X509_STORE_get_check_issued

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 302 · prototype

```
X509_STORE_CTX_check_issued_fn X509_STORE_get_check_issued(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864282"></a>

## X509_STORE_set_check_revocation

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 303 · prototype

```
void X509_STORE_set_check_revocation(X509_STORE * ctx,X509_STORE_CTX_check_revocation_fn check_revocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864283"></a>

## X509_STORE_get_check_revocation

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 305 · prototype

```
X509_STORE_CTX_check_revocation_fn X509_STORE_get_check_revocation(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864284"></a>

## X509_STORE_set_get_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 306 · prototype

```
void X509_STORE_set_get_crl(X509_STORE * ctx,X509_STORE_CTX_get_crl_fn get_crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864285"></a>

## X509_STORE_get_get_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 308 · prototype

```
X509_STORE_CTX_get_crl_fn X509_STORE_get_get_crl(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864286"></a>

## X509_STORE_set_check_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 309 · prototype

```
void X509_STORE_set_check_crl(X509_STORE * ctx,X509_STORE_CTX_check_crl_fn check_crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864287"></a>

## X509_STORE_get_check_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 311 · prototype

```
X509_STORE_CTX_check_crl_fn X509_STORE_get_check_crl(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864288"></a>

## X509_STORE_set_cert_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 312 · prototype

```
void X509_STORE_set_cert_crl(X509_STORE * ctx,X509_STORE_CTX_cert_crl_fn cert_crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864289"></a>

## X509_STORE_get_cert_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 314 · prototype

```
X509_STORE_CTX_cert_crl_fn X509_STORE_get_cert_crl(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864290"></a>

## X509_STORE_set_check_policy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 315 · prototype

```
void X509_STORE_set_check_policy(X509_STORE * ctx,X509_STORE_CTX_check_policy_fn check_policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864291"></a>

## X509_STORE_get_check_policy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 317 · prototype

```
X509_STORE_CTX_check_policy_fn X509_STORE_get_check_policy(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864292"></a>

## X509_STORE_set_lookup_certs

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 318 · prototype

```
void X509_STORE_set_lookup_certs(X509_STORE * ctx,X509_STORE_CTX_lookup_certs_fn lookup_certs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864293"></a>

## X509_STORE_get_lookup_certs

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 320 · prototype

```
X509_STORE_CTX_lookup_certs_fn X509_STORE_get_lookup_certs(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864294"></a>

## X509_STORE_set_lookup_crls

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 321 · prototype

```
void X509_STORE_set_lookup_crls(X509_STORE * ctx,X509_STORE_CTX_lookup_crls_fn lookup_crls)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864295"></a>

## X509_STORE_get_lookup_crls

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 325 · prototype

```
X509_STORE_CTX_lookup_crls_fn X509_STORE_get_lookup_crls(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864296"></a>

## X509_STORE_set_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 326 · prototype

```
void X509_STORE_set_cleanup(X509_STORE * ctx,X509_STORE_CTX_cleanup_fn cleanup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864297"></a>

## X509_STORE_get_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 328 · prototype

```
X509_STORE_CTX_cleanup_fn X509_STORE_get_cleanup(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864298"></a>

## X509_STORE_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 332 · prototype

```
int X509_STORE_set_ex_data(X509_STORE * ctx,int idx,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864299"></a>

## X509_STORE_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 333 · prototype

```
void * X509_STORE_get_ex_data(X509_STORE * ctx,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864300"></a>

## X509_STORE_CTX_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 335 · prototype

```
X509_STORE_CTX * X509_STORE_CTX_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864301"></a>

## X509_STORE_CTX_get1_issuer

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 337 · prototype

```
int X509_STORE_CTX_get1_issuer(X509 ** issuer,X509_STORE_CTX * ctx,X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864302"></a>

## X509_STORE_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 339 · prototype

```
void X509_STORE_CTX_free(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864303"></a>

## X509_STORE_CTX_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 340 · prototype

```
int X509_STORE_CTX_init(X509_STORE_CTX * ctx,X509_STORE * store,X509 * x509,STACK_OF (X509)* chain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864304"></a>

## X509_STORE_CTX_set0_trusted_stack

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 342 · prototype

```
void X509_STORE_CTX_set0_trusted_stack(X509_STORE_CTX * ctx,STACK_OF (X509)* sk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864305"></a>

## X509_STORE_CTX_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 343 · prototype

```
void X509_STORE_CTX_cleanup(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864306"></a>

## X509_STORE_CTX_get0_store

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 345 · prototype

```
X509_STORE * X509_STORE_CTX_get0_store(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864307"></a>

## X509_STORE_CTX_get0_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 346 · prototype

```
X509 * X509_STORE_CTX_get0_cert(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864308"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 347 · prototype

```
STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864309"></a>

## X509_STORE_CTX_set0_untrusted

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 348 · prototype

```
void X509_STORE_CTX_set0_untrusted(X509_STORE_CTX * ctx,STACK_OF (X509)* sk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864310"></a>

## X509_STORE_CTX_set_verify_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 349 · prototype

```
void X509_STORE_CTX_set_verify_cb(X509_STORE_CTX * ctx,X509_STORE_CTX_verify_cb verify)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864311"></a>

## X509_STORE_CTX_get_verify_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 351 · prototype

```
X509_STORE_CTX_verify_cb X509_STORE_CTX_get_verify_cb(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864312"></a>

## X509_STORE_CTX_get_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 352 · prototype

```
X509_STORE_CTX_verify_fn X509_STORE_CTX_get_verify(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864313"></a>

## X509_STORE_CTX_get_get_issuer

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 353 · prototype

```
X509_STORE_CTX_get_issuer_fn X509_STORE_CTX_get_get_issuer(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864314"></a>

## X509_STORE_CTX_get_check_issued

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 354 · prototype

```
X509_STORE_CTX_check_issued_fn X509_STORE_CTX_get_check_issued(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864315"></a>

## X509_STORE_CTX_get_check_revocation

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 355 · prototype

```
X509_STORE_CTX_check_revocation_fn X509_STORE_CTX_get_check_revocation(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864316"></a>

## X509_STORE_CTX_get_get_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 356 · prototype

```
X509_STORE_CTX_get_crl_fn X509_STORE_CTX_get_get_crl(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864317"></a>

## X509_STORE_CTX_get_check_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 357 · prototype

```
X509_STORE_CTX_check_crl_fn X509_STORE_CTX_get_check_crl(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864318"></a>

## X509_STORE_CTX_get_cert_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 358 · prototype

```
X509_STORE_CTX_cert_crl_fn X509_STORE_CTX_get_cert_crl(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864319"></a>

## X509_STORE_CTX_get_check_policy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 359 · prototype

```
X509_STORE_CTX_check_policy_fn X509_STORE_CTX_get_check_policy(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864320"></a>

## X509_STORE_CTX_get_lookup_certs

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 360 · prototype

```
X509_STORE_CTX_lookup_certs_fn X509_STORE_CTX_get_lookup_certs(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864321"></a>

## X509_STORE_CTX_get_lookup_crls

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 361 · prototype

```
X509_STORE_CTX_lookup_crls_fn X509_STORE_CTX_get_lookup_crls(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864322"></a>

## X509_STORE_CTX_get_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 362 · prototype

```
X509_STORE_CTX_cleanup_fn X509_STORE_CTX_get_cleanup(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864323"></a>

## X509_STORE_add_lookup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 377 · prototype

```
X509_LOOKUP * X509_STORE_add_lookup(X509_STORE * v,X509_LOOKUP_METHOD * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864324"></a>

## X509_LOOKUP_hash_dir

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 378 · prototype

```
X509_LOOKUP_METHOD * X509_LOOKUP_hash_dir(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864325"></a>

## X509_LOOKUP_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 379 · prototype

```
X509_LOOKUP_METHOD * X509_LOOKUP_file(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864326"></a>

## X509_LOOKUP_meth_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 403 · prototype

```
X509_LOOKUP_METHOD * X509_LOOKUP_meth_new(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864327"></a>

## X509_LOOKUP_meth_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 404 · prototype

```
void X509_LOOKUP_meth_free(X509_LOOKUP_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864328"></a>

## X509_LOOKUP_meth_set_new_item

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 406 · prototype

```
int X509_LOOKUP_meth_set_new_item(X509_LOOKUP_METHOD * method,int (* new_item)(X509_LOOKUP * ctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1864329"></a>

## X509_LOOKUP_meth_get_new_item

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 408 · prototype

```
int (*)(X509_LOOKUP * ctx) X509_LOOKUP_meth_get_new_item(const X509_LOOKUP_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864330"></a>

## X509_LOOKUP_meth_set_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 411 · prototype

```
int X509_LOOKUP_meth_set_free(X509_LOOKUP_METHOD * method,void (* free_fn)(X509_LOOKUP * ctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1864331"></a>

## X509_LOOKUP_meth_get_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 413 · prototype

```
void (*)(X509_LOOKUP * ctx) X509_LOOKUP_meth_get_free(const X509_LOOKUP_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864332"></a>

## X509_LOOKUP_meth_set_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 416 · prototype

```
int X509_LOOKUP_meth_set_init(X509_LOOKUP_METHOD * method,int (* init)(X509_LOOKUP * ctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1864333"></a>

## X509_LOOKUP_meth_get_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 418 · prototype

```
int (*)(X509_LOOKUP * ctx) X509_LOOKUP_meth_get_init(const X509_LOOKUP_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864334"></a>

## X509_LOOKUP_meth_set_shutdown

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 421 · prototype

```
int X509_LOOKUP_meth_set_shutdown(X509_LOOKUP_METHOD * method,int (* shutdown)(X509_LOOKUP * ctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1864335"></a>

## X509_LOOKUP_meth_get_shutdown

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 423 · prototype

```
int (*)(X509_LOOKUP * ctx) X509_LOOKUP_meth_get_shutdown(const X509_LOOKUP_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864336"></a>

## X509_LOOKUP_meth_set_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 426 · prototype

```
int X509_LOOKUP_meth_set_ctrl(X509_LOOKUP_METHOD * method,X509_LOOKUP_ctrl_fn ctrl_fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864337"></a>

## X509_LOOKUP_meth_get_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 428 · prototype

```
X509_LOOKUP_ctrl_fn X509_LOOKUP_meth_get_ctrl(const X509_LOOKUP_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864338"></a>

## X509_LOOKUP_meth_set_get_by_subject

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 430 · prototype

```
int X509_LOOKUP_meth_set_get_by_subject(X509_LOOKUP_METHOD * method,X509_LOOKUP_get_by_subject_fn fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864339"></a>

## X509_LOOKUP_meth_get_get_by_subject

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 432 · prototype

```
X509_LOOKUP_get_by_subject_fn X509_LOOKUP_meth_get_get_by_subject(const X509_LOOKUP_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864340"></a>

## X509_LOOKUP_meth_set_get_by_issuer_serial

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 435 · prototype

```
int X509_LOOKUP_meth_set_get_by_issuer_serial(X509_LOOKUP_METHOD * method,X509_LOOKUP_get_by_issuer_serial_fn fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864341"></a>

## X509_LOOKUP_meth_get_get_by_issuer_serial

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 437 · prototype

```
X509_LOOKUP_get_by_issuer_serial_fn X509_LOOKUP_meth_get_get_by_issuer_serial(const X509_LOOKUP_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864342"></a>

## X509_LOOKUP_meth_set_get_by_fingerprint

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 440 · prototype

```
int X509_LOOKUP_meth_set_get_by_fingerprint(X509_LOOKUP_METHOD * method,X509_LOOKUP_get_by_fingerprint_fn fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864343"></a>

## X509_LOOKUP_meth_get_get_by_fingerprint

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 442 · prototype

```
X509_LOOKUP_get_by_fingerprint_fn X509_LOOKUP_meth_get_get_by_fingerprint(const X509_LOOKUP_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864344"></a>

## X509_LOOKUP_meth_set_get_by_alias

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 445 · prototype

```
int X509_LOOKUP_meth_set_get_by_alias(X509_LOOKUP_METHOD * method,X509_LOOKUP_get_by_alias_fn fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864345"></a>

## X509_LOOKUP_meth_get_get_by_alias

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 447 · prototype

```
X509_LOOKUP_get_by_alias_fn X509_LOOKUP_meth_get_get_by_alias(const X509_LOOKUP_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864346"></a>

## X509_STORE_add_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 451 · prototype

```
int X509_STORE_add_cert(X509_STORE * ctx,X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864347"></a>

## X509_STORE_add_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 452 · prototype

```
int X509_STORE_add_crl(X509_STORE * ctx,X509_CRL * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864348"></a>

## X509_STORE_CTX_get_by_subject

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 454 · prototype

```
int X509_STORE_CTX_get_by_subject(X509_STORE_CTX * vs,X509_LOOKUP_TYPE type,X509_NAME * name,X509_OBJECT * ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864349"></a>

## X509_STORE_CTX_get_obj_by_subject

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 456 · prototype

```
X509_OBJECT * X509_STORE_CTX_get_obj_by_subject(X509_STORE_CTX * vs,X509_LOOKUP_TYPE type,X509_NAME * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864350"></a>

## X509_LOOKUP_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 460 · prototype

```
int X509_LOOKUP_ctrl(X509_LOOKUP * ctx,int cmd,const char * argc,long argl,char ** ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864351"></a>

## X509_load_cert_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 463 · prototype

```
int X509_load_cert_file(X509_LOOKUP * ctx,const char * file,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864352"></a>

## X509_load_crl_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 464 · prototype

```
int X509_load_crl_file(X509_LOOKUP * ctx,const char * file,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864353"></a>

## X509_load_cert_crl_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 465 · prototype

```
int X509_load_cert_crl_file(X509_LOOKUP * ctx,const char * file,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864354"></a>

## X509_LOOKUP_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 467 · prototype

```
X509_LOOKUP * X509_LOOKUP_new(X509_LOOKUP_METHOD * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864355"></a>

## X509_LOOKUP_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 468 · prototype

```
void X509_LOOKUP_free(X509_LOOKUP * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864356"></a>

## X509_LOOKUP_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 469 · prototype

```
int X509_LOOKUP_init(X509_LOOKUP * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864357"></a>

## X509_LOOKUP_by_subject

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 470 · prototype

```
int X509_LOOKUP_by_subject(X509_LOOKUP * ctx,X509_LOOKUP_TYPE type,X509_NAME * name,X509_OBJECT * ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864358"></a>

## X509_LOOKUP_by_issuer_serial

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 472 · prototype

```
int X509_LOOKUP_by_issuer_serial(X509_LOOKUP * ctx,X509_LOOKUP_TYPE type,X509_NAME * name,ASN1_INTEGER * serial,X509_OBJECT * ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864359"></a>

## X509_LOOKUP_by_fingerprint

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 475 · prototype

```
int X509_LOOKUP_by_fingerprint(X509_LOOKUP * ctx,X509_LOOKUP_TYPE type,const unsigned char * bytes,int len,X509_OBJECT * ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864360"></a>

## X509_LOOKUP_by_alias

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 478 · prototype

```
int X509_LOOKUP_by_alias(X509_LOOKUP * ctx,X509_LOOKUP_TYPE type,const char * str,int len,X509_OBJECT * ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864361"></a>

## X509_LOOKUP_set_method_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 480 · prototype

```
int X509_LOOKUP_set_method_data(X509_LOOKUP * ctx,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864362"></a>

## X509_LOOKUP_get_method_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 481 · prototype

```
void * X509_LOOKUP_get_method_data(const X509_LOOKUP * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864363"></a>

## X509_LOOKUP_get_store

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 482 · prototype

```
X509_STORE * X509_LOOKUP_get_store(const X509_LOOKUP * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864364"></a>

## X509_LOOKUP_shutdown

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 483 · prototype

```
int X509_LOOKUP_shutdown(X509_LOOKUP * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864365"></a>

## X509_STORE_load_locations

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 485 · prototype

```
int X509_STORE_load_locations(X509_STORE * ctx,const char * file,const char * dir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864366"></a>

## X509_STORE_set_default_paths

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 487 · prototype

```
int X509_STORE_set_default_paths(X509_STORE * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864367"></a>

## X509_STORE_CTX_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 491 · prototype

```
int X509_STORE_CTX_set_ex_data(X509_STORE_CTX * ctx,int idx,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864368"></a>

## X509_STORE_CTX_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 492 · prototype

```
void * X509_STORE_CTX_get_ex_data(X509_STORE_CTX * ctx,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864369"></a>

## X509_STORE_CTX_get_error

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 493 · prototype

```
int X509_STORE_CTX_get_error(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864370"></a>

## X509_STORE_CTX_set_error

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 494 · prototype

```
void X509_STORE_CTX_set_error(X509_STORE_CTX * ctx,int s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864371"></a>

## X509_STORE_CTX_get_error_depth

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 495 · prototype

```
int X509_STORE_CTX_get_error_depth(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864372"></a>

## X509_STORE_CTX_set_error_depth

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 496 · prototype

```
void X509_STORE_CTX_set_error_depth(X509_STORE_CTX * ctx,int depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864373"></a>

## X509_STORE_CTX_get_current_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 497 · prototype

```
X509 * X509_STORE_CTX_get_current_cert(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864374"></a>

## X509_STORE_CTX_set_current_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 498 · prototype

```
void X509_STORE_CTX_set_current_cert(X509_STORE_CTX * ctx,X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864375"></a>

## X509_STORE_CTX_get0_current_issuer

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 499 · prototype

```
X509 * X509_STORE_CTX_get0_current_issuer(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864376"></a>

## X509_STORE_CTX_get0_current_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 500 · prototype

```
X509_CRL * X509_STORE_CTX_get0_current_crl(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864377"></a>

## X509_STORE_CTX_get0_parent_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 501 · prototype

```
X509_STORE_CTX * X509_STORE_CTX_get0_parent_ctx(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864378"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 502 · prototype

```
STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864379"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 503 · prototype

```
STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864380"></a>

## X509_STORE_CTX_set_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 504 · prototype

```
void X509_STORE_CTX_set_cert(X509_STORE_CTX * c,X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864381"></a>

## X509_STORE_CTX_set0_verified_chain

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 505 · prototype

```
void X509_STORE_CTX_set0_verified_chain(X509_STORE_CTX * c,STACK_OF (X509)* sk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864382"></a>

## X509_STORE_CTX_set0_crls

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 506 · prototype

```
void X509_STORE_CTX_set0_crls(X509_STORE_CTX * c,STACK_OF (X509_CRL)* sk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864383"></a>

## X509_STORE_CTX_set_purpose

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 507 · prototype

```
int X509_STORE_CTX_set_purpose(X509_STORE_CTX * ctx,int purpose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864384"></a>

## X509_STORE_CTX_set_trust

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 508 · prototype

```
int X509_STORE_CTX_set_trust(X509_STORE_CTX * ctx,int trust)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864385"></a>

## X509_STORE_CTX_purpose_inherit

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 509 · prototype

```
int X509_STORE_CTX_purpose_inherit(X509_STORE_CTX * ctx,int def_purpose,int purpose,int trust)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864386"></a>

## X509_STORE_CTX_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 511 · prototype

```
void X509_STORE_CTX_set_flags(X509_STORE_CTX * ctx,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864387"></a>

## X509_STORE_CTX_set_time

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 512 · prototype

```
void X509_STORE_CTX_set_time(X509_STORE_CTX * ctx,unsigned long flags,time_t t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864388"></a>

## X509_STORE_CTX_get0_policy_tree

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 515 · prototype

```
X509_POLICY_TREE * X509_STORE_CTX_get0_policy_tree(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864389"></a>

## X509_STORE_CTX_get_explicit_policy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 516 · prototype

```
int X509_STORE_CTX_get_explicit_policy(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864390"></a>

## X509_STORE_CTX_get_num_untrusted

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 517 · prototype

```
int X509_STORE_CTX_get_num_untrusted(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864391"></a>

## X509_STORE_CTX_get0_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 519 · prototype

```
X509_VERIFY_PARAM * X509_STORE_CTX_get0_param(X509_STORE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864392"></a>

## X509_STORE_CTX_set0_param

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 520 · prototype

```
void X509_STORE_CTX_set0_param(X509_STORE_CTX * ctx,X509_VERIFY_PARAM * param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864393"></a>

## X509_STORE_CTX_set_default

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 521 · prototype

```
int X509_STORE_CTX_set_default(X509_STORE_CTX * ctx,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864394"></a>

## X509_STORE_CTX_set0_dane

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 527 · prototype

```
void X509_STORE_CTX_set0_dane(X509_STORE_CTX * ctx,SSL_DANE * dane)
```

Комментарий исходника

```
Bridge opacity barrier between libcrypt and libssl, also needed to support
offline testing in test/danetest.c
```

<a id="sym-1864395"></a>

## X509_VERIFY_PARAM_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 532 · prototype

```
X509_VERIFY_PARAM * X509_VERIFY_PARAM_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864396"></a>

## X509_VERIFY_PARAM_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 533 · prototype

```
void X509_VERIFY_PARAM_free(X509_VERIFY_PARAM * param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864397"></a>

## X509_VERIFY_PARAM_inherit

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 534 · prototype

```
int X509_VERIFY_PARAM_inherit(X509_VERIFY_PARAM * to,const X509_VERIFY_PARAM * from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864398"></a>

## X509_VERIFY_PARAM_set1

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 536 · prototype

```
int X509_VERIFY_PARAM_set1(X509_VERIFY_PARAM * to,const X509_VERIFY_PARAM * from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864399"></a>

## X509_VERIFY_PARAM_set1_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 538 · prototype

```
int X509_VERIFY_PARAM_set1_name(X509_VERIFY_PARAM * param,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864400"></a>

## X509_VERIFY_PARAM_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 539 · prototype

```
int X509_VERIFY_PARAM_set_flags(X509_VERIFY_PARAM * param,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864401"></a>

## X509_VERIFY_PARAM_clear_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 541 · prototype

```
int X509_VERIFY_PARAM_clear_flags(X509_VERIFY_PARAM * param,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864402"></a>

## X509_VERIFY_PARAM_get_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 543 · prototype

```
unsigned long X509_VERIFY_PARAM_get_flags(X509_VERIFY_PARAM * param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864403"></a>

## X509_VERIFY_PARAM_set_purpose

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 544 · prototype

```
int X509_VERIFY_PARAM_set_purpose(X509_VERIFY_PARAM * param,int purpose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864404"></a>

## X509_VERIFY_PARAM_set_trust

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 545 · prototype

```
int X509_VERIFY_PARAM_set_trust(X509_VERIFY_PARAM * param,int trust)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864405"></a>

## X509_VERIFY_PARAM_set_depth

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 546 · prototype

```
void X509_VERIFY_PARAM_set_depth(X509_VERIFY_PARAM * param,int depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864406"></a>

## X509_VERIFY_PARAM_set_auth_level

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 547 · prototype

```
void X509_VERIFY_PARAM_set_auth_level(X509_VERIFY_PARAM * param,int auth_level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864407"></a>

## X509_VERIFY_PARAM_get_time

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 548 · prototype

```
time_t X509_VERIFY_PARAM_get_time(const X509_VERIFY_PARAM * param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864408"></a>

## X509_VERIFY_PARAM_set_time

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 549 · prototype

```
void X509_VERIFY_PARAM_set_time(X509_VERIFY_PARAM * param,time_t t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864409"></a>

## X509_VERIFY_PARAM_add0_policy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 550 · prototype

```
int X509_VERIFY_PARAM_add0_policy(X509_VERIFY_PARAM * param,ASN1_OBJECT * policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864410"></a>

## X509_VERIFY_PARAM_set1_policies

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 552 · prototype

```
int X509_VERIFY_PARAM_set1_policies(X509_VERIFY_PARAM * param,STACK_OF (ASN1_OBJECT)* policies)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864411"></a>

## X509_VERIFY_PARAM_set_inh_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 555 · prototype

```
int X509_VERIFY_PARAM_set_inh_flags(X509_VERIFY_PARAM * param,uint32_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864412"></a>

## X509_VERIFY_PARAM_get_inh_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 557 · prototype

```
uint32_t X509_VERIFY_PARAM_get_inh_flags(const X509_VERIFY_PARAM * param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864413"></a>

## X509_VERIFY_PARAM_set1_host

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 559 · prototype

```
int X509_VERIFY_PARAM_set1_host(X509_VERIFY_PARAM * param,const char * name,size_t namelen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864414"></a>

## X509_VERIFY_PARAM_add1_host

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 561 · prototype

```
int X509_VERIFY_PARAM_add1_host(X509_VERIFY_PARAM * param,const char * name,size_t namelen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864415"></a>

## X509_VERIFY_PARAM_set_hostflags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 563 · prototype

```
void X509_VERIFY_PARAM_set_hostflags(X509_VERIFY_PARAM * param,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864416"></a>

## X509_VERIFY_PARAM_get_hostflags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 565 · prototype

```
unsigned int X509_VERIFY_PARAM_get_hostflags(const X509_VERIFY_PARAM * param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864417"></a>

## X509_VERIFY_PARAM_get0_peername

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 566 · prototype

```
char * X509_VERIFY_PARAM_get0_peername(X509_VERIFY_PARAM *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864418"></a>

## X509_VERIFY_PARAM_move_peername

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 567 · prototype

```
void X509_VERIFY_PARAM_move_peername(X509_VERIFY_PARAM *,X509_VERIFY_PARAM *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864419"></a>

## X509_VERIFY_PARAM_set1_email

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 568 · prototype

```
int X509_VERIFY_PARAM_set1_email(X509_VERIFY_PARAM * param,const char * email,size_t emaillen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864420"></a>

## X509_VERIFY_PARAM_set1_ip

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 570 · prototype

```
int X509_VERIFY_PARAM_set1_ip(X509_VERIFY_PARAM * param,const unsigned char * ip,size_t iplen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864421"></a>

## X509_VERIFY_PARAM_set1_ip_asc

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 572 · prototype

```
int X509_VERIFY_PARAM_set1_ip_asc(X509_VERIFY_PARAM * param,const char * ipasc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864422"></a>

## X509_VERIFY_PARAM_get_depth

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 575 · prototype

```
int X509_VERIFY_PARAM_get_depth(const X509_VERIFY_PARAM * param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864423"></a>

## X509_VERIFY_PARAM_get_auth_level

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 576 · prototype

```
int X509_VERIFY_PARAM_get_auth_level(const X509_VERIFY_PARAM * param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864424"></a>

## X509_VERIFY_PARAM_get0_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 577 · prototype

```
const char * X509_VERIFY_PARAM_get0_name(const X509_VERIFY_PARAM * param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864425"></a>

## X509_VERIFY_PARAM_add0_table

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 579 · prototype

```
int X509_VERIFY_PARAM_add0_table(X509_VERIFY_PARAM * param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864426"></a>

## X509_VERIFY_PARAM_get_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 580 · prototype

```
int X509_VERIFY_PARAM_get_count(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864427"></a>

## X509_VERIFY_PARAM_get0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 581 · prototype

```
const X509_VERIFY_PARAM * X509_VERIFY_PARAM_get0(int id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864428"></a>

## X509_VERIFY_PARAM_lookup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 582 · prototype

```
const X509_VERIFY_PARAM * X509_VERIFY_PARAM_lookup(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864429"></a>

## X509_VERIFY_PARAM_table_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 583 · prototype

```
void X509_VERIFY_PARAM_table_cleanup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864430"></a>

## X509_policy_check

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 598 · prototype

```
int X509_policy_check(X509_POLICY_TREE ** ptree,int * pexplicit_policy,STACK_OF (X509)* certs,STACK_OF (ASN1_OBJECT)* policy_oids,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864431"></a>

## X509_policy_tree_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 602 · prototype

```
void X509_policy_tree_free(X509_POLICY_TREE * tree)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864432"></a>

## X509_policy_tree_level_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 604 · prototype

```
int X509_policy_tree_level_count(const X509_POLICY_TREE * tree)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864433"></a>

## X509_policy_tree_get0_level

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 605 · prototype

```
X509_POLICY_LEVEL * X509_policy_tree_get0_level(const X509_POLICY_TREE * tree,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864434"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 608 · prototype

```
STACK_OF(X509_POLICY_NODE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864435"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 612 · prototype

```
STACK_OF(X509_POLICY_NODE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864436"></a>

## X509_policy_level_node_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 616 · prototype

```
int X509_policy_level_node_count(X509_POLICY_LEVEL * level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864437"></a>

## X509_policy_level_get0_node

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 618 · prototype

```
X509_POLICY_NODE * X509_policy_level_get0_node(X509_POLICY_LEVEL * level,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864438"></a>

## X509_policy_node_get0_policy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 621 · prototype

```
const ASN1_OBJECT * X509_policy_node_get0_policy(const X509_POLICY_NODE * node)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864439"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 623 · prototype

```
STACK_OF(POLICYQUALINFO)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864440"></a>

## X509_policy_node_get0_parent

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509_vfy.h, строка 626 · prototype

```
const X509_POLICY_NODE * X509_policy_node_get0_parent(const X509_POLICY_NODE * node)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864441"></a>

## ERR_load_X509_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509err.h, строка 19 · prototype

```
int ERR_load_X509_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864442"></a>

## X509V3_CONF_METHOD_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 73 · prototype

```
X509V3_CONF_METHOD_st::STACK_OF(CONF_VALUE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864443"></a>

## DIST_POINT_NAME_st::__anon9106bd66020a::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 176 · prototype

```
DIST_POINT_NAME_st::__anon9106bd66020a::STACK_OF(X509_NAME_ENTRY)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864444"></a>

## SXNET_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 224 · prototype

```
SXNET_st::STACK_OF(SXNETID)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864445"></a>

## NOTICEREF_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 229 · prototype

```
NOTICEREF_st::STACK_OF(ASN1_INTEGER)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864446"></a>

## POLICYINFO_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 250 · prototype

```
POLICYINFO_st::STACK_OF(POLICYQUALINFO)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864447"></a>

## NAME_CONSTRAINTS_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 275 · prototype

```
NAME_CONSTRAINTS_st::STACK_OF(GENERAL_SUBTREE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864448"></a>

## NAME_CONSTRAINTS_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 276 · prototype

```
NAME_CONSTRAINTS_st::STACK_OF(GENERAL_SUBTREE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864449"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 451 · prototype

```
X509_PURPOSE DECLARE_ASN1_FUNCTIONS(BASIC_CONSTRAINTS)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1864450"></a>

## SXNET_add_id_ulong

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 457 · prototype

```
int SXNET_add_id_ulong(SXNET ** psx,unsigned long lzone,const char * user,int userlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864451"></a>

## SXNET_add_id_INTEGER

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 459 · prototype

```
int SXNET_add_id_INTEGER(SXNET ** psx,ASN1_INTEGER * izone,const char * user,int userlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864452"></a>

## SXNET_get_id_asc

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 462 · prototype

```
ASN1_OCTET_STRING * SXNET_get_id_asc(SXNET * sx,const char * zone)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864453"></a>

## SXNET_get_id_ulong

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 463 · prototype

```
ASN1_OCTET_STRING * SXNET_get_id_ulong(SXNET * sx,unsigned long lzone)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864454"></a>

## SXNET_get_id_INTEGER

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 464 · prototype

```
ASN1_OCTET_STRING * SXNET_get_id_INTEGER(SXNET * sx,ASN1_INTEGER * zone)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864455"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 468 · prototype

```
AUTHORITY_KEYID DECLARE_ASN1_FUNCTIONS(PKEY_USAGE_PERIOD)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1864456"></a>

## GENERAL_NAME_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 472 · prototype

```
int GENERAL_NAME_cmp(GENERAL_NAME * a,GENERAL_NAME * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864457"></a>

## v2i_ASN1_BIT_STRING

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 474 · prototype

```
ASN1_BIT_STRING * v2i_ASN1_BIT_STRING(X509V3_EXT_METHOD * method,X509V3_CTX * ctx,STACK_OF (CONF_VALUE)* nval)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864458"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 477 · prototype

```
STACK_OF(CONF_VALUE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864459"></a>

## i2s_ASN1_IA5STRING

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 480 · prototype

```
char * i2s_ASN1_IA5STRING(X509V3_EXT_METHOD * method,ASN1_IA5STRING * ia5)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864460"></a>

## s2i_ASN1_IA5STRING

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 481 · prototype

```
ASN1_IA5STRING * s2i_ASN1_IA5STRING(X509V3_EXT_METHOD * method,X509V3_CTX * ctx,const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864461"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 484 · prototype

```
STACK_OF(CONF_VALUE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864462"></a>

## GENERAL_NAME_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 487 · prototype

```
int GENERAL_NAME_print(BIO * out,GENERAL_NAME * gen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864463"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 491 · prototype

```
GENERAL_NAMES STACK_OF(CONF_VALUE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864464"></a>

## v2i_GENERAL_NAMES

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 494 · prototype

```
GENERAL_NAMES * v2i_GENERAL_NAMES(const X509V3_EXT_METHOD * method,X509V3_CTX * ctx,STACK_OF (CONF_VALUE)* nval)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864465"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 498 · prototype

```
OTHERNAME DECLARE_ASN1_FUNCTIONS(EDIPARTYNAME)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1864466"></a>

## GENERAL_NAME_set0_value

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 500 · prototype

```
void GENERAL_NAME_set0_value(GENERAL_NAME * a,int type,void * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864467"></a>

## GENERAL_NAME_get0_value

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 501 · prototype

```
void * GENERAL_NAME_get0_value(const GENERAL_NAME * a,int * ptype)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864468"></a>

## GENERAL_NAME_set0_othername

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 502 · prototype

```
int GENERAL_NAME_set0_othername(GENERAL_NAME * gen,ASN1_OBJECT * oid,ASN1_TYPE * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864469"></a>

## GENERAL_NAME_get0_otherName

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 504 · prototype

```
int GENERAL_NAME_get0_otherName(const GENERAL_NAME * gen,ASN1_OBJECT ** poid,ASN1_TYPE ** pvalue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864470"></a>

## i2s_ASN1_OCTET_STRING

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 507 · prototype

```
char * i2s_ASN1_OCTET_STRING(X509V3_EXT_METHOD * method,const ASN1_OCTET_STRING * ia5)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864471"></a>

## s2i_ASN1_OCTET_STRING

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 509 · prototype

```
ASN1_OCTET_STRING * s2i_ASN1_OCTET_STRING(X509V3_EXT_METHOD * method,X509V3_CTX * ctx,const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864472"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 512 · prototype

```
DECLARE_ASN1_FUNCTIONS(EXTENDED_KEY_USAGE)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1864473"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 517 · prototype

```
TLS_FEATURE DECLARE_ASN1_FUNCTIONS(CERTIFICATEPOLICIES)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1864474"></a>

## NAME_CONSTRAINTS_check

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 530 · prototype

```
int NAME_CONSTRAINTS_check(X509 * x,NAME_CONSTRAINTS * nc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864475"></a>

## NAME_CONSTRAINTS_check_CN

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 531 · prototype

```
int NAME_CONSTRAINTS_check_CN(X509 * x,NAME_CONSTRAINTS * nc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864476"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 534 · prototype

```
ACCESS_DESCRIPTION DECLARE_ASN1_FUNCTIONS(AUTHORITY_INFO_ACCESS)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1864477"></a>

## v2i_GENERAL_NAME

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 555 · prototype

```
GENERAL_NAME * v2i_GENERAL_NAME(const X509V3_EXT_METHOD * method,X509V3_CTX * ctx,CONF_VALUE * cnf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864478"></a>

## v2i_GENERAL_NAME_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 557 · prototype

```
GENERAL_NAME * v2i_GENERAL_NAME_ex(GENERAL_NAME * out,const X509V3_EXT_METHOD * method,X509V3_CTX * ctx,CONF_VALUE * cnf,int is_nc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864479"></a>

## X509V3_conf_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 561 · prototype

```
void X509V3_conf_free(CONF_VALUE * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864480"></a>

## X509V3_EXT_nconf_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 563 · prototype

```
X509_EXTENSION * X509V3_EXT_nconf_nid(CONF * conf,X509V3_CTX * ctx,int ext_nid,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864481"></a>

## X509V3_EXT_nconf

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 565 · prototype

```
X509_EXTENSION * X509V3_EXT_nconf(CONF * conf,X509V3_CTX * ctx,const char * name,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864482"></a>

## X509V3_EXT_add_nconf_sk

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 567 · prototype

```
int X509V3_EXT_add_nconf_sk(CONF * conf,X509V3_CTX * ctx,const char * section,STACK_OF (X509_EXTENSION)** sk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864483"></a>

## X509V3_EXT_add_nconf

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 569 · prototype

```
int X509V3_EXT_add_nconf(CONF * conf,X509V3_CTX * ctx,const char * section,X509 * cert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864484"></a>

## X509V3_EXT_REQ_add_nconf

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 571 · prototype

```
int X509V3_EXT_REQ_add_nconf(CONF * conf,X509V3_CTX * ctx,const char * section,X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864485"></a>

## X509V3_EXT_CRL_add_nconf

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 573 · prototype

```
int X509V3_EXT_CRL_add_nconf(CONF * conf,X509V3_CTX * ctx,const char * section,X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864486"></a>

## X509V3_EXT_conf_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 576 · prototype

```
X509_EXTENSION * X509V3_EXT_conf_nid(LHASH_OF (CONF_VALUE)* conf,X509V3_CTX * ctx,int ext_nid,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864487"></a>

## X509V3_EXT_conf

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 579 · prototype

```
X509_EXTENSION * X509V3_EXT_conf(LHASH_OF (CONF_VALUE)* conf,X509V3_CTX * ctx,const char * name,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864488"></a>

## X509V3_EXT_add_conf

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 581 · prototype

```
int X509V3_EXT_add_conf(LHASH_OF (CONF_VALUE)* conf,X509V3_CTX * ctx,const char * section,X509 * cert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864489"></a>

## X509V3_EXT_REQ_add_conf

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 583 · prototype

```
int X509V3_EXT_REQ_add_conf(LHASH_OF (CONF_VALUE)* conf,X509V3_CTX * ctx,const char * section,X509_REQ * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864490"></a>

## X509V3_EXT_CRL_add_conf

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 585 · prototype

```
int X509V3_EXT_CRL_add_conf(LHASH_OF (CONF_VALUE)* conf,X509V3_CTX * ctx,const char * section,X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864491"></a>

## X509V3_add_value_bool_nf

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 588 · prototype

```
int X509V3_add_value_bool_nf(const char * name,int asn1_bool,STACK_OF (CONF_VALUE)** extlist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864492"></a>

## X509V3_get_value_bool

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 590 · prototype

```
int X509V3_get_value_bool(const CONF_VALUE * value,int * asn1_bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864493"></a>

## X509V3_get_value_int

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 591 · prototype

```
int X509V3_get_value_int(const CONF_VALUE * value,ASN1_INTEGER ** aint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864494"></a>

## X509V3_set_nconf

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 592 · prototype

```
void X509V3_set_nconf(X509V3_CTX * ctx,CONF * conf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864495"></a>

## X509V3_set_conf_lhash

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 593 · prototype

```
void X509V3_set_conf_lhash(X509V3_CTX * ctx,LHASH_OF (CONF_VALUE)* lhash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864496"></a>

## X509V3_get_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 596 · prototype

```
char * X509V3_get_string(X509V3_CTX * ctx,const char * name,const char * section)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864497"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 597 · prototype

```
STACK_OF(CONF_VALUE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864498"></a>

## X509V3_string_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 598 · prototype

```
void X509V3_string_free(X509V3_CTX * ctx,char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864499"></a>

## X509V3_section_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 599 · prototype

```
void X509V3_section_free(X509V3_CTX * ctx,STACK_OF (CONF_VALUE)* section)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864500"></a>

## X509V3_set_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 600 · prototype

```
void X509V3_set_ctx(X509V3_CTX * ctx,X509 * issuer,X509 * subject,X509_REQ * req,X509_CRL * crl,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864501"></a>

## X509V3_add_value

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 603 · prototype

```
int X509V3_add_value(const char * name,const char * value,STACK_OF (CONF_VALUE)** extlist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864502"></a>

## X509V3_add_value_uchar

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 605 · prototype

```
int X509V3_add_value_uchar(const char * name,const unsigned char * value,STACK_OF (CONF_VALUE)** extlist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864503"></a>

## X509V3_add_value_bool

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 607 · prototype

```
int X509V3_add_value_bool(const char * name,int asn1_bool,STACK_OF (CONF_VALUE)** extlist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864504"></a>

## X509V3_add_value_int

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 609 · prototype

```
int X509V3_add_value_int(const char * name,const ASN1_INTEGER * aint,STACK_OF (CONF_VALUE)** extlist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864505"></a>

## i2s_ASN1_INTEGER

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 611 · prototype

```
char * i2s_ASN1_INTEGER(X509V3_EXT_METHOD * meth,const ASN1_INTEGER * aint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864506"></a>

## s2i_ASN1_INTEGER

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 612 · prototype

```
ASN1_INTEGER * s2i_ASN1_INTEGER(X509V3_EXT_METHOD * meth,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864507"></a>

## i2s_ASN1_ENUMERATED

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 613 · prototype

```
char * i2s_ASN1_ENUMERATED(X509V3_EXT_METHOD * meth,const ASN1_ENUMERATED * aint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864508"></a>

## i2s_ASN1_ENUMERATED_TABLE

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 614 · prototype

```
char * i2s_ASN1_ENUMERATED_TABLE(X509V3_EXT_METHOD * meth,const ASN1_ENUMERATED * aint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864509"></a>

## X509V3_EXT_add

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 616 · prototype

```
int X509V3_EXT_add(X509V3_EXT_METHOD * ext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864510"></a>

## X509V3_EXT_add_list

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 617 · prototype

```
int X509V3_EXT_add_list(X509V3_EXT_METHOD * extlist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864511"></a>

## X509V3_EXT_add_alias

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 618 · prototype

```
int X509V3_EXT_add_alias(int nid_to,int nid_from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864512"></a>

## X509V3_EXT_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 619 · prototype

```
void X509V3_EXT_cleanup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864513"></a>

## X509V3_EXT_get

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 621 · prototype

```
const X509V3_EXT_METHOD * X509V3_EXT_get(X509_EXTENSION * ext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864514"></a>

## X509V3_EXT_get_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 622 · prototype

```
const X509V3_EXT_METHOD * X509V3_EXT_get_nid(int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864515"></a>

## X509V3_add_standard_extensions

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 623 · prototype

```
int X509V3_add_standard_extensions(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864516"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 624 · prototype

```
STACK_OF(CONF_VALUE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864517"></a>

## X509V3_EXT_d2i

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 625 · prototype

```
void * X509V3_EXT_d2i(X509_EXTENSION * ext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864518"></a>

## X509V3_get_d2i

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 626 · prototype

```
void * X509V3_get_d2i(const STACK_OF (X509_EXTENSION)* x,int nid,int * crit,int * idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864519"></a>

## X509V3_EXT_i2d

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 629 · prototype

```
X509_EXTENSION * X509V3_EXT_i2d(int ext_nid,int crit,void * ext_struc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864520"></a>

## X509V3_add1_i2d

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 630 · prototype

```
int X509V3_add1_i2d(STACK_OF (X509_EXTENSION)** x,int nid,void * value,int crit,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864521"></a>

## X509V3_EXT_val_prn

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 639 · prototype

```
void X509V3_EXT_val_prn(BIO * out,STACK_OF (CONF_VALUE)* val,int indent,int ml)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864522"></a>

## X509V3_EXT_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 641 · prototype

```
int X509V3_EXT_print(BIO * out,X509_EXTENSION * ext,unsigned long flag,int indent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864523"></a>

## X509V3_EXT_print_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 644 · prototype

```
int X509V3_EXT_print_fp(FILE * out,X509_EXTENSION * ext,int flag,int indent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864524"></a>

## X509V3_extensions_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 646 · prototype

```
int X509V3_extensions_print(BIO * out,const char * title,const STACK_OF (X509_EXTENSION)* exts,unsigned long flag,int indent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864525"></a>

## X509_check_ca

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 650 · prototype

```
int X509_check_ca(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864526"></a>

## X509_check_purpose

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 651 · prototype

```
int X509_check_purpose(X509 * x,int id,int ca)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864527"></a>

## X509_supported_extension

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 652 · prototype

```
int X509_supported_extension(X509_EXTENSION * ex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864528"></a>

## X509_PURPOSE_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 653 · prototype

```
int X509_PURPOSE_set(int * p,int purpose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864529"></a>

## X509_check_issued

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 654 · prototype

```
int X509_check_issued(X509 * issuer,X509 * subject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864530"></a>

## X509_check_akid

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 655 · prototype

```
int X509_check_akid(X509 * issuer,AUTHORITY_KEYID * akid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864531"></a>

## X509_set_proxy_flag

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 656 · prototype

```
void X509_set_proxy_flag(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864532"></a>

## X509_set_proxy_pathlen

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 657 · prototype

```
void X509_set_proxy_pathlen(X509 * x,long l)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864533"></a>

## X509_get_proxy_pathlen

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 658 · prototype

```
long X509_get_proxy_pathlen(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864534"></a>

## X509_get_extension_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 660 · prototype

```
uint32_t X509_get_extension_flags(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864535"></a>

## X509_get_key_usage

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 661 · prototype

```
uint32_t X509_get_key_usage(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864536"></a>

## X509_get_extended_key_usage

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 662 · prototype

```
uint32_t X509_get_extended_key_usage(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864537"></a>

## X509_get0_subject_key_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 663 · prototype

```
const ASN1_OCTET_STRING * X509_get0_subject_key_id(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864538"></a>

## X509_get0_authority_key_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 664 · prototype

```
const ASN1_OCTET_STRING * X509_get0_authority_key_id(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864539"></a>

## X509_get0_authority_issuer

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 665 · prototype

```
const GENERAL_NAMES * X509_get0_authority_issuer(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864540"></a>

## X509_get0_authority_serial

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 666 · prototype

```
const ASN1_INTEGER * X509_get0_authority_serial(X509 * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864541"></a>

## X509_PURPOSE_get_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 668 · prototype

```
int X509_PURPOSE_get_count(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864542"></a>

## X509_PURPOSE_get0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 669 · prototype

```
X509_PURPOSE * X509_PURPOSE_get0(int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864543"></a>

## X509_PURPOSE_get_by_sname

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 670 · prototype

```
int X509_PURPOSE_get_by_sname(const char * sname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864544"></a>

## X509_PURPOSE_get_by_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 671 · prototype

```
int X509_PURPOSE_get_by_id(int id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864545"></a>

## X509_PURPOSE_add

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 672 · prototype

```
int X509_PURPOSE_add(int id,int trust,int flags,int (* ck)(const X509_PURPOSE *,const X509 *,int),const char * name,const char * sname,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864546"></a>

## X509_PURPOSE_get0_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 675 · prototype

```
char * X509_PURPOSE_get0_name(const X509_PURPOSE * xp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864547"></a>

## X509_PURPOSE_get0_sname

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 676 · prototype

```
char * X509_PURPOSE_get0_sname(const X509_PURPOSE * xp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864548"></a>

## X509_PURPOSE_get_trust

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 677 · prototype

```
int X509_PURPOSE_get_trust(const X509_PURPOSE * xp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864549"></a>

## X509_PURPOSE_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 678 · prototype

```
void X509_PURPOSE_cleanup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864550"></a>

## X509_PURPOSE_get_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 679 · prototype

```
int X509_PURPOSE_get_id(const X509_PURPOSE *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864551"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 681 · prototype

```
STACK_OF(OPENSSL_STRING)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864552"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 682 · prototype

```
STACK_OF(OPENSSL_STRING)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864553"></a>

## X509_email_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 683 · prototype

```
void X509_email_free(STACK_OF (OPENSSL_STRING)* sk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864554"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 684 · prototype

```
STACK_OF(OPENSSL_STRING)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864555"></a>

## X509_check_host

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 708 · prototype

```
int X509_check_host(X509 * x,const char * chk,size_t chklen,unsigned int flags,char ** peername)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864556"></a>

## X509_check_email

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 710 · prototype

```
int X509_check_email(X509 * x,const char * chk,size_t chklen,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864557"></a>

## X509_check_ip

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 712 · prototype

```
int X509_check_ip(X509 * x,const unsigned char * chk,size_t chklen,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864558"></a>

## X509_check_ip_asc

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 714 · prototype

```
int X509_check_ip_asc(X509 * x,const char * ipasc,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864559"></a>

## a2i_IPADDRESS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 716 · prototype

```
ASN1_OCTET_STRING * a2i_IPADDRESS(const char * ipasc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864560"></a>

## a2i_IPADDRESS_NC

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 717 · prototype

```
ASN1_OCTET_STRING * a2i_IPADDRESS_NC(const char * ipasc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864561"></a>

## X509V3_NAME_from_section

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 718 · prototype

```
int X509V3_NAME_from_section(X509_NAME * nm,STACK_OF (CONF_VALUE)* dn_sk,unsigned long chtype)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864562"></a>

## X509_POLICY_NODE_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 721 · prototype

```
void X509_POLICY_NODE_print(BIO * out,X509_POLICY_NODE * node,int indent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864563"></a>

## DECLARE_ASN1_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 800 · prototype

```
IPAddressFamily DECLARE_ASN1_FUNCTIONS(IPAddressRange)
```

[Одноимённые определения макроса](macros.md#macro-235)

<a id="sym-1864564"></a>

## X509v3_asid_add_id_or_range

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 826 · prototype

```
int X509v3_asid_add_id_or_range(ASIdentifiers * asid,int which,ASN1_INTEGER * min,ASN1_INTEGER * max)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864565"></a>

## X509v3_addr_add_inherit

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 828 · prototype

```
int X509v3_addr_add_inherit(IPAddrBlocks * addr,const unsigned afi,const unsigned * safi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864566"></a>

## X509v3_addr_add_prefix

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 830 · prototype

```
int X509v3_addr_add_prefix(IPAddrBlocks * addr,const unsigned afi,const unsigned * safi,unsigned char * a,const int prefixlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864567"></a>

## X509v3_addr_add_range

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 833 · prototype

```
int X509v3_addr_add_range(IPAddrBlocks * addr,const unsigned afi,const unsigned * safi,unsigned char * min,unsigned char * max)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864568"></a>

## X509v3_addr_get_afi

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 836 · prototype

```
unsigned X509v3_addr_get_afi(const IPAddressFamily * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864569"></a>

## X509v3_addr_get_range

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 837 · prototype

```
int X509v3_addr_get_range(IPAddressOrRange * aor,const unsigned afi,unsigned char * min,unsigned char * max,const int length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864570"></a>

## X509v3_asid_is_canonical

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 844 · prototype

```
int X509v3_asid_is_canonical(ASIdentifiers * asid)
```

Комментарий исходника

```
Canonical forms.
```

<a id="sym-1864571"></a>

## X509v3_addr_is_canonical

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 845 · prototype

```
int X509v3_addr_is_canonical(IPAddrBlocks * addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864572"></a>

## X509v3_asid_canonize

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 846 · prototype

```
int X509v3_asid_canonize(ASIdentifiers * asid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864573"></a>

## X509v3_addr_canonize

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 847 · prototype

```
int X509v3_addr_canonize(IPAddrBlocks * addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864574"></a>

## X509v3_asid_inherits

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 852 · prototype

```
int X509v3_asid_inherits(ASIdentifiers * asid)
```

Комментарий исходника

```
Tests for inheritance and containment.
```

<a id="sym-1864575"></a>

## X509v3_addr_inherits

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 853 · prototype

```
int X509v3_addr_inherits(IPAddrBlocks * addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864576"></a>

## X509v3_asid_subset

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 854 · prototype

```
int X509v3_asid_subset(ASIdentifiers * a,ASIdentifiers * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864577"></a>

## X509v3_addr_subset

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 855 · prototype

```
int X509v3_addr_subset(IPAddrBlocks * a,IPAddrBlocks * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864578"></a>

## X509v3_asid_validate_path

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 860 · prototype

```
int X509v3_asid_validate_path(X509_STORE_CTX *)
```

Комментарий исходника

```
Check whether RFC 3779 extensions nest properly in chains.
```

<a id="sym-1864579"></a>

## X509v3_addr_validate_path

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 861 · prototype

```
int X509v3_addr_validate_path(X509_STORE_CTX *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864580"></a>

## X509v3_asid_validate_resource_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 862 · prototype

```
int X509v3_asid_validate_resource_set(STACK_OF (X509)* chain,ASIdentifiers * ext,int allow_inheritance)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864581"></a>

## X509v3_addr_validate_resource_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 865 · prototype

```
int X509v3_addr_validate_resource_set(STACK_OF (X509)* chain,IPAddrBlocks * ext,int allow_inheritance)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864582"></a>

## NAMING_AUTHORITY_get0_authorityId

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 887 · prototype

```
const ASN1_OBJECT * NAMING_AUTHORITY_get0_authorityId(const NAMING_AUTHORITY * n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864583"></a>

## NAMING_AUTHORITY_get0_authorityURL

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 889 · prototype

```
const ASN1_IA5STRING * NAMING_AUTHORITY_get0_authorityURL(const NAMING_AUTHORITY * n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864584"></a>

## NAMING_AUTHORITY_get0_authorityText

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 891 · prototype

```
const ASN1_STRING * NAMING_AUTHORITY_get0_authorityText(const NAMING_AUTHORITY * n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864585"></a>

## NAMING_AUTHORITY_set0_authorityId

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 893 · prototype

```
void NAMING_AUTHORITY_set0_authorityId(NAMING_AUTHORITY * n,ASN1_OBJECT * namingAuthorityId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864586"></a>

## NAMING_AUTHORITY_set0_authorityURL

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 895 · prototype

```
void NAMING_AUTHORITY_set0_authorityURL(NAMING_AUTHORITY * n,ASN1_IA5STRING * namingAuthorityUrl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864587"></a>

## NAMING_AUTHORITY_set0_authorityText

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 897 · prototype

```
void NAMING_AUTHORITY_set0_authorityText(NAMING_AUTHORITY * n,ASN1_STRING * namingAuthorityText)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864588"></a>

## ADMISSION_SYNTAX_get0_admissionAuthority

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 900 · prototype

```
const GENERAL_NAME * ADMISSION_SYNTAX_get0_admissionAuthority(const ADMISSION_SYNTAX * as)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864589"></a>

## ADMISSION_SYNTAX_set0_admissionAuthority

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 902 · prototype

```
void ADMISSION_SYNTAX_set0_admissionAuthority(ADMISSION_SYNTAX * as,GENERAL_NAME * aa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864590"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 904 · prototype

```
const STACK_OF(ADMISSIONS)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864591"></a>

## ADMISSION_SYNTAX_set0_contentsOfAdmissions

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 906 · prototype

```
void ADMISSION_SYNTAX_set0_contentsOfAdmissions(ADMISSION_SYNTAX * as,STACK_OF (ADMISSIONS)* a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864592"></a>

## ADMISSIONS_get0_admissionAuthority

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 908 · prototype

```
const GENERAL_NAME * ADMISSIONS_get0_admissionAuthority(const ADMISSIONS * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864593"></a>

## ADMISSIONS_set0_admissionAuthority

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 909 · prototype

```
void ADMISSIONS_set0_admissionAuthority(ADMISSIONS * a,GENERAL_NAME * aa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864594"></a>

## ADMISSIONS_get0_namingAuthority

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 910 · prototype

```
const NAMING_AUTHORITY * ADMISSIONS_get0_namingAuthority(const ADMISSIONS * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864595"></a>

## ADMISSIONS_set0_namingAuthority

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 911 · prototype

```
void ADMISSIONS_set0_namingAuthority(ADMISSIONS * a,NAMING_AUTHORITY * na)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864596"></a>

## ADMISSIONS_get0_professionInfos

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 912 · prototype

```
const PROFESSION_INFOS * ADMISSIONS_get0_professionInfos(const ADMISSIONS * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864597"></a>

## ADMISSIONS_set0_professionInfos

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 913 · prototype

```
void ADMISSIONS_set0_professionInfos(ADMISSIONS * a,PROFESSION_INFOS * pi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864598"></a>

## PROFESSION_INFO_get0_addProfessionInfo

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 914 · prototype

```
const ASN1_OCTET_STRING * PROFESSION_INFO_get0_addProfessionInfo(const PROFESSION_INFO * pi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864599"></a>

## PROFESSION_INFO_set0_addProfessionInfo

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 916 · prototype

```
void PROFESSION_INFO_set0_addProfessionInfo(PROFESSION_INFO * pi,ASN1_OCTET_STRING * aos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864600"></a>

## PROFESSION_INFO_get0_namingAuthority

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 918 · prototype

```
const NAMING_AUTHORITY * PROFESSION_INFO_get0_namingAuthority(const PROFESSION_INFO * pi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864601"></a>

## PROFESSION_INFO_set0_namingAuthority

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 920 · prototype

```
void PROFESSION_INFO_set0_namingAuthority(PROFESSION_INFO * pi,NAMING_AUTHORITY * na)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864602"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 922 · prototype

```
const STACK_OF(ASN1_STRING)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864603"></a>

## PROFESSION_INFO_set0_professionItems

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 924 · prototype

```
void PROFESSION_INFO_set0_professionItems(PROFESSION_INFO * pi,STACK_OF (ASN1_STRING)* as)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864604"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 926 · prototype

```
const STACK_OF(ASN1_OBJECT)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1864605"></a>

## PROFESSION_INFO_set0_professionOIDs

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 928 · prototype

```
void PROFESSION_INFO_set0_professionOIDs(PROFESSION_INFO * pi,STACK_OF (ASN1_OBJECT)* po)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864606"></a>

## PROFESSION_INFO_get0_registrationNumber

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 930 · prototype

```
const ASN1_PRINTABLESTRING * PROFESSION_INFO_get0_registrationNumber(const PROFESSION_INFO * pi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864607"></a>

## PROFESSION_INFO_set0_registrationNumber

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3.h, строка 932 · prototype

```
void PROFESSION_INFO_set0_registrationNumber(PROFESSION_INFO * pi,ASN1_PRINTABLESTRING * rn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864608"></a>

## ERR_load_X509V3_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/x509v3err.h, строка 21 · prototype

```
int ERR_load_X509V3_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864609"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Limits::MaxValence

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/limits.h, строка 25 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Limits::MaxValence()
```

AST · строки 25–25

```
25 Возвращает Far::VALENCE_LIMIT
```

<a id="sym-1864610"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Limits::MaxFaceSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/limits.h, строка 29 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Limits::MaxFaceSize()
```

AST · строки 29–29

```
29 Возвращает Far::VALENCE_LIMIT
```

<a id="sym-1864611"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::Parameterization

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/parameterization.h, строка 61 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::Parameterization(Sdc::SchemeType scheme,int faceSize)
```

Комментарий исходника

```
@brief Primary constructor with subdivision scheme and face size
```

<a id="sym-1864612"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::IsValid

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/parameterization.h, строка 64 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::IsValid() const
```

AST · строки 64–64

```
64 Возвращает (_faceSize > 0)
```

<a id="sym-1864613"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::Parameterization

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/parameterization.h, строка 67 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::Parameterization()
```

AST · строки 67–67

```
67 Инициализирует — : _type(0), _uDim(0), _faceSize(0)
67 Пустое тело функции.
```

<a id="sym-1864614"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::Parameterization

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/parameterization.h, строка 69 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::Parameterization(Parameterization const &)
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1864615"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::operator =

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/parameterization.h, строка 70 · prototype

```
Parameterization & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::operator =(Parameterization const &)
```

Явное объявление · строки 70–70

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1864616"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::~Parameterization

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/parameterization.h, строка 71 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::~Parameterization()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1864617"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::GetType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/parameterization.h, строка 81 · function

```
Type OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::GetType() const
```

AST · строки 81–81

```
81 Возвращает (Type) _type
```

<a id="sym-1864618"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::GetFaceSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/parameterization.h, строка 84 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::GetFaceSize() const
```

AST · строки 84–84

```
84 Возвращает _faceSize
```

<a id="sym-1864619"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::GetVertexCoord

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/parameterization.h, строка 102 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::GetVertexCoord(int vertexIndex,REAL uvCoord[2]) const
```

Комментарий исходника

```
@brief Returns the (u,v) coordinate of a given vertex
```

<a id="sym-1864620"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::GetEdgeCoord

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/parameterization.h, строка 106 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::GetEdgeCoord(int edgeIndex,REAL t,REAL uvCoord[2]) const
```

Комментарий исходника

```
@brief Returns the (u,v) coordinate at any point on a given edge
```

<a id="sym-1864621"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::GetCenterCoord

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/parameterization.h, строка 110 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::GetCenterCoord(REAL uvCoord[2]) const
```

Комментарий исходника

```
@brief Returns the (u,v) coordinate for the center of the face
```

<a id="sym-1864622"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::HasSubFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/parameterization.h, строка 132 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::HasSubFaces() const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864630)

Комментарий исходника

```
@brief Returns if Parameterization has been partitioned into sub-faces
```

<a id="sym-1864623"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::GetSubFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/parameterization.h, строка 136 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::GetSubFace(REAL const uvCoord[2]) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864631)

Комментарий исходника

```
@brief Returns the integer sub-face containing the given (u,v)
```

<a id="sym-1864624"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::ConvertCoordToSubFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/parameterization.h, строка 141 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::ConvertCoordToSubFace(REAL const uvCoord[2],REAL subFaceCoord[2]) const
```

Комментарий исходника

```
@brief Convert (u,v) to a sub-face (return value) and its local (u,v)
coordinate
```

<a id="sym-1864625"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::ConvertSubFaceToCoord

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/parameterization.h, строка 146 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::ConvertSubFaceToCoord(int subFace,REAL const subFaceCoord[2],REAL uvCoord[2]) const
```

Комментарий исходника

```
@brief Convert a sub-face and its local (u,v) coordinate to (u,v)
```

<a id="sym-1864626"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::ConvertCoordToNormalizedSubFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/parameterization.h, строка 152 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::ConvertCoordToNormalizedSubFace(REAL const uvCoord[2],REAL subFaceCoord[2]) const
```

Комментарий исходника

```
@brief Convert (u,v) to a sub-face (return value) and its normalized
(u,v) coordinate
```

<a id="sym-1864627"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::ConvertNormalizedSubFaceToCoord

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/parameterization.h, строка 157 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::ConvertNormalizedSubFaceToCoord(int subFace,REAL const subFaceCoord[2],REAL uvCoord[2]) const
```

Комментарий исходника

```
@brief Convert a sub-face and its normalized (u,v) coordinate to (u,v)
```

<a id="sym-1864628"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::convertCoordToSubFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/parameterization.h, строка 163 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::convertCoordToSubFace(bool normalized,REAL const uvCoord[2],REAL subFaceCoord[2]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864629"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::convertSubFaceToCoord

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/parameterization.h, строка 166 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::convertSubFaceToCoord(bool normalized,int subFace,REAL const subFaceCoord[2],REAL uvCoord[2]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864630"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::HasSubFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/parameterization.h, строка 179 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::HasSubFaces() const
```

AST · строки 179–181

```
180 Возвращает (_type == QUAD_SUBFACES)
```

<a id="sym-1864631"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::GetSubFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/parameterization.h, строка 185 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::GetSubFace(REAL const uvCoord[2]) const
```

AST · строки 185–193

```
187 Если (!HasSubFaces())
187   Возвращает 0
189 Объявляет — int uTile = (int) uvCoord[0];
190 Объявляет — int vTile = (int) uvCoord[1];
191 Возвращает (vTile + ((uvCoord[1] - (REAL) vTile) > 0.75f)) * _uDim + (uTile + ((uvCoord[0] - (REAL) uTile) > 0.75f))
```

<a id="sym-1864632"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::ConvertCoordToSubFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/parameterization.h, строка 198 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::ConvertCoordToSubFace(REAL const uvCoord[2],REAL subCoord[2]) const
```

AST · строки 198–201

```
200 Возвращает convertCoordToSubFace<REAL>(false, uvCoord, subCoord)
```

<a id="sym-1864633"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::ConvertSubFaceToCoord

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/parameterization.h, строка 204 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::ConvertSubFaceToCoord(int subFace,REAL const subCoord[2],REAL uvCoord[2]) const
```

AST · строки 204–207

```
206 Вызывает convertSubFaceToCoord<REAL>(false, subFace, subCoord, uvCoord)
```

<a id="sym-1864634"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::ConvertCoordToNormalizedSubFace

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/parameterization.h, строка 212 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::ConvertCoordToNormalizedSubFace(REAL const uvCoord[2],REAL subCoord[2]) const
```

AST · строки 212–215

```
214 Возвращает convertCoordToSubFace<REAL>(true, uvCoord, subCoord)
```

<a id="sym-1864635"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::ConvertNormalizedSubFaceToCoord

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/parameterization.h, строка 218 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Parameterization::ConvertNormalizedSubFaceToCoord(int subFace,REAL const subCoord[2],REAL uvCoord[2]) const
```

AST · строки 218–221

```
220 Вызывает convertSubFaceToCoord<REAL>(true, subFace, subCoord, uvCoord)
```

<a id="sym-1864636"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::RefinerSurfaceFactoryBase

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/refinerSurfaceFactory.h, строка 49 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::RefinerSurfaceFactoryBase(Far::TopologyRefiner const & mesh,Options const & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864637"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::~RefinerSurfaceFactoryBase

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/refinerSurfaceFactory.h, строка 52 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::~RefinerSurfaceFactoryBase()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1864638"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::GetMesh

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/refinerSurfaceFactory.h, строка 62 · function

```
Far::TopologyRefiner const & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::GetMesh() const
```

Границы Ctags · строки 62–62

```
62 Возвращает _mesh
```

<a id="sym-1864639"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::GetNumFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/refinerSurfaceFactory.h, строка 65 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::GetNumFaces() const
```

AST · строки 65–65

```
65 Возвращает _numFaces
```

<a id="sym-1864640"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::GetNumFVarChannels

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/refinerSurfaceFactory.h, строка 68 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::GetNumFVarChannels() const
```

AST · строки 68–68

```
68 Возвращает _numFVarChannels
```

<a id="sym-1864641"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::isFaceHole

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/refinerSurfaceFactory.h, строка 76 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::isFaceHole(Index faceIndex) const
```

Комментарий исходника

```
@cond PROTECTED

Virtual overrides to satisfy the SurfaceFactoryMeshAdapter interface:
```

<a id="sym-1864642"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::getFaceSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/refinerSurfaceFactory.h, строка 77 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::getFaceSize(Index faceIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864643"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::getFaceVertexIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/refinerSurfaceFactory.h, строка 79 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::getFaceVertexIndices(Index faceIndex,Index vertexIndices[]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864644"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::getFaceFVarValueIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/refinerSurfaceFactory.h, строка 81 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::getFaceFVarValueIndices(Index faceIndex,FVarID fvarID,Index fvarValueIndices[]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864645"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::populateFaceVertexDescriptor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/refinerSurfaceFactory.h, строка 84 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::populateFaceVertexDescriptor(Index faceIndex,int faceVertex,VertexDescriptor * vertexDescriptor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864646"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::getFaceVertexIncidentFaceVertexIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/refinerSurfaceFactory.h, строка 87 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::getFaceVertexIncidentFaceVertexIndices(Index faceIndex,int faceVertex,Index vertexIndices[]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864647"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::getFaceVertexIncidentFaceFVarValueIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/refinerSurfaceFactory.h, строка 90 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::getFaceVertexIncidentFaceFVarValueIndices(Index faceIndex,int faceVertex,FVarID fvarID,Index fvarValueIndices[]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864648"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::getFaceNeighborhoodVertexIndicesIfRegular

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/refinerSurfaceFactory.h, строка 95 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::getFaceNeighborhoodVertexIndicesIfRegular(Index faceIndex,Index vertexIndices[]) const
```

Комментарий исходника

```
Optional SurfaceFactoryMeshAdapter overrides for regular patches:
```

<a id="sym-1864649"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::getFaceNeighborhoodFVarValueIndicesIfRegular

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/refinerSurfaceFactory.h, строка 99 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::getFaceNeighborhoodFVarValueIndicesIfRegular(Index faceIndex,FVarID fvarID,Index fvarValueIndices[]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864650"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::getFaceVaryingChannel

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/refinerSurfaceFactory.h, строка 108 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::getFaceVaryingChannel(FVarID fvarID) const
```

Комментарий исходника

```

Internal supporting methods:
```

<a id="sym-1864651"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::getFaceVertexPointIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/refinerSurfaceFactory.h, строка 110 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::getFaceVertexPointIndices(Index faceIndex,int faceVertex,Index indices[],int vtxOrFVarChannel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864652"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::getFacePatchPointIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/refinerSurfaceFactory.h, строка 113 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactoryBase::getFacePatchPointIndices(Index faceIndex,Index indices[],int vtxOrFVarChannel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864653"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactory::RefinerSurfaceFactory

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/refinerSurfaceFactory.h, строка 142 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactory::RefinerSurfaceFactory(Far::TopologyRefiner const & mesh,Options const & options=Options ())
```

AST · строки 142–148

```
143 Инициализирует — : RefinerSurfaceFactoryBase(mesh, options), _localCache()
147 Вызывает SurfaceFactory::setInternalCache(&_localCache)
```

<a id="sym-1864654"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactory::~RefinerSurfaceFactory

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/refinerSurfaceFactory.h, строка 149 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::RefinerSurfaceFactory::~RefinerSurfaceFactory()
```

Явное объявление · строки 149–149

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1864655"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::PointDescriptor::PointDescriptor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 47 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::PointDescriptor::PointDescriptor()
```

AST · строки 47–47

```
47 Инициализирует — : size(0), stride(0)
47 Пустое тело функции.
```

<a id="sym-1864656"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::PointDescriptor::PointDescriptor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 48 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::PointDescriptor::PointDescriptor(int n)
```

AST · строки 48–48

```
48 Инициализирует — : size(n), stride(n)
48 Пустое тело функции.
```

<a id="sym-1864657"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::PointDescriptor::PointDescriptor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 49 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::PointDescriptor::PointDescriptor(int n,int m)
```

AST · строки 49–49

```
49 Инициализирует — : size(n), stride(m)
49 Пустое тело функции.
```

<a id="sym-1864658"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::IsValid

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 69 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::IsValid() const
```

Возвращает результат _data.isValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает _data.isValid()
```

<a id="sym-1864659"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::Clear

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 72 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::Clear()
```

Передаёт управление _data.reinitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–72

```
72 Вызывает _data.reinitialize()
```

<a id="sym-1864660"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::Surface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 75 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::Surface()
```

Комментарий исходника

```
@brief Default construction produces an invalid instance
```

<a id="sym-1864661"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::Surface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 77 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::Surface(Surface const & src)
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1864662"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::operator =

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 78 · prototype

```
Surface & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::operator =(Surface const & src)
```

Явное объявление · строки 78–78

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1864663"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::~Surface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 79 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::~Surface()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1864664"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::GetParameterization

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 89 · function

```
Parameterization OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::GetParameterization() const
```

Возвращает результат _data.getParam без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает _data.getParam()
```

<a id="sym-1864665"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::GetFaceSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 92 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::GetFaceSize() const
```

AST · строки 92–92

```
92 Возвращает GetParameterization().GetFaceSize()
```

<a id="sym-1864666"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::IsRegular

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 95 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::IsRegular() const
```

Возвращает результат _data.isRegular без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает _data.isRegular()
```

<a id="sym-1864667"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::IsLinear

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 98 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::IsLinear() const
```

Возвращает результат _data.isLinear без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает _data.isLinear()
```

<a id="sym-1864668"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::GetNumControlPoints

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 120 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::GetNumControlPoints() const
```

Возвращает результат _data.getNumCVs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает _data.getNumCVs()
```

<a id="sym-1864669"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::GetControlPointIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 123 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::GetControlPointIndices(Index meshPointIndices[]) const
```

Комментарий исходника

```
@brief Identify indices of control points in the mesh
```

<a id="sym-1864670"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::GatherControlPoints

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 135 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::GatherControlPoints(REAL_MESH const meshPoints[],PointDescriptor const & meshPointDesc,REAL controlPoints[],PointDescriptor const & controlPointDesc) const
```

Комментарий исходника

```
@brief Gather control points in a local array

@tparam REAL_MESH        Floating point precision of mesh points

@param  meshPoints       Input array of mesh point data
@param  meshPointDesc    The size and stride of mesh point data
@param  controlPoints    Output array of control point data
@param  controlPointDesc The size and stride of control point data
```

<a id="sym-1864671"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::BoundControlPoints

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 141 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::BoundControlPoints(REAL const controlPoints[],PointDescriptor const & controlPointDesc,REAL minExtent[],REAL maxExtent[]) const
```

Комментарий исходника

```
@brief Compute bounds of control points from a local array
```

<a id="sym-1864672"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::BoundControlPointsFromMesh

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 147 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::BoundControlPointsFromMesh(REAL const meshPoints[],PointDescriptor const & meshPointDesc,REAL minExtent[],REAL maxExtent[]) const
```

Комментарий исходника

```
@brief Compute bounds of control points from the mesh data
```

<a id="sym-1864673"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::GetNumPatchPoints

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 162 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::GetNumPatchPoints() const
```

Комментарий исходника

```
@brief Return the number of patch points representing the Surface
```

<a id="sym-1864674"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::PreparePatchPoints

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 182 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::PreparePatchPoints(REAL const meshPoints[],PointDescriptor const & meshPointDesc,REAL patchPoints[],PointDescriptor const & patchPointDesc) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864703)

Комментарий исходника

```

@brief Prepare patch points in a local array for evaluation

The patch points consist of the control points plus any additional
points derived from them that may be required to represent the
limit surface as one or more parametric patches.

@param  meshPoints     Input array of mesh point data
@param  meshPointDesc  The size and stride of mesh point data
@param  patchPoints    Output array of patch point data
@param  patchPointDesc The size and stride of patch point data

Note that this method requires the mesh data be in a contiguous
array. If a large data set is fragmented into blocks or pages, this
method cannot be used. The control points will need to be gathered
explicitly as the subset of patch points, after which the method to
compute the remaining patch points can be used.
```

<a id="sym-1864675"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::ComputePatchPoints

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 196 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::ComputePatchPoints(REAL patchPoints[],PointDescriptor const & patchPointDesc) const
```

Комментарий исходника

```
@brief Compute all patch points following the control points

For cases where the control points have already been gathered into
an array allocated for the patch points, the remaining patch points
will be computed.

@param  patchPoints    Array of patch point data to be modified
@param  patchPointDesc The size and stride of patch point data
```

<a id="sym-1864676"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::Evaluate

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 210 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::Evaluate(REAL const uv[2],REAL const patchPoints[],PointDescriptor const & pointDesc,REAL P[]) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864705)

Комментарий исходника

```
@brief Evaluation of position
```

<a id="sym-1864677"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::Evaluate

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 215 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::Evaluate(REAL const uv[2],REAL const patchPoints[],PointDescriptor const & pointDesc,REAL P[],REAL Du[],REAL Dv[]) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864706)

Комментарий исходника

```
@brief Overload of evaluation for 1st derivatives
```

<a id="sym-1864678"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::Evaluate

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 220 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::Evaluate(REAL const uv[2],REAL const patchPoints[],PointDescriptor const & pointDesc,REAL P[],REAL Du[],REAL Dv[],REAL Duu[],REAL Duv[],REAL Dvv[]) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864707)

Комментарий исходника

```
@brief Overload of evaluation for 2nd derivatives
```

<a id="sym-1864679"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::EvaluateStencil

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 241 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::EvaluateStencil(REAL const uv[2],REAL sP[]) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864709)

Комментарий исходника

```
@brief Evaluation of the limit stencil for position
```

<a id="sym-1864680"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::EvaluateStencil

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 244 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::EvaluateStencil(REAL const uv[2],REAL sP[],REAL sDu[],REAL sDv[]) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864710)

Комментарий исходника

```
@brief Overload of limit stencil evaluation for 1st derivatives
```

<a id="sym-1864681"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::EvaluateStencil

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 248 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::EvaluateStencil(REAL const uv[2],REAL sP[],REAL sDu[],REAL sDv[],REAL sDuu[],REAL sDuv[],REAL sDvv[]) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864711)

Комментарий исходника

```
@brief Overload of limit stencil evaluation for 2nd derivatives
```

<a id="sym-1864682"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::ApplyStencil

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 253 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::ApplyStencil(REAL const stencil[],REAL const controlPoints[],PointDescriptor const &,REAL result[]) const
```

Комментарий исходника

```
@brief Apply a single stencil to control points from a local array
```

<a id="sym-1864683"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::ApplyStencilFromMesh

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 258 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::ApplyStencilFromMesh(REAL const stencil[],REAL const meshPoints[],PointDescriptor const &,REAL result[]) const
```

Комментарий исходника

```
@brief Apply a single stencil to control points from the mesh data
```

<a id="sym-1864684"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evaluateDerivs

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 268 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evaluateDerivs(REAL const uv[2],REAL const patchPoints[],PointDescriptor const &,REAL * derivs[]) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 361](symbols-1865.md#sym-1864705) · [строка 371](symbols-1865.md#sym-1864706) · [строка 382](symbols-1865.md#sym-1864707)

<a id="sym-1864685"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evalRegularDerivs

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 270 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evalRegularDerivs(REAL const uv[2],REAL const patchPoints[],PointDescriptor const &,REAL * derivs[]) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 346](symbols-1865.md#sym-1864704)

<a id="sym-1864686"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evalIrregularDerivs

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 272 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evalIrregularDerivs(REAL const uv[2],REAL const patchPoints[],PointDescriptor const &,REAL * derivs[]) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 350](symbols-1865.md#sym-1864704)

<a id="sym-1864687"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evalMultiLinearDerivs

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 274 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evalMultiLinearDerivs(REAL const uv[2],REAL const patchPoints[],PointDescriptor const &,REAL * derivs[]) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 348](symbols-1865.md#sym-1864704)

<a id="sym-1864688"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evalRegularBasis

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 277 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evalRegularBasis(REAL const uv[2],REAL * wDeriv[]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864689"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evalIrregularBasis

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 278 · prototype

```
IndexArray OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evalIrregularBasis(REAL const uv[2],REAL * wDeriv[]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864690"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evalMultiLinearBasis

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 279 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evalMultiLinearBasis(REAL const uv[2],REAL * wDeriv[]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864691"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evaluateStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 281 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evaluateStencils(REAL const uv[2],REAL * sDeriv[]) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864708)

<a id="sym-1864692"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evalRegularStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 282 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evalRegularStencils(REAL const uv[2],REAL * sDeriv[]) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 390](symbols-1865.md#sym-1864708)

<a id="sym-1864693"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evalIrregularStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 283 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evalIrregularStencils(REAL const uv[2],REAL * sDeriv[]) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 394](symbols-1865.md#sym-1864708)

<a id="sym-1864694"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evalMultiLinearStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 284 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evalMultiLinearStencils(REAL const uv[2],REAL * sDeriv[]) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 392](symbols-1865.md#sym-1864708)

<a id="sym-1864695"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::computeLinearPatchPoints

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 287 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::computeLinearPatchPoints(REAL p[],PointDescriptor const &) const
```

Комментарий исходника

```
Internal methods to compute patch points:
```

<a id="sym-1864696"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::computeIrregularPatchPoints

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 288 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::computeIrregularPatchPoints(REAL p[],PointDescriptor const &) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 321](symbols-1865.md#sym-1864702)

<a id="sym-1864697"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::getRegPatchType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 291 · function

```
unsigned char OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::getRegPatchType() const
```

Возвращает результат _data.getRegPatchType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–291

```
291 Возвращает _data.getRegPatchType()
```

<a id="sym-1864698"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::getRegPatchMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 292 · function

```
unsigned char OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::getRegPatchMask() const
```

Возвращает результат _data.getRegPatchMask без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–292

```
292 Возвращает _data.getRegPatchMask()
```

<a id="sym-1864699"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::getIrregPatch

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 294 · prototype

```
internal::IrregularPatchType const & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::getIrregPatch() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864700"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::getSurfaceData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 300 · function

```
internal::SurfaceData & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::getSurfaceData()
```

Границы Ctags · строки 300–300

```
300 Возвращает _data
```

<a id="sym-1864701"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::getSurfaceData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 301 · function

```
internal::SurfaceData const & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::getSurfaceData() const
```

Границы Ctags · строки 301–301

```
301 Возвращает _data
```

<a id="sym-1864702"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::ComputePatchPoints

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 314 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::ComputePatchPoints(REAL points[],PointDescriptor const & pointDesc) const
```

AST · строки 314–324

```
317 Если (!IsRegular())
318   Если (IsLinear())
319     Вызывает computeLinearPatchPoints(points, pointDesc)
320   Иначе
321     Вызывает computeIrregularPatchPoints(points, pointDesc)
```

<a id="sym-1864703"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::PreparePatchPoints

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 328 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::PreparePatchPoints(REAL const meshPoints[],PointDescriptor const & meshPointDesc,REAL patchPoints[],PointDescriptor const & patchPointDesc) const
```

AST · строки 328–334

```
332 Вызывает GatherControlPoints(meshPoints, meshPointDesc, patchPoints, patchPointDesc)
333 Вызывает ComputePatchPoints(patchPoints, patchPointDesc)
```

<a id="sym-1864704"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evaluateDerivs

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 341 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evaluateDerivs(REAL const uv[2],REAL const patchPoints[],PointDescriptor const & pointDesc,REAL * derivatives[]) const
```

AST · строки 341–352

```
345 Если (IsRegular())
346   Вызывает evalRegularDerivs(uv, patchPoints, pointDesc, derivatives)
347 Иначе
347   Если (IsLinear())
348     Вызывает evalMultiLinearDerivs(uv, patchPoints, pointDesc, derivatives)
349   Иначе
350     Вызывает evalIrregularDerivs(uv, patchPoints, pointDesc, derivatives)
```

<a id="sym-1864705"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::Evaluate

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 355 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::Evaluate(REAL const uv[2],REAL const patchPoints[],PointDescriptor const & pointDesc,REAL P[]) const
```

AST · строки 355–362

```
360 Объявляет — REAL * derivatives[6] = { P, 0, 0, 0, 0, 0 };
361 Вызывает evaluateDerivs(uv, patchPoints, pointDesc, derivatives)
```

<a id="sym-1864706"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::Evaluate

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 365 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::Evaluate(REAL const uv[2],REAL const patchPoints[],PointDescriptor const & pointDesc,REAL P[],REAL Du[],REAL Dv[]) const
```

AST · строки 365–372

```
370 Объявляет — REAL * derivatives[6] = { P, Du, Dv, 0, 0, 0 };
371 Вызывает evaluateDerivs(uv, patchPoints, pointDesc, derivatives)
```

<a id="sym-1864707"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::Evaluate

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 375 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::Evaluate(REAL const uv[2],REAL const patchPoints[],PointDescriptor const & pointDesc,REAL P[],REAL Du[],REAL Dv[],REAL Duu[],REAL Duv[],REAL Dvv[]) const
```

AST · строки 375–383

```
381 Объявляет — REAL * derivatives[6] = { P, Du, Dv, Duu, Duv, Dvv };
382 Вызывает evaluateDerivs(uv, patchPoints, pointDesc, derivatives)
```

<a id="sym-1864708"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evaluateStencils

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 387 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::evaluateStencils(REAL const uv[2],REAL * sDeriv[]) const
```

AST · строки 387–396

```
389 Если (IsRegular())
390   Возвращает evalRegularStencils(uv, sDeriv)
391 Иначе
391   Если (IsLinear())
392     Возвращает evalMultiLinearStencils(uv, sDeriv)
393   Иначе
394     Возвращает evalIrregularStencils(uv, sDeriv)
```

<a id="sym-1864709"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::EvaluateStencil

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 399 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::EvaluateStencil(REAL const uv[2],REAL sP[]) const
```

AST · строки 399–403

```
401 Объявляет — REAL * derivativeStencils[6] = { sP, 0, 0, 0, 0, 0 };
402 Возвращает evaluateStencils(uv, derivativeStencils)
```

<a id="sym-1864710"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::EvaluateStencil

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 406 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::EvaluateStencil(REAL const uv[2],REAL sP[],REAL sDu[],REAL sDv[]) const
```

AST · строки 406–411

```
409 Объявляет — REAL * derivativeStencils[6] = { sP, sDu, sDv, 0, 0, 0 };
410 Возвращает evaluateStencils(uv, derivativeStencils)
```

<a id="sym-1864711"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::EvaluateStencil

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surface.h, строка 414 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Surface::EvaluateStencil(REAL const uv[2],REAL sP[],REAL sDu[],REAL sDv[],REAL sDuu[],REAL sDuv[],REAL sDvv[]) const
```

AST · строки 414–420

```
418 Объявляет — REAL * derivativeStencils[6] = { sP, sDu, sDv, sDuu, sDuv, sDvv };
419 Возвращает evaluateStencils(uv, derivativeStencils)
```

<a id="sym-1864712"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::SurfaceData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 35 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::SurfaceData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1864713"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::SurfaceData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 36 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::SurfaceData(SurfaceData const & src)
```

AST · строки 36–36

```
36 Записывает в *this значение src
```

<a id="sym-1864714"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::operator =

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 37 · prototype

```
SurfaceData & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::operator =(SurfaceData const & src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864715"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::~SurfaceData

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 38 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::~SurfaceData()
```

Передаёт управление invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–38

```
38 Вызывает invalidate()
```

<a id="sym-1864716"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::getNumCVs

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 44 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::getNumCVs() const
```

AST · строки 44–44

```
44 Возвращает (int)_cvIndices.GetSize()
```

<a id="sym-1864717"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::getCVIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 45 · function

```
Index const * OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::getCVIndices() const
```

AST · строки 45–45

```
45 Возвращает &_cvIndices[0]
```

<a id="sym-1864718"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::getParam

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 47 · function

```
Parameterization OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::getParam() const
```

AST · строки 47–47

```
47 Возвращает _param
```

<a id="sym-1864719"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::isValid

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 48 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::isValid() const
```

AST · строки 48–48

```
48 Возвращает _isValid
```

<a id="sym-1864720"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::isDouble

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 49 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::isDouble() const
```

AST · строки 49–49

```
49 Возвращает _isDouble
```

<a id="sym-1864721"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::isRegular

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 50 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::isRegular() const
```

AST · строки 50–50

```
50 Возвращает _isRegular
```

<a id="sym-1864722"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::isLinear

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 51 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::isLinear() const
```

AST · строки 51–51

```
51 Возвращает _isLinear
```

<a id="sym-1864723"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::getRegPatchType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 52 · function

```
unsigned char OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::getRegPatchType() const
```

AST · строки 52–52

```
52 Возвращает _regPatchType
```

<a id="sym-1864724"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::getRegPatchMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 53 · function

```
unsigned char OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::getRegPatchMask() const
```

AST · строки 53–53

```
53 Возвращает _regPatchMask
```

<a id="sym-1864725"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::hasIrregPatch

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 59 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::hasIrregPatch() const
```

Результат определяет оператор != для левого операнда _irregPatch и правого операнда 0.

AST · строки 59–59

```
59 Возвращает _irregPatch != 0
```

<a id="sym-1864726"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::getIrregPatch

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 60 · function

```
IrregPatchType const & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::getIrregPatch() const
```

Границы Ctags · строки 60–60

```
60 Возвращает *_irregPatch
```

<a id="sym-1864727"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::getIrregPatchPtr

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 61 · function

```
IrregPatchPtr OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::getIrregPatchPtr() const
```

AST · строки 61–61

```
61 Возвращает _irregPatch
```

<a id="sym-1864728"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::invalidate

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 65 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::invalidate()
```

Комментарий исходника

```
Modifiers used by SurfaceFactory to assemble a Surface:
```

<a id="sym-1864729"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::reinitialize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 66 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::reinitialize()
```

AST · строки 66–66

```
66 Если (isValid())
66   Вызывает invalidate()
```

<a id="sym-1864730"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::getCVIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 68 · function

```
Index * OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::getCVIndices()
```

AST · строки 68–68

```
68 Возвращает &_cvIndices[0]
```

<a id="sym-1864731"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::resizeCVs

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 69 · function

```
Index * OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::resizeCVs(int size)
```

AST · строки 69–72

```
70 Вызывает _cvIndices.SetSize(size)
71 Возвращает &_cvIndices[0]
```

<a id="sym-1864732"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::setParam

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 74 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::setParam(Parameterization p)
```

Выполняет присваивание _param из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–74

```
74 Записывает в _param значение p
```

<a id="sym-1864733"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::setValid

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 75 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::setValid(bool on)
```

Выполняет присваивание _isValid из on. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–75

```
75 Записывает в _isValid значение on
```

<a id="sym-1864734"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::setDouble

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 76 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::setDouble(bool on)
```

Выполняет присваивание _isDouble из on. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–76

```
76 Записывает в _isDouble значение on
```

<a id="sym-1864735"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::setRegular

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 77 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::setRegular(bool on)
```

Выполняет присваивание _isRegular из on. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–77

```
77 Записывает в _isRegular значение on
```

<a id="sym-1864736"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::setLinear

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 78 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::setLinear(bool on)
```

Выполняет присваивание _isLinear из on. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–78

```
78 Записывает в _isLinear значение on
```

<a id="sym-1864737"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::setRegPatchType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 79 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::setRegPatchType(int t)
```

AST · строки 79–79

```
79 Записывает в _regPatchType значение (unsigned char) t
```

<a id="sym-1864738"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::setRegPatchMask

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 80 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::setRegPatchMask(int m)
```

AST · строки 80–80

```
80 Записывает в _regPatchMask значение (unsigned char) m
```

<a id="sym-1864739"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::setIrregPatchPtr

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceData.h, строка 82 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::internal::SurfaceData::setIrregPatchPtr(IrregPatchPtr const & ptr)
```

Выполняет присваивание _irregPatch из ptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–82

```
82 Записывает в _irregPatch значение ptr
```

<a id="sym-1864740"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::Options

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 101 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::Options()
```

AST · строки 101–102

```
101 Инициализирует — : _dfltFVarID(-1), _externCache(0), _enableCache(true), _approxLevelSmooth(2), _approxLevelSharp(6)
102 Пустое тело функции.
```

<a id="sym-1864741"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::SetDefaultFVarID

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 106 · prototype

```
Options & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::SetDefaultFVarID(FVarID id)
```

[Разбор связанной реализации](symbols-1865.md#sym-1864786)

Комментарий исходника

```
@brief Assign the default face-varying ID (none assigned by
default)
```

<a id="sym-1864742"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::GetDefaultFVarID

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 108 · function

```
FVarID OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::GetDefaultFVarID() const
```

AST · строки 108–108

```
108 Возвращает _dfltFVarID
```

<a id="sym-1864743"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::EnableCaching

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 111 · prototype

```
Options & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::EnableCaching(bool on)
```

[Разбор связанной реализации](symbols-1865.md#sym-1864787)

Комментарий исходника

```
@brief Enable or disable caching (default is true):
```

<a id="sym-1864744"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::IsCachingEnabled

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 113 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::IsCachingEnabled() const
```

AST · строки 113–113

```
113 Возвращает _enableCache
```

<a id="sym-1864745"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::SetExternalCache

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 116 · prototype

```
Options & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::SetExternalCache(SurfaceFactoryCache * c)
```

[Разбор связанной реализации](symbols-1865.md#sym-1864788)

Комментарий исходника

```
@brief Assign an external cache to override the internal
```

<a id="sym-1864746"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::GetExternalCache

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 118 · function

```
SurfaceFactoryCache * OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::GetExternalCache() const
```

AST · строки 118–118

```
118 Возвращает _externCache
```

<a id="sym-1864747"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::SetApproxLevelSmooth

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 123 · prototype

```
Options & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::SetApproxLevelSmooth(int level)
```

[Разбор связанной реализации](symbols-1865.md#sym-1864789)

Комментарий исходника

```
Set refinement levels used to approximate the limit surface
for smooth and sharp features (reasonable defaults assigned):
@brief Assign maximum refinement level for smooth features
```

<a id="sym-1864748"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::GetApproxLevelSmooth

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 125 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::GetApproxLevelSmooth() const
```

AST · строки 125–125

```
125 Возвращает _approxLevelSmooth
```

<a id="sym-1864749"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::SetApproxLevelSharp

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 128 · prototype

```
Options & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::SetApproxLevelSharp(int level)
```

[Разбор связанной реализации](symbols-1865.md#sym-1864790)

Комментарий исходника

```
@brief Assign maximum refinement level for sharp features
```

<a id="sym-1864750"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::GetApproxLevelSharp

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 130 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::GetApproxLevelSharp() const
```

AST · строки 130–130

```
130 Возвращает _approxLevelSharp
```

<a id="sym-1864751"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::GetSchemeType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 153 · function

```
Sdc::SchemeType OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::GetSchemeType() const
```

AST · строки 153–153

```
153 Возвращает _subdivScheme
```

<a id="sym-1864752"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::GetSchemeOptions

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 156 · function

```
Sdc::Options OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::GetSchemeOptions() const
```

AST · строки 156–156

```
156 Возвращает _subdivOptions
```

<a id="sym-1864753"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::FaceHasLimitSurface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 183 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::FaceHasLimitSurface(Index faceIndex) const
```

Комментарий исходника

```
@brief Return if a specified face has a limit surface

This method determines if a face has an associated limit surface,
and so supports initialization of Surface for evaluation. This
is usually the case, except when the face is tagged as a hole, or
due to the use of uncommon boundary interpolation options (i.e.
Sdc::Options::VTX_BOUNDARY_NONE). The test of a hole is trivial,
but the boundary test is not when such uncommon options are used.
```

<a id="sym-1864754"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::GetFaceParameterization

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 191 · prototype

```
Parameterization OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::GetFaceParameterization(Index faceIndex) const
```

Комментарий исходника

```
@brief Return the Parameterization of a face with a limit surface

This method simply returns the Parameterization of the specified
face. It is presumed the face has an existing limit surface and
so is a quick and simple accessor.
```

<a id="sym-1864755"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::InitVertexSurface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 225 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::InitVertexSurface(Index faceIndex,Surface<REAL> * surface) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864791)

Комментарий исходника

```
@brief Initialize a Surface for vertex data

@param  faceIndex Index of face with limit surface of interest
@param  surface   Surface to initialize for vertex data
@return           True if the face has a limit surface and it was
successfully constructed
```

<a id="sym-1864756"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::InitVaryingSurface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 235 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::InitVaryingSurface(Index faceIndex,Surface<REAL> * surface) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864792)

Комментарий исходника

```
@brief Initialize a Surface for varying data

@param  faceIndex Index of face with limit surface of interest
@param  surface   Surface to initialize for varying data
@return           True if the face has a limit surface and it was
successfully constructed
```

<a id="sym-1864757"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::InitFaceVaryingSurface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 250 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::InitFaceVaryingSurface(Index faceIndex,Surface<REAL> * surface) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864794)

Комментарий исходника

```
@brief Initialize a Surface for the default face-varying data

For this variant, no explicit face-varying ID is specified. The
default is determined from the Options with which the SurfaceFactory
was created (assignment of that default is required).

@param  faceIndex Index of face with limit surface of interest
@param  surface   Surface to initialize for face-varying data
@return           True if the face has a limit surface, the default
face-varying ID was valid, and its Surface was
successfully constructed
```

<a id="sym-1864758"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::InitFaceVaryingSurface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 262 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::InitFaceVaryingSurface(Index faceIndex,Surface<REAL> * surface,FVarID fvarID) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864793)

Комментарий исходника

```
@brief Initialize a Surface for specified face-varying data

@param  faceIndex Index of face with limit surface of interest
@param  surface   Surface to initialize for face-varying data
@param  fvarID    Identifier of a specific set of face-varying data
@return           True if the face has a limit surface, the given
face-varying ID was valid, and its Surface was
successfully constructed
```

<a id="sym-1864759"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::InitSurfaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 291 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::InitSurfaces(Index faceIndex,Surface<REAL> * vtxSurface,Surface<REAL> * fvarSurfaces,FVarID const fvarIDs[]=0,int fvarCount=0,Surface<REAL> * varSurface=0) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864795)

Комментарий исходника

```

@brief Initialize multiple Surfaces at once

This method initializes multiple Surfaces at once -- for any
combination of the three different data interpolation types.
Its use is recommended when two are more surfaces are known to
be non-linear, which will avoid the repeated effort if each
Surface is individually initialized.

Arguments are ordered here to satisfy common cases easily with
the use of optional arguments for less common cases.

@param  faceIndex    Index of face with limit surfaces of interest
@param  vtxSurface   Surface to initialize for vertex data
@param  fvarSurfaces Surface array to initialize for face-varying data
@param  fvarIDs      Array of face-varying IDs corresponding to the
face-varying Surfaces to be initialized
(optional -- defaults to an integer sequence
[0 .. fvarCount-1] if absent)
@param  fvarCount    Size of array of face-varying Surfaces (optional)
@param  varSurface   Surface to initialize for varying data (optional)
@return              True if the face has a limit surface, any given
face-varying IDs were valid, and all Surfaces
were successfully constructed.
```

<a id="sym-1864760"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::CreateVertexSurface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 308 · prototype

```
Surface<REAL> * OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::CreateVertexSurface(Index faceIndex) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864796)

Комментарий исходника

```
@brief Construct a Surface for vertex data
```

<a id="sym-1864761"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::CreateVaryingSurface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 312 · prototype

```
Surface<REAL> * OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::CreateVaryingSurface(Index faceIndex) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864797)

Комментарий исходника

```
@brief Construct a Surface for varying data
```

<a id="sym-1864762"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::CreateFaceVaryingSurface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 316 · prototype

```
Surface<REAL> * OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::CreateFaceVaryingSurface(Index faceIndex) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864799)

Комментарий исходника

```
@brief Construct a Surface for the default face-varying data
```

<a id="sym-1864763"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::CreateFaceVaryingSurface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 320 · prototype

```
Surface<REAL> * OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::CreateFaceVaryingSurface(Index faceIndex,FVarID id) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864798)

Комментарий исходника

```
@brief Construct a Surface for specified face-varying data
```

<a id="sym-1864764"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::SurfaceFactory

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 341 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::SurfaceFactory(Sdc::SchemeType schemeType,Sdc::Options const & schemeOptions,Options const & limitOptions)
```

Комментарий исходника

```

@brief Constructor to be used by subclasses

Construction requires specification of the subdivision scheme and
options associated with the mesh (as is the case with other classes
in Far). These will typically reflect the settings in the mesh but
can also be used to override them -- as determined by the subclass.
Common uses of overrides are to assign a subdivision scheme to a
simple polygonal mesh, or to change the face-varying interpolation
for the faster linear interpolation of UVs.
```

<a id="sym-1864765"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::setInternalCache

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 346 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::setInternalCache(SurfaceFactoryCache * cache)
```

Комментарий исходника

```
@brief Subclass to identify an internal cache for use by base class
```

<a id="sym-1864766"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::SurfaceFactory

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 348 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::SurfaceFactory(SurfaceFactory const &)
```

Явное объявление · строки 348–348

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1864767"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::operator =

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 349 · prototype

```
SurfaceFactory & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::operator =(SurfaceFactory const &)
```

Явное объявление · строки 349–349

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1864768"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::setSubdivisionOptions

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 354 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::setSubdivisionOptions(Sdc::SchemeType,Sdc::Options const & options)
```

Комментарий исходника

```
Supporting internal methods:
```

<a id="sym-1864769"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::setFactoryOptions

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 355 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::setFactoryOptions(Options const & factoryOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864770"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::faceHasLimitSimple

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 357 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::faceHasLimitSimple(Index faceIndex,int faceSize) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864771"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::faceHasLimitNeighborhood

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 359 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::faceHasLimitNeighborhood(Index faceIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864772"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::faceHasLimitNeighborhood

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 360 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::faceHasLimitNeighborhood(FaceTopology const & faceTopology) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864773"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::populateAllSurfaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 364 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::populateAllSurfaces(Index faceIndex,SurfaceSet * sSetPtr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864774"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::populateLinearSurfaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 365 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::populateLinearSurfaces(Index faceIndex,SurfaceSet * sSetPtr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864775"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::populateNonLinearSurfaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 366 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::populateNonLinearSurfaces(Index faceIndex,SurfaceSet * sSetPtr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864776"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::initSurfaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 368 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::initSurfaces(Index faceIndex,internal::SurfaceData * vtxSurface,internal::SurfaceData * varSurface,internal::SurfaceData * fvarSurfaces,int fvarCount,FVarID const fvarIDs[]) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 467](symbols-1865.md#sym-1864791) · [строка 473](symbols-1865.md#sym-1864792) · [строка 479](symbols-1865.md#sym-1864793) · [строка 485](symbols-1865.md#sym-1864794)

<a id="sym-1864777"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::isFaceNeighborhoodRegular

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 375 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::isFaceNeighborhoodRegular(Index faceIndex,FVarID const * fvarPtrOrVtx,Index indices[]) const
```

Комментарий исходника

```
Methods to assemble topology and corresponding indices for entire face:
```

<a id="sym-1864778"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::initFaceNeighborhoodTopology

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 379 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::initFaceNeighborhoodTopology(Index faceIndex,FaceTopology * topology) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864779"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::gatherFaceNeighborhoodTopology

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 382 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::gatherFaceNeighborhoodTopology(Index faceIndex,FaceTopology * topology) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864780"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::gatherFaceNeighborhoodIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 385 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::gatherFaceNeighborhoodIndices(Index faceIndex,FaceTopology const & topology,FVarID const * fvarPtrOrVtx,Index indices[]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864781"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::assignLinearSurface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 393 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::assignLinearSurface(SurfaceType * surfacePtr,Index faceIndex,FVarID const * fvarPtrOrVtx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864782"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::assignRegularSurface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 397 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::assignRegularSurface(SurfaceType * surfacePtr,Index const surfacePatchPoints[]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864783"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::assignRegularSurface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 400 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::assignRegularSurface(SurfaceType * surfacePtr,FaceSurface const & surfaceDescription) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864784"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::assignIrregularSurface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 403 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::assignIrregularSurface(SurfaceType * surfacePtr,FaceSurface const & surfaceDescription) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864785"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::copyNonLinearSurface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 406 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::copyNonLinearSurface(SurfaceType * surfacePtr,SurfaceType const & surfaceSource,FaceSurface const & surfaceDescription) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864786"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::SetDefaultFVarID

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 435 · function

```
SurfaceFactory::Options & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::SetDefaultFVarID(FVarID id)
```

Границы Ctags · строки 435–438

```
436 Записывает в _dfltFVarID значение id
437 Возвращает *this
```

<a id="sym-1864787"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::EnableCaching

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 440 · function

```
SurfaceFactory::Options & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::EnableCaching(bool on)
```

Границы Ctags · строки 440–443

```
441 Записывает в _enableCache значение on
442 Возвращает *this
```

<a id="sym-1864788"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::SetExternalCache

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 445 · function

```
SurfaceFactory::Options & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::SetExternalCache(SurfaceFactoryCache * c)
```

Границы Ctags · строки 445–448

```
446 Записывает в _externCache значение c
447 Возвращает *this
```

<a id="sym-1864789"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::SetApproxLevelSmooth

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 450 · function

```
SurfaceFactory::Options & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::SetApproxLevelSmooth(int level)
```

Границы Ctags · строки 450–453

```
451 Записывает в _approxLevelSmooth значение (unsigned char) level
452 Возвращает *this
```

<a id="sym-1864790"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::SetApproxLevelSharp

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 455 · function

```
SurfaceFactory::Options & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::Options::SetApproxLevelSharp(int level)
```

Границы Ctags · строки 455–458

```
456 Записывает в _approxLevelSharp значение (unsigned char) level
457 Возвращает *this
```

<a id="sym-1864791"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::InitVertexSurface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 465 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::InitVertexSurface(Index face,Surface<REAL> * s) const
```

AST · строки 465–468

```
467 Возвращает initSurfaces(face, &s->getSurfaceData(), 0, 0, 0, 0)
```

<a id="sym-1864792"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::InitVaryingSurface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 471 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::InitVaryingSurface(Index face,Surface<REAL> * s) const
```

AST · строки 471–474

```
473 Возвращает initSurfaces(face, 0, &s->getSurfaceData(), 0, 0, 0)
```

<a id="sym-1864793"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::InitFaceVaryingSurface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 477 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::InitFaceVaryingSurface(Index face,Surface<REAL> * s,FVarID fvarID) const
```

AST · строки 477–480

```
479 Возвращает initSurfaces(face, 0, 0, &s->getSurfaceData(), 1, &fvarID)
```

<a id="sym-1864794"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::InitFaceVaryingSurface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 483 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::InitFaceVaryingSurface(Index face,Surface<REAL> * s) const
```

AST · строки 483–486

```
484 Объявляет — FVarID dfltID = _factoryOptions.GetDefaultFVarID();
485 Возвращает initSurfaces(face, 0, 0, &s->getSurfaceData(), 1, &dfltID)
```

<a id="sym-1864795"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::InitSurfaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 490 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::InitSurfaces(Index faceIndex,Surface<REAL> * vtxSurface,Surface<REAL> * fvarSurfaces,FVarID const fvarIDs[],int fvarCount,Surface<REAL> * varSurface) const
```

AST · строки 490–503

```
494 Объявляет — bool useDfltFVarID = fvarSurfaces && (fvarIDs == 0) && (fvarCount == 0);
495 Объявляет — FVarID dfltFVarID = useDfltFVarID ? _factoryOptions.GetDefaultFVarID() : 0;
497 Возвращает initSurfaces(faceIndex, vtxSurface ? &vtxSurface->getSurfaceData() : 0, varSurface ? &varSurface->getSurfaceData() : 0, fvarSurfaces ? &fvarSurfaces->getSurfaceData() : 0, fvarCount ? fvarCount : (fvarSurfaces != 0), useDfltFVarID ? &dfltFVarID : fvarIDs)
```

<a id="sym-1864796"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::CreateVertexSurface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 510 · function

```
Surface<REAL> * OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::CreateVertexSurface(Index faceIndex) const
```

AST · строки 510–515

```
511 Объявляет — Surface<REAL> * s = new Surface<REAL>();
512 Если (InitVertexSurface<REAL>(faceIndex, s))
512   Возвращает s
513 Операция — delete s
514 Возвращает 0
```

<a id="sym-1864797"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::CreateVaryingSurface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 518 · function

```
Surface<REAL> * OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::CreateVaryingSurface(Index faceIndex) const
```

AST · строки 518–523

```
519 Объявляет — Surface<REAL> * s = new Surface<REAL>();
520 Если (InitVaryingSurface<REAL>(faceIndex, s))
520   Возвращает s
521 Операция — delete s
522 Возвращает 0
```

<a id="sym-1864798"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::CreateFaceVaryingSurface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 526 · function

```
Surface<REAL> * OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::CreateFaceVaryingSurface(Index faceIndex,FVarID fvarID) const
```

AST · строки 526–531

```
527 Объявляет — Surface<REAL> * s = new Surface<REAL>();
528 Если (InitFaceVaryingSurface<REAL>(faceIndex, s, fvarID))
528   Возвращает s
529 Операция — delete s
530 Возвращает 0
```

<a id="sym-1864799"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::CreateFaceVaryingSurface

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactory.h, строка 534 · function

```
Surface<REAL> * OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactory::CreateFaceVaryingSurface(Index face) const
```

AST · строки 534–537

```
535 Объявляет — FVarID dfltID = _factoryOptions.GetDefaultFVarID();
536 Возвращает CreateFaceVaryingSurface<REAL>(face, dfltID)
```

<a id="sym-1864800"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCache::SurfaceFactoryCache

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryCache.h, строка 44 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCache::SurfaceFactoryCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-1864801"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCache::~SurfaceFactoryCache

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryCache.h, строка 45 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCache::~SurfaceFactoryCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-1864802"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCache::SurfaceFactoryCache

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryCache.h, строка 47 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCache::SurfaceFactoryCache(SurfaceFactoryCache const &)
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1864803"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCache::operator =

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryCache.h, строка 48 · prototype

```
SurfaceFactoryCache & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCache::operator =(SurfaceFactoryCache const &)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1864804"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCache::Size

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryCache.h, строка 61 · function

```
size_t OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCache::Size() const
```

Возвращает результат _map.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает _map.size()
```

<a id="sym-1864805"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCache::Find

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryCache.h, строка 66 · prototype

```
DataType OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCache::Find(KeyType const & key) const
```

Комментарий исходника

```

Potential overrides by subclasses for thread-safety:
```

<a id="sym-1864806"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCache::Add

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryCache.h, строка 67 · prototype

```
DataType OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCache::Add(KeyType const & key,DataType const & data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864807"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCache::find

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryCache.h, строка 72 · prototype

```
DataType OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCache::find(KeyType const & key) const
```

Комментарий исходника

```

Common implementation used by all subclasses:
```

<a id="sym-1864808"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCache::add

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryCache.h, строка 73 · prototype

```
DataType OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCache::add(KeyType const & key,DataType const & data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864809"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCacheThreaded::SurfaceFactoryCacheThreaded

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryCache.h, строка 103 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCacheThreaded::SurfaceFactoryCacheThreaded()
```

AST · строки 103–103

```
103 Инициализирует — : SurfaceFactoryCache()
103 Пустое тело функции.
```

<a id="sym-1864810"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCacheThreaded::~SurfaceFactoryCacheThreaded

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryCache.h, строка 104 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCacheThreaded::~SurfaceFactoryCacheThreaded()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1864811"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCacheThreaded::Find

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryCache.h, строка 111 · function

```
DataType OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCacheThreaded::Find(KeyType const & key) const
```

AST · строки 111–114

```
112 Объявляет — READ_LOCK_GUARD_TYPE lockGuard(_mutex);
113 Возвращает find(key)
```

<a id="sym-1864812"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCacheThreaded::Add

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryCache.h, строка 116 · function

```
DataType OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryCacheThreaded::Add(KeyType const & key,DataType const & data)
```

AST · строки 116–119

```
117 Объявляет — WRITE_LOCK_GUARD_TYPE lockGuard(_mutex);
118 Возвращает add(key, data)
```

<a id="sym-1864813"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::SurfaceFactoryMeshAdapter

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryMeshAdapter.h, строка 67 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::SurfaceFactoryMeshAdapter()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1864814"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::~SurfaceFactoryMeshAdapter

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryMeshAdapter.h, строка 68 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::~SurfaceFactoryMeshAdapter()
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1864815"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::isFaceHole

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryMeshAdapter.h, строка 79 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::isFaceHole(Index faceIndex) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1864816"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::getFaceSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryMeshAdapter.h, строка 82 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::getFaceSize(Index faceIndex) const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1864817"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::getFaceVertexIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryMeshAdapter.h, строка 96 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::getFaceVertexIndices(Index faceIndex,Index vertexIndices[]) const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1864818"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::getFaceFVarValueIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryMeshAdapter.h, строка 100 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::getFaceFVarValueIndices(Index faceIndex,FVarID fvarID,Index fvarValueIndices[]) const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1864819"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::populateFaceVertexDescriptor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryMeshAdapter.h, строка 144 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::populateFaceVertexDescriptor(Index faceIndex,int faceVertex,VertexDescriptor * vertexDescriptor) const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1864820"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::getFaceVertexIncidentFaceVertexIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryMeshAdapter.h, строка 149 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::getFaceVertexIncidentFaceVertexIndices(Index faceIndex,int faceVertex,Index vertexIndices[]) const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1864821"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::getFaceVertexIncidentFaceFVarValueIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryMeshAdapter.h, строка 155 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::getFaceVertexIncidentFaceFVarValueIndices(Index faceIndex,int faceVertex,FVarID fvarID,Index fvarValueIndices[]) const
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1864822"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::getFaceNeighborhoodVertexIndicesIfRegular

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryMeshAdapter.h, строка 186 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::getFaceNeighborhoodVertexIndicesIfRegular(Index faceIndex,Index vertexIndices[]) const
```

Комментарий исходника

```
@{
@name Optional methods for purely regular topology

Optional methods for advanced use to accelerate the case of
purely regular topology around a face.

For cases when a mesh can quickly determine if the neighborhood
around a faces is purely regular, these methods can be used to
quickly identify the control point indices for the corresponding
regular patch defining its limit surface. In doing so, the more
tedious topological assembly requiring information about each
face-vertex can be avoided.

The indices returned must be ordered according to the regular
patch type corresponding to the subdivision scheme of the mesh.
Boundary vertices are allowed and indicated by an Index of -1.

The face-varying version will only be invoked if the vertex
version is purely regular, in which case, the face-varying
topology is expected to be similar.

Note that these methods allow the caller (the SurfaceFactory) to
pass nullptr (0) for the index arrays -- in which case only the
return value should be provided.
```

<a id="sym-1864823"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::getFaceNeighborhoodFVarValueIndicesIfRegular

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryMeshAdapter.h, строка 189 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::getFaceNeighborhoodFVarValueIndicesIfRegular(Index faceIndex,FVarID fvarID,Index fvarValueIndices[]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1864824"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::getFaceNeighborhoodVertexIndicesIfRegular

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryMeshAdapter.h, строка 201 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::getFaceNeighborhoodVertexIndicesIfRegular(Index,Index[]) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 201–204

```
203 Возвращает false
```

<a id="sym-1864825"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::getFaceNeighborhoodFVarValueIndicesIfRegular

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/surfaceFactoryMeshAdapter.h, строка 207 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::SurfaceFactoryMeshAdapter::getFaceNeighborhoodFVarValueIndicesIfRegular(Index,FVarID,Index[]) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 207–210

```
209 Возвращает false
```

<a id="sym-1864826"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::Options

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 57 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::Options()
```

AST · строки 57–58

```
57 Инициализирует — : _preserveQuads(false), _facetSize4(false), _coordStride(0), _facetStride(0)
58 Пустое тело функции.
```

<a id="sym-1864827"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::PreserveQuads

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 62 · prototype

```
Options & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::PreserveQuads(bool on)
```

[Разбор связанной реализации](symbols-1865.md#sym-1864870)

Комментарий исходника

```
@brief Select preservation of quads for quad-based subdivision
(requires 4-sided facets, default is off)
```

<a id="sym-1864828"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::PreserveQuads

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 64 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::PreserveQuads() const
```

AST · строки 64–64

```
64 Возвращает _preserveQuads
```

<a id="sym-1864829"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::SetFacetSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 68 · prototype

```
Options & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::SetFacetSize(int numIndices)
```

[Разбор связанной реализации](symbols-1865.md#sym-1864871)

Комментарий исходника

```
@brief Assign the number of indices per facet (must be 3 or 4,
default is 3)
```

<a id="sym-1864830"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::GetFacetSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 70 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::GetFacetSize() const
```

AST · строки 70–70

```
70 Возвращает 3 + (int)_facetSize4
```

<a id="sym-1864831"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::SetFacetStride

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 73 · prototype

```
Options & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::SetFacetStride(int stride)
```

[Разбор связанной реализации](symbols-1865.md#sym-1864872)

Комментарий исходника

```
@brief Assign the stride between facets (default is facet size)
```

<a id="sym-1864832"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::GetFacetStride

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 75 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::GetFacetStride() const
```

AST · строки 75–75

```
75 Возвращает _facetStride
```

<a id="sym-1864833"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::SetCoordStride

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 78 · prototype

```
Options & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::SetCoordStride(int stride)
```

[Разбор связанной реализации](symbols-1865.md#sym-1864873)

Комментарий исходника

```
@brief Assign the stride between (u,v) pairs (default is 2)
```

<a id="sym-1864834"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::GetCoordStride

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 80 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::GetCoordStride() const
```

AST · строки 80–80

```
80 Возвращает _coordStride
```

<a id="sym-1864835"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Tessellation

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 108 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Tessellation(Parameterization const & p,int uniformRate,Options const & options=Options ())
```

Комментарий исходника

```
@brief Simple constructor providing a single uniform tessellation rate.

@param  p           Parameterization of a face to be tessellated
@param  uniformRate Integer tessellation rate (non-zero)
@param  options     Options describing tessellation results
```

<a id="sym-1864836"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Tessellation

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 148 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Tessellation(Parameterization const & p,int numRates,int const rates[],Options const & options=Options ())
```

Комментарий исходника

```

@brief General constructor providing multiple tessellation rates for
a non-uniform tessellation.

@param  p           Parameterization of a face to be tessellated
@param  numRates    The number of tessellation rates provided, which
usually includes one per edge of the face (more
details below)
@param  rates       The array of non-zero integer tessellation rates
@param  options     Options describing tessellation results

For a Parameterization of a face with N edges, the acceptable number
of tessellation rates can vary. Aside from N "outer" tessellation
rates (one for each edge), all faces can have at least one "inner"
rate additionally specified while quads can have two inner rates.

If inner rates are not specified in addition to the N outer rates,
they will be inferred (so it is not necessary to initialize quads
distinctly from other faces). Similarly -- though less useful -- the
smaller set of inner rates can be specified, leaving all outer rates
to be inferred.

For a face with N edges, the full set of acceptable rates and their
interpretations is as follows:

1  - single explicit inner rate (uniform)
2  - (quads only) two explicit inner rates, outer rates inferred
N  - explicit edge rates, inner rates inferred
N+1 - explicit edge rates, explicit inner rate
N+2 - (quads only) explicit edge rates, two explicit inner rates

When associating rates with edges, note that rates[0] corresponds
to the edge between vertices 0 and 1. This is consistent with use
elsewhere in OpenSubdiv -- where edge i lies between vertices i and
i+1 -- but differs from the conventions used with many hardware
tessellation interfaces.
```

<a id="sym-1864837"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::IsValid

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 152 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::IsValid() const
```

AST · строки 152–152

```
152 Возвращает _isValid
```

<a id="sym-1864838"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Tessellation

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 155 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Tessellation()
```

Явное объявление · строки 155–155

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1864839"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Tessellation

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 157 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Tessellation(Tessellation const &)
```

Явное объявление · строки 157–157

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1864840"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::operator =

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 158 · prototype

```
Tessellation & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::operator =(Tessellation const &)
```

Явное объявление · строки 158–158

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1864841"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::~Tessellation

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 159 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::~Tessellation()
```

Реализация для этой записи пока не установлена.

<a id="sym-1864842"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetParameterization

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 169 · function

```
Parameterization OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetParameterization() const
```

AST · строки 169–169

```
169 Возвращает _param
```

<a id="sym-1864843"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetFaceSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 172 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetFaceSize() const
```

Возвращает результат _param.GetFaceSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает _param.GetFaceSize()
```

<a id="sym-1864844"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetRates

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 175 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetRates(int rates[]) const
```

Комментарий исходника

```
@brief Retrieve the rates assigned
```

<a id="sym-1864845"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::IsUniform

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 178 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::IsUniform() const
```

AST · строки 178–178

```
178 Возвращает _isUniform
```

<a id="sym-1864846"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetNumCoords

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 195 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetNumCoords() const
```

AST · строки 195–195

```
195 Возвращает _numInteriorPoints + _numBoundaryPoints
```

<a id="sym-1864847"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetCoordStride

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 198 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetCoordStride() const
```

AST · строки 198–198

```
198 Возвращает _coordStride
```

<a id="sym-1864848"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetNumBoundaryCoords

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 201 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetNumBoundaryCoords() const
```

AST · строки 201–201

```
201 Возвращает _numBoundaryPoints
```

<a id="sym-1864849"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetNumInteriorCoords

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 204 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetNumInteriorCoords() const
```

AST · строки 204–204

```
204 Возвращает _numInteriorPoints
```

<a id="sym-1864850"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetNumEdgeCoords

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 208 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetNumEdgeCoords(int edge) const
```

AST · строки 208–208

```
208 Возвращает _outerRates[edge] - 1
```

<a id="sym-1864851"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetCoords

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 212 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetCoords(REAL coordTuples[]) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864875)

Комментарий исходника

```
@brief Retrieve the coordinates for the entire pattern
```

<a id="sym-1864852"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetBoundaryCoords

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 216 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetBoundaryCoords(REAL coordTuples[]) const
```

Комментарий исходника

```
@brief Retrieve the coordinates for the boundary
```

<a id="sym-1864853"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetInteriorCoords

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 220 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetInteriorCoords(REAL coordTuples[]) const
```

Комментарий исходника

```
@brief Retrieve the coordinates for the boundary
```

<a id="sym-1864854"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetVertexCoord

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 224 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetVertexCoord(int vertex,REAL coordTuples[]) const
```

Комментарий исходника

```
@brief Retrieve the coordinate for a given vertex of the face
```

<a id="sym-1864855"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetEdgeCoords

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 229 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetEdgeCoords(int edge,REAL coordTuples[]) const
```

Комментарий исходника

```
@brief Retrieve the coordinates for a given edge of the face
(excluding those at its end vertices)
```

<a id="sym-1864856"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetNumFacets

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 249 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetNumFacets() const
```

AST · строки 249–249

```
249 Возвращает _numFacets
```

<a id="sym-1864857"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetFacetSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 252 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetFacetSize() const
```

AST · строки 252–252

```
252 Возвращает _facetSize
```

<a id="sym-1864858"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetFacetStride

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 255 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetFacetStride() const
```

AST · строки 255–255

```
255 Возвращает _facetStride
```

<a id="sym-1864859"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetFacets

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 258 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetFacets(int facetTuples[]) const
```

Комментарий исходника

```
@brief Retrieve the facet indices for the entire pattern
```

<a id="sym-1864860"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::TransformFacetCoordIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 279 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::TransformFacetCoordIndices(int facetTuples[],int commonOffset)
```

Комментарий исходника

```
@brief Apply a common offset to all facet coordinate indices
```

<a id="sym-1864861"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::TransformFacetCoordIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 283 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::TransformFacetCoordIndices(int facetTuples[],int const boundaryIndices[],int interiorOffset)
```

Комментарий исходника

```
@brief Reassign indices of boundary coordinates while offseting
those of interior coordinates
```

<a id="sym-1864862"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::TransformFacetCoordIndices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 288 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::TransformFacetCoordIndices(int facetTuples[],int const boundaryIndices[],int const interiorIndices[])
```

Комментарий исходника

```
@brief Reassign all facet coordinate indices
```

<a id="sym-1864863"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::validateArguments

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 295 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::validateArguments(Parameterization const & p,int nRates,int const rates[],Options const & options)
```

Комментарий исходника

```
Private initialization methods:
```

<a id="sym-1864864"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::initialize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 298 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::initialize(Parameterization const & p,int nRates,int const rates[],Options const & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864865"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::initializeDefaults

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 301 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::initializeDefaults()
```

Реализация для этой записи пока не установлена.

<a id="sym-1864866"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::initializeRates

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 302 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::initializeRates(int nRates,int const rates[])
```

Реализация для этой записи пока не установлена.

<a id="sym-1864867"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::initializeInventoryForParamTri

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 303 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::initializeInventoryForParamTri(int sumOfOuterRates)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864868"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::initializeInventoryForParamQuad

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 304 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::initializeInventoryForParamQuad(int sumOfOuterRates)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864869"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::initializeInventoryForParamQPoly

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 305 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::initializeInventoryForParamQPoly(int sumOfOuterRates)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864870"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::PreserveQuads

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 337 · function

```
Tessellation::Options & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::PreserveQuads(bool on)
```

Границы Ctags · строки 337–340

```
338 Записывает в _preserveQuads значение on
339 Возвращает *this
```

<a id="sym-1864871"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::SetFacetSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 342 · function

```
Tessellation::Options & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::SetFacetSize(int numIndices)
```

Границы Ctags · строки 342–345

```
343 Записывает в _facetSize4 значение (numIndices == 4)
344 Возвращает *this
```

<a id="sym-1864872"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::SetFacetStride

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 347 · function

```
Tessellation::Options & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::SetFacetStride(int stride)
```

Границы Ctags · строки 347–350

```
348 Записывает в _facetStride значение (short) stride
349 Возвращает *this
```

<a id="sym-1864873"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::SetCoordStride

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 352 · function

```
Tessellation::Options & OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::Options::SetCoordStride(int stride)
```

Границы Ctags · строки 352–355

```
353 Записывает в _coordStride значение (short) stride
354 Возвращает *this
```

<a id="sym-1864874"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetVertexCoord

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 359 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetVertexCoord(int vertex,REAL coord[]) const
```

AST · строки 359–362

```
360 Вызывает _param.GetVertexCoord(vertex, coord)
361 Возвращает 1
```

<a id="sym-1864875"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetCoords

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/tessellation.h, строка 366 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::Tessellation::GetCoords(REAL coordTuples[]) const
```

AST · строки 366–370

```
367 Объявляет — int nCoords = GetBoundaryCoords(coordTuples);
368 Обновляет nCoords операцией += с GetInteriorCoords(coordTuples + nCoords * _coordStride)
369 Возвращает nCoords
```

<a id="sym-1864876"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::Initialize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 134 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::Initialize(int numIncidentFaces)
```

Комментарий исходника

```
@brief Initialize specification with the number of incident faces
```

<a id="sym-1864877"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::Finalize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 137 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::Finalize()
```

Комментарий исходника

```
@brief Terminate the sequence of specifications
```

<a id="sym-1864878"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::IsValid

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 140 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::IsValid() const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864901)

Комментарий исходника

```
@brief Return if instance is valid
```

<a id="sym-1864879"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::SetManifold

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 176 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::SetManifold(bool isManifold)
```

[Разбор связанной реализации](symbols-1865.md#sym-1864902)

Комментарий исходника

```
@brief Declare the vertex neighborhood as manifold (ordered)
```

<a id="sym-1864880"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::SetBoundary

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 179 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::SetBoundary(bool isOnBoundary)
```

[Разбор связанной реализации](symbols-1865.md#sym-1864904)

Комментарий исходника

```
@brief Declare the vertex neighborhood as being on a boundary
```

<a id="sym-1864881"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::SetIncidentFaceSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 182 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::SetIncidentFaceSize(int faceIndex,int faceSize)
```

[Разбор связанной реализации](symbols-1865.md#sym-1864908)

Комментарий исходника

```
@brief Assign the size of an incident face
```

<a id="sym-1864882"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::ClearIncidentFaceSizes

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 185 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::ClearIncidentFaceSizes()
```

[Разбор связанной реализации](symbols-1865.md#sym-1864907)

Комментарий исходника

```
@brief Remove any assigned sizes of incident faces
```

<a id="sym-1864883"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::SetVertexSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 188 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::SetVertexSharpness(float sharpness)
```

[Разбор связанной реализации](symbols-1865.md#sym-1864912)

Комментарий исходника

```
@brief Assign sharpness to the vertex
```

<a id="sym-1864884"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::ClearVertexSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 191 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::ClearVertexSharpness()
```

[Разбор связанной реализации](symbols-1865.md#sym-1864911)

Комментарий исходника

```
@brief Remove any sharpness assigned to the vertex
```

<a id="sym-1864885"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::SetManifoldEdgeSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 204 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::SetManifoldEdgeSharpness(int edgeIndex,float edgeSharpness)
```

[Разбор связанной реализации](symbols-1865.md#sym-1864916)

Комментарий исходника

```
@brief Assign sharpness to the edge of a manifold neighborhood

For use with a vertex declared manifold only, assigns a given
sharpness to the indicated edge in the ordered sequence of edges
around the vertex. In the case of a boundary vertex, the number
of incident edges in this ordered sequence will exceed the number
of incident faces by one.

@param  edgeIndex     Index of the edge in the ordered sequence
@param  edgeSharpness Sharpness to be assigned to the edge
```

<a id="sym-1864886"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::SetIncidentFaceEdgeSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 221 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::SetIncidentFaceEdgeSharpness(int faceIndex,float leadingEdgeSharp,float trailingEdgeSharp)
```

[Разбор связанной реализации](symbols-1865.md#sym-1864918)

Комментарий исходника

```
@brief Assign sharpness to the edges of an incident face

In all cases, sharpness can be assigned to edges by associating
those edges with their incident faces. This method assigns sharpness
to the two edges incident edges of an incident face. An alternative
is available for the case of a manifold vertex.

@param  faceIndex         Index of the incident face
@param  leadingEdgeSharp  Sharpness to assign to the leading edge
of the incident face, i.e. the edge of the
face following the vertex.
@param  trailingEdgeSharp Sharpness to assign to the trailing edge
of the incident face, i.e. the edge of the
face preceding the vertex.
```

<a id="sym-1864887"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::ClearEdgeSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 225 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::ClearEdgeSharpness()
```

[Разбор связанной реализации](symbols-1865.md#sym-1864915)

Комментарий исходника

```
@brief Remove any sharpness assigned to the incident edges
```

<a id="sym-1864888"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::IsManifold

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 236 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::IsManifold() const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864903)

Комментарий исходника

```
@brief Return if vertex neighborhood is manifold
```

<a id="sym-1864889"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::IsBoundary

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 239 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::IsBoundary() const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864905)

Комментарий исходника

```
@brief Return if vertex neighborhood is on a boundary
```

<a id="sym-1864890"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::HasIncidentFaceSizes

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 242 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::HasIncidentFaceSizes() const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864906)

Комментарий исходника

```
@brief Return if the sizes of incident faces are assigned
```

<a id="sym-1864891"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::GetIncidentFaceSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 245 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::GetIncidentFaceSize(int faceIndex) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864909)

Комментарий исходника

```
@brief Return the size of an incident face
```

<a id="sym-1864892"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::HasVertexSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 248 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::HasVertexSharpness() const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864910)

Комментарий исходника

```
@brief Return if sharpness was assigned to the vertex
```

<a id="sym-1864893"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::GetVertexSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 251 · prototype

```
float OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::GetVertexSharpness() const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864913)

Комментарий исходника

```
@brief Return the sharpness of the vertex
```

<a id="sym-1864894"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::HasEdgeSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 254 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::HasEdgeSharpness() const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864914)

Комментарий исходника

```
@brief Return if sharpness was assigned to the incident edges
```

<a id="sym-1864895"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::GetManifoldEdgeSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 257 · prototype

```
float OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::GetManifoldEdgeSharpness(int edgeIndex) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864917)

Комментарий исходника

```
@brief Return the sharpness assigned to a manifold edge
```

<a id="sym-1864896"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::GetIncidentFaceEdgeSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 260 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::GetIncidentFaceEdgeSharpness(int faceIndex,float * leadingEdgeSharp,float * trailingEdgeSharp) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864919)

Комментарий исходника

```
@brief Return the sharpness assigned to edges of an incident face
```

<a id="sym-1864897"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::VertexDescriptor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 268 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::VertexDescriptor()
```

AST · строки 268–268

```
268 Пустое тело функции.
```

<a id="sym-1864898"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::~VertexDescriptor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 269 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::~VertexDescriptor()
```

AST · строки 269–269

```
269 Пустое тело функции.
```

<a id="sym-1864899"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::initFaceSizes

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 274 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::initFaceSizes()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 340](symbols-1865.md#sym-1864908)

<a id="sym-1864900"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::initEdgeSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 275 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::initEdgeSharpness()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 388](symbols-1865.md#sym-1864916) · [строка 413](symbols-1865.md#sym-1864918)

<a id="sym-1864901"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::IsValid

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 303 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::IsValid() const
```

AST · строки 303–305

```
304 Возвращает _isValid
```

<a id="sym-1864902"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::SetManifold

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 308 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::SetManifold(bool isManifold)
```

Выполняет присваивание _isManifold из isManifold. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 308–310

```
309 Записывает в _isManifold значение isManifold
```

<a id="sym-1864903"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::IsManifold

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 312 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::IsManifold() const
```

AST · строки 312–314

```
313 Возвращает _isManifold
```

<a id="sym-1864904"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::SetBoundary

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 317 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::SetBoundary(bool isBoundary)
```

Выполняет присваивание _isBoundary из isBoundary. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 317–319

```
318 Записывает в _isBoundary значение isBoundary
```

<a id="sym-1864905"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::IsBoundary

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 321 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::IsBoundary() const
```

AST · строки 321–323

```
322 Возвращает _isBoundary
```

<a id="sym-1864906"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::HasIncidentFaceSizes

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 329 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::HasIncidentFaceSizes() const
```

AST · строки 329–331

```
330 Возвращает _hasFaceSizes
```

<a id="sym-1864907"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::ClearIncidentFaceSizes

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 333 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::ClearIncidentFaceSizes()
```

Выполняет присваивание _hasFaceSizes из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 333–335

```
334 Записывает в _hasFaceSizes значение false
```

<a id="sym-1864908"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::SetIncidentFaceSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 338 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::SetIncidentFaceSize(int incFaceIndex,int faceSize)
```

AST · строки 338–343

```
340 Если (!_hasFaceSizes)
340   Вызывает initFaceSizes()
342 Записывает в _faceSizeOffsets[incFaceIndex] значение faceSize
```

<a id="sym-1864909"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::GetIncidentFaceSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 345 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::GetIncidentFaceSize(int incFaceIndex) const
```

AST · строки 345–350

```
347 Возвращает _isFinalized ? (_faceSizeOffsets[incFaceIndex+1] - _faceSizeOffsets[incFaceIndex]) : _faceSizeOffsets[incFaceIndex]
```

<a id="sym-1864910"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::HasVertexSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 356 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::HasVertexSharpness() const
```

Результат определяет оператор > для левого операнда _vertSharpness и правого операнда 0.0f.

AST · строки 356–358

```
357 Возвращает _vertSharpness > 0.0f
```

<a id="sym-1864911"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::ClearVertexSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 360 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::ClearVertexSharpness()
```

Выполняет присваивание _vertSharpness из 0.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 360–362

```
361 Записывает в _vertSharpness значение 0.0f
```

<a id="sym-1864912"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::SetVertexSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 365 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::SetVertexSharpness(float vertSharpness)
```

Выполняет присваивание _vertSharpness из vertSharpness. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 365–367

```
366 Записывает в _vertSharpness значение vertSharpness
```

<a id="sym-1864913"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::GetVertexSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 369 · function

```
float OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::GetVertexSharpness() const
```

AST · строки 369–371

```
370 Возвращает _vertSharpness
```

<a id="sym-1864914"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::HasEdgeSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 377 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::HasEdgeSharpness() const
```

AST · строки 377–379

```
378 Возвращает _hasEdgeSharpness
```

<a id="sym-1864915"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::ClearEdgeSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 381 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::ClearEdgeSharpness()
```

Выполняет присваивание _hasEdgeSharpness из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 381–383

```
382 Записывает в _hasEdgeSharpness значение false
```

<a id="sym-1864916"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::SetManifoldEdgeSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 386 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::SetManifoldEdgeSharpness(int edgeIndex,float sharpness)
```

AST · строки 386–401

```
388 Если (!_hasEdgeSharpness)
388   Вызывает initEdgeSharpness()
391 Если (edgeIndex < _numFaces)
392   Записывает в _faceEdgeSharpness[2*edgeIndex] значение sharpness
396 Если (edgeIndex > 0)
397   Записывает в _faceEdgeSharpness[2*edgeIndex-1] значение sharpness
398 Иначе
398   Если (!IsBoundary())
399     Записывает в _faceEdgeSharpness[2*_numFaces-1] значение sharpness
```

<a id="sym-1864917"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::GetManifoldEdgeSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 403 · function

```
float OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::GetManifoldEdgeSharpness(int edgeIndex) const
```

AST · строки 403–407

```
406 Возвращает _faceEdgeSharpness[2*edgeIndex - (edgeIndex == _numFaces)]
```

<a id="sym-1864918"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::SetIncidentFaceEdgeSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 410 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::SetIncidentFaceEdgeSharpness(int faceIndex,float leadingEdgeSharpness,float trailingEdgeSharpness)
```

AST · строки 410–417

```
413 Если (!_hasEdgeSharpness)
413   Вызывает initEdgeSharpness()
415 Записывает в _faceEdgeSharpness[2*faceIndex ] значение leadingEdgeSharpness
416 Записывает в _faceEdgeSharpness[2*faceIndex+1] значение trailingEdgeSharpness
```

<a id="sym-1864919"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::GetIncidentFaceEdgeSharpness

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/bfr/vertexDescriptor.h, строка 419 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Bfr::VertexDescriptor::GetIncidentFaceEdgeSharpness(int faceIndex,float * leadingEdgeSharpness,float * trailingEdgeSharpness) const
```

AST · строки 419–424

```
422 Записывает в *leadingEdgeSharpness значение _faceEdgeSharpness[2*faceIndex]
423 Записывает в *trailingEdgeSharpness значение _faceEdgeSharpness[2*faceIndex+1]
```

<a id="sym-1864920"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::SetErrorCallback

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/error.h, строка 36 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::SetErrorCallback(ErrorCallbackFunc func)
```

Комментарий исходника

```
\brief Sets the error callback function (default is "printf")

\note This function is not thread-safe !

@param func function pointer to the callback function
```

<a id="sym-1864921"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::SetWarningCallback

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/error.h, строка 48 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::SetWarningCallback(WarningCallbackFunc func)
```

Комментарий исходника

```
\brief Sets the warning callback function (default is "printf")

\note This function is not thread-safe !

@param func function pointer to the callback function
```

<a id="sym-1864922"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::Error

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/error.h, строка 62 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::Error(ErrorType err,const char * format,...)
```

Комментарий исходника

```
\brief Sends an OSD error with a message (internal use only)

@param err     the error type

@param format  the format of the message (followed by arguments)
```

<a id="sym-1864923"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::Warning

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/error.h, строка 68 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::Warning(const char * format,...)
```

Комментарий исходника

```
\brief Sends an OSD warning message (internal use only)

@param format  the format of the message (followed by arguments)
```

<a id="sym-1864924"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::PatchDescriptor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchDescriptor.h, строка 52 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::PatchDescriptor()
```

AST · строки 52–53

```
52 Инициализирует — : _type(NON_PATCH)
53 Пустое тело функции.
```

<a id="sym-1864925"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::PatchDescriptor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchDescriptor.h, строка 56 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::PatchDescriptor(int type)
```

AST · строки 56–57

```
56 Инициализирует — : _type(type)
57 Пустое тело функции.
```

<a id="sym-1864926"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::PatchDescriptor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchDescriptor.h, строка 60 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::PatchDescriptor(PatchDescriptor const & d)
```

AST · строки 60–61

```
60 Инициализирует — : _type(d.GetType())
61 Пустое тело функции.
```

<a id="sym-1864927"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::operator =

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchDescriptor.h, строка 64 · function

```
PatchDescriptor & OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::operator =(PatchDescriptor const & d)
```

Границы Ctags · строки 64–67

```
65 Записывает в _type значение d.GetType()
66 Возвращает *this
```

<a id="sym-1864928"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::GetType

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchDescriptor.h, строка 70 · function

```
Type OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::GetType() const
```

AST · строки 70–72

```
71 Возвращает (Type)_type
```

<a id="sym-1864929"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::IsAdaptive

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchDescriptor.h, строка 75 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::IsAdaptive(Type type)
```

Результат определяет оператор > для левого операнда type и правого операнда TRIANGLES.

AST · строки 75–77

```
76 Возвращает type > TRIANGLES
```

<a id="sym-1864930"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::IsAdaptive

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchDescriptor.h, строка 80 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::IsAdaptive() const
```

AST · строки 80–82

```
81 Возвращает IsAdaptive( this->GetType() )
```

<a id="sym-1864931"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::GetNumControlVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchDescriptor.h, строка 86 · prototype

```
short OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::GetNumControlVertices(Type t)
```

[Разбор связанной реализации](symbols-1865.md#sym-1864942)

Комментарий исходника

```
\brief Returns the number of control vertices expected for a patch of the
type described
```

<a id="sym-1864932"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::GetNumFVarControlVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchDescriptor.h, строка 89 · prototype

```
short OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::GetNumFVarControlVertices(Type t)
```

[Разбор связанной реализации](symbols-1865.md#sym-1864943)

Комментарий исходника

```
\brief Deprecated @see PatchDescriptor#GetNumControlVertices
```

<a id="sym-1864933"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::GetNumControlVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchDescriptor.h, строка 93 · function

```
short OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::GetNumControlVertices() const
```

AST · строки 93–95

```
94 Возвращает GetNumControlVertices( this->GetType() )
```

<a id="sym-1864934"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::GetNumFVarControlVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchDescriptor.h, строка 98 · function

```
short OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::GetNumFVarControlVertices() const
```

AST · строки 98–100

```
99 Возвращает GetNumFVarControlVertices( this->GetType() )
```

<a id="sym-1864935"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::GetRegularPatchSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchDescriptor.h, строка 103 · function

```
short OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::GetRegularPatchSize()
```

AST · строки 103–103

```
103 Возвращает 16
```

<a id="sym-1864936"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::GetGregoryPatchSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchDescriptor.h, строка 106 · function

```
short OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::GetGregoryPatchSize()
```

AST · строки 106–106

```
106 Возвращает 4
```

<a id="sym-1864937"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::GetGregoryBasisPatchSize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchDescriptor.h, строка 109 · function

```
short OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::GetGregoryBasisPatchSize()
```

AST · строки 109–109

```
109 Возвращает 20
```

<a id="sym-1864938"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::GetAdaptivePatchDescriptors

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchDescriptor.h, строка 114 · prototype

```
Vtr::ConstArray<PatchDescriptor> OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::GetAdaptivePatchDescriptors(Sdc::SchemeType type)
```

Комментарий исходника

```
\brief Returns a vector of all the legal patch descriptors for the
given adaptive subdivision scheme
```

<a id="sym-1864939"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::operator <

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchDescriptor.h, строка 117 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::operator <(PatchDescriptor const other) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864944)

Комментарий исходника

```
\brief Allows ordering of patches by type
```

<a id="sym-1864940"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::operator ==

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchDescriptor.h, строка 120 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::operator ==(PatchDescriptor const other) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864945)

Комментарий исходника

```
\brief True if the descriptors are identical
```

<a id="sym-1864941"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::print

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchDescriptor.h, строка 123 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::print() const
```

Комментарий исходника

```
debug helper
```

<a id="sym-1864942"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::GetNumControlVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchDescriptor.h, строка 133 · function

```
short OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::GetNumControlVertices(Type type)
```

AST · строки 133–147

```
134 Выбор ветви — switch (type)
135   Ветка REGULAR
135     Возвращает GetRegularPatchSize()
136   Ветка LOOP
136     Возвращает 12
137   Ветка QUADS
137     Возвращает 4
138   Ветка GREGORY
139   Ветка GREGORY_BOUNDARY
139     Возвращает GetGregoryPatchSize()
140   Ветка GREGORY_BASIS
140     Возвращает GetGregoryBasisPatchSize()
141   Ветка GREGORY_TRIANGLE
141     Возвращает 18
142   Ветка TRIANGLES
142     Возвращает 3
143   Ветка LINES
143     Возвращает 2
144   Ветка POINTS
144     Возвращает 1
145   Ветка default
145     Возвращает -1
```

<a id="sym-1864943"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::GetNumFVarControlVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchDescriptor.h, строка 151 · function

```
short OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::GetNumFVarControlVertices(Type type)
```

Возвращает результат PatchDescriptor::GetNumControlVertices с аргументами type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–153

```
152 Возвращает PatchDescriptor::GetNumControlVertices(type)
```

<a id="sym-1864944"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::operator <

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchDescriptor.h, строка 157 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::operator <(PatchDescriptor const other) const
```

AST · строки 157–159

```
158 Возвращает (_type < other._type)
```

<a id="sym-1864945"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::operator ==

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchDescriptor.h, строка 163 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchDescriptor::operator ==(PatchDescriptor const other) const
```

Результат определяет оператор == для левого операнда _type и правого операнда other._type.

AST · строки 163–165

```
164 Возвращает _type == other._type
```

<a id="sym-1864946"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::PatchMap

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchMap.h, строка 41 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::PatchMap(PatchTable const & patchTable)
```

Комментарий исходника

```
\brief Constructor

@param patchTable  A valid PatchTable
```

<a id="sym-1864947"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::FindPatch

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchMap.h, строка 57 · prototype

```
Handle const * OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::FindPatch(int patchFaceId,double u,double v) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864959)

Комментарий исходника

```
\brief Returns a handle to the sub-patch of the face at the given (u,v).
Note that the patch face ID corresponds to potentially quadrangulated
face indices and not the base face indices (see Far::PtexIndices for more
details).

@param patchFaceId  The index of the patch (Ptex) face

@param u       Local u parameter

@param v       Local v parameter

@return        A patch handle or 0 if the face is not supported (index
out of bounds) or is tagged as a hole
```

<a id="sym-1864948"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::initializeHandles

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchMap.h, строка 60 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::initializeHandles(PatchTable const & patchTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864949"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::initializeQuadtree

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchMap.h, строка 61 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::initializeQuadtree(PatchTable const & patchTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864950"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::QuadNode::QuadNode

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchMap.h, строка 66 · function

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::QuadNode::QuadNode()
```

AST · строки 66–66

```
66 Вызывает std::memset(this, 0, sizeof(QuadNode))
```

<a id="sym-1864951"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::QuadNode::SetChildren

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchMap.h, строка 75 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::QuadNode::SetChildren(int index)
```

Комментарий исходника

```
sets all the children to point to the patch of given index
```

<a id="sym-1864952"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::QuadNode::SetChild

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchMap.h, строка 78 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::QuadNode::SetChild(int quadrant,int index,bool isLeaf)
```

Комментарий исходника

```
sets the child in "quadrant" to point to the node or patch of the given index
```

<a id="sym-1864953"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::assignRootNode

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchMap.h, строка 85 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::assignRootNode(QuadNode * node,int index)
```

Комментарий исходника

```
Internal methods supporting quadtree construction and queries
```

<a id="sym-1864954"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::assignLeafOrChildNode

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchMap.h, строка 86 · prototype

```
QuadNode * OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::assignLeafOrChildNode(QuadNode * node,bool isLeaf,int quad,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1864955"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::transformUVToQuadQuadrant

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchMap.h, строка 89 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::transformUVToQuadQuadrant(T const & median,T & u,T & v)
```

[Разбор связанной реализации](symbols-1865.md#sym-1864957)

<a id="sym-1864956"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::transformUVToTriQuadrant

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchMap.h, строка 91 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::transformUVToTriQuadrant(T const & median,T & u,T & v,bool & rotated)
```

[Разбор связанной реализации](symbols-1865.md#sym-1864958)

<a id="sym-1864957"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::transformUVToQuadQuadrant

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchMap.h, строка 126 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::transformUVToQuadQuadrant(T const & median,T & u,T & v)
```

AST · строки 126–135

```
128 Объявляет — int uHalf = (u >= median);
129 Если (uHalf)
129   Обновляет u операцией -= с median
131 Объявляет — int vHalf = (v >= median);
132 Если (vHalf)
132   Обновляет v операцией -= с median
134 Возвращает (vHalf << 1) | uHalf
```

<a id="sym-1864958"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::transformUVToTriQuadrant

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchMap.h, строка 139 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::transformUVToTriQuadrant(T const & median,T & u,T & v,bool & rotated)
```

AST · строки 139–172

```
141 Если (!rotated)
142   Если (u >= median)
143     Обновляет u операцией -= с median
144     Возвращает 1
146   Если (v >= median)
147     Обновляет v операцией -= с median
148     Возвращает 2
150   Если ((u + v) >= median)
151     Записывает в rotated значение true
152     Возвращает 3
154   Возвращает 0
155 Иначе
156   Если (u < median)
157     Обновляет v операцией -= с median
158     Возвращает 1
160   Если (v < median)
161     Обновляет u операцией -= с median
162     Возвращает 2
164   Обновляет u операцией -= с median
165   Обновляет v операцией -= с median
166   Если ((u + v) < median)
167     Записывает в rotated значение false
168     Возвращает 3
170   Возвращает 0
```

<a id="sym-1864959"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::FindPatch

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchMap.h, строка 176 · function

```
PatchMap::Handle const * OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchMap::FindPatch(int faceid,double u,double v) const
```

AST · строки 176–214

```
183 Если ((faceid < _minPatchFace) || (faceid > _maxPatchFace))
183   Возвращает 0
185 Объявляет — QuadNode const * node = &_quadtree[faceid - _minPatchFace];
187 Если (!node->children[0].isSet)
187   Возвращает 0
192 Вызывает assert( (u>=0.0) && (u<=1.0) && (v>=0.0) && (v<=1.0) )
194 Объявляет — double median = 0.5;
195 Объявляет — bool triRotated = false;
197 Цикл — for (int depth = 0; depth <= _maxDepth; ++depth, median *= 0.5)
199   Объявляет — int quadrant = _patchesAreTriangular ? transformUVToTriQuadrant(median, u, v, triRotated) : transformUVToQuadQuadrant(median, u, v);
204   Вызывает assert(node->children[quadrant].isSet)
206   Если (node->children[quadrant].isLeaf)
207     Возвращает &_handles[node->children[quadrant].index]
208   Иначе
209     Записывает в node значение &_quadtree[node->children[quadrant].index]
212 Вызывает assert(0)
213 Возвращает 0
```

<a id="sym-1864960"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::Set

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchParam.h, строка 151 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::Set(Index faceid,short u,short v,unsigned short depth,bool nonquad,unsigned short boundary,unsigned short transition,bool regular=false)
```

[Разбор связанной реализации](symbols-1865.md#sym-1864978)

Комментарий исходника

```
\brief Sets the values of the bit fields

@param faceid face index

@param u value of the u parameter for the first corner of the face
@param v value of the v parameter for the first corner of the face

@param depth subdivision level of the patch
@param nonquad true if the root face is not a quad

@param boundary 5-bits identifying boundary edges (and verts for tris)
@param transition 4-bits identifying transition edges

@param regular whether the patch is regular
```

<a id="sym-1864961"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::Clear

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchParam.h, строка 157 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::Clear()
```

AST · строки 157–157

```
157 Записывает в field0 значение field1 = 0
```

<a id="sym-1864962"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::GetFaceId

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchParam.h, строка 160 · function

```
Index OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::GetFaceId() const
```

AST · строки 160–160

```
160 Возвращает Index(unpack(field0,28,0))
```

<a id="sym-1864963"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::GetU

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchParam.h, строка 164 · function

```
unsigned short OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::GetU() const
```

AST · строки 164–164

```
164 Возвращает (unsigned short)unpack(field1,10,22)
```

<a id="sym-1864964"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::GetV

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchParam.h, строка 168 · function

```
unsigned short OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::GetV() const
```

AST · строки 168–168

```
168 Возвращает (unsigned short)unpack(field1,10,12)
```

<a id="sym-1864965"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::GetTransition

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchParam.h, строка 171 · function

```
unsigned short OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::GetTransition() const
```

AST · строки 171–171

```
171 Возвращает (unsigned short)unpack(field0,4,28)
```

<a id="sym-1864966"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::GetBoundary

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchParam.h, строка 174 · function

```
unsigned short OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::GetBoundary() const
```

AST · строки 174–174

```
174 Возвращает (unsigned short)unpack(field1,5,7)
```

<a id="sym-1864967"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::NonQuadRoot

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchParam.h, строка 177 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::NonQuadRoot() const
```

AST · строки 177–177

```
177 Возвращает (unpack(field1,1,4) != 0)
```

<a id="sym-1864968"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::GetDepth

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchParam.h, строка 180 · function

```
unsigned short OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::GetDepth() const
```

AST · строки 180–180

```
180 Возвращает (unsigned short)unpack(field1,4,0)
```

<a id="sym-1864969"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::GetParamFraction

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchParam.h, строка 183 · prototype

```
float OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::GetParamFraction() const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864979)

Комментарий исходника

```
\brief Returns the fraction of unit parametric space covered by this face.
```

<a id="sym-1864970"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::Normalize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchParam.h, строка 192 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::Normalize(REAL & u,REAL & v) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864980)

Комментарий исходника

```
\brief A (u,v) pair in the fraction of parametric space covered by this
face is mapped into a normalized parametric space.

@param u  u parameter
@param v  v parameter
```

<a id="sym-1864971"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::NormalizeTriangle

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchParam.h, строка 194 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::NormalizeTriangle(REAL & u,REAL & v) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864983)

<a id="sym-1864972"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::Unnormalize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchParam.h, строка 203 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::Unnormalize(REAL & u,REAL & v) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864981)

Комментарий исходника

```
\brief A (u,v) pair in a normalized parametric space is mapped back into the
fraction of parametric space covered by this face.

@param u  u parameter
@param v  v parameter
```

<a id="sym-1864973"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::UnnormalizeTriangle

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchParam.h, строка 205 · prototype

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::UnnormalizeTriangle(REAL & u,REAL & v) const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864984)

<a id="sym-1864974"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::IsTriangleRotated

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchParam.h, строка 208 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::IsTriangleRotated() const
```

[Разбор связанной реализации](symbols-1865.md#sym-1864982)

Комментарий исходника

```
\brief Returns if a triangular patch is parametrically rotated 180 degrees
```

<a id="sym-1864975"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::IsRegular

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchParam.h, строка 211 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::IsRegular() const
```

AST · строки 211–211

```
211 Возвращает (unpack(field1,1,5) != 0)
```

<a id="sym-1864976"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::pack

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchParam.h, строка 217 · function

```
unsigned int OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::pack(unsigned int value,int width,int offset) const
```

AST · строки 217–219

```
218 Возвращает (unsigned int)((value & ((1<<width)-1)) << offset)
```

<a id="sym-1864977"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::unpack

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchParam.h, строка 221 · function

```
unsigned int OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::unpack(unsigned int value,int width,int offset) const
```

AST · строки 221–223

```
222 Возвращает (unsigned int)((value >> offset) & ((1<<width)-1))
```

<a id="sym-1864978"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::Set

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchParam.h, строка 232 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::Set(Index faceid,short u,short v,unsigned short depth,bool nonquad,unsigned short boundary,unsigned short transition,bool regular)
```

AST · строки 232–245

```
236 Записывает в field0 значение pack(faceid, 28, 0) | pack(transition, 4, 28)
239 Записывает в field1 значение pack(u, 10, 22) | pack(v, 10, 12) | pack(boundary, 5, 7) | pack(regular, 1, 5) | pack(nonquad, 1, 4) | pack(depth, 4, 0)
```

<a id="sym-1864979"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::GetParamFraction

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchParam.h, строка 248 · function

```
float OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::GetParamFraction() const
```

AST · строки 248–250

```
249 Возвращает 1.0f / (float)(1 << (GetDepth() - NonQuadRoot()))
```

<a id="sym-1864980"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::Normalize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchParam.h, строка 254 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::Normalize(REAL & u,REAL & v) const
```

AST · строки 254–260

```
256 Объявляет — REAL fracInv = (REAL)(1.0f / GetParamFraction());
258 Записывает в u значение u * fracInv - (REAL)GetU()
259 Записывает в v значение v * fracInv - (REAL)GetV()
```

<a id="sym-1864981"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::Unnormalize

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchParam.h, строка 264 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::Unnormalize(REAL & u,REAL & v) const
```

AST · строки 264–270

```
266 Объявляет — REAL frac = (REAL)GetParamFraction();
268 Записывает в u значение (u + (REAL)GetU()) * frac
269 Записывает в v значение (v + (REAL)GetV()) * frac
```

<a id="sym-1864982"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::IsTriangleRotated

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchParam.h, строка 273 · function

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::IsTriangleRotated() const
```

AST · строки 273–276

```
275 Возвращает (GetU() + GetV()) >= (1 << GetDepth())
```

<a id="sym-1864983"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::NormalizeTriangle

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchParam.h, строка 280 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::NormalizeTriangle(REAL & u,REAL & v) const
```

AST · строки 280–291

```
282 Если (IsTriangleRotated())
283   Объявляет — REAL fracInv = (REAL)(1.0f / GetParamFraction());
285   Объявляет — int depthFactor = 1 << GetDepth();
286   Записывает в u значение (REAL)(depthFactor - GetU()) - (u * fracInv)
287   Записывает в v значение (REAL)(depthFactor - GetV()) - (v * fracInv)
288 Иначе
289   Вызывает Normalize(u, v)
```

<a id="sym-1864984"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::UnnormalizeTriangle

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchParam.h, строка 295 · function

```
void OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchParam::UnnormalizeTriangle(REAL & u,REAL & v) const
```

AST · строки 295–306

```
297 Если (IsTriangleRotated())
298   Объявляет — REAL frac = GetParamFraction();
300   Объявляет — int depthFactor = 1 << GetDepth();
301   Записывает в u значение ((REAL)(depthFactor - GetU()) - u) * frac
302   Записывает в v значение ((REAL)(depthFactor - GetV()) - v) * frac
303 Иначе
304   Вызывает Unnormalize(u, v)
```

<a id="sym-1864985"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::PatchTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 58 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::PatchTable(PatchTable const & src)
```

Комментарий исходника

```
\brief Copy constructor
```

<a id="sym-1864986"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::~PatchTable

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 61 · prototype

```
OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::~PatchTable()
```

Комментарий исходника

```
\brief Destructor
```

<a id="sym-1864987"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::IsFeatureAdaptive

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 64 · prototype

```
bool OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::IsFeatureAdaptive() const
```

Комментарий исходника

```
\brief True if the patches are of feature adaptive types
```

<a id="sym-1864988"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetNumControlVerticesTotal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 67 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetNumControlVerticesTotal() const
```

AST · строки 67–69

```
68 Возвращает (int)_patchVerts.size()
```

<a id="sym-1864989"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetNumPatchesTotal

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 72 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetNumPatchesTotal() const
```

Комментарий исходника

```
\brief Returns the total number of patches stored in the table
```

<a id="sym-1864990"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetMaxValence

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 75 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetMaxValence() const
```

AST · строки 75–75

```
75 Возвращает _maxValence
```

<a id="sym-1864991"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetNumPtexFaces

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 78 · function

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetNumPtexFaces() const
```

AST · строки 78–78

```
78 Возвращает _numPtexFaces
```

<a id="sym-1864992"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchDescriptor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 90 · prototype

```
PatchDescriptor OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchDescriptor(PatchHandle const & handle) const
```

Комментарий исходника

```
\brief Returns the PatchDescriptor for the patch identified by \p handle
```

<a id="sym-1864993"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 93 · prototype

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchVertices(PatchHandle const & handle) const
```

Комментарий исходника

```
\brief Returns the control vertex indices for the patch identified by \p handle
```

<a id="sym-1864994"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchParam

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 96 · prototype

```
PatchParam OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchParam(PatchHandle const & handle) const
```

Комментарий исходника

```
\brief Returns a PatchParam for the patch identified by \p handle
```

<a id="sym-1864995"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 99 · prototype

```
ConstIndexArray OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchVertices(int array,int patch) const
```

Комментарий исходника

```
\brief Returns the control vertex indices for \p patch in \p array
```

<a id="sym-1864996"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchParam

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 102 · prototype

```
PatchParam OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchParam(int array,int patch) const
```

Комментарий исходника

```
\brief Returns the PatchParam for \p patch in \p array
```

<a id="sym-1864997"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetNumPatchArrays

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 115 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetNumPatchArrays() const
```

Комментарий исходника

```
\brief Returns the number of patch arrays in the table
```

<a id="sym-1864998"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetNumPatches

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 118 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetNumPatches(int array) const
```

Комментарий исходника

```
\brief Returns the number of patches in \p array
```

<a id="sym-1864999"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetNumControlVertices

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 121 · prototype

```
int OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetNumControlVertices(int array) const
```

Комментарий исходника

```
\brief Returns the number of control vertices in \p array
```

<a id="sym-1865000"></a>

## OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchArrayDescriptor

Source/ThirdParty/OpenSubdiv/Deploy/OpenSubdiv-3.7.0/include/opensubdiv/far/patchTable.h, строка 124 · prototype

```
PatchDescriptor OpenSubdiv::OPENSUBDIV_VERSION::Far::PatchTable::GetPatchArrayDescriptor(int array) const
```

Комментарий исходника

```
\brief Returns the PatchDescriptor for the patches in \p array
```

