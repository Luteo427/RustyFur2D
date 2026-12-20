# Записи 328001–329000

[По модулям](README.md) · [Предыдущий том](symbols-0328.md) · [Следующий том](symbols-0330.md)

<a id="sym-328001"></a>

## FSlateScreenReader::FSlateScreenReader

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReader.h, строка 21 · prototype

```
FSlateScreenReader::FSlateScreenReader(const TSharedRef<GenericApplication> & InPlatformApplication)
```

[Разбор связанной реализации](symbols-0328.md#sym-327994)

<a id="sym-328002"></a>

## FSlateScreenReader::~FSlateScreenReader

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReader.h, строка 22 · prototype

```
FSlateScreenReader::~FSlateScreenReader()
```

[Разбор связанной реализации](symbols-0328.md#sym-327995)

<a id="sym-328003"></a>

## FSlateScreenReader::operator =

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReader.h, строка 24 · prototype

```
FSlateScreenReader & FSlateScreenReader::operator =(const FSlateScreenReader & Other)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-328004"></a>

## FSlateScreenReader::OnActivate

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReader.h, строка 28 · prototype

```
void FSlateScreenReader::OnActivate()
```

[Разбор связанной реализации](symbols-0328.md#sym-327997)

Комментарий исходника

```
~ Begin FScreenReaderBase interface
```

<a id="sym-328005"></a>

## FSlateScreenReader::OnDeactivate

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReader.h, строка 29 · prototype

```
void FSlateScreenReader::OnDeactivate()
```

[Разбор связанной реализации](symbols-0328.md#sym-327998)

<a id="sym-328006"></a>

## FSlateScreenReader::OnAccessibleEventRaised

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReader.h, строка 30 · prototype

```
void FSlateScreenReader::OnAccessibleEventRaised(const FAccessibleEventArgs & Args)
```

[Разбор связанной реализации](symbols-0328.md#sym-327996)

<a id="sym-328007"></a>

## FSlateScreenReaderBuilder::Create

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderBuilder.cpp, строка 6 · function

```
TSharedRef<FScreenReaderBase> FSlateScreenReaderBuilder::Create(const IScreenReaderBuilder::FArgs & InArgs)
```

AST · строки 6–11

```
8 Объявляет — TSharedRef<FScreenReaderBase> ScreenReader = MakeShared<FSlateScreenReader>(InArgs.PlatformApplication);
10 Возвращает ScreenReader
```

<a id="sym-328008"></a>

## FSlateScreenReaderBuilder::FSlateScreenReaderBuilder

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderBuilder.h, строка 10 · function

```
FSlateScreenReaderBuilder::FSlateScreenReaderBuilder()
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-328009"></a>

## FSlateScreenReaderBuilder::~FSlateScreenReaderBuilder

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderBuilder.h, строка 11 · function

```
FSlateScreenReaderBuilder::~FSlateScreenReaderBuilder()
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-328010"></a>

## FSlateScreenReaderBuilder::Create

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderBuilder.h, строка 13 · prototype

```
TSharedRef<FScreenReaderBase> FSlateScreenReaderBuilder::Create(const IScreenReaderBuilder::FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0329.md#sym-328007)

<a id="sym-328011"></a>

## USlateScreenReaderEngineSubsystem::USlateScreenReaderEngineSubsystem

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 15 · function

```
USlateScreenReaderEngineSubsystem::USlateScreenReaderEngineSubsystem()
```

AST · строки 15–18

```
16 Пустое тело функции.
```

<a id="sym-328012"></a>

## USlateScreenReaderEngineSubsystem::~USlateScreenReaderEngineSubsystem

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 20 · function

```
USlateScreenReaderEngineSubsystem::~USlateScreenReaderEngineSubsystem()
```

AST · строки 20–23

```
22 Вызывает ensureMsgf(!ScreenReader, TEXT("Screen reader should already be destroyed and nulled at this point."))
```

<a id="sym-328013"></a>

## USlateScreenReaderEngineSubsystem::Get

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 25 · function

```
USlateScreenReaderEngineSubsystem & USlateScreenReaderEngineSubsystem::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает *GEngine->GetEngineSubsystem<USlateScreenReaderEngineSubsystem>()
```

<a id="sym-328014"></a>

## USlateScreenReaderEngineSubsystem::Initialize

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 30 · function

```
void USlateScreenReaderEngineSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 30–46

```
32 Вызывает Super::Initialize(Collection)
36 Объявляет — FSlateApplication& SlateApplication = FSlateApplication::Get();
37 Вызывает SlateApplication.GetPlatformApplication()->GetAccessibleMessageHandler()->UnbindAccessibleEventDelegate()
41 Объявляет — IScreenReaderBuilder::FArgs Args(SlateApplication.GetPlatformApplication().ToSharedRef());
43 Записывает в ScreenReader значение ISlateScreenReaderModule::Get().GetDefaultScreenReaderBuilder()->Create(Args)
45 Вызывает SlateApplication.OnPreShutdown().AddSP(ScreenReader.ToSharedRef(), &FScreenReaderBase::Deactivate)
```

<a id="sym-328015"></a>

## USlateScreenReaderEngineSubsystem::Deinitialize

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 48 · function

```
void USlateScreenReaderEngineSubsystem::Deinitialize()
```

AST · строки 48–60

```
51 Вызывает check(ScreenReader)
54 Если (ScreenReader->IsActive())
56   Вызывает ScreenReader->Deactivate()
58 Вызывает ScreenReader.Reset()
59 Вызывает Super::Deinitialize()
```

<a id="sym-328016"></a>

## USlateScreenReaderEngineSubsystem::ShouldCreateSubsystem

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 62 · function

```
bool USlateScreenReaderEngineSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

Возвращает результат FSlateApplication::IsInitialized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–66

```
65 Возвращает FSlateApplication::IsInitialized()
```

<a id="sym-328017"></a>

## USlateScreenReaderEngineSubsystem::ActivateScreenReader

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 68 · function

```
void USlateScreenReaderEngineSubsystem::ActivateScreenReader()
```

AST · строки 68–75

```
70 Вызывает checkf(ScreenReader, TEXT("Screen reader is invalid during activation. A screen reader should have been created on subsystem initialization and be valid for the duration of the subsystem."))
71 Если (!ScreenReader->IsActive())
73   Вызывает ScreenReader->Activate()
```

<a id="sym-328018"></a>

## USlateScreenReaderEngineSubsystem::DeactivateScreenReader

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 77 · function

```
void USlateScreenReaderEngineSubsystem::DeactivateScreenReader()
```

AST · строки 77–84

```
79 Вызывает checkf(ScreenReader, TEXT("Invalid screen reader on deactivation. A valid screen reader must always be available for deactivation."))
80 Если (ScreenReader->IsActive())
82   Вызывает ScreenReader->Deactivate()
```

<a id="sym-328019"></a>

## USlateScreenReaderEngineSubsystem::IsScreenReaderActive

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 86 · function

```
bool USlateScreenReaderEngineSubsystem::IsScreenReaderActive() const
```

AST · строки 86–90

```
88 Вызывает checkf(ScreenReader, TEXT("Screen reader should have been created during subsystem initialization and should be valid for the entire lifetime of the engine subsystem."))
89 Возвращает ScreenReader->IsActive()
```

<a id="sym-328020"></a>

## USlateScreenReaderEngineSubsystem::ActivateUser

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 92 · function

```
FScreenReaderReply USlateScreenReaderEngineSubsystem::ActivateUser(int32 InUserId)
```

AST · строки 92–103

```
94 Вызывает checkf(ScreenReader, TEXT("Screen reader should have been created during subsystem initialization and should be valid for the entire lifetime of the engine subsystem."))
95 Объявляет — TSharedPtr<FScreenReaderUser> User = ScreenReader->GetUser(InUserId);
96 Если (User)
98   Вызывает User->Activate()
99   Возвращает FScreenReaderReply::Handled()
101 Вызывает UE_LOGF(LogSlateScreenReader, Warning, "No screen reader user with %d Id exists. Did you forget to register the user Id?", InUserId)
102 Возвращает FScreenReaderReply::Unhandled()
```

<a id="sym-328021"></a>

## USlateScreenReaderEngineSubsystem::DeactivateUser

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 105 · function

```
FScreenReaderReply USlateScreenReaderEngineSubsystem::DeactivateUser(int32 InUserId)
```

AST · строки 105–117

```
107 Вызывает checkf(ScreenReader, TEXT("Screen reader should have been created during subsystem initialization and should be valid for the entire lifetime of the engine subsystem."))
108 Объявляет — TSharedPtr<FScreenReaderUser> User = ScreenReader->GetUser(InUserId);
109 Если (User)
112   Вызывает User->Deactivate()
113   Возвращает FScreenReaderReply::Handled()
115 Вызывает UE_LOGF(LogSlateScreenReader, Warning, "No screen reader user with %d Id exists. Did you forget to register the user Id?", InUserId)
116 Возвращает FScreenReaderReply::Unhandled()
```

<a id="sym-328022"></a>

## USlateScreenReaderEngineSubsystem::RegisterUser

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 119 · function

```
FScreenReaderReply USlateScreenReaderEngineSubsystem::RegisterUser(int32 InUserId)
```

AST · строки 119–124

```
121 Возвращает ScreenReader->RegisterUser(InUserId) ? FScreenReaderReply::Handled() : FScreenReaderReply::Unhandled()
```

<a id="sym-328023"></a>

## USlateScreenReaderEngineSubsystem::UnregisterUser

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 126 · function

```
FScreenReaderReply USlateScreenReaderEngineSubsystem::UnregisterUser(int32 InUserId)
```

AST · строки 126–132

```
128 Вызывает checkf(ScreenReader, TEXT("Screen reader should have been created during subsystem initialization and should be valid for the entire lifetime of the engine subsystem."))
129 Возвращает ScreenReader->UnregisterUser(InUserId) ? FScreenReaderReply::Handled() : FScreenReaderReply::Unhandled()
```

<a id="sym-328024"></a>

## USlateScreenReaderEngineSubsystem::IsUserRegistered

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 134 · function

```
bool USlateScreenReaderEngineSubsystem::IsUserRegistered(int32 InUserId) const
```

AST · строки 134–138

```
136 Вызывает checkf(ScreenReader, TEXT("Screen reader should have been created during subsystem initialization and should be valid for the entire lifetime of the engine subsystem."))
137 Возвращает ScreenReader->IsUserRegistered(InUserId)
```

<a id="sym-328025"></a>

## USlateScreenReaderEngineSubsystem::RequestSpeak

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 140 · function

```
FScreenReaderReply USlateScreenReaderEngineSubsystem::RequestSpeak(int32 InUserId,FScreenReaderAnnouncement InAnnouncement)
```

AST · строки 140–152

```
142 Вызывает checkf(ScreenReader, TEXT("Screen reader should have been created during subsystem initialization and should be valid for the entire lifetime of the engine subsystem."))
143 Если (ScreenReader->IsActive())
145   Объявляет — TSharedPtr<FScreenReaderUser> User = ScreenReader->GetUser(InUserId);
146   Если (User)
148     Возвращает User->RequestSpeak(MoveTemp(InAnnouncement))
151 Возвращает FScreenReaderReply::Unhandled()
```

<a id="sym-328026"></a>

## USlateScreenReaderEngineSubsystem::RequestSpeakFocusedWidget

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 154 · function

```
FScreenReaderReply USlateScreenReaderEngineSubsystem::RequestSpeakFocusedWidget(int32 InUserId)
```

AST · строки 154–169

```
156 Вызывает checkf(ScreenReader, TEXT("Screen reader should have been created during subsystem initialization and should be valid for the entire lifetime of the engine subsystem."))
157 Если (ScreenReader->IsActive())
159   Объявляет — TSharedPtr<FScreenReaderUser> User = ScreenReader->GetUser(InUserId);
160   Если (User)
162     Если (TSharedPtr<IAccessibleWidget> UserFocusedWidget = User->GetFocusedAccessibleWidget())
164       Возвращает User->RequestSpeakWidget(UserFocusedWidget.ToSharedRef())
168 Возвращает FScreenReaderReply::Unhandled()
```

<a id="sym-328027"></a>

## USlateScreenReaderEngineSubsystem::StopSpeaking

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 171 · function

```
FScreenReaderReply USlateScreenReaderEngineSubsystem::StopSpeaking(int32 InUserId)
```

AST · строки 171–184

```
173 Вызывает checkf(ScreenReader, TEXT("Screen reader should have been created during subsystem initialization and should be valid for the entire lifetime of the engine subsystem."))
174 Если (IsScreenReaderActive())
176   Объявляет — TSharedPtr<FScreenReaderUser> User = ScreenReader->GetUser(InUserId);
177   Если (User)
179     Вызывает User->StopSpeaking()
180     Возвращает FScreenReaderReply::Handled()
183 Возвращает FScreenReaderReply::Unhandled()
```

<a id="sym-328028"></a>

## USlateScreenReaderEngineSubsystem::IsSpeaking

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 186 · function

```
bool USlateScreenReaderEngineSubsystem::IsSpeaking(int32 InUserId) const
```

AST · строки 186–198

```
188 Вызывает checkf(ScreenReader, TEXT("Screen reader should have been created during subsystem initialization and should be valid for the entire lifetime of the engine subsystem."))
189 Если (ScreenReader->IsActive())
191   Объявляет — TSharedPtr<FScreenReaderUser> User = ScreenReader->GetUser(InUserId);
192   Если (User)
194     Возвращает User->IsSpeaking()
197 Возвращает false
```

<a id="sym-328029"></a>

## USlateScreenReaderEngineSubsystem::GetSpeechVolume

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 200 · function

```
float USlateScreenReaderEngineSubsystem::GetSpeechVolume(int32 InUserId) const
```

AST · строки 200–209

```
202 Вызывает checkf(ScreenReader, TEXT("Screen reader should have been created during subsystem initialization and should be valid for the entire lifetime of the engine subsystem."))
203 Объявляет — TSharedPtr<FScreenReaderUser> User = ScreenReader->GetUser(InUserId);
204 Если (User)
206   Возвращает User->GetSpeechVolume()
208 Возвращает 0.0f
```

<a id="sym-328030"></a>

## USlateScreenReaderEngineSubsystem::SetSpeechVolume

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 211 · function

```
FScreenReaderReply USlateScreenReaderEngineSubsystem::SetSpeechVolume(int32 InUserId,float InVolume)
```

AST · строки 211–220

```
213 Вызывает checkf(ScreenReader, TEXT("Screen reader should have been created during subsystem initialization and should be valid for the entire lifetime of the engine subsystem."))
214 Объявляет — TSharedPtr<FScreenReaderUser> User = ScreenReader->GetUser(InUserId);
215 Если (User)
217   Возвращает User->SetSpeechVolume(InVolume)
219 Возвращает FScreenReaderReply::Unhandled()
```

<a id="sym-328031"></a>

## USlateScreenReaderEngineSubsystem::GetSpeechRate

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 222 · function

```
float USlateScreenReaderEngineSubsystem::GetSpeechRate(int32 InUserId) const
```

AST · строки 222–231

```
224 Вызывает checkf(ScreenReader, TEXT("Screen reader should have been created during subsystem initialization and should be valid for the entire lifetime of the engine subsystem."))
225 Объявляет — TSharedPtr<FScreenReaderUser> User = ScreenReader->GetUser(InUserId);
226 Если (User)
228   Возвращает User->GetSpeechRate()
230 Возвращает 0.0f
```

<a id="sym-328032"></a>

## USlateScreenReaderEngineSubsystem::SetSpeechRate

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 233 · function

```
FScreenReaderReply USlateScreenReaderEngineSubsystem::SetSpeechRate(int32 InUserId,float InRate)
```

AST · строки 233–242

```
235 Вызывает checkf(ScreenReader, TEXT("Screen reader should have been created during subsystem initialization and should be valid for the entire lifetime of the engine subsystem."))
236 Объявляет — TSharedPtr<FScreenReaderUser> User = ScreenReader->GetUser(InUserId);
237 Если (User)
239   Возвращает User->SetSpeechRate(InRate)
241 Возвращает FScreenReaderReply::Unhandled()
```

<a id="sym-328033"></a>

## USlateScreenReaderEngineSubsystem::MuteSpeech

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 244 · function

```
FScreenReaderReply USlateScreenReaderEngineSubsystem::MuteSpeech(int32 InUserId)
```

AST · строки 244–256

```
246 Вызывает checkf(ScreenReader, TEXT("Screen reader should have been created during subsystem initialization and should be valid for the entire lifetime of the engine subsystem."))
247 Если (IsScreenReaderActive())
249   Объявляет — TSharedPtr<FScreenReaderUser> User = ScreenReader->GetUser(InUserId);
250   Если (User)
252     Возвращает User->MuteSpeech()
255 Возвращает FScreenReaderReply::Unhandled()
```

<a id="sym-328034"></a>

## USlateScreenReaderEngineSubsystem::UnmuteSpeech

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 258 · function

```
FScreenReaderReply USlateScreenReaderEngineSubsystem::UnmuteSpeech(int32 InUserId)
```

AST · строки 258–270

```
260 Вызывает checkf(ScreenReader, TEXT("Screen reader should have been created during subsystem initialization and should be valid for the entire lifetime of the engine subsystem."))
261 Если (IsScreenReaderActive())
263   Объявляет — TSharedPtr<FScreenReaderUser> User = ScreenReader->GetUser(InUserId);
264   Если (User)
266     Возвращает User->UnmuteSpeech()
269 Возвращает FScreenReaderReply::Unhandled()
```

<a id="sym-328035"></a>

## USlateScreenReaderEngineSubsystem::IsSpeechMuted

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 272 · function

```
bool USlateScreenReaderEngineSubsystem::IsSpeechMuted(int32 InUserId) const
```

AST · строки 272–284

```
274 Вызывает checkf(ScreenReader, TEXT("Screen reader should have been created during subsystem initialization and should be valid for the entire lifetime of the engine subsystem."))
275 Если (IsScreenReaderActive())
277   Объявляет — TSharedPtr<FScreenReaderUser> User = ScreenReader->GetUser(InUserId);
278   Если (User)
280     Возвращает User->IsSpeechMuted()
283 Возвращает false
```

<a id="sym-328036"></a>

## USlateScreenReaderEngineSubsystem::GetScreenReader

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderEngineSubsystem.cpp, строка 286 · function

```
TSharedRef<FScreenReaderBase> USlateScreenReaderEngineSubsystem::GetScreenReader() const
```

Возвращает результат ScreenReader.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает ScreenReader.ToSharedRef()
```

<a id="sym-328037"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderLog.h, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSlateScreenReader,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-328038"></a>

## FSlateScreenReaderModule::FSlateScreenReaderModule

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderModule.cpp, строка 12 · function

```
FSlateScreenReaderModule::FSlateScreenReaderModule()
```

AST · строки 12–16

```
13 Инициализирует — : DefaultBuilder(MakeShared<FSlateScreenReaderBuilder>())
14 Пустое тело функции.
```

<a id="sym-328039"></a>

## FSlateScreenReaderModule::~FSlateScreenReaderModule

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderModule.cpp, строка 17 · prototype

```
FSlateScreenReaderModule::~FSlateScreenReaderModule()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-328040"></a>

## FSlateScreenReaderModule::GetDefaultScreenReaderBuilder

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderModule.cpp, строка 19 · function

```
TSharedRef<IScreenReaderBuilder> FSlateScreenReaderModule::GetDefaultScreenReaderBuilder() const
```

AST · строки 19–22

```
21 Возвращает DefaultBuilder
```

<a id="sym-328041"></a>

## FSlateScreenReaderModule::GetCustomScreenReaderBuilder

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderModule.cpp, строка 24 · function

```
TSharedPtr<IScreenReaderBuilder> FSlateScreenReaderModule::GetCustomScreenReaderBuilder() const
```

AST · строки 24–27

```
26 Возвращает CustomBuilder
```

<a id="sym-328042"></a>

## FSlateScreenReaderModule::SetCustomScreenReaderBuilder

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderModule.cpp, строка 29 · function

```
void FSlateScreenReaderModule::SetCustomScreenReaderBuilder(const TSharedRef<IScreenReaderBuilder> & InBuilder)
```

Выполняет присваивание CustomBuilder из InBuilder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–32

```
31 Записывает в CustomBuilder значение InBuilder
```

<a id="sym-328043"></a>

## FSlateScreenReaderModule::StartupModule

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderModule.cpp, строка 36 · function

```
void FSlateScreenReaderModule::StartupModule()
```

AST · строки 36–39

```
37 Пустое тело функции.
```

<a id="sym-328044"></a>

## FSlateScreenReaderModule::ShutdownModule

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderModule.cpp, строка 41 · function

```
void FSlateScreenReaderModule::ShutdownModule()
```

AST · строки 41–44

```
42 Пустое тело функции.
```

<a id="sym-328045"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderModule.cpp, строка 51 · prototype

```
IMPLEMENT_MODULE(FSlateScreenReaderModule,SlateScreenReader)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-328046"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReaderModule.cpp, строка 53 · prototype

```
DEFINE_LOG_CATEGORY(LogSlateScreenReader)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-328047"></a>

## USlateScreenReaderEngineSubsystem::USlateScreenReaderEngineSubsystem

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 36 · prototype

```
USlateScreenReaderEngineSubsystem::USlateScreenReaderEngineSubsystem()
```

[Разбор связанной реализации](symbols-0329.md#sym-328011)

<a id="sym-328048"></a>

## USlateScreenReaderEngineSubsystem::~USlateScreenReaderEngineSubsystem

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 37 · prototype

```
USlateScreenReaderEngineSubsystem::~USlateScreenReaderEngineSubsystem()
```

[Разбор связанной реализации](symbols-0329.md#sym-328012)

<a id="sym-328049"></a>

## USlateScreenReaderEngineSubsystem::Get

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 40 · prototype

```
USlateScreenReaderEngineSubsystem & USlateScreenReaderEngineSubsystem::Get()
```

[Разбор связанной реализации](symbols-0329.md#sym-328013)

Комментарий исходника

```
Convenience method to retrieve the screen reader engine subsystem.
```

<a id="sym-328050"></a>

## USlateScreenReaderEngineSubsystem::ActivateScreenReader

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 50 · prototype

```
void USlateScreenReaderEngineSubsystem::ActivateScreenReader()
```

[Разбор связанной реализации](symbols-0329.md#sym-328017)

Комментарий исходника

```
Activates the underlying screen reader. Use this to allow screen reader users to register with the screen reader 
and receive accessible feedback via text to speech and get access to other screen reader services.
A basic workflow with activation would be:
ActivateScreenReader() -> RegisterScreenReaderUser() -> ActivateScreenReaderUser()
@see RegisterScreenReaderUser(), ActivateScreenReaderUser()
```

<a id="sym-328051"></a>

## USlateScreenReaderEngineSubsystem::DeactivateScreenReader

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 59 · prototype

```
void USlateScreenReaderEngineSubsystem::DeactivateScreenReader()
```

[Разбор связанной реализации](symbols-0329.md#sym-328018)

Комментарий исходника

```
Deactivates the underlying screen reader and prevents screen reader users from getting
any accessible feedback via text to speech or using any other screen reader services.
Note: When the screen reader is deactivated, none of the registered screen reader users will be unregistered or cleared. This allows you to 
deactivate the screen reader to prevent accessible services such as text to speech from triggering and then activate the screen reader again to continue those services.
```

<a id="sym-328052"></a>

## USlateScreenReaderEngineSubsystem::IsScreenReaderActive

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 66 · prototype

```
bool USlateScreenReaderEngineSubsystem::IsScreenReaderActive() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328019)

Комментарий исходника

```
Returns true if the screen reader is currently active and accessibility services such as text to speech can be used by the screen reader users. 
Otherwise, it returns false.
```

<a id="sym-328053"></a>

## USlateScreenReaderEngineSubsystem::ActivateUser

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 76 · prototype

```
FScreenReaderReply USlateScreenReaderEngineSubsystem::ActivateUser(int32 InUserId)
```

[Разбор связанной реализации](symbols-0329.md#sym-328020)

Комментарий исходника

```
Activates a screen reader user and fulfill requests for accessibility services such as text to speech that clients can make.
When screen reader users are first registered with a screen reader, they are deactivated by default. Users must explicitly activate the screen reader user.
If the passed in user Id does not correspond to a registered screen reader user, nothing will happen.
@param InUserId The user Id of the screen reader user to request activation 
@return FScreenReaderReply::Handled() if the screen reader user is successfully activated. Else FScreenReaderReply::Unhandled() is returned.
```

<a id="sym-328054"></a>

## USlateScreenReaderEngineSubsystem::DeactivateUser

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 86 · prototype

```
FScreenReaderReply USlateScreenReaderEngineSubsystem::DeactivateUser(int32 InUserId)
```

[Разбор связанной реализации](symbols-0329.md#sym-328021)

Комментарий исходника

```
Deactivates the screen reader and disables all announcement and text to speech services
making them do nothing.
If the passed in user Id does not correspond to a registered screen reader user, nothing will happen.
@param InUserId The user Id of the screen reader user to request deactivation. The Id should correspond to the Slate user id of an input device. If unsure, use Id 0. 
@return FScreenReaderReply::Handled() if the screen reader user is successfully deactivated. Else FScreenReaderReply::Unhandled() is returned.
```

<a id="sym-328055"></a>

## USlateScreenReaderEngineSubsystem::RegisterUser

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 98 · prototype

```
FScreenReaderReply USlateScreenReaderEngineSubsystem::RegisterUser(int32 InUserId)
```

[Разбор связанной реализации](symbols-0329.md#sym-328022)

Комментарий исходника

```
Registers a provided user Id to the screen reader framework and allows the screen reader user to receive and respond to accessible events and accessible input.
Does nothing if the passed in Id is already registered.
Note: A successfully registered screen reader user is deactivated by default and will not respond to accessible events or accessible input.
You need to call ActivateUser() to allow the newly registered screen reader user to respond to the accessible events and accessible input.
@param InUserId The user Id of the screen reader user to register. The Id should correspond to a valid Slate user Id for an active hardware input device. If unsure, use Id 0.
@return FScreenReaderReply::Handled() if the screen reader user is successfully registered. Else FScreenReaderReply::Unhandled() is returned.
@see ActivateUser()
```

<a id="sym-328056"></a>

## USlateScreenReaderEngineSubsystem::UnregisterUser

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 107 · prototype

```
FScreenReaderReply USlateScreenReaderEngineSubsystem::UnregisterUser(int32 InUserId)
```

[Разбор связанной реализации](symbols-0329.md#sym-328023)

Комментарий исходника

```
Unregisters a provided user Id from the screen reader framework and deactivates the user. The unregistered user will no longer receive or respond to accessible events and input.
Nothing will happen if the provided user Id has not been registered with the screen reader.
@param InUserId The user Id to unregister from the screen reader framework.
@return FScreenReaderReply::Handled() if the screen reader user is successfully unregistered. Else FScreenReaderReply::Unhandled() is returned.
```

<a id="sym-328057"></a>

## USlateScreenReaderEngineSubsystem::IsUserRegistered

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 113 · prototype

```
bool USlateScreenReaderEngineSubsystem::IsUserRegistered(int32 InUserId) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328024)

Комментарий исходника

```
Returns true if the passed in screen reader user Id is already registered. Else false is returned.
@param InUserId The user Id to check for registration.
```

<a id="sym-328058"></a>

## USlateScreenReaderEngineSubsystem::RequestSpeak

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 129 · prototype

```
FScreenReaderReply USlateScreenReaderEngineSubsystem::RequestSpeak(int32 InUserId,FScreenReaderAnnouncement InAnnouncement)
```

[Разбор связанной реализации](symbols-0329.md#sym-328025)

Комментарий исходника

```
Requests an announcement to be spoken to the screen reader user. This is the main mechanism to provide text to speech auditory feedback
to end users.
Calling this function does not guarantee that the announcement will be spoken via text to speech and be
heard by a user.
All announcements spoken via text to speech will be asynchronous and will not block the game thread.
If the screen reader user is active and no announcements are currently spoken, the announcement will be spoken immediately.
If another announcement is currently being spoken, the passed in announcement could be queued or interrupt the currently spoken announcement.
@param InUserId The user Id of the screen reader user the announcement is intended for 
@param InAnnouncement - The announcement requested to be spoken to the screen reader user
@return FScreenReaderReply::Handled() if the request was successfully processed. Else return FScreenReader::Unhandled()
@see FScreenReaderAnnouncement, FScreenReaderAnnouncementInfo
```

<a id="sym-328059"></a>

## USlateScreenReaderEngineSubsystem::RequestSpeakFocusedWidget

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 140 · prototype

```
FScreenReaderReply USlateScreenReaderEngineSubsystem::RequestSpeakFocusedWidget(int32 InUserId)
```

[Разбор связанной реализации](symbols-0329.md#sym-328026)

Комментарий исходника

```
Requests the information about the accessibility widget a user is focused on to be read out.
If nothing is currently being focused on by the screen reader user, nothing will be read out.
The same guarantees about the announcement being spoken in RequestSpeak() apply for this function.
Nothing will happen if the passed in user Id is not already registered with the screen reader.
@param InUserId The user Id to request its accessible focus to be read out
@return FScreenReaderReply::Handled() if the user's focused widget's information is successfully spoken. Else FScreenReaderReply::Unhandled() is returned.
```

<a id="sym-328060"></a>

## USlateScreenReaderEngineSubsystem::StopSpeaking

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 149 · prototype

```
FScreenReaderReply USlateScreenReaderEngineSubsystem::StopSpeaking(int32 InUserId)
```

[Разбор связанной реализации](symbols-0329.md#sym-328027)

Комментарий исходника

```
Immediately stops speaking any currently spoken announcement for a particular screen reader user.
Does nothing if there is no announcement currently being spoken for the user or if the user Id is not registered with the screen reader.
@param InUserId The user Id of the screen reader user to request announcements to be stopped.
@return FScreenReader::Handled() if the request to stop speaking is successfully processed. Else FScreenReaderReply::Unhandled() is returned.
```

<a id="sym-328061"></a>

## USlateScreenReaderEngineSubsystem::IsSpeaking

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 157 · prototype

```
bool USlateScreenReaderEngineSubsystem::IsSpeaking(int32 InUserId) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328028)

Комментарий исходника

```
Returns true if the screen reader is speaking text to a particular user.
Returns false if no no announcements are being spoken to the user or if the user Id is not registered.
@param InUserId The user Id of the screen reader user to check if any announcements are being spoken to.
```

<a id="sym-328062"></a>

## USlateScreenReaderEngineSubsystem::GetSpeechVolume

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 165 · prototype

```
float USlateScreenReaderEngineSubsystem::GetSpeechVolume(int32 InUserId) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328029)

Комментарий исходника

```
Returns the volume text to speech will be speaking at for a screen reader user.  Value is between 0.0f and 1.0f.
If the provided user Id doesn't exist, 0.0f will be returned.
@param InUserId The user Id of the screen reader user to retrieve the text to speech volume for
```

<a id="sym-328063"></a>

## USlateScreenReaderEngineSubsystem::SetSpeechVolume

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 175 · prototype

```
FScreenReaderReply USlateScreenReaderEngineSubsystem::SetSpeechVolume(int32 InUserId,float InVolume)
```

[Разбор связанной реализации](symbols-0329.md#sym-328030)

Комментарий исходника

```
Sets the volume text to speech will be speaking at for a screen reader user.  
If the provided user Id doesn't exist, nothing will happen.
@param InUserId The user Id of the screen reader user to set the text to speech volume for
@param InVolume The volume text to speech will be set at for the provided screen reader user. Value will be clamped between 0.0f and 1.0f.
@return FScreenReaderReply::Handled() is returned if the speech volume is successfully set for the screen reader user. Otherwise, FScreenReaderReply::Unhandled() is returned.
```

<a id="sym-328064"></a>

## USlateScreenReaderEngineSubsystem::GetSpeechRate

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 183 · prototype

```
float USlateScreenReaderEngineSubsystem::GetSpeechRate(int32 InUserId) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328031)

Комментарий исходника

```
Returns the rate text to speech will be speaking at for a screen reader user.  Value is between 0.0f and 1.0f.
If the provided user Id doesn't exist, 0.0f will be returned.
@param InUserId The user Id of the screen reader user to retrieve the text to speech rate for
```

<a id="sym-328065"></a>

## USlateScreenReaderEngineSubsystem::SetSpeechRate

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 193 · prototype

```
FScreenReaderReply USlateScreenReaderEngineSubsystem::SetSpeechRate(int32 InUserId,float InRate)
```

[Разбор связанной реализации](symbols-0329.md#sym-328032)

Комментарий исходника

```
Sets the rate text to speech will be speaking at for a screen reader user.
If the provided user Id doesn't exist, nothing will happen.
@param InUserId The user Id of the screen reader user to set the text to speech rate for
@param InRate The rate text to speech will be set at for the provided screen reader user. Value will be clamped between 0.0f and 1.0f.
@return FScreenReaderReply::Handled() is returned if the speech rate is successfully set for the screen reader user. Otherwise, FScreenReaderReply::Unhandled() is returned.
```

<a id="sym-328066"></a>

## USlateScreenReaderEngineSubsystem::MuteSpeech

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 202 · prototype

```
FScreenReaderReply USlateScreenReaderEngineSubsystem::MuteSpeech(int32 InUserId)
```

[Разбор связанной реализации](symbols-0329.md#sym-328033)

Комментарий исходника

```
Mutes the text to speech for a screen reader user.
If the provided user Id doesn't exist, nothing will happen.
@param InUserId The user Id of the screen reader user to mute text to speech for.
@return FScreenReaderReply::Handled() is returned if the screen reader user is successfully muted. Otherwise, FScreenReaderReply::Unhandled() is returned.
```

<a id="sym-328067"></a>

## USlateScreenReaderEngineSubsystem::UnmuteSpeech

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 211 · prototype

```
FScreenReaderReply USlateScreenReaderEngineSubsystem::UnmuteSpeech(int32 InUserId)
```

[Разбор связанной реализации](symbols-0329.md#sym-328034)

Комментарий исходника

```
Unmutes the text to speech for a screen reader user.
If the provided user Id doesn't exist, nothing will happen.
@param InUserId The user Id of the screen reader user to unmute text to speech for.
@return FScreenReaderReply::Handled() is returned if the screen reader user is successfully unmuted. Otherwise, FScreenReaderReply::Unhandled() is returned.
```

<a id="sym-328068"></a>

## USlateScreenReaderEngineSubsystem::IsSpeechMuted

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 219 · prototype

```
bool USlateScreenReaderEngineSubsystem::IsSpeechMuted(int32 InUserId) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328035)

Комментарий исходника

```
Returns true if text to speech for a screen reader user is muted. Otherwise false is returned.
If the provided user Id doesn't exist, false will be returned.
@param InUserId The screen reader user Id to check if text to speech is muted.
```

<a id="sym-328069"></a>

## USlateScreenReaderEngineSubsystem::GetScreenReader

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 222 · prototype

```
TSharedRef<FScreenReaderBase> USlateScreenReaderEngineSubsystem::GetScreenReader() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328036)

Комментарий исходника

```
Returns the underlying screen reader
```

<a id="sym-328070"></a>

## USlateScreenReaderEngineSubsystem::Initialize

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 225 · prototype

```
void USlateScreenReaderEngineSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0329.md#sym-328014)

Комментарий исходника

```
UEngineSubsystem
```

<a id="sym-328071"></a>

## USlateScreenReaderEngineSubsystem::Deinitialize

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 226 · prototype

```
void USlateScreenReaderEngineSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0329.md#sym-328015)

<a id="sym-328072"></a>

## USlateScreenReaderEngineSubsystem::ShouldCreateSubsystem

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderEngineSubsystem.h, строка 227 · prototype

```
bool USlateScreenReaderEngineSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328016)

<a id="sym-328073"></a>

## ISlateScreenReaderModule::~ISlateScreenReaderModule

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderModule.h, строка 15 · function

```
ISlateScreenReaderModule::~ISlateScreenReaderModule()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-328074"></a>

## ISlateScreenReaderModule::Get

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderModule.h, строка 17 · function

```
ISlateScreenReaderModule & ISlateScreenReaderModule::Get()
```

Границы Ctags · строки 17–21

```
19 Объявляет — static const FName ModuleName = "SlateScreenReader";
20 Возвращает FModuleManager::Get().LoadModuleChecked<ISlateScreenReaderModule>(ModuleName)
```

<a id="sym-328075"></a>

## ISlateScreenReaderModule::GetDefaultScreenReaderBuilder

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderModule.h, строка 23 · prototype

```
TSharedRef<IScreenReaderBuilder> ISlateScreenReaderModule::GetDefaultScreenReaderBuilder() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-328076"></a>

## ISlateScreenReaderModule::GetCustomScreenReaderBuilder

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderModule.h, строка 25 · prototype

```
TSharedPtr<IScreenReaderBuilder> ISlateScreenReaderModule::GetCustomScreenReaderBuilder() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-328077"></a>

## ISlateScreenReaderModule::SetCustomScreenReaderBuilder

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Public/SlateScreenReaderModule.h, строка 27 · prototype

```
void ISlateScreenReaderModule::SetCustomScreenReaderBuilder(const TSharedRef<IScreenReaderBuilder> & InBuilder)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-328078"></a>

## FSpatialReadinessAPI::FSpatialReadinessAPI

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessAPI.cpp, строка 6 · function

```
FSpatialReadinessAPI::FSpatialReadinessAPI(FAddUnreadyVolume_Function AddUnreadyVolume,FRemoveUnreadyVolume_Function RemoveUnreadyVolume)
```

AST · строки 6–10

```
9 Инициализирует — : Delegates(MakeShared<FSpatialReadinessAPIDelegates>(AddUnreadyVolume, RemoveUnreadyVolume))
10 Пустое тело функции.
```

<a id="sym-328079"></a>

## FSpatialReadinessAPI::~FSpatialReadinessAPI

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessAPI.cpp, строка 12 · function

```
FSpatialReadinessAPI::~FSpatialReadinessAPI()
```

AST · строки 12–22

```
14 Если (ensureMsgf(Delegates, TEXT("An internal spatial readiness interfaec was freed before the destruction of its outer")))
19   Вызывает Delegates->AddUnreadyVolumeDelegate.Unbind()
20   Вызывает Delegates->RemoveUnreadyVolumeDelegate.Unbind()
```

<a id="sym-328080"></a>

## FSpatialReadinessAPI::CreateVolume

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessAPI.cpp, строка 24 · function

```
FSpatialReadinessVolume FSpatialReadinessAPI::CreateVolume(const FBox & Bounds,const FString & Description)
```

AST · строки 24–36

```
27 Объявляет — FSpatialReadinessVolume ReadinessVolume(Delegates.ToWeakPtr(), Bounds, Description);
31 Вызывает ReadinessVolume.MarkUnready()
35 Возвращает ReadinessVolume
```

<a id="sym-328081"></a>

## FSpatialReadinessAPIDelegates::FSpatialReadinessAPIDelegates

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessAPIDelegates.cpp, строка 6 · function

```
FSpatialReadinessAPIDelegates::FSpatialReadinessAPIDelegates(FAddUnreadyVolume_Function AddUnreadyVolume,FRemoveUnreadyVolume_Function RemoveUnreadyVolume)
```

AST · строки 6–23

```
21 Вызывает AddUnreadyVolumeDelegate.BindLambda(AddUnreadyVolume)
22 Вызывает RemoveUnreadyVolumeDelegate.BindLambda(RemoveUnreadyVolume)
```

<a id="sym-328082"></a>

## FSpatialReadinessAPIDelegates::FSpatialReadinessAPIDelegates

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessAPIDelegates.h, строка 11 · prototype

```
FSpatialReadinessAPIDelegates::FSpatialReadinessAPIDelegates(FAddUnreadyVolume_Function AddUnreadyVolume,FRemoveUnreadyVolume_Function RemoveUnreadyVolume)
```

[Разбор связанной реализации](symbols-0329.md#sym-328081)

Комментарий исходника

```
Constructor which binds TFunctions
```

<a id="sym-328083"></a>

## FSpatialReadinessAPIDelegates::~FSpatialReadinessAPIDelegates

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessAPIDelegates.h, строка 15 · prototype

```
FSpatialReadinessAPIDelegates::~FSpatialReadinessAPIDelegates()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-328084"></a>

## __anona59be1120102

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessDebug.cpp, строка 28 · function

```
__anona59be1120102(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST с фрагментами · строки 28–169

```
27 Захват лямбды — []
29 Ветка препроцессора — #if !UE_BUILD_SHIPPING
30   Если (World == nullptr)
32     Вызывает UE_LOGF(LogSpatialReadiness, Log, "Can't print spatial readiness: no world")
33     Завершает вызов без значения
36   Объявляет — FPhysScene_Chaos* Scene = static_cast<FPhysScene_Chaos*>(World->GetPhysicsScene());
37   Если (Scene == nullptr)
39     Вызывает UE_LOGF(LogSpatialReadiness, Log, "Can't print spatial readiness: no physics scene")
40     Завершает вызов без значения
43   Объявляет — Chaos::FPhysicsSolver* Solver = Scene->GetSolver();
44   Если (Solver == nullptr)
46     Вызывает UE_LOGF(LogSpatialReadiness, Log, "Can't print spatial readiness: no solver")
47     Завершает вызов без значения
50   Объявляет — USpatialReadiness* SpatialReadiness = World->GetSubsystem<USpatialReadiness>();
51   Если (SpatialReadiness == nullptr)
53     Вызывает UE_LOGF(LogSpatialReadiness, Log, "Can't print spatial readiness: no spatial readiness subsystem")
54     Завершает вызов без значения
57   Объявляет — FSpatialReadinessSimCallback* SimCallback = SpatialReadiness->GetSimCallback();
58   Если (SimCallback == nullptr)
60     Вызывает UE_LOGF(LogSpatialReadiness, Log, "Can't print spatial readiness: no spatial readiness sim callback")
61     Завершает вызов без значения
66   Объявляет — int32 VolumeNum = 0;
67   Объявляет — TStringBuilder<(1<<14)> Builder;
68   Операция — Builder << "\nUnready Volumes (" << SimCallback->GetNumUnreadyVolumes_GT() << "):\n"
69   Вызывает SimCallback->ForEachVolumeData_GT([&Builder, &VolumeNum](const FUnreadyVolumeData_GT& Data) { FSingleParticlePhysicsProxy* Proxy = Data.Proxy; if (Proxy == nullptr) { return; } if (Proxy->GetMarkedDeleted()) { return; } FGeometryParticleHandle* UnreadyVolume = Proxy->GetHandle_LowLevel(); if (UnreadyVolume == nullptr) { return; } const FAABB3 Bounds = UnreadyVolume->WorldSpaceInflatedBounds(); Builder << " " << (VolumeNum++) << ". " #if WITH_SPATIAL_READINESS_DESCRIPTIONS << Data.Description << " : " #endif << *Bounds.ToString() << "\n"; })
98   Вызывает UE_LOGF(LogSpatialReadiness, Log, "%ls", *Builder)
105   Объявляет — bool bSortFrozen = false;
106   Перебор — for (const FString& Str : Args)
108     Если (Str.Compare("-s", ESearchCase::IgnoreCase) == 0)
110       Записывает в bSortFrozen значение true
111       Выходит из ближайшего цикла или switch — break;
116   Вызывает Solver->EnqueueCommandImmediate([SimCallback, bSortFrozen]() { TStringBuilder<(1<<14)> Builder; Builder << "\nFrozen Particles (" << SimCallback->GetNumUnreadyRigidParticles_PT() << "):\n"; // Make a lambda that will accumulate a string for printing frozen particles const auto PrintParticle = [&Builder](const Chaos::FPBDRigidParticleHandle* RigidParticle) -> bool { static int32 ParticleNum = 0; const FAABB3 Bounds = RigidParticle->WorldSpaceInflatedBounds(); const FVector Pos = RigidParticle->GetX(); const FName DebugName = *RigidParticle->GetDebugName(); Builder << " " << (ParticleNum++) << ". " << *DebugName.ToString() << " : " << *Pos.ToString() << "\n"; return true; }; if (bSortFrozen) { TArray<const Chaos::FPBDRigidParticleHandle*> Particles; Particles.Reserve(SimCallback->GetNumUnreadyRigidParticles_PT()); SimCallback->ForEachUnreadyRigidParticle_PT([&Particles](const Chaos::FPBDRigidParticleHandle* RigidParticle) -> bool { Particles.Add(RigidParticle); return true; }); Particles.Sort([](const Chaos::FPBDRigidParticleHandle& A, const Chaos::FPBDRigidParticleHandle& B) -> bool { const FVector AX = A.GetX(); const FVector BX = B.GetX(); return (AX.X < BX.X) || ( (AX.X == BX.X) && ( (AX.Y < BX.Y) || ( (AX.Y == BX.Y) && (AX.Z < BX.Z) ) ) ); }); for (const Chaos::FPBDRigidParticleHandle* Particle : Particles) { PrintParticle(Particle); } } else { SimCallback->ForEachUnreadyRigidParticle_PT(PrintParticle); } // Print the string UE_LOGF(LogSpatialReadiness, Log, "%ls", *Builder); })
```

<a id="sym-328085"></a>

## __anona59be1120102::__anona59be1120202

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessDebug.cpp, строка 70 · function

```
__anona59be1120102::__anona59be1120202(const FUnreadyVolumeData_GT& Data)
```

Лямбда AST с фрагментами · строки 70–95

```
69 Захват лямбды — [&Builder, &VolumeNum]
71 Объявляет — FSingleParticlePhysicsProxy* Proxy = Data.Proxy;
72 Если (Proxy == nullptr)
74   Завершает вызов без значения
77 Если (Proxy->GetMarkedDeleted())
79   Завершает вызов без значения
82 Объявляет — FGeometryParticleHandle* UnreadyVolume = Proxy->GetHandle_LowLevel();
83 Если (UnreadyVolume == nullptr)
85   Завершает вызов без значения
88 Объявляет — const FAABB3 Bounds = UnreadyVolume->WorldSpaceInflatedBounds();
90 Операция — Builder << " " << (VolumeNum++) << ". " #if WITH_SPATIAL_READINESS_DESCRIPTIONS << Data.Description << " : " #endif << *Bounds.ToString() << "\n"
```

<a id="sym-328086"></a>

## __anona59be1120102::__anona59be1120302

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessDebug.cpp, строка 117 · function

```
__anona59be1120102::__anona59be1120302()
```

Лямбда AST · строки 117–166

```
116 Захват лямбды — [SimCallback, bSortFrozen]
118 Объявляет — TStringBuilder<(1<<14)> Builder;
119 Операция — Builder << "\nFrozen Particles (" << SimCallback->GetNumUnreadyRigidParticles_PT() << "):\n"
122 Объявляет — const auto PrintParticle = [&Builder](const Chaos::FPBDRigidParticleHandle* RigidParticle) -> bool { static int32 ParticleNum = 0; const FAABB3 Bounds = RigidParticle->WorldSpaceInflatedBounds(); const FVector Pos = RigidParticle->GetX(); const FName DebugName = *RigidParticle->GetDebugName(); Builder << " " << (ParticleNum++) << ". " << *DebugName.ToString() << " : " << *Pos.ToString() << "\n"; return true; };
132 Если (bSortFrozen)
134   Объявляет — TArray<const Chaos::FPBDRigidParticleHandle*> Particles;
135   Вызывает Particles.Reserve(SimCallback->GetNumUnreadyRigidParticles_PT())
136   Вызывает SimCallback->ForEachUnreadyRigidParticle_PT([&Particles](const Chaos::FPBDRigidParticleHandle* RigidParticle) -> bool { Particles.Add(RigidParticle); return true; })
141   Вызывает Particles.Sort([](const Chaos::FPBDRigidParticleHandle& A, const Chaos::FPBDRigidParticleHandle& B) -> bool { const FVector AX = A.GetX(); const FVector BX = B.GetX(); return (AX.X < BX.X) || ( (AX.X == BX.X) && ( (AX.Y < BX.Y) || ( (AX.Y == BX.Y) && (AX.Z < BX.Z) ) ) ); })
154   Перебор — for (const Chaos::FPBDRigidParticleHandle* Particle : Particles)
156     Вызывает PrintParticle(Particle)
159 Иначе
161   Вызывает SimCallback->ForEachUnreadyRigidParticle_PT(PrintParticle)
165 Вызывает UE_LOGF(LogSpatialReadiness, Log, "%ls", *Builder)
```

<a id="sym-328087"></a>

## __anona59be1120102::__anona59be1120302::__anona59be1120402

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessDebug.cpp, строка 123 · function

```
bool __anona59be1120102::__anona59be1120302::__anona59be1120402(const Chaos::FPBDRigidParticleHandle* RigidParticle)
```

Лямбда AST · строки 123–130

```
122 Захват лямбды — [&Builder]
124 Объявляет — static int32 ParticleNum = 0;
125 Объявляет — const FAABB3 Bounds = RigidParticle->WorldSpaceInflatedBounds();
126 Объявляет — const FVector Pos = RigidParticle->GetX();
127 Объявляет — const FName DebugName = *RigidParticle->GetDebugName();
128 Операция — Builder << " " << (ParticleNum++) << ". " << *DebugName.ToString() << " : " << *Pos.ToString() << "\n"
129 Возвращает true
```

<a id="sym-328088"></a>

## __anona59be1120102::__anona59be1120302::__anona59be1120502

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessDebug.cpp, строка 137 · function

```
bool __anona59be1120102::__anona59be1120302::__anona59be1120502(const Chaos::FPBDRigidParticleHandle* RigidParticle)
```

Лямбда AST · строки 137–140

```
136 Захват лямбды — [&Particles]
138 Вызывает Particles.Add(RigidParticle)
139 Возвращает true
```

<a id="sym-328089"></a>

## __anona59be1120102::__anona59be1120302::__anona59be1120602

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessDebug.cpp, строка 142 · function

```
bool __anona59be1120102::__anona59be1120302::__anona59be1120602(const Chaos::FPBDRigidParticleHandle& A, const Chaos::FPBDRigidParticleHandle& B)
```

Лямбда AST · строки 142–153

```
141 Захват лямбды — []
143 Объявляет — const FVector AX = A.GetX();
144 Объявляет — const FVector BX = B.GetX();
145 Возвращает (AX.X < BX.X) || ( (AX.X == BX.X) && ( (AX.Y < BX.Y) || ( (AX.Y == BX.Y) && (AX.Z < BX.Z) ) ) )
```

<a id="sym-328090"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessLog.cpp, строка 4 · prototype

```
DEFINE_LOG_CATEGORY(LogSpatialReadiness)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-328091"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessModule.cpp, строка 6 · function

```
IMPLEMENT_MODULE(FDefaultModuleImpl,SpatialReadiness)
```

Границы Ctags · строки 6–8

```
8 Пустое тело функции.
```

<a id="sym-328092"></a>

## FSpatialReadinessModule::ShutdownModule

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessModule.cpp, строка 10 · function

```
void FSpatialReadinessModule::ShutdownModule()
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-328093"></a>

## __anon51aff4810111::IsParticleValid

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 32 · function

```
bool __anon51aff4810111::IsParticleValid(Chaos::FGeometryParticleHandle * ParticleHandle,TSharedPtr<FProxyTimestampBase,ESPMode::ThreadSafe> SyncTimestamp)
```

AST · строки 32–61

```
34 Если (ParticleHandle == nullptr)
36   Возвращает false
39 Если (SyncTimestamp.IsValid() == false)
41   Возвращает false
44 Если (SyncTimestamp->bDeleted)
46   Возвращает false
49 Объявляет — IPhysicsProxyBase* Proxy = ParticleHandle->PhysicsProxy();
50 Если (Proxy == nullptr)
52   Возвращает false
55 Если (!ensureMsgf(Proxy->GetSyncTimestamp() == SyncTimestamp, TEXT("particle's sync timestamp doesn't match the sync timestamp that was passed to the particle validity check!")))
57   Возвращает false
60 Возвращает true
```

<a id="sym-328094"></a>

## FSpatialReadinessCollisionQueryFilterCallback::~FSpatialReadinessCollisionQueryFilterCallback

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 87 · prototype

```
FSpatialReadinessCollisionQueryFilterCallback::~FSpatialReadinessCollisionQueryFilterCallback()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-328095"></a>

## FSpatialReadinessCollisionQueryFilterCallback::PreFilter

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 89 · function

```
ECollisionQueryHitType FSpatialReadinessCollisionQueryFilterCallback::PreFilter(const Chaos::FPerShapeData & Shape)
```

AST · строки 89–96

```
91 Если (!Shape.GetSimEnabled())
93   Возвращает ECollisionQueryHitType::None
95 Возвращает ECollisionQueryHitType::Touch
```

<a id="sym-328096"></a>

## FSpatialReadinessCollisionQueryFilterCallback::PreFilter

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 98 · function

```
ECollisionQueryHitType FSpatialReadinessCollisionQueryFilterCallback::PreFilter(const FQueryFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticle & Actor)
```

Возвращает результат PreFilter с аргументами Shape. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает PreFilter(Shape)
```

<a id="sym-328097"></a>

## FSpatialReadinessCollisionQueryFilterCallback::PreFilter

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 102 · function

```
ECollisionQueryHitType FSpatialReadinessCollisionQueryFilterCallback::PreFilter(const FQueryFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticleHandle & Actor)
```

Возвращает результат PreFilter с аргументами Shape. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает PreFilter(Shape)
```

<a id="sym-328098"></a>

## FSpatialReadinessSimCallback::FSpatialReadinessSimCallback

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 108 · function

```
FSpatialReadinessSimCallback::FSpatialReadinessSimCallback(FPhysScene_Chaos & InPhysicsScene)
```

AST · строки 108–112

```
109 Инициализирует — : PhysicsScene(InPhysicsScene) , UnreadyVolumeData_GT(256) , ParticleDataCache_PT()
112 Пустое тело функции.
```

<a id="sym-328099"></a>

## FSpatialReadinessSimCallback::GetEvolution

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 114 · function

```
FPBDRigidsEvolution * FSpatialReadinessSimCallback::GetEvolution()
```

AST · строки 114–122

```
116 Если (FPBDRigidsSolver* MySolver = static_cast<FPBDRigidsSolver*>(GetSolver()))
118   Возвращает MySolver->GetEvolution()
121 Возвращает nullptr
```

<a id="sym-328100"></a>

## FSpatialReadinessSimCallback::AddUnreadyVolume_GT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 124 · function

```
int32 FSpatialReadinessSimCallback::AddUnreadyVolume_GT(const FBox & Bounds,const FString & Description)
```

AST с фрагментами · строки 124–242

```
126 Вызывает SCOPE_CYCLE_COUNTER(STAT_SpatialReadiness_Physics_AddUnreadyVolumeGT)
130 Объявляет — FSpatialReadinessSimCallbackInput* SimInputPtr = GetProducerInputData_External();
131 Если (!ensureMsgf(SimInputPtr, TEXT("Failed to access sim callback object input")))
133   Возвращает INDEX_NONE
135 Объявляет — FSpatialReadinessSimCallbackInput& SimInput = *SimInputPtr;
138 Объявляет — const FVec3 BoxCenter = (Bounds.Min + Bounds.Max) * .5f;
139 Объявляет — const FVec3 BoxHalfExtent = (Bounds.Max - Bounds.Min) * .5f;
140 Объявляет — Chaos::FImplicitObjectPtr BoxGeom = MakeImplicitObjectPtr<TBox<FReal, 3>>(-BoxHalfExtent, BoxHalfExtent);
143 Объявляет — FActorCreationParams Params;
144 Записывает в Params.bSimulatePhysics значение false
145 Записывает в Params.bStatic значение true
146 Записывает в Params.InitialTM значение FTransform(FQuat::Identity, BoxCenter)
147 Записывает в Params.Scene значение &PhysicsScene
148 Объявляет — FSingleParticlePhysicsProxy* ParticleProxy = nullptr;
149 Вызывает FChaosEngineInterface::CreateActor(Params, ParticleProxy)
150 Если (!ensureMsgf(ParticleProxy, TEXT("Failed to create new particle proxy")))
152   Возвращает INDEX_NONE
154 Объявляет — FRigidBodyHandle_External& ParticleHandle = ParticleProxy->GetGameThreadAPI();
159 Объявляет — Chaos::Filter::FShapeFilterBuilder FilterBuilder;
160 Вызывает FilterBuilder.SetCollisionChannelIndex(ECollisionChannel::ECC_WorldDynamic)
161 Вызывает FilterBuilder.SetOverlapChannelMask(TNumericLimits<uint64>::Max())
162 Вызывает FilterBuilder.SetBlockChannelMask(TNumericLimits<uint64>::Max())
163 Вызывает FilterBuilder.SetFilterFlags(Chaos::EFilterFlags::SimpleCollision)
164 Вызывает FilterBuilder.SetFilterFlags(Chaos::EFilterFlags::ComplexCollision)
165 Вызывает FilterBuilder.SetFilterFlags(Chaos::EFilterFlags::CCD)
166 Вызывает FilterBuilder.SetFilterFlags(Chaos::EFilterFlags::StaticShape)
167 Объявляет — const Chaos::Filter::FShapeFilterData SimShapeFilterData = FilterBuilder.Build();
170 Объявляет — const bool bCreateQueryShape = CVarSpatialReadiness_CreateQueryShape.GetValueOnAnyThread();
172 Объявляет — Chaos::FImplicitObjectPtr GeomPtr = BoxGeom;
173 Если (bCreateQueryShape)
175   Объявляет — TArray<Chaos::FImplicitObjectPtr> Geometry{ BoxGeom, BoxGeom };
176   Записывает в GeomPtr значение MakeImplicitObjectPtr<Chaos::FImplicitObjectUnion>(MoveTemp(Geometry))
178 Вызывает ParticleHandle.SetGeometry(GeomPtr)
180 Вызывает ParticleHandle.SetShapeSimCollisionEnabled(0, true)
181 Вызывает ParticleHandle.SetShapeQueryCollisionEnabled(0, false)
182 Вызывает ParticleHandle.SetShapeFilterData(0, SimShapeFilterData)
183 Вызывает ParticleHandle.ShapesArray()[0]->SetIsProbe(true)
185 Если (bCreateQueryShape)
188   Объявляет — Chaos::Filter::FShapeFilterBuilder QueryFilterBuilder(SimShapeFilterData);
189   Вызывает QueryFilterBuilder.SetBlockChannelMask(0)
190   Объявляет — const Chaos::Filter::FShapeFilterData QueryShapeFilterData = QueryFilterBuilder.Build();
192   Вызывает ParticleHandle.SetShapeSimCollisionEnabled(1, false)
193   Вызывает ParticleHandle.SetShapeQueryCollisionEnabled(1, true)
194   Вызывает ParticleHandle.SetShapeFilterData(1, QueryShapeFilterData)
195   Вызывает ParticleHandle.ShapesArray()[1]->SetIsProbe(false)
198 Ветка препроцессора — #if CHAOS_DEBUG_NAME
199   Вызывает ParticleHandle.SetDebugName(MakeShared<FString>(FString::Printf(TEXT("UnreadyVolume: %s"), *Description)))
204 Объявляет — FScopedSceneLock_Chaos SceneLock(&PhysicsScene, EPhysicsInterfaceScopedLockType::Write);
205 Объявляет — TArray<FPhysicsActorHandle> Actors = { ParticleProxy };
206 Вызывает PhysicsScene.AddActorsToScene_AssumesLocked(Actors)
215 Объявляет — const int32 ParticleIndex = ParticleHandle.UniqueIdx().Idx;
216 Объявляет — const int32 VolumeIndex = ParticleIndex;
217 Объявляет — const bool bAdded = UnreadyVolumeData_GT.TryAdd(VolumeIndex, FUnreadyVolumeData_GT( ParticleProxy, Bounds, Description));
222 Вызывает ensureMsgf(bAdded, TEXT("Failed to add volume data to map - VolumeIndex already exists!"))
225 Вызывает SimInput.UnreadyVolumesToAdd.Add(ParticleProxy)
226 Вызывает SimInput.UnreadyVolumesToRemove.Remove(ParticleProxy)
229 Вызывает UE_LOGF(LogSpatialReadiness, Verbose, "Unready volume created.with index [%d]: %ls", VolumeIndex, *Description)
231 Ветка препроцессора — #if WITH_SPATIAL_READINESS_CVD
234   Фрагмент с неоднозначным синтаксисом — SCOPE_CYCLE_COUNTER(STAT_SpatialReadiness_Physics_ChaosVisualDebugger) const
235   Объявляет — FName Tag = *FString::Printf(TEXT("Created: %s"), *Description);
236   Объявляет — const FLinearColor Color = FLinearColor::Green;
237   Вызывает CVD_TRACE_DEBUG_DRAW_BOX(FBox(Bounds.Min, Bounds.Max), Tag, Color.ToFColorSRGB(), FChaosVisualDebuggerTrace::GetSolverID(*GetSolver()))
241 Возвращает VolumeIndex
```

<a id="sym-328101"></a>

## FSpatialReadinessSimCallback::RemoveUnreadyVolume_GT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 244 · function

```
void FSpatialReadinessSimCallback::RemoveUnreadyVolume_GT(int32 UnreadyVolumeIndex)
```

AST с фрагментами · строки 244–297

```
246 Вызывает SCOPE_CYCLE_COUNTER(STAT_SpatialReadiness_Physics_RemoveUnreadyVolumeGT)
248 Объявляет — FUnreadyVolumeData_GT* VolumeData = UnreadyVolumeData_GT.Find(UnreadyVolumeIndex);
249 Если (!ensureMsgf(VolumeData, TEXT("Trying to remove unready volume whos index is not being tracked")))
251   Завершает вызов без значения
254 Ветка препроцессора — #if WITH_SPATIAL_READINESS_CVD
256   Вызывает SCOPE_CYCLE_COUNTER(STAT_SpatialReadiness_Physics_ChaosVisualDebugger)
257   Ветка препроцессора — #if WITH_SPATIAL_READINESS_DESCRIPTIONS
258     Объявляет — const FName Tag = *FString::Printf(TEXT("Destroyed: %s"), *VolumeData->Description);
259     Ветка препроцессора — #else
260       Объявляет — const FName Tag = TEXT("Destroyed: Unready Volume");
262   Объявляет — const FLinearColor Color = FLinearColor::Red;
263   Вызывает CVD_TRACE_DEBUG_DRAW_BOX(VolumeData->Bounds, Tag, Color.ToFColorSRGB(), FChaosVisualDebuggerTrace::GetSolverID(*GetSolver()))
268 Объявляет — FSingleParticlePhysicsProxy* ParticleProxy = VolumeData->Proxy;
269 Если (!ensureMsgf(ParticleProxy, TEXT("Particle proxy associated with unready volume index was null")))
271   Завершает вызов без значения
274 Если (ensureMsgf(UnreadyVolumeData_GT.Find(UnreadyVolumeIndex), TEXT("No volume data associated with unready volume index")))
277   Вызывает UnreadyVolumeData_GT.Remove(UnreadyVolumeIndex)
279 Иначе
281   Вызывает UE_LOGF(LogSpatialReadiness, Warning, "Attempted to remove unready volume with index %d, but it wasn't found!", UnreadyVolumeIndex)
285 Объявляет — FSpatialReadinessSimCallbackInput* SimInput = GetProducerInputData_External();
286 Если (ensureMsgf(SimInput, TEXT("Failed to access sim input data")))
288   Вызывает SimInput->UnreadyVolumesToRemove.Add(ParticleProxy)
289   Вызывает SimInput->UnreadyVolumesToAdd.Remove(ParticleProxy)
293 Вызывает FChaosEngineInterface::ReleaseActor(ParticleProxy, &PhysicsScene)
296 Вызывает UE_LOGF(LogSpatialReadiness, Verbose, "Unready volume removed with index [%d]", UnreadyVolumeIndex)
```

<a id="sym-328102"></a>

## FSpatialReadinessSimCallback::QueryReadiness_GT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 299 · function

```
bool FSpatialReadinessSimCallback::QueryReadiness_GT(const FBox & Bounds,TArray<int32> & OutVolumeIndices,bool bAllUnreadyVolumes) const
```

AST · строки 299–365

```
302 Объявляет — constexpr static ECollisionChannel Channel = ECollisionChannel::ECC_PhysicsBody;
303 Объявляет — constexpr static uint8 ChannelBit = static_cast<uint8>(Channel);
304 Объявляет — constexpr static bool bComplex = false;
305 Объявляет — const bool bMulti = bAllUnreadyVolumes;
308 Объявляет — FCollisionQueryParams QueryParams(SCENE_QUERY_STAT(ReadinessQuery), false);
309 Записывает в QueryParams.bTraceComplex значение false
310 Объявляет — FCollisionObjectQueryParams ObjectParams(static_cast<uint8>(Channel));
311 Объявляет — FCollisionResponseContainer ResponseContainer;
312 Объявляет — const Chaos::Filter::FQueryFilterData CollisionFilterData = CreateChaosQueryFilterData(ChannelBit, bComplex, ResponseContainer, QueryParams, ObjectParams, bMulti);
313 Объявляет — FSpatialReadinessCollisionQueryFilterCallback QueryCallback;
314 Объявляет — EQueryFlags QueryFlags = EQueryFlags::PreFilter;
317 Объявляет — Chaos::FImplicitBox3 Geom = Chaos::FImplicitBox3(Bounds.Min, Bounds.Max, 0);
320 Объявляет — FPhysicsHitCallback<ChaosInterface::FOverlapHit> HitBuffer;
321 Вызывает FPhysicsCommand::ExecuteRead(&PhysicsScene, [this, &Geom, &HitBuffer, &QueryFlags, &CollisionFilterData, &QueryCallback]() { const ChaosInterface::FSceneQueryCommonParams CommonParams(QueryCallback, CollisionFilterData, QueryFlags); Chaos::Private::LowLevelOverlap(PhysicsScene, Geom, FTransform::Identity, HitBuffer, CommonParams); })
330 Вызывает OutVolumeIndices.Reset()
331 Цикл — for (int32 HitIdx = 0; HitIdx < HitBuffer.GetNumHits(); ++HitIdx)
334   Объявляет — const ChaosInterface::FOverlapHit& Hit = HitBuffer.GetHits()[HitIdx];
337   Объявляет — Chaos::FGeometryParticle* HitParticle = Hit.Actor;
338   Если (HitParticle == nullptr)
340     Переходит к следующей итерации — continue;
349   Объявляет — const uint32 VolumeIndex = HitParticle->UniqueIdx().Idx;
354   Если (UnreadyVolumeData_GT.Find(VolumeIndex) == nullptr)
356     Переходит к следующей итерации — continue;
360   Вызывает OutVolumeIndices.Add(VolumeIndex)
364 Возвращает OutVolumeIndices.Num() == 0
```

<a id="sym-328103"></a>

## FSpatialReadinessSimCallback::QueryReadiness_GT::__anon51aff4810202

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 323 · function

```
FSpatialReadinessSimCallback::QueryReadiness_GT::__anon51aff4810202()
```

Лямбда AST · строки 323–326

```
322 Захват лямбды — [this, &Geom, &HitBuffer, &QueryFlags, &CollisionFilterData, &QueryCallback]
324 Объявляет — const ChaosInterface::FSceneQueryCommonParams CommonParams(QueryCallback, CollisionFilterData, QueryFlags);
325 Вызывает Chaos::Private::LowLevelOverlap(PhysicsScene, Geom, FTransform::Identity, HitBuffer, CommonParams)
```

<a id="sym-328104"></a>

## FSpatialReadinessSimCallback::IsUnreadyVolume_PT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 367 · function

```
bool FSpatialReadinessSimCallback::IsUnreadyVolume_PT(const FGeometryParticleHandle & ParticleHandle) const
```

AST · строки 367–383

```
371 Если (ParticleHandle.ObjectState() != EObjectStateType::Static)
373   Возвращает false
377 Если (!UnreadyVolumeParticles_PT.Contains(static_cast<const FSingleParticlePhysicsProxy*>(ParticleHandle.PhysicsProxy())))
379   Возвращает false
382 Возвращает true
```

<a id="sym-328105"></a>

## FSpatialReadinessSimCallback::GetVolumeData_GT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 385 · function

```
const FUnreadyVolumeData_GT * FSpatialReadinessSimCallback::GetVolumeData_GT(int32 VolumeIndex) const
```

Возвращает результат UnreadyVolumeData_GT.Find с аргументами VolumeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает UnreadyVolumeData_GT.Find(VolumeIndex)
```

<a id="sym-328106"></a>

## FSpatialReadinessSimCallback::ForEachVolumeData_GT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 390 · function

```
void FSpatialReadinessSimCallback::ForEachVolumeData_GT(const TFunction<void (const FUnreadyVolumeData_GT &)> & Func)
```

AST · строки 390–396

```
392 Цикл — for (int32 Index = 0; Index < UnreadyVolumeData_GT.Num(); ++Index)
394   Вызывает Func(UnreadyVolumeData_GT.At(Index))
```

<a id="sym-328107"></a>

## FSpatialReadinessSimCallback::GetNumUnreadyVolumes_GT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 398 · function

```
int32 FSpatialReadinessSimCallback::GetNumUnreadyVolumes_GT() const
```

Возвращает результат UnreadyVolumeData_GT.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–401

```
400 Возвращает UnreadyVolumeData_GT.Num()
```

<a id="sym-328108"></a>

## FSpatialReadinessSimCallback::QueryReadiness_PT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 403 · function

```
bool FSpatialReadinessSimCallback::QueryReadiness_PT(const FAABB3 & Bounds,TArray<const FSingleParticlePhysicsProxy * > & OutVolumeProxies)
```

AST · строки 403–482

```
406 Объявляет — FPBDRigidsEvolution* Evolution = GetEvolution();
407 Если (Evolution == nullptr)
409   Возвращает false
414 Объявляет — const auto& ParticleFilter = [this](const FGeometryParticleHandle* Particle) -> bool { // If the particle has a single particle physics proxy (and it does, // I can almost guarantee it), then count it as a hit if it's in our // list of unready volume particles. if (const IPhysicsProxyBase* Proxy = Particle->PhysicsProxy()) { if (Proxy->GetType() == EPhysicsProxyType::SingleParticleProxy) { return UnreadyVolumeParticles_PT.Contains( static_cast<const Chaos::FSingleParticlePhysicsProxy*>(Proxy)); } } return false; };
434 Объявляет — const auto& ShapeFilter = [](const FPerShapeData* Shape, const FImplicitObject* Implicit) { return true; };
440 Объявляет — TArray<Private::FSimOverlapParticleShape> Overlaps;
441 Объявляет — const auto& OverlapCollector = [&Overlaps](const Private::FSimOverlapParticleShape& Overlap) { Overlaps.Add(Overlap); };
454 Вызывает Private::SimOverlapBounds(Evolution->GetSpatialAcceleration(), Bounds, ParticleFilter, ShapeFilter, OverlapCollector)
457 Вызывает OutVolumeProxies.Reset()
458 Перебор — for (const Private::FSimOverlapParticleShape& Overlap : Overlaps)
460   Объявляет — const Chaos::FGeometryParticleHandle* ParticleHandle = Overlap.HitParticle;
461   Если (ParticleHandle == nullptr)
463     Переходит к следующей итерации — continue;
466   Объявляет — const IPhysicsProxyBase* Proxy = ParticleHandle->PhysicsProxy();
467   Если (Proxy == nullptr)
469     Переходит к следующей итерации — continue;
472   Если (Proxy->GetType() != EPhysicsProxyType::SingleParticleProxy)
474     Переходит к следующей итерации — continue;
477   Вызывает OutVolumeProxies.Add(static_cast<const Chaos::FSingleParticlePhysicsProxy*>(Proxy))
481 Возвращает OutVolumeProxies.Num() == 0
```

<a id="sym-328109"></a>

## FSpatialReadinessSimCallback::QueryReadiness_PT::__anon51aff4810302

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 415 · function

```
bool FSpatialReadinessSimCallback::QueryReadiness_PT::__anon51aff4810302(const FGeometryParticleHandle* Particle)
```

Лямбда AST · строки 415–428

```
414 Захват лямбды — [this]
419 Если (const IPhysicsProxyBase* Proxy = Particle->PhysicsProxy())
421   Если (Proxy->GetType() == EPhysicsProxyType::SingleParticleProxy)
423     Возвращает UnreadyVolumeParticles_PT.Contains( static_cast<const Chaos::FSingleParticlePhysicsProxy*>(Proxy))
427 Возвращает false
```

<a id="sym-328110"></a>

## FSpatialReadinessSimCallback::QueryReadiness_PT::__anon51aff4810402

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 435 · function

```
FSpatialReadinessSimCallback::QueryReadiness_PT::__anon51aff4810402(const FPerShapeData* Shape, const FImplicitObject* Implicit)
```

Лямбда AST · строки 435–437

```
434 Захват лямбды — []
436 Возвращает true
```

<a id="sym-328111"></a>

## FSpatialReadinessSimCallback::QueryReadiness_PT::__anon51aff4810502

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 442 · function

```
FSpatialReadinessSimCallback::QueryReadiness_PT::__anon51aff4810502(const Private::FSimOverlapParticleShape& Overlap)
```

Лямбда AST · строки 442–444

```
441 Захват лямбды — [&Overlaps]
443 Вызывает Overlaps.Add(Overlap)
```

<a id="sym-328112"></a>

## FSpatialReadinessSimCallback::FreezeParticles_PT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 484 · function

```
void FSpatialReadinessSimCallback::FreezeParticles_PT()
```

AST с фрагментами · строки 484–535

```
486 Вызывает SCOPE_CYCLE_COUNTER(STAT_SpatialReadiness_Physics_FreezeParticlesPT)
488 Объявляет — FPBDRigidsEvolution* Evolution = GetEvolution();
489 Если (!ensureMsgf(Evolution, TEXT("Attempted to freeze particle, but had no evolution")))
491   Завершает вызов без значения
494 Вызывает ForEachUnreadyRigidParticle_PT([&](Chaos::FPBDRigidParticleHandle* RigidParticle, const int FreezeFrames) { const EObjectStateType ObjectState = RigidParticle->ObjectState(); if (ObjectState == EObjectStateType::Static) { // This object is already static, so continue on to the next one return true; } // Get the geometry particle FGeometryParticleHandle* GeometryParticle = RigidParticle; // Cache the current object state ParticleDataCache_PT.Add({ GeometryParticle, ObjectState }); // Set the object state to static Evolution->SetParticleObjectState(RigidParticle, EObjectStateType::Static); #if ENABLE_DRAW_DEBUG if (CVarSpatialReadinessDebugDraw.GetValueOnAnyThread()) { // Draw debug box around the frozen object SCOPE_CYCLE_COUNTER(STAT_SpatialReadiness_Physics_DebugDraw) const FAABB3 Bounds = RigidParticle->WorldSpaceInflatedBounds(); Chaos::FDebugDrawQueue::GetInstance().DrawDebugBox(Bounds.Center(), Bounds.Extents() * .5f, FQuat::Identity, FColor::Yellow, false, -1.f, -1, 0.f); } #endif #if WITH_SPATIAL_READINESS_CVD { // Draw a box in CVD representing the frozen object SCOPE_CYCLE_COUNTER(STAT_SpatialReadiness_Physics_ChaosVisualDebugger) const FName Tag = *FString::Printf(TEXT("%s (%d)"), *RigidParticle->GetDebugName().Left(25), FreezeFrames); const FAABB3 Bounds = RigidParticle->WorldSpaceInflatedBounds(); CVD_TRACE_DEBUG_DRAW_BOX(FBox(Bounds.Min(), Bounds.Max()), Tag, FColor::Yellow, FChaosVisualDebuggerTrace::GetSolverID(*GetSolver())); } #endif // Continue on to the next one return true; })
```

<a id="sym-328113"></a>

## FSpatialReadinessSimCallback::FreezeParticles_PT::__anon51aff4810602

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 495 · function

```
FSpatialReadinessSimCallback::FreezeParticles_PT::__anon51aff4810602(Chaos::FPBDRigidParticleHandle* RigidParticle, const int FreezeFrames)
```

Лямбда AST с фрагментами · строки 495–534

```
494 Захват лямбды — [&]
496 Объявляет — const EObjectStateType ObjectState = RigidParticle->ObjectState();
497 Если (ObjectState == EObjectStateType::Static)
500   Возвращает true
504 Объявляет — FGeometryParticleHandle* GeometryParticle = RigidParticle;
507 Вызывает ParticleDataCache_PT.Add({ GeometryParticle, ObjectState })
510 Вызывает Evolution->SetParticleObjectState(RigidParticle, EObjectStateType::Static)
512 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
513   Если (CVarSpatialReadinessDebugDraw.GetValueOnAnyThread())
516     Фрагмент с неоднозначным синтаксисом — SCOPE_CYCLE_COUNTER(STAT_SpatialReadiness_Physics_DebugDraw) const
517     Объявляет — FAABB3 Bounds = RigidParticle->WorldSpaceInflatedBounds();
518     Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugBox(Bounds.Center(), Bounds.Extents() * .5f, FQuat::Identity, FColor::Yellow, false, -1.f, -1, 0.f)
522 Ветка препроцессора — #if WITH_SPATIAL_READINESS_CVD
525   Фрагмент с неоднозначным синтаксисом — SCOPE_CYCLE_COUNTER(STAT_SpatialReadiness_Physics_ChaosVisualDebugger) const
526   Объявляет — FName Tag = *FString::Printf(TEXT("%s (%d)"), *RigidParticle->GetDebugName().Left(25), FreezeFrames);
527   Объявляет — const FAABB3 Bounds = RigidParticle->WorldSpaceInflatedBounds();
528   Вызывает CVD_TRACE_DEBUG_DRAW_BOX(FBox(Bounds.Min(), Bounds.Max()), Tag, FColor::Yellow, FChaosVisualDebuggerTrace::GetSolverID(*GetSolver()))
533 Возвращает true
```

<a id="sym-328114"></a>

## FSpatialReadinessSimCallback::UnFreezeParticles_PT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 537 · function

```
void FSpatialReadinessSimCallback::UnFreezeParticles_PT()
```

AST с фрагментами · строки 537–562

```
539 Вызывает SCOPE_CYCLE_COUNTER(STAT_SpatialReadiness_Physics_UnFreezeParticlesPT)
541 Объявляет — FPBDRigidsEvolution* Evolution = GetEvolution();
542 Если (!ensureMsgf(Evolution, TEXT("Attempted to un-freeze particles, but had no evolution")))
544   Завершает вызов без значения
548 Перебор — for (TPair<FGeometryParticleHandle*, EObjectStateType>& ParticleData : ParticleDataCache_PT)
550   Объявляет — FPBDRigidParticleHandle* RigidParticle = ParticleData.Key->CastToRigidParticle();
551   Если (RigidParticle == nullptr)
553     Переходит к следующей итерации — continue;
557   Вызывает Evolution->SetParticleObjectState(RigidParticle, ParticleData.Value)
561 Вызывает ParticleDataCache_PT.Reset()
```

<a id="sym-328115"></a>

## FSpatialReadinessSimCallback::DecrementUnreadyRigidParticles_PT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 564 · function

```
void FSpatialReadinessSimCallback::DecrementUnreadyRigidParticles_PT()
```

AST с фрагментами · строки 564–576

```
566 Вызывает SCOPE_CYCLE_COUNTER(STAT_SpatialReadiness_Physics_DecrementUnreadyRigidParticlesPT)
569 Цикл — for (auto It = UnreadyRigidParticles_PT.CreateIterator(); It; ++It)
571   Если (IsParticleValid(It->Key, It->Value.SyncTimeStamp.Pin()) == false || --It->Value.FreezeFrames < 0)
573     Вызывает It.RemoveCurrent()
```

<a id="sym-328116"></a>

## FSpatialReadinessSimCallback::OnPreSimulate_Internal

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 578 · function

```
void FSpatialReadinessSimCallback::OnPreSimulate_Internal()
```

AST с фрагментами · строки 578–599

```
580 Вызывает SCOPE_CYCLE_COUNTER(STAT_SpatialReadiness_Physics_PreSimulate)
583 Если (const FSpatialReadinessSimCallbackInput* Input = GetConsumerInput_Internal())
586   Перебор — for (FSingleParticlePhysicsProxy* ParticleProxy : Input->UnreadyVolumesToAdd)
588     Вызывает UnreadyVolumeParticles_PT.Add(ParticleProxy)
592   Перебор — for (FSingleParticlePhysicsProxy* ParticleProxy : Input->UnreadyVolumesToRemove)
594     Вызывает UnreadyVolumeParticles_PT.Remove(ParticleProxy)
598 Вызывает DecrementUnreadyRigidParticles_PT()
```

<a id="sym-328117"></a>

## FSpatialReadinessSimCallback::OnParticlesRegistered_Internal

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 601 · function

```
void FSpatialReadinessSimCallback::OnParticlesRegistered_Internal(TArray<FSingleParticlePhysicsProxy * > & RegisteredProxies)
```

AST с фрагментами · строки 601–642

```
603 Фрагмент с неоднозначным синтаксисом — SCOPE_CYCLE_COUNTER(STAT_SpatialReadiness_Physics_ParticlesRegistered) // The number of frames we keep frozen particles frozen const
606 Объявляет — int32 FreezeFrames = FMath::Max(1, CVarSpatialReadiness_SimTickFreezeFrames.GetValueOnAnyThread());
610 Перебор — for (FSingleParticlePhysicsProxy* ParticleProxy : RegisteredProxies)
612   Объявляет — FGeometryParticleHandle* GeometryParticle = ParticleProxy->GetHandle_LowLevel();
613   Если (GeometryParticle == nullptr)
615     Переходит к следующей итерации — continue;
618   Объявляет — FPBDRigidParticleHandle* RigidParticle = GeometryParticle->CastToRigidParticle();
619   Если (RigidParticle == nullptr)
621     Переходит к следующей итерации — continue;
624   Объявляет — TWeakPtr<FProxyTimestampBase, ESPMode::ThreadSafe> SyncTimeStamp = ParticleProxy->GetSyncTimestamp();
625   Если (SyncTimeStamp.IsValid() == false)
627     Переходит к следующей итерации — continue;
631   Объявляет — TArray<const FSingleParticlePhysicsProxy*> VolumeProxies;
632   Объявляет — const FAABB3 QueryBounds = RigidParticle->WorldSpaceInflatedBounds();
633   Если (!QueryReadiness_PT(QueryBounds, VolumeProxies))
639     Записывает в UnreadyRigidParticles_PT.FindOrAdd(RigidParticle) значение { SyncTimeStamp, FreezeFrames + 1 }
```

<a id="sym-328118"></a>

## FSpatialReadinessSimCallback::OnMidPhaseModification_Internal

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 644 · function

```
void FSpatialReadinessSimCallback::OnMidPhaseModification_Internal(FMidPhaseModifierAccessor & Accessor)
```

AST с фрагментами · строки 644–662

```
646 Вызывает SCOPE_CYCLE_COUNTER(STAT_SpatialReadiness_Physics_MidPhase)
648 Выбор ветви — switch (GetMidPhaseStrategy(Accessor))
650   Ветка ESpatialReadinessSimCallback_MidPhaseStrategy::PrioritizeUnreadyVolumes
651     Вызывает OnMidPhaseModification_PrioritizeUnreadyVolumes(Accessor)
652     Выходит из ближайшего цикла или switch — break;
654   Ветка ESpatialReadinessSimCallback_MidPhaseStrategy::PrioritizeMidPhases
655     Вызывает OnMidPhaseModification_PrioritizeMidPhases(Accessor)
656     Выходит из ближайшего цикла или switch — break;
658   Ветка ESpatialReadinessSimCallback_MidPhaseStrategy::Grid
659     Вызывает OnMidPhaseModification_Grid(Accessor)
660     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-328119"></a>

## FSpatialReadinessSimCallback::GetFreezeFrames

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 664 · function

```
int32 FSpatialReadinessSimCallback::GetFreezeFrames()
```

AST · строки 664–667

```
666 Возвращает FMath::Max(1, CVarSpatialReadiness_SimTickFreezeFrames.GetValueOnAnyThread())
```

<a id="sym-328120"></a>

## FSpatialReadinessSimCallback::GetMidPhaseStrategy

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 669 · function

```
ESpatialReadinessSimCallback_MidPhaseStrategy FSpatialReadinessSimCallback::GetMidPhaseStrategy(const Chaos::FMidPhaseModifierAccessor & Accessor) const
```

AST · строки 669–695

```
674 Объявляет — const int32 MidPhaseStrategy = CVarSpatialReadiness_MidPhaseStrategy.GetValueOnAnyThread();
675 Если (MidPhaseStrategy < static_cast<int32>(ESpatialReadinessSimCallback_MidPhaseStrategy::COUNT))
677   Возвращает ESpatialReadinessSimCallback_MidPhaseStrategy(MidPhaseStrategy)
679 Иначе
679   Если (MidPhaseStrategy == 3)
681     Объявляет — const int32 NumMidPhases = Accessor.GetNumMidPhases();
682     Объявляет — const int32 NumUnreadyVolumes = UnreadyVolumeParticles_PT.Num();
683     Объявляет — const float RatioThreshold = CVarSpatialReadiness_MidPhaseStrategy_Dynamic_ThresholdRatioMidPhasesToUnreadyVolumes.GetValueOnAnyThread();
684     Объявляет — const float Ratio = NumUnreadyVolumes > 0 ? static_cast<float>(NumMidPhases) / static_cast<float>(NumUnreadyVolumes) : RatioThreshold;
688     Возвращает Ratio < RatioThreshold ? ESpatialReadinessSimCallback_MidPhaseStrategy::PrioritizeMidPhases : ESpatialReadinessSimCallback_MidPhaseStrategy::PrioritizeUnreadyVolumes
694 Возвращает ESpatialReadinessSimCallback_MidPhaseStrategy::PrioritizeUnreadyVolumes
```

<a id="sym-328121"></a>

## FSpatialReadinessSimCallback::OnMidPhaseModification_PrioritizeUnreadyVolumes

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 697 · function

```
void FSpatialReadinessSimCallback::OnMidPhaseModification_PrioritizeUnreadyVolumes(FMidPhaseModifierAccessor & Accessor)
```

AST с фрагментами · строки 697–785

```
699 Вызывает SCOPE_CYCLE_COUNTER(STAT_SpatialReadiness_Physics_MidPhase_PrioritizeUnreadyVolumes)
702 Перебор — for (FSingleParticlePhysicsProxy* UnreadyProxy : UnreadyVolumeParticles_PT)
704   Объявляет — FGeometryParticleHandle* UnreadyVolume = UnreadyProxy->GetHandle_LowLevel();
705   Если (UnreadyVolume == nullptr)
707     Переходит к следующей итерации — continue;
709   Если (UnreadyProxy->GetMarkedDeleted())
711     Перебор — for (FMidPhaseModifier& MidPhase : Accessor.GetMidPhases(UnreadyVolume))
714       Вызывает MidPhase.Disable()
716     Переходит к следующей итерации — continue;
719   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
720     Если (CVarSpatialReadinessDebugDraw.GetValueOnAnyThread())
722       Фрагмент с неоднозначным синтаксисом — SCOPE_CYCLE_COUNTER(STAT_SpatialReadiness_Physics_DebugDraw) const
723       Объявляет — FAABB3 Bounds = UnreadyVolume->WorldSpaceInflatedBounds();
724       Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugBox(Bounds.Center(), Bounds.Extents() * .5f, FQuat::Identity, FColor::Red, false, -1.f, -1, 0.f)
728   Ветка препроцессора — #if WITH_SPATIAL_READINESS_CVD
730     Фрагмент с неоднозначным синтаксисом — SCOPE_CYCLE_COUNTER(STAT_SpatialReadiness_Physics_ChaosVisualDebugger) // Draw a box in CVD representing the unready volume const
732     Объявляет — FName Tag = *UnreadyVolume->GetDebugName();
733     Объявляет — const FLinearColor Color = FLinearColor(1.f, .25f, .5f);
734     Объявляет — const FAABB3 Bounds = UnreadyVolume->WorldSpaceInflatedBounds();
735     Вызывает CVD_TRACE_DEBUG_DRAW_BOX(FBox(Bounds.Min(), Bounds.Max()), Tag, Color.ToFColorSRGB(), FChaosVisualDebuggerTrace::GetSolverID(*GetSolver()))
741   Перебор — for (FMidPhaseModifier& MidPhase : Accessor.GetMidPhases(UnreadyVolume))
744     Вызывает MidPhase.Disable()
747     Объявляет — FGeometryParticleHandle* GeometryParticle = MidPhase.GetOtherParticle(UnreadyVolume);
748     Если (GeometryParticle == nullptr)
750       Переходит к следующей итерации — continue;
753     Объявляет — FPBDRigidParticleHandle* RigidParticle = GeometryParticle->CastToRigidParticle();
754     Если (RigidParticle == nullptr)
756       Переходит к следующей итерации — continue;
759     Объявляет — FSingleParticlePhysicsProxy* RigidProxy = static_cast<FSingleParticlePhysicsProxy*>(RigidParticle->PhysicsProxy());
760     Если (RigidProxy == nullptr)
762       Переходит к следующей итерации — continue;
765     Объявляет — TWeakPtr<FProxyTimestampBase, ESPMode::ThreadSafe> SyncTimeStamp = RigidProxy->GetSyncTimestamp();
766     Если (SyncTimeStamp.IsValid() == false)
768       Переходит к следующей итерации — continue;
771     Ветка препроцессора — #if ENABLE_DRAW_DEBUG
772       Если (CVarSpatialReadinessDebugDraw.GetValueOnAnyThread())
774         Фрагмент с неоднозначным синтаксисом — SCOPE_CYCLE_COUNTER(STAT_SpatialReadiness_Physics_DebugDraw) const
775         Объявляет — FAABB3 Bounds = RigidParticle->WorldSpaceInflatedBounds();
776         Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugBox(Bounds.Center(), Bounds.Extents() * .5f, FQuat::Identity, FColor::Yellow, false, -1.f, -1, 0.f)
781     Записывает в UnreadyRigidParticles_PT.FindOrAdd(RigidParticle) значение { SyncTimeStamp, GetFreezeFrames()}
```

<a id="sym-328122"></a>

## FSpatialReadinessSimCallback::OnMidPhaseModification_PrioritizeMidPhases

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 787 · function

```
void FSpatialReadinessSimCallback::OnMidPhaseModification_PrioritizeMidPhases(FMidPhaseModifierAccessor & Accessor)
```

AST с фрагментами · строки 787–847

```
789 Вызывает SCOPE_CYCLE_COUNTER(STAT_SpatialReadiness_Physics_MidPhase_PrioritizeMidPhases) Accessor.VisitMidPhases([this](FMidPhaseModifier& MidPhase) { FGeometryParticleHandle* UnreadyVolume; FGeometryParticleHandle* GeometryParticle; MidPhase.GetParticles(&UnreadyVolume, &GeometryParticle); // Make sure we really have 2 particles if (UnreadyVolume == nullptr || GeometryParticle == nullptr) { return; } // Make sure one of them is an unready volume particle if (!IsUnreadyVolume_PT(*UnreadyVolume)) { Swap(UnreadyVolume, GeometryParticle); if (!IsUnreadyVolume_PT(*UnreadyVolume)) { // Neither particle was an unready volume return; } } // Disable the midphase for unready volumes MidPhase.Disable(); if (UnreadyVolume->PhysicsProxy()->GetMarkedDeleted()) { return; } // Make sure the other one is a rigid - this should always pass // because you can't have generated a midphase without at least // one simulating particle. FPBDRigidParticleHandle* RigidParticle = GeometryParticle->CastToRigidParticle(); if (RigidParticle == nullptr) { return; } FSingleParticlePhysicsProxy* RigidProxy = static_cast<FSingleParticlePhysicsProxy*>(RigidParticle->PhysicsProxy()); if (RigidProxy == nullptr) { return; } TWeakPtr<FProxyTimestampBase, ESPMode::ThreadSafe> SyncTimeStamp = RigidProxy->GetSyncTimestamp(); if (SyncTimeStamp.IsValid() == false) { return; } // Add the particle to the list of particles to freeze UnreadyRigidParticles_PT.FindOrAdd(RigidParticle) = { SyncTimeStamp, GetFreezeFrames()}; })
```

<a id="sym-328123"></a>

## FSpatialReadinessSimCallback::OnMidPhaseModification_PrioritizeMidPhases::__anon51aff4810702

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 792 · function

```
FSpatialReadinessSimCallback::OnMidPhaseModification_PrioritizeMidPhases::__anon51aff4810702(FMidPhaseModifier& MidPhase)
```

Лямбда AST · строки 792–846

```
791 Захват лямбды — [this]
793 Объявляет — FGeometryParticleHandle* UnreadyVolume;
794 Объявляет — FGeometryParticleHandle* GeometryParticle;
795 Вызывает MidPhase.GetParticles(&UnreadyVolume, &GeometryParticle)
798 Если (UnreadyVolume == nullptr || GeometryParticle == nullptr)
800   Завершает вызов без значения
804 Если (!IsUnreadyVolume_PT(*UnreadyVolume))
806   Вызывает Swap(UnreadyVolume, GeometryParticle)
807   Если (!IsUnreadyVolume_PT(*UnreadyVolume))
810     Завершает вызов без значения
815 Вызывает MidPhase.Disable()
817 Если (UnreadyVolume->PhysicsProxy()->GetMarkedDeleted())
819   Завершает вызов без значения
825 Объявляет — FPBDRigidParticleHandle* RigidParticle = GeometryParticle->CastToRigidParticle();
826 Если (RigidParticle == nullptr)
828   Завершает вызов без значения
831 Объявляет — FSingleParticlePhysicsProxy* RigidProxy = static_cast<FSingleParticlePhysicsProxy*>(RigidParticle->PhysicsProxy());
832 Если (RigidProxy == nullptr)
834   Завершает вызов без значения
837 Объявляет — TWeakPtr<FProxyTimestampBase, ESPMode::ThreadSafe> SyncTimeStamp = RigidProxy->GetSyncTimestamp();
838 Если (SyncTimeStamp.IsValid() == false)
840   Завершает вызов без значения
844 Записывает в UnreadyRigidParticles_PT.FindOrAdd(RigidParticle) значение { SyncTimeStamp, GetFreezeFrames()}
```

<a id="sym-328124"></a>

## FSpatialReadinessSimCallback::OnMidPhaseModification_Grid

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 849 · function

```
void FSpatialReadinessSimCallback::OnMidPhaseModification_Grid(FMidPhaseModifierAccessor & Accessor)
```

AST с фрагментами · строки 849–858

```
851 Вызывает SCOPE_CYCLE_COUNTER(STAT_SpatialReadiness_Physics_MidPhase_Grid)
857 Вызывает OnMidPhaseModification_PrioritizeUnreadyVolumes(Accessor)
```

<a id="sym-328125"></a>

## FSpatialReadinessSimCallback::OnPreIntegrate_Internal

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 860 · function

```
void FSpatialReadinessSimCallback::OnPreIntegrate_Internal()
```

Передаёт управление FreezeParticles_PT без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 860–863

```
862 Вызывает FreezeParticles_PT()
```

<a id="sym-328126"></a>

## FSpatialReadinessSimCallback::OnPostIntegrate_Internal

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 865 · function

```
void FSpatialReadinessSimCallback::OnPostIntegrate_Internal()
```

Передаёт управление UnFreezeParticles_PT без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 865–868

```
867 Вызывает UnFreezeParticles_PT()
```

<a id="sym-328127"></a>

## FSpatialReadinessSimCallback::OnPreSolve_Internal

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 870 · function

```
void FSpatialReadinessSimCallback::OnPreSolve_Internal()
```

Передаёт управление FreezeParticles_PT без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 870–873

```
872 Вызывает FreezeParticles_PT()
```

<a id="sym-328128"></a>

## FSpatialReadinessSimCallback::OnPostSolve_Internal

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 875 · function

```
void FSpatialReadinessSimCallback::OnPostSolve_Internal()
```

Передаёт управление UnFreezeParticles_PT без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 875–878

```
877 Вызывает UnFreezeParticles_PT()
```

<a id="sym-328129"></a>

## FSpatialReadinessSimCallback::FHashMapTraits::GetElementID

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 880 · function

```
uint32 FSpatialReadinessSimCallback::FHashMapTraits::GetElementID(const FUnreadyVolumeData_GT & Element)
```

Границы Ctags · строки 880–887

```
882 Если (FSingleParticlePhysicsProxy* Proxy = Element.Proxy)
884   Возвращает Proxy->GetGameThreadAPI().UniqueIdx().Idx
886 Возвращает INDEX_NONE
```

<a id="sym-328130"></a>

## FSpatialReadinessSimCallback::ForEachUnreadyRigidParticle_PT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 889 · function

```
void FSpatialReadinessSimCallback::ForEachUnreadyRigidParticle_PT(const TFunction<bool (Chaos::FPBDRigidParticleHandle *)> & Lambda) const
```

AST · строки 889–892

```
891 Вызывает ForEachUnreadyRigidParticle_PT([&Lambda](Chaos::FPBDRigidParticleHandle* Particle, int) { return Lambda(Particle); })
```

<a id="sym-328131"></a>

## FSpatialReadinessSimCallback::ForEachUnreadyRigidParticle_PT::__anon51aff4810802

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 891 · function

```
FSpatialReadinessSimCallback::ForEachUnreadyRigidParticle_PT::__anon51aff4810802(Chaos::FPBDRigidParticleHandle* Particle, int)
```

Лямбда AST · строки 891–891

```
891 Захват лямбды — [&Lambda]
891 Возвращает Lambda(Particle)
```

<a id="sym-328132"></a>

## FSpatialReadinessSimCallback::ForEachUnreadyRigidParticle_PT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 894 · function

```
void FSpatialReadinessSimCallback::ForEachUnreadyRigidParticle_PT(const TFunction<bool (Chaos::FPBDRigidParticleHandle *,int)> & Lambda) const
```

AST · строки 894–908

```
896 Цикл — for (auto It = UnreadyRigidParticles_PT.CreateConstIterator(); It; ++It)
898   Если (IsParticleValid(It->Key, It->Value.SyncTimeStamp.Pin()) == false)
900     Переходит к следующей итерации — continue;
903   Если (Lambda(It->Key, It->Value.FreezeFrames) == false)
905     Завершает вызов без значения
```

<a id="sym-328133"></a>

## FSpatialReadinessSimCallback::GetNumUnreadyRigidParticles_PT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSimCallback.cpp, строка 910 · function

```
int32 FSpatialReadinessSimCallback::GetNumUnreadyRigidParticles_PT() const
```

Возвращает результат UnreadyRigidParticles_PT.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 910–913

```
912 Возвращает UnreadyRigidParticles_PT.Num()
```

<a id="sym-328134"></a>

## USpatialReadiness::USpatialReadiness

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSubsystem.cpp, строка 29 · function

```
USpatialReadiness::USpatialReadiness()
```

AST · строки 29–31

```
30 Инициализирует — : Super() , SpatialReadiness(this, &This::AddUnreadyVolume, &This::RemoveUnreadyVolume)
31 Пустое тело функции.
```

<a id="sym-328135"></a>

## USpatialReadiness::USpatialReadiness

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSubsystem.cpp, строка 33 · function

```
USpatialReadiness::USpatialReadiness(FVTableHelper & Helper)
```

AST · строки 33–35

```
34 Инициализирует — : Super(Helper) , SpatialReadiness(this, &This::AddUnreadyVolume, &This::RemoveUnreadyVolume)
35 Пустое тело функции.
```

<a id="sym-328136"></a>

## USpatialReadiness::StaticShouldCreateSubsystem

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSubsystem.cpp, строка 37 · function

```
bool USpatialReadiness::StaticShouldCreateSubsystem(UObject * Outer)
```

AST · строки 37–59

```
42 Если (UWorld* MyWorld = Outer->GetWorld())
44   Объявляет — const ENetMode NetMode = MyWorld->GetNetMode();
45   Если (NetMode == NM_Client && CVarSpatialReadiness_OnClient.GetValueOnAnyThread())
47     Возвращает true
49   Иначе
49     Если (NetMode == NM_DedicatedServer && CVarSpatialReadiness_OnDedicatedServer.GetValueOnAnyThread())
51       Возвращает true
53     Иначе
53       Если (NetMode == NM_Standalone && CVarSpatialReadiness_OnStandalone.GetValueOnAnyThread())
55         Возвращает true
58 Возвращает false
```

<a id="sym-328137"></a>

## USpatialReadiness::ShouldCreateSubsystem

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSubsystem.cpp, строка 61 · function

```
bool USpatialReadiness::ShouldCreateSubsystem(UObject * Outer) const
```

Возвращает результат USpatialReadiness::StaticShouldCreateSubsystem с аргументами Outer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает USpatialReadiness::StaticShouldCreateSubsystem(Outer)
```

<a id="sym-328138"></a>

## USpatialReadiness::OnWorldBeginPlay

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSubsystem.cpp, строка 66 · function

```
void USpatialReadiness::OnWorldBeginPlay(UWorld & InWorld)
```

AST · строки 66–70

```
68 Вызывает Super::OnWorldBeginPlay(InWorld)
69 Вызывает CreateSimCallback()
```

<a id="sym-328139"></a>

## USpatialReadiness::OnDebugDraw

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSubsystem.cpp, строка 73 · function

```
void USpatialReadiness::OnDebugDraw(UCanvas * Canvas,APlayerController * PlayerController)
```

AST · строки 73–137

```
75 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
76   Если (Canvas == nullptr)
76     Завершает вызов без значения
77   Если (PlayerController == nullptr)
78     Записывает в PlayerController значение GetWorld()->GetFirstPlayerController()
80   Если (PlayerController == nullptr)
80     Завершает вызов без значения
83   Объявляет — APawn* PlayerPawn = PlayerController->GetPawn();
84   Если (PlayerPawn == nullptr)
84     Завершает вызов без значения
85   Объявляет — FVector PlayerOrigin, PlayerExtents;
86   Вызывает PlayerPawn->GetActorBounds(true, PlayerOrigin, PlayerExtents)
87   Объявляет — const FBox PlayerBounds = FBox(PlayerOrigin - (.5f * PlayerExtents), PlayerOrigin + (.5f * PlayerExtents));
90   Объявляет — TArray<FString> Descriptions;
91   Объявляет — const bool bIsReady = QueryReadiness(PlayerBounds, Descriptions, true);
93   Объявляет — const FLinearColor Color = bIsReady ? FLinearColor::Green : FLinearColor::Red;
96   Вызывает DrawDebugBox(GetWorld(), PlayerOrigin, PlayerExtents, FQuat::Identity, Color.ToFColor(false))
99   Объявляет — const FName PlayerTag = *AActor::GetDebugName(PlayerPawn);
100   Объявляет — const FLinearColor PlayerColor = FLinearColor(0.f, .5f, 1.f);
101   Вызывает CVD_TRACE_DEBUG_DRAW_BOX(PlayerBounds, PlayerTag, PlayerColor.ToFColorSRGB(), FChaosVisualDebuggerTrace::GetSolverID(*GetSolver()))
104   Объявляет — int32 Y = 300;
105   Объявляет — int32 X = 100;
106   Объявляет — UFont* Font = GEngine->GetSmallFont();
107   Объявляет — float CharWidth = 0.0f;
108   Объявляет — float CharHeight = 0.0f;
109   Вызывает Font->GetCharSize('W', CharWidth, CharHeight)
110   Объявляет — const float ColumnWidth = 32 * CharWidth;
111   Объявляет — const int32 FontHeight = Font->GetMaxCharHeight() + 2.0f;
112   Объявляет — const FLinearColor BackgroundColor = FColor::Black;
115   Если (bIsReady)
117     Вызывает Canvas->Canvas->DrawTile(X - 2, Y - 2, ColumnWidth + 2, FontHeight + 2, 0, 0, 1, 1, BackgroundColor)
118     Вызывает Canvas->Canvas->DrawShadowedString(X, Y, TEXT("Ready"), Font, Color)
121     Обновляет Y операцией += с FontHeight + 4
123   Иначе
125     Вызывает Canvas->Canvas->DrawTile(X - 2, Y - 2, ColumnWidth + 2, FontHeight + 2, 0, 0, 1, 1, BackgroundColor)
126     Вызывает Canvas->Canvas->DrawShadowedString(X, Y, TEXT("Unready"), Font, Color)
127     Обновляет Y операцией += с FontHeight + 4
129     Перебор — for (const FString& Description : Descriptions)
131       Вызывает Canvas->Canvas->DrawTile(X - 2, Y - 2, ColumnWidth + 2, FontHeight + 2, 0, 0, 1, 1, BackgroundColor)
132       Вызывает Canvas->Canvas->DrawShadowedString(X, Y, *Description, Font, Color)
133       Обновляет Y операцией += с FontHeight + 4
```

<a id="sym-328140"></a>

## USpatialReadiness::Initialize

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSubsystem.cpp, строка 140 · function

```
void USpatialReadiness::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 140–147

```
142 Вызывает Super::Initialize(Collection)
144 Ветка препроцессора — #if WITH_EDITOR
145   Записывает в OnDebugDrawDelegateHandle значение UDebugDrawService::Register(*SpatialReadinessShowFlagName, FDebugDrawDelegate::CreateUObject(this, &USpatialReadiness::OnDebugDraw))
```

<a id="sym-328141"></a>

## USpatialReadiness::Deinitialize

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSubsystem.cpp, строка 149 · function

```
void USpatialReadiness::Deinitialize()
```

AST · строки 149–156

```
151 Ветка препроцессора — #if WITH_EDITOR
152   Вызывает UDebugDrawService::Unregister(OnDebugDrawDelegateHandle)
154 Вызывает DestroySimCallback()
155 Вызывает Super::Deinitialize()
```

<a id="sym-328142"></a>

## USpatialReadiness::AddReadinessVolume

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSubsystem.cpp, строка 158 · function

```
FSpatialReadinessVolume USpatialReadiness::AddReadinessVolume(const FBox & Bounds,const FString & Description)
```

Возвращает результат SpatialReadiness.CreateVolume с аргументами Bounds, Description. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–164

```
163 Возвращает SpatialReadiness.CreateVolume(Bounds, Description)
```

<a id="sym-328143"></a>

## USpatialReadiness::QueryReadiness

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSubsystem.cpp, строка 166 · function

```
bool USpatialReadiness::QueryReadiness(const FBox & Bounds,TArray<FString> & OutDescriptions,const bool bAllDescriptions) const
```

AST · строки 166–192

```
169 Если (ensureMsgf(SimCallback, TEXT("Tried to query for readiness when no sim callback exists")))
172   Объявляет — TArray<int32> VolumeIndices;
173   Объявляет — const bool bReady = SimCallback->QueryReadiness_GT(Bounds, VolumeIndices, bAllDescriptions);
177   Ветка препроцессора — #if WITH_SPATIAL_READINESS_DESCRIPTIONS
178     Если (bReady == false)
180       Вызывает OutDescriptions.Reset(VolumeIndices.Num())
181       Перебор — for (int32 VolumeIndex : VolumeIndices)
183         Вызывает OutDescriptions.Add(SimCallback->GetVolumeData_GT(VolumeIndex)->Description)
187   Возвращает bReady
191 Возвращает false
```

<a id="sym-328144"></a>

## USpatialReadiness::GetNumUnreadyVolumes

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSubsystem.cpp, строка 194 · function

```
uint32 USpatialReadiness::GetNumUnreadyVolumes() const
```

AST · строки 194–201

```
196 Если (ensureMsgf(SimCallback, TEXT("Tried to query number of unready volumes when no sim callback exists")))
198   Возвращает SimCallback->GetNumUnreadyVolumes_GT()
200 Возвращает 0
```

<a id="sym-328145"></a>

## USpatialReadiness::OnUnreadyVolumeChangedDelegate_Remove

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSubsystem.cpp, строка 203 · function

```
void USpatialReadiness::OnUnreadyVolumeChangedDelegate_Remove(const FDelegateHandle & Handle)
```

Передаёт управление OnUnreadyVolumeChanged_Delegate.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 203–206

```
205 Вызывает OnUnreadyVolumeChanged_Delegate.Remove(Handle)
```

<a id="sym-328146"></a>

## USpatialReadiness::AddUnreadyVolume

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSubsystem.cpp, строка 208 · function

```
int32 USpatialReadiness::AddUnreadyVolume(const FBox & Bounds,const FString & Description)
```

AST · строки 208–223

```
211 Если (OnUnreadyVolumeChanged_Delegate.IsBound())
213   Вызывает OnUnreadyVolumeChanged_Delegate.Broadcast(Bounds, Description, EUnreadyVolumeAction::Added)
217 Если (ensureMsgf(SimCallback, TEXT("Tried to add unready volume when no sim callback exists")))
219   Возвращает SimCallback->AddUnreadyVolume_GT(Bounds, Description)
222 Возвращает INDEX_NONE
```

<a id="sym-328147"></a>

## USpatialReadiness::RemoveUnreadyVolume

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSubsystem.cpp, строка 225 · function

```
void USpatialReadiness::RemoveUnreadyVolume(int32 UnreadyVolumeIndex)
```

AST · строки 225–257

```
228 Если (CVarSpatialReadiness_Debug_NeverReady.GetValueOnAnyThread())
230   Завершает вызов без значения
234 Если (OnUnreadyVolumeChanged_Delegate.IsBound())
236   Если (SimCallback)
238     Если (const FUnreadyVolumeData_GT* Data = SimCallback->GetVolumeData_GT(UnreadyVolumeIndex))
240       Ветка препроцессора — #if WITH_SPATIAL_READINESS_DESCRIPTIONS
241         Объявляет — const FString Description = Data->Description;
242         Ветка препроцессора — #else
243           Объявляет — static const FString Description = FString("None");
245       Вызывает OnUnreadyVolumeChanged_Delegate.Broadcast(Data->Bounds, Description, EUnreadyVolumeAction::Removed)
253 Если (SimCallback)
255   Вызывает SimCallback->RemoveUnreadyVolume_GT(UnreadyVolumeIndex)
```

<a id="sym-328148"></a>

## USpatialReadiness::CreateSimCallback

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSubsystem.cpp, строка 259 · function

```
bool USpatialReadiness::CreateSimCallback()
```

AST · строки 259–298

```
262 Если (SimCallback)
264   Вызывает DestroySimCallback()
270 Если (!ensureMsgf(SimCallback == nullptr, TEXT("Tried and failed to destroy existing sim callback so that a new one could be created.")))
272   Возвращает false
276 Объявляет — FPhysScene_Chaos* Scene = GetScene();
277 Если (!ensureMsgf(Scene, TEXT("Trying to create sim callback when there's no physics scene")))
279   Возвращает false
283 Объявляет — Chaos::FPhysicsSolver* Solver = GetSolver();
284 Если (!ensureMsgf(Solver, TEXT("Trying to create sim callback when there's no physics solver")))
286   Возвращает false
290 Записывает в SimCallback значение Solver->CreateAndRegisterSimCallbackObject_External<FSpatialReadinessSimCallback>(*Scene)
291 Если (!ensureMsgf(SimCallback, TEXT("Sim callback creation failed")))
293   Возвращает false
297 Возвращает true
```

<a id="sym-328149"></a>

## USpatialReadiness::DestroySimCallback

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSubsystem.cpp, строка 300 · function

```
bool USpatialReadiness::DestroySimCallback()
```

AST · строки 300–313

```
302 Если (SimCallback)
304   Если (Chaos::FPhysicsSolver* Solver = GetSolver())
306     Вызывает Solver->UnregisterAndFreeSimCallbackObject_External(SimCallback)
307     Записывает в SimCallback значение nullptr
308     Возвращает true
312 Возвращает false
```

<a id="sym-328150"></a>

## USpatialReadiness::GetScene

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSubsystem.cpp, строка 315 · function

```
FPhysScene_Chaos * USpatialReadiness::GetScene()
```

AST · строки 315–325

```
317 Если (UWorld* World = GetWorld())
319   Если (FPhysScene* Scene = World->GetPhysicsScene())
321     Возвращает static_cast<FPhysScene_Chaos*>(Scene)
324 Возвращает nullptr
```

<a id="sym-328151"></a>

## USpatialReadiness::GetSolver

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessSubsystem.cpp, строка 327 · function

```
Chaos::FPhysicsSolver * USpatialReadiness::GetSolver()
```

AST · строки 327–338

```
329 Если (FPhysScene* Scene = GetScene())
331   Если (Chaos::FPhysicsSolver* Solver = Scene->GetSolver())
333     Возвращает Solver
337 Возвращает nullptr
```

<a id="sym-328152"></a>

## FSpatialReadinessVolume::FSpatialReadinessVolume

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessVolume.cpp, строка 6 · function

```
FSpatialReadinessVolume::FSpatialReadinessVolume(TWeakPtr<FSpatialReadinessAPIDelegates> InDelegates,const FBox & InBounds,const FString & InDescription)
```

AST · строки 6–16

```
10 Инициализирует — : Delegates(InDelegates) , Index(INDEX_NONE) , Bounds(InBounds) #if WITH_SPATIAL_READINESS_DESCRIPTIONS , Description(InDescription)
16 Пустое тело функции.
```

<a id="sym-328153"></a>

## FSpatialReadinessVolume::FSpatialReadinessVolume

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessVolume.cpp, строка 18 · function

```
FSpatialReadinessVolume::FSpatialReadinessVolume(FSpatialReadinessVolume && Other)
```

AST · строки 18–32

```
19 Инициализирует — : Delegates(Other.Delegates) , Index(Other.Index) , Bounds(Other.Bounds) #if WITH_SPATIAL_READINESS_DESCRIPTIONS , Description(Other.Description)
26 Вызывает Other.Delegates.Reset()
27 Записывает в Other.Index значение INDEX_NONE
28 Записывает в Other.Bounds значение FBox()
29 Ветка препроцессора — #if WITH_SPATIAL_READINESS_DESCRIPTIONS
30   Записывает в Other.Description значение TEXT("")
```

<a id="sym-328154"></a>

## FSpatialReadinessVolume::operator =

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessVolume.cpp, строка 34 · function

```
FSpatialReadinessVolume & FSpatialReadinessVolume::operator =(FSpatialReadinessVolume && Other)
```

Границы Ctags · строки 34–47

```
36 Записывает в Delegates значение Other.Delegates
37 Записывает в Index значение Other.Index
38 Записывает в Bounds значение Other.Bounds
39 Вызывает Other.Delegates.Reset()
40 Записывает в Other.Index значение INDEX_NONE
41 Записывает в Other.Bounds значение FBox()
42 Ветка препроцессора — #if WITH_SPATIAL_READINESS_DESCRIPTIONS
43   Записывает в Description значение Other.Description
44   Записывает в Other.Description значение TEXT("")
46 Возвращает *this
```

<a id="sym-328155"></a>

## FSpatialReadinessVolume::~FSpatialReadinessVolume

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessVolume.cpp, строка 49 · function

```
FSpatialReadinessVolume::~FSpatialReadinessVolume()
```

AST · строки 49–68

```
64 Если (IsValid())
66   Вызывает MarkReady()
```

<a id="sym-328156"></a>

## FSpatialReadinessVolume::IsValid

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessVolume.cpp, строка 70 · function

```
bool FSpatialReadinessVolume::IsValid() const
```

Возвращает результат Delegates.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает Delegates.IsValid()
```

<a id="sym-328157"></a>

## FSpatialReadinessVolume::EnsureIsValid

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessVolume.cpp, строка 75 · function

```
bool FSpatialReadinessVolume::EnsureIsValid() const
```

AST · строки 75–78

```
77 Возвращает ensureMsgf(IsValid(), TEXT("Readiness volume handle with invalid delegates pointer is being accessed"))
```

<a id="sym-328158"></a>

## FSpatialReadinessVolume::IsReady

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessVolume.cpp, строка 80 · function

```
bool FSpatialReadinessVolume::IsReady() const
```

AST · строки 80–87

```
82 Вызывает EnsureIsValid()
86 Возвращает Index == INDEX_NONE
```

<a id="sym-328159"></a>

## FSpatialReadinessVolume::MarkReady

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessVolume.cpp, строка 89 · function

```
void FSpatialReadinessVolume::MarkReady()
```

AST · строки 89–110

```
91 Если (!IsValid())
93   Завершает вызов без значения
96 Если (IsReady())
98   Завершает вызов без значения
101 Объявляет — TSharedPtr<FSpatialReadinessAPIDelegates> SharedDelegates = Delegates.Pin();
102 Если (ensureMsgf(SharedDelegates, TEXT("Tried to mark ready a readiness volume handle with an invalid delegates container")))
105   Вызывает SharedDelegates->RemoveUnreadyVolumeDelegate.ExecuteIfBound(Index)
109 Записывает в Index значение INDEX_NONE
```

<a id="sym-328160"></a>

## FSpatialReadinessVolume::MarkUnready

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessVolume.cpp, строка 112 · function

```
void FSpatialReadinessVolume::MarkUnready()
```

Передаёт управление MarkUnready_Internal с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает MarkUnready_Internal(false)
```

<a id="sym-328161"></a>

## FSpatialReadinessVolume::MarkUnready_Internal

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessVolume.cpp, строка 117 · function

```
void FSpatialReadinessVolume::MarkUnready_Internal(const bool bRecreateState)
```

AST · строки 117–150

```
122 Если (bRecreateState)
124   Вызывает MarkReady()
127 Если (!IsReady())
129   Завершает вызов без значения
132 Объявляет — TSharedPtr<FSpatialReadinessAPIDelegates> SharedDelegates = Delegates.Pin();
133 Если (ensureMsgf(SharedDelegates, TEXT("Tried to mark unready a readiness volume handle with an invalid delegates container")))
137   Если (Index != INDEX_NONE)
141     Вызывает SharedDelegates->RemoveUnreadyVolumeDelegate.ExecuteIfBound(Index)
145   Если (SharedDelegates->AddUnreadyVolumeDelegate.IsBound())
147     Записывает в Index значение SharedDelegates->AddUnreadyVolumeDelegate.Execute(Bounds, GetDescription())
```

<a id="sym-328162"></a>

## FSpatialReadinessVolume::MarkUnready

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessVolume.cpp, строка 152 · function

```
void FSpatialReadinessVolume::MarkUnready(const FBox & NewBounds)
```

AST · строки 152–161

```
154 Объявляет — const bool bRecreate = (Bounds != NewBounds);
157 Записывает в Bounds значение NewBounds
160 Вызывает MarkUnready_Internal(bRecreate)
```

<a id="sym-328163"></a>

## FSpatialReadinessVolume::MarkUnready

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessVolume.cpp, строка 163 · function

```
void FSpatialReadinessVolume::MarkUnready(const FString & NewDescription)
```

AST с фрагментами · строки 163–174

```
165 Фрагмент с неоднозначным синтаксисом — const bool bRecreate =
166 Ветка препроцессора — #if WITH_SPATIAL_READINESS_DESCRIPTIONS
167   Операция — !Description.Equals(NewDescription)
168   Записывает в Description значение NewDescription
169   Ветка препроцессора — #else
170     Операция — false
173 Вызывает MarkUnready_Internal(bRecreate)
```

<a id="sym-328164"></a>

## FSpatialReadinessVolume::MarkUnready

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessVolume.cpp, строка 176 · function

```
void FSpatialReadinessVolume::MarkUnready(const FBox & NewBounds,const FString & NewDescription)
```

AST · строки 176–193

```
178 Если (Bounds != NewBounds)
180   Записывает в Bounds значение NewBounds
181   Вызывает MarkReady()
184 Ветка препроцессора — #if WITH_SPATIAL_READINESS_DESCRIPTIONS
185   Если (!Description.Equals(NewDescription))
187     Записывает в Description значение NewDescription
188     Вызывает MarkReady()
192 Вызывает MarkUnready()
```

<a id="sym-328165"></a>

## FSpatialReadinessVolume::SetDescription

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessVolume.cpp, строка 195 · function

```
void FSpatialReadinessVolume::SetDescription(const FString & NewDescription)
```

AST · строки 195–207

```
197 Ветка препроцессора — #if WITH_SPATIAL_READINESS_DESCRIPTIONS
198   Если ((!IsValid()) || IsReady())
200     Записывает в Description значение NewDescription
202   Иначе
204     Вызывает MarkUnready(NewDescription)
```

<a id="sym-328166"></a>

## FSpatialReadinessVolume::SetBounds

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessVolume.cpp, строка 209 · function

```
void FSpatialReadinessVolume::SetBounds(const FBox & NewBounds)
```

AST · строки 209–219

```
211 Если ((!IsValid()) || IsReady())
213   Записывает в Bounds значение NewBounds
215 Иначе
217   Вызывает MarkUnready(NewBounds)
```

<a id="sym-328167"></a>

## FSpatialReadinessVolume::GetDescription

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessVolume.cpp, строка 221 · function

```
const FString & FSpatialReadinessVolume::GetDescription() const
```

Границы Ctags · строки 221–229

```
223 Ветка препроцессора — #if WITH_SPATIAL_READINESS_DESCRIPTIONS
224   Возвращает Description
225   Ветка препроцессора — #else
226     Объявляет — static const FString EmptyString;
227     Возвращает EmptyString
```

<a id="sym-328168"></a>

## FSpatialReadinessVolume::GetDebugString

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessVolume.cpp, строка 232 · function

```
const FString FSpatialReadinessVolume::GetDebugString() const
```

AST · строки 232–235

```
234 Возвращает FString::Printf(TEXT("Spatial Readiness Volume [Description: %s][Bounds: %s : %s][Index: %d]"), *GetDescription(), *Bounds.Min.ToString(), *Bounds.Max.ToString(), Index)
```

<a id="sym-328169"></a>

## USpatialReadinessVolumeComponent::BeginPlay

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessVolumeComponent.cpp, строка 10 · function

```
void USpatialReadinessVolumeComponent::BeginPlay()
```

AST · строки 10–23

```
12 Вызывает Super::BeginPlay()
14 Если (UWorld* World = GetWorld())
16   Если (USpatialReadiness* SpatialReadiness = World->GetSubsystem<USpatialReadiness>())
18     Записывает в ReadinessVolume значение SpatialReadiness->AddReadinessVolume(Bounds, Description)
20     Вызывает SetReadiness(bStartReady)
```

<a id="sym-328170"></a>

## USpatialReadinessVolumeComponent::EndPlay

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessVolumeComponent.cpp, строка 25 · function

```
void USpatialReadinessVolumeComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 25–33

```
27 Вызывает Super::EndPlay(EndPlayReason)
29 Если (ReadinessVolume.IsSet())
31   Вызывает ReadinessVolume->MarkReady()
```

<a id="sym-328171"></a>

## USpatialReadinessVolumeComponent::IsReady

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessVolumeComponent.cpp, строка 35 · function

```
bool USpatialReadinessVolumeComponent::IsReady() const
```

AST · строки 35–43

```
37 Если (ReadinessVolume.IsSet())
39   Возвращает ReadinessVolume->IsReady()
42 Возвращает false
```

<a id="sym-328172"></a>

## USpatialReadinessVolumeComponent::MarkReady

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessVolumeComponent.cpp, строка 45 · function

```
void USpatialReadinessVolumeComponent::MarkReady()
```

AST · строки 45–51

```
47 Если (ReadinessVolume.IsSet())
49   Вызывает ReadinessVolume->MarkReady()
```

<a id="sym-328173"></a>

## USpatialReadinessVolumeComponent::MarkUnready

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessVolumeComponent.cpp, строка 53 · function

```
void USpatialReadinessVolumeComponent::MarkUnready()
```

AST · строки 53–59

```
55 Если (ReadinessVolume.IsSet())
57   Вызывает ReadinessVolume->MarkUnready()
```

<a id="sym-328174"></a>

## USpatialReadinessVolumeComponent::SetReadiness

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessVolumeComponent.cpp, строка 61 · function

```
void USpatialReadinessVolumeComponent::SetReadiness(bool bIsReady)
```

AST · строки 61–71

```
63 Если (bIsReady)
65   Вызывает MarkReady()
67 Иначе
69   Вызывает MarkUnready()
```

<a id="sym-328175"></a>

## USpatialReadinessVolumeComponent::SetDescription

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessVolumeComponent.cpp, строка 73 · function

```
void USpatialReadinessVolumeComponent::SetDescription(const FString & InDescription)
```

AST · строки 73–79

```
75 Если (ReadinessVolume.IsSet())
77   Вызывает ReadinessVolume->SetDescription(InDescription)
```

<a id="sym-328176"></a>

## USpatialReadinessVolumeComponent::SetBounds

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Private/SpatialReadiness/SpatialReadinessVolumeComponent.cpp, строка 81 · function

```
void USpatialReadinessVolumeComponent::SetBounds(const FBox & InBounds)
```

AST · строки 81–87

```
83 Если (ReadinessVolume.IsSet())
85   Вызывает ReadinessVolume->SetBounds(InBounds)
```

<a id="sym-328177"></a>

## FSpatialReadinessAPI::FSpatialReadinessAPI

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessAPI.h, строка 17 · prototype

```
FSpatialReadinessAPI::FSpatialReadinessAPI(FAddUnreadyVolume_Function AddUnreadyVolume,FRemoveUnreadyVolume_Function RemoveUnreadyVolume)
```

[Разбор связанной реализации](symbols-0329.md#sym-328078)

Комментарий исходника

```
This constructor binds TFunctions to the internal add and remove delegates
```

<a id="sym-328178"></a>

## FSpatialReadinessAPI::FSpatialReadinessAPI

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessAPI.h, строка 26 · prototype

```
FSpatialReadinessAPI::FSpatialReadinessAPI(ObjectT * Object,TAddUnreadyVolume_Member<ObjectT> AddUnreadyVolume,TRemoveUnreadyVolume_Member<ObjectT> RemoveUnreadyVolume)
```

[Разбор связанной реализации](symbols-0329.md#sym-328183)

Комментарий исходника

```
This constructor binds member functions to the internal add and remove delegates.

Please be sure that this API object will not outlive the object to whose members
its delegates are bound after this construction!
```

<a id="sym-328179"></a>

## FSpatialReadinessAPI::~FSpatialReadinessAPI

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessAPI.h, строка 30 · prototype

```
FSpatialReadinessAPI::~FSpatialReadinessAPI()
```

[Разбор связанной реализации](symbols-0329.md#sym-328079)

<a id="sym-328180"></a>

## FSpatialReadinessAPI::CreateVolume

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessAPI.h, строка 32 · prototype

```
FSpatialReadinessVolume FSpatialReadinessAPI::CreateVolume(const FBox & Bounds,const FString & Description)
```

[Разбор связанной реализации](symbols-0329.md#sym-328080)

<a id="sym-328181"></a>

## __anon71494d730102

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessAPI.h, строка 45 · function

```
int32 __anon71494d730102(const FBox& Bounds, const FString& Desc)
```

Лямбда AST с фрагментами · строки 45–45

```
44 Захват лямбды — [Object, AddUnreadyVolume]
45 Возвращает (Object->*AddUnreadyVolume)(Bounds, Desc)
```

<a id="sym-328182"></a>

## __anon71494d730202

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessAPI.h, строка 47 · function

```
void __anon71494d730202(int32 Index)
```

Лямбда AST с фрагментами · строки 47–47

```
46 Захват лямбды — [Object, RemoveUnreadyVolume]
47 Вызывает (Object->*RemoveUnreadyVolume)(Index)
```

<a id="sym-328183"></a>

## FSpatialReadinessAPI::FSpatialReadinessAPI

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessAPI.h, строка 40 · function

```
FSpatialReadinessAPI::FSpatialReadinessAPI(ObjectT * Object,TAddUnreadyVolume_Member<ObjectT> AddUnreadyVolume,TRemoveUnreadyVolume_Member<ObjectT> RemoveUnreadyVolume)
```

AST · строки 40–48

```
43 Инициализирует — : FSpatialReadinessAPI( [Object, AddUnreadyVolume] (const FBox& Bounds, const FString& Desc) -> int32 { return (Object->*AddUnreadyVolume)(Bounds, Desc); }, [Object, RemoveUnreadyVolume] (int32 Index) -> void { (Object->*RemoveUnreadyVolume)(Index); })
48 Пустое тело функции.
```

<a id="sym-328184"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessLog.h, строка 5 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSpatialReadiness,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-328185"></a>

## FSpatialReadinessModule::StartupModule

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessModule.h, строка 11 · prototype

```
void FSpatialReadinessModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-328186"></a>

## FSpatialReadinessModule::ShutdownModule

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessModule.h, строка 12 · prototype

```
void FSpatialReadinessModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0329.md#sym-328092)

<a id="sym-328187"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSignatures.h, строка 10 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnUnreadyVolumeChanged_Delegate,const FBox &,const FString &,EUnreadyVolumeAction)
```

Явное объявление · строки 10–10

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUnreadyVolumeChanged_Delegate,const FBox &,const FString &,EUnreadyVolumeAction). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-328188"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSignatures.h, строка 13 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(int32,FAddUnreadyVolume_Delegate,const FBox &,const FString &)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (int32,FAddUnreadyVolume_Delegate,const FBox &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-328189"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSignatures.h, строка 14 · prototype

```
DECLARE_DELEGATE_OneParam(FRemoveUnreadyVolume_Delegate,int32)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FRemoveUnreadyVolume_Delegate,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-328190"></a>

## FUnreadyVolumeData_GT::FUnreadyVolumeData_GT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 30 · function

```
FUnreadyVolumeData_GT::FUnreadyVolumeData_GT(Chaos::FSingleParticlePhysicsProxy * InProxy,const FBox & InBounds,const FString & InDescription)
```

AST · строки 30–36

```
31 Инициализирует — : Proxy(InProxy) , Bounds(InBounds) #if WITH_SPATIAL_READINESS_DESCRIPTIONS , Description(InDescription)
36 Пустое тело функции.
```

<a id="sym-328191"></a>

## FSpatialReadinessSimCallbackInput::Reset

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 49 · function

```
void FSpatialReadinessSimCallbackInput::Reset()
```

AST · строки 49–53

```
51 Вызывает UnreadyVolumesToAdd.Reset()
52 Вызывает UnreadyVolumesToRemove.Reset()
```

<a id="sym-328192"></a>

## FSpatialReadinessSimCallback::FSpatialReadinessSimCallback

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 71 · prototype

```
FSpatialReadinessSimCallback::FSpatialReadinessSimCallback(FPhysScene_Chaos & InPhysicsScene)
```

[Разбор связанной реализации](symbols-0329.md#sym-328098)

<a id="sym-328193"></a>

## FSpatialReadinessSimCallback::AddUnreadyVolume_GT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 74 · prototype

```
int32 FSpatialReadinessSimCallback::AddUnreadyVolume_GT(const FBox & Bounds,const FString & Description)
```

[Разбор связанной реализации](symbols-0329.md#sym-328100)

Комментарий исходника

```
Game thread functions for adding and removing unready volumes
```

<a id="sym-328194"></a>

## FSpatialReadinessSimCallback::RemoveUnreadyVolume_GT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 75 · prototype

```
void FSpatialReadinessSimCallback::RemoveUnreadyVolume_GT(int32 UnreadyVolumeIndex)
```

[Разбор связанной реализации](symbols-0329.md#sym-328101)

<a id="sym-328195"></a>

## FSpatialReadinessSimCallback::QueryReadiness_GT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 84 · prototype

```
bool FSpatialReadinessSimCallback::QueryReadiness_GT(const FBox & Bounds,TArray<int32> & OutVolumeIndices,bool bAllUnreadyVolumes=false) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328102)

Комментарий исходника

```
Game thread function for querying for unready volumes

If bAllUnreadyVolumes is true, then a multi-query will be used and
OutVolumeIndices will be populated with every index that encroaches.

For performance, we only return the index of the first unread volume
that we find.
```

<a id="sym-328196"></a>

## FSpatialReadinessSimCallback::GetVolumeData_GT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 87 · prototype

```
const FUnreadyVolumeData_GT * FSpatialReadinessSimCallback::GetVolumeData_GT(int32 VolumeIndex) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328105)

Комментарий исходника

```
Given a volume index, get it's description
```

<a id="sym-328197"></a>

## FSpatialReadinessSimCallback::ForEachVolumeData_GT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 90 · prototype

```
void FSpatialReadinessSimCallback::ForEachVolumeData_GT(const TFunction<void (const FUnreadyVolumeData_GT &)> & Func)
```

[Разбор связанной реализации](symbols-0329.md#sym-328106)

Комментарий исходника

```
Iterate over each unready volume and get
```

<a id="sym-328198"></a>

## FSpatialReadinessSimCallback::GetNumUnreadyVolumes_GT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 93 · prototype

```
int32 FSpatialReadinessSimCallback::GetNumUnreadyVolumes_GT() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328107)

Комментарий исходника

```
Get the number of unready volumes
```

<a id="sym-328199"></a>

## FSpatialReadinessSimCallback::ForEachUnreadyRigidParticle_PT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 96 · prototype

```
void FSpatialReadinessSimCallback::ForEachUnreadyRigidParticle_PT(const TFunction<bool (Chaos::FPBDRigidParticleHandle *)> & Lambda) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328130)

Комментарий исходника

```
Perform an operation on each of the currently frozen particles - only valid on the physics thread
```

<a id="sym-328200"></a>

## FSpatialReadinessSimCallback::ForEachUnreadyRigidParticle_PT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 99 · prototype

```
void FSpatialReadinessSimCallback::ForEachUnreadyRigidParticle_PT(const TFunction<bool (Chaos::FPBDRigidParticleHandle *,int32)> & Lambda) const
```

Комментарий исходника

```
A variant which also sees how many frames each particle will remain frozen
```

<a id="sym-328201"></a>

## FSpatialReadinessSimCallback::GetNumUnreadyRigidParticles_PT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 102 · prototype

```
int32 FSpatialReadinessSimCallback::GetNumUnreadyRigidParticles_PT() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328133)

Комментарий исходника

```
Get the total number of currently frozen particles - only valid on the physics thread
```

<a id="sym-328202"></a>

## FSpatialReadinessSimCallback::OnPreSimulate_Internal

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 106 · prototype

```
void FSpatialReadinessSimCallback::OnPreSimulate_Internal()
```

[Разбор связанной реализации](symbols-0329.md#sym-328116)

<a id="sym-328203"></a>

## FSpatialReadinessSimCallback::OnParticlesRegistered_Internal

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 107 · prototype

```
void FSpatialReadinessSimCallback::OnParticlesRegistered_Internal(TArray<Chaos::FSingleParticlePhysicsProxy * > & RegisteredProxies)
```

Реализация для этой записи пока не установлена.

<a id="sym-328204"></a>

## FSpatialReadinessSimCallback::OnMidPhaseModification_Internal

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 108 · prototype

```
void FSpatialReadinessSimCallback::OnMidPhaseModification_Internal(Chaos::FMidPhaseModifierAccessor & Accessor)
```

Реализация для этой записи пока не установлена.

<a id="sym-328205"></a>

## FSpatialReadinessSimCallback::OnPreIntegrate_Internal

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 109 · prototype

```
void FSpatialReadinessSimCallback::OnPreIntegrate_Internal()
```

[Разбор связанной реализации](symbols-0329.md#sym-328125)

<a id="sym-328206"></a>

## FSpatialReadinessSimCallback::OnPostIntegrate_Internal

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 110 · prototype

```
void FSpatialReadinessSimCallback::OnPostIntegrate_Internal()
```

[Разбор связанной реализации](symbols-0329.md#sym-328126)

<a id="sym-328207"></a>

## FSpatialReadinessSimCallback::OnPreSolve_Internal

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 111 · prototype

```
void FSpatialReadinessSimCallback::OnPreSolve_Internal()
```

[Разбор связанной реализации](symbols-0329.md#sym-328127)

<a id="sym-328208"></a>

## FSpatialReadinessSimCallback::OnPostSolve_Internal

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 112 · prototype

```
void FSpatialReadinessSimCallback::OnPostSolve_Internal()
```

[Разбор связанной реализации](symbols-0329.md#sym-328128)

<a id="sym-328209"></a>

## FSpatialReadinessSimCallback::OnMidPhaseModification_PrioritizeUnreadyVolumes

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 117 · prototype

```
void FSpatialReadinessSimCallback::OnMidPhaseModification_PrioritizeUnreadyVolumes(Chaos::FMidPhaseModifierAccessor & Accessor)
```

Комментарий исходника

```
Variants of the midphase modification function, with different
performance characteristics
```

<a id="sym-328210"></a>

## FSpatialReadinessSimCallback::OnMidPhaseModification_PrioritizeMidPhases

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 118 · prototype

```
void FSpatialReadinessSimCallback::OnMidPhaseModification_PrioritizeMidPhases(Chaos::FMidPhaseModifierAccessor & Accessor)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 655](symbols-0329.md#sym-328118)

<a id="sym-328211"></a>

## FSpatialReadinessSimCallback::OnMidPhaseModification_Grid

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 119 · prototype

```
void FSpatialReadinessSimCallback::OnMidPhaseModification_Grid(Chaos::FMidPhaseModifierAccessor & Accessor)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 659](symbols-0329.md#sym-328118)

<a id="sym-328212"></a>

## FSpatialReadinessSimCallback::GetEvolution

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 122 · prototype

```
Chaos::FPBDRigidsEvolution * FSpatialReadinessSimCallback::GetEvolution()
```

[Разбор связанной реализации](symbols-0329.md#sym-328099)

Комментарий исходника

```
Helpers
```

<a id="sym-328213"></a>

## FSpatialReadinessSimCallback::GetFreezeFrames

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 123 · prototype

```
int32 FSpatialReadinessSimCallback::GetFreezeFrames()
```

[Разбор связанной реализации](symbols-0329.md#sym-328119)

<a id="sym-328214"></a>

## FSpatialReadinessSimCallback::GetMidPhaseStrategy

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 124 · prototype

```
ESpatialReadinessSimCallback_MidPhaseStrategy FSpatialReadinessSimCallback::GetMidPhaseStrategy(const Chaos::FMidPhaseModifierAccessor & Accessor) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328120)

<a id="sym-328215"></a>

## FSpatialReadinessSimCallback::FreezeParticles_PT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 128 · prototype

```
void FSpatialReadinessSimCallback::FreezeParticles_PT()
```

[Разбор связанной реализации](symbols-0329.md#sym-328112)

Комментарий исходника

```
Functions for freezing and unfreezing all particles in the
UnreadyRigidParticles_PT set.
```

<a id="sym-328216"></a>

## FSpatialReadinessSimCallback::UnFreezeParticles_PT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 129 · prototype

```
void FSpatialReadinessSimCallback::UnFreezeParticles_PT()
```

[Разбор связанной реализации](symbols-0329.md#sym-328114)

<a id="sym-328217"></a>

## FSpatialReadinessSimCallback::DecrementUnreadyRigidParticles_PT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 133 · prototype

```
void FSpatialReadinessSimCallback::DecrementUnreadyRigidParticles_PT()
```

[Разбор связанной реализации](symbols-0329.md#sym-328115)

Комментарий исходника

```
Decrement counters for each unready particle, removing them from the unready
particles array when their counters reach zero.
```

<a id="sym-328218"></a>

## FSpatialReadinessSimCallback::QueryReadiness_PT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 137 · prototype

```
bool FSpatialReadinessSimCallback::QueryReadiness_PT(const Chaos::FAABB3 & Bounds,TArray<const Chaos::FSingleParticlePhysicsProxy * > & OutVolumeProxies)
```

Комментарий исходника

```
Physics thread function for querying for unready volumes
TODO: Make const
```

<a id="sym-328219"></a>

## FSpatialReadinessSimCallback::IsUnreadyVolume_PT

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 140 · prototype

```
bool FSpatialReadinessSimCallback::IsUnreadyVolume_PT(const Chaos::FGeometryParticleHandle & ParticleHandle) const
```

Комментарий исходника

```
True for particles which are in the unready volumes particles list
```

<a id="sym-328220"></a>

## FSpatialReadinessSimCallback::FHashMapTraits::GetIDHash

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 150 · function

```
uint32 FSpatialReadinessSimCallback::FHashMapTraits::GetIDHash(const int32 Idx)
```

Возвращает результат MurmurFinalize32 с аргументами Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает MurmurFinalize32(Idx)
```

<a id="sym-328221"></a>

## FSpatialReadinessSimCallback::FHashMapTraits::GetElementID

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSimCallback.h, строка 151 · prototype

```
uint32 FSpatialReadinessSimCallback::FHashMapTraits::GetElementID(const FUnreadyVolumeData_GT & Element)
```

[Разбор связанной реализации](symbols-0329.md#sym-328129)

<a id="sym-328222"></a>

## USpatialReadiness::USpatialReadiness

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSubsystem.h, строка 22 · prototype

```
USpatialReadiness::USpatialReadiness()
```

[Разбор связанной реализации](symbols-0329.md#sym-328134)

<a id="sym-328223"></a>

## USpatialReadiness::USpatialReadiness

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSubsystem.h, строка 23 · prototype

```
USpatialReadiness::USpatialReadiness(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0329.md#sym-328135)

<a id="sym-328224"></a>

## USpatialReadiness::AddReadinessVolume

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSubsystem.h, строка 26 · prototype

```
FSpatialReadinessVolume USpatialReadiness::AddReadinessVolume(const FBox & Bounds,const FString & Description)
```

[Разбор связанной реализации](symbols-0329.md#sym-328142)

Комментарий исходника

```
Add a volume which can be marked read/unready
```

<a id="sym-328225"></a>

## USpatialReadiness::QueryReadiness

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSubsystem.h, строка 33 · prototype

```
bool USpatialReadiness::QueryReadiness(const FBox & Bounds,TArray<FString> & OutDescriptions,bool bAllDescriptions=false) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328143)

Комментарий исходника

```
Check to see if a volume is ready - returns true if ready.

If bAllDescriptions = false, OutDescriptions will contain only the description of the
first unready volume that we hit. If true, it will contain descriptions from all
overlapping volumes.
```

<a id="sym-328226"></a>

## USpatialReadiness::GetNumUnreadyVolumes

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSubsystem.h, строка 36 · prototype

```
uint32 USpatialReadiness::GetNumUnreadyVolumes() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328144)

Комментарий исходника

```
Get the number of unready volumes
```

<a id="sym-328227"></a>

## USpatialReadiness::OnUnreadyVolumeChangedDelegate_AddUObject

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSubsystem.h, строка 40 · function

```
FDelegateHandle USpatialReadiness::OnUnreadyVolumeChangedDelegate_AddUObject(ReceiverT * Receiver,void (ReceiverT::* Method)(const FBox &,const FString &,EUnreadyVolumeAction))
```

Возвращает результат OnUnreadyVolumeChanged_Delegate.AddUObject с аргументами Receiver, Method. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–41

```
41 Возвращает OnUnreadyVolumeChanged_Delegate.AddUObject(Receiver, Method)
```

<a id="sym-328228"></a>

## USpatialReadiness::OnUnreadyVolumeChangedDelegate_Remove

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSubsystem.h, строка 44 · prototype

```
void USpatialReadiness::OnUnreadyVolumeChangedDelegate_Remove(const FDelegateHandle & Handle)
```

[Разбор связанной реализации](symbols-0329.md#sym-328145)

Комментарий исходника

```
Remove a function from the external-facing delegate for unready volume updates
```

<a id="sym-328229"></a>

## USpatialReadiness::GetSimCallback

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSubsystem.h, строка 47 · function

```
FSpatialReadinessSimCallback * USpatialReadiness::GetSimCallback()
```

AST · строки 47–47

```
47 Возвращает SimCallback
```

<a id="sym-328230"></a>

## USpatialReadiness::GetSimCallback

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSubsystem.h, строка 48 · function

```
const FSpatialReadinessSimCallback * USpatialReadiness::GetSimCallback() const
```

AST · строки 48–48

```
48 Возвращает SimCallback
```

<a id="sym-328231"></a>

## USpatialReadiness::OnDebugDraw

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSubsystem.h, строка 53 · prototype

```
void USpatialReadiness::OnDebugDraw(UCanvas * Canvas,APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0329.md#sym-328139)

<a id="sym-328232"></a>

## USpatialReadiness::StaticShouldCreateSubsystem

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSubsystem.h, строка 56 · prototype

```
bool USpatialReadiness::StaticShouldCreateSubsystem(UObject * Outer)
```

[Разбор связанной реализации](symbols-0329.md#sym-328136)

<a id="sym-328233"></a>

## USpatialReadiness::ShouldCreateSubsystem

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSubsystem.h, строка 60 · prototype

```
bool USpatialReadiness::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328137)

<a id="sym-328234"></a>

## USpatialReadiness::OnWorldBeginPlay

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSubsystem.h, строка 61 · prototype

```
void USpatialReadiness::OnWorldBeginPlay(UWorld & InWorld)
```

[Разбор связанной реализации](symbols-0329.md#sym-328138)

<a id="sym-328235"></a>

## USpatialReadiness::Initialize

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSubsystem.h, строка 62 · prototype

```
void USpatialReadiness::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0329.md#sym-328140)

<a id="sym-328236"></a>

## USpatialReadiness::Deinitialize

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSubsystem.h, строка 63 · prototype

```
void USpatialReadiness::Deinitialize()
```

[Разбор связанной реализации](symbols-0329.md#sym-328141)

<a id="sym-328237"></a>

## USpatialReadiness::AddUnreadyVolume

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSubsystem.h, строка 72 · prototype

```
int32 USpatialReadiness::AddUnreadyVolume(const FBox & Bounds,const FString & Description)
```

[Разбор связанной реализации](symbols-0329.md#sym-328146)

Комментарий исходника

```
The functions to bind to the spatial readiness API.
```

<a id="sym-328238"></a>

## USpatialReadiness::RemoveUnreadyVolume

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSubsystem.h, строка 73 · prototype

```
void USpatialReadiness::RemoveUnreadyVolume(int32 UnreadyVolumeIndex)
```

[Разбор связанной реализации](symbols-0329.md#sym-328147)

<a id="sym-328239"></a>

## USpatialReadiness::CreateSimCallback

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSubsystem.h, строка 76 · prototype

```
bool USpatialReadiness::CreateSimCallback()
```

[Разбор связанной реализации](symbols-0329.md#sym-328148)

Комментарий исходника

```
Create and destroy the physics sim callback
```

<a id="sym-328240"></a>

## USpatialReadiness::DestroySimCallback

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSubsystem.h, строка 77 · prototype

```
bool USpatialReadiness::DestroySimCallback()
```

[Разбор связанной реализации](symbols-0329.md#sym-328149)

<a id="sym-328241"></a>

## USpatialReadiness::GetScene

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSubsystem.h, строка 80 · prototype

```
FPhysScene_Chaos * USpatialReadiness::GetScene()
```

[Разбор связанной реализации](symbols-0329.md#sym-328150)

Комментарий исходника

```
Getters
```

<a id="sym-328242"></a>

## USpatialReadiness::GetSolver

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessSubsystem.h, строка 81 · prototype

```
Chaos::FPhysicsSolver * USpatialReadiness::GetSolver()
```

[Разбор связанной реализации](symbols-0329.md#sym-328151)

<a id="sym-328243"></a>

## FSpatialReadinessVolume::IsValid

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolume.h, строка 17 · prototype

```
bool FSpatialReadinessVolume::IsValid() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328156)

Комментарий исходника

```
Check to make sure that the readiness system which created this handle
did not go out of scope.
```

<a id="sym-328244"></a>

## FSpatialReadinessVolume::EnsureIsValid

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolume.h, строка 21 · prototype

```
bool FSpatialReadinessVolume::EnsureIsValid() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328157)

Комментарий исходника

```
Ensure that IsValid() returns true, printing a message and returning
false if not.
```

<a id="sym-328245"></a>

## FSpatialReadinessVolume::IsReady

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolume.h, строка 24 · prototype

```
bool FSpatialReadinessVolume::IsReady() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328158)

Комментарий исходника

```
Check to see if this handle points to a volume which is currently "ready".
```

<a id="sym-328246"></a>

## FSpatialReadinessVolume::MarkReady

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolume.h, строка 27 · prototype

```
void FSpatialReadinessVolume::MarkReady()
```

[Разбор связанной реализации](symbols-0329.md#sym-328159)

Комментарий исходника

```
Mark this volume as "ready"
```

<a id="sym-328247"></a>

## FSpatialReadinessVolume::MarkUnready

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolume.h, строка 30 · prototype

```
void FSpatialReadinessVolume::MarkUnready()
```

[Разбор связанной реализации](symbols-0329.md#sym-328160)

Комментарий исходника

```
Mark this volume as "unready"
```

<a id="sym-328248"></a>

## FSpatialReadinessVolume::MarkUnready

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolume.h, строка 33 · prototype

```
void FSpatialReadinessVolume::MarkUnready(const FBox & NewBounds)
```

[Разбор связанной реализации](symbols-0329.md#sym-328162)

Комментарий исходника

```
Optional overrides to MakeUnready() for adjusting bounds and/or description
```

<a id="sym-328249"></a>

## FSpatialReadinessVolume::MarkUnready

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolume.h, строка 34 · prototype

```
void FSpatialReadinessVolume::MarkUnready(const FString & NewDescription)
```

[Разбор связанной реализации](symbols-0329.md#sym-328163)

<a id="sym-328250"></a>

## FSpatialReadinessVolume::MarkUnready

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolume.h, строка 35 · prototype

```
void FSpatialReadinessVolume::MarkUnready(const FBox & NewBounds,const FString & NewDescription)
```

[Разбор связанной реализации](symbols-0329.md#sym-328164)

<a id="sym-328251"></a>

## FSpatialReadinessVolume::SetDescription

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolume.h, строка 38 · prototype

```
void FSpatialReadinessVolume::SetDescription(const FString & NewDescription)
```

[Разбор связанной реализации](symbols-0329.md#sym-328165)

Комментарий исходника

```
Set properties, updating internals if necessary
```

<a id="sym-328252"></a>

## FSpatialReadinessVolume::SetBounds

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolume.h, строка 39 · prototype

```
void FSpatialReadinessVolume::SetBounds(const FBox & NewBounds)
```

[Разбор связанной реализации](symbols-0329.md#sym-328166)

<a id="sym-328253"></a>

## FSpatialReadinessVolume::GetDescription

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolume.h, строка 43 · prototype

```
const FString & FSpatialReadinessVolume::GetDescription() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328167)

Комментарий исходника

```
Get the description of this handle - will be empty string if
the WITH_SPATIAL_READINESS_DESCRIPTIONS macro is 0
```

<a id="sym-328254"></a>

## FSpatialReadinessVolume::GetDebugString

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolume.h, строка 47 · prototype

```
const FString FSpatialReadinessVolume::GetDebugString() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328168)

Комментарий исходника

```
Get a debug string for this volume
```

<a id="sym-328255"></a>

## FSpatialReadinessVolume::~FSpatialReadinessVolume

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolume.h, строка 51 · prototype

```
FSpatialReadinessVolume::~FSpatialReadinessVolume()
```

[Разбор связанной реализации](symbols-0329.md#sym-328155)

Комментарий исходника

```
When a handle is destroyed, it will make the corresponding volume as ready
```

<a id="sym-328256"></a>

## FSpatialReadinessVolume::FSpatialReadinessVolume

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolume.h, строка 54 · prototype

```
FSpatialReadinessVolume::FSpatialReadinessVolume(const FSpatialReadinessVolume &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-328257"></a>

## FSpatialReadinessVolume::operator =

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolume.h, строка 55 · prototype

```
FSpatialReadinessVolume & FSpatialReadinessVolume::operator =(const FSpatialReadinessVolume &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-328258"></a>

## FSpatialReadinessVolume::FSpatialReadinessVolume

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolume.h, строка 58 · prototype

```
FSpatialReadinessVolume::FSpatialReadinessVolume(FSpatialReadinessVolume && Other)
```

[Разбор связанной реализации](symbols-0329.md#sym-328153)

Комментарий исходника

```
Move constructor & assignment
```

<a id="sym-328259"></a>

## FSpatialReadinessVolume::operator =

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolume.h, строка 59 · prototype

```
FSpatialReadinessVolume & FSpatialReadinessVolume::operator =(FSpatialReadinessVolume && Other)
```

[Разбор связанной реализации](symbols-0329.md#sym-328154)

<a id="sym-328260"></a>

## FSpatialReadinessVolume::MarkUnready_Internal

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolume.h, строка 63 · prototype

```
void FSpatialReadinessVolume::MarkUnready_Internal(bool bRecreateState)
```

[Разбор связанной реализации](symbols-0329.md#sym-328161)

<a id="sym-328261"></a>

## FSpatialReadinessVolume::FSpatialReadinessVolume

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolume.h, строка 68 · prototype

```
FSpatialReadinessVolume::FSpatialReadinessVolume(TWeakPtr<FSpatialReadinessAPIDelegates> InDelegates,const FBox & InBounds,const FString & InDescription)
```

[Разбор связанной реализации](symbols-0329.md#sym-328152)

<a id="sym-328262"></a>

## USpatialReadinessVolumeComponent::BeginPlay

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolumeComponent.h, строка 16 · prototype

```
void USpatialReadinessVolumeComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0329.md#sym-328169)

<a id="sym-328263"></a>

## USpatialReadinessVolumeComponent::EndPlay

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolumeComponent.h, строка 17 · prototype

```
void USpatialReadinessVolumeComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0329.md#sym-328170)

<a id="sym-328264"></a>

## USpatialReadinessVolumeComponent::IsReady

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolumeComponent.h, строка 20 · prototype

```
bool USpatialReadinessVolumeComponent::IsReady() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328171)

<a id="sym-328265"></a>

## USpatialReadinessVolumeComponent::MarkReady

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolumeComponent.h, строка 23 · prototype

```
void USpatialReadinessVolumeComponent::MarkReady()
```

[Разбор связанной реализации](symbols-0329.md#sym-328172)

<a id="sym-328266"></a>

## USpatialReadinessVolumeComponent::MarkUnready

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolumeComponent.h, строка 26 · prototype

```
void USpatialReadinessVolumeComponent::MarkUnready()
```

[Разбор связанной реализации](symbols-0329.md#sym-328173)

<a id="sym-328267"></a>

## USpatialReadinessVolumeComponent::SetReadiness

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolumeComponent.h, строка 29 · prototype

```
void USpatialReadinessVolumeComponent::SetReadiness(bool bIsReady)
```

[Разбор связанной реализации](symbols-0329.md#sym-328174)

<a id="sym-328268"></a>

## USpatialReadinessVolumeComponent::SetDescription

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolumeComponent.h, строка 32 · prototype

```
void USpatialReadinessVolumeComponent::SetDescription(const FString & InDescription)
```

[Разбор связанной реализации](symbols-0329.md#sym-328175)

<a id="sym-328269"></a>

## USpatialReadinessVolumeComponent::SetBounds

Plugins/Experimental/SpatialReadiness/Source/SpatialReadiness/Public/SpatialReadinessVolumeComponent.h, строка 35 · prototype

```
void USpatialReadinessVolumeComponent::SetBounds(const FBox & InBounds)
```

[Разбор связанной реализации](symbols-0329.md#sym-328176)

<a id="sym-328270"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogStateGraph)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-328271"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 17 · prototype

```
IMPLEMENT_MODULE(FStateGraphModule,StateGraph)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-328272"></a>

## UE::FStateGraphNode::FStateGraphNode

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 23 · function

```
UE::FStateGraphNode::FStateGraphNode(FName InName)
```

AST · строки 23–28

```
23 Инициализирует — : Name(InName), LogName(Name.ToString())
27 Вызывает UE_LOGF(LogStateGraph, VeryVerbose, "[%ls] Created node", *LogName)
```

<a id="sym-328273"></a>

## UE::FStateGraphNode::~FStateGraphNode

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 30 · function

```
UE::FStateGraphNode::~FStateGraphNode()
```

Передаёт управление UE_LOGF с аргументами LogStateGraph, VeryVerbose, "[%ls] Destroyed node", *LogName. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает UE_LOGF(LogStateGraph, VeryVerbose, "[%ls] Destroyed node", *LogName)
```

<a id="sym-328274"></a>

## UE::FStateGraphNode::GetStatusName

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 35 · function

```
const TCHAR * UE::FStateGraphNode::GetStatusName(EStatus Status)
```

AST · строки 35–46

```
37 Выбор ветви — switch (Status)
39   Ветка EStatus::NotStarted
39     Возвращает TEXT("NotStarted")
40   Ветка EStatus::Blocked
40     Возвращает TEXT("Blocked")
41   Ветка EStatus::Started
41     Возвращает TEXT("Started")
42   Ветка EStatus::Completed
42     Возвращает TEXT("Completed")
43   Ветка EStatus::TimedOut
43     Возвращает TEXT("TimedOut")
44   Ветка default
44     Вызывает checkNoEntry()
44     Возвращает TEXT("Unknown")
```

<a id="sym-328275"></a>

## UE::FStateGraphNode::SetTimeout

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 48 · function

```
void UE::FStateGraphNode::SetTimeout(double InTimeout)
```

AST · строки 48–55

```
50 Если (FStateGraph::IsNoTimeouts())
52   Завершает вызов без значения
54 Записывает в Timeout значение InTimeout
```

<a id="sym-328276"></a>

## UE::FStateGraphNode::GetDuration

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 57 · function

```
double UE::FStateGraphNode::GetDuration() const
```

AST · строки 57–65

```
59 Если (StartTime.GetTicks() == 0.f)
61   Возвращает 0.f
64 Возвращает ((CompletedTime.GetTicks() == 0.f ? FDateTime::UtcNow() : CompletedTime) - StartTime).GetTotalSeconds()
```

<a id="sym-328277"></a>

## UE::FStateGraphNode::CheckDependencies

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 67 · function

```
bool UE::FStateGraphNode::CheckDependencies() const
```

AST · строки 67–86

```
69 Объявляет — FStateGraphPtr StateGraphPtr(StateGraphWeakPtr.Pin());
70 Если (!StateGraphPtr.IsValid())
72   Вызывает UE_LOGF(LogStateGraph, Warning, "[%ls] Node checked with invalid state graph", *LogName)
73   Возвращает false
76 Перебор — for (FName Dependency : Dependencies)
78   Объявляет — FStateGraphNodeRef* DependencyNode = StateGraphPtr->GetNodeRef(Dependency);
79   Если (!DependencyNode || (*DependencyNode)->GetStatus() != FStateGraphNode::EStatus::Completed)
81     Возвращает false
85 Возвращает true
```

<a id="sym-328278"></a>

## UE::FStateGraphNode::Complete

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 88 · function

```
void UE::FStateGraphNode::Complete()
```

AST · строки 88–127

```
90 Если (Status == EStatus::Completed)
92   Вызывает UE_LOGF(LogStateGraph, Warning, "[%ls] Node already completed", *LogName)
93   Завершает вызов без значения
96 Записывает в CompletedTime значение FDateTime::UtcNow()
97 Если (Status == EStatus::NotStarted)
99   Записывает в StartTime значение CompletedTime
102 Вызывает UE_LOGF(LogStateGraph, Log, "[%ls] Completed node (Duration=%.3f Timeout=%.3f)", *LogName, GetDuration(), Timeout)
105 Объявляет — FStateGraphNodeWeakPtr StateGraphNodeWeakPtr(AsWeak());
107 Вызывает SetStatus(EStatus::Completed)
109 Если (!StateGraphNodeWeakPtr.IsValid())
111   Завершает вызов без значения
115 Объявляет — FStateGraphPtr StateGraphPtr = StateGraphWeakPtr.Pin();
116 Если (StateGraphPtr.IsValid())
118   Если (StateGraphPtr->GetStatus() != FStateGraph::EStatus::Paused)
120     Вызывает StateGraphPtr->Run()
123 Иначе
125   Вызывает UE_LOGF(LogStateGraph, Warning, "[%ls] Node completed with invalid state graph", *LogName)
```

<a id="sym-328279"></a>

## UE::FStateGraphNode::Reset

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 129 · function

```
void UE::FStateGraphNode::Reset()
```

AST · строки 129–135

```
131 Вызывает UE_LOGF(LogStateGraph, Verbose, "[%ls] Resetting node", *LogName)
132 Записывает в StartTime значение 0.f
133 Записывает в CompletedTime значение 0.f
134 Вызывает SetStatus(EStatus::NotStarted)
```

<a id="sym-328280"></a>

## UE::FStateGraphNode::UpdateConfig

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 137 · function

```
void UE::FStateGraphNode::UpdateConfig()
```

AST · строки 137–142

```
139 Объявляет — double RequestedTimeout = 0.;
140 Вызывает GConfig->GetDouble(*ConfigSectionName, TEXT("Timeout"), RequestedTimeout, GEngineIni)
141 Вызывает SetTimeout(RequestedTimeout)
```

<a id="sym-328281"></a>

## UE::FStateGraphNode::SetStatus

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 144 · function

```
void UE::FStateGraphNode::SetStatus(EStatus NewStatus)
```

AST · строки 144–156

```
146 Если (Status != NewStatus)
148   Объявляет — const EStatus OldStatus = Status;
149   Записывает в Status значение NewStatus
150   Объявляет — FStateGraphPtr StateGraphPtr = StateGraphWeakPtr.Pin();
151   Если (StateGraphPtr.IsValid())
153     Вызывает StateGraphPtr->OnNodeStatusChanged.Broadcast(*this, OldStatus, NewStatus)
```

<a id="sym-328282"></a>

## UE::FStateGraphNodeFunction::FStateGraphNodeFunction

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 160 · function

```
UE::FStateGraphNodeFunction::FStateGraphNodeFunction(FName InName,const FStateGraphNodeFunctionStart & InStartFunction)
```

AST · строки 160–163

```
160 Инициализирует — : FStateGraphNode(InName), StartFunction(InStartFunction)
163 Пустое тело функции.
```

<a id="sym-328283"></a>

## UE::FStateGraphNodeFunction::CheckDependencies

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 165 · function

```
bool UE::FStateGraphNodeFunction::CheckDependencies() const
```

AST · строки 165–174

```
167 Если (!StartFunction.IsBound())
169   Вызывает UE_LOGF(LogStateGraph, Warning, "[%ls] Function node start not bound", *GetLogName())
170   Возвращает false
173 Возвращает FStateGraphNode::CheckDependencies()
```

<a id="sym-328284"></a>

## UE::FStateGraphNodeFunction::Start

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 176 · function

```
void UE::FStateGraphNodeFunction::Start()
```

AST · строки 176–197

```
179 Вызывает check(StartFunction.IsBound())
181 Объявляет — FStateGraph* StateGraph = GetStateGraph().Get();
182 Вызывает check(StateGraph)
183 Объявляет — FStateGraphNodeWeakPtr NodeWeakPtr(AsWeak());
184 Вызывает StartFunction.Execute(*StateGraph, [NodeWeakPtr, LogName = GetLogName()]() { FStateGraphNodePtr NodePtr = NodeWeakPtr.Pin(); if (NodePtr) { NodePtr->Complete(); } else { UE_LOGF(LogStateGraph, Log, "[%ls] Function node completed after node was destroyed", *LogName); } })
```

<a id="sym-328285"></a>

## UE::FStateGraphNodeFunction::Start::__anonccd20ea50102

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 186 · function

```
UE::FStateGraphNodeFunction::Start::__anonccd20ea50102()
```

Лямбда AST · строки 186–196

```
185 Захват лямбды — [NodeWeakPtr, LogName = GetLogName()]
187 Объявляет — FStateGraphNodePtr NodePtr = NodeWeakPtr.Pin();
188 Если (NodePtr)
190   Вызывает NodePtr->Complete()
192 Иначе
194   Вызывает UE_LOGF(LogStateGraph, Log, "[%ls] Function node completed after node was destroyed", *LogName)
```

<a id="sym-328286"></a>

## UE::FStateGraph::FStateGraph

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 201 · function

```
UE::FStateGraph::FStateGraph(FName InName,const FString & InContextName)
```

AST · строки 201–216

```
201 Инициализирует — : Name(InName), ContextName(InContextName), ConfigSectionName(FString::Printf(TEXT("StateGraph.%s"), *InName.ToString()))
206 Если (ContextName.IsEmpty())
208   Записывает в LogName значение Name.ToString()
210 Иначе
212   Записывает в LogName значение FString::Printf(TEXT("%s(%s)"), *Name.ToString(), *ContextName)
215 Вызывает UE_LOGF(LogStateGraph, VeryVerbose, "[%ls] Created state graph", *LogName)
```

<a id="sym-328287"></a>

## UE::FStateGraph::~FStateGraph

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 218 · function

```
UE::FStateGraph::~FStateGraph()
```

AST · строки 218–222

```
220 Вызывает UE_LOGF(LogStateGraph, VeryVerbose, "[%ls] Destroyed state graph", *LogName)
221 Вызывает FCoreDelegates::TSOnConfigSectionsChanged().Remove(ConfigSectionsChangedDelegate)
```

<a id="sym-328288"></a>

## UE::FStateGraph::Initialize

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 224 · function

```
void UE::FStateGraph::Initialize()
```

AST · строки 224–232

```
226 Если (!ConfigSectionsChangedDelegate.IsValid())
228   Записывает в ConfigSectionsChangedDelegate значение FCoreDelegates::TSOnConfigSectionsChanged().AddSP(this, &FStateGraph::OnConfigSectionsChanged)
231 Вызывает UpdateConfig()
```

<a id="sym-328289"></a>

## UE::FStateGraph::GetStatusName

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 234 · function

```
const TCHAR * UE::FStateGraph::GetStatusName(EStatus Status)
```

AST · строки 234–247

```
236 Выбор ветви — switch (Status)
238   Ветка EStatus::NotStarted
238     Возвращает TEXT("NotStarted")
239   Ветка EStatus::Running
239     Возвращает TEXT("Running")
240   Ветка EStatus::Waiting
240     Возвращает TEXT("Waiting")
241   Ветка EStatus::Blocked
241     Возвращает TEXT("Blocked")
242   Ветка EStatus::Completed
242     Возвращает TEXT("Completed")
243   Ветка EStatus::Paused
243     Возвращает TEXT("Paused")
244   Ветка EStatus::TimedOut
244     Возвращает TEXT("TimedOut")
245   Ветка default
245     Вызывает checkNoEntry()
245     Возвращает TEXT("Unknown")
```

<a id="sym-328290"></a>

## UE::FStateGraph::SetTimeout

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 249 · function

```
void UE::FStateGraph::SetTimeout(double InTimeout)
```

AST · строки 249–256

```
251 Если (FStateGraph::IsNoTimeouts())
253   Завершает вызов без значения
255 Записывает в Timeout значение InTimeout
```

<a id="sym-328291"></a>

## UE::FStateGraph::GetDuration

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 258 · function

```
double UE::FStateGraph::GetDuration() const
```

AST · строки 258–266

```
260 Если (StartTime == 0.f)
262   Возвращает 0.f
265 Возвращает ((CompletedTime.GetTicks() == 0.f ? FDateTime::UtcNow() : CompletedTime) - StartTime).GetTotalSeconds()
```

<a id="sym-328292"></a>

## UE::FStateGraph::AddNode

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 268 · function

```
bool UE::FStateGraph::AddNode(const FStateGraphNodeRef & Node)
```

AST · строки 268–289

```
270 Если (Node->StateGraphWeakPtr.IsValid())
272   Вызывает UE_LOGF(LogStateGraph, Warning, "[%ls.%ls] Node already associated with a state graph %ls", *LogName, *Node->GetName().ToString(), *Node->LogName)
273   Возвращает false
276 Если (Nodes.Contains(Node->GetName()))
278   Вызывает UE_LOGF(LogStateGraph, Warning, "[%ls.%ls] Node with the same name already exists", *LogName, *Node->GetName().ToString())
279   Возвращает false
282 Записывает в Node->LogName значение FString::Printf(TEXT("%s.%s"), *LogName, *Node->GetName().ToString())
283 Вызывает UE_LOGF(LogStateGraph, Verbose, "[%ls] Adding node", *Node->LogName)
284 Записывает в Node->StateGraphWeakPtr значение AsWeak()
285 Записывает в Node->ConfigSectionName значение FString::Printf(TEXT("%s.%s"), *ConfigSectionName, *Node->GetName().ToString())
286 Вызывает Nodes.Add(Node->GetName(), Node)
287 Вызывает Node->UpdateConfig()
288 Возвращает true
```

<a id="sym-328293"></a>

## UE::FStateGraph::RemoveNode

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 291 · function

```
bool UE::FStateGraph::RemoveNode(FName NodeName)
```

AST · строки 291–313

```
293 Объявляет — FStateGraphNodeRef* Node = GetNodeRef(NodeName);
294 Если (!Node)
296   Вызывает UE_LOGF(LogStateGraph, Warning, "[%ls.%ls] Failed to remove node", *LogName, *NodeName.ToString())
297   Возвращает false
300 Вызывает UE_LOGF(LogStateGraph, Verbose, "[%ls] Removing node", *(*Node)->LogName)
301 Записывает в (*Node)->LogName значение (*Node)->GetName().ToString()
302 Вызывает (*Node)->StateGraphWeakPtr.Reset()
305 Объявляет — FStateGraphWeakPtr StateGraphWeakPtr(AsWeak());
306 Вызывает (*Node)->Removed()
307 Если (StateGraphWeakPtr.IsValid())
309   Вызывает Nodes.Remove(NodeName)
312 Возвращает true
```

<a id="sym-328294"></a>

## UE::FStateGraph::RemoveAllNodes

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 315 · function

```
void UE::FStateGraph::RemoveAllNodes()
```

AST · строки 315–331

```
318 Объявляет — FStateGraphWeakPtr StateGraphWeakPtr(AsWeak());
321 Объявляет — TArray<FName> NodeNames;
322 Вызывает Nodes.GenerateKeyArray(NodeNames)
323 Перебор — for (FName NodeName : NodeNames)
325   Вызывает RemoveNode(NodeName)
326   Если (!StateGraphWeakPtr.IsValid())
328     Завершает вызов без значения
```

<a id="sym-328295"></a>

## UE::FStateGraph::AddDependencies

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 333 · function

```
bool UE::FStateGraph::AddDependencies(FName NodeName,const TArrayView<const FName> Dependencies)
```

AST · строки 333–343

```
335 Объявляет — UE::FStateGraphNodePtr Node = GetNode(NodeName);
336 Если (Node)
338   Вызывает Node->Dependencies.Append(Dependencies)
339   Возвращает true
342 Возвращает false
```

<a id="sym-328296"></a>

## UE::FStateGraph::Run

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 345 · function

```
void UE::FStateGraph::Run()
```

AST · строки 345–616

```
347 Объявляет — FDateTime Now = FDateTime::UtcNow();
349 Если (Status == EStatus::NotStarted)
351   Записывает в StartTime значение Now
355 Объявляет — FStateGraphWeakPtr StateGraphWeakPtr(AsWeak());
357 Вызывает SetStatus(EStatus::Running)
359 Если (!StateGraphWeakPtr.IsValid())
361   Завершает вызов без значения
364 Записывает в Now значение FDateTime::UtcNow()
366 Если (bRunning)
368   Записывает в bRunAgain значение true
369   Завершает вызов без значения
372 Вызывает FTSTicker::RemoveTicker(TimeoutTicker)
374 Объявляет — double NextTimeout = 0.f;
375 Если (Timeout > 0.f)
377   Объявляет — const double Duration = (Now - StartTime).GetTotalSeconds();
378   Записывает в NextTimeout значение Timeout - Duration
379   Если (NextTimeout <= 0.f)
381     Вызывает UE_LOGF(LogStateGraph, Log, "[%ls] State graph timed out (Duration=%.3f Timeout=%.3f)", *LogName, Duration, Timeout)
382     Вызывает SetStatus(EStatus::TimedOut)
383     Завершает вызов без значения
387 Записывает в bRunning значение true
389 Вызывает UE_LOGF(LogStateGraph, Verbose, "[%ls] Starting run loop", *LogName)
391 Объявляет — uint32 Blocked = 0;
392 Объявляет — uint32 Started = 0;
393 Объявляет — uint32 Running = 0;
394 Объявляет — uint32 Completed = 0;
395 Объявляет — uint32 Removed = 0;
396 Объявляет — uint32 TimedOut = 0;
399 Объявляет — TArray<FName> NodeNames;
400 Вызывает Nodes.GenerateKeyArray(NodeNames)
401 Перебор — for (FName NodeName : NodeNames)
403   Если (Status != EStatus::Running)
406     Выходит из ближайшего цикла или switch — break;
409   Объявляет — FStateGraphNodeRef* Node = GetNodeRef(NodeName);
410   Если (!Node)
412     Операция — ++Removed
413     Переходит к следующей итерации — continue;
416   Объявляет — bool bCounted = false;
418   Выбор ветви — switch ((*Node)->Status)
420     Ветка FStateGraphNode::EStatus::NotStarted
421     Ветка FStateGraphNode::EStatus::Blocked
422       Если (!(*Node)->CheckDependencies())
424         Если (!StateGraphWeakPtr.IsValid())
426           Завершает вызов без значения
430         Записывает в Now значение FDateTime::UtcNow()
431         Записывает в Node значение GetNodeRef(NodeName)
432         Если (Node)
434           Вызывает (*Node)->SetStatus(FStateGraphNode::EStatus::Blocked)
436           Если (!StateGraphWeakPtr.IsValid())
438             Завершает вызов без значения
441           Записывает в Now значение FDateTime::UtcNow()
442           Операция — ++Blocked
444         Иначе
446           Операция — ++Removed
449         Выходит из ближайшего цикла или switch — break;
452       Вызывает UE_LOGF(LogStateGraph, Log, "[%ls] Starting node", *(*Node)->LogName)
453       Вызывает (*Node)->SetStatus(FStateGraphNode::EStatus::Started)
455       Если (!StateGraphWeakPtr.IsValid())
457         Завершает вызов без значения
460       Записывает в Now значение FDateTime::UtcNow()
461       Записывает в Node значение GetNodeRef(NodeName)
462       Если (!Node)
464         Операция — ++Removed
465         Выходит из ближайшего цикла или switch — break;
468       Записывает в (*Node)->StartTime значение Now
469       Вызывает (*Node)->Start()
471       Если (!StateGraphWeakPtr.IsValid())
473         Завершает вызов без значения
477       Записывает в Now значение FDateTime::UtcNow()
478       Записывает в Node значение GetNodeRef(NodeName)
479       Если (Node)
481         Если ((*Node)->Status == FStateGraphNode::EStatus::Completed)
484           Операция — ++Completed
486         Иначе
488           Операция — ++Started
491       Иначе
493         Операция — ++Removed
496       Если (!Node || (*Node)->Status != FStateGraphNode::EStatus::Started)
498         Выходит из ближайшего цикла или switch — break;
501       Записывает в bCounted значение true
504     Ветка FStateGraphNode::EStatus::Started
505       Если ((*Node)->Timeout > 0.f)
507         Объявляет — const double NodeDuration = (Now - (*Node)->StartTime).GetTotalSeconds();
508         Объявляет — const double NodeTimeout = (*Node)->Timeout - NodeDuration;
509         Если (NodeTimeout <= 0.f)
511           Операция — ++TimedOut
512           Вызывает UE_LOGF(LogStateGraph, Log, "[%ls] Node timed out (Duration=%.3f Timeout=%.3f)", *(*Node)->LogName, NodeDuration, (*Node)->Timeout)
513           Вызывает (*Node)->SetStatus(FStateGraphNode::EStatus::TimedOut)
515           Если (!StateGraphWeakPtr.IsValid())
517             Завершает вызов без значения
520           Записывает в Now значение FDateTime::UtcNow()
521           Записывает в Node значение GetNodeRef(NodeName)
522           Если (Node)
524             Вызывает (*Node)->TimedOut()
525             Если (!StateGraphWeakPtr.IsValid())
527               Завершает вызов без значения
530             Записывает в Now значение FDateTime::UtcNow()
533           Выходит из ближайшего цикла или switch — break;
536         Если (NextTimeout == 0.f || NodeTimeout < NextTimeout)
538           Записывает в NextTimeout значение NodeTimeout
542       Если (!bCounted)
544         Операция — ++Running
547       Выходит из ближайшего цикла или switch — break;
549     Ветка FStateGraphNode::EStatus::Completed
550       Операция — ++Completed
551       Выходит из ближайшего цикла или switch — break;
553     Ветка FStateGraphNode::EStatus::TimedOut
554       Операция — ++TimedOut
555       Выходит из ближайшего цикла или switch — break;
557     Ветка default
558       Вызывает UE_LOGF(LogStateGraph, Error, "[%ls] Unknown state", *(*Node)->LogName)
559       Вызывает checkNoEntry()
560       Выходит из ближайшего цикла или switch — break;
564 Записывает в bRunning значение false
565 Вызывает UE_LOGF(LogStateGraph, Verbose, "[%ls] Duration=%.3f Timeout=%.3f Blocked=%d Started=%d Running=%d Completed=%d Removed=%d TimedOut=%d", *LogName, (Now - StartTime).GetTotalSeconds(), Timeout, Blocked, Started, Running, Completed, Removed, TimedOut)
568 Если (bRunAgain)
570   Записывает в bRunAgain значение false
571   Вызывает LogDebugInfo(ELogVerbosity::Type::VeryVerbose)
572   Вызывает Run()
573   Завершает вызов без значения
576 Если (Status != EStatus::Running)
580 Иначе
580   Если (Started == 0 && Running == 0)
582     Если (Blocked == 0 && TimedOut == 0)
584       Записывает в CompletedTime значение Now
585       Вызывает UE_LOGF(LogStateGraph, Log, "[%ls] Completed (Duration=%.3f Timeout=%.3f)", *LogName, GetDuration(), Timeout)
586       Вызывает SetStatus(EStatus::Completed)
588     Иначе
590       Вызывает UE_LOGF(LogStateGraph, Warning, "[%ls] Blocked on %d nodes, timed out %d nodes", *LogName, Blocked, TimedOut)
591       Вызывает LogDebugInfo(ELogVerbosity::Type::Warning)
592       Вызывает SetStatus(EStatus::Blocked)
595   Иначе
597     Вызывает UE_LOGF(LogStateGraph, VeryVerbose, "[%ls] Waiting on %d nodes", *LogName, Started + Running)
598     Вызывает SetStatus(EStatus::Waiting)
601 Если (!StateGraphWeakPtr.IsValid())
603   Завершает вызов без значения
606 Если ((Status == EStatus::Blocked || Status == EStatus::Waiting) && NextTimeout > 0.f)
608   Вызывает UE_LOGF(LogStateGraph, Verbose, "[%ls] Setting timer for %.3f", *LogName, NextTimeout)
609   Записывает в TimeoutTicker значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSPLambda(this, [this](float DeltaTime) { Run(); return false; }), NextTimeout)
615 Вызывает LogDebugInfo(ELogVerbosity::Type::VeryVerbose)
```

<a id="sym-328297"></a>

## UE::FStateGraph::Run::__anonccd20ea50202

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 609 · function

```
UE::FStateGraph::Run::__anonccd20ea50202(float DeltaTime)
```

Лямбда AST · строки 609–612

```
609 Захват лямбды — [this]
610 Вызывает Run()
611 Возвращает false
```

<a id="sym-328298"></a>

## UE::FStateGraph::Reset

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 618 · function

```
void UE::FStateGraph::Reset()
```

AST · строки 618–649

```
621 Объявляет — FStateGraphWeakPtr StateGraphWeakPtr(AsWeak());
623 Вызывает UE_LOGF(LogStateGraph, Verbose, "[%ls] Resetting state graph", *LogName)
624 Записывает в StartTime значение 0.f
625 Записывает в CompletedTime значение 0.f
626 Записывает в bRunAgain значение false
627 Вызывает FTSTicker::RemoveTicker(TimeoutTicker)
628 Вызывает SetStatus(EStatus::NotStarted)
630 Если (!StateGraphWeakPtr.IsValid())
632   Завершает вызов без значения
636 Объявляет — TArray<FName> NodeNames;
637 Вызывает Nodes.GenerateKeyArray(NodeNames)
638 Перебор — for (FName NodeName : NodeNames)
640   Если (FStateGraphNodeRef* Node = GetNodeRef(NodeName))
642     Вызывает (*Node)->Reset()
643     Если (!StateGraphWeakPtr.IsValid())
645       Завершает вызов без значения
```

<a id="sym-328299"></a>

## UE::FStateGraph::Pause

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 651 · function

```
void UE::FStateGraph::Pause()
```

AST · строки 651–657

```
653 Вызывает UE_LOGF(LogStateGraph, Verbose, "[%ls] Pausing state graph", *LogName)
654 Записывает в bRunAgain значение false
655 Вызывает FTSTicker::RemoveTicker(TimeoutTicker)
656 Вызывает SetStatus(EStatus::Paused)
```

<a id="sym-328300"></a>

## UE::FStateGraph::LogDebugInfo

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 659 · function

```
void UE::FStateGraph::LogDebugInfo(ELogVerbosity::Type Verbosity)
```

AST · строки 659–725

```
661 Если (Verbosity > UE_GET_LOG_VERBOSITY(LogStateGraph))
663   Завершает вызов без значения
666 Объявляет — FString Message = FString::Printf(TEXT("[%s] Status=%s Nodes=%d Duration=%.3f Timeout=%.3f"), *LogName, GetStatusName(), Nodes.Num(), GetDuration(), Timeout);
670 Если (Verbosity <= ELogVerbosity::Type::Warning)
672   Вызывает UE_LOGF(LogStateGraph, Warning, "%ls", *Message)
674 Иначе
676   Вызывает UE_LOGF(LogStateGraph, Log, "%ls", *Message)
679 Перебор — for (auto Node : Nodes)
681   Объявляет — TMap<FStateGraphNode::EStatus, TArray<FString>> DependenciesByStatus;
682   Объявляет — TArray<FString> Missing;
684   Перебор — for (FName Dependency : Node.Value->Dependencies)
686     Объявляет — FStateGraphNodeRef* DependencyNode = GetNodeRef(Dependency);
687     Если (DependencyNode)
689       Вызывает DependenciesByStatus.FindOrAdd((*DependencyNode)->Status).Add(Dependency.ToString())
691     Иначе
693       Вызывает Missing.Add(Dependency.ToString())
697   Объявляет — TArray<FString> Dependencies;
698   Если (Missing.Num())
700     Вызывает Dependencies.Add(TEXT("Missing=") + FString::Join(Missing, TEXT(",")))
703   Перебор — for (const TPair<FStateGraphNode::EStatus, TArray<FString>>& Pair : DependenciesByStatus)
705     Вызывает Dependencies.Add(FString::Printf(TEXT("%s=%s"), FStateGraphNode::GetStatusName(Pair.Key), *FString::Join(Pair.Value, TEXT(","))))
708   Если (Dependencies.Num() == 0)
710     Вызывает Dependencies.Add(TEXT("None"))
713   Записывает в Message значение FString::Printf(TEXT("[%s.%s] Status=%s Duration=%.3f Timeout=%.3f Dependencies(%s)"), *LogName, *Node.Key.ToString(), Node.Value->GetStatusName(), Node.Value->GetDuration(), Node.Value->Timeout, *FString::Join(Dependencies, TEXT(" ")))
716   Если (Verbosity <= ELogVerbosity::Type::Warning)
718     Вызывает UE_LOGF(LogStateGraph, Warning, "%ls", *Message)
720   Иначе
722     Вызывает UE_LOGF(LogStateGraph, Log, "%ls", *Message)
```

<a id="sym-328301"></a>

## UE::FStateGraph::SetStatus

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 727 · function

```
void UE::FStateGraph::SetStatus(EStatus NewStatus)
```

AST · строки 727–735

```
729 Если (Status != NewStatus)
731   Объявляет — const EStatus OldStatus = Status;
732   Записывает в Status значение NewStatus
733   Вызывает OnStatusChanged.Broadcast(*this, OldStatus, NewStatus)
```

<a id="sym-328302"></a>

## UE::FStateGraph::UpdateConfig

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 737 · function

```
void UE::FStateGraph::UpdateConfig()
```

AST · строки 737–742

```
739 Объявляет — double RequestedTimeout = 0.;
740 Вызывает GConfig->GetDouble(*ConfigSectionName, TEXT("Timeout"), RequestedTimeout, GEngineIni)
741 Вызывает SetTimeout(RequestedTimeout)
```

<a id="sym-328303"></a>

## UE::FStateGraph::OnConfigSectionsChanged

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 744 · function

```
void UE::FStateGraph::OnConfigSectionsChanged(const FString & IniFilename,const TSet<FString> & SectionNames)
```

AST · строки 744–787

```
746 Если (IniFilename != GEngineIni)
748   Завершает вызов без значения
752 Объявляет — FStateGraphWeakPtr StateGraphWeakPtr(AsWeak());
754 Перебор — for (const FString& SectionName : SectionNames)
757   Если (!SectionName.StartsWith(ConfigSectionName))
759     Переходит к следующей итерации — continue;
762   Если (SectionName.Len() == ConfigSectionName.Len())
764     Вызывает UpdateConfig()
765     Переходит к следующей итерации — continue;
769   Объявляет — TArray<FName> NodeNames;
770   Вызывает Nodes.GenerateKeyArray(NodeNames)
771   Перебор — for (FName NodeName : NodeNames)
773     Объявляет — FStateGraphNodeRef* Node = GetNodeRef(NodeName);
774     Если (Node)
776       Если (SectionName == (*Node)->ConfigSectionName)
778         Вызывает (*Node)->UpdateConfig()
779         Если (!StateGraphWeakPtr.IsValid())
781           Завершает вызов без значения
```

<a id="sym-328304"></a>

## UE::FStateGraph::IsNoTimeouts

Plugins/Experimental/StateGraph/Source/StateGraph/Private/StateGraph.cpp, строка 789 · function

```
bool UE::FStateGraph::IsNoTimeouts()
```

AST · строки 789–793

```
791 Объявляет — static bool NeverTimeout = FParse::Param(FCommandLine::Get(), TEXT("NoTimeouts"));
792 Возвращает NeverTimeout
```

<a id="sym-328305"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 34 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStateGraph,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-328306"></a>

## UE::FStateGraphNode::FStateGraphNode

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 45 · prototype

```
UE_API UE::FStateGraphNode::FStateGraphNode(FName InName)
```

[Разбор связанной реализации](symbols-0329.md#sym-328272)

<a id="sym-328307"></a>

## UE::FStateGraphNode::~FStateGraphNode

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 47 · prototype

```
UE_API UE::FStateGraphNode::~FStateGraphNode()
```

[Разбор связанной реализации](symbols-0329.md#sym-328273)

<a id="sym-328308"></a>

## UE::FStateGraphNode::GetName

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 50 · function

```
FName UE::FStateGraphNode::GetName() const
```

AST · строки 50–53

```
52 Возвращает Name
```

<a id="sym-328309"></a>

## UE::FStateGraphNode::GetLogName

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 55 · function

```
const FString & UE::FStateGraphNode::GetLogName() const
```

Границы Ctags · строки 55–58

```
57 Возвращает LogName
```

<a id="sym-328310"></a>

## UE::FStateGraphNode::GetStatus

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 75 · function

```
EStatus UE::FStateGraphNode::GetStatus() const
```

AST · строки 75–78

```
77 Возвращает Status
```

<a id="sym-328311"></a>

## UE::FStateGraphNode::GetStatusName

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 81 · function

```
const TCHAR * UE::FStateGraphNode::GetStatusName() const
```

Возвращает результат GetStatusName с аргументами Status. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает GetStatusName(Status)
```

<a id="sym-328312"></a>

## UE::FStateGraphNode::GetStatusName

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 86 · prototype

```
UE_API const TCHAR * UE::FStateGraphNode::GetStatusName(EStatus Status)
```

[Разбор связанной реализации](symbols-0329.md#sym-328274)

<a id="sym-328313"></a>

## UE::FStateGraphNode::GetTimeout

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 89 · function

```
double UE::FStateGraphNode::GetTimeout() const
```

AST · строки 89–92

```
91 Возвращает Timeout
```

<a id="sym-328314"></a>

## UE::FStateGraphNode::SetTimeout

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 95 · prototype

```
UE_API void UE::FStateGraphNode::SetTimeout(double InTimeout)
```

[Разбор связанной реализации](symbols-0329.md#sym-328275)

Комментарий исходника

```
Set timeout in seconds from when Start is run until Complete is run. If this timeout is exceeded, the Status is set to TimedOut.
```

<a id="sym-328315"></a>

## UE::FStateGraphNode::GetStartTime

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 97 · function

```
FDateTime UE::FStateGraphNode::GetStartTime() const
```

AST · строки 97–100

```
99 Возвращает StartTime
```

<a id="sym-328316"></a>

## UE::FStateGraphNode::GetCompletedTime

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 102 · function

```
FDateTime UE::FStateGraphNode::GetCompletedTime() const
```

AST · строки 102–105

```
104 Возвращает CompletedTime
```

<a id="sym-328317"></a>

## UE::FStateGraphNode::GetDuration

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 108 · prototype

```
UE_API double UE::FStateGraphNode::GetDuration() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328276)

Комментарий исходника

```
Get duration of time that the node has taken to run. Returns 0 if not yet started.
```

<a id="sym-328318"></a>

## UE::FStateGraphNode::CheckDependencies

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 111 · prototype

```
UE_API bool UE::FStateGraphNode::CheckDependencies() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328277)

Комментарий исходника

```
Returns true if all dependencies are met and the node can be started. This base version checks that all nodes in the Dependencies set have been completed, but can be replaced or extended.
```

<a id="sym-328319"></a>

## UE::FStateGraphNode::Complete

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 114 · prototype

```
UE_API void UE::FStateGraphNode::Complete()
```

[Разбор связанной реализации](symbols-0329.md#sym-328278)

Комментарий исходника

```
Set Status to Completed and notify the state graph to start other nodes which may have been blocked on this node.
```

<a id="sym-328320"></a>

## UE::FStateGraphNode::Reset

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 117 · prototype

```
UE_API void UE::FStateGraphNode::Reset()
```

[Разбор связанной реализации](symbols-0329.md#sym-328279)

Комментарий исходника

```
Reset this node to NotStarted so it is run again. Override to reset any state or clean up pending async tasks.
```

<a id="sym-328321"></a>

## UE::FStateGraphNode::GetStateGraph

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 120 · function

```
FStateGraphPtr UE::FStateGraphNode::GetStateGraph() const
```

Возвращает результат StateGraphWeakPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает StateGraphWeakPtr.Pin()
```

<a id="sym-328322"></a>

## UE::FStateGraphNode::Next

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 135 · prototype

```
TSharedPtr<NodeType,ESPMode::ThreadSafe> UE::FStateGraphNode::Next(ArgsTypes &&...Args) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328369)

Комментарий исходника

```
Helper function to create a new node, add it to this node's StateGraph, and add this node as a dependency.
This allows for chaining nodes together such as:

StateGraph->CreateNode("NodeA", this, &SomeMemberFunction)
	->Next("NodeB", &SomeStaticFunction)
	->Next<SomeNodeClass>()
	->Next("NodeC", [](FStateGraph& StateGraph, FStateGraphNodeFunctionComplete Complete) { Complete(); });
```

<a id="sym-328323"></a>

## UE::FStateGraphNode::Next

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 138 · prototype

```
FStateGraphNodeFunctionPtr UE::FStateGraphNode::Next(ArgsTypes &&...Args) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328370)

<a id="sym-328324"></a>

## UE::FStateGraphNode::Start

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 145 · prototype

```
void UE::FStateGraphNode::Start()
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-328325"></a>

## UE::FStateGraphNode::TimedOut

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 148 · function

```
void UE::FStateGraphNode::TimedOut()
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-328326"></a>

## UE::FStateGraphNode::Removed

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 151 · function

```
void UE::FStateGraphNode::Removed()
```

AST · строки 151–151

```
151 Пустое тело функции.
```

<a id="sym-328327"></a>

## UE::FStateGraphNode::UpdateConfig

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 154 · prototype

```
UE_API void UE::FStateGraphNode::UpdateConfig()
```

[Разбор связанной реализации](symbols-0329.md#sym-328280)

Комментарий исходника

```
Update config from INI files. Called when node is added to a state graph or during hotfixes. Override this to read any custom config the for the node.
```

<a id="sym-328328"></a>

## UE::FStateGraphNode::GetConfigSectionName

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 157 · function

```
const FString & UE::FStateGraphNode::GetConfigSectionName() const
```

Границы Ctags · строки 157–160

```
159 Возвращает ConfigSectionName
```

<a id="sym-328329"></a>

## UE::FStateGraphNode::SetStatus

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 165 · prototype

```
UE_API void UE::FStateGraphNode::SetStatus(EStatus NewStatus)
```

[Разбор связанной реализации](symbols-0329.md#sym-328281)

Комментарий исходника

```
Set status and fire delegate if needed.
```

<a id="sym-328330"></a>

## UE::DECLARE_DELEGATE_TwoParams

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 180 · prototype

```
UE::DECLARE_DELEGATE_TwoParams(FStateGraphNodeFunctionStart,FStateGraph &,FStateGraphNodeFunctionComplete)
```

Явное объявление · строки 180–180

```
Объявляет одноадресный делегат. Аргументы объявления — (FStateGraphNodeFunctionStart,FStateGraph &,FStateGraphNodeFunctionComplete). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-328331"></a>

## UE::FStateGraphNodeFunction::FStateGraphNodeFunction

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 189 · prototype

```
UE_API UE::FStateGraphNodeFunction::FStateGraphNodeFunction(FName InName,const FStateGraphNodeFunctionStart & InStartFunction)
```

[Разбор связанной реализации](symbols-0329.md#sym-328282)

<a id="sym-328332"></a>

## UE::FStateGraphNodeFunction::CheckDependencies

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 190 · prototype

```
UE_API bool UE::FStateGraphNodeFunction::CheckDependencies() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328283)

<a id="sym-328333"></a>

## UE::FStateGraphNodeFunction::Start

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 194 · prototype

```
UE_API void UE::FStateGraphNodeFunction::Start()
```

[Разбор связанной реализации](symbols-0329.md#sym-328284)

<a id="sym-328334"></a>

## UE::FStateGraph::FStateGraph

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 207 · prototype

```
UE_API UE::FStateGraph::FStateGraph(FName InName,const FString & InContextName=FString ())
```

[Разбор связанной реализации](symbols-0329.md#sym-328286)

<a id="sym-328335"></a>

## UE::FStateGraph::~FStateGraph

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 209 · prototype

```
UE_API UE::FStateGraph::~FStateGraph()
```

[Разбор связанной реализации](symbols-0329.md#sym-328287)

<a id="sym-328336"></a>

## UE::FStateGraph::Initialize

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 212 · prototype

```
UE_API void UE::FStateGraph::Initialize()
```

[Разбор связанной реализации](symbols-0329.md#sym-328288)

Комментарий исходника

```
Perform state graph initialization that could not run in constructor due to shared pointers not being ready, such as registering for hotfixes.
```

<a id="sym-328337"></a>

## UE::FStateGraph::GetName

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 215 · function

```
FName UE::FStateGraph::GetName() const
```

AST · строки 215–218

```
217 Возвращает Name
```

<a id="sym-328338"></a>

## UE::FStateGraph::GetContextName

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 220 · function

```
const FString & UE::FStateGraph::GetContextName() const
```

Границы Ctags · строки 220–223

```
222 Возвращает ContextName
```

<a id="sym-328339"></a>

## UE::FStateGraph::GetLogName

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 225 · function

```
const FString & UE::FStateGraph::GetLogName() const
```

Границы Ctags · строки 225–228

```
227 Возвращает LogName
```

<a id="sym-328340"></a>

## UE::FStateGraph::GetStatus

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 249 · function

```
EStatus UE::FStateGraph::GetStatus() const
```

AST · строки 249–252

```
251 Возвращает Status
```

<a id="sym-328341"></a>

## UE::FStateGraph::GetStatusName

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 255 · function

```
const TCHAR * UE::FStateGraph::GetStatusName() const
```

Возвращает результат GetStatusName с аргументами Status. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает GetStatusName(Status)
```

<a id="sym-328342"></a>

## UE::FStateGraph::GetStatusName

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 260 · prototype

```
UE_API const TCHAR * UE::FStateGraph::GetStatusName(EStatus Status)
```

[Разбор связанной реализации](symbols-0329.md#sym-328289)

<a id="sym-328343"></a>

## UE::FStateGraph::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 263 · prototype

```
UE::FStateGraph::DECLARE_MULTICAST_DELEGATE_ThreeParams(FStatusChanged,FStateGraph &,EStatus,EStatus)
```

Явное объявление · строки 263–263

```
Объявляет многоадресный делегат. Аргументы объявления — (FStatusChanged,FStateGraph &,EStatus,EStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-328344"></a>

## UE::FStateGraph::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 267 · prototype

```
UE::FStateGraph::DECLARE_MULTICAST_DELEGATE_ThreeParams(FNodeStatusChanged,FStateGraphNode &,FStateGraphNode::EStatus,FStateGraphNode::EStatus)
```

Явное объявление · строки 267–267

```
Объявляет многоадресный делегат. Аргументы объявления — (FNodeStatusChanged,FStateGraphNode &,FStateGraphNode::EStatus,FStateGraphNode::EStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-328345"></a>

## UE::FStateGraph::GetTimeout

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 271 · function

```
double UE::FStateGraph::GetTimeout() const
```

AST · строки 271–274

```
273 Возвращает Timeout
```

<a id="sym-328346"></a>

## UE::FStateGraph::SetTimeout

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 277 · prototype

```
UE_API void UE::FStateGraph::SetTimeout(double InTimeout)
```

[Разбор связанной реализации](symbols-0329.md#sym-328290)

Комментарий исходника

```
Set timeout in seconds from the initial run call (when Status changes from NotStarted to Running) to when Status changes to Completed.
```

<a id="sym-328347"></a>

## UE::FStateGraph::GetStartTime

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 279 · function

```
FDateTime UE::FStateGraph::GetStartTime() const
```

AST · строки 279–282

```
281 Возвращает StartTime
```

<a id="sym-328348"></a>

## UE::FStateGraph::GetCompletedTime

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 284 · function

```
FDateTime UE::FStateGraph::GetCompletedTime() const
```

AST · строки 284–287

```
286 Возвращает CompletedTime
```

<a id="sym-328349"></a>

## UE::FStateGraph::GetDuration

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 290 · prototype

```
UE_API double UE::FStateGraph::GetDuration() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328291)

Комментарий исходника

```
Get duration of time that the state graph has taken to run. Returns 0 if not yet started.
```

<a id="sym-328350"></a>

## UE::FStateGraph::AddNode

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 293 · prototype

```
UE_API bool UE::FStateGraph::AddNode(const FStateGraphNodeRef & Node)
```

[Разбор связанной реализации](symbols-0329.md#sym-328292)

Комментарий исходника

```
Add a node to the state graph. Returns true if successful, false if the node is either already added to a state graph or if an existing node with the same name exists.
```

<a id="sym-328351"></a>

## UE::FStateGraph::RemoveNode

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 296 · prototype

```
UE_API bool UE::FStateGraph::RemoveNode(FName NodeName)
```

[Разбор связанной реализации](symbols-0329.md#sym-328293)

Комментарий исходника

```
Remove a node from the state graph. Returns true if successful, false if no node was found for the name.
```

<a id="sym-328352"></a>

## UE::FStateGraph::RemoveAllNodes

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 299 · prototype

```
UE_API void UE::FStateGraph::RemoveAllNodes()
```

[Разбор связанной реализации](symbols-0329.md#sym-328294)

Комментарий исходника

```
Remove all nodes from the state graph that exist when this function is started. It's possible for nodes to be added back before this function returns if Node->Removed() adds nodes.
```

<a id="sym-328353"></a>

## UE::FStateGraph::GetNodes

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 302 · function

```
TMap<FName,FStateGraphNodeRef> & UE::FStateGraph::GetNodes()
```

Границы Ctags · строки 302–305

```
304 Возвращает Nodes
```

<a id="sym-328354"></a>

## UE::FStateGraph::GetNodeRef

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 308 · function

```
FStateGraphNodeRef * UE::FStateGraph::GetNodeRef(FName NodeName)
```

Возвращает результат Nodes.Find с аргументами NodeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает Nodes.Find(NodeName)
```

<a id="sym-328355"></a>

## UE::FStateGraph::GetNode

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 315 · function

```
TSharedPtr<NodeType,ESPMode::ThreadSafe> UE::FStateGraph::GetNode(FName NodeName)
```

AST · строки 315–324

```
317 Объявляет — TSharedPtr<NodeType, ESPMode::ThreadSafe> NodePtr;
318 Если (FStateGraphNodeRef* NodeRef = GetNodeRef(NodeName))
320   Записывает в NodePtr значение StaticCastSharedRef<NodeType>(*NodeRef)
323 Возвращает NodePtr
```

<a id="sym-328356"></a>

## UE::FStateGraph::CreateNode

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 328 · function

```
TSharedRef<NodeType,ESPMode::ThreadSafe> UE::FStateGraph::CreateNode(ArgsTypes &&...Args)
```

AST · строки 328–333

```
330 Объявляет — TSharedRef<NodeType, ESPMode::ThreadSafe> Node(MakeShared<NodeType>(Forward<ArgsTypes>(Args)...));
331 Вызывает ensureAlways(AddNode(Node))
332 Возвращает Node
```

<a id="sym-328357"></a>

## UE::FStateGraph::CreateNode

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 338 · function

```
TEnableIf<TIsClass<ObjectType>::Value && TIsInvocable<FunctionType,ObjectType,FStateGraph &,FStateGraphNodeFunctionComplete,ArgsTypes...>::Value,FStateGraphNodeFunctionRef>::Type UE::FStateGraph::CreateNode(FName NodeName,ObjectType * Object,FunctionType Function,ArgsTypes &&...Args)
```

AST · строки 338–352

```
340 Если (IsDerivedFromSharedFromThis<ObjectType>())
342   Возвращает CreateNode<FStateGraphNodeFunction>(NodeName, FStateGraphNodeFunctionStart::CreateSP(Object, Function, Forward<ArgsTypes>(Args)...))
344 Иначе
344   Если (TIsDerivedFrom<ObjectType, UObject>::IsDerived)
346     Возвращает CreateNode<FStateGraphNodeFunction>(NodeName, FStateGraphNodeFunctionStart::CreateUObject(Object, Function, Forward<ArgsTypes>(Args)...))
348   Иначе
348     Если (std::is_member_function_pointer_v<FunctionType>)
350       Возвращает CreateNode<FStateGraphNodeFunction>(NodeName, FStateGraphNodeFunctionStart::CreateRaw(Object, Function, Forward<ArgsTypes>(Args)...))
```

<a id="sym-328358"></a>

## UE::FStateGraph::CreateNode

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 357 · function

```
TEnableIf<TIsClass<ObjectType>::Value && TIsInvocable<FunctionType,FStateGraph &,FStateGraphNodeFunctionComplete,ArgsTypes...>::Value,FStateGraphNodeFunctionRef>::Type UE::FStateGraph::CreateNode(FName NodeName,ObjectType * Object,FunctionType Function,ArgsTypes &&...Args)
```

AST · строки 357–367

```
359 Если (IsDerivedFromSharedFromThis<ObjectType>())
361   Возвращает CreateNode<FStateGraphNodeFunction>(NodeName, FStateGraphNodeFunctionStart::CreateSPLambda(Object, Function, Forward<ArgsTypes>(Args)...))
363 Иначе
363   Если (TIsDerivedFrom<ObjectType, UObject>::IsDerived)
365     Возвращает CreateNode<FStateGraphNodeFunction>(NodeName, FStateGraphNodeFunctionStart::CreateWeakLambda(Object, Function, Forward<ArgsTypes>(Args)...))
```

<a id="sym-328359"></a>

## UE::FStateGraph::CreateNode

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 372 · function

```
TEnableIf<TIsInvocable<FunctionType,FStateGraph &,FStateGraphNodeFunctionComplete,ArgsTypes...>::Value,FStateGraphNodeFunctionRef>::Type UE::FStateGraph::CreateNode(FName NodeName,FunctionType Function,ArgsTypes &&...Args)
```

AST · строки 372–375

```
374 Возвращает CreateNode<FStateGraphNodeFunction>(NodeName, FStateGraphNodeFunctionStart::CreateLambda(Function, Forward<ArgsTypes>(Args)...))
```

<a id="sym-328360"></a>

## UE::FStateGraph::AddDependencies

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 378 · prototype

```
UE_API bool UE::FStateGraph::AddDependencies(FName NodeName,const TArrayView<const FName> Dependencies)
```

[Разбор связанной реализации](symbols-0329.md#sym-328295)

Комментарий исходника

```
Helper function for adding dependencies to a node.
```

<a id="sym-328361"></a>

## UE::FStateGraph::Run

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 387 · prototype

```
UE_API void UE::FStateGraph::Run()
```

[Разбор связанной реализации](symbols-0329.md#sym-328296)

Комментарий исходника

```
Run the state graph. This is run automatically when nodes complete to try starting any blocked nodes, so this only needs to be run manually when:
- The state graph has not been run yet (Status = NotStarted).
- The state graph has become blocked, and the blocking condition has been resolved (Status = Blocked).
- A new node has been added to the state graph or dependencies for nodes have changed that may unblock existing nodes.
- The state graph was reset or paused and should be started again.
```

<a id="sym-328362"></a>

## UE::FStateGraph::Reset

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 392 · prototype

```
UE_API void UE::FStateGraph::Reset()
```

[Разбор связанной реализации](symbols-0329.md#sym-328298)

Комментарий исходника

```
Stop and reset the state graph and all nodes. The state graph can be started again with Run().
```

<a id="sym-328363"></a>

## UE::FStateGraph::Pause

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 397 · prototype

```
UE_API void UE::FStateGraph::Pause()
```

[Разбор связанной реализации](symbols-0329.md#sym-328299)

Комментарий исходника

```
Pause the state graph and prevent additional nodes from being started. Other actions can still happen such as nodes completing nodes, adding nodes, resetting, etc.
```

<a id="sym-328364"></a>

## UE::FStateGraph::LogDebugInfo

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 400 · prototype

```
UE_API void UE::FStateGraph::LogDebugInfo(ELogVerbosity::Type Verbosity)
```

[Разбор связанной реализации](symbols-0329.md#sym-328300)

Комментарий исходника

```
Log debug info for the state graph and each node.
```

<a id="sym-328365"></a>

## UE::FStateGraph::IsNoTimeouts

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 404 · prototype

```
bool UE::FStateGraph::IsNoTimeouts()
```

[Разбор связанной реализации](symbols-0329.md#sym-328304)

<a id="sym-328366"></a>

## UE::FStateGraph::SetStatus

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 408 · prototype

```
UE_API void UE::FStateGraph::SetStatus(EStatus NewStatus)
```

[Разбор связанной реализации](symbols-0329.md#sym-328301)

Комментарий исходника

```
Set status and fire delegate if needed.
```

<a id="sym-328367"></a>

## UE::FStateGraph::UpdateConfig

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 411 · prototype

```
UE_API void UE::FStateGraph::UpdateConfig()
```

[Разбор связанной реализации](symbols-0329.md#sym-328302)

Комментарий исходника

```
Update config from INI files. Called from Initialize and during hotfixes.
```

<a id="sym-328368"></a>

## UE::FStateGraph::OnConfigSectionsChanged

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 414 · prototype

```
UE_API void UE::FStateGraph::OnConfigSectionsChanged(const FString & IniFilename,const TSet<FString> & SectionNames)
```

[Разбор связанной реализации](symbols-0329.md#sym-328303)

Комментарий исходника

```
Callback to update state graph and node configuration during hotfixes.
```

<a id="sym-328369"></a>

## UE::FStateGraphNode::Next

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 434 · function

```
TSharedPtr<NodeType,ESPMode::ThreadSafe> UE::FStateGraphNode::Next(ArgsTypes &&...Args) const
```

AST · строки 434–446

```
436 Объявляет — FStateGraphPtr StateGraphPtr = GetStateGraph();
437 Если (!StateGraphPtr)
439   Вызывает UE_LOGF(LogStateGraph, Warning, "[%ls] Node attempted to be created with invalid state graph", *LogName)
440   Возвращает TSharedPtr<NodeType, ESPMode::ThreadSafe>()
443 Объявляет — TSharedPtr<NodeType, ESPMode::ThreadSafe> Node(StateGraphPtr->CreateNode<NodeType>(Forward<ArgsTypes>(Args)...));
444 Вызывает Node->Dependencies.Add(Name)
445 Возвращает Node
```

<a id="sym-328370"></a>

## UE::FStateGraphNode::Next

Plugins/Experimental/StateGraph/Source/StateGraph/Public/StateGraph.h, строка 449 · function

```
FStateGraphNodeFunctionPtr UE::FStateGraphNode::Next(ArgsTypes &&...Args) const
```

AST · строки 449–461

```
451 Объявляет — FStateGraphPtr StateGraphPtr = GetStateGraph();
452 Если (!StateGraphPtr)
454   Вызывает UE_LOGF(LogStateGraph, Warning, "[%ls] Node attempted to be created with invalid state graph", *LogName)
455   Возвращает FStateGraphNodeFunctionPtr()
458 Объявляет — FStateGraphNodeFunctionPtr Node(StateGraphPtr->CreateNode(Forward<ArgsTypes>(Args)...));
459 Вызывает Node->Dependencies.Add(Name)
460 Возвращает Node
```

<a id="sym-328371"></a>

## UPreLoginAsyncManager::InitializeStateGraph

Plugins/Experimental/StateGraph/Source/StateGraphManager/Private/PreLoginAsyncManager.cpp, строка 23 · function

```
void UPreLoginAsyncManager::InitializeStateGraph(UE::FStateGraph & StateGraph,const FString & Options,const FString & Address,const FUniqueNetIdRepl & UniqueId,const AGameModeBase::FOnPreLoginCompleteDelegate & OnComplete)
```

AST · строки 23–64

```
25 Объявляет — UE::FStateGraphRef* OldStateGraph = RunningStateGraphs.Find(UniqueId);
26 Если (OldStateGraph)
28   Вызывает UE_LOGF(LogStateGraph, Warning, "[%ls] Duplicate login detected", *StateGraph.GetContextName())
29   Вызывает CompleteLogin((*OldStateGraph).Get(), TEXT("Duplicate login detected"))
32 Вызывает RunningStateGraphs.Emplace(UniqueId, StateGraph.AsShared())
34 Вызывает StateGraph.OnStatusChanged.AddWeakLambda(this, [this](UE::FStateGraph& StateGraph, UE::FStateGraph::EStatus OldStatus, UE::FStateGraph::EStatus NewStatus) { if (NewStatus == UE::FStateGraph::EStatus::Completed) { CompleteLogin(StateGraph, FString()); } else if (NewStatus == UE::FStateGraph::EStatus::Blocked) { CompleteLogin(StateGraph, TEXT("PreLoginAsync blocked")); } else if (NewStatus == UE::FStateGraph::EStatus::TimedOut) { CompleteLogin(StateGraph, TEXT("PreLoginAsync timed out")); } })
51 Вызывает StateGraph.CreateNode<UE::PreLoginAsync::FOptions>(this, Options, Address, UniqueId, OnComplete)
52 Если (CVarFailPreloginOnPlayerConnectionLost.GetValueOnAnyThread())
54   Вызывает FGameDelegates::Get().GetPendingConnectionLostDelegate().AddSPLambda(&StateGraph, [UniqueId, WeakStateGraph = StateGraph.AsWeak()](const FUniqueNetIdRepl& ConnectionUniqueId) { if (UniqueId == ConnectionUniqueId) { UE::FStateGraphPtr StateGraph = WeakStateGraph.Pin(); FGameDelegates::Get().GetPendingConnectionLostDelegate().RemoveAll(StateGraph.Get()); CompleteLogin(*StateGraph, TEXT("User disconnected")); } })
```

<a id="sym-328372"></a>

## UPreLoginAsyncManager::InitializeStateGraph::__anoncc9b2e460102

Plugins/Experimental/StateGraph/Source/StateGraphManager/Private/PreLoginAsyncManager.cpp, строка 36 · function

```
UPreLoginAsyncManager::InitializeStateGraph::__anoncc9b2e460102(UE::FStateGraph& StateGraph, UE::FStateGraph::EStatus OldStatus, UE::FStateGraph::EStatus NewStatus)
```

Лямбда AST · строки 36–49

```
35 Захват лямбды — [this]
37 Если (NewStatus == UE::FStateGraph::EStatus::Completed)
39   Вызывает CompleteLogin(StateGraph, FString())
41 Иначе
41   Если (NewStatus == UE::FStateGraph::EStatus::Blocked)
43     Вызывает CompleteLogin(StateGraph, TEXT("PreLoginAsync blocked"))
45   Иначе
45     Если (NewStatus == UE::FStateGraph::EStatus::TimedOut)
47       Вызывает CompleteLogin(StateGraph, TEXT("PreLoginAsync timed out"))
```

<a id="sym-328373"></a>

## UPreLoginAsyncManager::InitializeStateGraph::__anoncc9b2e460202

Plugins/Experimental/StateGraph/Source/StateGraphManager/Private/PreLoginAsyncManager.cpp, строка 55 · function

```
UPreLoginAsyncManager::InitializeStateGraph::__anoncc9b2e460202(const FUniqueNetIdRepl& ConnectionUniqueId)
```

Лямбда AST · строки 55–62

```
54 Захват лямбды — [UniqueId, WeakStateGraph = StateGraph.AsWeak()]
56 Если (UniqueId == ConnectionUniqueId)
58   Объявляет — UE::FStateGraphPtr StateGraph = WeakStateGraph.Pin();
59   Вызывает FGameDelegates::Get().GetPendingConnectionLostDelegate().RemoveAll(StateGraph.Get())
60   Вызывает CompleteLogin(*StateGraph, TEXT("User disconnected"))
```

<a id="sym-328374"></a>

## UPreLoginAsyncManager::CompleteLogin

Plugins/Experimental/StateGraph/Source/StateGraphManager/Private/PreLoginAsyncManager.cpp, строка 66 · function

```
void UPreLoginAsyncManager::CompleteLogin(UE::FStateGraph & StateGraph,const FString & Error)
```

AST · строки 66–80

```
68 Вызывает UE_LOGF(LogStateGraph, Log, "[%ls] CompleteLogin: %ls", *StateGraph.GetContextName(), Error.IsEmpty() ? TEXT("Success") : *Error)
70 Объявляет — UE::PreLoginAsync::FOptionsPtr Options = UE::PreLoginAsync::FOptions::Get(StateGraph);
71 Если (Options)
73   Вызывает Options->OnComplete.ExecuteIfBound(Error)
74   Объявляет — TObjectPtr<UPreLoginAsyncManager> Manager = Options->WeakManager.Get();
75   Если (Manager)
77     Вызывает Manager->RunningStateGraphs.Remove(Options->UniqueId)
```

<a id="sym-328375"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/StateGraph/Source/StateGraphManager/Private/StateGraphManager.cpp, строка 12 · prototype

```
IMPLEMENT_MODULE(FStateGraphManagerModule,StateGraphManager)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-328376"></a>

## UE::FStateGraphManager::~FStateGraphManager

Plugins/Experimental/StateGraph/Source/StateGraphManager/Private/StateGraphManager.cpp, строка 17 · function

```
UE::FStateGraphManager::~FStateGraphManager()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-328377"></a>

## UE::FStateGraphManager::AddCreateDelegate

Plugins/Experimental/StateGraph/Source/StateGraphManager/Private/StateGraphManager.cpp, строка 21 · function

```
void UE::FStateGraphManager::AddCreateDelegate(const FStateGraphManagerCreateDelegate & Delegate)
```

Передаёт управление CreateDelegates.Add с аргументами Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает CreateDelegates.Add(Delegate)
```

<a id="sym-328378"></a>

## UE::FStateGraphManager::Create

Plugins/Experimental/StateGraph/Source/StateGraphManager/Private/StateGraphManager.cpp, строка 26 · function

```
UE::FStateGraphPtr UE::FStateGraphManager::Create(const FString & ContextName)
```

AST · строки 26–47

```
28 Объявляет — UE::FStateGraphPtr StateGraph = MakeShared<UE::FStateGraph>(GetStateGraphName(), ContextName);
29 Вызывает StateGraph->Initialize()
31 Цикл — for (int32 Index = 0; Index < CreateDelegates.Num(); Index++)
33   Объявляет — FStateGraphManagerCreateDelegate& Delegate = CreateDelegates[Index];
34   Если (!Delegate.IsBound())
37     Вызывает CreateDelegates.RemoveAt(Index--)
39   Иначе
39     Если (!Delegate.Execute(*StateGraph.Get()))
41       Вызывает StateGraph.Reset()
42       Выходит из ближайшего цикла или switch — break;
46 Возвращает StateGraph
```

<a id="sym-328379"></a>

## UE::FStateGraphManagerTracked::~FStateGraphManagerTracked

Plugins/Experimental/StateGraph/Source/StateGraphManager/Private/StateGraphManager.cpp, строка 49 · function

```
UE::FStateGraphManagerTracked::~FStateGraphManagerTracked()
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-328380"></a>

## UE::FStateGraphManagerTracked::Create

Plugins/Experimental/StateGraph/Source/StateGraphManager/Private/StateGraphManager.cpp, строка 53 · function

```
UE::FStateGraphPtr UE::FStateGraphManagerTracked::Create(const FString & ContextName)
```

AST · строки 53–69

```
55 Если (StateGraphs.Find(ContextName))
57   Вызывает UE_LOGF(LogStateGraph, Warning, "Failed to add duplicate state graph for context: %ls", *ContextName)
58   Возвращает nullptr
61 Объявляет — UE::FStateGraphPtr Stategraph = UE::FStateGraphManager::Create(ContextName);
62 Если (!Stategraph.IsValid())
64   Вызывает UE_LOGF(LogStateGraph, Warning, "Failed to create state graph for context: %ls", *ContextName)
65   Возвращает nullptr
68 Возвращает StateGraphs.Emplace(ContextName, Stategraph.ToSharedRef())
```

<a id="sym-328381"></a>

## UE::FStateGraphManagerTracked::Find

Plugins/Experimental/StateGraph/Source/StateGraphManager/Private/StateGraphManager.cpp, строка 71 · function

```
UE::FStateGraphPtr UE::FStateGraphManagerTracked::Find(const FString & ContextName) const
```

AST · строки 71–80

```
73 Объявляет — const UE::FStateGraphRef* StateGraph = StateGraphs.Find(ContextName);
74 Если (StateGraph)
76   Возвращает *StateGraph
79 Возвращает nullptr
```

<a id="sym-328382"></a>

## UE::FStateGraphManagerTracked::Remove

Plugins/Experimental/StateGraph/Source/StateGraphManager/Private/StateGraphManager.cpp, строка 82 · function

```
void UE::FStateGraphManagerTracked::Remove(const FString & ContextName)
```

AST · строки 82–88

```
84 Если (StateGraphs.Remove(ContextName) == 0)
86   Вызывает UE_LOGF(LogStateGraph, Warning, "Failed to remove state graph for context: %ls", *ContextName)
```

<a id="sym-328383"></a>

## UClientJoinManager::GetStateGraphName

Plugins/Experimental/StateGraph/Source/StateGraphManager/Public/ClientJoinManager.h, строка 26 · function

```
FName UClientJoinManager::GetStateGraphName() const
```

AST · строки 26–29

```
28 Возвращает UE::ClientJoin::Name::StateGraph
```

<a id="sym-328384"></a>

## UE::PreLoginAsync::FOptions::Get

Plugins/Experimental/StateGraph/Source/StateGraphManager/Public/PreLoginAsyncManager.h, строка 40 · function

```
FOptionsPtr UE::PreLoginAsync::FOptions::Get(UE::FStateGraph & StateGraph)
```

AST · строки 40–43

```
42 Возвращает StateGraph.GetNode<FOptions>(Name::Options)
```

<a id="sym-328385"></a>

## UE::PreLoginAsync::FOptions::FOptions

Plugins/Experimental/StateGraph/Source/StateGraphManager/Public/PreLoginAsyncManager.h, строка 45 · function

```
UE::PreLoginAsync::FOptions::FOptions(TObjectPtr<UPreLoginAsyncManager> InManager,const FString & InOptions,const FString & InAddress,const FUniqueNetIdRepl & InUniqueId,const AGameModeBase::FOnPreLoginCompleteDelegate & InOnComplete)
```

AST · строки 45–53

```
45 Инициализирует — : UE::FStateGraphNode(Name::Options), WeakManager(InManager), Options(InOptions), Address(InAddress), UniqueId(InUniqueId), OnComplete(InOnComplete)
52 Пустое тело функции.
```

<a id="sym-328386"></a>

## UE::PreLoginAsync::FOptions::Start

Plugins/Experimental/StateGraph/Source/StateGraphManager/Public/PreLoginAsyncManager.h, строка 55 · function

```
void UE::PreLoginAsync::FOptions::Start()
```

Передаёт управление Complete без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–59

```
58 Вызывает Complete()
```

<a id="sym-328387"></a>

## UPreLoginAsyncManager::GetStateGraphName

Plugins/Experimental/StateGraph/Source/StateGraphManager/Public/PreLoginAsyncManager.h, строка 79 · function

```
FName UPreLoginAsyncManager::GetStateGraphName() const
```

AST · строки 79–82

```
81 Возвращает UE::PreLoginAsync::Name::StateGraph
```

<a id="sym-328388"></a>

## UPreLoginAsyncManager::InitializeStateGraph

Plugins/Experimental/StateGraph/Source/StateGraphManager/Public/PreLoginAsyncManager.h, строка 89 · prototype

```
UE_API void UPreLoginAsyncManager::InitializeStateGraph(UE::FStateGraph & StateGraph,const FString & Options,const FString & Address,const FUniqueNetIdRepl & UniqueId,const AGameModeBase::FOnPreLoginCompleteDelegate & OnComplete)
```

[Разбор связанной реализации](symbols-0329.md#sym-328371)

Комментарий исходника

```
Add the state graph to the map of running requests, detecting and removing conflicts if needed. This also creates the options node from the original
PreLoginAsync options. This isn't part of a Create() override so the OnComplete delegate can use the created state graph if needed.
```

<a id="sym-328389"></a>

## UPreLoginAsyncManager::CompleteLogin

Plugins/Experimental/StateGraph/Source/StateGraphManager/Public/PreLoginAsyncManager.h, строка 95 · prototype

```
UE_API void UPreLoginAsyncManager::CompleteLogin(UE::FStateGraph & StateGraph,const FString & Error)
```

[Разбор связанной реализации](symbols-0329.md#sym-328374)

Комментарий исходника

```
Call the OnComplete delegate to finish the PreLoginAsync call and remove the state graph from the map of running requests. As long as no references
are kept to the shared pointer, this will free the state graph and all nodes. The state graph should no longer be used after this is called.
```

<a id="sym-328390"></a>

## URegisterServerManager::GetStateGraphName

Plugins/Experimental/StateGraph/Source/StateGraphManager/Public/RegisterServerManager.h, строка 26 · function

```
FName URegisterServerManager::GetStateGraphName() const
```

AST · строки 26–29

```
28 Возвращает UE::RegisterServer::Name::StateGraph
```

<a id="sym-328391"></a>

## URestartServerManager::GetStateGraphName

Plugins/Experimental/StateGraph/Source/StateGraphManager/Public/RestartServerManager.h, строка 26 · function

```
FName URestartServerManager::GetStateGraphName() const
```

AST · строки 26–29

```
28 Возвращает UE::RestartServer::Name::StateGraph
```

<a id="sym-328392"></a>

## UE::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/StateGraph/Source/StateGraphManager/Public/StateGraphManager.h, строка 22 · prototype

```
UE::DECLARE_DELEGATE_RetVal_OneParam(bool,FStateGraphManagerCreateDelegate,UE::FStateGraph &)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FStateGraphManagerCreateDelegate,UE::FStateGraph &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-328393"></a>

## UE::FStateGraphManager::~FStateGraphManager

Plugins/Experimental/StateGraph/Source/StateGraphManager/Public/StateGraphManager.h, строка 27 · prototype

```
UE_API UE::FStateGraphManager::~FStateGraphManager()
```

[Разбор связанной реализации](symbols-0329.md#sym-328376)

<a id="sym-328394"></a>

## UE::FStateGraphManager::GetStateGraphName

Plugins/Experimental/StateGraph/Source/StateGraphManager/Public/StateGraphManager.h, строка 28 · prototype

```
FName UE::FStateGraphManager::GetStateGraphName() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-328395"></a>

## UE::FStateGraphManager::AddCreateDelegate

Plugins/Experimental/StateGraph/Source/StateGraphManager/Public/StateGraphManager.h, строка 31 · prototype

```
UE_API void UE::FStateGraphManager::AddCreateDelegate(const FStateGraphManagerCreateDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0329.md#sym-328377)

Комментарий исходника

```
Add a delegate to be called when creating a new state graph instance. These are called in the order they were added.
```

<a id="sym-328396"></a>

## UE::FStateGraphManager::Create

Plugins/Experimental/StateGraph/Source/StateGraphManager/Public/StateGraphManager.h, строка 34 · prototype

```
UE_API UE::FStateGraphPtr UE::FStateGraphManager::Create(const FString & ContextName=FString ())
```

[Разбор связанной реализации](symbols-0329.md#sym-328378)

Комментарий исходника

```
Create an untracked state graph instance.
```

<a id="sym-328397"></a>

## UE::FStateGraphManagerTracked::~FStateGraphManagerTracked

Plugins/Experimental/StateGraph/Source/StateGraphManager/Public/StateGraphManager.h, строка 44 · prototype

```
UE_API UE::FStateGraphManagerTracked::~FStateGraphManagerTracked()
```

[Разбор связанной реализации](symbols-0329.md#sym-328379)

<a id="sym-328398"></a>

## UE::FStateGraphManagerTracked::Create

Plugins/Experimental/StateGraph/Source/StateGraphManager/Public/StateGraphManager.h, строка 47 · prototype

```
UE_API UE::FStateGraphPtr UE::FStateGraphManagerTracked::Create(const FString & ContextName=FString ())
```

[Разбор связанной реализации](symbols-0329.md#sym-328380)

Комментарий исходника

```
Create a tracked state graph instance by ContextName. Only one instance per context is allowed, so the context should be a unique ID representing that instance.
```

<a id="sym-328399"></a>

## UE::FStateGraphManagerTracked::Find

Plugins/Experimental/StateGraph/Source/StateGraphManager/Public/StateGraphManager.h, строка 50 · prototype

```
UE_API UE::FStateGraphPtr UE::FStateGraphManagerTracked::Find(const FString & ContextName=FString ()) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328381)

Комментарий исходника

```
Find a tracked state graph instance by ContextName.
```

<a id="sym-328400"></a>

## UE::FStateGraphManagerTracked::Remove

Plugins/Experimental/StateGraph/Source/StateGraphManager/Public/StateGraphManager.h, строка 53 · prototype

```
UE_API void UE::FStateGraphManagerTracked::Remove(const FString & ContextName=FString ())
```

[Разбор связанной реализации](symbols-0329.md#sym-328382)

Комментарий исходника

```
Remove a tracked state graph instance by ContextName, if one exists.
```

<a id="sym-328401"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/StructUtils/Source/StructUtils/Private/StructUtilsModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,StructUtils)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-328402"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/StructUtils/Source/StructUtilsEngine/Private/StructUtilsEngineModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,StructUtilsEngine)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-328403"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogSubmitToolEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-328404"></a>

## __anonedbe75570102

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.cpp, строка 23 · function

```
__anonedbe75570102(const TArray<FString>& Args)
```

Лямбда AST · строки 23–49

```
23 Захват лямбды — []
24 Объявляет — USubmitToolEditorSettings* Settings = GetMutableDefault<USubmitToolEditorSettings>();
26 Если (!Args.IsEmpty())
28   Если (!Args[0].IsEmpty())
30     Записывает в Settings->SubmitToolPath значение Args[0]
33   Если (Args.Num() >= 2 && !Args[1].IsEmpty())
35     Записывает в Settings->SubmitToolArguments значение Args[1]
38   Если (Args.Num() >= 3)
40     Записывает в Settings->bForceSubmitTool значение Args[2].ToBool()
44 Записывает в Settings->bSubmitToolEnabled значение true
45 Если (!GIsBuildMachine && !IsRunningCommandlet())
47   Вызывает FSubmitToolEditorModule::Get().RegisterSubmitOverrideDelegate(Settings)
```

<a id="sym-328405"></a>

## __anonedbe75570202

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.cpp, строка 56 · function

```
__anonedbe75570202()
```

Лямбда AST · строки 56–63

```
56 Захват лямбды — []
57 Объявляет — USubmitToolEditorSettings* Settings = GetMutableDefault<USubmitToolEditorSettings>();
58 Записывает в Settings->bSubmitToolEnabled значение false
59 Если (!GIsBuildMachine && !IsRunningCommandlet())
61   Вызывает FSubmitToolEditorModule::Get().UnregisterSubmitOverrideDelegate()
```

<a id="sym-328406"></a>

## FSubmitToolEditorModule::StartupModule

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.cpp, строка 66 · function

```
void FSubmitToolEditorModule::StartupModule()
```

AST · строки 66–73

```
68 Объявляет — const USubmitToolEditorSettings* Settings = GetDefault<USubmitToolEditorSettings>();
69 Если (Settings->bSubmitToolEnabled && !GIsBuildMachine && !IsRunningCommandlet())
71   Вызывает RegisterSubmitOverrideDelegate(Settings)
```

<a id="sym-328407"></a>

## FSubmitToolEditorModule::ShutdownModule

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.cpp, строка 75 · function

```
void FSubmitToolEditorModule::ShutdownModule()
```

Передаёт управление UnregisterSubmitOverrideDelegate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает UnregisterSubmitOverrideDelegate()
```

<a id="sym-328408"></a>

## FSubmitToolEditorModule::RegisterSubmitOverrideDelegate

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.cpp, строка 80 · function

```
void FSubmitToolEditorModule::RegisterSubmitOverrideDelegate(const USubmitToolEditorSettings * InSettings)
```

AST · строки 80–103

```
82 Объявляет — ISourceControlWindowsModule& SourceControlWindowsModule = ISourceControlWindowsModule::Get();
83 Если (!SourceControlWindowsModule.SubmitOverrideDelegate.IsBound())
85   Вызывает UE_LOGF(LogSubmitToolEditor, Display, "Registering SubmitTool to handle submissions from the editor")
87   Если (InSettings->SubmitToolPath.IsEmpty())
89     Вызывает UE_LOGF(LogSubmitToolEditor, Error, "Submit Tool path is empty: '%ls'", *InSettings->SubmitToolPath)
90     Завершает вызов без значения
93   Если (InSettings->SubmitToolArguments.IsEmpty())
95     Вызывает UE_LOGF(LogSubmitToolEditor, Error, "Submit Tool Args are empty: '%ls'", *InSettings->SubmitToolArguments)
96     Завершает вызов без значения
99   Вызывает UE_LOGF(LogSubmitToolEditor, Display, "Registering Submit Tool with Path:'%ls' and Args: '%ls'", *InSettings->SubmitToolPath, *InSettings->SubmitToolArguments)
100   Вызывает ISourceControlWindowsModule::Get().CanSubmitOverrideDelegate.BindRaw(this, &FSubmitToolEditorModule::OnCanSubmitToolOverrideCallback)
101   Вызывает ISourceControlWindowsModule::Get().SubmitOverrideDelegate.BindRaw(this, &FSubmitToolEditorModule::OnSubmitToolOverrideCallback)
```

<a id="sym-328409"></a>

## FSubmitToolEditorModule::UnregisterSubmitOverrideDelegate

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.cpp, строка 105 · function

```
void FSubmitToolEditorModule::UnregisterSubmitOverrideDelegate()
```

AST · строки 105–114

```
107 Объявляет — ISourceControlWindowsModule* SourceControlModule = ISourceControlWindowsModule::TryGet();
109 Если (SourceControlModule != nullptr && SourceControlModule->SubmitOverrideDelegate.IsBound())
111   Вызывает UE_LOGF(LogSubmitToolEditor, Display, "Unregistering Submit Tool.")
112   Вызывает SourceControlModule->SubmitOverrideDelegate.Unbind()
```

<a id="sym-328410"></a>

## FSubmitToolEditorModule::OnCanSubmitToolOverrideCallback

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.cpp, строка 116 · function

```
FSubmitOverrideReply FSubmitToolEditorModule::OnCanSubmitToolOverrideCallback(const SSubmitOverrideParameters & InParameters,FText * ErrorMessageOut)
```

AST · строки 116–119

```
118 Возвращает IsPerforceProvider() ? FSubmitOverrideReply::Handled : FSubmitOverrideReply::ProviderNotSupported
```

<a id="sym-328411"></a>

## FSubmitToolEditorModule::OnSubmitToolOverrideCallback

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.cpp, строка 121 · function

```
FSubmitOverrideReply FSubmitToolEditorModule::OnSubmitToolOverrideCallback(const SSubmitOverrideParameters & InParameters)
```

AST · строки 121–190

```
123 Если (!IsPerforceProvider())
125   Возвращает FSubmitOverrideReply::ProviderNotSupported
128 Объявляет — const USubmitToolEditorSettings* Settings = GetDefault<USubmitToolEditorSettings>();
129 Объявляет — FString NormalizedPath(Settings->SubmitToolPath);
130 Вызывает FPaths::MakePlatformFilename(NormalizedPath)
132 Объявляет — FString Platform(FGenericPlatformMisc::GetUBTPlatform());
134 Записывает в NormalizedPath значение NormalizedPath.Replace(TEXT("$(Platform)"), *Platform)
136 Ветка препроцессора — #if PLATFORM_WINDOWS
137   Объявляет — const FString LocalAppData = FPlatformMisc::GetEnvironmentVariable(TEXT("LOCALAPPDATA"));
138   Ветка препроцессора — #elif PLATFORM_MAC
139     Объявляет — const FString LocalAppData = FPlatformMisc::GetEnvironmentVariable(TEXT("HOME"));
140     Ветка препроцессора — #elif PLATFORM_LINUX
141       Объявляет — const FString LocalAppData = FPaths::Combine(FPlatformMisc::GetEnvironmentVariable(TEXT("HOME")), TEXT(".local"), TEXT("share"));
142       Ветка препроцессора — #else
143         Операция — static_assert(false);
146 Записывает в NormalizedPath значение NormalizedPath.Replace(TEXT("$(LocalAppData)"), *LocalAppData)
148 Если (Platform.Equals(TEXT("Win64")))
150   Если (!NormalizedPath.EndsWith(TEXT(".exe"), ESearchCase::IgnoreCase))
152     Обновляет NormalizedPath операцией += с TEXT(".exe")
156 Если (Platform.Equals(TEXT("Mac")) || Platform.Equals(TEXT("Linux")))
158   Если (NormalizedPath.EndsWith(TEXT(".exe"), ESearchCase::IgnoreCase))
160     Записывает в NormalizedPath значение NormalizedPath.Replace(TEXT(".exe"), TEXT(""), ESearchCase::IgnoreCase)
164 Если (!FPaths::FileExists(NormalizedPath) && !FPaths::DirectoryExists(NormalizedPath))
166   Вызывает UE_LOGF(LogSubmitToolEditor, Error, "The path is invalid: file does not exist - '%ls'", *NormalizedPath)
167   Возвращает Settings->bForceSubmitTool ? FSubmitOverrideReply::Error : FSubmitOverrideReply::ProviderNotSupported
170 Если (!FPaths::FileExists(NormalizedPath) && !FPaths::DirectoryExists(NormalizedPath))
172   Вызывает UE_LOGF(LogSubmitToolEditor, Error, "The path is invalid: file does not exist - '%ls'", *NormalizedPath)
173   Возвращает Settings->bForceSubmitTool ? FSubmitOverrideReply::Error : FSubmitOverrideReply::ProviderNotSupported
176 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
178 Если (InParameters.ToSubmit.HasSubtype<FString>())
180   Возвращает InvokeSubmitTool(SourceControlProvider, NormalizedPath, Settings->SubmitToolArguments, InParameters.Description, InParameters.ToSubmit.GetSubtype<FString>())
183 Если (InParameters.ToSubmit.HasSubtype<TArray<FString>>())
185   Возвращает InvokeSubmitTool(SourceControlProvider, NormalizedPath, Settings->SubmitToolArguments, InParameters.Description, InParameters.ToSubmit.GetSubtype<TArray<FString>>())
188 Вызывает UE_LOGF(LogSubmitToolEditor, Error, "The parameter is invalid: it does not contains and identifier nor a list of files")
189 Возвращает FSubmitOverrideReply::Error
```

<a id="sym-328412"></a>

## FSubmitToolEditorModule::InvokeSubmitTool

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.cpp, строка 192 · function

```
FSubmitOverrideReply FSubmitToolEditorModule::InvokeSubmitTool(ISourceControlProvider & InProvider,const FString & InPath,const FString & InArgs,const FString & InDescription,const FString & InIdentifier)
```

AST · строки 192–229

```
194 Если (InIdentifier.IsEmpty())
196   Вызывает UE_LOGF(LogSubmitToolEditor, Error, "Identifier was empty.")
197   Возвращает FSubmitOverrideReply::Error
200 Объявляет — FString Args(InArgs);
201 Объявляет — FString Description(InDescription);
203 Объявляет — const USubmitToolEditorSettings* Settings = GetDefault<USubmitToolEditorSettings>();
204 Если (Settings->bEnforceDataValidation)
206   Объявляет — TArray<FText> ValidationMessages;
208   Объявляет — bool bValidChangelist = GetChangelistValidationResult(InProvider, InIdentifier, ValidationMessages);
210   Записывает в Description значение UpdateValidationTag(Description, bValidChangelist)
212   Если (!bValidChangelist)
214     Вызывает SaveChangelistDescription(InProvider, Description, InIdentifier)
215     Возвращает FSubmitOverrideReply::Handled
218   Вызывает UpdateOptionalValidationArgs(Settings, ValidationMessages, Args)
219   Вызывает UpdateOptionalValidationTags(Settings, ValidationMessages, Description)
222 Объявляет — FString Identifier;
223 Если (EditChangelistDescription(InProvider, Description, InIdentifier, Identifier))
225   Возвращает InvokeSubmitTool(InProvider, InPath, Args, Identifier)
228 Возвращает FSubmitOverrideReply::Error
```

<a id="sym-328413"></a>

## FSubmitToolEditorModule::InvokeSubmitTool

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.cpp, строка 231 · function

```
FSubmitOverrideReply FSubmitToolEditorModule::InvokeSubmitTool(ISourceControlProvider & InProvider,const FString & InPath,const FString & InArgs,const FString & InDescription,const TArray<FString> & InFiles)
```

AST · строки 231–240

```
233 Объявляет — FString Identifier;
234 Если (CreateChangelist(InProvider, InDescription, InFiles, Identifier))
236   Возвращает InvokeSubmitTool(InProvider, InPath, InArgs, InDescription, Identifier)
239 Возвращает FSubmitOverrideReply::Error
```

<a id="sym-328414"></a>

## FSubmitToolEditorModule::InvokeSubmitTool

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.cpp, строка 242 · function

```
FSubmitOverrideReply FSubmitToolEditorModule::InvokeSubmitTool(ISourceControlProvider & InProvider,const FString & InPath,const FString & InArgs,const FString & InIdentifier)
```

AST · строки 242–274

```
244 Если (InIdentifier.IsEmpty())
246   Возвращает FSubmitOverrideReply::Error
249 Объявляет — FString Port, User, Client, WorkspacePath;
250 Если (!GetPerforceParameter(InProvider, Port, User, Client, WorkspacePath))
252   Возвращает FSubmitOverrideReply::Error
255 Объявляет — FString SubstitutedArgs = InArgs .Replace(TEXT("$(Port)"), *Port) .Replace(TEXT("$(User)"), *User) .Replace(TEXT("$(Client)"), *Client) .Replace(TEXT("$(Changelist)"), *InIdentifier) .Replace(TEXT("$(RootDir)"), *WorkspacePath);
262 Вызывает UE_LOGF(LogSubmitToolEditor, Display, "Invoking submit tool: '%ls %ls'", *InPath, *SubstitutedArgs)
263 Записывает в SubmitToolProcHandle значение FPlatformProcess::CreateProc(*InPath, *SubstitutedArgs, true, false, false, nullptr, 0, nullptr, nullptr, nullptr)
265 Если (!SubmitToolProcHandle.IsValid())
267   Вызывает UE_LOGF(LogSubmitToolEditor, Error, "Submit Tool could not be launched.")
268   Возвращает FSubmitOverrideReply::Error
271 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FSubmitToolEditorModule::Tick))
273 Возвращает FSubmitOverrideReply::Handled
```

<a id="sym-328415"></a>

## FSubmitToolEditorModule::IsPerforceProvider

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.cpp, строка 276 · function

```
bool FSubmitToolEditorModule::IsPerforceProvider() const
```

AST · строки 276–287

```
278 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
280 Если (SourceControlProvider.GetName() == TEXT("Perforce"))
282   Возвращает true
285 Вызывает UE_LOGF(LogSubmitToolEditor, Warning, "Current Provider is not supported for Submit Tool: '%ls', Using the regular editor source control flow", *SourceControlProvider.GetName().ToString())
286 Возвращает false
```

<a id="sym-328416"></a>

## FSubmitToolEditorModule::GetPerforceParameter

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.cpp, строка 289 · function

```
bool FSubmitToolEditorModule::GetPerforceParameter(ISourceControlProvider & InProvider,FString & OutPort,FString & OutUser,FString & OutClient,FString & OutWorkspacePath)
```

AST · строки 289–327

```
291 Объявляет — TMap<ISourceControlProvider::EStatus, FString> Status = InProvider.GetStatus();
293 Объявляет — FString* Port = Status.Find(ISourceControlProvider::EStatus::Port);
294 Если (Port == nullptr || Port->IsEmpty())
296   Вызывает UE_LOGF(LogSubmitToolEditor, Error, "Could not get a Port from ISourceControlProvider's status")
297   Возвращает false
300 Объявляет — FString* User = Status.Find(ISourceControlProvider::EStatus::User);
301 Если (User == nullptr || User->IsEmpty())
303   Вызывает UE_LOGF(LogSubmitToolEditor, Error, "Could not get a User from ISourceControlProvider's status")
304   Возвращает false
307 Объявляет — FString* Client = Status.Find(ISourceControlProvider::EStatus::Client);
308 Если (Client == nullptr || Client->IsEmpty())
310   Вызывает UE_LOGF(LogSubmitToolEditor, Error, "Could not get a Client from ISourceControlProvider's status")
311   Возвращает false
314 Объявляет — FString* WorkspaceRoot = Status.Find(ISourceControlProvider::EStatus::WorkspacePath);
315 Если (WorkspaceRoot == nullptr || WorkspaceRoot->IsEmpty())
317   Вызывает UE_LOGF(LogSubmitToolEditor, Error, "Could not get a the Workspace Path ISourceControlProvider's status")
318   Возвращает false
321 Записывает в OutPort значение *Port
322 Записывает в OutUser значение *User
323 Записывает в OutClient значение *Client
324 Записывает в OutWorkspacePath значение *WorkspaceRoot
326 Возвращает true
```

<a id="sym-328417"></a>

## FSubmitToolEditorModule::EditChangelistDescription

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.cpp, строка 329 · function

```
bool FSubmitToolEditorModule::EditChangelistDescription(ISourceControlProvider & InProvider,const FString & InNewChangelistDescription,const FString & InIdentifier,FString & OutIdentifier)
```

AST · строки 329–385

```
332 Записывает в OutIdentifier значение InIdentifier
334 Объявляет — TArray<FSourceControlChangelistRef> Changelists = InProvider.GetChangelists(EStateCacheUsage::Use);
335 Объявляет — FSourceControlChangelistStatePtr ChangeListState;
336 Перебор — for (const FSourceControlChangelistRef& Changelist : Changelists)
338   Если (Changelist->GetIdentifier().Equals(InIdentifier))
340     Записывает в ChangeListState значение InProvider.GetState(Changelist, EStateCacheUsage::Use)
341     Выходит из ближайшего цикла или switch — break;
345 Если (!ChangeListState.IsValid())
347   Вызывает UE_LOGF(LogSubmitToolEditor, Warning, "Could not find changelist '%ls'.", *InIdentifier)
348   Возвращает false
351 Если (ChangeListState->SupportsPersistentDescription())
353   Объявляет — TSharedRef<FEditChangelist> EditChangelistOperation = ISourceControlOperation::Create<FEditChangelist>();
354   Вызывает EditChangelistOperation->SetDescription(FText::FromString(InNewChangelistDescription))
356   Объявляет — ECommandResult::Type EditCLResult = InProvider.Execute(EditChangelistOperation, ChangeListState->GetChangelist(), EConcurrency::Synchronous);
358   Если (EditCLResult != ECommandResult::Succeeded)
360     Вызывает UE_LOGF(LogSubmitToolEditor, Warning, "Could not edit changelist '%ls''s description, this is not critical and shall not prevent running the submit tool.", *InIdentifier)
363   Возвращает true
366 Иначе
368   Объявляет — TArray<FString> FilesToMove;
369   Вызывает Algo::Transform(ChangeListState->GetFilesStates(), FilesToMove, [](const TSharedRef<ISourceControlState>& FileState) { return FileState->GetFilename(); })
371   Объявляет — TSharedRef<FNewChangelist> NewChangelistOperation = ISourceControlOperation::Create<FNewChangelist>();
373   Вызывает NewChangelistOperation->SetDescription(FText::FromString(InNewChangelistDescription))
374   Объявляет — ECommandResult::Type NewCLResult = InProvider.Execute(NewChangelistOperation, FilesToMove, EConcurrency::Synchronous);
376   Если (NewCLResult != ECommandResult::Succeeded)
378     Вызывает UE_LOGF(LogSubmitToolEditor, Warning, "Could not edit changelist '%ls''s description, this is not critical and shall not prevent running the submit tool.", *InIdentifier)
381   Объявляет — const FSourceControlChangelistPtr& NewChangeList = NewChangelistOperation->GetNewChangelist();
382   Записывает в OutIdentifier значение NewChangeList->GetIdentifier()
383   Возвращает true
```

<a id="sym-328418"></a>

## FSubmitToolEditorModule::EditChangelistDescription::__anonedbe75570302

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.cpp, строка 369 · function

```
FSubmitToolEditorModule::EditChangelistDescription::__anonedbe75570302(const TSharedRef<ISourceControlState>& FileState)
```

Лямбда AST · строки 369–369

```
369 Захват лямбды — []
369 Возвращает FileState->GetFilename()
```

<a id="sym-328419"></a>

## FSubmitToolEditorModule::SaveChangelistDescription

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.cpp, строка 387 · function

```
void FSubmitToolEditorModule::SaveChangelistDescription(ISourceControlProvider & InProvider,const FString & InNewChangelistDescription,const FString & InIdentifier)
```

AST · строки 387–422

```
389 Объявляет — TArray<FSourceControlChangelistRef> Changelists = InProvider.GetChangelists(EStateCacheUsage::Use);
390 Объявляет — FSourceControlChangelistStatePtr ChangeListState;
391 Перебор — for (const FSourceControlChangelistRef& Changelist : Changelists)
393   Если (Changelist->GetIdentifier().Equals(InIdentifier))
395     Записывает в ChangeListState значение InProvider.GetState(Changelist, EStateCacheUsage::Use)
396     Выходит из ближайшего цикла или switch — break;
400 Если (!ChangeListState.IsValid())
402   Вызывает UE_LOGF(LogSubmitToolEditor, Warning, "Could not find changelist '%ls'.", *InIdentifier)
403   Завершает вызов без значения
406 Если (ChangeListState->SupportsPersistentDescription())
408   Объявляет — TSharedRef<FEditChangelist> EditChangelistOperation = ISourceControlOperation::Create<FEditChangelist>();
409   Вызывает EditChangelistOperation->SetDescription(FText::FromString(InNewChangelistDescription))
411   Объявляет — ECommandResult::Type EditCLResult = InProvider.Execute(EditChangelistOperation, ChangeListState->GetChangelist(), EConcurrency::Synchronous);
413   Если (EditCLResult != ECommandResult::Succeeded)
415     Вызывает UE_LOGF(LogSubmitToolEditor, Warning, "Could not edit changelist '%ls''s description, this is not critical and shall not prevent running the submit tool.", *InIdentifier)
418 Иначе
```

<a id="sym-328420"></a>

## FSubmitToolEditorModule::CreateChangelist

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.cpp, строка 424 · function

```
bool FSubmitToolEditorModule::CreateChangelist(ISourceControlProvider & InProvider,const FString & InNewChangelistDescription,const TArray<FString> & InFiles,FString & OutIdentifier)
```

AST · строки 424–447

```
426 Объявляет — TSharedRef<FNewChangelist> NewChangelistOperation = ISourceControlOperation::Create<FNewChangelist>();
427 Вызывает NewChangelistOperation->SetDescription(FText::FromString(InNewChangelistDescription))
429 Объявляет — ECommandResult::Type CreateCLResult = InProvider.Execute(NewChangelistOperation, InFiles, EConcurrency::Synchronous);
431 Выбор ветви — switch (CreateCLResult)
433   Ветка ECommandResult::Type::Succeeded
435     Объявляет — FSourceControlChangelistPtr NewChangeList = NewChangelistOperation->GetNewChangelist();
436     Записывает в OutIdentifier значение NewChangeList->GetIdentifier()
437     Возвращает true
439   Ветка ECommandResult::Type::Failed
440   Ветка ECommandResult::Type::Cancelled
441   Ветка default
442     Вызывает UE_LOGF(LogSubmitToolEditor, Error, "Could not create changelist.")
443     Выходит из ближайшего цикла или switch — break;
446 Возвращает false
```

<a id="sym-328421"></a>

## FSubmitToolEditorModule::GetChangelistValidationResult

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.cpp, строка 449 · function

```
bool FSubmitToolEditorModule::GetChangelistValidationResult(ISourceControlProvider & InProvider,const FString & InIdentifier,TArray<FText> & OutValidationMessages)
```

AST · строки 449–483

```
451 Если (InIdentifier.IsEmpty())
453   Возвращает true
456 Объявляет — TArray<FSourceControlChangelistRef> Changelists = InProvider.GetChangelists(EStateCacheUsage::Use);
457 Объявляет — TSharedPtr<FSourceControlChangelistPtr> ChangelistToProcess = nullptr;
458 Перебор — for (const FSourceControlChangelistRef& Changelist : Changelists)
460   Если (Changelist->GetIdentifier().Equals(InIdentifier))
462     Записывает в ChangelistToProcess значение MakeShared<FSourceControlChangelistPtr>(Changelist)
463     Выходит из ближайшего цикла или switch — break;
466 Если (ChangelistToProcess.IsValid())
468   Объявляет — FSourceControlPreSubmitChangelistValidationExDelegate ValidationDelegate = ISourceControlModule::Get().GetRegisteredPreSubmitChangelistValidationEx();
470   Объявляет — FSourceControlValidationDelegateResult ValidationResult;
472   Вызывает ValidationDelegate.ExecuteIfBound(*(ChangelistToProcess), ValidationResult)
474   Записывает в OutValidationMessages значение MoveTemp(ValidationResult.AllMessages)
475   Возвращает (ValidationResult.Result == EDataValidationResult::Valid)
477 Иначе
479   Вызывает UE_LOGF(LogSubmitToolEditor, Warning, "Could not find changelist '%ls'.", *InIdentifier)
482 Возвращает false
```

<a id="sym-328422"></a>

## FSubmitToolEditorModule::UpdateValidationTag

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.cpp, строка 485 · function

```
FString FSubmitToolEditorModule::UpdateValidationTag(const FString & InDescription,bool bIsvalid)
```

AST · строки 485–512

```
487 Если (USourceControlPreferences::IsValidationTagEnabled())
489   Объявляет — const FText ValidationTag = LOCTEXT("ValidationTag", "#changelist validated");
490   Объявляет — const FString ValidationTagStr = ValidationTag.ToString();
492   Если (!bIsvalid)
494     Возвращает InDescription.Replace(*ValidationTagStr, TEXT(""), ESearchCase::IgnoreCase)
496   Иначе
498     Если (InDescription.Find(ValidationTagStr, ESearchCase::IgnoreCase) == INDEX_NONE)
500       Объявляет — FStringOutputDevice Str;
502       Вызывает Str.SetAutoEmitLineTerminator(true)
503       Вызывает Str.Log(InDescription)
504       Вызывает Str.Log(ValidationTagStr)
506       Возвращает Str
511 Возвращает InDescription
```

<a id="sym-328423"></a>

## FSubmitToolEditorModule::UpdateOptionalValidationArgs

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.cpp, строка 514 · function

```
void FSubmitToolEditorModule::UpdateOptionalValidationArgs(USubmitToolEditorSettings const * InSettings,TArrayView<FText> InValidationMessages,FString & InOutArgs)
```

AST · строки 514–530

```
516 Перебор — for (FSubmitToolArgumentTrigger const& Trigger : InSettings->OptionalArgumentTriggers)
518   Объявляет — TSharedPtr<FRegexPattern> Pattern = MakeShared<FRegexPattern>(Trigger.RegExMessage, ERegexPatternFlags::CaseInsensitive);
520   Перебор — for (FText const& Message : InValidationMessages)
522     Объявляет — FRegexMatcher Regex = FRegexMatcher(*Pattern, Message.ToString());
523     Если (Regex.FindNext())
525       Вызывает InOutArgs.Appendf(TEXT(" %s"), *Trigger.SubmitToolArgument)
526       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-328424"></a>

## FSubmitToolEditorModule::UpdateOptionalValidationTags

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.cpp, строка 532 · function

```
void FSubmitToolEditorModule::UpdateOptionalValidationTags(USubmitToolEditorSettings const * InSettings,TArrayView<FText> InValidationMessages,FString & InOutDescription)
```

AST · строки 532–595

```
534 Если (InSettings->ChangelistTagTriggers.Num() == 0)
536   Завершает вызов без значения
539 Объявляет — TArray<FString> Lines;
540 Вызывает InOutDescription.ParseIntoArrayLines(Lines, /*bCullEmpty*/false)
542 Перебор — for (FSubmitToolChangelistTagTrigger const& Trigger : InSettings->ChangelistTagTriggers)
545   Объявляет — TSharedPtr<FRegexPattern> Pattern = MakeShared<FRegexPattern>(Trigger.RegExMessage, ERegexPatternFlags::CaseInsensitive);
547   Объявляет — FString TagLine;
548   Цикл — for (int32 MessageIndex = InValidationMessages.Num() - 1; MessageIndex >= 0; --MessageIndex)
550     Объявляет — const FString Message = InValidationMessages[MessageIndex].ToString();
551     Объявляет — FRegexMatcher Regex = FRegexMatcher(*Pattern, Message);
552     Если (Regex.FindNext())
554       Объявляет — const FString TagValue = Regex.GetCaptureGroup(1);
555       Если (!TagValue.IsEmpty())
557         Записывает в TagLine значение FString::Printf(TEXT("#%s %s"), *Trigger.SubmitToolTag, *TagValue)
558         Выходит из ближайшего цикла или switch — break;
564   Объявляет — const FString TagLineStart = TEXT("#") + Trigger.SubmitToolTag;
566   Цикл — for (int32 LineIndex = Lines.Num() - 1; LineIndex >= 0 ; --LineIndex)
568     Если (!Lines[LineIndex].StartsWith(TagLineStart, ESearchCase::IgnoreCase))
570       Переходит к следующей итерации — continue;
573     Если (TagLine.IsEmpty())
576       Вызывает Lines.RemoveAt(LineIndex)
578     Иначе
581       Записывает в Lines[LineIndex] значение MoveTemp(TagLine)
583       Вызывает TagLine.Reset()
587   Если (!TagLine.IsEmpty())
590     Вызывает Lines.Add(TagLine)
594 Записывает в InOutDescription значение FString::Join(Lines, LINE_TERMINATOR)
```

<a id="sym-328425"></a>

## FSubmitToolEditorModule::Tick

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.cpp, строка 597 · function

```
bool FSubmitToolEditorModule::Tick(float InDeltaTime)
```

AST · строки 597–616

```
599 Если (!FPlatformProcess::IsProcRunning(SubmitToolProcHandle))
601   Объявляет — ISourceControlProvider& InProvider = ISourceControlModule::Get().GetProvider();
604   Объявляет — TArray<FSourceControlChangelistRef> Cls = InProvider.GetChangelists(EStateCacheUsage::ForceUpdate);
606   Объявляет — TSharedRef<FUpdatePendingChangelistsStatus, ESPMode::ThreadSafe> UpdatePendingChangelistsOperation = ISourceControlOperation::Create<FUpdatePendingChangelistsStatus>();
607   Вызывает UpdatePendingChangelistsOperation->SetUpdateAllChangelists(true)
608   Вызывает UpdatePendingChangelistsOperation->SetUpdateFilesStates(true)
609   Вызывает UpdatePendingChangelistsOperation->SetUpdateShelvedFilesStates(true)
611   Вызывает InProvider.Execute(UpdatePendingChangelistsOperation, EConcurrency::Asynchronous)
612   Возвращает false
615 Возвращает true
```

<a id="sym-328426"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSubmitToolEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-328427"></a>

## FSubmitToolEditorModule::Get

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.h, строка 23 · function

```
FSubmitToolEditorModule & FSubmitToolEditorModule::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::LoadModuleChecked<FSubmitToolEditorModule>("SubmitToolEditor")
```

<a id="sym-328428"></a>

## FSubmitToolEditorModule::StartupModule

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.h, строка 29 · prototype

```
void FSubmitToolEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0329.md#sym-328406)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-328429"></a>

## FSubmitToolEditorModule::ShutdownModule

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.h, строка 30 · prototype

```
void FSubmitToolEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0329.md#sym-328407)

<a id="sym-328430"></a>

## FSubmitToolEditorModule::RegisterSubmitOverrideDelegate

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.h, строка 32 · prototype

```
void FSubmitToolEditorModule::RegisterSubmitOverrideDelegate(const USubmitToolEditorSettings * InSettings)
```

[Разбор связанной реализации](symbols-0329.md#sym-328408)

<a id="sym-328431"></a>

## FSubmitToolEditorModule::UnregisterSubmitOverrideDelegate

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.h, строка 33 · prototype

```
void FSubmitToolEditorModule::UnregisterSubmitOverrideDelegate()
```

[Разбор связанной реализации](symbols-0329.md#sym-328409)

<a id="sym-328432"></a>

## FSubmitToolEditorModule::OnCanSubmitToolOverrideCallback

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.h, строка 37 · prototype

```
FSubmitOverrideReply FSubmitToolEditorModule::OnCanSubmitToolOverrideCallback(const SSubmitOverrideParameters & InParameters,FText * ErrorMessageOut)
```

[Разбор связанной реализации](symbols-0329.md#sym-328410)

<a id="sym-328433"></a>

## FSubmitToolEditorModule::OnSubmitToolOverrideCallback

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.h, строка 38 · prototype

```
FSubmitOverrideReply FSubmitToolEditorModule::OnSubmitToolOverrideCallback(const SSubmitOverrideParameters & InParameters)
```

[Разбор связанной реализации](symbols-0329.md#sym-328411)

<a id="sym-328434"></a>

## FSubmitToolEditorModule::InvokeSubmitTool

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.h, строка 39 · prototype

```
FSubmitOverrideReply FSubmitToolEditorModule::InvokeSubmitTool(ISourceControlProvider & InProvider,const FString & InPath,const FString & InArgs,const FString & InDescription,const FString & InIdentifier)
```

[Разбор связанной реализации](symbols-0329.md#sym-328412)

<a id="sym-328435"></a>

## FSubmitToolEditorModule::InvokeSubmitTool

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.h, строка 40 · prototype

```
FSubmitOverrideReply FSubmitToolEditorModule::InvokeSubmitTool(ISourceControlProvider & InProvider,const FString & InPath,const FString & InArgs,const FString & InDescription,const TArray<FString> & InFiles)
```

[Разбор связанной реализации](symbols-0329.md#sym-328413)

<a id="sym-328436"></a>

## FSubmitToolEditorModule::InvokeSubmitTool

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.h, строка 41 · prototype

```
FSubmitOverrideReply FSubmitToolEditorModule::InvokeSubmitTool(ISourceControlProvider & InProvider,const FString & InPath,const FString & InArgs,const FString & InIdentifier)
```

[Разбор связанной реализации](symbols-0329.md#sym-328414)

<a id="sym-328437"></a>

## FSubmitToolEditorModule::IsPerforceProvider

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.h, строка 43 · prototype

```
bool FSubmitToolEditorModule::IsPerforceProvider() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328415)

<a id="sym-328438"></a>

## FSubmitToolEditorModule::GetPerforceParameter

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.h, строка 44 · prototype

```
bool FSubmitToolEditorModule::GetPerforceParameter(ISourceControlProvider & InProvider,FString & OutPort,FString & OutUser,FString & OutClient,FString & OutWorkspacePath)
```

[Разбор связанной реализации](symbols-0329.md#sym-328416)

<a id="sym-328439"></a>

## FSubmitToolEditorModule::EditChangelistDescription

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.h, строка 45 · prototype

```
bool FSubmitToolEditorModule::EditChangelistDescription(ISourceControlProvider & InProvider,const FString & InNewChangelistDescription,const FString & InIdentifier,FString & OutIdentifier)
```

[Разбор связанной реализации](symbols-0329.md#sym-328417)

<a id="sym-328440"></a>

## FSubmitToolEditorModule::SaveChangelistDescription

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.h, строка 46 · prototype

```
void FSubmitToolEditorModule::SaveChangelistDescription(ISourceControlProvider & InProvider,const FString & InNewChangelistDescription,const FString & InIdentifier)
```

[Разбор связанной реализации](symbols-0329.md#sym-328419)

<a id="sym-328441"></a>

## FSubmitToolEditorModule::CreateChangelist

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.h, строка 47 · prototype

```
bool FSubmitToolEditorModule::CreateChangelist(ISourceControlProvider & InProvider,const FString & InNewChangelistDescription,const TArray<FString> & InFiles,FString & OutIdentifier)
```

[Разбор связанной реализации](symbols-0329.md#sym-328420)

<a id="sym-328442"></a>

## FSubmitToolEditorModule::GetChangelistValidationResult

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.h, строка 48 · prototype

```
bool FSubmitToolEditorModule::GetChangelistValidationResult(ISourceControlProvider & InProvider,const FString & InIdentifier,TArray<FText> & OutValidationMessages)
```

[Разбор связанной реализации](symbols-0329.md#sym-328421)

<a id="sym-328443"></a>

## FSubmitToolEditorModule::UpdateValidationTag

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.h, строка 49 · prototype

```
FString FSubmitToolEditorModule::UpdateValidationTag(const FString & InDescription,bool bIsvalid)
```

[Разбор связанной реализации](symbols-0329.md#sym-328422)

<a id="sym-328444"></a>

## FSubmitToolEditorModule::UpdateOptionalValidationArgs

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.h, строка 50 · prototype

```
void FSubmitToolEditorModule::UpdateOptionalValidationArgs(USubmitToolEditorSettings const * InSettings,TArrayView<FText> InValidationMessages,FString & InOutArgs)
```

[Разбор связанной реализации](symbols-0329.md#sym-328423)

<a id="sym-328445"></a>

## FSubmitToolEditorModule::UpdateOptionalValidationTags

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.h, строка 51 · prototype

```
void FSubmitToolEditorModule::UpdateOptionalValidationTags(USubmitToolEditorSettings const * InSettings,TArrayView<FText> InValidationMessages,FString & InOutDescription)
```

[Разбор связанной реализации](symbols-0329.md#sym-328424)

<a id="sym-328446"></a>

## FSubmitToolEditorModule::Tick

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditor.h, строка 53 · prototype

```
bool FSubmitToolEditorModule::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0329.md#sym-328425)

<a id="sym-328447"></a>

## USubmitToolEditorSettings::USubmitToolEditorSettings

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditorSettings.cpp, строка 9 · function

```
USubmitToolEditorSettings::USubmitToolEditorSettings()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-328448"></a>

## USubmitToolEditorSettings::PostEditChangeProperty

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditorSettings.cpp, строка 13 · function

```
void USubmitToolEditorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 13–27

```
15 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
17 Если (bSubmitToolEnabled && GIsBuildMachine == false && IsRunningCommandlet() == false)
19   Вызывает FSubmitToolEditorModule::Get().RegisterSubmitOverrideDelegate(this)
21 Иначе
23   Вызывает FSubmitToolEditorModule::Get().UnregisterSubmitOverrideDelegate()
26 Вызывает SaveConfig()
```

<a id="sym-328449"></a>

## USubmitToolEditorSettings::GetCategoryName

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditorSettings.cpp, строка 29 · function

```
FName USubmitToolEditorSettings::GetCategoryName() const
```

Возвращает результат FName с аргументами "Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает FName("Editor")
```

<a id="sym-328450"></a>

## FSubmitToolChangelistTagTrigger::GENERATED_USTRUCT_BODY

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditorSettings.h, строка 15 · prototype

```
FSubmitToolChangelistTagTrigger::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-328451"></a>

## FSubmitToolArgumentTrigger::GENERATED_USTRUCT_BODY

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditorSettings.h, строка 28 · prototype

```
FSubmitToolArgumentTrigger::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-328452"></a>

## USubmitToolEditorSettings::USubmitToolEditorSettings

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditorSettings.h, строка 44 · prototype

```
USubmitToolEditorSettings::USubmitToolEditorSettings()
```

[Разбор связанной реализации](symbols-0329.md#sym-328447)

<a id="sym-328453"></a>

## USubmitToolEditorSettings::PostEditChangeProperty

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditorSettings.h, строка 45 · prototype

```
void USubmitToolEditorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0329.md#sym-328448)

<a id="sym-328454"></a>

## USubmitToolEditorSettings::GetCategoryName

Plugins/Experimental/SubmitToolEditor/Source/SubmitToolEditor/Private/SubmitToolEditorSettings.h, строка 46 · prototype

```
FName USubmitToolEditorSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328449)

<a id="sym-328455"></a>

## UE::Subsonic::Core::ISubsonicEventRegistry::Get

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/ISubsonicEventRegistry.cpp, строка 9 · function

```
ISubsonicEventRegistry * UE::Subsonic::Core::ISubsonicEventRegistry::Get()
```

Возвращает результат Instance.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает Instance.Get()
```

<a id="sym-328456"></a>

## UE::Subsonic::Core::ISubsonicEventRegistry::GetChecked

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/ISubsonicEventRegistry.cpp, строка 14 · function

```
ISubsonicEventRegistry & UE::Subsonic::Core::ISubsonicEventRegistry::GetChecked()
```

Границы Ctags · строки 14–18

```
16 Вызывает checkf(Instance.IsValid(), TEXT("No subsystem event registry initialized (invalid access)"))
17 Возвращает *Instance.Get()
```

<a id="sym-328457"></a>

## UE::Subsonic::Core::ISubsonicEventRegistry::Initialize

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/ISubsonicEventRegistry.cpp, строка 20 · function

```
void UE::Subsonic::Core::ISubsonicEventRegistry::Initialize(TUniquePtr<ISubsonicEventRegistry> && InRegistry)
```

AST · строки 20–24

```
22 Вызывает checkf(!Instance.IsValid(), TEXT("Cannot reinitialize Subsonic Event Registry (Initialize has been called more than once prior to deinitialization"))
23 Записывает в Instance значение MoveTemp(InRegistry)
```

<a id="sym-328458"></a>

## UE::Subsonic::Core::ISubsonicEventRegistry::Deinitialize

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/ISubsonicEventRegistry.cpp, строка 26 · function

```
void UE::Subsonic::Core::ISubsonicEventRegistry::Deinitialize()
```

AST · строки 26–30

```
28 Вызывает checkf(Instance.IsValid(), TEXT("Cannot Deinitialize Subsonic Event Registry (Never initialized or Deinitialize has been called more than once"))
29 Вызывает Instance.Reset()
```

<a id="sym-328459"></a>

## UE::Subsonic::Core::BindingUtils::ArePropertiesBindingCompatible

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicBindingUtils.cpp, строка 18 · function

```
bool UE::Subsonic::Core::BindingUtils::ArePropertiesBindingCompatible(const FProperty * FromBag,const FProperty * ToAction)
```

AST · строки 18–31

```
20 Вызывает check(FromBag)
21 Вызывает check(ToAction)
23 Если (ToAction->SameType(FromBag))
25   Возвращает true
27 Объявляет — const FObjectPropertyBase* ActionObj = CastField<FObjectPropertyBase>(ToAction);
28 Объявляет — const FObjectPropertyBase* BagObj = CastField<FObjectPropertyBase>(FromBag);
30 Возвращает ActionObj && BagObj && BagObj->PropertyClass->IsChildOf(ActionObj->PropertyClass)
```

<a id="sym-328460"></a>

## UE::Subsonic::Core::BindingUtils::FindStaleBindings

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicBindingUtils.cpp, строка 34 · function

```
FStaleBindingsMap UE::Subsonic::Core::BindingUtils::FindStaleBindings(const FSubsonicEventCollectionDefinition & Definition,const FCollectionHandle & ParentHandle)
```

AST · строки 34–91

```
37 Объявляет — FStaleBindingsMap StaleBindings;
39 Перебор — for (const TPair<FGameplayTag, FSubsonicEvent>& EventPair : Definition.GetEvents())
41   Объявляет — const FSubsonicEvent& Event = EventPair.Value;
42   Объявляет — const FEventHandle EventHandle = { .Collection = ParentHandle, .EventName = EventPair.Key.GetTagName() };
44   Объявляет — int32 ActionIndex = 0;
45   Перебор — for (const FSubsonicEventActionDefinition& ActionDef : Event.GetActionCollection())
47     Объявляет — const FActionHandle ActionHandle = { .Event = EventHandle, .Index = ActionIndex++ };
48     Объявляет — const TInstancedStruct<FSubsonicEventActionBase>& Action = ActionDef.GetAction();
49     Объявляет — const FSubsonicEventActionBase* ActionBase = Action.GetPtr();
50     Объявляет — const UScriptStruct* ActionStructType = Action.GetScriptStruct();
51     Если (!ActionBase || !ActionStructType)
53       Переходит к следующей итерации — continue;
56     Перебор — for (const TPair<FName, FSubsonicEventActionBoundProperties>& BindingPair : ActionBase->GetBindings())
58       Объявляет — const FName& ParamName = BindingPair.Key;
59       Объявляет — const FPropertyBagPropertyDesc* BagDesc = nullptr;
60       Если (const UPropertyBag* EventBag = Event.GetParameters().GetPropertyBagStruct())
62         Записывает в BagDesc значение EventBag->FindPropertyDescByName(ParamName)
64       Если (!BagDesc)
66         Если (const UPropertyBag* CollBag = Definition.GetParameters().GetPropertyBagStruct())
68           Записывает в BagDesc значение CollBag->FindPropertyDescByName(ParamName)
72       Объявляет — const bool bNoParamFound = !BagDesc || !BagDesc->CachedProperty;
73       Перебор — for (const FName& BoundPropName : BindingPair.Value.Properties)
75         Если (!bNoParamFound)
77           Объявляет — const FProperty* ActionProp = ActionStructType->FindPropertyByName(BoundPropName);
78           Если (ActionProp && BagDesc->CachedProperty && ArePropertiesBindingCompatible(BagDesc->CachedProperty, ActionProp))
80             Переходит к следующей итерации — continue;
84         Вызывает StaleBindings.FindOrAdd(ParamName).Add(FStalePropertyHandle { .Action = ActionHandle, .Property = BoundPropName })
90 Возвращает StaleBindings
```

<a id="sym-328461"></a>

## UE::Subsonic::Core::BindingUtils::FindRenameCandidate

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicBindingUtils.cpp, строка 93 · function

```
FName UE::Subsonic::Core::BindingUtils::FindRenameCandidate(const FSubsonicEventCollectionDefinition & Definition,FName OldParamName,const TArray<FStalePropertyHandle> & StaleEntries)
```

AST · строки 93–188

```
96 Объявляет — TArray<const FProperty*> StaleActionProps;
97 Перебор — for (const FStalePropertyHandle& Entry : StaleEntries)
99   Если (const FSubsonicEventActionDefinition* ActionDef = Definition.FindAction(Entry.Action))
101     Если (const UScriptStruct* ActionStruct = ActionDef->GetAction().GetScriptStruct())
103       Если (const FProperty* ActionProp = ActionStruct->FindPropertyByName(Entry.Property))
105         Вызывает StaleActionProps.AddUnique(ActionProp)
111 Если (StaleActionProps.IsEmpty())
113   Возвращает NAME_None
118 Объявляет — TSet<FName> ExistingBoundParams;
119 Перебор — for (const TPair<FGameplayTag, FSubsonicEvent>& EventPair : Definition.GetEvents())
121   Перебор — for (const FSubsonicEventActionDefinition& ActionDef : EventPair.Value.GetActionCollection())
123     Если (const FSubsonicEventActionBase* ActionBase = ActionDef.GetAction().GetPtr())
125       Перебор — for (const TPair<FName, FSubsonicEventActionBoundProperties>& BindingPair : ActionBase->GetBindings())
127         Вызывает ExistingBoundParams.Add(BindingPair.Key)
138 Объявляет — auto FindCandidateInBag = [&](const UPropertyBag* Bag) { const FName* BagCandidate = nullptr; if (Bag) { for (const FPropertyBagPropertyDesc& Desc : Bag->GetPropertyDescs()) { if (Desc.Name != OldParamName && !ExistingBoundParams.Contains(Desc.Name) && Desc.CachedProperty) { const bool bAllCompatible = Algo::AllOf(StaleActionProps, [&Desc](const FProperty* ActionProp) { return ArePropertiesBindingCompatible(Desc.CachedProperty, ActionProp); }); if (bAllCompatible) { if (!BagCandidate || *BagCandidate == Desc.Name) { BagCandidate = &Desc.Name; } else { // Ambiguous within this bag BagCandidate = nullptr; break; } } } } } return BagCandidate; };
174 Если (const FName* Result = FindCandidateInBag(Definition.GetParameters().GetPropertyBagStruct()))
176   Возвращает *Result
179 Перебор — for (const TPair<FGameplayTag, FSubsonicEvent>& EventPair : Definition.GetEvents())
181   Если (const FName* Result = FindCandidateInBag(EventPair.Value.GetParameters().GetPropertyBagStruct()))
183     Возвращает *Result
187 Возвращает NAME_None
```

<a id="sym-328462"></a>

## UE::Subsonic::Core::BindingUtils::FindRenameCandidate::__anon877190730102

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicBindingUtils.cpp, строка 139 · function

```
UE::Subsonic::Core::BindingUtils::FindRenameCandidate::__anon877190730102(const UPropertyBag* Bag)
```

Лямбда AST · строки 139–170

```
138 Захват лямбды — [&]
140 Объявляет — const FName* BagCandidate = nullptr;
142 Если (Bag)
144   Перебор — for (const FPropertyBagPropertyDesc& Desc : Bag->GetPropertyDescs())
146     Если (Desc.Name != OldParamName && !ExistingBoundParams.Contains(Desc.Name) && Desc.CachedProperty)
148       Объявляет — const bool bAllCompatible = Algo::AllOf(StaleActionProps, [&Desc](const FProperty* ActionProp) { return ArePropertiesBindingCompatible(Desc.CachedProperty, ActionProp); });
153       Если (bAllCompatible)
155         Если (!BagCandidate || *BagCandidate == Desc.Name)
157           Записывает в BagCandidate значение &Desc.Name
159         Иначе
162           Записывает в BagCandidate значение nullptr
163           Выходит из ближайшего цикла или switch — break;
169 Возвращает BagCandidate
```

<a id="sym-328463"></a>

## UE::Subsonic::Core::BindingUtils::FindRenameCandidate::__anon877190730102::__anon877190730202

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicBindingUtils.cpp, строка 149 · function

```
UE::Subsonic::Core::BindingUtils::FindRenameCandidate::__anon877190730102::__anon877190730202(const FProperty* ActionProp)
```

Лямбда AST · строки 149–151

```
148 Захват лямбды — [&Desc]
150 Возвращает ArePropertiesBindingCompatible(Desc.CachedProperty, ActionProp)
```

<a id="sym-328464"></a>

## UE::Subsonic::Core::BindingUtils::PromptForStaleBindings

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicBindingUtils.cpp, строка 191 · function

```
void UE::Subsonic::Core::BindingUtils::PromptForStaleBindings(const FSubsonicEventCollectionDefinition & Definition,const FStaleBindingsMap & StaleBindings,EStaleBindingResponse & OutResponse)
```

AST · строки 191–272

```
193 Ветка препроцессора — #if WITH_EDITORONLY_DATA
195   Объявляет — TMap<FName, FName> RenameMap;
196   Перебор — for (const TPair<FName, TArray<FStalePropertyHandle>>& Pair : StaleBindings)
198     Объявляет — const FName Candidate = FindRenameCandidate(Definition, Pair.Key, Pair.Value);
199     Если (!Candidate.IsNone())
201       Вызывает RenameMap.Add(Pair.Key, Candidate)
205   Объявляет — const bool bCanRebind = RenameMap.Num() == StaleBindings.Num();
207   Если (bCanRebind)
210     Объявляет — TArray<FText> RenameTexts;
211     Перебор — for (const TPair<FName, FName>& Pair : RenameMap)
214       Вызывает RenameTexts.Add(FText::Format(LOCTEXT("RenameMapping", "{0} \u2192 {1}"), FText::FromName(Pair.Key), FText::FromName(Pair.Value)))
217     Объявляет — const FText RenameList = FText::Join(FText::FromString(TEXT("\r\n\t* ")), RenameTexts);
219     Объявляет — const FText Title = LOCTEXT("StaleBindingRename_Title", "Parameter Renamed");
220     Объявляет — const FText Message = FText::Format( LOCTEXT("StaleBindingRenameWarning", "The following parameter(s) have been renamed:\r\n\t{0}\r\n" "- Update affected action property bindings to the new name? (Yes)\r\n" "- Remove the stale bindings? (No)\r\n" "- Cancel the parameter rename? (Cancel)"), RenameList);
228     Объявляет — const EAppReturnType::Type Result = FMessageDialog::Open(EAppMsgType::YesNoCancel, Message, Title);
229     Выбор ветви — switch (Result)
231       Ветка EAppReturnType::Yes
233         Записывает в OutResponse значение EStaleBindingResponse::Rebind
235         Выходит из ближайшего цикла или switch — break;
237       Ветка EAppReturnType::No
239         Записывает в OutResponse значение EStaleBindingResponse::RemoveBindings
241         Выходит из ближайшего цикла или switch — break;
243       Ветка EAppReturnType::Cancel
244       Ветка default
246         Записывает в OutResponse значение EStaleBindingResponse::Revert
248         Выходит из ближайшего цикла или switch — break;
251   Иначе
254     Объявляет — TArray<FText> ParamTexts;
255     Вызывает Algo::Transform(StaleBindings, ParamTexts, [](const TPair<FName, TArray<FStalePropertyHandle>>& Pair) { return FText::FromName(Pair.Key); })
256     Объявляет — const FText ParamList = FText::Join(FText::FromString(TEXT("\r\n\t* ")), ParamTexts);
258     Объявляет — const FText Title = LOCTEXT("StaleBindingWarning_Title", "Binding Removal Required");
259     Объявляет — const FText Message = FText::Format( LOCTEXT("StaleBindingWarning", "The following parameter(s) have property bindings that are no longer valid " "due to removal or type/name change:\r\n\t{0}\r\n\r\n" "Would you like to remove the affected bindings (Yes) or revert the parameter change (No)?"), ParamList);
266     Объявляет — const EAppReturnType::Type Result = FMessageDialog::Open(EAppMsgType::YesNo, Message, Title);
267     Записывает в OutResponse значение Result == EAppReturnType::No ? EStaleBindingResponse::Revert : EStaleBindingResponse::RemoveBindings
```

<a id="sym-328465"></a>

## UE::Subsonic::Core::BindingUtils::PromptForStaleBindings::__anon877190730302

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicBindingUtils.cpp, строка 255 · function

```
UE::Subsonic::Core::BindingUtils::PromptForStaleBindings::__anon877190730302(const TPair<FName, TArray<FStalePropertyHandle>>& Pair)
```

Лямбда AST · строки 255–255

```
255 Захват лямбды — []
255 Возвращает FText::FromName(Pair.Key)
```

<a id="sym-328466"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicCoreModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogSubsonic)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-328467"></a>

## UE::Subsonic::Core::FSubsonicEventActionBase::GetBindings

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 35 · function

```
const TMap<FName,FSubsonicEventActionBoundProperties> & UE::Subsonic::Core::FSubsonicEventActionBase::GetBindings() const
```

Границы Ctags · строки 35–38

```
37 Возвращает Bindings
```

<a id="sym-328468"></a>

## UE::Subsonic::Core::FSubsonicEventActionBase::GetBindingsParameterName

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 40 · function

```
FName UE::Subsonic::Core::FSubsonicEventActionBase::GetBindingsParameterName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FSubsonicEventActionBase, Bindings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает GET_MEMBER_NAME_CHECKED(FSubsonicEventActionBase, Bindings)
```

<a id="sym-328469"></a>

## UE::Subsonic::Core::FSubsonicEventActionBase::GenerateDefaultBaseIdentifier

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 45 · function

```
FName UE::Subsonic::Core::FSubsonicEventActionBase::GenerateDefaultBaseIdentifier(const FEventHandle & OwnerHandle)
```

AST · строки 45–63

```
47 Объявляет — const bool bIsPlayEvent = OwnerHandle.EventName == TAG_SubsonicCore_Event_Play.GetTag().GetTagName();
48 Объявляет — const bool bIsStopEvent = OwnerHandle.EventName == TAG_SubsonicCore_Event_Stop.GetTag().GetTagName();
49 Объявляет — FName DefaultName = bIsPlayEvent || bIsStopEvent || OwnerHandle.EventName.IsNone() ? OwnerHandle.Collection.CollectionName : OwnerHandle.EventName;
52 Объявляет — TArray<FString> Tokens;
53 Вызывает DefaultName.ToString().ParseIntoArray(Tokens, TEXT("/"))
54 Если (!Tokens.IsEmpty())
56   Объявляет — const FString Last = MoveTemp(Tokens.Last());
57   Вызывает Last.ParseIntoArray(Tokens, TEXT("."))
58   Записывает в DefaultName значение Tokens.IsEmpty() ? *Last : *Tokens.Last()
62 Возвращает DefaultName
```

<a id="sym-328470"></a>

## UE::Subsonic::Core::FSubsonicEventActionBase::InitializeDefaultActionName

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 65 · function

```
void UE::Subsonic::Core::FSubsonicEventActionBase::InitializeDefaultActionName(TInstancedStruct<FSubsonicEventActionBase> & ActionConfig,const FEventHandle & OwnerHandle)
```

AST · строки 65–72

```
67 Если (FSubsonicEventActionBase* Action = ActionConfig.GetMutablePtr())
69   Объявляет — const FName BaseName = GenerateDefaultBaseIdentifier(OwnerHandle);
70   Вызывает Action->InitializeDefaultName(ActionConfig.GetScriptStruct(), BaseName)
```

<a id="sym-328471"></a>

## UE::Subsonic::Core::FSubsonicEventActionBase::InitializeDefaultName

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 74 · function

```
void UE::Subsonic::Core::FSubsonicEventActionBase::InitializeDefaultName(const UScriptStruct * ActionStruct,FName BaseName)
```

AST · строки 74–98

```
76 Если (!ActionStruct)
78   Завершает вызов без значения
81 Объявляет — static const FLazyName Name("Name");
82 Цикл — for (TFieldIterator<FProperty> PropIt(ActionStruct); PropIt; ++PropIt)
84   Если (PropIt->GetOwnerStruct() != ActionStruct)
86     Выходит из ближайшего цикла или switch — break;
89   Если (PropIt->GetFName() == Name)
91     Если (FNameProperty* NameProp = CastField<FNameProperty>(*PropIt))
93       Вызывает NameProp->SetPropertyValue_InContainer(this, BaseName)
95     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-328472"></a>

## UE::Subsonic::Core::FSubsonicEventActionBase::GetDisplayInfo

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 100 · function

```
FText UE::Subsonic::Core::FSubsonicEventActionBase::GetDisplayInfo() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает FText()
```

<a id="sym-328473"></a>

## UE::Subsonic::Core::FSubsonicEventActionBase::GetBoundParameterForProperty

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 105 · function

```
FName UE::Subsonic::Core::FSubsonicEventActionBase::GetBoundParameterForProperty(FName PropertyName) const
```

AST · строки 105–117

```
107 Ветка препроцессора — #if WITH_EDITORONLY_DATA
108   Перебор — for (const TPair<FName, FSubsonicEventActionBoundProperties>& Pair : Bindings)
110     Если (Pair.Value.Properties.Contains(PropertyName))
112       Возвращает Pair.Key
116 Возвращает NAME_None
```

<a id="sym-328474"></a>

## UE::Subsonic::Core::FSubsonicEventActionBase::AddPropertyBinding

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 119 · function

```
void UE::Subsonic::Core::FSubsonicEventActionBase::AddPropertyBinding(FName ParameterName,FName PropertyName)
```

AST · строки 119–125

```
121 Ветка препроцессора — #if WITH_EDITORONLY_DATA
122   Вызывает RemovePropertyBinding(PropertyName)
123   Вызывает Bindings.FindOrAdd(ParameterName).Properties.AddUnique(PropertyName)
```

<a id="sym-328475"></a>

## UE::Subsonic::Core::FSubsonicEventActionBase::RemoveAllPropertyBindingsToParameter

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 127 · function

```
bool UE::Subsonic::Core::FSubsonicEventActionBase::RemoveAllPropertyBindingsToParameter(FName ParameterName)
```

AST · строки 127–130

```
129 Возвращает Bindings.Remove(ParameterName) > 0
```

<a id="sym-328476"></a>

## UE::Subsonic::Core::FSubsonicEventActionBase::RemovePropertyBinding

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 132 · function

```
void UE::Subsonic::Core::FSubsonicEventActionBase::RemovePropertyBinding(FName PropertyName)
```

AST · строки 132–150

```
134 Ветка препроцессора — #if WITH_EDITORONLY_DATA
135   Объявляет — TArray<FName> ToRemove;
136   Перебор — for (TPair<FName, FSubsonicEventActionBoundProperties>& Pair : Bindings)
138     Вызывает Pair.Value.Properties.Remove(PropertyName)
139     Если (Pair.Value.Properties.IsEmpty())
141       Вызывает ToRemove.Add(Pair.Key)
145   Перебор — for (FName Name : ToRemove)
147     Вызывает Bindings.Remove(Name)
```

<a id="sym-328477"></a>

## UE::Subsonic::Core::FSubsonicEventActionDefinition::GetAction

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 153 · function

```
const TInstancedStruct<FSubsonicEventActionBase> & UE::Subsonic::Core::FSubsonicEventActionDefinition::GetAction() const
```

Границы Ctags · строки 153–156

```
155 Возвращает Action
```

<a id="sym-328478"></a>

## UE::Subsonic::Core::FSubsonicEventActionDefinition::SetAction

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 159 · function

```
void UE::Subsonic::Core::FSubsonicEventActionDefinition::SetAction(TInstancedStruct<FSubsonicEventActionBase> NewAction)
```

AST · строки 159–162

```
161 Записывает в Action значение MoveTemp(NewAction)
```

<a id="sym-328479"></a>

## UE::Subsonic::Core::FSubsonicEventActionDefinition::GetMutableActionBase

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 164 · function

```
FSubsonicEventActionBase * UE::Subsonic::Core::FSubsonicEventActionDefinition::GetMutableActionBase()
```

Возвращает результат Action.GetMutablePtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает Action.GetMutablePtr()
```

<a id="sym-328480"></a>

## UE::Subsonic::Core::FSubsonicEvent::GetParameters

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 171 · function

```
const FInstancedPropertyBag & UE::Subsonic::Core::FSubsonicEvent::GetParameters() const
```

Границы Ctags · строки 171–174

```
173 Возвращает Parameters
```

<a id="sym-328481"></a>

## UE::Subsonic::Core::FSubsonicEvent::BindParameter

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 178 · function

```
void UE::Subsonic::Core::FSubsonicEvent::BindParameter(const FInstancedPropertyBag & InSourceParameters,FName ParamName)
```

AST · строки 178–253

```
180 Объявляет — const FInstancedPropertyBag* EffectiveBag = nullptr;
181 Объявляет — auto GetPropertyBagDesc = [&ParamName](const FInstancedPropertyBag& Bag) { const FPropertyBagPropertyDesc* Desc = nullptr; if (const UPropertyBag* BagStruct = Bag.GetPropertyBagStruct()) { Desc = BagStruct->FindPropertyDescByName(ParamName); } return Desc; };
192 Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = GetPropertyBagDesc(Parameters);
193 Если (PropertyDesc)
195   Записывает в EffectiveBag значение &Parameters
197 Иначе
199   Записывает в PropertyDesc значение GetPropertyBagDesc(InSourceParameters)
200   Записывает в EffectiveBag значение &InSourceParameters
203 Если (!PropertyDesc || !PropertyDesc->CachedProperty)
205   Завершает вызов без значения
208 Вызывает check(EffectiveBag)
209 Объявляет — const FConstStructView BagView = EffectiveBag->GetValue();
211 Перебор — for (FSubsonicEventActionDefinition& ActionDefinition : ActionCollection)
213   Объявляет — const UScriptStruct* ActionStructType = ActionDefinition.Action.GetScriptStruct();
214   Объявляет — FSubsonicEventActionBase* ActionPtr = ActionDefinition.Action.GetMutablePtr();
215   Если (!ActionPtr || !ActionStructType)
217     Переходит к следующей итерации — continue;
225   Цикл — for (TFieldIterator<FProperty> PropIt(ActionStructType); PropIt; ++PropIt)
227     Объявляет — FProperty* ActionProp = *PropIt;
228     Если (ActionProp->HasMetaData("NoBinding"))
230       Переходит к следующей итерации — continue;
234     Если (!BindingUtils::ArePropertiesBindingCompatible(PropertyDesc->CachedProperty, ActionProp))
236       Переходит к следующей итерации — continue;
240     Объявляет — const FName BoundParam = ActionPtr->GetBoundParameterForProperty(ActionProp->GetFName());
241     Если (BoundParam != ParamName)
243       Переходит к следующей итерации — continue;
246     Если (const void* SrcPtr = PropertyDesc->CachedProperty->ContainerPtrToValuePtr<const void>(BagView.GetMemory()); ensure(SrcPtr))
248       Объявляет — void* DstPtr = ActionProp->ContainerPtrToValuePtr<void>(ActionPtr);
249       Вызывает ActionProp->CopyCompleteValue(DstPtr, SrcPtr)
```

<a id="sym-328482"></a>

## UE::Subsonic::Core::FSubsonicEvent::BindParameter::__anon4a72f7150102

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 182 · function

```
UE::Subsonic::Core::FSubsonicEvent::BindParameter::__anon4a72f7150102(const FInstancedPropertyBag& Bag)
```

Лямбда AST · строки 182–190

```
181 Захват лямбды — [&ParamName]
183 Объявляет — const FPropertyBagPropertyDesc* Desc = nullptr;
184 Если (const UPropertyBag* BagStruct = Bag.GetPropertyBagStruct())
186   Записывает в Desc значение BagStruct->FindPropertyDescByName(ParamName)
189 Возвращает Desc
```

<a id="sym-328483"></a>

## UE::Subsonic::Core::FSubsonicEvent::UnbindParameter

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 255 · function

```
void UE::Subsonic::Core::FSubsonicEvent::UnbindParameter(FName ParamName)
```

AST · строки 255–264

```
257 Перебор — for (FSubsonicEventActionDefinition& ActionDefinition : ActionCollection)
259   Если (FSubsonicEventActionBase* ActionPtr = ActionDefinition.Action.GetMutablePtr())
261     Вызывает ActionPtr->RemoveAllPropertyBindingsToParameter(ParamName)
```

<a id="sym-328484"></a>

## UE::Subsonic::Core::FSubsonicEvent::Execute

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 267 · function

```
void UE::Subsonic::Core::FSubsonicEvent::Execute(const FSubsonicExecutor & InExecutor,const FEventHandle & InHandle) const
```

AST · строки 267–287

```
269 Вызывает checkf(InExecutor.GetCollection() && InExecutor.GetCollection()->GetCollectionId() == InHandle.Collection.CollectionId, TEXT("Invalid execution context: executor Collection must be valid and Id must match that of the given event handle"))
272 Объявляет — FActionHandle ActionHandle { .Event = InHandle };
273 Цикл — for (int32 Index = 0; Index < ActionCollection.Num(); ++Index)
275   Записывает в ActionHandle.Index значение Index
277   Объявляет — TConstStructView<FSubsonicEventActionBase> Action = ActionCollection[Index].Action;
278   Если (const FSubsonicEventActionBase* ActionPtr = Action.GetPtr())
280     Вызывает ActionPtr->Execute(InExecutor, ActionHandle)
282   Иначе
284     Вызывает UE_LOGF(LogSubsonic, Warning, "Action not specified: Skipping action at '%ls'", *ActionHandle.ToString())
```

<a id="sym-328485"></a>

## UE::Subsonic::Core::FSubsonicEvent::GetActionCollection

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 289 · function

```
const TArray<FSubsonicEventActionDefinition> & UE::Subsonic::Core::FSubsonicEvent::GetActionCollection() const
```

Границы Ctags · строки 289–292

```
291 Возвращает ActionCollection
```

<a id="sym-328486"></a>

## UE::Subsonic::Core::FSubsonicEvent::GetActionCollectionPropertyName

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 295 · function

```
FName UE::Subsonic::Core::FSubsonicEvent::GetActionCollectionPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FSubsonicEvent, ActionCollection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает GET_MEMBER_NAME_CHECKED(FSubsonicEvent, ActionCollection)
```

<a id="sym-328487"></a>

## UE::Subsonic::Core::FSubsonicEvent::GetParametersPropertyName

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 300 · function

```
FName UE::Subsonic::Core::FSubsonicEvent::GetParametersPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FSubsonicEvent, Parameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает GET_MEMBER_NAME_CHECKED(FSubsonicEvent, Parameters)
```

<a id="sym-328488"></a>

## UE::Subsonic::Core::FSubsonicEvent::GetAutoAudition

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 307 · function

```
bool UE::Subsonic::Core::FSubsonicEvent::GetAutoAudition() const
```

AST · строки 307–310

```
309 Возвращает bAutoAudition
```

<a id="sym-328489"></a>

## UE::Subsonic::Core::FSubsonicEvent::GetIsPublic

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 313 · function

```
bool UE::Subsonic::Core::FSubsonicEvent::GetIsPublic() const
```

AST · строки 313–316

```
315 Возвращает bIsPublic
```

<a id="sym-328490"></a>

## UE::Subsonic::Core::FSubsonicEvent::GetMutableActionCollection

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 319 · function

```
TArray<FSubsonicEventActionDefinition> & UE::Subsonic::Core::FSubsonicEvent::GetMutableActionCollection()
```

Границы Ctags · строки 319–322

```
321 Возвращает ActionCollection
```

<a id="sym-328491"></a>

## UE::Subsonic::Core::FSubsonicEvent::SetAutoAudition

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 324 · function

```
void UE::Subsonic::Core::FSubsonicEvent::SetAutoAudition(bool bInAutoAudition)
```

Выполняет присваивание bAutoAudition из bInAutoAudition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 324–327

```
326 Записывает в bAutoAudition значение bInAutoAudition
```

<a id="sym-328492"></a>

## UE::Subsonic::Core::FSubsonicEvent::SetIsPublic

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 329 · function

```
void UE::Subsonic::Core::FSubsonicEvent::SetIsPublic(bool bInIsPublic)
```

Выполняет присваивание bIsPublic из bInIsPublic. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 329–332

```
331 Записывает в bIsPublic значение bInIsPublic
```

<a id="sym-328493"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FSubsonicEventCollectionDefinition

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 335 · function

```
UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FSubsonicEventCollectionDefinition(FSubsonicEventCollectionDefinition && InOther)
```

AST · строки 335–355

```
337 Если (this != &InOther)
339   Вызывает Unregister()
341   Записывает в CollectionId значение InOther.CollectionId
342   Записывает в InOther.CollectionId значение GetInvalidId()
344   Записывает в DeviceId значение InOther.DeviceId
345   Записывает в InOther.DeviceId значение INDEX_NONE
347   Записывает в Events значение MoveTemp(InOther.Events)
348   Вызывает InOther.Events.Reset()
350   Ветка препроцессора — #if WITH_EDITORONLY_DATA
351     Записывает в Parameters значение MoveTemp(InOther.Parameters)
352     Вызывает InOther.Parameters.Reset()
```

<a id="sym-328494"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::operator =

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 357 · function

```
FSubsonicEventCollectionDefinition & UE::Subsonic::Core::FSubsonicEventCollectionDefinition::operator =(FSubsonicEventCollectionDefinition && InOther)
```

Границы Ctags · строки 357–379

```
359 Если (&InOther != this)
361   Вызывает Unregister()
363   Записывает в CollectionId значение InOther.CollectionId
364   Записывает в InOther.CollectionId значение GetInvalidId()
366   Записывает в DeviceId значение InOther.DeviceId
367   Записывает в InOther.DeviceId значение INDEX_NONE
369   Записывает в Events значение MoveTemp(InOther.Events)
370   Вызывает InOther.Events.Reset()
372   Ветка препроцессора — #if WITH_EDITORONLY_DATA
373     Записывает в Parameters значение MoveTemp(InOther.Parameters)
374     Вызывает InOther.Parameters.Reset()
378 Возвращает *this
```

<a id="sym-328495"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::AssignId

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 381 · function

```
void UE::Subsonic::Core::FSubsonicEventCollectionDefinition::AssignId()
```

AST · строки 381–385

```
383 Объявляет — static uint32 MaxId = CollectionPrivate::InvalidId;
384 Записывает в CollectionId значение ++MaxId
```

<a id="sym-328496"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::AddAction

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 388 · function

```
FSubsonicEventActionDefinition * UE::Subsonic::Core::FSubsonicEventCollectionDefinition::AddAction(const FEventHandle & InHandle,int32 InsertIndex)
```

AST · строки 388–402

```
390 Если (FSubsonicEvent* Event = FindMutableEvent(InHandle))
392   Объявляет — TArray<FSubsonicEventActionDefinition>& ActionCollection = Event->GetMutableActionCollection();
393   Если (!ActionCollection.IsValidIndex(InsertIndex))
395     Возвращает &ActionCollection.AddDefaulted_GetRef()
398   Возвращает &ActionCollection.InsertDefaulted_GetRef(InsertIndex)
401 Возвращает nullptr
```

<a id="sym-328497"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::AddEvent

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 404 · function

```
FSubsonicEvent * UE::Subsonic::Core::FSubsonicEventCollectionDefinition::AddEvent(const FGameplayTag & InTag,FSubsonicEvent NewEvent)
```

AST · строки 404–412

```
406 Если (ContainsEvent(InTag))
408   Возвращает nullptr
411 Возвращает &Events.Add(InTag, MoveTemp(NewEvent))
```

<a id="sym-328498"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::BindAllParameters

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 414 · function

```
void UE::Subsonic::Core::FSubsonicEventCollectionDefinition::BindAllParameters()
```

AST · строки 414–441

```
416 Если (const UPropertyBag* BagStruct = Parameters.GetPropertyBagStruct())
418   Перебор — for (const FPropertyBagPropertyDesc& Desc : BagStruct->GetPropertyDescs())
420     Вызывает BindParameter(Desc.Name)
425 Перебор — for (TPair<FGameplayTag, FSubsonicEvent>& Pair : Events)
427   Объявляет — const UPropertyBag* EventBagStruct = Pair.Value.Parameters.GetPropertyBagStruct();
428   Если (!EventBagStruct)
430     Переходит к следующей итерации — continue;
432   Перебор — for (const FPropertyBagPropertyDesc& Desc : EventBagStruct->GetPropertyDescs())
434     Объявляет — const UPropertyBag* CollectionBagStruct = Parameters.GetPropertyBagStruct();
435     Если (!CollectionBagStruct || !CollectionBagStruct->FindPropertyDescByName(Desc.Name))
437       Вызывает Pair.Value.BindParameter(Parameters, Desc.Name)
```

<a id="sym-328499"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::BindParameter

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 443 · function

```
void UE::Subsonic::Core::FSubsonicEventCollectionDefinition::BindParameter(FName ParamName)
```

AST · строки 443–449

```
445 Перебор — for (TPair<FGameplayTag, FSubsonicEvent>& Pair : Events)
447   Вызывает Pair.Value.BindParameter(Parameters, ParamName)
```

<a id="sym-328500"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::RemoveAllPropertyBindingsToParameter

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 451 · function

```
bool UE::Subsonic::Core::FSubsonicEventCollectionDefinition::RemoveAllPropertyBindingsToParameter(FName ParamName)
```

AST · строки 451–469

```
453 Объявляет — bool bBindingsRemoved = false;
455 Ветка препроцессора — #if WITH_EDITORONLY_DATA
456   Перебор — for (TPair<FGameplayTag, FSubsonicEvent>& EventPair : Events)
458     Перебор — for (FSubsonicEventActionDefinition& ActionDef : EventPair.Value.GetMutableActionCollection())
460       Если (FSubsonicEventActionBase* ActionBase = ActionDef.GetMutableActionBase())
462         Обновляет bBindingsRemoved операцией |= с ActionBase->RemoveAllPropertyBindingsToParameter(ParamName)
468 Возвращает bBindingsRemoved
```

<a id="sym-328501"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::RemoveStaleBindings

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 471 · function

```
bool UE::Subsonic::Core::FSubsonicEventCollectionDefinition::RemoveStaleBindings(const FCollectionHandle & ParentHandle,bool bPromptRemoval)
```

AST · строки 471–542

```
473 Ветка препроцессора — #if WITH_EDITORONLY_DATA
474   Операция — using EStaleBindingResponse = BindingUtils::EStaleBindingResponse;
475   Операция — using FStalePropertyHandle = BindingUtils::FStalePropertyHandle;
478   Объявляет — const TMap<FName, TArray<FStalePropertyHandle>> StaleBindings = BindingUtils::FindStaleBindings(*this, ParentHandle);
479   Если (!StaleBindings.IsEmpty())
481     Если (bPromptRemoval)
483       Объявляет — EStaleBindingResponse Response = EStaleBindingResponse::RemoveBindings;
484       Вызывает OnStaleBindingsDetected.Broadcast(StaleBindings, Response)
485       Если (Response == EStaleBindingResponse::Revert)
490         Возвращает false
493       Если (Response == EStaleBindingResponse::Rebind)
497         Перебор — for (const TPair<FName, TArray<FStalePropertyHandle>>& Pair : StaleBindings)
499           Объявляет — const FName NewParamName = BindingUtils::FindRenameCandidate(*this, Pair.Key, Pair.Value);
500           Перебор — for (const FStalePropertyHandle& Entry : Pair.Value)
502             Если (FSubsonicEventActionDefinition* Action = FindMutableAction(Entry.Action))
504               Если (FSubsonicEventActionBase* ActionBase = Action->GetMutableActionBase())
506                 Вызывает ActionBase->RemovePropertyBinding(Entry.Property)
507                 Если (!NewParamName.IsNone())
509                   Вызывает ActionBase->AddPropertyBinding(NewParamName, Entry.Property)
515         Возвращает true
519   Иначе
521     Возвращает false
524   Перебор — for (const TPair<FName, TArray<FStalePropertyHandle>>& Pair : StaleBindings)
526     Перебор — for (const FStalePropertyHandle& Entry : Pair.Value)
528       Если (FSubsonicEventActionDefinition* Action = FindMutableAction(Entry.Action))
530         Если (FSubsonicEventActionBase* ActionBase = Action->GetMutableActionBase())
532           Вызывает ActionBase->RemovePropertyBinding(Entry.Property)
538   Возвращает true
539   Ветка препроцессора — #else // !WITH_EDITORONLY_DATA
540     Возвращает false
```

<a id="sym-328502"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::UnbindParameter

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 544 · function

```
void UE::Subsonic::Core::FSubsonicEventCollectionDefinition::UnbindParameter(FName ParamName)
```

AST · строки 544–550

```
546 Перебор — for (TPair<FGameplayTag, FSubsonicEvent>& Pair : Events)
548   Вызывает Pair.Value.UnbindParameter(ParamName)
```

<a id="sym-328503"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::Create

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 553 · function

```
FSubsonicEventCollectionDefinition UE::Subsonic::Core::FSubsonicEventCollectionDefinition::Create(FName Name,TMap<FGameplayTag,FSubsonicEvent> InEvents,Audio::FDeviceId InDeviceId)
```

AST с фрагментами · строки 553–570

```
555 Объявляет — FSubsonicEventCollectionDefinition NewDefinition;
556 Вызывает NewDefinition.AssignId()
558 Вложенное определение — const FCollectionHandle NewHandle
564 Операция — ;
566 Записывает в NewDefinition.DeviceId значение InDeviceId
567 Записывает в NewDefinition.Events значение MoveTemp(InEvents)
568 Вызывает NewDefinition.Register(NewHandle, InDeviceId)
569 Возвращает MoveTemp(NewDefinition)
```

<a id="sym-328504"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::~FSubsonicEventCollectionDefinition

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 572 · function

```
UE::Subsonic::Core::FSubsonicEventCollectionDefinition::~FSubsonicEventCollectionDefinition()
```

AST · строки 572–577

```
574 Вызывает Unregister()
575 Записывает в CollectionId значение GetInvalidId()
576 Записывает в DeviceId значение INDEX_NONE
```

<a id="sym-328505"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::ClearActions

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 580 · function

```
bool UE::Subsonic::Core::FSubsonicEventCollectionDefinition::ClearActions(const FEventHandle & InHandle)
```

AST · строки 580–589

```
582 Если (FSubsonicEvent* Event = FindMutableEvent(InHandle))
584   Вызывает Event->GetMutableActionCollection().Empty()
585   Возвращает true
588 Возвращает false
```

<a id="sym-328506"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::ClearEvents

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 591 · function

```
void UE::Subsonic::Core::FSubsonicEventCollectionDefinition::ClearEvents()
```

Передаёт управление Events.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 591–594

```
593 Вызывает Events.Empty()
```

<a id="sym-328507"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::ContainsBinding

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 596 · function

```
bool UE::Subsonic::Core::FSubsonicEventCollectionDefinition::ContainsBinding(FName EventName,FName ParameterName) const
```

AST · строки 596–612

```
598 Если (Parameters.FindPropertyDescByName(ParameterName) != nullptr)
600   Возвращает true
603 Если (const FSubsonicEvent* Event = FindEvent(EventName))
605   Если (Event->GetParameters().FindPropertyDescByName(ParameterName) != nullptr)
607     Возвращает true
611 Возвращает false
```

<a id="sym-328508"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetOnStaleBindingsDetectedDelegate

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 614 · function

```
BindingUtils::FOnStaleBindingsDetected & UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetOnStaleBindingsDetectedDelegate()
```

Границы Ctags · строки 614–617

```
616 Возвращает OnStaleBindingsDetected
```

<a id="sym-328509"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::ContainsEvent

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 620 · function

```
bool UE::Subsonic::Core::FSubsonicEventCollectionDefinition::ContainsEvent(const FGameplayTag & EventTag) const
```

Возвращает результат Events.Contains с аргументами EventTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 620–623

```
622 Возвращает Events.Contains(EventTag)
```

<a id="sym-328510"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::ContainsEvent

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 625 · function

```
bool UE::Subsonic::Core::FSubsonicEventCollectionDefinition::ContainsEvent(FName Name) const
```

AST · строки 625–635

```
627 Объявляет — const FGameplayTag EventTag = FGameplayTag::RequestGameplayTag(Name, CollectionPrivate::bErrorOnMissingTag);
628 Если (EventTag.GetTagName().IsValid() || Name.IsNone())
630   Возвращает ContainsEvent(EventTag)
633 Возвращает false
```

<a id="sym-328511"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::ContainsEvent

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 637 · function

```
bool UE::Subsonic::Core::FSubsonicEventCollectionDefinition::ContainsEvent(const FEventHandle & InHandle) const
```

AST · строки 637–645

```
639 Если (InHandle.Collection.CollectionId == CollectionId)
641   Возвращает ContainsEvent(InHandle.EventName)
644 Возвращает false
```

<a id="sym-328512"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FindAction

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 647 · function

```
const FSubsonicEventActionDefinition * UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FindAction(const FActionHandle & InHandle) const
```

AST · строки 647–659

```
649 Если (const FSubsonicEvent* Event = FindEvent(InHandle.Event))
651   Объявляет — const TArray<FSubsonicEventActionDefinition>& Actions = Event->GetActionCollection();
652   Если (Actions.IsValidIndex(InHandle.Index))
654     Возвращает &Actions[InHandle.Index]
658 Возвращает nullptr
```

<a id="sym-328513"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FindEvent

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 661 · function

```
const FSubsonicEvent * UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FindEvent(const FGameplayTag & EventTag) const
```

Возвращает результат Events.Find с аргументами EventTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 661–664

```
663 Возвращает Events.Find(EventTag)
```

<a id="sym-328514"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FindEvent

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 666 · function

```
const FSubsonicEvent * UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FindEvent(FName Name) const
```

AST · строки 666–670

```
668 Объявляет — const FGameplayTag EventTag = FGameplayTag::RequestGameplayTag(Name, CollectionPrivate::bErrorOnMissingTag);
669 Возвращает FindEvent(EventTag)
```

<a id="sym-328515"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FindEvent

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 672 · function

```
const FSubsonicEvent * UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FindEvent(const FEventHandle & InHandle) const
```

AST · строки 672–680

```
674 Если (InHandle.Collection.CollectionId == CollectionId)
676   Возвращает FindEvent(InHandle.EventName)
679 Возвращает nullptr
```

<a id="sym-328516"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FindMutableAction

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 683 · function

```
FSubsonicEventActionDefinition * UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FindMutableAction(const FActionHandle & InHandle)
```

AST · строки 683–695

```
685 Если (FSubsonicEvent* Event = FindMutableEvent(InHandle.Event))
687   Объявляет — TArray<FSubsonicEventActionDefinition>& Actions = Event->ActionCollection;
688   Если (Actions.IsValidIndex(InHandle.Index))
690     Возвращает &Actions[InHandle.Index]
694 Возвращает nullptr
```

<a id="sym-328517"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FindMutableEvent

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 697 · function

```
FSubsonicEvent * UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FindMutableEvent(const FEventHandle & InHandle)
```

AST · строки 697–709

```
699 Если (InHandle.Collection.CollectionId == GetCollectionId())
701   Объявляет — const FGameplayTag EventTag = FGameplayTag::RequestGameplayTag(InHandle.EventName, CollectionPrivate::bErrorOnMissingTag);
702   Если (EventTag.GetTagName().IsValid() || InHandle.EventName.IsNone())
704     Возвращает Events.Find(EventTag)
708 Возвращает nullptr
```

<a id="sym-328518"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetCollectionId

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 712 · function

```
uint32 UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetCollectionId() const
```

AST · строки 712–715

```
714 Возвращает CollectionId
```

<a id="sym-328519"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetEvents

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 717 · function

```
const TMap<FGameplayTag,FSubsonicEvent> & UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetEvents() const
```

Границы Ctags · строки 717–720

```
719 Возвращает Events
```

<a id="sym-328520"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetInvalidId

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 722 · function

```
uint32 UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetInvalidId()
```

AST · строки 722–725

```
724 Возвращает UE::Subsonic::Core::CollectionPrivate::InvalidId
```

<a id="sym-328521"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetEventsPropertyName

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 728 · function

```
FName UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetEventsPropertyName()
```

AST · строки 728–735

```
730 Ветка препроцессора — #if WITH_EDITORONLY_DATA
731   Возвращает GET_MEMBER_NAME_CHECKED(FSubsonicEventCollectionDefinition, Events)
732   Ветка препроцессора — #else
733     Возвращает { }
```

<a id="sym-328522"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetParametersPropertyName

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 737 · function

```
FName UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetParametersPropertyName()
```

AST · строки 737–744

```
739 Ветка препроцессора — #if WITH_EDITORONLY_DATA
740   Возвращает GET_MEMBER_NAME_CHECKED(FSubsonicEventCollectionDefinition, Parameters)
741   Ветка препроцессора — #else
742     Возвращает { }
```

<a id="sym-328523"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetParameters

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 748 · function

```
const FInstancedPropertyBag & UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetParameters() const
```

Границы Ctags · строки 748–751

```
750 Возвращает Parameters
```

<a id="sym-328524"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::IsValid

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 754 · function

```
bool UE::Subsonic::Core::FSubsonicEventCollectionDefinition::IsValid() const
```

Результат определяет оператор != для левого операнда CollectionId и правого операнда INDEX_NONE.

AST · строки 754–757

```
756 Возвращает CollectionId != INDEX_NONE
```

<a id="sym-328525"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::Register

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 759 · function

```
void UE::Subsonic::Core::FSubsonicEventCollectionDefinition::Register(const Core::FCollectionHandle & InHandle,Audio::FDeviceId InDeviceId)
```

AST · строки 759–766

```
761 Если (IsValid())
763   Записывает в DeviceId значение InDeviceId
764   Вызывает ISubsonicEventRegistry::GetChecked().OnCollectionRegistered(InHandle, DeviceId)
```

<a id="sym-328526"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::RemoveAction

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 769 · function

```
bool UE::Subsonic::Core::FSubsonicEventCollectionDefinition::RemoveAction(const FActionHandle & InHandle)
```

AST · строки 769–782

```
771 Если (FSubsonicEvent* Event = FindMutableEvent(InHandle.Event))
773   Объявляет — TArray<FSubsonicEventActionDefinition>& Actions = Event->GetMutableActionCollection();
774   Если (Actions.IsValidIndex(InHandle.Index))
776     Вызывает Actions.RemoveAt(InHandle.Index)
777     Возвращает true
781 Возвращает false
```

<a id="sym-328527"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::RemoveEvent

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 784 · function

```
bool UE::Subsonic::Core::FSubsonicEventCollectionDefinition::RemoveEvent(const FEventHandle & InHandle)
```

AST · строки 784–796

```
786 Если (InHandle.Collection.CollectionId == CollectionId)
788   Объявляет — const FGameplayTag EventTag = FGameplayTag::RequestGameplayTag(InHandle.EventName, CollectionPrivate::bErrorOnMissingTag);
789   Если (EventTag.GetTagName().IsValid() || InHandle.EventName.IsNone())
791     Возвращает Events.Remove(EventTag) > 0
795 Возвращает false
```

<a id="sym-328528"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::Unregister

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventCollection.cpp, строка 799 · function

```
void UE::Subsonic::Core::FSubsonicEventCollectionDefinition::Unregister()
```

AST · строки 799–808

```
801 Если (ISubsonicEventRegistry* EventRegistry = ISubsonicEventRegistry::Get(); EventRegistry && IsValid())
803   Вызывает EventRegistry->OnCollectionUnregistered(FCollectionHandle { .CollectionId = CollectionId }, DeviceId)
806 Записывает в CollectionId значение CollectionPrivate::InvalidId
807 Записывает в DeviceId значение INDEX_NONE
```

<a id="sym-328529"></a>

## UE::Subsonic::Core::ISubsonicEventSubscriberInterface::OnCollectionRegistered

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventSubscriberInterface.cpp, строка 12 · function

```
void UE::Subsonic::Core::ISubsonicEventSubscriberInterface::OnCollectionRegistered(const FCollectionHandle & InCollection)
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-328530"></a>

## UE::Subsonic::Core::ISubsonicEventSubscriberInterface::OnCollectionUnregistered

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventSubscriberInterface.cpp, строка 16 · function

```
void UE::Subsonic::Core::ISubsonicEventSubscriberInterface::OnCollectionUnregistered(const FCollectionHandle & InCollection)
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-328531"></a>

## UE::Subsonic::Core::ISubsonicEventSubscriberInterface::OnEventPreExecute

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventSubscriberInterface.cpp, строка 20 · function

```
void UE::Subsonic::Core::ISubsonicEventSubscriberInterface::OnEventPreExecute(const FSubsonicExecutor & InExecutor,const FEventHandle & InHandle)
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-328532"></a>

## UE::Subsonic::Core::ISubsonicEventSubscriberInterface::OnEventPostExecute

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventSubscriberInterface.cpp, строка 24 · function

```
void UE::Subsonic::Core::ISubsonicEventSubscriberInterface::OnEventPostExecute(const FSubsonicExecutor & InExecutor,const FEventHandle & InHandle)
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-328533"></a>

## UE::Subsonic::Core::ISubsonicEventSubscriberInterface::OnExecutorRegistered

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventSubscriberInterface.cpp, строка 28 · function

```
void UE::Subsonic::Core::ISubsonicEventSubscriberInterface::OnExecutorRegistered(const FSubsonicExecutor & InExecutor)
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-328534"></a>

## UE::Subsonic::Core::ISubsonicEventSubscriberInterface::OnExecutorUnregistered

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventSubscriberInterface.cpp, строка 32 · function

```
void UE::Subsonic::Core::ISubsonicEventSubscriberInterface::OnExecutorUnregistered(const FSubsonicExecutor & InExecutor)
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-328535"></a>

## UE::Subsonic::Core::ISubsonicEventSubscriberInterface::Register

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventSubscriberInterface.cpp, строка 36 · function

```
void UE::Subsonic::Core::ISubsonicEventSubscriberInterface::Register()
```

AST · строки 36–39

```
38 Вызывает ISubsonicEventRegistry::GetChecked().OnEventSubscriberRegistered(*this)
```

<a id="sym-328536"></a>

## UE::Subsonic::Core::ISubsonicEventSubscriberInterface::Unregister

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicEventSubscriberInterface.cpp, строка 41 · function

```
void UE::Subsonic::Core::ISubsonicEventSubscriberInterface::Unregister()
```

AST · строки 41–47

```
43 Если (ISubsonicEventRegistry* Registry = ISubsonicEventRegistry::Get())
45   Вызывает Registry->OnEventSubscriberUnregistered(*this)
```

<a id="sym-328537"></a>

## UE::Subsonic::Core::FSubsonicExecutor::FSubsonicExecutor

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicExecutor.cpp, строка 19 · function

```
UE::Subsonic::Core::FSubsonicExecutor::FSubsonicExecutor()
```

AST · строки 19–22

```
20 Инициализирует — : DeviceId(ExecutorPrivate::InvalidDeviceId)
21 Пустое тело функции.
```

<a id="sym-328538"></a>

## UE::Subsonic::Core::FSubsonicExecutor::~FSubsonicExecutor

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicExecutor.cpp, строка 24 · function

```
UE::Subsonic::Core::FSubsonicExecutor::~FSubsonicExecutor()
```

Передаёт управление Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Unregister()
```

<a id="sym-328539"></a>

## UE::Subsonic::Core::FSubsonicExecutor::Create

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicExecutor.cpp, строка 29 · function

```
TSharedRef<FSubsonicExecutor> UE::Subsonic::Core::FSubsonicExecutor::Create(Audio::FDeviceId InDeviceId,FSubsonicExecutor::FCollectionAccessorPtr && CollectionPtr)
```

AST · строки 29–38

```
31 Объявляет — static uint32 MaxExecutorId = ExecutorPrivate::InvalidId;
32 Объявляет — TSharedRef<FSubsonicExecutor> NewExecutor = MakeShared<FSubsonicExecutor>();
33 Записывает в NewExecutor->CollectionAccessor значение MoveTemp(CollectionPtr)
34 Записывает в NewExecutor->ExecutorId значение ++MaxExecutorId
35 Записывает в NewExecutor->DeviceId значение InDeviceId
36 Вызывает NewExecutor->Register()
37 Возвращает NewExecutor
```

<a id="sym-328540"></a>

## UE::Subsonic::Core::FSubsonicExecutor::GetCollection

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicExecutor.cpp, строка 40 · function

```
const FSubsonicEventCollectionDefinition * UE::Subsonic::Core::FSubsonicExecutor::GetCollection() const
```

AST · строки 40–48

```
42 Если (CollectionAccessor.IsValid())
44   Возвращает CollectionAccessor->GetDefinition()
47 Возвращает nullptr
```

<a id="sym-328541"></a>

## UE::Subsonic::Core::FSubsonicExecutor::GetCollectionHandle

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicExecutor.cpp, строка 50 · function

```
FCollectionHandle UE::Subsonic::Core::FSubsonicExecutor::GetCollectionHandle() const
```

AST · строки 50–58

```
52 Если (CollectionAccessor.IsValid())
54   Возвращает CollectionAccessor->GetHandle()
57 Возвращает FCollectionHandle()
```

<a id="sym-328542"></a>

## UE::Subsonic::Core::FSubsonicExecutor::GetDeviceId

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicExecutor.cpp, строка 60 · function

```
Audio::FDeviceId UE::Subsonic::Core::FSubsonicExecutor::GetDeviceId() const
```

AST · строки 60–63

```
62 Возвращает DeviceId
```

<a id="sym-328543"></a>

## UE::Subsonic::Core::FSubsonicExecutor::GetId

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicExecutor.cpp, строка 65 · function

```
uint32 UE::Subsonic::Core::FSubsonicExecutor::GetId() const
```

AST · строки 65–68

```
67 Возвращает ExecutorId
```

<a id="sym-328544"></a>

## UE::Subsonic::Core::FSubsonicExecutor::ExecuteEvent

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicExecutor.cpp, строка 70 · function

```
bool UE::Subsonic::Core::FSubsonicExecutor::ExecuteEvent(FName EventName) const
```

AST с фрагментами · строки 70–105

```
72 Если (CollectionAccessor.IsValid())
74   Если (const FSubsonicEventCollectionDefinition* Definition = CollectionAccessor->GetDefinition())
76     Если (const FSubsonicEvent* Event = Definition->FindEvent(EventName))
78       Если (Event->GetIsPublic())
80         Объявляет — const FCollectionHandle& CollectionHandle = CollectionAccessor->GetHandle();
81         Объявляет — const FEventHandle EventHandle{ .Collection = CollectionHandle, .EventName = EventName };
83         Объявляет — ISubsonicEventRegistry& Registry = ISubsonicEventRegistry::GetChecked();
84         Вызывает Registry.OnEventPreExecute(*this, EventHandle)
85         Вызывает Event->Execute(*this, EventHandle)
86         Вызывает Registry.OnEventPostExecute(*this, EventHandle)
87         Возвращает true
91     Ветка препроцессора — #if !NO_LOGGING
92       Фрагмент с неоднозначным синтаксисом — const FString CollectionString =
93       Ветка препроцессора — #if WITH_EDITORONLY_DATA
94         Вызывает FString::Printf(TEXT(" in collection '%s'"), *CollectionAccessor->GetHandle().CollectionName.ToString())
95         Ветка препроцессора — #else // !WITH_EDITORONLY_DATA
96           Вызывает TEXT("")
99       Вызывает UE_LOGF(LogSubsonic, Warning, "Failed to execute event '%ls'%ls: Event not found or accessible (not public).", *EventName.ToString(), *CollectionString)
104 Возвращает false
```

<a id="sym-328545"></a>

## UE::Subsonic::Core::FSubsonicExecutor::GetInvalidId

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicExecutor.cpp, строка 107 · function

```
uint32 UE::Subsonic::Core::FSubsonicExecutor::GetInvalidId()
```

AST · строки 107–110

```
109 Возвращает ExecutorPrivate::InvalidId
```

<a id="sym-328546"></a>

## UE::Subsonic::Core::FSubsonicExecutor::IsValid

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicExecutor.cpp, строка 112 · function

```
bool UE::Subsonic::Core::FSubsonicExecutor::IsValid() const
```

Результат определяет оператор != для левого операнда ExecutorId и правого операнда ExecutorPrivate::InvalidId.

AST · строки 112–115

```
114 Возвращает ExecutorId != ExecutorPrivate::InvalidId
```

<a id="sym-328547"></a>

## UE::Subsonic::Core::FSubsonicExecutor::Register

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicExecutor.cpp, строка 117 · function

```
void UE::Subsonic::Core::FSubsonicExecutor::Register()
```

AST · строки 117–120

```
119 Вызывает ISubsonicEventRegistry::GetChecked().OnExecutorRegistered(*this)
```

<a id="sym-328548"></a>

## UE::Subsonic::Core::FSubsonicExecutor::Unregister

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicExecutor.cpp, строка 122 · function

```
void UE::Subsonic::Core::FSubsonicExecutor::Unregister()
```

AST · строки 122–132

```
124 Если (IsValid())
126   Вызывает ISubsonicEventRegistry::GetChecked().OnExecutorUnregistered(*this)
129 Вызывает CollectionAccessor.Reset()
130 Вызывает Parameters.Reset()
131 Записывает в ExecutorId значение ExecutorPrivate::InvalidId
```

<a id="sym-328549"></a>

## UE::Subsonic::Core::FSubsonicExecutor::SetParameters

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicExecutor.cpp, строка 134 · function

```
void UE::Subsonic::Core::FSubsonicExecutor::SetParameters(FSubsonicParameterStore InParams)
```

AST · строки 134–137

```
136 Записывает в Parameters значение MoveTemp(InParams)
```

<a id="sym-328550"></a>

## UE::Subsonic::Core::FSubsonicExecutor::GetParameters

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicExecutor.cpp, строка 139 · function

```
const FSubsonicParameterStore & UE::Subsonic::Core::FSubsonicExecutor::GetParameters() const
```

Границы Ctags · строки 139–142

```
141 Возвращает Parameters
```

<a id="sym-328551"></a>

## UE::Subsonic::Core::FSubsonicExecutor::ToString

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicExecutor.cpp, строка 144 · function

```
FString UE::Subsonic::Core::FSubsonicExecutor::ToString() const
```

AST · строки 144–147

```
146 Возвращает FString::Printf(TEXT("Id: %u, DeviceId: %u"), ExecutorId, DeviceId)
```

<a id="sym-328552"></a>

## UE::Subsonic::Core::FCollectionHandle::GetInvalidId

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicHandles.cpp, строка 13 · function

```
uint32 UE::Subsonic::Core::FCollectionHandle::GetInvalidId()
```

AST · строки 13–16

```
15 Возвращает HandlesPrivate::InvalidHandleId
```

<a id="sym-328553"></a>

## UE::Subsonic::Core::FCollectionHandle::ToString

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicHandles.cpp, строка 18 · function

```
FString UE::Subsonic::Core::FCollectionHandle::ToString() const
```

AST · строки 18–25

```
20 Ветка препроцессора — #if WITH_EDITORONLY_DATA
21   Возвращает FString::Printf(TEXT("%s (Id: %u)"), *CollectionName.ToString(), CollectionId)
22   Ветка препроцессора — #else // !WITH_EDITORONLY_DATA
23     Возвращает FString::Printf(TEXT("Id: %u"), CollectionId)
```

<a id="sym-328554"></a>

## UE::Subsonic::Core::FEventHandle::ToString

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicHandles.cpp, строка 27 · function

```
FString UE::Subsonic::Core::FEventHandle::ToString() const
```

AST · строки 27–30

```
29 Возвращает FString::Printf(TEXT("%s/%s"), *Collection.ToString(), *EventName.ToString())
```

<a id="sym-328555"></a>

## UE::Subsonic::Core::FActionHandle::ToString

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicHandles.cpp, строка 32 · function

```
FString UE::Subsonic::Core::FActionHandle::ToString() const
```

AST · строки 32–35

```
34 Возвращает FString::Printf(TEXT("%s[%i]"), *Event.ToString(), Index)
```

<a id="sym-328556"></a>

## UE::Subsonic::FSubsonicParameterStore::HasParameter

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicParameterStore.cpp, строка 8 · function

```
bool UE::Subsonic::FSubsonicParameterStore::HasParameter(FName Name) const
```

AST · строки 8–12

```
10 Объявляет — const UPropertyBag* BagStruct = Bag.GetPropertyBagStruct();
11 Возвращает BagStruct != nullptr && BagStruct->FindPropertyDescByName(Name) != nullptr
```

<a id="sym-328557"></a>

## UE::Subsonic::FSubsonicParameterStore::RemoveParameter

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicParameterStore.cpp, строка 14 · function

```
void UE::Subsonic::FSubsonicParameterStore::RemoveParameter(FName Name)
```

Передаёт управление Bag.RemovePropertyByName с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает Bag.RemovePropertyByName(Name)
```

<a id="sym-328558"></a>

## UE::Subsonic::FSubsonicParameterStore::Reset

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicParameterStore.cpp, строка 19 · function

```
void UE::Subsonic::FSubsonicParameterStore::Reset()
```

AST · строки 19–22

```
21 Записывает в Bag значение FInstancedPropertyBag{}
```

<a id="sym-328559"></a>

## UE::Subsonic::FSubsonicParameterStore::IsEmpty

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicParameterStore.cpp, строка 24 · function

```
bool UE::Subsonic::FSubsonicParameterStore::IsEmpty() const
```

AST · строки 24–27

```
26 Возвращает Bag.GetNumPropertiesInBag() == 0
```

<a id="sym-328560"></a>

## UE::Subsonic::FSubsonicParameterStore::MergeFrom

Plugins/Experimental/Subsonic/Source/SubsonicCore/Private/SubsonicParameterStore.cpp, строка 29 · function

```
void UE::Subsonic::FSubsonicParameterStore::MergeFrom(const FSubsonicParameterStore & Other)
```

AST · строки 29–46

```
31 Объявляет — const UPropertyBag* OtherBagStruct = Other.Bag.GetPropertyBagStruct();
32 Если (!OtherBagStruct)
34   Завершает вызов без значения
37 Объявляет — const TConstArrayView<FPropertyBagPropertyDesc> OtherDescs = OtherBagStruct->GetPropertyDescs();
38 Если (OtherDescs.IsEmpty())
40   Завершает вызов без значения
44 Вызывает Bag.AddProperties(OtherDescs)
45 Вызывает Bag.CopyMatchingValuesByName(Other.Bag)
```

<a id="sym-328561"></a>

## UE::Subsonic::Core::ISubsonicEventRegistry::~ISubsonicEventRegistry

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/ISubsonicEventRegistry.h, строка 24 · prototype

```
UE::Subsonic::Core::ISubsonicEventRegistry::~ISubsonicEventRegistry()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-328562"></a>

## UE::Subsonic::Core::ISubsonicEventRegistry::Get

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/ISubsonicEventRegistry.h, строка 26 · prototype

```
UE_API ISubsonicEventRegistry * UE::Subsonic::Core::ISubsonicEventRegistry::Get()
```

[Разбор связанной реализации](symbols-0329.md#sym-328455)

<a id="sym-328563"></a>

## UE::Subsonic::Core::ISubsonicEventRegistry::GetChecked

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/ISubsonicEventRegistry.h, строка 27 · prototype

```
UE_API ISubsonicEventRegistry & UE::Subsonic::Core::ISubsonicEventRegistry::GetChecked()
```

[Разбор связанной реализации](symbols-0329.md#sym-328456)

<a id="sym-328564"></a>

## UE::Subsonic::Core::ISubsonicEventRegistry::Initialize

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/ISubsonicEventRegistry.h, строка 29 · prototype

```
UE_API void UE::Subsonic::Core::ISubsonicEventRegistry::Initialize(TUniquePtr<ISubsonicEventRegistry> && InRegistry)
```

[Разбор связанной реализации](symbols-0329.md#sym-328457)

<a id="sym-328565"></a>

## UE::Subsonic::Core::ISubsonicEventRegistry::Deinitialize

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/ISubsonicEventRegistry.h, строка 30 · prototype

```
UE_API void UE::Subsonic::Core::ISubsonicEventRegistry::Deinitialize()
```

[Разбор связанной реализации](symbols-0329.md#sym-328458)

<a id="sym-328566"></a>

## UE::Subsonic::Core::ISubsonicEventRegistry::OnCollectionRegistered

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/ISubsonicEventRegistry.h, строка 32 · prototype

```
void UE::Subsonic::Core::ISubsonicEventRegistry::OnCollectionRegistered(const FCollectionHandle & InHandle,Audio::FDeviceId DeviceId)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-328567"></a>

## UE::Subsonic::Core::ISubsonicEventRegistry::OnCollectionUnregistered

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/ISubsonicEventRegistry.h, строка 33 · prototype

```
void UE::Subsonic::Core::ISubsonicEventRegistry::OnCollectionUnregistered(const FCollectionHandle & InHandle,Audio::FDeviceId DeviceId)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-328568"></a>

## UE::Subsonic::Core::ISubsonicEventRegistry::OnExecutorRegistered

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/ISubsonicEventRegistry.h, строка 35 · prototype

```
void UE::Subsonic::Core::ISubsonicEventRegistry::OnExecutorRegistered(const FSubsonicExecutor & InExecutor)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-328569"></a>

## UE::Subsonic::Core::ISubsonicEventRegistry::OnExecutorUnregistered

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/ISubsonicEventRegistry.h, строка 36 · prototype

```
void UE::Subsonic::Core::ISubsonicEventRegistry::OnExecutorUnregistered(const FSubsonicExecutor & InExecutor)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-328570"></a>

## UE::Subsonic::Core::ISubsonicEventRegistry::OnEventPreExecute

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/ISubsonicEventRegistry.h, строка 38 · prototype

```
void UE::Subsonic::Core::ISubsonicEventRegistry::OnEventPreExecute(const FSubsonicExecutor & InExecutor,const FEventHandle & InHandle)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-328571"></a>

## UE::Subsonic::Core::ISubsonicEventRegistry::OnEventPostExecute

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/ISubsonicEventRegistry.h, строка 39 · prototype

```
void UE::Subsonic::Core::ISubsonicEventRegistry::OnEventPostExecute(const FSubsonicExecutor & InExecutor,const FEventHandle & InHandle)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-328572"></a>

## UE::Subsonic::Core::ISubsonicEventRegistry::OnEventSubscriberRegistered

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/ISubsonicEventRegistry.h, строка 41 · prototype

```
void UE::Subsonic::Core::ISubsonicEventRegistry::OnEventSubscriberRegistered(ISubsonicEventSubscriberInterface & EventSubscriber)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-328573"></a>

## UE::Subsonic::Core::ISubsonicEventRegistry::OnEventSubscriberUnregistered

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/ISubsonicEventRegistry.h, строка 42 · prototype

```
void UE::Subsonic::Core::ISubsonicEventRegistry::OnEventSubscriberUnregistered(ISubsonicEventSubscriberInterface & EventSubscriber)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-328574"></a>

## UE::Subsonic::Core::BindingUtils::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicBindingUtils.h, строка 42 · prototype

```
UE::Subsonic::Core::BindingUtils::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnStaleBindingsDetected,const FStaleBindingsMap &,EStaleBindingResponse &)
```

Явное объявление · строки 42–42

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStaleBindingsDetected,const FStaleBindingsMap &,EStaleBindingResponse &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-328575"></a>

## UE::Subsonic::Core::BindingUtils::ArePropertiesBindingCompatible

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicBindingUtils.h, строка 47 · prototype

```
UE_INTERNAL UE_API bool UE::Subsonic::Core::BindingUtils::ArePropertiesBindingCompatible(const FProperty * FromBag,const FProperty * ToAction)
```

Комментарий исходника

```
Checks whether a property bag value can be safely copied into a destination (action) property.
Uses SameType for exact matching, with a fallback for object properties to allow subclass
assignment. Does not currently handle inner-type variance for container properties (TArray, etc.).
```

<a id="sym-328576"></a>

## UE::Subsonic::Core::BindingUtils::FindRenameCandidate

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicBindingUtils.h, строка 52 · prototype

```
UE_INTERNAL UE_API FName UE::Subsonic::Core::BindingUtils::FindRenameCandidate(const FSubsonicEventCollectionDefinition & Definition,FName OldParamName,const TArray<FStalePropertyHandle> & StaleEntries)
```

Комментарий исходника

```
For a stale parameter name, finds a likely rename candidate in the current bags: a parameter
with a compatible type that is not already referenced by any existing binding on the affected
actions. Returns NAME_None if no unique candidate is found.
```

<a id="sym-328577"></a>

## UE::Subsonic::Core::BindingUtils::FindStaleBindings

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicBindingUtils.h, строка 56 · prototype

```
UE_INTERNAL UE_API TMap<FName,TArray<FStalePropertyHandle>> UE::Subsonic::Core::BindingUtils::FindStaleBindings(const FSubsonicEventCollectionDefinition & Definition,const FCollectionHandle & ParentHandle)
```

Комментарий исходника

```
Returns map of parameter names to stale binding entries for bindings that are no longer valid
(parameter removed or type no longer matches). Checks event-level bags first, then collection-level.
```

<a id="sym-328578"></a>

## UE::Subsonic::Core::BindingUtils::PromptForStaleBindings

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicBindingUtils.h, строка 61 · prototype

```
UE_INTERNAL UE_API void UE::Subsonic::Core::BindingUtils::PromptForStaleBindings(const FSubsonicEventCollectionDefinition & Definition,const FStaleBindingsMap & StaleBindings,EStaleBindingResponse & OutResponse)
```

Комментарий исходника

```
Prompts the user to handle stale bindings caused by a parameter rename or removal.
Detects rename candidates and shows either a 3-option (rename/remove/revert) or 2-option
(remove/revert) dialog. Sets OutResponse accordingly.
```

<a id="sym-328579"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicCoreLog.h, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSubsonic,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-328580"></a>

## UE::Subsonic::Core::FSubsonicEventActionBase::~FSubsonicEventActionBase

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 43 · prototype

```
UE::Subsonic::Core::FSubsonicEventActionBase::~FSubsonicEventActionBase()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-328581"></a>

## UE::Subsonic::Core::FSubsonicEventActionBase::GetBindings

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 46 · prototype

```
UE_INTERNAL UE_API const TMap<FName,FSubsonicEventActionBoundProperties> & UE::Subsonic::Core::FSubsonicEventActionBase::GetBindings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-328582"></a>

## UE::Subsonic::Core::FSubsonicEventActionBase::GetBindingsParameterName

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 47 · prototype

```
UE_INTERNAL UE_API FName UE::Subsonic::Core::FSubsonicEventActionBase::GetBindingsParameterName()
```

Реализация для этой записи пока не установлена.

<a id="sym-328583"></a>

## UE::Subsonic::Core::FSubsonicEventActionBase::GenerateDefaultBaseIdentifier

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 50 · prototype

```
UE_API FName UE::Subsonic::Core::FSubsonicEventActionBase::GenerateDefaultBaseIdentifier(const FEventHandle & OwnerHandle)
```

[Разбор связанной реализации](symbols-0329.md#sym-328469)

Комментарий исходника

```
Computes a reasonable default base identifiable name from the provided owning event handle.
```

<a id="sym-328584"></a>

## UE::Subsonic::Core::FSubsonicEventActionBase::GetDisplayInfo

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 54 · prototype

```
UE_API FText UE::Subsonic::Core::FSubsonicEventActionBase::GetDisplayInfo() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328472)

Комментарий исходника

```
Returns display info that is custom to the given action instance to be shown
adjacent to the action, for example, in the Subsonic Event Editor action tree.
```

<a id="sym-328585"></a>

## UE::Subsonic::Core::FSubsonicEventActionBase::InitializeDefaultActionName

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 58 · prototype

```
UE_API void UE::Subsonic::Core::FSubsonicEventActionBase::InitializeDefaultActionName(TInstancedStruct<FSubsonicEventActionBase> & ActionConfig,const FEventHandle & OwnerHandle)
```

[Разбор связанной реализации](symbols-0329.md#sym-328470)

Комментарий исходника

```
Initializes default property names on a newly created action config.
Computes a base name from context, then delegates to the virtual InitializeDefaultName.
```

<a id="sym-328586"></a>

## UE::Subsonic::Core::FSubsonicEventActionBase::InitializeDefaultName

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 63 · prototype

```
UE_API void UE::Subsonic::Core::FSubsonicEventActionBase::InitializeDefaultName(const UScriptStruct * ActionStruct,FName BaseName)
```

[Разбор связанной реализации](symbols-0329.md#sym-328471)

Комментарий исходника

```
Virtual hook for per-action-type customization of default property names.
Called by InitializeDefaultActionName with the computed base name.
Base implementation sets the first FNameProperty named "Name" to BaseName via reflection.
```

<a id="sym-328587"></a>

## UE::Subsonic::Core::FSubsonicEventActionBase::GetBoundParameterForProperty

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 69 · prototype

```
UE_API FName UE::Subsonic::Core::FSubsonicEventActionBase::GetBoundParameterForProperty(FName PropertyName) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328473)

Комментарий исходника

```
Returns the parameter name that the given action property is currently bound to, or NAME_None if unbound.
```

<a id="sym-328588"></a>

## UE::Subsonic::Core::FSubsonicEventActionBase::AddPropertyBinding

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 72 · prototype

```
UE_API void UE::Subsonic::Core::FSubsonicEventActionBase::AddPropertyBinding(FName ParameterName,FName PropertyName)
```

[Разбор связанной реализации](symbols-0329.md#sym-328474)

Комментарий исходника

```
Binds an action property to a named parameter, replacing any previous binding for that property.
```

<a id="sym-328589"></a>

## UE::Subsonic::Core::FSubsonicEventActionBase::RemoveAllPropertyBindingsToParameter

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 76 · prototype

```
UE_API bool UE::Subsonic::Core::FSubsonicEventActionBase::RemoveAllPropertyBindingsToParameter(FName ParameterName)
```

[Разбор связанной реализации](symbols-0329.md#sym-328475)

Комментарий исходника

```
Removes all property bindings associated with the parameter of the given name.
Returns true if binding was found and removed, false if not.
```

<a id="sym-328590"></a>

## UE::Subsonic::Core::FSubsonicEventActionBase::RemovePropertyBinding

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 79 · prototype

```
UE_API void UE::Subsonic::Core::FSubsonicEventActionBase::RemovePropertyBinding(FName PropertyName)
```

[Разбор связанной реализации](symbols-0329.md#sym-328476)

Комментарий исходника

```
Removes any binding for the given action property.
```

<a id="sym-328591"></a>

## UE::Subsonic::Core::FSubsonicEventActionBase::Execute

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 83 · function

```
void UE::Subsonic::Core::FSubsonicEventActionBase::Execute(const FSubsonicExecutor & InExecutor,const FActionHandle & InHandle) const
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-328592"></a>

## UE::Subsonic::Core::FSubsonicEventActionDefinition::GetAction

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 99 · prototype

```
UE_API const TInstancedStruct<FSubsonicEventActionBase> & UE::Subsonic::Core::FSubsonicEventActionDefinition::GetAction() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328477)

<a id="sym-328593"></a>

## UE::Subsonic::Core::FSubsonicEventActionDefinition::SetAction

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 102 · prototype

```
UE_API void UE::Subsonic::Core::FSubsonicEventActionDefinition::SetAction(TInstancedStruct<FSubsonicEventActionBase> NewAction)
```

[Разбор связанной реализации](symbols-0329.md#sym-328478)

<a id="sym-328594"></a>

## UE::Subsonic::Core::FSubsonicEventActionDefinition::GetMutableActionBase

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 105 · prototype

```
UE_INTERNAL UE_API FSubsonicEventActionBase * UE::Subsonic::Core::FSubsonicEventActionDefinition::GetMutableActionBase()
```

Комментарий исходника

```
Returns a mutable pointer to the underlying action base, or nullptr if no action is set.
```

<a id="sym-328595"></a>

## UE::Subsonic::Core::FSubsonicEvent::~FSubsonicEvent

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 120 · prototype

```
UE::Subsonic::Core::FSubsonicEvent::~FSubsonicEvent()
```

Явное объявление · строки 120–120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-328596"></a>

## UE::Subsonic::Core::FSubsonicEvent::GetActionCollectionPropertyName

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 123 · prototype

```
UE_INTERNAL UE_API FName UE::Subsonic::Core::FSubsonicEvent::GetActionCollectionPropertyName()
```

Реализация для этой записи пока не установлена.

<a id="sym-328597"></a>

## UE::Subsonic::Core::FSubsonicEvent::GetParametersPropertyName

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 124 · prototype

```
UE_INTERNAL UE_API FName UE::Subsonic::Core::FSubsonicEvent::GetParametersPropertyName()
```

Реализация для этой записи пока не установлена.

<a id="sym-328598"></a>

## UE::Subsonic::Core::FSubsonicEvent::GetActionCollection

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 127 · prototype

```
UE_API const TArray<FSubsonicEventActionDefinition> & UE::Subsonic::Core::FSubsonicEvent::GetActionCollection() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328485)

<a id="sym-328599"></a>

## UE::Subsonic::Core::FSubsonicEvent::GetParameters

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 130 · prototype

```
UE_API const FInstancedPropertyBag & UE::Subsonic::Core::FSubsonicEvent::GetParameters() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328480)

<a id="sym-328600"></a>

## UE::Subsonic::Core::FSubsonicEvent::GetAutoAudition

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 134 · prototype

```
UE_API bool UE::Subsonic::Core::FSubsonicEvent::GetAutoAudition() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328488)

<a id="sym-328601"></a>

## UE::Subsonic::Core::FSubsonicEvent::GetIsPublic

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 137 · prototype

```
UE_API bool UE::Subsonic::Core::FSubsonicEvent::GetIsPublic() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328489)

<a id="sym-328602"></a>

## UE::Subsonic::Core::FSubsonicEvent::GetMutableActionCollection

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 140 · prototype

```
UE_INTERNAL UE_API TArray<FSubsonicEventActionDefinition> & UE::Subsonic::Core::FSubsonicEvent::GetMutableActionCollection()
```

Реализация для этой записи пока не установлена.

<a id="sym-328603"></a>

## UE::Subsonic::Core::FSubsonicEvent::SetAutoAudition

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 141 · prototype

```
UE_INTERNAL UE_API void UE::Subsonic::Core::FSubsonicEvent::SetAutoAudition(bool bInAutoAudition)
```

Реализация для этой записи пока не установлена.

<a id="sym-328604"></a>

## UE::Subsonic::Core::FSubsonicEvent::SetIsPublic

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 142 · prototype

```
UE_INTERNAL UE_API void UE::Subsonic::Core::FSubsonicEvent::SetIsPublic(bool bInIsPublic)
```

Реализация для этой записи пока не установлена.

<a id="sym-328605"></a>

## UE::Subsonic::Core::FSubsonicEvent::BindParameter

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 150 · prototype

```
UE_INTERNAL void UE::Subsonic::Core::FSubsonicEvent::BindParameter(const FInstancedPropertyBag & InSourceParameters,FName Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-328606"></a>

## UE::Subsonic::Core::FSubsonicEvent::UnbindParameter

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 151 · prototype

```
UE_INTERNAL void UE::Subsonic::Core::FSubsonicEvent::UnbindParameter(FName Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-328607"></a>

## UE::Subsonic::Core::FSubsonicEvent::Execute

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 157 · prototype

```
UE_INTERNAL void UE::Subsonic::Core::FSubsonicEvent::Execute(const FSubsonicExecutor & InExecutor,const FEventHandle & InHandle) const
```

Комментарий исходника

```
Called by executor, iterates through all actions on the given event definition.
Asserts if the provided executor and handle have mismatched collection contexts.
```

<a id="sym-328608"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FSubsonicEventCollectionDefinition

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 184 · prototype

```
UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FSubsonicEventCollectionDefinition()
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-328609"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FSubsonicEventCollectionDefinition

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 186 · prototype

```
UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FSubsonicEventCollectionDefinition(FSubsonicEventCollectionDefinition && Definition)
```

[Разбор связанной реализации](symbols-0329.md#sym-328493)

<a id="sym-328610"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FSubsonicEventCollectionDefinition

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 187 · prototype

```
UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FSubsonicEventCollectionDefinition(const FSubsonicEventCollectionDefinition & Definition)
```

Явное объявление · строки 187–187

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-328611"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::operator =

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 189 · prototype

```
UE_API FSubsonicEventCollectionDefinition & UE::Subsonic::Core::FSubsonicEventCollectionDefinition::operator =(FSubsonicEventCollectionDefinition && Definition)
```

[Разбор связанной реализации](symbols-0329.md#sym-328494)

<a id="sym-328612"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::operator =

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 190 · prototype

```
FSubsonicEventCollectionDefinition & UE::Subsonic::Core::FSubsonicEventCollectionDefinition::operator =(const FSubsonicEventCollectionDefinition & Definition)
```

Явное объявление · строки 190–190

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-328613"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::~FSubsonicEventCollectionDefinition

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 192 · prototype

```
UE_API UE::Subsonic::Core::FSubsonicEventCollectionDefinition::~FSubsonicEventCollectionDefinition()
```

[Разбор связанной реализации](symbols-0329.md#sym-328504)

<a id="sym-328614"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::Create

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 197 · prototype

```
FSubsonicEventCollectionDefinition UE::Subsonic::Core::FSubsonicEventCollectionDefinition::Create(FName Name,TMap<FGameplayTag,FSubsonicEvent> InEvents,Audio::FDeviceId DeviceId)
```

[Разбор связанной реализации](symbols-0329.md#sym-328503)

Комментарий исходника

```
Create a collection definition with a valid transient Id for tracking
within the Subsonic System. Used to create and register definitions
outside of UObject reflection.
```

<a id="sym-328615"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::AddAction

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 201 · prototype

```
UE_INTERNAL UE_API FSubsonicEventActionDefinition * UE::Subsonic::Core::FSubsonicEventCollectionDefinition::AddAction(const FEventHandle & InHandle,int32 InsertIndex=INDEX_NONE)
```

Комментарий исходника

```
Adds action to event with handle if it exists. If insert index set to less than 0 (default), adds to end of collection array.
```

<a id="sym-328616"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::AddEvent

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 204 · prototype

```
UE_INTERNAL UE_API FSubsonicEvent * UE::Subsonic::Core::FSubsonicEventCollectionDefinition::AddEvent(const FGameplayTag & InTag={ },FSubsonicEvent NewEvent={})
```

Комментарий исходника

```
Adds event with given tag if does not yet exists. Returns pointer to new event if added, null if none added.
```

<a id="sym-328617"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::AssignId

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 208 · prototype

```
UE_API UE_INTERNAL void UE::Subsonic::Core::FSubsonicEventCollectionDefinition::AssignId()
```

Комментарий исходника

```
Assigns a universal CollectionId to the given collection.
```

<a id="sym-328618"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::ClearActions

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 212 · prototype

```
UE_INTERNAL UE_API bool UE::Subsonic::Core::FSubsonicEventCollectionDefinition::ClearActions(const FEventHandle & InHandle)
```

Комментарий исходника

```
Clears all actions under the given event
```

<a id="sym-328619"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::ClearEvents

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 215 · prototype

```
UE_INTERNAL UE_API void UE::Subsonic::Core::FSubsonicEventCollectionDefinition::ClearEvents()
```

Комментарий исходника

```
Removes all events in the given collection.
```

<a id="sym-328620"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::ContainsBinding

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 219 · prototype

```
UE_INTERNAL UE_API bool UE::Subsonic::Core::FSubsonicEventCollectionDefinition::ContainsBinding(FName EventName,FName ParameterName) const
```

Комментарий исходника

```
Returns true if binding exists with the given parameter name on either the collection or event with
the given name, false if not. Also returns false if event with the given name is not found.
```

<a id="sym-328621"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetOnStaleBindingsDetectedDelegate

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 224 · prototype

```
UE_INTERNAL UE_API BindingUtils::FOnStaleBindingsDetected & UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetOnStaleBindingsDetectedDelegate()
```

Комментарий исходника

```
Fired when a structural parameter change creates stale editor bindings.
The handler should show appropriate UI and return the desired response.
If unbound, stale bindings are removed automatically.
```

<a id="sym-328622"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::ContainsEvent

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 227 · prototype

```
UE_API bool UE::Subsonic::Core::FSubsonicEventCollectionDefinition::ContainsEvent(FName Name) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328510)

<a id="sym-328623"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::ContainsEvent

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 228 · prototype

```
UE_API bool UE::Subsonic::Core::FSubsonicEventCollectionDefinition::ContainsEvent(const FGameplayTag & EventTag) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328509)

<a id="sym-328624"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::ContainsEvent

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 229 · prototype

```
UE_API bool UE::Subsonic::Core::FSubsonicEventCollectionDefinition::ContainsEvent(const FEventHandle & InHandle) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328511)

<a id="sym-328625"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FindAction

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 232 · prototype

```
UE_API const FSubsonicEventActionDefinition * UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FindAction(const FActionHandle & InHandle) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328512)

Комментарий исходника

```
Returns pointer to action at handle if it exists
```

<a id="sym-328626"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FindEvent

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 235 · prototype

```
UE_API const FSubsonicEvent * UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FindEvent(FName Name) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328514)

Комментарий исходника

```
Returns event with the given name.
```

<a id="sym-328627"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FindEvent

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 236 · prototype

```
UE_API const FSubsonicEvent * UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FindEvent(const FGameplayTag & EventTag) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328513)

<a id="sym-328628"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FindEvent

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 237 · prototype

```
UE_API const FSubsonicEvent * UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FindEvent(const FEventHandle & InHandle) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328515)

<a id="sym-328629"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FindMutableAction

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 241 · prototype

```
UE_INTERNAL UE_API FSubsonicEventActionDefinition * UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FindMutableAction(const FActionHandle & InHandle)
```

Комментарий исходника

```
Returns pointer to action at handle if it exists
```

<a id="sym-328630"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FindMutableEvent

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 244 · prototype

```
UE_INTERNAL UE_API FSubsonicEvent * UE::Subsonic::Core::FSubsonicEventCollectionDefinition::FindMutableEvent(const FEventHandle & InHandle)
```

Комментарий исходника

```
Returns mutable pointer to event at handle if it exists
```

<a id="sym-328631"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetCollectionId

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 247 · prototype

```
UE_API uint32 UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetCollectionId() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328518)

<a id="sym-328632"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetEvents

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 249 · prototype

```
UE_API const TMap<FGameplayTag,FSubsonicEvent> & UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetEvents() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328519)

<a id="sym-328633"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetInvalidId

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 252 · prototype

```
UE_API uint32 UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetInvalidId()
```

[Разбор связанной реализации](symbols-0329.md#sym-328520)

Комментарий исходника

```
Returns Id of invalid (default constructed or unregistered/reset collection).
```

<a id="sym-328634"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetEventsPropertyName

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 255 · prototype

```
UE_API FName UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetEventsPropertyName()
```

[Разбор связанной реализации](symbols-0329.md#sym-328521)

<a id="sym-328635"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetParametersPropertyName

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 256 · prototype

```
UE_API FName UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetParametersPropertyName()
```

[Разбор связанной реализации](symbols-0329.md#sym-328522)

<a id="sym-328636"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetParameters

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 260 · prototype

```
UE_API const FInstancedPropertyBag & UE::Subsonic::Core::FSubsonicEventCollectionDefinition::GetParameters() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328523)

<a id="sym-328637"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::IsValid

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 263 · prototype

```
UE_API bool UE::Subsonic::Core::FSubsonicEventCollectionDefinition::IsValid() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328524)

<a id="sym-328638"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::Register

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 266 · prototype

```
UE_API UE_INTERNAL void UE::Subsonic::Core::FSubsonicEventCollectionDefinition::Register(const Core::FCollectionHandle & InHandle,Audio::FDeviceId InDeviceId)
```

Комментарий исходника

```
Register's the given collection with the SubsonicEventRegistry.
```

<a id="sym-328639"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::RemoveAction

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 270 · prototype

```
UE_INTERNAL UE_API bool UE::Subsonic::Core::FSubsonicEventCollectionDefinition::RemoveAction(const FActionHandle & InHandle)
```

Комментарий исходника

```
Removes action at given handle and returns if successful.
```

<a id="sym-328640"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::RemoveEvent

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 273 · prototype

```
UE_INTERNAL UE_API bool UE::Subsonic::Core::FSubsonicEventCollectionDefinition::RemoveEvent(const FEventHandle & InHandle)
```

Комментарий исходника

```
Removes event at given handle and returns if successful.
```

<a id="sym-328641"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::RemoveStaleBindings

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 279 · prototype

```
UE_INTERNAL UE_API bool UE::Subsonic::Core::FSubsonicEventCollectionDefinition::RemoveStaleBindings(const FCollectionHandle & ParentHandle,bool bPromptRemoval=false)
```

Комментарий исходника

```
Removes all stale property bindings. Defined as stale if type or
name of mapped property does not match that of target parameter.
If bPromptRemoval is set, delegate is executed enabling editors to
prompt user to cancel removal. Returns whether or not removal succeeded.
```

<a id="sym-328642"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::BindAllParameters

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 282 · prototype

```
UE_INTERNAL UE_API void UE::Subsonic::Core::FSubsonicEventCollectionDefinition::BindAllParameters()
```

Комментарий исходника

```
Binds all parameters across all events in the collection.
```

<a id="sym-328643"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::Unregister

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 286 · prototype

```
UE_API UE_INTERNAL void UE::Subsonic::Core::FSubsonicEventCollectionDefinition::Unregister()
```

Комментарий исходника

```
Unregisters collection, leaving it in clear, invalid state.
```

<a id="sym-328644"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::BindParameter

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 292 · prototype

```
UE_INTERNAL void UE::Subsonic::Core::FSubsonicEventCollectionDefinition::BindParameter(FName Parameter)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 420](symbols-0329.md#sym-328498)

<a id="sym-328645"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::UnbindParameter

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 293 · prototype

```
UE_INTERNAL void UE::Subsonic::Core::FSubsonicEventCollectionDefinition::UnbindParameter(FName Parameter)
```

Реализация для этой записи пока не установлена.

<a id="sym-328646"></a>

## UE::Subsonic::Core::FSubsonicEventCollectionDefinition::RemoveAllPropertyBindingsToParameter

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventCollection.h, строка 297 · prototype

```
UE_INTERNAL UE_API bool UE::Subsonic::Core::FSubsonicEventCollectionDefinition::RemoveAllPropertyBindingsToParameter(FName ParamName)
```

Комментарий исходника

```
Removes all editor bindings to the given parameter name from all actions
in all events. Returns whether or not any bindings were removed.
```

<a id="sym-328647"></a>

## UE::Subsonic::Core::ISubsonicEventSubscriberInterface::OnCollectionRegistered

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventSubscriberInterface.h, строка 29 · prototype

```
UE_API void UE::Subsonic::Core::ISubsonicEventSubscriberInterface::OnCollectionRegistered(const FCollectionHandle & InCollection)
```

[Разбор связанной реализации](symbols-0329.md#sym-328529)

<a id="sym-328648"></a>

## UE::Subsonic::Core::ISubsonicEventSubscriberInterface::OnCollectionUnregistered

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventSubscriberInterface.h, строка 30 · prototype

```
UE_API void UE::Subsonic::Core::ISubsonicEventSubscriberInterface::OnCollectionUnregistered(const FCollectionHandle & InCollection)
```

[Разбор связанной реализации](symbols-0329.md#sym-328530)

<a id="sym-328649"></a>

## UE::Subsonic::Core::ISubsonicEventSubscriberInterface::OnEventPreExecute

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventSubscriberInterface.h, строка 32 · prototype

```
UE_API void UE::Subsonic::Core::ISubsonicEventSubscriberInterface::OnEventPreExecute(const FSubsonicExecutor & InExecutor,const FEventHandle & InHandle)
```

[Разбор связанной реализации](symbols-0329.md#sym-328531)

<a id="sym-328650"></a>

## UE::Subsonic::Core::ISubsonicEventSubscriberInterface::OnEventPostExecute

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventSubscriberInterface.h, строка 33 · prototype

```
UE_API void UE::Subsonic::Core::ISubsonicEventSubscriberInterface::OnEventPostExecute(const FSubsonicExecutor & InExecutor,const FEventHandle & InHandle)
```

[Разбор связанной реализации](symbols-0329.md#sym-328532)

<a id="sym-328651"></a>

## UE::Subsonic::Core::ISubsonicEventSubscriberInterface::OnExecutorRegistered

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventSubscriberInterface.h, строка 35 · prototype

```
UE_API void UE::Subsonic::Core::ISubsonicEventSubscriberInterface::OnExecutorRegistered(const FSubsonicExecutor & InExecutor)
```

[Разбор связанной реализации](symbols-0329.md#sym-328533)

<a id="sym-328652"></a>

## UE::Subsonic::Core::ISubsonicEventSubscriberInterface::OnExecutorUnregistered

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventSubscriberInterface.h, строка 36 · prototype

```
UE_API void UE::Subsonic::Core::ISubsonicEventSubscriberInterface::OnExecutorUnregistered(const FSubsonicExecutor & InExecutor)
```

[Разбор связанной реализации](symbols-0329.md#sym-328534)

<a id="sym-328653"></a>

## UE::Subsonic::Core::ISubsonicEventSubscriberInterface::Register

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventSubscriberInterface.h, строка 39 · prototype

```
UE_API void UE::Subsonic::Core::ISubsonicEventSubscriberInterface::Register()
```

[Разбор связанной реализации](symbols-0329.md#sym-328535)

<a id="sym-328654"></a>

## UE::Subsonic::Core::ISubsonicEventSubscriberInterface::Unregister

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicEventSubscriberInterface.h, строка 40 · prototype

```
UE_API void UE::Subsonic::Core::ISubsonicEventSubscriberInterface::Unregister()
```

[Разбор связанной реализации](symbols-0329.md#sym-328536)

<a id="sym-328655"></a>

## UE::Subsonic::Core::FSubsonicExecutor::FSubsonicExecutor

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 44 · prototype

```
UE::Subsonic::Core::FSubsonicExecutor::FSubsonicExecutor()
```

[Разбор связанной реализации](symbols-0329.md#sym-328537)

<a id="sym-328656"></a>

## UE::Subsonic::Core::FSubsonicExecutor::FSubsonicExecutor

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 45 · prototype

```
UE::Subsonic::Core::FSubsonicExecutor::FSubsonicExecutor(const FSubsonicExecutor &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-328657"></a>

## UE::Subsonic::Core::FSubsonicExecutor::FSubsonicExecutor

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 46 · prototype

```
UE::Subsonic::Core::FSubsonicExecutor::FSubsonicExecutor(FSubsonicExecutor &&)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-328658"></a>

## UE::Subsonic::Core::FSubsonicExecutor::operator =

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 47 · prototype

```
FSubsonicExecutor & UE::Subsonic::Core::FSubsonicExecutor::operator =(const FSubsonicExecutor & InOther)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-328659"></a>

## UE::Subsonic::Core::FSubsonicExecutor::operator =

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 48 · prototype

```
FSubsonicExecutor & UE::Subsonic::Core::FSubsonicExecutor::operator =(FSubsonicExecutor && InOther)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-328660"></a>

## UE::Subsonic::Core::FSubsonicExecutor::~FSubsonicExecutor

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 51 · prototype

```
UE::Subsonic::Core::FSubsonicExecutor::~FSubsonicExecutor()
```

[Разбор связанной реализации](symbols-0329.md#sym-328538)

<a id="sym-328661"></a>

## UE::Subsonic::Core::FSubsonicExecutor::ICollectionAccessor::~ICollectionAccessor

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 55 · prototype

```
UE::Subsonic::Core::FSubsonicExecutor::ICollectionAccessor::~ICollectionAccessor()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-328662"></a>

## UE::Subsonic::Core::FSubsonicExecutor::ICollectionAccessor::GetDefinition

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 57 · prototype

```
const FSubsonicEventCollectionDefinition * UE::Subsonic::Core::FSubsonicExecutor::ICollectionAccessor::GetDefinition() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-328663"></a>

## UE::Subsonic::Core::FSubsonicExecutor::ICollectionAccessor::GetHandle

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 58 · prototype

```
FCollectionHandle UE::Subsonic::Core::FSubsonicExecutor::ICollectionAccessor::GetHandle() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-328664"></a>

## UE::Subsonic::Core::FSubsonicExecutor::Create

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 62 · prototype

```
UE_API TSharedRef<FSubsonicExecutor> UE::Subsonic::Core::FSubsonicExecutor::Create(Audio::FDeviceId InDeviceId,FCollectionAccessorPtr && CollectionPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-328665"></a>

## UE::Subsonic::Core::FSubsonicExecutor::ExecuteEvent

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 64 · prototype

```
UE_API bool UE::Subsonic::Core::FSubsonicExecutor::ExecuteEvent(FName EventName) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328544)

<a id="sym-328666"></a>

## UE::Subsonic::Core::FSubsonicExecutor::GetInvalidId

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 66 · prototype

```
UE_API uint32 UE::Subsonic::Core::FSubsonicExecutor::GetInvalidId()
```

[Разбор связанной реализации](symbols-0329.md#sym-328545)

<a id="sym-328667"></a>

## UE::Subsonic::Core::FSubsonicExecutor::GetCollection

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 68 · prototype

```
UE_API const FSubsonicEventCollectionDefinition * UE::Subsonic::Core::FSubsonicExecutor::GetCollection() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328540)

<a id="sym-328668"></a>

## UE::Subsonic::Core::FSubsonicExecutor::GetCollectionHandle

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 69 · prototype

```
UE_API FCollectionHandle UE::Subsonic::Core::FSubsonicExecutor::GetCollectionHandle() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328541)

<a id="sym-328669"></a>

## UE::Subsonic::Core::FSubsonicExecutor::GetDeviceId

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 70 · prototype

```
UE_API Audio::FDeviceId UE::Subsonic::Core::FSubsonicExecutor::GetDeviceId() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328542)

<a id="sym-328670"></a>

## UE::Subsonic::Core::FSubsonicExecutor::GetId

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 71 · prototype

```
UE_API uint32 UE::Subsonic::Core::FSubsonicExecutor::GetId() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328543)

<a id="sym-328671"></a>

## UE::Subsonic::Core::FSubsonicExecutor::IsValid

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 73 · prototype

```
UE_API bool UE::Subsonic::Core::FSubsonicExecutor::IsValid() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328546)

<a id="sym-328672"></a>

## UE::Subsonic::Core::FSubsonicExecutor::ToString

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 75 · prototype

```
UE_API FString UE::Subsonic::Core::FSubsonicExecutor::ToString() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328551)

<a id="sym-328673"></a>

## UE::Subsonic::Core::FSubsonicExecutor::Unregister

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 77 · prototype

```
UE_API void UE::Subsonic::Core::FSubsonicExecutor::Unregister()
```

[Разбор связанной реализации](symbols-0329.md#sym-328548)

<a id="sym-328674"></a>

## UE::Subsonic::Core::FSubsonicExecutor::SetParameters

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 81 · prototype

```
UE_API void UE::Subsonic::Core::FSubsonicExecutor::SetParameters(FSubsonicParameterStore InParams)
```

[Разбор связанной реализации](symbols-0329.md#sym-328549)

Комментарий исходника

```
Sets trigger-time parameters on this executor. Actions will merge these with their
authored parameters when Execute() is called. Cleared on Unregister().
```

<a id="sym-328675"></a>

## UE::Subsonic::Core::FSubsonicExecutor::GetParameters

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 84 · prototype

```
UE_API const FSubsonicParameterStore & UE::Subsonic::Core::FSubsonicExecutor::GetParameters() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328550)

Комментарий исходника

```
Returns the current trigger-time parameter store.
```

<a id="sym-328676"></a>

## UE::Subsonic::Core::FSubsonicExecutor::Register

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 87 · prototype

```
void UE::Subsonic::Core::FSubsonicExecutor::Register()
```

[Разбор связанной реализации](symbols-0329.md#sym-328547)

<a id="sym-328677"></a>

## UE::Subsonic::Core::FExecutorScopeKey::FExecutorScopeKey

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 111 · prototype

```
UE::Subsonic::Core::FExecutorScopeKey::FExecutorScopeKey()
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-328678"></a>

## UE::Subsonic::Core::FExecutorScopeKey::FExecutorScopeKey

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 112 · function

```
UE::Subsonic::Core::FExecutorScopeKey::FExecutorScopeKey(const FSubsonicExecutor & InExecutor)
```

AST · строки 112–119

```
113 Инициализирует — : ExecutorId(InExecutor.GetId()) , DeviceId(InExecutor.GetDeviceId()) #if !NO_LOGGING , CollectionHandle(InExecutor.GetCollectionHandle())
118 Пустое тело функции.
```

<a id="sym-328679"></a>

## UE::Subsonic::Core::GetTypeHash

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 121 · function

```
uint32 UE::Subsonic::Core::GetTypeHash(const FExecutorScopeKey & Key)
```

AST · строки 121–124

```
123 Возвращает HashCombineFast(Key.ExecutorId, GetTypeHash(Key.DeviceId))
```

<a id="sym-328680"></a>

## UE::Subsonic::Core::operator ==

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 126 · function

```
bool UE::Subsonic::Core::operator ==(const FExecutorScopeKey & A,const FExecutorScopeKey & B)
```

AST · строки 126–129

```
128 Возвращает A.ExecutorId == B.ExecutorId && A.DeviceId == B.DeviceId
```

<a id="sym-328681"></a>

## UE::Subsonic::Core::FExecutorScopeKey::ToString

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicExecutor.h, строка 131 · function

```
FString UE::Subsonic::Core::FExecutorScopeKey::ToString() const
```

AST · строки 131–138

```
133 Ветка препроцессора — #if NO_LOGGING
134   Возвращает FString::Printf(TEXT("ExecId: %u, AudioDevice Id: %u"), ExecutorId, DeviceId)
135   Ветка препроцессора — #else // !NO_LOGGING
136     Возвращает FString::Printf(TEXT("%s [ExecId: %u, AudioDevice Id: %u]"), *CollectionHandle.ToString(), ExecutorId, DeviceId)
```

<a id="sym-328682"></a>

## UE::Subsonic::Core::FCollectionHandle::GetInvalidId

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicHandles.h, строка 26 · prototype

```
UE_API uint32 UE::Subsonic::Core::FCollectionHandle::GetInvalidId()
```

[Разбор связанной реализации](symbols-0329.md#sym-328552)

Комментарий исходника

```
Returns invalid Id of a handle
```

<a id="sym-328683"></a>

## UE::Subsonic::Core::GetTypeHash

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicHandles.h, строка 31 · function

```
uint32 UE::Subsonic::Core::GetTypeHash(const FCollectionHandle & Handle)
```

AST · строки 31–34

```
33 Возвращает Handle.CollectionId
```

<a id="sym-328684"></a>

## UE::Subsonic::Core::operator ==

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicHandles.h, строка 36 · function

```
bool UE::Subsonic::Core::operator ==(const FCollectionHandle & A,const FCollectionHandle & B)
```

Результат определяет оператор == для левого операнда A.CollectionId и правого операнда B.CollectionId.

AST · строки 36–39

```
38 Возвращает A.CollectionId == B.CollectionId
```

<a id="sym-328685"></a>

## UE::Subsonic::Core::FCollectionHandle::ToString

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicHandles.h, строка 41 · prototype

```
UE_API FString UE::Subsonic::Core::FCollectionHandle::ToString() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328553)

<a id="sym-328686"></a>

## UE::Subsonic::Core::GetTypeHash

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicHandles.h, строка 52 · function

```
uint32 UE::Subsonic::Core::GetTypeHash(const FEventHandle & Handle)
```

AST · строки 52–55

```
54 Возвращает HashCombineFast(GetTypeHash(Handle.Collection), GetTypeHash(Handle.EventName))
```

<a id="sym-328687"></a>

## UE::Subsonic::Core::operator ==

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicHandles.h, строка 57 · function

```
bool UE::Subsonic::Core::operator ==(const FEventHandle & A,const FEventHandle & B)
```

AST · строки 57–60

```
59 Возвращает A.Collection == B.Collection && A.EventName == B.EventName
```

<a id="sym-328688"></a>

## UE::Subsonic::Core::FEventHandle::ToString

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicHandles.h, строка 62 · prototype

```
UE_API FString UE::Subsonic::Core::FEventHandle::ToString() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328554)

<a id="sym-328689"></a>

## UE::Subsonic::Core::GetTypeHash

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicHandles.h, строка 73 · function

```
uint32 UE::Subsonic::Core::GetTypeHash(const FActionHandle & Handle)
```

AST · строки 73–76

```
75 Возвращает HashCombineFast(GetTypeHash(Handle.Event), GetTypeHash(Handle.Index))
```

<a id="sym-328690"></a>

## UE::Subsonic::Core::operator ==

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicHandles.h, строка 78 · function

```
bool UE::Subsonic::Core::operator ==(const FActionHandle & A,const FActionHandle & B)
```

AST · строки 78–81

```
80 Возвращает A.Event == B.Event && A.Index == B.Index
```

<a id="sym-328691"></a>

## UE::Subsonic::Core::FActionHandle::ToString

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicHandles.h, строка 83 · prototype

```
UE_API FString UE::Subsonic::Core::FActionHandle::ToString() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328555)

<a id="sym-328692"></a>

## UE::Subsonic::FSubsonicParameterStore::HasParameter

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicParameterStore.h, строка 21 · prototype

```
UE_API bool UE::Subsonic::FSubsonicParameterStore::HasParameter(FName Name) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328556)

<a id="sym-328693"></a>

## UE::Subsonic::FSubsonicParameterStore::RemoveParameter

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicParameterStore.h, строка 22 · prototype

```
UE_API void UE::Subsonic::FSubsonicParameterStore::RemoveParameter(FName Name)
```

[Разбор связанной реализации](symbols-0329.md#sym-328557)

<a id="sym-328694"></a>

## UE::Subsonic::FSubsonicParameterStore::Reset

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicParameterStore.h, строка 23 · prototype

```
UE_API void UE::Subsonic::FSubsonicParameterStore::Reset()
```

[Разбор связанной реализации](symbols-0329.md#sym-328558)

<a id="sym-328695"></a>

## UE::Subsonic::FSubsonicParameterStore::IsEmpty

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicParameterStore.h, строка 24 · prototype

```
UE_API bool UE::Subsonic::FSubsonicParameterStore::IsEmpty() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328559)

<a id="sym-328696"></a>

## UE::Subsonic::FSubsonicParameterStore::MergeFrom

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicParameterStore.h, строка 28 · prototype

```
UE_API void UE::Subsonic::FSubsonicParameterStore::MergeFrom(const FSubsonicParameterStore & Other)
```

[Разбор связанной реализации](symbols-0329.md#sym-328560)

Комментарий исходника

```
Overlay: properties in Other are added to this store and their values overwrite any
existing values with the same name.
```

<a id="sym-328697"></a>

## UE::Subsonic::Core::TSubscriberDataStore::Empty

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 27 · function

```
void UE::Subsonic::Core::TSubscriberDataStore::Empty()
```

AST · строки 27–31

```
29 Вызывает GlobalStore.Empty()
30 Вызывает ExecutorDataStore.Empty()
```

<a id="sym-328698"></a>

## UE::Subsonic::Core::TSubscriberDataStore::Empty

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 35 · function

```
void UE::Subsonic::Core::TSubscriberDataStore::Empty(TFunctionRef<void (FName,DataType &)> ReleaseFunc)
```

AST · строки 35–45

```
37 Вызывает ForEach(ReleaseFunc)
39 Объявляет — auto IterPairs = [this, &ReleaseFunc](FKeyDataMapPair& Pair) { ForEach(Pair.Key, ReleaseFunc); };
43 Вызывает Algo::ForEach(ExecutorDataStore, IterPairs)
44 Вызывает Empty()
```

<a id="sym-328699"></a>

## UE::Subsonic::Core::TSubscriberDataStore::Empty::__anon98a0fc8b0102

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 40 · function

```
UE::Subsonic::Core::TSubscriberDataStore::Empty::__anon98a0fc8b0102(FKeyDataMapPair& Pair)
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — [this, &ReleaseFunc]
41 Вызывает ForEach(Pair.Key, ReleaseFunc)
```

<a id="sym-328700"></a>

## UE::Subsonic::Core::TSubscriberDataStore::Find

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 48 · function

```
DataType * UE::Subsonic::Core::TSubscriberDataStore::Find(FName GlobalName)
```

Возвращает результат GlobalStore.Find с аргументами GlobalName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает GlobalStore.Find(GlobalName)
```

<a id="sym-328701"></a>

## UE::Subsonic::Core::TSubscriberDataStore::Find

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 54 · function

```
const DataType * UE::Subsonic::Core::TSubscriberDataStore::Find(FName GlobalName) const
```

Возвращает результат GlobalStore.Find с аргументами GlobalName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает GlobalStore.Find(GlobalName)
```

<a id="sym-328702"></a>

## UE::Subsonic::Core::TSubscriberDataStore::Find

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 60 · function

```
DataType * UE::Subsonic::Core::TSubscriberDataStore::Find(const FExecutorScopeKey & Key,FName Name)
```

AST · строки 60–68

```
62 Если (FDataMap* Map = ExecutorDataStore.Find(Key))
64   Возвращает Map->Find(Name)
67 Возвращает nullptr
```

<a id="sym-328703"></a>

## UE::Subsonic::Core::TSubscriberDataStore::Find

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 71 · function

```
const DataType * UE::Subsonic::Core::TSubscriberDataStore::Find(const FExecutorScopeKey & Key,FName Name) const
```

AST · строки 71–79

```
73 Если (const FDataMap* Map = ExecutorDataStore.Find(Key))
75   Возвращает Map->Find(Name)
78 Возвращает nullptr
```

<a id="sym-328704"></a>

## UE::Subsonic::Core::TSubscriberDataStore::FindOrAdd

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 83 · function

```
DataType & UE::Subsonic::Core::TSubscriberDataStore::FindOrAdd(FName Name)
```

Возвращает результат GlobalStore.FindOrAdd с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 83–86

```
85 Возвращает GlobalStore.FindOrAdd(Name)
```

<a id="sym-328705"></a>

## UE::Subsonic::Core::TSubscriberDataStore::FindOrAdd

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 89 · function

```
DataType & UE::Subsonic::Core::TSubscriberDataStore::FindOrAdd(const FExecutorScopeKey & Key,FName Name)
```

Границы Ctags · строки 89–93

```
91 Объявляет — FDataMap& Map = ExecutorDataStore.FindOrAdd(Key);
92 Возвращает Map.FindOrAdd(Name)
```

<a id="sym-328706"></a>

## UE::Subsonic::Core::TSubscriberDataStore::ForEach

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 96 · function

```
void UE::Subsonic::Core::TSubscriberDataStore::ForEach(const FExecutorScopeKey & InKey,TFunctionRef<void (FName,DataType &)> InFunc)
```

AST · строки 96–103

```
98 Если (FDataMap* Map = ExecutorDataStore.Find(InKey))
100   Объявляет — auto FuncOnValues = [&InFunc](FNameDataPair& Pair) { InFunc(Pair.Key, Pair.Value); };
101   Вызывает Algo::ForEach(*Map, FuncOnValues)
```

<a id="sym-328707"></a>

## UE::Subsonic::Core::TSubscriberDataStore::ForEach::__anon98a0fc8b0202

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 100 · function

```
UE::Subsonic::Core::TSubscriberDataStore::ForEach::__anon98a0fc8b0202(FNameDataPair& Pair)
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — [&InFunc]
100 Вызывает InFunc(Pair.Key, Pair.Value)
```

<a id="sym-328708"></a>

## UE::Subsonic::Core::TSubscriberDataStore::ForEach

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 106 · function

```
void UE::Subsonic::Core::TSubscriberDataStore::ForEach(const FExecutorScopeKey & InKey,TFunctionRef<void (FName,DataType &)> InFunc) const
```

AST · строки 106–113

```
108 Если (const FDataMap* Map = ExecutorDataStore.Find(InKey))
110   Объявляет — auto FuncOnValues = [&InFunc](const FNameDataPair& Pair) { InFunc(Pair.Key, Pair.Value); };
111   Вызывает Algo::ForEach(*Map, FuncOnValues)
```

<a id="sym-328709"></a>

## UE::Subsonic::Core::TSubscriberDataStore::ForEach::__anon98a0fc8b0302

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 110 · function

```
UE::Subsonic::Core::TSubscriberDataStore::ForEach::__anon98a0fc8b0302(const FNameDataPair& Pair)
```

Лямбда AST · строки 110–110

```
110 Захват лямбды — [&InFunc]
110 Вызывает InFunc(Pair.Key, Pair.Value)
```

<a id="sym-328710"></a>

## UE::Subsonic::Core::TSubscriberDataStore::ForEach

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 116 · function

```
void UE::Subsonic::Core::TSubscriberDataStore::ForEach(TFunctionRef<void (const FExecutorScopeKey &,const FName &,DataType &)> InFunc)
```

AST · строки 116–126

```
118 Объявляет — auto FuncOnPairs = [&InFunc](FKeyDataMapPair& MapPair) { Algo::ForEach(MapPair.Value, [&](TPair<FName, DataType>& DataPair) { InFunc(MapPair.Key, DataPair.Key, DataPair.Value); }); };
125 Вызывает Algo::ForEach(ExecutorDataStore, FuncOnPairs)
```

<a id="sym-328711"></a>

## UE::Subsonic::Core::TSubscriberDataStore::ForEach::__anon98a0fc8b0402

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 119 · function

```
UE::Subsonic::Core::TSubscriberDataStore::ForEach::__anon98a0fc8b0402(FKeyDataMapPair& MapPair)
```

Лямбда AST · строки 119–124

```
118 Захват лямбды — [&InFunc]
120 Вызывает Algo::ForEach(MapPair.Value, [&](TPair<FName, DataType>& DataPair) { InFunc(MapPair.Key, DataPair.Key, DataPair.Value); })
```

<a id="sym-328712"></a>

## UE::Subsonic::Core::TSubscriberDataStore::ForEach::__anon98a0fc8b0402::__anon98a0fc8b0502

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 121 · function

```
UE::Subsonic::Core::TSubscriberDataStore::ForEach::__anon98a0fc8b0402::__anon98a0fc8b0502(TPair<FName, DataType>& DataPair)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [&]
122 Вызывает InFunc(MapPair.Key, DataPair.Key, DataPair.Value)
```

<a id="sym-328713"></a>

## UE::Subsonic::Core::TSubscriberDataStore::ForEach

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 129 · function

```
void UE::Subsonic::Core::TSubscriberDataStore::ForEach(TFunctionRef<void (const FExecutorScopeKey &,const FName &,const DataType &)> InFunc) const
```

AST · строки 129–139

```
131 Объявляет — auto FuncOnPairs = [&InFunc](const FKeyDataMapPair& MapPair) { Algo::ForEach(MapPair.Value, [&](const TPair<FName, DataType>& DataPair) { InFunc(MapPair.Key, DataPair.Key, DataPair.Value); }); };
138 Вызывает Algo::ForEach(ExecutorDataStore, FuncOnPairs)
```

<a id="sym-328714"></a>

## UE::Subsonic::Core::TSubscriberDataStore::ForEach::__anon98a0fc8b0602

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 132 · function

```
UE::Subsonic::Core::TSubscriberDataStore::ForEach::__anon98a0fc8b0602(const FKeyDataMapPair& MapPair)
```

Лямбда AST · строки 132–137

```
131 Захват лямбды — [&InFunc]
133 Вызывает Algo::ForEach(MapPair.Value, [&](const TPair<FName, DataType>& DataPair) { InFunc(MapPair.Key, DataPair.Key, DataPair.Value); })
```

<a id="sym-328715"></a>

## UE::Subsonic::Core::TSubscriberDataStore::ForEach::__anon98a0fc8b0602::__anon98a0fc8b0702

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 134 · function

```
UE::Subsonic::Core::TSubscriberDataStore::ForEach::__anon98a0fc8b0602::__anon98a0fc8b0702(const TPair<FName, DataType>& DataPair)
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — [&]
135 Вызывает InFunc(MapPair.Key, DataPair.Key, DataPair.Value)
```

<a id="sym-328716"></a>

## UE::Subsonic::Core::TSubscriberDataStore::ForEach

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 142 · function

```
void UE::Subsonic::Core::TSubscriberDataStore::ForEach(TFunctionRef<void (FName,DataType &)> InFunc)
```

AST · строки 142–146

```
144 Объявляет — auto FuncOnValues = [&InFunc](FNameDataPair& Pair) { InFunc(Pair.Key, Pair.Value); };
145 Вызывает Algo::ForEach(GlobalStore, FuncOnValues)
```

<a id="sym-328717"></a>

## UE::Subsonic::Core::TSubscriberDataStore::ForEach::__anon98a0fc8b0802

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 144 · function

```
UE::Subsonic::Core::TSubscriberDataStore::ForEach::__anon98a0fc8b0802(FNameDataPair& Pair)
```

Лямбда AST · строки 144–144

```
144 Захват лямбды — [&InFunc]
144 Вызывает InFunc(Pair.Key, Pair.Value)
```

<a id="sym-328718"></a>

## UE::Subsonic::Core::TSubscriberDataStore::ForEach

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 149 · function

```
void UE::Subsonic::Core::TSubscriberDataStore::ForEach(TFunctionRef<void (FName,const DataType &)> InFunc) const
```

AST · строки 149–153

```
151 Объявляет — auto FuncOnValues = [&InFunc](const FNameDataPair& Pair) { InFunc(Pair.Key, Pair.Value); };
152 Вызывает Algo::ForEach(GlobalStore, FuncOnValues)
```

<a id="sym-328719"></a>

## UE::Subsonic::Core::TSubscriberDataStore::ForEach::__anon98a0fc8b0902

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 151 · function

```
UE::Subsonic::Core::TSubscriberDataStore::ForEach::__anon98a0fc8b0902(const FNameDataPair& Pair)
```

Лямбда AST · строки 151–151

```
151 Захват лямбды — [&InFunc]
151 Вызывает InFunc(Pair.Key, Pair.Value)
```

<a id="sym-328720"></a>

## UE::Subsonic::Core::TSubscriberDataStore::Remove

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 156 · function

```
int32 UE::Subsonic::Core::TSubscriberDataStore::Remove(FName Name)
```

Возвращает результат GlobalStore.Remove с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает GlobalStore.Remove(Name)
```

<a id="sym-328721"></a>

## UE::Subsonic::Core::TSubscriberDataStore::Remove

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 162 · function

```
int32 UE::Subsonic::Core::TSubscriberDataStore::Remove(const FExecutorScopeKey & Key,FName Name)
```

AST · строки 162–175

```
164 Объявляет — int32 NumRemoved = 0;
165 Если (FDataMap* Data = ExecutorDataStore.Find(Key))
167   Записывает в NumRemoved значение Data->Remove(Name)
168   Если (Data->IsEmpty())
170     Вызывает ExecutorDataStore.Remove(Key)
174 Возвращает NumRemoved
```

<a id="sym-328722"></a>

## UE::Subsonic::Core::TSubscriberDataStore::Remove

Plugins/Experimental/Subsonic/Source/SubsonicCore/Public/SubsonicSubscriberDataStore.h, строка 178 · function

```
int32 UE::Subsonic::Core::TSubscriberDataStore::Remove(const FExecutorScopeKey & Key)
```

Возвращает результат ExecutorDataStore.Remove с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает ExecutorDataStore.Remove(Key)
```

<a id="sym-328723"></a>

## UE::Subsonic::AssetDefinitionsPrivate::GetSlateBrushSafe

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicAssetDefinitions.cpp, строка 18 · function

```
const FSlateBrush & UE::Subsonic::AssetDefinitionsPrivate::GetSlateBrushSafe(FName InName)
```

Границы Ctags · строки 18–37

```
20 Объявляет — const ISlateStyle* Style = FSlateStyleRegistry::FindSlateStyle("SubsonicStyle");
21 Если (ensureMsgf(Style, TEXT("Missing slate style 'SubsonicStyle'")))
23   Объявляет — const FSlateBrush* Brush = Style->GetBrush(InName);
24   Если (ensureMsgf(Brush, TEXT("Missing brush '%s'"), *InName.ToString()))
26     Возвращает *Brush
30 Если (const FSlateBrush* NoBrush = FAppStyle::GetBrush("NoBrush"))
32   Возвращает *NoBrush
35 Объявляет — static const FSlateBrush NullBrush;
36 Возвращает NullBrush
```

<a id="sym-328724"></a>

## UE::Subsonic::AssetDefinitionsPrivate::GetClassBrush

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicAssetDefinitions.cpp, строка 39 · function

```
const FSlateBrush * UE::Subsonic::AssetDefinitionsPrivate::GetClassBrush(const FAssetData & InAssetData,FName InClassName,bool bIsThumbnail=false)
```

AST · строки 39–44

```
41 Объявляет — FString BrushName = FString::Printf(TEXT("SubsonicEditor.%s"), *InClassName.ToString());
42 Обновляет BrushName операцией += с bIsThumbnail ? TEXT(".Thumbnail") : TEXT(".Icon")
43 Возвращает &GetSlateBrushSafe(*BrushName)
```

<a id="sym-328725"></a>

## UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetAssetColor

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicAssetDefinitions.cpp, строка 47 · function

```
FLinearColor UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetAssetColor() const
```

AST · строки 47–55

```
49 Если (const ISlateStyle* SubsonicStyle = FSlateStyleRegistry::FindSlateStyle("SubsonicStyle"))
51   Возвращает SubsonicStyle->GetColor("SubsonicEventCollection.Color").ToFColorSRGB()
54 Возвращает FColor::White
```

<a id="sym-328726"></a>

## UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetAssetClass

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicAssetDefinitions.cpp, строка 57 · function

```
TSoftClassPtr<UObject> UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetAssetClass() const
```

Возвращает результат USubsonicEventCollection::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает USubsonicEventCollection::StaticClass()
```

<a id="sym-328727"></a>

## UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetAssetCategories

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicAssetDefinitions.cpp, строка 62 · function

```
TConstArrayView<FAssetCategoryPath> UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetAssetCategories() const
```

AST · строки 62–69

```
64 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, LOCTEXT("AssetSoundSubsonicSubMenu", "Experimental")) };
68 Возвращает Categories
```

<a id="sym-328728"></a>

## UE::Subsonic::UAssetDefinition_SubsonicEventCollection::OpenAssets

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicAssetDefinitions.cpp, строка 71 · function

```
EAssetCommandResult UE::Subsonic::UAssetDefinition_SubsonicEventCollection::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 71–85

```
73 Объявляет — using namespace Editor;
75 Перебор — for (const FAssetData& AssetData : OpenArgs.Assets)
77   Если (USubsonicEventCollection* Collection = Cast<USubsonicEventCollection>(AssetData.GetAsset()))
79     Объявляет — TSharedRef<FEventCollectionEditor> NewEditor = MakeShared<FEventCollectionEditor>();
80     Вызывает NewEditor->Init(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, *Collection)
84 Возвращает EAssetCommandResult::Handled
```

<a id="sym-328729"></a>

## UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetThumbnailBrush

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicAssetDefinitions.cpp, строка 87 · function

```
const FSlateBrush * UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 87–95

```
89 Если (const FSlateBrush* ClassBrush = AssetDefinitionsPrivate::GetClassBrush(InAssetData, InClassName, true /* bIsThumbnail */))
91   Возвращает ClassBrush
94 Возвращает Super::GetThumbnailBrush(InAssetData, InClassName)
```

<a id="sym-328730"></a>

## UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetIconBrush

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicAssetDefinitions.cpp, строка 97 · function

```
const FSlateBrush * UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 97–105

```
99 Если (const FSlateBrush* ClassBrush = AssetDefinitionsPrivate::GetClassBrush(InAssetData, InClassName))
101   Возвращает ClassBrush
104 Возвращает Super::GetIconBrush(InAssetData, InClassName)
```

<a id="sym-328731"></a>

## UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetThumbnailActionOverlay

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicAssetDefinitions.cpp, строка 107 · function

```
bool UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetThumbnailActionOverlay(const FAssetData & InAssetData,FAssetActionThumbnailOverlayInfo & OutActionOverlayInfo) const
```

Возвращает результат Super::GetThumbnailActionOverlay с аргументами InAssetData, OutActionOverlayInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает Super::GetThumbnailActionOverlay(InAssetData, OutActionOverlayInfo)
```

<a id="sym-328732"></a>

## UE::Subsonic::UAssetDefinition_SubsonicEventCollection::ActivateAssets

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicAssetDefinitions.cpp, строка 112 · function

```
EAssetCommandResult UE::Subsonic::UAssetDefinition_SubsonicEventCollection::ActivateAssets(const FAssetActivateArgs & ActivateArgs) const
```

Возвращает результат Super::ActivateAssets с аргументами ActivateArgs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает Super::ActivateAssets(ActivateArgs)
```

<a id="sym-328733"></a>

## UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetAssetActionButtonExtensions

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicAssetDefinitions.cpp, строка 117 · function

```
void UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetAssetActionButtonExtensions(const FAssetData & InAssetData,TArray<FAssetButtonActionExtension> & OutExtensions) const
```

Передаёт управление Super::GetAssetActionButtonExtensions с аргументами InAssetData, OutExtensions. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает Super::GetAssetActionButtonExtensions(InAssetData, OutExtensions)
```

<a id="sym-328734"></a>

## UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetAssetDisplayName

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicAssetDefinitions.h, строка 19 · function

```
FText UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_SubsonicEventCollection", "Subsonic Event Collection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_SubsonicEventCollection", "Subsonic Event Collection")
```

<a id="sym-328735"></a>

## UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetAssetColor

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicAssetDefinitions.h, строка 20 · prototype

```
FLinearColor UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328725)

<a id="sym-328736"></a>

## UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetAssetClass

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicAssetDefinitions.h, строка 21 · prototype

```
TSoftClassPtr<UObject> UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328726)

<a id="sym-328737"></a>

## UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetAssetCategories

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicAssetDefinitions.h, строка 22 · prototype

```
TConstArrayView<FAssetCategoryPath> UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328727)

<a id="sym-328738"></a>

## UE::Subsonic::UAssetDefinition_SubsonicEventCollection::OpenAssets

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicAssetDefinitions.h, строка 23 · prototype

```
EAssetCommandResult UE::Subsonic::UAssetDefinition_SubsonicEventCollection::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328728)

<a id="sym-328739"></a>

## UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetThumbnailActionOverlay

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicAssetDefinitions.h, строка 25 · prototype

```
bool UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetThumbnailActionOverlay(const FAssetData & InAssetData,FAssetActionThumbnailOverlayInfo & OutActionOverlayInfo) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328731)

<a id="sym-328740"></a>

## UE::Subsonic::UAssetDefinition_SubsonicEventCollection::ActivateAssets

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicAssetDefinitions.h, строка 26 · prototype

```
EAssetCommandResult UE::Subsonic::UAssetDefinition_SubsonicEventCollection::ActivateAssets(const FAssetActivateArgs & ActivateArgs) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328732)

<a id="sym-328741"></a>

## UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetAssetActionButtonExtensions

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicAssetDefinitions.h, строка 27 · prototype

```
void UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetAssetActionButtonExtensions(const FAssetData & InAssetData,TArray<FAssetButtonActionExtension> & OutExtensions) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328733)

<a id="sym-328742"></a>

## UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetThumbnailBrush

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicAssetDefinitions.h, строка 29 · prototype

```
const FSlateBrush * UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328729)

<a id="sym-328743"></a>

## UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetIconBrush

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicAssetDefinitions.h, строка 30 · prototype

```
const FSlateBrush * UE::Subsonic::UAssetDefinition_SubsonicEventCollection::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328730)

<a id="sym-328744"></a>

## UE::Subsonic::Editor::FModule::ICollectionViewEntryBase::~ICollectionViewEntryBase

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEditorModule.cpp, строка 15 · prototype

```
UE::Subsonic::Editor::FModule::ICollectionViewEntryBase::~ICollectionViewEntryBase()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-328745"></a>

## UE::Subsonic::Editor::FModule::FCollectionViewEntry::FCollectionViewEntry

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEditorModule.cpp, строка 23 · function

```
UE::Subsonic::Editor::FModule::FCollectionViewEntry::FCollectionViewEntry(FPropertyEditorModule & PropertyModule)
```

AST · строки 23–31

```
25 Объявляет — UClass* ViewClass = TViewClass::StaticClass();
26 Вызывает check(ViewClass)
27 Записывает в ClassName значение ViewClass->GetFName()
28 Вызывает PropertyModule.RegisterCustomClassLayout( ClassName, FOnGetDetailCustomizationInstance::CreateLambda([]() { return MakeShared<TCustomizationClass>(); }))
```

<a id="sym-328746"></a>

## UE::Subsonic::Editor::FModule::FCollectionViewEntry::FCollectionViewEntry::__anon1ab49b920102

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEditorModule.cpp, строка 30 · function

```
UE::Subsonic::Editor::FModule::FCollectionViewEntry::FCollectionViewEntry::__anon1ab49b920102()
```

Лямбда AST · строки 30–30

```
30 Захват лямбды — []
30 Возвращает MakeShared<TCustomizationClass>()
```

<a id="sym-328747"></a>

## UE::Subsonic::Editor::FModule::FCollectionViewEntry::~FCollectionViewEntry

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEditorModule.cpp, строка 34 · function

```
UE::Subsonic::Editor::FModule::FCollectionViewEntry::~FCollectionViewEntry()
```

AST · строки 34–40

```
36 Если (FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
38   Вызывает PropertyModule->UnregisterCustomClassLayout(ClassName)
```

<a id="sym-328748"></a>

## UE::Subsonic::Editor::FModule::FCollectionViewEntry::Register

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEditorModule.cpp, строка 42 · function

```
FViewEntryPtr UE::Subsonic::Editor::FModule::FCollectionViewEntry::Register(FPropertyEditorModule & PropertyModule)
```

AST · строки 42–45

```
44 Возвращает FViewEntryPtr(new FCollectionViewEntry<TViewClass, TCustomizationClass>(PropertyModule))
```

<a id="sym-328749"></a>

## UE::Subsonic::Editor::FModule::StartupModule

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEditorModule.cpp, строка 51 · function

```
void UE::Subsonic::Editor::FModule::StartupModule()
```

AST · строки 51–61

```
55 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
56 Вызывает CollectionViewEntries.Add(FCollectionViewEntry<USubsonicEventTreeDetailsView, FEventTreeSelectionDetailCustomization>::Register(PropertyModule))
57 Вызывает CollectionViewEntries.Add(FCollectionViewEntry<USubsonicCollectionParametersView, FCollectionParametersDetailCustomization>::Register(PropertyModule))
60 Записывает в StyleSet значение MakeShared<FSlateStyle>()
```

<a id="sym-328750"></a>

## UE::Subsonic::Editor::FModule::ShutdownModule

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEditorModule.cpp, строка 63 · function

```
void UE::Subsonic::Editor::FModule::ShutdownModule()
```

AST · строки 63–67

```
65 Вызывает CollectionViewEntries.Reset()
66 Вызывает StyleSet.Reset()
```

<a id="sym-328751"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEditorModule.cpp, строка 75 · prototype

```
IMPLEMENT_MODULE(UE::Subsonic::Editor::FModule,SubsonicEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-328752"></a>

## UE::Subsonic::USubsonicEditorSubsystem::Initialize

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEditorSubsystem.cpp, строка 11 · function

```
void UE::Subsonic::USubsonicEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 11–15

```
13 Вызывает Super::Initialize(Collection)
14 Вызывает RebuildActionStructChildCache()
```

<a id="sym-328753"></a>

## UE::Subsonic::USubsonicEditorSubsystem::Deinitialize

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEditorSubsystem.cpp, строка 17 · function

```
void UE::Subsonic::USubsonicEditorSubsystem::Deinitialize()
```

Передаёт управление Super::Deinitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает Super::Deinitialize()
```

<a id="sym-328754"></a>

## UE::Subsonic::USubsonicEditorSubsystem::RebuildActionStructChildCache

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEditorSubsystem.cpp, строка 22 · function

```
void UE::Subsonic::USubsonicEditorSubsystem::RebuildActionStructChildCache()
```

AST · строки 22–37

```
24 Объявляет — using namespace UE::Subsonic::Core;
26 Вызывает ActionStructs.Empty()
27 Цикл — for (TObjectIterator<UScriptStruct> It; It; ++It)
29   Если (UScriptStruct* Struct = *It)
31     Если (Struct->IsChildOf(FSubsonicEventActionBase::StaticStruct()))
33       Вызывает ActionStructs.Add(TWeakObjectPtr<UScriptStruct>(Struct))
```

<a id="sym-328755"></a>

## UE::Subsonic::USubsonicEditorSubsystem::ForEachActionStruct

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEditorSubsystem.cpp, строка 39 · function

```
void UE::Subsonic::USubsonicEditorSubsystem::ForEachActionStruct(TFunctionRef<void (const UScriptStruct & Struct)> StructIter) const
```

AST · строки 39–48

```
41 Перебор — for (const TWeakObjectPtr<const UScriptStruct>& Class : ActionStructs)
43   Если (const UScriptStruct* Struct = Class.Get())
45     Вызывает StructIter(*Struct)
```

<a id="sym-328756"></a>

## UE::Subsonic::USubsonicEditorSubsystem::Initialize

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEditorSubsystem.h, строка 24 · prototype

```
void UE::Subsonic::USubsonicEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0329.md#sym-328752)

<a id="sym-328757"></a>

## UE::Subsonic::USubsonicEditorSubsystem::Deinitialize

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEditorSubsystem.h, строка 25 · prototype

```
void UE::Subsonic::USubsonicEditorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0329.md#sym-328753)

<a id="sym-328758"></a>

## UE::Subsonic::USubsonicEditorSubsystem::RebuildActionStructChildCache

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEditorSubsystem.h, строка 31 · prototype

```
void UE::Subsonic::USubsonicEditorSubsystem::RebuildActionStructChildCache()
```

[Разбор связанной реализации](symbols-0329.md#sym-328754)

Комментарий исходника

```
Rebuilds the action struct child cache (called on initialize,
but available to refresh if new modules are loaded or unloaded).
Cached to allow for faster iteration over projects with large numbers
of registered struct types.
```

<a id="sym-328759"></a>

## UE::Subsonic::USubsonicEditorSubsystem::ForEachActionStruct

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEditorSubsystem.h, строка 34 · prototype

```
void UE::Subsonic::USubsonicEditorSubsystem::ForEachActionStruct(TFunctionRef<void (const UScriptStruct & Struct)> StructIter) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328755)

Комментарий исходника

```
Iterates over cached action struct child pointers.
```

<a id="sym-328760"></a>

## UE::Subsonic::Editor::TransactEventCollection

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 45 · function

```
void UE::Subsonic::Editor::TransactEventCollection(FText Description,USubsonicEventCollection & Collection,TFunctionRef<void (Core::FSubsonicEventCollectionDefinition &)> TransactionFunc)
```

AST · строки 45–50

```
47 Объявляет — FScopedTransaction Transaction(Description);
48 Вызывает Collection.Modify()
49 Вызывает TransactionFunc(Collection.GetMutableDefinition())
```

<a id="sym-328761"></a>

## UE::Subsonic::Editor::EventCollectionEditorPrivate::FActionDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 63 · prototype

```
UE::Subsonic::Editor::EventCollectionEditorPrivate::FActionDragDropOp::DRAG_DROP_OPERATOR_TYPE(FActionDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-328762"></a>

## UE::Subsonic::Editor::EventCollectionEditorPrivate::FActionDragDropOp::New

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 67 · function

```
TSharedRef<FActionDragDropOp> UE::Subsonic::Editor::EventCollectionEditorPrivate::FActionDragDropOp::New(Core::FActionHandle InAction)
```

AST · строки 67–74

```
69 Объявляет — TSharedRef<FActionDragDropOp> Op = MakeShared<FActionDragDropOp>();
70 Записывает в Op->SourceAction значение MoveTemp(InAction)
71 Записывает в Op->MouseCursor значение EMouseCursor::GrabHandClosed
72 Вызывает Op->Construct()
73 Возвращает Op
```

<a id="sym-328763"></a>

## UE::Subsonic::Editor::EventCollectionEditorPrivate::GetPreviewDeviceId

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 77 · function

```
Audio::FDeviceId UE::Subsonic::Editor::EventCollectionEditorPrivate::GetPreviewDeviceId()
```

AST · строки 77–88

```
79 Если (FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager())
81   Если (FAudioDeviceHandle ActiveDevice = DeviceManager->GetActiveAudioDevice(); ActiveDevice.IsValid())
83     Возвращает ActiveDevice->DeviceID
87 Возвращает INDEX_NONE
```

<a id="sym-328764"></a>

## UE::Subsonic::Editor::EventCollectionEditorPrivate::GetSlateBrushSafe

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 90 · function

```
const FSlateBrush & UE::Subsonic::Editor::EventCollectionEditorPrivate::GetSlateBrushSafe(FName InName)
```

Границы Ctags · строки 90–109

```
92 Объявляет — const ISlateStyle* MetaSoundStyle = FSlateStyleRegistry::FindSlateStyle("SubsonicStyle");
93 Если (ensureMsgf(MetaSoundStyle, TEXT("Missing slate style 'SubsonicStyle'")))
95   Объявляет — const FSlateBrush* Brush = MetaSoundStyle->GetBrush(InName);
96   Если (ensureMsgf(Brush, TEXT("Missing brush '%s'"), *InName.ToString()))
98     Возвращает *Brush
102 Если (const FSlateBrush* NoBrush = FAppStyle::GetBrush("NoBrush"))
104   Возвращает *NoBrush
107 Объявляет — static const FSlateBrush NullBrush;
108 Возвращает NullBrush
```

<a id="sym-328765"></a>

## UE::Subsonic::Editor::EventCollectionEditorPrivate::GetEventTagPropertyHandle

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 111 · function

```
TSharedPtr<IPropertyHandle> UE::Subsonic::Editor::EventCollectionEditorPrivate::GetEventTagPropertyHandle(TSharedRef<ISinglePropertyView> CollectionView,FName EventName)
```

AST · строки 111–154

```
113 Объявляет — TSharedPtr<IPropertyHandle> CollectionProperty = CollectionView->GetPropertyHandle();
114 Если (!CollectionProperty)
116   Возвращает { }
119 Объявляет — TSharedPtr<IPropertyHandle> EventsHandle = CollectionProperty->GetChildHandle(Core::FSubsonicEventCollectionDefinition::GetEventsPropertyName());
120 Если (!EventsHandle)
122   Возвращает { }
125 Объявляет — TSharedPtr<IPropertyHandleMap> EventMapHandle = EventsHandle->AsMap();
126 Если (!EventMapHandle)
128   Возвращает { }
131 Объявляет — uint32 NumEvents = 0;
132 Если (EventMapHandle->GetNumElements(NumEvents) != FPropertyAccess::Success || NumEvents <= 0)
134   Возвращает { }
137 Цикл — for (uint32 EventIndex = 0; EventIndex < NumEvents; ++EventIndex)
139   Объявляет — TSharedRef<IPropertyHandle> EventEntryHandle = EventMapHandle->GetElement(EventIndex);
140   Если (TSharedPtr<IPropertyHandle> EventKeyHandle = EventEntryHandle->GetKeyHandle(); EventKeyHandle.IsValid())
142     Объявляет — FName Name;
143     Объявляет — TSharedPtr<IPropertyHandle> TagNameHandle = EventKeyHandle->GetChildHandle("TagName");
144     Если (TagNameHandle.IsValid() && TagNameHandle->GetValue(Name) == FPropertyAccess::Success && EventName == Name)
148       Возвращает EventKeyHandle
153 Возвращает { }
```

<a id="sym-328766"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::InitDraggableEventRow

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 159 · function

```
TSharedRef<FEventCollectionEditor::SHandleVariantTableRow> UE::Subsonic::Editor::FEventCollectionEditor::InitDraggableEventRow(TSharedPtr<FEventCollectionEditor::FHandleVariant> HandleVariant,const TSharedRef<STableViewBase> & TableView)
```

AST · строки 159–227

```
161 Объявляет — using namespace EventCollectionEditorPrivate;
163 Если (!HandleVariant.IsValid())
165   Возвращает SNew(SHandleVariantTableRow, TableView)
168 Возвращает SNew(SHandleVariantTableRow, TableView) .OnDragDetected_Lambda([this, HandleVariant](const FGeometry& Geometry, const FPointerEvent& MouseEvent) { using namespace UE::Subsonic::Core; if (const USubsonicEventCollection* Collection = GetEventCollection()) { if (HandleVariant->IsAction()) { FActionHandle ActionHandle = HandleVariant->GetAction(); if (const FSubsonicEventActionDefinition* Action = Collection->GetDefinition().FindAction(ActionHandle)) { return FReply::Handled().BeginDragDrop(FActionDragDropOp::New(MoveTemp(ActionHandle))); } } } return FReply::Unhandled(); }) .OnCanAcceptDrop_Lambda([](const FDragDropEvent& DragDropEvent, EItemDropZone InitZone, TSharedPtr<FHandleVariant> TargetVariant) { using namespace UE::Subsonic::Core; TOptional<EItemDropZone> ToReturn; if (TargetVariant.IsValid()) { TSharedPtr<FDragDropOperation> Op = DragDropEvent.GetOperation(); if (Op.IsValid() && Op->IsOfType<FActionDragDropOp>()) { // If event, add to end of event if (TargetVariant->IsEvent()) { ToReturn = EItemDropZone::OntoItem; } else { // Reject only a self-drop (same parent event, same index). Cross-event drops are allowed. const FActionHandle& SourceAction = StaticCastSharedRef<FActionDragDropOp>(Op.ToSharedRef())->SourceAction; if (SourceAction != TargetVariant->GetAction()) { ToReturn = InitZone; } } } } return ToReturn; }) .OnAcceptDrop_Lambda([this](const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<FHandleVariant> HandleVariant) { TSharedPtr<FDragDropOperation> Op = DragDropEvent.GetOperation(); if (Op.IsValid() && Op->IsOfType<FActionDragDropOp>()) { if (HandleVariant.IsValid()) { const FActionHandle& SourceAction = StaticCastSharedRef<FActionDragDropOp>(Op.ToSharedRef())->SourceAction; MoveDroppedAction(SourceAction, *HandleVariant.Get(), DropZone); } } return FReply::Handled(); })
```

<a id="sym-328767"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::InitDraggableEventRow::__anon6215dd7a0102

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 170 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::InitDraggableEventRow::__anon6215dd7a0102(const FGeometry& Geometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 170–185

```
169 Захват лямбды — [this, HandleVariant]
171 Объявляет — using namespace UE::Subsonic::Core;
173 Если (const USubsonicEventCollection* Collection = GetEventCollection())
175   Если (HandleVariant->IsAction())
177     Объявляет — FActionHandle ActionHandle = HandleVariant->GetAction();
178     Если (const FSubsonicEventActionDefinition* Action = Collection->GetDefinition().FindAction(ActionHandle))
180       Возвращает FReply::Handled().BeginDragDrop(FActionDragDropOp::New(MoveTemp(ActionHandle)))
184 Возвращает FReply::Unhandled()
```

<a id="sym-328768"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::InitDraggableEventRow::__anon6215dd7a0202

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 187 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::InitDraggableEventRow::__anon6215dd7a0202(const FDragDropEvent& DragDropEvent, EItemDropZone InitZone, TSharedPtr<FHandleVariant> TargetVariant)
```

Лямбда AST · строки 187–213

```
186 Захват лямбды — []
188 Объявляет — using namespace UE::Subsonic::Core;
190 Объявляет — TOptional<EItemDropZone> ToReturn;
191 Если (TargetVariant.IsValid())
193   Объявляет — TSharedPtr<FDragDropOperation> Op = DragDropEvent.GetOperation();
194   Если (Op.IsValid() && Op->IsOfType<FActionDragDropOp>())
197     Если (TargetVariant->IsEvent())
199       Записывает в ToReturn значение EItemDropZone::OntoItem
201     Иначе
204       Объявляет — const FActionHandle& SourceAction = StaticCastSharedRef<FActionDragDropOp>(Op.ToSharedRef())->SourceAction;
205       Если (SourceAction != TargetVariant->GetAction())
207         Записывает в ToReturn значение InitZone
212 Возвращает ToReturn
```

<a id="sym-328769"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::InitDraggableEventRow::__anon6215dd7a0302

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 215 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::InitDraggableEventRow::__anon6215dd7a0302(const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<FHandleVariant> HandleVariant)
```

Лямбда AST · строки 215–226

```
214 Захват лямбды — [this]
216 Объявляет — TSharedPtr<FDragDropOperation> Op = DragDropEvent.GetOperation();
217 Если (Op.IsValid() && Op->IsOfType<FActionDragDropOp>())
219   Если (HandleVariant.IsValid())
221     Объявляет — const FActionHandle& SourceAction = StaticCastSharedRef<FActionDragDropOp>(Op.ToSharedRef())->SourceAction;
222     Вызывает MoveDroppedAction(SourceAction, *HandleVariant.Get(), DropZone)
225 Возвращает FReply::Handled()
```

<a id="sym-328770"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 229 · function

```
TSharedRef<ITableRow> UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow(TSharedPtr<FEventCollectionEditor::FHandleVariant> HandleVariant,const TSharedRef<STableViewBase> & TableView)
```

AST · строки 229–660

```
231 Объявляет — using namespace UE::Subsonic::Core;
233 Объявляет — TSharedRef<SHandleVariantTableRow> NewRow = InitDraggableEventRow(HandleVariant, TableView);
235 Объявляет — const USubsonicEventCollection* Collection = GetEventCollection();
236 Если (!HandleVariant.IsValid() || !Collection)
238   Возвращает NewRow
241 Объявляет — FText RowDisplayName = FText::FromName(NAME_None);
242 Объявляет — constexpr float RowIndent = 5.f;
243 Если (HandleVariant->IsAction())
245   Если (const FSubsonicEventActionDefinition* Action = Collection->GetDefinition().FindAction(HandleVariant->GetAction()))
247     Если (const UScriptStruct* ActionStruct = Action->GetAction().GetScriptStruct())
249       Записывает в RowDisplayName значение ActionStruct->GetDisplayNameText()
253 Иначе
253   Если (HandleVariant->IsEvent())
255     Записывает в RowDisplayName значение FText::FromName(HandleVariant->GetEvent().EventName)
257   Иначе
259     Вызывает checkNoEntry()
262 Объявляет — TSharedPtr<SWidget> NameWidget = SNullWidget::NullWidget;
263 Если (HandleVariant->IsEvent())
265   Если (CollectionView.IsValid())
267     Объявляет — TSharedPtr<IPropertyHandle> EventNameProperty = EventCollectionEditorPrivate::GetEventTagPropertyHandle(CollectionView.ToSharedRef(), HandleVariant->GetEvent().EventName);
268     Если (EventNameProperty.IsValid())
270       Записывает в NameWidget значение SNew(SGameplayTagCombo) .Filter(TAG_SubsonicCore.GetTag().GetTagName().ToString()) .PropertyHandle(EventNameProperty) .OnTagChanged_Lambda([this, HandleRef = HandleVariant.ToSharedRef()](const FGameplayTag NewTag) { if (NewTag.GetTagName() != HandleRef->GetEvent().EventName) { FEventHandle NewEvent = HandleRef->GetEvent(); NewEvent.EventName = NewTag.GetTagName(); HandleRef->Set(MoveTemp(NewEvent)); RebuildEventTree(true /* bRebuildListView */); } })
286 Иначе
286   Если (const FSubsonicEventActionDefinition* Action = Collection->GetDefinition().FindAction(HandleVariant->GetAction()))
288     Объявляет — FText ActionDisplayName = FText::FromName("None");
289     Если (const UScriptStruct* ActionStruct = Action->GetAction().GetScriptStruct())
291       Записывает в ActionDisplayName значение ActionStruct->GetDisplayNameText()
294     Объявляет — TSharedPtr<SSearchableComboBox> ComboBox = SNew(SSearchableComboBox) .OptionsSource(&ActionComboValues) .OnGenerateWidget_Lambda([this](TSharedPtr<FString> InItem) -> TSharedRef<SWidget> { TSharedRef<SWidget> EntryWidget = SNullWidget::NullWidget; if (InItem.IsValid()) { const FString& ItemStr = *InItem.Get(); if (USubsonicEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<USubsonicEditorSubsystem>()) { EditorSubsystem->ForEachActionStruct([this, &EntryWidget, &ItemStr](const UScriptStruct& ActionStruct) { if (ActionStruct.GetFName() == ItemStr) { EntryWidget = SNew(STextBlock).Text(ActionStruct.GetDisplayNameText()); } }); } } return EntryWidget; }) .OnSelectionChanged_Lambda([this, HandleRef = HandleVariant.ToSharedRef()](TSharedPtr<FString> NewSelection, ESelectInfo::Type SelectInfo) { if (SelectInfo != ESelectInfo::OnNavigation && NewSelection.IsValid()) { TransactEventCollection(FText::Format(LOCTEXT("SetActionDescription", "Set action type to '{0}'"), FText::FromString(*NewSelection)), [&](FSubsonicEventCollectionDefinition& Definition) { if (FSubsonicEventActionDefinition* Action = Definition.FindMutableAction(HandleRef->GetAction())) { const FName NewSelectionName = FName(*NewSelection); if (USubsonicEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<USubsonicEditorSubsystem>()) { EditorSubsystem->ForEachActionStruct([this, &Action, NewSelectionName, &HandleRef](const UScriptStruct& ActionStruct) { if (ActionStruct.GetFName() == NewSelectionName) { TInstancedStruct<FSubsonicEventActionBase> NewConfig; NewConfig.InitializeAsScriptStruct(&ActionStruct); FSubsonicEventActionBase::InitializeDefaultActionName(NewConfig, HandleRef->GetEvent()); Action->SetAction(MoveTemp(NewConfig)); RebuildEventTree(true /* bRebuildListView */); } }); } } }); } }) .Content() [ SNew(STextBlock).Text(ActionDisplayName) ];
348     Операция — SAssignNew(NameWidget, SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0.f, 0.f, 5.0f, 0.f) [ ComboBox.ToSharedRef() ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0.f, 0.f, 5.0f, 0.f) [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Italic", 10)) .Text_Lambda([this, HandleRef = HandleVariant.ToSharedRef()]() { if (const USubsonicEventCollection* Collection = GetEventCollection()) { if (const FSubsonicEventActionDefinition* Action = Collection->GetDefinition().FindAction(HandleRef->GetAction())) { if (const FSubsonicEventActionBase* ActionBase = Action->GetAction().GetPtr()) { return ActionBase->GetDisplayInfo(); } } } return FText(); }) ]
380 Объявляет — TSharedPtr<SHorizontalBox> RowBox;
381 Объявляет — TSharedRef<SHorizontalBox> NameBox = SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) .Padding(0.f, 0.f, 5.0f, 0.f) [ NameWidget.ToSharedRef() ];
390 Объявляет — auto IsHovered = [RowPtr = NewRow.ToWeakPtr()]() { if (RowPtr.IsValid() && RowPtr.Pin()->IsHovered()) { return true; } return false; };
398 Объявляет — TSharedRef<FHandleVariant> HandleRef = HandleVariant.ToSharedRef();
400 Если (HandleVariant->IsEvent())
402   Операция — NameBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([this, HandleRef]() { TransactEvent(HandleRef->GetEvent(), LOCTEXT("ToggleEventAccessor", "Toggle event {0} accessor"), [](FSubsonicEvent& Event) { const bool bWasPublic = Event.GetIsPublic(); Event.SetIsPublic(!bWasPublic); }); return FReply::Handled(); }) .ToolTipText_Lambda([this, HandleRef]() { if (const USubsonicEventCollection* Collection = GetEventCollection()) { if (const FSubsonicEvent* Event = Collection->GetDefinition().FindEvent(HandleRef->GetEvent())) { if (Event->GetIsPublic()) { return LOCTEXT("IsEventPublic_Tooltip", "Event can be executed from outside of internal actions."); } } } return LOCTEXT("IsEventPrivate_Tooltip", "Event can only be executed from actions contained in this event collection (not from external scripts or other collections)."); }) .ForegroundColor(FSlateColor::UseForeground()) .ContentPadding(0) .IsFocusable(false) [ SNew(SImage) .Image_Lambda([this, HandleRef]() { if (const USubsonicEventCollection* Collection = GetEventCollection()) { if (const FSubsonicEvent* Event = Collection->GetDefinition().FindEvent(HandleRef->GetEvent()); Event && Event->GetIsPublic()) { return FAppStyle::GetBrush("Kismet.VariableList.ExposeForInstance"); } } return FAppStyle::GetBrush("Kismet.VariableList.HideForInstance"); }) .ColorAndOpacity(FSlateColor::UseForeground()) .DesiredSizeOverride(FVector2D(16.f, 16.f)) ] ]
452   Операция — NameBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([this, HandleRef]() { TransactEvent(HandleRef->GetEvent(), LOCTEXT("ToggleAutoAudition", "Toggle event {0} auto audition"), [](FSubsonicEvent& Event) { Event.SetAutoAudition(!Event.GetAutoAudition()); }); return FReply::Handled(); }) .ToolTipText_Lambda([this, HandleRef]() { if (const USubsonicEventCollection* Collection = GetEventCollection()) { if (const FSubsonicEvent* Event = Collection->GetDefinition().FindEvent(HandleRef->GetEvent())) { if (Event->GetAutoAudition()) { return LOCTEXT("AutoAuditionEnabled_Tooltip", "Auto Audition is enabled. Event will execute automatically when audition starts."); } } } return LOCTEXT("AutoAuditionDisabled_Tooltip", "Auto Audition is disabled. Click to enable."); }) .Visibility_Lambda([this, HandleRef, IsHovered]() { if (IsHovered()) { return EVisibility::Visible; } if (const USubsonicEventCollection* Collection = GetEventCollection()) { if (const FSubsonicEvent* Event = Collection->GetDefinition().FindEvent(HandleRef->GetEvent())) { if (Event->GetAutoAudition()) { return EVisibility::Visible; } } } return EVisibility::Hidden; }) .ForegroundColor(FSlateColor::UseForeground()) .ContentPadding(0) .IsFocusable(false) [ SNew(SImage) .Image(&EventCollectionEditorPrivate::GetSlateBrushSafe("SubsonicEditor.Arm.Small")) .ColorAndOpacity_Lambda([this, HandleRef]() -> FSlateColor { if (const USubsonicEventCollection* Collection = GetEventCollection()) { if (const FSubsonicEvent* Event = Collection->GetDefinition().FindEvent(HandleRef->GetEvent())) { if (Event->GetAutoAudition()) { return FSlateColor(FLinearColor::Red); } } } return FSlateColor::UseForeground(); }) .DesiredSizeOverride(FVector2D(16.f, 16.f)) ] ]
522   Операция — NameBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([this, HandleRef]() { ExecutePreviewEvent(HandleRef->GetEvent()); return FReply::Handled(); }) .ToolTipText(LOCTEXT("Test Execute", "Execute the given event using the editor world as a test.")) .ForegroundColor(FSlateColor::UseForeground()) .ContentPadding(0) .IsFocusable(false) [ SNew(SImage) .Image(&EventCollectionEditorPrivate::GetSlateBrushSafe("SubsonicEditor.Play.Small")) .ColorAndOpacity_Lambda([this, EventName = HandleRef->GetEvent().EventName]() -> FSlateColor { if (const double* LerpTime = EventExecuteLerpTimes.Find(EventName)) { const double Elapsed = FMath::Max(0.0, FSlateApplication::Get().GetCurrentTime() - *LerpTime); if (Elapsed < EventCollectionEditorPrivate::IconLerpDuration) { const float Alpha = static_cast<float>(Elapsed / EventCollectionEditorPrivate::IconLerpDuration); const FLinearColor ForegroundColor = FStyleColors::Foreground.GetSpecifiedColor(); return FSlateColor(FLinearColor::LerpUsingHSV(FLinearColor::Green, ForegroundColor, Alpha)); } } return FSlateColor::UseForeground(); }) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .Visibility_Lambda([this, EventName = HandleRef->GetEvent().EventName, IsHovered]() { if (IsHovered()) { return EVisibility::Visible; } if (const double* LerpTime = EventExecuteLerpTimes.Find(EventName)) { const double Elapsed = FMath::Max(0.0, FSlateApplication::Get().GetCurrentTime() - *LerpTime); if (Elapsed < EventCollectionEditorPrivate::IconLerpDuration) { return EVisibility::Visible; } } return EVisibility::Hidden; }) ] ]
576 Вызывает NewRow->SetContent( SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(RowIndent, 5.0f, 5.0f, 5.0f) [ SAssignNew(RowBox, SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) [ NameBox ] ] )
590 Операция — RowBox->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([this, HandleRef]() { InsertAction(*HandleRef); RebuildEventTree(true /* bRebuildListView */); return FReply::Handled(); }) .ToolTipText_Lambda([this, HandleRef]() { return FText::Format( HandleRef->IsEvent() ? LOCTEXT("AddActionToEndofEventToolTip_Format", "Add action to end of event '{0}' array") : LOCTEXT("InsertActionInEventToolTip_Format", "Insert new action in event '{0}' array"), FText::FromName(HandleRef->GetEvent().EventName)); }) .ForegroundColor(FSlateColor::UseForeground()) .ContentPadding(0) .IsFocusable(false) .Visibility_Lambda([IsHovered]() { return IsHovered() ? EVisibility::Visible : EVisibility::Hidden; }) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.AddCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([this, HandleRef]() { const FString HandleDesc = HandleRef->IsAction() ? HandleRef->GetAction().ToString() : HandleRef->GetEvent().ToString(); FText TransactionDesc = FText::Format(LOCTEXT("RemoveHandleDescription", "Remove {0} from Subsonic Event Collection"), FText::FromString(HandleDesc)); TransactEventCollection(TransactionDesc, [&](FSubsonicEventCollectionDefinition& Definition) { const FEventHandle& EventHandle = HandleRef->GetEvent(); bool bAddedHandleItem = HandleRef->IsEvent() ? Definition.RemoveEvent(EventHandle) : Definition.RemoveAction(HandleRef->GetAction()); if (bAddedHandleItem) { RebuildEventTree(true /* bRebuildListView */); } }); return FReply::Handled(); }) .ToolTipText(HandleRef->IsEvent() ? FText::Format(LOCTEXT("DeleteEventToolTip_Format", "Delete event '{0}' from Subsonic Event Collection"), FText::FromName(HandleRef->GetEvent().EventName)) : LOCTEXT("DeleteActionToolTip_Format", "Delete action from event")) .ForegroundColor(FSlateColor::UseForeground()) .ContentPadding(0) .Visibility_Lambda([IsHovered]() { return IsHovered() ? EVisibility::Visible : EVisibility::Hidden; }) .IsFocusable(false) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
659 Возвращает NewRow
```

<a id="sym-328771"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a0402

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 274 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a0402(const FGameplayTag NewTag)
```

Лямбда AST · строки 274–282

```
273 Захват лямбды — [this, HandleRef = HandleVariant.ToSharedRef()]
275 Если (NewTag.GetTagName() != HandleRef->GetEvent().EventName)
277   Объявляет — FEventHandle NewEvent = HandleRef->GetEvent();
278   Записывает в NewEvent.EventName значение NewTag.GetTagName()
279   Вызывает HandleRef->Set(MoveTemp(NewEvent))
280   Вызывает RebuildEventTree(true /* bRebuildListView */)
```

<a id="sym-328772"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a0502

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 297 · function

```
TSharedRef<SWidget> UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a0502(TSharedPtr<FString> InItem)
```

Лямбда AST · строки 297–315

```
296 Захват лямбды — [this]
298 Объявляет — TSharedRef<SWidget> EntryWidget = SNullWidget::NullWidget;
299 Если (InItem.IsValid())
301   Объявляет — const FString& ItemStr = *InItem.Get();
302   Если (USubsonicEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<USubsonicEditorSubsystem>())
304     Вызывает EditorSubsystem->ForEachActionStruct([this, &EntryWidget, &ItemStr](const UScriptStruct& ActionStruct) { if (ActionStruct.GetFName() == ItemStr) { EntryWidget = SNew(STextBlock).Text(ActionStruct.GetDisplayNameText()); } })
314 Возвращает EntryWidget
```

<a id="sym-328773"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a0502::__anon6215dd7a0602

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 305 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a0502::__anon6215dd7a0602(const UScriptStruct& ActionStruct)
```

Лямбда AST · строки 305–310

```
304 Захват лямбды — [this, &EntryWidget, &ItemStr]
306 Если (ActionStruct.GetFName() == ItemStr)
308   Записывает в EntryWidget значение SNew(STextBlock).Text(ActionStruct.GetDisplayNameText())
```

<a id="sym-328774"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a0702

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 317 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a0702(TSharedPtr<FString> NewSelection, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 317–342

```
316 Захват лямбды — [this, HandleRef = HandleVariant.ToSharedRef()]
318 Если (SelectInfo != ESelectInfo::OnNavigation && NewSelection.IsValid())
320   Вызывает TransactEventCollection(FText::Format(LOCTEXT("SetActionDescription", "Set action type to '{0}'"), FText::FromString(*NewSelection)), [&](FSubsonicEventCollectionDefinition& Definition) { if (FSubsonicEventActionDefinition* Action = Definition.FindMutableAction(HandleRef->GetAction())) { const FName NewSelectionName = FName(*NewSelection); if (USubsonicEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<USubsonicEditorSubsystem>()) { EditorSubsystem->ForEachActionStruct([this, &Action, NewSelectionName, &HandleRef](const UScriptStruct& ActionStruct) { if (ActionStruct.GetFName() == NewSelectionName) { TInstancedStruct<FSubsonicEventActionBase> NewConfig; NewConfig.InitializeAsScriptStruct(&ActionStruct); FSubsonicEventActionBase::InitializeDefaultActionName(NewConfig, HandleRef->GetEvent()); Action->SetAction(MoveTemp(NewConfig)); RebuildEventTree(true /* bRebuildListView */); } }); } } })
```

<a id="sym-328775"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a0702::__anon6215dd7a0802

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 321 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a0702::__anon6215dd7a0802(FSubsonicEventCollectionDefinition& Definition)
```

Лямбда AST · строки 321–340

```
320 Захват лямбды — [&]
322 Если (FSubsonicEventActionDefinition* Action = Definition.FindMutableAction(HandleRef->GetAction()))
324   Объявляет — const FName NewSelectionName = FName(*NewSelection);
325   Если (USubsonicEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<USubsonicEditorSubsystem>())
327     Вызывает EditorSubsystem->ForEachActionStruct([this, &Action, NewSelectionName, &HandleRef](const UScriptStruct& ActionStruct) { if (ActionStruct.GetFName() == NewSelectionName) { TInstancedStruct<FSubsonicEventActionBase> NewConfig; NewConfig.InitializeAsScriptStruct(&ActionStruct); FSubsonicEventActionBase::InitializeDefaultActionName(NewConfig, HandleRef->GetEvent()); Action->SetAction(MoveTemp(NewConfig)); RebuildEventTree(true /* bRebuildListView */); } })
```

<a id="sym-328776"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a0702::__anon6215dd7a0802::__anon6215dd7a0902

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 328 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a0702::__anon6215dd7a0802::__anon6215dd7a0902(const UScriptStruct& ActionStruct)
```

Лямбда AST · строки 328–337

```
327 Захват лямбды — [this, &Action, NewSelectionName, &HandleRef]
329 Если (ActionStruct.GetFName() == NewSelectionName)
331   Объявляет — TInstancedStruct<FSubsonicEventActionBase> NewConfig;
332   Вызывает NewConfig.InitializeAsScriptStruct(&ActionStruct)
333   Вызывает FSubsonicEventActionBase::InitializeDefaultActionName(NewConfig, HandleRef->GetEvent())
334   Вызывает Action->SetAction(MoveTemp(NewConfig))
335   Вызывает RebuildEventTree(true /* bRebuildListView */)
```

<a id="sym-328777"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a0a02

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 364 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a0a02()
```

Лямбда AST · строки 364–376

```
363 Захват лямбды — [this, HandleRef = HandleVariant.ToSharedRef()]
365 Если (const USubsonicEventCollection* Collection = GetEventCollection())
367   Если (const FSubsonicEventActionDefinition* Action = Collection->GetDefinition().FindAction(HandleRef->GetAction()))
369     Если (const FSubsonicEventActionBase* ActionBase = Action->GetAction().GetPtr())
371       Возвращает ActionBase->GetDisplayInfo()
375 Возвращает FText()
```

<a id="sym-328778"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a0b02

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 391 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a0b02()
```

Лямбда AST · строки 391–397

```
390 Захват лямбды — [RowPtr = NewRow.ToWeakPtr()]
392 Если (RowPtr.IsValid() && RowPtr.Pin()->IsHovered())
394   Возвращает true
396 Возвращает false
```

<a id="sym-328779"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a0c02

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 409 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a0c02()
```

Лямбда AST · строки 409–416

```
408 Захват лямбды — [this, HandleRef]
410 Вызывает TransactEvent(HandleRef->GetEvent(), LOCTEXT("ToggleEventAccessor", "Toggle event {0} accessor"), [](FSubsonicEvent& Event) { const bool bWasPublic = Event.GetIsPublic(); Event.SetIsPublic(!bWasPublic); })
415 Возвращает FReply::Handled()
```

<a id="sym-328780"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a0c02::__anon6215dd7a0d02

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 411 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a0c02::__anon6215dd7a0d02(FSubsonicEvent& Event)
```

Лямбда AST · строки 411–414

```
410 Захват лямбды — []
412 Объявляет — const bool bWasPublic = Event.GetIsPublic();
413 Вызывает Event.SetIsPublic(!bWasPublic)
```

<a id="sym-328781"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a0e02

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 418 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a0e02()
```

Лямбда AST · строки 418–430

```
417 Захват лямбды — [this, HandleRef]
419 Если (const USubsonicEventCollection* Collection = GetEventCollection())
421   Если (const FSubsonicEvent* Event = Collection->GetDefinition().FindEvent(HandleRef->GetEvent()))
423     Если (Event->GetIsPublic())
425       Возвращает LOCTEXT("IsEventPublic_Tooltip", "Event can be executed from outside of internal actions.")
429 Возвращает LOCTEXT("IsEventPrivate_Tooltip", "Event can only be executed from actions contained in this event collection (not from external scripts or other collections).")
```

<a id="sym-328782"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a0f02

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 437 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a0f02()
```

Лямбда AST · строки 437–447

```
436 Захват лямбды — [this, HandleRef]
438 Если (const USubsonicEventCollection* Collection = GetEventCollection())
440   Если (const FSubsonicEvent* Event = Collection->GetDefinition().FindEvent(HandleRef->GetEvent()); Event && Event->GetIsPublic())
442     Возвращает FAppStyle::GetBrush("Kismet.VariableList.ExposeForInstance")
446 Возвращает FAppStyle::GetBrush("Kismet.VariableList.HideForInstance")
```

<a id="sym-328783"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1002

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 459 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1002()
```

Лямбда AST · строки 459–465

```
458 Захват лямбды — [this, HandleRef]
460 Вызывает TransactEvent(HandleRef->GetEvent(), LOCTEXT("ToggleAutoAudition", "Toggle event {0} auto audition"), [](FSubsonicEvent& Event) { Event.SetAutoAudition(!Event.GetAutoAudition()); })
464 Возвращает FReply::Handled()
```

<a id="sym-328784"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1002::__anon6215dd7a1102

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 461 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1002::__anon6215dd7a1102(FSubsonicEvent& Event)
```

Лямбда AST · строки 461–463

```
460 Захват лямбды — []
462 Вызывает Event.SetAutoAudition(!Event.GetAutoAudition())
```

<a id="sym-328785"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1202

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 467 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1202()
```

Лямбда AST · строки 467–479

```
466 Захват лямбды — [this, HandleRef]
468 Если (const USubsonicEventCollection* Collection = GetEventCollection())
470   Если (const FSubsonicEvent* Event = Collection->GetDefinition().FindEvent(HandleRef->GetEvent()))
472     Если (Event->GetAutoAudition())
474       Возвращает LOCTEXT("AutoAuditionEnabled_Tooltip", "Auto Audition is enabled. Event will execute automatically when audition starts.")
478 Возвращает LOCTEXT("AutoAuditionDisabled_Tooltip", "Auto Audition is disabled. Click to enable.")
```

<a id="sym-328786"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1302

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 481 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1302()
```

Лямбда AST · строки 481–498

```
480 Захват лямбды — [this, HandleRef, IsHovered]
482 Если (IsHovered())
484   Возвращает EVisibility::Visible
487 Если (const USubsonicEventCollection* Collection = GetEventCollection())
489   Если (const FSubsonicEvent* Event = Collection->GetDefinition().FindEvent(HandleRef->GetEvent()))
491     Если (Event->GetAutoAudition())
493       Возвращает EVisibility::Visible
497 Возвращает EVisibility::Hidden
```

<a id="sym-328787"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1402

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 506 · function

```
FSlateColor UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1402()
```

Лямбда AST · строки 506–518

```
505 Захват лямбды — [this, HandleRef]
507 Если (const USubsonicEventCollection* Collection = GetEventCollection())
509   Если (const FSubsonicEvent* Event = Collection->GetDefinition().FindEvent(HandleRef->GetEvent()))
511     Если (Event->GetAutoAudition())
513       Возвращает FSlateColor(FLinearColor::Red)
517 Возвращает FSlateColor::UseForeground()
```

<a id="sym-328788"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1502

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 529 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1502()
```

Лямбда AST · строки 529–532

```
528 Захват лямбды — [this, HandleRef]
530 Вызывает ExecutePreviewEvent(HandleRef->GetEvent())
531 Возвращает FReply::Handled()
```

<a id="sym-328789"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1602

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 541 · function

```
FSlateColor UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1602()
```

Лямбда AST · строки 541–553

```
540 Захват лямбды — [this, EventName = HandleRef->GetEvent().EventName]
542 Если (const double* LerpTime = EventExecuteLerpTimes.Find(EventName))
544   Объявляет — const double Elapsed = FMath::Max(0.0, FSlateApplication::Get().GetCurrentTime() - *LerpTime);
545   Если (Elapsed < EventCollectionEditorPrivate::IconLerpDuration)
547     Объявляет — const float Alpha = static_cast<float>(Elapsed / EventCollectionEditorPrivate::IconLerpDuration);
548     Объявляет — const FLinearColor ForegroundColor = FStyleColors::Foreground.GetSpecifiedColor();
549     Возвращает FSlateColor(FLinearColor::LerpUsingHSV(FLinearColor::Green, ForegroundColor, Alpha))
552 Возвращает FSlateColor::UseForeground()
```

<a id="sym-328790"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1702

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 556 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1702()
```

Лямбда AST · строки 556–571

```
555 Захват лямбды — [this, EventName = HandleRef->GetEvent().EventName, IsHovered]
557 Если (IsHovered())
559   Возвращает EVisibility::Visible
562 Если (const double* LerpTime = EventExecuteLerpTimes.Find(EventName))
564   Объявляет — const double Elapsed = FMath::Max(0.0, FSlateApplication::Get().GetCurrentTime() - *LerpTime);
565   Если (Elapsed < EventCollectionEditorPrivate::IconLerpDuration)
567     Возвращает EVisibility::Visible
570 Возвращает EVisibility::Hidden
```

<a id="sym-328791"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1802

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 600 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1802()
```

Лямбда AST · строки 600–604

```
599 Захват лямбды — [this, HandleRef]
601 Вызывает InsertAction(*HandleRef)
602 Вызывает RebuildEventTree(true /* bRebuildListView */)
603 Возвращает FReply::Handled()
```

<a id="sym-328792"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1902

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 606 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1902()
```

Лямбда AST · строки 606–612

```
605 Захват лямбды — [this, HandleRef]
607 Возвращает FText::Format( HandleRef->IsEvent() ? LOCTEXT("AddActionToEndofEventToolTip_Format", "Add action to end of event '{0}' array") : LOCTEXT("InsertActionInEventToolTip_Format", "Insert new action in event '{0}' array"), FText::FromName(HandleRef->GetEvent().EventName))
```

<a id="sym-328793"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1a02

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 616 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1a02()
```

Лямбда AST · строки 616–616

```
616 Захват лямбды — [IsHovered]
616 Возвращает IsHovered() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-328794"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1b02

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 628 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1b02()
```

Лямбда AST · строки 628–643

```
627 Захват лямбды — [this, HandleRef]
629 Объявляет — const FString HandleDesc = HandleRef->IsAction() ? HandleRef->GetAction().ToString() : HandleRef->GetEvent().ToString();
630 Объявляет — FText TransactionDesc = FText::Format(LOCTEXT("RemoveHandleDescription", "Remove {0} from Subsonic Event Collection"), FText::FromString(HandleDesc));
631 Вызывает TransactEventCollection(TransactionDesc, [&](FSubsonicEventCollectionDefinition& Definition) { const FEventHandle& EventHandle = HandleRef->GetEvent(); bool bAddedHandleItem = HandleRef->IsEvent() ? Definition.RemoveEvent(EventHandle) : Definition.RemoveAction(HandleRef->GetAction()); if (bAddedHandleItem) { RebuildEventTree(true /* bRebuildListView */); } })
642 Возвращает FReply::Handled()
```

<a id="sym-328795"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1b02::__anon6215dd7a1c02

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 632 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1b02::__anon6215dd7a1c02(FSubsonicEventCollectionDefinition& Definition)
```

Лямбда AST · строки 632–641

```
631 Захват лямбды — [&]
633 Объявляет — const FEventHandle& EventHandle = HandleRef->GetEvent();
634 Объявляет — bool bAddedHandleItem = HandleRef->IsEvent() ? Definition.RemoveEvent(EventHandle) : Definition.RemoveAction(HandleRef->GetAction());
637 Если (bAddedHandleItem)
639   Вызывает RebuildEventTree(true /* bRebuildListView */)
```

<a id="sym-328796"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1d02

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 649 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow::__anon6215dd7a1d02()
```

Лямбда AST · строки 649–649

```
649 Захват лямбды — [IsHovered]
649 Возвращает IsHovered() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-328797"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GetChildren

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 662 · function

```
void UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GetChildren(TSharedPtr<FHandleVariant> InParent,TArray<TSharedPtr<FHandleVariant>> & OutChildren)
```

AST · строки 662–671

```
664 Если (InParent.IsValid() && InParent->IsEvent())
666   Если (const TArray<TSharedPtr<FHandleVariant>>* Children = EventTreeChildHandles.Find(InParent->GetEvent().EventName))
668     Записывает в OutChildren значение *Children
```

<a id="sym-328798"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_RowSelected

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 673 · function

```
void UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_RowSelected(TSharedPtr<FHandleVariant> HandleVariant,ESelectInfo::Type SelectInfo)
```

AST · строки 673–694

```
675 Если (TreeDetailsView.IsValid() && HandleVariant.IsValid())
677   Если (HandleVariant->IsAction())
679     Объявляет — const FActionHandle ActionHandle = HandleVariant->GetAction();
680     Записывает в TreeDetailsView->Event значение ActionHandle.Event.EventName
681     Записывает в TreeDetailsView->ActionIndex значение ActionHandle.Index
683   Иначе
685     Записывает в TreeDetailsView->Event значение HandleVariant->GetEvent().EventName
686     Записывает в TreeDetailsView->ActionIndex значение INDEX_NONE
690 Если (EventTreeInspectorView.IsValid())
692   Вызывает EventTreeInspectorView->ForceRefresh()
```

<a id="sym-328799"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::SelectEventInTree

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 696 · function

```
void UE::Subsonic::Editor::FEventCollectionEditor::SelectEventInTree(FName EventName)
```

AST · строки 696–710

```
698 Если (!EventTreeView.IsValid())
700   Завершает вызов без значения
702 Перебор — for (const TSharedPtr<FHandleVariant>& Handle : EventTreeRootHandles)
704   Если (Handle.IsValid() && Handle->IsEvent() && Handle->GetEvent().EventName == EventName)
706     Вызывает EventTreeView->SetSelection(Handle, ESelectInfo::Direct)
707     Завершает вызов без значения
```

<a id="sym-328800"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::ExpandAllEvents

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 712 · function

```
void UE::Subsonic::Editor::FEventCollectionEditor::ExpandAllEvents()
```

AST · строки 712–721

```
714 Если (EventTreeView.IsValid())
716   Перебор — for (const TSharedPtr<FHandleVariant>& RootHandle : EventTreeRootHandles)
718     Вызывает EventTreeView->SetItemExpansion(RootHandle, true)
```

<a id="sym-328801"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::CollapseAllEvents

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 723 · function

```
void UE::Subsonic::Editor::FEventCollectionEditor::CollapseAllEvents()
```

AST · строки 723–732

```
725 Если (EventTreeView.IsValid())
727   Перебор — for (const TSharedPtr<FHandleVariant>& RootHandle : EventTreeRootHandles)
729     Вызывает EventTreeView->SetItemExpansion(RootHandle, false)
```

<a id="sym-328802"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::TryInvokeTab

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 734 · function

```
void UE::Subsonic::Editor::FEventCollectionEditor::TryInvokeTab(FName TabName) const
```

AST · строки 734–740

```
736 Если (TabManager.IsValid())
738   Вызывает TabManager->TryInvokeTab(TabName)
```

<a id="sym-328803"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::RebuildEventTree

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 742 · function

```
void UE::Subsonic::Editor::FEventCollectionEditor::RebuildEventTree(bool bRebuildListView)
```

AST · строки 742–853

```
744 Вызывает ActionComboValues.Reset()
745 Вызывает EventTreeRootHandles.Reset()
746 Вызывает EventTreeChildHandles.Reset()
748 Если (!GEditor)
750   Завершает вызов без значения
753 Объявляет — USubsonicEventCollection* EventCollection = GetEventCollection();
754 Если (!EventCollection)
756   Завершает вызов без значения
760 Если (EventExecuteLerpTimes.Num() > 0)
762   Объявляет — const TMap<FGameplayTag, FSubsonicEvent>& Events = EventCollection->GetDefinition().GetEvents();
763   Цикл — for (auto It = EventExecuteLerpTimes.CreateIterator(); It; ++It)
765     Объявляет — bool bFound = false;
766     Перебор — for (const auto& EventPair : Events)
768       Если (EventPair.Key.GetTagName() == It->Key)
770         Записывает в bFound значение true
771         Выходит из ближайшего цикла или switch — break;
774     Если (!bFound)
776       Вызывает It.RemoveCurrent()
781 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
782 Записывает в CollectionView значение PropertyEditor.CreateSingleProperty(EventCollection, USubsonicEventCollection::GetDefinitionPropertyName(), { })
784 Если (USubsonicEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<USubsonicEditorSubsystem>())
786   Вызывает EditorSubsystem->ForEachActionStruct([this](const UScriptStruct& ActionStruct) { if (!ActionStruct.HasMetaData("Hidden")) { ActionComboValues.Add(MakeShared<FString>(ActionStruct.GetFName().ToString())); } })
795 Операция — using FTagEventPair = TPair<FGameplayTag, FSubsonicEvent>;
796 Операция — using FTagEventPtrPair = TPair<FGameplayTag, const FSubsonicEvent*>;
797 Объявляет — TArray<FTagEventPtrPair> SortedEvents;
798 Вызывает Algo::TransformIf(EventCollection->GetDefinition().GetEvents(), SortedEvents, [this](const FTagEventPair& Pair) { if (EventViewFilter.IsEmpty()) { return true; } if (Pair.Key.GetTagName().ToString().Contains(EventViewFilter)) { return true; } return Pair.Value.GetActionCollection().ContainsByPredicate([this](const FSubsonicEventActionDefinition& Action) { const UScriptStruct* Struct = Action.GetAction().GetScriptStruct(); return Struct && Struct->GetDisplayNameText().ToString().Contains(EventViewFilter); }); }, [this](const FTagEventPair& Pair) { return FTagEventPtrPair(Pair.Key, &Pair.Value); })
820 Вызывает SortedEvents.Sort([](const FTagEventPtrPair& A, const FTagEventPtrPair& B) { return A.Key.GetTagName().LexicalLess(B.Key.GetTagName()); })
824 Перебор — for (const FTagEventPtrPair& Pair : SortedEvents)
826   Объявляет — FHandleVariant EventVariant;
827   Объявляет — const FEventHandle EventHandle = { .Collection = EventCollection->GetHandle(), .EventName = Pair.Key.GetTagName() };
828   Вызывает EventVariant.Set(EventHandle)
829   Объявляет — TSharedPtr<FHandleVariant> EventPtr = MakeShared<FHandleVariant>(MoveTemp(EventVariant));
830   Вызывает EventTreeRootHandles.Add(EventPtr)
832   Объявляет — TArray<TSharedPtr<FHandleVariant>>& ChildHandles = EventTreeChildHandles.Add(Pair.Key.GetTagName());
833   Объявляет — int32 ActionIndex = 0;
834   Перебор — for (const FSubsonicEventActionDefinition& ActionDefinition : Pair.Value->GetActionCollection())
836     Объявляет — FHandleVariant ActionVariant;
837     Объявляет — const FActionHandle ActionHandle = { .Event = EventHandle, .Index = ActionIndex++ };
838     Вызывает ActionVariant.Set(ActionHandle)
839     Вызывает ChildHandles.Add(MakeShared<FHandleVariant>(MoveTemp(ActionVariant)))
843 Если (bRebuildListView && EventTreeView.IsValid())
845   Вызывает EventTreeView->RequestTreeRefresh()
848   Перебор — for (const TSharedPtr<FHandleVariant>& RootHandle : EventTreeRootHandles)
850     Вызывает EventTreeView->SetItemExpansion(RootHandle, true)
```

<a id="sym-328804"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::RebuildEventTree::__anon6215dd7a1e02

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 787 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::RebuildEventTree::__anon6215dd7a1e02(const UScriptStruct& ActionStruct)
```

Лямбда AST · строки 787–792

```
786 Захват лямбды — [this]
788 Если (!ActionStruct.HasMetaData("Hidden"))
790   Вызывает ActionComboValues.Add(MakeShared<FString>(ActionStruct.GetFName().ToString()))
```

<a id="sym-328805"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::RebuildEventTree::__anon6215dd7a1f02

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 800 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::RebuildEventTree::__anon6215dd7a1f02(const FTagEventPair& Pair)
```

Лямбда AST · строки 800–814

```
799 Захват лямбды — [this]
801 Если (EventViewFilter.IsEmpty())
803   Возвращает true
805 Если (Pair.Key.GetTagName().ToString().Contains(EventViewFilter))
807   Возвращает true
809 Возвращает Pair.Value.GetActionCollection().ContainsByPredicate([this](const FSubsonicEventActionDefinition& Action) { const UScriptStruct* Struct = Action.GetAction().GetScriptStruct(); return Struct && Struct->GetDisplayNameText().ToString().Contains(EventViewFilter); })
```

<a id="sym-328806"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::RebuildEventTree::__anon6215dd7a1f02::__anon6215dd7a2002

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 810 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::RebuildEventTree::__anon6215dd7a1f02::__anon6215dd7a2002(const FSubsonicEventActionDefinition& Action)
```

Лямбда AST · строки 810–813

```
809 Захват лямбды — [this]
811 Объявляет — const UScriptStruct* Struct = Action.GetAction().GetScriptStruct();
812 Возвращает Struct && Struct->GetDisplayNameText().ToString().Contains(EventViewFilter)
```

<a id="sym-328807"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::RebuildEventTree::__anon6215dd7a2102

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 816 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::RebuildEventTree::__anon6215dd7a2102(const FTagEventPair& Pair)
```

Лямбда AST · строки 816–818

```
815 Захват лямбды — [this]
817 Возвращает FTagEventPtrPair(Pair.Key, &Pair.Value)
```

<a id="sym-328808"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::RebuildEventTree::__anon6215dd7a2202

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 821 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::RebuildEventTree::__anon6215dd7a2202(const FTagEventPtrPair& A, const FTagEventPtrPair& B)
```

Лямбда AST · строки 821–823

```
820 Захват лямбды — []
822 Возвращает A.Key.GetTagName().LexicalLess(B.Key.GetTagName())
```

<a id="sym-328809"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::RegisterTabSpawners

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 855 · function

```
void UE::Subsonic::Editor::FEventCollectionEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 855–912

```
857 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_SubsonicEventCollectionEditor", "Subsonic EventCollection Editor"))
859 Объявляет — FDetailsViewArgs DetailViewArgs;
860 Записывает в DetailViewArgs.bHideSelectionTip значение true
861 Записывает в DetailViewArgs.NotifyHook значение this
863 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
865 Записывает в ParametersDetailsView значение PropertyModule.CreateDetailView(DetailViewArgs)
866 Вызывает InTabManager->RegisterTabSpawner(EventCollectionEditorPrivate::TabName_Parameters, FOnSpawnTab::CreateLambda([ViewRef = ParametersDetailsView.ToSharedRef()](const FSpawnTabArgs&) { return SNew(SDockTab).Label(LOCTEXT("SubsonicEventCollectionParametersTitle", "Parameters")) [ ViewRef ]; })) .SetDisplayName(LOCTEXT("ParametersTab", "Parameters")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
874 Вызывает InTabManager->RegisterTabSpawner(EventCollectionEditorPrivate::TabName_EventTree, FOnSpawnTab::CreateLambda([ViewRef = InitEventTreeView()](const FSpawnTabArgs& Args) { return SNew(SDockTab).Label(LOCTEXT("SubsonicEventCollectionEventsTreeTitle", "Event Tree")) [ ViewRef ]; })) .SetDisplayName(LOCTEXT("EventTreeTab", "Event Tree")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner"))
883 Записывает в DetailViewArgs.bAllowSearch значение false
884 Записывает в EventTreeInspectorView значение PropertyModule.CreateDetailView(DetailViewArgs)
885 Вызывает InTabManager->RegisterTabSpawner(EventCollectionEditorPrivate::TabName_Inspector, FOnSpawnTab::CreateLambda([ViewRef = EventTreeInspectorView.ToSharedRef()](const FSpawnTabArgs&) { return SNew(SDockTab).Label(LOCTEXT("SubsonicEventCollectionInspectorTitle", "Inspector")) [ ViewRef ]; })) .SetDisplayName(LOCTEXT("InspectorTab", "Inspector")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Properties"))
892 Объявляет — TWeakPtr<FEventCollectionEditor> WeakThis(SharedThis(this));
893 Вызывает EventTreeInspectorView->SetExtensionHandler(MakeShared<FSubsonicPropertyBindingExtension>( [WeakThis](FName EventName) { if (TSharedPtr<FEventCollectionEditor> Editor = WeakThis.Pin()) { // None = collection level parameters, so just invoke/bring focus to that tab if (EventName.IsNone()) { Editor->GetTabManager()->TryInvokeTab(EventCollectionEditorPrivate::TabName_Parameters); } else { Editor->SelectEventInTree(EventName); } } } ))
911 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
```

<a id="sym-328810"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::RegisterTabSpawners::__anon6215dd7a2302

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 867 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::RegisterTabSpawners::__anon6215dd7a2302(const FSpawnTabArgs&)
```

Лямбда AST · строки 867–869

```
866 Захват лямбды — [ViewRef = ParametersDetailsView.ToSharedRef()]
868 Возвращает SNew(SDockTab).Label(LOCTEXT("SubsonicEventCollectionParametersTitle", "Parameters")) [ ViewRef ]
```

<a id="sym-328811"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::RegisterTabSpawners::__anon6215dd7a2402

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 875 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::RegisterTabSpawners::__anon6215dd7a2402(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 875–877

```
874 Захват лямбды — [ViewRef = InitEventTreeView()]
876 Возвращает SNew(SDockTab).Label(LOCTEXT("SubsonicEventCollectionEventsTreeTitle", "Event Tree")) [ ViewRef ]
```

<a id="sym-328812"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::RegisterTabSpawners::__anon6215dd7a2502

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 886 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::RegisterTabSpawners::__anon6215dd7a2502(const FSpawnTabArgs&)
```

Лямбда AST · строки 886–888

```
885 Захват лямбды — [ViewRef = EventTreeInspectorView.ToSharedRef()]
887 Возвращает SNew(SDockTab).Label(LOCTEXT("SubsonicEventCollectionInspectorTitle", "Inspector")) [ ViewRef ]
```

<a id="sym-328813"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::RegisterTabSpawners::__anon6215dd7a2602

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 895 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::RegisterTabSpawners::__anon6215dd7a2602(FName EventName)
```

Лямбда AST · строки 895–908

```
894 Захват лямбды — [WeakThis]
896 Если (TSharedPtr<FEventCollectionEditor> Editor = WeakThis.Pin())
899   Если (EventName.IsNone())
901     Вызывает Editor->GetTabManager()->TryInvokeTab(EventCollectionEditorPrivate::TabName_Parameters)
903   Иначе
905     Вызывает Editor->SelectEventInTree(EventName)
```

<a id="sym-328814"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::UnregisterTabSpawners

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 914 · function

```
void UE::Subsonic::Editor::FEventCollectionEditor::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 914–921

```
916 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
918 Вызывает InTabManager->UnregisterTabSpawner(EventCollectionEditorPrivate::TabName_EventTree)
919 Вызывает InTabManager->UnregisterTabSpawner(EventCollectionEditorPrivate::TabName_Inspector)
920 Вызывает InTabManager->UnregisterTabSpawner(EventCollectionEditorPrivate::TabName_Parameters)
```

<a id="sym-328815"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::~FEventCollectionEditor

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 923 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::~FEventCollectionEditor()
```

AST · строки 923–936

```
925 Если (USubsonicEventCollection* Collection = GetEventCollection())
927   Вызывает Collection->GetMutableDefinition().GetOnStaleBindingsDetectedDelegate().Remove(StaleBindingsDelegateHandle)
930 Вызывает StopAudition()
932 Если (GEditor)
934   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-328816"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::InitBindings

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 938 · function

```
void UE::Subsonic::Editor::FEventCollectionEditor::InitBindings()
```

AST · строки 938–984

```
940 Объявляет — using namespace UE::Subsonic::Core;
941 Объявляет — using namespace UE::Subsonic::Core::BindingUtils;
943 Объявляет — USubsonicEventCollection* Collection = GetEventCollection();
944 Если (!Collection)
946   Завершает вызов без значения
949 Объявляет — FSubsonicEventCollectionDefinition& Definition = Collection->GetMutableDefinition();
950 Вызывает Definition.RemoveStaleBindings(Collection->GetHandle())
951 Объявляет — BindingUtils::FOnStaleBindingsDetected& StaleBindingsDelegate = Definition.GetOnStaleBindingsDetectedDelegate();
952 Вызывает StaleBindingsDelegate.Remove(StaleBindingsDelegateHandle)
956 Записывает в StaleBindingsDelegateHandle значение StaleBindingsDelegate.AddLambda([WeakCol = TWeakObjectPtr<USubsonicEventCollection>(Collection)](const FStaleBindingsMap& StaleBindings, EStaleBindingResponse& OutResponse) { // Ignore if another delegate handler responded that it reverted on stale binding detection. if (OutResponse != EStaleBindingResponse::Revert) { if (const USubsonicEventCollection* PinnedCol = WeakCol.Get()) { BindingUtils::PromptForStaleBindings(PinnedCol->GetDefinition(), StaleBindings, OutResponse); } // Deferred to next tick: the current transaction must finish posting before // it can be rolled back. The lambda is intentionally fire-and-forget with // no captures from the surrounding stack, so no lifetime concerns arise. // bCanRedo is false because the reverted parameter change left stale bindings // that were declined — re-applying it would reintroduce the same stale state. if (OutResponse == EStaleBindingResponse::Revert) { FTSTicker::GetCoreTicker().AddTicker(TEXT("SubsonicEventCollectionEditor::UndoParameterTransaction"), 0.0f, [](float) { if (GEditor) { GEditor->UndoTransaction(false /* bCanRedo */); } return false; }); } } })
```

<a id="sym-328817"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::InitBindings::__anon6215dd7a2702

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 957 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::InitBindings::__anon6215dd7a2702(const FStaleBindingsMap& StaleBindings, EStaleBindingResponse& OutResponse)
```

Лямбда AST · строки 957–983

```
956 Захват лямбды — [WeakCol = TWeakObjectPtr<USubsonicEventCollection>(Collection)]
959 Если (OutResponse != EStaleBindingResponse::Revert)
961   Если (const USubsonicEventCollection* PinnedCol = WeakCol.Get())
963     Вызывает BindingUtils::PromptForStaleBindings(PinnedCol->GetDefinition(), StaleBindings, OutResponse)
971   Если (OutResponse == EStaleBindingResponse::Revert)
973     Вызывает FTSTicker::GetCoreTicker().AddTicker(TEXT("SubsonicEventCollectionEditor::UndoParameterTransaction"), 0.0f, [](float) { if (GEditor) { GEditor->UndoTransaction(false /* bCanRedo */); } return false; })
```

<a id="sym-328818"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::InitBindings::__anon6215dd7a2702::__anon6215dd7a2802

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 974 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::InitBindings::__anon6215dd7a2702::__anon6215dd7a2802(float)
```

Лямбда AST · строки 974–980

```
973 Захват лямбды — []
975 Если (GEditor)
977   Вызывает GEditor->UndoTransaction(false /* bCanRedo */)
979 Возвращает false
```

<a id="sym-328819"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::Init

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 986 · function

```
void UE::Subsonic::Editor::FEventCollectionEditor::Init(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,USubsonicEventCollection & InEventCollection)
```

AST · строки 986–1085

```
989 Вызывает InEventCollection.SetFlags(RF_Transactional)
991 Если (GEditor)
993   Вызывает GEditor->RegisterForUndo(this)
996 Записывает в ParametersStack значение FTabManager::NewStack() ->SetSizeCoefficient(0.33f) ->SetHideTabWell(true) ->AddTab(EventCollectionEditorPrivate::TabName_Parameters, ETabState::OpenedTab)
1001 Записывает в EventTreeStack значение FTabManager::NewStack() ->SetSizeCoefficient(0.33f) ->SetHideTabWell(true) ->AddTab(EventCollectionEditorPrivate::TabName_EventTree, ETabState::OpenedTab)
1006 Записывает в DetailsStack значение FTabManager::NewStack() ->SetSizeCoefficient(0.34f) ->SetHideTabWell(true) ->AddTab(EventCollectionEditorPrivate::TabName_Inspector, ETabState::OpenedTab)
1011 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_SubsonicEventCollectionEditor_Layout_v7") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( ParametersStack.ToSharedRef() ) ->Split ( EventTreeStack.ToSharedRef() ) ->Split ( DetailsStack.ToSharedRef() ) );
1030 Вызывает FEventCollectionEditorCommands::Register()
1031 Вызывает BuildTransport()
1034 Объявляет — constexpr bool bCreateDefaultStandaloneMenu = true;
1035 Объявляет — constexpr bool bCreateDefaultToolbar = true;
1036 Объявляет — constexpr bool bToolbarFocusable = false;
1037 Объявляет — constexpr bool bUseSmallToolbarIcons = true;
1039 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, FName("SubsonicEventCollectionEditorApp"), StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, &InEventCollection, bToolbarFocusable, bUseSmallToolbarIcons)
1051 Объявляет — USubsonicEventCollection* EventCollection = GetEventCollection();
1052 Вызывает check(EventCollection)
1054 Вызывает InitBindings()
1056 Вызывает RebuildEventTree(true /* bRebuildListView */)
1058 Если (ParametersDetailsView.IsValid())
1060   Вызывает ParametersView.Reset(NewObject<USubsonicCollectionParametersView>())
1061   Вызывает ParametersView->SetCollection(EventCollection)
1062   Вызывает ParametersDetailsView->SetObject(ParametersView.Get())
1065 Если (EventTreeInspectorView.IsValid())
1067   Вызывает TreeDetailsView.Reset(NewObject<USubsonicEventTreeDetailsView>())
1068   Вызывает TreeDetailsView->SetCollection(EventCollection)
1069   Вызывает EventTreeInspectorView->SetObject(TreeDetailsView.Get())
1072 Вызывает RegenerateMenusAndToolbars()
1073 Объявляет — const FEventCollectionEditorCommands& Commands = FEventCollectionEditorCommands::Get();
1074 Вызывает ToolkitCommands->MapAction( Commands.StartAudition, FExecuteAction::CreateSP(this, &FEventCollectionEditor::StartAudition))
1078 Вызывает ToolkitCommands->MapAction( Commands.StopAudition, FExecuteAction::CreateSP(this, &FEventCollectionEditor::StopAudition))
1082 Вызывает ToolkitCommands->MapAction( Commands.ToggleAudition, FExecuteAction::CreateSP(this, &FEventCollectionEditor::ToggleAudition))
```

<a id="sym-328820"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::InitEventTreeView

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1087 · function

```
TSharedRef<SWidget> UE::Subsonic::Editor::FEventCollectionEditor::InitEventTreeView()
```

AST · строки 1087–1234

```
1089 Объявляет — TSharedRef<SHeaderRow> EventTreeHeader = SNew(SHeaderRow);
1090 Вызывает EventTreeHeader->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId("Events") .DefaultTooltip(LOCTEXT("EventsColumn_Tooltip", "Events that can be executed at runtime by code or script.")) .VAlignHeader(VAlign_Center) .VAlignCell(VAlign_Center) .HAlignHeader(HAlign_Left) .HAlignCell(HAlign_Fill) .HeaderContentPadding(FMargin(10.0f, 5.0f)) .HeaderContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .FillWidth(1.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Text(LOCTEXT("EventsColumn_DisplayName", "Events")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .HAlign(HAlign_Right) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([this]() { TransactEventCollection(LOCTEXT("AddEventDescription", "Add new Subsonic event to collection"), [&](Core::FSubsonicEventCollectionDefinition& Definition) { if (FSubsonicEvent* NewEvent = Definition.AddEvent()) { RebuildEventTree(true /* bRebuildListView */); } }); return FReply::Handled(); }) .ToolTipText(LOCTEXT("AddEventToolTip", "Add event to collection")) .ForegroundColor(FSlateColor::UseForeground()) .ContentPadding(0) .IsFocusable(false) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.AddCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([this]() { TransactEventCollection(LOCTEXT("ClearAllEventsDescription", "Clear all Subsonic Collection Events"), [&](Core::FSubsonicEventCollectionDefinition& Definition) { Definition.ClearEvents(); RebuildEventTree(true /* bRebuildListView */); }); return FReply::Handled(); }) .ToolTipText(LOCTEXT("DeleteAllEventsToolTip", "Delete all events in collection")) .ForegroundColor(FSlateColor::UseForeground()) .ContentPadding(0) .IsFocusable(false) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .HasDownArrow(false) .ContentPadding(0) .ForegroundColor(FSlateColor::UseForeground()) .ToolTipText(LOCTEXT("EventTreeOptionsToolTip", "Event tree options")) .OnGetMenuContent_Lambda([this]() { FMenuBuilder MenuBuilder(true, nullptr); MenuBuilder.AddMenuEntry( LOCTEXT("ExpandAllEvents", "Expand All"), LOCTEXT("ExpandAllEvents_Tooltip", "Expand all events in the tree"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FEventCollectionEditor::ExpandAllEvents)) ); MenuBuilder.AddMenuEntry( LOCTEXT("CollapseAllEvents", "Collapse All"), LOCTEXT("CollapseAllEvents_Tooltip", "Collapse all events in the tree"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FEventCollectionEditor::CollapseAllEvents)) ); return MenuBuilder.MakeWidget(); }) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Filter")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] )
1203 Объявляет — auto SetFilterString = [this](const FText& InFilterText) { EventViewFilter = InFilterText.ToString(); RebuildEventTree(true /* bRebuildListView */); };
1208 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(6.f) .FillWidth(1.0f) [ SNew(SSearchBox) .HintText(LOCTEXT("SearchDetailsHint", "Search")) .OnTextChanged_Lambda(SetFilterString) .AddMetaData<FTagMetaData>(TEXT("Details.Search")) ] ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(EventTreeView, STreeView<TSharedPtr<FHandleVariant>>) .HeaderRow(EventTreeHeader) .TreeItemsSource(&EventTreeRootHandles) .OnGetChildren(this, &FEventCollectionEditor::OnEventTree_GetChildren) .OnGenerateRow(this, &FEventCollectionEditor::OnEventTree_GenerateRow) .OnSelectionChanged(this, &FEventCollectionEditor::OnEventTree_RowSelected) .SelectionMode(ESelectionMode::Single) ]
```

<a id="sym-328821"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::InitEventTreeView::__anon6215dd7a2902

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1119 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::InitEventTreeView::__anon6215dd7a2902()
```

Лямбда AST · строки 1119–1128

```
1118 Захват лямбды — [this]
1120 Вызывает TransactEventCollection(LOCTEXT("AddEventDescription", "Add new Subsonic event to collection"), [&](Core::FSubsonicEventCollectionDefinition& Definition) { if (FSubsonicEvent* NewEvent = Definition.AddEvent()) { RebuildEventTree(true /* bRebuildListView */); } })
1127 Возвращает FReply::Handled()
```

<a id="sym-328822"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::InitEventTreeView::__anon6215dd7a2902::__anon6215dd7a2a02

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1121 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::InitEventTreeView::__anon6215dd7a2902::__anon6215dd7a2a02(Core::FSubsonicEventCollectionDefinition& Definition)
```

Лямбда AST · строки 1121–1126

```
1120 Захват лямбды — [&]
1122 Если (FSubsonicEvent* NewEvent = Definition.AddEvent())
1124   Вызывает RebuildEventTree(true /* bRebuildListView */)
```

<a id="sym-328823"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::InitEventTreeView::__anon6215dd7a2b02

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1147 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::InitEventTreeView::__anon6215dd7a2b02()
```

Лямбда AST · строки 1147–1154

```
1146 Захват лямбды — [this]
1148 Вызывает TransactEventCollection(LOCTEXT("ClearAllEventsDescription", "Clear all Subsonic Collection Events"), [&](Core::FSubsonicEventCollectionDefinition& Definition) { Definition.ClearEvents(); RebuildEventTree(true /* bRebuildListView */); })
1153 Возвращает FReply::Handled()
```

<a id="sym-328824"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::InitEventTreeView::__anon6215dd7a2b02::__anon6215dd7a2c02

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1149 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::InitEventTreeView::__anon6215dd7a2b02::__anon6215dd7a2c02(Core::FSubsonicEventCollectionDefinition& Definition)
```

Лямбда AST · строки 1149–1152

```
1148 Захват лямбды — [&]
1150 Вызывает Definition.ClearEvents()
1151 Вызывает RebuildEventTree(true /* bRebuildListView */)
```

<a id="sym-328825"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::InitEventTreeView::__anon6215dd7a2d02

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1177 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::InitEventTreeView::__anon6215dd7a2d02()
```

Лямбда AST · строки 1177–1192

```
1176 Захват лямбды — [this]
1178 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
1179 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ExpandAllEvents", "Expand All"), LOCTEXT("ExpandAllEvents_Tooltip", "Expand all events in the tree"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FEventCollectionEditor::ExpandAllEvents)) )
1185 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CollapseAllEvents", "Collapse All"), LOCTEXT("CollapseAllEvents_Tooltip", "Collapse all events in the tree"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FEventCollectionEditor::CollapseAllEvents)) )
1191 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-328826"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::InitEventTreeView::__anon6215dd7a2e02

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1204 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::InitEventTreeView::__anon6215dd7a2e02(const FText& InFilterText)
```

Лямбда AST · строки 1204–1207

```
1203 Захват лямбды — [this]
1205 Записывает в EventViewFilter значение InFilterText.ToString()
1206 Вызывает RebuildEventTree(true /* bRebuildListView */)
```

<a id="sym-328827"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::TransactEvent

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1236 · function

```
void UE::Subsonic::Editor::FEventCollectionEditor::TransactEvent(const FEventHandle EventHandle,FText Description,TFunctionRef<void (Core::FSubsonicEvent &)> TransactionFunc) const
```

AST · строки 1236–1249

```
1238 Объявляет — using namespace UE::Subsonic::Core;
1240 Если (USubsonicEventCollection* Collection = GetEventCollection())
1242   Если (FSubsonicEvent* Event = Collection->GetMutableDefinition().FindMutableEvent(EventHandle))
1244     Объявляет — FScopedTransaction Transaction(Description);
1245     Вызывает Collection->Modify()
1246     Вызывает TransactionFunc(*Event)
```

<a id="sym-328828"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::TransactEventCollection

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1251 · function

```
void UE::Subsonic::Editor::FEventCollectionEditor::TransactEventCollection(FText Description,TFunctionRef<void (FSubsonicEventCollectionDefinition &)> TransactionFunc) const
```

AST · строки 1251–1257

```
1253 Если (USubsonicEventCollection* Collection = GetEventCollection())
1255   Вызывает UE::Subsonic::Editor::TransactEventCollection(Description, *Collection, TransactionFunc)
```

<a id="sym-328829"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::GetEventCollection

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1259 · function

```
USubsonicEventCollection * UE::Subsonic::Editor::FEventCollectionEditor::GetEventCollection() const
```

AST · строки 1259–1262

```
1261 Возвращает Cast<USubsonicEventCollection>(GetEditingObject())
```

<a id="sym-328830"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::GetToolkitFName

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1264 · function

```
FName UE::Subsonic::Editor::FEventCollectionEditor::GetToolkitFName() const
```

AST · строки 1264–1267

```
1266 Возвращает FEventCollectionEditor::EditorName
```

<a id="sym-328831"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::GetBaseToolkitName

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1269 · function

```
FText UE::Subsonic::Editor::FEventCollectionEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Subsonic Event Collection Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1269–1272

```
1271 Возвращает LOCTEXT("AppLabel", "Subsonic Event Collection Editor")
```

<a id="sym-328832"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::GetWorldCentricTabPrefix

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1274 · function

```
FString UE::Subsonic::Editor::FEventCollectionEditor::GetWorldCentricTabPrefix() const
```

AST · строки 1274–1277

```
1276 Возвращает LOCTEXT("WorldCentricTabPrefix", "Subsonic Event Collection ").ToString()
```

<a id="sym-328833"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::GetWorldCentricTabColorScale

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1279 · function

```
FLinearColor UE::Subsonic::Editor::FEventCollectionEditor::GetWorldCentricTabColorScale() const
```

AST · строки 1279–1287

```
1281 Если (const ISlateStyle* Style = FSlateStyleRegistry::FindSlateStyle("SubsonicStyle"))
1283   Возвращает Style->GetColor("SubsonicEventCollection.Color")
1286 Возвращает FLinearColor(0.3f, 0.2f, 0.5f, 0.5f)
```

<a id="sym-328834"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::GetDefaultTabIcon

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1289 · function

```
const FSlateBrush * UE::Subsonic::Editor::FEventCollectionEditor::GetDefaultTabIcon() const
```

AST · строки 1289–1306

```
1291 Если (const ISlateStyle* Style = FSlateStyleRegistry::FindSlateStyle("SubsonicStyle"))
1293   Если (const FSlateBrush* Brush = Style->GetBrush("SubsonicEditor.SubsonicEventCollection.Icon"))
1295     Возвращает Brush
1299 Если (const FSlateBrush* NoBrush = FAppStyle::GetBrush("NoBrush"))
1301   Возвращает NoBrush
1304 Объявляет — static const FSlateBrush NullBrush;
1305 Возвращает &NullBrush
```

<a id="sym-328835"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::GetDefaultTabColor

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1308 · function

```
FLinearColor UE::Subsonic::Editor::FEventCollectionEditor::GetDefaultTabColor() const
```

AST · строки 1308–1316

```
1310 Если (const ISlateStyle* Style = FSlateStyleRegistry::FindSlateStyle("SubsonicStyle"))
1312   Возвращает Style->GetColor("SubsonicEventCollection.Color")
1315 Возвращает FAssetEditorToolkit::GetDefaultTabColor()
```

<a id="sym-328836"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::InsertAction

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1318 · function

```
Core::FSubsonicEventActionDefinition * UE::Subsonic::Editor::FEventCollectionEditor::InsertAction(const FEventCollectionEditor::FHandleVariant & InHandleVariant)
```

AST · строки 1318–1336

```
1320 Объявляет — FSubsonicEventActionDefinition* NewAction= nullptr;
1322 Объявляет — const FText TransactionDesc = FText::Format( InHandleVariant.IsEvent() ? LOCTEXT("AddActionToEndofEventToolTip_Format", "Add action to end of event '{0}' array") : LOCTEXT("InsertActionInEventToolTip_Format", "Insert new action in event '{0}' array"), FText::FromName(InHandleVariant.GetEvent().EventName));
1328 Вызывает TransactEventCollection(TransactionDesc, [&](FSubsonicEventCollectionDefinition& Definition) { const FEventHandle& EventHandle = InHandleVariant.GetEvent(); int32 InsertIndex = InHandleVariant.IsEvent() ? INDEX_NONE : InHandleVariant.GetAction().Index; NewAction = Definition.AddAction(EventHandle, InsertIndex); })
1335 Возвращает NewAction
```

<a id="sym-328837"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::InsertAction::__anon6215dd7a2f02

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1329 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::InsertAction::__anon6215dd7a2f02(FSubsonicEventCollectionDefinition& Definition)
```

Лямбда AST · строки 1329–1333

```
1328 Захват лямбды — [&]
1330 Объявляет — const FEventHandle& EventHandle = InHandleVariant.GetEvent();
1331 Объявляет — int32 InsertIndex = InHandleVariant.IsEvent() ? INDEX_NONE : InHandleVariant.GetAction().Index;
1332 Записывает в NewAction значение Definition.AddAction(EventHandle, InsertIndex)
```

<a id="sym-328838"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::MoveDroppedAction

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1338 · function

```
void UE::Subsonic::Editor::FEventCollectionEditor::MoveDroppedAction(const FActionHandle & SourceAction,const FHandleVariant & TargetHandle,EItemDropZone DropZone)
```

AST · строки 1338–1411

```
1340 Объявляет — using namespace UE::Subsonic::Core;
1342 Если (TargetHandle.IsAction() && SourceAction == TargetHandle.GetAction())
1344   Завершает вызов без значения
1347 Вызывает TransactEventCollection(LOCTEXT("MoveActionDescription", "Move action in Subsonic Event Collection"), [&](FSubsonicEventCollectionDefinition& Definition) { FSubsonicEvent* SourceEvent = Definition.FindMutableEvent(SourceAction.Event); if (!SourceEvent) { return; } TArray<FSubsonicEventActionDefinition>& SourceActions = SourceEvent->GetMutableActionCollection(); if (!SourceActions.IsValidIndex(SourceAction.Index)) { return; } FSubsonicEvent* TargetEvent = Definition.FindMutableEvent(TargetHandle.GetEvent()); if (!TargetEvent) { return; } const int32 TargetIndex = TargetHandle.IsEvent() ? TargetEvent->GetActionCollection().Num() : TargetHandle.GetAction().Index; FSubsonicEventActionDefinition MovedAction = MoveTemp(SourceActions[SourceAction.Index]); SourceActions.RemoveAt(SourceAction.Index); int32 InsertAt = INDEX_NONE; const int32 SourceIndex = SourceAction.Index; switch (DropZone) { case EItemDropZone::AboveItem: { InsertAt = (TargetIndex > SourceIndex) ? TargetIndex - 1 : TargetIndex; } break; case EItemDropZone::BelowItem: { InsertAt = (TargetIndex >= SourceIndex) ? TargetIndex : TargetIndex + 1; } break; case EItemDropZone::OntoItem: default: { InsertAt = TargetIndex; } break; } TArray<FSubsonicEventActionDefinition>& TargetActions = TargetEvent->GetMutableActionCollection(); if (InsertAt != INDEX_NONE && TargetActions.Num() >= InsertAt) { TargetActions.Insert(MoveTemp(MovedAction), InsertAt); } else { TargetActions.Add(MoveTemp(MovedAction)); } })
1410 Вызывает RebuildEventTree(true /* bRebuildListView */)
```

<a id="sym-328839"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::MoveDroppedAction::__anon6215dd7a3002

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1348 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::MoveDroppedAction::__anon6215dd7a3002(FSubsonicEventCollectionDefinition& Definition)
```

Лямбда AST · строки 1348–1408

```
1347 Захват лямбды — [&]
1349 Объявляет — FSubsonicEvent* SourceEvent = Definition.FindMutableEvent(SourceAction.Event);
1350 Если (!SourceEvent)
1352   Завершает вызов без значения
1355 Объявляет — TArray<FSubsonicEventActionDefinition>& SourceActions = SourceEvent->GetMutableActionCollection();
1356 Если (!SourceActions.IsValidIndex(SourceAction.Index))
1358   Завершает вызов без значения
1361 Объявляет — FSubsonicEvent* TargetEvent = Definition.FindMutableEvent(TargetHandle.GetEvent());
1362 Если (!TargetEvent)
1364   Завершает вызов без значения
1367 Объявляет — const int32 TargetIndex = TargetHandle.IsEvent() ? TargetEvent->GetActionCollection().Num() : TargetHandle.GetAction().Index;
1371 Объявляет — FSubsonicEventActionDefinition MovedAction = MoveTemp(SourceActions[SourceAction.Index]);
1372 Вызывает SourceActions.RemoveAt(SourceAction.Index)
1374 Объявляет — int32 InsertAt = INDEX_NONE;
1375 Объявляет — const int32 SourceIndex = SourceAction.Index;
1376 Выбор ветви — switch (DropZone)
1378   Ветка EItemDropZone::AboveItem
1380     Записывает в InsertAt значение (TargetIndex > SourceIndex) ? TargetIndex - 1 : TargetIndex
1382     Выходит из ближайшего цикла или switch — break;
1384   Ветка EItemDropZone::BelowItem
1386     Записывает в InsertAt значение (TargetIndex >= SourceIndex) ? TargetIndex : TargetIndex + 1
1388     Выходит из ближайшего цикла или switch — break;
1390   Ветка EItemDropZone::OntoItem
1391   Ветка default
1393     Записывает в InsertAt значение TargetIndex
1395     Выходит из ближайшего цикла или switch — break;
1398 Объявляет — TArray<FSubsonicEventActionDefinition>& TargetActions = TargetEvent->GetMutableActionCollection();
1399 Если (InsertAt != INDEX_NONE && TargetActions.Num() >= InsertAt)
1401   Вызывает TargetActions.Insert(MoveTemp(MovedAction), InsertAt)
1403 Иначе
1405   Вызывает TargetActions.Add(MoveTemp(MovedAction))
```

<a id="sym-328840"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::BuildTransport

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1413 · function

```
void UE::Subsonic::Editor::FEventCollectionEditor::BuildTransport()
```

AST · строки 1413–1467

```
1415 Объявляет — TSharedRef<FExtender> ToolbarExtender = MakeShared<FExtender>();
1416 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateLambda([this](FToolBarBuilder& ToolbarBuilder) { const FEventCollectionEditorCommands& Commands = FEventCollectionEditorCommands::Get(); ToolbarBuilder.BeginSection("Transport"); { ToolbarBuilder.BeginStyleOverride("Toolbar.BackplateLeft"); { ToolbarBuilder.AddToolBarButton(Commands.StartAudition, NAME_None, { }, { }, TAttribute<FSlateIcon>::Create([this]() { if (!PreviewExecutor.IsValid()) { static const FSlateIcon IconInactive = FSlateIcon("SubsonicStyle", "SubsonicEditor.Play.Inactive.Valid"); return IconInactive; } static const FSlateIcon IconActive = FSlateIcon("SubsonicStyle", "SubsonicEditor.Play.Active.Valid"); return IconActive; }) ); } ToolbarBuilder.EndStyleOverride(); ToolbarBuilder.BeginStyleOverride("Toolbar.BackplateRight"); { ToolbarBuilder.AddToolBarButton(Commands.StopAudition, NAME_None, { }, { }, TAttribute<FSlateIcon>::Create([this]() { if (PreviewExecutor.IsValid()) { static const FSlateIcon IconActive = FSlateIcon("SubsonicStyle", "SubsonicEditor.Stop.Active"); return IconActive; } static const FSlateIcon IconInactive = FSlateIcon("SubsonicStyle", "SubsonicEditor.Stop.Inactive"); return IconInactive; }) ); } ToolbarBuilder.EndStyleOverride(); } ToolbarBuilder.EndSection(); }) )
1466 Вызывает AddToolbarExtender(ToolbarExtender)
```

<a id="sym-328841"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::BuildTransport::__anon6215dd7a3102

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1421 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::BuildTransport::__anon6215dd7a3102(FToolBarBuilder& ToolbarBuilder)
```

Лямбда AST · строки 1421–1463

```
1420 Захват лямбды — [this]
1422 Объявляет — const FEventCollectionEditorCommands& Commands = FEventCollectionEditorCommands::Get();
1424 Вызывает ToolbarBuilder.BeginSection("Transport")
1426 Вызывает ToolbarBuilder.BeginStyleOverride("Toolbar.BackplateLeft")
1428 Вызывает ToolbarBuilder.AddToolBarButton(Commands.StartAudition, NAME_None, { }, { }, TAttribute<FSlateIcon>::Create([this]() { if (!PreviewExecutor.IsValid()) { static const FSlateIcon IconInactive = FSlateIcon("SubsonicStyle", "SubsonicEditor.Play.Inactive.Valid"); return IconInactive; } static const FSlateIcon IconActive = FSlateIcon("SubsonicStyle", "SubsonicEditor.Play.Active.Valid"); return IconActive; }) )
1442 Вызывает ToolbarBuilder.EndStyleOverride()
1444 Вызывает ToolbarBuilder.BeginStyleOverride("Toolbar.BackplateRight")
1446 Вызывает ToolbarBuilder.AddToolBarButton(Commands.StopAudition, NAME_None, { }, { }, TAttribute<FSlateIcon>::Create([this]() { if (PreviewExecutor.IsValid()) { static const FSlateIcon IconActive = FSlateIcon("SubsonicStyle", "SubsonicEditor.Stop.Active"); return IconActive; } static const FSlateIcon IconInactive = FSlateIcon("SubsonicStyle", "SubsonicEditor.Stop.Inactive"); return IconInactive; }) )
1460 Вызывает ToolbarBuilder.EndStyleOverride()
1462 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-328842"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::BuildTransport::__anon6215dd7a3102::__anon6215dd7a3202

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1430 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::BuildTransport::__anon6215dd7a3102::__anon6215dd7a3202()
```

Лямбда AST · строки 1430–1439

```
1429 Захват лямбды — [this]
1431 Если (!PreviewExecutor.IsValid())
1433   Объявляет — static const FSlateIcon IconInactive = FSlateIcon("SubsonicStyle", "SubsonicEditor.Play.Inactive.Valid");
1434   Возвращает IconInactive
1437 Объявляет — static const FSlateIcon IconActive = FSlateIcon("SubsonicStyle", "SubsonicEditor.Play.Active.Valid");
1438 Возвращает IconActive
```

<a id="sym-328843"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::BuildTransport::__anon6215dd7a3102::__anon6215dd7a3302

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1448 · function

```
UE::Subsonic::Editor::FEventCollectionEditor::BuildTransport::__anon6215dd7a3102::__anon6215dd7a3302()
```

Лямбда AST · строки 1448–1457

```
1447 Захват лямбды — [this]
1449 Если (PreviewExecutor.IsValid())
1451   Объявляет — static const FSlateIcon IconActive = FSlateIcon("SubsonicStyle", "SubsonicEditor.Stop.Active");
1452   Возвращает IconActive
1455 Объявляет — static const FSlateIcon IconInactive = FSlateIcon("SubsonicStyle", "SubsonicEditor.Stop.Inactive");
1456 Возвращает IconInactive
```

<a id="sym-328844"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::ExecutePreviewEvent

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1469 · function

```
void UE::Subsonic::Editor::FEventCollectionEditor::ExecutePreviewEvent(const FEventHandle & EventHandle)
```

AST · строки 1469–1507

```
1471 Если (!PreviewExecutor.IsValid())
1473   Вызывает RestartAudition(false /* bAutoEventsEnabled */)
1476 Если (PreviewExecutor.IsValid())
1478   Вызывает PreviewExecutor->GetExecutor().ExecuteEvent(EventHandle.EventName)
1481   Вызывает EventExecuteLerpTimes.Add(EventHandle.EventName, FSlateApplication::Get().GetCurrentTime())
1484   Если (EventTreeView.IsValid())
1486     Вызывает EventTreeView->RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateLambda( [this](double, float) -> EActiveTimerReturnType { const double Now = FSlateApplication::Get().GetCurrentTime(); bool bAnyActive = false; for (auto It = EventExecuteLerpTimes.CreateIterator(); It; ++It) { if (Now - It->Value < EventCollectionEditorPrivate::IconLerpDuration) { bAnyActive = true; } else { It.RemoveCurrent(); } } return bAnyActive ? EActiveTimerReturnType::Continue : EActiveTimerReturnType::Stop; } ))
```

<a id="sym-328845"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::ExecutePreviewEvent::__anon6215dd7a3402

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1488 · function

```
EActiveTimerReturnType UE::Subsonic::Editor::FEventCollectionEditor::ExecutePreviewEvent::__anon6215dd7a3402(double, float)
```

Лямбда AST · строки 1488–1503

```
1487 Захват лямбды — [this]
1489 Объявляет — const double Now = FSlateApplication::Get().GetCurrentTime();
1490 Объявляет — bool bAnyActive = false;
1491 Цикл — for (auto It = EventExecuteLerpTimes.CreateIterator(); It; ++It)
1493   Если (Now - It->Value < EventCollectionEditorPrivate::IconLerpDuration)
1495     Записывает в bAnyActive значение true
1497   Иначе
1499     Вызывает It.RemoveCurrent()
1502 Возвращает bAnyActive ? EActiveTimerReturnType::Continue : EActiveTimerReturnType::Stop
```

<a id="sym-328846"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::GetEditorName

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1509 · function

```
FName UE::Subsonic::Editor::FEventCollectionEditor::GetEditorName() const
```

AST · строки 1509–1512

```
1511 Возвращает FEventCollectionEditor::EditorName
```

<a id="sym-328847"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::NotifyPostChange

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1514 · function

```
void UE::Subsonic::Editor::FEventCollectionEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 1514–1572

```
1516 Объявляет — using namespace UE::Subsonic::Core;
1518 Если (EventTreeInspectorView.IsValid())
1520   Вызывает EventTreeInspectorView->ForceRefresh()
1523 Если (!PreviewExecutor.IsValid() || !TreeDetailsView.IsValid() || TreeDetailsView->ActionIndex < 0)
1525   Завершает вызов без значения
1528 Объявляет — const USubsonicEventCollection* Collection = GetEventCollection();
1529 Если (!Collection)
1531   Завершает вызов без значения
1534 Объявляет — const FCollectionHandle CollectionHandle = Collection->GetHandle();
1535 Объявляет — const FActionHandle ActionHandle = { .Event = { .Collection = CollectionHandle, .EventName = TreeDetailsView->Event }, .Index = TreeDetailsView->ActionIndex };
1540 Объявляет — const FSubsonicEventActionDefinition* ActionDef = Collection->GetDefinition().FindAction(ActionHandle);
1541 Если (!ActionDef)
1543   Завершает вызов без значения
1546 Объявляет — const auto* PlayAction = ActionDef->GetAction().GetPtr<FSubsonicEventAction_GeneratorSourcePlay>();
1547 Если (!PlayAction)
1549   Завершает вызов без значения
1552 Объявляет — const FExecutorScopeKey ScopeKey(PreviewExecutor->GetExecutor());
1553 Объявляет — USubsonicGeneratorSourceSubscriber* Subscriber = FindDeviceSubsystem<USubsonicGeneratorSourceSubscriber>(ScopeKey);
1554 Если (!Subscriber)
1556   Завершает вызов без значения
1559 Выбор ветви — switch (PlayAction->Scope)
1561   Ветка ESubsonicExecutionScope::Global
1562     Вызывает Subscriber->SetAuthoredParameters(PlayAction->Name, PlayAction->Parameters)
1563     Выходит из ближайшего цикла или switch — break;
1565   Ветка ESubsonicExecutionScope::Executor
1566     Вызывает Subscriber->SetAuthoredParameters(ScopeKey, PlayAction->Name, PlayAction->Parameters)
1567     Выходит из ближайшего цикла или switch — break;
1569   Ветка default
1570     Вызывает checkNoEntry()
```

<a id="sym-328848"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::PostUndo

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1574 · function

```
void UE::Subsonic::Editor::FEventCollectionEditor::PostUndo(bool bSuccess)
```

AST · строки 1574–1579

```
1576 Вызывает FSlateApplication::Get().DismissAllMenus()
1577 Вызывает RebuildEventTree(true /* bRebuildListView */)
1578 Вызывает FEditorUndoClient::PostUndo(bSuccess)
```

<a id="sym-328849"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::RestartAudition

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1581 · function

```
void UE::Subsonic::Editor::FEventCollectionEditor::RestartAudition(bool bAutoEventsEnabled)
```

AST · строки 1581–1638

```
1583 Если (const USubsonicEventCollection* EventCollection = GetEventCollection())
1585   Если (FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager())
1587     Если (FAudioDeviceHandle ActiveDevice = DeviceManager->GetActiveAudioDevice(); ActiveDevice.IsValid())
1589       Если (PreviewExecutor.IsValid())
1591         Вызывает PreviewExecutor->Unregister()
1594       Объявляет — UObject* TransientObject = GetTransientPackageAsObject();
1595       Вызывает check(TransientObject)
1596       Вызывает PreviewExecutor.Reset(USubsonicEventCollectionExecutor::Create(*TransientObject, "PreviewExecutor", *EventCollection, ActiveDevice.GetDeviceID()))
1598       Если (bAutoEventsEnabled)
1600         Объявляет — const double LerpTime = FSlateApplication::Get().GetCurrentTime();
1601         Объявляет — const FSubsonicEventCollectionDefinition& CollectionDefinition = EventCollection->GetDefinition();
1602         Перебор — for (const TPair<FGameplayTag, FSubsonicEvent>& Pair : CollectionDefinition.GetEvents())
1604           Если (Pair.Value.GetAutoAudition())
1606             Вызывает PreviewExecutor->GetExecutor().ExecuteEvent(Pair.Key.GetTagName())
1607             Вызывает EventExecuteLerpTimes.Add(Pair.Key.GetTagName(), LerpTime)
1612         Если (EventExecuteLerpTimes.Num() > 0 && EventTreeView.IsValid())
1614           Вызывает EventTreeView->RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateLambda( [this](double, float) -> EActiveTimerReturnType { const double Now = FSlateApplication::Get().GetCurrentTime(); bool bAnyActive = false; for (auto It = EventExecuteLerpTimes.CreateIterator(); It; ++It) { if (Now - It->Value < EventCollectionEditorPrivate::IconLerpDuration) { bAnyActive = true; } else { It.RemoveCurrent(); } } return bAnyActive ? EActiveTimerReturnType::Continue : EActiveTimerReturnType::Stop; } ))
```

<a id="sym-328850"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::RestartAudition::__anon6215dd7a3502

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1616 · function

```
EActiveTimerReturnType UE::Subsonic::Editor::FEventCollectionEditor::RestartAudition::__anon6215dd7a3502(double, float)
```

Лямбда AST · строки 1616–1631

```
1615 Захват лямбды — [this]
1617 Объявляет — const double Now = FSlateApplication::Get().GetCurrentTime();
1618 Объявляет — bool bAnyActive = false;
1619 Цикл — for (auto It = EventExecuteLerpTimes.CreateIterator(); It; ++It)
1621   Если (Now - It->Value < EventCollectionEditorPrivate::IconLerpDuration)
1623     Записывает в bAnyActive значение true
1625   Иначе
1627     Вызывает It.RemoveCurrent()
1630 Возвращает bAnyActive ? EActiveTimerReturnType::Continue : EActiveTimerReturnType::Stop
```

<a id="sym-328851"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::StartAudition

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1640 · function

```
void UE::Subsonic::Editor::FEventCollectionEditor::StartAudition()
```

AST · строки 1640–1646

```
1642 Если (!PreviewExecutor.IsValid())
1644   Вызывает RestartAudition()
```

<a id="sym-328852"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::StopAudition

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1648 · function

```
void UE::Subsonic::Editor::FEventCollectionEditor::StopAudition()
```

AST · строки 1648–1655

```
1650 Если (PreviewExecutor.IsValid())
1652   Вызывает PreviewExecutor->Unregister()
1653   Вызывает PreviewExecutor.Reset()
```

<a id="sym-328853"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::ToggleAudition

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.cpp, строка 1657 · function

```
void UE::Subsonic::Editor::FEventCollectionEditor::ToggleAudition()
```

AST · строки 1657–1668

```
1659 Если (PreviewExecutor.IsValid())
1661   Вызывает PreviewExecutor->Unregister()
1662   Вызывает PreviewExecutor.Reset()
1664 Иначе
1666   Вызывает RestartAudition()
```

<a id="sym-328854"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::FEventCollectionEditor

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 38 · prototype

```
UE::Subsonic::Editor::FEventCollectionEditor::FEventCollectionEditor()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-328855"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::~FEventCollectionEditor

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 39 · prototype

```
UE::Subsonic::Editor::FEventCollectionEditor::~FEventCollectionEditor()
```

[Разбор связанной реализации](symbols-0329.md#sym-328815)

<a id="sym-328856"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::RegisterTabSpawners

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 41 · prototype

```
void UE::Subsonic::Editor::FEventCollectionEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0329.md#sym-328809)

<a id="sym-328857"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::UnregisterTabSpawners

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 42 · prototype

```
void UE::Subsonic::Editor::FEventCollectionEditor::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0329.md#sym-328814)

<a id="sym-328858"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::Init

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 44 · prototype

```
void UE::Subsonic::Editor::FEventCollectionEditor::Init(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,USubsonicEventCollection & EventCollection)
```

[Разбор связанной реализации](symbols-0329.md#sym-328819)

<a id="sym-328859"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::GetEventCollection

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 46 · prototype

```
USubsonicEventCollection * UE::Subsonic::Editor::FEventCollectionEditor::GetEventCollection() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328829)

<a id="sym-328860"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::SelectEventInTree

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 49 · prototype

```
void UE::Subsonic::Editor::FEventCollectionEditor::SelectEventInTree(FName EventName)
```

[Разбор связанной реализации](symbols-0329.md#sym-328799)

Комментарий исходника

```
Selects the event row (not an action row) in the event tree for the given event name.
```

<a id="sym-328861"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::TryInvokeTab

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 51 · prototype

```
void UE::Subsonic::Editor::FEventCollectionEditor::TryInvokeTab(FName TabName) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328802)

<a id="sym-328862"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::GetToolkitFName

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 54 · prototype

```
FName UE::Subsonic::Editor::FEventCollectionEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328830)

Комментарий исходника

```
IToolkit Interface
```

<a id="sym-328863"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::GetBaseToolkitName

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 55 · prototype

```
FText UE::Subsonic::Editor::FEventCollectionEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328831)

<a id="sym-328864"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::GetWorldCentricTabPrefix

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 56 · prototype

```
FString UE::Subsonic::Editor::FEventCollectionEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328832)

<a id="sym-328865"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::GetWorldCentricTabColorScale

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 57 · prototype

```
FLinearColor UE::Subsonic::Editor::FEventCollectionEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328833)

<a id="sym-328866"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::GetDefaultTabIcon

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 58 · prototype

```
const FSlateBrush * UE::Subsonic::Editor::FEventCollectionEditor::GetDefaultTabIcon() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328834)

<a id="sym-328867"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::GetDefaultTabColor

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 59 · prototype

```
FLinearColor UE::Subsonic::Editor::FEventCollectionEditor::GetDefaultTabColor() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328835)

<a id="sym-328868"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::GetEditorName

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 62 · prototype

```
FName UE::Subsonic::Editor::FEventCollectionEditor::GetEditorName() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328846)

Комментарий исходника

```
IAssetEditorInstance Interface
```

<a id="sym-328869"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::PostUndo

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 65 · prototype

```
void UE::Subsonic::Editor::FEventCollectionEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0329.md#sym-328848)

Комментарий исходника

```
FEditorUndoClient Interface
```

<a id="sym-328870"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::PostRedo

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 66 · function

```
void UE::Subsonic::Editor::FEventCollectionEditor::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 66–66

```
66 Вызывает PostUndo(bSuccess)
```

<a id="sym-328871"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::NotifyPostChange

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 69 · prototype

```
void UE::Subsonic::Editor::FEventCollectionEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0329.md#sym-328847)

Комментарий исходника

```
FNotifyHook Interface
```

<a id="sym-328872"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::TransactEvent

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 72 · prototype

```
void UE::Subsonic::Editor::FEventCollectionEditor::TransactEvent(const Core::FEventHandle EventHandle,FText Description,TFunctionRef<void (FSubsonicEvent &)> TransactionFunc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-328873"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::TransactEventCollection

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 73 · prototype

```
void UE::Subsonic::Editor::FEventCollectionEditor::TransactEventCollection(FText Description,TFunctionRef<void (FSubsonicEventCollectionDefinition &)> TransactionFunc) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328828)

<a id="sym-328874"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::InitEventTreeView

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 75 · prototype

```
TSharedRef<SWidget> UE::Subsonic::Editor::FEventCollectionEditor::InitEventTreeView()
```

[Разбор связанной реализации](symbols-0329.md#sym-328820)

<a id="sym-328875"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::FHandleVariant::GetAction

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 82 · function

```
const Core::FActionHandle & UE::Subsonic::Editor::FEventCollectionEditor::FHandleVariant::GetAction() const
```

Границы Ctags · строки 82–86

```
84 Вызывает checkf(IsAction(), TEXT("Must check that handle is action first"))
85 Возвращает Handle.Get<Core::FActionHandle>()
```

<a id="sym-328876"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::FHandleVariant::GetEvent

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 88 · function

```
const Core::FEventHandle & UE::Subsonic::Editor::FEventCollectionEditor::FHandleVariant::GetEvent() const
```

Границы Ctags · строки 88–93

```
90 Возвращает Handle.IsType<Core::FActionHandle>() ? Handle.Get<Core::FActionHandle>().Event : Handle.Get<Core::FEventHandle>()
```

<a id="sym-328877"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::FHandleVariant::IsAction

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 95 · function

```
bool UE::Subsonic::Editor::FEventCollectionEditor::FHandleVariant::IsAction() const
```

AST · строки 95–98

```
97 Возвращает Handle.IsType<Core::FActionHandle>()
```

<a id="sym-328878"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::FHandleVariant::IsEvent

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 100 · function

```
bool UE::Subsonic::Editor::FEventCollectionEditor::FHandleVariant::IsEvent() const
```

AST · строки 100–103

```
102 Возвращает Handle.IsType<Core::FEventHandle>()
```

<a id="sym-328879"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::FHandleVariant::Set

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 106 · function

```
void UE::Subsonic::Editor::FEventCollectionEditor::FHandleVariant::Set(HandleType NewHandle)
```

AST · строки 106–109

```
108 Вызывает Handle.Set<HandleType>(MoveTemp(NewHandle))
```

<a id="sym-328880"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::InsertAction

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 114 · prototype

```
Core::FSubsonicEventActionDefinition * UE::Subsonic::Editor::FEventCollectionEditor::InsertAction(const FHandleVariant & InHandleVariant)
```

Комментарий исходника

```
Inserts action. If the handle variant points at an event, adds to end of event array.
If it points to an action, inserts before the given action.
```

<a id="sym-328881"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::MoveDroppedAction

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 117 · prototype

```
void UE::Subsonic::Editor::FEventCollectionEditor::MoveDroppedAction(const Core::FActionHandle & SourceAction,const FHandleVariant & HandleVariant,EItemDropZone DropZone)
```

Комментарий исходника

```
Moves an action to the position relative to TargetAction per the given DropZone.
```

<a id="sym-328882"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::BuildTransport

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 119 · prototype

```
void UE::Subsonic::Editor::FEventCollectionEditor::BuildTransport()
```

[Разбор связанной реализации](symbols-0329.md#sym-328840)

<a id="sym-328883"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::ExecutePreviewEvent

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 121 · prototype

```
void UE::Subsonic::Editor::FEventCollectionEditor::ExecutePreviewEvent(const Core::FEventHandle & EventHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-328884"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::InitBindings

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 123 · prototype

```
void UE::Subsonic::Editor::FEventCollectionEditor::InitBindings()
```

[Разбор связанной реализации](symbols-0329.md#sym-328816)

<a id="sym-328885"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::InitDraggableEventRow

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 128 · prototype

```
TSharedRef<SHandleVariantTableRow> UE::Subsonic::Editor::FEventCollectionEditor::InitDraggableEventRow(TSharedPtr<FHandleVariant> HandleVariant,const TSharedRef<STableViewBase> & TableView)
```

Комментарий исходника

```
Currently, only supports actions. Could support dragging and ordering events in specialized view sorted by user-defined index in the future.
```

<a id="sym-328886"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 130 · prototype

```
TSharedRef<ITableRow> UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GenerateRow(TSharedPtr<FHandleVariant> HandleVariant,const TSharedRef<STableViewBase> & TableView)
```

Реализация для этой записи пока не установлена.

<a id="sym-328887"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GetChildren

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 131 · prototype

```
void UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_GetChildren(TSharedPtr<FHandleVariant> InParent,TArray<TSharedPtr<FHandleVariant>> & OutChildren)
```

[Разбор связанной реализации](symbols-0329.md#sym-328797)

<a id="sym-328888"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_RowSelected

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 132 · prototype

```
void UE::Subsonic::Editor::FEventCollectionEditor::OnEventTree_RowSelected(TSharedPtr<FHandleVariant> HandleVariant,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0329.md#sym-328798)

<a id="sym-328889"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::ExpandAllEvents

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 134 · prototype

```
void UE::Subsonic::Editor::FEventCollectionEditor::ExpandAllEvents()
```

[Разбор связанной реализации](symbols-0329.md#sym-328800)

<a id="sym-328890"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::CollapseAllEvents

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 135 · prototype

```
void UE::Subsonic::Editor::FEventCollectionEditor::CollapseAllEvents()
```

[Разбор связанной реализации](symbols-0329.md#sym-328801)

<a id="sym-328891"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::RebuildEventTree

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 137 · prototype

```
void UE::Subsonic::Editor::FEventCollectionEditor::RebuildEventTree(bool bRebuildListView=false)
```

[Разбор связанной реализации](symbols-0329.md#sym-328803)

<a id="sym-328892"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::RestartAudition

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 139 · prototype

```
void UE::Subsonic::Editor::FEventCollectionEditor::RestartAudition(bool bAutoEventsEnabled=true)
```

[Разбор связанной реализации](symbols-0329.md#sym-328849)

<a id="sym-328893"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::StartAudition

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 140 · prototype

```
void UE::Subsonic::Editor::FEventCollectionEditor::StartAudition()
```

[Разбор связанной реализации](symbols-0329.md#sym-328851)

<a id="sym-328894"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::StopAudition

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 141 · prototype

```
void UE::Subsonic::Editor::FEventCollectionEditor::StopAudition()
```

[Разбор связанной реализации](symbols-0329.md#sym-328852)

<a id="sym-328895"></a>

## UE::Subsonic::Editor::FEventCollectionEditor::ToggleAudition

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditor.h, строка 142 · prototype

```
void UE::Subsonic::Editor::FEventCollectionEditor::ToggleAudition()
```

[Разбор связанной реализации](symbols-0329.md#sym-328853)

<a id="sym-328896"></a>

## UE::Subsonic::Editor::FEventCollectionEditorCommands::RegisterCommands

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditorCommands.cpp, строка 11 · function

```
void UE::Subsonic::Editor::FEventCollectionEditorCommands::RegisterCommands()
```

AST · строки 11–16

```
13 Вызывает UI_COMMAND(StartAudition, "Start Audition", "Creates and initalizes Subsonic audition executor", EUserInterfaceActionType::Button, FInputChord())
14 Вызывает UI_COMMAND(StopAudition, "Stop Audition", "Destroys the audition executor, clearing associate subscriber state", EUserInterfaceActionType::Button, FInputChord())
15 Вызывает UI_COMMAND(ToggleAudition, "Toggle Audition", "Starts or stops the currently auditioning executor", EUserInterfaceActionType::Button, FInputChord(EKeys::SpaceBar))
```

<a id="sym-328897"></a>

## UE::Subsonic::Editor::FEventCollectionEditorCommands::FEventCollectionEditorCommands

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditorCommands.h, строка 12 · function

```
UE::Subsonic::Editor::FEventCollectionEditorCommands::FEventCollectionEditorCommands()
```

AST · строки 12–15

```
13 Инициализирует — : TCommands<FEventCollectionEditorCommands>("SubsonicEditor", NSLOCTEXT("SubsonicEditor", "SubsonicEditorCommands_EditorName", "Subsonic Event Collection Editor"), NAME_None, "SubsonicStyle")
14 Пустое тело функции.
```

<a id="sym-328898"></a>

## UE::Subsonic::Editor::FEventCollectionEditorCommands::RegisterCommands

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionEditorCommands.h, строка 27 · prototype

```
void UE::Subsonic::Editor::FEventCollectionEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0329.md#sym-328896)

Комментарий исходника

```
Initialize commands
```

<a id="sym-328899"></a>

## UE::Subsonic::Editor::USubsonicEventCollectionFactory::USubsonicEventCollectionFactory

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionFactory.cpp, строка 11 · function

```
UE::Subsonic::Editor::USubsonicEventCollectionFactory::USubsonicEventCollectionFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–19

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в bCreateNew значение true
15 Записывает в bEditorImport значение false
16 Записывает в bEditAfterNew значение true
18 Записывает в SupportedClass значение USubsonicEventCollection::StaticClass()
```

<a id="sym-328900"></a>

## UE::Subsonic::Editor::USubsonicEventCollectionFactory::FactoryCreateNew

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionFactory.cpp, строка 21 · function

```
UObject * UE::Subsonic::Editor::USubsonicEventCollectionFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InFeedbackContext)
```

AST · строки 21–24

```
23 Возвращает NewObject<USubsonicEventCollection>(InParent, InClass, InName, InFlags)
```

<a id="sym-328901"></a>

## UE::Subsonic::Editor::USubsonicEventCollectionFactory::FactoryCreateNew

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionFactory.h, строка 21 · prototype

```
UObject * UE::Subsonic::Editor::USubsonicEventCollectionFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InFeedbackContext)
```

[Разбор связанной реализации](symbols-0329.md#sym-328900)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-328902"></a>

## UE::Subsonic::Editor::CollectionViewsPrivate::AddActionProperties

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionViews.cpp, строка 19 · function

```
void UE::Subsonic::Editor::CollectionViewsPrivate::AddActionProperties(IDetailLayoutBuilder & LayoutBuilder,IDetailCategoryBuilder & CategoryBuilder,TSharedRef<IPropertyHandleArray> ActionArrayHandle,uint32 ActionIndex)
```

AST · строки 19–37

```
21 Объявляет — using namespace UE::Subsonic::Core;
23 Объявляет — TSharedRef<IPropertyHandle> ActionEntryHandle = ActionArrayHandle->GetElement(ActionIndex);
24 Объявляет — uint32 NumProperties = INDEX_NONE;
25 Если (ActionEntryHandle->GetNumChildren(NumProperties) == FPropertyAccess::Success)
27   Цикл — for (uint32 Index = 0; Index < NumProperties; ++Index)
29     Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = ActionEntryHandle->GetChildHandle(Index);
30     Если (ChildHandle.IsValid())
32       Объявляет — const FName Category = ChildHandle->GetDefaultCategoryName();
33       Операция — Category.IsNone() ? CategoryBuilder.AddProperty(ChildHandle) : LayoutBuilder.EditCategory(Category).AddProperty(ChildHandle)
```

<a id="sym-328903"></a>

## UE::Subsonic::Editor::CollectionViewsPrivate::GetEventHandleMatchingName

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionViews.cpp, строка 39 · function

```
TSharedPtr<IPropertyHandle> UE::Subsonic::Editor::CollectionViewsPrivate::GetEventHandleMatchingName(TSharedRef<IPropertyHandleMap> EventMapHandle,uint32 Index,FName Name)
```

AST · строки 39–57

```
41 Объявляет — using namespace UE::Subsonic::Core;
43 Объявляет — TSharedRef<IPropertyHandle> EventEntryHandle = EventMapHandle->GetElement(Index);
44 Если (TSharedPtr<IPropertyHandle> EventKeyHandle = EventEntryHandle->GetKeyHandle(); EventKeyHandle.IsValid())
46   Объявляет — FName EventName;
47   Объявляет — TSharedPtr<IPropertyHandle> TagNameHandle = EventKeyHandle->GetChildHandle("TagName");
48   Если (TagNameHandle.IsValid() && TagNameHandle->GetValue(EventName) == FPropertyAccess::Success && EventName == Name)
52     Возвращает EventEntryHandle
56 Возвращает { }
```

<a id="sym-328904"></a>

## UE::Subsonic::Editor::FCollectionParametersDetailCustomization::CustomizeDetails

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionViews.cpp, строка 60 · function

```
void UE::Subsonic::Editor::FCollectionParametersDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & LayoutBuilder)
```

AST · строки 60–78

```
62 Объявляет — using namespace UE::Subsonic::Core;
64 Если (USubsonicEventCollectionViewBase* View = GetViewFromBuilder(LayoutBuilder))
66   Объявляет — const FName ParametersPropertyName = FSubsonicEventCollectionDefinition::GetParametersPropertyName();
67   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = CacheCollectionPropertyHandle(LayoutBuilder, *View, ParametersPropertyName);
68   Если (ChildHandle.IsValid())
70     Объявляет — const FText CategoryDisplayName = HeaderName.IsEmptyOrWhitespace() ? FText::FromName(ParametersPropertyName) : HeaderName;
71     Объявляет — IDetailCategoryBuilder& CategoryBuilder = LayoutBuilder.EditCategory(ParametersPropertyName, CategoryDisplayName);
72     Вызывает CategoryBuilder.InitiallyCollapsed(false)
74     Объявляет — const FName Category = ChildHandle->GetDefaultCategoryName();
75     Операция — Category.IsNone() ? CategoryBuilder.AddProperty(ChildHandle) : LayoutBuilder.EditCategory(Category).AddProperty(ChildHandle)
```

<a id="sym-328905"></a>

## UE::Subsonic::Editor::FCollectionPropertyCustomizationBase::CacheCollectionPropertyHandle

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionViews.cpp, строка 80 · function

```
TSharedPtr<IPropertyHandle> UE::Subsonic::Editor::FCollectionPropertyCustomizationBase::CacheCollectionPropertyHandle(IDetailLayoutBuilder & LayoutBuilder,USubsonicEventCollectionViewBase & View,FName ChildPropertyName)
```

AST · строки 80–98

```
85 Если (USubsonicEventCollection* ViewCollection = View.GetCollection())
87   Объявляет — TSharedPtr<IPropertyHandle> DefinitionHandle = LayoutBuilder.AddObjectPropertyData( TArray<UObject*> { ViewCollection }, USubsonicEventCollection::GetDefinitionPropertyName());
91   Если (DefinitionHandle.IsValid())
93     Возвращает DefinitionHandle->GetChildHandle(ChildPropertyName)
97 Возвращает { }
```

<a id="sym-328906"></a>

## UE::Subsonic::Editor::FCollectionPropertyCustomizationBase::GetViewFromBuilder

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionViews.cpp, строка 100 · function

```
USubsonicEventCollectionViewBase * UE::Subsonic::Editor::FCollectionPropertyCustomizationBase::GetViewFromBuilder(IDetailLayoutBuilder & LayoutBuilder)
```

AST · строки 100–111

```
103 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
104 Вызывает LayoutBuilder.GetObjectsBeingCustomized(Objects)
105 Если (Objects.Num() == 1 && Objects.Last().IsValid())
107   Возвращает CastChecked<USubsonicEventCollectionViewBase>(Objects.Last())
110 Возвращает nullptr
```

<a id="sym-328907"></a>

## UE::Subsonic::Editor::FCollectionParametersDetailCustomization::FCollectionParametersDetailCustomization

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionViews.cpp, строка 113 · function

```
UE::Subsonic::Editor::FCollectionParametersDetailCustomization::FCollectionParametersDetailCustomization()
```

AST · строки 113–116

```
115 Записывает в HeaderName значение LOCTEXT("ParametersDetails_DisplayName", "Parameters")
```

<a id="sym-328908"></a>

## UE::Subsonic::Editor::FEventTreeSelectionDetailCustomization::FEventTreeSelectionDetailCustomization

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionViews.cpp, строка 118 · function

```
UE::Subsonic::Editor::FEventTreeSelectionDetailCustomization::FEventTreeSelectionDetailCustomization()
```

AST · строки 118–121

```
120 Записывает в HeaderName значение LOCTEXT("EventTreeDetails_DisplayName", "Details")
```

<a id="sym-328909"></a>

## UE::Subsonic::Editor::FEventTreeSelectionDetailCustomization::CustomizeDetails

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionViews.cpp, строка 123 · function

```
void UE::Subsonic::Editor::FEventTreeSelectionDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & LayoutBuilder)
```

AST · строки 123–192

```
125 Объявляет — using namespace UE::Subsonic::Core;
127 Объявляет — USubsonicEventTreeDetailsView* View = Cast<USubsonicEventTreeDetailsView>(GetViewFromBuilder(LayoutBuilder));
128 Если (!View)
130   Завершает вызов без значения
133 Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = CacheCollectionPropertyHandle(LayoutBuilder, *View, FSubsonicEventCollectionDefinition::GetEventsPropertyName());
134 Если (!ChildProperty.IsValid())
136   Завершает вызов без значения
139 Объявляет — TSharedPtr<IPropertyHandleMap> EventMapHandle = ChildProperty->AsMap();
140 Если (!EventMapHandle.IsValid())
142   Завершает вызов без значения
145 Объявляет — uint32 NumEvents = 0;
146 Если (EventMapHandle->GetNumElements(NumEvents) == FPropertyAccess::Success && NumEvents > 0)
148   Объявляет — const FText CategoryDisplayName = HeaderName.IsEmptyOrWhitespace() ? FText::FromName(FSubsonicEventCollectionDefinition::GetEventsPropertyName()) : HeaderName;
149   Объявляет — IDetailCategoryBuilder& CategoryBuilder = LayoutBuilder.EditCategory(ChildProperty->GetDefaultCategoryName(), CategoryDisplayName);
150   Вызывает CategoryBuilder.InitiallyCollapsed(false)
152   Цикл — for (uint32 EventIndex = 0; EventIndex < NumEvents; ++EventIndex)
154     Объявляет — const FName ActionCollectionPropertyName = FSubsonicEvent::GetActionCollectionPropertyName();
155     Если (TSharedPtr<IPropertyHandle> EventHandle = CollectionViewsPrivate::GetEventHandleMatchingName(EventMapHandle.ToSharedRef(), EventIndex, View->Event))
158       Если (View->ActionIndex < 0)
160         Объявляет — uint32 NumChildren = 0;
161         Вызывает EventHandle->GetNumChildren(NumChildren)
162         Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
164           Если (TSharedPtr<IPropertyHandle> ChildHandle = EventHandle->GetChildHandle(ChildIndex))
166             Если (FProperty* Property = ChildHandle->GetProperty(); Property && Property->GetFName() != ActionCollectionPropertyName)
168               Объявляет — const FName Category = ChildHandle->GetDefaultCategoryName();
169               Операция — Category.IsNone() ? CategoryBuilder.AddProperty(ChildHandle) : LayoutBuilder.EditCategory(Category).AddProperty(ChildHandle)
175       Иначе
177         Если (TSharedPtr<IPropertyHandle> ActionCollectionHandle = EventHandle->GetChildHandle(ActionCollectionPropertyName, false /* bRecurse */))
179           Если (TSharedPtr<IPropertyHandleArray> ArrayHandle = ActionCollectionHandle->AsArray())
181             Объявляет — uint32 NumActions = 0;
182             Если (ArrayHandle->GetNumElements(NumActions) == FPropertyAccess::Success && static_cast<int32>(NumActions) > View->ActionIndex)
184               Вызывает CollectionViewsPrivate::AddActionProperties(LayoutBuilder, CategoryBuilder, ArrayHandle.ToSharedRef(), View->ActionIndex)
```

<a id="sym-328910"></a>

## UE::Subsonic::Editor::USubsonicEventCollectionViewBase::SetCollection

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionViews.h, строка 22 · function

```
void UE::Subsonic::Editor::USubsonicEventCollectionViewBase::SetCollection(USubsonicEventCollection * InCollection)
```

Выполняет присваивание Collection из InCollection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–22

```
22 Записывает в Collection значение InCollection
```

<a id="sym-328911"></a>

## UE::Subsonic::Editor::USubsonicEventCollectionViewBase::GetConstCollection

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionViews.h, строка 23 · function

```
const USubsonicEventCollection * UE::Subsonic::Editor::USubsonicEventCollectionViewBase::GetConstCollection() const
```

Возвращает результат Collection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает Collection.Get()
```

<a id="sym-328912"></a>

## UE::Subsonic::Editor::USubsonicEventCollectionViewBase::GetCollection

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionViews.h, строка 24 · function

```
USubsonicEventCollection * UE::Subsonic::Editor::USubsonicEventCollectionViewBase::GetCollection()
```

Возвращает результат Collection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает Collection.Get()
```

<a id="sym-328913"></a>

## UE::Subsonic::Editor::FCollectionPropertyCustomizationBase::CacheCollectionPropertyHandle

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionViews.h, строка 52 · prototype

```
TSharedPtr<IPropertyHandle> UE::Subsonic::Editor::FCollectionPropertyCustomizationBase::CacheCollectionPropertyHandle(IDetailLayoutBuilder & LayoutBuilder,USubsonicEventCollectionViewBase & View,FName ChildPropertyName)
```

[Разбор связанной реализации](symbols-0329.md#sym-328905)

<a id="sym-328914"></a>

## UE::Subsonic::Editor::FCollectionPropertyCustomizationBase::GetViewFromBuilder

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionViews.h, строка 57 · prototype

```
USubsonicEventCollectionViewBase * UE::Subsonic::Editor::FCollectionPropertyCustomizationBase::GetViewFromBuilder(IDetailLayoutBuilder & LayoutBuilder)
```

[Разбор связанной реализации](symbols-0329.md#sym-328906)

<a id="sym-328915"></a>

## UE::Subsonic::Editor::FCollectionParametersDetailCustomization::FCollectionParametersDetailCustomization

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionViews.h, строка 63 · prototype

```
UE::Subsonic::Editor::FCollectionParametersDetailCustomization::FCollectionParametersDetailCustomization()
```

[Разбор связанной реализации](symbols-0329.md#sym-328907)

<a id="sym-328916"></a>

## UE::Subsonic::Editor::FCollectionParametersDetailCustomization::CustomizeDetails

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionViews.h, строка 66 · prototype

```
void UE::Subsonic::Editor::FCollectionParametersDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0329.md#sym-328904)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-328917"></a>

## UE::Subsonic::Editor::FEventTreeSelectionDetailCustomization::FEventTreeSelectionDetailCustomization

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionViews.h, строка 73 · prototype

```
UE::Subsonic::Editor::FEventTreeSelectionDetailCustomization::FEventTreeSelectionDetailCustomization()
```

[Разбор связанной реализации](symbols-0329.md#sym-328908)

<a id="sym-328918"></a>

## UE::Subsonic::Editor::FEventTreeSelectionDetailCustomization::CustomizeDetails

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicEventCollectionViews.h, строка 75 · prototype

```
void UE::Subsonic::Editor::FEventTreeSelectionDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & LayoutBuilder)
```

[Разбор связанной реализации](symbols-0329.md#sym-328909)

<a id="sym-328919"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::FSubsonicPropertyBindingExtension

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.cpp, строка 22 · function

```
UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::FSubsonicPropertyBindingExtension(FNavigateToPropertyOwnerFunc InNavigateToPropertyOwner)
```

AST · строки 22–25

```
23 Инициализирует — : NavigateToPropertyOwner(MoveTemp(InNavigateToPropertyOwner))
24 Пустое тело функции.
```

<a id="sym-328920"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::IsPropertyExtendable

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.cpp, строка 27 · function

```
bool UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::IsPropertyExtendable(const UClass * InObjectClass,const IPropertyHandle & InPropertyHandle) const
```

AST · строки 27–37

```
29 Объявляет — const FProperty* Property = InPropertyHandle.GetProperty();
30 Если (!Property || Property->HasMetaData("NoBinding"))
32   Возвращает false
36 Возвращает true
```

<a id="sym-328921"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::InitWidgetRow

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.cpp, строка 39 · function

```
FPropertyBindingWidgetArgs UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::InitWidgetRow(USubsonicEventCollection & Collection,USubsonicEventTreeDetailsView & View,const FProperty * TargetProperty,FDetailWidgetRow & WidgetRow)
```

AST · строки 39–136

```
45 Объявляет — using namespace UE::Subsonic::Core;
47 Вызывает check(TargetProperty)
50 Объявляет — TWeakObjectPtr<USubsonicEventCollection> WeakCollection(&Collection);
51 Объявляет — TWeakObjectPtr<USubsonicEventTreeDetailsView> WeakView(&View);
54 Объявляет — auto GetCurrentBindingParam = [WeakCollection, WeakView, TargetProperty]() { const USubsonicEventCollection* Collection = WeakCollection.Get(); const USubsonicEventTreeDetailsView* DetailsView = WeakView.Get(); if (Collection && DetailsView) { if (const FSubsonicEvent* Event = Collection->GetDefinition().FindEvent(DetailsView->Event)) { const int32 Index = DetailsView->ActionIndex; const TArray<FSubsonicEventActionDefinition>& ActionCollection = Event->GetActionCollection(); if (ActionCollection.IsValidIndex(Index)) { if (const FSubsonicEventActionBase* ActionBase = ActionCollection[Index].GetAction().GetPtr()) { const FName PropertyName = TargetProperty->GetFName(); return ActionBase->GetBoundParameterForProperty(PropertyName); } } } } return FName(); };
77 Объявляет — TSharedRef<SWidget> ValueWidget = WidgetRow.ValueContent().Widget;
78 Операция — WidgetRow.ValueContent() [ SNew(SBox) .IsEnabled_Lambda([GetCurrentBindingParam]() { return GetCurrentBindingParam().IsNone(); }) .ToolTip_Lambda([GetCurrentBindingParam, ValueWidget]() { const FName CurrentParam = GetCurrentBindingParam(); return CurrentParam.IsNone() ? ValueWidget->GetToolTip() : SNew(SToolTip).Text(FText::Format( LOCTEXT("NotEditableWhenBound_Tooltip", "Parameter is currently bound to {0} (Remove binding to directly edit)"), FText::FromName(CurrentParam))); }) [ ValueWidget ] ]
99 Объявляет — FPropertyBindingWidgetArgs Args;
101 Записывает в Args.Property значение const_cast<FProperty*>(TargetProperty)
102 Записывает в Args.bAllowNewBindings значение false
103 Записывает в Args.bAllowFunctionBindings значение false
104 Записывает в Args.bAllowUObjectFunctions значение false
105 Записывает в Args.bAllowStructMemberBindings значение false
106 Записывает в Args.BindButtonStyle значение &FAppStyle::Get().GetWidgetStyle<FButtonStyle>("HoverHintOnly")
108 Записывает в Args.OnGenerateMenu значение FOnGetContent::CreateLambda( [this, TargetProperty, GetCurrentBindingParam, WeakCollection, WeakView]() { return GenerateBindingMenu(TargetProperty, GetCurrentBindingParam, WeakCollection, WeakView); })
114 Записывает в Args.OnRemoveBinding значение FOnRemoveBinding::CreateLambda( [WeakCollection, WeakView, TargetProperty](FName /*InPropertyName*/) { RemoveBinding(WeakCollection, WeakView, TargetProperty); })
120 Записывает в Args.OnCanRemoveBinding значение FOnCanRemoveBinding::CreateLambda([GetCurrentBindingParam](FName) { return !GetCurrentBindingParam().IsNone(); })
125 Записывает в Args.OnHasAnyBindings значение FOnHasAnyBindings::CreateLambda([GetCurrentBindingParam]() { return !GetCurrentBindingParam().IsNone(); })
130 Записывает в Args.CurrentBindingText значение TAttribute<FText>::Create([GetCurrentBindingParam, WeakCollection, WeakView]() { return GetBindingText(GetCurrentBindingParam, WeakCollection, WeakView); })
135 Возвращает Args
```

<a id="sym-328922"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::InitWidgetRow::__anon4dc4c6420102

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.cpp, строка 55 · function

```
UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::InitWidgetRow::__anon4dc4c6420102()
```

Лямбда AST · строки 55–75

```
54 Захват лямбды — [WeakCollection, WeakView, TargetProperty]
56 Объявляет — const USubsonicEventCollection* Collection = WeakCollection.Get();
57 Объявляет — const USubsonicEventTreeDetailsView* DetailsView = WeakView.Get();
58 Если (Collection && DetailsView)
60   Если (const FSubsonicEvent* Event = Collection->GetDefinition().FindEvent(DetailsView->Event))
62     Объявляет — const int32 Index = DetailsView->ActionIndex;
63     Объявляет — const TArray<FSubsonicEventActionDefinition>& ActionCollection = Event->GetActionCollection();
64     Если (ActionCollection.IsValidIndex(Index))
66       Если (const FSubsonicEventActionBase* ActionBase = ActionCollection[Index].GetAction().GetPtr())
68         Объявляет — const FName PropertyName = TargetProperty->GetFName();
69         Возвращает ActionBase->GetBoundParameterForProperty(PropertyName)
74 Возвращает FName()
```

<a id="sym-328923"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::InitWidgetRow::__anon4dc4c6420202

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.cpp, строка 82 · function

```
UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::InitWidgetRow::__anon4dc4c6420202()
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [GetCurrentBindingParam]
83 Возвращает GetCurrentBindingParam().IsNone()
```

<a id="sym-328924"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::InitWidgetRow::__anon4dc4c6420302

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.cpp, строка 86 · function

```
UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::InitWidgetRow::__anon4dc4c6420302()
```

Лямбда AST · строки 86–93

```
85 Захват лямбды — [GetCurrentBindingParam, ValueWidget]
87 Объявляет — const FName CurrentParam = GetCurrentBindingParam();
88 Возвращает CurrentParam.IsNone() ? ValueWidget->GetToolTip() : SNew(SToolTip).Text(FText::Format( LOCTEXT("NotEditableWhenBound_Tooltip", "Parameter is currently bound to {0} (Remove binding to directly edit)"), FText::FromName(CurrentParam)))
```

<a id="sym-328925"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::InitWidgetRow::__anon4dc4c6420402

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.cpp, строка 110 · function

```
UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::InitWidgetRow::__anon4dc4c6420402()
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — [this, TargetProperty, GetCurrentBindingParam, WeakCollection, WeakView]
111 Возвращает GenerateBindingMenu(TargetProperty, GetCurrentBindingParam, WeakCollection, WeakView)
```

<a id="sym-328926"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::InitWidgetRow::__anon4dc4c6420502

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.cpp, строка 116 · function

```
UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::InitWidgetRow::__anon4dc4c6420502(FName )
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [WeakCollection, WeakView, TargetProperty]
117 Вызывает RemoveBinding(WeakCollection, WeakView, TargetProperty)
```

<a id="sym-328927"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::InitWidgetRow::__anon4dc4c6420602

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.cpp, строка 121 · function

```
UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::InitWidgetRow::__anon4dc4c6420602(FName)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [GetCurrentBindingParam]
122 Возвращает !GetCurrentBindingParam().IsNone()
```

<a id="sym-328928"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::InitWidgetRow::__anon4dc4c6420702

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.cpp, строка 126 · function

```
UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::InitWidgetRow::__anon4dc4c6420702()
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — [GetCurrentBindingParam]
127 Возвращает !GetCurrentBindingParam().IsNone()
```

<a id="sym-328929"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::InitWidgetRow::__anon4dc4c6420802

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.cpp, строка 131 · function

```
UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::InitWidgetRow::__anon4dc4c6420802()
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — [GetCurrentBindingParam, WeakCollection, WeakView]
132 Возвращает GetBindingText(GetCurrentBindingParam, WeakCollection, WeakView)
```

<a id="sym-328930"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::GenerateBindingMenu

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.cpp, строка 138 · function

```
TSharedRef<SWidget> UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::GenerateBindingMenu(const FProperty * TargetProperty,TFunction<FName ()> GetCurrentBindingParam,TWeakObjectPtr<USubsonicEventCollection> WeakCollection,TWeakObjectPtr<USubsonicEventTreeDetailsView> WeakView)
```

AST · строки 138–295

```
144 Объявляет — using namespace UE::Subsonic::Core;
146 Объявляет — constexpr bool bInShouldCloseWindowAfterMenuSelection = true;
147 Объявляет — TSharedPtr<const FUICommandList> NullCommandList;
148 Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, NullCommandList);
150 Объявляет — const USubsonicEventCollection* Collection = WeakCollection.Get();
151 Объявляет — const USubsonicEventTreeDetailsView* DetailsView = WeakView.Get();
152 Если (!Collection || !DetailsView)
154   Возвращает MenuBuilder.MakeWidget()
159 Объявляет — constexpr FSlateBrush* NullIconBrush = nullptr;
160 Объявляет — TArray<FSubsonicBindingContextStruct> BindingContextStructs;
161 Объявляет — const FSubsonicEventCollectionDefinition& CollectionDef = Collection->GetDefinition();
163 Если (const UPropertyBag* CollectionBag = CollectionDef.GetParameters().GetPropertyBagStruct())
165   Объявляет — const FText Desc = LOCTEXT("BindingContext_CollectionDescription", "Collection");
166   Вызывает BindingContextStructs.Add(FSubsonicBindingContextStruct(CollectionBag, NullIconBrush, Desc))
169 Если (const FSubsonicEvent* Event = CollectionDef.FindEvent(DetailsView->Event))
171   Если (const UPropertyBag* EventBag = Event->GetParameters().GetPropertyBagStruct())
173     Объявляет — const FText Desc = LOCTEXT("BindingContext_EventDescription", "Event");
174     Объявляет — FSubsonicBindingContextStruct Context(EventBag, NullIconBrush, Desc);
175     Записывает в Context.bIsEventBinding значение true
176     Вызывает BindingContextStructs.Add(MoveTemp(Context))
180 Операция — struct FStructBindingEntry { int32 Index = INDEX_NONE; FProperty* BagProp = nullptr; }
186 Объявляет — TArray<FName> OrderedNames;
187 Объявляет — TMap<FName, FStructBindingEntry> EntryMap;
189 Цикл — for (int32 Index = 0; Index < BindingContextStructs.Num(); ++Index)
191   Объявляет — const FBindingContextStruct& BindingContext = BindingContextStructs[Index];
192   Цикл — for (TFieldIterator<FProperty> PropIt(BindingContext.Struct); PropIt; ++PropIt)
194     Объявляет — FProperty* BagProp = *PropIt;
195     Если (!BagProp || !BindingUtils::ArePropertiesBindingCompatible(BagProp, TargetProperty))
197       Переходит к следующей итерации — continue;
199     Объявляет — const FName BagPropName = BagProp->GetFName();
200     Если (!EntryMap.Contains(BagPropName))
202       Вызывает OrderedNames.Add(BagPropName)
206     Вызывает EntryMap.Emplace(BagPropName, FStructBindingEntry { Index, BagProp })
210 Вызывает Algo::Sort(OrderedNames, [](const FName& A, const FName& B) { return A.LexicalLess(B); })
212 Перебор — for (const FName& BagPropName : OrderedNames)
214   Объявляет — const FStructBindingEntry& Entry = EntryMap[BagPropName];
215   Объявляет — const int32 Index = Entry.Index;
216   Объявляет — const FSubsonicBindingContextStruct& BindingContext = BindingContextStructs[Index];
217   Объявляет — FProperty* BagProp = Entry.BagProp;
218   Объявляет — const FText Tooltip = FText::Format(LOCTEXT("BindingSourceLevel_Tooltip", "Defined in: {0}"), BindingContext.DisplayText);
224   Объявляет — TSharedRef<FCheckBoxStyle> EntryStyle = GetCheckboxEntryStyle(*BagProp);
225   Объявляет — TSharedRef<SToolTip> EntryTooltip = SNew(SToolTip) .IsInteractive(true) .BorderImage(FCoreStyle::Get().GetBrush("ToolTip.BrightBackground")) .TextMargin(FMargin(11.0f)) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) [ SNew(SHyperlink) .Text(Tooltip) .Style(FAppStyle::Get(), "DarkHyperlink") .OnNavigate_Lambda([NavigateToPropertyOwner = NavigateToPropertyOwner, bIsEvent = BindingContext.bIsEventBinding, WeakView]() { if (const USubsonicEventTreeDetailsView* View = WeakView.Get()) { const FName BagEventName = bIsEvent ? View->Event : FName(); NavigateToPropertyOwner(BagEventName); } }) ];
244   Вызывает MenuBuilder.AddWidget( SNew(SBox) .Padding(FMargin(30.0f, 2.0f, 4.0f, 4.0f)) [ SNew(SCheckBox) .Style(&EntryStyle.Get()) .Padding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) .ToolTip(EntryTooltip) .IsChecked_Lambda([GetCurrentBindingParam, BagPropName, EntryStyle]() { return GetCurrentBindingParam() == BagPropName ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([WeakCollection, WeakView, TargetProperty, Index, BagProp, GetCurrentBindingParam, BagPropName](ECheckBoxState) { // Always close the menu on click (radio button semantics). // Only re-bind if selecting a different parameter to avoid a spurious undo entry. if (GetCurrentBindingParam() != BagPropName) { AddParamBinding(WeakCollection.Get(), WeakView.Get(), TargetProperty->GetFName(), Index, BagProp); } FSlateApplication::Get().DismissAllMenus(); }) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Menu.Label") .Text(FText::FromName(BagPropName)) ] ], FText::GetEmpty() )
278 Объявляет — const FName BoundParam = GetCurrentBindingParam();
279 Если (!BoundParam.IsNone())
281   Вызывает MenuBuilder.AddMenuSeparator()
282   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveBinding", "Remove Binding"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.X"), FUIAction(FExecuteAction::CreateLambda( [WeakCollection, WeakView, TargetProperty]() { RemoveBinding(WeakCollection, WeakView, TargetProperty); }) ) )
294 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-328931"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::GenerateBindingMenu::__anon4dc4c6420902

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.cpp, строка 210 · function

```
UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::GenerateBindingMenu::__anon4dc4c6420902(const FName& A, const FName& B)
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — []
210 Возвращает A.LexicalLess(B)
```

<a id="sym-328932"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::GenerateBindingMenu::__anon4dc4c6420a02

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.cpp, строка 235 · function

```
UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::GenerateBindingMenu::__anon4dc4c6420a02()
```

Лямбда AST · строки 235–241

```
234 Захват лямбды — [NavigateToPropertyOwner = NavigateToPropertyOwner, bIsEvent = BindingContext.bIsEventBinding, WeakView]
236 Если (const USubsonicEventTreeDetailsView* View = WeakView.Get())
238   Объявляет — const FName BagEventName = bIsEvent ? View->Event : FName();
239   Вызывает NavigateToPropertyOwner(BagEventName)
```

<a id="sym-328933"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::GenerateBindingMenu::__anon4dc4c6420b02

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.cpp, строка 253 · function

```
UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::GenerateBindingMenu::__anon4dc4c6420b02()
```

Лямбда AST · строки 253–257

```
252 Захват лямбды — [GetCurrentBindingParam, BagPropName, EntryStyle]
254 Возвращает GetCurrentBindingParam() == BagPropName ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-328934"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::GenerateBindingMenu::__anon4dc4c6420c02

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.cpp, строка 259 · function

```
UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::GenerateBindingMenu::__anon4dc4c6420c02(ECheckBoxState)
```

Лямбда AST · строки 259–267

```
258 Захват лямбды — [WeakCollection, WeakView, TargetProperty, Index, BagProp, GetCurrentBindingParam, BagPropName]
262 Если (GetCurrentBindingParam() != BagPropName)
264   Вызывает AddParamBinding(WeakCollection.Get(), WeakView.Get(), TargetProperty->GetFName(), Index, BagProp)
266 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-328935"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::GenerateBindingMenu::__anon4dc4c6420d02

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.cpp, строка 288 · function

```
UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::GenerateBindingMenu::__anon4dc4c6420d02()
```

Лямбда AST · строки 288–290

```
287 Захват лямбды — [WeakCollection, WeakView, TargetProperty]
289 Вызывает RemoveBinding(WeakCollection, WeakView, TargetProperty)
```

<a id="sym-328936"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::GetBindingText

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.cpp, строка 297 · function

```
FText UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::GetBindingText(TFunction<FName ()> GetCurrentBindingParam,TWeakObjectPtr<USubsonicEventCollection> WeakCollection,TWeakObjectPtr<USubsonicEventTreeDetailsView> WeakView)
```

AST · строки 297–338

```
302 Объявляет — using namespace UE::Subsonic::Core;
304 Объявляет — const FName BoundParam = GetCurrentBindingParam();
305 Если (BoundParam.IsNone())
307   Возвращает FText()
312 Объявляет — const USubsonicEventCollection* Collection = WeakCollection.Get();
313 Объявляет — const USubsonicEventTreeDetailsView* DetailsView = WeakView.Get();
314 Если (Collection && DetailsView)
316   Объявляет — const FSubsonicEventCollectionDefinition& Def = Collection->GetDefinition();
317   Если (const FSubsonicEvent* Event = Def.FindEvent(DetailsView->Event))
319     Если (const UPropertyBag* EventBag = Event->GetParameters().GetPropertyBagStruct())
321       Если (EventBag->FindPropertyByName(BoundParam))
323         Возвращает FText::Format(LOCTEXT("BoundParameter_DescFormat", "{0} > {1}"), LOCTEXT("BindingContext_EventDescription", "Event"), FText::FromName(BoundParam))
328   Если (const UPropertyBag* CollBag = Def.GetParameters().GetPropertyBagStruct())
330     Если (CollBag->FindPropertyByName(BoundParam))
332       Возвращает FText::Format(LOCTEXT("BoundParameter_DescFormat", "{0} > {1}"), LOCTEXT("BindingContext_CollectionDescription", "Collection"), FText::FromName(BoundParam))
337 Возвращает FText::FromName(BoundParam)
```

<a id="sym-328937"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::RemoveBinding

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.cpp, строка 340 · function

```
void UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::RemoveBinding(TWeakObjectPtr<USubsonicEventCollection> WeakCollection,TWeakObjectPtr<USubsonicEventTreeDetailsView> WeakView,const FProperty * TargetProperty)
```

AST · строки 340–366

```
345 Объявляет — using namespace UE::Subsonic::Core;
347 Объявляет — USubsonicEventCollection* Collection = WeakCollection.Get();
348 Объявляет — USubsonicEventTreeDetailsView* DetailsView = WeakView.Get();
349 Если (Collection && DetailsView)
351   Объявляет — const int32 Index = DetailsView->ActionIndex;
352   Объявляет — const FEventHandle EventHandle { .Collection = Collection->GetHandle(), .EventName = DetailsView->Event };
353   Объявляет — FSubsonicEvent* Event = Collection->GetMutableDefinition().FindMutableEvent(EventHandle);
354   Если (Event && Event->GetActionCollection().IsValidIndex(Index))
356     Если (FSubsonicEventActionBase* ActionBase = Event->GetMutableActionCollection()[Index].GetMutableActionBase())
358       Вызывает TransactEventCollection(LOCTEXT("RemoveSubsonicBinding", "Remove Subsonic Parameter Binding"), *Collection, [&](FSubsonicEventCollectionDefinition&) { const FName PropertyName = TargetProperty->GetFName(); ActionBase->RemovePropertyBinding(PropertyName); })
```

<a id="sym-328938"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::RemoveBinding::__anon4dc4c6420e02

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.cpp, строка 359 · function

```
UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::RemoveBinding::__anon4dc4c6420e02(FSubsonicEventCollectionDefinition&)
```

Лямбда AST · строки 359–362

```
358 Захват лямбды — [&]
360 Объявляет — const FName PropertyName = TargetProperty->GetFName();
361 Вызывает ActionBase->RemovePropertyBinding(PropertyName)
```

<a id="sym-328939"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::ExtendWidgetRow

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.cpp, строка 368 · function

```
void UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::ExtendWidgetRow(FDetailWidgetRow & WidgetRow,const IDetailLayoutBuilder & InDetailBuilder,const UClass * InObjectClass,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 368–443

```
370 Объявляет — using namespace UE::Subsonic::Core;
372 Если (!IModularFeatures::Get().IsModularFeatureAvailable("PropertyAccessEditor"))
374   Завершает вызов без значения
378 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
379 Вызывает InDetailBuilder.GetObjectsBeingCustomized(Objects)
380 Если (Objects.Num() != 1)
382   Завершает вызов без значения
385 Объявляет — USubsonicEventTreeDetailsView* View = Cast<USubsonicEventTreeDetailsView>(Objects.Last().Get());
386 Если (!View || View->ActionIndex < 0)
388   Завершает вызов без значения
391 Объявляет — USubsonicEventCollection* Collection = View->GetCollection();
392 Если (!Collection)
394   Завершает вызов без значения
397 Объявляет — const FProperty* TargetProperty = InPropertyHandle->GetProperty();
398 Если (!TargetProperty)
400   Завершает вызов без значения
403 Объявляет — TArray<FBindingContextStruct> BindingContextStructs;
404 Объявляет — const FSubsonicEventCollectionDefinition& CollectionDef = Collection->GetDefinition();
405 Объявляет — constexpr FSlateBrush* NullIconBrush = nullptr;
407 Если (const UPropertyBag* CollectionBag = CollectionDef.GetParameters().GetPropertyBagStruct())
409   Объявляет — const FText BindingContextDesc = LOCTEXT("BindingContext_CollectionDescription", "Collection");
410   Вызывает BindingContextStructs.Add(FSubsonicBindingContextStruct(CollectionBag, NullIconBrush, BindingContextDesc))
413 Если (const FSubsonicEvent* Event = CollectionDef.FindEvent(View->Event))
415   Если (const UPropertyBag* EventBag = Event->GetParameters().GetPropertyBagStruct())
417     Объявляет — const FText BindingContextDesc = LOCTEXT("BindingContext_EventDescription", "Event");
418     Вызывает BindingContextStructs.Add(FSubsonicBindingContextStruct(EventBag, NullIconBrush, BindingContextDesc))
423 Объявляет — const bool bHasCompatibleParam = Algo::AnyOf(BindingContextStructs, [&TargetProperty](const FBindingContextStruct& Context) { for (TFieldIterator<FProperty> PropIt(Context.Struct); PropIt; ++PropIt) { if (*PropIt && BindingUtils::ArePropertiesBindingCompatible(*PropIt, TargetProperty)) { return true; } } return false; });
434 Если (bHasCompatibleParam)
436   Объявляет — FPropertyBindingWidgetArgs Args = InitWidgetRow(*Collection, *View, TargetProperty, WidgetRow);
437   Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
438   Операция — WidgetRow.ExtensionContent() [ PropertyAccessEditor.MakePropertyBindingWidget(BindingContextStructs, Args) ]
```

<a id="sym-328940"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::ExtendWidgetRow::__anon4dc4c6420f02

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.cpp, строка 424 · function

```
UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::ExtendWidgetRow::__anon4dc4c6420f02(const FBindingContextStruct& Context)
```

Лямбда AST · строки 424–433

```
423 Захват лямбды — [&TargetProperty]
425 Цикл — for (TFieldIterator<FProperty> PropIt(Context.Struct); PropIt; ++PropIt)
427   Если (*PropIt && BindingUtils::ArePropertiesBindingCompatible(*PropIt, TargetProperty))
429     Возвращает true
432 Возвращает false
```

<a id="sym-328941"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::AddParamBinding

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.cpp, строка 445 · function

```
void UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::AddParamBinding(USubsonicEventCollection * Collection,USubsonicEventTreeDetailsView * DetailsView,FName PropertyName,const int32 SourceStructIndex,const FProperty * SourceProperty)
```

AST · строки 445–516

```
447 Объявляет — using namespace UE::Subsonic::Core;
449 Если (!SourceProperty || !Collection || !DetailsView || DetailsView->ActionIndex < 0)
451   Завершает вызов без значения
454 Объявляет — const FEventHandle EventHandle { .Collection = Collection->GetHandle(), .EventName = DetailsView->Event };
455 Объявляет — FSubsonicEvent* Event = Collection->GetMutableDefinition().FindMutableEvent(EventHandle);
456 Если (!Event || !Event->GetActionCollection().IsValidIndex(DetailsView->ActionIndex))
458   Завершает вызов без значения
461 Объявляет — FSubsonicEventActionDefinition& ActionDef = Event->GetMutableActionCollection()[DetailsView->ActionIndex];
462 Объявляет — FSubsonicEventActionBase* ActionBase = ActionDef.GetMutableActionBase();
463 Если (!ActionBase)
465   Завершает вызов без значения
468 Объявляет — const FName SourceParamName = SourceProperty->GetFName();
470 Вызывает TransactEventCollection(LOCTEXT("AddSubsonicBinding", "Add Subsonic Parameter Binding"), *Collection, [&](FSubsonicEventCollectionDefinition& CollectionDef) { ActionBase->AddPropertyBinding(SourceParamName, PropertyName); const UPropertyBag* CollectionBag = CollectionDef.GetParameters().GetPropertyBagStruct(); const FInstancedPropertyBag* SourceBag = SourceStructIndex == CollectionContextIndex && CollectionBag != nullptr ? &CollectionDef.GetParameters() : &Event->GetParameters(); if (!SourceBag) { return; } // Re-resolve the source property from the current bag to avoid using a stale FProperty* // captured at menu creation time (the PropertyBag struct may have been rebuilt since then). const UPropertyBag* BagStruct = SourceBag->GetPropertyBagStruct(); const FPropertyBagPropertyDesc* BagDesc = BagStruct ? BagStruct->FindPropertyDescByName(SourceParamName) : nullptr; if (!BagDesc || !BagDesc->CachedProperty) { return; } const FConstStructView BagView = SourceBag->GetValue(); if (!BagView.IsValid()) { return; } const UScriptStruct* ActionStruct = ActionDef.GetAction().GetScriptStruct(); if (!ActionStruct) { return; } for (TFieldIterator<FProperty> PropIt(ActionStruct); PropIt; ++PropIt) { if (PropIt->GetFName() == PropertyName && BindingUtils::ArePropertiesBindingCompatible(BagDesc->CachedProperty , *PropIt)) { const void* SrcPtr = BagDesc->CachedProperty->ContainerPtrToValuePtr<const void>(BagView.GetMemory()); void* DstPtr = PropIt->ContainerPtrToValuePtr<void>(ActionBase); PropIt->CopyCompleteValue(DstPtr, SrcPtr); break; } } })
```

<a id="sym-328942"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::AddParamBinding::__anon4dc4c6421002

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.cpp, строка 471 · function

```
UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::AddParamBinding::__anon4dc4c6421002(FSubsonicEventCollectionDefinition& CollectionDef)
```

Лямбда AST · строки 471–515

```
470 Захват лямбды — [&]
472 Вызывает ActionBase->AddPropertyBinding(SourceParamName, PropertyName)
474 Объявляет — const UPropertyBag* CollectionBag = CollectionDef.GetParameters().GetPropertyBagStruct();
475 Объявляет — const FInstancedPropertyBag* SourceBag = SourceStructIndex == CollectionContextIndex && CollectionBag != nullptr ? &CollectionDef.GetParameters() : &Event->GetParameters();
479 Если (!SourceBag)
481   Завершает вызов без значения
486 Объявляет — const UPropertyBag* BagStruct = SourceBag->GetPropertyBagStruct();
487 Объявляет — const FPropertyBagPropertyDesc* BagDesc = BagStruct ? BagStruct->FindPropertyDescByName(SourceParamName) : nullptr;
488 Если (!BagDesc || !BagDesc->CachedProperty)
490   Завершает вызов без значения
493 Объявляет — const FConstStructView BagView = SourceBag->GetValue();
494 Если (!BagView.IsValid())
496   Завершает вызов без значения
499 Объявляет — const UScriptStruct* ActionStruct = ActionDef.GetAction().GetScriptStruct();
500 Если (!ActionStruct)
502   Завершает вызов без значения
505 Цикл — for (TFieldIterator<FProperty> PropIt(ActionStruct); PropIt; ++PropIt)
507   Если (PropIt->GetFName() == PropertyName && BindingUtils::ArePropertiesBindingCompatible(BagDesc->CachedProperty , *PropIt))
509     Объявляет — const void* SrcPtr = BagDesc->CachedProperty->ContainerPtrToValuePtr<const void>(BagView.GetMemory());
510     Объявляет — void* DstPtr = PropIt->ContainerPtrToValuePtr<void>(ActionBase);
511     Вызывает PropIt->CopyCompleteValue(DstPtr, SrcPtr)
512     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-328943"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::GetCheckboxEntryStyle

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.cpp, строка 518 · function

```
TSharedRef<FCheckBoxStyle> UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::GetCheckboxEntryStyle(const FProperty & BagProp)
```

AST · строки 518–535

```
520 Объявляет — FEdGraphPinType PinType;
521 Объявляет — FLinearColor TypeColor = FLinearColor::White;
522 Если (const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>())
524   Если (K2Schema->ConvertPropertyToPinType(&BagProp, PinType))
526     Записывает в TypeColor значение K2Schema->GetPinTypeColor(PinType)
530 Объявляет — TSharedRef<FCheckBoxStyle> EntryStyle = MakeShared<FCheckBoxStyle>(FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("Menu.RadioButton"));
531 Записывает в EntryStyle->CheckedImage.TintColor значение FSlateColor(TypeColor)
532 Записывает в EntryStyle->CheckedHoveredImage.TintColor значение FSlateColor(TypeColor)
533 Записывает в EntryStyle->CheckedPressedImage.TintColor значение FSlateColor(TypeColor)
534 Возвращает EntryStyle
```

<a id="sym-328944"></a>

## UE::Subsonic::Editor::FSubsonicBindingContextStruct::FSubsonicBindingContextStruct

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.h, строка 33 · function

```
UE::Subsonic::Editor::FSubsonicBindingContextStruct::FSubsonicBindingContextStruct(const UPropertyBag * InBag,const FSlateBrush * InIcon=nullptr,const FText & InDisplayText=FText::GetEmpty (),const FText & InTooltipText=FText::GetEmpty (),const FText & InSection=FText::GetEmpty ())
```

AST · строки 33–41

```
39 Инициализирует — : FBindingContextStruct(const_cast<UPropertyBag*>(InBag), InIcon, InDisplayText, InTooltipText, InSection)
40 Пустое тело функции.
```

<a id="sym-328945"></a>

## UE::Subsonic::Editor::TransactEventCollection

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.h, строка 44 · prototype

```
void UE::Subsonic::Editor::TransactEventCollection(FText Description,USubsonicEventCollection & Collection,TFunctionRef<void (Core::FSubsonicEventCollectionDefinition &)> TransactionFunc)
```

[Разбор связанной реализации](symbols-0329.md#sym-328760)

<a id="sym-328946"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::FSubsonicPropertyBindingExtension

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.h, строка 55 · prototype

```
UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::FSubsonicPropertyBindingExtension(FNavigateToPropertyOwnerFunc InNavigateToPropertyOwner)
```

[Разбор связанной реализации](symbols-0329.md#sym-328919)

<a id="sym-328947"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::IsPropertyExtendable

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.h, строка 58 · prototype

```
bool UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::IsPropertyExtendable(const UClass * InObjectClass,const IPropertyHandle & InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328920)

Комментарий исходника

```
~ Begin IDetailPropertyExtensionHandler
```

<a id="sym-328948"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::ExtendWidgetRow

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.h, строка 59 · prototype

```
void UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::ExtendWidgetRow(FDetailWidgetRow & WidgetRow,const IDetailLayoutBuilder & InDetailBuilder,const UClass * InObjectClass,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0329.md#sym-328939)

<a id="sym-328949"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::InitWidgetRow

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.h, строка 67 · prototype

```
FPropertyBindingWidgetArgs UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::InitWidgetRow(USubsonicEventCollection & Collection,USubsonicEventTreeDetailsView & View,const FProperty * TargetProperty,FDetailWidgetRow & WidgetRow)
```

[Разбор связанной реализации](symbols-0329.md#sym-328921)

<a id="sym-328950"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::GenerateBindingMenu

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.h, строка 73 · prototype

```
TSharedRef<SWidget> UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::GenerateBindingMenu(const FProperty * TargetProperty,TFunction<FName ()> GetCurrentBindingParam,TWeakObjectPtr<USubsonicEventCollection> WeakCollection,TWeakObjectPtr<USubsonicEventTreeDetailsView> WeakView)
```

[Разбор связанной реализации](symbols-0329.md#sym-328930)

<a id="sym-328951"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::GetBindingText

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.h, строка 79 · prototype

```
FText UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::GetBindingText(TFunction<FName ()> GetCurrentBindingParam,TWeakObjectPtr<USubsonicEventCollection> WeakCollection,TWeakObjectPtr<USubsonicEventTreeDetailsView> WeakView)
```

[Разбор связанной реализации](symbols-0329.md#sym-328936)

<a id="sym-328952"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::RemoveBinding

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.h, строка 84 · prototype

```
void UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::RemoveBinding(TWeakObjectPtr<USubsonicEventCollection> WeakCollection,TWeakObjectPtr<USubsonicEventTreeDetailsView> WeakView,const FProperty * TargetProperty)
```

[Разбор связанной реализации](symbols-0329.md#sym-328937)

<a id="sym-328953"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::AddParamBinding

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.h, строка 89 · prototype

```
void UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::AddParamBinding(USubsonicEventCollection * Collection,USubsonicEventTreeDetailsView * DetailsView,FName PropertyName,const int32 SourceStructIndex,const FProperty * SourceProperty)
```

[Разбор связанной реализации](symbols-0329.md#sym-328941)

<a id="sym-328954"></a>

## UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::GetCheckboxEntryStyle

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicPropertyBindingExtension.h, строка 96 · prototype

```
TSharedRef<FCheckBoxStyle> UE::Subsonic::Editor::FSubsonicPropertyBindingExtension::GetCheckboxEntryStyle(const FProperty & BagProp)
```

[Разбор связанной реализации](symbols-0329.md#sym-328943)

<a id="sym-328955"></a>

## UE::Subsonic::Editor::FSlateStyle::FSlateStyle

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicSlateStyle.h, строка 14 · function

```
UE::Subsonic::Editor::FSlateStyle::FSlateStyle()
```

AST · строки 14–55

```
15 Инициализирует — : FSlateStyleSet("SubsonicStyle")
17 Вызывает SetParentStyleName(FAudioWidgetsStyle::Get().GetStyleSetName())
19 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Experimental/Subsonic/Content/Editor/Slate"))
20 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
22 Объявляет — static const FVector2D Icon20(20.0f, 20.0f);
23 Объявляет — static const FVector2D Icon40(40.0f, 40.0f);
24 Объявляет — static const FVector2D Icon64 = FVector2D(64.0f, 64.0f);
28 Вызывает Set("SubsonicEventCollection.Color", FColor(156, 0, 255))
30 Вызывает Set("SubsonicEditor.Arm.Small", new IMAGE_BRUSH_SVG(TEXT("Icons/arm"), Icon20))
31 Вызывает Set("SubsonicEditor.Play", new IMAGE_BRUSH_SVG(TEXT("Icons/play"), Icon40))
32 Вызывает Set("SubsonicEditor.Play.Small", new IMAGE_BRUSH_SVG(TEXT("Icons/play"), Icon20))
33 Вызывает Set("SubsonicEditor.Play.Thumbnail", new IMAGE_BRUSH_SVG(TEXT("Icons/play_thumbnail"), Icon64))
34 Вызывает Set("SubsonicEditor.Play.Thumbnail.Hovered", new IMAGE_BRUSH_SVG(TEXT("Icons/play_thumbnail_hover"), Icon64))
36 Вызывает Set("SubsonicEditor.Play.Active.Valid", new IMAGE_BRUSH_SVG(TEXT("Icons/play_active_valid"), Icon40))
37 Вызывает Set("SubsonicEditor.Play.Active.Warning", new IMAGE_BRUSH_SVG(TEXT("Icons/play_active_warning"), Icon40))
38 Вызывает Set("SubsonicEditor.Play.Inactive.Valid", new IMAGE_BRUSH_SVG(TEXT("Icons/play_inactive_valid"), Icon40))
39 Вызывает Set("SubsonicEditor.Play.Inactive.Warning", new IMAGE_BRUSH_SVG(TEXT("Icons/play_inactive_warning"), Icon40))
40 Вызывает Set("SubsonicEditor.Play.Error", new IMAGE_BRUSH_SVG(TEXT("Icons/play_error"), Icon40))
42 Вызывает Set("SubsonicEditor.Stop", new IMAGE_BRUSH_SVG(TEXT("Icons/stop"), Icon40))
44 Вызывает Set("SubsonicEditor.Stop.Disabled", new IMAGE_BRUSH_SVG(TEXT("Icons/stop_disabled"), Icon40))
45 Вызывает Set("SubsonicEditor.Stop.Active", new IMAGE_BRUSH_SVG(TEXT("Icons/stop_active"), Icon40))
46 Вызывает Set("SubsonicEditor.Stop.Inactive", new IMAGE_BRUSH_SVG(TEXT("Icons/stop_inactive"), Icon40))
47 Вызывает Set("SubsonicEditor.Stop.Thumbnail", new IMAGE_BRUSH_SVG(TEXT("Icons/stop_thumbnail"), Icon64))
48 Вызывает Set("SubsonicEditor.Stop.Thumbnail.Hovered", new IMAGE_BRUSH_SVG(TEXT("Icons/stop_thumbnail_hover"), Icon64))
50 Вызывает Set("SubsonicEditor.SubsonicEventCollection.Icon", new IMAGE_BRUSH_SVG(TEXT("Icons/subsoniceventcollection_icon"), Icon20))
51 Вызывает Set("SubsonicEditor.SubsonicEventCollection.Thumbnail", new IMAGE_BRUSH_SVG(TEXT("Icons/subsoniceventcollection_thumbnail"), Icon20))
54 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-328956"></a>

## UE::Subsonic::Editor::FSlateStyle::~FSlateStyle

Plugins/Experimental/Subsonic/Source/SubsonicEditor/Private/SubsonicSlateStyle.h, строка 57 · function

```
UE::Subsonic::Editor::FSlateStyle::~FSlateStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-328957"></a>

## UE::Subsonic::AudioComponentPrivate::AddScopedComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.cpp, строка 20 · function

```
UAudioComponent * UE::Subsonic::AudioComponentPrivate::AddScopedComponent(const Core::FExecutorScopeKey & InKey,ESubsonicExecutionScope Scope,FName Name)
```

AST · строки 20–42

```
22 Объявляет — UAudioComponent* Component = nullptr;
23 Если (USubsonicAudioComponentSubscriber* AudioComponentSubscriber = FindDeviceSubsystem<USubsonicAudioComponentSubscriber>(InKey))
25   Выбор ветви — switch (Scope)
27     Ветка ESubsonicExecutionScope::Global
29       Записывает в Component значение AudioComponentSubscriber->AddComponent(Name)
31       Выходит из ближайшего цикла или switch — break;
33     Ветка ESubsonicExecutionScope::Executor
35       Записывает в Component значение AudioComponentSubscriber->AddComponent(InKey, Name)
37       Выходит из ближайшего цикла или switch — break;
41 Возвращает Component
```

<a id="sym-328958"></a>

## UE::Subsonic::AudioComponentPrivate::FindScopedComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.cpp, строка 44 · function

```
UAudioComponent * UE::Subsonic::AudioComponentPrivate::FindScopedComponent(const Core::FExecutorScopeKey & InKey,ESubsonicExecutionScope Scope,FName Name)
```

AST · строки 44–66

```
46 Объявляет — UAudioComponent* Component = nullptr;
47 Если (USubsonicAudioComponentSubscriber* AudioComponentSubscriber = FindDeviceSubsystem<USubsonicAudioComponentSubscriber>(InKey))
49   Выбор ветви — switch (Scope)
51     Ветка ESubsonicExecutionScope::Global
53       Записывает в Component значение AudioComponentSubscriber->FindComponent(Name)
55       Выходит из ближайшего цикла или switch — break;
57     Ветка ESubsonicExecutionScope::Executor
59       Записывает в Component значение AudioComponentSubscriber->FindComponent(InKey, Name)
61       Выходит из ближайшего цикла или switch — break;
65 Возвращает Component
```

<a id="sym-328959"></a>

## UE::Subsonic::AudioComponentPrivate::AccessComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.cpp, строка 68 · function

```
UAudioComponent * UE::Subsonic::AudioComponentPrivate::AccessComponent(const Core::FExecutorScopeKey & InKey,ESubsonicAudioComponentAccess Access,ESubsonicExecutionScope Scope,FName Name)
```

AST · строки 68–93

```
70 Объявляет — UAudioComponent* Component = nullptr;
71 Если (Access == ESubsonicAudioComponentAccess::Find || Access == ESubsonicAudioComponentAccess::FindOrAdd)
73   Записывает в Component значение FindScopedComponent(InKey, Scope, Name)
76 Объявляет — bool bAddNewComponent = Access == ESubsonicAudioComponentAccess::Add;
77 Если (Access == ESubsonicAudioComponentAccess::FindOrAdd)
81   Если (!Component)
83     Записывает в bAddNewComponent значение true
87 Если (bAddNewComponent)
89   Записывает в Component значение AddScopedComponent(InKey, Scope, Name)
92 Возвращает Component
```

<a id="sym-328960"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModify::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.cpp, строка 96 · function

```
void UE::Subsonic::FSubsonicEventAction_AudioComponentModify::Execute(const Core::FSubsonicExecutor & InExecutor,const Core::FActionHandle & InHandle) const
```

AST · строки 96–109

```
98 Объявляет — const Core::FExecutorScopeKey ScopeKey(InExecutor);
99 Если (UAudioComponent* AudioComponent = AudioComponentPrivate::AccessComponent(ScopeKey, Access, Scope, Name))
101   Перебор — for (const TInstancedStruct<FSubsonicEventAction_AudioComponentModifierBase>& Modifier : Modifiers)
103     Если (const FSubsonicEventAction_AudioComponentModifierBase* ModPtr = Modifier.GetPtr())
105       Вызывает ModPtr->Execute(InExecutor, *AudioComponent)
```

<a id="sym-328961"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModify::GetDisplayInfo

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.cpp, строка 112 · function

```
FText UE::Subsonic::FSubsonicEventAction_AudioComponentModify::GetDisplayInfo() const
```

AST · строки 112–143

```
114 Объявляет — FText NameText = FText::FromName(Name);
115 Если (NameText.IsEmptyOrWhitespace())
117   Записывает в NameText значение Super::GetDisplayInfo()
120 Если (!Modifiers.IsEmpty())
122   Если (const UScriptStruct* ModifierStruct = Modifiers[0].GetScriptStruct())
124     Если (ModifierStruct&& Modifiers.Num() > 1)
126       Возвращает FText::Format(LOCTEXT("AudioComponentModifierListDisplaySinglePlusInfo_Format", "{0} ('{1}' and {2} more)"), NameText, ModifierStruct->GetDisplayNameText(), FText::AsNumber(Modifiers.Num() - 1))
132     Возвращает FText::Format(LOCTEXT("AudioComponentModifierListDisplayInfoSingle_Format", "{0} ({1})"), NameText, ModifierStruct->GetDisplayNameText())
137   Возвращает FText::Format(LOCTEXT("AudioComponentModifierListDisplayInfoNum_Format", "{0} ({1} modifiers)"), NameText, FText::AsNumber(Modifiers.Num()))
142 Возвращает NameText
```

<a id="sym-328962"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentPlay::GetDisplayInfo

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.cpp, строка 145 · function

```
FText UE::Subsonic::FSubsonicEventAction_AudioComponentPlay::GetDisplayInfo() const
```

AST · строки 145–158

```
147 Если (!Name.IsNone())
149   Если (Sound != nullptr)
151     Возвращает FText::Format(LOCTEXT("AudioComponentPlay_DisplayInfoFormat", "{0} ({1})"), FText::FromName(Name), FText::FromName(Sound->GetFName()))
154   Возвращает FText::FromName(Name)
157 Возвращает Super::GetDisplayInfo()
```

<a id="sym-328963"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentPlay::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.cpp, строка 161 · function

```
void UE::Subsonic::FSubsonicEventAction_AudioComponentPlay::Execute(const Core::FSubsonicExecutor & InExecutor,const Core::FActionHandle & InHandle) const
```

AST · строки 161–169

```
163 Объявляет — const Core::FExecutorScopeKey ScopeKey(InExecutor);
164 Если (UAudioComponent* AudioComponent = AudioComponentPrivate::AccessComponent(ScopeKey, Access, Scope, Name))
166   Вызывает AudioComponent->SetSound(Sound)
167   Вызывает AudioComponent->Play()
```

<a id="sym-328964"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentStop::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.cpp, строка 171 · function

```
void UE::Subsonic::FSubsonicEventAction_AudioComponentStop::Execute(const Core::FSubsonicExecutor & InExecutor,const Core::FActionHandle & InHandle) const
```

AST · строки 171–178

```
173 Объявляет — const Core::FExecutorScopeKey ScopeKey(InExecutor);
174 Если (UAudioComponent* AudioComponent = AudioComponentPrivate::FindScopedComponent(ScopeKey, Scope, Name))
176   Вызывает AudioComponent->Stop()
```

<a id="sym-328965"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentStop::GetDisplayInfo

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.cpp, строка 181 · function

```
FText UE::Subsonic::FSubsonicEventAction_AudioComponentStop::GetDisplayInfo() const
```

AST · строки 181–189

```
183 Если (!Name.IsNone())
185   Возвращает FText::FromName(Name)
188 Возвращает Super::GetDisplayInfo()
```

<a id="sym-328966"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_ExecuteOnFinished::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.cpp, строка 192 · function

```
void UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_ExecuteOnFinished::Execute(const Core::FSubsonicExecutor & Executor,UAudioComponent & AudioComponent) const
```

AST · строки 192–202

```
194 Вызывает AudioComponent.OnAudioFinishedNative.Remove(ActiveDelegate)
195 Записывает в ActiveDelegate значение AudioComponent.OnAudioFinishedNative.AddLambda([ExecWeakPtr = Executor.AsWeak(), EventName = Event.GetTagName()](UAudioComponent* Component) { if (TSharedPtr<const Core::FSubsonicExecutor> ExecPtr = ExecWeakPtr.Pin()) { ExecPtr->ExecuteEvent(EventName); } })
```

<a id="sym-328967"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_ExecuteOnFinished::Execute::__anon2b6cf0870102

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.cpp, строка 196 · function

```
UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_ExecuteOnFinished::Execute::__anon2b6cf0870102(UAudioComponent* Component)
```

Лямбда AST · строки 196–201

```
195 Захват лямбды — [ExecWeakPtr = Executor.AsWeak(), EventName = Event.GetTagName()]
197 Если (TSharedPtr<const Core::FSubsonicExecutor> ExecPtr = ExecWeakPtr.Pin())
199   Вызывает ExecPtr->ExecuteEvent(EventName)
```

<a id="sym-328968"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_Play::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.cpp, строка 204 · function

```
void UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_Play::Execute(const Core::FSubsonicExecutor & InExecutor,UAudioComponent & AudioComponent) const
```

Передаёт управление AudioComponent.Play с аргументами StartTime. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает AudioComponent.Play(StartTime)
```

<a id="sym-328969"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetAttenuation::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.cpp, строка 209 · function

```
void UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetAttenuation::Execute(const Core::FSubsonicExecutor & InExecutor,UAudioComponent & AudioComponent) const
```

Передаёт управление AudioComponent.SetAttenuationSettings с аргументами Attenuation. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает AudioComponent.SetAttenuationSettings(Attenuation)
```

<a id="sym-328970"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetConcurrency::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.cpp, строка 214 · function

```
void UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetConcurrency::Execute(const Core::FSubsonicExecutor & InExecutor,UAudioComponent & AudioComponent) const
```

Выполняет присваивание AudioComponent.ConcurrencySet из Concurrency. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 214–217

```
216 Записывает в AudioComponent.ConcurrencySet значение Concurrency
```

<a id="sym-328971"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetModulationRouting::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.cpp, строка 219 · function

```
void UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetModulationRouting::Execute(const Core::FSubsonicExecutor & InExecutor,UAudioComponent & AudioComponent) const
```

AST · строки 219–224

```
221 Объявляет — TSet<USoundModulatorBase*> ModulatorSet;
222 Вызывает Algo::Transform(Modulators, ModulatorSet, [](const TObjectPtr<USoundModulatorBase>& Modulator) { return Modulator.Get(); })
223 Вызывает AudioComponent.SetModulationRouting(ModulatorSet, Destination, RoutingMethod)
```

<a id="sym-328972"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetModulationRouting::Execute::__anon2b6cf0870202

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.cpp, строка 222 · function

```
UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetModulationRouting::Execute::__anon2b6cf0870202(const TObjectPtr<USoundModulatorBase>& Modulator)
```

Лямбда AST · строки 222–222

```
222 Захват лямбды — []
222 Возвращает Modulator.Get()
```

<a id="sym-328973"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetSound::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.cpp, строка 226 · function

```
void UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetSound::Execute(const Core::FSubsonicExecutor & InExecutor,UAudioComponent & AudioComponent) const
```

Передаёт управление AudioComponent.SetSound с аргументами Sound. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает AudioComponent.SetSound(Sound)
```

<a id="sym-328974"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_Stop::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.cpp, строка 231 · function

```
void UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_Stop::Execute(const Core::FSubsonicExecutor & InExecutor,UAudioComponent & AudioComponent) const
```

Передаёт управление AudioComponent.Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает AudioComponent.Stop()
```

<a id="sym-328975"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModify::~FSubsonicEventAction_AudioComponentModify

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.h, строка 43 · prototype

```
UE::Subsonic::FSubsonicEventAction_AudioComponentModify::~FSubsonicEventAction_AudioComponentModify()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-328976"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModify::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.h, строка 45 · prototype

```
void UE::Subsonic::FSubsonicEventAction_AudioComponentModify::Execute(const Core::FSubsonicExecutor & InExecutor,const Core::FActionHandle & InHandle) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328960)

<a id="sym-328977"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModify::GetDisplayInfo

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.h, строка 48 · prototype

```
FText UE::Subsonic::FSubsonicEventAction_AudioComponentModify::GetDisplayInfo() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328961)

<a id="sym-328978"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentPlay::~FSubsonicEventAction_AudioComponentPlay

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.h, строка 74 · prototype

```
UE::Subsonic::FSubsonicEventAction_AudioComponentPlay::~FSubsonicEventAction_AudioComponentPlay()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-328979"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentPlay::GetDisplayInfo

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.h, строка 77 · prototype

```
FText UE::Subsonic::FSubsonicEventAction_AudioComponentPlay::GetDisplayInfo() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328962)

<a id="sym-328980"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentPlay::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.h, строка 80 · prototype

```
void UE::Subsonic::FSubsonicEventAction_AudioComponentPlay::Execute(const Core::FSubsonicExecutor & InExecutor,const Core::FActionHandle & InHandle) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328963)

<a id="sym-328981"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentStop::~FSubsonicEventAction_AudioComponentStop

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.h, строка 107 · prototype

```
UE::Subsonic::FSubsonicEventAction_AudioComponentStop::~FSubsonicEventAction_AudioComponentStop()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-328982"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentStop::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.h, строка 109 · prototype

```
void UE::Subsonic::FSubsonicEventAction_AudioComponentStop::Execute(const Core::FSubsonicExecutor & InExecutor,const Core::FActionHandle & InHandle) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328964)

<a id="sym-328983"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentStop::GetDisplayInfo

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.h, строка 112 · prototype

```
FText UE::Subsonic::FSubsonicEventAction_AudioComponentStop::GetDisplayInfo() const
```

[Разбор связанной реализации](symbols-0329.md#sym-328965)

<a id="sym-328984"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModifierBase::~FSubsonicEventAction_AudioComponentModifierBase

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.h, строка 133 · prototype

```
UE::Subsonic::FSubsonicEventAction_AudioComponentModifierBase::~FSubsonicEventAction_AudioComponentModifierBase()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-328985"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModifierBase::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.h, строка 135 · function

```
void UE::Subsonic::FSubsonicEventAction_AudioComponentModifierBase::Execute(const Core::FSubsonicExecutor & InExecutor,UAudioComponent & AudioComponent) const
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-328986"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_ExecuteOnFinished::~FSubsonicEventAction_AudioComponentModifier_ExecuteOnFinished

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.h, строка 145 · prototype

```
UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_ExecuteOnFinished::~FSubsonicEventAction_AudioComponentModifier_ExecuteOnFinished()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-328987"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_ExecuteOnFinished::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.h, строка 147 · prototype

```
void UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_ExecuteOnFinished::Execute(const Core::FSubsonicExecutor & InExecutor,UAudioComponent & AudioComponent) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328966)

<a id="sym-328988"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_Play::~FSubsonicEventAction_AudioComponentModifier_Play

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.h, строка 164 · prototype

```
UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_Play::~FSubsonicEventAction_AudioComponentModifier_Play()
```

Явное объявление · строки 164–164

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-328989"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_Play::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.h, строка 166 · prototype

```
void UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_Play::Execute(const Core::FSubsonicExecutor & InExecutor,UAudioComponent & AudioComponent) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328968)

<a id="sym-328990"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetAttenuation::~FSubsonicEventAction_AudioComponentModifier_SetAttenuation

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.h, строка 179 · prototype

```
UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetAttenuation::~FSubsonicEventAction_AudioComponentModifier_SetAttenuation()
```

Явное объявление · строки 179–179

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-328991"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetAttenuation::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.h, строка 181 · prototype

```
void UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetAttenuation::Execute(const Core::FSubsonicExecutor & InExecutor,UAudioComponent & AudioComponent) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328969)

<a id="sym-328992"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetConcurrency::~FSubsonicEventAction_AudioComponentModifier_SetConcurrency

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.h, строка 193 · prototype

```
UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetConcurrency::~FSubsonicEventAction_AudioComponentModifier_SetConcurrency()
```

Явное объявление · строки 193–193

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-328993"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetConcurrency::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.h, строка 195 · prototype

```
void UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetConcurrency::Execute(const Core::FSubsonicExecutor & InExecutor,UAudioComponent & AudioComponent) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328970)

<a id="sym-328994"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetModulationRouting::~FSubsonicEventAction_AudioComponentModifier_SetModulationRouting

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.h, строка 207 · prototype

```
UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetModulationRouting::~FSubsonicEventAction_AudioComponentModifier_SetModulationRouting()
```

Явное объявление · строки 207–207

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-328995"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetModulationRouting::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.h, строка 209 · prototype

```
void UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetModulationRouting::Execute(const Core::FSubsonicExecutor & InExecutor,UAudioComponent & AudioComponent) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328971)

<a id="sym-328996"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetSound::~FSubsonicEventAction_AudioComponentModifier_SetSound

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.h, строка 227 · prototype

```
UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetSound::~FSubsonicEventAction_AudioComponentModifier_SetSound()
```

Явное объявление · строки 227–227

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-328997"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetSound::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.h, строка 229 · prototype

```
void UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_SetSound::Execute(const Core::FSubsonicExecutor & InExecutor,UAudioComponent & AudioComponent) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328973)

<a id="sym-328998"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_Stop::~FSubsonicEventAction_AudioComponentModifier_Stop

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.h, строка 242 · prototype

```
UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_Stop::~FSubsonicEventAction_AudioComponentModifier_Stop()
```

Явное объявление · строки 242–242

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-328999"></a>

## UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_Stop::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_AudioComponent.h, строка 244 · prototype

```
void UE::Subsonic::FSubsonicEventAction_AudioComponentModifier_Stop::Execute(const Core::FSubsonicExecutor & InExecutor,UAudioComponent & AudioComponent) const
```

[Разбор связанной реализации](symbols-0329.md#sym-328974)

<a id="sym-329000"></a>

## UE::Subsonic::FSubsonicEventAction_DelayEvent::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_EventCore.cpp, строка 10 · function

```
void UE::Subsonic::FSubsonicEventAction_DelayEvent::Execute(const Core::FSubsonicExecutor & InExecutor,const Core::FActionHandle & InHandle) const
```

AST · строки 10–26

```
12 Если (EventName.IsValid())
14   Если (Delay > 0.0f)
16     Вызывает InExecutor.ExecuteEvent(EventName.GetTagName())
18   Иначе
23     Вызывает InExecutor.ExecuteEvent(EventName.GetTagName())
```

