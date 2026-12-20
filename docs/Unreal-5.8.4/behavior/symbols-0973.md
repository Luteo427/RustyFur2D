# Записи 972001–973000

[По модулям](README.md) · [Предыдущий том](symbols-0972.md) · [Следующий том](symbols-0974.md)

<a id="sym-972001"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/TraceAnalysis/Private/DataStreamInternal.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTraceData,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-972002"></a>

## UE::Trace::FTraceDataStream::FTraceDataStream

Source/Developer/TraceAnalysis/Private/DataStreamInternal.h, строка 18 · prototype

```
UE::Trace::FTraceDataStream::FTraceDataStream(asio::ip::tcp::socket & InSocket)
```

[Разбор связанной реализации](symbols-0972.md#sym-971983)

<a id="sym-972003"></a>

## UE::Trace::FTraceDataStream::~FTraceDataStream

Source/Developer/TraceAnalysis/Private/DataStreamInternal.h, строка 19 · prototype

```
UE::Trace::FTraceDataStream::~FTraceDataStream()
```

[Разбор связанной реализации](symbols-0972.md#sym-971984)

<a id="sym-972004"></a>

## UE::Trace::FTraceDataStream::IsOpen

Source/Developer/TraceAnalysis/Private/DataStreamInternal.h, строка 20 · prototype

```
bool UE::Trace::FTraceDataStream::IsOpen() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971985)

<a id="sym-972005"></a>

## UE::Trace::FTraceDataStream::Close

Source/Developer/TraceAnalysis/Private/DataStreamInternal.h, строка 21 · prototype

```
void UE::Trace::FTraceDataStream::Close()
```

[Разбор связанной реализации](symbols-0972.md#sym-971986)

<a id="sym-972006"></a>

## UE::Trace::FTraceDataStream::Read

Source/Developer/TraceAnalysis/Private/DataStreamInternal.h, строка 22 · prototype

```
int32 UE::Trace::FTraceDataStream::Read(void * Dest,uint32 DestSize)
```

[Разбор связанной реализации](symbols-0972.md#sym-971987)

<a id="sym-972007"></a>

## UE::Trace::FFileOutDataStream::FFileOutDataStream

Source/Developer/TraceAnalysis/Private/OutDataStream.cpp, строка 13 · function

```
UE::Trace::FFileOutDataStream::FFileOutDataStream()
```

AST · строки 13–16

```
14 Инициализирует — : Handle(nullptr)
15 Пустое тело функции.
```

<a id="sym-972008"></a>

## UE::Trace::FFileOutDataStream::~FFileOutDataStream

Source/Developer/TraceAnalysis/Private/OutDataStream.cpp, строка 18 · function

```
UE::Trace::FFileOutDataStream::~FFileOutDataStream()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-972009"></a>

## UE::Trace::FFileOutDataStream::Open

Source/Developer/TraceAnalysis/Private/OutDataStream.cpp, строка 22 · function

```
bool UE::Trace::FFileOutDataStream::Open(const TCHAR * Path)
```

AST · строки 22–30

```
24 Вызывает Handle.Reset(FPlatformFileManager::Get().GetPlatformFile().OpenWrite(Path))
25 Если (Handle == nullptr)
27   Возвращает false
29 Возвращает true
```

<a id="sym-972010"></a>

## UE::Trace::FFileOutDataStream::Write

Source/Developer/TraceAnalysis/Private/OutDataStream.cpp, строка 32 · function

```
int32 UE::Trace::FFileOutDataStream::Write(void * Data,uint32 Size)
```

AST · строки 32–46

```
34 Если (Handle == nullptr)
36   Возвращает -1
39 Если (!Handle->Write((uint8*)Data, Size))
41   Вызывает Close()
42   Возвращает -1
45 Возвращает Size
```

<a id="sym-972011"></a>

## UE::Trace::FFileOutDataStream::Close

Source/Developer/TraceAnalysis/Private/OutDataStream.cpp, строка 48 · function

```
void UE::Trace::FFileOutDataStream::Close()
```

Передаёт управление Handle.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает Handle.Reset()
```

<a id="sym-972012"></a>

## UE::Trace::FSecureSocketContext::FSecureSocketContext

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 39 · function

```
UE::Trace::FSecureSocketContext::FSecureSocketContext()
```

AST · строки 39–65

```
40 Инициализирует — : Context(1) , SSLContext(asio::ssl::context::sslv23_client)
43 Ветка препроцессора — #if UE_TRACE_ANALYSIS_SSS_DEBUG_ENABLE // Enables additional SSL debug output
44   Вызывает SSL_CTX_set_info_callback(SSLContext.native_handle(), [](const SSL* Ssl, int Type, int Value) { { UE_LOGF(LogTraceData, VeryVerbose, "TLS Info [%s]|Type [%s]|Desc %d/[%s]", (Type & SSL_CB_READ) ? "Read" : "Write", SSL_alert_type_string_long(Type), Value, SSL_alert_desc_string_long(Value) ); } })
56   Вызывает SSL_CTX_set_msg_callback(SSLContext.native_handle(), [](int write_p, int version, int content_type, const void *buf, size_t len, SSL *ssl, void *arg) { UE_LOGF(LogTraceData, VeryVerbose, "TLS Traffic [%s]|Type [%d]|Length [%zu]", write_p ? "In" : "Out", content_type, len ); })
```

<a id="sym-972013"></a>

## UE::Trace::FSecureSocketContext::FSecureSocketContext::__anon8f9008240102

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 44 · function

```
UE::Trace::FSecureSocketContext::FSecureSocketContext::__anon8f9008240102(const SSL* Ssl, int Type, int Value)
```

Лямбда AST · строки 44–54

```
44 Захват лямбды — []
46 Вызывает UE_LOGF(LogTraceData, VeryVerbose, "TLS Info [%s]|Type [%s]|Desc %d/[%s]", (Type & SSL_CB_READ) ? "Read" : "Write", SSL_alert_type_string_long(Type), Value, SSL_alert_desc_string_long(Value) )
```

<a id="sym-972014"></a>

## UE::Trace::FSecureSocketContext::FSecureSocketContext::__anon8f9008240202

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 56 · function

```
UE::Trace::FSecureSocketContext::FSecureSocketContext::__anon8f9008240202(int write_p, int version, int content_type, const void *buf, size_t len, SSL *ssl, void *arg)
```

Лямбда AST · строки 56–63

```
56 Захват лямбды — []
57 Вызывает UE_LOGF(LogTraceData, VeryVerbose, "TLS Traffic [%s]|Type [%d]|Length [%zu]", write_p ? "In" : "Out", content_type, len )
```

<a id="sym-972015"></a>

## UE::Trace::FSecureSocketContext::~FSecureSocketContext

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 67 · function

```
UE::Trace::FSecureSocketContext::~FSecureSocketContext()
```

Передаёт управление Socket.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает Socket.Reset()
```

<a id="sym-972016"></a>

## UE::Trace::FSecureSocketContext::OnVerifyCertificate

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 72 · function

```
bool UE::Trace::FSecureSocketContext::OnVerifyCertificate(bool bPreverified,asio::ssl::verify_context & InContext)
```

AST с фрагментами · строки 72–79

```
74 Объявляет — char SubjectName[256];
75 Объявляет — X509 *Certificate = X509_STORE_CTX_get_current_cert(InContext.native_handle());
76 Вызывает X509_NAME_oneline(X509_get_subject_name(Certificate), SubjectName, 256)
77 Вызывает UE_LOGF(LogTraceData, Verbose, "Verifying certificate '%s'", SubjectName)
78 Возвращает bPreverified
```

<a id="sym-972017"></a>

## UE::Trace::FSecureSocketStream::FSecureSocketStream

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 86 · function

```
UE::Trace::FSecureSocketStream::FSecureSocketStream()
```

AST · строки 86–91

```
87 Инициализирует — : ReadyToReadEvent(FPlatformProcess::GetSynchEventFromPool(false)) , State(EState::None)
90 Записывает в AsioContext значение MakeUnique<FSecureSocketContext>()
```

<a id="sym-972018"></a>

## UE::Trace::FSecureSocketStream::FSecureSocketStream

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 93 · function

```
UE::Trace::FSecureSocketStream::FSecureSocketStream(TUniquePtr<FArchiveFileWriterGeneric> && InFileWriter)
```

AST · строки 93–99

```
94 Инициализирует — : ReadyToReadEvent(FPlatformProcess::GetSynchEventFromPool(false)) , FileWriter(MoveTemp(InFileWriter)) , State(EState::None)
98 Записывает в AsioContext значение MakeUnique<FSecureSocketContext>()
```

<a id="sym-972019"></a>

## UE::Trace::FSecureSocketStream::~FSecureSocketStream

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 101 · function

```
UE::Trace::FSecureSocketStream::~FSecureSocketStream()
```

AST · строки 101–125

```
107 Объявляет — SSL_CTX *NativeContext = AsioContext->SSLContext.native_handle();
108 Если (Mode == ESecureMode::PreSharedKeys && NativeContext && SSL_CTX_get_app_data(NativeContext) == this)
110   Вызывает SSL_CTX_set_app_data(NativeContext, nullptr)
113 Если (AsioContext)
115   Вызывает AsioContext->Context.stop()
118 Если (IoThread)
120   Вызывает IoThread->WaitForCompletion()
121   Вызывает IoThread.Reset()
124 Вызывает AsioContext.Reset()
```

<a id="sym-972020"></a>

## UE::Trace::FSecureSocketStream::LoadCertificateAuthority

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 128 · function

```
bool UE::Trace::FSecureSocketStream::LoadCertificateAuthority(FStringView InCertificatePath)
```

AST · строки 128–144

```
130 Объявляет — SSL_CTX *NativeContextHandle = AsioContext->SSLContext.native_handle();
131 Если (!NativeContextHandle)
132   Вызывает UE_LOGF(LogTraceData, Error, "Failed to obtain the the native SSL context handle")
133   Возвращает false
136 Объявляет — FAnsiString CertificatePath(InCertificatePath);
137 Если (!SSL_CTX_load_verify_locations(NativeContextHandle, *CertificatePath, nullptr))
139   Вызывает UE_LOGF(LogTraceData, Error, "Failed to load certificate authority")
140   Возвращает false
143 Возвращает true
```

<a id="sym-972021"></a>

## UE::Trace::FSecureSocketStream::SetCertificateAuthority

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 146 · function

```
bool UE::Trace::FSecureSocketStream::SetCertificateAuthority(TConstArrayView<uint8> CA)
```

AST с фрагментами · строки 146–178

```
148 Объявляет — const unsigned char* CAPointer = CA.GetData();
149 Объявляет — size_t CASize = CA.Num();
151 Объявляет — X509* DecodedCert = d2i_X509(NULL, &CAPointer, CASize);
152 Операция — ON_SCOPE_EXIT { X509_free(DecodedCert); }
154 Если (!DecodedCert)
156   Вызывает UE_LOGF(LogTraceData, Error, "Failed to decode SSL certificate authority (size: %d)", CA.Num())
157   Возвращает false
160 Объявляет — SSL_CTX *NativeContextHandle = AsioContext->SSLContext.native_handle();
161 Если (!NativeContextHandle)
162   Вызывает UE_LOGF(LogTraceData, Error, "Failed to obtain the the native SSL context handle")
163   Возвращает false
166 Объявляет — X509_STORE *CertStore = SSL_CTX_get_cert_store(NativeContextHandle);
167 Если (!CertStore)
168   Вызывает UE_LOGF(LogTraceData, Error, "Failed to obtain the cert store ")
169   Возвращает false
171 Если (!X509_STORE_add_cert(CertStore, DecodedCert))
172   Вызывает UE_LOGF(LogTraceData, Error, "Failed to add certificate authority ")
173   Возвращает false
176 Вызывает UE_LOGF(LogTraceData, Log, "Succesfully applied Certificate Authority to SSL context")
177 Возвращает true
```

<a id="sym-972022"></a>

## UE::Trace::FSecureStreamPSKCallback::OnPSK

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 182 · function

```
unsigned int UE::Trace::FSecureStreamPSKCallback::OnPSK(SSL * Ssl,const char * Hint,char * Identity,unsigned int MaxIdentityLength,unsigned char * PSK,unsigned int MaxPSKLength)
```

AST · строки 182–228

```
184 Объявляет — SSL_CTX* Context = SSL_get_SSL_CTX(Ssl);
185 Объявляет — FSecureSocketStream* Self = (FSecureSocketStream*) SSL_CTX_get_app_data(Context);
186 Если (!Self)
188   Вызывает UE_LOGF(LogTraceData, Error, "Failed to retrieve app data")
189   Возвращает 0
192 Объявляет — FAnsiStringView PSKIdentity(Self->Identity);
193 Объявляет — const int32 IdentityCount = PSKIdentity.CopyString(Identity, MaxIdentityLength);
194 Записывает в Identity[IdentityCount] значение '\0'
195 Вызывает UE_LOGF(LogTraceData, Verbose, "Using identity '%s' (hint: '%s')", Identity, Hint)
197 Если (MaxPSKLength < uint32(Self->AuthToken.Num()))
199   Вызывает UE_LOGF(LogTraceData, Error, "Target PSK buffer too small.")
200   Возвращает 0
203 Объявляет — const uint32 SizeToCopy = Self->AuthToken.Num();
204 Вызывает FMemory::Memcpy(PSK, Self->AuthToken.GetData(), SizeToCopy)
206 Ветка препроцессора — #if UE_TRACE_ANALYSIS_SSS_DEBUG_ENABLE
207   Объявляет — auto ByteToHex = [](uint8 *Data, uint32 Size, char *OutBuffer) { for (uint32 i = 0; i < Size; ++i) { int written = snprintf(OutBuffer, 3, "%02X", static_cast<int>(Data[i])); if (written < 2 || written > 2) { *OutBuffer = '\0'; break; } OutBuffer += 2; } *OutBuffer = '\0'; };
222   Объявляет — char Hex[256];
223   Вызывает ByteToHex(PSK, SizeToCopy, Hex)
224   Вызывает UE_LOGF(LogTraceData, Verbose, "PSK: '%s'", Hex)
227 Возвращает SizeToCopy
```

<a id="sym-972023"></a>

## UE::Trace::FSecureStreamPSKCallback::OnPSK::__anon8f9008240302

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 208 · function

```
UE::Trace::FSecureStreamPSKCallback::OnPSK::__anon8f9008240302(uint8 *Data, uint32 Size, char *OutBuffer)
```

Лямбда AST · строки 208–220

```
207 Захват лямбды — []
209 Цикл — for (uint32 i = 0; i < Size; ++i)
211   Объявляет — int written = snprintf(OutBuffer, 3, "%02X", static_cast<int>(Data[i]));
212   Если (written < 2 || written > 2)
214     Записывает в *OutBuffer значение '\0'
215     Выходит из ближайшего цикла или switch — break;
217   Обновляет OutBuffer операцией += с 2
219 Записывает в *OutBuffer значение '\0'
```

<a id="sym-972024"></a>

## UE::Trace::FSecureSocketStream::SetPreSharedKey

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 231 · function

```
bool UE::Trace::FSecureSocketStream::SetPreSharedKey()
```

AST · строки 231–267

```
233 Вызывает AsioContext->SSLContext.clear_options(asio::ssl::context::default_workarounds)
235 Объявляет — SSL_CTX *NativeContextHandle = AsioContext->SSLContext.native_handle();
236 Если (!NativeContextHandle)
237   Вызывает UE_LOGF(LogTraceData, Error, "Failed to obtain the native SSL context handle")
238   Возвращает false
241 Если (!SSL_CTX_set_app_data(NativeContextHandle, this))
243   Вызывает UE_LOGF(LogTraceData, Error, "Failed to set app data")
244   Возвращает false
247 Вызывает SSL_CTX_set_min_proto_version(NativeContextHandle, TLS1_2_VERSION)
248 Вызывает SSL_CTX_set_psk_client_callback(NativeContextHandle, &FSecureStreamPSKCallback::OnPSK)
250 Объявляет — static const char* CipherList = "ECDHE-PSK-CHACHA20-POLY1305";
251 Если (!SSL_CTX_set_cipher_list(NativeContextHandle, CipherList))
253   Вызывает UE_LOGF(LogTraceData, Error, "Failed to set cipher list")
254   Возвращает false
257 Объявляет — static const char* GroupLists = "P-384:P-256";
258 Если (!SSL_CTX_set1_groups_list(NativeContextHandle, GroupLists))
260   Вызывает UE_LOGF(LogTraceData, Error, "Failed to set group list")
261   Возвращает false
264 Вызывает UE_LOGF(LogTraceData, VeryVerbose, "Cipher list: '%s', groups list: '%s'", CipherList, GroupLists)
266 Возвращает true
```

<a id="sym-972025"></a>

## UE::Trace::FSecureSocketStream::SetState

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 270 · function

```
void UE::Trace::FSecureSocketStream::SetState(EState NewState,bool bTriggerReady)
```

AST · строки 270–296

```
272 Если (State != NewState)
274   Ветка препроцессора — #if UE_TRACE_ANALYSIS_SSS_DEBUG_ENABLE
275     Объявляет — auto LexStateToString = [](EState State) -> const TCHAR* { switch(State) { case EState::None: return TEXT("None"); case EState::Closed: return TEXT("Closed"); case EState::Connecting: return TEXT("Connecting"); case EState::Handshaking: return TEXT("Handshaking"); case EState::Authenticating: return TEXT("Authenticating"); case EState::Open: return TEXT("Open"); case EState::Failed: return TEXT("Failed"); default: return TEXT("Unknown"); } };
288     Вызывает UE_LOGF(LogTraceData, Verbose, "Secure connection state: %ls -> %ls", LexStateToString(State), LexStateToString(NewState))
290   Записывает в State значение NewState
292 Если (bTriggerReady)
294   Вызывает ReadyToReadEvent->Trigger()
```

<a id="sym-972026"></a>

## UE::Trace::FSecureSocketStream::SetState::__anon8f9008240402

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 275 · function

```
const TCHAR * UE::Trace::FSecureSocketStream::SetState::__anon8f9008240402(EState State)
```

Лямбда AST · строки 275–287

```
275 Захват лямбды — []
276 Выбор ветви — switch(State)
278   Ветка EState::None
278     Возвращает TEXT("None")
279   Ветка EState::Closed
279     Возвращает TEXT("Closed")
280   Ветка EState::Connecting
280     Возвращает TEXT("Connecting")
281   Ветка EState::Handshaking
281     Возвращает TEXT("Handshaking")
282   Ветка EState::Authenticating
282     Возвращает TEXT("Authenticating")
283   Ветка EState::Open
283     Возвращает TEXT("Open")
284   Ветка EState::Failed
284     Возвращает TEXT("Failed")
285   Ветка default
285     Возвращает TEXT("Unknown")
```

<a id="sym-972027"></a>

## UE::Trace::FSecureSocketStream::ConnectWithCertificate

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 298 · function

```
bool UE::Trace::FSecureSocketStream::ConnectWithCertificate(FStringView InHost,uint16 InPort,TConstArrayView<uint8> InAuthToken,FStringView InCertificatePath)
```

AST · строки 298–306

```
300 Если (InCertificatePath.IsEmpty() || !LoadCertificateAuthority(InCertificatePath))
302   Возвращает false
304 Записывает в Mode значение ESecureMode::Certificates
305 Возвращает ConnectInternal(InHost, InPort, InAuthToken)
```

<a id="sym-972028"></a>

## UE::Trace::FSecureSocketStream::ConnectWithSelfSigned

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 308 · function

```
bool UE::Trace::FSecureSocketStream::ConnectWithSelfSigned(FStringView InHost,uint16 InPort,TConstArrayView<uint8> InAuthToken,TConstArrayView<uint8> InCertificate)
```

AST · строки 308–317

```
310 Если (!SetCertificateAuthority(InCertificate))
312   Возвращает false
315 Записывает в Mode значение ESecureMode::Certificates
316 Возвращает ConnectInternal(InHost, InPort, InAuthToken)
```

<a id="sym-972029"></a>

## UE::Trace::FSecureSocketStream::ConnectWithPreSharedKey

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 319 · function

```
bool UE::Trace::FSecureSocketStream::ConnectWithPreSharedKey(FStringView InHost,uint16 InPort,TConstArrayView<uint8> InPreSharedKey,FAnsiStringView InIdentity)
```

AST · строки 319–328

```
321 Если (!SetPreSharedKey())
323   Возвращает false
325 Записывает в Identity значение InIdentity
326 Записывает в Mode значение ESecureMode::PreSharedKeys
327 Возвращает ConnectInternal(InHost, InPort, InPreSharedKey)
```

<a id="sym-972030"></a>

## UE::Trace::FSecureSocketStream::ConnectInternal

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 330 · function

```
bool UE::Trace::FSecureSocketStream::ConnectInternal(FStringView InHost,uint16 InPort,TConstArrayView<uint8> InAuthToken)
```

AST · строки 330–390

```
333 Записывает в AsioContext->Socket значение MakeUnique<asio::ssl::stream<asio::ip::tcp::socket>>(AsioContext->Context, AsioContext->SSLContext)
334 Вызывает check(Mode != ESecureMode::None)
335 Если (Mode == ESecureMode::Certificates)
337   Вызывает AsioContext->Socket->set_verify_mode(asio::ssl::verify_peer)
338   Вызывает AsioContext->Socket->set_verify_callback( std::bind( &FSecureSocketContext::OnVerifyCertificate, AsioContext.Get(), std::placeholders::_1, std::placeholders::_2 ) )
347 Иначе
349   Вызывает AsioContext->Socket->set_verify_mode(asio::ssl::verify_none)
353 Объявляет — TAnsiStringBuilder<128> AnsiHost;
354 Операция — AnsiHost << InHost
355 Объявляет — TAnsiStringBuilder<10> AnsiPort;
356 Операция — AnsiPort << InPort
357 Записывает в AuthToken значение InAuthToken
359 Объявляет — asio::ip::tcp::resolver Resolver(AsioContext->Context);
360 Объявляет — auto Endpoints = Resolver.resolve(AnsiHost.ToString(), AnsiPort.ToString());
362 Записывает в State значение EState::Connecting
364 Вызывает asio::async_connect( AsioContext->Socket->lowest_layer(), Endpoints, [this](const std::error_code &Error, const asio::ip::tcp::endpoint& Endpoint) { if (Error) { UE_LOGF(LogTraceData, Error, "Failed to connect to tracing host '%s' on port %u: %s", Endpoint.address().to_string().c_str(), Endpoint.port(), Error.message().c_str() ); SetState(EState::Failed, true); return; } UE_LOGF(LogTraceData, Display, "Secure connection opened to '%s' on port %u.", Endpoint.address().to_string().c_str(), Endpoint.port() ); AsyncHandshake(); } )
388 Записывает в IoThread значение TUniquePtr<FRunnableThread>(FRunnableThread::Create(this, TEXT("FSecureConnectionStream")))
389 Возвращает true
```

<a id="sym-972031"></a>

## UE::Trace::FSecureSocketStream::ConnectInternal::__anon8f9008240502

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 367 · function

```
UE::Trace::FSecureSocketStream::ConnectInternal::__anon8f9008240502(const std::error_code &Error, const asio::ip::tcp::endpoint& Endpoint)
```

Лямбда AST · строки 367–385

```
367 Захват лямбды — [this]
368 Если (Error)
370   Вызывает UE_LOGF(LogTraceData, Error, "Failed to connect to tracing host '%s' on port %u: %s", Endpoint.address().to_string().c_str(), Endpoint.port(), Error.message().c_str() )
376   Вызывает SetState(EState::Failed, true)
377   Завершает вызов без значения
379 Вызывает UE_LOGF(LogTraceData, Display, "Secure connection opened to '%s' on port %u.", Endpoint.address().to_string().c_str(), Endpoint.port() )
384 Вызывает AsyncHandshake()
```

<a id="sym-972032"></a>

## UE::Trace::FSecureSocketStream::AsyncHandshake

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 392 · function

```
void UE::Trace::FSecureSocketStream::AsyncHandshake()
```

AST · строки 392–413

```
394 Записывает в State значение EState::Handshaking
396 Вызывает AsioContext->Socket->async_handshake( asio::ssl::stream_base::client, [this](const std::error_code &Error) { if (Error) { UE_LOGF(LogTraceData, Error, "Failed secure handshake: %s", Error.message().c_str() ); SetState(EState::Failed, true); return; } UE_LOGF(LogTraceData, Verbose, "Secure handshake succeeded"); AsyncAuthenticate(); } )
```

<a id="sym-972033"></a>

## UE::Trace::FSecureSocketStream::AsyncHandshake::__anon8f9008240602

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 399 · function

```
UE::Trace::FSecureSocketStream::AsyncHandshake::__anon8f9008240602(const std::error_code &Error)
```

Лямбда AST · строки 399–411

```
398 Захват лямбды — [this]
400 Если (Error)
402   Вызывает UE_LOGF(LogTraceData, Error, "Failed secure handshake: %s", Error.message().c_str() )
406   Вызывает SetState(EState::Failed, true)
407   Завершает вызов без значения
409 Вызывает UE_LOGF(LogTraceData, Verbose, "Secure handshake succeeded")
410 Вызывает AsyncAuthenticate()
```

<a id="sym-972034"></a>

## UE::Trace::FSecureSocketStream::AsyncAuthenticate

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 415 · function

```
void UE::Trace::FSecureSocketStream::AsyncAuthenticate(int32 Offset)
```

AST · строки 415–445

```
417 Записывает в State значение EState::Authenticating
418 Вызывает AsioContext->Socket->async_write_some( asio::buffer(AuthToken.GetData() + Offset, AuthToken.Num() - Offset), [this, Offset] (asio::error_code Error, size_t BytesWritten) { if (Error) { UE_LOGF(LogTraceData, Error, "Failed to write authorization token: %s", Error.message().c_str() ); SetState(EState::Failed, true); return; } int32 CurrentOffset = Offset + BytesWritten; if (CurrentOffset != AuthToken.Num()) { AsyncAuthenticate(CurrentOffset); return; } UE_LOGF(LogTraceData, Verbose, "Authentication sent"); SetState(EState::Open, true); ReadyToReadEvent->Trigger(); #if UE_TRACE_ANALYSIS_SSS_BUFFERED AsyncRecieveData(); #endif } )
```

<a id="sym-972035"></a>

## UE::Trace::FSecureSocketStream::AsyncAuthenticate::__anon8f9008240702

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 421 · function

```
UE::Trace::FSecureSocketStream::AsyncAuthenticate::__anon8f9008240702(asio::error_code Error, size_t BytesWritten)
```

Лямбда AST · строки 421–443

```
420 Захват лямбды — [this, Offset]
422 Если (Error)
424   Вызывает UE_LOGF(LogTraceData, Error, "Failed to write authorization token: %s", Error.message().c_str() )
428   Вызывает SetState(EState::Failed, true)
429   Завершает вызов без значения
431 Объявляет — int32 CurrentOffset = Offset + BytesWritten;
432 Если (CurrentOffset != AuthToken.Num())
434   Вызывает AsyncAuthenticate(CurrentOffset)
435   Завершает вызов без значения
437 Вызывает UE_LOGF(LogTraceData, Verbose, "Authentication sent")
438 Вызывает SetState(EState::Open, true)
439 Вызывает ReadyToReadEvent->Trigger()
440 Ветка препроцессора — #if UE_TRACE_ANALYSIS_SSS_BUFFERED
441   Вызывает AsyncRecieveData()
```

<a id="sym-972036"></a>

## UE::Trace::FSecureSocketStream::AsyncRecieveData

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 448 · function

```
void UE::Trace::FSecureSocketStream::AsyncRecieveData()
```

AST · строки 448–496

```
450 Объявляет — auto Handler = [this](const asio::error_code Error, size_t BytesRead) { if (Error == asio::error::eof || Error == asio::ssl::error::stream_truncated) { UE_LOGF(LogTraceData, Log, "Connection closed by tracing peer" ); State = EState::Closed; return; } else if (Error) { UE_LOGF(LogTraceData, Error, "Read error recieving data: %s", Error.message().c_str() ); State = EState::Failed; return; } if (BytesRead) { // Accumulate small reads into ReadBuffer BufferedBytes += BytesRead; // Flush buffered data to queue if the reader is waiting // or read buffer is full. if (ReadQueue.IsEmpty() || BufferedBytes == ReadBuffer.Num()) { //UE_LOGF(LogTraceData, VeryVerbose, "[IO] Flushing %d bytes to queue", BufferedBytes); ReadQueue.Enqueue(ReadBuffer.GetData(), BufferedBytes); BufferedBytes = 0u; } } AsyncRecieveData(); };
488 Если (!ReadBuffer.Num())
490   Вызывает ReadBuffer.AddUninitialized(BufferCapacity)
492 Объявляет — uint8* ReadBufferPtr = ReadBuffer.GetData() + BufferedBytes;
493 Объявляет — int32 BytesToRead = ReadBuffer.Num() - BufferedBytes;
494 Вызывает checkf(BytesToRead > 0, TEXT("BytesToRead: %d, BufferSize: %d"), BytesToRead, ReadBuffer.Num())
495 Вызывает AsioContext->Socket->async_read_some(asio::buffer(ReadBufferPtr, BytesToRead), Handler)
```

<a id="sym-972037"></a>

## UE::Trace::FSecureSocketStream::AsyncRecieveData::__anon8f9008240802

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 451 · function

```
UE::Trace::FSecureSocketStream::AsyncRecieveData::__anon8f9008240802(const asio::error_code Error, size_t BytesRead)
```

Лямбда AST · строки 451–486

```
450 Захват лямбды — [this]
452 Если (Error == asio::error::eof || Error == asio::ssl::error::stream_truncated)
454   Вызывает UE_LOGF(LogTraceData, Log, "Connection closed by tracing peer" )
457   Записывает в State значение EState::Closed
458   Завершает вызов без значения
460 Иначе
460   Если (Error)
462     Вызывает UE_LOGF(LogTraceData, Error, "Read error recieving data: %s", Error.message().c_str() )
466     Записывает в State значение EState::Failed
467     Завершает вызов без значения
470 Если (BytesRead)
473   Обновляет BufferedBytes операцией += с BytesRead
477   Если (ReadQueue.IsEmpty() || BufferedBytes == ReadBuffer.Num())
480     Вызывает ReadQueue.Enqueue(ReadBuffer.GetData(), BufferedBytes)
481     Записывает в BufferedBytes значение 0u
485 Вызывает AsyncRecieveData()
```

<a id="sym-972038"></a>

## UE::Trace::FSecureSocketStream::Run

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 499 · function

```
uint32 UE::Trace::FSecureSocketStream::Run()
```

AST · строки 499–505

```
501 Вызывает UE_LOGF(LogTraceData, Verbose, "Starting IO thread for secure connection stream")
502 Вызывает AsioContext->Context.run()
503 Вызывает UE_LOGF(LogTraceData, Verbose, "Finishing IO thread for secure connection stream")
504 Возвращает 0
```

<a id="sym-972039"></a>

## UE::Trace::FSecureSocketStream::Stop

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 507 · function

```
void UE::Trace::FSecureSocketStream::Stop()
```

Передаёт управление AsioContext->Context.stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 507–510

```
509 Вызывает AsioContext->Context.stop()
```

<a id="sym-972040"></a>

## UE::Trace::FSecureSocketStream::WaitUntilReady

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 512 · function

```
bool UE::Trace::FSecureSocketStream::WaitUntilReady()
```

Возвращает результат ReadyToReadEvent->Wait с аргументами 0, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–515

```
514 Возвращает ReadyToReadEvent->Wait(0, true)
```

<a id="sym-972041"></a>

## UE::Trace::FSecureSocketStream::Read

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 517 · function

```
int32 UE::Trace::FSecureSocketStream::Read(void * OutData,uint32 Size)
```

AST · строки 517–581

```
519 Объявляет — auto MaybeWriteFile = [this](void* Data, uint32 Size) { if (Size > 0 && FileWriter.IsValid() /*&& !FileWriter->IsError()*/) { FileWriter->Serialize(Data, Size); } return Size; };
528 Объявляет — const int32 OutSize = int32(Size);
529 Объявляет — int32 BytesRead = 0;
530 Ветка препроцессора — #if UE_TRACE_ANALYSIS_SSS_BUFFERED
531   Объявляет — uint32 DataBlocksRead = 0;
532   Тело цикла — do
533     Цикл с условием — while (FData* NextData = ReadQueue.Peek())
536       Если ((NextData->Num() + BytesRead) > OutSize)
538         Возвращает MaybeWriteFile(OutData, BytesRead)
541       Объявляет — TOptional<FData> DequedData = ReadQueue.Dequeue();
542       Если (!DequedData)
544         Возвращает MaybeWriteFile(OutData, BytesRead)
546       Объявляет — FData& Data = DequedData.GetValue();
547       Вызывает FMemory::Memcpy((uint8*)OutData + BytesRead, Data.GetData(), Data.Num())
548       Обновляет BytesRead операцией += с Data.Num()
549       Если (++DataBlocksRead >= 10)
551         Возвращает MaybeWriteFile(OutData, BytesRead)
532   Условие продолжения — (State == EState::Open && BytesRead < OutSize)
556   Ветка препроцессора — #else
557     Объявляет — asio::error_code Error;
558     Записывает в BytesRead значение AsioContext->Socket->read_some(asio::buffer(OutData, Size), Error)
559     Если (Error)
561       Вызывает Close()
562       Если (Error == asio::error::eof || Error == asio::ssl::error::stream_truncated || Error == asio::error::connection_reset)
564         Вызывает UE_LOGF(LogTraceData, Log, "Connection closed by tracing peer" )
567         Возвращает 0
570       Вызывает UE_LOGF(LogTraceData, Error, "Read error recieving data (%d): %s", Error.value(), Error.message().c_str() )
575       Возвращает Error.value() > 0 ? -Error.value() : Error.value()
577     Вызывает check(BytesRead > 0)
580 Возвращает MaybeWriteFile(OutData, BytesRead)
```

<a id="sym-972042"></a>

## UE::Trace::FSecureSocketStream::Read::__anon8f9008240902

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 520 · function

```
UE::Trace::FSecureSocketStream::Read::__anon8f9008240902(void* Data, uint32 Size)
```

Лямбда AST · строки 520–526

```
519 Захват лямбды — [this]
521 Если (Size > 0 && FileWriter.IsValid() /*&& !FileWriter->IsError()*/)
523   Вызывает FileWriter->Serialize(Data, Size)
525 Возвращает Size
```

<a id="sym-972043"></a>

## UE::Trace::FSecureSocketStream::Close

Source/Developer/TraceAnalysis/Private/SecureDataStream.cpp, строка 583 · function

```
void UE::Trace::FSecureSocketStream::Close()
```

AST · строки 583–587

```
585 Записывает в State значение EState::Closed
586 Вызывает FileWriter.Reset()
```

<a id="sym-972044"></a>

## UE::Trace::TInlineMemoryWriter::TInlineMemoryWriter

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 25 · prototype

```
UE::Trace::TInlineMemoryWriter::TInlineMemoryWriter()
```

[Разбор связанной реализации](symbols-0973.md#sym-972046)

<a id="sym-972045"></a>

## UE::Trace::TInlineMemoryWriter::Serialize

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 26 · prototype

```
void UE::Trace::TInlineMemoryWriter::Serialize(void * Data,int64 Num)
```

[Разбор связанной реализации](symbols-0973.md#sym-972047)

<a id="sym-972046"></a>

## UE::Trace::TInlineMemoryWriter::TInlineMemoryWriter

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 32 · function

```
UE::Trace::TInlineMemoryWriter::TInlineMemoryWriter()
```

Передаёт управление SetIsSaving с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает SetIsSaving(true)
```

<a id="sym-972047"></a>

## UE::Trace::TInlineMemoryWriter::Serialize

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 39 · function

```
void UE::Trace::TInlineMemoryWriter::Serialize(void * Data,int64 Num)
```

AST · строки 39–42

```
41 Вызывает Buffer.Append((const uint8*)Data, IntCastChecked<int32>(Num))
```

<a id="sym-972048"></a>

## UE::Trace::TPayloadBuilder::TPayloadBuilder

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 72 · prototype

```
UE::Trace::TPayloadBuilder::TPayloadBuilder(EStatusCode StatusCode)
```

[Разбор связанной реализации](symbols-0973.md#sym-972056)

<a id="sym-972049"></a>

## UE::Trace::TPayloadBuilder::TPayloadBuilder

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 73 · prototype

```
UE::Trace::TPayloadBuilder::TPayloadBuilder(const char (& Path)[N])
```

[Разбор связанной реализации](symbols-0973.md#sym-972057)

<a id="sym-972050"></a>

## UE::Trace::TPayloadBuilder::AddInteger

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 74 · prototype

```
void UE::Trace::TPayloadBuilder::AddInteger(const char (& Name)[N],int64 Value)
```

[Разбор связанной реализации](symbols-0973.md#sym-972058)

<a id="sym-972051"></a>

## UE::Trace::TPayloadBuilder::AddString

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 75 · prototype

```
void UE::Trace::TPayloadBuilder::AddString(const char (& Name)[N],const char * Value,int32 Length=-1)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 101](symbols-0973.md#sym-972057)

<a id="sym-972052"></a>

## UE::Trace::TPayloadBuilder::AddString

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 76 · prototype

```
void UE::Trace::TPayloadBuilder::AddString(const char (& Name)[N],const FStringView & String)
```

[Разбор связанной реализации](symbols-0973.md#sym-972060)

<a id="sym-972053"></a>

## UE::Trace::TPayloadBuilder::AddStringArray

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 77 · prototype

```
void UE::Trace::TPayloadBuilder::AddStringArray(const char (& Name)[N],const TArray<FString> & Values)
```

[Разбор связанной реализации](symbols-0973.md#sym-972061)

<a id="sym-972054"></a>

## UE::Trace::TPayloadBuilder::AddArray

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 79 · prototype

```
void UE::Trace::TPayloadBuilder::AddArray(const char (& Name)[N],const TArrayView<T> & Values)
```

[Разбор связанной реализации](symbols-0973.md#sym-972062)

<a id="sym-972055"></a>

## UE::Trace::TPayloadBuilder::Done

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 80 · prototype

```
FPayload UE::Trace::TPayloadBuilder::Done()
```

[Разбор связанной реализации](symbols-0973.md#sym-972063)

<a id="sym-972056"></a>

## UE::Trace::TPayloadBuilder::TPayloadBuilder

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 89 · function

```
UE::Trace::TPayloadBuilder::TPayloadBuilder(EStatusCode StatusCode)
```

AST · строки 89–93

```
91 Вызывает CborWriter.WriteContainerStart(ECborCode::Map, -1)
92 Вызывает AddInteger("$status", int32(StatusCode))
```

<a id="sym-972057"></a>

## UE::Trace::TPayloadBuilder::TPayloadBuilder

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 98 · function

```
UE::Trace::TPayloadBuilder::TPayloadBuilder(const char (& Path)[N])
```

AST · строки 98–103

```
100 Вызывает CborWriter.WriteContainerStart(ECborCode::Map, -1)
101 Вызывает AddString("$request", "GET")
102 Вызывает AddString("$path", Path, N - 1)
```

<a id="sym-972058"></a>

## UE::Trace::TPayloadBuilder::AddInteger

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 108 · function

```
void UE::Trace::TPayloadBuilder::AddInteger(const char (& Name)[N],int64 Value)
```

AST · строки 108–112

```
110 Вызывает CborWriter.WriteValue(Name, N - 1)
111 Вызывает CborWriter.WriteValue(Value)
```

<a id="sym-972059"></a>

## UE::Trace::TPayloadBuilder::AddString

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 117 · function

```
void UE::Trace::TPayloadBuilder::AddString(const char (& Name)[N],const char * Value,int Length)
```

AST · строки 117–125

```
122 Записывает в Length значение (Length < 0) ? int32(strlen(Value)) : Length
123 Вызывает CborWriter.WriteValue(Name, N - 1)
124 Вызывает CborWriter.WriteValue(Value, Length)
```

<a id="sym-972060"></a>

## UE::Trace::TPayloadBuilder::AddString

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 130 · function

```
void UE::Trace::TPayloadBuilder::AddString(const char (& Name)[N],const FStringView & String)
```

AST · строки 130–135

```
133 Вызывает CborWriter.WriteValue(Name, N - 1)
134 Вызывает CborWriter.WriteValue(String)
```

<a id="sym-972061"></a>

## UE::Trace::TPayloadBuilder::AddStringArray

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 140 · function

```
void UE::Trace::TPayloadBuilder::AddStringArray(const char (& Name)[N],const TArray<FString> & Values)
```

AST · строки 140–148

```
142 Вызывает CborWriter.WriteValue(Name, N - 1)
143 Вызывает CborWriter.WriteContainerStart(ECborCode::Array, Values.Num())
144 Перебор — for (const FString& Elem : Values)
146   Вызывает CborWriter.WriteValue(Elem)
```

<a id="sym-972062"></a>

## UE::Trace::TPayloadBuilder::AddArray

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 153 · function

```
void UE::Trace::TPayloadBuilder::AddArray(const char (& Name)[N],const TArrayView<T> & Values)
```

AST · строки 153–161

```
155 Вызывает CborWriter.WriteValue(Name, N - 1)
156 Вызывает CborWriter.WriteContainerStart(ECborCode::Array, Values.Num())
157 Перебор — for (const T& Elem : Values)
159   Вызывает CborWriter.WriteValue(Elem)
```

<a id="sym-972063"></a>

## UE::Trace::TPayloadBuilder::Done

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 165 · function

```
FPayload UE::Trace::TPayloadBuilder::Done()
```

AST · строки 165–169

```
167 Вызывает CborWriter.WriteContainerEnd()
168 Возвращает { MemoryWriter.Buffer.GetData(), uint32(MemoryWriter.Buffer.Num()) }
```

<a id="sym-972064"></a>

## UE::Trace::FResponse::GetStatusCode

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 177 · prototype

```
EStatusCode UE::Trace::FResponse::GetStatusCode() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972076)

<a id="sym-972065"></a>

## UE::Trace::FResponse::GetInt64Checked

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 178 · prototype

```
int64 UE::Trace::FResponse::GetInt64Checked(const char * Key,int64 Default) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972082)

<a id="sym-972066"></a>

## UE::Trace::FResponse::GetUint64Checked

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 179 · prototype

```
uint64 UE::Trace::FResponse::GetUint64Checked(const char * Key,uint64 Default) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972084)

<a id="sym-972067"></a>

## UE::Trace::FResponse::GetInt32Checked

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 180 · prototype

```
int32 UE::Trace::FResponse::GetInt32Checked(const char * Key,int32 Default) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972086)

<a id="sym-972068"></a>

## UE::Trace::FResponse::GetUint32Checked

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 181 · prototype

```
uint32 UE::Trace::FResponse::GetUint32Checked(const char * Key,uint32 Default) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972088)

<a id="sym-972069"></a>

## UE::Trace::FResponse::GetInteger

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 182 · function

```
int64 UE::Trace::FResponse::GetInteger(const char * Key,int64 Default) const
```

Возвращает результат GetInt64Checked с аргументами Key, Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает GetInt64Checked(Key, Default)
```

<a id="sym-972070"></a>

## UE::Trace::FResponse::GetString

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 184 · prototype

```
FUtf8StringView UE::Trace::FResponse::GetString(const char * Key,const char (& Default)[N]) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972090)

<a id="sym-972071"></a>

## UE::Trace::FResponse::GetStringArray

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 185 · prototype

```
bool UE::Trace::FResponse::GetStringArray(const char * Key,TArray<FString> & OutArray) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972077)

<a id="sym-972072"></a>

## UE::Trace::FResponse::GetData

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 186 · prototype

```
const uint8 * UE::Trace::FResponse::GetData() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972078)

<a id="sym-972073"></a>

## UE::Trace::FResponse::GetSize

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 187 · prototype

```
uint32 UE::Trace::FResponse::GetSize() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972079)

<a id="sym-972074"></a>

## UE::Trace::FResponse::Reserve

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 188 · prototype

```
uint8 * UE::Trace::FResponse::Reserve(uint32 Size)
```

[Разбор связанной реализации](symbols-0973.md#sym-972080)

<a id="sym-972075"></a>

## UE::Trace::FResponse::GetValue

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 192 · prototype

```
Type UE::Trace::FResponse::GetValue(const char * Key,Type Default,LambdaType && Lambda) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972081)

<a id="sym-972076"></a>

## UE::Trace::FResponse::GetStatusCode

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 197 · function

```
EStatusCode UE::Trace::FResponse::GetStatusCode() const
```

AST · строки 197–201

```
199 Объявляет — int32 Code = GetInt32Checked("$status", 0);
200 Возвращает Code ? EStatusCode(Code) : EStatusCode::Unknown
```

<a id="sym-972077"></a>

## UE::Trace::FResponse::GetStringArray

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 204 · function

```
bool UE::Trace::FResponse::GetStringArray(const char * Key,TArray<FString> & OutArray) const
```

AST · строки 204–230

```
206 Объявляет — FMemoryReader MemoryReader(Buffer);
207 Объявляет — FCborReader CborReader(&MemoryReader, ECborEndianness::StandardCompliant);
208 Объявляет — FCborContext Context;
209 Цикл с условием — while (CborReader.ReadNext(Context))
211   Если (Context.IsString())
213     Объявляет — uint32 Length = uint32(Context.AsLength());
214     Объявляет — uint32 Offset = uint32(MemoryReader.Tell());
215     Объявляет — auto* String = (const char*)(Buffer.GetData() + Offset - Length);
216     Если (FCStringAnsi::Strncmp(Key, String, Length) == 0)
218       Если (CborReader.ReadNext(Context) && Context.IsContainer() && Context.MajorType() == ECborCode::Array)
220         Цикл с условием — while (CborReader.ReadNext(Context) && Context.IsString())
222           Вызывает OutArray.Emplace(Context.AsString())
224         Возвращает true
229 Возвращает false
```

<a id="sym-972078"></a>

## UE::Trace::FResponse::GetData

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 233 · function

```
const uint8 * UE::Trace::FResponse::GetData() const
```

Возвращает результат Buffer.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает Buffer.GetData()
```

<a id="sym-972079"></a>

## UE::Trace::FResponse::GetSize

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 239 · function

```
uint32 UE::Trace::FResponse::GetSize() const
```

Возвращает результат Buffer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает Buffer.Num()
```

<a id="sym-972080"></a>

## UE::Trace::FResponse::Reserve

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 245 · function

```
uint8 * UE::Trace::FResponse::Reserve(uint32 Size)
```

AST · строки 245–249

```
247 Вызывает Buffer.SetNumUninitialized(Size, EAllowShrinking::No)
248 Возвращает Buffer.GetData()
```

<a id="sym-972081"></a>

## UE::Trace::FResponse::GetValue

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 253 · function

```
Type UE::Trace::FResponse::GetValue(const char * Key,Type Default,LambdaType && Lambda) const
```

AST · строки 253–288

```
255 Объявляет — FMemoryReader MemoryReader(Buffer);
256 Объявляет — FCborReader CborReader(&MemoryReader, ECborEndianness::StandardCompliant);
257 Объявляет — FCborContext Context;
259 Если (!CborReader.ReadNext(Context) || Context.MajorType() != ECborCode::Map)
261   Возвращает Default
264 Цикл с условием — while (true)
267   Если (!CborReader.ReadNext(Context) || !Context.IsString())
269     Возвращает Default
272   Объявляет — uint32 Length = static_cast<uint32>(Context.AsLength());
273   Объявляет — uint32 Offset = static_cast<uint32>(MemoryReader.Tell());
274   Объявляет — auto* String = (const char*)(Buffer.GetData() + Offset - Length);
275   Объявляет — bool bIsTarget = (FCStringAnsi::Strncmp(Key, String, Length) == 0);
278   Если (!CborReader.ReadNext(Context))
280     Возвращает Default
283   Если (bIsTarget)
285     Возвращает Lambda(Context, static_cast<uint32>(MemoryReader.Tell()))
```

<a id="sym-972082"></a>

## UE::Trace::FResponse::GetInt64Checked

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 291 · function

```
int64 UE::Trace::FResponse::GetInt64Checked(const char * Key,int64 Default) const
```

AST · строки 291–301

```
293 Возвращает GetValue( Key, Default, [this] (const FCborContext& Context, int64) { return Context.AsInt(); } )
```

<a id="sym-972083"></a>

## UE::Trace::FResponse::GetInt64Checked::__anona50e00e80102

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 297 · function

```
UE::Trace::FResponse::GetInt64Checked::__anona50e00e80102(const FCborContext& Context, int64)
```

Лямбда AST · строки 297–299

```
296 Захват лямбды — [this]
298 Возвращает Context.AsInt()
```

<a id="sym-972084"></a>

## UE::Trace::FResponse::GetUint64Checked

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 304 · function

```
uint64 UE::Trace::FResponse::GetUint64Checked(const char * Key,uint64 Default) const
```

AST · строки 304–314

```
306 Возвращает GetValue( Key, Default, [this](const FCborContext& Context, uint64) { return Context.AsUInt(); } )
```

<a id="sym-972085"></a>

## UE::Trace::FResponse::GetUint64Checked::__anona50e00e80202

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 310 · function

```
UE::Trace::FResponse::GetUint64Checked::__anona50e00e80202(const FCborContext& Context, uint64)
```

Лямбда AST · строки 310–312

```
309 Захват лямбды — [this]
311 Возвращает Context.AsUInt()
```

<a id="sym-972086"></a>

## UE::Trace::FResponse::GetInt32Checked

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 317 · function

```
int32 UE::Trace::FResponse::GetInt32Checked(const char * Key,int32 Default) const
```

AST · строки 317–329

```
319 Возвращает GetValue( Key, Default, [this](const FCborContext& Context, int32) { int64 Value = Context.AsInt(); check(Value >= INT_MIN && Value <= INT_MAX); return static_cast<int32>(Value); } )
```

<a id="sym-972087"></a>

## UE::Trace::FResponse::GetInt32Checked::__anona50e00e80302

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 323 · function

```
UE::Trace::FResponse::GetInt32Checked::__anona50e00e80302(const FCborContext& Context, int32)
```

Лямбда AST · строки 323–327

```
322 Захват лямбды — [this]
324 Объявляет — int64 Value = Context.AsInt();
325 Вызывает check(Value >= INT_MIN && Value <= INT_MAX)
326 Возвращает static_cast<int32>(Value)
```

<a id="sym-972088"></a>

## UE::Trace::FResponse::GetUint32Checked

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 332 · function

```
uint32 UE::Trace::FResponse::GetUint32Checked(const char * Key,uint32 Default) const
```

AST · строки 332–344

```
334 Возвращает GetValue( Key, Default, [this](const FCborContext& Context, uint32) { uint64 Value = Context.AsUInt(); check(Value <= UINT_MAX); return static_cast<uint32>(Value); } )
```

<a id="sym-972089"></a>

## UE::Trace::FResponse::GetUint32Checked::__anona50e00e80402

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 338 · function

```
UE::Trace::FResponse::GetUint32Checked::__anona50e00e80402(const FCborContext& Context, uint32)
```

Лямбда AST · строки 338–342

```
337 Захват лямбды — [this]
339 Объявляет — uint64 Value = Context.AsUInt();
340 Вызывает check(Value <= UINT_MAX)
341 Возвращает static_cast<uint32>(Value)
```

<a id="sym-972090"></a>

## UE::Trace::FResponse::GetString

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 348 · function

```
FUtf8StringView UE::Trace::FResponse::GetString(const char * Key,const char (& Default)[N]) const
```

AST · строки 348–366

```
350 Объявляет — FUtf8StringView DefaultView(Default, N - 1);
351 Возвращает GetValue( Key, DefaultView, [this, DefaultView] (const FCborContext& Context, uint32 Offset) { if (Context.IsString()) { uint32 Length = static_cast<uint32>(Context.AsLength()); const char* Data = (const char*)(Buffer.GetData() + Offset - Length); return FUtf8StringView(Data, Length); } return DefaultView; } )
```

<a id="sym-972091"></a>

## UE::Trace::FResponse::GetString::__anona50e00e80502

Source/Developer/TraceAnalysis/Private/Store/CborPayload.h, строка 355 · function

```
UE::Trace::FResponse::GetString::__anona50e00e80502(const FCborContext& Context, uint32 Offset)
```

Лямбда AST · строки 355–364

```
354 Захват лямбды — [this, DefaultView]
356 Если (Context.IsString())
358   Объявляет — uint32 Length = static_cast<uint32>(Context.AsLength());
359   Объявляет — const char* Data = (const char*)(Buffer.GetData() + Offset - Length);
360   Возвращает FUtf8StringView(Data, Length)
363 Возвращает DefaultView
```

<a id="sym-972092"></a>

## UE::Trace::FStoreCborClient::FStoreCborClient

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 17 · prototype

```
UE::Trace::FStoreCborClient::FStoreCborClient(asio::io_context & InIoContext)
```

[Разбор связанной реализации](symbols-0973.md#sym-972114)

<a id="sym-972093"></a>

## UE::Trace::FStoreCborClient::~FStoreCborClient

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 18 · prototype

```
UE::Trace::FStoreCborClient::~FStoreCborClient()
```

[Разбор связанной реализации](symbols-0973.md#sym-972115)

<a id="sym-972094"></a>

## UE::Trace::FStoreCborClient::IsOpen

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 19 · prototype

```
bool UE::Trace::FStoreCborClient::IsOpen() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972116)

<a id="sym-972095"></a>

## UE::Trace::FStoreCborClient::Close

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 20 · prototype

```
void UE::Trace::FStoreCborClient::Close()
```

[Разбор связанной реализации](symbols-0973.md#sym-972117)

<a id="sym-972096"></a>

## UE::Trace::FStoreCborClient::GetStoreAddress

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 21 · prototype

```
uint32 UE::Trace::FStoreCborClient::GetStoreAddress() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972118)

<a id="sym-972097"></a>

## UE::Trace::FStoreCborClient::GetStorePort

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 22 · prototype

```
uint32 UE::Trace::FStoreCborClient::GetStorePort() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972119)

<a id="sym-972098"></a>

## UE::Trace::FStoreCborClient::GetResponse

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 23 · prototype

```
const FResponse & UE::Trace::FStoreCborClient::GetResponse() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972120)

<a id="sym-972099"></a>

## UE::Trace::FStoreCborClient::Connect

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 24 · prototype

```
bool UE::Trace::FStoreCborClient::Connect(const TCHAR * Host,uint16 Port)
```

[Разбор связанной реализации](symbols-0973.md#sym-972121)

<a id="sym-972100"></a>

## UE::Trace::FStoreCborClient::GetStatus

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 25 · prototype

```
bool UE::Trace::FStoreCborClient::GetStatus() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972123)

<a id="sym-972101"></a>

## UE::Trace::FStoreCborClient::GetVersion

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 26 · prototype

```
bool UE::Trace::FStoreCborClient::GetVersion() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972124)

<a id="sym-972102"></a>

## UE::Trace::FStoreCborClient::GetTraceCount

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 27 · prototype

```
bool UE::Trace::FStoreCborClient::GetTraceCount() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972125)

<a id="sym-972103"></a>

## UE::Trace::FStoreCborClient::GetTraceInfo

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 28 · prototype

```
bool UE::Trace::FStoreCborClient::GetTraceInfo(uint32 Index) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972126)

<a id="sym-972104"></a>

## UE::Trace::FStoreCborClient::GetTraceInfoById

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 29 · prototype

```
bool UE::Trace::FStoreCborClient::GetTraceInfoById(uint32 Id) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972127)

<a id="sym-972105"></a>

## UE::Trace::FStoreCborClient::ReadTrace

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 30 · prototype

```
FTraceDataStream * UE::Trace::FStoreCborClient::ReadTrace(uint32 Id) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972128)

<a id="sym-972106"></a>

## UE::Trace::FStoreCborClient::GetSessionCount

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 31 · prototype

```
bool UE::Trace::FStoreCborClient::GetSessionCount() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972129)

<a id="sym-972107"></a>

## UE::Trace::FStoreCborClient::GetSessionInfo

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 32 · prototype

```
bool UE::Trace::FStoreCborClient::GetSessionInfo(uint32 Index) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972130)

<a id="sym-972108"></a>

## UE::Trace::FStoreCborClient::GetSessionInfoById

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 33 · prototype

```
bool UE::Trace::FStoreCborClient::GetSessionInfoById(uint32 Id) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972131)

<a id="sym-972109"></a>

## UE::Trace::FStoreCborClient::GetSessionInfoByTraceId

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 34 · prototype

```
bool UE::Trace::FStoreCborClient::GetSessionInfoByTraceId(uint32 TraceId) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972132)

<a id="sym-972110"></a>

## UE::Trace::FStoreCborClient::GetSessionInfoByTraceGuid

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 35 · prototype

```
bool UE::Trace::FStoreCborClient::GetSessionInfoByTraceGuid(const FGuid & TraceGuid) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972133)

<a id="sym-972111"></a>

## UE::Trace::FStoreCborClient::SetStoreDirectories

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 36 · prototype

```
bool UE::Trace::FStoreCborClient::SetStoreDirectories(const TCHAR * StoreDir,const TArray<FString> & AddWatchDirs,const TArray<FString> & RemoveWatchDirs)
```

[Разбор связанной реализации](symbols-0973.md#sym-972134)

<a id="sym-972112"></a>

## UE::Trace::FStoreCborClient::SetSponsored

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 37 · prototype

```
bool UE::Trace::FStoreCborClient::SetSponsored(bool bSponsored)
```

[Разбор связанной реализации](symbols-0973.md#sym-972136)

<a id="sym-972113"></a>

## UE::Trace::FStoreCborClient::Communicate

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 40 · prototype

```
bool UE::Trace::FStoreCborClient::Communicate(const FPayload & Payload) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972122)

<a id="sym-972114"></a>

## UE::Trace::FStoreCborClient::FStoreCborClient

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 50 · function

```
UE::Trace::FStoreCborClient::FStoreCborClient(asio::io_context & InIoContext)
```

AST · строки 50–54

```
51 Инициализирует — : IoContext(InIoContext) , Socket(InIoContext)
53 Пустое тело функции.
```

<a id="sym-972115"></a>

## UE::Trace::FStoreCborClient::~FStoreCborClient

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 57 · function

```
UE::Trace::FStoreCborClient::~FStoreCborClient()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает Close()
```

<a id="sym-972116"></a>

## UE::Trace::FStoreCborClient::IsOpen

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 63 · function

```
bool UE::Trace::FStoreCborClient::IsOpen() const
```

Возвращает результат Socket.is_open без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает Socket.is_open()
```

<a id="sym-972117"></a>

## UE::Trace::FStoreCborClient::Close

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 69 · function

```
void UE::Trace::FStoreCborClient::Close()
```

Передаёт управление Socket.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает Socket.close()
```

<a id="sym-972118"></a>

## UE::Trace::FStoreCborClient::GetStoreAddress

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 75 · function

```
uint32 UE::Trace::FStoreCborClient::GetStoreAddress() const
```

AST · строки 75–85

```
77 Если (!IsOpen())
79   Возвращает 0
82 Объявляет — const asio::ip::tcp::endpoint Endpoint = Socket.remote_endpoint();
83 Объявляет — asio::ip::address Address = Endpoint.address();
84 Возвращает Address.is_v4() ? Address.to_v4().to_uint() : 0
```

<a id="sym-972119"></a>

## UE::Trace::FStoreCborClient::GetStorePort

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 88 · function

```
uint32 UE::Trace::FStoreCborClient::GetStorePort() const
```

AST · строки 88–97

```
90 Если (!IsOpen())
92   Возвращает 0
95 Объявляет — const asio::ip::tcp::endpoint Endpoint = Socket.remote_endpoint();
96 Возвращает Endpoint.port()
```

<a id="sym-972120"></a>

## UE::Trace::FStoreCborClient::GetResponse

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 100 · function

```
const FResponse & UE::Trace::FStoreCborClient::GetResponse() const
```

Границы Ctags · строки 100–103

```
102 Возвращает Response
```

<a id="sym-972121"></a>

## UE::Trace::FStoreCborClient::Connect

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 106 · function

```
bool UE::Trace::FStoreCborClient::Connect(const TCHAR * InHost,uint16 InPort)
```

AST · строки 106–140

```
108 Записывает в InPort значение (InPort == 0) ? 1989 : InPort
110 Объявляет — FTCHARToUTF8 HostUtf8(InHost);
111 Объявляет — char PortString[8];
112 Вызывает FCStringAnsi::Sprintf(PortString, "%d", InPort)
114 Объявляет — asio::ip::tcp::resolver Resolver(IoContext);
115 Объявляет — asio::ip::tcp::resolver::results_type Endpoints = Resolver.resolve( asio::ip::tcp::resolver::protocol_type::v4(), (const char*)HostUtf8.Get(), PortString);
120 Объявляет — asio::error_code ErrorCode;
121 Ветка препроцессора — #if PLATFORM_WINDOWS
122   Объявляет — DWORD Flags = WSA_FLAG_NO_HANDLE_INHERIT|WSA_FLAG_OVERLAPPED;
123   Объявляет — SOCKET WinSocket = WSASocket(AF_INET, SOCK_STREAM, IPPROTO_TCP, nullptr, 0, Flags);
124   Вызывает Socket.assign(asio::ip::tcp::v4(), WinSocket)
125   Ветка препроцессора — #else
126     Вызывает Socket.open(asio::ip::tcp::v4())
129 Вызывает asio::connect(Socket, Endpoints, ErrorCode)
130 Если (ErrorCode)
132   Возвращает false
136 Записывает в Host значение InHost
137 Записывает в Port значение InPort
139 Возвращает true
```

<a id="sym-972122"></a>

## UE::Trace::FStoreCborClient::Communicate

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 143 · function

```
bool UE::Trace::FStoreCborClient::Communicate(const FPayload & Payload) const
```

AST · строки 143–191

```
145 Если (!Socket.is_open())
147   Возвращает false
150 Объявляет — asio::error_code ErrorCode;
153 Объявляет — uint32 PayloadSize = Payload.Size;
154 Вызывает asio::write(Socket, asio::buffer(&PayloadSize, sizeof(PayloadSize)), ErrorCode)
155 Вызывает asio::write(Socket, asio::buffer(Payload.Data, Payload.Size), ErrorCode)
156 Если (ErrorCode)
158   Вызывает Socket.close()
159   Возвращает false
163 Объявляет — uint32 ResponseSize = 0;
164 Вызывает asio::read(Socket, asio::buffer(&ResponseSize, sizeof(ResponseSize)), ErrorCode)
165 Если (ErrorCode)
167   Вызывает Socket.close()
168   Возвращает false
171 Если (ResponseSize == 0)
173   Вызывает Socket.close()
174   Возвращает false
177 Объявляет — uint8* Dest = Response.Reserve(ResponseSize);
178 Вызывает asio::read(Socket, asio::buffer(Dest, ResponseSize), ErrorCode)
179 Если (ErrorCode)
181   Вызывает Socket.close()
182   Возвращает false
185 Если (Response.GetStatusCode() != EStatusCode::Success)
187   Возвращает false
190 Возвращает true
```

<a id="sym-972123"></a>

## UE::Trace::FStoreCborClient::GetStatus

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 194 · function

```
bool UE::Trace::FStoreCborClient::GetStatus() const
```

AST · строки 194–199

```
196 Объявляет — TPayloadBuilder<32> Builder("v1/status");
197 Объявляет — FPayload Payload = Builder.Done();
198 Возвращает Communicate(Payload)
```

<a id="sym-972124"></a>

## UE::Trace::FStoreCborClient::GetVersion

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 202 · function

```
bool UE::Trace::FStoreCborClient::GetVersion() const
```

AST · строки 202–207

```
204 Объявляет — TPayloadBuilder<32> Builder("v1/version");
205 Объявляет — FPayload Payload = Builder.Done();
206 Возвращает Communicate(Payload)
```

<a id="sym-972125"></a>

## UE::Trace::FStoreCborClient::GetTraceCount

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 210 · function

```
bool UE::Trace::FStoreCborClient::GetTraceCount() const
```

AST · строки 210–215

```
212 Объявляет — TPayloadBuilder<32> Builder("v1/trace/count");
213 Объявляет — FPayload Payload = Builder.Done();
214 Возвращает Communicate(Payload)
```

<a id="sym-972126"></a>

## UE::Trace::FStoreCborClient::GetTraceInfo

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 218 · function

```
bool UE::Trace::FStoreCborClient::GetTraceInfo(uint32 Index) const
```

AST · строки 218–224

```
220 Объявляет — TPayloadBuilder<> Builder("v1/trace/info");
221 Вызывает Builder.AddInteger("index", Index)
222 Объявляет — FPayload Payload = Builder.Done();
223 Возвращает Communicate(Payload)
```

<a id="sym-972127"></a>

## UE::Trace::FStoreCborClient::GetTraceInfoById

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 227 · function

```
bool UE::Trace::FStoreCborClient::GetTraceInfoById(uint32 Id) const
```

AST · строки 227–233

```
229 Объявляет — TPayloadBuilder<> Builder("v1/trace/info");
230 Вызывает Builder.AddInteger("id", int32(Id))
231 Объявляет — FPayload Payload = Builder.Done();
232 Возвращает Communicate(Payload)
```

<a id="sym-972128"></a>

## UE::Trace::FStoreCborClient::ReadTrace

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 236 · function

```
FTraceDataStream * UE::Trace::FStoreCborClient::ReadTrace(uint32 Id) const
```

AST · строки 236–272

```
238 Объявляет — TPayloadBuilder<> Builder("v1/trace/read");
239 Вызывает Builder.AddInteger("id", Id)
240 Объявляет — FPayload Payload = Builder.Done();
241 Если (!Communicate(Payload))
243   Возвращает nullptr
246 Объявляет — uint32 SenderPort = Response.GetUint32Checked("port", 0);
247 Если (!SenderPort)
249   Возвращает nullptr
252 Объявляет — asio::ip::address ServerAddr = Socket.remote_endpoint().address();
253 Объявляет — asio::ip::tcp::endpoint Endpoint(ServerAddr, uint16(SenderPort));
255 Объявляет — asio::error_code ErrorCode;
256 Объявляет — asio::ip::tcp::socket SenderSocket(IoContext);
257 Ветка препроцессора — #if PLATFORM_WINDOWS
258   Объявляет — DWORD Flags = WSA_FLAG_NO_HANDLE_INHERIT|WSA_FLAG_OVERLAPPED;
259   Объявляет — SOCKET WinSocket = WSASocket(AF_INET, SOCK_STREAM, IPPROTO_TCP, nullptr, 0, Flags);
260   Вызывает SenderSocket.assign(asio::ip::tcp::v4(), WinSocket)
261   Ветка препроцессора — #else
262     Вызывает SenderSocket.open(asio::ip::tcp::v4())
265 Вызывает SenderSocket.connect(Endpoint, ErrorCode)
266 Если (ErrorCode)
268   Возвращает nullptr
271 Возвращает new FTraceDataStream(SenderSocket)
```

<a id="sym-972129"></a>

## UE::Trace::FStoreCborClient::GetSessionCount

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 275 · function

```
bool UE::Trace::FStoreCborClient::GetSessionCount() const
```

AST · строки 275–280

```
277 Объявляет — TPayloadBuilder<> Builder("v1/session/count");
278 Объявляет — FPayload Payload = Builder.Done();
279 Возвращает Communicate(Payload)
```

<a id="sym-972130"></a>

## UE::Trace::FStoreCborClient::GetSessionInfo

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 283 · function

```
bool UE::Trace::FStoreCborClient::GetSessionInfo(uint32 Index) const
```

AST · строки 283–289

```
285 Объявляет — TPayloadBuilder<> Builder("v1/session/info");
286 Вызывает Builder.AddInteger("index", int32(Index))
287 Объявляет — FPayload Payload = Builder.Done();
288 Возвращает Communicate(Payload)
```

<a id="sym-972131"></a>

## UE::Trace::FStoreCborClient::GetSessionInfoById

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 292 · function

```
bool UE::Trace::FStoreCborClient::GetSessionInfoById(uint32 Id) const
```

AST · строки 292–298

```
294 Объявляет — TPayloadBuilder<> Builder("v1/session/info");
295 Вызывает Builder.AddInteger("id", int32(Id))
296 Объявляет — FPayload Payload = Builder.Done();
297 Возвращает Communicate(Payload)
```

<a id="sym-972132"></a>

## UE::Trace::FStoreCborClient::GetSessionInfoByTraceId

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 301 · function

```
bool UE::Trace::FStoreCborClient::GetSessionInfoByTraceId(uint32 TraceId) const
```

AST · строки 301–307

```
303 Объявляет — TPayloadBuilder<> Builder("v1/session/info");
304 Вызывает Builder.AddInteger("trace_id", int32(TraceId))
305 Объявляет — FPayload Payload = Builder.Done();
306 Возвращает Communicate(Payload)
```

<a id="sym-972133"></a>

## UE::Trace::FStoreCborClient::GetSessionInfoByTraceGuid

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 310 · function

```
bool UE::Trace::FStoreCborClient::GetSessionInfoByTraceGuid(const FGuid & TraceGuid) const
```

AST · строки 310–316

```
312 Объявляет — TPayloadBuilder<> Builder("v1/session/info");
313 Вызывает Builder.AddString("trace_guid", TCHAR_TO_ANSI(*TraceGuid.ToString()))
314 Объявляет — FPayload Payload = Builder.Done();
315 Возвращает Communicate(Payload)
```

<a id="sym-972134"></a>

## UE::Trace::FStoreCborClient::SetStoreDirectories

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 319 · function

```
bool UE::Trace::FStoreCborClient::SetStoreDirectories(const TCHAR * StoreDir,const TArray<FString> & AddWatchDirs,const TArray<FString> & RemoveWatchDir)
```

AST · строки 319–340

```
321 Объявляет — TPayloadBuilder<> Builder("v1/settings/write");
322 Если (StoreDir)
324   Вызывает Builder.AddString("StoreDir", FStringView(StoreDir))
326 Объявляет — TArray<FString> WatchDirs;
327 Если (!RemoveWatchDir.IsEmpty())
329   Вызывает Algo::Transform(RemoveWatchDir, WatchDirs, [](const FString& In) { return TEXT("-") + In; })
331 Если (!AddWatchDirs.IsEmpty())
333   Вызывает WatchDirs.Append(AddWatchDirs)
335 Если (!WatchDirs.IsEmpty())
337   Вызывает Builder.AddStringArray("Additionalwatchdirs", WatchDirs)
339 Возвращает Communicate(Builder.Done())
```

<a id="sym-972135"></a>

## UE::Trace::FStoreCborClient::SetStoreDirectories::__anon6581975f0102

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 329 · function

```
UE::Trace::FStoreCborClient::SetStoreDirectories::__anon6581975f0102(const FString& In)
```

Лямбда AST · строки 329–329

```
329 Захват лямбды — []
329 Возвращает TEXT("-") + In
```

<a id="sym-972136"></a>

## UE::Trace::FStoreCborClient::SetSponsored

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 343 · function

```
bool UE::Trace::FStoreCborClient::SetSponsored(bool bSponsored)
```

AST · строки 343–348

```
345 Объявляет — TPayloadBuilder<> Builder("v1/settings/write");
346 Вызывает Builder.AddInteger("Sponsored", bSponsored ? 1 : 0)
347 Возвращает Communicate(Builder.Done())
```

<a id="sym-972137"></a>

## UE::Trace::FStoreClient::FStatus::GetStoreDir

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 355 · function

```
FUtf8StringView UE::Trace::FStoreClient::FStatus::GetStoreDir() const
```

Границы Ctags · строки 355–359

```
357 Объявляет — const FResponse* Response = (const FResponse*)this;
358 Возвращает Response->GetString("store_dir", "")
```

<a id="sym-972138"></a>

## UE::Trace::FStoreClient::FStatus::GetRecorderPort

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 362 · function

```
uint32 UE::Trace::FStoreClient::FStatus::GetRecorderPort() const
```

Границы Ctags · строки 362–366

```
364 Объявляет — const FResponse* Response = (const FResponse*)this;
365 Возвращает Response->GetUint32Checked("recorder_port", 0)
```

<a id="sym-972139"></a>

## UE::Trace::FStoreClient::FStatus::GetStorePort

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 369 · function

```
uint32 UE::Trace::FStoreClient::FStatus::GetStorePort() const
```

Границы Ctags · строки 369–373

```
371 Объявляет — const FResponse* Response = (const FResponse*)this;
372 Возвращает Response->GetUint32Checked("store_port", 0)
```

<a id="sym-972140"></a>

## UE::Trace::FStoreClient::FStatus::GetSponsored

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 376 · function

```
bool UE::Trace::FStoreClient::FStatus::GetSponsored() const
```

Границы Ctags · строки 376–380

```
378 Объявляет — const FResponse* Response = (const FResponse*)this;
379 Возвращает !!Response->GetInteger("sponsored", 0)
```

<a id="sym-972141"></a>

## UE::Trace::FStoreClient::FStatus::GetChangeSerial

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 383 · function

```
uint32 UE::Trace::FStoreClient::FStatus::GetChangeSerial() const
```

Границы Ctags · строки 383–387

```
385 Объявляет — const FResponse* Response = (const FResponse*)this;
386 Возвращает Response->GetUint32Checked("change_serial", 0)
```

<a id="sym-972142"></a>

## UE::Trace::FStoreClient::FStatus::GetSettingsSerial

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 390 · function

```
uint32 UE::Trace::FStoreClient::FStatus::GetSettingsSerial() const
```

Границы Ctags · строки 390–394

```
392 Объявляет — const FResponse* Response = (const FResponse*)this;
393 Возвращает Response->GetUint32Checked("settings_serial", 0)
```

<a id="sym-972143"></a>

## UE::Trace::FStoreClient::FStatus::GetWatchDirectories

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 397 · function

```
void UE::Trace::FStoreClient::FStatus::GetWatchDirectories(TArray<FString> & OutDirs) const
```

Границы Ctags · строки 397–401

```
399 Объявляет — const FResponse* Response = (const FResponse*)this;
400 Вызывает Response->GetStringArray("watch_dirs", OutDirs)
```

<a id="sym-972144"></a>

## UE::Trace::FStoreClient::FVersion::GetMajorVersion

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 408 · function

```
uint32 UE::Trace::FStoreClient::FVersion::GetMajorVersion() const
```

Границы Ctags · строки 408–412

```
410 Объявляет — const FResponse* Response = (const FResponse*)this;
411 Возвращает Response->GetUint32Checked("major", 0)
```

<a id="sym-972145"></a>

## UE::Trace::FStoreClient::FVersion::GetMinorVersion

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 415 · function

```
uint32 UE::Trace::FStoreClient::FVersion::GetMinorVersion() const
```

Границы Ctags · строки 415–419

```
417 Объявляет — const FResponse* Response = (const FResponse*)this;
418 Возвращает Response->GetUint32Checked("minor", 0)
```

<a id="sym-972146"></a>

## UE::Trace::FStoreClient::FVersion::GetConfiguration

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 422 · function

```
FUtf8StringView UE::Trace::FStoreClient::FVersion::GetConfiguration() const
```

Границы Ctags · строки 422–426

```
424 Объявляет — const FResponse* Response = (const FResponse*)this;
425 Возвращает Response->GetString("configuration", "unknown")
```

<a id="sym-972147"></a>

## UE::Trace::FStoreClient::FTraceInfo::GetId

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 433 · function

```
uint32 UE::Trace::FStoreClient::FTraceInfo::GetId() const
```

Границы Ctags · строки 433–437

```
435 Объявляет — const FResponse* Response = (const FResponse*)this;
436 Возвращает Response->GetUint32Checked("id", 0)
```

<a id="sym-972148"></a>

## UE::Trace::FStoreClient::FTraceInfo::GetSize

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 440 · function

```
uint64 UE::Trace::FStoreClient::FTraceInfo::GetSize() const
```

Границы Ctags · строки 440–444

```
442 Объявляет — const FResponse* Response = (const FResponse*)this;
443 Возвращает Response->GetUint64Checked("size", 0)
```

<a id="sym-972149"></a>

## UE::Trace::FStoreClient::FTraceInfo::GetTimestamp

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 447 · function

```
uint64 UE::Trace::FStoreClient::FTraceInfo::GetTimestamp() const
```

Границы Ctags · строки 447–451

```
449 Объявляет — const FResponse* Response = (const FResponse*)this;
450 Возвращает Response->GetUint64Checked("timestamp", 0)
```

<a id="sym-972150"></a>

## UE::Trace::FStoreClient::FTraceInfo::GetUri

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 454 · function

```
FUtf8StringView UE::Trace::FStoreClient::FTraceInfo::GetUri() const
```

Границы Ctags · строки 454–458

```
456 Объявляет — const FResponse* Response = (const FResponse*)this;
457 Возвращает Response->GetString("uri", "")
```

<a id="sym-972151"></a>

## UE::Trace::FStoreClient::FTraceInfo::GetName

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 461 · function

```
FUtf8StringView UE::Trace::FStoreClient::FTraceInfo::GetName() const
```

Границы Ctags · строки 461–465

```
463 Объявляет — const FResponse* Response = (const FResponse*)this;
464 Возвращает Response->GetString("name", "nameless")
```

<a id="sym-972152"></a>

## UE::Trace::FStoreClient::FTraceInfo::GetMetadataUri

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 468 · function

```
FUtf8StringView UE::Trace::FStoreClient::FTraceInfo::GetMetadataUri() const
```

Границы Ctags · строки 468–472

```
470 Объявляет — const FResponse* Response = (const FResponse*)this;
471 Возвращает Response->GetString("metadata_uri", "")
```

<a id="sym-972153"></a>

## UE::Trace::FStoreClient::FSessionInfo::GetId

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 479 · function

```
uint32 UE::Trace::FStoreClient::FSessionInfo::GetId() const
```

Границы Ctags · строки 479–483

```
481 Объявляет — const FResponse* Response = (const FResponse*)this;
482 Возвращает Response->GetUint32Checked("id", 0)
```

<a id="sym-972154"></a>

## UE::Trace::FStoreClient::FSessionInfo::GetTraceId

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 486 · function

```
uint32 UE::Trace::FStoreClient::FSessionInfo::GetTraceId() const
```

Границы Ctags · строки 486–490

```
488 Объявляет — const FResponse* Response = (const FResponse*)this;
489 Возвращает Response->GetUint32Checked("trace_id", 0)
```

<a id="sym-972155"></a>

## UE::Trace::FStoreClient::FSessionInfo::GetIpAddress

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 493 · function

```
uint32 UE::Trace::FStoreClient::FSessionInfo::GetIpAddress() const
```

Границы Ctags · строки 493–497

```
495 Объявляет — const FResponse* Response = (const FResponse*)this;
496 Возвращает Response->GetUint32Checked("ip_address", 0)
```

<a id="sym-972156"></a>

## UE::Trace::FStoreClient::FSessionInfo::GetControlPort

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 500 · function

```
uint32 UE::Trace::FStoreClient::FSessionInfo::GetControlPort() const
```

Границы Ctags · строки 500–504

```
502 Объявляет — const FResponse* Response = (const FResponse*)this;
503 Возвращает Response->GetUint32Checked("control_port", 0)
```

<a id="sym-972157"></a>

## UE::Trace::FStoreClient::Connect

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 511 · function

```
FStoreClient * UE::Trace::FStoreClient::Connect(const TCHAR * Host,uint32 Port)
```

AST · строки 511–523

```
513 Объявляет — static asio::io_context IoContext;
515 Объявляет — FStoreCborClient* Impl = new FStoreCborClient(IoContext);
516 Если (!Impl->Connect(Host, static_cast<uint16>(Port)))
518   Операция — delete Impl
519   Возвращает nullptr
522 Возвращает (FStoreClient*)Impl
```

<a id="sym-972158"></a>

## UE::Trace::FStoreClient::Create

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 526 · function

```
TUniquePtr<FStoreClient> UE::Trace::FStoreClient::Create(const TCHAR * Host,uint32 Port)
```

AST · строки 526–539

```
528 Объявляет — static asio::io_context IoContext;
530 Объявляет — FStoreCborClient* Impl = new FStoreCborClient(IoContext);
531 Если (!Impl->Connect(Host, static_cast<uint16>(Port)))
533   Операция — delete Impl
534   Возвращает nullptr
537 Объявляет — FStoreClient* Ptr = (FStoreClient*)Impl;
538 Возвращает TUniquePtr<FStoreClient>(Ptr)
```

<a id="sym-972159"></a>

## UE::Trace::FStoreClient::Reconnect

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 542 · function

```
bool UE::Trace::FStoreClient::Reconnect(const TCHAR * Host,uint32 Port)
```

AST · строки 542–546

```
544 Объявляет — FStoreCborClient* Self = (FStoreCborClient*)this;
545 Возвращает Self->Connect(Host, static_cast<uint16>(Port))
```

<a id="sym-972160"></a>

## UE::Trace::FStoreClient::operator delete

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 549 · function

```
void UE::Trace::FStoreClient::operator delete(void * Addr)
```

AST · строки 549–553

```
551 Объявляет — FStoreCborClient* Self = (FStoreCborClient*)Addr;
552 Операция — delete Self
```

<a id="sym-972161"></a>

## UE::Trace::FStoreClient::IsValid

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 556 · function

```
bool UE::Trace::FStoreClient::IsValid() const
```

AST · строки 556–560

```
558 Объявляет — const FStoreCborClient* Self = (FStoreCborClient*)this;
559 Возвращает Self->IsOpen()
```

<a id="sym-972162"></a>

## UE::Trace::FStoreClient::GetStoreAddress

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 563 · function

```
uint32 UE::Trace::FStoreClient::GetStoreAddress() const
```

AST · строки 563–567

```
565 Объявляет — const FStoreCborClient* Self = (FStoreCborClient*)this;
566 Возвращает Self->GetStoreAddress()
```

<a id="sym-972163"></a>

## UE::Trace::FStoreClient::GetStorePort

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 570 · function

```
uint32 UE::Trace::FStoreClient::GetStorePort() const
```

AST · строки 570–574

```
572 Объявляет — const FStoreCborClient* Self = (FStoreCborClient*)this;
573 Возвращает Self->GetStorePort()
```

<a id="sym-972164"></a>

## UE::Trace::FStoreClient::GetStatus

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 577 · function

```
const FStoreClient::FStatus * UE::Trace::FStoreClient::GetStatus() const
```

AST · строки 577–587

```
579 Объявляет — const FStoreCborClient* Self = (FStoreCborClient*)this;
580 Если (!Self->GetStatus())
582   Возвращает nullptr
585 Объявляет — const FResponse& Response = Self->GetResponse();
586 Возвращает (FStatus*)(&Response)
```

<a id="sym-972165"></a>

## UE::Trace::FStoreClient::GetVersion

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 590 · function

```
const FStoreClient::FVersion * UE::Trace::FStoreClient::GetVersion() const
```

AST · строки 590–600

```
592 Объявляет — const FStoreCborClient* Self = (FStoreCborClient*)this;
593 Если (!Self->GetVersion())
595   Возвращает nullptr
598 Объявляет — const FResponse& Response = Self->GetResponse();
599 Возвращает (FVersion*)(&Response)
```

<a id="sym-972166"></a>

## UE::Trace::FStoreClient::GetTraceCount

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 603 · function

```
uint32 UE::Trace::FStoreClient::GetTraceCount() const
```

AST · строки 603–612

```
605 Объявляет — const FStoreCborClient* Self = (FStoreCborClient*)this;
606 Если (!Self->GetTraceCount())
608   Возвращает 0
611 Возвращает Self->GetResponse().GetUint32Checked("count", 0)
```

<a id="sym-972167"></a>

## UE::Trace::FStoreClient::GetTraceInfo

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 615 · function

```
const FStoreClient::FTraceInfo * UE::Trace::FStoreClient::GetTraceInfo(uint32 Index) const
```

AST · строки 615–625

```
617 Объявляет — const FStoreCborClient* Self = (FStoreCborClient*)this;
618 Если (!Self->GetTraceInfo(Index))
620   Возвращает nullptr
623 Объявляет — const FResponse& Response = Self->GetResponse();
624 Возвращает (FTraceInfo*)(&Response)
```

<a id="sym-972168"></a>

## UE::Trace::FStoreClient::GetTraceInfoById

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 628 · function

```
const FStoreClient::FTraceInfo * UE::Trace::FStoreClient::GetTraceInfoById(uint32 Id) const
```

AST · строки 628–638

```
630 Объявляет — const FStoreCborClient* Self = (FStoreCborClient*)this;
631 Если (!Self->GetTraceInfoById(Id))
633   Возвращает nullptr
636 Объявляет — const FResponse& Response = Self->GetResponse();
637 Возвращает (FTraceInfo*)(&Response)
```

<a id="sym-972169"></a>

## UE::Trace::FStoreClient::ReadTrace

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 641 · function

```
FStoreClient::FTraceData UE::Trace::FStoreClient::ReadTrace(uint32 Id) const
```

AST · строки 641–645

```
643 Объявляет — const FStoreCborClient* Self = (FStoreCborClient*)this;
644 Возвращает FTraceData(Self->ReadTrace(Id))
```

<a id="sym-972170"></a>

## UE::Trace::FStoreClient::SetStoreDirectories

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 648 · function

```
bool UE::Trace::FStoreClient::SetStoreDirectories(const TCHAR * StoreDir,const TArray<FString> & AddWatchDirs,const TArray<FString> & RemoveWatchDirs)
```

AST · строки 648–654

```
652 Объявляет — FStoreCborClient* Self = (FStoreCborClient*)this;
653 Возвращает Self->SetStoreDirectories(StoreDir, AddWatchDirs, RemoveWatchDirs)
```

<a id="sym-972171"></a>

## UE::Trace::FStoreClient::SetSponsored

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 657 · function

```
bool UE::Trace::FStoreClient::SetSponsored(bool bSponsored)
```

AST · строки 657–661

```
659 Объявляет — FStoreCborClient* Self = (FStoreCborClient*)this;
660 Возвращает Self->SetSponsored(bSponsored)
```

<a id="sym-972172"></a>

## UE::Trace::FStoreClient::GetSessionCount

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 664 · function

```
uint32 UE::Trace::FStoreClient::GetSessionCount() const
```

AST · строки 664–673

```
666 Объявляет — const FStoreCborClient* Self = (FStoreCborClient*)this;
667 Если (!Self->GetSessionCount())
669   Возвращает 0
672 Возвращает Self->GetResponse().GetUint32Checked("count", 0)
```

<a id="sym-972173"></a>

## UE::Trace::FStoreClient::GetSessionInfo

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 676 · function

```
const FStoreClient::FSessionInfo * UE::Trace::FStoreClient::GetSessionInfo(uint32 Index) const
```

AST · строки 676–686

```
678 Объявляет — const FStoreCborClient* Self = (FStoreCborClient*)this;
679 Если (!Self->GetSessionInfo(Index))
681   Возвращает nullptr
684 Объявляет — const FResponse& Response = Self->GetResponse();
685 Возвращает (FSessionInfo*)(&Response)
```

<a id="sym-972174"></a>

## UE::Trace::FStoreClient::GetSessionInfoById

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 689 · function

```
const FStoreClient::FSessionInfo * UE::Trace::FStoreClient::GetSessionInfoById(uint32 Id) const
```

AST · строки 689–699

```
691 Объявляет — const FStoreCborClient* Self = (FStoreCborClient*)this;
692 Если (!Self->GetSessionInfoById(Id))
694   Возвращает nullptr
697 Объявляет — const FResponse& Response = Self->GetResponse();
698 Возвращает (FSessionInfo*)(&Response)
```

<a id="sym-972175"></a>

## UE::Trace::FStoreClient::GetSessionInfoByTraceId

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 702 · function

```
const FStoreClient::FSessionInfo * UE::Trace::FStoreClient::GetSessionInfoByTraceId(uint32 TraceId) const
```

AST · строки 702–712

```
704 Объявляет — const FStoreCborClient* Self = (FStoreCborClient*)this;
705 Если (!Self->GetSessionInfoByTraceId(TraceId))
707   Возвращает nullptr
710 Объявляет — const FResponse& Response = Self->GetResponse();
711 Возвращает (FSessionInfo*)(&Response)
```

<a id="sym-972176"></a>

## UE::Trace::FStoreClient::GetSessionInfoByGuid

Source/Developer/TraceAnalysis/Private/Store/StoreClient.cpp, строка 715 · function

```
const FStoreClient::FSessionInfo * UE::Trace::FStoreClient::GetSessionInfoByGuid(const FGuid & TraceGuid) const
```

AST · строки 715–725

```
717 Объявляет — const FStoreCborClient* Self = (FStoreCborClient*)this;
718 Если (!Self->GetSessionInfoByTraceGuid(TraceGuid))
720   Возвращает nullptr
723 Объявляет — const FResponse& Response = Self->GetResponse();
724 Возвращает (FSessionInfo*)(&Response)
```

<a id="sym-972177"></a>

## UE::Trace::FStoreConnection::FStoreConnection

Source/Developer/TraceAnalysis/Private/Store/StoreConnection.cpp, строка 15 · function

```
UE::Trace::FStoreConnection::FStoreConnection()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-972178"></a>

## UE::Trace::FStoreConnection::~FStoreConnection

Source/Developer/TraceAnalysis/Private/Store/StoreConnection.cpp, строка 21 · function

```
UE::Trace::FStoreConnection::~FStoreConnection()
```

Передаёт управление Disconnect без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает Disconnect()
```

<a id="sym-972179"></a>

## UE::Trace::FStoreConnection::ConnectToStore

Source/Developer/TraceAnalysis/Private/Store/StoreConnection.cpp, строка 28 · function

```
bool UE::Trace::FStoreConnection::ConnectToStore(const TCHAR * Host,uint32 Port)
```

AST · строки 28–43

```
30 Записывает в StoreClient значение FStoreClient::Create(Host, Port)
31 Если (!StoreClient.IsValid())
33   Возвращает false
36 Записывает в LastStoreHost значение Host
37 Записывает в LastStorePort значение Port
39 Записывает в bIsLocalHost значение LastStoreHost.Equals(TEXT("localhost"), ESearchCase::IgnoreCase) || LastStoreHost.Equals(TEXT("127.0.0.1"))
42 Возвращает true
```

<a id="sym-972180"></a>

## UE::Trace::FStoreConnection::ReconnectToStore

Source/Developer/TraceAnalysis/Private/Store/StoreConnection.cpp, строка 47 · function

```
bool UE::Trace::FStoreConnection::ReconnectToStore()
```

AST · строки 47–55

```
49 Если (!StoreClient.IsValid())
51   Возвращает false
54 Возвращает StoreClient->Reconnect(*LastStoreHost, LastStorePort)
```

<a id="sym-972181"></a>

## UE::Trace::FStoreConnection::Disconnect

Source/Developer/TraceAnalysis/Private/Store/StoreConnection.cpp, строка 59 · function

```
void UE::Trace::FStoreConnection::Disconnect()
```

Передаёт управление StoreClient.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает StoreClient.Reset()
```

<a id="sym-972182"></a>

## UE::Trace::FStoreConnection::GetStoreAddressAndPort

Source/Developer/TraceAnalysis/Private/Store/StoreConnection.cpp, строка 66 · function

```
bool UE::Trace::FStoreConnection::GetStoreAddressAndPort(uint32 & OutStoreAddress,uint32 & OutStorePort) const
```

AST · строки 66–77

```
68 Если (!StoreClient.IsValid())
70   Возвращает false
73 Объявляет — FScopeLock _(&StoreClientCriticalSection);
74 Записывает в OutStoreAddress значение StoreClient->GetStoreAddress()
75 Записывает в OutStorePort значение StoreClient->GetStorePort()
76 Возвращает true
```

<a id="sym-972183"></a>

## UE::Trace::FStoreConnection::GetStoreDir

Source/Developer/TraceAnalysis/Private/Store/StoreConnection.cpp, строка 81 · function

```
FString UE::Trace::FStoreConnection::GetStoreDir() const
```

AST · строки 81–91

```
83 Если (!StoreClient.IsValid())
85   Возвращает FString()
88 Объявляет — FScopeLock _(&StoreClientCriticalSection);
89 Объявляет — const UE::Trace::FStoreClient::FStatus* Status = StoreClient->GetStatus();
90 Возвращает Status ? FString(Status->GetStoreDir()) : FString()
```

<a id="sym-972184"></a>

## FTraceAnalysisModule::StartupModule

Source/Developer/TraceAnalysis/Private/TraceAnalysisModule.cpp, строка 8 · function

```
void FTraceAnalysisModule::StartupModule()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-972185"></a>

## FTraceAnalysisModule::GetMessageLogName

Source/Developer/TraceAnalysis/Private/TraceAnalysisModule.cpp, строка 13 · function

```
FName FTraceAnalysisModule::GetMessageLogName()
```

AST · строки 13–17

```
15 Объявляет — static FName Name("TraceAnalysis");
16 Возвращает Name
```

<a id="sym-972186"></a>

## IMPLEMENT_MODULE

Source/Developer/TraceAnalysis/Private/TraceAnalysisModule.cpp, строка 20 · prototype

```
IMPLEMENT_MODULE(FTraceAnalysisModule,TraceAnalysis)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-972187"></a>

## FTraceAnalysisModule::StartupModule

Source/Developer/TraceAnalysis/Private/TraceAnalysisModule.h, строка 9 · prototype

```
void FTraceAnalysisModule::StartupModule()
```

[Разбор связанной реализации](symbols-0973.md#sym-972184)

<a id="sym-972188"></a>

## FTraceAnalysisModule::GetMessageLogName

Source/Developer/TraceAnalysis/Private/TraceAnalysisModule.h, строка 11 · prototype

```
FName FTraceAnalysisModule::GetMessageLogName()
```

[Разбор связанной реализации](symbols-0973.md#sym-972185)

<a id="sym-972189"></a>

## UE::Trace::Private::GetEncodeMaxSize

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 19 · prototype

```
uint32 UE::Trace::Private::GetEncodeMaxSize(uint32 InputSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-972190"></a>

## UE::Trace::Private::Encode

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 20 · prototype

```
int32 UE::Trace::Private::Encode(const void * Src,int32 SrcSize,void * Dest,int32 DestSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-972191"></a>

## UE::Trace::Private::Decode

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 21 · prototype

```
int32 UE::Trace::Private::Decode(const void * Src,int32 SrcSize,void * Dest,int32 DestSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-972192"></a>

## UE::Trace::FTraceWriterEventInfo::GetFieldIndex

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 71 · function

```
uint32 UE::Trace::FTraceWriterEventInfo::GetFieldIndex(FAnsiStringView InFieldName) const
```

AST · строки 71–82

```
73 Объявляет — const uint32 FieldCount = Fields.Num();
74 Цикл — for (uint32 FieldIndex = 0; FieldIndex < FieldCount; ++FieldIndex)
76   Если (InFieldName.Equals(Fields[FieldIndex].GetName(), ESearchCase::CaseSensitive))
78     Возвращает FieldIndex
81 Возвращает FieldCount
```

<a id="sym-972193"></a>

## UE::Trace::FTraceWriterEventDeclarationBuilder::~FTraceWriterEventDeclarationBuilder

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 88 · function

```
UE::Trace::FTraceWriterEventDeclarationBuilder::~FTraceWriterEventDeclarationBuilder()
```

AST · строки 88–94

```
90 Если (!bIsCompleted)
92   Вызывает Writer.SetError(TEXT("An event declaration builder is destroyed without being completed. Check if an End() call is missing."))
```

<a id="sym-972194"></a>

## UE::Trace::FTraceWriterEventDeclarationBuilder::Field

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 98 · function

```
FTraceWriterEventDeclarationBuilder & UE::Trace::FTraceWriterEventDeclarationBuilder::Field(FAnsiStringView InFieldName,ETraceWriterFieldType InFieldType)
```

Границы Ctags · строки 98–114

```
100 Если (!EnumHasAnyFlags(InFieldType, ETraceWriterFieldType::ReferenceFlag | ETraceWriterFieldType::DefinitionIdFlag))
102   Объявляет — FTraceWriterEventFieldInfo& Field = EventInfo.Fields.Emplace_GetRef(InFieldName, InFieldType);
103   Записывает в Field.Size значение FTraceWriter::GetByteSizeForFieldType(InFieldType)
104   Если (Field.Size == 0)
106     Обновляет EventInfo.Flags операцией |= с ETraceWriterEventFlags::MaybeHasAux
109 Иначе
111   Вызывает Writer.SetError(TEXT("Invalid type for a regular event field!"))
113 Возвращает *this
```

<a id="sym-972195"></a>

## UE::Trace::FTraceWriterEventDeclarationBuilder::ReferenceField

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 118 · function

```
FTraceWriterEventDeclarationBuilder & UE::Trace::FTraceWriterEventDeclarationBuilder::ReferenceField(FAnsiStringView InFieldName,ETraceWriterFieldType InFieldType,uint16 InRefUid)
```

Границы Ctags · строки 118–135

```
120 Если (InFieldType == ETraceWriterFieldType::Reference8 || InFieldType == ETraceWriterFieldType::Reference16 || InFieldType == ETraceWriterFieldType::Reference32 || InFieldType == ETraceWriterFieldType::Reference64)
125   Объявляет — FTraceWriterEventFieldInfo& Field = EventInfo.Fields.Emplace_GetRef(InFieldName, InFieldType);
126   Записывает в Field.Size значение FTraceWriter::GetByteSizeForFieldType(InFieldType)
127   Вызывает check(Field.Size > 0)
128   Записывает в Field.RefUid значение InRefUid
130 Иначе
132   Вызывает Writer.SetError(TEXT("Invalid type for a reference event field!"))
134 Возвращает *this
```

<a id="sym-972196"></a>

## UE::Trace::FTraceWriterEventDeclarationBuilder::DefinitionIdField

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 139 · function

```
FTraceWriterEventDeclarationBuilder & UE::Trace::FTraceWriterEventDeclarationBuilder::DefinitionIdField(ETraceWriterFieldType InFieldType)
```

Границы Ctags · строки 139–155

```
141 Если (InFieldType == ETraceWriterFieldType::DefinitionId8 || InFieldType == ETraceWriterFieldType::DefinitionId16 || InFieldType == ETraceWriterFieldType::DefinitionId32 || InFieldType == ETraceWriterFieldType::DefinitionId64)
146   Объявляет — FTraceWriterEventFieldInfo& Field = EventInfo.Fields.Emplace_GetRef(ANSITEXTVIEW("DefinitionId"), InFieldType);
147   Записывает в Field.Size значение FTraceWriter::GetByteSizeForFieldType(InFieldType)
148   Вызывает check(Field.Size > 0)
150 Иначе
152   Вызывает Writer.SetError(TEXT("Invalid type for a definition event field!"))
154 Возвращает *this
```

<a id="sym-972197"></a>

## UE::Trace::FTraceWriterEventDeclarationBuilder::End

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 159 · function

```
uint32 UE::Trace::FTraceWriterEventDeclarationBuilder::End()
```

AST · строки 159–171

```
162 Вызывает Writer.WriteEventDeclaration(*this)
164 Объявляет — const uint32 EventId = EventInfo.Id;
167 Записывает в bIsCompleted значение true
168 Операция — delete this
170 Возвращает EventId
```

<a id="sym-972198"></a>

## UE::Trace::FTraceWriterFieldData::~FTraceWriterFieldData

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 177 · function

```
UE::Trace::FTraceWriterFieldData::~FTraceWriterFieldData()
```

AST · строки 177–187

```
179 Если (Size > FTraceWriterFieldData::MaxInlineDataSize)
181   Вызывает check(Buffer != nullptr)
182   Вызывает FMemory::Free(Buffer)
184 Записывает в Data значение 0
185 Записывает в Data2 значение 0
186 Записывает в Size значение 0
```

<a id="sym-972199"></a>

## UE::Trace::FTraceWriterFieldData::SetData

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 191 · function

```
void UE::Trace::FTraceWriterFieldData::SetData(const void * InData,uint32 InDataSize)
```

AST · строки 191–204

```
193 Если (InDataSize <= FTraceWriterFieldData::MaxInlineDataSize)
195   Вызывает FMemory::Memcpy(&Data, InData, InDataSize)
197 Иначе
199   Вызывает check(Buffer == nullptr)
200   Записывает в Buffer значение FMemory::Malloc(InDataSize, 0)
201   Вызывает FMemory::Memcpy(Buffer, InData, InDataSize)
203 Записывает в Size значение InDataSize
```

<a id="sym-972200"></a>

## UE::Trace::FTraceWriterEventBuilder::~FTraceWriterEventBuilder

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 210 · function

```
UE::Trace::FTraceWriterEventBuilder::~FTraceWriterEventBuilder()
```

AST · строки 210–216

```
212 Если (!bIsCompleted)
214   Вызывает Writer.SetError(TEXT("An event builder is destroyed without being completed. Check if an End() call is missing."))
```

<a id="sym-972201"></a>

## UE::Trace::FTraceWriterEventBuilder::Field

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 220 · function

```
FTraceWriterEventBuilder & UE::Trace::FTraceWriterEventBuilder::Field(uint32 Index,const void * Data,uint32 DataSize)
```

Границы Ctags · строки 220–246

```
222 Если (Writer.IsSafeModeEnabled())
224   Если (Index >= EventInfo.GetNumFields())
226     Вызывает SetErrorInvalidFieldIndex(Index)
227     Возвращает *this
229   Объявляет — const FTraceWriterEventFieldInfo& FieldInfo = EventInfo.GetField(Index);
230   Если (!EnumHasAnyFlags(FieldInfo.GetType(), ETraceWriterFieldType::ArrayFlag) || EnumHasAnyFlags(FieldInfo.GetType(), ETraceWriterFieldType::ReferenceFlag | ETraceWriterFieldType::DefinitionIdFlag) || FieldInfo.GetType() == (ETraceWriterFieldType::Bool | ETraceWriterFieldType::ArrayFlag) || // not supported by protocol 7 FTraceWriter::GetByteSizeForFieldType(FieldInfo.GetType() & ~ETraceWriterFieldType::ArrayFlag) == 0)
235     Вызывает SetErrorInvalidFieldType(Index)
236     Возвращает *this
238   Если (DataSize >= (1u << 16) || FieldInfo.GetSize() != 0)
240     Вызывает SetErrorInvalidFieldData(Index)
241     Возвращает *this
244 Вызывает Fields[Index].SetData(Data, DataSize)
245 Возвращает *this
```

<a id="sym-972202"></a>

## UE::Trace::FTraceWriterEventBuilder::CheckValidPodField

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 250 · function

```
bool UE::Trace::FTraceWriterEventBuilder::CheckValidPodField(uint32 Index,ETraceWriterFieldType FieldType,uint32 Size)
```

AST · строки 250–273

```
252 Если (Writer.IsSafeModeEnabled())
254   Если (Index >= EventInfo.GetNumFields())
256     Вызывает SetErrorInvalidFieldIndex(Index)
257     Возвращает false
259   Объявляет — const FTraceWriterEventFieldInfo& FieldInfo = EventInfo.GetField(Index);
260   Если (FieldInfo.GetSize() == 0 /*|| FTraceWriter::IsCompatibleType(FieldInfo.GetType(), FieldType)*/)
263     Вызывает SetErrorInvalidFieldType(Index)
264     Возвращает false
266   Если (Size >= (1u << 16) || FieldInfo.GetSize() != Size)
268     Вызывает SetErrorInvalidFieldData(Index)
269     Возвращает false
272 Возвращает true
```

<a id="sym-972203"></a>

## UE::Trace::FTraceWriterEventBuilder::CheckValidExactFieldType

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 277 · function

```
bool UE::Trace::FTraceWriterEventBuilder::CheckValidExactFieldType(uint32 Index,ETraceWriterFieldType FieldType)
```

AST · строки 277–293

```
279 Если (Writer.IsSafeModeEnabled())
281   Если (Index >= EventInfo.GetNumFields())
283     Вызывает SetErrorInvalidFieldIndex(Index)
284     Возвращает false
286   Если (EventInfo.GetField(Index).GetType() != FieldType)
288     Вызывает SetErrorInvalidFieldType(Index)
289     Возвращает false
292 Возвращает true
```

<a id="sym-972204"></a>

## UE::Trace::FTraceWriterEventBuilder::SetField

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 297 · function

```
void UE::Trace::FTraceWriterEventBuilder::SetField(uint32 Index,const void * Data,uint32 DataSize)
```

AST · строки 297–311

```
299 Вызывает check(Index < uint32(Fields.Num()))
300 Если (Writer.IsSafeModeEnabled())
302   Объявляет — const FTraceWriterEventFieldInfo& FieldInfo = EventInfo.GetField(Index);
303   Если (DataSize >= (1u << 16) || (FieldInfo.GetSize() != 0 && FieldInfo.GetSize() != DataSize))
306     Вызывает SetErrorInvalidFieldData(Index)
307     Завершает вызов без значения
310 Вызывает Fields[Index].SetData(Data, DataSize)
```

<a id="sym-972205"></a>

## UE::Trace::FTraceWriterEventBuilder::End

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 315 · function

```
void UE::Trace::FTraceWriterEventBuilder::End()
```

AST · строки 315–323

```
318 Вызывает Writer.WriteEvent(*this)
321 Записывает в bIsCompleted значение true
322 Операция — delete this
```

<a id="sym-972206"></a>

## UE::Trace::FTraceWriterEventBuilder::SetErrorInvalidFieldIndex

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 327 · function

```
void UE::Trace::FTraceWriterEventBuilder::SetErrorInvalidFieldIndex(uint32 Index)
```

AST · строки 327–330

```
329 Вызывает Writer.SetError(TEXT("Invalid field index!"))
```

<a id="sym-972207"></a>

## UE::Trace::FTraceWriterEventBuilder::SetErrorInvalidFieldType

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 334 · function

```
void UE::Trace::FTraceWriterEventBuilder::SetErrorInvalidFieldType(uint32 Index)
```

AST · строки 334–337

```
336 Вызывает Writer.SetError(TEXT("Invalid field type!"))
```

<a id="sym-972208"></a>

## UE::Trace::FTraceWriterEventBuilder::SetErrorInvalidFieldData

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 341 · function

```
void UE::Trace::FTraceWriterEventBuilder::SetErrorInvalidFieldData(uint32 Index)
```

AST · строки 341–344

```
343 Вызывает Writer.SetError(TEXT("Invalid field data!"))
```

<a id="sym-972209"></a>

## UE::Trace::FTraceWriter::FTraceWriter

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 350 · function

```
UE::Trace::FTraceWriter::FTraceWriter(IOutDataStream & InStream)
```

AST · строки 350–359

```
351 Инициализирует — : Stream(InStream)
353 Вызывает GenerateGuid(&TraceGuid)
354 Вызывает GenerateGuid(&SessionGuid)
356 Вызывает EventInfos.SetNumZeroed(uint32(Private::WriterProtocol::EKnownEventUids::User), EAllowShrinking::No)
358 Вызывает InitDefaultClock()
```

<a id="sym-972210"></a>

## UE::Trace::FTraceWriter::~FTraceWriter

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 363 · function

```
UE::Trace::FTraceWriter::~FTraceWriter()
```

AST · строки 363–379

```
365 Вызывает Reset()
367 Если (EventBuffer)
369   Вызывает FMemory::Free(EventBuffer)
370   Записывает в EventBuffer значение nullptr
372 Записывает в EventBufferSize значение 0
374 Если (PacketBuffer)
376   Вызывает FMemory::Free(PacketBuffer)
377   Записывает в PacketBuffer значение nullptr
```

<a id="sym-972211"></a>

## UE::Trace::FTraceWriter::Reset

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 383 · function

```
void UE::Trace::FTraceWriter::Reset()
```

AST · строки 383–443

```
385 Вызывает Stream.Close()
392 Записывает в CycleFrequency значение 0
393 Вызывает TimeGetter.Reset()
394 Записывает в StartCycle значение 0
395 Записывает в StartTimeSinceEpoch значение 0.0
397 Записывает в bUseCustomClock значение false
398 Вызывает InitDefaultClock()
402 Записывает в NextSerial значение 0
404 Записывает в UnknownEventId значение 0
405 Записывает в NewTraceEventId значение 0
406 Записывает в ThreadTimingEventId значение 0
407 Записывает в ThreadInfoEventId значение 0
408 Записывает в ThreadGroupBeginEventId значение 0
409 Записывает в ThreadGroupEndEventId значение 0
411 Вызывает Threads.Reset()
412 Записывает в CurrentThreadId значение ETransportTid::Events
414 Перебор — for (FTraceWriterEventInfo* EventInfo : EventInfos)
416   Если (EventInfo)
418     Операция — delete EventInfo
421 Вызывает EventInfos.SetNum(uint32(Private::WriterProtocol::EKnownEventUids::User), EAllowShrinking::No)
423 Если (PendingEventDeclaration)
425   Операция — delete PendingEventDeclaration
426   Записывает в PendingEventDeclaration значение nullptr
429 Если (PendingEvent)
431   Операция — delete PendingEvent
432   Записывает в PendingEvent значение nullptr
437 Записывает в EventBufferDataSize значение 0
438 Записывает в CompletedEventsDataSize значение 0
442 Вызывает LastError.Reset()
```

<a id="sym-972212"></a>

## UE::Trace::FTraceWriter::GetTransportProtocolVersion

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 447 · function

```
ETransport UE::Trace::FTraceWriter::GetTransportProtocolVersion() const
```

AST · строки 447–450

```
449 Возвращает ETransport::TidPacketSync
```

<a id="sym-972213"></a>

## UE::Trace::FTraceWriter::GetTraceProtocolVersion

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 454 · function

```
uint8 UE::Trace::FTraceWriter::GetTraceProtocolVersion() const
```

AST · строки 454–457

```
456 Возвращает (uint32)Private::WriterProtocol::EProtocol::Id
```

<a id="sym-972214"></a>

## UE::Trace::FTraceWriter::GenerateGuid

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 461 · function

```
void UE::Trace::FTraceWriter::GenerateGuid(FTraceWriter::FTraceGuid * OutGuid)
```

AST · строки 461–489

```
466 Объявляет — static uint64 State = FPlatformTime::Cycles64();
471 Объявляет — constexpr uint64 C = 0x369DEA0F31A53F85;
472 Объявляет — constexpr uint64 I = 1ull;
474 Объявляет — const uint64 TopBits = State * C + I;
475 Объявляет — const uint64 BottomBits = TopBits * C + I;
476 Записывает в State значение BottomBits
478 Записывает в *(uint64*)&OutGuid->Bits[0] значение TopBits
479 Записывает в *(uint64*)&OutGuid->Bits[2] значение BottomBits
481 Объявляет — constexpr uint8 Version = 0x40;
482 Объявляет — constexpr uint8 VersionMask = 0xf0;
483 Объявляет — constexpr uint8 Variant = 0x80;
484 Объявляет — constexpr uint8 VariantMask = 0xc0;
486 Объявляет — uint8* Octets = (uint8*)OutGuid;
487 Записывает в Octets[6] значение Version | (~VersionMask & Octets[6])
488 Записывает в Octets[8] значение Variant | (~VariantMask & Octets[8])
```

<a id="sym-972215"></a>

## UE::Trace::FTraceWriter::Begin

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 493 · function

```
void UE::Trace::FTraceWriter::Begin(ETraceWriterBeginOptions Options)
```

AST · строки 493–571

```
496 Вызывает Threads.Reset()
497 Вызывает Threads.Add({ 0, FAnsiString("NewEvents") })
498 Вызывает Threads.Add({ 1, FAnsiString("Importants") })
499 Вызывает Threads.Add({ 2, FAnsiString("OnConnect") })
500 Операция — static_assert(ETransportTid::Events == 0);
501 Операция — static_assert(ETransportTid::Importants == 1);
502 Вызывает check(Threads.Num() == (uint32)FTidPacketTransport::EThreadStreamIndex::RealThreadsStart)
504 Объявляет — constexpr uint16 GControlPort = 0;
506 Если (!bUseCustomClock)
508   Вызывает InitDefaultClock()
512 Операция — struct FHandshake { uint32 Magic = '2' | ('C' << 8) | ('R' << 16) | ('T' << 24); uint16 MetadataSize = uint16(MetadataSizeSum); uint16 MetadataField0 = uint16(sizeof(ControlPort) | (ControlPortFieldId << 8)); uint16 ControlPort = uint16(GControlPort); uint16 MetadataField1 = uint16(sizeof(FTraceGuid) | (SessionGuidFieldId << 8)); uint8 SessionGuid[16]; // Avoid padding uint16 MetadataField2 = uint16(sizeof(FTraceGuid) | (TraceGuidFieldId << 8)); uint8 TraceGuid[16]; // Avoid padding enum { MetadataSizeSum = 2 + 2 + 2 + 16 + 2 + 16, Size = MetadataSizeSum + 4 + 2, ControlPortFieldId = 0, SessionGuidFieldId = 1, TraceGuidFieldId = 2, }; }
535 Объявляет — FHandshake Handshake;
536 Вызывает FMemory::Memcpy(&Handshake.SessionGuid, &SessionGuid, sizeof(FTraceGuid))
537 Вызывает FMemory::Memcpy(&Handshake.TraceGuid, &TraceGuid, sizeof(FTraceGuid))
538 Объявляет — int32 Ret = Stream.Write(&Handshake, FHandshake::Size);
539 Если (Ret != FHandshake::Size)
541   Вызывает SetError(TEXT("Failed to write trace header!"))
542   Завершает вызов без значения
546 Операция — struct FVersions { uint8 TransportVersion = ETransport::TidPacketSync; uint8 ProtocolVersion = Private::WriterProtocol::EProtocol::Id; }
551 Объявляет — FVersions Versions;
552 Записывает в Ret значение Stream.Write(&Versions, sizeof(FVersions))
553 Если (Ret != sizeof(FVersions))
555   Вызывает SetError(TEXT("Failed to write trace header!"))
556   Завершает вызов без значения
559 Если (EnumHasAnyFlags(Options, ETraceWriterBeginOptions::DeclareDefaultEvents))
562   Вызывает DeclareDefaultEvents()
563   Вызывает WritePacket()
566 Если (EnumHasAnyFlags(Options, ETraceWriterBeginOptions::WriteNewTraceEvent))
569   Вызывает WriteNewTraceEvent()
```

<a id="sym-972216"></a>

## UE::Trace::FTraceWriter::End

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 575 · function

```
void UE::Trace::FTraceWriter::End()
```

AST · строки 575–579

```
577 Вызывает WritePacket()
578 Вызывает Stream.Close()
```

<a id="sym-972217"></a>

## UE::Trace::FTraceWriter::DeclareDefaultEvents

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 583 · function

```
void UE::Trace::FTraceWriter::DeclareDefaultEvents()
```

AST · строки 583–610

```
585 Записывает в NewTraceEventId значение DeclareEvent(ANSITEXTVIEW("$Trace"), ANSITEXTVIEW("NewTrace"), ETraceWriterEventFlags::ImportantNoSync) .Field(ANSITEXTVIEW("StartCycle"), ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("CycleFrequency"), ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("Endian"), ETraceWriterFieldType::Uint16) .Field(ANSITEXTVIEW("PointerSize"), ETraceWriterFieldType::Uint8) .Field(ANSITEXTVIEW("StartDateTime"), ETraceWriterFieldType::Float64) .End()
593 Записывает в ThreadTimingEventId значение DeclareEvent(ANSITEXTVIEW("$Trace"), ANSITEXTVIEW("ThreadTiming"), ETraceWriterEventFlags::NoSync) .Field(ANSITEXTVIEW("BaseTimestamp"), ETraceWriterFieldType::Uint64) .End()
597 Записывает в ThreadInfoEventId значение DeclareEvent(ANSITEXTVIEW("$Trace"), ANSITEXTVIEW("ThreadInfo"), ETraceWriterEventFlags::ImportantNoSync) .Field(ANSITEXTVIEW("ThreadId"), ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("SystemId"), ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("SortHint"), ETraceWriterFieldType::Int32) .Field(ANSITEXTVIEW("Name"), ETraceWriterFieldType::AnsiString) .End()
604 Записывает в ThreadGroupBeginEventId значение DeclareEvent(ANSITEXTVIEW("$Trace"), ANSITEXTVIEW("ThreadGroupBegin"), ETraceWriterEventFlags::ImportantNoSync) .Field(ANSITEXTVIEW("Name"), ETraceWriterFieldType::AnsiString) .End()
608 Записывает в ThreadGroupEndEventId значение DeclareEvent(ANSITEXTVIEW("$Trace"), ANSITEXTVIEW("ThreadGroupEnd"), ETraceWriterEventFlags::ImportantNoSync) .End()
```

<a id="sym-972218"></a>

## UE::Trace::FTraceWriter::WriteNewTraceEvent

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 614 · function

```
void UE::Trace::FTraceWriter::WriteNewTraceEvent()
```

AST · строки 614–631

```
616 Если (NewTraceEventId == 0)
618   Вызывает SetError("$Trace.NewTrace event was not declared!")
619   Завершает вызов без значения
622 Вызывает SetCurrentThread(static_cast<uint32>(ETransportTid::Importants))
624 Вызывает WriteEvent(NewTraceEventId) // ImportantNoSync .Field(0, StartCycle) .Field(1, CycleFrequency) .Field(2, uint16(0x524d)) // Endian .Field(3, uint8(sizeof(void*))) // PointerSize .Field(4, StartTimeSinceEpoch) .End()
```

<a id="sym-972219"></a>

## UE::Trace::FTraceWriter::DeclareDiagnosticsSession2Event

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 635 · function

```
uint32 UE::Trace::FTraceWriter::DeclareDiagnosticsSession2Event()
```

AST · строки 635–651

```
637 Возвращает DeclareEvent(ANSITEXTVIEW("Diagnostics"), ANSITEXTVIEW("Session2"), ETraceWriterEventFlags::ImportantNoSync) .Field(ANSITEXTVIEW("ConfigurationType"), ETraceWriterFieldType::Uint8) .Field(ANSITEXTVIEW("TargetType"), ETraceWriterFieldType::Uint8) .Field(ANSITEXTVIEW("Changelist"), ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("InstanceId"), ETraceWriterFieldType::Uint32 | ETraceWriterFieldType::ArrayFlag) .Field(ANSITEXTVIEW("Platform"), ETraceWriterFieldType::AnsiString) .Field(ANSITEXTVIEW("AppName"), ETraceWriterFieldType::AnsiString) .Field(ANSITEXTVIEW("ProjectName"), ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("Branch"), ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("BuildVersion"), ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("EngineVersion"), ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("CommandLine"), ETraceWriterFieldType::WideString) .Field(ANSITEXTVIEW("VFSPaths"), ETraceWriterFieldType::AnsiString) .End()
```

<a id="sym-972220"></a>

## UE::Trace::FTraceWriter::GetOrDeclareUnknownEventId

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 655 · function

```
uint32 UE::Trace::FTraceWriter::GetOrDeclareUnknownEventId()
```

AST · строки 655–663

```
657 Если (UnknownEventId == 0)
659   Записывает в UnknownEventId значение DeclareEvent(ANSITEXTVIEW("TraceWriter"), ANSITEXTVIEW("UnknownEvent"), ETraceWriterEventFlags::ImportantNoSync) .End()
662 Возвращает UnknownEventId
```

<a id="sym-972221"></a>

## UE::Trace::FTraceWriter::RegisterThread

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 667 · function

```
uint32 UE::Trace::FTraceWriter::RegisterThread(FAnsiStringView ThreadName,uint32 SystemId,int32 SortHint,bool bShouldWriteThreadInfo)
```

AST · строки 667–683

```
669 Объявляет — const FTraceWriterThreadInfo* FoundThread = Threads.FindByPredicate( [&ThreadName](const FTraceWriterThreadInfo& ThreadInfo) { return ThreadInfo.Id != FTraceWriterThreadInfo::InvalidThreadId && ThreadName.Equals(ThreadInfo.Name, ESearchCase::CaseSensitive); });
675 Если (FoundThread)
677   Возвращает FoundThread->Id
680 Объявляет — const uint32 ThreadId = uint32(Threads.Num());
681 Вызывает RegisterCustomThread(ThreadId, ThreadName, SystemId, SortHint, bShouldWriteThreadInfo)
682 Возвращает ThreadId
```

<a id="sym-972222"></a>

## UE::Trace::FTraceWriter::RegisterThread::__anona6ff39830202

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 671 · function

```
UE::Trace::FTraceWriter::RegisterThread::__anona6ff39830202(const FTraceWriterThreadInfo& ThreadInfo)
```

Лямбда AST · строки 671–674

```
670 Захват лямбды — [&ThreadName]
672 Возвращает ThreadInfo.Id != FTraceWriterThreadInfo::InvalidThreadId && ThreadName.Equals(ThreadInfo.Name, ESearchCase::CaseSensitive)
```

<a id="sym-972223"></a>

## UE::Trace::FTraceWriter::RegisterCustomThread

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 687 · function

```
void UE::Trace::FTraceWriter::RegisterCustomThread(uint32 ThreadId,FAnsiStringView ThreadName,uint32 SystemId,int32 SortHint,bool bShouldWriteThreadInfo)
```

AST · строки 687–712

```
689 Объявляет — const uint32 NumThreads = uint32(Threads.Num());
691 Если (ThreadId < NumThreads && Threads[ThreadId].Id != FTraceWriterThreadInfo::InvalidThreadId)
693   Вызывает SetError("Thread already registered!")
694   Завершает вызов без значения
697 Если (ThreadId >= NumThreads)
699   Вызывает Threads.AddDefaulted(ThreadId - NumThreads + 1)
702 Объявляет — FTraceWriterThreadInfo& Thread = Threads[ThreadId];
703 Записывает в Thread.Id значение ThreadId
704 Записывает в Thread.Name значение FAnsiString(ThreadName)
705 Записывает в Thread.SystemId значение SystemId
706 Записывает в Thread.SortHint значение SortHint
708 Если (bShouldWriteThreadInfo)
710   Вызывает WriteThreadInfo(Thread.Id, Thread.Name, Thread.SystemId, Thread.SortHint)
```

<a id="sym-972224"></a>

## UE::Trace::FTraceWriter::WriteThreadInfo

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 716 · function

```
void UE::Trace::FTraceWriter::WriteThreadInfo(uint32 ThreadId)
```

AST · строки 716–726

```
718 Если (ThreadId >= uint32(Threads.Num()))
720   Вызывает SetError("Thread is not registered!")
721   Завершает вызов без значения
724 Объявляет — const FTraceWriterThreadInfo& Thread = Threads[ThreadId];
725 Вызывает WriteThreadInfo(Thread.Id, Thread.Name, Thread.SystemId, Thread.SortHint)
```

<a id="sym-972225"></a>

## UE::Trace::FTraceWriter::WriteThreadInfo

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 730 · function

```
void UE::Trace::FTraceWriter::WriteThreadInfo(uint32 ThreadId,FAnsiStringView ThreadName,uint32 SystemId,int32 SortHint)
```

AST · строки 730–746

```
732 Если (ThreadInfoEventId == 0)
734   Вызывает SetError("$Trace.ThreadInfo event was not declared!")
735   Завершает вызов без значения
738 Вызывает SetCurrentThreadImportants()
740 Вызывает WriteEvent(ThreadInfoEventId) // ImportantNoSync .Field(0, ThreadId) .Field(1, SystemId) .Field(2, SortHint) .Field(3, ThreadName) .End()
```

<a id="sym-972226"></a>

## UE::Trace::FTraceWriter::SetCurrentThread

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 750 · function

```
void UE::Trace::FTraceWriter::SetCurrentThread(uint32 ThreadId)
```

AST · строки 750–774

```
752 Если (ThreadId != CurrentThreadId)
755   Вызывает WritePacket()
757   Если ((EventBufferDataSize > 0) || (PendingEvent != nullptr) || (PendingEventDeclaration != nullptr))
761     Вызывает SetError(TEXT("Cannot change the current thread while writing an event or an event declaration! Check if an End() call is missing."))
762     Завершает вызов без значения
765   Если (ThreadId >= uint32(Threads.Num()) || Threads[ThreadId].Id == FTraceWriterThreadInfo::InvalidThreadId)
768     Вызывает SetError(TEXT("Thread is not registered!"))
769     Завершает вызов без значения
772   Записывает в CurrentThreadId значение ThreadId
```

<a id="sym-972227"></a>

## UE::Trace::FTraceWriter::WriteThreadTimingEvent

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 778 · function

```
void UE::Trace::FTraceWriter::WriteThreadTimingEvent(uint64 BaseTimestamp)
```

AST · строки 778–789

```
780 Если (ThreadTimingEventId == 0)
782   Вызывает SetError("$Trace.ThreadTiming event was not declared!")
783   Завершает вызов без значения
786 Вызывает WriteEvent(ThreadTimingEventId) // NoSync .Field(0, BaseTimestamp) .End()
```

<a id="sym-972228"></a>

## UE::Trace::FTraceWriter::WriteThreadGroupBeginEvent

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 793 · function

```
void UE::Trace::FTraceWriter::WriteThreadGroupBeginEvent(FAnsiStringView GroupName)
```

AST · строки 793–806

```
795 Если (ThreadGroupBeginEventId == 0)
797   Вызывает SetError("$Trace.ThreadGroupBegin event was not declared!")
798   Завершает вызов без значения
801 Вызывает SetCurrentThreadImportants()
803 Вызывает WriteEvent(ThreadGroupBeginEventId) // ImportantNoSync .Field(0, GroupName) .End()
```

<a id="sym-972229"></a>

## UE::Trace::FTraceWriter::WriteThreadGroupEndEvent

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 810 · function

```
void UE::Trace::FTraceWriter::WriteThreadGroupEndEvent()
```

AST · строки 810–822

```
812 Если (ThreadGroupEndEventId == 0)
814   Вызывает SetError("$Trace.ThreadGroupEnd event was not declared!")
815   Завершает вызов без значения
818 Вызывает SetCurrentThreadImportants()
820 Вызывает WriteEvent(ThreadGroupEndEventId) // ImportantNoSync .End()
```

<a id="sym-972230"></a>

## UE::Trace::FTraceWriter::FindEvent

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 826 · function

```
const FTraceWriterEventInfo * UE::Trace::FTraceWriter::FindEvent(FAnsiStringView LoggerName,FAnsiStringView EventName) const
```

AST · строки 826–838

```
828 Перебор — for (const FTraceWriterEventInfo* EventInfo : EventInfos)
830   Если (EventInfo && LoggerName.Equals(EventInfo->LoggerName, ESearchCase::CaseSensitive) && EventName.Equals(EventInfo->Name, ESearchCase::CaseSensitive))
834     Возвращает EventInfo
837 Возвращает nullptr
```

<a id="sym-972231"></a>

## UE::Trace::FTraceWriter::DeclareEvent

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 842 · function

```
FTraceWriterEventDeclarationBuilder & UE::Trace::FTraceWriter::DeclareEvent(FAnsiStringView LoggerName,FAnsiStringView Name,ETraceWriterEventFlags Flags)
```

Границы Ctags · строки 842–872

```
844 Вызывает check(PendingEventDeclaration == nullptr)
846 Если (LoggerName.IsEmpty())
848   Вызывает SetError(TEXT("Logger name cannot be empty!"))
849   Записывает в LoggerName значение ANSITEXTVIEW("Unknown")
852 Если (Name.IsEmpty())
854   Вызывает SetError(TEXT("Event name cannot be empty!"))
855   Записывает в Name значение ANSITEXTVIEW("Unknown")
858 Если (EnumHasAnyFlags(Flags, ETraceWriterEventFlags::Important) && !EnumHasAnyFlags(Flags, ETraceWriterEventFlags::NoSync))
861   Вызывает SetError(TEXT("Important events cannot be sync!"))
862   Записывает в Flags значение ETraceWriterEventFlags::ImportantNoSync
865 Объявляет — FTraceWriterEventInfo* EventInfo = new FTraceWriterEventInfo(LoggerName, Name, Flags);
866 Записывает в EventInfo->Id значение static_cast<uint32>(EventInfos.Num())
867 Вызывает EventInfos.Add(EventInfo)
869 Объявляет — FTraceWriterEventDeclarationBuilder* Builder = new FTraceWriterEventDeclarationBuilder(*this, *EventInfo);
870 Записывает в PendingEventDeclaration значение Builder
871 Возвращает *Builder
```

<a id="sym-972232"></a>

## UE::Trace::FTraceWriter::WriteEventDeclaration

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 876 · function

```
void UE::Trace::FTraceWriter::WriteEventDeclaration(const FTraceWriterEventDeclarationBuilder & Builder)
```

AST · строки 876–888

```
878 Вызывает check(PendingEventDeclaration == &Builder)
879 Записывает в PendingEventDeclaration значение nullptr
881 Объявляет — const FTraceWriterEventInfo& EventInfo = Builder.EventInfo;
882 Вызывает check(EventInfos.Contains(&EventInfo))
884 Вызывает SetCurrentThread(static_cast<uint32>(ETransportTid::Events))
885 Вызывает BeginEvent()
886 Вызывает WriteEventDeclaration(EventInfo)
887 Вызывает EndEvent()
```

<a id="sym-972233"></a>

## UE::Trace::FTraceWriter::WriteEventDeclaration

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 892 · function

```
void UE::Trace::FTraceWriter::WriteEventDeclaration(const FTraceWriterEventInfo & EventInfo)
```

AST · строки 892–1055

```
898 Объявляет — using namespace Private::WriterProtocol;
902 Объявляет — const uint32 FieldCount = EventInfo.GetNumFields();
903 Если (FieldCount > 255)
905   Вызывает SetError(TEXT("Too many fields!"))
906   Завершает вызов без значения
909 Если (EventInfo.GetId() > uint32(EKnownEventUids::Max))
911   Вызывает SetError(TEXT("Event id is too large!"))
912   Завершает вызов без значения
918 Объявляет — uint32 NamesSize = 0;
920 Если (EventInfo.GetLoggerName().Len() > 255)
922   Вызывает SetError(TEXT("Logger name is too long!"))
923   Завершает вызов без значения
925 Обновляет NamesSize операцией += с EventInfo.GetLoggerName().Len()
927 Если (EventInfo.GetName().Len() > 255)
929   Вызывает SetError(TEXT("Event name is too long!"))
930   Завершает вызов без значения
932 Обновляет NamesSize операцией += с EventInfo.GetName().Len()
934 Объявляет — bool bMaybeHasAux = false;
935 Цикл — for (uint32 FieldIndex = 0; FieldIndex < FieldCount; ++FieldIndex)
937   Объявляет — const FTraceWriterEventFieldInfo& FieldInfo = EventInfo.GetField(FieldIndex);
938   Если (!EnumHasAnyFlags(FieldInfo.Type, ETraceWriterFieldType::DefinitionIdFlag))
940     Если (FieldInfo.GetName().Len() > 255)
942       Вызывает SetError(TEXT("Field name is too long!"))
943       Завершает вызов без значения
945     Обновляет NamesSize операцией += с FieldInfo.GetName().Len()
952 Объявляет — uint32 EventSize = sizeof(FNewEventEvent) // "NewEvent" event header + FieldCount * sizeof(FNewEventField) // fields + NamesSize;
956 Записывает в EventSize значение (EventSize + 1) & ~1
958 Если (EventSize >= (1u << 16))
960   Вызывает SetError(TEXT("NewEvent size is too large!"))
961   Завершает вызов без значения
964 Объявляет — const uint32 TotalEventSize = sizeof(FEventHeader) // event header (NoSync) + sizeof(uint16) // event size + EventSize;
972 Объявляет — uint8* Buffer = GetBuffer(TotalEventSize);
973 Если (!Buffer)
975   Вызывает SetError(TEXT("Failed to write new event!"))
976   Завершает вызов без значения
982 Объявляет — FEventHeader* EventHeader = (FEventHeader*)Buffer;
983 Записывает в EventHeader->Uid значение EKnownEventUids::NewEvent
984 Обновляет Buffer операцией += с sizeof(FEventHeader)
986 Записывает в *(uint16*)Buffer значение static_cast<uint16>(EventSize)
987 Обновляет Buffer операцией += с 2
989 Объявляет — FNewEventEvent& NewEvent = *(FNewEventEvent*)Buffer;
991 Записывает в NewEvent.EventUid значение static_cast<uint16>(EventInfo.GetId())
992 Записывает в NewEvent.FieldCount значение static_cast<uint8>(EventInfo.GetNumFields())
993 Записывает в NewEvent.Flags значение GetProtocolEventFlags(EventInfo.GetFlags())
994 Записывает в NewEvent.LoggerNameSize значение static_cast<uint8>(EventInfo.GetLoggerName().Len())
995 Записывает в NewEvent.EventNameSize значение static_cast<uint8>(EventInfo.GetName().Len())
998 Объявляет — uint32 Offset = 0;
999 Цикл — for (uint32 FieldIndex = 0; FieldIndex < FieldCount; ++FieldIndex)
1001   Объявляет — const FTraceWriterEventFieldInfo& FieldInfo = EventInfo.GetField(FieldIndex);
1002   Объявляет — FNewEventField& Field = *reinterpret_cast<FNewEventField*>(&NewEvent.Fields[FieldIndex]);
1003   Записывает в Field.FieldType значение GetProtocolFieldFamily(FieldInfo.GetType())
1004   Записывает в Field.Unused значение 0
1005   Объявляет — const uint8 TypeInfo = GetProtocolFieldType(FieldInfo.GetType());
1006   Выбор ветви — switch (Field.FieldType)
1008     Ветка EFieldFamily::Regular
1009       Записывает в Field.Regular.Offset значение static_cast<uint16>(Offset)
1010       Записывает в Field.Regular.Size значение FieldInfo.GetSize()
1011       Записывает в Field.Regular.TypeInfo значение TypeInfo
1012       Записывает в Field.Regular.NameSize значение static_cast<uint8>(FieldInfo.GetName().Len())
1013       Выходит из ближайшего цикла или switch — break;
1014     Ветка EFieldFamily::Reference
1015       Записывает в Field.Reference.Offset значение static_cast<uint16>(Offset)
1016       Записывает в Field.Reference.RefUid значение FieldInfo.GetRefUid()
1017       Записывает в Field.Reference.TypeInfo значение TypeInfo
1018       Записывает в Field.Reference.NameSize значение static_cast<uint8>(FieldInfo.GetName().Len())
1019       Выходит из ближайшего цикла или switch — break;
1020     Ветка EFieldFamily::DefinitionId
1021       Записывает в Field.DefinitionId.Offset значение static_cast<uint16>(Offset)
1022       Записывает в Field.DefinitionId.Unused1 значение 0
1023       Записывает в Field.DefinitionId.Unused2 значение 0
1024       Записывает в Field.DefinitionId.TypeInfo значение TypeInfo
1025       Выходит из ближайшего цикла или switch — break;
1026     Ветка default
1027       Вызывает SetError(TEXT("Invalid field type!"))
1028       Завершает вызов без значения
1030   Обновляет Offset операцией += с FieldInfo.GetSize()
1034 Объявляет — uint8* NamesCursor = (uint8*)(NewEvent.Fields + NewEvent.FieldCount);
1035 Объявляет — auto WriteName = [&NamesCursor](const FAnsiString& String) { FMemory::Memcpy(NamesCursor, *String, String.Len()); NamesCursor += String.Len(); };
1040 Вызывает WriteName(EventInfo.GetLoggerName())
1041 Вызывает WriteName(EventInfo.GetName())
1042 Цикл — for (uint32 FieldIndex = 0; FieldIndex < FieldCount; ++FieldIndex)
1044   Объявляет — const FTraceWriterEventFieldInfo& FieldInfo = EventInfo.GetField(FieldIndex);
1045   Если (!EnumHasAnyFlags(FieldInfo.Type, ETraceWriterFieldType::DefinitionIdFlag))
1047     Вызывает WriteName(FieldInfo.GetName())
1054 Вызывает AdvanceBuffer(TotalEventSize)
```

<a id="sym-972234"></a>

## UE::Trace::FTraceWriter::WriteEventDeclaration::__anona6ff39830302

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 1036 · function

```
UE::Trace::FTraceWriter::WriteEventDeclaration::__anona6ff39830302(const FAnsiString& String)
```

Лямбда AST · строки 1036–1039

```
1035 Захват лямбды — [&NamesCursor]
1037 Вызывает FMemory::Memcpy(NamesCursor, *String, String.Len())
1038 Обновляет NamesCursor операцией += с String.Len()
```

<a id="sym-972235"></a>

## UE::Trace::FTraceWriter::WriteEvent

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 1059 · function

```
FTraceWriterEventBuilder & UE::Trace::FTraceWriter::WriteEvent(uint32 EventId)
```

Границы Ctags · строки 1059–1075

```
1061 Вызывает check(PendingEvent == nullptr)
1063 Если (EventId >= static_cast<uint32>(EventInfos.Num()))
1065   Вызывает SetError(TEXT("Invalid event id!"))
1066   Записывает в EventId значение GetOrDeclareUnknownEventId()
1069 Вызывает check(EventId < static_cast<uint32>(EventInfos.Num()))
1070 Вызывает check(EventInfos[EventId] != nullptr)
1072 Объявляет — FTraceWriterEventBuilder* Builder = new FTraceWriterEventBuilder(*this, *EventInfos[EventId]);
1073 Записывает в PendingEvent значение Builder
1074 Возвращает *Builder
```

<a id="sym-972236"></a>

## UE::Trace::FTraceWriter::WriteEvent

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 1079 · function

```
void UE::Trace::FTraceWriter::WriteEvent(const FTraceWriterEventBuilder & Builder)
```

AST · строки 1079–1153

```
1081 Объявляет — using namespace Private::WriterProtocol;
1083 Вызывает check(PendingEvent == &Builder)
1084 Записывает в PendingEvent значение nullptr
1086 Объявляет — const FTraceWriterEventInfo& EventInfo = Builder.EventInfo;
1087 Вызывает check(EventInfos.Contains(&EventInfo))
1089 Объявляет — const bool bMaybeHasAux = EnumHasAnyFlags(EventInfo.GetFlags(), ETraceWriterEventFlags::MaybeHasAux);
1090 Объявляет — const bool bIsImportant = EnumHasAnyFlags(EventInfo.GetFlags(), ETraceWriterEventFlags::Important);
1091 Объявляет — bool bIsNoSync = EnumHasAnyFlags(EventInfo.GetFlags(), ETraceWriterEventFlags::NoSync);
1093 Если (bIsImportant)
1095   Если (!bIsNoSync)
1097     Вызывает SetError(TEXT("Important events must be NoSync!"))
1098     Записывает в bIsNoSync значение true
1100   Если (CurrentThreadId != uint32(ETransportTid::Importants))
1102     Вызывает SetError(TEXT("Important events can only be emitted on the Importants thread!"))
1103     Вызывает SetCurrentThread(static_cast<uint32>(ETransportTid::Importants))
1106 Иначе
1108   Если (CurrentThreadId == uint32(ETransportTid::Importants))
1110     Вызывает SetError(TEXT("Non-important events can not be emitted on the Importants thread!"))
1111     Вызывает SetCurrentThread(uint32(FTidPacketTransport::EThreadStreamIndex::RealThreadsStart))
1115 Вызывает BeginEvent()
1116 Вызывает WriteEvent(Builder, EventInfo)
1117 Вызывает EndEvent()
1119 Если (bMaybeHasAux)
1122   Объявляет — const uint32 FieldCount = EventInfo.GetNumFields();
1123   Цикл — for (uint32 FieldIndex = 0; FieldIndex < FieldCount; ++FieldIndex)
1125     Объявляет — const FTraceWriterEventFieldInfo& FieldInfo = EventInfo.GetField(FieldIndex);
1126     Объявляет — uint32 FieldSize = FieldInfo.GetSize();
1127     Если (FieldSize == 0)
1129       Объявляет — const FTraceWriterFieldData& FieldData = Builder.Fields[FieldIndex];
1130       Если (FieldData.GetSize() > 0)
1132         Вызывает WriteAuxData(FieldIndex, FieldData.GetData(), FieldData.GetSize(), bIsImportant)
1138   Вызывает BeginEvent()
1139   Объявляет — uint8* Buffer = GetBuffer(1);
1140   Если (Buffer)
1142     Записывает в *Buffer значение bIsImportant ? uint8(EKnownEventUids::AuxDataTerminal) : // no _UidShift !!! uint8(EKnownEventUids::AuxDataTerminal << EKnownEventUids::_UidShift)
1145     Вызывает AdvanceBuffer(1)
1147   Иначе
1149     Вызывает SetError(TEXT("Failed to write aux terminal event!"))
1151   Вызывает EndEvent()
```

<a id="sym-972237"></a>

## UE::Trace::FTraceWriter::WriteEvent

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 1157 · function

```
void UE::Trace::FTraceWriter::WriteEvent(const FTraceWriterEventBuilder & Builder,const FTraceWriterEventInfo & EventInfo)
```

AST · строки 1157–1283

```
1162 Объявляет — using namespace Private::WriterProtocol;
1166 Объявляет — const uint32 FieldCount = EventInfo.GetNumFields();
1167 Вызывает check(FieldCount <= 255)
1168 Вызывает check(FieldCount == Builder.Fields.Num())
1173 Объявляет — uint32 EventSize = 0;
1174 Объявляет — uint32 AuxSize = 0;
1175 Цикл — for (uint32 FieldIndex = 0; FieldIndex < FieldCount; ++FieldIndex)
1177   Объявляет — const FTraceWriterEventFieldInfo& FieldInfo = EventInfo.GetField(FieldIndex);
1178   Обновляет EventSize операцией += с FieldInfo.GetSize()
1179   Если (FieldInfo.GetSize() == 0)
1181     Объявляет — const FTraceWriterFieldData& FieldData = Builder.Fields[FieldIndex];
1182     Если (FieldData.GetSize() > 0)
1184       Обновляет AuxSize операцией += с sizeof(FAuxHeader) + FieldData.GetSize()
1188 Если (EnumHasAllFlags(EventInfo.GetFlags(), ETraceWriterEventFlags::MaybeHasAux))
1190   Обновляет AuxSize операцией += с 1
1193 Если (EventSize >= (1u << 16))
1195   Вызывает SetError(TEXT("Event size is too large!"))
1196   Завершает вызов без значения
1199 Объявляет — uint32 TotalEventSize = 0;
1200 Если (EnumHasAnyFlags(EventInfo.GetFlags(), ETraceWriterEventFlags::Important))
1202   Записывает в TotalEventSize значение sizeof(FImportantEventHeader)
1204 Иначе
1204   Если (EnumHasAnyFlags(EventInfo.GetFlags(), ETraceWriterEventFlags::NoSync))
1206     Записывает в TotalEventSize значение sizeof(FEventHeader)
1208   Иначе
1210     Записывает в TotalEventSize значение sizeof(FEventHeaderSync)
1212 Обновляет TotalEventSize операцией += с EventSize
1217 Объявляет — uint8* Buffer = GetBuffer(TotalEventSize + AuxSize);
1218 Если (!Buffer)
1220   Вызывает SetError(TEXT("Failed to write event!"))
1221   Завершает вызов без значения
1226 Если (EnumHasAnyFlags(EventInfo.GetFlags(), ETraceWriterEventFlags::Important))
1228   Если (EventSize + AuxSize >= (1u << 16))
1230     Вызывает SetError(TEXT("Important event size is too large!"))
1231     Завершает вызов без значения
1234   Вызывает check(CurrentThreadId == uint32(ETransportTid::Importants))
1235   Объявляет — uint16 Uid16 = uint16(EventInfo.GetId());
1236   Объявляет — FImportantEventHeader* EventHeader = (FImportantEventHeader*)Buffer;
1237   Записывает в EventHeader->Uid значение uint16(EventInfo.GetId())
1238   Записывает в EventHeader->Size значение uint16(EventSize + AuxSize)
1239   Обновляет Buffer операцией += с sizeof(FImportantEventHeader)
1241 Иначе
1241   Если (EnumHasAnyFlags(EventInfo.GetFlags(), ETraceWriterEventFlags::NoSync))
1243     Объявляет — FEventHeader* EventHeader = (FEventHeader*)Buffer;
1244     Записывает в EventHeader->Uid значение uint16(EventInfo.GetId() << EKnownEventUids::_UidShift) | EKnownEventUids::Flag_TwoByteUid
1245     Обновляет Buffer операцией += с sizeof(FEventHeader)
1247   Иначе
1249     Объявляет — FEventHeaderSync* EventHeader = (FEventHeaderSync*)Buffer;
1250     Вызывает FMemory::Memcpy(((uint8*)EventHeader->Data) - 3, &NextSerial, sizeof(NextSerial))
1251     Операция — ++NextSerial
1252     Записывает в EventHeader->Uid значение uint16(EventInfo.GetId() << EKnownEventUids::_UidShift) | EKnownEventUids::Flag_TwoByteUid
1253     Обновляет Buffer операцией += с sizeof(FEventHeaderSync)
1256 Цикл — for (uint32 FieldIndex = 0; FieldIndex < FieldCount; ++FieldIndex)
1258   Объявляет — const FTraceWriterEventFieldInfo& FieldInfo = EventInfo.GetField(FieldIndex);
1259   Объявляет — uint32 FieldSize = FieldInfo.GetSize();
1260   Если (FieldSize != 0)
1262     Объявляет — const FTraceWriterFieldData& FieldData = Builder.Fields[FieldIndex];
1263     Если (FieldData.GetSize() == FieldSize)
1265       Вызывает FMemory::Memcpy(Buffer, FieldData.GetData(), FieldData.GetSize())
1267     Иначе
1269       Если (FieldData.GetSize() != 0)
1271         Вызывает SetError(TEXT("Event field data does not match the field declaration!"))
1273       Вызывает FMemory::Memzero(Buffer, FieldSize)
1275     Обновляет Buffer операцией += с FieldSize
1282 Вызывает AdvanceBuffer(TotalEventSize)
```

<a id="sym-972238"></a>

## UE::Trace::FTraceWriter::WriteAuxData

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 1287 · function

```
void UE::Trace::FTraceWriter::WriteAuxData(uint32 Index,const void * Data,uint32 Size,bool bIsImportant)
```

AST · строки 1287–1305

```
1292 Объявляет — constexpr uint32 MaxAuxEventSize = 1 << 15;
1294 Цикл с условием — while (Size > 0)
1296   Объявляет — const uint32 SegmentSize = FMath::Min(MaxAuxEventSize, Size);
1298   Вызывает BeginEvent()
1299   Вызывает WriteAuxDataSegment(Index, Data, SegmentSize, bIsImportant)
1300   Вызывает EndEvent()
1302   Записывает в Data значение ((const uint8*)Data) + SegmentSize
1303   Обновляет Size операцией -= с SegmentSize
```

<a id="sym-972239"></a>

## UE::Trace::FTraceWriter::WriteAuxDataSegment

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 1309 · function

```
void UE::Trace::FTraceWriter::WriteAuxDataSegment(uint32 Index,const void * SegmentData,uint32 SegmentSize,bool bIsImportant)
```

AST · строки 1309–1335

```
1311 Объявляет — using namespace Private::WriterProtocol;
1313 Объявляет — uint32 Size = sizeof(FAuxHeader) + SegmentSize;
1315 Объявляет — uint8* Buffer = GetBuffer(Size + 1);
1316 Если (!Buffer)
1318   Вызывает SetError(TEXT("Failed to write aux event!"))
1319   Завершает вызов без значения
1323 Объявляет — uint32 Pack = SegmentSize << FAuxHeader::SizeShift;
1324 Обновляет Pack операцией |= с Index << FAuxHeader::FieldShift
1325 Вызывает FMemory::Memcpy(Buffer, &Pack, sizeof(uint32))
1326 Записывает в *Buffer значение bIsImportant ? uint8(EKnownEventUids::AuxData) : // no _UidShift !!! uint8(EKnownEventUids::AuxData << EKnownEventUids::_UidShift)
1329 Обновляет Buffer операцией += с sizeof(FAuxHeader)
1332 Вызывает FMemory::Memcpy(Buffer, SegmentData, SegmentSize)
1334 Вызывает AdvanceBuffer(Size)
```

<a id="sym-972240"></a>

## UE::Trace::FTraceWriter::WriteEnterScopeEvent

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 1339 · function

```
void UE::Trace::FTraceWriter::WriteEnterScopeEvent()
```

AST · строки 1339–1345

```
1341 Вызывает BeginEvent()
1342 Объявляет — using namespace Private::WriterProtocol;
1343 Вызывает WriteScopeEventPrivate(uint8(EKnownEventUids::EnterScope << EKnownEventUids::_UidShift))
1344 Вызывает EndEvent()
```

<a id="sym-972241"></a>

## UE::Trace::FTraceWriter::WriteLeaveScopeEvent

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 1349 · function

```
void UE::Trace::FTraceWriter::WriteLeaveScopeEvent()
```

AST · строки 1349–1355

```
1351 Вызывает BeginEvent()
1352 Объявляет — using namespace Private::WriterProtocol;
1353 Вызывает WriteScopeEventPrivate(uint8(EKnownEventUids::LeaveScope << EKnownEventUids::_UidShift))
1354 Вызывает EndEvent()
```

<a id="sym-972242"></a>

## UE::Trace::FTraceWriter::WriteStampedEnterScopeEvent

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 1359 · function

```
void UE::Trace::FTraceWriter::WriteStampedEnterScopeEvent(uint64 Timestamp)
```

AST · строки 1359–1366

```
1361 Вызывает BeginEvent()
1362 Объявляет — using namespace Private::WriterProtocol;
1363 Объявляет — constexpr uint8 Uid = uint8(EKnownEventUids::EnterScope_TB << EKnownEventUids::_UidShift);
1364 Вызывает WriteStampedScopeEventPrivate(Uid, Timestamp)
1365 Вызывает EndEvent()
```

<a id="sym-972243"></a>

## UE::Trace::FTraceWriter::WriteStampedLeaveScopeEvent

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 1370 · function

```
void UE::Trace::FTraceWriter::WriteStampedLeaveScopeEvent(uint64 Timestamp)
```

AST · строки 1370–1377

```
1372 Вызывает BeginEvent()
1373 Объявляет — using namespace Private::WriterProtocol;
1374 Объявляет — constexpr uint8 Uid = uint8(EKnownEventUids::LeaveScope_TB << EKnownEventUids::_UidShift);
1375 Вызывает WriteStampedScopeEventPrivate(Uid, Timestamp)
1376 Вызывает EndEvent()
```

<a id="sym-972244"></a>

## UE::Trace::FTraceWriter::WriteScopeEventPrivate

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 1381 · function

```
void UE::Trace::FTraceWriter::WriteScopeEventPrivate(uint8 Uid)
```

AST · строки 1381–1393

```
1383 Объявляет — uint8* Buffer = GetBuffer(1);
1384 Если (!Buffer)
1386   Вызывает SetError(TEXT("Failed to write *Scope event!"))
1387   Завершает вызов без значения
1390 Записывает в *Buffer значение Uid
1392 Вызывает AdvanceBuffer(1)
```

<a id="sym-972245"></a>

## UE::Trace::FTraceWriter::WriteStampedScopeEventPrivate

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 1397 · function

```
void UE::Trace::FTraceWriter::WriteStampedScopeEventPrivate(uint8 Uid,uint64 Timestamp)
```

AST · строки 1397–1418

```
1399 Объявляет — constexpr uint32 Size = sizeof(uint64);
1401 Объявляет — uint8* Buffer = GetBuffer(Size);
1402 Если (!Buffer)
1404   Вызывает SetError(TEXT("Failed to write *Scope_TB event!"))
1405   Завершает вызов без значения
1408 Объявляет — const uint64 RelativeTimestamp = Timestamp - GetStartTime();
1409 Если ((RelativeTimestamp >> 56) != 0)
1411   Вызывает SetError(TEXT("Relative timestamp is too large!"))
1414 Объявляет — const uint64 Pack = (RelativeTimestamp << 8) + Uid;
1415 Вызывает FMemory::Memcpy(Buffer, &Pack, sizeof(uint64))
1417 Вызывает AdvanceBuffer(Size)
```

<a id="sym-972246"></a>

## UE::Trace::FTraceWriter::GetByteSizeForFieldType

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 1422 · function

```
uint16 UE::Trace::FTraceWriter::GetByteSizeForFieldType(ETraceWriterFieldType Type)
```

AST · строки 1422–1454

```
1424 Если (EnumHasAnyFlags(Type, ETraceWriterFieldType::ArrayFlag))
1426   Возвращает 0
1429 Выбор ветви — switch (Type & ETraceWriterFieldType::IndexMask)
1431   Ветка ETraceWriterFieldType::Bool
1432   Ветка ETraceWriterFieldType::Uint8
1433   Ветка ETraceWriterFieldType::Int8
1434     Возвращает 1
1436   Ветка ETraceWriterFieldType::Uint16
1437   Ветка ETraceWriterFieldType::Int16
1438     Возвращает 2
1440   Ветка ETraceWriterFieldType::Uint32
1441   Ветка ETraceWriterFieldType::Int32
1442   Ветка ETraceWriterFieldType::Float32
1443     Возвращает 4
1445   Ветка ETraceWriterFieldType::Uint64
1446   Ветка ETraceWriterFieldType::Int64
1447   Ветка ETraceWriterFieldType::Float64
1448   Ветка ETraceWriterFieldType::Pointer
1449     Возвращает 8
1451   Ветка default
1452     Возвращает 0
```

<a id="sym-972247"></a>

## UE::Trace::FTraceWriter::GetProtocolFieldFamily

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 1458 · function

```
uint8 UE::Trace::FTraceWriter::GetProtocolFieldFamily(ETraceWriterFieldType Type)
```

AST · строки 1458–1479

```
1463 Объявляет — using namespace Private::WriterProtocol;
1465 Если ((Type & ETraceWriterFieldType::FlagsMask) == ETraceWriterFieldType::None || (Type & ETraceWriterFieldType::FlagsMask) == ETraceWriterFieldType::ArrayFlag)
1468   Возвращает EFieldFamily::Regular
1470 Если ((Type & ETraceWriterFieldType::FlagsMask) == ETraceWriterFieldType::ReferenceFlag)
1472   Возвращает EFieldFamily::Reference
1474 Если ((Type & ETraceWriterFieldType::FlagsMask) == ETraceWriterFieldType::DefinitionIdFlag)
1476   Возвращает EFieldFamily::DefinitionId
1478 Возвращает 0xFF
```

<a id="sym-972248"></a>

## UE::Trace::FTraceWriter::GetProtocolFieldType

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 1483 · function

```
uint8 UE::Trace::FTraceWriter::GetProtocolFieldType(ETraceWriterFieldType Type)
```

AST · строки 1483–1543

```
1487 Объявляет — using namespace Private::WriterProtocol;
1489 Если (EnumHasAnyFlags(Type, ETraceWriterFieldType::ArrayFlag))
1491   Возвращает uint8(EFieldType::Array) | GetProtocolFieldType(Type & ~ETraceWriterFieldType::ArrayFlag)
1494 Если (EnumHasAnyFlags(Type, ETraceWriterFieldType::ReferenceFlag))
1496   Выбор ветви — switch (Type & (ETraceWriterFieldType::IndexMask | ETraceWriterFieldType::ReferenceFlag))
1498     Ветка ETraceWriterFieldType::Reference8
1498       Возвращает uint8(EFieldType::Uint8)
1499     Ветка ETraceWriterFieldType::Reference16
1499       Возвращает uint8(EFieldType::Uint16)
1500     Ветка ETraceWriterFieldType::Reference32
1500       Возвращает uint8(EFieldType::Uint32)
1501     Ветка ETraceWriterFieldType::Reference64
1501       Возвращает uint8(EFieldType::Uint64)
1503   Возвращает 0
1506 Если (EnumHasAnyFlags(Type, ETraceWriterFieldType::DefinitionIdFlag))
1508   Выбор ветви — switch (Type & (ETraceWriterFieldType::IndexMask | ETraceWriterFieldType::DefinitionIdFlag))
1510     Ветка ETraceWriterFieldType::DefinitionId8
1510       Возвращает uint8(EFieldType::Uint8)
1511     Ветка ETraceWriterFieldType::DefinitionId16
1511       Возвращает uint8(EFieldType::Uint16)
1512     Ветка ETraceWriterFieldType::DefinitionId32
1512       Возвращает uint8(EFieldType::Uint32)
1513     Ветка ETraceWriterFieldType::DefinitionId64
1513       Возвращает uint8(EFieldType::Uint64)
1515   Возвращает 0
1518 Выбор ветви — switch (Type & ETraceWriterFieldType::IndexMask)
1520   Ветка ETraceWriterFieldType::None
1520     Возвращает 0
1521   Ветка ETraceWriterFieldType::Bool
1521     Возвращает uint8(EFieldType::Bool)
1522   Ветка ETraceWriterFieldType::Uint8
1522     Возвращает uint8(EFieldType::Uint8)
1523   Ветка ETraceWriterFieldType::Uint16
1523     Возвращает uint8(EFieldType::Uint16)
1524   Ветка ETraceWriterFieldType::Uint32
1524     Возвращает uint8(EFieldType::Uint32)
1526   Ветка ETraceWriterFieldType::Uint64
1526     Возвращает uint8(EFieldType::Uint64)
1528   Ветка ETraceWriterFieldType::Int8
1528     Возвращает uint8(EFieldType::Int8)
1529   Ветка ETraceWriterFieldType::Int16
1529     Возвращает uint8(EFieldType::Int16)
1530   Ветка ETraceWriterFieldType::Int32
1530     Возвращает uint8(EFieldType::Int32)
1532   Ветка ETraceWriterFieldType::Int64
1532     Возвращает uint8(EFieldType::Int64)
1534   Ветка ETraceWriterFieldType::Float32
1534     Возвращает uint8(EFieldType::Float32)
1535   Ветка ETraceWriterFieldType::Float64
1535     Возвращает uint8(EFieldType::Float64)
1536   Ветка ETraceWriterFieldType::AnsiString
1536     Возвращает uint8(EFieldType::AnsiString)
1537   Ветка ETraceWriterFieldType::WideString
1537     Возвращает uint8(EFieldType::WideString)
1539   Ветка ETraceWriterFieldType::Pointer
1539     Возвращает uint8(EFieldType::Pointer)
1540   Ветка default
1541     Возвращает 0
```

<a id="sym-972249"></a>

## UE::Trace::FTraceWriter::ConvertFieldType

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 1547 · function

```
ETraceWriterFieldType UE::Trace::FTraceWriter::ConvertFieldType(const UE::Trace::IAnalyzer::FEventFieldInfo & FieldInfo)
```

AST · строки 1547–1614

```
1549 Объявляет — ETraceWriterFieldType WriterFieldType = ETraceWriterFieldType::None;
1551 Операция — using EType = UE::Trace::IAnalyzer::FEventFieldInfo::EType;
1552 Объявляет — const EType Type = FieldInfo.GetType();
1553 Выбор ветви — switch (Type)
1555   Ветка EType::Integer
1556     Если (FieldInfo.IsSigned())
1558       Выбор ветви — switch (FieldInfo.GetTypeSize())
1560         Ветка 1
1560           Записывает в WriterFieldType значение ETraceWriterFieldType::Int8
1560           Выходит из ближайшего цикла или switch — break;
1561         Ветка 2
1561           Записывает в WriterFieldType значение ETraceWriterFieldType::Int16
1561           Выходит из ближайшего цикла или switch — break;
1562         Ветка 4
1562           Записывает в WriterFieldType значение ETraceWriterFieldType::Int32
1562           Выходит из ближайшего цикла или switch — break;
1563         Ветка 8
1563           Записывает в WriterFieldType значение ETraceWriterFieldType::Int64
1563           Выходит из ближайшего цикла или switch — break;
1566     Иначе
1568       Выбор ветви — switch (FieldInfo.GetTypeSize())
1570         Ветка 1
1570           Записывает в WriterFieldType значение ETraceWriterFieldType::Uint8
1570           Выходит из ближайшего цикла или switch — break;
1571         Ветка 2
1571           Записывает в WriterFieldType значение ETraceWriterFieldType::Uint16
1571           Выходит из ближайшего цикла или switch — break;
1572         Ветка 4
1572           Записывает в WriterFieldType значение ETraceWriterFieldType::Uint32
1572           Выходит из ближайшего цикла или switch — break;
1573         Ветка 8
1573           Записывает в WriterFieldType значение ETraceWriterFieldType::Uint64
1573           Выходит из ближайшего цикла или switch — break;
1576     Если (FieldInfo.IsArray())
1578       Вызывает EnumAddFlags(WriterFieldType, ETraceWriterFieldType::ArrayFlag)
1580     Выходит из ближайшего цикла или switch — break;
1582   Ветка EType::Float
1583     Если (FieldInfo.GetTypeSize() == 4)
1585       Записывает в WriterFieldType значение ETraceWriterFieldType::Float32
1587     Иначе
1589       Вызывает check(FieldInfo.GetTypeSize() == 8)
1590       Записывает в WriterFieldType значение ETraceWriterFieldType::Float64
1592     Если (FieldInfo.IsArray())
1594       Вызывает EnumAddFlags(WriterFieldType, ETraceWriterFieldType::ArrayFlag)
1596     Выходит из ближайшего цикла или switch — break;
1598   Ветка EType::AnsiString
1598     Записывает в WriterFieldType значение ETraceWriterFieldType::AnsiString
1598     Выходит из ближайшего цикла или switch — break;
1599   Ветка EType::WideString
1599     Записывает в WriterFieldType значение ETraceWriterFieldType::WideString
1599     Выходит из ближайшего цикла или switch — break;
1601   Ветка EType::Reference8
1601     Записывает в WriterFieldType значение ETraceWriterFieldType::ReferenceFlag | ETraceWriterFieldType::Uint8
1601     Выходит из ближайшего цикла или switch — break;
1602   Ветка EType::Reference16
1602     Записывает в WriterFieldType значение ETraceWriterFieldType::ReferenceFlag | ETraceWriterFieldType::Uint16
1602     Выходит из ближайшего цикла или switch — break;
1603   Ветка EType::Reference32
1603     Записывает в WriterFieldType значение ETraceWriterFieldType::ReferenceFlag | ETraceWriterFieldType::Uint32
1603     Выходит из ближайшего цикла или switch — break;
1604   Ветка EType::Reference64
1604     Записывает в WriterFieldType значение ETraceWriterFieldType::ReferenceFlag | ETraceWriterFieldType::Uint64
1604     Выходит из ближайшего цикла или switch — break;
1607 Если (EnumHasAnyFlags(WriterFieldType, ETraceWriterFieldType::ReferenceFlag) && FCStringAnsi::Strcmp(FieldInfo.GetName(), "DefinitionId") == 0)
1610   Записывает в WriterFieldType значение ETraceWriterFieldType::DefinitionIdFlag | (WriterFieldType & ~ETraceWriterFieldType::ReferenceFlag)
1613 Возвращает WriterFieldType
```

<a id="sym-972250"></a>

## UE::Trace::FTraceWriter::GetBuffer

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 1618 · function

```
uint8 * UE::Trace::FTraceWriter::GetBuffer(uint32 RequiredDataSize)
```

AST · строки 1618–1628

```
1620 Объявляет — const uint32 TotalDataSize = MaxPacketHeaderSize + EventBufferDataSize + RequiredDataSize;
1621 Если (TotalDataSize > EventBufferSize)
1623   Объявляет — constexpr uint32 PageSize = 64 * 1024;
1624   Записывает в EventBufferSize значение (TotalDataSize + PageSize - 1) & ~(PageSize - 1)
1625   Записывает в EventBuffer значение (uint8*)FMemory::Realloc(EventBuffer, EventBufferSize, 0)
1627 Возвращает EventBuffer + MaxPacketHeaderSize + EventBufferDataSize
```

<a id="sym-972251"></a>

## UE::Trace::FTraceWriter::AdvanceBuffer

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 1632 · function

```
void UE::Trace::FTraceWriter::AdvanceBuffer(uint32 DataSize)
```

AST · строки 1632–1636

```
1634 Обновляет EventBufferDataSize операцией += с DataSize
1635 Вызывает check(MaxPacketHeaderSize + EventBufferDataSize <= EventBufferSize)
```

<a id="sym-972252"></a>

## UE::Trace::FTraceWriter::BeginEvent

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 1640 · function

```
void UE::Trace::FTraceWriter::BeginEvent()
```

AST · строки 1640–1642

```
1641 Пустое тело функции.
```

<a id="sym-972253"></a>

## UE::Trace::FTraceWriter::EndEvent

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 1646 · function

```
void UE::Trace::FTraceWriter::EndEvent()
```

AST · строки 1646–1663

```
1648 Если (EventBufferDataSize > MaxDecodedBufferSize)
1653   Вызывает WritePacket()
1654   Вызывает check(EventBufferDataSize <= MaxDecodedBufferSize)
1657 Записывает в CompletedEventsDataSize значение EventBufferDataSize
1659 Если (CompletedEventsDataSize >= FlushPacketThreshold)
1661   Вызывает WritePacket()
```

<a id="sym-972254"></a>

## UE::Trace::FTraceWriter::WritePacket

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 1667 · function

```
void UE::Trace::FTraceWriter::WritePacket()
```

AST · строки 1667–1728

```
1669 Если (CompletedEventsDataSize == 0)
1671   Завершает вызов без значения
1674 Объявляет — using namespace UE::Trace::Private;
1676 Объявляет — uint8* Data = EventBuffer + MaxPacketHeaderSize;
1677 Объявляет — uint32 Size = CompletedEventsDataSize;
1678 Вызывает check(Size <= MaxDecodedBufferSize)
1680 Объявляет — bool bWriteUncompressedData = false;
1684 Если (Size > MinEncodedBufferSize && Size <= MaxEncodedBufferSize)
1686   Если (PacketBuffer == nullptr)
1688     Записывает в PacketBuffer значение (uint8*)FMemory::Malloc(MaxPacketBufferSize, 0)
1690   Объявляет — FTidPacketEncoded& Packet = *(FTidPacketEncoded*)PacketBuffer;
1691   Объявляет — const int32 EncodedSize = Encode(Data, Size, Packet.Data, MaxEncodedBufferSize + EncodingOverhead);
1692   Если (EncodedSize > 0 && uint32(EncodedSize) < Size)
1694     Записывает в Packet.PacketSize значение uint16(sizeof(FTidPacketEncoded) + EncodedSize)
1695     Записывает в Packet.ThreadId значение FTidPacketBase::EncodedMarker
1696     Обновляет Packet.ThreadId операцией |= с uint16(CurrentThreadId & FTidPacketBase::ThreadIdMask)
1697     Записывает в Packet.DecodedSize значение uint16(Size)
1698     Вызывает Stream.Write(&Packet, Packet.PacketSize)
1700   Иначе
1702     Записывает в bWriteUncompressedData значение true
1705 Иначе
1707   Записывает в bWriteUncompressedData значение true
1710 Если (bWriteUncompressedData)
1712   Обновляет Data операцией -= с sizeof(FTidPacket)
1713   Обновляет Size операцией += с sizeof(FTidPacket)
1714   Объявляет — FTidPacket& Packet = *(FTidPacket*)Data;
1715   Записывает в Packet.PacketSize значение uint16(Size)
1716   Записывает в Packet.ThreadId значение uint16(CurrentThreadId & FTidPacketBase::ThreadIdMask)
1717   Вызывает Stream.Write(Data, Size)
1720 Вызывает check(EventBufferDataSize >= CompletedEventsDataSize)
1721 Обновляет EventBufferDataSize операцией -= с CompletedEventsDataSize
1722 Если (EventBufferDataSize > 0)
1724   Вызывает FMemory::Memmove(EventBuffer + MaxPacketHeaderSize, EventBuffer + MaxPacketHeaderSize + CompletedEventsDataSize, EventBufferDataSize)
1727 Записывает в CompletedEventsDataSize значение 0
```

<a id="sym-972255"></a>

## UE::Trace::FTraceWriter::InitDefaultClock

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 1732 · function

```
void UE::Trace::FTraceWriter::InitDefaultClock()
```

AST · строки 1732–1743

```
1734 Вызывает check(!bUseCustomClock)
1736 Записывает в CycleFrequency значение FPlatformTime::SecondsToCycles64(1.0)
1737 Записывает в TimeGetter значение []() { return FPlatformTime::Cycles64(); }
1739 Записывает в StartCycle значение FPlatformTime::Cycles64()
1742 Записывает в StartTimeSinceEpoch значение FDateTime::Now().ToUnixTimestampDecimal()
```

<a id="sym-972256"></a>

## UE::Trace::FTraceWriter::InitDefaultClock::__anona6ff39830402

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 1737 · function

```
UE::Trace::FTraceWriter::InitDefaultClock::__anona6ff39830402()
```

Лямбда AST · строки 1737–1737

```
1737 Захват лямбды — []
1737 Возвращает FPlatformTime::Cycles64()
```

<a id="sym-972257"></a>

## UE::Trace::FTraceWriter::SetError

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 1747 · function

```
void UE::Trace::FTraceWriter::SetError(FString && InError)
```

Передаёт управление Errors.Push с аргументами InError. Сам вызов записан как отдельная инструкция.

AST · строки 1747–1750

```
1749 Вызывает Errors.Push(InError)
```

<a id="sym-972258"></a>

## UE::Trace::FTraceWriter::GetLastError

Source/Developer/TraceAnalysis/Private/TraceWriter.cpp, строка 1754 · function

```
const FString & UE::Trace::FTraceWriter::GetLastError() const
```

Границы Ctags · строки 1754–1765

```
1756 Если (Errors.Num() > 0)
1758   Записывает в LastError значение Errors.Pop()
1760 Иначе
1762   Вызывает LastError.Reset()
1764 Возвращает LastError
```

<a id="sym-972259"></a>

## UE::Trace::DECLARE_DELEGATE_TwoParams

Source/Developer/TraceAnalysis/Public/Trace/Analysis.h, строка 25 · prototype

```
UE::Trace::DECLARE_DELEGATE_TwoParams(FMessageDelegate,EAnalysisMessageSeverity,FStringView)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FMessageDelegate,EAnalysisMessageSeverity,FStringView). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-972260"></a>

## UE::Trace::DECLARE_DELEGATE

Source/Developer/TraceAnalysis/Public/Trace/Analysis.h, строка 26 · prototype

```
UE::Trace::DECLARE_DELEGATE(FOnCompletedDelegate)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCompletedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-972261"></a>

## UE::Trace::FAnalysisProcessor::IsActive

Source/Developer/TraceAnalysis/Public/Trace/Analysis.h, строка 38 · prototype

```
UE_API bool UE::Trace::FAnalysisProcessor::IsActive() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971841)

Комментарий исходника

```
Checks if this object instance is valid and currently processing
```

<a id="sym-972262"></a>

## UE::Trace::FAnalysisProcessor::Stop

Source/Developer/TraceAnalysis/Public/Trace/Analysis.h, строка 41 · prototype

```
UE_API void UE::Trace::FAnalysisProcessor::Stop()
```

[Разбор связанной реализации](symbols-0972.md#sym-971842)

Комментарий исходника

```
End processing a trace stream.
```

<a id="sym-972263"></a>

## UE::Trace::FAnalysisProcessor::Wait

Source/Developer/TraceAnalysis/Public/Trace/Analysis.h, строка 44 · prototype

```
UE_API void UE::Trace::FAnalysisProcessor::Wait()
```

[Разбор связанной реализации](symbols-0972.md#sym-971843)

Комментарий исходника

```
Wait for the entire stream to have been processed and analysed.
```

<a id="sym-972264"></a>

## UE::Trace::FAnalysisProcessor::Pause

Source/Developer/TraceAnalysis/Public/Trace/Analysis.h, строка 48 · prototype

```
UE_API void UE::Trace::FAnalysisProcessor::Pause(bool bState)
```

[Разбор связанной реализации](symbols-0972.md#sym-971844)

Комментарий исходника

```
Pause or resume the processing.
@param bState Pause if true, resume if false.
```

<a id="sym-972265"></a>

## UE::Trace::FAnalysisProcessor::~FAnalysisProcessor

Source/Developer/TraceAnalysis/Public/Trace/Analysis.h, строка 51 · prototype

```
UE_API UE::Trace::FAnalysisProcessor::~FAnalysisProcessor()
```

[Разбор связанной реализации](symbols-0972.md#sym-971847)

<a id="sym-972266"></a>

## UE::Trace::FAnalysisProcessor::FAnalysisProcessor

Source/Developer/TraceAnalysis/Public/Trace/Analysis.h, строка 52 · prototype

```
UE::Trace::FAnalysisProcessor::FAnalysisProcessor()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-972267"></a>

## UE::Trace::FAnalysisProcessor::FAnalysisProcessor

Source/Developer/TraceAnalysis/Public/Trace/Analysis.h, строка 53 · prototype

```
UE_API UE::Trace::FAnalysisProcessor::FAnalysisProcessor(FAnalysisProcessor && Rhs)
```

[Разбор связанной реализации](symbols-0972.md#sym-971845)

<a id="sym-972268"></a>

## UE::Trace::FAnalysisProcessor::operator =

Source/Developer/TraceAnalysis/Public/Trace/Analysis.h, строка 54 · prototype

```
UE_API FAnalysisProcessor & UE::Trace::FAnalysisProcessor::operator =(FAnalysisProcessor &&)
```

[Разбор связанной реализации](symbols-0972.md#sym-971846)

<a id="sym-972269"></a>

## UE::Trace::FAnalysisProcessor::FAnalysisProcessor

Source/Developer/TraceAnalysis/Public/Trace/Analysis.h, строка 58 · prototype

```
UE::Trace::FAnalysisProcessor::FAnalysisProcessor(FAnalysisProcessor &)
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-972270"></a>

## UE::Trace::FAnalysisProcessor::operator =

Source/Developer/TraceAnalysis/Public/Trace/Analysis.h, строка 59 · prototype

```
FAnalysisProcessor & UE::Trace::FAnalysisProcessor::operator =(const FAnalysisProcessor &)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-972271"></a>

## UE::Trace::FAnalysisContext::AddAnalyzer

Source/Developer/TraceAnalysis/Public/Trace/Analysis.h, строка 75 · prototype

```
UE_API void UE::Trace::FAnalysisContext::AddAnalyzer(IAnalyzer & Analyzer)
```

[Разбор связанной реализации](symbols-0972.md#sym-971454)

Комментарий исходника

```
Adds an analyzer instance that will subscribe to and receive event data
from the trace stream.
```

<a id="sym-972272"></a>

## UE::Trace::FAnalysisContext::SetMessageDelegate

Source/Developer/TraceAnalysis/Public/Trace/Analysis.h, строка 78 · prototype

```
UE_API void UE::Trace::FAnalysisContext::SetMessageDelegate(FMessageDelegate Delegate)
```

[Разбор связанной реализации](symbols-0972.md#sym-971455)

Комментарий исходника

```
Adds a callback to recieve important messages.
```

<a id="sym-972273"></a>

## UE::Trace::FAnalysisContext::SetOnCompletedDelegate

Source/Developer/TraceAnalysis/Public/Trace/Analysis.h, строка 81 · prototype

```
UE_API void UE::Trace::FAnalysisContext::SetOnCompletedDelegate(FOnCompletedDelegate Delegate)
```

[Разбор связанной реализации](symbols-0972.md#sym-971456)

Комментарий исходника

```
Adds a callback that is invoked on the analysis thread when processing completes.
```

<a id="sym-972274"></a>

## UE::Trace::FAnalysisContext::Process

Source/Developer/TraceAnalysis/Public/Trace/Analysis.h, строка 86 · prototype

```
UE_API FAnalysisProcessor UE::Trace::FAnalysisContext::Process(IInDataStream & DataStream)
```

[Разбор связанной реализации](symbols-0972.md#sym-971457)

Комментарий исходника

```
Creates and starts analysis returning an FAnalysisProcessor instance which
represents the analysis and affords some control over it.
@param DataStream Input stream of trace log data to be analysed.
```

<a id="sym-972275"></a>

## UE::Trace::IAnalyzer::FInterfaceBuilder::RouteEvent

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 38 · prototype

```
void UE::Trace::IAnalyzer::FInterfaceBuilder::RouteEvent(uint16 RouteId,const ANSICHAR * Logger,const ANSICHAR * Event,bool bScoped=false)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-972276"></a>

## UE::Trace::IAnalyzer::FInterfaceBuilder::RouteLoggerEvents

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 44 · prototype

```
void UE::Trace::IAnalyzer::FInterfaceBuilder::RouteLoggerEvents(uint16 RouteId,const ANSICHAR * Logger,bool bScoped=false)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-972277"></a>

## UE::Trace::IAnalyzer::FInterfaceBuilder::RouteAllEvents

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 49 · prototype

```
void UE::Trace::IAnalyzer::FInterfaceBuilder::RouteAllEvents(uint16 RouteId,bool bScoped=false)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-972278"></a>

## UE::Trace::IAnalyzer::FEventFieldInfo::GetName

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 62 · prototype

```
UE_API const ANSICHAR * UE::Trace::IAnalyzer::FEventFieldInfo::GetName() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971528)

Комментарий исходника

```
Returns the name of the field.
```

<a id="sym-972279"></a>

## UE::Trace::IAnalyzer::FEventFieldInfo::GetType

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 65 · prototype

```
UE_API EType UE::Trace::IAnalyzer::FEventFieldInfo::GetType() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971529)

Комментарий исходника

```
What type of field is this?
```

<a id="sym-972280"></a>

## UE::Trace::IAnalyzer::FEventFieldInfo::IsArray

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 68 · prototype

```
UE_API bool UE::Trace::IAnalyzer::FEventFieldInfo::IsArray() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971531)

Комментарий исходника

```
Is this field an array-type field?
```

<a id="sym-972281"></a>

## UE::Trace::IAnalyzer::FEventFieldInfo::IsSigned

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 71 · prototype

```
UE_API bool UE::Trace::IAnalyzer::FEventFieldInfo::IsSigned() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971532)

Комментарий исходника

```
Is this field signed (only relevant for integer types)
```

<a id="sym-972282"></a>

## UE::Trace::IAnalyzer::FEventFieldInfo::GetOffset

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 75 · prototype

```
UE_API uint32 UE::Trace::IAnalyzer::FEventFieldInfo::GetOffset() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971533)

Комментарий исходника

```
Offset from the start of the event to this field's data.
```

<a id="sym-972283"></a>

## UE::Trace::IAnalyzer::FEventFieldInfo::GetSize

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 79 · prototype

```
UE_API uint8 UE::Trace::IAnalyzer::FEventFieldInfo::GetSize() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971534)

Комментарий исходника

```
Gets the size in bytes for this field.
```

<a id="sym-972284"></a>

## UE::Trace::IAnalyzer::FEventFieldInfo::GetTypeSize

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 82 · prototype

```
UE_API uint8 UE::Trace::IAnalyzer::FEventFieldInfo::GetTypeSize() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971530)

Комментарий исходника

```
Gets the size in bytes for the type of this field.
```

<a id="sym-972285"></a>

## UE::Trace::IAnalyzer::FEventFieldInfo::GetRefUid

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 85 · prototype

```
UE_API uint32 UE::Trace::IAnalyzer::FEventFieldInfo::GetRefUid() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971535)

Комментарий исходника

```
Gets the Reference Uid for this field.
```

<a id="sym-972286"></a>

## UE::Trace::IAnalyzer::FEventFieldHandle::IsValid

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 90 · function

```
bool UE::Trace::IAnalyzer::FEventFieldHandle::IsValid() const
```

Результат определяет оператор >= для левого операнда Detail и правого операнда 0.

AST · строки 90–90

```
90 Возвращает Detail >= 0
```

<a id="sym-972287"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::GetId

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 107 · prototype

```
UE_API uint32 UE::Trace::IAnalyzer::FEventTypeInfo::GetId() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971518)

Комментарий исходника

```
Each event is assigned a unique ID when logged. Note that this is not
guaranteed to be the same for the same event from one trace to the next.
```

<a id="sym-972288"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::GetFlags

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 110 · prototype

```
UE_API EEventFlags UE::Trace::IAnalyzer::FEventTypeInfo::GetFlags() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971519)

Комментарий исходника

```
Returns the event's flags.
```

<a id="sym-972289"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::IsImportant

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 111 · function

```
bool UE::Trace::IAnalyzer::FEventTypeInfo::IsImportant() const
```

AST · строки 111–111

```
111 Возвращает ((uint8)GetFlags() & (uint8)EEventFlags::Important) != 0
```

<a id="sym-972290"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::IsSync

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 112 · function

```
bool UE::Trace::IAnalyzer::FEventTypeInfo::IsSync() const
```

AST · строки 112–112

```
112 Возвращает ((uint8)GetFlags() & (uint8)EEventFlags::NoSync) == 0
```

<a id="sym-972291"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::IsNoSync

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 113 · function

```
bool UE::Trace::IAnalyzer::FEventTypeInfo::IsNoSync() const
```

AST · строки 113–113

```
113 Возвращает ((uint8)GetFlags() & (uint8)EEventFlags::NoSync) != 0
```

<a id="sym-972292"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::IsDefinition

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 114 · function

```
bool UE::Trace::IAnalyzer::FEventTypeInfo::IsDefinition() const
```

AST · строки 114–114

```
114 Возвращает ((uint8)GetFlags() & (uint8)EEventFlags::Definition) != 0
```

<a id="sym-972293"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::MaybeHasAux

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 115 · function

```
bool UE::Trace::IAnalyzer::FEventTypeInfo::MaybeHasAux() const
```

AST · строки 115–115

```
115 Возвращает ((uint8)GetFlags() & (uint8)EEventFlags::MaybeHasAux) != 0
```

<a id="sym-972294"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::GetName

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 118 · prototype

```
UE_API const ANSICHAR * UE::Trace::IAnalyzer::FEventTypeInfo::GetName() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971520)

Комментарий исходника

```
The name of the event.
```

<a id="sym-972295"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::GetLoggerName

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 121 · prototype

```
UE_API const ANSICHAR * UE::Trace::IAnalyzer::FEventTypeInfo::GetLoggerName() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971521)

Комментарий исходника

```
Returns the logger name the event is associated with.
```

<a id="sym-972296"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::GetSize

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 124 · prototype

```
UE_API uint32 UE::Trace::IAnalyzer::FEventTypeInfo::GetSize() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971522)

Комментарий исходника

```
Returns the base size of the event.
```

<a id="sym-972297"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::GetFieldCount

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 127 · prototype

```
UE_API uint32 UE::Trace::IAnalyzer::FEventTypeInfo::GetFieldCount() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971523)

Комментарий исходника

```
The number of member fields this event has.
```

<a id="sym-972298"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::GetFieldInfo

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 130 · prototype

```
UE_API const FEventFieldInfo * UE::Trace::IAnalyzer::FEventTypeInfo::GetFieldInfo(uint32 Index) const
```

Комментарий исходника

```
By-index access to fields' type information.
```

<a id="sym-972299"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::GetFieldIndex

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 133 · prototype

```
UE_API int32 UE::Trace::IAnalyzer::FEventTypeInfo::GetFieldIndex(const ANSICHAR * FieldName) const
```

[Разбор связанной реализации](symbols-0972.md#sym-971525)

Комментарий исходника

```
Returns the field index or -1 (if the event does not contains a field with the specified name).
```

<a id="sym-972300"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::GetFieldHandle

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 140 · prototype

```
FEventFieldHandle UE::Trace::IAnalyzer::FEventTypeInfo::GetFieldHandle(const ANSICHAR * FieldName) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972354)

Комментарий исходника

```
Returns a handle that can used to access events' fields. There is
loose validation via ValueType, but one should still exercise caution
when reading fields with handles.
@param ValueType The intended type that the field will be interpreted as
```

<a id="sym-972301"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::GetFieldHandleUnchecked

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 146 · prototype

```
UE_API FEventFieldHandle UE::Trace::IAnalyzer::FEventTypeInfo::GetFieldHandleUnchecked(uint32 Index) const
```

[Разбор связанной реализации](symbols-0972.md#sym-971526)

Комментарий исходника

```
Returns a handle without specifying type. This should only be used in circumstances
where the field is treated untyped data.
@param Index Index of field.
```

<a id="sym-972302"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::GetFieldHandleImpl

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 149 · prototype

```
UE_API FEventFieldHandle UE::Trace::IAnalyzer::FEventTypeInfo::GetFieldHandleImpl(const ANSICHAR *,int16 &) const
```

[Разбор связанной реализации](symbols-0972.md#sym-971527)

<a id="sym-972303"></a>

## UE::Trace::IAnalyzer::FArrayReader::Num

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 155 · prototype

```
UE_API uint32 UE::Trace::IAnalyzer::FArrayReader::Num() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971536)

Комментарий исходника

```
Returns the number of elements in the array.
```

<a id="sym-972304"></a>

## UE::Trace::IAnalyzer::FArrayReader::GetRawData

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 159 · prototype

```
UE_API const uint8 * UE::Trace::IAnalyzer::FArrayReader::GetRawData() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971537)

Комментарий исходника

```
Returns the pointer to the raw data array.
```

<a id="sym-972305"></a>

## UE::Trace::IAnalyzer::FArrayReader::GetRawDataSize

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 162 · prototype

```
UE_API uint32 UE::Trace::IAnalyzer::FArrayReader::GetRawDataSize() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971538)

Комментарий исходника

```
Returns the size in bytes of the raw data array.
```

<a id="sym-972306"></a>

## UE::Trace::IAnalyzer::FArrayReader::GetSizeAndType

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 165 · prototype

```
UE_API int8 UE::Trace::IAnalyzer::FArrayReader::GetSizeAndType() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971539)

Комментарий исходника

```
Returns the size and type of an array element.
```

<a id="sym-972307"></a>

## UE::Trace::IAnalyzer::FArrayReader::GetImpl

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 169 · prototype

```
UE_API const void * UE::Trace::IAnalyzer::FArrayReader::GetImpl(uint32 Index,int8 & SizeAndType) const
```

[Разбор связанной реализации](symbols-0972.md#sym-971540)

<a id="sym-972308"></a>

## UE::Trace::IAnalyzer::TArrayReader::operator [] 

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 178 · prototype

```
ValueType UE::Trace::IAnalyzer::TArrayReader::operator [] (uint32 Index) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972360)

Комментарий исходника

```
Returns a element from the array an the given index or zero if Index
is out of bounds.
```

<a id="sym-972309"></a>

## UE::Trace::IAnalyzer::TArrayReader::GetData

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 181 · prototype

```
const ValueType * UE::Trace::IAnalyzer::TArrayReader::GetData() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972361)

Комментарий исходника

```
Get a pointer to the contiguous array data
```

<a id="sym-972310"></a>

## UE::Trace::IAnalyzer::FEventData::GetTypeInfo

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 196 · prototype

```
UE_API const FEventTypeInfo & UE::Trace::IAnalyzer::FEventData::GetTypeInfo() const
```

Комментарий исходника

```
Returns an object describing the underlying event's type.
```

<a id="sym-972311"></a>

## UE::Trace::IAnalyzer::FEventData::GetValue

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 203 · prototype

```
ValueType UE::Trace::IAnalyzer::FEventData::GetValue(const ANSICHAR * FieldName,ValueType Default=ValueType (0)) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972356)

Комментарий исходника

```
Queries the value of a field of the event. It is not necessary to match
ValueType to the type in the event.
@param FieldName The name of the event's field to get the value for.
@param Default Return this value if the given field was not found.
@return Value of the field (coerced to ValueType) if found, otherwise 0.
```

<a id="sym-972312"></a>

## UE::Trace::IAnalyzer::FEventData::GetValue

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 204 · prototype

```
ValueType UE::Trace::IAnalyzer::FEventData::GetValue(FEventFieldHandle FieldHandle) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972357)

Комментарий исходника

```
Queries the value of a field of the event. It is not necessary to match
ValueType to the type in the event.
@param FieldName The name of the event's field to get the value for.
@param Default Return this value if the given field was not found.
@return Value of the field (coerced to ValueType) if found, otherwise 0.
```

<a id="sym-972313"></a>

## UE::Trace::IAnalyzer::FEventData::GetArray

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 210 · prototype

```
const TArrayReader<ValueType> & UE::Trace::IAnalyzer::FEventData::GetArray(const ANSICHAR * FieldName) const
```

Комментарий исходника

```
Returns an object for reading data from an array-type field. A valid
array reader object will always be return even if no field matching the
given name was found.
@param FieldName The name of the event's field to get the value for.
```

<a id="sym-972314"></a>

## UE::Trace::IAnalyzer::FEventData::GetArrayView

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 216 · prototype

```
TArrayView<const ValueType> UE::Trace::IAnalyzer::FEventData::GetArrayView(const ANSICHAR * FieldName) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972359)

Комментарий исходника

```
Returns an array view for reading data from an array-type field. A valid
array view will always be returned even if no field matching the
given name was found.
@param FieldName The name of the event's field to get the value for.
```

<a id="sym-972315"></a>

## UE::Trace::IAnalyzer::FEventData::GetString

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 223 · prototype

```
UE_API bool UE::Trace::IAnalyzer::FEventData::GetString(const ANSICHAR * FieldName,FAnsiStringView & Out) const
```

[Разбор связанной реализации](symbols-0972.md#sym-971546)

Комментарий исходника

```
Return the value of a string-type field. The view-type prototypes
must match the underlying string type while the FString-variant is
agnostic of the field's encoding.
@param Out Destination object for the field's value.
@return True if the field was found.
```

<a id="sym-972316"></a>

## UE::Trace::IAnalyzer::FEventData::GetString

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 224 · prototype

```
UE_API bool UE::Trace::IAnalyzer::FEventData::GetString(const ANSICHAR * FieldName,FWideStringView & Out) const
```

[Разбор связанной реализации](symbols-0972.md#sym-971547)

<a id="sym-972317"></a>

## UE::Trace::IAnalyzer::FEventData::GetString

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 225 · prototype

```
UE_API bool UE::Trace::IAnalyzer::FEventData::GetString(const ANSICHAR * FieldName,FString & Out) const
```

[Разбор связанной реализации](symbols-0972.md#sym-971548)

<a id="sym-972318"></a>

## UE::Trace::IAnalyzer::FEventData::GetReferenceValue

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 232 · prototype

```
TEventRef<DefinitionType> UE::Trace::IAnalyzer::FEventData::GetReferenceValue(const ANSICHAR * FieldName) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972363)

Комментарий исходника

```
Returns a value of a reference field.
@param FieldName Name of field
@return Reference value
```

<a id="sym-972319"></a>

## UE::Trace::IAnalyzer::FEventData::GetReferenceValue

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 235 · prototype

```
TEventRef<DefinitionType> UE::Trace::IAnalyzer::FEventData::GetReferenceValue(uint32 FieldIndex) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972364)

<a id="sym-972320"></a>

## UE::Trace::IAnalyzer::FEventData::GetDefinitionId

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 240 · prototype

```
TEventRef<DefinitionType> UE::Trace::IAnalyzer::FEventData::GetDefinitionId() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972362)

Комментарий исходника

```
If this is a spec event, gets the unique Id for this spec.
@return A valid spec id if the event is valid, otherwise an empty id.
```

<a id="sym-972321"></a>

## UE::Trace::IAnalyzer::FEventData::GetSize

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 243 · prototype

```
UE_API uint32 UE::Trace::IAnalyzer::FEventData::GetSize() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971549)

Комментарий исходника

```
The size of the event in uncompressed bytes excluding the header
```

<a id="sym-972322"></a>

## UE::Trace::IAnalyzer::FEventData::SerializeToCbor

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 247 · prototype

```
UE_API void UE::Trace::IAnalyzer::FEventData::SerializeToCbor(TArray<uint8> & Out) const
```

[Разбор связанной реализации](symbols-0972.md#sym-971550)

Комментарий исходника

```
Serializes the event to Cbor object.
@param Recipient of the Cbor serialization. Data is appended to Out.
```

<a id="sym-972323"></a>

## UE::Trace::IAnalyzer::FEventData::GetValueRaw

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 254 · prototype

```
UE_API const void * UE::Trace::IAnalyzer::FEventData::GetValueRaw(FEventFieldHandle Handle) const
```

[Разбор связанной реализации](symbols-0972.md#sym-971551)

Комментарий исходника

```
Returns the raw pointer to a field value
@param Handle Handle to field
@return Untyped pointer to field value
```

<a id="sym-972324"></a>

## UE::Trace::IAnalyzer::FEventData::GetAttachment

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 259 · prototype

```
UE_API const uint8 * UE::Trace::IAnalyzer::FEventData::GetAttachment() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971552)

Комментарий исходника

```
Returns the event's attachment. Not that this will always return an
address but if the event has no attachment then reading from that
address if undefined.
```

<a id="sym-972325"></a>

## UE::Trace::IAnalyzer::FEventData::GetAttachmentSize

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 262 · prototype

```
UE_API uint32 UE::Trace::IAnalyzer::FEventData::GetAttachmentSize() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971553)

Комментарий исходника

```
Returns the size of the events attachment, or 0 if none.
```

<a id="sym-972326"></a>

## UE::Trace::IAnalyzer::FEventData::GetRawPointer

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 266 · prototype

```
UE_API const uint8 * UE::Trace::IAnalyzer::FEventData::GetRawPointer() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971554)

Комментарий исходника

```
Provides a pointer to the raw event data.
```

<a id="sym-972327"></a>

## UE::Trace::IAnalyzer::FEventData::GetRawSize

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 269 · prototype

```
UE_API uint32 UE::Trace::IAnalyzer::FEventData::GetRawSize() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971555)

Комментарий исходника

```
Returns the size of the raw event data (including attachment).
```

<a id="sym-972328"></a>

## UE::Trace::IAnalyzer::FEventData::GetAuxSize

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 272 · prototype

```
UE_API uint32 UE::Trace::IAnalyzer::FEventData::GetAuxSize() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971556)

Комментарий исходника

```
Returns the total uncompressed size of the aux data (including size of aux headers and terminator), in bytes.
```

<a id="sym-972329"></a>

## UE::Trace::IAnalyzer::FEventData::GetTotalSize

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 275 · prototype

```
UE_API uint32 UE::Trace::IAnalyzer::FEventData::GetTotalSize(IAnalyzer::EStyle Style,const IAnalyzer::FOnEventContext & Context,uint32 ProtocolVersion=7) const
```

[Разбор связанной реализации](symbols-0972.md#sym-971557)

Комментарий исходника

```
Returns the total uncompressed size of the event, in bytes (including headers and aux data).
```

<a id="sym-972330"></a>

## UE::Trace::IAnalyzer::FEventData::IsDefinitionImpl

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 279 · prototype

```
UE_API bool UE::Trace::IAnalyzer::FEventData::IsDefinitionImpl(uint32 & OutTypeId) const
```

[Разбор связанной реализации](symbols-0972.md#sym-971558)

<a id="sym-972331"></a>

## UE::Trace::IAnalyzer::FEventData::GetReferenceValueImpl

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 280 · prototype

```
UE_API const void * UE::Trace::IAnalyzer::FEventData::GetReferenceValueImpl(const char * FieldName,uint16 & OutSizeType,uint32 & OutTypeUid) const
```

[Разбор связанной реализации](symbols-0972.md#sym-971559)

<a id="sym-972332"></a>

## UE::Trace::IAnalyzer::FEventData::GetReferenceValueImpl

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 281 · prototype

```
UE_API const void * UE::Trace::IAnalyzer::FEventData::GetReferenceValueImpl(uint32 FieldIndex,uint32 & OutTypeUid) const
```

[Разбор связанной реализации](symbols-0972.md#sym-971560)

<a id="sym-972333"></a>

## UE::Trace::IAnalyzer::FEventData::GetValueImpl

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 282 · prototype

```
UE_API const void * UE::Trace::IAnalyzer::FEventData::GetValueImpl(const ANSICHAR * FieldName,int8 & SizeAndType) const
```

[Разбор связанной реализации](symbols-0972.md#sym-971545)

<a id="sym-972334"></a>

## UE::Trace::IAnalyzer::FEventData::GetArrayImpl

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 283 · prototype

```
UE_API const FArrayReader * UE::Trace::IAnalyzer::FEventData::GetArrayImpl(const ANSICHAR * FieldName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-972335"></a>

## UE::Trace::IAnalyzer::FThreadInfo::GetId

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 289 · prototype

```
UE_API uint32 UE::Trace::IAnalyzer::FThreadInfo::GetId() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971484)

Комментарий исходника

```
Returns the trace-specific id for the thread
```

<a id="sym-972336"></a>

## UE::Trace::IAnalyzer::FThreadInfo::GetSystemId

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 294 · prototype

```
UE_API uint32 UE::Trace::IAnalyzer::FThreadInfo::GetSystemId() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971485)

Комментарий исходника

```
Returns the system id for the thread. Because this may not be known by
trace and because IDs can be reused by the system, relying on the value
of this is discouraged.
```

<a id="sym-972337"></a>

## UE::Trace::IAnalyzer::FThreadInfo::GetSortHint

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 297 · prototype

```
UE_API int32 UE::Trace::IAnalyzer::FThreadInfo::GetSortHint() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971486)

Комментарий исходника

```
Returns a hint for use when sorting threads.
```

<a id="sym-972338"></a>

## UE::Trace::IAnalyzer::FThreadInfo::GetName

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 300 · prototype

```
UE_API const ANSICHAR * UE::Trace::IAnalyzer::FThreadInfo::GetName() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971487)

Комментарий исходника

```
Returns the thread's name or an empty string
```

<a id="sym-972339"></a>

## UE::Trace::IAnalyzer::FThreadInfo::GetGroupName

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 303 · prototype

```
UE_API const ANSICHAR * UE::Trace::IAnalyzer::FThreadInfo::GetGroupName() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971488)

Комментарий исходника

```
Returns the name of the group a thread has been assigned ti, or an empty string
```

<a id="sym-972340"></a>

## UE::Trace::IAnalyzer::FEventTime::GetTimestamp

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 309 · prototype

```
UE_API uint64 UE::Trace::IAnalyzer::FEventTime::GetTimestamp() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971489)

Комментарий исходника

```
Returns the integer timestamp for the event or zero if there no associated timestamp.
```

<a id="sym-972341"></a>

## UE::Trace::IAnalyzer::FEventTime::AsSeconds

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 312 · prototype

```
UE_API double UE::Trace::IAnalyzer::FEventTime::AsSeconds() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971490)

Комментарий исходника

```
Time of the event in seconds (from the start of the trace). Zero if there is no time for the event.
```

<a id="sym-972342"></a>

## UE::Trace::IAnalyzer::FEventTime::AsCycle64

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 315 · prototype

```
UE_API uint64 UE::Trace::IAnalyzer::FEventTime::AsCycle64() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971491)

Комментарий исходника

```
Returns a timestamp for the event compatible with FPlatformTime::Cycle64(), or zero if the event has no timestamp.
```

<a id="sym-972343"></a>

## UE::Trace::IAnalyzer::FEventTime::AsSeconds

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 318 · prototype

```
UE_API double UE::Trace::IAnalyzer::FEventTime::AsSeconds(uint64 Cycles64) const
```

[Разбор связанной реализации](symbols-0972.md#sym-971492)

Комментарий исходника

```
Returns a FPlatformTime::Cycle64() value as seconds relative to the start of the trace.
```

<a id="sym-972344"></a>

## UE::Trace::IAnalyzer::FEventTime::AsSecondsAbsolute

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 321 · prototype

```
UE_API double UE::Trace::IAnalyzer::FEventTime::AsSecondsAbsolute(int64 DurationCycles64) const
```

[Разбор связанной реализации](symbols-0972.md#sym-971493)

Комментарий исходника

```
As AsSeconds(Cycles64) but absolute.
```

<a id="sym-972345"></a>

## UE::Trace::IAnalyzer::FEventTime::GetBaseDateTimestamp

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 324 · prototype

```
UE_API double UE::Trace::IAnalyzer::FEventTime::GetBaseDateTimestamp() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971494)

Комментарий исходника

```
Returns the double timestamp in unix for when the trace started.
```

<a id="sym-972346"></a>

## UE::Trace::IAnalyzer::~IAnalyzer

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 334 · prototype

```
UE::Trace::IAnalyzer::~IAnalyzer()
```

Явное объявление · строки 334–334

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-972347"></a>

## UE::Trace::IAnalyzer::OnAnalysisBegin

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 339 · function

```
void UE::Trace::IAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 339–341

```
340 Пустое тело функции.
```

<a id="sym-972348"></a>

## UE::Trace::IAnalyzer::OnAnalysisEnd

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 345 · function

```
void UE::Trace::IAnalyzer::OnAnalysisEnd()
```

AST · строки 345–347

```
346 Пустое тело функции.
```

<a id="sym-972349"></a>

## UE::Trace::IAnalyzer::OnThreadInfo

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 353 · function

```
void UE::Trace::IAnalyzer::OnThreadInfo(const FThreadInfo & ThreadInfo)
```

AST · строки 353–355

```
354 Пустое тело функции.
```

<a id="sym-972350"></a>

## UE::Trace::IAnalyzer::OnNewEvent

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 362 · function

```
bool UE::Trace::IAnalyzer::OnNewEvent(uint16 RouteId,const FEventTypeInfo & TypeInfo)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 362–365

```
364 Возвращает true
```

<a id="sym-972351"></a>

## UE::Trace::IAnalyzer::OnEvent

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 373 · function

```
bool UE::Trace::IAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 373–376

```
375 Возвращает true
```

<a id="sym-972352"></a>

## UE::Trace::IAnalyzer::OnVersion

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 382 · function

```
void UE::Trace::IAnalyzer::OnVersion(uint32 TransportVersion,uint32 ProtocolVersion)
```

AST · строки 382–384

```
383 Пустое тело функции.
```

<a id="sym-972353"></a>

## UE::Trace::IAnalyzer::CoerceValue

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 387 · prototype

```
ValueType UE::Trace::IAnalyzer::CoerceValue(const void * Addr,int8 SizeAndType)
```

[Разбор связанной реализации](symbols-0973.md#sym-972355)

<a id="sym-972354"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::GetFieldHandle

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 392 · function

```
IAnalyzer::FEventFieldHandle UE::Trace::IAnalyzer::FEventTypeInfo::GetFieldHandle(const ANSICHAR * FieldName) const
```

Границы Ctags · строки 392–405

```
394 Объявляет — int16 SizeAndType;
395 Объявляет — FEventFieldHandle Handle = GetFieldHandleImpl(FieldName, SizeAndType);
396 Если (std::is_floating_point<ValueType>::value)
398   Вызывает checkf((SizeAndType < 0), TEXT("Field is not a float-type field"))
400 Иначе
402   Вызывает checkf(SizeAndType >= sizeof(ValueType), TEXT("Field is to small to read as hinted type ValueType"))
404 Возвращает Handle
```

<a id="sym-972355"></a>

## UE::Trace::IAnalyzer::CoerceValue

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 409 · function

```
ValueType UE::Trace::IAnalyzer::CoerceValue(const void * Addr,int8 SizeAndType)
```

AST · строки 409–425

```
411 Операция — using integral8 = std::conditional_t<std::is_signed_v<ValueType>, int8, uint8>;
412 Операция — using integral16 = std::conditional_t<std::is_signed_v<ValueType>, int16, uint16>;
413 Операция — using integral32 = std::conditional_t<std::is_signed_v<ValueType>, int32, uint32>;
414 Операция — using integral64 = std::conditional_t<std::is_signed_v<ValueType>, int64, uint64>;
415 Выбор ветви — switch (SizeAndType)
417   Ветка -4
417     Возвращает ValueType(*(const float*)(Addr))
418   Ветка -8
418     Возвращает ValueType(*(const double*)(Addr))
419   Ветка 1
419     Возвращает ValueType(*(const integral8*)(Addr))
420   Ветка 2
420     Возвращает ValueType(*(const integral16*)(Addr))
421   Ветка 4
421     Возвращает ValueType(*(const integral32*)(Addr))
422   Ветка 8
422     Возвращает ValueType(*(const integral64*)(Addr))
423   Ветка default
423     Возвращает ValueType(0)
```

<a id="sym-972356"></a>

## UE::Trace::IAnalyzer::FEventData::GetValue

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 429 · function

```
ValueType UE::Trace::IAnalyzer::FEventData::GetValue(const ANSICHAR * FieldName,ValueType Default) const
```

Границы Ctags · строки 429–437

```
431 Объявляет — int8 FieldSizeAndType;
432 Если (const void* Addr = GetValueImpl(FieldName, FieldSizeAndType))
434   Возвращает CoerceValue<ValueType>(Addr, FieldSizeAndType)
436 Возвращает Default
```

<a id="sym-972357"></a>

## UE::Trace::IAnalyzer::FEventData::GetValue

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 441 · function

```
ValueType UE::Trace::IAnalyzer::FEventData::GetValue(FEventFieldHandle FieldHandle) const
```

Границы Ctags · строки 441–445

```
443 Объявляет — const uint8* EventDataPtr = *(const uint8**)this;
444 Возвращает *(ValueType*)(EventDataPtr + FieldHandle.Detail)
```

<a id="sym-972358"></a>

## UE::Trace::IAnalyzer::FEventData::GetArray

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 449 · function

```
const IAnalyzer::TArrayReader<ValueType> & UE::Trace::IAnalyzer::FEventData::GetArray(const ANSICHAR * FieldName) const
```

Границы Ctags · строки 449–453

```
451 Объявляет — const FArrayReader* Base = GetArrayImpl(FieldName);
452 Возвращает *(TArrayReader<ValueType>*)(Base)
```

<a id="sym-972359"></a>

## UE::Trace::IAnalyzer::FEventData::GetArrayView

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 457 · function

```
TArrayView<const ValueType> UE::Trace::IAnalyzer::FEventData::GetArrayView(const ANSICHAR * FieldName) const
```

Границы Ctags · строки 457–461

```
459 Объявляет — const TArrayReader<ValueType>& ArrayReader = GetArray<ValueType>(FieldName);
460 Возвращает TArrayView<const ValueType>(ArrayReader.GetData(), ArrayReader.Num())
```

<a id="sym-972360"></a>

## UE::Trace::IAnalyzer::TArrayReader::operator [] 

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 465 · function

```
ValueType UE::Trace::IAnalyzer::TArrayReader::operator [] (uint32 Index) const
```

Границы Ctags · строки 465–473

```
467 Объявляет — int8 ElementSizeAndType;
468 Если (const void* Addr = GetImpl(Index, ElementSizeAndType))
470   Возвращает CoerceValue<ValueType>(Addr, ElementSizeAndType)
472 Возвращает ValueType(0)
```

<a id="sym-972361"></a>

## UE::Trace::IAnalyzer::TArrayReader::GetData

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 477 · function

```
const ValueType * UE::Trace::IAnalyzer::TArrayReader::GetData() const
```

Границы Ctags · строки 477–488

```
479 Объявляет — int8 ElementSizeAndType;
480 Объявляет — const void* Addr = GetImpl(0, ElementSizeAndType);
482 Если (Addr == nullptr || sizeof(ValueType) != abs(ElementSizeAndType))
484   Возвращает nullptr
487 Возвращает (const ValueType*)Addr
```

<a id="sym-972362"></a>

## UE::Trace::IAnalyzer::FEventData::GetDefinitionId

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 492 · function

```
TEventRef<DefinitionType> UE::Trace::IAnalyzer::FEventData::GetDefinitionId() const
```

Границы Ctags · строки 492–501

```
494 Объявляет — uint32 TypeUid;
495 Если (IsDefinitionImpl(TypeUid))
498   Возвращает MakeEventRef(GetValue<DefinitionType>("DefinitionId", 0), TypeUid)
500 Возвращает MakeEventRef<DefinitionType>(0,0)
```

<a id="sym-972363"></a>

## UE::Trace::IAnalyzer::FEventData::GetReferenceValue

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 505 · function

```
TEventRef<DefinitionType> UE::Trace::IAnalyzer::FEventData::GetReferenceValue(const ANSICHAR * FieldName) const
```

Границы Ctags · строки 505–515

```
507 Объявляет — uint32 TypeUid;
508 Объявляет — uint16 SizeAndType;
509 Объявляет — const void* Value = GetReferenceValueImpl(FieldName, SizeAndType, TypeUid);
510 Если (Value)
512   Возвращает MakeEventRef<DefinitionType>(CoerceValue<DefinitionType>(Value, static_cast<int8>(SizeAndType)), TypeUid)
514 Возвращает MakeEventRef<DefinitionType>(0,0)
```

<a id="sym-972364"></a>

## UE::Trace::IAnalyzer::FEventData::GetReferenceValue

Source/Developer/TraceAnalysis/Public/Trace/Analyzer.h, строка 519 · function

```
TEventRef<DefinitionType> UE::Trace::IAnalyzer::FEventData::GetReferenceValue(uint32 FieldIndex) const
```

Границы Ctags · строки 519–524

```
521 Объявляет — uint32 RefTypeUid;
522 Объявляет — DefinitionType* Id = (DefinitionType*) GetReferenceValueImpl(FieldIndex, RefTypeUid);
523 Возвращает MakeEventRef<DefinitionType>(*Id, RefTypeUid)
```

<a id="sym-972365"></a>

## UE::Trace::FControlClient::~FControlClient

Source/Developer/TraceAnalysis/Public/Trace/ControlClient.h, строка 23 · prototype

```
UE_API UE::Trace::FControlClient::~FControlClient()
```

[Разбор связанной реализации](symbols-0972.md#sym-971965)

Комментарий исходника

```
The destructor will ensure disconnection the FControlClient class
goes out of scope.
```

<a id="sym-972366"></a>

## UE::Trace::FControlClient::Connect

Source/Developer/TraceAnalysis/Public/Trace/ControlClient.h, строка 28 · prototype

```
UE_API bool UE::Trace::FControlClient::Connect(const TCHAR * Host,uint16 Port=1985)
```

[Разбор связанной реализации](symbols-0972.md#sym-971966)

Комментарий исходника

```
Initiates a connection to a runtime instance to control.
@param Host IP address or host name of where the runtime is to be found.
@returns True if a connection was made successfully.
```

<a id="sym-972367"></a>

## UE::Trace::FControlClient::Connect

Source/Developer/TraceAnalysis/Public/Trace/ControlClient.h, строка 33 · prototype

```
UE_API bool UE::Trace::FControlClient::Connect(const FInternetAddr & Address)
```

[Разбор связанной реализации](symbols-0972.md#sym-971967)

Комментарий исходника

```
Initiates a connection to a runtime instance to control.
@param Fully qualified FInternetAddr object of the runtime's location.
@returns True if a connection was made successfully.
```

<a id="sym-972368"></a>

## UE::Trace::FControlClient::Disconnect

Source/Developer/TraceAnalysis/Public/Trace/ControlClient.h, строка 36 · prototype

```
UE_API void UE::Trace::FControlClient::Disconnect()
```

[Разбор связанной реализации](symbols-0972.md#sym-971968)

Комментарий исходника

```
Disconnects the client from the runtime.
```

<a id="sym-972369"></a>

## UE::Trace::FControlClient::IsConnected

Source/Developer/TraceAnalysis/Public/Trace/ControlClient.h, строка 39 · prototype

```
UE_API bool UE::Trace::FControlClient::IsConnected() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971969)

Комментарий исходника

```
Returns true if the client is currently connected to a runtime
```

<a id="sym-972370"></a>

## UE::Trace::FControlClient::SendSendTo

Source/Developer/TraceAnalysis/Public/Trace/ControlClient.h, строка 43 · prototype

```
UE_API void UE::Trace::FControlClient::SendSendTo(const TCHAR * Host)
```

[Разбор связанной реализации](symbols-0972.md#sym-971970)

Комментарий исходника

```
Tells the runtime to attempt to record its trace event log to a socket.
@param Host Host IP address that the runtime should send events to.
```

<a id="sym-972371"></a>

## UE::Trace::FControlClient::SendWriteTo

Source/Developer/TraceAnalysis/Public/Trace/ControlClient.h, строка 47 · prototype

```
UE_API void UE::Trace::FControlClient::SendWriteTo(const TCHAR * Path)
```

[Разбор связанной реализации](symbols-0972.md#sym-971971)

Комментарий исходника

```
Tells the runtime to attempt to record its trace event log to a file.
@param Path File system path that the runtime should write events to.
```

<a id="sym-972372"></a>

## UE::Trace::FControlClient::SendStop

Source/Developer/TraceAnalysis/Public/Trace/ControlClient.h, строка 50 · prototype

```
UE_API void UE::Trace::FControlClient::SendStop()
```

[Разбор связанной реализации](symbols-0972.md#sym-971972)

Комментарий исходника

```
Tells the runtime to stop tracing.
```

<a id="sym-972373"></a>

## UE::Trace::FControlClient::SendToggleChannel

Source/Developer/TraceAnalysis/Public/Trace/ControlClient.h, строка 58 · prototype

```
UE_API void UE::Trace::FControlClient::SendToggleChannel(const TCHAR * Channels,bool bState=true)
```

[Разбор связанной реализации](symbols-0972.md#sym-971973)

Комментарий исходника

```
Toggles one or more channels on and off. A channel or a comma separated list
of channels can be controlled.
@param Channels A single channel name or a comma separated list of channel names.
@param bState True to enable channel(s), false to disable.
```

<a id="sym-972374"></a>

## UE::Trace::FControlClient::Send

Source/Developer/TraceAnalysis/Public/Trace/ControlClient.h, строка 62 · prototype

```
UE_API void UE::Trace::FControlClient::Send(const TCHAR * Command)
```

[Разбор связанной реализации](symbols-0972.md#sym-971974)

Комментарий исходника

```
Sends a raw command to the instance.
@param Command The command to send to the runtime (CRLF terminator not required).
```

<a id="sym-972375"></a>

## UE::Trace::FControlClient::FormatAndSend

Source/Developer/TraceAnalysis/Public/Trace/ControlClient.h, строка 65 · prototype

```
void UE::Trace::FControlClient::FormatAndSend(const TCHAR * Format,...)
```

[Разбор связанной реализации](symbols-0972.md#sym-971975)

<a id="sym-972376"></a>

## UE::Trace::FControlClient::Send

Source/Developer/TraceAnalysis/Public/Trace/ControlClient.h, строка 66 · prototype

```
void UE::Trace::FControlClient::Send(const uint8 * Data,int Length)
```

[Разбор связанной реализации](symbols-0972.md#sym-971976)

<a id="sym-972377"></a>

## UE::Trace::IInDataStream::~IInDataStream

Source/Developer/TraceAnalysis/Public/Trace/DataStream.h, строка 22 · prototype

```
UE::Trace::IInDataStream::~IInDataStream()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-972378"></a>

## UE::Trace::IInDataStream::Read

Source/Developer/TraceAnalysis/Public/Trace/DataStream.h, строка 31 · prototype

```
int32 UE::Trace::IInDataStream::Read(void * Data,uint32 Size)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-972379"></a>

## UE::Trace::IInDataStream::Close

Source/Developer/TraceAnalysis/Public/Trace/DataStream.h, строка 37 · function

```
void UE::Trace::IInDataStream::Close()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-972380"></a>

## UE::Trace::IInDataStream::WaitUntilReady

Source/Developer/TraceAnalysis/Public/Trace/DataStream.h, строка 46 · function

```
bool UE::Trace::IInDataStream::WaitUntilReady()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-972381"></a>

## UE::Trace::FFileDataStream::FFileDataStream

Source/Developer/TraceAnalysis/Public/Trace/DataStream.h, строка 55 · prototype

```
UE_API UE::Trace::FFileDataStream::FFileDataStream()
```

[Разбор связанной реализации](symbols-0972.md#sym-971978)

<a id="sym-972382"></a>

## UE::Trace::FFileDataStream::~FFileDataStream

Source/Developer/TraceAnalysis/Public/Trace/DataStream.h, строка 56 · prototype

```
UE_API UE::Trace::FFileDataStream::~FFileDataStream()
```

[Разбор связанной реализации](symbols-0972.md#sym-971979)

<a id="sym-972383"></a>

## UE::Trace::FFileDataStream::Open

Source/Developer/TraceAnalysis/Public/Trace/DataStream.h, строка 65 · prototype

```
UE_API bool UE::Trace::FFileDataStream::Open(const TCHAR * Path,bool bAllowWrite=false)
```

[Разбор связанной реализации](symbols-0972.md#sym-971980)

Комментарий исходника

```
Open the file.

@param Path - The path to the file
@param bAllowWrite - If true, other processes may write to the file while it is open
@returns true if the file was opened successfully
```

<a id="sym-972384"></a>

## UE::Trace::FFileDataStream::Read

Source/Developer/TraceAnalysis/Public/Trace/DataStream.h, строка 67 · prototype

```
UE_API int32 UE::Trace::FFileDataStream::Read(void * Data,uint32 Size)
```

[Разбор связанной реализации](symbols-0972.md#sym-971981)

<a id="sym-972385"></a>

## UE::Trace::FFileDataStream::Close

Source/Developer/TraceAnalysis/Public/Trace/DataStream.h, строка 68 · prototype

```
UE_API void UE::Trace::FFileDataStream::Close()
```

[Разбор связанной реализации](symbols-0972.md#sym-971982)

<a id="sym-972386"></a>

## UE::Trace::FDirectSocketStream::FDirectSocketStream

Source/Developer/TraceAnalysis/Public/Trace/DataStream.h, строка 83 · prototype

```
UE_API UE::Trace::FDirectSocketStream::FDirectSocketStream()
```

[Разбор связанной реализации](symbols-0972.md#sym-971989)

<a id="sym-972387"></a>

## UE::Trace::FDirectSocketStream::FDirectSocketStream

Source/Developer/TraceAnalysis/Public/Trace/DataStream.h, строка 84 · prototype

```
UE_API UE::Trace::FDirectSocketStream::FDirectSocketStream(TUniquePtr<FArchiveFileWriterGeneric> && InFileWriter)
```

[Разбор связанной реализации](symbols-0972.md#sym-971990)

<a id="sym-972388"></a>

## UE::Trace::FDirectSocketStream::~FDirectSocketStream

Source/Developer/TraceAnalysis/Public/Trace/DataStream.h, строка 85 · prototype

```
UE_API UE::Trace::FDirectSocketStream::~FDirectSocketStream()
```

[Разбор связанной реализации](symbols-0972.md#sym-971991)

<a id="sym-972389"></a>

## UE::Trace::FDirectSocketStream::StartListening

Source/Developer/TraceAnalysis/Public/Trace/DataStream.h, строка 93 · prototype

```
UE_API uint16 UE::Trace::FDirectSocketStream::StartListening(uint16 Port=0)
```

[Разбор связанной реализации](symbols-0972.md#sym-971992)

Комментарий исходника

```
Initiates listening sockets.
Must be called before attempting to read from the stream.
@param Port - The specific port number to connect to or 0 to use any available port
@returns the actual port number used for listening
```

<a id="sym-972390"></a>

## UE::Trace::FDirectSocketStream::BindToExistingConnection

Source/Developer/TraceAnalysis/Public/Trace/DataStream.h, строка 102 · prototype

```
UE_API bool UE::Trace::FDirectSocketStream::BindToExistingConnection(FSocket && ExistingConnectedSocket)
```

[Разбор связанной реализации](symbols-0972.md#sym-971995)

Комментарий исходника

```
Binds this instance to an existing connection that has already been established.
Using this method allows you to service connections off a single listen port, then
create instances of FDirectSocketStream for each connection.
@param ExistingConnectedSocket is the existing socket that will transfer its ownership to this instance, even if the function fails.
@returns true if the binding was successful. Note: Even if it returns false, you will have lost ownership of ExistingConnectedSocket.
```

<a id="sym-972391"></a>

## UE::Trace::FDirectSocketStream::Read

Source/Developer/TraceAnalysis/Public/Trace/DataStream.h, строка 104 · prototype

```
UE_API int32 UE::Trace::FDirectSocketStream::Read(void * Data,uint32 Size)
```

[Разбор связанной реализации](symbols-0972.md#sym-971999)

<a id="sym-972392"></a>

## UE::Trace::FDirectSocketStream::WaitUntilReady

Source/Developer/TraceAnalysis/Public/Trace/DataStream.h, строка 115 · prototype

```
UE_API bool UE::Trace::FDirectSocketStream::WaitUntilReady()
```

[Разбор связанной реализации](symbols-0972.md#sym-971998)

Комментарий исходника

```
IInDataStream interface
```

<a id="sym-972393"></a>

## UE::Trace::FDirectSocketStream::Close

Source/Developer/TraceAnalysis/Public/Trace/DataStream.h, строка 116 · prototype

```
UE_API void UE::Trace::FDirectSocketStream::Close()
```

[Разбор связанной реализации](symbols-0972.md#sym-972000)

<a id="sym-972394"></a>

## UE::Trace::FDirectSocketStream::Run

Source/Developer/TraceAnalysis/Public/Trace/DataStream.h, строка 119 · prototype

```
UE_API uint32 UE::Trace::FDirectSocketStream::Run()
```

[Разбор связанной реализации](symbols-0972.md#sym-971996)

Комментарий исходника

```
FRunnable interface
```

<a id="sym-972395"></a>

## UE::Trace::FDirectSocketStream::Stop

Source/Developer/TraceAnalysis/Public/Trace/DataStream.h, строка 120 · prototype

```
UE_API void UE::Trace::FDirectSocketStream::Stop()
```

[Разбор связанной реализации](symbols-0972.md#sym-971997)

<a id="sym-972396"></a>

## UE::Trace::FDirectSocketStream::Accept

Source/Developer/TraceAnalysis/Public/Trace/DataStream.h, строка 122 · prototype

```
void UE::Trace::FDirectSocketStream::Accept()
```

[Разбор связанной реализации](symbols-0972.md#sym-971994)

<a id="sym-972397"></a>

## UE::Trace::FDirectSocketStream::CreateSocket

Source/Developer/TraceAnalysis/Public/Trace/DataStream.h, строка 123 · prototype

```
bool UE::Trace::FDirectSocketStream::CreateSocket(uint16 Port)
```

[Разбор связанной реализации](symbols-0972.md#sym-971993)

<a id="sym-972398"></a>

## UE::Trace::IOutDataStream::~IOutDataStream

Source/Developer/TraceAnalysis/Public/Trace/OutDataStream.h, строка 19 · prototype

```
UE::Trace::IOutDataStream::~IOutDataStream()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-972399"></a>

## UE::Trace::IOutDataStream::Write

Source/Developer/TraceAnalysis/Public/Trace/OutDataStream.h, строка 28 · prototype

```
int32 UE::Trace::IOutDataStream::Write(void * Data,uint32 Size)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-972400"></a>

## UE::Trace::IOutDataStream::Close

Source/Developer/TraceAnalysis/Public/Trace/OutDataStream.h, строка 34 · function

```
void UE::Trace::IOutDataStream::Close()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-972401"></a>

## UE::Trace::IOutDataStream::WaitUntilReady

Source/Developer/TraceAnalysis/Public/Trace/OutDataStream.h, строка 43 · function

```
bool UE::Trace::IOutDataStream::WaitUntilReady()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-972402"></a>

## UE::Trace::FFileOutDataStream::FFileOutDataStream

Source/Developer/TraceAnalysis/Public/Trace/OutDataStream.h, строка 52 · prototype

```
UE_API UE::Trace::FFileOutDataStream::FFileOutDataStream()
```

[Разбор связанной реализации](symbols-0973.md#sym-972007)

<a id="sym-972403"></a>

## UE::Trace::FFileOutDataStream::~FFileOutDataStream

Source/Developer/TraceAnalysis/Public/Trace/OutDataStream.h, строка 53 · prototype

```
UE_API UE::Trace::FFileOutDataStream::~FFileOutDataStream()
```

[Разбор связанной реализации](symbols-0973.md#sym-972008)

<a id="sym-972404"></a>

## UE::Trace::FFileOutDataStream::Open

Source/Developer/TraceAnalysis/Public/Trace/OutDataStream.h, строка 61 · prototype

```
UE_API bool UE::Trace::FFileOutDataStream::Open(const TCHAR * Path)
```

[Разбор связанной реализации](symbols-0973.md#sym-972009)

Комментарий исходника

```
Open the file.

@param Path - The path to the file
@returns true if the file was opened successfully
```

<a id="sym-972405"></a>

## UE::Trace::FFileOutDataStream::Write

Source/Developer/TraceAnalysis/Public/Trace/OutDataStream.h, строка 63 · prototype

```
UE_API int32 UE::Trace::FFileOutDataStream::Write(void * Data,uint32 Size)
```

[Разбор связанной реализации](symbols-0973.md#sym-972010)

<a id="sym-972406"></a>

## UE::Trace::FFileOutDataStream::Close

Source/Developer/TraceAnalysis/Public/Trace/OutDataStream.h, строка 64 · prototype

```
UE_API void UE::Trace::FFileOutDataStream::Close()
```

[Разбор связанной реализации](symbols-0973.md#sym-972011)

<a id="sym-972407"></a>

## UE::Trace::FSecureSocketStream::FSecureSocketStream

Source/Developer/TraceAnalysis/Public/Trace/SecureDataStream.h, строка 33 · prototype

```
UE_API UE::Trace::FSecureSocketStream::FSecureSocketStream()
```

[Разбор связанной реализации](symbols-0973.md#sym-972017)

<a id="sym-972408"></a>

## UE::Trace::FSecureSocketStream::FSecureSocketStream

Source/Developer/TraceAnalysis/Public/Trace/SecureDataStream.h, строка 34 · prototype

```
UE_API UE::Trace::FSecureSocketStream::FSecureSocketStream(TUniquePtr<FArchiveFileWriterGeneric> && InFileWriter)
```

[Разбор связанной реализации](symbols-0973.md#sym-972018)

<a id="sym-972409"></a>

## UE::Trace::FSecureSocketStream::~FSecureSocketStream

Source/Developer/TraceAnalysis/Public/Trace/SecureDataStream.h, строка 35 · prototype

```
UE_API UE::Trace::FSecureSocketStream::~FSecureSocketStream()
```

[Разбор связанной реализации](symbols-0973.md#sym-972019)

<a id="sym-972410"></a>

## UE::Trace::FSecureSocketStream::ConnectWithCertificate

Source/Developer/TraceAnalysis/Public/Trace/SecureDataStream.h, строка 45 · prototype

```
UE_API bool UE::Trace::FSecureSocketStream::ConnectWithCertificate(FStringView Host,uint16 Port,TConstArrayView<uint8> AuthToken,FStringView CertificatePath)
```

[Разбор связанной реализации](symbols-0973.md#sym-972027)

Комментарий исходника

```
Connect to a tracing host. Specify a authorization token and an optional trusted CA certificate file.
@param Host Hostname to connect to.
@param Port Port to connect to.
@param AuthToken Authorization token to send.
@param CertificatePath Optional path to trusted root certificate
@return True on success, false if not.
```

<a id="sym-972411"></a>

## UE::Trace::FSecureSocketStream::ConnectWithSelfSigned

Source/Developer/TraceAnalysis/Public/Trace/SecureDataStream.h, строка 55 · prototype

```
UE_API bool UE::Trace::FSecureSocketStream::ConnectWithSelfSigned(FStringView Host,uint16 Port,TConstArrayView<uint8> AuthToken,TConstArrayView<uint8> Certificate)
```

[Разбор связанной реализации](symbols-0973.md#sym-972028)

Комментарий исходника

```
Connect to a tracing host. Specify a authorization token and an optional trusted in-memory CA certificate.
@param Host Hostname to connect to.
@param Port Port to connect to.
@param AuthToken Authorization token to send.
@param Certificate A self-signed root certificate in DER format.
@return True on success, false if not.
```

<a id="sym-972412"></a>

## UE::Trace::FSecureSocketStream::ConnectWithPreSharedKey

Source/Developer/TraceAnalysis/Public/Trace/SecureDataStream.h, строка 65 · prototype

```
UE_API bool UE::Trace::FSecureSocketStream::ConnectWithPreSharedKey(FStringView Host,uint16 Port,TConstArrayView<uint8> PreSharedKey,FAnsiStringView Identity)
```

[Разбор связанной реализации](symbols-0973.md#sym-972029)

Комментарий исходника

```
Connect to a tracing host. Specify an authorization token used for pre-shared key verification.
@param Host Hostname to connect to.
@param Port Port to connect to.
@param PreSharedKey Key to use in secure handshake
@param Identity Identity to use in secure handshake
@return True on success, false if not.
```

<a id="sym-972413"></a>

## UE::Trace::FSecureSocketStream::Read

Source/Developer/TraceAnalysis/Public/Trace/SecureDataStream.h, строка 68 · prototype

```
UE_API int32 UE::Trace::FSecureSocketStream::Read(void * Data,uint32 Size)
```

[Разбор связанной реализации](symbols-0973.md#sym-972041)

<a id="sym-972414"></a>

## UE::Trace::FSecureSocketStream::ConnectInternal

Source/Developer/TraceAnalysis/Public/Trace/SecureDataStream.h, строка 89 · prototype

```
bool UE::Trace::FSecureSocketStream::ConnectInternal(FStringView Host,uint16 Port,TConstArrayView<uint8> AuthToken)
```

[Разбор связанной реализации](symbols-0973.md#sym-972030)

<a id="sym-972415"></a>

## UE::Trace::FSecureSocketStream::WaitUntilReady

Source/Developer/TraceAnalysis/Public/Trace/SecureDataStream.h, строка 92 · prototype

```
UE_API bool UE::Trace::FSecureSocketStream::WaitUntilReady()
```

[Разбор связанной реализации](symbols-0973.md#sym-972040)

Комментарий исходника

```
IInStream interface
```

<a id="sym-972416"></a>

## UE::Trace::FSecureSocketStream::Close

Source/Developer/TraceAnalysis/Public/Trace/SecureDataStream.h, строка 93 · prototype

```
UE_API void UE::Trace::FSecureSocketStream::Close()
```

[Разбор связанной реализации](symbols-0973.md#sym-972043)

<a id="sym-972417"></a>

## UE::Trace::FSecureSocketStream::Run

Source/Developer/TraceAnalysis/Public/Trace/SecureDataStream.h, строка 96 · prototype

```
UE_API uint32 UE::Trace::FSecureSocketStream::Run()
```

[Разбор связанной реализации](symbols-0973.md#sym-972038)

Комментарий исходника

```
FRunnable interface
```

<a id="sym-972418"></a>

## UE::Trace::FSecureSocketStream::Stop

Source/Developer/TraceAnalysis/Public/Trace/SecureDataStream.h, строка 97 · prototype

```
UE_API void UE::Trace::FSecureSocketStream::Stop()
```

[Разбор связанной реализации](symbols-0973.md#sym-972039)

<a id="sym-972419"></a>

## UE::Trace::FSecureSocketStream::AsyncHandshake

Source/Developer/TraceAnalysis/Public/Trace/SecureDataStream.h, строка 100 · prototype

```
void UE::Trace::FSecureSocketStream::AsyncHandshake()
```

[Разбор связанной реализации](symbols-0973.md#sym-972032)

Комментарий исходника

```
Async data functions
```

<a id="sym-972420"></a>

## UE::Trace::FSecureSocketStream::AsyncAuthenticate

Source/Developer/TraceAnalysis/Public/Trace/SecureDataStream.h, строка 101 · prototype

```
void UE::Trace::FSecureSocketStream::AsyncAuthenticate(int32 Offset=0)
```

[Разбор связанной реализации](symbols-0973.md#sym-972034)

<a id="sym-972421"></a>

## UE::Trace::FSecureSocketStream::AsyncRecieveData

Source/Developer/TraceAnalysis/Public/Trace/SecureDataStream.h, строка 103 · prototype

```
void UE::Trace::FSecureSocketStream::AsyncRecieveData()
```

[Разбор связанной реализации](symbols-0973.md#sym-972036)

<a id="sym-972422"></a>

## UE::Trace::FSecureSocketStream::LoadCertificateAuthority

Source/Developer/TraceAnalysis/Public/Trace/SecureDataStream.h, строка 106 · prototype

```
bool UE::Trace::FSecureSocketStream::LoadCertificateAuthority(FStringView InCertificatePath)
```

[Разбор связанной реализации](symbols-0973.md#sym-972020)

<a id="sym-972423"></a>

## UE::Trace::FSecureSocketStream::SetCertificateAuthority

Source/Developer/TraceAnalysis/Public/Trace/SecureDataStream.h, строка 107 · prototype

```
bool UE::Trace::FSecureSocketStream::SetCertificateAuthority(TConstArrayView<uint8> CA)
```

[Разбор связанной реализации](symbols-0973.md#sym-972021)

<a id="sym-972424"></a>

## UE::Trace::FSecureSocketStream::SetPreSharedKey

Source/Developer/TraceAnalysis/Public/Trace/SecureDataStream.h, строка 108 · prototype

```
bool UE::Trace::FSecureSocketStream::SetPreSharedKey()
```

[Разбор связанной реализации](symbols-0973.md#sym-972024)

<a id="sym-972425"></a>

## UE::Trace::FSecureSocketStream::SetState

Source/Developer/TraceAnalysis/Public/Trace/SecureDataStream.h, строка 109 · prototype

```
void UE::Trace::FSecureSocketStream::SetState(EState NewState,bool bTriggerReady)
```

[Разбор связанной реализации](symbols-0973.md#sym-972025)

<a id="sym-972426"></a>

## UE::Trace::FSecureSocketStream::FData::FData

Source/Developer/TraceAnalysis/Public/Trace/SecureDataStream.h, строка 123 · function

```
UE::Trace::FSecureSocketStream::FData::FData(uint8 * Data,int32 Size)
```

AST · строки 123–125

```
124 Инициализирует — : TArray<uint8>(TArrayView<uint8>(Data, Size))
125 Пустое тело функции.
```

<a id="sym-972427"></a>

## UE::Trace::FStoreClient::FStatus::GetStoreDir

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 24 · prototype

```
UE_API FUtf8StringView UE::Trace::FStoreClient::FStatus::GetStoreDir() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972137)

<a id="sym-972428"></a>

## UE::Trace::FStoreClient::FStatus::GetRecorderPort

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 25 · prototype

```
UE_API uint32 UE::Trace::FStoreClient::FStatus::GetRecorderPort() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972138)

<a id="sym-972429"></a>

## UE::Trace::FStoreClient::FStatus::GetStorePort

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 26 · prototype

```
UE_API uint32 UE::Trace::FStoreClient::FStatus::GetStorePort() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972139)

<a id="sym-972430"></a>

## UE::Trace::FStoreClient::FStatus::GetSponsored

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 27 · prototype

```
UE_API bool UE::Trace::FStoreClient::FStatus::GetSponsored() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972140)

<a id="sym-972431"></a>

## UE::Trace::FStoreClient::FStatus::GetChangeSerial

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 28 · prototype

```
UE_API uint32 UE::Trace::FStoreClient::FStatus::GetChangeSerial() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972141)

<a id="sym-972432"></a>

## UE::Trace::FStoreClient::FStatus::GetSettingsSerial

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 29 · prototype

```
UE_API uint32 UE::Trace::FStoreClient::FStatus::GetSettingsSerial() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972142)

<a id="sym-972433"></a>

## UE::Trace::FStoreClient::FStatus::GetWatchDirectories

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 30 · prototype

```
UE_API void UE::Trace::FStoreClient::FStatus::GetWatchDirectories(TArray<FString> & OutDirs) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972143)

<a id="sym-972434"></a>

## UE::Trace::FStoreClient::FVersion::GetMajorVersion

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 35 · prototype

```
UE_API uint32 UE::Trace::FStoreClient::FVersion::GetMajorVersion() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972144)

<a id="sym-972435"></a>

## UE::Trace::FStoreClient::FVersion::GetMinorVersion

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 36 · prototype

```
UE_API uint32 UE::Trace::FStoreClient::FVersion::GetMinorVersion() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972145)

<a id="sym-972436"></a>

## UE::Trace::FStoreClient::FVersion::GetConfiguration

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 37 · prototype

```
UE_API FUtf8StringView UE::Trace::FStoreClient::FVersion::GetConfiguration() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972146)

<a id="sym-972437"></a>

## UE::Trace::FStoreClient::FTraceInfo::GetName

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 42 · prototype

```
UE_API FUtf8StringView UE::Trace::FStoreClient::FTraceInfo::GetName() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972151)

<a id="sym-972438"></a>

## UE::Trace::FStoreClient::FTraceInfo::GetId

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 43 · prototype

```
UE_API uint32 UE::Trace::FStoreClient::FTraceInfo::GetId() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972147)

<a id="sym-972439"></a>

## UE::Trace::FStoreClient::FTraceInfo::GetSize

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 44 · prototype

```
UE_API uint64 UE::Trace::FStoreClient::FTraceInfo::GetSize() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972148)

<a id="sym-972440"></a>

## UE::Trace::FStoreClient::FTraceInfo::GetTimestamp

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 45 · prototype

```
UE_API uint64 UE::Trace::FStoreClient::FTraceInfo::GetTimestamp() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972149)

<a id="sym-972441"></a>

## UE::Trace::FStoreClient::FTraceInfo::GetUri

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 46 · prototype

```
UE_API FUtf8StringView UE::Trace::FStoreClient::FTraceInfo::GetUri() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972150)

<a id="sym-972442"></a>

## UE::Trace::FStoreClient::FTraceInfo::GetMetadataUri

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 47 · prototype

```
UE_API FUtf8StringView UE::Trace::FStoreClient::FTraceInfo::GetMetadataUri() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972152)

<a id="sym-972443"></a>

## UE::Trace::FStoreClient::~FStoreClient

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 56 · prototype

```
UE::Trace::FStoreClient::~FStoreClient()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-972444"></a>

## UE::Trace::FStoreClient::Connect

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 58 · prototype

```
UE_API FStoreClient * UE::Trace::FStoreClient::Connect(const TCHAR * Host,uint32 Port=0)
```

[Разбор связанной реализации](symbols-0973.md#sym-972157)

<a id="sym-972445"></a>

## UE::Trace::FStoreClient::Create

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 59 · prototype

```
UE_API TUniquePtr<FStoreClient> UE::Trace::FStoreClient::Create(const TCHAR * Host,uint32 Port=0)
```

[Разбор связанной реализации](symbols-0973.md#sym-972158)

<a id="sym-972446"></a>

## UE::Trace::FStoreClient::Reconnect

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 60 · prototype

```
UE_API bool UE::Trace::FStoreClient::Reconnect(const TCHAR * Host,uint32 Port)
```

[Разбор связанной реализации](symbols-0973.md#sym-972159)

<a id="sym-972447"></a>

## UE::Trace::FStoreClient::operator delete

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 61 · prototype

```
UE_API void UE::Trace::FStoreClient::operator delete(void * Addr)
```

[Разбор связанной реализации](symbols-0973.md#sym-972160)

<a id="sym-972448"></a>

## UE::Trace::FStoreClient::IsValid

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 62 · prototype

```
UE_API bool UE::Trace::FStoreClient::IsValid() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972161)

<a id="sym-972449"></a>

## UE::Trace::FStoreClient::GetStoreAddress

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 63 · prototype

```
UE_API uint32 UE::Trace::FStoreClient::GetStoreAddress() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972162)

<a id="sym-972450"></a>

## UE::Trace::FStoreClient::GetStorePort

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 64 · prototype

```
UE_API uint32 UE::Trace::FStoreClient::GetStorePort() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972163)

<a id="sym-972451"></a>

## UE::Trace::FStoreClient::GetStatus

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 65 · prototype

```
UE_API const FStatus * UE::Trace::FStoreClient::GetStatus() const
```

Реализация для этой записи пока не установлена.

<a id="sym-972452"></a>

## UE::Trace::FStoreClient::GetVersion

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 66 · prototype

```
UE_API const FVersion * UE::Trace::FStoreClient::GetVersion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-972453"></a>

## UE::Trace::FStoreClient::GetTraceCount

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 67 · prototype

```
UE_API uint32 UE::Trace::FStoreClient::GetTraceCount() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972166)

<a id="sym-972454"></a>

## UE::Trace::FStoreClient::GetTraceInfo

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 68 · prototype

```
UE_API const FTraceInfo * UE::Trace::FStoreClient::GetTraceInfo(uint32 Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-972455"></a>

## UE::Trace::FStoreClient::GetTraceInfoById

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 69 · prototype

```
UE_API const FTraceInfo * UE::Trace::FStoreClient::GetTraceInfoById(uint32 Id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-972456"></a>

## UE::Trace::FStoreClient::ReadTrace

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 70 · prototype

```
UE_API FTraceData UE::Trace::FStoreClient::ReadTrace(uint32 Id) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972169)

<a id="sym-972457"></a>

## UE::Trace::FStoreClient::SetStoreDirectories

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 71 · prototype

```
UE_API bool UE::Trace::FStoreClient::SetStoreDirectories(const TCHAR * StoreDir,const TArray<FString> & AddWatchDirs,const TArray<FString> & RemoveWatchDirs)
```

[Разбор связанной реализации](symbols-0973.md#sym-972170)

<a id="sym-972458"></a>

## UE::Trace::FStoreClient::SetSponsored

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 72 · prototype

```
UE_API bool UE::Trace::FStoreClient::SetSponsored(bool bSponsored)
```

[Разбор связанной реализации](symbols-0973.md#sym-972171)

<a id="sym-972459"></a>

## UE::Trace::FStoreClient::FSessionInfo::GetId

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 76 · prototype

```
UE_API uint32 UE::Trace::FStoreClient::FSessionInfo::GetId() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972153)

<a id="sym-972460"></a>

## UE::Trace::FStoreClient::FSessionInfo::GetTraceId

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 77 · prototype

```
UE_API uint32 UE::Trace::FStoreClient::FSessionInfo::GetTraceId() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972154)

<a id="sym-972461"></a>

## UE::Trace::FStoreClient::FSessionInfo::GetIpAddress

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 78 · prototype

```
UE_API uint32 UE::Trace::FStoreClient::FSessionInfo::GetIpAddress() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972155)

<a id="sym-972462"></a>

## UE::Trace::FStoreClient::FSessionInfo::GetControlPort

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 79 · prototype

```
UE_API uint32 UE::Trace::FStoreClient::FSessionInfo::GetControlPort() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972156)

<a id="sym-972463"></a>

## UE::Trace::FStoreClient::GetSessionCount

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 81 · prototype

```
UE_API uint32 UE::Trace::FStoreClient::GetSessionCount() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972172)

<a id="sym-972464"></a>

## UE::Trace::FStoreClient::GetSessionInfo

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 82 · prototype

```
UE_API const FSessionInfo * UE::Trace::FStoreClient::GetSessionInfo(uint32 Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-972465"></a>

## UE::Trace::FStoreClient::GetSessionInfoById

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 83 · prototype

```
UE_API const FSessionInfo * UE::Trace::FStoreClient::GetSessionInfoById(uint32 Id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-972466"></a>

## UE::Trace::FStoreClient::GetSessionInfoByTraceId

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 84 · prototype

```
UE_API const FSessionInfo * UE::Trace::FStoreClient::GetSessionInfoByTraceId(uint32 TraceId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-972467"></a>

## UE::Trace::FStoreClient::GetSessionInfoByGuid

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 85 · prototype

```
UE_API const FSessionInfo * UE::Trace::FStoreClient::GetSessionInfoByGuid(const FGuid & TraceGuid) const
```

Реализация для этой записи пока не установлена.

<a id="sym-972468"></a>

## UE::Trace::FStoreClient::FStoreClient

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 88 · prototype

```
UE::Trace::FStoreClient::FStoreClient()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-972469"></a>

## UE::Trace::FStoreClient::FStoreClient

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 89 · prototype

```
UE::Trace::FStoreClient::FStoreClient(const FStoreClient &)
```

Явное объявление · строки 89–89

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-972470"></a>

## UE::Trace::FStoreClient::FStoreClient

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 90 · prototype

```
UE::Trace::FStoreClient::FStoreClient(const FStoreClient &&)
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-972471"></a>

## UE::Trace::FStoreClient::operator =

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 91 · prototype

```
void UE::Trace::FStoreClient::operator =(const FStoreClient &)
```

Явное объявление · строки 91–91

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-972472"></a>

## UE::Trace::FStoreClient::operator =

Source/Developer/TraceAnalysis/Public/Trace/StoreClient.h, строка 92 · prototype

```
void UE::Trace::FStoreClient::operator =(const FStoreClient &&)
```

Явное объявление · строки 92–92

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-972473"></a>

## UE::Trace::FStoreConnection::FStoreConnection

Source/Developer/TraceAnalysis/Public/Trace/StoreConnection.h, строка 21 · prototype

```
UE_API UE::Trace::FStoreConnection::FStoreConnection()
```

[Разбор связанной реализации](symbols-0973.md#sym-972177)

<a id="sym-972474"></a>

## UE::Trace::FStoreConnection::~FStoreConnection

Source/Developer/TraceAnalysis/Public/Trace/StoreConnection.h, строка 22 · prototype

```
UE_API UE::Trace::FStoreConnection::~FStoreConnection()
```

[Разбор связанной реализации](symbols-0973.md#sym-972178)

<a id="sym-972475"></a>

## UE::Trace::FStoreConnection::ConnectToStore

Source/Developer/TraceAnalysis/Public/Trace/StoreConnection.h, строка 24 · prototype

```
UE_API bool UE::Trace::FStoreConnection::ConnectToStore(const TCHAR * Host,uint32 Port=0)
```

[Разбор связанной реализации](symbols-0973.md#sym-972179)

<a id="sym-972476"></a>

## UE::Trace::FStoreConnection::ReconnectToStore

Source/Developer/TraceAnalysis/Public/Trace/StoreConnection.h, строка 30 · prototype

```
UE_API bool UE::Trace::FStoreConnection::ReconnectToStore()
```

[Разбор связанной реализации](symbols-0973.md#sym-972180)

Комментарий исходника

```
Attempt to reconnect to the store if the connection was severed, without recreating the store client.
@return True on success, false on failure
```

<a id="sym-972477"></a>

## UE::Trace::FStoreConnection::Disconnect

Source/Developer/TraceAnalysis/Public/Trace/StoreConnection.h, строка 32 · prototype

```
UE_API void UE::Trace::FStoreConnection::Disconnect()
```

[Разбор связанной реализации](symbols-0973.md#sym-972181)

<a id="sym-972478"></a>

## UE::Trace::FStoreConnection::GetStoreClient

Source/Developer/TraceAnalysis/Public/Trace/StoreConnection.h, строка 34 · function

```
UE::Trace::FStoreClient * UE::Trace::FStoreConnection::GetStoreClient() const
```

Возвращает результат StoreClient.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает StoreClient.Get()
```

<a id="sym-972479"></a>

## UE::Trace::FStoreConnection::GetStoreClientCriticalSection

Source/Developer/TraceAnalysis/Public/Trace/StoreConnection.h, строка 35 · function

```
FCriticalSection & UE::Trace::FStoreConnection::GetStoreClientCriticalSection() const
```

Границы Ctags · строки 35–35

```
35 Возвращает StoreClientCriticalSection
```

<a id="sym-972480"></a>

## UE::Trace::FStoreConnection::GetStoreAddressAndPort

Source/Developer/TraceAnalysis/Public/Trace/StoreConnection.h, строка 37 · prototype

```
UE_API bool UE::Trace::FStoreConnection::GetStoreAddressAndPort(uint32 & OutStoreAddress,uint32 & OutStorePort) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972182)

<a id="sym-972481"></a>

## UE::Trace::FStoreConnection::GetStoreDir

Source/Developer/TraceAnalysis/Public/Trace/StoreConnection.h, строка 38 · prototype

```
UE_API FString UE::Trace::FStoreConnection::GetStoreDir() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972183)

<a id="sym-972482"></a>

## UE::Trace::FStoreConnection::GetLastStoreHost

Source/Developer/TraceAnalysis/Public/Trace/StoreConnection.h, строка 40 · function

```
const FString & UE::Trace::FStoreConnection::GetLastStoreHost() const
```

Границы Ctags · строки 40–40

```
40 Возвращает LastStoreHost
```

<a id="sym-972483"></a>

## UE::Trace::FStoreConnection::GetLastStorePort

Source/Developer/TraceAnalysis/Public/Trace/StoreConnection.h, строка 41 · function

```
uint32 UE::Trace::FStoreConnection::GetLastStorePort() const
```

AST · строки 41–41

```
41 Возвращает LastStorePort
```

<a id="sym-972484"></a>

## UE::Trace::FStoreConnection::IsLocalHost

Source/Developer/TraceAnalysis/Public/Trace/StoreConnection.h, строка 43 · function

```
const bool UE::Trace::FStoreConnection::IsLocalHost() const
```

AST · строки 43–43

```
43 Возвращает bIsLocalHost
```

<a id="sym-972485"></a>

## UE::Trace::FStoreConnection::CanChangeStoreSettings

Source/Developer/TraceAnalysis/Public/Trace/StoreConnection.h, строка 44 · function

```
const bool UE::Trace::FStoreConnection::CanChangeStoreSettings() const
```

AST · строки 44–44

```
44 Возвращает bIsLocalHost && StoreClient.IsValid()
```

<a id="sym-972486"></a>

## UE::Trace::FStoreService::~FStoreService

Source/Developer/TraceAnalysis/Public/Trace/StoreService.h, строка 24 · prototype

```
UE::Trace::FStoreService::~FStoreService()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-972487"></a>

## UE::Trace::FStoreService::Create

Source/Developer/TraceAnalysis/Public/Trace/StoreService.h, строка 25 · prototype

```
UE_API FStoreService * UE::Trace::FStoreService::Create(const FDesc & Desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-972488"></a>

## UE::Trace::FStoreService::operator delete

Source/Developer/TraceAnalysis/Public/Trace/StoreService.h, строка 26 · prototype

```
UE_API void UE::Trace::FStoreService::operator delete(void * Addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-972489"></a>

## UE::Trace::FStoreService::GetPort

Source/Developer/TraceAnalysis/Public/Trace/StoreService.h, строка 27 · prototype

```
UE_API uint32 UE::Trace::FStoreService::GetPort() const
```

Реализация для этой записи пока не установлена.

<a id="sym-972490"></a>

## UE::Trace::FStoreService::GetRecorderPort

Source/Developer/TraceAnalysis/Public/Trace/StoreService.h, строка 28 · prototype

```
UE_API uint32 UE::Trace::FStoreService::GetRecorderPort() const
```

Реализация для этой записи пока не установлена.

<a id="sym-972491"></a>

## UE::Trace::FStoreService::FStoreService

Source/Developer/TraceAnalysis/Public/Trace/StoreService.h, строка 31 · prototype

```
UE::Trace::FStoreService::FStoreService()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-972492"></a>

## UE::Trace::FStoreService::FStoreService

Source/Developer/TraceAnalysis/Public/Trace/StoreService.h, строка 32 · prototype

```
UE::Trace::FStoreService::FStoreService(const FStoreService &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-972493"></a>

## UE::Trace::FStoreService::FStoreService

Source/Developer/TraceAnalysis/Public/Trace/StoreService.h, строка 33 · prototype

```
UE::Trace::FStoreService::FStoreService(const FStoreService &&)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-972494"></a>

## UE::Trace::FStoreService::operator =

Source/Developer/TraceAnalysis/Public/Trace/StoreService.h, строка 34 · prototype

```
void UE::Trace::FStoreService::operator =(const FStoreService &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-972495"></a>

## UE::Trace::FStoreService::operator =

Source/Developer/TraceAnalysis/Public/Trace/StoreService.h, строка 35 · prototype

```
void UE::Trace::FStoreService::operator =(const FStoreService &&)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-972496"></a>

## UE::Trace::FTraceWriterThreadInfo::FTraceWriterThreadInfo

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 36 · prototype

```
UE::Trace::FTraceWriterThreadInfo::FTraceWriterThreadInfo()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-972497"></a>

## UE::Trace::FTraceWriterThreadInfo::FTraceWriterThreadInfo

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 37 · function

```
UE::Trace::FTraceWriterThreadInfo::FTraceWriterThreadInfo(uint32 InThreadId,FAnsiStringView InName,uint32 InSystemId=0,int32 InSortHint=0)
```

AST · строки 37–43

```
38 Инициализирует — : Id(InThreadId) , Name(InName) , SystemId(InSystemId) , SortHint(InSortHint)
42 Пустое тело функции.
```

<a id="sym-972498"></a>

## UE::Trace::FTraceWriterThreadInfo::GetId

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 45 · function

```
uint32 UE::Trace::FTraceWriterThreadInfo::GetId() const
```

AST · строки 45–45

```
45 Возвращает Id
```

<a id="sym-972499"></a>

## UE::Trace::FTraceWriterThreadInfo::GetName

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 46 · function

```
const FAnsiString & UE::Trace::FTraceWriterThreadInfo::GetName() const
```

Границы Ctags · строки 46–46

```
46 Возвращает Name
```

<a id="sym-972500"></a>

## UE::Trace::FTraceWriterThreadInfo::GetSystemId

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 47 · function

```
uint32 UE::Trace::FTraceWriterThreadInfo::GetSystemId() const
```

AST · строки 47–47

```
47 Возвращает SystemId
```

<a id="sym-972501"></a>

## UE::Trace::FTraceWriterThreadInfo::GetSortHint

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 48 · function

```
int32 UE::Trace::FTraceWriterThreadInfo::GetSortHint() const
```

AST · строки 48–48

```
48 Возвращает SortHint
```

<a id="sym-972502"></a>

## UE::Trace::ENUM_CLASS_FLAGS

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 76 · prototype

```
UE::Trace::ENUM_CLASS_FLAGS(ETraceWriterEventFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-972503"></a>

## UE::Trace::ENUM_CLASS_FLAGS

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 140 · prototype

```
UE::Trace::ENUM_CLASS_FLAGS(ETraceWriterFieldType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-972504"></a>

## UE::Trace::FTraceWriterFieldTypeResolver::GetType

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 147 · function

```
ETraceWriterFieldType UE::Trace::FTraceWriterFieldTypeResolver::GetType()
```

AST · строки 147–211

```
149 Операция — using EType = ETraceWriterFieldType;
151 Если (std::is_same_v<std::remove_const_t<NativeType>, bool >)
151   Возвращает EType::Bool
152 Иначе
152   Если (std::is_same_v<std::remove_const_t<NativeType>, uint8 >)
152     Возвращает EType::Uint8
153   Иначе
153     Если (std::is_same_v<std::remove_const_t<NativeType>, uint16>)
153       Возвращает EType::Uint16
154     Иначе
154       Если (std::is_same_v<std::remove_const_t<NativeType>, uint32>)
154         Возвращает EType::Uint32
155       Иначе
155         Если (std::is_same_v<std::remove_const_t<NativeType>, uint64>)
155           Возвращает EType::Uint64
156         Иначе
156           Если (std::is_same_v<std::remove_const_t<NativeType>, int8 >)
156             Возвращает EType::Int8
157           Иначе
157             Если (std::is_same_v<std::remove_const_t<NativeType>, int16 >)
157               Возвращает EType::Int16
158             Иначе
158               Если (std::is_same_v<std::remove_const_t<NativeType>, int32 >)
158                 Возвращает EType::Int32
159               Иначе
159                 Если (std::is_same_v<std::remove_const_t<NativeType>, int64 >)
159                   Возвращает EType::Int64
160                 Иначе
160                   Если (std::is_same_v<std::remove_const_t<NativeType>, float >)
160                     Возвращает EType::Float32
161                   Иначе
161                     Если (std::is_same_v<std::remove_const_t<NativeType>, double>)
161                       Возвращает EType::Float64
163                     Иначе
163                       Если (std::is_same_v<std::remove_const_t<NativeType>, bool[] >)
163                         Возвращает EType::ArrayFlag | EType::Bool
164                       Иначе
164                         Если (std::is_same_v<std::remove_const_t<NativeType>, uint8[] >)
164                           Возвращает EType::ArrayFlag | EType::Uint8
165                         Иначе
165                           Если (std::is_same_v<std::remove_const_t<NativeType>, uint16[]>)
165                             Возвращает EType::ArrayFlag | EType::Uint16
166                           Иначе
166                             Если (std::is_same_v<std::remove_const_t<NativeType>, uint32[]>)
166                               Возвращает EType::ArrayFlag | EType::Uint32
167                             Иначе
167                               Если (std::is_same_v<std::remove_const_t<NativeType>, uint64[]>)
167                                 Возвращает EType::ArrayFlag | EType::Uint64
168                               Иначе
168                                 Если (std::is_same_v<std::remove_const_t<NativeType>, int8[] >)
168                                   Возвращает EType::ArrayFlag | EType::Int8
169                                 Иначе
169                                   Если (std::is_same_v<std::remove_const_t<NativeType>, int16[] >)
169                                     Возвращает EType::ArrayFlag | EType::Int16
170                                   Иначе
170                                     Если (std::is_same_v<std::remove_const_t<NativeType>, int32[] >)
170                                       Возвращает EType::ArrayFlag | EType::Int32
171                                     Иначе
171                                       Если (std::is_same_v<std::remove_const_t<NativeType>, int64[] >)
171                                         Возвращает EType::ArrayFlag | EType::Int64
172                                       Иначе
172                                         Если (std::is_same_v<std::remove_const_t<NativeType>, float[] >)
172                                           Возвращает EType::ArrayFlag | EType::Float32
173                                         Иначе
173                                           Если (std::is_same_v<std::remove_const_t<NativeType>, double[]>)
173                                             Возвращает EType::ArrayFlag | EType::Float64
175                                           Иначе
175                                             Если (std::is_same_v<NativeType, TConstArrayView<bool> >)
175                                               Возвращает EType::ArrayFlag | EType::Bool
176                                             Иначе
176                                               Если (std::is_same_v<NativeType, TConstArrayView<uint8> >)
176                                                 Возвращает EType::ArrayFlag | EType::Uint8
177                                               Иначе
177                                                 Если (std::is_same_v<NativeType, TConstArrayView<uint16>>)
177                                                   Возвращает EType::ArrayFlag | EType::Uint16
178                                                 Иначе
178                                                   Если (std::is_same_v<NativeType, TConstArrayView<uint32>>)
178                                                     Возвращает EType::ArrayFlag | EType::Uint32
179                                                   Иначе
179                                                     Если (std::is_same_v<NativeType, TConstArrayView<uint64>>)
179                                                       Возвращает EType::ArrayFlag | EType::Uint64
180                                                     Иначе
180                                                       Если (std::is_same_v<NativeType, TConstArrayView<int8> >)
180                                                         Возвращает EType::ArrayFlag | EType::Int8
181                                                       Иначе
181                                                         Если (std::is_same_v<NativeType, TConstArrayView<int16> >)
181                                                           Возвращает EType::ArrayFlag | EType::Int16
182                                                         Иначе
182                                                           Если (std::is_same_v<NativeType, TConstArrayView<int32> >)
182                                                             Возвращает EType::ArrayFlag | EType::Int32
183                                                           Иначе
183                                                             Если (std::is_same_v<NativeType, TConstArrayView<int64> >)
183                                                               Возвращает EType::ArrayFlag | EType::Int64
184                                                             Иначе
184                                                               Если (std::is_same_v<NativeType, TConstArrayView<float> >)
184                                                                 Возвращает EType::ArrayFlag | EType::Float32
185                                                               Иначе
185                                                                 Если (std::is_same_v<NativeType, TConstArrayView<double>>)
185                                                                   Возвращает EType::ArrayFlag | EType::Float64
187                                                                 Иначе
187                                                                   Если (std::is_same_v<NativeType, TArrayView<bool> >)
187                                                                     Возвращает EType::ArrayFlag | EType::Bool
188                                                                   Иначе
188                                                                     Если (std::is_same_v<NativeType, TArrayView<uint8> >)
188                                                                       Возвращает EType::ArrayFlag | EType::Uint8
189                                                                     Иначе
189                                                                       Если (std::is_same_v<NativeType, TArrayView<uint16>>)
189                                                                         Возвращает EType::ArrayFlag | EType::Uint16
190                                                                       Иначе
190                                                                         Если (std::is_same_v<NativeType, TArrayView<uint32>>)
190                                                                           Возвращает EType::ArrayFlag | EType::Uint32
191                                                                         Иначе
191                                                                           Если (std::is_same_v<NativeType, TArrayView<uint64>>)
191                                                                             Возвращает EType::ArrayFlag | EType::Uint64
192                                                                           Иначе
192                                                                             Если (std::is_same_v<NativeType, TArrayView<int8> >)
192                                                                               Возвращает EType::ArrayFlag | EType::Int8
193                                                                             Иначе
193                                                                               Если (std::is_same_v<NativeType, TArrayView<int16> >)
193                                                                                 Возвращает EType::ArrayFlag | EType::Int16
194                                                                               Иначе
194                                                                                 Если (std::is_same_v<NativeType, TArrayView<int32> >)
194                                                                                   Возвращает EType::ArrayFlag | EType::Int32
195                                                                                 Иначе
195                                                                                   Если (std::is_same_v<NativeType, TArrayView<int64> >)
195                                                                                     Возвращает EType::ArrayFlag | EType::Int64
196                                                                                   Иначе
196                                                                                     Если (std::is_same_v<NativeType, TArrayView<float> >)
196                                                                                       Возвращает EType::ArrayFlag | EType::Float32
197                                                                                     Иначе
197                                                                                       Если (std::is_same_v<NativeType, TArrayView<double>>)
197                                                                                         Возвращает EType::ArrayFlag | EType::Float64
199                                                                                       Иначе
199                                                                                         Если (std::is_same_v<NativeType, void* >)
199                                                                                           Возвращает EType::Pointer
200                                                                                         Иначе
200                                                                                           Если (std::is_same_v<NativeType, const void* >)
200                                                                                             Возвращает EType::Pointer
201                                                                                           Иначе
201                                                                                             Если (std::is_same_v<NativeType, void* [] >)
201                                                                                               Возвращает EType::ArrayFlag | EType::Pointer
202                                                                                             Иначе
202                                                                                               Если (std::is_same_v<NativeType, const void* [] >)
202                                                                                                 Возвращает EType::ArrayFlag | EType::Pointer
203                                                                                               Иначе
203                                                                                                 Если (std::is_same_v<NativeType, TConstArrayView<void*> >)
203                                                                                                   Возвращает EType::ArrayFlag | EType::Pointer
204                                                                                                 Иначе
204                                                                                                   Если (std::is_same_v<NativeType, TConstArrayView<const void*>>)
204                                                                                                     Возвращает EType::ArrayFlag | EType::Pointer
205                                                                                                   Иначе
205                                                                                                     Если (std::is_same_v<NativeType, TArrayView<void*> >)
205                                                                                                       Возвращает EType::ArrayFlag | EType::Pointer
206                                                                                                     Иначе
206                                                                                                       Если (std::is_same_v<NativeType, TArrayView<const void*> >)
206                                                                                                         Возвращает EType::ArrayFlag | EType::Pointer
208                                                                                                       Иначе
208                                                                                                         Если (std::is_same_v<std::remove_const_t<NativeType>, AnsiString>)
208                                                                                                           Возвращает EType::AnsiString
209                                                                                                         Иначе
209                                                                                                           Если (std::is_same_v<std::remove_const_t<NativeType>, WideString>)
209                                                                                                             Возвращает EType::WideString
210                                                                                                           Иначе
210                                                                                                             Вызывает static_assert(sizeof(NativeType) == 0, "Unknown NativeType")
```

<a id="sym-972505"></a>

## UE::Trace::FTraceWriterEventFieldInfo::FTraceWriterEventFieldInfo

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 222 · prototype

```
UE::Trace::FTraceWriterEventFieldInfo::FTraceWriterEventFieldInfo()
```

Явное объявление · строки 222–222

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-972506"></a>

## UE::Trace::FTraceWriterEventFieldInfo::FTraceWriterEventFieldInfo

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 223 · function

```
UE::Trace::FTraceWriterEventFieldInfo::FTraceWriterEventFieldInfo(FAnsiStringView InFieldName,ETraceWriterFieldType InFieldType)
```

AST · строки 223–227

```
224 Инициализирует — : Name(FAnsiString(InFieldName)) , Type(InFieldType)
226 Пустое тело функции.
```

<a id="sym-972507"></a>

## UE::Trace::FTraceWriterEventFieldInfo::GetName

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 229 · function

```
const FAnsiString & UE::Trace::FTraceWriterEventFieldInfo::GetName() const
```

Границы Ctags · строки 229–229

```
229 Возвращает Name
```

<a id="sym-972508"></a>

## UE::Trace::FTraceWriterEventFieldInfo::GetType

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 230 · function

```
ETraceWriterFieldType UE::Trace::FTraceWriterEventFieldInfo::GetType() const
```

AST · строки 230–230

```
230 Возвращает Type
```

<a id="sym-972509"></a>

## UE::Trace::FTraceWriterEventFieldInfo::GetSize

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 231 · function

```
uint16 UE::Trace::FTraceWriterEventFieldInfo::GetSize() const
```

AST · строки 231–231

```
231 Возвращает Size
```

<a id="sym-972510"></a>

## UE::Trace::FTraceWriterEventFieldInfo::GetRefUid

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 232 · function

```
uint16 UE::Trace::FTraceWriterEventFieldInfo::GetRefUid() const
```

AST · строки 232–232

```
232 Возвращает RefUid
```

<a id="sym-972511"></a>

## UE::Trace::FTraceWriterEventFieldInfo::GetProtocolFieldFamily

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 234 · prototype

```
uint8 UE::Trace::FTraceWriterEventFieldInfo::GetProtocolFieldFamily() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972641)

<a id="sym-972512"></a>

## UE::Trace::FTraceWriterEventFieldInfo::GetProtocolFieldType

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 235 · prototype

```
uint8 UE::Trace::FTraceWriterEventFieldInfo::GetProtocolFieldType() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972642)

<a id="sym-972513"></a>

## UE::Trace::FTraceWriterEventFieldInfo::IsArray

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 237 · function

```
bool UE::Trace::FTraceWriterEventFieldInfo::IsArray() const
```

Возвращает результат EnumHasAnyFlags с аргументами Type, ETraceWriterFieldType::ArrayFlag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–237

```
237 Возвращает EnumHasAnyFlags(Type, ETraceWriterFieldType::ArrayFlag)
```

<a id="sym-972514"></a>

## UE::Trace::FTraceWriterEventInfo::FTraceWriterEventInfo

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 254 · prototype

```
UE::Trace::FTraceWriterEventInfo::FTraceWriterEventInfo()
```

Явное объявление · строки 254–254

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-972515"></a>

## UE::Trace::FTraceWriterEventInfo::FTraceWriterEventInfo

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 257 · function

```
UE::Trace::FTraceWriterEventInfo::FTraceWriterEventInfo(FAnsiStringView InLoggerName,FAnsiStringView InEventName,ETraceWriterEventFlags InEventFlags)
```

AST · строки 257–262

```
258 Инициализирует — : LoggerName(FAnsiString(InLoggerName)) , Name(FAnsiString(InEventName)) , Flags(InEventFlags)
261 Пустое тело функции.
```

<a id="sym-972516"></a>

## UE::Trace::FTraceWriterEventInfo::GetId

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 265 · function

```
uint32 UE::Trace::FTraceWriterEventInfo::GetId() const
```

AST · строки 265–265

```
265 Возвращает Id
```

<a id="sym-972517"></a>

## UE::Trace::FTraceWriterEventInfo::GetLoggerName

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 266 · function

```
const FAnsiString & UE::Trace::FTraceWriterEventInfo::GetLoggerName() const
```

Границы Ctags · строки 266–266

```
266 Возвращает LoggerName
```

<a id="sym-972518"></a>

## UE::Trace::FTraceWriterEventInfo::GetName

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 267 · function

```
const FAnsiString & UE::Trace::FTraceWriterEventInfo::GetName() const
```

Границы Ctags · строки 267–267

```
267 Возвращает Name
```

<a id="sym-972519"></a>

## UE::Trace::FTraceWriterEventInfo::GetFlags

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 268 · function

```
ETraceWriterEventFlags UE::Trace::FTraceWriterEventInfo::GetFlags() const
```

AST · строки 268–268

```
268 Возвращает Flags
```

<a id="sym-972520"></a>

## UE::Trace::FTraceWriterEventInfo::GetNumFields

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 269 · function

```
uint32 UE::Trace::FTraceWriterEventInfo::GetNumFields() const
```

AST · строки 269–269

```
269 Возвращает static_cast<uint32>(Fields.Num())
```

<a id="sym-972521"></a>

## UE::Trace::FTraceWriterEventInfo::GetField

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 270 · function

```
const FTraceWriterEventFieldInfo & UE::Trace::FTraceWriterEventInfo::GetField(uint32 InFieldIndex) const
```

Возвращает результат индексирования Fields значением InFieldIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Fields.

Границы Ctags · строки 270–270

```
270 Возвращает Fields[InFieldIndex]
```

<a id="sym-972522"></a>

## UE::Trace::FTraceWriterEventInfo::GetFields

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 271 · function

```
const TArray<FTraceWriterEventFieldInfo> & UE::Trace::FTraceWriterEventInfo::GetFields() const
```

Границы Ctags · строки 271–271

```
271 Возвращает Fields
```

<a id="sym-972523"></a>

## UE::Trace::FTraceWriterEventInfo::GetFieldIndex

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 272 · prototype

```
UE_API uint32 UE::Trace::FTraceWriterEventInfo::GetFieldIndex(FAnsiStringView InFieldName) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972192)

<a id="sym-972524"></a>

## UE::Trace::FTraceWriterEventInfo::IsNoSync

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 274 · function

```
bool UE::Trace::FTraceWriterEventInfo::IsNoSync() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, ETraceWriterEventFlags::NoSync. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–274

```
274 Возвращает EnumHasAnyFlags(Flags, ETraceWriterEventFlags::NoSync)
```

<a id="sym-972525"></a>

## UE::Trace::FTraceWriterEventInfo::IsSync

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 275 · function

```
bool UE::Trace::FTraceWriterEventInfo::IsSync() const
```

AST · строки 275–275

```
275 Возвращает !EnumHasAnyFlags(Flags, ETraceWriterEventFlags::NoSync)
```

<a id="sym-972526"></a>

## UE::Trace::FTraceWriterEventInfo::IsImportant

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 276 · function

```
bool UE::Trace::FTraceWriterEventInfo::IsImportant() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, ETraceWriterEventFlags::Important. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–276

```
276 Возвращает EnumHasAnyFlags(Flags, ETraceWriterEventFlags::Important)
```

<a id="sym-972527"></a>

## UE::Trace::FTraceWriterEventInfo::MaybeHasAux

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 277 · function

```
bool UE::Trace::FTraceWriterEventInfo::MaybeHasAux() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, ETraceWriterEventFlags::MaybeHasAux. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–277

```
277 Возвращает EnumHasAnyFlags(Flags, ETraceWriterEventFlags::MaybeHasAux)
```

<a id="sym-972528"></a>

## UE::Trace::FTraceWriterEventInfo::IsDefinition

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 278 · function

```
bool UE::Trace::FTraceWriterEventInfo::IsDefinition() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, ETraceWriterEventFlags::Definition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–278

```
278 Возвращает EnumHasAnyFlags(Flags, ETraceWriterEventFlags::Definition)
```

<a id="sym-972529"></a>

## UE::Trace::FTraceWriterEventDeclarationBuilder::FTraceWriterEventDeclarationBuilder

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 295 · prototype

```
UE::Trace::FTraceWriterEventDeclarationBuilder::FTraceWriterEventDeclarationBuilder()
```

Явное объявление · строки 295–295

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-972530"></a>

## UE::Trace::FTraceWriterEventDeclarationBuilder::FTraceWriterEventDeclarationBuilder

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 298 · function

```
UE::Trace::FTraceWriterEventDeclarationBuilder::FTraceWriterEventDeclarationBuilder(FTraceWriter & InWriter,FTraceWriterEventInfo & InEventInfo)
```

AST · строки 298–302

```
299 Инициализирует — : Writer(InWriter) , EventInfo(InEventInfo)
301 Пустое тело функции.
```

<a id="sym-972531"></a>

## UE::Trace::FTraceWriterEventDeclarationBuilder::~FTraceWriterEventDeclarationBuilder

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 304 · prototype

```
UE::Trace::FTraceWriterEventDeclarationBuilder::~FTraceWriterEventDeclarationBuilder()
```

[Разбор связанной реализации](symbols-0973.md#sym-972193)

<a id="sym-972532"></a>

## UE::Trace::FTraceWriterEventDeclarationBuilder::GetEventInfo

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 307 · function

```
FTraceWriterEventInfo & UE::Trace::FTraceWriterEventDeclarationBuilder::GetEventInfo() const
```

Границы Ctags · строки 307–310

```
309 Возвращает EventInfo
```

<a id="sym-972533"></a>

## UE::Trace::FTraceWriterEventDeclarationBuilder::Field

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 319 · prototype

```
UE_API FTraceWriterEventDeclarationBuilder & UE::Trace::FTraceWriterEventDeclarationBuilder::Field(FAnsiStringView InFieldName,ETraceWriterFieldType InFieldType)
```

[Разбор связанной реализации](symbols-0973.md#sym-972194)

Комментарий исходника

```
Adds a new regular field to the current event declaration.

@param InFieldName - The name of the field.
@param InFieldType - The type of the field.
@returns - The event declaration builder object.
```

<a id="sym-972534"></a>

## UE::Trace::FTraceWriterEventDeclarationBuilder::ReferenceField

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 329 · prototype

```
UE_API FTraceWriterEventDeclarationBuilder & UE::Trace::FTraceWriterEventDeclarationBuilder::ReferenceField(FAnsiStringView InFieldName,ETraceWriterFieldType InFieldType,uint16 InRefUid)
```

[Разбор связанной реализации](symbols-0973.md#sym-972195)

Комментарий исходника

```
Adds a new Reference field to the current event declaration.

@param InFieldName - The name of the field.
@param InFieldType - The type of the field. Can only be Reference8, Reference16, Reference32 or Reference64.
@param InRefUid - The reference unique id.
@returns - The event declaration builder object.
```

<a id="sym-972535"></a>

## UE::Trace::FTraceWriterEventDeclarationBuilder::DefinitionIdField

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 336 · prototype

```
UE_API FTraceWriterEventDeclarationBuilder & UE::Trace::FTraceWriterEventDeclarationBuilder::DefinitionIdField(ETraceWriterFieldType InFieldType)
```

[Разбор связанной реализации](symbols-0973.md#sym-972196)

Комментарий исходника

```
Adds a new DefinitionId field to the current event declaration.
@param InFieldType - The type of the field. Can only be DefinitionId8, DefinitionId16, DefinitionId32 or DefinitionI64.
@returns - The event declaration builder object.
```

<a id="sym-972536"></a>

## UE::Trace::FTraceWriterEventDeclarationBuilder::End

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 343 · prototype

```
UE_API uint32 UE::Trace::FTraceWriterEventDeclarationBuilder::End()
```

[Разбор связанной реализации](symbols-0973.md#sym-972197)

Комментарий исходника

```
Signals the event declaration is complete.

@returns the event id of the newly declared event
```

<a id="sym-972537"></a>

## UE::Trace::FTraceWriterFieldData::FTraceWriterFieldData

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 356 · prototype

```
UE::Trace::FTraceWriterFieldData::FTraceWriterFieldData()
```

Явное объявление · строки 356–356

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-972538"></a>

## UE::Trace::FTraceWriterFieldData::~FTraceWriterFieldData

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 357 · prototype

```
UE::Trace::FTraceWriterFieldData::~FTraceWriterFieldData()
```

[Разбор связанной реализации](symbols-0973.md#sym-972198)

<a id="sym-972539"></a>

## UE::Trace::FTraceWriterFieldData::GetData

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 359 · function

```
const void * UE::Trace::FTraceWriterFieldData::GetData() const
```

AST · строки 359–362

```
361 Возвращает Size <= MaxInlineDataSize ? &Data : Buffer
```

<a id="sym-972540"></a>

## UE::Trace::FTraceWriterFieldData::GetSize

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 363 · function

```
uint32 UE::Trace::FTraceWriterFieldData::GetSize() const
```

AST · строки 363–366

```
365 Возвращает Size
```

<a id="sym-972541"></a>

## UE::Trace::FTraceWriterFieldData::SetData

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 367 · prototype

```
UE_API void UE::Trace::FTraceWriterFieldData::SetData(const void * InData,uint32 InDataSize)
```

[Разбор связанной реализации](symbols-0973.md#sym-972199)

<a id="sym-972542"></a>

## UE::Trace::FTraceWriterEventBuilder::FTraceWriterEventBuilder

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 388 · function

```
UE::Trace::FTraceWriterEventBuilder::FTraceWriterEventBuilder(FTraceWriter & InWriter,const FTraceWriterEventInfo & InEventInfo)
```

AST · строки 388–396

```
389 Инициализирует — : Writer(InWriter) , EventInfo(InEventInfo)
392 Если (InEventInfo.GetNumFields() > 0)
394   Вызывает Fields.AddDefaulted(InEventInfo.GetNumFields())
```

<a id="sym-972543"></a>

## UE::Trace::FTraceWriterEventBuilder::~FTraceWriterEventBuilder

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 398 · prototype

```
UE::Trace::FTraceWriterEventBuilder::~FTraceWriterEventBuilder()
```

[Разбор связанной реализации](symbols-0973.md#sym-972200)

<a id="sym-972544"></a>

## UE::Trace::FTraceWriterEventBuilder::GetEventInfo

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 401 · function

```
const FTraceWriterEventInfo & UE::Trace::FTraceWriterEventBuilder::GetEventInfo() const
```

Границы Ctags · строки 401–404

```
403 Возвращает EventInfo
```

<a id="sym-972545"></a>

## UE::Trace::FTraceWriterEventBuilder::Field

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 410 · prototype

```
UE_API FTraceWriterEventBuilder & UE::Trace::FTraceWriterEventBuilder::Field(uint32 Index,const void * Data,uint32 DataSize)
```

[Разбор связанной реализации](symbols-0973.md#sym-972201)

<a id="sym-972546"></a>

## UE::Trace::FTraceWriterEventBuilder::Field

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 412 · function

```
FTraceWriterEventBuilder & UE::Trace::FTraceWriterEventBuilder::Field(FAnsiStringView Name,const void * Data,uint32 DataSize)
```

Границы Ctags · строки 412–415

```
414 Возвращает Field(EventInfo.GetFieldIndex(Name), Data, DataSize)
```

<a id="sym-972547"></a>

## UE::Trace::FTraceWriterEventBuilder::Field

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 418 · function

```
FTraceWriterEventBuilder & UE::Trace::FTraceWriterEventBuilder::Field(uint32 Index,TConstArrayView<T> ArrayView)
```

Границы Ctags · строки 418–421

```
420 Возвращает Field(Index, ArrayView.GetData(), ArrayView.Num() * sizeof(T))
```

<a id="sym-972548"></a>

## UE::Trace::FTraceWriterEventBuilder::Field

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 424 · function

```
FTraceWriterEventBuilder & UE::Trace::FTraceWriterEventBuilder::Field(uint32 Index,TArrayView<T> ArrayView)
```

Границы Ctags · строки 424–427

```
426 Возвращает Field(Index, ArrayView.GetData(), ArrayView.Num() * sizeof(T))
```

<a id="sym-972549"></a>

## UE::Trace::FTraceWriterEventBuilder::Field

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 439 · function

```
FTraceWriterEventBuilder & UE::Trace::FTraceWriterEventBuilder::Field(uint32 Index,T Value)
```

Границы Ctags · строки 439–447

```
441 Объявляет — constexpr ETraceWriterFieldType FieldType = FTraceWriterFieldTypeResolver::GetType<T>();
442 Если (CheckValidPodField(Index, FieldType, sizeof(T)))
444   Вызывает Fields[Index].SetData(&Value, sizeof(T))
446 Возвращает *this
```

<a id="sym-972550"></a>

## UE::Trace::FTraceWriterEventBuilder::Field

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 452 · function

```
FTraceWriterEventBuilder & UE::Trace::FTraceWriterEventBuilder::Field(uint32 Index,const void * Value)
```

Границы Ctags · строки 452–459

```
454 Если (CheckValidPodField(Index, ETraceWriterFieldType::Pointer, sizeof(void*)))
456   Вызывает Fields[Index].SetData(&Value, sizeof(void*))
458 Возвращает *this
```

<a id="sym-972551"></a>

## UE::Trace::FTraceWriterEventBuilder::Field

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 461 · function

```
FTraceWriterEventBuilder & UE::Trace::FTraceWriterEventBuilder::Field(FAnsiStringView Name,const void * Value)
```

Границы Ctags · строки 461–464

```
463 Возвращает Field(EventInfo.GetFieldIndex(Name), Value)
```

<a id="sym-972552"></a>

## UE::Trace::FTraceWriterEventBuilder::Field

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 466 · function

```
FTraceWriterEventBuilder & UE::Trace::FTraceWriterEventBuilder::Field(uint32 Index,void * Value)
```

Границы Ctags · строки 466–473

```
468 Если (CheckValidPodField(Index, ETraceWriterFieldType::Pointer, sizeof(void*)))
470   Вызывает Fields[Index].SetData(&Value, sizeof(void*))
472 Возвращает *this
```

<a id="sym-972553"></a>

## UE::Trace::FTraceWriterEventBuilder::Field

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 475 · function

```
FTraceWriterEventBuilder & UE::Trace::FTraceWriterEventBuilder::Field(FAnsiStringView Name,void * Value)
```

Границы Ctags · строки 475–478

```
477 Возвращает Field(EventInfo.GetFieldIndex(Name), Value)
```

<a id="sym-972554"></a>

## UE::Trace::FTraceWriterEventBuilder::Field

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 483 · function

```
FTraceWriterEventBuilder & UE::Trace::FTraceWriterEventBuilder::Field(uint32 Index,UE::Trace::FEventRef8 Value)
```

Границы Ctags · строки 483–490

```
485 Если (CheckValidPodField(Index, ETraceWriterFieldType::Reference8, 1))
487   Вызывает Fields[Index].SetData(&Value.Id, 1)
489 Возвращает *this
```

<a id="sym-972555"></a>

## UE::Trace::FTraceWriterEventBuilder::Field

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 492 · function

```
FTraceWriterEventBuilder & UE::Trace::FTraceWriterEventBuilder::Field(uint32 Index,UE::Trace::FEventRef16 Value)
```

Границы Ctags · строки 492–499

```
494 Если (CheckValidPodField(Index, ETraceWriterFieldType::Reference16, 2))
496   Вызывает Fields[Index].SetData(&Value.Id, 2)
498 Возвращает *this
```

<a id="sym-972556"></a>

## UE::Trace::FTraceWriterEventBuilder::Field

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 501 · function

```
FTraceWriterEventBuilder & UE::Trace::FTraceWriterEventBuilder::Field(uint32 Index,UE::Trace::FEventRef32 Value)
```

Границы Ctags · строки 501–508

```
503 Если (CheckValidPodField(Index, ETraceWriterFieldType::Reference32, 4))
505   Вызывает Fields[Index].SetData(&Value.Id, 4)
507 Возвращает *this
```

<a id="sym-972557"></a>

## UE::Trace::FTraceWriterEventBuilder::Field

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 510 · function

```
FTraceWriterEventBuilder & UE::Trace::FTraceWriterEventBuilder::Field(uint32 Index,UE::Trace::FEventRef64 Value)
```

Границы Ctags · строки 510–517

```
512 Если (CheckValidPodField(Index, ETraceWriterFieldType::Reference64, 8))
514   Вызывает Fields[Index].SetData(&Value.Id, 8)
516 Возвращает *this
```

<a id="sym-972558"></a>

## UE::Trace::FTraceWriterEventBuilder::Field

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 524 · function

```
FTraceWriterEventBuilder & UE::Trace::FTraceWriterEventBuilder::Field(uint32 Index,FAnsiStringView Value UE_LIFETIMEBOUND)
```

Границы Ctags · строки 524–531

```
526 Если (CheckValidExactFieldType(Index, ETraceWriterFieldType::AnsiString))
528   Вызывает SetField(Index, (const void*)Value.GetData(), (uint32)Value.NumBytes())
530 Возвращает *this
```

<a id="sym-972559"></a>

## UE::Trace::FTraceWriterEventBuilder::Field

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 535 · function

```
FTraceWriterEventBuilder & UE::Trace::FTraceWriterEventBuilder::Field(uint32 Index,const ANSICHAR * InData UE_LIFETIMEBOUND)
```

Границы Ctags · строки 535–538

```
537 Возвращает Field(Index, FAnsiStringView(InData))
```

<a id="sym-972560"></a>

## UE::Trace::FTraceWriterEventBuilder::Field

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 542 · function

```
FTraceWriterEventBuilder & UE::Trace::FTraceWriterEventBuilder::Field(uint32 Index,const FAnsiString & Value UE_LIFETIMEBOUND)
```

Границы Ctags · строки 542–545

```
544 Возвращает Field(Index, FAnsiStringView(Value))
```

<a id="sym-972561"></a>

## UE::Trace::FTraceWriterEventBuilder::Field

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 552 · function

```
FTraceWriterEventBuilder & UE::Trace::FTraceWriterEventBuilder::Field(uint32 Index,const FStringView Value UE_LIFETIMEBOUND)
```

Границы Ctags · строки 552–559

```
554 Если (CheckValidExactFieldType(Index, ETraceWriterFieldType::WideString))
556   Вызывает SetField(Index, Value.GetData(), (uint32)Value.NumBytes())
558 Возвращает *this
```

<a id="sym-972562"></a>

## UE::Trace::FTraceWriterEventBuilder::Field

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 563 · function

```
FTraceWriterEventBuilder & UE::Trace::FTraceWriterEventBuilder::Field(uint32 Index,const TCHAR * Value UE_LIFETIMEBOUND)
```

Границы Ctags · строки 563–566

```
565 Возвращает Field(Index, FStringView(Value))
```

<a id="sym-972563"></a>

## UE::Trace::FTraceWriterEventBuilder::Field

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 570 · function

```
FTraceWriterEventBuilder & UE::Trace::FTraceWriterEventBuilder::Field(uint32 Index,const FString & Value UE_LIFETIMEBOUND)
```

Границы Ctags · строки 570–573

```
572 Возвращает Field(Index, FStringView(Value))
```

<a id="sym-972564"></a>

## UE::Trace::FTraceWriterEventBuilder::Field

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 579 · function

```
FTraceWriterEventBuilder & UE::Trace::FTraceWriterEventBuilder::Field(FAnsiStringView Name,T Value)
```

Границы Ctags · строки 579–582

```
581 Возвращает Field(EventInfo.GetFieldIndex(Name), Value)
```

<a id="sym-972565"></a>

## UE::Trace::FTraceWriterEventBuilder::End

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 586 · prototype

```
UE_API void UE::Trace::FTraceWriterEventBuilder::End()
```

[Разбор связанной реализации](symbols-0973.md#sym-972205)

<a id="sym-972566"></a>

## UE::Trace::FTraceWriterEventBuilder::SetErrorInvalidFieldIndex

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 589 · prototype

```
void UE::Trace::FTraceWriterEventBuilder::SetErrorInvalidFieldIndex(uint32 Index)
```

[Разбор связанной реализации](symbols-0973.md#sym-972206)

<a id="sym-972567"></a>

## UE::Trace::FTraceWriterEventBuilder::SetErrorInvalidFieldType

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 590 · prototype

```
void UE::Trace::FTraceWriterEventBuilder::SetErrorInvalidFieldType(uint32 Index)
```

[Разбор связанной реализации](symbols-0973.md#sym-972207)

<a id="sym-972568"></a>

## UE::Trace::FTraceWriterEventBuilder::SetErrorInvalidFieldData

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 591 · prototype

```
void UE::Trace::FTraceWriterEventBuilder::SetErrorInvalidFieldData(uint32 Index)
```

[Разбор связанной реализации](symbols-0973.md#sym-972208)

<a id="sym-972569"></a>

## UE::Trace::FTraceWriterEventBuilder::CheckValidPodField

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 593 · prototype

```
UE_API bool UE::Trace::FTraceWriterEventBuilder::CheckValidPodField(uint32 Index,ETraceWriterFieldType FieldType,uint32 Size)
```

[Разбор связанной реализации](symbols-0973.md#sym-972202)

<a id="sym-972570"></a>

## UE::Trace::FTraceWriterEventBuilder::CheckValidExactFieldType

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 594 · prototype

```
UE_API bool UE::Trace::FTraceWriterEventBuilder::CheckValidExactFieldType(uint32 Index,ETraceWriterFieldType FieldType)
```

[Разбор связанной реализации](symbols-0973.md#sym-972203)

<a id="sym-972571"></a>

## UE::Trace::FTraceWriterEventBuilder::SetField

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 595 · prototype

```
UE_API void UE::Trace::FTraceWriterEventBuilder::SetField(uint32 Index,const void * Data,uint32 DataSize)
```

[Разбор связанной реализации](symbols-0973.md#sym-972204)

<a id="sym-972572"></a>

## UE::Trace::ENUM_CLASS_FLAGS

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 615 · prototype

```
UE::Trace::ENUM_CLASS_FLAGS(ETraceWriterBeginOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-972573"></a>

## UE::Trace::FTraceWriter::FTraceWriter

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 632 · prototype

```
UE_API UE::Trace::FTraceWriter::FTraceWriter(IOutDataStream & InStream)
```

[Разбор связанной реализации](symbols-0973.md#sym-972209)

<a id="sym-972574"></a>

## UE::Trace::FTraceWriter::~FTraceWriter

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 633 · prototype

```
UE_API UE::Trace::FTraceWriter::~FTraceWriter()
```

[Разбор связанной реализации](symbols-0973.md#sym-972210)

<a id="sym-972575"></a>

## UE::Trace::FTraceWriter::FTraceWriter

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 635 · prototype

```
UE::Trace::FTraceWriter::FTraceWriter(const FTraceWriter &)
```

Явное объявление · строки 635–635

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-972576"></a>

## UE::Trace::FTraceWriter::operator =

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 636 · prototype

```
FTraceWriter & UE::Trace::FTraceWriter::operator =(const FTraceWriter &)
```

Явное объявление · строки 636–636

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-972577"></a>

## UE::Trace::FTraceWriter::GetTransportProtocolVersion

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 641 · prototype

```
UE_API UE::Trace::ETransport UE::Trace::FTraceWriter::GetTransportProtocolVersion() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972212)

Комментарий исходника

```
Returns the version of the transport protocol used by this trace writer.
```

<a id="sym-972578"></a>

## UE::Trace::FTraceWriter::GetTraceProtocolVersion

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 650 · prototype

```
UE_API uint8 UE::Trace::FTraceWriter::GetTraceProtocolVersion() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972213)

Комментарий исходника

```
Returns the version of the trace protocol used by this trace writer.
Currently this is Protocol 7.

\details
See UE::Trace::Protocol7::EProtocol::Id (Trace/Detail/Protocols/Protocol7.h).
```

<a id="sym-972579"></a>

## UE::Trace::FTraceWriter::Begin

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 658 · prototype

```
UE_API void UE::Trace::FTraceWriter::Begin(ETraceWriterBeginOptions Options=ETraceWriterBeginOptions::Default)
```

[Разбор связанной реализации](symbols-0973.md#sym-972215)

Комментарий исходника

```
Begins the trace stream.
Calls DeclareDefaultEvents() and WriteNewTraceEvent() depending on Options flags.

@param Options - Various toggle options to allow custom control of Begin() behavior
```

<a id="sym-972580"></a>

## UE::Trace::FTraceWriter::End

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 666 · prototype

```
UE_API void UE::Trace::FTraceWriter::End()
```

[Разбор связанной реализации](symbols-0973.md#sym-972216)

Комментарий исходника

```
Ends the trace stream.

\details
Calls Close() for the stream.
```

<a id="sym-972581"></a>

## UE::Trace::FTraceWriter::DeclareDefaultEvents

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 674 · prototype

```
UE_API void UE::Trace::FTraceWriter::DeclareDefaultEvents()
```

[Разбор связанной реализации](symbols-0973.md#sym-972217)

Комментарий исходника

```
Declares the default trace events.

\details
Declares: $Trace.* events
```

<a id="sym-972582"></a>

## UE::Trace::FTraceWriter::WriteNewTraceEvent

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 683 · prototype

```
UE_API void UE::Trace::FTraceWriter::WriteNewTraceEvent()
```

[Разбор связанной реализации](symbols-0973.md#sym-972218)

Комментарий исходника

```
Writes the $Trace.NewTrace event.
Changes the current thread to be the "Importants" thread.

\details
Writes: $Trace.NewTrace
```

<a id="sym-972583"></a>

## UE::Trace::FTraceWriter::RegisterThread

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 701 · prototype

```
UE_API uint32 UE::Trace::FTraceWriter::RegisterThread(FAnsiStringView ThreadName,uint32 SystemId=0,int32 SortHint=0,bool bShouldWriteThreadInfo=true)
```

[Разбор связанной реализации](symbols-0973.md#sym-972221)

Комментарий исходника

```
Registers a new trace thread.
If a thread with same name is already registered, this will just return the registered thread id.
If successfully registering a new thread and bShouldWriteThreadInfo is true, then this function
will call WriteThreadInfo() automatically.

@param ThreadName - The thread name
@param SystemId - The system thread id
@param SortHint - A hint for sorting priority
@param bShouldWriteThreadInfo - Wherever should write the $Trace.ThreadInfo or not

@returns the thread id for the new trace thread
```

<a id="sym-972584"></a>

## UE::Trace::FTraceWriter::RegisterCustomThread

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 715 · prototype

```
UE_API void UE::Trace::FTraceWriter::RegisterCustomThread(uint32 ThreadId,FAnsiStringView ThreadName,uint32 SystemId=0,int32 SortHint=0,bool bShouldWriteThreadInfo=true)
```

[Разбор связанной реализации](symbols-0973.md#sym-972223)

Комментарий исходника

```
Registers a trace thread with a known id.
If a thread with the specified id is already registered, this will fail.
If successfully registering a new thread and bShouldWriteThreadInfo is true, then this function
will call WriteThreadInfo() automatically.

@param ThreadId - The thread id
@param ThreadName - The thread name
@param SystemId - The system thread id
@param SortHint - A hint for sorting priority
@param bShouldWriteThreadInfo - Wherever should write the $Trace.ThreadInfo or not
```

<a id="sym-972585"></a>

## UE::Trace::FTraceWriter::GetThreadInfo

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 723 · function

```
const FTraceWriterThreadInfo * UE::Trace::FTraceWriter::GetThreadInfo(uint32 ThreadId)
```

AST · строки 723–726

```
725 Возвращает ThreadId < uint32(Threads.Num()) && Threads[ThreadId].Id != FTraceWriterThreadInfo::InvalidThreadId ? &Threads[ThreadId] : nullptr
```

<a id="sym-972586"></a>

## UE::Trace::FTraceWriter::WriteThreadInfo

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 737 · prototype

```
UE_API void UE::Trace::FTraceWriter::WriteThreadInfo(uint32 ThreadId)
```

[Разбор связанной реализации](symbols-0973.md#sym-972224)

Комментарий исходника

```
Writes the $Trace.ThreadInfo event for a registered thread, identified by id.
Changes the current thread to be the "Importants" thread.

\details
Writes: $Trace.ThreadInfo

@param ThreadId - The thread id
```

<a id="sym-972587"></a>

## UE::Trace::FTraceWriter::WriteThreadInfo

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 751 · prototype

```
UE_API void UE::Trace::FTraceWriter::WriteThreadInfo(uint32 ThreadId,FAnsiStringView ThreadName,uint32 SystemId=0,int32 SortHint=0)
```

[Разбор связанной реализации](symbols-0973.md#sym-972225)

Комментарий исходника

```
Writes the $Trace.ThreadInfo event.
Changes the current thread to be the "Importants" thread.

\details
Writes: $Trace.ThreadInfo

@param ThreadId - The thread id
@param ThreadName - The thread name
@param SystemId - The system thread id
@param SortHint - A hint for sorting priority
```

<a id="sym-972588"></a>

## UE::Trace::FTraceWriter::SetCurrentThread

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 758 · prototype

```
UE_API void UE::Trace::FTraceWriter::SetCurrentThread(uint32 ThreadId)
```

[Разбор связанной реализации](symbols-0973.md#sym-972226)

Комментарий исходника

```
Sets the current thread id.

@param ThreadId - The thread id.
```

<a id="sym-972589"></a>

## UE::Trace::FTraceWriter::SetCurrentThreadEvents

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 763 · function

```
void UE::Trace::FTraceWriter::SetCurrentThreadEvents()
```

AST · строки 763–763

```
763 Вызывает SetCurrentThread(static_cast<uint32>(ETransportTid::Events))
```

<a id="sym-972590"></a>

## UE::Trace::FTraceWriter::SetCurrentThreadImportants

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 768 · function

```
void UE::Trace::FTraceWriter::SetCurrentThreadImportants()
```

AST · строки 768–768

```
768 Вызывает SetCurrentThread(static_cast<uint32>(ETransportTid::Importants))
```

<a id="sym-972591"></a>

## UE::Trace::FTraceWriter::GetCurrentThread

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 775 · function

```
uint32 UE::Trace::FTraceWriter::GetCurrentThread() const
```

AST · строки 775–775

```
775 Возвращает CurrentThreadId
```

<a id="sym-972592"></a>

## UE::Trace::FTraceWriter::WriteThreadTimingEvent

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 782 · prototype

```
UE_API void UE::Trace::FTraceWriter::WriteThreadTimingEvent(uint64 BaseTimestamp)
```

[Разбор связанной реализации](symbols-0973.md#sym-972227)

Комментарий исходника

```
Writes a $Trace.ThreadTiming event for the current thread.

@param BaseTimestamp - The base timestamp [ticks]
```

<a id="sym-972593"></a>

## UE::Trace::FTraceWriter::WriteThreadGroupBeginEvent

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 793 · prototype

```
UE_API void UE::Trace::FTraceWriter::WriteThreadGroupBeginEvent(FAnsiStringView GroupName)
```

[Разбор связанной реализации](symbols-0973.md#sym-972228)

Комментарий исходника

```
Writes a $Trace.ThreadGroupBegin event.
Changes the current thread to be the "Importants" thread.

\details
Writes: $Trace.ThreadGroupBegin

@param GroupName - The group name
```

<a id="sym-972594"></a>

## UE::Trace::FTraceWriter::WriteThreadGroupEndEvent

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 802 · prototype

```
UE_API void UE::Trace::FTraceWriter::WriteThreadGroupEndEvent()
```

[Разбор связанной реализации](symbols-0973.md#sym-972229)

Комментарий исходника

```
Writes a $Trace.ThreadGroupEnd event.
Changes the current thread to be the "Importants" thread.

\details
Writes: $Trace.ThreadGroupEnd
```

<a id="sym-972595"></a>

## UE::Trace::FTraceWriter::GetEventInfo

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 812 · function

```
const FTraceWriterEventInfo * UE::Trace::FTraceWriter::GetEventInfo(uint32 EventId) const
```

AST · строки 812–815

```
814 Возвращает EventId < uint32(EventInfos.Num()) ? EventInfos[EventId] : nullptr
```

<a id="sym-972596"></a>

## UE::Trace::FTraceWriter::FindEvent

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 824 · prototype

```
UE_API const FTraceWriterEventInfo * UE::Trace::FTraceWriter::FindEvent(FAnsiStringView LoggerName,FAnsiStringView EventName) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972230)

Комментарий исходника

```
Gets the info for an event identified by logger and event names.

@param LoggerName - The logger name
@param Name - The event name
@returns a pointer to the event info or nullptr if the event is not found.
```

<a id="sym-972597"></a>

## UE::Trace::FTraceWriter::DeclareEvent

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 842 · prototype

```
UE_API FTraceWriterEventDeclarationBuilder & UE::Trace::FTraceWriter::DeclareEvent(FAnsiStringView LoggerName,FAnsiStringView Name,ETraceWriterEventFlags Flags=ETraceWriterEventFlags::None)
```

[Разбор связанной реализации](symbols-0973.md#sym-972231)

Комментарий исходника

```
Declares a new trace event.
The End() call for the returned builder will change the current thread to be the "Events" thread.

\details
Declares: the new trace event
Writes: $Trace.NewEvent

@param LoggerName - The logger name
@param Name - The event name
@param Flags - The event flags (Important, NoSync, etc.)
@returns an event declaration builder object (FTraceWriterEventDeclarationBuilder);
         The builder object is used to further declare the event fields.
         User needs to call the builder's End() to complete the event declaration
         and to get the event id for the newly declared event.
```

<a id="sym-972598"></a>

## UE::Trace::FTraceWriter::DeclareDiagnosticsSession2Event

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 851 · prototype

```
UE_API uint32 UE::Trace::FTraceWriter::DeclareDiagnosticsSession2Event()
```

[Разбор связанной реализации](symbols-0973.md#sym-972219)

Комментарий исходника

```
Declares the Diagnostics.Session2 event.

\details
Declares: Diagnostics.Session2 event
Writes: $Trace.NewEvent
```

<a id="sym-972599"></a>

## UE::Trace::FTraceWriter::WriteEvent

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 861 · prototype

```
UE_API FTraceWriterEventBuilder & UE::Trace::FTraceWriter::WriteEvent(uint32 EventId)
```

[Разбор связанной реализации](symbols-0973.md#sym-972235)

Комментарий исходника

```
Writes the specified event, on the current thread.

@param EventId - The event id, one returned by DeclareEvent().[...].End()
@returns an event builder object (FTraceWriterEventBuilder);
         The builder object is used to further set values for each event field.
         User needs to call the builder's End() to complete the event.
```

<a id="sym-972600"></a>

## UE::Trace::FTraceWriter::WriteEnterScopeEvent

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 869 · prototype

```
UE_API void UE::Trace::FTraceWriter::WriteEnterScopeEvent()
```

[Разбор связанной реализации](symbols-0973.md#sym-972240)

Комментарий исходника

```
Writes the EnterScope event, on the current thread.
```

<a id="sym-972601"></a>

## UE::Trace::FTraceWriter::WriteLeaveScopeEvent

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 873 · prototype

```
UE_API void UE::Trace::FTraceWriter::WriteLeaveScopeEvent()
```

[Разбор связанной реализации](symbols-0973.md#sym-972241)

Комментарий исходника

```
Writes the LeaveScope event, on the current thread.
```

<a id="sym-972602"></a>

## UE::Trace::FTraceWriter::WriteStampedEnterScopeEvent

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 880 · prototype

```
UE_API void UE::Trace::FTraceWriter::WriteStampedEnterScopeEvent(uint64 Timestamp)
```

[Разбор связанной реализации](symbols-0973.md#sym-972242)

Комментарий исходника

```
Writes the EnterScope_TB event, on the current thread, using the specified timestamp.

@param Timestamp - The current session time (i.e. one returned by GetTime()).
```

<a id="sym-972603"></a>

## UE::Trace::FTraceWriter::WriteStampedLeaveScopeEvent

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 887 · prototype

```
UE_API void UE::Trace::FTraceWriter::WriteStampedLeaveScopeEvent(uint64 Timestamp)
```

[Разбор связанной реализации](symbols-0973.md#sym-972243)

Комментарий исходника

```
Writes the LeaveScope_TB event, on the current thread, using the specified timestamp.

@param Timestamp - The current session time (i.e. one returned by GetTime()).
```

<a id="sym-972604"></a>

## UE::Trace::FTraceWriter::ConvertEventFlags

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 892 · function

```
ETraceWriterEventFlags UE::Trace::FTraceWriter::ConvertEventFlags(UE::Trace::IAnalyzer::EEventFlags Flags)
```

AST · строки 892–899

```
894 Операция — static_assert((uint8)UE::Trace::IAnalyzer::EEventFlags::None == (uint8)ETraceWriterEventFlags::None, "");
895 Операция — static_assert((uint8)UE::Trace::IAnalyzer::EEventFlags::Important == (uint8)ETraceWriterEventFlags::Important, "");
896 Операция — static_assert((uint8)UE::Trace::IAnalyzer::EEventFlags::MaybeHasAux == (uint8)ETraceWriterEventFlags::MaybeHasAux, "");
897 Операция — static_assert((uint8)UE::Trace::IAnalyzer::EEventFlags::Definition == (uint8)ETraceWriterEventFlags::Definition, "");
898 Возвращает static_cast<ETraceWriterEventFlags>(Flags)
```

<a id="sym-972605"></a>

## UE::Trace::FTraceWriter::GetProtocolEventFlags

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 901 · function

```
uint8 UE::Trace::FTraceWriter::GetProtocolEventFlags(ETraceWriterEventFlags Flags)
```

AST · строки 901–909

```
903 Объявляет — using namespace UE::Trace::Protocol7;
904 Операция — static_assert((uint8)ETraceWriterEventFlags::None == (uint8)EEventFlags::None, "");
905 Операция — static_assert((uint8)ETraceWriterEventFlags::Important == (uint8)EEventFlags::Important, "");
906 Операция — static_assert((uint8)ETraceWriterEventFlags::MaybeHasAux == (uint8)EEventFlags::MaybeHasAux, "");
907 Операция — static_assert((uint8)ETraceWriterEventFlags::Definition == (uint8)EEventFlags::Definition, "");
908 Возвращает static_cast<uint8>(Flags)
```

<a id="sym-972606"></a>

## UE::Trace::FTraceWriter::GetByteSizeForFieldType

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 914 · prototype

```
UE_API uint16 UE::Trace::FTraceWriter::GetByteSizeForFieldType(ETraceWriterFieldType Type)
```

[Разбор связанной реализации](symbols-0973.md#sym-972246)

<a id="sym-972607"></a>

## UE::Trace::FTraceWriter::IsArrayFieldType

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 916 · function

```
bool UE::Trace::FTraceWriter::IsArrayFieldType(ETraceWriterFieldType Type)
```

Возвращает результат EnumHasAnyFlags с аргументами Type, ETraceWriterFieldType::ArrayFlag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 916–919

```
918 Возвращает EnumHasAnyFlags(Type, ETraceWriterFieldType::ArrayFlag)
```

<a id="sym-972608"></a>

## UE::Trace::FTraceWriter::IsSignedFieldType

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 920 · function

```
bool UE::Trace::FTraceWriter::IsSignedFieldType(ETraceWriterFieldType Type)
```

AST · строки 920–923

```
922 Возвращает (uint32)Type >= (uint32)ETraceWriterFieldType::Int8 && (uint32)Type <= (uint32)ETraceWriterFieldType::Float64
```

<a id="sym-972609"></a>

## UE::Trace::FTraceWriter::IsReferenceFieldType

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 924 · function

```
bool UE::Trace::FTraceWriter::IsReferenceFieldType(ETraceWriterFieldType Type)
```

Возвращает результат EnumHasAnyFlags с аргументами Type, ETraceWriterFieldType::ReferenceFlag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 924–927

```
926 Возвращает EnumHasAnyFlags(Type, ETraceWriterFieldType::ReferenceFlag)
```

<a id="sym-972610"></a>

## UE::Trace::FTraceWriter::IsDefinitionIdFieldType

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 928 · function

```
bool UE::Trace::FTraceWriter::IsDefinitionIdFieldType(ETraceWriterFieldType Type)
```

Возвращает результат EnumHasAnyFlags с аргументами Type, ETraceWriterFieldType::DefinitionIdFlag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 928–931

```
930 Возвращает EnumHasAnyFlags(Type, ETraceWriterFieldType::DefinitionIdFlag)
```

<a id="sym-972611"></a>

## UE::Trace::FTraceWriter::GetProtocolFieldFamily

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 933 · prototype

```
UE_API uint8 UE::Trace::FTraceWriter::GetProtocolFieldFamily(ETraceWriterFieldType Type)
```

[Разбор связанной реализации](symbols-0973.md#sym-972247)

<a id="sym-972612"></a>

## UE::Trace::FTraceWriter::GetProtocolFieldType

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 934 · prototype

```
UE_API uint8 UE::Trace::FTraceWriter::GetProtocolFieldType(ETraceWriterFieldType Type)
```

[Разбор связанной реализации](symbols-0973.md#sym-972248)

<a id="sym-972613"></a>

## UE::Trace::FTraceWriter::ConvertFieldType

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 936 · prototype

```
UE_API ETraceWriterFieldType UE::Trace::FTraceWriter::ConvertFieldType(const UE::Trace::IAnalyzer::FEventFieldInfo & FieldInfo)
```

[Разбор связанной реализации](symbols-0973.md#sym-972249)

<a id="sym-972614"></a>

## UE::Trace::FTraceWriter::SetCustomClock

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 950 · function

```
void UE::Trace::FTraceWriter::SetCustomClock(uint64 InTimeFrequency,TFunction<uint64 ()> InTimeGetter,uint64 InStartTime,double InStartTimeSinceEpoch)
```

AST · строки 950–957

```
952 Записывает в CycleFrequency значение InTimeFrequency
953 Записывает в TimeGetter значение InTimeGetter
954 Записывает в StartCycle значение InStartTime
955 Записывает в StartTimeSinceEpoch значение InStartTimeSinceEpoch
956 Записывает в bUseCustomClock значение true
```

<a id="sym-972615"></a>

## UE::Trace::FTraceWriter::GetTimeFrequency

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 964 · function

```
uint64 UE::Trace::FTraceWriter::GetTimeFrequency() const
```

AST · строки 964–967

```
966 Возвращает CycleFrequency
```

<a id="sym-972616"></a>

## UE::Trace::FTraceWriter::GetStartTime

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 974 · function

```
uint64 UE::Trace::FTraceWriter::GetStartTime() const
```

AST · строки 974–977

```
976 Возвращает StartCycle
```

<a id="sym-972617"></a>

## UE::Trace::FTraceWriter::GetStartTimeSinceEpoch

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 984 · function

```
double UE::Trace::FTraceWriter::GetStartTimeSinceEpoch() const
```

AST · строки 984–987

```
986 Возвращает StartTimeSinceEpoch
```

<a id="sym-972618"></a>

## UE::Trace::FTraceWriter::GetTime

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 994 · function

```
UE_API uint64 UE::Trace::FTraceWriter::GetTime() const
```

Возвращает результат TimeGetter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 994–997

```
996 Возвращает TimeGetter()
```

<a id="sym-972619"></a>

## UE::Trace::FTraceWriter::GetTimeSinceEpoch

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 1004 · function

```
double UE::Trace::FTraceWriter::GetTimeSinceEpoch() const
```

AST · строки 1004–1008

```
1006 Объявляет — const uint64 RelativeTime = GetTime() - StartCycle;
1007 Возвращает StartTimeSinceEpoch + double(RelativeTime) / double(CycleFrequency)
```

<a id="sym-972620"></a>

## UE::Trace::FTraceWriter::GetLastError

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 1016 · prototype

```
UE_API const FString & UE::Trace::FTraceWriter::GetLastError() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972258)

Комментарий исходника

```
Returns the last error message from the stack. Returns an empty string if there was no error.
Continuing to call GetLastError() will extract the previous emitted error until the stack is empty.
```

<a id="sym-972621"></a>

## UE::Trace::FTraceWriter::ClearErrors

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 1021 · function

```
void UE::Trace::FTraceWriter::ClearErrors()
```

Передаёт управление Errors.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1021–1021

```
1021 Вызывает Errors.Reset()
```

<a id="sym-972622"></a>

## UE::Trace::FTraceWriter::IsSafeModeEnabled

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 1026 · function

```
bool UE::Trace::FTraceWriter::IsSafeModeEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1026–1026

```
1026 Возвращает true
```

<a id="sym-972623"></a>

## UE::Trace::FTraceWriter::Reset

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 1029 · prototype

```
void UE::Trace::FTraceWriter::Reset()
```

[Разбор связанной реализации](symbols-0973.md#sym-972211)

<a id="sym-972624"></a>

## UE::Trace::FTraceWriter::GenerateGuid

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 1030 · prototype

```
void UE::Trace::FTraceWriter::GenerateGuid(FTraceGuid * OutGuid)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 353](symbols-0973.md#sym-972209)

<a id="sym-972625"></a>

## UE::Trace::FTraceWriter::GetOrDeclareUnknownEventId

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 1031 · prototype

```
uint32 UE::Trace::FTraceWriter::GetOrDeclareUnknownEventId()
```

[Разбор связанной реализации](symbols-0973.md#sym-972220)

<a id="sym-972626"></a>

## UE::Trace::FTraceWriter::WriteEventDeclaration

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 1033 · prototype

```
void UE::Trace::FTraceWriter::WriteEventDeclaration(const FTraceWriterEventDeclarationBuilder & Builder)
```

[Разбор связанной реализации](symbols-0973.md#sym-972232)

<a id="sym-972627"></a>

## UE::Trace::FTraceWriter::WriteEventDeclaration

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 1034 · prototype

```
void UE::Trace::FTraceWriter::WriteEventDeclaration(const FTraceWriterEventInfo & EventInfo)
```

[Разбор связанной реализации](symbols-0973.md#sym-972233)

<a id="sym-972628"></a>

## UE::Trace::FTraceWriter::WriteEvent

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 1035 · prototype

```
void UE::Trace::FTraceWriter::WriteEvent(const FTraceWriterEventBuilder & Builder)
```

[Разбор связанной реализации](symbols-0973.md#sym-972236)

<a id="sym-972629"></a>

## UE::Trace::FTraceWriter::WriteEvent

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 1036 · prototype

```
void UE::Trace::FTraceWriter::WriteEvent(const FTraceWriterEventBuilder & Builder,const FTraceWriterEventInfo & EventInfo)
```

[Разбор связанной реализации](symbols-0973.md#sym-972237)

<a id="sym-972630"></a>

## UE::Trace::FTraceWriter::WriteAuxData

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 1037 · prototype

```
void UE::Trace::FTraceWriter::WriteAuxData(uint32 Index,const void * Data,uint32 Size,bool bIsImportant)
```

[Разбор связанной реализации](symbols-0973.md#sym-972238)

<a id="sym-972631"></a>

## UE::Trace::FTraceWriter::WriteAuxDataSegment

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 1038 · prototype

```
void UE::Trace::FTraceWriter::WriteAuxDataSegment(uint32 Index,const void * SegmentData,uint32 SegmentSize,bool bIsImportant)
```

[Разбор связанной реализации](symbols-0973.md#sym-972239)

<a id="sym-972632"></a>

## UE::Trace::FTraceWriter::WriteScopeEventPrivate

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 1040 · prototype

```
void UE::Trace::FTraceWriter::WriteScopeEventPrivate(uint8 Uid)
```

[Разбор связанной реализации](symbols-0973.md#sym-972244)

<a id="sym-972633"></a>

## UE::Trace::FTraceWriter::WriteStampedScopeEventPrivate

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 1041 · prototype

```
void UE::Trace::FTraceWriter::WriteStampedScopeEventPrivate(uint8 Uid,uint64 Timestamp)
```

[Разбор связанной реализации](symbols-0973.md#sym-972245)

<a id="sym-972634"></a>

## UE::Trace::FTraceWriter::GetBuffer

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 1043 · prototype

```
uint8 * UE::Trace::FTraceWriter::GetBuffer(uint32 RequiredDataSize)
```

[Разбор связанной реализации](symbols-0973.md#sym-972250)

<a id="sym-972635"></a>

## UE::Trace::FTraceWriter::AdvanceBuffer

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 1044 · prototype

```
void UE::Trace::FTraceWriter::AdvanceBuffer(uint32 DataSize)
```

[Разбор связанной реализации](symbols-0973.md#sym-972251)

<a id="sym-972636"></a>

## UE::Trace::FTraceWriter::BeginEvent

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 1045 · prototype

```
void UE::Trace::FTraceWriter::BeginEvent()
```

[Разбор связанной реализации](symbols-0973.md#sym-972252)

<a id="sym-972637"></a>

## UE::Trace::FTraceWriter::EndEvent

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 1046 · prototype

```
void UE::Trace::FTraceWriter::EndEvent()
```

[Разбор связанной реализации](symbols-0973.md#sym-972253)

<a id="sym-972638"></a>

## UE::Trace::FTraceWriter::WritePacket

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 1047 · prototype

```
void UE::Trace::FTraceWriter::WritePacket()
```

[Разбор связанной реализации](symbols-0973.md#sym-972254)

<a id="sym-972639"></a>

## UE::Trace::FTraceWriter::InitDefaultClock

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 1049 · prototype

```
void UE::Trace::FTraceWriter::InitDefaultClock()
```

[Разбор связанной реализации](symbols-0973.md#sym-972255)

<a id="sym-972640"></a>

## UE::Trace::FTraceWriter::SetError

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 1050 · prototype

```
void UE::Trace::FTraceWriter::SetError(FString && InError)
```

[Разбор связанной реализации](symbols-0973.md#sym-972257)

<a id="sym-972641"></a>

## UE::Trace::FTraceWriterEventFieldInfo::GetProtocolFieldFamily

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 1099 · function

```
uint8 UE::Trace::FTraceWriterEventFieldInfo::GetProtocolFieldFamily() const
```

Возвращает результат FTraceWriter::GetProtocolFieldFamily с аргументами Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1099–1102

```
1101 Возвращает FTraceWriter::GetProtocolFieldFamily(Type)
```

<a id="sym-972642"></a>

## UE::Trace::FTraceWriterEventFieldInfo::GetProtocolFieldType

Source/Developer/TraceAnalysis/Public/Trace/TraceWriter.h, строка 1106 · function

```
uint8 UE::Trace::FTraceWriterEventFieldInfo::GetProtocolFieldType() const
```

Возвращает результат FTraceWriter::GetProtocolFieldType с аргументами Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1106–1109

```
1108 Возвращает FTraceWriter::GetProtocolFieldType(Type)
```

<a id="sym-972643"></a>

## UE::Insights::FInsightsMenuBuilder::FInsightsMenuBuilder

Source/Developer/TraceInsights/Private/Insights/Common/InsightsMenuBuilder.cpp, строка 33 · function

```
UE::Insights::FInsightsMenuBuilder::FInsightsMenuBuilder()
```

Границы Ctags · строки 33–39

```
38 Пустое тело функции.
```

<a id="sym-972644"></a>

## UE::Insights::FInsightsMenuBuilder::GetInsightsToolsGroup

Source/Developer/TraceInsights/Private/Insights/Common/InsightsMenuBuilder.cpp, строка 43 · function

```
TSharedRef<FWorkspaceItem> UE::Insights::FInsightsMenuBuilder::GetInsightsToolsGroup()
```

AST · строки 43–50

```
45 Ветка препроцессора — #if !WITH_EDITOR
46   Возвращает InsightsToolsGroup
47   Ветка препроцессора — #else
48     Возвращает WorkspaceMenu::GetMenuStructure().GetDeveloperToolsProfilingCategory()
```

<a id="sym-972645"></a>

## UE::Insights::FInsightsMenuBuilder::GetWindowsGroup

Source/Developer/TraceInsights/Private/Insights/Common/InsightsMenuBuilder.cpp, строка 54 · function

```
TSharedRef<FWorkspaceItem> UE::Insights::FInsightsMenuBuilder::GetWindowsGroup()
```

AST · строки 54–61

```
56 Ветка препроцессора — #if !WITH_EDITOR
57   Возвращает WindowsGroup
58   Ветка препроцессора — #else
59     Возвращает WorkspaceMenu::GetMenuStructure().GetDeveloperToolsProfilingCategory()
```

<a id="sym-972646"></a>

## UE::Insights::FInsightsMenuBuilder::PopulateMenu

Source/Developer/TraceInsights/Private/Insights/Common/InsightsMenuBuilder.cpp, строка 65 · function

```
void UE::Insights::FInsightsMenuBuilder::PopulateMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 65–178

```
67 Ветка препроцессора — #if !WITH_EDITOR
68   Вызывает MenuBuilder.BeginSection("Insights")
70   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ImportTable", "Import Table..."), LOCTEXT("ImportTable_ToolTip", "Import CSV or TSV data from a file to an Insights Table."), FSlateIcon(FInsightsCoreStyle::GetStyleSetName(), "Icons.ImportTable"), FUIAction(FExecuteAction::CreateLambda([] { Insights::FTableImportTool::Get()->StartImportProcess(); })))
76   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DiffTables", "Diff Tables..."), LOCTEXT("DiffTables_Tooltip", "Opens two table files in diff mode."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.FolderOpen"), FUIAction(FExecuteAction::CreateLambda([] { Insights::FTableImportTool::Get()->StartDiffProcess(); })))
82   Вызывает MenuBuilder.AddSeparator()
84   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenUnrealInsightsFrontend", "Unreal Insights Frontend"), LOCTEXT("OpenUnrealInsightsFrontend_ToolTip", "Opens the Unreal Insights Frontend window."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "AppIcon.Small"), FUIAction(FExecuteAction::CreateLambda([] { FMiscUtils::OpenUnrealInsights(); })))
90   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("OpenTraceFile_SubMenu", "Open Trace File"), LOCTEXT("OpenTraceFile_SubMenu_Desc", "Starts analysis for a specified trace file."), FNewMenuDelegate::CreateSP(this, &FInsightsMenuBuilder::BuildOpenTraceFileSubMenu), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.FolderOpen") )
98   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenTraceControl", "Live Trace Control"), LOCTEXT("OpenTraceControl_ToolTip", "Opens the Trace Control window."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TraceControl"), FUIAction(FExecuteAction::CreateLambda([] { FInsightsManager::Get()->OpenTraceControlWindow(); })))
104   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoOpenLiveTrace", "Auto Open Live Trace"), LOCTEXT("AutoOpenLiveTrace_ToolTip", "If enabled, the analysis starts automatically for each new live trace session, replacing the current analysis session."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { FInsightsManager::Get()->ToggleAutoLoadLiveSession(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([]() -> bool { return FInsightsManager::Get()->IsAutoLoadLiveSessionEnabled(); }) ), NAME_None, EUserInterfaceActionType::ToggleButton)
116   Вызывает MenuBuilder.EndSection()
118   Вызывает FGlobalTabmanager::Get()->PopulateLocalTabSpawnerMenu(MenuBuilder)
120   Объявляет — static FName WidgetReflectorTabId("WidgetReflector");
121   Объявляет — bool bAllowDebugTools = FGlobalTabmanager::Get()->HasTabSpawner(WidgetReflectorTabId);
122   Если (bAllowDebugTools)
124     Вызывает MenuBuilder.BeginSection("WidgetTools")
125     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenWidgetReflector", "Widget Reflector"), LOCTEXT("OpenWidgetReflector_ToolTip", "Opens the Widget Reflector, a handy tool for diagnosing problems with live widgets."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "WidgetReflector.Icon"), FUIAction(FExecuteAction::CreateLambda([] { FGlobalTabmanager::Get()->TryInvokeTab(WidgetReflectorTabId); })))
130     Вызывает MenuBuilder.EndSection()
133   Ветка препроцессора — #if WITH_LIVE_CODING
134     Если (ILiveCodingModule* LiveCoding = FModuleManager::GetModulePtr<ILiveCodingModule>(LIVE_CODING_MODULE_NAME))
136       Вызывает MenuBuilder.BeginSection("Developer")
137       Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("LiveCodingCompile", "Live Coding Compile"), LOCTEXT("LiveCodingCompile_Tooltip", "Compiles the Unreal Insights code and patches this executable"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "WidgetReflector.Icon"), FUIAction( FExecuteAction::CreateLambda([]() { ILiveCodingModule& LiveCoding = FModuleManager::GetModuleChecked<ILiveCodingModule>(LIVE_CODING_MODULE_NAME); LiveCoding.Compile(); }), FCanExecuteAction::CreateLambda([]() -> bool { ILiveCodingModule* LiveCoding = FModuleManager::GetModulePtr<ILiveCodingModule>(LIVE_CODING_MODULE_NAME); return LiveCoding != nullptr && LiveCoding->IsEnabledForSession(); })) )
154       Вызывает MenuBuilder.EndSection()
158   Ветка препроцессора — #if !UE_BUILD_SHIPPING
161     Объявляет — FUIAction OpenStarshipSuiteAction;
162     Записывает в OpenStarshipSuiteAction.ExecuteAction значение FExecuteAction::CreateLambda([this]() { RestoreStarshipSuite(); })
167     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenStarshipSuite", "Starship Test Suite"), LOCTEXT("OpenStarshipSuite_ToolTip", "Opens the Starship UX test suite."), FSlateIcon(FInsightsCoreStyle::GetStyleSetName(), "Icons.Test"), OpenStarshipSuiteAction, NAME_None, EUserInterfaceActionType::Button )
```

<a id="sym-972647"></a>

## UE::Insights::FInsightsMenuBuilder::PopulateMenu::__anona937e7310102

Source/Developer/TraceInsights/Private/Insights/Common/InsightsMenuBuilder.cpp, строка 74 · function

```
UE::Insights::FInsightsMenuBuilder::PopulateMenu::__anona937e7310102
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — []
74 Вызывает Insights::FTableImportTool::Get()->StartImportProcess()
```

<a id="sym-972648"></a>

## UE::Insights::FInsightsMenuBuilder::PopulateMenu::__anona937e7310202

Source/Developer/TraceInsights/Private/Insights/Common/InsightsMenuBuilder.cpp, строка 80 · function

```
UE::Insights::FInsightsMenuBuilder::PopulateMenu::__anona937e7310202
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — []
80 Вызывает Insights::FTableImportTool::Get()->StartDiffProcess()
```

<a id="sym-972649"></a>

## UE::Insights::FInsightsMenuBuilder::PopulateMenu::__anona937e7310302

Source/Developer/TraceInsights/Private/Insights/Common/InsightsMenuBuilder.cpp, строка 88 · function

```
UE::Insights::FInsightsMenuBuilder::PopulateMenu::__anona937e7310302
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — []
88 Вызывает FMiscUtils::OpenUnrealInsights()
```

<a id="sym-972650"></a>

## UE::Insights::FInsightsMenuBuilder::PopulateMenu::__anona937e7310402

Source/Developer/TraceInsights/Private/Insights/Common/InsightsMenuBuilder.cpp, строка 102 · function

```
UE::Insights::FInsightsMenuBuilder::PopulateMenu::__anona937e7310402
```

Лямбда AST · строки 102–102

```
102 Захват лямбды — []
102 Вызывает FInsightsManager::Get()->OpenTraceControlWindow()
```

<a id="sym-972651"></a>

## UE::Insights::FInsightsMenuBuilder::PopulateMenu::__anona937e7310502

Source/Developer/TraceInsights/Private/Insights/Common/InsightsMenuBuilder.cpp, строка 109 · function

```
UE::Insights::FInsightsMenuBuilder::PopulateMenu::__anona937e7310502()
```

Лямбда AST · строки 109–109

```
109 Захват лямбды — []
109 Вызывает FInsightsManager::Get()->ToggleAutoLoadLiveSession()
```

<a id="sym-972652"></a>

## UE::Insights::FInsightsMenuBuilder::PopulateMenu::__anona937e7310602

Source/Developer/TraceInsights/Private/Insights/Common/InsightsMenuBuilder.cpp, строка 111 · function

```
bool UE::Insights::FInsightsMenuBuilder::PopulateMenu::__anona937e7310602()
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — []
111 Возвращает FInsightsManager::Get()->IsAutoLoadLiveSessionEnabled()
```

<a id="sym-972653"></a>

## UE::Insights::FInsightsMenuBuilder::PopulateMenu::__anona937e7310702

Source/Developer/TraceInsights/Private/Insights/Common/InsightsMenuBuilder.cpp, строка 129 · function

```
UE::Insights::FInsightsMenuBuilder::PopulateMenu::__anona937e7310702
```

Лямбда AST · строки 129–129

```
129 Захват лямбды — []
129 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(WidgetReflectorTabId)
```

<a id="sym-972654"></a>

## UE::Insights::FInsightsMenuBuilder::PopulateMenu::__anona937e7310802

Source/Developer/TraceInsights/Private/Insights/Common/InsightsMenuBuilder.cpp, строка 143 · function

```
UE::Insights::FInsightsMenuBuilder::PopulateMenu::__anona937e7310802()
```

Лямбда AST · строки 143–146

```
142 Захват лямбды — []
144 Объявляет — ILiveCodingModule& LiveCoding = FModuleManager::GetModuleChecked<ILiveCodingModule>(LIVE_CODING_MODULE_NAME);
145 Вызывает LiveCoding.Compile()
```

<a id="sym-972655"></a>

## UE::Insights::FInsightsMenuBuilder::PopulateMenu::__anona937e7310902

Source/Developer/TraceInsights/Private/Insights/Common/InsightsMenuBuilder.cpp, строка 148 · function

```
bool UE::Insights::FInsightsMenuBuilder::PopulateMenu::__anona937e7310902()
```

Лямбда AST · строки 148–151

```
147 Захват лямбды — []
149 Объявляет — ILiveCodingModule* LiveCoding = FModuleManager::GetModulePtr<ILiveCodingModule>(LIVE_CODING_MODULE_NAME);
150 Возвращает LiveCoding != nullptr && LiveCoding->IsEnabledForSession()
```

<a id="sym-972656"></a>

## UE::Insights::FInsightsMenuBuilder::PopulateMenu::__anona937e7310a02

Source/Developer/TraceInsights/Private/Insights/Common/InsightsMenuBuilder.cpp, строка 163 · function

```
UE::Insights::FInsightsMenuBuilder::PopulateMenu::__anona937e7310a02()
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — [this]
164 Вызывает RestoreStarshipSuite()
```

<a id="sym-972657"></a>

## UE::Insights::FInsightsMenuBuilder::BuildOpenTraceFileSubMenu

Source/Developer/TraceInsights/Private/Insights/Common/InsightsMenuBuilder.cpp, строка 182 · function

```
void UE::Insights::FInsightsMenuBuilder::BuildOpenTraceFileSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 182–195

```
184 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenTraceFile1", "Open in New Instance..."), LOCTEXT("OpenTraceFile1_ToolTip", "Starts analysis for a specified trace file, in a separate Unreal Insights instance."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.FolderOpen"), FUIAction(FExecuteAction::CreateLambda([] { FInsightsManager::Get()->OpenTraceFile(); })))
190 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenTraceFile2", "Open in Same Instance..."), LOCTEXT("OpenTraceFile2_ToolTip", "Starts analysis for a specified trace file, replacing the current analysis session."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.FolderOpen"), FUIAction(FExecuteAction::CreateLambda([] { FInsightsManager::Get()->LoadTraceFile(); })))
```

<a id="sym-972658"></a>

## UE::Insights::FInsightsMenuBuilder::BuildOpenTraceFileSubMenu::__anona937e7310b02

Source/Developer/TraceInsights/Private/Insights/Common/InsightsMenuBuilder.cpp, строка 188 · function

```
UE::Insights::FInsightsMenuBuilder::BuildOpenTraceFileSubMenu::__anona937e7310b02
```

Лямбда AST · строки 188–188

```
188 Захват лямбды — []
188 Вызывает FInsightsManager::Get()->OpenTraceFile()
```

<a id="sym-972659"></a>

## UE::Insights::FInsightsMenuBuilder::BuildOpenTraceFileSubMenu::__anona937e7310c02

Source/Developer/TraceInsights/Private/Insights/Common/InsightsMenuBuilder.cpp, строка 194 · function

```
UE::Insights::FInsightsMenuBuilder::BuildOpenTraceFileSubMenu::__anona937e7310c02
```

Лямбда AST · строки 194–194

```
194 Захват лямбды — []
194 Вызывает FInsightsManager::Get()->LoadTraceFile()
```

<a id="sym-972660"></a>

## UE::Insights::FInsightsMenuBuilder::AddMenuEntry

Source/Developer/TraceInsights/Private/Insights/Common/InsightsMenuBuilder.cpp, строка 199 · function

```
void UE::Insights::FInsightsMenuBuilder::AddMenuEntry(FMenuBuilder & InOutMenuBuilder,const FUIAction & InAction,const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTipText,const TAttribute<FText> & InKeybinding,const EUserInterfaceActionType InUserInterfaceActionType)
```

AST · строки 199–237

```
207 Вызывает InOutMenuBuilder.AddMenuEntry( InAction, SNew(SBox) .Padding(FMargin(0.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(2.0f, 0.0f)) .VAlign(VAlign_Center) .FillWidth(1.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Menu.Label") .Text(InLabel) ] + SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Menu.Keybinding") .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(InKeybinding) ] ], NAME_None, InToolTipText, InUserInterfaceActionType )
```

<a id="sym-972661"></a>

## UE::Insights::FInsightsMenuBuilder::FInsightsMenuBuilder

Source/Developer/TraceInsights/Private/Insights/Common/InsightsMenuBuilder.h, строка 20 · prototype

```
UE::Insights::FInsightsMenuBuilder::FInsightsMenuBuilder()
```

[Разбор связанной реализации](symbols-0973.md#sym-972643)

<a id="sym-972662"></a>

## UE::Insights::FInsightsMenuBuilder::GetInsightsToolsGroup

Source/Developer/TraceInsights/Private/Insights/Common/InsightsMenuBuilder.h, строка 22 · prototype

```
TSharedRef<FWorkspaceItem> UE::Insights::FInsightsMenuBuilder::GetInsightsToolsGroup()
```

[Разбор связанной реализации](symbols-0973.md#sym-972644)

<a id="sym-972663"></a>

## UE::Insights::FInsightsMenuBuilder::GetWindowsGroup

Source/Developer/TraceInsights/Private/Insights/Common/InsightsMenuBuilder.h, строка 23 · prototype

```
TSharedRef<FWorkspaceItem> UE::Insights::FInsightsMenuBuilder::GetWindowsGroup()
```

[Разбор связанной реализации](symbols-0973.md#sym-972645)

<a id="sym-972664"></a>

## UE::Insights::FInsightsMenuBuilder::PopulateMenu

Source/Developer/TraceInsights/Private/Insights/Common/InsightsMenuBuilder.h, строка 25 · prototype

```
void UE::Insights::FInsightsMenuBuilder::PopulateMenu(FMenuBuilder & InOutMenuBuilder)
```

[Разбор связанной реализации](symbols-0973.md#sym-972646)

<a id="sym-972665"></a>

## UE::Insights::FInsightsMenuBuilder::BuildOpenTraceFileSubMenu

Source/Developer/TraceInsights/Private/Insights/Common/InsightsMenuBuilder.h, строка 26 · prototype

```
void UE::Insights::FInsightsMenuBuilder::BuildOpenTraceFileSubMenu(FMenuBuilder & InOutMenuBuilder)
```

[Разбор связанной реализации](symbols-0973.md#sym-972657)

<a id="sym-972666"></a>

## UE::Insights::FInsightsMenuBuilder::AddMenuEntry

Source/Developer/TraceInsights/Private/Insights/Common/InsightsMenuBuilder.h, строка 29 · prototype

```
void UE::Insights::FInsightsMenuBuilder::AddMenuEntry(FMenuBuilder & InOutMenuBuilder,const FUIAction & InAction,const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTipText,const TAttribute<FText> & InKeybinding,const EUserInterfaceActionType InUserInterfaceActionType)
```

[Разбор связанной реализации](symbols-0973.md#sym-972660)

Комментарий исходника

```
Adds a menu entry with a custom key binding text.
```

<a id="sym-972667"></a>

## UE::Insights::FSourceFilePathHelper::FSourceFilePathHelper

Source/Developer/TraceInsights/Private/Insights/Common/SourceFilePathHelper.cpp, строка 18 · function

```
UE::Insights::FSourceFilePathHelper::FSourceFilePathHelper()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-972668"></a>

## UE::Insights::FSourceFilePathHelper::~FSourceFilePathHelper

Source/Developer/TraceInsights/Private/Insights/Common/SourceFilePathHelper.cpp, строка 24 · function

```
UE::Insights::FSourceFilePathHelper::~FSourceFilePathHelper()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-972669"></a>

## UE::Insights::FSourceFilePathHelper::InitVFSMapping

Source/Developer/TraceInsights/Private/Insights/Common/SourceFilePathHelper.cpp, строка 30 · function

```
void UE::Insights::FSourceFilePathHelper::InitVFSMapping(const FString & VFSPaths)
```

AST · строки 30–46

```
32 Объявляет — TArray<FString> Entries;
33 Вызывает VFSPaths.ParseIntoArray(Entries, TEXT(";"))
35 Цикл — for (int32 Index = 0; Index < Entries.Num(); Index = Index + 2)
37   Если (Index + 1 < Entries.Num())
39     Вызывает VFSMappings.Add(Entries[Index], Entries[Index + 1])
41   Иначе
43     Вызывает UE_LOGF(LogInsights, Warning, "Detected unmatched VFS paths in the session:%ls", *VFSPaths)
```

<a id="sym-972670"></a>

## UE::Insights::FSourceFilePathHelper::GetUsableFilePath

Source/Developer/TraceInsights/Private/Insights/Common/SourceFilePathHelper.cpp, строка 50 · function

```
bool UE::Insights::FSourceFilePathHelper::GetUsableFilePath(FString InPath,FString & OutPath)
```

AST · строки 50–160

```
52 Если (InPath.IsEmpty())
54   Возвращает false
57 Вызывает FPaths::NormalizeFilename(InPath)
59 Если (LastAccessType == ELastAccessType::Direct && FPaths::FileExists(InPath))
61   Записывает в OutPath значение InPath
62   Записывает в LastAccessType значение ELastAccessType::Direct
63   Возвращает true
66 Объявляет — const FString UserDefinedPath = GetLocalRootDirectoryPath();
67 Если (!UserDefinedPath.IsEmpty() && LastAccessType == ELastAccessType::UserDefined)
69   Перебор — for (auto& Pair : VFSMappings)
71     Записывает в OutPath значение InPath.Replace(*Pair.Value, *UserDefinedPath)
72     Если (FPaths::FileExists(OutPath))
74       Записывает в LastAccessType значение ELastAccessType::UserDefined
75       Возвращает true
78     Объявляет — const TCHAR* Keywords[] = { TEXT("/Source/"), TEXT("/Plugins/"), TEXT("/Platforms/"), TEXT("/Restricted/") };
79     Перебор — for (const TCHAR* Keyword : Keywords)
82       Объявляет — int32 Index = InPath.Find(Keyword);
83       Цикл с условием — while (Index > 0 && (InPath[Index] == TEXT('/')))
83         Операция — --Index
84       Цикл с условием — while (Index > 0 && (InPath[Index] != TEXT('/')))
84         Операция — --Index
85       Цикл с условием — while (Index > 0 && (InPath[Index] == TEXT('/')))
85         Операция — --Index
86       Операция — ++Index
88       Если (Index <= InPath.Len())
90         Объявляет — FString RootPath = InPath.Left(Index);
91         Записывает в OutPath значение InPath.Replace(*RootPath, *UserDefinedPath)
92         Если (FPaths::FileExists(OutPath))
94           Записывает в LastAccessType значение ELastAccessType::UserDefined
95           Возвращает true
102 Перебор — for (auto& Pair : VFSMappings)
104   Если (InPath.StartsWith(Pair.Key))
106     Записывает в OutPath значение InPath.Replace(*Pair.Key, *Pair.Value)
107     Если (FPaths::FileExists(OutPath))
109       Записывает в LastAccessType значение ELastAccessType::VFS
110       Возвращает true
112     Вызывает OutPath.Empty()
116 Если (FPaths::FileExists(InPath))
118   Записывает в OutPath значение InPath
119   Записывает в LastAccessType значение ELastAccessType::Direct
120   Возвращает true
123 Если (!UserDefinedPath.IsEmpty())
125   Перебор — for (auto& Pair : VFSMappings)
127     Записывает в OutPath значение InPath.Replace(*Pair.Value, *UserDefinedPath)
128     Если (FPaths::FileExists(OutPath))
130       Записывает в LastAccessType значение ELastAccessType::UserDefined
131       Возвращает true
135   Объявляет — const TCHAR* Keywords[] = { TEXT("\\Source\\"), TEXT("\\Plugins\\"), TEXT("/Source/"), TEXT("/Plugins/") };
136   Перебор — for (const TCHAR* Keyword : Keywords)
139     Объявляет — int32 Index = InPath.Find(Keyword);
140     Цикл с условием — while (Index > 0 && (InPath[Index] == TEXT('/') || InPath[Index] == TEXT('\\')))
140       Операция — --Index
141     Цикл с условием — while (Index > 0 && (InPath[Index] != TEXT('/') && InPath[Index] != TEXT('\\')))
141       Операция — --Index
142     Цикл с условием — while (Index > 0 && (InPath[Index] == TEXT('/') || InPath[Index] == TEXT('\\')))
142       Операция — --Index
143     Операция — ++Index
145     Если (Index <= InPath.Len())
147       Объявляет — FString RootPath = InPath.Left(Index);
148       Записывает в OutPath значение InPath.Replace(*RootPath, *UserDefinedPath)
149       Если (FPaths::FileExists(OutPath))
151         Записывает в LastAccessType значение ELastAccessType::UserDefined
152         Возвращает true
158 Записывает в OutPath значение InPath
159 Возвращает false
```

<a id="sym-972671"></a>

## UE::Insights::FSourceFilePathHelper::SetUserDefinedPath

Source/Developer/TraceInsights/Private/Insights/Common/SourceFilePathHelper.cpp, строка 164 · function

```
void UE::Insights::FSourceFilePathHelper::SetUserDefinedPath(FString InPath)
```

AST · строки 164–168

```
166 Вызывает FPaths::NormalizeFilename(InPath)
167 Вызывает FInsightsManager::Get()->GetSettings().SetAndSaveSourceFilesSearchPath(InPath)
```

<a id="sym-972672"></a>

## UE::Insights::FSourceFilePathHelper::GetUserDefinedPath

Source/Developer/TraceInsights/Private/Insights/Common/SourceFilePathHelper.cpp, строка 172 · function

```
const FString & UE::Insights::FSourceFilePathHelper::GetUserDefinedPath() const
```

Границы Ctags · строки 172–175

```
174 Возвращает FInsightsManager::Get()->GetSettings().GetSourceFilesSearchPath()
```

<a id="sym-972673"></a>

## UE::Insights::FSourceFilePathHelper::GetLocalRootDirectoryPath

Source/Developer/TraceInsights/Private/Insights/Common/SourceFilePathHelper.cpp, строка 179 · function

```
FString UE::Insights::FSourceFilePathHelper::GetLocalRootDirectoryPath() const
```

AST · строки 179–188

```
181 Объявляет — FString Path = GetUserDefinedPath();
182 Если (Path.IsEmpty())
184   Возвращает FPaths::RootDir()
187 Возвращает Path
```

<a id="sym-972674"></a>

## UE::Insights::FSourceFilePathHelper::FSourceFilePathHelper

Source/Developer/TraceInsights/Private/Insights/Common/SourceFilePathHelper.h, строка 23 · prototype

```
UE::Insights::FSourceFilePathHelper::FSourceFilePathHelper()
```

[Разбор связанной реализации](symbols-0973.md#sym-972667)

<a id="sym-972675"></a>

## UE::Insights::FSourceFilePathHelper::~FSourceFilePathHelper

Source/Developer/TraceInsights/Private/Insights/Common/SourceFilePathHelper.h, строка 24 · prototype

```
UE::Insights::FSourceFilePathHelper::~FSourceFilePathHelper()
```

[Разбор связанной реализации](symbols-0973.md#sym-972668)

<a id="sym-972676"></a>

## UE::Insights::FSourceFilePathHelper::InitVFSMapping

Source/Developer/TraceInsights/Private/Insights/Common/SourceFilePathHelper.h, строка 26 · prototype

```
void UE::Insights::FSourceFilePathHelper::InitVFSMapping(const FString & VFSPaths)
```

[Разбор связанной реализации](symbols-0973.md#sym-972669)

<a id="sym-972677"></a>

## UE::Insights::FSourceFilePathHelper::GetUsableFilePath

Source/Developer/TraceInsights/Private/Insights/Common/SourceFilePathHelper.h, строка 27 · prototype

```
bool UE::Insights::FSourceFilePathHelper::GetUsableFilePath(FString InPath,FString & OutPath)
```

[Разбор связанной реализации](symbols-0973.md#sym-972670)

<a id="sym-972678"></a>

## UE::Insights::FSourceFilePathHelper::GetUserDefinedPath

Source/Developer/TraceInsights/Private/Insights/Common/SourceFilePathHelper.h, строка 28 · prototype

```
const FString & UE::Insights::FSourceFilePathHelper::GetUserDefinedPath() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972672)

<a id="sym-972679"></a>

## UE::Insights::FSourceFilePathHelper::SetUserDefinedPath

Source/Developer/TraceInsights/Private/Insights/Common/SourceFilePathHelper.h, строка 29 · prototype

```
void UE::Insights::FSourceFilePathHelper::SetUserDefinedPath(FString InPath)
```

[Разбор связанной реализации](symbols-0973.md#sym-972671)

<a id="sym-972680"></a>

## UE::Insights::FSourceFilePathHelper::GetLocalRootDirectoryPath

Source/Developer/TraceInsights/Private/Insights/Common/SourceFilePathHelper.h, строка 30 · prototype

```
FString UE::Insights::FSourceFilePathHelper::GetLocalRootDirectoryPath() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972673)

<a id="sym-972681"></a>

## UE::Insights::FTraceMetadataFile::SetFilePath

Source/Developer/TraceInsights/Private/Insights/Common/TraceMetadataFile.cpp, строка 15 · function

```
void UE::Insights::FTraceMetadataFile::SetFilePath(const FString & InFilePath)
```

AST · строки 15–21

```
17 Записывает в FilePath значение InFilePath
18 Записывает в bIsLoaded значение false
19 Вызывает Sections.Empty()
20 Вызывает SectionOrder.Empty()
```

<a id="sym-972682"></a>

## UE::Insights::FTraceMetadataFile::GetSidecarPath

Source/Developer/TraceInsights/Private/Insights/Common/TraceMetadataFile.cpp, строка 25 · function

```
FString UE::Insights::FTraceMetadataFile::GetSidecarPath(const FString & TraceFilePath)
```

AST · строки 25–29

```
28 Возвращает TraceFilePath + TEXT(".ini")
```

<a id="sym-972683"></a>

## UE::Insights::FTraceMetadataFile::Load

Source/Developer/TraceInsights/Private/Insights/Common/TraceMetadataFile.cpp, строка 33 · function

```
bool UE::Insights::FTraceMetadataFile::Load()
```

AST · строки 33–94

```
35 Вызывает Sections.Empty()
36 Вызывает SectionOrder.Empty()
37 Записывает в bIsLoaded значение false
39 Если (FilePath.IsEmpty())
41   Записывает в bIsLoaded значение true
42   Возвращает true
45 Если (!IFileManager::Get().FileExists(*FilePath))
48   Записывает в bIsLoaded значение true
49   Возвращает true
52 Объявляет — TArray<FString> Lines;
53 Если (!FFileHelper::LoadFileToStringArray(Lines, *FilePath))
55   Возвращает false
58 Объявляет — FString CurrentSection;
60 Перебор — for (const FString& Line : Lines)
62   Объявляет — FString TrimmedLine = Line.TrimStartAndEnd();
65   Если (TrimmedLine.IsEmpty() || TrimmedLine.StartsWith(TEXT(";")))
67     Переходит к следующей итерации — continue;
71   Если (TrimmedLine.StartsWith(TEXT("[")) && TrimmedLine.EndsWith(TEXT("]")))
73     Записывает в CurrentSection значение TrimmedLine.Mid(1, TrimmedLine.Len() - 2).TrimStartAndEnd()
74     Если (!Sections.Contains(CurrentSection))
76       Вызывает Sections.Add(CurrentSection)
77       Вызывает SectionOrder.Add(CurrentSection)
79     Переходит к следующей итерации — continue;
83   Объявляет — int32 EqualsIdx;
84   Если (!CurrentSection.IsEmpty() && TrimmedLine.FindChar(TEXT('='), EqualsIdx))
86     Объявляет — FString Key = TrimmedLine.Left(EqualsIdx).TrimEnd();
87     Объявляет — FString Value = TrimmedLine.Mid(EqualsIdx + 1).TrimStart();
88     Записывает в Sections.FindOrAdd(CurrentSection).FindOrAdd(Key) значение Value
92 Записывает в bIsLoaded значение true
93 Возвращает true
```

<a id="sym-972684"></a>

## UE::Insights::FTraceMetadataFile::Save

Source/Developer/TraceInsights/Private/Insights/Common/TraceMetadataFile.cpp, строка 98 · function

```
bool UE::Insights::FTraceMetadataFile::Save()
```

AST · строки 98–147

```
100 Если (FilePath.IsEmpty())
102   Возвращает false
106 Вызывает SetInt(TEXT("TraceMetadata"), TEXT("Version"), CurrentVersion)
108 Объявляет — FString Output;
111 Если (const TMap<FString, FString>* MetadataSection = Sections.Find(TEXT("TraceMetadata")))
113   Обновляет Output операцией += с TEXT("[TraceMetadata]\r\n")
114   Перебор — for (const TPair<FString, FString>& Pair : *MetadataSection)
116     Обновляет Output операцией += с FString::Printf(TEXT("%s=%s\r\n"), *Pair.Key, *Pair.Value)
118   Обновляет Output операцией += с TEXT("\r\n")
123 Перебор — for (const FString& SectionName : SectionOrder)
125   Если (SectionName == TEXT("TraceMetadata"))
127     Переходит к следующей итерации — continue;
130   Объявляет — const TMap<FString, FString>* SectionData = Sections.Find(SectionName);
131   Если (!SectionData)
133     Переходит к следующей итерации — continue;
135   Обновляет Output операцией += с FString::Printf(TEXT("[%s]\r\n"), *SectionName)
136   Перебор — for (const TPair<FString, FString>& Pair : *SectionData)
138     Обновляет Output операцией += с FString::Printf(TEXT("%s=%s\r\n"), *Pair.Key, *Pair.Value)
140   Обновляет Output операцией += с TEXT("\r\n")
144 Вызывает IFileManager::Get().MakeDirectory(*FPaths::GetPath(FilePath), true)
146 Возвращает FFileHelper::SaveStringToFile(Output, *FilePath, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM)
```

<a id="sym-972685"></a>

## UE::Insights::FTraceMetadataFile::GetString

Source/Developer/TraceInsights/Private/Insights/Common/TraceMetadataFile.cpp, строка 151 · function

```
bool UE::Insights::FTraceMetadataFile::GetString(const TCHAR * Section,const TCHAR * Key,FString & OutValue) const
```

AST · строки 151–162

```
153 Если (const TMap<FString, FString>* SectionData = Sections.Find(Section))
155   Если (const FString* Value = SectionData->Find(Key))
157     Записывает в OutValue значение *Value
158     Возвращает true
161 Возвращает false
```

<a id="sym-972686"></a>

## UE::Insights::FTraceMetadataFile::SetString

Source/Developer/TraceInsights/Private/Insights/Common/TraceMetadataFile.cpp, строка 166 · function

```
void UE::Insights::FTraceMetadataFile::SetString(const TCHAR * Section,const TCHAR * Key,const FString & Value)
```

AST · строки 166–173

```
168 Если (!Sections.Contains(Section))
170   Вызывает SectionOrder.Add(Section)
172 Записывает в Sections.FindOrAdd(Section).FindOrAdd(Key) значение Value
```

<a id="sym-972687"></a>

## UE::Insights::FTraceMetadataFile::GetInt

Source/Developer/TraceInsights/Private/Insights/Common/TraceMetadataFile.cpp, строка 177 · function

```
bool UE::Insights::FTraceMetadataFile::GetInt(const TCHAR * Section,const TCHAR * Key,int32 & OutValue) const
```

AST · строки 177–197

```
179 Объявляет — FString StringValue;
180 Если (GetString(Section, Key, StringValue))
182   Объявляет — const TCHAR* Start = *StringValue;
183   Объявляет — TCHAR* End = nullptr;
184   Объявляет — const int32 Parsed = FCString::Strtoi(Start, &End, 10);
186   Если (End != Start)
188     Цикл с условием — while (FChar::IsWhitespace(*End))
188       Операция — ++End
189     Если (*End == TEXT('\0'))
191       Записывает в OutValue значение Parsed
192       Возвращает true
196 Возвращает false
```

<a id="sym-972688"></a>

## UE::Insights::FTraceMetadataFile::SetInt

Source/Developer/TraceInsights/Private/Insights/Common/TraceMetadataFile.cpp, строка 201 · function

```
void UE::Insights::FTraceMetadataFile::SetInt(const TCHAR * Section,const TCHAR * Key,int32 Value)
```

AST · строки 201–204

```
203 Вызывает SetString(Section, Key, FString::Printf(TEXT("%d"), Value))
```

<a id="sym-972689"></a>

## UE::Insights::FTraceMetadataFile::GetDouble

Source/Developer/TraceInsights/Private/Insights/Common/TraceMetadataFile.cpp, строка 208 · function

```
bool UE::Insights::FTraceMetadataFile::GetDouble(const TCHAR * Section,const TCHAR * Key,double & OutValue) const
```

AST · строки 208–220

```
210 Объявляет — FString StringValue;
211 Если (GetString(Section, Key, StringValue))
213   Вызывает StringValue.TrimStartAndEndInline()
214   Если (!StringValue.IsEmpty())
216     Возвращает FDefaultValueHelper::ParseDouble(StringValue, OutValue)
219 Возвращает false
```

<a id="sym-972690"></a>

## UE::Insights::FTraceMetadataFile::SetDouble

Source/Developer/TraceInsights/Private/Insights/Common/TraceMetadataFile.cpp, строка 224 · function

```
void UE::Insights::FTraceMetadataFile::SetDouble(const TCHAR * Section,const TCHAR * Key,double Value)
```

AST · строки 224–227

```
226 Вызывает SetString(Section, Key, FString::Printf(TEXT("%.10f"), Value))
```

<a id="sym-972691"></a>

## UE::Insights::FTraceMetadataFile::ClearSection

Source/Developer/TraceInsights/Private/Insights/Common/TraceMetadataFile.cpp, строка 231 · function

```
void UE::Insights::FTraceMetadataFile::ClearSection(const TCHAR * Section)
```

AST · строки 231–235

```
233 Вызывает Sections.Remove(Section)
234 Вызывает SectionOrder.RemoveSingle(Section)
```

<a id="sym-972692"></a>

## UE::Insights::FTraceMetadataFile::FTraceMetadataFile

Source/Developer/TraceInsights/Private/Insights/Common/TraceMetadataFile.h, строка 20 · prototype

```
UE::Insights::FTraceMetadataFile::FTraceMetadataFile()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-972693"></a>

## UE::Insights::FTraceMetadataFile::SetFilePath

Source/Developer/TraceInsights/Private/Insights/Common/TraceMetadataFile.h, строка 22 · prototype

```
void UE::Insights::FTraceMetadataFile::SetFilePath(const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0973.md#sym-972681)

<a id="sym-972694"></a>

## UE::Insights::FTraceMetadataFile::GetFilePath

Source/Developer/TraceInsights/Private/Insights/Common/TraceMetadataFile.h, строка 23 · function

```
const FString & UE::Insights::FTraceMetadataFile::GetFilePath() const
```

Границы Ctags · строки 23–23

```
23 Возвращает FilePath
```

<a id="sym-972695"></a>

## UE::Insights::FTraceMetadataFile::GetSidecarPath

Source/Developer/TraceInsights/Private/Insights/Common/TraceMetadataFile.h, строка 26 · prototype

```
FString UE::Insights::FTraceMetadataFile::GetSidecarPath(const FString & TraceFilePath)
```

[Разбор связанной реализации](symbols-0973.md#sym-972682)

Комментарий исходника

```
Derives the sidecar path: "MyTrace.utrace" -> "MyTrace.utrace.ini"
```

<a id="sym-972696"></a>

## UE::Insights::FTraceMetadataFile::Load

Source/Developer/TraceInsights/Private/Insights/Common/TraceMetadataFile.h, строка 29 · prototype

```
bool UE::Insights::FTraceMetadataFile::Load()
```

[Разбор связанной реализации](symbols-0973.md#sym-972683)

Комментарий исходника

```
Load from disk. Returns true even if the file does not yet exist.
```

<a id="sym-972697"></a>

## UE::Insights::FTraceMetadataFile::Save

Source/Developer/TraceInsights/Private/Insights/Common/TraceMetadataFile.h, строка 32 · prototype

```
bool UE::Insights::FTraceMetadataFile::Save()
```

[Разбор связанной реализации](symbols-0973.md#sym-972684)

Комментарий исходника

```
Save all in-memory data to the INI file on disk.
```

<a id="sym-972698"></a>

## UE::Insights::FTraceMetadataFile::IsLoaded

Source/Developer/TraceInsights/Private/Insights/Common/TraceMetadataFile.h, строка 34 · function

```
bool UE::Insights::FTraceMetadataFile::IsLoaded() const
```

AST · строки 34–34

```
34 Возвращает bIsLoaded
```

<a id="sym-972699"></a>

## UE::Insights::FTraceMetadataFile::GetString

Source/Developer/TraceInsights/Private/Insights/Common/TraceMetadataFile.h, строка 37 · prototype

```
bool UE::Insights::FTraceMetadataFile::GetString(const TCHAR * Section,const TCHAR * Key,FString & OutValue) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972685)

Комментарий исходника

```
Section-level read/write API
```

<a id="sym-972700"></a>

## UE::Insights::FTraceMetadataFile::SetString

Source/Developer/TraceInsights/Private/Insights/Common/TraceMetadataFile.h, строка 38 · prototype

```
void UE::Insights::FTraceMetadataFile::SetString(const TCHAR * Section,const TCHAR * Key,const FString & Value)
```

[Разбор связанной реализации](symbols-0973.md#sym-972686)

<a id="sym-972701"></a>

## UE::Insights::FTraceMetadataFile::GetInt

Source/Developer/TraceInsights/Private/Insights/Common/TraceMetadataFile.h, строка 39 · prototype

```
bool UE::Insights::FTraceMetadataFile::GetInt(const TCHAR * Section,const TCHAR * Key,int32 & OutValue) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972687)

<a id="sym-972702"></a>

## UE::Insights::FTraceMetadataFile::SetInt

Source/Developer/TraceInsights/Private/Insights/Common/TraceMetadataFile.h, строка 40 · prototype

```
void UE::Insights::FTraceMetadataFile::SetInt(const TCHAR * Section,const TCHAR * Key,int32 Value)
```

[Разбор связанной реализации](symbols-0973.md#sym-972688)

<a id="sym-972703"></a>

## UE::Insights::FTraceMetadataFile::GetDouble

Source/Developer/TraceInsights/Private/Insights/Common/TraceMetadataFile.h, строка 41 · prototype

```
bool UE::Insights::FTraceMetadataFile::GetDouble(const TCHAR * Section,const TCHAR * Key,double & OutValue) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972689)

<a id="sym-972704"></a>

## UE::Insights::FTraceMetadataFile::SetDouble

Source/Developer/TraceInsights/Private/Insights/Common/TraceMetadataFile.h, строка 42 · prototype

```
void UE::Insights::FTraceMetadataFile::SetDouble(const TCHAR * Section,const TCHAR * Key,double Value)
```

[Разбор связанной реализации](symbols-0973.md#sym-972690)

<a id="sym-972705"></a>

## UE::Insights::FTraceMetadataFile::ClearSection

Source/Developer/TraceInsights/Private/Insights/Common/TraceMetadataFile.h, строка 43 · prototype

```
void UE::Insights::FTraceMetadataFile::ClearSection(const TCHAR * Section)
```

[Разбор связанной реализации](symbols-0973.md#sym-972691)

<a id="sym-972706"></a>

## UE::Insights::FUtf8FileWriter::FUtf8FileWriter

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.cpp, строка 17 · function

```
UE::Insights::FUtf8FileWriter::FUtf8FileWriter(IFileHandle * InFileHandle,bool bIsCSV)
```

AST · строки 17–22

```
18 Инициализирует — : FileHandle(InFileHandle) , Separator(bIsCSV ? UTF8CHAR(',') : UTF8CHAR('\t'))
21 Вызывает check(FileHandle)
```

<a id="sym-972707"></a>

## UE::Insights::FUtf8FileWriter::AppendValue

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.cpp, строка 26 · function

```
void UE::Insights::FUtf8FileWriter::AppendValue(const UTF8CHAR * Str)
```

AST · строки 26–32

```
28 Если (Str != nullptr)
30   Вызывает AppendValue(FUtf8StringView(Str))
```

<a id="sym-972708"></a>

## UE::Insights::FUtf8FileWriter::AppendValue

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.cpp, строка 36 · function

```
void UE::Insights::FUtf8FileWriter::AppendValue(FUtf8StringView Str)
```

AST · строки 36–78

```
38 Если (Str.IsEmpty())
41   Завершает вызов без значения
44 Если (IsCSV())
46   Объявляет — bool bNeedsQuotes = false;
47   Если (UE::String::FindFirstChar(Str, Separator, ESearchCase::CaseSensitive) != INDEX_NONE)
49     Вызывает AppendDoubleQuotationMark()
50     Записывает в bNeedsQuotes значение true
52   Если (UE::String::FindFirstChar(Str, UTF8CHAR('\"'), ESearchCase::CaseSensitive) != INDEX_NONE)
54     Если (!bNeedsQuotes)
56       Вызывает AppendDoubleQuotationMark()
57       Записывает в bNeedsQuotes значение true
59     Объявляет — FUtf8String String{ Str };
60     Вызывает String.ReplaceInline(UTF8TEXT("\""), UTF8TEXT("\"\""))
61     Вызывает StringBuilder.Append(String)
63   Иначе
65     Вызывает StringBuilder.Append(Str)
67   Если (bNeedsQuotes)
69     Вызывает AppendDoubleQuotationMark()
72 Иначе
74   Объявляет — FUtf8String String{ Str };
75   Вызывает String.ReplaceCharWithEscapedCharInline()
76   Вызывает StringBuilder.Append(String)
```

<a id="sym-972709"></a>

## UE::Insights::FUtf8FileWriter::AppendValue

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.cpp, строка 82 · function

```
void UE::Insights::FUtf8FileWriter::AppendValue(const TCHAR * Str)
```

AST · строки 82–88

```
84 Если (Str != nullptr)
86   Вызывает AppendValue(FStringView(Str))
```

<a id="sym-972710"></a>

## UE::Insights::FUtf8FileWriter::AppendValue

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.cpp, строка 92 · function

```
void UE::Insights::FUtf8FileWriter::AppendValue(FStringView Str)
```

AST · строки 92–134

```
94 Если (Str.IsEmpty())
97   Завершает вызов без значения
100 Если (IsCSV())
102   Объявляет — bool bNeedsQuotes = false;
103   Если (UE::String::FindFirstChar(Str, static_cast<TCHAR>(Separator), ESearchCase::CaseSensitive) != INDEX_NONE)
105     Вызывает AppendDoubleQuotationMark()
106     Записывает в bNeedsQuotes значение true
108   Если (UE::String::FindFirstChar(Str, TCHAR('\"'), ESearchCase::CaseSensitive) != INDEX_NONE)
110     Если (!bNeedsQuotes)
112       Вызывает AppendDoubleQuotationMark()
113       Записывает в bNeedsQuotes значение true
115     Объявляет — FString String{ Str };
116     Вызывает String.ReplaceInline(TEXT("\""), TEXT("\"\""))
117     Вызывает StringBuilder.Append(String)
119   Иначе
121     Вызывает StringBuilder.Append(Str)
123   Если (bNeedsQuotes)
125     Вызывает AppendDoubleQuotationMark()
128 Иначе
130   Объявляет — FString String{ Str };
131   Вызывает String.ReplaceCharWithEscapedCharInline()
132   Вызывает StringBuilder.Append(String)
```

<a id="sym-972711"></a>

## UE::Insights::FUtf8FileWriter::AppendValue

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.cpp, строка 138 · function

```
void UE::Insights::FUtf8FileWriter::AppendValue(float InValue)
```

AST · строки 138–156

```
140 Если (std::isnan(InValue))
142   Вызывает StringBuilder.Append(UTF8TEXTVIEW("nan"))
144 Иначе
144   Если (InValue == +std::numeric_limits<float>::infinity() || InValue == +FLT_MAX)
146     Вызывает StringBuilder.Append(UTF8TEXTVIEW("+inf"))
148   Иначе
148     Если (InValue == -std::numeric_limits<float>::infinity() || InValue == -FLT_MAX)
150       Вызывает StringBuilder.Append(UTF8TEXTVIEW("-inf"))
152     Иначе
154       Вызывает StringBuilder.Appendf(UTF8TEXT("%.6g"), InValue)
```

<a id="sym-972712"></a>

## UE::Insights::FUtf8FileWriter::AppendValue

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.cpp, строка 160 · function

```
void UE::Insights::FUtf8FileWriter::AppendValue(double InValue)
```

AST · строки 160–178

```
162 Если (std::isnan(InValue))
164   Вызывает StringBuilder.Append(UTF8TEXTVIEW("nan"))
166 Иначе
166   Если (InValue == +std::numeric_limits<double>::infinity() || InValue == +DBL_MAX)
168     Вызывает StringBuilder.Append(UTF8TEXTVIEW("+inf"))
170   Иначе
170     Если (InValue == -std::numeric_limits<double>::infinity() || InValue == -DBL_MAX)
172       Вызывает StringBuilder.Append(UTF8TEXTVIEW("-inf"))
174     Иначе
176       Вызывает StringBuilder.Appendf(UTF8TEXT("%.9g"), InValue)
```

<a id="sym-972713"></a>

## UE::Insights::FUtf8FileWriter::AppendValueAsTimestamp

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.cpp, строка 182 · function

```
void UE::Insights::FUtf8FileWriter::AppendValueAsTimestamp(double InValue)
```

AST · строки 182–200

```
184 Если (std::isnan(InValue))
186   Вызывает StringBuilder.Append(UTF8TEXTVIEW("nan"))
188 Иначе
188   Если (InValue == +std::numeric_limits<double>::infinity() || InValue == +DBL_MAX)
190     Вызывает StringBuilder.Append(UTF8TEXTVIEW("+inf"))
192   Иначе
192     Если (InValue == -std::numeric_limits<double>::infinity() || InValue == -DBL_MAX)
194       Вызывает StringBuilder.Append(UTF8TEXTVIEW("-inf"))
196     Иначе
198       Вызывает StringBuilder.Appendf(UTF8TEXT("%.9g"), InValue)
```

<a id="sym-972714"></a>

## UE::Insights::FUtf8FileWriter::AppendValueAsDuration

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.cpp, строка 204 · function

```
void UE::Insights::FUtf8FileWriter::AppendValueAsDuration(double InValue)
```

AST · строки 204–222

```
206 Если (std::isnan(InValue))
208   Вызывает StringBuilder.Append(UTF8TEXTVIEW("nan"))
210 Иначе
210   Если (InValue == +std::numeric_limits<double>::infinity() || InValue == +DBL_MAX)
212     Вызывает StringBuilder.Append(UTF8TEXTVIEW("+inf"))
214   Иначе
214     Если (InValue == -std::numeric_limits<double>::infinity() || InValue == -DBL_MAX)
216       Вызывает StringBuilder.Append(UTF8TEXTVIEW("-inf"))
218     Иначе
220       Вызывает StringBuilder.Appendf(UTF8TEXT("%.9f"), InValue)
```

<a id="sym-972715"></a>

## UE::Insights::FUtf8FileWriter::WriteStringBuilder

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.cpp, строка 226 · function

```
void UE::Insights::FUtf8FileWriter::WriteStringBuilder(int32 CacheLen)
```

AST · строки 226–233

```
228 Если (StringBuilder.Len() > CacheLen)
230   Вызывает FileHandle->Write((const uint8*)StringBuilder.ToString(), StringBuilder.Len() * sizeof(UTF8CHAR))
231   Вызывает StringBuilder.Reset()
```

<a id="sym-972716"></a>

## UE::Insights::FUtf8FileWriter::FUtf8FileWriter

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 28 · prototype

```
UE::Insights::FUtf8FileWriter::FUtf8FileWriter()
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-972717"></a>

## UE::Insights::FUtf8FileWriter::FUtf8FileWriter

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 29 · prototype

```
UE::Insights::FUtf8FileWriter::FUtf8FileWriter(IFileHandle * InFileHandle,bool bIsCSV)
```

[Разбор связанной реализации](symbols-0973.md#sym-972706)

<a id="sym-972718"></a>

## UE::Insights::FUtf8FileWriter::~FUtf8FileWriter

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 30 · prototype

```
UE::Insights::FUtf8FileWriter::~FUtf8FileWriter()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-972719"></a>

## UE::Insights::FUtf8FileWriter::IsCSV

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 32 · function

```
bool UE::Insights::FUtf8FileWriter::IsCSV() const
```

AST · строки 32–32

```
32 Возвращает Separator == UTF8CHAR(',')
```

<a id="sym-972720"></a>

## UE::Insights::FUtf8FileWriter::IsTSV

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 33 · function

```
bool UE::Insights::FUtf8FileWriter::IsTSV() const
```

AST · строки 33–33

```
33 Возвращает Separator == UTF8CHAR('\t')
```

<a id="sym-972721"></a>

## UE::Insights::FUtf8FileWriter::GetStringBuilder

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 35 · function

```
FUtf8StringBuilderBase & UE::Insights::FUtf8FileWriter::GetStringBuilder()
```

Границы Ctags · строки 35–35

```
35 Возвращает StringBuilder
```

<a id="sym-972722"></a>

## UE::Insights::FUtf8FileWriter::GetSeparator

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 37 · function

```
UTF8CHAR UE::Insights::FUtf8FileWriter::GetSeparator() const
```

AST · строки 37–37

```
37 Возвращает Separator
```

<a id="sym-972723"></a>

## UE::Insights::FUtf8FileWriter::GetQuotationMark

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 38 · function

```
UTF8CHAR UE::Insights::FUtf8FileWriter::GetQuotationMark() const
```

Возвращает результат UTF8CHAR с аргументами '\"'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает UTF8CHAR('\"')
```

<a id="sym-972724"></a>

## UE::Insights::FUtf8FileWriter::GetLineEnd

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 39 · function

```
UTF8CHAR UE::Insights::FUtf8FileWriter::GetLineEnd() const
```

Возвращает результат UTF8CHAR с аргументами '\n'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает UTF8CHAR('\n')
```

<a id="sym-972725"></a>

## UE::Insights::FUtf8FileWriter::AppendSeparator

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 44 · function

```
void UE::Insights::FUtf8FileWriter::AppendSeparator()
```

Передаёт управление StringBuilder.AppendChar с аргументами Separator. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает StringBuilder.AppendChar(Separator)
```

<a id="sym-972726"></a>

## UE::Insights::FUtf8FileWriter::AppendSingleQuotationMark

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 46 · function

```
void UE::Insights::FUtf8FileWriter::AppendSingleQuotationMark()
```

AST · строки 46–46

```
46 Вызывает StringBuilder.AppendChar(UTF8CHAR('\''))
```

<a id="sym-972727"></a>

## UE::Insights::FUtf8FileWriter::AppendDoubleQuotationMark

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 47 · function

```
void UE::Insights::FUtf8FileWriter::AppendDoubleQuotationMark()
```

AST · строки 47–47

```
47 Вызывает StringBuilder.AppendChar(UTF8CHAR('\"'))
```

<a id="sym-972728"></a>

## UE::Insights::FUtf8FileWriter::AppendLineEnd

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 49 · function

```
void UE::Insights::FUtf8FileWriter::AppendLineEnd()
```

AST · строки 49–53

```
51 Вызывает StringBuilder.AppendChar(UTF8CHAR('\n'))
52 Вызывает WriteStringBuilder(BufferSize - 1024)
```

<a id="sym-972729"></a>

## UE::Insights::FUtf8FileWriter::Append

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 56 · function

```
void UE::Insights::FUtf8FileWriter::Append(const OtherCharType * const String,const int32 Length)
```

Передаёт управление StringBuilder.Append с аргументами String, Length. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает StringBuilder.Append(String, Length)
```

<a id="sym-972730"></a>

## UE::Insights::FUtf8FileWriter::Append

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 62 · function

```
void UE::Insights::FUtf8FileWriter::Append(CharRangeType && Range)
```

Передаёт управление StringBuilder.Append с аргументами Range. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает StringBuilder.Append(Range)
```

<a id="sym-972731"></a>

## UE::Insights::FUtf8FileWriter::AppendChar

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 68 · function

```
void UE::Insights::FUtf8FileWriter::AppendChar(AppendedCharType Char)
```

Передаёт управление StringBuilder.Append с аргументами Char. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает StringBuilder.Append(Char)
```

<a id="sym-972732"></a>

## UE::Insights::FUtf8FileWriter::Appendf

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 74 · function

```
void UE::Insights::FUtf8FileWriter::Appendf(const FmtType & Fmt,Types...Args)
```

AST · строки 74–77

```
76 Вызывает StringBuilder.Appendf(Fmt, Forward<Types>(Args)...)
```

<a id="sym-972733"></a>

## UE::Insights::FUtf8FileWriter::AppendV

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 79 · function

```
void UE::Insights::FUtf8FileWriter::AppendV(const UTF8CHAR * Fmt,va_list Args)
```

Передаёт управление StringBuilder.AppendV с аргументами Fmt, Args. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает StringBuilder.AppendV(Fmt, Args)
```

<a id="sym-972734"></a>

## UE::Insights::FUtf8FileWriter::AppendValue

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 87 · function

```
void UE::Insights::FUtf8FileWriter::AppendValue(bool InValue)
```

AST · строки 87–87

```
87 Вызывает StringBuilder.Append(InValue ? UTF8TEXT("True") : UTF8TEXT("False"))
```

<a id="sym-972735"></a>

## UE::Insights::FUtf8FileWriter::AppendValue

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 88 · function

```
void UE::Insights::FUtf8FileWriter::AppendValue(int32 InValue)
```

AST · строки 88–88

```
88 Вызывает StringBuilder.Appendf(UTF8TEXT("%i"), InValue)
```

<a id="sym-972736"></a>

## UE::Insights::FUtf8FileWriter::AppendValue

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 89 · function

```
void UE::Insights::FUtf8FileWriter::AppendValue(uint32 InValue)
```

AST · строки 89–89

```
89 Вызывает StringBuilder.Appendf(UTF8TEXT("%u"), InValue)
```

<a id="sym-972737"></a>

## UE::Insights::FUtf8FileWriter::AppendValue

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 90 · function

```
void UE::Insights::FUtf8FileWriter::AppendValue(int64 InValue)
```

AST · строки 90–90

```
90 Вызывает StringBuilder.Appendf(UTF8TEXT("%lli"), InValue)
```

<a id="sym-972738"></a>

## UE::Insights::FUtf8FileWriter::AppendValue

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 91 · function

```
void UE::Insights::FUtf8FileWriter::AppendValue(uint64 InValue)
```

AST · строки 91–91

```
91 Вызывает StringBuilder.Appendf(UTF8TEXT("%llu"), InValue)
```

<a id="sym-972739"></a>

## UE::Insights::FUtf8FileWriter::AppendValueAsHex32

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 93 · function

```
void UE::Insights::FUtf8FileWriter::AppendValueAsHex32(uint32 InValue)
```

AST · строки 93–93

```
93 Вызывает StringBuilder.Appendf(UTF8TEXT("0x%X"), InValue)
```

<a id="sym-972740"></a>

## UE::Insights::FUtf8FileWriter::AppendValueAsHex64

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 94 · function

```
void UE::Insights::FUtf8FileWriter::AppendValueAsHex64(uint64 InValue)
```

AST · строки 94–94

```
94 Вызывает StringBuilder.Appendf(UTF8TEXT("0x%llX"), InValue)
```

<a id="sym-972741"></a>

## UE::Insights::FUtf8FileWriter::AppendValue

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 96 · prototype

```
void UE::Insights::FUtf8FileWriter::AppendValue(float InValue)
```

[Разбор связанной реализации](symbols-0973.md#sym-972711)

<a id="sym-972742"></a>

## UE::Insights::FUtf8FileWriter::AppendValue

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 97 · prototype

```
void UE::Insights::FUtf8FileWriter::AppendValue(double InValue)
```

[Разбор связанной реализации](symbols-0973.md#sym-972712)

<a id="sym-972743"></a>

## UE::Insights::FUtf8FileWriter::AppendValueAsTimestamp

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 98 · prototype

```
void UE::Insights::FUtf8FileWriter::AppendValueAsTimestamp(double InValue)
```

[Разбор связанной реализации](symbols-0973.md#sym-972713)

<a id="sym-972744"></a>

## UE::Insights::FUtf8FileWriter::AppendValueAsDuration

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 99 · prototype

```
void UE::Insights::FUtf8FileWriter::AppendValueAsDuration(double InValue)
```

[Разбор связанной реализации](symbols-0973.md#sym-972714)

<a id="sym-972745"></a>

## UE::Insights::FUtf8FileWriter::AppendValue

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 101 · prototype

```
void UE::Insights::FUtf8FileWriter::AppendValue(const UTF8CHAR * InValue)
```

[Разбор связанной реализации](symbols-0973.md#sym-972707)

<a id="sym-972746"></a>

## UE::Insights::FUtf8FileWriter::AppendValue

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 102 · prototype

```
void UE::Insights::FUtf8FileWriter::AppendValue(FUtf8StringView InValue)
```

[Разбор связанной реализации](symbols-0973.md#sym-972708)

<a id="sym-972747"></a>

## UE::Insights::FUtf8FileWriter::AppendValue

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 103 · prototype

```
void UE::Insights::FUtf8FileWriter::AppendValue(const TCHAR * InValue)
```

[Разбор связанной реализации](symbols-0973.md#sym-972709)

<a id="sym-972748"></a>

## UE::Insights::FUtf8FileWriter::AppendValue

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 104 · prototype

```
void UE::Insights::FUtf8FileWriter::AppendValue(FStringView InValue)
```

[Разбор связанной реализации](symbols-0973.md#sym-972710)

<a id="sym-972749"></a>

## UE::Insights::FUtf8FileWriter::Flush

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 108 · function

```
void UE::Insights::FUtf8FileWriter::Flush()
```

Передаёт управление WriteStringBuilder с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает WriteStringBuilder(0)
```

<a id="sym-972750"></a>

## UE::Insights::FUtf8FileWriter::WriteStringBuilder

Source/Developer/TraceInsights/Private/Insights/Common/Utf8FileWriter.h, строка 114 · prototype

```
void UE::Insights::FUtf8FileWriter::WriteStringBuilder(int32 CacheLen)
```

[Разбор связанной реализации](symbols-0973.md#sym-972715)

<a id="sym-972751"></a>

## UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::Get

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ContextSwitchesProfilerManager.cpp, строка 31 · function

```
TSharedPtr<FContextSwitchesProfilerManager> UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::Get()
```

AST · строки 31–34

```
33 Возвращает FContextSwitchesProfilerManager::Instance
```

<a id="sym-972752"></a>

## UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::CreateInstance

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ContextSwitchesProfilerManager.cpp, строка 38 · function

```
TSharedPtr<FContextSwitchesProfilerManager> UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::CreateInstance()
```

AST · строки 38–49

```
40 Вызывает ensure(!FContextSwitchesProfilerManager::Instance.IsValid())
41 Если (FContextSwitchesProfilerManager::Instance.IsValid())
43   Вызывает FContextSwitchesProfilerManager::Instance.Reset()
46 Записывает в FContextSwitchesProfilerManager::Instance значение MakeShared<FContextSwitchesProfilerManager>(FInsightsManager::Get()->GetCommandList())
48 Возвращает FContextSwitchesProfilerManager::Instance
```

<a id="sym-972753"></a>

## UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::FContextSwitchesProfilerManager

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ContextSwitchesProfilerManager.cpp, строка 53 · function

```
UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::FContextSwitchesProfilerManager(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 53–57

```
54 Инициализирует — : bIsInitialized(false) , bIsAvailable(false)
56 Пустое тело функции.
```

<a id="sym-972754"></a>

## UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::Initialize

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ContextSwitchesProfilerManager.cpp, строка 61 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::Initialize(IUnrealInsightsModule & InsightsModule)
```

AST · строки 61–82

```
63 Вызывает ensure(!bIsInitialized)
64 Если (bIsInitialized)
66   Завершает вызов без значения
68 Записывает в bIsInitialized значение true
71 Записывает в OnTick значение FTickerDelegate::CreateSP(this, &FContextSwitchesProfilerManager::Tick)
72 Записывает в OnTickHandle значение FTSTicker::GetCoreTicker().AddTicker(OnTick, 0.0f)
74 Объявляет — FOnRegisterMajorTabExtensions* TimingProfilerLayoutExtension = InsightsModule.FindMajorTabLayoutExtension(FInsightsManagerTabs::TimingProfilerTabId);
75 Если (TimingProfilerLayoutExtension)
77   Вызывает TimingProfilerLayoutExtension->AddRaw(this, &FContextSwitchesProfilerManager::RegisterTimingProfilerLayoutExtensions)
80 Вызывает FInsightsManager::Get()->GetSessionChangedEvent().AddSP(this, &FContextSwitchesProfilerManager::OnSessionChanged)
81 Вызывает OnSessionChanged()
```

<a id="sym-972755"></a>

## UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::Shutdown

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ContextSwitchesProfilerManager.cpp, строка 86 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::Shutdown()
```

AST · строки 86–100

```
88 Если (!bIsInitialized)
90   Завершает вызов без значения
92 Записывает в bIsInitialized значение false
94 Вызывает FInsightsManager::Get()->GetSessionChangedEvent().RemoveAll(this)
97 Вызывает FTSTicker::RemoveTicker(OnTickHandle)
99 Вызывает FContextSwitchesProfilerManager::Instance.Reset()
```

<a id="sym-972756"></a>

## UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::~FContextSwitchesProfilerManager

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ContextSwitchesProfilerManager.cpp, строка 104 · function

```
UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::~FContextSwitchesProfilerManager()
```

AST · строки 104–112

```
106 Вызывает ensure(!bIsInitialized)
108 Если (ContextSwitchesSharedState.IsValid())
110   Вызывает IModularFeatures::Get().UnregisterModularFeature(Timing::TimingViewExtenderFeatureName, ContextSwitchesSharedState.Get())
```

<a id="sym-972757"></a>

## UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::RegisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ContextSwitchesProfilerManager.cpp, строка 116 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

AST · строки 116–118

```
117 Пустое тело функции.
```

<a id="sym-972758"></a>

## UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::UnregisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ContextSwitchesProfilerManager.cpp, строка 122 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::UnregisterMajorTabs()
```

AST · строки 122–124

```
123 Пустое тело функции.
```

<a id="sym-972759"></a>

## UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::Tick

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ContextSwitchesProfilerManager.cpp, строка 128 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::Tick(float DeltaTime)
```

AST · строки 128–184

```
131 Если (!bIsAvailable && AvailabilityCheck.Tick())
133   Объявляет — bool bShouldBeAvailable = false;
135   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
136   Если (Session.IsValid())
138     Объявляет — bool bHasData = false;
139     Если (const TraceServices::IContextSwitchesProvider* ContextSwitchesProvider = TraceServices::ReadContextSwitchesProvider(*Session.Get()))
141       Объявляет — TraceServices::FProviderReadScopeLock ScopedLock(*ContextSwitchesProvider);
142       Записывает в bHasData значение ContextSwitchesProvider->HasData()
144     Если (bHasData)
146       Объявляет — using namespace UE::Insights::TimingProfiler;
148       Объявляет — TSharedPtr<STimingProfilerWindow> Window = FTimingProfilerManager::Get()->GetProfilerWindow();
149       Если (!Window.IsValid())
151         Возвращает true
154       Объявляет — TSharedPtr<STimingView> TimingView = Window->GetTimingView();
155       Если (!TimingView.IsValid())
157         Возвращает true
160       Записывает в bIsAvailable значение true
162       Если (!ContextSwitchesSharedState.IsValid())
164         Записывает в ContextSwitchesSharedState значение MakeShared<FContextSwitchesSharedState>(nullptr)
165         Вызывает IModularFeatures::Get().RegisterModularFeature(Timing::TimingViewExtenderFeatureName, ContextSwitchesSharedState.Get())
166         Вызывает ContextSwitchesSharedState->OnBeginSession(*TimingView.Get())
170     Если (Session->IsAnalysisComplete())
173       Вызывает AvailabilityCheck.Disable()
176   Иначе
179     Вызывает AvailabilityCheck.Disable()
183 Возвращает true
```

<a id="sym-972760"></a>

## UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ContextSwitchesProfilerManager.cpp, строка 188 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::OnSessionChanged()
```

AST · строки 188–199

```
190 Записывает в bIsAvailable значение false
191 Если (FInsightsManager::Get()->GetSession().IsValid())
193   Вызывает AvailabilityCheck.Enable(0.5)
195 Иначе
197   Вызывает AvailabilityCheck.Disable()
```

<a id="sym-972761"></a>

## UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::RegisterTimingProfilerLayoutExtensions

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ContextSwitchesProfilerManager.cpp, строка 203 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::RegisterTimingProfilerLayoutExtensions(FInsightsMajorTabExtender & InOutExtender)
```

AST · строки 203–205

```
204 Пустое тело функции.
```

<a id="sym-972762"></a>

## UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::FContextSwitchesProfilerManager

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ContextSwitchesProfilerManager.h, строка 33 · prototype

```
UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::FContextSwitchesProfilerManager(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0973.md#sym-972753)

Комментарий исходника

```
Creates the Context Switches Profiler manager, only one instance can exist.
```

<a id="sym-972763"></a>

## UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::~FContextSwitchesProfilerManager

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ContextSwitchesProfilerManager.h, строка 36 · prototype

```
UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::~FContextSwitchesProfilerManager()
```

[Разбор связанной реализации](symbols-0973.md#sym-972756)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-972764"></a>

## UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::CreateInstance

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ContextSwitchesProfilerManager.h, строка 39 · prototype

```
TSharedPtr<FContextSwitchesProfilerManager> UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::CreateInstance()
```

[Разбор связанной реализации](symbols-0973.md#sym-972752)

Комментарий исходника

```
Creates an instance of the Context Switches manager.
```

<a id="sym-972765"></a>

## UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::Get

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ContextSwitchesProfilerManager.h, строка 41 · prototype

```
TSharedPtr<FContextSwitchesProfilerManager> UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::Get()
```

[Разбор связанной реализации](symbols-0973.md#sym-972751)

<a id="sym-972766"></a>

## UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::Initialize

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ContextSwitchesProfilerManager.h, строка 46 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::Initialize(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0973.md#sym-972754)

<a id="sym-972767"></a>

## UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::Shutdown

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ContextSwitchesProfilerManager.h, строка 47 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::Shutdown()
```

[Разбор связанной реализации](symbols-0973.md#sym-972755)

<a id="sym-972768"></a>

## UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::RegisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ContextSwitchesProfilerManager.h, строка 48 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0973.md#sym-972757)

<a id="sym-972769"></a>

## UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::UnregisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ContextSwitchesProfilerManager.h, строка 49 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::UnregisterMajorTabs()
```

[Разбор связанной реализации](symbols-0973.md#sym-972758)

<a id="sym-972770"></a>

## UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::IsAvailable

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ContextSwitchesProfilerManager.h, строка 53 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::IsAvailable() const
```

AST · строки 53–53

```
53 Возвращает bIsAvailable
```

<a id="sym-972771"></a>

## UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ContextSwitchesProfilerManager.h, строка 55 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::OnSessionChanged()
```

[Разбор связанной реализации](symbols-0973.md#sym-972760)

<a id="sym-972772"></a>

## UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::GetContextSwitchesSharedState

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ContextSwitchesProfilerManager.h, строка 57 · function

```
TSharedPtr<FContextSwitchesSharedState> UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::GetContextSwitchesSharedState()
```

AST · строки 57–57

```
57 Возвращает ContextSwitchesSharedState
```

<a id="sym-972773"></a>

## UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::Tick

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ContextSwitchesProfilerManager.h, строка 61 · prototype

```
bool UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0973.md#sym-972759)

Комментарий исходника

```
Updates this manager, done through FCoreTicker.
```

<a id="sym-972774"></a>

## UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::RegisterTimingProfilerLayoutExtensions

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ContextSwitchesProfilerManager.h, строка 63 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::RegisterTimingProfilerLayoutExtensions(FInsightsMajorTabExtender & InOutExtender)
```

[Разбор связанной реализации](symbols-0973.md#sym-972761)

<a id="sym-972775"></a>

## UE::Insights::ContextSwitches::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchTimingEvent.cpp, строка 12 · function

```
UE::Insights::ContextSwitches::INSIGHTS_IMPLEMENT_RTTI(FContextSwitchTimingEvent)
```

Границы Ctags · строки 12–18

```
18 Пустое тело функции.
```

<a id="sym-972776"></a>

## UE::Insights::ContextSwitches::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchTimingEvent.cpp, строка 24 · function

```
UE::Insights::ContextSwitches::INSIGHTS_IMPLEMENT_RTTI(FCpuCoreTimingEvent)
```

Границы Ctags · строки 24–30

```
30 Пустое тело функции.
```

<a id="sym-972777"></a>

## UE::Insights::ContextSwitches::FContextSwitchTimingEvent::FContextSwitchTimingEvent

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchTimingEvent.h, строка 22 · prototype

```
UE::Insights::ContextSwitches::FContextSwitchTimingEvent::FContextSwitchTimingEvent(const TSharedRef<const FBaseTimingTrack> InTrack,double InStartTime,double InEndTime,uint32 InDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-972778"></a>

## UE::Insights::ContextSwitches::FContextSwitchTimingEvent::~FContextSwitchTimingEvent

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchTimingEvent.h, строка 23 · prototype

```
UE::Insights::ContextSwitches::FContextSwitchTimingEvent::~FContextSwitchTimingEvent()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-972779"></a>

## UE::Insights::ContextSwitches::FContextSwitchTimingEvent::SetCoreNumber

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchTimingEvent.h, строка 25 · function

```
void UE::Insights::ContextSwitches::FContextSwitchTimingEvent::SetCoreNumber(uint32 InCoreNumber)
```

AST · строки 25–25

```
25 Вызывает SetType((uint64)InCoreNumber)
```

<a id="sym-972780"></a>

## UE::Insights::ContextSwitches::FContextSwitchTimingEvent::GetCoreNumber

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchTimingEvent.h, строка 26 · function

```
uint32 UE::Insights::ContextSwitches::FContextSwitchTimingEvent::GetCoreNumber() const
```

AST · строки 26–26

```
26 Возвращает (uint32)GetType()
```

<a id="sym-972781"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingEvent::FCpuCoreTimingEvent

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchTimingEvent.h, строка 36 · prototype

```
UE::Insights::ContextSwitches::FCpuCoreTimingEvent::FCpuCoreTimingEvent(const TSharedRef<const FBaseTimingTrack> InTrack,double InStartTime,double InEndTime,uint32 InDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-972782"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingEvent::~FCpuCoreTimingEvent

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchTimingEvent.h, строка 37 · prototype

```
UE::Insights::ContextSwitches::FCpuCoreTimingEvent::~FCpuCoreTimingEvent()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-972783"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingEvent::SetSystemThreadId

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchTimingEvent.h, строка 39 · function

```
void UE::Insights::ContextSwitches::FCpuCoreTimingEvent::SetSystemThreadId(uint32 InSystemThreadId)
```

AST · строки 39–39

```
39 Вызывает SetType((uint64)InSystemThreadId)
```

<a id="sym-972784"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingEvent::GetSystemThreadId

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchTimingEvent.h, строка 40 · function

```
uint32 UE::Insights::ContextSwitches::FCpuCoreTimingEvent::GetSystemThreadId() const
```

AST · строки 40–40

```
40 Возвращает (uint32)GetType()
```

<a id="sym-972785"></a>

## UE::Insights::ContextSwitches::FCoreEventNameFilterValueConverter::Convert

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesFilterConverters.cpp, строка 20 · function

```
bool UE::Insights::ContextSwitches::FCoreEventNameFilterValueConverter::Convert(const FString & Input,int64 & Output,FText & OutError) const
```

AST · строки 20–54

```
22 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
23 Объявляет — bool bFound = false;
24 Если (Session.IsValid())
26   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
27   Объявляет — const TraceServices::IThreadProvider& ThreadProvider = TraceServices::ReadThreadProvider(*Session.Get());
28   Вызывает ThreadProvider.EnumerateThreads([&Input, &Output, &Session, &bFound](const TraceServices::FThreadInfo& ThreadInfo) { if (!bFound && FCString::Stricmp(*Input, ThreadInfo.Name) == 0) { if (const TraceServices::IContextSwitchesProvider* ContextSwitchesProvider = TraceServices::ReadContextSwitchesProvider(*Session.Get())) { TraceServices::FProviderReadScopeLock ScopedLock(*ContextSwitchesProvider); uint32 SystemThreadId; if (ContextSwitchesProvider->GetSystemThreadId(ThreadInfo.Id, SystemThreadId)) { Output = SystemThreadId; bFound = true; } } } })
47 Если (!bFound)
49   Записывает в OutError значение LOCTEXT("NoCoreEventFound", "No core event with this name was found!")
50   Возвращает false
53 Возвращает true
```

<a id="sym-972786"></a>

## UE::Insights::ContextSwitches::FCoreEventNameFilterValueConverter::Convert::__anon29ed88a00102

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesFilterConverters.cpp, строка 29 · function

```
UE::Insights::ContextSwitches::FCoreEventNameFilterValueConverter::Convert::__anon29ed88a00102(const TraceServices::FThreadInfo& ThreadInfo)
```

Лямбда AST · строки 29–44

```
28 Захват лямбды — [&Input, &Output, &Session, &bFound]
30 Если (!bFound && FCString::Stricmp(*Input, ThreadInfo.Name) == 0)
32   Если (const TraceServices::IContextSwitchesProvider* ContextSwitchesProvider = TraceServices::ReadContextSwitchesProvider(*Session.Get()))
34     Объявляет — TraceServices::FProviderReadScopeLock ScopedLock(*ContextSwitchesProvider);
36     Объявляет — uint32 SystemThreadId;
37     Если (ContextSwitchesProvider->GetSystemThreadId(ThreadInfo.Id, SystemThreadId))
39       Записывает в Output значение SystemThreadId
40       Записывает в bFound значение true
```

<a id="sym-972787"></a>

## UE::Insights::ContextSwitches::FCoreEventNameFilterValueConverter::GetTooltipText

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesFilterConverters.cpp, строка 58 · function

```
FText UE::Insights::ContextSwitches::FCoreEventNameFilterValueConverter::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "FCoreEventNameFilterValueConverterTooltip", "Enter the exact name of the core event.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает LOCTEXT("FCoreEventNameFilterValueConverterTooltip", "Enter the exact name of the core event.")
```

<a id="sym-972788"></a>

## UE::Insights::ContextSwitches::FCoreEventNameFilterValueConverter::GetHintText

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesFilterConverters.cpp, строка 65 · function

```
FText UE::Insights::ContextSwitches::FCoreEventNameFilterValueConverter::GetHintText() const
```

AST · строки 65–69

```
68 Возвращает FText::FromString(TEXT("GameThread"))
```

<a id="sym-972789"></a>

## UE::Insights::ContextSwitches::FCoreEventNameFilterValueConverter::Convert

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesFilterConverters.h, строка 20 · prototype

```
bool UE::Insights::ContextSwitches::FCoreEventNameFilterValueConverter::Convert(const FString & Input,int64 & Output,FText & OutError) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972785)

<a id="sym-972790"></a>

## UE::Insights::ContextSwitches::FCoreEventNameFilterValueConverter::GetTooltipText

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesFilterConverters.h, строка 21 · prototype

```
FText UE::Insights::ContextSwitches::FCoreEventNameFilterValueConverter::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972787)

<a id="sym-972791"></a>

## UE::Insights::ContextSwitches::FCoreEventNameFilterValueConverter::GetHintText

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesFilterConverters.h, строка 22 · prototype

```
FText UE::Insights::ContextSwitches::FCoreEventNameFilterValueConverter::GetHintText() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972788)

<a id="sym-972792"></a>

## UE::Insights::ContextSwitches::FContextSwitchesStateCommands::FContextSwitchesStateCommands

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 41 · function

```
UE::Insights::ContextSwitches::FContextSwitchesStateCommands::FContextSwitchesStateCommands()
```

AST · строки 41–48

```
42 Инициализирует — : TCommands<FContextSwitchesStateCommands>( TEXT("ContextSwitchesStateCommands"), NSLOCTEXT("Contexts", "ContextSwitchesStateCommands", "Insights - Context Switches"), NAME_None, FInsightsStyle::GetStyleSetName())
47 Пустое тело функции.
```

<a id="sym-972793"></a>

## UE::Insights::ContextSwitches::FContextSwitchesStateCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 54 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UE::Insights::ContextSwitches::FContextSwitchesStateCommands::RegisterCommands()
```

AST · строки 54–109

```
56 Вызывает UI_COMMAND(Command_ShowCpuCoreTracks, "CPU Core Tracks", "Shows/hides the CPU Core tracks.", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Alt, EKeys::C))
62 Вызывает UI_COMMAND(Command_ShowContextSwitches, "Context Switches", "Shows/hides the context switches on top of CPU timing tracks.", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Shift, EKeys::C))
68 Вызывает UI_COMMAND(Command_ShowOverlays, "Overlays", "Extends the visualization of context switches over the CPU timing tracks.", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Shift, EKeys::O))
74 Вызывает UI_COMMAND(Command_ShowExtendedLines, "Extended Lines", "Shows/hides the extended vertical lines at edges of each context switch event.", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Shift, EKeys::L))
80 Вызывает UI_COMMAND(Command_ShowNonTargetProcessEvents, "Non-Target Process Events", "Shows/hides the CPU Core events that do not belong to the target process.", EUserInterfaceActionType::ToggleButton, FInputChord())
86 Вызывает UI_COMMAND(Command_NavigateToCpuThreadEvent, "Go To CPU Thread Track", "Selects the context switch event in the corresponding CPU Thread track.", EUserInterfaceActionType::Button, FInputChord(/*EModifierKey::Control, EKeys::Tab*/))
92 Вызывает UI_COMMAND(Command_DockCpuThreadTrackToBottom, "Dock CPU Thread Track To Bottom", "Docks the corresponding CPU Thread track to the bottom of the Timing view.", EUserInterfaceActionType::Button, FInputChord())
98 Вызывает UI_COMMAND(Command_NavigateToCpuCoreEvent, "Go To CPU Core Track", "Selects the timing event in the corresponding CPU Core track.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::Tab))
104 Вызывает UI_COMMAND(Command_DockCpuCoreTrackToTop, "Dock CPU Core Track To Top", "Docks the corresponding CPU Core track to the top of the Timing view.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-972794"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::FContextSwitchesSharedState

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 116 · function

```
UE_ENABLE_OPTIMIZATION_SHIP UE::Insights::ContextSwitches::FContextSwitchesSharedState::FContextSwitchesSharedState(TimingProfiler::STimingView * InTimingView)
```

AST · строки 116–123

```
117 Инициализирует — : TimingViewSession(InTimingView) , ThreadsSerial(0) , CpuCoresSerial(0) , bSyncWithProviders(true) , TimingViewSettings(MakeShared<FTimingViewLocalSettings>())
122 Пустое тело функции.
```

<a id="sym-972795"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::OnBeginSession

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 127 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::OnBeginSession(Timing::ITimingViewSession & InSession)
```

AST · строки 127–153

```
129 Если (&InSession != TimingViewSession)
131   Если (InSession.GetName() == FInsightsManagerTabs::TimingProfilerTabId)
133     Записывает в TimingViewSession значение &InSession
134     Вызывает AddCommands()
136     Записывает в TimingViewSettings значение MakeShared<FTimingViewPersistentSettings>(InSession.GetName())
138   Иначе
140     Завершает вызов без значения
144 Вызывает CpuCoreTimingTracks.Reset()
145 Вызывает ContextSwitchesTimingTracks.Reset()
147 Записывает в ThreadsSerial значение 0
148 Записывает в CpuCoresSerial значение 0
150 Записывает в bSyncWithProviders значение true
152 Записывает в TargetTimingEvent значение nullptr
```

<a id="sym-972796"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::OnEndSession

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 157 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::OnEndSession(Timing::ITimingViewSession & InSession)
```

AST · строки 157–174

```
159 Если (&InSession != TimingViewSession)
161   Завершает вызов без значения
164 Вызывает CpuCoreTimingTracks.Reset()
165 Вызывает ContextSwitchesTimingTracks.Reset()
167 Записывает в ThreadsSerial значение 0
168 Записывает в CpuCoresSerial значение 0
170 Записывает в bSyncWithProviders значение false
172 Записывает в TargetTimingEvent значение nullptr
173 Записывает в TimingViewSession значение nullptr
```

<a id="sym-972797"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Tick

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 178 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::Tick(Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 178–203

```
180 Если (&InSession != TimingViewSession)
182   Завершает вызов без значения
185 Если (bSyncWithProviders && AreContextSwitchesAvailable())
187   Если (AreCpuCoreTracksVisible())
189     Вызывает AddCpuCoreTracks()
192   Если (AreContextSwitchesVisible())
194     Вызывает AddContextSwitchesChildTracks()
197   Если (FInsightsManager::Get()->IsAnalysisComplete())
200     Записывает в bSyncWithProviders значение false
```

<a id="sym-972798"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::ExtendCpuTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 207 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::ExtendCpuTracksFilterMenu(Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

AST · строки 207–227

```
209 Если (&InSession != TimingViewSession)
211   Завершает вызов без значения
214 Вызывает BuildSubMenu(InMenuBuilder)
```

<a id="sym-972799"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::BuildSubMenu

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 231 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::BuildSubMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 231–242

```
233 Вызывает InMenuBuilder.BeginSection("ContextSwitches", LOCTEXT("ContextMenu_Section_ContextSwitches", "Context Switches"))
235 Вызывает InMenuBuilder.AddMenuEntry(FContextSwitchesStateCommands::Get().Command_ShowCpuCoreTracks)
236 Вызывает InMenuBuilder.AddMenuEntry(FContextSwitchesStateCommands::Get().Command_ShowNonTargetProcessEvents)
237 Вызывает InMenuBuilder.AddMenuEntry(FContextSwitchesStateCommands::Get().Command_ShowContextSwitches)
238 Вызывает InMenuBuilder.AddMenuEntry(FContextSwitchesStateCommands::Get().Command_ShowOverlays)
239 Вызывает InMenuBuilder.AddMenuEntry(FContextSwitchesStateCommands::Get().Command_ShowExtendedLines)
241 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-972800"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::AddQuickFindFilters

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 246 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::AddQuickFindFilters(TSharedPtr<FFilterConfigurator> FilterConfigurator)
```

AST · строки 246–267

```
248 Объявляет — using namespace UE::Insights;
250 Объявляет — TSharedPtr<TArray<TSharedPtr<IFilterOperator>>> CoreEventNameFilterOperators = MakeShared<TArray<TSharedPtr<IFilterOperator>>>();
251 Вызывает CoreEventNameFilterOperators->Add(StaticCastSharedRef<IFilterOperator>(MakeShared<FFilterOperator<int64>>(EFilterOperator::Eq, TEXT("Is"), [](int64 lhs, int64 rhs) { return lhs == rhs; })))
253 Объявляет — TSharedRef<FFilterWithSuggestions> TimerNameFilter = MakeShared<FFilterWithSuggestions>( static_cast<int32>(EFilterField::CoreEventName), LOCTEXT("CoreEventName", "Core Event Name"), LOCTEXT("CoreEventName", "Core Event Name"), EFilterDataType::StringInt64Pair, MakeShared<FCoreEventNameFilterValueConverter>(), CoreEventNameFilterOperators);
261 Вызывает TimerNameFilter->SetCallback([this](const FString& Text, TArray<FString>& OutSuggestions) { this->PopulateCoreEventNameSuggestionList(Text, OutSuggestions); })
266 Вызывает FilterConfigurator->Add(TimerNameFilter)
```

<a id="sym-972801"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::AddQuickFindFilters::__anon12dd6a870102

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 251 · function

```
UE::Insights::ContextSwitches::FContextSwitchesSharedState::AddQuickFindFilters::__anon12dd6a870102(int64 lhs, int64 rhs)
```

Лямбда AST · строки 251–251

```
251 Захват лямбды — []
251 Возвращает lhs == rhs
```

<a id="sym-972802"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::AddQuickFindFilters::__anon12dd6a870202

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 262 · function

```
UE::Insights::ContextSwitches::FContextSwitchesSharedState::AddQuickFindFilters::__anon12dd6a870202(const FString& Text, TArray<FString>& OutSuggestions)
```

Лямбда AST · строки 262–264

```
261 Захват лямбды — [this]
263 Вызывает this->PopulateCoreEventNameSuggestionList(Text, OutSuggestions)
```

<a id="sym-972803"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::PopulateCoreEventNameSuggestionList

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 271 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::PopulateCoreEventNameSuggestionList(const FString & Text,TArray<FString> & OutSuggestions)
```

AST · строки 271–286

```
273 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
274 Если (Session.IsValid())
276   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
277   Объявляет — const TraceServices::IThreadProvider& ThreadProvider = TraceServices::ReadThreadProvider(*Session.Get());
278   Вызывает ThreadProvider.EnumerateThreads([&Text, &OutSuggestions](const TraceServices::FThreadInfo& ThreadInfo) { if (FCString::Stristr(ThreadInfo.Name, *Text)) { OutSuggestions.Add(ThreadInfo.Name); } })
```

<a id="sym-972804"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::PopulateCoreEventNameSuggestionList::__anon12dd6a870302

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 279 · function

```
UE::Insights::ContextSwitches::FContextSwitchesSharedState::PopulateCoreEventNameSuggestionList::__anon12dd6a870302(const TraceServices::FThreadInfo& ThreadInfo)
```

Лямбда AST · строки 279–284

```
278 Захват лямбды — [&Text, &OutSuggestions]
280 Если (FCString::Stristr(ThreadInfo.Name, *Text))
282   Вызывает OutSuggestions.Add(ThreadInfo.Name)
```

<a id="sym-972805"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::AddCommands

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 290 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::AddCommands()
```

AST · строки 290–352

```
292 Вызывает FContextSwitchesStateCommands::Register()
294 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
296 Если (!TimingView.IsValid())
298   Завершает вызов без значения
300 Объявляет — TSharedPtr<FUICommandList> CommandList = TimingView->GetCommandList();
301 Вызывает ensure(CommandList.IsValid())
303 Вызывает CommandList->MapAction( FContextSwitchesStateCommands::Get().Command_ShowCpuCoreTracks, FExecuteAction::CreateSP(this, &FContextSwitchesSharedState::Command_ShowCpuCoreTracks_Execute), FCanExecuteAction::CreateSP(this, &FContextSwitchesSharedState::Command_ShowCpuCoreTracks_CanExecute), FIsActionChecked::CreateSP(this, &FContextSwitchesSharedState::Command_ShowCpuCoreTracks_IsChecked))
309 Вызывает CommandList->MapAction( FContextSwitchesStateCommands::Get().Command_ShowNonTargetProcessEvents, FExecuteAction::CreateSP(this, &FContextSwitchesSharedState::Command_ShowNonTargetProcessEvents_Execute), FCanExecuteAction::CreateSP(this, &FContextSwitchesSharedState::Command_ShowNonTargetProcessEvents_CanExecute), FIsActionChecked::CreateSP(this, &FContextSwitchesSharedState::Command_ShowNonTargetProcessEvents_IsChecked))
315 Вызывает CommandList->MapAction( FContextSwitchesStateCommands::Get().Command_ShowContextSwitches, FExecuteAction::CreateSP(this, &FContextSwitchesSharedState::Command_ShowContextSwitches_Execute), FCanExecuteAction::CreateSP(this, &FContextSwitchesSharedState::Command_ShowContextSwitches_CanExecute), FIsActionChecked::CreateSP(this, &FContextSwitchesSharedState::Command_ShowContextSwitches_IsChecked))
321 Вызывает CommandList->MapAction( FContextSwitchesStateCommands::Get().Command_ShowOverlays, FExecuteAction::CreateSP(this, &FContextSwitchesSharedState::Command_ShowOverlays_Execute), FCanExecuteAction::CreateSP(this, &FContextSwitchesSharedState::Command_ShowOverlays_CanExecute), FIsActionChecked::CreateSP(this, &FContextSwitchesSharedState::Command_ShowOverlays_IsChecked))
327 Вызывает CommandList->MapAction( FContextSwitchesStateCommands::Get().Command_ShowExtendedLines, FExecuteAction::CreateSP(this, &FContextSwitchesSharedState::Command_ShowExtendedLines_Execute), FCanExecuteAction::CreateSP(this, &FContextSwitchesSharedState::Command_ShowExtendedLines_CanExecute), FIsActionChecked::CreateSP(this, &FContextSwitchesSharedState::Command_ShowExtendedLines_IsChecked))
333 Вызывает CommandList->MapAction( FContextSwitchesStateCommands::Get().Command_NavigateToCpuThreadEvent, FExecuteAction::CreateSP(this, &FContextSwitchesSharedState::Command_NavigateToCpuThreadEvent_Execute), FCanExecuteAction::CreateSP(this, &FContextSwitchesSharedState::Command_NavigateToCpuThreadEvent_CanExecute))
338 Вызывает CommandList->MapAction( FContextSwitchesStateCommands::Get().Command_DockCpuThreadTrackToBottom, FExecuteAction::CreateSP(this, &FContextSwitchesSharedState::Command_DockCpuThreadTrackToBottom_Execute), FCanExecuteAction::CreateSP(this, &FContextSwitchesSharedState::Command_DockCpuThreadTrackToBottom_CanExecute))
343 Вызывает CommandList->MapAction( FContextSwitchesStateCommands::Get().Command_NavigateToCpuCoreEvent, FExecuteAction::CreateSP(this, &FContextSwitchesSharedState::Command_NavigateToCpuCoreEvent_Execute), FCanExecuteAction::CreateSP(this, &FContextSwitchesSharedState::Command_NavigateToCpuCoreEvent_CanExecute))
348 Вызывает CommandList->MapAction( FContextSwitchesStateCommands::Get().Command_DockCpuCoreTrackToTop, FExecuteAction::CreateSP(this, &FContextSwitchesSharedState::Command_DockCpuCoreTrackToTop_Execute), FCanExecuteAction::CreateSP(this, &FContextSwitchesSharedState::Command_DockCpuCoreTrackToTop_CanExecute))
```

<a id="sym-972806"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::AreContextSwitchesAvailable

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 356 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::AreContextSwitchesAvailable() const
```

AST · строки 356–359

```
358 Возвращает FContextSwitchesProfilerManager::Get()->IsAvailable()
```

<a id="sym-972807"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::AddCpuCoreTracks

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 363 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::AddCpuCoreTracks()
```

AST · строки 363–407

```
365 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
367 Если (!TimingView.IsValid())
369   Завершает вызов без значения
372 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
373 Если (!Session.IsValid())
375   Завершает вызов без значения
378 Если (const TraceServices::IContextSwitchesProvider* ContextSwitchesProvider = TraceServices::ReadContextSwitchesProvider(*Session.Get()))
380   Объявляет — TraceServices::FProviderReadScopeLock ScopedLock(*ContextSwitchesProvider);
382   Объявляет — const uint64 NewCpuCoresSerial = ContextSwitchesProvider->GetCpuCoresSerial();
383   Если (NewCpuCoresSerial != CpuCoresSerial)
385     Записывает в CpuCoresSerial значение NewCpuCoresSerial
387     Вызывает ContextSwitchesProvider->EnumerateCpuCores( [this, TimingView] (const TraceServices::FCpuCoreInfo& CpuCoreInfo) { TSharedPtr<FCpuCoreTimingTrack>* TrackPtrPtr = CpuCoreTimingTracks.Find(CpuCoreInfo.CoreNumber); if (TrackPtrPtr == nullptr) { const FString TrackName = FString::Printf(TEXT("Core %u"), CpuCoreInfo.CoreNumber); TSharedPtr<FCpuCoreTimingTrack> Track = MakeShared<FCpuCoreTimingTrack>(*this, TrackName, CpuCoreInfo.CoreNumber); const int32 Order = FTimingTrackOrder::Cpu - 1024 + CpuCoreInfo.CoreNumber; Track->SetOrder(Order); CpuCoreTimingTracks.Add(CpuCoreInfo.CoreNumber, Track); TimingView->AddScrollableTrack(Track); } } )
```

<a id="sym-972808"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::AddCpuCoreTracks::__anon12dd6a870402

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 390 · function

```
UE::Insights::ContextSwitches::FContextSwitchesSharedState::AddCpuCoreTracks::__anon12dd6a870402(const TraceServices::FCpuCoreInfo& CpuCoreInfo)
```

Лямбда AST · строки 390–403

```
388 Захват лямбды — [this, TimingView]
391 Объявляет — TSharedPtr<FCpuCoreTimingTrack>* TrackPtrPtr = CpuCoreTimingTracks.Find(CpuCoreInfo.CoreNumber);
392 Если (TrackPtrPtr == nullptr)
394   Объявляет — const FString TrackName = FString::Printf(TEXT("Core %u"), CpuCoreInfo.CoreNumber);
395   Объявляет — TSharedPtr<FCpuCoreTimingTrack> Track = MakeShared<FCpuCoreTimingTrack>(*this, TrackName, CpuCoreInfo.CoreNumber);
397   Объявляет — const int32 Order = FTimingTrackOrder::Cpu - 1024 + CpuCoreInfo.CoreNumber;
398   Вызывает Track->SetOrder(Order)
400   Вызывает CpuCoreTimingTracks.Add(CpuCoreInfo.CoreNumber, Track)
401   Вызывает TimingView->AddScrollableTrack(Track)
```

<a id="sym-972809"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::RemoveCpuCoreTracks

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 411 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::RemoveCpuCoreTracks()
```

AST · строки 411–425

```
413 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
414 Записывает в CpuCoresSerial значение 0
416 Если (TimingView)
418   Перебор — for (const auto& KV : CpuCoreTimingTracks)
420     Вызывает TimingView->RemoveTrack(KV.Value)
424 Вызывает CpuCoreTimingTracks.Reset()
```

<a id="sym-972810"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::AddContextSwitchesChildTracks

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 429 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::AddContextSwitchesChildTracks()
```

AST · строки 429–458

```
433 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
434 Если (!TimingView.IsValid())
436   Завершает вызов без значения
439 Объявляет — TSharedPtr<TimingProfiler::FThreadTimingSharedState> TimingSharedState = TimingView->GetThreadTimingSharedState();
441 Если (!TimingSharedState.IsValid())
443   Завершает вызов без значения
446 Объявляет — const TMap<uint32, TSharedPtr<TimingProfiler::FCpuTimingTrack>>& CpuTracks = TimingSharedState->GetAllCpuTracks();
448 Перебор — for (const TPair<uint32, TSharedPtr<TimingProfiler::FCpuTimingTrack>>& MapEntry : CpuTracks)
450   Объявляет — const TSharedPtr<TimingProfiler::FCpuTimingTrack>& CpuTrack = MapEntry.Value;
451   Если (CpuTrack.IsValid() && !CpuTrack->FindChildTrackOfType<FContextSwitchesTimingTrack>().IsValid())
453     Объявляет — TSharedRef<FContextSwitchesTimingTrack> ContextSwitchesTrack = MakeShared<FContextSwitchesTimingTrack>(*this, TEXT("Context Switches"), CpuTrack->GetTimelineIndex(), CpuTrack->GetThreadId());
454     Вызывает ContextSwitchesTrack->SetParentTrack(CpuTrack)
455     Вызывает CpuTrack->AddChildTrack(ContextSwitchesTrack)
```

<a id="sym-972811"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::RemoveContextSwitchesChildTracks

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 462 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::RemoveContextSwitchesChildTracks()
```

AST · строки 462–491

```
464 Записывает в ThreadsSerial значение 0
466 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
467 Если (!TimingView.IsValid())
469   Завершает вызов без значения
471 Объявляет — TSharedPtr<TimingProfiler::FThreadTimingSharedState> TimingSharedState = TimingView->GetThreadTimingSharedState();
473 Если (!TimingSharedState.IsValid())
475   Завершает вызов без значения
478 Объявляет — const TMap<uint32, TSharedPtr<TimingProfiler::FCpuTimingTrack>>& CpuTracks = TimingSharedState->GetAllCpuTracks();
480 Перебор — for (const TPair<uint32, TSharedPtr<TimingProfiler::FCpuTimingTrack>>& MapEntry : CpuTracks)
482   Объявляет — const TSharedPtr<TimingProfiler::FCpuTimingTrack>& CpuTrack = MapEntry.Value;
483   Если (CpuTrack.IsValid())
485     Если (TSharedPtr<FContextSwitchesTimingTrack> ChildTrack = CpuTrack->FindChildTrackOfType<FContextSwitchesTimingTrack>())
487       Вызывает CpuTrack->RemoveChildTrack(ChildTrack.ToSharedRef())
```

<a id="sym-972812"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::SetCpuCoreTracksVisible

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 495 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::SetCpuCoreTracksVisible(bool bOnOff)
```

AST · строки 495–510

```
497 Если (AreCpuCoreTracksVisible() != bOnOff)
499   Вызывает TimingViewSettings->SetToggleOption(FTimingViewSettings::Option_ShowCpuCoreTracks, bOnOff)
501   Если (bOnOff)
503     Вызывает AddCpuCoreTracks()
505   Иначе
507     Вызывает RemoveCpuCoreTracks()
```

<a id="sym-972813"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::SetContextSwitchesVisible

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 514 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::SetContextSwitchesVisible(bool bOnOff)
```

AST · строки 514–529

```
516 Если (AreContextSwitchesVisible() != bOnOff)
518   Вызывает TimingViewSettings->SetToggleOption(FTimingViewSettings::Option_ShowContextSwitches, bOnOff)
520   Если (bOnOff)
522     Вызывает AddContextSwitchesChildTracks()
524   Иначе
526     Вызывает RemoveContextSwitchesChildTracks()
```

<a id="sym-972814"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::SetOverlaysVisible

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 533 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::SetOverlaysVisible(bool bOnOff)
```

Передаёт управление TimingViewSettings->SetToggleOption с аргументами FTimingViewSettings::Option_ShowContextSwitchOverlays, bOnOff. Сам вызов записан как отдельная инструкция.

AST · строки 533–536

```
535 Вызывает TimingViewSettings->SetToggleOption(FTimingViewSettings::Option_ShowContextSwitchOverlays, bOnOff)
```

<a id="sym-972815"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::SetExtendedLinesVisible

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 540 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::SetExtendedLinesVisible(bool bOnOff)
```

Передаёт управление TimingViewSettings->SetToggleOption с аргументами FTimingViewSettings::Option_ShowContextSwitchExtendedLines, bOnOff. Сам вызов записан как отдельная инструкция.

AST · строки 540–543

```
542 Вызывает TimingViewSettings->SetToggleOption(FTimingViewSettings::Option_ShowContextSwitchExtendedLines, bOnOff)
```

<a id="sym-972816"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::SetNonTargetProcessEventsVisible

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 547 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::SetNonTargetProcessEventsVisible(bool bOnOff)
```

AST · строки 547–567

```
549 Если (AreNonTargetProcessEventsVisible() != bOnOff)
551   Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
552   Объявляет — const TSharedPtr<ITimingEventFilter> EventFilter = TimingView->GetEventFilter();
553   Перебор — for (auto Track : CpuCoreTimingTracks)
555     Вызывает Track.Value->SetDirtyFlag()
556     Если (!bOnOff && EventFilter)
558       Если (EventFilter->FilterTrack(*Track.Value))
560         Вызывает TimingView->ResetEventFilter()
565   Вызывает TimingViewSettings->SetToggleOption(FTimingViewSettings::Option_ShowNonTargetProcessEvents, bOnOff)
```

<a id="sym-972817"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::IsValidCpuCoreEventSelected

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 571 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::IsValidCpuCoreEventSelected() const
```

AST · строки 571–583

```
573 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
574 Если (TimingView == nullptr)
576   Возвращает false
578 Если (TargetTimingEvent.IsValid())
580   Возвращает TargetTimingEvent->Is<FCpuCoreTimingEvent>()
582 Возвращает TimingView->GetSelectedEvent().IsValid() && TimingView->GetSelectedEvent()->Is<FCpuCoreTimingEvent>()
```

<a id="sym-972818"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::IsValidContextSwitchEventSelected

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 587 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::IsValidContextSwitchEventSelected() const
```

AST · строки 587–599

```
589 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
590 Если (TimingView == nullptr)
592   Возвращает false
594 Если (TargetTimingEvent.IsValid())
596   Возвращает TargetTimingEvent->Is<FContextSwitchTimingEvent>()
598 Возвращает TimingView->GetSelectedEvent().IsValid() && TimingView->GetSelectedEvent()->Is<FContextSwitchTimingEvent>()
```

<a id="sym-972819"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_NavigateToCpuThreadEvent_Execute

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 603 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_NavigateToCpuThreadEvent_Execute()
```

AST · строки 603–641

```
605 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
607 Если (TimingView && ensure(IsValidCpuCoreEventSelected()))
609   Если (!TargetTimingEvent.IsValid())
611     Записывает в TargetTimingEvent значение TimingView->GetSelectedEvent()
614   Если (ensure(TargetTimingEvent.IsValid() && TargetTimingEvent->Is<FCpuCoreTimingEvent>()))
616     Объявляет — const FCpuCoreTimingEvent& CpuCoreEvent = TargetTimingEvent->As<FCpuCoreTimingEvent>();
617     Объявляет — const uint32 SystemThreadId = CpuCoreEvent.GetSystemThreadId();
618     Объявляет — uint32 ThreadId;
619     Объявляет — const TCHAR* ThreadName;
620     Вызывает GetThreadInfo(SystemThreadId, ThreadId, ThreadName)
621     Если (ThreadId != ~0)
623       Объявляет — TSharedPtr<TimingProfiler::FThreadTimingTrack> ThreadTimingTrack = GetThreadTimingTrack(ThreadId);
624       Если (ThreadTimingTrack.IsValid() && ThreadTimingTrack->IsVisible())
626         Вызывает TimingView->SelectTimingTrack(ThreadTimingTrack, true)
627         Если (TSharedPtr<FContextSwitchesTimingTrack> ContextSwitchesTrack = ThreadTimingTrack->FindChildTrackOfType<FContextSwitchesTimingTrack>())
629           Объявляет — TSharedPtr<const ITimingEvent> FoundEvent = ContextSwitchesTrack->SearchEvent( FTimingEventSearchParameters(CpuCoreEvent.GetStartTime(), CpuCoreEvent.GetEndTime(), ETimingEventSearchFlags::StopAtFirstMatch));
632           Если (FoundEvent.IsValid())
634             Вызывает TimingView->SelectTimingEvent(FoundEvent, true)
```

<a id="sym-972820"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_NavigateToCpuThreadEvent_CanExecute

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 645 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_NavigateToCpuThreadEvent_CanExecute() const
```

AST · строки 645–675

```
647 Если (!AreContextSwitchesAvailable() || !AreContextSwitchesVisible() || !IsValidCpuCoreEventSelected())
649   Возвращает false
652 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
654 Если (TimingView && IsValidCpuCoreEventSelected())
656   Если (TargetTimingEvent.IsValid() && TargetTimingEvent->Is<FCpuCoreTimingEvent>())
658     Объявляет — const FCpuCoreTimingEvent& CpuCoreEvent = TargetTimingEvent->As<FCpuCoreTimingEvent>();
659     Объявляет — const uint32 SystemThreadId = CpuCoreEvent.GetSystemThreadId();
660     Объявляет — uint32 ThreadId;
661     Объявляет — const TCHAR* ThreadName;
662     Вызывает GetThreadInfo(SystemThreadId, ThreadId, ThreadName)
663     Если (ThreadId != ~0)
665       Объявляет — TSharedPtr<TimingProfiler::FThreadTimingTrack> ThreadTimingTrack = GetThreadTimingTrack(ThreadId);
666       Если (ThreadTimingTrack.IsValid() && ThreadTimingTrack->IsVisible())
668         Возвращает true
674 Возвращает false
```

<a id="sym-972821"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_DockCpuThreadTrackToBottom_Execute

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 679 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_DockCpuThreadTrackToBottom_Execute()
```

AST · строки 679–712

```
681 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
683 Если (TimingView && ensure(IsValidCpuCoreEventSelected()))
685   Если (!TargetTimingEvent.IsValid())
687     Записывает в TargetTimingEvent значение TimingView->GetSelectedEvent()
690   Если (ensure(TargetTimingEvent.IsValid() && TargetTimingEvent->Is<FCpuCoreTimingEvent>()))
692     Объявляет — const FCpuCoreTimingEvent& CpuCoreEvent = TargetTimingEvent->As<FCpuCoreTimingEvent>();
693     Объявляет — const uint32 SystemThreadId = CpuCoreEvent.GetSystemThreadId();
694     Объявляет — uint32 ThreadId;
695     Объявляет — const TCHAR* ThreadName;
696     Вызывает GetThreadInfo(SystemThreadId, ThreadId, ThreadName)
697     Если (ThreadId != ~0)
699       Объявляет — TSharedPtr<TimingProfiler::FThreadTimingTrack> ThreadTimingTrack = GetThreadTimingTrack(ThreadId);
700       Если (ThreadTimingTrack.IsValid())
702         Вызывает TimingView->ChangeTrackLocation(ThreadTimingTrack.ToSharedRef(), ETimingTrackLocation::BottomDocked)
703         Если (!ThreadTimingTrack->IsVisible())
705           Вызывает ThreadTimingTrack->Show()
706           Вызывает TimingView->HandleTrackVisibilityChanged()
```

<a id="sym-972822"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_NavigateToCpuCoreEvent_Execute

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 716 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_NavigateToCpuCoreEvent_Execute()
```

AST · строки 716–748

```
718 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
720 Если (TimingView && ensure(IsValidContextSwitchEventSelected()))
722   Если (!TargetTimingEvent.IsValid())
724     Записывает в TargetTimingEvent значение TimingView->GetSelectedEvent()
727   Если (ensure(TargetTimingEvent.IsValid() && TargetTimingEvent->Is<FContextSwitchTimingEvent>()))
729     Объявляет — const FContextSwitchTimingEvent& ContextSwitchEvent = TargetTimingEvent->As<FContextSwitchTimingEvent>();
730     Объявляет — const uint32 CoreNumber = ContextSwitchEvent.GetCoreNumber();
731     Если (CoreNumber != ~0)
733       Объявляет — TSharedPtr<FCpuCoreTimingTrack> CpuCoreTimingTrack = GetCpuCoreTimingTrack(CoreNumber);
734       Если (CpuCoreTimingTrack.IsValid() && CpuCoreTimingTrack->IsVisible())
736         Вызывает TimingView->SelectTimingTrack(CpuCoreTimingTrack, true)
737         Объявляет — TSharedPtr<const ITimingEvent> FoundEvent = CpuCoreTimingTrack->SearchEvent( FTimingEventSearchParameters(ContextSwitchEvent.GetStartTime(), ContextSwitchEvent.GetEndTime(), ETimingEventSearchFlags::StopAtFirstMatch));
740         Если (FoundEvent.IsValid())
742           Вызывает TimingView->SelectTimingEvent(FoundEvent, true)
```

<a id="sym-972823"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_DockCpuCoreTrackToTop_Execute

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 752 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_DockCpuCoreTrackToTop_Execute()
```

AST · строки 752–785

```
754 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
756 Если (TimingView && ensure(IsValidContextSwitchEventSelected()))
758   Если (!TargetTimingEvent.IsValid())
760     Записывает в TargetTimingEvent значение TimingView->GetSelectedEvent()
763   Если (ensure(TargetTimingEvent.IsValid() && TargetTimingEvent->Is<FContextSwitchTimingEvent>()))
765     Объявляет — const FContextSwitchTimingEvent& ContextSwitchEvent = TargetTimingEvent->As<FContextSwitchTimingEvent>();
766     Объявляет — const uint32 CoreNumber = ContextSwitchEvent.GetCoreNumber();
767     Если (CoreNumber != ~0)
769       Объявляет — TSharedPtr<FCpuCoreTimingTrack> CpuCoreTimingTrack = GetCpuCoreTimingTrack(CoreNumber);
770       Если (CpuCoreTimingTrack.IsValid())
772         Если (TimingView->CanChangeTrackLocation(CpuCoreTimingTrack.ToSharedRef(), ETimingTrackLocation::TopDocked))
774           Вызывает TimingView->ChangeTrackLocation(CpuCoreTimingTrack.ToSharedRef(), ETimingTrackLocation::TopDocked)
776         Если (!CpuCoreTimingTrack->IsVisible())
778           Вызывает CpuCoreTimingTrack->Show()
779           Вызывает TimingView->HandleTrackVisibilityChanged()
```

<a id="sym-972824"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::GetThreadInfo

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 789 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::GetThreadInfo(uint32 InSystemThreadId,uint32 & OutThreadId,const TCHAR * & OutThreadName) const
```

AST · строки 789–812

```
791 Записывает в OutThreadId значение ~0
792 Записывает в OutThreadName значение TEXT("Unknown Thread")
794 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
795 Если (Session.IsValid())
797   Объявляет — uint32 ThreadId = 0;
798   Объявляет — bool bIsValidThreadId = false;
799   Если (const TraceServices::IContextSwitchesProvider* ContextSwitchesProvider = TraceServices::ReadContextSwitchesProvider(*Session.Get()))
801     Объявляет — TraceServices::FProviderReadScopeLock ScopedLock(*ContextSwitchesProvider);
802     Записывает в bIsValidThreadId значение ContextSwitchesProvider->GetThreadId(InSystemThreadId, ThreadId)
804   Если (bIsValidThreadId)
806     Объявляет — const TraceServices::IThreadProvider& ThreadProvider = TraceServices::ReadThreadProvider(*Session.Get());
807     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
808     Записывает в OutThreadId значение ThreadId
809     Записывает в OutThreadName значение ThreadProvider.GetThreadName(ThreadId)
```

<a id="sym-972825"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::GetThreadTimingTrack

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 816 · function

```
TSharedPtr<TimingProfiler::FThreadTimingTrack> UE::Insights::ContextSwitches::FContextSwitchesSharedState::GetThreadTimingTrack(uint32 ThreadId) const
```

AST · строки 816–836

```
818 Объявляет — TSharedPtr<TimingProfiler::FThreadTimingTrack> FoundTrack;
819 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
821 Если (TimingView)
823   Вызывает TimingView->EnumerateAllTracks([&FoundTrack, ThreadId](TSharedPtr<FBaseTimingTrack>& Track) -> bool { if (Track->Is<TimingProfiler::FThreadTimingTrack>() && Track->As<TimingProfiler::FThreadTimingTrack>().GetThreadId() == ThreadId) { FoundTrack = StaticCastSharedPtr<TimingProfiler::FThreadTimingTrack>(Track); return false; } return true; })
835 Возвращает FoundTrack
```

<a id="sym-972826"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::GetThreadTimingTrack::__anon12dd6a870502

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 824 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::GetThreadTimingTrack::__anon12dd6a870502(TSharedPtr<FBaseTimingTrack>& Track)
```

Лямбда AST · строки 824–832

```
823 Захват лямбды — [&FoundTrack, ThreadId]
825 Если (Track->Is<TimingProfiler::FThreadTimingTrack>() && Track->As<TimingProfiler::FThreadTimingTrack>().GetThreadId() == ThreadId)
828   Записывает в FoundTrack значение StaticCastSharedPtr<TimingProfiler::FThreadTimingTrack>(Track)
829   Возвращает false
831 Возвращает true
```

<a id="sym-972827"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::GetCpuCoreTimingTrack

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 840 · function

```
TSharedPtr<FCpuCoreTimingTrack> UE::Insights::ContextSwitches::FContextSwitchesSharedState::GetCpuCoreTimingTrack(uint32 CoreNumber) const
```

AST · строки 840–860

```
842 Объявляет — TSharedPtr<FCpuCoreTimingTrack> FoundTrack;
843 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
845 Если (TimingView)
847   Вызывает TimingView->EnumerateAllTracks([&FoundTrack, CoreNumber](TSharedPtr<FBaseTimingTrack>& Track) -> bool { if (Track->Is<FCpuCoreTimingTrack>() && Track->As<FCpuCoreTimingTrack>().GetCoreNumber() == CoreNumber) { FoundTrack = StaticCastSharedPtr<FCpuCoreTimingTrack>(Track); return false; } return true; })
859 Возвращает FoundTrack
```

<a id="sym-972828"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::GetCpuCoreTimingTrack::__anon12dd6a870602

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 848 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::GetCpuCoreTimingTrack::__anon12dd6a870602(TSharedPtr<FBaseTimingTrack>& Track)
```

Лямбда AST · строки 848–856

```
847 Захват лямбды — [&FoundTrack, CoreNumber]
849 Если (Track->Is<FCpuCoreTimingTrack>() && Track->As<FCpuCoreTimingTrack>().GetCoreNumber() == CoreNumber)
852   Записывает в FoundTrack значение StaticCastSharedPtr<FCpuCoreTimingTrack>(Track)
853   Возвращает false
855 Возвращает true
```

<a id="sym-972829"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::GetTimingView

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.cpp, строка 864 · function

```
TSharedPtr<TimingProfiler::STimingView> UE::Insights::ContextSwitches::FContextSwitchesSharedState::GetTimingView()
```

AST · строки 864–869

```
866 Объявляет — using namespace UE::Insights::TimingProfiler;
867 Объявляет — TSharedPtr<STimingProfilerWindow> Window = FTimingProfilerManager::Get()->GetProfilerWindow();
868 Возвращает Window.IsValid() ? Window->GetTimingView() : nullptr
```

<a id="sym-972830"></a>

## UE::Insights::ContextSwitches::FContextSwitchesStateCommands::FContextSwitchesStateCommands

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 42 · prototype

```
UE::Insights::ContextSwitches::FContextSwitchesStateCommands::FContextSwitchesStateCommands()
```

[Разбор связанной реализации](symbols-0973.md#sym-972792)

<a id="sym-972831"></a>

## UE::Insights::ContextSwitches::FContextSwitchesStateCommands::~FContextSwitchesStateCommands

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 43 · prototype

```
UE::Insights::ContextSwitches::FContextSwitchesStateCommands::~FContextSwitchesStateCommands()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-972832"></a>

## UE::Insights::ContextSwitches::FContextSwitchesStateCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 44 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesStateCommands::RegisterCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-972833"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::ITimingViewSettings::~ITimingViewSettings

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 69 · prototype

```
UE::Insights::ContextSwitches::FContextSwitchesSharedState::ITimingViewSettings::~ITimingViewSettings()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-972834"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::ITimingViewSettings::IsToggleOptionEnabled

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 71 · prototype

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::ITimingViewSettings::IsToggleOptionEnabled(const TCHAR * Key) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-972835"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::ITimingViewSettings::SetToggleOption

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 72 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::ITimingViewSettings::SetToggleOption(const TCHAR * Key,bool Value)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-972836"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::FTimingViewPersistentSettings::FTimingViewPersistentSettings

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 78 · function

```
UE::Insights::ContextSwitches::FContextSwitchesSharedState::FTimingViewPersistentSettings::FTimingViewPersistentSettings(const FName & InTimingViewName)
```

AST · строки 78–81

```
79 Инициализирует — : Settings(GetInsightsSettings().GetOrCreateTimingViewSettings(InTimingViewName))
80 Пустое тело функции.
```

<a id="sym-972837"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::FTimingViewPersistentSettings::~FTimingViewPersistentSettings

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 83 · prototype

```
UE::Insights::ContextSwitches::FContextSwitchesSharedState::FTimingViewPersistentSettings::~FTimingViewPersistentSettings()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-972838"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::FTimingViewPersistentSettings::GetName

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 85 · function

```
const FName & UE::Insights::ContextSwitches::FContextSwitchesSharedState::FTimingViewPersistentSettings::GetName() const
```

Возвращает результат Settings.GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85–88

```
87 Возвращает Settings.GetName()
```

<a id="sym-972839"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::FTimingViewPersistentSettings::IsToggleOptionEnabled

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 92 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::FTimingViewPersistentSettings::IsToggleOptionEnabled(const TCHAR * Key) const
```

Возвращает результат Settings.IsToggleOptionEnabled с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает Settings.IsToggleOptionEnabled(Key)
```

<a id="sym-972840"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::FTimingViewPersistentSettings::SetToggleOption

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 96 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::FTimingViewPersistentSettings::SetToggleOption(const TCHAR * Key,bool Value)
```

AST · строки 96–99

```
98 Вызывает GetInsightsSettings().SetAndSaveTimingViewToggleOption(GetName(), Key, Value)
```

<a id="sym-972841"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::FTimingViewPersistentSettings::GetInsightsSettings

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 102 · function

```
FInsightsSettings & UE::Insights::ContextSwitches::FContextSwitchesSharedState::FTimingViewPersistentSettings::GetInsightsSettings()
```

Границы Ctags · строки 102–105

```
104 Возвращает UE::Insights::FInsightsManager::Get()->GetSettings()
```

<a id="sym-972842"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::FTimingViewPersistentSettings::GetInsightsSettings

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 106 · function

```
const FInsightsSettings & UE::Insights::ContextSwitches::FContextSwitchesSharedState::FTimingViewPersistentSettings::GetInsightsSettings() const
```

Границы Ctags · строки 106–109

```
108 Возвращает UE::Insights::FInsightsManager::Get()->GetSettings()
```

<a id="sym-972843"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::FTimingViewLocalSettings::FTimingViewLocalSettings

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 118 · function

```
UE::Insights::ContextSwitches::FContextSwitchesSharedState::FTimingViewLocalSettings::FTimingViewLocalSettings()
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-972844"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::FTimingViewLocalSettings::~FTimingViewLocalSettings

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 119 · prototype

```
UE::Insights::ContextSwitches::FContextSwitchesSharedState::FTimingViewLocalSettings::~FTimingViewLocalSettings()
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-972845"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::FTimingViewLocalSettings::IsToggleOptionEnabled

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 121 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::FTimingViewLocalSettings::IsToggleOptionEnabled(const TCHAR * Key) const
```

Возвращает результат Settings.IsToggleOptionEnabled с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает Settings.IsToggleOptionEnabled(Key)
```

<a id="sym-972846"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::FTimingViewLocalSettings::SetToggleOption

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 122 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::FTimingViewLocalSettings::SetToggleOption(const TCHAR * Key,bool Value)
```

Передаёт управление Settings.SetToggleOption с аргументами Key, Value. Сам вызов записан как отдельная инструкция.

AST · строки 122–122

```
122 Вызывает Settings.SetToggleOption(Key, Value)
```

<a id="sym-972847"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::FContextSwitchesSharedState

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 129 · prototype

```
UE::Insights::ContextSwitches::FContextSwitchesSharedState::FContextSwitchesSharedState(TimingProfiler::STimingView * InTimingView)
```

Реализация для этой записи пока не установлена.

<a id="sym-972848"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::~FContextSwitchesSharedState

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 130 · prototype

```
UE::Insights::ContextSwitches::FContextSwitchesSharedState::~FContextSwitchesSharedState()
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-972849"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::OnBeginSession

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 135 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::OnBeginSession(Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0973.md#sym-972795)

<a id="sym-972850"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::OnEndSession

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 136 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::OnEndSession(Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0973.md#sym-972796)

<a id="sym-972851"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Tick

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 137 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::Tick(Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0973.md#sym-972797)

<a id="sym-972852"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::ExtendCpuTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 138 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::ExtendCpuTracksFilterMenu(Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0973.md#sym-972798)

<a id="sym-972853"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::AddQuickFindFilters

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 139 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::AddQuickFindFilters(TSharedPtr<FFilterConfigurator> FilterConfigurator)
```

[Разбор связанной реализации](symbols-0973.md#sym-972800)

<a id="sym-972854"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::GetTimingView

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 143 · prototype

```
TSharedPtr<TimingProfiler::STimingView> UE::Insights::ContextSwitches::FContextSwitchesSharedState::GetTimingView()
```

[Разбор связанной реализации](symbols-0973.md#sym-972829)

<a id="sym-972855"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::AreContextSwitchesAvailable

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 145 · prototype

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::AreContextSwitchesAvailable() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972806)

<a id="sym-972856"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::AreCpuCoreTracksVisible

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 147 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::AreCpuCoreTracksVisible() const
```

Возвращает результат TimingViewSettings->IsToggleOptionEnabled с аргументами FTimingViewSettings::Option_ShowCpuCoreTracks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–147

```
147 Возвращает TimingViewSettings->IsToggleOptionEnabled(FTimingViewSettings::Option_ShowCpuCoreTracks)
```

<a id="sym-972857"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::ShowCpuCoreTracks

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 148 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::ShowCpuCoreTracks()
```

Передаёт управление SetCpuCoreTracksVisible с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 148–148

```
148 Вызывает SetCpuCoreTracksVisible(true)
```

<a id="sym-972858"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::HideCpuCoreTracks

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 149 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::HideCpuCoreTracks()
```

Передаёт управление SetCpuCoreTracksVisible с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 149–149

```
149 Вызывает SetCpuCoreTracksVisible(false)
```

<a id="sym-972859"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::ToggleCpuCoreTracks

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 150 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::ToggleCpuCoreTracks()
```

AST · строки 150–150

```
150 Вызывает SetCpuCoreTracksVisible(!AreCpuCoreTracksVisible())
```

<a id="sym-972860"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::SetCpuCoreTracksVisible

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 151 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::SetCpuCoreTracksVisible(bool bOnOff)
```

[Разбор связанной реализации](symbols-0973.md#sym-972812)

<a id="sym-972861"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::AreContextSwitchesVisible

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 153 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::AreContextSwitchesVisible() const
```

Возвращает результат TimingViewSettings->IsToggleOptionEnabled с аргументами FTimingViewSettings::Option_ShowContextSwitches. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает TimingViewSettings->IsToggleOptionEnabled(FTimingViewSettings::Option_ShowContextSwitches)
```

<a id="sym-972862"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::ShowContextSwitches

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 154 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::ShowContextSwitches()
```

Передаёт управление SetContextSwitchesVisible с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 154–154

```
154 Вызывает SetContextSwitchesVisible(true)
```

<a id="sym-972863"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::HideContextSwitches

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 155 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::HideContextSwitches()
```

Передаёт управление SetContextSwitchesVisible с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 155–155

```
155 Вызывает SetContextSwitchesVisible(false)
```

<a id="sym-972864"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::ToggleContextSwitches

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 156 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::ToggleContextSwitches()
```

AST · строки 156–156

```
156 Вызывает SetContextSwitchesVisible(!AreContextSwitchesVisible())
```

<a id="sym-972865"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::SetContextSwitchesVisible

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 157 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::SetContextSwitchesVisible(bool bOnOff)
```

[Разбор связанной реализации](symbols-0973.md#sym-972813)

<a id="sym-972866"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::AreOverlaysVisible

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 159 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::AreOverlaysVisible() const
```

Возвращает результат TimingViewSettings->IsToggleOptionEnabled с аргументами FTimingViewSettings::Option_ShowContextSwitchOverlays. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает TimingViewSettings->IsToggleOptionEnabled(FTimingViewSettings::Option_ShowContextSwitchOverlays)
```

<a id="sym-972867"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::ShowOverlays

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 160 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::ShowOverlays()
```

Передаёт управление SetOverlaysVisible с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 160–160

```
160 Вызывает SetOverlaysVisible(true)
```

<a id="sym-972868"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::HideOverlays

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 161 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::HideOverlays()
```

Передаёт управление SetOverlaysVisible с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 161–161

```
161 Вызывает SetOverlaysVisible(false)
```

<a id="sym-972869"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::ToggleOverlays

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 162 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::ToggleOverlays()
```

AST · строки 162–162

```
162 Вызывает SetOverlaysVisible(!AreOverlaysVisible())
```

<a id="sym-972870"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::SetOverlaysVisible

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 163 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::SetOverlaysVisible(bool bOnOff)
```

[Разбор связанной реализации](symbols-0973.md#sym-972814)

<a id="sym-972871"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::AreExtendedLinesVisible

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 165 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::AreExtendedLinesVisible() const
```

Возвращает результат TimingViewSettings->IsToggleOptionEnabled с аргументами FTimingViewSettings::Option_ShowContextSwitchExtendedLines. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает TimingViewSettings->IsToggleOptionEnabled(FTimingViewSettings::Option_ShowContextSwitchExtendedLines)
```

<a id="sym-972872"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::ShowExtendedLines

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 166 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::ShowExtendedLines()
```

Передаёт управление SetExtendedLinesVisible с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 166–166

```
166 Вызывает SetExtendedLinesVisible(true)
```

<a id="sym-972873"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::HideExtendedLines

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 167 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::HideExtendedLines()
```

Передаёт управление SetExtendedLinesVisible с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 167–167

```
167 Вызывает SetExtendedLinesVisible(false)
```

<a id="sym-972874"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::ToggleExtendedLines

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 168 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::ToggleExtendedLines()
```

AST · строки 168–168

```
168 Вызывает SetExtendedLinesVisible(!AreExtendedLinesVisible())
```

<a id="sym-972875"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::SetExtendedLinesVisible

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 169 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::SetExtendedLinesVisible(bool bOnOff)
```

[Разбор связанной реализации](symbols-0973.md#sym-972815)

<a id="sym-972876"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::AreNonTargetProcessEventsVisible

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 171 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::AreNonTargetProcessEventsVisible() const
```

Возвращает результат TimingViewSettings->IsToggleOptionEnabled с аргументами FTimingViewSettings::Option_ShowNonTargetProcessEvents. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает TimingViewSettings->IsToggleOptionEnabled(FTimingViewSettings::Option_ShowNonTargetProcessEvents)
```

<a id="sym-972877"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::ShowNonTargetProcessEvents

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 172 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::ShowNonTargetProcessEvents()
```

Передаёт управление SetNonTargetProcessEventsVisible с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 172–172

```
172 Вызывает SetNonTargetProcessEventsVisible(true)
```

<a id="sym-972878"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::HideNonTargetProcessEvents

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 173 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::HideNonTargetProcessEvents()
```

Передаёт управление SetNonTargetProcessEventsVisible с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 173–173

```
173 Вызывает SetNonTargetProcessEventsVisible(false)
```

<a id="sym-972879"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::ToggleNonTargetProcessEvents

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 174 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::ToggleNonTargetProcessEvents()
```

AST · строки 174–174

```
174 Вызывает SetNonTargetProcessEventsVisible(!AreNonTargetProcessEventsVisible())
```

<a id="sym-972880"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::SetNonTargetProcessEventsVisible

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 175 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::SetNonTargetProcessEventsVisible(bool bOnOff)
```

[Разбор связанной реализации](symbols-0973.md#sym-972816)

<a id="sym-972881"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::SetTargetTimingEvent

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 177 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::SetTargetTimingEvent(const TSharedPtr<const ITimingEvent> InEvent)
```

Выполняет присваивание TargetTimingEvent из InEvent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 177–180

```
179 Записывает в TargetTimingEvent значение InEvent
```

<a id="sym-972882"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::AddCommands

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 182 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::AddCommands()
```

[Разбор связанной реализации](symbols-0973.md#sym-972805)

<a id="sym-972883"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::GetThreadInfo

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 184 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::GetThreadInfo(uint32 InSystemThreadId,uint32 & OutThreadId,const TCHAR * & OutThreadName) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972824)

<a id="sym-972884"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::GetThreadTimingTrack

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 185 · prototype

```
TSharedPtr<TimingProfiler::FThreadTimingTrack> UE::Insights::ContextSwitches::FContextSwitchesSharedState::GetThreadTimingTrack(uint32 ThreadId) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972825)

<a id="sym-972885"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::GetCpuCoreTimingTrack

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 186 · prototype

```
TSharedPtr<FCpuCoreTimingTrack> UE::Insights::ContextSwitches::FContextSwitchesSharedState::GetCpuCoreTimingTrack(uint32 CoreNumber) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972827)

<a id="sym-972886"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::AddCpuCoreTracks

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 189 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::AddCpuCoreTracks()
```

[Разбор связанной реализации](symbols-0973.md#sym-972807)

<a id="sym-972887"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::RemoveCpuCoreTracks

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 190 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::RemoveCpuCoreTracks()
```

[Разбор связанной реализации](symbols-0973.md#sym-972809)

<a id="sym-972888"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::AddContextSwitchesChildTracks

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 192 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::AddContextSwitchesChildTracks()
```

[Разбор связанной реализации](symbols-0973.md#sym-972810)

<a id="sym-972889"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::RemoveContextSwitchesChildTracks

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 193 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::RemoveContextSwitchesChildTracks()
```

[Разбор связанной реализации](symbols-0973.md#sym-972811)

<a id="sym-972890"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::BuildSubMenu

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 195 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::BuildSubMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0973.md#sym-972799)

<a id="sym-972891"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowCpuCoreTracks_Execute

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 197 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowCpuCoreTracks_Execute()
```

Передаёт управление ToggleCpuCoreTracks без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 197–197

```
197 Вызывает ToggleCpuCoreTracks()
```

<a id="sym-972892"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowCpuCoreTracks_CanExecute

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 198 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowCpuCoreTracks_CanExecute() const
```

Возвращает результат AreContextSwitchesAvailable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–198

```
198 Возвращает AreContextSwitchesAvailable()
```

<a id="sym-972893"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowCpuCoreTracks_IsChecked

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 199 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowCpuCoreTracks_IsChecked() const
```

Возвращает результат AreCpuCoreTracksVisible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–199

```
199 Возвращает AreCpuCoreTracksVisible()
```

<a id="sym-972894"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowContextSwitches_Execute

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 201 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowContextSwitches_Execute()
```

Передаёт управление ToggleContextSwitches без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 201–201

```
201 Вызывает ToggleContextSwitches()
```

<a id="sym-972895"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowContextSwitches_CanExecute

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 202 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowContextSwitches_CanExecute() const
```

Возвращает результат AreContextSwitchesAvailable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–202

```
202 Возвращает AreContextSwitchesAvailable()
```

<a id="sym-972896"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowContextSwitches_IsChecked

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 203 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowContextSwitches_IsChecked() const
```

Возвращает результат AreContextSwitchesVisible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает AreContextSwitchesVisible()
```

<a id="sym-972897"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowOverlays_Execute

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 205 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowOverlays_Execute()
```

Передаёт управление ToggleOverlays без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 205–205

```
205 Вызывает ToggleOverlays()
```

<a id="sym-972898"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowOverlays_CanExecute

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 206 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowOverlays_CanExecute() const
```

AST · строки 206–206

```
206 Возвращает AreContextSwitchesAvailable() && AreContextSwitchesVisible()
```

<a id="sym-972899"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowOverlays_IsChecked

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 207 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowOverlays_IsChecked() const
```

Возвращает результат AreOverlaysVisible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–207

```
207 Возвращает AreOverlaysVisible()
```

<a id="sym-972900"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowExtendedLines_Execute

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 209 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowExtendedLines_Execute()
```

Передаёт управление ToggleExtendedLines без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 209–209

```
209 Вызывает ToggleExtendedLines()
```

<a id="sym-972901"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowExtendedLines_CanExecute

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 210 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowExtendedLines_CanExecute() const
```

AST · строки 210–210

```
210 Возвращает AreContextSwitchesAvailable() && AreContextSwitchesVisible()
```

<a id="sym-972902"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowExtendedLines_IsChecked

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 211 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowExtendedLines_IsChecked() const
```

Возвращает результат AreExtendedLinesVisible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–211

```
211 Возвращает AreExtendedLinesVisible()
```

<a id="sym-972903"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowNonTargetProcessEvents_Execute

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 213 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowNonTargetProcessEvents_Execute()
```

Передаёт управление ToggleNonTargetProcessEvents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 213–213

```
213 Вызывает ToggleNonTargetProcessEvents()
```

<a id="sym-972904"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowNonTargetProcessEvents_CanExecute

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 214 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowNonTargetProcessEvents_CanExecute() const
```

AST · строки 214–214

```
214 Возвращает AreContextSwitchesAvailable() && AreCpuCoreTracksVisible()
```

<a id="sym-972905"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowNonTargetProcessEvents_IsChecked

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 215 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_ShowNonTargetProcessEvents_IsChecked() const
```

Возвращает результат AreNonTargetProcessEventsVisible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает AreNonTargetProcessEventsVisible()
```

<a id="sym-972906"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::IsValidCpuCoreEventSelected

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 217 · prototype

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::IsValidCpuCoreEventSelected() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972817)

<a id="sym-972907"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::IsValidContextSwitchEventSelected

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 218 · prototype

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::IsValidContextSwitchEventSelected() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972818)

<a id="sym-972908"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_NavigateToCpuThreadEvent_Execute

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 220 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_NavigateToCpuThreadEvent_Execute()
```

[Разбор связанной реализации](symbols-0973.md#sym-972819)

<a id="sym-972909"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_NavigateToCpuThreadEvent_CanExecute

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 221 · prototype

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_NavigateToCpuThreadEvent_CanExecute() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972820)

<a id="sym-972910"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_DockCpuThreadTrackToBottom_Execute

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 223 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_DockCpuThreadTrackToBottom_Execute()
```

[Разбор связанной реализации](symbols-0973.md#sym-972821)

<a id="sym-972911"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_DockCpuThreadTrackToBottom_CanExecute

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 224 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_DockCpuThreadTrackToBottom_CanExecute() const
```

AST · строки 224–224

```
224 Возвращает AreContextSwitchesAvailable() && AreContextSwitchesVisible() && IsValidCpuCoreEventSelected()
```

<a id="sym-972912"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_NavigateToCpuCoreEvent_Execute

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 226 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_NavigateToCpuCoreEvent_Execute()
```

[Разбор связанной реализации](symbols-0973.md#sym-972822)

<a id="sym-972913"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_NavigateToCpuCoreEvent_CanExecute

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 227 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_NavigateToCpuCoreEvent_CanExecute() const
```

AST · строки 227–227

```
227 Возвращает AreContextSwitchesAvailable() && AreCpuCoreTracksVisible() && IsValidContextSwitchEventSelected()
```

<a id="sym-972914"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_DockCpuCoreTrackToTop_Execute

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 229 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_DockCpuCoreTrackToTop_Execute()
```

[Разбор связанной реализации](symbols-0973.md#sym-972823)

<a id="sym-972915"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_DockCpuCoreTrackToTop_CanExecute

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 230 · function

```
bool UE::Insights::ContextSwitches::FContextSwitchesSharedState::Command_DockCpuCoreTrackToTop_CanExecute() const
```

AST · строки 230–230

```
230 Возвращает AreContextSwitchesAvailable() && AreCpuCoreTracksVisible() && IsValidContextSwitchEventSelected()
```

<a id="sym-972916"></a>

## UE::Insights::ContextSwitches::FContextSwitchesSharedState::PopulateCoreEventNameSuggestionList

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesSharedState.h, строка 232 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesSharedState::PopulateCoreEventNameSuggestionList(const FString & Text,TArray<FString> & OutSuggestions)
```

[Разбор связанной реализации](symbols-0973.md#sym-972803)

<a id="sym-972917"></a>

## UE::Insights::ContextSwitches::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.cpp, строка 28 · function

```
UE::Insights::ContextSwitches::INSIGHTS_IMPLEMENT_RTTI(FContextSwitchesTimingTrack)
```

Границы Ctags · строки 28–54

```
34 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
35 Если (!Session.IsValid())
37   Завершает вызов без значения
40 Если (const TraceServices::IContextSwitchesProvider* ContextSwitchesProvider = TraceServices::ReadContextSwitchesProvider(*Session.Get()))
42   Объявляет — TraceServices::FProviderReadScopeLock ScopedLock(*ContextSwitchesProvider);
44   Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
46   Вызывает ContextSwitchesProvider->EnumerateContextSwitches(ThreadId, Viewport.GetStartTime(), Viewport.GetEndTime(), [&Builder] (const TraceServices::FContextSwitch& ContextSwitch) { Builder.AddEvent(ContextSwitch.Start, ContextSwitch.End, 0, *FString::Printf(TEXT("Core %d"), ContextSwitch.CoreNumber), 0, 0); return TraceServices::EContextSwitchEnumerationResult::Continue; })
```

<a id="sym-972918"></a>

## UE::Insights::ContextSwitches::INSIGHTS_IMPLEMENT_RTTI::__anon226af5cc0102

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.cpp, строка 49 · function

```
UE::Insights::ContextSwitches::INSIGHTS_IMPLEMENT_RTTI::__anon226af5cc0102(const TraceServices::FContextSwitch& ContextSwitch)
```

Лямбда AST · строки 49–52

```
47 Захват лямбды — [&Builder]
50 Вызывает Builder.AddEvent(ContextSwitch.Start, ContextSwitch.End, 0, *FString::Printf(TEXT("Core %d"), ContextSwitch.CoreNumber), 0, 0)
51 Возвращает TraceServices::EContextSwitchEnumerationResult::Continue
```

<a id="sym-972919"></a>

## UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::BuildFilteredDrawState

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.cpp, строка 58 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::BuildFilteredDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

Передаёт управление BuildDrawState с аргументами Builder, Context. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает BuildDrawState(Builder, Context)
```

<a id="sym-972920"></a>

## UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::Draw

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.cpp, строка 65 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::Draw(const ITimingTrackDrawContext & Context) const
```

Передаёт управление DrawLineEvents с аргументами Context, 1.0f. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает DrawLineEvents(Context, 1.0f)
```

<a id="sym-972921"></a>

## UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::DrawLineEvents

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.cpp, строка 72 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::DrawLineEvents(const ITimingTrackDrawContext & Context,const float OffsetY) const
```

AST · строки 72–93

```
74 Объявляет — const FTimingViewDrawHelper& Helper = *static_cast<const FTimingViewDrawHelper*>(&Context.GetHelper());
76 Если ((Context.GetEventFilter().IsValid() && Context.GetEventFilter()->FilterTrack(*this)) || HasCustomFilter())
78   Вызывает Helper.DrawFadedLineEvents(GetDrawState(), *this, OffsetY, 0.1f)
80   Если (UpdateFilteredDrawStateOpacity())
82     Вызывает Helper.DrawLineEvents(GetFilteredDrawState(), *this, OffsetY)
84   Иначе
86     Вызывает Helper.DrawFadedLineEvents(GetFilteredDrawState(), *this, OffsetY, GetFilteredDrawStateOpacity())
89 Иначе
91   Вызывает Helper.DrawLineEvents(GetDrawState(), *this, OffsetY)
```

<a id="sym-972922"></a>

## UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::PostDraw

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.cpp, строка 97 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::PostDraw(const ITimingTrackDrawContext & Context) const
```

AST · строки 97–172

```
99 Если (SharedState.AreOverlaysVisible() || SharedState.AreExtendedLinesVisible())
101   Объявляет — float LineY1 = 0.0f;
102   Объявляет — float LineY2 = 0.0f;
103   Объявляет — ETimingTrackLocation LocalLocation = ETimingTrackLocation::None;
104   Объявляет — TSharedPtr<FBaseTimingTrack> LocalParentTrack = GetParentTrack().Pin();
105   Если (LocalParentTrack)
107     Записывает в LineY1 значение LocalParentTrack->GetPosY()
108     Записывает в LineY2 значение LineY1 + LocalParentTrack->GetHeight()
109     Записывает в LocalLocation значение LocalParentTrack->GetLocation()
111   Иначе
113     Записывает в LineY1 значение GetPosY()
114     Записывает в LineY2 значение LineY1 + GetHeight()
115     Записывает в LocalLocation значение GetLocation()
118   Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
119   Выбор ветви — switch (LocalLocation)
121     Ветка ETimingTrackLocation::Scrollable
123       Объявляет — const float TopY = Viewport.GetPosY() + Viewport.GetTopOffset();
124       Если (LineY1 < TopY)
126         Записывает в LineY1 значение TopY
128       Объявляет — const float BottomY = Viewport.GetPosY() + Viewport.GetHeight() - Viewport.GetBottomOffset();
129       Если (LineY2 > BottomY)
131         Записывает в LineY2 значение BottomY
133       Выходит из ближайшего цикла или switch — break;
135     Ветка ETimingTrackLocation::TopDocked
137       Объявляет — const float TopY = Viewport.GetPosY();
138       Если (LineY1 < TopY)
140         Записывает в LineY1 значение TopY
142       Объявляет — const float BottomY = Viewport.GetPosY() + Viewport.GetTopOffset();
143       Если (LineY2 > BottomY)
145         Записывает в LineY2 значение BottomY
147       Выходит из ближайшего цикла или switch — break;
149     Ветка ETimingTrackLocation::BottomDocked
151       Объявляет — const float TopY = Viewport.GetPosY() + Viewport.GetHeight() - Viewport.GetBottomOffset();
152       Если (LineY1 < TopY)
154         Записывает в LineY1 значение TopY
156       Объявляет — const float BottomY = Viewport.GetPosY() + Viewport.GetHeight();
157       Если (LineY2 > BottomY)
159         Записывает в LineY2 значение BottomY
161       Выходит из ближайшего цикла или switch — break;
165   Объявляет — const float LineH = LineY2 - LineY1;
166   Если (LineH > 0.0f)
168     Объявляет — const FTimingViewDrawHelper& Helper = *static_cast<const FTimingViewDrawHelper*>(&Context.GetHelper());
169     Вызывает Helper.DrawContextSwitchMarkers(GetDrawState(), LineY1, LineH, 0.25f, SharedState.AreOverlaysVisible(), SharedState.AreExtendedLinesVisible())
```

<a id="sym-972923"></a>

## UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::GetEvent

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.cpp, строка 176 · function

```
const TSharedPtr<const ITimingEvent> UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::GetEvent(double InTime,double SecondsPerPixel,int32 Depth) const
```

AST · строки 176–232

```
178 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
179 Если (!Session.IsValid())
181   Возвращает nullptr
184 Объявляет — TraceServices::FContextSwitch BestMatchContextSwitch;
185 Объявляет — double Delta = 2 * SecondsPerPixel;
187 Если (const TraceServices::IContextSwitchesProvider* ContextSwitchesProvider = TraceServices::ReadContextSwitchesProvider(*Session.Get()))
189   Объявляет — TraceServices::FProviderReadScopeLock ScopedLock(*ContextSwitchesProvider);
191   Вызывает ContextSwitchesProvider->EnumerateContextSwitches(ThreadId, InTime - Delta, InTime + Delta, [InTime, &BestMatchContextSwitch, &Delta] (const TraceServices::FContextSwitch& ContextSwitch) { if (ContextSwitch.Start <= InTime && ContextSwitch.End >= InTime) { BestMatchContextSwitch = ContextSwitch; Delta = 0.0f; return TraceServices::EContextSwitchEnumerationResult::Stop; } double DeltaLeft = InTime - ContextSwitch.End; if (DeltaLeft >= 0 && DeltaLeft < Delta) { Delta = DeltaLeft; BestMatchContextSwitch = ContextSwitch; } double DeltaRight = ContextSwitch.Start - InTime; if (DeltaRight >= 0 && DeltaRight < Delta) { Delta = DeltaRight; BestMatchContextSwitch = ContextSwitch; } return TraceServices::EContextSwitchEnumerationResult::Continue; })
219 Иначе
221   Возвращает nullptr
224 Если (Delta < 2 * SecondsPerPixel)
226   Объявляет — TSharedPtr<FContextSwitchTimingEvent> TimingEvent = MakeShared<FContextSwitchTimingEvent>(SharedThis(this), BestMatchContextSwitch.Start, BestMatchContextSwitch.End, 0);
227   Вызывает TimingEvent->SetCoreNumber(BestMatchContextSwitch.CoreNumber)
228   Возвращает TimingEvent
231 Возвращает nullptr
```

<a id="sym-972924"></a>

## UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::GetEvent::__anon226af5cc0202

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.cpp, строка 194 · function

```
UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::GetEvent::__anon226af5cc0202(const TraceServices::FContextSwitch& ContextSwitch)
```

Лямбда AST · строки 194–217

```
192 Захват лямбды — [InTime, &BestMatchContextSwitch, &Delta]
195 Если (ContextSwitch.Start <= InTime && ContextSwitch.End >= InTime)
197   Записывает в BestMatchContextSwitch значение ContextSwitch
198   Записывает в Delta значение 0.0f
199   Возвращает TraceServices::EContextSwitchEnumerationResult::Stop
202 Объявляет — double DeltaLeft = InTime - ContextSwitch.End;
203 Если (DeltaLeft >= 0 && DeltaLeft < Delta)
205   Записывает в Delta значение DeltaLeft
206   Записывает в BestMatchContextSwitch значение ContextSwitch
209 Объявляет — double DeltaRight = ContextSwitch.Start - InTime;
210 Если (DeltaRight >= 0 && DeltaRight < Delta)
212   Записывает в Delta значение DeltaRight
213   Записывает в BestMatchContextSwitch значение ContextSwitch
216 Возвращает TraceServices::EContextSwitchEnumerationResult::Continue
```

<a id="sym-972925"></a>

## UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::InitTooltip

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.cpp, строка 236 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

AST · строки 236–252

```
238 Если (!InTooltipEvent.CheckTrack(this) || !InTooltipEvent.Is<FContextSwitchTimingEvent>())
240   Завершает вызов без значения
243 Объявляет — const FContextSwitchTimingEvent& ContextSwitchEvent = InTooltipEvent.As<FContextSwitchTimingEvent>();
244 Вызывает InOutTooltip.AddTitle(FString::Printf(TEXT("Core %d"), ContextSwitchEvent.GetCoreNumber()))
246 Объявляет — using namespace UE::Insights;
247 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Start Time:"), FormatTimeAuto(InTooltipEvent.GetStartTime(), 6))
248 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("End Time:"), FormatTimeAuto(InTooltipEvent.GetEndTime(), 6))
249 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Duration:"), FormatTimeAuto(InTooltipEvent.GetDuration()))
251 Вызывает InOutTooltip.UpdateLayout()
```

<a id="sym-972926"></a>

## UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::BuildContextMenu

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.cpp, строка 256 · function

```
void UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::BuildContextMenu(FMenuBuilder & InOutMenuBuilder)
```

AST · строки 256–277

```
258 Если (SharedState.GetTimingView())
260   Объявляет — const TSharedPtr<const ITimingEvent> HoveredEvent = SharedState.GetTimingView()->GetHoveredEvent();
261   Если (HoveredEvent.IsValid() && &HoveredEvent->GetTrack().Get() == this && HoveredEvent->Is<FContextSwitchTimingEvent>())
265     Объявляет — const FContextSwitchTimingEvent& CpuCoreEvent = HoveredEvent->As<FContextSwitchTimingEvent>();
266     Объявляет — const uint32 CoreNumber = CpuCoreEvent.GetCoreNumber();
268     Вызывает SharedState.SetTargetTimingEvent(HoveredEvent)
270     Объявляет — FString SectionName = FString::Printf(TEXT("Core %d"), CoreNumber);
271     Вызывает InOutMenuBuilder.BeginSection("CpuCore", FText::FromString(SectionName))
272     Вызывает InOutMenuBuilder.AddMenuEntry(FContextSwitchesStateCommands::Get().Command_NavigateToCpuCoreEvent)
273     Вызывает InOutMenuBuilder.AddMenuEntry(FContextSwitchesStateCommands::Get().Command_DockCpuCoreTrackToTop)
274     Вызывает InOutMenuBuilder.EndSection()
```

<a id="sym-972927"></a>

## UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::SearchEvent

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.cpp, строка 281 · function

```
const TSharedPtr<const ITimingEvent> UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

AST · строки 281–328

```
283 Объявляет — TSharedPtr<const ITimingEvent> FoundEvent;
285 Вызывает TTimingEventSearch<TraceServices::FContextSwitch>::Search( InSearchParameters, // Search Predicate [this, &InSearchParameters] (TTimingEventSearch<TraceServices::FContextSwitch>::FContext& InContext) { TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession(); if (Session.IsValid()) { if (const TraceServices::IContextSwitchesProvider* ContextSwitchesProvider = TraceServices::ReadContextSwitchesProvider(*Session.Get())) { TraceServices::FProviderReadScopeLock ScopedLock(*ContextSwitchesProvider); ContextSwitchesProvider->EnumerateContextSwitches(ThreadId, InSearchParameters.StartTime, InSearchParameters.EndTime, [&InContext] (const TraceServices::FContextSwitch& ContextSwitchEvent) { InContext.Check(ContextSwitchEvent.Start, ContextSwitchEvent.End, 0, ContextSwitchEvent); return InContext.ShouldContinueSearching() ? TraceServices::EContextSwitchEnumerationResult::Continue : TraceServices::EContextSwitchEnumerationResult::Stop; }); } } }, // Filter Predicate TTimingEventSearch<TraceServices::FContextSwitch>::NoFilter, // Found Predicate [this, &FoundEvent] (double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const TraceServices::FContextSwitch& InEvent) { FoundEvent = MakeShared<FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth, InEvent.CoreNumber); }, // Payload Matched Predicate TTimingEventSearch<TraceServices::FContextSwitch>::NoMatch )
327 Возвращает FoundEvent
```

<a id="sym-972928"></a>

## UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::SearchEvent::__anon226af5cc0302

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.cpp, строка 292 · function

```
UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::SearchEvent::__anon226af5cc0302(TTimingEventSearch<TraceServices::FContextSwitch>::FContext& InContext)
```

Лямбда AST · строки 292–310

```
290 Захват лямбды — [this, &InSearchParameters]
293 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
294 Если (Session.IsValid())
296   Если (const TraceServices::IContextSwitchesProvider* ContextSwitchesProvider = TraceServices::ReadContextSwitchesProvider(*Session.Get()))
298     Объявляет — TraceServices::FProviderReadScopeLock ScopedLock(*ContextSwitchesProvider);
299     Вызывает ContextSwitchesProvider->EnumerateContextSwitches(ThreadId, InSearchParameters.StartTime, InSearchParameters.EndTime, [&InContext] (const TraceServices::FContextSwitch& ContextSwitchEvent) { InContext.Check(ContextSwitchEvent.Start, ContextSwitchEvent.End, 0, ContextSwitchEvent); return InContext.ShouldContinueSearching() ? TraceServices::EContextSwitchEnumerationResult::Continue : TraceServices::EContextSwitchEnumerationResult::Stop; })
```

<a id="sym-972929"></a>

## UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::SearchEvent::__anon226af5cc0302::__anon226af5cc0402

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.cpp, строка 302 · function

```
UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::SearchEvent::__anon226af5cc0302::__anon226af5cc0402(const TraceServices::FContextSwitch& ContextSwitchEvent)
```

Лямбда AST · строки 302–307

```
300 Захват лямбды — [&InContext]
303 Вызывает InContext.Check(ContextSwitchEvent.Start, ContextSwitchEvent.End, 0, ContextSwitchEvent)
304 Возвращает InContext.ShouldContinueSearching() ? TraceServices::EContextSwitchEnumerationResult::Continue : TraceServices::EContextSwitchEnumerationResult::Stop
```

<a id="sym-972930"></a>

## UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::SearchEvent::__anon226af5cc0502

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.cpp, строка 318 · function

```
UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::SearchEvent::__anon226af5cc0502(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const TraceServices::FContextSwitch& InEvent)
```

Лямбда AST · строки 318–320

```
316 Захват лямбды — [this, &FoundEvent]
319 Записывает в FoundEvent значение MakeShared<FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth, InEvent.CoreNumber)
```

<a id="sym-972931"></a>

## UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::FContextSwitchesTimingTrack

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.h, строка 26 · function

```
UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::FContextSwitchesTimingTrack(FContextSwitchesSharedState & InSharedState,const FString & InName,uint32 InTimelineIndex,uint32 InThreadId)
```

AST · строки 26–32

```
27 Инициализирует — : FTimingEventsTrack(InName) , SharedState(InSharedState) , TimelineIndex(InTimelineIndex) , ThreadId(InThreadId)
31 Пустое тело функции.
```

<a id="sym-972932"></a>

## UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::~FContextSwitchesTimingTrack

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.h, строка 34 · prototype

```
UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::~FContextSwitchesTimingTrack()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-972933"></a>

## UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::GetTimelineIndex

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.h, строка 36 · function

```
uint32 UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::GetTimelineIndex() const
```

AST · строки 36–36

```
36 Возвращает TimelineIndex
```

<a id="sym-972934"></a>

## UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::GetThreadId

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.h, строка 37 · function

```
uint32 UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::GetThreadId() const
```

AST · строки 37–37

```
37 Возвращает ThreadId
```

<a id="sym-972935"></a>

## UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::BuildDrawState

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.h, строка 39 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 60](symbols-0973.md#sym-972919)

<a id="sym-972936"></a>

## UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::BuildFilteredDrawState

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.h, строка 40 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::BuildFilteredDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0973.md#sym-972919)

<a id="sym-972937"></a>

## UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::Draw

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.h, строка 42 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::Draw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972920)

<a id="sym-972938"></a>

## UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::PostDraw

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.h, строка 43 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::PostDraw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972922)

<a id="sym-972939"></a>

## UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::InitTooltip

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.h, строка 45 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972925)

<a id="sym-972940"></a>

## UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::BuildContextMenu

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.h, строка 47 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0973.md#sym-972926)

<a id="sym-972941"></a>

## UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::SearchEvent

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.h, строка 49 · prototype

```
const TSharedPtr<const ITimingEvent> UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972927)

<a id="sym-972942"></a>

## UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::GetEvent

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.h, строка 52 · prototype

```
const TSharedPtr<const ITimingEvent> UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::GetEvent(double InTime,double SecondsPerPixel,int32 Depth) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972923)

<a id="sym-972943"></a>

## UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::DrawLineEvents

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/ContextSwitchesTimingTrack.h, строка 54 · prototype

```
void UE::Insights::ContextSwitches::FContextSwitchesTimingTrack::DrawLineEvents(const ITimingTrackDrawContext & Context,const float OffsetY=1.0f) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972921)

<a id="sym-972944"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrackFilterContext::FCpuCoreTimingTrackFilterContext

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 36 · function

```
UE::Insights::ContextSwitches::FCpuCoreTimingTrackFilterContext::FCpuCoreTimingTrackFilterContext(const FCpuCoreTimingTrack & InTrack)
```

AST · строки 36–39

```
37 Инициализирует — : Track(InTrack)
38 Пустое тело функции.
```

<a id="sym-972945"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrackFilterContext::~FCpuCoreTimingTrackFilterContext

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 40 · prototype

```
UE::Insights::ContextSwitches::FCpuCoreTimingTrackFilterContext::~FCpuCoreTimingTrackFilterContext()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-972946"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrackFilterContext::HasData

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 42 · function

```
bool UE::Insights::ContextSwitches::FCpuCoreTimingTrackFilterContext::HasData(int32 Key) const
```

AST · строки 42–55

```
44 Выбор ветви — switch (Key)
46   Ветка static_cast<int32>(EFilterField::StartTime)
47   Ветка static_cast<int32>(EFilterField::EndTime)
48   Ветка static_cast<int32>(EFilterField::Duration)
49   Ветка static_cast<int32>(EFilterField::TrackName)
50   Ветка static_cast<int32>(EFilterField::CoreEventName)
51     Возвращает true
52   Ветка default
53     Возвращает false
```

<a id="sym-972947"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrackFilterContext::GetDataType

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 57 · function

```
EFilterDataType UE::Insights::ContextSwitches::FCpuCoreTimingTrackFilterContext::GetDataType(int32 Key) const
```

AST · строки 57–72

```
59 Выбор ветви — switch (Key)
61   Ветка static_cast<int32>(EFilterField::StartTime)
62   Ветка static_cast<int32>(EFilterField::EndTime)
63   Ветка static_cast<int32>(EFilterField::Duration)
64     Возвращает EFilterDataType::Double
65   Ветка static_cast<int32>(EFilterField::TrackName)
66     Возвращает EFilterDataType::String
67   Ветка static_cast<int32>(EFilterField::CoreEventName)
68     Возвращает EFilterDataType::Int64
69   Ветка default
70     Возвращает EFilterDataType::Void
```

<a id="sym-972948"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrackFilterContext::GetDataAsInt64

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 74 · function

```
int64 UE::Insights::ContextSwitches::FCpuCoreTimingTrackFilterContext::GetDataAsInt64(int32 Key) const
```

AST · строки 74–81

```
76 Если (Key == static_cast<int32>(EFilterField::CoreEventName))
78   Возвращает int64(SystemThreadId)
80 Возвращает 0
```

<a id="sym-972949"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrackFilterContext::GetDataAsDouble

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 83 · function

```
double UE::Insights::ContextSwitches::FCpuCoreTimingTrackFilterContext::GetDataAsDouble(int32 Key) const
```

AST · строки 83–98

```
85 Если (Key == static_cast<int32>(EFilterField::StartTime))
87   Возвращает EventStartTime
89 Если (Key == static_cast<int32>(EFilterField::EndTime))
91   Возвращает EventEndTime
93 Если (Key == static_cast<int32>(EFilterField::Duration))
95   Возвращает EventEndTime - EventStartTime
97 Возвращает 0.0
```

<a id="sym-972950"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrackFilterContext::GetDataAsString

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 100 · function

```
const FString & UE::Insights::ContextSwitches::FCpuCoreTimingTrackFilterContext::GetDataAsString(int32 Key) const
```

Границы Ctags · строки 100–107

```
102 Если (Key == static_cast<int32>(EFilterField::TrackName))
104   Возвращает Track.GetName()
106 Возвращает EmptyString
```

<a id="sym-972951"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrackFilterContext::SetEvent

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 109 · function

```
void UE::Insights::ContextSwitches::FCpuCoreTimingTrackFilterContext::SetEvent(const TraceServices::FCpuCoreEvent & Event)
```

AST · строки 109–114

```
111 Записывает в EventStartTime значение Event.Start
112 Записывает в EventEndTime значение Event.End
113 Записывает в SystemThreadId значение Event.SystemThreadId
```

<a id="sym-972952"></a>

## UE::Insights::ContextSwitches::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 127 · function

```
UE::Insights::ContextSwitches::INSIGHTS_IMPLEMENT_RTTI(FCpuCoreTimingTrack)
```

Границы Ctags · строки 127–137

```
136 Пустое тело функции.
```

<a id="sym-972953"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::Reset

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 141 · function

```
void UE::Insights::ContextSwitches::FCpuCoreTimingTrack::Reset()
```

AST · строки 141–147

```
143 Записывает в NonTargetProcessEventsMaxDepth значение -1
144 Вызывает NonTargetProcessEventsDrawState->Reset()
146 Вызывает FTimingEventsTrack::Reset()
```

<a id="sym-972954"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::BuildDrawState

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 151 · function

```
void UE::Insights::ContextSwitches::FCpuCoreTimingTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 151–186

```
153 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
154 Если (!Session.IsValid())
156   Завершает вызов без значения
159 Если (const TraceServices::IContextSwitchesProvider* ContextSwitchesProvider = TraceServices::ReadContextSwitchesProvider(*Session.Get()))
161   Объявляет — TraceServices::FProviderReadScopeLock ScopedLock(*ContextSwitchesProvider);
163   Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
164   Объявляет — FTimingEventsTrackDrawStateBuilder NonTargetProcessEventsBuilder(*NonTargetProcessEventsDrawState, Viewport, Context.GetGeometry().Scale);
165   Объявляет — bool bShowNonTargetProcessEvents = SharedState.AreNonTargetProcessEventsVisible();
167   Вызывает ContextSwitchesProvider->EnumerateCpuCoreEvents(CoreNumber, Viewport.GetStartTime(), Viewport.GetEndTime(), [this, &Builder, &NonTargetProcessEventsBuilder, ContextSwitchesProvider, bShowNonTargetProcessEvents] (const TraceServices::FCpuCoreEvent& CpuCoreEvent) { uint32 ThreadId = 0; if (ContextSwitchesProvider->GetThreadId(CpuCoreEvent.SystemThreadId, ThreadId)) { this->AddCoreTimingEvent(Builder, CpuCoreEvent); } else if (bShowNonTargetProcessEvents) { this->AddCoreTimingEvent(NonTargetProcessEventsBuilder, CpuCoreEvent); } return TraceServices::EContextSwitchEnumerationResult::Continue; })
184   Записывает в NonTargetProcessEventsMaxDepth значение NonTargetProcessEventsBuilder.GetMaxDepth()
```

<a id="sym-972955"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::BuildDrawState::__anona1ce3c4e0102

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 170 · function

```
UE::Insights::ContextSwitches::FCpuCoreTimingTrack::BuildDrawState::__anona1ce3c4e0102(const TraceServices::FCpuCoreEvent& CpuCoreEvent)
```

Лямбда AST · строки 170–182

```
168 Захват лямбды — [this, &Builder, &NonTargetProcessEventsBuilder, ContextSwitchesProvider, bShowNonTargetProcessEvents]
171 Объявляет — uint32 ThreadId = 0;
172 Если (ContextSwitchesProvider->GetThreadId(CpuCoreEvent.SystemThreadId, ThreadId))
174   Вызывает this->AddCoreTimingEvent(Builder, CpuCoreEvent)
176 Иначе
176   Если (bShowNonTargetProcessEvents)
178     Вызывает this->AddCoreTimingEvent(NonTargetProcessEventsBuilder, CpuCoreEvent)
181 Возвращает TraceServices::EContextSwitchEnumerationResult::Continue
```

<a id="sym-972956"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::BuildFilteredDrawState

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 190 · function

```
void UE::Insights::ContextSwitches::FCpuCoreTimingTrack::BuildFilteredDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 190–283

```
192 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
193 Если (!Session.IsValid())
195   Завершает вызов без значения
198 Объявляет — const TSharedPtr<ITimingEventFilter> EventFilterPtr = Context.GetEventFilter();
199 Если (EventFilterPtr.IsValid() && EventFilterPtr->FilterTrack(*this))
201   Объявляет — bool bFilterOnlyByEventType = false;
202   Объявляет — uint64 FilterEventType = 0;
203   Если (EventFilterPtr->Is<FTimingEventFilterByEventType>())
205     Записывает в bFilterOnlyByEventType значение true
206     Объявляет — const FTimingEventFilterByEventType& EventFilter = EventFilterPtr->As<FTimingEventFilterByEventType>();
207     Записывает в FilterEventType значение EventFilter.GetEventType()
210   Если (bFilterOnlyByEventType)
212     Если (const TraceServices::IContextSwitchesProvider* ContextSwitchesProvider = TraceServices::ReadContextSwitchesProvider(*Session.Get()))
214       Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
215       Объявляет — bool bShowNonTargetProcessEvents = SharedState.AreNonTargetProcessEventsVisible();
217       Объявляет — TraceServices::FProviderReadScopeLock ScopedLock(*ContextSwitchesProvider);
218       Вызывает ContextSwitchesProvider->EnumerateCpuCoreEvents(CoreNumber, Viewport.GetStartTime(), Viewport.GetEndTime(), [this, &Builder, ContextSwitchesProvider, FilterEventType, bShowNonTargetProcessEvents] (const TraceServices::FCpuCoreEvent& CpuCoreEvent) { if (CpuCoreEvent.SystemThreadId != FilterEventType) { return TraceServices::EContextSwitchEnumerationResult::Continue; } uint32 ThreadId; if (!bShowNonTargetProcessEvents && !ContextSwitchesProvider->GetThreadId(CpuCoreEvent.SystemThreadId, ThreadId)) { return TraceServices::EContextSwitchEnumerationResult::Continue; } this->AddCoreTimingEvent(Builder, CpuCoreEvent); return TraceServices::EContextSwitchEnumerationResult::Continue; })
239   Иначе
245 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = SharedState.GetTimingView();
246 Если (!TimingView)
248   Завершает вызов без значения
251 Объявляет — TSharedPtr<FFilterConfigurator> FilterConfigurator = TimingView->GetFilterConfigurator();
252 Если (FilterConfigurator.IsValid() && !FilterConfigurator->IsEmpty())
254   Если (const TraceServices::IContextSwitchesProvider* ContextSwitchesProvider = TraceServices::ReadContextSwitchesProvider(*Session.Get()))
256     Объявляет — FCpuCoreTimingTrackFilterContext FilterContext(*this);
257     Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
258     Объявляет — bool bShowNonTargetProcessEvents = SharedState.AreNonTargetProcessEventsVisible();
260     Объявляет — TraceServices::FProviderReadScopeLock ScopedLock(*ContextSwitchesProvider);
261     Вызывает ContextSwitchesProvider->EnumerateCpuCoreEvents(CoreNumber, Viewport.GetStartTime(), Viewport.GetEndTime(), [this, &Builder, ContextSwitchesProvider, &FilterContext, &FilterConfigurator, bShowNonTargetProcessEvents] (const TraceServices::FCpuCoreEvent& CpuCoreEvent) { FilterContext.SetEvent(CpuCoreEvent); if (!FilterConfigurator->ApplyFilters(FilterContext)) { return TraceServices::EContextSwitchEnumerationResult::Continue; } uint32 ThreadId; if (!bShowNonTargetProcessEvents && !ContextSwitchesProvider->GetThreadId(CpuCoreEvent.SystemThreadId, ThreadId)) { return TraceServices::EContextSwitchEnumerationResult::Continue; } this->AddCoreTimingEvent(Builder, CpuCoreEvent); return TraceServices::EContextSwitchEnumerationResult::Continue; })
```

<a id="sym-972957"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::BuildFilteredDrawState::__anona1ce3c4e0202

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 221 · function

```
UE::Insights::ContextSwitches::FCpuCoreTimingTrack::BuildFilteredDrawState::__anona1ce3c4e0202(const TraceServices::FCpuCoreEvent& CpuCoreEvent)
```

Лямбда AST · строки 221–236

```
219 Захват лямбды — [this, &Builder, ContextSwitchesProvider, FilterEventType, bShowNonTargetProcessEvents]
222 Если (CpuCoreEvent.SystemThreadId != FilterEventType)
224   Возвращает TraceServices::EContextSwitchEnumerationResult::Continue
227 Объявляет — uint32 ThreadId;
228 Если (!bShowNonTargetProcessEvents && !ContextSwitchesProvider->GetThreadId(CpuCoreEvent.SystemThreadId, ThreadId))
230   Возвращает TraceServices::EContextSwitchEnumerationResult::Continue
233 Вызывает this->AddCoreTimingEvent(Builder, CpuCoreEvent)
235 Возвращает TraceServices::EContextSwitchEnumerationResult::Continue
```

<a id="sym-972958"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::BuildFilteredDrawState::__anona1ce3c4e0302

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 264 · function

```
UE::Insights::ContextSwitches::FCpuCoreTimingTrack::BuildFilteredDrawState::__anona1ce3c4e0302(const TraceServices::FCpuCoreEvent& CpuCoreEvent)
```

Лямбда AST · строки 264–280

```
262 Захват лямбды — [this, &Builder, ContextSwitchesProvider, &FilterContext, &FilterConfigurator, bShowNonTargetProcessEvents]
265 Вызывает FilterContext.SetEvent(CpuCoreEvent)
266 Если (!FilterConfigurator->ApplyFilters(FilterContext))
268   Возвращает TraceServices::EContextSwitchEnumerationResult::Continue
271 Объявляет — uint32 ThreadId;
272 Если (!bShowNonTargetProcessEvents && !ContextSwitchesProvider->GetThreadId(CpuCoreEvent.SystemThreadId, ThreadId))
274   Возвращает TraceServices::EContextSwitchEnumerationResult::Continue
277 Вызывает this->AddCoreTimingEvent(Builder, CpuCoreEvent)
279 Возвращает TraceServices::EContextSwitchEnumerationResult::Continue
```

<a id="sym-972959"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::AddCoreTimingEvent

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 287 · function

```
void UE::Insights::ContextSwitches::FCpuCoreTimingTrack::AddCoreTimingEvent(ITimingEventsTrackDrawStateBuilder & Builder,const TraceServices::FCpuCoreEvent & CpuCoreEvent)
```

AST · строки 287–307

```
289 Объявляет — constexpr uint32 EventDepth = 0;
290 Объявляет — const uint32 EventColor = FTimingEvent::ComputeEventColor(CpuCoreEvent.SystemThreadId);
291 Объявляет — const uint32 SystemThreadId = CpuCoreEvent.SystemThreadId;
293 Вызывает Builder.AddEvent(CpuCoreEvent.Start, CpuCoreEvent.End, EventDepth, EventColor, [SystemThreadId, &CpuCoreEvent, this](float Width) -> const FString { FString EventName = GetThreadName(SystemThreadId); const float MinWidth = static_cast<float>(EventName.Len()) * 4.0f + 32.0f; if (Width > MinWidth) { const double Duration = CpuCoreEvent.End - CpuCoreEvent.Start; FTimingEventsTrackDrawStateBuilder::AppendDurationToEventName(EventName, Duration); } return EventName; })
```

<a id="sym-972960"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::AddCoreTimingEvent::__anona1ce3c4e0402

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 295 · function

```
const FString UE::Insights::ContextSwitches::FCpuCoreTimingTrack::AddCoreTimingEvent::__anona1ce3c4e0402(float Width)
```

Лямбда AST · строки 295–306

```
294 Захват лямбды — [SystemThreadId, &CpuCoreEvent, this]
296 Объявляет — FString EventName = GetThreadName(SystemThreadId);
298 Объявляет — const float MinWidth = static_cast<float>(EventName.Len()) * 4.0f + 32.0f;
299 Если (Width > MinWidth)
301   Объявляет — const double Duration = CpuCoreEvent.End - CpuCoreEvent.Start;
302   Вызывает FTimingEventsTrackDrawStateBuilder::AppendDurationToEventName(EventName, Duration)
305 Возвращает EventName
```

<a id="sym-972961"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::Draw

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 311 · function

```
void UE::Insights::ContextSwitches::FCpuCoreTimingTrack::Draw(const ITimingTrackDrawContext & Context) const
```

AST · строки 311–318

```
313 Объявляет — const FTimingViewDrawHelper& Helper = *static_cast<const FTimingViewDrawHelper*>(&Context.GetHelper());
315 Вызывает Helper.DrawFadedEvents(*NonTargetProcessEventsDrawState, *this, 1.0f, 0.1f)
317 Вызывает FTimingEventsTrack::Draw(Context)
```

<a id="sym-972962"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::PostDraw

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 322 · function

```
void UE::Insights::ContextSwitches::FCpuCoreTimingTrack::PostDraw(const ITimingTrackDrawContext & Context) const
```

AST · строки 322–343

```
324 Перебор — for (const TSharedRef<FBaseTimingTrack>& Track : GetChildTracks())
326   Вызывает Track->PostDraw(Context)
329 Объявляет — const TSharedPtr<const ITimingEvent> SelectedEventPtr = Context.GetSelectedEvent();
330 Если (SelectedEventPtr.IsValid() && SelectedEventPtr->CheckTrack(this) && SelectedEventPtr->Is<FTimingEvent>())
334   Объявляет — const FTimingEvent& SelectedEvent = SelectedEventPtr->As<FTimingEvent>();
335   Объявляет — const ITimingViewDrawHelper& Helper = Context.GetHelper();
337   Объявляет — FString Str = FString::Printf(TEXT("%s (Duration.: %s)"), *GetThreadName(static_cast<uint32>(SelectedEvent.GetType())), *FormatTimeAuto(SelectedEvent.GetDuration()));
341   Вызывает DrawSelectedEventInfo(Str, Context.GetViewport(), Context.GetDrawContext(), Helper.GetWhiteBrush(), Helper.GetEventFont())
```

<a id="sym-972963"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::GetEvent

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 347 · function

```
const TSharedPtr<const ITimingEvent> UE::Insights::ContextSwitches::FCpuCoreTimingTrack::GetEvent(double InTime,double SecondsPerPixel,int32 Depth) const
```

AST · строки 347–418

```
349 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
350 Если (!Session.IsValid())
352   Возвращает nullptr
355 Объявляет — TraceServices::FCpuCoreEvent BestMatchEvent;
356 Объявляет — double Delta = 2 * SecondsPerPixel;
358 Если (const TraceServices::IContextSwitchesProvider* ContextSwitchesProvider = TraceServices::ReadContextSwitchesProvider(*Session.Get()))
360   Объявляет — TraceServices::FProviderReadScopeLock ScopedLock(*ContextSwitchesProvider);
362   Объявляет — bool bShowNonTargetProcessEvents = SharedState.AreNonTargetProcessEventsVisible();
364   Объявляет — auto ShouldShowEvent = [bShowNonTargetProcessEvents, ContextSwitchesProvider] (const TraceServices::FCpuCoreEvent& CpuCoreEvent) { uint32 ThreadId; if (!bShowNonTargetProcessEvents) { return ContextSwitchesProvider->GetThreadId(CpuCoreEvent.SystemThreadId, ThreadId); } return true; };
377   Вызывает ContextSwitchesProvider->EnumerateCpuCoreEvents(CoreNumber, InTime - Delta, InTime + Delta, [InTime, &BestMatchEvent, &Delta, ShouldShowEvent] (const TraceServices::FCpuCoreEvent& CpuCoreEvent) { if (CpuCoreEvent.Start <= InTime && CpuCoreEvent.End >= InTime && ShouldShowEvent(CpuCoreEvent)) { BestMatchEvent = CpuCoreEvent; Delta = 0.0f; return TraceServices::EContextSwitchEnumerationResult::Stop; } double DeltaLeft = InTime - CpuCoreEvent.End; if (DeltaLeft >= 0 && DeltaLeft < Delta && ShouldShowEvent(CpuCoreEvent)) { Delta = DeltaLeft; BestMatchEvent = CpuCoreEvent; } double DeltaRight = CpuCoreEvent.Start - InTime; if (DeltaRight >= 0 && DeltaRight < Delta && ShouldShowEvent(CpuCoreEvent)) { Delta = DeltaRight; BestMatchEvent = CpuCoreEvent; } return TraceServices::EContextSwitchEnumerationResult::Continue; })
405 Иначе
407   Возвращает nullptr
410 Если (Delta < 2 * SecondsPerPixel)
412   Объявляет — TSharedPtr<FCpuCoreTimingEvent> TimingEvent = MakeShared<FCpuCoreTimingEvent>(SharedThis(this), BestMatchEvent.Start, BestMatchEvent.End, 0);
413   Вызывает TimingEvent->SetSystemThreadId(BestMatchEvent.SystemThreadId)
414   Возвращает TimingEvent
417 Возвращает nullptr
```

<a id="sym-972964"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::GetEvent::__anona1ce3c4e0502

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 367 · function

```
UE::Insights::ContextSwitches::FCpuCoreTimingTrack::GetEvent::__anona1ce3c4e0502(const TraceServices::FCpuCoreEvent& CpuCoreEvent)
```

Лямбда AST · строки 367–375

```
365 Захват лямбды — [bShowNonTargetProcessEvents, ContextSwitchesProvider]
368 Объявляет — uint32 ThreadId;
369 Если (!bShowNonTargetProcessEvents)
371   Возвращает ContextSwitchesProvider->GetThreadId(CpuCoreEvent.SystemThreadId, ThreadId)
374 Возвращает true
```

<a id="sym-972965"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::GetEvent::__anona1ce3c4e0602

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 380 · function

```
UE::Insights::ContextSwitches::FCpuCoreTimingTrack::GetEvent::__anona1ce3c4e0602(const TraceServices::FCpuCoreEvent& CpuCoreEvent)
```

Лямбда AST · строки 380–403

```
378 Захват лямбды — [InTime, &BestMatchEvent, &Delta, ShouldShowEvent]
381 Если (CpuCoreEvent.Start <= InTime && CpuCoreEvent.End >= InTime && ShouldShowEvent(CpuCoreEvent))
383   Записывает в BestMatchEvent значение CpuCoreEvent
384   Записывает в Delta значение 0.0f
385   Возвращает TraceServices::EContextSwitchEnumerationResult::Stop
388 Объявляет — double DeltaLeft = InTime - CpuCoreEvent.End;
389 Если (DeltaLeft >= 0 && DeltaLeft < Delta && ShouldShowEvent(CpuCoreEvent))
391   Записывает в Delta значение DeltaLeft
392   Записывает в BestMatchEvent значение CpuCoreEvent
395 Объявляет — double DeltaRight = CpuCoreEvent.Start - InTime;
396 Если (DeltaRight >= 0 && DeltaRight < Delta && ShouldShowEvent(CpuCoreEvent))
398   Записывает в Delta значение DeltaRight
399   Записывает в BestMatchEvent значение CpuCoreEvent
402 Возвращает TraceServices::EContextSwitchEnumerationResult::Continue
```

<a id="sym-972966"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::SearchEvent

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 422 · function

```
const TSharedPtr<const ITimingEvent> UE::Insights::ContextSwitches::FCpuCoreTimingTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

AST · строки 422–434

```
424 Объявляет — TSharedPtr<const ITimingEvent> FoundEvent;
426 Вызывает FindCpuCoreTimingEvent(InSearchParameters, [this, &FoundEvent] (double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const TraceServices::FCpuCoreEvent& InEvent) { FoundEvent = MakeShared<FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth, InEvent.SystemThreadId); })
433 Возвращает FoundEvent
```

<a id="sym-972967"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::SearchEvent::__anona1ce3c4e0702

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 429 · function

```
UE::Insights::ContextSwitches::FCpuCoreTimingTrack::SearchEvent::__anona1ce3c4e0702(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const TraceServices::FCpuCoreEvent& InEvent)
```

Лямбда AST · строки 429–431

```
427 Захват лямбды — [this, &FoundEvent]
430 Записывает в FoundEvent значение MakeShared<FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth, InEvent.SystemThreadId)
```

<a id="sym-972968"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::FindCpuCoreTimingEvent

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 438 · function

```
bool UE::Insights::ContextSwitches::FCpuCoreTimingTrack::FindCpuCoreTimingEvent(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const TraceServices::FCpuCoreEvent &)> InFoundPredicate) const
```

AST · строки 438–507

```
442 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
443 Если (!Session.IsValid())
445   Возвращает false
448 Объявляет — FCpuCoreTimingTrackFilterContext FilterContext(*this);
450 Возвращает TTimingEventSearch<TraceServices::FCpuCoreEvent>::Search( InParameters, // Search Predicate [this, &InParameters] (TTimingEventSearch<TraceServices::FCpuCoreEvent>::FContext& InContext) { TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession(); if (Session.IsValid()) { if (const TraceServices::IContextSwitchesProvider* ContextSwitchesProvider = TraceServices::ReadContextSwitchesProvider(*Session.Get())) { TraceServices::FProviderReadScopeLock ScopedLock(*ContextSwitchesProvider); auto Callback = [&InContext] (const TraceServices::FCpuCoreEvent& CpuCoreEvent) { InContext.Check(CpuCoreEvent.Start, CpuCoreEvent.End, 0, CpuCoreEvent); return InContext.ShouldContinueSearching() ? TraceServices::EContextSwitchEnumerationResult::Continue : TraceServices::EContextSwitchEnumerationResult::Stop; }; if (InContext.GetParameters().SearchDirection == FTimingEventSearchParameters::ESearchDirection::Forward) { ContextSwitchesProvider->EnumerateCpuCoreEvents(CoreNumber, InParameters.StartTime, InParameters.EndTime, Callback); } else { ContextSwitchesProvider->EnumerateCpuCoreEventsBackwards(CoreNumber, InParameters.EndTime, InParameters.StartTime, Callback); } } } }, // Filter Predicate [&FilterContext, &InParameters] (double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FCpuCoreEvent& Event) { if (!InParameters.FilterExecutor.IsValid()) { return true; } FilterContext.SetEvent(Event); return InParameters.FilterExecutor->ApplyFilters(FilterContext); }, // Found Predicate InFoundPredicate, // Payload Matched Predicate TTimingEventSearch<TraceServices::FCpuCoreEvent>::NoMatch )
```

<a id="sym-972969"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::FindCpuCoreTimingEvent::__anona1ce3c4e0802

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 457 · function

```
UE::Insights::ContextSwitches::FCpuCoreTimingTrack::FindCpuCoreTimingEvent::__anona1ce3c4e0802(TTimingEventSearch<TraceServices::FCpuCoreEvent>::FContext& InContext)
```

Лямбда AST · строки 457–485

```
455 Захват лямбды — [this, &InParameters]
458 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
459 Если (Session.IsValid())
461   Если (const TraceServices::IContextSwitchesProvider* ContextSwitchesProvider = TraceServices::ReadContextSwitchesProvider(*Session.Get()))
463     Объявляет — TraceServices::FProviderReadScopeLock ScopedLock(*ContextSwitchesProvider);
465     Объявляет — auto Callback = [&InContext] (const TraceServices::FCpuCoreEvent& CpuCoreEvent) { InContext.Check(CpuCoreEvent.Start, CpuCoreEvent.End, 0, CpuCoreEvent); return InContext.ShouldContinueSearching() ? TraceServices::EContextSwitchEnumerationResult::Continue : TraceServices::EContextSwitchEnumerationResult::Stop; };
475     Если (InContext.GetParameters().SearchDirection == FTimingEventSearchParameters::ESearchDirection::Forward)
477       Вызывает ContextSwitchesProvider->EnumerateCpuCoreEvents(CoreNumber, InParameters.StartTime, InParameters.EndTime, Callback)
479     Иначе
481       Вызывает ContextSwitchesProvider->EnumerateCpuCoreEventsBackwards(CoreNumber, InParameters.EndTime, InParameters.StartTime, Callback)
```

<a id="sym-972970"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::FindCpuCoreTimingEvent::__anona1ce3c4e0802::__anona1ce3c4e0902

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 468 · function

```
UE::Insights::ContextSwitches::FCpuCoreTimingTrack::FindCpuCoreTimingEvent::__anona1ce3c4e0802::__anona1ce3c4e0902(const TraceServices::FCpuCoreEvent& CpuCoreEvent)
```

Лямбда AST · строки 468–473

```
466 Захват лямбды — [&InContext]
469 Вызывает InContext.Check(CpuCoreEvent.Start, CpuCoreEvent.End, 0, CpuCoreEvent)
470 Возвращает InContext.ShouldContinueSearching() ? TraceServices::EContextSwitchEnumerationResult::Continue : TraceServices::EContextSwitchEnumerationResult::Stop
```

<a id="sym-972971"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::FindCpuCoreTimingEvent::__anona1ce3c4e0a02

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 490 · function

```
UE::Insights::ContextSwitches::FCpuCoreTimingTrack::FindCpuCoreTimingEvent::__anona1ce3c4e0a02(double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FCpuCoreEvent& Event)
```

Лямбда AST · строки 490–498

```
488 Захват лямбды — [&FilterContext, &InParameters]
491 Если (!InParameters.FilterExecutor.IsValid())
493   Возвращает true
496 Вызывает FilterContext.SetEvent(Event)
497 Возвращает InParameters.FilterExecutor->ApplyFilters(FilterContext)
```

<a id="sym-972972"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::InitTooltip

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 511 · function

```
void UE::Insights::ContextSwitches::FCpuCoreTimingTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

AST · строки 511–540

```
513 Вызывает InOutTooltip.ResetContent()
515 Если (!InTooltipEvent.CheckTrack(this) || !InTooltipEvent.Is<FCpuCoreTimingEvent>())
517   Завершает вызов без значения
520 Объявляет — const FCpuCoreTimingEvent& CpuCoreEvent = InTooltipEvent.As<FCpuCoreTimingEvent>();
522 Объявляет — const uint32 SystemThreadId = CpuCoreEvent.GetSystemThreadId();
523 Объявляет — uint32 ThreadId;
524 Объявляет — const TCHAR* ThreadName;
525 Вызывает SharedState.GetThreadInfo(SystemThreadId, ThreadId, ThreadName)
527 Вызывает InOutTooltip.AddTitle(ThreadName)
528 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("System Thread Id:"), FString::Printf(TEXT("%d"), SystemThreadId))
529 Если (ThreadId != ~0)
531   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Thread Id:"), FString::Printf(TEXT("%d"), ThreadId))
534 Объявляет — using namespace UE::Insights;
535 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Start Time:"), FormatTimeAuto(InTooltipEvent.GetStartTime(), 6))
536 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("End Time:"), FormatTimeAuto(InTooltipEvent.GetEndTime(), 6))
537 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Duration:"), FormatTimeAuto(InTooltipEvent.GetDuration()))
539 Вызывает InOutTooltip.UpdateLayout()
```

<a id="sym-972973"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::BuildContextMenu

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 544 · function

```
void UE::Insights::ContextSwitches::FCpuCoreTimingTrack::BuildContextMenu(FMenuBuilder & InOutMenuBuilder)
```

AST · строки 544–574

```
546 Если (SharedState.GetTimingView())
548   Объявляет — const TSharedPtr<const ITimingEvent> HoveredEvent = SharedState.GetTimingView()->GetHoveredEvent();
549   Если (HoveredEvent.IsValid() && &HoveredEvent->GetTrack().Get() == this && HoveredEvent->Is<FCpuCoreTimingEvent>())
553     Объявляет — const FCpuCoreTimingEvent& CpuCoreEvent = HoveredEvent->As<FCpuCoreTimingEvent>();
554     Объявляет — const uint32 SystemThreadId = CpuCoreEvent.GetSystemThreadId();
555     Объявляет — uint32 ThreadId;
556     Объявляет — const TCHAR* ThreadName;
557     Вызывает SharedState.GetThreadInfo(SystemThreadId, ThreadId, ThreadName)
559     Если (ThreadId != ~0)
561       Вызывает SharedState.SetTargetTimingEvent(HoveredEvent)
563     Иначе
565       Вызывает SharedState.SetTargetTimingEvent(nullptr)
568     Вызывает InOutMenuBuilder.BeginSection("CpuThread", FText::FromString(ThreadName))
569     Вызывает InOutMenuBuilder.AddMenuEntry(FContextSwitchesStateCommands::Get().Command_NavigateToCpuThreadEvent)
570     Вызывает InOutMenuBuilder.AddMenuEntry(FContextSwitchesStateCommands::Get().Command_DockCpuThreadTrackToBottom)
571     Вызывает InOutMenuBuilder.EndSection()
```

<a id="sym-972974"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::HasCustomFilter

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 578 · function

```
bool UE::Insights::ContextSwitches::FCpuCoreTimingTrack::HasCustomFilter() const
```

AST · строки 578–588

```
580 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = SharedState.GetTimingView();
581 Если (!TimingView)
583   Возвращает false
586 Объявляет — TSharedPtr<FFilterConfigurator> FilterConfigurator = TimingView->GetFilterConfigurator();
587 Возвращает FilterConfigurator.IsValid() && !FilterConfigurator->IsEmpty()
```

<a id="sym-972975"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::GetThreadName

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.cpp, строка 592 · function

```
FString UE::Insights::ContextSwitches::FCpuCoreTimingTrack::GetThreadName(uint32 InSystemThreadId) const
```

AST · строки 592–622

```
594 Объявляет — const TCHAR* ThreadName = nullptr;
596 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
597 Если (Session.IsValid())
599   Объявляет — uint32 ThreadId = 0;
600   Объявляет — bool bIsValidThreadId = false;
601   Если (const TraceServices::IContextSwitchesProvider* ContextSwitchesProvider = TraceServices::ReadContextSwitchesProvider(*Session.Get()))
603     Объявляет — TraceServices::FProviderReadScopeLock ScopedLock(*ContextSwitchesProvider);
604     Записывает в bIsValidThreadId значение ContextSwitchesProvider->GetThreadId(InSystemThreadId, ThreadId)
606   Если (bIsValidThreadId)
608     Объявляет — const TraceServices::IThreadProvider& ThreadProvider = TraceServices::ReadThreadProvider(*Session.Get());
609     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
610     Записывает в ThreadName значение ThreadProvider.GetThreadName(ThreadId)
614 Если (ThreadName)
616   Возвращает FString(ThreadName)
618 Иначе
620   Возвращает FString::Printf(TEXT("Unknown %d"), InSystemThreadId)
```

<a id="sym-972976"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::FCpuCoreTimingTrack

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.h, строка 32 · prototype

```
UE::Insights::ContextSwitches::FCpuCoreTimingTrack::FCpuCoreTimingTrack(FContextSwitchesSharedState & InSharedState,const FString & InName,uint32 InCoreNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-972977"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::~FCpuCoreTimingTrack

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.h, строка 34 · prototype

```
UE::Insights::ContextSwitches::FCpuCoreTimingTrack::~FCpuCoreTimingTrack()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-972978"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::GetCoreNumber

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.h, строка 36 · function

```
uint32 UE::Insights::ContextSwitches::FCpuCoreTimingTrack::GetCoreNumber() const
```

AST · строки 36–36

```
36 Возвращает CoreNumber
```

<a id="sym-972979"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::Reset

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.h, строка 38 · prototype

```
void UE::Insights::ContextSwitches::FCpuCoreTimingTrack::Reset()
```

[Разбор связанной реализации](symbols-0973.md#sym-972953)

<a id="sym-972980"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::BuildDrawState

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.h, строка 39 · prototype

```
void UE::Insights::ContextSwitches::FCpuCoreTimingTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0973.md#sym-972954)

<a id="sym-972981"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::BuildFilteredDrawState

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.h, строка 40 · prototype

```
void UE::Insights::ContextSwitches::FCpuCoreTimingTrack::BuildFilteredDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0973.md#sym-972956)

<a id="sym-972982"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::Draw

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.h, строка 41 · prototype

```
void UE::Insights::ContextSwitches::FCpuCoreTimingTrack::Draw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972961)

<a id="sym-972983"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::PostDraw

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.h, строка 42 · prototype

```
void UE::Insights::ContextSwitches::FCpuCoreTimingTrack::PostDraw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972962)

<a id="sym-972984"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::InitTooltip

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.h, строка 43 · prototype

```
void UE::Insights::ContextSwitches::FCpuCoreTimingTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972972)

<a id="sym-972985"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::BuildContextMenu

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.h, строка 44 · prototype

```
void UE::Insights::ContextSwitches::FCpuCoreTimingTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0973.md#sym-972973)

<a id="sym-972986"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::SearchEvent

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.h, строка 45 · prototype

```
const TSharedPtr<const ITimingEvent> UE::Insights::ContextSwitches::FCpuCoreTimingTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972966)

<a id="sym-972987"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::GetEvent

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.h, строка 48 · prototype

```
const TSharedPtr<const ITimingEvent> UE::Insights::ContextSwitches::FCpuCoreTimingTrack::GetEvent(double InTime,double SecondsPerPixel,int32 Depth) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972963)

<a id="sym-972988"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::HasCustomFilter

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.h, строка 49 · prototype

```
bool UE::Insights::ContextSwitches::FCpuCoreTimingTrack::HasCustomFilter() const
```

[Разбор связанной реализации](symbols-0973.md#sym-972974)

<a id="sym-972989"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::GetMaxDepth

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.h, строка 50 · function

```
int32 UE::Insights::ContextSwitches::FCpuCoreTimingTrack::GetMaxDepth() const
```

AST · строки 50–50

```
50 Возвращает NonTargetProcessEventsMaxDepth
```

<a id="sym-972990"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::FindCpuCoreTimingEvent

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.h, строка 53 · prototype

```
bool UE::Insights::ContextSwitches::FCpuCoreTimingTrack::FindCpuCoreTimingEvent(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const TraceServices::FCpuCoreEvent &)> InFoundPredicate) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972968)

<a id="sym-972991"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::AddCoreTimingEvent

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.h, строка 54 · prototype

```
void UE::Insights::ContextSwitches::FCpuCoreTimingTrack::AddCoreTimingEvent(ITimingEventsTrackDrawStateBuilder & Builder,const TraceServices::FCpuCoreEvent & CpuCoreEvent)
```

[Разбор связанной реализации](symbols-0973.md#sym-972959)

<a id="sym-972992"></a>

## UE::Insights::ContextSwitches::FCpuCoreTimingTrack::GetThreadName

Source/Developer/TraceInsights/Private/Insights/ContextSwitches/ViewModels/CpuCoreTimingTrack.h, строка 55 · prototype

```
FString UE::Insights::ContextSwitches::FCpuCoreTimingTrack::GetThreadName(uint32 InSystemThreadId) const
```

[Разбор связанной реализации](symbols-0973.md#sym-972975)

<a id="sym-972993"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::Get

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.cpp, строка 37 · function

```
TSharedPtr<FCookProfilerManager> UE::Insights::CookProfiler::FCookProfilerManager::Get()
```

AST · строки 37–40

```
39 Возвращает FCookProfilerManager::Instance
```

<a id="sym-972994"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::CreateInstance

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.cpp, строка 44 · function

```
TSharedPtr<FCookProfilerManager> UE::Insights::CookProfiler::FCookProfilerManager::CreateInstance()
```

AST · строки 44–55

```
46 Вызывает ensure(!FCookProfilerManager::Instance.IsValid())
47 Если (FCookProfilerManager::Instance.IsValid())
49   Вызывает FCookProfilerManager::Instance.Reset()
52 Записывает в FCookProfilerManager::Instance значение MakeShared<FCookProfilerManager>(FInsightsManager::Get()->GetCommandList())
54 Возвращает FCookProfilerManager::Instance
```

<a id="sym-972995"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::FCookProfilerManager

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.cpp, строка 59 · function

```
UE::Insights::CookProfiler::FCookProfilerManager::FCookProfilerManager(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 59–63

```
60 Инициализирует — : bIsInitialized(false) , bIsAvailable(false)
62 Пустое тело функции.
```

<a id="sym-972996"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::Initialize

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.cpp, строка 67 · function

```
void UE::Insights::CookProfiler::FCookProfilerManager::Initialize(IUnrealInsightsModule & InsightsModule)
```

AST · строки 67–88

```
69 Вызывает ensure(!bIsInitialized)
70 Если (bIsInitialized)
72   Завершает вызов без значения
74 Записывает в bIsInitialized значение true
77 Записывает в OnTick значение FTickerDelegate::CreateSP(this, &FCookProfilerManager::Tick)
78 Записывает в OnTickHandle значение FTSTicker::GetCoreTicker().AddTicker(OnTick, 0.0f)
80 Объявляет — FOnRegisterMajorTabExtensions* TimingProfilerLayoutExtension = InsightsModule.FindMajorTabLayoutExtension(FInsightsManagerTabs::TimingProfilerTabId);
81 Если (TimingProfilerLayoutExtension)
83   Вызывает TimingProfilerLayoutExtension->AddRaw(this, &FCookProfilerManager::RegisterTimingProfilerLayoutExtensions)
86 Вызывает FInsightsManager::Get()->GetSessionChangedEvent().AddSP(this, &FCookProfilerManager::OnSessionChanged)
87 Вызывает OnSessionChanged()
```

<a id="sym-972997"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::Shutdown

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.cpp, строка 92 · function

```
void UE::Insights::CookProfiler::FCookProfilerManager::Shutdown()
```

AST · строки 92–106

```
94 Если (!bIsInitialized)
96   Завершает вызов без значения
98 Записывает в bIsInitialized значение false
100 Вызывает FInsightsManager::Get()->GetSessionChangedEvent().RemoveAll(this)
103 Вызывает FTSTicker::RemoveTicker(OnTickHandle)
105 Вызывает FCookProfilerManager::Instance.Reset()
```

<a id="sym-972998"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::~FCookProfilerManager

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.cpp, строка 110 · function

```
UE::Insights::CookProfiler::FCookProfilerManager::~FCookProfilerManager()
```

Передаёт управление ensure с аргументами !bIsInitialized. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает ensure(!bIsInitialized)
```

<a id="sym-972999"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::RegisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.cpp, строка 117 · function

```
void UE::Insights::CookProfiler::FCookProfilerManager::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

AST · строки 117–119

```
118 Пустое тело функции.
```

<a id="sym-973000"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::UnregisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.cpp, строка 123 · function

```
void UE::Insights::CookProfiler::FCookProfilerManager::UnregisterMajorTabs()
```

AST · строки 123–125

```
124 Пустое тело функции.
```

