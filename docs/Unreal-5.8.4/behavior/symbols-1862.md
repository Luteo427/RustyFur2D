# Записи 1861001–1862000

[По модулям](README.md) · [Предыдущий том](symbols-1861.md) · [Следующий том](symbols-1863.md)

<a id="sym-1861001"></a>

## CMAC_CTX_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cmac.h, строка 25 · prototype

```
void CMAC_CTX_cleanup(CMAC_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861002"></a>

## CMAC_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cmac.h, строка 26 · prototype

```
void CMAC_CTX_free(CMAC_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861003"></a>

## CMAC_CTX_get0_cipher_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cmac.h, строка 27 · prototype

```
EVP_CIPHER_CTX * CMAC_CTX_get0_cipher_ctx(CMAC_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861004"></a>

## CMAC_CTX_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cmac.h, строка 28 · prototype

```
int CMAC_CTX_copy(CMAC_CTX * out,const CMAC_CTX * in)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861005"></a>

## CMAC_Init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cmac.h, строка 30 · prototype

```
int CMAC_Init(CMAC_CTX * ctx,const void * key,size_t keylen,const EVP_CIPHER * cipher,ENGINE * impl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861006"></a>

## CMAC_Update

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cmac.h, строка 32 · prototype

```
int CMAC_Update(CMAC_CTX * ctx,const void * data,size_t dlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861007"></a>

## CMAC_Final

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cmac.h, строка 33 · prototype

```
int CMAC_Final(CMAC_CTX * ctx,unsigned char * out,size_t * poutlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861008"></a>

## CMAC_resume

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cmac.h, строка 34 · prototype

```
int CMAC_resume(CMAC_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861009"></a>

## DEFINE_STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 34 · prototype

```
CMS_SignerInfo DEFINE_STACK_OF(CMS_RecipientEncryptedKey)
```

[Одноимённые определения макроса](macros.md#macro-449)

<a id="sym-1861010"></a>

## CMS_dataInit

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 79 · prototype

```
BIO * CMS_dataInit(CMS_ContentInfo * cms,BIO * icont)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861011"></a>

## CMS_dataFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 80 · prototype

```
int CMS_dataFinal(CMS_ContentInfo * cms,BIO * bio)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861012"></a>

## CMS_get0_content

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 82 · prototype

```
ASN1_OCTET_STRING ** CMS_get0_content(CMS_ContentInfo * cms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861013"></a>

## CMS_is_detached

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 83 · prototype

```
int CMS_is_detached(CMS_ContentInfo * cms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861014"></a>

## CMS_set_detached

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 84 · prototype

```
int CMS_set_detached(CMS_ContentInfo * cms,int detached)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861015"></a>

## DECLARE_PEM_rw_const

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 87 · prototype

```
DECLARE_PEM_rw_const(CMS,CMS_ContentInfo)
```

[Одноимённые определения макроса](macros.md#macro-351)

<a id="sym-1861016"></a>

## d2i_CMS_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 90 · prototype

```
CMS_ContentInfo * d2i_CMS_bio(BIO * bp,CMS_ContentInfo ** cms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861017"></a>

## i2d_CMS_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 91 · prototype

```
int i2d_CMS_bio(BIO * bp,CMS_ContentInfo * cms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861018"></a>

## BIO_new_CMS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 93 · prototype

```
BIO * BIO_new_CMS(BIO * out,CMS_ContentInfo * cms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861019"></a>

## i2d_CMS_bio_stream

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 94 · prototype

```
int i2d_CMS_bio_stream(BIO * out,CMS_ContentInfo * cms,BIO * in,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861020"></a>

## PEM_write_bio_CMS_stream

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 95 · prototype

```
int PEM_write_bio_CMS_stream(BIO * out,CMS_ContentInfo * cms,BIO * in,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861021"></a>

## SMIME_read_CMS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 97 · prototype

```
CMS_ContentInfo * SMIME_read_CMS(BIO * bio,BIO ** bcont)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861022"></a>

## SMIME_write_CMS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 98 · prototype

```
int SMIME_write_CMS(BIO * bio,CMS_ContentInfo * cms,BIO * data,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861023"></a>

## CMS_final

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 100 · prototype

```
int CMS_final(CMS_ContentInfo * cms,BIO * data,BIO * dcont,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861024"></a>

## CMS_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 103 · prototype

```
CMS_ContentInfo * CMS_sign(X509 * signcert,EVP_PKEY * pkey,STACK_OF (X509)* certs,BIO * data,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861025"></a>

## CMS_sign_receipt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 107 · prototype

```
CMS_ContentInfo * CMS_sign_receipt(CMS_SignerInfo * si,X509 * signcert,EVP_PKEY * pkey,STACK_OF (X509)* certs,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861026"></a>

## CMS_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 111 · prototype

```
int CMS_data(CMS_ContentInfo * cms,BIO * out,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861027"></a>

## CMS_data_create

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 112 · prototype

```
CMS_ContentInfo * CMS_data_create(BIO * in,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861028"></a>

## CMS_digest_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 114 · prototype

```
int CMS_digest_verify(CMS_ContentInfo * cms,BIO * dcont,BIO * out,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861029"></a>

## CMS_digest_create

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 116 · prototype

```
CMS_ContentInfo * CMS_digest_create(BIO * in,const EVP_MD * md,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861030"></a>

## CMS_EncryptedData_decrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 119 · prototype

```
int CMS_EncryptedData_decrypt(CMS_ContentInfo * cms,const unsigned char * key,size_t keylen,BIO * dcont,BIO * out,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861031"></a>

## CMS_EncryptedData_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 123 · prototype

```
CMS_ContentInfo * CMS_EncryptedData_encrypt(BIO * in,const EVP_CIPHER * cipher,const unsigned char * key,size_t keylen,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861032"></a>

## CMS_EncryptedData_set1_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 127 · prototype

```
int CMS_EncryptedData_set1_key(CMS_ContentInfo * cms,const EVP_CIPHER * ciph,const unsigned char * key,size_t keylen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861033"></a>

## CMS_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 130 · prototype

```
int CMS_verify(CMS_ContentInfo * cms,STACK_OF (X509)* certs,X509_STORE * store,BIO * dcont,BIO * out,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861034"></a>

## CMS_verify_receipt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 133 · prototype

```
int CMS_verify_receipt(CMS_ContentInfo * rcms,CMS_ContentInfo * ocms,STACK_OF (X509)* certs,X509_STORE * store,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861035"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 137 · prototype

```
STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1861036"></a>

## CMS_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 139 · prototype

```
CMS_ContentInfo * CMS_encrypt(STACK_OF (X509)* certs,BIO * in,const EVP_CIPHER * cipher,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861037"></a>

## CMS_decrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 142 · prototype

```
int CMS_decrypt(CMS_ContentInfo * cms,EVP_PKEY * pkey,X509 * cert,BIO * dcont,BIO * out,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861038"></a>

## CMS_decrypt_set1_pkey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 145 · prototype

```
int CMS_decrypt_set1_pkey(CMS_ContentInfo * cms,EVP_PKEY * pk,X509 * cert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861039"></a>

## CMS_decrypt_set1_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 146 · prototype

```
int CMS_decrypt_set1_key(CMS_ContentInfo * cms,unsigned char * key,size_t keylen,const unsigned char * id,size_t idlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861040"></a>

## CMS_decrypt_set1_password

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 149 · prototype

```
int CMS_decrypt_set1_password(CMS_ContentInfo * cms,unsigned char * pass,ossl_ssize_t passlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861041"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 152 · prototype

```
STACK_OF(CMS_RecipientInfo)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1861042"></a>

## CMS_RecipientInfo_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 153 · prototype

```
int CMS_RecipientInfo_type(CMS_RecipientInfo * ri)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861043"></a>

## CMS_RecipientInfo_get0_pkey_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 154 · prototype

```
EVP_PKEY_CTX * CMS_RecipientInfo_get0_pkey_ctx(CMS_RecipientInfo * ri)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861044"></a>

## CMS_EnvelopedData_create

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 155 · prototype

```
CMS_ContentInfo * CMS_EnvelopedData_create(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861045"></a>

## CMS_add1_recipient_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 156 · prototype

```
CMS_RecipientInfo * CMS_add1_recipient_cert(CMS_ContentInfo * cms,X509 * recip,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861046"></a>

## CMS_RecipientInfo_set0_pkey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 158 · prototype

```
int CMS_RecipientInfo_set0_pkey(CMS_RecipientInfo * ri,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861047"></a>

## CMS_RecipientInfo_ktri_cert_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 159 · prototype

```
int CMS_RecipientInfo_ktri_cert_cmp(CMS_RecipientInfo * ri,X509 * cert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861048"></a>

## CMS_RecipientInfo_ktri_get0_algs

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 160 · prototype

```
int CMS_RecipientInfo_ktri_get0_algs(CMS_RecipientInfo * ri,EVP_PKEY ** pk,X509 ** recip,X509_ALGOR ** palg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861049"></a>

## CMS_RecipientInfo_ktri_get0_signer_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 163 · prototype

```
int CMS_RecipientInfo_ktri_get0_signer_id(CMS_RecipientInfo * ri,ASN1_OCTET_STRING ** keyid,X509_NAME ** issuer,ASN1_INTEGER ** sno)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861050"></a>

## CMS_add0_recipient_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 168 · prototype

```
CMS_RecipientInfo * CMS_add0_recipient_key(CMS_ContentInfo * cms,int nid,unsigned char * key,size_t keylen,unsigned char * id,size_t idlen,ASN1_GENERALIZEDTIME * date,ASN1_OBJECT * otherTypeId,ASN1_TYPE * otherType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861051"></a>

## CMS_RecipientInfo_kekri_get0_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 175 · prototype

```
int CMS_RecipientInfo_kekri_get0_id(CMS_RecipientInfo * ri,X509_ALGOR ** palg,ASN1_OCTET_STRING ** pid,ASN1_GENERALIZEDTIME ** pdate,ASN1_OBJECT ** potherid,ASN1_TYPE ** pothertype)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861052"></a>

## CMS_RecipientInfo_set0_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 182 · prototype

```
int CMS_RecipientInfo_set0_key(CMS_RecipientInfo * ri,unsigned char * key,size_t keylen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861053"></a>

## CMS_RecipientInfo_kekri_id_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 185 · prototype

```
int CMS_RecipientInfo_kekri_id_cmp(CMS_RecipientInfo * ri,const unsigned char * id,size_t idlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861054"></a>

## CMS_RecipientInfo_set0_password

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 188 · prototype

```
int CMS_RecipientInfo_set0_password(CMS_RecipientInfo * ri,unsigned char * pass,ossl_ssize_t passlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861055"></a>

## CMS_add0_recipient_password

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 192 · prototype

```
CMS_RecipientInfo * CMS_add0_recipient_password(CMS_ContentInfo * cms,int iter,int wrap_nid,int pbe_nid,unsigned char * pass,ossl_ssize_t passlen,const EVP_CIPHER * kekciph)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861056"></a>

## CMS_RecipientInfo_decrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 199 · prototype

```
int CMS_RecipientInfo_decrypt(CMS_ContentInfo * cms,CMS_RecipientInfo * ri)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861057"></a>

## CMS_RecipientInfo_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 200 · prototype

```
int CMS_RecipientInfo_encrypt(CMS_ContentInfo * cms,CMS_RecipientInfo * ri)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861058"></a>

## CMS_uncompress

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 202 · prototype

```
int CMS_uncompress(CMS_ContentInfo * cms,BIO * dcont,BIO * out,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861059"></a>

## CMS_compress

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 204 · prototype

```
CMS_ContentInfo * CMS_compress(BIO * in,int comp_nid,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861060"></a>

## CMS_set1_eContentType

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 206 · prototype

```
int CMS_set1_eContentType(CMS_ContentInfo * cms,const ASN1_OBJECT * oid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861061"></a>

## CMS_get0_eContentType

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 207 · prototype

```
const ASN1_OBJECT * CMS_get0_eContentType(CMS_ContentInfo * cms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861062"></a>

## CMS_add0_CertificateChoices

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 209 · prototype

```
CMS_CertificateChoices * CMS_add0_CertificateChoices(CMS_ContentInfo * cms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861063"></a>

## CMS_add0_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 210 · prototype

```
int CMS_add0_cert(CMS_ContentInfo * cms,X509 * cert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861064"></a>

## CMS_add1_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 211 · prototype

```
int CMS_add1_cert(CMS_ContentInfo * cms,X509 * cert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861065"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 212 · prototype

```
STACK_OF(X509)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1861066"></a>

## CMS_add0_RevocationInfoChoice

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 214 · prototype

```
CMS_RevocationInfoChoice * CMS_add0_RevocationInfoChoice(CMS_ContentInfo * cms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861067"></a>

## CMS_add0_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 215 · prototype

```
int CMS_add0_crl(CMS_ContentInfo * cms,X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861068"></a>

## CMS_add1_crl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 216 · prototype

```
int CMS_add1_crl(CMS_ContentInfo * cms,X509_CRL * crl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861069"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 217 · prototype

```
STACK_OF(X509_CRL)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1861070"></a>

## CMS_SignedData_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 219 · prototype

```
int CMS_SignedData_init(CMS_ContentInfo * cms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861071"></a>

## CMS_add1_signer

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 220 · prototype

```
CMS_SignerInfo * CMS_add1_signer(CMS_ContentInfo * cms,X509 * signer,EVP_PKEY * pk,const EVP_MD * md,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861072"></a>

## CMS_SignerInfo_get0_pkey_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 223 · prototype

```
EVP_PKEY_CTX * CMS_SignerInfo_get0_pkey_ctx(CMS_SignerInfo * si)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861073"></a>

## CMS_SignerInfo_get0_md_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 224 · prototype

```
EVP_MD_CTX * CMS_SignerInfo_get0_md_ctx(CMS_SignerInfo * si)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861074"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 225 · prototype

```
STACK_OF(CMS_SignerInfo)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1861075"></a>

## CMS_SignerInfo_set1_signer_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 227 · prototype

```
void CMS_SignerInfo_set1_signer_cert(CMS_SignerInfo * si,X509 * signer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861076"></a>

## CMS_SignerInfo_get0_signer_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 228 · prototype

```
int CMS_SignerInfo_get0_signer_id(CMS_SignerInfo * si,ASN1_OCTET_STRING ** keyid,X509_NAME ** issuer,ASN1_INTEGER ** sno)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861077"></a>

## CMS_SignerInfo_cert_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 231 · prototype

```
int CMS_SignerInfo_cert_cmp(CMS_SignerInfo * si,X509 * cert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861078"></a>

## CMS_set1_signers_certs

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 232 · prototype

```
int CMS_set1_signers_certs(CMS_ContentInfo * cms,STACK_OF (X509)* certs,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861079"></a>

## CMS_SignerInfo_get0_algs

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 234 · prototype

```
void CMS_SignerInfo_get0_algs(CMS_SignerInfo * si,EVP_PKEY ** pk,X509 ** signer,X509_ALGOR ** pdig,X509_ALGOR ** psig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861080"></a>

## CMS_SignerInfo_get0_signature

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 237 · prototype

```
ASN1_OCTET_STRING * CMS_SignerInfo_get0_signature(CMS_SignerInfo * si)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861081"></a>

## CMS_SignerInfo_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 238 · prototype

```
int CMS_SignerInfo_sign(CMS_SignerInfo * si)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861082"></a>

## CMS_SignerInfo_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 239 · prototype

```
int CMS_SignerInfo_verify(CMS_SignerInfo * si)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861083"></a>

## CMS_SignerInfo_verify_content

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 240 · prototype

```
int CMS_SignerInfo_verify_content(CMS_SignerInfo * si,BIO * chain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861084"></a>

## CMS_add_smimecap

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 242 · prototype

```
int CMS_add_smimecap(CMS_SignerInfo * si,STACK_OF (X509_ALGOR)* algs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861085"></a>

## CMS_add_simple_smimecap

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 243 · prototype

```
int CMS_add_simple_smimecap(STACK_OF (X509_ALGOR)** algs,int algnid,int keysize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861086"></a>

## CMS_add_standard_smimecap

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 245 · prototype

```
int CMS_add_standard_smimecap(STACK_OF (X509_ALGOR)** smcap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861087"></a>

## CMS_signed_get_attr_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 247 · prototype

```
int CMS_signed_get_attr_count(const CMS_SignerInfo * si)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861088"></a>

## CMS_signed_get_attr_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 248 · prototype

```
int CMS_signed_get_attr_by_NID(const CMS_SignerInfo * si,int nid,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861089"></a>

## CMS_signed_get_attr_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 250 · prototype

```
int CMS_signed_get_attr_by_OBJ(const CMS_SignerInfo * si,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861090"></a>

## CMS_signed_get_attr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 252 · prototype

```
X509_ATTRIBUTE * CMS_signed_get_attr(const CMS_SignerInfo * si,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861091"></a>

## CMS_signed_delete_attr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 253 · prototype

```
X509_ATTRIBUTE * CMS_signed_delete_attr(CMS_SignerInfo * si,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861092"></a>

## CMS_signed_add1_attr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 254 · prototype

```
int CMS_signed_add1_attr(CMS_SignerInfo * si,X509_ATTRIBUTE * attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861093"></a>

## CMS_signed_add1_attr_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 255 · prototype

```
int CMS_signed_add1_attr_by_OBJ(CMS_SignerInfo * si,const ASN1_OBJECT * obj,int type,const void * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861094"></a>

## CMS_signed_add1_attr_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 258 · prototype

```
int CMS_signed_add1_attr_by_NID(CMS_SignerInfo * si,int nid,int type,const void * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861095"></a>

## CMS_signed_add1_attr_by_txt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 261 · prototype

```
int CMS_signed_add1_attr_by_txt(CMS_SignerInfo * si,const char * attrname,int type,const void * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861096"></a>

## CMS_signed_get0_data_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 264 · prototype

```
void * CMS_signed_get0_data_by_OBJ(CMS_SignerInfo * si,const ASN1_OBJECT * oid,int lastpos,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861097"></a>

## CMS_unsigned_get_attr_count

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 267 · prototype

```
int CMS_unsigned_get_attr_count(const CMS_SignerInfo * si)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861098"></a>

## CMS_unsigned_get_attr_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 268 · prototype

```
int CMS_unsigned_get_attr_by_NID(const CMS_SignerInfo * si,int nid,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861099"></a>

## CMS_unsigned_get_attr_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 270 · prototype

```
int CMS_unsigned_get_attr_by_OBJ(const CMS_SignerInfo * si,const ASN1_OBJECT * obj,int lastpos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861100"></a>

## CMS_unsigned_get_attr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 272 · prototype

```
X509_ATTRIBUTE * CMS_unsigned_get_attr(const CMS_SignerInfo * si,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861101"></a>

## CMS_unsigned_delete_attr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 273 · prototype

```
X509_ATTRIBUTE * CMS_unsigned_delete_attr(CMS_SignerInfo * si,int loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861102"></a>

## CMS_unsigned_add1_attr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 274 · prototype

```
int CMS_unsigned_add1_attr(CMS_SignerInfo * si,X509_ATTRIBUTE * attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861103"></a>

## CMS_unsigned_add1_attr_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 275 · prototype

```
int CMS_unsigned_add1_attr_by_OBJ(CMS_SignerInfo * si,const ASN1_OBJECT * obj,int type,const void * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861104"></a>

## CMS_unsigned_add1_attr_by_NID

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 278 · prototype

```
int CMS_unsigned_add1_attr_by_NID(CMS_SignerInfo * si,int nid,int type,const void * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861105"></a>

## CMS_unsigned_add1_attr_by_txt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 281 · prototype

```
int CMS_unsigned_add1_attr_by_txt(CMS_SignerInfo * si,const char * attrname,int type,const void * bytes,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861106"></a>

## CMS_unsigned_get0_data_by_OBJ

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 284 · prototype

```
void * CMS_unsigned_get0_data_by_OBJ(CMS_SignerInfo * si,ASN1_OBJECT * oid,int lastpos,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861107"></a>

## CMS_get1_ReceiptRequest

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 287 · prototype

```
int CMS_get1_ReceiptRequest(CMS_SignerInfo * si,CMS_ReceiptRequest ** prr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861108"></a>

## CMS_ReceiptRequest_create0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 288 · prototype

```
CMS_ReceiptRequest * CMS_ReceiptRequest_create0(unsigned char * id,int idlen,int allorfirst,STACK_OF (GENERAL_NAMES)* receiptList,STACK_OF (GENERAL_NAMES)* receiptsTo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861109"></a>

## CMS_add1_ReceiptRequest

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 293 · prototype

```
int CMS_add1_ReceiptRequest(CMS_SignerInfo * si,CMS_ReceiptRequest * rr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861110"></a>

## CMS_ReceiptRequest_get0_values

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 294 · prototype

```
void CMS_ReceiptRequest_get0_values(CMS_ReceiptRequest * rr,ASN1_STRING ** pcid,int * pallorfirst,STACK_OF (GENERAL_NAMES)** plist,STACK_OF (GENERAL_NAMES)** prto)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861111"></a>

## CMS_RecipientInfo_kari_get0_alg

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 299 · prototype

```
int CMS_RecipientInfo_kari_get0_alg(CMS_RecipientInfo * ri,X509_ALGOR ** palg,ASN1_OCTET_STRING ** pukm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861112"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 302 · prototype

```
STACK_OF(CMS_RecipientEncryptedKey)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1861113"></a>

## CMS_RecipientInfo_kari_get0_orig_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 305 · prototype

```
int CMS_RecipientInfo_kari_get0_orig_id(CMS_RecipientInfo * ri,X509_ALGOR ** pubalg,ASN1_BIT_STRING ** pubkey,ASN1_OCTET_STRING ** keyid,X509_NAME ** issuer,ASN1_INTEGER ** sno)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861114"></a>

## CMS_RecipientInfo_kari_orig_id_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 312 · prototype

```
int CMS_RecipientInfo_kari_orig_id_cmp(CMS_RecipientInfo * ri,X509 * cert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861115"></a>

## CMS_RecipientEncryptedKey_get0_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 314 · prototype

```
int CMS_RecipientEncryptedKey_get0_id(CMS_RecipientEncryptedKey * rek,ASN1_OCTET_STRING ** keyid,ASN1_GENERALIZEDTIME ** tm,CMS_OtherKeyAttribute ** other,X509_NAME ** issuer,ASN1_INTEGER ** sno)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861116"></a>

## CMS_RecipientEncryptedKey_cert_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 319 · prototype

```
int CMS_RecipientEncryptedKey_cert_cmp(CMS_RecipientEncryptedKey * rek,X509 * cert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861117"></a>

## CMS_RecipientInfo_kari_set0_pkey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 321 · prototype

```
int CMS_RecipientInfo_kari_set0_pkey(CMS_RecipientInfo * ri,EVP_PKEY * pk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861118"></a>

## CMS_RecipientInfo_kari_get0_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 322 · prototype

```
EVP_CIPHER_CTX * CMS_RecipientInfo_kari_get0_ctx(CMS_RecipientInfo * ri)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861119"></a>

## CMS_RecipientInfo_kari_decrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 323 · prototype

```
int CMS_RecipientInfo_kari_decrypt(CMS_ContentInfo * cms,CMS_RecipientInfo * ri,CMS_RecipientEncryptedKey * rek)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861120"></a>

## CMS_SharedInfo_encode

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cms.h, строка 327 · prototype

```
int CMS_SharedInfo_encode(unsigned char ** pder,X509_ALGOR * kekalg,ASN1_OCTET_STRING * ukm,int keylen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861121"></a>

## ERR_load_CMS_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cmserr.h, строка 25 · prototype

```
int ERR_load_CMS_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861122"></a>

## COMP_CTX_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/comp.h, строка 24 · prototype

```
COMP_CTX * COMP_CTX_new(COMP_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861123"></a>

## COMP_CTX_get_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/comp.h, строка 25 · prototype

```
const COMP_METHOD * COMP_CTX_get_method(const COMP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861124"></a>

## COMP_CTX_get_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/comp.h, строка 26 · prototype

```
int COMP_CTX_get_type(const COMP_CTX * comp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861125"></a>

## COMP_get_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/comp.h, строка 27 · prototype

```
int COMP_get_type(const COMP_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861126"></a>

## COMP_get_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/comp.h, строка 28 · prototype

```
const char * COMP_get_name(const COMP_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861127"></a>

## COMP_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/comp.h, строка 29 · prototype

```
void COMP_CTX_free(COMP_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861128"></a>

## COMP_compress_block

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/comp.h, строка 31 · prototype

```
int COMP_compress_block(COMP_CTX * ctx,unsigned char * out,int olen,unsigned char * in,int ilen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861129"></a>

## COMP_expand_block

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/comp.h, строка 33 · prototype

```
int COMP_expand_block(COMP_CTX * ctx,unsigned char * out,int olen,unsigned char * in,int ilen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861130"></a>

## COMP_zlib

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/comp.h, строка 36 · prototype

```
COMP_METHOD * COMP_zlib(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861131"></a>

## BIO_f_zlib

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/comp.h, строка 44 · prototype

```
const BIO_METHOD * BIO_f_zlib(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861132"></a>

## ERR_load_COMP_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/comperr.h, строка 25 · prototype

```
int ERR_load_COMP_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861133"></a>

## DEFINE_LHASH_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 31 · prototype

```
CONF_VALUE DEFINE_LHASH_OF(CONF_VALUE)
```

[Одноимённые определения макроса](macros.md#macro-421)

<a id="sym-1861134"></a>

## CONF_set_default_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 69 · prototype

```
int CONF_set_default_method(CONF_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861135"></a>

## CONF_set_nconf

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 70 · prototype

```
void CONF_set_nconf(CONF * conf,LHASH_OF (CONF_VALUE)* hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861136"></a>

## LHASH_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 71 · prototype

```
LHASH_OF(CONF_VALUE)
```

[Одноимённые определения макроса](macros.md#macro-1521)

<a id="sym-1861137"></a>

## LHASH_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 74 · prototype

```
LHASH_OF(CONF_VALUE)
```

[Одноимённые определения макроса](macros.md#macro-1521)

<a id="sym-1861138"></a>

## LHASH_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 77 · prototype

```
LHASH_OF(CONF_VALUE)
```

[Одноимённые определения макроса](macros.md#macro-1521)

<a id="sym-1861139"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 79 · prototype

```
STACK_OF(CONF_VALUE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1861140"></a>

## CONF_get_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 81 · prototype

```
char * CONF_get_string(LHASH_OF (CONF_VALUE)* conf,const char * group,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861141"></a>

## CONF_get_number

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 83 · prototype

```
long CONF_get_number(LHASH_OF (CONF_VALUE)* conf,const char * group,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861142"></a>

## CONF_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 85 · prototype

```
void CONF_free(LHASH_OF (CONF_VALUE)* conf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861143"></a>

## CONF_dump_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 87 · prototype

```
int CONF_dump_fp(LHASH_OF (CONF_VALUE)* conf,FILE * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861144"></a>

## CONF_dump_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 89 · prototype

```
int CONF_dump_bio(LHASH_OF (CONF_VALUE)* conf,BIO * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861145"></a>

## conf_st::LHASH_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 106 · prototype

```
conf_st::LHASH_OF(CONF_VALUE)
```

[Одноимённые определения макроса](macros.md#macro-1521)

<a id="sym-1861146"></a>

## NCONF_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 109 · prototype

```
CONF * NCONF_new(CONF_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861147"></a>

## NCONF_default

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 110 · prototype

```
CONF_METHOD * NCONF_default(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861148"></a>

## NCONF_WIN32

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 111 · prototype

```
CONF_METHOD * NCONF_WIN32(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861149"></a>

## NCONF_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 112 · prototype

```
void NCONF_free(CONF * conf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861150"></a>

## NCONF_free_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 113 · prototype

```
void NCONF_free_data(CONF * conf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861151"></a>

## NCONF_load

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 115 · prototype

```
int NCONF_load(CONF * conf,const char * file,long * eline)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861152"></a>

## NCONF_load_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 117 · prototype

```
int NCONF_load_fp(CONF * conf,FILE * fp,long * eline)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861153"></a>

## NCONF_load_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 119 · prototype

```
int NCONF_load_bio(CONF * conf,BIO * bp,long * eline)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861154"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 120 · prototype

```
STACK_OF(CONF_VALUE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1861155"></a>

## NCONF_get_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 122 · prototype

```
char * NCONF_get_string(const CONF * conf,const char * group,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861156"></a>

## NCONF_get_number_e

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 123 · prototype

```
int NCONF_get_number_e(const CONF * conf,const char * group,const char * name,long * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861157"></a>

## NCONF_dump_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 126 · prototype

```
int NCONF_dump_fp(const CONF * conf,FILE * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861158"></a>

## NCONF_dump_bio

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 128 · prototype

```
int NCONF_dump_bio(const CONF * conf,BIO * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861159"></a>

## CONF_modules_load

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 134 · prototype

```
int CONF_modules_load(const CONF * cnf,const char * appname,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861160"></a>

## CONF_modules_load_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 136 · prototype

```
int CONF_modules_load_file(const char * filename,const char * appname,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861161"></a>

## CONF_modules_unload

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 138 · prototype

```
void CONF_modules_unload(int all)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861162"></a>

## CONF_modules_finish

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 139 · prototype

```
void CONF_modules_finish(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861163"></a>

## CONF_module_add

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 143 · prototype

```
int CONF_module_add(const char * name,conf_init_func * ifunc,conf_finish_func * ffunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861164"></a>

## CONF_imodule_get_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 146 · prototype

```
const char * CONF_imodule_get_name(const CONF_IMODULE * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861165"></a>

## CONF_imodule_get_value

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 147 · prototype

```
const char * CONF_imodule_get_value(const CONF_IMODULE * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861166"></a>

## CONF_imodule_get_usr_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 148 · prototype

```
void * CONF_imodule_get_usr_data(const CONF_IMODULE * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861167"></a>

## CONF_imodule_set_usr_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 149 · prototype

```
void CONF_imodule_set_usr_data(CONF_IMODULE * md,void * usr_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861168"></a>

## CONF_imodule_get_module

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 150 · prototype

```
CONF_MODULE * CONF_imodule_get_module(const CONF_IMODULE * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861169"></a>

## CONF_imodule_get_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 151 · prototype

```
unsigned long CONF_imodule_get_flags(const CONF_IMODULE * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861170"></a>

## CONF_imodule_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 152 · prototype

```
void CONF_imodule_set_flags(CONF_IMODULE * md,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861171"></a>

## CONF_module_get_usr_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 153 · prototype

```
void * CONF_module_get_usr_data(CONF_MODULE * pmod)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861172"></a>

## CONF_module_set_usr_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 154 · prototype

```
void CONF_module_set_usr_data(CONF_MODULE * pmod,void * usr_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861173"></a>

## CONF_get1_default_config_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 156 · prototype

```
char * CONF_get1_default_config_file(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861174"></a>

## CONF_parse_list

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 158 · prototype

```
int CONF_parse_list(const char * list,int sep,int nospc,int (* list_cb)(const char * elem,int len,void * usr),void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861175"></a>

## OPENSSL_load_builtin_modules

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf.h, строка 162 · prototype

```
void OPENSSL_load_builtin_modules(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861176"></a>

## _CONF_new_section

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf_api.h, строка 21 · prototype

```
CONF_VALUE * _CONF_new_section(CONF * conf,const char * section)
```

Комментарий исходника

```
Up until OpenSSL 0.9.5a, this was new_section
```

<a id="sym-1861177"></a>

## _CONF_get_section

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf_api.h, строка 23 · prototype

```
CONF_VALUE * _CONF_get_section(const CONF * conf,const char * section)
```

Комментарий исходника

```
Up until OpenSSL 0.9.5a, this was get_section
```

<a id="sym-1861178"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf_api.h, строка 25 · prototype

```
STACK_OF(CONF_VALUE)
```

[Одноимённые определения макроса](macros.md#macro-1830)

Комментарий исходника

```
Up until OpenSSL 0.9.5a, this was CONF_get_section
```

<a id="sym-1861179"></a>

## _CONF_add_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf_api.h, строка 28 · prototype

```
int _CONF_add_string(CONF * conf,CONF_VALUE * section,CONF_VALUE * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861180"></a>

## _CONF_get_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf_api.h, строка 29 · prototype

```
char * _CONF_get_string(const CONF * conf,const char * section,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861181"></a>

## _CONF_get_number

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf_api.h, строка 31 · prototype

```
long _CONF_get_number(const CONF * conf,const char * section,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861182"></a>

## _CONF_new_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf_api.h, строка 34 · prototype

```
int _CONF_new_data(CONF * conf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861183"></a>

## _CONF_free_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conf_api.h, строка 35 · prototype

```
void _CONF_free_data(CONF * conf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861184"></a>

## ERR_load_CONF_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/conferr.h, строка 21 · prototype

```
int ERR_load_CONF_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861185"></a>

## CRYPTO_THREAD_lock_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 69 · prototype

```
CRYPTO_RWLOCK * CRYPTO_THREAD_lock_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861186"></a>

## CRYPTO_THREAD_read_lock

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 70 · prototype

```
int CRYPTO_THREAD_read_lock(CRYPTO_RWLOCK * lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861187"></a>

## CRYPTO_THREAD_write_lock

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 71 · prototype

```
int CRYPTO_THREAD_write_lock(CRYPTO_RWLOCK * lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861188"></a>

## CRYPTO_THREAD_unlock

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 72 · prototype

```
int CRYPTO_THREAD_unlock(CRYPTO_RWLOCK * lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861189"></a>

## CRYPTO_THREAD_lock_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 73 · prototype

```
void CRYPTO_THREAD_lock_free(CRYPTO_RWLOCK * lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861190"></a>

## CRYPTO_atomic_add

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 75 · prototype

```
int CRYPTO_atomic_add(int * val,int amount,int * ret,CRYPTO_RWLOCK * lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861191"></a>

## crypto_ex_data_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 87 · prototype

```
crypto_ex_data_st::STACK_OF(void)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1861192"></a>

## DEFINE_STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 89 · prototype

```
DEFINE_STACK_OF(void)
```

[Одноимённые определения макроса](macros.md#macro-449)

<a id="sym-1861193"></a>

## OPENSSL_strlcpy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 146 · prototype

```
size_t OPENSSL_strlcpy(char * dst,const char * src,size_t siz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861194"></a>

## OPENSSL_strlcat

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 147 · prototype

```
size_t OPENSSL_strlcat(char * dst,const char * src,size_t siz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861195"></a>

## OPENSSL_strnlen

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 148 · prototype

```
size_t OPENSSL_strnlen(const char * str,size_t maxlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861196"></a>

## OPENSSL_buf2hexstr

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 149 · prototype

```
char * OPENSSL_buf2hexstr(const unsigned char * buffer,long len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861197"></a>

## OPENSSL_hexstr2buf

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 150 · prototype

```
unsigned char * OPENSSL_hexstr2buf(const char * str,long * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861198"></a>

## OPENSSL_hexchar2int

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 151 · prototype

```
int OPENSSL_hexchar2int(unsigned char c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861199"></a>

## OpenSSL_version_num

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 155 · prototype

```
unsigned long OpenSSL_version_num(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861200"></a>

## OpenSSL_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 156 · prototype

```
const char * OpenSSL_version(int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861201"></a>

## OPENSSL_issetugid

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 164 · prototype

```
int OPENSSL_issetugid(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861202"></a>

## CRYPTO_get_ex_new_index

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 172 · prototype

```
__owur int CRYPTO_get_ex_new_index(int class_index,long argl,void * argp,CRYPTO_EX_new * new_func,CRYPTO_EX_dup * dup_func,CRYPTO_EX_free * free_func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861203"></a>

## CRYPTO_free_ex_index

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 176 · prototype

```
int CRYPTO_free_ex_index(int class_index,int idx)
```

Комментарий исходника

```
No longer use an index.
```

<a id="sym-1861204"></a>

## CRYPTO_new_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 182 · prototype

```
int CRYPTO_new_ex_data(int class_index,void * obj,CRYPTO_EX_DATA * ad)
```

Комментарий исходника

```
Initialise/duplicate/free CRYPTO_EX_DATA variables corresponding to a
given class (invokes whatever per-class callbacks are applicable)
```

<a id="sym-1861205"></a>

## CRYPTO_dup_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 183 · prototype

```
int CRYPTO_dup_ex_data(int class_index,CRYPTO_EX_DATA * to,const CRYPTO_EX_DATA * from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861206"></a>

## CRYPTO_free_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 186 · prototype

```
void CRYPTO_free_ex_data(int class_index,void * obj,CRYPTO_EX_DATA * ad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861207"></a>

## CRYPTO_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 192 · prototype

```
int CRYPTO_set_ex_data(CRYPTO_EX_DATA * ad,int idx,void * val)
```

Комментарий исходника

```
Get/set data in a CRYPTO_EX_DATA variable corresponding to a particular
index (relative to the class type involved)
```

<a id="sym-1861208"></a>

## CRYPTO_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 193 · prototype

```
void * CRYPTO_get_ex_data(const CRYPTO_EX_DATA * ad,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861209"></a>

## CRYPTO_set_mem_functions

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 256 · prototype

```
int CRYPTO_set_mem_functions(void * (* m)(size_t,const char *,int),void * (* r)(void *,size_t,const char *,int),void (* f)(void *,const char *,int))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861210"></a>

## CRYPTO_set_mem_debug

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 260 · prototype

```
int CRYPTO_set_mem_debug(int flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861211"></a>

## CRYPTO_get_mem_functions

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 261 · prototype

```
void CRYPTO_get_mem_functions(void * (** m)(size_t,const char *,int),void * (** r)(void *,size_t,const char *,int),void (** f)(void *,const char *,int))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861212"></a>

## CRYPTO_malloc

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 266 · prototype

```
void * CRYPTO_malloc(size_t num,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861213"></a>

## CRYPTO_zalloc

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 267 · prototype

```
void * CRYPTO_zalloc(size_t num,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861214"></a>

## CRYPTO_memdup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 268 · prototype

```
void * CRYPTO_memdup(const void * str,size_t siz,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861215"></a>

## CRYPTO_strdup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 269 · prototype

```
char * CRYPTO_strdup(const char * str,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861216"></a>

## CRYPTO_strndup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 270 · prototype

```
char * CRYPTO_strndup(const char * str,size_t s,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861217"></a>

## CRYPTO_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 271 · prototype

```
void CRYPTO_free(void * ptr,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861218"></a>

## CRYPTO_clear_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 272 · prototype

```
void CRYPTO_clear_free(void * ptr,size_t num,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861219"></a>

## CRYPTO_realloc

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 273 · prototype

```
void * CRYPTO_realloc(void * addr,size_t num,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861220"></a>

## CRYPTO_clear_realloc

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 274 · prototype

```
void * CRYPTO_clear_realloc(void * addr,size_t old_num,size_t num,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861221"></a>

## CRYPTO_secure_malloc_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 277 · prototype

```
int CRYPTO_secure_malloc_init(size_t sz,int minsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861222"></a>

## CRYPTO_secure_malloc_done

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 278 · prototype

```
int CRYPTO_secure_malloc_done(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861223"></a>

## CRYPTO_secure_malloc

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 279 · prototype

```
void * CRYPTO_secure_malloc(size_t num,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861224"></a>

## CRYPTO_secure_zalloc

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 280 · prototype

```
void * CRYPTO_secure_zalloc(size_t num,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861225"></a>

## CRYPTO_secure_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 281 · prototype

```
void CRYPTO_secure_free(void * ptr,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861226"></a>

## CRYPTO_secure_clear_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 282 · prototype

```
void CRYPTO_secure_clear_free(void * ptr,size_t num,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861227"></a>

## CRYPTO_secure_allocated

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 284 · prototype

```
int CRYPTO_secure_allocated(const void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861228"></a>

## CRYPTO_secure_malloc_initialized

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 285 · prototype

```
int CRYPTO_secure_malloc_initialized(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861229"></a>

## CRYPTO_secure_actual_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 286 · prototype

```
size_t CRYPTO_secure_actual_size(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861230"></a>

## CRYPTO_secure_used

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 287 · prototype

```
size_t CRYPTO_secure_used(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861231"></a>

## OPENSSL_cleanse

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 289 · prototype

```
void OPENSSL_cleanse(void * ptr,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861232"></a>

## CRYPTO_mem_debug_push

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 296 · prototype

```
int CRYPTO_mem_debug_push(const char * info,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861233"></a>

## CRYPTO_mem_debug_pop

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 297 · prototype

```
int CRYPTO_mem_debug_pop(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861234"></a>

## CRYPTO_get_alloc_counts

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 298 · prototype

```
void CRYPTO_get_alloc_counts(int * mcount,int * rcount,int * fcount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861235"></a>

## CRYPTO_mem_debug_malloc

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 306 · prototype

```
void CRYPTO_mem_debug_malloc(void * addr,size_t num,int flag,const char * file,int line)
```

Комментарий исходника

```
-
Debugging functions (enabled by CRYPTO_set_mem_debug(1))
The flag argument has the following significance:
  0:   called before the actual memory allocation has taken place
  1:   called after the actual memory allocation has taken place
```

<a id="sym-1861236"></a>

## CRYPTO_mem_debug_realloc

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 308 · prototype

```
void CRYPTO_mem_debug_realloc(void * addr1,void * addr2,size_t num,int flag,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861237"></a>

## CRYPTO_mem_debug_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 310 · prototype

```
void CRYPTO_mem_debug_free(void * addr,int flag,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861238"></a>

## CRYPTO_mem_leaks_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 313 · prototype

```
int CRYPTO_mem_leaks_cb(int (* cb)(const char * str,size_t len,void * u),void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861239"></a>

## CRYPTO_mem_leaks_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 316 · prototype

```
int CRYPTO_mem_leaks_fp(FILE *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861240"></a>

## CRYPTO_mem_leaks

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 318 · prototype

```
int CRYPTO_mem_leaks(BIO * bio)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861241"></a>

## OPENSSL_die

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 322 · prototype

```
ossl_noreturn void OPENSSL_die(const char * assertion,const char * file,int line)
```

Комментарий исходника

```
die if we have to
```

<a id="sym-1861242"></a>

## OPENSSL_isservice

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 329 · prototype

```
int OPENSSL_isservice(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861243"></a>

## FIPS_mode

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 331 · prototype

```
int FIPS_mode(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861244"></a>

## FIPS_mode_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 332 · prototype

```
int FIPS_mode_set(int r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861245"></a>

## OPENSSL_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 334 · prototype

```
void OPENSSL_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861246"></a>

## OPENSSL_fork_prepare

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 336 · prototype

```
void OPENSSL_fork_prepare(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861247"></a>

## OPENSSL_fork_parent

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 337 · prototype

```
void OPENSSL_fork_parent(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861248"></a>

## OPENSSL_fork_child

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 338 · prototype

```
void OPENSSL_fork_child(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861249"></a>

## OPENSSL_gmtime

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 341 · prototype

```
struct:tm * OPENSSL_gmtime(const time_t * timer,struct tm * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861250"></a>

## OPENSSL_gmtime_adj

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 342 · prototype

```
int OPENSSL_gmtime_adj(struct tm * tm,int offset_day,long offset_sec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861251"></a>

## OPENSSL_gmtime_diff

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 343 · prototype

```
int OPENSSL_gmtime_diff(int * pday,int * psec,const struct tm * from,const struct tm * to)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861252"></a>

## CRYPTO_memcmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 353 · prototype

```
int CRYPTO_memcmp(const void * in_a,const void * in_b,size_t len)
```

Комментарий исходника

```
CRYPTO_memcmp returns zero iff the |len| bytes at |a| and |b| are equal.
It takes an amount of time dependent on |len|, but independent of the
contents of |a| and |b|. Unlike memcmp, it cannot be used to put elements
into a defined order as the return value when a != b is undefined, other
than to be non-zero.
```

<a id="sym-1861253"></a>

## OPENSSL_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 387 · prototype

```
void OPENSSL_cleanup(void)
```

Комментарий исходника

```
Library initialisation functions
```

<a id="sym-1861254"></a>

## OPENSSL_init_crypto

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 388 · prototype

```
int OPENSSL_init_crypto(uint64_t opts,const OPENSSL_INIT_SETTINGS * settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861255"></a>

## OPENSSL_atexit

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 389 · prototype

```
int OPENSSL_atexit(void (* handler)(void))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861256"></a>

## OPENSSL_thread_stop

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 390 · prototype

```
void OPENSSL_thread_stop(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861257"></a>

## OPENSSL_INIT_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 393 · prototype

```
OPENSSL_INIT_SETTINGS * OPENSSL_INIT_new(void)
```

Комментарий исходника

```
Low-level control of initialization
```

<a id="sym-1861258"></a>

## OPENSSL_INIT_set_config_filename

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 395 · prototype

```
int OPENSSL_INIT_set_config_filename(OPENSSL_INIT_SETTINGS * settings,const char * config_filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861259"></a>

## OPENSSL_INIT_set_config_file_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 397 · prototype

```
void OPENSSL_INIT_set_config_file_flags(OPENSSL_INIT_SETTINGS * settings,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861260"></a>

## OPENSSL_INIT_set_config_appname

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 399 · prototype

```
int OPENSSL_INIT_set_config_appname(OPENSSL_INIT_SETTINGS * settings,const char * config_appname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861261"></a>

## OPENSSL_INIT_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 402 · prototype

```
void OPENSSL_INIT_free(OPENSSL_INIT_SETTINGS * settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861262"></a>

## CRYPTO_THREAD_run_once

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 431 · prototype

```
int CRYPTO_THREAD_run_once(CRYPTO_ONCE * once,void (* init)(void))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861263"></a>

## CRYPTO_THREAD_init_local

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 433 · prototype

```
int CRYPTO_THREAD_init_local(CRYPTO_THREAD_LOCAL * key,void (* cleanup)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861264"></a>

## CRYPTO_THREAD_get_local

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 434 · prototype

```
void * CRYPTO_THREAD_get_local(CRYPTO_THREAD_LOCAL * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861265"></a>

## CRYPTO_THREAD_set_local

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 435 · prototype

```
int CRYPTO_THREAD_set_local(CRYPTO_THREAD_LOCAL * key,void * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861266"></a>

## CRYPTO_THREAD_cleanup_local

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 436 · prototype

```
int CRYPTO_THREAD_cleanup_local(CRYPTO_THREAD_LOCAL * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861267"></a>

## CRYPTO_THREAD_get_current_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 438 · prototype

```
CRYPTO_THREAD_ID CRYPTO_THREAD_get_current_id(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861268"></a>

## CRYPTO_THREAD_compare_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/crypto.h, строка 439 · prototype

```
int CRYPTO_THREAD_compare_id(CRYPTO_THREAD_ID a,CRYPTO_THREAD_ID b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861269"></a>

## ERR_load_CRYPTO_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cryptoerr.h, строка 21 · prototype

```
int ERR_load_CRYPTO_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861270"></a>

## DEFINE_STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 59 · prototype

```
SCT DEFINE_STACK_OF(CTLOG)
```

[Одноимённые определения макроса](macros.md#macro-449)

<a id="sym-1861271"></a>

## CT_POLICY_EVAL_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 73 · prototype

```
void CT_POLICY_EVAL_CTX_free(CT_POLICY_EVAL_CTX * ctx)
```

Комментарий исходника

```
Deletes a policy evaluation context and anything it owns.
```

<a id="sym-1861272"></a>

## CT_POLICY_EVAL_CTX_get0_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 76 · prototype

```
X509 * CT_POLICY_EVAL_CTX_get0_cert(const CT_POLICY_EVAL_CTX * ctx)
```

Комментарий исходника

```
Gets the peer certificate that the SCTs are for
```

<a id="sym-1861273"></a>

## CT_POLICY_EVAL_CTX_set1_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 83 · prototype

```
int CT_POLICY_EVAL_CTX_set1_cert(CT_POLICY_EVAL_CTX * ctx,X509 * cert)
```

Комментарий исходника

```
Sets the certificate associated with the received SCTs.
Increments the reference count of cert.
Returns 1 on success, 0 otherwise.
```

<a id="sym-1861274"></a>

## CT_POLICY_EVAL_CTX_get0_issuer

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 86 · prototype

```
X509 * CT_POLICY_EVAL_CTX_get0_issuer(const CT_POLICY_EVAL_CTX * ctx)
```

Комментарий исходника

```
Gets the issuer of the aforementioned certificate
```

<a id="sym-1861275"></a>

## CT_POLICY_EVAL_CTX_set1_issuer

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 93 · prototype

```
int CT_POLICY_EVAL_CTX_set1_issuer(CT_POLICY_EVAL_CTX * ctx,X509 * issuer)
```

Комментарий исходника

```
Sets the issuer of the certificate associated with the received SCTs.
Increments the reference count of issuer.
Returns 1 on success, 0 otherwise.
```

<a id="sym-1861276"></a>

## CT_POLICY_EVAL_CTX_get0_log_store

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 96 · prototype

```
const CTLOG_STORE * CT_POLICY_EVAL_CTX_get0_log_store(const CT_POLICY_EVAL_CTX * ctx)
```

Комментарий исходника

```
Gets the CT logs that are trusted sources of SCTs
```

<a id="sym-1861277"></a>

## CT_POLICY_EVAL_CTX_set_shared_CTLOG_STORE

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 99 · prototype

```
void CT_POLICY_EVAL_CTX_set_shared_CTLOG_STORE(CT_POLICY_EVAL_CTX * ctx,CTLOG_STORE * log_store)
```

Комментарий исходника

```
Sets the log store that is in use. It must outlive the CT_POLICY_EVAL_CTX.
```

<a id="sym-1861278"></a>

## CT_POLICY_EVAL_CTX_get_time

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 107 · prototype

```
uint64_t CT_POLICY_EVAL_CTX_get_time(const CT_POLICY_EVAL_CTX * ctx)
```

Комментарий исходника

```
Gets the time, in milliseconds since the Unix epoch, that will be used as the
current time when checking whether an SCT was issued in the future.
Such SCTs will fail validation, as required by RFC6962.
```

<a id="sym-1861279"></a>

## CT_POLICY_EVAL_CTX_set_time

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 115 · prototype

```
void CT_POLICY_EVAL_CTX_set_time(CT_POLICY_EVAL_CTX * ctx,uint64_t time_in_ms)
```

Комментарий исходника

```
Sets the time to evaluate SCTs against, in milliseconds since the Unix epoch.
If an SCT's timestamp is after this time, it will be interpreted as having
been issued in the future. RFC6962 states that "TLS clients MUST reject SCTs
whose timestamp is in the future", so an SCT will not validate in this case.
```

<a id="sym-1861280"></a>

## SCT_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 125 · prototype

```
SCT * SCT_new(void)
```

Комментарий исходника

```
Creates a new, blank SCT.
The caller is responsible for calling SCT_free when finished with the SCT.
```

<a id="sym-1861281"></a>

## SCT_new_from_base64

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 131 · prototype

```
SCT * SCT_new_from_base64(unsigned char version,const char * logid_base64,ct_log_entry_type_t entry_type,uint64_t timestamp,const char * extensions_base64,const char * signature_base64)
```

Комментарий исходника

```
Creates a new SCT from some base64-encoded strings.
The caller is responsible for calling SCT_free when finished with the SCT.
```

<a id="sym-1861282"></a>

## SCT_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 141 · prototype

```
void SCT_free(SCT * sct)
```

Комментарий исходника

```
Frees the SCT and the underlying data structures.
```

<a id="sym-1861283"></a>

## SCT_LIST_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 147 · prototype

```
void SCT_LIST_free(STACK_OF (SCT)* a)
```

Комментарий исходника

```
Free a stack of SCTs, and the underlying SCTs themselves.
Intended to be compatible with X509V3_EXT_FREE.
```

<a id="sym-1861284"></a>

## SCT_get_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 152 · prototype

```
sct_version_t SCT_get_version(const SCT * sct)
```

Комментарий исходника

```
Returns the version of the SCT.
```

<a id="sym-1861285"></a>

## SCT_set_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 158 · prototype

```
__owur int SCT_set_version(SCT * sct,sct_version_t version)
```

Комментарий исходника

```
Set the version of an SCT.
Returns 1 on success, 0 if the version is unrecognized.
```

<a id="sym-1861286"></a>

## SCT_get_log_entry_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 163 · prototype

```
ct_log_entry_type_t SCT_get_log_entry_type(const SCT * sct)
```

Комментарий исходника

```
Returns the log entry type of the SCT.
```

<a id="sym-1861287"></a>

## SCT_set_log_entry_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 169 · prototype

```
__owur int SCT_set_log_entry_type(SCT * sct,ct_log_entry_type_t entry_type)
```

Комментарий исходника

```
Set the log entry type of an SCT.
Returns 1 on success, 0 otherwise.
```

<a id="sym-1861288"></a>

## SCT_get0_log_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 176 · prototype

```
size_t SCT_get0_log_id(const SCT * sct,unsigned char ** log_id)
```

Комментарий исходника

```
Gets the ID of the log that an SCT came from.
Ownership of the log ID remains with the SCT.
Returns the length of the log ID.
```

<a id="sym-1861289"></a>

## SCT_set0_log_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 183 · prototype

```
__owur int SCT_set0_log_id(SCT * sct,unsigned char * log_id,size_t log_id_len)
```

Комментарий исходника

```
Set the log ID of an SCT to point directly to the *log_id specified.
The SCT takes ownership of the specified pointer.
Returns 1 on success, 0 otherwise.
```

<a id="sym-1861290"></a>

## SCT_set1_log_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 190 · prototype

```
__owur int SCT_set1_log_id(SCT * sct,const unsigned char * log_id,size_t log_id_len)
```

Комментарий исходника

```
Set the log ID of an SCT.
This makes a copy of the log_id.
Returns 1 on success, 0 otherwise.
```

<a id="sym-1861291"></a>

## SCT_get_timestamp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 196 · prototype

```
uint64_t SCT_get_timestamp(const SCT * sct)
```

Комментарий исходника

```
Returns the timestamp for the SCT (epoch time in milliseconds).
```

<a id="sym-1861292"></a>

## SCT_set_timestamp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 201 · prototype

```
void SCT_set_timestamp(SCT * sct,uint64_t timestamp)
```

Комментарий исходника

```
Set the timestamp of an SCT (epoch time in milliseconds).
```

<a id="sym-1861293"></a>

## SCT_get_signature_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 208 · prototype

```
int SCT_get_signature_nid(const SCT * sct)
```

Комментарий исходника

```
Return the NID for the signature used by the SCT.
For CT v1, this will be either NID_sha256WithRSAEncryption or
NID_ecdsa_with_SHA256 (or NID_undef if incorrect/unset).
```

<a id="sym-1861294"></a>

## SCT_set_signature_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 216 · prototype

```
__owur int SCT_set_signature_nid(SCT * sct,int nid)
```

Комментарий исходника

```
Set the signature type of an SCT
For CT v1, this should be either NID_sha256WithRSAEncryption or
NID_ecdsa_with_SHA256.
Returns 1 on success, 0 otherwise.
```

<a id="sym-1861295"></a>

## SCT_get0_extensions

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 223 · prototype

```
size_t SCT_get0_extensions(const SCT * sct,unsigned char ** ext)
```

Комментарий исходника

```
Set *ext to point to the extension data for the SCT. ext must not be NULL.
The SCT retains ownership of this pointer.
Returns length of the data pointed to.
```

<a id="sym-1861296"></a>

## SCT_set0_extensions

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 229 · prototype

```
void SCT_set0_extensions(SCT * sct,unsigned char * ext,size_t ext_len)
```

Комментарий исходника

```
Set the extensions of an SCT to point directly to the *ext specified.
The SCT takes ownership of the specified pointer.
```

<a id="sym-1861297"></a>

## SCT_set1_extensions

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 236 · prototype

```
__owur int SCT_set1_extensions(SCT * sct,const unsigned char * ext,size_t ext_len)
```

Комментарий исходника

```
Set the extensions of an SCT.
This takes a copy of the ext.
Returns 1 on success, 0 otherwise.
```

<a id="sym-1861298"></a>

## SCT_get0_signature

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 244 · prototype

```
size_t SCT_get0_signature(const SCT * sct,unsigned char ** sig)
```

Комментарий исходника

```
Set *sig to point to the signature for the SCT. sig must not be NULL.
The SCT retains ownership of this pointer.
Returns length of the data pointed to.
```

<a id="sym-1861299"></a>

## SCT_set0_signature

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 250 · prototype

```
void SCT_set0_signature(SCT * sct,unsigned char * sig,size_t sig_len)
```

Комментарий исходника

```
Set the signature of an SCT to point directly to the *sig specified.
The SCT takes ownership of the specified pointer.
```

<a id="sym-1861300"></a>

## SCT_set1_signature

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 256 · prototype

```
__owur int SCT_set1_signature(SCT * sct,const unsigned char * sig,size_t sig_len)
```

Комментарий исходника

```
Set the signature of an SCT to be a copy of the *sig specified.
Returns 1 on success, 0 otherwise.
```

<a id="sym-1861301"></a>

## SCT_get_source

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 262 · prototype

```
sct_source_t SCT_get_source(const SCT * sct)
```

Комментарий исходника

```
The origin of this SCT, e.g. TLS extension, OCSP response, etc.
```

<a id="sym-1861302"></a>

## SCT_set_source

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 268 · prototype

```
__owur int SCT_set_source(SCT * sct,sct_source_t source)
```

Комментарий исходника

```
Set the origin of this SCT, e.g. TLS extension, OCSP response, etc.
Returns 1 on success, 0 otherwise.
```

<a id="sym-1861303"></a>

## SCT_validation_status_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 273 · prototype

```
const char * SCT_validation_status_string(const SCT * sct)
```

Комментарий исходника

```
Returns a text string describing the validation status of |sct|.
```

<a id="sym-1861304"></a>

## SCT_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 281 · prototype

```
void SCT_print(const SCT * sct,BIO * out,int indent,const CTLOG_STORE * logs)
```

Комментарий исходника

```
Pretty-prints an |sct| to |out|.
It will be indented by the number of spaces specified by |indent|.
If |logs| is not NULL, it will be used to lookup the CT log that the SCT came
from, so that the log name can be printed.
```

<a id="sym-1861305"></a>

## SCT_LIST_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 290 · prototype

```
void SCT_LIST_print(const STACK_OF (SCT)* sct_list,BIO * out,int indent,const char * separator,const CTLOG_STORE * logs)
```

Комментарий исходника

```
Pretty-prints an |sct_list| to |out|.
It will be indented by the number of spaces specified by |indent|.
SCTs will be delimited by |separator|.
If |logs| is not NULL, it will be used to lookup the CT log that each SCT
came from, so that the log names can be printed.
```

<a id="sym-1861306"></a>

## SCT_get_validation_status

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 297 · prototype

```
sct_validation_status_t SCT_get_validation_status(const SCT * sct)
```

Комментарий исходника

```
Gets the last result of validating this SCT.
If it has not been validated yet, returns SCT_VALIDATION_STATUS_NOT_SET.
```

<a id="sym-1861307"></a>

## SCT_validate

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 306 · prototype

```
__owur int SCT_validate(SCT * sct,const CT_POLICY_EVAL_CTX * ctx)
```

Комментарий исходника

```
Validates the given SCT with the provided context.
Sets the "validation_status" field of the SCT.
Returns 1 if the SCT is valid and the signature verifies.
Returns 0 if the SCT is invalid or could not be verified.
Returns -1 if an error occurs.
```

<a id="sym-1861308"></a>

## SCT_LIST_validate

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 315 · prototype

```
__owur int SCT_LIST_validate(const STACK_OF (SCT)* scts,CT_POLICY_EVAL_CTX * ctx)
```

Комментарий исходника

```
Validates the given list of SCTs with the provided context.
Sets the "validation_status" field of each SCT.
Returns 1 if there are no invalid SCTs and all signatures verify.
Returns 0 if at least one SCT is invalid or could not be verified.
Returns a negative integer if an error occurs.
```

<a id="sym-1861309"></a>

## i2o_SCT_LIST

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 335 · prototype

```
__owur int i2o_SCT_LIST(const STACK_OF (SCT)* a,unsigned char ** pp)
```

Комментарий исходника

```
Serialize (to TLS format) a stack of SCTs and return the length.
"a" must not be NULL.
If "pp" is NULL, just return the length of what would have been serialized.
If "pp" is not NULL and "*pp" is null, function will allocate a new pointer
for data that caller is responsible for freeing (only if function returns
successfully).
If "pp" is NULL and "*pp" is not NULL, caller is responsible for ensuring
that "*pp" is large enough to accept all of the serialized data.
Returns < 0 on error, >= 0 indicating bytes written (or would have been)
on success.
```

<a id="sym-1861310"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 347 · prototype

```
STACK_OF(SCT)
```

[Одноимённые определения макроса](macros.md#macro-1830)

Комментарий исходника

```
Convert TLS format SCT list to a stack of SCTs.
If "a" or "*a" is NULL, a new stack will be created that the caller is
responsible for freeing (by calling SCT_LIST_free).
"**pp" and "*pp" must not be NULL.
Upon success, "*pp" will point to after the last bytes read, and a stack
will be returned.
Upon failure, a NULL pointer will be returned, and the position of "*pp" is
not defined.
```

<a id="sym-1861311"></a>

## i2d_SCT_LIST

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 362 · prototype

```
__owur int i2d_SCT_LIST(const STACK_OF (SCT)* a,unsigned char ** pp)
```

Комментарий исходника

```
Serialize (to DER format) a stack of SCTs and return the length.
"a" must not be NULL.
If "pp" is NULL, just returns the length of what would have been serialized.
If "pp" is not NULL and "*pp" is null, function will allocate a new pointer
for data that caller is responsible for freeing (only if function returns
successfully).
If "pp" is NULL and "*pp" is not NULL, caller is responsible for ensuring
that "*pp" is large enough to accept all of the serialized data.
Returns < 0 on error, >= 0 indicating bytes written (or would have been)
on success.
```

<a id="sym-1861312"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 374 · prototype

```
STACK_OF(SCT)
```

[Одноимённые определения макроса](macros.md#macro-1830)

Комментарий исходника

```
Parses an SCT list in DER format and returns it.
If "a" or "*a" is NULL, a new stack will be created that the caller is
responsible for freeing (by calling SCT_LIST_free).
"**pp" and "*pp" must not be NULL.
Upon success, "*pp" will point to after the last bytes read, and a stack
will be returned.
Upon failure, a NULL pointer will be returned, and the position of "*pp" is
not defined.
```

<a id="sym-1861313"></a>

## i2o_SCT

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 386 · prototype

```
__owur int i2o_SCT(const SCT * sct,unsigned char ** out)
```

Комментарий исходника

```
Serialize (to TLS format) an |sct| and write it to |out|.
If |out| is null, no SCT will be output but the length will still be returned.
If |out| points to a null pointer, a string will be allocated to hold the
TLS-format SCT. It is the responsibility of the caller to free it.
If |out| points to an allocated string, the TLS-format SCT will be written
to it.
The length of the SCT in TLS format will be returned.
```

<a id="sym-1861314"></a>

## o2i_SCT

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 399 · prototype

```
SCT * o2i_SCT(SCT ** psct,const unsigned char ** in,size_t len)
```

Комментарий исходника

```
Parses an SCT in TLS format and returns it.
If |psct| is not null, it will end up pointing to the parsed SCT. If it
already points to a non-null pointer, the pointer will be free'd.
|in| should be a pointer to a string containing the TLS-format SCT.
|in| will be advanced to the end of the SCT if parsing succeeds.
|len| should be the length of the SCT in |in|.
Returns NULL if an error occurs.
If the SCT is an unsupported version, only the SCT's 'sct' and 'sct_len'
fields will be populated (with |in| and |len| respectively).
```

<a id="sym-1861315"></a>

## CTLOG_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 411 · prototype

```
CTLOG * CTLOG_new(EVP_PKEY * public_key,const char * name)
```

Комментарий исходника

```
Creates a new CT log instance with the given |public_key| and |name|.
Takes ownership of |public_key| but copies |name|.
Returns NULL if malloc fails or if |public_key| cannot be converted to DER.
Should be deleted by the caller using CTLOG_free when no longer needed.
```

<a id="sym-1861316"></a>

## CTLOG_new_from_base64

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 419 · prototype

```
int CTLOG_new_from_base64(CTLOG ** ct_log,const char * pkey_base64,const char * name)
```

Комментарий исходника

```
Creates a new CTLOG instance with the base64-encoded SubjectPublicKeyInfo DER
in |pkey_base64|. The |name| is a string to help users identify this log.
Returns 1 on success, 0 on failure.
Should be deleted by the caller using CTLOG_free when no longer needed.
```

<a id="sym-1861317"></a>

## CTLOG_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 425 · prototype

```
void CTLOG_free(CTLOG * log)
```

Комментарий исходника

```
Deletes a CT log instance and its fields.
```

<a id="sym-1861318"></a>

## CTLOG_get0_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 428 · prototype

```
const char * CTLOG_get0_name(const CTLOG * log)
```

Комментарий исходника

```
Gets the name of the CT log
```

<a id="sym-1861319"></a>

## CTLOG_get0_log_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 430 · prototype

```
void CTLOG_get0_log_id(const CTLOG * log,const uint8_t ** log_id,size_t * log_id_len)
```

Комментарий исходника

```
Gets the ID of the CT log
```

<a id="sym-1861320"></a>

## CTLOG_get0_public_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 433 · prototype

```
EVP_PKEY * CTLOG_get0_public_key(const CTLOG * log)
```

Комментарий исходника

```
Gets the public key of the CT log
```

<a id="sym-1861321"></a>

## CTLOG_STORE_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 443 · prototype

```
CTLOG_STORE * CTLOG_STORE_new(void)
```

Комментарий исходника

```
Creates a new CT log store.
Should be deleted by the caller using CTLOG_STORE_free when no longer needed.
```

<a id="sym-1861322"></a>

## CTLOG_STORE_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 448 · prototype

```
void CTLOG_STORE_free(CTLOG_STORE * store)
```

Комментарий исходника

```
Deletes a CT log store and all of the CT log instances held within.
```

<a id="sym-1861323"></a>

## CTLOG_STORE_get0_log_by_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 454 · prototype

```
const CTLOG * CTLOG_STORE_get0_log_by_id(const CTLOG_STORE * store,const uint8_t * log_id,size_t log_id_len)
```

Комментарий исходника

```
Finds a CT log in the store based on its log ID.
Returns the CT log, or NULL if no match is found.
```

<a id="sym-1861324"></a>

## CTLOG_STORE_load_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 462 · prototype

```
__owur int CTLOG_STORE_load_file(CTLOG_STORE * store,const char * file)
```

Комментарий исходника

```
Loads a CT log list into a |store| from a |file|.
Returns 1 if loading is successful, or 0 otherwise.
```

<a id="sym-1861325"></a>

## CTLOG_STORE_load_default_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ct.h, строка 468 · prototype

```
__owur int CTLOG_STORE_load_default_file(CTLOG_STORE * store)
```

Комментарий исходника

```
Loads the default CT log list into a |store|.
Returns 1 if loading is successful, or 0 otherwise.
```

<a id="sym-1861326"></a>

## ERR_load_CT_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/cterr.h, строка 25 · prototype

```
int ERR_load_CT_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861327"></a>

## OPENSSL_DECLARE_GLOBAL

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 66 · prototype

```
OPENSSL_DECLARE_GLOBAL(int,DES_check_key)
```

[Одноимённые определения макроса](macros.md#macro-1609)

<a id="sym-1861328"></a>

## DES_options

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 69 · prototype

```
const char * DES_options(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861329"></a>

## DES_ecb3_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 70 · prototype

```
void DES_ecb3_encrypt(const_DES_cblock * input,DES_cblock * output,DES_key_schedule * ks1,DES_key_schedule * ks2,DES_key_schedule * ks3,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861330"></a>

## DES_cbc_cksum

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 73 · prototype

```
DES_LONG DES_cbc_cksum(const unsigned char * input,DES_cblock * output,long length,DES_key_schedule * schedule,const_DES_cblock * ivec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861331"></a>

## DES_cbc_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 77 · prototype

```
void DES_cbc_encrypt(const unsigned char * input,unsigned char * output,long length,DES_key_schedule * schedule,DES_cblock * ivec,int enc)
```

Комментарий исходника

```
DES_cbc_encrypt does not update the IV!  Use DES_ncbc_encrypt instead.
```

<a id="sym-1861332"></a>

## DES_ncbc_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 80 · prototype

```
void DES_ncbc_encrypt(const unsigned char * input,unsigned char * output,long length,DES_key_schedule * schedule,DES_cblock * ivec,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861333"></a>

## DES_xcbc_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 83 · prototype

```
void DES_xcbc_encrypt(const unsigned char * input,unsigned char * output,long length,DES_key_schedule * schedule,DES_cblock * ivec,const_DES_cblock * inw,const_DES_cblock * outw,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861334"></a>

## DES_cfb_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 87 · prototype

```
void DES_cfb_encrypt(const unsigned char * in,unsigned char * out,int numbits,long length,DES_key_schedule * schedule,DES_cblock * ivec,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861335"></a>

## DES_ecb_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 90 · prototype

```
void DES_ecb_encrypt(const_DES_cblock * input,DES_cblock * output,DES_key_schedule * ks,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861336"></a>

## DES_encrypt1

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 103 · prototype

```
void DES_encrypt1(DES_LONG * data,DES_key_schedule * ks,int enc)
```

Комментарий исходника

```
This is the DES encryption function that gets called by just about every
other DES routine in the library.  You should not use this function except
to implement 'modes' of DES.  I say this because the functions that call
this routine do the conversion from 'char *' to long, and this needs to be
done to make sure 'non-aligned' memory access do not occur.  The
characters are loaded 'little endian'. Data is a pointer to 2 unsigned
long's and ks is the DES_key_schedule to use.  enc, is non zero specifies
encryption, zero if decryption.
```

<a id="sym-1861337"></a>

## DES_encrypt2

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 113 · prototype

```
void DES_encrypt2(DES_LONG * data,DES_key_schedule * ks,int enc)
```

Комментарий исходника

```
This functions is the same as DES_encrypt1() except that the DES initial
permutation (IP) and final permutation (FP) have been left out.  As for
DES_encrypt1(), you should not use this function. It is used by the
routines in the library that implement triple DES. IP() DES_encrypt2()
DES_encrypt2() DES_encrypt2() FP() is the same as DES_encrypt1()
DES_encrypt1() DES_encrypt1() except faster :-).
```

<a id="sym-1861338"></a>

## DES_encrypt3

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 115 · prototype

```
void DES_encrypt3(DES_LONG * data,DES_key_schedule * ks1,DES_key_schedule * ks2,DES_key_schedule * ks3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861339"></a>

## DES_decrypt3

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 117 · prototype

```
void DES_decrypt3(DES_LONG * data,DES_key_schedule * ks1,DES_key_schedule * ks2,DES_key_schedule * ks3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861340"></a>

## DES_ede3_cbc_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 119 · prototype

```
void DES_ede3_cbc_encrypt(const unsigned char * input,unsigned char * output,long length,DES_key_schedule * ks1,DES_key_schedule * ks2,DES_key_schedule * ks3,DES_cblock * ivec,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861341"></a>

## DES_ede3_cfb64_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 123 · prototype

```
void DES_ede3_cfb64_encrypt(const unsigned char * in,unsigned char * out,long length,DES_key_schedule * ks1,DES_key_schedule * ks2,DES_key_schedule * ks3,DES_cblock * ivec,int * num,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861342"></a>

## DES_ede3_cfb_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 127 · prototype

```
void DES_ede3_cfb_encrypt(const unsigned char * in,unsigned char * out,int numbits,long length,DES_key_schedule * ks1,DES_key_schedule * ks2,DES_key_schedule * ks3,DES_cblock * ivec,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861343"></a>

## DES_ede3_ofb64_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 131 · prototype

```
void DES_ede3_ofb64_encrypt(const unsigned char * in,unsigned char * out,long length,DES_key_schedule * ks1,DES_key_schedule * ks2,DES_key_schedule * ks3,DES_cblock * ivec,int * num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861344"></a>

## DES_fcrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 135 · prototype

```
char * DES_fcrypt(const char * buf,const char * salt,char * ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861345"></a>

## DES_crypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 136 · prototype

```
char * DES_crypt(const char * buf,const char * salt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861346"></a>

## DES_ofb_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 137 · prototype

```
void DES_ofb_encrypt(const unsigned char * in,unsigned char * out,int numbits,long length,DES_key_schedule * schedule,DES_cblock * ivec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861347"></a>

## DES_pcbc_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 140 · prototype

```
void DES_pcbc_encrypt(const unsigned char * input,unsigned char * output,long length,DES_key_schedule * schedule,DES_cblock * ivec,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861348"></a>

## DES_quad_cksum

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 143 · prototype

```
DES_LONG DES_quad_cksum(const unsigned char * input,DES_cblock output[],long length,int out_count,DES_cblock * seed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861349"></a>

## DES_random_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 145 · prototype

```
int DES_random_key(DES_cblock * ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861350"></a>

## DES_set_odd_parity

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 146 · prototype

```
void DES_set_odd_parity(DES_cblock * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861351"></a>

## DES_check_key_parity

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 147 · prototype

```
int DES_check_key_parity(const_DES_cblock * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861352"></a>

## DES_is_weak_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 148 · prototype

```
int DES_is_weak_key(const_DES_cblock * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861353"></a>

## DES_set_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 154 · prototype

```
int DES_set_key(const_DES_cblock * key,DES_key_schedule * schedule)
```

Комментарий исходника

```
DES_set_key (= set_key = DES_key_sched = key_sched) calls
DES_set_key_checked if global variable DES_check_key is set,
DES_set_key_unchecked otherwise.
```

<a id="sym-1861354"></a>

## DES_key_sched

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 155 · prototype

```
int DES_key_sched(const_DES_cblock * key,DES_key_schedule * schedule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861355"></a>

## DES_set_key_checked

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 156 · prototype

```
int DES_set_key_checked(const_DES_cblock * key,DES_key_schedule * schedule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861356"></a>

## DES_set_key_unchecked

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 157 · prototype

```
void DES_set_key_unchecked(const_DES_cblock * key,DES_key_schedule * schedule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861357"></a>

## DES_string_to_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 158 · prototype

```
void DES_string_to_key(const char * str,DES_cblock * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861358"></a>

## DES_string_to_2keys

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 159 · prototype

```
void DES_string_to_2keys(const char * str,DES_cblock * key1,DES_cblock * key2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861359"></a>

## DES_cfb64_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 160 · prototype

```
void DES_cfb64_encrypt(const unsigned char * in,unsigned char * out,long length,DES_key_schedule * schedule,DES_cblock * ivec,int * num,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861360"></a>

## DES_ofb64_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/des.h, строка 163 · prototype

```
void DES_ofb64_encrypt(const unsigned char * in,unsigned char * out,long length,DES_key_schedule * schedule,DES_cblock * ivec,int * num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861361"></a>

## DECLARE_ASN1_ITEM

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 65 · prototype

```
DECLARE_ASN1_ITEM(DHparams)
```

[Одноимённые определения макроса](macros.md#macro-238)

<a id="sym-1861362"></a>

## DH_OpenSSL

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 117 · prototype

```
const DH_METHOD * DH_OpenSSL(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861363"></a>

## DH_set_default_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 119 · prototype

```
void DH_set_default_method(const DH_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861364"></a>

## DH_get_default_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 120 · prototype

```
const DH_METHOD * DH_get_default_method(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861365"></a>

## DH_set_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 121 · prototype

```
int DH_set_method(DH * dh,const DH_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861366"></a>

## DH_new_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 122 · prototype

```
DH * DH_new_method(ENGINE * engine)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861367"></a>

## DH_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 124 · prototype

```
DH * DH_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861368"></a>

## DH_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 125 · prototype

```
void DH_free(DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861369"></a>

## DH_up_ref

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 126 · prototype

```
int DH_up_ref(DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861370"></a>

## DH_bits

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 127 · prototype

```
int DH_bits(const DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861371"></a>

## DH_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 128 · prototype

```
int DH_size(const DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861372"></a>

## DH_security_bits

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 129 · prototype

```
int DH_security_bits(const DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861373"></a>

## DH_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 132 · prototype

```
int DH_set_ex_data(DH * d,int idx,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861374"></a>

## DH_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 133 · prototype

```
void * DH_get_ex_data(DH * d,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861375"></a>

## DEPRECATEDIN_0_9_8

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 136 · prototype

```
DEPRECATEDIN_0_9_8(DH * DH_generate_parameters (int prime_len,int generator,void (* callback)(int,int,void *),void * cb_arg))
```

[Одноимённые определения макроса](macros.md#macro-459)

Комментарий исходника

```
Deprecated version
```

<a id="sym-1861376"></a>

## DH_check_params_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 145 · prototype

```
int DH_check_params_ex(const DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861377"></a>

## DH_check_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 146 · prototype

```
int DH_check_ex(const DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861378"></a>

## DH_check_pub_key_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 147 · prototype

```
int DH_check_pub_key_ex(const DH * dh,const BIGNUM * pub_key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861379"></a>

## DH_check_params

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 148 · prototype

```
int DH_check_params(const DH * dh,int * ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861380"></a>

## DH_check

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 149 · prototype

```
int DH_check(const DH * dh,int * codes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861381"></a>

## DH_check_pub_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 150 · prototype

```
int DH_check_pub_key(const DH * dh,const BIGNUM * pub_key,int * codes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861382"></a>

## DH_generate_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 151 · prototype

```
int DH_generate_key(DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861383"></a>

## DH_compute_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 152 · prototype

```
int DH_compute_key(unsigned char * key,const BIGNUM * pub_key,DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861384"></a>

## DH_compute_key_padded

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 153 · prototype

```
int DH_compute_key_padded(unsigned char * key,const BIGNUM * pub_key,DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861385"></a>

## d2i_DHparams

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 154 · prototype

```
DH * d2i_DHparams(DH ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861386"></a>

## i2d_DHparams

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 155 · prototype

```
int i2d_DHparams(const DH * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861387"></a>

## d2i_DHxparams

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 156 · prototype

```
DH * d2i_DHxparams(DH ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861388"></a>

## i2d_DHxparams

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 157 · prototype

```
int i2d_DHxparams(const DH * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861389"></a>

## DHparams_print_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 159 · prototype

```
int DHparams_print_fp(FILE * fp,const DH * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861390"></a>

## DHparams_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 161 · prototype

```
int DHparams_print(BIO * bp,const DH * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861391"></a>

## DH_get_1024_160

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 164 · prototype

```
DH * DH_get_1024_160(void)
```

Комментарий исходника

```
RFC 5114 parameters
```

<a id="sym-1861392"></a>

## DH_get_2048_224

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 165 · prototype

```
DH * DH_get_2048_224(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861393"></a>

## DH_get_2048_256

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 166 · prototype

```
DH * DH_get_2048_256(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861394"></a>

## DH_new_by_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 169 · prototype

```
DH * DH_new_by_nid(int nid)
```

Комментарий исходника

```
Named parameters, currently RFC7919
```

<a id="sym-1861395"></a>

## DH_get_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 170 · prototype

```
int DH_get_nid(const DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861396"></a>

## DH_KDF_X9_42

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 174 · prototype

```
int DH_KDF_X9_42(unsigned char * out,size_t outlen,const unsigned char * Z,size_t Zlen,ASN1_OBJECT * key_oid,const unsigned char * ukm,size_t ukmlen,const EVP_MD * md)
```

Комментарий исходника

```
RFC2631 KDF
```

<a id="sym-1861397"></a>

## DH_get0_pqg

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 180 · prototype

```
void DH_get0_pqg(const DH * dh,const BIGNUM ** p,const BIGNUM ** q,const BIGNUM ** g)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861398"></a>

## DH_set0_pqg

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 182 · prototype

```
int DH_set0_pqg(DH * dh,BIGNUM * p,BIGNUM * q,BIGNUM * g)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861399"></a>

## DH_get0_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 183 · prototype

```
void DH_get0_key(const DH * dh,const BIGNUM ** pub_key,const BIGNUM ** priv_key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861400"></a>

## DH_set0_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 185 · prototype

```
int DH_set0_key(DH * dh,BIGNUM * pub_key,BIGNUM * priv_key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861401"></a>

## DH_get0_p

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 186 · prototype

```
const BIGNUM * DH_get0_p(const DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861402"></a>

## DH_get0_q

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 187 · prototype

```
const BIGNUM * DH_get0_q(const DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861403"></a>

## DH_get0_g

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 188 · prototype

```
const BIGNUM * DH_get0_g(const DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861404"></a>

## DH_get0_priv_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 189 · prototype

```
const BIGNUM * DH_get0_priv_key(const DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861405"></a>

## DH_get0_pub_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 190 · prototype

```
const BIGNUM * DH_get0_pub_key(const DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861406"></a>

## DH_clear_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 191 · prototype

```
void DH_clear_flags(DH * dh,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861407"></a>

## DH_test_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 192 · prototype

```
int DH_test_flags(const DH * dh,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861408"></a>

## DH_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 193 · prototype

```
void DH_set_flags(DH * dh,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861409"></a>

## DH_get0_engine

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 194 · prototype

```
ENGINE * DH_get0_engine(DH * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861410"></a>

## DH_get_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 195 · prototype

```
long DH_get_length(const DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861411"></a>

## DH_set_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 196 · prototype

```
int DH_set_length(DH * dh,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861412"></a>

## DH_meth_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 198 · prototype

```
DH_METHOD * DH_meth_new(const char * name,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861413"></a>

## DH_meth_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 199 · prototype

```
void DH_meth_free(DH_METHOD * dhm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861414"></a>

## DH_meth_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 200 · prototype

```
DH_METHOD * DH_meth_dup(const DH_METHOD * dhm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861415"></a>

## DH_meth_get0_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 201 · prototype

```
const char * DH_meth_get0_name(const DH_METHOD * dhm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861416"></a>

## DH_meth_set1_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 202 · prototype

```
int DH_meth_set1_name(DH_METHOD * dhm,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861417"></a>

## DH_meth_get_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 203 · prototype

```
int DH_meth_get_flags(const DH_METHOD * dhm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861418"></a>

## DH_meth_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 204 · prototype

```
int DH_meth_set_flags(DH_METHOD * dhm,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861419"></a>

## DH_meth_get0_app_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 205 · prototype

```
void * DH_meth_get0_app_data(const DH_METHOD * dhm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861420"></a>

## DH_meth_set0_app_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 206 · prototype

```
int DH_meth_set0_app_data(DH_METHOD * dhm,void * app_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861421"></a>

## DH_meth_get_generate_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 207 · prototype

```
int (*)(DH *) DH_meth_get_generate_key(const DH_METHOD * dhm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861422"></a>

## DH_meth_set_generate_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 208 · prototype

```
int DH_meth_set_generate_key(DH_METHOD * dhm,int (* generate_key)(DH *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861423"></a>

## DH_meth_get_compute_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 209 · prototype

```
int (*)(unsigned char * key,const BIGNUM * pub_key,DH * dh) DH_meth_get_compute_key(const DH_METHOD * dhm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861424"></a>

## DH_meth_set_compute_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 211 · prototype

```
int DH_meth_set_compute_key(DH_METHOD * dhm,int (* compute_key)(unsigned char * key,const BIGNUM * pub_key,DH * dh))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861425"></a>

## DH_meth_get_bn_mod_exp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 213 · prototype

```
int (*)(const DH *,BIGNUM *,const BIGNUM *,const BIGNUM *,const BIGNUM *,BN_CTX *,BN_MONT_CTX *) DH_meth_get_bn_mod_exp(const DH_METHOD * dhm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861426"></a>

## DH_meth_set_bn_mod_exp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 216 · prototype

```
int DH_meth_set_bn_mod_exp(DH_METHOD * dhm,int (* bn_mod_exp)(const DH *,BIGNUM *,const BIGNUM *,const BIGNUM *,const BIGNUM *,BN_CTX *,BN_MONT_CTX *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861427"></a>

## DH_meth_get_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 219 · prototype

```
int (*)(DH *) DH_meth_get_init(const DH_METHOD * dhm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861428"></a>

## DH_meth_set_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 220 · prototype

```
int DH_meth_set_init(DH_METHOD * dhm,int (* init)(DH *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861429"></a>

## DH_meth_get_finish

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 221 · prototype

```
int (*)(DH *) DH_meth_get_finish(const DH_METHOD * dhm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861430"></a>

## DH_meth_set_finish

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 222 · prototype

```
int DH_meth_set_finish(DH_METHOD * dhm,int (* finish)(DH *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861431"></a>

## DH_meth_get_generate_params

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 223 · prototype

```
int (*)(DH *,int,int,BN_GENCB *) DH_meth_get_generate_params(const DH_METHOD * dhm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861432"></a>

## DH_meth_set_generate_params

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dh.h, строка 225 · prototype

```
int DH_meth_set_generate_params(DH_METHOD * dhm,int (* generate_params)(DH *,int,int,BN_GENCB *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861433"></a>

## ERR_load_DH_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dherr.h, строка 25 · prototype

```
int ERR_load_DH_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861434"></a>

## DSAparams_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 74 · prototype

```
DSA * DSAparams_dup(DSA * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861435"></a>

## DSA_SIG_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 75 · prototype

```
DSA_SIG * DSA_SIG_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861436"></a>

## DSA_SIG_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 76 · prototype

```
void DSA_SIG_free(DSA_SIG * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861437"></a>

## i2d_DSA_SIG

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 77 · prototype

```
int i2d_DSA_SIG(const DSA_SIG * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861438"></a>

## d2i_DSA_SIG

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 78 · prototype

```
DSA_SIG * d2i_DSA_SIG(DSA_SIG ** v,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861439"></a>

## DSA_SIG_get0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 79 · prototype

```
void DSA_SIG_get0(const DSA_SIG * sig,const BIGNUM ** pr,const BIGNUM ** ps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861440"></a>

## DSA_SIG_set0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 80 · prototype

```
int DSA_SIG_set0(DSA_SIG * sig,BIGNUM * r,BIGNUM * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861441"></a>

## DSA_do_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 82 · prototype

```
DSA_SIG * DSA_do_sign(const unsigned char * dgst,int dlen,DSA * dsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861442"></a>

## DSA_do_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 83 · prototype

```
int DSA_do_verify(const unsigned char * dgst,int dgst_len,DSA_SIG * sig,DSA * dsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861443"></a>

## DSA_OpenSSL

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 86 · prototype

```
const DSA_METHOD * DSA_OpenSSL(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861444"></a>

## DSA_set_default_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 88 · prototype

```
void DSA_set_default_method(const DSA_METHOD *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861445"></a>

## DSA_get_default_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 89 · prototype

```
const DSA_METHOD * DSA_get_default_method(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861446"></a>

## DSA_set_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 90 · prototype

```
int DSA_set_method(DSA * dsa,const DSA_METHOD *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861447"></a>

## DSA_get_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 91 · prototype

```
const DSA_METHOD * DSA_get_method(DSA * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861448"></a>

## DSA_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 93 · prototype

```
DSA * DSA_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861449"></a>

## DSA_new_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 94 · prototype

```
DSA * DSA_new_method(ENGINE * engine)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861450"></a>

## DSA_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 95 · prototype

```
void DSA_free(DSA * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861451"></a>

## DSA_up_ref

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 97 · prototype

```
int DSA_up_ref(DSA * r)
```

Комментарий исходника

```
"up" the DSA object's reference count
```

<a id="sym-1861452"></a>

## DSA_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 98 · prototype

```
int DSA_size(const DSA *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861453"></a>

## DSA_bits

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 99 · prototype

```
int DSA_bits(const DSA * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861454"></a>

## DSA_security_bits

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 100 · prototype

```
int DSA_security_bits(const DSA * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861455"></a>

## DEPRECATEDIN_1_2_0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 102 · prototype

```
DEPRECATEDIN_1_2_0(int DSA_sign_setup (DSA * dsa,BN_CTX * ctx_in,BIGNUM ** kinvp,BIGNUM ** rp))
```

[Одноимённые определения макроса](macros.md#macro-462)

Комментарий исходника

```
next 4 return -1 on error
```

<a id="sym-1861456"></a>

## DSA_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 105 · prototype

```
int DSA_verify(int type,const unsigned char * dgst,int dgst_len,const unsigned char * sigbuf,int siglen,DSA * dsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861457"></a>

## DSA_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 109 · prototype

```
int DSA_set_ex_data(DSA * d,int idx,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861458"></a>

## DSA_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 110 · prototype

```
void * DSA_get_ex_data(DSA * d,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861459"></a>

## d2i_DSAPublicKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 112 · prototype

```
DSA * d2i_DSAPublicKey(DSA ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861460"></a>

## d2i_DSAPrivateKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 113 · prototype

```
DSA * d2i_DSAPrivateKey(DSA ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861461"></a>

## d2i_DSAparams

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 114 · prototype

```
DSA * d2i_DSAparams(DSA ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861462"></a>

## DEPRECATEDIN_0_9_8

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 117 · prototype

```
DEPRECATEDIN_0_9_8(DSA * DSA_generate_parameters (int bits,unsigned char * seed,int seed_len,int * counter_ret,unsigned long * h_ret,void (* callback)(int,int,void *),void * cb_arg))
```

[Одноимённые определения макроса](macros.md#macro-459)

Комментарий исходника

```
Deprecated version
```

<a id="sym-1861463"></a>

## DSA_generate_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 132 · prototype

```
int DSA_generate_key(DSA * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861464"></a>

## i2d_DSAPublicKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 133 · prototype

```
int i2d_DSAPublicKey(const DSA * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861465"></a>

## i2d_DSAPrivateKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 134 · prototype

```
int i2d_DSAPrivateKey(const DSA * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861466"></a>

## i2d_DSAparams

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 135 · prototype

```
int i2d_DSAparams(const DSA * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861467"></a>

## DSAparams_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 137 · prototype

```
int DSAparams_print(BIO * bp,const DSA * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861468"></a>

## DSA_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 138 · prototype

```
int DSA_print(BIO * bp,const DSA * x,int off)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861469"></a>

## DSAparams_print_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 140 · prototype

```
int DSAparams_print_fp(FILE * fp,const DSA * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861470"></a>

## DSA_print_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 141 · prototype

```
int DSA_print_fp(FILE * bp,const DSA * x,int off)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861471"></a>

## DSA_dup_DH

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 159 · prototype

```
DH * DSA_dup_DH(const DSA * r)
```

Комментарий исходника

```
Convert DSA structure (key or just parameters) into DH structure (be
careful to avoid small subgroup attacks when using this!)
```

<a id="sym-1861472"></a>

## DSA_get0_pqg

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 176 · prototype

```
void DSA_get0_pqg(const DSA * d,const BIGNUM ** p,const BIGNUM ** q,const BIGNUM ** g)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861473"></a>

## DSA_set0_pqg

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 178 · prototype

```
int DSA_set0_pqg(DSA * d,BIGNUM * p,BIGNUM * q,BIGNUM * g)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861474"></a>

## DSA_get0_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 179 · prototype

```
void DSA_get0_key(const DSA * d,const BIGNUM ** pub_key,const BIGNUM ** priv_key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861475"></a>

## DSA_set0_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 181 · prototype

```
int DSA_set0_key(DSA * d,BIGNUM * pub_key,BIGNUM * priv_key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861476"></a>

## DSA_get0_p

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 182 · prototype

```
const BIGNUM * DSA_get0_p(const DSA * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861477"></a>

## DSA_get0_q

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 183 · prototype

```
const BIGNUM * DSA_get0_q(const DSA * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861478"></a>

## DSA_get0_g

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 184 · prototype

```
const BIGNUM * DSA_get0_g(const DSA * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861479"></a>

## DSA_get0_pub_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 185 · prototype

```
const BIGNUM * DSA_get0_pub_key(const DSA * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861480"></a>

## DSA_get0_priv_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 186 · prototype

```
const BIGNUM * DSA_get0_priv_key(const DSA * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861481"></a>

## DSA_clear_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 187 · prototype

```
void DSA_clear_flags(DSA * d,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861482"></a>

## DSA_test_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 188 · prototype

```
int DSA_test_flags(const DSA * d,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861483"></a>

## DSA_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 189 · prototype

```
void DSA_set_flags(DSA * d,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861484"></a>

## DSA_get0_engine

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 190 · prototype

```
ENGINE * DSA_get0_engine(DSA * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861485"></a>

## DSA_meth_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 192 · prototype

```
DSA_METHOD * DSA_meth_new(const char * name,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861486"></a>

## DSA_meth_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 193 · prototype

```
void DSA_meth_free(DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861487"></a>

## DSA_meth_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 194 · prototype

```
DSA_METHOD * DSA_meth_dup(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861488"></a>

## DSA_meth_get0_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 195 · prototype

```
const char * DSA_meth_get0_name(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861489"></a>

## DSA_meth_set1_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 196 · prototype

```
int DSA_meth_set1_name(DSA_METHOD * dsam,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861490"></a>

## DSA_meth_get_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 197 · prototype

```
int DSA_meth_get_flags(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861491"></a>

## DSA_meth_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 198 · prototype

```
int DSA_meth_set_flags(DSA_METHOD * dsam,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861492"></a>

## DSA_meth_get0_app_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 199 · prototype

```
void * DSA_meth_get0_app_data(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861493"></a>

## DSA_meth_set0_app_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 200 · prototype

```
int DSA_meth_set0_app_data(DSA_METHOD * dsam,void * app_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861494"></a>

## DSA_meth_get_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 201 · prototype

```
DSA_SIG * (*)(const unsigned char *,int,DSA *) DSA_meth_get_sign(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861495"></a>

## DSA_meth_set_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 203 · prototype

```
int DSA_meth_set_sign(DSA_METHOD * dsam,DSA_SIG * (* sign)(const unsigned char *,int,DSA *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861496"></a>

## DSA_meth_get_sign_setup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 205 · prototype

```
int (*)(DSA *,BN_CTX *,BIGNUM **,BIGNUM **) DSA_meth_get_sign_setup(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861497"></a>

## DSA_meth_set_sign_setup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 207 · prototype

```
int DSA_meth_set_sign_setup(DSA_METHOD * dsam,int (* sign_setup)(DSA *,BN_CTX *,BIGNUM **,BIGNUM **))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861498"></a>

## DSA_meth_get_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 209 · prototype

```
int (*)(const unsigned char *,int,DSA_SIG *,DSA *) DSA_meth_get_verify(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861499"></a>

## DSA_meth_set_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 211 · prototype

```
int DSA_meth_set_verify(DSA_METHOD * dsam,int (* verify)(const unsigned char *,int,DSA_SIG *,DSA *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861500"></a>

## DSA_meth_get_mod_exp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 213 · prototype

```
int (*)(DSA *,BIGNUM *,const BIGNUM *,const BIGNUM *,const BIGNUM *,const BIGNUM *,const BIGNUM *,BN_CTX *,BN_MONT_CTX *) DSA_meth_get_mod_exp(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861501"></a>

## DSA_meth_set_mod_exp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 216 · prototype

```
int DSA_meth_set_mod_exp(DSA_METHOD * dsam,int (* mod_exp)(DSA *,BIGNUM *,const BIGNUM *,const BIGNUM *,const BIGNUM *,const BIGNUM *,const BIGNUM *,BN_CTX *,BN_MONT_CTX *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861502"></a>

## DSA_meth_get_bn_mod_exp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 220 · prototype

```
int (*)(DSA *,BIGNUM *,const BIGNUM *,const BIGNUM *,const BIGNUM *,BN_CTX *,BN_MONT_CTX *) DSA_meth_get_bn_mod_exp(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861503"></a>

## DSA_meth_set_bn_mod_exp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 223 · prototype

```
int DSA_meth_set_bn_mod_exp(DSA_METHOD * dsam,int (* bn_mod_exp)(DSA *,BIGNUM *,const BIGNUM *,const BIGNUM *,const BIGNUM *,BN_CTX *,BN_MONT_CTX *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861504"></a>

## DSA_meth_get_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 226 · prototype

```
int (*)(DSA *) DSA_meth_get_init(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861505"></a>

## DSA_meth_set_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 227 · prototype

```
int DSA_meth_set_init(DSA_METHOD * dsam,int (* init)(DSA *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861506"></a>

## DSA_meth_get_finish

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 228 · prototype

```
int (*)(DSA *) DSA_meth_get_finish(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861507"></a>

## DSA_meth_set_finish

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 229 · prototype

```
int DSA_meth_set_finish(DSA_METHOD * dsam,int (* finish)(DSA *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861508"></a>

## DSA_meth_get_paramgen

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 230 · prototype

```
int (*)(DSA *,int,const unsigned char *,int,int *,unsigned long *,BN_GENCB *) DSA_meth_get_paramgen(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861509"></a>

## DSA_meth_set_paramgen

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 233 · prototype

```
int DSA_meth_set_paramgen(DSA_METHOD * dsam,int (* paramgen)(DSA *,int,const unsigned char *,int,int *,unsigned long *,BN_GENCB *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861510"></a>

## DSA_meth_get_keygen

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 236 · prototype

```
int (*)(DSA *) DSA_meth_get_keygen(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861511"></a>

## DSA_meth_set_keygen

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsa.h, строка 237 · prototype

```
int DSA_meth_set_keygen(DSA_METHOD * dsam,int (* keygen)(DSA *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861512"></a>

## ERR_load_DSA_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/dsaerr.h, строка 25 · prototype

```
int ERR_load_DSA_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861513"></a>

## ebcdic2ascii

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ebcdic.h, строка 27 · prototype

```
void * ebcdic2ascii(void * dest,const void * srce,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861514"></a>

## ascii2ebcdic

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ebcdic.h, строка 28 · prototype

```
void * ascii2ebcdic(void * dest,const void * srce,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861515"></a>

## EC_GFp_simple_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 58 · prototype

```
const EC_METHOD * EC_GFp_simple_method(void)
```

Комментарий исходника

```
Returns the basic GFp ec methods which provides the basis for the
 optimized methods.
 \return  EC_METHOD object
```

<a id="sym-1861516"></a>

## EC_GFp_mont_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 63 · prototype

```
const EC_METHOD * EC_GFp_mont_method(void)
```

Комментарий исходника

```
Returns GFp methods using montgomery multiplication.
 \return  EC_METHOD object
```

<a id="sym-1861517"></a>

## EC_GFp_nist_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 68 · prototype

```
const EC_METHOD * EC_GFp_nist_method(void)
```

Комментарий исходника

```
Returns GFp methods using optimized methods for NIST recommended curves
 \return  EC_METHOD object
```

<a id="sym-1861518"></a>

## EC_GFp_nistp224_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 74 · prototype

```
const EC_METHOD * EC_GFp_nistp224_method(void)
```

Комментарий исходника

```
Returns 64-bit optimized methods for nistp224
 \return  EC_METHOD object
```

<a id="sym-1861519"></a>

## EC_GFp_nistp256_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 79 · prototype

```
const EC_METHOD * EC_GFp_nistp256_method(void)
```

Комментарий исходника

```
Returns 64-bit optimized methods for nistp256
 \return  EC_METHOD object
```

<a id="sym-1861520"></a>

## EC_GFp_nistp521_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 84 · prototype

```
const EC_METHOD * EC_GFp_nistp521_method(void)
```

Комментарий исходника

```
Returns 64-bit optimized methods for nistp521
 \return  EC_METHOD object
```

<a id="sym-1861521"></a>

## EC_GF2m_simple_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 95 · prototype

```
const EC_METHOD * EC_GF2m_simple_method(void)
```

Комментарий исходника

```
Returns the basic GF2m ec method
 \return  EC_METHOD object
```

<a id="sym-1861522"></a>

## EC_GROUP_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 107 · prototype

```
EC_GROUP * EC_GROUP_new(const EC_METHOD * meth)
```

Комментарий исходника

```
Creates a new EC_GROUP object
 \param   meth  EC_METHOD to use
 \return  newly created EC_GROUP object or NULL in case of an error.
```

<a id="sym-1861523"></a>

## EC_GROUP_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 112 · prototype

```
void EC_GROUP_free(EC_GROUP * group)
```

Комментарий исходника

```
Frees a EC_GROUP object
 \param  group  EC_GROUP object to be freed.
```

<a id="sym-1861524"></a>

## EC_GROUP_clear_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 117 · prototype

```
void EC_GROUP_clear_free(EC_GROUP * group)
```

Комментарий исходника

```
Clears and frees a EC_GROUP object
 \param  group  EC_GROUP object to be cleared and freed.
```

<a id="sym-1861525"></a>

## EC_GROUP_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 124 · prototype

```
int EC_GROUP_copy(EC_GROUP * dst,const EC_GROUP * src)
```

Комментарий исходника

```
Copies EC_GROUP objects. Note: both EC_GROUPs must use the same EC_METHOD.
 \param  dst  destination EC_GROUP object
 \param  src  source EC_GROUP object
 \return 1 on success and 0 if an error occurred.
```

<a id="sym-1861526"></a>

## EC_GROUP_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 131 · prototype

```
EC_GROUP * EC_GROUP_dup(const EC_GROUP * src)
```

Комментарий исходника

```
Creates a new EC_GROUP object and copies the copies the content
 form src to the newly created EC_KEY object
 \param  src  source EC_GROUP object
 \return newly created EC_GROUP object or NULL in case of an error.
```

<a id="sym-1861527"></a>

## EC_GROUP_method_of

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 137 · prototype

```
const EC_METHOD * EC_GROUP_method_of(const EC_GROUP * group)
```

Комментарий исходника

```
Returns the EC_METHOD of the EC_GROUP object.
 \param  group  EC_GROUP object
 \return EC_METHOD used in this EC_GROUP object.
```

<a id="sym-1861528"></a>

## EC_METHOD_get_field_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 143 · prototype

```
int EC_METHOD_get_field_type(const EC_METHOD * meth)
```

Комментарий исходника

```
Returns the field type of the EC_METHOD.
 \param  meth  EC_METHOD object
 \return NID of the underlying field type OID.
```

<a id="sym-1861529"></a>

## EC_GROUP_set_generator

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 153 · prototype

```
int EC_GROUP_set_generator(EC_GROUP * group,const EC_POINT * generator,const BIGNUM * order,const BIGNUM * cofactor)
```

Комментарий исходника

```
Sets the generator and its order/cofactor of a EC_GROUP object.
 \param  group      EC_GROUP object
 \param  generator  EC_POINT object with the generator.
 \param  order      the order of the group generated by the generator.
 \param  cofactor   the index of the sub-group generated by the generator
                    in the group of all points on the elliptic curve.
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861530"></a>

## EC_GROUP_get0_generator

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 160 · prototype

```
const EC_POINT * EC_GROUP_get0_generator(const EC_GROUP * group)
```

Комментарий исходника

```
Returns the generator of a EC_GROUP object.
 \param  group  EC_GROUP object
 \return the currently used generator (possibly NULL).
```

<a id="sym-1861531"></a>

## EC_GROUP_get_mont_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 166 · prototype

```
BN_MONT_CTX * EC_GROUP_get_mont_data(const EC_GROUP * group)
```

Комментарий исходника

```
Returns the montgomery data for order(Generator)
 \param  group  EC_GROUP object
 \return the currently used montgomery data (possibly NULL).
```

<a id="sym-1861532"></a>

## EC_GROUP_get_order

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 174 · prototype

```
int EC_GROUP_get_order(const EC_GROUP * group,BIGNUM * order,BN_CTX * ctx)
```

Комментарий исходника

```
Gets the order of a EC_GROUP
 \param  group  EC_GROUP object
 \param  order  BIGNUM to which the order is copied
 \param  ctx    unused
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861533"></a>

## EC_GROUP_get0_order

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 180 · prototype

```
const BIGNUM * EC_GROUP_get0_order(const EC_GROUP * group)
```

Комментарий исходника

```
Gets the order of an EC_GROUP
 \param  group  EC_GROUP object
 \return the group order
```

<a id="sym-1861534"></a>

## EC_GROUP_order_bits

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 186 · prototype

```
int EC_GROUP_order_bits(const EC_GROUP * group)
```

Комментарий исходника

```
Gets the number of bits of the order of an EC_GROUP
 \param  group  EC_GROUP object
 \return number of bits of group order.
```

<a id="sym-1861535"></a>

## EC_GROUP_get_cofactor

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 194 · prototype

```
int EC_GROUP_get_cofactor(const EC_GROUP * group,BIGNUM * cofactor,BN_CTX * ctx)
```

Комментарий исходника

```
Gets the cofactor of a EC_GROUP
 \param  group     EC_GROUP object
 \param  cofactor  BIGNUM to which the cofactor is copied
 \param  ctx       unused
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861536"></a>

## EC_GROUP_get0_cofactor

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 201 · prototype

```
const BIGNUM * EC_GROUP_get0_cofactor(const EC_GROUP * group)
```

Комментарий исходника

```
Gets the cofactor of an EC_GROUP
 \param  group  EC_GROUP object
 \return the group cofactor
```

<a id="sym-1861537"></a>

## EC_GROUP_set_curve_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 207 · prototype

```
void EC_GROUP_set_curve_name(EC_GROUP * group,int nid)
```

Комментарий исходника

```
Sets the name of a EC_GROUP object
 \param  group  EC_GROUP object
 \param  nid    NID of the curve name OID
```

<a id="sym-1861538"></a>

## EC_GROUP_get_curve_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 213 · prototype

```
int EC_GROUP_get_curve_name(const EC_GROUP * group)
```

Комментарий исходника

```
Returns the curve name of a EC_GROUP object
 \param  group  EC_GROUP object
 \return NID of the curve name OID or 0 if not set.
```

<a id="sym-1861539"></a>

## EC_GROUP_set_asn1_flag

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 215 · prototype

```
void EC_GROUP_set_asn1_flag(EC_GROUP * group,int flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861540"></a>

## EC_GROUP_get_asn1_flag

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 216 · prototype

```
int EC_GROUP_get_asn1_flag(const EC_GROUP * group)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861541"></a>

## EC_GROUP_set_point_conversion_form

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 218 · prototype

```
void EC_GROUP_set_point_conversion_form(EC_GROUP * group,point_conversion_form_t form)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861542"></a>

## EC_GROUP_get_point_conversion_form

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 220 · prototype

```
point_conversion_form_t EC_GROUP_get_point_conversion_form(const EC_GROUP *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861543"></a>

## EC_GROUP_get0_seed

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 222 · prototype

```
unsigned char * EC_GROUP_get0_seed(const EC_GROUP * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861544"></a>

## EC_GROUP_get_seed_len

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 223 · prototype

```
size_t EC_GROUP_get_seed_len(const EC_GROUP *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861545"></a>

## EC_GROUP_set_seed

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 224 · prototype

```
size_t EC_GROUP_set_seed(EC_GROUP *,const unsigned char *,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861546"></a>

## EC_GROUP_set_curve

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 236 · prototype

```
int EC_GROUP_set_curve(EC_GROUP * group,const BIGNUM * p,const BIGNUM * a,const BIGNUM * b,BN_CTX * ctx)
```

Комментарий исходника

```
Sets the parameters of a ec curve defined by y^2 = x^3 + a*x + b (for GFp)
 or y^2 + x*y = x^3 + a*x^2 + b (for GF2m)
 \param  group  EC_GROUP object
 \param  p      BIGNUM with the prime number (GFp) or the polynomial
                defining the underlying field (GF2m)
 \param  a      BIGNUM with parameter a of the equation
 \param  b      BIGNUM with parameter b of the equation
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861547"></a>

## EC_GROUP_get_curve

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 249 · prototype

```
int EC_GROUP_get_curve(const EC_GROUP * group,BIGNUM * p,BIGNUM * a,BIGNUM * b,BN_CTX * ctx)
```

Комментарий исходника

```
Gets the parameters of the ec curve defined by y^2 = x^3 + a*x + b (for GFp)
 or y^2 + x*y = x^3 + a*x^2 + b (for GF2m)
 \param  group  EC_GROUP object
 \param  p      BIGNUM with the prime number (GFp) or the polynomial
                defining the underlying field (GF2m)
 \param  a      BIGNUM for parameter a of the equation
 \param  b      BIGNUM for parameter b of the equation
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861548"></a>

## DEPRECATEDIN_1_2_0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 274 · prototype

```
int EC_GROUP_set_curve_GFp (EC_GROUP * group,const BIGNUM * p,const BIGNUM * a,const BIGNUM * b,BN_CTX * ctx) DEPRECATEDIN_1_2_0(int EC_GROUP_get_curve_GFp (const EC_GROUP * group,BIGNUM * p,BIGNUM * a,BIGNUM * b,BN_CTX * ctx))
```

[Одноимённые определения макроса](macros.md#macro-462)

Комментарий исходника

```
Gets the parameters of an ec curve. Synonym for EC_GROUP_get_curve
 \param  group  EC_GROUP object
 \param  p      BIGNUM with the prime number (GFp) or the polynomial
                defining the underlying field (GF2m)
 \param  a      BIGNUM for parameter a of the equation
 \param  b      BIGNUM for parameter b of the equation
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861549"></a>

## EC_GROUP_check

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 316 · prototype

```
int EC_GROUP_check(const EC_GROUP * group,BN_CTX * ctx)
```

Комментарий исходника

```
Checks whether the parameter in the EC_GROUP define a valid ec group
 \param  group  EC_GROUP object
 \param  ctx    BN_CTX object (optional)
 \return 1 if group is a valid ec group and 0 otherwise
```

<a id="sym-1861550"></a>

## EC_GROUP_check_discriminant

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 323 · prototype

```
int EC_GROUP_check_discriminant(const EC_GROUP * group,BN_CTX * ctx)
```

Комментарий исходника

```
Checks whether the discriminant of the elliptic curve is zero or not
 \param  group  EC_GROUP object
 \param  ctx    BN_CTX object (optional)
 \return 1 if the discriminant is not zero and 0 otherwise
```

<a id="sym-1861551"></a>

## EC_GROUP_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 331 · prototype

```
int EC_GROUP_cmp(const EC_GROUP * a,const EC_GROUP * b,BN_CTX * ctx)
```

Комментарий исходника

```
Compares two EC_GROUP objects
 \param  a    first EC_GROUP object
 \param  b    second EC_GROUP object
 \param  ctx  BN_CTX object (optional)
 \return 0 if the groups are equal, 1 if not, or -1 on error
```

<a id="sym-1861552"></a>

## EC_GROUP_new_curve_GFp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 346 · prototype

```
EC_GROUP * EC_GROUP_new_curve_GFp(const BIGNUM * p,const BIGNUM * a,const BIGNUM * b,BN_CTX * ctx)
```

Комментарий исходника

```
Creates a new EC_GROUP object with the specified parameters defined
 over GFp (defined by the equation y^2 = x^3 + a*x + b)
 \param  p    BIGNUM with the prime number
 \param  a    BIGNUM with the parameter a of the equation
 \param  b    BIGNUM with the parameter b of the equation
 \param  ctx  BN_CTX object (optional)
 \return newly created EC_GROUP object with the specified parameters
```

<a id="sym-1861553"></a>

## EC_GROUP_new_curve_GF2m

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 357 · prototype

```
EC_GROUP * EC_GROUP_new_curve_GF2m(const BIGNUM * p,const BIGNUM * a,const BIGNUM * b,BN_CTX * ctx)
```

Комментарий исходника

```
Creates a new EC_GROUP object with the specified parameters defined
 over GF2m (defined by the equation y^2 + x*y = x^3 + a*x^2 + b)
 \param  p    BIGNUM with the polynomial defining the underlying field
 \param  a    BIGNUM with the parameter a of the equation
 \param  b    BIGNUM with the parameter b of the equation
 \param  ctx  BN_CTX object (optional)
 \return newly created EC_GROUP object with the specified parameters
```

<a id="sym-1861554"></a>

## EC_GROUP_new_by_curve_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 366 · prototype

```
EC_GROUP * EC_GROUP_new_by_curve_name(int nid)
```

Комментарий исходника

```
Creates a EC_GROUP object with a curve specified by a NID
 \param  nid  NID of the OID of the curve name
 \return newly created EC_GROUP object with specified curve or NULL
         if an error occurred
```

<a id="sym-1861555"></a>

## EC_GROUP_new_from_ecparameters

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 373 · prototype

```
EC_GROUP * EC_GROUP_new_from_ecparameters(const ECPARAMETERS * params)
```

Комментарий исходника

```
Creates a new EC_GROUP object from an ECPARAMETERS object
 \param  params  pointer to the ECPARAMETERS object
 \return newly created EC_GROUP object with specified curve or NULL
         if an error occurred
```

<a id="sym-1861556"></a>

## EC_GROUP_get_ecparameters

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 381 · prototype

```
ECPARAMETERS * EC_GROUP_get_ecparameters(const EC_GROUP * group,ECPARAMETERS * params)
```

Комментарий исходника

```
Creates an ECPARAMETERS object for the given EC_GROUP object.
 \param  group   pointer to the EC_GROUP object
 \param  params  pointer to an existing ECPARAMETERS object or NULL
 \return pointer to the new ECPARAMETERS object or NULL
         if an error occurred.
```

<a id="sym-1861557"></a>

## EC_GROUP_new_from_ecpkparameters

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 389 · prototype

```
EC_GROUP * EC_GROUP_new_from_ecpkparameters(const ECPKPARAMETERS * params)
```

Комментарий исходника

```
Creates a new EC_GROUP object from an ECPKPARAMETERS object
 \param  params  pointer to an existing ECPKPARAMETERS object, or NULL
 \return newly created EC_GROUP object with specified curve, or NULL
         if an error occurred
```

<a id="sym-1861558"></a>

## EC_GROUP_get_ecpkparameters

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 397 · prototype

```
ECPKPARAMETERS * EC_GROUP_get_ecpkparameters(const EC_GROUP * group,ECPKPARAMETERS * params)
```

Комментарий исходника

```
Creates an ECPKPARAMETERS object for the given EC_GROUP object.
 \param  group   pointer to the EC_GROUP object
 \param  params  pointer to an existing ECPKPARAMETERS object or NULL
 \return pointer to the new ECPKPARAMETERS object or NULL
         if an error occurred.
```

<a id="sym-1861559"></a>

## EC_get_builtin_curves

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 415 · prototype

```
size_t EC_get_builtin_curves(EC_builtin_curve * r,size_t nitems)
```

Комментарий исходника

```
EC_builtin_curves(EC_builtin_curve *r, size_t size) returns number of all
available curves or zero if a error occurred. In case r is not zero,
nitems EC_builtin_curve structures are filled with the data of the first
nitems internal groups
```

<a id="sym-1861560"></a>

## EC_curve_nid2nist

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 417 · prototype

```
const char * EC_curve_nid2nist(int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861561"></a>

## EC_curve_nist2nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 418 · prototype

```
int EC_curve_nist2nid(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861562"></a>

## EC_POINT_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 428 · prototype

```
EC_POINT * EC_POINT_new(const EC_GROUP * group)
```

Комментарий исходника

```
Creates a new EC_POINT object for the specified EC_GROUP
 \param  group  EC_GROUP the underlying EC_GROUP object
 \return newly created EC_POINT object or NULL if an error occurred
```

<a id="sym-1861563"></a>

## EC_POINT_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 433 · prototype

```
void EC_POINT_free(EC_POINT * point)
```

Комментарий исходника

```
Frees a EC_POINT object
 \param  point  EC_POINT object to be freed
```

<a id="sym-1861564"></a>

## EC_POINT_clear_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 438 · prototype

```
void EC_POINT_clear_free(EC_POINT * point)
```

Комментарий исходника

```
Clears and frees a EC_POINT object
 \param  point  EC_POINT object to be cleared and freed
```

<a id="sym-1861565"></a>

## EC_POINT_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 445 · prototype

```
int EC_POINT_copy(EC_POINT * dst,const EC_POINT * src)
```

Комментарий исходника

```
Copies EC_POINT object
 \param  dst  destination EC_POINT object
 \param  src  source EC_POINT object
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861566"></a>

## EC_POINT_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 453 · prototype

```
EC_POINT * EC_POINT_dup(const EC_POINT * src,const EC_GROUP * group)
```

Комментарий исходника

```
Creates a new EC_POINT object and copies the content of the supplied
 EC_POINT
 \param  src    source EC_POINT object
 \param  group  underlying the EC_GROUP object
 \return newly created EC_POINT object or NULL if an error occurred
```

<a id="sym-1861567"></a>

## EC_POINT_method_of

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 459 · prototype

```
const EC_METHOD * EC_POINT_method_of(const EC_POINT * point)
```

Комментарий исходника

```
Returns the EC_METHOD used in EC_POINT object
 \param  point  EC_POINT object
 \return the EC_METHOD used
```

<a id="sym-1861568"></a>

## EC_POINT_set_to_infinity

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 466 · prototype

```
int EC_POINT_set_to_infinity(const EC_GROUP * group,EC_POINT * point)
```

Комментарий исходника

```
Sets a point to infinity (neutral element)
 \param  group  underlying EC_GROUP object
 \param  point  EC_POINT to set to infinity
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861569"></a>

## EC_POINT_set_Jprojective_coordinates_GFp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 477 · prototype

```
int EC_POINT_set_Jprojective_coordinates_GFp(const EC_GROUP * group,EC_POINT * p,const BIGNUM * x,const BIGNUM * y,const BIGNUM * z,BN_CTX * ctx)
```

Комментарий исходника

```
Sets the jacobian projective coordinates of a EC_POINT over GFp
 \param  group  underlying EC_GROUP object
 \param  p      EC_POINT object
 \param  x      BIGNUM with the x-coordinate
 \param  y      BIGNUM with the y-coordinate
 \param  z      BIGNUM with the z-coordinate
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861570"></a>

## EC_POINT_get_Jprojective_coordinates_GFp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 491 · prototype

```
int EC_POINT_get_Jprojective_coordinates_GFp(const EC_GROUP * group,const EC_POINT * p,BIGNUM * x,BIGNUM * y,BIGNUM * z,BN_CTX * ctx)
```

Комментарий исходника

```
Gets the jacobian projective coordinates of a EC_POINT over GFp
 \param  group  underlying EC_GROUP object
 \param  p      EC_POINT object
 \param  x      BIGNUM for the x-coordinate
 \param  y      BIGNUM for the y-coordinate
 \param  z      BIGNUM for the z-coordinate
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861571"></a>

## EC_POINT_set_affine_coordinates

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 504 · prototype

```
int EC_POINT_set_affine_coordinates(const EC_GROUP * group,EC_POINT * p,const BIGNUM * x,const BIGNUM * y,BN_CTX * ctx)
```

Комментарий исходника

```
Sets the affine coordinates of an EC_POINT
 \param  group  underlying EC_GROUP object
 \param  p      EC_POINT object
 \param  x      BIGNUM with the x-coordinate
 \param  y      BIGNUM with the y-coordinate
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861572"></a>

## EC_POINT_get_affine_coordinates

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 516 · prototype

```
int EC_POINT_get_affine_coordinates(const EC_GROUP * group,const EC_POINT * p,BIGNUM * x,BIGNUM * y,BN_CTX * ctx)
```

Комментарий исходника

```
Gets the affine coordinates of an EC_POINT.
 \param  group  underlying EC_GROUP object
 \param  p      EC_POINT object
 \param  x      BIGNUM for the x-coordinate
 \param  y      BIGNUM for the y-coordinate
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861573"></a>

## DEPRECATEDIN_1_2_0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 543 · prototype

```
int EC_POINT_set_affine_coordinates_GFp (const EC_GROUP * group,EC_POINT * p,const BIGNUM * x,const BIGNUM * y,BN_CTX * ctx) DEPRECATEDIN_1_2_0(int EC_POINT_get_affine_coordinates_GFp (const EC_GROUP * group,const EC_POINT * p,BIGNUM * x,BIGNUM * y,BN_CTX * ctx))
```

[Одноимённые определения макроса](macros.md#macro-462)

Комментарий исходника

```
Gets the affine coordinates of an EC_POINT. A synonym of
 EC_POINT_get_affine_coordinates
 \param  group  underlying EC_GROUP object
 \param  p      EC_POINT object
 \param  x      BIGNUM for the x-coordinate
 \param  y      BIGNUM for the y-coordinate
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861574"></a>

## DEPRECATEDIN_1_2_0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 585 · prototype

```
int EC_POINT_set_compressed_coordinates_GFp (const EC_GROUP * group,EC_POINT * p,const BIGNUM * x,int y_bit,BN_CTX * ctx) DEPRECATEDIN_1_2_0(int EC_POINT_set_affine_coordinates_GF2m (const EC_GROUP * group,EC_POINT * p,const BIGNUM * x,const BIGNUM * y,BN_CTX * ctx))
```

[Одноимённые определения макроса](macros.md#macro-462)

Комментарий исходника

```
Sets the affine coordinates of an EC_POINT. A synonym of
 EC_POINT_set_affine_coordinates
 \param  group  underlying EC_GROUP object
 \param  p      EC_POINT object
 \param  x      BIGNUM with the x-coordinate
 \param  y      BIGNUM with the y-coordinate
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861575"></a>

## EC_POINT_oct2point

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 643 · prototype

```
int EC_POINT_oct2point(const EC_GROUP * group,EC_POINT * p,const unsigned char * buf,size_t len,BN_CTX * ctx)
```

Комментарий исходника

```
Decodes a EC_POINT from a octet string
 \param  group  underlying EC_GROUP object
 \param  p      EC_POINT object
 \param  buf    memory buffer with the encoded ec point
 \param  len    length of the encoded ec point
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861576"></a>

## EC_POINT_point2buf

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 654 · prototype

```
size_t EC_POINT_point2buf(const EC_GROUP * group,const EC_POINT * point,point_conversion_form_t form,unsigned char ** pbuf,BN_CTX * ctx)
```

Комментарий исходника

```
Encodes an EC_POINT object to an allocated octet string
 \param  group  underlying EC_GROUP object
 \param  point  EC_POINT object
 \param  form   point conversion form
 \param  pbuf   returns pointer to allocated buffer
 \param  ctx    BN_CTX object (optional)
 \return the length of the encoded octet string or 0 if an error occurred
```

<a id="sym-1861577"></a>

## EC_POINT_point2bn

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 659 · prototype

```
BIGNUM * EC_POINT_point2bn(const EC_GROUP *,const EC_POINT *,point_conversion_form_t form,BIGNUM *,BN_CTX *)
```

Комментарий исходника

```
other interfaces to point2oct/oct2point:
```

<a id="sym-1861578"></a>

## EC_POINT_bn2point

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 661 · prototype

```
EC_POINT * EC_POINT_bn2point(const EC_GROUP *,const BIGNUM *,EC_POINT *,BN_CTX *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861579"></a>

## EC_POINT_point2hex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 663 · prototype

```
char * EC_POINT_point2hex(const EC_GROUP *,const EC_POINT *,point_conversion_form_t form,BN_CTX *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861580"></a>

## EC_POINT_hex2point

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 665 · prototype

```
EC_POINT * EC_POINT_hex2point(const EC_GROUP *,const char *,EC_POINT *,BN_CTX *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861581"></a>

## EC_POINT_add

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 680 · prototype

```
int EC_POINT_add(const EC_GROUP * group,EC_POINT * r,const EC_POINT * a,const EC_POINT * b,BN_CTX * ctx)
```

Комментарий исходника

```
Computes the sum of two EC_POINT
 \param  group  underlying EC_GROUP object
 \param  r      EC_POINT object for the result (r = a + b)
 \param  a      EC_POINT object with the first summand
 \param  b      EC_POINT object with the second summand
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861582"></a>

## EC_POINT_dbl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 690 · prototype

```
int EC_POINT_dbl(const EC_GROUP * group,EC_POINT * r,const EC_POINT * a,BN_CTX * ctx)
```

Комментарий исходника

```
Computes the double of a EC_POINT
 \param  group  underlying EC_GROUP object
 \param  r      EC_POINT object for the result (r = 2 * a)
 \param  a      EC_POINT object
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861583"></a>

## EC_POINT_invert

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 699 · prototype

```
int EC_POINT_invert(const EC_GROUP * group,EC_POINT * a,BN_CTX * ctx)
```

Комментарий исходника

```
Computes the inverse of a EC_POINT
 \param  group  underlying EC_GROUP object
 \param  a      EC_POINT object to be inverted (it's used for the result as well)
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861584"></a>

## EC_POINT_is_at_infinity

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 706 · prototype

```
int EC_POINT_is_at_infinity(const EC_GROUP * group,const EC_POINT * p)
```

Комментарий исходника

```
Checks whether the point is the neutral element of the group
 \param  group  the underlying EC_GROUP object
 \param  p      EC_POINT object
 \return 1 if the point is the neutral element and 0 otherwise
```

<a id="sym-1861585"></a>

## EC_POINT_is_on_curve

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 714 · prototype

```
int EC_POINT_is_on_curve(const EC_GROUP * group,const EC_POINT * point,BN_CTX * ctx)
```

Комментарий исходника

```
Checks whether the point is on the curve
 \param  group  underlying EC_GROUP object
 \param  point  EC_POINT object to check
 \param  ctx    BN_CTX object (optional)
 \return 1 if the point is on the curve, 0 if not, or -1 on error
```

<a id="sym-1861586"></a>

## EC_POINT_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 724 · prototype

```
int EC_POINT_cmp(const EC_GROUP * group,const EC_POINT * a,const EC_POINT * b,BN_CTX * ctx)
```

Комментарий исходника

```
Compares two EC_POINTs
 \param  group  underlying EC_GROUP object
 \param  a      first EC_POINT object
 \param  b      second EC_POINT object
 \param  ctx    BN_CTX object (optional)
 \return 1 if the points are not equal, 0 if they are, or -1 on error
```

<a id="sym-1861587"></a>

## EC_POINT_make_affine

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 727 · prototype

```
int EC_POINT_make_affine(const EC_GROUP * group,EC_POINT * point,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861588"></a>

## EC_POINTs_make_affine

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 728 · prototype

```
int EC_POINTs_make_affine(const EC_GROUP * group,size_t num,EC_POINT * points[],BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861589"></a>

## EC_POINTs_mul

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 741 · prototype

```
int EC_POINTs_mul(const EC_GROUP * group,EC_POINT * r,const BIGNUM * n,size_t num,const EC_POINT * p[],const BIGNUM * m[],BN_CTX * ctx)
```

Комментарий исходника

```
Computes r = generator * n + sum_{i=0}^{num-1} p[i] * m[i]
 \param  group  underlying EC_GROUP object
 \param  r      EC_POINT object for the result
 \param  n      BIGNUM with the multiplier for the group generator (optional)
 \param  num    number further summands
 \param  p      array of size num of EC_POINT objects
 \param  m      array of size num of BIGNUM objects
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861590"></a>

## EC_POINT_mul

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 754 · prototype

```
int EC_POINT_mul(const EC_GROUP * group,EC_POINT * r,const BIGNUM * n,const EC_POINT * q,const BIGNUM * m,BN_CTX * ctx)
```

Комментарий исходника

```
Computes r = generator * n + q * m
 \param  group  underlying EC_GROUP object
 \param  r      EC_POINT object for the result
 \param  n      BIGNUM with the multiplier for the group generator (optional)
 \param  q      EC_POINT object with the first factor of the second summand
 \param  m      BIGNUM with the second factor of the second summand
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861591"></a>

## EC_GROUP_precompute_mult

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 762 · prototype

```
int EC_GROUP_precompute_mult(EC_GROUP * group,BN_CTX * ctx)
```

Комментарий исходника

```
Stores multiples of generator for faster point multiplication
 \param  group  EC_GROUP object
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861592"></a>

## EC_GROUP_have_precompute_mult

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 768 · prototype

```
int EC_GROUP_have_precompute_mult(const EC_GROUP * group)
```

Комментарий исходника

```
Reports whether a precomputation has been done
 \param  group  EC_GROUP object
 \return 1 if a pre-computation has been done and 0 otherwise
```

<a id="sym-1861593"></a>

## DECLARE_ASN1_ALLOC_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 775 · prototype

```
ECPKPARAMETERS DECLARE_ASN1_ALLOC_FUNCTIONS(ECPKPARAMETERS)
```

[Одноимённые определения макроса](macros.md#macro-233)

<a id="sym-1861594"></a>

## EC_GROUP_get_trinomial_basis

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 785 · prototype

```
int EC_GROUP_get_trinomial_basis(const EC_GROUP *,unsigned int * k)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861595"></a>

## EC_GROUP_get_pentanomial_basis

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 786 · prototype

```
int EC_GROUP_get_pentanomial_basis(const EC_GROUP *,unsigned int * k1,unsigned int * k2,unsigned int * k3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861596"></a>

## d2i_ECPKParameters

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 793 · prototype

```
EC_GROUP * d2i_ECPKParameters(EC_GROUP **,const unsigned char ** in,long len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861597"></a>

## i2d_ECPKParameters

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 794 · prototype

```
int i2d_ECPKParameters(const EC_GROUP *,unsigned char ** out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861598"></a>

## ECPKParameters_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 806 · prototype

```
int ECPKParameters_print(BIO * bp,const EC_GROUP * x,int off)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861599"></a>

## ECPKParameters_print_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 808 · prototype

```
int ECPKParameters_print_fp(FILE * fp,const EC_GROUP * x,int off)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861600"></a>

## EC_KEY_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 827 · prototype

```
EC_KEY * EC_KEY_new(void)
```

Комментарий исходника

```
Creates a new EC_KEY object.
 \return EC_KEY object or NULL if an error occurred.
```

<a id="sym-1861601"></a>

## EC_KEY_get_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 829 · prototype

```
int EC_KEY_get_flags(const EC_KEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861602"></a>

## EC_KEY_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 831 · prototype

```
void EC_KEY_set_flags(EC_KEY * key,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861603"></a>

## EC_KEY_clear_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 833 · prototype

```
void EC_KEY_clear_flags(EC_KEY * key,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861604"></a>

## EC_KEY_decoded_from_explicit_params

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 835 · prototype

```
int EC_KEY_decoded_from_explicit_params(const EC_KEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861605"></a>

## EC_KEY_new_by_curve_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 842 · prototype

```
EC_KEY * EC_KEY_new_by_curve_name(int nid)
```

Комментарий исходника

```
Creates a new EC_KEY object using a named curve as underlying
 EC_GROUP object.
 \param  nid  NID of the named curve.
 \return EC_KEY object or NULL if an error occurred.
```

<a id="sym-1861606"></a>

## EC_KEY_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 847 · prototype

```
void EC_KEY_free(EC_KEY * key)
```

Комментарий исходника

```
Frees a EC_KEY object.
 \param  key  EC_KEY object to be freed.
```

<a id="sym-1861607"></a>

## EC_KEY_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 854 · prototype

```
EC_KEY * EC_KEY_copy(EC_KEY * dst,const EC_KEY * src)
```

Комментарий исходника

```
Copies a EC_KEY object.
 \param  dst  destination EC_KEY object
 \param  src  src EC_KEY object
 \return dst or NULL if an error occurred.
```

<a id="sym-1861608"></a>

## EC_KEY_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 860 · prototype

```
EC_KEY * EC_KEY_dup(const EC_KEY * src)
```

Комментарий исходника

```
Creates a new EC_KEY object and copies the content from src to it.
 \param  src  the source EC_KEY object
 \return newly created EC_KEY object or NULL if an error occurred.
```

<a id="sym-1861609"></a>

## EC_KEY_up_ref

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 866 · prototype

```
int EC_KEY_up_ref(EC_KEY * key)
```

Комментарий исходника

```
Increases the internal reference count of a EC_KEY object.
 \param  key  EC_KEY object
 \return 1 on success and 0 if an error occurred.
```

<a id="sym-1861610"></a>

## EC_KEY_get0_engine

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 872 · prototype

```
ENGINE * EC_KEY_get0_engine(const EC_KEY * eckey)
```

Комментарий исходника

```
Returns the ENGINE object of a EC_KEY object
 \param  eckey  EC_KEY object
 \return the ENGINE object (possibly NULL).
```

<a id="sym-1861611"></a>

## EC_KEY_get0_group

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 878 · prototype

```
const EC_GROUP * EC_KEY_get0_group(const EC_KEY * key)
```

Комментарий исходника

```
Returns the EC_GROUP object of a EC_KEY object
 \param  key  EC_KEY object
 \return the EC_GROUP object (possibly NULL).
```

<a id="sym-1861612"></a>

## EC_KEY_set_group

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 886 · prototype

```
int EC_KEY_set_group(EC_KEY * key,const EC_GROUP * group)
```

Комментарий исходника

```
Sets the EC_GROUP of a EC_KEY object.
 \param  key    EC_KEY object
 \param  group  EC_GROUP to use in the EC_KEY object (note: the EC_KEY
                object will use an own copy of the EC_GROUP).
 \return 1 on success and 0 if an error occurred.
```

<a id="sym-1861613"></a>

## EC_KEY_get0_private_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 892 · prototype

```
const BIGNUM * EC_KEY_get0_private_key(const EC_KEY * key)
```

Комментарий исходника

```
Returns the private key of a EC_KEY object.
 \param  key  EC_KEY object
 \return a BIGNUM with the private key (possibly NULL).
```

<a id="sym-1861614"></a>

## EC_KEY_set_private_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 900 · prototype

```
int EC_KEY_set_private_key(EC_KEY * key,const BIGNUM * prv)
```

Комментарий исходника

```
Sets the private key of a EC_KEY object.
 \param  key  EC_KEY object
 \param  prv  BIGNUM with the private key (note: the EC_KEY object
              will use an own copy of the BIGNUM).
 \return 1 on success and 0 if an error occurred.
```

<a id="sym-1861615"></a>

## EC_KEY_get0_public_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 906 · prototype

```
const EC_POINT * EC_KEY_get0_public_key(const EC_KEY * key)
```

Комментарий исходника

```
Returns the public key of a EC_KEY object.
 \param  key  the EC_KEY object
 \return a EC_POINT object with the public key (possibly NULL)
```

<a id="sym-1861616"></a>

## EC_KEY_set_public_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 914 · prototype

```
int EC_KEY_set_public_key(EC_KEY * key,const EC_POINT * pub)
```

Комментарий исходника

```
Sets the public key of a EC_KEY object.
 \param  key  EC_KEY object
 \param  pub  EC_POINT object with the public key (note: the EC_KEY object
              will use an own copy of the EC_POINT object).
 \return 1 on success and 0 if an error occurred.
```

<a id="sym-1861617"></a>

## EC_KEY_get_enc_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 916 · prototype

```
unsigned EC_KEY_get_enc_flags(const EC_KEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861618"></a>

## EC_KEY_set_enc_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 917 · prototype

```
void EC_KEY_set_enc_flags(EC_KEY * eckey,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861619"></a>

## EC_KEY_get_conv_form

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 918 · prototype

```
point_conversion_form_t EC_KEY_get_conv_form(const EC_KEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861620"></a>

## EC_KEY_set_conv_form

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 919 · prototype

```
void EC_KEY_set_conv_form(EC_KEY * eckey,point_conversion_form_t cform)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861621"></a>

## EC_KEY_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 923 · prototype

```
int EC_KEY_set_ex_data(EC_KEY * key,int idx,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861622"></a>

## EC_KEY_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 924 · prototype

```
void * EC_KEY_get_ex_data(const EC_KEY * key,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861623"></a>

## EC_KEY_set_asn1_flag

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 927 · prototype

```
void EC_KEY_set_asn1_flag(EC_KEY * eckey,int asn1_flag)
```

Комментарий исходника

```
wrapper functions for the underlying EC_GROUP object
```

<a id="sym-1861624"></a>

## EC_KEY_precompute_mult

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 935 · prototype

```
int EC_KEY_precompute_mult(EC_KEY * key,BN_CTX * ctx)
```

Комментарий исходника

```
Creates a table of pre-computed multiples of the generator to
 accelerate further EC_KEY operations.
 \param  key  EC_KEY object
 \param  ctx  BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred.
```

<a id="sym-1861625"></a>

## EC_KEY_generate_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 941 · prototype

```
int EC_KEY_generate_key(EC_KEY * key)
```

Комментарий исходника

```
Creates a new ec private (and optional a new public) key.
 \param  key  EC_KEY object
 \return 1 on success and 0 if an error occurred.
```

<a id="sym-1861626"></a>

## EC_KEY_check_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 947 · prototype

```
int EC_KEY_check_key(const EC_KEY * key)
```

Комментарий исходника

```
Verifies that a private and/or public key is valid.
 \param  key  the EC_KEY object
 \return 1 on success and 0 otherwise.
```

<a id="sym-1861627"></a>

## EC_KEY_can_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 953 · prototype

```
int EC_KEY_can_sign(const EC_KEY * eckey)
```

Комментарий исходника

```
Indicates if an EC_KEY can be used for signing.
 \param  eckey  the EC_KEY object
 \return 1 if can can sign and 0 otherwise.
```

<a id="sym-1861628"></a>

## EC_KEY_set_public_key_affine_coordinates

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 962 · prototype

```
int EC_KEY_set_public_key_affine_coordinates(EC_KEY * key,BIGNUM * x,BIGNUM * y)
```

Комментарий исходника

```
Sets a public key from affine coordinates performing
 necessary NIST PKV tests.
 \param  key  the EC_KEY object
 \param  x    public key x coordinate
 \param  y    public key y coordinate
 \return 1 on success and 0 otherwise.
```

<a id="sym-1861629"></a>

## EC_KEY_key2buf

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 972 · prototype

```
size_t EC_KEY_key2buf(const EC_KEY * key,point_conversion_form_t form,unsigned char ** pbuf,BN_CTX * ctx)
```

Комментарий исходника

```
Encodes an EC_KEY public key to an allocated octet string
 \param  key    key to encode
 \param  form   point conversion form
 \param  pbuf   returns pointer to allocated buffer
 \param  ctx    BN_CTX object (optional)
 \return the length of the encoded octet string or 0 if an error occurred
```

<a id="sym-1861630"></a>

## EC_KEY_oct2key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 983 · prototype

```
int EC_KEY_oct2key(EC_KEY * key,const unsigned char * buf,size_t len,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861631"></a>

## EC_KEY_oct2priv

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 993 · prototype

```
int EC_KEY_oct2priv(EC_KEY * key,const unsigned char * buf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861632"></a>

## EC_KEY_priv2oct

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1003 · prototype

```
size_t EC_KEY_priv2oct(const EC_KEY * key,unsigned char * buf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861633"></a>

## EC_KEY_priv2buf

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1010 · prototype

```
size_t EC_KEY_priv2buf(const EC_KEY * eckey,unsigned char ** pbuf)
```

Комментарий исходника

```
Encodes an EC_KEY private key to an allocated octet string
 \param  eckey  key to encode
 \param  pbuf   returns pointer to allocated buffer
 \return the length of the encoded octet string or 0 if an error occurred
```

<a id="sym-1861634"></a>

## d2i_ECPrivateKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1022 · prototype

```
EC_KEY * d2i_ECPrivateKey(EC_KEY ** key,const unsigned char ** in,long len)
```

Комментарий исходника

```
Decodes a private key from a memory buffer.
 \param  key  a pointer to a EC_KEY object which should be used (or NULL)
 \param  in   pointer to memory with the DER encoded private key
 \param  len  length of the DER encoded private key
 \return the decoded private key or NULL if an error occurred.
```

<a id="sym-1861635"></a>

## i2d_ECPrivateKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1030 · prototype

```
int i2d_ECPrivateKey(EC_KEY * key,unsigned char ** out)
```

Комментарий исходника

```
Encodes a private key object and stores the result in a buffer.
 \param  key  the EC_KEY object to encode
 \param  out  the buffer for the result (if NULL the function returns number
              of bytes needed).
 \return 1 on success and 0 if an error occurred.
```

<a id="sym-1861636"></a>

## d2i_ECParameters

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1043 · prototype

```
EC_KEY * d2i_ECParameters(EC_KEY ** key,const unsigned char ** in,long len)
```

Комментарий исходника

```
Decodes ec parameter from a memory buffer.
 \param  key  a pointer to a EC_KEY object which should be used (or NULL)
 \param  in   pointer to memory with the DER encoded ec parameters
 \param  len  length of the DER encoded ec parameters
 \return a EC_KEY object with the decoded parameters or NULL if an error
         occurred.
```

<a id="sym-1861637"></a>

## i2d_ECParameters

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1051 · prototype

```
int i2d_ECParameters(EC_KEY * key,unsigned char ** out)
```

Комментарий исходника

```
Encodes ec parameter and stores the result in a buffer.
 \param  key  the EC_KEY object with ec parameters to encode
 \param  out  the buffer for the result (if NULL the function returns number
              of bytes needed).
 \return 1 on success and 0 if an error occurred.
```

<a id="sym-1861638"></a>

## o2i_ECPublicKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1065 · prototype

```
EC_KEY * o2i_ECPublicKey(EC_KEY ** key,const unsigned char ** in,long len)
```

Комментарий исходника

```
Decodes a ec public key from a octet string.
 \param  key  a pointer to a EC_KEY object which should be used
 \param  in   memory buffer with the encoded public key
 \param  len  length of the encoded public key
 \return EC_KEY object with decoded public key or NULL if an error
         occurred.
```

<a id="sym-1861639"></a>

## i2o_ECPublicKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1073 · prototype

```
int i2o_ECPublicKey(const EC_KEY * key,unsigned char ** out)
```

Комментарий исходника

```
Encodes a ec public key in an octet string.
 \param  key  the EC_KEY object with the public key
 \param  out  the buffer for the result (if NULL the function returns number
              of bytes needed).
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861640"></a>

## ECParameters_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1080 · prototype

```
int ECParameters_print(BIO * bp,const EC_KEY * key)
```

Комментарий исходника

```
Prints out the ec parameters on human readable form.
 \param  bp   BIO object to which the information is printed
 \param  key  EC_KEY object
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861641"></a>

## EC_KEY_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1088 · prototype

```
int EC_KEY_print(BIO * bp,const EC_KEY * key,int off)
```

Комментарий исходника

```
Prints out the contents of a EC_KEY object
 \param  bp   BIO object to which the information is printed
 \param  key  EC_KEY object
 \param  off  line offset
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861642"></a>

## ECParameters_print_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1096 · prototype

```
int ECParameters_print_fp(FILE * fp,const EC_KEY * key)
```

Комментарий исходника

```
Prints out the ec parameters on human readable form.
 \param  fp   file descriptor to which the information is printed
 \param  key  EC_KEY object
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861643"></a>

## EC_KEY_print_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1104 · prototype

```
int EC_KEY_print_fp(FILE * fp,const EC_KEY * key,int off)
```

Комментарий исходника

```
Prints out the contents of a EC_KEY object
 \param  fp   file descriptor to which the information is printed
 \param  key  EC_KEY object
 \param  off  line offset
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1861644"></a>

## EC_KEY_OpenSSL

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1108 · prototype

```
const EC_KEY_METHOD * EC_KEY_OpenSSL(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861645"></a>

## EC_KEY_get_default_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1109 · prototype

```
const EC_KEY_METHOD * EC_KEY_get_default_method(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861646"></a>

## EC_KEY_set_default_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1110 · prototype

```
void EC_KEY_set_default_method(const EC_KEY_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861647"></a>

## EC_KEY_get_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1111 · prototype

```
const EC_KEY_METHOD * EC_KEY_get_method(const EC_KEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861648"></a>

## EC_KEY_set_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1112 · prototype

```
int EC_KEY_set_method(EC_KEY * key,const EC_KEY_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861649"></a>

## EC_KEY_new_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1113 · prototype

```
EC_KEY * EC_KEY_new_method(ENGINE * engine)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861650"></a>

## ECDH_KDF_X9_62

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1120 · prototype

```
int ECDH_KDF_X9_62(unsigned char * out,size_t outlen,const unsigned char * Z,size_t Zlen,const unsigned char * sinfo,size_t sinfolen,const EVP_MD * md)
```

Комментарий исходника

```
The old name for ecdh_KDF_X9_63
 The ECDH KDF specification has been mistakingly attributed to ANSI X9.62,
 it is actually specified in ANSI X9.63.
 This identifier is retained for backwards compatibility
```

<a id="sym-1861651"></a>

## ECDH_compute_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1125 · prototype

```
int ECDH_compute_key(void * out,size_t outlen,const EC_POINT * pub_key,const EC_KEY * ecdh,void * (* KDF)(const void * in,size_t inlen,void * out,size_t * outlen))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861652"></a>

## ECDSA_SIG_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1135 · prototype

```
ECDSA_SIG * ECDSA_SIG_new(void)
```

Комментарий исходника

```
Allocates and initialize a ECDSA_SIG structure
 \return pointer to a ECDSA_SIG structure or NULL if an error occurred
```

<a id="sym-1861653"></a>

## ECDSA_SIG_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1140 · prototype

```
void ECDSA_SIG_free(ECDSA_SIG * sig)
```

Комментарий исходника

```
frees a ECDSA_SIG structure
 \param  sig  pointer to the ECDSA_SIG structure
```

<a id="sym-1861654"></a>

## i2d_ECDSA_SIG

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1149 · prototype

```
int i2d_ECDSA_SIG(const ECDSA_SIG * sig,unsigned char ** pp)
```

Комментарий исходника

```
DER encode content of ECDSA_SIG object (note: this function modifies *pp
 (*pp += length of the DER encoded signature)).
 \param  sig  pointer to the ECDSA_SIG object
 \param  pp   pointer to a unsigned char pointer for the output or NULL
 \return the length of the DER encoded ECDSA_SIG object or a negative value
         on error
```

<a id="sym-1861655"></a>

## d2i_ECDSA_SIG

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1158 · prototype

```
ECDSA_SIG * d2i_ECDSA_SIG(ECDSA_SIG ** sig,const unsigned char ** pp,long len)
```

Комментарий исходника

```
Decodes a DER encoded ECDSA signature (note: this function changes *pp
 (*pp += len)).
 \param  sig  pointer to ECDSA_SIG pointer (may be NULL)
 \param  pp   memory buffer with the DER encoded signature
 \param  len  length of the buffer
 \return pointer to the decoded ECDSA_SIG structure (or NULL)
```

<a id="sym-1861656"></a>

## ECDSA_SIG_get0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1165 · prototype

```
void ECDSA_SIG_get0(const ECDSA_SIG * sig,const BIGNUM ** pr,const BIGNUM ** ps)
```

Комментарий исходника

```
Accessor for r and s fields of ECDSA_SIG
 \param  sig  pointer to ECDSA_SIG structure
 \param  pr   pointer to BIGNUM pointer for r (may be NULL)
 \param  ps   pointer to BIGNUM pointer for s (may be NULL)
```

<a id="sym-1861657"></a>

## ECDSA_SIG_get0_r

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1170 · prototype

```
const BIGNUM * ECDSA_SIG_get0_r(const ECDSA_SIG * sig)
```

Комментарий исходника

```
Accessor for r field of ECDSA_SIG
 \param  sig  pointer to ECDSA_SIG structure
```

<a id="sym-1861658"></a>

## ECDSA_SIG_get0_s

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1175 · prototype

```
const BIGNUM * ECDSA_SIG_get0_s(const ECDSA_SIG * sig)
```

Комментарий исходника

```
Accessor for s field of ECDSA_SIG
 \param  sig  pointer to ECDSA_SIG structure
```

<a id="sym-1861659"></a>

## ECDSA_SIG_set0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1182 · prototype

```
int ECDSA_SIG_set0(ECDSA_SIG * sig,BIGNUM * r,BIGNUM * s)
```

Комментарий исходника

```
Setter for r and s fields of ECDSA_SIG
 \param  sig  pointer to ECDSA_SIG structure
 \param  r    pointer to BIGNUM for r (may be NULL)
 \param  s    pointer to BIGNUM for s (may be NULL)
```

<a id="sym-1861660"></a>

## ECDSA_do_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1191 · prototype

```
ECDSA_SIG * ECDSA_do_sign(const unsigned char * dgst,int dgst_len,EC_KEY * eckey)
```

Комментарий исходника

```
Computes the ECDSA signature of the given hash value using
 the supplied private key and returns the created signature.
 \param  dgst      pointer to the hash value
 \param  dgst_len  length of the hash value
 \param  eckey     EC_KEY object containing a private EC key
 \return pointer to a ECDSA_SIG structure or NULL if an error occurred
```

<a id="sym-1861661"></a>

## ECDSA_do_sign_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1204 · prototype

```
ECDSA_SIG * ECDSA_do_sign_ex(const unsigned char * dgst,int dgstlen,const BIGNUM * kinv,const BIGNUM * rp,EC_KEY * eckey)
```

Комментарий исходника

```
Computes ECDSA signature of a given hash value using the supplied
 private key (note: sig must point to ECDSA_size(eckey) bytes of memory).
 \param  dgst     pointer to the hash value to sign
 \param  dgstlen  length of the hash value
 \param  kinv     BIGNUM with a pre-computed inverse k (optional)
 \param  rp       BIGNUM with a pre-computed rp value (optional),
                  see ECDSA_sign_setup
 \param  eckey    EC_KEY object containing a private EC key
 \return pointer to a ECDSA_SIG structure or NULL if an error occurred
```

<a id="sym-1861662"></a>

## ECDSA_do_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1217 · prototype

```
int ECDSA_do_verify(const unsigned char * dgst,int dgst_len,const ECDSA_SIG * sig,EC_KEY * eckey)
```

Комментарий исходника

```
Verifies that the supplied signature is a valid ECDSA
 signature of the supplied hash value using the supplied public key.
 \param  dgst      pointer to the hash value
 \param  dgst_len  length of the hash value
 \param  sig       ECDSA_SIG structure
 \param  eckey     EC_KEY object containing a public EC key
 \return 1 if the signature is valid, 0 if the signature is invalid
         and -1 on error
```

<a id="sym-1861663"></a>

## ECDSA_sign_setup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1227 · prototype

```
int ECDSA_sign_setup(EC_KEY * eckey,BN_CTX * ctx,BIGNUM ** kinv,BIGNUM ** rp)
```

Комментарий исходника

```
Precompute parts of the signing operation
 \param  eckey  EC_KEY object containing a private EC key
 \param  ctx    BN_CTX object (optional)
 \param  kinv   BIGNUM pointer for the inverse of k
 \param  rp     BIGNUM pointer for x coordinate of k * generator
 \return 1 on success and 0 otherwise
```

<a id="sym-1861664"></a>

## ECDSA_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1239 · prototype

```
int ECDSA_sign(int type,const unsigned char * dgst,int dgstlen,unsigned char * sig,unsigned int * siglen,EC_KEY * eckey)
```

Комментарий исходника

```
Computes ECDSA signature of a given hash value using the supplied
 private key (note: sig must point to ECDSA_size(eckey) bytes of memory).
 \param  type     this parameter is ignored
 \param  dgst     pointer to the hash value to sign
 \param  dgstlen  length of the hash value
 \param  sig      memory for the DER encoded created signature
 \param  siglen   pointer to the length of the returned signature
 \param  eckey    EC_KEY object containing a private EC key
 \return 1 on success and 0 otherwise
```

<a id="sym-1861665"></a>

## ECDSA_sign_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1255 · prototype

```
int ECDSA_sign_ex(int type,const unsigned char * dgst,int dgstlen,unsigned char * sig,unsigned int * siglen,const BIGNUM * kinv,const BIGNUM * rp,EC_KEY * eckey)
```

Комментарий исходника

```
Computes ECDSA signature of a given hash value using the supplied
 private key (note: sig must point to ECDSA_size(eckey) bytes of memory).
 \param  type     this parameter is ignored
 \param  dgst     pointer to the hash value to sign
 \param  dgstlen  length of the hash value
 \param  sig      buffer to hold the DER encoded signature
 \param  siglen   pointer to the length of the returned signature
 \param  kinv     BIGNUM with a pre-computed inverse k (optional)
 \param  rp       BIGNUM with a pre-computed rp value (optional),
                  see ECDSA_sign_setup
 \param  eckey    EC_KEY object containing a private EC key
 \return 1 on success and 0 otherwise
```

<a id="sym-1861666"></a>

## ECDSA_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1270 · prototype

```
int ECDSA_verify(int type,const unsigned char * dgst,int dgstlen,const unsigned char * sig,int siglen,EC_KEY * eckey)
```

Комментарий исходника

```
Verifies that the given signature is valid ECDSA signature
 of the supplied hash value using the specified public key.
 \param  type     this parameter is ignored
 \param  dgst     pointer to the hash value
 \param  dgstlen  length of the hash value
 \param  sig      pointer to the DER encoded signature
 \param  siglen   length of the DER encoded signature
 \param  eckey    EC_KEY object containing a public EC key
 \return 1 if the signature is valid, 0 if the signature is invalid
         and -1 on error
```

<a id="sym-1861667"></a>

## ECDSA_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1277 · prototype

```
int ECDSA_size(const EC_KEY * eckey)
```

Комментарий исходника

```
Returns the maximum length of the DER encoded signature
 \param  eckey  EC_KEY object
 \return numbers of bytes required for the DER encoded signature
```

<a id="sym-1861668"></a>

## EC_KEY_METHOD_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1283 · prototype

```
EC_KEY_METHOD * EC_KEY_METHOD_new(const EC_KEY_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861669"></a>

## EC_KEY_METHOD_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1284 · prototype

```
void EC_KEY_METHOD_free(EC_KEY_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861670"></a>

## EC_KEY_METHOD_set_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1285 · prototype

```
void EC_KEY_METHOD_set_init(EC_KEY_METHOD * meth,int (* init)(EC_KEY * key),void (* finish)(EC_KEY * key),int (* copy)(EC_KEY * dest,const EC_KEY * src),int (* set_group)(EC_KEY * key,const EC_GROUP * grp),int (* set_private)(EC_KEY * key,const BIGNUM * priv_key),int (* set_public)(EC_KEY * key,const EC_POINT * pub_key))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861671"></a>

## EC_KEY_METHOD_set_keygen

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1295 · prototype

```
void EC_KEY_METHOD_set_keygen(EC_KEY_METHOD * meth,int (* keygen)(EC_KEY * key))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861672"></a>

## EC_KEY_METHOD_set_compute_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1298 · prototype

```
void EC_KEY_METHOD_set_compute_key(EC_KEY_METHOD * meth,int (* ckey)(unsigned char ** psec,size_t * pseclen,const EC_POINT * pub_key,const EC_KEY * ecdh))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861673"></a>

## EC_KEY_METHOD_set_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1304 · prototype

```
void EC_KEY_METHOD_set_sign(EC_KEY_METHOD * meth,int (* sign)(int type,const unsigned char * dgst,int dlen,unsigned char * sig,unsigned int * siglen,const BIGNUM * kinv,const BIGNUM * r,EC_KEY * eckey),int (* sign_setup)(EC_KEY * eckey,BN_CTX * ctx_in,BIGNUM ** kinvp,BIGNUM ** rp),ECDSA_SIG * (* sign_sig)(const unsigned char * dgst,int dgst_len,const BIGNUM * in_kinv,const BIGNUM * in_r,EC_KEY * eckey))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861674"></a>

## EC_KEY_METHOD_set_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1318 · prototype

```
void EC_KEY_METHOD_set_verify(EC_KEY_METHOD * meth,int (* verify)(int type,const unsigned char * dgst,int dgst_len,const unsigned char * sigbuf,int sig_len,EC_KEY * eckey),int (* verify_sig)(const unsigned char * dgst,int dgst_len,const ECDSA_SIG * sig,EC_KEY * eckey))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861675"></a>

## EC_KEY_METHOD_get_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1328 · prototype

```
void EC_KEY_METHOD_get_init(const EC_KEY_METHOD * meth,int (** pinit)(EC_KEY * key),void (** pfinish)(EC_KEY * key),int (** pcopy)(EC_KEY * dest,const EC_KEY * src),int (** pset_group)(EC_KEY * key,const EC_GROUP * grp),int (** pset_private)(EC_KEY * key,const BIGNUM * priv_key),int (** pset_public)(EC_KEY * key,const EC_POINT * pub_key))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861676"></a>

## EC_KEY_METHOD_get_keygen

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1339 · prototype

```
void EC_KEY_METHOD_get_keygen(const EC_KEY_METHOD * meth,int (** pkeygen)(EC_KEY * key))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861677"></a>

## EC_KEY_METHOD_get_compute_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1342 · prototype

```
void EC_KEY_METHOD_get_compute_key(const EC_KEY_METHOD * meth,int (** pck)(unsigned char ** psec,size_t * pseclen,const EC_POINT * pub_key,const EC_KEY * ecdh))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861678"></a>

## EC_KEY_METHOD_get_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1348 · prototype

```
void EC_KEY_METHOD_get_sign(const EC_KEY_METHOD * meth,int (** psign)(int type,const unsigned char * dgst,int dlen,unsigned char * sig,unsigned int * siglen,const BIGNUM * kinv,const BIGNUM * r,EC_KEY * eckey),int (** psign_setup)(EC_KEY * eckey,BN_CTX * ctx_in,BIGNUM ** kinvp,BIGNUM ** rp),ECDSA_SIG * (** psign_sig)(const unsigned char * dgst,int dgst_len,const BIGNUM * in_kinv,const BIGNUM * in_r,EC_KEY * eckey))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861679"></a>

## EC_KEY_METHOD_get_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ec.h, строка 1362 · prototype

```
void EC_KEY_METHOD_get_verify(const EC_KEY_METHOD * meth,int (** pverify)(int type,const unsigned char * dgst,int dgst_len,const unsigned char * sigbuf,int sig_len,EC_KEY * eckey),int (** pverify_sig)(const unsigned char * dgst,int dgst_len,const ECDSA_SIG * sig,EC_KEY * eckey))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861680"></a>

## ERR_load_EC_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/ecerr.h, строка 25 · prototype

```
int ERR_load_EC_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861681"></a>

## ENGINE_get_first

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 311 · prototype

```
ENGINE * ENGINE_get_first(void)
```

Комментарий исходника

```
Get the first/last "ENGINE" type available.
```

<a id="sym-1861682"></a>

## ENGINE_get_last

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 312 · prototype

```
ENGINE * ENGINE_get_last(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861683"></a>

## ENGINE_get_next

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 314 · prototype

```
ENGINE * ENGINE_get_next(ENGINE * e)
```

Комментарий исходника

```
Iterate to the next/previous "ENGINE" type (NULL = end of the list).
```

<a id="sym-1861684"></a>

## ENGINE_get_prev

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 315 · prototype

```
ENGINE * ENGINE_get_prev(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861685"></a>

## ENGINE_add

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 317 · prototype

```
int ENGINE_add(ENGINE * e)
```

Комментарий исходника

```
Add another "ENGINE" type into the array.
```

<a id="sym-1861686"></a>

## ENGINE_remove

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 319 · prototype

```
int ENGINE_remove(ENGINE * e)
```

Комментарий исходника

```
Remove an existing "ENGINE" type from the array.
```

<a id="sym-1861687"></a>

## ENGINE_by_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 321 · prototype

```
ENGINE * ENGINE_by_id(const char * id)
```

Комментарий исходника

```
Retrieve an engine from the list by its unique "id" value.
```

<a id="sym-1861688"></a>

## ENGINE_load_builtin_engines

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 341 · prototype

```
void ENGINE_load_builtin_engines(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861689"></a>

## ENGINE_get_table_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 347 · prototype

```
unsigned int ENGINE_get_table_flags(void)
```

Комментарий исходника

```
Get and set global flags (ENGINE_TABLE_FLAG_***) for the implementation
"registry" handling.
```

<a id="sym-1861690"></a>

## ENGINE_set_table_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 348 · prototype

```
void ENGINE_set_table_flags(unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861691"></a>

## ENGINE_register_RSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 358 · prototype

```
int ENGINE_register_RSA(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861692"></a>

## ENGINE_unregister_RSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 359 · prototype

```
void ENGINE_unregister_RSA(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861693"></a>

## ENGINE_register_all_RSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 360 · prototype

```
void ENGINE_register_all_RSA(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861694"></a>

## ENGINE_register_DSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 362 · prototype

```
int ENGINE_register_DSA(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861695"></a>

## ENGINE_unregister_DSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 363 · prototype

```
void ENGINE_unregister_DSA(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861696"></a>

## ENGINE_register_all_DSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 364 · prototype

```
void ENGINE_register_all_DSA(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861697"></a>

## ENGINE_register_EC

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 366 · prototype

```
int ENGINE_register_EC(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861698"></a>

## ENGINE_unregister_EC

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 367 · prototype

```
void ENGINE_unregister_EC(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861699"></a>

## ENGINE_register_all_EC

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 368 · prototype

```
void ENGINE_register_all_EC(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861700"></a>

## ENGINE_register_DH

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 370 · prototype

```
int ENGINE_register_DH(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861701"></a>

## ENGINE_unregister_DH

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 371 · prototype

```
void ENGINE_unregister_DH(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861702"></a>

## ENGINE_register_all_DH

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 372 · prototype

```
void ENGINE_register_all_DH(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861703"></a>

## ENGINE_register_RAND

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 374 · prototype

```
int ENGINE_register_RAND(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861704"></a>

## ENGINE_unregister_RAND

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 375 · prototype

```
void ENGINE_unregister_RAND(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861705"></a>

## ENGINE_register_all_RAND

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 376 · prototype

```
void ENGINE_register_all_RAND(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861706"></a>

## ENGINE_register_ciphers

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 378 · prototype

```
int ENGINE_register_ciphers(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861707"></a>

## ENGINE_unregister_ciphers

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 379 · prototype

```
void ENGINE_unregister_ciphers(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861708"></a>

## ENGINE_register_all_ciphers

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 380 · prototype

```
void ENGINE_register_all_ciphers(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861709"></a>

## ENGINE_register_digests

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 382 · prototype

```
int ENGINE_register_digests(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861710"></a>

## ENGINE_unregister_digests

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 383 · prototype

```
void ENGINE_unregister_digests(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861711"></a>

## ENGINE_register_all_digests

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 384 · prototype

```
void ENGINE_register_all_digests(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861712"></a>

## ENGINE_register_pkey_meths

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 386 · prototype

```
int ENGINE_register_pkey_meths(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861713"></a>

## ENGINE_unregister_pkey_meths

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 387 · prototype

```
void ENGINE_unregister_pkey_meths(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861714"></a>

## ENGINE_register_all_pkey_meths

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 388 · prototype

```
void ENGINE_register_all_pkey_meths(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861715"></a>

## ENGINE_register_pkey_asn1_meths

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 390 · prototype

```
int ENGINE_register_pkey_asn1_meths(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861716"></a>

## ENGINE_unregister_pkey_asn1_meths

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 391 · prototype

```
void ENGINE_unregister_pkey_asn1_meths(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861717"></a>

## ENGINE_register_all_pkey_asn1_meths

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 392 · prototype

```
void ENGINE_register_all_pkey_asn1_meths(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861718"></a>

## ENGINE_register_complete

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 400 · prototype

```
int ENGINE_register_complete(ENGINE * e)
```

Комментарий исходника

```
These functions register all support from the above categories. Note, use
of these functions can result in static linkage of code your application
may not need. If you only need a subset of functionality, consider using
more selective initialisation.
```

<a id="sym-1861719"></a>

## ENGINE_register_all_complete

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 401 · prototype

```
int ENGINE_register_all_complete(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861720"></a>

## ENGINE_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 413 · prototype

```
int ENGINE_ctrl(ENGINE * e,int cmd,long i,void * p,void (* f)(void))
```

Комментарий исходника

```
Send parameterised control commands to the engine. The possibilities to
send down an integer, a pointer to data or a function pointer are
provided. Any of the parameters may or may not be NULL, depending on the
command number. In actuality, this function only requires a structural
(rather than functional) reference to an engine, but many control commands
may require the engine be functional. The caller should be aware of trying
commands that require an operational ENGINE, and only use functional
references in such situations.
```

<a id="sym-1861721"></a>

## ENGINE_cmd_is_executable

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 421 · prototype

```
int ENGINE_cmd_is_executable(ENGINE * e,int cmd)
```

Комментарий исходника

```
This function tests if an ENGINE-specific command is usable as a
"setting". Eg. in an application's config file that gets processed through
ENGINE_ctrl_cmd_string(). If this returns zero, it is not available to
ENGINE_ctrl_cmd_string(), only ENGINE_ctrl().
```

<a id="sym-1861722"></a>

## ENGINE_ctrl_cmd

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 429 · prototype

```
int ENGINE_ctrl_cmd(ENGINE * e,const char * cmd_name,long i,void * p,void (* f)(void),int cmd_optional)
```

Комментарий исходника

```
This function works like ENGINE_ctrl() with the exception of taking a
command name instead of a command number, and can handle optional
commands. See the comment on ENGINE_ctrl_cmd_string() for an explanation
on how to use the cmd_name and cmd_optional.
```

<a id="sym-1861723"></a>

## ENGINE_ctrl_cmd_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 454 · prototype

```
int ENGINE_ctrl_cmd_string(ENGINE * e,const char * cmd_name,const char * arg,int cmd_optional)
```

Комментарий исходника

```
This function passes a command-name and argument to an ENGINE. The
cmd_name is converted to a command number and the control command is
called using 'arg' as an argument (unless the ENGINE doesn't support such
a command, in which case no control command is called). The command is
checked for input flags, and if necessary the argument will be converted
to a numeric value. If cmd_optional is non-zero, then if the ENGINE
doesn't support the given cmd_name the return value will be success
anyway. This function is intended for applications to use so that users
(or config files) can supply engine-specific config data to the ENGINE at
run-time to control behaviour of specific engines. As such, it shouldn't
be used for calling ENGINE_ctrl() functions that return data, deal with
binary data, or that are otherwise supposed to be used directly through
ENGINE_ctrl() in application code. Any "return" data from an ENGINE_ctrl()
operation in this function will be lost - the return value is interpreted
as failure if the return value is zero, success otherwise, and this
function returns a boolean value as a result. In other words, vendors of
'ENGINE'-enabled devices should write ENGINE implementations with
parameterisations that work in this scheme, so that compliant ENGINE-based
applications can work consistently with the same configuration for the
same ENGINE-enabled devices, across applications.
```

<a id="sym-1861724"></a>

## ENGINE_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 465 · prototype

```
ENGINE * ENGINE_new(void)
```

Комментарий исходника

```
These functions are useful for manufacturing new ENGINE structures. They
don't address reference counting at all - one uses them to populate an
ENGINE structure with personalised implementations of things prior to
using it directly or adding it to the builtin ENGINE list in OpenSSL.
These are also here so that the ENGINE structure doesn't have to be
exposed and break binary compatibility!
```

<a id="sym-1861725"></a>

## ENGINE_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 466 · prototype

```
int ENGINE_free(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861726"></a>

## ENGINE_up_ref

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 467 · prototype

```
int ENGINE_up_ref(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861727"></a>

## ENGINE_set_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 468 · prototype

```
int ENGINE_set_id(ENGINE * e,const char * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861728"></a>

## ENGINE_set_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 469 · prototype

```
int ENGINE_set_name(ENGINE * e,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861729"></a>

## ENGINE_set_RSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 470 · prototype

```
int ENGINE_set_RSA(ENGINE * e,const RSA_METHOD * rsa_meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861730"></a>

## ENGINE_set_DSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 471 · prototype

```
int ENGINE_set_DSA(ENGINE * e,const DSA_METHOD * dsa_meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861731"></a>

## ENGINE_set_EC

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 472 · prototype

```
int ENGINE_set_EC(ENGINE * e,const EC_KEY_METHOD * ecdsa_meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861732"></a>

## ENGINE_set_DH

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 473 · prototype

```
int ENGINE_set_DH(ENGINE * e,const DH_METHOD * dh_meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861733"></a>

## ENGINE_set_RAND

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 474 · prototype

```
int ENGINE_set_RAND(ENGINE * e,const RAND_METHOD * rand_meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861734"></a>

## ENGINE_set_destroy_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 475 · prototype

```
int ENGINE_set_destroy_function(ENGINE * e,ENGINE_GEN_INT_FUNC_PTR destroy_f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861735"></a>

## ENGINE_set_init_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 476 · prototype

```
int ENGINE_set_init_function(ENGINE * e,ENGINE_GEN_INT_FUNC_PTR init_f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861736"></a>

## ENGINE_set_finish_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 477 · prototype

```
int ENGINE_set_finish_function(ENGINE * e,ENGINE_GEN_INT_FUNC_PTR finish_f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861737"></a>

## ENGINE_set_ctrl_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 478 · prototype

```
int ENGINE_set_ctrl_function(ENGINE * e,ENGINE_CTRL_FUNC_PTR ctrl_f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861738"></a>

## ENGINE_set_load_privkey_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 479 · prototype

```
int ENGINE_set_load_privkey_function(ENGINE * e,ENGINE_LOAD_KEY_PTR loadpriv_f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861739"></a>

## ENGINE_set_load_pubkey_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 481 · prototype

```
int ENGINE_set_load_pubkey_function(ENGINE * e,ENGINE_LOAD_KEY_PTR loadpub_f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861740"></a>

## ENGINE_set_load_ssl_client_cert_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 482 · prototype

```
int ENGINE_set_load_ssl_client_cert_function(ENGINE * e,ENGINE_SSL_CLIENT_CERT_PTR loadssl_f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861741"></a>

## ENGINE_set_ciphers

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 485 · prototype

```
int ENGINE_set_ciphers(ENGINE * e,ENGINE_CIPHERS_PTR f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861742"></a>

## ENGINE_set_digests

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 486 · prototype

```
int ENGINE_set_digests(ENGINE * e,ENGINE_DIGESTS_PTR f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861743"></a>

## ENGINE_set_pkey_meths

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 487 · prototype

```
int ENGINE_set_pkey_meths(ENGINE * e,ENGINE_PKEY_METHS_PTR f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861744"></a>

## ENGINE_set_pkey_asn1_meths

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 488 · prototype

```
int ENGINE_set_pkey_asn1_meths(ENGINE * e,ENGINE_PKEY_ASN1_METHS_PTR f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861745"></a>

## ENGINE_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 489 · prototype

```
int ENGINE_set_flags(ENGINE * e,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861746"></a>

## ENGINE_set_cmd_defns

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 490 · prototype

```
int ENGINE_set_cmd_defns(ENGINE * e,const ENGINE_CMD_DEFN * defns)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861747"></a>

## ENGINE_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 494 · prototype

```
int ENGINE_set_ex_data(ENGINE * e,int idx,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861748"></a>

## ENGINE_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 495 · prototype

```
void * ENGINE_get_ex_data(const ENGINE * e,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861749"></a>

## ENGINE_get_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 511 · prototype

```
const char * ENGINE_get_id(const ENGINE * e)
```

Комментарий исходника

```
These return values from within the ENGINE structure. These can be useful
with functional references as well as structural references - it depends
which you obtained. Using the result for functional purposes if you only
obtained a structural reference may be problematic!
```

<a id="sym-1861750"></a>

## ENGINE_get_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 512 · prototype

```
const char * ENGINE_get_name(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861751"></a>

## ENGINE_get_RSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 513 · prototype

```
const RSA_METHOD * ENGINE_get_RSA(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861752"></a>

## ENGINE_get_DSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 514 · prototype

```
const DSA_METHOD * ENGINE_get_DSA(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861753"></a>

## ENGINE_get_EC

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 515 · prototype

```
const EC_KEY_METHOD * ENGINE_get_EC(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861754"></a>

## ENGINE_get_DH

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 516 · prototype

```
const DH_METHOD * ENGINE_get_DH(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861755"></a>

## ENGINE_get_RAND

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 517 · prototype

```
const RAND_METHOD * ENGINE_get_RAND(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861756"></a>

## ENGINE_get_destroy_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 518 · prototype

```
ENGINE_GEN_INT_FUNC_PTR ENGINE_get_destroy_function(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861757"></a>

## ENGINE_get_init_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 519 · prototype

```
ENGINE_GEN_INT_FUNC_PTR ENGINE_get_init_function(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861758"></a>

## ENGINE_get_finish_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 520 · prototype

```
ENGINE_GEN_INT_FUNC_PTR ENGINE_get_finish_function(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861759"></a>

## ENGINE_get_ctrl_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 521 · prototype

```
ENGINE_CTRL_FUNC_PTR ENGINE_get_ctrl_function(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861760"></a>

## ENGINE_get_load_privkey_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 522 · prototype

```
ENGINE_LOAD_KEY_PTR ENGINE_get_load_privkey_function(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861761"></a>

## ENGINE_get_load_pubkey_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 523 · prototype

```
ENGINE_LOAD_KEY_PTR ENGINE_get_load_pubkey_function(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861762"></a>

## ENGINE_get_ssl_client_cert_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 524 · prototype

```
ENGINE_SSL_CLIENT_CERT_PTR ENGINE_get_ssl_client_cert_function(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861763"></a>

## ENGINE_get_ciphers

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 526 · prototype

```
ENGINE_CIPHERS_PTR ENGINE_get_ciphers(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861764"></a>

## ENGINE_get_digests

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 527 · prototype

```
ENGINE_DIGESTS_PTR ENGINE_get_digests(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861765"></a>

## ENGINE_get_pkey_meths

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 528 · prototype

```
ENGINE_PKEY_METHS_PTR ENGINE_get_pkey_meths(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861766"></a>

## ENGINE_get_pkey_asn1_meths

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 529 · prototype

```
ENGINE_PKEY_ASN1_METHS_PTR ENGINE_get_pkey_asn1_meths(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861767"></a>

## ENGINE_get_cipher

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 530 · prototype

```
const EVP_CIPHER * ENGINE_get_cipher(ENGINE * e,int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861768"></a>

## ENGINE_get_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 531 · prototype

```
const EVP_MD * ENGINE_get_digest(ENGINE * e,int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861769"></a>

## ENGINE_get_pkey_meth

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 532 · prototype

```
const EVP_PKEY_METHOD * ENGINE_get_pkey_meth(ENGINE * e,int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861770"></a>

## ENGINE_get_pkey_asn1_meth

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 533 · prototype

```
const EVP_PKEY_ASN1_METHOD * ENGINE_get_pkey_asn1_meth(ENGINE * e,int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861771"></a>

## ENGINE_get_pkey_asn1_meth_str

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 534 · prototype

```
const EVP_PKEY_ASN1_METHOD * ENGINE_get_pkey_asn1_meth_str(ENGINE * e,const char * str,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861772"></a>

## ENGINE_pkey_asn1_find_str

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 537 · prototype

```
const EVP_PKEY_ASN1_METHOD * ENGINE_pkey_asn1_find_str(ENGINE ** pe,const char * str,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861773"></a>

## ENGINE_get_cmd_defns

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 540 · prototype

```
const ENGINE_CMD_DEFN * ENGINE_get_cmd_defns(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861774"></a>

## ENGINE_get_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 541 · prototype

```
int ENGINE_get_flags(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861775"></a>

## ENGINE_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 561 · prototype

```
int ENGINE_init(ENGINE * e)
```

Комментарий исходника

```
Initialise a engine type for use (or up its reference count if it's
already in use). This will fail if the engine is not currently operational
and cannot initialise.
```

<a id="sym-1861776"></a>

## ENGINE_finish

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 567 · prototype

```
int ENGINE_finish(ENGINE * e)
```

Комментарий исходника

```
Free a functional reference to a engine type. This does not require a
corresponding call to ENGINE_free as it also releases a structural
reference.
```

<a id="sym-1861777"></a>

## ENGINE_load_private_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 574 · prototype

```
EVP_PKEY * ENGINE_load_private_key(ENGINE * e,const char * key_id,UI_METHOD * ui_method,void * callback_data)
```

Комментарий исходника

```
The following functions handle keys that are stored in some secondary
location, handled by the engine.  The storage may be on a card or
whatever.
```

<a id="sym-1861778"></a>

## ENGINE_load_public_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 576 · prototype

```
EVP_PKEY * ENGINE_load_public_key(ENGINE * e,const char * key_id,UI_METHOD * ui_method,void * callback_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861779"></a>

## ENGINE_load_ssl_client_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 578 · prototype

```
int ENGINE_load_ssl_client_cert(ENGINE * e,SSL * s,STACK_OF (X509_NAME)* ca_dn,X509 ** pcert,EVP_PKEY ** ppkey,STACK_OF (X509)** pother,UI_METHOD * ui_method,void * callback_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861780"></a>

## ENGINE_get_default_RSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 589 · prototype

```
ENGINE * ENGINE_get_default_RSA(void)
```

Комментарий исходника

```
This returns a pointer for the current ENGINE structure that is (by
default) performing any RSA operations. The value returned is an
incremented reference, so it should be free'd (ENGINE_finish) before it is
discarded.
```

<a id="sym-1861781"></a>

## ENGINE_get_default_DSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 591 · prototype

```
ENGINE * ENGINE_get_default_DSA(void)
```

Комментарий исходника

```
Same for the other "methods"
```

<a id="sym-1861782"></a>

## ENGINE_get_default_EC

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 592 · prototype

```
ENGINE * ENGINE_get_default_EC(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861783"></a>

## ENGINE_get_default_DH

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 593 · prototype

```
ENGINE * ENGINE_get_default_DH(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861784"></a>

## ENGINE_get_default_RAND

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 594 · prototype

```
ENGINE * ENGINE_get_default_RAND(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861785"></a>

## ENGINE_get_cipher_engine

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 599 · prototype

```
ENGINE * ENGINE_get_cipher_engine(int nid)
```

Комментарий исходника

```
These functions can be used to get a functional reference to perform
ciphering or digesting corresponding to "nid".
```

<a id="sym-1861786"></a>

## ENGINE_get_digest_engine

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 600 · prototype

```
ENGINE * ENGINE_get_digest_engine(int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861787"></a>

## ENGINE_get_pkey_meth_engine

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 601 · prototype

```
ENGINE * ENGINE_get_pkey_meth_engine(int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861788"></a>

## ENGINE_get_pkey_asn1_meth_engine

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 602 · prototype

```
ENGINE * ENGINE_get_pkey_asn1_meth_engine(int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861789"></a>

## ENGINE_set_default_RSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 610 · prototype

```
int ENGINE_set_default_RSA(ENGINE * e)
```

Комментарий исходника

```
This sets a new default ENGINE structure for performing RSA operations. If
the result is non-zero (success) then the ENGINE structure will have had
its reference count up'd so the caller should still free their own
reference 'e'.
```

<a id="sym-1861790"></a>

## ENGINE_set_default_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 611 · prototype

```
int ENGINE_set_default_string(ENGINE * e,const char * def_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861791"></a>

## ENGINE_set_default_DSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 613 · prototype

```
int ENGINE_set_default_DSA(ENGINE * e)
```

Комментарий исходника

```
Same for the other "methods"
```

<a id="sym-1861792"></a>

## ENGINE_set_default_EC

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 614 · prototype

```
int ENGINE_set_default_EC(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861793"></a>

## ENGINE_set_default_DH

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 615 · prototype

```
int ENGINE_set_default_DH(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861794"></a>

## ENGINE_set_default_RAND

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 616 · prototype

```
int ENGINE_set_default_RAND(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861795"></a>

## ENGINE_set_default_ciphers

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 617 · prototype

```
int ENGINE_set_default_ciphers(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861796"></a>

## ENGINE_set_default_digests

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 618 · prototype

```
int ENGINE_set_default_digests(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861797"></a>

## ENGINE_set_default_pkey_meths

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 619 · prototype

```
int ENGINE_set_default_pkey_meths(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861798"></a>

## ENGINE_set_default_pkey_asn1_meths

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 620 · prototype

```
int ENGINE_set_default_pkey_asn1_meths(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861799"></a>

## ENGINE_set_default

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 629 · prototype

```
int ENGINE_set_default(ENGINE * e,unsigned int flags)
```

Комментарий исходника

```
The combination "set" - the flags are bitwise "OR"d from the
ENGINE_METHOD_*** defines above. As with the "ENGINE_register_complete()"
function, this function can result in unnecessary static linkage. If your
application requires only specific functionality, consider using more
selective functions.
```

<a id="sym-1861800"></a>

## ENGINE_add_conf_module

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 631 · prototype

```
void ENGINE_add_conf_module(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861801"></a>

## ENGINE_get_static_state

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engine.h, строка 741 · prototype

```
void * ENGINE_get_static_state(void)
```

Комментарий исходника

```
If the loading application (or library) and the loaded ENGINE library
share the same static data (eg. they're both dynamically linked to the
same libcrypto.so) we need a way to avoid trying to set system callbacks -
this would fail, and for the same reason that it's unnecessary to try. If
the loaded ENGINE has (or gets from through the loader) its own copy of
the libcrypto static data, we will need to set the callbacks. The easiest
way to detect this is to have a function that returns a pointer to some
static data and let the loading application and loaded ENGINE compare
their respective values.
```

<a id="sym-1861802"></a>

## ERR_load_ENGINE_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/engineerr.h, строка 25 · prototype

```
int ERR_load_ENGINE_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861803"></a>

## DEFINE_LHASH_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 218 · prototype

```
DEFINE_LHASH_OF(ERR_STRING_DATA)
```

[Одноимённые определения макроса](macros.md#macro-421)

<a id="sym-1861804"></a>

## ERR_put_error

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 220 · prototype

```
void ERR_put_error(int lib,int func,int reason,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861805"></a>

## ERR_set_error_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 221 · prototype

```
void ERR_set_error_data(char * data,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861806"></a>

## ERR_get_error

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 223 · prototype

```
unsigned long ERR_get_error(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861807"></a>

## ERR_get_error_line

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 224 · prototype

```
unsigned long ERR_get_error_line(const char ** file,int * line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861808"></a>

## ERR_get_error_line_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 225 · prototype

```
unsigned long ERR_get_error_line_data(const char ** file,int * line,const char ** data,int * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861809"></a>

## ERR_peek_error

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 227 · prototype

```
unsigned long ERR_peek_error(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861810"></a>

## ERR_peek_error_line

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 228 · prototype

```
unsigned long ERR_peek_error_line(const char ** file,int * line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861811"></a>

## ERR_peek_error_line_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 229 · prototype

```
unsigned long ERR_peek_error_line_data(const char ** file,int * line,const char ** data,int * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861812"></a>

## ERR_peek_last_error

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 231 · prototype

```
unsigned long ERR_peek_last_error(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861813"></a>

## ERR_peek_last_error_line

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 232 · prototype

```
unsigned long ERR_peek_last_error_line(const char ** file,int * line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861814"></a>

## ERR_peek_last_error_line_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 233 · prototype

```
unsigned long ERR_peek_last_error_line_data(const char ** file,int * line,const char ** data,int * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861815"></a>

## ERR_clear_error

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 235 · prototype

```
void ERR_clear_error(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861816"></a>

## ERR_error_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 236 · prototype

```
char * ERR_error_string(unsigned long e,char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861817"></a>

## ERR_error_string_n

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 237 · prototype

```
void ERR_error_string_n(unsigned long e,char * buf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861818"></a>

## ERR_lib_error_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 238 · prototype

```
const char * ERR_lib_error_string(unsigned long e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861819"></a>

## ERR_func_error_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 239 · prototype

```
const char * ERR_func_error_string(unsigned long e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861820"></a>

## ERR_reason_error_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 240 · prototype

```
const char * ERR_reason_error_string(unsigned long e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861821"></a>

## ERR_print_errors_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 241 · prototype

```
void ERR_print_errors_cb(int (* cb)(const char * str,size_t len,void * u),void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861822"></a>

## ERR_print_errors_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 244 · prototype

```
void ERR_print_errors_fp(FILE * fp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861823"></a>

## ERR_print_errors

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 246 · prototype

```
void ERR_print_errors(BIO * bp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861824"></a>

## ERR_add_error_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 247 · prototype

```
void ERR_add_error_data(int num,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861825"></a>

## ERR_add_error_vdata

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 248 · prototype

```
void ERR_add_error_vdata(int num,va_list args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861826"></a>

## ERR_load_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 249 · prototype

```
int ERR_load_strings(int lib,ERR_STRING_DATA * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861827"></a>

## ERR_load_strings_const

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 250 · prototype

```
int ERR_load_strings_const(const ERR_STRING_DATA * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861828"></a>

## ERR_unload_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 251 · prototype

```
int ERR_unload_strings(int lib,ERR_STRING_DATA * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861829"></a>

## ERR_load_ERR_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 252 · prototype

```
int ERR_load_ERR_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861830"></a>

## DEPRECATEDIN_1_0_0

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 261 · prototype

```
void ERR_remove_thread_state (void *) DEPRECATEDIN_1_0_0(void ERR_remove_state (unsigned long pid))
```

[Одноимённые определения макроса](macros.md#macro-460)

<a id="sym-1861831"></a>

## ERR_get_next_error_library

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 264 · prototype

```
int ERR_get_next_error_library(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861832"></a>

## ERR_set_mark

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 266 · prototype

```
int ERR_set_mark(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861833"></a>

## ERR_pop_to_mark

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 267 · prototype

```
int ERR_pop_to_mark(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861834"></a>

## ERR_clear_last_mark

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/err.h, строка 268 · prototype

```
int ERR_clear_last_mark(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861835"></a>

## EVP_MD_meth_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 76 · prototype

```
EVP_MD * EVP_MD_meth_new(int md_type,int pkey_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861836"></a>

## EVP_MD_meth_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 77 · prototype

```
EVP_MD * EVP_MD_meth_dup(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861837"></a>

## EVP_MD_meth_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 78 · prototype

```
void EVP_MD_meth_free(EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861838"></a>

## EVP_MD_meth_set_input_blocksize

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 80 · prototype

```
int EVP_MD_meth_set_input_blocksize(EVP_MD * md,int blocksize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861839"></a>

## EVP_MD_meth_set_result_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 81 · prototype

```
int EVP_MD_meth_set_result_size(EVP_MD * md,int resultsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861840"></a>

## EVP_MD_meth_set_app_datasize

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 82 · prototype

```
int EVP_MD_meth_set_app_datasize(EVP_MD * md,int datasize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861841"></a>

## EVP_MD_meth_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 83 · prototype

```
int EVP_MD_meth_set_flags(EVP_MD * md,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861842"></a>

## EVP_MD_meth_set_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 84 · prototype

```
int EVP_MD_meth_set_init(EVP_MD * md,int (* init)(EVP_MD_CTX * ctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861843"></a>

## EVP_MD_meth_set_update

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 85 · prototype

```
int EVP_MD_meth_set_update(EVP_MD * md,int (* update)(EVP_MD_CTX * ctx,const void * data,size_t count))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861844"></a>

## EVP_MD_meth_set_final

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 88 · prototype

```
int EVP_MD_meth_set_final(EVP_MD * md,int (* final)(EVP_MD_CTX * ctx,unsigned char * md))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861845"></a>

## EVP_MD_meth_set_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 90 · prototype

```
int EVP_MD_meth_set_copy(EVP_MD * md,int (* copy)(EVP_MD_CTX * to,const EVP_MD_CTX * from))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861846"></a>

## EVP_MD_meth_set_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 92 · prototype

```
int EVP_MD_meth_set_cleanup(EVP_MD * md,int (* cleanup)(EVP_MD_CTX * ctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861847"></a>

## EVP_MD_meth_set_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 93 · prototype

```
int EVP_MD_meth_set_ctrl(EVP_MD * md,int (* ctrl)(EVP_MD_CTX * ctx,int cmd,int p1,void * p2))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861848"></a>

## EVP_MD_meth_get_input_blocksize

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 96 · prototype

```
int EVP_MD_meth_get_input_blocksize(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861849"></a>

## EVP_MD_meth_get_result_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 97 · prototype

```
int EVP_MD_meth_get_result_size(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861850"></a>

## EVP_MD_meth_get_app_datasize

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 98 · prototype

```
int EVP_MD_meth_get_app_datasize(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861851"></a>

## EVP_MD_meth_get_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 99 · prototype

```
unsigned long EVP_MD_meth_get_flags(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861852"></a>

## EVP_MD_meth_get_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 100 · prototype

```
int (*)(EVP_MD_CTX * ctx) EVP_MD_meth_get_init(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861853"></a>

## EVP_MD_meth_get_update

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 101 · prototype

```
int (*)(EVP_MD_CTX * ctx,const void * data,size_t count) EVP_MD_meth_get_update(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861854"></a>

## EVP_MD_meth_get_final

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 104 · prototype

```
int (*)(EVP_MD_CTX * ctx,unsigned char * md) EVP_MD_meth_get_final(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861855"></a>

## EVP_MD_meth_get_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 106 · prototype

```
int (*)(EVP_MD_CTX * to,const EVP_MD_CTX * from) EVP_MD_meth_get_copy(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861856"></a>

## EVP_MD_meth_get_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 108 · prototype

```
int (*)(EVP_MD_CTX * ctx) EVP_MD_meth_get_cleanup(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861857"></a>

## EVP_MD_meth_get_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 109 · prototype

```
int (*)(EVP_MD_CTX * ctx,int cmd,int p1,void * p2) EVP_MD_meth_get_ctrl(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861858"></a>

## EVP_CIPHER_meth_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 185 · prototype

```
EVP_CIPHER * EVP_CIPHER_meth_new(int cipher_type,int block_size,int key_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861859"></a>

## EVP_CIPHER_meth_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 186 · prototype

```
EVP_CIPHER * EVP_CIPHER_meth_dup(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861860"></a>

## EVP_CIPHER_meth_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 187 · prototype

```
void EVP_CIPHER_meth_free(EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861861"></a>

## EVP_CIPHER_meth_set_iv_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 189 · prototype

```
int EVP_CIPHER_meth_set_iv_length(EVP_CIPHER * cipher,int iv_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861862"></a>

## EVP_CIPHER_meth_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 190 · prototype

```
int EVP_CIPHER_meth_set_flags(EVP_CIPHER * cipher,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861863"></a>

## EVP_CIPHER_meth_set_impl_ctx_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 191 · prototype

```
int EVP_CIPHER_meth_set_impl_ctx_size(EVP_CIPHER * cipher,int ctx_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861864"></a>

## EVP_CIPHER_meth_set_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 192 · prototype

```
int EVP_CIPHER_meth_set_init(EVP_CIPHER * cipher,int (* init)(EVP_CIPHER_CTX * ctx,const unsigned char * key,const unsigned char * iv,int enc))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861865"></a>

## EVP_CIPHER_meth_set_do_cipher

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 197 · prototype

```
int EVP_CIPHER_meth_set_do_cipher(EVP_CIPHER * cipher,int (* do_cipher)(EVP_CIPHER_CTX * ctx,unsigned char * out,const unsigned char * in,size_t inl))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861866"></a>

## EVP_CIPHER_meth_set_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 202 · prototype

```
int EVP_CIPHER_meth_set_cleanup(EVP_CIPHER * cipher,int (* cleanup)(EVP_CIPHER_CTX *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861867"></a>

## EVP_CIPHER_meth_set_set_asn1_params

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 204 · prototype

```
int EVP_CIPHER_meth_set_set_asn1_params(EVP_CIPHER * cipher,int (* set_asn1_parameters)(EVP_CIPHER_CTX *,ASN1_TYPE *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861868"></a>

## EVP_CIPHER_meth_set_get_asn1_params

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 207 · prototype

```
int EVP_CIPHER_meth_set_get_asn1_params(EVP_CIPHER * cipher,int (* get_asn1_parameters)(EVP_CIPHER_CTX *,ASN1_TYPE *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861869"></a>

## EVP_CIPHER_meth_set_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 210 · prototype

```
int EVP_CIPHER_meth_set_ctrl(EVP_CIPHER * cipher,int (* ctrl)(EVP_CIPHER_CTX *,int type,int arg,void * ptr))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861870"></a>

## EVP_CIPHER_meth_get_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 214 · prototype

```
int (*)(EVP_CIPHER_CTX * ctx,const unsigned char * key,const unsigned char * iv,int enc) EVP_CIPHER_meth_get_init(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861871"></a>

## EVP_CIPHER_meth_get_do_cipher

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 218 · prototype

```
int (*)(EVP_CIPHER_CTX * ctx,unsigned char * out,const unsigned char * in,size_t inl) EVP_CIPHER_meth_get_do_cipher(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861872"></a>

## EVP_CIPHER_meth_get_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 222 · prototype

```
int (*)(EVP_CIPHER_CTX *) EVP_CIPHER_meth_get_cleanup(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861873"></a>

## EVP_CIPHER_meth_get_set_asn1_params

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 223 · prototype

```
int (*)(EVP_CIPHER_CTX *,ASN1_TYPE *) EVP_CIPHER_meth_get_set_asn1_params(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861874"></a>

## EVP_CIPHER_meth_get_get_asn1_params

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 225 · prototype

```
int (*)(EVP_CIPHER_CTX *,ASN1_TYPE *) EVP_CIPHER_meth_get_get_asn1_params(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861875"></a>

## EVP_CIPHER_meth_get_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 227 · prototype

```
int (*)(EVP_CIPHER_CTX *,int type,int arg,void * ptr) EVP_CIPHER_meth_get_ctrl(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861876"></a>

## EVP_MD_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 443 · prototype

```
int EVP_MD_type(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861877"></a>

## EVP_MD_pkey_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 446 · prototype

```
int EVP_MD_pkey_type(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861878"></a>

## EVP_MD_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 447 · prototype

```
int EVP_MD_size(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861879"></a>

## EVP_MD_block_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 448 · prototype

```
int EVP_MD_block_size(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861880"></a>

## EVP_MD_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 449 · prototype

```
unsigned long EVP_MD_flags(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861881"></a>

## EVP_MD_CTX_md

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 451 · prototype

```
const EVP_MD * EVP_MD_CTX_md(const EVP_MD_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861882"></a>

## EVP_MD_CTX_update_fn

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 452 · prototype

```
int (*)(EVP_MD_CTX * ctx,const void * data,size_t count) EVP_MD_CTX_update_fn(EVP_MD_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861883"></a>

## EVP_MD_CTX_set_update_fn

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 454 · prototype

```
void EVP_MD_CTX_set_update_fn(EVP_MD_CTX * ctx,int (* update)(EVP_MD_CTX * ctx,const void * data,size_t count))
```

Реализация для этой записи пока не установлена.

<a id="sym-1861884"></a>

## EVP_MD_CTX_pkey_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 460 · prototype

```
EVP_PKEY_CTX * EVP_MD_CTX_pkey_ctx(const EVP_MD_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861885"></a>

## EVP_MD_CTX_set_pkey_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 461 · prototype

```
void EVP_MD_CTX_set_pkey_ctx(EVP_MD_CTX * ctx,EVP_PKEY_CTX * pctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861886"></a>

## EVP_MD_CTX_md_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 462 · prototype

```
void * EVP_MD_CTX_md_data(const EVP_MD_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861887"></a>

## EVP_CIPHER_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 464 · prototype

```
int EVP_CIPHER_nid(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861888"></a>

## EVP_CIPHER_block_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 466 · prototype

```
int EVP_CIPHER_block_size(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861889"></a>

## EVP_CIPHER_impl_ctx_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 467 · prototype

```
int EVP_CIPHER_impl_ctx_size(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861890"></a>

## EVP_CIPHER_key_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 468 · prototype

```
int EVP_CIPHER_key_length(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861891"></a>

## EVP_CIPHER_iv_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 469 · prototype

```
int EVP_CIPHER_iv_length(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861892"></a>

## EVP_CIPHER_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 470 · prototype

```
unsigned long EVP_CIPHER_flags(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861893"></a>

## EVP_CIPHER_CTX_cipher

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 473 · prototype

```
const EVP_CIPHER * EVP_CIPHER_CTX_cipher(const EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861894"></a>

## EVP_CIPHER_CTX_encrypting

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 474 · prototype

```
int EVP_CIPHER_CTX_encrypting(const EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861895"></a>

## EVP_CIPHER_CTX_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 475 · prototype

```
int EVP_CIPHER_CTX_nid(const EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861896"></a>

## EVP_CIPHER_CTX_block_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 476 · prototype

```
int EVP_CIPHER_CTX_block_size(const EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861897"></a>

## EVP_CIPHER_CTX_key_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 477 · prototype

```
int EVP_CIPHER_CTX_key_length(const EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861898"></a>

## EVP_CIPHER_CTX_iv_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 478 · prototype

```
int EVP_CIPHER_CTX_iv_length(const EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861899"></a>

## EVP_CIPHER_CTX_iv

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 479 · prototype

```
const unsigned char * EVP_CIPHER_CTX_iv(const EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861900"></a>

## EVP_CIPHER_CTX_original_iv

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 480 · prototype

```
const unsigned char * EVP_CIPHER_CTX_original_iv(const EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861901"></a>

## EVP_CIPHER_CTX_iv_noconst

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 481 · prototype

```
unsigned char * EVP_CIPHER_CTX_iv_noconst(EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861902"></a>

## EVP_CIPHER_CTX_buf_noconst

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 482 · prototype

```
unsigned char * EVP_CIPHER_CTX_buf_noconst(EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861903"></a>

## EVP_CIPHER_CTX_num

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 483 · prototype

```
int EVP_CIPHER_CTX_num(const EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861904"></a>

## EVP_CIPHER_CTX_set_num

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 484 · prototype

```
void EVP_CIPHER_CTX_set_num(EVP_CIPHER_CTX * ctx,int num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861905"></a>

## EVP_CIPHER_CTX_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 485 · prototype

```
int EVP_CIPHER_CTX_copy(EVP_CIPHER_CTX * out,const EVP_CIPHER_CTX * in)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861906"></a>

## EVP_CIPHER_CTX_get_app_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 486 · prototype

```
void * EVP_CIPHER_CTX_get_app_data(const EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861907"></a>

## EVP_CIPHER_CTX_set_app_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 487 · prototype

```
void EVP_CIPHER_CTX_set_app_data(EVP_CIPHER_CTX * ctx,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861908"></a>

## EVP_CIPHER_CTX_get_cipher_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 488 · prototype

```
void * EVP_CIPHER_CTX_get_cipher_data(const EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861909"></a>

## EVP_CIPHER_CTX_set_cipher_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 489 · prototype

```
void * EVP_CIPHER_CTX_set_cipher_data(EVP_CIPHER_CTX * ctx,void * cipher_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861910"></a>

## BIO_set_md

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 511 · prototype

```
void BIO_set_md(BIO *,const EVP_MD * md)
```

[Одноимённые определения макроса](macros.md#macro-44)

<a id="sym-1861911"></a>

## EVP_Cipher

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 524 · prototype

```
int EVP_Cipher(EVP_CIPHER_CTX * c,unsigned char * out,const unsigned char * in,unsigned int inl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861912"></a>

## EVP_MD_CTX_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 537 · prototype

```
int EVP_MD_CTX_ctrl(EVP_MD_CTX * ctx,int cmd,int p1,void * p2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861913"></a>

## EVP_MD_CTX_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 538 · prototype

```
EVP_MD_CTX * EVP_MD_CTX_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861914"></a>

## EVP_MD_CTX_reset

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 539 · prototype

```
int EVP_MD_CTX_reset(EVP_MD_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861915"></a>

## EVP_MD_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 540 · prototype

```
void EVP_MD_CTX_free(EVP_MD_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861916"></a>

## EVP_MD_CTX_copy_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 544 · prototype

```
__owur int EVP_MD_CTX_copy_ex(EVP_MD_CTX * out,const EVP_MD_CTX * in)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861917"></a>

## EVP_MD_CTX_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 545 · prototype

```
void EVP_MD_CTX_set_flags(EVP_MD_CTX * ctx,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861918"></a>

## EVP_MD_CTX_clear_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 546 · prototype

```
void EVP_MD_CTX_clear_flags(EVP_MD_CTX * ctx,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861919"></a>

## EVP_MD_CTX_test_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 547 · prototype

```
int EVP_MD_CTX_test_flags(const EVP_MD_CTX * ctx,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861920"></a>

## EVP_DigestInit_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 548 · prototype

```
__owur int EVP_DigestInit_ex(EVP_MD_CTX * ctx,const EVP_MD * type,ENGINE * impl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861921"></a>

## EVP_DigestUpdate

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 550 · prototype

```
__owur int EVP_DigestUpdate(EVP_MD_CTX * ctx,const void * d,size_t cnt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861922"></a>

## EVP_DigestFinal_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 552 · prototype

```
__owur int EVP_DigestFinal_ex(EVP_MD_CTX * ctx,unsigned char * md,unsigned int * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861923"></a>

## EVP_Digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 554 · prototype

```
__owur int EVP_Digest(const void * data,size_t count,unsigned char * md,unsigned int * size,const EVP_MD * type,ENGINE * impl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861924"></a>

## EVP_MD_CTX_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 558 · prototype

```
__owur int EVP_MD_CTX_copy(EVP_MD_CTX * out,const EVP_MD_CTX * in)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861925"></a>

## EVP_DigestInit

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 559 · prototype

```
__owur int EVP_DigestInit(EVP_MD_CTX * ctx,const EVP_MD * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861926"></a>

## EVP_DigestFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 560 · prototype

```
__owur int EVP_DigestFinal(EVP_MD_CTX * ctx,unsigned char * md,unsigned int * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861927"></a>

## EVP_DigestFinalXOF

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 562 · prototype

```
__owur int EVP_DigestFinalXOF(EVP_MD_CTX * ctx,unsigned char * md,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861928"></a>

## EVP_read_pw_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 565 · prototype

```
int EVP_read_pw_string(char * buf,int length,const char * prompt,int verify)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861929"></a>

## EVP_read_pw_string_min

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 566 · prototype

```
int EVP_read_pw_string_min(char * buf,int minlen,int maxlen,const char * prompt,int verify)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861930"></a>

## EVP_set_pw_prompt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 568 · prototype

```
void EVP_set_pw_prompt(const char * prompt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861931"></a>

## EVP_get_pw_prompt

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 569 · prototype

```
char * EVP_get_pw_prompt(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861932"></a>

## EVP_BytesToKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 571 · prototype

```
__owur int EVP_BytesToKey(const EVP_CIPHER * type,const EVP_MD * md,const unsigned char * salt,const unsigned char * data,int datal,int count,unsigned char * key,unsigned char * iv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861933"></a>

## EVP_CIPHER_CTX_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 576 · prototype

```
void EVP_CIPHER_CTX_set_flags(EVP_CIPHER_CTX * ctx,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861934"></a>

## EVP_CIPHER_CTX_clear_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 577 · prototype

```
void EVP_CIPHER_CTX_clear_flags(EVP_CIPHER_CTX * ctx,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861935"></a>

## EVP_CIPHER_CTX_test_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 578 · prototype

```
int EVP_CIPHER_CTX_test_flags(const EVP_CIPHER_CTX * ctx,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861936"></a>

## EVP_EncryptInit

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 580 · prototype

```
__owur int EVP_EncryptInit(EVP_CIPHER_CTX * ctx,const EVP_CIPHER * cipher,const unsigned char * key,const unsigned char * iv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861937"></a>

## EVP_EncryptInit_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 582 · prototype

```
int EVP_EncryptInit_ex(EVP_CIPHER_CTX * ctx,const EVP_CIPHER * cipher,ENGINE * impl,const unsigned char * key,const unsigned char * iv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861938"></a>

## EVP_EncryptUpdate

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 586 · prototype

```
int EVP_EncryptUpdate(EVP_CIPHER_CTX * ctx,unsigned char * out,int * outl,const unsigned char * in,int inl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861939"></a>

## EVP_EncryptFinal_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 588 · prototype

```
int EVP_EncryptFinal_ex(EVP_CIPHER_CTX * ctx,unsigned char * out,int * outl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861940"></a>

## EVP_EncryptFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 590 · prototype

```
int EVP_EncryptFinal(EVP_CIPHER_CTX * ctx,unsigned char * out,int * outl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861941"></a>

## EVP_DecryptInit

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 593 · prototype

```
__owur int EVP_DecryptInit(EVP_CIPHER_CTX * ctx,const EVP_CIPHER * cipher,const unsigned char * key,const unsigned char * iv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861942"></a>

## EVP_DecryptInit_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 595 · prototype

```
int EVP_DecryptInit_ex(EVP_CIPHER_CTX * ctx,const EVP_CIPHER * cipher,ENGINE * impl,const unsigned char * key,const unsigned char * iv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861943"></a>

## EVP_DecryptUpdate

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 599 · prototype

```
int EVP_DecryptUpdate(EVP_CIPHER_CTX * ctx,unsigned char * out,int * outl,const unsigned char * in,int inl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861944"></a>

## EVP_DecryptFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 601 · prototype

```
__owur int EVP_DecryptFinal(EVP_CIPHER_CTX * ctx,unsigned char * outm,int * outl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861945"></a>

## EVP_DecryptFinal_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 603 · prototype

```
int EVP_DecryptFinal_ex(EVP_CIPHER_CTX * ctx,unsigned char * outm,int * outl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861946"></a>

## EVP_CipherInit

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 606 · prototype

```
__owur int EVP_CipherInit(EVP_CIPHER_CTX * ctx,const EVP_CIPHER * cipher,const unsigned char * key,const unsigned char * iv,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861947"></a>

## EVP_CipherInit_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 609 · prototype

```
int EVP_CipherInit_ex(EVP_CIPHER_CTX * ctx,const EVP_CIPHER * cipher,ENGINE * impl,const unsigned char * key,const unsigned char * iv,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861948"></a>

## EVP_CipherUpdate

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 613 · prototype

```
__owur int EVP_CipherUpdate(EVP_CIPHER_CTX * ctx,unsigned char * out,int * outl,const unsigned char * in,int inl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861949"></a>

## EVP_CipherFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 615 · prototype

```
__owur int EVP_CipherFinal(EVP_CIPHER_CTX * ctx,unsigned char * outm,int * outl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861950"></a>

## EVP_CipherFinal_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 617 · prototype

```
__owur int EVP_CipherFinal_ex(EVP_CIPHER_CTX * ctx,unsigned char * outm,int * outl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861951"></a>

## EVP_SignFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 620 · prototype

```
__owur int EVP_SignFinal(EVP_MD_CTX * ctx,unsigned char * md,unsigned int * s,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861952"></a>

## EVP_DigestSign

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 623 · prototype

```
__owur int EVP_DigestSign(EVP_MD_CTX * ctx,unsigned char * sigret,size_t * siglen,const unsigned char * tbs,size_t tbslen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861953"></a>

## EVP_VerifyFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 627 · prototype

```
__owur int EVP_VerifyFinal(EVP_MD_CTX * ctx,const unsigned char * sigbuf,unsigned int siglen,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861954"></a>

## EVP_DigestVerify

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 630 · prototype

```
__owur int EVP_DigestVerify(EVP_MD_CTX * ctx,const unsigned char * sigret,size_t siglen,const unsigned char * tbs,size_t tbslen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861955"></a>

## EVP_DigestSignInit

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 634 · prototype

```
int EVP_DigestSignInit(EVP_MD_CTX * ctx,EVP_PKEY_CTX ** pctx,const EVP_MD * type,ENGINE * e,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861956"></a>

## EVP_DigestSignFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 637 · prototype

```
__owur int EVP_DigestSignFinal(EVP_MD_CTX * ctx,unsigned char * sigret,size_t * siglen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861957"></a>

## EVP_DigestVerifyInit

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 640 · prototype

```
__owur int EVP_DigestVerifyInit(EVP_MD_CTX * ctx,EVP_PKEY_CTX ** pctx,const EVP_MD * type,ENGINE * e,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861958"></a>

## EVP_DigestVerifyFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 643 · prototype

```
__owur int EVP_DigestVerifyFinal(EVP_MD_CTX * ctx,const unsigned char * sig,size_t siglen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861959"></a>

## EVP_OpenInit

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 647 · prototype

```
__owur int EVP_OpenInit(EVP_CIPHER_CTX * ctx,const EVP_CIPHER * type,const unsigned char * ek,int ekl,const unsigned char * iv,EVP_PKEY * priv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861960"></a>

## EVP_OpenFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 650 · prototype

```
__owur int EVP_OpenFinal(EVP_CIPHER_CTX * ctx,unsigned char * out,int * outl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861961"></a>

## EVP_SealInit

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 652 · prototype

```
__owur int EVP_SealInit(EVP_CIPHER_CTX * ctx,const EVP_CIPHER * type,unsigned char ** ek,int * ekl,unsigned char * iv,EVP_PKEY ** pubk,int npubk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861962"></a>

## EVP_SealFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 655 · prototype

```
__owur int EVP_SealFinal(EVP_CIPHER_CTX * ctx,unsigned char * out,int * outl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861963"></a>

## EVP_ENCODE_CTX_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 658 · prototype

```
EVP_ENCODE_CTX * EVP_ENCODE_CTX_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861964"></a>

## EVP_ENCODE_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 659 · prototype

```
void EVP_ENCODE_CTX_free(EVP_ENCODE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861965"></a>

## EVP_ENCODE_CTX_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 660 · prototype

```
int EVP_ENCODE_CTX_copy(EVP_ENCODE_CTX * dctx,EVP_ENCODE_CTX * sctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861966"></a>

## EVP_ENCODE_CTX_num

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 661 · prototype

```
int EVP_ENCODE_CTX_num(EVP_ENCODE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861967"></a>

## EVP_EncodeInit

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 662 · prototype

```
void EVP_EncodeInit(EVP_ENCODE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861968"></a>

## EVP_EncodeUpdate

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 663 · prototype

```
int EVP_EncodeUpdate(EVP_ENCODE_CTX * ctx,unsigned char * out,int * outl,const unsigned char * in,int inl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861969"></a>

## EVP_EncodeFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 665 · prototype

```
void EVP_EncodeFinal(EVP_ENCODE_CTX * ctx,unsigned char * out,int * outl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861970"></a>

## EVP_EncodeBlock

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 666 · prototype

```
int EVP_EncodeBlock(unsigned char * t,const unsigned char * f,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861971"></a>

## EVP_DecodeInit

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 668 · prototype

```
void EVP_DecodeInit(EVP_ENCODE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861972"></a>

## EVP_DecodeUpdate

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 669 · prototype

```
int EVP_DecodeUpdate(EVP_ENCODE_CTX * ctx,unsigned char * out,int * outl,const unsigned char * in,int inl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861973"></a>

## EVP_DecodeFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 671 · prototype

```
int EVP_DecodeFinal(EVP_ENCODE_CTX * ctx,unsigned char * out,int * outl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861974"></a>

## EVP_DecodeBlock

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 673 · prototype

```
int EVP_DecodeBlock(unsigned char * t,const unsigned char * f,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861975"></a>

## EVP_CIPHER_CTX_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 679 · prototype

```
EVP_CIPHER_CTX * EVP_CIPHER_CTX_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861976"></a>

## EVP_CIPHER_CTX_reset

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 680 · prototype

```
int EVP_CIPHER_CTX_reset(EVP_CIPHER_CTX * c)
```

[Одноимённые определения макроса](macros.md#macro-527)

<a id="sym-1861977"></a>

## EVP_CIPHER_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 681 · prototype

```
void EVP_CIPHER_CTX_free(EVP_CIPHER_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861978"></a>

## EVP_CIPHER_CTX_set_key_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 682 · prototype

```
int EVP_CIPHER_CTX_set_key_length(EVP_CIPHER_CTX * x,int keylen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861979"></a>

## EVP_CIPHER_CTX_set_padding

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 683 · prototype

```
int EVP_CIPHER_CTX_set_padding(EVP_CIPHER_CTX * c,int pad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861980"></a>

## EVP_CIPHER_CTX_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 684 · prototype

```
int EVP_CIPHER_CTX_ctrl(EVP_CIPHER_CTX * ctx,int type,int arg,void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861981"></a>

## EVP_CIPHER_CTX_rand_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 685 · prototype

```
int EVP_CIPHER_CTX_rand_key(EVP_CIPHER_CTX * ctx,unsigned char * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861982"></a>

## BIO_f_md

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 687 · prototype

```
const BIO_METHOD * BIO_f_md(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861983"></a>

## BIO_f_base64

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 688 · prototype

```
const BIO_METHOD * BIO_f_base64(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861984"></a>

## BIO_f_cipher

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 689 · prototype

```
const BIO_METHOD * BIO_f_cipher(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861985"></a>

## BIO_f_reliable

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 690 · prototype

```
const BIO_METHOD * BIO_f_reliable(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861986"></a>

## BIO_set_cipher

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 691 · prototype

```
__owur int BIO_set_cipher(BIO * b,const EVP_CIPHER * c,const unsigned char * k,const unsigned char * i,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861987"></a>

## EVP_md_null

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 694 · prototype

```
const EVP_MD * EVP_md_null(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861988"></a>

## EVP_md2

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 696 · prototype

```
const EVP_MD * EVP_md2(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861989"></a>

## EVP_md4

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 699 · prototype

```
const EVP_MD * EVP_md4(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861990"></a>

## EVP_md5

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 702 · prototype

```
const EVP_MD * EVP_md5(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861991"></a>

## EVP_md5_sha1

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 703 · prototype

```
const EVP_MD * EVP_md5_sha1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861992"></a>

## EVP_blake2b512

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 706 · prototype

```
const EVP_MD * EVP_blake2b512(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861993"></a>

## EVP_blake2s256

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 707 · prototype

```
const EVP_MD * EVP_blake2s256(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861994"></a>

## EVP_sha1

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 709 · prototype

```
const EVP_MD * EVP_sha1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861995"></a>

## EVP_sha224

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 710 · prototype

```
const EVP_MD * EVP_sha224(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861996"></a>

## EVP_sha256

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 711 · prototype

```
const EVP_MD * EVP_sha256(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861997"></a>

## EVP_sha384

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 712 · prototype

```
const EVP_MD * EVP_sha384(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861998"></a>

## EVP_sha512

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 713 · prototype

```
const EVP_MD * EVP_sha512(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1861999"></a>

## EVP_sha512_224

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 714 · prototype

```
const EVP_MD * EVP_sha512_224(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1862000"></a>

## EVP_sha512_256

Source/ThirdParty/OpenSSL/1.1.1t/include/Win64/VS2015/openssl/evp.h, строка 715 · prototype

```
const EVP_MD * EVP_sha512_256(void)
```

Реализация для этой записи пока не установлена.

