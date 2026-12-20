# Записи 1505001–1506000

[По модулям](README.md) · [Предыдущий том](symbols-1505.md) · [Следующий том](symbols-1507.md)

<a id="sym-1505001"></a>

## FSslCertificateManager::AddPEMFileToRootCertificateArray

Source/Runtime/Online/SSL/Private/SslCertificateManager.cpp, строка 391 · function

```
void FSslCertificateManager::AddPEMFileToRootCertificateArray(const FString & Path)
```

AST · строки 391–431

```
393 Объявляет — int64 CertificateBundleBufferSize = 0;
394 Объявляет — TUniquePtr<char[]> CertificateBundleBuffer;
396 Если (TUniquePtr<FArchive> CertificateBundleArchive = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*Path, 0)))
398   Записывает в CertificateBundleBufferSize значение CertificateBundleArchive->TotalSize()
399   Вызывает CertificateBundleBuffer.Reset(new char[CertificateBundleBufferSize + 1])
400   Вызывает CertificateBundleArchive->Serialize(CertificateBundleBuffer.Get(), CertificateBundleBufferSize)
401   Записывает в CertificateBundleBuffer[CertificateBundleBufferSize] значение '\0'
404 Если (CertificateBundleBufferSize > 0 && CertificateBundleBuffer != nullptr)
406   Объявляет — static const char BeginCertificateString[] = "-----BEGIN CERTIFICATE-----";
407   Объявляет — static const char EndCertificateString[] = "-----END CERTIFICATE-----";
409   Объявляет — const char* FoundString = CertificateBundleBuffer.Get();
410   Цикл с условием — while (nullptr != (FoundString = FPlatformString::Strstr(FoundString, BeginCertificateString)))
412     Объявляет — const char* EndString = FPlatformString::Strstr(FoundString, EndCertificateString);
413     Если (EndString != nullptr)
415       Объявляет — size_t LengthOfCertificateData = EndString - FoundString + sizeof(EndCertificateString);
416       Объявляет — BIO* CertificateBio = BIO_new_mem_buf(const_cast<char*>(FoundString), LengthOfCertificateData);
417       Объявляет — X509* Certificate = PEM_read_bio_X509(CertificateBio, NULL, 0, NULL);
418       Если (Certificate)
420         Вызывает AddCertificateToRootCertificateArray(Certificate)
422       Иначе
424         Вызывает UE_LOGF(LogSsl, Log, "Error loading certificate from bundle: %ls", *GetSslErrorString())
426       Вызывает BIO_free(CertificateBio)
428     Записывает в FoundString значение EndString
```

<a id="sym-1505002"></a>

## FSslCertificateManager::AddCertificateToRootCertificateArray

Source/Runtime/Online/SSL/Private/SslCertificateManager.cpp, строка 433 · function

```
void FSslCertificateManager::AddCertificateToRootCertificateArray(X509 * Certificate)
```

AST · строки 433–471

```
435 Объявляет — bool bValidateRootCertificates = true;
436 Вызывает GConfig->GetBool(TEXT("SSL"), TEXT("bValidateRootCertificates"), bValidateRootCertificates, GEngineIni)
437 Если (bValidateRootCertificates)
439   Объявляет — ASN1_TIME* NotBefore = X509_get_notBefore(Certificate);
440   Объявляет — ASN1_TIME* NotAfter = X509_get_notAfter(Certificate);
441   Если (X509_cmp_current_time(NotAfter) < 0)
443     Вызывает UE_LOGF(LogSsl, Log, "Ignoring expired certificate: %ls", *GetCertificateName(Certificate))
444     Вызывает X509_free(Certificate)
445     Завершает вызов без значения
447   Если (X509_cmp_current_time(NotBefore) > 0)
449     Вызывает UE_LOGF(LogSsl, Log, "Ignoring not yet valid certificate: %ls", *GetCertificateName(Certificate))
450     Вызывает X509_free(Certificate)
451     Завершает вызов без значения
455 Объявляет — const bool bFound = RootCertificateArray.ContainsByPredicate( [Certificate](X509* Other) { return X509_cmp(Other, Certificate) == 0; });
461 Если (bFound)
463   Вызывает UE_LOGF(LogSsl, VeryVerbose, "Ignoring duplicate certificate: %ls", *GetCertificateName(Certificate))
464   Вызывает X509_free(Certificate)
466 Иначе
468   Вызывает UE_LOGF(LogSsl, Verbose, "Adding certificate: %ls", *GetCertificateName(Certificate))
469   Вызывает RootCertificateArray.Add(Certificate)
```

<a id="sym-1505003"></a>

## FSslCertificateManager::AddCertificateToRootCertificateArray::__anon0cf68b580302

Source/Runtime/Online/SSL/Private/SslCertificateManager.cpp, строка 457 · function

```
FSslCertificateManager::AddCertificateToRootCertificateArray::__anon0cf68b580302(X509* Other)
```

Лямбда AST · строки 457–459

```
456 Захват лямбды — [Certificate]
458 Возвращает X509_cmp(Other, Certificate) == 0
```

<a id="sym-1505004"></a>

## FSslCertificateManager::AddCertificatesToSslContext

Source/Runtime/Online/SSL/Private/SslCertificateManager.h, строка 17 · prototype

```
void FSslCertificateManager::AddCertificatesToSslContext(SSL_CTX * SslContextPtr) const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504989)

<a id="sym-1505005"></a>

## FSslCertificateManager::HasCertificatesAvailable

Source/Runtime/Online/SSL/Private/SslCertificateManager.h, строка 18 · prototype

```
bool FSslCertificateManager::HasCertificatesAvailable() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504990)

<a id="sym-1505006"></a>

## FSslCertificateManager::ClearAllPinnedPublicKeys

Source/Runtime/Online/SSL/Private/SslCertificateManager.h, строка 20 · prototype

```
void FSslCertificateManager::ClearAllPinnedPublicKeys()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504991)

<a id="sym-1505007"></a>

## FSslCertificateManager::HasPinnedPublicKeys

Source/Runtime/Online/SSL/Private/SslCertificateManager.h, строка 21 · prototype

```
bool FSslCertificateManager::HasPinnedPublicKeys() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504992)

<a id="sym-1505008"></a>

## FSslCertificateManager::IsDomainPinned

Source/Runtime/Online/SSL/Private/SslCertificateManager.h, строка 22 · prototype

```
bool FSslCertificateManager::IsDomainPinned(const FString & Domain)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504994)

<a id="sym-1505009"></a>

## FSslCertificateManager::SetPinnedPublicKeys

Source/Runtime/Online/SSL/Private/SslCertificateManager.h, строка 23 · prototype

```
void FSslCertificateManager::SetPinnedPublicKeys(const FString & Domain,const FString & PinnedKeyDigests)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504995)

<a id="sym-1505010"></a>

## FSslCertificateManager::VerifySslCertificates

Source/Runtime/Online/SSL/Private/SslCertificateManager.h, строка 24 · prototype

```
bool FSslCertificateManager::VerifySslCertificates(X509_STORE_CTX * Context,const FString & Domain) const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504997)

<a id="sym-1505011"></a>

## FSslCertificateManager::VerifySslCertificates

Source/Runtime/Online/SSL/Private/SslCertificateManager.h, строка 25 · prototype

```
bool FSslCertificateManager::VerifySslCertificates(TArray<TArray<uint8,TFixedAllocator<PUBLIC_KEY_DIGEST_SIZE>>> & Digests,const FString & Domain) const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504998)

<a id="sym-1505012"></a>

## FSslCertificateManager::BuildRootCertificateArray

Source/Runtime/Online/SSL/Private/SslCertificateManager.h, строка 27 · prototype

```
void FSslCertificateManager::BuildRootCertificateArray()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504999)

<a id="sym-1505013"></a>

## FSslCertificateManager::EmptyRootCertificateArray

Source/Runtime/Online/SSL/Private/SslCertificateManager.h, строка 28 · prototype

```
void FSslCertificateManager::EmptyRootCertificateArray()
```

[Разбор связанной реализации](symbols-1505.md#sym-1505000)

<a id="sym-1505014"></a>

## FSslCertificateManager::AddPEMFileToRootCertificateArray

Source/Runtime/Online/SSL/Private/SslCertificateManager.h, строка 31 · prototype

```
void FSslCertificateManager::AddPEMFileToRootCertificateArray(const FString & Path)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505001)

<a id="sym-1505015"></a>

## FSslCertificateManager::AddCertificateToRootCertificateArray

Source/Runtime/Online/SSL/Private/SslCertificateManager.h, строка 32 · prototype

```
void FSslCertificateManager::AddCertificateToRootCertificateArray(X509 * Certificate)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505002)

<a id="sym-1505016"></a>

## GetSslErrorString

Source/Runtime/Online/SSL/Private/SslError.cpp, строка 18 · function

```
FString GetSslErrorString()
```

AST · строки 18–31

```
20 Объявляет — FString SslErrorString;
21 Объявляет — unsigned long Error = ERR_get_error();
22 Если (Error != SSL_ERROR_NONE)
24   Объявляет — char AnsiErrorBuffer[256];
25   Вызывает ERR_error_string_n(Error, AnsiErrorBuffer, UE_ARRAY_COUNT(AnsiErrorBuffer) - 1)
26   Записывает в AnsiErrorBuffer[UE_ARRAY_COUNT(AnsiErrorBuffer) - 1] значение '\0'
28   Записывает в SslErrorString значение ANSI_TO_TCHAR(AnsiErrorBuffer)
30 Возвращает SslErrorString
```

<a id="sym-1505017"></a>

## GetSslErrorString

Source/Runtime/Online/SSL/Private/SslError.h, строка 10 · prototype

```
FString GetSslErrorString()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505016)

Комментарий исходника

```
Helper to get ssl/crypto error string
```

<a id="sym-1505018"></a>

## FSslManager::FSslManager

Source/Runtime/Online/SSL/Private/SslManager.cpp, строка 21 · function

```
FSslManager::FSslManager()
```

AST · строки 21–24

```
22 Инициализирует — : InitCount(0)
23 Пустое тело функции.
```

<a id="sym-1505019"></a>

## FSslManager::InitializeSsl

Source/Runtime/Online/SSL/Private/SslManager.cpp, строка 26 · function

```
bool FSslManager::InitializeSsl()
```

AST · строки 26–55

```
28 Объявляет — bool bSuccessful = false;
33 Ветка препроцессора — #if IS_MONOLITHIC || UE_MERGED_MODULES
34   Операция — ++ InitCount
35   Если (InitCount == 1)
37     Вызывает UE_LOGF(LogSsl, Log, "Initializing SSL")
39     Вызывает OPENSSL_load_builtin_modules()
42     Вызывает CONF_modules_load_file(NULL, NULL, CONF_MFLAGS_DEFAULT_SECTION | CONF_MFLAGS_IGNORE_MISSING_FILE)
43     Вызывает SSL_load_error_strings()
45     Вызывает SSLeay_add_ssl_algorithms()
46     Вызывает OpenSSL_add_all_algorithms()
47     Записывает в bSuccessful значение true
49   Иначе
51     Записывает в bSuccessful значение true
54 Возвращает bSuccessful
```

<a id="sym-1505020"></a>

## FSslManager::ShutdownSsl

Source/Runtime/Online/SSL/Private/SslManager.cpp, строка 57 · function

```
void FSslManager::ShutdownSsl()
```

AST · строки 57–74

```
59 Ветка препроцессора — #if IS_MONOLITHIC || UE_MERGED_MODULES
60   Операция — -- InitCount
61   Вызывает check(InitCount >= 0)
62   Если (InitCount == 0)
64     Вызывает UE_LOGF(LogSsl, Log, "Shutting down SSL")
65     Вызывает EVP_cleanup()
66     Вызывает CRYPTO_cleanup_all_ex_data()
67     Вызывает ERR_free_strings()
68     Ветка препроцессора — #if OPENSSL_VERSION_NUMBER < 0x10100000L
69       Вызывает ERR_remove_thread_state(NULL)
71     Вызывает CONF_modules_free()
```

<a id="sym-1505021"></a>

## FSslManager::CreateSslContext

Source/Runtime/Online/SSL/Private/SslManager.cpp, строка 76 · function

```
SSL_CTX * FSslManager::CreateSslContext(const FSslContextCreateOptions & CreateOptions)
```

AST · строки 76–131

```
78 Объявляет — SSL_CTX* SslContext = nullptr;
79 Ветка препроцессора — #if IS_MONOLITHIC || UE_MERGED_MODULES
80   Вызывает check(InitCount > 0)
81   Если (InitCount > 0)
83     Объявляет — const SSL_METHOD* SslMethod = SSLv23_client_method();
84     Если (SslMethod)
86       Записывает в SslContext значение SSL_CTX_new(SslMethod)
87       Если (SslContext)
90         Объявляет — int32 RestrictedProtocols = 0;
91         Операция — #define RESTRICT_SSL_TLS_PROTOCOL(EnumVal, OpenSSLBit) \ if (CreateOptions.MinimumProtocol > ESslTlsProtocol::EnumVal || CreateOptions.MaximumProtocol < ESslTlsProtocol::EnumVal) \ {\ RestrictedProtocols |= OpenSSLBit; \ }
97         Вызывает RESTRICT_SSL_TLS_PROTOCOL(SSLv2, SSL_OP_NO_SSLv2)
98         Вызывает RESTRICT_SSL_TLS_PROTOCOL(SSLv3, SSL_OP_NO_SSLv3)
99         Вызывает RESTRICT_SSL_TLS_PROTOCOL(TLSv1, SSL_OP_NO_TLSv1)
100         Вызывает RESTRICT_SSL_TLS_PROTOCOL(TLSv1_1, SSL_OP_NO_TLSv1_1)
101         Вызывает RESTRICT_SSL_TLS_PROTOCOL(TLSv1_2, SSL_OP_NO_TLSv1_2)
102         Операция — static_assert(ESslTlsProtocol::Maximum == ESslTlsProtocol::TLSv1_2, "Implement new protocols above");
104         Операция — #undef RESTRICT_SSL_TLS_PROTOCOL
106         Объявляет — int32 SslContextFlags = 0;
107         Если (!CreateOptions.bAllowCompression)
109           Обновляет SslContextFlags операцией |= с SSL_OP_NO_COMPRESSION
112         Вызывает SSL_CTX_set_options(SslContext, SslContextFlags | RestrictedProtocols)
114         Если (CreateOptions.bAddCertificates)
116           Вызывает FSslModule::Get().GetCertificateManager().AddCertificatesToSslContext(SslContext)
119       Иначе
121         Вызывает UE_LOGF(LogSsl, Warning, "FSslManager::CreateSslContext: Failed to create the SSL context: %ls", *GetSslErrorString())
124     Иначе
126       Вызывает UE_LOGF(LogSsl, Warning, "FSslManager::CreateSslContext: Failed to create method SSLv23_client_method: %ls", *GetSslErrorString())
130 Возвращает SslContext
```

<a id="sym-1505022"></a>

## FSslManager::DestroySslContext

Source/Runtime/Online/SSL/Private/SslManager.cpp, строка 133 · function

```
void FSslManager::DestroySslContext(SSL_CTX * SslContext)
```

AST · строки 133–142

```
135 Ветка препроцессора — #if IS_MONOLITHIC || UE_MERGED_MODULES
136   Вызывает check(InitCount > 0)
137   Если (InitCount > 0)
139     Вызывает SSL_CTX_free(SslContext)
```

<a id="sym-1505023"></a>

## FSslManager::InitializeSsl

Source/Runtime/Online/SSL/Private/SslManager.h, строка 20 · prototype

```
bool FSslManager::InitializeSsl()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505019)

Комментарий исходника

```
~ Begin ISslManager Interface
```

<a id="sym-1505024"></a>

## FSslManager::ShutdownSsl

Source/Runtime/Online/SSL/Private/SslManager.h, строка 21 · prototype

```
void FSslManager::ShutdownSsl()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505020)

<a id="sym-1505025"></a>

## FSslManager::CreateSslContext

Source/Runtime/Online/SSL/Private/SslManager.h, строка 22 · prototype

```
SSL_CTX * FSslManager::CreateSslContext(const FSslContextCreateOptions & CreateOptions)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505021)

<a id="sym-1505026"></a>

## FSslManager::DestroySslContext

Source/Runtime/Online/SSL/Private/SslManager.h, строка 23 · prototype

```
void FSslManager::DestroySslContext(SSL_CTX * SslContext)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505022)

<a id="sym-1505027"></a>

## FSslManager::FSslManager

Source/Runtime/Online/SSL/Private/SslManager.h, строка 28 · prototype

```
FSslManager::FSslManager()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505018)

Комментарий исходника

```
Default constructor
```

<a id="sym-1505028"></a>

## FSslManager::UE_NONCOPYABLE

Source/Runtime/Online/SSL/Private/SslManager.h, строка 30 · prototype

```
FSslManager::UE_NONCOPYABLE(FSslManager)
```

[Одноимённые определения макроса](macros.md#macro-1969)

Комментарий исходника

```
Disable copies
```

<a id="sym-1505029"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/SSL/Private/SslModule.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogSsl)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1505030"></a>

## IMPLEMENT_MODULE

Source/Runtime/Online/SSL/Private/SslModule.cpp, строка 14 · prototype

```
IMPLEMENT_MODULE(FSslModule,SSL)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1505031"></a>

## FSslModule::FSslModule

Source/Runtime/Online/SSL/Private/SslModule.cpp, строка 18 · function

```
FSslModule::FSslModule()
```

AST · строки 18–22

```
19 Инициализирует — : CertificateManagerPtr(nullptr) , SslManagerPtr(nullptr)
21 Пустое тело функции.
```

<a id="sym-1505032"></a>

## FSslModule::StartupModule

Source/Runtime/Online/SSL/Private/SslModule.cpp, строка 24 · function

```
void FSslModule::StartupModule()
```

AST · строки 24–55

```
26 Записывает в Singleton значение this
28 Ветка препроцессора — #if WITH_SSL
29   Записывает в SslManagerPtr значение new FSslManager()
31   Записывает в CertificateManagerPtr значение new FPlatformSslCertificateManager()
33   Вызывает SCOPED_BOOT_TIMING("BuildRootCertificateArray")
34   Вызывает static_cast<FPlatformSslCertificateManager*>(CertificateManagerPtr)->BuildRootCertificateArray()
41   Объявляет — TArray<FString> PinnedPublicKeys;
42   Если (GConfig->GetArray(TEXT("SSL"), TEXT("PinnedPublicKeys"), PinnedPublicKeys, GEngineIni))
44     Перебор — for (const FString& PinnedPublicKey : PinnedPublicKeys)
46       Объявляет — TArray<FString> DomainAndKeys;
47       Вызывает PinnedPublicKey.ParseIntoArray(DomainAndKeys, TEXT(":"))
48       Если (DomainAndKeys.Num() == 2)
50         Вызывает CertificateManagerPtr->SetPinnedPublicKeys(DomainAndKeys[0], DomainAndKeys[1])
```

<a id="sym-1505033"></a>

## FSslModule::ShutdownModule

Source/Runtime/Online/SSL/Private/SslModule.cpp, строка 57 · function

```
void FSslModule::ShutdownModule()
```

AST · строки 57–67

```
59 Ветка препроцессора — #if WITH_SSL
60   Вызывает static_cast<FPlatformSslCertificateManager*>(CertificateManagerPtr)->EmptyRootCertificateArray()
61   Операция — delete CertificateManagerPtr
63   Операция — delete SslManagerPtr
66 Записывает в Singleton значение nullptr
```

<a id="sym-1505034"></a>

## FSslModule::Get

Source/Runtime/Online/SSL/Private/SslModule.cpp, строка 69 · function

```
FSslModule & FSslModule::Get()
```

Границы Ctags · строки 69–78

```
71 Если (Singleton == NULL)
73   Вызывает check(IsInGameThread())
74   Вызывает FModuleManager::LoadModuleChecked<FSslModule>("SSL")
76 Вызывает check(Singleton != NULL)
77 Возвращает *Singleton
```

<a id="sym-1505035"></a>

## FUnixPlatformSslCertificateManager::BuildRootCertificateArray

Source/Runtime/Online/SSL/Private/Unix/UnixPlatformSslCertificateManager.cpp, строка 14 · function

```
void FUnixPlatformSslCertificateManager::BuildRootCertificateArray()
```

AST · строки 14–52

```
16 Вызывает FSslCertificateManager::BuildRootCertificateArray()
18 Объявляет — bool bUsePlatformProvidedCertificates = true;
19 Если (GConfig->GetBool(TEXT("SSL"), TEXT("bUsePlatformProvidedCertificates"), bUsePlatformProvidedCertificates, GEngineIni) && !bUsePlatformProvidedCertificates)
21   Завершает вызов без значения
24 Объявляет — static const TCHAR* KnownBundlePaths[] = { TEXT("/etc/pki/tls/certs/ca-bundle.crt"), TEXT("/etc/ssl/certs/ca-certificates.crt"), TEXT("/etc/ssl/ca-bundle.pem"), };
31 Перебор — for (const TCHAR* CurrentBundle : KnownBundlePaths)
33   Объявляет — FString FileName(CurrentBundle);
34   Вызывает UE_LOGF(LogSsl, Log, "Checking if '%ls' exists", *FileName)
36   Если (FPaths::FileExists(FileName))
38     Вызывает UE_LOGF(LogSsl, Log, "Loading certificates from %ls", *FileName)
39     Вызывает AddPEMFileToRootCertificateArray(FileName)
40     Завершает вызов без значения
44 Если (RootCertificateArray.Num() > 0)
46   Вызывает UE_LOGF(LogSsl, Warning, "Unable to find a cert bundle in any of known locations. Platform provided certificates will not be used")
48 Иначе
50   Вызывает UE_LOGF(LogSsl, Warning, "Unable to find a cert bundle in any of known locations. TLS may not work.")
```

<a id="sym-1505036"></a>

## FUnixPlatformSslCertificateManager::BuildRootCertificateArray

Source/Runtime/Online/SSL/Private/Unix/UnixPlatformSslCertificateManager.h, строка 14 · prototype

```
void FUnixPlatformSslCertificateManager::BuildRootCertificateArray()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505035)

<a id="sym-1505037"></a>

## FWindowsPlatformSslCertificateManager::BuildRootCertificateArray

Source/Runtime/Online/SSL/Private/Windows/WindowsPlatformSslCertificateManager.cpp, строка 22 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END void FWindowsPlatformSslCertificateManager::BuildRootCertificateArray()
```

AST · строки 22–69

```
24 Вызывает FSslCertificateManager::BuildRootCertificateArray()
26 Объявляет — bool bUsePlatformProvidedCertificates = true;
27 Если (GConfig->GetBool(TEXT("SSL"), TEXT("bUsePlatformProvidedCertificates"), bUsePlatformProvidedCertificates, GEngineIni) && !bUsePlatformProvidedCertificates)
29   Завершает вызов без значения
33 Объявляет — HCERTSTORE SystemRootStore = CertOpenSystemStoreW(0, L"ROOT");
34 Если (SystemRootStore)
36   Объявляет — PCCERT_CONTEXT CertContext = nullptr;
37   Цикл с условием — while (nullptr != (CertContext = CertEnumCertificatesInStore(SystemRootStore, CertContext)))
39     Если ((CertContext->dwCertEncodingType & X509_ASN_ENCODING) != 0)
41       Если (X509* Certificate = d2i_X509(nullptr, (const unsigned char**)&CertContext->pbCertEncoded, CertContext->cbCertEncoded))
43         Вызывает AddCertificateToRootCertificateArray(Certificate)
45       Иначе
47         Объявляет — TCHAR Name[128];
48         Вызывает CertGetNameString(CertContext, CERT_NAME_SIMPLE_DISPLAY_TYPE, 0, nullptr, Name, UE_ARRAY_COUNT(Name))
49         Вызывает UE_LOGF(LogSsl, Log, "Unable to convert certificate: name:%ls error:%ls", Name, *GetSslErrorString())
52     Иначе
54       Объявляет — TCHAR Name[128];
55       Вызывает CertGetNameString(CertContext, CERT_NAME_SIMPLE_DISPLAY_TYPE, 0, nullptr, Name, UE_ARRAY_COUNT(Name))
56       Вызывает UE_LOGF(LogSsl, Log, "Unhandled certificate encoding: name:%ls encodingType:0x%08x", Name, CertContext->dwCertEncodingType)
59   Вызывает CertCloseStore(SystemRootStore, 0)
61 Иначе
61   Если (RootCertificateArray.Num() > 0)
63     Вызывает UE_LOGF(LogSsl, Warning, "Unable to open ROOT certificate store. Platform provided certificates will not be used")
65   Иначе
67     Вызывает UE_LOGF(LogSsl, Warning, "Unable to open ROOT certificate store. TLS may not work.")
```

<a id="sym-1505038"></a>

## FWindowsPlatformSslCertificateManager::BuildRootCertificateArray

Source/Runtime/Online/SSL/Private/Windows/WindowsPlatformSslCertificateManager.h, строка 14 · prototype

```
void FWindowsPlatformSslCertificateManager::BuildRootCertificateArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1505039"></a>

## ISslCertificateManager::~ISslCertificateManager

Source/Runtime/Online/SSL/Public/Interfaces/ISslCertificateManager.h, строка 19 · prototype

```
ISslCertificateManager::~ISslCertificateManager()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1505040"></a>

## ISslCertificateManager::AddCertificatesToSslContext

Source/Runtime/Online/SSL/Public/Interfaces/ISslCertificateManager.h, строка 28 · prototype

```
void ISslCertificateManager::AddCertificatesToSslContext(SSL_CTX * SslContextPtr) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505041"></a>

## ISslCertificateManager::HasCertificatesAvailable

Source/Runtime/Online/SSL/Public/Interfaces/ISslCertificateManager.h, строка 33 · prototype

```
bool ISslCertificateManager::HasCertificatesAvailable() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505042"></a>

## ISslCertificateManager::ClearAllPinnedPublicKeys

Source/Runtime/Online/SSL/Public/Interfaces/ISslCertificateManager.h, строка 38 · prototype

```
void ISslCertificateManager::ClearAllPinnedPublicKeys()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505043"></a>

## ISslCertificateManager::HasPinnedPublicKeys

Source/Runtime/Online/SSL/Public/Interfaces/ISslCertificateManager.h, строка 43 · prototype

```
bool ISslCertificateManager::HasPinnedPublicKeys() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505044"></a>

## ISslCertificateManager::IsDomainPinned

Source/Runtime/Online/SSL/Public/Interfaces/ISslCertificateManager.h, строка 48 · prototype

```
bool ISslCertificateManager::IsDomainPinned(const FString & Domain)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505045"></a>

## ISslCertificateManager::SetPinnedPublicKeys

Source/Runtime/Online/SSL/Public/Interfaces/ISslCertificateManager.h, строка 56 · prototype

```
void ISslCertificateManager::SetPinnedPublicKeys(const FString & Domain,const FString & PinnedKeyDigests)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505046"></a>

## ISslCertificateManager::VerifySslCertificates

Source/Runtime/Online/SSL/Public/Interfaces/ISslCertificateManager.h, строка 66 · prototype

```
bool ISslCertificateManager::VerifySslCertificates(X509_STORE_CTX * Context,const FString & Domain) const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505047"></a>

## ISslCertificateManager::VerifySslCertificates

Source/Runtime/Online/SSL/Public/Interfaces/ISslCertificateManager.h, строка 76 · prototype

```
bool ISslCertificateManager::VerifySslCertificates(TArray<TArray<uint8,TFixedAllocator<PUBLIC_KEY_DIGEST_SIZE>>> & Digests,const FString & Domain) const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505048"></a>

## ISslManager::~ISslManager

Source/Runtime/Online/SSL/Public/Interfaces/ISslManager.h, строка 57 · prototype

```
ISslManager::~ISslManager()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1505049"></a>

## ISslManager::InitializeSsl

Source/Runtime/Online/SSL/Public/Interfaces/ISslManager.h, строка 64 · prototype

```
bool ISslManager::InitializeSsl()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505050"></a>

## ISslManager::ShutdownSsl

Source/Runtime/Online/SSL/Public/Interfaces/ISslManager.h, строка 69 · prototype

```
void ISslManager::ShutdownSsl()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505051"></a>

## ISslManager::CreateSslContext

Source/Runtime/Online/SSL/Public/Interfaces/ISslManager.h, строка 75 · prototype

```
SSL_CTX * ISslManager::CreateSslContext(const FSslContextCreateOptions & CreateOptions)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505052"></a>

## ISslManager::DestroySslContext

Source/Runtime/Online/SSL/Public/Interfaces/ISslManager.h, строка 81 · prototype

```
void ISslManager::DestroySslContext(SSL_CTX * SslContext)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505053"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/SSL/Public/Ssl.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSsl,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1505054"></a>

## FSslModule::FSslModule

Source/Runtime/Online/SSL/Public/SslModule.h, строка 27 · prototype

```
FSslModule::FSslModule()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505031)

Комментарий исходника

```
Constructor
```

<a id="sym-1505055"></a>

## FSslModule::Get

Source/Runtime/Online/SSL/Public/SslModule.h, строка 35 · prototype

```
FSslModule & FSslModule::Get()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505034)

Комментарий исходника

```
Singleton-like access to this module's interface.  This is just for convenience!
Beware of calling this during the shutdown phase, though.  Your module might have been unloaded already.

@return Returns singleton instance, loading the module on demand if needed
```

<a id="sym-1505056"></a>

## FSslModule::GetCertificateManager

Source/Runtime/Online/SSL/Public/SslModule.h, строка 42 · function

```
ISslCertificateManager & FSslModule::GetCertificateManager()
```

Границы Ctags · строки 42–46

```
44 Вызывает check(CertificateManagerPtr != nullptr)
45 Возвращает *CertificateManagerPtr
```

<a id="sym-1505057"></a>

## FSslModule::GetSslManager

Source/Runtime/Online/SSL/Public/SslModule.h, строка 48 · function

```
ISslManager & FSslModule::GetSslManager()
```

Границы Ctags · строки 48–52

```
50 Вызывает check(SslManagerPtr != nullptr)
51 Возвращает *SslManagerPtr
```

<a id="sym-1505058"></a>

## FSslModule::StartupModule

Source/Runtime/Online/SSL/Public/SslModule.h, строка 62 · prototype

```
void FSslModule::StartupModule()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505032)

Комментарий исходника

```
Called when Http module is loaded
Initialize platform specific parts of Http handling
```

<a id="sym-1505059"></a>

## FSslModule::ShutdownModule

Source/Runtime/Online/SSL/Public/SslModule.h, строка 68 · prototype

```
void FSslModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505033)

Комментарий исходника

```
Called when Http module is unloaded
Shutdown platform specific parts of Http handling
```

<a id="sym-1505060"></a>

## FStompClient::FStompClient

Source/Runtime/Online/Stomp/Private/StompClient.cpp, строка 20 · function

```
FStompClient::FStompClient(const FString & Url,const FTimespan & InPingInterval,const FTimespan & InPongInterval,const FString & OptAuthToken)
```

AST · строки 20–40

```
21 Инициализирует — : IdCounter(0) , PingInterval(InPingInterval) , PongInterval(InPongInterval) , bReportedNoHeartbeatError(false) , bIsConnected(false)
27 Объявляет — TArray<FString> Protocols;
28 Вызывает Protocols.Add(TEXT("v10.stomp"))
29 Вызывает Protocols.Add(TEXT("v11.stomp"))
30 Вызывает Protocols.Add(TEXT("v12.stomp"))
32 Объявляет — TMap<FString, FString> UpgradeHeaders;
33 Если (!OptAuthToken.IsEmpty())
35   Записывает в AuthStrategy значение EAuthStrategy::OnConnectionUpgrade
36   Вызывает UpgradeHeaders.Add(TEXT("Authorization"), OptAuthToken)
39 Записывает в WebSocket значение FWebSocketsModule::Get().CreateWebSocket(Url, Protocols, UpgradeHeaders)
```

<a id="sym-1505061"></a>

## FStompClient::~FStompClient

Source/Runtime/Online/Stomp/Private/StompClient.cpp, строка 42 · function

```
FStompClient::~FStompClient()
```

AST · строки 42–48

```
44 Вызывает WebSocket->OnConnected().RemoveAll(this)
45 Вызывает WebSocket->OnConnectionError().RemoveAll(this)
46 Вызывает WebSocket->OnClosed().RemoveAll(this)
47 Вызывает WebSocket->OnRawMessage().RemoveAll(this)
```

<a id="sym-1505062"></a>

## FStompClient::Connect

Source/Runtime/Online/Stomp/Private/StompClient.cpp, строка 50 · function

```
void FStompClient::Connect(const FStompHeader & Header)
```

AST · строки 50–74

```
52 Объявляет — static const FName LoginHeader("login");
53 Объявляет — static const FName PasscodeHeader("passcode");
54 Объявляет — static const FName HeartbeatHeader("heart-beat");
55 Записывает в ConnectHeader значение Header
56 Если (!ConnectHeader.Contains(HeartbeatHeader))
58   Объявляет — FString HeartbeatValue = FString::FromInt((int32)PingInterval.GetTotalMilliseconds()) + TEXT(",") + FString::FromInt((int32)PongInterval.GetTotalMilliseconds());
59   Вызывает ConnectHeader.Emplace(HeartbeatHeader, HeartbeatValue)
62 Если (ConnectHeader.Contains(LoginHeader))
64   Вызывает checkf(ConnectHeader.Contains(PasscodeHeader) && AuthStrategy != EAuthStrategy::OnConnectionUpgrade, TEXT("Stomp: invalid to pass auth to both constructor and Connect"))
65   Записывает в AuthStrategy значение EAuthStrategy::OnStompConnect
68 Вызывает ConnectHeader.Emplace(TEXT("accept-version"), TEXT("1.0,1.1,1.2"))
69 Вызывает WebSocket->OnConnected().AddSP(this, &FStompClient::HandleWebSocketConnected)
70 Вызывает WebSocket->OnConnectionError().AddSP(this, &FStompClient::HandleWebSocketConnectionError)
71 Вызывает WebSocket->OnClosed().AddSP(this, &FStompClient::HandleWebSocketConnectionClosed)
72 Вызывает WebSocket->OnRawMessage().AddSP(this, &FStompClient::HandleWebSocketData)
73 Вызывает WebSocket->Connect()
```

<a id="sym-1505063"></a>

## FStompClient::Disconnect

Source/Runtime/Online/Stomp/Private/StompClient.cpp, строка 76 · function

```
void FStompClient::Disconnect(const FStompHeader & Header)
```

AST · строки 76–81

```
78 Объявляет — FStompFrame DisconnectFrame (DisconnectCommand, Header);
79 Вызывает WriteFrame(DisconnectFrame, FStompRequestCompleted::CreateSP(this, &FStompClient::HandleDisconnectCompleted))
```

<a id="sym-1505064"></a>

## FStompClient::HandleDisconnectCompleted

Source/Runtime/Online/Stomp/Private/StompClient.cpp, строка 83 · function

```
void FStompClient::HandleDisconnectCompleted(bool bIsSuccess,const FString & Error)
```

AST · строки 83–95

```
85 Если (bIsSuccess)
87   Вызывает UE_LOGF(LogStomp, Verbose, "Successfully disconnected from server")
89 Иначе
91   Вызывает UE_LOGF(LogStomp, Warning, "Error when disconnecting from Stomp server: %ls", *Error)
92   Вызывает OnError().Broadcast(Error)
94 Вызывает WebSocket->Close()
```

<a id="sym-1505065"></a>

## FStompClient::IsConnected

Source/Runtime/Online/Stomp/Private/StompClient.cpp, строка 97 · function

```
bool FStompClient::IsConnected() const
```

AST · строки 97–100

```
99 Возвращает bIsConnected
```

<a id="sym-1505066"></a>

## FStompClient::MakeId

Source/Runtime/Online/Stomp/Private/StompClient.cpp, строка 102 · function

```
FString FStompClient::MakeId(const FStompFrame & Frame)
```

AST · строки 102–105

```
104 Возвращает FString::Printf(TEXT("%s-%llu%s%s"),*(Frame.GetCommand().ToString().Left(3).ToLower()), IdCounter++, SessionId.IsEmpty()?TEXT(""):TEXT("-"), *SessionId)
```

<a id="sym-1505067"></a>

## FStompClient::Subscribe

Source/Runtime/Online/Stomp/Private/StompClient.cpp, строка 107 · function

```
FStompSubscriptionId FStompClient::Subscribe(const FString & Destination,const FStompSubscriptionEvent & EventCallback,const FStompRequestCompleted & CompletionCallback)
```

AST · строки 107–117

```
109 Объявляет — FStompFrame SubscribeFrame (SubscribeCommand);
110 Объявляет — FStompSubscriptionId Id = MakeId(SubscribeFrame);
111 Вызывает Subscriptions.Add(Id, EventCallback)
113 Вызывает SubscribeFrame.GetHeader().Add(TEXT("id"), Id)
114 Вызывает SubscribeFrame.GetHeader().Add(TEXT("destination"), Destination)
115 Вызывает WriteFrame(SubscribeFrame, CompletionCallback)
116 Возвращает Id
```

<a id="sym-1505068"></a>

## FStompClient::Unsubscribe

Source/Runtime/Online/Stomp/Private/StompClient.cpp, строка 119 · function

```
void FStompClient::Unsubscribe(FStompSubscriptionId Subscription,const FStompRequestCompleted & CompletionCallback)
```

AST · строки 119–126

```
121 Вызывает Subscriptions.Remove(Subscription)
123 Объявляет — FStompFrame UnsubscribeFrame (UnsubscribeCommand);
124 Вызывает UnsubscribeFrame.GetHeader().Add(TEXT("id"), Subscription)
125 Вызывает WriteFrame(UnsubscribeFrame, CompletionCallback)
```

<a id="sym-1505069"></a>

## FStompClient::Send

Source/Runtime/Online/Stomp/Private/StompClient.cpp, строка 128 · function

```
void FStompClient::Send(const FString & Destination,const FStompBuffer & Body,const FStompHeader & Header,const FStompRequestCompleted & CompletionCallback)
```

AST · строки 128–134

```
130 Объявляет — FStompFrame Frame(SendCommand, Header, Body);
131 Вызывает Frame.GetHeader().Emplace(TEXT("destination"), Destination)
133 Вызывает WriteFrame(Frame, CompletionCallback)
```

<a id="sym-1505070"></a>

## FStompClient::PingServer

Source/Runtime/Online/Stomp/Private/StompClient.cpp, строка 136 · function

```
void FStompClient::PingServer()
```

AST · строки 136–140

```
138 Объявляет — FStompFrame EmptyFrame;
139 Вызывает WriteFrame(EmptyFrame)
```

<a id="sym-1505071"></a>

## FStompClient::WriteFrame

Source/Runtime/Online/Stomp/Private/StompClient.cpp, строка 142 · function

```
void FStompClient::WriteFrame(FStompFrame & Frame,const FStompRequestCompleted & CompletionCallback)
```

AST · строки 142–158

```
144 Если (CompletionCallback.IsBound())
146   Объявляет — FString ReceiptId = MakeId(Frame);
147   Вызывает Frame.GetHeader().Emplace(TEXT("receipt"), ReceiptId)
148   Вызывает OutstandingRequests.Add(ReceiptId, {CompletionCallback, FDateTime::UtcNow()})
151 Объявляет — FStompBuffer FrameData;
152 Вызывает Frame.Encode(FrameData)
153 Вызывает check(FrameData.Num()>0)
156 Вызывает WebSocket->Send(FrameData.GetData(), FrameData.Num(), false)
157 Записывает в LastSent значение FDateTime::UtcNow()
```

<a id="sym-1505072"></a>

## FStompClient::HandleWebSocketConnected

Source/Runtime/Online/Stomp/Private/StompClient.cpp, строка 160 · function

```
void FStompClient::HandleWebSocketConnected()
```

AST · строки 160–164

```
162 Объявляет — FStompFrame ConnectFrame(ConnectCommand, ConnectHeader);
163 Вызывает WriteFrame(ConnectFrame)
```

<a id="sym-1505073"></a>

## FStompClient::HandleWebSocketConnectionError

Source/Runtime/Online/Stomp/Private/StompClient.cpp, строка 166 · function

```
void FStompClient::HandleWebSocketConnectionError(const FString & Error)
```

AST · строки 166–169

```
168 Вызывает OnConnectionError().Broadcast(Error)
```

<a id="sym-1505074"></a>

## FStompClient::HandleWebSocketConnectionClosed

Source/Runtime/Online/Stomp/Private/StompClient.cpp, строка 171 · function

```
void FStompClient::HandleWebSocketConnectionClosed(int32 Status,const FString & Reason,bool bWasClean)
```

AST · строки 171–178

```
173 Если (bIsConnected)
175   Вызывает OnClosed().Broadcast(Reason)
176   Записывает в bIsConnected значение false
```

<a id="sym-1505075"></a>

## FStompClient::HandleWebSocketData

Source/Runtime/Online/Stomp/Private/StompClient.cpp, строка 180 · function

```
void FStompClient::HandleWebSocketData(const void * Data,SIZE_T Length,SIZE_T BytesRemaining)
```

AST · строки 180–197

```
182 Записывает в LastReceivedPacket значение FDateTime::UtcNow()
183 Если (BytesRemaining == 0 && ReceiveBuffer.Num() == 0)
186   Вызывает HandleIncomingFrame((const uint8*)Data, Length)
188 Иначе
190   Вызывает ReceiveBuffer.Append((const uint8*)Data, Length)
191   Если (BytesRemaining == 0)
193     Вызывает HandleIncomingFrame(ReceiveBuffer.GetData(), ReceiveBuffer.Num())
194     Вызывает ReceiveBuffer.Empty()
```

<a id="sym-1505076"></a>

## FStompClient::HandleIncomingFrame

Source/Runtime/Online/Stomp/Private/StompClient.cpp, строка 199 · function

```
void FStompClient::HandleIncomingFrame(const uint8 * Data,SIZE_T Length)
```

AST · строки 199–306

```
201 Объявляет — static const FName ReceiptHeader("receipt-id");
202 Объявляет — static const FName HeartBeatHeader("heart-beat");
203 Объявляет — static const FName MessageHeader("message");
204 Объявляет — static const FName VersionHeader("version");
205 Объявляет — static const FName SessionHeader("session");
206 Объявляет — static const FName ServerHeader("server");
208 Записывает в LastReceivedFrame значение FDateTime::UtcNow()
209 Записывает в bReportedNoHeartbeatError значение false
211 Объявляет — TSharedRef<FStompFrame> Frame = MakeShareable(new FStompFrame(Data, Length));
212 Объявляет — const FStompCommand& Command = Frame->GetCommand();
213 Объявляет — const FStompHeader& Header = Frame->GetHeader();
214 Если (Command == ConnectedCommand)
217   Объявляет — FString Left, Right;
218   Если (Header.Contains(HeartBeatHeader) && Header[HeartBeatHeader].Split(TEXT(","), &Left, &Right, ESearchCase::CaseSensitive, ESearchDir::FromStart) )
222     Объявляет — int32 ServerPing = Right.IsNumeric() ? FCString::Atoi(*Right) : 0;
223     Объявляет — int32 ServerPong = Left.IsNumeric() ? FCString::Atoi(*Left) : 0;
225     Объявляет — int32 ClientPing = PingInterval.GetTotalMilliseconds();
226     Объявляет — int32 ClientPong = PongInterval.GetTotalMilliseconds();
228     Записывает в PingInterval значение (ServerPing == 0 || ClientPing == 0) ? FTimespan::Zero() : FTimespan::FromMilliseconds(FMath::Max(ServerPing, ClientPing))
229     Записывает в PongInterval значение (ServerPong == 0 || ClientPong == 0) ? FTimespan::Zero() : FTimespan::FromMilliseconds(FMath::Max(ServerPong, ClientPong))
231   Иначе
233     Записывает в PingInterval значение FTimespan::Zero()
234     Записывает в PongInterval значение FTimespan::Zero()
236   Если (Header.Contains(VersionHeader))
239     Записывает в ProtocolVersion значение Header[VersionHeader]
241   Если (Header.Contains(SessionHeader))
243     Записывает в SessionId значение Header[SessionHeader]
245   Если (Header.Contains(ServerHeader))
247     Записывает в ServerString значение Header[ServerHeader]
250   Записывает в bIsConnected значение true
251   Вызывает OnConnected().Broadcast(ProtocolVersion, SessionId, ServerString)
253 Иначе
253   Если (Command == MessageCommand)
255     Объявляет — FStompMessage Message(SharedThis(this), Frame);
256     Объявляет — FStompSubscriptionId Id = Message.GetSubscriptionId();
257     Если (!Subscriptions.Contains(Id))
259       Вызывает UE_LOGF(LogStomp, Warning, "Received a message from %ls with an unknown or unhandled subscription id %ls", *Message.GetDestination(), *Id)
261     Иначе
263       Вызывает Subscriptions[Id].ExecuteIfBound(Message)
266   Иначе
266     Если (Command == ReceiptCommand)
268       Объявляет — const FString& ReceiptId = Header[ReceiptHeader];
269       Если (!OutstandingRequests.Contains(ReceiptId))
271         Вызывает UE_LOGF(LogStomp, Warning, "Got a receipt with an unknown or unhandled recept id %ls", *ReceiptId)
273       Иначе
275         Вызывает OutstandingRequests[ReceiptId].Delegate.ExecuteIfBound(true, FString())
276         Вызывает OutstandingRequests.Remove(ReceiptId)
279     Иначе
279       Если (Command == ErrorCommand)
281         Объявляет — const FString& Message = Header[MessageHeader];
283         Если (! bIsConnected)
285           Вызывает OnConnectionError().Broadcast(Message)
287         Иначе
289           Объявляет — const FString& ReceiptId = Header.Contains(ReceiptHeader)?Header[ReceiptHeader]:FString();
290           Если (!ReceiptId.IsEmpty() && OutstandingRequests.Contains(ReceiptId))
292             Вызывает OutstandingRequests[ReceiptId].Delegate.ExecuteIfBound(false, Message)
293             Вызывает OutstandingRequests.Remove(ReceiptId)
295           Иначе
297             Вызывает OnError().Broadcast(Message)
301       Иначе
301         Если (Command != HeartbeatCommand)
303           Вызывает UE_LOGF(LogStomp, Error, "Got an unknown command %ls", *Command.ToString())
304           Вызывает OnError().Broadcast(FString::Printf(TEXT("Unknown server command %s"), *Command.ToString()))
```

<a id="sym-1505077"></a>

## FStompClient::Tick

Source/Runtime/Online/Stomp/Private/StompClient.cpp, строка 308 · function

```
bool FStompClient::Tick(float DeltaTime)
```

AST · строки 308–347

```
310 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FStompClient_Tick)
312 Если (IsConnected())
314   Объявляет — FDateTime Now = FDateTime::UtcNow();
315   Если ( PingInterval > FTimespan::Zero() && Now - LastSent >= PingInterval )
317     Вызывает PingServer()
320   Если (!bReportedNoHeartbeatError && PongInterval > FTimespan::Zero() && Now - LastReceivedFrame >= PongInterval * (float)MissedServerPongsBeforeError)
323     Записывает в bReportedNoHeartbeatError значение true
324     Вызывает UE_LOGF(LogStomp, Error, "No Stomp heartbeat for %.1f seconds", (Now - LastReceivedFrame).GetTotalSeconds())
325     Если (ReceiveBuffer.Num() != 0)
327       Вызывает UE_LOGF(LogStomp, Log, "Stomp: %d bytes pending, received %.1f seconds ago", ReceiveBuffer.Num(), (Now - LastReceivedPacket).GetTotalSeconds())
332   Объявляет — TArray<FString> ExpiredRequests;
333   Перебор — for (const auto& Item : OutstandingRequests)
335     Если (Item.Value.StartTime - Now >= RequestTimeout)
337       Вызывает ExpiredRequests.Add(Item.Key)
340   Перебор — for (const auto& Key : ExpiredRequests)
342     Вызывает OutstandingRequests[Key].Delegate.ExecuteIfBound(false, TEXT("Request timed out"))
343     Вызывает OutstandingRequests.Remove(Key)
346 Возвращает true
```

<a id="sym-1505078"></a>

## FStompClient::~FStompClient

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 23 · prototype

```
FStompClient::~FStompClient()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505061)

<a id="sym-1505079"></a>

## FStompClient::Tick

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 26 · prototype

```
bool FStompClient::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505077)

Комментарий исходника

```
FTSTickerObjectBase
```

<a id="sym-1505080"></a>

## FStompClient::Connect

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 36 · prototype

```
void FStompClient::Connect(const FStompHeader & Header=FStompHeader ())
```

[Разбор связанной реализации](symbols-1506.md#sym-1505062)

Комментарий исходника

```
Initiate a client connection to the server.
Use this after setting up event handlers or to reconnect after connection errors.

@param Header custom headers to send with the initial CONNECT command.
```

<a id="sym-1505081"></a>

## FStompClient::Disconnect

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 43 · prototype

```
void FStompClient::Disconnect(const FStompHeader & Header=FStompHeader ())
```

[Разбор связанной реализации](symbols-1506.md#sym-1505063)

Комментарий исходника

```
Disconnect from the server.

@param Header custom headers to send with the DISCONNECT command.
```

<a id="sym-1505082"></a>

## FStompClient::IsConnected

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 48 · prototype

```
bool FStompClient::IsConnected() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505065)

Комментарий исходника

```
Inquire if this instance is connected to a server.
```

<a id="sym-1505083"></a>

## FStompClient::Subscribe

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 53 · prototype

```
FStompSubscriptionId FStompClient::Subscribe(const FString & Destination,const FStompSubscriptionEvent & EventCallback,const FStompRequestCompleted & CompletionCallback=FStompRequestCompleted ())
```

[Разбор связанной реализации](symbols-1506.md#sym-1505067)

Комментарий исходника

```
Subscribe to an event
```

<a id="sym-1505084"></a>

## FStompClient::Unsubscribe

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 58 · prototype

```
void FStompClient::Unsubscribe(FStompSubscriptionId Subscription,const FStompRequestCompleted & CompletionCallback=FStompRequestCompleted ())
```

[Разбор связанной реализации](symbols-1506.md#sym-1505068)

Комментарий исходника

```
Unsubscribe from an event
```

<a id="sym-1505085"></a>

## FStompClient::Send

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 63 · prototype

```
void FStompClient::Send(const FString & Destination,const FStompBuffer & Body,const FStompHeader & Header=FStompHeader (),const FStompRequestCompleted & CompletionCallback=FStompRequestCompleted ())
```

[Разбор связанной реализации](symbols-1506.md#sym-1505069)

Комментарий исходника

```
Emit an event to a destination
```

<a id="sym-1505086"></a>

## FStompClient::DECLARE_DERIVED_EVENT

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 69 · prototype

```
FStompClient::DECLARE_DERIVED_EVENT(FStompClient,IStompClient::FStompClientConnectedEvent,FStompClientConnectedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Delegate called when a connection been established successfully.
```

<a id="sym-1505087"></a>

## FStompClient::OnConnected

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 70 · function

```
FStompClientConnectedEvent & FStompClient::OnConnected()
```

Границы Ctags · строки 70–73

```
72 Возвращает ConnectedEvent
```

<a id="sym-1505088"></a>

## FStompClient::DECLARE_DERIVED_EVENT

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 79 · prototype

```
FStompClient::DECLARE_DERIVED_EVENT(FStompClient,IStompClient::FStompClientConnectionErrorEvent,FStompClientConnectionErrorEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Delegate called when a connection could not be established.
```

<a id="sym-1505089"></a>

## FStompClient::OnConnectionError

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 80 · function

```
FStompClientConnectionErrorEvent & FStompClient::OnConnectionError()
```

Границы Ctags · строки 80–83

```
82 Возвращает ConnectionErrorEvent
```

<a id="sym-1505090"></a>

## FStompClient::DECLARE_DERIVED_EVENT

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 89 · prototype

```
FStompClient::DECLARE_DERIVED_EVENT(FStompClient,IStompClient::FStompClientErrorEvent,FStompClientErrorEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Delegate called when an error is received from the server.
```

<a id="sym-1505091"></a>

## FStompClient::OnError

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 90 · function

```
FStompClientErrorEvent & FStompClient::OnError()
```

Границы Ctags · строки 90–93

```
92 Возвращает ErrorEvent
```

<a id="sym-1505092"></a>

## FStompClient::DECLARE_DERIVED_EVENT

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 99 · prototype

```
FStompClient::DECLARE_DERIVED_EVENT(FStompClient,IStompClient::FStompClientClosedEvent,FStompClientClosedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Delegate called when a connection has been closed.
```

<a id="sym-1505093"></a>

## FStompClient::OnClosed

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 100 · function

```
FStompClientClosedEvent & FStompClient::OnClosed()
```

Границы Ctags · строки 100–103

```
102 Возвращает ClosedEvent
```

<a id="sym-1505094"></a>

## FStompClient::FStompClient

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 105 · prototype

```
FStompClient::FStompClient(const FString & Url,const FTimespan & InPingInterval,const FTimespan & InPongInterval,const FString & OptAuthToken)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505060)

<a id="sym-1505095"></a>

## FStompClient::MakeId

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 107 · prototype

```
FString FStompClient::MakeId(const class FStompFrame & Frame)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505066)

<a id="sym-1505096"></a>

## FStompClient::WriteFrame

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 108 · prototype

```
void FStompClient::WriteFrame(class FStompFrame & Frame,const FStompRequestCompleted & CompletionCallback=FStompRequestCompleted ())
```

[Разбор связанной реализации](symbols-1506.md#sym-1505071)

<a id="sym-1505097"></a>

## FStompClient::PingServer

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 109 · prototype

```
void FStompClient::PingServer()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505070)

<a id="sym-1505098"></a>

## FStompClient::HandleWebSocketConnected

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 112 · prototype

```
void FStompClient::HandleWebSocketConnected()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505072)

Комментарий исходника

```
WS event handlers
```

<a id="sym-1505099"></a>

## FStompClient::HandleWebSocketConnectionError

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 113 · prototype

```
void FStompClient::HandleWebSocketConnectionError(const FString & Error)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505073)

<a id="sym-1505100"></a>

## FStompClient::HandleWebSocketConnectionClosed

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 114 · prototype

```
void FStompClient::HandleWebSocketConnectionClosed(int32 Status,const FString & Reason,bool bWasClean)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505074)

<a id="sym-1505101"></a>

## FStompClient::HandleWebSocketData

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 115 · prototype

```
void FStompClient::HandleWebSocketData(const void * Data,SIZE_T Length,SIZE_T BytesRemaining)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505075)

<a id="sym-1505102"></a>

## FStompClient::HandleIncomingFrame

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 117 · prototype

```
void FStompClient::HandleIncomingFrame(const uint8 * Data,SIZE_T Length)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505076)

<a id="sym-1505103"></a>

## FStompClient::HandleDisconnectCompleted

Source/Runtime/Online/Stomp/Private/StompClient.h, строка 118 · prototype

```
void FStompClient::HandleDisconnectCompleted(bool bSuccess,const FString & Error)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505064)

<a id="sym-1505104"></a>

## DEFINE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.cpp, строка 12 · prototype

```
DEFINE_COMMAND(Connect)
```

[Одноимённые определения макроса](macros.md#macro-397)

Комментарий исходника

```
note: commands are converted to upper case to send over the wire
```

<a id="sym-1505105"></a>

## DEFINE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.cpp, строка 13 · prototype

```
DEFINE_COMMAND(Connected)
```

[Одноимённые определения макроса](macros.md#macro-397)

<a id="sym-1505106"></a>

## DEFINE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.cpp, строка 14 · prototype

```
DEFINE_COMMAND(Send)
```

[Одноимённые определения макроса](macros.md#macro-397)

<a id="sym-1505107"></a>

## DEFINE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.cpp, строка 15 · prototype

```
DEFINE_COMMAND(Subscribe)
```

[Одноимённые определения макроса](macros.md#macro-397)

<a id="sym-1505108"></a>

## DEFINE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.cpp, строка 16 · prototype

```
DEFINE_COMMAND(Unsubscribe)
```

[Одноимённые определения макроса](macros.md#macro-397)

<a id="sym-1505109"></a>

## DEFINE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.cpp, строка 17 · prototype

```
DEFINE_COMMAND(Begin)
```

[Одноимённые определения макроса](macros.md#macro-397)

<a id="sym-1505110"></a>

## DEFINE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.cpp, строка 18 · prototype

```
DEFINE_COMMAND(Commit)
```

[Одноимённые определения макроса](macros.md#macro-397)

<a id="sym-1505111"></a>

## DEFINE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.cpp, строка 19 · prototype

```
DEFINE_COMMAND(Abort)
```

[Одноимённые определения макроса](macros.md#macro-397)

<a id="sym-1505112"></a>

## DEFINE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.cpp, строка 20 · prototype

```
DEFINE_COMMAND(Ack)
```

[Одноимённые определения макроса](macros.md#macro-397)

<a id="sym-1505113"></a>

## DEFINE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.cpp, строка 21 · prototype

```
DEFINE_COMMAND(Nack)
```

[Одноимённые определения макроса](macros.md#macro-397)

<a id="sym-1505114"></a>

## DEFINE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.cpp, строка 22 · prototype

```
DEFINE_COMMAND(Disconnect)
```

[Одноимённые определения макроса](macros.md#macro-397)

<a id="sym-1505115"></a>

## DEFINE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.cpp, строка 23 · prototype

```
DEFINE_COMMAND(Message)
```

[Одноимённые определения макроса](macros.md#macro-397)

<a id="sym-1505116"></a>

## DEFINE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.cpp, строка 24 · prototype

```
DEFINE_COMMAND(Receipt)
```

[Одноимённые определения макроса](macros.md#macro-397)

<a id="sym-1505117"></a>

## DEFINE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.cpp, строка 25 · prototype

```
DEFINE_COMMAND(Error)
```

[Одноимённые определения макроса](macros.md#macro-397)

<a id="sym-1505118"></a>

## DECLARE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.h, строка 15 · prototype

```
DECLARE_COMMAND(Heartbeat)
```

[Одноимённые определения макроса](macros.md#macro-244)

<a id="sym-1505119"></a>

## DECLARE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.h, строка 16 · prototype

```
DECLARE_COMMAND(Connect)
```

[Одноимённые определения макроса](macros.md#macro-244)

<a id="sym-1505120"></a>

## DECLARE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.h, строка 17 · prototype

```
DECLARE_COMMAND(Connected)
```

[Одноимённые определения макроса](macros.md#macro-244)

<a id="sym-1505121"></a>

## DECLARE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.h, строка 18 · prototype

```
DECLARE_COMMAND(Send)
```

[Одноимённые определения макроса](macros.md#macro-244)

<a id="sym-1505122"></a>

## DECLARE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.h, строка 19 · prototype

```
DECLARE_COMMAND(Subscribe)
```

[Одноимённые определения макроса](macros.md#macro-244)

<a id="sym-1505123"></a>

## DECLARE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.h, строка 20 · prototype

```
DECLARE_COMMAND(Unsubscribe)
```

[Одноимённые определения макроса](macros.md#macro-244)

<a id="sym-1505124"></a>

## DECLARE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.h, строка 21 · prototype

```
DECLARE_COMMAND(Begin)
```

[Одноимённые определения макроса](macros.md#macro-244)

<a id="sym-1505125"></a>

## DECLARE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.h, строка 22 · prototype

```
DECLARE_COMMAND(Commit)
```

[Одноимённые определения макроса](macros.md#macro-244)

<a id="sym-1505126"></a>

## DECLARE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.h, строка 23 · prototype

```
DECLARE_COMMAND(Abort)
```

[Одноимённые определения макроса](macros.md#macro-244)

<a id="sym-1505127"></a>

## DECLARE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.h, строка 24 · prototype

```
DECLARE_COMMAND(Ack)
```

[Одноимённые определения макроса](macros.md#macro-244)

<a id="sym-1505128"></a>

## DECLARE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.h, строка 25 · prototype

```
DECLARE_COMMAND(Nack)
```

[Одноимённые определения макроса](macros.md#macro-244)

<a id="sym-1505129"></a>

## DECLARE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.h, строка 26 · prototype

```
DECLARE_COMMAND(Disconnect)
```

[Одноимённые определения макроса](macros.md#macro-244)

<a id="sym-1505130"></a>

## DECLARE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.h, строка 27 · prototype

```
DECLARE_COMMAND(Message)
```

[Одноимённые определения макроса](macros.md#macro-244)

<a id="sym-1505131"></a>

## DECLARE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.h, строка 28 · prototype

```
DECLARE_COMMAND(Receipt)
```

[Одноимённые определения макроса](macros.md#macro-244)

<a id="sym-1505132"></a>

## DECLARE_COMMAND

Source/Runtime/Online/Stomp/Private/StompCommand.h, строка 29 · prototype

```
DECLARE_COMMAND(Error)
```

[Одноимённые определения макроса](macros.md#macro-244)

<a id="sym-1505133"></a>

## __anonc01850670111::MatchDelimiter

Source/Runtime/Online/Stomp/Private/StompFrame.cpp, строка 14 · function

```
const uint8 * __anonc01850670111::MatchDelimiter(uint8 Element,const char * Delimiters)
```

AST · строки 14–18

```
16 Объявляет — const uint8* Found = (const uint8*)FCStringAnsi::Strchr((const char*)Delimiters, Element);
17 Возвращает Found
```

<a id="sym-1505134"></a>

## __anonc01850670111::ReadValue

Source/Runtime/Online/Stomp/Private/StompFrame.cpp, строка 20 · function

```
uint8 __anonc01850670111::ReadValue(const uint8 * In,SIZE_T Length,SIZE_T & Index,FStompBuffer & Buffer,const char * Delimiters="\n",bool bAllowEscaping=true)
```

AST · строки 20–55

```
22 Объявляет — bool bEscapeNext = false;
23 Объявляет — uint8 Retval = '\0';
24 Цикл — for(; Index < Length; Index++)
26   Если (!bEscapeNext)
28     Если (bAllowEscaping && In[Index] == '\\')
30       Записывает в bEscapeNext значение true
31       Переходит к следующей итерации — continue;
33     Объявляет — const uint8* Found = MatchDelimiter(In[Index], Delimiters);
34     Если (Found != nullptr)
36       Записывает в Retval значение *Found
37       Операция — Index++
38       Выходит из ближайшего цикла или switch — break;
41   Вызывает Buffer.Add(In[Index])
42   Записывает в bEscapeNext значение false
47 Если (Retval == '\n' && Buffer.Num() > 0 && Buffer[Buffer.Num()-1] == '\r')
49   Вызывает Buffer.RemoveAt(Buffer.Num()-1)
53 Вызывает Buffer.Add('\0')
54 Возвращает Retval
```

<a id="sym-1505135"></a>

## __anonc01850670111::SkipNewlines

Source/Runtime/Online/Stomp/Private/StompFrame.cpp, строка 57 · function

```
void __anonc01850670111::SkipNewlines(const uint8 * In,SIZE_T Length,SIZE_T & Index)
```

AST · строки 57–63

```
59 Цикл с условием — while (Index < Length && MatchDelimiter(In[Index], "\r\n") != nullptr)
61   Операция — Index++
```

<a id="sym-1505136"></a>

## __anonc01850670111::AppendArray

Source/Runtime/Online/Stomp/Private/StompFrame.cpp, строка 65 · function

```
void __anonc01850670111::AppendArray(FStompBuffer & Out,uint8 * In,SIZE_T Length,bool bShouldEscape)
```

AST · строки 65–82

```
67 Если ( bShouldEscape)
69   Цикл — for (SIZE_T I=0; I<Length; I++)
71     Если (In[I] == ':' || In[I] == '\\' || In[I] == '\n' || In[I] == '\r')
73       Вызывает Out.Add('\\')
75     Вызывает Out.Add(In[I])
78 Иначе
80   Вызывает Out.Append(In, Length)
```

<a id="sym-1505137"></a>

## FStompFrame::FStompFrame

Source/Runtime/Online/Stomp/Private/StompFrame.cpp, строка 86 · function

```
FStompFrame::FStompFrame(const FStompCommand & InCommand,const FStompHeader & InHeader,const FStompBuffer & InBody)
```

AST · строки 86–95

```
87 Инициализирует — : Command(InCommand) , Header(InHeader) , Body(InBody)
91 Если (Body.Num() > 0 && !Header.Contains(ContentLengthHeader))
93   Вызывает Header.Add(ContentLengthHeader, FString::FromInt(Body.Num()))
```

<a id="sym-1505138"></a>

## FStompFrame::FStompFrame

Source/Runtime/Online/Stomp/Private/StompFrame.cpp, строка 97 · function

```
FStompFrame::FStompFrame(const uint8 * Data,SIZE_T Length)
```

AST · строки 97–101

```
98 Инициализирует — : FStompFrame()
100 Вызывает Decode(Data, Length)
```

<a id="sym-1505139"></a>

## FStompFrame::Encode

Source/Runtime/Online/Stomp/Private/StompFrame.cpp, строка 103 · function

```
void FStompFrame::Encode(FStompBuffer & Out) const
```

AST · строки 103–147

```
106 Если (Command == HeartbeatCommand)
108   Вызывает Out.Add('\n')
110   Если (Header.Num() > 0)
112     Вызывает UE_LOGF(LogStomp, Warning, "Ignoring header fields for heartbeat frame.")
114   Если (Body.Num() > 0)
116     Вызывает UE_LOGF(LogStomp, Warning, "Ignoring body for heartbeat frame.")
120 Иначе
123   Объявляет — bool bShouldEscapeFrameHeader = Command != ConnectCommand;
125   Объявляет — FString CommandString = Command.ToString();
126   Вызывает CommandString.ToUpperInline()
127   Объявляет — FTCHARToUTF8 CommandEncoded(*CommandString);
128   Вызывает AppendArray(Out, (uint8*)CommandEncoded.Get(), CommandEncoded.Length(), bShouldEscapeFrameHeader)
129   Вызывает Out.Add('\n')
131   Перебор — for (const TPair<FName, FString>& Element : Header)
133     Объявляет — FString ElementKeyString = Element.Key.ToString();
134     Вызывает ElementKeyString.ToLowerInline()
135     Объявляет — FTCHARToUTF8 HeaderNameEncoded(*ElementKeyString);
136     Объявляет — FTCHARToUTF8 HeaderValueEncoded(*Element.Value);
137     Вызывает AppendArray(Out, (uint8*)HeaderNameEncoded.Get(), HeaderNameEncoded.Length(), bShouldEscapeFrameHeader)
138     Вызывает Out.Add(':')
139     Вызывает AppendArray(Out, (uint8*)HeaderValueEncoded.Get(), HeaderValueEncoded.Length(), bShouldEscapeFrameHeader)
140     Вызывает Out.Add('\n')
143   Вызывает Out.Add('\n')
144   Вызывает Out.Append(Body)
145   Вызывает Out.Add('\0')
```

<a id="sym-1505140"></a>

## FStompFrame::Decode

Source/Runtime/Online/Stomp/Private/StompFrame.cpp, строка 150 · function

```
void FStompFrame::Decode(const uint8 * In,SIZE_T Length)
```

AST с фрагментами · строки 150–234

```
153 Если (Length > 0 && In[Length-1] == 0)
155   Операция — Length--
158 Объявляет — FStompBuffer Buffer;
159 Объявляет — SIZE_T Index = 0;
161 Вызывает SkipNewlines(In, Length, Index)
164 Если (Index >= Length)
166   Записывает в Command значение HeartbeatCommand
167   Завершает вызов без значения
171 Вызывает ReadValue(In, Length, Index, Buffer)
172 Записывает в Command значение UTF8_TO_TCHAR(Buffer.GetData())
174 Если (Index >= Length)
176   Вызывает UE_LOGF(LogStomp, Warning, "Stomp command '%ls' received without any headers", *Command.ToString().ToUpper())
177   Завершает вызов без значения
180 Цикл с условием — while(Index < Length)
182   Объявляет — const uint8* Junk = In+Index;
183   Вызывает Buffer.Empty()
184   Объявляет — uint8 Delimiter = ReadValue(In, Length, Index, Buffer, "\n:");
185   Объявляет — FName HeaderName = UTF8_TO_TCHAR(Buffer.GetData());
187   Если (Delimiter == ':')
189     Вызывает Buffer.Empty()
190     Вызывает ReadValue(In, Length, Index, Buffer)
191     Вызывает Header.Add(HeaderName, UTF8_TO_TCHAR(Buffer.GetData()))
193   Иначе
193     Если (HeaderName == FName())
196       Выходит из ближайшего цикла или switch — break;
198     Иначе
200       Вызывает UE_LOGF(LogStomp, Warning, "Encountered header line with no colons, '%ls'.", *HeaderName.ToString()) Header.Add(HeaderName, TEXT(""))
206 Если (Header.Contains(ContentLengthHeader))
208   Объявляет — SIZE_T ContentLength = FCString::Atoi(*Header[ContentLengthHeader]);
209   Если (ContentLength > Length - Index)
211     Записывает в ContentLength значение Length - Index
212     Вызывает UE_LOG(LogStomp, Warning, TEXT("Warning truncating body. Content-length says %s but only %" SIZE_T_FMT " bytes remain"), *Header[ContentLengthHeader], ContentLength)
214   Вызывает Body.Append(In+Index, ContentLength)
215   Обновляет Index операцией += с ContentLength
217 Иначе
220   Вызывает ReadValue(In, Length, Index, Body, "", false)
224 Вызывает Header.Emplace(ContentLengthHeader, FString::FromInt(Body.Num()))
227 Вызывает SkipNewlines(In, Length, Index)
230 Если (Index < Length)
232   Вызывает UE_LOG(LogStomp, Warning, TEXT("%" SIZE_T_FMT " bytes of junk data at end of frame. Was the content-length header missing or wrong?"), Length-Index)
```

<a id="sym-1505141"></a>

## FStompFrame::FStompFrame

Source/Runtime/Online/Stomp/Private/StompFrame.h, строка 19 · prototype

```
FStompFrame::FStompFrame(const FStompCommand & Command=HeartbeatCommand,const FStompHeader & Header=FStompHeader (),const FStompBuffer & Body=FStompBuffer ())
```

[Разбор связанной реализации](symbols-1506.md#sym-1505137)

Комментарий исходника

```
Create a frame for sending to the server
```

<a id="sym-1505142"></a>

## FStompFrame::FStompFrame

Source/Runtime/Online/Stomp/Private/StompFrame.h, строка 22 · prototype

```
FStompFrame::FStompFrame(const uint8 * Data,SIZE_T Length)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505138)

Комментарий исходника

```
Parse a frame from the server
```

<a id="sym-1505143"></a>

## FStompFrame::GetCommand

Source/Runtime/Online/Stomp/Private/StompFrame.h, строка 24 · function

```
const FStompCommand & FStompFrame::GetCommand() const
```

Границы Ctags · строки 24–27

```
26 Возвращает Command
```

<a id="sym-1505144"></a>

## FStompFrame::GetHeader

Source/Runtime/Online/Stomp/Private/StompFrame.h, строка 29 · function

```
FStompHeader & FStompFrame::GetHeader()
```

Границы Ctags · строки 29–32

```
31 Возвращает Header
```

<a id="sym-1505145"></a>

## FStompFrame::GetBody

Source/Runtime/Online/Stomp/Private/StompFrame.h, строка 34 · function

```
FStompBuffer & FStompFrame::GetBody()
```

Границы Ctags · строки 34–37

```
36 Возвращает Body
```

<a id="sym-1505146"></a>

## FStompFrame::Encode

Source/Runtime/Online/Stomp/Private/StompFrame.h, строка 39 · prototype

```
void FStompFrame::Encode(FStompBuffer & Out) const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505139)

<a id="sym-1505147"></a>

## FStompFrame::Decode

Source/Runtime/Online/Stomp/Private/StompFrame.h, строка 41 · prototype

```
void FStompFrame::Decode(const uint8 * In,SIZE_T Length)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505140)

<a id="sym-1505148"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/Stomp/Private/StompLog.h, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStomp,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1505149"></a>

## FStompMessage::Ack

Source/Runtime/Online/Stomp/Private/StompMessage.cpp, строка 8 · function

```
void FStompMessage::Ack(const FStompHeader & Header,const FStompRequestCompleted & CompletionCallback) const
```

AST · строки 8–17

```
10 Объявляет — TSharedPtr<FStompClient> Client = ClientPtr.Pin();
11 Если (Client.IsValid())
13   Объявляет — FStompFrame AckFrame (AckCommand, Header);
14   Вызывает AckFrame.GetHeader().Emplace(TEXT("id"), GetAckId())
15   Вызывает Client->WriteFrame(AckFrame, CompletionCallback)
```

<a id="sym-1505150"></a>

## FStompMessage::Nack

Source/Runtime/Online/Stomp/Private/StompMessage.cpp, строка 19 · function

```
void FStompMessage::Nack(const FStompHeader & Header,const FStompRequestCompleted & CompletionCallback) const
```

AST · строки 19–28

```
21 Объявляет — TSharedPtr<FStompClient> Client = ClientPtr.Pin();
22 Если (Client.IsValid())
24   Объявляет — FStompFrame NackFrame (NackCommand, Header);
25   Вызывает NackFrame.GetHeader().Emplace(TEXT("id"), GetAckId())
26   Вызывает Client->WriteFrame(NackFrame, CompletionCallback)
```

<a id="sym-1505151"></a>

## FStompMessage::GetHeader

Source/Runtime/Online/Stomp/Private/StompMessage.cpp, строка 30 · function

```
const FStompHeader & FStompMessage::GetHeader() const
```

Возвращает результат Frame->GetHeader без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 30–33

```
32 Возвращает Frame->GetHeader()
```

<a id="sym-1505152"></a>

## FStompMessage::GetBodyAsString

Source/Runtime/Online/Stomp/Private/StompMessage.cpp, строка 35 · function

```
FString FStompMessage::GetBodyAsString() const
```

AST · строки 35–41

```
38 Объявляет — FStompBuffer& Body = Frame->GetBody();
39 Объявляет — FUTF8ToTCHAR Convert((ANSICHAR*)Body.GetData(), Body.Num());
40 Возвращает FString::ConstructFromPtrSize(Convert.Get(), Convert.Length())
```

<a id="sym-1505153"></a>

## FStompMessage::GetRawBody

Source/Runtime/Online/Stomp/Private/StompMessage.cpp, строка 43 · function

```
const uint8 * FStompMessage::GetRawBody() const
```

AST · строки 43–46

```
45 Возвращает Frame->GetBody().GetData()
```

<a id="sym-1505154"></a>

## FStompMessage::GetRawBodyLength

Source/Runtime/Online/Stomp/Private/StompMessage.cpp, строка 48 · function

```
SIZE_T FStompMessage::GetRawBodyLength() const
```

AST · строки 48–51

```
50 Возвращает Frame->GetBody().Num()
```

<a id="sym-1505155"></a>

## FStompMessage::~FStompMessage

Source/Runtime/Online/Stomp/Private/StompMessage.h, строка 20 · prototype

```
FStompMessage::~FStompMessage()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1505156"></a>

## FStompMessage::Ack

Source/Runtime/Online/Stomp/Private/StompMessage.h, строка 22 · prototype

```
void FStompMessage::Ack(const FStompHeader & Header=FStompHeader (),const FStompRequestCompleted & CompletionCallback=FStompRequestCompleted ()) const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505149)

<a id="sym-1505157"></a>

## FStompMessage::Nack

Source/Runtime/Online/Stomp/Private/StompMessage.h, строка 23 · prototype

```
void FStompMessage::Nack(const FStompHeader & Header=FStompHeader (),const FStompRequestCompleted & CompletionCallback=FStompRequestCompleted ()) const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505150)

<a id="sym-1505158"></a>

## FStompMessage::GetHeader

Source/Runtime/Online/Stomp/Private/StompMessage.h, строка 25 · prototype

```
const FStompHeader & FStompMessage::GetHeader() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505151)

<a id="sym-1505159"></a>

## FStompMessage::GetBodyAsString

Source/Runtime/Online/Stomp/Private/StompMessage.h, строка 26 · prototype

```
FString FStompMessage::GetBodyAsString() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505152)

<a id="sym-1505160"></a>

## FStompMessage::GetRawBody

Source/Runtime/Online/Stomp/Private/StompMessage.h, строка 27 · prototype

```
const uint8 * FStompMessage::GetRawBody() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505153)

<a id="sym-1505161"></a>

## FStompMessage::GetRawBodyLength

Source/Runtime/Online/Stomp/Private/StompMessage.h, строка 28 · prototype

```
SIZE_T FStompMessage::GetRawBodyLength() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505154)

<a id="sym-1505162"></a>

## FStompMessage::GetSubscriptionId

Source/Runtime/Online/Stomp/Private/StompMessage.h, строка 30 · prototype

```
FStompSubscriptionId FStompMessage::GetSubscriptionId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1505163"></a>

## FStompMessage::GetDestination

Source/Runtime/Online/Stomp/Private/StompMessage.h, строка 31 · prototype

```
FString FStompMessage::GetDestination() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1505164"></a>

## FStompMessage::GetMessageId

Source/Runtime/Online/Stomp/Private/StompMessage.h, строка 32 · prototype

```
FString FStompMessage::GetMessageId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1505165"></a>

## FStompMessage::GetAckId

Source/Runtime/Online/Stomp/Private/StompMessage.h, строка 33 · prototype

```
FString FStompMessage::GetAckId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1505166"></a>

## FStompMessage::FStompMessage

Source/Runtime/Online/Stomp/Private/StompMessage.h, строка 36 · function

```
FStompMessage::FStompMessage(const TSharedRef<FStompClient> & InClient,const TSharedRef<FStompFrame> & InFrame)
```

AST · строки 36–39

```
37 Инициализирует — : ClientPtr(InClient) , Frame(InFrame)
39 Пустое тело функции.
```

<a id="sym-1505167"></a>

## IMPLEMENT_MODULE

Source/Runtime/Online/Stomp/Private/StompModule.cpp, строка 9 · prototype

```
IMPLEMENT_MODULE(FStompModule,Stomp)
```

[Одноимённые определения макроса](macros.md#macro-656)

Комментарий исходника

```
FStompModule
```

<a id="sym-1505168"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/Stomp/Private/StompModule.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogStomp)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1505169"></a>

## FStompModule::StartupModule

Source/Runtime/Online/Stomp/Private/StompModule.cpp, строка 25 · function

```
void FStompModule::StartupModule()
```

AST · строки 25–31

```
27 Ветка препроцессора — #if WITH_STOMP
28   Вызывает FModuleManager::LoadModuleChecked<FWebSocketsModule>("WebSockets")
29   Записывает в Singleton значение this
```

<a id="sym-1505170"></a>

## FStompModule::ShutdownModule

Source/Runtime/Online/Stomp/Private/StompModule.cpp, строка 33 · function

```
void FStompModule::ShutdownModule()
```

Выполняет присваивание Singleton из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–36

```
35 Записывает в Singleton значение nullptr
```

<a id="sym-1505171"></a>

## FStompModule::Get

Source/Runtime/Online/Stomp/Private/StompModule.cpp, строка 38 · function

```
FStompModule & FStompModule::Get()
```

Границы Ctags · строки 38–41

```
40 Возвращает *Singleton
```

<a id="sym-1505172"></a>

## FStompModule::CreateClient

Source/Runtime/Online/Stomp/Private/StompModule.cpp, строка 45 · function

```
TSharedRef<IStompClient> FStompModule::CreateClient(const FString & Url,const FString & OptAuthToken)
```

AST · строки 45–50

```
48 Объявляет — static const int RequestedServerHeartbeatInterval = 0;
49 Возвращает MakeShareable(new FStompClient(Url, DefaultPingInterval, RequestedServerHeartbeatInterval, OptAuthToken))
```

<a id="sym-1505173"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Online/Stomp/Public/IStompClient.h, строка 12 · prototype

```
DECLARE_DELEGATE_OneParam(FStompSubscriptionEvent,const IStompMessage &)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FStompSubscriptionEvent,const IStompMessage &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1505174"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Online/Stomp/Public/IStompClient.h, строка 13 · prototype

```
DECLARE_DELEGATE_TwoParams(FStompRequestCompleted,bool,const FString &)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FStompRequestCompleted,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1505175"></a>

## IStompClient::~IStompClient

Source/Runtime/Online/Stomp/Public/IStompClient.h, строка 19 · prototype

```
IStompClient::~IStompClient()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1505176"></a>

## IStompClient::Connect

Source/Runtime/Online/Stomp/Public/IStompClient.h, строка 27 · prototype

```
void IStompClient::Connect(const FStompHeader & Header=FStompHeader ())
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505177"></a>

## IStompClient::Disconnect

Source/Runtime/Online/Stomp/Public/IStompClient.h, строка 34 · prototype

```
void IStompClient::Disconnect(const FStompHeader & Header=FStompHeader ())
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505178"></a>

## IStompClient::IsConnected

Source/Runtime/Online/Stomp/Public/IStompClient.h, строка 39 · prototype

```
bool IStompClient::IsConnected() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505179"></a>

## IStompClient::Subscribe

Source/Runtime/Online/Stomp/Public/IStompClient.h, строка 48 · prototype

```
FStompSubscriptionId IStompClient::Subscribe(const FString & Destination,const FStompSubscriptionEvent & EventCallback,const FStompRequestCompleted & CompletionCallback=FStompRequestCompleted ())
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505180"></a>

## IStompClient::Unsubscribe

Source/Runtime/Online/Stomp/Public/IStompClient.h, строка 56 · prototype

```
void IStompClient::Unsubscribe(FStompSubscriptionId Subscription,const FStompRequestCompleted & CompletionCallback=FStompRequestCompleted ())
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505181"></a>

## IStompClient::Send

Source/Runtime/Online/Stomp/Public/IStompClient.h, строка 65 · function

```
void IStompClient::Send(const FString & Destination,const FString & Body,const FStompHeader & Header=FStompHeader (),const FStompRequestCompleted & CompletionCallback=FStompRequestCompleted ())
```

AST · строки 65–71

```
67 Объявляет — FTCHARToUTF8 Convert(*Body);
68 Объявляет — FStompBuffer Encoded;
69 Вызывает Encoded.Append((uint8*)Convert.Get(), Convert.Length())
70 Вызывает Send(Destination, Encoded, Header, CompletionCallback)
```

<a id="sym-1505182"></a>

## IStompClient::Send

Source/Runtime/Online/Stomp/Public/IStompClient.h, строка 80 · prototype

```
void IStompClient::Send(const FString & Destination,const FStompBuffer & Body,const FStompHeader & Header=FStompHeader (),const FStompRequestCompleted & CompletionCallback=FStompRequestCompleted ())
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505183"></a>

## IStompClient::Send

Source/Runtime/Online/Stomp/Public/IStompClient.h, строка 83 · function

```
void IStompClient::Send(const FString & Destination,const FString & Body,const FStompRequestCompleted & CompletionCallback)
```

AST · строки 83–86

```
85 Вызывает Send(Destination, Body, FStompHeader(), CompletionCallback)
```

<a id="sym-1505184"></a>

## IStompClient::Send

Source/Runtime/Online/Stomp/Public/IStompClient.h, строка 88 · function

```
void IStompClient::Send(const FString & Destination,const FStompBuffer & Body,const FStompRequestCompleted & CompletionCallback)
```

AST · строки 88–91

```
90 Вызывает Send(Destination, Body, FStompHeader(), CompletionCallback)
```

<a id="sym-1505185"></a>

## IStompClient::DECLARE_EVENT_ThreeParams

Source/Runtime/Online/Stomp/Public/IStompClient.h, строка 100 · prototype

```
IStompClient::DECLARE_EVENT_ThreeParams(IStompClient,FStompClientConnectedEvent,const FString &,const FString &,const FString &)
```

Явное объявление · строки 100–100

```
Объявляет событие. Аргументы объявления — (IStompClient,FStompClientConnectedEvent,const FString &,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1505186"></a>

## IStompClient::OnConnected

Source/Runtime/Online/Stomp/Public/IStompClient.h, строка 101 · prototype

```
FStompClientConnectedEvent & IStompClient::OnConnected()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505187"></a>

## IStompClient::DECLARE_EVENT_OneParam

Source/Runtime/Online/Stomp/Public/IStompClient.h, строка 107 · prototype

```
IStompClient::DECLARE_EVENT_OneParam(IStompClient,FStompClientConnectionErrorEvent,const FString &)
```

Явное объявление · строки 107–107

```
Объявляет событие. Аргументы объявления — (IStompClient,FStompClientConnectionErrorEvent,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1505188"></a>

## IStompClient::OnConnectionError

Source/Runtime/Online/Stomp/Public/IStompClient.h, строка 108 · prototype

```
FStompClientConnectionErrorEvent & IStompClient::OnConnectionError()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505189"></a>

## IStompClient::DECLARE_EVENT_OneParam

Source/Runtime/Online/Stomp/Public/IStompClient.h, строка 114 · prototype

```
IStompClient::DECLARE_EVENT_OneParam(IStompClient,FStompClientErrorEvent,const FString &)
```

Явное объявление · строки 114–114

```
Объявляет событие. Аргументы объявления — (IStompClient,FStompClientErrorEvent,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1505190"></a>

## IStompClient::OnError

Source/Runtime/Online/Stomp/Public/IStompClient.h, строка 115 · prototype

```
FStompClientErrorEvent & IStompClient::OnError()
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505191"></a>

## IStompClient::DECLARE_EVENT_OneParam

Source/Runtime/Online/Stomp/Public/IStompClient.h, строка 121 · prototype

```
IStompClient::DECLARE_EVENT_OneParam(IStompClient,FStompClientClosedEvent,const FString &)
```

Явное объявление · строки 121–121

```
Объявляет событие. Аргументы объявления — (IStompClient,FStompClientClosedEvent,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1505192"></a>

## IStompClient::OnClosed

Source/Runtime/Online/Stomp/Public/IStompClient.h, строка 122 · prototype

```
FStompClientClosedEvent & IStompClient::OnClosed()
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505193"></a>

## IStompMessage::Ack

Source/Runtime/Online/Stomp/Public/IStompMessage.h, строка 14 · prototype

```
void IStompMessage::Ack(const FStompHeader & Header=FStompHeader (),const FStompRequestCompleted & CompletionCallback=FStompRequestCompleted ()) const
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505194"></a>

## IStompMessage::Nack

Source/Runtime/Online/Stomp/Public/IStompMessage.h, строка 15 · prototype

```
void IStompMessage::Nack(const FStompHeader & Header=FStompHeader (),const FStompRequestCompleted & CompletionCallback=FStompRequestCompleted ()) const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505195"></a>

## IStompMessage::Ack

Source/Runtime/Online/Stomp/Public/IStompMessage.h, строка 16 · function

```
void IStompMessage::Ack(const FStompRequestCompleted & CompletionCallback) const
```

AST · строки 16–19

```
18 Вызывает Ack(FStompHeader(), CompletionCallback)
```

<a id="sym-1505196"></a>

## IStompMessage::Nack

Source/Runtime/Online/Stomp/Public/IStompMessage.h, строка 20 · function

```
void IStompMessage::Nack(const FStompRequestCompleted & CompletionCallback) const
```

AST · строки 20–23

```
22 Вызывает Nack(FStompHeader(), CompletionCallback)
```

<a id="sym-1505197"></a>

## IStompMessage::GetHeader

Source/Runtime/Online/Stomp/Public/IStompMessage.h, строка 25 · prototype

```
const FStompHeader & IStompMessage::GetHeader() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505198"></a>

## IStompMessage::GetBodyAsString

Source/Runtime/Online/Stomp/Public/IStompMessage.h, строка 26 · prototype

```
FString IStompMessage::GetBodyAsString() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505199"></a>

## IStompMessage::GetRawBody

Source/Runtime/Online/Stomp/Public/IStompMessage.h, строка 27 · prototype

```
const uint8 * IStompMessage::GetRawBody() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505200"></a>

## IStompMessage::GetRawBodyLength

Source/Runtime/Online/Stomp/Public/IStompMessage.h, строка 28 · prototype

```
SIZE_T IStompMessage::GetRawBodyLength() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505201"></a>

## IStompMessage::GetSubscriptionId

Source/Runtime/Online/Stomp/Public/IStompMessage.h, строка 30 · prototype

```
FStompSubscriptionId IStompMessage::GetSubscriptionId() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505202"></a>

## IStompMessage::GetDestination

Source/Runtime/Online/Stomp/Public/IStompMessage.h, строка 31 · prototype

```
FString IStompMessage::GetDestination() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505203"></a>

## IStompMessage::GetMessageId

Source/Runtime/Online/Stomp/Public/IStompMessage.h, строка 32 · prototype

```
FString IStompMessage::GetMessageId() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505204"></a>

## IStompMessage::GetAckId

Source/Runtime/Online/Stomp/Public/IStompMessage.h, строка 33 · prototype

```
FString IStompMessage::GetAckId() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505205"></a>

## FStompModule::Get

Source/Runtime/Online/Stomp/Public/StompModule.h, строка 29 · prototype

```
FStompModule & FStompModule::Get()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505171)

Комментарий исходника

```
Singleton-like access to this module's interface - this is just for convenience!
Beware of calling this during the shutdown phase, since yuor module might have been unloaded already.

@return Returns singleton instance
```

<a id="sym-1505206"></a>

## FStompModule::CreateClient

Source/Runtime/Online/Stomp/Public/StompModule.h, строка 38 · prototype

```
TSharedRef<IStompClient> FStompModule::CreateClient(const FString & Url,const FString & OptAuthToken=FString ())
```

[Разбор связанной реализации](symbols-1506.md#sym-1505172)

Комментарий исходника

```
Instantiates a new Stomp-over-websockets connection and returns it.

@param Url The URL to which to connect; this should be the URL to which the WebSocket server will respond with Stomp protocol data.
@return new IStompClient instance
```

<a id="sym-1505207"></a>

## FStompModule::StartupModule

Source/Runtime/Online/Stomp/Public/StompModule.h, строка 49 · prototype

```
void FStompModule::StartupModule()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505169)

Комментарий исходника

```
Called when Stomp module is loaded
Initialize implementation specific parts of Stomp handling
```

<a id="sym-1505208"></a>

## FStompModule::ShutdownModule

Source/Runtime/Online/Stomp/Public/StompModule.h, строка 55 · prototype

```
void FStompModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505170)

Комментарий исходника

```
Called when Stomp module is unloaded
Shutdown implementation specific parts of Stomp handling
```

<a id="sym-1505209"></a>

## create_circular_buffer

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 54 · function

```
circular_buffer * create_circular_buffer(int bytes)
```

AST · строки 54–70

```
56 Объявляет — circular_buffer *p;
57 Если ((p = (circular_buffer*)calloc(1, sizeof(circular_buffer))) == NULL)
59   Возвращает NULL
61 Записывает в p->size значение bytes
62 Записывает в p->wp значение p->rp = 0
64 Если ((p->buffer = (char*)calloc(bytes, sizeof(char))) == NULL)
66   Вызывает free (p)
67   Возвращает NULL
69 Возвращает p
```

<a id="sym-1505210"></a>

## checkspace_circular_buffer

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 72 · function

```
int checkspace_circular_buffer(circular_buffer * p,int writeCheck)
```

AST · строки 72–105

```
74 Объявляет — int wp = p->wp, rp = p->rp, size = p->size;
75 Если (writeCheck)
77   Если (wp > rp)
79     Возвращает rp - wp + size - 1
81   Иначе
81     Если (wp < rp)
83       Возвращает rp - wp - 1
85     Иначе
87       Возвращает size - 1
90 Иначе
92   Если (wp > rp)
94     Возвращает wp - rp
96   Иначе
96     Если (wp < rp)
98       Возвращает wp - rp + size
100     Иначе
102       Возвращает 0
```

<a id="sym-1505211"></a>

## read_circular_buffer_bytes

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 107 · function

```
int read_circular_buffer_bytes(circular_buffer * p,char * out,int bytes)
```

AST · строки 107–132

```
109 Объявляет — int remaining;
110 Объявляет — int bytesread, size = p->size;
111 Объявляет — int i=0, rp = p->rp;
112 Объявляет — char *buffer = p->buffer;
114 Если ((remaining = checkspace_circular_buffer(p, 0)) == 0)
116   Возвращает 0
119 Записывает в bytesread значение bytes > remaining ? remaining : bytes
121 Цикл — for(i=0; i < bytesread; i++)
123   Записывает в out[i] значение buffer[rp++]
124   Если (rp == size)
126     Записывает в rp значение 0
129 Записывает в p->rp значение rp
131 Возвращает bytesread
```

<a id="sym-1505212"></a>

## write_circular_buffer_bytes

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 134 · function

```
int write_circular_buffer_bytes(circular_buffer * p,const char * in,int bytes)
```

AST · строки 134–159

```
136 Объявляет — int remaining;
137 Объявляет — int byteswrite, size = p->size;
138 Объявляет — int i=0, wp = p->wp;
139 Объявляет — char *buffer = p->buffer;
141 Если ((remaining = checkspace_circular_buffer(p, 1)) == 0)
143   Возвращает 0
146 Записывает в byteswrite значение bytes > remaining ? remaining : bytes
148 Цикл — for(i=0; i < byteswrite; i++)
150   Записывает в buffer[wp++] значение in[i]
151   Если (wp == size)
153     Записывает в wp значение 0
156 Записывает в p->wp значение wp
158 Возвращает byteswrite
```

<a id="sym-1505213"></a>

## free_circular_buffer

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 161 · function

```
void free_circular_buffer(circular_buffer * p)
```

AST · строки 161–169

```
163 Если (p == NULL)
165   Завершает вызов без значения
167 Вызывает free(p->buffer)
168 Вызывает free(p)
```

<a id="sym-1505214"></a>

## OpenSLRecordBufferQueueCallback

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 177 · prototype

```
void OpenSLRecordBufferQueueCallback(SLAndroidSimpleBufferQueueItf bq,void * context)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505233)

<a id="sym-1505215"></a>

## FreeVoiceCaptureObject

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 178 · prototype

```
void FreeVoiceCaptureObject(IVoiceCapture * VoiceCaptureObj)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505234)

<a id="sym-1505216"></a>

## FreeAllVoiceCaptureObjects

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 179 · prototype

```
void FreeAllVoiceCaptureObjects()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505235)

<a id="sym-1505217"></a>

## FVoiceCaptureOpenSLES::FVoiceCaptureOpenSLES

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 200 · function

```
FVoiceCaptureOpenSLES::FVoiceCaptureOpenSLES()
```

AST · строки 200–214

```
201 Инициализирует — : VoiceCaptureState(EVoiceCaptureState::UnInitialized) , inrb(NULL) , recBuffer(NULL) , inputBuffer(NULL) , inBufSamples(0) #if ANDROIDVOICE_SUPPORTED_PLATFORMS , SL_RecorderBufferQueue(NULL) , SL_EngineObject(NULL) , SL_RecorderObject(NULL) , SL_EngineEngine(NULL)
212 Пустое тело функции.
```

<a id="sym-1505218"></a>

## FVoiceCaptureOpenSLES::~FVoiceCaptureOpenSLES

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 216 · function

```
FVoiceCaptureOpenSLES::~FVoiceCaptureOpenSLES()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает Shutdown()
```

<a id="sym-1505219"></a>

## FVoiceCaptureOpenSLES::InitializeHardware

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 222 · function

```
bool FVoiceCaptureOpenSLES::InitializeHardware(void)
```

AST · строки 222–251

```
224 Ветка препроцессора — #if ANDROIDVOICE_SUPPORTED_PLATFORMS
225   Объявляет — SLresult result;
227   Вызывает UE_LOGF( LogVoiceCapture, Warning, "OpenSLES Initializing HW")
229   Объявляет — SLEngineOption EngineOption[] = { {(SLuint32) SL_ENGINEOPTION_THREADSAFE, (SLuint32) SL_BOOLEAN_TRUE} };
232   Записывает в result значение slCreateEngine( &SL_EngineObject, 1, EngineOption, 0, NULL, NULL)
234   Если (SL_RESULT_SUCCESS != result)
236     Вызывает UE_LOGF( LogVoiceCapture, Error, "Engine create failed %d", int32(result))
240   Записывает в result значение (*SL_EngineObject)->Realize(SL_EngineObject, SL_BOOLEAN_FALSE)
241   Вызывает check(SL_RESULT_SUCCESS == result)
244   Записывает в result значение (*SL_EngineObject)->GetInterface(SL_EngineObject, SL_IID_ENGINE, &SL_EngineEngine)
245   Вызывает check(SL_RESULT_SUCCESS == result)
247   Возвращает true
248   Ветка препроцессора — #else
249     Возвращает false
```

<a id="sym-1505220"></a>

## FVoiceCaptureOpenSLES::Init

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 255 · function

```
bool FVoiceCaptureOpenSLES::Init(const FString & DeviceName,int32 InSampleRate,int32 InNumChannels)
```

AST · строки 255–385

```
257 Ветка препроцессора — #if ANDROIDVOICE_SUPPORTED_PLATFORMS
258   Вызывает UE_LOGF(LogVoiceCapture, Warning, "VoiceModuleAndroid Init")
259   Вызывает check(VoiceCaptureState == EVoiceCaptureState::UnInitialized)
261   Если (InSampleRate < 8000 || InSampleRate > 48000)
263     Вызывает UE_LOGF(LogVoiceCapture, Warning, "Voice capture doesn't support %d hz", InSampleRate)
264     Возвращает false
267   Если (InNumChannels < 0 || InNumChannels > 2)
269     Вызывает UE_LOGF(LogVoiceCapture, Warning, "Voice capture only supports 1 or 2 channels")
270     Возвращает false
273   Если ((inBufSamples = BUFFERFRAMES*InNumChannels) != 0)
275     Если ((inputBuffer = (short *) calloc(inBufSamples, sizeof(short))) == NULL)
277       Возвращает false
281   Если ((inrb = create_circular_buffer(inBufSamples*sizeof(short)*4)) == NULL)
283     Возвращает false
287   Вызывает UAndroidPermissionFunctionLibrary::Initialize()
288   Объявляет — FString Permission = "android.permission.RECORD_AUDIO";
289   Если (!UAndroidPermissionFunctionLibrary::CheckPermission(Permission))
291     Вызывает UE_LOGF(LogVoiceCapture, Warning, "ANDROID PERMISSION: RECORD_AUDIO is not granted.")
292     Возвращает false
296   Вызывает InitializeHardware()
299   Объявляет — SLDataLocator_IODevice loc_dev = {SL_DATALOCATOR_IODEVICE, SL_IODEVICE_AUDIOINPUT, SL_DEFAULTDEVICEID_AUDIOINPUT, NULL};
300   Объявляет — SLDataSource audioSrc = {&loc_dev, NULL};
303   Объявляет — SLDataLocator_AndroidSimpleBufferQueue LocationBuffer = { SL_DATALOCATOR_ANDROIDSIMPLEBUFFERQUEUE, 1 };
306   Объявляет — SLDataFormat_PCM PCM_Format = { SL_DATAFORMAT_PCM, SLuint32(InNumChannels), SLuint32( InSampleRate * 1000 ), SL_PCMSAMPLEFORMAT_FIXED_16, SL_PCMSAMPLEFORMAT_FIXED_16, InNumChannels == 2 ? ( SL_SPEAKER_FRONT_LEFT | SL_SPEAKER_FRONT_RIGHT ) : SL_SPEAKER_FRONT_CENTER, SL_BYTEORDER_LITTLEENDIAN };
311   Объявляет — SLDataSink audioSnk = { &LocationBuffer, &PCM_Format};
315   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Create audio recorder")
316   Объявляет — SLresult result;
317   Объявляет — const SLInterfaceID id[1] = {SL_IID_ANDROIDSIMPLEBUFFERQUEUE};
318   Объявляет — const SLboolean req[1] = {SL_BOOLEAN_TRUE};
319   Записывает в result значение (*SL_EngineEngine)->CreateAudioRecorder(SL_EngineEngine, &(SL_RecorderObject), &audioSrc, &audioSnk, 1, id, req)
323   Если (result != SL_RESULT_SUCCESS)
325     Вызывает UE_LOGF(LogVoiceCapture, Warning, "FAILED OPENSL Create AudioRecorder 0x%x ", result)
326     Возвращает false
329   Записывает в result значение (*SL_RecorderObject)->Realize(SL_RecorderObject, SL_BOOLEAN_FALSE)
332   Если (result != SL_RESULT_SUCCESS)
334     Вызывает UE_LOGF(LogVoiceCapture, Warning, "FAILED OPENSL AudioRecorder Realize 0x%x ", result)
335     Возвращает false
338   Записывает в result значение (*SL_RecorderObject)->GetInterface(SL_RecorderObject, SL_IID_RECORD, &(SL_RecorderRecord))
341   Если (result != SL_RESULT_SUCCESS)
343     Вызывает UE_LOGF(LogVoiceCapture, Warning, "FAILED OPENSL RECORD GetInterface 0x%x ", result)
344     Возвращает false
347   Записывает в result значение (*SL_RecorderObject)->GetInterface(SL_RecorderObject, SL_IID_ANDROIDSIMPLEBUFFERQUEUE, &(SL_RecorderBufferQueue))
350   Если (result != SL_RESULT_SUCCESS)
352     Вызывает UE_LOGF( LogVoiceCapture, Warning,"FAILED OPENSL BUFFER QUEUE GetInterface 0x%x ", result)
353     Возвращает false
356   Вызывает UE_LOGF( LogVoiceCapture, Warning, "OpenSLES SL_RecorderBufferQueue %lld", SL_RecorderBufferQueue)
358   Записывает в result значение (*SL_RecorderBufferQueue)->RegisterCallback(SL_RecorderBufferQueue, OpenSLRecordBufferQueueCallback, (void*)this)
360   Если (result != SL_RESULT_SUCCESS)
362     Вызывает UE_LOGF( LogVoiceCapture, Warning,"FAILED OPENSL BUFFER QUEUE RegisterCallback 0x%x ", result)
363     Возвращает false
366   Записывает в result значение (*SL_RecorderRecord)->SetRecordState(SL_RecorderRecord,SL_RECORDSTATE_RECORDING)
368   Если (result != SL_RESULT_SUCCESS)
370     Вызывает UE_LOGF( LogVoiceCapture, Warning,"FAILED OPENSL Start Recording 0x%x ", result)
371     Возвращает false
374   Если ((recBuffer = (short *) calloc(inBufSamples, sizeof(short))) == NULL)
376     Возвращает false
379   Вызывает (*SL_RecorderBufferQueue)->Enqueue(SL_RecorderBufferQueue, recBuffer,inBufSamples*sizeof(short))
381   Возвращает true
382   Ветка препроцессора — #else
383     Возвращает false
```

<a id="sym-1505221"></a>

## FVoiceCaptureOpenSLES::Shutdown

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 387 · function

```
void FVoiceCaptureOpenSLES::Shutdown()
```

AST · строки 387–442

```
389 Выбор ветви — switch (VoiceCaptureState)
391   Ветка EVoiceCaptureState::Ok
392   Ветка EVoiceCaptureState::NoData
393   Ветка EVoiceCaptureState::Stopping
394   Ветка EVoiceCaptureState::BufferTooSmall
395   Ветка EVoiceCaptureState::Error
396     Вызывает Stop()
397   Ветка EVoiceCaptureState::NotCapturing
398     Записывает в VoiceCaptureState значение EVoiceCaptureState::UnInitialized
399     Выходит из ближайшего цикла или switch — break;
400   Ветка EVoiceCaptureState::UnInitialized
401     Выходит из ближайшего цикла или switch — break;
403   Ветка default
404     Вызывает check(false)
405     Выходит из ближайшего цикла или switch — break;
408 Вызывает free_circular_buffer(inrb)
410 Если (inputBuffer != NULL)
412   Вызывает free(inputBuffer)
413   Записывает в inputBuffer значение NULL
416 Если (recBuffer != NULL)
418   Вызывает free(recBuffer)
419   Записывает в recBuffer значение NULL
422 Ветка препроцессора — #if ANDROIDVOICE_SUPPORTED_PLATFORMS
423   Если (SL_RecorderBufferQueue != NULL)
424     Вызывает (*SL_RecorderBufferQueue)->Clear(SL_RecorderBufferQueue)
425     Записывает в SL_RecorderBufferQueue значение NULL
428   Если (SL_EngineObject != NULL)
429     Вызывает (*SL_EngineObject)->Destroy(SL_EngineObject)
430     Записывает в SL_EngineObject значение NULL
433   Если (SL_RecorderObject != NULL)
434     Вызывает (*SL_RecorderObject)->Destroy(SL_RecorderObject)
435     Записывает в SL_RecorderObject значение NULL
438   Записывает в SL_EngineEngine значение NULL
440   Вызывает FreeVoiceCaptureObject(this)
```

<a id="sym-1505222"></a>

## FVoiceCaptureOpenSLES::Start

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 444 · function

```
bool FVoiceCaptureOpenSLES::Start()
```

AST · строки 444–449

```
446 Записывает в VoiceCaptureState значение EVoiceCaptureState::Ok
448 Возвращает true
```

<a id="sym-1505223"></a>

## FVoiceCaptureOpenSLES::Stop

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 451 · function

```
void FVoiceCaptureOpenSLES::Stop()
```

AST · строки 451–455

```
453 Записывает в VoiceCaptureState значение EVoiceCaptureState::NotCapturing
454 Завершает вызов без значения
```

<a id="sym-1505224"></a>

## FVoiceCaptureOpenSLES::ChangeDevice

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 457 · function

```
bool FVoiceCaptureOpenSLES::ChangeDevice(const FString & DeviceName,int32 SampleRate,int32 NumChannels)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 457–461

```
460 Возвращает false
```

<a id="sym-1505225"></a>

## FVoiceCaptureOpenSLES::IsCapturing

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 463 · function

```
bool FVoiceCaptureOpenSLES::IsCapturing()
```

Результат определяет оператор > для левого операнда VoiceCaptureState и правого операнда EVoiceCaptureState::NotCapturing.

AST · строки 463–466

```
465 Возвращает VoiceCaptureState > EVoiceCaptureState::NotCapturing
```

<a id="sym-1505226"></a>

## FVoiceCaptureOpenSLES::GetCaptureState

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 468 · function

```
EVoiceCaptureState::Type FVoiceCaptureOpenSLES::GetCaptureState(uint32 & OutAvailableVoiceData) const
```

AST · строки 468–482

```
470 Если (VoiceCaptureState != EVoiceCaptureState::UnInitialized && VoiceCaptureState != EVoiceCaptureState::NotCapturing)
473   Записывает в OutAvailableVoiceData значение checkspace_circular_buffer(inrb, 0)
476 Иначе
478   Записывает в OutAvailableVoiceData значение 0
481 Возвращает VoiceCaptureState
```

<a id="sym-1505227"></a>

## FVoiceCaptureOpenSLES::GetVoiceData

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 484 · function

```
EVoiceCaptureState::Type FVoiceCaptureOpenSLES::GetVoiceData(uint8 * OutVoiceBuffer,uint32 InVoiceBufferSize,uint32 & OutAvailableVoiceData)
```

AST · строки 484–528

```
486 Объявляет — EVoiceCaptureState::Type State = VoiceCaptureState;
488 Если (VoiceCaptureState != EVoiceCaptureState::UnInitialized && VoiceCaptureState != EVoiceCaptureState::NotCapturing)
492   Объявляет — uint32 i, bytes = InVoiceBufferSize*sizeof(short);
493   Если (inBufSamples == 0)
495     Записывает в VoiceCaptureState значение EVoiceCaptureState::NoData
496     Записывает в State значение EVoiceCaptureState::Ok
497     Записывает в bytes значение 0
499   Иначе
501     Если (InVoiceBufferSize>2048)
503       Объявляет — int32 RemainingBytes = InVoiceBufferSize - bytes;
504       Если (RemainingBytes > 0)
506         Вызывает memset(OutVoiceBuffer + bytes, 0, RemainingBytes)
507         Записывает в bytes значение InVoiceBufferSize
509       Записывает в inrb->wp значение 0
510       Записывает в inrb->rp значение 0
512     Иначе
514       Записывает в bytes значение read_circular_buffer_bytes(inrb,(char *)OutVoiceBuffer,bytes)
517     Записывает в OutAvailableVoiceData значение bytes
518     Записывает в VoiceCaptureState значение EVoiceCaptureState::Ok
519     Записывает в State значение EVoiceCaptureState::Ok
523 Иначе
525   Записывает в OutAvailableVoiceData значение 0
527 Возвращает State
```

<a id="sym-1505228"></a>

## FVoiceCaptureOpenSLES::GetBufferSize

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 530 · function

```
int32 FVoiceCaptureOpenSLES::GetBufferSize() const
```

AST · строки 530–534

```
533 Возвращает (inBufSamples * sizeof(short) * 4)
```

<a id="sym-1505229"></a>

## FVoiceCaptureOpenSLES::DumpState

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 536 · function

```
void FVoiceCaptureOpenSLES::DumpState() const
```

Передаёт управление UE_LOGF с аргументами LogVoiceCapture, Display, "NYI". Сам вызов записан как отдельная инструкция.

AST · строки 536–540

```
539 Вызывает UE_LOGF(LogVoiceCapture, Display, "NYI")
```

<a id="sym-1505230"></a>

## InitVoiceCapture

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 556 · function

```
bool InitVoiceCapture()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 556–559

```
558 Возвращает true
```

<a id="sym-1505231"></a>

## ShutdownVoiceCapture

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 561 · function

```
void ShutdownVoiceCapture()
```

AST · строки 561–566

```
563 Ветка препроцессора — #if ANDROIDVOICE_SUPPORTED_PLATFORMS
564   Вызывает FreeAllVoiceCaptureObjects()
```

<a id="sym-1505232"></a>

## CreateVoiceCaptureObject

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 568 · function

```
IVoiceCapture * CreateVoiceCaptureObject(const FString & DeviceName,int32 SampleRate,int32 NumChannels)
```

AST · строки 568–585

```
570 Ветка препроцессора — #if ANDROIDVOICE_SUPPORTED_PLATFORMS
571   Объявляет — IVoiceCapture* Capture = new FVoiceCaptureOpenSLES;
572   Если (!Capture || !Capture->Init(DeviceName, SampleRate, NumChannels))
574     Операция — delete Capture
575     Записывает в Capture значение nullptr
577   Иначе
579     Вызывает ActiveVoiceCaptures.Add(Capture)
581   Возвращает Capture
582   Ветка препроцессора — #else
583     Возвращает nullptr
```

<a id="sym-1505233"></a>

## OpenSLRecordBufferQueueCallback

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 589 · function

```
void OpenSLRecordBufferQueueCallback(SLAndroidSimpleBufferQueueItf bq,void * context)
```

AST · строки 589–595

```
591 Объявляет — FVoiceCaptureOpenSLES *p = (FVoiceCaptureOpenSLES *) context;
592 Объявляет — int32 bytes = p->inBufSamples*sizeof(short);
593 Вызывает write_circular_buffer_bytes(p->inrb, (char *) p->recBuffer,bytes)
594 Объявляет — SLresult result = (*p->SL_RecorderBufferQueue)->Enqueue(p->SL_RecorderBufferQueue,p->recBuffer,bytes);
```

<a id="sym-1505234"></a>

## FreeVoiceCaptureObject

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 597 · function

```
void FreeVoiceCaptureObject(IVoiceCapture * VoiceCaptureObj)
```

AST · строки 597–611

```
599 Если (VoiceCaptureObj != nullptr)
601   Объявляет — int32 RemoveIdx = ActiveVoiceCaptures.Find(VoiceCaptureObj);
602   Если (RemoveIdx != INDEX_NONE)
604     Вызывает ActiveVoiceCaptures.RemoveAtSwap(RemoveIdx)
606   Иначе
608     Вызывает UE_LOGF(LogVoiceCapture, Warning, "Trying to free unknown voice object")
```

<a id="sym-1505235"></a>

## FreeAllVoiceCaptureObjects

Source/Runtime/Online/Voice/Private/Android/VoiceModuleAndroid.cpp, строка 613 · function

```
void FreeAllVoiceCaptureObjects()
```

AST · строки 613–624

```
616 Вызывает UE_LOGF(LogVoiceCapture, Warning, "FreeAllVoiceCaptureObjects")
617 Цикл — for (int32 CaptureIdx = 0; CaptureIdx < ActiveVoiceCaptures.Num(); CaptureIdx++)
619   Объявляет — IVoiceCapture* VoiceCapture = ActiveVoiceCaptures[CaptureIdx];
620   Вызывает VoiceCapture->Shutdown()
623 Вызывает ActiveVoiceCaptures.Empty()
```

<a id="sym-1505236"></a>

## InitVoiceCapture

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 9 · function

```
bool InitVoiceCapture()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 9–12

```
11 Возвращает false
```

<a id="sym-1505237"></a>

## ShutdownVoiceCapture

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 14 · function

```
void ShutdownVoiceCapture()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-1505238"></a>

## CreateVoiceCaptureObject

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 18 · function

```
IVoiceCapture * CreateVoiceCaptureObject(const FString & DeviceName,int32 SampleRate,int32 NumChannels)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 18–21

```
20 Возвращает nullptr
```

<a id="sym-1505239"></a>

## FVoiceCaptureSDL::FVoiceCaptureSDL

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 34 · prototype

```
FVoiceCaptureSDL::FVoiceCaptureSDL()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505253)

<a id="sym-1505240"></a>

## FVoiceCaptureSDL::~FVoiceCaptureSDL

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 35 · prototype

```
FVoiceCaptureSDL::~FVoiceCaptureSDL()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505254)

<a id="sym-1505241"></a>

## FVoiceCaptureSDL::AudioCallback

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 37 · prototype

```
void FVoiceCaptureSDL::AudioCallback(void * UserData,Uint8 * Stream,int Length)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505255)

<a id="sym-1505242"></a>

## FVoiceCaptureSDL::ReadData

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 38 · prototype

```
void FVoiceCaptureSDL::ReadData(Uint8 * Stream,int Length)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505256)

<a id="sym-1505243"></a>

## FVoiceCaptureSDL::Init

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 41 · prototype

```
bool FVoiceCaptureSDL::Init(const FString & DeviceName,int32 SampleRate,int32 NumChannels)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505258)

Комментарий исходника

```
IVoiceCapture
```

<a id="sym-1505244"></a>

## FVoiceCaptureSDL::Shutdown

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 42 · prototype

```
void FVoiceCaptureSDL::Shutdown()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505259)

<a id="sym-1505245"></a>

## FVoiceCaptureSDL::Start

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 43 · prototype

```
bool FVoiceCaptureSDL::Start()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505260)

<a id="sym-1505246"></a>

## FVoiceCaptureSDL::Stop

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 44 · prototype

```
void FVoiceCaptureSDL::Stop()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505261)

<a id="sym-1505247"></a>

## FVoiceCaptureSDL::ChangeDevice

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 45 · prototype

```
bool FVoiceCaptureSDL::ChangeDevice(const FString & DeviceName,int32 SampleRate,int32 NumChannels)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505262)

<a id="sym-1505248"></a>

## FVoiceCaptureSDL::IsCapturing

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 46 · prototype

```
bool FVoiceCaptureSDL::IsCapturing()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505263)

<a id="sym-1505249"></a>

## FVoiceCaptureSDL::GetCaptureState

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 47 · prototype

```
EVoiceCaptureState::Type FVoiceCaptureSDL::GetCaptureState(uint32 & OutAvailableVoiceData) const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505264)

<a id="sym-1505250"></a>

## FVoiceCaptureSDL::GetVoiceData

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 48 · prototype

```
EVoiceCaptureState::Type FVoiceCaptureSDL::GetVoiceData(uint8 * OutVoiceBuffer,uint32 InVoiceBufferSize,uint32 & OutAvailableVoiceData)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505265)

<a id="sym-1505251"></a>

## FVoiceCaptureSDL::GetBufferSize

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 49 · prototype

```
int32 FVoiceCaptureSDL::GetBufferSize() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505266)

<a id="sym-1505252"></a>

## FVoiceCaptureSDL::DumpState

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 50 · prototype

```
void FVoiceCaptureSDL::DumpState() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505267)

<a id="sym-1505253"></a>

## FVoiceCaptureSDL::FVoiceCaptureSDL

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 62 · function

```
FVoiceCaptureSDL::FVoiceCaptureSDL()
```

AST · строки 62–68

```
63 Инициализирует — : AudioStream(nullptr) , VoiceCaptureState(EVoiceCaptureState::UnInitialized) , AudioBufferWritePos(0) , AudioBufferAvailableData(0)
67 Пустое тело функции.
```

<a id="sym-1505254"></a>

## FVoiceCaptureSDL::~FVoiceCaptureSDL

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 70 · function

```
FVoiceCaptureSDL::~FVoiceCaptureSDL()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает Shutdown()
```

<a id="sym-1505255"></a>

## FVoiceCaptureSDL::AudioCallback

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 75 · function

```
void FVoiceCaptureSDL::AudioCallback(void * UserData,Uint8 * Stream,int Length)
```

AST · строки 75–79

```
78 Вызывает static_cast<FVoiceCaptureSDL*>(UserData)->ReadData(Stream, Length)
```

<a id="sym-1505256"></a>

## FVoiceCaptureSDL::ReadData

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 81 · function

```
void FVoiceCaptureSDL::ReadData(Uint8 * Stream,int Length)
```

AST · строки 81–109

```
83 Если (AudioBuffer.Num() - AudioBufferWritePos < Length)
85   Объявляет — const int32 FirstCopySize = AudioBuffer.Num() - AudioBufferWritePos;
86   Объявляет — const int32 SecondCopySize = Length - FirstCopySize;
87   Вызывает FMemory::Memcpy(&AudioBuffer[AudioBufferWritePos], Stream, FirstCopySize)
88   Вызывает FMemory::Memcpy(&AudioBuffer[0], Stream + FirstCopySize, SecondCopySize)
89   Записывает в AudioBufferWritePos значение SecondCopySize
91 Иначе
93   Вызывает FMemory::Memcpy(&AudioBuffer[AudioBufferWritePos], Stream, Length)
94   Обновляет AudioBufferWritePos операцией += с Length
95   Если (AudioBufferWritePos == AudioBuffer.Num())
97     Записывает в AudioBufferWritePos значение 0
101 Ветка препроцессора — #if UE_BUILD_DEBUG
102   Если (AudioBufferAvailableData + Length > AudioBuffer.Num())
104     Вызывает UE_LOGF(LogVoiceCapture, Warning, "Discarding %i voice bytes\n", AudioBufferAvailableData + Length - AudioBuffer.Num())
108 Записывает в AudioBufferAvailableData значение FMath::Min(AudioBufferAvailableData + Length, AudioBuffer.Num())
```

<a id="sym-1505257"></a>

## VoiceCallbackWrapper

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 111 · function

```
void SDLCALL VoiceCallbackWrapper(void * UserData,SDL_AudioStream * AudioStream,int AdditionalAmount,int TotalAmount)
```

AST · строки 111–126

```
113 Если (AdditionalAmount > 0)
115   Объявляет — Uint8 *Data = SDL_stack_alloc(Uint8, AdditionalAmount);
116   Если (Data)
118     Объявляет — int BytesRead = SDL_GetAudioStreamData(AudioStream, Data, AdditionalAmount);
119     Если (BytesRead > 0)
121       Вызывает FVoiceCaptureSDL::AudioCallback(UserData, Data, BytesRead)
123     Вызывает SDL_stack_free(Data)
```

<a id="sym-1505258"></a>

## FVoiceCaptureSDL::Init

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 128 · function

```
bool FVoiceCaptureSDL::Init(const FString & DeviceName,int32 SampleRate,int32 NumChannels)
```

AST · строки 128–177

```
130 Вызывает check(VoiceCaptureState == EVoiceCaptureState::UnInitialized)
132 Если (SampleRate < 8000 || SampleRate > 48000)
134   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Voice capture doesn't support %d hz", SampleRate)
135   Возвращает false
138 Если (NumChannels < 0 || NumChannels > 2)
140   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Voice capture only supports 1 or 2 channels")
141   Возвращает false
145 Объявляет — const SDL_AudioSpec DesiredAudioSpec = { SDL_AUDIO_S16LE, NumChannels, SampleRate };
146 Записывает в AudioStream значение SDL_OpenAudioDeviceStream(SDL_AUDIO_DEVICE_DEFAULT_RECORDING, &DesiredAudioSpec, &VoiceCallbackWrapper, this)
147 Если (AudioStream == nullptr)
149   Вызывает UE_LOGF(LogVoiceCapture, Error, "Unable to open Audio Stream: %ls", ANSI_TO_TCHAR(SDL_GetError()))
150   Возвращает false
153 Объявляет — int SampleSizeInBytes;
155 Выбор ветви — switch(DesiredAudioSpec.format)
157   Ветка SDL_AUDIO_U8
158   Ветка SDL_AUDIO_S8
159     Записывает в SampleSizeInBytes значение 1
160     Выходит из ближайшего цикла или switch — break;
161   Ветка SDL_AUDIO_S16LE
162   Ветка SDL_AUDIO_S16BE
163     Записывает в SampleSizeInBytes значение 2
164     Выходит из ближайшего цикла или switch — break;
165   Ветка SDL_AUDIO_S32LE
166   Ветка SDL_AUDIO_S32BE
167   Ветка SDL_AUDIO_F32LE
168   Ветка SDL_AUDIO_F32BE
169     Записывает в SampleSizeInBytes значение 4
170     Выходит из ближайшего цикла или switch — break;
171   Ветка default
171     Записывает в SampleSizeInBytes значение -1
172     Выходит из ближайшего цикла или switch — break;
174 Вызывает AudioBuffer.SetNum(DesiredAudioSpec.channels * DesiredAudioSpec.freq * SampleSizeInBytes)
176 Возвращает true
```

<a id="sym-1505259"></a>

## FVoiceCaptureSDL::Shutdown

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 179 · function

```
void FVoiceCaptureSDL::Shutdown()
```

AST · строки 179–205

```
181 Выбор ветви — switch (VoiceCaptureState)
183   Ветка EVoiceCaptureState::Ok
184   Ветка EVoiceCaptureState::NoData
185   Ветка EVoiceCaptureState::Stopping
186   Ветка EVoiceCaptureState::BufferTooSmall
187   Ветка EVoiceCaptureState::Error
188     Вызывает Stop()
190   Ветка EVoiceCaptureState::NotCapturing
191     Если (AudioStream != nullptr)
193       Вызывает SDL_DestroyAudioStream(AudioStream)
194       Записывает в AudioStream значение nullptr
196     Записывает в VoiceCaptureState значение EVoiceCaptureState::UnInitialized
197     Выходит из ближайшего цикла или switch — break;
198   Ветка EVoiceCaptureState::UnInitialized
199     Выходит из ближайшего цикла или switch — break;
201   Ветка default
202     Вызывает check(false)
203     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1505260"></a>

## FVoiceCaptureSDL::Start

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 207 · function

```
bool FVoiceCaptureSDL::Start()
```

AST · строки 207–223

```
209 Записывает в AudioBufferWritePos значение 0
210 Записывает в AudioBufferAvailableData значение 0
212 Вызывает SDL_ResumeAudioStreamDevice(AudioStream)
213 Если (SDL_AudioStreamDevicePaused(AudioStream) == false)
215   Записывает в VoiceCaptureState значение EVoiceCaptureState::Ok
216   Возвращает true
218 Иначе
220   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Failed to start capture")
221   Возвращает false
```

<a id="sym-1505261"></a>

## FVoiceCaptureSDL::Stop

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 225 · function

```
void FVoiceCaptureSDL::Stop()
```

AST · строки 225–233

```
227 Вызывает check(IsCapturing())
228 Вызывает SDL_PauseAudioStreamDevice(AudioStream)
230 Записывает в VoiceCaptureState значение EVoiceCaptureState::NotCapturing
231 Записывает в AudioBufferWritePos значение 0
232 Записывает в AudioBufferAvailableData значение 0
```

<a id="sym-1505262"></a>

## FVoiceCaptureSDL::ChangeDevice

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 235 · function

```
bool FVoiceCaptureSDL::ChangeDevice(const FString & DeviceName,int32 SampleRate,int32 NumChannels)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 235–239

```
238 Возвращает false
```

<a id="sym-1505263"></a>

## FVoiceCaptureSDL::IsCapturing

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 241 · function

```
bool FVoiceCaptureSDL::IsCapturing()
```

AST · строки 241–244

```
243 Возвращает AudioStream != nullptr && VoiceCaptureState > EVoiceCaptureState::NotCapturing
```

<a id="sym-1505264"></a>

## FVoiceCaptureSDL::GetCaptureState

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 246 · function

```
EVoiceCaptureState::Type FVoiceCaptureSDL::GetCaptureState(uint32 & OutAvailableVoiceData) const
```

AST · строки 246–261

```
248 Если (VoiceCaptureState == EVoiceCaptureState::Ok)
251   Вызывает SDL_LockAudioStream(AudioStream)
252   Записывает в OutAvailableVoiceData значение AudioBufferAvailableData
253   Вызывает SDL_UnlockAudioStream(AudioStream)
255 Иначе
257   Записывает в OutAvailableVoiceData значение 0
260 Возвращает VoiceCaptureState
```

<a id="sym-1505265"></a>

## FVoiceCaptureSDL::GetVoiceData

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 263 · function

```
EVoiceCaptureState::Type FVoiceCaptureSDL::GetVoiceData(uint8 * OutVoiceBuffer,uint32 InVoiceBufferSize,uint32 & OutAvailableVoiceData)
```

AST · строки 263–304

```
265 Объявляет — EVoiceCaptureState::Type ReturnState = VoiceCaptureState;
266 Записывает в OutAvailableVoiceData значение 0
268 Если (VoiceCaptureState == EVoiceCaptureState::Ok)
270   Вызывает SDL_LockAudioStream(AudioStream)
272   Объявляет — uint32 AvailableVoiceData = AudioBufferAvailableData;
274   Записывает в OutAvailableVoiceData значение FMath::Min(AvailableVoiceData, InVoiceBufferSize)
275   Если (OutAvailableVoiceData > 0)
277     Если (AudioBufferAvailableData > AudioBufferWritePos)
279       Объявляет — const int32 FirstCopyAvailableData = AudioBufferAvailableData - AudioBufferWritePos;
280       Объявляет — const int32 FirstCopyIndex = AudioBuffer.Num() - FirstCopyAvailableData;
281       Если (FirstCopyAvailableData >= OutAvailableVoiceData)
283         Вызывает FMemory::Memcpy(OutVoiceBuffer, &AudioBuffer[FirstCopyIndex], OutAvailableVoiceData)
285       Иначе
287         Объявляет — const int32 SecondCopySize = OutAvailableVoiceData - FirstCopyAvailableData;
288         Вызывает FMemory::Memcpy(OutVoiceBuffer, &AudioBuffer[FirstCopyIndex], FirstCopyAvailableData)
289         Вызывает FMemory::Memcpy(OutVoiceBuffer + FirstCopyAvailableData, &AudioBuffer[0], SecondCopySize)
292     Иначе
294       Объявляет — const int32 ReadIndex = AudioBufferWritePos - AudioBufferAvailableData;
295       Вызывает FMemory::Memcpy(OutVoiceBuffer, &AudioBuffer[ReadIndex], OutAvailableVoiceData)
298     Обновляет AudioBufferAvailableData операцией -= с OutAvailableVoiceData
301   Вызывает SDL_UnlockAudioStream(AudioStream)
303 Возвращает ReturnState
```

<a id="sym-1505266"></a>

## FVoiceCaptureSDL::GetBufferSize

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 306 · function

```
int32 FVoiceCaptureSDL::GetBufferSize() const
```

Возвращает результат AudioBuffer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает AudioBuffer.Num()
```

<a id="sym-1505267"></a>

## FVoiceCaptureSDL::DumpState

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 311 · function

```
void FVoiceCaptureSDL::DumpState() const
```

AST · строки 311–315

```
314 Вызывает UE_LOGF(LogVoiceCapture, Display, "FVoiceCaptureSDL::DumpState() is not implemented")
```

<a id="sym-1505268"></a>

## InitVoiceCapture

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 319 · function

```
bool InitVoiceCapture()
```

AST · строки 319–330

```
322 Если (!SDL_WasInit(SDL_INIT_AUDIO))
324   Записывает в GVoiceCaptureNeedsToShutdownSDLAudio значение SDL_InitSubSystem(SDL_INIT_AUDIO)
325   Возвращает GVoiceCaptureNeedsToShutdownSDLAudio
328 Записывает в GVoiceCaptureNeedsToShutdownSDLAudio значение false
329 Возвращает true
```

<a id="sym-1505269"></a>

## ShutdownVoiceCapture

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 332 · function

```
void ShutdownVoiceCapture()
```

AST · строки 332–339

```
335 Если (GVoiceCaptureNeedsToShutdownSDLAudio)
337   Вызывает SDL_QuitSubSystem(SDL_INIT_AUDIO)
```

<a id="sym-1505270"></a>

## CreateVoiceCaptureObject

Source/Runtime/Online/Voice/Private/Linux/VoiceModuleLinux.cpp, строка 341 · function

```
IVoiceCapture * CreateVoiceCaptureObject(const FString & DeviceName,int32 SampleRate,int32 NumChannels)
```

AST · строки 341–351

```
343 Объявляет — IVoiceCapture* Capture = new FVoiceCaptureSDL;
344 Если (!Capture->Init(DeviceName, SampleRate, NumChannels))
346   Операция — delete Capture
347   Записывает в Capture значение nullptr
350 Возвращает Capture
```

<a id="sym-1505271"></a>

## FVoiceCaptureCoreAudio::FVoiceCaptureCoreAudio

Source/Runtime/Online/Voice/Private/Mac/VoiceModuleMac.cpp, строка 23 · function

```
FVoiceCaptureCoreAudio::FVoiceCaptureCoreAudio()
```

AST · строки 23–35

```
24 Инициализирует — : StreamComponent(nullptr) , StreamConverter(nullptr) , VoiceCaptureState(EVoiceCaptureState::UnInitialized) , BufferSize(0) , InputLatency(0) , ReadableBytes(0) , WriteBuffer(0) , ReadBuffer(0) , ReadOffset(0)
33 Пустое тело функции.
```

<a id="sym-1505272"></a>

## FVoiceCaptureCoreAudio::~FVoiceCaptureCoreAudio

Source/Runtime/Online/Voice/Private/Mac/VoiceModuleMac.cpp, строка 36 · function

```
FVoiceCaptureCoreAudio::~FVoiceCaptureCoreAudio()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает Shutdown()
```

<a id="sym-1505273"></a>

## FVoiceCaptureCoreAudio::InputProc

Source/Runtime/Online/Voice/Private/Mac/VoiceModuleMac.cpp, строка 41 · function

```
OSStatus FVoiceCaptureCoreAudio::InputProc(void * RefCon,AudioUnitRenderActionFlags * IOActionFlags,const AudioTimeStamp * InTimeStamp,UInt32 InBusNumber,UInt32 InNumberFrames,AudioBufferList * IOData)
```

AST · строки 41–95

```
48 Объявляет — FVoiceCaptureCoreAudio* This = static_cast<FVoiceCaptureCoreAudio*>(RefCon);
49 Если ( This && This->IsCapturing() )
51   Объявляет — AudioBufferList BufferList;
52   Вызывает FMemory::Memzero(BufferList)
53   Записывает в BufferList.mNumberBuffers значение 1
54   Записывает в BufferList.mBuffers[0].mNumberChannels значение This->OutputDesc.mChannelsPerFrame
56   Объявляет — AudioUnitRenderActionFlags Flags = 0;
57   Если ( AudioUnitRender(This->StreamComponent, &Flags, InTimeStamp, InBusNumber, InNumberFrames, &BufferList) == 0 )
59     Если ( This->IsCapturing() && This->ReadBuffer != This->WriteBuffer )
61       Объявляет — AudioBuffer& WriteBuffer = This->BufferList[This->WriteBuffer];
62       Объявляет — uint32 WritableSize = BufferList.mBuffers[0].mDataByteSize;
63       Объявляет — uint8 const* InputData = (uint8 const*)BufferList.mBuffers[0].mData;
64       Цикл с условием — while ( WritableSize )
66         Объявляет — uint32 MaxWritableSize = FMath::Min(This->BufferSize - WriteBuffer.mDataByteSize, WritableSize);
67         Объявляет — uint8* WriteData = (uint8*)(WriteBuffer.mData) + WriteBuffer.mDataByteSize;
68         Вызывает FMemory::Memcpy(WriteData, InputData, MaxWritableSize)
69         Обновляет InputData операцией += с MaxWritableSize
70         Обновляет WritableSize операцией -= с MaxWritableSize
72         Обновляет WriteBuffer.mDataByteSize операцией += с MaxWritableSize
74         Объявляет — uint32 ReadIndex = (This->WriteBuffer + 1) % This->BufferList.Num();
75         Если ( WriteBuffer.mDataByteSize == This->BufferSize )
77           Записывает в This->WriteBuffer значение ReadIndex
78           Вызывает FPlatformAtomics::InterlockedAdd(&This->ReadableBytes, WriteBuffer.mDataByteSize)
79           Записывает в This->VoiceCaptureState значение This->VoiceCaptureState == EVoiceCaptureState::NoData ? EVoiceCaptureState::Ok : This->VoiceCaptureState
80           Если ( This->ReadBuffer == ReadIndex )
82             Выходит из ближайшего цикла или switch — break;
88   Иначе
90     Записывает в This->VoiceCaptureState значение EVoiceCaptureState::Error
94 Возвращает noErr
```

<a id="sym-1505274"></a>

## FVoiceCaptureCoreAudio::Init

Source/Runtime/Online/Voice/Private/Mac/VoiceModuleMac.cpp, строка 98 · function

```
bool FVoiceCaptureCoreAudio::Init(const FString & DeviceName,int32 InSampleRate,int32 InNumChannels)
```

AST · строки 98–271

```
100 Вызывает check(VoiceCaptureState == EVoiceCaptureState::UnInitialized)
102 Если (InSampleRate < 8000 || InSampleRate > 48000)
104   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Voice capture doesn't support %d hz", InSampleRate)
105   Возвращает false
108 Если (InNumChannels < 0 || InNumChannels > 2)
110   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Voice capture only supports 1 or 2 channels")
111   Возвращает false
114 Объявляет — uint32 PropSize = sizeof(AudioDeviceID);
115 Объявляет — AudioDeviceID InputDevice = 0;
116 Объявляет — AudioObjectPropertyAddress Address = { kAudioHardwarePropertyDefaultInputDevice, kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyElementMain };
117 Если ( AudioObjectGetPropertyData(kAudioObjectSystemObject, &Address, 0, nullptr, &PropSize, &InputDevice) != 0 || InputDevice == kAudioDeviceUnknown )
119   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Couldn't get Default CoreAudio input device")
120   Возвращает false
123 Записывает в StreamDesc.mSampleRate значение InSampleRate
124 Записывает в StreamDesc.mFormatID значение kAudioFormatLinearPCM
125 Записывает в StreamDesc.mFormatFlags значение kAudioFormatFlagIsSignedInteger | kAudioFormatFlagsNativeEndian | kAudioFormatFlagIsPacked
126 Записывает в StreamDesc.mBytesPerPacket значение InNumChannels == 1 ? 2 : 4
127 Записывает в StreamDesc.mBytesPerFrame значение InNumChannels == 1 ? 2 : 4
128 Записывает в StreamDesc.mFramesPerPacket значение 1
129 Записывает в StreamDesc.mBitsPerChannel значение 16
130 Записывает в StreamDesc.mChannelsPerFrame значение InNumChannels
131 Записывает в StreamDesc.mReserved значение 0
133 Объявляет — AudioComponentDescription ComponentDesc;
134 Записывает в ComponentDesc.componentType значение kAudioUnitType_Output
135 Записывает в ComponentDesc.componentSubType значение kAudioUnitSubType_HALOutput
136 Записывает в ComponentDesc.componentManufacturer значение kAudioUnitManufacturer_Apple
137 Записывает в ComponentDesc.componentFlags значение 0
138 Записывает в ComponentDesc.componentFlagsMask значение 0
140 Объявляет — AudioComponent Component = AudioComponentFindNext(nullptr, & ComponentDesc);
141 Если ( !Component || AudioComponentInstanceNew(Component, &StreamComponent) != 0 || !StreamComponent || AudioUnitInitialize(StreamComponent) != 0 )
143   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Couldn't get CoreAudio input component")
144   Возвращает false
147 Объявляет — uint32 EnableInput = 1;
148 Объявляет — uint32 EnableOutput = 0;
150 Объявляет — OSStatus Error = AudioUnitSetProperty(StreamComponent, kAudioOutputUnitProperty_EnableIO, kAudioUnitScope_Output, 0, &EnableOutput, sizeof(EnableOutput));
151 Если ( Error != 0 )
153   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Couldn't configure CoreAudio I/O settings")
154   Вызывает AudioComponentInstanceDispose(StreamComponent)
155   Возвращает false
158 Записывает в Error значение AudioUnitSetProperty(StreamComponent, kAudioOutputUnitProperty_EnableIO, kAudioUnitScope_Input, 1, &EnableInput, sizeof(EnableInput))
159 Если ( Error != 0 )
161   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Couldn't configure CoreAudio I/O settings")
162   Вызывает AudioComponentInstanceDispose(StreamComponent)
163   Возвращает false
166 Записывает в Error значение AudioUnitSetProperty(StreamComponent, kAudioOutputUnitProperty_CurrentDevice, kAudioUnitScope_Global, 0, &InputDevice, sizeof(InputDevice))
167 Если ( Error != 0 )
169   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Couldn't configure CoreAudio I/O settings")
170   Вызывает AudioComponentInstanceDispose(StreamComponent)
171   Возвращает false
174 Объявляет — AURenderCallbackStruct InputCb;
175 Записывает в InputCb.inputProc значение &FVoiceCaptureCoreAudio::InputProc
176 Записывает в InputCb.inputProcRefCon значение this
177 Записывает в PropSize значение sizeof(NativeDesc)
178 Вызывает FMemory::Memzero(NativeDesc)
179 Если ( AudioUnitSetProperty(StreamComponent, kAudioOutputUnitProperty_SetInputCallback, kAudioUnitScope_Global, 0, &InputCb, sizeof(InputCb)) != 0 || AudioUnitGetProperty(StreamComponent, kAudioUnitProperty_StreamFormat, kAudioUnitScope_Input, 1, &NativeDesc, &PropSize) != 0)
182   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Couldn't configure CoreAudio input component")
183   Вызывает AudioComponentInstanceDispose(StreamComponent)
184   Возвращает false
187 Записывает в OutputDesc значение StreamDesc
188 Записывает в OutputDesc.mSampleRate значение NativeDesc.mSampleRate
189 Если ( AudioUnitSetProperty(StreamComponent, kAudioUnitProperty_StreamFormat, kAudioUnitScope_Output, 1, (void *)&OutputDesc, sizeof(OutputDesc)) != 0 )
191   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Couldn't configure CoreAudio input component format")
192   Вызывает AudioComponentInstanceDispose(StreamComponent)
193   Возвращает false
197 Если ( StreamDesc.mSampleRate != OutputDesc.mSampleRate )
199   Если ( AudioConverterNew(&OutputDesc, &StreamDesc, &StreamConverter) != 0 || !StreamConverter )
201     Вызывает UE_LOGF(LogVoiceCapture, Warning, "Couldn't configure CoreAudio input format converter")
202     Вызывает AudioComponentInstanceDispose(StreamComponent)
203     Возвращает false
207 Записывает в PropSize значение sizeof(UInt32)
208 Объявляет — UInt32 SafetyOffset = 0;
209 Записывает в Address значение { kAudioDevicePropertySafetyOffset, kAudioDevicePropertyScopeInput, 0 }
210 Если ( AudioObjectGetPropertyData(InputDevice, &Address, 0, nullptr, &PropSize, &SafetyOffset) != 0 )
212   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Couldn't get CoreAudio input latency")
213   Вызывает AudioComponentInstanceDispose(StreamComponent)
214   Если (StreamConverter)
216     Вызывает AudioConverterDispose(StreamConverter)
217     Записывает в StreamConverter значение nullptr
219   Возвращает false
221 Обновляет SafetyOffset операцией *= с StreamDesc.mBytesPerFrame
223 Записывает в PropSize значение sizeof(UInt32)
224 Записывает в BufferSize значение 0
225 Записывает в Address значение { kAudioDevicePropertyBufferFrameSize, kAudioDevicePropertyScopeInput, 0 }
226 Если ( AudioObjectGetPropertyData(InputDevice, &Address, 0, nullptr, &PropSize, &BufferSize) != 0 )
228   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Couldn't get CoreAudio input latency")
229   Вызывает AudioComponentInstanceDispose(StreamComponent)
230   Если (StreamConverter)
232     Вызывает AudioConverterDispose(StreamConverter)
233     Записывает в StreamConverter значение nullptr
235   Возвращает false
239 Обновляет BufferSize операцией *= с (StreamDesc.mBytesPerFrame * NUM_HARDWARE_BUFFERS_PER_UNCOMPRESSED)
241 Записывает в InputLatency значение SafetyOffset + BufferSize
242 Вызывает check(InputLatency < MAX_UNCOMPRESSED_VOICE_BUFFER_SIZE)
244 Объявляет — uint32 NumBuffers = (uint32)ceilf(MAX_UNCOMPRESSED_VOICE_BUFFER_SIZE / (float)BufferSize);
246 Вызывает BufferList.AddZeroed(NumBuffers)
247 Записывает в WriteBuffer значение 0
248 Цикл — for ( uint32 i = 0; i < BufferList.Num(); i++ )
250   Записывает в BufferList[i].mData значение FMemory::Malloc(BufferSize)
251   Если ( !BufferList[i].mData )
253     Вызывает UE_LOGF(LogVoiceCapture, Warning, "Couldn't allocate CoreAudio Buffer List backing store")
254     Цикл — for ( uint32 j = i; j > 0; j-- )
256       Вызывает FMemory::Free(BufferList[j-1].mData)
258     Если (StreamConverter)
260       Вызывает AudioConverterDispose(StreamConverter)
261       Записывает в StreamConverter значение nullptr
263     Вызывает AudioComponentInstanceDispose(StreamComponent)
264     Возвращает false
268 Записывает в VoiceCaptureState значение EVoiceCaptureState::NotCapturing
270 Возвращает true
```

<a id="sym-1505275"></a>

## FVoiceCaptureCoreAudio::Shutdown

Source/Runtime/Online/Voice/Private/Mac/VoiceModuleMac.cpp, строка 273 · function

```
void FVoiceCaptureCoreAudio::Shutdown()
```

AST · строки 273–305

```
275 Выбор ветви — switch (VoiceCaptureState)
277   Ветка EVoiceCaptureState::Ok
278   Ветка EVoiceCaptureState::NoData
279   Ветка EVoiceCaptureState::Stopping
280   Ветка EVoiceCaptureState::BufferTooSmall
281   Ветка EVoiceCaptureState::Error
282     Вызывает Stop()
283   Ветка EVoiceCaptureState::NotCapturing
284     Вызывает check(StreamComponent)
285     Если (StreamConverter)
287       Вызывает AudioConverterDispose(StreamConverter)
288       Записывает в StreamConverter значение nullptr
290     Вызывает AudioComponentInstanceDispose(StreamComponent)
291     Записывает в StreamComponent значение nullptr
292     Цикл — for ( uint32 i = 0; i < BufferList.Num(); i++ )
294       Вызывает FMemory::Free(BufferList[i].mData)
296     Записывает в VoiceCaptureState значение EVoiceCaptureState::UnInitialized
297     Выходит из ближайшего цикла или switch — break;
298   Ветка EVoiceCaptureState::UnInitialized
299     Выходит из ближайшего цикла или switch — break;
301   Ветка default
302     Вызывает check(false)
303     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1505276"></a>

## FVoiceCaptureCoreAudio::Start

Source/Runtime/Online/Voice/Private/Mac/VoiceModuleMac.cpp, строка 307 · function

```
bool FVoiceCaptureCoreAudio::Start()
```

AST · строки 307–331

```
309 Вызывает check(StreamComponent && VoiceCaptureState == EVoiceCaptureState::NotCapturing)
310 Вызывает check(WriteBuffer == 0 && BufferList.Num())
311 Цикл — for ( uint32 i = 0; i < BufferList.Num(); i++ )
313   Записывает в BufferList[i].mDataByteSize значение 0
314   Вызывает FMemory::Memzero(BufferList[i].mData, BufferSize)
316 Записывает в WriteBuffer значение 0
317 Записывает в ReadBuffer значение BufferList.Num() - 1
318 Записывает в ReadOffset значение 0
319 Записывает в ReadableBytes значение 0
320 Объявляет — OSStatus Error = AudioOutputUnitStart(StreamComponent);
321 Если ( Error == 0 )
323   Записывает в VoiceCaptureState значение EVoiceCaptureState::Ok
324   Возвращает true
326 Иначе
328   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Failed to start capture %d", Error)
329   Возвращает false
```

<a id="sym-1505277"></a>

## FVoiceCaptureCoreAudio::Stop

Source/Runtime/Online/Voice/Private/Mac/VoiceModuleMac.cpp, строка 333 · function

```
void FVoiceCaptureCoreAudio::Stop()
```

AST · строки 333–351

```
335 Вызывает check(IsCapturing())
336 Объявляет — OSStatus Error = AudioOutputUnitStop(StreamComponent);
337 Если ( Error != 0 )
339   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Failed to stop capture %d", Error)
341 Записывает в VoiceCaptureState значение EVoiceCaptureState::NotCapturing
342 Записывает в WriteBuffer значение 0
343 Записывает в ReadBuffer значение 0
344 Записывает в ReadOffset значение 0
345 Записывает в ReadableBytes значение 0
346 Цикл — for ( uint32 i = 0; i < BufferList.Num(); i++ )
348   Записывает в BufferList[i].mDataByteSize значение 0
349   Вызывает FMemory::Memzero(BufferList[i].mData, BufferSize)
```

<a id="sym-1505278"></a>

## FVoiceCaptureCoreAudio::ChangeDevice

Source/Runtime/Online/Voice/Private/Mac/VoiceModuleMac.cpp, строка 353 · function

```
bool FVoiceCaptureCoreAudio::ChangeDevice(const FString & DeviceName,int32 SampleRate,int32 NumChannels)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 353–357

```
356 Возвращает false
```

<a id="sym-1505279"></a>

## FVoiceCaptureCoreAudio::IsCapturing

Source/Runtime/Online/Voice/Private/Mac/VoiceModuleMac.cpp, строка 359 · function

```
bool FVoiceCaptureCoreAudio::IsCapturing()
```

AST · строки 359–362

```
361 Возвращает StreamComponent && VoiceCaptureState > EVoiceCaptureState::NotCapturing
```

<a id="sym-1505280"></a>

## FVoiceCaptureCoreAudio::GetCaptureState

Source/Runtime/Online/Voice/Private/Mac/VoiceModuleMac.cpp, строка 364 · function

```
EVoiceCaptureState::Type FVoiceCaptureCoreAudio::GetCaptureState(uint32 & OutAvailableVoiceData) const
```

AST · строки 364–377

```
366 Если (VoiceCaptureState != EVoiceCaptureState::UnInitialized && VoiceCaptureState != EVoiceCaptureState::NotCapturing)
369   Записывает в OutAvailableVoiceData значение ReadableBytes >= InputLatency ? (ReadableBytes - InputLatency) : 0
371 Иначе
373   Записывает в OutAvailableVoiceData значение 0
376 Возвращает VoiceCaptureState
```

<a id="sym-1505281"></a>

## FVoiceCaptureCoreAudio::GetVoiceData

Source/Runtime/Online/Voice/Private/Mac/VoiceModuleMac.cpp, строка 379 · function

```
EVoiceCaptureState::Type FVoiceCaptureCoreAudio::GetVoiceData(uint8 * OutVoiceBuffer,uint32 InVoiceBufferSize,uint32 & OutAvailableVoiceData)
```

AST · строки 379–443

```
381 Объявляет — EVoiceCaptureState::Type State = VoiceCaptureState;
383 Если (VoiceCaptureState != EVoiceCaptureState::UnInitialized && VoiceCaptureState != EVoiceCaptureState::NotCapturing)
386   Вызывает GetCaptureState(OutAvailableVoiceData)
388   Если ( OutAvailableVoiceData > 0 )
390     Объявляет — uint32 ConvertedVoiceData = 0;
391     Если ( InVoiceBufferSize >= OutAvailableVoiceData )
393       Вызывает check(ReadOffset <= BufferSize)
394       Объявляет — uint32 BytesToRead = OutAvailableVoiceData;
395       Объявляет — uint8* Data = OutVoiceBuffer;
396       Цикл с условием — while (BytesToRead)
398         Объявляет — uint32 CurrentRead = FMath::Min(FMath::Min(BufferList[ReadBuffer].mDataByteSize - ReadOffset, BytesToRead), BufferSize);
399         Объявляет — uint32 CurrentWrite = 0;
400         Записывает в State значение CopyBuffer(ReadBuffer, Data, ReadOffset, &CurrentRead, &CurrentWrite)
402         Если ( State == EVoiceCaptureState::Ok )
404           Обновляет Data операцией += с CurrentWrite
405           Обновляет ConvertedVoiceData операцией += с CurrentWrite
406           Записывает в BytesToRead значение ( CurrentRead != 0 ) ? BytesToRead - CurrentRead : 0
407           Обновляет ReadOffset операцией += с CurrentRead
408           Если ( ReadOffset == BufferList[ReadBuffer].mDataByteSize )
410             Записывает в BufferList[ReadBuffer].mDataByteSize значение 0
411             Вызывает FMemory::Memzero(BufferList[ReadBuffer].mData, BufferSize)
412             Записывает в ReadBuffer значение (ReadBuffer + 1) % BufferList.Num()
413             Записывает в ReadOffset значение 0
415           Вызывает check(ReadOffset <= BufferSize)
417         Иначе
419           Выходит из ближайшего цикла или switch — break;
422       Объявляет — int32 BytesRead = OutAvailableVoiceData;
423       Вызывает FPlatformAtomics::InterlockedAdd(&ReadableBytes, -BytesRead)
425       Записывает в OutAvailableVoiceData значение ConvertedVoiceData
427     Иначе
429       Записывает в State значение EVoiceCaptureState::BufferTooSmall
432   Иначе
434     Записывает в VoiceCaptureState значение EVoiceCaptureState::NoData
435     Записывает в State значение EVoiceCaptureState::Ok
438 Иначе
440   Записывает в OutAvailableVoiceData значение 0
442 Возвращает State
```

<a id="sym-1505282"></a>

## FVoiceCaptureCoreAudio::GetBufferSize

Source/Runtime/Online/Voice/Private/Mac/VoiceModuleMac.cpp, строка 445 · function

```
int32 FVoiceCaptureCoreAudio::GetBufferSize() const
```

AST · строки 445–449

```
448 Возвращает 0
```

<a id="sym-1505283"></a>

## FVoiceCaptureCoreAudio::DumpState

Source/Runtime/Online/Voice/Private/Mac/VoiceModuleMac.cpp, строка 451 · function

```
void FVoiceCaptureCoreAudio::DumpState() const
```

Передаёт управление UE_LOGF с аргументами LogVoiceCapture, Display, "NYI". Сам вызов записан как отдельная инструкция.

AST · строки 451–455

```
454 Вызывает UE_LOGF(LogVoiceCapture, Display, "NYI")
```

<a id="sym-1505284"></a>

## FVoiceCaptureCoreAudio::ConvertInputFormat

Source/Runtime/Online/Voice/Private/Mac/VoiceModuleMac.cpp, строка 467 · function

```
OSStatus FVoiceCaptureCoreAudio::ConvertInputFormat(AudioConverterRef AudioConverter,UInt32 * IONumberDataPackets,AudioBufferList * IOData,AudioStreamPacketDescription ** OutDataPacketDescription,void * InUserData)
```

AST · строки 467–501

```
473 Объявляет — FAudioFileIO* Input = (FAudioFileIO*)InUserData;
475 Если (Input && Input->SrcBuffer)
477   Записывает в *IOData значение *Input->SrcBuffer
479   Объявляет — int32 Num = *IONumberDataPackets;
480   Если ((Input->SrcReadFrames * (Input->SrcBytesPerFrame)) < Input->SrcBufferSize)
482     Если ((Num * Input->SrcBytesPerFrame) < IOData->mBuffers[0].mDataByteSize)
484       Записывает в IOData->mBuffers[0].mDataByteSize значение Num * Input->SrcBytesPerFrame
486     Иначе
488       Записывает в *IONumberDataPackets значение IOData->mBuffers[0].mDataByteSize / Input->SrcBytesPerFrame
490     Обновляет Input->SrcReadFrames операцией += с *IONumberDataPackets
492   Иначе
494     Записывает в *IONumberDataPackets значение 0
495     Записывает в IOData->mBuffers[0].mDataByteSize значение 0
496     Возвращает eofErr
500 Возвращает noErr
```

<a id="sym-1505285"></a>

## FVoiceCaptureCoreAudio::CopyBuffer

Source/Runtime/Online/Voice/Private/Mac/VoiceModuleMac.cpp, строка 503 · function

```
EVoiceCaptureState::Type FVoiceCaptureCoreAudio::CopyBuffer(uint8 InReadBuffer,uint8 * OutVoiceBuffer,uint32 InReadOffset,uint32 * ReadLen,uint32 * WriteLen)
```

AST · строки 503–552

```
505 Объявляет — EVoiceCaptureState::Type State = VoiceCaptureState;
506 Если (*ReadLen)
508   Объявляет — uint8* Data = (uint8*)(BufferList[InReadBuffer].mData) + InReadOffset;
510   Если (StreamDesc.mSampleRate == OutputDesc.mSampleRate)
512     Вызывает FMemory::Memcpy(OutVoiceBuffer, Data, *ReadLen)
513     Записывает в *WriteLen значение *ReadLen
514     Записывает в State значение EVoiceCaptureState::Ok
516   Иначе
518     Объявляет — UInt32 FramesToCopy = (*ReadLen / OutputDesc.mBytesPerFrame);
519     Объявляет — AudioBufferList OutputBuffer;
520     Записывает в OutputBuffer.mNumberBuffers значение 1
521     Записывает в OutputBuffer.mBuffers[0].mNumberChannels значение StreamDesc.mChannelsPerFrame
522     Записывает в OutputBuffer.mBuffers[0].mDataByteSize значение *ReadLen
523     Записывает в OutputBuffer.mBuffers[0].mData значение OutVoiceBuffer
525     Объявляет — AudioBufferList InputBuffer;
526     Записывает в InputBuffer.mNumberBuffers значение 1
527     Записывает в InputBuffer.mBuffers[0].mNumberChannels значение StreamDesc.mChannelsPerFrame
528     Записывает в InputBuffer.mBuffers[0].mDataByteSize значение BufferList[InReadBuffer].mDataByteSize
529     Записывает в InputBuffer.mBuffers[0].mData значение Data
531     Объявляет — FAudioFileIO inUserData;
532     Записывает в inUserData.SrcBuffer значение &InputBuffer
533     Записывает в inUserData.SrcBytesPerFrame значение StreamDesc.mBytesPerFrame
534     Записывает в inUserData.SrcBufferSize значение *ReadLen
535     Записывает в inUserData.SrcReadFrames значение 0
537     Объявляет — OSStatus result = AudioConverterFillComplexBuffer(StreamConverter, &FVoiceCaptureCoreAudio::ConvertInputFormat, &inUserData, &FramesToCopy, &OutputBuffer, nullptr);
538     Если (result == 0 || result == eofErr)
540       Записывает в State значение EVoiceCaptureState::Ok
541       Записывает в *ReadLen значение inUserData.SrcReadFrames * StreamDesc.mBytesPerFrame
542       Записывает в *WriteLen значение FramesToCopy * OutputDesc.mBytesPerFrame
544     Иначе
546       Записывает в State значение EVoiceCaptureState::Error
547       Записывает в VoiceCaptureState значение EVoiceCaptureState::Error
551 Возвращает State
```

<a id="sym-1505286"></a>

## InitVoiceCapture

Source/Runtime/Online/Voice/Private/Mac/VoiceModuleMac.cpp, строка 583 · function

```
bool InitVoiceCapture()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 583–586

```
585 Возвращает true
```

<a id="sym-1505287"></a>

## ShutdownVoiceCapture

Source/Runtime/Online/Voice/Private/Mac/VoiceModuleMac.cpp, строка 588 · function

```
void ShutdownVoiceCapture()
```

AST · строки 588–590

```
589 Пустое тело функции.
```

<a id="sym-1505288"></a>

## CreateVoiceCaptureObject

Source/Runtime/Online/Voice/Private/Mac/VoiceModuleMac.cpp, строка 592 · function

```
IVoiceCapture * CreateVoiceCaptureObject(const FString & DeviceName,int32 SampleRate,int32 NumChannels)
```

AST · строки 592–601

```
594 Объявляет — IVoiceCapture* Capture = new FVoiceCaptureCoreAudio;
595 Если ( !Capture || !Capture->Init(DeviceName, SampleRate, NumChannels) )
597   Операция — delete Capture
598   Записывает в Capture значение nullptr
600 Возвращает Capture
```

<a id="sym-1505289"></a>

## DebugEncoderInfo

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.cpp, строка 41 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END void DebugEncoderInfo(OpusEncoder * Encoder)
```

AST · строки 41–76

```
43 Объявляет — int32 ErrCode = 0;
45 Объявляет — int32 BitRate = 0;
46 Записывает в ErrCode значение opus_encoder_ctl(Encoder, OPUS_GET_BITRATE(&BitRate))
47 Вызывает OPUS_CHECK_CTL(LogVoiceEncode, BitRate)
49 Объявляет — int32 Vbr = 0;
50 Записывает в ErrCode значение opus_encoder_ctl(Encoder, OPUS_GET_VBR(&Vbr))
51 Вызывает OPUS_CHECK_CTL(LogVoiceEncode, Vbr)
53 Объявляет — int32 SampleRate = 0;
54 Записывает в ErrCode значение opus_encoder_ctl(Encoder, OPUS_GET_SAMPLE_RATE(&SampleRate))
55 Вызывает OPUS_CHECK_CTL(LogVoiceEncode, SampleRate)
57 Объявляет — int32 Application = 0;
58 Записывает в ErrCode значение opus_encoder_ctl(Encoder, OPUS_GET_APPLICATION(&Application))
59 Вызывает OPUS_CHECK_CTL(LogVoiceEncode, Application)
61 Объявляет — int32 Signal = 0;
62 Записывает в ErrCode значение opus_encoder_ctl(Encoder, OPUS_GET_SIGNAL(&Signal))
63 Вызывает OPUS_CHECK_CTL(LogVoiceEncode, Signal)
65 Объявляет — int32 Complexity = 0;
66 Записывает в ErrCode значение opus_encoder_ctl(Encoder, OPUS_GET_COMPLEXITY(&Complexity))
67 Вызывает OPUS_CHECK_CTL(LogVoiceEncode, Complexity)
69 Вызывает UE_LOGF(LogVoiceEncode, Display, "Opus Encoder Details")
70 Вызывает UE_LOGF(LogVoiceEncode, Display, "- Application: %d", Application)
71 Вызывает UE_LOGF(LogVoiceEncode, Display, "- Signal: %d", Signal)
72 Вызывает UE_LOGF(LogVoiceEncode, Display, "- BitRate: %d", BitRate)
73 Вызывает UE_LOGF(LogVoiceEncode, Display, "- SampleRate: %d", SampleRate)
74 Вызывает UE_LOGF(LogVoiceEncode, Display, "- Vbr: %d", Vbr)
75 Вызывает UE_LOGF(LogVoiceEncode, Display, "- Complexity: %d", Complexity)
```

<a id="sym-1505290"></a>

## DebugDecoderInfo

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.cpp, строка 81 · function

```
void DebugDecoderInfo(OpusDecoder * Decoder)
```

AST · строки 81–96

```
83 Объявляет — int32 ErrCode = 0;
85 Объявляет — int32 Gain = 0;
86 Записывает в ErrCode значение opus_decoder_ctl(Decoder, OPUS_GET_GAIN(&Gain))
87 Вызывает OPUS_CHECK_CTL(LogVoiceDecode, Gain)
89 Объявляет — int32 Pitch = 0;
90 Записывает в ErrCode значение opus_decoder_ctl(Decoder, OPUS_GET_PITCH(&Pitch))
91 Вызывает OPUS_CHECK_CTL(LogVoiceDecode, Pitch)
93 Вызывает UE_LOGF(LogVoiceDecode, Display, "Opus Decoder Details")
94 Вызывает UE_LOGF(LogVoiceDecode, Display, "- Gain: %d", Gain)
95 Вызывает UE_LOGF(LogVoiceDecode, Display, "- Pitch: %d", Pitch)
```

<a id="sym-1505291"></a>

## DebugFrameInfoInternal

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.cpp, строка 101 · function

```
void DebugFrameInfoInternal(const uint8 * PacketData,uint32 PacketLength,uint32 SampleRate,bool bEncode)
```

AST · строки 101–179

```
103 Объявляет — int32 NumFrames = opus_packet_get_nb_frames(PacketData, PacketLength);
104 Если (NumFrames == OPUS_BAD_ARG || NumFrames == OPUS_INVALID_PACKET)
106   Вызывает UE_LOGF(LogVoice, Warning, "opus_packet_get_nb_frames: Invalid voice packet data!")
109 Объявляет — int32 NumSamples = opus_packet_get_nb_samples(PacketData, PacketLength, SampleRate);
110 Если (NumSamples == OPUS_BAD_ARG || NumSamples == OPUS_INVALID_PACKET)
112   Вызывает UE_LOGF(LogVoice, Warning, "opus_packet_get_nb_samples: Invalid voice packet data!")
115 Объявляет — int32 NumSamplesPerFrame = opus_packet_get_samples_per_frame(PacketData, SampleRate);
116 Объявляет — int32 Bandwidth = opus_packet_get_bandwidth(PacketData);
118 Объявляет — const TCHAR* BandwidthStr = nullptr;
119 Выбор ветви — switch (Bandwidth)
121   Ветка OPUS_BANDWIDTH_NARROWBAND
122     Записывает в BandwidthStr значение TEXT("NB")
123     Выходит из ближайшего цикла или switch — break;
124   Ветка OPUS_BANDWIDTH_MEDIUMBAND
125     Записывает в BandwidthStr значение TEXT("MB")
126     Выходит из ближайшего цикла или switch — break;
127   Ветка OPUS_BANDWIDTH_WIDEBAND
128     Записывает в BandwidthStr значение TEXT("WB")
129     Выходит из ближайшего цикла или switch — break;
130   Ветка OPUS_BANDWIDTH_SUPERWIDEBAND
131     Записывает в BandwidthStr значение TEXT("SWB")
132     Выходит из ближайшего цикла или switch — break;
133   Ветка OPUS_BANDWIDTH_FULLBAND
134     Записывает в BandwidthStr значение TEXT("FB")
135     Выходит из ближайшего цикла или switch — break;
136   Ветка OPUS_INVALID_PACKET
137   Ветка default
138     Записывает в BandwidthStr значение TEXT("Invalid")
139     Выходит из ближайшего цикла или switch — break;
149 Объявляет — uint8 TOC = 0;
151 Объявляет — const uint8* frames[48];
152 Объявляет — int16 size[48];
153 Объявляет — int32 payload_offset = 0;
154 Объявляет — int32 NumFramesParsed = opus_packet_parse(PacketData, PacketLength, &TOC, frames, size, &payload_offset);
157 Объявляет — int32 TOCEncoding = (TOC & 0xf8) >> 3;
160 Объявляет — bool TOCStereo = (TOC & 0x4) != 0 ? true : false;
167 Объявляет — int32 TOCMode = TOC & 0x3;
169 Если (bEncode)
171   Вызывает UE_LOGF(LogVoiceEncode, Verbose, "PacketLength: %d NumFrames: %d NumSamples: %d Bandwidth: %ls Encoding: %d Stereo: %d FrameDesc: %d", PacketLength, NumFrames, NumSamples, BandwidthStr, TOCEncoding, TOCStereo, TOCMode)
174 Иначе
176   Вызывает UE_LOGF(LogVoiceDecode, Verbose, "PacketLength: %d NumFrames: %d NumSamples: %d Bandwidth: %ls Encoding: %d Stereo: %d FrameDesc: %d", PacketLength, NumFrames, NumSamples, BandwidthStr, TOCEncoding, TOCStereo, TOCMode)
```

<a id="sym-1505292"></a>

## DebugFrameEncodeInfo

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.cpp, строка 181 · function

```
void DebugFrameEncodeInfo(const uint8 * PacketData,uint32 PacketLength,uint32 SampleRate)
```

Передаёт управление DebugFrameInfoInternal с аргументами PacketData, PacketLength, SampleRate, true. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает DebugFrameInfoInternal(PacketData, PacketLength, SampleRate, true)
```

<a id="sym-1505293"></a>

## DebugFrameDecodeInfo

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.cpp, строка 186 · function

```
void DebugFrameDecodeInfo(const uint8 * PacketData,uint32 PacketLength,uint32 SampleRate)
```

Передаёт управление DebugFrameInfoInternal с аргументами PacketData, PacketLength, SampleRate, false. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает DebugFrameInfoInternal(PacketData, PacketLength, SampleRate, false)
```

<a id="sym-1505294"></a>

## FVoiceEncoderOpus::FVoiceEncoderOpus

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.cpp, строка 191 · function

```
FVoiceEncoderOpus::FVoiceEncoderOpus()
```

AST · строки 191–200

```
191 Инициализирует — : SampleRate(0), NumChannels(0), FrameSize(0), Encoder(nullptr), LastEntropyIdx(0), Generation(0)
199 Вызывает FMemory::Memzero(Entropy, NUM_ENTROPY_VALUES * sizeof(uint32))
```

<a id="sym-1505295"></a>

## FVoiceEncoderOpus::~FVoiceEncoderOpus

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.cpp, строка 202 · function

```
FVoiceEncoderOpus::~FVoiceEncoderOpus()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает Destroy()
```

<a id="sym-1505296"></a>

## FVoiceEncoderOpus::Init

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.cpp, строка 207 · function

```
bool FVoiceEncoderOpus::Init(int32 InSampleRate,int32 InNumChannels,EAudioEncodeHint EncodeHint)
```

AST · строки 207–275

```
209 Вызывает UE_LOGF(LogVoiceEncode, Display, "EncoderVersion: %ls", ANSI_TO_TCHAR(opus_get_version_string()))
211 Если (InSampleRate != 8000 && InSampleRate != 12000 && InSampleRate != 16000 && InSampleRate != 24000 && InSampleRate != 48000)
217   Вызывает UE_LOGF(LogVoiceEncode, Warning, "Voice encoder doesn't support %d hz", InSampleRate)
218   Возвращает false
221 Если (InNumChannels < 1 || InNumChannels > 2)
223   Вызывает UE_LOGF(LogVoiceEncode, Warning, "Voice encoder only supports 1 or 2 channels")
224   Возвращает false
227 Записывает в SampleRate значение InSampleRate
228 Записывает в NumChannels значение InNumChannels
231 Записывает в FrameSize значение SampleRate / NUM_OPUS_FRAMES_PER_SEC
234 Объявляет — int32 EncError = 0;
236 Объявляет — const int32 Application = (EncodeHint == EAudioEncodeHint::VoiceEncode_Audio) ? OPUS_APPLICATION_AUDIO : OPUS_APPLICATION_VOIP;
238 Ветка препроцессора — #if USE_UE_MEM_ALLOC
239   Объявляет — const int32 EncSize = opus_encoder_get_size(NumChannels);
240   Записывает в Encoder значение (OpusEncoder*)FMemory::Malloc(EncSize)
241   Записывает в EncError значение opus_encoder_init(Encoder, SampleRate, NumChannels, Application)
242   Ветка препроцессора — #else
243     Записывает в Encoder значение opus_encoder_create(SampleRate, NumChannels, Application, &EncError)
246 Если (EncError == OPUS_OK)
249   Объявляет — const int32 UseVbr = 1;
250   Вызывает opus_encoder_ctl(Encoder, OPUS_SET_VBR(UseVbr))
253   Объявляет — const int32 UseCVbr = 0;
254   Вызывает opus_encoder_ctl(Encoder, OPUS_SET_VBR_CONSTRAINT(UseCVbr))
257   Объявляет — const int32 Complexity = 1;
258   Вызывает opus_encoder_ctl(Encoder, OPUS_SET_COMPLEXITY(Complexity))
261   Объявляет — const int32 InbandFEC = 0;
262   Вызывает opus_encoder_ctl(Encoder, OPUS_SET_INBAND_FEC(InbandFEC))
264   Ветка препроцессора — #if DEBUG_OPUS
265     Вызывает DebugEncoderInfo(Encoder)
268 Иначе
270   Вызывает UE_LOGF(LogVoiceEncode, Warning, "Failed to init Opus Encoder: %ls", ANSI_TO_TCHAR(opus_strerror(EncError)))
271   Вызывает Destroy()
274 Возвращает EncError == OPUS_OK
```

<a id="sym-1505297"></a>

## FVoiceEncoderOpus::Encode

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.cpp, строка 277 · function

```
int32 FVoiceEncoderOpus::Encode(const uint8 * RawPCMData,uint32 RawDataSize,uint8 * OutCompressedData,uint32 & OutCompressedDataSize)
```

AST · строки 277–384

```
279 Вызывает check(Encoder)
280 Вызывает SCOPE_CYCLE_COUNTER(STAT_Voice_Encoding)
281 Вызывает SET_DWORD_STAT(STAT_Encode_SampleRate, SampleRate)
282 Вызывает SET_DWORD_STAT(STAT_Encode_NumChannels, NumChannels)
284 Объявляет — int32 HeaderSize = 0;
285 Объявляет — const int32 BytesPerFrame = FrameSize * NumChannels * sizeof(opus_int16);
286 Объявляет — const int32 MaxFramesEncoded = MAX_OPUS_UNCOMPRESSED_BUFFER_SIZE / BytesPerFrame;
289 Объявляет — const int32 NumFramesToEncode = FMath::Min((int32)RawDataSize / BytesPerFrame, MaxFramesEncoded);
290 Объявляет — const int32 DataRemainder = RawDataSize % BytesPerFrame;
291 Объявляет — const int32 RawDataStride = BytesPerFrame;
293 Если (NumFramesToEncode == 0)
296   Вызывает check(DataRemainder == RawDataSize)
297   Записывает в OutCompressedDataSize значение 0
298   Возвращает DataRemainder
302 Вызывает check(NumFramesToEncode < MAX_uint8)
303 Записывает в OutCompressedData[0] значение (uint8)NumFramesToEncode
304 Записывает в OutCompressedData[1] значение Generation
305 Обновляет HeaderSize операцией += с 2 * sizeof(uint8)
308 Объявляет — uint16* CompressedOffsets = (uint16*)(OutCompressedData + HeaderSize);
309 Объявляет — const uint32 LengthOfCompressedOffsets = NumFramesToEncode * sizeof(uint16);
310 Обновляет HeaderSize операцией += с LengthOfCompressedOffsets
313 Ветка препроцессора — #if ADD_ENTROPY_TO_PACKET
314   Объявляет — uint32* EntropyOffsets = (uint32*)(OutCompressedData + HeaderSize);
315   Объявляет — uint32 LengthOfEntropyOffsets = NumFramesToEncode * sizeof(uint32);
316   Обновляет HeaderSize операцией += с LengthOfEntropyOffsets
320 Объявляет — int32 AvailableBufferSize = OutCompressedDataSize - HeaderSize;
323 Объявляет — uint8* CompressedDataStart = OutCompressedData + HeaderSize;
324 Объявляет — int32 CompressedBufferOffset = 0;
325 Цикл — for (int32 i = 0; i < NumFramesToEncode; i++)
327   Объявляет — int32 CompressedLength = opus_encode(Encoder, (const opus_int16*)(RawPCMData + (i * RawDataStride)), FrameSize, CompressedDataStart + CompressedBufferOffset, AvailableBufferSize);
328   Если (CompressedLength < 0)
330     Объявляет — const char* ErrorStr = opus_strerror(CompressedLength);
331     Вызывает UE_LOGF(LogVoiceEncode, Warning, "Failed to encode: [%d] %ls", CompressedLength, ANSI_TO_TCHAR(ErrorStr))
334     Записывает в OutCompressedData[0] значение 0
335     Записывает в OutCompressedDataSize значение 0
336     Возвращает 0
338   Иначе
338     Если (CompressedLength != 1)
340       Ветка препроцессора — #if ADD_ENTROPY_TO_PACKET
341         Вызывает opus_encoder_ctl(Encoder, OPUS_GET_FINAL_RANGE(&Entropy[LastEntropyIdx]))
343         Вызывает UE_LOGF(LogVoiceEncode, VeryVerbose, "Entropy[%d]=%d", i, Entropy[LastEntropyIdx])
344         Записывает в EntropyOffsets[i] значение Entropy[LastEntropyIdx]
346         Записывает в LastEntropyIdx значение (LastEntropyIdx + 1) % NUM_ENTROPY_VALUES
349       Ветка препроцессора — #if DEBUG_OPUS
350         Вызывает DebugFrameEncodeInfo(CompressedDataStart + CompressedBufferOffset, CompressedLength, SampleRate)
353       Обновляет AvailableBufferSize операцией -= с CompressedLength
354       Обновляет CompressedBufferOffset операцией += с CompressedLength
356       Вызывает check(CompressedBufferOffset < MAX_uint16)
357       Записывает в CompressedOffsets[i] значение (uint16)CompressedBufferOffset
359     Иначе
361       Вызывает UE_LOGF(LogVoiceEncode, Warning, "Nothing to encode!")
362       Записывает в CompressedOffsets[i] значение 0
363       Ветка препроцессора — #if ADD_ENTROPY_TO_PACKET
364         Записывает в EntropyOffsets[i] значение 0
370 Записывает в OutCompressedDataSize значение HeaderSize + CompressedBufferOffset
372 Вызывает UE_LOGF(LogVoiceEncode, VeryVerbose, "OpusEncode[%d]: RawSize: %d HeaderSize: %d CompressedSize: %d NumFramesEncoded: %d Remains: %d", Generation, RawDataSize, HeaderSize, OutCompressedDataSize, NumFramesToEncode, DataRemainder)
374 Ветка препроцессора — #if STATS
375   Объявляет — int32 BitRate = 0;
376   Объявляет — int32 ErrCode = opus_encoder_ctl(Encoder, OPUS_GET_BITRATE(&BitRate));
377   Вызывает SET_DWORD_STAT(STAT_Encode_Bitrate, BitRate)
378   Вызывает SET_FLOAT_STAT(STAT_Encode_CompressionRatio, (float)OutCompressedDataSize / (float)RawDataSize)
379   Вызывает SET_DWORD_STAT(STAT_Encode_OutSize, OutCompressedDataSize)
382 Записывает в Generation значение (Generation + 1) % MAX_uint8
383 Возвращает DataRemainder
```

<a id="sym-1505298"></a>

## FVoiceEncoderOpus::SetBitrate

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.cpp, строка 386 · function

```
bool FVoiceEncoderOpus::SetBitrate(int32 InBitRate)
```

AST · строки 386–404

```
388 Если (InBitRate >= 500 && InBitRate <= 512000)
391   Если (Encoder)
393     Объявляет — int32 EncError = opus_encoder_ctl(Encoder, OPUS_SET_BITRATE(InBitRate));
395     Ветка препроцессора — #if DEBUG_OPUS
396       Вызывает DebugEncoderInfo(Encoder)
399     Возвращает EncError == OPUS_OK
403 Возвращает false
```

<a id="sym-1505299"></a>

## FVoiceEncoderOpus::SetVBR

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.cpp, строка 406 · function

```
bool FVoiceEncoderOpus::SetVBR(bool bEnableVBR)
```

AST · строки 406–421

```
408 Если (Encoder)
410   Объявляет — const int32 UseVbr = bEnableVBR ? 1 : 0;
411   Объявляет — int32 EncError = opus_encoder_ctl(Encoder, OPUS_SET_VBR(UseVbr));
413   Ветка препроцессора — #if DEBUG_OPUS
414     Вызывает DebugEncoderInfo(Encoder)
417   Возвращает EncError == OPUS_OK
420 Возвращает false
```

<a id="sym-1505300"></a>

## FVoiceEncoderOpus::SetComplexity

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.cpp, строка 423 · function

```
bool FVoiceEncoderOpus::SetComplexity(int32 InComplexity)
```

AST · строки 423–441

```
425 Если (InComplexity >= 0 && InComplexity <= 10)
428   Если (Encoder)
430     Объявляет — int32 EncError = opus_encoder_ctl(Encoder, OPUS_SET_COMPLEXITY(InComplexity));
432     Ветка препроцессора — #if DEBUG_OPUS
433       Вызывает DebugEncoderInfo(Encoder)
436     Возвращает EncError == OPUS_OK
440 Возвращает false
```

<a id="sym-1505301"></a>

## FVoiceEncoderOpus::Reset

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.cpp, строка 443 · function

```
void FVoiceEncoderOpus::Reset()
```

AST · строки 443–458

```
445 Объявляет — int32 EncError = 0;
446 Если (Encoder)
448   Записывает в EncError значение opus_encoder_ctl(Encoder, OPUS_RESET_STATE)
449   Если (EncError != OPUS_OK)
451     Вызывает UE_LOGF(LogVoiceEncode, Warning, "Failure to reset Opus encoder")
454   Ветка препроцессора — #if DEBUG_OPUS
455     Вызывает DebugEncoderInfo(Encoder)
```

<a id="sym-1505302"></a>

## FVoiceEncoderOpus::Destroy

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.cpp, строка 460 · function

```
void FVoiceEncoderOpus::Destroy()
```

AST · строки 460–468

```
462 Ветка препроцессора — #if USE_UE_MEM_ALLOC
463   Вызывает FMemory::Free(Encoder)
464   Ветка препроцессора — #else
465     Вызывает opus_encoder_destroy(Encoder)
467 Записывает в Encoder значение nullptr
```

<a id="sym-1505303"></a>

## FVoiceEncoderOpus::DumpState

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.cpp, строка 470 · function

```
void FVoiceEncoderOpus::DumpState() const
```

AST · строки 470–480

```
472 Если (Encoder)
474   Вызывает DebugEncoderInfo(Encoder)
476 Иначе
478   Вызывает UE_LOGF(LogVoiceEncode, Display, "No encoder to dump state")
```

<a id="sym-1505304"></a>

## FVoiceDecoderOpus::FVoiceDecoderOpus

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.cpp, строка 482 · function

```
FVoiceDecoderOpus::FVoiceDecoderOpus()
```

AST · строки 482–491

```
482 Инициализирует — : SampleRate(0), NumChannels(0), FrameSize(0), Decoder(nullptr), LastEntropyIdx(0), LastGeneration(0)
490 Вызывает FMemory::Memzero(Entropy, NUM_ENTROPY_VALUES * sizeof(uint32))
```

<a id="sym-1505305"></a>

## FVoiceDecoderOpus::~FVoiceDecoderOpus

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.cpp, строка 493 · function

```
FVoiceDecoderOpus::~FVoiceDecoderOpus()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 493–496

```
495 Вызывает Destroy()
```

<a id="sym-1505306"></a>

## FVoiceDecoderOpus::Init

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.cpp, строка 498 · function

```
bool FVoiceDecoderOpus::Init(int32 InSampleRate,int32 InNumChannels)
```

AST · строки 498–546

```
500 Вызывает UE_LOGF(LogVoiceDecode, Display, "DecoderVersion: %ls", ANSI_TO_TCHAR(opus_get_version_string()))
502 Если (InSampleRate != 8000 && InSampleRate != 12000 && InSampleRate != 16000 && InSampleRate != 24000 && InSampleRate != 48000)
508   Вызывает UE_LOGF(LogVoiceDecode, Warning, "Voice decoder doesn't support %d hz", InSampleRate)
509   Возвращает false
512 Если (InNumChannels < 1 || InNumChannels > 2)
514   Вызывает UE_LOGF(LogVoiceDecode, Warning, "Voice decoder only supports 1 or 2 channels")
515   Возвращает false
518 Записывает в SampleRate значение InSampleRate
519 Записывает в NumChannels значение InNumChannels
522 Записывает в FrameSize значение SampleRate / NUM_OPUS_FRAMES_PER_SEC
524 Объявляет — int32 DecError = 0;
526 Ветка препроцессора — #if USE_UE_MEM_ALLOC
527   Объявляет — const int32 DecSize = opus_decoder_get_size(NumChannels);
528   Записывает в Decoder значение (OpusDecoder*)FMemory::Malloc(DecSize)
529   Записывает в DecError значение opus_decoder_init(Decoder, SampleRate, NumChannels)
530   Ветка препроцессора — #else
531     Записывает в Decoder значение opus_decoder_create(SampleRate, NumChannels, &DecError)
533 Если (DecError == OPUS_OK)
535   Ветка препроцессора — #if DEBUG_OPUS
536     Вызывает DebugDecoderInfo(Decoder)
539 Иначе
541   Вызывает UE_LOGF(LogVoiceDecode, Warning, "Failed to init Opus Decoder: %ls", ANSI_TO_TCHAR(opus_strerror(DecError)))
542   Вызывает Destroy()
545 Возвращает DecError == OPUS_OK
```

<a id="sym-1505307"></a>

## FVoiceDecoderOpus::Reset

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.cpp, строка 548 · function

```
void FVoiceDecoderOpus::Reset()
```

AST · строки 548–563

```
550 Объявляет — int32 DecError = 0;
551 Если (Decoder)
553   Записывает в DecError значение opus_decoder_ctl(Decoder, OPUS_RESET_STATE)
554   Если (DecError != OPUS_OK)
556     Вызывает UE_LOGF(LogVoiceDecode, Warning, "Failure to reset Opus decoder")
559   Ветка препроцессора — #if DEBUG_OPUS
560     Вызывает DebugDecoderInfo(Decoder)
```

<a id="sym-1505308"></a>

## FVoiceDecoderOpus::Destroy

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.cpp, строка 565 · function

```
void FVoiceDecoderOpus::Destroy()
```

AST · строки 565–573

```
567 Ветка препроцессора — #if USE_UE_MEM_ALLOC
568   Вызывает FMemory::Free(Decoder)
569   Ветка препроцессора — #else
570     Вызывает opus_decoder_destroy(Decoder)
572 Записывает в Decoder значение nullptr
```

<a id="sym-1505309"></a>

## SanityCheckHeader

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.cpp, строка 575 · function

```
bool SanityCheckHeader(uint32 HeaderSize,uint32 CompressedDataSize,int32 NumFramesToDecode,const uint16 * CompressedOffsets)
```

AST · строки 575–602

```
577 Объявляет — bool bHeaderDataOk = (HeaderSize <= CompressedDataSize);
578 Если (bHeaderDataOk)
581   Объявляет — uint16 LastCompressedOffset = 0;
582   Объявляет — int32 TotalCompressedBufferSize = 0;
583   Цикл — for (int32 Idx = 0; Idx < NumFramesToDecode; Idx++)
586     Если (CompressedOffsets[Idx] >= LastCompressedOffset)
588       Обновляет TotalCompressedBufferSize операцией += с (CompressedOffsets[Idx] - LastCompressedOffset)
589       Записывает в LastCompressedOffset значение CompressedOffsets[Idx]
591     Иначе
593       Записывает в bHeaderDataOk значение false
594       Выходит из ближайшего цикла или switch — break;
598   Записывает в bHeaderDataOk значение bHeaderDataOk && ((HeaderSize + TotalCompressedBufferSize) <= CompressedDataSize)
601 Возвращает bHeaderDataOk
```

<a id="sym-1505310"></a>

## FVoiceDecoderOpus::Decode

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.cpp, строка 604 · function

```
void FVoiceDecoderOpus::Decode(const uint8 * InCompressedData,uint32 CompressedDataSize,uint8 * OutRawPCMData,uint32 & OutRawDataSize)
```

AST · строки 604–736

```
606 Вызывает SCOPE_CYCLE_COUNTER(STAT_Voice_Decoding)
607 Вызывает SET_DWORD_STAT(STAT_Decode_SampleRate, SampleRate)
608 Вызывает SET_DWORD_STAT(STAT_Decode_NumChannels, NumChannels)
610 Объявляет — uint32 HeaderSize = (2 * sizeof(uint8));
611 Если (!InCompressedData || (CompressedDataSize < HeaderSize))
613   Записывает в OutRawDataSize значение 0
614   Завершает вызов без значения
617 Объявляет — const int32 BytesPerFrame = FrameSize * NumChannels * sizeof(opus_int16);
618 Объявляет — const int32 MaxFramesEncoded = MAX_OPUS_UNCOMPRESSED_BUFFER_SIZE / BytesPerFrame;
620 Объявляет — const int32 NumFramesToDecode = InCompressedData[0];
621 Объявляет — const int32 PacketGeneration = InCompressedData[1];
623 Если (PacketGeneration != LastGeneration + 1)
625   Вызывает UE_LOGF(LogVoiceDecode, Verbose, "Packet generation skipped from %d to %d", LastGeneration, PacketGeneration)
628 Если ((NumFramesToDecode > 0) && (NumFramesToDecode <= MaxFramesEncoded))
631   Объявляет — const uint16* CompressedOffsets = (const uint16*)(InCompressedData + HeaderSize);
632   Объявляет — uint32 LengthOfCompressedOffsets = NumFramesToDecode * sizeof(uint16);
633   Обновляет HeaderSize операцией += с LengthOfCompressedOffsets
635   Ветка препроцессора — #if ADD_ENTROPY_TO_PACKET
637     Объявляет — const uint32* EntropyOffsets = (uint32*)(InCompressedData + HeaderSize);
638     Объявляет — uint32 LengthOfEntropyOffsets = NumFramesToDecode * sizeof(uint32);
639     Обновляет HeaderSize операцией += с LengthOfEntropyOffsets
644   Если (SanityCheckHeader(HeaderSize, CompressedDataSize, NumFramesToDecode, CompressedOffsets))
647     Объявляет — const uint8* CompressedDataStart = (InCompressedData + HeaderSize);
649     Объявляет — int32 CompressedBufferOffset = 0;
650     Объявляет — int32 DecompressedBufferOffset = 0;
651     Объявляет — uint16 LastCompressedOffset = 0;
653     Цикл — for (int32 i = 0; i < NumFramesToDecode; i++)
655       Объявляет — const int32 UncompressedBufferAvail = (OutRawDataSize - DecompressedBufferOffset);
657       Если (UncompressedBufferAvail >= (MAX_OPUS_FRAMES * BytesPerFrame))
659         Если (CompressedOffsets[i] > 0)
661           Объявляет — const int32 CompressedBufferSize = (CompressedOffsets[i] - LastCompressedOffset);
663           Вызывает check(Decoder)
664           Объявляет — const int32 NumDecompressedSamples = opus_decode(Decoder, CompressedDataStart + CompressedBufferOffset, CompressedBufferSize, (opus_int16*)(OutRawPCMData + DecompressedBufferOffset), MAX_OPUS_FRAME_SIZE, 0);
668           Ветка препроцессора — #if DEBUG_OPUS
669             Вызывает DebugFrameDecodeInfo(CompressedDataStart + CompressedBufferOffset, CompressedBufferSize, SampleRate)
672           Если (NumDecompressedSamples < 0)
674             Объявляет — const char* ErrorStr = opus_strerror(NumDecompressedSamples);
675             Вызывает UE_LOGF(LogVoiceDecode, Warning, "Failed to decode: [%d] %ls", NumDecompressedSamples, ANSI_TO_TCHAR(ErrorStr))
677           Иначе
679             Если (NumDecompressedSamples != FrameSize)
681               Вызывает UE_LOGF(LogVoiceDecode, Warning, "Unexpected decode result NumSamplesDecoded %d != FrameSize %d", NumDecompressedSamples, FrameSize)
684             Ветка препроцессора — #if ADD_ENTROPY_TO_PACKET
685               Вызывает opus_decoder_ctl(Decoder, OPUS_GET_FINAL_RANGE(&Entropy[LastEntropyIdx]))
687               Если (Entropy[LastEntropyIdx] != EntropyOffsets[i])
689                 Вызывает UE_LOGF(LogVoiceDecode, Verbose, "Decoder Entropy[%d/%d] = %d expected %d", i, NumFramesToDecode - 1, Entropy[LastEntropyIdx], EntropyOffsets[i])
693               Записывает в LastEntropyIdx значение (LastEntropyIdx + 1) % NUM_ENTROPY_VALUES
697             Обновляет DecompressedBufferOffset операцией += с (NumDecompressedSamples * NumChannels * sizeof(opus_int16))
701           Обновляет CompressedBufferOffset операцией += с CompressedBufferSize
702           Записывает в LastCompressedOffset значение CompressedOffsets[i]
704         Иначе
706           Вызывает UE_LOGF(LogVoiceDecode, Verbose, "Decompression buffer skipped a frame")
710       Иначе
712         Вызывает UE_LOGF(LogVoiceDecode, Warning, "Decompression buffer too small to decode voice")
713         Выходит из ближайшего цикла или switch — break;
717     Записывает в OutRawDataSize значение DecompressedBufferOffset
719   Иначе
721     Вызывает UE_LOGF(LogVoiceDecode, Warning, "Failed to decode: header corrupted")
722     Записывает в OutRawDataSize значение 0
725 Иначе
727   Вызывает UE_LOGF(LogVoiceDecode, Warning, "Failed to decode: buffer corrupted")
728   Записывает в OutRawDataSize значение 0
731 Вызывает UE_LOGF(LogVoiceDecode, VeryVerbose, "OpusDecode[%d]: RawSize: %d HeaderSize: %d CompressedSize: %d NumFramesDecoded: %d ", PacketGeneration, OutRawDataSize, HeaderSize, CompressedDataSize, NumFramesToDecode)
732 Вызывает SET_FLOAT_STAT(STAT_Decode_CompressionRatio, (float)CompressedDataSize / (float)OutRawDataSize)
733 Вызывает SET_DWORD_STAT(STAT_Decode_OutSize, OutRawDataSize)
735 Записывает в LastGeneration значение PacketGeneration
```

<a id="sym-1505311"></a>

## FVoiceDecoderOpus::DumpState

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.cpp, строка 738 · function

```
void FVoiceDecoderOpus::DumpState() const
```

AST · строки 738–748

```
740 Если (Decoder)
742   Вызывает DebugDecoderInfo(Decoder)
744 Иначе
746   Вызывает UE_LOGF(LogVoiceDecode, Display, "No decoder to dump state")
```

<a id="sym-1505312"></a>

## FVoiceEncoderOpus::FVoiceEncoderOpus

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.h, строка 22 · prototype

```
FVoiceEncoderOpus::FVoiceEncoderOpus()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505294)

<a id="sym-1505313"></a>

## FVoiceEncoderOpus::~FVoiceEncoderOpus

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.h, строка 23 · prototype

```
FVoiceEncoderOpus::~FVoiceEncoderOpus()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505295)

<a id="sym-1505314"></a>

## FVoiceEncoderOpus::Init

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.h, строка 26 · prototype

```
bool FVoiceEncoderOpus::Init(int32 SampleRate,int32 NumChannels,EAudioEncodeHint EncodeHint)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505296)

Комментарий исходника

```
IVoiceEncoder
```

<a id="sym-1505315"></a>

## FVoiceEncoderOpus::Encode

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.h, строка 27 · prototype

```
int32 FVoiceEncoderOpus::Encode(const uint8 * RawPCMData,uint32 RawDataSize,uint8 * OutCompressedData,uint32 & OutCompressedDataSize)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505297)

<a id="sym-1505316"></a>

## FVoiceEncoderOpus::SetBitrate

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.h, строка 28 · prototype

```
bool FVoiceEncoderOpus::SetBitrate(int32 InBitRate)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505298)

<a id="sym-1505317"></a>

## FVoiceEncoderOpus::SetVBR

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.h, строка 29 · prototype

```
bool FVoiceEncoderOpus::SetVBR(bool bEnableVBR)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505299)

<a id="sym-1505318"></a>

## FVoiceEncoderOpus::SetComplexity

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.h, строка 30 · prototype

```
bool FVoiceEncoderOpus::SetComplexity(int32 InComplexity)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505300)

<a id="sym-1505319"></a>

## FVoiceEncoderOpus::Reset

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.h, строка 31 · prototype

```
void FVoiceEncoderOpus::Reset()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505301)

<a id="sym-1505320"></a>

## FVoiceEncoderOpus::Destroy

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.h, строка 32 · prototype

```
void FVoiceEncoderOpus::Destroy()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505302)

<a id="sym-1505321"></a>

## FVoiceEncoderOpus::DumpState

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.h, строка 33 · prototype

```
void FVoiceEncoderOpus::DumpState() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505303)

<a id="sym-1505322"></a>

## FVoiceDecoderOpus::FVoiceDecoderOpus

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.h, строка 66 · prototype

```
FVoiceDecoderOpus::FVoiceDecoderOpus()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505304)

<a id="sym-1505323"></a>

## FVoiceDecoderOpus::~FVoiceDecoderOpus

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.h, строка 67 · prototype

```
FVoiceDecoderOpus::~FVoiceDecoderOpus()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505305)

<a id="sym-1505324"></a>

## FVoiceDecoderOpus::Init

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.h, строка 70 · prototype

```
bool FVoiceDecoderOpus::Init(int32 SampleRate,int32 NumChannels)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505306)

Комментарий исходника

```
IVoiceDecoder
```

<a id="sym-1505325"></a>

## FVoiceDecoderOpus::Decode

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.h, строка 71 · prototype

```
void FVoiceDecoderOpus::Decode(const uint8 * CompressedData,uint32 CompressedDataSize,uint8 * OutRawPCMData,uint32 & OutRawDataSize)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505310)

<a id="sym-1505326"></a>

## FVoiceDecoderOpus::Reset

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.h, строка 72 · prototype

```
void FVoiceDecoderOpus::Reset()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505307)

<a id="sym-1505327"></a>

## FVoiceDecoderOpus::Destroy

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.h, строка 73 · prototype

```
void FVoiceDecoderOpus::Destroy()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505308)

<a id="sym-1505328"></a>

## FVoiceDecoderOpus::DumpState

Source/Runtime/Online/Voice/Private/VoiceCodecOpus.h, строка 74 · prototype

```
void FVoiceDecoderOpus::DumpState() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505311)

<a id="sym-1505329"></a>

## FVoiceDelayBuffer::Init

Source/Runtime/Online/Voice/Private/VoiceDelayBuffer.h, строка 22 · function

```
void FVoiceDelayBuffer::Init(int32 MaxLength)
```

AST · строки 22–28

```
24 Вызывает check(MaxLength > 1)
25 Вызывает InternalBuffer.Init(0, MaxLength)
26 Записывает в WriteIndex значение 0
27 Записывает в ReadIndex значение 0
```

<a id="sym-1505330"></a>

## FVoiceDelayBuffer::SetDelay

Source/Runtime/Online/Voice/Private/VoiceDelayBuffer.h, строка 31 · function

```
void FVoiceDelayBuffer::SetDelay(int32 NumSamples)
```

AST · строки 31–42

```
33 Объявляет — const int32 Delta = WriteIndex - NumSamples;
34 Если (Delta < 0)
36   Записывает в ReadIndex значение InternalBuffer.Num() + Delta
38 Иначе
40   Записывает в ReadIndex значение Delta
```

<a id="sym-1505331"></a>

## FVoiceDelayBuffer::GetBufferCount

Source/Runtime/Online/Voice/Private/VoiceDelayBuffer.h, строка 45 · function

```
int32 FVoiceDelayBuffer::GetBufferCount()
```

AST · строки 45–55

```
47 Если (ReadIndex > WriteIndex)
49   Возвращает WriteIndex + InternalBuffer.Num() - ReadIndex
51 Иначе
53   Возвращает WriteIndex - ReadIndex
```

<a id="sym-1505332"></a>

## FVoiceDelayBuffer::PushSample

Source/Runtime/Online/Voice/Private/VoiceDelayBuffer.h, строка 58 · function

```
void FVoiceDelayBuffer::PushSample(const SampleType & InSample)
```

AST · строки 58–62

```
60 Записывает в WriteIndex значение WriteIndex % InternalBuffer.Num()
61 Записывает в InternalBuffer[WriteIndex++] значение InSample
```

<a id="sym-1505333"></a>

## FVoiceDelayBuffer::PushFrame

Source/Runtime/Online/Voice/Private/VoiceDelayBuffer.h, строка 64 · function

```
void FVoiceDelayBuffer::PushFrame(const SampleType * InFrame,int32 NumChannels)
```

AST · строки 64–70

```
66 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ChannelIndex++)
68   Вызывает PushSample(InFrame[ChannelIndex])
```

<a id="sym-1505334"></a>

## FVoiceDelayBuffer::PopSample

Source/Runtime/Online/Voice/Private/VoiceDelayBuffer.h, строка 73 · function

```
SampleType FVoiceDelayBuffer::PopSample()
```

AST · строки 73–77

```
75 Записывает в ReadIndex значение ReadIndex % InternalBuffer.Num()
76 Возвращает InternalBuffer[ReadIndex++]
```

<a id="sym-1505335"></a>

## FVoiceDelayBuffer::ProcessSample

Source/Runtime/Online/Voice/Private/VoiceDelayBuffer.h, строка 80 · function

```
void FVoiceDelayBuffer::ProcessSample(const SampleType & InSample,SampleType & OutSample)
```

AST · строки 80–84

```
82 Вызывает PushSample(InSample)
83 Записывает в OutSample значение PopSample()
```

<a id="sym-1505336"></a>

## FVoiceDelayBuffer::PopBufferedAudio

Source/Runtime/Online/Voice/Private/VoiceDelayBuffer.h, строка 87 · function

```
int32 FVoiceDelayBuffer::PopBufferedAudio(SampleType * OutBuffer,int32 MaxNumSamples)
```

AST · строки 87–110

```
89 Записывает в ReadIndex значение ReadIndex % InternalBuffer.Num()
90 Объявляет — int32 SamplesToCopy = FMath::Min(MaxNumSamples, GetBufferCount());
92 Если (SamplesToCopy == 0)
94   Возвращает 0
97 Если (ReadIndex <= WriteIndex)
99   Вызывает FMemory::Memcpy(OutBuffer, InternalBuffer.GetData() + ReadIndex, SamplesToCopy * sizeof(SampleType))
101 Иначе
103   Объявляет — const int32 SamplesUntilEndOfBuffer = InternalBuffer.Num() - ReadIndex;
105   Вызывает FMemory::Memcpy(OutBuffer, InternalBuffer.GetData() + ReadIndex, SamplesUntilEndOfBuffer * sizeof(SampleType))
106   Вызывает FMemory::Memcpy(OutBuffer + SamplesUntilEndOfBuffer, InternalBuffer.GetData(), (SamplesToCopy - SamplesUntilEndOfBuffer) * sizeof(SampleType))
108 Записывает в ReadIndex значение ReadIndex + SamplesToCopy
109 Возвращает SamplesToCopy
```

<a id="sym-1505337"></a>

## IMPLEMENT_MODULE

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 8 · prototype

```
IMPLEMENT_MODULE(FVoiceModule,Voice)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1505338"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogVoice)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1505339"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogVoiceEncode)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1505340"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogVoiceDecode)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1505341"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogVoiceCapture)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1505342"></a>

## DEFINE_STAT

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 15 · prototype

```
DEFINE_STAT(STAT_Voice_Encoding)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1505343"></a>

## DEFINE_STAT

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 16 · prototype

```
DEFINE_STAT(STAT_Voice_Decoding)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1505344"></a>

## DEFINE_STAT

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 17 · prototype

```
DEFINE_STAT(STAT_Encode_SampleRate)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1505345"></a>

## DEFINE_STAT

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 18 · prototype

```
DEFINE_STAT(STAT_Encode_NumChannels)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1505346"></a>

## DEFINE_STAT

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 19 · prototype

```
DEFINE_STAT(STAT_Encode_Bitrate)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1505347"></a>

## DEFINE_STAT

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 20 · prototype

```
DEFINE_STAT(STAT_Encode_CompressionRatio)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1505348"></a>

## DEFINE_STAT

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 21 · prototype

```
DEFINE_STAT(STAT_Encode_OutSize)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1505349"></a>

## DEFINE_STAT

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 22 · prototype

```
DEFINE_STAT(STAT_Decode_SampleRate)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1505350"></a>

## DEFINE_STAT

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 23 · prototype

```
DEFINE_STAT(STAT_Decode_NumChannels)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1505351"></a>

## DEFINE_STAT

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 24 · prototype

```
DEFINE_STAT(STAT_Decode_CompressionRatio)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1505352"></a>

## DEFINE_STAT

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 25 · prototype

```
DEFINE_STAT(STAT_Decode_OutSize)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1505353"></a>

## InitVoiceCapture

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 29 · prototype

```
bool InitVoiceCapture()
```

Комментарий исходника

```
Implement these functions per platform to create the voice objects
```

<a id="sym-1505354"></a>

## ShutdownVoiceCapture

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 30 · prototype

```
void ShutdownVoiceCapture()
```

Реализация для этой записи пока не установлена.

<a id="sym-1505355"></a>

## CreateVoiceCaptureObject

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 31 · prototype

```
IVoiceCapture * CreateVoiceCaptureObject(const FString & DeviceName,int32 SampleRate,int32 NumChannels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1505356"></a>

## FVoiceModule::StartupModule

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 34 · function

```
void FVoiceModule::StartupModule()
```

AST · строки 34–52

```
36 Записывает в bEnabled значение false
37 Если (!GConfig->GetBool(TEXT("Voice"), TEXT("bEnabled"), bEnabled, GEngineIni))
39   Вызывает UE_LOGF(LogVoice, Warning, "Missing bEnabled key in Voice of DefaultEngine.ini")
42 Ветка препроцессора — #if PLATFORM_SUPPORTS_VOICE_CAPTURE
43   Если (bEnabled)
45     Если (!InitVoiceCapture())
47       Вызывает UE_LOGF(LogVoice, Warning, "Failed to initialize voice capture module")
48       Вызывает ShutdownVoiceCapture()
```

<a id="sym-1505357"></a>

## FVoiceModule::ShutdownModule

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 54 · function

```
void FVoiceModule::ShutdownModule()
```

AST · строки 54–62

```
56 Ветка препроцессора — #if PLATFORM_SUPPORTS_VOICE_CAPTURE
57   Если (bEnabled)
59     Вызывает ShutdownVoiceCapture()
```

<a id="sym-1505358"></a>

## FVoiceModule::CreateVoiceCapture

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 64 · function

```
TSharedPtr<IVoiceCapture> FVoiceModule::CreateVoiceCapture(const FString & DeviceName,int32 SampleRate,int32 NumChannels)
```

AST · строки 64–74

```
66 Ветка препроцессора — #if PLATFORM_SUPPORTS_VOICE_CAPTURE
67   Если (bEnabled)
70     Возвращает TSharedPtr<IVoiceCapture>(CreateVoiceCaptureObject(DeviceName, SampleRate, NumChannels))
73 Возвращает nullptr
```

<a id="sym-1505359"></a>

## FVoiceModule::CreateVoiceEncoder

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 76 · function

```
TSharedPtr<IVoiceEncoder> FVoiceModule::CreateVoiceEncoder(int32 SampleRate,int32 NumChannels,EAudioEncodeHint EncodeHint)
```

AST · строки 76–85

```
78 Если (bEnabled)
81   Возвращает TSharedPtr<IVoiceEncoder>(CreateVoiceEncoderObject(SampleRate, NumChannels, EncodeHint))
84 Возвращает nullptr
```

<a id="sym-1505360"></a>

## FVoiceModule::CreateVoiceEncoderObject

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 87 · function

```
IVoiceEncoder * FVoiceModule::CreateVoiceEncoderObject(int32 SampleRate,int32 NumChannels,EAudioEncodeHint EncodeHint)
```

AST · строки 87–101

```
89 Ветка препроцессора — #if PLATFORM_SUPPORTS_OPUS_CODEC
90   Объявляет — FVoiceEncoderOpus* NewEncoder = new FVoiceEncoderOpus;
91   Если (!NewEncoder->Init(SampleRate, NumChannels, EncodeHint))
93     Операция — delete NewEncoder
94     Записывает в NewEncoder значение nullptr
97   Возвращает NewEncoder
98   Ветка препроцессора — #else
99     Возвращает nullptr
```

<a id="sym-1505361"></a>

## FVoiceModule::CreateVoiceDecoder

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 103 · function

```
TSharedPtr<IVoiceDecoder> FVoiceModule::CreateVoiceDecoder(int32 SampleRate,int32 NumChannels)
```

AST · строки 103–112

```
105 Если (bEnabled)
108   Возвращает TSharedPtr<IVoiceDecoder>(CreateVoiceDecoderObject(SampleRate, NumChannels))
111 Возвращает nullptr
```

<a id="sym-1505362"></a>

## FVoiceModule::CreateVoiceDecoderObject

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 114 · function

```
IVoiceDecoder * FVoiceModule::CreateVoiceDecoderObject(int32 SampleRate,int32 NumChannels)
```

AST · строки 114–128

```
116 Ветка препроцессора — #if PLATFORM_SUPPORTS_OPUS_CODEC
117   Объявляет — FVoiceDecoderOpus* NewDecoder = new FVoiceDecoderOpus;
118   Если (!NewDecoder->Init(SampleRate, NumChannels))
120     Операция — delete NewDecoder
121     Записывает в NewDecoder значение nullptr
124   Возвращает NewDecoder
125   Ветка препроцессора — #else
126     Возвращает nullptr
```

<a id="sym-1505363"></a>

## FVoiceModule::DoesPlatformSupportVoiceCapture

Source/Runtime/Online/Voice/Private/VoiceModule.cpp, строка 130 · function

```
bool FVoiceModule::DoesPlatformSupportVoiceCapture()
```

AST · строки 130–133

```
132 Возвращает PLATFORM_SUPPORTS_VOICE_CAPTURE
```

<a id="sym-1505364"></a>

## FVoiceCaptureWindowsVars::FVoiceCaptureWindowsVars

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.cpp, строка 41 · function

```
FVoiceCaptureWindowsVars::FVoiceCaptureWindowsVars()
```

AST · строки 41–48

```
41 Инициализирует — : VoiceCaptureDev(nullptr), VoiceCaptureBuffer8(nullptr), NextCaptureOffset(0)
46 Записывает в StopEvent значение INVALID_HANDLE_VALUE
47 Вызывает Reset()
```

<a id="sym-1505365"></a>

## FVoiceCaptureWindowsVars::Reset

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.cpp, строка 50 · function

```
void FVoiceCaptureWindowsVars::Reset()
```

AST · строки 50–79

```
52 Если (StopEvent != INVALID_HANDLE_VALUE)
54   Вызывает CloseHandle(StopEvent)
55   Записывает в StopEvent значение INVALID_HANDLE_VALUE
59 Если (VoiceCaptureBuffer8)
61   Вызывает VoiceCaptureBuffer8->Release()
62   Записывает в VoiceCaptureBuffer8 значение nullptr
65 Если (VoiceCaptureDev)
67   Вызывает VoiceCaptureDev->Release()
68   Записывает в VoiceCaptureDev значение nullptr
71 Записывает в NextCaptureOffset значение 0
73 Вызывает FMemory::Memzero(&VoiceCaptureDeviceGuid, sizeof(GUID))
74 Вызывает FMemory::Memzero(&VoiceCaptureDevCaps, sizeof(VoiceCaptureDevCaps))
76 Вызывает FMemory::Memzero(&WavFormat, sizeof(WavFormat))
77 Вызывает FMemory::Memzero(&VoiceCaptureBufferDesc, sizeof(VoiceCaptureBufferDesc))
78 Вызывает FMemory::Memzero(&VoiceCaptureBufferCaps8, sizeof(VoiceCaptureBufferCaps8))
```

<a id="sym-1505366"></a>

## FVoiceCaptureWindows::FVoiceCaptureWindows

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.cpp, строка 82 · function

```
FVoiceCaptureWindows::FVoiceCaptureWindows()
```

AST · строки 82–88

```
82 Инициализирует — : CV(nullptr), LastCaptureTime(0.0), VoiceCaptureState(EVoiceCaptureState::UnInitialized)
87 Записывает в CV значение new FVoiceCaptureWindowsVars()
```

<a id="sym-1505367"></a>

## FVoiceCaptureWindows::~FVoiceCaptureWindows

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.cpp, строка 90 · function

```
FVoiceCaptureWindows::~FVoiceCaptureWindows()
```

AST · строки 90–105

```
92 Вызывает Shutdown()
94 Объявляет — FVoiceCaptureDeviceWindows* VoiceCaptureDev = FVoiceCaptureDeviceWindows::Get();
95 Если (VoiceCaptureDev)
97   Вызывает VoiceCaptureDev->FreeVoiceCaptureObject(this)
100 Если (CV)
102   Операция — delete CV
103   Записывает в CV значение nullptr
```

<a id="sym-1505368"></a>

## FVoiceCaptureWindows::Init

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.cpp, строка 107 · function

```
bool FVoiceCaptureWindows::Init(const FString & DeviceName,int32 SampleRate,int32 NumChannels)
```

AST · строки 107–145

```
109 Объявляет — FVoiceCaptureDeviceWindows* VoiceDev = FVoiceCaptureDeviceWindows::Get();
110 Если (!VoiceDev)
112   Вызывает UE_LOGF(LogVoiceCapture, Warning, "No voice capture interface.")
113   Возвращает false
117 Записывает в SampleCounter значение 0
118 Записывает в CachedSampleStart значение 0
121 Объявляет — static IConsoleVariable* SilenceDetectionAttackCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("voice.SilenceDetectionAttackTime"));
122 Вызывает check(SilenceDetectionAttackCVar)
123 Объявляет — static IConsoleVariable* SilenceDetectionReleaseCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("voice.SilenceDetectionReleaseTime"));
124 Вызывает check(SilenceDetectionReleaseCVar)
126 Объявляет — Audio::FInlineEnvelopeFollowerInitParams EnvelopeFollowerInitParams;
127 Записывает в EnvelopeFollowerInitParams.SampleRate значение SampleRate
128 Записывает в EnvelopeFollowerInitParams.AttackTimeMsec значение SilenceDetectionAttackCVar->GetFloat()
129 Записывает в EnvelopeFollowerInitParams.ReleaseTimeMsec значение SilenceDetectionReleaseCVar->GetFloat()
130 Записывает в EnvelopeFollowerInitParams.Mode значение Audio::EPeakMode::Peak
131 Записывает в EnvelopeFollowerInitParams.bIsAnalog значение MicSilenceDetectionConfig::IsAnalog
133 Вызывает MicLevelDetector.Init(EnvelopeFollowerInitParams)
135 Объявляет — const int32 AttackInSamples = SampleRate * SilenceDetectionAttackCVar->GetFloat() * 0.001f;
136 Вызывает LookaheadBuffer.Init(AttackInSamples + 1)
137 Вызывает LookaheadBuffer.SetDelay(AttackInSamples)
139 Вызывает NoiseGateAttenuator.Init(SampleRate)
141 Записывает в bIsMicActive значение false
142 Записывает в bWasMicAboveNoiseGateThreshold значение false
144 Возвращает CreateCaptureBuffer(DeviceName.IsEmpty() ? VoiceDev->DefaultVoiceCaptureDevice.DeviceName : DeviceName, SampleRate, NumChannels)
```

<a id="sym-1505369"></a>

## FVoiceCaptureWindows::CreateCaptureBuffer

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.cpp, строка 147 · function

```
bool FVoiceCaptureWindows::CreateCaptureBuffer(const FString & DeviceName,int32 SampleRate,int32 NumChannels)
```

AST · строки 147–287

```
150 Вызывает FreeCaptureBuffer()
151 Записывает в VoiceCaptureState значение EVoiceCaptureState::NotCapturing
153 Если (SampleRate < 8000 || SampleRate > 48000)
155   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Voice capture doesn't support %d hz", SampleRate)
156   Возвращает false
159 Если (NumChannels < 0 || NumChannels > 2)
161   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Voice capture only supports 1 or 2 channels")
162   Возвращает false
165 Объявляет — FVoiceCaptureDeviceWindows* VoiceDev = FVoiceCaptureDeviceWindows::Get();
166 Если (!VoiceDev)
168   Вызывает UE_LOGF(LogVoiceCapture, Warning, "No voice capture interface.")
169   Возвращает false
172 Объявляет — FVoiceCaptureDeviceWindows::FCaptureDeviceInfo* DeviceInfo = nullptr;
173 Если (DeviceName.IsEmpty())
175   Записывает в DeviceInfo значение &VoiceDev->DefaultVoiceCaptureDevice
177 Иначе
179   Записывает в DeviceInfo значение VoiceDev->Devices.Find(DeviceName)
182 Если (DeviceInfo)
184   Вызывает UE_LOGF(LogVoiceCapture, Display, "Creating capture %ls [%d:%d]", *DeviceInfo->DeviceName, SampleRate, NumChannels)
185   Записывает в CV->VoiceCaptureDeviceGuid значение DeviceInfo->DeviceId
188   Объявляет — HRESULT hr = DirectSoundCaptureCreate8(&DeviceInfo->DeviceId, &CV->VoiceCaptureDev, nullptr);
189   Если (FAILED(hr))
192     Вызывает UE_LOGF(LogVoiceCapture, Warning, "Failed to create capture device 0x%08x", hr)
193     Возвращает false
197   Записывает в CV->VoiceCaptureDevCaps.dwSize значение sizeof(DSCCAPS)
198   Записывает в hr значение CV->VoiceCaptureDev->GetCaps(&CV->VoiceCaptureDevCaps)
199   Если (FAILED(hr))
201     Вызывает UE_LOGF(LogVoiceCapture, Warning, "Failed to get mic device caps 0x%08x", hr)
202     Возвращает false
206   Записывает в CV->WavFormat.wFormatTag значение WAVE_FORMAT_PCM
207   Записывает в CV->WavFormat.nChannels значение NumChannels
208   Записывает в CV->WavFormat.wBitsPerSample значение 16
209   Записывает в CV->WavFormat.nSamplesPerSec значение SampleRate
210   Записывает в CV->WavFormat.nBlockAlign значение (CV->WavFormat.nChannels * CV->WavFormat.wBitsPerSample) / 8
211   Записывает в CV->WavFormat.nAvgBytesPerSec значение CV->WavFormat.nBlockAlign * CV->WavFormat.nSamplesPerSec
212   Записывает в CV->WavFormat.cbSize значение 0
215   Записывает в CV->VoiceCaptureBufferDesc.dwSize значение sizeof(DSCBUFFERDESC)
216   Записывает в CV->VoiceCaptureBufferDesc.dwFlags значение 0
217   Записывает в CV->VoiceCaptureBufferDesc.dwBufferBytes значение CV->WavFormat.nAvgBytesPerSec / 2
218   Записывает в CV->VoiceCaptureBufferDesc.dwReserved значение 0
219   Записывает в CV->VoiceCaptureBufferDesc.lpwfxFormat значение &CV->WavFormat
220   Записывает в CV->VoiceCaptureBufferDesc.dwFXCount значение 0
221   Записывает в CV->VoiceCaptureBufferDesc.lpDSCFXDesc значение nullptr
223   Объявляет — LPDIRECTSOUNDCAPTUREBUFFER VoiceBuffer = nullptr;
225   Записывает в hr значение CV->VoiceCaptureDev->CreateCaptureBuffer(&CV->VoiceCaptureBufferDesc, &VoiceBuffer, nullptr)
226   Если (FAILED(hr))
228     Вызывает UE_LOGF(LogVoiceCapture, Warning, "Failed to create voice capture buffer 0x%08x", hr)
229     Возвращает false
232   Записывает в hr значение VoiceBuffer->QueryInterface(IID_IDirectSoundCaptureBuffer8, (LPVOID*)&CV->VoiceCaptureBuffer8)
233   Вызывает VoiceBuffer->Release()
234   Записывает в VoiceBuffer значение nullptr
235   Если (FAILED(hr))
237     Вызывает UE_LOGF(LogVoiceCapture, Warning, "Failed to create voice capture buffer 0x%08x", hr)
238     Возвращает false
241   Записывает в CV->VoiceCaptureBufferCaps8.dwSize значение sizeof(DSCBCAPS)
242   Записывает в hr значение CV->VoiceCaptureBuffer8->GetCaps(&CV->VoiceCaptureBufferCaps8)
243   Если (FAILED(hr))
245     Вызывает UE_LOGF(LogVoiceCapture, Warning, "Failed to get voice buffer caps 0x%08x", hr)
246     Возвращает false
250   Ветка препроцессора — #if (0)
252     Объявляет — DWORD SizeWritten8 = 0;
253     Вызывает CV->VoiceCaptureBuffer8->GetFormat(nullptr, sizeof(WAVEFORMATEX), &SizeWritten8)
255     Объявляет — LPWAVEFORMATEX BufferFormat8 = (WAVEFORMATEX*)FMemory::Malloc(SizeWritten8);
256     Вызывает CV->VoiceCaptureBuffer8->GetFormat(BufferFormat8, SizeWritten8, &SizeWritten8)
257     Вызывает FMemory::Free(BufferFormat8)
262   Если (CreateNotifications(CV->VoiceCaptureBufferCaps8.dwBufferBytes))
265     Записывает в LastCaptureTime значение FPlatformTime::Seconds()
267   Иначе
269     Вызывает UE_LOGF(LogVoiceCapture, Warning, "Failed to create voice buffer notifications")
270     Возвращает false
273 Иначе
275   Вызывает UE_LOGF(LogVoiceCapture, Warning, "No voice capture device %ls found.", *DeviceName)
276   Возвращает false
279 Вызывает UncompressedAudioBuffer.Init(0, CV->VoiceCaptureBufferDesc.dwBufferBytes)
280 Вызывает check(UncompressedAudioBuffer.Max() >= (int32)CV->VoiceCaptureBufferCaps8.dwBufferBytes)
282 Записывает в NumInputChannels значение CV->WavFormat.nChannels
284 Вызывает ReleaseBuffer.Init((int32)CV->VoiceCaptureBufferCaps8.dwBufferBytes)
285 Вызывает ReleaseBuffer.SetDelay(1)
286 Возвращает true
```

<a id="sym-1505370"></a>

## FVoiceCaptureWindows::FreeCaptureBuffer

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.cpp, строка 289 · function

```
void FVoiceCaptureWindows::FreeCaptureBuffer()
```

AST · строки 289–298

```
292 Вызывает Stop()
295 Вызывает CV->Reset()
297 Записывает в VoiceCaptureState значение EVoiceCaptureState::UnInitialized
```

<a id="sym-1505371"></a>

## FVoiceCaptureWindows::Shutdown

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.cpp, строка 300 · function

```
void FVoiceCaptureWindows::Shutdown()
```

Передаёт управление FreeCaptureBuffer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 300–303

```
302 Вызывает FreeCaptureBuffer()
```

<a id="sym-1505372"></a>

## FVoiceCaptureWindows::Start

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.cpp, строка 305 · function

```
bool FVoiceCaptureWindows::Start()
```

AST · строки 305–324

```
307 Вызывает check(VoiceCaptureState != EVoiceCaptureState::UnInitialized)
309 Если (CV->VoiceCaptureBuffer8 == nullptr)
311   Вызывает UE_LOGF(LogVoiceCapture, Warning, "CV->VoiceCaptureBuffer8 == nullptr")
312   Возвращает false
315 Объявляет — HRESULT hr = CV->VoiceCaptureBuffer8->Start(DSCBSTART_LOOPING);
316 Если (FAILED(hr))
318   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Failed to start capture 0x%08x", hr)
319   Возвращает false
322 Записывает в VoiceCaptureState значение EVoiceCaptureState::NoData
323 Возвращает true
```

<a id="sym-1505373"></a>

## FVoiceCaptureWindows::Stop

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.cpp, строка 326 · function

```
void FVoiceCaptureWindows::Stop()
```

AST · строки 326–335

```
328 Если (CV->VoiceCaptureBuffer8 && VoiceCaptureState != EVoiceCaptureState::Stopping && VoiceCaptureState != EVoiceCaptureState::NotCapturing)
332   Вызывает CV->VoiceCaptureBuffer8->Stop()
333   Записывает в VoiceCaptureState значение EVoiceCaptureState::Stopping
```

<a id="sym-1505374"></a>

## FVoiceCaptureWindows::ChangeDevice

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.cpp, строка 337 · function

```
bool FVoiceCaptureWindows::ChangeDevice(const FString & DeviceName,int32 SampleRate,int32 NumChannels)
```

AST · строки 337–348

```
339 Если (VoiceCaptureState != EVoiceCaptureState::UnInitialized)
341   Возвращает CreateCaptureBuffer(DeviceName, SampleRate, NumChannels)
343 Иначе
345   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Unable to change device, not initialized")
346   Возвращает false
```

<a id="sym-1505375"></a>

## FVoiceCaptureWindows::IsCapturing

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.cpp, строка 350 · function

```
bool FVoiceCaptureWindows::IsCapturing()
```

AST · строки 350–367

```
352 Если (CV->VoiceCaptureBuffer8)
354   Объявляет — DWORD Status = 0;
356   Объявляет — HRESULT hr = CV->VoiceCaptureBuffer8->GetStatus(&Status);
357   Если (FAILED(hr))
359     Вызывает UE_LOGF(LogVoiceCapture, Warning, "Failed to get voice buffer status 0x%08x", hr)
363   Возвращает Status & DSCBSTATUS_CAPTURING ? true : false
366 Возвращает false
```

<a id="sym-1505376"></a>

## FVoiceCaptureWindows::GetCaptureState

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.cpp, строка 369 · function

```
EVoiceCaptureState::Type FVoiceCaptureWindows::GetCaptureState(uint32 & OutAvailableVoiceData) const
```

AST · строки 369–382

```
371 Если (VoiceCaptureState != EVoiceCaptureState::UnInitialized && VoiceCaptureState != EVoiceCaptureState::Error)
374   Записывает в OutAvailableVoiceData значение UncompressedAudioBuffer.Num()
376 Иначе
378   Записывает в OutAvailableVoiceData значение 0
381 Возвращает VoiceCaptureState
```

<a id="sym-1505377"></a>

## FVoiceCaptureWindows::ProcessData

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.cpp, строка 384 · function

```
void FVoiceCaptureWindows::ProcessData()
```

AST · строки 384–671

```
386 Объявляет — DWORD CurrentCapturePos = 0;
387 Объявляет — DWORD CurrentReadPos = 0;
389 Объявляет — HRESULT hr = CV->VoiceCaptureBuffer8 ? CV->VoiceCaptureBuffer8->GetCurrentPosition(&CurrentCapturePos, &CurrentReadPos) : E_FAIL;
390 Если (FAILED(hr))
392   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Failed to get voice buffer cursor position 0x%08x", hr)
393   Записывает в VoiceCaptureState значение EVoiceCaptureState::Error
394   Завершает вызов без значения
397 Объявляет — DWORD LockSize = ((CurrentReadPos - CV->NextCaptureOffset) + CV->VoiceCaptureBufferCaps8.dwBufferBytes) % CV->VoiceCaptureBufferCaps8.dwBufferBytes;
398 Если (LockSize != 0)
402   Объявляет — DWORD CaptureFlags = 0;
403   Объявляет — DWORD CaptureLength = 0;
404   Объявляет — void* CaptureData = nullptr;
405   Объявляет — DWORD CaptureLength2 = 0;
406   Объявляет — void* CaptureData2 = nullptr;
407   Записывает в hr значение CV->VoiceCaptureBuffer8->Lock(CV->NextCaptureOffset, LockSize, &CaptureData, &CaptureLength, &CaptureData2, &CaptureLength2, CaptureFlags)
410   Если (SUCCEEDED(hr))
412     Объявляет — const DWORD OriginalCaptureLength = CaptureLength;
413     Объявляет — const DWORD OriginalCaptureLength2 = CaptureLength2;
415     Если (UncompressedAudioBuffer.Num() + CaptureLength + CaptureLength2 > (DWORD)UncompressedAudioBuffer.Max())
417       Вызывает UE_LOGF(LogVoiceCapture, Warning, "Resetting UncompressedAudioBuffer.")
418       Вызывает UncompressedAudioBuffer.Empty(UncompressedAudioBuffer.Max())
419       Записывает в VoiceCaptureState значение EVoiceCaptureState::NoData
422     Объявляет — const int32 Offset = UncompressedAudioBuffer.Num();
424     Записывает в CaptureLength значение FMath::Min(CaptureLength, (DWORD)UncompressedAudioBuffer.Max())
425     Записывает в CaptureLength2 значение FMath::Min(CaptureLength2, (DWORD)UncompressedAudioBuffer.Max() - CaptureLength)
428     Вызывает UncompressedAudioBuffer.AddUninitialized(CaptureLength + CaptureLength2 + (ReleaseBuffer.GetBufferCount() * sizeof(int16)))
431     Объявляет — int16* AudioBuffer = (int16*)(UncompressedAudioBuffer.GetData() + Offset);
432     Объявляет — int16* InputBuffer = (int16*)CaptureData;
435     Объявляет — int32 SamplesPushedToUncompressedAudioBuffer = ReleaseBuffer.PopBufferedAudio(AudioBuffer, ReleaseBuffer.GetBufferCount());
436     Обновляет AudioBuffer операцией += с SamplesPushedToUncompressedAudioBuffer
438     Объявляет — static IConsoleVariable* SilenceDetectionThresholdCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("voice.SilenceDetectionThreshold"));
439     Вызывает check(SilenceDetectionThresholdCVar)
440     Объявляет — const float MicSilenceThreshold = SilenceDetectionThresholdCVar->GetFloat();
442     Объявляет — static IConsoleVariable* NoiseGateThresholdCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("voice.MicNoiseGateThreshold"));
443     Вызывает check(NoiseGateThresholdCVar)
444     Объявляет — const float MicNoiseGateThreshold = NoiseGateThresholdCVar->GetFloat();
446     Объявляет — static IConsoleVariable* NoiseGateAttackTimeCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("voice.MicNoiseAttackTime"));
447     Вызывает check(NoiseGateAttackTimeCVar)
448     Объявляет — const float MicNoiseGateAttackTime = NoiseGateAttackTimeCVar->GetFloat();
450     Объявляет — static IConsoleVariable* NoiseGateReleaseTimeCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("voice.MicNoiseReleaseTime"));
451     Вызывает check(NoiseGateReleaseTimeCVar)
452     Объявляет — const float MicNoiseGateReleaseTime = NoiseGateReleaseTimeCVar->GetFloat();
454     Объявляет — static IConsoleVariable* MicInputGainCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("voice.MicInputGain"));
455     Вызывает check(MicInputGainCVar)
456     Объявляет — const float MicInputGain = MicInputGainCVar->GetFloat();
458     Объявляет — static IConsoleVariable* MicStereoBiasCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("voice.MicStereoBias"));
459     Вызывает check(MicStereoBiasCVar)
460     Объявляет — const float MicStereoBias = FMath::Clamp(MicStereoBiasCVar->GetFloat(), -1.0f, 1.0f);
462     Объявляет — float LeftGain = 1.0f;
463     Объявляет — float RightGain = 1.0f;
465     Вызывает Audio::GetStereoPan(MicStereoBias, LeftGain, RightGain)
468     Объявляет — const float StereoGainMax = FMath::Max(LeftGain, RightGain);
469     Обновляет LeftGain операцией /= с StereoGainMax
470     Обновляет RightGain операцией /= с StereoGainMax
472     Объявляет — bool bMicReleased = false;
474     Записывает в CurrentSampleStart значение CachedSampleStart
475     Объявляет — const int32 TotalNumFrames = CaptureLength / sizeof(int16);
478     Цикл — for (int32 FrameIndex = 0; FrameIndex < TotalNumFrames; FrameIndex += NumInputChannels)
480       Объявляет — int16 Temp = 0;
482       Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumInputChannels; ChannelIndex++)
484         Обновляет Temp операцией += с InputBuffer[FrameIndex + ChannelIndex]
488       Объявляет — float Envelope = MicLevelDetector.ProcessSample(Temp / 32768.f);
489       Вызывает LookaheadBuffer.ProcessSample(Temp, Temp)
491       Записывает в bIsMicActive значение Envelope > MicSilenceThreshold
494       Объявляет — const bool bIsMicAboveNoiseGateThreshold = Envelope > MicNoiseGateThreshold;
496       Если (bIsMicAboveNoiseGateThreshold && !bWasMicAboveNoiseGateThreshold)
498         Вызывает NoiseGateAttenuator.SetValue(1.0f, MicNoiseGateAttackTime)
500       Иначе
500         Если (!bIsMicAboveNoiseGateThreshold && bWasMicAboveNoiseGateThreshold)
502           Вызывает NoiseGateAttenuator.SetValue(0.0f, MicNoiseGateReleaseTime)
505       Записывает в bWasMicAboveNoiseGateThreshold значение bIsMicAboveNoiseGateThreshold
507       Если (bIsMicActive)
509         Если (bMicReleased)
512           Объявляет — const float TotalMicGain = MicInputGain * NoiseGateAttenuator.GetNextValue();
513           Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumInputChannels; ChannelIndex++)
515             Объявляет — const float BiasedMicGain = (ChannelIndex % 2 == 0) ? (TotalMicGain * LeftGain) : (TotalMicGain * RightGain);
517             Объявляет — Audio::TSampleRef<int16> SampleRef(InputBuffer[FrameIndex + ChannelIndex]);
518             Записывает в SampleRef значение SampleRef * BiasedMicGain
521           Вызывает ReleaseBuffer.PushFrame(&InputBuffer[FrameIndex], NumInputChannels)
524           Если (!bSampleStartCached)
526             Записывает в CachedSampleStart значение SampleCounter
527             Записывает в bSampleStartCached значение true
530         Иначе
533           Объявляет — const float TotalMicGain = MicInputGain * NoiseGateAttenuator.GetNextValue();
534           Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumInputChannels; ChannelIndex++)
536             Объявляет — const float BiasedMicGain = (ChannelIndex % 2 == 0) ? (TotalMicGain * LeftGain) : (TotalMicGain * RightGain);
538             Объявляет — Audio::TSampleRef<int16> SampleRef(InputBuffer[FrameIndex + ChannelIndex]);
539             Записывает в SampleRef значение SampleRef * BiasedMicGain
542           Вызывает FMemory::Memcpy(&AudioBuffer[FrameIndex], &InputBuffer[FrameIndex], sizeof(int16) * NumInputChannels)
543           Обновляет SamplesPushedToUncompressedAudioBuffer операцией += с NumInputChannels
546       Иначе
548         Записывает в bMicReleased значение true
550       Операция — SampleCounter++
554     Обновляет AudioBuffer операцией += с TotalNumFrames
555     Записывает в InputBuffer значение (int16*)CaptureData2
556     Объявляет — const int32 TotalNumFrames2 = CaptureLength2 / sizeof(int16);
557     Цикл — for (int32 FrameIndex = 0; FrameIndex < TotalNumFrames2; FrameIndex += NumInputChannels)
559       Объявляет — int16 Temp = 0;
561       Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumInputChannels; ChannelIndex++)
563         Вызывает CA_SUPPRESS(6385)
564         Обновляет Temp операцией += с InputBuffer[FrameIndex + ChannelIndex]
568       Объявляет — float Envelope = MicLevelDetector.ProcessSample(static_cast<float>(Temp) / 32768.f);
569       Вызывает LookaheadBuffer.ProcessSample(Temp, Temp)
571       Записывает в bIsMicActive значение Envelope > MicSilenceThreshold
574       Объявляет — const bool bIsMicAboveNoiseGateThreshold = Envelope > MicNoiseGateThreshold;
576       Если (bIsMicAboveNoiseGateThreshold && !bWasMicAboveNoiseGateThreshold)
578         Вызывает NoiseGateAttenuator.SetValue(1.0f, MicNoiseGateAttackTime)
580       Иначе
580         Если (!bIsMicAboveNoiseGateThreshold && bWasMicAboveNoiseGateThreshold)
582           Вызывает NoiseGateAttenuator.SetValue(0.0f, MicNoiseGateReleaseTime)
585       Записывает в bWasMicAboveNoiseGateThreshold значение bIsMicAboveNoiseGateThreshold
587       Если (bIsMicActive)
589         Если (bMicReleased)
592           Объявляет — const float TotalMicGain = MicInputGain * NoiseGateAttenuator.GetNextValue();
593           Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumInputChannels; ChannelIndex++)
595             Объявляет — const float BiasedMicGain = (ChannelIndex % 2 == 0) ? (TotalMicGain * LeftGain) : (TotalMicGain * RightGain);
597             Объявляет — Audio::TSampleRef<int16> SampleRef(InputBuffer[FrameIndex + ChannelIndex]);
598             Записывает в SampleRef значение SampleRef * BiasedMicGain
601           Вызывает ReleaseBuffer.PushFrame(&InputBuffer[FrameIndex], NumInputChannels)
603           Если (!bSampleStartCached)
605             Записывает в CachedSampleStart значение SampleCounter
606             Записывает в bSampleStartCached значение true
609         Иначе
612           Объявляет — const float TotalMicGain = MicInputGain * NoiseGateAttenuator.GetNextValue();
613           Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumInputChannels; ChannelIndex++)
615             Объявляет — const float BiasedMicGain = (ChannelIndex % 2 == 0) ? (TotalMicGain * LeftGain) : (TotalMicGain * RightGain);
617             Объявляет — Audio::TSampleRef<int16> SampleRef(InputBuffer[FrameIndex + ChannelIndex]);
618             Записывает в SampleRef значение SampleRef * BiasedMicGain
621           Вызывает FMemory::Memcpy(&AudioBuffer[FrameIndex], &InputBuffer[FrameIndex], sizeof(int16) * NumInputChannels)
622           Обновляет SamplesPushedToUncompressedAudioBuffer операцией += с NumInputChannels
625       Иначе
627         Записывает в bMicReleased значение true
629       Операция — SampleCounter++
632     Если (!bSampleStartCached)
634       Записывает в CachedSampleStart значение SampleCounter
637     Записывает в bSampleStartCached значение false
639     Вызывает UncompressedAudioBuffer.SetNum(Offset + (SamplesPushedToUncompressedAudioBuffer * sizeof(int16)), EAllowShrinking::No)
641     Вызывает CA_SUPPRESS(6385)
642     Вызывает CV->VoiceCaptureBuffer8->Unlock(CaptureData, OriginalCaptureLength, CaptureData2, OriginalCaptureLength2)
645     Записывает в CV->NextCaptureOffset значение (CV->NextCaptureOffset + CaptureLength) % CV->VoiceCaptureBufferCaps8.dwBufferBytes
646     Записывает в CV->NextCaptureOffset значение (CV->NextCaptureOffset + CaptureLength2) % CV->VoiceCaptureBufferCaps8.dwBufferBytes
649     Если (SamplesPushedToUncompressedAudioBuffer > 0)
651       Записывает в VoiceCaptureState значение EVoiceCaptureState::Ok
653     Иначе
655       Записывает в VoiceCaptureState значение EVoiceCaptureState::NoData
658     Ветка препроцессора — #if !UE_BUILD_SHIPPING
660       Объявляет — const double NewTime = FPlatformTime::Seconds();
661       Вызывает UE_LOGF(LogVoiceCapture, VeryVerbose, "LastCapture: %f %ls", (NewTime - LastCaptureTime) * 1000.0, EVoiceCaptureState::ToString(VoiceCaptureState))
662       Записывает в LastCaptureTime значение NewTime
665   Иначе
667     Вызывает UE_LOGF(LogVoiceCapture, Warning, "Failed to lock voice buffer 0x%08x", hr)
668     Записывает в VoiceCaptureState значение EVoiceCaptureState::Error
```

<a id="sym-1505378"></a>

## FVoiceCaptureWindows::GetVoiceData

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.cpp, строка 673 · function

```
EVoiceCaptureState::Type FVoiceCaptureWindows::GetVoiceData(uint8 * OutVoiceBuffer,const uint32 InVoiceBufferSize,uint32 & OutBytesWritten,uint64 & OutSampleClockCounter)
```

AST · строки 673–744

```
675 Объявляет — EVoiceCaptureState::Type NewMicState = VoiceCaptureState;
676 Записывает в OutBytesWritten значение 0
678 Если (VoiceCaptureState == EVoiceCaptureState::Ok || VoiceCaptureState == EVoiceCaptureState::Stopping)
682   Если (InVoiceBufferSize >= (uint32) UncompressedAudioBuffer.Num())
684     Записывает в OutBytesWritten значение UncompressedAudioBuffer.Num()
685     Вызывает FMemory::Memcpy(OutVoiceBuffer, UncompressedAudioBuffer.GetData(), OutBytesWritten)
686     Записывает в VoiceCaptureState значение EVoiceCaptureState::NoData
687     Вызывает UncompressedAudioBuffer.Reset()
689     Записывает в OutSampleClockCounter значение CurrentSampleStart
691   Иначе
693     Записывает в NewMicState значение EVoiceCaptureState::BufferTooSmall
698 Если (MicrophoneOutput.Num() > 0)
701   Объявляет — int16* OutputData = reinterpret_cast<int16*>(OutVoiceBuffer);
702   Объявляет — uint32 NumSamples = OutBytesWritten / sizeof(int16);
703   Вызывает ConversionBuffer.Reset()
705   Вызывает ConversionBuffer.Append(OutputData, NumSamples, NumInputChannels, 16000)
707   Если (NumInputChannels > 1)
710     Вызывает ConversionBuffer.MixBufferToChannels(1)
713   Вызывает MicrophoneOutput.PushAudio(ConversionBuffer.GetData(), ConversionBuffer.GetNumSamples())
717 Если (DisplayAmplitudeCvar && GEngine)
719   Объявляет — static double TimeLastPrinted = FPlatformTime::Seconds();
721   Объявляет — static const double AmplitudeStringDisplayRate = 0.05;
722   Объявляет — static const int32 TotalNumTicks = 32;
724   Если (FPlatformTime::Seconds() - TimeLastPrinted > AmplitudeStringDisplayRate)
726     Объявляет — const float MicLevel = MicLevelDetector.GetValue();
727     Объявляет — FString PrintString = FString::Printf(TEXT("Mic Amp: %.2f"), MicLevel);
729     Объявляет — int32 NumTicks = FMath::FloorToInt(MicLevel * TotalNumTicks);
731     Цикл — for (int32 Iteration = 0; Iteration < NumTicks; Iteration++)
733       Вызывает PrintString.AppendChar(TCHAR('|'))
736     Объявляет — FColor TextColor = FLinearColor::LerpUsingHSV(FLinearColor::Green, FLinearColor::Red, MicLevel).ToFColor(true);
738     Вызывает GEngine->AddOnScreenDebugMessage(30, static_cast<float>(AmplitudeStringDisplayRate), TextColor, PrintString, false)
739     Записывает в TimeLastPrinted значение FPlatformTime::Seconds()
743 Возвращает NewMicState
```

<a id="sym-1505379"></a>

## FVoiceCaptureWindows::GetVoiceData

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.cpp, строка 746 · function

```
EVoiceCaptureState::Type FVoiceCaptureWindows::GetVoiceData(uint8 * OutVoiceBuffer,uint32 InVoiceBufferSize,uint32 & OutAvailableVoiceData)
```

AST · строки 746–750

```
748 Объявляет — uint64 UnusedSampleCounter = 0;
749 Возвращает GetVoiceData(OutVoiceBuffer, InVoiceBufferSize, OutAvailableVoiceData, UnusedSampleCounter)
```

<a id="sym-1505380"></a>

## FVoiceCaptureWindows::GetBufferSize

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.cpp, строка 752 · function

```
int32 FVoiceCaptureWindows::GetBufferSize() const
```

AST · строки 752–760

```
754 Если (VoiceCaptureState != EVoiceCaptureState::UnInitialized)
756   Возвращает CV->VoiceCaptureBufferCaps8.dwBufferBytes
759 Возвращает 0
```

<a id="sym-1505381"></a>

## FVoiceCaptureWindows::CreateNotifications

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.cpp, строка 762 · function

```
bool FVoiceCaptureWindows::CreateNotifications(uint32 BufferSize)
```

AST · строки 762–807

```
764 Объявляет — bool bSuccess = false;
766 Объявляет — LPDIRECTSOUNDNOTIFY8 NotifyInt = nullptr;
768 Объявляет — HRESULT hr = CV->VoiceCaptureBuffer8->QueryInterface(IID_IDirectSoundNotify, (LPVOID*)&NotifyInt);
769 Если (SUCCEEDED(hr))
772   Записывает в CV->StopEvent значение CreateEvent(nullptr, true, false, nullptr)
773   Если (CV->StopEvent == NULL || CV->StopEvent == INVALID_HANDLE_VALUE)
775     Вызывает UE_LOGF(LogVoiceCapture, Warning, "Error creating stop event")
777   Иначе
779     Объявляет — DSBPOSITIONNOTIFY StopEvent;
782     Записывает в StopEvent.dwOffset значение DSBPN_OFFSETSTOP
783     Записывает в StopEvent.hEventNotify значение CV->StopEvent
785     Записывает в hr значение NotifyInt->SetNotificationPositions(1, &StopEvent)
786     Если (SUCCEEDED(hr))
788       Записывает в bSuccess значение true
790     Иначе
792       Вызывает UE_LOGF(LogVoiceCapture, Warning, "Failed to set stop notifications 0x%08x", hr)
794       Вызывает CloseHandle(CV->StopEvent)
795       Записывает в CV->StopEvent значение INVALID_HANDLE_VALUE
799   Вызывает NotifyInt->Release()
801 Иначе
803   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Failed to create voice notification interface 0x%08x", hr)
806 Возвращает bSuccess
```

<a id="sym-1505382"></a>

## FVoiceCaptureWindows::Tick

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.cpp, строка 809 · function

```
bool FVoiceCaptureWindows::Tick(float DeltaTime)
```

AST · строки 809–828

```
811 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FVoiceCaptureWindows_Tick)
813 Если (VoiceCaptureState != EVoiceCaptureState::UnInitialized && VoiceCaptureState != EVoiceCaptureState::NotCapturing)
816   Вызывает ProcessData()
818   Если (CV->StopEvent != INVALID_HANDLE_VALUE && WaitForSingleObject(CV->StopEvent, 0) == WAIT_OBJECT_0)
820     Вызывает UE_LOGF(LogVoiceCapture, Verbose, "Voice capture stopped")
821     Вызывает ResetEvent(CV->StopEvent)
822     Записывает в VoiceCaptureState значение EVoiceCaptureState::NotCapturing
823     Вызывает UncompressedAudioBuffer.Empty(UncompressedAudioBuffer.Max())
827 Возвращает true
```

<a id="sym-1505383"></a>

## FVoiceCaptureWindows::GetCurrentAmplitude

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.cpp, строка 830 · function

```
float FVoiceCaptureWindows::GetCurrentAmplitude() const
```

Возвращает результат MicLevelDetector.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 830–833

```
832 Возвращает MicLevelDetector.GetValue()
```

<a id="sym-1505384"></a>

## FVoiceCaptureWindows::DumpState

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.cpp, строка 835 · function

```
void FVoiceCaptureWindows::DumpState() const
```

AST с фрагментами · строки 835–875

```
837 Ветка препроцессора — #if !NO_LOGGING
838   Если (CV)
840     Объявляет — extern FString PrintMSGUID(LPGUID Guid);
841     Вызывает UE_LOGF(LogVoiceCapture, Display, "Device %ls", *PrintMSGUID(&CV->VoiceCaptureDeviceGuid))
843     Вызывает UE_LOG(LogVoiceCapture, Display, TEXT("CaptureDev: 0x%08" UPTRINT_x_FMT), CV->VoiceCaptureDev)
844     Вызывает UE_LOG(LogVoiceCapture, Display, TEXT("CaptureBuffer: 0x%08" UPTRINT_x_FMT), CV->VoiceCaptureBuffer8)
846     Вызывает UE_LOGF(LogVoiceCapture, Display, "Capture Format")
847     Вызывает UE_LOGF(LogVoiceCapture, Display, "- Tag: %d", CV->WavFormat.wFormatTag)
848     Вызывает UE_LOGF(LogVoiceCapture, Display, "- Channels: %d", CV->WavFormat.nChannels)
849     Вызывает UE_LOGF(LogVoiceCapture, Display, "- BitsPerSample: %d", CV->WavFormat.wBitsPerSample)
850     Вызывает UE_LOGF(LogVoiceCapture, Display, "- SamplesPerSec: %d", CV->WavFormat.nSamplesPerSec)
851     Вызывает UE_LOGF(LogVoiceCapture, Display, "- BlockAlign: %d", CV->WavFormat.nBlockAlign)
852     Вызывает UE_LOGF(LogVoiceCapture, Display, "- AvgBytesPerSec: %d", CV->WavFormat.nAvgBytesPerSec)
854     Вызывает UE_LOGF(LogVoiceCapture, Display, "Capture Buffer")
855     Вызывает UE_LOGF(LogVoiceCapture, Display, "- Flags: 0x%08x", CV->VoiceCaptureBufferDesc.dwFlags)
856     Вызывает UE_LOGF(LogVoiceCapture, Display, "- BufferBytes: %d", CV->VoiceCaptureBufferDesc.dwBufferBytes)
857     Вызывает UE_LOG(LogVoiceCapture, Display, TEXT("- Format: 0x%08" UPTRINT_x_FMT), CV->VoiceCaptureBufferDesc.lpwfxFormat)
859     Вызывает UE_LOGF(LogVoiceCapture, Display, "Device Caps")
860     Вызывает UE_LOGF(LogVoiceCapture, Display, "- Size: %d", CV->VoiceCaptureDevCaps.dwSize)
861     Вызывает UE_LOGF(LogVoiceCapture, Display, "- Flags: 0x%08x", CV->VoiceCaptureDevCaps.dwFlags)
862     Вызывает UE_LOGF(LogVoiceCapture, Display, "- Formats: %d", CV->VoiceCaptureDevCaps.dwFormats)
863     Вызывает UE_LOGF(LogVoiceCapture, Display, "- Channels: %d", CV->VoiceCaptureDevCaps.dwChannels)
865     Вызывает UE_LOGF(LogVoiceCapture, Display, "D3D8 Caps")
866     Вызывает UE_LOGF(LogVoiceCapture, Display, "- Size: %d", CV->VoiceCaptureBufferCaps8.dwSize)
867     Вызывает UE_LOGF(LogVoiceCapture, Display, "- Flags: 0x%08x", CV->VoiceCaptureBufferCaps8.dwFlags)
868     Вызывает UE_LOGF(LogVoiceCapture, Display, "- BufferBytes: %d", CV->VoiceCaptureBufferCaps8.dwBufferBytes)
870   Иначе
872     Вызывает UE_LOGF(LogVoiceCapture, Display, "No capture device to dump state")
```

<a id="sym-1505385"></a>

## FVoiceCaptureDeviceWindows::Init

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 35 · prototype

```
bool FVoiceCaptureDeviceWindows::Init()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505425)

Комментарий исходника

```
Initialize DirectSound and the voice capture device
```

<a id="sym-1505386"></a>

## FVoiceCaptureDeviceWindows::Shutdown

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 37 · prototype

```
void FVoiceCaptureDeviceWindows::Shutdown()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505426)

Комментарий исходника

```
Shutdown DirectSound and the voice capture device
```

<a id="sym-1505387"></a>

## FVoiceCaptureDeviceWindows::Destroy

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 50 · prototype

```
void FVoiceCaptureDeviceWindows::Destroy()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505417)

Комментарий исходника

```
Destroy the device singleton
```

<a id="sym-1505388"></a>

## FVoiceCaptureDeviceWindows::FreeVoiceCaptureObject

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 56 · prototype

```
void FVoiceCaptureDeviceWindows::FreeVoiceCaptureObject(IVoiceCapture * VoiceCaptureObj)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505428)

Комментарий исходника

```
Free a voice capture object created by CreateVoiceCaptureObject()

@param VoiceCaptureObj voice capture object to free
```

<a id="sym-1505389"></a>

## FVoiceCaptureDeviceWindows::FVoiceCaptureDeviceWindows

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 82 · prototype

```
FVoiceCaptureDeviceWindows::FVoiceCaptureDeviceWindows()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505414)

Комментарий исходника

```
Constructors
```

<a id="sym-1505390"></a>

## FVoiceCaptureDeviceWindows::~FVoiceCaptureDeviceWindows

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 83 · prototype

```
FVoiceCaptureDeviceWindows::~FVoiceCaptureDeviceWindows()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505415)

<a id="sym-1505391"></a>

## FVoiceCaptureDeviceWindows::CreateVoiceCaptureObject

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 94 · prototype

```
FVoiceCaptureWindows * FVoiceCaptureDeviceWindows::CreateVoiceCaptureObject(const FString & DeviceName,int32 SampleRate,int32 NumChannels)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505427)

Комментарий исходника

```
Create a single voice capture buffer

@param DeviceName name of device to capture with, empty for default device
@param SampleRate valid sample rate to capture audio data (8khz - 48khz)
@param NumChannel number of audio channels (1 - mono, 2 - stereo)

@return class capable of recording voice on a given device
```

<a id="sym-1505392"></a>

## FVoiceCaptureDeviceWindows::Get

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 101 · prototype

```
FVoiceCaptureDeviceWindows * FVoiceCaptureDeviceWindows::Get()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505418)

Комментарий исходника

```
Singleton accessor

@return access to the voice capture device
```

<a id="sym-1505393"></a>

## FVoiceCaptureWindows::FVoiceCaptureWindows

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 111 · prototype

```
FVoiceCaptureWindows::FVoiceCaptureWindows()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505366)

<a id="sym-1505394"></a>

## FVoiceCaptureWindows::~FVoiceCaptureWindows

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 112 · prototype

```
FVoiceCaptureWindows::~FVoiceCaptureWindows()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505367)

<a id="sym-1505395"></a>

## FVoiceCaptureWindows::Init

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 115 · prototype

```
bool FVoiceCaptureWindows::Init(const FString & DeviceName,int32 SampleRate,int32 NumChannels)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505368)

Комментарий исходника

```
IVoiceCapture
```

<a id="sym-1505396"></a>

## FVoiceCaptureWindows::Shutdown

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 116 · prototype

```
void FVoiceCaptureWindows::Shutdown()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505371)

<a id="sym-1505397"></a>

## FVoiceCaptureWindows::Start

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 117 · prototype

```
bool FVoiceCaptureWindows::Start()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505372)

<a id="sym-1505398"></a>

## FVoiceCaptureWindows::Stop

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 118 · prototype

```
void FVoiceCaptureWindows::Stop()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505373)

<a id="sym-1505399"></a>

## FVoiceCaptureWindows::ChangeDevice

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 119 · prototype

```
bool FVoiceCaptureWindows::ChangeDevice(const FString & DeviceName,int32 SampleRate,int32 NumChannels)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505374)

<a id="sym-1505400"></a>

## FVoiceCaptureWindows::IsCapturing

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 120 · prototype

```
bool FVoiceCaptureWindows::IsCapturing()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505375)

<a id="sym-1505401"></a>

## FVoiceCaptureWindows::GetCaptureState

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 121 · prototype

```
EVoiceCaptureState::Type FVoiceCaptureWindows::GetCaptureState(uint32 & OutAvailableVoiceData) const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505376)

<a id="sym-1505402"></a>

## FVoiceCaptureWindows::GetVoiceData

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 122 · prototype

```
EVoiceCaptureState::Type FVoiceCaptureWindows::GetVoiceData(uint8 * OutVoiceBuffer,uint32 InVoiceBufferSize,uint32 & OutAvailableVoiceData)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505379)

<a id="sym-1505403"></a>

## FVoiceCaptureWindows::GetVoiceData

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 123 · prototype

```
EVoiceCaptureState::Type FVoiceCaptureWindows::GetVoiceData(uint8 * OutVoiceBuffer,uint32 InVoiceBufferSize,uint32 & OutAvailableVoiceData,uint64 & OutSampleCounter)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505378)

<a id="sym-1505404"></a>

## FVoiceCaptureWindows::GetBufferSize

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 124 · prototype

```
int32 FVoiceCaptureWindows::GetBufferSize() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505380)

<a id="sym-1505405"></a>

## FVoiceCaptureWindows::DumpState

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 125 · prototype

```
void FVoiceCaptureWindows::DumpState() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505384)

<a id="sym-1505406"></a>

## FVoiceCaptureWindows::GetCurrentAmplitude

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 126 · prototype

```
float FVoiceCaptureWindows::GetCurrentAmplitude() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505383)

<a id="sym-1505407"></a>

## FVoiceCaptureWindows::Tick

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 129 · prototype

```
bool FVoiceCaptureWindows::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505382)

Комментарий исходника

```
FTSTickerObjectBase
```

<a id="sym-1505408"></a>

## FVoiceCaptureWindows::CreateCaptureBuffer

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 197 · prototype

```
bool FVoiceCaptureWindows::CreateCaptureBuffer(const FString & DeviceName,int32 SampleRate,int32 NumChannels)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505369)

Комментарий исходника

```
Create the D3D8 capture device

@param DeviceName name of device to capture with, empty for default device
@param SampleRate valid sample rate to capture audio data (8khz - 48khz)
@param NumChannel number of audio channels (1 - mono, 2 - stereo)

@return true if successful, false otherwise
```

<a id="sym-1505409"></a>

## FVoiceCaptureWindows::FreeCaptureBuffer

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 200 · prototype

```
void FVoiceCaptureWindows::FreeCaptureBuffer()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505370)

Комментарий исходника

```
Clear the capture buffer and release all resources
```

<a id="sym-1505410"></a>

## FVoiceCaptureWindows::ProcessData

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 206 · prototype

```
void FVoiceCaptureWindows::ProcessData()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505377)

Комментарий исходника

```
Lock the DirectSound audio buffer and copy out the available data based on a notification
and the current audio buffer capture cursor
```

<a id="sym-1505411"></a>

## FVoiceCaptureWindows::CreateNotifications

Source/Runtime/Online/Voice/Private/Windows/VoiceCaptureWindows.h, строка 212 · prototype

```
bool FVoiceCaptureWindows::CreateNotifications(uint32 BufferSize)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505381)

Комментарий исходника

```
Create notifications on the voice capture buffer, evenly distributed

@param BufferSize size of buffer created
```

<a id="sym-1505412"></a>

## PrintMSGUID

Source/Runtime/Online/Voice/Private/Windows/VoiceModuleWindows.cpp, строка 16 · function

```
FString PrintMSGUID(LPGUID Guid)
```

AST · строки 16–28

```
18 Объявляет — FString Result;
19 Если (Guid)
21   Записывает в Result значение FString::Printf(TEXT("{%08lX-%04hX-%04hX-%02hhX%02hhX-%02hhX%02hhX%02hhX%02hhX%02hhX%02hhX}"), Guid->Data1, Guid->Data2, Guid->Data3, Guid->Data4[0], Guid->Data4[1], Guid->Data4[2], Guid->Data4[3], Guid->Data4[4], Guid->Data4[5], Guid->Data4[6], Guid->Data4[7])
27 Возвращает Result
```

<a id="sym-1505413"></a>

## CaptureDeviceCallback

Source/Runtime/Online/Voice/Private/Windows/VoiceModuleWindows.cpp, строка 31 · function

```
BOOL CALLBACK CaptureDeviceCallback(LPGUID lpGuid,LPCSTR lpcstrDescription,LPCSTR lpcstrModule,LPVOID lpContext)
```

AST с фрагментами · строки 31–69

```
39 Объявляет — FVoiceCaptureDeviceWindows* VCPtr = (FVoiceCaptureDeviceWindows*)(lpContext);
40 Вызывает UE_LOG(LogVoiceCapture, Display, TEXT("Device: %hs Desc: %hs GUID: %s Context:0x%08" UPTRINT_x_FMT), lpcstrDescription, lpcstrModule, *PrintMSGUID(lpGuid), lpContext)
42 Если (lpGuid != nullptr)
45   Объявляет — FString DeviceDescription((LPCWSTR)lpcstrDescription);
46   Объявляет — FVoiceCaptureDeviceWindows::FCaptureDeviceInfo DeviceDesc;
47   Записывает в DeviceDesc.DeviceName значение DeviceDescription
48   Записывает в DeviceDesc.DeviceId значение *lpGuid
50   Записывает в DeviceDesc.bIsDefault значение !VCPtr->Devices.Num()
53   Если (DeviceDesc.bIsDefault)
55     Записывает в VCPtr->DefaultVoiceCaptureDevice значение DeviceDesc
57   Вызывает VCPtr->Devices.Emplace(DeviceDescription, DeviceDesc)
60   Если (!VCPtr->HMDAudioInputDevice.IsEmpty() && !VCPtr->HMDAudioInputDevice.Compare((LPCWSTR)lpcstrModule))
62     Вызывает UE_LOGF(LogVoice, Display, "VoiceCapture device overridden by HMD to use '%s' %ls", lpcstrDescription, *PrintMSGUID(lpGuid))
63     Записывает в VCPtr->DefaultVoiceCaptureDevice значение DeviceDesc
64     Вызывает VCPtr->Devices.Add(DeviceDescription, VCPtr->DefaultVoiceCaptureDevice)
68 Возвращает true
```

<a id="sym-1505414"></a>

## FVoiceCaptureDeviceWindows::FVoiceCaptureDeviceWindows

Source/Runtime/Online/Voice/Private/Windows/VoiceModuleWindows.cpp, строка 71 · function

```
FVoiceCaptureDeviceWindows::FVoiceCaptureDeviceWindows()
```

AST · строки 71–75

```
71 Инициализирует — : bInitialized(false), DirectSound(nullptr)
74 Пустое тело функции.
```

<a id="sym-1505415"></a>

## FVoiceCaptureDeviceWindows::~FVoiceCaptureDeviceWindows

Source/Runtime/Online/Voice/Private/Windows/VoiceModuleWindows.cpp, строка 77 · function

```
FVoiceCaptureDeviceWindows::~FVoiceCaptureDeviceWindows()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает Shutdown()
```

<a id="sym-1505416"></a>

## FVoiceCaptureDeviceWindows::Create

Source/Runtime/Online/Voice/Private/Windows/VoiceModuleWindows.cpp, строка 82 · function

```
FVoiceCaptureDeviceWindows * FVoiceCaptureDeviceWindows::Create()
```

AST · строки 82–94

```
84 Если (Singleton == nullptr)
86   Записывает в Singleton значение new FVoiceCaptureDeviceWindows()
87   Если (!Singleton->Init())
89     Вызывает Singleton->Destroy()
93 Возвращает Singleton
```

<a id="sym-1505417"></a>

## FVoiceCaptureDeviceWindows::Destroy

Source/Runtime/Online/Voice/Private/Windows/VoiceModuleWindows.cpp, строка 96 · function

```
void FVoiceCaptureDeviceWindows::Destroy()
```

AST · строки 96–104

```
98 Если (Singleton)
101   Операция — delete Singleton
102   Записывает в Singleton значение nullptr
```

<a id="sym-1505418"></a>

## FVoiceCaptureDeviceWindows::Get

Source/Runtime/Online/Voice/Private/Windows/VoiceModuleWindows.cpp, строка 106 · function

```
FVoiceCaptureDeviceWindows * FVoiceCaptureDeviceWindows::Get()
```

AST · строки 106–109

```
108 Возвращает Singleton
```

<a id="sym-1505419"></a>

## FAudioDuckingWindows::FAudioDuckingWindows

Source/Runtime/Online/Voice/Private/Windows/VoiceModuleWindows.cpp, строка 115 · function

```
FAudioDuckingWindows::FAudioDuckingWindows()
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-1505420"></a>

## FAudioDuckingWindows::FAudioDuckingWindows

Source/Runtime/Online/Voice/Private/Windows/VoiceModuleWindows.cpp, строка 116 · function

```
FAudioDuckingWindows::FAudioDuckingWindows(const FAudioDuckingWindows & Copy)
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-1505421"></a>

## FAudioDuckingWindows::~FAudioDuckingWindows

Source/Runtime/Online/Voice/Private/Windows/VoiceModuleWindows.cpp, строка 117 · function

```
FAudioDuckingWindows::~FAudioDuckingWindows()
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-1505422"></a>

## FAudioDuckingWindows::operator =

Source/Runtime/Online/Voice/Private/Windows/VoiceModuleWindows.cpp, строка 118 · function

```
void FAudioDuckingWindows::operator =(const FAudioDuckingWindows &)
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-1505423"></a>

## FAudioDuckingWindows::EnableDuckingOptOut

Source/Runtime/Online/Voice/Private/Windows/VoiceModuleWindows.cpp, строка 122 · function

```
HRESULT FAudioDuckingWindows::EnableDuckingOptOut(IMMDevice * pEndpoint,bool bDuckingOptOutChecked)
```

AST · строки 122–169

```
124 Объявляет — HRESULT hr = S_OK;
127 Объявляет — IAudioSessionManager2* pSessionManager2 = nullptr;
128 Если (SUCCEEDED(hr))
130   Записывает в hr значение pEndpoint->Activate(__uuidof(IAudioSessionManager2), CLSCTX_INPROC_SERVER, nullptr, reinterpret_cast<void **>(&pSessionManager2))
136 Объявляет — IAudioSessionControl* pSessionControl = nullptr;
137 Если (SUCCEEDED(hr))
139   Записывает в hr значение pSessionManager2->GetAudioSessionControl(nullptr, 0, &pSessionControl)
141   Вызывает pSessionManager2->Release()
142   Записывает в pSessionManager2 значение nullptr
145 Объявляет — IAudioSessionControl2* pSessionControl2 = nullptr;
146 Если (SUCCEEDED(hr))
148   Записывает в hr значение pSessionControl->QueryInterface( __uuidof(IAudioSessionControl2), (void**)&pSessionControl2)
152   Вызывает pSessionControl->Release()
153   Записывает в pSessionControl значение nullptr
157 Если (SUCCEEDED(hr))
159   Записывает в hr значение pSessionControl2->SetDuckingPreference((::BOOL)bDuckingOptOutChecked)
160   Если (FAILED(hr))
162     Вызывает UE_LOGF(LogVoiceCapture, Display, "Failed to duck audio endpoint. Error: 0x%08x", hr)
165   Вызывает pSessionControl2->Release()
166   Записывает в pSessionControl2 значение nullptr
168 Возвращает hr
```

<a id="sym-1505424"></a>

## FAudioDuckingWindows::UpdateAudioDucking

Source/Runtime/Online/Voice/Private/Windows/VoiceModuleWindows.cpp, строка 171 · function

```
bool FAudioDuckingWindows::UpdateAudioDucking(bool bDuckingOptOutChecked)
```

AST · строки 171–269

```
173 Объявляет — HRESULT hr = S_OK;
176 Объявляет — IMMDeviceEnumerator* pDeviceEnumerator = nullptr;
177 Записывает в hr значение CoCreateInstance(__uuidof(MMDeviceEnumerator), nullptr, CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&pDeviceEnumerator))
182 Если (SUCCEEDED(hr))
185   Объявляет — IMMDevice* pEndpoint = nullptr;
186   Записывает в hr значение pDeviceEnumerator->GetDefaultAudioEndpoint(eRender, eConsole, &pEndpoint)
187   Если (SUCCEEDED(hr))
189     Объявляет — LPWSTR Desc;
190     Вызывает pEndpoint->GetId(&Desc)
191     Вызывает UE_LOGF(LogVoiceCapture, Display, "%ls ducking on audio device. Desc: %ls", bDuckingOptOutChecked ? TEXT("Disabling") : TEXT("Enabling"), Desc)
192     Вызывает CoTaskMemFree(Desc)
194     Вызывает FAudioDuckingWindows::EnableDuckingOptOut(pEndpoint, bDuckingOptOutChecked)
195     Вызывает pEndpoint->Release()
196     Записывает в pEndpoint значение nullptr
200   Ветка препроцессора — #if (0) // reference for enumerating all endpoints in case its necessary
202     Объявляет — IMMDeviceCollection* pDeviceCollection = nullptr;
203     Объявляет — IMMDevice* pCollEndpoint = nullptr;
204     Записывает в hr значение pDeviceEnumerator->EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE, &pDeviceCollection)
205     Если (SUCCEEDED(hr))
207       Объявляет — IPropertyStore *pProps = nullptr;
209       Объявляет — ::UINT DeviceCount = 0;
210       Вызывает pDeviceCollection->GetCount(&DeviceCount)
211       Цикл — for (::UINT i = 0; i < DeviceCount; ++i)
213         Записывает в hr значение pDeviceCollection->Item(i, &pCollEndpoint)
214         Если (SUCCEEDED(hr) && pCollEndpoint)
216           Объявляет — LPWSTR Desc;
217           Вызывает pCollEndpoint->GetId(&Desc)
219           Записывает в hr значение pCollEndpoint->OpenPropertyStore(STGM_READ, &pProps)
220           Если (SUCCEEDED(hr))
222             Объявляет — PROPVARIANT varName;
224             Вызывает PropVariantInit(&varName)
227             Записывает в hr значение pProps->GetValue( PKEY_Device_FriendlyName, &varName)
229             Если (SUCCEEDED(hr))
232               Вызывает UE_LOGF(LogVoiceCapture, Display, "%ls ducking on audio device [%d]: \"%ls\" (%ls)", bDuckingOptOutChecked ? TEXT("Disabling") : TEXT("Enabling"), i, varName.pwszVal, Desc)
236               Вызывает CoTaskMemFree(Desc)
238               Записывает в Desc значение nullptr
239               Вызывает PropVariantClear(&varName)
241               Вызывает pProps->Release()
242               Записывает в pProps значение nullptr
246           Вызывает FAudioDuckingWindows::EnableDuckingOptOut(pCollEndpoint, bDuckingOptOutChecked)
248           Вызывает pCollEndpoint->Release()
249           Записывает в pCollEndpoint значение nullptr
253       Вызывает pDeviceCollection->Release()
254       Записывает в pDeviceCollection значение nullptr
259   Вызывает pDeviceEnumerator->Release()
260   Записывает в pDeviceEnumerator значение nullptr
263 Если (FAILED(hr))
265   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Failed to duck audio endpoint. Error: 0x%08x", hr)
268 Возвращает SUCCEEDED(hr)
```

<a id="sym-1505425"></a>

## FVoiceCaptureDeviceWindows::Init

Source/Runtime/Online/Voice/Private/Windows/VoiceModuleWindows.cpp, строка 272 · function

```
bool FVoiceCaptureDeviceWindows::Init()
```

AST · строки 272–307

```
274 Объявляет — HRESULT hr = DirectSoundCreate8(nullptr, &DirectSound, nullptr);
275 Если (FAILED(hr))
277   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Failed to init DirectSound %d", hr)
278   Возвращает false
281 Если (IHeadMountedDisplayModule::IsAvailable())
283   Записывает в HMDAudioInputDevice значение IHeadMountedDisplayModule::Get().GetAudioInputDevice()
286 Вызывает Devices.Reset()
288 Записывает в hr значение DirectSoundCaptureEnumerate((LPDSENUMCALLBACK)CaptureDeviceCallback, this)
289 Если (FAILED(hr))
291   Вызывает UE_LOGF(LogVoiceCapture, Warning, "Failed to enumerate capture devices %d", hr)
292   Возвращает false
295 Объявляет — bool bDuckingOptOut = false;
296 Если (GConfig)
298   Если (!GConfig->GetBool(TEXT("Voice"), TEXT("bDuckingOptOut"), bDuckingOptOut, GEngineIni))
300     Записывает в bDuckingOptOut значение false
303 Вызывает FAudioDuckingWindows::UpdateAudioDucking(bDuckingOptOut)
305 Записывает в bInitialized значение true
306 Возвращает true
```

<a id="sym-1505426"></a>

## FVoiceCaptureDeviceWindows::Shutdown

Source/Runtime/Online/Voice/Private/Windows/VoiceModuleWindows.cpp, строка 309 · function

```
void FVoiceCaptureDeviceWindows::Shutdown()
```

AST · строки 309–328

```
312 Цикл — for (int32 CaptureIdx = 0; CaptureIdx < ActiveVoiceCaptures.Num(); CaptureIdx++)
314   Объявляет — IVoiceCapture* VoiceCapture = ActiveVoiceCaptures[CaptureIdx];
315   Вызывает VoiceCapture->Shutdown()
318 Вызывает ActiveVoiceCaptures.Empty()
321 Если (DirectSound)
323   Вызывает DirectSound->Release()
324   Записывает в DirectSound значение nullptr
327 Записывает в bInitialized значение false
```

<a id="sym-1505427"></a>

## FVoiceCaptureDeviceWindows::CreateVoiceCaptureObject

Source/Runtime/Online/Voice/Private/Windows/VoiceModuleWindows.cpp, строка 330 · function

```
FVoiceCaptureWindows * FVoiceCaptureDeviceWindows::CreateVoiceCaptureObject(const FString & DeviceName,int32 SampleRate,int32 NumChannels)
```

AST · строки 330–348

```
332 Объявляет — FVoiceCaptureWindows* NewVoiceCapture = nullptr;
334 Если (bInitialized)
336   Записывает в NewVoiceCapture значение new FVoiceCaptureWindows()
337   Если (NewVoiceCapture->Init(DeviceName, SampleRate, NumChannels))
339     Вызывает ActiveVoiceCaptures.Add(NewVoiceCapture)
341   Иначе
343     Записывает в NewVoiceCapture значение nullptr
347 Возвращает NewVoiceCapture
```

<a id="sym-1505428"></a>

## FVoiceCaptureDeviceWindows::FreeVoiceCaptureObject

Source/Runtime/Online/Voice/Private/Windows/VoiceModuleWindows.cpp, строка 350 · function

```
void FVoiceCaptureDeviceWindows::FreeVoiceCaptureObject(IVoiceCapture * VoiceCaptureObj)
```

AST · строки 350–364

```
352 Если (VoiceCaptureObj != nullptr)
354   Объявляет — int32 RemoveIdx = ActiveVoiceCaptures.Find(VoiceCaptureObj);
355   Если (RemoveIdx != INDEX_NONE)
357     Вызывает ActiveVoiceCaptures.RemoveAtSwap(RemoveIdx)
359   Иначе
361     Вызывает UE_LOGF(LogVoiceCapture, Warning, "Trying to free unknown voice object")
```

<a id="sym-1505429"></a>

## InitVoiceCapture

Source/Runtime/Online/Voice/Private/Windows/VoiceModuleWindows.cpp, строка 366 · function

```
bool InitVoiceCapture()
```

AST · строки 366–369

```
368 Возвращает FVoiceCaptureDeviceWindows::Create() != nullptr
```

<a id="sym-1505430"></a>

## ShutdownVoiceCapture

Source/Runtime/Online/Voice/Private/Windows/VoiceModuleWindows.cpp, строка 371 · function

```
void ShutdownVoiceCapture()
```

Передаёт управление FVoiceCaptureDeviceWindows::Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 371–374

```
373 Вызывает FVoiceCaptureDeviceWindows::Destroy()
```

<a id="sym-1505431"></a>

## CreateVoiceCaptureObject

Source/Runtime/Online/Voice/Private/Windows/VoiceModuleWindows.cpp, строка 376 · function

```
IVoiceCapture * CreateVoiceCaptureObject(const FString & DeviceName,int32 SampleRate,int32 NumChannels)
```

AST · строки 376–380

```
378 Объявляет — FVoiceCaptureDeviceWindows* VoiceCaptureDev = FVoiceCaptureDeviceWindows::Get();
379 Возвращает VoiceCaptureDev ? VoiceCaptureDev->CreateVoiceCaptureObject(DeviceName, SampleRate, NumChannels) : nullptr
```

<a id="sym-1505432"></a>

## EVoiceCaptureState::ToString

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCapture.h, строка 28 · function

```
const TCHAR * EVoiceCaptureState::ToString(EVoiceCaptureState::Type VoiceCaptureState)
```

AST · строки 28–62

```
30 Выбор ветви — switch (VoiceCaptureState)
32   Ветка UnInitialized
34     Возвращает TEXT("Uninitialized")
36   Ветка NotCapturing
38     Возвращает TEXT("Not Capturing")
40   Ветка Ok
42     Возвращает TEXT("Ok")
44   Ветка NoData
46     Возвращает TEXT("No Data")
48   Ветка Stopping
50     Возвращает TEXT("Stopping")
52   Ветка BufferTooSmall
54     Возвращает TEXT("BufferTooSmall")
56   Ветка Error
58     Возвращает TEXT("Error")
61 Возвращает TEXT("")
```

<a id="sym-1505433"></a>

## IVoiceCapture::IVoiceCapture

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCapture.h, строка 73 · function

```
IVoiceCapture::IVoiceCapture()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1505434"></a>

## IVoiceCapture::~IVoiceCapture

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCapture.h, строка 82 · prototype

```
IVoiceCapture::~IVoiceCapture()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1505435"></a>

## IVoiceCapture::Init

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCapture.h, строка 93 · prototype

```
bool IVoiceCapture::Init(const FString & DeviceName,int32 SampleRate,int32 NumChannels)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505436"></a>

## IVoiceCapture::Shutdown

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCapture.h, строка 98 · prototype

```
void IVoiceCapture::Shutdown()
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505437"></a>

## IVoiceCapture::Start

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCapture.h, строка 105 · prototype

```
bool IVoiceCapture::Start()
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505438"></a>

## IVoiceCapture::Stop

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCapture.h, строка 110 · prototype

```
void IVoiceCapture::Stop()
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505439"></a>

## IVoiceCapture::ChangeDevice

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCapture.h, строка 121 · prototype

```
bool IVoiceCapture::ChangeDevice(const FString & DeviceName,int32 SampleRate,int32 NumChannels)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505440"></a>

## IVoiceCapture::IsCapturing

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCapture.h, строка 128 · prototype

```
bool IVoiceCapture::IsCapturing()
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505441"></a>

## IVoiceCapture::GetCaptureState

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCapture.h, строка 137 · prototype

```
EVoiceCaptureState::Type IVoiceCapture::GetCaptureState(uint32 & OutAvailableVoiceData) const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505442"></a>

## IVoiceCapture::GetVoiceData

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCapture.h, строка 149 · function

```
EVoiceCaptureState::Type IVoiceCapture::GetVoiceData(uint8 * OutVoiceBuffer,uint32 InVoiceBufferSize,uint32 & OutAvailableVoiceData)
```

AST · строки 149–149

```
149 Возвращает EVoiceCaptureState::UnInitialized
```

<a id="sym-1505443"></a>

## IVoiceCapture::GetVoiceData

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCapture.h, строка 150 · function

```
EVoiceCaptureState::Type IVoiceCapture::GetVoiceData(uint8 * OutVoiceBuffer,uint32 InVoiceBufferSize,uint32 & OutAvailableVoiceData,uint64 & OutSampleCounter)
```

Возвращает результат GetVoiceData с аргументами OutVoiceBuffer, InVoiceBufferSize, OutAvailableVoiceData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает GetVoiceData(OutVoiceBuffer, InVoiceBufferSize, OutAvailableVoiceData)
```

<a id="sym-1505444"></a>

## IVoiceCapture::GetBufferSize

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCapture.h, строка 155 · prototype

```
int32 IVoiceCapture::GetBufferSize() const
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505445"></a>

## IVoiceCapture::DumpState

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCapture.h, строка 158 · prototype

```
void IVoiceCapture::DumpState() const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505446"></a>

## IVoiceCapture::GetMicrophoneAudio

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCapture.h, строка 163 · function

```
Audio::FPatchOutputStrongPtr IVoiceCapture::GetMicrophoneAudio(int32 MaxExpectedLatencyInSamples,float Gain)
```

Возвращает результат MicrophoneOutput.AddNewPatch с аргументами MaxExpectedLatencyInSamples, Gain. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает MicrophoneOutput.AddNewPatch(MaxExpectedLatencyInSamples, Gain)
```

<a id="sym-1505447"></a>

## IVoiceCapture::GetCurrentAmplitude

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCapture.h, строка 171 · function

```
float IVoiceCapture::GetCurrentAmplitude() const
```

AST · строки 171–174

```
173 Возвращает -1.0f
```

<a id="sym-1505448"></a>

## IVoiceEncoder::IVoiceEncoder

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCodec.h, строка 34 · function

```
IVoiceEncoder::IVoiceEncoder()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1505449"></a>

## IVoiceEncoder::~IVoiceEncoder

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCodec.h, строка 38 · prototype

```
IVoiceEncoder::~IVoiceEncoder()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1505450"></a>

## IVoiceEncoder::Init

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCodec.h, строка 49 · prototype

```
bool IVoiceEncoder::Init(int32 SampleRate,int32 NumChannels,EAudioEncodeHint EncodeHint)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505451"></a>

## IVoiceEncoder::Encode

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCodec.h, строка 61 · prototype

```
int32 IVoiceEncoder::Encode(const uint8 * RawPCMData,uint32 RawDataSize,uint8 * OutCompressedData,uint32 & OutCompressedDataSize)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505452"></a>

## IVoiceEncoder::SetBitrate

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCodec.h, строка 70 · prototype

```
bool IVoiceEncoder::SetBitrate(int32 InBitRate)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505453"></a>

## IVoiceEncoder::SetVBR

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCodec.h, строка 79 · prototype

```
bool IVoiceEncoder::SetVBR(bool bEnableVBR)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505454"></a>

## IVoiceEncoder::SetComplexity

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCodec.h, строка 88 · prototype

```
bool IVoiceEncoder::SetComplexity(int32 InComplexity)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505455"></a>

## IVoiceEncoder::Reset

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCodec.h, строка 93 · prototype

```
void IVoiceEncoder::Reset()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505456"></a>

## IVoiceEncoder::Destroy

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCodec.h, строка 98 · prototype

```
void IVoiceEncoder::Destroy()
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505457"></a>

## IVoiceEncoder::DumpState

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCodec.h, строка 103 · prototype

```
void IVoiceEncoder::DumpState() const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505458"></a>

## IVoiceDecoder::IVoiceDecoder

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCodec.h, строка 114 · function

```
IVoiceDecoder::IVoiceDecoder()
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-1505459"></a>

## IVoiceDecoder::~IVoiceDecoder

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCodec.h, строка 118 · prototype

```
IVoiceDecoder::~IVoiceDecoder()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1505460"></a>

## IVoiceDecoder::Init

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCodec.h, строка 128 · prototype

```
bool IVoiceDecoder::Init(int32 SampleRate,int32 NumChannels)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505461"></a>

## IVoiceDecoder::Decode

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCodec.h, строка 138 · prototype

```
void IVoiceDecoder::Decode(const uint8 * CompressedData,uint32 CompressedDataSize,uint8 * OutRawPCMData,uint32 & OutRawDataSize)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505462"></a>

## IVoiceDecoder::Reset

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCodec.h, строка 143 · prototype

```
void IVoiceDecoder::Reset()
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505463"></a>

## IVoiceDecoder::Destroy

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCodec.h, строка 148 · prototype

```
void IVoiceDecoder::Destroy()
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505464"></a>

## IVoiceDecoder::DumpState

Source/Runtime/Online/Voice/Public/Interfaces/VoiceCodec.h, строка 153 · prototype

```
void IVoiceDecoder::DumpState() const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505465"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/Voice/Public/VoiceModule.h, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVoice,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Logging related to general voice chat flow (muting/registration/etc)
```

<a id="sym-1505466"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/Voice/Public/VoiceModule.h, строка 24 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVoiceEncode,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Logging related to encoding of local voice packets
```

<a id="sym-1505467"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/Voice/Public/VoiceModule.h, строка 26 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVoiceDecode,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Logging related to decoding of remote voice packets
```

<a id="sym-1505468"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/Voice/Public/VoiceModule.h, строка 29 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVoiceCapture,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Internal voice capture logging
```

<a id="sym-1505469"></a>

## FVoiceModule::Get

Source/Runtime/Online/Voice/Public/VoiceModule.h, строка 46 · function

```
FVoiceModule & FVoiceModule::Get()
```

Границы Ctags · строки 46–49

```
48 Возвращает FModuleManager::LoadModuleChecked<FVoiceModule>("Voice")
```

<a id="sym-1505470"></a>

## FVoiceModule::IsAvailable

Source/Runtime/Online/Voice/Public/VoiceModule.h, строка 56 · function

```
bool FVoiceModule::IsAvailable()
```

AST · строки 56–59

```
58 Возвращает FModuleManager::Get().IsModuleLoaded("Voice")
```

<a id="sym-1505471"></a>

## FVoiceModule::CreateVoiceCapture

Source/Runtime/Online/Voice/Public/VoiceModule.h, строка 70 · prototype

```
TSharedPtr<IVoiceCapture> FVoiceModule::CreateVoiceCapture(const FString & DeviceName,int32 SampleRate=UVOIPStatics::GetVoiceSampleRate (),int32 NumChannels=UVOIPStatics::GetVoiceNumChannels ())
```

[Разбор связанной реализации](symbols-1506.md#sym-1505358)

Комментарий исходника

```
Instantiates a new voice capture object

@param DeviceName name of device to capture audio data with, empty for default device
@param SampleRate sampling rate of voice capture
@param NumChannels number of channels to capture

@return new voice capture object, possibly NULL
```

<a id="sym-1505472"></a>

## FVoiceModule::CreateVoiceEncoder

Source/Runtime/Online/Voice/Public/VoiceModule.h, строка 81 · prototype

```
TSharedPtr<IVoiceEncoder> FVoiceModule::CreateVoiceEncoder(int32 SampleRate=UVOIPStatics::GetVoiceSampleRate (),int32 NumChannels=UVOIPStatics::GetVoiceNumChannels (),EAudioEncodeHint EncodeHint=UVOIPStatics::GetAudioEncodingHint ())
```

[Разбор связанной реализации](symbols-1506.md#sym-1505359)

Комментарий исходника

```
Instantiates a new voice encoder object

@param SampleRate sampling rate of voice capture
@param NumChannels number of channels to capture
@param EncodeHint hint to describe type of audio quality desired

@return new voice encoder object, possibly NULL
```

<a id="sym-1505473"></a>

## FVoiceModule::CreateVoiceDecoder

Source/Runtime/Online/Voice/Public/VoiceModule.h, строка 91 · prototype

```
TSharedPtr<IVoiceDecoder> FVoiceModule::CreateVoiceDecoder(int32 SampleRate=UVOIPStatics::GetVoiceSampleRate (),int32 NumChannels=UVOIPStatics::GetVoiceNumChannels ())
```

[Разбор связанной реализации](symbols-1506.md#sym-1505361)

Комментарий исходника

```
Instantiates a new voice decoder object

@param SampleRate sampling rate of voice capture
@param NumChannels number of channels to capture

@return new voice decoder object, possibly NULL
```

<a id="sym-1505474"></a>

## FVoiceModule::DoesPlatformSupportVoiceCapture

Source/Runtime/Online/Voice/Public/VoiceModule.h, строка 98 · prototype

```
bool FVoiceModule::DoesPlatformSupportVoiceCapture()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505363)

Комментарий исходника

```
Checks to see if the current platform supports voice capture.

@return True if the current platform support voice capture
```

<a id="sym-1505475"></a>

## FVoiceModule::IsVoiceEnabled

Source/Runtime/Online/Voice/Public/VoiceModule.h, строка 103 · function

```
bool FVoiceModule::IsVoiceEnabled() const
```

AST · строки 103–106

```
105 Возвращает bEnabled
```

<a id="sym-1505476"></a>

## FVoiceModule::CreateVoiceEncoderObject

Source/Runtime/Online/Voice/Public/VoiceModule.h, строка 110 · prototype

```
IVoiceEncoder * FVoiceModule::CreateVoiceEncoderObject(int32 SampleRate,int32 NumChannels,EAudioEncodeHint EncodeHint)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505360)

<a id="sym-1505477"></a>

## FVoiceModule::CreateVoiceDecoderObject

Source/Runtime/Online/Voice/Public/VoiceModule.h, строка 111 · prototype

```
IVoiceDecoder * FVoiceModule::CreateVoiceDecoderObject(int32 SampleRate,int32 NumChannels)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505362)

<a id="sym-1505478"></a>

## FVoiceModule::StartupModule

Source/Runtime/Online/Voice/Public/VoiceModule.h, строка 119 · prototype

```
void FVoiceModule::StartupModule()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505356)

Комментарий исходника

```
Called when voice module is loaded
Initialize platform specific parts of voice handling
```

<a id="sym-1505479"></a>

## FVoiceModule::ShutdownModule

Source/Runtime/Online/Voice/Public/VoiceModule.h, строка 125 · prototype

```
void FVoiceModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505357)

Комментарий исходника

```
Called when voice module is unloaded
Shutdown platform specific parts of voice handling
```

<a id="sym-1505480"></a>

## FLwsWebSocketClientConnection::FLwsWebSocketClientConnection

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketClientConnection.cpp, строка 10 · function

```
FLwsWebSocketClientConnection::FLwsWebSocketClientConnection(lws * InWsi,const FString & InPath,FLwsWebSocketServer * InServer)
```

AST · строки 10–15

```
11 Инициализирует — : Wsi(InWsi) , Server(InServer) , Path(InPath)
14 Пустое тело функции.
```

<a id="sym-1505481"></a>

## FLwsWebSocketClientConnection::SendText

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketClientConnection.cpp, строка 17 · function

```
void FLwsWebSocketClientConnection::SendText(const FString & Message)
```

AST · строки 17–34

```
19 Объявляет — FScopeLock Lock(&WsiLock);
20 Если (!Wsi)
22   Завершает вызов без значения
26 Объявляет — FTCHARToUTF8 Utf8(*Message);
27 Объявляет — const int32 PayloadLen = Utf8.Length();
28 Объявляет — TArray<uint8> Frame;
29 Вызывает Frame.AddZeroed(LWS_PRE)
30 Вызывает Frame.Append(reinterpret_cast<const uint8*>(Utf8.Get()), PayloadLen)
32 Вызывает SendQueue.Enqueue(MoveTemp(Frame))
33 Вызывает lws_callback_on_writable(Wsi)
```

<a id="sym-1505482"></a>

## FLwsWebSocketClientConnection::Close

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketClientConnection.cpp, строка 36 · function

```
void FLwsWebSocketClientConnection::Close(int32 Code,const FString & Reason)
```

AST · строки 36–52

```
38 Объявляет — FScopeLock Lock(&WsiLock);
39 Если (!Wsi)
41   Завершает вызов без значения
45 Вызывает UE_LOGF(LogWebSocketServer, Display, "WS Close(): storing close request code=%d, calling lws_callback_on_writable", Code)
46 Записывает в CloseReason значение Reason
47 Вызывает CloseCode.Store(Code, EMemoryOrder::Relaxed)
48 Вызывает bCloseRequested.Store(true, EMemoryOrder::SequentiallyConsistent)
51 Вызывает lws_callback_on_writable(Wsi)
```

<a id="sym-1505483"></a>

## FLwsWebSocketClientConnection::LwsThreadFlushAndCheckClose

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketClientConnection.cpp, строка 54 · function

```
bool FLwsWebSocketClientConnection::LwsThreadFlushAndCheckClose()
```

AST · строки 54–81

```
57 Объявляет — TArray<uint8> Frame;
58 Цикл с условием — while (SendQueue.Dequeue(Frame))
60   Объявляет — const int32 PayloadLen = Frame.Num() - LWS_PRE;
61   Если (PayloadLen > 0)
63     Вызывает UE_LOGF(LogWebSocketServer, Display, "WS lws_write: %d bytes", PayloadLen)
64     Объявляет — int32 Written = lws_write(Wsi, Frame.GetData() + LWS_PRE, static_cast<size_t>(PayloadLen), LWS_WRITE_TEXT);
65     Вызывает UE_LOGF(LogWebSocketServer, Display, "WS lws_write returned: %d", Written)
70 Если (bCloseRequested.Load(EMemoryOrder::SequentiallyConsistent))
72   Вызывает UE_LOGF(LogWebSocketServer, Display, "WS lws_close_reason: code=%d reason='%ls'", CloseCode.Load(EMemoryOrder::Relaxed), *CloseReason)
73   Объявляет — FTCHARToUTF8 ReasonUtf8(*CloseReason);
74   Вызывает lws_close_reason(Wsi, static_cast<lws_close_status>(CloseCode.Load(EMemoryOrder::Relaxed)), reinterpret_cast<unsigned char*>(const_cast<ANSICHAR*>(ReasonUtf8.Get())), static_cast<size_t>(ReasonUtf8.Length()))
78   Возвращает true
80 Возвращает false
```

<a id="sym-1505484"></a>

## FLwsWebSocketClientConnection::LwsThreadOnClosed

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketClientConnection.cpp, строка 83 · function

```
void FLwsWebSocketClientConnection::LwsThreadOnClosed()
```

AST · строки 83–87

```
85 Объявляет — FScopeLock Lock(&WsiLock);
86 Записывает в Wsi значение nullptr
```

<a id="sym-1505485"></a>

## FLwsWebSocketClientConnection::FLwsWebSocketClientConnection

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketClientConnection.h, строка 34 · prototype

```
FLwsWebSocketClientConnection::FLwsWebSocketClientConnection(lws * InWsi,const FString & InPath,FLwsWebSocketServer * InServer)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505480)

<a id="sym-1505486"></a>

## FLwsWebSocketClientConnection::SendText

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketClientConnection.h, строка 37 · prototype

```
void FLwsWebSocketClientConnection::SendText(const FString & Message)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505481)

Комментарий исходника

```
IWebSocketClientConnection
```

<a id="sym-1505487"></a>

## FLwsWebSocketClientConnection::Close

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketClientConnection.h, строка 38 · prototype

```
void FLwsWebSocketClientConnection::Close(int32 Code=1000,const FString & Reason=FString ())
```

[Разбор связанной реализации](symbols-1506.md#sym-1505482)

<a id="sym-1505488"></a>

## FLwsWebSocketClientConnection::GetPath

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketClientConnection.h, строка 39 · function

```
FString FLwsWebSocketClientConnection::GetPath() const
```

AST · строки 39–39

```
39 Возвращает Path
```

<a id="sym-1505489"></a>

## FLwsWebSocketClientConnection::LwsThreadFlushAndCheckClose

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketClientConnection.h, строка 43 · prototype

```
bool FLwsWebSocketClientConnection::LwsThreadFlushAndCheckClose()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505483)

Комментарий исходника

```
Called on the lws thread from SERVER_WRITEABLE: flush send queue and handle pending close.
Returns true if the connection should be closed (caller must return -1 from callback).
```

<a id="sym-1505490"></a>

## FLwsWebSocketClientConnection::LwsThreadOnClosed

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketClientConnection.h, строка 46 · prototype

```
void FLwsWebSocketClientConnection::LwsThreadOnClosed()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505484)

Комментарий исходника

```
Called on the lws thread when LWS_CALLBACK_CLOSED / WSI_DESTROY fires
```

<a id="sym-1505491"></a>

## FLwsWebSocketServer::FLwsWebSocketServer

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.cpp, строка 17 · function

```
FLwsWebSocketServer::FLwsWebSocketServer(uint32 InPort)
```

AST · строки 17–21

```
18 Инициализирует — : Port(InPort)
20 Вызывает FMemory::Memzero(LwsProtocol, sizeof(LwsProtocol))
```

<a id="sym-1505492"></a>

## FLwsWebSocketServer::~FLwsWebSocketServer

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.cpp, строка 23 · function

```
FLwsWebSocketServer::~FLwsWebSocketServer()
```

Передаёт управление StopListening без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает StopListening()
```

<a id="sym-1505493"></a>

## FLwsWebSocketServer::StartListening

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.cpp, строка 28 · function

```
bool FLwsWebSocketServer::StartListening()
```

AST · строки 28–84

```
30 Если (bListening)
32   Возвращает true
39 Объявляет — static const char ProtocolNameEmpty[] = "";
40 Объявляет — static const char ProtocolNameWebSocket[] = "websocket";
41 Записывает в LwsProtocol[0].name значение ProtocolNameEmpty
42 Записывает в LwsProtocol[0].callback значение &FLwsWebSocketServer::StaticLwsCallback
43 Записывает в LwsProtocol[0].per_session_data_size значение sizeof(FLwsWebSocketClientConnection*)
44 Записывает в LwsProtocol[0].rx_buffer_size значение 65536
45 Записывает в LwsProtocol[1].name значение ProtocolNameWebSocket
46 Записывает в LwsProtocol[1].callback значение &FLwsWebSocketServer::StaticLwsCallback
47 Записывает в LwsProtocol[1].per_session_data_size значение sizeof(FLwsWebSocketClientConnection*)
48 Записывает в LwsProtocol[1].rx_buffer_size значение 65536
51 Объявляет — struct lws_context_creation_info Info;
52 Вызывает FMemory::Memzero(&Info, sizeof(Info))
53 Записывает в Info.port значение static_cast<int>(Port)
54 Записывает в Info.protocols значение LwsProtocol
55 Записывает в Info.user значение this
56 Обновляет Info.options операцией |= с LWS_SERVER_OPTION_PEER_CERT_NOT_REQUIRED | LWS_SERVER_OPTION_DISABLE_OS_CA_CERTS | LWS_SERVER_OPTION_DO_SSL_GLOBAL_INIT | LWS_SERVER_OPTION_VALIDATE_UTF8 | LWS_SERVER_OPTION_DISABLE_IPV6
63 Вызывает lws_set_log_level(LLL_ERR | LLL_WARN, nullptr)
65 Записывает в LwsContext значение lws_create_context(&Info)
66 Если (!LwsContext)
68   Вызывает UE_LOGF(LogWebSocketServer, Error, "FLwsWebSocketServer: Failed to create lws context on port %u", Port)
69   Возвращает false
72 Вызывает ExitRequest.Set(0)
73 Записывает в Thread значение FRunnableThread::Create(this, TEXT("WebSocketServerThread"), 128 * 1024, TPri_BelowNormal)
74 Если (!Thread)
76   Вызывает UE_LOGF(LogWebSocketServer, Error, "FLwsWebSocketServer: Failed to create service thread")
77   Вызывает lws_context_destroy(LwsContext)
78   Записывает в LwsContext значение nullptr
79   Возвращает false
82 Записывает в bListening значение true
83 Возвращает true
```

<a id="sym-1505494"></a>

## FLwsWebSocketServer::StopListening

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.cpp, строка 86 · function

```
void FLwsWebSocketServer::StopListening()
```

AST · строки 86–114

```
88 Если (!bListening)
90   Завершает вызов без значения
92 Записывает в bListening значение false
94 Если (Thread)
96   Вызывает ExitRequest.Set(1)
97   Вызывает WakeService()
98   Вызывает Thread->Kill(true)
99   Операция — delete Thread
100   Записывает в Thread значение nullptr
103 Если (LwsContext)
105   Вызывает lws_context_destroy(LwsContext)
106   Записывает в LwsContext значение nullptr
110 Объявляет — FScopeLock Lock(&ActiveConnectionsLock);
111 Вызывает ActiveConnections.Empty()
113 Вызывает Connections.Empty()
```

<a id="sym-1505495"></a>

## FLwsWebSocketServer::Run

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.cpp, строка 116 · function

```
uint32 FLwsWebSocketServer::Run()
```

AST · строки 116–136

```
119 Объявляет — const double TargetFrameTime = 1.0 / 30.0;
121 Цикл с условием — while (!ExitRequest.GetValue())
123   Объявляет — double BeginTime = FPlatformTime::Seconds();
124   Если (LwsContext)
126     Вызывает lws_service(LwsContext, 0)
128   Объявляет — double Elapsed = FPlatformTime::Seconds() - BeginTime;
129   Объявляет — double SleepTime = TargetFrameTime - Elapsed;
130   Если (SleepTime > 0.0)
132     Вызывает FPlatformProcess::SleepNoStats(static_cast<float>(SleepTime))
135 Возвращает 0
```

<a id="sym-1505496"></a>

## FLwsWebSocketServer::Stop

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.cpp, строка 138 · function

```
void FLwsWebSocketServer::Stop()
```

AST · строки 138–142

```
140 Вызывает ExitRequest.Set(1)
141 Вызывает WakeService()
```

<a id="sym-1505497"></a>

## FLwsWebSocketServer::WakeService

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.cpp, строка 144 · function

```
void FLwsWebSocketServer::WakeService()
```

AST · строки 144–150

```
146 Если (LwsContext)
148   Вызывает lws_cancel_service(LwsContext)
```

<a id="sym-1505498"></a>

## FLwsWebSocketServer::LwsThread_OnEstablished

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.cpp, строка 154 · function

```
void FLwsWebSocketServer::LwsThread_OnEstablished(lws * Wsi,const FString & Path)
```

AST · строки 154–173

```
156 Объявляет — TSharedPtr<FLwsWebSocketClientConnection> Conn = MakeShared<FLwsWebSocketClientConnection>(Wsi, Path, this);
159 Объявляет — FLwsWebSocketClientConnection** SessionData = static_cast<FLwsWebSocketClientConnection**>(lws_wsi_user(Wsi));
161 Если (SessionData)
163   Записывает в *SessionData значение Conn.Get()
168 Объявляет — FScopeLock Lock(&ActiveConnectionsLock);
169 Вызывает ActiveConnections.Add(Wsi, Conn)
172 Вызывает ConnectedQueue.Enqueue({ Conn })
```

<a id="sym-1505499"></a>

## FLwsWebSocketServer::LwsThread_OnReceive

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.cpp, строка 175 · function

```
void FLwsWebSocketServer::LwsThread_OnReceive(lws * Wsi,const FString & Message)
```

AST · строки 175–190

```
177 Объявляет — TSharedPtr<FLwsWebSocketClientConnection> Conn;
179 Объявляет — FScopeLock Lock(&ActiveConnectionsLock);
180 Объявляет — TSharedPtr<FLwsWebSocketClientConnection>* Found = ActiveConnections.Find(Wsi);
181 Если (Found)
183   Записывает в Conn значение *Found
186 Если (Conn.IsValid())
188   Вызывает MessageQueue.Enqueue({ Conn, Message })
```

<a id="sym-1505500"></a>

## FLwsWebSocketServer::LwsThread_OnClosed

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.cpp, строка 192 · function

```
void FLwsWebSocketServer::LwsThread_OnClosed(lws * Wsi)
```

AST · строки 192–208

```
194 Объявляет — TSharedPtr<FLwsWebSocketClientConnection> Conn;
196 Объявляет — FScopeLock Lock(&ActiveConnectionsLock);
197 Объявляет — TSharedPtr<FLwsWebSocketClientConnection>* Found = ActiveConnections.Find(Wsi);
198 Если (Found)
200   Записывает в Conn значение *Found
201   Вызывает ActiveConnections.Remove(Wsi)
204 Если (Conn.IsValid())
206   Вызывает DisconnectedQueue.Enqueue({ Conn })
```

<a id="sym-1505501"></a>

## FLwsWebSocketServer::Tick

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.cpp, строка 212 · function

```
void FLwsWebSocketServer::Tick(float DeltaTime)
```

AST · строки 212–254

```
216 Объявляет — FConnectedEvent Event;
217 Цикл с условием — while (ConnectedQueue.Dequeue(Event))
219   Вызывает Connections.Add(Event.Conn)
220   Если (ConnectedHandler)
222     Вызывает ConnectedHandler(Event.Conn.ToSharedRef())
229 Объявляет — FMessageEvent Event;
230 Цикл с условием — while (MessageQueue.Dequeue(Event))
232   Если (Event.Conn.IsValid() && MessageHandler)
234     Вызывает MessageHandler(Event.Conn.ToSharedRef(), Event.Message)
241 Объявляет — FDisconnectedEvent Event;
242 Цикл с условием — while (DisconnectedQueue.Dequeue(Event))
244   Если (Event.Conn.IsValid())
246     Если (DisconnectedHandler)
248       Вызывает DisconnectedHandler(Event.Conn.ToSharedRef())
250     Вызывает Connections.RemoveSwap(Event.Conn)
```

<a id="sym-1505502"></a>

## FLwsWebSocketServer::StaticLwsCallback

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.cpp, строка 258 · function

```
int FLwsWebSocketServer::StaticLwsCallback(lws * Wsi,lws_callback_reasons Reason,void * UserData,void * Data,size_t Length)
```

AST · строки 258–355

```
262 Объявляет — lws_context* Context = lws_get_context(Wsi);
263 Объявляет — FLwsWebSocketServer* Self = static_cast<FLwsWebSocketServer*>(lws_context_user(Context));
264 Если (!Self)
266   Возвращает 0
270 Объявляет — FLwsWebSocketClientConnection* Conn = nullptr;
271 Если (UserData)
273   Записывает в Conn значение *static_cast<FLwsWebSocketClientConnection**>(UserData)
276 Выбор ветви — switch (Reason)
278   Ветка LWS_CALLBACK_HTTP
280     Возвращает 0
282   Ветка LWS_CALLBACK_FILTER_PROTOCOL_CONNECTION
284     Возвращает 0
286   Ветка LWS_CALLBACK_ESTABLISHED
289     Объявляет — char UriBuf[512];
290     Вызывает FMemory::Memzero(UriBuf, sizeof(UriBuf))
291     Вызывает lws_hdr_copy(Wsi, UriBuf, sizeof(UriBuf) - 1, WSI_TOKEN_GET_URI)
292     Объявляет — FString Path = UTF8_TO_TCHAR(UriBuf);
294     Вызывает Self->LwsThread_OnEstablished(Wsi, Path)
295     Выходит из ближайшего цикла или switch — break;
298   Ветка LWS_CALLBACK_RECEIVE
300     Если (Data && Length > 0)
302       Объявляет — FUTF8ToTCHAR Convert(reinterpret_cast<const ANSICHAR*>(Data), static_cast<int32>(Length));
303       Объявляет — FString Message(Convert.Length(), Convert.Get());
304       Вызывает Self->LwsThread_OnReceive(Wsi, Message)
306     Выходит из ближайшего цикла или switch — break;
309   Ветка LWS_CALLBACK_EVENT_WAIT_CANCELLED
313     Объявляет — FScopeLock Lock(&Self->ActiveConnectionsLock);
314     Перебор — for (auto& Pair : Self->ActiveConnections)
316       Вызывает lws_callback_on_writable(Pair.Key)
318     Выходит из ближайшего цикла или switch — break;
321   Ветка LWS_CALLBACK_SERVER_WRITEABLE
323     Если (Conn)
325       Если (Conn->LwsThreadFlushAndCheckClose())
327         Возвращает -1
330     Выходит из ближайшего цикла или switch — break;
333   Ветка LWS_CALLBACK_CLOSED
334   Ветка LWS_CALLBACK_WSI_DESTROY
336     Вызывает UE_LOGF(LogWebSocketServer, Display, "WS CLOSED/WSI_DESTROY: Reason=%d Conn=%p", (int)Reason, Conn)
337     Если (Conn)
339       Вызывает Conn->LwsThreadOnClosed()
340       Вызывает Self->LwsThread_OnClosed(Wsi)
342       Если (UserData)
344         Записывает в *static_cast<FLwsWebSocketClientConnection**>(UserData) значение nullptr
347     Выходит из ближайшего цикла или switch — break;
350   Ветка default
351     Выходит из ближайшего цикла или switch — break;
354 Возвращает 0
```

<a id="sym-1505503"></a>

## FLwsWebSocketServer::FLwsWebSocketServer

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.h, строка 22 · prototype

```
FLwsWebSocketServer::FLwsWebSocketServer(uint32 InPort)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505491)

<a id="sym-1505504"></a>

## FLwsWebSocketServer::~FLwsWebSocketServer

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.h, строка 23 · prototype

```
FLwsWebSocketServer::~FLwsWebSocketServer()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505492)

<a id="sym-1505505"></a>

## FLwsWebSocketServer::StartListening

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.h, строка 26 · prototype

```
bool FLwsWebSocketServer::StartListening()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505493)

Комментарий исходника

```
IWebSocketServer
```

<a id="sym-1505506"></a>

## FLwsWebSocketServer::StopListening

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.h, строка 27 · prototype

```
void FLwsWebSocketServer::StopListening()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505494)

<a id="sym-1505507"></a>

## FLwsWebSocketServer::IsListening

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.h, строка 28 · function

```
bool FLwsWebSocketServer::IsListening() const
```

AST · строки 28–28

```
28 Возвращает bListening
```

<a id="sym-1505508"></a>

## FLwsWebSocketServer::Tick

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.h, строка 29 · prototype

```
void FLwsWebSocketServer::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505501)

<a id="sym-1505509"></a>

## FLwsWebSocketServer::OnConnected

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.h, строка 31 · function

```
void FLwsWebSocketServer::OnConnected(FWsConnectedHandler Handler)
```

AST · строки 31–31

```
31 Записывает в ConnectedHandler значение MoveTemp(Handler)
```

<a id="sym-1505510"></a>

## FLwsWebSocketServer::OnMessage

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.h, строка 32 · function

```
void FLwsWebSocketServer::OnMessage(FWsMessageHandler Handler)
```

AST · строки 32–32

```
32 Записывает в MessageHandler значение MoveTemp(Handler)
```

<a id="sym-1505511"></a>

## FLwsWebSocketServer::OnDisconnected

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.h, строка 33 · function

```
void FLwsWebSocketServer::OnDisconnected(FWsDisconnectedHandler Handler)
```

AST · строки 33–33

```
33 Записывает в DisconnectedHandler значение MoveTemp(Handler)
```

<a id="sym-1505512"></a>

## FLwsWebSocketServer::LwsThread_OnEstablished

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.h, строка 36 · prototype

```
void FLwsWebSocketServer::LwsThread_OnEstablished(lws * Wsi,const FString & Path)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505498)

Комментарий исходника

```
Called from lws thread (via StaticLwsCallback) to enqueue game-thread events
```

<a id="sym-1505513"></a>

## FLwsWebSocketServer::LwsThread_OnReceive

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.h, строка 37 · prototype

```
void FLwsWebSocketServer::LwsThread_OnReceive(lws * Wsi,const FString & Message)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505499)

<a id="sym-1505514"></a>

## FLwsWebSocketServer::LwsThread_OnClosed

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.h, строка 38 · prototype

```
void FLwsWebSocketServer::LwsThread_OnClosed(lws * Wsi)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505500)

<a id="sym-1505515"></a>

## FLwsWebSocketServer::WakeService

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.h, строка 41 · prototype

```
void FLwsWebSocketServer::WakeService()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505497)

Комментарий исходника

```
Wakes the lws service loop (safe to call from any thread)
```

<a id="sym-1505516"></a>

## FLwsWebSocketServer::Init

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.h, строка 45 · function

```
bool FLwsWebSocketServer::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-1505517"></a>

## FLwsWebSocketServer::Run

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.h, строка 46 · prototype

```
uint32 FLwsWebSocketServer::Run()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505495)

<a id="sym-1505518"></a>

## FLwsWebSocketServer::Stop

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.h, строка 47 · prototype

```
void FLwsWebSocketServer::Stop()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505496)

<a id="sym-1505519"></a>

## FLwsWebSocketServer::Exit

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.h, строка 48 · function

```
void FLwsWebSocketServer::Exit()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1505520"></a>

## FLwsWebSocketServer::StaticLwsCallback

Source/Runtime/Online/WebSocketServer/Private/LwsWebSocketServer.h, строка 50 · prototype

```
int FLwsWebSocketServer::StaticLwsCallback(lws * Wsi,lws_callback_reasons Reason,void * UserData,void * Data,size_t Length)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505502)

<a id="sym-1505521"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/WebSocketServer/Private/WebSocketServerModule.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogWebSocketServer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1505522"></a>

## IMPLEMENT_MODULE

Source/Runtime/Online/WebSocketServer/Private/WebSocketServerModule.cpp, строка 12 · prototype

```
IMPLEMENT_MODULE(FWebSocketServerModule,WebSocketServer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1505523"></a>

## FWebSocketServerModule::FWebSocketServerModule

Source/Runtime/Online/WebSocketServer/Private/WebSocketServerModule.cpp, строка 16 · function

```
FWebSocketServerModule::FWebSocketServerModule()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1505524"></a>

## FWebSocketServerModule::~FWebSocketServerModule

Source/Runtime/Online/WebSocketServer/Private/WebSocketServerModule.cpp, строка 20 · function

```
FWebSocketServerModule::~FWebSocketServerModule()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-1505525"></a>

## FWebSocketServerModule::StartupModule

Source/Runtime/Online/WebSocketServer/Private/WebSocketServerModule.cpp, строка 24 · function

```
void FWebSocketServerModule::StartupModule()
```

Выполняет присваивание Singleton из this. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–27

```
26 Записывает в Singleton значение this
```

<a id="sym-1505526"></a>

## FWebSocketServerModule::ShutdownModule

Source/Runtime/Online/WebSocketServer/Private/WebSocketServerModule.cpp, строка 29 · function

```
void FWebSocketServerModule::ShutdownModule()
```

AST · строки 29–34

```
31 Вызывает StopAllServers()
32 Вызывает Servers.Empty()
33 Записывает в Singleton значение nullptr
```

<a id="sym-1505527"></a>

## FWebSocketServerModule::IsAvailable

Source/Runtime/Online/WebSocketServer/Private/WebSocketServerModule.cpp, строка 36 · function

```
bool FWebSocketServerModule::IsAvailable()
```

Результат определяет оператор != для левого операнда Singleton и правого операнда nullptr.

AST · строки 36–39

```
38 Возвращает Singleton != nullptr
```

<a id="sym-1505528"></a>

## FWebSocketServerModule::Get

Source/Runtime/Online/WebSocketServer/Private/WebSocketServerModule.cpp, строка 41 · function

```
FWebSocketServerModule & FWebSocketServerModule::Get()
```

Границы Ctags · строки 41–50

```
43 Если (!Singleton)
45   Вызывает check(IsInGameThread())
46   Вызывает FModuleManager::LoadModuleChecked<FWebSocketServerModule>("WebSocketServer")
48 Вызывает check(Singleton)
49 Возвращает *Singleton
```

<a id="sym-1505529"></a>

## FWebSocketServerModule::GetWebSocketServer

Source/Runtime/Online/WebSocketServer/Private/WebSocketServerModule.cpp, строка 52 · function

```
TSharedPtr<IWebSocketServer> FWebSocketServerModule::GetWebSocketServer(uint32 Port)
```

AST · строки 52–74

```
54 Объявляет — TSharedPtr<IWebSocketServer>* Existing = Servers.Find(Port);
55 Если (Existing)
57   Возвращает *Existing
60 Ветка препроцессора — #if WITH_WEBSOCKETSERVER
61   Объявляет — TSharedPtr<IWebSocketServer> NewServer = MakeShared<FLwsWebSocketServer>(Port);
63   Если (bServersEnabled)
65     Вызывает NewServer->StartListening()
68   Вызывает Servers.Add(Port, NewServer)
69   Возвращает NewServer
70   Ветка препроцессора — #else
71     Вызывает UE_LOGF(LogWebSocketServer, Warning, "WebSocketServer is not supported on this platform.")
72     Возвращает nullptr
```

<a id="sym-1505530"></a>

## FWebSocketServerModule::StartAllServers

Source/Runtime/Online/WebSocketServer/Private/WebSocketServerModule.cpp, строка 76 · function

```
void FWebSocketServerModule::StartAllServers()
```

AST · строки 76–86

```
78 Записывает в bServersEnabled значение true
79 Перебор — for (auto& Pair : Servers)
81   Если (!Pair.Value->IsListening())
83     Вызывает Pair.Value->StartListening()
```

<a id="sym-1505531"></a>

## FWebSocketServerModule::StopAllServers

Source/Runtime/Online/WebSocketServer/Private/WebSocketServerModule.cpp, строка 88 · function

```
void FWebSocketServerModule::StopAllServers()
```

AST · строки 88–98

```
90 Записывает в bServersEnabled значение false
91 Перебор — for (auto& Pair : Servers)
93   Если (Pair.Value->IsListening())
95     Вызывает Pair.Value->StopListening()
```

<a id="sym-1505532"></a>

## FWebSocketServerModule::Tick

Source/Runtime/Online/WebSocketServer/Private/WebSocketServerModule.cpp, строка 100 · function

```
bool FWebSocketServerModule::Tick(float DeltaTime)
```

AST · строки 100–110

```
102 Если (bServersEnabled)
104   Перебор — for (auto& Pair : Servers)
106     Вызывает Pair.Value->Tick(DeltaTime)
109 Возвращает true
```

<a id="sym-1505533"></a>

## IWebSocketClientConnection::~IWebSocketClientConnection

Source/Runtime/Online/WebSocketServer/Public/IWebSocketClientConnection.h, строка 14 · function

```
IWebSocketClientConnection::~IWebSocketClientConnection()
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1505534"></a>

## IWebSocketClientConnection::SendText

Source/Runtime/Online/WebSocketServer/Public/IWebSocketClientConnection.h, строка 17 · prototype

```
void IWebSocketClientConnection::SendText(const FString & Message)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505535"></a>

## IWebSocketClientConnection::Close

Source/Runtime/Online/WebSocketServer/Public/IWebSocketClientConnection.h, строка 20 · prototype

```
void IWebSocketClientConnection::Close(int32 Code=1000,const FString & Reason=FString ())
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505536"></a>

## IWebSocketClientConnection::GetPath

Source/Runtime/Online/WebSocketServer/Public/IWebSocketClientConnection.h, строка 23 · prototype

```
FString IWebSocketClientConnection::GetPath() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505537"></a>

## IWebSocketServer::~IWebSocketServer

Source/Runtime/Online/WebSocketServer/Public/IWebSocketServer.h, строка 21 · function

```
IWebSocketServer::~IWebSocketServer()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1505538"></a>

## IWebSocketServer::StartListening

Source/Runtime/Online/WebSocketServer/Public/IWebSocketServer.h, строка 24 · prototype

```
bool IWebSocketServer::StartListening()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505539"></a>

## IWebSocketServer::StopListening

Source/Runtime/Online/WebSocketServer/Public/IWebSocketServer.h, строка 27 · prototype

```
void IWebSocketServer::StopListening()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505540"></a>

## IWebSocketServer::IsListening

Source/Runtime/Online/WebSocketServer/Public/IWebSocketServer.h, строка 30 · prototype

```
bool IWebSocketServer::IsListening() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505541"></a>

## IWebSocketServer::Tick

Source/Runtime/Online/WebSocketServer/Public/IWebSocketServer.h, строка 33 · prototype

```
void IWebSocketServer::Tick(float DeltaTime)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505542"></a>

## IWebSocketServer::OnConnected

Source/Runtime/Online/WebSocketServer/Public/IWebSocketServer.h, строка 36 · prototype

```
void IWebSocketServer::OnConnected(FWsConnectedHandler Handler)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505543"></a>

## IWebSocketServer::OnMessage

Source/Runtime/Online/WebSocketServer/Public/IWebSocketServer.h, строка 39 · prototype

```
void IWebSocketServer::OnMessage(FWsMessageHandler Handler)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505544"></a>

## IWebSocketServer::OnDisconnected

Source/Runtime/Online/WebSocketServer/Public/IWebSocketServer.h, строка 42 · prototype

```
void IWebSocketServer::OnDisconnected(FWsDisconnectedHandler Handler)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505545"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/WebSocketServer/Public/WebSocketServerModule.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWebSocketServer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1505546"></a>

## FWebSocketServerModule::FWebSocketServerModule

Source/Runtime/Online/WebSocketServer/Public/WebSocketServerModule.h, строка 26 · prototype

```
FWebSocketServerModule::FWebSocketServerModule()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505523)

<a id="sym-1505547"></a>

## FWebSocketServerModule::~FWebSocketServerModule

Source/Runtime/Online/WebSocketServer/Public/WebSocketServerModule.h, строка 27 · prototype

```
FWebSocketServerModule::~FWebSocketServerModule()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505524)

<a id="sym-1505548"></a>

## FWebSocketServerModule::IsAvailable

Source/Runtime/Online/WebSocketServer/Public/WebSocketServerModule.h, строка 30 · prototype

```
bool FWebSocketServerModule::IsAvailable()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505527)

Комментарий исходника

```
Returns true if the module is loaded and ready.
```

<a id="sym-1505549"></a>

## FWebSocketServerModule::Get

Source/Runtime/Online/WebSocketServer/Public/WebSocketServerModule.h, строка 33 · prototype

```
FWebSocketServerModule & FWebSocketServerModule::Get()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505528)

Комментарий исходника

```
Singleton access. Loads the module if needed.
```

<a id="sym-1505550"></a>

## FWebSocketServerModule::GetWebSocketServer

Source/Runtime/Online/WebSocketServer/Public/WebSocketServerModule.h, строка 39 · prototype

```
TSharedPtr<IWebSocketServer> FWebSocketServerModule::GetWebSocketServer(uint32 Port)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505529)

Комментарий исходника

```
Returns (or creates) an IWebSocketServer for the given port.
Bind handlers before calling StartAllServers().
```

<a id="sym-1505551"></a>

## FWebSocketServerModule::StartAllServers

Source/Runtime/Online/WebSocketServer/Public/WebSocketServerModule.h, строка 42 · prototype

```
void FWebSocketServerModule::StartAllServers()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505530)

Комментарий исходника

```
Start all servers (idempotent).
```

<a id="sym-1505552"></a>

## FWebSocketServerModule::StopAllServers

Source/Runtime/Online/WebSocketServer/Public/WebSocketServerModule.h, строка 45 · prototype

```
void FWebSocketServerModule::StopAllServers()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505531)

Комментарий исходника

```
Stop all servers.
```

<a id="sym-1505553"></a>

## FWebSocketServerModule::StartupModule

Source/Runtime/Online/WebSocketServer/Public/WebSocketServerModule.h, строка 48 · prototype

```
void FWebSocketServerModule::StartupModule()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505525)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-1505554"></a>

## FWebSocketServerModule::ShutdownModule

Source/Runtime/Online/WebSocketServer/Public/WebSocketServerModule.h, строка 49 · prototype

```
void FWebSocketServerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505526)

<a id="sym-1505555"></a>

## FWebSocketServerModule::Tick

Source/Runtime/Online/WebSocketServer/Public/WebSocketServerModule.h, строка 52 · prototype

```
bool FWebSocketServerModule::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505532)

Комментарий исходника

```
FTSTickerObjectBase — drives game-thread event dispatch
```

<a id="sym-1505556"></a>

## FLwsSendBuffer::FLwsSendBuffer

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.cpp, строка 20 · function

```
FLwsSendBuffer::FLwsSendBuffer(const uint8 * Data,SIZE_T Size,bool bInIsBinary)
```

AST · строки 20–30

```
21 Инициализирует — : bIsBinary(bInIsBinary) , BytesWritten(0) , bHasError(false)
25 Вызывает check((LWS_PRE + Size) < INT32_MAX)
26 Вызывает check(Data)
27 Вызывает Payload.Reserve(LWS_PRE + Size)
28 Вызывает Payload.AddDefaulted(LWS_PRE)
29 Вызывает Payload.Append(Data, Size)
```

<a id="sym-1505557"></a>

## FLwsSendBuffer::GetPayloadSize

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.cpp, строка 32 · function

```
int32 FLwsSendBuffer::GetPayloadSize() const
```

AST · строки 32–35

```
34 Возвращает Payload.Num() - (int32)(LWS_PRE)
```

<a id="sym-1505558"></a>

## FLwsReceiveBufferBinary::FLwsReceiveBufferBinary

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.cpp, строка 38 · function

```
FLwsReceiveBufferBinary::FLwsReceiveBufferBinary(const uint8 * Data,const int32 Size,const int32 InBytesRemaining)
```

AST · строки 38–45

```
39 Инициализирует — : BytesRemaining(InBytesRemaining)
41 Вызывает check(Data)
42 Вызывает check(Size >= 0)
43 Вызывает check(InBytesRemaining >= 0)
44 Вызывает Payload.Append(Data, Size)
```

<a id="sym-1505559"></a>

## FLwsReceiveBufferBinaryFragment::FLwsReceiveBufferBinaryFragment

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.cpp, строка 48 · function

```
FLwsReceiveBufferBinaryFragment::FLwsReceiveBufferBinaryFragment(const uint8 * Data,const int32 Size,const bool bInIsLastFragment)
```

AST · строки 48–54

```
49 Инициализирует — : bIsLastFragment(bInIsLastFragment)
51 Вызывает check(Data)
52 Вызывает check(Size >= 0)
53 Вызывает Payload.Append(Data, Size)
```

<a id="sym-1505560"></a>

## FLwsReceiveBufferText::FLwsReceiveBufferText

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.cpp, строка 57 · function

```
FLwsReceiveBufferText::FLwsReceiveBufferText(FString && InText)
```

AST · строки 57–60

```
58 Инициализирует — : Text(MoveTemp(InText))
59 Пустое тело функции.
```

<a id="sym-1505561"></a>

## FLwsWebSocket::ToString

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.cpp, строка 66 · function

```
const TCHAR * FLwsWebSocket::ToString(const EState InState)
```

AST · строки 66–81

```
68 Операция — #define LWSWEBSOCKET_ESTATE_TOSTRING(InName) case EState::InName: return TEXT(#InName);
69 Выбор ветви — switch (InState)
71   Вызывает LWSWEBSOCKET_ESTATE_TOSTRING(None)
72   Вызывает LWSWEBSOCKET_ESTATE_TOSTRING(StartConnecting)
73   Вызывает LWSWEBSOCKET_ESTATE_TOSTRING(Connecting)
74   Вызывает LWSWEBSOCKET_ESTATE_TOSTRING(Connected)
75   Вызывает LWSWEBSOCKET_ESTATE_TOSTRING(ClosingByRequest)
76   Вызывает LWSWEBSOCKET_ESTATE_TOSTRING(Closed)
77   Вызывает LWSWEBSOCKET_ESTATE_TOSTRING(Error)
79 Операция — #undef LWSWEBSOCKET_ESTATE_TOSTRING
80 Возвращает TEXT("Unknown")
```

<a id="sym-1505562"></a>

## FLwsWebSocket::FLwsWebSocket

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.cpp, строка 83 · function

```
FLwsWebSocket::FLwsWebSocket(FPrivateToken,const FString & InUrl,const TArray<FString> & InProtocols,const FString & InUpgradeHeader,uint64 TextMessageMemoryLimit)
```

AST · строки 83–95

```
84 Инициализирует — : State(EState::None) , LastGameThreadState(EState::None) , bWasSendQueueEmpty(true) , LwsConnection(nullptr) , Url(InUrl) , Protocols(InProtocols) , UpgradeHeader(InUpgradeHeader) , MaxTextMessageBufferSize(TextMessageMemoryLimit) , Identifier(++IncrementingIdentifier)
94 Вызывает UE_LOGF(LogWebSockets, VeryVerbose, "FLwsWebSocket[%d]: Constructed url=%ls protocols=%ls", Identifier, *InUrl, *FString::Join(Protocols, TEXT(",")))
```

<a id="sym-1505563"></a>

## FLwsWebSocket::~FLwsWebSocket

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.cpp, строка 97 · function

```
FLwsWebSocket::~FLwsWebSocket()
```

AST · строки 97–102

```
99 Вызывает UE_LOGF(LogWebSockets, VeryVerbose, "FLwsWebSocket[%d]: Destroyed", Identifier)
100 Вызывает checkf(LwsConnection == nullptr, TEXT("FLwsWebSocket: Must have closed connection before destruction"))
101 Вызывает ClearData()
```

<a id="sym-1505564"></a>

## FLwsWebSocket::Connect

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.cpp, строка 104 · function

```
void FLwsWebSocket::Connect()
```

AST · строки 104–143

```
106 Если (LastGameThreadState != EState::None)
108   Вызывает UE_LOGF(LogWebSockets, Warning, "FLwsWebSocket[%d]::Connect: State is not None (%ls), unable to start connecting!", Identifier, ToString(LastGameThreadState))
109   Завершает вызов без значения
112 Если (!FLwsWebSocketsManager::Get().bDisableDomainAllowlist)
114   Объявляет — UE::Core::FURLRequestFilter DomainFilter(TEXT("Online.HttpManager"), GEngineIni);
115   Если (!DomainFilter.IsRequestAllowed(Url))
117     Записывает в State значение EState::Error
118     Вызывает UE_LOGF(LogWebSockets, Warning, "FLwsWebSocket[%d]::Connect: %ls is not allowlisted. Refusing to connect.", Identifier, *Url)
119     Вызывает OnConnectionError().Broadcast(TEXT("Invalid Domain"))
120     Завершает вызов без значения
123 Иначе
125   Вызывает UE_LOGF(LogWebSockets, Log, "FLwsWebSocket[%d]::Connect: Domain allowlisting has been disabled by config.", Identifier)
129 Записывает в State значение EState::StartConnecting
130 Записывает в LastGameThreadState значение State
132 Записывает в bWantsMessageEvents значение OnMessage().IsBound()
133 Записывает в bWantsRawMessageEvents значение OnRawMessage().IsBound()
134 Записывает в bWantsBinaryMessageEvents значение OnBinaryMessage().IsBound()
136 Вызывает UE_LOGF(LogWebSockets, Verbose, "FLwsWebSocket[%d]::Connect: setting State=%ls url=%ls bWantsMessageEvents=%d bWantsRawMessageEvents=%d", Identifier, ToString(State), *Url, (int32)bWantsMessageEvents, (int32)bWantsRawMessageEvents)
139 Вызывает ClearData()
141 Объявляет — FLwsWebSocketsManager& WebSocketsManager = FLwsWebSocketsManager::Get();
142 Вызывает WebSocketsManager.StartProcessingWebSocket(this)
```

<a id="sym-1505565"></a>

## FLwsWebSocket::Close

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.cpp, строка 145 · function

```
void FLwsWebSocket::Close(int32 Code,const FString & Reason)
```

AST · строки 145–168

```
147 Если (CloseRequest.Code != 0)
149   Вызывает UE_LOGF(LogWebSockets, Warning, "FLwsWebSocket[%d]::Close: Already closing, ignoring subsequent attempt", Identifier)
150   Завершает вызов без значения
154 Объявляет — FTCHARToUTF8 Convert(*Reason);
155 Объявляет — ANSICHAR* ANSIReason = static_cast<ANSICHAR*>(FMemory::Malloc(Convert.Length() + 1));
156 Вызывает FCStringAnsi::Strncpy(ANSIReason, (const ANSICHAR*)Convert.Get(), Convert.Length() + 1)
157 Записывает в ANSIReason[Convert.Length()] значение 0
159 Вызывает UE_LOGF(LogWebSockets, Verbose, "FLwsWebSocket[%d]::Close: Close queued with code=%d reason=%ls", Identifier, Code, *Reason)
162 Объявляет — UE::TScopeLock ScopeLock(StateLock);
163 Записывает в CloseRequest.Code значение Code
164 Записывает в CloseRequest.Reason значение ANSIReason
167 Вызывает FLwsWebSocketsManager::Get().WakeService()
```

<a id="sym-1505566"></a>

## FLwsWebSocket::Send

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.cpp, строка 170 · function

```
void FLwsWebSocket::Send(const void * Data,SIZE_T Size,bool bIsBinary)
```

AST · строки 170–175

```
172 Вызывает SendQueue.Enqueue(new FLwsSendBuffer(static_cast<const uint8*>(Data), Size, bIsBinary))
173 Объявляет — FLwsWebSocketsManager& WebSocketsManager = FLwsWebSocketsManager::Get();
174 Вызывает WebSocketsManager.WakeService()
```

<a id="sym-1505567"></a>

## FLwsWebSocket::Send

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.cpp, строка 177 · function

```
void FLwsWebSocket::Send(const FString & Data)
```

AST · строки 177–182

```
179 Объявляет — FTCHARToUTF8 Converted(*Data);
180 Вызывает Send((uint8*)Converted.Get(), Converted.Length(), false)
181 Вызывает OnMessageSent().Broadcast(Data)
```

<a id="sym-1505568"></a>

## FLwsWebSocket::SetTextMessageMemoryLimit

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.cpp, строка 185 · function

```
void FLwsWebSocket::SetTextMessageMemoryLimit(uint64 TextMessageMemoryLimit)
```

Выполняет присваивание MaxTextMessageBufferSize из TextMessageMemoryLimit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 185–188

```
187 Записывает в MaxTextMessageBufferSize значение TextMessageMemoryLimit
```

<a id="sym-1505569"></a>

## FLwsWebSocket::SendFromQueue

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.cpp, строка 190 · function

```
void FLwsWebSocket::SendFromQueue()
```

AST · строки 190–227

```
192 Вызывает check(LwsConnection)
194 Объявляет — FLwsSendBuffer* CurrentBuffer;
196 Если (SendQueue.Peek(CurrentBuffer))
198   Объявляет — int32 LastBytesWritten = CurrentBuffer->BytesWritten;
199   Объявляет — const bool bWriteSuccessful = WriteBuffer(*CurrentBuffer);
200   Объявляет — const bool bIsDone = CurrentBuffer->IsDone();
201   Если (!bWriteSuccessful)
204     Вызывает UE_LOGF(LogWebSockets, Warning, "FLwsWebSocket[%d]::SendFromQueue: Error writing buffer Size=%d BytesWritten=%d bIsBinary=%d", Identifier, CurrentBuffer->GetPayloadSize(), CurrentBuffer->BytesWritten, (int32)CurrentBuffer->bIsBinary)
207   Иначе
207     Если (LastBytesWritten != CurrentBuffer->BytesWritten)
209       Вызывает UE_LOGF(LogWebSockets, VeryVerbose, "FLwsWebSocket[%d]::SendFromQueue: Wrote %d bytes, %d bytes remaining in this packet", Identifier, (CurrentBuffer->BytesWritten - LastBytesWritten), (CurrentBuffer->GetPayloadSize() - CurrentBuffer->BytesWritten))
213   Объявляет — const bool bFinishedSending = bIsDone || !bWriteSuccessful;
214   Если (bFinishedSending)
216     Вызывает SendQueue.Dequeue(CurrentBuffer)
217     Операция — delete CurrentBuffer
222 Записывает в bWasSendQueueEmpty значение SendQueue.IsEmpty()
223 Если (!bWasSendQueueEmpty)
225   Вызывает lws_callback_on_writable(LwsConnection)
```

<a id="sym-1505570"></a>

## FLwsWebSocket::ClearData

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.cpp, строка 229 · function

```
void FLwsWebSocket::ClearData()
```

AST · строки 229–247

```
231 Вызывает check(State != EState::Connected)
232 Вызывает ReceiveBinaryQueue.Empty()
233 Вызывает ReceiveBinaryFragmentQueue.Empty()
234 Вызывает ReceiveTextQueue.Empty()
235 Объявляет — FLwsSendBuffer* SendBuffer;
236 Цикл с условием — while (SendQueue.Dequeue(SendBuffer))
238   Операция — delete SendBuffer
240 Вызывает ReceiveBuffer.Empty(0)
241 Если (CloseRequest.Reason)
243   Вызывает FMemory::Free(CloseRequest.Reason)
245 Записывает в CloseRequest.Code значение 0
246 Записывает в CloseRequest.Reason значение nullptr
```

<a id="sym-1505571"></a>

## FLwsWebSocket::WriteBuffer

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.cpp, строка 249 · function

```
bool FLwsWebSocket::WriteBuffer(FLwsSendBuffer & Buffer)
```

AST · строки 249–278

```
251 Объявляет — enum lws_write_protocol WriteProtocol;
252 Если (Buffer.BytesWritten > 0)
254   Записывает в WriteProtocol значение LWS_WRITE_CONTINUATION
256 Иначе
256   Если (Buffer.bIsBinary)
258     Записывает в WriteProtocol значение LWS_WRITE_BINARY
260   Иначе
262     Записывает в WriteProtocol значение LWS_WRITE_TEXT
266 Объявляет — uint8* Payload = Buffer.Payload.GetData();
267 Объявляет — const int32 PayloadSize = Buffer.Payload.Num();
268 Объявляет — const int32 Offset = LWS_PRE + Buffer.BytesWritten;
269 Объявляет — const int32 CurrentBytesWritten = lws_write(LwsConnection, Payload + Offset, PayloadSize - Offset, WriteProtocol);
271 Если (CurrentBytesWritten > 0)
273   Обновляет Buffer.BytesWritten операцией += с CurrentBytesWritten
277 Возвращает CurrentBytesWritten >= 0
```

<a id="sym-1505572"></a>

## FLwsWebSocket::LwsCallback

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.cpp, строка 280 · function

```
int FLwsWebSocket::LwsCallback(lws * Instance,lws_callback_reasons Reason,void * Data,size_t Length)
```

AST с фрагментами · строки 280–579

```
282 Выбор ветви — switch (Reason)
284   Ветка LWS_CALLBACK_CLIENT_ESTABLISHED
287     Объявляет — EState PreviousState = State;
289     Объявляет — UE::TScopeLock ScopeLock(StateLock);
290     Записывает в State значение EState::Connected
292     Вызывает UE_LOGF(LogWebSockets, Verbose, "FLwsWebSocket[%d]::LwsCallback: Received LWS_CALLBACK_CLIENT_ESTABLISHED, setting State=%ls PreviousState=%ls", Identifier, ToString(State), ToString(PreviousState))
294     Записывает в LwsConnection значение Instance
295     Записывает в bWasSendQueueEmpty значение SendQueue.IsEmpty()
296     Если (!bWasSendQueueEmpty)
298       Вызывает lws_callback_on_writable(LwsConnection)
300     Выходит из ближайшего цикла или switch — break;
302   Ветка LWS_CALLBACK_CLIENT_RECEIVE
304     Объявляет — const SIZE_T BytesLeft = lws_remaining_packet_payload(Instance);
305     Объявляет — bool bIsFinalFragment = (bool)lws_is_final_fragment(Instance);
306     Объявляет — bool bIsBinary = (bool)lws_frame_is_binary(Instance);
307     Вызывает UE_LOG(LogWebSockets, VeryVerbose, TEXT("FLwsWebSocket[%d]::LwsCallback: Received LWS_CALLBACK_CLIENT_RECEIVE Length=%" SIZE_T_FMT " BytesLeftInFragment=%" SIZE_T_FMT " IsFinalFragment=%s"), Identifier, Length, BytesLeft, bIsFinalFragment ? TEXT("true") : TEXT("false"))
308     Объявляет — bool bWakeGameThread = false;
309     Если (bWantsMessageEvents && !bIsBinary)
311       Объявляет — FUTF8ToTCHAR Convert((const ANSICHAR*)Data, Length);
313       Если (ReceiveBuffer.Len() + Length > MaxTextMessageBufferSize)
315         Объявляет — FString ReasonString = FString::Printf(TEXT("Received text message exceeded memory limit of %" UINT64_FMT " bytes"), MaxTextMessageBufferSize);
316         Вызывает Close(LWS_CLOSE_STATUS_MESSAGE_TOO_LARGE, ReasonString)
318         Вызывает UE_LOGF(LogWebSockets, Verbose, "Received text message too large - use SetTextMessageMemoryLimit() to increase buffer size. Current Size=%llu", MaxTextMessageBufferSize)
320       Иначе
322         Вызывает ReceiveBuffer.Append(Convert.Get(), Convert.Length())
323         Если (BytesLeft == 0 && bIsFinalFragment)
325           Записывает в bWakeGameThread значение true
326           Вызывает ReceiveTextQueue.Enqueue(MakeUnique<FLwsReceiveBufferText>(MoveTemp(ReceiveBuffer)))
327           Вызывает ReceiveBuffer.Empty()
331     Если (bWantsBinaryMessageEvents && bIsBinary)
333       Записывает в bWakeGameThread значение true
334       Объявляет — bool bIsLast = (bool)bIsFinalFragment && BytesLeft == 0;
335       Вызывает ReceiveBinaryFragmentQueue.Enqueue(MakeUnique<FLwsReceiveBufferBinaryFragment>(static_cast<const uint8*>(Data), Length, bIsLast))
337     Если (bWantsRawMessageEvents)
339       Записывает в bWakeGameThread значение true
340       Вызывает ReceiveBinaryQueue.Enqueue(MakeUnique<FLwsReceiveBufferBinary>(static_cast<const uint8*>(Data), Length, BytesLeft))
343     Если (bWakeGameThread)
345       Вызывает FEmbeddedCommunication::WakeGameThread()
347     Выходит из ближайшего цикла или switch — break;
349   Ветка LWS_CALLBACK_WS_PEER_INITIATED_CLOSE
351     Объявляет — uint16 CloseStatus = *(static_cast<const uint16*>(Data));
352     Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
354       Записывает в CloseStatus значение BYTESWAP_ORDER16(CloseStatus)
356     Объявляет — FString CloseReasonString;
357     Если (Length > sizeof(uint16))
359       Объявляет — auto Convert = StringCast<TCHAR>((const ANSICHAR*)Data + sizeof(uint16), Length - sizeof(uint16));
360       Вызывает CloseReasonString.AppendChars(Convert.Get(), Convert.Length())
364     Если (State == EState::Connected || State == EState::ClosingByRequest)
367       Записывает в LwsConnection значение nullptr
368       Объявляет — const bool bPeerSpecifiedReason = !CloseReasonString.IsEmpty();
369       Если (!bPeerSpecifiedReason)
371         Записывает в CloseReasonString значение TEXT("Peer did not specify a reason for initiating the closing")
373       Вызывает UE_LOGF(LogWebSockets, Verbose, "FLwsWebSocket[%d]::LwsCallback: Received LWS_CALLBACK_WS_PEER_INITIATED_CLOSE, setting State=%ls CloseStatus=%d Reason=%ls bPeerSpecifiedReason=%d PreviousState=%ls", Identifier, ToString(EState::Closed), (int32)CloseStatus, *CloseReasonString, (int32)bPeerSpecifiedReason, ToString(State))
376       Объявляет — UE::TScopeLock ScopeLock(StateLock);
377       Записывает в State значение EState::Closed
378       Записывает в ClosedReason.Reason значение MoveTemp(CloseReasonString)
379       Записывает в ClosedReason.CloseStatus значение CloseStatus
380       Записывает в ClosedReason.bWasClean значение true
382       Вызывает FEmbeddedCommunication::WakeGameThread()
384     Иначе
386       Вызывает UE_LOGF(LogWebSockets, Verbose, "FLwsWebSocket[%d]::LwsCallback: Received LWS_CALLBACK_WS_PEER_INITIATED_CLOSE, but ignoring because our State=%ls CloseStatus=%d Reason=%ls", Identifier, ToString(EState::Closed), (int32)CloseStatus, *CloseReasonString)
390     Возвращает 1
392   Ветка LWS_CALLBACK_WSI_DESTROY
394     Если (State == EState::Connecting)
396       Объявляет — FString CloseReasonString("Connection timed out");
397       Вызывает UE_LOGF(LogWebSockets, Verbose, "FLwsWebSocket[%d]::LwsCallback: Received LWS_CALLBACK_WSI_DESTROY, setting State=%ls PreviousState=%ls", Identifier, ToString(EState::Error), ToString(State))
400       Объявляет — UE::TScopeLock ScopeLock(StateLock);
401       Записывает в State значение EState::Error
402       Записывает в ClosedReason.Reason значение MoveTemp(CloseReasonString)
404       Вызывает FEmbeddedCommunication::WakeGameThread()
406     Иначе
408       Если (State == EState::Connected)
411         Объявляет — UE::TScopeLock ScopeLock(StateLock);
412         Записывает в State значение EState::Closed
413         Записывает в ClosedReason.bWasClean значение false
414         Записывает в ClosedReason.CloseStatus значение LWS_CLOSE_STATUS_ABNORMAL_CLOSE
416         Вызывает FEmbeddedCommunication::WakeGameThread()
418       Иначе
418         Если (State == EState::ClosingByRequest)
420           Объявляет — FString ClosedReasonString;
421           Объявляет — int32 ClosedStatus;
423           Если (CloseRequest.Code == LWS_CLOSE_STATUS_MESSAGE_TOO_LARGE)
425             Записывает в ClosedReasonString значение TEXT("Received text message exceeded memory limit")
426             Записывает в ClosedStatus значение LWS_CLOSE_STATUS_MESSAGE_TOO_LARGE
428           Иначе
430             Записывает в ClosedReasonString значение TEXT("Successfully closed connection to our peer")
431             Записывает в ClosedStatus значение LWS_CLOSE_STATUS_NORMAL
435           Объявляет — UE::TScopeLock ScopeLock(StateLock);
436           Записывает в State значение EState::Closed
437           Записывает в ClosedReason.Reason значение MoveTemp(ClosedReasonString)
438           Записывает в ClosedReason.CloseStatus значение ClosedStatus
439           Записывает в ClosedReason.bWasClean значение true
441           Вызывает FEmbeddedCommunication::WakeGameThread()
443       Вызывает UE_LOGF(LogWebSockets, Verbose, "FLwsWebSocket[%d]::LwsCallback: Received LWS_CALLBACK_WSI_DESTROY, State=%ls", Identifier, ToString(State))
445     Записывает в LwsConnection значение nullptr
446     Выходит из ближайшего цикла или switch — break;
447   Ветка LWS_CALLBACK_CLOSED
450     Если (State == EState::Connected || State == EState::ClosingByRequest)
453       Объявляет — const bool bClosingByRequest = (State == EState::ClosingByRequest);
454       Записывает в LwsConnection значение nullptr
456       Объявляет — static const FString LocalInitiatedReason = "Successfully closed connection to our peer";
457       Объявляет — static const FString PeerInitiatedReason = "Connection closed by peer";
458       Объявляет — FString CloseReasonString = bClosingByRequest ? LocalInitiatedReason : PeerInitiatedReason;
459       Вызывает UE_LOGF(LogWebSockets, Verbose, "FLwsWebSocket[%d]::LwsCallback: Received LWS_CALLBACK_CLOSED, setting State=%ls CloseReason=%ls PreviousState=%ls", Identifier, ToString(EState::Closed), *CloseReasonString, ToString(State))
462       Объявляет — UE::TScopeLock ScopeLock(StateLock);
463       Записывает в State значение EState::Closed
464       Записывает в ClosedReason.Reason значение MoveTemp(CloseReasonString)
465       Записывает в ClosedReason.CloseStatus значение LWS_CLOSE_STATUS_NORMAL
466       Записывает в ClosedReason.bWasClean значение bClosingByRequest
468       Вызывает FEmbeddedCommunication::WakeGameThread()
470     Иначе
472       Вызывает UE_LOGF(LogWebSockets, Verbose, "FLwsWebSocket[%d]::LwsCallback: Received LWS_CALLBACK_CLOSED, ignoring and waiting for LWS_CALLBACK_WSI_DESTROY, State=%ls", Identifier, ToString(EState::Closed))
475     Выходит из ближайшего цикла или switch — break;
477   Ветка LWS_CALLBACK_CLIENT_CONNECTION_ERROR
479     Записывает в LwsConnection значение nullptr
481     Объявляет — FUTF8ToTCHAR Convert((const ANSICHAR*)Data, Length);
482     Объявляет — FString CloseReasonString = FString::ConstructFromPtrSize(Convert.Get(), Convert.Length());
483     Объявляет — bool bWakeGameThread = false;
484     Вызывает UE_LOGF(LogWebSockets, Verbose, "FLwsWebSocket[%d]::LwsCallback: Received LWS_CALLBACK_CLIENT_CONNECTION_ERROR, setting State=%ls CloseReason=%ls PreviousState=%ls", Identifier, ToString(EState::Error), *CloseReasonString, ToString(State))
487     Объявляет — UE::TScopeLock ScopeLock(StateLock);
488     Если (State == EState::Connected || State == EState::ClosingByRequest)
491       Записывает в State значение EState::Closed
492       Записывает в ClosedReason.bWasClean значение false
493       Записывает в ClosedReason.CloseStatus значение LWS_CLOSE_STATUS_ABNORMAL_CLOSE
494       Записывает в bWakeGameThread значение true
496     Иначе
496       Если (State != EState::Closed)
498         Записывает в State значение EState::Error
499         Записывает в bWakeGameThread значение true
501     Записывает в ClosedReason.Reason значение MoveTemp(CloseReasonString)
503     Если (bWakeGameThread)
505       Вызывает FEmbeddedCommunication::WakeGameThread()
508     Возвращает -1
510   Ветка LWS_CALLBACK_RECEIVE_PONG
511     Выходит из ближайшего цикла или switch — break;
512   Ветка LWS_CALLBACK_CLIENT_WRITEABLE
513   Ветка LWS_CALLBACK_SERVER_WRITEABLE
515     Если (State == EState::ClosingByRequest)
517       Записывает в LwsConnection значение nullptr
519       Объявляет — int32 CloseCodeCopy;
520       Объявляет — ANSICHAR* CloseReasonCopy;
523       Объявляет — UE::TScopeLock ScopeLock(StateLock);
524       Записывает в CloseCodeCopy значение CloseRequest.Code
525       Записывает в CloseReasonCopy значение CloseRequest.Reason
528       Вызывает lws_close_reason(Instance, (enum lws_close_status)CloseCodeCopy, (unsigned char *)CloseReasonCopy, (SIZE_T)FCStringAnsi::Strlen(CloseReasonCopy))
529       Возвращает -1
531     Иначе
531       Если (State == EState::Connected)
533         Вызывает SendFromQueue()
535     Выходит из ближайшего цикла или switch — break;
537   Ветка LWS_CALLBACK_CLIENT_APPEND_HANDSHAKE_HEADER
539     Если (!UpgradeHeader.IsEmpty())
541       Объявляет — char** WriteableString = reinterpret_cast<char**>(Data);
542       Объявляет — auto UpgradeHeaderAnsi = StringCast<ANSICHAR>(*UpgradeHeader);
543       Вызывает FCStringAnsi::Strncpy(*WriteableString, UpgradeHeaderAnsi.Get(), Length)
544       Обновляет *WriteableString операцией += с UpgradeHeaderAnsi.Length()
546     Выходит из ближайшего цикла или switch — break;
548   Ветка препроцессора — #if WITH_SSL
549     Ветка LWS_CALLBACK_OPENSSL_PERFORM_SERVER_CERT_VERIFICATION
552       Объявляет — X509_STORE_CTX* Context = static_cast<X509_STORE_CTX*>(Data);
553       Объявляет — int PreverifyOk = 1;
554       Если (!FLwsWebSocketsManager::Get().bDisableCertValidation)
556         Записывает в PreverifyOk значение Length
557         Если (PreverifyOk == 1)
559           Объявляет — const FString Domain = FGenericPlatformHttp::GetUrlDomain(Url);
560           Если (!FSslModule::Get().GetCertificateManager().VerifySslCertificates(Context, Domain))
562             Записывает в PreverifyOk значение 0
566       Иначе
568         Вызывает X509_STORE_CTX_set_error(Context, X509_V_OK)
571       Возвращает PreverifyOk == 1 ? 0 : 1
574   Ветка default
575     Выходит из ближайшего цикла или switch — break;
578 Возвращает 0
```

<a id="sym-1505573"></a>

## FLwsWebSocket::GameThreadTick

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.cpp, строка 581 · function

```
void FLwsWebSocket::GameThreadTick()
```

AST · строки 581–621

```
583 Объявляет — EState CurrentState;
585 Объявляет — UE::TScopeLock ScopeLock(StateLock);
586 Записывает в CurrentState значение State
588 Если (CurrentState != LastGameThreadState)
590   Записывает в LastGameThreadState значение CurrentState
593   Если (CurrentState == EState::Connected)
595     Вызывает OnConnected().Broadcast()
601 Если (CloseRequest.Code == 0)
603   Объявляет — FLwsReceiveBufferTextPtr BufferText;
604   Цикл с условием — while (ReceiveTextQueue.Dequeue(BufferText))
606     Вызывает OnMessage().Broadcast(BufferText->Text)
609   Объявляет — FLwsReceiveBufferBinaryPtr BufferBinary;
610   Цикл с условием — while (ReceiveBinaryQueue.Dequeue(BufferBinary))
612     Вызывает OnRawMessage().Broadcast(BufferBinary->Payload.GetData(), BufferBinary->Payload.Num(), BufferBinary->BytesRemaining)
615   Объявляет — FLwsReceiveBufferBinaryFragmentPtr BufferBinaryFragment;
616   Цикл с условием — while (ReceiveBinaryFragmentQueue.Dequeue(BufferBinaryFragment))
618     Вызывает OnBinaryMessage().Broadcast(BufferBinaryFragment->Payload.GetData(), BufferBinaryFragment->Payload.Num(), BufferBinaryFragment->bIsLastFragment)
```

<a id="sym-1505574"></a>

## FLwsWebSocket::GameThreadFinalize

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.cpp, строка 623 · function

```
void FLwsWebSocket::GameThreadFinalize()
```

AST · строки 623–650

```
625 Объявляет — EState PreviousState;
626 Объявляет — FClosedReason LastClosedReason;
630 Объявляет — UE::TScopeLock ScopeLock(StateLock);
631 Записывает в PreviousState значение State
632 Записывает в State значение EState::None
633 Записывает в LastGameThreadState значение State
634 Записывает в LastClosedReason значение MoveTemp(ClosedReason)
637 Вызывает UE_LOGF(LogWebSockets, Verbose, "FLwsWebSocket[%d]::GameThreadFinalize: setting State=%ls PreviousState=%ls", Identifier, ToString(EState::None), ToString(PreviousState))
640 Объявляет — const bool bWasError = (PreviousState == EState::Error);
641 Если (bWasError)
643   Вызывает OnConnectionError().Broadcast(LastClosedReason.Reason)
645 Иначе
648   Вызывает OnClosed().Broadcast(LastClosedReason.CloseStatus, LastClosedReason.Reason, LastClosedReason.bWasClean)
```

<a id="sym-1505575"></a>

## FLwsWebSocket::LwsThreadInitialize

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.cpp, строка 652 · function

```
bool FLwsWebSocket::LwsThreadInitialize(struct lws_context & LwsContext)
```

AST · строки 652–657

```
654 Вызывает check(State == EState::StartConnecting)
655 Вызывает ConnectInternal(LwsContext)
656 Возвращает State == EState::Connecting
```

<a id="sym-1505576"></a>

## FLwsWebSocket::LwsThreadTick

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.cpp, строка 659 · function

```
void FLwsWebSocket::LwsThreadTick()
```

AST · строки 659–693

```
661 Если (State == EState::Connected)
663   Вызывает check(LwsConnection)
666   Объявляет — UE::TScopeLock ScopeLock(StateLock);
667   Если (CloseRequest.Code != 0)
669     Записывает в State значение EState::ClosingByRequest
673   Если (State == EState::ClosingByRequest)
675     Вызывает UE_LOGF(LogWebSockets, Verbose, "FLwsWebSocket[%d]::LwsThreadTick: Close requested while connected, setting State=%ls PreviousState=%ls", Identifier, ToString(EState::ClosingByRequest), ToString(EState::Connected))
677     Если (bWasSendQueueEmpty)
679       Вызывает lws_callback_on_writable(LwsConnection)
682   Иначе
685     Объявляет — bool bQueueIsEmpty = SendQueue.IsEmpty();
686     Если (bWasSendQueueEmpty && !bQueueIsEmpty)
688       Вызывает lws_callback_on_writable(LwsConnection)
690     Записывает в bWasSendQueueEmpty значение bQueueIsEmpty
```

<a id="sym-1505577"></a>

## FLwsWebSocket::ConnectInternal

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.cpp, строка 695 · function

```
void FLwsWebSocket::ConnectInternal(struct lws_context & LwsContext)
```

AST · строки 695–825

```
697 Вызывает check(!LwsConnection)
698 Вызывает checkf(State == EState::StartConnecting, TEXT("FLwsWebSocket::ConnectInternal: State must be %s, but is %s instead"), ToString(EState::StartConnecting), ToString(State))
700 Вызывает UE_LOGF(LogWebSockets, Verbose, "FLwsWebSocket[%d]::ConnectInternal: setting State=%ls PreviousState=%ls", Identifier, ToString(EState::Connecting), ToString(EState::StartConnecting))
703 Объявляет — UE::TScopeLock ScopeLock(StateLock);
704 Записывает в State значение EState::Connecting
707 Объявляет — FTCHARToUTF8 UrlUtf8(*Url);
708 Объявляет — const char *UrlProtocol;
709 Объявляет — const char *TmpUrlPath;
710 Объявляет — const char* ParsedAddress;
711 Объявляет — int ParsedPort;
712 Если (lws_parse_uri((char*)UrlUtf8.Get(), &UrlProtocol, &ParsedAddress, &ParsedPort, &TmpUrlPath))
714   Объявляет — FString Reason("Bad URL");
716   Вызывает UE_LOGF(LogWebSockets, Verbose, "FLwsWebSocket[%d]::ConnectInternal: setting State=%ls PreviousState=%ls Reason=%ls", Identifier, ToString(EState::Error), ToString(EState::Connecting), *Reason)
719   Объявляет — UE::TScopeLock ScopeLock(StateLock);
720   Записывает в State значение EState::Error
721   Записывает в ClosedReason.Reason значение MoveTemp(Reason)
723   Завершает вызов без значения
726 Объявляет — int32 UrlPathLength = FCStringAnsi::Strlen(TmpUrlPath) + 2;
727 Объявляет — TArray<ANSICHAR> UrlPath;
728 Вызывает UrlPath.Reserve(UrlPathLength)
729 Вызывает UrlPath.Add('/')
730 Вызывает UrlPath.Append(TmpUrlPath, UrlPathLength - 2)
731 Вызывает UrlPath.Add('\0')
733 Объявляет — int SslConnection = 0;
736 Если (FCStringAnsi::Stricmp(UrlProtocol, "wss") == 0)
738   Записывает в SslConnection значение 1
741   Если (FLwsWebSocketsManager::Get().bDisableCertValidation)
743     Записывает в SslConnection значение 3
747 Иначе
747   Если (FCStringAnsi::Stricmp(UrlProtocol, "wss+insecure") == 0)
749     Записывает в SslConnection значение 3
752   Иначе
752     Если (FCStringAnsi::Stricmp(UrlProtocol, "ws") == 0)
754       Записывает в SslConnection значение 0
757     Иначе
759       Объявляет — FString Reason(FString::Printf(TEXT("Bad protocol '%s'. Use either 'ws', 'wss', or 'wss+insecure'"), UTF8_TO_TCHAR(UrlProtocol)));
761       Вызывает UE_LOGF(LogWebSockets, Verbose, "FLwsWebSocket[%d]::ConnectInternal: setting State=%ls PreviousState=%ls Reason=%ls", Identifier, ToString(EState::Error), ToString(EState::Connecting), *Reason)
764       Объявляет — UE::TScopeLock ScopeLock(StateLock);
765       Записывает в State значение EState::Error
766       Записывает в ClosedReason.Reason значение MoveTemp(Reason)
768       Завершает вызов без значения
771 Объявляет — FString ParsedPortString = FString::FromInt(ParsedPort);
772 Объявляет — FTCHARToUTF8 ParsedPortStringUTF8(*ParsedPortString);
774 Объявляет — int32 ParsedAddressLength = FCStringAnsi::Strlen(ParsedAddress);
775 Объявляет — bool bUsingDefaultPort = (SslConnection == 0 && ParsedPort == 80) || (SslConnection != 0 && ParsedPort == 443);
776 Объявляет — int32 HostLength = bUsingDefaultPort ? (ParsedAddressLength + 1) : (ParsedAddressLength + 1 + ParsedPortStringUTF8.Length() + 1);
777 Объявляет — TArray<ANSICHAR> Host;
778 Вызывает Host.Reserve(HostLength)
779 Вызывает Host.Append(ParsedAddress, ParsedAddressLength)
780 Если (!bUsingDefaultPort)
782   Вызывает Host.Add(':')
783   Вызывает Host.Append(ParsedPortStringUTF8.Get(), ParsedPortStringUTF8.Length())
785 Вызывает Host.Add('\0')
788 Объявляет — TOptional<FTCHARToUTF8> OptionalCombinedProtocolsUTF8;
789 Если (Protocols.Num() > 0)
791   Объявляет — const FString CombinedProtocols(FString::Join(Protocols, TEXT(",")));
792   Вызывает OptionalCombinedProtocolsUTF8.Emplace(*CombinedProtocols)
795 Объявляет — const char* const CombinedProtocolsUTF8 = OptionalCombinedProtocolsUTF8.IsSet() ? (const char*)OptionalCombinedProtocolsUTF8.GetValue().Get() : nullptr;
797 Объявляет — struct lws_client_connect_info ConnectInfo = {};
798 Записывает в ConnectInfo.context значение &LwsContext
799 Записывает в ConnectInfo.address значение ParsedAddress
800 Записывает в ConnectInfo.port значение ParsedPort
801 Записывает в ConnectInfo.ssl_connection значение SslConnection
802 Записывает в ConnectInfo.path значение UrlPath.GetData()
803 Записывает в ConnectInfo.host значение Host.GetData()
804 Записывает в ConnectInfo.origin значение ConnectInfo.address
805 Записывает в ConnectInfo.protocol значение CombinedProtocolsUTF8
806 Записывает в ConnectInfo.ietf_version_or_minus_one значение -1
807 Записывает в ConnectInfo.userdata значение this
809 Если (lws_client_connect_via_info(&ConnectInfo))
811   Вызывает UE_LOGF(LogWebSockets, Verbose, "FLwsWebSocket[%d]::ConnectInternal: lws_client_connect_via_info succeeded", Identifier)
813 Иначе
815   Объявляет — FString Reason("Could not initialize connection");
817   Вызывает UE_LOGF(LogWebSockets, Verbose, "FLwsWebSocket[%d]::ConnectInternal: setting State=%ls PreviousState=%ls Reason=%ls", Identifier, ToString(EState::Error), ToString(EState::Connecting), *Reason)
820   Объявляет — UE::TScopeLock ScopeLock(StateLock);
821   Записывает в State значение EState::Error
822   Записывает в ClosedReason.Reason значение MoveTemp(Reason)
```

<a id="sym-1505578"></a>

## FLwsSendBuffer::FLwsSendBuffer

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 35 · prototype

```
FLwsSendBuffer::FLwsSendBuffer(const uint8 * Data,const SIZE_T Size,const bool bInIsBinary)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505556)

Комментарий исходника

```
Constructor
@param Data pointer to data to fill our buffer with
@param Size size of Data
@param bInIsBinary Whether or not this should be treated as a binary packet
```

<a id="sym-1505579"></a>

## FLwsSendBuffer::GetPayloadSize

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 42 · prototype

```
int32 FLwsSendBuffer::GetPayloadSize() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505557)

Комментарий исходника

```
Get the actual payload size
Payload includes additional room for libwebsockets to use
@return payload size
```

<a id="sym-1505580"></a>

## FLwsSendBuffer::IsDone

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 48 · function

```
bool FLwsSendBuffer::IsDone() const
```

AST · строки 48–48

```
48 Возвращает !HasError() && BytesWritten >= GetPayloadSize()
```

<a id="sym-1505581"></a>

## FLwsSendBuffer::HasError

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 54 · function

```
bool FLwsSendBuffer::HasError() const
```

AST · строки 54–54

```
54 Возвращает bHasError
```

<a id="sym-1505582"></a>

## FLwsReceiveBufferBinary::FLwsReceiveBufferBinary

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 75 · prototype

```
FLwsReceiveBufferBinary::FLwsReceiveBufferBinary(const uint8 * Data,const int32 Size,const int32 InBytesRemaining)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505558)

Комментарий исходника

```
Constructor
@param Data pointer to data to fill our buffer with
@param Size size of Data
@param InBytesRemaining Number of bytes remaining in the packet
```

<a id="sym-1505583"></a>

## FLwsReceiveBufferBinaryFragment::FLwsReceiveBufferBinaryFragment

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 94 · prototype

```
FLwsReceiveBufferBinaryFragment::FLwsReceiveBufferBinaryFragment(const uint8 * Data,const int32 Size,const bool bInIsLastFragment)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505559)

Комментарий исходника

```
Constructor
@param Data pointer to data to fill our buffer with
@param Size size of Data
@param bInIsLastFragment Whether or not this is the last fragment
```

<a id="sym-1505584"></a>

## FLwsReceiveBufferText::FLwsReceiveBufferText

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 111 · prototype

```
FLwsReceiveBufferText::FLwsReceiveBufferText(FString && InText)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505560)

Комментарий исходника

```
Constructor
@param InText The packet contents
```

<a id="sym-1505585"></a>

## FLwsWebSocket::~FLwsWebSocket

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 128 · prototype

```
FLwsWebSocket::~FLwsWebSocket()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505563)

Комментарий исходника

```
Destructor
```

<a id="sym-1505586"></a>

## FLwsWebSocket::Connect

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 131 · prototype

```
void FLwsWebSocket::Connect()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505564)

Комментарий исходника

```
IWebSocket
```

<a id="sym-1505587"></a>

## FLwsWebSocket::Close

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 132 · prototype

```
void FLwsWebSocket::Close(const int32 Code=1000,const FString & Reason=FString ())
```

[Разбор связанной реализации](symbols-1506.md#sym-1505565)

<a id="sym-1505588"></a>

## FLwsWebSocket::IsConnected

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 134 · function

```
bool FLwsWebSocket::IsConnected()
```

AST · строки 134–137

```
136 Возвращает LastGameThreadState == EState::Connected || LastGameThreadState == EState::ClosingByRequest
```

<a id="sym-1505589"></a>

## FLwsWebSocket::Send

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 139 · prototype

```
void FLwsWebSocket::Send(const FString & Data)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505567)

<a id="sym-1505590"></a>

## FLwsWebSocket::Send

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 140 · prototype

```
void FLwsWebSocket::Send(const void * Data,SIZE_T Size,bool bIsBinary)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505566)

<a id="sym-1505591"></a>

## FLwsWebSocket::SetTextMessageMemoryLimit

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 141 · prototype

```
void FLwsWebSocket::SetTextMessageMemoryLimit(uint64 TextMessageMemoryLimit)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505568)

<a id="sym-1505592"></a>

## FLwsWebSocket::DECLARE_DERIVED_EVENT

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 144 · prototype

```
FLwsWebSocket::DECLARE_DERIVED_EVENT(FLwsWebSocket,IWebSocket::FWebSocketConnectedEvent,FWebSocketConnectedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Delegate called when a web socket connection has been established
```

<a id="sym-1505593"></a>

## FLwsWebSocket::OnConnected

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 145 · function

```
FWebSocketConnectedEvent & FLwsWebSocket::OnConnected()
```

Границы Ctags · строки 145–148

```
147 Возвращает ConnectedEvent
```

<a id="sym-1505594"></a>

## FLwsWebSocket::DECLARE_DERIVED_EVENT

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 151 · prototype

```
FLwsWebSocket::DECLARE_DERIVED_EVENT(FLwsWebSocket,IWebSocket::FWebSocketConnectionErrorEvent,FWebSocketConnectionErrorEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Delegate called when a web socket connection has errored
```

<a id="sym-1505595"></a>

## FLwsWebSocket::OnConnectionError

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 152 · function

```
FWebSocketConnectionErrorEvent & FLwsWebSocket::OnConnectionError()
```

Границы Ctags · строки 152–155

```
154 Возвращает ConnectionErrorEvent
```

<a id="sym-1505596"></a>

## FLwsWebSocket::DECLARE_DERIVED_EVENT

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 158 · prototype

```
FLwsWebSocket::DECLARE_DERIVED_EVENT(FLwsWebSocket,IWebSocket::FWebSocketClosedEvent,FWebSocketClosedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Delegate called when a web socket connection has been closed
```

<a id="sym-1505597"></a>

## FLwsWebSocket::OnClosed

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 159 · function

```
FWebSocketClosedEvent & FLwsWebSocket::OnClosed()
```

Границы Ctags · строки 159–162

```
161 Возвращает ClosedEvent
```

<a id="sym-1505598"></a>

## FLwsWebSocket::DECLARE_DERIVED_EVENT

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 165 · prototype

```
FLwsWebSocket::DECLARE_DERIVED_EVENT(FLwsWebSocket,IWebSocket::FWebSocketMessageEvent,FWebSocketMessageEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Delegate called when a web socket text message has been received
```

<a id="sym-1505599"></a>

## FLwsWebSocket::OnMessage

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 166 · function

```
FWebSocketMessageEvent & FLwsWebSocket::OnMessage()
```

Границы Ctags · строки 166–169

```
168 Возвращает MessageEvent
```

<a id="sym-1505600"></a>

## FLwsWebSocket::DECLARE_DERIVED_EVENT

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 172 · prototype

```
FLwsWebSocket::DECLARE_DERIVED_EVENT(FLwsWebSocket,IWebSocket::FWebSocketBinaryMessageEvent,FWebSocketBinaryMessageEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Delegate called when a web socket binary message has been received
```

<a id="sym-1505601"></a>

## FLwsWebSocket::OnBinaryMessage

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 173 · function

```
FWebSocketBinaryMessageEvent & FLwsWebSocket::OnBinaryMessage()
```

Границы Ctags · строки 173–176

```
175 Возвращает BinaryMessageEvent
```

<a id="sym-1505602"></a>

## FLwsWebSocket::DECLARE_DERIVED_EVENT

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 179 · prototype

```
FLwsWebSocket::DECLARE_DERIVED_EVENT(FLwsWebSocket,IWebSocket::FWebSocketRawMessageEvent,FWebSocketRawMessageEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Delegate called when a any web socket message has been received
```

<a id="sym-1505603"></a>

## FLwsWebSocket::OnRawMessage

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 180 · function

```
FWebSocketRawMessageEvent & FLwsWebSocket::OnRawMessage()
```

Границы Ctags · строки 180–183

```
182 Возвращает RawMessageEvent
```

<a id="sym-1505604"></a>

## FLwsWebSocket::DECLARE_DERIVED_EVENT

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 186 · prototype

```
FLwsWebSocket::DECLARE_DERIVED_EVENT(FLwsWebSocket,IWebSocket::FWebSocketMessageSentEvent,FWebSocketMessageSentEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1505605"></a>

## FLwsWebSocket::OnMessageSent

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 187 · function

```
FWebSocketMessageSentEvent & FLwsWebSocket::OnMessageSent()
```

Границы Ctags · строки 187–190

```
189 Возвращает OnMessageSentEvent
```

<a id="sym-1505606"></a>

## FLwsWebSocket::LwsCallback

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 193 · prototype

```
int FLwsWebSocket::LwsCallback(lws * Instance,lws_callback_reasons Reason,void * Data,size_t Length)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505572)

Комментарий исходника

```
Callback on events for our libwebsockets connection
```

<a id="sym-1505607"></a>

## FLwsWebSocket::GameThreadTick

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 198 · prototype

```
void FLwsWebSocket::GameThreadTick()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505573)

Комментарий исходника

```
Tick on the game thread
```

<a id="sym-1505608"></a>

## FLwsWebSocket::GameThreadFinalize

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 203 · prototype

```
void FLwsWebSocket::GameThreadFinalize()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505574)

Комментарий исходника

```
Handle being removed the game thread - trigger our OnClosed/OnConnectionError delegate
```

<a id="sym-1505609"></a>

## FLwsWebSocket::LwsThreadInitialize

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 210 · prototype

```
bool FLwsWebSocket::LwsThreadInitialize(struct lws_context & LwsContext)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505575)

Комментарий исходника

```
Setup to be run on the libwebsockets thread
@param LwsContext libwebsockets context, should only be used when creating a libwebsockets socket
@return true if we successfully initialized, false if we are done (should not be ticked on the libwebsockets thread)
```

<a id="sym-1505610"></a>

## FLwsWebSocket::LwsThreadTick

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 215 · prototype

```
void FLwsWebSocket::LwsThreadTick()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505576)

Комментарий исходника

```
Tick on the libwebsockets thread
```

<a id="sym-1505611"></a>

## FLwsWebSocket::FPrivateToken::FPrivateToken

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 219 · prototype

```
FLwsWebSocket::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 219–219

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1505612"></a>

## FLwsWebSocket::FLwsWebSocket

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 225 · prototype

```
FLwsWebSocket::FLwsWebSocket(FPrivateToken,const FString & Url,const TArray<FString> & Protocols,const FString & UpgradeHeader,uint64 TextMessageMemoryLimit)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505562)

Комментарий исходника

```
Constructor
```

<a id="sym-1505613"></a>

## FLwsWebSocket::ConnectInternal

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 232 · prototype

```
void FLwsWebSocket::ConnectInternal(struct lws_context & LwsContext)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505577)

Комментарий исходника

```
Start connecting
@param LwsContext libwebsockets context
```

<a id="sym-1505614"></a>

## FLwsWebSocket::SendFromQueue

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 235 · prototype

```
void FLwsWebSocket::SendFromQueue()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505569)

Комментарий исходника

```
Send data from our pending outgoing queue
```

<a id="sym-1505615"></a>

## FLwsWebSocket::ClearData

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 238 · prototype

```
void FLwsWebSocket::ClearData()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505570)

Комментарий исходника

```
Clear our queues (does not send / process)
```

<a id="sym-1505616"></a>

## FLwsWebSocket::WriteBuffer

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 244 · prototype

```
bool FLwsWebSocket::WriteBuffer(FLwsSendBuffer & Buffer)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505571)

Комментарий исходника

```
Write the specified send buffer
@return true if the write was successful (not necessarily finished), false if an error occurred
```

<a id="sym-1505617"></a>

## FLwsWebSocket::ToString

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 271 · prototype

```
const TCHAR * FLwsWebSocket::ToString(const EState InState)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505561)

Комментарий исходника

```
Get string representation of EState
```

<a id="sym-1505618"></a>

## FLwsWebSocket::FCloseRequest::FCloseRequest

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocket.h, строка 295 · function

```
FLwsWebSocket::FCloseRequest::FCloseRequest()
```

AST · строки 295–295

```
295 Инициализирует — : Code(0), Reason(nullptr)
295 Пустое тело функции.
```

<a id="sym-1505619"></a>

## LLM_DEFINE_TAG

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.cpp, строка 24 · prototype

```
LLM_DEFINE_TAG(WebSockets)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1505620"></a>

## LwsLog

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.cpp, строка 56 · prototype

```
void LwsLog(int Level,const char * LogLine)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505633)

<a id="sym-1505621"></a>

## FLwsWebSocketsManager::FLwsWebSocketsManager

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.cpp, строка 59 · function

```
FLwsWebSocketsManager::FLwsWebSocketsManager()
```

Границы Ctags · строки 59–67

```
66 Пустое тело функции.
```

<a id="sym-1505622"></a>

## FLwsWebSocketsManager::Get

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.cpp, строка 69 · function

```
FLwsWebSocketsManager & FLwsWebSocketsManager::Get()
```

Границы Ctags · строки 69–74

```
71 Объявляет — FLwsWebSocketsManager* Manager = static_cast<FLwsWebSocketsManager*>(FWebSocketsModule::Get().WebSocketsManager);
72 Вызывает check(Manager)
73 Возвращает *Manager
```

<a id="sym-1505623"></a>

## FLwsWebSocketsManager::UpdateConfigs

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.cpp, строка 76 · function

```
void FLwsWebSocketsManager::UpdateConfigs()
```

AST · строки 76–139

```
78 Объявляет — const bool bWasPollingService = bPollService;
81 Ветка препроцессора — #if UE_WEBSOCKETS_PLATFORM_SUPPORT_EVENT_LOOP
82   Записывает в bPollService значение false
83   Ветка препроцессора — #else
84     Записывает в bPollService значение true
86 Вызывает GConfig->GetBool(TEXT("WebSockets.LibWebSockets"), TEXT("bPollService"), bPollService, GEngineIni)
87 Вызывает GConfig->GetInt(TEXT("WebSockets.LibWebSockets"), TEXT("ServiceTimeoutMs"), ServiceTimeoutMs, GEngineIni)
88 Вызывает GConfig->GetDouble(TEXT("WebSockets.LibWebSockets"), TEXT("ThreadTargetFrameTimeInSeconds"), ThreadTargetFrameTimeInSeconds, GEngineIni)
89 Вызывает GConfig->GetDouble(TEXT("WebSockets.LibWebSockets"), TEXT("ThreadMinimumSleepTimeInSeconds"), ThreadMinimumSleepTimeInSeconds, GEngineIni)
91 Вызывает GConfig->GetBool(TEXT("LwsWebSocket"), TEXT("bDisableDomainAllowlist"), bDisableDomainAllowlist, GEngineIni)
93 Вызывает GConfig->GetBool(TEXT("LwsWebSocket"), TEXT("bDisableCertValidation"), bDisableCertValidation, GEngineIni)
95 Ветка препроцессора — #if !UE_BUILD_SHIPPING
97   Вызывает FParse::Bool(FCommandLine::Get(), TEXT("lws-insecure="), bDisableCertValidation)
101 Ветка препроцессора — #if !UE_WEBSOCKETS_PLATFORM_SUPPORT_EVENT_LOOP
102   Если (!bPollService)
104     Вызывает UE_LOGF(LogWebSockets, Warning, "FLwsWebSocketsManager::UpdateConfigs: Service polling disabled by config while it's not supported on platform. Forcing service polling to avoid blocking service call")
105     Записывает в bPollService значение true
110 Если (!bPollService)
113   Объявляет — const bool bSupportsMultithreading = FPlatformProcess::SupportsMultithreading() || FForkProcessHelper::IsForkedMultithreadInstance();
114   Если (!bSupportsMultithreading)
116     Вызывает UE_LOGF(LogWebSockets, Warning, "FLwsWebSocketsManager::UpdateConfigs: Service polling disabled by config in single threaded environment. Forcing service polling to avoid blocking service call")
117     Записывает в bPollService значение true
121 Если (bWasPollingService != bPollService)
123   Если (bPollService)
125     Вызывает UE_LOGF(LogWebSockets, Log, "FLwsWebSocketsManager::UpdateConfigs: Service polling enabled by config")
127     Если (LwsContext)
131       Вызывает lws_cancel_service(LwsContext)
134   Иначе
136     Вызывает UE_LOGF(LogWebSockets, Log, "FLwsWebSocketsManager::UpdateConfigs: Service polling disabled by config")
```

<a id="sym-1505624"></a>

## FLwsWebSocketsManager::InitWebSockets

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.cpp, строка 141 · function

```
void FLwsWebSocketsManager::InitWebSockets(TArrayView<const FString> Protocols)
```

AST с фрагментами · строки 141–280

```
143 Вызывает UE_LOGF(LogWebSockets, Log, "FLwsWebSocketsManager::InitWebSockets")
146 Вызывает UpdateConfigs()
148 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FLwsWebSocketsManager_InitWebSockets)
149 Вызывает check(!Thread && LwsProtocols.Num() == 0)
151 Вызывает LwsProtocols.Reserve(Protocols.Num() + 1)
152 Перебор — for (const FString& Protocol : Protocols)
154   Объявляет — FTCHARToUTF8 ConvertName(*Protocol);
157   Объявляет — ANSICHAR* Converted = static_cast<ANSICHAR*>(FMemory::Malloc(ConvertName.Length() + 1));
158   Вызывает FCStringAnsi::Strncpy(Converted, (const ANSICHAR*)ConvertName.Get(), ConvertName.Length() + 1)
159   Объявляет — lws_protocols LwsProtocol;
160   Вызывает FMemory::Memset(&LwsProtocol, 0, sizeof(LwsProtocol))
161   Записывает в LwsProtocol.name значение Converted
162   Записывает в LwsProtocol.callback значение &FLwsWebSocketsManager::StaticCallbackWrapper
163   Записывает в LwsProtocol.per_session_data_size значение 0
166   Записывает в LwsProtocol.rx_buffer_size значение 65536
168   Вызывает LwsProtocols.Emplace(MoveTemp(LwsProtocol))
172 Вызывает LwsProtocols.Add({ nullptr, nullptr, 0, 0 })
175 Операция — static_assert(LLL_COUNT == 11, "If LLL_COUNT increases, libwebsockets has added new log categories, analyze if we should be listening to them");
176 Вызывает lws_set_log_level(LLL_ERR | LLL_WARN | LLL_NOTICE | LLL_INFO | LLL_DEBUG | LLL_HEADER | LLL_EXT | LLL_CLIENT | LLL_LATENCY | LLL_USER, &LwsLog)
178 Объявляет — struct lws_context_creation_info ContextInfo = {};
180 Записывает в ContextInfo.port значение CONTEXT_PORT_NO_LISTEN
181 Записывает в ContextInfo.protocols значение LwsProtocols.GetData()
182 Записывает в ContextInfo.uid значение -1
183 Записывает в ContextInfo.gid значение -1
184 Обновляет ContextInfo.options операцией |= с LWS_SERVER_OPTION_PEER_CERT_NOT_REQUIRED | LWS_SERVER_OPTION_DISABLE_OS_CA_CERTS | LWS_SERVER_OPTION_DO_SSL_GLOBAL_INIT
185 Записывает в ContextInfo.max_http_header_data значение 0
187 Объявляет — int32 MaxHttpHeaderData = 1024 * 32;
188 Вызывает GConfig->GetInt(TEXT("WebSockets.LibWebSockets"), TEXT("MaxHttpHeaderData"), MaxHttpHeaderData, GEngineIni)
189 Записывает в ContextInfo.max_http_header_data2 значение MaxHttpHeaderData
190 Записывает в ContextInfo.pt_serv_buf_size значение MaxHttpHeaderData
192 Объявляет — int32 PingPongInterval = 0;
193 Вызывает GConfig->GetInt(TEXT("WebSockets.LibWebSockets"), TEXT("PingPongInterval"), PingPongInterval, GEngineIni)
194 Записывает в ContextInfo.ws_ping_pong_interval значение PingPongInterval
197 Объявляет — FString ProxyAddress = FPlatformHttp::GetConfiguredProxyAddress();
198 Объявляет — TOptional<FTCHARToUTF8> Converter;
199 Если (!ProxyAddress.IsEmpty())
201   Вызывает Converter.Emplace(*ProxyAddress)
202   Записывает в ContextInfo.http_proxy_address значение (const char*)Converter->Get()
205 Ветка препроцессора — #if WITH_SSL
208   Объявляет — FSslModule& SslModule = FModuleManager::LoadModuleChecked<FSslModule>("SSL");
209   Объявляет — ISslManager& SslManager = SslModule.GetSslManager();
210   Если (SslManager.InitializeSsl())
212     Записывает в SslContext значение SslManager.CreateSslContext(FSslContextCreateOptions())
213     Записывает в ContextInfo.provided_client_ssl_ctx значение SslContext
214     Обновляет ContextInfo.options операцией &= с ~(LWS_SERVER_OPTION_DO_SSL_GLOBAL_INIT)
216   Фрагмент с неоднозначным синтаксисом — else
219 Обновляет ContextInfo.options операцией |= с LWS_SERVER_OPTION_DO_SSL_GLOBAL_INIT
222 Если (!ContextInfo.provided_client_ssl_ctx)
224   Вызывает UE_LOGF(LogWebSockets, Verbose, "Failed to create our SSL context, this will result in libwebsockets managing its own SSL context, which calls SSLs global cleanup functions, impacting other uses of SSL")
229 Записывает в ContextInfo.extensions значение nullptr
231 Записывает в LwsContext значение lws_create_context(&ContextInfo)
232 Если (LwsContext == nullptr)
234   Вызывает UE_LOGF(LogWebSockets, Error, "Failed to initialize libwebsockets")
235   Завершает вызов без значения
238 Вызывает ExitRequest.Set(false)
239 Объявляет — int32 ThreadStackSize = 128 * 1024;
240 Вызывает GConfig->GetInt(TEXT("WebSockets.LibWebSockets"), TEXT("ThreadStackSize"), ThreadStackSize, GEngineIni)
242 Объявляет — int32 ThreadPriorityIndex = 1;
243 Вызывает GConfig->GetInt(TEXT("WebSockets.LibWebSockets"), TEXT("ThreadPriority"), ThreadPriorityIndex, GEngineIni)
245 Объявляет — const EThreadPriority ThreadPriority = static_cast<EThreadPriority>(UE::LwsWebSocketsManager::ThreadPriorities[FMath::Clamp(ThreadPriorityIndex, 0, UE_ARRAY_COUNT(UE::LwsWebSocketsManager::ThreadPriorities) - 1)]);
247 Записывает в Thread значение FForkProcessHelper::CreateForkableThread(this, TEXT("LibwebsocketsThread"), 128 * 1024, ThreadPriority, FPlatformAffinity::GetNoAffinityMask())
248 Если (!Thread)
250   Вызывает UE_LOGF(LogWebSockets, Error, "FLwsWebSocketsManager failed to initialize thread!")
251   Вызывает lws_context_destroy(LwsContext)
252   Записывает в LwsContext значение nullptr
253   Завершает вызов без значения
257 Объявляет — FTickerDelegate TickDelegate = FTickerDelegate::CreateRaw(this, &FLwsWebSocketsManager::GameThreadTick);
258 Записывает в TickHandle значение FTSBackgroundableTicker::GetCoreTicker().AddTicker(TickDelegate, 0.0f)
261 Если (FForkProcessHelper::IsForkRequested())
263   Если (!OnChildEndFramePostForkHandle.IsValid())
265     Записывает в OnChildEndFramePostForkHandle значение FCoreDelegates::OnChildEndFramePostFork.AddLambda([this, ProtocolsCopy = TArray<FString>(Protocols)]() { // We save a copy of the delegate handle and then reset the original (which stops this lambda from being invalidated) FDelegateHandle SavedOnChildEndFramePostForkHandle = OnChildEndFramePostForkHandle; OnChildEndFramePostForkHandle.Reset(); ShutdownWebSockets(); // Now we restore the original delegate handle before we reinitialize to prevent it from duplicating this lambda OnChildEndFramePostForkHandle = SavedOnChildEndFramePostForkHandle; InitWebSockets(ProtocolsCopy); })
```

<a id="sym-1505625"></a>

## FLwsWebSocketsManager::InitWebSockets::__anon50f09e200202

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.cpp, строка 266 · function

```
FLwsWebSocketsManager::InitWebSockets::__anon50f09e200202()
```

Лямбда AST · строки 266–277

```
265 Захват лямбды — [this, ProtocolsCopy = TArray<FString>(Protocols)]
268 Объявляет — FDelegateHandle SavedOnChildEndFramePostForkHandle = OnChildEndFramePostForkHandle;
269 Вызывает OnChildEndFramePostForkHandle.Reset()
271 Вызывает ShutdownWebSockets()
274 Записывает в OnChildEndFramePostForkHandle значение SavedOnChildEndFramePostForkHandle
276 Вызывает InitWebSockets(ProtocolsCopy)
```

<a id="sym-1505626"></a>

## FLwsWebSocketsManager::ShutdownWebSockets

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.cpp, строка 282 · function

```
void FLwsWebSocketsManager::ShutdownWebSockets()
```

AST · строки 282–334

```
284 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FLwsWebSocketsManager_ShutdownWebSockets)
286 Если (TickHandle.IsValid())
288   Вызывает FTSBackgroundableTicker::GetCoreTicker().RemoveTicker(TickHandle)
289   Вызывает TickHandle.Reset()
292 Если (OnChildEndFramePostForkHandle.IsValid())
294   Вызывает FCoreDelegates::OnChildEndFramePostFork.Remove(OnChildEndFramePostForkHandle)
295   Вызывает OnChildEndFramePostForkHandle.Reset()
298 Если (Thread)
300   Вызывает Thread->Kill(true)
301   Операция — delete Thread
302   Записывает в Thread значение nullptr
305 Если (LwsContext)
307   Вызывает lws_context_destroy(LwsContext)
308   Записывает в LwsContext значение nullptr
312 Перебор — for (const lws_protocols& Protocol : LwsProtocols)
314   Вызывает FMemory::Free(const_cast<ANSICHAR*>(Protocol.name))
316 Вызывает LwsProtocols.Reset()
318 Вызывает SocketsToStart.Empty()
319 Вызывает SocketsToStop.Empty()
320 Вызывает Sockets.Empty()
322 Ветка препроцессора — #if WITH_SSL
323   Объявляет — FSslModule& SslModule = FModuleManager::LoadModuleChecked<FSslModule>("SSL");
324   Объявляет — ISslManager& SslManager = SslModule.GetSslManager();
326   Если (SslContext)
328     Вызывает SslManager.DestroySslContext(SslContext)
329     Записывает в SslContext значение nullptr
332   Вызывает SslManager.ShutdownSsl()
```

<a id="sym-1505627"></a>

## FLwsWebSocketsManager::Init

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.cpp, строка 336 · function

```
bool FLwsWebSocketsManager::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 336–339

```
338 Возвращает true
```

<a id="sym-1505628"></a>

## FLwsWebSocketsManager::Run

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.cpp, строка 341 · function

```
uint32 FLwsWebSocketsManager::Run()
```

AST · строки 341–358

```
343 Цикл с условием — while (!ExitRequest.GetValue())
345   Объявляет — double BeginTime = FPlatformTime::Seconds();
346   Вызывает Tick()
347   Объявляет — double EndTime = FPlatformTime::Seconds();
348   Объявляет — double TotalTime = EndTime - BeginTime;
350   Если (bPollService)
352     Объявляет — double SleepTime = FMath::Max(ThreadTargetFrameTimeInSeconds - TotalTime, ThreadMinimumSleepTimeInSeconds);
353     Вызывает FPlatformProcess::SleepNoStats(SleepTime)
357 Возвращает 0
```

<a id="sym-1505629"></a>

## FLwsWebSocketsManager::Stop

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.cpp, строка 360 · function

```
void FLwsWebSocketsManager::Stop()
```

AST · строки 360–368

```
362 Вызывает ExitRequest.Set(true)
364 Если (LwsContext)
366   Вызывает WakeService()
```

<a id="sym-1505630"></a>

## FLwsWebSocketsManager::Exit

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.cpp, строка 370 · function

```
void FLwsWebSocketsManager::Exit()
```

AST · строки 370–377

```
372 Перебор — for (FLwsWebSocket* Socket : SocketsTickingOnThread)
374   Вызывает SocketsToStop.Enqueue(Socket)
376 Вызывает SocketsTickingOnThread.Empty()
```

<a id="sym-1505631"></a>

## LwsLogLevelIsWarning

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.cpp, строка 379 · function

```
bool LwsLogLevelIsWarning(int Level)
```

AST · строки 379–383

```
381 Возвращает Level == LLL_ERR || Level == LLL_WARN
```

<a id="sym-1505632"></a>

## LwsLogLevelToString

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.cpp, строка 385 · function

```
const TCHAR * LwsLogLevelToString(int Level)
```

AST · строки 385–401

```
387 Выбор ветви — switch (Level)
389   Ветка LLL_ERR
389     Возвращает TEXT("Error")
390   Ветка LLL_WARN
390     Возвращает TEXT("Warning")
391   Ветка LLL_NOTICE
391     Возвращает TEXT("Notice")
392   Ветка LLL_INFO
392     Возвращает TEXT("Info")
393   Ветка LLL_DEBUG
393     Возвращает TEXT("Debug")
394   Ветка LLL_PARSER
394     Возвращает TEXT("Parser")
395   Ветка LLL_HEADER
395     Возвращает TEXT("Header")
396   Ветка LLL_EXT
396     Возвращает TEXT("Ext")
397   Ветка LLL_CLIENT
397     Возвращает TEXT("Client")
398   Ветка LLL_LATENCY
398     Возвращает TEXT("Latency")
400 Возвращает TEXT("Invalid")
```

<a id="sym-1505633"></a>

## LwsLog

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.cpp, строка 403 · function

```
void LwsLog(int Level,const char * LogLine)
```

AST · строки 403–424

```
405 Объявляет — bool bIsWarning = LwsLogLevelIsWarning(Level);
406 Если (bIsWarning || UE_LOG_ACTIVE(LogWebSockets, Verbose))
408   Объявляет — FUTF8ToTCHAR Converter(LogLine);
410   Объявляет — FString ConvertedLogLine(Converter.Get());
411   Если (ConvertedLogLine.EndsWith(TEXT("\n")))
413     Записывает в ConvertedLogLine[ConvertedLogLine.Len() - 1] значение TEXT(' ')
415   Если (bIsWarning)
417     Вызывает UE_LOGF(LogWebSockets, Warning, "Lws(%ls): %ls", LwsLogLevelToString(Level), *ConvertedLogLine)
419   Иначе
421     Вызывает UE_LOGF(LogWebSockets, Verbose, "Lws(%ls): %ls", LwsLogLevelToString(Level), *ConvertedLogLine)
```

<a id="sym-1505634"></a>

## FLwsWebSocketsManager::StaticCallbackWrapper

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.cpp, строка 426 · function

```
int FLwsWebSocketsManager::StaticCallbackWrapper(lws * Connection,lws_callback_reasons Reason,void * UserData,void * Data,size_t Length)
```

AST · строки 426–430

```
428 Объявляет — FLwsWebSocketsManager& This = FLwsWebSocketsManager::Get();
429 Возвращает This.CallbackWrapper(Connection, Reason, UserData, Data, Length)
```

<a id="sym-1505635"></a>

## FLwsWebSocketsManager::CallbackWrapper

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.cpp, строка 432 · function

```
int FLwsWebSocketsManager::CallbackWrapper(lws * Connection,lws_callback_reasons Reason,void * UserData,void * Data,size_t Length)
```

AST · строки 432–478

```
434 Объявляет — FLwsWebSocket* Socket = static_cast<FLwsWebSocket*>(UserData);
436 Выбор ветви — switch (Reason)
438   Ветка LWS_CALLBACK_RECEIVE_PONG
439     Возвращает 0
440   Ветка препроцессора — #if WITH_SSL
441     Ветка LWS_CALLBACK_OPENSSL_LOAD_EXTRA_CLIENT_VERIFY_CERTS
442     Ветка LWS_CALLBACK_OPENSSL_LOAD_EXTRA_SERVER_VERIFY_CERTS
444       Вызывает FSslModule::Get().GetCertificateManager().AddCertificatesToSslContext(static_cast<SSL_CTX*>(UserData))
445       Возвращает 0
447     Ветка LWS_CALLBACK_OPENSSL_PERFORM_SERVER_CERT_VERIFICATION
450       Записывает в Socket значение static_cast<FLwsWebSocket*>(lws_wsi_user(Connection))
452       Записывает в Data значение UserData
455       Выходит из ближайшего цикла или switch — break;
458   Ветка LWS_CALLBACK_WSI_DESTROY
460     Вызывает SocketsDestroyedDuringService.Add(Socket)
461     Выходит из ближайшего цикла или switch — break;
463   Ветка LWS_CALLBACK_CLIENT_ESTABLISHED
464   Ветка LWS_CALLBACK_CLIENT_RECEIVE
465   Ветка LWS_CALLBACK_WS_PEER_INITIATED_CLOSE
466   Ветка LWS_CALLBACK_CLOSED
467   Ветка LWS_CALLBACK_CLIENT_CONNECTION_ERROR
468   Ветка LWS_CALLBACK_CLIENT_WRITEABLE
469   Ветка LWS_CALLBACK_SERVER_WRITEABLE
470   Ветка LWS_CALLBACK_CLIENT_APPEND_HANDSHAKE_HEADER
471     Выходит из ближайшего цикла или switch — break;
472   Ветка default
474     Возвращает 0
477 Возвращает Socket->LwsCallback(Connection, Reason, Data, Length)
```

<a id="sym-1505636"></a>

## FLwsWebSocketsManager::Tick

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.cpp, строка 480 · function

```
void FLwsWebSocketsManager::Tick()
```

AST · строки 480–517

```
482 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FLwsWebSocketsManager_Tick)
483 Вызывает LLM_SCOPE_BYTAG(WebSockets)
486 Объявляет — FLwsWebSocket* SocketToStart;
487 Цикл с условием — while (SocketsToStart.Dequeue(SocketToStart))
489   Если (LwsContext && SocketToStart->LwsThreadInitialize(*LwsContext))
491     Вызывает SocketsTickingOnThread.Add(SocketToStart)
493   Иначе
496     Если (!SocketsDestroyedDuringService.Contains(SocketToStart))
498       Вызывает SocketsToStop.Enqueue(SocketToStart)
503 Перебор — for (FLwsWebSocket* Socket : SocketsTickingOnThread)
505   Вызывает Socket->LwsThreadTick()
507 Если (LwsContext)
509   Вызывает lws_service(LwsContext, bPollService ? 0 : ServiceTimeoutMs)
511 Перебор — for (FLwsWebSocket* Socket : SocketsDestroyedDuringService)
513   Вызывает SocketsTickingOnThread.RemoveSwap(Socket)
514   Вызывает SocketsToStop.Enqueue(Socket)
516 Вызывает SocketsDestroyedDuringService.Empty()
```

<a id="sym-1505637"></a>

## FLwsWebSocketsManager::CreateWebSocket

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.cpp, строка 519 · function

```
TSharedRef<IWebSocket> FLwsWebSocketsManager::CreateWebSocket(const FString & Url,const TArray<FString> & Protocols,const TMap<FString,FString> & UpgradeHeaders)
```

AST · строки 519–533

```
521 Объявляет — FString UpgradeHeaderString;
522 Перебор — for (const auto& OneHeader : UpgradeHeaders)
524   Обновляет UpgradeHeaderString операцией += с FString::Printf(TEXT("%s: %s\r\n"), *OneHeader.Key, *OneHeader.Value)
528 Объявляет — int TextMessageMemoryLimit = 1024 * 1024;
529 Вызывает GConfig->GetInt(TEXT("WebSockets"), TEXT("TextMessageMemoryLimit"), TextMessageMemoryLimit, GEngineIni)
531 Объявляет — FLwsWebSocketRef Socket = MakeShared<FLwsWebSocket>(FLwsWebSocket::FPrivateToken{}, Url, Protocols, UpgradeHeaderString, TextMessageMemoryLimit);
532 Возвращает Socket
```

<a id="sym-1505638"></a>

## FLwsWebSocketsManager::StartProcessingWebSocket

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.cpp, строка 535 · function

```
void FLwsWebSocketsManager::StartProcessingWebSocket(FLwsWebSocket * Socket)
```

AST · строки 535–540

```
537 Вызывает Sockets.Emplace(Socket->AsShared())
538 Вызывает SocketsToStart.Enqueue(Socket)
539 Вызывает WakeService()
```

<a id="sym-1505639"></a>

## FLwsWebSocketsManager::WakeService

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.cpp, строка 542 · function

```
void FLwsWebSocketsManager::WakeService()
```

AST · строки 542–551

```
544 Если (bPollService)
546   Завершает вызов без значения
550 Вызывает lws_cancel_service(LwsContext)
```

<a id="sym-1505640"></a>

## FLwsWebSocketsManager::GameThreadTick

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.cpp, строка 553 · function

```
bool FLwsWebSocketsManager::GameThreadTick(float DeltaTime)
```

AST · строки 553–573

```
555 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FLwsWebSocketsManager_GameThreadTick)
557 Перебор — for (const FLwsWebSocketRef& Socket : Sockets)
559   Вызывает Socket->GameThreadTick()
562 Объявляет — FLwsWebSocket* Socket;
563 Цикл с условием — while (SocketsToStop.Dequeue(Socket))
566   Объявляет — TSharedRef<FLwsWebSocket> SocketRef(Socket->AsShared());
567   Вызывает Sockets.RemoveSwap(SocketRef)
569   Вызывает Socket->GameThreadFinalize()
572 Возвращает true
```

<a id="sym-1505641"></a>

## FLwsWebSocketsManager::FLwsWebSocketsManager

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.h, строка 36 · prototype

```
FLwsWebSocketsManager::FLwsWebSocketsManager()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505621)

Комментарий исходника

```
Default constructor
```

<a id="sym-1505642"></a>

## FLwsWebSocketsManager::Get

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.h, строка 38 · prototype

```
FLwsWebSocketsManager & FLwsWebSocketsManager::Get()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505622)

<a id="sym-1505643"></a>

## FLwsWebSocketsManager::StartProcessingWebSocket

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.h, строка 44 · prototype

```
void FLwsWebSocketsManager::StartProcessingWebSocket(FLwsWebSocket * Socket)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505638)

Комментарий исходника

```
Start processing a websocket on our thread.  Called by FLwsWebSocket on the game thread.
@param Socket websocket to process on our thread
```

<a id="sym-1505644"></a>

## FLwsWebSocketsManager::WakeService

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.h, строка 50 · prototype

```
void FLwsWebSocketsManager::WakeService()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505639)

Комментарий исходника

```
Trigger/Wake up the websocket thread to process new requests.
Note: This is a no-op if bPollService = true
```

<a id="sym-1505645"></a>

## FLwsWebSocketsManager::InitWebSockets

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.h, строка 53 · prototype

```
void FLwsWebSocketsManager::InitWebSockets(TArrayView<const FString> Protocols)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505624)

Комментарий исходника

```
IWebSocketsManager
```

<a id="sym-1505646"></a>

## FLwsWebSocketsManager::ShutdownWebSockets

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.h, строка 54 · prototype

```
void FLwsWebSocketsManager::ShutdownWebSockets()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505626)

<a id="sym-1505647"></a>

## FLwsWebSocketsManager::CreateWebSocket

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.h, строка 55 · prototype

```
TSharedRef<IWebSocket> FLwsWebSocketsManager::CreateWebSocket(const FString & Url,const TArray<FString> & Protocols,const TMap<FString,FString> & UpgradeHeaders)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505637)

<a id="sym-1505648"></a>

## FLwsWebSocketsManager::UpdateConfigs

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.h, строка 56 · prototype

```
void FLwsWebSocketsManager::UpdateConfigs()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505623)

<a id="sym-1505649"></a>

## FLwsWebSocketsManager::Init

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.h, строка 61 · prototype

```
bool FLwsWebSocketsManager::Init()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505627)

Комментарий исходника

```
~ Begin FRunnable Interface
```

<a id="sym-1505650"></a>

## FLwsWebSocketsManager::Run

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.h, строка 62 · prototype

```
uint32 FLwsWebSocketsManager::Run()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505628)

<a id="sym-1505651"></a>

## FLwsWebSocketsManager::Stop

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.h, строка 63 · prototype

```
void FLwsWebSocketsManager::Stop()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505629)

<a id="sym-1505652"></a>

## FLwsWebSocketsManager::Exit

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.h, строка 64 · prototype

```
void FLwsWebSocketsManager::Exit()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505630)

<a id="sym-1505653"></a>

## FLwsWebSocketsManager::GetSingleThreadInterface

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.h, строка 72 · function

```
class:FSingleThreadRunnable * FLwsWebSocketsManager::GetSingleThreadInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 72–72

```
72 Возвращает this
```

<a id="sym-1505654"></a>

## FLwsWebSocketsManager::Tick

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.h, строка 74 · prototype

```
void FLwsWebSocketsManager::Tick()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505636)

<a id="sym-1505655"></a>

## FLwsWebSocketsManager::GameThreadTick

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.h, строка 78 · prototype

```
bool FLwsWebSocketsManager::GameThreadTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505640)

Комментарий исходника

```
Game thread tick to flush events etc
```

<a id="sym-1505656"></a>

## FLwsWebSocketsManager::StaticCallbackWrapper

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.h, строка 80 · prototype

```
int FLwsWebSocketsManager::StaticCallbackWrapper(lws * Connection,lws_callback_reasons Reason,void * UserData,void * Data,size_t Length)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505634)

Комментарий исходника

```
Static callback on events for a libwebsockets connection
```

<a id="sym-1505657"></a>

## FLwsWebSocketsManager::CallbackWrapper

Source/Runtime/Online/WebSockets/Private/Lws/LwsWebSocketsManager.h, строка 82 · prototype

```
int FLwsWebSocketsManager::CallbackWrapper(lws * Connection,lws_callback_reasons Reason,void * UserData,void * Data,size_t Length)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505635)

Комментарий исходника

```
Callback on events for a libwebsockets connection
```

<a id="sym-1505658"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/WebSockets/Private/WebSocketsModule.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogWebSockets)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1505659"></a>

## IMPLEMENT_MODULE

Source/Runtime/Online/WebSockets/Private/WebSocketsModule.cpp, строка 15 · prototype

```
IMPLEMENT_MODULE(FWebSocketsModule,WebSockets)
```

[Одноимённые определения макроса](macros.md#macro-656)

Комментарий исходника

```
FWebSocketsModule
```

<a id="sym-1505660"></a>

## FWebSocketsModule::BuildUpgradeHeader

Source/Runtime/Online/WebSockets/Private/WebSocketsModule.cpp, строка 19 · function

```
FString FWebSocketsModule::BuildUpgradeHeader(const TMap<FString,FString> & Headers)
```

AST · строки 19–27

```
21 Объявляет — FString HeaderString;
22 Перебор — for (const auto& OneHeader : Headers)
24   Обновляет HeaderString операцией += с FString::Printf(TEXT("%s: %s\r\n"), *OneHeader.Key, *OneHeader.Value)
26 Возвращает HeaderString
```

<a id="sym-1505661"></a>

## FWebSocketsModule::StartupModule

Source/Runtime/Online/WebSockets/Private/WebSocketsModule.cpp, строка 29 · function

```
void FWebSocketsModule::StartupModule()
```

AST · строки 29–49

```
31 Записывает в Singleton значение this
33 Ветка препроцессора — #if WITH_WEBSOCKETS
35   Объявляет — TArray<FString> Protocols;
36   Вызывает GConfig->GetArray(TEXT("WebSockets"), TEXT("WebSocketsProtocols"), Protocols, GEngineIni)
37   Если (Protocols.IsEmpty())
39     Вызывает Protocols.Add(TEXT("ws"))
40     Вызывает Protocols.Add(TEXT("wss"))
43   Записывает в WebSocketsManager значение new FPlatformWebSocketsManager
44   Вызывает WebSocketsManager->InitWebSockets(Protocols)
47   Вызывает FCoreDelegates::TSOnConfigSectionsChanged().AddRaw(this, &FWebSocketsModule::OnConfigSectionsChanged)
```

<a id="sym-1505662"></a>

## FWebSocketsModule::ShutdownModule

Source/Runtime/Online/WebSockets/Private/WebSocketsModule.cpp, строка 51 · function

```
void FWebSocketsModule::ShutdownModule()
```

AST · строки 51–65

```
53 Ветка препроцессора — #if WITH_WEBSOCKETS
54   Вызывает FCoreDelegates::TSOnConfigSectionsChanged().RemoveAll(this)
56   Если (WebSocketsManager)
58     Вызывает WebSocketsManager->ShutdownWebSockets()
59     Операция — delete WebSocketsManager
60     Записывает в WebSocketsManager значение nullptr
64 Записывает в Singleton значение nullptr
```

<a id="sym-1505663"></a>

## FWebSocketsModule::OnConfigSectionsChanged

Source/Runtime/Online/WebSockets/Private/WebSocketsModule.cpp, строка 68 · function

```
void FWebSocketsModule::OnConfigSectionsChanged(const FString & IniFilename,const TSet<FString> & SectionNames)
```

AST · строки 68–74

```
70 Если (WebSocketsManager)
72   Вызывает WebSocketsManager->UpdateConfigs()
```

<a id="sym-1505664"></a>

## FWebSocketsModule::Get

Source/Runtime/Online/WebSockets/Private/WebSocketsModule.cpp, строка 77 · function

```
FWebSocketsModule & FWebSocketsModule::Get()
```

Границы Ctags · строки 77–86

```
79 Если (nullptr == Singleton)
81   Вызывает check(IsInGameThread())
82   Вызывает FModuleManager::LoadModuleChecked<FWebSocketsModule>("WebSockets")
84 Вызывает check(Singleton)
85 Возвращает *Singleton
```

<a id="sym-1505665"></a>

## FWebSocketsModule::CreateWebSocket

Source/Runtime/Online/WebSockets/Private/WebSocketsModule.cpp, строка 89 · function

```
TSharedRef<IWebSocket> FWebSocketsModule::CreateWebSocket(const FString & Url,const TArray<FString> & Protocols,const TMap<FString,FString> & UpgradeHeaders)
```

AST · строки 89–99

```
91 Вызывает check(WebSocketsManager)
93 Объявляет — TArray<FString> ProtocolsCopy = Protocols;
94 Вызывает ProtocolsCopy.RemoveAll([](const FString& Protocol){ return Protocol.IsEmpty(); })
95 Объявляет — TSharedRef<IWebSocket> WebSocket = WebSocketsManager->CreateWebSocket(Url, ProtocolsCopy, UpgradeHeaders);
96 Вызывает OnWebSocketCreated.Broadcast(WebSocket, Protocols, Url)
98 Возвращает WebSocket
```

<a id="sym-1505666"></a>

## FWebSocketsModule::CreateWebSocket::__anond28ffef00102

Source/Runtime/Online/WebSockets/Private/WebSocketsModule.cpp, строка 94 · function

```
FWebSocketsModule::CreateWebSocket::__anond28ffef00102(const FString& Protocol)
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — []
94 Возвращает Protocol.IsEmpty()
```

<a id="sym-1505667"></a>

## FWebSocketsModule::CreateWebSocket

Source/Runtime/Online/WebSockets/Private/WebSocketsModule.cpp, строка 101 · function

```
TSharedRef<IWebSocket> FWebSocketsModule::CreateWebSocket(const FString & Url,const FString & Protocol,const TMap<FString,FString> & UpgradeHeaders)
```

AST · строки 101–110

```
103 Объявляет — TArray<FString> Protocols;
104 Если (!Protocol.IsEmpty())
106   Вызывает Protocols.Add(Protocol)
109 Возвращает CreateWebSocket(Url, Protocols, UpgradeHeaders)
```

<a id="sym-1505668"></a>

## UE_WinHttpWebSocketStatusCallback

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 23 · function

```
void CALLBACK UE_WinHttpWebSocketStatusCallback(HINTERNET hInternet,DWORD_PTR dwContext,DWORD dwInternetStatus,LPVOID lpvStatusInformation,DWORD dwStatusInformationLength)
```

AST · строки 23–37

```
25 Объявляет — const EWinHttpCallbackStatus Status = static_cast<EWinHttpCallbackStatus>(dwInternetStatus);
26 Если (!IsValidStatus(Status))
28   Вызывает UE_LOGF(LogWinHttp, Warning, "WebSocket[%p]: Received unknown WinHttp Status %lu", reinterpret_cast<void*>(dwContext), dwInternetStatus)
29   Завершает вызов без значения
32 Если (dwContext)
34   Объявляет — FWinHttpConnectionWebSocket* const RequestContext = reinterpret_cast<FWinHttpConnectionWebSocket*>(dwContext);
35   Вызывает RequestContext->HandleWebSocketStatusCallback(hInternet, Status, lpvStatusInformation, dwStatusInformationLength)
```

<a id="sym-1505669"></a>

## FWinHttpConnectionWebSocket::CreateWebSocketConnection

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 40 · function

```
TSharedPtr<FWinHttpConnectionWebSocket,ESPMode::ThreadSafe> FWinHttpConnectionWebSocket::CreateWebSocketConnection(FWinHttpSession & InSession,const FString & InUrl,const TArray<FString> & InProtocols,const TMap<FString,FString> & InUpgradeHeaders)
```

AST · строки 40–85

```
46 Если (!InSession.IsValid())
48   Вызывает UE_LOGF(LogWinHttp, Warning, "Attempted to create a WinHttp WebSocket without an active session")
49   Возвращает nullptr
51 Если (InUrl.IsEmpty())
53   Вызывает UE_LOGF(LogWinHttp, Warning, "Attempted to create a WinHttp WebSocket with an empty url")
54   Возвращает nullptr
57 Объявляет — const bool bIsSecure = FGenericPlatformHttp::IsSecureProtocol(InUrl).Get(false);
58 Если (!bIsSecure && InSession.AreOnlySecureConnectionsAllowed())
60   Вызывает UE_LOGF(LogWinHttp, Warning, "Attempted to create an insecure WinHttp WebSocket which is disabled on this platform")
61   Возвращает nullptr
64 Объявляет — const FString Domain = FGenericPlatformHttp::GetUrlDomain(InUrl);
65 Если (Domain.IsEmpty())
67   Вызывает UE_LOGF(LogWinHttp, Warning, "Attempted to create a WinHttp WebSocket with an unset domain")
68   Возвращает nullptr
70 Объявляет — const FString PathAndQuery = FGenericPlatformHttp::GetUrlPath(InUrl, true, false);
71 Если (PathAndQuery.IsEmpty())
73   Вызывает UE_LOGF(LogWinHttp, Warning, "Attempted to create a WinHttp WebSocket with an unset path")
74   Возвращает nullptr
77 Объявляет — TOptional<uint16> Port = FGenericPlatformHttp::GetUrlPort(InUrl);
78 Объявляет — TSharedPtr<FWinHttpConnectionWebSocket, ESPMode::ThreadSafe> WebSocket = MakeShareable(new FWinHttpConnectionWebSocket(InSession, InUrl, bIsSecure, Domain, Port, PathAndQuery, InProtocols, InUpgradeHeaders));
79 Если (!WebSocket->IsValid())
81   Возвращает nullptr
84 Возвращает WebSocket
```

<a id="sym-1505670"></a>

## FWinHttpConnectionWebSocket::IsValid

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 87 · function

```
bool FWinHttpConnectionWebSocket::IsValid() const
```

AST · строки 87–90

```
89 Возвращает ConnectionHandle.IsValid() && (RequestHandle.IsValid() || WebSocketHandle.IsValid())
```

<a id="sym-1505671"></a>

## FWinHttpConnectionWebSocket::PumpMessages

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 92 · function

```
void FWinHttpConnectionWebSocket::PumpMessages()
```

AST · строки 92–179

```
94 Вызывает check(IsInGameThread())
97 Если (!bHasPendingDelegate)
99   Завершает вызов без значения
102 Объявляет — TSharedRef<IWinHttpConnection, ESPMode::ThreadSafe> LocalKeepAlive(AsShared());
104 Объявляет — const FScopeLock ScopeLock(&SyncObject);
105 Если (bRequestCancelled)
107   Завершает вызов без значения
111 Если (!WebSocketHandle.IsValid())
113   Вызывает FWinHttpConnectionHttp::PumpMessages()
117 Записывает в bHasPendingDelegate значение false
120 Если (bHasPendingConnectedEvent)
122   Записывает в bHasPendingConnectedEvent значение false
124   Вызывает OnConnectedHandler.ExecuteIfBound()
125   Если (bRequestCancelled)
127     Завершает вызов без значения
132 Если (!ReceieveMessageQueue.IsEmpty())
134   Объявляет — const int32 MaxMessagesPerPump = 10;
136   Объявляет — int32 MessageCount = 0;
137   Объявляет — FPendingWebSocketMessage Message;
138   Цикл с условием — while (ReceieveMessageQueue.Dequeue(Message) && MessageCount < MaxMessagesPerPump)
141     Вызывает OnMessageHandler.ExecuteIfBound(Message.MessageType, Message.Data)
142     Если (bRequestCancelled)
144       Завершает вызов без значения
147     Операция — ++MessageCount
152 Если (OnClosedHandler.IsBound())
154   Если (ReceivedCloseInfo.IsSet())
157     Вызывает OnClosedHandler.ExecuteIfBound(ReceivedCloseInfo.GetValue().Code, ReceivedCloseInfo.GetValue().Reason, SentCloseInfo.IsSet())
160     Вызывает OnClosedHandler.Unbind()
161     Если (bRequestCancelled)
163       Завершает вызов без значения
166   Иначе
166     Если (FinalState.IsSet())
169       Вызывает OnClosedHandler.ExecuteIfBound(UE_WEBSOCKET_CLOSE_APP_FAILURE, FString(), false)
172       Вызывает OnClosedHandler.Unbind()
173       Если (bRequestCancelled)
175         Завершает вызов без значения
```

<a id="sym-1505672"></a>

## FWinHttpConnectionWebSocket::PumpStates

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 181 · function

```
void FWinHttpConnectionWebSocket::PumpStates()
```

AST · строки 181–215

```
183 Объявляет — TSharedRef<IWinHttpConnection, ESPMode::ThreadSafe> LocalKeepAlive(AsShared());
185 Объявляет — const FScopeLock ScopeLock(&SyncObject);
186 Если (bRequestCancelled)
188   Завершает вызов без значения
192 Если (!WebSocketHandle.IsValid())
194   Вызывает FWinHttpConnectionHttp::PumpStates()
198 Если (WebSocketHandle.IsValid())
200   Объявляет — const int32 MaxMessagesPerPump = 5;
202   Если (!IsReadInProgress())
205     Вызывает ReadData(MaxMessagesPerPump)
208   Если (!IsWriteInProgress())
212     Вызывает WriteData(MaxMessagesPerPump)
```

<a id="sym-1505673"></a>

## FWinHttpConnectionWebSocket::SetWebSocketConnectedHandler

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 217 · function

```
void FWinHttpConnectionWebSocket::SetWebSocketConnectedHandler(FWinHttpConnectionWebSocketOnConnected && Handler)
```

AST · строки 217–221

```
219 Объявляет — FScopeLock StateLock(&SyncObject);
220 Записывает в OnConnectedHandler значение MoveTemp(Handler)
```

<a id="sym-1505674"></a>

## FWinHttpConnectionWebSocket::SetWebSocketMessageHandler

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 223 · function

```
void FWinHttpConnectionWebSocket::SetWebSocketMessageHandler(FWinHttpConnectionWebSocketOnMessage && Handler)
```

AST · строки 223–227

```
225 Объявляет — FScopeLock StateLock(&SyncObject);
226 Записывает в OnMessageHandler значение MoveTemp(Handler)
```

<a id="sym-1505675"></a>

## FWinHttpConnectionWebSocket::SetWebSocketClosedHandler

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 229 · function

```
void FWinHttpConnectionWebSocket::SetWebSocketClosedHandler(FWinHttpConnectionWebSocketOnClosed && Handler)
```

AST · строки 229–233

```
231 Объявляет — FScopeLock StateLock(&SyncObject);
232 Записывает в OnClosedHandler значение MoveTemp(Handler)
```

<a id="sym-1505676"></a>

## __anon4355dcfe0111::GetWebSocketMessageBufferType

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 237 · function

```
WINHTTP_WEB_SOCKET_BUFFER_TYPE __anon4355dcfe0111::GetWebSocketMessageBufferType(EWebSocketMessageType MessageType)
```

AST · строки 237–242

```
239 Возвращает MessageType == EWebSocketMessageType::Utf8 ? WINHTTP_WEB_SOCKET_UTF8_MESSAGE_BUFFER_TYPE : WINHTTP_WEB_SOCKET_BINARY_MESSAGE_BUFFER_TYPE
```

<a id="sym-1505677"></a>

## FWinHttpConnectionWebSocket::SendMessage

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 245 · function

```
bool FWinHttpConnectionWebSocket::SendMessage(EWebSocketMessageType MessageType,TArray<uint8> && Message)
```

AST · строки 245–277

```
247 Вызывает UE_LOGF(LogWinHttp, VeryVerbose, "WinHttp WebSocket[%p]: SendMessage MessageType=[%ls] MessageSize=[%d]", this, LexToString(MessageType), Message.Num())
249 Объявляет — FScopeLock StateLock(&SyncObject);
252 Если (!WebSocketHandle.IsValid())
254   Возвращает false
258 Если (SentCloseInfo.IsSet())
260   Возвращает false
264 Объявляет — TUniquePtr<FPendingWebSocketMessage> NewMessage = MakeUnique<FPendingWebSocketMessage>(MessageType, MoveTemp(Message));
267 Если (PendingMessage.IsValid() || bWebSocketWriteInProgress)
269   Возвращает SentMessagesQueue.Enqueue(MoveTemp(NewMessage))
273 Записывает в PendingMessage значение MoveTemp(NewMessage)
275 Вызывает WriteData(1)
276 Возвращает true
```

<a id="sym-1505678"></a>

## FWinHttpConnectionWebSocket::IsConnected

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 279 · function

```
bool FWinHttpConnectionWebSocket::IsConnected() const
```

AST · строки 279–283

```
281 Объявляет — FScopeLock StateLock(&SyncObject);
282 Возвращает WebSocketHandle.IsValid() && !FinalState.IsSet() && !SentCloseInfo.IsSet()
```

<a id="sym-1505679"></a>

## FWinHttpConnectionWebSocket::CloseConnection

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 285 · function

```
bool FWinHttpConnectionWebSocket::CloseConnection(const uint16 Code,const FString & Reason)
```

AST · строки 285–325

```
287 Вызывает UE_LOGF(LogWinHttp, Verbose, "WinHttp WebSocket[%p]: sending Close message to server. Code=[%d] Reason=[%ls]", this, static_cast<int32>(Code), *Reason)
289 Объявляет — FScopeLock StateLock(&SyncObject);
291 Если (!WebSocketHandle.IsValid())
293   Вызывает UE_LOGF(LogWinHttp, Warning, "WinHttp WebSocket[%p]: could not send close message to server, our WebSocket has already shutdown. Code=[%d] Reason=[%ls]", this, static_cast<int32>(Code), *Reason)
294   Возвращает false
298 Если (SentCloseInfo.IsSet())
300   Вызывает UE_LOGF(LogWinHttp, Warning, "WinHttp WebSocket[%p]: could not send close message to server, we have already sent a close message. Code=[%d] Reason=[%ls]", this, static_cast<int32>(Code), *Reason)
301   Возвращает false
304 Объявляет — PVOID Utf8Reason = nullptr;
305 Объявляет — DWORD Utf8ReasonLength = 0;
308 Объявляет — TOptional<FTCHARToUTF8> Converter;
309 Если (!Reason.IsEmpty())
311   Вызывает Converter.Emplace(*Reason, Reason.Len())
312   Записывает в Utf8Reason значение const_cast<ANSICHAR*>(Converter->Get())
313   Записывает в Utf8ReasonLength значение Converter->Length()
316 Объявляет — const DWORD ErrorCode = WinHttpWebSocketShutdown(WebSocketHandle.Get(), Code, Utf8Reason, Utf8ReasonLength);
317 Если (ErrorCode != NO_ERROR && ErrorCode != ERROR_IO_PENDING)
319   Вызывает FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketShutdownFailure(ErrorCode)
320   Возвращает false
323 Вызывает SentCloseInfo.Emplace(Code, Reason)
324 Возвращает true
```

<a id="sym-1505680"></a>

## FWinHttpConnectionWebSocket::FWinHttpConnectionWebSocket

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 327 · function

```
FWinHttpConnectionWebSocket::FWinHttpConnectionWebSocket(FWinHttpSession & InSession,const FString & InRequestUrl,const bool bInIsSecure,const FString & InDomain,const TOptional<uint16> InPort,const FString & InPathAndQuery,const TArray<FString> & InProtocols,const TMap<FString,FString> & InUpgradeHeaders)
```

AST · строки 327–361

```
336 Инициализирует — : FWinHttpConnectionHttp(InSession, FString("GET"), InRequestUrl, bInIsSecure, InDomain, InPort, InPathAndQuery, InUpgradeHeaders, nullptr)
338 Если (!FWinHttpConnectionHttp::IsValid())
340   Завершает вызов без значения
343 Операция — #pragma warning(push)
344 Операция — #pragma warning(disable : 6387) // Disable StaticAnalysis warning about lpBuffer being nullptr, it is required to be nullptr per the documentation
345 Объявляет — const bool bSetWebSocketUpgradeSuccess = WinHttpSetOption(RequestHandle.Get(), WINHTTP_OPTION_UPGRADE_TO_WEB_SOCKET, nullptr, 0);
346 Операция — #pragma warning(pop)
347 Если (!bSetWebSocketUpgradeSuccess)
349   Объявляет — const DWORD ErrorCode = GetLastError();
350   Вызывает FWinHttpErrorHelper::LogWinHttpSetOptionFailure(ErrorCode)
352   Вызывает RequestHandle.Reset()
353   Вызывает ConnectionHandle.Reset()
354   Завершает вызов без значения
357 Если (!InProtocols.IsEmpty())
359   Вызывает SetHeader(TEXT("Sec-WebSocket-Protocol"), FString::Join(InProtocols, TEXT(", ")))
```

<a id="sym-1505681"></a>

## FWinHttpConnectionWebSocket::IsReadInProgress

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 363 · function

```
bool FWinHttpConnectionWebSocket::IsReadInProgress() const
```

AST · строки 363–367

```
365 Объявляет — const FScopeLock ScopeLock(&SyncObject);
366 Возвращает bWebSocketReadInProgress
```

<a id="sym-1505682"></a>

## FWinHttpConnectionWebSocket::ReadData

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 369 · function

```
void FWinHttpConnectionWebSocket::ReadData(const int32 MaxMessagesToRead)
```

AST · строки 369–414

```
371 Объявляет — const FScopeLock ScopeLock(&SyncObject);
373 Если (bRequestCancelled)
375   Завершает вызов без значения
378 Если (!WebSocketHandle.IsValid())
380   Завершает вызов без значения
383 Вызывает check(!bWebSocketReadInProgress)
386 Вызывает ReceiveBuffer.SetNumUninitialized(ReceiveBufferBytesWritten + UE_WINHTTP_READ_BUFFER_BYTES, EAllowShrinking::No)
389 Объявляет — int32 MessagesRead = 0;
390 Цикл с условием — while (!bWebSocketReadInProgress && MessagesRead < MaxMessagesToRead)
392   Записывает в bWebSocketReadInProgress значение true
393   Операция — ++MessagesRead
396   Объявляет — PVOID BufferDestination = ReceiveBuffer.GetData() + ReceiveBufferBytesWritten;
397   Объявляет — DWORD BufferDestinationLength = ReceiveBuffer.Num() - ReceiveBufferBytesWritten;
399   Операция — #pragma warning(push)
400   Операция — #pragma warning(disable : 6387) // Disable StaticAnalysis warning about pdwBytesRead and peBufferType being nullptr, they are required to be nullptr as we are in async mode
401   Объявляет — const DWORD ErrorCode = WinHttpWebSocketReceive(WebSocketHandle.Get(), BufferDestination, BufferDestinationLength, nullptr, nullptr);
402   Операция — #pragma warning(pop)
403   Если (ErrorCode != NO_ERROR)
406     Записывает в bWebSocketReadInProgress значение false
408     Вызывает FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketReceiveFailure(ErrorCode)
411     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1505683"></a>

## FWinHttpConnectionWebSocket::IsWriteInProgress

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 416 · function

```
bool FWinHttpConnectionWebSocket::IsWriteInProgress() const
```

AST · строки 416–420

```
418 Объявляет — const FScopeLock ScopeLock(&SyncObject);
419 Возвращает bWebSocketWriteInProgress && PendingMessage.IsValid()
```

<a id="sym-1505684"></a>

## FWinHttpConnectionWebSocket::WriteData

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 422 · function

```
void FWinHttpConnectionWebSocket::WriteData(const int32 MaxMessagesToWrite)
```

AST · строки 422–481

```
424 Объявляет — const FScopeLock ScopeLock(&SyncObject);
426 Если (bRequestCancelled)
428   Завершает вызов без значения
432 Если (!WebSocketHandle.IsValid())
434   Завершает вызов без значения
438 Если (SentCloseInfo.IsSet())
440   Завершает вызов без значения
443 Вызывает check(!bWebSocketWriteInProgress)
446 Объявляет — int32 MessagesWritten = 0;
447 Цикл с условием — while (!bWebSocketWriteInProgress && MessagesWritten < MaxMessagesToWrite)
450   Если (PendingMessage.IsValid() || SentMessagesQueue.Dequeue(PendingMessage))
452     Вызывает check(PendingMessage.IsValid())
453     Операция — ++MessagesWritten
455     Записывает в bWebSocketWriteInProgress значение true
458     Объявляет — WINHTTP_WEB_SOCKET_BUFFER_TYPE MessageBufferType = GetWebSocketMessageBufferType(PendingMessage->MessageType);
459     Объявляет — const DWORD ErrorCode = WinHttpWebSocketSend(WebSocketHandle.Get(), MessageBufferType, PendingMessage->Data.GetData(), PendingMessage->Data.Num());
460     Если (ErrorCode != NO_ERROR)
462       Вызывает FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketSendFailure(ErrorCode)
464       Если (ErrorCode == ERROR_WINHTTP_TIMEOUT)
466         Вызывает ReceivedCloseInfo.Emplace(ErrorCode, FString("errors.com.epicgames.winhttp.timeout"))
468         Записывает в bHasPendingDelegate значение true
470       Записывает в bWebSocketWriteInProgress значение false
471       Вызывает PendingMessage.Reset()
472       Вызывает FinishRequest(EHttpRequestStatus::Failed)
473       Завершает вызов без значения
476   Иначе
478     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1505685"></a>

## FWinHttpConnectionWebSocket::HandleHeadersAvailable

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 483 · function

```
void FWinHttpConnectionWebSocket::HandleHeadersAvailable()
```

AST · строки 483–556

```
485 Вызывает UE_LOGF(LogWinHttp, VeryVerbose, "WinHttp WebSocket[%p]: Received Callback Status=[HEADERS_AVAILABLE]", this)
487 Объявляет — const FScopeLock ScopeLock(&SyncObject);
489 Если (bRequestCancelled)
491   Завершает вызов без значения
495 Объявляет — EHttpResponseCodes::Type WebSocketUpgradeResponseCode = EHttpResponseCodes::Unknown;
498 Объявляет — DWORD StatusCode = 0;
499 Объявляет — DWORD InfoLevel = WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER;
500 Объявляет — LPCWSTR HeaderName = WINHTTP_HEADER_NAME_BY_INDEX;
501 Объявляет — LPVOID BufferDestination = &StatusCode;
502 Объявляет — DWORD OutHeaderByteSize = sizeof(StatusCode);
503 Объявляет — LPDWORD OutHeaderIndex = WINHTTP_NO_HEADER_INDEX;
504 Если (!WinHttpQueryHeaders(RequestHandle.Get(), InfoLevel, HeaderName, BufferDestination, &OutHeaderByteSize, OutHeaderIndex))
507   Объявляет — const DWORD ErrorCode = GetLastError();
508   Вызывает FWinHttpErrorHelper::LogWinHttpQueryHeadersFailure(ErrorCode)
510   Вызывает FinishRequest(EHttpRequestStatus::Failed)
511   Завершает вызов без значения
513 Записывает в WebSocketUpgradeResponseCode значение static_cast<EHttpResponseCodes::Type>(StatusCode)
517 Если (WebSocketUpgradeResponseCode != EHttpResponseCodes::SwitchProtocol)
519   Вызывает UE_LOGF(LogWinHttp, Warning, "WinHttp WebSocket[%p]: Did not receive expected Switch Protocol response code, instead received %d", this, WebSocketUpgradeResponseCode)
520   Вызывает FinishRequest(EHttpRequestStatus::Failed)
521   Завершает вызов без значения
525 Объявляет — DWORD_PTR Context = reinterpret_cast<DWORD_PTR>(this);
526 Записывает в WebSocketHandle значение WinHttpWebSocketCompleteUpgrade(RequestHandle.Get(), Context)
527 Если (!WebSocketHandle.IsValid())
529   Объявляет — const DWORD ErrorCode = GetLastError();
530   Вызывает FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketCompleteUpgradeFailure(ErrorCode)
532   Вызывает UE_LOGF(LogWinHttp, Warning, "WinHttp WebSocket[%p]: Failed to complete WebSocket upgrade", this)
533   Вызывает FinishRequest(EHttpRequestStatus::Failed)
534   Завершает вызов без значения
538 Объявляет — const DWORD WebSocketNotifications = WINHTTP_CALLBACK_FLAG_READ_COMPLETE | WINHTTP_CALLBACK_FLAG_WRITE_COMPLETE | WINHTTP_CALLBACK_STATUS_CLOSE_COMPLETE | WINHTTP_CALLBACK_FLAG_REQUEST_ERROR | WINHTTP_CALLBACK_STATUS_HANDLE_CLOSING;
539 Если (WinHttpSetStatusCallback(WebSocketHandle.Get(), UE_WinHttpWebSocketStatusCallback, WebSocketNotifications, 0) == WINHTTP_INVALID_STATUS_CALLBACK)
541   Объявляет — const DWORD ErrorCode = GetLastError();
542   Вызывает FWinHttpErrorHelper::LogWinHttpSetStatusCallbackFailure(ErrorCode)
544   Вызывает UE_LOGF(LogWinHttp, Warning, "WinHttp WebSocket[%p]: Failed to to set WebSocket callback", this)
545   Вызывает FinishRequest(EHttpRequestStatus::Failed)
546   Завершает вызов без значения
551 Вызывает RequestHandle.Reset()
553 Записывает в bHasPendingConnectedEvent значение true
555 Записывает в bHasPendingDelegate значение true
```

<a id="sym-1505686"></a>

## FWinHttpConnectionWebSocket::HandleHandleClosing

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 558 · function

```
void FWinHttpConnectionWebSocket::HandleHandleClosing()
```

AST · строки 558–574

```
560 Вызывает UE_LOGF(LogWinHttp, VeryVerbose, "WinHttp WebSocket[%p]: Received Callback Status=[HANDLE_CLOSING]", this)
563 Объявляет — bool bShouldResetKeepAlive = false;
565 Объявляет — const FScopeLock ScopeLock(&SyncObject);
566 Записывает в bShouldResetKeepAlive значение !RequestHandle.IsValid() && !WebSocketHandle.IsValid()
569 Если (bShouldResetKeepAlive)
571   Вызывает KeepAlive.Reset()
```

<a id="sym-1505687"></a>

## FWinHttpConnectionWebSocket::FinishRequest

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 576 · function

```
bool FWinHttpConnectionWebSocket::FinishRequest(const EHttpRequestStatus::Type NewFinalState)
```

AST · строки 576–605

```
578 Объявляет — const FScopeLock ScopeLock(&SyncObject);
581 Если (WebSocketHandle.IsValid())
583   Если (!SentCloseInfo.IsSet())
585     Объявляет — const uint16 Code = NewFinalState == EHttpRequestStatus::Succeeded ? UE_WEBSOCKET_CLOSE_NORMAL_CLOSURE : UE_WEBSOCKET_CLOSE_APP_FAILURE;
589     Если (CloseConnection(Code, FString()))
591       Возвращает true
597 Если (!FWinHttpConnectionHttp::FinishRequest(NewFinalState))
599   Возвращает false
603 Вызывает WebSocketHandle.Reset()
604 Возвращает true
```

<a id="sym-1505688"></a>

## FWinHttpConnectionWebSocket::HandleWebSocketReadComplete

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 607 · function

```
void FWinHttpConnectionWebSocket::HandleWebSocketReadComplete(const uint32 BytesRead,const EWebSocketMessageType MessageType,const bool bIsFragment)
```

AST · строки 607–666

```
609 Вызывает UE_LOGF(LogWinHttp, VeryVerbose, "WinHttp WebSocket[%p]: Received Callback Status=[READ_COMPLETE] BytesRead=[%u] MessageType=[%ls] bIsFragment=[%d]", this, BytesRead, LexToString(MessageType), bIsFragment)
611 Объявляет — const FScopeLock ScopeLock(&SyncObject);
613 Если (bRequestCancelled)
615   Завершает вызов без значения
619 Вызывает check(bWebSocketReadInProgress)
622 Записывает в bWebSocketReadInProgress значение false
625 Если (ReceiveFragmentMessageType.IsSet())
627   Если (ReceiveFragmentMessageType.GetValue() != MessageType)
629     Вызывает UE_LOGF(LogWinHttp, Warning, "WinHttp WebSocket[%p]: Received message with mismatched data type. ExpectedMessageType=[%ls] ActualMessageType=[%ls]", this, LexToString(ReceiveFragmentMessageType.GetValue()), LexToString(MessageType))
631     Вызывает FinishRequest(EHttpRequestStatus::Failed)
632     Завершает вызов без значения
637 Вызывает check(BytesRead + ReceiveBufferBytesWritten <= static_cast<uint32>(ReceiveBuffer.Num()))
638 Обновляет ReceiveBufferBytesWritten операцией += с BytesRead
640 Если (bIsFragment)
643   Если (!ReceiveFragmentMessageType.IsSet())
645     Записывает в ReceiveFragmentMessageType значение MessageType
648 Иначе
650   Вызывает ReceiveFragmentMessageType.Reset()
653   Вызывает ReceiveBuffer.SetNumUninitialized(ReceiveBufferBytesWritten, EAllowShrinking::No)
655   Вызывает UE_LOGF(LogWinHttp, VeryVerbose, "WinHttp WebSocket[%p]: Received complete message MessageType=[%ls]", this, LexToString(MessageType))
656   Вызывает ReceieveMessageQueue.Enqueue(FPendingWebSocketMessage(MessageType, ReceiveBuffer))
658   Записывает в bHasPendingDelegate значение true
661   Записывает в ReceiveBufferBytesWritten значение 0
665 Вызывает ReceiveBuffer.SetNumUninitialized(ReceiveBufferBytesWritten + UE_WINHTTP_READ_BUFFER_BYTES, EAllowShrinking::No)
```

<a id="sym-1505689"></a>

## FWinHttpConnectionWebSocket::HandleWebSocketWriteComplete

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 668 · function

```
void FWinHttpConnectionWebSocket::HandleWebSocketWriteComplete(const uint32 BytesWritten,const EWebSocketMessageType MessageType)
```

AST · строки 668–686

```
670 Вызывает UE_LOGF(LogWinHttp, VeryVerbose, "WinHttp WebSocket[%p]: Received Callback Status=[WRITE_COMPLETE] BytesWritten=[%u] MessageType=[%ls]", this, BytesWritten, LexToString(MessageType))
672 Объявляет — const FScopeLock ScopeLock(&SyncObject);
674 Если (bRequestCancelled)
676   Завершает вызов без значения
680 Вызывает check(PendingMessage.IsValid())
681 Вызывает check(BytesWritten == PendingMessage->Data.Num())
682 Вызывает check(MessageType == PendingMessage->MessageType)
684 Вызывает PendingMessage.Reset()
685 Записывает в bWebSocketWriteInProgress значение false
```

<a id="sym-1505690"></a>

## FWinHttpConnectionWebSocket::HandleWebSocketCloseComplete

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 688 · function

```
void FWinHttpConnectionWebSocket::HandleWebSocketCloseComplete()
```

AST · строки 688–723

```
690 Вызывает UE_LOGF(LogWinHttp, VeryVerbose, "WinHttp WebSocket[%p]: Received Callback Status=[CLOSE_COMPLETE]", this)
692 Объявляет — const FScopeLock ScopeLock(&SyncObject);
694 Если (!WebSocketHandle.IsValid())
696   Завершает вызов без значения
699 Объявляет — USHORT CloseCode = 0u;
700 Объявляет — ANSICHAR CloseReasonBuffer[WINHTTP_WEB_SOCKET_MAX_CLOSE_REASON_LENGTH] = {0};
701 Объявляет — DWORD CloseReasonActualLength = 0u;
703 Объявляет — DWORD ErrorCode = WinHttpWebSocketQueryCloseStatus(WebSocketHandle.Get(), &CloseCode, &CloseReasonBuffer, sizeof(CloseReasonBuffer), &CloseReasonActualLength);
704 Если (ErrorCode != NO_ERROR)
706   Вызывает FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketQueryCloseStatusFailure(ErrorCode)
708   Вызывает FinishRequest(EHttpRequestStatus::Failed)
709   Завершает вызов без значения
712 Объявляет — FUTF8ToTCHAR Converter(CloseReasonBuffer, CloseReasonActualLength);
713 Объявляет — FString CloseReason = FString::ConstructFromPtrSize(Converter.Get(), Converter.Length());
715 Вызывает UE_LOGF(LogWinHttp, Verbose, "WinHttp WebSocket[%p]: Received Close message from the server. Code=[%d] Reason=[%ls]", this, static_cast<int32>(CloseCode), *CloseReason)
717 Вызывает ReceivedCloseInfo.Emplace(CloseCode, CloseReason)
718 Записывает в FinalState значение (CloseCode == UE_WEBSOCKET_CLOSE_NORMAL_CLOSURE) ? EHttpRequestStatus::Succeeded : EHttpRequestStatus::Failed
720 Записывает в bHasPendingDelegate значение true
722 Вызывает WebSocketHandle.Reset()
```

<a id="sym-1505691"></a>

## FWinHttpConnectionWebSocket::HandleWebSocketRequestError

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 725 · function

```
void FWinHttpConnectionWebSocket::HandleWebSocketRequestError(const int32 WebSocketOperationId,const uint32 ErrorCode)
```

AST · строки 725–758

```
727 Вызывает UE_LOGF(LogWinHttp, VeryVerbose, "WinHttp WebSocket[%p]: Received Callback Status=[REQUEST_ERROR] OperationId=[%d] ErrorCode=[0x%0.8X]", this, WebSocketOperationId, ErrorCode)
729 Объявляет — const FScopeLock ScopeLock(&SyncObject);
731 Если (!RequestHandle.IsValid())
734   Завершает вызов без значения
737 Объявляет — WINHTTP_WEB_SOCKET_OPERATION OperationId = static_cast<WINHTTP_WEB_SOCKET_OPERATION>(WebSocketOperationId);
738 Выбор ветви — switch (OperationId)
740   Ветка WINHTTP_WEB_SOCKET_SEND_OPERATION
741     Вызывает FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketSendFailure(ErrorCode)
742     Выходит из ближайшего цикла или switch — break;
743   Ветка WINHTTP_WEB_SOCKET_RECEIVE_OPERATION
744     Вызывает FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketReceiveFailure(ErrorCode)
745     Выходит из ближайшего цикла или switch — break;
746   Ветка WINHTTP_WEB_SOCKET_CLOSE_OPERATION
747     Вызывает FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketCloseFailure(ErrorCode)
748     Выходит из ближайшего цикла или switch — break;
749   Ветка WINHTTP_WEB_SOCKET_SHUTDOWN_OPERATION
750     Вызывает FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketShutdownFailure(ErrorCode)
751     Выходит из ближайшего цикла или switch — break;
752   Ветка default
753     Вызывает UE_LOGF(LogWinHttp, Error, "Unknown WebSocket API (%d) failed with error code 0x%0.8X", WebSocketOperationId, ErrorCode)
754     Выходит из ближайшего цикла или switch — break;
757 Вызывает FinishRequest(EHttpRequestStatus::Failed)
```

<a id="sym-1505692"></a>

## __anon4355dcfe0211::GetCompletionDataFromSocketStatus

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 762 · function

```
void __anon4355dcfe0211::GetCompletionDataFromSocketStatus(const WINHTTP_WEB_SOCKET_STATUS & SocketStatus,uint32 & BytesSent,EWebSocketMessageType & MessageType,bool & bIsFragment)
```

AST · строки 762–770

```
764 Записывает в BytesSent значение SocketStatus.dwBytesTransferred
766 Объявляет — const bool bIsUtf8 = (SocketStatus.eBufferType == WINHTTP_WEB_SOCKET_UTF8_FRAGMENT_BUFFER_TYPE || SocketStatus.eBufferType == WINHTTP_WEB_SOCKET_UTF8_MESSAGE_BUFFER_TYPE);
767 Записывает в MessageType значение bIsUtf8 ? EWebSocketMessageType::Utf8 : EWebSocketMessageType::Binary
769 Записывает в bIsFragment значение (SocketStatus.eBufferType == WINHTTP_WEB_SOCKET_BINARY_FRAGMENT_BUFFER_TYPE || SocketStatus.eBufferType == WINHTTP_WEB_SOCKET_UTF8_FRAGMENT_BUFFER_TYPE)
```

<a id="sym-1505693"></a>

## FWinHttpConnectionWebSocket::HandleWebSocketStatusCallback

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.cpp, строка 773 · function

```
void FWinHttpConnectionWebSocket::HandleWebSocketStatusCallback(HINTERNET ResourceHandle,EWinHttpCallbackStatus Status,void * StatusInformation,uint32 StatusInformationLength)
```

AST · строки 773–847

```
776 Объявляет — TSharedRef<IWinHttpConnection, ESPMode::ThreadSafe> LocalKeepAlive(AsShared());
778 Выбор ветви — switch (Status)
783   Ветка EWinHttpCallbackStatus::ReadComplete
785     Вызывает verify(StatusInformationLength == sizeof(WINHTTP_WEB_SOCKET_STATUS))
786     Вызывает verify(StatusInformation != nullptr)
787     Объявляет — const WINHTTP_WEB_SOCKET_STATUS* SocketStatus = reinterpret_cast<WINHTTP_WEB_SOCKET_STATUS*>(StatusInformation);
790     Если (SocketStatus->eBufferType == WINHTTP_WEB_SOCKET_CLOSE_BUFFER_TYPE)
792       Вызывает HandleWebSocketCloseComplete()
793       Завершает вызов без значения
796     Объявляет — uint32 BytesSent = 0;
797     Объявляет — EWebSocketMessageType MessageType = EWebSocketMessageType::Binary;
798     Объявляет — bool bIsFragment = false;
799     Вызывает GetCompletionDataFromSocketStatus(*SocketStatus, BytesSent, MessageType, bIsFragment)
801     Вызывает HandleWebSocketReadComplete(BytesSent, MessageType, bIsFragment)
802     Завершает вызов без значения
804   Ветка EWinHttpCallbackStatus::WriteComplete
806     Вызывает verify(StatusInformationLength == sizeof(WINHTTP_WEB_SOCKET_STATUS))
807     Вызывает verify(StatusInformation != nullptr)
808     Объявляет — const WINHTTP_WEB_SOCKET_STATUS* SocketStatus = reinterpret_cast<WINHTTP_WEB_SOCKET_STATUS*>(StatusInformation);
811     Если (SocketStatus->eBufferType == WINHTTP_WEB_SOCKET_CLOSE_BUFFER_TYPE)
813       Вызывает UE_LOGF(LogWinHttp, Error, "WinHttp WebSocket sent unexpected Close message")
814       Завершает вызов без значения
817     Объявляет — const uint32 BytesSent = SocketStatus->dwBytesTransferred;
818     Объявляет — const EWebSocketMessageType MessageType = SocketStatus->eBufferType == WINHTTP_WEB_SOCKET_UTF8_MESSAGE_BUFFER_TYPE ? EWebSocketMessageType::Utf8 : EWebSocketMessageType::Binary;
820     Вызывает HandleWebSocketWriteComplete(BytesSent, MessageType)
821     Завершает вызов без значения
823   Ветка EWinHttpCallbackStatus::CloseComplete
825     Вызывает HandleWebSocketCloseComplete()
826     Завершает вызов без значения
828   Ветка EWinHttpCallbackStatus::RequestError
830     Вызывает check(StatusInformationLength == sizeof(WINHTTP_WEB_SOCKET_ASYNC_RESULT))
831     Вызывает check(StatusInformation != nullptr)
833     Объявляет — WINHTTP_WEB_SOCKET_ASYNC_RESULT* WebSocketAsyncResult = static_cast<WINHTTP_WEB_SOCKET_ASYNC_RESULT*>(StatusInformation);
835     Объявляет — const int32 WebSocketOperationId = static_cast<int32>(WebSocketAsyncResult->Operation);
836     Объявляет — const uint32 ErrorCode = WebSocketAsyncResult->AsyncResult.dwError;
838     Вызывает HandleWebSocketRequestError(WebSocketOperationId, ErrorCode)
839     Завершает вызов без значения
841   Ветка EWinHttpCallbackStatus::HandleClosing
843     Вызывает HandleHandleClosing()
844     Завершает вызов без значения
```

<a id="sym-1505694"></a>

## DECLARE_DELEGATE

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 12 · prototype

```
DECLARE_DELEGATE(FWinHttpConnectionWebSocketOnConnected)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FWinHttpConnectionWebSocketOnConnected). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1505695"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 13 · prototype

```
DECLARE_DELEGATE_TwoParams(FWinHttpConnectionWebSocketOnMessage,EWebSocketMessageType,TArray<uint8> &)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FWinHttpConnectionWebSocketOnMessage,EWebSocketMessageType,TArray<uint8> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1505696"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 14 · prototype

```
DECLARE_DELEGATE_ThreeParams(FWinHttpConnectionWebSocketOnClosed,uint16,const FString &,bool)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FWinHttpConnectionWebSocketOnClosed,uint16,const FString &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1505697"></a>

## FWinHttpConnectionWebSocket::CreateWebSocketConnection

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 20 · prototype

```
TSharedPtr<FWinHttpConnectionWebSocket,ESPMode::ThreadSafe> FWinHttpConnectionWebSocket::CreateWebSocketConnection(FWinHttpSession & Session,const FString & RequestUrl,const TArray<FString> & Protocols,const TMap<FString,FString> & UpgradeHeaders)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505669)

<a id="sym-1505698"></a>

## FWinHttpConnectionWebSocket::~FWinHttpConnectionWebSocket

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 26 · prototype

```
FWinHttpConnectionWebSocket::~FWinHttpConnectionWebSocket()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1505699"></a>

## FWinHttpConnectionWebSocket::FWinHttpConnectionWebSocket

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 27 · prototype

```
FWinHttpConnectionWebSocket::FWinHttpConnectionWebSocket(const FWinHttpConnectionWebSocket & Other)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1505700"></a>

## FWinHttpConnectionWebSocket::FWinHttpConnectionWebSocket

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 28 · prototype

```
FWinHttpConnectionWebSocket::FWinHttpConnectionWebSocket(FWinHttpConnectionWebSocket && Other)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1505701"></a>

## FWinHttpConnectionWebSocket::operator =

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 29 · prototype

```
FWinHttpConnectionWebSocket & FWinHttpConnectionWebSocket::operator =(const FWinHttpConnectionWebSocket & Other)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1505702"></a>

## FWinHttpConnectionWebSocket::operator =

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 30 · prototype

```
FWinHttpConnectionWebSocket & FWinHttpConnectionWebSocket::operator =(FWinHttpConnectionWebSocket && Other)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1505703"></a>

## FWinHttpConnectionWebSocket::IsValid

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 33 · prototype

```
bool FWinHttpConnectionWebSocket::IsValid() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505670)

Комментарий исходника

```
~ Begin FWinHttpConnectionHttp Public Interface
```

<a id="sym-1505704"></a>

## FWinHttpConnectionWebSocket::PumpMessages

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 34 · prototype

```
void FWinHttpConnectionWebSocket::PumpMessages()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505671)

<a id="sym-1505705"></a>

## FWinHttpConnectionWebSocket::PumpStates

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 35 · prototype

```
void FWinHttpConnectionWebSocket::PumpStates()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505672)

<a id="sym-1505706"></a>

## FWinHttpConnectionWebSocket::SetWebSocketConnectedHandler

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 40 · prototype

```
void FWinHttpConnectionWebSocket::SetWebSocketConnectedHandler(FWinHttpConnectionWebSocketOnConnected && Handler)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505673)

<a id="sym-1505707"></a>

## FWinHttpConnectionWebSocket::SetWebSocketMessageHandler

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 41 · prototype

```
void FWinHttpConnectionWebSocket::SetWebSocketMessageHandler(FWinHttpConnectionWebSocketOnMessage && Handler)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505674)

<a id="sym-1505708"></a>

## FWinHttpConnectionWebSocket::SetWebSocketClosedHandler

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 42 · prototype

```
void FWinHttpConnectionWebSocket::SetWebSocketClosedHandler(FWinHttpConnectionWebSocketOnClosed && Handler)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505675)

<a id="sym-1505709"></a>

## FWinHttpConnectionWebSocket::IsConnected

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 51 · prototype

```
bool FWinHttpConnectionWebSocket::IsConnected() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505678)

Комментарий исходника

```
Check if our connection has been fully established. If this returns true, it's safe to start sending messages.

@return True if our connection is active and fully established, false otherwise
```

<a id="sym-1505710"></a>

## FWinHttpConnectionWebSocket::SendMessage

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 61 · prototype

```
bool FWinHttpConnectionWebSocket::SendMessage(EWebSocketMessageType MessageType,TArray<uint8> && Message)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505677)

Комментарий исходника

```
Sends a websocket message if we are in a connected state. Delivery is not gaurenteed even if this returns true.

@param MessageType The type of message being sent
@param Message The message to send to the peer
```

<a id="sym-1505711"></a>

## FWinHttpConnectionWebSocket::CloseConnection

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 69 · prototype

```
bool FWinHttpConnectionWebSocket::CloseConnection(const uint16 Code,const FString & Reason)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505679)

Комментарий исходника

```
Gracefully request the connection to close with the provided code and reason.

@param Code The close code to send to the server
@param Reason The reason we are closing
```

<a id="sym-1505712"></a>

## FWinHttpConnectionWebSocket::FWinHttpConnectionWebSocket

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 72 · prototype

```
FWinHttpConnectionWebSocket::FWinHttpConnectionWebSocket(FWinHttpSession & Session,const FString & RequestUrl,const bool bIsSecure,const FString & Domain,const TOptional<uint16> Port,const FString & PathAndQuery,const TArray<FString> & Protocols,const TMap<FString,FString> & UpgradeHeaders)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505680)

<a id="sym-1505713"></a>

## FWinHttpConnectionWebSocket::IsReadInProgress

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 82 · prototype

```
bool FWinHttpConnectionWebSocket::IsReadInProgress() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505681)

<a id="sym-1505714"></a>

## FWinHttpConnectionWebSocket::ReadData

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 83 · prototype

```
void FWinHttpConnectionWebSocket::ReadData(const int32 MaxMessagesToRead)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505682)

<a id="sym-1505715"></a>

## FWinHttpConnectionWebSocket::IsWriteInProgress

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 84 · prototype

```
bool FWinHttpConnectionWebSocket::IsWriteInProgress() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505683)

<a id="sym-1505716"></a>

## FWinHttpConnectionWebSocket::WriteData

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 85 · prototype

```
void FWinHttpConnectionWebSocket::WriteData(const int32 MaxMessagesToWrite)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505684)

<a id="sym-1505717"></a>

## FWinHttpConnectionWebSocket::FinishRequest

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 88 · prototype

```
bool FWinHttpConnectionWebSocket::FinishRequest(const EHttpRequestStatus::Type FinalState)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505687)

Комментарий исходника

```
~ Begin FWinHttpConnectionHttp Protected Interface
```

<a id="sym-1505718"></a>

## FWinHttpConnectionWebSocket::HandleHeadersAvailable

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 89 · prototype

```
void FWinHttpConnectionWebSocket::HandleHeadersAvailable()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505685)

<a id="sym-1505719"></a>

## FWinHttpConnectionWebSocket::HandleHandleClosing

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 90 · prototype

```
void FWinHttpConnectionWebSocket::HandleHandleClosing()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505686)

<a id="sym-1505720"></a>

## FWinHttpConnectionWebSocket::HandleWebSocketReadComplete

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 94 · prototype

```
void FWinHttpConnectionWebSocket::HandleWebSocketReadComplete(const uint32 BytesRead,const EWebSocketMessageType MessageType,const bool bIsFragment)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505688)

Комментарий исходника

```
Async Events
```

<a id="sym-1505721"></a>

## FWinHttpConnectionWebSocket::HandleWebSocketWriteComplete

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 95 · prototype

```
void FWinHttpConnectionWebSocket::HandleWebSocketWriteComplete(const uint32 BytesWritten,const EWebSocketMessageType MessageType)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505689)

<a id="sym-1505722"></a>

## FWinHttpConnectionWebSocket::HandleWebSocketCloseComplete

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 96 · prototype

```
void FWinHttpConnectionWebSocket::HandleWebSocketCloseComplete()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505690)

<a id="sym-1505723"></a>

## FWinHttpConnectionWebSocket::HandleWebSocketRequestError

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 97 · prototype

```
void FWinHttpConnectionWebSocket::HandleWebSocketRequestError(const int32 WebSocketOperationId,const uint32 ErrorCode)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505691)

<a id="sym-1505724"></a>

## FWinHttpConnectionWebSocket::HandleWebSocketStatusCallback

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpConnectionWebSocket.h, строка 114 · prototype

```
void FWinHttpConnectionWebSocket::HandleWebSocketStatusCallback(HINTERNET ResourceHandle,EWinHttpCallbackStatus Status,void * StatusInformation,uint32 StatusInformationLength)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505693)

Комментарий исходника

```
Handle receiving WebSocket status callbacks from WinHttp

@param ResourceHandle The handle of the resource which generated this Status
@param InternetStatus The event that is being triggered
@param StatusInformation Pointer to optional data for this event, if there is any
@param StatusInformationLength The length of data available to read in StatusInformation or 0 if not used
```

<a id="sym-1505725"></a>

## FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketCompleteUpgradeFailure

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpWebSocketErrorHelper.cpp, строка 10 · function

```
void FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketCompleteUpgradeFailure(const uint32 ErrorCode)
```

AST · строки 10–15

```
14 Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWebSocketCompleteUpgrade failed due to an unknown error (%u)", ErrorCode)
```

<a id="sym-1505726"></a>

## FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketReceiveFailure

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpWebSocketErrorHelper.cpp, строка 17 · function

```
void FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketReceiveFailure(const uint32 ErrorCode)
```

AST · строки 17–37

```
19 Выбор ветви — switch (ErrorCode)
21   Ветка ERROR_INVALID_OPERATION
22     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWebSocketReceive failed due to receive data due to a pending close or send operation, or the receive channel has already been closed")
23     Выходит из ближайшего цикла или switch — break;
24   Ветка ERROR_INVALID_PARAMETER
25     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWebSocketReceive failed due to an invalid parameter")
26     Выходит из ближайшего цикла или switch — break;
27   Ветка ERROR_WINHTTP_INVALID_SERVER_RESPONSE
28     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWebSocketReceive failed due to an internal error")
29     Выходит из ближайшего цикла или switch — break;
30   Ветка ERROR_WINHTTP_OPERATION_CANCELLED
31     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWebSocketReceive failed due to an internal error")
32     Выходит из ближайшего цикла или switch — break;
33   Ветка default
34     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWebSocketReceive failed due to an unknown error (%u)", ErrorCode)
35     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1505727"></a>

## FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketSendFailure

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpWebSocketErrorHelper.cpp, строка 39 · function

```
void FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketSendFailure(const uint32 ErrorCode)
```

AST · строки 39–56

```
41 Выбор ветви — switch (ErrorCode)
43   Ветка ERROR_INVALID_OPERATION
44     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWebSocketSend failed due to a pending send or close operation, or the send channel has already been closed")
45     Выходит из ближайшего цикла или switch — break;
46   Ветка ERROR_INVALID_PARAMETER
47     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWebSocketSend failed due to an invalid parameter")
48     Выходит из ближайшего цикла или switch — break;
49   Ветка ERROR_WINHTTP_TIMEOUT
50     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWebSocketSend failed due to a timeout")
51     Выходит из ближайшего цикла или switch — break;
52   Ветка default
53     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWebSocketSend failed due to an unknown error (%u)", ErrorCode)
54     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1505728"></a>

## FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketCloseFailure

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpWebSocketErrorHelper.cpp, строка 58 · function

```
void FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketCloseFailure(const uint32 ErrorCode)
```

AST · строки 58–75

```
60 Выбор ветви — switch (ErrorCode)
62   Ветка ERROR_INVALID_OPERATION
63     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWebSocketClose failed due to a pending send or close operation")
64     Выходит из ближайшего цикла или switch — break;
65   Ветка ERROR_INVALID_PARAMETER
66     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWebSocketClose failed due to an invalid parameter")
67     Выходит из ближайшего цикла или switch — break;
68   Ветка ERROR_WINHTTP_INVALID_SERVER_RESPONSE
69     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWebSocketClose failed due to an invalid message from the server")
70     Выходит из ближайшего цикла или switch — break;
71   Ветка default
72     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWebSocketClose failed due to an unknown error (%u)", ErrorCode)
73     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1505729"></a>

## FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketShutdownFailure

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpWebSocketErrorHelper.cpp, строка 77 · function

```
void FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketShutdownFailure(const uint32 ErrorCode)
```

AST · строки 77–91

```
79 Выбор ветви — switch (ErrorCode)
81   Ветка ERROR_IO_PENDING
82     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWebSocketShutdown will complete asynchronously")
83     Выходит из ближайшего цикла или switch — break;
84   Ветка ERROR_WINHTTP_TIMEOUT
85     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWebSocketShutdown failed due to a timeout")
86     Выходит из ближайшего цикла или switch — break;
87   Ветка default
88     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWebSocketShutdown failed due to an unknown error (%u)", ErrorCode)
89     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1505730"></a>

## FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketQueryCloseStatusFailure

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpWebSocketErrorHelper.cpp, строка 93 · function

```
void FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketQueryCloseStatusFailure(const uint32 ErrorCode)
```

AST · строки 93–110

```
95 Выбор ветви — switch (ErrorCode)
97   Ветка ERROR_INSUFFICIENT_BUFFER
98     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWebSocketQueryCloseStatus failed as the error response did not fit into the provided buffer")
99     Выходит из ближайшего цикла или switch — break;
100   Ветка ERROR_INVALID_OPERATION
101     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWebSocketQueryCloseStatus failed as a close frame has not been received yet")
102     Выходит из ближайшего цикла или switch — break;
103   Ветка ERROR_INVALID_PARAMETER
104     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWebSocketQueryCloseStatus failed due to an invalid parameter")
105     Выходит из ближайшего цикла или switch — break;
106   Ветка default
107     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWebSocketQueryCloseStatus failed due an unknown error (%u)", ErrorCode)
108     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1505731"></a>

## FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketCompleteUpgradeFailure

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpWebSocketErrorHelper.h, строка 17 · prototype

```
void FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketCompleteUpgradeFailure(const uint32 ErrorCode)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505725)

Комментарий исходника

```
Log that an WinHttpWebSocketCompleteUpgrade call failed with the specified ErrorCode

@param ErrorCode The error that occured
```

<a id="sym-1505732"></a>

## FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketReceiveFailure

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpWebSocketErrorHelper.h, строка 24 · prototype

```
void FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketReceiveFailure(const uint32 ErrorCode)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505726)

Комментарий исходника

```
Log that an WinHttpWebSocketReceive call failed with the specified ErrorCode

@param ErrorCode The error that occured
```

<a id="sym-1505733"></a>

## FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketSendFailure

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpWebSocketErrorHelper.h, строка 31 · prototype

```
void FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketSendFailure(const uint32 ErrorCode)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505727)

Комментарий исходника

```
Log that an WinHttpWebSocketSend call failed with the specified ErrorCode

@param ErrorCode The error that occured
```

<a id="sym-1505734"></a>

## FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketCloseFailure

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpWebSocketErrorHelper.h, строка 38 · prototype

```
void FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketCloseFailure(const uint32 ErrorCode)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505728)

Комментарий исходника

```
Log that an WinHttpWebSocketClose call failed with the specified ErrorCode

@param ErrorCode The error that occured
```

<a id="sym-1505735"></a>

## FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketShutdownFailure

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpWebSocketErrorHelper.h, строка 45 · prototype

```
void FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketShutdownFailure(const uint32 ErrorCode)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505729)

Комментарий исходника

```
Log that an WinHttpWebSocketShutdown call failed with the specified ErrorCode

@param ErrorCode The error that occured
```

<a id="sym-1505736"></a>

## FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketQueryCloseStatusFailure

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpWebSocketErrorHelper.h, строка 52 · prototype

```
void FWinHttpWebSocketErrorHelper::LogWinHttpWebSocketQueryCloseStatusFailure(const uint32 ErrorCode)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505730)

Комментарий исходника

```
Log that an WinHttpWebSocketQueryCloseStatus call failed with the specified ErrorCode

@param ErrorCode The error that occured
```

<a id="sym-1505737"></a>

## FWinHttpWebSocketErrorHelper::FWinHttpWebSocketErrorHelper

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpWebSocketErrorHelper.h, строка 56 · prototype

```
FWinHttpWebSocketErrorHelper::FWinHttpWebSocketErrorHelper()
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1505738"></a>

## LexToString

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpWebSocketTypes.cpp, строка 7 · function

```
const TCHAR * LexToString(const EWebSocketMessageType MessageType)
```

AST · строки 7–19

```
9 Выбор ветви — switch (MessageType)
11   Ветка EWebSocketMessageType::Binary
12     Возвращает TEXT("Binary")
13   Ветка EWebSocketMessageType::Utf8
14     Возвращает TEXT("Utf8")
17 Вызывает checkNoEntry()
18 Возвращает TEXT("")
```

<a id="sym-1505739"></a>

## FPendingWebSocketMessage::FPendingWebSocketMessage

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpWebSocketTypes.cpp, строка 21 · function

```
FPendingWebSocketMessage::FPendingWebSocketMessage(EWebSocketMessageType InMessageType,TArray<uint8> && InData)
```

AST · строки 21–25

```
22 Инициализирует — : MessageType(InMessageType) , Data(MoveTemp(InData))
24 Пустое тело функции.
```

<a id="sym-1505740"></a>

## FPendingWebSocketMessage::FPendingWebSocketMessage

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpWebSocketTypes.cpp, строка 26 · function

```
FPendingWebSocketMessage::FPendingWebSocketMessage(EWebSocketMessageType InMessageType,const TArray<uint8> & InData)
```

AST · строки 26–30

```
27 Инициализирует — : MessageType(InMessageType) , Data(InData)
29 Пустое тело функции.
```

<a id="sym-1505741"></a>

## FWebSocketCloseInfo::FWebSocketCloseInfo

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpWebSocketTypes.cpp, строка 32 · function

```
FWebSocketCloseInfo::FWebSocketCloseInfo(uint16 InCode,FString && InReason)
```

AST · строки 32–36

```
33 Инициализирует — : Code(InCode) , Reason(MoveTemp(InReason))
35 Пустое тело функции.
```

<a id="sym-1505742"></a>

## FWebSocketCloseInfo::FWebSocketCloseInfo

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpWebSocketTypes.cpp, строка 38 · function

```
FWebSocketCloseInfo::FWebSocketCloseInfo(uint16 InCode,const FString & InReason)
```

AST · строки 38–42

```
39 Инициализирует — : Code(InCode) , Reason(InReason)
41 Пустое тело функции.
```

<a id="sym-1505743"></a>

## LexToString

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpWebSocketTypes.h, строка 26 · prototype

```
const TCHAR * LexToString(const EWebSocketMessageType MessageType)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505738)

Комментарий исходника

```
Convert a WebSocketMessageType into a string for logging
```

<a id="sym-1505744"></a>

## FPendingWebSocketMessage::FPendingWebSocketMessage

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpWebSocketTypes.h, строка 33 · prototype

```
FPendingWebSocketMessage::FPendingWebSocketMessage()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1505745"></a>

## FPendingWebSocketMessage::FPendingWebSocketMessage

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpWebSocketTypes.h, строка 34 · prototype

```
FPendingWebSocketMessage::FPendingWebSocketMessage(EWebSocketMessageType InMessageType,TArray<uint8> && InData)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505739)

<a id="sym-1505746"></a>

## FPendingWebSocketMessage::FPendingWebSocketMessage

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpWebSocketTypes.h, строка 35 · prototype

```
FPendingWebSocketMessage::FPendingWebSocketMessage(EWebSocketMessageType InMessageType,const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505740)

<a id="sym-1505747"></a>

## FWebSocketCloseInfo::FWebSocketCloseInfo

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpWebSocketTypes.h, строка 49 · prototype

```
FWebSocketCloseInfo::FWebSocketCloseInfo(uint16 InCode,FString && InReason)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505741)

<a id="sym-1505748"></a>

## FWebSocketCloseInfo::FWebSocketCloseInfo

Source/Runtime/Online/WebSockets/Private/WinHttp/Support/WinHttpWebSocketTypes.h, строка 50 · prototype

```
FWebSocketCloseInfo::FWebSocketCloseInfo(uint16 InCode,const FString & InReason)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505742)

<a id="sym-1505749"></a>

## LexToString

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.cpp, строка 16 · function

```
const TCHAR * LexToString(const EWebSocketConnectionState State)
```

AST · строки 16–36

```
18 Выбор ветви — switch (State)
20   Ветка EWebSocketConnectionState::NotStarted
21     Возвращает TEXT("NotStarted")
22   Ветка EWebSocketConnectionState::Connecting
23     Возвращает TEXT("Connecting")
24   Ветка EWebSocketConnectionState::Connected
25     Возвращает TEXT("Connected")
26   Ветка EWebSocketConnectionState::FailedToConnect
27     Возвращает TEXT("FailedToConnect")
28   Ветка EWebSocketConnectionState::Disconnected
29     Возвращает TEXT("Disconnected")
30   Ветка EWebSocketConnectionState::Closed
31     Возвращает TEXT("Closed")
34 Вызывает checkNoEntry()
35 Возвращает TEXT("")
```

<a id="sym-1505750"></a>

## FWinHttpWebSocket::FWinHttpWebSocket

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.cpp, строка 38 · function

```
FWinHttpWebSocket::FWinHttpWebSocket(const FString & InUrl,const TArray<FString> & InProtocols,const TMap<FString,FString> & InUpgradeHeaders)
```

AST · строки 38–43

```
39 Инициализирует — : Url(InUrl) , Protocols(InProtocols) , UpgradeHeaders(InUpgradeHeaders)
42 Пустое тело функции.
```

<a id="sym-1505751"></a>

## FWinHttpWebSocket::~FWinHttpWebSocket

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.cpp, строка 45 · function

```
FWinHttpWebSocket::~FWinHttpWebSocket()
```

AST · строки 45–56

```
47 Если (WebSocket.IsValid())
49   Если (WebSocket->IsValid())
51     Вызывает Close(UE_WEBSOCKET_CLOSE_NORMAL_CLOSURE, FString())
54   Вызывает WebSocket.Reset()
```

<a id="sym-1505752"></a>

## FWinHttpWebSocket::Connect

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.cpp, строка 58 · function

```
void FWinHttpWebSocket::Connect()
```

AST · строки 58–99

```
60 Если (State == EWebSocketConnectionState::Connecting || State == EWebSocketConnectionState::Connected)
64   Вызывает UE_LOGF(LogWebSockets, Verbose, "WinHttp WebSocket[%p]: Attempted to connect while in the %ls state.", this, LexToString(State))
65   Завершает вызов без значения
68 Записывает в State значение EWebSocketConnectionState::Connecting
71 Объявляет — bool bDisableDomainAllowlist = false;
72 Вызывает GConfig->GetBool(TEXT("WinHttpWebSocket"), TEXT("bDisableDomainAllowlist"), bDisableDomainAllowlist, GEngineIni)
73 Если (!bDisableDomainAllowlist)
75   Объявляет — UE::Core::FURLRequestFilter DomainFilter(TEXT("Online.HttpManager"), GEngineIni);
76   Если (!DomainFilter.IsRequestAllowed(Url))
78     Вызывает UE_LOGF(LogWebSockets, Warning, "WinHttp WebSocket[%p]: %ls is not in the allowed list, refusing to connect.", this, *Url)
79     Вызывает HandleCloseComplete(EWebSocketConnectionState::FailedToConnect, UE_WEBSOCKET_CLOSE_APP_FAILURE, FString("Invalid Domain"))
80     Завершает вызов без значения
83 Иначе
85   Вызывает UE_LOGF(LogWebSockets, Log, "WinHttp WebSocket[%p]: Domain allowed list has been disabled by config.", this)
88 Объявляет — FWinHttpHttpManager* Manager = FWinHttpHttpManager::GetManager();
89 Если (!Manager)
91   Вызывает UE_LOGF(LogWebSockets, Warning, "WinHttp WebSocket[%p]: WinHttp Manager shutdown", this)
93   Вызывает HandleCloseComplete(EWebSocketConnectionState::FailedToConnect, UE_WEBSOCKET_CLOSE_APP_FAILURE, FString("WinHttp Manager shutdown"))
94   Завершает вызов без значения
97 Записывает в bSessionCreationInProgress значение true
98 Вызывает Manager->QuerySessionForUrl(Url, FWinHttpQuerySessionComplete::CreateSP(AsShared(), &FWinHttpWebSocket::HandleSessionCreated))
```

<a id="sym-1505753"></a>

## FWinHttpWebSocket::Close

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.cpp, строка 101 · function

```
void FWinHttpWebSocket::Close(const int32 Code,const FString & Reason)
```

AST · строки 101–147

```
103 Выбор ветви — switch (State)
105   Ветка EWebSocketConnectionState::NotStarted
106   Ветка EWebSocketConnectionState::FailedToConnect
107   Ветка EWebSocketConnectionState::Disconnected
108   Ветка EWebSocketConnectionState::Closed
111     Вызывает UE_LOGF(LogWebSockets, Verbose, "WinHttp WebSocket[%p]: Close socket while in %ls state, ignoring", this, LexToString(State))
112     Завершает вызов без значения
114   Ветка EWebSocketConnectionState::Connecting
115   Ветка EWebSocketConnectionState::Connected
117     Если (bCloseRequested)
120       Вызывает UE_LOGF(LogWebSockets, Verbose, "WinHttp WebSocket[%p]: Call to close while another close was in progress.", this)
121       Завершает вызов без значения
124     Записывает в bCloseRequested значение true
126     Если (WebSocket.IsValid())
129       Если (!WebSocket->CloseConnection(Code, Reason))
132         Вызывает WebSocket->CancelRequest()
135     Иначе
138       Записывает в QueuedCloseCode значение Code
139       Записывает в QueuedCloseReason значение Reason
141     Завершает вызов без значения
146 Вызывает checkNoEntry()
```

<a id="sym-1505754"></a>

## FWinHttpWebSocket::IsConnected

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.cpp, строка 149 · function

```
bool FWinHttpWebSocket::IsConnected()
```

AST · строки 149–152

```
151 Возвращает WebSocket.IsValid() && WebSocket->IsConnected() && State == EWebSocketConnectionState::Connected
```

<a id="sym-1505755"></a>

## FWinHttpWebSocket::Send

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.cpp, строка 154 · function

```
void FWinHttpWebSocket::Send(const FString & Data)
```

AST · строки 154–172

```
156 Если (!IsConnected())
158   Вызывает UE_LOGF(LogWebSockets, Warning, "WinHttp WebSocket[%p]: Failed to send message, we are not connected", this)
159   Завершает вызов без значения
163 Объявляет — FTCHARToUTF8 Utf8Data(*Data, Data.Len());
166 Объявляет — TArray<uint8> Message(reinterpret_cast<const uint8*>(Utf8Data.Get()), Utf8Data.Length());
167 Объявляет — const EWebSocketMessageType MessageType = EWebSocketMessageType::Utf8;
168 Вызывает WebSocket->SendMessage(MessageType, MoveTemp(Message))
170 Объявляет — TSharedRef<FWinHttpWebSocket> KeepAlive = AsShared();
171 Вызывает OnMessageSent().Broadcast(Data)
```

<a id="sym-1505756"></a>

## FWinHttpWebSocket::Send

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.cpp, строка 174 · function

```
void FWinHttpWebSocket::Send(const void * Data,SIZE_T Size,bool bIsBinary)
```

AST · строки 174–186

```
176 Если (!IsConnected())
178   Вызывает UE_LOGF(LogWebSockets, Warning, "WinHttp WebSocket[%p]: Failed to send message, we are not connected", this)
179   Завершает вызов без значения
182 Объявляет — TArray<uint8> Message(static_cast<const uint8*>(Data), Size);
183 Объявляет — EWebSocketMessageType MessageType = bIsBinary ? EWebSocketMessageType::Binary : EWebSocketMessageType::Utf8;
185 Вызывает WebSocket->SendMessage(MessageType, MoveTemp(Message))
```

<a id="sym-1505757"></a>

## FWinHttpWebSocket::SetTextMessageMemoryLimit

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.cpp, строка 188 · function

```
void FWinHttpWebSocket::SetTextMessageMemoryLimit(uint64 TextMessageMemoryLimit)
```

Передаёт управление UE_LOGF с аргументами LogWebSockets, Verbose, "SetTextMessageMemoryLimit not implemented for WinHttpWebSocket.". Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает UE_LOGF(LogWebSockets, Verbose, "SetTextMessageMemoryLimit not implemented for WinHttpWebSocket.")
```

<a id="sym-1505758"></a>

## FWinHttpWebSocket::OnConnected

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.cpp, строка 193 · function

```
FWinHttpWebSocket::FWebSocketConnectedEvent & FWinHttpWebSocket::OnConnected()
```

Границы Ctags · строки 193–196

```
195 Возвращает OnConnectedHandler
```

<a id="sym-1505759"></a>

## FWinHttpWebSocket::OnConnectionError

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.cpp, строка 198 · function

```
FWinHttpWebSocket::FWebSocketConnectionErrorEvent & FWinHttpWebSocket::OnConnectionError()
```

Границы Ctags · строки 198–201

```
200 Возвращает OnErrorHandler
```

<a id="sym-1505760"></a>

## FWinHttpWebSocket::OnClosed

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.cpp, строка 203 · function

```
FWinHttpWebSocket::FWebSocketClosedEvent & FWinHttpWebSocket::OnClosed()
```

Границы Ctags · строки 203–206

```
205 Возвращает OnClosedHandler
```

<a id="sym-1505761"></a>

## FWinHttpWebSocket::OnMessage

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.cpp, строка 208 · function

```
FWinHttpWebSocket::FWebSocketMessageEvent & FWinHttpWebSocket::OnMessage()
```

Границы Ctags · строки 208–211

```
210 Возвращает OnMessageHandler
```

<a id="sym-1505762"></a>

## FWinHttpWebSocket::OnBinaryMessage

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.cpp, строка 213 · function

```
FWinHttpWebSocket::FWebSocketBinaryMessageEvent & FWinHttpWebSocket::OnBinaryMessage()
```

Границы Ctags · строки 213–216

```
215 Возвращает BinaryMessageHandler
```

<a id="sym-1505763"></a>

## FWinHttpWebSocket::OnRawMessage

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.cpp, строка 218 · function

```
FWinHttpWebSocket::FWebSocketRawMessageEvent & FWinHttpWebSocket::OnRawMessage()
```

Границы Ctags · строки 218–221

```
220 Возвращает OnRawMessageHandler
```

<a id="sym-1505764"></a>

## FWinHttpWebSocket::OnMessageSent

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.cpp, строка 223 · function

```
FWinHttpWebSocket::FWebSocketMessageSentEvent & FWinHttpWebSocket::OnMessageSent()
```

Границы Ctags · строки 223–226

```
225 Возвращает OnMessageSentHandler
```

<a id="sym-1505765"></a>

## FWinHttpWebSocket::HandleSessionCreated

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.cpp, строка 228 · function

```
void FWinHttpWebSocket::HandleSessionCreated(FWinHttpSession * SessionPtr)
```

AST · строки 228–286

```
230 Записывает в bSessionCreationInProgress значение false
234 Если (bCloseRequested)
236   Записывает в bCloseRequested значение false
238   Вызывает UE_LOGF(LogWebSockets, Warning, "WinHttp WebSocket[%p]: connection closed before it could start.", this)
240   Объявляет — FString Reason;
241   Если (QueuedCloseReason.IsSet())
243     Записывает в Reason значение MoveTemp(QueuedCloseReason.GetValue())
244     Вызывает QueuedCloseReason.Reset()
247   Объявляет — uint16 Code = QueuedCloseCode.Get(UE_WEBSOCKET_CLOSE_APP_FAILURE);
249   Вызывает HandleCloseComplete(EWebSocketConnectionState::FailedToConnect, Code, Reason)
250   Завершает вызов без значения
253 Если (!SessionPtr)
256   Вызывает UE_LOGF(LogWebSockets, Warning, "WinHttp WebSocket[%p]: Unable to create WinHttp Session, failing request", this)
257   Вызывает HandleCloseComplete(EWebSocketConnectionState::FailedToConnect, UE_WEBSOCKET_CLOSE_APP_FAILURE, FString("Unable to create WinHttp Session"))
258   Завершает вызов без значения
262 Объявляет — TSharedPtr<FWinHttpConnectionWebSocket, ESPMode::ThreadSafe> LocalWebsocket = FWinHttpConnectionWebSocket::CreateWebSocketConnection(*SessionPtr, Url, Protocols, UpgradeHeaders);
263 Если (!LocalWebsocket.IsValid())
265   Вызывает UE_LOGF(LogWebSockets, Warning, "WinHttp WebSocket[%p]: Failed to create connection", this)
266   Вызывает HandleCloseComplete(EWebSocketConnectionState::FailedToConnect, UE_WEBSOCKET_CLOSE_APP_FAILURE, FString("Failed to create connection"))
267   Завершает вызов без значения
271 Объявляет — TSharedRef<FWinHttpWebSocket> StrongThisRef = AsShared();
272 Вызывает LocalWebsocket->SetWebSocketConnectedHandler(FWinHttpConnectionWebSocketOnConnected::CreateSP(StrongThisRef, &FWinHttpWebSocket::HandleWebSocketConnected))
273 Вызывает LocalWebsocket->SetWebSocketMessageHandler(FWinHttpConnectionWebSocketOnMessage::CreateSP(StrongThisRef, &FWinHttpWebSocket::HandleWebSocketMessage))
274 Вызывает LocalWebsocket->SetWebSocketClosedHandler(FWinHttpConnectionWebSocketOnClosed::CreateSP(StrongThisRef, &FWinHttpWebSocket::HandleWebSocketClosed))
277 Если (!LocalWebsocket->StartRequest())
279   Вызывает UE_LOGF(LogWebSockets, Warning, "WinHttp WebSocket[%p]: Unable to start Connection", this)
280   Вызывает HandleCloseComplete(EWebSocketConnectionState::FailedToConnect, UE_WEBSOCKET_CLOSE_APP_FAILURE, FString("Failed to create connection"))
281   Завершает вызов без значения
285 Записывает в WebSocket значение MoveTemp(LocalWebsocket)
```

<a id="sym-1505766"></a>

## FWinHttpWebSocket::HandleCloseComplete

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.cpp, строка 288 · function

```
void FWinHttpWebSocket::HandleCloseComplete(const EWebSocketConnectionState NewState,const uint16 Code,const FString & Reason)
```

AST · строки 288–354

```
290 Вызывает checkf(NewState == EWebSocketConnectionState::FailedToConnect || NewState == EWebSocketConnectionState::Disconnected || NewState == EWebSocketConnectionState::Closed, TEXT("NewState was unexpected value %d"), static_cast<int32>(NewState))
296 Если (bSessionCreationInProgress)
298   Вызывает UE_LOGF(LogWebSockets, Warning, "WinHttp WebSocket[%p]: connection closed before while session creation in progress. Code=[%u] Reason=[%ls]", this, Code, *Reason)
299   Завершает вызов без значения
303 Вызывает QueuedCloseCode.Reset()
304 Вызывает QueuedCloseReason.Reset()
305 Записывает в bCloseRequested значение false
308 Если (WebSocket.IsValid())
310   Если (!WebSocket->IsComplete())
312     Вызывает WebSocket->CancelRequest()
314   Вызывает WebSocket.Reset()
318 Объявляет — const EWebSocketConnectionState PreviousState = State;
321 Записывает в State значение NewState
324 Выбор ветви — switch (PreviousState)
326   Ветка EWebSocketConnectionState::NotStarted
327   Ветка EWebSocketConnectionState::FailedToConnect
328   Ветка EWebSocketConnectionState::Disconnected
329   Ветка EWebSocketConnectionState::Closed
332     Вызывает UE_LOGF(LogWebSockets, Verbose, "WinHttp WebSocket[%p]: Connection close occurred while in %ls state, ignoring. Code=[%u] Reason=[%ls]", this, LexToString(PreviousState), Code, *Reason)
333     Завершает вызов без значения
335   Ветка EWebSocketConnectionState::Connecting
337     Вызывает UE_LOGF(LogWebSockets, Log, "WinHttp WebSocket[%p]: Connection error occurred while connecting. Code=[%u] Reason=[%ls]", this, Code, *Reason)
339     Объявляет — TSharedRef<FWinHttpWebSocket> KeepAlive = AsShared();
340     Вызывает OnConnectionError().Broadcast(Reason)
341     Завершает вызов без значения
343   Ветка EWebSocketConnectionState::Connected
345     Вызывает UE_LOGF(LogWebSockets, Log, "WinHttp WebSocket[%p]: Connection closed. Code=[%u] Reason=[%ls]", this, Code, *Reason)
347     Объявляет — TSharedRef<FWinHttpWebSocket> KeepAlive = AsShared();
348     Вызывает OnClosed().Broadcast(Code, Reason, NewState == EWebSocketConnectionState::Closed)
349     Завершает вызов без значения
353 Вызывает checkNoEntry()
```

<a id="sym-1505767"></a>

## FWinHttpWebSocket::GameThreadTick

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.cpp, строка 356 · function

```
void FWinHttpWebSocket::GameThreadTick()
```

AST · строки 356–364

```
358 Если (WebSocket.IsValid())
360   Вызывает WebSocket->PumpStates()
361   Вызывает WebSocket->PumpMessages()
```

<a id="sym-1505768"></a>

## FWinHttpWebSocket::HandleWebSocketConnected

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.cpp, строка 366 · function

```
void FWinHttpWebSocket::HandleWebSocketConnected()
```

AST · строки 366–375

```
368 Если (State == EWebSocketConnectionState::Connecting)
370   Записывает в State значение EWebSocketConnectionState::Connected
372   Объявляет — TSharedRef<FWinHttpWebSocket> KeepAlive = AsShared();
373   Вызывает OnConnected().Broadcast()
```

<a id="sym-1505769"></a>

## FWinHttpWebSocket::HandleWebSocketMessage

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.cpp, строка 377 · function

```
void FWinHttpWebSocket::HandleWebSocketMessage(EWebSocketMessageType MessageType,TArray<uint8> & MessagePayload)
```

AST · строки 377–391

```
379 Объявляет — TSharedRef<FWinHttpWebSocket> KeepAlive = AsShared();
381 Если (MessageType == EWebSocketMessageType::Utf8 && OnMessage().IsBound())
383   Объявляет — const FUTF8ToTCHAR TCHARConverter(reinterpret_cast<const ANSICHAR*>(MessagePayload.GetData()), MessagePayload.Num());
384   Объявляет — const FString Message = FString::ConstructFromPtrSize(TCHARConverter.Get(), TCHARConverter.Length());
386   Вызывает OnMessage().Broadcast(Message)
389 Объявляет — const SIZE_T BytesLeft = 0;
390 Вызывает OnRawMessage().Broadcast(MessagePayload.GetData(), MessagePayload.Num(), BytesLeft)
```

<a id="sym-1505770"></a>

## FWinHttpWebSocket::HandleWebSocketClosed

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.cpp, строка 393 · function

```
void FWinHttpWebSocket::HandleWebSocketClosed(uint16 Code,const FString & Reason,bool bGracefulDisconnect)
```

AST · строки 393–408

```
395 Вызывает UE_LOGF(LogWebSockets, Verbose, "WinHttp WebSocket[%p]: Received connection close event. Code=[%u] Reason=[%ls] bWasGraceful=[%d]", this, Code, *Reason, bGracefulDisconnect)
397 Объявляет — EWebSocketConnectionState NewState;
398 Если (State == EWebSocketConnectionState::Connecting)
400   Записывает в NewState значение EWebSocketConnectionState::FailedToConnect
402 Иначе
404   Записывает в NewState значение bGracefulDisconnect ? EWebSocketConnectionState::Closed : EWebSocketConnectionState::Disconnected
407 Вызывает HandleCloseComplete(NewState, Code, Reason)
```

<a id="sym-1505771"></a>

## LexToString

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 30 · prototype

```
const TCHAR * LexToString(const EWebSocketConnectionState)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505749)

<a id="sym-1505772"></a>

## FWinHttpWebSocket::FWinHttpWebSocket

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 37 · prototype

```
FWinHttpWebSocket::FWinHttpWebSocket(const FString & Url,const TArray<FString> & Protocols,const TMap<FString,FString> & UpgradeHeaders)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505750)

<a id="sym-1505773"></a>

## FWinHttpWebSocket::~FWinHttpWebSocket

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 38 · prototype

```
FWinHttpWebSocket::~FWinHttpWebSocket()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505751)

<a id="sym-1505774"></a>

## FWinHttpWebSocket::Connect

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 41 · prototype

```
void FWinHttpWebSocket::Connect()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505752)

Комментарий исходника

```
~ Begin IWebSocket Interface
```

<a id="sym-1505775"></a>

## FWinHttpWebSocket::Close

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 42 · prototype

```
void FWinHttpWebSocket::Close(const int32 Code=1000,const FString & Reason=FString ())
```

[Разбор связанной реализации](symbols-1506.md#sym-1505753)

<a id="sym-1505776"></a>

## FWinHttpWebSocket::IsConnected

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 43 · prototype

```
bool FWinHttpWebSocket::IsConnected()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505754)

<a id="sym-1505777"></a>

## FWinHttpWebSocket::Send

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 44 · prototype

```
void FWinHttpWebSocket::Send(const FString & Data)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505755)

<a id="sym-1505778"></a>

## FWinHttpWebSocket::Send

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 45 · prototype

```
void FWinHttpWebSocket::Send(const void * Data,SIZE_T Size,bool bIsBinary)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505756)

<a id="sym-1505779"></a>

## FWinHttpWebSocket::SetTextMessageMemoryLimit

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 46 · prototype

```
void FWinHttpWebSocket::SetTextMessageMemoryLimit(uint64 TextMessageMemoryLimit)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505757)

<a id="sym-1505780"></a>

## FWinHttpWebSocket::DECLARE_DERIVED_EVENT

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 47 · prototype

```
FWinHttpWebSocket::DECLARE_DERIVED_EVENT(FWinHttpWebSocket,IWebSocket::FWebSocketConnectedEvent,FWebSocketConnectedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1505781"></a>

## FWinHttpWebSocket::OnConnected

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 48 · prototype

```
FWebSocketConnectedEvent & FWinHttpWebSocket::OnConnected()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505758)

<a id="sym-1505782"></a>

## FWinHttpWebSocket::DECLARE_DERIVED_EVENT

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 49 · prototype

```
FWinHttpWebSocket::DECLARE_DERIVED_EVENT(FWinHttpWebSocket,IWebSocket::FWebSocketConnectionErrorEvent,FWebSocketConnectionErrorEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1505783"></a>

## FWinHttpWebSocket::OnConnectionError

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 50 · prototype

```
FWebSocketConnectionErrorEvent & FWinHttpWebSocket::OnConnectionError()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505759)

<a id="sym-1505784"></a>

## FWinHttpWebSocket::DECLARE_DERIVED_EVENT

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 51 · prototype

```
FWinHttpWebSocket::DECLARE_DERIVED_EVENT(FWinHttpWebSocket,IWebSocket::FWebSocketClosedEvent,FWebSocketClosedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1505785"></a>

## FWinHttpWebSocket::OnClosed

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 52 · prototype

```
FWebSocketClosedEvent & FWinHttpWebSocket::OnClosed()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505760)

<a id="sym-1505786"></a>

## FWinHttpWebSocket::DECLARE_DERIVED_EVENT

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 53 · prototype

```
FWinHttpWebSocket::DECLARE_DERIVED_EVENT(FWinHttpWebSocket,IWebSocket::FWebSocketMessageEvent,FWebSocketMessageEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1505787"></a>

## FWinHttpWebSocket::OnMessage

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 54 · prototype

```
FWebSocketMessageEvent & FWinHttpWebSocket::OnMessage()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505761)

<a id="sym-1505788"></a>

## FWinHttpWebSocket::DECLARE_DERIVED_EVENT

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 55 · prototype

```
FWinHttpWebSocket::DECLARE_DERIVED_EVENT(FWinHttpWebSocket,IWebSocket::FWebSocketRawMessageEvent,FWebSocketRawMessageEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1505789"></a>

## FWinHttpWebSocket::DECLARE_DERIVED_EVENT

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 56 · prototype

```
FWinHttpWebSocket::DECLARE_DERIVED_EVENT(FWinHttpWebSocket,IWebSocket::FWebSocketBinaryMessageEvent,FWebSocketBinaryMessageEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1505790"></a>

## FWinHttpWebSocket::OnBinaryMessage

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 57 · prototype

```
FWebSocketBinaryMessageEvent & FWinHttpWebSocket::OnBinaryMessage()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505762)

<a id="sym-1505791"></a>

## FWinHttpWebSocket::OnRawMessage

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 58 · prototype

```
FWebSocketRawMessageEvent & FWinHttpWebSocket::OnRawMessage()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505763)

<a id="sym-1505792"></a>

## FWinHttpWebSocket::DECLARE_DERIVED_EVENT

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 59 · prototype

```
FWinHttpWebSocket::DECLARE_DERIVED_EVENT(FWinHttpWebSocket,IWebSocket::FWebSocketMessageSentEvent,FWebSocketMessageSentEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1505793"></a>

## FWinHttpWebSocket::OnMessageSent

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 60 · prototype

```
FWebSocketMessageSentEvent & FWinHttpWebSocket::OnMessageSent()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505764)

<a id="sym-1505794"></a>

## FWinHttpWebSocket::HandleSessionCreated

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 64 · prototype

```
void FWinHttpWebSocket::HandleSessionCreated(FWinHttpSession * HttpSessionPtr)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505765)

<a id="sym-1505795"></a>

## FWinHttpWebSocket::HandleCloseComplete

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 65 · prototype

```
void FWinHttpWebSocket::HandleCloseComplete(const EWebSocketConnectionState NewState,const uint16 Code,const FString & Reason)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505766)

<a id="sym-1505796"></a>

## FWinHttpWebSocket::GameThreadTick

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 68 · prototype

```
void FWinHttpWebSocket::GameThreadTick()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505767)

Комментарий исходника

```
FHttpConnectionWebSocket Callback Handling
```

<a id="sym-1505797"></a>

## FWinHttpWebSocket::HandleWebSocketConnected

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 71 · prototype

```
void FWinHttpWebSocket::HandleWebSocketConnected()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505768)

Комментарий исходника

```
~ Begin FWinHttpConnectionWebSocket Callbacks
```

<a id="sym-1505798"></a>

## FWinHttpWebSocket::HandleWebSocketMessage

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 72 · prototype

```
void FWinHttpWebSocket::HandleWebSocketMessage(EWebSocketMessageType MessageType,TArray<uint8> & MessagePayload)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505769)

<a id="sym-1505799"></a>

## FWinHttpWebSocket::HandleWebSocketClosed

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocket.h, строка 73 · prototype

```
void FWinHttpWebSocket::HandleWebSocketClosed(uint16 Code,const FString & Reason,bool bGracefulDisconnect)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505770)

<a id="sym-1505800"></a>

## FWinHttpWebSocketsManager::InitWebSockets

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocketsManager.cpp, строка 13 · function

```
void FWinHttpWebSocketsManager::InitWebSockets(TArrayView<const FString> Protocols)
```

AST · строки 13–24

```
15 Если (FWinHttpHttpManager::GetManager() == nullptr)
17   Вызывает InitHttpManager()
20 Если (ensure(!TickHandle.IsValid()))
22   Записывает в TickHandle значение FTSBackgroundableTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FWinHttpWebSocketsManager::GameThreadTick), 0.0f)
```

<a id="sym-1505801"></a>

## FWinHttpWebSocketsManager::InitHttpManager

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocketsManager.cpp, строка 26 · function

```
void FWinHttpWebSocketsManager::InitHttpManager()
```

AST · строки 26–30

```
28 Записывает в WinHttpHttpManager значение FPlatformHttp::CreateWinHttpHttpManager()
29 Вызывает check(WinHttpHttpManager)
```

<a id="sym-1505802"></a>

## FWinHttpWebSocketsManager::ShutdownWebSockets

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocketsManager.cpp, строка 32 · function

```
void FWinHttpWebSocketsManager::ShutdownWebSockets()
```

AST · строки 32–54

```
34 Если (WinHttpHttpManager)
36   Операция — delete WinHttpHttpManager
37   Записывает в WinHttpHttpManager значение nullptr
40 Перебор — for (TWeakPtr<FWinHttpWebSocket>& WeakWebSocket : ActiveWebSockets)
42   Если (TSharedPtr<FWinHttpWebSocket> StrongWebSocket = WeakWebSocket.Pin())
44     Вызывает StrongWebSocket->Close()
47 Вызывает ActiveWebSockets.Empty()
49 Если (ensure(TickHandle.IsValid()))
51   Вызывает FTSBackgroundableTicker::GetCoreTicker().RemoveTicker(TickHandle)
52   Вызывает TickHandle.Reset()
```

<a id="sym-1505803"></a>

## FWinHttpWebSocketsManager::CreateWebSocket

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocketsManager.cpp, строка 56 · function

```
TSharedRef<IWebSocket> FWinHttpWebSocketsManager::CreateWebSocket(const FString & Url,const TArray<FString> & Protocols,const TMap<FString,FString> & UpgradeHeaders)
```

AST · строки 56–61

```
58 Объявляет — TSharedRef<FWinHttpWebSocket> WebSocket = MakeShared<FWinHttpWebSocket>(Url, Protocols, UpgradeHeaders);
59 Вызывает ActiveWebSockets.Emplace(WebSocket)
60 Возвращает WebSocket
```

<a id="sym-1505804"></a>

## FWinHttpWebSocketsManager::GameThreadTick

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocketsManager.cpp, строка 63 · function

```
bool FWinHttpWebSocketsManager::GameThreadTick(float)
```

AST · строки 63–79

```
65 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FWinHttpWebSocketsManager_GameThreadTick)
66 Цикл — for (TArray<TWeakPtr<FWinHttpWebSocket>>::TIterator It = ActiveWebSockets.CreateIterator(); It; ++It)
68   Если (TSharedPtr<FWinHttpWebSocket> StrongWebSocket = It->Pin())
70     Вызывает StrongWebSocket->GameThreadTick()
72   Иначе
74     Вызывает It.RemoveCurrent()
78 Возвращает true
```

<a id="sym-1505805"></a>

## FWinHttpWebSocketsManager::~FWinHttpWebSocketsManager

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocketsManager.h, строка 18 · prototype

```
FWinHttpWebSocketsManager::~FWinHttpWebSocketsManager()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1505806"></a>

## FWinHttpWebSocketsManager::InitWebSockets

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocketsManager.h, строка 21 · prototype

```
void FWinHttpWebSocketsManager::InitWebSockets(TArrayView<const FString> Protocols)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505800)

Комментарий исходника

```
~ Begin IWebSocketsManager Interface
```

<a id="sym-1505807"></a>

## FWinHttpWebSocketsManager::ShutdownWebSockets

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocketsManager.h, строка 22 · prototype

```
void FWinHttpWebSocketsManager::ShutdownWebSockets()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505802)

<a id="sym-1505808"></a>

## FWinHttpWebSocketsManager::CreateWebSocket

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocketsManager.h, строка 23 · prototype

```
TSharedRef<IWebSocket> FWinHttpWebSocketsManager::CreateWebSocket(const FString & Url,const TArray<FString> & Protocols,const TMap<FString,FString> & UpgradeHeaders)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505803)

<a id="sym-1505809"></a>

## FWinHttpWebSocketsManager::GameThreadTick

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocketsManager.h, строка 27 · prototype

```
bool FWinHttpWebSocketsManager::GameThreadTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505804)

<a id="sym-1505810"></a>

## FWinHttpWebSocketsManager::InitHttpManager

Source/Runtime/Online/WebSockets/Private/WinHttp/WinHttpWebSocketsManager.h, строка 29 · prototype

```
void FWinHttpWebSocketsManager::InitHttpManager()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505801)

<a id="sym-1505811"></a>

## IWebSocket::~IWebSocket

Source/Runtime/Online/WebSockets/Public/IWebSocket.h, строка 10 · prototype

```
IWebSocket::~IWebSocket()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1505812"></a>

## IWebSocket::Connect

Source/Runtime/Online/WebSockets/Public/IWebSocket.h, строка 16 · prototype

```
void IWebSocket::Connect()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505813"></a>

## IWebSocket::Close

Source/Runtime/Online/WebSockets/Public/IWebSocket.h, строка 23 · prototype

```
void IWebSocket::Close(int32 Code=1000,const FString & Reason=FString ())
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505814"></a>

## IWebSocket::IsConnected

Source/Runtime/Online/WebSockets/Public/IWebSocket.h, строка 28 · prototype

```
bool IWebSocket::IsConnected()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505815"></a>

## IWebSocket::Send

Source/Runtime/Online/WebSockets/Public/IWebSocket.h, строка 34 · prototype

```
void IWebSocket::Send(const FString & Data)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505816"></a>

## IWebSocket::Send

Source/Runtime/Online/WebSockets/Public/IWebSocket.h, строка 42 · prototype

```
void IWebSocket::Send(const void * Data,SIZE_T Size,bool bIsBinary=false)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505817"></a>

## IWebSocket::SetTextMessageMemoryLimit

Source/Runtime/Online/WebSockets/Public/IWebSocket.h, строка 49 · prototype

```
void IWebSocket::SetTextMessageMemoryLimit(uint64 TextMessageMemoryLimit)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505818"></a>

## IWebSocket::DECLARE_EVENT

Source/Runtime/Online/WebSockets/Public/IWebSocket.h, строка 55 · prototype

```
IWebSocket::DECLARE_EVENT(IWebSocket,FWebSocketConnectedEvent)
```

Явное объявление · строки 55–55

```
Объявляет событие. Аргументы объявления — (IWebSocket,FWebSocketConnectedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1505819"></a>

## IWebSocket::OnConnected

Source/Runtime/Online/WebSockets/Public/IWebSocket.h, строка 56 · prototype

```
FWebSocketConnectedEvent & IWebSocket::OnConnected()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505820"></a>

## IWebSocket::DECLARE_EVENT_OneParam

Source/Runtime/Online/WebSockets/Public/IWebSocket.h, строка 62 · prototype

```
IWebSocket::DECLARE_EVENT_OneParam(IWebSocket,FWebSocketConnectionErrorEvent,const FString &)
```

Явное объявление · строки 62–62

```
Объявляет событие. Аргументы объявления — (IWebSocket,FWebSocketConnectionErrorEvent,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1505821"></a>

## IWebSocket::OnConnectionError

Source/Runtime/Online/WebSockets/Public/IWebSocket.h, строка 63 · prototype

```
FWebSocketConnectionErrorEvent & IWebSocket::OnConnectionError()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505822"></a>

## IWebSocket::DECLARE_EVENT_ThreeParams

Source/Runtime/Online/WebSockets/Public/IWebSocket.h, строка 69 · prototype

```
IWebSocket::DECLARE_EVENT_ThreeParams(IWebSocket,FWebSocketClosedEvent,int32,const FString &,bool)
```

Явное объявление · строки 69–69

```
Объявляет событие. Аргументы объявления — (IWebSocket,FWebSocketClosedEvent,int32,const FString &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1505823"></a>

## IWebSocket::OnClosed

Source/Runtime/Online/WebSockets/Public/IWebSocket.h, строка 70 · prototype

```
FWebSocketClosedEvent & IWebSocket::OnClosed()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505824"></a>

## IWebSocket::DECLARE_EVENT_OneParam

Source/Runtime/Online/WebSockets/Public/IWebSocket.h, строка 77 · prototype

```
IWebSocket::DECLARE_EVENT_OneParam(IWebSocket,FWebSocketMessageEvent,const FString &)
```

Явное объявление · строки 77–77

```
Объявляет событие. Аргументы объявления — (IWebSocket,FWebSocketMessageEvent,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1505825"></a>

## IWebSocket::OnMessage

Source/Runtime/Online/WebSockets/Public/IWebSocket.h, строка 78 · prototype

```
FWebSocketMessageEvent & IWebSocket::OnMessage()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505826"></a>

## IWebSocket::DECLARE_EVENT_ThreeParams

Source/Runtime/Online/WebSockets/Public/IWebSocket.h, строка 84 · prototype

```
IWebSocket::DECLARE_EVENT_ThreeParams(IWebSocket,FWebSocketBinaryMessageEvent,const void *,SIZE_T,bool)
```

Явное объявление · строки 84–84

```
Объявляет событие. Аргументы объявления — (IWebSocket,FWebSocketBinaryMessageEvent,const void *,SIZE_T,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1505827"></a>

## IWebSocket::OnBinaryMessage

Source/Runtime/Online/WebSockets/Public/IWebSocket.h, строка 85 · prototype

```
FWebSocketBinaryMessageEvent & IWebSocket::OnBinaryMessage()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505828"></a>

## IWebSocket::DECLARE_EVENT_ThreeParams

Source/Runtime/Online/WebSockets/Public/IWebSocket.h, строка 93 · prototype

```
IWebSocket::DECLARE_EVENT_ThreeParams(IWebSocket,FWebSocketRawMessageEvent,const void *,SIZE_T,SIZE_T)
```

Явное объявление · строки 93–93

```
Объявляет событие. Аргументы объявления — (IWebSocket,FWebSocketRawMessageEvent,const void *,SIZE_T,SIZE_T). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1505829"></a>

## IWebSocket::OnRawMessage

Source/Runtime/Online/WebSockets/Public/IWebSocket.h, строка 94 · prototype

```
FWebSocketRawMessageEvent & IWebSocket::OnRawMessage()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505830"></a>

## IWebSocket::DECLARE_EVENT_OneParam

Source/Runtime/Online/WebSockets/Public/IWebSocket.h, строка 100 · prototype

```
IWebSocket::DECLARE_EVENT_OneParam(IWebSocket,FWebSocketMessageSentEvent,const FString &)
```

Явное объявление · строки 100–100

```
Объявляет событие. Аргументы объявления — (IWebSocket,FWebSocketMessageSentEvent,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1505831"></a>

## IWebSocket::OnMessageSent

Source/Runtime/Online/WebSockets/Public/IWebSocket.h, строка 101 · prototype

```
FWebSocketMessageSentEvent & IWebSocket::OnMessageSent()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505832"></a>

## IWebSocketsManager::InitWebSockets

Source/Runtime/Online/WebSockets/Public/IWebSocketsManager.h, строка 17 · prototype

```
void IWebSocketsManager::InitWebSockets(TArrayView<const FString> Protocols)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505833"></a>

## IWebSocketsManager::ShutdownWebSockets

Source/Runtime/Online/WebSockets/Public/IWebSocketsManager.h, строка 23 · prototype

```
void IWebSocketsManager::ShutdownWebSockets()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505834"></a>

## IWebSocketsManager::CreateWebSocket

Source/Runtime/Online/WebSockets/Public/IWebSocketsManager.h, строка 32 · prototype

```
TSharedRef<IWebSocket> IWebSocketsManager::CreateWebSocket(const FString & Url,const TArray<FString> & Protocols,const TMap<FString,FString> & UpgradeHeaders)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1505835"></a>

## IWebSocketsManager::~IWebSocketsManager

Source/Runtime/Online/WebSockets/Public/IWebSocketsManager.h, строка 37 · prototype

```
IWebSocketsManager::~IWebSocketsManager()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1505836"></a>

## IWebSocketsManager::UpdateConfigs

Source/Runtime/Online/WebSockets/Public/IWebSocketsManager.h, строка 42 · function

```
void IWebSocketsManager::UpdateConfigs()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1505837"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/WebSockets/Public/WebSocketsLog.h, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWebSockets,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1505838"></a>

## FWebSocketsModule::FWebSocketsModule

Source/Runtime/Online/WebSockets/Public/WebSocketsModule.h, строка 28 · function

```
FWebSocketsModule::FWebSocketsModule()
```

Границы Ctags · строки 28–33

```
32 Пустое тело функции.
```

<a id="sym-1505839"></a>

## FWebSocketsModule::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Online/WebSockets/Public/WebSocketsModule.h, строка 42 · prototype

```
FWebSocketsModule::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnWebSocketCreated,const TSharedPtr<class IWebSocket> &,const TArray<FString> &,const FString &)
```

Явное объявление · строки 42–42

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWebSocketCreated,const TSharedPtr<class IWebSocket> &,const TArray<FString> &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1505840"></a>

## FWebSocketsModule::Get

Source/Runtime/Online/WebSockets/Public/WebSocketsModule.h, строка 52 · prototype

```
FWebSocketsModule & FWebSocketsModule::Get()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505664)

Комментарий исходника

```
Singleton-like access to this module's interface.  This is just for convenience!
Beware of calling this during the shutdown phase, though.  Your module might have been unloaded already.

@return Returns singleton instance, loading the module on demand if needed
```

<a id="sym-1505841"></a>

## FWebSocketsModule::BuildUpgradeHeader

Source/Runtime/Online/WebSockets/Public/WebSocketsModule.h, строка 76 · prototype

```
FString FWebSocketsModule::BuildUpgradeHeader(const TMap<FString,FString> & Headers)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505660)

<a id="sym-1505842"></a>

## FWebSocketsModule::StartupModule

Source/Runtime/Online/WebSockets/Public/WebSocketsModule.h, строка 84 · prototype

```
void FWebSocketsModule::StartupModule()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505661)

Комментарий исходника

```
Called when WebSockets module is loaded
Initialize implementation specific parts of WebSockets handling
```

<a id="sym-1505843"></a>

## FWebSocketsModule::ShutdownModule

Source/Runtime/Online/WebSockets/Public/WebSocketsModule.h, строка 90 · prototype

```
void FWebSocketsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505662)

Комментарий исходника

```
Called when WebSockets module is unloaded
Shutdown implementation specific parts of WebSockets handling
```

<a id="sym-1505844"></a>

## FWebSocketsModule::OnConfigSectionsChanged

Source/Runtime/Online/WebSockets/Public/WebSocketsModule.h, строка 99 · prototype

```
void FWebSocketsModule::OnConfigSectionsChanged(const FString & IniFilename,const TSet<FString> & SectionNames)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505663)

Комментарий исходника

```
Delegate for config file changes.
```

<a id="sym-1505845"></a>

## FXmppUserJid::FromFullJid

Source/Runtime/Online/XMPP/Private/XmppConnection.cpp, строка 18 · function

```
FXmppUserJid FXmppUserJid::FromFullJid(const FString & JidString)
```

AST · строки 18–43

```
20 Объявляет — FString User;
21 Объявляет — FString Domain;
22 Объявляет — FString Resource;
24 Объявляет — FString DomainAndResource;
25 Если (JidString.Split(TEXT("@"), &User, &DomainAndResource, ESearchCase::CaseSensitive, ESearchDir::FromStart))
27   Если (!DomainAndResource.Split(TEXT("/"), &Domain, &Resource, ESearchCase::CaseSensitive, ESearchDir::FromEnd))
30     Записывает в Domain значение MoveTemp(DomainAndResource)
33 Иначе
35   Если (!JidString.Split(TEXT("/"), &Domain, &Resource, ESearchCase::CaseSensitive, ESearchDir::FromEnd))
38     Записывает в Domain значение JidString
42 Возвращает FXmppUserJid(MoveTemp(User), MoveTemp(Domain), MoveTemp(Resource))
```

<a id="sym-1505846"></a>

## FXmppUserJid::ParseResource

Source/Runtime/Online/XMPP/Private/XmppConnection.cpp, строка 45 · function

```
bool FXmppUserJid::ParseResource(const FString & InResource,FString & OutAppId,FString & OutPlatform,FString & OutPlatformUserId)
```

AST · строки 45–86

```
47 Вызывает OutAppId.Empty()
48 Вызывает OutPlatform.Empty()
50 Объявляет — TArray<FString> ParsedResource;
51 Если (InResource.ParseIntoArray(ParsedResource, TEXT(":"), false) > 1)
53   Если (ParsedResource[0].StartsWith(TEXT("V")))
55     Объявляет — const int32 Version = FCString::Atoi((*ParsedResource[0]) + 1);
56     Если (Version >= static_cast<int32>(XMPP_RESOURCE_VERSION::INITIAL))
58       Объявляет — const int32 NumResources = ParsedResource.Num();
59       Если (NumResources >= 3)
61         Записывает в OutAppId значение ParsedResource[1]
62         Записывает в OutPlatform значение ParsedResource[2]
63         Если (Version >= static_cast<int32>(XMPP_RESOURCE_VERSION::ADDED_PLATFORMUSERID))
65           Если (NumResources >= 4)
67             Записывает в OutPlatformUserId значение ParsedResource[3]
70         Возвращает true
75 Иначе
77   Объявляет — FString ClientId, NotUsed;
78   Если (InResource.Split(TEXT("-"), &ClientId, &NotUsed) && !ClientId.IsEmpty())
81     Записывает в OutAppId значение ClientId
82     Возвращает true
85 Возвращает false
```

<a id="sym-1505847"></a>

## FXmppUserJid::CreateResource

Source/Runtime/Online/XMPP/Private/XmppConnection.cpp, строка 88 · function

```
FString FXmppUserJid::CreateResource(const FString & AppId,const FString & Platform,const FString & PlatformUserId)
```

AST · строки 88–92

```
90 Возвращает FString::Printf(TEXT("V%d:%s:%s:%s:%s"), static_cast<int32>(XMPP_RESOURCE_VERSION::LATEST), *AppId, *Platform, *PlatformUserId, *FGuid::NewGuid().ToString(EGuidFormats::Digits))
```

<a id="sym-1505848"></a>

## FXmppUserJid::ParseMucUserResource

Source/Runtime/Online/XMPP/Private/XmppConnection.cpp, строка 94 · function

```
FString FXmppUserJid::ParseMucUserResource(const FString & InResource)
```

AST · строки 94–117

```
96 Объявляет — FString UserResource;
97 Объявляет — TArray<FString> Tokens;
98 Если (InResource.ParseIntoArray(Tokens, TEXT(":"), false) > 3)
100   Объявляет — const FString& VersionToken = Tokens[2];
101   Если (VersionToken.StartsWith(TEXT("V")) && (VersionToken.Len() > 1))
103     Объявляет — const TCHAR* PossibleNum = &((*VersionToken)[1]);
104     Если (FCString::IsNumeric(PossibleNum))
107       Объявляет — int32 NumChars = Tokens[0].Len() + Tokens[1].Len() + 2;
108       Если (NumChars < InResource.Len())
110         Записывает в UserResource значение InResource.Mid(NumChars)
116 Возвращает UserResource
```

<a id="sym-1505849"></a>

## FXmppUserJid::ToDebugString

Source/Runtime/Online/XMPP/Private/XmppConnection.cpp, строка 119 · function

```
FString FXmppUserJid::ToDebugString() const
```

AST · строки 119–136

```
121 Объявляет — static const bool bUseShortDebugString = []() { bool bValue = false; GConfig->GetBool(TEXT("XMPP"), TEXT("bUseShortDebugString"), bValue, GEngineIni); return bValue; }();
128 Если (bUseShortDebugString)
130   Возвращает FString::Printf(TEXT("%s:%s"), *Id, *Resource)
132 Иначе
134   Возвращает FString::Printf(TEXT("%s:%s:%s"), *Id, *Domain, *Resource)
```

<a id="sym-1505850"></a>

## FXmppUserJid::ToDebugString::__anon69e3cbf00102

Source/Runtime/Online/XMPP/Private/XmppConnection.cpp, строка 122 · function

```
FXmppUserJid::ToDebugString::__anon69e3cbf00102()
```

Лямбда AST · строки 122–126

```
121 Захват лямбды — []
123 Объявляет — bool bValue = false;
124 Вызывает GConfig->GetBool(TEXT("XMPP"), TEXT("bUseShortDebugString"), bValue, GEngineIni)
125 Возвращает bValue
```

<a id="sym-1505851"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/XMPP/Private/XmppLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogXmpp,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1505852"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/XMPP/Private/XmppModule.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogXmpp)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1505853"></a>

## IMPLEMENT_MODULE

Source/Runtime/Online/XMPP/Private/XmppModule.cpp, строка 22 · prototype

```
IMPLEMENT_MODULE(FXmppModule,XMPP)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1505854"></a>

## FXmppModule::StartupModule

Source/Runtime/Online/XMPP/Private/XmppModule.cpp, строка 26 · function

```
void FXmppModule::StartupModule()
```

AST · строки 26–40

```
28 Записывает в Singleton значение this
30 Записывает в bEnabled значение true
31 Вызывает GConfig->GetBool(TEXT("XMPP"), TEXT("bEnabled"), bEnabled, GEngineIni)
33 Если (bEnabled)
35   Ветка препроцессора — #if WITH_XMPP_STROPHE
36     Вызывает FXmppStrophe::Init()
37     Вызывает FModuleManager::LoadModuleChecked<FWebSocketsModule>("WebSockets")
```

<a id="sym-1505855"></a>

## FXmppModule::ShutdownModule

Source/Runtime/Online/XMPP/Private/XmppModule.cpp, строка 42 · function

```
void FXmppModule::ShutdownModule()
```

AST · строки 42–57

```
44 Цикл — for (auto It = ActiveConnections.CreateIterator(); It; ++It)
46   Вызывает CleanupConnection(It.Value())
49 Если (bEnabled)
51   Ветка препроцессора — #if WITH_XMPP_STROPHE
52     Вызывает FXmppStrophe::Cleanup()
56 Записывает в Singleton значение nullptr
```

<a id="sym-1505856"></a>

## FXmppModule::HandleXmppCommand

Source/Runtime/Online/XMPP/Private/XmppModule.cpp, строка 59 · function

```
bool FXmppModule::HandleXmppCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 59–655

```
61 Объявляет — FXmppServer XmppServer;
62 Записывает в XmppServer.bUseSSL значение true
63 Записывает в XmppServer.AppId значение TEXT("ue_xmpp_test")
66 Объявляет — FString ConfigOverride;
67 Вызывает FParse::Value(FCommandLine::Get(), TEXT("EPICAPP="), ConfigOverride)
68 Если (ConfigOverride.IsEmpty())
70   Вызывает FParse::Value(FCommandLine::Get(), TEXT("EPICENV="), ConfigOverride)
72 Если (ConfigOverride.IsEmpty())
74   Вызывает FParse::Value(FCommandLine::Get(), TEXT("MCPCONFIG="), ConfigOverride)
77 Записывает в XmppServer.ServerAddr значение TEXT("127.0.0.1")
78 Записывает в XmppServer.Domain значение TEXT("localhost.net")
79 Записывает в XmppServer.ServerPort значение 5222
82 Если (FParse::Command(&Cmd, TEXT("Test")))
84   Объявляет — FString UserName = FParse::Token(Cmd, false);
85   Объявляет — FString Password = FParse::Token(Cmd, false);
88   Вызывает (new FXmppTest())->Test(UserName, Password, XmppServer)
90   Возвращает true
92 Иначе
92   Если (FParse::Command(&Cmd, TEXT("Login")))
94     Объявляет — FString UserName = FParse::Token(Cmd, false);
95     Объявляет — FString Password = FParse::Token(Cmd, false);
97     Если (UserName.IsEmpty() || Password.IsEmpty())
99       Вызывает UE_LOGF(LogXmpp, Warning, "Usage: XMPP Login <username> <password>")
101     Иначе
103       Объявляет — TSharedPtr<IXmppConnection> Connection = GetConnection(UserName);
104       Если (Connection.IsValid() && (Connection->GetLoginStatus() == EXmppLoginStatus::LoggedIn || Connection->GetLoginStatus() == EXmppLoginStatus::ProcessingLogin))
107         Вызывает UE_LOGF(LogXmpp, Warning, "Already logged in as <%ls>", *UserName)
109       Иначе
111         Записывает в Connection значение CreateConnection(UserName)
112         Вызывает Connection->SetServer(XmppServer)
113         Вызывает Connection->Login(UserName, Password)
116     Возвращает true
118   Иначе
118     Если (FParse::Command(&Cmd, TEXT("Logout")))
120       Объявляет — FString UserName = FParse::Token(Cmd, false);
122       Если (UserName.IsEmpty())
124         Вызывает UE_LOGF(LogXmpp, Warning, "Usage: XMPP Logout <username>")
126       Иначе
128         Объявляет — TSharedPtr<IXmppConnection> Connection = GetConnection(UserName);
129         Если (!Connection.IsValid())
131           Вызывает UE_LOGF(LogXmpp, Warning, "No logged in user found for <%ls>", *UserName)
133         Иначе
135           Вызывает Connection->Logout()
139       Возвращает true
141     Иначе
141       Если (FParse::Command(&Cmd, TEXT("Presence")))
143         Объявляет — FString UserName = FParse::Token(Cmd, false);
144         Объявляет — FString OnlineStr = FParse::Token(Cmd, false);
145         Объявляет — FString StatusStr = FParse::Token(Cmd, false);
147         Если (UserName.IsEmpty() || OnlineStr.IsEmpty() || StatusStr.IsEmpty())
149           Вызывает UE_LOGF(LogXmpp, Warning, "Usage: XMPP Presence <username> <ONLINE,AWAY,DND,OFFLINE,XA> <status text>")
151         Иначе
153           Объявляет — TSharedPtr<IXmppConnection> Connection = GetConnection(UserName);
154           Если (!Connection.IsValid())
156             Вызывает UE_LOGF(LogXmpp, Warning, "No logged in user found for <%ls>", *UserName)
158           Иначе
160             Если (Connection->Presence().IsValid())
162               Объявляет — FXmppUserPresence XmppPresence = Connection->Presence()->GetPresence();
163               Записывает в XmppPresence.bIsAvailable значение true
164               Если (OnlineStr.Equals(TEXT("ONLINE"), ESearchCase::IgnoreCase))
166                 Записывает в XmppPresence.Status значение EXmppPresenceStatus::Online
168               Иначе
168                 Если (OnlineStr.Equals(TEXT("AWAY"), ESearchCase::IgnoreCase))
170                   Записывает в XmppPresence.Status значение EXmppPresenceStatus::Away
172                 Иначе
172                   Если (OnlineStr.Equals(TEXT("DND"), ESearchCase::IgnoreCase))
174                     Записывает в XmppPresence.Status значение EXmppPresenceStatus::DoNotDisturb
176                   Иначе
176                     Если (OnlineStr.Equals(TEXT("OFFLINE"), ESearchCase::IgnoreCase))
178                       Записывает в XmppPresence.Status значение EXmppPresenceStatus::Offline
180                     Иначе
180                       Если (OnlineStr.Equals(TEXT("XA"), ESearchCase::IgnoreCase))
182                         Записывает в XmppPresence.Status значение EXmppPresenceStatus::ExtendedAway
184               Если (!StatusStr.IsEmpty())
186                 Записывает в XmppPresence.StatusStr значение StatusStr
188               Вызывает Connection->Presence()->UpdatePresence(XmppPresence)
192         Возвращает true
194       Иначе
194         Если (FParse::Command(&Cmd, TEXT("PresenceQuery")))
196           Объявляет — FString UserName = FParse::Token(Cmd, false);
197           Объявляет — FString RosterUser = FParse::Token(Cmd, false);
199           Если (UserName.IsEmpty() || RosterUser.IsEmpty())
201             Вызывает UE_LOGF(LogXmpp, Warning, "Usage: XMPP PresenceQuery <username> <rosteruser>")
203           Иначе
205             Объявляет — TSharedPtr<IXmppConnection> Connection = GetConnection(UserName);
206             Если (!Connection.IsValid())
208               Вызывает UE_LOGF(LogXmpp, Warning, "No logged in user found for <%ls>", *UserName)
210             Иначе
212               Если (Connection->Presence().IsValid())
214                 Вызывает Connection->Presence()->QueryPresence(RosterUser)
218           Возвращает true
220         Иначе
220           Если (FParse::Command(&Cmd, TEXT("Message")))
222             Объявляет — FString UserName = FParse::Token(Cmd, false);
223             Объявляет — FString Recipient = FParse::Token(Cmd, false);
224             Объявляет — FString Payload = FParse::Token(Cmd, false);
226             Если (UserName.IsEmpty() || Recipient.IsEmpty())
228               Вызывает UE_LOGF(LogXmpp, Warning, "Usage: XMPP Message <username> <recipient> <optional payload string>")
230             Иначе
232               Объявляет — TSharedPtr<IXmppConnection> Connection = GetConnection(UserName);
233               Если (!Connection.IsValid())
235                 Вызывает UE_LOGF(LogXmpp, Warning, "No logged in user found for <%ls>", *UserName)
237               Иначе
239                 Если (Connection->Messages().IsValid())
241                   Объявляет — FXmppUserJid RecipientId(Recipient, Connection->GetServer().Domain);
242                   Вызывает Connection->Messages()->SendMessage(RecipientId, TEXT("test"), Payload, false)
246             Возвращает true
248           Иначе
248             Если (FParse::Command(&Cmd, TEXT("Chat")))
250               Объявляет — FString UserName = FParse::Token(Cmd, false);
251               Объявляет — FString Recipient = FParse::Token(Cmd, false);
252               Объявляет — FString Body = FParse::Token(Cmd, false);
254               Если (UserName.IsEmpty() || Recipient.IsEmpty())
256                 Вызывает UE_LOGF(LogXmpp, Warning, "Usage: XMPP Chat <username> <recipient> <body>")
258               Иначе
260                 Объявляет — TSharedPtr<IXmppConnection> Connection = GetConnection(UserName);
261                 Если (!Connection.IsValid())
263                   Вызывает UE_LOGF(LogXmpp, Warning, "No logged in user found for <%ls>", *UserName)
265                 Иначе
267                   Если (Connection->PrivateChat().IsValid())
269                     Объявляет — FXmppUserJid RecipientId(Recipient, Connection->GetServer().Domain);
270                     Вызывает Connection->PrivateChat()->SendChat(RecipientId, Body)
274               Возвращает true
276             Иначе
276               Если (FParse::Command(&Cmd, TEXT("Muc")))
278                 Если (FParse::Command(&Cmd, TEXT("Create")))
280                   Объявляет — FString UserName = FParse::Token(Cmd, false);
281                   Объявляет — FString RoomId = FParse::Token(Cmd, false);
282                   Объявляет — FString IsPrivate = FParse::Token(Cmd, false);
283                   Объявляет — FString Password = FParse::Token(Cmd, false);
285                   Если (UserName.IsEmpty() || RoomId.IsEmpty() || (IsPrivate == TEXT("1") && Password.IsEmpty()))
287                     Вызывает UE_LOGF(LogXmpp, Warning, "Usage: XMPP Muc Create <username> <room> <private 1/0> <password>")
289                   Иначе
291                     Объявляет — TSharedPtr<IXmppConnection> Connection = GetConnection(UserName);
292                     Если (!Connection.IsValid())
294                       Вызывает UE_LOGF(LogXmpp, Warning, "No logged in user found for <%ls>", *UserName)
296                     Иначе
298                       Если (Connection->MultiUserChat().IsValid())
300                         Объявляет — FXmppRoomConfig RoomConfig;
301                         Записывает в RoomConfig.RoomName значение TEXT("Test") + RoomId
302                         Записывает в RoomConfig.bIsPrivate значение false
303                         Записывает в RoomConfig.bIsPersistent значение false
304                         Если (IsPrivate == TEXT("1"))
306                           Записывает в RoomConfig.bIsPrivate значение true
308                         Записывает в RoomConfig.Password значение Password
309                         Вызывает Connection->MultiUserChat()->OnRoomCreated().AddRaw(this, &FXmppModule::OnXmppRoomCreated)
310                         Вызывает Connection->MultiUserChat()->OnRoomConfigured().AddRaw(this, &FXmppModule::OnXmppRoomConfigured)
311                         Вызывает Connection->MultiUserChat()->CreateRoom(RoomId, UserName, RoomConfig)
316                 Иначе
316                   Если (FParse::Command(&Cmd, TEXT("Join")))
318                     Объявляет — FString UserName = FParse::Token(Cmd, false);
319                     Объявляет — FString RoomId = FParse::Token(Cmd, false);
320                     Объявляет — FString Nickname = FParse::Token(Cmd, false);
321                     Объявляет — FString Password = FParse::Token(Cmd, false);
323                     Если (UserName.IsEmpty() || RoomId.IsEmpty() || Nickname.IsEmpty())
325                       Вызывает UE_LOGF(LogXmpp, Warning, "Usage: XMPP Muc Join <username> <room> <nickname> <?password>")
327                     Иначе
329                       Объявляет — TSharedPtr<IXmppConnection> Connection = GetConnection(UserName);
330                       Если (!Connection.IsValid())
332                         Вызывает UE_LOGF(LogXmpp, Warning, "No logged in user found for <%ls>", *UserName)
334                       Иначе
336                         Если (Connection->MultiUserChat().IsValid())
338                           Если (Password.IsEmpty())
340                             Вызывает Connection->MultiUserChat()->JoinPublicRoom(RoomId, Nickname)
342                           Иначе
344                             Вызывает Connection->MultiUserChat()->JoinPrivateRoom(RoomId, Nickname, Password)
350                   Иначе
350                     Если (FParse::Command(&Cmd, TEXT("Exit")))
352                       Объявляет — FString UserName = FParse::Token(Cmd, false);
353                       Объявляет — FString RoomId = FParse::Token(Cmd, false);
355                       Если (UserName.IsEmpty() || RoomId.IsEmpty())
357                         Вызывает UE_LOGF(LogXmpp, Warning, "Usage: XMPP Muc Exit <username> <room>")
359                       Иначе
361                         Объявляет — TSharedPtr<IXmppConnection> Connection = GetConnection(UserName);
362                         Если (!Connection.IsValid())
364                           Вызывает UE_LOGF(LogXmpp, Warning, "No logged in user found for <%ls>", *UserName)
366                         Иначе
368                           Если (Connection->MultiUserChat().IsValid())
370                             Вызывает Connection->MultiUserChat()->ExitRoom(RoomId)
375                     Иначе
375                       Если (FParse::Command(&Cmd, TEXT("Config")))
377                         Объявляет — FString UserName = FParse::Token(Cmd, false);
378                         Объявляет — FString RoomId = FParse::Token(Cmd, false);
379                         Объявляет — FString IsPrivate = FParse::Token(Cmd, false);
380                         Объявляет — FString Password = FParse::Token(Cmd, false);
382                         Если (UserName.IsEmpty() || RoomId.IsEmpty() || (IsPrivate == TEXT("1") && Password.IsEmpty()))
384                           Вызывает UE_LOGF(LogXmpp, Warning, "Usage: XMPP Muc Config <username> <room> <subject> <private 1/0> <password>")
386                         Иначе
388                           Объявляет — TSharedPtr<IXmppConnection> Connection = GetConnection(UserName);
389                           Если (!Connection.IsValid())
391                             Вызывает UE_LOGF(LogXmpp, Warning, "No logged in user found for <%ls>", *UserName)
393                           Иначе
395                             Если (Connection->MultiUserChat().IsValid())
397                               Объявляет — FXmppRoomConfig RoomConfig;
398                               Записывает в RoomConfig.bIsPrivate значение false
399                               Если (IsPrivate == TEXT("1"))
401                                 Записывает в RoomConfig.bIsPrivate значение true
403                               Записывает в RoomConfig.Password значение Password
404                               Вызывает Connection->MultiUserChat()->ConfigureRoom(RoomId, RoomConfig)
409                       Иначе
409                         Если (FParse::Command(&Cmd, TEXT("Refresh")))
411                           Объявляет — FString UserName = FParse::Token(Cmd, false);
412                           Объявляет — FString RoomId = FParse::Token(Cmd, false);
414                           Если (UserName.IsEmpty() || RoomId.IsEmpty())
416                             Вызывает UE_LOGF(LogXmpp, Warning, "Usage: XMPP Muc Refresh <username> <room>")
418                           Иначе
420                             Объявляет — TSharedPtr<IXmppConnection> Connection = GetConnection(UserName);
421                             Если (!Connection.IsValid())
423                               Вызывает UE_LOGF(LogXmpp, Warning, "No logged in user found for <%ls>", *UserName)
425                             Иначе
427                               Если (Connection->MultiUserChat().IsValid())
429                                 Вызывает Connection->MultiUserChat()->RefreshRoomInfo(RoomId)
434                         Иначе
434                           Если (FParse::Command(&Cmd, TEXT("Chat")))
436                             Объявляет — FString UserName = FParse::Token(Cmd, false);
437                             Объявляет — FString RoomId = FParse::Token(Cmd, false);
438                             Объявляет — FString Body = FParse::Token(Cmd, false);
439                             Объявляет — FString ExtraInfo = FParse::Token(Cmd, false);
441                             Если (UserName.IsEmpty() || RoomId.IsEmpty() || Body.IsEmpty())
443                               Вызывает UE_LOGF(LogXmpp, Warning, "Usage: XMPP Muc Chat <username> <room> <body>")
445                             Иначе
447                               Объявляет — TSharedPtr<IXmppConnection> Connection = GetConnection(UserName);
448                               Если (!Connection.IsValid())
450                                 Вызывает UE_LOGF(LogXmpp, Warning, "No logged in user found for <%ls>", *UserName)
452                               Иначе
454                                 Если (Connection->MultiUserChat().IsValid())
456                                   Вызывает Connection->MultiUserChat()->SendChat(RoomId, Body, ExtraInfo)
462                 Возвращает true
464               Иначе
464                 Если (FParse::Command(&Cmd, TEXT("PubSub")))
466                   Если (FParse::Command(&Cmd, TEXT("Create")))
468                     Объявляет — FString UserName = FParse::Token(Cmd, false);
469                     Объявляет — FString NodeId = FParse::Token(Cmd, false);
471                     Если (UserName.IsEmpty() || NodeId.IsEmpty())
473                       Вызывает UE_LOGF(LogXmpp, Warning, "Usage: XMPP PubSub Create <username> <node>")
475                     Иначе
477                       Объявляет — TSharedPtr<IXmppConnection> Connection = GetConnection(UserName);
478                       Если (!Connection.IsValid())
480                         Вызывает UE_LOGF(LogXmpp, Warning, "No logged in user found for <%ls>", *UserName)
482                       Иначе
484                         Если (Connection->PubSub().IsValid())
486                           Объявляет — FXmppPubSubConfig PubSubConfig;
487                           Вызывает Connection->PubSub()->CreateNode(NodeId, PubSubConfig)
492                   Иначе
492                     Если (FParse::Command(&Cmd, TEXT("Destroy")))
494                       Объявляет — FString UserName = FParse::Token(Cmd, false);
495                       Объявляет — FString NodeId = FParse::Token(Cmd, false);
497                       Если (UserName.IsEmpty() || NodeId.IsEmpty())
499                         Вызывает UE_LOGF(LogXmpp, Warning, "Usage: XMPP PubSub Destroy <username> <node>")
501                       Иначе
503                         Объявляет — TSharedPtr<IXmppConnection> Connection = GetConnection(UserName);
504                         Если (!Connection.IsValid())
506                           Вызывает UE_LOGF(LogXmpp, Warning, "No logged in user found for <%ls>", *UserName)
508                         Иначе
510                           Если (Connection->PubSub().IsValid())
512                             Вызывает Connection->PubSub()->DestroyNode(NodeId)
517                     Иначе
517                       Если (FParse::Command(&Cmd, TEXT("Subscribe")))
519                         Объявляет — FString UserName = FParse::Token(Cmd, false);
520                         Объявляет — FString NodeId = FParse::Token(Cmd, false);
522                         Если (UserName.IsEmpty() || NodeId.IsEmpty())
524                           Вызывает UE_LOGF(LogXmpp, Warning, "Usage: XMPP PubSub Subscribe <username> <node>")
526                         Иначе
528                           Объявляет — TSharedPtr<IXmppConnection> Connection = GetConnection(UserName);
529                           Если (!Connection.IsValid())
531                             Вызывает UE_LOGF(LogXmpp, Warning, "No logged in user found for <%ls>", *UserName)
533                           Иначе
535                             Если (Connection->PubSub().IsValid())
537                               Вызывает Connection->PubSub()->Subscribe(NodeId)
542                       Иначе
542                         Если (FParse::Command(&Cmd, TEXT("Unsubscribe")))
544                           Объявляет — FString UserName = FParse::Token(Cmd, false);
545                           Объявляет — FString NodeId = FParse::Token(Cmd, false);
547                           Если (UserName.IsEmpty() || NodeId.IsEmpty())
549                             Вызывает UE_LOGF(LogXmpp, Warning, "Usage: XMPP PubSub Unsubscribe <username> <node>")
551                           Иначе
553                             Объявляет — TSharedPtr<IXmppConnection> Connection = GetConnection(UserName);
554                             Если (!Connection.IsValid())
556                               Вызывает UE_LOGF(LogXmpp, Warning, "No logged in user found for <%ls>", *UserName)
558                             Иначе
560                               Если (Connection->PubSub().IsValid())
562                                 Вызывает Connection->PubSub()->Unsubscribe(NodeId)
567                         Иначе
567                           Если (FParse::Command(&Cmd, TEXT("Publish")))
569                             Объявляет — FString UserName = FParse::Token(Cmd, false);
570                             Объявляет — FString NodeId = FParse::Token(Cmd, false);
571                             Объявляет — FString PayloadStr = FParse::Token(Cmd, false);
573                             Если (UserName.IsEmpty() || NodeId.IsEmpty() || PayloadStr.IsEmpty())
575                               Вызывает UE_LOGF(LogXmpp, Warning, "Usage: XMPP PubSub Publish <username> <node> <text>")
577                             Иначе
579                               Объявляет — TSharedPtr<IXmppConnection> Connection = GetConnection(UserName);
580                               Если (!Connection.IsValid())
582                                 Вызывает UE_LOGF(LogXmpp, Warning, "No logged in user found for <%ls>", *UserName)
584                               Иначе
586                                 Если (Connection->PubSub().IsValid())
588                                   Объявляет — FXmppPubSubMessage Message;
589                                   Записывает в Message.Payload значение PayloadStr
590                                   Вызывает Connection->PubSub()->PublishMessage(NodeId, Message)
596                   Возвращает true
598                 Иначе
598                   Если (FParse::Command(&Cmd, TEXT("LogVerbosity")))
600                     Объявляет — FName Verbosity = *FParse::Token(Cmd, false);
602                     Объявляет — const FName NAME_NoLogging("NoLogging");
603                     Объявляет — const FName NAME_Fatal("Fatal");
604                     Объявляет — const FName NAME_Display("Display");
605                     Объявляет — const FName NAME_Log("Log");
606                     Объявляет — const FName NAME_Verbose("Verbose");
607                     Объявляет — const FName NAME_VeryVerbose("VeryVerbose");
609                     Если (Verbosity == NAME_NoLogging)
611                       Вызывает UE_SET_LOG_VERBOSITY(LogXmpp, NoLogging)
613                     Иначе
613                       Если (Verbosity == NAME_Fatal)
615                         Вызывает UE_SET_LOG_VERBOSITY(LogXmpp, Fatal)
617                       Иначе
617                         Если (Verbosity == NAME_Error)
619                           Вызывает UE_SET_LOG_VERBOSITY(LogXmpp, Error)
621                         Иначе
621                           Если (Verbosity == NAME_Warning)
623                             Вызывает UE_SET_LOG_VERBOSITY(LogXmpp, Warning)
625                           Иначе
625                             Если (Verbosity == NAME_Display)
627                               Вызывает UE_SET_LOG_VERBOSITY(LogXmpp, Display)
629                             Иначе
629                               Если (Verbosity == NAME_Log)
631                                 Вызывает UE_SET_LOG_VERBOSITY(LogXmpp, Log)
633                               Иначе
633                                 Если (Verbosity == NAME_Verbose)
635                                   Вызывает UE_SET_LOG_VERBOSITY(LogXmpp, Verbose)
637                                 Иначе
637                                   Если (Verbosity == NAME_VeryVerbose)
639                                     Вызывает UE_SET_LOG_VERBOSITY(LogXmpp, VeryVerbose)
641                     Возвращает true
643                   Иначе
643                     Если (FParse::Command(&Cmd, TEXT("Dump")))
645                       Вызывает UE_LOGF(LogXmpp, Warning, "Dumping %d XMPP connections: ", ActiveConnections.Num())
646                       Перебор — for (const auto& Pair : ActiveConnections)
648                         Объявляет — const TSharedRef<IXmppConnection>& Connection = Pair.Value;
649                         Вызывает Connection->DumpState()
651                       Возвращает true
654 Возвращает false
```

<a id="sym-1505857"></a>

## FXmppModule::Exec_Runtime

Source/Runtime/Online/XMPP/Private/XmppModule.cpp, строка 657 · function

```
bool FXmppModule::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 657–665

```
660 Если (FParse::Command(&Cmd, TEXT("XMPP")))
662   Возвращает HandleXmppCommand( Cmd, Ar )
664 Возвращает false
```

<a id="sym-1505858"></a>

## FXmppModule::Get

Source/Runtime/Online/XMPP/Private/XmppModule.cpp, строка 667 · function

```
FXmppModule & FXmppModule::Get()
```

Границы Ctags · строки 667–676

```
669 Если (Singleton == nullptr)
671   Вызывает check(IsInGameThread())
672   Вызывает FModuleManager::LoadModuleChecked<FXmppModule>("XMPP")
674 Вызывает check(Singleton != nullptr)
675 Возвращает *Singleton
```

<a id="sym-1505859"></a>

## FXmppModule::IsAvailable

Source/Runtime/Online/XMPP/Private/XmppModule.cpp, строка 678 · function

```
bool FXmppModule::IsAvailable()
```

Результат определяет оператор != для левого операнда Singleton и правого операнда nullptr.

AST · строки 678–681

```
680 Возвращает Singleton != nullptr
```

<a id="sym-1505860"></a>

## FXmppModule::CreateConnection

Source/Runtime/Online/XMPP/Private/XmppModule.cpp, строка 683 · function

```
TSharedRef<IXmppConnection> FXmppModule::CreateConnection(const FString & UserId)
```

AST с фрагментами · строки 683–709

```
685 Объявляет — TSharedPtr<IXmppConnection> Connection = GetConnection(UserId);
686 Если (Connection.IsValid())
688   Возвращает Connection.ToSharedRef()
690 Иначе
692   Ветка препроцессора — #if WITH_XMPP_STROPHE
693     Если (bEnabled)
695       Записывает в Connection значение FXmppStrophe::CreateConnection()
697     Фрагмент с неоднозначным синтаксисом — else
700   Записывает в Connection значение FXmppNull::CreateConnection()
703   Объявляет — TSharedRef<IXmppConnection> ConnectionRef = Connection.ToSharedRef();
704   Вызывает ActiveConnections.Add(UserId, ConnectionRef)
705   Вызывает OnXmppConnectionCreated.Broadcast(ConnectionRef)
707   Возвращает ConnectionRef
```

<a id="sym-1505861"></a>

## FXmppModule::GetConnection

Source/Runtime/Online/XMPP/Private/XmppModule.cpp, строка 711 · function

```
TSharedPtr<IXmppConnection> FXmppModule::GetConnection(const FString & UserId) const
```

AST · строки 711–722

```
713 Объявляет — TSharedPtr<IXmppConnection> Result;
715 Объявляет — const TSharedRef<IXmppConnection>* Found = ActiveConnections.Find(UserId);
716 Если (Found != nullptr)
718   Записывает в Result значение *Found
721 Возвращает Result
```

<a id="sym-1505862"></a>

## FXmppModule::RemoveConnection

Source/Runtime/Online/XMPP/Private/XmppModule.cpp, строка 724 · function

```
void FXmppModule::RemoveConnection(const FString & UserId)
```

AST · строки 724–735

```
726 Объявляет — TSharedPtr<IXmppConnection> Existing = GetConnection(UserId);
727 Если (Existing.IsValid())
729   Вызывает CleanupConnection(Existing.ToSharedRef())
731   Вызывает PendingRemovals.Add(Existing)
734 Вызывает ActiveConnections.Remove(UserId)
```

<a id="sym-1505863"></a>

## FXmppModule::Tick

Source/Runtime/Online/XMPP/Private/XmppModule.cpp, строка 737 · function

```
bool FXmppModule::Tick(float DeltaTime)
```

AST · строки 737–742

```
739 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FXmppModule_Tick)
740 Вызывает ProcessPendingRemovals()
741 Возвращает true
```

<a id="sym-1505864"></a>

## FXmppModule::ProcessPendingRemovals

Source/Runtime/Online/XMPP/Private/XmppModule.cpp, строка 744 · function

```
void FXmppModule::ProcessPendingRemovals()
```

AST · строки 744–750

```
746 Если (PendingRemovals.Num() > 0)
748   Вызывает PendingRemovals.Empty()
```

<a id="sym-1505865"></a>

## FXmppModule::RemoveConnection

Source/Runtime/Online/XMPP/Private/XmppModule.cpp, строка 752 · function

```
void FXmppModule::RemoveConnection(const TSharedRef<IXmppConnection> & Connection)
```

AST · строки 752–763

```
754 Цикл — for (auto It = ActiveConnections.CreateIterator(); It; ++It)
756   Если (It.Value() == Connection)
758     Вызывает CleanupConnection(Connection)
759     Вызывает It.RemoveCurrent()
760     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1505866"></a>

## FXmppModule::CleanupConnection

Source/Runtime/Online/XMPP/Private/XmppModule.cpp, строка 765 · function

```
void FXmppModule::CleanupConnection(const TSharedRef<class IXmppConnection> & Connection)
```

AST · строки 765–768

```
766 Пустое тело функции.
```

<a id="sym-1505867"></a>

## FXmppModule::OnXmppRoomCreated

Source/Runtime/Online/XMPP/Private/XmppModule.cpp, строка 770 · function

```
void FXmppModule::OnXmppRoomCreated(const TSharedRef<IXmppConnection> & Connection,bool bSuccess,const FXmppRoomId & RoomId,const FString & Error)
```

AST · строки 770–775

```
772 Вызывает Connection->MultiUserChat()->OnRoomCreated().RemoveAll(this)
774 Вызывает UE_LOGF(LogXmpp, Log, "FXmppModule::OnXmppRoomCreated - entered - user(%ls) room(%ls)", *Connection->GetUserJid().Id, *RoomId)
```

<a id="sym-1505868"></a>

## FXmppModule::OnXmppRoomConfigured

Source/Runtime/Online/XMPP/Private/XmppModule.cpp, строка 777 · function

```
void FXmppModule::OnXmppRoomConfigured(const TSharedRef<IXmppConnection> & Connection,bool bSuccess,const FXmppRoomId & RoomId,const FString & Error)
```

AST · строки 777–782

```
779 Вызывает Connection->MultiUserChat()->OnRoomConfigured().RemoveAll(this)
781 Вызывает UE_LOGF(LogXmpp, Log, "FXmppModule::OnXmppRoomConfigured - entered - user(%ls) room(%ls)", *Connection->GetUserJid().Id, *RoomId)
```

<a id="sym-1505869"></a>

## FXmppConnectionNull::SetServer

Source/Runtime/Online/XMPP/Private/XmppNull.cpp, строка 14 · function

```
void FXmppConnectionNull::SetServer(const FXmppServer & Server)
```

AST · строки 14–15

```
15 Пустое тело функции.
```

<a id="sym-1505870"></a>

## FXmppConnectionNull::GetServer

Source/Runtime/Online/XMPP/Private/XmppNull.cpp, строка 16 · function

```
const FXmppServer & FXmppConnectionNull::GetServer() const
```

Границы Ctags · строки 16–19

```
18 Возвращает ServerConfig
```

<a id="sym-1505871"></a>

## FXmppConnectionNull::Login

Source/Runtime/Online/XMPP/Private/XmppNull.cpp, строка 20 · function

```
void FXmppConnectionNull::Login(const FString & UserId,const FString & Auth)
```

AST · строки 20–24

```
22 Записывает в UserJid.Id значение UserId
23 Вызывает OnLoginComplete().Broadcast(UserJid, false, TEXT("not implemented"))
```

<a id="sym-1505872"></a>

## FXmppConnectionNull::Logout

Source/Runtime/Online/XMPP/Private/XmppNull.cpp, строка 25 · function

```
void FXmppConnectionNull::Logout()
```

AST · строки 25–28

```
27 Вызывает OnLogoutComplete().Broadcast(UserJid, false, TEXT("not implemented"))
```

<a id="sym-1505873"></a>

## FXmppConnectionNull::GetLoginStatus

Source/Runtime/Online/XMPP/Private/XmppNull.cpp, строка 29 · function

```
EXmppLoginStatus::Type FXmppConnectionNull::GetLoginStatus() const
```

AST · строки 29–32

```
31 Возвращает EXmppLoginStatus::LoggedOut
```

<a id="sym-1505874"></a>

## FXmppConnectionNull::GetUserJid

Source/Runtime/Online/XMPP/Private/XmppNull.cpp, строка 33 · function

```
const FXmppUserJid & FXmppConnectionNull::GetUserJid() const
```

Границы Ctags · строки 33–36

```
35 Возвращает UserJid
```

<a id="sym-1505875"></a>

## FXmppConnectionNull::OnLoginComplete

Source/Runtime/Online/XMPP/Private/XmppNull.cpp, строка 37 · function

```
FOnXmppLoginComplete & FXmppConnectionNull::OnLoginComplete()
```

Границы Ctags · строки 37–37

```
37 Возвращает OnXmppLoginCompleteDelegate
```

<a id="sym-1505876"></a>

## FXmppConnectionNull::OnLoginChanged

Source/Runtime/Online/XMPP/Private/XmppNull.cpp, строка 38 · function

```
FOnXmppLoginChanged & FXmppConnectionNull::OnLoginChanged()
```

Границы Ctags · строки 38–38

```
38 Возвращает OnXmppLoginChangedDelegate
```

<a id="sym-1505877"></a>

## FXmppConnectionNull::OnLogoutComplete

Source/Runtime/Online/XMPP/Private/XmppNull.cpp, строка 39 · function

```
FOnXmppLogoutComplete & FXmppConnectionNull::OnLogoutComplete()
```

Границы Ctags · строки 39–39

```
39 Возвращает OnXmppLogoutCompleteDelegate
```

<a id="sym-1505878"></a>

## FXmppConnectionNull::OnStanzaSent

Source/Runtime/Online/XMPP/Private/XmppNull.cpp, строка 40 · function

```
FOnXmppStanzaSent & FXmppConnectionNull::OnStanzaSent()
```

Границы Ctags · строки 40–40

```
40 Возвращает OnXmppStanzaSentDelegate
```

<a id="sym-1505879"></a>

## FXmppConnectionNull::OnStanzaReceived

Source/Runtime/Online/XMPP/Private/XmppNull.cpp, строка 41 · function

```
FOnXmppStanzaReceived & FXmppConnectionNull::OnStanzaReceived()
```

Границы Ctags · строки 41–41

```
41 Возвращает OnXmppStanzaReceivedDelegate
```

<a id="sym-1505880"></a>

## FXmppConnectionNull::Presence

Source/Runtime/Online/XMPP/Private/XmppNull.cpp, строка 43 · function

```
IXmppPresencePtr FXmppConnectionNull::Presence()
```

AST · строки 43–43

```
43 Возвращает NULL
```

<a id="sym-1505881"></a>

## FXmppConnectionNull::PubSub

Source/Runtime/Online/XMPP/Private/XmppNull.cpp, строка 44 · function

```
IXmppPubSubPtr FXmppConnectionNull::PubSub()
```

AST · строки 44–44

```
44 Возвращает NULL
```

<a id="sym-1505882"></a>

## FXmppConnectionNull::Messages

Source/Runtime/Online/XMPP/Private/XmppNull.cpp, строка 45 · function

```
IXmppMessagesPtr FXmppConnectionNull::Messages()
```

AST · строки 45–45

```
45 Возвращает NULL
```

<a id="sym-1505883"></a>

## FXmppConnectionNull::MultiUserChat

Source/Runtime/Online/XMPP/Private/XmppNull.cpp, строка 46 · function

```
IXmppMultiUserChatPtr FXmppConnectionNull::MultiUserChat()
```

AST · строки 46–46

```
46 Возвращает NULL
```

<a id="sym-1505884"></a>

## FXmppConnectionNull::PrivateChat

Source/Runtime/Online/XMPP/Private/XmppNull.cpp, строка 47 · function

```
IXmppChatPtr FXmppConnectionNull::PrivateChat()
```

AST · строки 47–47

```
47 Возвращает NULL
```

<a id="sym-1505885"></a>

## FXmppConnectionNull::DumpState

Source/Runtime/Online/XMPP/Private/XmppNull.cpp, строка 49 · function

```
void FXmppConnectionNull::DumpState() const
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1505886"></a>

## FXmppConnectionNull::FXmppConnectionNull

Source/Runtime/Online/XMPP/Private/XmppNull.cpp, строка 53 · function

```
FXmppConnectionNull::FXmppConnectionNull()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1505887"></a>

## FXmppConnectionNull::~FXmppConnectionNull

Source/Runtime/Online/XMPP/Private/XmppNull.cpp, строка 54 · function

```
FXmppConnectionNull::~FXmppConnectionNull()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1505888"></a>

## FXmppNull::CreateConnection

Source/Runtime/Online/XMPP/Private/XmppNull.cpp, строка 70 · function

```
TSharedRef<IXmppConnection> FXmppNull::CreateConnection()
```

AST · строки 70–75

```
72 Вызывает UE_LOGF(LogXmpp, Warning, "Xmpp not implemented. Creating FXmppNull connection")
74 Возвращает MakeShareable(new FXmppConnectionNull())
```

<a id="sym-1505889"></a>

## FXmppNull::CreateConnection

Source/Runtime/Online/XMPP/Private/XmppNull.h, строка 14 · prototype

```
TSharedRef<class IXmppConnection> FXmppNull::CreateConnection()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505888)

<a id="sym-1505890"></a>

## StropheStanzaEventHandler

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.cpp, строка 17 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END int StropheStanzaEventHandler(xmpp_conn_t * const UnusedPtr,xmpp_stanza_t * const EventStanza,void * const VoidConnectionPtr)
```

AST · строки 17–33

```
19 Вызывает check(VoidConnectionPtr != nullptr)
21 Объявляет — const FStropheStanza IncomingStanza(EventStanza);
24 Объявляет — static const FString LoginSessionStanza("_xmpp_session1");
25 Если (IncomingStanza.GetId() != LoginSessionStanza)
28   Объявляет — FXmppConnectionStrophe* const ConnectionPtr = static_cast<FXmppConnectionStrophe* const>(VoidConnectionPtr);
29   Вызывает ConnectionPtr->ReceiveStanza(IncomingStanza)
32 Возвращает 1
```

<a id="sym-1505891"></a>

## StropheConnectionEventHandler

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.cpp, строка 35 · function

```
void StropheConnectionEventHandler(xmpp_conn_t * const UnusedPtr,const xmpp_conn_event_t ConnectionEvent,const int ErrorNo,xmpp_stream_error_t * const StreamError,void * const VoidConnectionPtr)
```

AST · строки 35–68

```
41 Вызывает check(VoidConnectionPtr != nullptr)
42 Объявляет — FXmppConnectionStrophe* const ConnectionPtr = static_cast<FXmppConnectionStrophe* const>(VoidConnectionPtr);
44 Объявляет — EStropheConnectionEvent Event = EStropheConnectionEvent::Fail;
45 Выбор ветви — switch (ConnectionEvent)
47   Ветка XMPP_CONN_CONNECT
48     Записывает в Event значение EStropheConnectionEvent::Connect
49     Выходит из ближайшего цикла или switch — break;
50   Ветка XMPP_CONN_RAW_CONNECT
51     Записывает в Event значение EStropheConnectionEvent::RawConnect
52     Выходит из ближайшего цикла или switch — break;
53   Ветка XMPP_CONN_DISCONNECT
54     Записывает в Event значение EStropheConnectionEvent::Disconnect
55     Выходит из ближайшего цикла или switch — break;
56   Ветка XMPP_CONN_FAIL
57     Записывает в Event значение EStropheConnectionEvent::Fail
58     Выходит из ближайшего цикла или switch — break;
61 Вызывает ConnectionPtr->ReceiveConnectionStateChange(Event)
63 Если (StreamError != nullptr)
65   Объявляет — const FStropheError Error(*StreamError, ErrorNo);
66   Вызывает ConnectionPtr->ReceiveConnectionError(Error, Event)
```

<a id="sym-1505892"></a>

## FStropheConnection::FStropheConnection

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.cpp, строка 70 · function

```
FStropheConnection::FStropheConnection(FStropheContext & InContext)
```

AST · строки 70–81

```
71 Инициализирует — : Context(InContext) , XmppConnectionPtr(nullptr) , ConnectionTimeoutSeconds(30) , ConnectionPingIntervalSeconds(60)
76 Записывает в XmppConnectionPtr значение xmpp_conn_new(Context.GetContextPtr())
77 Вызывает check(XmppConnectionPtr)
80 Вызывает xmpp_conn_set_keepalive(XmppConnectionPtr, ConnectionTimeoutSeconds, ConnectionPingIntervalSeconds)
```

<a id="sym-1505893"></a>

## FStropheConnection::~FStropheConnection

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.cpp, строка 83 · function

```
FStropheConnection::~FStropheConnection()
```

AST · строки 83–89

```
85 Вызывает check(XmppConnectionPtr != nullptr)
87 Вызывает xmpp_conn_release(XmppConnectionPtr)
88 Записывает в XmppConnectionPtr значение nullptr
```

<a id="sym-1505894"></a>

## FStropheConnection::GetTimeout

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.cpp, строка 91 · function

```
int32 FStropheConnection::GetTimeout() const
```

AST · строки 91–94

```
93 Возвращает ConnectionTimeoutSeconds
```

<a id="sym-1505895"></a>

## FStropheConnection::GetPingInterval

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.cpp, строка 96 · function

```
int32 FStropheConnection::GetPingInterval() const
```

AST · строки 96–99

```
98 Возвращает ConnectionPingIntervalSeconds
```

<a id="sym-1505896"></a>

## FStropheConnection::SetKeepAlive

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.cpp, строка 101 · function

```
void FStropheConnection::SetKeepAlive(int32 Timeout,int32 PingInterval)
```

AST · строки 101–107

```
103 Записывает в ConnectionTimeoutSeconds значение Timeout
104 Записывает в ConnectionPingIntervalSeconds значение PingInterval
106 Вызывает xmpp_conn_set_keepalive(XmppConnectionPtr, ConnectionTimeoutSeconds, ConnectionPingIntervalSeconds)
```

<a id="sym-1505897"></a>

## FStropheConnection::GetUserId

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.cpp, строка 109 · function

```
FString FStropheConnection::GetUserId() const
```

AST · строки 109–112

```
111 Возвращает FString(UTF8_TO_TCHAR(xmpp_conn_get_jid(XmppConnectionPtr)))
```

<a id="sym-1505898"></a>

## FStropheConnection::SetUserId

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.cpp, строка 114 · function

```
void FStropheConnection::SetUserId(const FXmppUserJid & NewUserJid)
```

AST · строки 114–117

```
116 Вызывает SetUserId(NewUserJid.GetFullPath())
```

<a id="sym-1505899"></a>

## FStropheConnection::SetUserId

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.cpp, строка 119 · function

```
void FStropheConnection::SetUserId(const FString & NewUserId)
```

AST · строки 119–122

```
121 Вызывает xmpp_conn_set_jid(XmppConnectionPtr, TCHAR_TO_UTF8(*NewUserId))
```

<a id="sym-1505900"></a>

## FStropheConnection::GetPassword

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.cpp, строка 124 · function

```
FString FStropheConnection::GetPassword() const
```

AST · строки 124–127

```
126 Возвращает FString(UTF8_TO_TCHAR(xmpp_conn_get_pass(XmppConnectionPtr)))
```

<a id="sym-1505901"></a>

## FStropheConnection::SetPassword

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.cpp, строка 129 · function

```
void FStropheConnection::SetPassword(const FString & NewPassword)
```

AST · строки 129–132

```
131 Вызывает xmpp_conn_set_pass(XmppConnectionPtr, TCHAR_TO_UTF8(*NewPassword))
```

<a id="sym-1505902"></a>

## FStropheConnection::Connect

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.cpp, строка 134 · function

```
bool FStropheConnection::Connect(const FString & Domain,uint16 Port,FXmppConnectionStrophe & ConnectionManager)
```

AST · строки 134–145

```
136 Объявляет — bool bSuccess = true;
138 Если (xmpp_connect_client(XmppConnectionPtr, TCHAR_TO_UTF8(*Domain), Port, StropheConnectionEventHandler, &ConnectionManager) != XMPP_EOK)
140   Вызывает UE_LOGF(LogXmpp, Error, "Failed to connect to host %ls:%d", *Domain, Port)
141   Записывает в bSuccess значение false
144 Возвращает bSuccess
```

<a id="sym-1505903"></a>

## FStropheConnection::Disconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.cpp, строка 147 · function

```
void FStropheConnection::Disconnect()
```

Передаёт управление xmpp_disconnect с аргументами XmppConnectionPtr. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает xmpp_disconnect(XmppConnectionPtr)
```

<a id="sym-1505904"></a>

## FStropheConnection::SendStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.cpp, строка 152 · function

```
bool FStropheConnection::SendStanza(const FStropheStanza & Stanza)
```

AST · строки 152–161

```
154 Если (GetConnectionState() != EStropheConnectionState::Connected)
156   Возвращает false
159 Вызывает xmpp_send(XmppConnectionPtr, Stanza.GetStanzaPtr())
160 Возвращает true
```

<a id="sym-1505905"></a>

## FStropheConnection::XmppThreadTick

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.cpp, строка 163 · function

```
void FStropheConnection::XmppThreadTick()
```

AST · строки 163–173

```
165 Объявляет — constexpr const int32 DefaultTimeoutMs = 5;
166 Объявляет — constexpr const float DefaultTimeBetweenPollsSec = 0.005f;
169 Вызывает xmpp_run_once(Context.GetContextPtr(), DefaultTimeoutMs)
172 Вызывает FPlatformProcess::Sleep(DefaultTimeBetweenPollsSec)
```

<a id="sym-1505906"></a>

## FStropheConnection::RegisterStropheHandler

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.cpp, строка 175 · function

```
void FStropheConnection::RegisterStropheHandler(FXmppConnectionStrophe & ConnectionManager)
```

Передаёт управление xmpp_handler_add с аргументами XmppConnectionPtr, StropheStanzaEventHandler, nullptr, nullptr, nullptr, &ConnectionManager. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает xmpp_handler_add(XmppConnectionPtr, StropheStanzaEventHandler, nullptr, nullptr, nullptr, &ConnectionManager)
```

<a id="sym-1505907"></a>

## FStropheConnection::RemoveStropheHandler

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.cpp, строка 180 · function

```
void FStropheConnection::RemoveStropheHandler()
```

Передаёт управление xmpp_handler_delete с аргументами XmppConnectionPtr, StropheStanzaEventHandler. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает xmpp_handler_delete(XmppConnectionPtr, StropheStanzaEventHandler)
```

<a id="sym-1505908"></a>

## FStropheConnection::GetConnectionState

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.cpp, строка 185 · function

```
EStropheConnectionState FStropheConnection::GetConnectionState() const
```

AST · строки 185–202

```
187 Если (xmpp_conn_is_connected(XmppConnectionPtr) != 0)
189   Возвращает EStropheConnectionState::Connected
191 Иначе
191   Если (xmpp_conn_is_disconnected(XmppConnectionPtr) != 0)
193     Возвращает EStropheConnectionState::Disconnected
195   Иначе
195     Если (xmpp_conn_is_connecting(XmppConnectionPtr) != 0)
197       Возвращает EStropheConnectionState::Connecting
200 Вызывает checkf(false, TEXT("Missing libstrophe xmpp connection state"))
201 Возвращает EStropheConnectionState::Unknown
```

<a id="sym-1505909"></a>

## FStropheConnection::FStropheConnection

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.h, строка 36 · prototype

```
FStropheConnection::FStropheConnection(FStropheContext & InContext)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505892)

<a id="sym-1505910"></a>

## FStropheConnection::~FStropheConnection

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.h, строка 37 · prototype

```
FStropheConnection::~FStropheConnection()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505893)

<a id="sym-1505911"></a>

## FStropheConnection::FStropheConnection

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.h, строка 40 · prototype

```
FStropheConnection::FStropheConnection(const FStropheConnection & Other)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1505912"></a>

## FStropheConnection::FStropheConnection

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.h, строка 41 · prototype

```
FStropheConnection::FStropheConnection(FStropheConnection && Other)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1505913"></a>

## FStropheConnection::operator =

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.h, строка 42 · prototype

```
FStropheConnection & FStropheConnection::operator =(const FStropheConnection & Other)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1505914"></a>

## FStropheConnection::operator =

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.h, строка 43 · prototype

```
FStropheConnection & FStropheConnection::operator =(FStropheConnection && Other)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1505915"></a>

## FStropheConnection::GetTimeout

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.h, строка 46 · prototype

```
int32 FStropheConnection::GetTimeout() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505894)

Комментарий исходника

```
Get server timeout in milliseconds
```

<a id="sym-1505916"></a>

## FStropheConnection::GetPingInterval

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.h, строка 48 · prototype

```
int32 FStropheConnection::GetPingInterval() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505895)

Комментарий исходника

```
Get ping interval in milliseconds
```

<a id="sym-1505917"></a>

## FStropheConnection::SetKeepAlive

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.h, строка 50 · prototype

```
void FStropheConnection::SetKeepAlive(int32 Timeout,int32 PingInterval)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505896)

Комментарий исходника

```
Set KeepAlive information in milliseconds
```

<a id="sym-1505918"></a>

## FStropheConnection::GetUserId

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.h, строка 53 · prototype

```
FString FStropheConnection::GetUserId() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505897)

Комментарий исходника

```
Get our current user
```

<a id="sym-1505919"></a>

## FStropheConnection::SetUserId

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.h, строка 55 · prototype

```
void FStropheConnection::SetUserId(const FXmppUserJid & NewUserJid)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505898)

Комментарий исходника

```
Set our current user
```

<a id="sym-1505920"></a>

## FStropheConnection::SetUserId

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.h, строка 56 · prototype

```
void FStropheConnection::SetUserId(const FString & NewUserId)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505899)

<a id="sym-1505921"></a>

## FStropheConnection::GetPassword

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.h, строка 59 · prototype

```
FString FStropheConnection::GetPassword() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505900)

Комментарий исходника

```
Get our current password/auth
```

<a id="sym-1505922"></a>

## FStropheConnection::SetPassword

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.h, строка 61 · prototype

```
void FStropheConnection::SetPassword(const FString & NewPassword)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505901)

Комментарий исходника

```
Set our current password/auth
```

<a id="sym-1505923"></a>

## FStropheConnection::Connect

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.h, строка 64 · prototype

```
bool FStropheConnection::Connect(const FString & Domain,uint16 Port,FXmppConnectionStrophe & ConnectionManager)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505902)

Комментарий исходника

```
Connect to specified domain/port; will use previously set user/pass information
```

<a id="sym-1505924"></a>

## FStropheConnection::Disconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.h, строка 66 · prototype

```
void FStropheConnection::Disconnect()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505903)

Комментарий исходника

```
Disconnect from the server
```

<a id="sym-1505925"></a>

## FStropheConnection::SendStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.h, строка 69 · prototype

```
bool FStropheConnection::SendStanza(const FStropheStanza & Stanza)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505904)

Комментарий исходника

```
Queue a stanza to be sent
```

<a id="sym-1505926"></a>

## FStropheConnection::XmppThreadTick

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.h, строка 72 · prototype

```
void FStropheConnection::XmppThreadTick()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505905)

Комментарий исходника

```
Tick to process events
```

<a id="sym-1505927"></a>

## FStropheConnection::RegisterStropheHandler

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.h, строка 75 · prototype

```
void FStropheConnection::RegisterStropheHandler(FXmppConnectionStrophe & ConnectionManager)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505906)

Комментарий исходника

```
Manage Strophe event handlers
```

<a id="sym-1505928"></a>

## FStropheConnection::RemoveStropheHandler

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.h, строка 76 · prototype

```
void FStropheConnection::RemoveStropheHandler()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505907)

<a id="sym-1505929"></a>

## FStropheConnection::GetContextPtr

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.h, строка 79 · function

```
xmpp_ctx_t * FStropheConnection::GetContextPtr() const
```

Возвращает результат Context.GetContextPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает Context.GetContextPtr()
```

<a id="sym-1505930"></a>

## FStropheConnection::GetConnectionState

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheConnection.h, строка 82 · prototype

```
EStropheConnectionState FStropheConnection::GetConnectionState() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505908)

Комментарий исходника

```
Get our current connection state
```

<a id="sym-1505931"></a>

## StropheLogger

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheContext.cpp, строка 13 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END void StropheLogger(void * const UnusedContextPtr,const xmpp_log_level_t StropheLogLevel,const char * const Area,const char * const Message)
```

AST · строки 13–35

```
18 Объявляет — const uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
20 Выбор ветви — switch (StropheLogLevel)
22   Ветка XMPP_LEVEL_DEBUG
23     Вызывает UE_LOGF(LogXmpp, VeryVerbose, "libstrophe[%u] %ls debug: %ls", ThreadId, UTF8_TO_TCHAR(Area), UTF8_TO_TCHAR(Message))
24     Выходит из ближайшего цикла или switch — break;
25   Ветка XMPP_LEVEL_INFO
26     Вызывает UE_LOGF(LogXmpp, Log, "libstrophe[%u] %ls info: %ls", ThreadId, UTF8_TO_TCHAR(Area), UTF8_TO_TCHAR(Message))
27     Выходит из ближайшего цикла или switch — break;
28   Ветка XMPP_LEVEL_WARN
29     Вызывает UE_LOGF(LogXmpp, Warning, "libstrophe[%u] %ls warning: %ls", ThreadId, UTF8_TO_TCHAR(Area), UTF8_TO_TCHAR(Message))
30     Выходит из ближайшего цикла или switch — break;
31   Ветка XMPP_LEVEL_ERROR
32     Вызывает UE_LOGF(LogXmpp, Error, "libstrophe[%u] %ls error: %ls", ThreadId, UTF8_TO_TCHAR(Area), UTF8_TO_TCHAR(Message))
33     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1505932"></a>

## StropheAlloc

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheContext.cpp, строка 37 · function

```
void * StropheAlloc(const size_t Size,void * const Userdata)
```

Возвращает результат FMemory::Malloc с аргументами Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает FMemory::Malloc(Size)
```

<a id="sym-1505933"></a>

## StropheFree

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheContext.cpp, строка 42 · function

```
void StropheFree(void * Ptr,void * const Userdata)
```

Передаёт управление FMemory::Free с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает FMemory::Free(Ptr)
```

<a id="sym-1505934"></a>

## StropheRealloc

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheContext.cpp, строка 47 · function

```
void * StropheRealloc(void * Ptr,const size_t Size,void * const Userdata)
```

Возвращает результат FMemory::Realloc с аргументами Ptr, Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает FMemory::Realloc(Ptr, Size)
```

<a id="sym-1505935"></a>

## FStropheContext::FStropheContext

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheContext.cpp, строка 52 · function

```
FStropheContext::FStropheContext()
```

AST · строки 52–60

```
53 Инициализирует — : XmppContextPtr(nullptr)
55 Объявляет — static const xmpp_mem_t MemoryAllocatorOptions = { StropheAlloc, StropheFree, StropheRealloc, nullptr };
56 Объявляет — static const xmpp_log_t LoggingOptions = {StropheLogger, nullptr};
58 Записывает в XmppContextPtr значение xmpp_ctx_new(&MemoryAllocatorOptions, &LoggingOptions)
59 Вызывает check(XmppContextPtr != nullptr)
```

<a id="sym-1505936"></a>

## FStropheContext::~FStropheContext

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheContext.cpp, строка 62 · function

```
FStropheContext::~FStropheContext()
```

AST · строки 62–69

```
64 Если (XmppContextPtr != nullptr)
66   Вызывает xmpp_ctx_free(XmppContextPtr)
67   Записывает в XmppContextPtr значение nullptr
```

<a id="sym-1505937"></a>

## FStropheContext::FStropheContext

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheContext.h, строка 12 · prototype

```
FStropheContext::FStropheContext()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505935)

<a id="sym-1505938"></a>

## FStropheContext::~FStropheContext

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheContext.h, строка 13 · prototype

```
FStropheContext::~FStropheContext()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505936)

<a id="sym-1505939"></a>

## FStropheContext::FStropheContext

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheContext.h, строка 16 · prototype

```
FStropheContext::FStropheContext(const FStropheContext & Other)
```

Явное объявление · строки 16–16

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1505940"></a>

## FStropheContext::FStropheContext

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheContext.h, строка 17 · prototype

```
FStropheContext::FStropheContext(FStropheContext && Other)
```

Явное объявление · строки 17–17

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1505941"></a>

## FStropheContext::operator =

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheContext.h, строка 18 · prototype

```
FStropheContext & FStropheContext::operator =(const FStropheContext & Other)
```

Явное объявление · строки 18–18

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1505942"></a>

## FStropheContext::operator =

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheContext.h, строка 19 · prototype

```
FStropheContext & FStropheContext::operator =(FStropheContext && Other)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1505943"></a>

## FStropheContext::GetContextPtr

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheContext.h, строка 21 · function

```
xmpp_ctx_t * FStropheContext::GetContextPtr() const
```

AST · строки 21–21

```
21 Возвращает XmppContextPtr
```

<a id="sym-1505944"></a>

## FStropheError::FStropheError

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheError.cpp, строка 11 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FStropheError::FStropheError(const xmpp_stream_error_t & StreamError,int32 InErrorNumber)
```

AST · строки 11–17

```
12 Инициализирует — : ErrorType(ConvertStropheError(StreamError.type)) , ErrorString(UTF8_TO_TCHAR(StreamError.text)) , ErrorNumber(InErrorNumber) , ErrorStanza(StreamError.stanza)
16 Пустое тело функции.
```

<a id="sym-1505945"></a>

## FStropheError::GetErrorType

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheError.cpp, строка 19 · function

```
EStropheErrorType FStropheError::GetErrorType() const
```

AST · строки 19–22

```
21 Возвращает ErrorType
```

<a id="sym-1505946"></a>

## FStropheError::GetErrorString

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheError.cpp, строка 24 · function

```
const FString & FStropheError::GetErrorString() const
```

Границы Ctags · строки 24–27

```
26 Возвращает ErrorString
```

<a id="sym-1505947"></a>

## FStropheError::GetErrorNumber

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheError.cpp, строка 29 · function

```
int32 FStropheError::GetErrorNumber() const
```

AST · строки 29–32

```
31 Возвращает ErrorNumber
```

<a id="sym-1505948"></a>

## FStropheError::GetStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheError.cpp, строка 34 · function

```
const FStropheStanza & FStropheError::GetStanza() const
```

Границы Ctags · строки 34–37

```
36 Возвращает ErrorStanza
```

<a id="sym-1505949"></a>

## FStropheError::ConvertStropheError

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheError.cpp, строка 39 · function

```
EStropheErrorType FStropheError::ConvertStropheError(xmpp_error_type_t InErrorType)
```

AST · строки 39–94

```
41 Выбор ветви — switch (InErrorType)
43   Ветка XMPP_SE_BAD_FORMAT
44     Возвращает EStropheErrorType::BadFormat
45   Ветка XMPP_SE_BAD_NS_PREFIX
46     Возвращает EStropheErrorType::BadNSPrefix
47   Ветка XMPP_SE_CONFLICT
48     Возвращает EStropheErrorType::Conflict
49   Ветка XMPP_SE_CONN_TIMEOUT
50     Возвращает EStropheErrorType::ConnectionTimeout
51   Ветка XMPP_SE_HOST_GONE
52     Возвращает EStropheErrorType::HostGone
53   Ветка XMPP_SE_HOST_UNKNOWN
54     Возвращает EStropheErrorType::HostUnknown
55   Ветка XMPP_SE_IMPROPER_ADDR
56     Возвращает EStropheErrorType::ImproperAddr
57   Ветка XMPP_SE_INTERNAL_SERVER_ERROR
58     Возвращает EStropheErrorType::InternalServerError
59   Ветка XMPP_SE_INVALID_FROM
60     Возвращает EStropheErrorType::InvalidFrom
61   Ветка XMPP_SE_INVALID_ID
62     Возвращает EStropheErrorType::InvalidId
63   Ветка XMPP_SE_INVALID_NS
64     Возвращает EStropheErrorType::InvalidNS
65   Ветка XMPP_SE_INVALID_XML
66     Возвращает EStropheErrorType::InvalidXML
67   Ветка XMPP_SE_NOT_AUTHORIZED
68     Возвращает EStropheErrorType::NotAuthorized
69   Ветка XMPP_SE_POLICY_VIOLATION
70     Возвращает EStropheErrorType::PolicyViolation
71   Ветка XMPP_SE_REMOTE_CONN_FAILED
72     Возвращает EStropheErrorType::RemoteConnectionFailed
73   Ветка XMPP_SE_RESOURCE_CONSTRAINT
74     Возвращает EStropheErrorType::ResourceConstraint
75   Ветка XMPP_SE_RESTRICTED_XML
76     Возвращает EStropheErrorType::RestrictedXML
77   Ветка XMPP_SE_SEE_OTHER_HOST
78     Возвращает EStropheErrorType::SeeOtherHost
79   Ветка XMPP_SE_SYSTEM_SHUTDOWN
80     Возвращает EStropheErrorType::SystemShutdown
81   Ветка XMPP_SE_UNDEFINED_CONDITION
82     Возвращает EStropheErrorType::UndefinedCondition
83   Ветка XMPP_SE_UNSUPPORTED_ENCODING
84     Возвращает EStropheErrorType::UnsupportedEncoding
85   Ветка XMPP_SE_UNSUPPORTED_STANZA_TYPE
86     Возвращает EStropheErrorType::UnsupportedStanzaType
87   Ветка XMPP_SE_UNSUPPORTED_VERSION
88     Возвращает EStropheErrorType::UnsupportedVersion
89   Ветка XMPP_SE_XML_NOT_WELL_FORMED
90     Возвращает EStropheErrorType::XMLNotWellFormed
93 Возвращает EStropheErrorType::Unknown
```

<a id="sym-1505950"></a>

## FStropheError::FStropheError

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheError.h, строка 46 · prototype

```
FStropheError::FStropheError(const xmpp_stream_error_t & StreamError,int32 InErrorNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-1505951"></a>

## FStropheError::GetErrorType

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheError.h, строка 48 · prototype

```
EStropheErrorType FStropheError::GetErrorType() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505945)

<a id="sym-1505952"></a>

## FStropheError::GetErrorString

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheError.h, строка 49 · prototype

```
const FString & FStropheError::GetErrorString() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505946)

<a id="sym-1505953"></a>

## FStropheError::GetErrorNumber

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheError.h, строка 50 · prototype

```
int32 FStropheError::GetErrorNumber() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505947)

<a id="sym-1505954"></a>

## FStropheError::GetStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheError.h, строка 51 · prototype

```
const FStropheStanza & FStropheError::GetStanza() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505948)

<a id="sym-1505955"></a>

## FStropheError::ConvertStropheError

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheError.h, строка 54 · prototype

```
EStropheErrorType FStropheError::ConvertStropheError(xmpp_error_type_t InErrorType)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505949)

<a id="sym-1505956"></a>

## FStropheStanza::FStropheStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 15 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FStropheStanza::FStropheStanza(const FXmppConnectionStrophe & Connection,const FString & StanzaName)
```

AST · строки 15–26

```
16 Инициализирует — : XmppStanzaPtr(nullptr)
19 Записывает в XmppStanzaPtr значение xmpp_stanza_new(Connection.GetContext().GetContextPtr())
20 Вызывает check(XmppStanzaPtr != nullptr)
22 Если (!StanzaName.IsEmpty())
24   Вызывает SetName(StanzaName)
```

<a id="sym-1505957"></a>

## FStropheStanza::FStropheStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 28 · function

```
FStropheStanza::FStropheStanza(const FStropheStanza & Other)
```

AST · строки 28–34

```
29 Инициализирует — : XmppStanzaPtr(nullptr)
32 Записывает в XmppStanzaPtr значение xmpp_stanza_copy(Other.XmppStanzaPtr)
33 Вызывает check(XmppStanzaPtr != nullptr)
```

<a id="sym-1505958"></a>

## FStropheStanza::FStropheStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 36 · function

```
FStropheStanza::FStropheStanza(FStropheStanza && Other)
```

AST · строки 36–45

```
37 Инициализирует — : XmppStanzaPtr(nullptr)
40 Записывает в XmppStanzaPtr значение Other.XmppStanzaPtr
43 Записывает в Other.XmppStanzaPtr значение xmpp_stanza_new(xmpp_stanza_get_context(XmppStanzaPtr))
44 Вызывает check(Other.XmppStanzaPtr != nullptr)
```

<a id="sym-1505959"></a>

## FStropheStanza::FStropheStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 47 · function

```
FStropheStanza::FStropheStanza(xmpp_stanza_t * const OtherStanzaPtr)
```

AST · строки 47–55

```
48 Инициализирует — : XmppStanzaPtr(nullptr)
50 Вызывает check(OtherStanzaPtr)
53 Записывает в XmppStanzaPtr значение xmpp_stanza_clone(OtherStanzaPtr)
54 Вызывает check(XmppStanzaPtr != nullptr)
```

<a id="sym-1505960"></a>

## FStropheStanza::FStropheStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 57 · function

```
FStropheStanza::FStropheStanza(xmpp_ctx_t * const StropheContextPtr)
```

AST · строки 57–63

```
58 Инициализирует — : XmppStanzaPtr(nullptr)
61 Записывает в XmppStanzaPtr значение xmpp_stanza_new(StropheContextPtr)
62 Вызывает check(XmppStanzaPtr != nullptr)
```

<a id="sym-1505961"></a>

## FStropheStanza::~FStropheStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 65 · function

```
FStropheStanza::~FStropheStanza()
```

AST · строки 65–72

```
68 Вызывает check(XmppStanzaPtr != nullptr)
70 Вызывает xmpp_stanza_release(XmppStanzaPtr)
71 Записывает в XmppStanzaPtr значение nullptr
```

<a id="sym-1505962"></a>

## FStropheStanza::operator =

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 74 · function

```
FStropheStanza & FStropheStanza::operator =(const FStropheStanza & Other)
```

Границы Ctags · строки 74–87

```
76 Если (this != &Other)
79   Вызывает xmpp_stanza_release(XmppStanzaPtr)
82   Записывает в XmppStanzaPtr значение xmpp_stanza_copy(Other.XmppStanzaPtr)
83   Вызывает check(XmppStanzaPtr)
86 Возвращает *this
```

<a id="sym-1505963"></a>

## FStropheStanza::operator =

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 89 · function

```
FStropheStanza & FStropheStanza::operator =(FStropheStanza && Other)
```

Границы Ctags · строки 89–105

```
91 Если (this != &Other)
94   Вызывает xmpp_stanza_release(XmppStanzaPtr)
97   Записывает в XmppStanzaPtr значение Other.XmppStanzaPtr
100   Записывает в Other.XmppStanzaPtr значение xmpp_stanza_new(xmpp_stanza_get_context(XmppStanzaPtr))
101   Вызывает check(Other.XmppStanzaPtr)
104 Возвращает *this
```

<a id="sym-1505964"></a>

## FStropheStanza::Clone

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 107 · function

```
FStropheStanza FStropheStanza::Clone()
```

Возвращает результат FStropheStanza с аргументами XmppStanzaPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает FStropheStanza(XmppStanzaPtr)
```

<a id="sym-1505965"></a>

## FStropheStanza::AddChild

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 112 · function

```
void FStropheStanza::AddChild(const FStropheStanza & Child)
```

AST · строки 112–118

```
114 Если (xmpp_stanza_add_child(XmppStanzaPtr, Child.XmppStanzaPtr) != XMPP_EOK)
116   Вызывает UE_LOGF(LogXmpp, Error, "Failed to add child")
```

<a id="sym-1505966"></a>

## FStropheStanza::GetChildStropheStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 120 · function

```
TOptional<FStropheStanza> FStropheStanza::GetChildStropheStanza(const FString & ChildName)
```

AST · строки 120–131

```
122 Объявляет — TOptional<FStropheStanza> OptionalStanza;
124 Объявляет — xmpp_stanza_t* FoundStanzaPtr = xmpp_stanza_get_child_by_name(XmppStanzaPtr, TCHAR_TO_UTF8(*ChildName));
125 Если (FoundStanzaPtr != nullptr)
127   Записывает в OptionalStanza значение FStropheStanza(FoundStanzaPtr)
130 Возвращает OptionalStanza
```

<a id="sym-1505967"></a>

## FStropheStanza::GetChild

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 133 · function

```
TUniquePtr<IXmppStanza> FStropheStanza::GetChild(const FString & ChildName) const
```

AST · строки 133–141

```
135 Объявляет — TOptional<const FStropheStanza> Stanza = GetChildStropheStanza(ChildName);
136 Если (Stanza.IsSet())
138   Возвращает MakeUnique<FStropheStanza>(Stanza.GetValue())
140 Возвращает nullptr
```

<a id="sym-1505968"></a>

## FStropheStanza::GetChildStropheStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 143 · function

```
TOptional<const FStropheStanza> FStropheStanza::GetChildStropheStanza(const FString & ChildName) const
```

AST · строки 143–154

```
145 Объявляет — TOptional<const FStropheStanza> OptionalStanza;
147 Объявляет — xmpp_stanza_t* FoundStanzaPtr = xmpp_stanza_get_child_by_name(XmppStanzaPtr, TCHAR_TO_UTF8(*ChildName));
148 Если (FoundStanzaPtr != nullptr)
150   Записывает в OptionalStanza значение FStropheStanza(FoundStanzaPtr)
153 Возвращает OptionalStanza
```

<a id="sym-1505969"></a>

## FindStanzaByNameAndNamespace

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 157 · function

```
xmpp_stanza_t * FindStanzaByNameAndNamespace(xmpp_stanza_t * ParentStanzaPtr,const FString & ChildName,const FString & Namespace)
```

AST · строки 157–175

```
159 Вызывает check(ParentStanzaPtr != nullptr)
161 Цикл — for (xmpp_stanza_t* ChildStanza = xmpp_stanza_get_children(ParentStanzaPtr); ChildStanza != nullptr; ChildStanza = xmpp_stanza_get_next(ParentStanzaPtr))
165   Объявляет — const bool bIsNamedStanza = xmpp_stanza_is_tag(ChildStanza) != 0;
166   Если (bIsNamedStanza && ChildName == UTF8_TO_TCHAR(xmpp_stanza_get_name(ChildStanza)) && Namespace == UTF8_TO_TCHAR(xmpp_stanza_get_ns(ChildStanza)))
170     Возвращает ChildStanza
174 Возвращает nullptr
```

<a id="sym-1505970"></a>

## FStropheStanza::GetChildByNameAndNamespace

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 177 · function

```
TOptional<FStropheStanza> FStropheStanza::GetChildByNameAndNamespace(const FString & ChildName,const FString & Namespace)
```

AST · строки 177–188

```
179 Объявляет — TOptional<FStropheStanza> OptionalStanza;
181 Объявляет — xmpp_stanza_t* ChildStanza = FindStanzaByNameAndNamespace(XmppStanzaPtr, ChildName, Namespace);
182 Если (ChildStanza != nullptr)
184   Записывает в OptionalStanza значение FStropheStanza(ChildStanza)
187 Возвращает OptionalStanza
```

<a id="sym-1505971"></a>

## FStropheStanza::GetChildByNameAndNamespace

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 190 · function

```
TOptional<const FStropheStanza> FStropheStanza::GetChildByNameAndNamespace(const FString & ChildName,const FString & Namespace) const
```

AST · строки 190–201

```
192 Объявляет — TOptional<const FStropheStanza> OptionalStanza;
194 Объявляет — xmpp_stanza_t* ChildStanza = FindStanzaByNameAndNamespace(XmppStanzaPtr, ChildName, Namespace);
195 Если (ChildStanza != nullptr)
197   Записывает в OptionalStanza значение FStropheStanza(ChildStanza)
200 Возвращает OptionalStanza
```

<a id="sym-1505972"></a>

## FStropheStanza::HasChild

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 203 · function

```
bool FStropheStanza::HasChild(const FString & ChildName) const
```

AST · строки 203–206

```
205 Возвращает xmpp_stanza_get_child_by_name(XmppStanzaPtr, TCHAR_TO_UTF8(*ChildName)) != nullptr
```

<a id="sym-1505973"></a>

## FStropheStanza::HasChildByNameAndNamespace

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 208 · function

```
bool FStropheStanza::HasChildByNameAndNamespace(const FString & ChildName,const FString & Namespace) const
```

AST · строки 208–211

```
210 Возвращает FindStanzaByNameAndNamespace(XmppStanzaPtr, ChildName, Namespace) != nullptr
```

<a id="sym-1505974"></a>

## FStropheStanza::GetChildren

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 213 · function

```
TArray<FStropheStanza> FStropheStanza::GetChildren()
```

AST · строки 213–225

```
215 Объявляет — TArray<FStropheStanza> ChildrenArray;
217 Цикл — for (xmpp_stanza_t* ChildStanza = xmpp_stanza_get_children(XmppStanzaPtr); ChildStanza != nullptr; ChildStanza = xmpp_stanza_get_next(XmppStanzaPtr))
221   Вызывает ChildrenArray.Emplace(ChildStanza)
224 Возвращает ChildrenArray
```

<a id="sym-1505975"></a>

## FStropheStanza::GetChildren

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 227 · function

```
const TArray<FStropheStanza> FStropheStanza::GetChildren() const
```

AST · строки 227–239

```
229 Объявляет — TArray<FStropheStanza> ChildrenArray;
231 Цикл — for (xmpp_stanza_t* ChildStanza = xmpp_stanza_get_children(XmppStanzaPtr); ChildStanza != nullptr; ChildStanza = xmpp_stanza_get_next(XmppStanzaPtr))
235   Вызывает ChildrenArray.Emplace(ChildStanza)
238 Возвращает ChildrenArray
```

<a id="sym-1505976"></a>

## FStropheStanza::SetNamespace

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 241 · function

```
void FStropheStanza::SetNamespace(const FString & Namespace)
```

AST · строки 241–247

```
243 Если (xmpp_stanza_set_ns(XmppStanzaPtr, TCHAR_TO_UTF8(*Namespace)) != XMPP_EOK)
245   Вызывает UE_LOGF(LogXmpp, Error, "Failed to set namespace to %ls", *Namespace)
```

<a id="sym-1505977"></a>

## FStropheStanza::GetNamespace

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 249 · function

```
FString FStropheStanza::GetNamespace() const
```

AST · строки 249–252

```
251 Возвращает FString(UTF8_TO_TCHAR(xmpp_stanza_get_ns(XmppStanzaPtr)))
```

<a id="sym-1505978"></a>

## FStropheStanza::SetAttribute

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 254 · function

```
void FStropheStanza::SetAttribute(const FString & Key,const FString & Value)
```

AST · строки 254–260

```
256 Если (xmpp_stanza_set_attribute(XmppStanzaPtr, TCHAR_TO_UTF8(*Key), TCHAR_TO_UTF8(*Value)) != XMPP_EOK)
258   Вызывает UE_LOGF(LogXmpp, Error, "Failed to set attribute %ls to %ls", *Key, *Value)
```

<a id="sym-1505979"></a>

## FStropheStanza::GetAttribute

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 262 · function

```
FString FStropheStanza::GetAttribute(const FString & Key) const
```

AST · строки 262–265

```
264 Возвращает FString(UTF8_TO_TCHAR(xmpp_stanza_get_attribute(XmppStanzaPtr, TCHAR_TO_UTF8(*Key))))
```

<a id="sym-1505980"></a>

## FStropheStanza::HasAttribute

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 267 · function

```
bool FStropheStanza::HasAttribute(const FString & Key) const
```

AST · строки 267–270

```
269 Возвращает xmpp_stanza_get_attribute(XmppStanzaPtr, TCHAR_TO_UTF8(*Key)) != nullptr
```

<a id="sym-1505981"></a>

## FStropheStanza::SetName

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 272 · function

```
void FStropheStanza::SetName(const FString & Name)
```

AST · строки 272–278

```
274 Если (xmpp_stanza_set_name(XmppStanzaPtr, TCHAR_TO_UTF8(*Name)) != XMPP_EOK)
276   Вызывает UE_LOGF(LogXmpp, Error, "Failed to set name to %ls", *Name)
```

<a id="sym-1505982"></a>

## FStropheStanza::GetName

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 280 · function

```
FString FStropheStanza::GetName() const
```

AST · строки 280–283

```
282 Возвращает FString(UTF8_TO_TCHAR(xmpp_stanza_get_name(XmppStanzaPtr)))
```

<a id="sym-1505983"></a>

## FStropheStanza::SetText

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 285 · function

```
void FStropheStanza::SetText(const FString & Text)
```

AST · строки 285–297

```
287 Объявляет — FStropheStanza TextStanza(xmpp_stanza_get_context(XmppStanzaPtr));
289 Если (xmpp_stanza_set_text(TextStanza.XmppStanzaPtr, TCHAR_TO_UTF8(*Text)) == XMPP_EOK)
291   Вызывает AddChild(TextStanza)
293 Иначе
295   Вызывает UE_LOGF(LogXmpp, Error, "Failed to set text to %ls", *Text)
```

<a id="sym-1505984"></a>

## FStropheStanza::GetText

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 299 · function

```
FString FStropheStanza::GetText() const
```

AST · строки 299–315

```
301 Объявляет — FString Result;
303 Объявляет — char* StanzaTextCopy = xmpp_stanza_get_text(XmppStanzaPtr);
304 Если (StanzaTextCopy != nullptr)
306   Записывает в Result значение UTF8_TO_TCHAR(StanzaTextCopy)
307   Вызывает xmpp_free(xmpp_stanza_get_context(XmppStanzaPtr), StanzaTextCopy)
309 Иначе
311   Вызывает UE_LOGF(LogXmpp, Warning, "No text found in stanza")
314 Возвращает Result
```

<a id="sym-1505985"></a>

## FStropheStanza::SetType

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 317 · function

```
void FStropheStanza::SetType(const FString & Type)
```

AST · строки 317–323

```
319 Если (xmpp_stanza_set_type(XmppStanzaPtr, TCHAR_TO_UTF8(*Type)) != XMPP_EOK)
321   Вызывает UE_LOGF(LogXmpp, Error, "Failed to set type to %ls", *Type)
```

<a id="sym-1505986"></a>

## FStropheStanza::GetType

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 325 · function

```
FString FStropheStanza::GetType() const
```

AST · строки 325–328

```
327 Возвращает FString(UTF8_TO_TCHAR(xmpp_stanza_get_type(XmppStanzaPtr)))
```

<a id="sym-1505987"></a>

## FStropheStanza::SetId

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 330 · function

```
void FStropheStanza::SetId(const FString & Id)
```

AST · строки 330–336

```
332 Если (xmpp_stanza_set_id(XmppStanzaPtr, TCHAR_TO_UTF8(*Id)) != XMPP_EOK)
334   Вызывает UE_LOGF(LogXmpp, Error, "Failed to set ID to %ls", *Id)
```

<a id="sym-1505988"></a>

## FStropheStanza::GetId

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 338 · function

```
FString FStropheStanza::GetId() const
```

AST · строки 338–341

```
340 Возвращает FString(UTF8_TO_TCHAR(xmpp_stanza_get_id(XmppStanzaPtr)))
```

<a id="sym-1505989"></a>

## FStropheStanza::SetTo

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 343 · function

```
void FStropheStanza::SetTo(const FXmppUserJid & To)
```

AST · строки 343–346

```
345 Вызывает SetTo(FXmppStrophe::JidToString(To))
```

<a id="sym-1505990"></a>

## FStropheStanza::SetTo

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 348 · function

```
void FStropheStanza::SetTo(const FString & To)
```

AST · строки 348–354

```
350 Если (xmpp_stanza_set_to(XmppStanzaPtr, TCHAR_TO_UTF8(*To)) != XMPP_EOK)
352   Вызывает UE_LOGF(LogXmpp, Error, "Failed to set To value to %ls", *To)
```

<a id="sym-1505991"></a>

## FStropheStanza::GetTo

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 356 · function

```
FXmppUserJid FStropheStanza::GetTo() const
```

AST · строки 356–359

```
358 Возвращает FXmppStrophe::JidFromStropheString(xmpp_stanza_get_to(XmppStanzaPtr))
```

<a id="sym-1505992"></a>

## FStropheStanza::SetFrom

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 361 · function

```
void FStropheStanza::SetFrom(const FXmppUserJid & From)
```

AST · строки 361–364

```
363 Вызывает SetFrom(FXmppStrophe::JidToString(From))
```

<a id="sym-1505993"></a>

## FStropheStanza::SetFrom

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 366 · function

```
void FStropheStanza::SetFrom(const FString & From)
```

AST · строки 366–372

```
368 Если (xmpp_stanza_set_from(XmppStanzaPtr, TCHAR_TO_UTF8(*From)) != XMPP_EOK)
370   Вызывает UE_LOGF(LogXmpp, Error, "Failed to set From value to %ls", *From)
```

<a id="sym-1505994"></a>

## FStropheStanza::GetFrom

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 374 · function

```
FXmppUserJid FStropheStanza::GetFrom() const
```

AST · строки 374–377

```
376 Возвращает FXmppStrophe::JidFromStropheString(xmpp_stanza_get_from(XmppStanzaPtr))
```

<a id="sym-1505995"></a>

## FStropheStanza::AddBodyWithText

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 379 · function

```
bool FStropheStanza::AddBodyWithText(const FString & Text)
```

AST · строки 379–388

```
381 Если (xmpp_message_set_body(XmppStanzaPtr, TCHAR_TO_UTF8(*Text)) != XMPP_EOK)
383   Вызывает UE_LOGF(LogXmpp, Error, "Failed to add body text: %ls", *Text)
384   Возвращает false
387 Возвращает true
```

<a id="sym-1505996"></a>

## FStropheStanza::GetBodyText

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.cpp, строка 390 · function

```
TOptional<FString> FStropheStanza::GetBodyText() const
```

AST · строки 390–402

```
392 Объявляет — TOptional<FString> BodyText;
394 Объявляет — char* StanzaTextCopy = xmpp_message_get_body(XmppStanzaPtr);
395 Если (StanzaTextCopy != nullptr)
397   Записывает в BodyText значение UTF8_TO_TCHAR(StanzaTextCopy)
398   Вызывает xmpp_free(xmpp_stanza_get_context(XmppStanzaPtr), StanzaTextCopy)
401 Возвращает BodyText
```

<a id="sym-1505997"></a>

## FStropheStanza::FStropheStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 33 · prototype

```
FStropheStanza::FStropheStanza(const FXmppConnectionStrophe & Context,const FString & StanzaName=FString ())
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 109](symbols-1506.md#sym-1505964)

<a id="sym-1505998"></a>

## FStropheStanza::FStropheStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 34 · prototype

```
FStropheStanza::FStropheStanza(const FStropheStanza & Other)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505957)

<a id="sym-1505999"></a>

## FStropheStanza::FStropheStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 35 · prototype

```
FStropheStanza::FStropheStanza(FStropheStanza && Other)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505958)

<a id="sym-1506000"></a>

## FStropheStanza::~FStropheStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 36 · prototype

```
FStropheStanza::~FStropheStanza()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505961)

