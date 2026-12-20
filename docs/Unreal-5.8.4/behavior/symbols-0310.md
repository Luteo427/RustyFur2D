# Записи 309001–310000

[По модулям](README.md) · [Предыдущий том](symbols-0309.md) · [Следующий том](symbols-0311.md)

<a id="sym-309001"></a>

## FCryptoKeyGeneratorOpenSSL::GenerateEd25519

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 229 · function

```
TOptional<FCryptoKeyPair> FCryptoKeyGeneratorOpenSSL::GenerateEd25519() const
```

AST с фрагментами · строки 229–282

```
231 Объявляет — TOptional<FCryptoKeyPair> Result;
233 Объявляет — const FScopedEvpPKeyContext Context(EVP_PKEY_ED25519);
234 Если (!Context.Get())
236   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Error, "CryptoKeyGeneratorOpenSSL::GenerateEd25519. Unable to allocates public key algorithm context")
237   Возвращает Result
240 Объявляет — int ErrCode = EVP_PKEY_keygen_init(Context.Get());
241 Если (ErrCode != 1)
243   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Error, "CryptoKeyGeneratorOpenSSL::GenerateEd25519. Unable to initialize a public key algorithm context. ErrCode=[%d]", ErrCode)
244   Возвращает Result
247 Объявляет — EVP_PKEY* PvtKey = nullptr;
248 Операция — ON_SCOPE_EXIT { if (PvtKey != nullptr) { EVP_PKEY_free(PvtKey); } }
255 Записывает в ErrCode значение EVP_PKEY_keygen(Context.Get(), &PvtKey)
256 Если (ErrCode != 1)
258   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Error, "CryptoKeyGeneratorOpenSSL::GenerateEd25519. Unable to generate keys. ErrCode=[%d]", ErrCode)
259   Возвращает Result
262 Объявляет — FCryptoKeyPair KeyPair;
263 Вызывает KeyPair.PrivateKey.SetNumZeroed(32)
264 Объявляет — size_t PrivateKeyLen = KeyPair.PrivateKey.Num();
265 Записывает в ErrCode значение EVP_PKEY_get_raw_private_key(PvtKey, KeyPair.PrivateKey.GetData(), &PrivateKeyLen)
266 Если (ErrCode != 1)
268   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Error, "CryptoKeyGeneratorOpenSSL::GenerateEd25519. Unable to get private key. ErrCode=[%d] PrivateKeyLen=[%llu]", ErrCode, static_cast<uint64_t>(PrivateKeyLen))
269   Возвращает Result
272 Вызывает KeyPair.PublicKey.SetNumZeroed(32)
273 Объявляет — size_t PublicKeyLen = KeyPair.PublicKey.Num();
274 Записывает в ErrCode значение EVP_PKEY_get_raw_public_key(PvtKey, KeyPair.PublicKey.GetData(), &PublicKeyLen)
275 Если (ErrCode != 1)
277   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Error, "CryptoKeyGeneratorOpenSSL::GenerateEd25519. Unable to get public key. ErrCode=[%d] PublicKeyLen=[%llu]", ErrCode, static_cast<uint64_t>(PublicKeyLen))
278   Возвращает Result
281 Возвращает Result.Emplace(MoveTemp(KeyPair))
```

<a id="sym-309002"></a>

## FEncryptionContextOpenSSL::Encrypt_AES_256_ECB

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 284 · function

```
TArray<uint8> FEncryptionContextOpenSSL::Encrypt_AES_256_ECB(const TArrayView<const uint8> Plaintext,const TArrayView<const uint8> Key,EPlatformCryptoResult & OutResult)
```

AST · строки 284–316

```
286 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("OpenSSL AES256 ECB Encrypt"), STAT_OpenSSL_AES256_ECB_Encrypt, STATGROUP_PlatformCrypto)
288 Записывает в OutResult значение EPlatformCryptoResult::Failure
290 Объявляет — TUniquePtr<IPlatformCryptoEncryptor> Encryptor = CreateEncryptor_AES_256_ECB(Key);
291 Если (!Encryptor.IsValid())
293   Возвращает TArray<uint8>()
296 Объявляет — TArray<uint8> Ciphertext;
297 Вызывает Ciphertext.AddUninitialized(Encryptor->GetUpdateBufferSizeBytes(Plaintext) + Encryptor->GetFinalizeBufferSizeBytes())
299 Объявляет — int32 UpdateBytesWritten = 0;
300 Если (Encryptor->Update(Plaintext, Ciphertext, UpdateBytesWritten) != EPlatformCryptoResult::Success)
302   Возвращает TArray<uint8>()
305 Объявляет — int32 FinalizeBytesWritten = 0;
306 Если (Encryptor->Finalize(TArrayView<uint8>(Ciphertext.GetData() + UpdateBytesWritten, Ciphertext.Num() - UpdateBytesWritten), FinalizeBytesWritten) != EPlatformCryptoResult::Success)
308   Возвращает TArray<uint8>()
312 Вызывает Ciphertext.SetNum(UpdateBytesWritten + FinalizeBytesWritten)
314 Записывает в OutResult значение EPlatformCryptoResult::Success
315 Возвращает Ciphertext
```

<a id="sym-309003"></a>

## FEncryptionContextOpenSSL::Encrypt_AES_256_CBC

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 318 · function

```
TArray<uint8> FEncryptionContextOpenSSL::Encrypt_AES_256_CBC(const TArrayView<const uint8> Plaintext,const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector,EPlatformCryptoResult & OutResult)
```

AST · строки 318–350

```
320 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("OpenSSL AES256 CBC Encrypt"), STAT_OpenSSL_AES256_CBC_Encrypt, STATGROUP_PlatformCrypto)
322 Записывает в OutResult значение EPlatformCryptoResult::Failure
324 Объявляет — TUniquePtr<IPlatformCryptoEncryptor> Encryptor = CreateEncryptor_AES_256_CBC(Key, InitializationVector);
325 Если (!Encryptor.IsValid())
327   Возвращает TArray<uint8>()
330 Объявляет — TArray<uint8> Ciphertext;
331 Вызывает Ciphertext.AddUninitialized(Encryptor->GetUpdateBufferSizeBytes(Plaintext) + Encryptor->GetFinalizeBufferSizeBytes())
333 Объявляет — int32 UpdateBytesWritten = 0;
334 Если (Encryptor->Update(Plaintext, Ciphertext, UpdateBytesWritten) != EPlatformCryptoResult::Success)
336   Возвращает TArray<uint8>()
339 Объявляет — int32 FinalizeBytesWritten = 0;
340 Если (Encryptor->Finalize(TArrayView<uint8>(Ciphertext.GetData() + UpdateBytesWritten, Ciphertext.Num() - UpdateBytesWritten), FinalizeBytesWritten) != EPlatformCryptoResult::Success)
342   Возвращает TArray<uint8>()
346 Вызывает Ciphertext.SetNum(UpdateBytesWritten + FinalizeBytesWritten)
348 Записывает в OutResult значение EPlatformCryptoResult::Success
349 Возвращает Ciphertext
```

<a id="sym-309004"></a>

## FEncryptionContextOpenSSL::Encrypt_AES_256_GCM

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 352 · function

```
TArray<uint8> FEncryptionContextOpenSSL::Encrypt_AES_256_GCM(const TArrayView<const uint8> Plaintext,const TArrayView<const uint8> Key,const TArrayView<const uint8> Nonce,TArray<uint8> & OutAuthTag,EPlatformCryptoResult & OutResult)
```

AST · строки 352–396

```
354 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("OpenSSL AES256 GCM Encrypt"), STAT_OpenSSL_AES256_GCM_Encrypt, STATGROUP_PlatformCrypto)
356 Вызывает OutAuthTag.Reset()
357 Записывает в OutResult значение EPlatformCryptoResult::Failure
359 Объявляет — TUniquePtr<IPlatformCryptoEncryptor> Encryptor = CreateEncryptor_AES_256_GCM(Key, Nonce);
360 Если (!Encryptor.IsValid())
362   Возвращает TArray<uint8>()
365 Объявляет — TArray<uint8> Ciphertext;
366 Вызывает Ciphertext.AddUninitialized(Encryptor->GetUpdateBufferSizeBytes(Plaintext) + Encryptor->GetFinalizeBufferSizeBytes())
368 Объявляет — int32 UpdateBytesWritten = 0;
369 Если (Encryptor->Update(Plaintext, Ciphertext, UpdateBytesWritten) != EPlatformCryptoResult::Success)
371   Возвращает TArray<uint8>()
374 Объявляет — int32 FinalizeBytesWritten = 0;
375 Если (Encryptor->Finalize(TArrayView<uint8>(Ciphertext.GetData() + UpdateBytesWritten, Ciphertext.Num() - UpdateBytesWritten), FinalizeBytesWritten) != EPlatformCryptoResult::Success)
377   Возвращает TArray<uint8>()
381 Вызывает Ciphertext.SetNum(UpdateBytesWritten + FinalizeBytesWritten)
383 Вызывает OutAuthTag.SetNumUninitialized(Encryptor->GetCipherAuthTagSizeBytes())
384 Объявляет — int32 AuthTagBytesWritten = 0;
385 Если (Encryptor->GenerateAuthTag(OutAuthTag, AuthTagBytesWritten) != EPlatformCryptoResult::Success)
387   Вызывает OutAuthTag.Reset()
388   Возвращает TArray<uint8>()
392 Вызывает OutAuthTag.SetNum(AuthTagBytesWritten)
394 Записывает в OutResult значение EPlatformCryptoResult::Success
395 Возвращает Ciphertext
```

<a id="sym-309005"></a>

## FEncryptionContextOpenSSL::Decrypt_AES_256_ECB

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 398 · function

```
TArray<uint8> FEncryptionContextOpenSSL::Decrypt_AES_256_ECB(const TArrayView<const uint8> Ciphertext,const TArrayView<const uint8> Key,EPlatformCryptoResult & OutResult)
```

AST · строки 398–430

```
400 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("OpenSSL AES256 ECB Decrypt"), STAT_OpenSSL_AES256_ECB_Decrypt, STATGROUP_PlatformCrypto)
402 Записывает в OutResult значение EPlatformCryptoResult::Failure
404 Объявляет — TUniquePtr<IPlatformCryptoDecryptor> Decryptor = CreateDecryptor_AES_256_ECB(Key);
405 Если (!Decryptor.IsValid())
407   Возвращает TArray<uint8>()
410 Объявляет — TArray<uint8> Plaintext;
411 Вызывает Plaintext.AddUninitialized(Decryptor->GetUpdateBufferSizeBytes(Ciphertext) + Decryptor->GetFinalizeBufferSizeBytes())
413 Объявляет — int32 UpdateBytesWritten = 0;
414 Если (Decryptor->Update(Ciphertext, Plaintext, UpdateBytesWritten) != EPlatformCryptoResult::Success)
416   Возвращает TArray<uint8>()
419 Объявляет — int32 FinalizeBytesWritten = 0;
420 Если (Decryptor->Finalize(TArrayView<uint8>(Plaintext.GetData() + UpdateBytesWritten, Plaintext.Num() - UpdateBytesWritten), FinalizeBytesWritten) != EPlatformCryptoResult::Success)
422   Возвращает TArray<uint8>()
426 Вызывает Plaintext.SetNum(UpdateBytesWritten + FinalizeBytesWritten)
428 Записывает в OutResult значение EPlatformCryptoResult::Success
429 Возвращает Plaintext
```

<a id="sym-309006"></a>

## FEncryptionContextOpenSSL::Decrypt_AES_256_CBC

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 432 · function

```
TArray<uint8> FEncryptionContextOpenSSL::Decrypt_AES_256_CBC(const TArrayView<const uint8> Ciphertext,const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector,EPlatformCryptoResult & OutResult)
```

AST · строки 432–464

```
434 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("OpenSSL AES256 CBC Decrypt"), STAT_OpenSSL_AES256_CBC_Decrypt, STATGROUP_PlatformCrypto)
436 Записывает в OutResult значение EPlatformCryptoResult::Failure
438 Объявляет — TUniquePtr<IPlatformCryptoDecryptor> Decryptor = CreateDecryptor_AES_256_CBC(Key, InitializationVector);
439 Если (!Decryptor.IsValid())
441   Возвращает TArray<uint8>()
444 Объявляет — TArray<uint8> Plaintext;
445 Вызывает Plaintext.AddUninitialized(Decryptor->GetUpdateBufferSizeBytes(Ciphertext) + Decryptor->GetFinalizeBufferSizeBytes())
447 Объявляет — int32 UpdateBytesWritten = 0;
448 Если (Decryptor->Update(Ciphertext, Plaintext, UpdateBytesWritten) != EPlatformCryptoResult::Success)
450   Возвращает TArray<uint8>()
453 Объявляет — int32 FinalizeBytesWritten = 0;
454 Если (Decryptor->Finalize(TArrayView<uint8>(Plaintext.GetData() + UpdateBytesWritten, Plaintext.Num() - UpdateBytesWritten), FinalizeBytesWritten) != EPlatformCryptoResult::Success)
456   Возвращает TArray<uint8>()
460 Вызывает Plaintext.SetNum(UpdateBytesWritten + FinalizeBytesWritten)
462 Записывает в OutResult значение EPlatformCryptoResult::Success
463 Возвращает Plaintext
```

<a id="sym-309007"></a>

## FEncryptionContextOpenSSL::Decrypt_AES_256_GCM

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 466 · function

```
TArray<uint8> FEncryptionContextOpenSSL::Decrypt_AES_256_GCM(const TArrayView<const uint8> Ciphertext,const TArrayView<const uint8> Key,const TArrayView<const uint8> Nonce,const TArrayView<const uint8> AuthTag,EPlatformCryptoResult & OutResult)
```

AST · строки 466–498

```
468 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("OpenSSL AES256 GCM Decrypt"), STAT_OpenSSL_AES256_GCM_Decrypt, STATGROUP_PlatformCrypto)
470 Записывает в OutResult значение EPlatformCryptoResult::Failure
472 Объявляет — TUniquePtr<IPlatformCryptoDecryptor> Decryptor = CreateDecryptor_AES_256_GCM(Key, Nonce, AuthTag);
473 Если (!Decryptor.IsValid())
475   Возвращает TArray<uint8>()
478 Объявляет — TArray<uint8> Plaintext;
479 Вызывает Plaintext.AddUninitialized(Decryptor->GetUpdateBufferSizeBytes(Ciphertext) + Decryptor->GetFinalizeBufferSizeBytes())
481 Объявляет — int32 UpdateBytesWritten = 0;
482 Если (Decryptor->Update(Ciphertext, Plaintext, UpdateBytesWritten) != EPlatformCryptoResult::Success)
484   Возвращает TArray<uint8>()
487 Объявляет — int32 FinalizeBytesWritten = 0;
488 Если (Decryptor->Finalize(TArrayView<uint8>(Plaintext.GetData() + UpdateBytesWritten, Plaintext.Num() - UpdateBytesWritten), FinalizeBytesWritten) != EPlatformCryptoResult::Success)
490   Возвращает TArray<uint8>()
494 Вызывает Plaintext.SetNum(UpdateBytesWritten + FinalizeBytesWritten)
496 Записывает в OutResult значение EPlatformCryptoResult::Success
497 Возвращает Plaintext
```

<a id="sym-309008"></a>

## FEncryptionContextOpenSSL::CreateEncryptor_AES_256_ECB

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 500 · function

```
TUniquePtr<IPlatformCryptoEncryptor> FEncryptionContextOpenSSL::CreateEncryptor_AES_256_ECB(const TArrayView<const uint8> Key)
```

Возвращает результат FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::Create с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–503

```
502 Возвращает FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::Create(Key)
```

<a id="sym-309009"></a>

## FEncryptionContextOpenSSL::CreateEncryptor_AES_256_CBC

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 505 · function

```
TUniquePtr<IPlatformCryptoEncryptor> FEncryptionContextOpenSSL::CreateEncryptor_AES_256_CBC(const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector)
```

Возвращает результат FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::Create с аргументами Key, InitializationVector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 505–508

```
507 Возвращает FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::Create(Key, InitializationVector)
```

<a id="sym-309010"></a>

## FEncryptionContextOpenSSL::CreateEncryptor_AES_256_GCM

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 510 · function

```
TUniquePtr<IPlatformCryptoEncryptor> FEncryptionContextOpenSSL::CreateEncryptor_AES_256_GCM(const TArrayView<const uint8> Key,const TArrayView<const uint8> Nonce)
```

Возвращает результат FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::Create с аргументами Key, Nonce. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 510–513

```
512 Возвращает FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::Create(Key, Nonce)
```

<a id="sym-309011"></a>

## FEncryptionContextOpenSSL::CreateDecryptor_AES_256_ECB

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 515 · function

```
TUniquePtr<IPlatformCryptoDecryptor> FEncryptionContextOpenSSL::CreateDecryptor_AES_256_ECB(const TArrayView<const uint8> Key)
```

Возвращает результат FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::Create с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 515–518

```
517 Возвращает FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::Create(Key)
```

<a id="sym-309012"></a>

## FEncryptionContextOpenSSL::CreateDecryptor_AES_256_CBC

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 520 · function

```
TUniquePtr<IPlatformCryptoDecryptor> FEncryptionContextOpenSSL::CreateDecryptor_AES_256_CBC(const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector)
```

Возвращает результат FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::Create с аргументами Key, InitializationVector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 520–523

```
522 Возвращает FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::Create(Key, InitializationVector)
```

<a id="sym-309013"></a>

## FEncryptionContextOpenSSL::CreateDecryptor_AES_256_GCM

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 525 · function

```
TUniquePtr<IPlatformCryptoDecryptor> FEncryptionContextOpenSSL::CreateDecryptor_AES_256_GCM(const TArrayView<const uint8> Key,const TArrayView<const uint8> Nonce,const TArrayView<const uint8> AuthTag)
```

Возвращает результат FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::Create с аргументами Key, Nonce, AuthTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 525–528

```
527 Возвращает FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::Create(Key, Nonce, AuthTag)
```

<a id="sym-309014"></a>

## FEncryptionContextOpenSSL::DigestSign_RS256

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 530 · function

```
bool FEncryptionContextOpenSSL::DigestSign_RS256(const TArrayView<const uint8> Message,TArray<uint8> & Signature,FRSAKeyHandle Key)
```

AST · строки 530–536

```
532 Вызывает Signature.SetNum(GetKeySize_RSA(Key))
534 Объявляет — unsigned int BytesWritten = 0;
535 Возвращает RSA_sign(NID_sha256, Message.GetData(), Message.Num(), Signature.GetData(), &BytesWritten, (RSA*)Key) == 1
```

<a id="sym-309015"></a>

## FEncryptionContextOpenSSL::DigestVerify_PS256

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 538 · function

```
bool FEncryptionContextOpenSSL::DigestVerify_PS256(const TArrayView<const char> Message,const TArrayView<const uint8> Signature,const TArrayView<const uint8> PKCS1Key)
```

AST · строки 538–557

```
540 Объявляет — FScopedEVPMDContext Context;
542 Если (Context.Get() == nullptr)
544   Возвращает false
547 Объявляет — const unsigned char* PKCS1KeyData = PKCS1Key.GetData();
548 Объявляет — RSA* RsaKey = d2i_RSAPublicKey(nullptr, &PKCS1KeyData, PKCS1Key.Num());
549 Объявляет — EVP_PKEY* PKey = EVP_PKEY_new();
550 Вызывает EVP_PKEY_assign_RSA(PKey, RsaKey)
552 Объявляет — EVP_PKEY_CTX* KeyContext = nullptr;
553 Вызывает EVP_DigestVerifyInit(Context.Get(), &KeyContext, EVP_sha256(), nullptr, PKey)
554 Вызывает EVP_PKEY_CTX_set_rsa_padding(KeyContext, RSA_PKCS1_PSS_PADDING)
555 Вызывает EVP_DigestVerifyUpdate(Context.Get(), Message.GetData(), Message.Num())
556 Возвращает EVP_DigestVerifyFinal(Context.Get(), const_cast<uint8*>(Signature.GetData()), Signature.Num()) == 1
```

<a id="sym-309016"></a>

## FEncryptionContextOpenSSL::DigestVerify_RS256

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 559 · function

```
bool FEncryptionContextOpenSSL::DigestVerify_RS256(const TArrayView<const uint8> Message,const TArrayView<const uint8> Signature,FRSAKeyHandle Key)
```

AST · строки 559–571

```
561 Объявляет — const int VerifyResult = RSA_verify(NID_sha256, Message.GetData(), Message.Num(), Signature.GetData(), Signature.Num(), (RSA*)Key);
563 Если (VerifyResult != 1)
565   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Error, "[FEncryptionContextOpenSSL::DigestVerify_RS256] Signature is invalid: (%lu): %ls.", ERR_get_error(), UTF8_TO_TCHAR(ERR_error_string(ERR_get_error(), nullptr)))
570 Возвращает VerifyResult == 1
```

<a id="sym-309017"></a>

## FEncryptionContextOpenSSL::GenerateKey_RSA

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 574 · function

```
bool FEncryptionContextOpenSSL::GenerateKey_RSA(const int32 InNumKeyBits,TArray<uint8> & OutPublicExponent,TArray<uint8> & OutPrivateExponent,TArray<uint8> & OutModulus)
```

AST · строки 574–606

```
576 Если (InNumKeyBits % 8 != 0)
578   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FEncryptionContextOpenSSL::GenerateKey_RSA failed because InNumKeyBits is not divisible by 8.")
579   Возвращает false
582 Объявляет — int32 KeySize = InNumKeyBits;
584 Объявляет — RSA* RSAKey = RSA_new();
585 Объявляет — BIGNUM* E = BN_new();
586 Вызывает BN_set_word(E, RSA_F4)
587 Вызывает RSA_generate_key_ex(RSAKey, KeySize, E, nullptr)
589 Ветка препроцессора — #if USE_LEGACY_OPENSSL
590   Объявляет — const BIGNUM* PublicModulus = RSAKey->n;
591   Объявляет — const BIGNUM* PublicExponent = RSAKey->e;
592   Объявляет — const BIGNUM* PrivateExponent = RSAKey->d;
593   Ветка препроцессора — #else
594     Объявляет — const BIGNUM* PublicModulus = RSA_get0_n(RSAKey);
595     Объявляет — const BIGNUM* PublicExponent = RSA_get0_e(RSAKey);
596     Объявляет — const BIGNUM* PrivateExponent = RSA_get0_d(RSAKey);
599 Вызывает FPlatformCryptoUtilsOpenSSL::BigNumToArray(PublicModulus, OutModulus)
600 Вызывает FPlatformCryptoUtilsOpenSSL::BigNumToArray(PublicExponent, OutPublicExponent)
601 Вызывает FPlatformCryptoUtilsOpenSSL::BigNumToArray(PrivateExponent, OutPrivateExponent)
603 Вызывает RSA_free(RSAKey)
605 Возвращает true
```

<a id="sym-309018"></a>

## FEncryptionContextOpenSSL::CreateKey_RSA

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 608 · function

```
FRSAKeyHandle FEncryptionContextOpenSSL::CreateKey_RSA(const TArrayView<const uint8> PublicExponent,const TArrayView<const uint8> PrivateExponent,const TArrayView<const uint8> Modulus)
```

AST · строки 608–640

```
610 Объявляет — RSA* NewKey = RSA_new();
612 Объявляет — BIGNUM* BN_PublicExponent = PublicExponent.Num() > 0 ? BN_new() : nullptr;
613 Объявляет — BIGNUM* BN_PrivateExponent = PrivateExponent.Num() > 0 ? BN_new() : nullptr;
614 Объявляет — BIGNUM* BN_Modulus = BN_new();
616 Если (PublicExponent.Num())
618   Вызывает FPlatformCryptoUtilsOpenSSL::LoadBinaryIntoBigNum( PublicExponent.GetData(), PublicExponent.Num(), BN_PublicExponent)
622 Если (PrivateExponent.Num())
624   Вызывает FPlatformCryptoUtilsOpenSSL::LoadBinaryIntoBigNum( PrivateExponent.GetData(), PrivateExponent.Num(), BN_PrivateExponent)
628 Вызывает FPlatformCryptoUtilsOpenSSL::LoadBinaryIntoBigNum( Modulus.GetData(), Modulus.Num(), BN_Modulus)
631 Ветка препроцессора — #if USE_LEGACY_OPENSSL
632   Записывает в NewKey->n значение BN_Modulus
633   Записывает в NewKey->e значение BN_PublicExponent
634   Записывает в NewKey->d значение BN_PrivateExponent
635   Ветка препроцессора — #else
636     Вызывает RSA_set0_key(NewKey, BN_Modulus, BN_PublicExponent, BN_PrivateExponent)
639 Возвращает NewKey
```

<a id="sym-309019"></a>

## FEncryptionContextOpenSSL::GetPublicKey_RSA

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 642 · function

```
FRSAKeyHandle FEncryptionContextOpenSSL::GetPublicKey_RSA(const FStringView PemSource)
```

AST · строки 642–652

```
644 Объявляет — auto ConvertedSource = StringCast<UTF8CHAR>(PemSource.GetData());
646 Объявляет — BIO* KeyBuf = BIO_new_mem_buf(ConvertedSource.Get(), ConvertedSource.Length());
647 Объявляет — RSA* Key = PEM_read_bio_RSA_PUBKEY(KeyBuf, 0, 0, 0);
649 Вызывает BIO_free(KeyBuf)
651 Возвращает Key
```

<a id="sym-309020"></a>

## FEncryptionContextOpenSSL::DestroyKey_RSA

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 654 · function

```
void FEncryptionContextOpenSSL::DestroyKey_RSA(FRSAKeyHandle Key)
```

AST · строки 654–657

```
656 Вызывает RSA_free((RSA*)Key)
```

<a id="sym-309021"></a>

## FEncryptionContextOpenSSL::GetKeySize_RSA

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 659 · function

```
int32 FEncryptionContextOpenSSL::GetKeySize_RSA(FRSAKeyHandle Key)
```

AST · строки 659–662

```
661 Возвращает RSA_size((RSA*)Key)
```

<a id="sym-309022"></a>

## FEncryptionContextOpenSSL::GetMaxDataSize_RSA

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 664 · function

```
int32 FEncryptionContextOpenSSL::GetMaxDataSize_RSA(FRSAKeyHandle Key)
```

AST · строки 664–667

```
666 Возвращает (GetKeySize_RSA(Key)) - RSA_PKCS1_PADDING_SIZE
```

<a id="sym-309023"></a>

## FEncryptionContextOpenSSL::EncryptPublic_RSA

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 669 · function

```
int32 FEncryptionContextOpenSSL::EncryptPublic_RSA(TArrayView<const uint8> Source,TArray<uint8> & Dest,FRSAKeyHandle Key)
```

AST · строки 669–678

```
671 Вызывает Dest.SetNum(GetKeySize_RSA(Key))
672 Объявляет — int NumEncryptedBytes = RSA_public_encrypt(Source.Num(), Source.GetData(), Dest.GetData(), (RSA*)Key, RSA_PKCS1_PADDING);
673 Если (NumEncryptedBytes == -1)
675   Вызывает Dest.Empty(0)
677 Возвращает NumEncryptedBytes
```

<a id="sym-309024"></a>

## FEncryptionContextOpenSSL::EncryptPrivate_RSA

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 680 · function

```
int32 FEncryptionContextOpenSSL::EncryptPrivate_RSA(TArrayView<const uint8> Source,TArray<uint8> & Dest,FRSAKeyHandle Key)
```

AST · строки 680–689

```
682 Вызывает Dest.SetNum(GetKeySize_RSA(Key))
683 Объявляет — int NumEncryptedBytes = RSA_private_encrypt(Source.Num(), Source.GetData(), Dest.GetData(), (RSA*)Key, RSA_PKCS1_PADDING);
684 Если (NumEncryptedBytes == -1)
686   Вызывает Dest.Empty(0)
688 Возвращает NumEncryptedBytes
```

<a id="sym-309025"></a>

## FEncryptionContextOpenSSL::DecryptPublic_RSA

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 691 · function

```
int32 FEncryptionContextOpenSSL::DecryptPublic_RSA(TArrayView<const uint8> Source,TArray<uint8> & Dest,FRSAKeyHandle Key)
```

AST · строки 691–704

```
693 Вызывает Dest.SetNum(GetKeySize_RSA(Key) - RSA_PKCS1_PADDING_SIZE)
694 Объявляет — int NumDecryptedBytes = RSA_public_decrypt(Source.Num(), Source.GetData(), Dest.GetData(), (RSA*)Key, RSA_PKCS1_PADDING);
695 Если (NumDecryptedBytes == -1)
697   Вызывает Dest.Empty(0)
699 Иначе
701   Вызывает Dest.SetNum(NumDecryptedBytes)
703 Возвращает NumDecryptedBytes
```

<a id="sym-309026"></a>

## FEncryptionContextOpenSSL::DecryptPrivate_RSA

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 706 · function

```
int32 FEncryptionContextOpenSSL::DecryptPrivate_RSA(TArrayView<const uint8> Source,TArray<uint8> & Dest,FRSAKeyHandle Key)
```

AST · строки 706–719

```
708 Вызывает Dest.SetNum(GetKeySize_RSA(Key) - RSA_PKCS1_PADDING_SIZE)
709 Объявляет — int NumDecryptedBytes = RSA_private_decrypt(Source.Num(), Source.GetData(), Dest.GetData(), (RSA*)Key, RSA_PKCS1_PADDING);
710 Если (NumDecryptedBytes == -1)
712   Вызывает Dest.Empty(0)
714 Иначе
716   Вызывает Dest.SetNum(NumDecryptedBytes)
718 Возвращает NumDecryptedBytes
```

<a id="sym-309027"></a>

## FEncryptionContextOpenSSL::CreateRandomBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 721 · function

```
EPlatformCryptoResult FEncryptionContextOpenSSL::CreateRandomBytes(const TArrayView<uint8> OutData)
```

AST · строки 721–724

```
723 Возвращает (RAND_bytes(OutData.GetData(), OutData.Num()) == 1) ? EPlatformCryptoResult::Success : EPlatformCryptoResult::Failure
```

<a id="sym-309028"></a>

## FEncryptionContextOpenSSL::CreatePseudoRandomBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 726 · function

```
EPlatformCryptoResult FEncryptionContextOpenSSL::CreatePseudoRandomBytes(const TArrayView<uint8> OutData)
```

AST · строки 726–733

```
728 Ветка препроцессора — #if OPENSSL_VERSION_NUMBER < 0x10100000L
729   Возвращает (RAND_pseudo_bytes(OutData.GetData(), OutData.Num()) == 1) ? EPlatformCryptoResult::Success : EPlatformCryptoResult::Failure
730   Ветка препроцессора — #else // OPENSSL_VERSION_NUMBER < 0x10100000L
731     Возвращает CreateRandomBytes(OutData)
```

<a id="sym-309029"></a>

## FEncryptionContextOpenSSL::CreateSHA256Hasher

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 735 · function

```
FSHA256Hasher FEncryptionContextOpenSSL::CreateSHA256Hasher()
```

Возвращает результат FSHA256Hasher без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 735–738

```
737 Возвращает FSHA256Hasher()
```

<a id="sym-309030"></a>

## FEncryptionContextOpenSSL::CalcSHA256

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 740 · function

```
bool FEncryptionContextOpenSSL::CalcSHA256(const TArrayView<const uint8> Source,TArray<uint8> & OutHash)
```

AST · строки 740–772

```
742 Объявляет — FSHA256Hasher Hasher = CreateSHA256Hasher();
744 Если (Hasher.Init() != EPlatformCryptoResult::Success)
746   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Verbose, "[FEncryptionContextOpenSSL::CalcSHA256] Failed to create SHA256Hasher.")
749   Возвращает false
752 Если (Hasher.Update(Source) != EPlatformCryptoResult::Success)
754   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Verbose, "[FEncryptionContextOpenSSL::CalcSHA256] Failed to update SHA256Hasher.")
757   Возвращает false
760 Вызывает OutHash.Empty()
761 Вызывает OutHash.AddUninitialized(FSHA256Hasher::OutputByteLength)
763 Если (Hasher.Finalize(OutHash) != EPlatformCryptoResult::Success)
765   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Verbose, "[FEncryptionContextOpenSSL::CalcSHA256] Failed to finalize SHA256Hasher.")
768   Возвращает false
771 Возвращает true
```

<a id="sym-309031"></a>

## LexToString

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.cpp, строка 15 · function

```
const TCHAR * LexToString(FPlatformCryptoDecryptor_AES_Base_OpenSSL::EDecryptorState DecryptorState)
```

AST · строки 15–29

```
17 Выбор ветви — switch (DecryptorState)
19   Ветка FPlatformCryptoDecryptor_AES_Base_OpenSSL::EDecryptorState::Uninitialized
20     Возвращает TEXT("Uninitialized")
21   Ветка FPlatformCryptoDecryptor_AES_Base_OpenSSL::EDecryptorState::Initialized
22     Возвращает TEXT("Initialized")
23   Ветка FPlatformCryptoDecryptor_AES_Base_OpenSSL::EDecryptorState::Finalized
24     Возвращает TEXT("Finalized")
27 Вызывает checkNoEntry()
28 Возвращает TEXT("")
```

<a id="sym-309032"></a>

## FPlatformCryptoDecryptor_AES_Base_OpenSSL::Initialize

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.cpp, строка 31 · function

```
EPlatformCryptoResult FPlatformCryptoDecryptor_AES_Base_OpenSSL::Initialize(const EVP_CIPHER * Cipher,const TArrayView<const uint8> Key,const TOptional<TArrayView<const uint8>> InitializationVector)
```

AST · строки 31–51

```
33 Если (State != EDecryptorState::Uninitialized)
35   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoDecryptor_AES_Base_OpenSSL::Update: Invalid state. Was %ls, but should be Uninitialized", LexToString(State))
36   Возвращает EPlatformCryptoResult::Failure
39 Объявляет — const uint8* const KeyPtr = Key.GetData();
40 Объявляет — const uint8* const InitializationVectorPtr = InitializationVector.IsSet() ? InitializationVector.GetValue().GetData() : nullptr;
42 Объявляет — const int InitResult = EVP_DecryptInit_ex(EVPContext.Get(), Cipher, nullptr, KeyPtr, InitializationVectorPtr);
43 Если (InitResult != OPENSSL_CIPHER_SUCCESS)
45   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoDecryptor_AES_Base_OpenSSL::Initialize: EVP_DecryptInit_ex failed. Result=[%d]", InitResult)
46   Возвращает EPlatformCryptoResult::Failure
49 Записывает в State значение EDecryptorState::Initialized
50 Возвращает EPlatformCryptoResult::Success
```

<a id="sym-309033"></a>

## FPlatformCryptoDecryptor_AES_Base_OpenSSL::GetCipherBlockSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.cpp, строка 53 · function

```
int32 FPlatformCryptoDecryptor_AES_Base_OpenSSL::GetCipherBlockSizeBytes() const
```

AST · строки 53–56

```
55 Возвращает EVP_CIPHER_CTX_block_size(EVPContext.Get())
```

<a id="sym-309034"></a>

## FPlatformCryptoDecryptor_AES_Base_OpenSSL::GetCipherInitializationVectorSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.cpp, строка 58 · function

```
int32 FPlatformCryptoDecryptor_AES_Base_OpenSSL::GetCipherInitializationVectorSizeBytes() const
```

AST · строки 58–61

```
60 Возвращает EVP_CIPHER_CTX_iv_length(EVPContext.Get())
```

<a id="sym-309035"></a>

## FPlatformCryptoDecryptor_AES_Base_OpenSSL::SetAuthTag

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.cpp, строка 63 · function

```
EPlatformCryptoResult FPlatformCryptoDecryptor_AES_Base_OpenSSL::SetAuthTag(const TArrayView<const uint8> AuthTag)
```

AST · строки 63–85

```
65 Если (State != EDecryptorState::Initialized)
67   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoDecryptor_AES_Base_OpenSSL::SetAuthTag: Invalid state. Was %ls, but should be Initialized", LexToString(State))
68   Возвращает EPlatformCryptoResult::Failure
71 Если (AuthTag.Num() != GetCipherAuthTagSizeBytes())
73   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoDecryptor_AES_Base_OpenSSL::SetAuthTag: Invalid AuthTag Size. TagSize=[%d] Expected=[%d]", AuthTag.Num(), GetCipherAuthTagSizeBytes())
74   Возвращает EPlatformCryptoResult::Failure
77 Объявляет — const int SetTagResult = EVP_CIPHER_CTX_ctrl(EVPContext.Get(), EVP_CTRL_GCM_SET_TAG, AuthTag.Num(), const_cast<uint8*>(AuthTag.GetData()));
78 Если (SetTagResult != OPENSSL_CIPHER_SUCCESS)
80   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoDecryptor_AES_Base_OpenSSL::SetAuthTag: EVP_CIPHER_CTX_ctrl failed. Result=[%d]", SetTagResult)
81   Возвращает EPlatformCryptoResult::Failure
84 Возвращает EPlatformCryptoResult::Success
```

<a id="sym-309036"></a>

## FPlatformCryptoDecryptor_AES_Base_OpenSSL::Update

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.cpp, строка 87 · function

```
EPlatformCryptoResult FPlatformCryptoDecryptor_AES_Base_OpenSSL::Update(const TArrayView<const uint8> Ciphertext,const TArrayView<uint8> OutPlaintext,int32 & OutPlaintextBytesWritten)
```

AST · строки 87–112

```
89 Записывает в OutPlaintextBytesWritten значение 0
91 Если (State != EDecryptorState::Initialized)
93   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoDecryptor_AES_Base_OpenSSL::Update: Invalid state. Was %ls, but should be Initialized", LexToString(State))
94   Возвращает EPlatformCryptoResult::Failure
97 Объявляет — const int32 RequiredBufferSize = GetUpdateBufferSizeBytes(Ciphertext);
98 Если (OutPlaintext.Num() < RequiredBufferSize)
100   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoDecryptor_AES_Base_OpenSSL::Update: Invalid buffer size. Was %d needed %d", OutPlaintext.Num(), RequiredBufferSize)
101   Возвращает EPlatformCryptoResult::Failure
104 Объявляет — const int UpdateResult = EVP_DecryptUpdate(EVPContext.Get(), OutPlaintext.GetData(), &OutPlaintextBytesWritten, Ciphertext.GetData(), Ciphertext.Num());
105 Если (UpdateResult != OPENSSL_CIPHER_SUCCESS)
107   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoDecryptor_AES_Base_OpenSSL::Update: EVP_DecryptInit_ex failed. Result=[%d]", UpdateResult)
108   Возвращает EPlatformCryptoResult::Failure
111 Возвращает EPlatformCryptoResult::Success
```

<a id="sym-309037"></a>

## FPlatformCryptoDecryptor_AES_Base_OpenSSL::Finalize

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.cpp, строка 114 · function

```
EPlatformCryptoResult FPlatformCryptoDecryptor_AES_Base_OpenSSL::Finalize(const TArrayView<uint8> OutPlaintext,int32 & OutPlaintextBytesWritten)
```

AST · строки 114–137

```
116 Записывает в OutPlaintextBytesWritten значение 0
118 Если (State != EDecryptorState::Initialized)
120   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoDecryptor_AES_Base_OpenSSL::Update: Invalid state. Was %ls, but should be Initialized", LexToString(State))
121   Возвращает EPlatformCryptoResult::Failure
124 Если (OutPlaintext.Num() < GetFinalizeBufferSizeBytes())
126   Возвращает EPlatformCryptoResult::Failure
129 Объявляет — const int FinalizeResult = EVP_DecryptFinal_ex(EVPContext.Get(), OutPlaintext.GetData(), &OutPlaintextBytesWritten);
130 Если (FinalizeResult != OPENSSL_CIPHER_SUCCESS)
132   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoDecryptor_AES_Base_OpenSSL::Finalize: EVP_DecryptFinal_ex failed. Result=[%d]", FinalizeResult)
133   Возвращает EPlatformCryptoResult::Failure
136 Возвращает EPlatformCryptoResult::Success
```

<a id="sym-309038"></a>

## FPlatformCryptoDecryptor_AES_Base_OpenSSL::Reset

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.cpp, строка 139 · function

```
EPlatformCryptoResult FPlatformCryptoDecryptor_AES_Base_OpenSSL::Reset(const TArrayView<const uint8> InitializationVector)
```

AST · строки 139–164

```
141 Если (State != EDecryptorState::Initialized && State != EDecryptorState::Finalized)
143   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoDecryptor_AES_Base_OpenSSL::Reset: Invalid state. Was %ls, but should be Initialized or Finalized", LexToString(State))
144   Возвращает EPlatformCryptoResult::Failure
147 Объявляет — const int32 IVExpectedLength = EVP_CIPHER_CTX_iv_length(EVPContext.Get());
148 Если (InitializationVector.Num() < IVExpectedLength)
150   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoDecryptor_AES_Base_OpenSSL::Reset: Invalid InitializationVector Size. InitializationVectorSize=[%d] Expected=[%d]", InitializationVector.Num(), IVExpectedLength)
151   Возвращает EPlatformCryptoResult::Failure
154 Объявляет — const uint8* InitializationVectorPtr = InitializationVector.Num() == 0 ? nullptr : InitializationVector.GetData();
155 Объявляет — const int InitResult = EVP_DecryptInit_ex(EVPContext.Get(), nullptr, nullptr, nullptr, InitializationVectorPtr);
156 Если (InitResult != OPENSSL_CIPHER_SUCCESS)
158   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoDecryptor_AES_Base_OpenSSL::Reset: EVP_DecryptInit_ex failed. Result=[%d]", InitResult)
159   Возвращает EPlatformCryptoResult::Failure
162 Записывает в State значение EDecryptorState::Initialized
163 Возвращает EPlatformCryptoResult::Success
```

<a id="sym-309039"></a>

## FPlatformCryptoDecryptor_AES_Base_OpenSSL::Reset

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.cpp, строка 166 · function

```
EPlatformCryptoResult FPlatformCryptoDecryptor_AES_Base_OpenSSL::Reset()
```

AST · строки 166–177

```
168 Объявляет — const int ResetResult = EVP_CIPHER_CTX_reset(EVPContext.Get());
169 Если (ResetResult != OPENSSL_CIPHER_SUCCESS)
171   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoDecryptor_AES_Base_OpenSSL::Reset: EVP_CIPHER_CTX_reset failed. Result=[%d]", ResetResult)
172   Возвращает EPlatformCryptoResult::Failure
175 Записывает в State значение EDecryptorState::Uninitialized
176 Возвращает EPlatformCryptoResult::Success
```

<a id="sym-309040"></a>

## FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::Create

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.cpp, строка 181 · function

```
TUniquePtr<IPlatformCryptoDecryptor> FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::Create(const TArrayView<const uint8> Key)
```

AST · строки 181–199

```
183 Объявляет — const EVP_CIPHER* Cipher = EVP_aes_256_ecb();
185 Объявляет — const int32 ExpectedKeyLength = EVP_CIPHER_key_length(Cipher);
186 Если (Key.Num() != ExpectedKeyLength)
188   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "Invalid Key Size, failed to create Decryptor. KeySize=[%d] Expected=[%d]", Key.Num(), ExpectedKeyLength)
189   Возвращает nullptr
192 Объявляет — TUniquePtr<FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL> Decryptor(new FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL());
193 Если (Decryptor->Initialize(Cipher, Key, TOptional<TArrayView<const uint8>>()) != EPlatformCryptoResult::Success)
195   Возвращает nullptr
198 Возвращает Decryptor
```

<a id="sym-309041"></a>

## FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::GetCipherName

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.cpp, строка 201 · function

```
FName FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::GetCipherName() const
```

AST · строки 201–204

```
203 Возвращает FName(TEXT("AES_256_ECB"))
```

<a id="sym-309042"></a>

## FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::GetCipherAuthTagSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.cpp, строка 207 · function

```
int32 FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::GetCipherAuthTagSizeBytes() const
```

AST · строки 207–210

```
209 Возвращает AES256_ECB_AuthTagSizeInBytes
```

<a id="sym-309043"></a>

## FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::GetUpdateBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.cpp, строка 212 · function

```
int32 FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::GetUpdateBufferSizeBytes(const TArrayView<const uint8> Ciphertext) const
```

AST · строки 212–215

```
214 Возвращает Ciphertext.Num() + GetCipherBlockSizeBytes()
```

<a id="sym-309044"></a>

## FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::GetFinalizeBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.cpp, строка 217 · function

```
int32 FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::GetFinalizeBufferSizeBytes() const
```

Возвращает результат GetCipherBlockSizeBytes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает GetCipherBlockSizeBytes()
```

<a id="sym-309045"></a>

## FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::Create

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.cpp, строка 223 · function

```
TUniquePtr<IPlatformCryptoDecryptor> FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::Create(const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector)
```

AST · строки 223–248

```
225 Объявляет — const EVP_CIPHER* Cipher = EVP_aes_256_cbc();
227 Объявляет — const int32 ExpectedKeyLength = EVP_CIPHER_key_length(Cipher);
228 Если (Key.Num() != ExpectedKeyLength)
230   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "Invalid Key Size, failed to create Decryptor. KeySize=[%d] Expected=[%d]", Key.Num(), ExpectedKeyLength)
231   Возвращает nullptr
234 Объявляет — const int32 IVExpectedLength = EVP_CIPHER_iv_length(Cipher);
235 Если (InitializationVector.Num() < IVExpectedLength)
237   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "Invalid InitializationVector Size, failed to create Decryptor. InitializationVectorSize=[%d] Expected=[%d]", InitializationVector.Num(), IVExpectedLength)
238   Возвращает nullptr
241 Объявляет — TUniquePtr<FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL> Decryptor(new FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL());
242 Если (Decryptor->Initialize(EVP_aes_256_cbc(), Key, InitializationVector) != EPlatformCryptoResult::Success)
244   Возвращает nullptr
247 Возвращает Decryptor
```

<a id="sym-309046"></a>

## FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::GetCipherName

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.cpp, строка 250 · function

```
FName FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::GetCipherName() const
```

AST · строки 250–253

```
252 Возвращает FName(TEXT("AES_256_CBC"))
```

<a id="sym-309047"></a>

## FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::GetCipherAuthTagSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.cpp, строка 255 · function

```
int32 FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::GetCipherAuthTagSizeBytes() const
```

AST · строки 255–258

```
257 Возвращает AES256_CBC_AuthTagSizeInBytes
```

<a id="sym-309048"></a>

## FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::GetUpdateBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.cpp, строка 261 · function

```
int32 FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::GetUpdateBufferSizeBytes(const TArrayView<const uint8> Ciphertext) const
```

AST · строки 261–264

```
263 Возвращает Ciphertext.Num() + GetCipherBlockSizeBytes()
```

<a id="sym-309049"></a>

## FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::GetFinalizeBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.cpp, строка 266 · function

```
int32 FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::GetFinalizeBufferSizeBytes() const
```

Возвращает результат GetCipherBlockSizeBytes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает GetCipherBlockSizeBytes()
```

<a id="sym-309050"></a>

## FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::Create

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.cpp, строка 272 · function

```
TUniquePtr<IPlatformCryptoDecryptor> FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::Create(const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector,const TArrayView<const uint8> AuthTag)
```

AST · строки 272–308

```
274 Объявляет — const EVP_CIPHER* Cipher = EVP_aes_256_gcm();
276 Объявляет — const int32 ExpectedKeyLength = EVP_CIPHER_key_length(Cipher);
277 Если (Key.Num() != ExpectedKeyLength)
279   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "Invalid Key Size, failed to create Decryptor. KeySize=[%d] Expected=[%d]", Key.Num(), ExpectedKeyLength)
280   Возвращает nullptr
283 Объявляет — const int32 IVExpectedLength = EVP_CIPHER_iv_length(Cipher);
284 Если (InitializationVector.Num() < IVExpectedLength)
286   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "Invalid InitializationVector Size, failed to create Decryptor. InitializationVectorSize=[%d] Expected=[%d]", InitializationVector.Num(), IVExpectedLength)
287   Возвращает nullptr
290 Если (AuthTag.Num() < AES256_GCM_AuthTagSizeInBytes)
293   Возвращает nullptr
296 Объявляет — TUniquePtr<FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL> Decryptor(new FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL());
297 Если (Decryptor->Initialize(Cipher, Key, InitializationVector) != EPlatformCryptoResult::Success)
299   Возвращает nullptr
302 Если (Decryptor->SetAuthTag(AuthTag) != EPlatformCryptoResult::Success)
304   Возвращает nullptr
307 Возвращает Decryptor
```

<a id="sym-309051"></a>

## FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::GetCipherName

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.cpp, строка 310 · function

```
FName FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::GetCipherName() const
```

AST · строки 310–313

```
312 Возвращает FName(TEXT("AES_256_GCM"))
```

<a id="sym-309052"></a>

## FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::GetCipherAuthTagSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.cpp, строка 315 · function

```
int32 FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::GetCipherAuthTagSizeBytes() const
```

AST · строки 315–318

```
317 Возвращает AES256_GCM_AuthTagSizeInBytes
```

<a id="sym-309053"></a>

## FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::GetUpdateBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.cpp, строка 320 · function

```
int32 FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::GetUpdateBufferSizeBytes(const TArrayView<const uint8> Ciphertext) const
```

Возвращает результат Ciphertext.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–324

```
323 Возвращает Ciphertext.Num()
```

<a id="sym-309054"></a>

## FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::GetFinalizeBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.cpp, строка 326 · function

```
int32 FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::GetFinalizeBufferSizeBytes() const
```

AST · строки 326–330

```
329 Возвращает 0
```

<a id="sym-309055"></a>

## FPlatformCryptoDecryptor_AES_Base_OpenSSL::~FPlatformCryptoDecryptor_AES_Base_OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 12 · prototype

```
FPlatformCryptoDecryptor_AES_Base_OpenSSL::~FPlatformCryptoDecryptor_AES_Base_OpenSSL()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309056"></a>

## FPlatformCryptoDecryptor_AES_Base_OpenSSL::Initialize

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 31 · prototype

```
EPlatformCryptoResult FPlatformCryptoDecryptor_AES_Base_OpenSSL::Initialize(const EVP_CIPHER * Cipher,const TArrayView<const uint8> Key,const TOptional<TArrayView<const uint8>> InitializationVector=TOptional<TArrayView<const uint8>> ())
```

[Разбор связанной реализации](symbols-0310.md#sym-309032)

Комментарий исходника

```
Initialize our decryptor with a specific Cipher, Key, and (optionally) an Initialization Vector.

@param Cipher OpenSSL Cipher to use
@param Key Key to use.  Must be the correct amount of bits for the Cipher value
@param InitializationVector Optional Initialization Vector if the Cipher requires one. Must be the correct amount of bits for the Cipher value if set
```

<a id="sym-309057"></a>

## FPlatformCryptoDecryptor_AES_Base_OpenSSL::SetAuthTag

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 34 · prototype

```
EPlatformCryptoResult FPlatformCryptoDecryptor_AES_Base_OpenSSL::SetAuthTag(const TArrayView<const uint8> AuthTag)
```

[Разбор связанной реализации](symbols-0310.md#sym-309035)

Комментарий исходника

```
~ Begin IPlatformCryptoDecryptor Interface
```

<a id="sym-309058"></a>

## FPlatformCryptoDecryptor_AES_Base_OpenSSL::GetCipherBlockSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 35 · prototype

```
int32 FPlatformCryptoDecryptor_AES_Base_OpenSSL::GetCipherBlockSizeBytes() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309033)

<a id="sym-309059"></a>

## FPlatformCryptoDecryptor_AES_Base_OpenSSL::GetCipherInitializationVectorSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 36 · prototype

```
int32 FPlatformCryptoDecryptor_AES_Base_OpenSSL::GetCipherInitializationVectorSizeBytes() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309034)

<a id="sym-309060"></a>

## FPlatformCryptoDecryptor_AES_Base_OpenSSL::Update

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 37 · prototype

```
EPlatformCryptoResult FPlatformCryptoDecryptor_AES_Base_OpenSSL::Update(const TArrayView<const uint8> Ciphertext,const TArrayView<uint8> OutPlaintext,int32 & OutPlaintextBytesWritten)
```

[Разбор связанной реализации](symbols-0310.md#sym-309036)

<a id="sym-309061"></a>

## FPlatformCryptoDecryptor_AES_Base_OpenSSL::Finalize

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 38 · prototype

```
EPlatformCryptoResult FPlatformCryptoDecryptor_AES_Base_OpenSSL::Finalize(const TArrayView<uint8> OutPlaintext,int32 & OutPlaintextBytesWritten)
```

[Разбор связанной реализации](symbols-0310.md#sym-309037)

<a id="sym-309062"></a>

## FPlatformCryptoDecryptor_AES_Base_OpenSSL::Reset

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 39 · prototype

```
EPlatformCryptoResult FPlatformCryptoDecryptor_AES_Base_OpenSSL::Reset(const TArrayView<const uint8> InitializationVector)
```

[Разбор связанной реализации](symbols-0310.md#sym-309038)

<a id="sym-309063"></a>

## FPlatformCryptoDecryptor_AES_Base_OpenSSL::Reset

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 47 · prototype

```
EPlatformCryptoResult FPlatformCryptoDecryptor_AES_Base_OpenSSL::Reset()
```

[Разбор связанной реализации](symbols-0310.md#sym-309039)

Комментарий исходника

```
Resets our context, requiring Initialize to be called again before it may be used.

@return Success if our context was successfully reset, Failure otherwise
```

<a id="sym-309064"></a>

## FPlatformCryptoDecryptor_AES_Base_OpenSSL::FPlatformCryptoDecryptor_AES_Base_OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 50 · prototype

```
FPlatformCryptoDecryptor_AES_Base_OpenSSL::FPlatformCryptoDecryptor_AES_Base_OpenSSL()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309065"></a>

## FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::~FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 61 · prototype

```
FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::~FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309066"></a>

## FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::Create

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 63 · prototype

```
TUniquePtr<IPlatformCryptoDecryptor> FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::Create(const TArrayView<const uint8> Key)
```

[Разбор связанной реализации](symbols-0310.md#sym-309040)

<a id="sym-309067"></a>

## FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::GetCipherName

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 66 · prototype

```
FName FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::GetCipherName() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309041)

Комментарий исходника

```
~ Begin IPlatformCryptoDecryptor Interface
```

<a id="sym-309068"></a>

## FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::GetCipherAuthTagSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 67 · prototype

```
int32 FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::GetCipherAuthTagSizeBytes() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309042)

<a id="sym-309069"></a>

## FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::GetUpdateBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 68 · prototype

```
int32 FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::GetUpdateBufferSizeBytes(const TArrayView<const uint8> Ciphertext) const
```

[Разбор связанной реализации](symbols-0310.md#sym-309043)

<a id="sym-309070"></a>

## FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::GetFinalizeBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 69 · prototype

```
int32 FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::GetFinalizeBufferSizeBytes() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309044)

<a id="sym-309071"></a>

## FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 73 · prototype

```
FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL::FPlatformCryptoDecryptor_AES_256_ECB_OpenSSL()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309072"></a>

## FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::~FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 80 · prototype

```
FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::~FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309073"></a>

## FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::Create

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 82 · prototype

```
TUniquePtr<IPlatformCryptoDecryptor> FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::Create(const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector)
```

[Разбор связанной реализации](symbols-0310.md#sym-309045)

<a id="sym-309074"></a>

## FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::GetCipherName

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 85 · prototype

```
FName FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::GetCipherName() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309046)

Комментарий исходника

```
~ Begin IPlatformCryptoDecryptor Interface
```

<a id="sym-309075"></a>

## FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::GetCipherAuthTagSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 86 · prototype

```
int32 FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::GetCipherAuthTagSizeBytes() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309047)

<a id="sym-309076"></a>

## FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::GetUpdateBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 87 · prototype

```
int32 FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::GetUpdateBufferSizeBytes(const TArrayView<const uint8> Ciphertext) const
```

[Разбор связанной реализации](symbols-0310.md#sym-309048)

<a id="sym-309077"></a>

## FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::GetFinalizeBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 88 · prototype

```
int32 FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::GetFinalizeBufferSizeBytes() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309049)

<a id="sym-309078"></a>

## FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 92 · prototype

```
FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL::FPlatformCryptoDecryptor_AES_256_CBC_OpenSSL()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309079"></a>

## FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::~FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 99 · prototype

```
FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::~FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309080"></a>

## FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::Create

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 101 · prototype

```
TUniquePtr<IPlatformCryptoDecryptor> FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::Create(const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector,const TArrayView<const uint8> AuthTag)
```

[Разбор связанной реализации](symbols-0310.md#sym-309050)

<a id="sym-309081"></a>

## FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::GetCipherName

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 104 · prototype

```
FName FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::GetCipherName() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309051)

Комментарий исходника

```
~ Begin IPlatformCryptoDecryptor Interface
```

<a id="sym-309082"></a>

## FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::GetCipherAuthTagSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 105 · prototype

```
int32 FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::GetCipherAuthTagSizeBytes() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309052)

<a id="sym-309083"></a>

## FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::GetUpdateBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 106 · prototype

```
int32 FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::GetUpdateBufferSizeBytes(const TArrayView<const uint8> Ciphertext) const
```

[Разбор связанной реализации](symbols-0310.md#sym-309053)

<a id="sym-309084"></a>

## FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::GetFinalizeBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 107 · prototype

```
int32 FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::GetFinalizeBufferSizeBytes() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309054)

<a id="sym-309085"></a>

## FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesDecryptorsOpenSSL.h, строка 111 · prototype

```
FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL::FPlatformCryptoDecryptor_AES_256_GCM_OpenSSL()
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309086"></a>

## LexToString

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.cpp, строка 15 · function

```
const TCHAR * LexToString(FPlatformCryptoEncryptor_AES_Base_OpenSSL::EEncryptorState EncryptorState)
```

AST · строки 15–29

```
17 Выбор ветви — switch (EncryptorState)
19   Ветка FPlatformCryptoEncryptor_AES_Base_OpenSSL::EEncryptorState::Uninitialized
20     Возвращает TEXT("Uninitialized")
21   Ветка FPlatformCryptoEncryptor_AES_Base_OpenSSL::EEncryptorState::Initialized
22     Возвращает TEXT("Initialized")
23   Ветка FPlatformCryptoEncryptor_AES_Base_OpenSSL::EEncryptorState::Finalized
24     Возвращает TEXT("Finalized")
27 Вызывает checkNoEntry()
28 Возвращает TEXT("")
```

<a id="sym-309087"></a>

## FPlatformCryptoEncryptor_AES_Base_OpenSSL::Initialize

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.cpp, строка 31 · function

```
EPlatformCryptoResult FPlatformCryptoEncryptor_AES_Base_OpenSSL::Initialize(const EVP_CIPHER * Cipher,const TArrayView<const uint8> Key,const TOptional<TArrayView<const uint8>> InitializationVector)
```

AST · строки 31–51

```
33 Если (State != EEncryptorState::Uninitialized)
35   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoEncryptor_AES_Base_OpenSSL::Update: Invalid state. Was %ls, but should be Uninitialized", LexToString(State))
36   Возвращает EPlatformCryptoResult::Failure
39 Объявляет — const uint8* const KeyPtr = Key.GetData();
40 Объявляет — const uint8* const InitializationVectorPtr = InitializationVector.IsSet() ? InitializationVector.GetValue().GetData() : nullptr;
42 Объявляет — const int InitResult = EVP_EncryptInit_ex(EVPContext.Get(), Cipher, nullptr, KeyPtr, InitializationVectorPtr);
43 Если (InitResult != OPENSSL_CIPHER_SUCCESS)
45   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoEncryptor_AES_Base_OpenSSL::Initialize: EVP_EncryptInit_ex failed. Result=[%d]", InitResult)
46   Возвращает EPlatformCryptoResult::Failure
49 Записывает в State значение EEncryptorState::Initialized
50 Возвращает EPlatformCryptoResult::Success
```

<a id="sym-309088"></a>

## FPlatformCryptoEncryptor_AES_Base_OpenSSL::GetCipherBlockSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.cpp, строка 53 · function

```
int32 FPlatformCryptoEncryptor_AES_Base_OpenSSL::GetCipherBlockSizeBytes() const
```

AST · строки 53–56

```
55 Возвращает EVP_CIPHER_CTX_block_size(EVPContext.Get())
```

<a id="sym-309089"></a>

## FPlatformCryptoEncryptor_AES_Base_OpenSSL::GetCipherInitializationVectorSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.cpp, строка 58 · function

```
int32 FPlatformCryptoEncryptor_AES_Base_OpenSSL::GetCipherInitializationVectorSizeBytes() const
```

AST · строки 58–61

```
60 Возвращает EVP_CIPHER_CTX_iv_length(EVPContext.Get())
```

<a id="sym-309090"></a>

## FPlatformCryptoEncryptor_AES_Base_OpenSSL::GenerateAuthTag

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.cpp, строка 63 · function

```
EPlatformCryptoResult FPlatformCryptoEncryptor_AES_Base_OpenSSL::GenerateAuthTag(const TArrayView<uint8> OutAuthTag,int32 & OutAuthTagBytesWritten) const
```

AST · строки 63–91

```
65 Записывает в OutAuthTagBytesWritten значение 0
67 Если (State != EEncryptorState::Finalized)
69   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoEncryptor_AES_Base_OpenSSL::GenerateAuthTag: Invalid state. Was %ls, but should be Finalized", LexToString(State))
70   Возвращает EPlatformCryptoResult::Failure
73 Объявляет — const int32 AuthTagSizeBytes = GetCipherAuthTagSizeBytes();
75 Если (OutAuthTag.Num() < AuthTagSizeBytes)
77   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoDecryptor_AES_Base_OpenSSL::GenerateAuthTag: Invalid AuthTag Size. TagSize=[%d] Expected=[%d]", OutAuthTag.Num(), AuthTagSizeBytes)
78   Возвращает EPlatformCryptoResult::Failure
81 Объявляет — const int GenerateAuthTagResult = EVP_CIPHER_CTX_ctrl(EVPContext.Get(), EVP_CTRL_GCM_GET_TAG, OutAuthTag.Num(), OutAuthTag.GetData());
82 Если (GenerateAuthTagResult != OPENSSL_CIPHER_SUCCESS)
84   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoDecryptor_AES_Base_OpenSSL::GenerateAuthTag: EVP_CIPHER_CTX_ctrl failed. Result=[%d]", GenerateAuthTagResult)
85   Возвращает EPlatformCryptoResult::Failure
88 Записывает в OutAuthTagBytesWritten значение AuthTagSizeBytes
90 Возвращает EPlatformCryptoResult::Success
```

<a id="sym-309091"></a>

## FPlatformCryptoEncryptor_AES_Base_OpenSSL::Update

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.cpp, строка 93 · function

```
EPlatformCryptoResult FPlatformCryptoEncryptor_AES_Base_OpenSSL::Update(const TArrayView<const uint8> Plaintext,const TArrayView<uint8> OutCiphertext,int32 & OutCiphertextBytesWritten)
```

AST · строки 93–118

```
95 Записывает в OutCiphertextBytesWritten значение 0
97 Если (State != EEncryptorState::Initialized)
99   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoEncryptor_AES_Base_OpenSSL::Update: Invalid state. Was %ls, but should be Initialized", LexToString(State))
100   Возвращает EPlatformCryptoResult::Failure
103 Объявляет — const int32 RequiredBufferSize = GetUpdateBufferSizeBytes(Plaintext);
104 Если (OutCiphertext.Num() < RequiredBufferSize)
106   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoEncryptor_AES_Base_OpenSSL::Update: Invalid buffer size. Was %d needed %d", OutCiphertext.Num() ,RequiredBufferSize)
107   Возвращает EPlatformCryptoResult::Failure
110 Объявляет — const int UpdateResult = EVP_EncryptUpdate(EVPContext.Get(), OutCiphertext.GetData(), &OutCiphertextBytesWritten, Plaintext.GetData(), Plaintext.Num());
111 Если (UpdateResult != OPENSSL_CIPHER_SUCCESS)
113   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoEncryptor_AES_Base_OpenSSL::Update: EVP_EncryptInit_ex failed. Result=[%d]", UpdateResult)
114   Возвращает EPlatformCryptoResult::Failure
117 Возвращает EPlatformCryptoResult::Success
```

<a id="sym-309092"></a>

## FPlatformCryptoEncryptor_AES_Base_OpenSSL::Finalize

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.cpp, строка 120 · function

```
EPlatformCryptoResult FPlatformCryptoEncryptor_AES_Base_OpenSSL::Finalize(const TArrayView<uint8> OutCiphertext,int32 & OutCiphertextBytesWritten)
```

AST · строки 120–144

```
122 Записывает в OutCiphertextBytesWritten значение 0
124 Если (State != EEncryptorState::Initialized)
126   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoEncryptor_AES_Base_OpenSSL::Update: Invalid state. Was %ls, but should be Initialized", LexToString(State))
127   Возвращает EPlatformCryptoResult::Failure
130 Если (OutCiphertext.Num() < GetFinalizeBufferSizeBytes())
132   Возвращает EPlatformCryptoResult::Failure
135 Объявляет — const int FinalizeResult = EVP_EncryptFinal_ex(EVPContext.Get(), OutCiphertext.GetData(), &OutCiphertextBytesWritten);
136 Если (FinalizeResult != OPENSSL_CIPHER_SUCCESS)
138   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoEncryptor_AES_Base_OpenSSL::Finalize: EVP_EncryptFinal_ex failed. Result=[%d]", FinalizeResult)
139   Возвращает EPlatformCryptoResult::Failure
142 Записывает в State значение EEncryptorState::Finalized
143 Возвращает EPlatformCryptoResult::Success
```

<a id="sym-309093"></a>

## FPlatformCryptoEncryptor_AES_Base_OpenSSL::Reset

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.cpp, строка 146 · function

```
EPlatformCryptoResult FPlatformCryptoEncryptor_AES_Base_OpenSSL::Reset(const TArrayView<const uint8> InitializationVector)
```

AST · строки 146–171

```
148 Если (State != EEncryptorState::Initialized && State != EEncryptorState::Finalized)
150   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoEncryptor_AES_Base_OpenSSL::Reset: Invalid state. Was %ls, but should be Initialized or Finalized", LexToString(State))
151   Возвращает EPlatformCryptoResult::Failure
154 Объявляет — const int32 IVExpectedLength = EVP_CIPHER_CTX_iv_length(EVPContext.Get());
155 Если (InitializationVector.Num() < IVExpectedLength)
157   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoDecryptor_AES_Base_OpenSSL::Reset: Invalid InitializationVector Size. InitializationVectorSize=[%d] Expected=[%d]", InitializationVector.Num(), IVExpectedLength)
158   Возвращает EPlatformCryptoResult::Failure
161 Объявляет — const uint8* InitializationVectorPtr = InitializationVector.Num() == 0 ? nullptr : InitializationVector.GetData();
162 Объявляет — const int InitResult = EVP_EncryptInit_ex(EVPContext.Get(), nullptr, nullptr, nullptr, InitializationVectorPtr);
163 Если (InitResult != OPENSSL_CIPHER_SUCCESS)
165   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoEncryptor_AES_Base_OpenSSL::Reset: EVP_EncryptInit_ex failed. Result=[%d]", InitResult)
166   Возвращает EPlatformCryptoResult::Failure
169 Записывает в State значение EEncryptorState::Initialized
170 Возвращает EPlatformCryptoResult::Success
```

<a id="sym-309094"></a>

## FPlatformCryptoEncryptor_AES_Base_OpenSSL::Reset

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.cpp, строка 173 · function

```
EPlatformCryptoResult FPlatformCryptoEncryptor_AES_Base_OpenSSL::Reset()
```

AST · строки 173–184

```
175 Объявляет — const int ResetResult = EVP_CIPHER_CTX_reset(EVPContext.Get());
176 Если (ResetResult != OPENSSL_CIPHER_SUCCESS)
178   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FPlatformCryptoEncryptor_AES_Base_OpenSSL::Reset: EVP_CIPHER_CTX_reset failed. Result=[%d]", ResetResult)
179   Возвращает EPlatformCryptoResult::Failure
182 Записывает в State значение EEncryptorState::Uninitialized
183 Возвращает EPlatformCryptoResult::Success
```

<a id="sym-309095"></a>

## FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::Create

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.cpp, строка 188 · function

```
TUniquePtr<IPlatformCryptoEncryptor> FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::Create(const TArrayView<const uint8> Key)
```

AST · строки 188–206

```
190 Объявляет — const EVP_CIPHER* Cipher = EVP_aes_256_ecb();
192 Объявляет — const int32 ExpectedKeyLength = EVP_CIPHER_key_length(Cipher);
193 Если (Key.Num() != ExpectedKeyLength)
195   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "Invalid Key Size, failed to create Encryptor. KeySize=[%d] Expected=[%d]", Key.Num(), ExpectedKeyLength)
196   Возвращает nullptr
199 Объявляет — TUniquePtr<FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL> Encryptor(new FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL());
200 Если (Encryptor->Initialize(Cipher, Key, TOptional<TArrayView<const uint8>>()) != EPlatformCryptoResult::Success)
202   Возвращает nullptr
205 Возвращает Encryptor
```

<a id="sym-309096"></a>

## FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::GetCipherName

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.cpp, строка 208 · function

```
FName FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::GetCipherName() const
```

AST · строки 208–211

```
210 Возвращает FName(TEXT("AES_256_ECB"))
```

<a id="sym-309097"></a>

## FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::GetUpdateBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.cpp, строка 214 · function

```
int32 FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::GetUpdateBufferSizeBytes(const TArrayView<const uint8> Plaintext) const
```

AST · строки 214–217

```
216 Возвращает Plaintext.Num() + GetCipherBlockSizeBytes() - 1
```

<a id="sym-309098"></a>

## FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::GetFinalizeBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.cpp, строка 219 · function

```
int32 FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::GetFinalizeBufferSizeBytes() const
```

Возвращает результат GetCipherBlockSizeBytes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает GetCipherBlockSizeBytes()
```

<a id="sym-309099"></a>

## FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::GetCipherAuthTagSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.cpp, строка 224 · function

```
int32 FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::GetCipherAuthTagSizeBytes() const
```

AST · строки 224–227

```
226 Возвращает AES256_ECB_AuthTagSizeInBytes
```

<a id="sym-309100"></a>

## FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::Create

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.cpp, строка 231 · function

```
TUniquePtr<IPlatformCryptoEncryptor> FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::Create(const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector)
```

AST · строки 231–256

```
233 Объявляет — const EVP_CIPHER* Cipher = EVP_aes_256_cbc();
235 Объявляет — const int32 ExpectedKeyLength = EVP_CIPHER_key_length(Cipher);
236 Если (Key.Num() != ExpectedKeyLength)
238   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "Invalid Key Size, failed to create Encryptor. KeySize=[%d] Expected=[%d]", Key.Num(), ExpectedKeyLength)
239   Возвращает nullptr
242 Объявляет — const int32 IVExpectedLength = EVP_CIPHER_iv_length(Cipher);
243 Если (InitializationVector.Num() < IVExpectedLength)
245   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "Invalid InitializationVector Size, failed to create Encryptor. InitializationVectorSize=[%d] Expected=[%d]", InitializationVector.Num(), IVExpectedLength)
246   Возвращает nullptr
249 Объявляет — TUniquePtr<FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL> Encryptor(new FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL());
250 Если (Encryptor->Initialize(Cipher, Key, InitializationVector) != EPlatformCryptoResult::Success)
252   Возвращает nullptr
255 Возвращает Encryptor
```

<a id="sym-309101"></a>

## FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::GetCipherName

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.cpp, строка 258 · function

```
FName FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::GetCipherName() const
```

AST · строки 258–261

```
260 Возвращает FName(TEXT("AES_256_CBC"))
```

<a id="sym-309102"></a>

## FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::GetUpdateBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.cpp, строка 263 · function

```
int32 FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::GetUpdateBufferSizeBytes(const TArrayView<const uint8> Plaintext) const
```

AST · строки 263–266

```
265 Возвращает Plaintext.Num() + GetCipherBlockSizeBytes() - 1
```

<a id="sym-309103"></a>

## FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::GetFinalizeBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.cpp, строка 268 · function

```
int32 FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::GetFinalizeBufferSizeBytes() const
```

Возвращает результат GetCipherBlockSizeBytes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает GetCipherBlockSizeBytes()
```

<a id="sym-309104"></a>

## FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::GetCipherAuthTagSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.cpp, строка 273 · function

```
int32 FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::GetCipherAuthTagSizeBytes() const
```

AST · строки 273–276

```
275 Возвращает 0
```

<a id="sym-309105"></a>

## FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::Create

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.cpp, строка 280 · function

```
TUniquePtr<IPlatformCryptoEncryptor> FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::Create(const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector)
```

AST · строки 280–305

```
282 Объявляет — const EVP_CIPHER* Cipher = EVP_aes_256_gcm();
284 Объявляет — const int32 ExpectedKeyLength = EVP_CIPHER_key_length(Cipher);
285 Если (Key.Num() != ExpectedKeyLength)
287   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "Invalid Key Size, failed to create Encryptor. KeySize=[%d] Expected=[%d]", Key.Num(), ExpectedKeyLength)
288   Возвращает nullptr
291 Объявляет — const int32 IVExpectedLength = EVP_CIPHER_iv_length(Cipher);
292 Если (InitializationVector.Num() < IVExpectedLength)
294   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "Invalid InitializationVector Size, failed to create Decryptor. InitializationVectorSize=[%d] Expected=[%d]", InitializationVector.Num(), IVExpectedLength)
295   Возвращает nullptr
298 Объявляет — TUniquePtr<FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL> Encryptor(new FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL());
299 Если (Encryptor->Initialize(Cipher, Key, InitializationVector) != EPlatformCryptoResult::Success)
301   Возвращает nullptr
304 Возвращает Encryptor
```

<a id="sym-309106"></a>

## FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::GetCipherName

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.cpp, строка 307 · function

```
FName FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::GetCipherName() const
```

AST · строки 307–310

```
309 Возвращает FName(TEXT("AES_256_GCM"))
```

<a id="sym-309107"></a>

## FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::GetCipherAuthTagSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.cpp, строка 312 · function

```
int32 FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::GetCipherAuthTagSizeBytes() const
```

AST · строки 312–315

```
314 Возвращает AES256_GCM_AuthTagSizeInBytes
```

<a id="sym-309108"></a>

## FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::GetUpdateBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.cpp, строка 317 · function

```
int32 FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::GetUpdateBufferSizeBytes(const TArrayView<const uint8> Plaintext) const
```

Возвращает результат Plaintext.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–321

```
320 Возвращает Plaintext.Num()
```

<a id="sym-309109"></a>

## FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::GetFinalizeBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.cpp, строка 323 · function

```
int32 FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::GetFinalizeBufferSizeBytes() const
```

AST · строки 323–327

```
326 Возвращает 0
```

<a id="sym-309110"></a>

## FPlatformCryptoEncryptor_AES_Base_OpenSSL::~FPlatformCryptoEncryptor_AES_Base_OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 14 · prototype

```
FPlatformCryptoEncryptor_AES_Base_OpenSSL::~FPlatformCryptoEncryptor_AES_Base_OpenSSL()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309111"></a>

## FPlatformCryptoEncryptor_AES_Base_OpenSSL::Initialize

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 33 · prototype

```
EPlatformCryptoResult FPlatformCryptoEncryptor_AES_Base_OpenSSL::Initialize(const EVP_CIPHER * Cipher,const TArrayView<const uint8> Key,const TOptional<TArrayView<const uint8>> InitializationVector)
```

[Разбор связанной реализации](symbols-0310.md#sym-309087)

Комментарий исходника

```
Initialize our encryptor with a specific Cipher, Key, and (optionally) an Initialization Vector.

@param Cipher OpenSSL Cipher to use
@param Key Key to use.  Must be the correct amount of bits for the Cipher value
@param InitializationVector Optional Initialization Vector if the Cipher requires one. Must be the correct amount of bits for the Cipher value if set
```

<a id="sym-309112"></a>

## FPlatformCryptoEncryptor_AES_Base_OpenSSL::GetCipherBlockSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 36 · prototype

```
int32 FPlatformCryptoEncryptor_AES_Base_OpenSSL::GetCipherBlockSizeBytes() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309088)

Комментарий исходника

```
~ Begin IPlatformCryptoEncryptor Interface
```

<a id="sym-309113"></a>

## FPlatformCryptoEncryptor_AES_Base_OpenSSL::GetCipherInitializationVectorSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 37 · prototype

```
int32 FPlatformCryptoEncryptor_AES_Base_OpenSSL::GetCipherInitializationVectorSizeBytes() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309089)

<a id="sym-309114"></a>

## FPlatformCryptoEncryptor_AES_Base_OpenSSL::GenerateAuthTag

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 38 · prototype

```
EPlatformCryptoResult FPlatformCryptoEncryptor_AES_Base_OpenSSL::GenerateAuthTag(const TArrayView<uint8> OutAuthTag,int32 & OutAuthTagBytesWritten) const
```

[Разбор связанной реализации](symbols-0310.md#sym-309090)

<a id="sym-309115"></a>

## FPlatformCryptoEncryptor_AES_Base_OpenSSL::Update

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 39 · prototype

```
EPlatformCryptoResult FPlatformCryptoEncryptor_AES_Base_OpenSSL::Update(const TArrayView<const uint8> Plaintext,const TArrayView<uint8> OutCiphertext,int32 & OutCiphertextBytesWritten)
```

[Разбор связанной реализации](symbols-0310.md#sym-309091)

<a id="sym-309116"></a>

## FPlatformCryptoEncryptor_AES_Base_OpenSSL::Finalize

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 40 · prototype

```
EPlatformCryptoResult FPlatformCryptoEncryptor_AES_Base_OpenSSL::Finalize(const TArrayView<uint8> OutCiphertext,int32 & OutCiphertextBytesWritten)
```

[Разбор связанной реализации](symbols-0310.md#sym-309092)

<a id="sym-309117"></a>

## FPlatformCryptoEncryptor_AES_Base_OpenSSL::Reset

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 41 · prototype

```
EPlatformCryptoResult FPlatformCryptoEncryptor_AES_Base_OpenSSL::Reset(const TArrayView<const uint8> InitializationVector)
```

[Разбор связанной реализации](symbols-0310.md#sym-309093)

<a id="sym-309118"></a>

## FPlatformCryptoEncryptor_AES_Base_OpenSSL::Reset

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 49 · prototype

```
EPlatformCryptoResult FPlatformCryptoEncryptor_AES_Base_OpenSSL::Reset()
```

[Разбор связанной реализации](symbols-0310.md#sym-309094)

Комментарий исходника

```
Resets our context, requiring Initialize to be called again before it may be used.

@return Success if our context was successfully reset, Failure otherwise
```

<a id="sym-309119"></a>

## FPlatformCryptoEncryptor_AES_Base_OpenSSL::FPlatformCryptoEncryptor_AES_Base_OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 52 · prototype

```
FPlatformCryptoEncryptor_AES_Base_OpenSSL::FPlatformCryptoEncryptor_AES_Base_OpenSSL()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309120"></a>

## FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::~FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 63 · prototype

```
FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::~FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309121"></a>

## FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::Create

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 65 · prototype

```
TUniquePtr<IPlatformCryptoEncryptor> FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::Create(const TArrayView<const uint8> Key)
```

[Разбор связанной реализации](symbols-0310.md#sym-309095)

<a id="sym-309122"></a>

## FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::GetCipherName

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 68 · prototype

```
FName FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::GetCipherName() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309096)

Комментарий исходника

```
~ Begin IPlatformCryptoEncryptor Interface
```

<a id="sym-309123"></a>

## FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::GetCipherAuthTagSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 69 · prototype

```
int32 FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::GetCipherAuthTagSizeBytes() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309099)

<a id="sym-309124"></a>

## FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::GetUpdateBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 70 · prototype

```
int32 FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::GetUpdateBufferSizeBytes(const TArrayView<const uint8> Plaintext) const
```

[Разбор связанной реализации](symbols-0310.md#sym-309097)

<a id="sym-309125"></a>

## FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::GetFinalizeBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 71 · prototype

```
int32 FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::GetFinalizeBufferSizeBytes() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309098)

<a id="sym-309126"></a>

## FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 75 · prototype

```
FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL::FPlatformCryptoEncryptor_AES_256_ECB_OpenSSL()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309127"></a>

## FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::~FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 82 · prototype

```
FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::~FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309128"></a>

## FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::Create

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 84 · prototype

```
TUniquePtr<IPlatformCryptoEncryptor> FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::Create(const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector)
```

[Разбор связанной реализации](symbols-0310.md#sym-309100)

<a id="sym-309129"></a>

## FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::GetCipherName

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 87 · prototype

```
FName FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::GetCipherName() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309101)

Комментарий исходника

```
~ Begin IPlatformCryptoEncryptor Interface
```

<a id="sym-309130"></a>

## FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::GetCipherAuthTagSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 88 · prototype

```
int32 FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::GetCipherAuthTagSizeBytes() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309104)

<a id="sym-309131"></a>

## FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::GetUpdateBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 89 · prototype

```
int32 FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::GetUpdateBufferSizeBytes(const TArrayView<const uint8> Plaintext) const
```

[Разбор связанной реализации](symbols-0310.md#sym-309102)

<a id="sym-309132"></a>

## FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::GetFinalizeBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 90 · prototype

```
int32 FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::GetFinalizeBufferSizeBytes() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309103)

<a id="sym-309133"></a>

## FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 94 · prototype

```
FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL::FPlatformCryptoEncryptor_AES_256_CBC_OpenSSL()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309134"></a>

## FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::~FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 101 · prototype

```
FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::~FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309135"></a>

## FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::Create

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 103 · prototype

```
TUniquePtr<IPlatformCryptoEncryptor> FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::Create(const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector)
```

[Разбор связанной реализации](symbols-0310.md#sym-309105)

<a id="sym-309136"></a>

## FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::GetCipherName

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 106 · prototype

```
FName FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::GetCipherName() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309106)

Комментарий исходника

```
~ Begin IPlatformCryptoEncryptor Interface
```

<a id="sym-309137"></a>

## FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::GetCipherAuthTagSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 107 · prototype

```
int32 FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::GetCipherAuthTagSizeBytes() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309107)

<a id="sym-309138"></a>

## FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::GetUpdateBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 108 · prototype

```
int32 FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::GetUpdateBufferSizeBytes(const TArrayView<const uint8> Plaintext) const
```

[Разбор связанной реализации](symbols-0310.md#sym-309108)

<a id="sym-309139"></a>

## FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::GetFinalizeBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 109 · prototype

```
int32 FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::GetFinalizeBufferSizeBytes() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309109)

<a id="sym-309140"></a>

## FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoAesEncryptorsOpenSSL.h, строка 113 · prototype

```
FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL::FPlatformCryptoEncryptor_AES_256_GCM_OpenSSL()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309141"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoContext.cpp, строка 7 · function

```
IMPLEMENT_MODULE(IPlatformCryptoContext,PlatformCryptoContext)
```

Передаёт управление FEncryptionContext::OnStartup с аргументами this. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 7–13

```
12 Вызывает FEncryptionContext::OnStartup(this)
```

<a id="sym-309142"></a>

## IPlatformCryptoContext::ShutdownModule

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoContext.cpp, строка 16 · function

```
void IPlatformCryptoContext::ShutdownModule()
```

Передаёт управление FEncryptionContext::OnShutdown с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 16–21

```
20 Вызывает FEncryptionContext::OnShutdown(this)
```

<a id="sym-309143"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoOpenSSLTypes.h, строка 12 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DECLARE_LOG_CATEGORY_EXTERN(LogPlatformCryptoOpenSSL,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-309144"></a>

## FScopedEVPContext::FScopedEVPContext

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoOpenSSLTypes.h, строка 30 · function

```
FScopedEVPContext::FScopedEVPContext()
```

AST · строки 30–33

```
30 Инициализирует — : Context(EVP_CIPHER_CTX_new())
32 Пустое тело функции.
```

<a id="sym-309145"></a>

## FScopedEVPContext::~FScopedEVPContext

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoOpenSSLTypes.h, строка 38 · function

```
FScopedEVPContext::~FScopedEVPContext()
```

Передаёт управление EVP_CIPHER_CTX_free с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает EVP_CIPHER_CTX_free(Context)
```

<a id="sym-309146"></a>

## FScopedEVPContext::Get

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoOpenSSLTypes.h, строка 46 · function

```
EVP_CIPHER_CTX * FScopedEVPContext::Get() const
```

AST · строки 46–46

```
46 Возвращает Context
```

<a id="sym-309147"></a>

## FScopedEVPContext::FScopedEVPContext

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoOpenSSLTypes.h, строка 50 · prototype

```
FScopedEVPContext::FScopedEVPContext(const FScopedEVPContext & Other)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-309148"></a>

## FScopedEVPContext::operator =

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoOpenSSLTypes.h, строка 51 · prototype

```
FScopedEVPContext & FScopedEVPContext::operator =(const FScopedEVPContext & Other)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-309149"></a>

## FScopedEVPMDContext::FScopedEVPMDContext

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoOpenSSLTypes.h, строка 68 · function

```
FScopedEVPMDContext::FScopedEVPMDContext()
```

AST · строки 68–71

```
68 Инициализирует — : Context(EVP_MD_CTX_create())
70 Пустое тело функции.
```

<a id="sym-309150"></a>

## FScopedEVPMDContext::FScopedEVPMDContext

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoOpenSSLTypes.h, строка 74 · prototype

```
FScopedEVPMDContext::FScopedEVPMDContext(FScopedEVPMDContext &)
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-309151"></a>

## FScopedEVPMDContext::operator =

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoOpenSSLTypes.h, строка 75 · prototype

```
FScopedEVPMDContext & FScopedEVPMDContext::operator =(FScopedEVPMDContext &)
```

Явное объявление · строки 75–75

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-309152"></a>

## FScopedEVPMDContext::~FScopedEVPMDContext

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoOpenSSLTypes.h, строка 80 · function

```
FScopedEVPMDContext::~FScopedEVPMDContext()
```

Передаёт управление EVP_MD_CTX_destroy с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает EVP_MD_CTX_destroy(Context)
```

<a id="sym-309153"></a>

## FScopedEVPMDContext::Get

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoOpenSSLTypes.h, строка 88 · function

```
EVP_MD_CTX * FScopedEVPMDContext::Get() const
```

AST · строки 88–88

```
88 Возвращает Context
```

<a id="sym-309154"></a>

## FScopedEvpPKeyContext::FScopedEvpPKeyContext

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoOpenSSLTypes.h, строка 103 · function

```
FScopedEvpPKeyContext::FScopedEvpPKeyContext(int KeyAlgorithm)
```

AST · строки 103–106

```
103 Инициализирует — : Context(EVP_PKEY_CTX_new_id(KeyAlgorithm, nullptr))
105 Пустое тело функции.
```

<a id="sym-309155"></a>

## FScopedEvpPKeyContext::FScopedEvpPKeyContext

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoOpenSSLTypes.h, строка 109 · prototype

```
FScopedEvpPKeyContext::FScopedEvpPKeyContext(FScopedEvpPKeyContext &)
```

Явное объявление · строки 109–109

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-309156"></a>

## FScopedEvpPKeyContext::operator =

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoOpenSSLTypes.h, строка 110 · prototype

```
FScopedEvpPKeyContext & FScopedEvpPKeyContext::operator =(FScopedEvpPKeyContext &)
```

Явное объявление · строки 110–110

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-309157"></a>

## FScopedEvpPKeyContext::~FScopedEvpPKeyContext

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoOpenSSLTypes.h, строка 115 · function

```
FScopedEvpPKeyContext::~FScopedEvpPKeyContext()
```

Передаёт управление EVP_PKEY_CTX_free с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает EVP_PKEY_CTX_free(Context)
```

<a id="sym-309158"></a>

## FScopedEvpPKeyContext::Get

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoOpenSSLTypes.h, строка 123 · function

```
EVP_PKEY_CTX * FScopedEvpPKeyContext::Get() const
```

AST · строки 123–123

```
123 Возвращает Context
```

<a id="sym-309159"></a>

## FPlatformCryptoUtilsOpenSSL::BigNumToArray

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoUtilsOpenSSL.cpp, строка 7 · function

```
void FPlatformCryptoUtilsOpenSSL::BigNumToArray(const BIGNUM * InNum,TArray<uint8> & OutBytes)
```

AST · строки 7–15

```
10 Объявляет — int32 NumBytes = BN_num_bytes(InNum);
11 Вызывает OutBytes.SetNumZeroed(NumBytes)
13 Вызывает BN_bn2bin(InNum, OutBytes.GetData())
14 Вызывает Algo::Reverse(OutBytes)
```

<a id="sym-309160"></a>

## FPlatformCryptoUtilsOpenSSL::LoadBinaryIntoBigNum

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoUtilsOpenSSL.cpp, строка 18 · function

```
void FPlatformCryptoUtilsOpenSSL::LoadBinaryIntoBigNum(const uint8 * InData,int32 InDataSize,BIGNUM * InBigNum)
```

AST · строки 18–28

```
21 Ветка препроцессора — #if USE_LEGACY_OPENSSL
22   Объявляет — TArray<uint8> Bytes(InData, InDataSize);
23   Вызывает Algo::Reverse(Bytes)
24   Вызывает BN_bin2bn(Bytes.GetData(), Bytes.Num(), InBigNum)
25   Ветка препроцессора — #else
26     Вызывает BN_lebin2bn(InData, InDataSize, InBigNum)
```

<a id="sym-309161"></a>

## FPlatformCryptoUtilsOpenSSL::BigNumToArray

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoUtilsOpenSSL.h, строка 30 · prototype

```
void FPlatformCryptoUtilsOpenSSL::BigNumToArray(const BIGNUM * InNum,TArray<uint8> & OutBytes)
```

[Разбор связанной реализации](symbols-0310.md#sym-309159)

<a id="sym-309162"></a>

## FPlatformCryptoUtilsOpenSSL::LoadBinaryIntoBigNum

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/PlatformCryptoUtilsOpenSSL.h, строка 33 · prototype

```
void FPlatformCryptoUtilsOpenSSL::LoadBinaryIntoBigNum(const uint8 * InData,int32 InDataSize,BIGNUM * InBigNum)
```

[Разбор связанной реализации](symbols-0310.md#sym-309160)

<a id="sym-309163"></a>

## FSHA256HasherOpenSSL::FSHA256HasherOpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 18 · prototype

```
FSHA256HasherOpenSSL::FSHA256HasherOpenSSL(FSHA256HasherOpenSSL &&)
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309164"></a>

## FSHA256HasherOpenSSL::operator =

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 19 · prototype

```
FSHA256HasherOpenSSL & FSHA256HasherOpenSSL::operator =(FSHA256HasherOpenSSL &&)
```

Явное объявление · строки 19–19

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-309165"></a>

## FSHA256HasherOpenSSL::Init

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 25 · prototype

```
EPlatformCryptoResult FSHA256HasherOpenSSL::Init()
```

[Разбор связанной реализации](symbols-0309.md#sym-308985)

Комментарий исходника

```
Initialize the necessary state to begin computing a message digest.
It is only necessary to call this function if the object is being used to compute multiple hashes, as the constructor will automatically call it the first time.
```

<a id="sym-309166"></a>

## FSHA256HasherOpenSSL::Update

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 32 · prototype

```
EPlatformCryptoResult FSHA256HasherOpenSSL::Update(const TArrayView<const uint8> InDataBuffer)
```

[Разбор связанной реализации](symbols-0309.md#sym-308986)

Комментарий исходника

```
Update the message digest computation with additional bytes

@param InDataBuffer Buffer pointing to the data
```

<a id="sym-309167"></a>

## FSHA256HasherOpenSSL::Finalize

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 39 · prototype

```
EPlatformCryptoResult FSHA256HasherOpenSSL::Finalize(const TArrayView<uint8> OutDataBuffer)
```

[Разбор связанной реализации](symbols-0309.md#sym-308987)

Комментарий исходника

```
Finalize the computation of the message digest. After calling this method, Init must be called again if this object is meant to be reused for hashing a new input.

@param OutDataBuffer A buffer that can hold the message digest bytes. Call GetOutputByteLength to determine the necessary size.
```

<a id="sym-309168"></a>

## FSHA256HasherOpenSSL::FSHA256HasherOpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 47 · prototype

```
FSHA256HasherOpenSSL::FSHA256HasherOpenSSL()
```

[Разбор связанной реализации](symbols-0309.md#sym-308984)

<a id="sym-309169"></a>

## FSHA256HasherOpenSSL::FSHA256HasherOpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 48 · prototype

```
FSHA256HasherOpenSSL::FSHA256HasherOpenSSL(const FSHA256HasherOpenSSL &)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-309170"></a>

## FSHA256HasherOpenSSL::operator =

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 49 · prototype

```
FSHA256HasherOpenSSL & FSHA256HasherOpenSSL::operator =(const FSHA256HasherOpenSSL &)
```

Явное объявление · строки 49–49

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-309171"></a>

## FSignerEd25519OpenSSL::FSignerEd25519OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 61 · prototype

```
FSignerEd25519OpenSSL::FSignerEd25519OpenSSL()
```

[Разбор связанной реализации](symbols-0309.md#sym-308991)

<a id="sym-309172"></a>

## FSignerEd25519OpenSSL::FSignerEd25519OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 63 · prototype

```
FSignerEd25519OpenSSL::FSignerEd25519OpenSSL(FSignerEd25519OpenSSL &&)
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309173"></a>

## FSignerEd25519OpenSSL::FSignerEd25519OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 64 · prototype

```
FSignerEd25519OpenSSL::FSignerEd25519OpenSSL(const FSignerEd25519OpenSSL &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-309174"></a>

## FSignerEd25519OpenSSL::operator =

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 65 · prototype

```
FSignerEd25519OpenSSL & FSignerEd25519OpenSSL::operator =(FSignerEd25519OpenSSL &&)
```

Явное объявление · строки 65–65

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-309175"></a>

## FSignerEd25519OpenSSL::operator =

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 66 · prototype

```
FSignerEd25519OpenSSL & FSignerEd25519OpenSSL::operator =(const FSignerEd25519OpenSSL &)
```

Явное объявление · строки 66–66

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-309176"></a>

## FSignerEd25519OpenSSL::~FSignerEd25519OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 68 · prototype

```
FSignerEd25519OpenSSL::~FSignerEd25519OpenSSL()
```

[Разбор связанной реализации](symbols-0309.md#sym-308992)

<a id="sym-309177"></a>

## FSignerEd25519OpenSSL::SetPrivateKey

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 76 · prototype

```
bool FSignerEd25519OpenSSL::SetPrivateKey(const TArrayView<const uint8> Key)
```

[Разбор связанной реализации](symbols-0309.md#sym-308994)

Комментарий исходника

```
Set private key for signing

@param Key Buffer pointing to the private key data
@return True if initialized succesfully
```

<a id="sym-309178"></a>

## FSignerEd25519OpenSSL::Sign

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 85 · prototype

```
bool FSignerEd25519OpenSSL::Sign(const TArrayView<const uint8> Message,const TArrayView<uint8> Signature)
```

[Разбор связанной реализации](symbols-0309.md#sym-308995)

Комментарий исходника

```
Signing data block

@param Message Buffer pointing to the data
@param Signature Buffer pointing to the signature
@return True if signed succesfully
```

<a id="sym-309179"></a>

## FSignerEd25519OpenSSL::IsReady

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 90 · prototype

```
bool FSignerEd25519OpenSSL::IsReady() const
```

[Разбор связанной реализации](symbols-0309.md#sym-308993)

Комментарий исходника

```
Check if signer are ready
```

<a id="sym-309180"></a>

## FVerifierEd25519OpenSSL::FVerifierEd25519OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 114 · prototype

```
FVerifierEd25519OpenSSL::FVerifierEd25519OpenSSL()
```

[Разбор связанной реализации](symbols-0309.md#sym-308996)

<a id="sym-309181"></a>

## FVerifierEd25519OpenSSL::FVerifierEd25519OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 116 · prototype

```
FVerifierEd25519OpenSSL::FVerifierEd25519OpenSSL(FVerifierEd25519OpenSSL &&)
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309182"></a>

## FVerifierEd25519OpenSSL::FVerifierEd25519OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 117 · prototype

```
FVerifierEd25519OpenSSL::FVerifierEd25519OpenSSL(const FVerifierEd25519OpenSSL &)
```

Явное объявление · строки 117–117

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-309183"></a>

## FVerifierEd25519OpenSSL::operator =

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 118 · prototype

```
FVerifierEd25519OpenSSL & FVerifierEd25519OpenSSL::operator =(FVerifierEd25519OpenSSL &&)
```

Явное объявление · строки 118–118

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-309184"></a>

## FVerifierEd25519OpenSSL::operator =

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 119 · prototype

```
FVerifierEd25519OpenSSL & FVerifierEd25519OpenSSL::operator =(const FVerifierEd25519OpenSSL &)
```

Явное объявление · строки 119–119

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-309185"></a>

## FVerifierEd25519OpenSSL::~FVerifierEd25519OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 121 · prototype

```
FVerifierEd25519OpenSSL::~FVerifierEd25519OpenSSL()
```

[Разбор связанной реализации](symbols-0309.md#sym-308997)

<a id="sym-309186"></a>

## FVerifierEd25519OpenSSL::SetPublicKey

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 129 · prototype

```
bool FVerifierEd25519OpenSSL::SetPublicKey(const TArrayView<const uint8> Key)
```

[Разбор связанной реализации](symbols-0309.md#sym-308999)

Комментарий исходника

```
Set public key for verify signature

@param Key Buffer pointing to the public key data
@return True if inited successfully
```

<a id="sym-309187"></a>

## FVerifierEd25519OpenSSL::Verify

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 138 · prototype

```
bool FVerifierEd25519OpenSSL::Verify(const TArrayView<const uint8> Message,const TArrayView<const uint8> Signature)
```

[Разбор связанной реализации](symbols-0309.md#sym-309000)

Комментарий исходника

```
Verify data block

@param Message Buffer pointing to the data
@param Signature Buffer pointing to the signature
@return True if signature are correct
```

<a id="sym-309188"></a>

## FVerifierEd25519OpenSSL::IsReady

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 143 · prototype

```
bool FVerifierEd25519OpenSSL::IsReady() const
```

[Разбор связанной реализации](symbols-0309.md#sym-308998)

Комментарий исходника

```
Check if verifier are ready
```

<a id="sym-309189"></a>

## FCryptoKeyGeneratorOpenSSL::GenerateEd25519

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 172 · prototype

```
TOptional<FCryptoKeyPair> FCryptoKeyGeneratorOpenSSL::GenerateEd25519() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309001)

Комментарий исходника

```
Generates Ed25519 key pair.

@return The structure with public/private key pair when success.
```

<a id="sym-309190"></a>

## FEncryptionContextOpenSSL::OnStartup

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 184 · function

```
void FEncryptionContextOpenSSL::OnStartup(IPlatformCryptoContext * const Context)
```

AST · строки 184–184

```
184 Пустое тело функции.
```

<a id="sym-309191"></a>

## FEncryptionContextOpenSSL::OnShutdown

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 185 · function

```
void FEncryptionContextOpenSSL::OnShutdown(IPlatformCryptoContext * const Context)
```

AST · строки 185–185

```
185 Пустое тело функции.
```

<a id="sym-309192"></a>

## FEncryptionContextOpenSSL::Encrypt_AES_256_ECB

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 187 · prototype

```
TArray<uint8> FEncryptionContextOpenSSL::Encrypt_AES_256_ECB(const TArrayView<const uint8> Plaintext,const TArrayView<const uint8> Key,EPlatformCryptoResult & OutResult)
```

[Разбор связанной реализации](symbols-0310.md#sym-309002)

<a id="sym-309193"></a>

## FEncryptionContextOpenSSL::Encrypt_AES_256_CBC

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 188 · prototype

```
TArray<uint8> FEncryptionContextOpenSSL::Encrypt_AES_256_CBC(const TArrayView<const uint8> Plaintext,const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector,EPlatformCryptoResult & OutResult)
```

[Разбор связанной реализации](symbols-0310.md#sym-309003)

<a id="sym-309194"></a>

## FEncryptionContextOpenSSL::Encrypt_AES_256_GCM

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 189 · prototype

```
TArray<uint8> FEncryptionContextOpenSSL::Encrypt_AES_256_GCM(const TArrayView<const uint8> Plaintext,const TArrayView<const uint8> Key,const TArrayView<const uint8> Nonce,TArray<uint8> & OutAuthTag,EPlatformCryptoResult & OutResult)
```

[Разбор связанной реализации](symbols-0310.md#sym-309004)

<a id="sym-309195"></a>

## FEncryptionContextOpenSSL::Decrypt_AES_256_ECB

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 191 · prototype

```
TArray<uint8> FEncryptionContextOpenSSL::Decrypt_AES_256_ECB(const TArrayView<const uint8> Ciphertext,const TArrayView<const uint8> Key,EPlatformCryptoResult & OutResult)
```

[Разбор связанной реализации](symbols-0310.md#sym-309005)

<a id="sym-309196"></a>

## FEncryptionContextOpenSSL::Decrypt_AES_256_CBC

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 192 · prototype

```
TArray<uint8> FEncryptionContextOpenSSL::Decrypt_AES_256_CBC(const TArrayView<const uint8> Ciphertext,const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector,EPlatformCryptoResult & OutResult)
```

[Разбор связанной реализации](symbols-0310.md#sym-309006)

<a id="sym-309197"></a>

## FEncryptionContextOpenSSL::Decrypt_AES_256_GCM

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 193 · prototype

```
TArray<uint8> FEncryptionContextOpenSSL::Decrypt_AES_256_GCM(const TArrayView<const uint8> Ciphertext,const TArrayView<const uint8> Key,const TArrayView<const uint8> Nonce,const TArrayView<const uint8> AuthTag,EPlatformCryptoResult & OutResult)
```

[Разбор связанной реализации](symbols-0310.md#sym-309007)

<a id="sym-309198"></a>

## FEncryptionContextOpenSSL::CreateEncryptor_AES_256_ECB

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 195 · prototype

```
TUniquePtr<IPlatformCryptoEncryptor> FEncryptionContextOpenSSL::CreateEncryptor_AES_256_ECB(const TArrayView<const uint8> Key)
```

[Разбор связанной реализации](symbols-0310.md#sym-309008)

<a id="sym-309199"></a>

## FEncryptionContextOpenSSL::CreateEncryptor_AES_256_CBC

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 196 · prototype

```
TUniquePtr<IPlatformCryptoEncryptor> FEncryptionContextOpenSSL::CreateEncryptor_AES_256_CBC(const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector)
```

[Разбор связанной реализации](symbols-0310.md#sym-309009)

<a id="sym-309200"></a>

## FEncryptionContextOpenSSL::CreateEncryptor_AES_256_GCM

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 197 · prototype

```
TUniquePtr<IPlatformCryptoEncryptor> FEncryptionContextOpenSSL::CreateEncryptor_AES_256_GCM(const TArrayView<const uint8> Key,const TArrayView<const uint8> Nonce)
```

[Разбор связанной реализации](symbols-0310.md#sym-309010)

<a id="sym-309201"></a>

## FEncryptionContextOpenSSL::CreateDecryptor_AES_256_ECB

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 199 · prototype

```
TUniquePtr<IPlatformCryptoDecryptor> FEncryptionContextOpenSSL::CreateDecryptor_AES_256_ECB(const TArrayView<const uint8> Key)
```

[Разбор связанной реализации](symbols-0310.md#sym-309011)

<a id="sym-309202"></a>

## FEncryptionContextOpenSSL::CreateDecryptor_AES_256_CBC

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 200 · prototype

```
TUniquePtr<IPlatformCryptoDecryptor> FEncryptionContextOpenSSL::CreateDecryptor_AES_256_CBC(const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector)
```

[Разбор связанной реализации](symbols-0310.md#sym-309012)

<a id="sym-309203"></a>

## FEncryptionContextOpenSSL::CreateDecryptor_AES_256_GCM

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 201 · prototype

```
TUniquePtr<IPlatformCryptoDecryptor> FEncryptionContextOpenSSL::CreateDecryptor_AES_256_GCM(const TArrayView<const uint8> Key,const TArrayView<const uint8> Nonce,const TArrayView<const uint8> AuthTag)
```

[Разбор связанной реализации](symbols-0310.md#sym-309013)

<a id="sym-309204"></a>

## FEncryptionContextOpenSSL::DigestSign_RS256

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 214 · prototype

```
bool FEncryptionContextOpenSSL::DigestSign_RS256(const TArrayView<const uint8> Message,TArray<uint8> & Signature,FRSAKeyHandle Key)
```

[Разбор связанной реализации](symbols-0310.md#sym-309014)

Комментарий исходника

```
Sign a message with RS256.

@param Message The message
@param Signature The resulting signature
@param Key Handle to the RSA key

@return Whether the sign operation was successful
```

<a id="sym-309205"></a>

## FEncryptionContextOpenSSL::DigestVerify_PS256

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 225 · prototype

```
bool FEncryptionContextOpenSSL::DigestVerify_PS256(const TArrayView<const char> Message,const TArrayView<const uint8> Signature,const TArrayView<const uint8> PKCS1Key)
```

[Разбор связанной реализации](symbols-0310.md#sym-309015)

Комментарий исходника

```
Verify a hashed PS256 message with a signature.

@param Message The hashed message
@param Signature Signature to verify with
@param PKCS1Key Handle to the RSA key in PKCS1 format

@return Whether the verify operation was successful
```

<a id="sym-309206"></a>

## FEncryptionContextOpenSSL::DigestVerify_RS256

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 236 · prototype

```
bool FEncryptionContextOpenSSL::DigestVerify_RS256(const TArrayView<const uint8> Message,const TArrayView<const uint8> Signature,FRSAKeyHandle Key)
```

[Разбор связанной реализации](symbols-0310.md#sym-309016)

Комментарий исходника

```
Verify a hashed RS256 message with a signature.

@param Message The hashed message
@param Signature Signature to verify with
@param Key Handle to the RSA key

@return Whether the verify operation was successful
```

<a id="sym-309207"></a>

## FEncryptionContextOpenSSL::GenerateKey_RSA

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 248 · prototype

```
bool FEncryptionContextOpenSSL::GenerateKey_RSA(const int32 InNumKeyBits,TArray<uint8> & OutPublicExponent,TArray<uint8> & OutPrivateExponent,TArray<uint8> & OutModulus)
```

[Разбор связанной реализации](symbols-0310.md#sym-309017)

Комментарий исходника

```
Generate an RSA key with the number of key bits.

@param InNumKeyBits Number of key bits
@param OutPublicExponent Array for the public exponent
@param OutPrivateExponent Array for the private exponent
@param OutModulus Array for the modulus

@return Whether the generate operation was successful
```

<a id="sym-309208"></a>

## FEncryptionContextOpenSSL::CreateKey_RSA

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 259 · prototype

```
FRSAKeyHandle FEncryptionContextOpenSSL::CreateKey_RSA(const TArrayView<const uint8> PublicExponent,const TArrayView<const uint8> PrivateExponent,const TArrayView<const uint8> Modulus)
```

[Разбор связанной реализации](symbols-0310.md#sym-309018)

Комментарий исходника

```
Create an RSA key from a binary public/private exponent and modulus.

@param PublicExponent Binary key public exponent
@param PrivateExponent Binary key private exponent
@param Modulus Binary key modulus

@return The created RSA key
```

<a id="sym-309209"></a>

## FEncryptionContextOpenSSL::GetPublicKey_RSA

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 268 · prototype

```
FRSAKeyHandle FEncryptionContextOpenSSL::GetPublicKey_RSA(const FStringView PemSource)
```

[Разбор связанной реализации](symbols-0310.md#sym-309019)

Комментарий исходника

```
Get the RSA public key from a PEM format string.

@param PemSource Key in PEM format (base64)

@return The RSA public key
```

<a id="sym-309210"></a>

## FEncryptionContextOpenSSL::DestroyKey_RSA

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 275 · prototype

```
void FEncryptionContextOpenSSL::DestroyKey_RSA(FRSAKeyHandle Key)
```

[Разбор связанной реализации](symbols-0310.md#sym-309020)

Комментарий исходника

```
Destroy and free the RSA key.

@param Key Handle to the key
```

<a id="sym-309211"></a>

## FEncryptionContextOpenSSL::GetKeySize_RSA

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 284 · prototype

```
int32 FEncryptionContextOpenSSL::GetKeySize_RSA(FRSAKeyHandle Key)
```

[Разбор связанной реализации](symbols-0310.md#sym-309021)

Комментарий исходника

```
Get the RSA key modulus size in bytes.

@param Key Handle to the key

@return The modulus size in bytes
```

<a id="sym-309212"></a>

## FEncryptionContextOpenSSL::GetMaxDataSize_RSA

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 293 · prototype

```
int32 FEncryptionContextOpenSSL::GetMaxDataSize_RSA(FRSAKeyHandle Key)
```

[Разбор связанной реализации](symbols-0310.md#sym-309022)

Комментарий исходника

```
Get the maximum data size.

@param Key Handle to the key

@return The maximum data size in bytes
```

<a id="sym-309213"></a>

## FEncryptionContextOpenSSL::EncryptPublic_RSA

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 304 · prototype

```
int32 FEncryptionContextOpenSSL::EncryptPublic_RSA(TArrayView<const uint8> Source,TArray<uint8> & Dest,FRSAKeyHandle Key)
```

[Разбор связанной реализации](symbols-0310.md#sym-309023)

Комментарий исходника

```
Encrypt a source with a public RSA key.

@param Source Binary source message
@param Dest Array for the encrypted data
@param Key Handle to the key

@return Number of encrypted bytes
```

<a id="sym-309214"></a>

## FEncryptionContextOpenSSL::EncryptPrivate_RSA

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 315 · prototype

```
int32 FEncryptionContextOpenSSL::EncryptPrivate_RSA(TArrayView<const uint8> Source,TArray<uint8> & Dest,FRSAKeyHandle Key)
```

[Разбор связанной реализации](symbols-0310.md#sym-309024)

Комментарий исходника

```
Encrypt a source with a private RSA key.

@param Source Binary source message
@param Dest Array for the encrypted data
@param Key Handle to the key

@return Number of encrypted bytes
```

<a id="sym-309215"></a>

## FEncryptionContextOpenSSL::DecryptPublic_RSA

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 326 · prototype

```
int32 FEncryptionContextOpenSSL::DecryptPublic_RSA(TArrayView<const uint8> Source,TArray<uint8> & Dest,FRSAKeyHandle Key)
```

[Разбор связанной реализации](symbols-0310.md#sym-309025)

Комментарий исходника

```
Decrypt a source with a public RSA key.

@param Source Binary source message
@param Dest Array for the encrypted data
@param Key Handle to the key

@return Number of decrypted bytes
```

<a id="sym-309216"></a>

## FEncryptionContextOpenSSL::DecryptPrivate_RSA

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 337 · prototype

```
int32 FEncryptionContextOpenSSL::DecryptPrivate_RSA(TArrayView<const uint8> Source,TArray<uint8> & Dest,FRSAKeyHandle Key)
```

[Разбор связанной реализации](symbols-0310.md#sym-309026)

Комментарий исходника

```
Decrypt a source with a private RSA key.

@param Source Binary source message
@param Dest Array for the encrypted data
@param Key Handle to the key

@return Number of decrypted bytes
```

<a id="sym-309217"></a>

## FEncryptionContextOpenSSL::CreateRandomBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 348 · prototype

```
EPlatformCryptoResult FEncryptionContextOpenSSL::CreateRandomBytes(const TArrayView<uint8> OutData)
```

[Разбор связанной реализации](symbols-0310.md#sym-309027)

Комментарий исходника

```
Create random bytes.

@param OutData Array for the random bytes

@return The platform crypto result enum
```

<a id="sym-309218"></a>

## FEncryptionContextOpenSSL::CreatePseudoRandomBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 357 · prototype

```
EPlatformCryptoResult FEncryptionContextOpenSSL::CreatePseudoRandomBytes(const TArrayView<uint8> OutData)
```

[Разбор связанной реализации](symbols-0310.md#sym-309028)

Комментарий исходника

```
Create pseudo random bytes.

@param OutData Array for the pseudo random bytes

@return The platform crypto result enum
```

<a id="sym-309219"></a>

## FEncryptionContextOpenSSL::CreateSHA256Hasher

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 366 · prototype

```
FSHA256Hasher FEncryptionContextOpenSSL::CreateSHA256Hasher()
```

[Разбор связанной реализации](symbols-0310.md#sym-309029)

Комментарий исходника

```
Create a new SHA256 hasher.

@return Reference to the hasher
```

<a id="sym-309220"></a>

## FEncryptionContextOpenSSL::CalcSHA256

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/EncryptionContextOpenSSL.h, строка 376 · prototype

```
bool FEncryptionContextOpenSSL::CalcSHA256(const TArrayView<const uint8> Source,TArray<uint8> & OutHash)
```

[Разбор связанной реализации](symbols-0310.md#sym-309030)

Комментарий исходника

```
Calculate the SHA256 hash of a message.

@param Source Binary source data  
@param OutHash Array to store the hash in

@return Whether the hash operation was successful
```

<a id="sym-309221"></a>

## IPlatformCryptoContext::StartupModule

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/IPlatformCryptoContext.h, строка 17 · prototype

```
void IPlatformCryptoContext::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-309222"></a>

## IPlatformCryptoContext::ShutdownModule

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/IPlatformCryptoContext.h, строка 18 · prototype

```
void IPlatformCryptoContext::ShutdownModule()
```

[Разбор связанной реализации](symbols-0310.md#sym-309142)

<a id="sym-309223"></a>

## IPlatformCryptoContext::Get

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/IPlatformCryptoContext.h, строка 26 · function

```
IPlatformCryptoContext & IPlatformCryptoContext::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked< IPlatformCryptoContext >( "PlatformCryptoContext" )
```

<a id="sym-309224"></a>

## IPlatformCryptoContext::IsAvailable

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/IPlatformCryptoContext.h, строка 36 · function

```
bool IPlatformCryptoContext::IsAvailable()
```

AST · строки 36–39

```
38 Возвращает FModuleManager::Get().IsModuleLoaded( "PlatformCryptoContext" )
```

<a id="sym-309225"></a>

## IPlatformCryptoContext::SetUserData

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/IPlatformCryptoContext.h, строка 45 · function

```
void IPlatformCryptoContext::SetUserData(TSharedPtr<T> & InUserData)
```

AST · строки 45–49

```
47 Объявляет — FRWScopeLock Lock(UserDataLock, SLT_Write);
48 Записывает в UserData значение StaticCastSharedPtr<void>(InUserData)
```

<a id="sym-309226"></a>

## IPlatformCryptoContext::GetUserData

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Public/IPlatformCryptoContext.h, строка 52 · function

```
TSharedPtr<T> IPlatformCryptoContext::GetUserData() const
```

AST · строки 52–56

```
54 Объявляет — FRWScopeLock Lock(UserDataLock, SLT_ReadOnly);
55 Возвращает StaticCastSharedPtr<T>(UserData)
```

<a id="sym-309227"></a>

## FPlatformCryptoTypesModule::StartupModule

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Private/PlatformCryptoTypes.cpp, строка 9 · function

```
void FPlatformCryptoTypesModule::StartupModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-309228"></a>

## FPlatformCryptoTypesModule::ShutdownModule

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Private/PlatformCryptoTypes.cpp, строка 13 · function

```
void FPlatformCryptoTypesModule::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-309229"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Private/PlatformCryptoTypes.cpp, строка 18 · function

```
IMPLEMENT_MODULE(FPlatformCryptoTypesModule,PlatformCryptoTypes)
```

Передаёт управление check с аргументами InBlockSize > 0. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 18–24

```
23 Вызывает check(InBlockSize > 0)
```

<a id="sym-309230"></a>

## FAESBlockEncryptionHelper::Update

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Private/PlatformCryptoTypes.cpp, строка 26 · function

```
EPlatformCryptoResult FAESBlockEncryptionHelper::Update(const TArrayView<const uint8> InDataBuffer,const TFunctionRef<FBlockHandlerFunctionSignature> & UpdateHandlingFunction,const TArrayView<uint8> OutDataBuffer,int32 & OutBytesWritten)
```

AST · строки 26–102

```
28 Записывает в OutBytesWritten значение 0
31 Если (LeftoverDataBuffer.Num() + InDataBuffer.Num() <= BlockSize)
34   Вызывает LeftoverDataBuffer.Append(InDataBuffer.GetData(), InDataBuffer.Num())
35   Возвращает EPlatformCryptoResult::Success
39 Объявляет — TArrayView<const uint8> PlaintextLeftToProcess = InDataBuffer;
40 Объявляет — TArrayView<uint8> OutDataBufferAvailable = OutDataBuffer;
43 Если (LeftoverDataBuffer.Num() > 0)
45   Объявляет — const int32 AmountToTake = BlockSize - LeftoverDataBuffer.Num();
46   Вызывает check(AmountToTake >= 0)
48   Если (AmountToTake > 0)
51     Вызывает LeftoverDataBuffer.Append(PlaintextLeftToProcess.GetData(), AmountToTake)
54     Записывает в PlaintextLeftToProcess значение TArrayView<const uint8>(PlaintextLeftToProcess.GetData() + AmountToTake, PlaintextLeftToProcess.Num() - AmountToTake)
57   Объявляет — int32 BytesWritten = 0;
58   Объявляет — const EPlatformCryptoResult UpdateResult = UpdateHandlingFunction(LeftoverDataBuffer, OutDataBufferAvailable, BytesWritten);
59   Если (UpdateResult != EPlatformCryptoResult::Success)
61     Возвращает UpdateResult
65   Записывает в OutDataBufferAvailable значение TArrayView<uint8>(OutDataBufferAvailable.GetData() + BytesWritten, OutDataBufferAvailable.Num() - BytesWritten)
68   Обновляет OutBytesWritten операцией += с BytesWritten
71   Вызывает LeftoverDataBuffer.Reset()
75 Цикл с условием — while (PlaintextLeftToProcess.Num() > BlockSize)
77   Вызывает check(OutDataBufferAvailable.Num() >= BlockSize)
79   Объявляет — int32 BytesWritten = 0;
80   Объявляет — const EPlatformCryptoResult UpdateResult = UpdateHandlingFunction(TArrayView<const uint8>(PlaintextLeftToProcess.GetData(), BlockSize), OutDataBufferAvailable, BytesWritten);
81   Если (UpdateResult != EPlatformCryptoResult::Success)
83     Возвращает UpdateResult
86   Обновляет OutBytesWritten операцией += с BytesWritten
89   Записывает в PlaintextLeftToProcess значение TArrayView<const uint8>(PlaintextLeftToProcess.GetData() + BytesWritten, PlaintextLeftToProcess.Num() - BytesWritten)
92   Записывает в OutDataBufferAvailable значение TArrayView<uint8>(OutDataBufferAvailable.GetData() + BytesWritten, OutDataBufferAvailable.Num() - BytesWritten)
96 Если (PlaintextLeftToProcess.Num() > 0)
98   Вызывает LeftoverDataBuffer.Append(PlaintextLeftToProcess.GetData(), PlaintextLeftToProcess.Num())
101 Возвращает EPlatformCryptoResult::Success
```

<a id="sym-309231"></a>

## FAESBlockEncryptionHelper::Finalize

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Private/PlatformCryptoTypes.cpp, строка 104 · function

```
EPlatformCryptoResult FAESBlockEncryptionHelper::Finalize(const TFunctionRef<FBlockHandlerFunctionSignature> & FinalizeHandlingFunction,const TArrayView<uint8> OutDataBuffer,int32 & OutBytesWritten)
```

AST · строки 104–128

```
106 Записывает в OutBytesWritten значение 0
110 Если (LeftoverDataBuffer.Num() > 0)
113   Объявляет — int32 BytesWritten = 0;
114   Объявляет — EPlatformCryptoResult FinalResult = FinalizeHandlingFunction(LeftoverDataBuffer, OutDataBuffer, BytesWritten);
115   Если (FinalResult != EPlatformCryptoResult::Success)
117     Возвращает FinalResult
121   Обновляет OutBytesWritten операцией += с BytesWritten
124   Вызывает LeftoverDataBuffer.Reset()
127 Возвращает EPlatformCryptoResult::Success
```

<a id="sym-309232"></a>

## IPlatformCryptoEncryptor::~IPlatformCryptoEncryptor

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Public/PlatformCryptoTypes.h, строка 33 · prototype

```
IPlatformCryptoEncryptor::~IPlatformCryptoEncryptor()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309233"></a>

## IPlatformCryptoEncryptor::GetCipherName

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Public/PlatformCryptoTypes.h, строка 40 · prototype

```
FName IPlatformCryptoEncryptor::GetCipherName() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309234"></a>

## IPlatformCryptoEncryptor::GetCipherBlockSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Public/PlatformCryptoTypes.h, строка 47 · prototype

```
int32 IPlatformCryptoEncryptor::GetCipherBlockSizeBytes() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309235"></a>

## IPlatformCryptoEncryptor::GetCipherInitializationVectorSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Public/PlatformCryptoTypes.h, строка 54 · prototype

```
int32 IPlatformCryptoEncryptor::GetCipherInitializationVectorSizeBytes() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309236"></a>

## IPlatformCryptoEncryptor::GetCipherAuthTagSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Public/PlatformCryptoTypes.h, строка 61 · prototype

```
int32 IPlatformCryptoEncryptor::GetCipherAuthTagSizeBytes() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309237"></a>

## IPlatformCryptoEncryptor::GenerateAuthTag

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Public/PlatformCryptoTypes.h, строка 70 · prototype

```
EPlatformCryptoResult IPlatformCryptoEncryptor::GenerateAuthTag(const TArrayView<uint8> OutAuthTag,int32 & OutAuthTagBytesWritten) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309238"></a>

## IPlatformCryptoEncryptor::GetUpdateBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Public/PlatformCryptoTypes.h, строка 78 · prototype

```
int32 IPlatformCryptoEncryptor::GetUpdateBufferSizeBytes(const TArrayView<const uint8> Plaintext) const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309239"></a>

## IPlatformCryptoEncryptor::Update

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Public/PlatformCryptoTypes.h, строка 89 · prototype

```
EPlatformCryptoResult IPlatformCryptoEncryptor::Update(const TArrayView<const uint8> Plaintext,const TArrayView<uint8> OutCiphertext,int32 & OutCiphertextBytesWritten)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309240"></a>

## IPlatformCryptoEncryptor::GetFinalizeBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Public/PlatformCryptoTypes.h, строка 96 · prototype

```
int32 IPlatformCryptoEncryptor::GetFinalizeBufferSizeBytes() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309241"></a>

## IPlatformCryptoEncryptor::Finalize

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Public/PlatformCryptoTypes.h, строка 106 · prototype

```
EPlatformCryptoResult IPlatformCryptoEncryptor::Finalize(const TArrayView<uint8> OutCiphertext,int32 & OutCiphertextBytesWritten)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309242"></a>

## IPlatformCryptoEncryptor::Reset

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Public/PlatformCryptoTypes.h, строка 114 · prototype

```
EPlatformCryptoResult IPlatformCryptoEncryptor::Reset(const TArrayView<const uint8> InitializationVector)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309243"></a>

## IPlatformCryptoDecryptor::~IPlatformCryptoDecryptor

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Public/PlatformCryptoTypes.h, строка 127 · prototype

```
IPlatformCryptoDecryptor::~IPlatformCryptoDecryptor()
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309244"></a>

## IPlatformCryptoDecryptor::GetCipherName

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Public/PlatformCryptoTypes.h, строка 134 · prototype

```
FName IPlatformCryptoDecryptor::GetCipherName() const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309245"></a>

## IPlatformCryptoDecryptor::GetCipherBlockSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Public/PlatformCryptoTypes.h, строка 141 · prototype

```
int32 IPlatformCryptoDecryptor::GetCipherBlockSizeBytes() const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309246"></a>

## IPlatformCryptoDecryptor::GetCipherInitializationVectorSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Public/PlatformCryptoTypes.h, строка 148 · prototype

```
int32 IPlatformCryptoDecryptor::GetCipherInitializationVectorSizeBytes() const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309247"></a>

## IPlatformCryptoDecryptor::GetCipherAuthTagSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Public/PlatformCryptoTypes.h, строка 155 · prototype

```
int32 IPlatformCryptoDecryptor::GetCipherAuthTagSizeBytes() const
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309248"></a>

## IPlatformCryptoDecryptor::SetAuthTag

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Public/PlatformCryptoTypes.h, строка 162 · prototype

```
EPlatformCryptoResult IPlatformCryptoDecryptor::SetAuthTag(const TArrayView<const uint8> AuthTag)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309249"></a>

## IPlatformCryptoDecryptor::GetUpdateBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Public/PlatformCryptoTypes.h, строка 170 · prototype

```
int32 IPlatformCryptoDecryptor::GetUpdateBufferSizeBytes(const TArrayView<const uint8> Ciphertext) const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309250"></a>

## IPlatformCryptoDecryptor::Update

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Public/PlatformCryptoTypes.h, строка 181 · prototype

```
EPlatformCryptoResult IPlatformCryptoDecryptor::Update(const TArrayView<const uint8> Ciphertext,const TArrayView<uint8> OutPlaintext,int32 & OutPlaintextBytesWritten)
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309251"></a>

## IPlatformCryptoDecryptor::GetFinalizeBufferSizeBytes

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Public/PlatformCryptoTypes.h, строка 188 · prototype

```
int32 IPlatformCryptoDecryptor::GetFinalizeBufferSizeBytes() const
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309252"></a>

## IPlatformCryptoDecryptor::Finalize

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Public/PlatformCryptoTypes.h, строка 198 · prototype

```
EPlatformCryptoResult IPlatformCryptoDecryptor::Finalize(const TArrayView<uint8> OutPlaintext,int32 & OutPlaintextBytesWritten)
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309253"></a>

## IPlatformCryptoDecryptor::Reset

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Public/PlatformCryptoTypes.h, строка 206 · prototype

```
EPlatformCryptoResult IPlatformCryptoDecryptor::Reset(const TArrayView<const uint8> InitializationVector)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309254"></a>

## FAESBlockEncryptionHelper::FAESBlockEncryptionHelper

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Public/PlatformCryptoTypes.h, строка 216 · prototype

```
UE_API FAESBlockEncryptionHelper::FAESBlockEncryptionHelper(const int32 BlockSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-309255"></a>

## FAESBlockEncryptionHelper::Update

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Public/PlatformCryptoTypes.h, строка 229 · prototype

```
UE_API EPlatformCryptoResult FAESBlockEncryptionHelper::Update(const TArrayView<const uint8> InDataBuffer,const TFunctionRef<FBlockHandlerFunctionSignature> & UpdateHandlingFunction,const TArrayView<uint8> OutDataBuffer,int32 & OutBytesWritten)
```

[Разбор связанной реализации](symbols-0310.md#sym-309230)

Комментарий исходника

```
Add text to potentialy be processed by the UpdateHandlingFunction. If there is not enough text, the UpdateHandlingFunction may not be called.

@param InDataBuffer Buffer pointing to the data that needs to be encrypted/decrypted
@param UpdateHandlingFunction A function that can encrypt/decrypt a complete block of text
@param OutDataBuffer A buffer that can hold the complete encrypted/decrypted data from UpdateHandlingFunction
@param OutBytesWritten The amount of bytes written to OutDataBuffer
@return Success if the data could be successfully processed, or Failure otherwise.
```

<a id="sym-309256"></a>

## FAESBlockEncryptionHelper::Finalize

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoTypes/Public/PlatformCryptoTypes.h, строка 239 · prototype

```
UE_API EPlatformCryptoResult FAESBlockEncryptionHelper::Finalize(const TFunctionRef<FBlockHandlerFunctionSignature> & FinalizeHandlingFunction,const TArrayView<uint8> OutDataBuffer,int32 & OutBytesWritten)
```

[Разбор связанной реализации](symbols-0310.md#sym-309231)

Комментарий исходника

```
Process any remaining block of text that was previously sent to Update. If there are no blocks remaining, the FinalizeHandlingFunction may not be called.

@param FinalizeHandlingFunction A function that can encrypt/decrypt a complete block of text
@param OutDataBuffer A buffer that can hold the complete encrypted/decrypted data from FinalizeHandlingFunction
@param OutBytesWritten The amount of bytes written to OutDataBuffer
@return Success if the data could be successfully processed, or Failure otherwise.
```

<a id="sym-309257"></a>

## FGenericPlatformDLC::InitializeAsync

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLC.cpp, строка 9 · function

```
bool FGenericPlatformDLC::InitializeAsync()
```

AST · строки 9–37

```
11 Объявляет — bool bShouldStart = false;
13 Объявляет — FScopeLock Lock(&InitLock);
14 Если (InitState.load(std::memory_order_relaxed) == EInitState::NotStarted)
16   Вызывает InitState.store(EInitState::InProgress, std::memory_order_relaxed)
17   Записывает в bShouldStart значение true
21 Если (bShouldStart)
23   Если (IsInGameThread())
25     Вызывает BeginInitializeInternal()
27   Иначе
29     Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this]() { BeginInitializeInternal(); })
34   Возвращает true
36 Возвращает false
```

<a id="sym-309258"></a>

## FGenericPlatformDLC::InitializeAsync::__anond4010cb40102

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLC.cpp, строка 30 · function

```
FGenericPlatformDLC::InitializeAsync::__anond4010cb40102()
```

Лямбда AST · строки 30–32

```
29 Захват лямбды — [this]
31 Вызывает BeginInitializeInternal()
```

<a id="sym-309259"></a>

## FGenericPlatformDLC::RegisterInitializationCallback

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLC.cpp, строка 40 · function

```
void FGenericPlatformDLC::RegisterInitializationCallback(TFunction<void ()> Callback)
```

AST · строки 40–58

```
42 Вызывает check(Callback)
44 Объявляет — bool bAlreadyComplete;
46 Объявляет — FScopeLock Lock(&InitLock);
47 Записывает в bAlreadyComplete значение (InitState.load(std::memory_order_relaxed) == EInitState::Complete)
48 Если (!bAlreadyComplete)
50   Вызывает PendingInitCallbacks.Add(MoveTemp(Callback))
54 Если (bAlreadyComplete)
56   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, MoveTemp(Callback))
```

<a id="sym-309260"></a>

## FGenericPlatformDLC::EndInitializeInternal

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLC.cpp, строка 61 · function

```
void FGenericPlatformDLC::EndInitializeInternal()
```

AST · строки 61–78

```
63 Объявляет — TArray<TFunction<void()>> InitCallbacks;
65 Объявляет — FScopeLock Lock(&InitLock);
66 Вызывает check(InitState.load(std::memory_order_relaxed) == EInitState::InProgress)
68 Вызывает InitState.store(EInitState::Complete, std::memory_order_release)
69 Записывает в InitCallbacks значение MoveTemp(PendingInitCallbacks)
72 Перебор — for (TFunction<void()>& InitCallback : InitCallbacks)
74   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, MoveTemp(InitCallback))
77 Вызывает UE_LOG(LogPlatformDLC, Log, TEXT("Initialization complete"))
```

<a id="sym-309261"></a>

## FGenericPlatformDLC::Shutdown

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLC.cpp, строка 81 · function

```
void FGenericPlatformDLC::Shutdown()
```

AST · строки 81–86

```
83 Объявляет — FScopeLock Lock(&InitLock);
84 Вызывает InitState.store(EInitState::NotStarted, std::memory_order_relaxed)
85 Вызывает PendingInitCallbacks.Empty()
```

<a id="sym-309262"></a>

## FGenericPlatformDLC::PostNotification

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLC.cpp, строка 89 · function

```
void FGenericPlatformDLC::PostNotification(FName DLCName,ENotification Notification,bool bSuccess)
```

AST · строки 89–96

```
91 Вызывает UE_LOGF(LogPlatformDLC, Log, "PostNotification %ls: %ls %ls", *DLCName.ToString(), *LexToString(Notification), *LexToString(bSuccess))
92 Вызывает ExecuteOnGameThread( UE_SOURCE_LOCATION, [this, DLCName, Notification, bSuccess] { NotificationDelegate.Broadcast(DLCName, Notification, bSuccess); })
```

<a id="sym-309263"></a>

## FGenericPlatformDLC::PostNotification::__anond4010cb40202

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLC.cpp, строка 93 · function

```
FGenericPlatformDLC::PostNotification::__anond4010cb40202
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — [this, DLCName, Notification, bSuccess]
94 Вызывает NotificationDelegate.Broadcast(DLCName, Notification, bSuccess)
```

<a id="sym-309264"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCModule.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogPlatformDLC)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-309265"></a>

## FPlatformDLCModule::StartupModule

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCModule.cpp, строка 19 · function

```
void FPlatformDLCModule::StartupModule()
```

AST · строки 19–22

```
21 Записывает в PlatformDLCFile значение IPlatformDLCPlatformFile::Construct()
```

<a id="sym-309266"></a>

## FPlatformDLCModule::ShutdownModule

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCModule.cpp, строка 24 · function

```
void FPlatformDLCModule::ShutdownModule()
```

AST · строки 24–32

```
27 Вызывает UnregisterForNotifications()
30 Вызывает UnregisterPlatformFile()
31 Вызывает PlatformDLCFile.Reset()
```

<a id="sym-309267"></a>

## FPlatformDLCModule::GetPlatformDLC

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCModule.cpp, строка 34 · function

```
TSharedPtr<IPlatformDLC> FPlatformDLCModule::GetPlatformDLC()
```

AST · строки 34–54

```
36 Если (!bHasTried)
39   Объявляет — FString DefaultModule;
40   Если (GConfig->GetString(IPlatformDLC::ConfigSectionName, TEXT("DefaultModule"), DefaultModule, GEngineIni) && !DefaultModule.IsEmpty())
42     Объявляет — IPlatformDLCFactoryModule* PlatformDLCFactory = FModuleManager::LoadModulePtr<IPlatformDLCFactoryModule>(*DefaultModule);
43     Если (PlatformDLCFactory != nullptr)
45       Записывает в PlatformDLC значение PlatformDLCFactory->GetPlatformDLC()
46       Вызывает RegisterForNotifications()
50   Записывает в bHasTried значение true
53 Возвращает PlatformDLC.Pin()
```

<a id="sym-309268"></a>

## FPlatformDLCModule::GetPlatformFile

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCModule.cpp, строка 56 · function

```
IPlatformFile * FPlatformDLCModule::GetPlatformFile()
```

AST · строки 56–60

```
58 Вызывает check(PlatformDLCFile.IsValid())
59 Возвращает PlatformDLCFile.Get()
```

<a id="sym-309269"></a>

## FPlatformDLCModule::RegisterPlatformFile

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCModule.cpp, строка 64 · function

```
void FPlatformDLCModule::RegisterPlatformFile()
```

AST · строки 64–68

```
66 Вызывает verify(PlatformDLCFile->Initialize(&FPlatformFileManager::Get().GetPlatformFile(), nullptr))
67 Вызывает FPlatformFileManager::Get().SetPlatformFile(*PlatformDLCFile)
```

<a id="sym-309270"></a>

## FPlatformDLCModule::UnregisterPlatformFile

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCModule.cpp, строка 70 · function

```
void FPlatformDLCModule::UnregisterPlatformFile()
```

AST · строки 70–76

```
72 Если (FPlatformFileManager::Get().FindPlatformFile(PlatformDLCFile->GetName()))
74   Вызывает FPlatformFileManager::Get().RemovePlatformFile(PlatformDLCFile.Get())
```

<a id="sym-309271"></a>

## FPlatformDLCModule::RegisterForNotifications

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCModule.cpp, строка 79 · function

```
void FPlatformDLCModule::RegisterForNotifications()
```

AST · строки 79–88

```
81 Вызывает check(!NotificationDelegate.IsValid())
83 Объявляет — TSharedPtr<IPlatformDLC> PlatformDLCStrong = PlatformDLC.Pin();
84 Если (PlatformDLCStrong.IsValid())
86   Записывает в NotificationDelegate значение PlatformDLCStrong->OnNotification().AddRaw(this, &FPlatformDLCModule::OnNotification )
```

<a id="sym-309272"></a>

## FPlatformDLCModule::UnregisterForNotifications

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCModule.cpp, строка 90 · function

```
void FPlatformDLCModule::UnregisterForNotifications()
```

AST · строки 90–98

```
92 Объявляет — TSharedPtr<IPlatformDLC> PlatformDLCStrong = PlatformDLC.Pin();
93 Если (PlatformDLCStrong.IsValid())
95   Вызывает PlatformDLCStrong->OnNotification().Remove(NotificationDelegate)
97 Вызывает NotificationDelegate.Reset()
```

<a id="sym-309273"></a>

## FPlatformDLCModule::OnNotification

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCModule.cpp, строка 100 · function

```
void FPlatformDLCModule::OnNotification(FName DLCName,IPlatformDLC::ENotification Notification,bool bSuccess)
```

AST · строки 100–128

```
102 Вызывает check(IsInGameThread())
104 Если (Notification == IPlatformDLC::ENotification::Mounted && bSuccess)
106   Объявляет — TSharedPtr<IPlatformDLC> PlatformDLCStrong = PlatformDLC.Pin();
107   Если (PlatformDLCStrong.IsValid())
109     Объявляет — FString MountPoint = PlatformDLCStrong->GetRootDirectory(DLCName);
111     Объявляет — bool bHasMountPoints = PlatformDLCFile->HasMountPoints();
112     Вызывает PlatformDLCFile->AddMountPoint(DLCName, MountPoint)
113     Если (!bHasMountPoints && PlatformDLCFile->HasMountPoints())
115       Вызывает RegisterPlatformFile()
119 Иначе
119   Если (Notification == IPlatformDLC::ENotification::Unmounted)
121     Объявляет — bool bHasMountPoints = PlatformDLCFile->HasMountPoints();
122     Вызывает PlatformDLCFile->RemoveMountPoint(DLCName)
123     Если (bHasMountPoints && !PlatformDLCFile->HasMountPoints())
125       Вызывает UnregisterPlatformFile()
```

<a id="sym-309274"></a>

## __anon4fa2943a0102

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCModule.cpp, строка 143 · function

```
__anon4fa2943a0102(const TArray<FString>& Args )
```

Лямбда AST · строки 143–150

```
142 Захват лямбды — []
144 Объявляет — TSharedPtr<IPlatformDLC> PlatformDLC = IPlatformDLCModule::Get().GetPlatformDLC();
145 Если ( PlatformDLC.IsValid() && Args.Num() > 0)
147   Объявляет — bool bResult = PlatformDLC->Mount(FName(Args[0]));
148   Вызывает UE_LOGF(LogPlatformDLC, Log, "DLC Mount(%ls) returned %ls", *Args[0], *LexToString(bResult) )
```

<a id="sym-309275"></a>

## __anon4fa2943a0202

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCModule.cpp, строка 157 · function

```
__anon4fa2943a0202(const TArray<FString>& Args )
```

Лямбда AST · строки 157–164

```
156 Захват лямбды — []
158 Объявляет — TSharedPtr<IPlatformDLC> PlatformDLC = IPlatformDLCModule::Get().GetPlatformDLC();
159 Если ( PlatformDLC.IsValid() && Args.Num() > 0)
161   Объявляет — bool bResult = PlatformDLC->Unmount(FName(Args[0]));
162   Вызывает UE_LOGF(LogPlatformDLC, Log, "DLC Unmount(%ls) returned %ls", *Args[0], *LexToString(bResult) )
```

<a id="sym-309276"></a>

## __anon4fa2943a0302

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCModule.cpp, строка 171 · function

```
__anon4fa2943a0302(const TArray<FString>& Args )
```

Лямбда AST · строки 171–178

```
170 Захват лямбды — []
172 Объявляет — TSharedPtr<IPlatformDLC> PlatformDLC = IPlatformDLCModule::Get().GetPlatformDLC();
173 Если ( PlatformDLC.IsValid() && Args.Num() > 0)
175   Объявляет — bool bResult = PlatformDLC->Download(FName(Args[0]));
176   Вызывает UE_LOGF(LogPlatformDLC, Log, "DLC Download(%ls) returned %ls", *Args[0], *LexToString(bResult) )
```

<a id="sym-309277"></a>

## __anon4fa2943a0402

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCModule.cpp, строка 185 · function

```
__anon4fa2943a0402(const TArray<FString>& Args )
```

Лямбда AST · строки 185–192

```
184 Захват лямбды — []
186 Объявляет — TSharedPtr<IPlatformDLC> PlatformDLC = IPlatformDLCModule::Get().GetPlatformDLC();
187 Если ( PlatformDLC.IsValid() && Args.Num() > 0)
189   Объявляет — bool bResult = PlatformDLC->Uninstall(FName(Args[0]));
190   Вызывает UE_LOGF(LogPlatformDLC, Log, "Uninstal(%ls) returned %ls", *Args[0], *LexToString(bResult) )
```

<a id="sym-309278"></a>

## __anon4fa2943a0502

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCModule.cpp, строка 199 · function

```
__anon4fa2943a0502(const TArray<FString>& Args )
```

Лямбда AST · строки 199–233

```
198 Захват лямбды — []
200 Объявляет — TSharedPtr<IPlatformDLC> PlatformDLC = IPlatformDLCModule::Get().GetPlatformDLC();
201 Если ( PlatformDLC.IsValid() && Args.Num() > 0)
203   Объявляет — FName DLCName = FName(Args[0]);
204   Если (PlatformDLC->GetState(DLCName) == IPlatformDLC::EState::Mounted)
206     Объявляет — FString MountPath = PlatformDLC->GetRootDirectory(DLCName);
207     Если (!MountPath.IsEmpty())
209       Вызывает UE_LOGF(LogPlatformDLC, Log, "All Files For DLC '%ls' in Mount Point '%ls'", *Args[0], *MountPath)
211       Операция — class FDumpFileVistor : public IPlatformFile::FDirectoryVisitor { public: virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) override { UE_CLOGF(!bIsDirectory, LogPlatformDLC, Log, "%ls", FilenameOrDirectory); return true; } }
220       Объявляет — FDumpFileVistor Visitor;
221       Вызывает IPlatformFile::GetPlatformPhysical().IterateDirectoryRecursively(*MountPath, Visitor)
223     Иначе
225       Вызывает UE_LOGF(LogPlatformDLC, Error, "DLC '%ls' has no file system mount point", *Args[0])
228   Иначе
230     Вызывает UE_LOGF(LogPlatformDLC, Error, "DLC '%ls' is not mounted", *Args[0])
```

<a id="sym-309279"></a>

## __anon4fa2943a0502::FDumpFileVistor::Visit

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCModule.cpp, строка 214 · function

```
bool __anon4fa2943a0502::FDumpFileVistor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 214–218

```
216 Вызывает UE_CLOGF(!bIsDirectory, LogPlatformDLC, Log, "%ls", FilenameOrDirectory)
217 Возвращает true
```

<a id="sym-309280"></a>

## __anon4fa2943a0602

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCModule.cpp, строка 241 · function

```
__anon4fa2943a0602()
```

Лямбда AST · строки 241–252

```
240 Захват лямбды — []
242 Объявляет — TSharedPtr<IPlatformDLC> PlatformDLC = IPlatformDLCModule::Get().GetPlatformDLC();
243 Если ( PlatformDLC.IsValid())
245   Объявляет — TArray<FName> DLCNames = PlatformDLC->GetAllDLCNames();
246   Вызывает UE_LOGF(LogPlatformDLC, Log, "%d DLCs", DLCNames.Num() )
247   Перебор — for (const FName& DLCName : DLCNames)
249     Вызывает UE_LOGF(LogPlatformDLC, Log, "    %-32ls State:%-12ls Entitled:%-5ls StoreId:%ls", *DLCName.ToString(), *LexToString(PlatformDLC->GetState(DLCName)), *LexToString(PlatformDLC->HasEntitlement(DLCName)), *PlatformDLC->GetStoreId(DLCName) )
```

<a id="sym-309281"></a>

## LexToString

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCModule.cpp, строка 258 · function

```
FString LexToString(IPlatformDLC::EState State)
```

AST · строки 258–271

```
260 Выбор ветви — switch (State)
262   Ветка IPlatformDLC::EState::NotInstalled
262     Возвращает TEXT("NotInstalled")
263   Ветка IPlatformDLC::EState::Downloading
263     Возвращает TEXT("Downloading")
264   Ветка IPlatformDLC::EState::Downloaded
264     Возвращает TEXT("Downloaded")
265   Ветка IPlatformDLC::EState::Mounting
265     Возвращает TEXT("Mounting")
266   Ветка IPlatformDLC::EState::Mounted
266     Возвращает TEXT("Mounted")
267   Ветка IPlatformDLC::EState::Unmounting
267     Возвращает TEXT("Unmounting")
268   Ветка IPlatformDLC::EState::Uninstalling
268     Возвращает TEXT("Uninstalling")
269   Ветка default
269     Возвращает TEXT("Invalid")
```

<a id="sym-309282"></a>

## LexToString

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCModule.cpp, строка 273 · function

```
FString LexToString(IPlatformDLC::ENotification Notification)
```

AST · строки 273–284

```
275 Выбор ветви — switch (Notification)
277   Ветка IPlatformDLC::ENotification::Entitlement
277     Возвращает TEXT("Entitlement")
278   Ветка IPlatformDLC::ENotification::Mounted
278     Возвращает TEXT("Mounted")
279   Ветка IPlatformDLC::ENotification::Unmounted
279     Возвращает TEXT("Unmounted")
280   Ветка IPlatformDLC::ENotification::Downloaded
280     Возвращает TEXT("Downloaded")
281   Ветка IPlatformDLC::ENotification::Uninstalled
281     Возвращает TEXT("Uninstalled")
282   Ветка default
282     Возвращает TEXT("Invalid")
```

<a id="sym-309283"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCModule.cpp, строка 287 · prototype

```
IMPLEMENT_MODULE(FPlatformDLCModule,PlatformDLC)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-309284"></a>

## UE::PlatformDLC::Private::FDLCFileDirectoryVisitorBase::~FDLCFileDirectoryVisitorBase

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 25 · prototype

```
UE::PlatformDLC::Private::FDLCFileDirectoryVisitorBase::~FDLCFileDirectoryVisitorBase()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309285"></a>

## UE::PlatformDLC::Private::FDLCFileDirectoryVisitorBase::ShouldVisitLeafPathname

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 26 · prototype

```
bool UE::PlatformDLC::Private::FDLCFileDirectoryVisitorBase::ShouldVisitLeafPathname(FStringView LeafPathname)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309286"></a>

## UE::PlatformDLC::Private::FDLCFileDirectoryVisitorBase::Visit

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 27 · prototype

```
bool UE::PlatformDLC::Private::FDLCFileDirectoryVisitorBase::Visit(const FString & Filename,bool bIsDirectory,const FString * AbsPath)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309287"></a>

## UE::PlatformDLC::Private::FDLCFileDirectoryVisitor::FDLCFileDirectoryVisitor

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 34 · function

```
UE::PlatformDLC::Private::FDLCFileDirectoryVisitor::FDLCFileDirectoryVisitor(IPlatformFile::FDirectoryVisitor & InInner)
```

AST · строки 34–35

```
35 Инициализирует — : Inner(InInner)
35 Пустое тело функции.
```

<a id="sym-309288"></a>

## UE::PlatformDLC::Private::FDLCFileDirectoryVisitor::ShouldVisitLeafPathname

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 37 · function

```
bool UE::PlatformDLC::Private::FDLCFileDirectoryVisitor::ShouldVisitLeafPathname(FStringView LeafPathname)
```

Возвращает результат Inner.ShouldVisitLeafPathname с аргументами LeafPathname. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает Inner.ShouldVisitLeafPathname(LeafPathname)
```

<a id="sym-309289"></a>

## UE::PlatformDLC::Private::FDLCFileDirectoryVisitor::Visit

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 41 · function

```
bool UE::PlatformDLC::Private::FDLCFileDirectoryVisitor::Visit(const FString & Filename,bool bIsDirectory,const FString * AbsPath)
```

Возвращает результат Inner.Visit с аргументами *Filename, bIsDirectory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает Inner.Visit(*Filename, bIsDirectory)
```

<a id="sym-309290"></a>

## UE::PlatformDLC::Private::FDLCFileDirectoryStatVisitor::FDLCFileDirectoryStatVisitor

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 53 · function

```
UE::PlatformDLC::Private::FDLCFileDirectoryStatVisitor::FDLCFileDirectoryStatVisitor(IPlatformFile & InLowerLevel,IPlatformFile::FDirectoryStatVisitor & InInner)
```

AST · строки 53–54

```
54 Инициализирует — : LowerLevel(InLowerLevel), Inner(InInner)
54 Пустое тело функции.
```

<a id="sym-309291"></a>

## UE::PlatformDLC::Private::FDLCFileDirectoryStatVisitor::ShouldVisitLeafPathname

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 56 · function

```
bool UE::PlatformDLC::Private::FDLCFileDirectoryStatVisitor::ShouldVisitLeafPathname(FStringView LeafPathname)
```

Возвращает результат Inner.ShouldVisitLeafPathname с аргументами LeafPathname. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает Inner.ShouldVisitLeafPathname(LeafPathname)
```

<a id="sym-309292"></a>

## UE::PlatformDLC::Private::FDLCFileDirectoryStatVisitor::Visit

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 60 · function

```
bool UE::PlatformDLC::Private::FDLCFileDirectoryStatVisitor::Visit(const FString & Filename,bool bIsDirectory,const FString * AbsPath)
```

AST · строки 60–75

```
62 Объявляет — FFileStatData StatData;
63 Если (!bIsDirectory && AbsPath)
65   Записывает в StatData значение LowerLevel.GetStatData(**AbsPath)
67 Иначе
67   Если (bIsDirectory)
69     Записывает в StatData.bIsValid значение true
70     Записывает в StatData.bIsDirectory значение true
71     Записывает в StatData.bIsReadOnly значение true
72     Записывает в StatData.FileSize значение -1
74 Возвращает Inner.Visit(*Filename, StatData)
```

<a id="sym-309293"></a>

## FPlatformDLCPlatformFile::FPlatformDLCPlatformFile

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 87 · prototype

```
FPlatformDLCPlatformFile::FPlatformDLCPlatformFile()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309294"></a>

## FPlatformDLCPlatformFile::~FPlatformDLCPlatformFile

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 88 · prototype

```
FPlatformDLCPlatformFile::~FPlatformDLCPlatformFile()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309295"></a>

## FPlatformDLCPlatformFile::Initialize

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 90 · function

```
bool FPlatformDLCPlatformFile::Initialize(IPlatformFile * Inner,const TCHAR * CmdLine)
```

AST · строки 90–94

```
92 Записывает в LowerLevel значение Inner
93 Возвращает true
```

<a id="sym-309296"></a>

## FPlatformDLCPlatformFile::GetLowerLevel

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 96 · function

```
IPlatformFile * FPlatformDLCPlatformFile::GetLowerLevel()
```

AST · строки 96–99

```
98 Возвращает LowerLevel
```

<a id="sym-309297"></a>

## FPlatformDLCPlatformFile::SetLowerLevel

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 101 · function

```
void FPlatformDLCPlatformFile::SetLowerLevel(IPlatformFile * NewLowerLevel)
```

Выполняет присваивание LowerLevel из NewLowerLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–104

```
103 Записывает в LowerLevel значение NewLowerLevel
```

<a id="sym-309298"></a>

## FPlatformDLCPlatformFile::GetName

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 106 · function

```
const TCHAR * FPlatformDLCPlatformFile::GetName() const
```

Возвращает результат TEXT с аргументами "PlatformDLC". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает TEXT("PlatformDLC")
```

<a id="sym-309299"></a>

## FPlatformDLCPlatformFile::FileExists

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 111 · function

```
bool FPlatformDLCPlatformFile::FileExists(const TCHAR * Filename)
```

AST · строки 111–120

```
113 Если (LowerLevel->FileExists(Filename))
115   Возвращает true
118 Объявляет — FString AbsPath;
119 Возвращает FindFileInDLC(Filename, AbsPath)
```

<a id="sym-309300"></a>

## FPlatformDLCPlatformFile::FileSize

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 122 · function

```
int64 FPlatformDLCPlatformFile::FileSize(const TCHAR * Filename)
```

AST · строки 122–135

```
124 Если (LowerLevel->FileExists(Filename))
126   Возвращает LowerLevel->FileSize(Filename)
129 Объявляет — FString AbsPath;
130 Если (FindFileInDLC(Filename, AbsPath))
132   Возвращает LowerLevel->FileSize(*AbsPath)
134 Возвращает -1
```

<a id="sym-309301"></a>

## FPlatformDLCPlatformFile::DeleteFile

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 137 · function

```
bool FPlatformDLCPlatformFile::DeleteFile(const TCHAR * Filename)
```

Возвращает результат LowerLevel->DeleteFile с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает LowerLevel->DeleteFile(Filename)
```

<a id="sym-309302"></a>

## FPlatformDLCPlatformFile::IsReadOnly

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 142 · function

```
bool FPlatformDLCPlatformFile::IsReadOnly(const TCHAR * Filename)
```

AST · строки 142–151

```
144 Если (LowerLevel->FileExists(Filename))
146   Возвращает LowerLevel->IsReadOnly(Filename)
149 Объявляет — FString AbsPath;
150 Возвращает FindFileInDLC(Filename, AbsPath)
```

<a id="sym-309303"></a>

## FPlatformDLCPlatformFile::MoveFile

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 153 · function

```
bool FPlatformDLCPlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

Возвращает результат LowerLevel->MoveFile с аргументами To, From. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает LowerLevel->MoveFile(To, From)
```

<a id="sym-309304"></a>

## FPlatformDLCPlatformFile::SetReadOnly

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 158 · function

```
bool FPlatformDLCPlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

Возвращает результат LowerLevel->SetReadOnly с аргументами Filename, bNewReadOnlyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает LowerLevel->SetReadOnly(Filename, bNewReadOnlyValue)
```

<a id="sym-309305"></a>

## FPlatformDLCPlatformFile::GetTimeStamp

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 163 · function

```
FDateTime FPlatformDLCPlatformFile::GetTimeStamp(const TCHAR * Filename)
```

AST · строки 163–176

```
165 Если (LowerLevel->FileExists(Filename))
167   Возвращает LowerLevel->GetTimeStamp(Filename)
170 Объявляет — FString AbsPath;
171 Если (FindFileInDLC(Filename, AbsPath))
173   Возвращает LowerLevel->GetTimeStamp(*AbsPath)
175 Возвращает FDateTime::MinValue()
```

<a id="sym-309306"></a>

## FPlatformDLCPlatformFile::SetTimeStamp

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 178 · function

```
void FPlatformDLCPlatformFile::SetTimeStamp(const TCHAR * Filename,FDateTime DateTime)
```

Передаёт управление LowerLevel->SetTimeStamp с аргументами Filename, DateTime. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает LowerLevel->SetTimeStamp(Filename, DateTime)
```

<a id="sym-309307"></a>

## FPlatformDLCPlatformFile::GetAccessTimeStamp

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 183 · function

```
FDateTime FPlatformDLCPlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

AST · строки 183–196

```
185 Если (LowerLevel->FileExists(Filename))
187   Возвращает LowerLevel->GetAccessTimeStamp(Filename)
190 Объявляет — FString AbsPath;
191 Если (FindFileInDLC(Filename, AbsPath))
193   Возвращает LowerLevel->GetAccessTimeStamp(*AbsPath)
195 Возвращает FDateTime::MinValue()
```

<a id="sym-309308"></a>

## FPlatformDLCPlatformFile::GetFilenameOnDisk

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 198 · function

```
FString FPlatformDLCPlatformFile::GetFilenameOnDisk(const TCHAR * Filename)
```

AST · строки 198–211

```
200 Если (LowerLevel->FileExists(Filename))
202   Возвращает LowerLevel->GetFilenameOnDisk(Filename)
205 Объявляет — FString AbsPath;
206 Если (FindFileInDLC(Filename, AbsPath))
208   Возвращает LowerLevel->GetFilenameOnDisk(*AbsPath)
210 Возвращает Filename
```

<a id="sym-309309"></a>

## FPlatformDLCPlatformFile::OpenRead

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 213 · function

```
IFileHandle * FPlatformDLCPlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite=false)
```

AST · строки 213–227

```
215 Объявляет — IFileHandle* Handle = LowerLevel->OpenRead(Filename, bAllowWrite);
216 Если (Handle)
218   Возвращает Handle
221 Объявляет — FString AbsPath;
222 Если (FindFileInDLC(Filename, AbsPath))
224   Возвращает LowerLevel->OpenRead(*AbsPath, bAllowWrite)
226 Возвращает nullptr
```

<a id="sym-309310"></a>

## FPlatformDLCPlatformFile::OpenWrite

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 229 · function

```
IFileHandle * FPlatformDLCPlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend=false,bool bAllowRead=false)
```

Возвращает результат LowerLevel->OpenWrite с аргументами Filename, bAppend, bAllowRead. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает LowerLevel->OpenWrite(Filename, bAppend, bAllowRead)
```

<a id="sym-309311"></a>

## FPlatformDLCPlatformFile::GetStatData

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 234 · function

```
FFileStatData FPlatformDLCPlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

AST · строки 234–257

```
236 Объявляет — FFileStatData StatData = LowerLevel->GetStatData(FilenameOrDirectory);
237 Если (StatData.bIsValid)
239   Возвращает StatData
242 Объявляет — FString AbsPath;
243 Если (FindFileInDLC(FilenameOrDirectory, AbsPath))
245   Возвращает LowerLevel->GetStatData(*AbsPath)
247 Если (IsDLCDirectory(FilenameOrDirectory))
249   Объявляет — FFileStatData DirStat;
250   Записывает в DirStat.bIsValid значение true
251   Записывает в DirStat.bIsDirectory значение true
252   Записывает в DirStat.bIsReadOnly значение true
253   Записывает в DirStat.FileSize значение -1
254   Возвращает DirStat
256 Возвращает StatData
```

<a id="sym-309312"></a>

## FPlatformDLCPlatformFile::DirectoryExists

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 259 · function

```
bool FPlatformDLCPlatformFile::DirectoryExists(const TCHAR * Directory)
```

AST · строки 259–267

```
261 Если (LowerLevel->DirectoryExists(Directory))
263   Возвращает true
266 Возвращает IsDLCDirectory(Directory)
```

<a id="sym-309313"></a>

## FPlatformDLCPlatformFile::CreateDirectory

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 269 · function

```
bool FPlatformDLCPlatformFile::CreateDirectory(const TCHAR * Directory)
```

Возвращает результат LowerLevel->CreateDirectory с аргументами Directory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает LowerLevel->CreateDirectory(Directory)
```

<a id="sym-309314"></a>

## FPlatformDLCPlatformFile::DeleteDirectory

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 274 · function

```
bool FPlatformDLCPlatformFile::DeleteDirectory(const TCHAR * Directory)
```

Возвращает результат LowerLevel->DeleteDirectory с аргументами Directory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает LowerLevel->DeleteDirectory(Directory)
```

<a id="sym-309315"></a>

## FPlatformDLCPlatformFile::IterateDirectory

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 279 · function

```
bool FPlatformDLCPlatformFile::IterateDirectory(const TCHAR * Directory,FDirectoryVisitor & Visitor)
```

AST · строки 279–285

```
281 Объявляет — bool bResult = LowerLevel->IterateDirectory(Directory, Visitor);
283 Объявляет — UE::PlatformDLC::Private::FDLCFileDirectoryVisitor DLCVisitor(Visitor);
284 Возвращает IterateDirectoryInDLCFiles(Directory, DLCVisitor) || bResult
```

<a id="sym-309316"></a>

## FPlatformDLCPlatformFile::IterateDirectoryStat

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 287 · function

```
bool FPlatformDLCPlatformFile::IterateDirectoryStat(const TCHAR * Directory,FDirectoryStatVisitor & Visitor)
```

AST · строки 287–293

```
289 Объявляет — bool bResult = LowerLevel->IterateDirectoryStat(Directory, Visitor);
291 Объявляет — UE::PlatformDLC::Private::FDLCFileDirectoryStatVisitor DLCStatVisitor(*LowerLevel, Visitor);
292 Возвращает IterateDirectoryInDLCFiles(Directory, DLCStatVisitor) || bResult
```

<a id="sym-309317"></a>

## FPlatformDLCPlatformFile::DeleteDirectoryRecursively

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 302 · function

```
bool FPlatformDLCPlatformFile::DeleteDirectoryRecursively(const TCHAR * Directory)
```

Возвращает результат LowerLevel->DeleteDirectoryRecursively с аргументами Directory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает LowerLevel->DeleteDirectoryRecursively(Directory)
```

<a id="sym-309318"></a>

## FPlatformDLCPlatformFile::CopyFile

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 307 · function

```
bool FPlatformDLCPlatformFile::CopyFile(const TCHAR * To,const TCHAR * From,EPlatformFileRead ReadFlags=EPlatformFileRead::None,EPlatformFileWrite WriteFlags=EPlatformFileWrite::None)
```

Возвращает результат LowerLevel->CopyFile с аргументами To, From, ReadFlags, WriteFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–310

```
309 Возвращает LowerLevel->CopyFile(To, From, ReadFlags, WriteFlags)
```

<a id="sym-309319"></a>

## FPlatformDLCPlatformFile::CreateDirectoryTree

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 312 · function

```
bool FPlatformDLCPlatformFile::CreateDirectoryTree(const TCHAR * Directory)
```

Возвращает результат LowerLevel->CreateDirectoryTree с аргументами Directory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–315

```
314 Возвращает LowerLevel->CreateDirectoryTree(Directory)
```

<a id="sym-309320"></a>

## FPlatformDLCPlatformFile::CopyDirectoryTree

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 317 · function

```
bool FPlatformDLCPlatformFile::CopyDirectoryTree(const TCHAR * DestinationDirectory,const TCHAR * Source,bool bOverwriteAllExisting)
```

Возвращает результат LowerLevel->CopyDirectoryTree с аргументами DestinationDirectory, Source, bOverwriteAllExisting. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–320

```
319 Возвращает LowerLevel->CopyDirectoryTree(DestinationDirectory, Source, bOverwriteAllExisting)
```

<a id="sym-309321"></a>

## FPlatformDLCPlatformFile::ConvertToAbsolutePathForExternalAppForRead

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 322 · function

```
FString FPlatformDLCPlatformFile::ConvertToAbsolutePathForExternalAppForRead(const TCHAR * Filename)
```

AST · строки 322–336

```
324 Если (LowerLevel->FileExists(Filename))
326   Возвращает LowerLevel->ConvertToAbsolutePathForExternalAppForRead(Filename)
329 Объявляет — FString AbsPath;
330 Если (FindFileInDLC(Filename, AbsPath))
332   Возвращает AbsPath
335 Возвращает LowerLevel->ConvertToAbsolutePathForExternalAppForRead(Filename)
```

<a id="sym-309322"></a>

## FPlatformDLCPlatformFile::ConvertToAbsolutePathForExternalAppForWrite

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 338 · function

```
FString FPlatformDLCPlatformFile::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename)
```

Возвращает результат LowerLevel->ConvertToAbsolutePathForExternalAppForWrite с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает LowerLevel->ConvertToAbsolutePathForExternalAppForWrite(Filename)
```

<a id="sym-309323"></a>

## FPlatformDLCPlatformFile::OpenAsyncRead

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 343 · function

```
IAsyncReadFileHandle * FPlatformDLCPlatformFile::OpenAsyncRead(const TCHAR * Filename,bool bAllowWrite=false)
```

AST · строки 343–354

```
345 Если (!LowerLevel->FileExists(Filename))
347   Объявляет — FString AbsPath;
348   Если (FindFileInDLC(Filename, AbsPath))
350     Возвращает LowerLevel->OpenAsyncRead(*AbsPath, bAllowWrite)
353 Возвращает LowerLevel->OpenAsyncRead(Filename, bAllowWrite)
```

<a id="sym-309324"></a>

## FPlatformDLCPlatformFile::OpenMappedEx

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 356 · function

```
FOpenMappedResult FPlatformDLCPlatformFile::OpenMappedEx(const TCHAR * Filename,EOpenReadFlags OpenOptions=EOpenReadFlags::None,int64 MaximumSize=0)
```

AST · строки 356–370

```
358 Объявляет — FOpenMappedResult Result = LowerLevel->OpenMappedEx(Filename, OpenOptions, MaximumSize);
359 Если (Result.HasValue())
361   Возвращает Result
364 Объявляет — FString AbsPath;
365 Если (FindFileInDLC(Filename, AbsPath))
367   Возвращает LowerLevel->OpenMappedEx(*AbsPath, OpenOptions, MaximumSize)
369 Возвращает Result
```

<a id="sym-309325"></a>

## FPlatformDLCPlatformFile::SendMessageToServer

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 372 · function

```
bool FPlatformDLCPlatformFile::SendMessageToServer(const TCHAR * Message,IFileServerMessageHandler * Handler)
```

Возвращает результат LowerLevel->SendMessageToServer с аргументами Message, Handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–375

```
374 Возвращает LowerLevel->SendMessageToServer(Message, Handler)
```

<a id="sym-309326"></a>

## FPlatformDLCPlatformFile::AddMountPoint

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 380 · function

```
void FPlatformDLCPlatformFile::AddMountPoint(FName DLCName,const FString & MountPoint)
```

AST · строки 380–433

```
384 Объявляет — FReadScopeLock Lock(MountPointsLock);
385 Если (MountPoints.Contains(DLCName))
387   Завершает вызов без значения
391 Объявляет — TSharedPtr<FDLCFiles> DLCFiles = MakeShared<FDLCFiles>();
392 Записывает в DLCFiles->MountPoint значение MountPoint
395 Объявляет — FString NormalizedDLCRoot = MountPoint;
396 Вызывает FPaths::NormalizeDirectoryName(NormalizedDLCRoot)
397 Обновляет NormalizedDLCRoot операцией += с TEXT("/")
400 Объявляет — TArray<FString> FoundFiles;
401 Вызывает IPlatformFile::GetPlatformPhysical().FindFilesRecursively(FoundFiles, *MountPoint, TEXT(""))
402 Перебор — for (FString& File : FoundFiles)
404   Объявляет — FString Directory = FPaths::GetPath(File);
405   Если (Directory.EndsWith(TEXT("/Paks"), ESearchCase::IgnoreCase))
407     Переходит к следующей итерации — continue;
410   Объявляет — FString RelativePath = File;
411   Вызывает FPaths::MakePathRelativeTo(RelativePath, *NormalizedDLCRoot)
413   Записывает в DLCFiles->Files.FindOrAdd(RelativePath) значение true
415 Вызывает DLCFiles->Files.Shrink()
418 Если (!DLCFiles->Files.IsEmpty())
420   Вызывает UE_LOGF(LogPlatformDLC, Log, "DLC %ls loose file tree is %llu bytes for %d files", *DLCName.ToString(), DLCFiles->Files.GetAllocatedSize(), DLCFiles->Files.Num())
422   Объявляет — FWriteScopeLock Lock(MountPointsLock);
423   Вызывает MountPoints.Add(DLCName, MoveTemp(DLCFiles))
426 Ветка препроцессора — #if PLATFORMDLC_DUMP_LOOSE_FILES_ON_MOUNT
428   Объявляет — FReadScopeLock Lock(MountPointsLock);
429   Вызывает UE_LOGF(LogPlatformDLC, Log, "%d mounted DLCs. Unified loose files are:", MountPoints.Num() )
431   Вызывает DumpLooseFiles()
```

<a id="sym-309327"></a>

## FPlatformDLCPlatformFile::RemoveMountPoint

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 435 · function

```
void FPlatformDLCPlatformFile::RemoveMountPoint(FName DLCName)
```

AST · строки 435–439

```
437 Объявляет — FWriteScopeLock Lock(MountPointsLock);
438 Вызывает MountPoints.Remove(DLCName)
```

<a id="sym-309328"></a>

## FPlatformDLCPlatformFile::HasMountPoints

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 441 · function

```
bool FPlatformDLCPlatformFile::HasMountPoints() const
```

AST · строки 441–445

```
443 Объявляет — FReadScopeLock Lock(MountPointsLock);
444 Возвращает MountPoints.Num() > 0
```

<a id="sym-309329"></a>

## FPlatformDLCPlatformFile::IterateDirectoryInDLCFiles

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 454 · function

```
bool FPlatformDLCPlatformFile::IterateDirectoryInDLCFiles(const TCHAR * Directory,UE::PlatformDLC::Private::FDLCFileDirectoryVisitorBase & Visitor)
```

AST · строки 454–515

```
456 Объявляет — bool bResult = false;
459 Если (!FStringView(Directory).StartsWith(TEXTVIEW("../../../")))
461   Возвращает bResult
463 Объявляет — FString RelDir = MakeRelativeToDLCRoot(Directory);
466 Объявляет — TSet<FString> ChildPaths;
468 Объявляет — FReadScopeLock Lock(MountPointsLock);
469 Перебор — for (const TPair<FName, TSharedPtr<FDLCFiles>>& Pair : MountPoints)
471   Объявляет — const FDLCFiles& DLCFiles = *Pair.Value;
472   Объявляет — TArray<FString> ChildNames;
473   Если (!DLCFiles.Files.TryGetChildren(RelDir, ChildNames, EDirectoryTreeGetFlags::ImpliedParent | EDirectoryTreeGetFlags::ImpliedChildren))
475     Переходит к следующей итерации — continue;
478   Записывает в bResult значение true
479   Перебор — for (const FString& ChildName : ChildNames)
481     Если (!Visitor.ShouldVisitLeafPathname(ChildName))
483       Переходит к следующей итерации — continue;
486     Объявляет — FString ChildPath = FPaths::Combine(Directory, *ChildName);
487     Объявляет — FString ChildRelPath = FPaths::Combine(RelDir, ChildName);
489     Если (DLCFiles.Files.ContainsChildPaths(ChildRelPath))
491       Вызывает ChildPaths.Add(ChildPath)
493     Иначе
495       Объявляет — FString AbsChildPath = FPaths::Combine(DLCFiles.MountPoint, ChildRelPath);
496       Если (!Visitor.Visit(ChildPath, false, &AbsChildPath))
498         Возвращает false
506 Перебор — for (const FString& ChildPath : ChildPaths)
508   Если (!Visitor.Visit(ChildPath, true, nullptr))
510     Возвращает false
514 Возвращает bResult
```

<a id="sym-309330"></a>

## FPlatformDLCPlatformFile::MakeRelativeToDLCRoot

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 517 · function

```
FString FPlatformDLCPlatformFile::MakeRelativeToDLCRoot(const TCHAR * InPath)
```

AST · строки 517–525

```
519 Объявляет — FString Path = InPath;
520 Если (!Path.RemoveFromStart(TEXT("../../../")))
522   Возвращает FString()
524 Возвращает Path
```

<a id="sym-309331"></a>

## FPlatformDLCPlatformFile::FindFileInDLC

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 527 · function

```
bool FPlatformDLCPlatformFile::FindFileInDLC(const TCHAR * InPath,FString & OutAbsPath) const
```

AST · строки 527–545

```
529 Объявляет — FString RelPath = MakeRelativeToDLCRoot(InPath);
530 Если (RelPath.IsEmpty())
532   Возвращает false
535 Объявляет — FReadScopeLock Lock(MountPointsLock);
536 Перебор — for (const TPair<FName, TSharedPtr<FDLCFiles>>& Pair : MountPoints)
538   Если (Pair.Value->Files.Contains(RelPath))
540     Записывает в OutAbsPath значение FPaths::Combine(Pair.Value->MountPoint, RelPath)
541     Возвращает true
544 Возвращает false
```

<a id="sym-309332"></a>

## FPlatformDLCPlatformFile::IsDLCDirectory

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 547 · function

```
bool FPlatformDLCPlatformFile::IsDLCDirectory(const TCHAR * InPath) const
```

AST · строки 547–564

```
549 Объявляет — FString RelPath = MakeRelativeToDLCRoot(InPath);
550 Если (RelPath.IsEmpty())
552   Возвращает false
555 Объявляет — FReadScopeLock Lock(MountPointsLock);
556 Перебор — for (const TPair<FName, TSharedPtr<FDLCFiles>>& Pair : MountPoints)
558   Если (Pair.Value->Files.ContainsChildPaths(RelPath))
560     Возвращает true
563 Возвращает false
```

<a id="sym-309333"></a>

## FPlatformDLCPlatformFile::DumpLooseFiles

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 568 · function

```
void FPlatformDLCPlatformFile::DumpLooseFiles(const TCHAR * Directory=TEXT ("../../../"))
```

AST · строки 568–599

```
570 Объявляет — using namespace UE::PlatformDLC::Private;
572 Операция — class FDumpVisitor : public IPlatformFile::FDirectoryVisitor { public: TArray<FString> Subdirectories; virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) override { if (bIsDirectory) { Subdirectories.Add(FilenameOrDirectory); } else { UE_LOGF(LogPlatformDLC, Log, "  %ls", FilenameOrDirectory); } return true; } }
591 Объявляет — FDumpVisitor InnerVisitor;
592 Объявляет — FDLCFileDirectoryVisitor DLCVisitor(InnerVisitor);
593 Вызывает IterateDirectoryInDLCFiles(Directory, DLCVisitor)
595 Перебор — for (const FString& Subdir : InnerVisitor.Subdirectories)
597   Вызывает DumpLooseFiles(*Subdir)
```

<a id="sym-309334"></a>

## FPlatformDLCPlatformFile::DumpLooseFiles::FDumpVisitor::Visit

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 577 · function

```
bool FPlatformDLCPlatformFile::DumpLooseFiles::FDumpVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 577–588

```
579 Если (bIsDirectory)
581   Вызывает Subdirectories.Add(FilenameOrDirectory)
583 Иначе
585   Вызывает UE_LOGF(LogPlatformDLC, Log, "  %ls", FilenameOrDirectory)
587 Возвращает true
```

<a id="sym-309335"></a>

## IPlatformDLCPlatformFile::Construct

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.cpp, строка 613 · function

```
TUniquePtr<IPlatformDLCPlatformFile> IPlatformDLCPlatformFile::Construct()
```

AST · строки 613–616

```
615 Возвращает MakeUnique<FPlatformDLCPlatformFile>()
```

<a id="sym-309336"></a>

## IPlatformDLCPlatformFile::Construct

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.h, строка 11 · prototype

```
TUniquePtr<IPlatformDLCPlatformFile> IPlatformDLCPlatformFile::Construct()
```

[Разбор связанной реализации](symbols-0310.md#sym-309335)

<a id="sym-309337"></a>

## IPlatformDLCPlatformFile::~IPlatformDLCPlatformFile

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.h, строка 13 · prototype

```
IPlatformDLCPlatformFile::~IPlatformDLCPlatformFile()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309338"></a>

## IPlatformDLCPlatformFile::AddMountPoint

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.h, строка 16 · prototype

```
void IPlatformDLCPlatformFile::AddMountPoint(FName DLCName,const FString & MountPoint)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309339"></a>

## IPlatformDLCPlatformFile::RemoveMountPoint

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.h, строка 17 · prototype

```
void IPlatformDLCPlatformFile::RemoveMountPoint(FName DLCName)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309340"></a>

## IPlatformDLCPlatformFile::HasMountPoints

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Private/PlatformDLCPlatformFile.h, строка 18 · prototype

```
bool IPlatformDLCPlatformFile::HasMountPoints() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309341"></a>

## IPlatformDLC::~IPlatformDLC

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 17 · prototype

```
IPlatformDLC::~IPlatformDLC()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309342"></a>

## IPlatformDLC::InitializeAsync

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 41 · prototype

```
bool IPlatformDLC::InitializeAsync()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309343"></a>

## IPlatformDLC::RegisterInitializationCallback

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 44 · prototype

```
void IPlatformDLC::RegisterInitializationCallback(TFunction<void ()> Callback)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309344"></a>

## IPlatformDLC::Shutdown

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 47 · prototype

```
void IPlatformDLC::Shutdown()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309345"></a>

## IPlatformDLC::IsInitialized

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 50 · prototype

```
bool IPlatformDLC::IsInitialized() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309346"></a>

## IPlatformDLC::IsAvailable

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 55 · prototype

```
bool IPlatformDLC::IsAvailable()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309347"></a>

## IPlatformDLC::HasEntitlement

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 59 · prototype

```
bool IPlatformDLC::HasEntitlement(FName DLCName) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309348"></a>

## IPlatformDLC::GetState

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 62 · prototype

```
EState IPlatformDLC::GetState(FName DLCName) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309349"></a>

## IPlatformDLC::OnNotification

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 65 · prototype

```
FOnDLCNotification & IPlatformDLC::OnNotification()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309350"></a>

## IPlatformDLC::Mount

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 71 · prototype

```
bool IPlatformDLC::Mount(FName DLCName)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309351"></a>

## IPlatformDLC::Unmount

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 75 · prototype

```
bool IPlatformDLC::Unmount(FName DLCName)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309352"></a>

## IPlatformDLC::Download

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 79 · prototype

```
bool IPlatformDLC::Download(FName DLCName)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309353"></a>

## IPlatformDLC::Uninstall

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 83 · prototype

```
bool IPlatformDLC::Uninstall(FName DLCName)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309354"></a>

## IPlatformDLC::GetDownloadSize

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 88 · prototype

```
bool IPlatformDLC::GetDownloadSize(FName DLCName,uint64 & OutCurrentInstallSize,uint64 & OutFullInstallSize) const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309355"></a>

## IPlatformDLC::GetRootDirectory

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 91 · prototype

```
FString IPlatformDLC::GetRootDirectory(FName DLCName) const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309356"></a>

## IPlatformDLC::GetAllDLCNames

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 94 · prototype

```
TArray<FName> IPlatformDLC::GetAllDLCNames() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309357"></a>

## IPlatformDLC::GetMountedDLCNames

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 97 · prototype

```
TArray<FName> IPlatformDLC::GetMountedDLCNames() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309358"></a>

## IPlatformDLC::GetStoreId

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 100 · prototype

```
FString IPlatformDLC::GetStoreId(FName DLCName) const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309359"></a>

## IPlatformDLC::SetStoreUser

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 103 · prototype

```
void IPlatformDLC::SetStoreUser(FPlatformUserId PlatformUserId)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309360"></a>

## IPlatformDLC::GetStoreUser

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 106 · prototype

```
FPlatformUserId IPlatformDLC::GetStoreUser() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309361"></a>

## IPlatformDLCFactoryModule::GetPlatformDLC

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 120 · prototype

```
TSharedPtr<IPlatformDLC> IPlatformDLCFactoryModule::GetPlatformDLC()
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309362"></a>

## FGenericPlatformDLC::InitializeAsync

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 128 · prototype

```
UE_API bool FGenericPlatformDLC::InitializeAsync()
```

[Разбор связанной реализации](symbols-0310.md#sym-309257)

<a id="sym-309363"></a>

## FGenericPlatformDLC::RegisterInitializationCallback

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 129 · prototype

```
UE_API void FGenericPlatformDLC::RegisterInitializationCallback(TFunction<void ()> Callback)
```

[Разбор связанной реализации](symbols-0310.md#sym-309259)

<a id="sym-309364"></a>

## FGenericPlatformDLC::Shutdown

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 130 · prototype

```
UE_API void FGenericPlatformDLC::Shutdown()
```

[Разбор связанной реализации](symbols-0310.md#sym-309261)

<a id="sym-309365"></a>

## FGenericPlatformDLC::IsInitialized

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 132 · function

```
bool FGenericPlatformDLC::IsInitialized() const
```

AST · строки 132–135

```
134 Возвращает InitState.load(std::memory_order_acquire) == EInitState::Complete
```

<a id="sym-309366"></a>

## FGenericPlatformDLC::IsAvailable

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 137 · function

```
bool FGenericPlatformDLC::IsAvailable()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 137–140

```
139 Возвращает true
```

<a id="sym-309367"></a>

## FGenericPlatformDLC::HasEntitlement

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 142 · function

```
bool FGenericPlatformDLC::HasEntitlement(FName DLCName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 142–145

```
144 Возвращает false
```

<a id="sym-309368"></a>

## FGenericPlatformDLC::GetState

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 147 · function

```
EState FGenericPlatformDLC::GetState(FName DLCName) const
```

AST · строки 147–150

```
149 Возвращает EState::NotInstalled
```

<a id="sym-309369"></a>

## FGenericPlatformDLC::OnNotification

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 152 · function

```
FOnDLCNotification & FGenericPlatformDLC::OnNotification()
```

Границы Ctags · строки 152–155

```
154 Возвращает NotificationDelegate
```

<a id="sym-309370"></a>

## FGenericPlatformDLC::Mount

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 157 · function

```
bool FGenericPlatformDLC::Mount(FName DLCName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 157–160

```
159 Возвращает false
```

<a id="sym-309371"></a>

## FGenericPlatformDLC::Unmount

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 162 · function

```
bool FGenericPlatformDLC::Unmount(FName DLCName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 162–165

```
164 Возвращает false
```

<a id="sym-309372"></a>

## FGenericPlatformDLC::Download

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 167 · function

```
bool FGenericPlatformDLC::Download(FName DLCName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 167–170

```
169 Возвращает false
```

<a id="sym-309373"></a>

## FGenericPlatformDLC::Uninstall

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 172 · function

```
bool FGenericPlatformDLC::Uninstall(FName DLCName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 172–175

```
174 Возвращает false
```

<a id="sym-309374"></a>

## FGenericPlatformDLC::GetDownloadSize

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 177 · function

```
bool FGenericPlatformDLC::GetDownloadSize(FName DLCName,uint64 & OutCurrentInstallSize,uint64 & OutFullInstallSize) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 177–180

```
179 Возвращает false
```

<a id="sym-309375"></a>

## FGenericPlatformDLC::GetRootDirectory

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 182 · function

```
FString FGenericPlatformDLC::GetRootDirectory(FName DLCName) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает FString()
```

<a id="sym-309376"></a>

## FGenericPlatformDLC::GetAllDLCNames

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 187 · function

```
TArray<FName> FGenericPlatformDLC::GetAllDLCNames() const
```

AST · строки 187–190

```
189 Возвращает TArray<FName>()
```

<a id="sym-309377"></a>

## FGenericPlatformDLC::GetMountedDLCNames

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 192 · function

```
TArray<FName> FGenericPlatformDLC::GetMountedDLCNames() const
```

AST · строки 192–195

```
194 Возвращает TArray<FName>()
```

<a id="sym-309378"></a>

## FGenericPlatformDLC::GetStoreId

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 197 · function

```
FString FGenericPlatformDLC::GetStoreId(FName DLCName) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает FString()
```

<a id="sym-309379"></a>

## FGenericPlatformDLC::SetStoreUser

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 202 · function

```
void FGenericPlatformDLC::SetStoreUser(FPlatformUserId PlatformUserId)
```

AST · строки 202–204

```
203 Пустое тело функции.
```

<a id="sym-309380"></a>

## FGenericPlatformDLC::GetStoreUser

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 206 · function

```
FPlatformUserId FGenericPlatformDLC::GetStoreUser() const
```

AST · строки 206–209

```
208 Возвращает PLATFORMUSERID_NONE
```

<a id="sym-309381"></a>

## FGenericPlatformDLC::BeginInitializeInternal

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 213 · function

```
void FGenericPlatformDLC::BeginInitializeInternal()
```

AST · строки 213–213

```
213 Пустое тело функции.
```

<a id="sym-309382"></a>

## FGenericPlatformDLC::EndInitializeInternal

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 215 · prototype

```
UE_API void FGenericPlatformDLC::EndInitializeInternal()
```

[Разбор связанной реализации](symbols-0310.md#sym-309260)

<a id="sym-309383"></a>

## FGenericPlatformDLC::IsInitializing

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 217 · function

```
bool FGenericPlatformDLC::IsInitializing() const
```

AST · строки 217–220

```
219 Возвращает InitState.load(std::memory_order_acquire) == EInitState::InProgress
```

<a id="sym-309384"></a>

## FGenericPlatformDLC::PostNotification

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 222 · prototype

```
UE_API void FGenericPlatformDLC::PostNotification(FName DLCName,ENotification Notification,bool bSuccess)
```

[Разбор связанной реализации](symbols-0310.md#sym-309262)

<a id="sym-309385"></a>

## LexToString

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 241 · prototype

```
UE_API FString LexToString(IPlatformDLC::ENotification Notification)
```

Реализация для этой записи пока не установлена.

<a id="sym-309386"></a>

## LexToString

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLC.h, строка 242 · prototype

```
UE_API FString LexToString(IPlatformDLC::EState State)
```

Реализация для этой записи пока не установлена.

<a id="sym-309387"></a>

## IPlatformDLCModule::Get

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLCModule.h, строка 21 · function

```
IPlatformDLCModule & IPlatformDLCModule::Get()
```

Границы Ctags · строки 21–24

```
23 Возвращает FModuleManager::LoadModuleChecked<IPlatformDLCModule>("PlatformDLC")
```

<a id="sym-309388"></a>

## IPlatformDLCModule::GetPlatformDLC

Plugins/Experimental/PlatformDLC/Source/PlatformDLC/Public/PlatformDLCModule.h, строка 30 · prototype

```
TSharedPtr<IPlatformDLC> IPlatformDLCModule::GetPlatformDLC()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-309389"></a>

## FPlayerInputDebuggerModule::StartupModule

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/PlayerInputDebuggerModule.cpp, строка 19 · function

```
void FPlayerInputDebuggerModule::StartupModule()
```

AST · строки 19–23

```
21 Записывает в MenusStartupHandle значение UToolMenus::RegisterStartupCallback( FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FPlayerInputDebuggerModule::RegisterMenus))
```

<a id="sym-309390"></a>

## FPlayerInputDebuggerModule::ShutdownModule

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/PlayerInputDebuggerModule.cpp, строка 25 · function

```
void FPlayerInputDebuggerModule::ShutdownModule()
```

AST · строки 25–36

```
27 Вызывает UToolMenus::UnRegisterStartupCallback(MenusStartupHandle)
28 Вызывает UToolMenus::UnRegisterStartupCallback(this)
30 Если (UToolMenus* ToolMenus = UToolMenus::TryGet())
32   Вызывает ToolMenus->UnregisterOwnerByName("PlayerInputDebugger")
35 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(PlayerInputDebuggerTabName)
```

<a id="sym-309391"></a>

## FPlayerInputDebuggerModule::RegisterMenus

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/PlayerInputDebuggerModule.cpp, строка 38 · function

```
void FPlayerInputDebuggerModule::RegisterMenus()
```

AST · строки 38–51

```
40 Объявляет — FToolMenuOwnerScoped OwnerScoped("PlayerInputDebugger");
42 Объявляет — const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure();
44 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner( PlayerInputDebuggerTabName, FOnSpawnTab::CreateRaw(this, &FPlayerInputDebuggerModule::SpawnTab)) .SetDisplayName(LOCTEXT("TabTitle", "Player Input Debugger")) .SetTooltipText(LOCTEXT("TabTooltip", "Open the Player Input Debugger window to inspect input events, connected devices, and Enhanced Input state.")) .SetGroup(MenuStructure.GetDeveloperToolsDebugCategory()) .SetIcon(FSlateIcon("EnhancedInputEditor", "EnhancedInputIcon_Small"))
```

<a id="sym-309392"></a>

## FPlayerInputDebuggerModule::SpawnTab

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/PlayerInputDebuggerModule.cpp, строка 53 · function

```
TSharedRef<SDockTab> FPlayerInputDebuggerModule::SpawnTab(const FSpawnTabArgs & Args)
```

AST · строки 53–67

```
58 Объявляет — TSharedRef<SDockTab> NomadTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab);
61 Вызывает NomadTab->SetContent( SNew(SPlayerInputDebugger) .ParentTab(NomadTab) )
66 Возвращает NomadTab
```

<a id="sym-309393"></a>

## FPlayerInputDebuggerModule::StartupModule

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/PlayerInputDebuggerModule.h, строка 14 · prototype

```
void FPlayerInputDebuggerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0310.md#sym-309389)

<a id="sym-309394"></a>

## FPlayerInputDebuggerModule::ShutdownModule

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/PlayerInputDebuggerModule.h, строка 15 · prototype

```
void FPlayerInputDebuggerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0310.md#sym-309390)

<a id="sym-309395"></a>

## FPlayerInputDebuggerModule::RegisterMenus

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/PlayerInputDebuggerModule.h, строка 18 · prototype

```
void FPlayerInputDebuggerModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-0310.md#sym-309391)

<a id="sym-309396"></a>

## FPlayerInputDebuggerModule::SpawnTab

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/PlayerInputDebuggerModule.h, строка 19 · prototype

```
TSharedRef<SDockTab> FPlayerInputDebuggerModule::SpawnTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0310.md#sym-309392)

<a id="sym-309397"></a>

## SEnhancedInputTab::~SEnhancedInputTab

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 45 · function

```
SEnhancedInputTab::~SEnhancedInputTab()
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-309398"></a>

## SEnhancedInputTab::SetPlayerController

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 49 · function

```
void SEnhancedInputTab::SetPlayerController(APlayerController * PC)
```

Выполняет присваивание WeakPC из PC. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–52

```
51 Записывает в WeakPC значение PC
```

<a id="sym-309399"></a>

## GetTriggerEventColor

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 56 · function

```
FSlateColor GetTriggerEventColor(uint8 Ordinal)
```

AST · строки 56–67

```
58 Выбор ветви — switch (static_cast<ETriggerEvent>(Ordinal))
60   Ветка ETriggerEvent::Triggered
60     Возвращает FLinearColor(0.2f, 0.9f, 0.2f)
61   Ветка ETriggerEvent::Started
61     Возвращает FLinearColor(0.2f, 0.8f, 0.9f)
62   Ветка ETriggerEvent::Ongoing
62     Возвращает FLinearColor(0.9f, 0.9f, 0.2f)
63   Ветка ETriggerEvent::Canceled
63     Возвращает FLinearColor(0.9f, 0.2f, 0.2f)
64   Ветка ETriggerEvent::Completed
64     Возвращает FLinearColor(0.5f, 0.5f, 0.5f)
65   Ветка default
65     Возвращает FLinearColor(0.8f, 0.8f, 0.8f)
```

<a id="sym-309400"></a>

## GetTriggerEventName

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 69 · function

```
FText GetTriggerEventName(uint8 Ordinal)
```

AST · строки 69–81

```
71 Выбор ветви — switch (static_cast<ETriggerEvent>(Ordinal))
73   Ветка ETriggerEvent::Triggered
73     Возвращает LOCTEXT("TETriggered", "Triggered")
74   Ветка ETriggerEvent::Started
74     Возвращает LOCTEXT("TEStarted", "Started")
75   Ветка ETriggerEvent::Ongoing
75     Возвращает LOCTEXT("TEOngoing", "Ongoing")
76   Ветка ETriggerEvent::Canceled
76     Возвращает LOCTEXT("TECanceled", "Canceled")
77   Ветка ETriggerEvent::Completed
77     Возвращает LOCTEXT("TECompleted", "Completed")
78   Ветка ETriggerEvent::None
78     Возвращает LOCTEXT("TENone", "None")
79   Ветка default
79     Возвращает FText::AsNumber(Ordinal)
```

<a id="sym-309401"></a>

## GetYellowHyperlinkStyle

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 83 · function

```
const FHyperlinkStyle & GetYellowHyperlinkStyle()
```

Границы Ctags · строки 83–93

```
85 Объявляет — static const FHyperlinkStyle Style = []() { FHyperlinkStyle S = FAppStyle::Get().GetWidgetStyle<FHyperlinkStyle>("Hyperlink"); S.SetTextStyle(FTextBlockStyle(S.TextStyle) .SetColorAndOpacity(FSlateColor(FLinearColor(0.9f, 0.8f, 0.2f)))); return S; }();
92 Возвращает Style
```

<a id="sym-309402"></a>

## GetYellowHyperlinkStyle::__anon3a0d25800102

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 86 · function

```
GetYellowHyperlinkStyle::__anon3a0d25800102()
```

Лямбда AST · строки 86–91

```
85 Захват лямбды — []
87 Объявляет — FHyperlinkStyle S = FAppStyle::Get().GetWidgetStyle<FHyperlinkStyle>("Hyperlink");
88 Вызывает S.SetTextStyle(FTextBlockStyle(S.TextStyle) .SetColorAndOpacity(FSlateColor(FLinearColor(0.9f, 0.8f, 0.2f))))
90 Возвращает S
```

<a id="sym-309403"></a>

## OpenAssetEditor

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 95 · function

```
void OpenAssetEditor(TWeakObjectPtr<const UObject> WeakAsset)
```

AST · строки 95–113

```
97 Объявляет — const UObject* Asset = WeakAsset.Get();
98 Если (!Asset || !GEditor)
98   Завершает вызов без значения
100 Объявляет — const FString PathName = Asset->GetPathName();
102 Объявляет — UObject* MutableAsset = FindObject<UObject>(nullptr, *PathName);
103 Если (!MutableAsset)
105   Записывает в MutableAsset значение LoadObject<UObject>(nullptr, *PathName)
107 Если (!MutableAsset)
107   Завершает вызов без значения
109 Если (UAssetEditorSubsystem* Sub = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
111   Вызывает Sub->OpenEditorForAsset(MutableAsset)
```

<a id="sym-309404"></a>

## SEnhancedInputContextHeaderRow::SLATE_BEGIN_ARGS

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 118 · function

```
SEnhancedInputContextHeaderRow::SLATE_BEGIN_ARGS(SEnhancedInputContextHeaderRow)
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-309405"></a>

## SEnhancedInputContextHeaderRow::SLATE_ARGUMENT

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 119 · function

```
SEnhancedInputContextHeaderRow::SLATE_ARGUMENT(TSharedPtr<FEnhancedInputDisplayItem>,Item)
```

Границы Ctags · строки 119–129

```
124 Записывает в Item значение InArgs._Item
125 Вызывает SMultiColumnTableRow<TSharedPtr<FEnhancedInputDisplayItem>>::Construct( FSuperRowType::FArguments().Padding(FMargin(2.f, 2.f)), InOwnerTableView )
```

<a id="sym-309406"></a>

## SEnhancedInputContextHeaderRow::GenerateWidgetForColumn

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 131 · function

```
TSharedRef<SWidget> SEnhancedInputContextHeaderRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 131–164

```
133 Вызывает check(Item.IsValid())
135 Если (ColumnName == TEXT("Priority"))
137   Возвращает SNew(STextBlock) .Text(FText::AsNumber(Item->Priority)) .Font(FAppStyle::GetFontStyle("BoldFont")) .ColorAndOpacity(FLinearColor(0.9f, 0.8f, 0.2f))
143 Если (ColumnName == TEXT("Context"))
145   Если (Item->WeakAsset.IsValid())
147     Объявляет — TWeakObjectPtr<const UObject> WeakIMC = Item->WeakAsset;
148     Возвращает SNew(SHyperlink) .Text(Item->ContextName) .Style(&GetYellowHyperlinkStyle()) .ToolTipText(LOCTEXT("OpenIMCTooltip", "Click to open this Input Mapping Context in the asset editor")) .OnNavigate(FSimpleDelegate::CreateLambda([WeakIMC]() { OpenAssetEditor(WeakIMC); }))
157   Возвращает SNew(STextBlock) .Text(Item->ContextName) .Font(FAppStyle::GetFontStyle("BoldFont")) .ColorAndOpacity(FLinearColor(0.9f, 0.8f, 0.2f))
163 Возвращает SNew(STextBlock).Text(FText::GetEmpty())
```

<a id="sym-309407"></a>

## SEnhancedInputContextHeaderRow::GenerateWidgetForColumn::__anon3a0d25800202

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 153 · function

```
SEnhancedInputContextHeaderRow::GenerateWidgetForColumn::__anon3a0d25800202()
```

Лямбда AST · строки 153–155

```
152 Захват лямбды — [WeakIMC]
154 Вызывает OpenAssetEditor(WeakIMC)
```

<a id="sym-309408"></a>

## SEnhancedInputRow::SLATE_BEGIN_ARGS

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 173 · function

```
SEnhancedInputRow::SLATE_BEGIN_ARGS(SEnhancedInputRow)
```

AST · строки 173–173

```
173 Пустое тело функции.
```

<a id="sym-309409"></a>

## SEnhancedInputRow::SLATE_ARGUMENT

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 174 · function

```
SEnhancedInputRow::SLATE_ARGUMENT(TSharedPtr<FEnhancedInputDisplayItem>,Item)
```

Границы Ctags · строки 174–184

```
179 Записывает в Item значение InArgs._Item
180 Вызывает SMultiColumnTableRow<TSharedPtr<FEnhancedInputDisplayItem>>::Construct( FSuperRowType::FArguments().Padding(FMargin(2.f, 1.f)), InOwnerTableView )
```

<a id="sym-309410"></a>

## SEnhancedInputRow::GenerateWidgetForColumn

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 186 · function

```
TSharedRef<SWidget> SEnhancedInputRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 186–261

```
188 Вызывает check(Item.IsValid())
191 Если (ColumnName == TEXT("Priority") || ColumnName == TEXT("Context"))
193   Возвращает SNew(STextBlock).Text(FText::GetEmpty())
196 Если (ColumnName == TEXT("Action"))
198   Если (Item->WeakAsset.IsValid())
200     Объявляет — TWeakObjectPtr<const UObject> WeakAction = Item->WeakAsset;
201     Возвращает SNew(SHyperlink) .Text(Item->ActionName) .ToolTipText(LOCTEXT("OpenActionTooltip", "Click to open this Input Action in the asset editor")) .OnNavigate(FSimpleDelegate::CreateLambda([WeakAction]() { OpenAssetEditor(WeakAction); }))
209   Возвращает SNew(STextBlock) .Text(Item->ActionName) .Font(FAppStyle::GetFontStyle("NormalFont"))
214 Если (ColumnName == TEXT("Key"))
216   Возвращает SNew(STextBlock) .Text(FText::FromString(Item->BoundKey.ToString())) .Font(FAppStyle::GetFontStyle("NormalFont")) .ColorAndOpacity(FLinearColor(0.7f, 0.7f, 0.7f))
222 Если (ColumnName == TEXT("State"))
224   Объявляет — TWeakPtr<FEnhancedInputDisplayItem> WeakItem = Item;
225   Возвращает SNew(STextBlock) .Text_Lambda([WeakItem]() -> FText { if (TSharedPtr<FEnhancedInputDisplayItem> Pinned = WeakItem.Pin()) { return GetTriggerEventName(Pinned->TriggerEventOrdinal); } return FText::GetEmpty(); }) .ColorAndOpacity_Lambda([WeakItem]() -> FSlateColor { if (TSharedPtr<FEnhancedInputDisplayItem> Pinned = WeakItem.Pin()) { return GetTriggerEventColor(Pinned->TriggerEventOrdinal); } return FSlateColor(FLinearColor(0.8f, 0.8f, 0.8f)); }) .Font(FAppStyle::GetFontStyle("NormalFont"))
245 Если (ColumnName == TEXT("Value"))
247   Объявляет — TWeakPtr<FEnhancedInputDisplayItem> WeakItem = Item;
248   Возвращает SNew(STextBlock) .Text_Lambda([WeakItem]() -> FText { if (TSharedPtr<FEnhancedInputDisplayItem> Pinned = WeakItem.Pin()) { return Pinned->ValueText; } return FText::GetEmpty(); }) .Font(FAppStyle::GetFontStyle("NormalFont"))
260 Возвращает SNew(STextBlock).Text(FText::GetEmpty())
```

<a id="sym-309411"></a>

## SEnhancedInputRow::GenerateWidgetForColumn::__anon3a0d25800302

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 205 · function

```
SEnhancedInputRow::GenerateWidgetForColumn::__anon3a0d25800302()
```

Лямбда AST · строки 205–207

```
204 Захват лямбды — [WeakAction]
206 Вызывает OpenAssetEditor(WeakAction)
```

<a id="sym-309412"></a>

## SEnhancedInputRow::GenerateWidgetForColumn::__anon3a0d25800402

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 227 · function

```
FText SEnhancedInputRow::GenerateWidgetForColumn::__anon3a0d25800402()
```

Лямбда AST · строки 227–233

```
226 Захват лямбды — [WeakItem]
228 Если (TSharedPtr<FEnhancedInputDisplayItem> Pinned = WeakItem.Pin())
230   Возвращает GetTriggerEventName(Pinned->TriggerEventOrdinal)
232 Возвращает FText::GetEmpty()
```

<a id="sym-309413"></a>

## SEnhancedInputRow::GenerateWidgetForColumn::__anon3a0d25800502

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 235 · function

```
FSlateColor SEnhancedInputRow::GenerateWidgetForColumn::__anon3a0d25800502()
```

Лямбда AST · строки 235–241

```
234 Захват лямбды — [WeakItem]
236 Если (TSharedPtr<FEnhancedInputDisplayItem> Pinned = WeakItem.Pin())
238   Возвращает GetTriggerEventColor(Pinned->TriggerEventOrdinal)
240 Возвращает FSlateColor(FLinearColor(0.8f, 0.8f, 0.8f))
```

<a id="sym-309414"></a>

## SEnhancedInputRow::GenerateWidgetForColumn::__anon3a0d25800602

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 250 · function

```
FText SEnhancedInputRow::GenerateWidgetForColumn::__anon3a0d25800602()
```

Лямбда AST · строки 250–256

```
249 Захват лямбды — [WeakItem]
251 Если (TSharedPtr<FEnhancedInputDisplayItem> Pinned = WeakItem.Pin())
253   Возвращает Pinned->ValueText
255 Возвращает FText::GetEmpty()
```

<a id="sym-309415"></a>

## SEnhancedInputModeInfoRow::SLATE_BEGIN_ARGS

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 271 · function

```
SEnhancedInputModeInfoRow::SLATE_BEGIN_ARGS(SEnhancedInputModeInfoRow)
```

AST · строки 271–271

```
271 Пустое тело функции.
```

<a id="sym-309416"></a>

## SEnhancedInputModeInfoRow::SLATE_ARGUMENT

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 272 · function

```
SEnhancedInputModeInfoRow::SLATE_ARGUMENT(TSharedPtr<FEnhancedInputDisplayItem>,Item)
```

Границы Ctags · строки 272–282

```
277 Записывает в Item значение InArgs._Item
278 Вызывает SMultiColumnTableRow<TSharedPtr<FEnhancedInputDisplayItem>>::Construct( FSuperRowType::FArguments().Padding(FMargin(2.f, 1.f)), InOwnerTableView )
```

<a id="sym-309417"></a>

## SEnhancedInputModeInfoRow::GenerateWidgetForColumn

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 284 · function

```
TSharedRef<SWidget> SEnhancedInputModeInfoRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 284–397

```
286 Вызывает check(Item.IsValid())
288 Объявляет — static const FLinearColor LabelColor(0.5f, 0.5f, 0.5f);
289 Объявляет — static const FLinearColor ValueColor(0.8f, 0.8f, 0.8f);
290 Объявляет — static const FLinearColor PassesColor(0.2f, 0.85f, 0.2f);
291 Объявляет — static const FLinearColor FilteredColor(0.9f, 0.55f, 0.1f);
293 Объявляет — const EMappingContextInputModeFilterOptions FilterOptions = static_cast<EMappingContextInputModeFilterOptions>(Item->FilterOptionsOrdinal);
295 Объявляет — const EMappingContextRegistrationTrackingMode RegMode = static_cast<EMappingContextRegistrationTrackingMode>(Item->RegTrackingModeOrdinal);
299 Объявляет — auto MakeLabelValue = [&](FText Label, FText Value, FLinearColor ValueCol) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center).Padding(0.f, 0.f, 4.f, 0.f) [ SNew(STextBlock) .Text(Label) .Font(FAppStyle::GetFontStyle("SmallFont")) .ColorAndOpacity(LabelColor) ] + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Value) .Font(FAppStyle::GetFontStyle("SmallFont")) .ColorAndOpacity(ValueCol) ]; };
318 Если (ColumnName == TEXT("Priority"))
320   Возвращает SNew(STextBlock).Text(FText::GetEmpty())
323 Если (ColumnName == TEXT("Context"))
325   Объявляет — FText FilterModeText;
326   Выбор ветви — switch (FilterOptions)
328     Ветка EMappingContextInputModeFilterOptions::UseCustomQuery
329       Записывает в FilterModeText значение LOCTEXT("FilterCustom", "Custom Query")
329       Выходит из ближайшего цикла или switch — break;
330     Ветка EMappingContextInputModeFilterOptions::DoNotFilter
331       Записывает в FilterModeText значение LOCTEXT("FilterDisabled","Don't Filter")
331       Выходит из ближайшего цикла или switch — break;
332     Ветка default
333       Записывает в FilterModeText значение LOCTEXT("FilterDefault", "Project Default")
333       Выходит из ближайшего цикла или switch — break;
335   Возвращает MakeLabelValue(LOCTEXT("FilterLabel", "Filter:"), FilterModeText, ValueColor)
338 Если (ColumnName == TEXT("Action"))
340   Возвращает MakeLabelValue(LOCTEXT("QueryLabel", "Query:"), Item->ModeQueryText, ValueColor)
343 Если (ColumnName == TEXT("Key"))
345   Возвращает SNew(STextBlock).Text(FText::GetEmpty())
348 Если (ColumnName == TEXT("State"))
352   Объявляет — TWeakPtr<FEnhancedInputDisplayItem> WeakItem = Item;
353   Возвращает SNew(STextBlock) .Text_Lambda([WeakItem]() -> FText { if (TSharedPtr<FEnhancedInputDisplayItem> Pinned = WeakItem.Pin()) { const EMappingContextInputModeFilterOptions F = static_cast<EMappingContextInputModeFilterOptions>(Pinned->FilterOptionsOrdinal); if (F == EMappingContextInputModeFilterOptions::DoNotFilter || !Pinned->bShouldApplyModeFilter) { return LOCTEXT("ModeNA", "—"); } return Pinned->bPassesModeFilter ? LOCTEXT("ModePasses", "Passes") : LOCTEXT("ModeFiltered", "Filtered"); } return FText::GetEmpty(); }) .ColorAndOpacity_Lambda([WeakItem]() -> FSlateColor { if (TSharedPtr<FEnhancedInputDisplayItem> Pinned = WeakItem.Pin()) { const EMappingContextInputModeFilterOptions F = static_cast<EMappingContextInputModeFilterOptions>(Pinned->FilterOptionsOrdinal); if (F == EMappingContextInputModeFilterOptions::DoNotFilter || !Pinned->bShouldApplyModeFilter) { return FSlateColor(LabelColor); } return FSlateColor(Pinned->bPassesModeFilter ? PassesColor : FilteredColor); } return FSlateColor(LabelColor); }) .Font(FAppStyle::GetFontStyle("SmallFont")) .ToolTipText(LOCTEXT("ModeFilterTooltip", "Whether this IMC passes the current Enhanced Input subsystem input mode filter"))
388 Если (ColumnName == TEXT("Value"))
390   Объявляет — FText RegText = (RegMode == EMappingContextRegistrationTrackingMode::CountRegistrations) ? LOCTEXT("RegCount", "Count Regs") : LOCTEXT("RegUntracked", "Untracked");
393   Возвращает MakeLabelValue(LOCTEXT("RegLabel", "Reg:"), RegText, ValueColor)
396 Возвращает SNew(STextBlock).Text(FText::GetEmpty())
```

<a id="sym-309418"></a>

## SEnhancedInputModeInfoRow::GenerateWidgetForColumn::__anon3a0d25800702

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 300 · function

```
TSharedRef<SWidget> SEnhancedInputModeInfoRow::GenerateWidgetForColumn::__anon3a0d25800702(FText Label, FText Value, FLinearColor ValueCol)
```

Лямбда AST · строки 300–316

```
299 Захват лямбды — [&]
301 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center).Padding(0.f, 0.f, 4.f, 0.f) [ SNew(STextBlock) .Text(Label) .Font(FAppStyle::GetFontStyle("SmallFont")) .ColorAndOpacity(LabelColor) ] + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Value) .Font(FAppStyle::GetFontStyle("SmallFont")) .ColorAndOpacity(ValueCol) ]
```

<a id="sym-309419"></a>

## SEnhancedInputModeInfoRow::GenerateWidgetForColumn::__anon3a0d25800802

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 355 · function

```
FText SEnhancedInputModeInfoRow::GenerateWidgetForColumn::__anon3a0d25800802()
```

Лямбда AST · строки 355–369

```
354 Захват лямбды — [WeakItem]
356 Если (TSharedPtr<FEnhancedInputDisplayItem> Pinned = WeakItem.Pin())
358   Объявляет — const EMappingContextInputModeFilterOptions F = static_cast<EMappingContextInputModeFilterOptions>(Pinned->FilterOptionsOrdinal);
360   Если (F == EMappingContextInputModeFilterOptions::DoNotFilter || !Pinned->bShouldApplyModeFilter)
362     Возвращает LOCTEXT("ModeNA", "—")
364   Возвращает Pinned->bPassesModeFilter ? LOCTEXT("ModePasses", "Passes") : LOCTEXT("ModeFiltered", "Filtered")
368 Возвращает FText::GetEmpty()
```

<a id="sym-309420"></a>

## SEnhancedInputModeInfoRow::GenerateWidgetForColumn::__anon3a0d25800902

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 371 · function

```
FSlateColor SEnhancedInputModeInfoRow::GenerateWidgetForColumn::__anon3a0d25800902()
```

Лямбда AST · строки 371–383

```
370 Захват лямбды — [WeakItem]
372 Если (TSharedPtr<FEnhancedInputDisplayItem> Pinned = WeakItem.Pin())
374   Объявляет — const EMappingContextInputModeFilterOptions F = static_cast<EMappingContextInputModeFilterOptions>(Pinned->FilterOptionsOrdinal);
376   Если (F == EMappingContextInputModeFilterOptions::DoNotFilter || !Pinned->bShouldApplyModeFilter)
378     Возвращает FSlateColor(LabelColor)
380   Возвращает FSlateColor(Pinned->bPassesModeFilter ? PassesColor : FilteredColor)
382 Возвращает FSlateColor(LabelColor)
```

<a id="sym-309421"></a>

## SEnhancedInputTab::Construct

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 403 · function

```
void SEnhancedInputTab::Construct(const FArguments & InArgs)
```

AST · строки 403–662

```
405 Вызывает SetPlayerController(InArgs._PlayerController.Get())
407 Вызывает SetCanTick(true)
409 Объявляет — TSharedRef<SHeaderRow> HeaderRow = SNew(SHeaderRow) + SHeaderRow::Column("Priority") .DefaultLabel(LOCTEXT("ColPriority", "Priority")) .ManualWidth(EnhancedInputTab::PriorityColumnWidth) + SHeaderRow::Column("Context") .DefaultLabel(LOCTEXT("ColContext", "Context")) .ManualWidth(EnhancedInputTab::ContextColumnWidth) + SHeaderRow::Column("Action") .DefaultLabel(LOCTEXT("ColAction", "Action")) .ManualWidth(EnhancedInputTab::ActionColumnWidth) + SHeaderRow::Column("Key") .DefaultLabel(LOCTEXT("ColKey", "Key")) .ManualWidth(EnhancedInputTab::KeyColumnWidth) .OnGetMenuContent(FOnGetContent::CreateSP(this, &SEnhancedInputTab::MakeKeyFilterMenuContent)) + SHeaderRow::Column("State") .DefaultLabel(LOCTEXT("ColState", "Trigger State")) .ManualWidth(EnhancedInputTab::StateColumnWidth) + SHeaderRow::Column("Value") .DefaultLabel(LOCTEXT("ColValue", "Value")) .ManualWidth(EnhancedInputTab::ValueColumnWidth);
435 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(8.f, 8.f, 8.f, 4.f) [ SNew(STextBlock) .Text(LOCTEXT("Header", "Active Mapping Contexts (highest priority first)")) .Font(FAppStyle::GetFontStyle("HeadingExtraSmall")) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SExpandableArea) .AreaTitle(LOCTEXT("ContextFiltersTitle", "Context Filters")) .InitiallyCollapsed(false) .BodyContent() [ SAssignNew(FilterTagsContainer, SBox) .Padding(FMargin(4.f, 4.f)) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SExpandableArea) .AreaTitle(LOCTEXT("ActionFiltersTitle", "Action Filters")) .InitiallyCollapsed(false) .BodyContent() [ SAssignNew(ActionFilterTagsContainer, SBox) .Padding(FMargin(4.f, 4.f)) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SExpandableArea) .AreaTitle(LOCTEXT("KeyProfilesTitle", "Mappable Key Profiles")) .InitiallyCollapsed(false) .BodyContent() [ SNew(SVerticalBox) // Active profile display + SVerticalBox::Slot() .AutoHeight() .Padding(4.f, 4.f, 4.f, 2.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 6.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("ActiveProfileLabel", "Active Profile:")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([this]() -> FText { APlayerController* PC = WeakPC.Get(); if (!PC) { return LOCTEXT("NoPC", "(no player controller)"); } ULocalPlayer* LP = PC->GetLocalPlayer(); if (!LP) { return LOCTEXT("NoLP", "(no local player)"); } UEnhancedInputLocalPlayerSubsystem* EIS = LP->GetSubsystem<UEnhancedInputLocalPlayerSubsystem>(); if (!EIS) { return LOCTEXT("NoEIS", "(no EIS)"); } UEnhancedInputUserSettings* Settings = EIS->GetUserSettings(); if (!Settings) { return LOCTEXT("NoSettings", "(no user settings)"); } return FText::FromString(Settings->GetActiveKeyProfileId()); }) .ColorAndOpacity(FLinearColor(0.2f, 0.9f, 0.2f)) ] ] // Profile ID text entry + SVerticalBox::Slot() .AutoHeight() .Padding(4.f, 2.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 6.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("ProfileIdLabel", "Profile ID:")) ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SAssignNew(ProfileIdInput, SEditableTextBox) .HintText(LOCTEXT("ProfileIdHint", "Enter profile identifier...")) ] ] // Action buttons + SVerticalBox::Slot() .AutoHeight() .Padding(4.f, 2.f, 4.f, 4.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 6.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("SetProfileBtn", "Set Mapping Profile")) .OnClicked_Lambda([this]() -> FReply { if (!ProfileIdInput.IsValid()) { return FReply::Handled(); } const FString ProfileId = ProfileIdInput->GetText().ToString(); if (ProfileId.IsEmpty()) { return FReply::Handled(); } APlayerController* PC = WeakPC.Get(); if (!PC) { return FReply::Handled(); } ULocalPlayer* LP = PC->GetLocalPlayer(); if (!LP) { return FReply::Handled(); } UEnhancedInputLocalPlayerSubsystem* EIS = LP->GetSubsystem<UEnhancedInputLocalPlayerSubsystem>(); if (!EIS) { return FReply::Handled(); } UEnhancedInputUserSettings* Settings = EIS->GetUserSettings(); if (!Settings) { return FReply::Handled(); } Settings->SetActiveKeyProfile(ProfileId); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("ResetProfileBtn", "Reset to Default")) .OnClicked_Lambda([this]() -> FReply { APlayerController* PC = WeakPC.Get(); if (!PC) { return FReply::Handled(); } ULocalPlayer* LP = PC->GetLocalPlayer(); if (!LP) { return FReply::Handled(); } UEnhancedInputLocalPlayerSubsystem* EIS = LP->GetSubsystem<UEnhancedInputLocalPlayerSubsystem>(); if (!EIS) { return FReply::Handled(); } UEnhancedInputUserSettings* Settings = EIS->GetUserSettings(); if (!Settings) { return FReply::Handled(); } Settings->SetKeyProfileToDefault(); return FReply::Handled(); }) ] ] ] ] + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(ListView, SListView<TSharedPtr<FEnhancedInputDisplayItem>>) .ListItemsSource(&DisplayItems) .OnGenerateRow(this, &SEnhancedInputTab::OnGenerateRow) .HeaderRow(HeaderRow) .SelectionMode(ESelectionMode::Single) .OnSelectionChanged_Lambda([this](TSharedPtr<FEnhancedInputDisplayItem> Item, ESelectInfo::Type) { SelectedItem = Item; RebuildDetails(); }) ] // Shown when all rows are hidden by the active filters. + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Visibility_Lambda([this]() -> EVisibility { if (!DisplayItems.IsEmpty()) { return EVisibility::Collapsed; } const bool bAnyContextFilter = FilterContexts.ContainsByPredicate( [](const TWeakObjectPtr<UInputMappingContext>& W) { return W.IsValid(); }); const bool bAnyActionFilter = FilterActions.ContainsByPredicate( [](const TWeakObjectPtr<UInputAction>& W) { return W.IsValid(); }); const bool bAnyKeyTypeFilter = !bShowKeyboardKeys || !bShowGamepadKeys || !bShowTouchKeys; return (bAnyContextFilter || bAnyActionFilter || bAnyKeyTypeFilter) ? EVisibility::HitTestInvisible : EVisibility::Collapsed; }) .Text(LOCTEXT("AllFilteredOut", "All mappings are hidden by the active filters.")) .ColorAndOpacity(FLinearColor(0.5f, 0.5f, 0.5f)) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SBox) .MaxDesiredHeight(200.f) [ SAssignNew(DetailsBox, SBox) ] ] ] ]
659 Вызывает RebuildFilterTagsWidget()
660 Вызывает RebuildActionFilterTagsWidget()
661 Вызывает RebuildDetails()
```

<a id="sym-309422"></a>

## SEnhancedInputTab::Construct::__anon3a0d25800a02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 506 · function

```
FText SEnhancedInputTab::Construct::__anon3a0d25800a02()
```

Лямбда AST · строки 506–516

```
505 Захват лямбды — [this]
507 Объявляет — APlayerController* PC = WeakPC.Get();
508 Если (!PC)
508   Возвращает LOCTEXT("NoPC", "(no player controller)")
509 Объявляет — ULocalPlayer* LP = PC->GetLocalPlayer();
510 Если (!LP)
510   Возвращает LOCTEXT("NoLP", "(no local player)")
511 Объявляет — UEnhancedInputLocalPlayerSubsystem* EIS = LP->GetSubsystem<UEnhancedInputLocalPlayerSubsystem>();
512 Если (!EIS)
512   Возвращает LOCTEXT("NoEIS", "(no EIS)")
513 Объявляет — UEnhancedInputUserSettings* Settings = EIS->GetUserSettings();
514 Если (!Settings)
514   Возвращает LOCTEXT("NoSettings", "(no user settings)")
515 Возвращает FText::FromString(Settings->GetActiveKeyProfileId())
```

<a id="sym-309423"></a>

## SEnhancedInputTab::Construct::__anon3a0d25800b02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 559 · function

```
FReply SEnhancedInputTab::Construct::__anon3a0d25800b02()
```

Лямбда AST · строки 559–573

```
558 Захват лямбды — [this]
560 Если (!ProfileIdInput.IsValid())
560   Возвращает FReply::Handled()
561 Объявляет — const FString ProfileId = ProfileIdInput->GetText().ToString();
562 Если (ProfileId.IsEmpty())
562   Возвращает FReply::Handled()
563 Объявляет — APlayerController* PC = WeakPC.Get();
564 Если (!PC)
564   Возвращает FReply::Handled()
565 Объявляет — ULocalPlayer* LP = PC->GetLocalPlayer();
566 Если (!LP)
566   Возвращает FReply::Handled()
567 Объявляет — UEnhancedInputLocalPlayerSubsystem* EIS = LP->GetSubsystem<UEnhancedInputLocalPlayerSubsystem>();
568 Если (!EIS)
568   Возвращает FReply::Handled()
569 Объявляет — UEnhancedInputUserSettings* Settings = EIS->GetUserSettings();
570 Если (!Settings)
570   Возвращает FReply::Handled()
571 Вызывает Settings->SetActiveKeyProfile(ProfileId)
572 Возвращает FReply::Handled()
```

<a id="sym-309424"></a>

## SEnhancedInputTab::Construct::__anon3a0d25800c02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 582 · function

```
FReply SEnhancedInputTab::Construct::__anon3a0d25800c02()
```

Лямбда AST · строки 582–593

```
581 Захват лямбды — [this]
583 Объявляет — APlayerController* PC = WeakPC.Get();
584 Если (!PC)
584   Возвращает FReply::Handled()
585 Объявляет — ULocalPlayer* LP = PC->GetLocalPlayer();
586 Если (!LP)
586   Возвращает FReply::Handled()
587 Объявляет — UEnhancedInputLocalPlayerSubsystem* EIS = LP->GetSubsystem<UEnhancedInputLocalPlayerSubsystem>();
588 Если (!EIS)
588   Возвращает FReply::Handled()
589 Объявляет — UEnhancedInputUserSettings* Settings = EIS->GetUserSettings();
590 Если (!Settings)
590   Возвращает FReply::Handled()
591 Вызывает Settings->SetKeyProfileToDefault()
592 Возвращает FReply::Handled()
```

<a id="sym-309425"></a>

## SEnhancedInputTab::Construct::__anon3a0d25800d02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 612 · function

```
SEnhancedInputTab::Construct::__anon3a0d25800d02(TSharedPtr<FEnhancedInputDisplayItem> Item, ESelectInfo::Type)
```

Лямбда AST · строки 612–615

```
611 Захват лямбды — [this]
613 Записывает в SelectedItem значение Item
614 Вызывает RebuildDetails()
```

<a id="sym-309426"></a>

## SEnhancedInputTab::Construct::__anon3a0d25800e02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 625 · function

```
EVisibility SEnhancedInputTab::Construct::__anon3a0d25800e02()
```

Лямбда AST · строки 625–638

```
624 Захват лямбды — [this]
626 Если (!DisplayItems.IsEmpty())
628   Возвращает EVisibility::Collapsed
630 Объявляет — const bool bAnyContextFilter = FilterContexts.ContainsByPredicate( [](const TWeakObjectPtr<UInputMappingContext>& W) { return W.IsValid(); });
632 Объявляет — const bool bAnyActionFilter = FilterActions.ContainsByPredicate( [](const TWeakObjectPtr<UInputAction>& W) { return W.IsValid(); });
634 Объявляет — const bool bAnyKeyTypeFilter = !bShowKeyboardKeys || !bShowGamepadKeys || !bShowTouchKeys;
635 Возвращает (bAnyContextFilter || bAnyActionFilter || bAnyKeyTypeFilter) ? EVisibility::HitTestInvisible : EVisibility::Collapsed
```

<a id="sym-309427"></a>

## SEnhancedInputTab::Construct::__anon3a0d25800e02::__anon3a0d25800f02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 631 · function

```
SEnhancedInputTab::Construct::__anon3a0d25800e02::__anon3a0d25800f02(const TWeakObjectPtr<UInputMappingContext>& W)
```

Лямбда AST · строки 631–631

```
631 Захват лямбды — []
631 Возвращает W.IsValid()
```

<a id="sym-309428"></a>

## SEnhancedInputTab::Construct::__anon3a0d25800e02::__anon3a0d25801002

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 633 · function

```
SEnhancedInputTab::Construct::__anon3a0d25800e02::__anon3a0d25801002(const TWeakObjectPtr<UInputAction>& W)
```

Лямбда AST · строки 633–633

```
633 Захват лямбды — []
633 Возвращает W.IsValid()
```

<a id="sym-309429"></a>

## SEnhancedInputTab::Tick

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 664 · function

```
void SEnhancedInputTab::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 664–668

```
666 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
667 Вызывает RebuildDisplayItems()
```

<a id="sym-309430"></a>

## SEnhancedInputTab::RemoveFilterContext

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 670 · function

```
void SEnhancedInputTab::RemoveFilterContext(int32 Index)
```

AST · строки 670–677

```
672 Если (FilterContexts.IsValidIndex(Index))
674   Вызывает FilterContexts.RemoveAt(Index)
675   Вызывает RebuildFilterTagsWidget()
```

<a id="sym-309431"></a>

## SEnhancedInputTab::RemoveFilterAction

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 679 · function

```
void SEnhancedInputTab::RemoveFilterAction(int32 Index)
```

AST · строки 679–686

```
681 Если (FilterActions.IsValidIndex(Index))
683   Вызывает FilterActions.RemoveAt(Index)
684   Вызывает RebuildActionFilterTagsWidget()
```

<a id="sym-309432"></a>

## SEnhancedInputTab::MakeKeyFilterMenuContent

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 688 · function

```
TSharedRef<SWidget> SEnhancedInputTab::MakeKeyFilterMenuContent()
```

AST · строки 688–754

```
692 Возвращает SNew(SBox) .Padding(FMargin(4.f, 2.f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.f) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return bShowKeyboardKeys ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { bShowKeyboardKeys = (State == ECheckBoxState::Checked); }) [ SNew(STextBlock) .Text(LOCTEXT("ShowKeyboard", "Keyboard")) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.f) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return bShowGamepadKeys ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { bShowGamepadKeys = (State == ECheckBoxState::Checked); }) [ SNew(STextBlock) .Text(LOCTEXT("ShowGamepad", "Gamepad")) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.f) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return bShowTouchKeys ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { bShowTouchKeys = (State == ECheckBoxState::Checked); }) [ SNew(STextBlock) .Text(LOCTEXT("ShowTouch", "Touch")) ] ] ]
```

<a id="sym-309433"></a>

## SEnhancedInputTab::MakeKeyFilterMenuContent::__anon3a0d25801102

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 703 · function

```
SEnhancedInputTab::MakeKeyFilterMenuContent::__anon3a0d25801102()
```

Лямбда AST · строки 703–705

```
702 Захват лямбды — [this]
704 Возвращает bShowKeyboardKeys ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-309434"></a>

## SEnhancedInputTab::MakeKeyFilterMenuContent::__anon3a0d25801202

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 707 · function

```
SEnhancedInputTab::MakeKeyFilterMenuContent::__anon3a0d25801202(ECheckBoxState State)
```

Лямбда AST · строки 707–709

```
706 Захват лямбды — [this]
708 Записывает в bShowKeyboardKeys значение (State == ECheckBoxState::Checked)
```

<a id="sym-309435"></a>

## SEnhancedInputTab::MakeKeyFilterMenuContent::__anon3a0d25801302

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 722 · function

```
SEnhancedInputTab::MakeKeyFilterMenuContent::__anon3a0d25801302()
```

Лямбда AST · строки 722–724

```
721 Захват лямбды — [this]
723 Возвращает bShowGamepadKeys ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-309436"></a>

## SEnhancedInputTab::MakeKeyFilterMenuContent::__anon3a0d25801402

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 726 · function

```
SEnhancedInputTab::MakeKeyFilterMenuContent::__anon3a0d25801402(ECheckBoxState State)
```

Лямбда AST · строки 726–728

```
725 Захват лямбды — [this]
727 Записывает в bShowGamepadKeys значение (State == ECheckBoxState::Checked)
```

<a id="sym-309437"></a>

## SEnhancedInputTab::MakeKeyFilterMenuContent::__anon3a0d25801502

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 741 · function

```
SEnhancedInputTab::MakeKeyFilterMenuContent::__anon3a0d25801502()
```

Лямбда AST · строки 741–743

```
740 Захват лямбды — [this]
742 Возвращает bShowTouchKeys ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-309438"></a>

## SEnhancedInputTab::MakeKeyFilterMenuContent::__anon3a0d25801602

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 745 · function

```
SEnhancedInputTab::MakeKeyFilterMenuContent::__anon3a0d25801602(ECheckBoxState State)
```

Лямбда AST · строки 745–747

```
744 Захват лямбды — [this]
746 Записывает в bShowTouchKeys значение (State == ECheckBoxState::Checked)
```

<a id="sym-309439"></a>

## SEnhancedInputTab::RebuildFilterTagsWidget

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 756 · function

```
void SEnhancedInputTab::RebuildFilterTagsWidget()
```

AST · строки 756–882

```
758 Объявляет — TSharedRef<SVerticalBox> Content = SNew(SVerticalBox);
761 Объявляет — const int32 ValidCount = FilterContexts.FilterByPredicate( [](const TWeakObjectPtr<UInputMappingContext>& W) { return W.IsValid(); }).Num();
765 Операция — Content->AddSlot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 4.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(ValidCount == 0 ? LOCTEXT("FilterNone", "No filter active — showing all contexts") : FText::Format(LOCTEXT("FilterActive", "Filtering to {0} context(s)"), FText::AsNumber(ValidCount))) .ColorAndOpacity(ValidCount == 0 ? FSlateColor(FLinearColor(0.5f, 0.5f, 0.5f)) : FSlateColor(FSlateColor::UseForeground())) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("AddFilterTooltip", "Add a context filter slot")) .OnClicked_Lambda([this]() -> FReply { FilterContexts.Add(nullptr); RebuildFilterTagsWidget(); return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Plus")) .DesiredSizeOverride(FVector2D(16.f, 16.f)) ] ] ]
806 Цикл — for (int32 i = 0; i < FilterContexts.Num(); ++i)
808   Объявляет — const int32 CapturedIndex = i;
810   Операция — Content->AddSlot() .AutoHeight() .Padding(0.f, 1.f) [ SNew(SHorizontalBox) // Array index badge + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 6.f, 0.f) [ SNew(STextBlock) .Text(FText::AsNumber(i)) .ColorAndOpacity(FLinearColor(0.5f, 0.5f, 0.5f)) .MinDesiredWidth(18.f) ] // UE property-style asset picker + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UInputMappingContext::StaticClass()) .ObjectPath(TAttribute<FString>::CreateLambda([this, CapturedIndex]() -> FString { if (FilterContexts.IsValidIndex(CapturedIndex)) { if (const UInputMappingContext* IMC = FilterContexts[CapturedIndex].Get()) { return IMC->GetPathName(); } } return FString(); })) .OnObjectChanged(FOnSetObject::CreateLambda([this, CapturedIndex](const FAssetData& AssetData) { if (FilterContexts.IsValidIndex(CapturedIndex)) { FilterContexts[CapturedIndex] = Cast<UInputMappingContext>(AssetData.GetAsset()); RebuildFilterTagsWidget(); } })) .AllowClear(true) .DisplayUseSelected(true) .DisplayBrowse(true) ] // Delete-slot button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("RemoveFilterTooltip", "Remove this filter slot")) .OnClicked_Lambda([this, CapturedIndex]() -> FReply { RemoveFilterContext(CapturedIndex); return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) .DesiredSizeOverride(FVector2D(16.f, 16.f)) ] ] ]
881 Вызывает FilterTagsContainer->SetContent(Content)
```

<a id="sym-309440"></a>

## SEnhancedInputTab::RebuildFilterTagsWidget::__anon3a0d25801702

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 762 · function

```
SEnhancedInputTab::RebuildFilterTagsWidget::__anon3a0d25801702(const TWeakObjectPtr<UInputMappingContext>& W)
```

Лямбда AST · строки 762–762

```
762 Захват лямбды — []
762 Возвращает W.IsValid()
```

<a id="sym-309441"></a>

## SEnhancedInputTab::RebuildFilterTagsWidget::__anon3a0d25801802

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 792 · function

```
FReply SEnhancedInputTab::RebuildFilterTagsWidget::__anon3a0d25801802()
```

Лямбда AST · строки 792–796

```
791 Захват лямбды — [this]
793 Вызывает FilterContexts.Add(nullptr)
794 Вызывает RebuildFilterTagsWidget()
795 Возвращает FReply::Handled()
```

<a id="sym-309442"></a>

## SEnhancedInputTab::RebuildFilterTagsWidget::__anon3a0d25801902

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 835 · function

```
FString SEnhancedInputTab::RebuildFilterTagsWidget::__anon3a0d25801902()
```

Лямбда AST · строки 835–844

```
834 Захват лямбды — [this, CapturedIndex]
836 Если (FilterContexts.IsValidIndex(CapturedIndex))
838   Если (const UInputMappingContext* IMC = FilterContexts[CapturedIndex].Get())
840     Возвращает IMC->GetPathName()
843 Возвращает FString()
```

<a id="sym-309443"></a>

## SEnhancedInputTab::RebuildFilterTagsWidget::__anon3a0d25801a02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 846 · function

```
SEnhancedInputTab::RebuildFilterTagsWidget::__anon3a0d25801a02(const FAssetData& AssetData)
```

Лямбда AST · строки 846–852

```
845 Захват лямбды — [this, CapturedIndex]
847 Если (FilterContexts.IsValidIndex(CapturedIndex))
849   Записывает в FilterContexts[CapturedIndex] значение Cast<UInputMappingContext>(AssetData.GetAsset())
850   Вызывает RebuildFilterTagsWidget()
```

<a id="sym-309444"></a>

## SEnhancedInputTab::RebuildFilterTagsWidget::__anon3a0d25801b02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 868 · function

```
FReply SEnhancedInputTab::RebuildFilterTagsWidget::__anon3a0d25801b02()
```

Лямбда AST · строки 868–871

```
867 Захват лямбды — [this, CapturedIndex]
869 Вызывает RemoveFilterContext(CapturedIndex)
870 Возвращает FReply::Handled()
```

<a id="sym-309445"></a>

## SEnhancedInputTab::RebuildActionFilterTagsWidget

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 884 · function

```
void SEnhancedInputTab::RebuildActionFilterTagsWidget()
```

AST · строки 884–1009

```
886 Объявляет — TSharedRef<SVerticalBox> Content = SNew(SVerticalBox);
888 Объявляет — const int32 ValidCount = FilterActions.FilterByPredicate( [](const TWeakObjectPtr<UInputAction>& W) { return W.IsValid(); }).Num();
892 Операция — Content->AddSlot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 4.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(ValidCount == 0 ? LOCTEXT("ActionFilterNone", "No filter active — showing all actions") : FText::Format(LOCTEXT("ActionFilterActive", "Filtering to {0} action(s)"), FText::AsNumber(ValidCount))) .ColorAndOpacity(ValidCount == 0 ? FSlateColor(FLinearColor(0.5f, 0.5f, 0.5f)) : FSlateColor(FSlateColor::UseForeground())) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("AddActionFilterTooltip", "Add an action filter slot")) .OnClicked_Lambda([this]() -> FReply { FilterActions.Add(nullptr); RebuildActionFilterTagsWidget(); return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Plus")) .DesiredSizeOverride(FVector2D(16.f, 16.f)) ] ] ]
933 Цикл — for (int32 i = 0; i < FilterActions.Num(); ++i)
935   Объявляет — const int32 CapturedIndex = i;
937   Операция — Content->AddSlot() .AutoHeight() .Padding(0.f, 1.f) [ SNew(SHorizontalBox) // Array index badge + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 6.f, 0.f) [ SNew(STextBlock) .Text(FText::AsNumber(i)) .ColorAndOpacity(FLinearColor(0.5f, 0.5f, 0.5f)) .MinDesiredWidth(18.f) ] // UE property-style asset picker + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UInputAction::StaticClass()) .ObjectPath(TAttribute<FString>::CreateLambda([this, CapturedIndex]() -> FString { if (FilterActions.IsValidIndex(CapturedIndex)) { if (const UInputAction* IA = FilterActions[CapturedIndex].Get()) { return IA->GetPathName(); } } return FString(); })) .OnObjectChanged(FOnSetObject::CreateLambda([this, CapturedIndex](const FAssetData& AssetData) { if (FilterActions.IsValidIndex(CapturedIndex)) { FilterActions[CapturedIndex] = Cast<UInputAction>(AssetData.GetAsset()); RebuildActionFilterTagsWidget(); } })) .AllowClear(true) .DisplayUseSelected(true) .DisplayBrowse(true) ] // Delete-slot button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("RemoveActionFilterTooltip", "Remove this filter slot")) .OnClicked_Lambda([this, CapturedIndex]() -> FReply { RemoveFilterAction(CapturedIndex); return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) .DesiredSizeOverride(FVector2D(16.f, 16.f)) ] ] ]
1008 Вызывает ActionFilterTagsContainer->SetContent(Content)
```

<a id="sym-309446"></a>

## SEnhancedInputTab::RebuildActionFilterTagsWidget::__anon3a0d25801c02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 889 · function

```
SEnhancedInputTab::RebuildActionFilterTagsWidget::__anon3a0d25801c02(const TWeakObjectPtr<UInputAction>& W)
```

Лямбда AST · строки 889–889

```
889 Захват лямбды — []
889 Возвращает W.IsValid()
```

<a id="sym-309447"></a>

## SEnhancedInputTab::RebuildActionFilterTagsWidget::__anon3a0d25801d02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 919 · function

```
FReply SEnhancedInputTab::RebuildActionFilterTagsWidget::__anon3a0d25801d02()
```

Лямбда AST · строки 919–923

```
918 Захват лямбды — [this]
920 Вызывает FilterActions.Add(nullptr)
921 Вызывает RebuildActionFilterTagsWidget()
922 Возвращает FReply::Handled()
```

<a id="sym-309448"></a>

## SEnhancedInputTab::RebuildActionFilterTagsWidget::__anon3a0d25801e02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 962 · function

```
FString SEnhancedInputTab::RebuildActionFilterTagsWidget::__anon3a0d25801e02()
```

Лямбда AST · строки 962–971

```
961 Захват лямбды — [this, CapturedIndex]
963 Если (FilterActions.IsValidIndex(CapturedIndex))
965   Если (const UInputAction* IA = FilterActions[CapturedIndex].Get())
967     Возвращает IA->GetPathName()
970 Возвращает FString()
```

<a id="sym-309449"></a>

## SEnhancedInputTab::RebuildActionFilterTagsWidget::__anon3a0d25801f02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 973 · function

```
SEnhancedInputTab::RebuildActionFilterTagsWidget::__anon3a0d25801f02(const FAssetData& AssetData)
```

Лямбда AST · строки 973–979

```
972 Захват лямбды — [this, CapturedIndex]
974 Если (FilterActions.IsValidIndex(CapturedIndex))
976   Записывает в FilterActions[CapturedIndex] значение Cast<UInputAction>(AssetData.GetAsset())
977   Вызывает RebuildActionFilterTagsWidget()
```

<a id="sym-309450"></a>

## SEnhancedInputTab::RebuildActionFilterTagsWidget::__anon3a0d25802002

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 995 · function

```
FReply SEnhancedInputTab::RebuildActionFilterTagsWidget::__anon3a0d25802002()
```

Лямбда AST · строки 995–998

```
994 Захват лямбды — [this, CapturedIndex]
996 Вызывает RemoveFilterAction(CapturedIndex)
997 Возвращает FReply::Handled()
```

<a id="sym-309451"></a>

## SEnhancedInputTab::RebuildDisplayItems

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 1011 · function

```
void SEnhancedInputTab::RebuildDisplayItems()
```

AST · строки 1011–1213

```
1014 Объявляет — TArray<TSharedPtr<FEnhancedInputDisplayItem>> NewItems;
1016 Объявляет — APlayerController* PC = WeakPC.Get();
1017 Объявляет — ULocalPlayer* LP = PC ? PC->GetLocalPlayer() : nullptr;
1018 Объявляет — UEnhancedInputLocalPlayerSubsystem* EIS = LP ? LP->GetSubsystem<UEnhancedInputLocalPlayerSubsystem>() : nullptr;
1020 Объявляет — UEnhancedPlayerInput* PlayerInput = EIS ? EIS->GetPlayerInput() : nullptr;
1022 Если (PlayerInput)
1025   Объявляет — TArray<TPair<UInputMappingContext*, int32>> SortedContexts;
1026   Цикл — for (TObjectIterator<UInputMappingContext> ContextIt; ContextIt; ++ContextIt)
1028     Объявляет — UInputMappingContext* IMC = *ContextIt;
1029     Объявляет — int32 Priority = -1;
1030     Если (IMC && EIS->HasMappingContext(IMC, Priority))
1032       Вызывает SortedContexts.Emplace(IMC, Priority)
1035   Вызывает SortedContexts.Sort([](const TPair<UInputMappingContext*, int32>& A, const TPair<UInputMappingContext*, int32>& B) { return A.Value > B.Value; })
1041   Перебор — for (const TPair<UInputMappingContext*, int32>& ContextPair : SortedContexts)
1043     Объявляет — UInputMappingContext* IMC = ContextPair.Key;
1044     Объявляет — const int32 Priority = ContextPair.Value;
1047     Объявляет — const bool bHasValidFilter = FilterContexts.ContainsByPredicate( [](const TWeakObjectPtr<UInputMappingContext>& W) { return W.IsValid(); });
1049     Если (bHasValidFilter)
1051       Объявляет — const bool bPassesFilter = FilterContexts.ContainsByPredicate( [IMC](const TWeakObjectPtr<UInputMappingContext>& W) { return W.Get() == IMC; });
1053       Если (!bPassesFilter)
1055         Переходит к следующей итерации — continue;
1060     Объявляет — TSharedPtr<FEnhancedInputDisplayItem> Header = MakeShared<FEnhancedInputDisplayItem>();
1061     Записывает в Header->bIsHeader значение true
1062     Записывает в Header->ContextName значение FText::FromString(IMC->GetName())
1063     Записывает в Header->Priority значение Priority
1064     Записывает в Header->WeakAsset значение IMC
1065     Вызывает NewItems.Add(MoveTemp(Header))
1069     Объявляет — TSharedPtr<FEnhancedInputDisplayItem> InfoRow = MakeShared<FEnhancedInputDisplayItem>();
1070     Записывает в InfoRow->bIsInputModeInfo значение true
1071     Записывает в InfoRow->WeakAsset значение IMC
1073     Объявляет — const EMappingContextInputModeFilterOptions FilterOptions = IMC->GetInputModeFilterOptions();
1074     Записывает в InfoRow->FilterOptionsOrdinal значение static_cast<uint8>(FilterOptions)
1075     Записывает в InfoRow->RegTrackingModeOrdinal значение static_cast<uint8>(IMC->GetRegistrationTrackingMode())
1076     Записывает в InfoRow->bShouldApplyModeFilter значение IMC->ShouldFilterMappingByInputMode()
1078     Если (FilterOptions == EMappingContextInputModeFilterOptions::UseCustomQuery)
1080       Объявляет — const FGameplayTagQuery Query = IMC->GetInputModeQuery();
1081       Записывает в InfoRow->ModeQueryText значение Query.IsEmpty() ? LOCTEXT("ModeQueryEmpty", "(empty)") : FText::FromString(Query.GetDescription())
1085     Иначе
1085       Если (FilterOptions == EMappingContextInputModeFilterOptions::UseProjectDefaultQuery)
1087         Записывает в InfoRow->ModeQueryText значение LOCTEXT("ModeQueryDefault", "(project default)")
1089       Иначе
1091         Записывает в InfoRow->ModeQueryText значение LOCTEXT("ModeQueryNone", "—")
1094     Если (InfoRow->bShouldApplyModeFilter)
1096       Записывает в InfoRow->bPassesModeFilter значение IMC->GetInputModeQuery().Matches(EIS->GetInputMode())
1099     Вызывает NewItems.Add(MoveTemp(InfoRow))
1103     Объявляет — TArray<TSharedPtr<FEnhancedInputDisplayItem>> ContextRows;
1104     Перебор — for (const FEnhancedActionKeyMapping& Mapping : IMC->GetMappings())
1106       Если (!Mapping.Action || Mapping.bShouldBeIgnored)
1108         Переходит к следующей итерации — continue;
1113       Объявляет — const bool bHasValidActionFilter = FilterActions.ContainsByPredicate( [](const TWeakObjectPtr<UInputAction>& W) { return W.IsValid(); });
1115       Если (bHasValidActionFilter && !FilterActions.ContainsByPredicate( [&Mapping](const TWeakObjectPtr<UInputAction>& W) { return W.Get() == Mapping.Action.Get(); }))
1118         Переходит к следующей итерации — continue;
1124       Объявляет — const bool bIsGamepadKey = Mapping.Key.IsGamepadKey();
1125       Объявляет — const bool bIsTouchKey = Mapping.Key.IsTouch();
1126       Объявляет — const bool bIsKeyboardKey = !bIsGamepadKey && !bIsTouchKey;
1127       Если ((bIsGamepadKey && !bShowGamepadKeys) || (bIsTouchKey && !bShowTouchKeys) || (bIsKeyboardKey && !bShowKeyboardKeys))
1131         Переходит к следующей итерации — continue;
1135       Объявляет — const FInputActionInstance* Instance = PlayerInput->FindActionInstanceData(Mapping.Action);
1137       Объявляет — TSharedPtr<FEnhancedInputDisplayItem> Row = MakeShared<FEnhancedInputDisplayItem>();
1138       Записывает в Row->bIsHeader значение false
1139       Записывает в Row->ActionName значение FText::FromString(Mapping.Action->GetName())
1140       Записывает в Row->BoundKey значение Mapping.Key
1141       Записывает в Row->WeakAsset значение Mapping.Action.Get()
1143       Если (Instance)
1145         Записывает в Row->TriggerEventOrdinal значение static_cast<uint8>(Instance->GetTriggerEvent())
1146         Записывает в Row->ValueText значение FText::FromString(Instance->GetValue().ToString())
1148       Иначе
1150         Записывает в Row->TriggerEventOrdinal значение 0
1151         Записывает в Row->ValueText значение LOCTEXT("NoValue", "-")
1154       Вызывает ContextRows.Add(MoveTemp(Row))
1157     Вызывает ContextRows.Sort([](const TSharedPtr<FEnhancedInputDisplayItem>& A, const TSharedPtr<FEnhancedInputDisplayItem>& B) { return A->ActionName.CompareTo(B->ActionName) < 0; })
1163     Перебор — for (TSharedPtr<FEnhancedInputDisplayItem>& Row : ContextRows)
1165       Вызывает NewItems.Add(MoveTemp(Row))
1175 Объявляет — bool bStructureChanged = (NewItems.Num() != DisplayItems.Num());
1176 Если (!bStructureChanged)
1178   Цикл — for (int32 i = 0; i < NewItems.Num() && !bStructureChanged; ++i)
1180     Объявляет — const FEnhancedInputDisplayItem& N = *NewItems[i];
1181     Объявляет — const FEnhancedInputDisplayItem& D = *DisplayItems[i];
1182     Записывает в bStructureChanged значение N.bIsHeader != D.bIsHeader || N.bIsInputModeInfo != D.bIsInputModeInfo || N.Priority != D.Priority || N.BoundKey != D.BoundKey || N.FilterOptionsOrdinal != D.FilterOptionsOrdinal || N.RegTrackingModeOrdinal != D.RegTrackingModeOrdinal || N.WeakAsset != D.WeakAsset || N.ContextName.ToString() != D.ContextName.ToString() || N.ActionName.ToString() != D.ActionName.ToString() || N.ModeQueryText.ToString() != D.ModeQueryText.ToString()
1196 Если (bStructureChanged)
1198   Записывает в DisplayItems значение MoveTemp(NewItems)
1199   Вызывает ListView->RequestListRefresh()
1201 Иначе
1204   Цикл — for (int32 i = 0; i < NewItems.Num(); ++i)
1206     Записывает в DisplayItems[i]->TriggerEventOrdinal значение NewItems[i]->TriggerEventOrdinal
1207     Записывает в DisplayItems[i]->ValueText значение NewItems[i]->ValueText
1208     Записывает в DisplayItems[i]->bShouldApplyModeFilter значение NewItems[i]->bShouldApplyModeFilter
1209     Записывает в DisplayItems[i]->bPassesModeFilter значение NewItems[i]->bPassesModeFilter
```

<a id="sym-309452"></a>

## SEnhancedInputTab::RebuildDisplayItems::__anon3a0d25802102

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 1037 · function

```
SEnhancedInputTab::RebuildDisplayItems::__anon3a0d25802102(const TPair<UInputMappingContext*, int32>& A, const TPair<UInputMappingContext*, int32>& B)
```

Лямбда AST · строки 1037–1039

```
1035 Захват лямбды — []
1038 Возвращает A.Value > B.Value
```

<a id="sym-309453"></a>

## SEnhancedInputTab::RebuildDisplayItems::__anon3a0d25802202

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 1048 · function

```
SEnhancedInputTab::RebuildDisplayItems::__anon3a0d25802202(const TWeakObjectPtr<UInputMappingContext>& W)
```

Лямбда AST · строки 1048–1048

```
1048 Захват лямбды — []
1048 Возвращает W.IsValid()
```

<a id="sym-309454"></a>

## SEnhancedInputTab::RebuildDisplayItems::__anon3a0d25802302

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 1052 · function

```
SEnhancedInputTab::RebuildDisplayItems::__anon3a0d25802302(const TWeakObjectPtr<UInputMappingContext>& W)
```

Лямбда AST · строки 1052–1052

```
1052 Захват лямбды — [IMC]
1052 Возвращает W.Get() == IMC
```

<a id="sym-309455"></a>

## SEnhancedInputTab::RebuildDisplayItems::__anon3a0d25802402

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 1114 · function

```
SEnhancedInputTab::RebuildDisplayItems::__anon3a0d25802402(const TWeakObjectPtr<UInputAction>& W)
```

Лямбда AST · строки 1114–1114

```
1114 Захват лямбды — []
1114 Возвращает W.IsValid()
```

<a id="sym-309456"></a>

## SEnhancedInputTab::RebuildDisplayItems::__anon3a0d25802502

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 1116 · function

```
SEnhancedInputTab::RebuildDisplayItems::__anon3a0d25802502(const TWeakObjectPtr<UInputAction>& W)
```

Лямбда AST · строки 1116–1116

```
1116 Захват лямбды — [&Mapping]
1116 Возвращает W.Get() == Mapping.Action.Get()
```

<a id="sym-309457"></a>

## SEnhancedInputTab::RebuildDisplayItems::__anon3a0d25802602

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 1159 · function

```
SEnhancedInputTab::RebuildDisplayItems::__anon3a0d25802602(const TSharedPtr<FEnhancedInputDisplayItem>& A, const TSharedPtr<FEnhancedInputDisplayItem>& B)
```

Лямбда AST · строки 1159–1161

```
1157 Захват лямбды — []
1160 Возвращает A->ActionName.CompareTo(B->ActionName) < 0
```

<a id="sym-309458"></a>

## SEnhancedInputTab::OnGenerateRow

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 1215 · function

```
TSharedRef<ITableRow> SEnhancedInputTab::OnGenerateRow(TSharedPtr<FEnhancedInputDisplayItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1215–1231

```
1217 Если (Item->bIsHeader)
1219   Возвращает SNew(SEnhancedInputContextHeaderRow, OwnerTable) .Item(Item)
1223 Если (Item->bIsInputModeInfo)
1225   Возвращает SNew(SEnhancedInputModeInfoRow, OwnerTable) .Item(Item)
1229 Возвращает SNew(SEnhancedInputRow, OwnerTable) .Item(Item)
```

<a id="sym-309459"></a>

## SEnhancedInputTab::RebuildDetails

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 1233 · function

```
void SEnhancedInputTab::RebuildDetails()
```

AST · строки 1233–1405

```
1235 Если (!DetailsBox.IsValid())
1235   Завершает вызов без значения
1237 Если (!SelectedItem.IsValid())
1239   Вызывает DetailsBox->SetContent( SNew(SBox).Padding(FMargin(8.f)) [ SNew(STextBlock) .Text(LOCTEXT("NoSelection", "Select a row to view details.")) .ColorAndOpacity(FLinearColor(0.5f, 0.5f, 0.5f)) ] )
1247   Завершает вызов без значения
1250 Объявляет — TSharedRef<SScrollBox> ScrollBox = SNew(SScrollBox);
1252 Объявляет — auto MakeRow = [](FText Label, TSharedRef<SWidget> Value) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Label) .ColorAndOpacity(FLinearColor(0.6f, 0.6f, 0.6f)) .MinDesiredWidth(160.f) ] + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ Value ]; };
1268 Объявляет — auto AddRow = [&](FText Label, TSharedRef<SWidget> Value) { ScrollBox->AddSlot().Padding(FMargin(8.f, 3.f))[ MakeRow(MoveTemp(Label), Value) ]; };
1273 Объявляет — auto AddTextRow = [&](FText Label, FText Value, FLinearColor Color = FLinearColor(0.9f, 0.9f, 0.9f)) { AddRow(MoveTemp(Label), SNew(STextBlock).Text(MoveTemp(Value)).ColorAndOpacity(Color)); };
1278 Объявляет — auto MakeAssetWidget = [](FText Name, TWeakObjectPtr<const UObject> WeakAsset) -> TSharedRef<SWidget> { if (WeakAsset.IsValid()) { return SNew(SHyperlink) .Text(Name) .Style(&GetYellowHyperlinkStyle()) .OnNavigate(FSimpleDelegate::CreateLambda([WeakAsset]() { OpenAssetEditor(WeakAsset); })); } return SNew(STextBlock).Text(Name).ColorAndOpacity(FLinearColor(0.9f, 0.9f, 0.9f)); };
1293 Если (SelectedItem->bIsHeader || SelectedItem->bIsInputModeInfo)
1295   Объявляет — const UInputMappingContext* IMC = Cast<const UInputMappingContext>(SelectedItem->WeakAsset.Get());
1298   Объявляет — const FText DisplayName = IMC ? FText::FromString(IMC->GetName()) : (SelectedItem->bIsHeader ? SelectedItem->ContextName : LOCTEXT("UnknownIMC", "(unknown)"));
1301   Вызывает AddRow(LOCTEXT("DetailIMCName", "Context:"), MakeAssetWidget(DisplayName, SelectedItem->WeakAsset))
1303   Если (IMC)
1305     Вызывает AddTextRow(LOCTEXT("DetailIMCPath", "Full Path:"), FText::FromString(IMC->GetPathName()), FLinearColor(0.5f, 0.5f, 0.5f))
1310   Если (SelectedItem->bIsHeader)
1312     Вызывает AddTextRow(LOCTEXT("DetailIMCPriority", "Priority:"), FText::AsNumber(SelectedItem->Priority))
1315   Если (IMC)
1318     Объявляет — const EMappingContextInputModeFilterOptions FilterOptions = IMC->GetInputModeFilterOptions();
1319     Объявляет — FText FilterText;
1320     Выбор ветви — switch (FilterOptions)
1322       Ветка EMappingContextInputModeFilterOptions::UseCustomQuery
1323         Записывает в FilterText значение LOCTEXT("FilterCustom", "Custom Query")
1323         Выходит из ближайшего цикла или switch — break;
1324       Ветка EMappingContextInputModeFilterOptions::DoNotFilter
1325         Записывает в FilterText значение LOCTEXT("FilterDisabled", "Don't Filter")
1325         Выходит из ближайшего цикла или switch — break;
1326       Ветка default
1327         Записывает в FilterText значение LOCTEXT("FilterDefault", "Project Default")
1327         Выходит из ближайшего цикла или switch — break;
1329     Вызывает AddTextRow(LOCTEXT("DetailFilterMode", "Filter Mode:"), FilterText)
1332     Объявляет — FText QueryText;
1333     Если (FilterOptions == EMappingContextInputModeFilterOptions::UseCustomQuery)
1335       Объявляет — const FGameplayTagQuery Query = IMC->GetInputModeQuery();
1336       Записывает в QueryText значение Query.IsEmpty() ? LOCTEXT("QueryEmpty", "(empty)") : FText::FromString(Query.GetDescription())
1340     Иначе
1340       Если (FilterOptions == EMappingContextInputModeFilterOptions::UseProjectDefaultQuery)
1342         Записывает в QueryText значение LOCTEXT("QueryDefault", "(project default)")
1344       Иначе
1346         Записывает в QueryText значение LOCTEXT("QueryNA", "—")
1348     Вызывает AddTextRow(LOCTEXT("DetailModeQuery", "Mode Query:"), QueryText, FLinearColor(0.7f, 0.7f, 0.7f))
1351     Если (IMC->ShouldFilterMappingByInputMode())
1353       Объявляет — APlayerController* PC = WeakPC.Get();
1354       Объявляет — ULocalPlayer* LP = PC ? PC->GetLocalPlayer() : nullptr;
1355       Объявляет — UEnhancedInputLocalPlayerSubsystem* EIS = LP ? LP->GetSubsystem<UEnhancedInputLocalPlayerSubsystem>() : nullptr;
1357       Если (EIS)
1359         Объявляет — const bool bPasses = IMC->GetInputModeQuery().Matches(EIS->GetInputMode());
1360         Вызывает AddTextRow(LOCTEXT("DetailPassesFilter", "Passes Filter:"), bPasses ? LOCTEXT("PassesYes", "Yes") : LOCTEXT("PassesNo", "No"), bPasses ? FLinearColor(0.2f, 0.85f, 0.2f) : FLinearColor(0.9f, 0.55f, 0.1f))
1365     Иначе
1367       Вызывает AddTextRow(LOCTEXT("DetailPassesFilter", "Passes Filter:"), LOCTEXT("PassesNA", "—"), FLinearColor(0.5f, 0.5f, 0.5f))
1372     Объявляет — const EMappingContextRegistrationTrackingMode RegMode = IMC->GetRegistrationTrackingMode();
1373     Вызывает AddTextRow(LOCTEXT("DetailRegTracking", "Reg Tracking:"), RegMode == EMappingContextRegistrationTrackingMode::CountRegistrations ? LOCTEXT("CountRegistrations", "Count Registrations") : LOCTEXT("RegUntracked", "Untracked"))
1379 Иначе
1382   Вызывает AddRow(LOCTEXT("DetailActionName", "Action:"), MakeAssetWidget(SelectedItem->ActionName, SelectedItem->WeakAsset))
1385   Если (SelectedItem->WeakAsset.IsValid())
1387     Вызывает AddTextRow(LOCTEXT("DetailActionPath", "Full Path:"), FText::FromString(SelectedItem->WeakAsset->GetPathName()), FLinearColor(0.5f, 0.5f, 0.5f))
1392   Вызывает AddTextRow(LOCTEXT("DetailBoundKey", "Bound Key:"), FText::FromString(SelectedItem->BoundKey.ToString()), FLinearColor(0.7f, 0.7f, 0.7f))
1396   Вызывает AddRow(LOCTEXT("DetailTriggerState", "Trigger State:"), SNew(STextBlock) .Text(GetTriggerEventName(SelectedItem->TriggerEventOrdinal)) .ColorAndOpacity(GetTriggerEventColor(SelectedItem->TriggerEventOrdinal)))
1401   Вызывает AddTextRow(LOCTEXT("DetailCurrentValue", "Current Value:"), SelectedItem->ValueText)
1404 Вызывает DetailsBox->SetContent(ScrollBox)
```

<a id="sym-309460"></a>

## SEnhancedInputTab::RebuildDetails::__anon3a0d25802702

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 1253 · function

```
TSharedRef<SWidget> SEnhancedInputTab::RebuildDetails::__anon3a0d25802702(FText Label, TSharedRef<SWidget> Value)
```

Лямбда AST · строки 1253–1266

```
1252 Захват лямбды — []
1254 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Label) .ColorAndOpacity(FLinearColor(0.6f, 0.6f, 0.6f)) .MinDesiredWidth(160.f) ] + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ Value ]
```

<a id="sym-309461"></a>

## SEnhancedInputTab::RebuildDetails::__anon3a0d25802802

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 1269 · function

```
SEnhancedInputTab::RebuildDetails::__anon3a0d25802802(FText Label, TSharedRef<SWidget> Value)
```

Лямбда AST · строки 1269–1271

```
1268 Захват лямбды — [&]
1270 Операция — ScrollBox->AddSlot().Padding(FMargin(8.f, 3.f))[ MakeRow(MoveTemp(Label), Value) ]
```

<a id="sym-309462"></a>

## SEnhancedInputTab::RebuildDetails::__anon3a0d25802902

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 1274 · function

```
SEnhancedInputTab::RebuildDetails::__anon3a0d25802902(FText Label, FText Value, FLinearColor Color = FLinearColor(0.9f, 0.9f, 0.9f))
```

Лямбда AST · строки 1274–1276

```
1273 Захват лямбды — [&]
1275 Вызывает AddRow(MoveTemp(Label), SNew(STextBlock).Text(MoveTemp(Value)).ColorAndOpacity(Color))
```

<a id="sym-309463"></a>

## SEnhancedInputTab::RebuildDetails::__anon3a0d25802a02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 1279 · function

```
TSharedRef<SWidget> SEnhancedInputTab::RebuildDetails::__anon3a0d25802a02(FText Name, TWeakObjectPtr<const UObject> WeakAsset)
```

Лямбда AST · строки 1279–1291

```
1278 Захват лямбды — []
1280 Если (WeakAsset.IsValid())
1282   Возвращает SNew(SHyperlink) .Text(Name) .Style(&GetYellowHyperlinkStyle()) .OnNavigate(FSimpleDelegate::CreateLambda([WeakAsset]() { OpenAssetEditor(WeakAsset); }))
1290 Возвращает SNew(STextBlock).Text(Name).ColorAndOpacity(FLinearColor(0.9f, 0.9f, 0.9f))
```

<a id="sym-309464"></a>

## SEnhancedInputTab::RebuildDetails::__anon3a0d25802a02::__anon3a0d25802b02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.cpp, строка 1286 · function

```
SEnhancedInputTab::RebuildDetails::__anon3a0d25802a02::__anon3a0d25802b02()
```

Лямбда AST · строки 1286–1288

```
1285 Захват лямбды — [WeakAsset]
1287 Вызывает OpenAssetEditor(WeakAsset)
```

<a id="sym-309465"></a>

## SEnhancedInputTab::SLATE_BEGIN_ARGS

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.h, строка 47 · function

```
SEnhancedInputTab::SLATE_BEGIN_ARGS(SEnhancedInputTab)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-309466"></a>

## SEnhancedInputTab::SLATE_ARGUMENT

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.h, строка 48 · prototype

```
SEnhancedInputTab::SLATE_ARGUMENT(TWeakObjectPtr<APlayerController>,PlayerController)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-309467"></a>

## SEnhancedInputTab::~SEnhancedInputTab

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.h, строка 52 · prototype

```
SEnhancedInputTab::~SEnhancedInputTab()
```

[Разбор связанной реализации](symbols-0310.md#sym-309397)

<a id="sym-309468"></a>

## SEnhancedInputTab::Tick

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.h, строка 53 · prototype

```
void SEnhancedInputTab::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0310.md#sym-309429)

<a id="sym-309469"></a>

## SEnhancedInputTab::SetPlayerController

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.h, строка 55 · prototype

```
void SEnhancedInputTab::SetPlayerController(APlayerController * PC)
```

[Разбор связанной реализации](symbols-0310.md#sym-309398)

<a id="sym-309470"></a>

## SEnhancedInputTab::RebuildDisplayItems

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.h, строка 58 · prototype

```
void SEnhancedInputTab::RebuildDisplayItems()
```

[Разбор связанной реализации](symbols-0310.md#sym-309451)

<a id="sym-309471"></a>

## SEnhancedInputTab::OnGenerateRow

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.h, строка 59 · prototype

```
TSharedRef<ITableRow> SEnhancedInputTab::OnGenerateRow(TSharedPtr<FEnhancedInputDisplayItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0310.md#sym-309458)

<a id="sym-309472"></a>

## SEnhancedInputTab::RemoveFilterContext

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.h, строка 62 · prototype

```
void SEnhancedInputTab::RemoveFilterContext(int32 Index)
```

[Разбор связанной реализации](symbols-0310.md#sym-309430)

Комментарий исходника

```
Context filter helpers
```

<a id="sym-309473"></a>

## SEnhancedInputTab::RebuildFilterTagsWidget

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.h, строка 63 · prototype

```
void SEnhancedInputTab::RebuildFilterTagsWidget()
```

[Разбор связанной реализации](symbols-0310.md#sym-309439)

<a id="sym-309474"></a>

## SEnhancedInputTab::RemoveFilterAction

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.h, строка 66 · prototype

```
void SEnhancedInputTab::RemoveFilterAction(int32 Index)
```

[Разбор связанной реализации](symbols-0310.md#sym-309431)

Комментарий исходника

```
Action filter helpers
```

<a id="sym-309475"></a>

## SEnhancedInputTab::RebuildActionFilterTagsWidget

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.h, строка 67 · prototype

```
void SEnhancedInputTab::RebuildActionFilterTagsWidget()
```

[Разбор связанной реализации](symbols-0310.md#sym-309445)

<a id="sym-309476"></a>

## SEnhancedInputTab::MakeKeyFilterMenuContent

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.h, строка 70 · prototype

```
TSharedRef<SWidget> SEnhancedInputTab::MakeKeyFilterMenuContent()
```

[Разбор связанной реализации](symbols-0310.md#sym-309432)

Комментарий исходника

```
Key type filter — dropdown menu content for the Key column header
```

<a id="sym-309477"></a>

## SEnhancedInputTab::RebuildDetails

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SEnhancedInputTab.h, строка 72 · prototype

```
void SEnhancedInputTab::RebuildDetails()
```

[Разбор связанной реализации](symbols-0310.md#sym-309459)

<a id="sym-309478"></a>

## __anon8086a9250111::SGlobalInputStackRow::SLATE_BEGIN_ARGS

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.cpp, строка 31 · function

```
__anon8086a9250111::SGlobalInputStackRow::SLATE_BEGIN_ARGS(SGlobalInputStackRow)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-309479"></a>

## __anon8086a9250111::SGlobalInputStackRow::SLATE_ARGUMENT

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.cpp, строка 32 · function

```
__anon8086a9250111::SGlobalInputStackRow::SLATE_ARGUMENT(TSharedPtr<FGlobalStackRow>,Item)
```

Границы Ctags · строки 32–42

```
37 Записывает в Item значение InArgs._Item
38 Вызывает SMultiColumnTableRow<TSharedPtr<FGlobalStackRow>>::Construct( FSuperRowType::FArguments().Padding(FMargin(2.f, 1.f)), InOwnerTableView )
```

<a id="sym-309480"></a>

## __anon8086a9250111::SGlobalInputStackRow::GenerateWidgetForColumn

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.cpp, строка 44 · function

```
TSharedRef<SWidget> __anon8086a9250111::SGlobalInputStackRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 44–75

```
46 Вызывает check(Item.IsValid())
48 Объявляет — static const FLinearColor BlockingColor(1.0f, 0.6f, 0.1f);
50 Если (ColumnName == TEXT("StackPriority"))
52   Возвращает SNew(STextBlock) .Text(FText::AsNumber(Item->Priority)) .Font(FAppStyle::GetFontStyle("NormalFont")) .ColorAndOpacity(Item->bIsBlockingComponent ? BlockingColor : FLinearColor::White)
58 Если (ColumnName == TEXT("StackComponent"))
60   Возвращает SNew(STextBlock) .Text(FText::FromString(Item->ComponentName)) .Font(FAppStyle::GetFontStyle("NormalFont")) .ColorAndOpacity(Item->bIsBlockingComponent ? BlockingColor : FLinearColor::White)
66 Если (ColumnName == TEXT("StackOwner"))
68   Возвращает SNew(STextBlock) .Text(FText::FromString(Item->OwnerName)) .Font(FAppStyle::GetFontStyle("NormalFont")) .ColorAndOpacity(Item->bIsBlockingComponent ? BlockingColor : FLinearColor(0.6f, 0.6f, 0.6f))
74 Возвращает SNew(STextBlock).Text(FText::GetEmpty())
```

<a id="sym-309481"></a>

## SGlobalInputInfoSection::Construct

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.cpp, строка 85 · function

```
void SGlobalInputInfoSection::Construct(const FArguments & InArgs)
```

AST · строки 85–361

```
87 Вызывает SetCanTick(true)
90 Объявляет — auto MakeConfigRow = [](const FText& Label, TAttribute<FText> Value, float TopPad = 1.f, float BotPad = 1.f) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Label) .ColorAndOpacity(FLinearColor(0.6f, 0.6f, 0.6f)) .MinDesiredWidth(160.f) ] + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ SNew(STextBlock).Text(Value) ]; };
107 Объявляет — TSharedRef<SVerticalBox> ConfigBody = SNew(SVerticalBox) // Player Controller sub-header + SVerticalBox::Slot().AutoHeight().Padding(4.f, 6.f, 4.f, 4.f) [ SNew(STextBlock) .Text(LOCTEXT("PCSubHeader", "Player Controller")) .Font(FAppStyle::GetFontStyle("BoldFont")) .ColorAndOpacity(FLinearColor(0.9f, 0.8f, 0.3f)) ] + SVerticalBox::Slot().AutoHeight() [ MakeConfigRow(LOCTEXT("InputModeLabel", "Input Mode:"), TAttribute<FText>::CreateLambda([this]() -> FText { APlayerController* PC = WeakPC.Get(); if (!PC) { return LOCTEXT("ConfigNA", "—"); } return FText::FromString(PC->GetCurrentInputModeDebugString()); })) ] + SVerticalBox::Slot().AutoHeight() [ MakeConfigRow(LOCTEXT("EnhancedInputModeLabel", "Enhanced Input Mode:"), TAttribute<FText>::CreateLambda([this]() -> FText { APlayerController* PC = WeakPC.Get(); if (!PC) { return LOCTEXT("UnknownEIInputMode", "—"); } ULocalPlayer* LP = PC->GetLocalPlayer(); if (!LP) { return LOCTEXT("UnknownEIInputModeNoLP", "—"); } UEnhancedInputLocalPlayerSubsystem* EIS = LP->GetSubsystem<UEnhancedInputLocalPlayerSubsystem>(); if (!EIS) { return LOCTEXT("UnknownEIS", "—"); } return FText::FromString(EIS->GetInputMode().ToString()); })) ] + SVerticalBox::Slot().AutoHeight() [ MakeConfigRow(LOCTEXT("MouseLockLabel", "Mouse Lock Mode:"), TAttribute<FText>::CreateLambda([this]() -> FText { APlayerController* PC = WeakPC.Get(); if (!PC) { return LOCTEXT("ConfigNA", "—"); } ULocalPlayer* LP = PC->GetLocalPlayer(); if (!LP) { return LOCTEXT("ConfigNA", "—"); } UGameViewportClient* GVC = LP->ViewportClient; if (!GVC) { return LOCTEXT("ConfigNA", "—"); } return UEnum::GetDisplayValueAsText(GVC->GetMouseLockMode()); })) ] + SVerticalBox::Slot().AutoHeight() [ MakeConfigRow(LOCTEXT("MouseCaptureLabel", "Mouse Capture Mode:"), TAttribute<FText>::CreateLambda([this]() -> FText { APlayerController* PC = WeakPC.Get(); if (!PC) { return LOCTEXT("ConfigNA", "—"); } ULocalPlayer* LP = PC->GetLocalPlayer(); if (!LP) { return LOCTEXT("ConfigNA", "—"); } UGameViewportClient* GVC = LP->ViewportClient; if (!GVC) { return LOCTEXT("ConfigNA", "—"); } return UEnum::GetDisplayValueAsText(GVC->GetMouseCaptureMode()); })) ] + SVerticalBox::Slot().AutoHeight() [ MakeConfigRow(LOCTEXT("MousePosLabel", "Mouse Position:"), TAttribute<FText>::CreateLambda([this]() -> FText { APlayerController* PC = WeakPC.Get(); if (!PC) { return LOCTEXT("ConfigNA", "—"); } ULocalPlayer* LP = PC->GetLocalPlayer(); if (!LP) { return LOCTEXT("ConfigNA", "—"); } UGameViewportClient* GVC = LP->ViewportClient; if (!GVC) { return LOCTEXT("ConfigNA", "—"); } FVector2D MousePos(EForceInit::ForceInitToZero); if (!GVC->GetMousePosition(MousePos)) { return LOCTEXT("MouseOffScreen", "(off-screen)"); } return FText::FromString(FString::Printf(TEXT("%.0f, %.0f"), MousePos.X, MousePos.Y)); })) ] // UI sub-header + SVerticalBox::Slot().AutoHeight().Padding(4.f, 8.f, 4.f, 4.f) [ SNew(STextBlock) .Text(LOCTEXT("UISubHeader", "UI")) .Font(FAppStyle::GetFontStyle("BoldFont")) .ColorAndOpacity(FLinearColor(0.9f, 0.8f, 0.3f)) ] + SVerticalBox::Slot().AutoHeight() [ MakeConfigRow(LOCTEXT("CommonInputTypeLabel", "Input Type:"), TAttribute<FText>::CreateLambda([this]() -> FText { APlayerController* PC = WeakPC.Get(); if (!PC) { return LOCTEXT("ConfigNA", "—"); } ULocalPlayer* LP = PC->GetLocalPlayer(); if (!LP) { return LOCTEXT("ConfigNA", "—"); } UCommonInputSubsystem* CIS = LP->GetSubsystem<UCommonInputSubsystem>(); if (!CIS) { return LOCTEXT("ConfigNA", "—"); } return UEnum::GetDisplayValueAsText(CIS->GetCurrentInputType()); })) ] + SVerticalBox::Slot().AutoHeight() [ MakeConfigRow(LOCTEXT("GamepadNameLabel", "Gamepad Name:"), TAttribute<FText>::CreateLambda([this]() -> FText { APlayerController* PC = WeakPC.Get(); if (!PC) { return LOCTEXT("ConfigNA", "—"); } ULocalPlayer* LP = PC->GetLocalPlayer(); if (!LP) { return LOCTEXT("ConfigNA", "—"); } UCommonInputSubsystem* CIS = LP->GetSubsystem<UCommonInputSubsystem>(); if (!CIS) { return LOCTEXT("ConfigNA", "—"); } const FName GamepadName = CIS->GetCurrentGamepadName(); return GamepadName.IsNone() ? LOCTEXT("NoGamepad", "(none)") : FText::FromName(GamepadName); })) ] + SVerticalBox::Slot().AutoHeight() [ MakeConfigRow(LOCTEXT("UIInputModeLabel", "Common UI Input Mode:"), TAttribute<FText>::CreateLambda([this]() -> FText { APlayerController* PC = WeakPC.Get(); if (!PC) { return LOCTEXT("ConfigNA", "—"); } ULocalPlayer* LP = PC->GetLocalPlayer(); if (!LP) { return LOCTEXT("ConfigNA", "—"); } UCommonUIActionRouterBase* Router = LP->GetSubsystem<UCommonUIActionRouterBase>(); if (!Router) { return LOCTEXT("ConfigNA", "—"); } return UEnum::GetDisplayValueAsText(Router->GetActiveInputMode()); })) ] + SVerticalBox::Slot().AutoHeight() [ MakeConfigRow(LOCTEXT("UIInputConfigLabel", "Active Input Config:"), TAttribute<FText>::CreateLambda([this]() -> FText { return CachedInputConfigString.IsEmpty() ? LOCTEXT("ConfigNA", "—") : FText::FromString(CachedInputConfigString); }), 1.f, 6.f) ];
263 Объявляет — TSharedRef<SBox> StackBody = SNew(SBox) .MaxDesiredHeight(300.f) [ SAssignNew(StackListView, SListView<TSharedPtr<FGlobalStackRow>>) .ListItemsSource(&StackRows) .OnGenerateRow(this, &SGlobalInputInfoSection::OnGenerateStackRow) .HeaderRow( SNew(SHeaderRow) + SHeaderRow::Column("StackPriority") .DefaultLabel(LOCTEXT("ColStackPriority", "Priority")) .ManualWidth(70.f) + SHeaderRow::Column("StackComponent") .DefaultLabel(LOCTEXT("ColStackComponent", "Input Component")) .ManualWidth(260.f) + SHeaderRow::Column("StackOwner") .DefaultLabel(LOCTEXT("ColStackOwner", "Owner")) .ManualWidth(260.f) ) .SelectionMode(ESelectionMode::None) ];
287 Операция — ChildSlot [ SNew(SExpandableArea) .AreaTitle(LOCTEXT("SectionTitle", "Input Overview")) .InitiallyCollapsed(false) .BodyContent() [ SNew(SVerticalBox) // Focused widget row + SVerticalBox::Slot() .AutoHeight() .Padding(4.f, 4.f, 4.f, 4.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 6.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("FocusedWidgetLabel", "Focused widget:")) .ColorAndOpacity(FLinearColor(0.5f, 0.5f, 0.5f)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([]() -> FText { if (!FSlateApplication::IsInitialized()) { return FText::GetEmpty(); } const TSharedPtr<SWidget> Focused = FSlateApplication::Get().GetUserFocusedWidget(0); if (!Focused) { return LOCTEXT("FocusNone", "(none)"); } return FText::FromString(Focused->GetType().ToString()); }) ] ] // Input Configuration + SVerticalBox::Slot() .AutoHeight() [ SNew(SExpandableArea) .AreaTitle(LOCTEXT("InputConfigTitle", "Input Configuration")) .InitiallyCollapsed(true) .BodyContent() [ ConfigBody ] ] // Input Component Stack + SVerticalBox::Slot() .AutoHeight() [ SNew(SExpandableArea) .AreaTitle(LOCTEXT("InputStackTitle", "Input Component Stack")) .InitiallyCollapsed(true) .BodyContent() [ StackBody ] ] ] ]
```

<a id="sym-309482"></a>

## SGlobalInputInfoSection::Construct::__anon8086a9250202

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.cpp, строка 91 · function

```
TSharedRef<SWidget> SGlobalInputInfoSection::Construct::__anon8086a9250202(const FText& Label, TAttribute<FText> Value, float TopPad = 1.f, float BotPad = 1.f)
```

Лямбда AST · строки 91–104

```
90 Захват лямбды — []
92 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Label) .ColorAndOpacity(FLinearColor(0.6f, 0.6f, 0.6f)) .MinDesiredWidth(160.f) ] + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ SNew(STextBlock).Text(Value) ]
```

<a id="sym-309483"></a>

## SGlobalInputInfoSection::Construct::__anon8086a9250302

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.cpp, строка 122 · function

```
FText SGlobalInputInfoSection::Construct::__anon8086a9250302()
```

Лямбда AST · строки 122–126

```
121 Захват лямбды — [this]
123 Объявляет — APlayerController* PC = WeakPC.Get();
124 Если (!PC)
124   Возвращает LOCTEXT("ConfigNA", "—")
125 Возвращает FText::FromString(PC->GetCurrentInputModeDebugString())
```

<a id="sym-309484"></a>

## SGlobalInputInfoSection::Construct::__anon8086a9250402

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.cpp, строка 133 · function

```
FText SGlobalInputInfoSection::Construct::__anon8086a9250402()
```

Лямбда AST · строки 133–141

```
132 Захват лямбды — [this]
134 Объявляет — APlayerController* PC = WeakPC.Get();
135 Если (!PC)
135   Возвращает LOCTEXT("UnknownEIInputMode", "—")
136 Объявляет — ULocalPlayer* LP = PC->GetLocalPlayer();
137 Если (!LP)
137   Возвращает LOCTEXT("UnknownEIInputModeNoLP", "—")
138 Объявляет — UEnhancedInputLocalPlayerSubsystem* EIS = LP->GetSubsystem<UEnhancedInputLocalPlayerSubsystem>();
139 Если (!EIS)
139   Возвращает LOCTEXT("UnknownEIS", "—")
140 Возвращает FText::FromString(EIS->GetInputMode().ToString())
```

<a id="sym-309485"></a>

## SGlobalInputInfoSection::Construct::__anon8086a9250502

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.cpp, строка 148 · function

```
FText SGlobalInputInfoSection::Construct::__anon8086a9250502()
```

Лямбда AST · строки 148–156

```
147 Захват лямбды — [this]
149 Объявляет — APlayerController* PC = WeakPC.Get();
150 Если (!PC)
150   Возвращает LOCTEXT("ConfigNA", "—")
151 Объявляет — ULocalPlayer* LP = PC->GetLocalPlayer();
152 Если (!LP)
152   Возвращает LOCTEXT("ConfigNA", "—")
153 Объявляет — UGameViewportClient* GVC = LP->ViewportClient;
154 Если (!GVC)
154   Возвращает LOCTEXT("ConfigNA", "—")
155 Возвращает UEnum::GetDisplayValueAsText(GVC->GetMouseLockMode())
```

<a id="sym-309486"></a>

## SGlobalInputInfoSection::Construct::__anon8086a9250602

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.cpp, строка 163 · function

```
FText SGlobalInputInfoSection::Construct::__anon8086a9250602()
```

Лямбда AST · строки 163–171

```
162 Захват лямбды — [this]
164 Объявляет — APlayerController* PC = WeakPC.Get();
165 Если (!PC)
165   Возвращает LOCTEXT("ConfigNA", "—")
166 Объявляет — ULocalPlayer* LP = PC->GetLocalPlayer();
167 Если (!LP)
167   Возвращает LOCTEXT("ConfigNA", "—")
168 Объявляет — UGameViewportClient* GVC = LP->ViewportClient;
169 Если (!GVC)
169   Возвращает LOCTEXT("ConfigNA", "—")
170 Возвращает UEnum::GetDisplayValueAsText(GVC->GetMouseCaptureMode())
```

<a id="sym-309487"></a>

## SGlobalInputInfoSection::Construct::__anon8086a9250702

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.cpp, строка 178 · function

```
FText SGlobalInputInfoSection::Construct::__anon8086a9250702()
```

Лямбда AST · строки 178–191

```
177 Захват лямбды — [this]
179 Объявляет — APlayerController* PC = WeakPC.Get();
180 Если (!PC)
180   Возвращает LOCTEXT("ConfigNA", "—")
181 Объявляет — ULocalPlayer* LP = PC->GetLocalPlayer();
182 Если (!LP)
182   Возвращает LOCTEXT("ConfigNA", "—")
183 Объявляет — UGameViewportClient* GVC = LP->ViewportClient;
184 Если (!GVC)
184   Возвращает LOCTEXT("ConfigNA", "—")
185 Объявляет — FVector2D MousePos(EForceInit::ForceInitToZero);
186 Если (!GVC->GetMousePosition(MousePos))
188   Возвращает LOCTEXT("MouseOffScreen", "(off-screen)")
190 Возвращает FText::FromString(FString::Printf(TEXT("%.0f, %.0f"), MousePos.X, MousePos.Y))
```

<a id="sym-309488"></a>

## SGlobalInputInfoSection::Construct::__anon8086a9250802

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.cpp, строка 207 · function

```
FText SGlobalInputInfoSection::Construct::__anon8086a9250802()
```

Лямбда AST · строки 207–215

```
206 Захват лямбды — [this]
208 Объявляет — APlayerController* PC = WeakPC.Get();
209 Если (!PC)
209   Возвращает LOCTEXT("ConfigNA", "—")
210 Объявляет — ULocalPlayer* LP = PC->GetLocalPlayer();
211 Если (!LP)
211   Возвращает LOCTEXT("ConfigNA", "—")
212 Объявляет — UCommonInputSubsystem* CIS = LP->GetSubsystem<UCommonInputSubsystem>();
213 Если (!CIS)
213   Возвращает LOCTEXT("ConfigNA", "—")
214 Возвращает UEnum::GetDisplayValueAsText(CIS->GetCurrentInputType())
```

<a id="sym-309489"></a>

## SGlobalInputInfoSection::Construct::__anon8086a9250902

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.cpp, строка 222 · function

```
FText SGlobalInputInfoSection::Construct::__anon8086a9250902()
```

Лямбда AST · строки 222–233

```
221 Захват лямбды — [this]
223 Объявляет — APlayerController* PC = WeakPC.Get();
224 Если (!PC)
224   Возвращает LOCTEXT("ConfigNA", "—")
225 Объявляет — ULocalPlayer* LP = PC->GetLocalPlayer();
226 Если (!LP)
226   Возвращает LOCTEXT("ConfigNA", "—")
227 Объявляет — UCommonInputSubsystem* CIS = LP->GetSubsystem<UCommonInputSubsystem>();
228 Если (!CIS)
228   Возвращает LOCTEXT("ConfigNA", "—")
229 Объявляет — const FName GamepadName = CIS->GetCurrentGamepadName();
230 Возвращает GamepadName.IsNone() ? LOCTEXT("NoGamepad", "(none)") : FText::FromName(GamepadName)
```

<a id="sym-309490"></a>

## SGlobalInputInfoSection::Construct::__anon8086a9250a02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.cpp, строка 240 · function

```
FText SGlobalInputInfoSection::Construct::__anon8086a9250a02()
```

Лямбда AST · строки 240–248

```
239 Захват лямбды — [this]
241 Объявляет — APlayerController* PC = WeakPC.Get();
242 Если (!PC)
242   Возвращает LOCTEXT("ConfigNA", "—")
243 Объявляет — ULocalPlayer* LP = PC->GetLocalPlayer();
244 Если (!LP)
244   Возвращает LOCTEXT("ConfigNA", "—")
245 Объявляет — UCommonUIActionRouterBase* Router = LP->GetSubsystem<UCommonUIActionRouterBase>();
246 Если (!Router)
246   Возвращает LOCTEXT("ConfigNA", "—")
247 Возвращает UEnum::GetDisplayValueAsText(Router->GetActiveInputMode())
```

<a id="sym-309491"></a>

## SGlobalInputInfoSection::Construct::__anon8086a9250b02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.cpp, строка 255 · function

```
FText SGlobalInputInfoSection::Construct::__anon8086a9250b02()
```

Лямбда AST · строки 255–259

```
254 Захват лямбды — [this]
256 Возвращает CachedInputConfigString.IsEmpty() ? LOCTEXT("ConfigNA", "—") : FText::FromString(CachedInputConfigString)
```

<a id="sym-309492"></a>

## SGlobalInputInfoSection::Construct::__anon8086a9250c02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.cpp, строка 319 · function

```
FText SGlobalInputInfoSection::Construct::__anon8086a9250c02()
```

Лямбда AST · строки 319–330

```
318 Захват лямбды — []
320 Если (!FSlateApplication::IsInitialized())
322   Возвращает FText::GetEmpty()
324 Объявляет — const TSharedPtr<SWidget> Focused = FSlateApplication::Get().GetUserFocusedWidget(0);
325 Если (!Focused)
327   Возвращает LOCTEXT("FocusNone", "(none)")
329 Возвращает FText::FromString(Focused->GetType().ToString())
```

<a id="sym-309493"></a>

## SGlobalInputInfoSection::~SGlobalInputInfoSection

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.cpp, строка 363 · function

```
SGlobalInputInfoSection::~SGlobalInputInfoSection()
```

AST · строки 363–370

```
365 Если (UCommonUIActionRouterBase* Router = WeakRouter.Get())
367   Вызывает Router->OnActiveInputConfigChanged().Remove(InputConfigChangedHandle)
369 Вызывает InputConfigChangedHandle.Reset()
```

<a id="sym-309494"></a>

## SGlobalInputInfoSection::Tick

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.cpp, строка 372 · function

```
void SGlobalInputInfoSection::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 372–376

```
374 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
375 Вызывает RebuildStackRows()
```

<a id="sym-309495"></a>

## SGlobalInputInfoSection::SetPlayerController

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.cpp, строка 378 · function

```
void SGlobalInputInfoSection::SetPlayerController(APlayerController * PC)
```

AST · строки 378–407

```
381 Если (UCommonUIActionRouterBase* OldRouter = WeakRouter.Get())
383   Вызывает OldRouter->OnActiveInputConfigChanged().Remove(InputConfigChangedHandle)
384   Вызывает InputConfigChangedHandle.Reset()
386 Вызывает WeakRouter.Reset()
387 Вызывает CachedInputConfigString.Empty()
389 Записывает в WeakPC значение PC
392 Если (PC)
394   Если (ULocalPlayer* LP = PC->GetLocalPlayer())
396     Если (UCommonUIActionRouterBase* Router = LP->GetSubsystem<UCommonUIActionRouterBase>())
398       Записывает в WeakRouter значение Router
399       Записывает в InputConfigChangedHandle значение Router->OnActiveInputConfigChanged().AddLambda( [this](const FUIInputConfig& NewConfig) { CachedInputConfigString = NewConfig.ToString(); })
```

<a id="sym-309496"></a>

## SGlobalInputInfoSection::SetPlayerController::__anon8086a9250d02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.cpp, строка 401 · function

```
SGlobalInputInfoSection::SetPlayerController::__anon8086a9250d02(const FUIInputConfig& NewConfig)
```

Лямбда AST · строки 401–403

```
400 Захват лямбды — [this]
402 Записывает в CachedInputConfigString значение NewConfig.ToString()
```

<a id="sym-309497"></a>

## SGlobalInputInfoSection::RebuildStackRows

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.cpp, строка 409 · function

```
void SGlobalInputInfoSection::RebuildStackRows()
```

AST · строки 409–442

```
411 Вызывает StackRows.Empty()
413 Объявляет — APlayerController* PC = WeakPC.Get();
414 Если (PC)
416   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
417     Перебор — for (const TWeakObjectPtr<const UInputComponent>& WeakIC : PC->Debug_GetMostRecentInputStack())
419       Если (const UInputComponent* IC = WeakIC.Get())
421         Объявляет — TSharedPtr<FGlobalStackRow> Row = MakeShared<FGlobalStackRow>();
422         Записывает в Row->Priority значение IC->Priority
423         Записывает в Row->ComponentName значение IC->GetName()
424         Записывает в Row->bIsBlockingComponent значение IC->bBlockInput
426         Если (const AActor* Owner = IC->GetOwner())
428           Записывает в Row->OwnerName значение Owner->GetActorNameOrLabel()
430         Иначе
430           Если (const UObject* Outer = IC->GetOuter())
432             Записывает в Row->OwnerName значение Outer->GetName()
435         Вызывает StackRows.Add(MoveTemp(Row))
441 Вызывает StackListView->RequestListRefresh()
```

<a id="sym-309498"></a>

## SGlobalInputInfoSection::OnGenerateStackRow

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.cpp, строка 444 · function

```
TSharedRef<ITableRow> SGlobalInputInfoSection::OnGenerateStackRow(TSharedPtr<FGlobalStackRow> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 444–448

```
446 Возвращает SNew(SGlobalInputStackRow, OwnerTable) .Item(Item)
```

<a id="sym-309499"></a>

## SGlobalInputInfoSection::SLATE_BEGIN_ARGS

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.h, строка 29 · function

```
SGlobalInputInfoSection::SLATE_BEGIN_ARGS(SGlobalInputInfoSection)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-309500"></a>

## SGlobalInputInfoSection::SLATE_END_ARGS

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.h, строка 30 · prototype

```
SGlobalInputInfoSection::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-309501"></a>

## SGlobalInputInfoSection::~SGlobalInputInfoSection

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.h, строка 33 · prototype

```
SGlobalInputInfoSection::~SGlobalInputInfoSection()
```

[Разбор связанной реализации](symbols-0310.md#sym-309493)

<a id="sym-309502"></a>

## SGlobalInputInfoSection::Tick

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.h, строка 34 · prototype

```
void SGlobalInputInfoSection::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0310.md#sym-309494)

<a id="sym-309503"></a>

## SGlobalInputInfoSection::SetPlayerController

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.h, строка 36 · prototype

```
void SGlobalInputInfoSection::SetPlayerController(APlayerController * PC)
```

[Разбор связанной реализации](symbols-0310.md#sym-309495)

<a id="sym-309504"></a>

## SGlobalInputInfoSection::RebuildStackRows

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.h, строка 39 · prototype

```
void SGlobalInputInfoSection::RebuildStackRows()
```

[Разбор связанной реализации](symbols-0310.md#sym-309497)

<a id="sym-309505"></a>

## SGlobalInputInfoSection::OnGenerateStackRow

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SGlobalInputInfoSection.h, строка 40 · prototype

```
TSharedRef<ITableRow> SGlobalInputInfoSection::OnGenerateStackRow(TSharedPtr<FGlobalStackRow> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0310.md#sym-309498)

<a id="sym-309506"></a>

## GetMappingPolicyText

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 32 · function

```
FText GetMappingPolicyText(EInputDeviceMappingPolicy Policy)
```

AST · строки 32–47

```
34 Выбор ветви — switch (Policy)
36   Ветка EInputDeviceMappingPolicy::UseManagedPlatformLogin
37     Возвращает LOCTEXT("PolicyManaged", "UseManagedPlatformLogin")
38   Ветка EInputDeviceMappingPolicy::PrimaryUserSharesKeyboardAndFirstGamepad
39     Возвращает LOCTEXT("PolicyPrimary", "PrimaryUserSharesKeyboardAndFirstGamepad")
40   Ветка EInputDeviceMappingPolicy::CreateUniquePlatformUserForEachDevice
41     Возвращает LOCTEXT("PolicyUnique", "CreateUniquePlatformUserForEachDevice")
42   Ветка EInputDeviceMappingPolicy::MapAllDevicesToPrimaryUser
43     Возвращает LOCTEXT("PolicyMapAll", "MapAllDevicesToPrimaryUser")
44   Ветка default
45     Возвращает LOCTEXT("PolicyInvalid", "Invalid")
```

<a id="sym-309507"></a>

## GetDeviceIconBrushName

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 49 · function

```
FName GetDeviceIconBrushName(EHardwareDevicePrimaryType PrimaryType)
```

AST · строки 49–61

```
51 Выбор ветви — switch (PrimaryType)
53   Ветка EHardwareDevicePrimaryType::KeyboardAndMouse
53     Возвращает "GraphEditor.KeyEvent_16x"
54   Ветка EHardwareDevicePrimaryType::Gamepad
54     Возвращает "GraphEditor.PadEvent_16x"
55   Ветка EHardwareDevicePrimaryType::Touch
55     Возвращает "GraphEditor.TouchEvent_16x"
56   Ветка EHardwareDevicePrimaryType::MotionTracking
56     Возвращает "GraphEditor.PadEvent_16x"
57   Ветка EHardwareDevicePrimaryType::RacingWheel
57     Возвращает "GraphEditor.PadEvent_16x"
58   Ветка EHardwareDevicePrimaryType::FlightStick
58     Возвращает "GraphEditor.PadEvent_16x"
59   Ветка default
59     Возвращает NAME_None
```

<a id="sym-309508"></a>

## BuildSupportedFeaturesText

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 63 · function

```
FText BuildSupportedFeaturesText(int32 Mask)
```

AST · строки 63–104

```
65 Если (Mask == EHardwareDeviceSupportedFeatures::Unspecified)
67   Возвращает NSLOCTEXT("SInputDevicesTab", "FeaturesNone", "(none)")
70 Объявляет — static const TPair<EHardwareDeviceSupportedFeatures::Type, FStringView> FeatureList[] = { { EHardwareDeviceSupportedFeatures::Keypress, TEXTVIEW("Keypress") }, { EHardwareDeviceSupportedFeatures::Pointer, TEXTVIEW("Pointer") }, { EHardwareDeviceSupportedFeatures::Gamepad, TEXTVIEW("Gamepad") }, { EHardwareDeviceSupportedFeatures::Touch, TEXTVIEW("Touch") }, { EHardwareDeviceSupportedFeatures::Camera, TEXTVIEW("Camera") }, { EHardwareDeviceSupportedFeatures::MotionTracking, TEXTVIEW("Motion Tracking") }, { EHardwareDeviceSupportedFeatures::Lights, TEXTVIEW("Lights") }, { EHardwareDeviceSupportedFeatures::TriggerHaptics, TEXTVIEW("Trigger Haptics") }, { EHardwareDeviceSupportedFeatures::ForceFeedback, TEXTVIEW("Force Feedback") }, { EHardwareDeviceSupportedFeatures::AudioBasedVibrations, TEXTVIEW("Audio Vibrations") }, { EHardwareDeviceSupportedFeatures::Acceleration, TEXTVIEW("Acceleration") }, { EHardwareDeviceSupportedFeatures::Virtual, TEXTVIEW("Virtual") }, { EHardwareDeviceSupportedFeatures::Microphone, TEXTVIEW("Microphone") }, { EHardwareDeviceSupportedFeatures::Orientation, TEXTVIEW("Orientation") }, { EHardwareDeviceSupportedFeatures::Guitar, TEXTVIEW("Guitar") }, { EHardwareDeviceSupportedFeatures::Drums, TEXTVIEW("Drums") }, { EHardwareDeviceSupportedFeatures::CustomA, TEXTVIEW("Custom A") }, { EHardwareDeviceSupportedFeatures::CustomB, TEXTVIEW("Custom B") }, { EHardwareDeviceSupportedFeatures::CustomC, TEXTVIEW("Custom C") }, { EHardwareDeviceSupportedFeatures::CustomD, TEXTVIEW("Custom D") }, };
94 Объявляет — FString Out;
95 Перебор — for (const auto& [Flag, Name] : FeatureList)
97   Если (Mask & Flag)
99     Если (!Out.IsEmpty())
99       Обновляет Out операцией += с TEXT(", ")
100     Обновляет Out операцией += с Name
103 Возвращает FText::FromString(Out)
```

<a id="sym-309509"></a>

## GetConnectionStateText

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 117 · function

```
FText GetConnectionStateText(EInputDeviceConnectionState State)
```

AST · строки 117–126

```
119 Выбор ветви — switch (State)
121   Ветка EInputDeviceConnectionState::Connected
121     Возвращает LOCTEXT("StateConnected", "Connected")
122   Ветка EInputDeviceConnectionState::Disconnected
122     Возвращает LOCTEXT("StateDisconnected", "Disconnected")
123   Ветка EInputDeviceConnectionState::Unknown
123     Возвращает LOCTEXT("StateUnknown", "Unknown")
124   Ветка default
124     Возвращает LOCTEXT("StateInvalid", "Invalid")
```

<a id="sym-309510"></a>

## GetConnectionStateColor

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 128 · function

```
FSlateColor GetConnectionStateColor(EInputDeviceConnectionState State)
```

AST · строки 128–137

```
130 Выбор ветви — switch (State)
132   Ветка EInputDeviceConnectionState::Connected
132     Возвращает FLinearColor(0.2f, 0.9f, 0.2f)
133   Ветка EInputDeviceConnectionState::Disconnected
133     Возвращает FLinearColor(0.9f, 0.2f, 0.2f)
134   Ветка EInputDeviceConnectionState::Unknown
134     Возвращает FLinearColor(0.9f, 0.5f, 0.1f)
135   Ветка default
135     Возвращает FLinearColor(0.9f, 0.1f, 0.1f)
```

<a id="sym-309511"></a>

## GetDeviceTypeText

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 139 · function

```
FText GetDeviceTypeText(const FHardwareDeviceIdentifier & HardwareId)
```

AST · строки 139–158

```
141 Выбор ветви — switch (HardwareId.PrimaryDeviceType)
143   Ветка EHardwareDevicePrimaryType::KeyboardAndMouse
143     Возвращает LOCTEXT("TypeKBM", "Keyboard & Mouse")
144   Ветка EHardwareDevicePrimaryType::Gamepad
144     Возвращает LOCTEXT("TypeGamepad", "Gamepad")
145   Ветка EHardwareDevicePrimaryType::Touch
145     Возвращает LOCTEXT("TypeTouch", "Touch")
146   Ветка EHardwareDevicePrimaryType::MotionTracking
146     Возвращает LOCTEXT("TypeMotionTracking", "Motion Tracking")
147   Ветка EHardwareDevicePrimaryType::RacingWheel
147     Возвращает LOCTEXT("TypeRacingWheel", "Racing Wheel")
148   Ветка EHardwareDevicePrimaryType::FlightStick
148     Возвращает LOCTEXT("TypeFlightStick", "Flight Stick")
149   Ветка EHardwareDevicePrimaryType::Camera
149     Возвращает LOCTEXT("TypeCamera", "Camera")
150   Ветка EHardwareDevicePrimaryType::Instrument
150     Возвращает LOCTEXT("TypeInstrument", "Instrument")
151   Ветка EHardwareDevicePrimaryType::CustomTypeA
151     Возвращает LOCTEXT("TypeCustomA", "Custom A")
152   Ветка EHardwareDevicePrimaryType::CustomTypeB
152     Возвращает LOCTEXT("TypeCustomB", "Custom B")
153   Ветка EHardwareDevicePrimaryType::CustomTypeC
153     Возвращает LOCTEXT("TypeCustomC", "Custom C")
154   Ветка EHardwareDevicePrimaryType::CustomTypeD
154     Возвращает LOCTEXT("TypeCustomD", "Custom D")
155   Ветка EHardwareDevicePrimaryType::Unspecified
156   Ветка default
156     Возвращает LOCTEXT("TypeUnspec", "Unspecified")
```

<a id="sym-309512"></a>

## __anon561e616d0111::SDeviceTableRow::SLATE_BEGIN_ARGS

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 168 · function

```
__anon561e616d0111::SDeviceTableRow::SLATE_BEGIN_ARGS(SDeviceTableRow)
```

AST · строки 168–168

```
168 Пустое тело функции.
```

<a id="sym-309513"></a>

## __anon561e616d0111::SDeviceTableRow::SLATE_ARGUMENT

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 169 · function

```
__anon561e616d0111::SDeviceTableRow::SLATE_ARGUMENT(TSharedPtr<FDeviceListItem>,Item)
```

Границы Ctags · строки 169–181

```
176 Записывает в Item значение InArgs._Item
177 Записывает в Device значение InArgs._Device
178 Записывает в bIsSimulated значение InArgs._bIsSimulated
179 Вызывает SMultiColumnTableRow<TSharedPtr<FDeviceListItem>>::Construct( FSuperRowType::FArguments().Padding(FMargin(4.f, 2.f)), InOwnerTable)
```

<a id="sym-309514"></a>

## __anon561e616d0111::SDeviceTableRow::GenerateWidgetForColumn

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 183 · function

```
TSharedRef<SWidget> __anon561e616d0111::SDeviceTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 183–266

```
186 Если (ColumnName == DevicesTab::Col_Device)
188   Объявляет — static const FLinearColor SimColor(1.0f, 0.6f, 0.1f);
189   Объявляет — const FName TypeIconBrush = GetDeviceIconBrushName(Device.HardwareId.PrimaryDeviceType);
191   Объявляет — const FName ActiveIconBrush = bIsSimulated ? FName("Debug") : TypeIconBrush;
192   Объявляет — const bool bShowIcon = bIsSimulated || TypeIconBrush != NAME_None;
194   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 6.f, 0.f) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush(ActiveIconBrush)) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .ColorAndOpacity(bIsSimulated ? SimColor : FLinearColor::White) .Visibility(bShowIcon ? EVisibility::Visible : EVisibility::Collapsed) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("DeviceId", "Device {0}"), FText::AsNumber(Item->DeviceId.GetId()))) .Font(FAppStyle::GetFontStyle("NormalFont")) .ColorAndOpacity(bIsSimulated ? SimColor : FLinearColor::White) ]
220 Если (ColumnName == DevicesTab::Col_Type)
222   Возвращает SNew(STextBlock) .Text(GetDeviceTypeText(Device.HardwareId)) .Font(FAppStyle::GetFontStyle("NormalFont")) .ColorAndOpacity(FLinearColor(0.7f, 0.7f, 0.7f))
229 Если (ColumnName == DevicesTab::Col_Hardware)
231   Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(Device.HardwareId.InputClassName.IsNone() ? LOCTEXT("UnknownInputClass", "(unknown class)") : FText::FromName(Device.HardwareId.InputClassName)) .Font(FAppStyle::GetFontStyle("SmallFont")) .ColorAndOpacity(FLinearColor(0.7f, 0.7f, 0.7f)) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(Device.HardwareId.HardwareDeviceIdentifier.IsNone() ? LOCTEXT("UnknownHardware", "(unknown hardware)") : FText::FromName(Device.HardwareId.HardwareDeviceIdentifier)) .Font(FAppStyle::GetFontStyle("SmallFont")) .ColorAndOpacity(FLinearColor(0.5f, 0.5f, 0.5f)) ]
257 Если (ColumnName == DevicesTab::Col_State)
259   Возвращает SNew(STextBlock) .Text(GetConnectionStateText(Device.LastState)) .Font(FAppStyle::GetFontStyle("NormalFont")) .ColorAndOpacity(GetConnectionStateColor(Device.LastState))
265 Возвращает SNullWidget::NullWidget
```

<a id="sym-309515"></a>

## SInputDevicesTab::Construct

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 278 · function

```
void SInputDevicesTab::Construct(const FArguments & InArgs)
```

AST · строки 278–509

```
280 Вызывает SetCanTick(false)
282 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(8.f, 8.f, 8.f, 4.f) [ SNew(STextBlock) .Text(LOCTEXT("Header", "Connected Input Devices")) .Font(FAppStyle::GetFontStyle("HeadingExtraSmall")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(8.f, 0.f, 8.f, 8.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 6.f, 0.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("PolicyLabel", "Device Mapping Policy:")) .ColorAndOpacity(FLinearColor(0.6f, 0.6f, 0.6f)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([]() -> FText { if (const UInputPlatformSettings* Settings = UInputPlatformSettings::Get()) { return GetMappingPolicyText(Settings->DeviceMappingPolicy); } return LOCTEXT("PolicyUnknown", "Unknown"); }) ] ] // Simulated device mapping policy controls + SVerticalBox::Slot() .AutoHeight() .Padding(8.f, 0.f, 8.f, 8.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 6.f, 0.f) [ SNew(SCheckBox) .IsChecked_Lambda([]() -> ECheckBoxState { const ULevelEditorPlaySettings* Settings = GetDefault<ULevelEditorPlaySettings>(); return Settings->IsSimulateDeviceMappingPolicy() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([](ECheckBoxState NewState) { ULevelEditorPlaySettings* Settings = GetMutableDefault<ULevelEditorPlaySettings>(); if (FBoolProperty* Prop = FindFProperty<FBoolProperty>(ULevelEditorPlaySettings::StaticClass(), FName(TEXT("bSimulateDeviceMappingPolicy")))) { Prop->SetPropertyValue_InContainer(Settings, NewState == ECheckBoxState::Checked); FPropertyChangedEvent Event(Prop, EPropertyChangeType::ValueSet); Settings->PostEditChangeProperty(Event); Settings->SaveConfig(); } }) [ SNew(STextBlock) .Text(LOCTEXT("SimulatePolicyLabel", "Simulate Device Mapping Policy:")) .ColorAndOpacity(FLinearColor(0.6f, 0.6f, 0.6f)) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SEnumComboBox, StaticEnum<EInputDeviceMappingPolicy>()) .CurrentValue_Lambda([]() -> int32 { return (int32)GetDefault<ULevelEditorPlaySettings>()->GetSimulatedDeviceMappingPolicy(); }) .OnEnumSelectionChanged_Lambda([](int32 NewValue, ESelectInfo::Type) { ULevelEditorPlaySettings* Settings = GetMutableDefault<ULevelEditorPlaySettings>(); if (FEnumProperty* Prop = FindFProperty<FEnumProperty>(ULevelEditorPlaySettings::StaticClass(), FName(TEXT("SimulatedDeviceMappingPolicy")))) { void* ValuePtr = Prop->ContainerPtrToValuePtr<void>(Settings); Prop->GetUnderlyingProperty()->SetIntPropertyValue(ValuePtr, (int64)NewValue); FPropertyChangedEvent Event(Prop, EPropertyChangeType::ValueSet); Settings->PostEditChangeProperty(Event); Settings->SaveConfig(); } }) .IsEnabled_Lambda([]() -> bool { return GetDefault<ULevelEditorPlaySettings>()->IsSimulateDeviceMappingPolicy(); }) ] ] + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(DeviceListView, SListView<TSharedPtr<FDeviceListItem>>) .ListItemsSource(&DeviceDisplayItems) .OnGenerateRow(this, &SInputDevicesTab::OnGenerateDeviceRow) .SelectionMode(ESelectionMode::Single) .OnSelectionChanged_Lambda([this](TSharedPtr<FDeviceListItem> Item, ESelectInfo::Type) { if (!Item.IsValid() || Item->bIsUserHeader) { return; } SelectedDeviceId = Item->DeviceId; RebuildDetails(); }) .HeaderRow( SNew(SHeaderRow) + SHeaderRow::Column(DevicesTab::Col_Device) .DefaultLabel(LOCTEXT("ColDevice", "Device")) .ManualWidth(160.f) + SHeaderRow::Column(DevicesTab::Col_Type) .DefaultLabel(LOCTEXT("ColType", "Type")) .ManualWidth(130.f) + SHeaderRow::Column(DevicesTab::Col_Hardware) .DefaultLabel(LOCTEXT("ColHardware", "Hardware Names")) .FillWidth(1.f) + SHeaderRow::Column(DevicesTab::Col_State) .DefaultLabel(LOCTEXT("ColState", "State")) .ManualWidth(110.f) ) ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NoUsers", "No active platform users.")) .ColorAndOpacity(FLinearColor(0.5f, 0.5f, 0.5f)) .Visibility_Lambda([this]() { return DeviceDisplayItems.IsEmpty() ? EVisibility::HitTestInvisible : EVisibility::Collapsed; }) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SBox) .MaxDesiredHeight(200.f) [ SAssignNew(DetailsBox, SBox) ] ] ] ]
459 Записывает в ConnectionChangedHandle значение IPlatformInputDeviceMapper::Get().GetOnInputDeviceConnectionChange().AddRaw( this, &SInputDevicesTab::OnDeviceConnectionChanged)
462 Записывает в PairingChangeHandle значение IPlatformInputDeviceMapper::Get().GetOnInputDevicePairingChange().AddRaw( this, &SInputDevicesTab::OnDevicePairingChanged)
465 Если (UInputDeviceSubsystem* DeviceSubsystem = UInputDeviceSubsystem::Get())
467   Записывает в HardwareDeviceChangedHandle значение DeviceSubsystem->OnInputHardwareDeviceChangedNative.AddRaw( this, &SInputDevicesTab::OnHardwareDeviceChanged)
473 Объявляет — IPlatformInputDeviceMapper& Mapper = IPlatformInputDeviceMapper::Get();
474 Объявляет — UInputDeviceSubsystem* DeviceSubsystem = UInputDeviceSubsystem::Get();
476 Объявляет — TArray<FPlatformUserId> ActiveUsers;
477 Вызывает Mapper.GetAllActiveUsers(ActiveUsers)
479 Перебор — for (const FPlatformUserId& UserId : ActiveUsers)
481   Объявляет — TArray<FInputDeviceId> Devices;
482   Вызывает Mapper.GetAllInputDevicesForUser(UserId, Devices)
484   Перебор — for (const FInputDeviceId& DeviceId : Devices)
486     Объявляет — TSharedPtr<FKnownDevice> Entry = MakeShared<FKnownDevice>();
487     Записывает в Entry->UserId значение UserId
488     Записывает в Entry->LastState значение Mapper.GetInputDeviceConnectionState(DeviceId)
489     Если (DeviceSubsystem)
491       Записывает в Entry->HardwareId значение DeviceSubsystem->GetInputDeviceHardwareIdentifier(DeviceId)
493     Вызывает KnownDevices.Add(DeviceId, MoveTemp(Entry))
498 Вызывает RebuildDeviceList()
502 Перебор — for (const FHardwareDeviceIdentifier& HWId : UInputPlatformSettings::GetAllHardwareDeviceIdentifiers())
504   Вызывает AvailableHardwareDevices.Add(MakeShared<FHardwareDeviceIdentifier>(HWId))
508 Вызывает RebuildDetails()
```

<a id="sym-309516"></a>

## SInputDevicesTab::Construct::__anon561e616d0202

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 317 · function

```
FText SInputDevicesTab::Construct::__anon561e616d0202()
```

Лямбда AST · строки 317–323

```
316 Захват лямбды — []
318 Если (const UInputPlatformSettings* Settings = UInputPlatformSettings::Get())
320   Возвращает GetMappingPolicyText(Settings->DeviceMappingPolicy)
322 Возвращает LOCTEXT("PolicyUnknown", "Unknown")
```

<a id="sym-309517"></a>

## SInputDevicesTab::Construct::__anon561e616d0302

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 341 · function

```
ECheckBoxState SInputDevicesTab::Construct::__anon561e616d0302()
```

Лямбда AST · строки 341–344

```
340 Захват лямбды — []
342 Объявляет — const ULevelEditorPlaySettings* Settings = GetDefault<ULevelEditorPlaySettings>();
343 Возвращает Settings->IsSimulateDeviceMappingPolicy() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-309518"></a>

## SInputDevicesTab::Construct::__anon561e616d0402

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 346 · function

```
SInputDevicesTab::Construct::__anon561e616d0402(ECheckBoxState NewState)
```

Лямбда AST · строки 346–356

```
345 Захват лямбды — []
347 Объявляет — ULevelEditorPlaySettings* Settings = GetMutableDefault<ULevelEditorPlaySettings>();
348 Если (FBoolProperty* Prop = FindFProperty<FBoolProperty>(ULevelEditorPlaySettings::StaticClass(), FName(TEXT("bSimulateDeviceMappingPolicy"))))
351   Вызывает Prop->SetPropertyValue_InContainer(Settings, NewState == ECheckBoxState::Checked)
352   Объявляет — FPropertyChangedEvent Event(Prop, EPropertyChangeType::ValueSet);
353   Вызывает Settings->PostEditChangeProperty(Event)
354   Вызывает Settings->SaveConfig()
```

<a id="sym-309519"></a>

## SInputDevicesTab::Construct::__anon561e616d0502

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 370 · function

```
int32 SInputDevicesTab::Construct::__anon561e616d0502()
```

Лямбда AST · строки 370–372

```
369 Захват лямбды — []
371 Возвращает (int32)GetDefault<ULevelEditorPlaySettings>()->GetSimulatedDeviceMappingPolicy()
```

<a id="sym-309520"></a>

## SInputDevicesTab::Construct::__anon561e616d0602

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 374 · function

```
SInputDevicesTab::Construct::__anon561e616d0602(int32 NewValue, ESelectInfo::Type)
```

Лямбда AST · строки 374–385

```
373 Захват лямбды — []
375 Объявляет — ULevelEditorPlaySettings* Settings = GetMutableDefault<ULevelEditorPlaySettings>();
376 Если (FEnumProperty* Prop = FindFProperty<FEnumProperty>(ULevelEditorPlaySettings::StaticClass(), FName(TEXT("SimulatedDeviceMappingPolicy"))))
379   Объявляет — void* ValuePtr = Prop->ContainerPtrToValuePtr<void>(Settings);
380   Вызывает Prop->GetUnderlyingProperty()->SetIntPropertyValue(ValuePtr, (int64)NewValue)
381   Объявляет — FPropertyChangedEvent Event(Prop, EPropertyChangeType::ValueSet);
382   Вызывает Settings->PostEditChangeProperty(Event)
383   Вызывает Settings->SaveConfig()
```

<a id="sym-309521"></a>

## SInputDevicesTab::Construct::__anon561e616d0702

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 387 · function

```
bool SInputDevicesTab::Construct::__anon561e616d0702()
```

Лямбда AST · строки 387–389

```
386 Захват лямбды — []
388 Возвращает GetDefault<ULevelEditorPlaySettings>()->IsSimulateDeviceMappingPolicy()
```

<a id="sym-309522"></a>

## SInputDevicesTab::Construct::__anon561e616d0802

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 405 · function

```
SInputDevicesTab::Construct::__anon561e616d0802(TSharedPtr<FDeviceListItem> Item, ESelectInfo::Type)
```

Лямбда AST · строки 405–409

```
404 Захват лямбды — [this]
406 Если (!Item.IsValid() || Item->bIsUserHeader)
406   Завершает вызов без значения
407 Записывает в SelectedDeviceId значение Item->DeviceId
408 Вызывает RebuildDetails()
```

<a id="sym-309523"></a>

## SInputDevicesTab::Construct::__anon561e616d0902

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 438 · function

```
SInputDevicesTab::Construct::__anon561e616d0902()
```

Лямбда AST · строки 438–440

```
437 Захват лямбды — [this]
439 Возвращает DeviceDisplayItems.IsEmpty() ? EVisibility::HitTestInvisible : EVisibility::Collapsed
```

<a id="sym-309524"></a>

## SInputDevicesTab::~SInputDevicesTab

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 511 · function

```
SInputDevicesTab::~SInputDevicesTab()
```

AST · строки 511–520

```
513 Вызывает IPlatformInputDeviceMapper::Get().GetOnInputDeviceConnectionChange().Remove(ConnectionChangedHandle)
514 Вызывает IPlatformInputDeviceMapper::Get().GetOnInputDevicePairingChange().Remove(PairingChangeHandle)
516 Если (UInputDeviceSubsystem* DeviceSubsystem = UInputDeviceSubsystem::Get())
518   Вызывает DeviceSubsystem->OnInputHardwareDeviceChangedNative.Remove(HardwareDeviceChangedHandle)
```

<a id="sym-309525"></a>

## SInputDevicesTab::RebuildDeviceList

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 522 · function

```
void SInputDevicesTab::RebuildDeviceList()
```

AST · строки 522–601

```
524 Вызывает DeviceDisplayItems.Empty()
526 Если (!KnownDevices.IsEmpty())
529   Объявляет — TMap<FPlatformUserId, TArray<FInputDeviceId>> UserDevices;
530   Перебор — for (const TPair<FInputDeviceId, TSharedPtr<FKnownDevice>>& Pair : KnownDevices)
532     Вызывает UserDevices.FindOrAdd(Pair.Value->UserId).Add(Pair.Key)
536   Объявляет — const FPlatformUserId PCUserId = WeakPC.IsValid() ? WeakPC->GetPlatformUserId() : FPlatformUserId();
537   Объявляет — const bool bHasPCUser = WeakPC.IsValid();
539   Объявляет — TArray<FPlatformUserId> SortedUsers;
540   Вызывает UserDevices.GetKeys(SortedUsers)
541   Вызывает SortedUsers.Sort([&PCUserId, bHasPCUser](const FPlatformUserId& A, const FPlatformUserId& B) { if (bHasPCUser) { const bool bAIsPC = (A == PCUserId); const bool bBIsPC = (B == PCUserId); if (bAIsPC != bBIsPC) { return bAIsPC; } } return A.GetInternalId() < B.GetInternalId(); })
555   Перебор — for (const FPlatformUserId& UserId : SortedUsers)
557     Объявляет — const TArray<FInputDeviceId>& Devices = UserDevices[UserId];
559     Объявляет — const bool bAnyConnected = Devices.ContainsByPredicate([this](const FInputDeviceId& Id) { return KnownDevices[Id]->LastState == EInputDeviceConnectionState::Connected; });
565     Объявляет — TSharedPtr<FDeviceListItem> HeaderItem = MakeShared<FDeviceListItem>();
566     Записывает в HeaderItem->bIsUserHeader значение true
567     Записывает в HeaderItem->UserId значение UserId
568     Записывает в HeaderItem->bAnyConnected значение bAnyConnected
569     Записывает в HeaderItem->DeviceCount значение Devices.Num()
570     Вызывает DeviceDisplayItems.Add(MoveTemp(HeaderItem))
573     Перебор — for (const FInputDeviceId& DeviceId : Devices)
575       Объявляет — TSharedPtr<FDeviceListItem> DevItem = MakeShared<FDeviceListItem>();
576       Записывает в DevItem->bIsUserHeader значение false
577       Записывает в DevItem->UserId значение UserId
578       Записывает в DevItem->DeviceId значение DeviceId
579       Вызывает DeviceDisplayItems.Add(MoveTemp(DevItem))
584 Если (DeviceListView.IsValid())
586   Вызывает DeviceListView->RequestListRefresh()
589   Если (SelectedDeviceId.IsSet())
591     Перебор — for (const TSharedPtr<FDeviceListItem>& Item : DeviceDisplayItems)
593       Если (!Item->bIsUserHeader && Item->DeviceId == SelectedDeviceId.GetValue())
595         Вызывает DeviceListView->SetSelection(Item, ESelectInfo::Direct)
596         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-309526"></a>

## SInputDevicesTab::RebuildDeviceList::__anon561e616d0a02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 542 · function

```
SInputDevicesTab::RebuildDeviceList::__anon561e616d0a02(const FPlatformUserId& A, const FPlatformUserId& B)
```

Лямбда AST · строки 542–553

```
541 Захват лямбды — [&PCUserId, bHasPCUser]
543 Если (bHasPCUser)
545   Объявляет — const bool bAIsPC = (A == PCUserId);
546   Объявляет — const bool bBIsPC = (B == PCUserId);
547   Если (bAIsPC != bBIsPC)
549     Возвращает bAIsPC
552 Возвращает A.GetInternalId() < B.GetInternalId()
```

<a id="sym-309527"></a>

## SInputDevicesTab::RebuildDeviceList::__anon561e616d0b02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 560 · function

```
SInputDevicesTab::RebuildDeviceList::__anon561e616d0b02(const FInputDeviceId& Id)
```

Лямбда AST · строки 560–562

```
559 Захват лямбды — [this]
561 Возвращает KnownDevices[Id]->LastState == EInputDeviceConnectionState::Connected
```

<a id="sym-309528"></a>

## SInputDevicesTab::OnGenerateDeviceRow

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 603 · function

```
TSharedRef<ITableRow> SInputDevicesTab::OnGenerateDeviceRow(TSharedPtr<FDeviceListItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 603–638

```
606 Если (Item->bIsUserHeader)
608   Возвращает SNew(STableRow<TSharedPtr<FDeviceListItem>>, OwnerTable) .ShowSelection(false) .Padding(FMargin(4.f, 6.f, 4.f, 2.f)) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(6.f, 3.f)) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("UserHeader", "Platform User {0}  ({1} device(s))"), FText::AsNumber(Item->UserId.GetInternalId()), FText::AsNumber(Item->DeviceCount))) .Font(FAppStyle::GetFontStyle("BoldFont")) .ColorAndOpacity(Item->bAnyConnected ? FLinearColor(0.2f, 0.9f, 0.2f) : FLinearColor(0.9f, 0.5f, 0.1f)) ] ]
628 Объявляет — const TSharedPtr<FKnownDevice>* DevicePtr = KnownDevices.Find(Item->DeviceId);
629 Если (!DevicePtr)
631   Возвращает SNew(STableRow<TSharedPtr<FDeviceListItem>>, OwnerTable)
634 Возвращает SNew(SDeviceTableRow, OwnerTable) .Item(Item) .Device(**DevicePtr) .bIsSimulated(ActiveSimulatedDescriptors.Contains(Item->DeviceId))
```

<a id="sym-309529"></a>

## SInputDevicesTab::OnDeviceConnectionChanged

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 640 · function

```
void SInputDevicesTab::OnDeviceConnectionChanged(EInputDeviceConnectionState NewState,FPlatformUserId UserId,FInputDeviceId DeviceId)
```

AST · строки 640–663

```
642 Если (TSharedPtr<FKnownDevice>* Existing = KnownDevices.Find(DeviceId))
644   Записывает в (*Existing)->LastState значение NewState
646 Иначе
648   Объявляет — TSharedPtr<FKnownDevice> Entry = MakeShared<FKnownDevice>();
649   Записывает в Entry->UserId значение UserId
650   Записывает в Entry->LastState значение NewState
651   Если (UInputDeviceSubsystem* DeviceSubsystem = UInputDeviceSubsystem::Get())
653     Записывает в Entry->HardwareId значение DeviceSubsystem->GetInputDeviceHardwareIdentifier(DeviceId)
655   Вызывает KnownDevices.Add(DeviceId, MoveTemp(Entry))
658 Вызывает RebuildDeviceList()
659 Если (SelectedDeviceId.IsSet() && SelectedDeviceId.GetValue() == DeviceId)
661   Вызывает RebuildDetails()
```

<a id="sym-309530"></a>

## SInputDevicesTab::OnHardwareDeviceChanged

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 665 · function

```
void SInputDevicesTab::OnHardwareDeviceChanged(FPlatformUserId UserId,FInputDeviceId DeviceId)
```

AST · строки 665–686

```
669 Если (TSharedPtr<FKnownDevice>* Existing = KnownDevices.Find(DeviceId))
671   Если (UInputDeviceSubsystem* DeviceSubsystem = UInputDeviceSubsystem::Get())
673     Объявляет — const FHardwareDeviceIdentifier NewId = DeviceSubsystem->GetInputDeviceHardwareIdentifier(DeviceId);
674     Если (NewId == (*Existing)->HardwareId)
676       Завершает вызов без значения
678     Записывает в (*Existing)->HardwareId значение NewId
680   Вызывает RebuildDeviceList()
681   Если (SelectedDeviceId.IsSet() && SelectedDeviceId.GetValue() == DeviceId)
683     Вызывает RebuildDetails()
```

<a id="sym-309531"></a>

## SInputDevicesTab::OnDevicePairingChanged

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 688 · function

```
void SInputDevicesTab::OnDevicePairingChanged(FInputDeviceId DeviceId,FPlatformUserId NewUserId,FPlatformUserId OldUserId)
```

AST · строки 688–711

```
690 Если (TSharedPtr<FKnownDevice>* Existing = KnownDevices.Find(DeviceId))
692   Записывает в (*Existing)->UserId значение NewUserId
694 Иначе
696   Объявляет — TSharedPtr<FKnownDevice> Entry = MakeShared<FKnownDevice>();
697   Записывает в Entry->UserId значение NewUserId
698   Записывает в Entry->LastState значение IPlatformInputDeviceMapper::Get().GetInputDeviceConnectionState(DeviceId)
699   Если (UInputDeviceSubsystem* DeviceSubsystem = UInputDeviceSubsystem::Get())
701     Записывает в Entry->HardwareId значение DeviceSubsystem->GetInputDeviceHardwareIdentifier(DeviceId)
703   Вызывает KnownDevices.Add(DeviceId, MoveTemp(Entry))
706 Вызывает RebuildDeviceList()
707 Если (SelectedDeviceId.IsSet() && SelectedDeviceId.GetValue() == DeviceId)
709   Вызывает RebuildDetails()
```

<a id="sym-309532"></a>

## SInputDevicesTab::RebuildDetails

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 713 · function

```
void SInputDevicesTab::RebuildDetails()
```

AST · строки 713–937

```
715 Если (!DetailsBox.IsValid())
717   Завершает вызов без значения
720 Если (!SelectedDeviceId.IsSet())
722   Вызывает DetailsBox->SetContent( SNew(SBox).Padding(FMargin(8.f)) [ SNew(STextBlock) .Text(LOCTEXT("NoSelection", "Select a device to view details.")) .ColorAndOpacity(FLinearColor(0.5f, 0.5f, 0.5f)) ] )
730   Завершает вызов без значения
733 Объявляет — const TSharedPtr<FKnownDevice>* DevicePtr = KnownDevices.Find(SelectedDeviceId.GetValue());
734 Если (!DevicePtr)
736   Вызывает SelectedDeviceId.Reset()
737   Вызывает RebuildDetails()
738   Завершает вызов без значения
741 Объявляет — const FKnownDevice& Device = **DevicePtr;
742 Объявляет — const FInputDeviceId DeviceId = SelectedDeviceId.GetValue();
745 Объявляет — TSharedRef<SScrollBox> InfoBox = SNew(SScrollBox);
747 Объявляет — auto AddRow = [&InfoBox](FText Label, TSharedRef<SWidget> Value) { InfoBox->AddSlot().Padding(FMargin(8.f, 3.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Label) .ColorAndOpacity(FLinearColor(0.6f, 0.6f, 0.6f)) .MinDesiredWidth(160.f) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ Value ] ]; };
768 Объявляет — auto AddTextRow = [&AddRow](FText Label, FText Value, FLinearColor Color = FLinearColor(0.9f, 0.9f, 0.9f)) { AddRow(MoveTemp(Label), SNew(STextBlock).Text(MoveTemp(Value)).ColorAndOpacity(Color)); };
773 Объявляет — const EInputDeviceConnectionState State = Device.LastState;
775 Вызывает AddTextRow(LOCTEXT("DetailDeviceId", "Device ID:"), FText::AsNumber(DeviceId.GetId()))
776 Вызывает AddTextRow(LOCTEXT("DetailPlatformUser", "Platform User:"), FText::AsNumber(Device.UserId.GetInternalId()))
777 Вызывает AddTextRow(LOCTEXT("DetailState", "Connection State:"), GetConnectionStateText(State), GetConnectionStateColor(State).GetSpecifiedColor())
779 Вызывает AddTextRow(LOCTEXT("DetailDeviceType", "Device Type:"), GetDeviceTypeText(Device.HardwareId), FLinearColor(0.7f, 0.7f, 0.7f))
781 Вызывает AddTextRow(LOCTEXT("DetailInputClass", "Input Class:"), Device.HardwareId.InputClassName.IsNone() ? LOCTEXT("DetailUnknownInputClass", "(unknown)") : FText::FromName(Device.HardwareId.InputClassName), FLinearColor(0.7f, 0.7f, 0.7f))
785 Вызывает AddTextRow(LOCTEXT("DetailHardwareId", "Hardware Identifier:"), Device.HardwareId.HardwareDeviceIdentifier.IsNone() ? LOCTEXT("DetailUnknownHardware", "(unknown)") : FText::FromName(Device.HardwareId.HardwareDeviceIdentifier), FLinearColor(0.7f, 0.7f, 0.7f))
789 Вызывает AddTextRow(LOCTEXT("DetailFeatures", "Supported Features:"), BuildSupportedFeaturesText(Device.HardwareId.SupportedFeaturesMask), FLinearColor(0.7f, 0.7f, 0.9f))
793 Объявляет — const FHardwareDeviceIdentifier* ActiveSim = ActiveSimulatedDescriptors.Find(DeviceId);
795 Объявляет — TSharedRef<SVerticalBox> SimPanel = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 4.f) [ SNew(STextBlock) .Text(LOCTEXT("SimDescHeader", "Simulated Descriptor")) .Font(FAppStyle::GetFontStyle("BoldFont")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 8.f) [ SNew(STextBlock) .Text_Lambda([this, DeviceId]() -> FText { const FHardwareDeviceIdentifier* Sim = ActiveSimulatedDescriptors.Find(DeviceId); if (!Sim) { return LOCTEXT("SimNone", "(none)"); } return FText::Format(LOCTEXT("SimActiveFmt", "{0}  ({1})"), FText::FromName(Sim->HardwareDeviceIdentifier), FText::FromName(Sim->InputClassName)); }) .ColorAndOpacity_Lambda([this, DeviceId]() -> FSlateColor { return ActiveSimulatedDescriptors.Contains(DeviceId) ? FLinearColor(0.2f, 0.9f, 0.9f) : FLinearColor(0.5f, 0.5f, 0.5f); }) .AutoWrapText(true) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 4.f) [ SNew(SComboBox<TSharedPtr<FHardwareDeviceIdentifier>>) .OptionsSource(&AvailableHardwareDevices) .InitiallySelectedItem(PendingSimDescriptors.FindOrAdd(DeviceId, AvailableHardwareDevices.IsEmpty() ? nullptr : AvailableHardwareDevices[0])) .OnSelectionChanged_Lambda([this, DeviceId](TSharedPtr<FHardwareDeviceIdentifier> NewItem, ESelectInfo::Type) { PendingSimDescriptors.Add(DeviceId, NewItem); }) .OnGenerateWidget_Lambda([](TSharedPtr<FHardwareDeviceIdentifier> Opt) -> TSharedRef<SWidget> { if (!Opt.IsValid()) { return SNew(STextBlock).Text(FText::GetEmpty()); } return SNew(STextBlock) .Text(FText::Format(LOCTEXT("SimItemFmt", "{0}  ({1})"), FText::FromName(Opt->HardwareDeviceIdentifier), FText::FromName(Opt->InputClassName))) .Margin(FMargin(4.f, 2.f)); }) .Visibility(AvailableHardwareDevices.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible) [ SNew(STextBlock) .Text_Lambda([this, DeviceId]() -> FText { const TSharedPtr<FHardwareDeviceIdentifier>* Pending = PendingSimDescriptors.Find(DeviceId); if (!Pending || !Pending->IsValid()) { return LOCTEXT("NoneSelected", "(none)"); } return FText::Format(LOCTEXT("SimItemFmt", "{0}  ({1})"), FText::FromName((*Pending)->HardwareDeviceIdentifier), FText::FromName((*Pending)->InputClassName)); }) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 4.f) [ SNew(SButton) .Text(LOCTEXT("SetSimBtn", "Set Simulated")) .HAlign(HAlign_Center) .IsEnabled_Lambda([this, DeviceId]() -> bool { const TSharedPtr<FHardwareDeviceIdentifier>* Pending = PendingSimDescriptors.Find(DeviceId); return Pending && Pending->IsValid(); }) .Visibility(AvailableHardwareDevices.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible) .OnClicked_Lambda([this, DeviceId]() -> FReply { const TSharedPtr<FHardwareDeviceIdentifier>* Pending = PendingSimDescriptors.Find(DeviceId); if (Pending && Pending->IsValid()) { #if !UE_BUILD_SHIPPING FInputDeviceDescriptor Desc; Desc.HardwareDeviceHandle = DeviceId; Desc.InputDeviceName = (*Pending)->InputClassName; Desc.HardwareDeviceIdentifier = (*Pending)->HardwareDeviceIdentifier; FInputDeviceRegistry::SetSimulatedDescriptor(DeviceId, Desc); #endif ActiveSimulatedDescriptors.Add(DeviceId, **Pending); RebuildDeviceList(); RebuildDetails(); } return FReply::Handled(); }) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .Text(LOCTEXT("ClearSimBtn", "Clear Simulated")) .HAlign(HAlign_Center) .IsEnabled_Lambda([this, DeviceId]() -> bool { return ActiveSimulatedDescriptors.Contains(DeviceId); }) .Visibility(AvailableHardwareDevices.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible) .OnClicked_Lambda([this, DeviceId]() -> FReply { #if !UE_BUILD_SHIPPING FInputDeviceRegistry::ClearSimulatedDescriptor(DeviceId); #endif ActiveSimulatedDescriptors.Remove(DeviceId); PendingSimDescriptors.Remove(DeviceId); RebuildDeviceList(); RebuildDetails(); return FReply::Handled(); }) ];
920 Вызывает DetailsBox->SetContent( SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ InfoBox ] + SHorizontalBox::Slot() .AutoWidth() .Padding(12.f, 6.f, 8.f, 6.f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(10.f, 8.f)) [ SimPanel ] ] )
```

<a id="sym-309533"></a>

## SInputDevicesTab::RebuildDetails::__anon561e616d0c02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 748 · function

```
SInputDevicesTab::RebuildDetails::__anon561e616d0c02(FText Label, TSharedRef<SWidget> Value)
```

Лямбда AST · строки 748–766

```
747 Захват лямбды — [&InfoBox]
749 Операция — InfoBox->AddSlot().Padding(FMargin(8.f, 3.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Label) .ColorAndOpacity(FLinearColor(0.6f, 0.6f, 0.6f)) .MinDesiredWidth(160.f) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ Value ] ]
```

<a id="sym-309534"></a>

## SInputDevicesTab::RebuildDetails::__anon561e616d0d02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 769 · function

```
SInputDevicesTab::RebuildDetails::__anon561e616d0d02(FText Label, FText Value, FLinearColor Color = FLinearColor(0.9f, 0.9f, 0.9f))
```

Лямбда AST · строки 769–771

```
768 Захват лямбды — [&AddRow]
770 Вызывает AddRow(MoveTemp(Label), SNew(STextBlock).Text(MoveTemp(Value)).ColorAndOpacity(Color))
```

<a id="sym-309535"></a>

## SInputDevicesTab::RebuildDetails::__anon561e616d0e02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 812 · function

```
FText SInputDevicesTab::RebuildDetails::__anon561e616d0e02()
```

Лямбда AST · строки 812–818

```
811 Захват лямбды — [this, DeviceId]
813 Объявляет — const FHardwareDeviceIdentifier* Sim = ActiveSimulatedDescriptors.Find(DeviceId);
814 Если (!Sim)
814   Возвращает LOCTEXT("SimNone", "(none)")
815 Возвращает FText::Format(LOCTEXT("SimActiveFmt", "{0}  ({1})"), FText::FromName(Sim->HardwareDeviceIdentifier), FText::FromName(Sim->InputClassName))
```

<a id="sym-309536"></a>

## SInputDevicesTab::RebuildDetails::__anon561e616d0f02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 820 · function

```
FSlateColor SInputDevicesTab::RebuildDetails::__anon561e616d0f02()
```

Лямбда AST · строки 820–823

```
819 Захват лямбды — [this, DeviceId]
821 Возвращает ActiveSimulatedDescriptors.Contains(DeviceId) ? FLinearColor(0.2f, 0.9f, 0.9f) : FLinearColor(0.5f, 0.5f, 0.5f)
```

<a id="sym-309537"></a>

## SInputDevicesTab::RebuildDetails::__anon561e616d1002

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 836 · function

```
SInputDevicesTab::RebuildDetails::__anon561e616d1002(TSharedPtr<FHardwareDeviceIdentifier> NewItem, ESelectInfo::Type)
```

Лямбда AST · строки 836–838

```
835 Захват лямбды — [this, DeviceId]
837 Вызывает PendingSimDescriptors.Add(DeviceId, NewItem)
```

<a id="sym-309538"></a>

## SInputDevicesTab::RebuildDetails::__anon561e616d1102

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 840 · function

```
TSharedRef<SWidget> SInputDevicesTab::RebuildDetails::__anon561e616d1102(TSharedPtr<FHardwareDeviceIdentifier> Opt)
```

Лямбда AST · строки 840–847

```
839 Захват лямбды — []
841 Если (!Opt.IsValid())
841   Возвращает SNew(STextBlock).Text(FText::GetEmpty())
842 Возвращает SNew(STextBlock) .Text(FText::Format(LOCTEXT("SimItemFmt", "{0}  ({1})"), FText::FromName(Opt->HardwareDeviceIdentifier), FText::FromName(Opt->InputClassName))) .Margin(FMargin(4.f, 2.f))
```

<a id="sym-309539"></a>

## SInputDevicesTab::RebuildDetails::__anon561e616d1202

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 852 · function

```
FText SInputDevicesTab::RebuildDetails::__anon561e616d1202()
```

Лямбда AST · строки 852–858

```
851 Захват лямбды — [this, DeviceId]
853 Объявляет — const TSharedPtr<FHardwareDeviceIdentifier>* Pending = PendingSimDescriptors.Find(DeviceId);
854 Если (!Pending || !Pending->IsValid())
854   Возвращает LOCTEXT("NoneSelected", "(none)")
855 Возвращает FText::Format(LOCTEXT("SimItemFmt", "{0}  ({1})"), FText::FromName((*Pending)->HardwareDeviceIdentifier), FText::FromName((*Pending)->InputClassName))
```

<a id="sym-309540"></a>

## SInputDevicesTab::RebuildDetails::__anon561e616d1302

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 870 · function

```
bool SInputDevicesTab::RebuildDetails::__anon561e616d1302()
```

Лямбда AST · строки 870–873

```
869 Захват лямбды — [this, DeviceId]
871 Объявляет — const TSharedPtr<FHardwareDeviceIdentifier>* Pending = PendingSimDescriptors.Find(DeviceId);
872 Возвращает Pending && Pending->IsValid()
```

<a id="sym-309541"></a>

## SInputDevicesTab::RebuildDetails::__anon561e616d1402

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 876 · function

```
FReply SInputDevicesTab::RebuildDetails::__anon561e616d1402()
```

Лямбда AST · строки 876–892

```
875 Захват лямбды — [this, DeviceId]
877 Объявляет — const TSharedPtr<FHardwareDeviceIdentifier>* Pending = PendingSimDescriptors.Find(DeviceId);
878 Если (Pending && Pending->IsValid())
880   Ветка препроцессора — #if !UE_BUILD_SHIPPING
881     Объявляет — FInputDeviceDescriptor Desc;
882     Записывает в Desc.HardwareDeviceHandle значение DeviceId
883     Записывает в Desc.InputDeviceName значение (*Pending)->InputClassName
884     Записывает в Desc.HardwareDeviceIdentifier значение (*Pending)->HardwareDeviceIdentifier
885     Вызывает FInputDeviceRegistry::SetSimulatedDescriptor(DeviceId, Desc)
887   Вызывает ActiveSimulatedDescriptors.Add(DeviceId, **Pending)
888   Вызывает RebuildDeviceList()
889   Вызывает RebuildDetails()
891 Возвращает FReply::Handled()
```

<a id="sym-309542"></a>

## SInputDevicesTab::RebuildDetails::__anon561e616d1502

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 902 · function

```
bool SInputDevicesTab::RebuildDetails::__anon561e616d1502()
```

Лямбда AST · строки 902–904

```
901 Захват лямбды — [this, DeviceId]
903 Возвращает ActiveSimulatedDescriptors.Contains(DeviceId)
```

<a id="sym-309543"></a>

## SInputDevicesTab::RebuildDetails::__anon561e616d1602

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.cpp, строка 907 · function

```
FReply SInputDevicesTab::RebuildDetails::__anon561e616d1602()
```

Лямбда AST · строки 907–916

```
906 Захват лямбды — [this, DeviceId]
908 Ветка препроцессора — #if !UE_BUILD_SHIPPING
909   Вызывает FInputDeviceRegistry::ClearSimulatedDescriptor(DeviceId)
911 Вызывает ActiveSimulatedDescriptors.Remove(DeviceId)
912 Вызывает PendingSimDescriptors.Remove(DeviceId)
913 Вызывает RebuildDeviceList()
914 Вызывает RebuildDetails()
915 Возвращает FReply::Handled()
```

<a id="sym-309544"></a>

## SInputDevicesTab::SLATE_BEGIN_ARGS

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.h, строка 39 · function

```
SInputDevicesTab::SLATE_BEGIN_ARGS(SInputDevicesTab)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-309545"></a>

## SInputDevicesTab::SLATE_END_ARGS

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.h, строка 40 · prototype

```
SInputDevicesTab::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-309546"></a>

## SInputDevicesTab::~SInputDevicesTab

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.h, строка 43 · prototype

```
SInputDevicesTab::~SInputDevicesTab()
```

[Разбор связанной реализации](symbols-0310.md#sym-309524)

<a id="sym-309547"></a>

## SInputDevicesTab::SetPlayerController

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.h, строка 45 · function

```
void SInputDevicesTab::SetPlayerController(APlayerController * PC)
```

AST · строки 45–45

```
45 Записывает в WeakPC значение PC
45 Вызывает RebuildDeviceList()
```

<a id="sym-309548"></a>

## SInputDevicesTab::RebuildDeviceList

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.h, строка 48 · prototype

```
void SInputDevicesTab::RebuildDeviceList()
```

[Разбор связанной реализации](symbols-0310.md#sym-309525)

<a id="sym-309549"></a>

## SInputDevicesTab::RebuildDetails

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.h, строка 49 · prototype

```
void SInputDevicesTab::RebuildDetails()
```

[Разбор связанной реализации](symbols-0310.md#sym-309532)

<a id="sym-309550"></a>

## SInputDevicesTab::OnGenerateDeviceRow

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.h, строка 50 · prototype

```
TSharedRef<ITableRow> SInputDevicesTab::OnGenerateDeviceRow(TSharedPtr<FDeviceListItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0310.md#sym-309528)

<a id="sym-309551"></a>

## SInputDevicesTab::OnDeviceConnectionChanged

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.h, строка 51 · prototype

```
void SInputDevicesTab::OnDeviceConnectionChanged(EInputDeviceConnectionState NewState,FPlatformUserId UserId,FInputDeviceId DeviceId)
```

[Разбор связанной реализации](symbols-0310.md#sym-309529)

<a id="sym-309552"></a>

## SInputDevicesTab::OnHardwareDeviceChanged

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.h, строка 52 · prototype

```
void SInputDevicesTab::OnHardwareDeviceChanged(FPlatformUserId UserId,FInputDeviceId DeviceId)
```

[Разбор связанной реализации](symbols-0310.md#sym-309530)

<a id="sym-309553"></a>

## SInputDevicesTab::OnDevicePairingChanged

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SInputDevicesTab.h, строка 53 · prototype

```
void SInputDevicesTab::OnDevicePairingChanged(FInputDeviceId DeviceId,FPlatformUserId NewUserId,FPlatformUserId OldUserId)
```

[Разбор связанной реализации](symbols-0310.md#sym-309531)

<a id="sym-309554"></a>

## SPlayerInputDebugger::Construct

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 37 · function

```
void SPlayerInputDebugger::Construct(const FArguments & InArgs)
```

AST · строки 37–292

```
41 Вызывает SAssignNew(PlayerInputEventsTab, SPlayerInputEventsTab)
42 Вызывает SAssignNew(DevicesTab, SInputDevicesTab)
43 Вызывает SAssignNew(EnhancedInputTab, SEnhancedInputTab)
44 Вызывает SAssignNew(GlobalInfoSection, SGlobalInputInfoSection)
50 Объявляет — TSharedPtr<SDockTab> ParentTab = InArgs._ParentTab;
51 Вызывает check(ParentTab.IsValid())
53 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(ParentTab.ToSharedRef())
55 Вызывает TabManager->SetOnPersistLayout(FTabManager::FOnPersistLayout::CreateStatic( [](const TSharedRef<FTabManager::FLayout>& InLayout) { if (InLayout->GetPrimaryArea().Pin().IsValid()) { FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, InLayout); } }))
65 Вызывает ParentTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateSP( this, &SPlayerInputDebugger::OnParentTabClosed))
72 Объявляет — TSharedRef<SPlayerInputEventsTab> Content = PlayerInputEventsTab.ToSharedRef();
73 Вызывает TabManager->RegisterTabSpawner(PlayerInputDebuggerTabs::InputEvents, FOnSpawnTab::CreateLambda([Content](const FSpawnTabArgs&) -> TSharedRef<SDockTab> { return SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("TabInputEvents", "Input Events")) [ Content ]; })) .SetDisplayName(LOCTEXT("TabInputEvents", "Input Events"))
84 Объявляет — TSharedRef<SInputDevicesTab> Content = DevicesTab.ToSharedRef();
85 Вызывает TabManager->RegisterTabSpawner(PlayerInputDebuggerTabs::InputDevices, FOnSpawnTab::CreateLambda([Content](const FSpawnTabArgs&) -> TSharedRef<SDockTab> { return SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("TabInputDevices", "Input Devices")) [ Content ]; })) .SetDisplayName(LOCTEXT("TabInputDevices", "Input Devices"))
96 Объявляет — TSharedRef<SEnhancedInputTab> Content = EnhancedInputTab.ToSharedRef();
97 Вызывает TabManager->RegisterTabSpawner(PlayerInputDebuggerTabs::EnhancedInput, FOnSpawnTab::CreateLambda([Content](const FSpawnTabArgs&) -> TSharedRef<SDockTab> { return SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("TabEnhancedInput", "Enhanced Input")) [ Content ]; })) .SetDisplayName(LOCTEXT("TabEnhancedInput", "Enhanced Input"))
111 Записывает в TabLayout значение FTabManager::NewLayout("Standalone_PlayerInputDebugger_Layout_v1") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->AddTab(PlayerInputDebuggerTabs::InputEvents, ETabState::OpenedTab) ->AddTab(PlayerInputDebuggerTabs::InputDevices, ETabState::OpenedTab) ->AddTab(PlayerInputDebuggerTabs::EnhancedInput, ETabState::OpenedTab) ->SetForegroundTab(PlayerInputDebuggerTabs::EnhancedInput) ) )
126 Записывает в TabLayout значение FLayoutSaveRestore::LoadFromConfig(GEditorLayoutIni, TabLayout.ToSharedRef())
128 Объявляет — TSharedRef<SWidget> TabContent = TabManager->RestoreFrom( TabLayout.ToSharedRef(), TSharedPtr<SWindow>()).ToSharedRef();
134 Объявляет — TSharedPtr<FUICommandList> CommandList = MakeShared<FUICommandList>();
135 Объявляет — TWeakPtr<FTabManager> WeakTabManager = TabManager;
137 Объявляет — const auto ToggleTab = [](TWeakPtr<FTabManager> InMgr, FName InTab) { if (TSharedPtr<FTabManager> Mgr = InMgr.Pin()) { if (TSharedPtr<SDockTab> Existing = Mgr->FindExistingLiveTab(InTab)) { Existing->RequestCloseTab(); } else { Mgr->TryInvokeTab(InTab); } } };
151 Объявляет — const auto IsTabVisible = [](TWeakPtr<FTabManager> InMgr, FName InTab) -> bool { if (TSharedPtr<FTabManager> Mgr = InMgr.Pin()) { return Mgr->FindExistingLiveTab(InTab).IsValid(); } return false; };
160 Объявляет — FMenuBarBuilder MenuBarBuilder(CommandList);
161 Вызывает MenuBarBuilder.AddPullDownMenu( LOCTEXT("WindowMenuLabel", "Window"), FText::GetEmpty(), FNewMenuDelegate::CreateLambda([WeakTabManager, ToggleTab, IsTabVisible](FMenuBuilder& Builder) { Builder.AddMenuEntry( LOCTEXT("TabInputEvents", "Input Events"), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakTabManager, ToggleTab]() { ToggleTab(WeakTabManager, PlayerInputDebuggerTabs::InputEvents); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakTabManager, IsTabVisible]() { return IsTabVisible(WeakTabManager, PlayerInputDebuggerTabs::InputEvents); }) ), NAME_None, EUserInterfaceActionType::ToggleButton); Builder.AddMenuEntry( LOCTEXT("TabInputDevices", "Input Devices"), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakTabManager, ToggleTab]() { ToggleTab(WeakTabManager, PlayerInputDebuggerTabs::InputDevices); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakTabManager, IsTabVisible]() { return IsTabVisible(WeakTabManager, PlayerInputDebuggerTabs::InputDevices); }) ), NAME_None, EUserInterfaceActionType::ToggleButton); Builder.AddMenuEntry( LOCTEXT("TabEnhancedInput", "Enhanced Input"), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakTabManager, ToggleTab]() { ToggleTab(WeakTabManager, PlayerInputDebuggerTabs::EnhancedInput); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakTabManager, IsTabVisible]() { return IsTabVisible(WeakTabManager, PlayerInputDebuggerTabs::EnhancedInput); }) ), NAME_None, EUserInterfaceActionType::ToggleButton); }) )
195 Объявляет — TSharedRef<SWidget> MenuBarWidget = MenuBarBuilder.MakeWidget();
196 Вызывает TabManager->SetMenuMultiBox(MenuBarBuilder.GetMultiBox(), MenuBarWidget)
201 Операция — ChildSlot [ SNew(SVerticalBox) // Window menu bar + SVerticalBox::Slot() .AutoHeight() [ MenuBarWidget ] // Player controller selector + SVerticalBox::Slot() .AutoHeight() .Padding(6.f, 4.f, 6.f, 4.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 6.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("PCLabel", "Player Controller:")) ] + SHorizontalBox::Slot() .MaxWidth(320.f) .AutoWidth() [ SAssignNew(PCCombo, SComboBox<TSharedPtr<FPlayerControllerEntry>>) .OptionsSource(&PCEntries) .OnGenerateWidget(this, &SPlayerInputDebugger::MakePCComboEntry) .OnSelectionChanged(this, &SPlayerInputDebugger::OnPCSelected) .Content() [ SNew(STextBlock) .Text(this, &SPlayerInputDebugger::GetSelectedPCText) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("RefreshTooltip", "Refresh player controller list")) .OnClicked_Lambda([this]() -> FReply { RefreshPlayerControllers(); return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Refresh")) .DesiredSizeOverride(FVector2D(16.f, 16.f)) ] ] ] // Global input overview — always visible above the tab area + SVerticalBox::Slot() .AutoHeight() [ GlobalInfoSection.ToSharedRef() ] // Dockable tab area + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.DarkGroupBorder")) .Padding(FMargin(0.f, 2.f)) [ TabContent ] ] ]
285 Записывает в BeginPIEHandle значение FEditorDelegates::BeginPIE.AddRaw(this, &SPlayerInputDebugger::OnBeginPIE)
286 Записывает в EndPIEHandle значение FEditorDelegates::EndPIE.AddRaw(this, &SPlayerInputDebugger::OnEndPIE)
287 Записывает в PostLoginHandle значение FGameModeEvents::OnGameModePostLoginEvent().AddRaw(this, &SPlayerInputDebugger::OnGameModePostLogin)
288 Записывает в LogoutHandle значение FGameModeEvents::OnGameModeLogoutEvent().AddRaw(this, &SPlayerInputDebugger::OnGameModeLogout)
291 Вызывает RefreshPlayerControllers()
```

<a id="sym-309555"></a>

## SPlayerInputDebugger::Construct::__anon9bb688650102

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 57 · function

```
SPlayerInputDebugger::Construct::__anon9bb688650102(const TSharedRef<FTabManager::FLayout>& InLayout)
```

Лямбда AST · строки 57–62

```
56 Захват лямбды — []
58 Если (InLayout->GetPrimaryArea().Pin().IsValid())
60   Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, InLayout)
```

<a id="sym-309556"></a>

## SPlayerInputDebugger::Construct::__anon9bb688650202

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 75 · function

```
TSharedRef<SDockTab> SPlayerInputDebugger::Construct::__anon9bb688650202(const FSpawnTabArgs&)
```

Лямбда AST · строки 75–80

```
74 Захват лямбды — [Content]
76 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("TabInputEvents", "Input Events")) [ Content ]
```

<a id="sym-309557"></a>

## SPlayerInputDebugger::Construct::__anon9bb688650302

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 87 · function

```
TSharedRef<SDockTab> SPlayerInputDebugger::Construct::__anon9bb688650302(const FSpawnTabArgs&)
```

Лямбда AST · строки 87–92

```
86 Захват лямбды — [Content]
88 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("TabInputDevices", "Input Devices")) [ Content ]
```

<a id="sym-309558"></a>

## SPlayerInputDebugger::Construct::__anon9bb688650402

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 99 · function

```
TSharedRef<SDockTab> SPlayerInputDebugger::Construct::__anon9bb688650402(const FSpawnTabArgs&)
```

Лямбда AST · строки 99–104

```
98 Захват лямбды — [Content]
100 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("TabEnhancedInput", "Enhanced Input")) [ Content ]
```

<a id="sym-309559"></a>

## SPlayerInputDebugger::Construct::__anon9bb688650502

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 138 · function

```
SPlayerInputDebugger::Construct::__anon9bb688650502(TWeakPtr<FTabManager> InMgr, FName InTab)
```

Лямбда AST · строки 138–150

```
137 Захват лямбды — []
139 Если (TSharedPtr<FTabManager> Mgr = InMgr.Pin())
141   Если (TSharedPtr<SDockTab> Existing = Mgr->FindExistingLiveTab(InTab))
143     Вызывает Existing->RequestCloseTab()
145   Иначе
147     Вызывает Mgr->TryInvokeTab(InTab)
```

<a id="sym-309560"></a>

## SPlayerInputDebugger::Construct::__anon9bb688650602

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 152 · function

```
bool SPlayerInputDebugger::Construct::__anon9bb688650602(TWeakPtr<FTabManager> InMgr, FName InTab)
```

Лямбда AST · строки 152–158

```
151 Захват лямбды — []
153 Если (TSharedPtr<FTabManager> Mgr = InMgr.Pin())
155   Возвращает Mgr->FindExistingLiveTab(InTab).IsValid()
157 Возвращает false
```

<a id="sym-309561"></a>

## SPlayerInputDebugger::Construct::__anon9bb688650702

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 165 · function

```
SPlayerInputDebugger::Construct::__anon9bb688650702(FMenuBuilder& Builder)
```

Лямбда AST · строки 165–192

```
164 Захват лямбды — [WeakTabManager, ToggleTab, IsTabVisible]
166 Вызывает Builder.AddMenuEntry( LOCTEXT("TabInputEvents", "Input Events"), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakTabManager, ToggleTab]() { ToggleTab(WeakTabManager, PlayerInputDebuggerTabs::InputEvents); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakTabManager, IsTabVisible]() { return IsTabVisible(WeakTabManager, PlayerInputDebuggerTabs::InputEvents); }) ), NAME_None, EUserInterfaceActionType::ToggleButton)
175 Вызывает Builder.AddMenuEntry( LOCTEXT("TabInputDevices", "Input Devices"), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakTabManager, ToggleTab]() { ToggleTab(WeakTabManager, PlayerInputDebuggerTabs::InputDevices); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakTabManager, IsTabVisible]() { return IsTabVisible(WeakTabManager, PlayerInputDebuggerTabs::InputDevices); }) ), NAME_None, EUserInterfaceActionType::ToggleButton)
184 Вызывает Builder.AddMenuEntry( LOCTEXT("TabEnhancedInput", "Enhanced Input"), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakTabManager, ToggleTab]() { ToggleTab(WeakTabManager, PlayerInputDebuggerTabs::EnhancedInput); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakTabManager, IsTabVisible]() { return IsTabVisible(WeakTabManager, PlayerInputDebuggerTabs::EnhancedInput); }) ), NAME_None, EUserInterfaceActionType::ToggleButton)
```

<a id="sym-309562"></a>

## SPlayerInputDebugger::Construct::__anon9bb688650702::__anon9bb688650802

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 170 · function

```
SPlayerInputDebugger::Construct::__anon9bb688650702::__anon9bb688650802()
```

Лямбда AST · строки 170–170

```
170 Захват лямбды — [WeakTabManager, ToggleTab]
170 Вызывает ToggleTab(WeakTabManager, PlayerInputDebuggerTabs::InputEvents)
```

<a id="sym-309563"></a>

## SPlayerInputDebugger::Construct::__anon9bb688650702::__anon9bb688650902

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 172 · function

```
SPlayerInputDebugger::Construct::__anon9bb688650702::__anon9bb688650902()
```

Лямбда AST · строки 172–172

```
172 Захват лямбды — [WeakTabManager, IsTabVisible]
172 Возвращает IsTabVisible(WeakTabManager, PlayerInputDebuggerTabs::InputEvents)
```

<a id="sym-309564"></a>

## SPlayerInputDebugger::Construct::__anon9bb688650702::__anon9bb688650a02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 179 · function

```
SPlayerInputDebugger::Construct::__anon9bb688650702::__anon9bb688650a02()
```

Лямбда AST · строки 179–179

```
179 Захват лямбды — [WeakTabManager, ToggleTab]
179 Вызывает ToggleTab(WeakTabManager, PlayerInputDebuggerTabs::InputDevices)
```

<a id="sym-309565"></a>

## SPlayerInputDebugger::Construct::__anon9bb688650702::__anon9bb688650b02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 181 · function

```
SPlayerInputDebugger::Construct::__anon9bb688650702::__anon9bb688650b02()
```

Лямбда AST · строки 181–181

```
181 Захват лямбды — [WeakTabManager, IsTabVisible]
181 Возвращает IsTabVisible(WeakTabManager, PlayerInputDebuggerTabs::InputDevices)
```

<a id="sym-309566"></a>

## SPlayerInputDebugger::Construct::__anon9bb688650702::__anon9bb688650c02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 188 · function

```
SPlayerInputDebugger::Construct::__anon9bb688650702::__anon9bb688650c02()
```

Лямбда AST · строки 188–188

```
188 Захват лямбды — [WeakTabManager, ToggleTab]
188 Вызывает ToggleTab(WeakTabManager, PlayerInputDebuggerTabs::EnhancedInput)
```

<a id="sym-309567"></a>

## SPlayerInputDebugger::Construct::__anon9bb688650702::__anon9bb688650d02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 190 · function

```
SPlayerInputDebugger::Construct::__anon9bb688650702::__anon9bb688650d02()
```

Лямбда AST · строки 190–190

```
190 Захват лямбды — [WeakTabManager, IsTabVisible]
190 Возвращает IsTabVisible(WeakTabManager, PlayerInputDebuggerTabs::EnhancedInput)
```

<a id="sym-309568"></a>

## SPlayerInputDebugger::Construct::__anon9bb688650e02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 252 · function

```
FReply SPlayerInputDebugger::Construct::__anon9bb688650e02()
```

Лямбда AST · строки 252–255

```
251 Захват лямбды — [this]
253 Вызывает RefreshPlayerControllers()
254 Возвращает FReply::Handled()
```

<a id="sym-309569"></a>

## SPlayerInputDebugger::~SPlayerInputDebugger

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 294 · function

```
SPlayerInputDebugger::~SPlayerInputDebugger()
```

AST · строки 294–306

```
296 Если (TabManager.IsValid())
298   Вызывает TabManager->UnregisterAllTabSpawners()
299   Вызывает TabManager.Reset()
302 Вызывает FEditorDelegates::BeginPIE.Remove(BeginPIEHandle)
303 Вызывает FEditorDelegates::EndPIE.Remove(EndPIEHandle)
304 Вызывает FGameModeEvents::OnGameModePostLoginEvent().Remove(PostLoginHandle)
305 Вызывает FGameModeEvents::OnGameModeLogoutEvent().Remove(LogoutHandle)
```

<a id="sym-309570"></a>

## SPlayerInputDebugger::OnParentTabClosed

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 308 · function

```
void SPlayerInputDebugger::OnParentTabClosed(TSharedRef<SDockTab>)
```

AST · строки 308–315

```
310 Если (TabManager.IsValid())
312   Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, TabManager->PersistLayout())
313   Вызывает TabManager->CloseAllAreas()
```

<a id="sym-309571"></a>

## SPlayerInputDebugger::RefreshPlayerControllers

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 317 · function

```
void SPlayerInputDebugger::RefreshPlayerControllers(const bool bIsPlayEnding)
```

AST · строки 317–373

```
319 Вызывает PCEntries.Empty()
321 Если (!GEngine)
323   Завершает вызов без значения
326 Если (!bIsPlayEnding)
328   Объявляет — int32 PCIndex = 0;
329   Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
331     Если (Context.WorldType != EWorldType::PIE)
333       Переходит к следующей итерации — continue;
336     Объявляет — UWorld* World = Context.World();
337     Если (!World)
339       Переходит к следующей итерации — continue;
342     Цикл — for (FConstPlayerControllerIterator It = World->GetPlayerControllerIterator(); It; ++It)
344       Если (APlayerController* PC = It->Get())
346         Объявляет — TSharedPtr<FPlayerControllerEntry> Entry = MakeShared<FPlayerControllerEntry>();
347         Записывает в Entry->PC значение PC
348         Записывает в Entry->DisplayName значение FText::Format( LOCTEXT("PCEntryFmt", "Player Controller {0} ({1})"), FText::AsNumber(PCIndex), FText::FromString(PC->GetName()))
352         Вызывает PCEntries.Add(MoveTemp(Entry))
353         Операция — ++PCIndex
359 Если (PCCombo.IsValid())
361   Вызывает PCCombo->RefreshOptions()
365 Если (!PCEntries.IsEmpty())
367   Вызывает SelectEntry(PCEntries[0])
369 Иначе
371   Вызывает SelectEntry(nullptr)
```

<a id="sym-309572"></a>

## SPlayerInputDebugger::OnBeginPIE

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 375 · function

```
void SPlayerInputDebugger::OnBeginPIE(const bool bIsSimulating)
```

AST · строки 375–385

```
379 Вызывает PCEntries.Empty()
380 Если (PCCombo.IsValid())
382   Вызывает PCCombo->RefreshOptions()
384 Вызывает SelectEntry(nullptr)
```

<a id="sym-309573"></a>

## SPlayerInputDebugger::OnGameModePostLogin

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 387 · function

```
void SPlayerInputDebugger::OnGameModePostLogin(AGameModeBase * GameMode,APlayerController * NewPlayer)
```

Передаёт управление RefreshPlayerControllers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 387–390

```
389 Вызывает RefreshPlayerControllers()
```

<a id="sym-309574"></a>

## SPlayerInputDebugger::OnGameModeLogout

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 392 · function

```
void SPlayerInputDebugger::OnGameModeLogout(AGameModeBase * GameMode,AController * Exiting)
```

AST · строки 392–401

```
397 Если (GEditor && GEditor->IsPlayingSessionInEditor())
```

<a id="sym-309575"></a>

## SPlayerInputDebugger::OnEndPIE

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 403 · function

```
void SPlayerInputDebugger::OnEndPIE(const bool bIsSimulating)
```

AST · строки 403–413

```
405 Вызывает PCEntries.Empty()
406 Если (PCCombo.IsValid())
408   Вызывает PCCombo->RefreshOptions()
410 Вызывает SelectEntry(nullptr)
412 Вызывает RefreshPlayerControllers(true)
```

<a id="sym-309576"></a>

## SPlayerInputDebugger::OnPCSelected

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 415 · function

```
void SPlayerInputDebugger::OnPCSelected(TSharedPtr<FPlayerControllerEntry> Entry,ESelectInfo::Type SelectInfo)
```

Передаёт управление SelectEntry с аргументами Entry. Сам вызов записан как отдельная инструкция.

AST · строки 415–418

```
417 Вызывает SelectEntry(Entry)
```

<a id="sym-309577"></a>

## SPlayerInputDebugger::SelectEntry

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 420 · function

```
void SPlayerInputDebugger::SelectEntry(TSharedPtr<FPlayerControllerEntry> Entry)
```

AST · строки 420–444

```
422 Записывает в SelectedEntry значение Entry
423 Объявляет — APlayerController* PC = Entry.IsValid() ? Entry->PC.Get() : nullptr;
425 Если (EnhancedInputTab.IsValid())
427   Вызывает EnhancedInputTab->SetPlayerController(PC)
430 Если (DevicesTab.IsValid())
432   Вызывает DevicesTab->SetPlayerController(PC)
435 Если (PlayerInputEventsTab.IsValid())
437   Вызывает PlayerInputEventsTab->SetPlayerController(PC)
440 Если (GlobalInfoSection.IsValid())
442   Вызывает GlobalInfoSection->SetPlayerController(PC)
```

<a id="sym-309578"></a>

## SPlayerInputDebugger::MakePCComboEntry

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 446 · function

```
TSharedRef<SWidget> SPlayerInputDebugger::MakePCComboEntry(TSharedPtr<FPlayerControllerEntry> Entry)
```

AST · строки 446–451

```
448 Возвращает SNew(STextBlock) .Text(Entry.IsValid() ? Entry->DisplayName : LOCTEXT("NullPC", "(none)")) .Margin(FMargin(4.f, 2.f))
```

<a id="sym-309579"></a>

## SPlayerInputDebugger::GetSelectedPCText

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.cpp, строка 453 · function

```
FText SPlayerInputDebugger::GetSelectedPCText() const
```

AST · строки 453–460

```
455 Если (SelectedEntry.IsValid() && SelectedEntry->PC.IsValid())
457   Возвращает SelectedEntry->DisplayName
459 Возвращает LOCTEXT("NoPCSelected", "(No player controller — start PIE)")
```

<a id="sym-309580"></a>

## SPlayerInputDebugger::SLATE_BEGIN_ARGS

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.h, строка 32 · function

```
SPlayerInputDebugger::SLATE_BEGIN_ARGS(SPlayerInputDebugger)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-309581"></a>

## SPlayerInputDebugger::SLATE_ARGUMENT

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.h, строка 34 · prototype

```
SPlayerInputDebugger::SLATE_ARGUMENT(TSharedPtr<SDockTab>,ParentTab)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The nomad SDockTab that hosts this widget. Required to create the local tab manager.
```

<a id="sym-309582"></a>

## SPlayerInputDebugger::~SPlayerInputDebugger

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.h, строка 38 · prototype

```
SPlayerInputDebugger::~SPlayerInputDebugger()
```

[Разбор связанной реализации](symbols-0310.md#sym-309569)

<a id="sym-309583"></a>

## SPlayerInputDebugger::RefreshPlayerControllers

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.h, строка 41 · prototype

```
void SPlayerInputDebugger::RefreshPlayerControllers(const bool bIsPlayEnding=false)
```

[Разбор связанной реализации](symbols-0310.md#sym-309571)

<a id="sym-309584"></a>

## SPlayerInputDebugger::OnBeginPIE

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.h, строка 42 · prototype

```
void SPlayerInputDebugger::OnBeginPIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0310.md#sym-309572)

<a id="sym-309585"></a>

## SPlayerInputDebugger::OnEndPIE

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.h, строка 43 · prototype

```
void SPlayerInputDebugger::OnEndPIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0310.md#sym-309575)

<a id="sym-309586"></a>

## SPlayerInputDebugger::OnGameModePostLogin

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.h, строка 44 · prototype

```
void SPlayerInputDebugger::OnGameModePostLogin(AGameModeBase * GameMode,APlayerController * NewPlayer)
```

[Разбор связанной реализации](symbols-0310.md#sym-309573)

<a id="sym-309587"></a>

## SPlayerInputDebugger::OnGameModeLogout

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.h, строка 45 · prototype

```
void SPlayerInputDebugger::OnGameModeLogout(AGameModeBase * GameMode,AController * Exiting)
```

[Разбор связанной реализации](symbols-0310.md#sym-309574)

<a id="sym-309588"></a>

## SPlayerInputDebugger::OnPCSelected

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.h, строка 46 · prototype

```
void SPlayerInputDebugger::OnPCSelected(TSharedPtr<FPlayerControllerEntry> Entry,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0310.md#sym-309576)

<a id="sym-309589"></a>

## SPlayerInputDebugger::MakePCComboEntry

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.h, строка 47 · prototype

```
TSharedRef<SWidget> SPlayerInputDebugger::MakePCComboEntry(TSharedPtr<FPlayerControllerEntry> Entry)
```

[Разбор связанной реализации](symbols-0310.md#sym-309578)

<a id="sym-309590"></a>

## SPlayerInputDebugger::GetSelectedPCText

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.h, строка 48 · prototype

```
FText SPlayerInputDebugger::GetSelectedPCText() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309579)

<a id="sym-309591"></a>

## SPlayerInputDebugger::SelectEntry

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.h, строка 49 · prototype

```
void SPlayerInputDebugger::SelectEntry(TSharedPtr<FPlayerControllerEntry> Entry)
```

[Разбор связанной реализации](symbols-0310.md#sym-309577)

<a id="sym-309592"></a>

## SPlayerInputDebugger::OnParentTabClosed

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputDebugger.h, строка 50 · prototype

```
void SPlayerInputDebugger::OnParentTabClosed(TSharedRef<SDockTab> ClosedTab)
```

[Разбор связанной реализации](symbols-0310.md#sym-309570)

<a id="sym-309593"></a>

## GetSlateRowStyle

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 47 · function

```
const FTableRowStyle & GetSlateRowStyle()
```

Границы Ctags · строки 47–53

```
49 Объявляет — static const FTableRowStyle Style = FTableRowStyle(FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row")) .SetEvenRowBackgroundBrush(FSlateColorBrush(FLinearColor(0.05f, 0.05f, 0.13f))) .SetOddRowBackgroundBrush(FSlateColorBrush(FLinearColor(0.04f, 0.04f, 0.10f)));
52 Возвращает Style
```

<a id="sym-309594"></a>

## GetSlateEventTypeText

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 55 · function

```
FText GetSlateEventTypeText(ESlateDebuggingInputEvent Type)
```

AST · строки 55–62

```
57 Если (const UEnum* E = StaticEnum<ESlateDebuggingInputEvent>())
59   Возвращает E->GetDisplayNameTextByValue((int64)Type)
61 Возвращает FText::AsNumber((int32)Type)
```

<a id="sym-309595"></a>

## FormatInputValue

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 65 · function

```
FString FormatInputValue(const FVector & V)
```

AST · строки 65–70

```
67 Если (V.Z != 0.f)
67   Возвращает FString::Printf(TEXT("%.3f, %.3f, %.3f"), V.X, V.Y, V.Z)
68 Если (V.Y != 0.f)
68   Возвращает FString::Printf(TEXT("%.3f, %.3f"), V.X, V.Y)
69 Возвращает FString::Printf(TEXT("%.3f"), V.X)
```

<a id="sym-309596"></a>

## __anond28da92c0111::SUnifiedInputEventRow::SLATE_BEGIN_ARGS

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 80 · function

```
__anond28da92c0111::SUnifiedInputEventRow::SLATE_BEGIN_ARGS(SUnifiedInputEventRow)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-309597"></a>

## __anond28da92c0111::SUnifiedInputEventRow::SLATE_ARGUMENT

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 81 · function

```
__anond28da92c0111::SUnifiedInputEventRow::SLATE_ARGUMENT(TSharedPtr<FUnifiedInputEventRecord>,Item)
```

Границы Ctags · строки 81–93

```
86 Записывает в Item значение InArgs._Item
87 Объявляет — FSuperRowType::FArguments SuperArgs = FSuperRowType::FArguments().Padding(FMargin(2.f, 1.f));
88 Если (Item->Source == EInputEventSource::Slate || Item->Source == EInputEventSource::SlateMouseCapture)
90   Вызывает SuperArgs.Style(&GetSlateRowStyle())
92 Вызывает SMultiColumnTableRow<TSharedPtr<FUnifiedInputEventRecord>>::Construct(SuperArgs, InOwnerTableView)
```

<a id="sym-309598"></a>

## __anond28da92c0111::SUnifiedInputEventRow::GenerateWidgetForColumn

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 95 · function

```
TSharedRef<SWidget> __anond28da92c0111::SUnifiedInputEventRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 95–279

```
97 Вызывает check(Item.IsValid())
99 Объявляет — const bool bIsFlush = (Item->Source == EInputEventSource::PlayerFlush);
100 Объявляет — const bool bIsMouseCapture = (Item->Source == EInputEventSource::SlateMouseCapture);
101 Объявляет — static const FLinearColor FlushColor(0.9f, 0.2f, 0.2f);
102 Объявляет — static const FLinearColor DimColor(0.5f, 0.5f, 0.5f);
105 Если (ColumnName == TEXT("Frame"))
107   Возвращает SNew(STextBlock) .Text(FText::AsNumber(Item->FrameNumber)) .Font(FAppStyle::GetFontStyle(bIsFlush ? "BoldFont" : "NormalFont")) .ColorAndOpacity(bIsFlush ? FlushColor : DimColor)
114 Если (ColumnName == TEXT("Source"))
116   Объявляет — FText SourceText;
117   Объявляет — FLinearColor SourceColor;
118   Выбор ветви — switch (Item->Source)
120     Ветка EInputEventSource::Slate
121     Ветка EInputEventSource::SlateMouseCapture
122       Записывает в SourceText значение LOCTEXT("SourceSlate", "Slate")
123       Записывает в SourceColor значение FLinearColor(0.4f, 0.7f, 1.0f)
124       Выходит из ближайшего цикла или switch — break;
125     Ветка EInputEventSource::Player
126       Записывает в SourceText значение LOCTEXT("SourcePlayer", "Player")
127       Записывает в SourceColor значение FLinearColor(0.6f, 0.9f, 0.6f)
128       Выходит из ближайшего цикла или switch — break;
129     Ветка EInputEventSource::PlayerFlush
130       Записывает в SourceText значение LOCTEXT("SourcePlayer", "Player")
131       Записывает в SourceColor значение FlushColor
132       Выходит из ближайшего цикла или switch — break;
134   Возвращает SNew(STextBlock) .Text(SourceText) .Font(FAppStyle::GetFontStyle("NormalFont")) .ColorAndOpacity(SourceColor)
141 Если (ColumnName == TEXT("Event"))
143   Если (bIsFlush)
145     Возвращает SNew(STextBlock) .Text(LOCTEXT("FlushLabel", "--- Input Flushed ---")) .Font(FAppStyle::GetFontStyle("BoldFont")) .ColorAndOpacity(FlushColor)
151   Если (bIsMouseCapture)
153     Объявляет — const bool bCaptured = Item->bReplyHandled;
154     Возвращает SNew(STextBlock) .Text(bCaptured ? LOCTEXT("MouseCaptured", "Mouse Captured") : LOCTEXT("MouseCaptureLost", "Mouse Capture Lost")) .Font(FAppStyle::GetFontStyle("NormalFont")) .ColorAndOpacity(bCaptured ? FLinearColor(0.2f, 0.9f, 0.2f) : FLinearColor(0.9f, 0.6f, 0.2f))
160   Если (Item->Source == EInputEventSource::Slate)
162     Возвращает SNew(STextBlock) .Text(GetSlateEventTypeText(Item->SlateEventType)) .Font(FAppStyle::GetFontStyle("NormalFont"))
168   Если (Item->ActionAsset.IsValid())
170     Возвращает SNew(SHyperlink) .Text(FText::FromString(Item->ActionName)) .OnNavigate(FSimpleDelegate::CreateLambda([WeakAsset = Item->ActionAsset]() { if (UObject* Asset = WeakAsset.Get()) { if (UAssetEditorSubsystem* Sub = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()) { Sub->OpenEditorForAsset(Asset); } } }))
183   Возвращает SNew(STextBlock) .Text(FText::FromString(Item->ActionName)) .Font(FAppStyle::GetFontStyle("NormalFont"))
189 Если (ColumnName == TEXT("Key"))
191   Если (bIsFlush || bIsMouseCapture || Item->Source == EInputEventSource::Player)
193     Возвращает SNew(STextBlock).Text(FText::GetEmpty())
195   Возвращает SNew(STextBlock) .Text(Item->Key.IsValid() ? FText::FromString(Item->Key.ToString()) : FText::GetEmpty()) .Font(FAppStyle::GetFontStyle("NormalFont")) .ColorAndOpacity(FLinearColor(0.7f, 0.7f, 0.7f))
202 Если (ColumnName == TEXT("PC"))
204   Возвращает SNew(STextBlock) .Text(FText::FromString(Item->PlayerControllerName)) .Font(FAppStyle::GetFontStyle("NormalFont")) .ColorAndOpacity(FLinearColor(0.7f, 0.7f, 0.7f))
211 Если (ColumnName == TEXT("Handler"))
213   Если (bIsFlush)
215     Возвращает SNew(STextBlock).Text(FText::GetEmpty())
218   Если (bIsMouseCapture)
220     Возвращает SNew(STextBlock) .Text(Item->HandlerWidgetType.IsEmpty() ? FText::GetEmpty() : FText::FromString(Item->HandlerWidgetType)) .Font(FAppStyle::GetFontStyle("NormalFont")) .ColorAndOpacity(FLinearColor(0.9f, 0.9f, 0.2f))
226   Если (Item->Source == EInputEventSource::Slate)
228     Если (Item->HandlerWidgetType.IsEmpty())
230       Возвращает SNew(STextBlock) .Text(LOCTEXT("NoHandler", "—")) .ColorAndOpacity(FLinearColor(0.4f, 0.4f, 0.4f))
235     Объявляет — FString WidgetLabel = Item->HandlerWidgetType;
236     Если (!Item->UserWidgetName.IsEmpty())
238       Записывает в WidgetLabel значение FString::Printf(TEXT("%s (%s)"), *Item->HandlerWidgetType, *Item->UserWidgetName)
241     Если (Item->UserWidgetBlueprint.IsValid())
243       Объявляет — static const FHyperlinkStyle BlueLinkStyle = []() { FHyperlinkStyle Style = FAppStyle::Get().GetWidgetStyle<FHyperlinkStyle>("Hyperlink"); Style.SetTextStyle(FTextBlockStyle(Style.TextStyle) .SetColorAndOpacity(FSlateColor(FLinearColor(0.2f, 0.6f, 1.0f)))); return Style; }();
250       Объявляет — TWeakObjectPtr<UObject> WeakBP = Item->UserWidgetBlueprint;
251       Возвращает SNew(SHyperlink) .Text(FText::FromString(WidgetLabel)) .Style(&BlueLinkStyle) .OnNavigate(FSimpleDelegate::CreateLambda([WeakBP]() { if (UObject* BP = WeakBP.Get()) { if (UAssetEditorSubsystem* Sub = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()) { Sub->OpenEditorForAsset(BP); } } }))
266     Возвращает SNew(STextBlock) .Text(FText::FromString(WidgetLabel)) .Font(FAppStyle::GetFontStyle("NormalFont")) .ColorAndOpacity(FLinearColor(0.9f, 0.9f, 0.2f))
273   Возвращает SNew(STextBlock) .Text(FText::FromString(Item->InputComponentName)) .Font(FAppStyle::GetFontStyle("NormalFont"))
278 Возвращает SNew(STextBlock).Text(FText::GetEmpty())
```

<a id="sym-309599"></a>

## __anond28da92c0111::SUnifiedInputEventRow::GenerateWidgetForColumn::__anond28da92c0202

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 173 · function

```
__anond28da92c0111::SUnifiedInputEventRow::GenerateWidgetForColumn::__anond28da92c0202()
```

Лямбда AST · строки 173–181

```
172 Захват лямбды — [WeakAsset = Item->ActionAsset]
174 Если (UObject* Asset = WeakAsset.Get())
176   Если (UAssetEditorSubsystem* Sub = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
178     Вызывает Sub->OpenEditorForAsset(Asset)
```

<a id="sym-309600"></a>

## __anond28da92c0111::SUnifiedInputEventRow::GenerateWidgetForColumn::__anond28da92c0302

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 244 · function

```
__anond28da92c0111::SUnifiedInputEventRow::GenerateWidgetForColumn::__anond28da92c0302()
```

Лямбда AST · строки 244–249

```
243 Захват лямбды — []
245 Объявляет — FHyperlinkStyle Style = FAppStyle::Get().GetWidgetStyle<FHyperlinkStyle>("Hyperlink");
246 Вызывает Style.SetTextStyle(FTextBlockStyle(Style.TextStyle) .SetColorAndOpacity(FSlateColor(FLinearColor(0.2f, 0.6f, 1.0f))))
248 Возвращает Style
```

<a id="sym-309601"></a>

## __anond28da92c0111::SUnifiedInputEventRow::GenerateWidgetForColumn::__anond28da92c0402

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 255 · function

```
__anond28da92c0111::SUnifiedInputEventRow::GenerateWidgetForColumn::__anond28da92c0402()
```

Лямбда AST · строки 255–263

```
254 Захват лямбды — [WeakBP]
256 Если (UObject* BP = WeakBP.Get())
258   Если (UAssetEditorSubsystem* Sub = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
260     Вызывает Sub->OpenEditorForAsset(BP)
```

<a id="sym-309602"></a>

## SPlayerInputEventsTab::Construct

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 289 · function

```
void SPlayerInputEventsTab::Construct(const FArguments & InArgs)
```

AST · строки 289–490

```
291 Объявляет — TSharedRef<SHeaderRow> HeaderRow = SNew(SHeaderRow) + SHeaderRow::Column("Frame") .DefaultLabel(LOCTEXT("ColFrame", "Frame")) .ManualWidth(InputEventsTab::FrameColumnWidth) + SHeaderRow::Column("Source") .DefaultLabel(LOCTEXT("ColSource", "Source")) .ManualWidth(InputEventsTab::SourceColumnWidth) + SHeaderRow::Column("Event") .DefaultLabel(LOCTEXT("ColEvent", "Event / Action")) .ManualWidth(InputEventsTab::EventColumnWidth) + SHeaderRow::Column("Key") .DefaultLabel(LOCTEXT("ColKey", "Key")) .ManualWidth(InputEventsTab::KeyColumnWidth) + SHeaderRow::Column("PC") .DefaultLabel(LOCTEXT("ColPC", "Player Controller")) .ManualWidth(InputEventsTab::PCColumnWidth) + SHeaderRow::Column("Handler") .DefaultLabel(LOCTEXT("ColHandler", "Handler / Component")) .ManualWidth(InputEventsTab::HandlerColumnWidth);
316 Объявляет — TSharedRef<SVerticalBox> VBox = SNew(SVerticalBox) // Toolbar + SVerticalBox::Slot() .AutoHeight() .Padding(4.f, 4.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 8.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("ClearBtn", "Clear")) .OnClicked_Lambda([this]() -> FReply { LogItems.Empty(); SelectedItem.Reset(); ListView->ClearSelection(); RebuildDetails(); ListView->RequestListRefresh(); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 8.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("ResumeScrollBtn", "Resume Scroll")) .IsEnabled_Lambda([this]() { return SelectedItem.IsValid(); }) .ToolTipText(LOCTEXT("ResumeScrollTip", "Clear the current selection and resume auto-scrolling to new events")) .OnClicked_Lambda([this]() -> FReply { SelectedItem.Reset(); ListView->ClearSelection(); RebuildDetails(); if (bAutoScroll && !LogItems.IsEmpty()) { ListView->RequestScrollIntoView(LogItems.Last()); } return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 8.f, 0.f) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return bAutoScroll ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { bAutoScroll = (State == ECheckBoxState::Checked); }) [ SNew(STextBlock).Text(LOCTEXT("AutoScrollLabel", "Auto-scroll")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 8.f, 0.f) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return bIgnoreDebuggerWindowEvents ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { bIgnoreDebuggerWindowEvents = (State == ECheckBoxState::Checked); }) [ SNew(STextBlock).Text(LOCTEXT("IgnoreDebuggerLabel", "Ignore events on this window")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return bFilterZeroLegacyInputs ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { bFilterZeroLegacyInputs = (State == ECheckBoxState::Checked); }) [ SNew(STextBlock).Text(LOCTEXT("FilterZeroLegacyLabel", "Filters Legacy Inputs")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8.f, 0.f, 0.f, 0.f) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return bShowSlateMouseFocusEvents ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { bShowSlateMouseFocusEvents = (State == ECheckBoxState::Checked); }) [ SNew(STextBlock).Text(LOCTEXT("FilterMouseFocusLabel", "Show Mouse Focus Events")) ] ] ];
427 Ветка препроцессора — #if !UE_PLAYER_INPUT_INCLUDE_DEBUG
428   Операция — VBox->AddSlot() .AutoHeight() .Padding(8.f, 4.f) [ SNew(STextBlock) .Text(LOCTEXT("PlayerEventsNotAvailable", "Player input events are not available in this configuration. " "(Requires UE_PLAYER_INPUT_INCLUDE_DEBUG=1)")) .ColorAndOpacity(FLinearColor(0.9f, 0.6f, 0.2f)) .AutoWrapText(true) ]
441 Операция — VBox->AddSlot() .FillHeight(1.f) [ SAssignNew(ListView, SListView<TSharedPtr<FUnifiedInputEventRecord>>) .ListItemsSource(&LogItems) .OnGenerateRow(this, &SPlayerInputEventsTab::OnGenerateRow) .HeaderRow(HeaderRow) .SelectionMode(ESelectionMode::Single) .OnSelectionChanged_Lambda([this](TSharedPtr<FUnifiedInputEventRecord> Item, ESelectInfo::Type) { SelectedItem = Item; RebuildDetails(); }) ]
456 Операция — VBox->AddSlot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SBox) .MaxDesiredHeight(200.f) [ SAssignNew(DetailsBox, SBox) ] ] ]
470 Операция — ChildSlot[ VBox ]
472 Вызывает RebuildDetails()
475 Записывает в WeakSelfWidget значение SharedThis(this)
477 Записывает в BeginPIEHandle значение FEditorDelegates::BeginPIE.AddRaw(this, &SPlayerInputEventsTab::OnBeginPIE)
479 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
480   Записывает в SlateInputEventHandle значение FSlateDebugging::InputEvent.AddRaw(this, &SPlayerInputEventsTab::OnSlateInputEvent)
481   Записывает в SlateMouseCaptureHandle значение FSlateDebugging::MouseCaptureEvent.AddRaw(this, &SPlayerInputEventsTab::OnSlateMouseCaptureEvent)
484 Ветка препроцессора — #if UE_PLAYER_INPUT_INCLUDE_DEBUG
485   Записывает в EventExecutedHandle значение UE::Input::FPlayerInputDebugging::OnPlayerInputEventExecuted.AddRaw( this, &SPlayerInputEventsTab::OnPlayerInputEventExecuted)
487   Записывает в FlushedHandle значение UE::Input::FPlayerInputDebugging::OnPlayerInputFlushed.AddRaw( this, &SPlayerInputEventsTab::OnPlayerInputFlushed)
```

<a id="sym-309603"></a>

## SPlayerInputEventsTab::Construct::__anond28da92c0502

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 332 · function

```
FReply SPlayerInputEventsTab::Construct::__anond28da92c0502()
```

Лямбда AST · строки 332–339

```
331 Захват лямбды — [this]
333 Вызывает LogItems.Empty()
334 Вызывает SelectedItem.Reset()
335 Вызывает ListView->ClearSelection()
336 Вызывает RebuildDetails()
337 Вызывает ListView->RequestListRefresh()
338 Возвращает FReply::Handled()
```

<a id="sym-309604"></a>

## SPlayerInputEventsTab::Construct::__anond28da92c0602

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 348 · function

```
SPlayerInputEventsTab::Construct::__anond28da92c0602()
```

Лямбда AST · строки 348–348

```
348 Захват лямбды — [this]
348 Возвращает SelectedItem.IsValid()
```

<a id="sym-309605"></a>

## SPlayerInputEventsTab::Construct::__anond28da92c0702

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 351 · function

```
FReply SPlayerInputEventsTab::Construct::__anond28da92c0702()
```

Лямбда AST · строки 351–360

```
350 Захват лямбды — [this]
352 Вызывает SelectedItem.Reset()
353 Вызывает ListView->ClearSelection()
354 Вызывает RebuildDetails()
355 Если (bAutoScroll && !LogItems.IsEmpty())
357   Вызывает ListView->RequestScrollIntoView(LogItems.Last())
359 Возвращает FReply::Handled()
```

<a id="sym-309606"></a>

## SPlayerInputEventsTab::Construct::__anond28da92c0802

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 369 · function

```
SPlayerInputEventsTab::Construct::__anond28da92c0802()
```

Лямбда AST · строки 369–369

```
369 Захват лямбды — [this]
369 Возвращает bAutoScroll ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-309607"></a>

## SPlayerInputEventsTab::Construct::__anond28da92c0902

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 371 · function

```
SPlayerInputEventsTab::Construct::__anond28da92c0902(ECheckBoxState State)
```

Лямбда AST · строки 371–373

```
370 Захват лямбды — [this]
372 Записывает в bAutoScroll значение (State == ECheckBoxState::Checked)
```

<a id="sym-309608"></a>

## SPlayerInputEventsTab::Construct::__anond28da92c0a02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 385 · function

```
SPlayerInputEventsTab::Construct::__anond28da92c0a02()
```

Лямбда AST · строки 385–385

```
385 Захват лямбды — [this]
385 Возвращает bIgnoreDebuggerWindowEvents ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-309609"></a>

## SPlayerInputEventsTab::Construct::__anond28da92c0b02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 387 · function

```
SPlayerInputEventsTab::Construct::__anond28da92c0b02(ECheckBoxState State)
```

Лямбда AST · строки 387–389

```
386 Захват лямбды — [this]
388 Записывает в bIgnoreDebuggerWindowEvents значение (State == ECheckBoxState::Checked)
```

<a id="sym-309610"></a>

## SPlayerInputEventsTab::Construct::__anond28da92c0c02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 400 · function

```
SPlayerInputEventsTab::Construct::__anond28da92c0c02()
```

Лямбда AST · строки 400–400

```
400 Захват лямбды — [this]
400 Возвращает bFilterZeroLegacyInputs ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-309611"></a>

## SPlayerInputEventsTab::Construct::__anond28da92c0d02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 402 · function

```
SPlayerInputEventsTab::Construct::__anond28da92c0d02(ECheckBoxState State)
```

Лямбда AST · строки 402–404

```
401 Захват лямбды — [this]
403 Записывает в bFilterZeroLegacyInputs значение (State == ECheckBoxState::Checked)
```

<a id="sym-309612"></a>

## SPlayerInputEventsTab::Construct::__anond28da92c0e02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 416 · function

```
SPlayerInputEventsTab::Construct::__anond28da92c0e02()
```

Лямбда AST · строки 416–416

```
416 Захват лямбды — [this]
416 Возвращает bShowSlateMouseFocusEvents ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-309613"></a>

## SPlayerInputEventsTab::Construct::__anond28da92c0f02

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 418 · function

```
SPlayerInputEventsTab::Construct::__anond28da92c0f02(ECheckBoxState State)
```

Лямбда AST · строки 418–420

```
417 Захват лямбды — [this]
419 Записывает в bShowSlateMouseFocusEvents значение (State == ECheckBoxState::Checked)
```

<a id="sym-309614"></a>

## SPlayerInputEventsTab::Construct::__anond28da92c1002

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 450 · function

```
SPlayerInputEventsTab::Construct::__anond28da92c1002(TSharedPtr<FUnifiedInputEventRecord> Item, ESelectInfo::Type)
```

Лямбда AST · строки 450–453

```
449 Захват лямбды — [this]
451 Записывает в SelectedItem значение Item
452 Вызывает RebuildDetails()
```

<a id="sym-309615"></a>

## SPlayerInputEventsTab::~SPlayerInputEventsTab

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 492 · function

```
SPlayerInputEventsTab::~SPlayerInputEventsTab()
```

AST · строки 492–505

```
494 Вызывает FEditorDelegates::BeginPIE.Remove(BeginPIEHandle)
496 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
497   Вызывает FSlateDebugging::InputEvent.Remove(SlateInputEventHandle)
498   Вызывает FSlateDebugging::MouseCaptureEvent.Remove(SlateMouseCaptureHandle)
501 Ветка препроцессора — #if UE_PLAYER_INPUT_INCLUDE_DEBUG
502   Вызывает UE::Input::FPlayerInputDebugging::OnPlayerInputEventExecuted.Remove(EventExecutedHandle)
503   Вызывает UE::Input::FPlayerInputDebugging::OnPlayerInputFlushed.Remove(FlushedHandle)
```

<a id="sym-309616"></a>

## SPlayerInputEventsTab::SetPlayerController

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 507 · function

```
void SPlayerInputEventsTab::SetPlayerController(APlayerController *)
```

AST · строки 507–510

```
508 Пустое тело функции.
```

<a id="sym-309617"></a>

## SPlayerInputEventsTab::OnBeginPIE

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 512 · function

```
void SPlayerInputEventsTab::OnBeginPIE(const bool)
```

AST · строки 512–518

```
514 Вызывает LogItems.Empty()
515 Вызывает SelectedItem.Reset()
516 Вызывает RebuildDetails()
517 Вызывает ListView->RequestListRefresh()
```

<a id="sym-309618"></a>

## SPlayerInputEventsTab::AppendRecord

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 522 · function

```
void SPlayerInputEventsTab::AppendRecord(TSharedPtr<FUnifiedInputEventRecord> Record)
```

AST · строки 522–535

```
524 Если (LogItems.Num() >= MaxLogEntries)
526   Вызывает LogItems.RemoveAt(0, EAllowShrinking::No)
528 Вызывает LogItems.Add(MoveTemp(Record))
529 Вызывает ListView->RequestListRefresh()
531 Если (bAutoScroll && !SelectedItem.IsValid() && !LogItems.IsEmpty())
533   Вызывает ListView->RequestScrollIntoView(LogItems.Last())
```

<a id="sym-309619"></a>

## SPlayerInputEventsTab::OnGenerateRow

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 539 · function

```
TSharedRef<ITableRow> SPlayerInputEventsTab::OnGenerateRow(TSharedPtr<FUnifiedInputEventRecord> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 539–543

```
541 Возвращает SNew(SUnifiedInputEventRow, OwnerTable) .Item(Item)
```

<a id="sym-309620"></a>

## SPlayerInputEventsTab::OnSlateInputEvent

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 549 · function

```
void SPlayerInputEventsTab::OnSlateInputEvent(const FSlateDebuggingInputEventArgs & EventArgs)
```

AST · строки 549–657

```
552 Если (EventArgs.InputEventType == ESlateDebuggingInputEvent::MouseMove)
554   Завершает вызов без значения
558 Если (!bShowSlateMouseFocusEvents && (EventArgs.InputEventType == ESlateDebuggingInputEvent::MouseEnter || EventArgs.InputEventType == ESlateDebuggingInputEvent::MouseLeave))
562   Завершает вызов без значения
566 Если (bIgnoreDebuggerWindowEvents && EventArgs.HandlerWidget.IsValid())
568   Если (TSharedPtr<SWidget> Self = WeakSelfWidget.Pin())
570     Если (FSlateApplication::IsInitialized())
572       Объявляет — TSharedPtr<SWindow> HandlerWindow = FSlateApplication::Get().FindWidgetWindow(EventArgs.HandlerWidget.ToSharedRef());
573       Объявляет — TSharedPtr<SWindow> SelfWindow = FSlateApplication::Get().FindWidgetWindow(Self.ToSharedRef());
574       Если (HandlerWindow.IsValid() && HandlerWindow == SelfWindow)
576         Завершает вызов без значения
582 Объявляет — TSharedPtr<FUnifiedInputEventRecord> Record = MakeShared<FUnifiedInputEventRecord>();
583 Записывает в Record->FrameNumber значение GFrameNumber
584 Записывает в Record->Source значение EInputEventSource::Slate
585 Записывает в Record->SlateEventType значение EventArgs.InputEventType
586 Записывает в Record->bReplyHandled значение EventArgs.Reply.IsEventHandled()
587 Записывает в Record->AdditionalContent значение EventArgs.AdditionalContent
590 Если (const FInputEvent* IE = EventArgs.InputEvent)
592   Выбор ветви — switch (EventArgs.InputEventType)
594     Ветка ESlateDebuggingInputEvent::PreviewKeyDown
595     Ветка ESlateDebuggingInputEvent::KeyDown
596     Ветка ESlateDebuggingInputEvent::KeyUp
598       Объявляет — const FKeyEvent* KE = static_cast<const FKeyEvent*>(IE);
599       Записывает в Record->Key значение KE->GetKey()
600       Записывает в Record->RawValue значение (EventArgs.InputEventType == ESlateDebuggingInputEvent::KeyUp) ? 0.f : 1.f
602       Выходит из ближайшего цикла или switch — break;
604     Ветка ESlateDebuggingInputEvent::AnalogInput
606       Объявляет — const FAnalogInputEvent* AE = static_cast<const FAnalogInputEvent*>(IE);
607       Записывает в Record->Key значение AE->GetKey()
608       Записывает в Record->RawValue значение AE->GetAnalogValue()
610       Выходит из ближайшего цикла или switch — break;
612     Ветка ESlateDebuggingInputEvent::PreviewMouseButtonDown
613     Ветка ESlateDebuggingInputEvent::MouseButtonDown
614     Ветка ESlateDebuggingInputEvent::MouseButtonUp
615     Ветка ESlateDebuggingInputEvent::MouseButtonDoubleClick
617       Объявляет — const FPointerEvent* PE = static_cast<const FPointerEvent*>(IE);
618       Записывает в Record->Key значение PE->GetEffectingButton()
619       Записывает в Record->RawValue значение (EventArgs.InputEventType == ESlateDebuggingInputEvent::MouseButtonUp) ? 0.f : 1.f
621       Выходит из ближайшего цикла или switch — break;
623     Ветка ESlateDebuggingInputEvent::MouseWheel
625       Объявляет — const FPointerEvent* PE = static_cast<const FPointerEvent*>(IE);
626       Записывает в Record->RawValue значение PE->GetWheelDelta()
628       Выходит из ближайшего цикла или switch — break;
630     Ветка default
631       Выходит из ближайшего цикла или switch — break;
636 Если (EventArgs.HandlerWidget.IsValid())
638   Записывает в Record->HandlerWidgetType значение EventArgs.HandlerWidget->GetType().ToString()
640   Объявляет — TSharedPtr<SWidget> Current = EventArgs.HandlerWidget;
641   Цикл с условием — while (Current.IsValid())
643     Если (Current->GetType() == TEXT("SObjectWidget"))
645       Если (UUserWidget* UW = static_cast<SObjectWidget*>(Current.Get())->GetWidgetObject())
647         Записывает в Record->UserWidgetName значение UW->GetClass()->GetName()
648         Записывает в Record->UserWidgetBlueprint значение UW->GetClass()->ClassGeneratedBy
650       Выходит из ближайшего цикла или switch — break;
652     Записывает в Current значение Current->GetParentWidget()
656 Вызывает AppendRecord(MoveTemp(Record))
```

<a id="sym-309621"></a>

## SPlayerInputEventsTab::OnSlateMouseCaptureEvent

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 659 · function

```
void SPlayerInputEventsTab::OnSlateMouseCaptureEvent(const FSlateDebuggingMouseCaptureEventArgs & EventArgs)
```

AST · строки 659–690

```
662 Если (bIgnoreDebuggerWindowEvents && EventArgs.CaptureWidget.IsValid())
664   Если (TSharedPtr<SWidget> Self = WeakSelfWidget.Pin())
666     Если (FSlateApplication::IsInitialized())
668       Объявляет — TSharedPtr<SWindow> CaptureWindow = FSlateApplication::Get().FindWidgetWindow( ConstCastSharedRef<SWidget>(EventArgs.CaptureWidget.ToSharedRef()));
670       Объявляет — TSharedPtr<SWindow> SelfWindow = FSlateApplication::Get().FindWidgetWindow(Self.ToSharedRef());
671       Если (CaptureWindow.IsValid() && CaptureWindow == SelfWindow)
673         Завершает вызов без значения
679 Объявляет — TSharedPtr<FUnifiedInputEventRecord> Record = MakeShared<FUnifiedInputEventRecord>();
680 Записывает в Record->FrameNumber значение GFrameNumber
681 Записывает в Record->Source значение EInputEventSource::SlateMouseCapture
682 Записывает в Record->bReplyHandled значение EventArgs.Captured
684 Если (EventArgs.CaptureWidget.IsValid())
686   Записывает в Record->HandlerWidgetType значение EventArgs.CaptureWidget->GetType().ToString()
689 Вызывает AppendRecord(MoveTemp(Record))
```

<a id="sym-309622"></a>

## SPlayerInputEventsTab::OnPlayerInputEventExecuted

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 698 · function

```
void SPlayerInputEventsTab::OnPlayerInputEventExecuted(const UPlayerInput * PlayerInput,const UE::Input::FPlayerInputDebuggingArgs & Args)
```

AST · строки 698–761

```
701 Объявляет — UInputAction* Action = FindObject<UInputAction>(nullptr, *Args.ActionName);
705 Если (bFilterZeroLegacyInputs && !Action && Args.InputValue.IsNearlyZero())
707   Завершает вызов без значения
710 Объявляет — TSharedPtr<FUnifiedInputEventRecord> Record = MakeShared<FUnifiedInputEventRecord>();
711 Записывает в Record->FrameNumber значение GFrameNumber
712 Записывает в Record->Source значение EInputEventSource::Player
713 Записывает в Record->InputValue значение Args.InputValue
716 Если (const APlayerController* OwningPC = PlayerInput->GetTypedOuter<APlayerController>())
718   Записывает в Record->PlayerControllerName значение OwningPC->GetName()
721 Если (Action)
723   Записывает в Record->ActionAsset значение Action
724   Записывает в Record->ActionName значение Action->GetName()
726 Иначе
728   Записывает в Record->ActionName значение Args.ActionName
731 Если (const UInputComponent* IC = Args.InputComponent.Get())
733   Записывает в Record->InputComponentName значение IC->GetName()
734   Записывает в Record->InputComponentPriority значение IC->Priority
735   Если (const AActor* Owner = IC->GetOwner())
737     Записывает в Record->OwnerName значение Owner->GetActorNameOrLabel()
738     Записывает в Record->OwnerBlueprint значение Owner->GetClass()->ClassGeneratedBy
740   Иначе
740     Если (const UObject* Outer = IC->GetOuter())
742       Записывает в Record->OwnerName значение Outer->GetName()
743       Записывает в Record->OwnerBlueprint значение Outer->GetClass()->ClassGeneratedBy
747 Если (const UObject* Listener = Args.ListeningObject.Get())
749   Если (const AActor* ListenerActor = Cast<AActor>(Listener))
751     Записывает в Record->ListeningObjectName значение ListenerActor->GetActorNameOrLabel()
753   Иначе
755     Записывает в Record->ListeningObjectName значение Listener->GetName()
757   Записывает в Record->ListeningObjectBlueprint значение Listener->GetClass()->ClassGeneratedBy
760 Вызывает AppendRecord(MoveTemp(Record))
```

<a id="sym-309623"></a>

## SPlayerInputEventsTab::OnPlayerInputFlushed

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 763 · function

```
void SPlayerInputEventsTab::OnPlayerInputFlushed(const UPlayerInput * PlayerInput)
```

AST · строки 763–778

```
765 Объявляет — TSharedPtr<FUnifiedInputEventRecord> Record = MakeShared<FUnifiedInputEventRecord>();
766 Записывает в Record->FrameNumber значение GFrameNumber
767 Записывает в Record->Source значение EInputEventSource::PlayerFlush
769 Если (const APlayerController* OwningPC = PlayerInput->GetTypedOuter<APlayerController>())
771   Записывает в Record->PlayerControllerName значение OwningPC->GetName()
775 Записывает в Record->ScriptCallstack значение FFrame::GetScriptCallstack(/*bReturnEmpty*/ true)
777 Вызывает AppendRecord(MoveTemp(Record))
```

<a id="sym-309624"></a>

## SPlayerInputEventsTab::RebuildDetails

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 784 · function

```
void SPlayerInputEventsTab::RebuildDetails()
```

AST · строки 784–960

```
786 Если (!SelectedItem.IsValid())
788   Вызывает DetailsBox->SetContent( SNew(SBox).Padding(FMargin(8.f)) [ SNew(STextBlock) .Text(LOCTEXT("NoSelection", "Select a row to view details.")) .ColorAndOpacity(FLinearColor(0.5f, 0.5f, 0.5f)) ] )
796   Завершает вызов без значения
799 Если (SelectedItem->Source == EInputEventSource::PlayerFlush)
801   Объявляет — TSharedRef<SVerticalBox> FlushBox = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(8.f, 8.f, 8.f, 4.f)) [ SNew(STextBlock) .Text(FText::Format( LOCTEXT("FlushDetails", "Input Flush — Frame {0}  ({1})"), FText::AsNumber(SelectedItem->FrameNumber), FText::FromString(SelectedItem->PlayerControllerName))) .ColorAndOpacity(FLinearColor(0.9f, 0.2f, 0.2f)) ];
814   Если (!SelectedItem->ScriptCallstack.IsEmpty())
816     Операция — FlushBox->AddSlot() .AutoHeight() .Padding(FMargin(8.f, 4.f, 8.f, 2.f)) [ SNew(STextBlock) .Text(LOCTEXT("FlushScriptCallstackLabel", "Script Callstack:")) .ColorAndOpacity(FLinearColor(0.6f, 0.6f, 0.6f)) ]
825     Операция — FlushBox->AddSlot() .FillHeight(1.f) .Padding(FMargin(8.f, 0.f, 8.f, 8.f)) [ SNew(SMultiLineEditableTextBox) .IsReadOnly(true) .AllowMultiLine(true) .AlwaysShowScrollbars(true) .Text(FText::FromString(SelectedItem->ScriptCallstack)) ]
836   Иначе
838     Операция — FlushBox->AddSlot() .AutoHeight() .Padding(FMargin(8.f, 4.f, 8.f, 8.f)) [ SNew(STextBlock) .Text(LOCTEXT("FlushNoScriptCallstack", "(Flush was not invoked from script.)")) .ColorAndOpacity(FLinearColor(0.5f, 0.5f, 0.5f)) ]
848   Вызывает DetailsBox->SetContent(FlushBox)
849   Завершает вызов без значения
852 Объявляет — TSharedPtr<FUnifiedInputEventRecord> Item = SelectedItem;
855 Объявляет — auto MakeObjectWidget = [](const FString& Name, TWeakObjectPtr<UObject> Blueprint) -> TSharedRef<SWidget> { if (Blueprint.IsValid()) { return SNew(SHyperlink) .Text(FText::FromString(Name)) .OnNavigate(FSimpleDelegate::CreateLambda([Blueprint]() { if (UObject* BP = Blueprint.Get()) { if (UAssetEditorSubsystem* Sub = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()) { Sub->OpenEditorForAsset(BP); } } })); } return SNew(STextBlock).Text(FText::FromString(Name)); };
875 Объявляет — auto MakeRow = [](const FText& Label, TSharedRef<SWidget> Value) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Label) .ColorAndOpacity(FLinearColor(0.6f, 0.6f, 0.6f)) .MinDesiredWidth(170.f) ] + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ Value ]; };
891 Объявляет — TSharedRef<SScrollBox> ScrollBox = SNew(SScrollBox);
892 Объявляет — auto AddRow = [&](const FText& Label, TSharedRef<SWidget> Value) { ScrollBox->AddSlot().Padding(FMargin(8.f, 3.f))[ MakeRow(Label, Value) ]; };
897 Вызывает AddRow(LOCTEXT("DetailFrame", "Frame:"), SNew(STextBlock).Text(FText::AsNumber(Item->FrameNumber)))
900 Если (Item->Source == EInputEventSource::Slate)
902   Вызывает AddRow(LOCTEXT("DetailSource", "Source:"), SNew(STextBlock).Text(LOCTEXT("SourceSlate", "Slate")) .ColorAndOpacity(FLinearColor(0.4f, 0.7f, 1.0f)))
905   Вызывает AddRow(LOCTEXT("DetailEventType", "Event Type:"), SNew(STextBlock).Text(GetSlateEventTypeText(Item->SlateEventType)))
907   Вызывает AddRow(LOCTEXT("DetailKey", "Key:"), SNew(STextBlock).Text(Item->Key.IsValid() ? FText::FromString(Item->Key.ToString()) : FText::GetEmpty()))
909   Вызывает AddRow(LOCTEXT("DetailValue", "Value:"), SNew(STextBlock).Text(FText::FromString(FString::SanitizeFloat(Item->RawValue))))
911   Вызывает AddRow(LOCTEXT("DetailHandler", "Handler Widget:"), MakeObjectWidget(Item->UserWidgetName.IsEmpty() ? Item->HandlerWidgetType : FString::Printf(TEXT("%s (%s)"), *Item->HandlerWidgetType, *Item->UserWidgetName), Item->UserWidgetBlueprint))
916   Вызывает AddRow(LOCTEXT("DetailReply", "Reply Handled:"), SNew(STextBlock).Text(Item->bReplyHandled ? LOCTEXT("Yes","Yes") : LOCTEXT("No","No")) .ColorAndOpacity(Item->bReplyHandled ? FLinearColor(0.2f,0.9f,0.2f) : FLinearColor(0.5f,0.5f,0.5f)))
919   Если (!Item->AdditionalContent.IsEmpty())
921     Вызывает AddRow(LOCTEXT("DetailAdditional", "Additional:"), SNew(STextBlock).Text(FText::FromString(Item->AdditionalContent)))
925 Иначе
925   Если (Item->Source == EInputEventSource::SlateMouseCapture)
927     Объявляет — const bool bCaptured = Item->bReplyHandled;
928     Вызывает AddRow(LOCTEXT("DetailSource", "Source:"), SNew(STextBlock).Text(LOCTEXT("SourceSlate", "Slate")) .ColorAndOpacity(FLinearColor(0.4f, 0.7f, 1.0f)))
931     Вызывает AddRow(LOCTEXT("DetailMouseCapEvent", "Event:"), SNew(STextBlock) .Text(bCaptured ? LOCTEXT("MouseCaptured", "Mouse Captured") : LOCTEXT("MouseCaptureLost", "Mouse Capture Lost")) .ColorAndOpacity(bCaptured ? FLinearColor(0.2f, 0.9f, 0.2f) : FLinearColor(0.9f, 0.6f, 0.2f)))
935     Вызывает AddRow(LOCTEXT("DetailCapWidget", "Capturing Widget:"), SNew(STextBlock).Text(FText::FromString(Item->HandlerWidgetType)))
938   Иначе
940     Вызывает AddRow(LOCTEXT("DetailSource", "Source:"), SNew(STextBlock).Text(LOCTEXT("SourcePlayer", "Player")) .ColorAndOpacity(FLinearColor(0.6f, 0.9f, 0.6f)))
943     Вызывает AddRow(LOCTEXT("DetailPC", "Player Controller:"), SNew(STextBlock).Text(FText::FromString(Item->PlayerControllerName)))
945     Вызывает AddRow(LOCTEXT("DetailComponent", "Input Component:"), SNew(STextBlock).Text(FText::FromString(Item->InputComponentName)))
947     Вызывает AddRow(LOCTEXT("DetailPriority", "Priority:"), SNew(STextBlock).Text(FText::AsNumber(Item->InputComponentPriority)))
949     Вызывает AddRow(LOCTEXT("DetailOwner", "Owner:"), MakeObjectWidget(Item->OwnerName, Item->OwnerBlueprint))
951     Вызывает AddRow(LOCTEXT("DetailListener", "Listening Object:"), MakeObjectWidget(Item->ListeningObjectName, Item->ListeningObjectBlueprint))
953     Вызывает AddRow(LOCTEXT("DetailAction", "Action:"), MakeObjectWidget(Item->ActionName, Item->ActionAsset))
955     Вызывает AddRow(LOCTEXT("DetailValue", "Value:"), SNew(STextBlock).Text(FText::FromString(FormatInputValue(Item->InputValue))))
959 Вызывает DetailsBox->SetContent(ScrollBox)
```

<a id="sym-309625"></a>

## SPlayerInputEventsTab::RebuildDetails::__anond28da92c1102

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 856 · function

```
TSharedRef<SWidget> SPlayerInputEventsTab::RebuildDetails::__anond28da92c1102(const FString& Name, TWeakObjectPtr<UObject> Blueprint)
```

Лямбда AST · строки 856–873

```
855 Захват лямбды — []
857 Если (Blueprint.IsValid())
859   Возвращает SNew(SHyperlink) .Text(FText::FromString(Name)) .OnNavigate(FSimpleDelegate::CreateLambda([Blueprint]() { if (UObject* BP = Blueprint.Get()) { if (UAssetEditorSubsystem* Sub = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()) { Sub->OpenEditorForAsset(BP); } } }))
872 Возвращает SNew(STextBlock).Text(FText::FromString(Name))
```

<a id="sym-309626"></a>

## SPlayerInputEventsTab::RebuildDetails::__anond28da92c1102::__anond28da92c1202

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 862 · function

```
SPlayerInputEventsTab::RebuildDetails::__anond28da92c1102::__anond28da92c1202()
```

Лямбда AST · строки 862–870

```
861 Захват лямбды — [Blueprint]
863 Если (UObject* BP = Blueprint.Get())
865   Если (UAssetEditorSubsystem* Sub = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
867     Вызывает Sub->OpenEditorForAsset(BP)
```

<a id="sym-309627"></a>

## SPlayerInputEventsTab::RebuildDetails::__anond28da92c1302

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 876 · function

```
TSharedRef<SWidget> SPlayerInputEventsTab::RebuildDetails::__anond28da92c1302(const FText& Label, TSharedRef<SWidget> Value)
```

Лямбда AST · строки 876–889

```
875 Захват лямбды — []
877 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Label) .ColorAndOpacity(FLinearColor(0.6f, 0.6f, 0.6f)) .MinDesiredWidth(170.f) ] + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ Value ]
```

<a id="sym-309628"></a>

## SPlayerInputEventsTab::RebuildDetails::__anond28da92c1402

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.cpp, строка 893 · function

```
SPlayerInputEventsTab::RebuildDetails::__anond28da92c1402(const FText& Label, TSharedRef<SWidget> Value)
```

Лямбда AST · строки 893–895

```
892 Захват лямбды — [&]
894 Операция — ScrollBox->AddSlot().Padding(FMargin(8.f, 3.f))[ MakeRow(Label, Value) ]
```

<a id="sym-309629"></a>

## SPlayerInputEventsTab::SLATE_BEGIN_ARGS

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.h, строка 62 · function

```
SPlayerInputEventsTab::SLATE_BEGIN_ARGS(SPlayerInputEventsTab)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-309630"></a>

## SPlayerInputEventsTab::SLATE_END_ARGS

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.h, строка 63 · prototype

```
SPlayerInputEventsTab::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-309631"></a>

## SPlayerInputEventsTab::~SPlayerInputEventsTab

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.h, строка 66 · prototype

```
SPlayerInputEventsTab::~SPlayerInputEventsTab()
```

[Разбор связанной реализации](symbols-0310.md#sym-309615)

<a id="sym-309632"></a>

## SPlayerInputEventsTab::SetPlayerController

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.h, строка 68 · prototype

```
void SPlayerInputEventsTab::SetPlayerController(APlayerController * PC)
```

[Разбор связанной реализации](symbols-0310.md#sym-309616)

<a id="sym-309633"></a>

## SPlayerInputEventsTab::OnGenerateRow

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.h, строка 71 · prototype

```
TSharedRef<ITableRow> SPlayerInputEventsTab::OnGenerateRow(TSharedPtr<FUnifiedInputEventRecord> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0310.md#sym-309619)

<a id="sym-309634"></a>

## SPlayerInputEventsTab::AppendRecord

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.h, строка 72 · prototype

```
void SPlayerInputEventsTab::AppendRecord(TSharedPtr<FUnifiedInputEventRecord> Record)
```

[Разбор связанной реализации](symbols-0310.md#sym-309618)

<a id="sym-309635"></a>

## SPlayerInputEventsTab::RebuildDetails

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.h, строка 73 · prototype

```
void SPlayerInputEventsTab::RebuildDetails()
```

[Разбор связанной реализации](symbols-0310.md#sym-309624)

<a id="sym-309636"></a>

## SPlayerInputEventsTab::OnBeginPIE

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.h, строка 74 · prototype

```
void SPlayerInputEventsTab::OnBeginPIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0310.md#sym-309617)

<a id="sym-309637"></a>

## SPlayerInputEventsTab::OnSlateInputEvent

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.h, строка 77 · prototype

```
void SPlayerInputEventsTab::OnSlateInputEvent(const FSlateDebuggingInputEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-0310.md#sym-309620)

<a id="sym-309638"></a>

## SPlayerInputEventsTab::OnSlateMouseCaptureEvent

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.h, строка 78 · prototype

```
void SPlayerInputEventsTab::OnSlateMouseCaptureEvent(const FSlateDebuggingMouseCaptureEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-0310.md#sym-309621)

<a id="sym-309639"></a>

## SPlayerInputEventsTab::OnPlayerInputEventExecuted

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.h, строка 84 · prototype

```
void SPlayerInputEventsTab::OnPlayerInputEventExecuted(const UPlayerInput * PlayerInput,const UE::Input::FPlayerInputDebuggingArgs & Args)
```

[Разбор связанной реализации](symbols-0310.md#sym-309622)

<a id="sym-309640"></a>

## SPlayerInputEventsTab::OnPlayerInputFlushed

Plugins/Experimental/PlayerInputDebugger/Source/PlayerInputDebugger/Private/SPlayerInputEventsTab.h, строка 85 · prototype

```
void SPlayerInputEventsTab::OnPlayerInputFlushed(const UPlayerInput * PlayerInput)
```

[Разбор связанной реализации](symbols-0310.md#sym-309623)

<a id="sym-309641"></a>

## FPluginAuditModule::StartupModule

Plugins/Experimental/PluginAudit/Source/Private/PluginAuditModule.cpp, строка 15 · prototype

```
void FPluginAuditModule::StartupModule()
```

[Разбор связанной реализации](symbols-0310.md#sym-309645)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-309642"></a>

## FPluginAuditModule::ShutdownModule

Plugins/Experimental/PluginAudit/Source/Private/PluginAuditModule.cpp, строка 16 · prototype

```
void FPluginAuditModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0310.md#sym-309646)

<a id="sym-309643"></a>

## FPluginAuditModule::SpawnPluginAuditTab

Plugins/Experimental/PluginAudit/Source/Private/PluginAuditModule.cpp, строка 22 · prototype

```
TSharedRef<SDockTab> FPluginAuditModule::SpawnPluginAuditTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0310.md#sym-309647)

<a id="sym-309644"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/PluginAudit/Source/Private/PluginAuditModule.cpp, строка 29 · prototype

```
IMPLEMENT_MODULE(FPluginAuditModule,PluginAudit)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-309645"></a>

## FPluginAuditModule::StartupModule

Plugins/Experimental/PluginAudit/Source/Private/PluginAuditModule.cpp, строка 32 · function

```
void FPluginAuditModule::StartupModule()
```

AST · строки 32–40

```
34 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(PluginAuditTabName, FOnSpawnTab::CreateRaw(this, &FPluginAuditModule::SpawnPluginAuditTab)) .SetDisplayName(LOCTEXT("PluginAuditTitle", "Plugin Audit")) .SetTooltipText(LOCTEXT("PluginAuditTooltip", "Open Plugin Audit window, allows viewing detailed information about plugin references.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsAuditCategory()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Audit"))
39 Вызывает FGlobalTabmanager::Get()->RegisterDefaultTabWindowSize(PluginAuditTabName, FVector2D(1080, 600))
```

<a id="sym-309646"></a>

## FPluginAuditModule::ShutdownModule

Plugins/Experimental/PluginAudit/Source/Private/PluginAuditModule.cpp, строка 42 · function

```
void FPluginAuditModule::ShutdownModule()
```

AST · строки 42–45

```
44 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(PluginAuditTabName)
```

<a id="sym-309647"></a>

## FPluginAuditModule::SpawnPluginAuditTab

Plugins/Experimental/PluginAudit/Source/Private/PluginAuditModule.cpp, строка 47 · function

```
TSharedRef<SDockTab> FPluginAuditModule::SpawnPluginAuditTab(const FSpawnTabArgs & Args)
```

AST · строки 47–54

```
49 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(SPluginAuditBrowser) ]
```

<a id="sym-309648"></a>

## SPluginAuditBrowser::Construct

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 39 · function

```
void SPluginAuditBrowser::Construct(const FArguments & InArgs)
```

AST · строки 39–149

```
41 Вызывает BuildPluginList()
42 Вызывает CreateLogListing()
45 Записывает в PluginTextFilter значение MakeShareable(new FCookedPluginTextFilter(FCookedPluginTextFilter::FItemToStringArray::CreateLambda([](const IPlugin* Plugin, TArray<FString>& OutStringArray) { OutStringArray.Add(Plugin->GetFriendlyName()); }) ))
51 Вызывает PluginTextFilter->OnChanged().AddSP(this, &SPluginAuditBrowser::OnPluginTextFilterChanged)
53 Вызывает RebuildAndFilterPluginList()
55 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
57 Вызывает RefreshToolBar()
59 Записывает в PluginListView значение SNew(SListView< TSharedRef<FCookedPlugin> >) .ListItemsSource(&FilteredCookedPlugins) .OnGenerateRow(this, &SPluginAuditBrowser::MakeCookedPluginRow) .OnContextMenuOpening(this, &SPluginAuditBrowser::OnContextMenuOpening) .OnMouseButtonDoubleClick(this, &SPluginAuditBrowser::OnListViewDoubleClick)
66 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Panel")) [ UToolMenus::Get()->GenerateWidget("PluginAudit.MainToolBar", FToolMenuContext()) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SSplitter) .Orientation(Orient_Horizontal) + SSplitter::Slot() .Value(0.30f) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 4.0f, 0.0f, 6.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .ToolTipText(LOCTEXT("ToggleAll", "Toggle disabled for all visible plugins")) .IsChecked(this, &SPluginAuditBrowser::GetGlobalDisabledState) .OnCheckStateChanged(this, &SPluginAuditBrowser::OnGlobalDisabledStateChanged) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(SearchBoxPtr, SSearchBox) .OnTextChanged(this, &SPluginAuditBrowser::SearchBox_OnPluginSearchTextChanged) ] ] + SVerticalBox::Slot() [ PluginListView.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // Asset count + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) .Padding(8, 5) [ SNew(STextBlock) .Text(this, &SPluginAuditBrowser::GetPluginCountText) ] ] ] ] + SSplitter::Slot() .Value(0.90f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ MessageLogModule.CreateLogListingWidget(LogListing.ToSharedRef()) ] ] ] ]
```

<a id="sym-309649"></a>

## SPluginAuditBrowser::Construct::__anon7a57fda00102

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 46 · function

```
SPluginAuditBrowser::Construct::__anon7a57fda00102(const IPlugin* Plugin, TArray<FString>& OutStringArray)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — []
47 Вызывает OutStringArray.Add(Plugin->GetFriendlyName())
```

<a id="sym-309650"></a>

## SPluginAuditBrowser::BuildPluginList

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 151 · function

```
void SPluginAuditBrowser::BuildPluginList()
```

AST · строки 151–180

```
153 Объявляет — const UGameFeaturesSubsystem& GameFeaturesSubsystem = UGameFeaturesSubsystem::Get();
154 Объявляет — const UGameFeaturesProjectPolicies& Policy = UGameFeaturesSubsystem::Get().GetPolicy();
156 Объявляет — TArray<TSharedRef<IPlugin>> AllPlugins = IPluginManager::Get().GetDiscoveredPlugins();
158 Вызывает IncludedGameFeaturePlugins.Reset()
159 Вызывает ExcludedGameFeaturePlugins.Reset()
160 Перебор — for (const TSharedRef<IPlugin>& Plugin : AllPlugins)
162   Объявляет — FGameFeaturePluginDetails PluginDetails;
163   Если (GameFeaturesSubsystem.GetBuiltInGameFeaturePluginDetails(Plugin, PluginDetails))
165     Если (Policy.WillPluginBeCooked(Plugin->GetDescriptorFileName(), PluginDetails))
168       Вызывает IncludedGameFeaturePlugins.Add(Plugin)
169       Переходит к следующей итерации — continue;
172     Вызывает ExcludedGameFeaturePlugins.Add(Plugin)
176 Перебор — for (const TSharedRef<IPlugin>& Plugin : IncludedGameFeaturePlugins)
178   Вызывает CookedPlugins.Add(MakeShared<FCookedPlugin>(Plugin))
```

<a id="sym-309651"></a>

## SPluginAuditBrowser::RebuildAndFilterPluginList

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 182 · function

```
void SPluginAuditBrowser::RebuildAndFilterPluginList()
```

AST · строки 182–198

```
184 Вызывает FilteredCookedPlugins.Empty()
186 Перебор — for (const auto& CookedPlugin : CookedPlugins)
188   Если (PluginTextFilter->PassesFilter(&CookedPlugin->Plugin.Get()))
190     Вызывает FilteredCookedPlugins.Add(CookedPlugin)
194 Вызывает FilteredCookedPlugins.Sort([](const TSharedRef<FCookedPlugin>& A, const TSharedRef<FCookedPlugin>& B) { return A->Plugin->GetName() < B->Plugin->GetName(); })
```

<a id="sym-309652"></a>

## SPluginAuditBrowser::RebuildAndFilterPluginList::__anon7a57fda00202

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 195 · function

```
SPluginAuditBrowser::RebuildAndFilterPluginList::__anon7a57fda00202(const TSharedRef<FCookedPlugin>& A, const TSharedRef<FCookedPlugin>& B)
```

Лямбда AST · строки 195–197

```
194 Захват лямбды — []
196 Возвращает A->Plugin->GetName() < B->Plugin->GetName()
```

<a id="sym-309653"></a>

## SPluginAuditBrowser::RefreshToolBar

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 200 · function

```
void SPluginAuditBrowser::RefreshToolBar()
```

AST · строки 200–218

```
202 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
203 Объявляет — UToolMenu* MainToolBar = UToolMenus::Get()->RegisterMenu("PluginAudit.MainToolBar", NAME_None, EMultiBoxType::SlimHorizontalToolBar);
204 Записывает в MainToolBar->StyleName значение "AssetEditorToolbar"
206 Объявляет — FToolMenuSection& PlaySection = MainToolBar->AddSection("Actions");
208 Объявляет — FToolMenuEntry SaveEntry = FToolMenuEntry::InitToolBarButton( "Refresh", FUIAction(FExecuteAction::CreateSP(this, &SPluginAuditBrowser::RefreshViolations)), LOCTEXT("SaveDirtyPackages", "Refresh"), LOCTEXT("SaveDirtyPackagesTooltip", "Refreshes the audit results based on the enabled plugins."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Refresh") );
216 Вызывает PlaySection.AddEntry(SaveEntry)
```

<a id="sym-309654"></a>

## SPluginAuditBrowser::OnPluginTextFilterChanged

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 220 · function

```
void SPluginAuditBrowser::OnPluginTextFilterChanged()
```

AST · строки 220–225

```
222 Вызывает RebuildAndFilterPluginList()
224 Вызывает PluginListView->RequestListRefresh()
```

<a id="sym-309655"></a>

## SPluginAuditBrowser::SearchBox_OnPluginSearchTextChanged

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 227 · function

```
void SPluginAuditBrowser::SearchBox_OnPluginSearchTextChanged(const FText & NewText)
```

AST · строки 227–231

```
229 Вызывает PluginTextFilter->SetRawFilterText(NewText)
230 Вызывает SearchBoxPtr->SetError(PluginTextFilter->GetFilterErrorText())
```

<a id="sym-309656"></a>

## SPluginAuditBrowser::OnGlobalDisabledStateChanged

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 233 · function

```
void SPluginAuditBrowser::OnGlobalDisabledStateChanged(ECheckBoxState State)
```

AST · строки 233–241

```
235 Записывает в bGlobalDisabledState значение (State == ECheckBoxState::Checked) ? false : true
237 Перебор — for (auto& Item : FilteredCookedPlugins)
239   Записывает в Item->bSimulateDisabled значение bGlobalDisabledState
```

<a id="sym-309657"></a>

## SPluginAuditBrowser::GetGlobalDisabledState

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 243 · function

```
ECheckBoxState SPluginAuditBrowser::GetGlobalDisabledState() const
```

AST · строки 243–257

```
245 Объявляет — bool bStateMismatch = false;
246 Перебор — for (const auto& Item : FilteredCookedPlugins)
248   Если (Item->bSimulateDisabled != bGlobalDisabledState)
250     Записывает в bStateMismatch значение true
251     Выходит из ближайшего цикла или switch — break;
255 Возвращает bStateMismatch ? ECheckBoxState::Undetermined : bGlobalDisabledState ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-309658"></a>

## SPluginAuditBrowser::GetPluginCountText

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 259 · function

```
FText SPluginAuditBrowser::GetPluginCountText() const
```

AST · строки 259–275

```
261 Объявляет — const int32 NumPlugins = CookedPlugins.Num();
262 Объявляет — const int32 NumPluginsDisabled = CookedPlugins.FilterByPredicate([](const auto& Item) { return Item->bSimulateDisabled; }).Num();
264 Объявляет — FText PluginCount = FText::GetEmpty();
265 Если (NumPlugins == 1)
267   Записывает в PluginCount значение FText::Format(LOCTEXT("PluginCountLabelSingularPlusDisabled", "1 plugin ({0} disabled)"), FText::AsNumber(NumPluginsDisabled))
269 Иначе
271   Записывает в PluginCount значение FText::Format(LOCTEXT("PluginCountLabelPluralPlusDisabled", "{0} plugins ({1} disabled)"), FText::AsNumber(CookedPlugins.Num()), FText::AsNumber(NumPluginsDisabled))
274 Возвращает PluginCount
```

<a id="sym-309659"></a>

## SPluginAuditBrowser::GetPluginCountText::__anon7a57fda00302

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 262 · function

```
SPluginAuditBrowser::GetPluginCountText::__anon7a57fda00302(const auto& Item)
```

Лямбда AST · строки 262–262

```
262 Захват лямбды — []
262 Возвращает Item->bSimulateDisabled
```

<a id="sym-309660"></a>

## SPluginAuditBrowser::MakeCookedPluginRow

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 277 · function

```
TSharedRef<ITableRow> SPluginAuditBrowser::MakeCookedPluginRow(TSharedRef<SPluginAuditBrowser::FCookedPlugin> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 277–305

```
279 Возвращает SNew(STableRow< TSharedRef<FCookedPlugin> >, OwnerTable) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked_Lambda([InItem]() -> ECheckBoxState { return InItem->bSimulateDisabled ? ECheckBoxState::Unchecked : ECheckBoxState::Checked; }) .OnCheckStateChanged_Lambda([InItem](ECheckBoxState State) { InItem->bSimulateDisabled = (State != ECheckBoxState::Checked); }) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(InItem->Plugin->GetFriendlyName())) ] ]
```

<a id="sym-309661"></a>

## SPluginAuditBrowser::MakeCookedPluginRow::__anon7a57fda00402

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 288 · function

```
ECheckBoxState SPluginAuditBrowser::MakeCookedPluginRow::__anon7a57fda00402()
```

Лямбда AST · строки 288–290

```
287 Захват лямбды — [InItem]
289 Возвращает InItem->bSimulateDisabled ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-309662"></a>

## SPluginAuditBrowser::MakeCookedPluginRow::__anon7a57fda00502

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 292 · function

```
SPluginAuditBrowser::MakeCookedPluginRow::__anon7a57fda00502(ECheckBoxState State)
```

Лямбда AST · строки 292–294

```
291 Захват лямбды — [InItem]
293 Записывает в InItem->bSimulateDisabled значение (State != ECheckBoxState::Checked)
```

<a id="sym-309663"></a>

## SPluginAuditBrowser::OnContextMenuOpening

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 307 · function

```
TSharedPtr<SWidget> SPluginAuditBrowser::OnContextMenuOpening()
```

AST · строки 307–331

```
309 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
310 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
312 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenPluginPropertiesLabel", "Open Plugin Properties"), LOCTEXT("OpenPluginPropertiesTooltip", "Open Plugin Properties Window"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SPluginAuditBrowser::OnOpenPluginProperties), FCanExecuteAction() ))
321 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenPluginReferenceViewerLabel", "Open Plugin Reference Viewer"), LOCTEXT("OpenPluginReferenceViewerTooltip", "Open Plugin Reference Viewer"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SPluginAuditBrowser::OnOpenPluginReferenceViewer), FCanExecuteAction() ))
330 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-309664"></a>

## SPluginAuditBrowser::OnListViewDoubleClick

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 333 · function

```
void SPluginAuditBrowser::OnListViewDoubleClick(TSharedRef<FCookedPlugin> Item)
```

Передаёт управление OpenPluginReferenceViewer с аргументами Item->Plugin. Сам вызов записан как отдельная инструкция.

AST · строки 333–336

```
335 Вызывает OpenPluginReferenceViewer(Item->Plugin)
```

<a id="sym-309665"></a>

## SPluginAuditBrowser::OnOpenPluginProperties

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 338 · function

```
void SPluginAuditBrowser::OnOpenPluginProperties()
```

AST · строки 338–345

```
340 Объявляет — TArray<TSharedRef<FCookedPlugin>> SelectedItems = PluginListView->GetSelectedItems();
341 Если (SelectedItems.Num() == 1)
343   Вызывает OpenPluginProperties(SelectedItems[0]->Plugin->GetName())
```

<a id="sym-309666"></a>

## SPluginAuditBrowser::OnOpenPluginReferenceViewer

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 347 · function

```
void SPluginAuditBrowser::OnOpenPluginReferenceViewer()
```

AST · строки 347–354

```
349 Объявляет — TArray<TSharedRef<FCookedPlugin>> SelectedItems = PluginListView->GetSelectedItems();
350 Если (SelectedItems.Num() == 1)
352   Вызывает OpenPluginReferenceViewer(SelectedItems[0]->Plugin)
```

<a id="sym-309667"></a>

## SPluginAuditBrowser::OpenPluginProperties

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 356 · function

```
void SPluginAuditBrowser::OpenPluginProperties(const FString & PluginName)
```

AST · строки 356–364

```
358 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
359 Если (Plugin != nullptr)
361   Объявляет — IPluginsEditorFeature& PluginEditor = IModularFeatures::Get().GetModularFeature<IPluginsEditorFeature>(EditorFeatures::PluginsEditor);
362   Вызывает PluginEditor.OpenPluginEditor(Plugin.ToSharedRef(), nullptr, FSimpleDelegate())
```

<a id="sym-309668"></a>

## SPluginAuditBrowser::OpenPluginReferenceViewer

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 366 · function

```
void SPluginAuditBrowser::OpenPluginReferenceViewer(const TSharedRef<IPlugin> & Plugin)
```

AST · строки 366–369

```
368 Вызывает FPluginReferenceViewerModule::Get().OpenPluginReferenceViewerUI(Plugin)
```

<a id="sym-309669"></a>

## SPluginAuditBrowser::CreateLogListing

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 371 · function

```
void SPluginAuditBrowser::CreateLogListing()
```

AST · строки 371–383

```
373 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
375 Объявляет — FMessageLogInitializationOptions LogOptions;
376 Записывает в LogOptions.bShowInLogWindow значение false
377 Записывает в LogOptions.bAllowClear значение false
378 Записывает в LogOptions.bShowPages значение false
379 Записывает в LogOptions.bShowFilters значение false
380 Записывает в LogOptions.MaxPageCount значение 1
382 Записывает в LogListing значение MessageLogModule.CreateLogListing(PluginAudit::PluginAuditLogName, LogOptions)
```

<a id="sym-309670"></a>

## SPluginAuditBrowser::RefreshViolations

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 385 · function

```
void SPluginAuditBrowser::RefreshViolations()
```

AST · строки 385–406

```
387 Объявляет — TArray<TSharedRef<IPlugin>> IncludedPlugins = IncludedGameFeaturePlugins;
388 Объявляет — TArray<TSharedRef<IPlugin>> ExcludedPlugins = ExcludedGameFeaturePlugins;
389 Перебор — for (const TSharedRef<FCookedPlugin>& CookedPlugin : CookedPlugins)
391   Если (CookedPlugin->bSimulateDisabled)
393     Вызывает IncludedPlugins.Remove(CookedPlugin->Plugin)
394     Вызывает ExcludedPlugins.Add(CookedPlugin->Plugin)
398 Объявляет — TArray<TSharedRef<FTokenizedMessage>> Violations = ScanForViolations(IncludedPlugins, ExcludedPlugins);
400 Вызывает LogListing->ClearMessages()
402 Перебор — for (const TSharedRef<FTokenizedMessage>& Violation : Violations)
404   Вызывает LogListing->AddMessage(Violation)
```

<a id="sym-309671"></a>

## SPluginAuditBrowser::ScanForViolations

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 408 · function

```
TArray<TSharedRef<FTokenizedMessage>> SPluginAuditBrowser::ScanForViolations(TArray<TSharedRef<IPlugin>> InIncludedGameFeaturePlugins,TArray<TSharedRef<IPlugin>> InExcludedGameFeaturePlugins)
```

AST · строки 408–656

```
410 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
411 Вызывает AssetRegistry->WaitForCompletion()
413 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
415 Объявляет — TArray<FGameFeaturePlugin> ExcludedPlugins;
416 Вызывает GetGameFeaturePlugins(InExcludedGameFeaturePlugins, ExcludedPlugins)
418 Объявляет — TArray<FGameFeaturePlugin> IncludedPlugins;
419 Вызывает GetGameFeaturePlugins(InIncludedGameFeaturePlugins, IncludedPlugins)
421 Объявляет — TArray<TSharedRef<FTokenizedMessage>> Violations;
422 Объявляет — FCriticalSection CS;
424 Объявляет — FScopedSlowTask SlowTask(IncludedPlugins.Num() + ExcludedPlugins.Num(), LOCTEXT("Examining Plugins", "Examining Plugins..."));
425 Вызывает SlowTask.MakeDialog(true)
427 Объявляет — const FName GameplayTagStructPackage = FGameplayTag::StaticStruct()->GetOutermost()->GetFName();
428 Объявляет — const FName NAME_GameplayTag = FGameplayTag::StaticStruct()->GetFName();
430 Объявляет — bool bCancelled = false;
433 Перебор — for (const FGameFeaturePlugin& Plugin : IncludedPlugins)
435   Если (SlowTask.ShouldCancel())
437     Записывает в bCancelled значение true
438     Выходит из ближайшего цикла или switch — break;
441   Вызывает SlowTask.EnterProgressFrame(1.f, FText::FromString(Plugin.Plugin->GetFriendlyName()))
443   Объявляет — FARFilter Filter;
444   Записывает в Filter.bRecursivePaths значение true
445   Вызывает Filter.PackagePaths.Add(Plugin.ContentRoot)
448   Объявляет — TArray<FAssetData> AssetsInPlugin;
449   Вызывает AssetRegistry->GetAssets(Filter, AssetsInPlugin)
451   Вызывает ParallelFor(AssetsInPlugin.Num(), [&](int32 AssetIndex) { const FAssetData& AssetInPlugin = AssetsInPlugin[AssetIndex]; const FAssetIdentifier AssetId = FAssetIdentifier(AssetInPlugin.PackageName); //TODO How can i tell if Asset is an editor only asset and can thus do whatever? Since it wont matter if it // references a bad tag, in the grand scheme. const UE::AssetRegistry::FDependencyQuery DependencyRequirements(UE::AssetRegistry::EDependencyQuery::Game); TArray<FAssetIdentifier> FoundDependencies; if (AssetRegistry->GetDependencies(FAssetIdentifier(AssetInPlugin.PackageName), FoundDependencies, UE::AssetRegistry::EDependencyCategory::All, DependencyRequirements)) { for (const FAssetIdentifier& DependencyId : FoundDependencies) { // Ensure for all included plugins that they correctly depend on any tag they reference. if (DependencyId.ObjectName == NAME_GameplayTag && DependencyId.PackageName == GameplayTagStructPackage) { TArray<TSharedPtr<IPlugin>> PossibleSources; const EDoesPluginDependOnGameplayTagSource DependencyResult = DoesPluginDependOnGameplayTagSource(Manager, Plugin.Plugin, DependencyId.ValueName, PossibleSources); if (DependencyResult != EDoesPluginDependOnGameplayTagSource::Yes) { FString PluginPath = Plugin.ContentRoot.ToString(); TSharedPtr<IPlugin> ReferencerPlugin = Plugin.Plugin; FAssetIdentifier Referencer = AssetId; FAssetIdentifier Asset = DependencyId; //Violation.AssetPossibleSources = PossibleSources; TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error); Message->AddToken(FTextToken::Create(LOCTEXT("GameplayTagReference", "Gameplay Tag Reference"))); Message->AddToken(FTextToken::Create(FText::FromString(TEXT(":")))); Message->AddToken(FTextToken::Create(LOCTEXT("ThePlugin", "The Plugin "))); Message->AddToken( FAssetNameToken::Create(ReferencerPlugin->GetName())->OnMessageTokenActivated(FOnMessageTokenActivated::CreateLambda([ReferencerPlugin](const TSharedRef<class IMessageToken>&) { IPluginsEditorFeature& PluginEditor = IModularFeatures::Get().GetModularFeature<IPluginsEditorFeature>(EditorFeatures::PluginsEditor); PluginEditor.OpenPluginEditor(ReferencerPlugin.ToSharedRef(), nullptr, FSimpleDelegate()); })) ); Message->AddToken(FTextToken::Create(LOCTEXT("ThePluginContains", " contains "))); Message->AddToken( FAssetNameToken::Create(Referencer.ToString())->OnMessageTokenActivated(FOnMessageTokenActivated::CreateLambda([Referencer](const TSharedRef<class IMessageToken>&) { IAssetManagerEditorModule::Get().OpenReferenceViewerUI({ Referencer }); })) ); Message->AddToken(FTextToken::Create(LOCTEXT("AndItDependsOnGameplayTag", "and it depends on the GameplayTag "))); Message->AddToken( FAssetNameToken::Create(Asset.ToString())->OnMessageTokenActivated(FOnMessageTokenActivated::CreateLambda([Asset](const TSharedRef<class IMessageToken>&) { IAssetManagerEditorModule::Get().OpenReferenceViewerUI({ Asset }); })) ); if (DependencyResult == EDoesPluginDependOnGameplayTagSource::UnknownTag) { Message->AddToken(FTextToken::Create(LOCTEXT("FromAndUnknownPlugin", " from a plug-in.  The gameplay tag's source is unknown so it's probably in a plugin that's not registered as a dependency of this plug-in, and nothing else loads the plug-in so we can't figure out where it's supposed to come from."))); } else { Message->AddToken(FTextToken::Create( FText::FormatNamed(LOCTEXT("GameplayTagFromAssetPlugin", " from {AssetPlugin}. The {ReferencerPlugin} needs to depend on {AssetPlugin} in its .uplugin file."), TEXT("ReferencerPlugin"), FText::FromString(ReferencerPlugin->GetName()), TEXT("AssetPlugin"), FText::FromString(FPackageName::GetPackageMountPoint(Asset.PackageName.ToString()).ToString()) ) )); } { FScopeLock Lock(&CS); Violations.Add(MoveTemp(Message)); } } } } } })
528 Если (bCancelled)
530   Возвращает Violations
534 Перебор — for (const FGameFeaturePlugin& Plugin : ExcludedPlugins)
536   Если (SlowTask.ShouldCancel())
538     Записывает в bCancelled значение true
539     Выходит из ближайшего цикла или switch — break;
542   Вызывает SlowTask.EnterProgressFrame(1.f, FText::FromString(Plugin.Plugin->GetFriendlyName()))
544   Объявляет — FARFilter Filter;
545   Записывает в Filter.bRecursivePaths значение true
546   Вызывает Filter.PackagePaths.Add(Plugin.ContentRoot)
549   Объявляет — TArray<FAssetData> AssetsInPlugin;
550   Вызывает AssetRegistry->GetAssets(Filter, AssetsInPlugin)
552   Объявляет — TArray<FAssetIdentifier> AssetIdsInPlugin;
553   Вызывает Algo::Transform(AssetsInPlugin, AssetIdsInPlugin, [](const FAssetData& Asset){ return FAssetIdentifier(Asset.PackageName); })
556   Перебор — for (const FString& ScriptPackageName : Plugin.ScriptPackages)
558     Вызывает AssetIdsInPlugin.Add(FAssetIdentifier(*ScriptPackageName))
563   Объявляет — TArray<FGameplayTag> ContentTags;
564   Вызывает Manager.FindTagsWithSource(Plugin.ContentRoot.ToString(), ContentTags)
566   Перебор — for (const FGameplayTag& Tag : ContentTags)
568     Если (IsTagOnlyAvailableFromExcludedSources(Manager, Tag, ExcludedPlugins))
570       Объявляет — FAssetIdentifier TagId = FAssetIdentifier(FGameplayTag::StaticStruct(), Tag.GetTagName());
571       Вызывает AssetIdsInPlugin.Add(TagId)
576   Перебор — for (const FString& ModuleName : Plugin.ModuleNames)
578     Объявляет — TArray<FGameplayTag> NativeTags;
579     Вызывает Manager.FindTagsWithSource(ModuleName, NativeTags)
581     Перебор — for (const FGameplayTag& Tag : NativeTags)
583       Если (IsTagOnlyAvailableFromExcludedSources(Manager, Tag, ExcludedPlugins))
585         Объявляет — FAssetIdentifier TagId = FAssetIdentifier(FGameplayTag::StaticStruct(), Tag.GetTagName());
586         Вызывает AssetIdsInPlugin.Add(TagId)
594   Вызывает ParallelFor(AssetIdsInPlugin.Num(), [&](int32 AssetIndex) { const FAssetIdentifier& AssetId = AssetIdsInPlugin[AssetIndex]; TArray<FAssetDependency> Referencers; AssetRegistry->GetReferencers(AssetId, Referencers); for (const FAssetDependency& Reference : Referencers) { // If this reference is editor only, we can ignore it. We only care about game referencing disabled stuff. if (!EnumHasAnyFlags(Reference.Properties, UE::AssetRegistry::EDependencyProperty::Game)) { continue; } const FName PackageMountPoint = FPackageName::GetPackageMountPoint(Reference.AssetId.PackageName.ToString(), false); if (IncludedPlugins.ContainsByPredicate([&PackageMountPoint](const FGameFeaturePlugin& Plugin){ return Plugin.ContentRoot == PackageMountPoint; } )) { FString PluginPath = Plugin.ContentRoot.ToString(); FAssetIdentifier Asset = AssetId; TSharedPtr<IPlugin> AssetPlugin = Plugin.Plugin; FAssetIdentifier Referencer = Reference.AssetId; TSharedPtr<IPlugin> ReferencerPlugin = IPluginManager::Get().FindPluginFromPath(Reference.AssetId.PackageName.ToString()); const FText ReasonFormat = LOCTEXT("IncludedPluginDependsOnExcludedPluginContent", "The {ReferencerPlugin} contains {Referencer} and it depends on {Asset} from {AssetPlugin}. The {AssetPlugin} is disabled or sunset and so can not be referenced."); TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error); Message->AddToken(FTextToken::Create(LOCTEXT("IncludedExcludedContent", "Disabled Content Reference"))); Message->AddToken(FTextToken::Create(FText::FromString(TEXT(":")))); Message->AddToken(FTextToken::Create( FText::FormatNamed(LOCTEXT("TheReferencePlugin","The {ReferencerPlugin} contains "), TEXT("ReferencerPlugin"), FText::FromString(ReferencerPlugin->GetName()), TEXT("AssetPlugin"), FText::FromString(FPackageName::GetPackageMountPoint(Asset.PackageName.ToString()).ToString()) ) )); Message->AddToken( FAssetNameToken::Create(Referencer.ToString())->OnMessageTokenActivated(FOnMessageTokenActivated::CreateLambda([Referencer](const TSharedRef<class IMessageToken>&) { IAssetManagerEditorModule::Get().OpenReferenceViewerUI({ Referencer }); })) ); Message->AddToken(FTextToken::Create(LOCTEXT("AndItDependsOnAsset", " and it depends on "))); Message->AddToken( FAssetNameToken::Create(Asset.ToString())->OnMessageTokenActivated(FOnMessageTokenActivated::CreateLambda([Asset](const TSharedRef<class IMessageToken>&) { IAssetManagerEditorModule::Get().OpenReferenceViewerUI({ Asset }); })) ); Message->AddToken(FTextToken::Create( FText::FormatNamed(LOCTEXT("AssetFromAssetPlugin", " from {AssetPlugin}. The {AssetPlugin} is disabled or sunset and so can not be referenced."), TEXT("AssetPlugin"), FText::FromString(FPackageName::GetPackageMountPoint(Asset.PackageName.ToString()).ToString()) ) )); { FScopeLock Lock(&CS); Violations.Add(MoveTemp(Message)); } } } })
655 Возвращает Violations
```

<a id="sym-309672"></a>

## SPluginAuditBrowser::ScanForViolations::__anon7a57fda00602

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 452 · function

```
SPluginAuditBrowser::ScanForViolations::__anon7a57fda00602(int32 AssetIndex)
```

Лямбда AST · строки 452–525

```
451 Захват лямбды — [&]
453 Объявляет — const FAssetData& AssetInPlugin = AssetsInPlugin[AssetIndex];
454 Объявляет — const FAssetIdentifier AssetId = FAssetIdentifier(AssetInPlugin.PackageName);
458 Объявляет — const UE::AssetRegistry::FDependencyQuery DependencyRequirements(UE::AssetRegistry::EDependencyQuery::Game);
460 Объявляет — TArray<FAssetIdentifier> FoundDependencies;
461 Если (AssetRegistry->GetDependencies(FAssetIdentifier(AssetInPlugin.PackageName), FoundDependencies, UE::AssetRegistry::EDependencyCategory::All, DependencyRequirements))
463   Перебор — for (const FAssetIdentifier& DependencyId : FoundDependencies)
466     Если (DependencyId.ObjectName == NAME_GameplayTag && DependencyId.PackageName == GameplayTagStructPackage)
468       Объявляет — TArray<TSharedPtr<IPlugin>> PossibleSources;
469       Объявляет — const EDoesPluginDependOnGameplayTagSource DependencyResult = DoesPluginDependOnGameplayTagSource(Manager, Plugin.Plugin, DependencyId.ValueName, PossibleSources);
470       Если (DependencyResult != EDoesPluginDependOnGameplayTagSource::Yes)
472         Объявляет — FString PluginPath = Plugin.ContentRoot.ToString();
473         Объявляет — TSharedPtr<IPlugin> ReferencerPlugin = Plugin.Plugin;
474         Объявляет — FAssetIdentifier Referencer = AssetId;
475         Объявляет — FAssetIdentifier Asset = DependencyId;
478         Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error);
479         Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("GameplayTagReference", "Gameplay Tag Reference")))
480         Вызывает Message->AddToken(FTextToken::Create(FText::FromString(TEXT(":"))))
481         Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("ThePlugin", "The Plugin ")))
483         Вызывает Message->AddToken( FAssetNameToken::Create(ReferencerPlugin->GetName())->OnMessageTokenActivated(FOnMessageTokenActivated::CreateLambda([ReferencerPlugin](const TSharedRef<class IMessageToken>&) { IPluginsEditorFeature& PluginEditor = IModularFeatures::Get().GetModularFeature<IPluginsEditorFeature>(EditorFeatures::PluginsEditor); PluginEditor.OpenPluginEditor(ReferencerPlugin.ToSharedRef(), nullptr, FSimpleDelegate()); })) )
490         Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("ThePluginContains", " contains ")))
492         Вызывает Message->AddToken( FAssetNameToken::Create(Referencer.ToString())->OnMessageTokenActivated(FOnMessageTokenActivated::CreateLambda([Referencer](const TSharedRef<class IMessageToken>&) { IAssetManagerEditorModule::Get().OpenReferenceViewerUI({ Referencer }); })) )
497         Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("AndItDependsOnGameplayTag", "and it depends on the GameplayTag ")))
498         Вызывает Message->AddToken( FAssetNameToken::Create(Asset.ToString())->OnMessageTokenActivated(FOnMessageTokenActivated::CreateLambda([Asset](const TSharedRef<class IMessageToken>&) { IAssetManagerEditorModule::Get().OpenReferenceViewerUI({ Asset }); })) )
503         Если (DependencyResult == EDoesPluginDependOnGameplayTagSource::UnknownTag)
505           Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("FromAndUnknownPlugin", " from a plug-in.  The gameplay tag's source is unknown so it's probably in a plugin that's not registered as a dependency of this plug-in, and nothing else loads the plug-in so we can't figure out where it's supposed to come from.")))
507         Иначе
509           Вызывает Message->AddToken(FTextToken::Create( FText::FormatNamed(LOCTEXT("GameplayTagFromAssetPlugin", " from {AssetPlugin}. The {ReferencerPlugin} needs to depend on {AssetPlugin} in its .uplugin file."), TEXT("ReferencerPlugin"), FText::FromString(ReferencerPlugin->GetName()), TEXT("AssetPlugin"), FText::FromString(FPackageName::GetPackageMountPoint(Asset.PackageName.ToString()).ToString()) ) ))
518         Объявляет — FScopeLock Lock(&CS);
519         Вызывает Violations.Add(MoveTemp(Message))
```

<a id="sym-309673"></a>

## SPluginAuditBrowser::ScanForViolations::__anon7a57fda00602::__anon7a57fda00702

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 484 · function

```
SPluginAuditBrowser::ScanForViolations::__anon7a57fda00602::__anon7a57fda00702(const TSharedRef<class IMessageToken>&)
```

Лямбда AST · строки 484–487

```
484 Захват лямбды — [ReferencerPlugin]
485 Объявляет — IPluginsEditorFeature& PluginEditor = IModularFeatures::Get().GetModularFeature<IPluginsEditorFeature>(EditorFeatures::PluginsEditor);
486 Вызывает PluginEditor.OpenPluginEditor(ReferencerPlugin.ToSharedRef(), nullptr, FSimpleDelegate())
```

<a id="sym-309674"></a>

## SPluginAuditBrowser::ScanForViolations::__anon7a57fda00602::__anon7a57fda00802

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 493 · function

```
SPluginAuditBrowser::ScanForViolations::__anon7a57fda00602::__anon7a57fda00802(const TSharedRef<class IMessageToken>&)
```

Лямбда AST · строки 493–495

```
493 Захват лямбды — [Referencer]
494 Вызывает IAssetManagerEditorModule::Get().OpenReferenceViewerUI({ Referencer })
```

<a id="sym-309675"></a>

## SPluginAuditBrowser::ScanForViolations::__anon7a57fda00602::__anon7a57fda00902

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 499 · function

```
SPluginAuditBrowser::ScanForViolations::__anon7a57fda00602::__anon7a57fda00902(const TSharedRef<class IMessageToken>&)
```

Лямбда AST · строки 499–501

```
499 Захват лямбды — [Asset]
500 Вызывает IAssetManagerEditorModule::Get().OpenReferenceViewerUI({ Asset })
```

<a id="sym-309676"></a>

## SPluginAuditBrowser::ScanForViolations::__anon7a57fda00a02

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 553 · function

```
SPluginAuditBrowser::ScanForViolations::__anon7a57fda00a02(const FAssetData& Asset)
```

Лямбда AST · строки 553–553

```
553 Захват лямбды — []
553 Возвращает FAssetIdentifier(Asset.PackageName)
```

<a id="sym-309677"></a>

## SPluginAuditBrowser::ScanForViolations::__anon7a57fda00b02

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 595 · function

```
SPluginAuditBrowser::ScanForViolations::__anon7a57fda00b02(int32 AssetIndex)
```

Лямбда AST · строки 595–652

```
594 Захват лямбды — [&]
596 Объявляет — const FAssetIdentifier& AssetId = AssetIdsInPlugin[AssetIndex];
598 Объявляет — TArray<FAssetDependency> Referencers;
599 Вызывает AssetRegistry->GetReferencers(AssetId, Referencers)
601 Перебор — for (const FAssetDependency& Reference : Referencers)
604   Если (!EnumHasAnyFlags(Reference.Properties, UE::AssetRegistry::EDependencyProperty::Game))
606     Переходит к следующей итерации — continue;
609   Объявляет — const FName PackageMountPoint = FPackageName::GetPackageMountPoint(Reference.AssetId.PackageName.ToString(), false);
610   Если (IncludedPlugins.ContainsByPredicate([&PackageMountPoint](const FGameFeaturePlugin& Plugin){ return Plugin.ContentRoot == PackageMountPoint; } ))
612     Объявляет — FString PluginPath = Plugin.ContentRoot.ToString();
613     Объявляет — FAssetIdentifier Asset = AssetId;
614     Объявляет — TSharedPtr<IPlugin> AssetPlugin = Plugin.Plugin;
615     Объявляет — FAssetIdentifier Referencer = Reference.AssetId;
616     Объявляет — TSharedPtr<IPlugin> ReferencerPlugin = IPluginManager::Get().FindPluginFromPath(Reference.AssetId.PackageName.ToString());
618     Объявляет — const FText ReasonFormat = LOCTEXT("IncludedPluginDependsOnExcludedPluginContent", "The {ReferencerPlugin} contains {Referencer} and it depends on {Asset} from {AssetPlugin}. The {AssetPlugin} is disabled or sunset and so can not be referenced.");
620     Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error);
621     Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("IncludedExcludedContent", "Disabled Content Reference")))
622     Вызывает Message->AddToken(FTextToken::Create(FText::FromString(TEXT(":"))))
623     Вызывает Message->AddToken(FTextToken::Create( FText::FormatNamed(LOCTEXT("TheReferencePlugin","The {ReferencerPlugin} contains "), TEXT("ReferencerPlugin"), FText::FromString(ReferencerPlugin->GetName()), TEXT("AssetPlugin"), FText::FromString(FPackageName::GetPackageMountPoint(Asset.PackageName.ToString()).ToString()) ) ))
629     Вызывает Message->AddToken( FAssetNameToken::Create(Referencer.ToString())->OnMessageTokenActivated(FOnMessageTokenActivated::CreateLambda([Referencer](const TSharedRef<class IMessageToken>&) { IAssetManagerEditorModule::Get().OpenReferenceViewerUI({ Referencer }); })) )
634     Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("AndItDependsOnAsset", " and it depends on ")))
635     Вызывает Message->AddToken( FAssetNameToken::Create(Asset.ToString())->OnMessageTokenActivated(FOnMessageTokenActivated::CreateLambda([Asset](const TSharedRef<class IMessageToken>&) { IAssetManagerEditorModule::Get().OpenReferenceViewerUI({ Asset }); })) )
640     Вызывает Message->AddToken(FTextToken::Create( FText::FormatNamed(LOCTEXT("AssetFromAssetPlugin", " from {AssetPlugin}. The {AssetPlugin} is disabled or sunset and so can not be referenced."), TEXT("AssetPlugin"), FText::FromString(FPackageName::GetPackageMountPoint(Asset.PackageName.ToString()).ToString()) ) ))
647     Объявляет — FScopeLock Lock(&CS);
648     Вызывает Violations.Add(MoveTemp(Message))
```

<a id="sym-309678"></a>

## SPluginAuditBrowser::ScanForViolations::__anon7a57fda00b02::__anon7a57fda00c02

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 610 · function

```
SPluginAuditBrowser::ScanForViolations::__anon7a57fda00b02::__anon7a57fda00c02(const FGameFeaturePlugin& Plugin)
```

Лямбда AST · строки 610–610

```
610 Захват лямбды — [&PackageMountPoint]
610 Возвращает Plugin.ContentRoot == PackageMountPoint
```

<a id="sym-309679"></a>

## SPluginAuditBrowser::ScanForViolations::__anon7a57fda00b02::__anon7a57fda00d02

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 630 · function

```
SPluginAuditBrowser::ScanForViolations::__anon7a57fda00b02::__anon7a57fda00d02(const TSharedRef<class IMessageToken>&)
```

Лямбда AST · строки 630–632

```
630 Захват лямбды — [Referencer]
631 Вызывает IAssetManagerEditorModule::Get().OpenReferenceViewerUI({ Referencer })
```

<a id="sym-309680"></a>

## SPluginAuditBrowser::ScanForViolations::__anon7a57fda00b02::__anon7a57fda00e02

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 636 · function

```
SPluginAuditBrowser::ScanForViolations::__anon7a57fda00b02::__anon7a57fda00e02(const TSharedRef<class IMessageToken>&)
```

Лямбда AST · строки 636–638

```
636 Захват лямбды — [Asset]
637 Вызывает IAssetManagerEditorModule::Get().OpenReferenceViewerUI({ Asset })
```

<a id="sym-309681"></a>

## SPluginAuditBrowser::GetTagSourcePlugins

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 658 · function

```
TArray<TSharedPtr<IPlugin>> SPluginAuditBrowser::GetTagSourcePlugins(const UGameplayTagsManager & Manager,FName TagName)
```

AST · строки 658–720

```
660 Объявляет — TArray<TSharedRef<IPlugin>> AllPlugins = IPluginManager::Get().GetDiscoveredPlugins();
662 Объявляет — TArray<TSharedPtr<IPlugin>> SourcePlugins;
663 Если (const FGameplayTagSource* TagSource = Manager.FindTagSource(TagName))
665   Объявляет — FName TagPackageName;
666   Выбор ветви — switch (TagSource->SourceType)
668     Ветка EGameplayTagSourceType::TagList
669       Если (TagSource->SourceTagList)
671         Объявляет — const FString ContentFilePath = FPaths::GetPath(TagSource->SourceTagList->ConfigFileName) / TEXT("../../Content/");
672         Объявляет — FString RootContentPath;
673         Если (FPackageName::TryConvertFilenameToLongPackageName(ContentFilePath, RootContentPath))
675           Записывает в TagPackageName значение FName(*RootContentPath)
678       Выходит из ближайшего цикла или switch — break;
679     Ветка EGameplayTagSourceType::DataTable
680       Записывает в TagPackageName значение TagSource->SourceName
681       Выходит из ближайшего цикла или switch — break;
682     Ветка EGameplayTagSourceType::Native
683       Записывает в TagPackageName значение TagSource->SourceName
684     Ветка default
685       Выходит из ближайшего цикла или switch — break;
688   Если (!TagPackageName.IsNone())
690     Объявляет — FString TagPackageNameString = TagPackageName.ToString();
691     Перебор — for (const TSharedRef<IPlugin>& Plugin : AllPlugins)
693       Объявляет — FString ContentRoot = FString::Printf(TEXT("/%s/"), *FPaths::GetBaseFilename(Plugin->GetDescriptorFileName()));
694       Если (TagPackageNameString.StartsWith(ContentRoot))
696         Вызывает SourcePlugins.Add(Plugin)
697         Переходит к следующей итерации — continue;
700       Перебор — for (const FModuleDescriptor& Module : Plugin->GetDescriptor().Modules)
702         Если (TagPackageName == Module.Name)
704           Вызывает SourcePlugins.Add(Plugin)
705           Выходит из ближайшего цикла или switch — break;
708         Объявляет — const FName ModuleScriptPackage = FPackageName::GetModuleScriptPackageName(Module.Name);
709         Если (TagPackageName == ModuleScriptPackage)
711           Вызывает SourcePlugins.Add(Plugin)
712           Выходит из ближайшего цикла или switch — break;
719 Возвращает SourcePlugins
```

<a id="sym-309682"></a>

## SPluginAuditBrowser::DoesPluginDependOnGameplayTagSource

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 722 · function

```
SPluginAuditBrowser::EDoesPluginDependOnGameplayTagSource SPluginAuditBrowser::DoesPluginDependOnGameplayTagSource(const UGameplayTagsManager & Manager,const TSharedPtr<IPlugin> & DependentPlugin,FName TagName,TArray<TSharedPtr<IPlugin>> & OutPossibleSources)
```

AST · строки 722–758

```
724 Объявляет — FString Comment;
725 Объявляет — TArray<FName> TagSources;
726 Объявляет — bool bIsTagExplicit, bIsRestrictedTag, bAllowNonRestrictedChildren;
727 Если (Manager.GetTagEditorData(TagName, Comment, TagSources, bIsTagExplicit, bIsRestrictedTag, bAllowNonRestrictedChildren))
729   Объявляет — const TArray<FModuleDescriptor>& Modules = DependentPlugin->GetDescriptor().Modules;
730   Объявляет — const TArray<FPluginReferenceDescriptor>& Plugins = DependentPlugin->GetDescriptor().Plugins;
732   Объявляет — TArray<TSharedPtr<IPlugin>> TagSourcePlugins = GetTagSourcePlugins(Manager, TagName);
733   Если (TagSourcePlugins.Num() == 0)
736     Возвращает EDoesPluginDependOnGameplayTagSource::Yes
739   Перебор — for (const TSharedPtr<IPlugin>& TagSourcePlugin : TagSourcePlugins)
741     Если (TagSourcePlugin == DependentPlugin)
744       Возвращает EDoesPluginDependOnGameplayTagSource::Yes
746     Иначе
746       Если (Plugins.ContainsByPredicate([&TagSourcePlugin](const FPluginReferenceDescriptor& PluginDescriptor){ return PluginDescriptor.Name == TagSourcePlugin->GetName(); }))
748         Возвращает EDoesPluginDependOnGameplayTagSource::Yes
752   Записывает в OutPossibleSources значение MoveTemp(TagSourcePlugins)
753   Возвращает EDoesPluginDependOnGameplayTagSource::No
757 Возвращает EDoesPluginDependOnGameplayTagSource::UnknownTag
```

<a id="sym-309683"></a>

## SPluginAuditBrowser::DoesPluginDependOnGameplayTagSource::__anon7a57fda00f02

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 746 · function

```
SPluginAuditBrowser::DoesPluginDependOnGameplayTagSource::__anon7a57fda00f02(const FPluginReferenceDescriptor& PluginDescriptor)
```

Лямбда AST · строки 746–746

```
746 Захват лямбды — [&TagSourcePlugin]
746 Возвращает PluginDescriptor.Name == TagSourcePlugin->GetName()
```

<a id="sym-309684"></a>

## SPluginAuditBrowser::IsTagOnlyAvailableFromExcludedSources

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 760 · function

```
bool SPluginAuditBrowser::IsTagOnlyAvailableFromExcludedSources(const UGameplayTagsManager & Manager,const FGameplayTag & Tag,const TArray<FGameFeaturePlugin> & ExcludedPlugins)
```

AST · строки 760–819

```
762 Объявляет — FString Comment;
763 Объявляет — TArray<FName> TagSources;
764 Объявляет — bool bIsTagExplicit, bIsRestrictedTag, bAllowNonRestrictedChildren;
765 Если (Manager.GetTagEditorData(Tag.GetTagName(), Comment, TagSources, bIsTagExplicit, bIsRestrictedTag, bAllowNonRestrictedChildren))
767   Объявляет — int ExcludedSourcesFound = 0;
769   Перебор — for (const FName& TagSourceName : TagSources)
771     Объявляет — const FString& TagSourceString = TagSourceName.ToString();
773     Объявляет — FName TagSourceIniPackage;
774     Если (TagSourceString.EndsWith(TEXT(".ini")))
776       Если (const FGameplayTagSource* TagSource = Manager.FindTagSource(TagSourceName))
778         Если (ensure(TagSource->SourceTagList))
780           Объявляет — FString ContentFilePath = FPaths::GetPath(TagSource->SourceTagList->ConfigFileName) / TEXT("../../Content/");
781           Объявляет — FString RootContentPath;
782           Если (FPackageName::TryConvertFilenameToLongPackageName(ContentFilePath, RootContentPath))
784             Записывает в TagSourceIniPackage значение FName(*RootContentPath)
790     Перебор — for (const FGameFeaturePlugin& ExcludedPlugin : ExcludedPlugins)
792       Если (ExcludedPlugin.ModuleNames.Contains(TagSourceString))
794         Операция — ExcludedSourcesFound++
795         Выходит из ближайшего цикла или switch — break;
798       Если (TagSourceString.StartsWith(ExcludedPlugin.ContentRoot.ToString()))
800         Операция — ExcludedSourcesFound++
801         Выходит из ближайшего цикла или switch — break;
804       Если (ExcludedPlugin.ContentRoot == TagSourceIniPackage)
806         Операция — ExcludedSourcesFound++
807         Выходит из ближайшего цикла или switch — break;
812   Если (ExcludedSourcesFound == TagSources.Num())
814     Возвращает true
818 Возвращает false
```

<a id="sym-309685"></a>

## SPluginAuditBrowser::GetGameFeaturePlugins

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.cpp, строка 821 · function

```
void SPluginAuditBrowser::GetGameFeaturePlugins(const TArray<TSharedRef<IPlugin>> & Plugins,TArray<FGameFeaturePlugin> & GameFeaturePlugins)
```

AST · строки 821–842

```
823 Объявляет — const FString BuiltInGameFeaturePluginsFolder = FPaths::ConvertRelativePathToFull(FPaths::ProjectPluginsDir() + TEXT("GameFeatures/"));
824 Перебор — for (const TSharedRef<IPlugin>& Plugin : Plugins)
826   Объявляет — const FString& PluginDescriptorFilename = Plugin->GetDescriptorFileName();
827   Если (!PluginDescriptorFilename.IsEmpty() && FPaths::ConvertRelativePathToFull(PluginDescriptorFilename).StartsWith(BuiltInGameFeaturePluginsFolder))
829     Объявляет — FGameFeaturePlugin GameFeaturePlugin;
830     Записывает в GameFeaturePlugin.Plugin значение Plugin
831     Перебор — for (const FModuleDescriptor& Module : Plugin->GetDescriptor().Modules)
833       Объявляет — const FString ModuleName = Module.Name.ToString();
834       Вызывает GameFeaturePlugin.ModuleNames.Add(ModuleName)
835       Вызывает GameFeaturePlugin.ScriptPackages.Add(FPackageName::GetModuleScriptPackageName(ModuleName))
837     Записывает в GameFeaturePlugin.ContentRoot значение FName(*FString::Printf(TEXT("/%s/"), *FPaths::GetBaseFilename(PluginDescriptorFilename)))
839     Вызывает GameFeaturePlugins.Add(MoveTemp(GameFeaturePlugin))
```

<a id="sym-309686"></a>

## SPluginAuditBrowser::SLATE_BEGIN_ARGS

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 29 · function

```
SPluginAuditBrowser::SLATE_BEGIN_ARGS(SPluginAuditBrowser)
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-309687"></a>

## SPluginAuditBrowser::Construct

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 34 · prototype

```
void SPluginAuditBrowser::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0310.md#sym-309648)

<a id="sym-309688"></a>

## SPluginAuditBrowser::CreateLogListing

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 37 · prototype

```
void SPluginAuditBrowser::CreateLogListing()
```

[Разбор связанной реализации](symbols-0310.md#sym-309669)

<a id="sym-309689"></a>

## SPluginAuditBrowser::BuildPluginList

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 38 · prototype

```
void SPluginAuditBrowser::BuildPluginList()
```

[Разбор связанной реализации](symbols-0310.md#sym-309650)

<a id="sym-309690"></a>

## SPluginAuditBrowser::RebuildAndFilterPluginList

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 39 · prototype

```
void SPluginAuditBrowser::RebuildAndFilterPluginList()
```

[Разбор связанной реализации](symbols-0310.md#sym-309651)

<a id="sym-309691"></a>

## SPluginAuditBrowser::RefreshToolBar

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 40 · prototype

```
void SPluginAuditBrowser::RefreshToolBar()
```

[Разбор связанной реализации](symbols-0310.md#sym-309653)

<a id="sym-309692"></a>

## SPluginAuditBrowser::OnPluginTextFilterChanged

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 42 · prototype

```
void SPluginAuditBrowser::OnPluginTextFilterChanged()
```

[Разбор связанной реализации](symbols-0310.md#sym-309654)

<a id="sym-309693"></a>

## SPluginAuditBrowser::SearchBox_OnPluginSearchTextChanged

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 43 · prototype

```
void SPluginAuditBrowser::SearchBox_OnPluginSearchTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-0310.md#sym-309655)

<a id="sym-309694"></a>

## SPluginAuditBrowser::GetGlobalDisabledState

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 44 · prototype

```
ECheckBoxState SPluginAuditBrowser::GetGlobalDisabledState() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309657)

<a id="sym-309695"></a>

## SPluginAuditBrowser::OnGlobalDisabledStateChanged

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 45 · prototype

```
void SPluginAuditBrowser::OnGlobalDisabledStateChanged(ECheckBoxState State)
```

[Разбор связанной реализации](symbols-0310.md#sym-309656)

<a id="sym-309696"></a>

## SPluginAuditBrowser::GetPluginCountText

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 47 · prototype

```
FText SPluginAuditBrowser::GetPluginCountText() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309658)

<a id="sym-309697"></a>

## SPluginAuditBrowser::OnContextMenuOpening

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 48 · prototype

```
TSharedPtr<SWidget> SPluginAuditBrowser::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0310.md#sym-309663)

<a id="sym-309698"></a>

## SPluginAuditBrowser::OnOpenPluginProperties

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 49 · prototype

```
void SPluginAuditBrowser::OnOpenPluginProperties()
```

[Разбор связанной реализации](symbols-0310.md#sym-309665)

<a id="sym-309699"></a>

## SPluginAuditBrowser::OnOpenPluginReferenceViewer

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 50 · prototype

```
void SPluginAuditBrowser::OnOpenPluginReferenceViewer()
```

[Разбор связанной реализации](symbols-0310.md#sym-309666)

<a id="sym-309700"></a>

## SPluginAuditBrowser::OpenPluginProperties

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 51 · prototype

```
void SPluginAuditBrowser::OpenPluginProperties(const FString & PluginName)
```

[Разбор связанной реализации](symbols-0310.md#sym-309667)

<a id="sym-309701"></a>

## SPluginAuditBrowser::OpenPluginReferenceViewer

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 52 · prototype

```
void SPluginAuditBrowser::OpenPluginReferenceViewer(const TSharedRef<IPlugin> & Plugin)
```

[Разбор связанной реализации](symbols-0310.md#sym-309668)

<a id="sym-309702"></a>

## SPluginAuditBrowser::FCookedPlugin::FCookedPlugin

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 57 · function

```
SPluginAuditBrowser::FCookedPlugin::FCookedPlugin(const TSharedRef<IPlugin> & InPlugin)
```

AST · строки 57–59

```
58 Инициализирует — : Plugin(InPlugin)
59 Пустое тело функции.
```

<a id="sym-309703"></a>

## SPluginAuditBrowser::FCookedPlugin::~FCookedPlugin

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 60 · prototype

```
SPluginAuditBrowser::FCookedPlugin::~FCookedPlugin()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-309704"></a>

## SPluginAuditBrowser::OnListViewDoubleClick

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 66 · prototype

```
void SPluginAuditBrowser::OnListViewDoubleClick(TSharedRef<FCookedPlugin> Item)
```

[Разбор связанной реализации](symbols-0310.md#sym-309664)

<a id="sym-309705"></a>

## SPluginAuditBrowser::MakeCookedPluginRow

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 68 · prototype

```
TSharedRef<ITableRow> SPluginAuditBrowser::MakeCookedPluginRow(TSharedRef<FCookedPlugin> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-309706"></a>

## SPluginAuditBrowser::RefreshViolations

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 85 · prototype

```
void SPluginAuditBrowser::RefreshViolations()
```

[Разбор связанной реализации](symbols-0310.md#sym-309670)

<a id="sym-309707"></a>

## SPluginAuditBrowser::ScanForViolations

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 87 · prototype

```
TArray<TSharedRef<FTokenizedMessage>> SPluginAuditBrowser::ScanForViolations(TArray<TSharedRef<IPlugin>> InIncludedGameFeaturePlugins,TArray<TSharedRef<IPlugin>> InExcludedGameFeaturePlugins)
```

[Разбор связанной реализации](symbols-0310.md#sym-309671)

<a id="sym-309708"></a>

## SPluginAuditBrowser::GetTagSourcePlugins

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 88 · prototype

```
TArray<TSharedPtr<IPlugin>> SPluginAuditBrowser::GetTagSourcePlugins(const UGameplayTagsManager & Manager,FName TagName)
```

[Разбор связанной реализации](symbols-0310.md#sym-309681)

<a id="sym-309709"></a>

## SPluginAuditBrowser::DoesPluginDependOnGameplayTagSource

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 89 · prototype

```
EDoesPluginDependOnGameplayTagSource SPluginAuditBrowser::DoesPluginDependOnGameplayTagSource(const UGameplayTagsManager & Manager,const TSharedPtr<IPlugin> & DependentPlugin,FName TagName,TArray<TSharedPtr<IPlugin>> & OutPossibleSources)
```

[Разбор связанной реализации](symbols-0310.md#sym-309682)

<a id="sym-309710"></a>

## SPluginAuditBrowser::IsTagOnlyAvailableFromExcludedSources

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 90 · prototype

```
bool SPluginAuditBrowser::IsTagOnlyAvailableFromExcludedSources(const UGameplayTagsManager & Manager,const FGameplayTag & Tag,const TArray<FGameFeaturePlugin> & ExcludedPlugins)
```

[Разбор связанной реализации](symbols-0310.md#sym-309684)

<a id="sym-309711"></a>

## SPluginAuditBrowser::GetGameFeaturePlugins

Plugins/Experimental/PluginAudit/Source/Private/SPluginAuditBrowser.h, строка 91 · prototype

```
void SPluginAuditBrowser::GetGameFeaturePlugins(const TArray<TSharedRef<IPlugin>> & Plugins,TArray<FGameFeaturePlugin> & GameFeaturePlugins)
```

[Разбор связанной реализации](symbols-0310.md#sym-309685)

<a id="sym-309712"></a>

## UEdGraphNode_PluginReference::UEdGraphNode_PluginReference

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.cpp, строка 16 · function

```
UEdGraphNode_PluginReference::UEdGraphNode_PluginReference(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–24

```
17 Инициализирует — : Super(ObjectInitializer) , bAllowThumbnail(true) , bIsEnginePlugin(false) , bIsADuplicate(false) , DependencyPin(nullptr) , ReferencerPin(nullptr)
23 Пустое тело функции.
```

<a id="sym-309713"></a>

## UEdGraphNode_PluginReference::GetIdentifier

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.cpp, строка 26 · function

```
FPluginIdentifier UEdGraphNode_PluginReference::GetIdentifier() const
```

AST · строки 26–29

```
28 Возвращает PluginIdentifier
```

<a id="sym-309714"></a>

## UEdGraphNode_PluginReference::SetupPluginReferenceNode

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.cpp, строка 31 · function

```
void UEdGraphNode_PluginReference::SetupPluginReferenceNode(const FIntPoint & InNodeLoc,const FPluginIdentifier InPluginIdentifier,const TSharedPtr<const IPlugin> & InPlugin,bool bInAllowThumbnail,bool bInIsADuplicate)
```

AST · строки 31–56

```
33 Записывает в NodePosX значение InNodeLoc.X
34 Записывает в NodePosY значение InNodeLoc.Y
36 Записывает в AssetBrush значение FSlateIcon(FName("PluginStyle"), "Plugins.TabIcon")
38 Записывает в PluginIdentifier значение InPluginIdentifier
40 Если (InPlugin.IsValid())
42   Записывает в NodeTitle значение FText::FromString(InPlugin->GetFriendlyName())
43   Записывает в bIsEnginePlugin значение (InPlugin->GetType() == EPluginType::Engine) ? true : false
45 Иначе
47   Записывает в NodeTitle значение FText::Format(LOCTEXT("Title_PluginNotFound", "{0} **Plugin Not Found**"), FText::FromName(InPluginIdentifier.Name))
50 Записывает в bAllowThumbnail значение bInAllowThumbnail
51 Записывает в bIsADuplicate значение bInIsADuplicate
53 Записывает в CachedPlugin значение InPlugin
55 Вызывает AllocateDefaultPins()
```

<a id="sym-309715"></a>

## UEdGraphNode_PluginReference::AllowsThumbnail

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.cpp, строка 58 · function

```
bool UEdGraphNode_PluginReference::AllowsThumbnail() const
```

AST · строки 58–61

```
60 Возвращает bAllowThumbnail
```

<a id="sym-309716"></a>

## UEdGraphNode_PluginReference::GetPlugin

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.cpp, строка 63 · function

```
TSharedPtr<const IPlugin> UEdGraphNode_PluginReference::GetPlugin() const
```

AST · строки 63–66

```
65 Возвращает CachedPlugin
```

<a id="sym-309717"></a>

## UEdGraphNode_PluginReference::GetPluginReferenceViewerGraph

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.cpp, строка 68 · function

```
UEdGraph_PluginReferenceViewer * UEdGraphNode_PluginReference::GetPluginReferenceViewerGraph() const
```

AST · строки 68–71

```
70 Возвращает Cast<UEdGraph_PluginReferenceViewer>(GetGraph())
```

<a id="sym-309718"></a>

## UEdGraphNode_PluginReference::AddReferencer

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.cpp, строка 73 · function

```
void UEdGraphNode_PluginReference::AddReferencer(UEdGraphNode_PluginReference * ReferencerNode)
```

AST · строки 73–83

```
75 Объявляет — UEdGraphPin* ReferencerDependencyPin = ReferencerNode->GetDependencyPin();
77 Если (ensure(ReferencerDependencyPin))
79   Записывает в ReferencerDependencyPin->bHidden значение false
80   Записывает в ReferencerPin->bHidden значение false
81   Вызывает ReferencerPin->MakeLinkTo(ReferencerDependencyPin)
```

<a id="sym-309719"></a>

## UEdGraphNode_PluginReference::AllocateDefaultPins

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.cpp, строка 85 · function

```
void UEdGraphNode_PluginReference::AllocateDefaultPins()
```

AST · строки 85–95

```
87 Записывает в ReferencerPin значение CreatePin(EEdGraphPinDirection::EGPD_Input, NAME_None, NAME_None)
88 Записывает в DependencyPin значение CreatePin(EEdGraphPinDirection::EGPD_Output, NAME_None, NAME_None)
90 Записывает в ReferencerPin->bHidden значение true
91 Объявляет — FName PassiveName = PluginReferencePinUtil::GetName(EPluginReferencePinCategory::LinkEndPassive);
92 Записывает в ReferencerPin->PinType.PinCategory значение PassiveName
93 Записывает в DependencyPin->bHidden значение true
94 Записывает в DependencyPin->PinType.PinCategory значение PassiveName
```

<a id="sym-309720"></a>

## UEdGraphNode_PluginReference::GetIconAndTint

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.cpp, строка 97 · function

```
FSlateIcon UEdGraphNode_PluginReference::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 97–101

```
99 Записывает в OutColor значение FLinearColor::White
100 Возвращает AssetBrush
```

<a id="sym-309721"></a>

## UEdGraphNode_PluginReference::GetNodeTitle

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.cpp, строка 103 · function

```
FText UEdGraphNode_PluginReference::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 103–106

```
105 Возвращает NodeTitle
```

<a id="sym-309722"></a>

## UEdGraphNode_PluginReference::GetNodeTitleColor

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.cpp, строка 108 · function

```
FLinearColor UEdGraphNode_PluginReference::GetNodeTitleColor() const
```

AST · строки 108–125

```
110 Если (CachedPlugin.IsValid())
112   Если (bIsEnginePlugin)
114     Возвращает FLinearColor(0.55f, 0.55f, 0.55f)
116   Иначе
118     Возвращает FLinearColor(0.0f, 0.42f, 1.0f)
121 Иначе
123   Возвращает FLinearColor(0.55f, 0.55f, 0.55f)
```

<a id="sym-309723"></a>

## UEdGraphNode_PluginReference::GetTooltipText

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.cpp, строка 127 · function

```
FText UEdGraphNode_PluginReference::GetTooltipText() const
```

AST · строки 127–139

```
129 Если (CachedPlugin.IsValid())
131   Объявляет — FString TooltipText = CachedPlugin->GetBaseDir();
132   Вызывает FPaths::MakePathRelativeTo(TooltipText, *FPaths::RootDir())
133   Возвращает FText::FromString(TooltipText)
135 Иначе
137   Возвращает LOCTEXT("Tooltip_PluginNotFound", "Plugin not found!")
```

<a id="sym-309724"></a>

## UEdGraphNode_PluginReference::GetDependencyPin

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.cpp, строка 141 · function

```
UEdGraphPin * UEdGraphNode_PluginReference::GetDependencyPin()
```

AST · строки 141–144

```
143 Возвращает DependencyPin
```

<a id="sym-309725"></a>

## UEdGraphNode_PluginReference::GetReferencerPin

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.cpp, строка 146 · function

```
UEdGraphPin * UEdGraphNode_PluginReference::GetReferencerPin()
```

AST · строки 146–149

```
148 Возвращает ReferencerPin
```

<a id="sym-309726"></a>

## UEdGraphNode_PluginReference::GetIdentifier

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.h, строка 21 · prototype

```
FPluginIdentifier UEdGraphNode_PluginReference::GetIdentifier() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309713)

<a id="sym-309727"></a>

## UEdGraphNode_PluginReference::SetupPluginReferenceNode

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.h, строка 23 · prototype

```
void UEdGraphNode_PluginReference::SetupPluginReferenceNode(const FIntPoint & InNodeLoc,const FPluginIdentifier InPluginIdentifier,const TSharedPtr<const IPlugin> & InPlugin,bool bInAllowThumbnail,bool bInIsADuplicate)
```

[Разбор связанной реализации](symbols-0310.md#sym-309714)

<a id="sym-309728"></a>

## UEdGraphNode_PluginReference::AllowsThumbnail

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.h, строка 25 · prototype

```
bool UEdGraphNode_PluginReference::AllowsThumbnail() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309715)

<a id="sym-309729"></a>

## UEdGraphNode_PluginReference::IsADuplicate

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.h, строка 26 · function

```
bool UEdGraphNode_PluginReference::IsADuplicate() const
```

AST · строки 26–26

```
26 Возвращает bIsADuplicate
```

<a id="sym-309730"></a>

## UEdGraphNode_PluginReference::GetPlugin

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.h, строка 28 · prototype

```
TSharedPtr<const IPlugin> UEdGraphNode_PluginReference::GetPlugin() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309716)

<a id="sym-309731"></a>

## UEdGraphNode_PluginReference::GetPluginReferenceViewerGraph

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.h, строка 31 · prototype

```
UEdGraph_PluginReferenceViewer * UEdGraphNode_PluginReference::GetPluginReferenceViewerGraph() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309717)

Комментарий исходника

```
Returns our owning graph
```

<a id="sym-309732"></a>

## UEdGraphNode_PluginReference::AddReferencer

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.h, строка 32 · prototype

```
void UEdGraphNode_PluginReference::AddReferencer(UEdGraphNode_PluginReference * ReferencerNode)
```

[Разбор связанной реализации](symbols-0310.md#sym-309718)

<a id="sym-309733"></a>

## UEdGraphNode_PluginReference::AllocateDefaultPins

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.h, строка 35 · prototype

```
void UEdGraphNode_PluginReference::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0310.md#sym-309719)

Комментарий исходника

```
UEdGraphNode implementation
```

<a id="sym-309734"></a>

## UEdGraphNode_PluginReference::GetIconAndTint

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.h, строка 36 · prototype

```
FSlateIcon UEdGraphNode_PluginReference::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0310.md#sym-309720)

<a id="sym-309735"></a>

## UEdGraphNode_PluginReference::GetNodeTitle

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.h, строка 37 · prototype

```
FText UEdGraphNode_PluginReference::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0310.md#sym-309721)

<a id="sym-309736"></a>

## UEdGraphNode_PluginReference::GetNodeTitleColor

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.h, строка 38 · prototype

```
FLinearColor UEdGraphNode_PluginReference::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309722)

<a id="sym-309737"></a>

## UEdGraphNode_PluginReference::GetTooltipText

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.h, строка 39 · prototype

```
FText UEdGraphNode_PluginReference::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309723)

<a id="sym-309738"></a>

## UEdGraphNode_PluginReference::ShowPaletteIconOnNode

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.h, строка 40 · function

```
bool UEdGraphNode_PluginReference::ShowPaletteIconOnNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-309739"></a>

## UEdGraphNode_PluginReference::GetDependencyPin

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.h, строка 43 · prototype

```
UEdGraphPin * UEdGraphNode_PluginReference::GetDependencyPin()
```

[Разбор связанной реализации](symbols-0310.md#sym-309724)

<a id="sym-309740"></a>

## UEdGraphNode_PluginReference::GetReferencerPin

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraphNode_PluginReference.h, строка 44 · prototype

```
UEdGraphPin * UEdGraphNode_PluginReference::GetReferencerPin()
```

[Разбор связанной реализации](symbols-0310.md#sym-309725)

<a id="sym-309741"></a>

## UE::PluginReferenceViewer::Private::ExceedsMaxSearchDepth

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 20 · function

```
bool UE::PluginReferenceViewer::Private::ExceedsMaxSearchDepth(int32 CurrentDepth,int32 MaxDepth)
```

AST · строки 20–28

```
22 Объявляет — const bool bIsWithinDepthLimits = MaxDepth > 0 && CurrentDepth < MaxDepth;
23 Если (!bIsWithinDepthLimits)
25   Возвращает true
27 Возвращает false
```

<a id="sym-309742"></a>

## UE::PluginReferenceViewer::Private::FindPluginAssetReferences

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 30 · function

```
void UE::PluginReferenceViewer::Private::FindPluginAssetReferences(const TSharedPtr<IPlugin> & ParentPlugin,const TSharedPtr<IPlugin> & ChildPlugin,TArray<FAssetIdentifier> & OutAssetIdentifiers)
```

AST · строки 30–70

```
32 Если (!ParentPlugin.IsValid() || !ChildPlugin.IsValid())
34   Завершает вызов без значения
37 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
39 Объявляет — const FString ChildMountedAssetPath = ChildPlugin->GetMountedAssetPath();
41 Объявляет — FARFilter Filter;
42 Записывает в Filter.bRecursivePaths значение true
43 Вызывает Filter.PackagePaths.Add(FName(ParentPlugin->GetMountedAssetPath()))
45 Объявляет — TArray<FAssetData> AssetsInPlugin;
46 Вызывает AssetRegistry.GetAssets(Filter, AssetsInPlugin)
49 Объявляет — TArray<FAssetDependency> AssetDependencies;
50 Объявляет — FString AssetPath;
52 Перебор — for (const FAssetData& AssetData : AssetsInPlugin)
54   Объявляет — const FAssetIdentifier AssetIdentifier(AssetData.PackageName);
56   Вызывает AssetDependencies.Empty()
57   Вызывает AssetRegistry.GetDependencies(AssetIdentifier, AssetDependencies)
59   Перебор — for (const FAssetDependency& AssetDependency : AssetDependencies)
61     Вызывает AssetDependency.AssetId.PackageName.ToString(AssetPath)
63     Если (AssetPath.StartsWith(ChildMountedAssetPath))
65       Вызывает OutAssetIdentifiers.Add(AssetIdentifier)
66       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-309743"></a>

## UE::PluginReferenceViewer::Private::GetPluginAssets

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 72 · function

```
void UE::PluginReferenceViewer::Private::GetPluginAssets(const TSharedPtr<IPlugin> & Plugin,TArray<FAssetIdentifier> & OutAssetIdentifiers)
```

AST · строки 72–94

```
74 Если (!Plugin.IsValid())
76   Завершает вызов без значения
79 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
81 Объявляет — FARFilter Filter;
82 Записывает в Filter.bRecursivePaths значение true
83 Вызывает Filter.PackagePaths.Add(FName(Plugin->GetMountedAssetPath()))
85 Объявляет — TArray<FAssetData> AssetsInPlugin;
86 Вызывает AssetRegistry.GetAssets(Filter, AssetsInPlugin)
88 Вызывает OutAssetIdentifiers.Reserve(AssetsInPlugin.Num())
90 Цикл — for (int32 Index = 0; Index < AssetsInPlugin.Num(); ++Index)
92   Вызывает OutAssetIdentifiers.Add(FAssetIdentifier(AssetsInPlugin[Index].PackageName))
```

<a id="sym-309744"></a>

## UE::PluginReferenceViewer::Private::GetSizeOfPlugin

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 96 · function

```
uint64 UE::PluginReferenceViewer::Private::GetSizeOfPlugin(const TSharedPtr<IPlugin> Plugin)
```

AST · строки 96–120

```
98 Если (!Plugin.IsValid())
100   Возвращает 0
103 Объявляет — uint64 Size = 0;
104 Объявляет — TArray<FAssetData> PluginAssets;
106 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
109 Вызывает AssetRegistry.GetAssetsByPath(FName(Plugin->GetMountedAssetPath()), PluginAssets, true, true)
111 Перебор — for (const FAssetData& PluginAsset : PluginAssets)
113   Если (TOptional<FAssetPackageData> PackageData = AssetRegistry.GetAssetPackageDataCopy(PluginAsset.PackageName))
115     Обновляет Size операцией += с PackageData->DiskSize
119 Возвращает Size
```

<a id="sym-309745"></a>

## FPluginReferenceNodeInfo::FPluginReferenceNodeInfo

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 124 · function

```
FPluginReferenceNodeInfo::FPluginReferenceNodeInfo(const FPluginIdentifier & InIdentifier,bool bInReferencers)
```

AST · строки 124–130

```
125 Инициализирует — : Identifier(InIdentifier) , bReferencers(bInReferencers) , ChildProvisionSize(0)
128 Пустое тело функции.
```

<a id="sym-309746"></a>

## FPluginReferenceNodeInfo::IsFirstParent

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 132 · function

```
bool FPluginReferenceNodeInfo::IsFirstParent(const FPluginIdentifier & InParentId) const
```

AST · строки 132–135

```
134 Возвращает Parents.IsEmpty() || Parents[0] == InParentId
```

<a id="sym-309747"></a>

## FPluginReferenceNodeInfo::ProvisionSize

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 137 · function

```
int32 FPluginReferenceNodeInfo::ProvisionSize(const FPluginIdentifier & InParentId) const
```

AST · строки 137–140

```
139 Возвращает IsFirstParent(InParentId) ? ChildProvisionSize : 1
```

<a id="sym-309748"></a>

## UEdGraph_PluginReferenceViewer::UEdGraph_PluginReferenceViewer

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 143 · function

```
UEdGraph_PluginReferenceViewer::UEdGraph_PluginReferenceViewer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 143–148

```
144 Инициализирует — : Super(ObjectInitializer) , bAdvancedInfoLoaded(false)
146 Пустое тело функции.
```

<a id="sym-309749"></a>

## UEdGraph_PluginReferenceViewer::SetGraphRoot

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 150 · function

```
void UEdGraph_PluginReferenceViewer::SetGraphRoot(const TArray<FPluginIdentifier> & GraphRootIdentifiers,const FIntPoint & GraphRootOrigin)
```

AST · строки 150–154

```
152 Записывает в CurrentGraphRootIdentifiers значение GraphRootIdentifiers
153 Записывает в CurrentGraphRootOrigin значение GraphRootOrigin
```

<a id="sym-309750"></a>

## UEdGraph_PluginReferenceViewer::GetCurrentGraphRootIdentifiers

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 156 · function

```
const TArray<FPluginIdentifier> & UEdGraph_PluginReferenceViewer::GetCurrentGraphRootIdentifiers() const
```

Границы Ctags · строки 156–159

```
158 Возвращает CurrentGraphRootIdentifiers
```

<a id="sym-309751"></a>

## UEdGraph_PluginReferenceViewer::FindAssetReferencesAcrossPlugins

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 161 · function

```
void UEdGraph_PluginReferenceViewer::FindAssetReferencesAcrossPlugins(const FPluginIdentifier & From,const FPluginIdentifier & To,TArray<FAssetIdentifier> & OutAssetIdentifiers)
```

AST · строки 161–167

```
163 Объявляет — const TSharedPtr<IPlugin> FromPlugin = PluginMap.FindRef(From);
164 Объявляет — const TSharedPtr<IPlugin> ToPlugin = PluginMap.FindRef(To);
166 Вызывает UE::PluginReferenceViewer::Private::FindPluginAssetReferences(FromPlugin, ToPlugin, OutAssetIdentifiers)
```

<a id="sym-309752"></a>

## UEdGraph_PluginReferenceViewer::GetPluginAssets

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 169 · function

```
void UEdGraph_PluginReferenceViewer::GetPluginAssets(const FPluginIdentifier & Plugin,TArray<FAssetIdentifier> & OutAssetIdentifiers)
```

AST · строки 169–174

```
171 Объявляет — const TSharedPtr<IPlugin> ForPlugin = PluginMap.FindRef(Plugin);
173 Вызывает UE::PluginReferenceViewer::Private::GetPluginAssets(ForPlugin, OutAssetIdentifiers)
```

<a id="sym-309753"></a>

## UEdGraph_PluginReferenceViewer::GetPluginStats

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 176 · function

```
const FPluginStats & UEdGraph_PluginReferenceViewer::GetPluginStats(const FPluginIdentifier & Plugin)
```

Возвращает результат StatsMap.FindChecked с аргументами Plugin. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 176–179

```
178 Возвращает StatsMap.FindChecked(Plugin)
```

<a id="sym-309754"></a>

## UEdGraph_PluginReferenceViewer::CachePluginDependencies

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 181 · function

```
void UEdGraph_PluginReferenceViewer::CachePluginDependencies(const TArray<TSharedRef<IPlugin>> & Plugins)
```

AST · строки 181–237

```
183 Вызывает PluginMap.Empty()
185 Перебор — for (const TSharedRef<IPlugin>& Plugin : Plugins)
187   Вызывает PluginMap.Add(FPluginIdentifier::FromString(Plugin->GetName()), Plugin)
190 Операция — struct FDependencyNodeBuilder { TMap<FPluginIdentifier, TUniquePtr<FPluginDependsNode>>& Nodes; FDependencyNodeBuilder(TMap<FPluginIdentifier, TUniquePtr<FPluginDependsNode>>& InNodes) : Nodes(InNodes) { Nodes.Empty(); } void ProcessPlugins(const TArray<TSharedRef<IPlugin>>& Plugins) { for (const TSharedRef<IPlugin>& Plugin : Plugins) { FPluginIdentifier NewPluginIdentifier = FPluginIdentifier::FromString(Plugin->GetName()); Nodes.Add(NewPluginIdentifier, MakeUnique<FPluginDependsNode>(NewPluginIdentifier, /* bMissing */ false)); } for (const TSharedRef<IPlugin>& Plugin : Plugins) { FPluginDependsNode* ParentNode = Nodes.FindChecked(FName(Plugin->GetName())).Get(); const FPluginDescriptor& PluginDescriptor = Plugin->GetDescriptor(); for (const FPluginReferenceDescriptor& Item : PluginDescriptor.Plugins) { FPluginDependsNode* ChildNode = nullptr; TUniquePtr<FPluginDependsNode>* FoundNodePtr = Nodes.Find(FPluginIdentifier::FromString(Item.Name)); if (FoundNodePtr != nullptr) { ChildNode = FoundNodePtr->Get(); } else { FPluginIdentifier NewPluginIdentifier = FPluginIdentifier::FromString(Item.Name); ChildNode = Nodes.Add(NewPluginIdentifier, MakeUnique<FPluginDependsNode>(NewPluginIdentifier, /* bMissing */ true)).Get(); } ParentNode->Dependencies.Add(ChildNode); ChildNode->Referencers.Add(ParentNode); } } } }
235 Объявляет — FDependencyNodeBuilder DependencyNodeBuilder(CachedDependsNodes);
236 Вызывает DependencyNodeBuilder.ProcessPlugins(Plugins)
```

<a id="sym-309755"></a>

## UEdGraph_PluginReferenceViewer::CachePluginDependencies::FDependencyNodeBuilder::FDependencyNodeBuilder

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 194 · function

```
UEdGraph_PluginReferenceViewer::CachePluginDependencies::FDependencyNodeBuilder::FDependencyNodeBuilder(TMap<FPluginIdentifier,TUniquePtr<FPluginDependsNode>> & InNodes)
```

AST · строки 194–198

```
195 Инициализирует — : Nodes(InNodes)
197 Вызывает Nodes.Empty()
```

<a id="sym-309756"></a>

## UEdGraph_PluginReferenceViewer::CachePluginDependencies::FDependencyNodeBuilder::ProcessPlugins

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 200 · function

```
void UEdGraph_PluginReferenceViewer::CachePluginDependencies::FDependencyNodeBuilder::ProcessPlugins(const TArray<TSharedRef<IPlugin>> & Plugins)
```

AST · строки 200–231

```
202 Перебор — for (const TSharedRef<IPlugin>& Plugin : Plugins)
204   Объявляет — FPluginIdentifier NewPluginIdentifier = FPluginIdentifier::FromString(Plugin->GetName());
205   Вызывает Nodes.Add(NewPluginIdentifier, MakeUnique<FPluginDependsNode>(NewPluginIdentifier, /* bMissing */ false))
208 Перебор — for (const TSharedRef<IPlugin>& Plugin : Plugins)
210   Объявляет — FPluginDependsNode* ParentNode = Nodes.FindChecked(FName(Plugin->GetName())).Get();
212   Объявляет — const FPluginDescriptor& PluginDescriptor = Plugin->GetDescriptor();
213   Перебор — for (const FPluginReferenceDescriptor& Item : PluginDescriptor.Plugins)
215     Объявляет — FPluginDependsNode* ChildNode = nullptr;
216     Объявляет — TUniquePtr<FPluginDependsNode>* FoundNodePtr = Nodes.Find(FPluginIdentifier::FromString(Item.Name));
217     Если (FoundNodePtr != nullptr)
219       Записывает в ChildNode значение FoundNodePtr->Get()
221     Иначе
223       Объявляет — FPluginIdentifier NewPluginIdentifier = FPluginIdentifier::FromString(Item.Name);
224       Записывает в ChildNode значение Nodes.Add(NewPluginIdentifier, MakeUnique<FPluginDependsNode>(NewPluginIdentifier, /* bMissing */ true)).Get()
227     Вызывает ParentNode->Dependencies.Add(ChildNode)
228     Вызывает ChildNode->Referencers.Add(ParentNode)
```

<a id="sym-309757"></a>

## UEdGraph_PluginReferenceViewer::ConstructNodes

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 239 · function

```
UEdGraphNode_PluginReference * UEdGraph_PluginReferenceViewer::ConstructNodes(const TArray<FPluginIdentifier> & GraphRootIdentifiers,const FIntPoint & GraphRootOrigin)
```

AST · строки 239–274

```
241 Если (!GraphRootIdentifiers.IsEmpty())
243   Объявляет — const int32 SettingsReferencerMaxDepth = PluginReferenceViewer.Pin()->GetSearchReferencerDepthCount();
244   Объявляет — const int32 SettingsDependencyMaxDepth = PluginReferenceViewer.Pin()->GetSearchDependencyDepthCount();
246   Объявляет — TMap<FPluginIdentifier, FPluginReferenceNodeInfo> NewReferenceNodeInfos;
247   Перебор — for (const FPluginIdentifier& RootIdentifier : GraphRootIdentifiers)
249     Объявляет — FPluginReferenceNodeInfo& RootNodeInfo = NewReferenceNodeInfos.FindOrAdd(RootIdentifier, FPluginReferenceNodeInfo(RootIdentifier, true));
250     Вызывает RootNodeInfo.Parents.Emplace(NAME_None)
253   Вызывает RecursivelyPopulateNodeInfos(/* bReferencers */ true, GraphRootIdentifiers, NewReferenceNodeInfos, 0, SettingsReferencerMaxDepth)
255   Объявляет — TMap<FPluginIdentifier, FPluginReferenceNodeInfo> NewDependencyNodeInfos;
256   Перебор — for (const FPluginIdentifier& RootIdentifier : GraphRootIdentifiers)
258     Объявляет — FPluginReferenceNodeInfo& DRootNodeInfo = NewDependencyNodeInfos.FindOrAdd(RootIdentifier, FPluginReferenceNodeInfo(RootIdentifier, false));
259     Вызывает DRootNodeInfo.Parents.Emplace(NAME_None)
262   Вызывает RecursivelyPopulateNodeInfos(/* bReferencers */ false, GraphRootIdentifiers, NewDependencyNodeInfos, 0, SettingsDependencyMaxDepth)
264   Записывает в ReferencerNodeInfos значение NewReferenceNodeInfos
265   Записывает в DependencyNodeInfos значение NewDependencyNodeInfos
267 Иначе
269   Вызывает ReferencerNodeInfos.Empty()
270   Вызывает DependencyNodeInfos.Empty()
273 Возвращает RefilterGraph()
```

<a id="sym-309758"></a>

## UEdGraph_PluginReferenceViewer::LoadAdvancedPluginInfo

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 276 · function

```
void UEdGraph_PluginReferenceViewer::LoadAdvancedPluginInfo()
```

AST · строки 276–331

```
279 Если (bAdvancedInfoLoaded)
281   Завершает вызов без значения
285 Перебор — for (const TPair<FPluginIdentifier, TUniquePtr<FPluginDependsNode> >& CachedPair : CachedDependsNodes)
287   Вызывает StatsMap.Add(CachedPair.Key)
290 Объявляет — TArray<FPluginIdentifier> MapKeys;
291 Вызывает ReferencerNodeInfos.GenerateKeyArray(MapKeys)
295 Вызывает ParallelFor(MapKeys.Num(), [this, &MapKeys](int32 Index) { FPluginStats& Stats = StatsMap.FindChecked(MapKeys[Index]); Stats.Size = UE::PluginReferenceViewer::Private::GetSizeOfPlugin(PluginMap.FindRef(MapKeys[Index])); })
302 Вызывает MapKeys.Empty()
303 Вызывает DependencyNodeInfos.GenerateKeyArray(MapKeys)
305 Вызывает ParallelFor(MapKeys.Num(), [this, &MapKeys](int32 Index) { FPluginStats& Stats = StatsMap.FindChecked(MapKeys[Index]); Stats.Size = UE::PluginReferenceViewer::Private::GetSizeOfPlugin(PluginMap.FindRef(MapKeys[Index])); })
313 Перебор — for (TPair<FPluginIdentifier, TUniquePtr<FPluginDependsNode> >& CachedPair : CachedDependsNodes)
315   Объявляет — FPluginDependsNode* DependsNode = CachedPair.Value.Get();
317   Объявляет — FPluginStats& CurrentPluginStats = StatsMap.FindChecked(CachedPair.Key);
319   Записывает в CurrentPluginStats.Dependencies значение DependsNode->Dependencies.Num()
320   Записывает в CurrentPluginStats.Referencers значение DependsNode->Referencers.Num()
322   Записывает в CurrentPluginStats.SizeWithDependencies значение CurrentPluginStats.Size
324   Перебор — for (const FPluginDependsNode* Dependency : DependsNode->Dependencies)
326     Обновляет CurrentPluginStats.SizeWithDependencies операцией += с StatsMap.FindChecked(Dependency->Identifier).Size
330 Записывает в bAdvancedInfoLoaded значение true
```

<a id="sym-309759"></a>

## UEdGraph_PluginReferenceViewer::LoadAdvancedPluginInfo::__anon4dba71760102

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 297 · function

```
UEdGraph_PluginReferenceViewer::LoadAdvancedPluginInfo::__anon4dba71760102(int32 Index)
```

Лямбда AST · строки 297–300

```
296 Захват лямбды — [this, &MapKeys]
298 Объявляет — FPluginStats& Stats = StatsMap.FindChecked(MapKeys[Index]);
299 Записывает в Stats.Size значение UE::PluginReferenceViewer::Private::GetSizeOfPlugin(PluginMap.FindRef(MapKeys[Index]))
```

<a id="sym-309760"></a>

## UEdGraph_PluginReferenceViewer::LoadAdvancedPluginInfo::__anon4dba71760202

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 307 · function

```
UEdGraph_PluginReferenceViewer::LoadAdvancedPluginInfo::__anon4dba71760202(int32 Index)
```

Лямбда AST · строки 307–310

```
306 Захват лямбды — [this, &MapKeys]
308 Объявляет — FPluginStats& Stats = StatsMap.FindChecked(MapKeys[Index]);
309 Записывает в Stats.Size значение UE::PluginReferenceViewer::Private::GetSizeOfPlugin(PluginMap.FindRef(MapKeys[Index]))
```

<a id="sym-309761"></a>

## UEdGraph_PluginReferenceViewer::RecursivelyCreateNodes

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 333 · function

```
UEdGraphNode_PluginReference * UEdGraph_PluginReferenceViewer::RecursivelyCreateNodes(bool bInReferencers,const FPluginIdentifier & InPluginId,const FIntPoint & InNodeLoc,const FPluginIdentifier & InParentId,UEdGraphNode_PluginReference * InParentNode,TMap<FPluginIdentifier,FPluginReferenceNodeInfo> & InNodeInfos,int32 InCurrentDepth,int32 InMaxDepth,bool bIsRoot)
```

AST · строки 333–412

```
335 Вызывает check(InNodeInfos.Contains(InPluginId))
337 Объявляет — const FPluginReferenceNodeInfo& NodeInfo = InNodeInfos[InPluginId];
338 Объявляет — int32 NodeProvSize = 1;
340 Объявляет — UEdGraphNode_PluginReference* NewNode = nullptr;
341 Если (bIsRoot)
343   Записывает в NewNode значение InParentNode
344   Записывает в NodeProvSize значение NodeInfo.ProvisionSize(FPluginIdentifier(NAME_None))
346 Иначе
348   Объявляет — const bool bIsCompactMode = PluginReferenceViewer.Pin()->IsCompactModeChecked();
349   Объявляет — const bool bIsADuplicate = NodeInfo.Parents.Num() > 1;
351   Записывает в NewNode значение CreatePluginReferenceNode()
352   Вызывает NewNode->SetupPluginReferenceNode(InNodeLoc, NodeInfo.Identifier, PluginMap.FindRef(NodeInfo.Identifier), !bIsCompactMode, bIsADuplicate)
353   Записывает в NodeProvSize значение NodeInfo.ProvisionSize(InParentId)
356 Объявляет — const bool bIsCompactMode = PluginReferenceViewer.Pin()->IsCompactModeChecked();
357 Объявляет — const bool bShowDuplicates = PluginReferenceViewer.Pin()->IsShowDuplicatesChecked();
359 Объявляет — bool bIsFirstOccurance = bIsRoot || NodeInfo.IsFirstParent(InParentId);
360 Объявляет — FIntPoint ChildLoc = InNodeLoc;
361 Если (!UE::PluginReferenceViewer::Private::ExceedsMaxSearchDepth(InCurrentDepth, InMaxDepth) && bIsFirstOccurance)
364   Объявляет — const int32 ColumnWidth = bIsCompactMode ? 500 : 800;
365   Обновляет ChildLoc.X операцией += с bInReferencers ? -ColumnWidth : ColumnWidth
367   Объявляет — int32 NodeSizeY = bIsCompactMode ? 100 : 200;
368   Обновляет ChildLoc.Y операцией -= с (NodeProvSize - 1) * NodeSizeY * 0.5
370   Объявляет — int32 Breadth = 0;
371   Объявляет — int32 ChildIdx = 0;
372   Цикл — for (; ChildIdx < InNodeInfos[InPluginId].Children.Num(); ChildIdx++)
374     Объявляет — const TPair<FPluginIdentifier, EPluginReferencePinCategory>& Pair = InNodeInfos[InPluginId].Children[ChildIdx];
376     Объявляет — FPluginIdentifier ChildId = Pair.Key;
377     Объявляет — int32 ChildProvSize = 0;
378     Если (InNodeInfos[ChildId].IsFirstParent(InPluginId))
380       Записывает в ChildProvSize значение InNodeInfos[ChildId].ProvisionSize(InPluginId)
382     Иначе
382       Если (bShowDuplicates)
384         Записывает в ChildProvSize значение 1
388     Если (ChildProvSize > 0)
390       Обновляет ChildLoc.Y операцией += с (ChildProvSize - 1) * NodeSizeY * 0.5
392       Объявляет — UEdGraphNode_PluginReference* ChildNode = RecursivelyCreateNodes(bInReferencers, ChildId, ChildLoc, InPluginId, NewNode, InNodeInfos, InCurrentDepth + 1, InMaxDepth);
394       Если (bInReferencers)
396         Записывает в ChildNode->GetDependencyPin()->PinType.PinCategory значение PluginReferencePinUtil::GetName(Pair.Value)
397         Вызывает NewNode->AddReferencer(ChildNode)
399       Иначе
401         Записывает в ChildNode->GetReferencerPin()->PinType.PinCategory значение PluginReferencePinUtil::GetName(Pair.Value)
402         Вызывает ChildNode->AddReferencer(NewNode)
405       Обновляет ChildLoc.Y операцией += с NodeSizeY * (ChildProvSize + 1) * 0.5
406       Операция — Breadth++
411 Возвращает NewNode
```

<a id="sym-309762"></a>

## UEdGraph_PluginReferenceViewer::GetSortedLinks

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 414 · function

```
void UEdGraph_PluginReferenceViewer::GetSortedLinks(const TArray<FPluginIdentifier> & Identifiers,bool bReferencers,TMap<FPluginIdentifier,EPluginReferencePinCategory> & OutLinks) const
```

AST · строки 414–439

```
416 Объявляет — const bool bShowEnginePlugins = PluginReferenceViewer.Pin()->IsShowEnginePluginsChecked();
418 Объявляет — TArray<FPluginDependency> LinksToAsset;
420 Перебор — for (const FPluginIdentifier& PluginIdentifier : Identifiers)
422   Вызывает LinksToAsset.Reset()
423   Если (bReferencers)
425     Вызывает GetPluginReferencers(PluginIdentifier, LinksToAsset)
427   Иначе
429     Вызывает GetPluginDependencies(PluginIdentifier, LinksToAsset)
432   Перебор — for (const FPluginDependency& LinkToAsset : LinksToAsset)
434     Объявляет — EPluginReferencePinCategory& Category = OutLinks.FindOrAdd(LinkToAsset.Identifier, EPluginReferencePinCategory::LinkEndActive);
435     Обновляет Category операцией |= с LinkToAsset.bIsEnabled ? EPluginReferencePinCategory::LinkTypeEnabled : EPluginReferencePinCategory::LinkTypeNone
436     Обновляет Category операцией |= с LinkToAsset.bIsOptional ? EPluginReferencePinCategory::LinkTypeOptional : EPluginReferencePinCategory::LinkTypeNone
```

<a id="sym-309763"></a>

## UEdGraph_PluginReferenceViewer::RecursivelyPopulateNodeInfos

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 441 · function

```
void UEdGraph_PluginReferenceViewer::RecursivelyPopulateNodeInfos(bool bInReferencers,const TArray<FPluginIdentifier> & Identifiers,TMap<FPluginIdentifier,FPluginReferenceNodeInfo> & InNodeInfos,int32 InCurrentDepth,int32 InMaxDepth)
```

AST · строки 441–474

```
443 Вызывает check(Identifiers.Num() > 0)
444 Объявляет — int32 ProvisionSize = 0;
445 Объявляет — const FPluginIdentifier PluginId = Identifiers[0];
446 Если (!UE::PluginReferenceViewer::Private::ExceedsMaxSearchDepth(InCurrentDepth, InMaxDepth))
448   Объявляет — TMap<FPluginIdentifier, EPluginReferencePinCategory> ReferenceLinks;
449   Вызывает GetSortedLinks(Identifiers, bInReferencers, ReferenceLinks)
451   Вызывает InNodeInfos[PluginId].Children.Reserve(ReferenceLinks.Num())
452   Перебор — for (const TPair<FPluginIdentifier, EPluginReferencePinCategory>& Pair : ReferenceLinks)
454     Объявляет — FPluginIdentifier ChildId = Pair.Key;
455     Если (!InNodeInfos.Contains(ChildId))
457       Объявляет — FPluginReferenceNodeInfo& NewNodeInfo = InNodeInfos.FindOrAdd(ChildId, FPluginReferenceNodeInfo(ChildId, bInReferencers));
458       Вызывает InNodeInfos[ChildId].Parents.Emplace(PluginId)
459       Вызывает InNodeInfos[PluginId].Children.Emplace(Pair)
461       Вызывает RecursivelyPopulateNodeInfos(bInReferencers, { ChildId }, InNodeInfos, InCurrentDepth + 1, InMaxDepth)
462       Обновляет ProvisionSize операцией += с InNodeInfos[ChildId].ProvisionSize(PluginId)
464     Иначе
464       Если (!InNodeInfos[ChildId].Parents.Contains(PluginId))
466         Вызывает InNodeInfos[ChildId].Parents.Emplace(PluginId)
467         Вызывает InNodeInfos[PluginId].Children.Emplace(Pair)
468         Обновляет ProvisionSize операцией += с 1
473 Записывает в InNodeInfos[PluginId].ChildProvisionSize значение ProvisionSize > 0 ? ProvisionSize : 1
```

<a id="sym-309764"></a>

## UEdGraph_PluginReferenceViewer::RebuildGraph

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 476 · function

```
UEdGraphNode_PluginReference * UEdGraph_PluginReferenceViewer::RebuildGraph()
```

AST · строки 476–492

```
478 Вызывает RemoveAllNodes()
480 Объявляет — UEdGraphNode_PluginReference* NewRootNode = ConstructNodes(CurrentGraphRootIdentifiers, CurrentGraphRootOrigin);
482 Если (bAdvancedInfoLoaded)
485   Записывает в bAdvancedInfoLoaded значение false
487   Вызывает StatsMap.Empty()
488   Вызывает LoadAdvancedPluginInfo()
491 Возвращает NewRootNode
```

<a id="sym-309765"></a>

## UEdGraph_PluginReferenceViewer::RefilterGraph

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 494 · function

```
UEdGraphNode_PluginReference * UEdGraph_PluginReferenceViewer::RefilterGraph()
```

AST · строки 494–524

```
496 Вызывает RemoveAllNodes()
498 Объявляет — UEdGraphNode_PluginReference* RootNode = nullptr;
500 Если (CurrentGraphRootIdentifiers.Num() > 0 && (!ReferencerNodeInfos.IsEmpty() || !DependencyNodeInfos.IsEmpty()))
502   Объявляет — const TSharedPtr<const SPluginReferenceViewer> LocalPluginReferenceViewer = PluginReferenceViewer.Pin();
504   Объявляет — const bool bIsCompactMode = LocalPluginReferenceViewer->IsCompactModeChecked();
505   Объявляет — const int32 SettingsReferencerMaxDepth = LocalPluginReferenceViewer->GetSearchReferencerDepthCount();
506   Объявляет — const int32 SettingsDependencyMaxDepth = LocalPluginReferenceViewer->GetSearchDependencyDepthCount();
508   Объявляет — FPluginIdentifier FirstGraphRootIdentifier = CurrentGraphRootIdentifiers[0];
510   Объявляет — const FPluginReferenceNodeInfo& NodeInfo = ReferencerNodeInfos[FirstGraphRootIdentifier];
511   Записывает в RootNode значение CreatePluginReferenceNode()
512   Вызывает RootNode->SetupPluginReferenceNode(CurrentGraphRootOrigin, NodeInfo.Identifier, PluginMap.FindRef(NodeInfo.Identifier), !bIsCompactMode, false)
515   Вызывает RecursivelyFilterNodeInfos(FirstGraphRootIdentifier, ReferencerNodeInfos, 0, SettingsReferencerMaxDepth)
516   Вызывает RecursivelyCreateNodes(true, FirstGraphRootIdentifier, CurrentGraphRootOrigin, FirstGraphRootIdentifier, RootNode, ReferencerNodeInfos, 0, SettingsReferencerMaxDepth, /*bIsRoot*/ true)
519   Вызывает RecursivelyFilterNodeInfos(FirstGraphRootIdentifier, DependencyNodeInfos, 0, SettingsDependencyMaxDepth)
520   Вызывает RecursivelyCreateNodes(false, FirstGraphRootIdentifier, CurrentGraphRootOrigin, FirstGraphRootIdentifier, RootNode, DependencyNodeInfos, 0, SettingsDependencyMaxDepth, /*bIsRoot*/ true)
523 Возвращает RootNode
```

<a id="sym-309766"></a>

## UEdGraph_PluginReferenceViewer::RecursivelyFilterNodeInfos

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 526 · function

```
void UEdGraph_PluginReferenceViewer::RecursivelyFilterNodeInfos(const FPluginIdentifier & InPluginId,TMap<FPluginIdentifier,FPluginReferenceNodeInfo> & InNodeInfos,int32 InCurrentDepth,int32 InMaxDepth)
```

AST · строки 526–558

```
528 Объявляет — const bool bShowDuplicates = PluginReferenceViewer.Pin()->IsShowDuplicatesChecked();
531 Объявляет — int32 NewProvisionSize = 0;
533 Если (!UE::PluginReferenceViewer::Private::ExceedsMaxSearchDepth(InCurrentDepth, InMaxDepth))
535   Перебор — for (const TPair<FPluginIdentifier, EPluginReferencePinCategory>& Pair : InNodeInfos[InPluginId].Children)
537     Объявляет — FPluginIdentifier ChildId = Pair.Key;
539     Объявляет — int32 ChildProvSize = 0;
540     Если (InNodeInfos[ChildId].IsFirstParent(InPluginId))
542       Вызывает RecursivelyFilterNodeInfos(ChildId, InNodeInfos, InCurrentDepth + 1, InMaxDepth)
543       Записывает в ChildProvSize значение InNodeInfos[ChildId].ProvisionSize(InPluginId)
545     Иначе
545       Если (bShowDuplicates)
547         Записывает в ChildProvSize значение 1
550     Если (ChildProvSize > 0)
552       Обновляет NewProvisionSize операцией += с ChildProvSize
557 Записывает в InNodeInfos[InPluginId].ChildProvisionSize значение NewProvisionSize > 0 ? NewProvisionSize : 1
```

<a id="sym-309767"></a>

## UEdGraph_PluginReferenceViewer::CreatePluginReferenceNode

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 560 · function

```
UEdGraphNode_PluginReference * UEdGraph_PluginReferenceViewer::CreatePluginReferenceNode()
```

AST · строки 560–564

```
562 Объявляет — const bool bSelectNewNode = false;
563 Возвращает Cast<UEdGraphNode_PluginReference>(CreateNode(UEdGraphNode_PluginReference::StaticClass(), bSelectNewNode))
```

<a id="sym-309768"></a>

## UEdGraph_PluginReferenceViewer::RemoveAllNodes

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 566 · function

```
void UEdGraph_PluginReferenceViewer::RemoveAllNodes()
```

AST · строки 566–573

```
568 Объявляет — TArray<UEdGraphNode*> NodesToRemove = Nodes;
569 Цикл — for (int32 NodeIndex = 0; NodeIndex < NodesToRemove.Num(); ++NodeIndex)
571   Вызывает RemoveNode(NodesToRemove[NodeIndex])
```

<a id="sym-309769"></a>

## UEdGraph_PluginReferenceViewer::IsDependencyNode

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 575 · function

```
bool UEdGraph_PluginReferenceViewer::IsDependencyNode(const FPluginIdentifier & PluginIdentifier) const
```

Возвращает результат DependencyNodeInfos.Contains с аргументами PluginIdentifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 575–578

```
577 Возвращает DependencyNodeInfos.Contains(PluginIdentifier)
```

<a id="sym-309770"></a>

## UEdGraph_PluginReferenceViewer::IsReferencerNode

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 580 · function

```
bool UEdGraph_PluginReferenceViewer::IsReferencerNode(const FPluginIdentifier & PluginIdentifier) const
```

Возвращает результат ReferencerNodeInfos.Contains с аргументами PluginIdentifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 580–583

```
582 Возвращает ReferencerNodeInfos.Contains(PluginIdentifier)
```

<a id="sym-309771"></a>

## UEdGraph_PluginReferenceViewer::SetPluginReferenceViewer

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 585 · function

```
void UEdGraph_PluginReferenceViewer::SetPluginReferenceViewer(TSharedPtr<SPluginReferenceViewer> InViewer)
```

Выполняет присваивание PluginReferenceViewer из InViewer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 585–588

```
587 Записывает в PluginReferenceViewer значение InViewer
```

<a id="sym-309772"></a>

## UEdGraph_PluginReferenceViewer::GetPluginDependencies

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 590 · function

```
void UEdGraph_PluginReferenceViewer::GetPluginDependencies(const FPluginIdentifier & PluginIdentifier,TArray<FPluginDependency> & OutDependencies) const
```

AST · строки 590–625

```
592 Объявляет — const bool bShowEnginePlugins = PluginReferenceViewer.Pin()->IsShowEnginePluginsChecked();
593 Объявляет — const bool bShowOptionalPlugins = PluginReferenceViewer.Pin()->IsShowOptionalPluginsChecked();
595 Объявляет — const FPluginDependsNode* PluginNode = CachedDependsNodes.FindChecked(PluginIdentifier).Get();
596 Объявляет — const TSharedPtr<IPlugin> Plugin = PluginMap.FindRef(PluginNode->Identifier);
597 Если (!Plugin.IsValid())
599   Завершает вызов без значения
602 Цикл — for (int32 i = 0; i < PluginNode->Dependencies.Num(); ++i)
604   Объявляет — const FPluginDependsNode* ChildNode = PluginNode->Dependencies[i];
607   Если (const TSharedPtr<IPlugin> ChildPlugin = PluginMap.FindRef(ChildNode->Identifier))
609     Если (ChildPlugin->GetType() == EPluginType::Engine && !bShowEnginePlugins)
611       Переходит к следующей итерации — continue;
615   Объявляет — const FPluginReferenceDescriptor& ReferenceDescriptor = Plugin->GetDescriptor().Plugins[i];
616   Вызывает check(ReferenceDescriptor.Name == ChildNode->Identifier.Name.ToString())
618   Если (ReferenceDescriptor.bOptional && !bShowOptionalPlugins)
620     Переходит к следующей итерации — continue;
623   Вызывает OutDependencies.Add(FPluginDependency(ChildNode->Identifier, ReferenceDescriptor.bEnabled, ReferenceDescriptor.bOptional))
```

<a id="sym-309773"></a>

## UEdGraph_PluginReferenceViewer::GetPluginReferencers

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.cpp, строка 627 · function

```
void UEdGraph_PluginReferenceViewer::GetPluginReferencers(const FPluginIdentifier & PluginIdentifier,TArray<FPluginDependency> & OutReferencers) const
```

AST · строки 627–649

```
629 Объявляет — const FPluginDependsNode* PluginNode = CachedDependsNodes.FindChecked(PluginIdentifier).Get();
630 Перебор — for (const FPluginDependsNode* Referencer : PluginNode->Referencers)
632   Объявляет — const TSharedPtr<IPlugin> ReferencerPlugin = PluginMap.FindRef(Referencer->Identifier);
633   Если (!ReferencerPlugin.IsValid())
635     Переходит к следующей итерации — continue;
638   Объявляет — FPluginDependsNode* const* FoundDependency = Algo::Find(Referencer->Dependencies, PluginNode);
639   Вызывает checkf(FoundDependency, TEXT("Referencer mapping from %s to %s is not symmetric"), *Referencer->Identifier.ToString(), *PluginIdentifier.ToString())
642   Объявляет — int32 Index = FoundDependency - Referencer->Dependencies.GetData();
644   Объявляет — const FPluginReferenceDescriptor& ReferenceDescriptor = ReferencerPlugin->GetDescriptor().Plugins[Index];
645   Вызывает check(ReferenceDescriptor.Name == PluginNode->Identifier.Name.ToString())
647   Вызывает OutReferencers.Add(FPluginDependency(Referencer->Identifier, ReferenceDescriptor.bEnabled, ReferenceDescriptor.bOptional))
```

<a id="sym-309774"></a>

## FPluginIdentifier::FPluginIdentifier

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 20 · function

```
FPluginIdentifier::FPluginIdentifier()
```

AST · строки 20–23

```
21 Инициализирует — : Name(NAME_None)
22 Пустое тело функции.
```

<a id="sym-309775"></a>

## FPluginIdentifier::FPluginIdentifier

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 25 · function

```
FPluginIdentifier::FPluginIdentifier(FName InName)
```

AST · строки 25–28

```
26 Инициализирует — : Name(InName)
27 Пустое тело функции.
```

<a id="sym-309776"></a>

## operator ==

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 30 · function

```
bool operator ==(const FPluginIdentifier & A,const FPluginIdentifier & B)
```

Результат определяет оператор == для левого операнда A.Name и правого операнда B.Name.

AST · строки 30–33

```
32 Возвращает A.Name == B.Name
```

<a id="sym-309777"></a>

## GetTypeHash

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 35 · function

```
uint32 GetTypeHash(const FPluginIdentifier & Key)
```

Возвращает результат GetTypeHash с аргументами Key.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает GetTypeHash(Key.Name)
```

<a id="sym-309778"></a>

## FPluginIdentifier::IsValid

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 40 · function

```
bool FPluginIdentifier::IsValid() const
```

Результат определяет оператор != для левого операнда Name и правого операнда NAME_None.

AST · строки 40–43

```
42 Возвращает Name != NAME_None
```

<a id="sym-309779"></a>

## FPluginIdentifier::ToString

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 45 · function

```
FString FPluginIdentifier::ToString() const
```

Возвращает результат Name.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает Name.ToString()
```

<a id="sym-309780"></a>

## FPluginIdentifier::FromString

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 50 · function

```
FPluginIdentifier FPluginIdentifier::FromString(const FString & String)
```

AST · строки 50–53

```
52 Возвращает FPluginIdentifier(FName(String))
```

<a id="sym-309781"></a>

## FAssetStats::FAssetStats

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 59 · function

```
FAssetStats::FAssetStats()
```

AST · строки 59–61

```
59 Инициализирует — : References(0)
60 Пустое тело функции.
```

<a id="sym-309782"></a>

## FPluginDependsNode::FPluginDependsNode

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 78 · function

```
FPluginDependsNode::FPluginDependsNode(const FPluginIdentifier & InIdentifier,bool InMissing)
```

AST · строки 78–82

```
79 Инициализирует — : Identifier(InIdentifier) , bMissing(InMissing)
81 Пустое тело функции.
```

<a id="sym-309783"></a>

## FPluginReferenceNodeInfo::FPluginReferenceNodeInfo

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 100 · prototype

```
FPluginReferenceNodeInfo::FPluginReferenceNodeInfo(const FPluginIdentifier & InIdentifier,bool bInReferencers)
```

[Разбор связанной реализации](symbols-0310.md#sym-309745)

<a id="sym-309784"></a>

## FPluginReferenceNodeInfo::IsFirstParent

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 102 · prototype

```
bool FPluginReferenceNodeInfo::IsFirstParent(const FPluginIdentifier & InParentId) const
```

[Разбор связанной реализации](symbols-0310.md#sym-309746)

<a id="sym-309785"></a>

## FPluginReferenceNodeInfo::ProvisionSize

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 105 · prototype

```
int32 FPluginReferenceNodeInfo::ProvisionSize(const FPluginIdentifier & InParentId) const
```

[Разбор связанной реализации](symbols-0310.md#sym-309747)

Комментарий исходника

```
The Provision Size, or vertical spacing required for layout, for a given parent.
```

<a id="sym-309786"></a>

## UEdGraph_PluginReferenceViewer::CachePluginDependencies

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 117 · prototype

```
void UEdGraph_PluginReferenceViewer::CachePluginDependencies(const TArray<TSharedRef<IPlugin>> & Plugins)
```

[Разбор связанной реализации](symbols-0310.md#sym-309754)

<a id="sym-309787"></a>

## UEdGraph_PluginReferenceViewer::SetGraphRoot

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 120 · prototype

```
void UEdGraph_PluginReferenceViewer::SetGraphRoot(const TArray<FPluginIdentifier> & GraphRootIdentifiers,const FIntPoint & GraphRootOrigin=FIntPoint (ForceInitToZero))
```

[Разбор связанной реализации](symbols-0310.md#sym-309749)

Комментарий исходника

```
Set reference viewer to focus on these assets
```

<a id="sym-309788"></a>

## UEdGraph_PluginReferenceViewer::GetCurrentGraphRootIdentifiers

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 122 · prototype

```
const TArray<FPluginIdentifier> & UEdGraph_PluginReferenceViewer::GetCurrentGraphRootIdentifiers() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309750)

<a id="sym-309789"></a>

## UEdGraph_PluginReferenceViewer::FindAssetReferencesAcrossPlugins

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 130 · prototype

```
void UEdGraph_PluginReferenceViewer::FindAssetReferencesAcrossPlugins(const FPluginIdentifier & From,const FPluginIdentifier & To,TArray<FAssetIdentifier> & OutAssetIdentifiers)
```

[Разбор связанной реализации](symbols-0310.md#sym-309751)

Комментарий исходника

```
Finds all plugin assets that have dependencies on another plugins assets

@param From the plugin whose assets we want to find references from
@param To the plugin whose assets we want to find dependencies to
```

<a id="sym-309790"></a>

## UEdGraph_PluginReferenceViewer::GetPluginAssets

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 133 · prototype

```
void UEdGraph_PluginReferenceViewer::GetPluginAssets(const FPluginIdentifier & Plugin,TArray<FAssetIdentifier> & OutAssetIdentifiers)
```

[Разбор связанной реализации](symbols-0310.md#sym-309752)

Комментарий исходника

```
Finds all plugin assets
```

<a id="sym-309791"></a>

## UEdGraph_PluginReferenceViewer::GetPluginStats

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 135 · prototype

```
const FPluginStats & UEdGraph_PluginReferenceViewer::GetPluginStats(const FPluginIdentifier & Plugin)
```

[Разбор связанной реализации](symbols-0310.md#sym-309753)

<a id="sym-309792"></a>

## UEdGraph_PluginReferenceViewer::LoadAdvancedPluginInfo

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 137 · prototype

```
void UEdGraph_PluginReferenceViewer::LoadAdvancedPluginInfo()
```

[Разбор связанной реализации](symbols-0310.md#sym-309758)

<a id="sym-309793"></a>

## UEdGraph_PluginReferenceViewer::ConstructNodes

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 139 · prototype

```
UEdGraphNode_PluginReference * UEdGraph_PluginReferenceViewer::ConstructNodes(const TArray<FPluginIdentifier> & GraphRootIdentifiers,const FIntPoint & GraphRootOrigin)
```

[Разбор связанной реализации](symbols-0310.md#sym-309757)

<a id="sym-309794"></a>

## UEdGraph_PluginReferenceViewer::RecursivelyCreateNodes

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 141 · prototype

```
UEdGraphNode_PluginReference * UEdGraph_PluginReferenceViewer::RecursivelyCreateNodes(bool bInReferencers,const FPluginIdentifier & InPluginId,const FIntPoint & InNodeLoc,const FPluginIdentifier & InParentId,UEdGraphNode_PluginReference * InParentNode,TMap<FPluginIdentifier,FPluginReferenceNodeInfo> & InNodeInfos,int32 InCurrentDepth,int32 InMaxDepth,bool bIsRoot=false)
```

[Разбор связанной реализации](symbols-0310.md#sym-309761)

<a id="sym-309795"></a>

## UEdGraph_PluginReferenceViewer::RecursivelyPopulateNodeInfos

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 143 · prototype

```
void UEdGraph_PluginReferenceViewer::RecursivelyPopulateNodeInfos(bool bInReferencers,const TArray<FPluginIdentifier> & Identifiers,TMap<FPluginIdentifier,FPluginReferenceNodeInfo> & InNodeInfos,int32 InCurrentDepth,int32 InMaxDepth)
```

[Разбор связанной реализации](symbols-0310.md#sym-309763)

<a id="sym-309796"></a>

## UEdGraph_PluginReferenceViewer::RecursivelyFilterNodeInfos

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 145 · prototype

```
void UEdGraph_PluginReferenceViewer::RecursivelyFilterNodeInfos(const FPluginIdentifier & InPluginId,TMap<FPluginIdentifier,FPluginReferenceNodeInfo> & InNodeInfos,int32 InCurrentDepth,int32 InMaxDepth)
```

[Разбор связанной реализации](symbols-0310.md#sym-309766)

<a id="sym-309797"></a>

## UEdGraph_PluginReferenceViewer::GetSortedLinks

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 147 · prototype

```
void UEdGraph_PluginReferenceViewer::GetSortedLinks(const TArray<FPluginIdentifier> & Identifiers,bool bReferencers,TMap<FPluginIdentifier,EPluginReferencePinCategory> & OutLinks) const
```

[Разбор связанной реализации](symbols-0310.md#sym-309762)

<a id="sym-309798"></a>

## UEdGraph_PluginReferenceViewer::RebuildGraph

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 150 · prototype

```
UEdGraphNode_PluginReference * UEdGraph_PluginReferenceViewer::RebuildGraph()
```

[Разбор связанной реализации](symbols-0310.md#sym-309764)

Комментарий исходника

```
Force the graph to rebuild
```

<a id="sym-309799"></a>

## UEdGraph_PluginReferenceViewer::CreatePluginReferenceNode

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 152 · prototype

```
UEdGraphNode_PluginReference * UEdGraph_PluginReferenceViewer::CreatePluginReferenceNode()
```

[Разбор связанной реализации](symbols-0310.md#sym-309767)

<a id="sym-309800"></a>

## UEdGraph_PluginReferenceViewer::RemoveAllNodes

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 153 · prototype

```
void UEdGraph_PluginReferenceViewer::RemoveAllNodes()
```

[Разбор связанной реализации](symbols-0310.md#sym-309768)

<a id="sym-309801"></a>

## UEdGraph_PluginReferenceViewer::IsDependencyNode

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 156 · prototype

```
bool UEdGraph_PluginReferenceViewer::IsDependencyNode(const FPluginIdentifier & PluginIdentifier) const
```

[Разбор связанной реализации](symbols-0310.md#sym-309769)

Комментарий исходника

```
Returns true if the plugin is a dependency of the graph root plugin.
```

<a id="sym-309802"></a>

## UEdGraph_PluginReferenceViewer::IsReferencerNode

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 159 · prototype

```
bool UEdGraph_PluginReferenceViewer::IsReferencerNode(const FPluginIdentifier & PluginIdentifier) const
```

[Разбор связанной реализации](symbols-0310.md#sym-309770)

Комментарий исходника

```
Returns true if the plugin is a referencer of the graph root plugin.
```

<a id="sym-309803"></a>

## UEdGraph_PluginReferenceViewer::FPluginDependency::FPluginDependency

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 168 · function

```
UEdGraph_PluginReferenceViewer::FPluginDependency::FPluginDependency(FPluginIdentifier InIdentifier,bool bInIsEnabled,bool bInIsOptional)
```

AST · строки 168–173

```
169 Инициализирует — : Identifier(InIdentifier) , bIsEnabled(bInIsEnabled) , bIsOptional(bInIsOptional)
172 Пустое тело функции.
```

<a id="sym-309804"></a>

## UEdGraph_PluginReferenceViewer::SetPluginReferenceViewer

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 176 · prototype

```
void UEdGraph_PluginReferenceViewer::SetPluginReferenceViewer(TSharedPtr<SPluginReferenceViewer> InViewer)
```

[Разбор связанной реализации](symbols-0310.md#sym-309771)

<a id="sym-309805"></a>

## UEdGraph_PluginReferenceViewer::GetPluginDependencies

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 178 · prototype

```
void UEdGraph_PluginReferenceViewer::GetPluginDependencies(const FPluginIdentifier & PluginIdentifier,TArray<FPluginDependency> & OutDependencies) const
```

[Разбор связанной реализации](symbols-0310.md#sym-309772)

<a id="sym-309806"></a>

## UEdGraph_PluginReferenceViewer::GetPluginReferencers

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 179 · prototype

```
void UEdGraph_PluginReferenceViewer::GetPluginReferencers(const FPluginIdentifier & PluginIdentifier,TArray<FPluginDependency> & OutReferencers) const
```

[Разбор связанной реализации](symbols-0310.md#sym-309773)

<a id="sym-309807"></a>

## UEdGraph_PluginReferenceViewer::RefilterGraph

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/EdGraph_PluginReferenceViewer.h, строка 181 · prototype

```
UEdGraphNode_PluginReference * UEdGraph_PluginReferenceViewer::RefilterGraph()
```

[Разбор связанной реализации](symbols-0310.md#sym-309765)

<a id="sym-309808"></a>

## FPluginReferenceViewerHistoryManager::FPluginReferenceViewerHistoryManager

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.cpp, строка 6 · function

```
FPluginReferenceViewerHistoryManager::FPluginReferenceViewerHistoryManager()
```

AST · строки 6–10

```
8 Записывает в CurrentHistoryIndex значение 0
9 Записывает в MaxHistoryEntries значение 300
```

<a id="sym-309809"></a>

## FPluginReferenceViewerHistoryManager::SetOnApplyHistoryData

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.cpp, строка 12 · function

```
void FPluginReferenceViewerHistoryManager::SetOnApplyHistoryData(const FOnApplyHistoryData & InOnApplyHistoryData)
```

Выполняет присваивание OnApplyHistoryData из InOnApplyHistoryData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 12–15

```
14 Записывает в OnApplyHistoryData значение InOnApplyHistoryData
```

<a id="sym-309810"></a>

## FPluginReferenceViewerHistoryManager::SetOnUpdateHistoryData

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.cpp, строка 17 · function

```
void FPluginReferenceViewerHistoryManager::SetOnUpdateHistoryData(const FOnUpdateHistoryData & InOnUpdateHistoryData)
```

Выполняет присваивание OnUpdateHistoryData из InOnUpdateHistoryData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в OnUpdateHistoryData значение InOnUpdateHistoryData
```

<a id="sym-309811"></a>

## FPluginReferenceViewerHistoryManager::GoBack

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.cpp, строка 22 · function

```
bool FPluginReferenceViewerHistoryManager::GoBack()
```

AST · строки 22–39

```
24 Если ( CanGoBack() )
27   Вызывает UpdateCurrentHistoryData()
30   Операция — --CurrentHistoryIndex
33   Вызывает ApplyCurrentHistoryData()
35   Возвращает true
38 Возвращает false
```

<a id="sym-309812"></a>

## FPluginReferenceViewerHistoryManager::GoForward

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.cpp, строка 41 · function

```
bool FPluginReferenceViewerHistoryManager::GoForward()
```

AST · строки 41–58

```
43 Если ( CanGoForward() )
46   Вызывает UpdateCurrentHistoryData()
49   Операция — ++CurrentHistoryIndex
52   Вызывает ApplyCurrentHistoryData()
54   Возвращает true
57 Возвращает false
```

<a id="sym-309813"></a>

## FPluginReferenceViewerHistoryManager::AddHistoryData

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.cpp, строка 60 · function

```
void FPluginReferenceViewerHistoryManager::AddHistoryData()
```

AST · строки 60–93

```
62 Если (HistoryData.Num() == 0)
65   Вызывает HistoryData.Add(FPluginReferenceViewerHistoryData())
66   Записывает в CurrentHistoryIndex значение 0
68 Иначе
68   Если (CurrentHistoryIndex == HistoryData.Num() - 1)
71     Если (HistoryData.Num() == MaxHistoryEntries)
75       Вызывает HistoryData.RemoveAt(0)
77     Вызывает HistoryData.Add(FPluginReferenceViewerHistoryData())
79     Записывает в CurrentHistoryIndex значение HistoryData.Num() - 1
81   Иначе
85     Вызывает HistoryData.RemoveAt(CurrentHistoryIndex + 1, HistoryData.Num() - (CurrentHistoryIndex + 1))
86     Вызывает HistoryData.Add(FPluginReferenceViewerHistoryData())
88     Записывает в CurrentHistoryIndex значение HistoryData.Num() - 1
92 Вызывает UpdateCurrentHistoryData()
```

<a id="sym-309814"></a>

## FPluginReferenceViewerHistoryManager::UpdateHistoryData

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.cpp, строка 95 · function

```
void FPluginReferenceViewerHistoryManager::UpdateHistoryData()
```

Передаёт управление UpdateCurrentHistoryData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–99

```
98 Вызывает UpdateCurrentHistoryData()
```

<a id="sym-309815"></a>

## FPluginReferenceViewerHistoryManager::CanGoForward

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.cpp, строка 101 · function

```
bool FPluginReferenceViewerHistoryManager::CanGoForward() const
```

AST · строки 101–106

```
105 Возвращает HistoryData.Num() > 0 && CurrentHistoryIndex < HistoryData.Num() - 1
```

<a id="sym-309816"></a>

## FPluginReferenceViewerHistoryManager::CanGoBack

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.cpp, строка 108 · function

```
bool FPluginReferenceViewerHistoryManager::CanGoBack() const
```

AST · строки 108–113

```
112 Возвращает HistoryData.Num() > 0 && CurrentHistoryIndex > 0
```

<a id="sym-309817"></a>

## FPluginReferenceViewerHistoryManager::GetBackDesc

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.cpp, строка 115 · function

```
FText FPluginReferenceViewerHistoryManager::GetBackDesc() const
```

AST · строки 115–122

```
117 Если ( CanGoBack() )
119   Возвращает HistoryData[CurrentHistoryIndex - 1].HistoryDesc
121 Возвращает FText::GetEmpty()
```

<a id="sym-309818"></a>

## FPluginReferenceViewerHistoryManager::GetForwardDesc

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.cpp, строка 124 · function

```
FText FPluginReferenceViewerHistoryManager::GetForwardDesc() const
```

AST · строки 124–131

```
126 Если ( CanGoForward() )
128   Возвращает HistoryData[CurrentHistoryIndex + 1].HistoryDesc
130 Возвращает FText::GetEmpty()
```

<a id="sym-309819"></a>

## FPluginReferenceViewerHistoryManager::ApplyCurrentHistoryData

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.cpp, строка 133 · function

```
void FPluginReferenceViewerHistoryManager::ApplyCurrentHistoryData()
```

AST · строки 133–139

```
135 Если ( CurrentHistoryIndex >= 0 && CurrentHistoryIndex < HistoryData.Num())
137   Вызывает OnApplyHistoryData.ExecuteIfBound( HistoryData[CurrentHistoryIndex] )
```

<a id="sym-309820"></a>

## FPluginReferenceViewerHistoryManager::UpdateCurrentHistoryData

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.cpp, строка 141 · function

```
void FPluginReferenceViewerHistoryManager::UpdateCurrentHistoryData()
```

AST · строки 141–147

```
143 Если ( CurrentHistoryIndex >= 0 && CurrentHistoryIndex < HistoryData.Num())
145   Вызывает OnUpdateHistoryData.ExecuteIfBound( HistoryData[CurrentHistoryIndex] )
```

<a id="sym-309821"></a>

## FPluginReferenceViewerHistoryManager::ExecuteJumpToHistory

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.cpp, строка 149 · function

```
void FPluginReferenceViewerHistoryManager::ExecuteJumpToHistory(int32 HistoryIndex)
```

AST · строки 149–159

```
151 Если (HistoryIndex >= 0 && HistoryIndex < HistoryData.Num())
154   Записывает в CurrentHistoryIndex значение HistoryIndex
157   Вызывает ApplyCurrentHistoryData()
```

<a id="sym-309822"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.h, строка 22 · prototype

```
DECLARE_DELEGATE_OneParam(FOnApplyHistoryData,const FPluginReferenceViewerHistoryData &)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnApplyHistoryData,const FPluginReferenceViewerHistoryData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-309823"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.h, строка 25 · prototype

```
DECLARE_DELEGATE_OneParam(FOnUpdateHistoryData,FPluginReferenceViewerHistoryData &)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUpdateHistoryData,FPluginReferenceViewerHistoryData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-309824"></a>

## FPluginReferenceViewerHistoryManager::FPluginReferenceViewerHistoryManager

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.h, строка 32 · prototype

```
FPluginReferenceViewerHistoryManager::FPluginReferenceViewerHistoryManager()
```

[Разбор связанной реализации](symbols-0310.md#sym-309808)

Комментарий исходника

```
Constructor
```

<a id="sym-309825"></a>

## FPluginReferenceViewerHistoryManager::SetOnApplyHistoryData

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.h, строка 35 · prototype

```
void FPluginReferenceViewerHistoryManager::SetOnApplyHistoryData(const FOnApplyHistoryData & InOnApplyHistoryData)
```

[Разбор связанной реализации](symbols-0310.md#sym-309809)

Комментарий исходника

```
Set the delegate for applying history data
```

<a id="sym-309826"></a>

## FPluginReferenceViewerHistoryManager::SetOnUpdateHistoryData

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.h, строка 38 · prototype

```
void FPluginReferenceViewerHistoryManager::SetOnUpdateHistoryData(const FOnUpdateHistoryData & InOnUpdateHistoryData)
```

[Разбор связанной реализации](symbols-0310.md#sym-309810)

Комментарий исходника

```
Set the delegate for updating history data
```

<a id="sym-309827"></a>

## FPluginReferenceViewerHistoryManager::GoBack

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.h, строка 41 · prototype

```
bool FPluginReferenceViewerHistoryManager::GoBack()
```

[Разбор связанной реализации](symbols-0310.md#sym-309811)

Комментарий исходника

```
Goes back one history snapshot and returns the history data at that snapshot
```

<a id="sym-309828"></a>

## FPluginReferenceViewerHistoryManager::GoForward

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.h, строка 44 · prototype

```
bool FPluginReferenceViewerHistoryManager::GoForward()
```

[Разбор связанной реализации](symbols-0310.md#sym-309812)

Комментарий исходника

```
Goes forward one history snapshot and returns the history data at that snapshot
```

<a id="sym-309829"></a>

## FPluginReferenceViewerHistoryManager::AddHistoryData

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.h, строка 47 · prototype

```
void FPluginReferenceViewerHistoryManager::AddHistoryData()
```

[Разбор связанной реализации](symbols-0310.md#sym-309813)

Комментарий исходника

```
Stores new history data.  Called when creating a history snapshot
```

<a id="sym-309830"></a>

## FPluginReferenceViewerHistoryManager::UpdateHistoryData

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.h, строка 50 · prototype

```
void FPluginReferenceViewerHistoryManager::UpdateHistoryData()
```

[Разбор связанной реализации](symbols-0310.md#sym-309814)

Комментарий исходника

```
Triggers an update for the current history data. This is typically done right before changing the history.
```

<a id="sym-309831"></a>

## FPluginReferenceViewerHistoryManager::CanGoForward

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.h, строка 53 · prototype

```
bool FPluginReferenceViewerHistoryManager::CanGoForward() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309815)

Комментарий исходника

```
Determines if a user can go forward in history
```

<a id="sym-309832"></a>

## FPluginReferenceViewerHistoryManager::CanGoBack

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.h, строка 56 · prototype

```
bool FPluginReferenceViewerHistoryManager::CanGoBack() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309816)

Комментарий исходника

```
Determines if a user can go back in history
```

<a id="sym-309833"></a>

## FPluginReferenceViewerHistoryManager::GetBackDesc

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.h, строка 59 · prototype

```
FText FPluginReferenceViewerHistoryManager::GetBackDesc() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309817)

Комментарий исходника

```
Gets the description of the previous history entry
```

<a id="sym-309834"></a>

## FPluginReferenceViewerHistoryManager::GetForwardDesc

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.h, строка 62 · prototype

```
FText FPluginReferenceViewerHistoryManager::GetForwardDesc() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309818)

Комментарий исходника

```
Gets the description of the next history entry
```

<a id="sym-309835"></a>

## FPluginReferenceViewerHistoryManager::ApplyCurrentHistoryData

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.h, строка 66 · prototype

```
void FPluginReferenceViewerHistoryManager::ApplyCurrentHistoryData()
```

[Разбор связанной реализации](symbols-0310.md#sym-309819)

Комментарий исходника

```
Notifies the owner to update to the state described by the current history data
```

<a id="sym-309836"></a>

## FPluginReferenceViewerHistoryManager::UpdateCurrentHistoryData

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.h, строка 69 · prototype

```
void FPluginReferenceViewerHistoryManager::UpdateCurrentHistoryData()
```

[Разбор связанной реализации](symbols-0310.md#sym-309820)

Комментарий исходника

```
Notifies the owner to update the current history data
```

<a id="sym-309837"></a>

## FPluginReferenceViewerHistoryManager::ExecuteJumpToHistory

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/HistoryManager.h, строка 72 · prototype

```
void FPluginReferenceViewerHistoryManager::ExecuteJumpToHistory(int32 HistoryIndex)
```

[Разбор связанной реализации](symbols-0310.md#sym-309821)

Комментарий исходника

```
Handler for when a history item is chosen in the GetAvailableHistroyMenuItems list
```

<a id="sym-309838"></a>

## PluginReferencePinUtil::ParseDependencyPinCategory

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferencePinCategory.cpp, строка 21 · function

```
EPluginReferencePinCategory PluginReferencePinUtil::ParseDependencyPinCategory(FName PinCategory)
```

AST · строки 21–43

```
23 Если (PinCategory == PluginDependencyPinCategory::NameHardOptional)
25   Возвращает EPluginReferencePinCategory::LinkEndActive | EPluginReferencePinCategory::LinkTypeEnabled | EPluginReferencePinCategory::LinkTypeOptional
27 Иначе
27   Если (PinCategory == PluginDependencyPinCategory::NameHard)
29     Возвращает EPluginReferencePinCategory::LinkEndActive | EPluginReferencePinCategory::LinkTypeEnabled
31   Иначе
31     Если (PinCategory == PluginDependencyPinCategory::NameSoftOptional)
33       Возвращает EPluginReferencePinCategory::LinkEndActive | EPluginReferencePinCategory::LinkTypeOptional
35     Иначе
35       Если (PinCategory == PluginDependencyPinCategory::NameSoft)
37         Возвращает EPluginReferencePinCategory::LinkEndActive
39       Иначе
41         Возвращает EPluginReferencePinCategory::LinkEndPassive
```

<a id="sym-309839"></a>

## PluginReferencePinUtil::GetName

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferencePinCategory.cpp, строка 45 · function

```
FName PluginReferencePinUtil::GetName(EPluginReferencePinCategory Category)
```

AST · строки 45–65

```
47 Если ((Category & EPluginReferencePinCategory::LinkEndMask) == EPluginReferencePinCategory::LinkEndPassive)
49   Возвращает PluginDependencyPinCategory::NamePassive
51 Иначе
53   Выбор ветви — switch (Category & EPluginReferencePinCategory::LinkTypeMask)
55     Ветка EPluginReferencePinCategory::LinkTypeEnabled | EPluginReferencePinCategory::LinkTypeOptional
56       Возвращает PluginDependencyPinCategory::NameHardOptional
57     Ветка EPluginReferencePinCategory::LinkTypeEnabled
58       Возвращает PluginDependencyPinCategory::NameHard
59     Ветка EPluginReferencePinCategory::LinkTypeOptional
60       Возвращает PluginDependencyPinCategory::NameSoftOptional
61     Ветка default
62       Возвращает PluginDependencyPinCategory::NameSoft
```

<a id="sym-309840"></a>

## PluginReferencePinUtil::GetColor

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferencePinCategory.cpp, строка 68 · function

```
FLinearColor PluginReferencePinUtil::GetColor(EPluginReferencePinCategory Category)
```

AST · строки 68–88

```
70 Если ((Category & EPluginReferencePinCategory::LinkEndMask) == EPluginReferencePinCategory::LinkEndPassive)
72   Возвращает PluginDependencyPinCategory::ColorPassive
74 Иначе
76   Выбор ветви — switch (Category & EPluginReferencePinCategory::LinkTypeMask)
78     Ветка EPluginReferencePinCategory::LinkTypeEnabled | EPluginReferencePinCategory::LinkTypeOptional
79       Возвращает PluginDependencyPinCategory::ColorHardOptional
80     Ветка EPluginReferencePinCategory::LinkTypeEnabled
81       Возвращает PluginDependencyPinCategory::ColorHard
82     Ветка EPluginReferencePinCategory::LinkTypeOptional
83       Возвращает PluginDependencyPinCategory::ColorSoftOptional
84     Ветка default
85       Возвращает PluginDependencyPinCategory::ColorSoft
```

<a id="sym-309841"></a>

## ENUM_CLASS_FLAGS

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferencePinCategory.h, строка 18 · prototype

```
ENUM_CLASS_FLAGS(EPluginReferencePinCategory)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-309842"></a>

## PluginReferencePinUtil::ParseDependencyPinCategory

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferencePinCategory.h, строка 22 · prototype

```
EPluginReferencePinCategory PluginReferencePinUtil::ParseDependencyPinCategory(FName PinCategory)
```

[Разбор связанной реализации](symbols-0310.md#sym-309838)

<a id="sym-309843"></a>

## PluginReferencePinUtil::GetName

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferencePinCategory.h, строка 23 · prototype

```
FName PluginReferencePinUtil::GetName(EPluginReferencePinCategory Category)
```

[Разбор связанной реализации](symbols-0310.md#sym-309839)

<a id="sym-309844"></a>

## PluginReferencePinUtil::GetColor

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferencePinCategory.h, строка 24 · prototype

```
FLinearColor PluginReferencePinUtil::GetColor(EPluginReferencePinCategory Category)
```

[Разбор связанной реализации](symbols-0310.md#sym-309840)

<a id="sym-309845"></a>

## FPluginReferenceViewerCommands::FPluginReferenceViewerCommands

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerCommands.cpp, строка 8 · function

```
FPluginReferenceViewerCommands::FPluginReferenceViewerCommands()
```

AST · строки 8–14

```
8 Инициализирует — : TCommands<FPluginReferenceViewerCommands>( "PluginReferenceViewerCommands", NSLOCTEXT("Contexts", "PluginReferenceViewerCommands", "Plugin Reference Viewer"), NAME_None, FAppStyle::GetAppStyleSetName())
13 Пустое тело функции.
```

<a id="sym-309846"></a>

## FPluginReferenceViewerCommands::RegisterCommands

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerCommands.cpp, строка 16 · function

```
void FPluginReferenceViewerCommands::RegisterCommands()
```

AST · строки 16–27

```
18 Вызывает UI_COMMAND(CompactMode, "Compact Mode", "Toggles Compact View", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::V))
19 Вызывает UI_COMMAND(ShowDuplicates, "Show Duplicates References", "Toggles visibility of duplicates references", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::U))
20 Вызывает UI_COMMAND(ShowEnginePlugins, "Show Engine Plugins", "Toggles visibility of Engine Plugins", EUserInterfaceActionType::ToggleButton, FInputChord())
21 Вызывает UI_COMMAND(ShowOptionalPlugins, "Show Optional Plugins", "Toggles visibility of Optional Plugin dependencies", EUserInterfaceActionType::ToggleButton, FInputChord())
22 Вызывает UI_COMMAND(OpenPluginProperties, "Open Plugin Properties", "Opens the Plugin Properties Editor Window", EUserInterfaceActionType::Button, FInputChord())
23 Вызывает UI_COMMAND(OpenAssetDiskSizeViewer, "Open Asset Disk Size Viewer", "Opens the Asset Disk Size Window", EUserInterfaceActionType::Button, FInputChord())
24 Вызывает UI_COMMAND(ShowInContentBrowser, "Browse to Plugin", "Browses to the associated Plugin and selects it in the most recently used Content Browser (summoning one if necessary)", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::B))
25 Вызывает UI_COMMAND(ZoomToFit, "Zoom to Fit", "Zoom in and center the view on the selected item", EUserInterfaceActionType::Button, FInputChord(EKeys::F))
26 Вызывает UI_COMMAND(ReCenterGraph, "Re-Center Graph", "Re-centers the graph on this node, showing all referencers and references for this Plugin instead", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-309847"></a>

## FPluginReferenceViewerCommands::FPluginReferenceViewerCommands

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerCommands.h, строка 11 · prototype

```
FPluginReferenceViewerCommands::FPluginReferenceViewerCommands()
```

[Разбор связанной реализации](symbols-0310.md#sym-309845)

<a id="sym-309848"></a>

## FPluginReferenceViewerCommands::RegisterCommands

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerCommands.h, строка 14 · prototype

```
void FPluginReferenceViewerCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0310.md#sym-309846)

Комментарий исходника

```
TCommands<> interface
```

<a id="sym-309849"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerModule.cpp, строка 19 · prototype

```
IMPLEMENT_MODULE(FPluginReferenceViewerModule,PluginReferenceViewer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-309850"></a>

## FPluginReferenceViewerGraphPanelNodeFactory::CreateNode

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerModule.cpp, строка 23 · function

```
TSharedPtr<SGraphNode> FPluginReferenceViewerGraphPanelNodeFactory::CreateNode(UEdGraphNode * Node) const
```

AST · строки 23–31

```
25 Если (UEdGraphNode_PluginReference* DependencyNode = Cast<UEdGraphNode_PluginReference>(Node))
27   Возвращает SNew(SPluginReferenceNode, DependencyNode)
30 Возвращает nullptr
```

<a id="sym-309851"></a>

## FPluginReferenceViewerModule::StartupModule

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerModule.cpp, строка 34 · function

```
void FPluginReferenceViewerModule::StartupModule()
```

AST · строки 34–44

```
36 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(PluginReferenceViewerTabName, FOnSpawnTab::CreateRaw(this, &FPluginReferenceViewerModule::SpawnPluginReferenceViewerTab)) .SetDisplayName(LOCTEXT("PluginReferenceViewerTitle", "Plugin Reference Viewer")) .SetMenuType(ETabSpawnerMenuType::Hidden)
40 Записывает в PluginReferenceViewerGraphPanelNodeFactory значение MakeShareable(new FPluginReferenceViewerGraphPanelNodeFactory())
41 Вызывает FEdGraphUtilities::RegisterVisualNodeFactory(PluginReferenceViewerGraphPanelNodeFactory)
43 Вызывает IPluginBrowser::Get().OnLaunchReferenceViewerDelegate().BindRaw(this, &FPluginReferenceViewerModule::OnLaunchReferenceViewerFromPluginBrowser)
```

<a id="sym-309852"></a>

## FPluginReferenceViewerModule::ShutdownModule

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerModule.cpp, строка 46 · function

```
void FPluginReferenceViewerModule::ShutdownModule()
```

AST · строки 46–51

```
48 Вызывает IPluginBrowser::Get().OnLaunchReferenceViewerDelegate().Unbind()
50 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(PluginReferenceViewerTabName)
```

<a id="sym-309853"></a>

## FPluginReferenceViewerModule::SpawnPluginReferenceViewerTab

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerModule.cpp, строка 53 · function

```
TSharedRef<SDockTab> FPluginReferenceViewerModule::SpawnPluginReferenceViewerTab(const FSpawnTabArgs & Args)
```

AST · строки 53–62

```
55 Объявляет — TSharedRef<SDockTab> WidgetReflectorTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab);
58 Вызывает WidgetReflectorTab->SetContent(SNew(SPluginReferenceViewer) .ParentTab(WidgetReflectorTab))
61 Возвращает WidgetReflectorTab
```

<a id="sym-309854"></a>

## FPluginReferenceViewerModule::OnLaunchReferenceViewerFromPluginBrowser

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerModule.cpp, строка 64 · function

```
void FPluginReferenceViewerModule::OnLaunchReferenceViewerFromPluginBrowser(TSharedPtr<IPlugin> Plugin)
```

AST · строки 64–70

```
66 Если (Plugin != nullptr)
68   Вызывает OpenPluginReferenceViewerUI(Plugin.ToSharedRef())
```

<a id="sym-309855"></a>

## FPluginReferenceViewerModule::OpenPluginReferenceViewerUI

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerModule.cpp, строка 72 · function

```
void FPluginReferenceViewerModule::OpenPluginReferenceViewerUI(const TSharedRef<class IPlugin> & Plugin)
```

AST · строки 72–82

```
74 Объявляет — TArray<FPluginIdentifier> NewGraphRootNames;
75 Вызывает NewGraphRootNames.Add(FName(Plugin->GetName()))
77 Если (TSharedPtr<SDockTab> NewTab = FGlobalTabmanager::Get()->TryInvokeTab(PluginReferenceViewerTabName))
79   Объявляет — TSharedRef<SPluginReferenceViewer> PluginReferenceViewer = StaticCastSharedRef<SPluginReferenceViewer>(NewTab->GetContent());
80   Вызывает PluginReferenceViewer->SetGraphRootIdentifiers(NewGraphRootNames)
```

<a id="sym-309856"></a>

## FReferenceViewerConnectionDrawingPolicy::FReferenceViewerConnectionDrawingPolicy

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.cpp, строка 25 · function

```
FReferenceViewerConnectionDrawingPolicy::FReferenceViewerConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements)
```

AST · строки 25–28

```
26 Инициализирует — : FConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, InZoomFactor, InClippingRect, InDrawElements)
27 Пустое тело функции.
```

<a id="sym-309857"></a>

## FReferenceViewerConnectionDrawingPolicy::ComputeSplineTangent

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.cpp, строка 30 · function

```
FVector2f FReferenceViewerConnectionDrawingPolicy::ComputeSplineTangent(const FVector2f & Start,const FVector2f & End) const
```

AST · строки 30–34

```
32 Объявляет — const int32 Tension = FMath::Abs<int32>(Start.X - End.X);
33 Возвращает Tension * FVector2f(1.0f, 0)
```

<a id="sym-309858"></a>

## FReferenceViewerConnectionDrawingPolicy::DetermineWiringStyle

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.cpp, строка 36 · function

```
void FReferenceViewerConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

AST · строки 36–43

```
38 Объявляет — EPluginReferencePinCategory OutputCategory = PluginReferencePinUtil::ParseDependencyPinCategory(OutputPin->PinType.PinCategory);
39 Объявляет — EPluginReferencePinCategory InputCategory = PluginReferencePinUtil::ParseDependencyPinCategory(InputPin->PinType.PinCategory);
41 Объявляет — EPluginReferencePinCategory Category = !!(OutputCategory & EPluginReferencePinCategory::LinkEndActive) ? OutputCategory : InputCategory;
42 Записывает в Params.WireColor значение PluginReferencePinUtil::GetColor(Category)
```

<a id="sym-309859"></a>

## UPluginReferenceViewerSchema::UPluginReferenceViewerSchema

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.cpp, строка 49 · function

```
UPluginReferenceViewerSchema::UPluginReferenceViewerSchema(const FObjectInitializer & ObjectInitializer)
```

AST · строки 49–52

```
50 Инициализирует — : Super(ObjectInitializer)
51 Пустое тело функции.
```

<a id="sym-309860"></a>

## UPluginReferenceViewerSchema::GetContextMenuActions

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.cpp, строка 54 · function

```
void UPluginReferenceViewerSchema::GetContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 54–150

```
56 Объявляет — const UEdGraphNode_PluginReference* ContextPluginNode = Cast<UEdGraphNode_PluginReference>(Context->Node);
57 Если (!ContextPluginNode->GetPlugin().IsValid())
59   Завершает вызов без значения
63 Объявляет — FToolMenuSection& Section = Menu->AddSection(TEXT("Plugin"), NSLOCTEXT("PluginReferenceViewerSchema", "PluginSectionLabel", "Plugin"));
65 Вызывает Section.AddMenuEntry(FPluginReferenceViewerCommands::Get().OpenPluginProperties)
67 Вызывает Section.AddMenuEntry(FPluginReferenceViewerCommands::Get().OpenAssetDiskSizeViewer)
69 Объявляет — FToolMenuEntry& ShowInEntry = Section.AddMenuEntry(FPluginReferenceViewerCommands::Get().ShowInContentBrowser);
70 Записывает в ShowInEntry.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.FindInContentBrowser.Small")
74 Объявляет — FToolMenuSection& Section = Menu->AddSection(TEXT("AssetReferences"), NSLOCTEXT("PluginReferenceViewerSchema", "AssetReferencesSectionLabel", "Asset References"));
76 Объявляет — FText Title = NSLOCTEXT("PluginReferenceViewerSchema", "OpenReferenceViewer", "Open {0} Asset References...");
78 Объявляет — UEdGraph_PluginReferenceViewer* PluginReferenceViewer = const_cast<UEdGraph_PluginReferenceViewer*>(CastChecked<UEdGraph_PluginReferenceViewer>(Context->Graph));
81 Вызывает check(!PluginReferenceViewer->GetCurrentGraphRootIdentifiers().IsEmpty())
83 Объявляет — FPluginIdentifier GraphRootPluginIdentifier = PluginReferenceViewer->GetCurrentGraphRootIdentifiers()[0];
85 Если (ContextPluginNode->GetIdentifier() == GraphRootPluginIdentifier)
87   Объявляет — TArray<FAssetIdentifier> AssetIdentifiers;
88   Вызывает PluginReferenceViewer->GetPluginAssets(ContextPluginNode->GetIdentifier(), AssetIdentifiers)
90   Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry(NAME_None, FText::Format(Title, FText::AsNumber(AssetIdentifiers.Num())), NSLOCTEXT("PluginReferenceViewerSchema", "PluginAssetReferences", "Launches the reference viewer showing the plugin asset references"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda( [AssetIdentifiers]() { IAssetManagerEditorModule::Get().OpenReferenceViewerUI(AssetIdentifiers); }), FCanExecuteAction::CreateLambda([AssetCount = AssetIdentifiers.Num()]() { return AssetCount > 0; }) ) ))
103 Иначе
110   Объявляет — FText Tooltip = NSLOCTEXT("PluginReferenceViewerSchema", "AssetReferencesAcrossPlugins", "Launches the reference viewer showing the plugin asset references from '{0}' to '{1}'");
111   Объявляет — TArray<FAssetIdentifier> AssetIdentifiers;
112   Объявляет — FReferenceViewerParams ReferenceViewerParams;
113   Записывает в ReferenceViewerParams.bShowPluginFilter значение true
115   Если (PluginReferenceViewer->IsDependencyNode(ContextPluginNode->GetIdentifier()))
117     Записывает в Tooltip значение FText::Format(Tooltip, FText::FromName(GraphRootPluginIdentifier.Name), FText::FromName(ContextPluginNode->GetIdentifier().Name))
119     Вызывает ReferenceViewerParams.PluginFilter.Add(ContextPluginNode->GetIdentifier().Name)
120     Вызывает PluginReferenceViewer->FindAssetReferencesAcrossPlugins(GraphRootPluginIdentifier, ContextPluginNode->GetIdentifier(), AssetIdentifiers)
122   Иначе
124     Записывает в Tooltip значение FText::Format(Tooltip, FText::FromName(ContextPluginNode->GetIdentifier().Name), FText::FromName(GraphRootPluginIdentifier.Name))
126     Вызывает ReferenceViewerParams.PluginFilter.Add(GraphRootPluginIdentifier.Name)
127     Вызывает PluginReferenceViewer->FindAssetReferencesAcrossPlugins(ContextPluginNode->GetIdentifier(), GraphRootPluginIdentifier, AssetIdentifiers)
130   Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry(NAME_None, FText::Format(Title, FText::AsNumber(AssetIdentifiers.Num())), Tooltip, FSlateIcon(), FUIAction(FExecuteAction::CreateLambda( [AssetIdentifiers, ReferenceViewerParams]() { IAssetManagerEditorModule::Get().OpenReferenceViewerUI(AssetIdentifiers, ReferenceViewerParams); }), FCanExecuteAction::CreateLambda([AssetCount=AssetIdentifiers.Num()]() { return AssetCount > 0; }) ) ))
146 Объявляет — FToolMenuSection& Section = Menu->AddSection(TEXT("Misc"), NSLOCTEXT("PluginReferenceViewerSchema", "MiscSectionLabel", "Misc"));
147 Вызывает Section.AddMenuEntry(FPluginReferenceViewerCommands::Get().ZoomToFit)
148 Вызывает Section.AddMenuEntry(FPluginReferenceViewerCommands::Get().ReCenterGraph)
```

<a id="sym-309861"></a>

## UPluginReferenceViewerSchema::GetContextMenuActions::__anonaaf06e6d0102

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.cpp, строка 96 · function

```
UPluginReferenceViewerSchema::GetContextMenuActions::__anonaaf06e6d0102()
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — [AssetIdentifiers]
97 Вызывает IAssetManagerEditorModule::Get().OpenReferenceViewerUI(AssetIdentifiers)
```

<a id="sym-309862"></a>

## UPluginReferenceViewerSchema::GetContextMenuActions::__anonaaf06e6d0202

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.cpp, строка 99 · function

```
UPluginReferenceViewerSchema::GetContextMenuActions::__anonaaf06e6d0202()
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — [AssetCount = AssetIdentifiers.Num()]
99 Возвращает AssetCount > 0
```

<a id="sym-309863"></a>

## UPluginReferenceViewerSchema::GetContextMenuActions::__anonaaf06e6d0302

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.cpp, строка 136 · function

```
UPluginReferenceViewerSchema::GetContextMenuActions::__anonaaf06e6d0302()
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [AssetIdentifiers, ReferenceViewerParams]
137 Вызывает IAssetManagerEditorModule::Get().OpenReferenceViewerUI(AssetIdentifiers, ReferenceViewerParams)
```

<a id="sym-309864"></a>

## UPluginReferenceViewerSchema::GetContextMenuActions::__anonaaf06e6d0402

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.cpp, строка 139 · function

```
UPluginReferenceViewerSchema::GetContextMenuActions::__anonaaf06e6d0402()
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — [AssetCount=AssetIdentifiers.Num()]
139 Возвращает AssetCount > 0
```

<a id="sym-309865"></a>

## UPluginReferenceViewerSchema::GetPinTypeColor

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.cpp, строка 152 · function

```
FLinearColor UPluginReferenceViewerSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

AST · строки 152–155

```
154 Возвращает PluginReferencePinUtil::GetColor(PluginReferencePinUtil::ParseDependencyPinCategory(PinType.PinCategory))
```

<a id="sym-309866"></a>

## UPluginReferenceViewerSchema::BreakPinLinks

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.cpp, строка 157 · function

```
void UPluginReferenceViewerSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotifcation) const
```

AST · строки 157–160

```
158 Пустое тело функции.
```

<a id="sym-309867"></a>

## UPluginReferenceViewerSchema::BreakSinglePinLink

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.cpp, строка 162 · function

```
void UPluginReferenceViewerSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

AST · строки 162–165

```
163 Пустое тело функции.
```

<a id="sym-309868"></a>

## UPluginReferenceViewerSchema::MovePinLinks

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.cpp, строка 167 · function

```
FPinConnectionResponse UPluginReferenceViewerSchema::MovePinLinks(UEdGraphPin & MoveFromPin,UEdGraphPin & MoveToPin,bool bIsIntermediateMove,bool bNotifyLinkedNodes) const
```

AST · строки 167–171

```
170 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, FString())
```

<a id="sym-309869"></a>

## UPluginReferenceViewerSchema::CopyPinLinks

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.cpp, строка 173 · function

```
FPinConnectionResponse UPluginReferenceViewerSchema::CopyPinLinks(UEdGraphPin & CopyFromPin,UEdGraphPin & CopyToPin,bool bIsIntermediateCopy) const
```

AST · строки 173–177

```
176 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, FString())
```

<a id="sym-309870"></a>

## UPluginReferenceViewerSchema::CreateConnectionDrawingPolicy

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.cpp, строка 179 · function

```
FConnectionDrawingPolicy * UPluginReferenceViewerSchema::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

AST · строки 179–182

```
181 Возвращает new FReferenceViewerConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, InZoomFactor, InClippingRect, InDrawElements)
```

<a id="sym-309871"></a>

## UPluginReferenceViewerSchema::DroppedAssetsOnGraph

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.cpp, строка 184 · function

```
void UPluginReferenceViewerSchema::DroppedAssetsOnGraph(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

AST · строки 184–190

```
186 Если (TSharedPtr<IPlugin> Plugin = GetDroppedPlugin(Assets))
188   Вызывает FPluginReferenceViewerModule::Get().OpenPluginReferenceViewerUI(MoveTemp(Plugin).ToSharedRef())
```

<a id="sym-309872"></a>

## UPluginReferenceViewerSchema::GetAssetsGraphHoverMessage

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.cpp, строка 192 · function

```
void UPluginReferenceViewerSchema::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

AST · строки 192–204

```
194 Если (TSharedPtr<IPlugin> Plugin = GetDroppedPlugin(Assets))
196   Записывает в OutTooltipText значение FText::FormatOrdered(NSLOCTEXT("PluginReferenceViewerSchema", "RecenterGraphOnPlugin", "Re-center graph on plugin {0}."), FText::FromString(Plugin->GetFriendlyName())).ToString()
197   Записывает в OutOkIcon значение true
199 Иначе
201   Записывает в OutTooltipText значение NSLOCTEXT("PluginReferenceViewerSchema", "NoPlugin", "Asset does not belong to a plugin.").ToString()
202   Записывает в OutOkIcon значение false
```

<a id="sym-309873"></a>

## UPluginReferenceViewerSchema::GetDroppedPlugin

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.cpp, строка 206 · function

```
TSharedPtr<IPlugin> UPluginReferenceViewerSchema::GetDroppedPlugin(const TArray<FAssetData> & Assets)
```

AST · строки 206–219

```
208 Перебор — for (const FAssetData& AssetData : Assets)
210   Объявляет — const FNameBuilder PackageName(AssetData.PackageName);
211   Объявляет — FStringView PluginName = FPathViews::GetMountPointNameFromPath(PackageName);
212   Если (TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName))
214     Возвращает Plugin
218 Возвращает {}
```

<a id="sym-309874"></a>

## UPluginReferenceViewerSchema::GetContextMenuActions

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.h, строка 22 · prototype

```
void UPluginReferenceViewerSchema::GetContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0310.md#sym-309860)

Комментарий исходника

```
UEdGraphSchema interface
```

<a id="sym-309875"></a>

## UPluginReferenceViewerSchema::GetParentContextMenuName

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.h, строка 23 · function

```
FName UPluginReferenceViewerSchema::GetParentContextMenuName() const
```

AST · строки 23–23

```
23 Возвращает NAME_None
```

<a id="sym-309876"></a>

## UPluginReferenceViewerSchema::GetPinTypeColor

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.h, строка 24 · prototype

```
FLinearColor UPluginReferenceViewerSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-0310.md#sym-309865)

<a id="sym-309877"></a>

## UPluginReferenceViewerSchema::BreakPinLinks

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.h, строка 25 · prototype

```
void UPluginReferenceViewerSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotifcation) const
```

[Разбор связанной реализации](symbols-0310.md#sym-309866)

<a id="sym-309878"></a>

## UPluginReferenceViewerSchema::BreakSinglePinLink

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.h, строка 26 · prototype

```
void UPluginReferenceViewerSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-0310.md#sym-309867)

<a id="sym-309879"></a>

## UPluginReferenceViewerSchema::MovePinLinks

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.h, строка 27 · prototype

```
FPinConnectionResponse UPluginReferenceViewerSchema::MovePinLinks(UEdGraphPin & MoveFromPin,UEdGraphPin & MoveToPin,bool bIsIntermediateMove=false,bool bNotifyLinkedNodes=false) const
```

[Разбор связанной реализации](symbols-0310.md#sym-309868)

<a id="sym-309880"></a>

## UPluginReferenceViewerSchema::CopyPinLinks

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.h, строка 28 · prototype

```
FPinConnectionResponse UPluginReferenceViewerSchema::CopyPinLinks(UEdGraphPin & CopyFromPin,UEdGraphPin & CopyToPin,bool bIsIntermediateCopy=false) const
```

[Разбор связанной реализации](symbols-0310.md#sym-309869)

<a id="sym-309881"></a>

## UPluginReferenceViewerSchema::CreateConnectionDrawingPolicy

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.h, строка 29 · prototype

```
class:FConnectionDrawingPolicy * UPluginReferenceViewerSchema::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

[Разбор связанной реализации](symbols-0310.md#sym-309870)

<a id="sym-309882"></a>

## UPluginReferenceViewerSchema::DroppedAssetsOnGraph

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.h, строка 30 · prototype

```
void UPluginReferenceViewerSchema::DroppedAssetsOnGraph(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-0310.md#sym-309871)

<a id="sym-309883"></a>

## UPluginReferenceViewerSchema::GetAssetsGraphHoverMessage

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.h, строка 31 · prototype

```
void UPluginReferenceViewerSchema::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

[Разбор связанной реализации](symbols-0310.md#sym-309872)

<a id="sym-309884"></a>

## UPluginReferenceViewerSchema::GetDroppedPlugin

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerSchema.h, строка 35 · prototype

```
TSharedPtr<IPlugin> UPluginReferenceViewerSchema::GetDroppedPlugin(const TArray<FAssetData> & Assets)
```

[Разбор связанной реализации](symbols-0310.md#sym-309873)

<a id="sym-309885"></a>

## FPluginReferenceViewerStyle::FPluginReferenceViewerStyle

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerStyle.cpp, строка 18 · function

```
FPluginReferenceViewerStyle::FPluginReferenceViewerStyle()
```

AST · строки 18–92

```
19 Инициализирует — : FSlateStyleSet(StyleName)
21 Вызывает SetParentStyleName("EditorStyle")
23 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Editor/AssetManagerEditor/Content"))
24 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
26 Объявляет — FScrollBarStyle ScrollBar = GetParentStyle()->GetWidgetStyle<FScrollBarStyle>("ScrollBar");
27 Объявляет — FTextBlockStyle NormalText = GetParentStyle()->GetWidgetStyle<FTextBlockStyle>("NormalText");
28 Объявляет — FEditableTextBoxStyle NormalEditableTextBoxStyle = GetParentStyle()->GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox");
30 Объявляет — FSlateFontInfo TitleFont = DEFAULT_FONT("Bold", 12);
33 Объявляет — FTextBlockStyle GraphNodeTitle = FTextBlockStyle(NormalText) .SetFont(TitleFont) .SetColorAndOpacity( FStyleColors::White) .SetShadowOffset( FVector2D::UnitVector ) .SetShadowColorAndOpacity( FLinearColor::Black );
38 Вызывает Set( "Graph.Node.NodeTitle", GraphNodeTitle )
41 Вызывает Set( "Graph.Node.NodeTitleExtraLines", FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT( "Normal", 9 ) ) .SetColorAndOpacity( FStyleColors::White) .SetShadowOffset( FVector2D::ZeroVector) .SetShadowColorAndOpacity( FLinearColor::Transparent) )
49 Объявляет — FEditableTextBoxStyle GraphNodeTitleEditableText = FEditableTextBoxStyle(NormalEditableTextBoxStyle) .SetFont(TitleFont) .SetForegroundColor(FStyleColors::Input) .SetBackgroundImageNormal(FSlateRoundedBoxBrush(FStyleColors::Foreground, FStyleColors::Secondary, 1.0f)) .SetBackgroundImageHovered(FSlateRoundedBoxBrush(FStyleColors::Foreground, FStyleColors::Hover, 1.0f)) .SetBackgroundImageFocused(FSlateRoundedBoxBrush(FStyleColors::Foreground, FStyleColors::Primary, 1.0f)) .SetBackgroundImageReadOnly(FSlateRoundedBoxBrush(FStyleColors::Header, FStyleColors::InputOutline, 1.0f)) .SetForegroundColor(FStyleColors::White) .SetBackgroundColor(FStyleColors::White) .SetReadOnlyForegroundColor(FStyleColors::Foreground) .SetFocusedForegroundColor(FStyleColors::Background) .SetScrollBarStyle( ScrollBar );
61 Вызывает Set( "Graph.Node.NodeTitleEditableText", GraphNodeTitleEditableText )
63 Вызывает Set( "Graph.Node.NodeTitleInlineEditableText", FInlineEditableTextBlockStyle() .SetTextStyle(GraphNodeTitle) .SetEditableTextBoxStyle(GraphNodeTitleEditableText) )
69 Объявляет — FLinearColor SpillColor(.3f, .3f, .3f, 1.0f);
70 Объявляет — int BodyRadius = 10.0;
73 Вызывает Set( "Graph.Node.BodyBackground", new FSlateRoundedBoxBrush(FStyleColors::Panel, BodyRadius))
74 Вызывает Set( "Graph.Node.BodyBorder", new FSlateRoundedBoxBrush(SpillColor, BodyRadius))
76 Вызывает Set( "Graph.Node.Body", new FSlateRoundedBoxBrush(FStyleColors::Panel, BodyRadius, FStyleColors::Transparent, 2.0))
77 Вызывает Set( "Graph.Node.ColorSpill", new FSlateRoundedBoxBrush(SpillColor, FVector4(BodyRadius, BodyRadius, 0.0, 0.0)))
79 Вызывает Set( "Graph.Node.Duplicate", new IMAGE_BRUSH_SVG("/GraphNode_Duplicate_8px", FVector2D(8.f, 8.f), FStyleColors::White))
82 Объявляет — const FVector2D IconSize(20.0f, 20.0f);
84 Вызывает Set("Icons.ArrowLeft", new CORE_IMAGE_BRUSH_SVG("Starship/Common/arrow-left", IconSize))
85 Вызывает Set("Icons.ArrowRight", new CORE_IMAGE_BRUSH_SVG("Starship/Common/arrow-right", IconSize))
87 Вызывает Set("Icons.AutoFilters", new CORE_IMAGE_BRUSH_SVG("Starship/Common/FilterAuto", IconSize))
88 Вызывает Set("Icons.Filters", new CORE_IMAGE_BRUSH_SVG("Starship/Common/filter", IconSize))
89 Вызывает Set("Icons.Duplicate", new IMAGE_BRUSH_SVG("/GraphNode_Duplicate_8px", IconSize, FStyleColors::White))
91 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-309886"></a>

## FPluginReferenceViewerStyle::~FPluginReferenceViewerStyle

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerStyle.cpp, строка 94 · function

```
FPluginReferenceViewerStyle::~FPluginReferenceViewerStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-309887"></a>

## FPluginReferenceViewerStyle::Get

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerStyle.cpp, строка 99 · function

```
FPluginReferenceViewerStyle & FPluginReferenceViewerStyle::Get()
```

Границы Ctags · строки 99–103

```
101 Объявляет — static FPluginReferenceViewerStyle Inst;
102 Возвращает Inst
```

<a id="sym-309888"></a>

## FPluginReferenceViewerStyle::Get

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerStyle.h, строка 14 · prototype

```
FPluginReferenceViewerStyle & FPluginReferenceViewerStyle::Get()
```

[Разбор связанной реализации](symbols-0310.md#sym-309887)

Комментарий исходника

```
Access the singleton instance for this style set
```

<a id="sym-309889"></a>

## FPluginReferenceViewerStyle::FPluginReferenceViewerStyle

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerStyle.h, строка 18 · prototype

```
FPluginReferenceViewerStyle::FPluginReferenceViewerStyle()
```

[Разбор связанной реализации](symbols-0310.md#sym-309885)

<a id="sym-309890"></a>

## FPluginReferenceViewerStyle::~FPluginReferenceViewerStyle

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerStyle.h, строка 19 · prototype

```
FPluginReferenceViewerStyle::~FPluginReferenceViewerStyle()
```

[Разбор связанной реализации](symbols-0310.md#sym-309886)

<a id="sym-309891"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerUtils.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPluginReferenceViewerUtils,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-309892"></a>

## PluginReferenceViewerUtils::ExportPlugins

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerUtils.cpp, строка 26 · function

```
void PluginReferenceViewerUtils::ExportPlugins(const TArray<FString> & InArgs)
```

AST · строки 26–50

```
28 Объявляет — TArray<FString> PluginNames;
29 Если (InArgs.Num() >= 1)
31   Вызывает InArgs[0].ParseIntoArray(PluginNames, TEXT(","))
33 Иначе
35   Вызывает UE_LOGF(LogPluginReferenceViewerUtils, Error, "Invalid plugin names argument. Expect plugin names separated by ',' as the first argument. e.g a,b,c")
36   Завершает вызов без значения
39 Объявляет — FString Filename;
40 Если (InArgs.Num() >= 2)
42   Записывает в Filename значение InArgs[1]
44 Иначе
44   Если (!PluginNames.IsEmpty())
46     Записывает в Filename значение FPaths::ProjectSavedDir() / FPaths::SetExtension(PluginNames[0], TEXT("csv"))
49 Вызывает FPluginReferenceViewerUtils::ExportPlugins(PluginNames, Filename)
```

<a id="sym-309893"></a>

## PluginReferenceViewerUtils::ExportReference

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerUtils.cpp, строка 52 · function

```
void PluginReferenceViewerUtils::ExportReference(const TArray<FString> & InArgs)
```

AST · строки 52–74

```
54 Если (InArgs.Num() < 2)
56   Вызывает UE_LOGF(LogPluginReferenceViewerUtils, Error, "Invalid arguments. Expected: [plugin name] [reference name] (optional)[filename.csv]")
57   Завершает вызов без значения
60 Объявляет — FString PluginName = InArgs[0];
61 Объявляет — FString ReferenceName = InArgs[1];
63 Объявляет — FString Filename;
64 Если (InArgs.Num() >= 3)
66   Записывает в Filename значение InArgs[2]
68 Иначе
70   Записывает в Filename значение FPaths::ProjectSavedDir() / FPaths::SetExtension(FString::Printf(TEXT("%s-%s"), *PluginName, *ReferenceName), TEXT("csv"))
73 Вызывает FPluginReferenceViewerUtils::ExportReference(PluginName, ReferenceName, Filename)
```

<a id="sym-309894"></a>

## PluginReferenceViewerUtils::ExportAssetReference

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerUtils.cpp, строка 76 · function

```
void PluginReferenceViewerUtils::ExportAssetReference(const TArray<FString> & InArgs)
```

AST · строки 76–98

```
78 Если (InArgs.Num() < 2)
80   Вызывает UE_LOGF(LogPluginReferenceViewerUtils, Error, "Invalid arguments. Expected: [plugin name] [reference name] (optional)[filename.csv]")
81   Завершает вызов без значения
84 Объявляет — FString PluginName = InArgs[0];
85 Объявляет — FString ReferenceName = InArgs[1];
87 Объявляет — FString Filename;
88 Если (InArgs.Num() >= 3)
90   Записывает в Filename значение InArgs[2]
92 Иначе
94   Записывает в Filename значение FPaths::ProjectSavedDir() / FPaths::SetExtension(FString::Printf(TEXT("%s-%s"), *PluginName, *ReferenceName), TEXT("csv"))
97 Вызывает FPluginReferenceViewerUtils::ExportAssetReference(PluginName, ReferenceName, Filename)
```

<a id="sym-309895"></a>

## PluginReferenceViewerUtils::ExportDirectory

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerUtils.cpp, строка 100 · function

```
void PluginReferenceViewerUtils::ExportDirectory(const TArray<FString> & InArgs)
```

AST · строки 100–137

```
102 Объявляет — TArray<FString> PluginNames;
103 Если (InArgs.Num() >= 1)
105   Объявляет — const FString SearchDirectory = FPaths::RootDir() / InArgs[0];
106   Если (FPaths::DirectoryExists(SearchDirectory))
108     Объявляет — TArray<FString> PluginFileNames;
109     Вызывает IPluginManager::Get().FindPluginsUnderDirectory(SearchDirectory, PluginFileNames)
111     Вызывает Algo::Transform(PluginFileNames, PluginNames, [](const FString& Item) { return FPaths::GetBaseFilename(Item); })
112     Вызывает PluginNames.Sort()
114   Иначе
116     Вызывает UE_LOGF(LogPluginReferenceViewerUtils, Error, "Directory does not exist %ls", *SearchDirectory)
117     Завершает вызов без значения
120 Иначе
122   Вызывает UE_LOGF(LogPluginReferenceViewerUtils, Error, "Invalid arguments. Expected directory path")
123   Завершает вызов без значения
126 Объявляет — FString Filename;
127 Если (InArgs.Num() >= 2)
129   Записывает в Filename значение InArgs[1]
131 Иначе
131   Если (!PluginNames.IsEmpty())
133     Записывает в Filename значение FPaths::ProjectSavedDir() / FPaths::SetExtension(FPaths::GetBaseFilename(InArgs[0]), TEXT("csv"))
136 Вызывает FPluginReferenceViewerUtils::ExportPlugins(PluginNames, Filename)
```

<a id="sym-309896"></a>

## PluginReferenceViewerUtils::ExportDirectory::__anonf463ff4d0102

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerUtils.cpp, строка 111 · function

```
PluginReferenceViewerUtils::ExportDirectory::__anonf463ff4d0102(const FString& Item)
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — []
111 Возвращает FPaths::GetBaseFilename(Item)
```

<a id="sym-309897"></a>

## PluginReferenceViewerUtils::GetPluginDependenciesRecursive_Helper

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerUtils.cpp, строка 139 · function

```
void PluginReferenceViewerUtils::GetPluginDependenciesRecursive_Helper(IPluginManager & PluginManager,const FString & ParentPluginName,TMap<FString,FString> & OutChildToParent)
```

AST · строки 139–154

```
141 Объявляет — TSharedPtr<IPlugin> Plugin = PluginManager.FindPlugin(ParentPluginName);
142 Если (Plugin.IsValid())
144   Объявляет — const FPluginDescriptor& Desc = Plugin->GetDescriptor();
145   Перебор — for (const FPluginReferenceDescriptor& Dependency : Desc.Plugins)
147     Если (!OutChildToParent.Contains(Dependency.Name))
149       Вызывает OutChildToParent.Add(Dependency.Name, ParentPluginName)
150       Вызывает GetPluginDependenciesRecursive_Helper(PluginManager, Dependency.Name, OutChildToParent)
```

<a id="sym-309898"></a>

## PluginReferenceViewerUtils::GetPluginDependenciesRecursive

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerUtils.cpp, строка 156 · function

```
void PluginReferenceViewerUtils::GetPluginDependenciesRecursive(const FString & PluginName,TMap<FString,FString> & OutChildToParent)
```

AST · строки 156–159

```
158 Вызывает GetPluginDependenciesRecursive_Helper(IPluginManager::Get(), PluginName, OutChildToParent)
```

<a id="sym-309899"></a>

## PluginReferenceViewerUtils::TracePathFromPluginToPlugin

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerUtils.cpp, строка 161 · function

```
bool PluginReferenceViewerUtils::TracePathFromPluginToPlugin(const FString & StartPluginName,const FString & EndPluginName,FString & FoundPathToEndPlugin)
```

AST · строки 161–194

```
163 Объявляет — const TSharedPtr<IPlugin> PluginPtr = IPluginManager::Get().FindPlugin(StartPluginName);
164 Если (!PluginPtr.IsValid())
166   Вызывает UE_LOGF(LogPluginReferenceViewerUtils, Error, "Plugin `%ls` could not be found!", *StartPluginName)
167   Возвращает false
170 Объявляет — TMap<FString, FString> ChildToParent;
171 Вызывает GetPluginDependenciesRecursive(StartPluginName, ChildToParent)
172 Если (!ChildToParent.Contains(EndPluginName))
174   Вызывает UE_LOGF(LogPluginReferenceViewerUtils, Display, "No paths from plugin `%ls` to plugin '%ls' was found!", *StartPluginName, *EndPluginName)
175   Возвращает false
178 Объявляет — TArray<FString> ReversePath;
179 Объявляет — FString CurrentPluginName = EndPluginName;
180 Вызывает ReversePath.Add(CurrentPluginName)
181 Цикл с условием — while (CurrentPluginName != StartPluginName)
183   Записывает в CurrentPluginName значение ChildToParent[CurrentPluginName]
184   Вызывает ReversePath.Add(CurrentPluginName)
186 Вызывает Algo::Reverse(ReversePath)
188 Объявляет — TStringBuilder<256> PathString;
189 Вызывает PathString.Appendf(TEXT("Found dependency path of length %d : "), ReversePath.Num())
190 Вызывает PathString.Join(ReversePath, TEXTVIEW(" -> "))
191 Записывает в FoundPathToEndPlugin значение PathString
192 Вызывает UE_LOGF(LogPluginReferenceViewerUtils, Display, "%ls", *FoundPathToEndPlugin)
193 Возвращает true
```

<a id="sym-309900"></a>

## PluginReferenceViewerUtils::TracePath

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerUtils.cpp, строка 196 · function

```
void PluginReferenceViewerUtils::TracePath(const TArray<FString> & InArgs)
```

AST · строки 196–222

```
198 Объявляет — FString StartPluginName;
199 Если (InArgs.Num() >= 1)
201   Записывает в StartPluginName значение InArgs[0]
203 Иначе
205   Вызывает UE_LOGF(LogPluginReferenceViewerUtils, Error, "Invalid arguments. Expected plugin name as 1st arg")
206   Завершает вызов без значения
209 Объявляет — FString EndPluginName;
210 Если (InArgs.Num() >= 2)
212   Записывает в EndPluginName значение InArgs[1]
214 Иначе
216   Вызывает UE_LOGF(LogPluginReferenceViewerUtils, Error, "Invalid arguments. Expected plugin name as 2nd arg")
217   Завершает вызов без значения
220 Объявляет — FString tmp;
221 Вызывает TracePathFromPluginToPlugin(StartPluginName, EndPluginName, tmp)
```

<a id="sym-309901"></a>

## FPluginReferenceViewerUtils::GetAssetDependencyMap

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerUtils.cpp, строка 275 · function

```
TMap<FAssetIdentifier,TArray<FAssetIdentifier>> FPluginReferenceViewerUtils::GetAssetDependencyMap(const TSharedRef<IPlugin> & InPlugin)
```

AST · строки 275–303

```
277 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
279 Объявляет — TMap<FAssetIdentifier, TArray<FAssetIdentifier>> AssetDependencies;
281 Объявляет — FARFilter Filter;
282 Записывает в Filter.bRecursivePaths значение true
283 Вызывает Filter.PackagePaths.Add(FName(InPlugin->GetMountedAssetPath()))
285 Объявляет — TArray<FAssetData> AssetsInPlugin;
286 Вызывает AssetRegistry.GetAssets(Filter, AssetsInPlugin)
288 Объявляет — TSet<FAssetIdentifier> UniqueDependencies;
290 Перебор — for (const FAssetData& AssetData : AssetsInPlugin)
292   Объявляет — TArray<FAssetIdentifier> AssetReferencers;
293   Вызывает AssetRegistry.GetDependencies(AssetData.PackageName, AssetReferencers)
294   Вызывает AssetDependencies.Add(FAssetIdentifier(AssetData.PackageName), AssetReferencers)
296   Перебор — for (const FAssetIdentifier& AssetReferencer : AssetReferencers)
298     Вызывает UniqueDependencies.Add(AssetReferencer)
302 Возвращает AssetDependencies
```

<a id="sym-309902"></a>

## FPluginReferenceViewerUtils::GetAssetDependencies

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerUtils.cpp, строка 305 · function

```
TArray<FAssetIdentifier> FPluginReferenceViewerUtils::GetAssetDependencies(const TSharedRef<IPlugin> & InPlugin)
```

AST · строки 305–330

```
307 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
309 Объявляет — FARFilter Filter;
310 Записывает в Filter.bRecursivePaths значение true
311 Вызывает Filter.PackagePaths.Add(FName(InPlugin->GetMountedAssetPath()))
313 Объявляет — TArray<FAssetData> AssetsInPlugin;
314 Вызывает AssetRegistry.GetAssets(Filter, AssetsInPlugin)
316 Объявляет — TSet<FAssetIdentifier> UniqueDependencies;
318 Перебор — for (const FAssetData& AssetData : AssetsInPlugin)
320   Объявляет — TArray<FAssetIdentifier> AssetReferencers;
321   Вызывает AssetRegistry.GetDependencies(AssetData.PackageName, AssetReferencers)
323   Перебор — for (const FAssetIdentifier& AssetReferencer : AssetReferencers)
325     Вызывает UniqueDependencies.Add(AssetReferencer)
329 Возвращает UniqueDependencies.Array()
```

<a id="sym-309903"></a>

## FPluginReferenceViewerUtils::SplitByPlugins

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerUtils.cpp, строка 332 · function

```
TMap<FString,TArray<FAssetIdentifier>> FPluginReferenceViewerUtils::SplitByPlugins(const TSharedRef<IPlugin> & InOwningPlugin,const TArray<FAssetIdentifier> & InPluginDependencies)
```

AST · строки 332–373

```
334 Объявляет — TMap<FString, TArray<FAssetIdentifier>> Results;
336 Объявляет — const FName GameplayTagStructPackage = FGameplayTag::StaticStruct()->GetOutermost()->GetFName();
337 Объявляет — const FName NAME_GameplayTag = FGameplayTag::StaticStruct()->GetFName();
339 Перебор — for (const FAssetIdentifier& AssetIdentifier : InPluginDependencies)
341   Объявляет — const FString PackageNameString = AssetIdentifier.PackageName.ToString();
343   Если (AssetIdentifier.ObjectName == NAME_GameplayTag && AssetIdentifier.PackageName == GameplayTagStructPackage)
345     Объявляет — const TArray<TSharedRef<IPlugin>> SourcePlugins = FPluginReferenceViewerUtils::FindGameplayTagSourcePlugins(AssetIdentifier.ValueName);
346     Перебор — for (const TSharedRef<IPlugin>& SourcePlugin : SourcePlugins)
348       Если (SourcePlugin != InOwningPlugin)
350         Вызывает Results.FindOrAdd(SourcePlugin->GetName()).Add(AssetIdentifier)
354   Иначе
354     Если (FStringView ModuleName; FPackageName::TryConvertScriptPackageNameToModuleName(PackageNameString, ModuleName))
356       Объявляет — const TSharedPtr<IPlugin> ModulePlugin = IPluginManager::Get().GetModuleOwnerPlugin(FName(ModuleName));
357       Если (ModulePlugin.IsValid() && ModulePlugin != InOwningPlugin)
359         Вызывает Results.FindOrAdd(ModulePlugin->GetName()).Add(AssetIdentifier)
362     Иначе
364       Объявляет — const TSharedPtr<IPlugin> PackagePlugin = IPluginManager::Get().FindPluginFromPath(PackageNameString);
365       Если (PackagePlugin.IsValid() && PackagePlugin != InOwningPlugin)
367         Вызывает Results.FindOrAdd(PackagePlugin->GetName()).Add(AssetIdentifier)
372 Возвращает Results
```

<a id="sym-309904"></a>

## FPluginReferenceViewerUtils::SplitByReferenceType

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerUtils.cpp, строка 375 · function

```
void FPluginReferenceViewerUtils::SplitByReferenceType(const TArray<FAssetIdentifier> & InAssetIdentifiers,TArray<FAssetIdentifier> & OutAssetReferences,TArray<FAssetIdentifier> & OutScriptReferences,TArray<FAssetIdentifier> & OutNameReferences)
```

AST · строки 375–427

```
377 Объявляет — const FName GameplayTagStructPackage = FGameplayTag::StaticStruct()->GetOutermost()->GetFName();
378 Объявляет — const FName NAME_GameplayTag = FGameplayTag::StaticStruct()->GetFName();
379 Объявляет — const FName NAME_DataTable(TEXT("DataTable"));
381 Объявляет — TArray<FName> AllPackageNames;
382 Перебор — for (const FAssetIdentifier& AssetIdentifier : InAssetIdentifiers)
384   Вызывает AllPackageNames.Add(AssetIdentifier.PackageName)
387 Объявляет — TMap<FName, FAssetData> PackagesToAssetDataMap;
388 Вызывает UE::AssetRegistry::GetAssetForPackages(AllPackageNames, PackagesToAssetDataMap)
390 Перебор — for (const FAssetIdentifier& AssetIdentifier : InAssetIdentifiers)
392   Объявляет — const FString PackageNameString = AssetIdentifier.PackageName.ToString();
394   Если (AssetIdentifier.ObjectName == NAME_GameplayTag && AssetIdentifier.PackageName == GameplayTagStructPackage)
396     Вызывает OutNameReferences.Add(AssetIdentifier)
398   Иначе
398     Если (FPackageName::IsScriptPackage(PackageNameString))
400       Объявляет — FStringView ModuleName;
401       Если (FPackageName::TryConvertScriptPackageNameToModuleName(PackageNameString, ModuleName))
403         Вызывает OutScriptReferences.Add(AssetIdentifier)
406     Иначе
409       Объявляет — const FAssetData* AssetData = PackagesToAssetDataMap.Find(AssetIdentifier.PackageName);
410       Если (AssetData != nullptr)
412         Если (AssetData->AssetClassPath.GetAssetName() == NAME_DataTable)
414           Вызывает OutNameReferences.Add(AssetIdentifier)
416         Иначе
418           Вызывает OutAssetReferences.Add(AssetIdentifier)
421       Иначе
423         Вызывает UE_LOGF(LogPluginReferenceViewerUtils, Display, "Skipping package '%ls' due to missing asset data. Package may no longer exist!", *AssetIdentifier.PackageName.ToString())
```

<a id="sym-309905"></a>

## FPluginReferenceViewerUtils::ExportPlugins

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerUtils.cpp, строка 429 · function

```
void FPluginReferenceViewerUtils::ExportPlugins(const TArray<FString> & InPluginNames,const FString & InFilename)
```

AST · строки 429–535

```
431 Объявляет — TArray<TSharedRef<IPlugin>> Plugins;
432 Перебор — for (const FString& PluginName : InPluginNames)
434   Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
435   Если (Plugin.IsValid())
437     Вызывает Plugins.Add(Plugin.ToSharedRef())
441 Если (Plugins.IsEmpty())
443   Вызывает UE_LOGF(LogPluginReferenceViewerUtils, Error, "Plugin names array is empty")
444   Завершает вызов без значения
447 Если (FPaths::GetExtension(InFilename) != TEXT("csv"))
449   Вызывает UE_LOGF(LogPluginReferenceViewerUtils, Error, "Invalid filename extension '%ls'. Expected .csv", *InFilename)
450   Завершает вызов без значения
453 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
454 Вызывает AssetRegistry->WaitForCompletion()
456 Объявляет — TUniquePtr<IFileHandle> ExportFileHandle(FPlatformFileManager::Get().GetPlatformFile().OpenWrite(*InFilename));
457 Если (!ExportFileHandle.IsValid())
459   Завершает вызов без значения
462 Объявляет — UTF16CHAR BOM = UNICODE_BOM;
463 Вызывает ExportFileHandle->Write((uint8*)&BOM, sizeof(UTF16CHAR))
465 Объявляет — constexpr TCHAR Separator = TEXT(',');
466 Объявляет — constexpr TCHAR LineEnd = TEXT('\n');
468 Объявляет — TStringBuilder<1024> StringBuilder;
470 Вызывает StringBuilder.Append(TEXT("Plugin, Dependency, Enabled, Optional, Asset References, Script References, Name References, Total References"))
471 Вызывает StringBuilder.AppendChar(LineEnd)
473 Вызывает ExportFileHandle->Write((const uint8*)StringBuilder.ToString(), StringBuilder.Len() * sizeof(TCHAR))
474 Вызывает StringBuilder.Reset()
476 Объявляет — FScopedSlowTask SlowTask(Plugins.Num(), LOCTEXT("Exporting Plugin Graph", "Exporting Plugin Graph..."));
477 Вызывает SlowTask.MakeDialog(true)
479 Перебор — for (const TSharedRef<IPlugin>& CurrentPlugin : Plugins)
481   Вызывает SlowTask.EnterProgressFrame(1.0f, FText::Format(LOCTEXT("ExportPluginName", "Processing plugin {0}"), FText::FromString(CurrentPlugin->GetName())))
483   Объявляет — const TArray<FAssetIdentifier> AllDependencies = FPluginReferenceViewerUtils::GetAssetDependencies(CurrentPlugin);
484   Объявляет — const TMap<FString, TArray<FAssetIdentifier>> PluginAssetMap = FPluginReferenceViewerUtils::SplitByPlugins(CurrentPlugin, AllDependencies);
486   Перебор — for (const FPluginReferenceDescriptor& ReferenceDescriptor : CurrentPlugin->GetDescriptor().Plugins)
489     Объявляет — const TArray<FAssetIdentifier>* PluginAssets = PluginAssetMap.Find(ReferenceDescriptor.Name);
490     Если (PluginAssets == nullptr)
492       Переходит к следующей итерации — continue;
495     Объявляет — TArray<FAssetIdentifier> AssetReferences, ScriptReferences, NameReferences;
496     Вызывает FPluginReferenceViewerUtils::SplitByReferenceType(*PluginAssets, AssetReferences, ScriptReferences, NameReferences)
498     Вызывает StringBuilder.Reset()
500     Вызывает StringBuilder.Append(CurrentPlugin->GetName())
501     Вызывает StringBuilder.AppendChar(Separator)
503     Вызывает StringBuilder.Append(ReferenceDescriptor.Name)
504     Вызывает StringBuilder.AppendChar(Separator)
506     Вызывает StringBuilder.Append(ReferenceDescriptor.bEnabled ? TEXT("true") : TEXT("false"))
507     Вызывает StringBuilder.AppendChar(Separator)
509     Вызывает StringBuilder.Append(ReferenceDescriptor.bOptional ? TEXT("true") : TEXT("false"))
510     Вызывает StringBuilder.AppendChar(Separator)
512     Вызывает StringBuilder.Appendf(TEXT("%d"), AssetReferences.Num())
513     Вызывает StringBuilder.AppendChar(Separator)
515     Вызывает StringBuilder.Appendf(TEXT("%d"), ScriptReferences.Num())
516     Вызывает StringBuilder.AppendChar(Separator)
518     Вызывает StringBuilder.Appendf(TEXT("%d"), NameReferences.Num())
519     Вызывает StringBuilder.AppendChar(Separator)
521     Вызывает StringBuilder.Appendf(TEXT("%d"), (*PluginAssets).Num())
522     Вызывает StringBuilder.AppendChar(Separator)
524     Вызывает StringBuilder.AppendChar(LineEnd)
525     Вызывает ExportFileHandle->Write((const uint8*)StringBuilder.ToString(), StringBuilder.Len() * sizeof(TCHAR))
529 Вызывает ExportFileHandle->Flush()
532 Объявляет — TStringBuilder<256> ConcatenatePluginNames;
533 Вызывает ConcatenatePluginNames.Join(InPluginNames, TEXTVIEW(", "))
534 Вызывает UE_LOGF(LogPluginReferenceViewerUtils, Display, "Exported plugins; '%ls' to '%ls'", *ConcatenatePluginNames, *FPaths::ConvertRelativePathToFull(InFilename))
```

<a id="sym-309906"></a>

## FPluginReferenceViewerUtils::ExportAssetReference

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerUtils.cpp, строка 537 · function

```
void FPluginReferenceViewerUtils::ExportAssetReference(const FString & InPlugin,const FString & InReference,const FString & InFilename)
```

AST · строки 537–604

```
539 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(InPlugin);
540 Если (!Plugin.IsValid())
542   Вызывает UE_LOGF(LogPluginReferenceViewerUtils, Error, "Plugin %ls was not found!", *InPlugin)
543   Завершает вызов без значения
546 Объявляет — const FPluginReferenceDescriptor* Found = Plugin->GetDescriptor().Plugins.FindByPredicate([=](const FPluginReferenceDescriptor& Item) { return Item.Name == InReference; });
547 Если (Found == nullptr)
549   Вызывает UE_LOGF(LogPluginReferenceViewerUtils, Error, "Plugin reference %ls was not found!", *InReference)
550   Завершает вызов без значения
553 Если (FPaths::GetExtension(InFilename) != TEXT("csv"))
555   Вызывает UE_LOGF(LogPluginReferenceViewerUtils, Error, "Invalid filename extenstion '%ls'. Expected .csv", *InFilename)
556   Завершает вызов без значения
559 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
560 Вызывает AssetRegistry->WaitForCompletion()
562 Объявляет — TUniquePtr<IFileHandle> ExportFileHandle(FPlatformFileManager::Get().GetPlatformFile().OpenWrite(*InFilename));
563 Если (!ExportFileHandle.IsValid())
565   Завершает вызов без значения
568 Объявляет — UTF16CHAR BOM = UNICODE_BOM;
569 Вызывает ExportFileHandle->Write((uint8*)&BOM, sizeof(UTF16CHAR))
571 Объявляет — constexpr TCHAR Separator = TEXT(',');
572 Объявляет — constexpr TCHAR LineEnd = TEXT('\n');
574 Объявляет — TStringBuilder<1024> StringBuilder;
576 Объявляет — const TMap<FAssetIdentifier, TArray<FAssetIdentifier>> AllDependencies = FPluginReferenceViewerUtils::GetAssetDependencyMap(Plugin.ToSharedRef());
577 Перебор — for (const TPair<FAssetIdentifier, TArray<FAssetIdentifier>>& AssetDependency : AllDependencies)
579   Объявляет — const TMap<FString, TArray<FAssetIdentifier>> PluginAssetMap = FPluginReferenceViewerUtils::SplitByPlugins(Plugin.ToSharedRef(), AssetDependency.Value);
582   Объявляет — const TArray<FAssetIdentifier>* PluginAssets = PluginAssetMap.Find(InReference);
583   Если (PluginAssets != nullptr)
585     Объявляет — TArray<FAssetIdentifier> AssetReferences, ScriptReferences, NameReferences;
586     Вызывает FPluginReferenceViewerUtils::SplitByReferenceType(*PluginAssets, AssetReferences, ScriptReferences, NameReferences)
588     Перебор — for (TArray<FAssetIdentifier>* AssetList : { &AssetReferences, &ScriptReferences, &NameReferences })
590       Перебор — for (const FAssetIdentifier& Identifier : *AssetList)
592         Вызывает StringBuilder.Reset()
593         Вызывает StringBuilder.Append(AssetDependency.Key.ToString())
594         Вызывает StringBuilder.AppendChar(Separator)
595         Вызывает StringBuilder.Append(Identifier.ToString())
596         Вызывает StringBuilder.AppendChar(LineEnd)
597         Вызывает ExportFileHandle->Write((const uint8*)StringBuilder.ToString(), StringBuilder.Len() * sizeof(TCHAR))
603 Вызывает ExportFileHandle->Flush()
```

<a id="sym-309907"></a>

## FPluginReferenceViewerUtils::ExportAssetReference::__anonf463ff4d0202

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerUtils.cpp, строка 546 · function

```
FPluginReferenceViewerUtils::ExportAssetReference::__anonf463ff4d0202(const FPluginReferenceDescriptor& Item)
```

Лямбда AST · строки 546–546

```
546 Захват лямбды — [=]
546 Возвращает Item.Name == InReference
```

<a id="sym-309908"></a>

## FPluginReferenceViewerUtils::ExportReference

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerUtils.cpp, строка 606 · function

```
void FPluginReferenceViewerUtils::ExportReference(const FString & InPlugin,const FString & InReference,const FString & InFilename)
```

AST · строки 606–669

```
608 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(InPlugin);
609 Если (!Plugin.IsValid())
611   Вызывает UE_LOGF(LogPluginReferenceViewerUtils, Error, "Plugin %ls was not found!", *InPlugin)
612   Завершает вызов без значения
615 Объявляет — const FPluginReferenceDescriptor* Found = Plugin->GetDescriptor().Plugins.FindByPredicate([=](const FPluginReferenceDescriptor& Item) { return Item.Name == InReference; });
616 Если (Found == nullptr)
618   Вызывает UE_LOGF(LogPluginReferenceViewerUtils, Error, "Plugin reference %ls was not found!", *InReference)
619   Завершает вызов без значения
622 Если (FPaths::GetExtension(InFilename) != TEXT("csv"))
624   Вызывает UE_LOGF(LogPluginReferenceViewerUtils, Error, "Invalid filename extenstion '%ls'. Expected .csv", *InFilename)
625   Завершает вызов без значения
628 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
629 Вызывает AssetRegistry->WaitForCompletion()
631 Объявляет — TUniquePtr<IFileHandle> ExportFileHandle(FPlatformFileManager::Get().GetPlatformFile().OpenWrite(*InFilename));
632 Если (!ExportFileHandle.IsValid())
634   Завершает вызов без значения
637 Объявляет — UTF16CHAR BOM = UNICODE_BOM;
638 Вызывает ExportFileHandle->Write((uint8*)&BOM, sizeof(UTF16CHAR))
640 Объявляет — constexpr TCHAR Separator = TEXT(',');
641 Объявляет — constexpr TCHAR LineEnd = TEXT('\n');
643 Объявляет — TStringBuilder<1024> StringBuilder;
645 Объявляет — const TArray<FAssetIdentifier> AllDependencies = FPluginReferenceViewerUtils::GetAssetDependencies(Plugin.ToSharedRef());
646 Объявляет — const TMap<FString, TArray<FAssetIdentifier>> PluginAssetMap = FPluginReferenceViewerUtils::SplitByPlugins(Plugin.ToSharedRef(), AllDependencies);
649 Объявляет — const TArray<FAssetIdentifier>* PluginAssets = PluginAssetMap.Find(InReference);
650 Если (PluginAssets != nullptr)
652   Объявляет — TArray<FAssetIdentifier> AssetReferences, ScriptReferences, NameReferences;
653   Вызывает FPluginReferenceViewerUtils::SplitByReferenceType(*PluginAssets, AssetReferences, ScriptReferences, NameReferences)
655   Перебор — for (TArray<FAssetIdentifier>* AssetList : { &AssetReferences, &ScriptReferences, &NameReferences })
657     Перебор — for (const FAssetIdentifier& Identifier : *AssetList)
659       Вызывает StringBuilder.Reset()
661       Вызывает StringBuilder.Append(Identifier.ToString())
662       Вызывает StringBuilder.AppendChar(LineEnd)
663       Вызывает ExportFileHandle->Write((const uint8*)StringBuilder.ToString(), StringBuilder.Len() * sizeof(TCHAR))
668 Вызывает ExportFileHandle->Flush()
```

<a id="sym-309909"></a>

## FPluginReferenceViewerUtils::ExportReference::__anonf463ff4d0302

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerUtils.cpp, строка 615 · function

```
FPluginReferenceViewerUtils::ExportReference::__anonf463ff4d0302(const FPluginReferenceDescriptor& Item)
```

Лямбда AST · строки 615–615

```
615 Захват лямбды — [=]
615 Возвращает Item.Name == InReference
```

<a id="sym-309910"></a>

## FPluginReferenceViewerUtils::FindGameplayTagSourcePlugins

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerUtils.cpp, строка 671 · function

```
TArray<TSharedRef<IPlugin>> FPluginReferenceViewerUtils::FindGameplayTagSourcePlugins(FName TagName)
```

AST · строки 671–723

```
673 Объявляет — TArray<TSharedRef<IPlugin>> Result;
674 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
676 Объявляет — FString Comment;
677 Объявляет — TArray<FName> TagSources;
678 Объявляет — bool bIsTagExplicit, bIsRestrictedTag, bAllowNonRestrictedChildren;
679 Если (Manager.GetTagEditorData(TagName, Comment, TagSources, bIsTagExplicit, bIsRestrictedTag, bAllowNonRestrictedChildren))
681   Перебор — for (const FName& TagSourceName : TagSources)
683     Если (const FGameplayTagSource* TagSource = Manager.FindTagSource(TagSourceName))
685       Выбор ветви — switch (TagSource->SourceType)
687         Ветка EGameplayTagSourceType::TagList
689           Объявляет — const FString ContentFilePath = FPaths::GetPath(TagSource->SourceTagList->ConfigFileName) / TEXT("../../Content/");
690           Объявляет — FString RootContentPath;
691           Если (FPackageName::TryConvertFilenameToLongPackageName(ContentFilePath, RootContentPath))
693             Если (const TSharedPtr<IPlugin> FoundPlugin = IPluginManager::Get().FindPluginFromPath(RootContentPath))
695               Вызывает Result.Add(FoundPlugin.ToSharedRef())
698           Выходит из ближайшего цикла или switch — break;
700         Ветка EGameplayTagSourceType::DataTable
702           Если (const TSharedPtr<IPlugin>& FoundPlugin = IPluginManager::Get().FindPluginFromPath(TagSource->SourceName.ToString()))
704             Вызывает Result.Add(FoundPlugin.ToSharedRef())
706           Выходит из ближайшего цикла или switch — break;
708         Ветка EGameplayTagSourceType::Native
710           Если (const TSharedPtr<IPlugin>& FoundPlugin = IPluginManager::Get().GetModuleOwnerPlugin(TagSource->SourceName))
712             Вызывает Result.Add(FoundPlugin.ToSharedRef())
714           Выходит из ближайшего цикла или switch — break;
716         Ветка default
717           Выходит из ближайшего цикла или switch — break;
722 Возвращает Result
```

<a id="sym-309911"></a>

## FPluginReferenceViewerUtils::TracePluginChain

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/PluginReferenceViewerUtils.cpp, строка 725 · function

```
bool FPluginReferenceViewerUtils::TracePluginChain(const FString & StartingPlugin,const FString & EndingPlugin,FString & OutPathToEndPlugin)
```

Возвращает результат PluginReferenceViewerUtils::TracePathFromPluginToPlugin с аргументами StartingPlugin, EndingPlugin, OutPathToEndPlugin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 725–728

```
727 Возвращает PluginReferenceViewerUtils::TracePathFromPluginToPlugin(StartingPlugin, EndingPlugin, OutPathToEndPlugin)
```

<a id="sym-309912"></a>

## SPluginReferenceNode::Construct

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceNode.cpp, строка 21 · function

```
void SPluginReferenceNode::Construct(const FArguments & InArgs,UEdGraphNode_PluginReference * InNode)
```

AST · строки 21–48

```
23 Объявляет — const int32 ThumbnailSize = 128;
24 Если (InNode->AllowsThumbnail())
27   Объявляет — FString Icon128FilePath;
28   Если (InNode->GetPlugin().IsValid())
30     Записывает в Icon128FilePath значение InNode->GetPlugin()->GetBaseDir() / TEXT("Resources/Icon128.png")
32   Если (!FPlatformFileManager::Get().GetPlatformFile().FileExists(*Icon128FilePath))
34     Записывает в Icon128FilePath значение IPluginManager::Get().FindPlugin(TEXT("PluginBrowser"))->GetBaseDir() / TEXT("Resources/DefaultIcon128.png")
37   Объявляет — const FName BrushName(*Icon128FilePath);
38   Объявляет — const FIntPoint Size = FSlateApplication::Get().GetRenderer()->GenerateDynamicImageResource(BrushName);
39   Если ((Size.X > 0) && (Size.Y > 0))
41     Записывает в PluginIconDynamicImageBrush значение MakeShareable(new FSlateDynamicImageBrush(BrushName, FVector2D(ThumbnailSize, ThumbnailSize)))
45 Записывает в GraphNode значение InNode
46 Вызывает SetCursor(EMouseCursor::CardinalCross)
47 Вызывает UpdateGraphNode()
```

<a id="sym-309913"></a>

## SPluginReferenceNode::UpdateGraphNode

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceNode.cpp, строка 51 · function

```
void SPluginReferenceNode::UpdateGraphNode()
```

AST · строки 51–277

```
53 Вызывает OutputPins.Empty()
56 Вызывает RightNodeBox.Reset()
57 Вызывает LeftNodeBox.Reset()
59 Вызывает UpdateErrorInfo()
72 Объявляет — TSharedPtr<SVerticalBox> MainVerticalBox;
73 Объявляет — TSharedPtr<SErrorText> ErrorText;
74 Объявляет — TSharedPtr<SNodeTitle> NodeTitle = SNew(SNodeTitle, GraphNode).StyleSet(&FPluginReferenceViewerStyle::Get());
77 Записывает в IconColor значение FLinearColor::White
78 Объявляет — const FSlateBrush* IconBrush = nullptr;
79 Если (GraphNode != NULL && GraphNode->ShowPaletteIconOnNode())
81   Записывает в IconBrush значение GraphNode->GetIconAndTint(IconColor).GetOptionalIcon()
84 Объявляет — TSharedRef<SWidget> ThumbnailWidget = SNullWidget::NullWidget;
85 Объявляет — UEdGraphNode_PluginReference* RefGraphNode = CastChecked<UEdGraphNode_PluginReference>(GraphNode);
86 Объявляет — bool bIsADuplicate = RefGraphNode->IsADuplicate();
88 Объявляет — FLinearColor OpacityColor = /*RefGraphNode->GetIsFiltered() ? FLinearColor(1.0, 1.0, 1.0, 0.4) :*/FLinearColor::White;
90 Если (PluginIconDynamicImageBrush.IsValid())
92   Записывает в ThumbnailWidget значение SNew(SBox) .WidthOverride(PluginIconDynamicImageBrush->GetImageSize().X) .HeightOverride(PluginIconDynamicImageBrush->GetImageSize().Y) [ SNew(SImage) .Image(PluginIconDynamicImageBrush.Get()) ]
101 Операция — GetOrAddSlot(ENodeZone::Center) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SAssignNew(MainVerticalBox, SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .ColorAndOpacity(OpacityColor) .BorderImage(FPluginReferenceViewerStyle::Get().GetBrush("Graph.Node.BodyBackground")) .Padding(0) [ SNew(SBorder) .BorderImage(FPluginReferenceViewerStyle::Get().GetBrush("Graph.Node.BodyBorder")) .BorderBackgroundColor(this, &SPluginReferenceNode::GetNodeTitleColor) .Padding(0) [ SNew(SBorder) .BorderImage(FPluginReferenceViewerStyle::Get().GetBrush("Graph.Node.Body")) .Padding(0) [ SNew(SVerticalBox) .ToolTipText(this, &SPluginReferenceNode::GetNodeTooltip) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(0) [ SNew(SBorder) .BorderImage(FPluginReferenceViewerStyle::Get().GetBrush("Graph.Node.ColorSpill")) .Padding(FMargin(10.0f, 4.0f, 6.0f, 4.0f)) .BorderBackgroundColor(this, &SPluginReferenceNode::GetNodeTitleColor) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) .AutoWidth() [ SNew(SImage) .Image(IconBrush) .DesiredSizeOverride(FVector2D(24.0, 24.0)) .ColorAndOpacity(this, &SGraphNode::GetNodeTitleIconColor) ] + SHorizontalBox::Slot() .FillWidth(1.0) .VAlign(VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.f)) .VAlign(VAlign_Center) [ SAssignNew(InlineEditableText, SInlineEditableTextBlock) .Style(FPluginReferenceViewerStyle::Get(), "Graph.Node.NodeTitleInlineEditableText") .Text(NodeTitle.Get(), &SNodeTitle::GetHeadTitle) .OnVerifyTextChanged(this, &SPluginReferenceNode::OnVerifyNameTextChanged) .OnTextCommitted(this, &SPluginReferenceNode::OnNameTextCommited) .IsReadOnly(this, &SPluginReferenceNode::IsNameReadOnly) .IsSelected(this, &SPluginReferenceNode::IsSelectedExclusively) ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.f)) [ NodeTitle.ToSharedRef() ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(FMargin(4.f, 0.f, 0.f, 1.f)) [ SNew(SImage) .Visibility(bIsADuplicate ? EVisibility::Visible : EVisibility::Hidden) .ToolTipText(LOCTEXT("DuplicateAsset", "This plugin is referenced multiple times. Only the first occurance shows its descendants.")) .DesiredSizeOverride(FVector2D(12.0, 12.0)) .Image(FPluginReferenceViewerStyle::Get().GetBrush("Graph.Node.Duplicate")) .ColorAndOpacity(FAppStyle::Get().GetColor("Colors.Foreground")) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(1.0f) [ // POPUP ERROR MESSAGE SAssignNew(ErrorText, SErrorText) .BackgroundColor(this, &SPluginReferenceNode::GetErrorColor) .ToolTipText(this, &SPluginReferenceNode::GetErrorMsgToolTip) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ // NODE CONTENT AREA SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(0, 3)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ // LEFT SNew(SBox) .WidthOverride(40) [ SAssignNew(LeftNodeBox, SVerticalBox) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .FillWidth(1.0f) [ ThumbnailWidget ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ // RIGHT SNew(SBox) .WidthOverride(40) [ SAssignNew(RightNodeBox, SVerticalBox) ] ] ] ] ] // Inner Background ] // Outline Border ] // Background ] ]
253 Записывает в GetNodeObj()->bCommentBubbleVisible значение !GetNodeObj()->NodeComment.IsEmpty()
254 Если (GetNodeObj()->ShouldMakeCommentBubbleVisible() && GetNodeObj()->bCommentBubbleVisible)
256   Объявляет — TSharedPtr<SCommentBubble> CommentBubble;
258   Вызывает SAssignNew(CommentBubble, SCommentBubble) .GraphNode(GraphNode) .Text(this, &SGraphNode::GetNodeComment)
262   Операция — GetOrAddSlot(ENodeZone::TopCenter) .SlotOffset2f(TAttribute<FVector2f>(CommentBubble.Get(), &SCommentBubble::GetOffset2f)) .SlotSize2f(TAttribute<FVector2f>(CommentBubble.Get(), &SCommentBubble::GetSize2f)) .AllowScaling(TAttribute<bool>(CommentBubble.Get(), &SCommentBubble::IsScalingAllowed)) .VAlign(VAlign_Top) [ CommentBubble.ToSharedRef() ]
272 Записывает в ErrorReporting значение ErrorText
273 Вызывает ErrorReporting->SetError(ErrorMsg)
274 Вызывает CreateBelowWidgetControls(MainVerticalBox)
276 Вызывает CreatePinWidgets()
```

<a id="sym-309914"></a>

## SPluginReferenceNode::SLATE_BEGIN_ARGS

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceNode.h, строка 17 · function

```
SPluginReferenceNode::SLATE_BEGIN_ARGS(SPluginReferenceNode)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-309915"></a>

## SPluginReferenceNode::SLATE_END_ARGS

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceNode.h, строка 19 · prototype

```
SPluginReferenceNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-309916"></a>

## SPluginReferenceNode::UpdateGraphNode

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceNode.h, строка 25 · prototype

```
void SPluginReferenceNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0310.md#sym-309913)

Комментарий исходника

```
SGraphNode implementation
```

<a id="sym-309917"></a>

## SPluginReferenceNode::IsNodeEditable

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceNode.h, строка 26 · function

```
bool SPluginReferenceNode::IsNodeEditable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-309918"></a>

## __anonc2e53f2f0111::GetSizeInBytesAsBiggerUnits

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 41 · function

```
FText __anonc2e53f2f0111::GetSizeInBytesAsBiggerUnits(const uint64 SizeInBytes)
```

AST · строки 41–48

```
43 Объявляет — const FNumericUnit<uint64> Unit = FUnitConversion::QuantizeUnitsToBestFit(SizeInBytes, EUnit::Bytes);
45 Объявляет — FString UnitAsString = FString::Printf(TEXT("%lld %s"), Unit.Value, FUnitConversion::GetUnitDisplayString(Unit.Units));
47 Возвращает FText::FromString(UnitAsString)
```

<a id="sym-309919"></a>

## SPluginReferenceViewer::~SPluginReferenceViewer

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 52 · function

```
SPluginReferenceViewer::~SPluginReferenceViewer()
```

AST · строки 52–61

```
54 Если (!GExitPurge)
56   Если (ensure(GraphObj))
58     Вызывает GraphObj->RemoveFromRoot()
```

<a id="sym-309920"></a>

## SPluginReferenceViewer::Construct

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 63 · function

```
void SPluginReferenceViewer::Construct(const FArguments & InArgs)
```

AST · строки 63–150

```
66 Записывает в bNeedsGraphRebuild значение false
69 Записывает в bShowAdvancedInfo значение false
71 Вызывает RegisterActions()
74 Вызывает HistoryManager.SetOnApplyHistoryData(FOnApplyHistoryData::CreateSP(this, &SPluginReferenceViewer::OnApplyHistoryData))
75 Вызывает HistoryManager.SetOnUpdateHistoryData(FOnUpdateHistoryData::CreateSP(this, &SPluginReferenceViewer::OnUpdateHistoryData))
78 Записывает в GraphObj значение NewObject<UEdGraph_PluginReferenceViewer>()
79 Записывает в GraphObj->Schema значение UPluginReferenceViewerSchema::StaticClass()
80 Вызывает GraphObj->AddToRoot()
81 Вызывает GraphObj->SetPluginReferenceViewer(StaticCastSharedRef<SPluginReferenceViewer>(AsShared()))
83 Объявляет — SGraphEditor::FGraphEditorEvents GraphEvents;
84 Записывает в GraphEvents.OnNodeDoubleClicked значение FSingleNodeEvent::CreateSP(this, &SPluginReferenceViewer::OnNodeDoubleClicked)
87 Записывает в GraphEditorPtr значение SNew(SGraphEditor) .AdditionalCommands(PluginReferenceViewerActions) .GraphToEdit(GraphObj) .GraphEvents(GraphEvents) .ShowGraphStateOverlay(false) .OnNavigateHistoryBack(FSimpleDelegate::CreateSP(this, &SPluginReferenceViewer::GraphNavigateHistoryBack)) .OnNavigateHistoryForward(FSimpleDelegate::CreateSP(this, &SPluginReferenceViewer::GraphNavigateHistoryForward))
95 Вызывает GraphObj->CachePluginDependencies(IPluginManager::Get().GetDiscoveredPlugins())
98 Объявляет — const FName TabLayoutName = "PluginReferenceViewer_Layout_NoStats";
100 Объявляет — TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout(TabLayoutName) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( // Main application area FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetHideTabWell(true) ->SetSizeCoefficient(0.7f) ->AddTab(PluginReferenceViewerTabID::ReferenceGraph, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetHideTabWell(true) ->SetSizeCoefficient(0.3f) ->AddTab(PluginReferenceViewerTabID::PluginStats, ETabState::ClosedTab) ) ) );
127 Объявляет — auto RegisterTrackedTabSpawner = [this](const FName& TabId, const FOnSpawnTab& OnSpawnTab) -> FTabSpawnerEntry& { return TabManager->RegisterTabSpawner(TabId, FOnSpawnTab::CreateLambda([this, OnSpawnTab](const FSpawnTabArgs& Args) -> TSharedRef<SDockTab> { TSharedRef<SDockTab> SpawnedTab = OnSpawnTab.Execute(Args); OnTabSpawned(Args.GetTabId().TabType, SpawnedTab); return SpawnedTab; })); };
137 Вызывает check(InArgs._ParentTab.IsValid())
138 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(InArgs._ParentTab.ToSharedRef())
140 Вызывает RegisterTrackedTabSpawner(PluginReferenceViewerTabID::ReferenceGraph, FOnSpawnTab::CreateSP(this, &SPluginReferenceViewer::SpawnTab_ReferenceGraph)) .SetDisplayName(LOCTEXT("ReferenceGraphTab", "Reference Graph"))
143 Вызывает RegisterTrackedTabSpawner(PluginReferenceViewerTabID::PluginStats, FOnSpawnTab::CreateSP(this, &SPluginReferenceViewer::SpawnTab_PluginStats)) .SetDisplayName(LOCTEXT("PluginStatsTab", "Plugin Stats"))
146 Операция — ChildSlot [ TabManager->RestoreFrom(Layout, nullptr).ToSharedRef() ]
```

<a id="sym-309921"></a>

## SPluginReferenceViewer::Construct::__anonc2e53f2f0202

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 128 · function

```
FTabSpawnerEntry & SPluginReferenceViewer::Construct::__anonc2e53f2f0202(const FName& TabId, const FOnSpawnTab& OnSpawnTab)
```

Лямбда AST · строки 128–135

```
127 Захват лямбды — [this]
129 Возвращает TabManager->RegisterTabSpawner(TabId, FOnSpawnTab::CreateLambda([this, OnSpawnTab](const FSpawnTabArgs& Args) -> TSharedRef<SDockTab> { TSharedRef<SDockTab> SpawnedTab = OnSpawnTab.Execute(Args); OnTabSpawned(Args.GetTabId().TabType, SpawnedTab); return SpawnedTab; }))
```

<a id="sym-309922"></a>

## SPluginReferenceViewer::Construct::__anonc2e53f2f0202::__anonc2e53f2f0302

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 130 · function

```
TSharedRef<SDockTab> SPluginReferenceViewer::Construct::__anonc2e53f2f0202::__anonc2e53f2f0302(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 130–134

```
129 Захват лямбды — [this, OnSpawnTab]
131 Объявляет — TSharedRef<SDockTab> SpawnedTab = OnSpawnTab.Execute(Args);
132 Вызывает OnTabSpawned(Args.GetTabId().TabType, SpawnedTab)
133 Возвращает SpawnedTab
```

<a id="sym-309923"></a>

## SPluginReferenceViewer::SetGraphRootIdentifiers

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 152 · function

```
void SPluginReferenceViewer::SetGraphRootIdentifiers(const TArray<FPluginIdentifier> & NewGraphRootIdentifiers)
```

AST · строки 152–164

```
154 Вызывает GraphObj->SetGraphRoot(NewGraphRootIdentifiers)
156 Вызывает GraphObj->RebuildGraph()
158 Вызывает GraphEditorPtr->ZoomToFit(false)
161 Вызывает HistoryManager.AddHistoryData()
163 Записывает в TemporaryPathBeingEdited значение NewGraphRootIdentifiers.Num() > 0 ? FText() : FText(LOCTEXT("NoPluginsFound", "No Plugins Found"))
```

<a id="sym-309924"></a>

## SPluginReferenceViewer::OnOpenPluginProperties

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 166 · function

```
void SPluginReferenceViewer::OnOpenPluginProperties()
```

AST · строки 166–188

```
168 Объявляет — TSharedPtr<const IPlugin> Plugin;
170 Объявляет — const FGraphPanelSelectionSet& SelectedNodes = GraphEditorPtr->GetSelectedNodes();
171 Если (!SelectedNodes.IsEmpty())
173   Перебор — for (UObject* Node : SelectedNodes)
175     Объявляет — UEdGraphNode_PluginReference* PluginReferenceNode = Cast<UEdGraphNode_PluginReference>(Node);
176     Если (PluginReferenceNode)
178       Записывает в Plugin значение PluginReferenceNode->GetPlugin()
179       Выходит из ближайшего цикла или switch — break;
184 Если (Plugin != nullptr)
186   Вызывает OpenPluginProperties(Plugin->GetName())
```

<a id="sym-309925"></a>

## SPluginReferenceViewer::OnOpenAssetDiskSizeViewer

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 190 · function

```
void SPluginReferenceViewer::OnOpenAssetDiskSizeViewer()
```

AST · строки 190–202

```
192 Если (UEdGraphNode* SelectedNode = GraphEditorPtr->GetSingleSelectedNode())
194   Если (UEdGraphNode_PluginReference* PluginReferenceNode = Cast<UEdGraphNode_PluginReference>(SelectedNode))
196     Если (TSharedPtr<const IPlugin> PluginReferenced = PluginReferenceNode->GetPlugin())
198       Вызывает IAssetManagerEditorModule::Get().OpenAssetSizeTreeViewUI(PluginReferenced->GetName())
```

<a id="sym-309926"></a>

## SPluginReferenceViewer::OnShowPluginInContentBrowser

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 204 · function

```
void SPluginReferenceViewer::OnShowPluginInContentBrowser()
```

AST · строки 204–249

```
206 Объявляет — TSharedPtr<const IPlugin> Plugin;
208 Объявляет — const FGraphPanelSelectionSet& SelectedNodes = GraphEditorPtr->GetSelectedNodes();
209 Если (!SelectedNodes.IsEmpty())
211   Перебор — for (UObject* Node : SelectedNodes)
213     Объявляет — UEdGraphNode_PluginReference* PluginReferenceNode = Cast<UEdGraphNode_PluginReference>(Node);
214     Если (PluginReferenceNode)
216       Записывает в Plugin значение PluginReferenceNode->GetPlugin()
217       Выходит из ближайшего цикла или switch — break;
222 Если (Plugin != nullptr)
224   Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
226   Объявляет — FString MountedPath = Plugin->GetMountedAssetPath();
227   Объявляет — FStringView MountedPathView(MountedPath);
230   Если (MountedPathView.EndsWith('/'))
232     Вызывает MountedPathView.LeftChopInline(1)
235   Объявляет — FName VirtualPath;
236   Вызывает ContentBrowserData->ConvertInternalPathToVirtual(MountedPathView, VirtualPath)
238   Если (!VirtualPath.IsNone())
240     Объявляет — FContentBrowserItem Item = ContentBrowserData->GetItemAtPath(VirtualPath, EContentBrowserItemTypeFilter::IncludeAll);
241     Если (Item.IsValid())
243       Объявляет — TArray<FContentBrowserItem> Items = { Item };
244       Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::Get().GetModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
245       Вызывает ContentBrowser.SyncBrowserToItems(Items)
```

<a id="sym-309927"></a>

## SPluginReferenceViewer::OnApplyHistoryData

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 251 · function

```
void SPluginReferenceViewer::OnApplyHistoryData(const FPluginReferenceViewerHistoryData & History)
```

AST · строки 251–265

```
253 Если (GraphObj)
255   Вызывает GraphObj->SetGraphRoot(History.Identifiers)
256   Объявляет — UEdGraphNode_PluginReference* NewRootNode = GraphObj->RebuildGraph();
258   Если (NewRootNode && ensure(GraphEditorPtr.IsValid()))
260     Вызывает GraphEditorPtr->SetNodeSelection(NewRootNode, true)
263   Записывает в TemporaryPathBeingEdited значение FText()
```

<a id="sym-309928"></a>

## SPluginReferenceViewer::OnUpdateHistoryData

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 267 · function

```
void SPluginReferenceViewer::OnUpdateHistoryData(FPluginReferenceViewerHistoryData & HistoryData) const
```

AST · строки 267–280

```
269 Если (GraphObj)
271   Объявляет — const TArray<FPluginIdentifier>& CurrentGraphRootIdentifiers = GraphObj->GetCurrentGraphRootIdentifiers();
272   Записывает в HistoryData.HistoryDesc значение GetAddressBarText()
273   Записывает в HistoryData.Identifiers значение CurrentGraphRootIdentifiers
275 Иначе
277   Записывает в HistoryData.HistoryDesc значение FText::GetEmpty()
278   Вызывает HistoryData.Identifiers.Empty()
```

<a id="sym-309929"></a>

## SPluginReferenceViewer::HasAtLeastOneRealNodeSelected

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 282 · function

```
bool SPluginReferenceViewer::HasAtLeastOneRealNodeSelected()
```

AST · строки 282–299

```
285 Если (GraphEditorPtr.IsValid())
287   Объявляет — TSet<UObject*> SelectedNodes = GraphEditorPtr->GetSelectedNodes();
288   Перебор — for (UObject* Node : SelectedNodes)
290     Объявляет — UEdGraphNode_PluginReference* ReferenceNode = Cast<UEdGraphNode_PluginReference>(Node);
291     Если (ReferenceNode)
293       Возвращает true
298 Возвращает false
```

<a id="sym-309930"></a>

## SPluginReferenceViewer::OpenPluginProperties

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 301 · function

```
void SPluginReferenceViewer::OpenPluginProperties(const FString & PluginName)
```

AST · строки 301–309

```
303 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
304 Если (Plugin != nullptr)
306   Объявляет — IPluginsEditorFeature& PluginEditor = IModularFeatures::Get().GetModularFeature<IPluginsEditorFeature>(EditorFeatures::PluginsEditor);
307   Вызывает PluginEditor.OpenPluginEditor(Plugin.ToSharedRef(), nullptr, FSimpleDelegate())
```

<a id="sym-309931"></a>

## SPluginReferenceViewer::MakeToolBar

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 311 · function

```
TSharedRef<SWidget> SPluginReferenceViewer::MakeToolBar()
```

AST · строки 311–346

```
313 Объявляет — FToolBarBuilder ToolBarBuilder(PluginReferenceViewerActions, FMultiBoxCustomization::None, TSharedPtr<FExtender>(), true);
315 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &SPluginReferenceViewer::BackClicked), FCanExecuteAction::CreateSP(this, &SPluginReferenceViewer::IsBackEnabled) ), NAME_None, TAttribute<FText>(), TAttribute<FText>::CreateSP(this, &SPluginReferenceViewer::GetHistoryBackTooltip), FSlateIcon(FPluginReferenceViewerStyle::Get().GetStyleSetName(), "Icons.ArrowLeft"))
325 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &SPluginReferenceViewer::ForwardClicked), FCanExecuteAction::CreateSP(this, &SPluginReferenceViewer::IsForwardEnabled) ), NAME_None, TAttribute<FText>(), TAttribute<FText>::CreateSP(this, &SPluginReferenceViewer::GetHistoryForwardTooltip), FSlateIcon(FPluginReferenceViewerStyle::Get().GetStyleSetName(), "Icons.ArrowRight"))
335 Вызывает ToolBarBuilder.AddSeparator()
337 Вызывает ToolBarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SPluginReferenceViewer::GetShowMenuContent), TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Visibility"), /*bInSimpleComboBox*/ false)
345 Возвращает ToolBarBuilder.MakeWidget()
```

<a id="sym-309932"></a>

## SPluginReferenceViewer::GetShowMenuContent

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 348 · function

```
TSharedRef<SWidget> SPluginReferenceViewer::GetShowMenuContent()
```

AST · строки 348–363

```
350 Объявляет — FMenuBuilder MenuBuilder(true, PluginReferenceViewerActions);
352 Вызывает MenuBuilder.BeginSection("Reference Types", LOCTEXT("ReferenceTypes", "Reference Types"))
353 Вызывает MenuBuilder.AddMenuEntry(FPluginReferenceViewerCommands::Get().ShowEnginePlugins)
354 Вызывает MenuBuilder.AddMenuEntry(FPluginReferenceViewerCommands::Get().ShowOptionalPlugins)
355 Вызывает MenuBuilder.EndSection()
357 Вызывает MenuBuilder.BeginSection("ViewOptions", LOCTEXT("ViewOptions", "View Options"))
358 Вызывает MenuBuilder.AddMenuEntry(FPluginReferenceViewerCommands::Get().CompactMode)
359 Вызывает MenuBuilder.AddMenuEntry(FPluginReferenceViewerCommands::Get().ShowDuplicates)
360 Вызывает MenuBuilder.EndSection()
362 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-309933"></a>

## SPluginReferenceViewer::RebuildGraph

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 365 · function

```
void SPluginReferenceViewer::RebuildGraph()
```

Передаёт управление GraphObj->RebuildGraph без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 365–368

```
367 Вызывает GraphObj->RebuildGraph()
```

<a id="sym-309934"></a>

## SPluginReferenceViewer::IsBackEnabled

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 370 · function

```
bool SPluginReferenceViewer::IsBackEnabled() const
```

Возвращает результат HistoryManager.CanGoBack без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–373

```
372 Возвращает HistoryManager.CanGoBack()
```

<a id="sym-309935"></a>

## SPluginReferenceViewer::IsForwardEnabled

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 375 · function

```
bool SPluginReferenceViewer::IsForwardEnabled() const
```

Возвращает результат HistoryManager.CanGoForward без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–378

```
377 Возвращает HistoryManager.CanGoForward()
```

<a id="sym-309936"></a>

## SPluginReferenceViewer::BackClicked

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 380 · function

```
void SPluginReferenceViewer::BackClicked()
```

Передаёт управление HistoryManager.GoBack без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 380–383

```
382 Вызывает HistoryManager.GoBack()
```

<a id="sym-309937"></a>

## SPluginReferenceViewer::ForwardClicked

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 385 · function

```
void SPluginReferenceViewer::ForwardClicked()
```

Передаёт управление HistoryManager.GoForward без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает HistoryManager.GoForward()
```

<a id="sym-309938"></a>

## SPluginReferenceViewer::RefreshClicked

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 390 · function

```
void SPluginReferenceViewer::RefreshClicked()
```

AST · строки 390–394

```
392 Вызывает RebuildGraph()
393 Вызывает ZoomToFit()
```

<a id="sym-309939"></a>

## SPluginReferenceViewer::GraphNavigateHistoryBack

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 396 · function

```
void SPluginReferenceViewer::GraphNavigateHistoryBack()
```

Передаёт управление BackClicked без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 396–399

```
398 Вызывает BackClicked()
```

<a id="sym-309940"></a>

## SPluginReferenceViewer::GraphNavigateHistoryForward

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 401 · function

```
void SPluginReferenceViewer::GraphNavigateHistoryForward()
```

Передаёт управление ForwardClicked без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 401–404

```
403 Вызывает ForwardClicked()
```

<a id="sym-309941"></a>

## SPluginReferenceViewer::GetHistoryBackTooltip

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 406 · function

```
FText SPluginReferenceViewer::GetHistoryBackTooltip() const
```

AST · строки 406–413

```
408 Если (HistoryManager.CanGoBack())
410   Возвращает FText::Format(LOCTEXT("HistoryBackTooltip", "Back to {0}"), HistoryManager.GetBackDesc())
412 Возвращает FText::GetEmpty()
```

<a id="sym-309942"></a>

## SPluginReferenceViewer::GetHistoryForwardTooltip

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 415 · function

```
FText SPluginReferenceViewer::GetHistoryForwardTooltip() const
```

AST · строки 415–422

```
417 Если (HistoryManager.CanGoForward())
419   Возвращает FText::Format(LOCTEXT("HistoryForwardTooltip", "Forward to {0}"), HistoryManager.GetForwardDesc())
421 Возвращает FText::GetEmpty()
```

<a id="sym-309943"></a>

## SPluginReferenceViewer::GetPluginStatsText

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 424 · function

```
FText SPluginReferenceViewer::GetPluginStatsText() const
```

AST · строки 424–444

```
426 Объявляет — const UEdGraphNode* SelectedNode = GraphEditorPtr->GetSingleSelectedNode();
428 Если (SelectedNode == nullptr)
430   Возвращает FText(LOCTEXT("PluginSelectionError", "Invalid number of nodes selected. Please select a single node!"))
433 Объявляет — const UEdGraphNode_PluginReference* PluginReferenceNode = Cast<const UEdGraphNode_PluginReference>(SelectedNode);
435 Если (PluginReferenceNode == nullptr)
437   Возвращает FText::GetEmpty()
440 Объявляет — const FPluginStats & PluginStats = GraphObj->GetPluginStats(PluginReferenceNode->GetIdentifier());
442 Возвращает FText::Format(LOCTEXT("PluginInfoText", "Name: {0}\nContent Size: {1}\nTotal Content Size With Dependencies: {2}\nDependencies: {3}\nReferencers: {4}"), { FText::FromString(PluginReferenceNode->GetIdentifier().ToString()), GetSizeInBytesAsBiggerUnits(PluginStats.Size), GetSizeInBytesAsBiggerUnits(PluginStats.SizeWithDependencies), PluginStats.Dependencies, PluginStats.Referencers })
```

<a id="sym-309944"></a>

## SPluginReferenceViewer::GetAddressBarText

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 446 · function

```
FText SPluginReferenceViewer::GetAddressBarText() const
```

AST · строки 446–473

```
448 Если (GraphObj)
450   Если (TemporaryPathBeingEdited.IsEmpty())
452     Объявляет — const TArray<FPluginIdentifier>& CurrentGraphRootIdentifiers = GraphObj->GetCurrentGraphRootIdentifiers();
453     Если (CurrentGraphRootIdentifiers.Num() == 1)
455       Объявляет — TSharedPtr<const IPlugin> Plugin = IPluginManager::Get().FindPlugin(CurrentGraphRootIdentifiers[0].ToString());
456       Объявляет — FString PluginPath = Plugin->GetBaseDir();
457       Вызывает FPaths::MakePathRelativeTo(PluginPath, *FPaths::RootDir())
459       Возвращает FText::FromString(PluginPath)
461     Иначе
461       Если (CurrentGraphRootIdentifiers.Num() > 1)
463         Возвращает FText::Format(LOCTEXT("AddressBarMultiplePackagesText", "{0} and {1} others"), FText::FromString(CurrentGraphRootIdentifiers[0].ToString()), FText::AsNumber(CurrentGraphRootIdentifiers.Num()))
466   Иначе
468     Возвращает TemporaryPathBeingEdited
472 Возвращает FText()
```

<a id="sym-309945"></a>

## SPluginReferenceViewer::OnAddressBarTextCommitted

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 475 · function

```
void SPluginReferenceViewer::OnAddressBarTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 475–494

```
477 Если (CommitInfo == ETextCommit::OnEnter)
479   Объявляет — TArray<FPluginIdentifier> NewPaths;
483   Объявляет — FString PluginName = FPaths::GetCleanFilename(NewText.ToString());
485   Объявляет — TSharedPtr<const IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
486   Если (Plugin != nullptr)
488     Объявляет — FPluginIdentifier NewPath = FPluginIdentifier::FromString(Plugin->GetName());
489     Вызывает NewPaths.Add(NewPath)
492   Вызывает SetGraphRootIdentifiers(NewPaths)
```

<a id="sym-309946"></a>

## SPluginReferenceViewer::OnAddressBarTextChanged

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 496 · function

```
void SPluginReferenceViewer::OnAddressBarTextChanged(const FText & NewText)
```

Выполняет присваивание TemporaryPathBeingEdited из NewText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 496–499

```
498 Записывает в TemporaryPathBeingEdited значение NewText
```

<a id="sym-309947"></a>

## SPluginReferenceViewer::ZoomToFit

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 501 · function

```
void SPluginReferenceViewer::ZoomToFit()
```

Передаёт управление GraphEditorPtr->ZoomToFit с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 501–504

```
503 Вызывает GraphEditorPtr->ZoomToFit(true)
```

<a id="sym-309948"></a>

## SPluginReferenceViewer::ReCenterGraph

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 506 · function

```
void SPluginReferenceViewer::ReCenterGraph()
```

AST · строки 506–509

```
508 Вызывает ReCenterGraphOnNodes(GraphEditorPtr->GetSelectedNodes())
```

<a id="sym-309949"></a>

## SPluginReferenceViewer::ReCenterGraphOnNodes

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 511 · function

```
void SPluginReferenceViewer::ReCenterGraphOnNodes(const TSet<UObject * > & Nodes)
```

AST · строки 511–541

```
513 Объявляет — TArray<FPluginIdentifier> NewGraphRootNames;
514 Объявляет — FIntPoint TotalNodePos(ForceInitToZero);
515 Цикл — for (auto NodeIt = Nodes.CreateConstIterator(); NodeIt; ++NodeIt)
517   Объявляет — UEdGraphNode_PluginReference* PluginReferenceNode = Cast<UEdGraphNode_PluginReference>(*NodeIt);
518   Если (PluginReferenceNode)
520     Вызывает NewGraphRootNames.Add(PluginReferenceNode->GetIdentifier())
521     Обновляет TotalNodePos.X операцией += с PluginReferenceNode->NodePosX
522     Обновляет TotalNodePos.Y операцией += с PluginReferenceNode->NodePosY
526 Если (NewGraphRootNames.Num() > 0)
528   Объявляет — const FIntPoint AverageNodePos = TotalNodePos / NewGraphRootNames.Num();
529   Вызывает GraphObj->SetGraphRoot(NewGraphRootNames, AverageNodePos)
530   Объявляет — UEdGraphNode_PluginReference* NewRootNode = GraphObj->RebuildGraph();
532   Если (NewRootNode != nullptr)
534     Вызывает GraphEditorPtr->ClearSelectionSet()
535     Вызывает GraphEditorPtr->SetNodeSelection(NewRootNode, true)
539   Вызывает HistoryManager.AddHistoryData()
```

<a id="sym-309950"></a>

## SPluginReferenceViewer::OnNodeDoubleClicked

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 543 · function

```
void SPluginReferenceViewer::OnNodeDoubleClicked(UEdGraphNode * Node)
```

AST · строки 543–554

```
545 Если (UEdGraphNode_PluginReference* PlugingReferenceNode = Cast<UEdGraphNode_PluginReference>(Node))
547   Если (PlugingReferenceNode->GetPlugin().IsValid())
549     Объявляет — TSet<UObject*> Nodes;
550     Вызывает Nodes.Add(Node)
551     Вызывает ReCenterGraphOnNodes(Nodes)
```

<a id="sym-309951"></a>

## SPluginReferenceViewer::RegisterActions

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 556 · function

```
void SPluginReferenceViewer::RegisterActions()
```

AST · строки 556–609

```
558 Записывает в PluginReferenceViewerActions значение MakeShareable(new FUICommandList)
559 Вызывает FPluginReferenceViewerCommands::Register()
561 Вызывает PluginReferenceViewerActions->MapAction( FPluginReferenceViewerCommands::Get().CompactMode, FExecuteAction::CreateSP(this, &SPluginReferenceViewer::OnCompactModeChanged), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SPluginReferenceViewer::IsCompactModeChecked))
567 Вызывает PluginReferenceViewerActions->MapAction( FPluginReferenceViewerCommands::Get().ShowDuplicates, FExecuteAction::CreateSP(this, &SPluginReferenceViewer::OnShowDuplicatesChanged), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SPluginReferenceViewer::IsShowDuplicatesChecked))
573 Вызывает PluginReferenceViewerActions->MapAction( FPluginReferenceViewerCommands::Get().ShowEnginePlugins, FExecuteAction::CreateSP(this, &SPluginReferenceViewer::OnShowEnginePluginsChanged), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SPluginReferenceViewer::IsShowEnginePluginsChecked))
579 Вызывает PluginReferenceViewerActions->MapAction( FPluginReferenceViewerCommands::Get().ShowOptionalPlugins, FExecuteAction::CreateSP(this, &SPluginReferenceViewer::OnShowOptionalPluginsChanged), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SPluginReferenceViewer::IsShowOptionalPluginsChecked))
585 Вызывает PluginReferenceViewerActions->MapAction( FPluginReferenceViewerCommands::Get().OpenPluginProperties, FExecuteAction::CreateSP(this, &SPluginReferenceViewer::OnOpenPluginProperties), FCanExecuteAction::CreateSP(this, &SPluginReferenceViewer::HasAtLeastOneRealNodeSelected))
590 Вызывает PluginReferenceViewerActions->MapAction( FPluginReferenceViewerCommands::Get().OpenAssetDiskSizeViewer, FExecuteAction::CreateSP(this, &SPluginReferenceViewer::OnOpenAssetDiskSizeViewer), FCanExecuteAction::CreateSP(this, &SPluginReferenceViewer::HasAtLeastOneRealNodeSelected))
595 Вызывает PluginReferenceViewerActions->MapAction( FPluginReferenceViewerCommands::Get().ShowInContentBrowser, FExecuteAction::CreateSP(this, &SPluginReferenceViewer::OnShowPluginInContentBrowser), FCanExecuteAction::CreateSP(this, &SPluginReferenceViewer::HasAtLeastOneRealNodeSelected))
600 Вызывает PluginReferenceViewerActions->MapAction( FPluginReferenceViewerCommands::Get().ZoomToFit, FExecuteAction::CreateSP(this, &SPluginReferenceViewer::ZoomToFit), FCanExecuteAction())
605 Вызывает PluginReferenceViewerActions->MapAction( FPluginReferenceViewerCommands::Get().ReCenterGraph, FExecuteAction::CreateSP(this, &SPluginReferenceViewer::ReCenterGraph), FCanExecuteAction())
```

<a id="sym-309952"></a>

## SPluginReferenceViewer::IsCompactModeChecked

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 611 · function

```
bool SPluginReferenceViewer::IsCompactModeChecked() const
```

AST · строки 611–614

```
613 Возвращает Settings.bIsCompactMode
```

<a id="sym-309953"></a>

## SPluginReferenceViewer::OnCompactModeChanged

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 616 · function

```
void SPluginReferenceViewer::OnCompactModeChanged()
```

AST · строки 616–620

```
618 Записывает в Settings.bIsCompactMode значение !Settings.bIsCompactMode
619 Вызывает GraphObj->RefilterGraph()
```

<a id="sym-309954"></a>

## SPluginReferenceViewer::OnShowDuplicatesChanged

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 622 · function

```
void SPluginReferenceViewer::OnShowDuplicatesChanged()
```

AST · строки 622–626

```
624 Записывает в Settings.bShowDuplicates значение !Settings.bShowDuplicates
625 Вызывает GraphObj->RefilterGraph()
```

<a id="sym-309955"></a>

## SPluginReferenceViewer::IsShowDuplicatesChecked

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 628 · function

```
bool SPluginReferenceViewer::IsShowDuplicatesChecked() const
```

AST · строки 628–631

```
630 Возвращает Settings.bShowDuplicates
```

<a id="sym-309956"></a>

## SPluginReferenceViewer::IsShowEnginePluginsChecked

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 633 · function

```
bool SPluginReferenceViewer::IsShowEnginePluginsChecked() const
```

AST · строки 633–636

```
635 Возвращает Settings.bShowEnginePlugins
```

<a id="sym-309957"></a>

## SPluginReferenceViewer::OnShowEnginePluginsChanged

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 638 · function

```
void SPluginReferenceViewer::OnShowEnginePluginsChanged()
```

AST · строки 638–642

```
640 Записывает в Settings.bShowEnginePlugins значение !Settings.bShowEnginePlugins
641 Вызывает GraphObj->RebuildGraph()
```

<a id="sym-309958"></a>

## SPluginReferenceViewer::IsShowOptionalPluginsChecked

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 644 · function

```
bool SPluginReferenceViewer::IsShowOptionalPluginsChecked() const
```

AST · строки 644–647

```
646 Возвращает Settings.bShowOptionalPlugins
```

<a id="sym-309959"></a>

## SPluginReferenceViewer::OnShowOptionalPluginsChanged

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 649 · function

```
void SPluginReferenceViewer::OnShowOptionalPluginsChanged()
```

AST · строки 649–653

```
651 Записывает в Settings.bShowOptionalPlugins значение !Settings.bShowOptionalPlugins
652 Вызывает GraphObj->RebuildGraph()
```

<a id="sym-309960"></a>

## SPluginReferenceViewer::GetSearchReferencerDepthCount

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 655 · function

```
int32 SPluginReferenceViewer::GetSearchReferencerDepthCount() const
```

AST · строки 655–658

```
657 Возвращает Settings.MaxSearchReferencersDepth
```

<a id="sym-309961"></a>

## SPluginReferenceViewer::GetSearchDependencyDepthCount

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 660 · function

```
int32 SPluginReferenceViewer::GetSearchDependencyDepthCount() const
```

AST · строки 660–663

```
662 Возвращает Settings.MaxSearchDependencyDepth
```

<a id="sym-309962"></a>

## SPluginReferenceViewer::SpawnTab_ReferenceGraph

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 665 · function

```
TSharedRef<SDockTab> SPluginReferenceViewer::SpawnTab_ReferenceGraph(const FSpawnTabArgs & Args)
```

AST · строки 665–884

```
667 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) [ SNew(SVerticalBox) // Path and history +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Panel")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(4, 0) [ MakeToolBar() ] // Path +SHorizontalBox::Slot() .Padding(0, 0, 4, 0) .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) [ SNew(SEditableTextBox) .Text(this, &SPluginReferenceViewer::GetAddressBarText) .OnTextCommitted(this, &SPluginReferenceViewer::OnAddressBarTextCommitted) .OnTextChanged(this, &SPluginReferenceViewer::OnAddressBarTextChanged) .SelectAllTextWhenFocused(true) .SelectAllTextOnCommit(true) .Style(FAppStyle::Get(), "ReferenceViewer.PathText") ] ] ] ] // Graph +SVerticalBox::Slot() .FillHeight(0.90f) .HAlign(HAlign_Fill) [ SNew(SOverlay) + SOverlay::Slot() [ GraphEditorPtr.ToSharedRef() ] +SOverlay::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Fill) .Padding(8) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(STextBlock) .Text(LOCTEXT("SearchDepthReferencersLabelText", "Search Referencers Depth")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(SBox) .WidthOverride(100) [ SAssignNew(ReferencerCountBox, SSpinBox<int32>) .Value(this, &SPluginReferenceViewer::GetSearchReferencerDepthCount) .OnValueChanged_Lambda([this] (int32 NewValue) { if (NewValue != Settings.MaxSearchReferencersDepth) { Settings.MaxSearchReferencersDepth = NewValue; bNeedsGraphRebuild = true; } } ) .OnValueCommitted_Lambda([this] (int32 NewValue, ETextCommit::Type CommitType) { FSlateApplication::Get().SetKeyboardFocus(GraphEditorPtr, EFocusCause::SetDirectly); if (NewValue != Settings.MaxSearchReferencersDepth || bNeedsGraphRebuild) { Settings.MaxSearchReferencersDepth = NewValue; bNeedsGraphRebuild = false; RebuildGraph(); } } ) .MinValue(0) .MaxValue(50) .MaxSliderValue(10) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(STextBlock) .Text(LOCTEXT("SearchDepthDependenciesLabelText", "Search Dependencies Depth")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(SBox) .WidthOverride(100) [ SAssignNew(DependencyCountBox, SSpinBox<int32>) .Value(this, &SPluginReferenceViewer::GetSearchDependencyDepthCount) .OnValueChanged_Lambda([this] (int32 NewValue) { if (NewValue != Settings.MaxSearchDependencyDepth) { Settings.MaxSearchDependencyDepth = NewValue; bNeedsGraphRebuild = true; } } ) .OnValueCommitted_Lambda([this] (int32 NewValue, ETextCommit::Type CommitType) { FSlateApplication::Get().SetKeyboardFocus(GraphEditorPtr, EFocusCause::SetDirectly); if (NewValue != Settings.MaxSearchDependencyDepth || bNeedsGraphRebuild) { Settings.MaxSearchDependencyDepth = NewValue; bNeedsGraphRebuild = false; RebuildGraph(); } } ) .MinValue(0) .MaxValue(50) .MaxSliderValue(10) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(STextBlock) .Text(LOCTEXT("ShowAdvancedInfoLabelText", "Show Advanced Info")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return bShowAdvancedInfo ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState InCheckBoxState) { if (InCheckBoxState == ECheckBoxState::Checked && GraphObj != nullptr) { // need to find a way to do a loading thing here GraphObj->LoadAdvancedPluginInfo(); bShowAdvancedInfo = true; TabManager->TryInvokeTab(PluginReferenceViewerTabID::PluginStats); } else { TSharedPtr<SDockTab> TabPtr = TabManager->FindExistingLiveTab(PluginReferenceViewerTabID::PluginStats); if (TabPtr.IsValid()) { TabPtr->RequestCloseTab(); } // we don't want to actually change our state if we weren't able to load advanced info bShowAdvancedInfo = false; } }) ] ] ] ] ] ] ];
883 Возвращает SpawnedTab
```

<a id="sym-309963"></a>

## SPluginReferenceViewer::SpawnTab_ReferenceGraph::__anonc2e53f2f0402

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 756 · function

```
SPluginReferenceViewer::SpawnTab_ReferenceGraph::__anonc2e53f2f0402(int32 NewValue)
```

Лямбда AST · строки 756–762

```
755 Захват лямбды — [this]
757 Если (NewValue != Settings.MaxSearchReferencersDepth)
759   Записывает в Settings.MaxSearchReferencersDepth значение NewValue
760   Записывает в bNeedsGraphRebuild значение true
```

<a id="sym-309964"></a>

## SPluginReferenceViewer::SpawnTab_ReferenceGraph::__anonc2e53f2f0502

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 765 · function

```
SPluginReferenceViewer::SpawnTab_ReferenceGraph::__anonc2e53f2f0502(int32 NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 765–774

```
764 Захват лямбды — [this]
766 Вызывает FSlateApplication::Get().SetKeyboardFocus(GraphEditorPtr, EFocusCause::SetDirectly)
768 Если (NewValue != Settings.MaxSearchReferencersDepth || bNeedsGraphRebuild)
770   Записывает в Settings.MaxSearchReferencersDepth значение NewValue
771   Записывает в bNeedsGraphRebuild значение false
772   Вызывает RebuildGraph()
```

<a id="sym-309965"></a>

## SPluginReferenceViewer::SpawnTab_ReferenceGraph::__anonc2e53f2f0602

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 806 · function

```
SPluginReferenceViewer::SpawnTab_ReferenceGraph::__anonc2e53f2f0602(int32 NewValue)
```

Лямбда AST · строки 806–812

```
805 Захват лямбды — [this]
807 Если (NewValue != Settings.MaxSearchDependencyDepth)
809   Записывает в Settings.MaxSearchDependencyDepth значение NewValue
810   Записывает в bNeedsGraphRebuild значение true
```

<a id="sym-309966"></a>

## SPluginReferenceViewer::SpawnTab_ReferenceGraph::__anonc2e53f2f0702

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 815 · function

```
SPluginReferenceViewer::SpawnTab_ReferenceGraph::__anonc2e53f2f0702(int32 NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 815–824

```
814 Захват лямбды — [this]
816 Вызывает FSlateApplication::Get().SetKeyboardFocus(GraphEditorPtr, EFocusCause::SetDirectly)
818 Если (NewValue != Settings.MaxSearchDependencyDepth || bNeedsGraphRebuild)
820   Записывает в Settings.MaxSearchDependencyDepth значение NewValue
821   Записывает в bNeedsGraphRebuild значение false
822   Вызывает RebuildGraph()
```

<a id="sym-309967"></a>

## SPluginReferenceViewer::SpawnTab_ReferenceGraph::__anonc2e53f2f0802

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 851 · function

```
SPluginReferenceViewer::SpawnTab_ReferenceGraph::__anonc2e53f2f0802()
```

Лямбда AST · строки 851–853

```
850 Захват лямбды — [this]
852 Возвращает bShowAdvancedInfo ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-309968"></a>

## SPluginReferenceViewer::SpawnTab_ReferenceGraph::__anonc2e53f2f0902

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 855 · function

```
SPluginReferenceViewer::SpawnTab_ReferenceGraph::__anonc2e53f2f0902(ECheckBoxState InCheckBoxState)
```

Лямбда AST · строки 855–873

```
854 Захват лямбды — [this]
856 Если (InCheckBoxState == ECheckBoxState::Checked && GraphObj != nullptr)
859   Вызывает GraphObj->LoadAdvancedPluginInfo()
860   Записывает в bShowAdvancedInfo значение true
861   Вызывает TabManager->TryInvokeTab(PluginReferenceViewerTabID::PluginStats)
863 Иначе
865   Объявляет — TSharedPtr<SDockTab> TabPtr = TabManager->FindExistingLiveTab(PluginReferenceViewerTabID::PluginStats);
866   Если (TabPtr.IsValid())
868     Вызывает TabPtr->RequestCloseTab()
871   Записывает в bShowAdvancedInfo значение false
```

<a id="sym-309969"></a>

## SPluginReferenceViewer::SpawnTab_PluginStats

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 886 · function

```
TSharedRef<SDockTab> SPluginReferenceViewer::SpawnTab_PluginStats(const FSpawnTabArgs & Args) const
```

AST · строки 886–901

```
888 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(STextBlock) .Text(this, &SPluginReferenceViewer::GetPluginStatsText) ] ];
900 Возвращает DockTab
```

<a id="sym-309970"></a>

## SPluginReferenceViewer::OnTabSpawned

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.cpp, строка 903 · function

```
void SPluginReferenceViewer::OnTabSpawned(const FName & TabIdentifier,const TSharedRef<SDockTab> & SpawnedTab)
```

AST · строки 903–917

```
905 Объявляет — TWeakPtr<SDockTab>* const ExistingTab = SpawnedTabs.Find(TabIdentifier);
906 Если (ExistingTab)
908   Если (ExistingTab->IsValid())
910     Записывает в *ExistingTab значение SpawnedTab
913 Иначе
915   Вызывает SpawnedTabs.Add(TabIdentifier, SpawnedTab)
```

<a id="sym-309971"></a>

## SPluginReferenceViewer::SLATE_BEGIN_ARGS

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 25 · function

```
SPluginReferenceViewer::SLATE_BEGIN_ARGS(SPluginReferenceViewer)
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-309972"></a>

## SPluginReferenceViewer::SLATE_ARGUMENT

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 28 · prototype

```
SPluginReferenceViewer::SLATE_ARGUMENT(TSharedPtr<SDockTab>,ParentTab)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-309973"></a>

## SPluginReferenceViewer::Construct

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 35 · prototype

```
void SPluginReferenceViewer::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0310.md#sym-309920)

<a id="sym-309974"></a>

## SPluginReferenceViewer::SetGraphRootIdentifiers

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 37 · prototype

```
void SPluginReferenceViewer::SetGraphRootIdentifiers(const TArray<FPluginIdentifier> & GraphRootIdentifiers)
```

[Разбор связанной реализации](symbols-0310.md#sym-309923)

<a id="sym-309975"></a>

## SPluginReferenceViewer::GetSearchReferencerDepthCount

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 39 · prototype

```
int32 SPluginReferenceViewer::GetSearchReferencerDepthCount() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309960)

<a id="sym-309976"></a>

## SPluginReferenceViewer::GetSearchDependencyDepthCount

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 40 · prototype

```
int32 SPluginReferenceViewer::GetSearchDependencyDepthCount() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309961)

<a id="sym-309977"></a>

## SPluginReferenceViewer::IsCompactModeChecked

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 41 · prototype

```
bool SPluginReferenceViewer::IsCompactModeChecked() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309952)

<a id="sym-309978"></a>

## SPluginReferenceViewer::IsShowDuplicatesChecked

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 42 · prototype

```
bool SPluginReferenceViewer::IsShowDuplicatesChecked() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309955)

<a id="sym-309979"></a>

## SPluginReferenceViewer::IsShowEnginePluginsChecked

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 43 · prototype

```
bool SPluginReferenceViewer::IsShowEnginePluginsChecked() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309956)

<a id="sym-309980"></a>

## SPluginReferenceViewer::IsShowOptionalPluginsChecked

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 44 · prototype

```
bool SPluginReferenceViewer::IsShowOptionalPluginsChecked() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309958)

<a id="sym-309981"></a>

## SPluginReferenceViewer::OnOpenPluginProperties

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 47 · prototype

```
void SPluginReferenceViewer::OnOpenPluginProperties()
```

[Разбор связанной реализации](symbols-0310.md#sym-309924)

<a id="sym-309982"></a>

## SPluginReferenceViewer::OnOpenAssetDiskSizeViewer

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 48 · prototype

```
void SPluginReferenceViewer::OnOpenAssetDiskSizeViewer()
```

[Разбор связанной реализации](symbols-0310.md#sym-309925)

<a id="sym-309983"></a>

## SPluginReferenceViewer::OnShowPluginInContentBrowser

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 49 · prototype

```
void SPluginReferenceViewer::OnShowPluginInContentBrowser()
```

[Разбор связанной реализации](symbols-0310.md#sym-309926)

<a id="sym-309984"></a>

## SPluginReferenceViewer::HasAtLeastOneRealNodeSelected

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 50 · prototype

```
bool SPluginReferenceViewer::HasAtLeastOneRealNodeSelected()
```

[Разбор связанной реализации](symbols-0310.md#sym-309929)

<a id="sym-309985"></a>

## SPluginReferenceViewer::OpenPluginProperties

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 52 · prototype

```
void SPluginReferenceViewer::OpenPluginProperties(const FString & PluginName)
```

[Разбор связанной реализации](symbols-0310.md#sym-309930)

<a id="sym-309986"></a>

## SPluginReferenceViewer::MakeToolBar

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 54 · prototype

```
TSharedRef<SWidget> SPluginReferenceViewer::MakeToolBar()
```

[Разбор связанной реализации](symbols-0310.md#sym-309931)

<a id="sym-309987"></a>

## SPluginReferenceViewer::GetShowMenuContent

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 55 · prototype

```
TSharedRef<SWidget> SPluginReferenceViewer::GetShowMenuContent()
```

[Разбор связанной реализации](symbols-0310.md#sym-309932)

<a id="sym-309988"></a>

## SPluginReferenceViewer::RebuildGraph

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 57 · prototype

```
void SPluginReferenceViewer::RebuildGraph()
```

[Разбор связанной реализации](symbols-0310.md#sym-309933)

<a id="sym-309989"></a>

## SPluginReferenceViewer::ZoomToFit

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 58 · prototype

```
void SPluginReferenceViewer::ZoomToFit()
```

[Разбор связанной реализации](symbols-0310.md#sym-309947)

<a id="sym-309990"></a>

## SPluginReferenceViewer::ReCenterGraph

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 59 · prototype

```
void SPluginReferenceViewer::ReCenterGraph()
```

[Разбор связанной реализации](symbols-0310.md#sym-309948)

<a id="sym-309991"></a>

## SPluginReferenceViewer::ReCenterGraphOnNodes

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 60 · prototype

```
void SPluginReferenceViewer::ReCenterGraphOnNodes(const TSet<UObject * > & Nodes)
```

[Разбор связанной реализации](symbols-0310.md#sym-309949)

<a id="sym-309992"></a>

## SPluginReferenceViewer::RegisterActions

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 61 · prototype

```
void SPluginReferenceViewer::RegisterActions()
```

[Разбор связанной реализации](symbols-0310.md#sym-309951)

<a id="sym-309993"></a>

## SPluginReferenceViewer::OnNodeDoubleClicked

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 64 · prototype

```
void SPluginReferenceViewer::OnNodeDoubleClicked(UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-0310.md#sym-309950)

Комментарий исходника

```
Called when a node is double clicked
```

<a id="sym-309994"></a>

## SPluginReferenceViewer::IsBackEnabled

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 67 · prototype

```
bool SPluginReferenceViewer::IsBackEnabled() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309934)

Комментарий исходника

```
True if the user may use the history back button
```

<a id="sym-309995"></a>

## SPluginReferenceViewer::IsForwardEnabled

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 70 · prototype

```
bool SPluginReferenceViewer::IsForwardEnabled() const
```

[Разбор связанной реализации](symbols-0310.md#sym-309935)

Комментарий исходника

```
True if the user may use the history forward button
```

<a id="sym-309996"></a>

## SPluginReferenceViewer::BackClicked

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 73 · prototype

```
void SPluginReferenceViewer::BackClicked()
```

[Разбор связанной реализации](symbols-0310.md#sym-309936)

Комментарий исходника

```
Handler for clicking the history back button
```

<a id="sym-309997"></a>

## SPluginReferenceViewer::ForwardClicked

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 76 · prototype

```
void SPluginReferenceViewer::ForwardClicked()
```

[Разбор связанной реализации](symbols-0310.md#sym-309937)

Комментарий исходника

```
Handler for clicking the history forward button
```

<a id="sym-309998"></a>

## SPluginReferenceViewer::RefreshClicked

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 79 · prototype

```
void SPluginReferenceViewer::RefreshClicked()
```

[Разбор связанной реализации](symbols-0310.md#sym-309938)

Комментарий исходника

```
Refresh the current view
```

<a id="sym-309999"></a>

## SPluginReferenceViewer::GraphNavigateHistoryBack

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 82 · prototype

```
void SPluginReferenceViewer::GraphNavigateHistoryBack()
```

[Разбор связанной реализации](symbols-0310.md#sym-309939)

Комментарий исходника

```
Handler for when the graph panel tells us to go back in history (like using the mouse thumb button)
```

<a id="sym-310000"></a>

## SPluginReferenceViewer::GraphNavigateHistoryForward

Plugins/Experimental/PluginReferenceViewer/Source/PluginReferenceViewer/Private/SPluginReferenceViewer.h, строка 85 · prototype

```
void SPluginReferenceViewer::GraphNavigateHistoryForward()
```

[Разбор связанной реализации](symbols-0310.md#sym-309940)

Комментарий исходника

```
Handler for when the graph panel tells us to go forward in history (like using the mouse thumb button)
```

