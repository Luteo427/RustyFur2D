# Записи 1251001–1252000

[По модулям](README.md) · [Предыдущий том](symbols-1251.md) · [Следующий том](symbols-1253.md)

<a id="sym-1251001"></a>

## UE::Cook::FCookDependencyContext::FCookDependencyContext

Source/Runtime/CoreUObject/Public/Cooker/CookDependencyContext.h, строка 25 · prototype

```
UE::Cook::FCookDependencyContext::FCookDependencyContext(void * InHasher,TUniqueFunction<void (ELogVerbosity::Type,FString &&,bool)> && InOnLog,FName InPackageName)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238930)

<a id="sym-1251002"></a>

## UE::Cook::FCookDependencyContext::Update

Source/Runtime/CoreUObject/Public/Cooker/CookDependencyContext.h, строка 33 · prototype

```
void UE::Cook::FCookDependencyContext::Update(const void * Data,uint64 Size)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238933)

Комментарий исходника

```
Update the hashbuilder for the key being constructed (e.g. TargetDomainKey for cooked packages)
with the given Data of Size bytes.
```

<a id="sym-1251003"></a>

## UE::Cook::FCookDependencyContext::ReportInvalidated

Source/Runtime/CoreUObject/Public/Cooker/CookDependencyContext.h, строка 41 · prototype

```
void UE::Cook::FCookDependencyContext::ReportInvalidated()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238934)

Комментарий исходника

```
Reports that current evaluation of the function is different from all previous evaluations for a reason that
cannot be reported as data passed into Update. When called while calculating the initial hash this call is
ignored. When called while testing incrementally skippable the package is marked modified and recooked.
```

<a id="sym-1251004"></a>

## UE::Cook::FCookDependencyContext::ReportError

Source/Runtime/CoreUObject/Public/Cooker/CookDependencyContext.h, строка 49 · prototype

```
void UE::Cook::FCookDependencyContext::ReportError()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238935)

Комментарий исходника

```
Reports failure to compute the hash (e.g. because a file cannot be read).
When called while calculating the initial hash the storage of the key fails and the package will be recooked on
the next cook. When called while testing incrementally skippable the package is marked modified and recooked.
```

<a id="sym-1251005"></a>

## UE::Cook::FCookDependencyContext::Log

Source/Runtime/CoreUObject/Public/Cooker/CookDependencyContext.h, строка 55 · prototype

```
void UE::Cook::FCookDependencyContext::Log(ELogVerbosity::Type,FString Message,bool bInvalidated=false)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238936)

Комментарий исходника

```
Send a message to the cook dependency context with the given severity. The message may be suppressed or
reduced in verbosity based on the calling context.
```

<a id="sym-1251006"></a>

## UE::Cook::FCookDependencyContext::LogError

Source/Runtime/CoreUObject/Public/Cooker/CookDependencyContext.h, строка 58 · prototype

```
void UE::Cook::FCookDependencyContext::LogError(FString Message)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238931)

Комментарий исходника

```
Calls Log(Error, Message) and ReportError.
```

<a id="sym-1251007"></a>

## UE::Cook::FCookDependencyContext::LogInvalidated

Source/Runtime/CoreUObject/Public/Cooker/CookDependencyContext.h, строка 61 · prototype

```
void UE::Cook::FCookDependencyContext::LogInvalidated(FString Message)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238932)

Комментарий исходника

```
Calls Log(Display, Message) and ReportInvalidated.
```

<a id="sym-1251008"></a>

## UE::Cook::FCookDependencyContext::FErrorHandlerScope::~FErrorHandlerScope

Source/Runtime/CoreUObject/Public/Cooker/CookDependencyContext.h, строка 70 · prototype

```
UE::Cook::FCookDependencyContext::FErrorHandlerScope::~FErrorHandlerScope()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238939)

<a id="sym-1251009"></a>

## UE::Cook::FCookDependencyContext::FErrorHandlerScope::FErrorHandlerScope

Source/Runtime/CoreUObject/Public/Cooker/CookDependencyContext.h, строка 72 · prototype

```
UE::Cook::FCookDependencyContext::FErrorHandlerScope::FErrorHandlerScope(FCookDependencyContext & InContext)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238938)

<a id="sym-1251010"></a>

## UE::Cook::FCookDependencyContext::ErrorHandlerScope

Source/Runtime/CoreUObject/Public/Cooker/CookDependencyContext.h, строка 84 · prototype

```
FErrorHandlerScope UE::Cook::FCookDependencyContext::ErrorHandlerScope(TUniqueFunction<FString (FString &&)> && ErrorHandler)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238940)

Комментарий исходника

```
Add a function that will be removed when the return value goes out of scope, to modify error strings reported
inside the scope before passing them on to higher scopes or the error consumer.
e.g.
FCookDependencyContext::FErrorHandlerScope Scope = Context.ErrorHandlerScope([](FString&& Inner)
{ return FString::Printf(TEXT("OuterClass for %s: %s"), *Name, *Inner);});
```

<a id="sym-1251011"></a>

## UE::Cook::FCookDependencyContext::GetPackageName

Source/Runtime/CoreUObject/Public/Cooker/CookDependencyContext.h, строка 90 · function

```
FName UE::Cook::FCookDependencyContext::GetPackageName() const
```

AST · строки 90–90

```
90 Возвращает PackageName
```

<a id="sym-1251012"></a>

## UE::Cook::FCookDependencyContext::SetHasher

Source/Runtime/CoreUObject/Public/Cooker/CookDependencyContext.h, строка 93 · prototype

```
void * UE::Cook::FCookDependencyContext::SetHasher(void * NewHasher)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238937)

Комментарий исходника

```
Set a new hasher and return the old one.
```

<a id="sym-1251013"></a>

## UE::Cook::IDeterminismConstructDiagnosticsContext::~IDeterminismConstructDiagnosticsContext

Source/Runtime/CoreUObject/Public/Cooker/CookDeterminismHelper.h, строка 29 · prototype

```
UE::Cook::IDeterminismConstructDiagnosticsContext::~IDeterminismConstructDiagnosticsContext()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1251014"></a>

## UE::Cook::IDeterminismConstructDiagnosticsContext::GetTargetPlatform

Source/Runtime/CoreUObject/Public/Cooker/CookDeterminismHelper.h, строка 35 · prototype

```
const ITargetPlatform * UE::Cook::IDeterminismConstructDiagnosticsContext::GetTargetPlatform()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251015"></a>

## UE::Cook::IDeterminismConstructDiagnosticsContext::AddDiagnostic

Source/Runtime/CoreUObject/Public/Cooker/CookDeterminismHelper.h, строка 38 · prototype

```
void UE::Cook::IDeterminismConstructDiagnosticsContext::AddDiagnostic(FUtf8StringView DiagnosticName,const FCbField & Value)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251016"></a>

## UE::Cook::IDeterminismConstructDiagnosticsContext::FullDDCKeysRequested

Source/Runtime/CoreUObject/Public/Cooker/CookDeterminismHelper.h, строка 41 · prototype

```
bool UE::Cook::IDeterminismConstructDiagnosticsContext::FullDDCKeysRequested() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251017"></a>

## UE::Cook::IDeterminismModifiedExportContext::~IDeterminismModifiedExportContext

Source/Runtime/CoreUObject/Public/Cooker/CookDeterminismHelper.h, строка 50 · prototype

```
UE::Cook::IDeterminismModifiedExportContext::~IDeterminismModifiedExportContext()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1251018"></a>

## UE::Cook::IDeterminismModifiedExportContext::IsModified

Source/Runtime/CoreUObject/Public/Cooker/CookDeterminismHelper.h, строка 56 · prototype

```
bool UE::Cook::IDeterminismModifiedExportContext::IsModified()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251019"></a>

## UE::Cook::IDeterminismModifiedExportContext::IsPrimaryAsset

Source/Runtime/CoreUObject/Public/Cooker/CookDeterminismHelper.h, строка 58 · prototype

```
bool UE::Cook::IDeterminismModifiedExportContext::IsPrimaryAsset()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251020"></a>

## UE::Cook::IDeterminismModifiedExportContext::GetTargetPlatform

Source/Runtime/CoreUObject/Public/Cooker/CookDeterminismHelper.h, строка 60 · prototype

```
const ITargetPlatform * UE::Cook::IDeterminismModifiedExportContext::GetTargetPlatform()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251021"></a>

## UE::Cook::IDeterminismModifiedExportContext::GetOldDiagnostics

Source/Runtime/CoreUObject/Public/Cooker/CookDeterminismHelper.h, строка 65 · prototype

```
const TMap<FUtf8String,FCbField> & UE::Cook::IDeterminismModifiedExportContext::GetOldDiagnostics()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251022"></a>

## UE::Cook::IDeterminismModifiedExportContext::GetNewDiagnostics

Source/Runtime/CoreUObject/Public/Cooker/CookDeterminismHelper.h, строка 70 · prototype

```
const TMap<FUtf8String,FCbField> & UE::Cook::IDeterminismModifiedExportContext::GetNewDiagnostics()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251023"></a>

## UE::Cook::IDeterminismModifiedExportContext::GetPackageContext

Source/Runtime/CoreUObject/Public/Cooker/CookDeterminismHelper.h, строка 72 · prototype

```
IDeterminismModifiedPackageContext & UE::Cook::IDeterminismModifiedExportContext::GetPackageContext()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251024"></a>

## UE::Cook::IDeterminismModifiedExportContext::GetCompareText

Source/Runtime/CoreUObject/Public/Cooker/CookDeterminismHelper.h, строка 74 · prototype

```
FString UE::Cook::IDeterminismModifiedExportContext::GetCompareText()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251025"></a>

## UE::Cook::IDeterminismModifiedExportContext::AppendLog

Source/Runtime/CoreUObject/Public/Cooker/CookDeterminismHelper.h, строка 80 · prototype

```
void UE::Cook::IDeterminismModifiedExportContext::AppendLog(FStringView LogText)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251026"></a>

## UE::Cook::IDeterminismModifiedExportContext::AppendDiagnostics

Source/Runtime/CoreUObject/Public/Cooker/CookDeterminismHelper.h, строка 82 · prototype

```
void UE::Cook::IDeterminismModifiedExportContext::AppendDiagnostics()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251027"></a>

## UE::Cook::IDeterminismModifiedPackageContext::~IDeterminismModifiedPackageContext

Source/Runtime/CoreUObject/Public/Cooker/CookDeterminismHelper.h, строка 88 · prototype

```
UE::Cook::IDeterminismModifiedPackageContext::~IDeterminismModifiedPackageContext()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1251028"></a>

## UE::Cook::IDeterminismModifiedPackageContext::GetTargetPlatform

Source/Runtime/CoreUObject/Public/Cooker/CookDeterminismHelper.h, строка 91 · prototype

```
const ITargetPlatform * UE::Cook::IDeterminismModifiedPackageContext::GetTargetPlatform()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251029"></a>

## UE::Cook::IDeterminismModifiedPackageContext::GetModifiedExports

Source/Runtime/CoreUObject/Public/Cooker/CookDeterminismHelper.h, строка 96 · prototype

```
const TSet<UObject * > & UE::Cook::IDeterminismModifiedPackageContext::GetModifiedExports()
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251030"></a>

## UE::Cook::IDeterminismModifiedPackageContext::GetPrimaryAsset

Source/Runtime/CoreUObject/Public/Cooker/CookDeterminismHelper.h, строка 101 · prototype

```
UObject * UE::Cook::IDeterminismModifiedPackageContext::GetPrimaryAsset()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251031"></a>

## UE::Cook::IDeterminismModifiedPackageContext::GetExportContext

Source/Runtime/CoreUObject/Public/Cooker/CookDeterminismHelper.h, строка 108 · prototype

```
const IDeterminismModifiedExportContext & UE::Cook::IDeterminismModifiedPackageContext::GetExportContext(UObject * Export)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251032"></a>

## UE::Cook::IDeterminismHelper::ConstructDiagnostics

Source/Runtime/CoreUObject/Public/Cooker/CookDeterminismHelper.h, строка 126 · function

```
void UE::Cook::IDeterminismHelper::ConstructDiagnostics(IDeterminismConstructDiagnosticsContext & Context)
```

AST · строки 126–128

```
127 Пустое тело функции.
```

<a id="sym-1251033"></a>

## UE::Cook::IDeterminismHelper::OnPackageModified

Source/Runtime/CoreUObject/Public/Cooker/CookDeterminismHelper.h, строка 135 · function

```
void UE::Cook::IDeterminismHelper::OnPackageModified(IDeterminismModifiedExportContext & ExportContext)
```

AST · строки 135–141

```
137 Если (ExportContext.IsModified() || ExportContext.IsPrimaryAsset())
139   Вызывает ExportContext.AppendDiagnostics()
```

<a id="sym-1251034"></a>

## UE::Cook::FCookEventContext::FCookEventContext

Source/Runtime/CoreUObject/Public/Cooker/CookEvents.h, строка 57 · function

```
UE::Cook::FCookEventContext::FCookEventContext(FObjectSaveContextData & InData)
```

AST · строки 57–60

```
58 Инициализирует — : Data(InData)
59 Пустое тело функции.
```

<a id="sym-1251035"></a>

## UE::Cook::FCookEventContext::FCookEventContext

Source/Runtime/CoreUObject/Public/Cooker/CookEvents.h, строка 61 · function

```
UE::Cook::FCookEventContext::FCookEventContext(const UE::Cook::FCookEventContext & Other)
```

AST · строки 61–64

```
62 Инициализирует — : Data(Other.Data)
63 Пустое тело функции.
```

<a id="sym-1251036"></a>

## UE::Cook::FCookEventContext::IsCooking

Source/Runtime/CoreUObject/Public/Cooker/CookEvents.h, строка 70 · prototype

```
bool UE::Cook::FCookEventContext::IsCooking() const
```

[Разбор связанной реализации](symbols-1252.md#sym-1251043)

Комментарий исходника

```
Report whether this OnCookEvent was called during a cook. Some cook events (such as
UE::Cook::PlatformCookDependencies) can also be called during editor saves of a package.
```

<a id="sym-1251037"></a>

## UE::Cook::FCookEventContext::GetCookInfo

Source/Runtime/CoreUObject/Public/Cooker/CookEvents.h, строка 75 · prototype

```
ICookInfo * UE::Cook::FCookEventContext::GetCookInfo() const
```

[Разбор связанной реализации](symbols-1252.md#sym-1251044)

Комментарий исходника

```
Return the CookInfo that provides information about the overall cook. Returns null if not cooking.
Can sometimes be null even if IsCooking is true. (TODO: Fix these cases, make it guaranteed not null.)
```

<a id="sym-1251038"></a>

## UE::Cook::FCookEventContext::GetTargetPlatform

Source/Runtime/CoreUObject/Public/Cooker/CookEvents.h, строка 81 · prototype

```
const ITargetPlatform * UE::Cook::FCookEventContext::GetTargetPlatform() const
```

[Разбор связанной реализации](symbols-1252.md#sym-1251045)

Комментарий исходника

```
Return the TargetPlatform on behalf of which the event was called on the UObject. In multiprocess cooks,
this will be the specific platform being saved; each platform will get its own call. Non-null if and only if
IsCooking().
```

<a id="sym-1251039"></a>

## UE::Cook::FCookEventContext::AddLoadBuildDependency

Source/Runtime/CoreUObject/Public/Cooker/CookEvents.h, строка 93 · prototype

```
void UE::Cook::FCookEventContext::AddLoadBuildDependency(FCookDependency CookDependency)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238941)

Комментарий исходника

```
Available during the event UE::Cook::PlatformCookDependencies, ignored in other events.

Add the given FCookDependency to the build dependencies for the package being cook-saved. Incremental cooks will
invalidate the package and recook it if the CookDependency changes. Other packages that incorporate the loaded
data of the package into their own cooked results will also be recooked if this build dependency changes.
Calling this function during editor save (rather than cook save) has another meaning. It is ignored for
FCookDependency of type other than FCookDependency::Package, but for FCookDependency::Package it identifies
a reference that propagates chunk management in the AssetRegistry, but does not cause its target to be cooked.
```

<a id="sym-1251040"></a>

## UE::Cook::FCookEventContext::AddSaveBuildDependency

Source/Runtime/CoreUObject/Public/Cooker/CookEvents.h, строка 100 · prototype

```
void UE::Cook::FCookEventContext::AddSaveBuildDependency(FCookDependency CookDependency)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238942)

Комментарий исходника

```
Available during the event UE::Cook::PlatformCookDependencies, ignored in other events.

Add the given FCookDependency to the build dependencies for the package being cook-saved. Incremental cooks will
invalidate the package and recook it if the CookDependency changes.
```

<a id="sym-1251041"></a>

## UE::Cook::FCookEventContext::AddRuntimeDependency

Source/Runtime/CoreUObject/Public/Cooker/CookEvents.h, строка 106 · prototype

```
void UE::Cook::FCookEventContext::AddRuntimeDependency(FSoftObjectPath PackageName)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238943)

Комментарий исходника

```
Available during the event UE::Cook::PlatformCookDependencies, ignored in other events.

Report that the given PackageName is a runtime dependency of the current package and needs to be cooked.
```

<a id="sym-1251042"></a>

## UE::Cook::FCookEventContext::HarvestCookRuntimeDependencies

Source/Runtime/CoreUObject/Public/Cooker/CookEvents.h, строка 112 · prototype

```
void UE::Cook::FCookEventContext::HarvestCookRuntimeDependencies(UObject * HarvestReferencesFrom)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238944)

Комментарий исходника

```
Available during the event UE::Cook::PlatformCookDependencies, ignored in other events.

Serialize an object to find all packages that it references, and AddCookRuntimeDependency for each one.
```

<a id="sym-1251043"></a>

## UE::Cook::FCookEventContext::IsCooking

Source/Runtime/CoreUObject/Public/Cooker/CookEvents.h, строка 119 · function

```
bool UE::Cook::FCookEventContext::IsCooking() const
```

Результат определяет оператор != для левого операнда Data.TargetPlatform и правого операнда nullptr.

AST · строки 119–122

```
121 Возвращает Data.TargetPlatform != nullptr
```

<a id="sym-1251044"></a>

## UE::Cook::FCookEventContext::GetCookInfo

Source/Runtime/CoreUObject/Public/Cooker/CookEvents.h, строка 124 · function

```
ICookInfo * UE::Cook::FCookEventContext::GetCookInfo() const
```

AST · строки 124–127

```
126 Возвращает Data.CookInfo
```

<a id="sym-1251045"></a>

## UE::Cook::FCookEventContext::GetTargetPlatform

Source/Runtime/CoreUObject/Public/Cooker/CookEvents.h, строка 129 · function

```
const ITargetPlatform * UE::Cook::FCookEventContext::GetTargetPlatform() const
```

AST · строки 129–132

```
131 Возвращает Data.TargetPlatform
```

<a id="sym-1251046"></a>

## UE::Cook::FCookRand::FCookRand

Source/Runtime/CoreUObject/Public/Cooker/CookRand.h, строка 54 · prototype

```
UE::Cook::FCookRand::FCookRand(int32 InSeed)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238945)

<a id="sym-1251047"></a>

## UE::Cook::FCookRand::RandomGuid

Source/Runtime/CoreUObject/Public/Cooker/CookRand.h, строка 57 · prototype

```
FGuid UE::Cook::FCookRand::RandomGuid() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238946)

<a id="sym-1251048"></a>

## UE::Cook::FCookRand::RandomStream

Source/Runtime/CoreUObject/Public/Cooker/CookRand.h, строка 58 · prototype

```
const FRandomStream & UE::Cook::FCookRand::RandomStream() const
```

[Разбор связанной реализации](symbols-1252.md#sym-1251055)

<a id="sym-1251049"></a>

## UE::Cook::FCookRand::ConstructSeed

Source/Runtime/CoreUObject/Public/Cooker/CookRand.h, строка 61 · prototype

```
int32 UE::Cook::FCookRand::ConstructSeed(FStringView String)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238948)

Комментарий исходника

```
Construct a seed to initialize a CookRand, from a StringView. Normalizes to UTF8 and LowerCase.
```

<a id="sym-1251050"></a>

## UE::Cook::FCookRand::GetThreadScope

Source/Runtime/CoreUObject/Public/Cooker/CookRand.h, строка 67 · prototype

```
TRefCountPtr<FCookRand> UE::Cook::FCookRand::GetThreadScope()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238947)

Комментарий исходника

```
Get the FCookRand that was declared in a containing scope on the current thread, or null if none has been
declared.
```

<a id="sym-1251051"></a>

## UE::Cook::FCookRandScope::FCookRandScope

Source/Runtime/CoreUObject/Public/Cooker/CookRand.h, строка 85 · prototype

```
UE::Cook::FCookRandScope::FCookRandScope(int32 Seed,ECookRandScope RandScope=ECookRandScope::Overwrite)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238949)

<a id="sym-1251052"></a>

## UE::Cook::FCookRandScope::FCookRandScope

Source/Runtime/CoreUObject/Public/Cooker/CookRand.h, строка 86 · prototype

```
UE::Cook::FCookRandScope::FCookRandScope(TRefCountPtr<FCookRand> CookRand,ECookRandScope RandScope=ECookRandScope::FindOrAdd)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238950)

<a id="sym-1251053"></a>

## UE::Cook::FCookRandScope::~FCookRandScope

Source/Runtime/CoreUObject/Public/Cooker/CookRand.h, строка 87 · prototype

```
UE::Cook::FCookRandScope::~FCookRandScope()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238951)

<a id="sym-1251054"></a>

## UE::Cook::FCookRandScope::ShouldAddNewInCurrentScope

Source/Runtime/CoreUObject/Public/Cooker/CookRand.h, строка 90 · prototype

```
bool UE::Cook::FCookRandScope::ShouldAddNewInCurrentScope(ECookRandScope RandScope)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238952)

<a id="sym-1251055"></a>

## UE::Cook::FCookRand::RandomStream

Source/Runtime/CoreUObject/Public/Cooker/CookRand.h, строка 101 · function

```
const FRandomStream & UE::Cook::FCookRand::RandomStream() const
```

Границы Ctags · строки 101–104

```
103 Возвращает RandomStreamVar
```

<a id="sym-1251056"></a>

## UE::Cook::ICookSandbox::~ICookSandbox

Source/Runtime/CoreUObject/Public/Cooker/ICookSandbox.h, строка 22 · function

```
UE::Cook::ICookSandbox::~ICookSandbox()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-1251057"></a>

## UE::Cook::ICookSandbox::GetSandboxDirectory

Source/Runtime/CoreUObject/Public/Cooker/ICookSandbox.h, строка 27 · prototype

```
const FString & UE::Cook::ICookSandbox::GetSandboxDirectory() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251058"></a>

## UE::Cook::ICookSandbox::GetGameSandboxDirectoryName

Source/Runtime/CoreUObject/Public/Cooker/ICookSandbox.h, строка 28 · prototype

```
const FString & UE::Cook::ICookSandbox::GetGameSandboxDirectoryName() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251059"></a>

## UE::Cook::ICookSandbox::ConvertToAbsolutePathForExternalAppForWrite

Source/Runtime/CoreUObject/Public/Cooker/ICookSandbox.h, строка 29 · prototype

```
FString UE::Cook::ICookSandbox::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251060"></a>

## UE::Cook::ICookSandbox::ConvertFromSandboxPath

Source/Runtime/CoreUObject/Public/Cooker/ICookSandbox.h, строка 30 · prototype

```
FString UE::Cook::ICookSandbox::ConvertFromSandboxPath(const TCHAR * Filename) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251061"></a>

## UE::Cook::ICookSandbox::GetSandboxDirectory

Source/Runtime/CoreUObject/Public/Cooker/ICookSandbox.h, строка 33 · prototype

```
FString UE::Cook::ICookSandbox::GetSandboxDirectory(const FString & PlatformName) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251062"></a>

## UE::Cook::ICookSandbox::ConvertToAbsolutePathForExternalAppForWrite

Source/Runtime/CoreUObject/Public/Cooker/ICookSandbox.h, строка 34 · prototype

```
FString UE::Cook::ICookSandbox::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename,const FString & PlatformName) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251063"></a>

## UE::Cook::ICookSandbox::ConvertFromSandboxPathInPlatformRoot

Source/Runtime/CoreUObject/Public/Cooker/ICookSandbox.h, строка 36 · prototype

```
FString UE::Cook::ICookSandbox::ConvertFromSandboxPathInPlatformRoot(const TCHAR * Filename,FStringView PlatformSandboxRootDir) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251064"></a>

## UE::Cook::ICookSandbox::ConvertToFullSandboxPath

Source/Runtime/CoreUObject/Public/Cooker/ICookSandbox.h, строка 40 · prototype

```
FString UE::Cook::ICookSandbox::ConvertToFullSandboxPath(const FString & FileName,bool bForWrite) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251065"></a>

## UE::Cook::ICookSandbox::ConvertToFullPlatformSandboxPath

Source/Runtime/CoreUObject/Public/Cooker/ICookSandbox.h, строка 41 · prototype

```
FString UE::Cook::ICookSandbox::ConvertToFullPlatformSandboxPath(const FString & FileName,bool bForWrite,const FString & PlatformName) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251066"></a>

## UE::Cook::ICookSandbox::ConvertToFullSandboxPathInPlatformRoot

Source/Runtime/CoreUObject/Public/Cooker/ICookSandbox.h, строка 43 · prototype

```
FString UE::Cook::ICookSandbox::ConvertToFullSandboxPathInPlatformRoot(const FString & FileName,bool bForWrite,FStringView PlatformSandboxRootdir) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251067"></a>

## UE::Cook::ICookSandbox::TryConvertUncookedFilenameToCookedRemappedPluginFilename

Source/Runtime/CoreUObject/Public/Cooker/ICookSandbox.h, строка 46 · prototype

```
bool UE::Cook::ICookSandbox::TryConvertUncookedFilenameToCookedRemappedPluginFilename(FStringView FileName,FString & OutCookedFileName,FStringView PlatformSandboxRootdir=FStringView ()) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251068"></a>

## UE::Cook::ICookSandbox::FillContext

Source/Runtime/CoreUObject/Public/Cooker/ICookSandbox.h, строка 49 · prototype

```
void UE::Cook::ICookSandbox::FillContext(FCookSandboxConvertCookedPathToPackageNameContext & Context) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251069"></a>

## UE::Cook::ICookSandbox::ConvertCookedPathToUncookedPath

Source/Runtime/CoreUObject/Public/Cooker/ICookSandbox.h, строка 50 · prototype

```
FString & UE::Cook::ICookSandbox::ConvertCookedPathToUncookedPath(FStringView CookedPath,FCookSandboxConvertCookedPathToPackageNameContext & Context) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251070"></a>

## UE::Cook::ICookSandbox::ConvertCookedPathToPackageName

Source/Runtime/CoreUObject/Public/Cooker/ICookSandbox.h, строка 52 · prototype

```
FName UE::Cook::ICookSandbox::ConvertCookedPathToPackageName(FStringView CookedPath,FCookSandboxConvertCookedPathToPackageNameContext & Context) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251071"></a>

## UE::Cook::ICookSandbox::ConvertPackageNameToCookedPath

Source/Runtime/CoreUObject/Public/Cooker/ICookSandbox.h, строка 54 · prototype

```
FString UE::Cook::ICookSandbox::ConvertPackageNameToCookedPath(FStringView PackageName,FCookSandboxConvertCookedPathToPackageNameContext & Context) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251072"></a>

## UE::Cook::FWorkerId::FWorkerId

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 38 · function

```
UE::Cook::FWorkerId::FWorkerId()
```

Выполняет присваивание Id из InvalidId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в Id значение InvalidId
```

<a id="sym-1251073"></a>

## UE::Cook::FWorkerId::Invalid

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 39 · function

```
FWorkerId UE::Cook::FWorkerId::Invalid()
```

Возвращает результат FWorkerId с аргументами InvalidId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает FWorkerId(InvalidId)
```

<a id="sym-1251074"></a>

## UE::Cook::FWorkerId::Local

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 40 · function

```
FWorkerId UE::Cook::FWorkerId::Local()
```

Возвращает результат FWorkerId с аргументами LocalId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает FWorkerId(LocalId)
```

<a id="sym-1251075"></a>

## UE::Cook::FWorkerId::FromRemoteIndex

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 41 · function

```
FWorkerId UE::Cook::FWorkerId::FromRemoteIndex(uint8 Index)
```

AST · строки 41–41

```
41 Вызывает check(Index < InvalidId - 1U)
41 Возвращает FWorkerId(Index + 1U)
```

<a id="sym-1251076"></a>

## UE::Cook::FWorkerId::FromLocalOrRemoteIndex

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 42 · function

```
FWorkerId UE::Cook::FWorkerId::FromLocalOrRemoteIndex(uint8 Index)
```

AST · строки 42–42

```
42 Вызывает check(Index < InvalidId)
42 Возвращает FWorkerId(Index)
```

<a id="sym-1251077"></a>

## UE::Cook::FWorkerId::GetMaxCookWorkerCount

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 43 · function

```
int32 UE::Cook::FWorkerId::GetMaxCookWorkerCount()
```

AST · строки 43–43

```
43 Возвращает static_cast<int32>(InvalidId - 1)
```

<a id="sym-1251078"></a>

## UE::Cook::FWorkerId::IsValid

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 45 · function

```
bool UE::Cook::FWorkerId::IsValid() const
```

Результат определяет оператор != для левого операнда Id и правого операнда InvalidId.

AST · строки 45–45

```
45 Возвращает Id != InvalidId
```

<a id="sym-1251079"></a>

## UE::Cook::FWorkerId::IsInvalid

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 46 · function

```
bool UE::Cook::FWorkerId::IsInvalid() const
```

Результат определяет оператор == для левого операнда Id и правого операнда InvalidId.

AST · строки 46–46

```
46 Возвращает Id == InvalidId
```

<a id="sym-1251080"></a>

## UE::Cook::FWorkerId::IsLocal

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 47 · function

```
bool UE::Cook::FWorkerId::IsLocal() const
```

Результат определяет оператор == для левого операнда Id и правого операнда LocalId.

AST · строки 47–47

```
47 Возвращает Id == LocalId
```

<a id="sym-1251081"></a>

## UE::Cook::FWorkerId::IsRemote

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 48 · function

```
bool UE::Cook::FWorkerId::IsRemote() const
```

AST · строки 48–48

```
48 Возвращает Id != InvalidId && Id != LocalId
```

<a id="sym-1251082"></a>

## UE::Cook::FWorkerId::GetRemoteIndex

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 49 · function

```
uint8 UE::Cook::FWorkerId::GetRemoteIndex() const
```

AST · строки 49–49

```
49 Вызывает check(IsRemote())
49 Возвращает Id - 1U
```

<a id="sym-1251083"></a>

## UE::Cook::FWorkerId::GetMultiprocessId

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 50 · function

```
uint8 UE::Cook::FWorkerId::GetMultiprocessId() const
```

AST · строки 50–50

```
50 Вызывает check(IsValid())
50 Возвращает Id
```

<a id="sym-1251084"></a>

## UE::Cook::FWorkerId::operator ==

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 51 · function

```
bool UE::Cook::FWorkerId::operator ==(const FWorkerId & Other) const
```

Результат определяет оператор == для левого операнда Id и правого операнда Other.Id.

AST · строки 51–51

```
51 Возвращает Id == Other.Id
```

<a id="sym-1251085"></a>

## UE::Cook::FWorkerId::operator !=

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 52 · function

```
bool UE::Cook::FWorkerId::operator !=(const FWorkerId & Other) const
```

Результат определяет оператор != для левого операнда Id и правого операнда Other.Id.

AST · строки 52–52

```
52 Возвращает Id != Other.Id
```

<a id="sym-1251086"></a>

## UE::Cook::FWorkerId::operator <

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 53 · function

```
bool UE::Cook::FWorkerId::operator <(const FWorkerId & Other) const
```

Результат определяет оператор < для левого операнда Id и правого операнда Other.Id.

AST · строки 53–53

```
53 Возвращает Id < Other.Id
```

<a id="sym-1251087"></a>

## UE::Cook::GetTypeHash

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 54 · function

```
int32 UE::Cook::GetTypeHash(const FWorkerId & WorkerId)
```

AST · строки 54–54

```
54 Возвращает WorkerId.Id
```

<a id="sym-1251088"></a>

## UE::Cook::FWorkerId::ToString

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 56 · prototype

```
FString UE::Cook::FWorkerId::ToString()
```

[Разбор связанной реализации](symbols-1252.md#sym-1251152)

<a id="sym-1251089"></a>

## UE::Cook::FWorkerId::FWorkerId

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 59 · function

```
UE::Cook::FWorkerId::FWorkerId(uint8 InId)
```

AST · строки 59–59

```
59 Инициализирует — : Id(InId)
59 Пустое тело функции.
```

<a id="sym-1251090"></a>

## UE::Cook::FMPCollectorClientTickContext::GetPlatforms

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 71 · function

```
TConstArrayView<const ITargetPlatform * > UE::Cook::FMPCollectorClientTickContext::GetPlatforms() const
```

AST · строки 71–71

```
71 Возвращает Platforms
```

<a id="sym-1251091"></a>

## UE::Cook::FMPCollectorClientTickContext::IsFlush

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 72 · function

```
bool UE::Cook::FMPCollectorClientTickContext::IsFlush() const
```

AST · строки 72–72

```
72 Возвращает bFlush
```

<a id="sym-1251092"></a>

## UE::Cook::FMPCollectorClientTickContext::AddMessage

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 74 · prototype

```
void UE::Cook::FMPCollectorClientTickContext::AddMessage(FCbObject Object)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238955)

<a id="sym-1251093"></a>

## UE::Cook::FMPCollectorClientTickContext::PlatformToInt

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 76 · prototype

```
uint8 UE::Cook::FMPCollectorClientTickContext::PlatformToInt(const ITargetPlatform * Platform) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238956)

<a id="sym-1251094"></a>

## UE::Cook::FMPCollectorClientTickContext::IntToPlatform

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 77 · prototype

```
const ITargetPlatform * UE::Cook::FMPCollectorClientTickContext::IntToPlatform(uint8 PlatformAsInt) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238957)

<a id="sym-1251095"></a>

## UE::Cook::FMPCollectorServerTickContext::FMPCollectorServerTickContext

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 96 · function

```
UE::Cook::FMPCollectorServerTickContext::FMPCollectorServerTickContext(EServerEventType InEventType)
```

AST · строки 96–96

```
96 Инициализирует — : EventType(InEventType)
96 Вызывает check(InEventType < EServerEventType::Count)
```

<a id="sym-1251096"></a>

## UE::Cook::FMPCollectorServerTickContext::GetPlatforms

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 98 · function

```
TConstArrayView<const ITargetPlatform * > UE::Cook::FMPCollectorServerTickContext::GetPlatforms() const
```

AST · строки 98–98

```
98 Возвращает Platforms
```

<a id="sym-1251097"></a>

## UE::Cook::FMPCollectorServerTickContext::AddMessage

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 100 · prototype

```
void UE::Cook::FMPCollectorServerTickContext::AddMessage(FCbObject Object)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238958)

<a id="sym-1251098"></a>

## UE::Cook::FMPCollectorServerTickContext::PlatformToInt

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 102 · prototype

```
uint8 UE::Cook::FMPCollectorServerTickContext::PlatformToInt(const ITargetPlatform * Platform) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238959)

<a id="sym-1251099"></a>

## UE::Cook::FMPCollectorServerTickContext::IntToPlatform

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 103 · prototype

```
const ITargetPlatform * UE::Cook::FMPCollectorServerTickContext::IntToPlatform(uint8 PlatformAsInt) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238960)

<a id="sym-1251100"></a>

## UE::Cook::FMPCollectorServerTickContext::GetEventType

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 105 · function

```
EServerEventType UE::Cook::FMPCollectorServerTickContext::GetEventType() const
```

AST · строки 105–105

```
105 Возвращает EventType
```

<a id="sym-1251101"></a>

## UE::Cook::FMPCollectorClientTickPackageContext::GetPlatforms

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 124 · function

```
TConstArrayView<const ITargetPlatform * > UE::Cook::FMPCollectorClientTickPackageContext::GetPlatforms() const
```

AST · строки 124–124

```
124 Возвращает Platforms
```

<a id="sym-1251102"></a>

## UE::Cook::FMPCollectorClientTickPackageContext::GetPlatformDatas

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 125 · function

```
TConstArrayView<FPlatformData> UE::Cook::FMPCollectorClientTickPackageContext::GetPlatformDatas() const
```

AST · строки 125–125

```
125 Возвращает PlatformDatas
```

<a id="sym-1251103"></a>

## UE::Cook::FMPCollectorClientTickPackageContext::GetPackageName

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 126 · function

```
FName UE::Cook::FMPCollectorClientTickPackageContext::GetPackageName() const
```

AST · строки 126–126

```
126 Возвращает PackageName
```

<a id="sym-1251104"></a>

## UE::Cook::FMPCollectorClientTickPackageContext::AddMessage

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 128 · prototype

```
void UE::Cook::FMPCollectorClientTickPackageContext::AddMessage(FCbObject Object)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238961)

<a id="sym-1251105"></a>

## UE::Cook::FMPCollectorClientTickPackageContext::AddAsyncMessage

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 129 · prototype

```
void UE::Cook::FMPCollectorClientTickPackageContext::AddAsyncMessage(TFuture<FCbObject> && ObjectFuture)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238962)

<a id="sym-1251106"></a>

## UE::Cook::FMPCollectorClientTickPackageContext::AddPlatformMessage

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 130 · prototype

```
void UE::Cook::FMPCollectorClientTickPackageContext::AddPlatformMessage(const ITargetPlatform * Platform,FCbObject Object)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238963)

<a id="sym-1251107"></a>

## UE::Cook::FMPCollectorClientTickPackageContext::AddAsyncPlatformMessage

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 131 · prototype

```
void UE::Cook::FMPCollectorClientTickPackageContext::AddAsyncPlatformMessage(const ITargetPlatform * Platform,TFuture<FCbObject> && ObjectFuture)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238964)

<a id="sym-1251108"></a>

## UE::Cook::FMPCollectorClientTickPackageContext::PlatformToInt

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 133 · prototype

```
uint8 UE::Cook::FMPCollectorClientTickPackageContext::PlatformToInt(const ITargetPlatform * Platform) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238965)

<a id="sym-1251109"></a>

## UE::Cook::FMPCollectorClientTickPackageContext::IntToPlatform

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 134 · prototype

```
const ITargetPlatform * UE::Cook::FMPCollectorClientTickPackageContext::IntToPlatform(uint8 PlatformAsInt) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238966)

<a id="sym-1251110"></a>

## UE::Cook::FMPCollectorServerTickPackageContext::GetPackageName

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 154 · function

```
FName UE::Cook::FMPCollectorServerTickPackageContext::GetPackageName() const
```

AST · строки 154–154

```
154 Возвращает PackageName
```

<a id="sym-1251111"></a>

## UE::Cook::FMPCollectorServerTickPackageContext::AddMessage

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 156 · prototype

```
void UE::Cook::FMPCollectorServerTickPackageContext::AddMessage(FCbObject Object)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238967)

<a id="sym-1251112"></a>

## UE::Cook::FMPCollectorServerTickPackageContext::PlatformToInt

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 158 · prototype

```
uint8 UE::Cook::FMPCollectorServerTickPackageContext::PlatformToInt(const ITargetPlatform * Platform) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238968)

<a id="sym-1251113"></a>

## UE::Cook::FMPCollectorServerTickPackageContext::IntToPlatform

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 159 · prototype

```
const ITargetPlatform * UE::Cook::FMPCollectorServerTickPackageContext::IntToPlatform(uint8 PlatformAsInt) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238969)

<a id="sym-1251114"></a>

## UE::Cook::FMPCollectorClientMessageContext::GetPlatforms

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 173 · function

```
TConstArrayView<const ITargetPlatform * > UE::Cook::FMPCollectorClientMessageContext::GetPlatforms()
```

AST · строки 173–173

```
173 Возвращает Platforms
```

<a id="sym-1251115"></a>

## UE::Cook::FMPCollectorClientMessageContext::GetPackageName

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 175 · function

```
FName UE::Cook::FMPCollectorClientMessageContext::GetPackageName() const
```

AST · строки 175–175

```
175 Возвращает PackageName
```

<a id="sym-1251116"></a>

## UE::Cook::FMPCollectorClientMessageContext::PlatformToInt

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 177 · prototype

```
uint8 UE::Cook::FMPCollectorClientMessageContext::PlatformToInt(const ITargetPlatform * Platform) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238970)

<a id="sym-1251117"></a>

## UE::Cook::FMPCollectorClientMessageContext::IntToPlatform

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 178 · prototype

```
const ITargetPlatform * UE::Cook::FMPCollectorClientMessageContext::IntToPlatform(uint8 PlatformAsInt) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238971)

<a id="sym-1251118"></a>

## UE::Cook::FMPCollectorServerMessageContext::GetPlatforms

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 190 · function

```
TConstArrayView<const ITargetPlatform * > UE::Cook::FMPCollectorServerMessageContext::GetPlatforms()
```

AST · строки 190–190

```
190 Возвращает Platforms
```

<a id="sym-1251119"></a>

## UE::Cook::FMPCollectorServerMessageContext::PlatformToInt

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 192 · prototype

```
uint8 UE::Cook::FMPCollectorServerMessageContext::PlatformToInt(const ITargetPlatform * Platform) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238972)

<a id="sym-1251120"></a>

## UE::Cook::FMPCollectorServerMessageContext::IntToPlatform

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 193 · prototype

```
const ITargetPlatform * UE::Cook::FMPCollectorServerMessageContext::IntToPlatform(uint8 PlatformAsInt) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238973)

<a id="sym-1251121"></a>

## UE::Cook::FMPCollectorServerMessageContext::GetWorkerId

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 194 · function

```
FWorkerId UE::Cook::FMPCollectorServerMessageContext::GetWorkerId() const
```

AST · строки 194–194

```
194 Возвращает WorkerId
```

<a id="sym-1251122"></a>

## UE::Cook::FMPCollectorServerMessageContext::GetProfileId

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 195 · function

```
int32 UE::Cook::FMPCollectorServerMessageContext::GetProfileId() const
```

AST · строки 195–195

```
195 Возвращает ProfileId
```

<a id="sym-1251123"></a>

## UE::Cook::FMPCollectorServerMessageContext::GetCookWorkerServer

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 196 · function

```
FCookWorkerServer * UE::Cook::FMPCollectorServerMessageContext::GetCookWorkerServer()
```

AST · строки 196–196

```
196 Возвращает Server
```

<a id="sym-1251124"></a>

## UE::Cook::FMPCollectorServerMessageContext::HasPackageName

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 198 · function

```
bool UE::Cook::FMPCollectorServerMessageContext::HasPackageName() const
```

AST · строки 198–198

```
198 Возвращает !PackageName.IsNone()
```

<a id="sym-1251125"></a>

## UE::Cook::FMPCollectorServerMessageContext::GetPackageName

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 199 · function

```
FName UE::Cook::FMPCollectorServerMessageContext::GetPackageName() const
```

AST · строки 199–199

```
199 Возвращает PackageName
```

<a id="sym-1251126"></a>

## UE::Cook::FMPCollectorServerMessageContext::HasTargetPlatform

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 200 · function

```
bool UE::Cook::FMPCollectorServerMessageContext::HasTargetPlatform() const
```

Результат определяет оператор != для левого операнда TargetPlatform и правого операнда nullptr.

AST · строки 200–200

```
200 Возвращает TargetPlatform != nullptr
```

<a id="sym-1251127"></a>

## UE::Cook::FMPCollectorServerMessageContext::GetTargetPlatform

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 201 · function

```
const ITargetPlatform * UE::Cook::FMPCollectorServerMessageContext::GetTargetPlatform() const
```

AST · строки 201–201

```
201 Возвращает TargetPlatform
```

<a id="sym-1251128"></a>

## UE::Cook::IMPCollector::~IMPCollector

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 221 · prototype

```
UE::Cook::IMPCollector::~IMPCollector()
```

Явное объявление · строки 221–221

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1251129"></a>

## UE::Cook::IMPCollector::GetMessageType

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 227 · prototype

```
FGuid UE::Cook::IMPCollector::GetMessageType() const
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251130"></a>

## UE::Cook::IMPCollector::GetDebugName

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 229 · prototype

```
const TCHAR * UE::Cook::IMPCollector::GetDebugName() const
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251131"></a>

## UE::Cook::IMPCollector::ServerTick

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 236 · function

```
void UE::Cook::IMPCollector::ServerTick(FMPCollectorServerTickContext & Context)
```

AST · строки 236–236

```
236 Пустое тело функции.
```

<a id="sym-1251132"></a>

## UE::Cook::IMPCollector::ClientTick

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 241 · function

```
void UE::Cook::IMPCollector::ClientTick(FMPCollectorClientTickContext & Context)
```

AST · строки 241–241

```
241 Пустое тело функции.
```

<a id="sym-1251133"></a>

## UE::Cook::IMPCollector::ServerTickPackage

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 247 · function

```
void UE::Cook::IMPCollector::ServerTickPackage(FMPCollectorServerTickPackageContext & Context)
```

AST · строки 247–247

```
247 Пустое тело функции.
```

<a id="sym-1251134"></a>

## UE::Cook::IMPCollector::ClientTickPackage

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 254 · function

```
void UE::Cook::IMPCollector::ClientTickPackage(FMPCollectorClientTickPackageContext & Context)
```

AST · строки 254–254

```
254 Пустое тело функции.
```

<a id="sym-1251135"></a>

## UE::Cook::IMPCollector::ClientReceiveMessage

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 256 · function

```
void UE::Cook::IMPCollector::ClientReceiveMessage(FMPCollectorClientMessageContext & Context,FCbObjectView Message)
```

AST · строки 256–256

```
256 Пустое тело функции.
```

<a id="sym-1251136"></a>

## UE::Cook::IMPCollector::ServerReceiveMessage

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 258 · function

```
void UE::Cook::IMPCollector::ServerReceiveMessage(FMPCollectorServerMessageContext & Context,FCbObjectView Message)
```

AST · строки 258–258

```
258 Пустое тело функции.
```

<a id="sym-1251137"></a>

## UE::Cook::IMPCollectorMessage::~IMPCollectorMessage

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 266 · prototype

```
UE::Cook::IMPCollectorMessage::~IMPCollectorMessage()
```

Явное объявление · строки 266–266

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1251138"></a>

## UE::Cook::IMPCollectorMessage::Write

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 269 · prototype

```
void UE::Cook::IMPCollectorMessage::Write(FCbWriter & Writer) const
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251139"></a>

## UE::Cook::IMPCollectorMessage::TryRead

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 271 · prototype

```
bool UE::Cook::IMPCollectorMessage::TryRead(FCbObjectView Object)
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251140"></a>

## UE::Cook::IMPCollectorMessage::GetMessageType

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 273 · prototype

```
FGuid UE::Cook::IMPCollectorMessage::GetMessageType() const
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251141"></a>

## UE::Cook::IMPCollectorMessage::GetDebugName

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 275 · prototype

```
const TCHAR * UE::Cook::IMPCollectorMessage::GetDebugName() const
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251142"></a>

## UE::Cook::IMPCollectorForMessage::ClientReceiveMessage

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 284 · function

```
void UE::Cook::IMPCollectorForMessage::ClientReceiveMessage(FMPCollectorClientMessageContext & Context,bool bReadSuccessful,MessageType && Message)
```

AST · строки 284–285

```
285 Пустое тело функции.
```

<a id="sym-1251143"></a>

## UE::Cook::IMPCollectorForMessage::ServerReceiveMessage

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 286 · function

```
void UE::Cook::IMPCollectorForMessage::ServerReceiveMessage(FMPCollectorServerMessageContext & Context,bool bReadSuccessful,MessageType && Message)
```

AST · строки 286–287

```
287 Пустое тело функции.
```

<a id="sym-1251144"></a>

## UE::Cook::IMPCollectorForMessage::GetMessageType

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 289 · function

```
FGuid UE::Cook::IMPCollectorForMessage::GetMessageType() const
```

AST · строки 289–292

```
291 Возвращает MessageType().GetMessageType()
```

<a id="sym-1251145"></a>

## UE::Cook::IMPCollectorForMessage::GetDebugName

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 294 · function

```
const TCHAR * UE::Cook::IMPCollectorForMessage::GetDebugName() const
```

AST · строки 294–297

```
296 Возвращает MessageType().GetDebugName()
```

<a id="sym-1251146"></a>

## UE::Cook::IMPCollectorForMessage::ClientReceiveMessage

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 299 · function

```
void UE::Cook::IMPCollectorForMessage::ClientReceiveMessage(FMPCollectorClientMessageContext & Context,FCbObjectView Message)
```

AST · строки 299–304

```
301 Объявляет — MessageType CBMessage;
302 Объявляет — bool bReadSuccessful = CBMessage.TryRead(Message);
303 Вызывает ClientReceiveMessage(Context, bReadSuccessful, MoveTemp(CBMessage))
```

<a id="sym-1251147"></a>

## UE::Cook::IMPCollectorForMessage::ServerReceiveMessage

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 306 · function

```
void UE::Cook::IMPCollectorForMessage::ServerReceiveMessage(FMPCollectorServerMessageContext & Context,FCbObjectView Message)
```

AST · строки 306–311

```
308 Объявляет — MessageType CBMessage;
309 Объявляет — bool bReadSuccessful = CBMessage.TryRead(Message);
310 Вызывает ServerReceiveMessage(Context, bReadSuccessful, MoveTemp(CBMessage))
```

<a id="sym-1251148"></a>

## UE::Cook::TMPCollectorClientMessageCallback::TMPCollectorClientMessageCallback

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 322 · function

```
UE::Cook::TMPCollectorClientMessageCallback::TMPCollectorClientMessageCallback(TUniqueFunction<void (FMPCollectorClientMessageContext & Context,bool bReadSuccessful,MessageType && Message)> && InCallback)
```

AST · строки 322–327

```
324 Инициализирует — : Callback(MoveTemp(InCallback))
326 Вызывает check(Callback)
```

<a id="sym-1251149"></a>

## UE::Cook::TMPCollectorClientMessageCallback::ClientReceiveMessage

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 329 · function

```
void UE::Cook::TMPCollectorClientMessageCallback::ClientReceiveMessage(FMPCollectorClientMessageContext & Context,bool bReadSuccessful,MessageType && Message)
```

AST · строки 329–333

```
332 Вызывает Callback(Context, bReadSuccessful, MoveTemp(Message))
```

<a id="sym-1251150"></a>

## UE::Cook::TMPCollectorServerMessageCallback::TMPCollectorServerMessageCallback

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 347 · function

```
UE::Cook::TMPCollectorServerMessageCallback::TMPCollectorServerMessageCallback(TUniqueFunction<void (FMPCollectorServerMessageContext & Context,bool bReadSuccessful,MessageType && Message)> && InCallback)
```

AST · строки 347–352

```
349 Инициализирует — : Callback(MoveTemp(InCallback))
351 Вызывает check(Callback)
```

<a id="sym-1251151"></a>

## UE::Cook::TMPCollectorServerMessageCallback::ServerReceiveMessage

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 354 · function

```
void UE::Cook::TMPCollectorServerMessageCallback::ServerReceiveMessage(FMPCollectorServerMessageContext & Context,bool bReadSuccessful,MessageType && Message)
```

AST · строки 354–358

```
357 Вызывает Callback(Context, bReadSuccessful, MoveTemp(Message))
```

<a id="sym-1251152"></a>

## UE::Cook::FWorkerId::ToString

Source/Runtime/CoreUObject/Public/Cooker/MPCollector.h, строка 364 · function

```
FString UE::Cook::FWorkerId::ToString()
```

AST · строки 364–368

```
366 Возвращает IsInvalid() ? TEXT("<Invalid>") : (IsLocal() ? TEXT("Local") : FString::Printf(TEXT("CookWorker %u"), static_cast<uint32>(GetRemoteIndex())))
```

<a id="sym-1251153"></a>

## FInstancedPropertyPath::FPropertyLink::FPropertyLink

Source/Runtime/CoreUObject/Public/InstancedReferenceSubobjectHelper.h, строка 20 · function

```
FInstancedPropertyPath::FPropertyLink::FPropertyLink(const FProperty * Property,int32 ArrayIndexIn,bool bIsMapValueIn)
```

AST · строки 20–22

```
21 Инициализирует — : PropertyPtr(Property), ArrayIndex(ArrayIndexIn), bIsMapValue(bIsMapValueIn)
22 Пустое тело функции.
```

<a id="sym-1251154"></a>

## FInstancedPropertyPath::FInstancedPropertyPath

Source/Runtime/CoreUObject/Public/InstancedReferenceSubobjectHelper.h, строка 31 · function

```
FInstancedPropertyPath::FInstancedPropertyPath(FProperty * RootProperty,int32 ArrayIndex=INDEX_NONE,bool bIsMapValue=false)
```

Передаёт управление Push с аргументами RootProperty, ArrayIndex, bIsMapValue. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Push(RootProperty, ArrayIndex, bIsMapValue)
```

<a id="sym-1251155"></a>

## FInstancedPropertyPath::Push

Source/Runtime/CoreUObject/Public/InstancedReferenceSubobjectHelper.h, строка 37 · function

```
void FInstancedPropertyPath::Push(const FProperty * Property,int32 ArrayIndex=INDEX_NONE,bool bIsMapValue=false)
```

AST · строки 37–40

```
39 Вызывает PropertyChain.Add(FPropertyLink(Property, ArrayIndex, bIsMapValue))
```

<a id="sym-1251156"></a>

## FInstancedPropertyPath::Pop

Source/Runtime/CoreUObject/Public/InstancedReferenceSubobjectHelper.h, строка 43 · function

```
void FInstancedPropertyPath::Pop()
```

AST · строки 43–46

```
45 Вызывает PropertyChain.RemoveAt(PropertyChain.Num() - 1)
```

<a id="sym-1251157"></a>

## FInstancedPropertyPath::Head

Source/Runtime/CoreUObject/Public/InstancedReferenceSubobjectHelper.h, строка 49 · function

```
const FProperty * FInstancedPropertyPath::Head() const
```

AST · строки 49–52

```
51 Возвращает PropertyChain.Last().PropertyPtr
```

<a id="sym-1251158"></a>

## FInstancedPropertyPath::Resolve

Source/Runtime/CoreUObject/Public/InstancedReferenceSubobjectHelper.h, строка 55 · prototype

```
UObject * FInstancedPropertyPath::Resolve(const UObject * Container) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238974)

Комментарий исходника

```
--------------------------------------------------------------------------
```

<a id="sym-1251159"></a>

## FInstancedSubObjRef::FInstancedSubObjRef

Source/Runtime/CoreUObject/Public/InstancedReferenceSubobjectHelper.h, строка 70 · function

```
FInstancedSubObjRef::FInstancedSubObjRef(UObject * SubObj,const FInstancedPropertyPath & PropertyPathIn)
```

AST · строки 70–73

```
71 Инициализирует — : SubObjInstance(SubObj) , PropertyPath(PropertyPathIn)
73 Пустое тело функции.
```

<a id="sym-1251160"></a>

## FInstancedSubObjRef::operator UObject*

Source/Runtime/CoreUObject/Public/InstancedReferenceSubobjectHelper.h, строка 76 · function

```
FInstancedSubObjRef::operator UObject*() const
```

Границы Ctags · строки 76–79

```
78 Возвращает SubObjInstance
```

<a id="sym-1251161"></a>

## FInstancedSubObjRef::operator ->

Source/Runtime/CoreUObject/Public/InstancedReferenceSubobjectHelper.h, строка 82 · function

```
UObject * FInstancedSubObjRef::operator ->() const
```

AST · строки 82–85

```
84 Возвращает SubObjInstance
```

<a id="sym-1251162"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/InstancedReferenceSubobjectHelper.h, строка 88 · function

```
uint32 GetTypeHash(const FInstancedSubObjRef & SubObjRef)
```

AST · строки 88–91

```
90 Возвращает GetTypeHash((UObject*)SubObjRef)
```

<a id="sym-1251163"></a>

## FFindInstancedReferenceSubobjectHelper::GetInstancedSubObjects

Source/Runtime/CoreUObject/Public/InstancedReferenceSubobjectHelper.h, строка 106 · function

```
void FFindInstancedReferenceSubobjectHelper::GetInstancedSubObjects(const UObject * Container,T & OutObjects)
```

AST · строки 106–118

```
108 Объявляет — const UClass* ContainerClass = Container->GetClass();
109 Цикл — for (FProperty* Prop = ContainerClass->RefLink; Prop; Prop = Prop->NextRef)
111   Цикл — for (int32 ArrayIdx = 0; ArrayIdx < Prop->ArrayDim; ++ArrayIdx)
113     Объявляет — FInstancedPropertyPath RootPropertyPath(Prop, ArrayIdx);
114     Объявляет — const uint8* ValuePtr = Prop->ContainerPtrToValuePtr<uint8>(Container, ArrayIdx);
115     Вызывает ForEachInstancedSubObject<const void*>(RootPropertyPath, ValuePtr, [&OutObjects](const FInstancedSubObjRef& Ref, const void*){ OutObjects.Add(Ref); })
```

<a id="sym-1251164"></a>

## FFindInstancedReferenceSubobjectHelper::GetInstancedSubObjects::__anonacca2a290102

Source/Runtime/CoreUObject/Public/InstancedReferenceSubobjectHelper.h, строка 115 · function

```
FFindInstancedReferenceSubobjectHelper::GetInstancedSubObjects::__anonacca2a290102(const FInstancedSubObjRef& Ref, const void*)
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — [&OutObjects]
115 Вызывает OutObjects.Add(Ref)
```

<a id="sym-1251165"></a>

## FFindInstancedReferenceSubobjectHelper::GetInstancedSubObjectsRecursive

Source/Runtime/CoreUObject/Public/InstancedReferenceSubobjectHelper.h, строка 122 · function

```
void FFindInstancedReferenceSubobjectHelper::GetInstancedSubObjectsRecursive(const UObject * Container,T & OutObjects)
```

AST · строки 122–141

```
124 Объявляет — const UClass* ContainerClass = Container->GetClass();
125 Цикл — for (FProperty* Prop = ContainerClass->RefLink; Prop; Prop = Prop->NextRef)
127   Цикл — for (int32 ArrayIdx = 0; ArrayIdx < Prop->ArrayDim; ++ArrayIdx)
129     Объявляет — FInstancedPropertyPath RootPropertyPath(Prop, ArrayIdx);
130     Объявляет — const uint8* ValuePtr = Prop->ContainerPtrToValuePtr<uint8>(Container, ArrayIdx);
131     Вызывает ForEachInstancedSubObject<const void*>(RootPropertyPath, ValuePtr, [&OutObjects](const FInstancedSubObjRef& Ref, const void*) { if (!OutObjects.Contains(Ref)) { OutObjects.Add(Ref); GetInstancedSubObjectsRecursive(Ref.SubObjInstance, OutObjects); } })
```

<a id="sym-1251166"></a>

## FFindInstancedReferenceSubobjectHelper::GetInstancedSubObjectsRecursive::__anonacca2a290202

Source/Runtime/CoreUObject/Public/InstancedReferenceSubobjectHelper.h, строка 132 · function

```
FFindInstancedReferenceSubobjectHelper::GetInstancedSubObjectsRecursive::__anonacca2a290202(const FInstancedSubObjRef& Ref, const void*)
```

Лямбда AST · строки 132–138

```
131 Захват лямбды — [&OutObjects]
133 Если (!OutObjects.Contains(Ref))
135   Вызывает OutObjects.Add(Ref)
136   Вызывает GetInstancedSubObjectsRecursive(Ref.SubObjInstance, OutObjects)
```

<a id="sym-1251167"></a>

## FFindInstancedReferenceSubobjectHelper::Duplicate

Source/Runtime/CoreUObject/Public/InstancedReferenceSubobjectHelper.h, строка 144 · prototype

```
void FFindInstancedReferenceSubobjectHelper::Duplicate(UObject * OldObject,UObject * NewObject,TMap<UObject *,UObject * > & ReferenceReplacementMap,TArray<UObject * > & DuplicatedObjects,TMap<UObject *,UObject * > * OptionalMappings)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238980)

<a id="sym-1251168"></a>

## FFindInstancedReferenceSubobjectHelper::ForEachInstancedSubObject

Source/Runtime/CoreUObject/Public/InstancedReferenceSubobjectHelper.h, строка 153 · prototype

```
void FFindInstancedReferenceSubobjectHelper::ForEachInstancedSubObject(FInstancedPropertyPath & PropertyPath,T ContainerAddress,TFunctionRef<void (const FInstancedSubObjRef & Ref,T PropertyValueAddress)> ObjRefFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1251169"></a>

## IPackageLocalizationCache::~IPackageLocalizationCache

Source/Runtime/CoreUObject/Public/Internationalization/IPackageLocalizationCache.h, строка 11 · prototype

```
IPackageLocalizationCache::~IPackageLocalizationCache()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1251170"></a>

## IPackageLocalizationCache::InvalidateRootSourcePath

Source/Runtime/CoreUObject/Public/Internationalization/IPackageLocalizationCache.h, строка 17 · prototype

```
void IPackageLocalizationCache::InvalidateRootSourcePath(const FString & InRootPath)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251171"></a>

## IPackageLocalizationCache::ConditionalUpdateCache

Source/Runtime/CoreUObject/Public/Internationalization/IPackageLocalizationCache.h, строка 22 · prototype

```
void IPackageLocalizationCache::ConditionalUpdateCache()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251172"></a>

## IPackageLocalizationCache::FindLocalizedPackageName

Source/Runtime/CoreUObject/Public/Internationalization/IPackageLocalizationCache.h, строка 31 · prototype

```
FName IPackageLocalizationCache::FindLocalizedPackageName(const FName InSourcePackageName)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251173"></a>

## IPackageLocalizationCache::FindLocalizedPackageNameForCulture

Source/Runtime/CoreUObject/Public/Internationalization/IPackageLocalizationCache.h, строка 41 · prototype

```
FName IPackageLocalizationCache::FindLocalizedPackageNameForCulture(const FName InSourcePackageName,const FString & InCultureName)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251174"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationCache.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPackageLocalizationCache,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1251175"></a>

## FPackageLocalizationCultureCache::FPackageLocalizationCultureCache

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationCache.h, строка 30 · prototype

```
FPackageLocalizationCultureCache::FPackageLocalizationCultureCache(FPackageLocalizationCache * InOwnerCache,const FString & InCultureName)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238982)

Комментарий исходника

```
Construct a new culture specific cache.

@param InOwnerCache		A pointer to our owner cache. Used to perform an implementation specific search for localized packages (see FPackageLocalizationCache::FindLocalizedPackages).
@param InCultureName		The name of the culture this cache is for.
```

<a id="sym-1251176"></a>

## FPackageLocalizationCultureCache::ConditionalUpdateCache

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationCache.h, строка 35 · prototype

```
void FPackageLocalizationCultureCache::ConditionalUpdateCache()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238983)

Комментарий исходника

```
Update this cache, but only if it is dirty.
```

<a id="sym-1251177"></a>

## FPackageLocalizationCultureCache::AddRootSourcePath

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationCache.h, строка 42 · prototype

```
void FPackageLocalizationCultureCache::AddRootSourcePath(const FString & InRootPath)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238985)

Комментарий исходника

```
Add a source path to be scanned the next time ConditionalUpdateCache is called.

@param InRootPath		The root source path to add.
```

<a id="sym-1251178"></a>

## FPackageLocalizationCultureCache::RemoveRootSourcePath

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationCache.h, строка 49 · prototype

```
void FPackageLocalizationCultureCache::RemoveRootSourcePath(const FString & InRootPath)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238986)

Комментарий исходника

```
Remove a source path. This will remove it from the pending list, as well as immediately remove any localized package entries mapped from this source root.

@param InRootPath		The root source path to remove.
```

<a id="sym-1251179"></a>

## FPackageLocalizationCultureCache::AddPackage

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationCache.h, строка 57 · prototype

```
bool FPackageLocalizationCultureCache::AddPackage(const FString & InPackageName)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238987)

Комментарий исходника

```
Add a package (potentially source or localized) to this cache.

@param InPackageName		The name of the package to add.
@return TRUE if the supplied package is a localized asset and was added to the culture cache, FALSE otherwise
```

<a id="sym-1251180"></a>

## FPackageLocalizationCultureCache::RemovePackage

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationCache.h, строка 65 · prototype

```
bool FPackageLocalizationCultureCache::RemovePackage(const FString & InPackageName)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238988)

Комментарий исходника

```
Remove a package (potentially source or localized) from this cache.

@param InPackageName		The name of the package to remove.
@return TRUE if the supplied package is a localized asset and was removed from the culture cache, FALSE otherwise
```

<a id="sym-1251181"></a>

## FPackageLocalizationCultureCache::Empty

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationCache.h, строка 70 · prototype

```
void FPackageLocalizationCultureCache::Empty()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238989)

Комментарий исходника

```
Restore this cache to an empty state.
```

<a id="sym-1251182"></a>

## FPackageLocalizationCultureCache::FindLocalizedPackageName

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationCache.h, строка 79 · prototype

```
FName FPackageLocalizationCultureCache::FindLocalizedPackageName(const FName InSourcePackageName)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238990)

Комментарий исходника

```
Try and find the localized package name for the given source package for culture we represent.

@param InSourcePackageName	The name of the source package to find.

@return The localized package name, or NAME_None if there is no localized package.
```

<a id="sym-1251183"></a>

## FPackageLocalizationCultureCache::ConditionalUpdateCache_NoLock

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationCache.h, строка 85 · prototype

```
void FPackageLocalizationCultureCache::ConditionalUpdateCache_NoLock()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238984)

Комментарий исходника

```
Update this cache, but only if it is dirty. Same as ConditionalUpdateCache, but doesn't take a lock (you must have locked in the calling code).
```

<a id="sym-1251184"></a>

## FPackageLocalizationCache::FPackageLocalizationCache

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationCache.h, строка 116 · prototype

```
FPackageLocalizationCache::FPackageLocalizationCache()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238991)

<a id="sym-1251185"></a>

## FPackageLocalizationCache::~FPackageLocalizationCache

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationCache.h, строка 117 · prototype

```
FPackageLocalizationCache::~FPackageLocalizationCache()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238994)

<a id="sym-1251186"></a>

## FPackageLocalizationCache::InvalidateRootSourcePath

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationCache.h, строка 120 · prototype

```
void FPackageLocalizationCache::InvalidateRootSourcePath(const FString & InRootPath)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238995)

Комментарий исходника

```
~ IPackageLocalizationCache interface
```

<a id="sym-1251187"></a>

## FPackageLocalizationCache::ConditionalUpdateCache

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationCache.h, строка 121 · prototype

```
void FPackageLocalizationCache::ConditionalUpdateCache()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238996)

<a id="sym-1251188"></a>

## FPackageLocalizationCache::FindLocalizedPackageName

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationCache.h, строка 122 · prototype

```
FName FPackageLocalizationCache::FindLocalizedPackageName(const FName InSourcePackageName)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238997)

<a id="sym-1251189"></a>

## FPackageLocalizationCache::FindLocalizedPackageNameForCulture

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationCache.h, строка 123 · prototype

```
FName FPackageLocalizationCache::FindLocalizedPackageNameForCulture(const FName InSourcePackageName,const FString & InCultureName)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238998)

<a id="sym-1251190"></a>

## FPackageLocalizationCache::FindLocalizedPackages

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationCache.h, строка 134 · prototype

```
void FPackageLocalizationCache::FindLocalizedPackages(const TMap<FString,TArray<FString>> & NewSourceToLocalizedPaths,TMap<FName,TArray<FName>> & InOutSourcePackagesToLocalizedPackages)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251191"></a>

## FPackageLocalizationCache::FindAssetGroupPackages

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationCache.h, строка 142 · prototype

```
void FPackageLocalizationCache::FindAssetGroupPackages(const FName InAssetGroupName,const FTopLevelAssetPath & InAssetClassName)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251192"></a>

## FPackageLocalizationCache::FindOrAddCacheForCulture_NoLock

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationCache.h, строка 151 · prototype

```
TSharedPtr<FPackageLocalizationCultureCache> FPackageLocalizationCache::FindOrAddCacheForCulture_NoLock(const FString & InCultureName)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238999)

Комментарий исходника

```
Try and find an existing cache for the given culture name, and create an entry for one if no such cache currently exists.

@param InCultureName		The name of the culture to find the cache for.

@return A pointer to the cache for the given culture.
```

<a id="sym-1251193"></a>

## FPackageLocalizationCache::ConditionalUpdatePackageNameToAssetGroupCache_NoLock

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationCache.h, строка 156 · prototype

```
void FPackageLocalizationCache::ConditionalUpdatePackageNameToAssetGroupCache_NoLock()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239001)

Комментарий исходника

```
Update the mapping of package names to asset groups (if required).
```

<a id="sym-1251194"></a>

## FPackageLocalizationCache::HandleContentPathMounted

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationCache.h, строка 164 · prototype

```
void FPackageLocalizationCache::HandleContentPathMounted(const FString & InAssetPath,const FString & InFilesystemPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239002)

Комментарий исходника

```
Callback handler for when a new content path is mounted.

@param InAssetPath		The package path that was mounted, eg) /Game
@param InFilesystemPath	The file-system path for the asset path, eg) ../../../MyGame/Content
```

<a id="sym-1251195"></a>

## FPackageLocalizationCache::HandleContentPathDismounted

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationCache.h, строка 172 · prototype

```
void FPackageLocalizationCache::HandleContentPathDismounted(const FString & InAssetPath,const FString & InFilesystemPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239003)

Комментарий исходника

```
Callback handler for when an existing content path is dismounted.

@param InAssetPath		The package path that was dismounted, eg) /Game
@param InFilesystemPath	The file-system path for the asset path, eg) ../../../MyGame/Content
```

<a id="sym-1251196"></a>

## FPackageLocalizationCache::HandleCultureChanged

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationCache.h, строка 177 · prototype

```
void FPackageLocalizationCache::HandleCultureChanged()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239004)

Комментарий исходника

```
Callback handler for when the active culture is changed.
```

<a id="sym-1251197"></a>

## FPackageLocalizationManager::PerformLazyInitialization

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationManager.h, строка 26 · prototype

```
void FPackageLocalizationManager::PerformLazyInitialization()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239013)

Комментарий исходника

```
Initialize the manager from the callback set by InitializeFromLazyCallback. It is expected that this callback calls one of the InitializeFromX functions.
```

<a id="sym-1251198"></a>

## FPackageLocalizationManager::InitializeFromLazyCallback

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationManager.h, строка 33 · prototype

```
void FPackageLocalizationManager::InitializeFromLazyCallback(FLazyInitFunc InLazyInitFunc)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239014)

Комментарий исходника

```
Initialize the manager lazily using the given callback. It is expected that this callback calls one of the InitializeFromX functions.

@param InLazyInitFunc	The function to call to initialize the manager.
```

<a id="sym-1251199"></a>

## FPackageLocalizationManager::InitializeFromCache

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationManager.h, строка 40 · prototype

```
void FPackageLocalizationManager::InitializeFromCache(const TSharedRef<IPackageLocalizationCache> & InCache)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239015)

Комментарий исходника

```
Initialize the manager using the given cache. This will perform an initial scan for localized packages.

@param InCache	The cache the manager should use.
```

<a id="sym-1251200"></a>

## FPackageLocalizationManager::InitializeFromDefaultCache

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationManager.h, строка 45 · prototype

```
void FPackageLocalizationManager::InitializeFromDefaultCache()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239016)

Комментарий исходника

```
Initialize this manager using the default cache. This will perform an initial scan for localized packages.
```

<a id="sym-1251201"></a>

## FPackageLocalizationManager::FindLocalizedPackageName

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationManager.h, строка 54 · prototype

```
FName FPackageLocalizationManager::FindLocalizedPackageName(const FName InSourcePackageName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239017)

Комментарий исходника

```
Try and find the localized package name for the given source package for the active culture.

@param InSourcePackageName	The name of the source package to find.

@return The localized package name, or NAME_None if there is no localized package.
```

<a id="sym-1251202"></a>

## FPackageLocalizationManager::FindLocalizedPackageNameForCulture

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationManager.h, строка 64 · prototype

```
FName FPackageLocalizationManager::FindLocalizedPackageNameForCulture(const FName InSourcePackageName,const FString & InCultureName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239018)

Комментарий исходника

```
Try and find the localized package name for the given source package for the given culture.

@param InSourcePackageName	The name of the source package to find.
@param InCultureName			The name of the culture to find the package for.

@return The localized package name, or NAME_None if there is no localized package.
```

<a id="sym-1251203"></a>

## FPackageLocalizationManager::InvalidateRootSourcePath

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationManager.h, строка 70 · prototype

```
void FPackageLocalizationManager::InvalidateRootSourcePath(const FString & InRootPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239020)

Комментарий исходника

```
Invalidate any cached state for the given root source path, and add it to the queue of things to process when ConditionalUpdateCache is called.
eg) when new asset registry state is loaded for a plugin that may invalidate its cached data
```

<a id="sym-1251204"></a>

## FPackageLocalizationManager::ConditionalUpdateCache

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationManager.h, строка 75 · prototype

```
void FPackageLocalizationManager::ConditionalUpdateCache()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239021)

Комментарий исходника

```
Update this cache, but only if it is dirty.
```

<a id="sym-1251205"></a>

## FPackageLocalizationManager::Get

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationManager.h, строка 82 · prototype

```
FPackageLocalizationManager & FPackageLocalizationManager::Get()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239022)

Комментарий исходника

```
Singleton accessor.

@return The singleton instance of the localization manager.
```

<a id="sym-1251206"></a>

## FPackageLocalizationManager::FindLocalizedPackageNameNoCache

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationManager.h, строка 93 · prototype

```
FName FPackageLocalizationManager::FindLocalizedPackageNameNoCache(const FName InSourcePackageName,const FString & InCultureName) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239019)

Комментарий исходника

```
Try and find the localized package name for the given source package for the given culture, but without going through the cache.

@param InSourcePackageName	The name of the source package to find.
@param InCultureName			The name of the culture to find the package for.

@return The localized package name, or NAME_None if there is no localized package.
```

<a id="sym-1251207"></a>

## FPackageLocalizationUtil::ConvertLocalizedToSource

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationUtil.h, строка 20 · prototype

```
bool FPackageLocalizationUtil::ConvertLocalizedToSource(const FStringView & InLocalized,FString & OutSource)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239027)

Комментарий исходника

```
Converts a localized version of a package path to the source version (by removing /L10N/<code> from the package path)
Note: This does not check whether the source package exists

@param InLocalized	Path to the localized package.
@param OutSource		Path to the source package. If the conversion failed, OutSource won't change.

@returns True if the conversion happened, false otherwise (it will fail it the input was not a localized variant)
```

<a id="sym-1251208"></a>

## FPackageLocalizationUtil::ConvertToSource

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationUtil.h, строка 29 · prototype

```
void FPackageLocalizationUtil::ConvertToSource(const FStringView & InPath,FString & OutSource)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239028)

Комментарий исходника

```
Convert a package path to its source version (by removing /L10N/<code> from the package path, if present)
Note: This does not check whether the source package exists

@param InPath		Path to a package. It can be a source asset already or a localized variant.
@param OutSource		Path to the source package. It cannot fail. If no /L10N/<code> were found, it is already a Source Asset.
```

<a id="sym-1251209"></a>

## FPackageLocalizationUtil::ConvertSourceToLocalized

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationUtil.h, строка 41 · prototype

```
bool FPackageLocalizationUtil::ConvertSourceToLocalized(const FStringView & InSource,const FStringView & InCulture,FString & OutLocalized)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239029)

Комментарий исходника

```
Converts a source version of a package path to the localized version for the given culture (by adding /L10N/<code> to the package path)
Note: This does not check whether the source package exists

@param InSource		Path to the source package.
@param InCulture		Culture code to use.
@param OutLocalized	Path to the localized package. If the conversion failed, OutLocalized won't change.

@returns True if the conversion happened, false otherwise
```

<a id="sym-1251210"></a>

## FPackageLocalizationUtil::ConvertSourceToRegexLocalized

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationUtil.h, строка 52 · prototype

```
bool FPackageLocalizationUtil::ConvertSourceToRegexLocalized(const FStringView & InSource,FString & OutLocalized)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239030)

Комментарий исходника

```
Converts a source version of a package path to the regex localized version (by adding "/L10N/" + "*" to the package path)
Note: This does not check whether the source package exists

@param InSource		Path to the source package.
@param OutLocalized	Path to the regex localized package. If the conversion failed, OutLocalized won't change.

@returns True if the conversion happened, false otherwise
```

<a id="sym-1251211"></a>

## FPackageLocalizationUtil::GetLocalizedRoot

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationUtil.h, строка 63 · prototype

```
bool FPackageLocalizationUtil::GetLocalizedRoot(const FString & InPath,const FString & InCulture,FString & OutLocalized)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239031)

Комментарий исходника

```
Given a package path, get the localized root package for the given culture (eg, if given "/Game/MyFolder/MyAsset" and a culture of "fr", this would return "/Game/L10N/fr")

@param InPath		Package path to use.
@param InCulture		Culture code to use (if any).
@param OutLocalized	Localized package root.

@returns True if the conversion happened, false otherwise
```

<a id="sym-1251212"></a>

## FPackageLocalizationUtil::ExtractCultureFromLocalized

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationUtil.h, строка 74 · prototype

```
bool FPackageLocalizationUtil::ExtractCultureFromLocalized(const FStringView & InLocalized,FString & OutCulture)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239032)

Комментарий исходника

```
Extract a culture code from a localized version of a package path (by finding /L10N/<code> from the package path, if present)
Note: This does not check whether the source package exists

@param InLocalized	Path to the localized package.
@param OutCulture	Culture code (found from /L10N/<code>)

@returns True if the conversion happened, false otherwise
```

<a id="sym-1251213"></a>

## FPackageLocalizationUtil::GetLocalizedVariantsAbsolutePaths

Source/Runtime/CoreUObject/Public/Internationalization/PackageLocalizationUtil.h, строка 84 · prototype

```
void FPackageLocalizationUtil::GetLocalizedVariantsAbsolutePaths(const FStringView & InSource,TArray<FString> & OutLocalizedAbsolutePaths)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239033)

Комментарий исходника

```
Given a package path, returns all localized variants absolute paths found on disk
Note: There is a similar function to check in Revision Control (if not on disk) 
(see USourceControlHelpers::GetLocalizedVariantsAbsolutePaths)

@param InPackageName				Package path to use.
@param OutLocalizedAbsolutePaths	Absolute paths of localized variants founds
```

<a id="sym-1251214"></a>

## StabilizeLocalizationKeys::StabilizeLocalizationKeysForProperty

Source/Runtime/CoreUObject/Public/Internationalization/StabilizeLocalizationKeys.h, строка 20 · prototype

```
void StabilizeLocalizationKeys::StabilizeLocalizationKeysForProperty(FProperty * InProp,void * InPropData,const FString & InNamespace,const FString & InKeyRoot,const bool bAppendPropertyNameToKey=true)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239034)

Комментарий исходника

```
Convert any text that has been initialized from a raw string to have a deterministic key based on the given key root and the property name.
@note This function will recurse into arrays, sets, maps, and sub-structures.
```

<a id="sym-1251215"></a>

## StabilizeLocalizationKeys::StabilizeLocalizationKeysForStruct

Source/Runtime/CoreUObject/Public/Internationalization/StabilizeLocalizationKeys.h, строка 26 · prototype

```
void StabilizeLocalizationKeys::StabilizeLocalizationKeysForStruct(UStruct * InStruct,void * InStructData,const FString & InNamespace,const FString & InKeyRoot)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239037)

Комментарий исходника

```
Walk through the struct and convert any text that has been initialized from a raw string to have a deterministic key based on the given key root and the property name.
@note This function will recurse into arrays, sets, maps, and sub-structures.
```

<a id="sym-1251216"></a>

## TextNamespaceUtil::FUpdateTextsPackageNamespace::UpdatePackage

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 33 · prototype

```
void TextNamespaceUtil::FUpdateTextsPackageNamespace::UpdatePackage(UPackage * InPackage)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239048)

Комментарий исходника

```
Main Entry point to this class
```

<a id="sym-1251217"></a>

## TextNamespaceUtil::FUpdateTextsPackageNamespace::GetTypeSpecificProcessObjectCallbacks

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 36 · prototype

```
FProcessObjectCallbackMap & TextNamespaceUtil::FUpdateTextsPackageNamespace::GetTypeSpecificProcessObjectCallbacks()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239052)

Комментарий исходника

```
Callback map to customize this class
```

<a id="sym-1251218"></a>

## TextNamespaceUtil::FUpdateTextsPackageNamespace::UpdateSingleText

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 39 · prototype

```
bool TextNamespaceUtil::FUpdateTextsPackageNamespace::UpdateSingleText(FText & InOutText)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239050)

Комментарий исходника

```
This function can be used during a custom callback to update one FText
```

<a id="sym-1251219"></a>

## TextNamespaceUtil::FUpdateTextsPackageNamespace::Serialize

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 42 · prototype

```
void TextNamespaceUtil::FUpdateTextsPackageNamespace::Serialize(UObject * InObject)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239051)

Комментарий исходника

```
This function can be used during a custom callback to use the default serialize
```

<a id="sym-1251220"></a>

## TextNamespaceUtil::FUpdateTextsPackageNamespace::FUpdateTextsPackageNamespace

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 45 · prototype

```
TextNamespaceUtil::FUpdateTextsPackageNamespace::FUpdateTextsPackageNamespace()
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1251221"></a>

## TextNamespaceUtil::FUpdateTextsPackageNamespace::FUpdateTextsPackageNamespace

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 46 · prototype

```
TextNamespaceUtil::FUpdateTextsPackageNamespace::FUpdateTextsPackageNamespace(UPackage * InPackage)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239049)

<a id="sym-1251222"></a>

## TextNamespaceUtil::FAutoRegisterLocalizationUpdateTextsPackageNamespaceCallback::FAutoRegisterLocalizationUpdateTextsPackageNamespaceCallback

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 55 · function

```
UE_FORCEINLINE_HINT TextNamespaceUtil::FAutoRegisterLocalizationUpdateTextsPackageNamespaceCallback::FAutoRegisterLocalizationUpdateTextsPackageNamespaceCallback(const UClass * InClass,const FUpdateTextsPackageNamespace::FProcessObjectCallback & InCallback)
```

AST · строки 55–58

```
57 Вызывает FUpdateTextsPackageNamespace::GetTypeSpecificProcessObjectCallbacks().Add(InClass, InCallback)
```

<a id="sym-1251223"></a>

## TextNamespaceUtil::GenerateDeterministicPackageNamespace

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 67 · prototype

```
FString TextNamespaceUtil::GenerateDeterministicPackageNamespace(const UPackage * InPackage)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239053)

Комментарий исходника

```
Generate a deterministic package namespace based on the given package info.
@note This key will be formatted like a GUID, but the value will actually be based on deterministic hashes.

@param InPackage						The package to generate the namespace for.
```

<a id="sym-1251224"></a>

## TextNamespaceUtil::HasDeterministicPackageNamespace

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 74 · prototype

```
bool TextNamespaceUtil::HasDeterministicPackageNamespace(const UPackage * InPackage)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239054)

Комментарий исходника

```
Check if the given package uses its deterministictly generatable namespace.

@param InPackage					The package to check the namespace for
```

<a id="sym-1251225"></a>

## TextNamespaceUtil::HasDeterministicPackageNamespace

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 81 · prototype

```
bool TextNamespaceUtil::HasDeterministicPackageNamespace(UObject * InObject)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239055)

Комментарий исходника

```
Check if the given UObject uses its deterministictly generatable namespace.

@param InObject					The UObject to check the namespace for (from its owner package)
```

<a id="sym-1251226"></a>

## TextNamespaceUtil::HasDeterministicPackageNamespace

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 89 · prototype

```
bool TextNamespaceUtil::HasDeterministicPackageNamespace(const FString & InPackagePath,const FPackageFileSummary & InPackageFileSummary)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239056)

Комментарий исходника

```
Check if the given package file summary uses its deterministictly generatable namespace.

@param InPackagePath					The package to check the namespace for
@param InPackageFileSummary				The package current Loc ID.
```

<a id="sym-1251227"></a>

## TextNamespaceUtil::ResetPackageNamespace

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 99 · prototype

```
bool TextNamespaceUtil::ResetPackageNamespace(UPackage * InPackage)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239057)

Комментарий исходника

```
Given a package, make sure it uses its deterministic package namespace if USE_STABLE_LOCALIZATION_KEYS is enabled.
If not or if USE_STABLE_LOCALIZATION_KEYS is disabled, reset it and fix up any text in the package.

@param InPackage			The package to reset the namespace for.

@return True if the reset occurred. False if the package namespace is already the deterministic one.
```

<a id="sym-1251228"></a>

## TextNamespaceUtil::ResetPackageNamespace

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 109 · prototype

```
bool TextNamespaceUtil::ResetPackageNamespace(UObject * InObject)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239058)

Комментарий исходника

```
Given an object, make sure it uses its deterministic package namespace (from its owner package) if USE_STABLE_LOCALIZATION_KEYS is enabled.
If not or if USE_STABLE_LOCALIZATION_KEYS is disabled, reset it and fix up any text in the package.

@param InObject			The object to clear the namespace for.

@return True if the reset occurred. False if the package namespace is already the deterministic one..
```

<a id="sym-1251229"></a>

## TextNamespaceUtil::GetPackageNamespace

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 118 · prototype

```
FString TextNamespaceUtil::GetPackageNamespace(const UPackage * InPackage)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239059)

Комментарий исходника

```
Given a package, try and get the namespace it should use for localization.

@param InPackage			The package to try and get the namespace for.

@return The package namespace, or an empty string if the package has no namespace.
```

<a id="sym-1251230"></a>

## TextNamespaceUtil::GetPackageNamespace

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 127 · prototype

```
FString TextNamespaceUtil::GetPackageNamespace(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239060)

Комментарий исходника

```
Given an object, try and get the namespace it should use for localization (from its owner package).

@param InObject			The object to try and get the namespace for.

@return The package namespace, or an empty string if the package has no namespace.
```

<a id="sym-1251231"></a>

## TextNamespaceUtil::EnsurePackageNamespace

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 136 · prototype

```
FString TextNamespaceUtil::EnsurePackageNamespace(UPackage * InPackage)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239061)

Комментарий исходника

```
Given a package, try and ensure it has a namespace it should use for localization.

@param InPackage			The package to try and get the namespace for.

@return The package namespace, or an empty string if the package has no namespace and one could not be added.
```

<a id="sym-1251232"></a>

## TextNamespaceUtil::EnsurePackageNamespace

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 145 · prototype

```
FString TextNamespaceUtil::EnsurePackageNamespace(UObject * InObject)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239062)

Комментарий исходника

```
Given an object, try and ensure it has a namespace it should use for localization (from its owner package).

@param InObject			The object to try and get the namespace for.

@return The package namespace, or an empty string if the package has no namespace and one could not be added.
```

<a id="sym-1251233"></a>

## TextNamespaceUtil::ClearPackageNamespace

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 152 · prototype

```
void TextNamespaceUtil::ClearPackageNamespace(UPackage * InPackage)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239063)

Комментарий исходника

```
Given a package, clear any namespace it has set for localization.

@param InPackage			The package to clear the namespace for.
```

<a id="sym-1251234"></a>

## TextNamespaceUtil::ClearPackageNamespace

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 159 · prototype

```
void TextNamespaceUtil::ClearPackageNamespace(UObject * InObject)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239064)

Комментарий исходника

```
Given an object, clear any namespace it has set for localization (from its owner package).

@param InObject			The object to clear the namespace for.
```

<a id="sym-1251235"></a>

## TextNamespaceUtil::ForcePackageNamespace

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 167 · prototype

```
void TextNamespaceUtil::ForcePackageNamespace(UPackage * InPackage,const FString & InNamespace)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239065)

Комментарий исходника

```
Given a package, force it to have the given namespace for localization (even if a transient package!).

@param InPackage			The package to set the namespace for.
@param InNamespace		The namespace to set.
```

<a id="sym-1251236"></a>

## TextNamespaceUtil::ForcePackageNamespace

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 175 · prototype

```
void TextNamespaceUtil::ForcePackageNamespace(UObject * InObject,const FString & InNamespace)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239066)

Комментарий исходника

```
Given an object, force it to have the given namespace for localization (from its owner package, even if a transient package!).

@param InObject			The object to set the namespace for.
@param InNamespace		The namespace to set.
```

<a id="sym-1251237"></a>

## TextNamespaceUtil::CopyTextToPackage

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 191 · prototype

```
FText TextNamespaceUtil::CopyTextToPackage(const FText & InText,UPackage * InPackage,const ETextCopyMethod InCopyMethod=ETextCopyMethod::NewKey,const bool bAlwaysApplyPackageNamespace=false)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239067)

Комментарий исходника

```
Make a copy of the given text that's valid to use with the given package, optionally preserving its existing key.
@note Returns the result verbatim if there is no change when applying the package namespace to the text.

@param InText						The current FText instance.
@param InPackage/InObject			The package (or object to get the owner package from) to get the namespace for (will call EnsurePackageNamespace).
@param InCopyMethod					The method that should be used to copy the FText instance.
@param bAlwaysApplyPackageNamespace	If true, this will always apply the package namespace to the text namespace (always treated as ETextCopyMethod::Verbatim when USE_STABLE_LOCALIZATION_KEYS is false).
									If false, this will only apply the package namespace if the text namespace already contains package namespace markers.

@return A copy of the given text that's valid to use with the given package.
```

<a id="sym-1251238"></a>

## TextNamespaceUtil::CopyTextToPackage

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 192 · prototype

```
FText TextNamespaceUtil::CopyTextToPackage(const FText & InText,UObject * InObject,const ETextCopyMethod InCopyMethod=ETextCopyMethod::NewKey,const bool bAlwaysApplyPackageNamespace=false)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239068)

<a id="sym-1251239"></a>

## TextNamespaceUtil::GenerateRandomTextKey

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 198 · prototype

```
FString TextNamespaceUtil::GenerateRandomTextKey()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239069)

Комментарий исходника

```
Generate a random text key.
@note This key will be a GUID.
```

<a id="sym-1251240"></a>

## TextNamespaceUtil::GenerateDeterministicTextKey

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 208 · prototype

```
FString TextNamespaceUtil::GenerateDeterministicTextKey(UObject * InTextOwner,const FTextProperty * InTextProperty,const bool bApplyPackageNamespace=true)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239070)

Комментарий исходника

```
Generate a deterministic text key based on the given object and property info.
@note This key will be formatted like a GUID, but the value will actually be based on deterministic hashes.

@param InTextOwner					The object that owns the given TextProperty.
@param InTextProperty				The text property to generate the key for.
@param bApplyPackageNamespace		If true, apply the package namespace to the generated key hash (when USE_STABLE_LOCALIZATION_KEYS is true).
```

<a id="sym-1251241"></a>

## TextNamespaceUtil::GenerateDeterministicTextKey

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 209 · prototype

```
FString TextNamespaceUtil::GenerateDeterministicTextKey(UObject * InTextOwner,const FName InTextPropertyName,const bool bApplyPackageNamespace=true)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239071)

<a id="sym-1251242"></a>

## TextNamespaceUtil::GetTextIdForEdit

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 231 · prototype

```
void TextNamespaceUtil::GetTextIdForEdit(UPackage * InPackage,const ETextEditAction InEditAction,const FString & InTextSource,const FString & InProposedNamespace,const FString & InProposedKey,FString & OutStableNamespace,FString & OutStableKey,TFunctionRef<FString ()> InTextKeyGenerator=& GenerateRandomTextKey,const bool bApplyPackageNamespace=true)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239074)

Комментарий исходника

```
Called when editing a text property to determine the new ID for the text, ideally using the proposed text ID when possible (and when USE_STABLE_LOCALIZATION_KEYS is true).

@param InPackage						The package to query the namespace for.
@param InEditAction					How has the given text been edited?
@param InTextSource					The current source string for the text being edited. Can be empty when InEditAction is ETextEditAction::SourceString.
@param InProposedNamespace			The namespace we'd like to assign to the edited text.
@param InProposedKey					The key we'd like to assign to the edited text.
@param OutStableNamespace			The namespace that should be assigned to the edited text.
@param OutStableKey					The key that should be assigned to the edited text.
@param InTextKeyGenerator			Generator for the new text key. Will generate a random key by default.
@param bApplyPackageNamespace		If true, apply the package namespace to the generated text ID (when USE_STABLE_LOCALIZATION_KEYS is true).
```

<a id="sym-1251243"></a>

## TextNamespaceUtil::EditTextProperty

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 245 · prototype

```
bool TextNamespaceUtil::EditTextProperty(UObject * InTextOwner,const FTextProperty * InTextProperty,const ETextEditAction InEditAction,const FString & InEditValue,TFunctionRef<FString ()> InTextKeyGenerator=& GenerateRandomTextKey,const bool bApplyPackageNamespace=true)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239075)

Комментарий исходника

```
Edit an attribute of the given text property, akin to what happens when editing a text property in a details panel.

@param InTextOwner					The object that owns the given TextProperty to be edited.
@param InTextProperty				The text property to edit. This must be a property that exists on TextOwner.
@param InEditAction					How has the given text been edited?
@param InEditValue					The new value of the attribute that was edited.
@param InTextKeyGenerator			Generator for the new text key. Will generate a random key by default.
@param bApplyPackageNamespace		If true, apply the package namespace to the generated text ID (when USE_STABLE_LOCALIZATION_KEYS is true).

@return True if edit was possible, or false if not.
```

<a id="sym-1251244"></a>

## TextNamespaceUtil::EditTextProperty_Direct

Source/Runtime/CoreUObject/Public/Internationalization/TextPackageNamespaceUtil.h, строка 260 · prototype

```
bool TextNamespaceUtil::EditTextProperty_Direct(UPackage * InPackage,void * InTextValue,const FTextProperty * InTextProperty,const ETextEditAction InEditAction,const FString & InEditValue,TFunctionRef<FString ()> InTextKeyGenerator=& GenerateRandomTextKey,const bool bApplyPackageNamespace=true)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239076)

Комментарий исходника

```
Edit an attribute of the given text property, akin to what happens when editing a text property in a details panel.

@param InPackage						The package that hosts the text value.
@param InTextValue					The raw value of the TextProperty to be edited.
@param InTextProperty				The text property to edit.
@param InEditAction					How has the given text been edited?
@param InEditValue					The new value of the attribute that was edited.
@param InTextKeyGenerator			Generator for the new text key. Will generate a random key by default.
@param bApplyPackageNamespace		If true, apply the package namespace to the generated text ID (when USE_STABLE_LOCALIZATION_KEYS is true).

@return True if edit was possible, or false if not.
```

<a id="sym-1251245"></a>

## LexToString

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 30 · prototype

```
const TCHAR * LexToString(EAssetContainerType ContainerType)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239080)

<a id="sym-1251246"></a>

## FAssetReadInfo::FAssetReadInfo

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 58 · prototype

```
FAssetReadInfo::FAssetReadInfo()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1251247"></a>

## FAssetReadInfo::FAssetReadInfo

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 60 · prototype

```
FAssetReadInfo::FAssetReadInfo(const FString & InAssetPath,EAssetContainerType InContainerType,int32 InChunkID,const FString & InContainerName,int64 InSize,double InTime,const FString & InThreadName=FString ())
```

[Разбор связанной реализации](symbols-1240.md#sym-1239081)

<a id="sym-1251248"></a>

## FAssetReadInfo::ExtractMountPoint

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 64 · prototype

```
FString FAssetReadInfo::ExtractMountPoint(const FString & AssetPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239082)

<a id="sym-1251249"></a>

## FAssetReadInfo::GetContainerTypeString

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 65 · prototype

```
const TCHAR * FAssetReadInfo::GetContainerTypeString() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239083)

<a id="sym-1251250"></a>

## FAssetReadInfo::operator ==

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 67 · function

```
bool FAssetReadInfo::operator ==(const FAssetReadInfo & Other) const
```

Результат определяет оператор == для левого операнда PathHash и правого операнда Other.PathHash.

AST · строки 67–67

```
67 Возвращает PathHash == Other.PathHash
```

<a id="sym-1251251"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 68 · function

```
uint32 GetTypeHash(const FAssetReadInfo & Info)
```

Возвращает результат GetTypeHash с аргументами Info.PathHash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает GetTypeHash(Info.PathHash)
```

<a id="sym-1251252"></a>

## FAssetReadInfo::operator <

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 69 · function

```
bool FAssetReadInfo::operator <(const FAssetReadInfo & Other) const
```

Результат определяет оператор < для левого операнда AssetPath и правого операнда Other.AssetPath.

AST · строки 69–69

```
69 Возвращает AssetPath < Other.AssetPath
```

<a id="sym-1251253"></a>

## FAssetReadLogger::Get

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 92 · prototype

```
FAssetReadLogger & FAssetReadLogger::Get()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239084)

<a id="sym-1251254"></a>

## FAssetReadLogger::Initialize

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 95 · prototype

```
bool FAssetReadLogger::Initialize()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239087)

Комментарий исходника

```
Returns true if logging was enabled via command line
```

<a id="sym-1251255"></a>

## FAssetReadLogger::IsEnabled

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 97 · prototype

```
bool FAssetReadLogger::IsEnabled() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239090)

<a id="sym-1251256"></a>

## FAssetReadLogger::LogAssetRead

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 99 · prototype

```
void FAssetReadLogger::LogAssetRead(const FString & AssetPath,EAssetContainerType ContainerType,int32 ChunkID,const FString & ContainerName,int64 SizeBytes,const FString & ThreadName=FString ())
```

[Разбор связанной реализации](symbols-1240.md#sym-1239091)

<a id="sym-1251257"></a>

## FAssetReadLogger::Shutdown

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 104 · prototype

```
void FAssetReadLogger::Shutdown()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239092)

Комментарий исходника

```
Writes final CSV and unregisters hooks
```

<a id="sym-1251258"></a>

## FAssetReadLogger::SweepAndFlushToFile

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 107 · prototype

```
void FAssetReadLogger::SweepAndFlushToFile()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239093)

Комментарий исходника

```
Sweep + flush without stopping the logger
```

<a id="sym-1251259"></a>

## FAssetReadLogger::GetUniqueAssetCount

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 109 · prototype

```
int64 FAssetReadLogger::GetUniqueAssetCount() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239094)

<a id="sym-1251260"></a>

## FAssetReadLogger::GetTotalReadAttempts

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 110 · prototype

```
int64 FAssetReadLogger::GetTotalReadAttempts() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239095)

<a id="sym-1251261"></a>

## FAssetReadLogger::SweepForMissedPackages

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 113 · prototype

```
void FAssetReadLogger::SweepForMissedPackages()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239127)

Комментарий исходника

```
Must be called from GameThread
```

<a id="sym-1251262"></a>

## FAssetReadLogger::AppendCSVMetadataStats

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 120 · prototype

```
void FAssetReadLogger::AppendCSVMetadataStats() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239096)

Комментарий исходника

```
Computes aggregate stats from the in-memory tracked asset reads and pushes them
to CsvProfiler SetMetadata under `assetreads_*`. Called automatically at the end
of Shutdown() and SweepAndFlushToFile()
```

<a id="sym-1251263"></a>

## FAssetReadLogger::FAssetReadLogger

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 123 · prototype

```
FAssetReadLogger::FAssetReadLogger()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239085)

<a id="sym-1251264"></a>

## FAssetReadLogger::~FAssetReadLogger

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 124 · prototype

```
FAssetReadLogger::~FAssetReadLogger()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239086)

<a id="sym-1251265"></a>

## FAssetReadLogger::FAssetReadLogger

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 126 · prototype

```
FAssetReadLogger::FAssetReadLogger(const FAssetReadLogger &)
```

Явное объявление · строки 126–126

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1251266"></a>

## FAssetReadLogger::operator =

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 127 · prototype

```
FAssetReadLogger & FAssetReadLogger::operator =(const FAssetReadLogger &)
```

Явное объявление · строки 127–127

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1251267"></a>

## FAssetReadLogger::RegisterAssetLoadingHooks

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 140 · prototype

```
void FAssetReadLogger::RegisterAssetLoadingHooks()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239103)

<a id="sym-1251268"></a>

## FAssetReadLogger::UnregisterAssetLoadingHooks

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 141 · prototype

```
void FAssetReadLogger::UnregisterAssetLoadingHooks()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239104)

<a id="sym-1251269"></a>

## FAssetReadLogger::OnEndLoadPackage

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 144 · prototype

```
void FAssetReadLogger::OnEndLoadPackage(const FEndLoadPackageContext & Context)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239105)

Комментарий исходника

```
Bound to FCoreUObjectDelegates::OnEndLoadPackage. Snapshots each package on the GameThread and processes container detection / logging synchronously.
```

<a id="sym-1251270"></a>

## FAssetReadLogger::ProcessSnapshots

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 147 · prototype

```
void FAssetReadLogger::ProcessSnapshots(TArray<FPackageLoadSnapshot> Snapshots)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239107)

Комментарий исходника

```
Performs container detection, size lookup, and logging for a batch of snapshots synchronously on the calling thread.
```

<a id="sym-1251271"></a>

## FAssetReadLogger::TryCapturePackageSnapshot

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 154 · prototype

```
bool FAssetReadLogger::TryCapturePackageSnapshot(UPackage * Package,FPackageLoadSnapshot & OutSnapshot)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239106)

Комментарий исходника

```
Populates a snapshot from a UPackage on the GameThread. Returns false if Package is null or its
path is not trackable. ThreadName is left empty — the caller assigns it (thread attribution for
delegate-driven loads, or a fixed tag like "PreInit"/"Sweep" for bulk scans).
```

<a id="sym-1251272"></a>

## FAssetReadLogger::OnSyncLoadPackageStarted

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 157 · prototype

```
void FAssetReadLogger::OnSyncLoadPackageStarted(const FString & PackageName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239108)

Комментарий исходника

```
GameThread only
```

<a id="sym-1251273"></a>

## FAssetReadLogger::GetCurrentThreadName

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 159 · prototype

```
FString FAssetReadLogger::GetCurrentThreadName()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239121)

<a id="sym-1251274"></a>

## FAssetReadLogger::DetectAssetContainer

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 161 · prototype

```
FAssetContainerInfo FAssetReadLogger::DetectAssetContainer(const FPackageLoadSnapshot & Snapshot) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239109)

<a id="sym-1251275"></a>

## FAssetReadLogger::GetIoStoreContainerInfo

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 162 · prototype

```
FAssetContainerInfo FAssetReadLogger::GetIoStoreContainerInfo(FPackageId PackageId,const FString & PackageName) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239110)

<a id="sym-1251276"></a>

## FAssetReadLogger::GetPakContainerInfo

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 163 · prototype

```
FAssetContainerInfo FAssetReadLogger::GetPakContainerInfo(const FString & PackageFileName) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239111)

<a id="sym-1251277"></a>

## FAssetReadLogger::DetermineIoStoreType

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 166 · prototype

```
EAssetContainerType FAssetReadLogger::DetermineIoStoreType(const FString & ContainerName) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239112)

Комментарий исходника

```
Uses container name patterns and flags to determine IAD/IAS/local
```

<a id="sym-1251278"></a>

## FAssetReadLogger::GetCachedContainerFlags

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 169 · prototype

```
uint8 FAssetReadLogger::GetCachedContainerFlags(const FString & ContainerName) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239113)

Комментарий исходника

```
Returns 0 if not cached
```

<a id="sym-1251279"></a>

## FAssetReadLogger::IsOnDemandContainer

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 171 · prototype

```
bool FAssetReadLogger::IsOnDemandContainer(uint8 Flags) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239114)

<a id="sym-1251280"></a>

## FAssetReadLogger::ExtractChunkIDFromPakFilename

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 174 · prototype

```
int32 FAssetReadLogger::ExtractChunkIDFromPakFilename(const FString & FileName) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239115)

Комментарий исходника

```
e.g., "pakchunk10-WindowsClient.pak" -> 10
```

<a id="sym-1251281"></a>

## FAssetReadLogger::GetPackageSizeBytes

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 176 · prototype

```
int64 FAssetReadLogger::GetPackageSizeBytes(const FPackageLoadSnapshot & Snapshot) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239116)

<a id="sym-1251282"></a>

## FAssetReadLogger::FormatCSVLine

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 177 · prototype

```
FString FAssetReadLogger::FormatCSVLine(const FAssetReadInfo & Asset) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239119)

<a id="sym-1251283"></a>

## FAssetReadLogger::EscapeCSVField

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 178 · prototype

```
FString FAssetReadLogger::EscapeCSVField(const FString & Field)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239120)

<a id="sym-1251284"></a>

## FAssetReadLogger::PrintContainerStatistics

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 179 · prototype

```
void FAssetReadLogger::PrintContainerStatistics() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239122)

<a id="sym-1251285"></a>

## FAssetReadLogger::WriteMetadataBlock

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 182 · prototype

```
void FAssetReadLogger::WriteMetadataBlock()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239117)

Комментарий исходника

```
Writes "# METADATA: {...}" JSON line with platform, engine version, build config
```

<a id="sym-1251286"></a>

## FAssetReadLogger::OnPakFileMounted

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 185 · prototype

```
void FAssetReadLogger::OnPakFileMounted(const IPakFile & PakFile)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239131)

Комментарий исходника

```
Caches package -> container mapping from pak mount events
```

<a id="sym-1251287"></a>

## FAssetReadLogger::LookupCachedContainerInfo

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 187 · prototype

```
FAssetContainerInfo FAssetReadLogger::LookupCachedContainerInfo(const FString & PackageName) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239133)

<a id="sym-1251288"></a>

## FAssetReadLogger::BackfillLoadedPackages

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 190 · prototype

```
void FAssetReadLogger::BackfillLoadedPackages()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239125)

Комментарий исходника

```
Logs packages loaded before Initialize() was called
```

<a id="sym-1251289"></a>

## FAssetReadLogger::OnAsyncLoadPackageRequested

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 193 · prototype

```
void FAssetReadLogger::OnAsyncLoadPackageRequested(FStringView PackageName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239123)

Комментарий исходника

```
Thread-safe, fires on requesting thread
```

<a id="sym-1251290"></a>

## FAssetReadLogger::CountLoadedPackages

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 196 · prototype

```
int32 FAssetReadLogger::CountLoadedPackages() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239129)

Комментарий исходника

```
For coverage verification
```

<a id="sym-1251291"></a>

## FAssetReadLogger::IsTrackableAssetPath

Source/Runtime/CoreUObject/Public/Misc/AssetReadLogger.h, строка 199 · prototype

```
bool FAssetReadLogger::IsTrackableAssetPath(const FString & AssetPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239124)

Комментарий исходника

```
Filters out /Temp/, /Memory/, /Script/, transient packages
```

<a id="sym-1251292"></a>

## UE::AssetRegistry::ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 48 · prototype

```
UE::AssetRegistry::ENUM_CLASS_FLAGS(EDependencyCategory)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1251293"></a>

## UE::AssetRegistry::ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 100 · prototype

```
UE::AssetRegistry::ENUM_CLASS_FLAGS(EDependencyProperty)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1251294"></a>

## UE::AssetRegistry::ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 157 · prototype

```
UE::AssetRegistry::ENUM_CLASS_FLAGS(EDependencyQuery)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1251295"></a>

## UE::AssetRegistry::ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 207 · prototype

```
UE::AssetRegistry::ENUM_CLASS_FLAGS(EEnumerateAssetsFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1251296"></a>

## UE::AssetRegistry::ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 214 · prototype

```
UE::AssetRegistry::ENUM_CLASS_FLAGS(EEnumeratePackagesFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1251297"></a>

## UE::AssetRegistry::FDependencyQuery::FDependencyQuery

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 242 · function

```
UE::AssetRegistry::FDependencyQuery::FDependencyQuery()
```

AST · строки 242–246

```
244 Записывает в Required значение UE::AssetRegistry::EDependencyProperty::None
245 Записывает в Excluded значение UE::AssetRegistry::EDependencyProperty::None
```

<a id="sym-1251298"></a>

## UE::AssetRegistry::FDependencyQuery::FDependencyQuery

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 248 · function

```
UE::AssetRegistry::FDependencyQuery::FDependencyQuery(EDependencyQuery QueryFlags)
```

AST · строки 248–270

```
250 Если (!EnumHasAnyFlags(QueryFlags, EDependencyQuery::Propagation))
252   Записывает в Required значение (!!(QueryFlags & EDependencyQuery::Game) ? UE::AssetRegistry::EDependencyProperty::Game : UE::AssetRegistry::EDependencyProperty::None) | (!!(QueryFlags & EDependencyQuery::Build) ? UE::AssetRegistry::EDependencyProperty::Build : UE::AssetRegistry::EDependencyProperty::None)
255 Иначе
257   Записывает в Required значение UE::AssetRegistry::EDependencyProperty::None
258   Вызывает EnumRemoveFlags(QueryFlags, EDependencyQuery::Game | EDependencyQuery::NotGame | EDependencyQuery::Build | EDependencyQuery::NotBuild)
259   Вызывает RequiredUnions.Add(UE::AssetRegistry::EDependencyProperty::Game | UE::AssetRegistry::EDependencyProperty::Build)
261 Обновляет Required операцией |= с (!!(QueryFlags & EDependencyQuery::Hard) ? UE::AssetRegistry::EDependencyProperty::Hard : UE::AssetRegistry::EDependencyProperty::None) | (!!(QueryFlags & EDependencyQuery::Direct) ? UE::AssetRegistry::EDependencyProperty::Direct : UE::AssetRegistry::EDependencyProperty::None) | (!!(QueryFlags & EDependencyQuery::CookRule) ? UE::AssetRegistry::EDependencyProperty::CookRule : UE::AssetRegistry::EDependencyProperty::None)
265 Записывает в Excluded значение (!!(QueryFlags & EDependencyQuery::NotHard) ? UE::AssetRegistry::EDependencyProperty::Hard : UE::AssetRegistry::EDependencyProperty::None) | (!!(QueryFlags & EDependencyQuery::NotGame) ? UE::AssetRegistry::EDependencyProperty::Game : UE::AssetRegistry::EDependencyProperty::None) | (!!(QueryFlags & EDependencyQuery::NotBuild) ? UE::AssetRegistry::EDependencyProperty::Build : UE::AssetRegistry::EDependencyProperty::None) | (!!(QueryFlags & EDependencyQuery::NotDirect) ? UE::AssetRegistry::EDependencyProperty::Direct : UE::AssetRegistry::EDependencyProperty::None) | (!!(QueryFlags & EDependencyQuery::NotCookRule) ? UE::AssetRegistry::EDependencyProperty::CookRule : UE::AssetRegistry::EDependencyProperty::None)
```

<a id="sym-1251299"></a>

## UE::AssetRegistry::ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 301 · prototype

```
UE::AssetRegistry::ENUM_CLASS_FLAGS(EExtraDependencyFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1251300"></a>

## UE::AssetRegistry::WritePackageData

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 310 · prototype

```
void UE::AssetRegistry::WritePackageData(FWritePackageDataArgs & Args)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247465)

Комментарий исходника

```
Writes the data used by the AssetRegistry in each package; the format of this data is separate from the
format of the data in the asset registry.
The corresponding read functions are ReadPackageDataMain and ReadPackageDataDependencies; they are are declared
in IAssetRegistry.h, in the AssetRegistry module, because they depend upon some structures defined in the
AssetRegistry module
```

<a id="sym-1251301"></a>

## UE::AssetRegistry::WritePackageData

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 312 · prototype

```
void UE::AssetRegistry::WritePackageData(FStructuredArchiveRecord & ParentRecord,FArchiveCookContext * CookContext,const UPackage * Package,FLinkerSave * Linker,const TSet<TObjectPtr<UObject>> & ImportsUsedInGame,const TSet<FName> & SoftPackagesUsedInGame,TArray<FAssetData> * OutAssetDatas,bool bProceduralSave)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247464)

<a id="sym-1251302"></a>

## UE::AssetRegistry::WritePackageData

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 316 · prototype

```
void UE::AssetRegistry::WritePackageData(FStructuredArchiveRecord & ParentRecord,bool bIsCooking,const UPackage * Package,FLinkerSave * Linker,const TSet<TObjectPtr<UObject>> & ImportsUsedInGame,const TSet<FName> & SoftPackagesUsedInGame,const ITargetPlatform * TargetPlatform,TArray<FAssetData> * OutAssetDatas)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247463)

<a id="sym-1251303"></a>

## UE::AssetRegistry::Private::IAssetRegistrySingleton::Get

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 330 · function

```
IAssetRegistry * UE::AssetRegistry::Private::IAssetRegistrySingleton::Get()
```

AST · строки 330–333

```
332 Возвращает Singleton
```

<a id="sym-1251304"></a>

## UE::AssetRegistry::FFiltering::ShouldSkipAsset

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 344 · prototype

```
bool UE::AssetRegistry::FFiltering::ShouldSkipAsset(const FTopLevelAssetPath & AssetClass,uint32 PackageFlags)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239140)

Комментарий исходника

```
Return whether to filter out assets of the given class and flags from the editor's asset registry
```

<a id="sym-1251305"></a>

## UE::AssetRegistry::FFiltering::ShouldSkipAsset

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 347 · prototype

```
bool UE::AssetRegistry::FFiltering::ShouldSkipAsset(const UObject * InAsset)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239141)

Комментарий исходника

```
Return whether to filter out the given object (assumed to be an asset) from the editor's asset registry
```

<a id="sym-1251306"></a>

## UE::AssetRegistry::FFiltering::MarkDirty

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 350 · prototype

```
void UE::AssetRegistry::FFiltering::MarkDirty()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239142)

Комментарий исходника

```
Call to invalidate the list of skip assets and cause their next use to recreate them on demand
```

<a id="sym-1251307"></a>

## UE::AssetRegistry::FFiltering::SetSkipClasses

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 354 · prototype

```
void UE::AssetRegistry::FFiltering::SetSkipClasses(const TSet<FTopLevelAssetPath> & InSkipUncookedClasses,const TSet<FTopLevelAssetPath> & InSkipCookedClasses)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239135)

Комментарий исходника

```
Copy the global skip classes set from the given external sets that were already populated.
```

<a id="sym-1251308"></a>

## UE::AssetRegistry::FFiltering::InitializeShouldSkipAsset

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 360 · prototype

```
void UE::AssetRegistry::FFiltering::InitializeShouldSkipAsset()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239136)

Комментарий исходника

```
Prepare the data structure needed for a call to Should skip asset. 
This make the function bool ShouldSkipAsset(const FTopLevelAssetPath& AssetClass, uint32 PackageFlags) thread safe if the Game Thread is on hold during those calls.
```

<a id="sym-1251309"></a>

## UE::AssetRegistry::Utils::ShouldSkipAsset

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 368 · prototype

```
bool UE::AssetRegistry::Utils::ShouldSkipAsset(const FTopLevelAssetPath & AssetClass,uint32 PackageFlags,const TSet<FTopLevelAssetPath> & InSkipUncookedClasses,const TSet<FTopLevelAssetPath> & InSkipCookedClasses)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239137)

Комментарий исходника

```
Return whether to filter out assets of the given class and flags based on the skip classes
```

<a id="sym-1251310"></a>

## UE::AssetRegistry::Utils::ShouldSkipAsset

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 371 · prototype

```
bool UE::AssetRegistry::Utils::ShouldSkipAsset(const UObject * InAsset,const TSet<FTopLevelAssetPath> & InSkipUncookedClasses,const TSet<FTopLevelAssetPath> & InSkipCookedClasses)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239138)

Комментарий исходника

```
Return whether to filter out the given object (assumed to be an asset) based on the skip classes
```

<a id="sym-1251311"></a>

## UE::AssetRegistry::Utils::PopulateSkipClasses

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 374 · prototype

```
void UE::AssetRegistry::Utils::PopulateSkipClasses(TSet<FTopLevelAssetPath> & OutSkipUncookedClasses,TSet<FTopLevelAssetPath> & OutSkipCookedClasses)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239139)

Комментарий исходника

```
Run the calculation of which classes to skip and store results in the given sets.
```

<a id="sym-1251312"></a>

## UE::AssetRegistry::GetScriptPackageNameCoreUObject

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 378 · prototype

```
FName UE::AssetRegistry::GetScriptPackageNameCoreUObject()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239143)

<a id="sym-1251313"></a>

## UE::AssetRegistry::GetScriptPackageNameEngine

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 379 · prototype

```
FName UE::AssetRegistry::GetScriptPackageNameEngine()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239144)

<a id="sym-1251314"></a>

## UE::AssetRegistry::GetScriptPackageNameBlueprintGraph

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 380 · prototype

```
FName UE::AssetRegistry::GetScriptPackageNameBlueprintGraph()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239145)

<a id="sym-1251315"></a>

## UE::AssetRegistry::GetScriptPackageNameUnrealEd

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 381 · prototype

```
FName UE::AssetRegistry::GetScriptPackageNameUnrealEd()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239146)

<a id="sym-1251316"></a>

## UE::AssetRegistry::GetClassNameObject

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 382 · prototype

```
FName UE::AssetRegistry::GetClassNameObject()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239147)

<a id="sym-1251317"></a>

## UE::AssetRegistry::GetClassNameObjectRedirector

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 383 · prototype

```
FName UE::AssetRegistry::GetClassNameObjectRedirector()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239148)

<a id="sym-1251318"></a>

## UE::AssetRegistry::GetClassNameBlueprintCore

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 384 · prototype

```
FName UE::AssetRegistry::GetClassNameBlueprintCore()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239149)

<a id="sym-1251319"></a>

## UE::AssetRegistry::GetClassNameBlueprint

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 385 · prototype

```
FName UE::AssetRegistry::GetClassNameBlueprint()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239150)

<a id="sym-1251320"></a>

## UE::AssetRegistry::GetClassNameBlueprintGeneratedClass

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 386 · prototype

```
FName UE::AssetRegistry::GetClassNameBlueprintGeneratedClass()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239151)

<a id="sym-1251321"></a>

## UE::AssetRegistry::GetClassPathObject

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 387 · prototype

```
FTopLevelAssetPath UE::AssetRegistry::GetClassPathObject()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239152)

<a id="sym-1251322"></a>

## UE::AssetRegistry::GetClassPathObjectRedirector

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 388 · prototype

```
FTopLevelAssetPath UE::AssetRegistry::GetClassPathObjectRedirector()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239153)

<a id="sym-1251323"></a>

## UE::AssetRegistry::GetClassPathBlueprintCore

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 389 · prototype

```
FTopLevelAssetPath UE::AssetRegistry::GetClassPathBlueprintCore()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239154)

<a id="sym-1251324"></a>

## UE::AssetRegistry::GetClassPathBlueprint

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 390 · prototype

```
FTopLevelAssetPath UE::AssetRegistry::GetClassPathBlueprint()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239155)

<a id="sym-1251325"></a>

## UE::AssetRegistry::GetClassPathBlueprintGeneratedClass

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 391 · prototype

```
FTopLevelAssetPath UE::AssetRegistry::GetClassPathBlueprintGeneratedClass()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239156)

<a id="sym-1251326"></a>

## IAssetRegistryInterface::GetPtr

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 425 · prototype

```
IAssetRegistryInterface * IAssetRegistryInterface::GetPtr()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239134)

Комментарий исходника

```
Tries to get a pointer to the active AssetRegistryInterface implementation.
```

<a id="sym-1251327"></a>

## IAssetRegistryInterface::GetDependencies

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 430 · prototype

```
void IAssetRegistryInterface::GetDependencies(FName InPackageName,TArray<FName> & OutDependencies,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::Package,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ())
```

Явное объявление · строки 430–430

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251328"></a>

## IAssetRegistryInterface::TryGetAssetByObjectPath

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 439 · prototype

```
UE::AssetRegistry::EExists IAssetRegistryInterface::TryGetAssetByObjectPath(const FSoftObjectPath & ObjectPath,struct FAssetData & OutAssetData) const
```

Явное объявление · строки 439–439

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251329"></a>

## IAssetRegistryInterface::TryGetAssetPackageData

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 450 · prototype

```
UE::AssetRegistry::EExists IAssetRegistryInterface::TryGetAssetPackageData(FName PackageName,class FAssetPackageData & OutPackageData,bool bFailIfLockHeld=false) const
```

Явное объявление · строки 450–450

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251330"></a>

## IAssetRegistryInterface::TryGetAssetPackageData

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 463 · prototype

```
UE::AssetRegistry::EExists IAssetRegistryInterface::TryGetAssetPackageData(FName PackageName,class FAssetPackageData & OutPackageData,FName & OutCorrectCasePackageName,bool bFailIfLockHeld=false) const
```

Явное объявление · строки 463–463

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251331"></a>

## IAssetRegistryInterface::EnumerateAssets

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 476 · prototype

```
bool IAssetRegistryInterface::EnumerateAssets(const FARFilter & Filter,TFunctionRef<bool (const FAssetData &)> Callback,UE::AssetRegistry::EEnumerateAssetsFlags InEnumerateFlags=UE::AssetRegistry::EEnumerateAssetsFlags::None) const
```

Явное объявление · строки 476–476

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251332"></a>

## IAssetRegistryInterface::RegisterOnAssetsAddedDelegate

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 480 · prototype

```
bool IAssetRegistryInterface::RegisterOnAssetsAddedDelegate(const TFunction<void (TConstArrayView<FAssetData>)> & Function,FDelegateHandle & OutHandle)
```

Явное объявление · строки 480–480

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251333"></a>

## IAssetRegistryInterface::UnregisterOnAssetsAddedDelegate

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 483 · prototype

```
bool IAssetRegistryInterface::UnregisterOnAssetsAddedDelegate(const FDelegateHandle & Handle)
```

Явное объявление · строки 483–483

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251334"></a>

## IAssetRegistryInterface::RegisterOnAssetsRemovedDelegate

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 486 · prototype

```
bool IAssetRegistryInterface::RegisterOnAssetsRemovedDelegate(const TFunction<void (TConstArrayView<FAssetData>)> & Function,FDelegateHandle & OutHandle)
```

Явное объявление · строки 486–486

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251335"></a>

## IAssetRegistryInterface::UnregisterOnAssetsRemovedDelegate

Source/Runtime/CoreUObject/Public/Misc/AssetRegistryInterface.h, строка 489 · prototype

```
bool IAssetRegistryInterface::UnregisterOnAssetsRemovedDelegate(const FDelegateHandle & Handle)
```

Явное объявление · строки 489–489

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251336"></a>

## FChunkDependency::FChunkDependency

Source/Runtime/CoreUObject/Public/Misc/ChunkDependencyInfo.h, строка 23 · function

```
GENERATED_USTRUCT_BODY () FChunkDependency::FChunkDependency()
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-1251337"></a>

## FChunkDependency::FChunkDependency

Source/Runtime/CoreUObject/Public/Misc/ChunkDependencyInfo.h, строка 26 · function

```
FChunkDependency::FChunkDependency(int32 InChunkId,int32 InParentChunkId)
```

AST · строки 26–29

```
27 Инициализирует — : ChunkID(InChunkId) , ParentChunkID(InParentChunkId)
29 Пустое тело функции.
```

<a id="sym-1251338"></a>

## FChunkDependency::operator ==

Source/Runtime/CoreUObject/Public/Misc/ChunkDependencyInfo.h, строка 39 · function

```
bool FChunkDependency::operator ==(const FChunkDependency & RHS) const
```

Результат определяет оператор == для левого операнда ChunkID и правого операнда RHS.ChunkID.

AST · строки 39–42

```
41 Возвращает ChunkID == RHS.ChunkID
```

<a id="sym-1251339"></a>

## FChunkDependencyTreeNode::FChunkDependencyTreeNode

Source/Runtime/CoreUObject/Public/Misc/ChunkDependencyInfo.h, строка 48 · function

```
FChunkDependencyTreeNode::FChunkDependencyTreeNode(int32 InChunkID=0)
```

AST · строки 48–50

```
49 Инициализирует — : ChunkID(InChunkID)
50 Пустое тело функции.
```

<a id="sym-1251340"></a>

## UChunkDependencyInfo::GetOrBuildChunkDependencyGraph

Source/Runtime/CoreUObject/Public/Misc/ChunkDependencyInfo.h, строка 64 · prototype

```
const FChunkDependencyTreeNode * UChunkDependencyInfo::GetOrBuildChunkDependencyGraph(int32 HighestChunk=0,bool bForceRebuild=false)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239160)

Комментарий исходника

```
Will return an existing dependency graph, or build if it necessary
```

<a id="sym-1251341"></a>

## UChunkDependencyInfo::BuildChunkDependencyGraph

Source/Runtime/CoreUObject/Public/Misc/ChunkDependencyInfo.h, строка 67 · prototype

```
const FChunkDependencyTreeNode * UChunkDependencyInfo::BuildChunkDependencyGraph(int32 HighestChunk)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239161)

Комментарий исходника

```
Will create a dependency tree starting with RootTreeNode. If HighestChunk is == 0 it will only add dependencies on 0 for chunks already in the dependencies list
```

<a id="sym-1251342"></a>

## UChunkDependencyInfo::RemoveRedundantChunks

Source/Runtime/CoreUObject/Public/Misc/ChunkDependencyInfo.h, строка 70 · prototype

```
void UChunkDependencyInfo::RemoveRedundantChunks(TArray<int32> & ChunkIDs) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239167)

Комментарий исходника

```
Removes redundant chunks from a chunk list
```

<a id="sym-1251343"></a>

## UChunkDependencyInfo::FindHighestSharedChunk

Source/Runtime/CoreUObject/Public/Misc/ChunkDependencyInfo.h, строка 75 · prototype

```
int32 UChunkDependencyInfo::FindHighestSharedChunk(const TArray<int32> & ChunkIDs) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239168)

Комментарий исходника

```
Given a set of chunk Ids will use the dependencies to find which chunk is shared among all the given chunks.
All chunks should converge to the 0 startup chunk.
Potentially will return a chunk that is not in the given input array
```

<a id="sym-1251344"></a>

## UChunkDependencyInfo::GetChunkDependencies

Source/Runtime/CoreUObject/Public/Misc/ChunkDependencyInfo.h, строка 80 · prototype

```
void UChunkDependencyInfo::GetChunkDependencies(const int32 InChunk,TSet<int32> & OutChunkDependencies) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239169)

Комментарий исходника

```
Returns the chunks that the in chunk depends upon through the parent rules.
```

<a id="sym-1251345"></a>

## UChunkDependencyInfo::PostInitProperties

Source/Runtime/CoreUObject/Public/Misc/ChunkDependencyInfo.h, строка 88 · prototype

```
void UChunkDependencyInfo::PostInitProperties()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239164)

Комментарий исходника

```
Transfers data from the deprecated location [/Script/UnrealEd.ChunkDependencyInfo] and emits a warning in that case
```

<a id="sym-1251346"></a>

## UChunkDependencyInfo::AddChildrenRecursive

Source/Runtime/CoreUObject/Public/Misc/ChunkDependencyInfo.h, строка 91 · prototype

```
void UChunkDependencyInfo::AddChildrenRecursive(FChunkDependencyTreeNode & Node,TArray<FChunkDependency> & DepInfo,TSet<int32> Parents)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239165)

Комментарий исходника

```
Fills out the Dependency Tree starting with Node
```

<a id="sym-1251347"></a>

## FDataValidationContext::FIssue::FIssue

Source/Runtime/CoreUObject/Public/Misc/DataValidation.h, строка 53 · function

```
FDataValidationContext::FIssue::FIssue(TSharedRef<FTokenizedMessage> InTokenizedMessage)
```

AST · строки 53–57

```
54 Инициализирует — : Message() , Severity(InTokenizedMessage->GetSeverity()) , TokenizedMessage(InTokenizedMessage)
57 Пустое тело функции.
```

<a id="sym-1251348"></a>

## FDataValidationContext::FIssue::FIssue

Source/Runtime/CoreUObject/Public/Misc/DataValidation.h, строка 58 · function

```
FDataValidationContext::FIssue::FIssue(const FText & InMessage,EMessageSeverity::Type InSeverity)
```

AST · строки 58–62

```
59 Инициализирует — : Message(InMessage) , Severity(InSeverity) , TokenizedMessage()
62 Пустое тело функции.
```

<a id="sym-1251349"></a>

## FDataValidationContext::FDataValidationContext

Source/Runtime/CoreUObject/Public/Misc/DataValidation.h, строка 65 · prototype

```
FDataValidationContext::FDataValidationContext()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1251350"></a>

## FDataValidationContext::FDataValidationContext

Source/Runtime/CoreUObject/Public/Misc/DataValidation.h, строка 73 · function

```
FDataValidationContext::FDataValidationContext(bool InWasAssetLoadedForValidation,EDataValidationUsecase InUsecase,TConstArrayView<FAssetData> InAssociatedObjects,FName InMessageLogName=UE::DataValidation::MessageLogName)
```

AST · строки 73–82

```
78 Инициализирует — : AssociatedExternalObjects(InAssociatedObjects) , ValidationUsecase(InUsecase) , MessageLogName(InMessageLogName) , bWasAssetLoadedForValidation(InWasAssetLoadedForValidation)
82 Пустое тело функции.
```

<a id="sym-1251351"></a>

## FDataValidationContext::GetValidationUsecase

Source/Runtime/CoreUObject/Public/Misc/DataValidation.h, строка 84 · function

```
EDataValidationUsecase FDataValidationContext::GetValidationUsecase() const
```

AST · строки 84–87

```
86 Возвращает ValidationUsecase
```

<a id="sym-1251352"></a>

## FDataValidationContext::GetAssociatedExternalObjects

Source/Runtime/CoreUObject/Public/Misc/DataValidation.h, строка 94 · function

```
TConstArrayView<FAssetData> FDataValidationContext::GetAssociatedExternalObjects() const
```

AST · строки 94–97

```
96 Возвращает AssociatedExternalObjects
```

<a id="sym-1251353"></a>

## FDataValidationContext::WasAssetLoadedForValidation

Source/Runtime/CoreUObject/Public/Misc/DataValidation.h, строка 104 · function

```
bool FDataValidationContext::WasAssetLoadedForValidation() const
```

AST · строки 104–107

```
106 Возвращает bWasAssetLoadedForValidation
```

<a id="sym-1251354"></a>

## FDataValidationContext::MarkAssetLoadedForValidation

Source/Runtime/CoreUObject/Public/Misc/DataValidation.h, строка 109 · function

```
void FDataValidationContext::MarkAssetLoadedForValidation()
```

Выполняет присваивание bWasAssetLoadedForValidation из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–112

```
111 Записывает в bWasAssetLoadedForValidation значение true
```

<a id="sym-1251355"></a>

## FDataValidationContext::AddMessage

Source/Runtime/CoreUObject/Public/Misc/DataValidation.h, строка 114 · prototype

```
TSharedRef<FTokenizedMessage> FDataValidationContext::AddMessage(const FAssetData & ForAsset,EMessageSeverity::Type InSeverity,FText InText={})
```

[Разбор связанной реализации](symbols-1240.md#sym-1239190)

<a id="sym-1251356"></a>

## FDataValidationContext::AddMessage

Source/Runtime/CoreUObject/Public/Misc/DataValidation.h, строка 115 · prototype

```
TSharedRef<FTokenizedMessage> FDataValidationContext::AddMessage(EMessageSeverity::Type InSeverity,FText InText={})
```

[Разбор связанной реализации](symbols-1240.md#sym-1239191)

<a id="sym-1251357"></a>

## FDataValidationContext::AddMessage

Source/Runtime/CoreUObject/Public/Misc/DataValidation.h, строка 116 · prototype

```
void FDataValidationContext::AddMessage(TSharedRef<FTokenizedMessage> Message)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239189)

<a id="sym-1251358"></a>

## FDataValidationContext::AddWarning

Source/Runtime/CoreUObject/Public/Misc/DataValidation.h, строка 117 · function

```
void FDataValidationContext::AddWarning(const FText & Text)
```

AST · строки 117–117

```
117 Вызывает Issues.Emplace(Text, EMessageSeverity::Warning)
117 Операция — NumWarnings++
```

<a id="sym-1251359"></a>

## FDataValidationContext::AddError

Source/Runtime/CoreUObject/Public/Misc/DataValidation.h, строка 118 · function

```
void FDataValidationContext::AddError(const FText & Text)
```

AST · строки 118–118

```
118 Вызывает Issues.Emplace(Text, EMessageSeverity::Error)
118 Операция — NumErrors++
```

<a id="sym-1251360"></a>

## FDataValidationContext::GetIssues

Source/Runtime/CoreUObject/Public/Misc/DataValidation.h, строка 120 · function

```
const TArray<FIssue> & FDataValidationContext::GetIssues() const
```

Границы Ctags · строки 120–120

```
120 Возвращает Issues
```

<a id="sym-1251361"></a>

## FDataValidationContext::GetNumWarnings

Source/Runtime/CoreUObject/Public/Misc/DataValidation.h, строка 121 · function

```
uint32 FDataValidationContext::GetNumWarnings() const
```

AST · строки 121–121

```
121 Возвращает NumWarnings
```

<a id="sym-1251362"></a>

## FDataValidationContext::GetNumErrors

Source/Runtime/CoreUObject/Public/Misc/DataValidation.h, строка 122 · function

```
uint32 FDataValidationContext::GetNumErrors() const
```

AST · строки 122–122

```
122 Возвращает NumErrors
```

<a id="sym-1251363"></a>

## FDataValidationContext::SplitIssues

Source/Runtime/CoreUObject/Public/Misc/DataValidation.h, строка 124 · prototype

```
void FDataValidationContext::SplitIssues(TArray<FText> & Warnings,TArray<FText> & Errors,TArray<TSharedRef<FTokenizedMessage>> * Messages=nullptr) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239192)

<a id="sym-1251364"></a>

## FDataValidationContext::GetMessageLogName

Source/Runtime/CoreUObject/Public/Misc/DataValidation.h, строка 126 · function

```
FName FDataValidationContext::GetMessageLogName() const
```

AST · строки 126–126

```
126 Возвращает MessageLogName
```

<a id="sym-1251365"></a>

## UE::DataValidation::IFixer::~IFixer

Source/Runtime/CoreUObject/Public/Misc/DataValidation/Fixer.h, строка 22 · prototype

```
UE::DataValidation::IFixer::~IFixer()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1251366"></a>

## UE::DataValidation::IFixer::GetApplicability

Source/Runtime/CoreUObject/Public/Misc/DataValidation/Fixer.h, строка 25 · prototype

```
EFixApplicability UE::DataValidation::IFixer::GetApplicability(int32 FixIndex) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251367"></a>

## UE::DataValidation::IFixer::ApplyFix

Source/Runtime/CoreUObject/Public/Misc/DataValidation/Fixer.h, строка 27 · prototype

```
FFixResult UE::DataValidation::IFixer::ApplyFix(int32 FixIndex)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251368"></a>

## UE::DataValidation::IFixer::WrappedIn

Source/Runtime/CoreUObject/Public/Misc/DataValidation/Fixer.h, строка 34 · function

```
TSharedRef<FixerType> UE::DataValidation::IFixer::WrappedIn(ArgTypes &&...Args)
```

AST · строки 34–37

```
36 Возвращает FixerType::Create(AsShared(), Forward<ArgTypes>(Args)...)
```

<a id="sym-1251369"></a>

## UE::DataValidation::IFixer::CreateToken

Source/Runtime/CoreUObject/Public/Misc/DataValidation/Fixer.h, строка 43 · prototype

```
UE_API TSharedRef<FFixToken> UE::DataValidation::IFixer::CreateToken(const FText & Label)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239193)

Комментарий исходника

```
Creates an FFixToken out of the fix and a given label.
This should generally be preferred over the lower level FFixToken::Create.
```

<a id="sym-1251370"></a>

## FEditorPathHelper::GetEditorPath

Source/Runtime/CoreUObject/Public/Misc/EditorPathHelper.h, строка 16 · prototype

```
FSoftObjectPath FEditorPathHelper::GetEditorPath(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239197)

<a id="sym-1251371"></a>

## FEditorPathHelper::GetEditorPathFromReferencer

Source/Runtime/CoreUObject/Public/Misc/EditorPathHelper.h, строка 17 · prototype

```
FSoftObjectPath FEditorPathHelper::GetEditorPathFromReferencer(const UObject * InObject,const UObject * InReferencer)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239198)

<a id="sym-1251372"></a>

## FEditorPathHelper::GetEditorPathFromEditorPathOwner

Source/Runtime/CoreUObject/Public/Misc/EditorPathHelper.h, строка 18 · prototype

```
FSoftObjectPath FEditorPathHelper::GetEditorPathFromEditorPathOwner(const UObject * InObject,const UObject * InEditorPathOwner)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239199)

<a id="sym-1251373"></a>

## FEditorPathHelper::GetEditorPathOwner

Source/Runtime/CoreUObject/Public/Misc/EditorPathHelper.h, строка 19 · prototype

```
UObject * FEditorPathHelper::GetEditorPathOwner(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239195)

<a id="sym-1251374"></a>

## FEditorPathHelper::IsInEditorPath

Source/Runtime/CoreUObject/Public/Misc/EditorPathHelper.h, строка 20 · prototype

```
bool FEditorPathHelper::IsInEditorPath(const UObject * InEditorPathOwner,const UObject * InObject)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239196)

<a id="sym-1251375"></a>

## FEditorPathHelper::IsEnabled

Source/Runtime/CoreUObject/Public/Misc/EditorPathHelper.h, строка 21 · prototype

```
bool FEditorPathHelper::IsEnabled()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239194)

<a id="sym-1251376"></a>

## IEditorPathObjectInterface::GetEditorPathOwner

Source/Runtime/CoreUObject/Public/Misc/EditorPathObjectInterface.h, строка 33 · prototype

```
UObject * IEditorPathObjectInterface::GetEditorPathOwner() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251377"></a>

## FExclusiveLoadPackageTimeTracker::FScopedPackageTracker::FScopedPackageTracker

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 33 · function

```
FExclusiveLoadPackageTimeTracker::FScopedPackageTracker::FScopedPackageTracker(UPackage * InPackageToTrack)
```

AST · строки 33–37

```
34 Инициализирует — : PackageToTrack(InPackageToTrack)
36 Вызывает FExclusiveLoadPackageTimeTracker::PushLoadPackage(PackageToTrack ? PackageToTrack->GetFName() : NAME_None)
```

<a id="sym-1251378"></a>

## FExclusiveLoadPackageTimeTracker::FScopedPackageTracker::FScopedPackageTracker

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 38 · function

```
FExclusiveLoadPackageTimeTracker::FScopedPackageTracker::FScopedPackageTracker(FName PackageNameToTrack)
```

AST · строки 38–42

```
39 Инициализирует — : PackageToTrack(nullptr)
41 Вызывает FExclusiveLoadPackageTimeTracker::PushLoadPackage(PackageNameToTrack)
```

<a id="sym-1251379"></a>

## FExclusiveLoadPackageTimeTracker::FScopedPackageTracker::~FScopedPackageTracker

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 43 · function

```
FExclusiveLoadPackageTimeTracker::FScopedPackageTracker::~FScopedPackageTracker()
```

Передаёт управление FExclusiveLoadPackageTimeTracker::PopLoadPackage с аргументами PackageToTrack. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает FExclusiveLoadPackageTimeTracker::PopLoadPackage(PackageToTrack)
```

<a id="sym-1251380"></a>

## FExclusiveLoadPackageTimeTracker::FScopedPostLoadTracker::FScopedPostLoadTracker

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 53 · function

```
FExclusiveLoadPackageTimeTracker::FScopedPostLoadTracker::FScopedPostLoadTracker(UObject * InPostLoadObject)
```

AST · строки 53–63

```
55 Если (FExclusiveLoadPackageTimeTracker::PushPostLoad(InPostLoadObject))
57   Записывает в PostLoadObject значение InPostLoadObject
59 Иначе
61   Записывает в PostLoadObject значение nullptr
```

<a id="sym-1251381"></a>

## FExclusiveLoadPackageTimeTracker::FScopedPostLoadTracker::~FScopedPostLoadTracker

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 64 · function

```
FExclusiveLoadPackageTimeTracker::FScopedPostLoadTracker::~FScopedPostLoadTracker()
```

AST · строки 64–70

```
66 Если (PostLoadObject)
68   Вызывает FExclusiveLoadPackageTimeTracker::PopPostLoad(PostLoadObject)
```

<a id="sym-1251382"></a>

## FExclusiveLoadPackageTimeTracker::FScopedEndLoadTracker::FScopedEndLoadTracker

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 77 · function

```
FExclusiveLoadPackageTimeTracker::FScopedEndLoadTracker::FScopedEndLoadTracker()
```

Передаёт управление FExclusiveLoadPackageTimeTracker::PushEndLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–77

```
77 Вызывает FExclusiveLoadPackageTimeTracker::PushEndLoad()
```

<a id="sym-1251383"></a>

## FExclusiveLoadPackageTimeTracker::FScopedEndLoadTracker::~FScopedEndLoadTracker

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 78 · function

```
FExclusiveLoadPackageTimeTracker::FScopedEndLoadTracker::~FScopedEndLoadTracker()
```

Передаёт управление FExclusiveLoadPackageTimeTracker::PopEndLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–78

```
78 Вызывает FExclusiveLoadPackageTimeTracker::PopEndLoad()
```

<a id="sym-1251384"></a>

## FExclusiveLoadPackageTimeTracker::PushLoadPackage

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 82 · function

```
UE_FORCEINLINE_HINT void FExclusiveLoadPackageTimeTracker::PushLoadPackage(FName PackageName)
```

AST · строки 82–87

```
84 Ветка препроцессора — #if WITH_LOADPACKAGE_TIME_TRACKER
85   Вызывает Get().InternalPushLoadPackage(PackageName)
```

<a id="sym-1251385"></a>

## FExclusiveLoadPackageTimeTracker::PopLoadPackage

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 90 · function

```
UE_FORCEINLINE_HINT void FExclusiveLoadPackageTimeTracker::PopLoadPackage(UPackage * LoadedPackage)
```

AST · строки 90–95

```
92 Ветка препроцессора — #if WITH_LOADPACKAGE_TIME_TRACKER
93   Вызывает Get().InternalPopLoadPackage(LoadedPackage, nullptr)
```

<a id="sym-1251386"></a>

## FExclusiveLoadPackageTimeTracker::PushPostLoad

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 98 · function

```
bool FExclusiveLoadPackageTimeTracker::PushPostLoad(UObject * PostLoadObject)
```

AST · строки 98–108

```
100 Ветка препроцессора — #if WITH_LOADPACKAGE_TIME_TRACKER
101   Если (PostLoadObject && PostLoadObject->IsAsset())
103     Вызывает Get().InternalPushLoadPackage(PostLoadObject->GetOutermost()->GetFName())
104     Возвращает true
107 Возвращает false
```

<a id="sym-1251387"></a>

## FExclusiveLoadPackageTimeTracker::PopPostLoad

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 111 · function

```
UE_FORCEINLINE_HINT void FExclusiveLoadPackageTimeTracker::PopPostLoad(UObject * PostLoadObject)
```

AST · строки 111–116

```
113 Ветка препроцессора — #if WITH_LOADPACKAGE_TIME_TRACKER
114   Вызывает Get().InternalPopLoadPackage(nullptr, PostLoadObject)
```

<a id="sym-1251388"></a>

## FExclusiveLoadPackageTimeTracker::PushEndLoad

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 119 · function

```
void FExclusiveLoadPackageTimeTracker::PushEndLoad()
```

AST · строки 119–125

```
121 Ветка препроцессора — #if WITH_LOADPACKAGE_TIME_TRACKER
122   Объявляет — FExclusiveLoadPackageTimeTracker& Instance = Get();
123   Вызывает Instance.InternalPushLoadPackage(Instance.EndLoadName)
```

<a id="sym-1251389"></a>

## FExclusiveLoadPackageTimeTracker::PopEndLoad

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 128 · function

```
UE_FORCEINLINE_HINT void FExclusiveLoadPackageTimeTracker::PopEndLoad()
```

AST · строки 128–133

```
130 Ветка препроцессора — #if WITH_LOADPACKAGE_TIME_TRACKER
131   Вызывает Get().InternalPopLoadPackage(nullptr, nullptr)
```

<a id="sym-1251390"></a>

## FExclusiveLoadPackageTimeTracker::DumpReport

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 136 · function

```
UE_FORCEINLINE_HINT void FExclusiveLoadPackageTimeTracker::DumpReport(const TArray<FString> & Args)
```

AST · строки 136–141

```
138 Ветка препроцессора — #if WITH_LOADPACKAGE_TIME_TRACKER
139   Вызывает Get().InternalDumpReport(Args)
```

<a id="sym-1251391"></a>

## FExclusiveLoadPackageTimeTracker::ResetReport

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 144 · function

```
UE_FORCEINLINE_HINT void FExclusiveLoadPackageTimeTracker::ResetReport()
```

AST · строки 144–149

```
146 Ветка препроцессора — #if WITH_LOADPACKAGE_TIME_TRACKER
147   Вызывает Get().InternalResetReport()
```

<a id="sym-1251392"></a>

## FExclusiveLoadPackageTimeTracker::GetExclusiveLoadTime

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 152 · function

```
double FExclusiveLoadPackageTimeTracker::GetExclusiveLoadTime(FName PackageName)
```

AST · строки 152–159

```
154 Ветка препроцессора — #if WITH_LOADPACKAGE_TIME_TRACKER
155   Возвращает Get().InternalGetExclusiveLoadTime(PackageName)
156   Ветка препроцессора — #else
157     Возвращает 0
```

<a id="sym-1251393"></a>

## FExclusiveLoadPackageTimeTracker::GetInclusiveLoadTime

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 162 · function

```
double FExclusiveLoadPackageTimeTracker::GetInclusiveLoadTime(FName PackageName)
```

AST · строки 162–169

```
164 Ветка препроцессора — #if WITH_LOADPACKAGE_TIME_TRACKER
165   Возвращает Get().InternalGetInclusiveLoadTime(PackageName)
166   Ветка препроцессора — #else
167     Возвращает 0
```

<a id="sym-1251394"></a>

## FExclusiveLoadPackageTimeTracker::FLoadTime::FLoadTime

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 186 · function

```
FExclusiveLoadPackageTimeTracker::FLoadTime::FLoadTime()
```

AST · строки 186–188

```
187 Инициализирует — : ExclusiveTime(0), InclusiveTime(0), LastStartTime(0), OriginalStartTime(0)
188 Пустое тело функции.
```

<a id="sym-1251395"></a>

## FExclusiveLoadPackageTimeTracker::FLoadTime::FLoadTime

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 190 · function

```
FExclusiveLoadPackageTimeTracker::FLoadTime::FLoadTime(FName InName,double InStartTime)
```

AST · строки 190–192

```
191 Инициализирует — : TimeName(InName), ExclusiveTime(0), InclusiveTime(0), LastStartTime(InStartTime), OriginalStartTime(InStartTime)
192 Пустое тело функции.
```

<a id="sym-1251396"></a>

## FExclusiveLoadPackageTimeTracker::FLoadTime::FLoadTime

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 194 · function

```
FExclusiveLoadPackageTimeTracker::FLoadTime::FLoadTime(FName InName,FName InAssetClass,double InExclusive,double InInclusive)
```

AST · строки 194–196

```
195 Инициализирует — : TimeName(InName), ExclusiveTime(InExclusive), InclusiveTime(InInclusive), LastStartTime(0), OriginalStartTime(0)
196 Пустое тело функции.
```

<a id="sym-1251397"></a>

## FExclusiveLoadPackageTimeTracker::Get

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 199 · function

```
FExclusiveLoadPackageTimeTracker & FExclusiveLoadPackageTimeTracker::Get()
```

Границы Ctags · строки 199–205

```
201 Если (TrackerInstance)
202   Возвращает *TrackerInstance
203 Иначе
204   Возвращает Construct()
```

<a id="sym-1251398"></a>

## FExclusiveLoadPackageTimeTracker::FExclusiveLoadPackageTimeTracker

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 207 · prototype

```
FExclusiveLoadPackageTimeTracker::FExclusiveLoadPackageTimeTracker()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239201)

<a id="sym-1251399"></a>

## FExclusiveLoadPackageTimeTracker::Construct

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 208 · prototype

```
FExclusiveLoadPackageTimeTracker & FExclusiveLoadPackageTimeTracker::Construct()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239202)

<a id="sym-1251400"></a>

## FExclusiveLoadPackageTimeTracker::InternalPushLoadPackage

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 211 · prototype

```
void FExclusiveLoadPackageTimeTracker::InternalPushLoadPackage(FName PackageName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239203)

Комментарий исходника

```
Starts a time for the specified package name.
```

<a id="sym-1251401"></a>

## FExclusiveLoadPackageTimeTracker::InternalPopLoadPackage

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 214 · prototype

```
void FExclusiveLoadPackageTimeTracker::InternalPopLoadPackage(UPackage * LoadedPackage,UObject * LoadedAsset)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239204)

Комментарий исходника

```
Records a time and stats for the loaded package. Optionally provide the loaded asset if it is known, otherwise the asset in the package is detected.
```

<a id="sym-1251402"></a>

## FExclusiveLoadPackageTimeTracker::InternalDumpReport

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 217 · prototype

```
void FExclusiveLoadPackageTimeTracker::InternalDumpReport(const TArray<FString> & Args) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239206)

Комментарий исходника

```
Displays the data gathered in various ways.
```

<a id="sym-1251403"></a>

## FExclusiveLoadPackageTimeTracker::InternalResetReport

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 220 · prototype

```
void FExclusiveLoadPackageTimeTracker::InternalResetReport()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239216)

Комментарий исходника

```
Resets the data
```

<a id="sym-1251404"></a>

## FExclusiveLoadPackageTimeTracker::InternalGetExclusiveLoadTime

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 223 · prototype

```
double FExclusiveLoadPackageTimeTracker::InternalGetExclusiveLoadTime(FName PackageName) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239217)

Комментарий исходника

```
Returns the load time for the specified package, excluding its dependencies
```

<a id="sym-1251405"></a>

## FExclusiveLoadPackageTimeTracker::InternalGetInclusiveLoadTime

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 226 · prototype

```
double FExclusiveLoadPackageTimeTracker::InternalGetInclusiveLoadTime(FName PackageName) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239218)

Комментарий исходника

```
Returns the load time for the specified package, including its dependencies
```

<a id="sym-1251406"></a>

## FExclusiveLoadPackageTimeTracker::IsPackageLoadTime

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 229 · prototype

```
bool FExclusiveLoadPackageTimeTracker::IsPackageLoadTime(const FLoadTime & Time) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239219)

Комментарий исходника

```
Used to determine if a time is for a package and not for endload
```

<a id="sym-1251407"></a>

## FExclusiveLoadPackageTimeTracker::DumpReportCommandHandler

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 232 · prototype

```
void FExclusiveLoadPackageTimeTracker::DumpReportCommandHandler(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239220)

Комментарий исходника

```
Handler for the DumpReportCommand
```

<a id="sym-1251408"></a>

## FExclusiveLoadPackageTimeTracker::ResetReportCommandHandler

Source/Runtime/CoreUObject/Public/Misc/ExclusiveLoadPackageTimeTracker.h, строка 235 · prototype

```
void FExclusiveLoadPackageTimeTracker::ResetReportCommandHandler(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239221)

Комментарий исходника

```
Handler for the ResetReportCommand
```

<a id="sym-1251409"></a>

## IHotReloadInterface::GetPtr

Source/Runtime/CoreUObject/Public/Misc/HotReloadInterface.h, строка 44 · function

```
IHotReloadInterface * IHotReloadInterface::GetPtr()
```

AST · строки 44–48

```
46 Объявляет — static FName HotReload("HotReload");
47 Возвращает FModuleManager::GetModulePtr<IHotReloadInterface>(HotReload)
```

<a id="sym-1251410"></a>

## IHotReloadInterface::SaveConfig

Source/Runtime/CoreUObject/Public/Misc/HotReloadInterface.h, строка 53 · prototype

```
void IHotReloadInterface::SaveConfig()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251411"></a>

## IHotReloadInterface::GetModuleCompileMethod

Source/Runtime/CoreUObject/Public/Misc/HotReloadInterface.h, строка 61 · prototype

```
FString IHotReloadInterface::GetModuleCompileMethod(FName InModuleName)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251412"></a>

## IHotReloadInterface::RecompileModule

Source/Runtime/CoreUObject/Public/Misc/HotReloadInterface.h, строка 70 · prototype

```
bool IHotReloadInterface::RecompileModule(const FName InModuleName,FOutputDevice & Ar,ERecompileModuleFlags Flags)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251413"></a>

## IHotReloadInterface::IsCurrentlyCompiling

Source/Runtime/CoreUObject/Public/Misc/HotReloadInterface.h, строка 75 · prototype

```
bool IHotReloadInterface::IsCurrentlyCompiling() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251414"></a>

## IHotReloadInterface::RequestStopCompilation

Source/Runtime/CoreUObject/Public/Misc/HotReloadInterface.h, строка 80 · prototype

```
void IHotReloadInterface::RequestStopCompilation()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251415"></a>

## IHotReloadInterface::DoHotReloadFromEditor

Source/Runtime/CoreUObject/Public/Misc/HotReloadInterface.h, строка 89 · prototype

```
ECompilationResult::Type IHotReloadInterface::DoHotReloadFromEditor(EHotReloadFlags Flags)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251416"></a>

## IHotReloadInterface::RebindPackages

Source/Runtime/CoreUObject/Public/Misc/HotReloadInterface.h, строка 100 · prototype

```
ECompilationResult::Type IHotReloadInterface::RebindPackages(const TArray<UPackage * > & Packages,EHotReloadFlags Flags,FOutputDevice & Ar)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251417"></a>

## IHotReloadInterface::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/Misc/HotReloadInterface.h, строка 107 · prototype

```
IHotReloadInterface::DECLARE_MULTICAST_DELEGATE_OneParam(FModuleCompilerStartedEvent,bool)
```

Явное объявление · строки 107–107

```
Объявляет многоадресный делегат. Аргументы объявления — (FModuleCompilerStartedEvent,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1251418"></a>

## IHotReloadInterface::OnModuleCompilerStarted

Source/Runtime/CoreUObject/Public/Misc/HotReloadInterface.h, строка 108 · prototype

```
FModuleCompilerStartedEvent & IHotReloadInterface::OnModuleCompilerStarted()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251419"></a>

## IHotReloadInterface::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/CoreUObject/Public/Misc/HotReloadInterface.h, строка 118 · prototype

```
IHotReloadInterface::DECLARE_MULTICAST_DELEGATE_ThreeParams(FModuleCompilerFinishedEvent,const FString &,ECompilationResult::Type,bool)
```

Явное объявление · строки 118–118

```
Объявляет многоадресный делегат. Аргументы объявления — (FModuleCompilerFinishedEvent,const FString &,ECompilationResult::Type,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1251420"></a>

## IHotReloadInterface::OnModuleCompilerFinished

Source/Runtime/CoreUObject/Public/Misc/HotReloadInterface.h, строка 119 · prototype

```
FModuleCompilerFinishedEvent & IHotReloadInterface::OnModuleCompilerFinished()
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251421"></a>

## IHotReloadInterface::IsAnyGameModuleLoaded

Source/Runtime/CoreUObject/Public/Misc/HotReloadInterface.h, строка 124 · prototype

```
bool IHotReloadInterface::IsAnyGameModuleLoaded()
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251422"></a>

## ITransactionObjectAnnotation::~ITransactionObjectAnnotation

Source/Runtime/CoreUObject/Public/Misc/ITransactionObjectAnnotation.h, строка 21 · prototype

```
ITransactionObjectAnnotation::~ITransactionObjectAnnotation()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1251423"></a>

## ITransactionObjectAnnotation::AddReferencedObjects

Source/Runtime/CoreUObject/Public/Misc/ITransactionObjectAnnotation.h, строка 22 · prototype

```
void ITransactionObjectAnnotation::AddReferencedObjects(class FReferenceCollector & Collector)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251424"></a>

## ITransactionObjectAnnotation::Serialize

Source/Runtime/CoreUObject/Public/Misc/ITransactionObjectAnnotation.h, строка 23 · prototype

```
void ITransactionObjectAnnotation::Serialize(class FArchive & Ar)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251425"></a>

## ITransactionObjectAnnotation::SupportsAdditionalObjectChanges

Source/Runtime/CoreUObject/Public/Misc/ITransactionObjectAnnotation.h, строка 25 · function

```
bool ITransactionObjectAnnotation::SupportsAdditionalObjectChanges() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-1251426"></a>

## ITransactionObjectAnnotation::ComputeAdditionalObjectChanges

Source/Runtime/CoreUObject/Public/Misc/ITransactionObjectAnnotation.h, строка 26 · function

```
void ITransactionObjectAnnotation::ComputeAdditionalObjectChanges(const ITransactionObjectAnnotation * OriginalAnnotation,TMap<UObject *,FTransactionObjectChange> & OutAdditionalObjectChanges)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1251427"></a>

## UE::PackageName::IMountPoint::GetLongPackageName

Source/Runtime/CoreUObject/Public/Misc/MountPoint.h, строка 43 · prototype

```
FStringView UE::PackageName::IMountPoint::GetLongPackageName() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251428"></a>

## UE::PackageName::IMountPoint::GetLocalPathStandard

Source/Runtime/CoreUObject/Public/Misc/MountPoint.h, строка 53 · prototype

```
FStringView UE::PackageName::IMountPoint::GetLocalPathStandard() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251429"></a>

## UE::PackageName::IMountPoint::GetLocalPathAbsolute

Source/Runtime/CoreUObject/Public/Misc/MountPoint.h, строка 63 · prototype

```
FStringView UE::PackageName::IMountPoint::GetLocalPathAbsolute() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251430"></a>

## UE::PackageName::IMountPoint::IsRemovable

Source/Runtime/CoreUObject/Public/Misc/MountPoint.h, строка 69 · prototype

```
bool UE::PackageName::IMountPoint::IsRemovable() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251431"></a>

## UE::PackageName::IMountPoint::IsReadOnly

Source/Runtime/CoreUObject/Public/Misc/MountPoint.h, строка 75 · prototype

```
bool UE::PackageName::IMountPoint::IsReadOnly() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251432"></a>

## UE::PackageName::IMountPoint::IsMounted

Source/Runtime/CoreUObject/Public/Misc/MountPoint.h, строка 82 · prototype

```
bool UE::PackageName::IMountPoint::IsMounted() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251433"></a>

## UE::PackageName::IMountPoint::AsFMountPoint

Source/Runtime/CoreUObject/Public/Misc/MountPoint.h, строка 89 · prototype

```
FMountPoint * UE::PackageName::IMountPoint::AsFMountPoint()
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1251434"></a>

## FNotifyHook::NotifyPreChange

Source/Runtime/CoreUObject/Public/Misc/NotifyHook.h, строка 18 · function

```
void FNotifyHook::NotifyPreChange(FProperty * PropertyAboutToChange)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1251435"></a>

## FNotifyHook::NotifyPostChange

Source/Runtime/CoreUObject/Public/Misc/NotifyHook.h, строка 19 · function

```
void FNotifyHook::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1251436"></a>

## FNotifyHook::NotifyPreChange

Source/Runtime/CoreUObject/Public/Misc/NotifyHook.h, строка 20 · prototype

```
void FNotifyHook::NotifyPreChange(class FEditPropertyChain * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239248)

<a id="sym-1251437"></a>

## FNotifyHook::NotifyPostChange

Source/Runtime/CoreUObject/Public/Misc/NotifyHook.h, строка 21 · prototype

```
void FNotifyHook::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,class FEditPropertyChain * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239249)

<a id="sym-1251438"></a>

## PackageAccessTracking_Private::FTrackedData::FTrackedData

Source/Runtime/CoreUObject/Public/Misc/PackageAccessTracking.h, строка 69 · prototype

```
PackageAccessTracking_Private::FTrackedData::FTrackedData(FName PackageNameIn,FName InOpName,FName InCookResultProjection,const ITargetPlatform * InTargetPlatform,const UObject * InObject)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239251)

Комментарий исходника

```
Standard constructor; sets variables from DirectData passed to a FPackageAccessRefScope.
```

<a id="sym-1251439"></a>

## PackageAccessTracking_Private::FTrackedData::FTrackedData

Source/Runtime/CoreUObject/Public/Misc/PackageAccessTracking.h, строка 73 · prototype

```
PackageAccessTracking_Private::FTrackedData::FTrackedData(FName InPackageName,FName InOpName,FName InBuildOpName,FName InCookResultProjection,const ITargetPlatform * InTargetPlatform,const UObject * InObject)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239252)

Комментарий исходника

```
Direct-init constructor; copies all fields as-is without recomputing BuildOpName via IsBuildOpName.
```

<a id="sym-1251440"></a>

## PackageAccessTracking_Private::FTrackedData::FTrackedData

Source/Runtime/CoreUObject/Public/Misc/PackageAccessTracking.h, строка 77 · prototype

```
PackageAccessTracking_Private::FTrackedData::FTrackedData(FTrackedData & DirectData,FTrackedData * OuterAccumulatedData)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239253)

Комментарий исходника

```
Accumulating constructor; sets new AccumulatedData by combining DirectData with Outer's AccumulatedData.
```

<a id="sym-1251441"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope

Source/Runtime/CoreUObject/Public/Misc/PackageAccessTracking.h, строка 90 · prototype

```
PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope(FName InPackageName,FName InOpName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239261)

<a id="sym-1251442"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope

Source/Runtime/CoreUObject/Public/Misc/PackageAccessTracking.h, строка 91 · prototype

```
PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope(const UObject * InObject,FName InOpName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239262)

<a id="sym-1251443"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope

Source/Runtime/CoreUObject/Public/Misc/PackageAccessTracking.h, строка 92 · prototype

```
PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope(FName InOpName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239263)

<a id="sym-1251444"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope

Source/Runtime/CoreUObject/Public/Misc/PackageAccessTracking.h, строка 93 · prototype

```
PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope(const ITargetPlatform * InTargetPlatform)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239264)

<a id="sym-1251445"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope

Source/Runtime/CoreUObject/Public/Misc/PackageAccessTracking.h, строка 98 · prototype

```
PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope(ECookResultProjectionType,FName InCookResultProjection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1251446"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::~FPackageAccessRefScope

Source/Runtime/CoreUObject/Public/Misc/PackageAccessTracking.h, строка 100 · prototype

```
PackageAccessTracking_Private::FPackageAccessRefScope::~FPackageAccessRefScope()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239266)

<a id="sym-1251447"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::SetPackageName

Source/Runtime/CoreUObject/Public/Misc/PackageAccessTracking.h, строка 102 · prototype

```
void PackageAccessTracking_Private::FPackageAccessRefScope::SetPackageName(FName InPackageName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239267)

<a id="sym-1251448"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::GetPackageName

Source/Runtime/CoreUObject/Public/Misc/PackageAccessTracking.h, строка 104 · function

```
UE_FORCEINLINE_HINT FName PackageAccessTracking_Private::FPackageAccessRefScope::GetPackageName() const
```

AST · строки 104–104

```
104 Возвращает DirectData.PackageName
```

<a id="sym-1251449"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::GetOpName

Source/Runtime/CoreUObject/Public/Misc/PackageAccessTracking.h, строка 105 · function

```
UE_FORCEINLINE_HINT FName PackageAccessTracking_Private::FPackageAccessRefScope::GetOpName() const
```

AST · строки 105–105

```
105 Возвращает DirectData.OpName
```

<a id="sym-1251450"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::GetOuter

Source/Runtime/CoreUObject/Public/Misc/PackageAccessTracking.h, строка 106 · function

```
UE_FORCEINLINE_HINT FPackageAccessRefScope * PackageAccessTracking_Private::FPackageAccessRefScope::GetOuter() const
```

AST · строки 106–106

```
106 Возвращает Outer
```

<a id="sym-1251451"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::GetTargetPlatform

Source/Runtime/CoreUObject/Public/Misc/PackageAccessTracking.h, строка 107 · function

```
UE_FORCEINLINE_HINT const ITargetPlatform * PackageAccessTracking_Private::FPackageAccessRefScope::GetTargetPlatform() const
```

AST · строки 107–107

```
107 Возвращает DirectData.TargetPlatform
```

<a id="sym-1251452"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::GetCurrentThreadScope

Source/Runtime/CoreUObject/Public/Misc/PackageAccessTracking.h, строка 109 · prototype

```
FPackageAccessRefScope * PackageAccessTracking_Private::FPackageAccessRefScope::GetCurrentThreadScope()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239268)

<a id="sym-1251453"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::GetCurrentThreadAccumulatedData

Source/Runtime/CoreUObject/Public/Misc/PackageAccessTracking.h, строка 110 · prototype

```
FTrackedData * PackageAccessTracking_Private::FPackageAccessRefScope::GetCurrentThreadAccumulatedData()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239269)

<a id="sym-1251454"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope

Source/Runtime/CoreUObject/Public/Misc/PackageAccessTracking.h, строка 112 · prototype

```
PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope(FName InPackageName,FName InOpName,FName InCookResultProjection,const ITargetPlatform * InTargetPlatform,const UObject * InObject)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239260)

<a id="sym-1251455"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::FInheritedContextTag::FInheritedContextTag

Source/Runtime/CoreUObject/Public/Misc/PackageAccessTracking.h, строка 116 · prototype

```
PackageAccessTracking_Private::FPackageAccessRefScope::FInheritedContextTag::FInheritedContextTag()
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1251456"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope

Source/Runtime/CoreUObject/Public/Misc/PackageAccessTracking.h, строка 117 · prototype

```
PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope(FInheritedContextTag,FName InPackageName,FName InOpName,FName InBuildOpName,FName InCookResultProjection,const UObject * InObject,const ITargetPlatform * InTargetPlatform)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239259)

<a id="sym-1251457"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::GetInheritedContextExtension

Source/Runtime/CoreUObject/Public/Misc/PackageAccessTracking.h, строка 123 · prototype

```
UE::FInheritedContextExtension & PackageAccessTracking_Private::FPackageAccessRefScope::GetInheritedContextExtension()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239254)

Комментарий исходника

```
Extension factory (lambdas inside have private access)
```

<a id="sym-1251458"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 32 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPackageName,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1251459"></a>

## FPackageName::FormatErrorAsString

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 72 · prototype

```
FString FPackageName::FormatErrorAsString(FStringView InPath,EErrorCode ErrorCode)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239459)

Комментарий исходника

```
Return a user-readable string for the error code returned from a FPackageName function

@param InPath the path that was passed to the convert function
@param ErrorCode The error code returned from the convert function
```

<a id="sym-1251460"></a>

## FPackageName::FormatErrorAsText

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 80 · prototype

```
FText FPackageName::FormatErrorAsText(FStringView InPath,EErrorCode ErrorCode)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239460)

Комментарий исходника

```
Return a user-readable string for the error code returned from a FPackageName function

@param InPath the path that was passed to the convert function
@param ErrorCode The error code returned from the convert function
```

<a id="sym-1251461"></a>

## FPackageName::ConvertToLongScriptPackageName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 88 · prototype

```
FString FPackageName::ConvertToLongScriptPackageName(const TCHAR * InShortName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239360)

Комментарий исходника

```
Helper function for converting short to long script package name (InputCore -> /Script/InputCore)

@param InShortName Short package name.
@return Long package name.
```

<a id="sym-1251462"></a>

## FPackageName::GetModuleScriptPackageName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 91 · prototype

```
FName FPackageName::GetModuleScriptPackageName(FName ModuleName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239358)

Комментарий исходника

```
Return the LongPackageName of module's native script package. Does not check whether module is native.
```

<a id="sym-1251463"></a>

## FPackageName::GetModuleScriptPackageName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 92 · prototype

```
FString FPackageName::GetModuleScriptPackageName(FStringView ModuleName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239357)

<a id="sym-1251464"></a>

## FPackageName::TryConvertScriptPackageNameToModuleName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 94 · prototype

```
bool FPackageName::TryConvertScriptPackageNameToModuleName(FStringView PackageName,FStringView & OutModuleName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239359)

Комментарий исходника

```
If PackageName is a script package (/Script/<ModuleName>), return true and set OutModuleName=<ModuleName>
```

<a id="sym-1251465"></a>

## FPackageName::RegisterShortPackageNamesForUObjectModules

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 99 · prototype

```
void FPackageName::RegisterShortPackageNamesForUObjectModules()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239361)

Комментарий исходника

```
Registers all short package names found in ini files.
```

<a id="sym-1251466"></a>

## FPackageName::FindScriptPackageName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 107 · prototype

```
FName * FPackageName::FindScriptPackageName(FName InShortName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239362)

Комментарий исходника

```
Finds long script package name associated with a short package name.

@param InShortName Short script package name.
@return Long script package name (/Script/Package) associated with short name or NULL.
```

<a id="sym-1251467"></a>

## FPackageName::TryConvertFilenameToLongPackageName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 119 · prototype

```
bool FPackageName::TryConvertFilenameToLongPackageName(const FString & InFilename,FString & OutPackageName,FString * OutFailureReason=nullptr,const EConvertFlags Flags=EConvertFlags::None)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239312)

Комментарий исходника

```
Tries to convert the supplied relative or absolute filename to a long package name/path starting with a root like
/game This works on both package names and directories, and it does not validate that it actually exists on disk.

@param InFilename Filename to convert.
@param OutPackageName The resulting long package name if the conversion was successful.
@param OutFailureReason Description of an error if the conversion failed.
@param Flags Modifies the behaviour of how filename conversions are applied.
@return Returns true if the supplied filename properly maps to one of the long package roots.
```

<a id="sym-1251468"></a>

## FPackageName::TryConvertFilenameToLongPackageName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 121 · prototype

```
bool FPackageName::TryConvertFilenameToLongPackageName(FStringView InFilename,FStringBuilderBase & OutPackageName,FStringBuilderBase * OutFailureReason=nullptr,const EConvertFlags Flags=EConvertFlags::None)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239313)

<a id="sym-1251469"></a>

## FPackageName::FilenameToLongPackageName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 132 · prototype

```
FString FPackageName::FilenameToLongPackageName(const FString & InFilename)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239314)

Комментарий исходника

```
Converts the supplied filename to long package name.
Throws a fatal error if the conversion is not successful.

@param InFilename Filename to convert.
@return Long package name.
```

<a id="sym-1251470"></a>

## FPackageName::TryConvertLongPackageNameToFilename

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 142 · prototype

```
bool FPackageName::TryConvertLongPackageNameToFilename(const FString & InLongPackageName,FString & OutFilename,const FString & InExtension=TEXT (""))
```

[Разбор связанной реализации](symbols-1240.md#sym-1239315)

Комментарий исходника

```
Tries to convert a long package name to a file name with the supplied extension.
This can be called on package paths as well, provide no extension in that case

@param InLongPackageName Long Package Name
@param InExtension Package extension.
@return Package filename.
```

<a id="sym-1251471"></a>

## FPackageName::TryConvertLongPackageNameToFilename

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 143 · prototype

```
bool FPackageName::TryConvertLongPackageNameToFilename(FStringView InLongPackageName,FString & OutFilename,FStringView InExtension={})
```

[Разбор связанной реализации](symbols-1240.md#sym-1239316)

<a id="sym-1251472"></a>

## FPackageName::TryConvertToMountedPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 157 · prototype

```
bool FPackageName::TryConvertToMountedPath(FStringView InPath,FString * OutLocalPathNoExtension,FString * OutPackageName,FString * OutObjectName,FString * OutSubObjectName,FString * OutExtension,EFlexNameType * OutFlexNameType=nullptr,EErrorCode * OutFailureReason=nullptr)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239318)

Комментарий исходника

```
Find the MountPoint for a LocalPath, LongPackageName, or ObjectPath and return its elements. Use this function instead of TryConvertFilenameToLongPackageName or
TryConvertLongPackageNameToFilename if you need to handle InPaths that might be ObjectPaths.
@param InPath					The LocalPath (with path,name,extension), PackageName, or ObjectPath we want to 
@param OutLocalPathNoExtension	If non-null, will be set to the LocalPath with path and basename but not extension, or empty string if input was not mounted
@param OutPackageName			If non-null, will be set to the LongPackageName, or empty string if input was not mounted
@param OutObjectName				If non-null, will be set to the ObjectName, or empty string if the input was a LocalPath or PackageName or was not mounted
@param OutSubObjectName			If non-null, will be set to the SubObjectName, or empty string if the input was a LocalPath or PackageName or was not mounted
@param OutExtension				If non-null, will be set to the LocalPath's extension, or empty string if the input was not a LocalPath or was not mounted
@param OutFlexNameType			If non-null, will be set to the FlexNameType of InPath.
@param OutFailureReason			If non-null, will be set to the reason InPath could not be converted, or to EErrorCode::Unknown if the function was successful.
```

<a id="sym-1251473"></a>

## FPackageName::LongPackageNameToFilename

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 167 · prototype

```
FString FPackageName::LongPackageNameToFilename(const FString & InLongPackageName,const FString & InExtension=TEXT (""))
```

[Разбор связанной реализации](symbols-1240.md#sym-1239317)

Комментарий исходника

```
Converts a long package name to a file name with the supplied extension.
Throws a fatal error if the conversion is not successful.

@param InLongPackageName Long Package Name
@param InExtension Package extension.
@return Package filename.
```

<a id="sym-1251474"></a>

## FPackageName::GetLongPackagePath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 176 · prototype

```
FString FPackageName::GetLongPackagePath(const FString & InLongPackageName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239319)

Комментарий исходника

```
Returns the path to the specified package, excluding the short package name
e.g. given /Game/Maps/MyMap returns /Game/Maps

@param InLongPackageName Long Package Name.
@return The path containing the specified package.
```

<a id="sym-1251475"></a>

## FPackageName::GetLongPackageAssetName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 184 · prototype

```
FString FPackageName::GetLongPackageAssetName(const FString & InLongPackageName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239326)

Комментарий исходника

```
Returns the clean asset name for the specified package, same as GetShortName

@param InLongPackageName Long Package Name
@return Clean asset name.
```

<a id="sym-1251476"></a>

## FPackageName::SplitFullObjectPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 199 · prototype

```
void FPackageName::SplitFullObjectPath(const FString & InFullObjectPath,FString & OutClassName,FString & OutPackageName,FString & OutObjectName,FString & OutSubObjectName,bool bDetectClassName=true)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239320)

Комментарий исходника

```
Split a full object path (Class /Path/To/A/Package.Object:Subobject1.Subobject2) into its constituent pieces
 
@param InFullObjectPath  Full object path we want to split
@param OutClassName      The extracted class name (Class)
@param OutPackageName    The extracted package name (/Path/To/A/Package)
@param OutObjectName     The extracted object name (Object)
@param OutSubObjectName  The extracted subobject name (Subobject1.Subobject2) - Note: nested subobjects are not split
@param bDetectClassName  If true, the optional Class will be detected and separated based on a space.
                         If false, and there is a space, the space and text before it will be included in the
                         other names. Spaces in those names is invalid, but some code ignores the
                         invalidity in ObjectName if it only cares about packageName.
```

<a id="sym-1251477"></a>

## FPackageName::SplitFullObjectPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 201 · prototype

```
void FPackageName::SplitFullObjectPath(FStringView InFullObjectPath,FStringView & OutClassName,FStringView & OutPackageName,FStringView & OutObjectName,FStringView & OutSubObjectName,bool bDetectClassName=true)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239321)

<a id="sym-1251478"></a>

## FPackageName::SplitFullObjectPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 218 · prototype

```
void FPackageName::SplitFullObjectPath(const FString & InFullObjectPath,FString & OutClassName,FString & OutPackageName,FString & OutObjectName,TArray<FString> & OutSubobjectNames,bool bDetectClassName=true)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239323)

Комментарий исходника

```
Split a full object path (Class /Path/To/A/Package.Object:Subobject1.Subobject2) into its constituent pieces.
All subobjects are split individually and stored in an array.

@param InFullObjectPath  Full object path we want to split
@param OutClassName      The extracted class name (Class)
@param OutPackageName    The extracted package name (/Path/To/A/Package)
@param OutSubobjectNames The extracted object name (Object)
@param OutSubObjectName  The extracted subobject names (Subobject1 and Subobject2)
@param bDetectClassName  If true, the optional Class will be detected and separated based on a space.
                         If false, and there is a space, the space and text before it will be included in the
                         other names. Spaces in those names is invalid, but some code ignores the
                         invalidity in ObjectName if it only cares about packageName.
```

<a id="sym-1251479"></a>

## FPackageName::SplitFullObjectPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 220 · prototype

```
void FPackageName::SplitFullObjectPath(FStringView InFullObjectPath,FStringView & OutClassName,FStringView & OutPackageName,FStringView & OutObjectName,TArray<FStringView> & OutSubobjectNames,bool bDetectClassName=true)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239324)

<a id="sym-1251480"></a>

## FPackageName::IsValidLongPackageName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 231 · prototype

```
bool FPackageName::IsValidLongPackageName(FStringView InLongPackageName,bool bIncludeReadOnlyRoots=false,EErrorCode * OutReason=nullptr)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239332)

Комментарий исходника

```
Returns true if the path starts with a valid root (i.e. /Game/, /Engine/, etc) and contains no illegal characters.

@param InLongPackageName			The package name to test
@param bIncludeReadOnlyRoots		If true, will include roots that you should not save to. (/Temp/, /Script/)
@param OutReason					When returning false, this will provide a description of what was wrong with the name.
@return							true if a valid long package name
```

<a id="sym-1251481"></a>

## FPackageName::IsValidLongPackageName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 232 · prototype

```
bool FPackageName::IsValidLongPackageName(FStringView InLongPackageName,bool bIncludeReadOnlyRoots,FText * OutReason)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239331)

<a id="sym-1251482"></a>

## FPackageName::IsValidTextForLongPackageName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 241 · prototype

```
bool FPackageName::IsValidTextForLongPackageName(FStringView InLongPackageName,EErrorCode * OutReason=nullptr)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239330)

Комментарий исходника

```
Report whether a given name is the proper format for a PackageName, without checking whether it is in one of the registered mount points

@param InLongPackageName			The package name to test
@param OutReason					When returning false, this will provide a description of what was wrong with the name.
@return							true if valid text for a long package name
```

<a id="sym-1251483"></a>

## FPackageName::IsValidTextForLongPackageName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 242 · prototype

```
bool FPackageName::IsValidTextForLongPackageName(FStringView InLongPackageName,FText * OutReason)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239329)

<a id="sym-1251484"></a>

## FPackageName::IsValidObjectPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 254 · prototype

```
bool FPackageName::IsValidObjectPath(FStringView InObjectPath,FText * OutReason=nullptr)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239333)

Комментарий исходника

```
Returns true if the path starts with a valid root (i.e. /Game/, /Engine/, etc) and contains no illegal characters.
This validates that the packagename is valid, and also makes sure the object after package name is also correct.
This will return false if passed a path starting with Classname'

@param InObjectPath				The object path to test
@param OutReason					When returning false, this will provide a description of what was wrong with the name.
@return							true if a valid object path
```

<a id="sym-1251485"></a>

## FPackageName::IsValidPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 262 · prototype

```
bool FPackageName::IsValidPath(FStringView InPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239334)

Комментарий исходника

```
Returns true if the path starts with a valid root (i.e. /Game/, /Engine/, /Memory/, etc).

@param InObjectPath				The object path to test
@return							true if a valid object path
```

<a id="sym-1251486"></a>

## FPackageName::IsShortPackageName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 272 · prototype

```
bool FPackageName::IsShortPackageName(const FString & PossiblyLongName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239272)

Комментарий исходника

```
Checks if the string is a ShortPackageName. A ShortPackageName is the leaf name after the last
slash in a LongPackageName. Handling ShortPackageNames is useful for console commands and other UI.
A ShortPackageName requires a search to convert to a LongPackageName.

@param PossiblyLongName Package name.
@return true if the given name is a short package name (contains no slashes), false otherwise.
```

<a id="sym-1251487"></a>

## FPackageName::IsShortPackageName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 273 · prototype

```
bool FPackageName::IsShortPackageName(const FName PossiblyLongName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239273)

<a id="sym-1251488"></a>

## FPackageName::IsShortPackageName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 274 · prototype

```
bool FPackageName::IsShortPackageName(FStringView PossiblyLongName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239271)

<a id="sym-1251489"></a>

## FPackageName::GetShortName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 282 · prototype

```
FString FPackageName::GetShortName(const UPackage * Package)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239275)

Комментарий исходника

```
Converts package name to short name.

@param Package Package with name to convert.
@return Short package name.
```

<a id="sym-1251490"></a>

## FPackageName::GetShortName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 290 · prototype

```
FString FPackageName::GetShortName(FStringView LongName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239274)

Комментарий исходника

```
Converts package name to short name.

@param LongName Package name to convert.
@return Short package name.
```

<a id="sym-1251491"></a>

## FPackageName::GetShortName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 291 · prototype

```
FString FPackageName::GetShortName(const FName & LongName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239276)

<a id="sym-1251492"></a>

## FPackageName::GetShortName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 292 · prototype

```
FString FPackageName::GetShortName(const TCHAR * LongName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239277)

<a id="sym-1251493"></a>

## FPackageName::GetShortFName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 300 · prototype

```
FName FPackageName::GetShortFName(FStringView LongName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239278)

Комментарий исходника

```
Converts package name to short name.

@param LongName Package name to convert.
@return Short package name.
```

<a id="sym-1251494"></a>

## FPackageName::GetShortFName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 301 · prototype

```
FName FPackageName::GetShortFName(const FName & LongName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239279)

<a id="sym-1251495"></a>

## FPackageName::GetShortFName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 302 · prototype

```
FName FPackageName::GetShortFName(const TCHAR * LongName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239280)

<a id="sym-1251496"></a>

## FPackageName::TryConvertGameRelativePackagePathToLocalPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 314 · prototype

```
bool FPackageName::TryConvertGameRelativePackagePathToLocalPath(FStringView RelativePackagePath,FString & OutLocalPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239281)

Комментарий исходника

```
Tries to convert a file or directory in game-relative package name format to the corresponding local path
Game-relative package names can be a full package path (/Game/Folder/File, /Engine/Folder/File, /PluginName/Folder/File) or
a relative path (Folder/File).
Full package paths must be in a mounted directory to be successfully converted.

@param RelativePackagePath The path in game-relative package format (allowed to have or not have an extension).
@param OutLocalPath The corresponding local-path file (with the extension or lack of extension from the input).
@return Whether the conversion was successful.
```

<a id="sym-1251497"></a>

## FPackageName::RegisterMountPoint

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 331 · prototype

```
TRefCountPtr<UE::PackageName::IMountPoint> FPackageName::RegisterMountPoint(const FString & RootPath,const FString & ContentPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239335)

<a id="sym-1251498"></a>

## FPackageName::RegisterMountPoint

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 337 · prototype

```
void FPackageName::RegisterMountPoint(const TRefCountPtr<UE::PackageName::IMountPoint> & MountPoint)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239336)

Комментарий исходника

```
Mounts a mount point if not already mounted, and updates its order to front of the override chain.
If you register a mount point (even if you do so only in certain circumstances) consider also adding a handler
for GetExplanationForUnavailablePackage to help debug cases where a package can't be found.
```

<a id="sym-1251499"></a>

## FPackageName::UnRegisterMountPoint

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 347 · prototype

```
void FPackageName::UnRegisterMountPoint(const FString & RootPath,const FString & ContentPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239337)

Комментарий исходника

```
This will remove a previously inserted mount point. Logs a message if not found or not removable.

@param RootPath LongPackageName location for the root of the MountPoint,
       Examples: /Engine/, /PluginName/
@param ContentPath LocalPath location for the root of the MountPoint,
       Examples: ../../../Engine/Content, d:\FullPathToUnreal\Engine\Plugins\PluginName
```

<a id="sym-1251500"></a>

## FPackageName::UnRegisterMountPoint

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 349 · prototype

```
void FPackageName::UnRegisterMountPoint(const TRefCountPtr<UE::PackageName::IMountPoint> & MountPoint)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239338)

Комментарий исходника

```
Unmounts a MountPoint; the mountpoint remains findable and updatable until all references are released.
```

<a id="sym-1251501"></a>

## FPackageName::MountPointExists

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 356 · prototype

```
bool FPackageName::MountPointExists(FStringView RootPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239339)

Комментарий исходника

```
Returns whether the given RootPath is the LongPackageName of a MountPoint that has been mounted, by default or
by an earlier call to RegisterMountPoint.
```

<a id="sym-1251502"></a>

## FPackageName::MountPointExists

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 357 · prototype

```
bool FPackageName::MountPointExists(const FString & RootPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239340)

<a id="sym-1251503"></a>

## FPackageName::MountPointExists

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 358 · prototype

```
bool FPackageName::MountPointExists(const TCHAR * RootPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239341)

<a id="sym-1251504"></a>

## FPackageName::FindMountPointByRootPackageName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 370 · prototype

```
TRefCountPtr<UE::PackageName::IMountPoint> FPackageName::FindMountPointByRootPackageName(FStringView RootLongPackageName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239342)

<a id="sym-1251505"></a>

## FPackageName::FindMountPointByRootLocalPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 381 · prototype

```
TRefCountPtr<UE::PackageName::IMountPoint> FPackageName::FindMountPointByRootLocalPath(FStringView RootLocalPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239343)

<a id="sym-1251506"></a>

## FPackageName::FindMountPoint

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 394 · prototype

```
TRefCountPtr<UE::PackageName::IMountPoint> FPackageName::FindMountPoint(FStringView RootLongPackageName,FStringView RootLocalPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239344)

<a id="sym-1251507"></a>

## FPackageName::FindOrAddMountPoint

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 410 · prototype

```
TRefCountPtr<UE::PackageName::IMountPoint> FPackageName::FindOrAddMountPoint(FStringView RootLongPackageName,FStringView RootLocalPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239345)

<a id="sym-1251508"></a>

## FPackageName::FindMountPointByChildLongPackageName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 422 · prototype

```
TRefCountPtr<UE::PackageName::IMountPoint> FPackageName::FindMountPointByChildLongPackageName(FStringView ChildLongPackageName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239346)

<a id="sym-1251509"></a>

## FPackageName::GetPackageMountPoint

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 431 · prototype

```
FName FPackageName::GetPackageMountPoint(FStringView InPackagePath,bool InWithoutSlashes=true)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239347)

Комментарий исходника

```
Get the mount point for a given package path

@param InPackagePath The package path to get the mount point for
@param InWithoutSlashes Optional parameters that keeps the slashes around the mount point if false
@return FName corresponding to the mount point, or Empty if invalid
```

<a id="sym-1251510"></a>

## FPackageName::GetPackageMountPoint

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 432 · prototype

```
FName FPackageName::GetPackageMountPoint(const FString & InPackagePath,bool InWithoutSlashes=true)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239349)

<a id="sym-1251511"></a>

## FPackageName::GetPackageMountPoint

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 433 · prototype

```
FName FPackageName::GetPackageMountPoint(const TCHAR * InPackagePath,bool InWithoutSlashes=true)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239350)

<a id="sym-1251512"></a>

## FPackageName::GetContentPathForPackageRoot

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 440 · prototype

```
FString FPackageName::GetContentPathForPackageRoot(FStringView InPackageRoot)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239351)

Комментарий исходника

```
Get the path associated with the given package root
@param InPackageRoot Package root to return the path for, e.g. /Game/, /Engine/, /PluginName/
@return Filesystem path associated with the provided package root
```

<a id="sym-1251513"></a>

## FPackageName::DoesPackageExist

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 450 · prototype

```
bool FPackageName::DoesPackageExist(const FString & LongPackageName,FString * OutFilename=nullptr,bool InAllowTextFormats=true)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239365)

Комментарий исходника

```
Checks if the package exists on disk.

@param LongPackageName Package name.
@param OutFilename Package filename on disk.
@param InAllowTextFormats Detect text format packages as well as binary (priority to text)
@return true if the specified package name points to an existing package, false otherwise.
```

<a id="sym-1251514"></a>

## FPackageName::DoesPackageExist

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 461 · prototype

```
bool FPackageName::DoesPackageExist(const FPackagePath & PackagePath,bool bMatchCaseOnDisk=false,FPackagePath * OutPackagePath=nullptr)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239367)

Комментарий исходника

```
Checks if the package exists on disk. PackagePath must be a mounted path, otherwise returns false

@param PackagePath Package package.
@param Guid If nonnull, and the package is found on disk but does not have this PackageGuid in its FPackageFileSummary::Guid, false is returned
@param bMatchCaseOnDisk If true, the OutPackagePath is modified to match the capitalization of the discovered file
@param OutPackagePath If nonnull and the package exists, set to a copy of PackagePath with the HeaderExtension set to the extension that exists on disk (and if bMatchCaseOnDisk is true, capitalization changed to match). If not found, this variable is not written
@return true if the specified package name points to an existing package, false otherwise.
```

<a id="sym-1251515"></a>

## FPackageName::DoesPackageExist

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 470 · prototype

```
bool FPackageName::DoesPackageExist(const FPackagePath & PackagePath,FPackagePath * OutPackagePath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239366)

Комментарий исходника

```
Checks if the package exists on disk. PackagePath must be a mounted path, otherwise returns false

@param PackagePath Package package.
@param OutPackagePath If nonnull and the package exists, set to a copy of PackagePath with the HeaderExtension set to the extension that exists on disk. If not found, this variable is not written
@return true if the specified package name points to an existing package, false otherwise.
```

<a id="sym-1251516"></a>

## FPackageName::DoesPackageExistEx

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 496 · prototype

```
EPackageLocationFilter FPackageName::DoesPackageExistEx(const FPackagePath & PackagePath,EPackageLocationFilter Filter,bool bMatchCaseOnDisk=false,FPackagePath * OutPackagePath=nullptr)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239368)

Комментарий исходника

```
Checks if the package exists in IOStore containers, on disk outside of IOStore, both, or neither

@param PackagePath Package package.
@param Filter Indication of where it should look for 
@param Guid If non-null, and the package is found on disk but does not have this PackageGuid in its FPackageFileSummary::Guid, false is returned
@param bMatchCaseOnDisk If true, the OutPackagePath is modified to match the capitalization of the discovered file
@param OutPackagePath If non-null and the package exists, set to a copy of PackagePath with the HeaderExtension set to the extension that exists on disk (and if bMatchCaseOnDisk is true, capitalization changed to match). If not found, this variable is not written
@return the set of locations where the package exists (IoDispatcher or FileSystem, both or neither)
```

<a id="sym-1251517"></a>

## FPackageName::SearchForPackageOnDisk

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 505 · prototype

```
bool FPackageName::SearchForPackageOnDisk(const FString & PackageName,FString * OutLongPackageName=NULL,FString * OutFilename=NULL)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239372)

Комментарий исходника

```
Attempts to find a package given its short name on disk (very slow).

@param PackageName Package to find.
@param OutLongPackageName Long package name corresponding to the found file (if any).
@return true if the specified package name points to an existing package, false otherwise.
```

<a id="sym-1251518"></a>

## FPackageName::TryConvertShortPackagePathToLongInObjectPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 515 · prototype

```
bool FPackageName::TryConvertShortPackagePathToLongInObjectPath(const FString & ObjectPath,FString & ConvertedObjectPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239373)

Комментарий исходника

```
Tries to convert object path with short package name to object path with long package name found on disk (very slow)

@param ObjectPath Path to the object.
@param OutLongPackageName Converted object path.

@return True if succeeded. False otherwise.
```

<a id="sym-1251519"></a>

## FPackageName::GetNormalizedObjectPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 524 · prototype

```
FString FPackageName::GetNormalizedObjectPath(const FString & ObjectPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239374)

Комментарий исходника

```
Gets normalized object path i.e. with long package format.

@param ObjectPath Path to the object.

@return Normalized path (or empty path, if short object path was given and it wasn't found on the disk).
```

<a id="sym-1251520"></a>

## FPackageName::GetDelegateResolvedPackagePath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 535 · prototype

```
FString FPackageName::GetDelegateResolvedPackagePath(const FString & InSourcePackagePath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239375)

Комментарий исходника

```
Gets the resolved path of a long package as determined by the delegates registered with FCoreDelegates::PackageNameResolvers.
This allows systems such as localization to redirect requests for a package to a more appropriate alternative, or to 
nix the request altogether.

@param InSourcePackagePath	Path to the source package.

@return Resolved package path, or the source package path if there is no resolution occurs.
```

<a id="sym-1251521"></a>

## FPackageName::GetSourcePackagePath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 544 · prototype

```
FString FPackageName::GetSourcePackagePath(const FString & InLocalizedPackagePath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239376)

Комментарий исходника

```
Gets the source version of a localized long package path (it is also safe to pass non-localized paths into this function).

@param InLocalizedPackagePath Path to the localized package.

@return Source package path.
```

<a id="sym-1251522"></a>

## FPackageName::GetLocalizedPackagePath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 553 · prototype

```
FString FPackageName::GetLocalizedPackagePath(const FString & InSourcePackagePath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239378)

Комментарий исходника

```
Gets the localized version of a long package path for the current culture, or returns the source package if there is no suitable localized package.

@param InSourcePackagePath	Path to the source package.

@return Localized package path, or the source package path if there is no suitable localized package.
```

<a id="sym-1251523"></a>

## FPackageName::GetLocalizedPackagePath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 563 · prototype

```
FString FPackageName::GetLocalizedPackagePath(const FString & InSourcePackagePath,const FString & InCultureName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239379)

Комментарий исходника

```
Gets the localized version of a long package path for the given culture, or returns the source package if there is no suitable localized package.

@param InSourcePackagePath	Path to the source package.
@param InCultureName			Culture name to get the localized package for.

@return Localized package path, or the source package path if there is no suitable localized package.
```

<a id="sym-1251524"></a>

## FPackageName::GetVersePath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 570 · prototype

```
UE_INTERNAL UE::Core::FVersePath FPackageName::GetVersePath(const FTopLevelAssetPath & AssetPath)
```

Комментарий исходника

```
Gets the versepath of the top level object.

@return The VersePath of the top level object
```

<a id="sym-1251525"></a>

## FPackageName::LongPackagePathToVersePath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 577 · prototype

```
UE_INTERNAL UE::Core::FVersePath FPackageName::LongPackagePathToVersePath(FStringView LongPackagePath)
```

Комментарий исходника

```
Gets the Verse path of a long package path.  Should not be used with a long package name.

@return The Verse path of the long package path
```

<a id="sym-1251526"></a>

## FPackageName::GetAssetPackageExtension

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 584 · prototype

```
const FString & FPackageName::GetAssetPackageExtension()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239382)

Комментарий исходника

```
Returns the file extension for packages containing assets.

@return	file extension for asset packages ( dot included )
```

<a id="sym-1251527"></a>

## FPackageName::GetMapPackageExtension

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 590 · prototype

```
const FString & FPackageName::GetMapPackageExtension()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239383)

Комментарий исходника

```
Returns the file extension for packages containing assets.

@return	file extension for asset packages ( dot included )
```

<a id="sym-1251528"></a>

## FPackageName::GetTextAssetPackageExtension

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 597 · prototype

```
const FString & FPackageName::GetTextAssetPackageExtension()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239384)

Комментарий исходника

```
Returns the file extension for packages containing text assets.

@return	file extension for text asset packages ( dot included )
```

<a id="sym-1251529"></a>

## FPackageName::GetTextMapPackageExtension

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 604 · prototype

```
const FString & FPackageName::GetTextMapPackageExtension()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239385)

Комментарий исходника

```
Returns the file extension for packages containing text maps.

@return	file extension for text map packages ( dot included )
```

<a id="sym-1251530"></a>

## FPackageName::IsTextPackageExtension

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 613 · prototype

```
bool FPackageName::IsTextPackageExtension(const TCHAR * Ext)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239386)

Комментарий исходника

```
Returns whether the passed in extension is a valid text package
extension. Extensions with and without trailing dots are supported.

@param	Extension to test.
@return	True if Ext is either an text asset or a text map extension, otherwise false
```

<a id="sym-1251531"></a>

## FPackageName::IsTextPackageExtension

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 621 · prototype

```
bool FPackageName::IsTextPackageExtension(EPackageExtension Extension)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239387)

Комментарий исходника

```
Returns whether the passed in extension is a text header extension

@param	Extension to test.
@return	True if Ext is either an text asset or a text map extension, otherwise false
```

<a id="sym-1251532"></a>

## FPackageName::IsTextAssetPackageExtension

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 630 · prototype

```
bool FPackageName::IsTextAssetPackageExtension(const TCHAR * Ext)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239388)

Комментарий исходника

```
Returns whether the passed in extension is a valid text asset package
extension. Extensions with and without trailing dots are supported.

@param	Extension to test.
@return	True if Ext is a text asset extension, otherwise false
```

<a id="sym-1251533"></a>

## FPackageName::IsTextMapPackageExtension

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 639 · prototype

```
bool FPackageName::IsTextMapPackageExtension(const TCHAR * Ext)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239389)

Комментарий исходника

```
Returns whether the passed in extension is a valid text map package
extension. Extensions with and without trailing dots are supported.

@param	Extension to test.
@return	True if Ext is a text map extension, otherwise false
```

<a id="sym-1251534"></a>

## FPackageName::IsPackageExtension

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 648 · prototype

```
bool FPackageName::IsPackageExtension(const TCHAR * Ext)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239390)

Комментарий исходника

```
Returns whether the passed in extension is a valid binary package
extension. Extensions with and without trailing dots are supported.

@param	Extension to test. 
@return	True if Ext is either a binary  asset or map extension, otherwise false
```

<a id="sym-1251535"></a>

## FPackageName::IsPackageExtension

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 656 · prototype

```
bool FPackageName::IsPackageExtension(EPackageExtension Extension)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239391)

Комментарий исходника

```
Returns whether the passed in extension is a valid binary package extension.

@param	Extension to test.
@return	True if Ext is either a binary asset or a binary map extension, otherwise false
```

<a id="sym-1251536"></a>

## FPackageName::IsAssetPackageExtension

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 665 · prototype

```
bool FPackageName::IsAssetPackageExtension(const TCHAR * Ext)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239392)

Комментарий исходника

```
Returns whether the passed in extension is a valid binary asset package
extension. Extensions with and without trailing dots are supported.

@param	Extension to test.
@return	True if Ext is a binary asset extension, otherwise false
```

<a id="sym-1251537"></a>

## FPackageName::IsMapPackageExtension

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 674 · prototype

```
bool FPackageName::IsMapPackageExtension(const TCHAR * Ext)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239393)

Комментарий исходника

```
Returns whether the passed in extension is a valid binary map package
extension. Extensions with and without trailing dots are supported.

@param	Extension to test.
@return	True if Ext is a binary asset extension, otherwise false
```

<a id="sym-1251538"></a>

## FPackageName::IsVerseExtension

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 683 · prototype

```
bool FPackageName::IsVerseExtension(const TCHAR * Ext)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239394)

Комментарий исходника

```
Returns whether the passed in extension is a valid verse extension.
Extensions with and without trailing dots are supported.

@param	Extension to test.
@return	True if Ext is a verse extension, otherwise false
```

<a id="sym-1251539"></a>

## FPackageName::IsPackageFilename

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 692 · function

```
bool FPackageName::IsPackageFilename(FStringView Filename)
```

AST · строки 692–697

```
694 Объявляет — FStringView AssetPackageExtension(LexToString(EPackageExtension::Asset));
695 Объявляет — FStringView MapPackageExtension(LexToString(EPackageExtension::Map));
696 Возвращает Filename.EndsWith(AssetPackageExtension) || Filename.EndsWith(MapPackageExtension)
```

<a id="sym-1251540"></a>

## FPackageName::GetGeneratedPackageSubPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 700 · prototype

```
const TCHAR * FPackageName::GetGeneratedPackageSubPath()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239395)

Комментарий исходника

```
Return the text string used to mark the _Generated_ directory of packages created by CookPackageSplitters.
```

<a id="sym-1251541"></a>

## FPackageName::IsUnderGeneratedPackageSubPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 706 · prototype

```
bool FPackageName::IsUnderGeneratedPackageSubPath(FStringView FileOrLongPackagePath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239396)

Комментарий исходника

```
Return whether a given packagename or file path is generated based on its name (we evaluate whether it
is in a GetGeneratedPackageSubPath directory).
```

<a id="sym-1251542"></a>

## FPackageName::FindPackagesInDirectory

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 715 · prototype

```
bool FPackageName::FindPackagesInDirectory(TArray<FString> & OutPackages,const FString & RootDir)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239397)

Комментарий исходника

```
This will recurse over a directory structure looking for packages.

@param	OutPackages			The output array that is filled out with the discovered file paths
@param	RootDir				The root of the directory structure to recurse through
@return	Returns true if any packages have been found, otherwise false
```

<a id="sym-1251543"></a>

## FPackageName::FindPackagesInDirectories

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 724 · prototype

```
bool FPackageName::FindPackagesInDirectories(TArray<FString> & OutPackages,const TArrayView<const FString> & RootDirs)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239399)

Комментарий исходника

```
This will recurse over the given list of directory structures looking for packages.

@param	OutPackages			The output array that is filled out with the discovered file paths
@param	RootDirss			The roots of the directory structures to recurse through
@return	Returns true if any packages have been found, otherwise false
```

<a id="sym-1251544"></a>

## FPackageName::IteratePackagesInDirectory

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 734 · prototype

```
void FPackageName::IteratePackagesInDirectory(const FString & RootDir,const FPackageNameVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239400)

<a id="sym-1251545"></a>

## FPackageName::IteratePackagesInDirectory

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 735 · prototype

```
void FPackageName::IteratePackagesInDirectory(const FString & RootDir,const FPackageNameStatVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239402)

<a id="sym-1251546"></a>

## FPackageName::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 738 · function

```
FPackageName::DECLARE_MULTICAST_DELEGATE_OneParam(FMountPointEvent,const TRefCountPtr<UE::PackageName::IMountPoint> & MountPoint)
```

Границы Ctags · строки 738–742

```
741 Возвращает OnMountPointMountedEvent
```

<a id="sym-1251547"></a>

## FPackageName::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 744 · prototype

```
FPackageName::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnContentPathMountedEvent,const FString &,const FString &)
```

Явное объявление · строки 744–744

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnContentPathMountedEvent,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1251548"></a>

## FPackageName::OnContentPathMounted

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 745 · function

```
FOnContentPathMountedEvent & FPackageName::OnContentPathMounted()
```

Границы Ctags · строки 745–748

```
747 Возвращает OnContentPathMountedEvent
```

<a id="sym-1251549"></a>

## FPackageName::OnMountPointDismounted

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 751 · function

```
FMountPointEvent & FPackageName::OnMountPointDismounted()
```

Границы Ctags · строки 751–754

```
753 Возвращает OnMountPointDismountedEvent
```

<a id="sym-1251550"></a>

## FPackageName::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 756 · prototype

```
FPackageName::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnContentPathDismountedEvent,const FString &,const FString &)
```

Явное объявление · строки 756–756

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnContentPathDismountedEvent,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1251551"></a>

## FPackageName::OnContentPathDismounted

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 757 · function

```
FOnContentPathDismountedEvent & FPackageName::OnContentPathDismounted()
```

Границы Ctags · строки 757–760

```
759 Возвращает OnContentPathDismountedEvent
```

<a id="sym-1251552"></a>

## FPackageName::QueryRootContentPaths

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 770 · prototype

```
void FPackageName::QueryRootContentPaths(TArray<FString> & OutRootContentPaths,bool bIncludeReadOnlyRoots=false,bool bWithoutLeadingSlashes=false,bool bWithoutTrailingSlashes=false)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239404)

Комментарий исходника

```
Queries all of the root content paths, like "/Game/", "/Engine/", and any dynamically added paths

@param	OutRootContentPaths	[Out] List of content paths
@param	bIncludeReadOnlyRoots	  Include read only root content paths such as "/Temp/"
@param	bWithoutLeadingSlashes	  Strip slash at start of each path to end up with "Game/"
@param	bWithoutTrailingSlashes	  Strip trailing slash at end of each path to end up with "/Game"
```

<a id="sym-1251553"></a>

## FPackageName::QueryMountPointLocalAbsPaths

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 776 · prototype

```
TArray<FString> FPackageName::QueryMountPointLocalAbsPaths()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239406)

Комментарий исходника

```
Returns all of the local paths on disk of the root content paths, like
"c:\MyProjects\ProjectA\Content", "d:\Unreal\Engine\Content", "c:\MyProjects\ProjectA\Plugins\MyPlugin\Content"
```

<a id="sym-1251554"></a>

## FPackageName::OnCoreUObjectInitialized

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 779 · prototype

```
void FPackageName::OnCoreUObjectInitialized()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239408)

Комментарий исходника

```
If the FLongPackagePathsSingleton is not created yet, this function will create it and thus allow mount points to be added
```

<a id="sym-1251555"></a>

## FPackageName::ParseExportTextPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 789 · prototype

```
bool FPackageName::ParseExportTextPath(FWideStringView InExportTextPath,FWideStringView * OutClassName,FWideStringView * OutObjectPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239411)

Комментарий исходника

```
Converts the supplied export text path to an object path and class name.

@param InExportTextPath The export text path for an object. Takes on the form: ClassName'ObjectPath'
@param OutClassName The name of the class at the start of the path.
@param OutObjectPath The path to the object.
@return True if the supplied export text path could be parsed
```

<a id="sym-1251556"></a>

## FPackageName::ParseExportTextPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 790 · prototype

```
bool FPackageName::ParseExportTextPath(FAnsiStringView InExportTextPath,FAnsiStringView * OutClassName,FAnsiStringView * OutObjectPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239412)

<a id="sym-1251557"></a>

## FPackageName::ParseExportTextPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 791 · prototype

```
bool FPackageName::ParseExportTextPath(const FString & InExportTextPath,FString * OutClassName,FString * OutObjectPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239410)

<a id="sym-1251558"></a>

## FPackageName::ParseExportTextPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 792 · prototype

```
bool FPackageName::ParseExportTextPath(const TCHAR * InExportTextPath,FStringView * OutClassName,FStringView * OutObjectPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239413)

<a id="sym-1251559"></a>

## FPackageName::ExportTextPathToObjectPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 801 · prototype

```
FWideStringView FPackageName::ExportTextPathToObjectPath(FWideStringView InExportTextPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239415)

Комментарий исходника

```
Returns the path to the object referred to by the supplied export text path, excluding the class name.

@param InExportTextPath The export text path for an object. Takes on the form: ClassName'ObjectPath'
@return The path to the object referred to by the supplied export path.
```

<a id="sym-1251560"></a>

## FPackageName::ExportTextPathToObjectPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 802 · prototype

```
FAnsiStringView FPackageName::ExportTextPathToObjectPath(FAnsiStringView InExportTextPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239416)

<a id="sym-1251561"></a>

## FPackageName::ExportTextPathToObjectPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 803 · prototype

```
FString FPackageName::ExportTextPathToObjectPath(const FString & InExportTextPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239417)

<a id="sym-1251562"></a>

## FPackageName::ExportTextPathToObjectPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 804 · prototype

```
FString FPackageName::ExportTextPathToObjectPath(const TCHAR * InExportTextPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239418)

<a id="sym-1251563"></a>

## FPackageName::SplitPackageName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 837 · prototype

```
void FPackageName::SplitPackageName(FStringView InPackageName,FStringView * OutPackageRoot,FStringView * OutPackagePath,FStringView * OutPackageLeafName,EPathFormatFlags Flags=EPathFormatFlags::MountPointSlashes)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239419)

Комментарий исходника

```
Convert a long package name into root, path, and leafname components.
For the FStringView version, the returned FStringViews are views into the input FStringView.

@param InLongPackageName Package Name, e.g. "/Game/Maps/TestMaps/MyMap".
       Also supports packagenames with extension (which are not valid package names),
       e.g. /Game/Maps/TestMaps/MyMap.umap.
@param OutPackageRoot The package root path, eg "/Game/"
@param OutPackagePath The path from the mount point to the package, eg "Maps/TestMaps/
@param OutPackageLeafName The leaf name, including extension if present, eg "MyMap" or "MyMap.umap".
@param Flags Flags specifying which characters are included in OutputPackageRoot, @see EPathFormatFlags.

Edge cases examples:
"" -> "","",""
"/" -> "", "", ""
"/root" -> "", "", ""
"/root/" -> "/root/", "", ""
"/root/leaf" -> "/root/", "", "leaf"
"/root/path/" -> "/root/", "path/", ""
"/root/path/leaf" -> "/root/", "path/", "leaf"
```

<a id="sym-1251564"></a>

## FPackageName::SplitPackageName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 840 · prototype

```
void FPackageName::SplitPackageName(const FString & InLongPackageName,FString * OutPackageRoot,FString * OutPackagePath,FString * OutPackageLeafName,EPathFormatFlags Flags=EPathFormatFlags::MountPointSlashes)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239421)

<a id="sym-1251565"></a>

## FPackageName::SplitLongPackageName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 857 · prototype

```
bool FPackageName::SplitLongPackageName(const FString & InLongPackageName,FString & OutPackageRoot,FString & OutPackagePath,FString & OutPackageLeafName,const bool bStripRootLeadingSlash=false)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239422)

Комментарий исходника

```
Test whether a given packagename is in a valid root, and convert it to root, path, and leafname components.
If not in a valid root, all output arguments are reset to empty.

@param InLongPackageName Package Name, e.g. "/Game/Maps/TestMaps/MyMap".
       Also supports packagenames with extension (which are not valid package names),
       e.g. /Game/Maps/TestMaps/MyMap.umap.
@param OutPackageRoot The package root path, eg "/Game/"
@param OutPackagePath The path from the mount point to the package, eg "Maps/TestMaps/
@param OutPackageLeafName The leaf name, including extension if present, eg "MyMap" or "MyMap.umap".
@param bStripRootLeadingSlash: If false, OutpackageRoot="/<RootName>/", otherwise "<RootName>/".
@return Whether the path is in a valid root.
```

<a id="sym-1251566"></a>

## FPackageName::SplitPackageNameRoot

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 872 · prototype

```
FStringView FPackageName::SplitPackageNameRoot(FStringView InPackageName,FStringView * OutRelativePath,EPathFormatFlags Flags=EPathFormatFlags::MountPointNoSlashes)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239424)

Комментарий исходника

```
Returns the top level 'directory' in a package name. If the package is part of a
plugin, the root will be the name of the associated plugin, otherwise it will be
'Engine' or 'Game'.

Note the slashes are removed by default (EPathFormatFlags::MountPointNoSlashes), @see EPathFormatFlags.

Default:
"/PackageRoot/Path/Leaf" -> (return "PackageRoot"; OutRelativePath = "Path/Leaf")
With EPathFormatFlags::MountPointSlashes:
"/PackageRoot/Path/Leaf" -> (return "/PackageRoot/"; OutRelativePath = "Path/Leaf")
```

<a id="sym-1251567"></a>

## FPackageName::SplitPackageNameRoot

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 874 · prototype

```
FString FPackageName::SplitPackageNameRoot(FName InPackageName,FString * OutRelativePath,EPathFormatFlags Flags=EPathFormatFlags::MountPointNoSlashes)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239423)

<a id="sym-1251568"></a>

## FPackageName::ObjectPathToPackageName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 886 · prototype

```
FWideStringView FPackageName::ObjectPathToPackageName(FWideStringView InObjectPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239426)

Комментарий исходника

```
Returns the name of the package referred to by the specified object path

Examples:
  "/Game/MyAsset.MyAsset:SubObject.AnotherObject" -> "/Game/MyAsset"
  "/Game/MyAsset.MyAsset:SubObject"               -> "/Game/MyAsset"
  "/Game/MyAsset.MyAsset"                         -> "/Game/MyAsset"
  "/Game/MyAsset"                                 -> "/Game/MyAsset"
```

<a id="sym-1251569"></a>

## FPackageName::ObjectPathToPackageName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 887 · prototype

```
FAnsiStringView FPackageName::ObjectPathToPackageName(FAnsiStringView InObjectPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239427)

<a id="sym-1251570"></a>

## FPackageName::ObjectPathToPackageName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 888 · prototype

```
FString FPackageName::ObjectPathToPackageName(const FString & InObjectPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239428)

<a id="sym-1251571"></a>

## FPackageName::ObjectPathToPathWithinPackage

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 899 · prototype

```
FWideStringView FPackageName::ObjectPathToPathWithinPackage(FWideStringView InObjectPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239430)

Комментарий исходника

```
Returns any remaining object path after trimming the package name from the specified object path

Examples:
  "/Game/MyAsset.MyAsset:SubObject.AnotherObject" -> "MyAsset:SubObject.AnotherObject"
  "/Game/MyAsset.MyAsset:SubObject"               -> "MyAsset:SubObject"
  "/Game/MyAsset.MyAsset"                         -> "MyAsset"
  "/Game/MyAsset"                                 -> ""
```

<a id="sym-1251572"></a>

## FPackageName::ObjectPathToPathWithinPackage

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 900 · prototype

```
FAnsiStringView FPackageName::ObjectPathToPathWithinPackage(FAnsiStringView InObjectPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239431)

<a id="sym-1251573"></a>

## FPackageName::ObjectPathToPathWithinPackage

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 901 · prototype

```
FString FPackageName::ObjectPathToPathWithinPackage(const FString & InObjectPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239432)

<a id="sym-1251574"></a>

## FPackageName::ObjectPathToOuterPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 912 · prototype

```
FWideStringView FPackageName::ObjectPathToOuterPath(FWideStringView InObjectPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239437)

Комментарий исходника

```
Returns the path name of the outer of the leaf object referred to by the specified object path

Examples:
  "/Game/MyAsset.MyAsset:SubObject.AnotherObject" -> "/Game/MyAsset.MyAsset:SubObject"
  "/Game/MyAsset.MyAsset:SubObject"               -> "/Game/MyAsset.MyAsset"
  "/Game/MyAsset.MyAsset"                         -> "/Game/MyAsset"
  "/Game/MyAsset"                                 -> ""
```

<a id="sym-1251575"></a>

## FPackageName::ObjectPathToOuterPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 913 · prototype

```
FAnsiStringView FPackageName::ObjectPathToOuterPath(FAnsiStringView InObjectPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239436)

<a id="sym-1251576"></a>

## FPackageName::ObjectPathToOuterPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 914 · prototype

```
FString FPackageName::ObjectPathToOuterPath(const FString & InObjectPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239435)

<a id="sym-1251577"></a>

## FPackageName::ObjectPathToSubObjectPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 925 · prototype

```
FWideStringView FPackageName::ObjectPathToSubObjectPath(FWideStringView InObjectPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239439)

Комментарий исходника

```
Returns the path from (and including) the subobject referred to by the specified object path

Examples:
  "/Game/MyAsset.MyAsset:SubObject.AnotherObject" -> "SubObject.AnotherObject"
  "/Game/MyAsset.MyAsset:SubObject"               -> "SubObject"
  "/Game/MyAsset.MyAsset"                         -> "MyAsset"
  "/Game/MyAsset"                                 -> "/Game/MyAsset"
```

<a id="sym-1251578"></a>

## FPackageName::ObjectPathToSubObjectPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 926 · prototype

```
FAnsiStringView FPackageName::ObjectPathToSubObjectPath(FAnsiStringView InObjectPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239440)

<a id="sym-1251579"></a>

## FPackageName::ObjectPathToSubObjectPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 927 · prototype

```
FString FPackageName::ObjectPathToSubObjectPath(const FString & InObjectPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239441)

<a id="sym-1251580"></a>

## FPackageName::ObjectPathToObjectName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 938 · prototype

```
FWideStringView FPackageName::ObjectPathToObjectName(FWideStringView InObjectPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239446)

Комментарий исходника

```
Returns the name of the leaf object referred to by the specified object path

Examples:
  "/Game/MyAsset.MyAsset:SubObject.AnotherObject" -> "AnotherObject"
  "/Game/MyAsset.MyAsset:SubObject"               -> "SubObject"
  "/Game/MyAsset.MyAsset"                         -> "MyAsset"
  "/Game/MyAsset"                                 -> "/Game/MyAsset"
```

<a id="sym-1251581"></a>

## FPackageName::ObjectPathToObjectName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 939 · prototype

```
FAnsiStringView FPackageName::ObjectPathToObjectName(FAnsiStringView InObjectPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239445)

<a id="sym-1251582"></a>

## FPackageName::ObjectPathToObjectName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 940 · prototype

```
FString FPackageName::ObjectPathToObjectName(const FString & InObjectPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239444)

<a id="sym-1251583"></a>

## FPackageName::ObjectPathSplitFirstName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 949 · prototype

```
void FPackageName::ObjectPathSplitFirstName(FWideStringView Text,FWideStringView & OutFirst,FWideStringView & OutRemainder)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239448)

Комментарий исходника

```
Splits an ObjectPath string into the first component and the remainder. 

"/Path/To/A/Package.Object:SubObject" -> { "/Path/To/A/Package", "Object:SubObject" }
"Object:SubObject" -> { "Object", "SubObject" }
"Object.SubObject" -> { "Object", "SubObject" }
```

<a id="sym-1251584"></a>

## FPackageName::ObjectPathSplitFirstName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 951 · prototype

```
void FPackageName::ObjectPathSplitFirstName(FAnsiStringView Text,FAnsiStringView & OutFirst,FAnsiStringView & OutRemainder)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239449)

<a id="sym-1251585"></a>

## FPackageName::ObjectPathAppend

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 962 · prototype

```
void FPackageName::ObjectPathAppend(FStringBuilderBase & ObjectPath,FStringView NextName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239450)

Комментарий исходника

```
Combines an ObjectPath with an ObjectName.
{ "/Package", "Object" } -> "/Package.Object"
{ "/Package.Object", "SubObject" } -> "/Package.Object:SubObject"
{ "/Package.Object:SubObject", "NextSubObject" } -> "/Package.Object:SubObject.NextSubObject"
{ "/Package", "Object.SubObject" } -> "/Package.Object:SubObject"
{ "/Package", "/OtherPackage.Object:SubObject" } -> "/OtherPackage.Object:SubObject"
```

<a id="sym-1251586"></a>

## FPackageName::ObjectPathCombine

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 967 · prototype

```
FString FPackageName::ObjectPathCombine(FStringView ObjectPath,FStringView NextName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239452)

Комментарий исходника

```
Combines an ObjectPath with an ObjectName, the same as ObjectPathAppend but returns the result rather
than modifying the input argument.
```

<a id="sym-1251587"></a>

## FPackageName::IsVersePackage

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 972 · prototype

```
bool FPackageName::IsVersePackage(FStringView InPackageName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239453)

Комментарий исходника

```
Checks the package's path to see if it's a Verse package
```

<a id="sym-1251588"></a>

## FPackageName::IsScriptPackage

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 978 · prototype

```
bool FPackageName::IsScriptPackage(FStringView InPackageName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239454)

Комментарий исходника

```
Checks the root of the package's path to see if it is a script package
@return true if the root of the path matches the script path
```

<a id="sym-1251589"></a>

## FPackageName::IsMemoryPackage

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 985 · prototype

```
bool FPackageName::IsMemoryPackage(FStringView InPackageName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239455)

Комментарий исходника

```
Checks the root of the package's path to see if it's a memory package
This should be set for packages that reside in memory and not on disk, we treat them similar to a script package
@return true if the root of the patch matches the memory path
```

<a id="sym-1251590"></a>

## FPackageName::IsTempPackage

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 992 · prototype

```
bool FPackageName::IsTempPackage(FStringView InPackageName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239456)

Комментарий исходника

```
Checks the root of the package's path to see if it is a temp package
Temp packages are sometimes saved to disk, and sometimes only exist in memory. They are never in source control
@return true if the root of the patch matches the temp path
```

<a id="sym-1251591"></a>

## FPackageName::IsInEngineTransientPackages

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 998 · prototype

```
bool FPackageName::IsInEngineTransientPackages(FStringView InPackageName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239457)

Комментарий исходника

```
Checks the root of the package's path to see if it is the EngineTransient package in specific, OR
one of the packages in the directory of EngineTransient packages.
```

<a id="sym-1251592"></a>

## FPackageName::IsLocalizedPackage

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 1004 · prototype

```
bool FPackageName::IsLocalizedPackage(FStringView InPackageName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239458)

Комментарий исходника

```
Checks the root of the package's path to see if it is a localized package
@return true if the root of the path matches any localized root path
```

<a id="sym-1251593"></a>

## FPackageName::DoesPackageNameContainInvalidCharacters

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 1009 · prototype

```
bool FPackageName::DoesPackageNameContainInvalidCharacters(FStringView InLongPackageName,FText * OutReason)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239327)

Комментарий исходника

```
Checks if a package name contains characters that are invalid for package names.
```

<a id="sym-1251594"></a>

## FPackageName::DoesPackageNameContainInvalidCharacters

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 1010 · prototype

```
bool FPackageName::DoesPackageNameContainInvalidCharacters(FStringView InLongPackageName,EErrorCode * OutReason=nullptr)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239328)

<a id="sym-1251595"></a>

## FPackageName::FindPackageFileWithoutExtension

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 1020 · prototype

```
bool FPackageName::FindPackageFileWithoutExtension(const FString & InPackageFilename,FString & OutFilename)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239363)

Комментарий исходника

```
Checks if a package can be found using known package extensions (header extensions only; files with the extensions of other segments are not returned).

@param InPackageFilename Package filename without the extension.
@param OutFilename If the package could be found, filename with the extension.
@param InAllowTextFormats Detect text format packages as well as binary (priority to text)
@return true if the package could be found on disk.
```

<a id="sym-1251596"></a>

## FPackageName::FixPackageNameCase

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 1029 · prototype

```
bool FPackageName::FixPackageNameCase(FString & LongPackageName,FStringView Extension)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239364)

Комментарий исходника

```
Converts a long package name to the case it exists as on disk.

@param LongPackageName The long package name
@param Extension The extension for this package
@return True if the long package name was fixed up, false otherwise
```

<a id="sym-1251597"></a>

## FPackageName::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 1032 · prototype

```
FPackageName::DECLARE_DELEGATE_RetVal_OneParam(bool,FDoesPackageExistOverride,FName)
```

Явное объявление · строки 1032–1032

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FDoesPackageExistOverride,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1251598"></a>

## FPackageName::DoesPackageExistOverride

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 1033 · function

```
FDoesPackageExistOverride & FPackageName::DoesPackageExistOverride()
```

Границы Ctags · строки 1033–1036

```
1035 Возвращает DoesPackageExistOverrideDelegate
```

<a id="sym-1251599"></a>

## FPackageName::TryGetMountPointForPath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 1051 · prototype

```
bool FPackageName::TryGetMountPointForPath(FStringView InFilePathOrPackageName,FStringBuilderBase & OutMountPointPackageName,FStringBuilderBase & OutMountPointFilePath,FStringBuilderBase & OutRelPath,EFlexNameType * OutFlexNameType=nullptr,EErrorCode * OutFailureReason=nullptr)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239354)

Комментарий исходника

```
Find a mount point that contains the given LocalFilePath or PackageName, and if found, return the MountPoint and RelativePath

@param InFilePathOrPackageName The path to test, either a LocalFilePath or a PackageName or an ObjectPath
@param OutMountPointPackageName If the MountPoint is found, the PackageName of the MountPoint is copied into this variable, otherwise it is set to empty string
@param OutMountPointFilePath If the MountPoint is found, the LocalFilePath of the MountPoint is copied into this variable, otherwise it is set to empty string
@param OutRelPath If the MountPoint is found, the RelativePath from the MountPoint to InFilePathOrPackageName is copied into this variable, otherwise it is set to empty string
					 If InFilePathOrPackageName was a filepath, the extension is removed before copying it into OutRelpath
				 The OutRelPath is the same for both the LocalFilePath and the PackageName
@param OutFlexNameType If non-null, will be set to whether InFilePathOrPackageName was a PackageName or Filename if the MountPoint is found, otherwise it is set to EFlexNameType::Invalid
@param OutFailureReason If non-null, will be set to the reason InPath could not be converted, or to EErrorCode::Unknown if the function was successful.
@return True if the MountPoint was found, else false
```

<a id="sym-1251600"></a>

## FPackageName::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 1055 · prototype

```
FPackageName::DECLARE_MULTICAST_DELEGATE_TwoParams(FGetExplanationForUnavailablePackageDelegate,const FName &,FStringBuilderBase &)
```

Явное объявление · строки 1055–1055

```
Объявляет многоадресный делегат. Аргументы объявления — (FGetExplanationForUnavailablePackageDelegate,const FName &,FStringBuilderBase &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1251601"></a>

## FPackageName::GetExplanationForUnavailablePackageDelegate

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 1061 · prototype

```
FGetExplanationForUnavailablePackageDelegate & FPackageName::GetExplanationForUnavailablePackageDelegate()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239355)

Комментарий исходника

```
Accessor for installing callbacks for use with GetExplanationForUnavailablePackage
```

<a id="sym-1251602"></a>

## FPackageName::GetExplanationForUnavailablePackage

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 1069 · prototype

```
void FPackageName::GetExplanationForUnavailablePackage(const FName & UnavailablePackageName,FStringBuilderBase & InOutExplanation)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239356)

Комментарий исходника

```
Attempt to generate an explanation for why a particular package was not available for loading

@param UnavailablePackageName The package that was requested but could not be loaded
@param InOutExplanation A string builder that will be populated with any available information about why the package was not available. The string builder will *not* be reset and will be appended to.
```

<a id="sym-1251603"></a>

## FPackageName::InternalFilenameToLongPackageName

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 1079 · prototype

```
void FPackageName::InternalFilenameToLongPackageName(FStringView InFilename,FStringBuilderBase & OutPackageName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239310)

Комментарий исходника

```
Internal function used to rename filename to long package name.

@param InFilename
@param OutPackageName Long package name.
```

<a id="sym-1251604"></a>

## FPackageName::TryConvertToMountedPathComponents

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 1095 · prototype

```
bool FPackageName::TryConvertToMountedPathComponents(FStringView InPath,FStringBuilderBase & OutMountPointPackageName,FStringBuilderBase & OutMountPointFilePath,FStringBuilderBase & OutRelPath,FStringBuilderBase & OutObjectName,EPackageExtension & OutExtension,FStringBuilderBase & OutCustomExtension,EFlexNameType * OutFlexNameType=nullptr,EErrorCode * OutFailureReason=nullptr)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239352)

Комментарий исходника

```
Internal helper to find a mount point that contains the given LocalFilePath or PackageName, and if found, return the MountPoint, RelativePath, and PackageExtension

@param InPath The path to test, either a LocalFilePath, PackageName, or ObjectPath
@param OutMountPointPackageName If the MountPoint is found, the PackageName of the MountPoint is copied into this variable, otherwise it is set to empty string
@param OutMountPointFilePath If the MountPoint is found, the LocalFilePath of the MountPoint is copied into this variable, otherwise it is set to empty string
@param OutRelPath If the MountPoint is found, the RelativePath from the MountPoint to the PackageName is copied into this variable, otherwise it is set to empty string
@param OutObjectPath If the MountPoint is found and InPath was an ObjectPath, this variable is set to the object's relative path from the package: ObjectPath:SubObject1.SubObject2, otherwise it is set to the empty string
@param OutExtension If the MountPoint is found and InPath was a LocalFilePath, this variable is set to the EPackageExtension that was in the filepath, otherwise it is set to EPackageExtension::Unspecified
@param OutCustomExtension If the mount point was found and InPath was a filepath with extension and the extension was not a recognized package extension, this varialbe is set to the extension text (including .), otherwise it is set to the empty string
@param OutFlexNameType If non-null, it is set to whether InFilePathOrPackageName is a PackageName or Filename if the MountPoint is found, otherwise it is set to EFlexNameType::Invalid
@param OutFailureReason If non-null, it is set to the failurereason if the MountPoint is not found, otherwise it is set to EErrorCode::PackageNameUnknown
@return True if the MountPoint was found, else false
```

<a id="sym-1251605"></a>

## FPackageName::TryConvertToMountedPackagePath

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 1106 · prototype

```
bool FPackageName::TryConvertToMountedPackagePath(const FString & InPath,FPackagePath & OutPackagePath,EErrorCode & OutFailureReason)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239369)

Комментарий исходника

```
Internal helper to create a FPackagePath given LocalFilePath or PackageName, and if found, return the MountPoint, RelativePath, and PackageExtension

@param InPath The path to test, either a LocalFilePath, PackageName, or ObjectPath
@param OutPackagePath FPackagePath to store the converted InPath
@param OutFailureReason it is set to the failurereason if the MountPoint is not found, otherwise it is set to EErrorCode::PackageNameUnknown
@return True if InPath be converted (was not malformed)
```

<a id="sym-1251606"></a>

## FPackageName::InternalDoesPackageExistEx

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 1125 · prototype

```
EPackageLocationFilter FPackageName::InternalDoesPackageExistEx(const FPackagePath & PackagePath,EPackageLocationFilter Filterconst,bool bMatchCaseOnDisk=false,FPackagePath * OutPackagePath=nullptr)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239371)

<a id="sym-1251607"></a>

## FPackageName::InternalDoesPackageExistEx

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 1126 · prototype

```
EPackageLocationFilter FPackageName::InternalDoesPackageExistEx(const FString & LongPackageName,EPackageLocationFilter Filterconst,bool bMatchCaseOnDisk=false,FPackagePath * OutPackagePath=nullptr)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239370)

<a id="sym-1251608"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 1129 · prototype

```
ENUM_CLASS_FLAGS(FPackageName::EConvertFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1251609"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/Misc/PackageName.h, строка 1130 · prototype

```
ENUM_CLASS_FLAGS(FPackageName::EPathFormatFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1251610"></a>

## LexToString

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 72 · prototype

```
const TCHAR * LexToString(EPackageExtension PackageExtension)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239575)

<a id="sym-1251611"></a>

## FPackagePath::FPackagePath

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 94 · prototype

```
FPackagePath::FPackagePath()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1251612"></a>

## FPackagePath::FPackagePath

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 98 · prototype

```
FPackagePath::FPackagePath(const FPackagePath & Other)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239580)

<a id="sym-1251613"></a>

## FPackagePath::FPackagePath

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 99 · prototype

```
FPackagePath::FPackagePath(FPackagePath && Other)
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1251614"></a>

## FPackagePath::operator =

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 100 · prototype

```
FPackagePath & FPackagePath::operator =(const FPackagePath & Other)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1240.md#sym-1239599) · [вариант 2](symbols-1240.md#sym-1239633)

<a id="sym-1251615"></a>

## FPackagePath::operator =

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 101 · prototype

```
FPackagePath & FPackagePath::operator =(FPackagePath && Other)
```

Явное объявление · строки 101–101

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1251616"></a>

## FPackagePath::Empty

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 104 · prototype

```
void FPackagePath::Empty()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239581)

Комментарий исходника

```
Free this PackagePath's data and set it to an empty PackagePath
```

<a id="sym-1251617"></a>

## FPackagePath::TryFromMountedName

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 115 · prototype

```
bool FPackagePath::TryFromMountedName(FStringView InPackageNameOrHeaderFilePath,FPackagePath & OutPackagePath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239634)

Комментарий исходника

```
Construct a PackagePath from a LocalPath or PackageName string, assuming the given LocalPath or PackageName
is in a directory that is mounted (aka registered with FPackageName::MountPointExists)

@param InPackageNameOrHeaderFilePath A string that describes either the PackageName or LocalPath of a PackagePath
@param OutPackagePath If the function succeeds, the created PackagePath is assigned to this variable.
       Otherwise this variable is not written
@return True if the input string was found in a mounted path and OutPackagePath has been set, false otherwise
```

<a id="sym-1251618"></a>

## FPackagePath::TryFromPackageName

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 131 · prototype

```
bool FPackagePath::TryFromPackageName(FStringView InPackageName,FPackagePath & OutPackagePath)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1240.md#sym-1239601) · [вариант 2](symbols-1240.md#sym-1239635)

Употребления имени в той же области · [строка 6285](symbols-1241.md#sym-1240386) · [строка 7263](symbols-1241.md#sym-1240426) · [строка 1030](symbols-1242.md#sym-1241103) · [строка 61](symbols-1246.md#sym-1245182)

Комментарий исходника

```
Attempt to construct a PackagePath from a LongPackageName StringView, FName, or TCHAR*

Does not handle InPackageNames that are actually LocalPaths; use TryFromMountedName if you need to handle
either PackageName or LocalPath
Fails and returns false if and only if InPackageName is not a valid LongPackageName (/Root/Folder/File)
Will be converted to a MountedPath when the LocalPath is required; if the package is not mounted at that
point the LocalPath will be empty

@param InPackageName The LongPackageName to test, does not have to be mounted or existing
@param OutPackagePath If InPackageName is valid, the constructed PackagePath is copied into this variable,
       otherwise the variable is not written
@return True if InPackageName is valid, else false
```

<a id="sym-1251619"></a>

## FPackagePath::TryFromPackageName

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 132 · prototype

```
bool FPackagePath::TryFromPackageName(FName InPackageName,FPackagePath & OutPackagePath)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1240.md#sym-1239602) · [вариант 2](symbols-1240.md#sym-1239636)

Употребления имени в той же области · [строка 6285](symbols-1241.md#sym-1240386) · [строка 7263](symbols-1241.md#sym-1240426) · [строка 1030](symbols-1242.md#sym-1241103) · [строка 61](symbols-1246.md#sym-1245182)

<a id="sym-1251620"></a>

## FPackagePath::TryFromPackageName

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 133 · prototype

```
bool FPackagePath::TryFromPackageName(const TCHAR * InPackageName,FPackagePath & OutPackagePath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239585)

<a id="sym-1251621"></a>

## FPackagePath::FromPackageNameChecked

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 147 · prototype

```
FPackagePath FPackagePath::FromPackageNameChecked(FStringView InPackageName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239582)

Комментарий исходника

```
Construct a PackagePath from a LongPackageName StringView, FName, or TCHAR*

Does not handle InPackageNames that are actually LocalPaths; use TryFromMountedName if you need to handle
either PackageName or LocalPath
Gives an error and returns an empty PackagePath if InPackageName is not a valid LongPackageName (/Root/Folder/File)
Will be converted to a MountedPath when the LocalPath is required; if the package is not mounted at that point
the LocalPath will be empty

@param InPackageName A valid LongPackageName, does not have to be mounted or existing
@return The constructed PackagePath
```

<a id="sym-1251622"></a>

## FPackagePath::FromPackageNameChecked

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 148 · prototype

```
FPackagePath FPackagePath::FromPackageNameChecked(FName InPackageName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239583)

<a id="sym-1251623"></a>

## FPackagePath::FromPackageNameChecked

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 149 · prototype

```
FPackagePath FPackagePath::FromPackageNameChecked(const TCHAR * InPackageName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239584)

<a id="sym-1251624"></a>

## FPackagePath::FromPackageNameUnchecked

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 160 · prototype

```
FPackagePath FPackagePath::FromPackageNameUnchecked(FName InPackageName)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1240.md#sym-1239603) · [вариант 2](symbols-1240.md#sym-1239637)

Комментарий исходника

```
Construct a PackagePath from a known valid LongPackageName FName

Will be converted to a MountedPath when the LocalPath is required; if the package is not mounted at that point
the LocalPath will be empty

@param InPackageName A valid LongPackageName, does not have to be mounted or existing
@return The constructed PackagePath
```

<a id="sym-1251625"></a>

## FPackagePath::FromLocalPath

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 174 · prototype

```
FPackagePath FPackagePath::FromLocalPath(FStringView InFilename)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239586)

Комментарий исходника

```
Construct a PackagePath from a LocalPath string

Does not handle InFilenames that are actually PackageNames; use TryFromMountedName if you need to handle either
PackageName or LocalPath
Will be converted to a MountedPath when the PackageName is required; if the package is not mounted at that
point the PackageName will be empty.
Always succeeds; all strings are valid filenames

@param InFilename The full LocalPath, D:\Folder\File.Ext, may be relative or absolute, extension is not required
@return The constructed PackagePath
```

<a id="sym-1251626"></a>

## FPackagePath::FromMountedComponents

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 191 · prototype

```
FPackagePath FPackagePath::FromMountedComponents(FStringView PackageNameRoot,FStringView FilePathRoot,FStringView RelPath,EPackageExtension InExtension,FStringView InCustomExtension=FStringView ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1240.md#sym-1239605) · [вариант 2](symbols-1240.md#sym-1239639)

Комментарий исходника

```
Construct a PackagePath from the components of a MountedPath

This function is less expensive than TryFromMountedName 
It is invalid to call this function with arguments that do not match an existing directory that is mounted
(aka registered with FPackageName::MountPointExists)

@param PackageNameRoot The PackageName of the MountPoint
@param FilePathRoot The FilePath of the MountPoint
@param RelPath The relative path of the PackagePath from the PackageNameRoot/FilePathRoot
       (relative path from MountPoint is the same in PackageNames and LocalPaths)
@param InExtension The header extension to give the PackagePath. Extensions that are not header extensions are ignored
@param InCustomExtension The custom string to use if InExtension is EPackageExtension::Custom
@return The constructed PackagePath
```

<a id="sym-1251627"></a>

## FPackagePath::TryMatchCase

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 207 · prototype

```
bool FPackagePath::TryMatchCase(const FPackagePath & SourcePackagePath,FStringView FilePathToMatch,FPackagePath & OutPackagePath)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1240.md#sym-1239606) · [вариант 2](symbols-1240.md#sym-1239640)

Комментарий исходника

```
Set the capitalization of a PackagePath to match the given string

If the given FilePathToMatch is case-insensitively equal to the LocalPath of the source PackagePath,
set the output PackagePath equal to a copy of the source but with
capitalization set equal to the capitalization in FilePathToMatch

@param SourcePackagePath The PackagePath to compare against FilePathToMatch
@param FilePathToMatch The LocalPath to compare against SourcePackagePath's LocalPath
@param OutPackagePath Set to the matching-capitalization copy of SourcePackagePath if FilePathToMatch matched
       SourcePackagePath case-insensitively
@return True if FilePathToMatch matched SourcePackagePath case-insensitively, else false
```

<a id="sym-1251628"></a>

## FPackagePath::operator ==

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 215 · prototype

```
bool FPackagePath::operator ==(const FPackagePath & Other) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1240.md#sym-1239607) · [вариант 2](symbols-1240.md#sym-1239641)

<a id="sym-1251629"></a>

## FPackagePath::operator !=

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 216 · prototype

```
bool FPackagePath::operator !=(const FPackagePath & Other) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239587)

<a id="sym-1251630"></a>

## FPackagePath::TryConvertToMounted

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 228 · prototype

```
bool FPackagePath::TryConvertToMounted() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239632)

Комментарий исходника

```
If this PackagePath is not yet internally stored as MountedPath, search the FPackageName MountPoints again for
its PackageName or LocalPath, and convert it to mounted if found
```

<a id="sym-1251631"></a>

## FPackagePath::IsEmpty

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 235 · prototype

```
bool FPackagePath::IsEmpty() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1240.md#sym-1239611) · [вариант 2](symbols-1240.md#sym-1239643)

Комментарий исходника

```
Return whether this is a PackagePath with no path information and can never identify a package on disk

Note that IsEmpty == false does not imply that the package exists on disk, only that the PackagePath is valid
```

<a id="sym-1251632"></a>

## FPackagePath::IsMountedPath

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 242 · prototype

```
bool FPackagePath::IsMountedPath() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1240.md#sym-1239612) · [вариант 2](symbols-1240.md#sym-1239644)

Комментарий исходника

```
Return whether a mount point has been found for this PackagePath

Will attempt to mount before returning false
```

<a id="sym-1251633"></a>

## FPackagePath::HasPackageName

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 250 · prototype

```
bool FPackagePath::HasPackageName() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239613)

Комментарий исходника

```
Return true if and only if GetPackageName returns non-empty

Returning true is possible only for MountedPath and PackageOnly internal types.
Will attempt to mount before returning false
```

<a id="sym-1251634"></a>

## FPackagePath::HasLocalPath

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 258 · prototype

```
bool FPackagePath::HasLocalPath() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239614)

Комментарий исходника

```
Return true if and only if GetLocalBaseFilenameWithPath returns non-empty

Returning true is possible for MountedPath and LocalOnly internal types.
Will attempt to mount before returning false
```

<a id="sym-1251635"></a>

## FPackagePath::GetPackageName

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 266 · prototype

```
FString FPackagePath::GetPackageName() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239588)

Комментарий исходника

```
Return the PackageName indicated by this PackagePath if known or available, or empty string if not

Returning non-empty is possible only for MountedPath and PackageOnly internal types.
Will attempt to mount before returning empty
```

<a id="sym-1251636"></a>

## FPackagePath::AppendPackageName

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 274 · prototype

```
void FPackagePath::AppendPackageName(FStringBuilderBase & Builder) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1240.md#sym-1239615) · [вариант 2](symbols-1240.md#sym-1239645)

Комментарий исходника

```
Append the PackageName indicated by this PackagePath if known or available, or take no action if not

Appending is possible only for MountedPath and PackageOnly internal types.
Will attempt to mount before returning with no action
```

<a id="sym-1251637"></a>

## FPackagePath::GetPackageFName

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 282 · prototype

```
FName FPackagePath::GetPackageFName() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1240.md#sym-1239616) · [вариант 2](symbols-1240.md#sym-1239646)

Комментарий исходника

```
Return as an FName the PackageName indicated by this PackagePath if known or available, or NAME_None if not

Returning a valid name is possible only for MountedPath and PackageOnly internal types.
Will attempt to mount before returning NAME_None
```

<a id="sym-1251638"></a>

## FPackagePath::GetLocalFullPath

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 293 · prototype

```
FString FPackagePath::GetLocalFullPath() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239589)

Комментарий исходника

```
Return the full LocalPath (path,basename,extension)

The path is in the standard UnrealEngine form - it is as a relative path from the process binary directory
Extension is set based on the given segment
If the LocalPath for this PackagePath is unknown, returns the empty string
Returning non-empty is possible only for MountedPath and LocalOnly internal types.
Will attempt to mount before returning empty
```

<a id="sym-1251639"></a>

## FPackagePath::AppendLocalFullPath

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 304 · prototype

```
void FPackagePath::AppendLocalFullPath(FStringBuilderBase & Builder) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239618)

Комментарий исходника

```
Append the full relative LocalPath (path,basename,extension)

The path is in the standard UnrealEngine form - it is as a relative path from the process binary directory
Extension is set based on the given segment
If the LocalPath for this PackagePath is unknown, nothing is written to the Builder
Appending is possible only for MountedPath and LocalOnly internal types.
Will attempt to mount before returning with no action
```

<a id="sym-1251640"></a>

## FPackagePath::GetLocalBaseFilenameWithPath

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 312 · prototype

```
FString FPackagePath::GetLocalBaseFilenameWithPath() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1240.md#sym-1239621) · [вариант 2](symbols-1240.md#sym-1239648)

Комментарий исходника

```
Return the Local (path,basename) of this PackagePath if known or available, or empty string if not

Returning non-empty is possible only for MountedPath and LocalOnly internal types.
Will attempt to mount before returning empty
```

<a id="sym-1251641"></a>

## FPackagePath::AppendLocalBaseFilenameWithPath

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 320 · prototype

```
void FPackagePath::AppendLocalBaseFilenameWithPath(FStringBuilderBase & Builder) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239622)

Комментарий исходника

```
Append the Local (path,basename) of this PackagePath if known or available, or take no action if not

Appending is possible only for MountedPath and LocalOnly internal types.
Will attempt to mount before returning with no action
```

<a id="sym-1251642"></a>

## FPackagePath::GetHeaderExtension

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 333 · prototype

```
EPackageExtension FPackagePath::GetHeaderExtension() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239590)

Комментарий исходника

```
Return the HeaderExtension

The header extension is the extension the header segment of this PackagePath has on disk.
It is illegal to have multiple files on disk with the same BaseNameWithPath but different header extensions,
so the header extension is optional. If unspecified, all header extensions will be searched.
If specified, it is assumed correct and searches will return false if they have a different header extension.
The header extension is a performance hint and matching header extensions is not required for equality.
The header extension will be mutated even on const FPackagePaths when it is not already set
and functions are called that need to calculate it
```

<a id="sym-1251643"></a>

## FPackagePath::GetDebugName

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 336 · prototype

```
FString FPackagePath::GetDebugName() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239594)

Комментарий исходника

```
Returns a descriptor of this PackagePath, usable for an identifier in warning and log messages. Extension is not indicated.
```

<a id="sym-1251644"></a>

## FPackagePath::GetDebugNameText

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 339 · prototype

```
FText FPackagePath::GetDebugNameText() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239595)

Комментарий исходника

```
Returns GetDebugName converted to FText
```

<a id="sym-1251645"></a>

## FPackagePath::GetDebugNameWithExtension

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 342 · prototype

```
FString FPackagePath::GetDebugNameWithExtension() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239597)

Комментарий исходника

```
Returns a descriptor of this PackagePath for the given segment, with extension.
```

<a id="sym-1251646"></a>

## FPackagePath::GetPackageNameOrFallback

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 349 · prototype

```
FString FPackagePath::GetPackageNameOrFallback() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1240.md#sym-1239624) · [вариант 2](symbols-1240.md#sym-1239650)

Комментарий исходника

```
Returns the PackageName if available, otherwise the LocalPath

Do not use this function as a PackageName; use it only for uniquely identifying PackagePaths in e.g. a TMap
```

<a id="sym-1251647"></a>

## FPackagePath::SetHeaderExtension

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 352 · prototype

```
void FPackagePath::SetHeaderExtension(EPackageExtension Extension,FStringView CustomExtension=FStringView ()) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1240.md#sym-1239625) · [вариант 2](symbols-1240.md#sym-1239651)

Комментарий исходника

```
Set the HeaderExtension to use, including a custom string if Extension is EPackageExtension::Custom
```

<a id="sym-1251648"></a>

## FPackagePath::GetCustomExtension

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 358 · prototype

```
FStringView FPackagePath::GetCustomExtension() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1240.md#sym-1239629) · [вариант 2](symbols-1240.md#sym-1239652)

Комментарий исходника

```
Return the custom string if this PackagePath is using HeaderExtension=EPackageExtension::Custom,
otherwise return an empty string
```

<a id="sym-1251649"></a>

## FPackagePath::ParseExtension

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 374 · prototype

```
EPackageExtension FPackagePath::ParseExtension(FStringView Filename,int32 * OutExtensionStart=nullptr)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239576)

Комментарий исходника

```
Parse the extension from a filepath and convert it to an EPackageExtension.

Note this is not the same as FPaths::GetExtension because some EPackageExtensions have multiple '.'s
(e.g. .m.ubulk)

@param Filename The path to parse the extension from
@param OutExtensionStart If non-null, will be filled with the index of the '.' at the start of the extension,
       or with Filename.Len() if no extension is found
@return The EPackageExtension matching the (case-insensitive) extension text in the filename.
        EPackageExtension::Unspecified if the filename has no extension.
        EPackageExtension::Custom if the filename's extension is not one of the
        enumerated possibilities in EPackageExtension
```

<a id="sym-1251650"></a>

## FPackagePath::GetOptionalSegmentExtensionModifier

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 380 · prototype

```
const TCHAR * FPackagePath::GetOptionalSegmentExtensionModifier()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239577)

Комментарий исходника

```
Get the string identifying optional segments
@return the string modifier added prior to the file extension that identify optional segments (i.e. ".o")
```

<a id="sym-1251651"></a>

## FPackagePath::GetExternalActorsFolderName

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 386 · prototype

```
const TCHAR * FPackagePath::GetExternalActorsFolderName()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239578)

Комментарий исходника

```
Get the folder name from which all external actors paths are created
@return folder name
```

<a id="sym-1251652"></a>

## FPackagePath::GetExternalObjectsFolderName

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 392 · prototype

```
const TCHAR * FPackagePath::GetExternalObjectsFolderName()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239579)

Комментарий исходника

```
Get the folder name from which all external objects paths are created
@return folder name
```

<a id="sym-1251653"></a>

## FPackagePath::GetExtension

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 407 · prototype

```
EPackageExtension FPackagePath::GetExtension(EPackageSegment PackageSegment,FStringView & OutCustomExtension) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239591)

Комментарий исходника

```
Report the extension this PackagePath uses for the given segment

@param PackageSegment The segment of the extension to look up
@param OutCustomExtension If the segment is EPackageSegment::Header and this PackagePath has a custom header
       extension, filled with the Custom string, otherwise set to empty. CustomExtension can become invalid
       the next time a function (even a const function) or the destructor is called on this FPackagePath
@return the EPackageExtension for the given segment, which is possibly EPackageExtension::Unspecified or
        EPackageExtension::Custom for EPackageSegment::Header
```

<a id="sym-1251654"></a>

## FPackagePath::GetExtensionString

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 416 · prototype

```
FStringView FPackagePath::GetExtensionString(EPackageSegment PackageSegment) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239592)

Комментарий исходника

```
Report the extension string this PackagePath uses for the given segment.

@param PackageSegment The segment of the extension to look up
@return the string for the given segment, which is possibly the empty string
        or a custom string for EPackageSegment::Header
```

<a id="sym-1251655"></a>

## FPackagePath::GetPossibleExtensions

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 429 · prototype

```
TConstArrayView<EPackageExtension> FPackagePath::GetPossibleExtensions(EPackageSegment PackageSegment) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239593)

Комментарий исходника

```
Report the EPackageExtensions this PackagePath should look for on disk

The reported array will be length 1 for every case except
EPackageSegment::Header and HeaderExtension == EPackageExtension::Unspecified,
in that case it will be the list of all enumerated header extensions

@param PackageSegment The segment of the extension to look up
@return A TArray of EPackageExtensions. If the array contains EPackageExtension::Custom, caller must call
        GetCustomExtension to get the specific string.
```

<a id="sym-1251656"></a>

## FPackagePath::GetLocalFullPath

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 432 · prototype

```
FString FPackagePath::GetLocalFullPath(EPackageSegment PackageSegment) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1240.md#sym-1239617) · [вариант 2](symbols-1240.md#sym-1239647)

Комментарий исходника

```
Version of GetLocalFullPath that takes a PackageSegment, otherwise same behavior as parameterless version
```

<a id="sym-1251657"></a>

## FPackagePath::AppendLocalFullPath

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 435 · prototype

```
void FPackagePath::AppendLocalFullPath(FStringBuilderBase & Builder,EPackageSegment PackageSegment) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239619)

Комментарий исходника

```
Version of AppendLocalFullPath that takes a PackageSegment, otherwise same behavior as parameterless version
```

<a id="sym-1251658"></a>

## FPackagePath::GetDebugName

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 442 · prototype

```
FString FPackagePath::GetDebugName(EPackageSegment PackageSegment) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1240.md#sym-1239623) · [вариант 2](symbols-1240.md#sym-1239649)

Комментарий исходника

```
Version of GetDebugName that takes a PackageSegment, otherwise same behavior as parameterless version
For EPackageSegment::Header, HeaderExtension is not indicated.
For all other segments, segment is identified by extension
```

<a id="sym-1251659"></a>

## FPackagePath::GetDebugNameText

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 445 · prototype

```
FText FPackagePath::GetDebugNameText(EPackageSegment PackageSegment) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239596)

Комментарий исходника

```
Version of GetDebugNameText that takes a PackageSegment, otherwise same behavior as parameterless version
```

<a id="sym-1251660"></a>

## FPackagePath::GetDebugNameWithExtension

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 448 · prototype

```
FString FPackagePath::GetDebugNameWithExtension(EPackageSegment PackageSegment) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239598)

Комментарий исходника

```
Version of GetDebugNameWithExtension that takes a PackageSegment, otherwise same behavior as parameterless version
```

<a id="sym-1251661"></a>

## FPackagePath::FromLocalPath

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 451 · prototype

```
FPackagePath FPackagePath::FromLocalPath(FStringView InFilename,EPackageSegment & OutPackageSegment)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239638)

Комментарий исходника

```
Version of FromLocalPath that also returns the PackageSegment matching the Filename's extension
```

<a id="sym-1251662"></a>

## FPackagePath::GetPackageNameRoot

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 456 · prototype

```
FStringView FPackagePath::GetPackageNameRoot() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239627)

Комментарий исходника

```
Accessors for the StringData stored in this PackagePath; the various strings are packed together
into a single allocation
```

<a id="sym-1251663"></a>

## FPackagePath::GetFilePathRoot

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 457 · prototype

```
FStringView FPackagePath::GetFilePathRoot() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239628)

<a id="sym-1251664"></a>

## FPackagePath::GetPathData

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 458 · prototype

```
FStringView FPackagePath::GetPathData() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239626)

<a id="sym-1251665"></a>

## FPackagePath::SetStringData

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 460 · prototype

```
void FPackagePath::SetStringData(FStringView PathData,FStringView PackageNameRoot,FStringView FilePathRoot,FStringView CustomExtension) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239630)

Комментарий исходника

```
GetCustomExtension is also an accessor, but unlike the others is publically readable
```

<a id="sym-1251666"></a>

## FPackagePath::GetStringDataLen

Source/Runtime/CoreUObject/Public/Misc/PackagePath.h, строка 462 · prototype

```
int32 FPackagePath::GetStringDataLen() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239631)

<a id="sym-1251667"></a>

## LexToString

Source/Runtime/CoreUObject/Public/Misc/PackageSegment.h, строка 27 · prototype

```
const TCHAR * LexToString(EPackageSegment PackageSegment)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239572)

<a id="sym-1251668"></a>

## ExtensionToSegment

Source/Runtime/CoreUObject/Public/Misc/PackageSegment.h, строка 30 · prototype

```
EPackageSegment ExtensionToSegment(EPackageExtension PackageExtension)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239573)

Комментарий исходника

```
Map a PackageExtension to a PackageSegment. All extensions can be used by only one segment
```

<a id="sym-1251669"></a>

## SegmentToExtension

Source/Runtime/CoreUObject/Public/Misc/PackageSegment.h, строка 36 · prototype

```
EPackageExtension SegmentToExtension(EPackageSegment PackageSegment)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239574)

Комментарий исходника

```
Map a PackageSegment to a PackageExtension. Header goes to Unspecified;
all other segments have only a single extension and go to that extension
```

<a id="sym-1251670"></a>

## FRedirectCollector::FSoftObjectPathProperty::FSoftObjectPathProperty

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 38 · function

```
FRedirectCollector::FSoftObjectPathProperty::FSoftObjectPathProperty(FSoftObjectPath InObjectPath,FName InProperty,bool bInReferencedByEditorOnlyProperty)
```

AST · строки 38–42

```
39 Инициализирует — : ObjectPath(MoveTemp(InObjectPath)) , PropertyName(InProperty) , bReferencedByEditorOnlyProperty(bInReferencedByEditorOnlyProperty)
42 Пустое тело функции.
```

<a id="sym-1251671"></a>

## FRedirectCollector::FSoftObjectPathProperty::operator ==

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 44 · function

```
bool FRedirectCollector::FSoftObjectPathProperty::operator ==(const FSoftObjectPathProperty & Other) const
```

AST · строки 44–49

```
46 Возвращает ObjectPath == Other.ObjectPath && PropertyName == Other.PropertyName && bReferencedByEditorOnlyProperty == Other.bReferencedByEditorOnlyProperty
```

<a id="sym-1251672"></a>

## FRedirectCollector::GetTypeHash

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 51 · function

```
uint32 FRedirectCollector::GetTypeHash(const FSoftObjectPathProperty & Key)
```

AST · строки 51–58

```
53 Объявляет — uint32 Hash = 0;
54 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.ObjectPath))
55 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.PropertyName))
56 Записывает в Hash значение HashCombine(Hash, (uint32)Key.bReferencedByEditorOnlyProperty)
57 Возвращает Hash
```

<a id="sym-1251673"></a>

## FRedirectCollector::FSoftObjectPathProperty::GetObjectPath

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 60 · function

```
const FSoftObjectPath & FRedirectCollector::FSoftObjectPathProperty::GetObjectPath() const
```

Границы Ctags · строки 60–63

```
62 Возвращает ObjectPath
```

<a id="sym-1251674"></a>

## FRedirectCollector::FSoftObjectPathProperty::GetPropertyName

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 65 · function

```
const FName & FRedirectCollector::FSoftObjectPathProperty::GetPropertyName() const
```

Границы Ctags · строки 65–68

```
67 Возвращает PropertyName
```

<a id="sym-1251675"></a>

## FRedirectCollector::FSoftObjectPathProperty::GetReferencedByEditorOnlyProperty

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 70 · function

```
bool FRedirectCollector::FSoftObjectPathProperty::GetReferencedByEditorOnlyProperty() const
```

AST · строки 70–73

```
72 Возвращает bReferencedByEditorOnlyProperty
```

<a id="sym-1251676"></a>

## FRedirectCollector::OnSoftObjectPathLoaded

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 88 · prototype

```
void FRedirectCollector::OnSoftObjectPathLoaded(const struct FSoftObjectPath & InPath,FArchive * InArchive)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239665)

Комментарий исходника

```
Called from FSoftObjectPath::PostLoadPath, registers the given SoftObjectPath for later querying
@param InPath The soft object path that was loaded
@Param InArchive The archive that loaded this path
```

<a id="sym-1251677"></a>

## FRedirectCollector::CollectSavedSoftPackageReferences

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 96 · prototype

```
void FRedirectCollector::CollectSavedSoftPackageReferences(FName ReferencingPackage,const TSet<FName> & PackageNames,bool bEditorOnlyReferences)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239666)

Комментарий исходника

```
Called at the end of Package Save to record soft package references that might have been created by save transformations
@param ReferencingPackage The package on which we are recording the references
@param PackageNames List of of soft package references needed by the referencing package
@param bEditorOnlyReferences if the PackageNames list are references made by editor only properties
```

<a id="sym-1251678"></a>

## FRedirectCollector::ResolveAllSoftObjectPaths

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 102 · prototype

```
void FRedirectCollector::ResolveAllSoftObjectPaths(FName FilterPackage=NAME_None)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239668)

Комментарий исходника

```
Load all soft object paths to resolve them, add that to the remap table, and empty the array
@param FilterPackage If set, only load references that were created by FilterPackage. If empty, resolve  all of them
```

<a id="sym-1251679"></a>

## FRedirectCollector::ProcessSoftObjectPathPackageList

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 110 · prototype

```
void FRedirectCollector::ProcessSoftObjectPathPackageList(FName FilterPackage,bool bGetEditorOnly,TSet<FName> & OutReferencedPackages)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239670)

Комментарий исходника

```
Returns the list of packages referenced by soft object paths loaded by FilterPackage, and remove them from the internal list
@param FilterPackage Return references made by loading this package. If passed null will return all references made with no explicit package
@param bGetEditorOnly If true will return references loaded by editor only objects, if false it will not
@param OutReferencedPackages Return list of packages referenced by FilterPackage
```

<a id="sym-1251680"></a>

## FRedirectCollector::AddAssetPathRedirection

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 113 · prototype

```
void FRedirectCollector::AddAssetPathRedirection(const FSoftObjectPath & OriginalPath,const FSoftObjectPath & RedirectedPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239677)

Комментарий исходника

```
Adds a new mapping for redirector path to destination path, this is called from the Asset Registry to register all redirects it knows about
```

<a id="sym-1251681"></a>

## FRedirectCollector::RemoveAssetPathRedirection

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 116 · prototype

```
void FRedirectCollector::RemoveAssetPathRedirection(const FSoftObjectPath & OriginalPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239679)

Комментарий исходника

```
Removes an asset path redirection, call this when deleting redirectors
```

<a id="sym-1251682"></a>

## FRedirectCollector::GetAssetPathRedirection

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 120 · prototype

```
FSoftObjectPath FRedirectCollector::GetAssetPathRedirection(const FSoftObjectPath & OriginalPath) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239680)

Комментарий исходника

```
Returns a remapped asset path, if there is no relevant redirector, the return value reports true from IsNull()
```

<a id="sym-1251683"></a>

## FRedirectCollector::HasAnySoftObjectPathsToResolve

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 126 · function

```
bool FRedirectCollector::HasAnySoftObjectPathsToResolve() const
```

AST · строки 126–129

```
128 Возвращает SoftObjectPathMap.Num() > 0
```

<a id="sym-1251684"></a>

## FRedirectCollector::RemoveAndCopySoftObjectPathExclusions

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 139 · prototype

```
bool FRedirectCollector::RemoveAndCopySoftObjectPathExclusions(FName PackageName,TSet<FName> & OutExcludedReferences)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239671)

Комментарий исходника

```
Removes and copies the value of the list of package dependencies of the given package that were
marked as excluded by FSoftObjectPathSerializationScopes during the load of the package.
This is only used on startup packages during the cook commandlet; for all other packages and
modes it will find an empty list and return false.
@param OutExcludedReferences Out set that is reset and then appended with any discovered values
@return Whether any references were found
```

<a id="sym-1251685"></a>

## FRedirectCollector::OnStartupPackageLoadComplete

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 142 · prototype

```
void FRedirectCollector::OnStartupPackageLoadComplete()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239672)

Комментарий исходника

```
Called from the cooker to stop the tracking of exclusions.
```

<a id="sym-1251686"></a>

## FRedirectCollector::FRedirectionData::GetSource

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 151 · prototype

```
const FSoftObjectPath & FRedirectCollector::FRedirectionData::GetSource() const
```

[Разбор связанной реализации](symbols-1252.md#sym-1251712)

<a id="sym-1251687"></a>

## FRedirectCollector::FRedirectionData::GetFirstTarget

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 152 · prototype

```
const FSoftObjectPath & FRedirectCollector::FRedirectionData::GetFirstTarget() const
```

[Разбор связанной реализации](symbols-1252.md#sym-1251713)

<a id="sym-1251688"></a>

## FRedirectCollector::FRedirectionData::GetFinalTarget

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 153 · prototype

```
const FSoftObjectPath & FRedirectCollector::FRedirectionData::GetFinalTarget() const
```

[Разбор связанной реализации](symbols-1252.md#sym-1251714)

<a id="sym-1251689"></a>

## FRedirectCollector::FRedirectionData::FRedirectionData

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 159 · prototype

```
FRedirectCollector::FRedirectionData::FRedirectionData(const FSoftObjectPath & InSource,const FSoftObjectPath & InFirstTarget,const FSoftObjectPath & InFinalTarget)
```

[Разбор связанной реализации](symbols-1252.md#sym-1251715)

<a id="sym-1251690"></a>

## FRedirectCollector::EnumerateRedirectsUnderLock

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 167 · prototype

```
void FRedirectCollector::EnumerateRedirectsUnderLock(TFunctionRef<void (FRedirectionData &)>) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239681)

Комментарий исходника

```
Access to the collected list of redirects through a callback function. The function is called inside the
RedirectCollector's lock and must not call any other functions on the RedirectCollector; doing so will deadlock.
```

<a id="sym-1251691"></a>

## FRedirectCollector::GetAllSourcePathsForTargetPath

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 170 · prototype

```
void FRedirectCollector::GetAllSourcePathsForTargetPath(const FSoftObjectPath & TargetPath,TArray<FSoftObjectPath> & OutSourcePaths) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239673)

Комментарий исходника

```
Returns the set of paths, if any, that are redirected TO the provided path.
```

<a id="sym-1251692"></a>

## FRedirectCollector::AddObjectPathRedirectionInternal

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 175 · prototype

```
void FRedirectCollector::AddObjectPathRedirectionInternal(const FSoftObjectPath & Source,const FSoftObjectPath & Destination)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239674)

Комментарий исходника

```
Handles adding forward and reverse map entries. Must be called while holding the critical section
```

<a id="sym-1251693"></a>

## FRedirectCollector::TryRemoveObjectPathRedirectionInternal

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 178 · prototype

```
bool FRedirectCollector::TryRemoveObjectPathRedirectionInternal(const FSoftObjectPath & Source)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239678)

Комментарий исходника

```
Handles removing forward and reverse map entries. Must be called while holding the critical section
```

<a id="sym-1251694"></a>

## FRedirectCollector::TraverseToFinalTarget

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 185 · prototype

```
const FSoftObjectPath & FRedirectCollector::TraverseToFinalTarget(const FSoftObjectPath * FirstTarget) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239675)

Комментарий исходника

```
Searches the graph of FirstTargets starting at the input FirstTarget, to find the FinalTarget, the first one
that is not itself a registered redirector. FirstTarget must not be null, see comment in function. Must be
called while holding the critical section.
```

<a id="sym-1251695"></a>

## FRedirectCollector::ShouldTrackPackageReferenceTypes

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 192 · prototype

```
bool FRedirectCollector::ShouldTrackPackageReferenceTypes()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239676)

Комментарий исходника

```
Return whether SoftObjectPathExclusions are currently being tracked, based on commandline and cook phase.
```

<a id="sym-1251696"></a>

## FRedirectCollector::FSimpleOrChainedRedirect::FSimpleOrChainedRedirect

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 212 · prototype

```
FRedirectCollector::FSimpleOrChainedRedirect::FSimpleOrChainedRedirect()
```

[Разбор связанной реализации](symbols-1252.md#sym-1251704)

<a id="sym-1251697"></a>

## FRedirectCollector::FSimpleOrChainedRedirect::FSimpleOrChainedRedirect

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 213 · prototype

```
FRedirectCollector::FSimpleOrChainedRedirect::FSimpleOrChainedRedirect(FSoftObjectPath InSimpleTarget)
```

[Разбор связанной реализации](symbols-1252.md#sym-1251705)

<a id="sym-1251698"></a>

## FRedirectCollector::FSimpleOrChainedRedirect::FSimpleOrChainedRedirect

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 214 · prototype

```
FRedirectCollector::FSimpleOrChainedRedirect::FSimpleOrChainedRedirect(FSoftObjectPath InFirstTarget,FSoftObjectPath InFinalTarget)
```

[Разбор связанной реализации](symbols-1252.md#sym-1251706)

<a id="sym-1251699"></a>

## FRedirectCollector::FSimpleOrChainedRedirect::ConstructSimpleOrChained

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 215 · prototype

```
FSimpleOrChainedRedirect FRedirectCollector::FSimpleOrChainedRedirect::ConstructSimpleOrChained(FSoftObjectPath InFirstTarget,FSoftObjectPath InFinalTarget)
```

[Разбор связанной реализации](symbols-1252.md#sym-1251707)

<a id="sym-1251700"></a>

## FRedirectCollector::FSimpleOrChainedRedirect::GetFirstTarget

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 218 · prototype

```
const FSoftObjectPath & FRedirectCollector::FSimpleOrChainedRedirect::GetFirstTarget() const
```

[Разбор связанной реализации](symbols-1252.md#sym-1251708)

<a id="sym-1251701"></a>

## FRedirectCollector::FSimpleOrChainedRedirect::GetFinalTarget

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 219 · prototype

```
const FSoftObjectPath & FRedirectCollector::FSimpleOrChainedRedirect::GetFinalTarget() const
```

[Разбор связанной реализации](symbols-1252.md#sym-1251709)

<a id="sym-1251702"></a>

## FRedirectCollector::FSimpleOrChainedRedirect::IsSimpleRedirect

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 220 · prototype

```
bool FRedirectCollector::FSimpleOrChainedRedirect::IsSimpleRedirect() const
```

[Разбор связанной реализации](symbols-1252.md#sym-1251710)

<a id="sym-1251703"></a>

## FRedirectCollector::FSimpleOrChainedRedirect::IsChainedRedirect

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 221 · prototype

```
bool FRedirectCollector::FSimpleOrChainedRedirect::IsChainedRedirect() const
```

[Разбор связанной реализации](symbols-1252.md#sym-1251711)

<a id="sym-1251704"></a>

## FRedirectCollector::FSimpleOrChainedRedirect::FSimpleOrChainedRedirect

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 256 · function

```
FRedirectCollector::FSimpleOrChainedRedirect::FSimpleOrChainedRedirect()
```

Границы Ctags · строки 256–259

```
258 Пустое тело функции.
```

<a id="sym-1251705"></a>

## FRedirectCollector::FSimpleOrChainedRedirect::FSimpleOrChainedRedirect

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 261 · function

```
FRedirectCollector::FSimpleOrChainedRedirect::FSimpleOrChainedRedirect(FSoftObjectPath InSimpleTarget)
```

Границы Ctags · строки 261–265

```
264 Пустое тело функции.
```

<a id="sym-1251706"></a>

## FRedirectCollector::FSimpleOrChainedRedirect::FSimpleOrChainedRedirect

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 267 · function

```
FRedirectCollector::FSimpleOrChainedRedirect::FSimpleOrChainedRedirect(FSoftObjectPath InFirstTarget,FSoftObjectPath InFinalTarget)
```

Границы Ctags · строки 267–272

```
271 Пустое тело функции.
```

<a id="sym-1251707"></a>

## FRedirectCollector::FSimpleOrChainedRedirect::ConstructSimpleOrChained

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 275 · function

```
FRedirectCollector::FSimpleOrChainedRedirect FRedirectCollector::FSimpleOrChainedRedirect::ConstructSimpleOrChained(FSoftObjectPath InFirstTarget,FSoftObjectPath InFinalTarget)
```

Границы Ctags · строки 275–281

```
278 Возвращает InFirstTarget == InFinalTarget ? FSimpleOrChainedRedirect(MoveTemp(InFirstTarget)) : FSimpleOrChainedRedirect(MoveTemp(InFirstTarget), MoveTemp(InFinalTarget))
```

<a id="sym-1251708"></a>

## FRedirectCollector::FSimpleOrChainedRedirect::GetFirstTarget

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 283 · function

```
const FSoftObjectPath & FRedirectCollector::FSimpleOrChainedRedirect::GetFirstTarget() const
```

Границы Ctags · строки 283–288

```
285 Возвращает IsSimpleRedirect() ? Data.Get<FSoftObjectPath>() : Data.Get<TUniquePtr<FChainedRedirectionData>>()->FirstTarget
```

<a id="sym-1251709"></a>

## FRedirectCollector::FSimpleOrChainedRedirect::GetFinalTarget

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 290 · function

```
const FSoftObjectPath & FRedirectCollector::FSimpleOrChainedRedirect::GetFinalTarget() const
```

Границы Ctags · строки 290–295

```
292 Возвращает IsSimpleRedirect() ? Data.Get<FSoftObjectPath>() : Data.Get<TUniquePtr<FChainedRedirectionData>>()->FinalTarget
```

<a id="sym-1251710"></a>

## FRedirectCollector::FSimpleOrChainedRedirect::IsSimpleRedirect

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 297 · function

```
bool FRedirectCollector::FSimpleOrChainedRedirect::IsSimpleRedirect() const
```

Границы Ctags · строки 297–300

```
299 Возвращает Data.IsType<FSoftObjectPath>()
```

<a id="sym-1251711"></a>

## FRedirectCollector::FSimpleOrChainedRedirect::IsChainedRedirect

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 302 · function

```
bool FRedirectCollector::FSimpleOrChainedRedirect::IsChainedRedirect() const
```

Границы Ctags · строки 302–305

```
304 Возвращает Data.IsType<TUniquePtr<FChainedRedirectionData>>()
```

<a id="sym-1251712"></a>

## FRedirectCollector::FRedirectionData::GetSource

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 307 · function

```
const FSoftObjectPath & FRedirectCollector::FRedirectionData::GetSource() const
```

Границы Ctags · строки 307–310

```
309 Возвращает Source
```

<a id="sym-1251713"></a>

## FRedirectCollector::FRedirectionData::GetFirstTarget

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 312 · function

```
const FSoftObjectPath & FRedirectCollector::FRedirectionData::GetFirstTarget() const
```

Границы Ctags · строки 312–315

```
314 Возвращает FirstTarget
```

<a id="sym-1251714"></a>

## FRedirectCollector::FRedirectionData::GetFinalTarget

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 317 · function

```
const FSoftObjectPath & FRedirectCollector::FRedirectionData::GetFinalTarget() const
```

Границы Ctags · строки 317–320

```
319 Возвращает FinalTarget
```

<a id="sym-1251715"></a>

## FRedirectCollector::FRedirectionData::FRedirectionData

Source/Runtime/CoreUObject/Public/Misc/RedirectCollector.h, строка 322 · function

```
FRedirectCollector::FRedirectionData::FRedirectionData(const FSoftObjectPath & InSource,const FSoftObjectPath & InFirstTarget,const FSoftObjectPath & InFinalTarget)
```

Границы Ctags · строки 322–326

```
325 Пустое тело функции.
```

<a id="sym-1251716"></a>

## FindPackageReferencesInObject

Source/Runtime/CoreUObject/Public/Misc/ReferenceDebugging.h, строка 20 · prototype

```
void FindPackageReferencesInObject(const UObject * RootObject,const TArray<FName> & PackagesReferenced,TFunctionRef<void (FName,const FString &)> Callback)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239683)

Комментарий исходника

```
Given a root object, this function will call the callback every time it encounters a reference in the root object
(including all inlined/instanced UObjects.  The returned references will be in an easily understood debugging
format so that they're easy to understand the context.

For example,
Actions[2](GameFeatureAction_Activities)->ObjectActivitiesInfo[0].TargetReference

Where TargetReference was one of the listed PackagesReferenced.  The point of this function is to assist in the
reporting of references between objects you need to show the developer.
```

<a id="sym-1251717"></a>

## UTextBuffer::UTextBuffer

Source/Runtime/CoreUObject/Public/Misc/TextBuffer.h, строка 34 · prototype

```
UTextBuffer::UTextBuffer(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239685)

Комментарий исходника

```
Default constructor for UObject system
```

<a id="sym-1251718"></a>

## UTextBuffer::UTextBuffer

Source/Runtime/CoreUObject/Public/Misc/TextBuffer.h, строка 42 · prototype

```
UTextBuffer::UTextBuffer(const FObjectInitializer & ObjectInitializer,const TCHAR * InText)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239687)

Комментарий исходника

```
Creates and initializes a new text buffer.

@param ObjectInitializer Initialization properties.
@param InText The initial text.
```

<a id="sym-1251719"></a>

## UTextBuffer::UTextBuffer

Source/Runtime/CoreUObject/Public/Misc/TextBuffer.h, строка 49 · prototype

```
UTextBuffer::UTextBuffer(const TCHAR * InText)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239686)

Комментарий исходника

```
Creates and initializes a new text buffer.

@param InText - The initial text.
```

<a id="sym-1251720"></a>

## UTextBuffer::GetText

Source/Runtime/CoreUObject/Public/Misc/TextBuffer.h, строка 58 · function

```
const FString & UTextBuffer::GetText() const
```

Границы Ctags · строки 58–61

```
60 Возвращает Text
```

<a id="sym-1251721"></a>

## UTextBuffer::Serialize

Source/Runtime/CoreUObject/Public/Misc/TextBuffer.h, строка 65 · prototype

```
void UTextBuffer::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239690)

<a id="sym-1251722"></a>

## UTextBuffer::Serialize

Source/Runtime/CoreUObject/Public/Misc/TextBuffer.h, строка 66 · prototype

```
void UTextBuffer::Serialize(FStructuredArchive::FRecord Record)
```

Реализация для этой записи пока не установлена.

<a id="sym-1251723"></a>

## UTextBuffer::Serialize

Source/Runtime/CoreUObject/Public/Misc/TextBuffer.h, строка 67 · prototype

```
void UTextBuffer::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239688)

<a id="sym-1251724"></a>

## UTextBuffer::Serialize

Source/Runtime/CoreUObject/Public/Misc/TextBuffer.h, строка 68 · prototype

```
void UTextBuffer::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category,const double Time)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239689)

<a id="sym-1251725"></a>

## UE::Transaction::FPersistentObjectRef::FPersistentObjectRef

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 38 · prototype

```
UE::Transaction::FPersistentObjectRef::FPersistentObjectRef()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1251726"></a>

## UE::Transaction::FPersistentObjectRef::FPersistentObjectRef

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 39 · prototype

```
UE_API UE::Transaction::FPersistentObjectRef::FPersistentObjectRef(UObject * InObject)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239692)

<a id="sym-1251727"></a>

## UE::Transaction::FPersistentObjectRef::Serialize

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 41 · function

```
bool UE::Transaction::FPersistentObjectRef::Serialize(FArchive & Ar)
```

AST · строки 41–45

```
43 Операция — Ar << *this
44 Возвращает true
```

<a id="sym-1251728"></a>

## UE::Transaction::operator <<

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 47 · function

```
FArchive & UE::Transaction::operator <<(FArchive & Ar,FPersistentObjectRef & ReferencedObject)
```

Границы Ctags · строки 47–53

```
49 Операция — Ar << (std::underlying_type_t<EReferenceType>&)ReferencedObject.ReferenceType
50 Операция — Ar << ReferencedObject.RootObject
51 Операция — Ar << ReferencedObject.SubObjectHierarchyIDs
52 Возвращает Ar
```

<a id="sym-1251729"></a>

## UE::Transaction::operator ==

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 55 · function

```
bool UE::Transaction::operator ==(const FPersistentObjectRef & LHS,const FPersistentObjectRef & RHS)
```

AST · строки 55–60

```
57 Возвращает LHS.ReferenceType == RHS.ReferenceType && LHS.RootObject == RHS.RootObject && (LHS.ReferenceType != EReferenceType::SubObject || LHS.SubObjectHierarchyIDs == RHS.SubObjectHierarchyIDs)
```

<a id="sym-1251730"></a>

## UE::Transaction::operator !=

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 62 · function

```
bool UE::Transaction::operator !=(const FPersistentObjectRef & LHS,const FPersistentObjectRef & RHS)
```

AST · строки 62–65

```
64 Возвращает !(LHS == RHS)
```

<a id="sym-1251731"></a>

## UE::Transaction::GetTypeHash

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 67 · function

```
uint32 UE::Transaction::GetTypeHash(const FPersistentObjectRef & InObjRef)
```

AST · строки 67–70

```
69 Возвращает HashCombine(::GetTypeHash(InObjRef.ReferenceType), GetTypeHash(InObjRef.RootObject))
```

<a id="sym-1251732"></a>

## UE::Transaction::FPersistentObjectRef::IsRootObjectReference

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 72 · function

```
bool UE::Transaction::FPersistentObjectRef::IsRootObjectReference() const
```

Результат определяет оператор == для левого операнда ReferenceType и правого операнда EReferenceType::RootObject.

AST · строки 72–75

```
74 Возвращает ReferenceType == EReferenceType::RootObject
```

<a id="sym-1251733"></a>

## UE::Transaction::FPersistentObjectRef::IsSubObjectReference

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 77 · function

```
bool UE::Transaction::FPersistentObjectRef::IsSubObjectReference() const
```

Результат определяет оператор == для левого операнда ReferenceType и правого операнда EReferenceType::SubObject.

AST · строки 77–80

```
79 Возвращает ReferenceType == EReferenceType::SubObject
```

<a id="sym-1251734"></a>

## UE::Transaction::FPersistentObjectRef::Get

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 82 · prototype

```
UE_API UObject * UE::Transaction::FPersistentObjectRef::Get() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239694)

<a id="sym-1251735"></a>

## UE::Transaction::FPersistentObjectRef::AddReferencedObjects

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 84 · prototype

```
UE_API void UE::Transaction::FPersistentObjectRef::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239695)

<a id="sym-1251736"></a>

## UE::Transaction::FPersistentObjectRef::GetOnUseOuterDelegates

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 87 · prototype

```
UE_API TArray<OnUseOuterDelegate> & UE::Transaction::FPersistentObjectRef::GetOnUseOuterDelegates()
```

Реализация для этой записи пока не установлена.

<a id="sym-1251737"></a>

## UE::Transaction::FSerializedTaggedData::FromOffsetAndSize

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 114 · prototype

```
UE_API FSerializedTaggedData UE::Transaction::FSerializedTaggedData::FromOffsetAndSize(const int64 InOffset,const int64 InSize)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239697)

<a id="sym-1251738"></a>

## UE::Transaction::FSerializedTaggedData::FromStartAndEnd

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 115 · prototype

```
UE_API FSerializedTaggedData UE::Transaction::FSerializedTaggedData::FromStartAndEnd(const int64 InStart,const int64 InEnd)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239698)

<a id="sym-1251739"></a>

## UE::Transaction::FSerializedTaggedData::AppendSerializedData

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 117 · prototype

```
UE_API void UE::Transaction::FSerializedTaggedData::AppendSerializedData(const int64 InOffset,const int64 InSize)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239699)

<a id="sym-1251740"></a>

## UE::Transaction::FSerializedTaggedData::AppendSerializedData

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 118 · prototype

```
UE_API void UE::Transaction::FSerializedTaggedData::AppendSerializedData(const FSerializedTaggedData & InData)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239700)

<a id="sym-1251741"></a>

## UE::Transaction::FSerializedTaggedData::HasSerializedData

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 120 · prototype

```
UE_API bool UE::Transaction::FSerializedTaggedData::HasSerializedData() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239701)

<a id="sym-1251742"></a>

## UE::Transaction::FSerializedTaggedData::GetStart

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 122 · function

```
int64 UE::Transaction::FSerializedTaggedData::GetStart() const
```

AST · строки 122–125

```
124 Возвращает DataOffset
```

<a id="sym-1251743"></a>

## UE::Transaction::FSerializedTaggedData::GetEnd

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 127 · function

```
int64 UE::Transaction::FSerializedTaggedData::GetEnd() const
```

AST · строки 127–130

```
129 Возвращает DataOffset + DataSize
```

<a id="sym-1251744"></a>

## UE::Transaction::operator ==

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 132 · function

```
bool UE::Transaction::operator ==(const FSerializedTaggedData & LHS,const FSerializedTaggedData & RHS)
```

AST · строки 132–136

```
134 Возвращает LHS.DataOffset == RHS.DataOffset && LHS.DataSize == RHS.DataSize
```

<a id="sym-1251745"></a>

## UE::Transaction::operator !=

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 138 · function

```
bool UE::Transaction::operator !=(const FSerializedTaggedData & LHS,const FSerializedTaggedData & RHS)
```

AST · строки 138–141

```
140 Возвращает !(LHS == RHS)
```

<a id="sym-1251746"></a>

## UE::Transaction::FSerializedObjectData::Serialize

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 153 · function

```
bool UE::Transaction::FSerializedObjectData::Serialize(FArchive & Ar)
```

AST · строки 153–157

```
155 Операция — Ar << *this
156 Возвращает true
```

<a id="sym-1251747"></a>

## UE::Transaction::operator <<

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 159 · function

```
FArchive & UE::Transaction::operator <<(FArchive & Ar,FSerializedObjectData & SerializedData)
```

Границы Ctags · строки 159–163

```
161 Операция — Ar << SerializedData.Data
162 Возвращает Ar
```

<a id="sym-1251748"></a>

## UE::Transaction::operator ==

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 165 · function

```
bool UE::Transaction::operator ==(const FSerializedObjectData & LHS,const FSerializedObjectData & RHS)
```

Результат определяет оператор == для левого операнда LHS.Data и правого операнда RHS.Data.

AST · строки 165–168

```
167 Возвращает LHS.Data == RHS.Data
```

<a id="sym-1251749"></a>

## UE::Transaction::operator !=

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 170 · function

```
bool UE::Transaction::operator !=(const FSerializedObjectData & LHS,const FSerializedObjectData & RHS)
```

AST · строки 170–173

```
172 Возвращает !(LHS == RHS)
```

<a id="sym-1251750"></a>

## UE::Transaction::FSerializedObjectData::Read

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 175 · prototype

```
UE_API void UE::Transaction::FSerializedObjectData::Read(void * Dest,int64 Offset,int64 Num) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239702)

<a id="sym-1251751"></a>

## UE::Transaction::FSerializedObjectData::Write

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 176 · prototype

```
UE_API void UE::Transaction::FSerializedObjectData::Write(const void * Src,int64 Offset,int64 Num)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239703)

<a id="sym-1251752"></a>

## UE::Transaction::FSerializedObjectData::GetPtr

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 178 · function

```
const void * UE::Transaction::FSerializedObjectData::GetPtr(int64 Offset) const
```

AST · строки 178–181

```
180 Возвращает &Data[Offset]
```

<a id="sym-1251753"></a>

## UE::Transaction::FSerializedObjectData::Reset

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 183 · function

```
void UE::Transaction::FSerializedObjectData::Reset()
```

Передаёт управление Data.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает Data.Reset()
```

<a id="sym-1251754"></a>

## UE::Transaction::FSerializedObjectData::Num

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 188 · function

```
int64 UE::Transaction::FSerializedObjectData::Num() const
```

Возвращает результат Data.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает Data.Num()
```

<a id="sym-1251755"></a>

## UE::Transaction::FSerializedObjectInfo::FSerializedObjectInfo

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 200 · prototype

```
UE::Transaction::FSerializedObjectInfo::FSerializedObjectInfo()
```

Явное объявление · строки 200–200

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1251756"></a>

## UE::Transaction::FSerializedObjectInfo::FSerializedObjectInfo

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 202 · function

```
UE::Transaction::FSerializedObjectInfo::FSerializedObjectInfo(const UObject * InObject)
```

Передаёт управление SetObject с аргументами InObject. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает SetObject(InObject)
```

<a id="sym-1251757"></a>

## UE::Transaction::FSerializedObjectInfo::SetObject

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 207 · function

```
void UE::Transaction::FSerializedObjectInfo::SetObject(const UObject * InObject)
```

AST · строки 207–211

```
209 Вызывает FTransactionObjectId::SetObject(InObject)
210 Записывает в bIsPendingKill значение !IsValid(InObject)
```

<a id="sym-1251758"></a>

## UE::Transaction::FSerializedObjectInfo::Reset

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 213 · function

```
void UE::Transaction::FSerializedObjectInfo::Reset()
```

AST · строки 213–217

```
215 Вызывает FTransactionObjectId::Reset()
216 Записывает в bIsPendingKill значение false
```

<a id="sym-1251759"></a>

## UE::Transaction::FSerializedObjectInfo::Swap

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 219 · function

```
void UE::Transaction::FSerializedObjectInfo::Swap(FSerializedObjectInfo & Other)
```

AST · строки 219–223

```
221 Вызывает FTransactionObjectId::Swap(Other)
222 Вызывает Exchange(bIsPendingKill, Other.bIsPendingKill)
```

<a id="sym-1251760"></a>

## UE::Transaction::FSerializedObject::Reset

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 232 · function

```
void UE::Transaction::FSerializedObject::Reset()
```

AST · строки 232–237

```
234 Вызывает SerializedData.Reset()
235 Вызывает ReferencedObjects.Reset()
236 Вызывает ReferencedNames.Reset()
```

<a id="sym-1251761"></a>

## UE::Transaction::FSerializedObject::Swap

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 239 · function

```
void UE::Transaction::FSerializedObject::Swap(FSerializedObject & Other)
```

AST · строки 239–244

```
241 Вызывает Exchange(SerializedData, Other.SerializedData)
242 Вызывает Exchange(ReferencedObjects, Other.ReferencedObjects)
243 Вызывает Exchange(ReferencedNames, Other.ReferencedNames)
```

<a id="sym-1251762"></a>

## UE::Transaction::FDiffableObject::SetObject

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 259 · function

```
void UE::Transaction::FDiffableObject::SetObject(const UObject * InObject)
```

AST · строки 259–264

```
261 Вызывает ObjectInfo.SetObject(InObject)
262 Записывает в ObjectArchetype значение FPersistentObjectRef(InObject->GetArchetype())
263 Записывает в ObjectFlags значение InObject->GetFlags()
```

<a id="sym-1251763"></a>

## UE::Transaction::FDiffableObject::Reset

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 266 · function

```
void UE::Transaction::FDiffableObject::Reset()
```

AST · строки 266–273

```
268 Вызывает ObjectInfo.Reset()
269 Записывает в ObjectArchetype значение FPersistentObjectRef()
270 Записывает в ObjectFlags значение RF_NoFlags
271 Вызывает SerializedData.Reset()
272 Вызывает SerializedTaggedData.Reset()
```

<a id="sym-1251764"></a>

## UE::Transaction::FDiffableObject::Swap

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 275 · function

```
void UE::Transaction::FDiffableObject::Swap(FDiffableObject & Other)
```

AST · строки 275–282

```
277 Вызывает ObjectInfo.Swap(Other.ObjectInfo)
278 Вызывает Exchange(ObjectArchetype, Other.ObjectArchetype)
279 Вызывает Exchange(ObjectFlags, Other.ObjectFlags)
280 Вызывает Exchange(SerializedData, Other.SerializedData)
281 Вызывает Exchange(SerializedTaggedData, Other.SerializedTaggedData)
```

<a id="sym-1251765"></a>

## UE::Transaction::FSerializedObjectDataReader::FSerializedObjectDataReader

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 307 · prototype

```
UE_API UE::Transaction::FSerializedObjectDataReader::FSerializedObjectDataReader(const FSerializedObject & InSerializedObject)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239704)

<a id="sym-1251766"></a>

## UE::Transaction::FSerializedObjectDataReader::Tell

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 309 · function

```
int64 UE::Transaction::FSerializedObjectDataReader::Tell()
```

AST · строки 309–309

```
309 Возвращает Offset
```

<a id="sym-1251767"></a>

## UE::Transaction::FSerializedObjectDataReader::Seek

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 310 · function

```
void UE::Transaction::FSerializedObjectDataReader::Seek(int64 InPos)
```

Выполняет присваивание Offset из InPos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 310–310

```
310 Записывает в Offset значение InPos
```

<a id="sym-1251768"></a>

## UE::Transaction::FSerializedObjectDataReader::TotalSize

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 311 · function

```
int64 UE::Transaction::FSerializedObjectDataReader::TotalSize()
```

Возвращает результат SerializedObject.SerializedData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–311

```
311 Возвращает SerializedObject.SerializedData.Num()
```

<a id="sym-1251769"></a>

## UE::Transaction::FSerializedObjectDataReader::Serialize

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 314 · prototype

```
UE_API void UE::Transaction::FSerializedObjectDataReader::Serialize(void * SerData,int64 Num)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239705)

<a id="sym-1251770"></a>

## UE::Transaction::FSerializedObjectDataReader::operator <<

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 317 · prototype

```
UE_API FArchive & UE::Transaction::FSerializedObjectDataReader::operator <<(class FName & N)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239706)

<a id="sym-1251771"></a>

## UE::Transaction::FSerializedObjectDataReader::operator <<

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 318 · prototype

```
UE_API FArchive & UE::Transaction::FSerializedObjectDataReader::operator <<(class UObject * & Res)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239707)

<a id="sym-1251772"></a>

## UE::Transaction::Internal::FSerializedObjectDataWriterCommon::FSerializedObjectDataWriterCommon

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 331 · prototype

```
UE_API UE::Transaction::Internal::FSerializedObjectDataWriterCommon::FSerializedObjectDataWriterCommon(FSerializedObjectData & InSerializedData)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239708)

<a id="sym-1251773"></a>

## UE::Transaction::Internal::FSerializedObjectDataWriterCommon::Tell

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 333 · function

```
int64 UE::Transaction::Internal::FSerializedObjectDataWriterCommon::Tell()
```

AST · строки 333–333

```
333 Возвращает Offset
```

<a id="sym-1251774"></a>

## UE::Transaction::Internal::FSerializedObjectDataWriterCommon::Seek

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 334 · function

```
void UE::Transaction::Internal::FSerializedObjectDataWriterCommon::Seek(int64 InPos)
```

AST · строки 334–334

```
334 Вызывает checkSlow(Offset <= SerializedData.Num())
334 Записывает в Offset значение InPos
```

<a id="sym-1251775"></a>

## UE::Transaction::Internal::FSerializedObjectDataWriterCommon::TotalSize

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 335 · function

```
int64 UE::Transaction::Internal::FSerializedObjectDataWriterCommon::TotalSize()
```

Возвращает результат SerializedData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–335

```
335 Возвращает SerializedData.Num()
```

<a id="sym-1251776"></a>

## UE::Transaction::Internal::FSerializedObjectDataWriterCommon::Serialize

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 338 · prototype

```
UE_API void UE::Transaction::Internal::FSerializedObjectDataWriterCommon::Serialize(void * SerData,int64 Num)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239709)

<a id="sym-1251777"></a>

## UE::Transaction::Internal::FSerializedObjectDataWriterCommon::OnDataSerialized

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 340 · function

```
void UE::Transaction::Internal::FSerializedObjectDataWriterCommon::OnDataSerialized(int64 InOffset,int64 InNum)
```

AST · строки 340–340

```
340 Пустое тело функции.
```

<a id="sym-1251778"></a>

## UE::Transaction::FSerializedObjectDataWriter::FSerializedObjectDataWriter

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 352 · prototype

```
UE_API UE::Transaction::FSerializedObjectDataWriter::FSerializedObjectDataWriter(FSerializedObject & InSerializedObject)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239710)

<a id="sym-1251779"></a>

## UE::Transaction::FSerializedObjectDataWriter::operator <<

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 356 · prototype

```
UE_API FArchive & UE::Transaction::FSerializedObjectDataWriter::operator <<(class FName & N)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239711)

<a id="sym-1251780"></a>

## UE::Transaction::FSerializedObjectDataWriter::operator <<

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 357 · prototype

```
UE_API FArchive & UE::Transaction::FSerializedObjectDataWriter::operator <<(class UObject * & Res)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239712)

<a id="sym-1251781"></a>

## UE::Transaction::FDiffableObjectDataWriter::FDiffableObjectDataWriter

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 370 · prototype

```
UE_API UE::Transaction::FDiffableObjectDataWriter::FDiffableObjectDataWriter(FDiffableObject & InDiffableObject,TArrayView<const FProperty * > InPropertiesToSerialize=TArrayView<const FProperty * > ())
```

[Разбор связанной реализации](symbols-1240.md#sym-1239713)

<a id="sym-1251782"></a>

## UE::Transaction::FDiffableObjectDataWriter::GetTaggedDataKey

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 373 · prototype

```
UE_API FName UE::Transaction::FDiffableObjectDataWriter::GetTaggedDataKey() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239714)

<a id="sym-1251783"></a>

## UE::Transaction::FDiffableObjectDataWriter::DoesObjectMatchDiffableObject

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 375 · prototype

```
UE_API bool UE::Transaction::FDiffableObjectDataWriter::DoesObjectMatchDiffableObject(const UObject * Obj) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239715)

<a id="sym-1251784"></a>

## UE::Transaction::FDiffableObjectDataWriter::ShouldSkipProperty

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 377 · prototype

```
UE_API bool UE::Transaction::FDiffableObjectDataWriter::ShouldSkipProperty(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239716)

<a id="sym-1251785"></a>

## UE::Transaction::FDiffableObjectDataWriter::MarkScriptSerializationStart

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 379 · prototype

```
UE_API void UE::Transaction::FDiffableObjectDataWriter::MarkScriptSerializationStart(const UObject * Obj)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239717)

<a id="sym-1251786"></a>

## UE::Transaction::FDiffableObjectDataWriter::MarkScriptSerializationEnd

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 380 · prototype

```
UE_API void UE::Transaction::FDiffableObjectDataWriter::MarkScriptSerializationEnd(const UObject * Obj)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239718)

<a id="sym-1251787"></a>

## UE::Transaction::FDiffableObjectDataWriter::OnDataSerialized

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 382 · prototype

```
UE_API void UE::Transaction::FDiffableObjectDataWriter::OnDataSerialized(int64 InOffset,int64 InNum)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239719)

<a id="sym-1251788"></a>

## UE::Transaction::FDiffableObjectDataWriter::operator <<

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 385 · prototype

```
UE_API FArchive & UE::Transaction::FDiffableObjectDataWriter::operator <<(class FName & N)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239720)

<a id="sym-1251789"></a>

## UE::Transaction::FDiffableObjectDataWriter::operator <<

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 386 · prototype

```
UE_API FArchive & UE::Transaction::FDiffableObjectDataWriter::operator <<(class UObject * & Res)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239721)

<a id="sym-1251790"></a>

## UE::Transaction::FDiffableObjectDataWriter::FCachedPropertyKey::SyncCache

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 392 · prototype

```
FName UE::Transaction::FDiffableObjectDataWriter::FCachedPropertyKey::SyncCache(const FArchiveSerializedPropertyChain & InPropertyChain)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239722)

<a id="sym-1251791"></a>

## UE::Transaction::FDiffableObjectDataWriter::FCachedTaggedDataEntry::SyncCache

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 402 · prototype

```
FSerializedTaggedData & UE::Transaction::FDiffableObjectDataWriter::FCachedTaggedDataEntry::SyncCache(FDiffableObject & InDiffableObject,const FName InSerializedTaggedDataKey)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239723)

<a id="sym-1251792"></a>

## UE::Transaction::DiffUtil::IsGeneratingDiffableObject

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 424 · prototype

```
UE_API bool UE::Transaction::DiffUtil::IsGeneratingDiffableObject(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239724)

<a id="sym-1251793"></a>

## UE::Transaction::DiffUtil::GetDiffableObject

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 456 · prototype

```
UE_API FDiffableObject UE::Transaction::DiffUtil::GetDiffableObject(const UObject * Object,const FGetDiffableObjectOptions & Options=FGetDiffableObjectOptions ())
```

[Разбор связанной реализации](symbols-1240.md#sym-1239725)

Комментарий исходника

```
Get an object snapshot that can be diffed later.
```

<a id="sym-1251794"></a>

## UE::Transaction::DiffUtil::FGenerateObjectDiffOptions::FGenerateObjectDiffOptions

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 460 · function

```
UE::Transaction::DiffUtil::FGenerateObjectDiffOptions::FGenerateObjectDiffOptions()
```

Выполняет присваивание ArchetypeOptions.bSerializeEvenIfPendingKill из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 460–463

```
462 Записывает в ArchetypeOptions.bSerializeEvenIfPendingKill значение true
```

<a id="sym-1251795"></a>

## UE::Transaction::DiffUtil::FDiffableObjectArchetypeCache::GetArchetypeDiffableObject

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 487 · prototype

```
const FDiffableObject & UE::Transaction::DiffUtil::FDiffableObjectArchetypeCache::GetArchetypeDiffableObject(const UObject * Archetype,const FGetDiffableObjectOptions & Options)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239726)

<a id="sym-1251796"></a>

## UE::Transaction::DiffUtil::GenerateObjectDiff

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 496 · prototype

```
UE_API FTransactionObjectDeltaChange UE::Transaction::DiffUtil::GenerateObjectDiff(const FDiffableObject & OldDiffableObject,const FDiffableObject & NewDiffableObject,const FGenerateObjectDiffOptions & DiffOptions=FGenerateObjectDiffOptions (),FDiffableObjectArchetypeCache * ArchetypeCache=nullptr)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239731)

Комментарий исходника

```
Generate a diff between the two object snapshots.
```

<a id="sym-1251797"></a>

## UE::Transaction::DiffUtil::GenerateObjectDiff

Source/Runtime/CoreUObject/Public/Misc/TransactionCommon.h, строка 497 · prototype

```
UE_API void UE::Transaction::DiffUtil::GenerateObjectDiff(const FDiffableObject & OldDiffableObject,const FDiffableObject & NewDiffableObject,FTransactionObjectDeltaChange & OutDeltaChange,const FGenerateObjectDiffOptions & DiffOptions=FGenerateObjectDiffOptions (),FDiffableObjectArchetypeCache * ArchetypeCache=nullptr)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239732)

<a id="sym-1251798"></a>

## FTransactionObjectDeltaChange::FTransactionObjectDeltaChange

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 16 · function

```
FTransactionObjectDeltaChange::FTransactionObjectDeltaChange()
```

AST · строки 16–23

```
17 Инициализирует — : bHasNameChange(false) , bHasOuterChange(false) , bHasExternalPackageChange(false) , bHasPendingKillChange(false) , bHasNonPropertyChanges(false)
22 Пустое тело функции.
```

<a id="sym-1251799"></a>

## FTransactionObjectDeltaChange::HasChanged

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 25 · function

```
bool FTransactionObjectDeltaChange::HasChanged() const
```

AST · строки 25–28

```
27 Возвращает bHasNameChange || bHasOuterChange || bHasExternalPackageChange || bHasPendingKillChange || bHasNonPropertyChanges || ChangedProperties.Num() > 0
```

<a id="sym-1251800"></a>

## FTransactionObjectDeltaChange::Merge

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 30 · function

```
void FTransactionObjectDeltaChange::Merge(const FTransactionObjectDeltaChange & InOther)
```

AST · строки 30–42

```
32 Обновляет bHasNameChange операцией |= с InOther.bHasNameChange
33 Обновляет bHasOuterChange операцией |= с InOther.bHasOuterChange
34 Обновляет bHasExternalPackageChange операцией |= с InOther.bHasExternalPackageChange
35 Обновляет bHasPendingKillChange операцией |= с InOther.bHasPendingKillChange
36 Обновляет bHasNonPropertyChanges операцией |= с InOther.bHasNonPropertyChanges
38 Перебор — for (const FName& OtherChangedPropName : InOther.ChangedProperties)
40   Вызывает ChangedProperties.AddUnique(OtherChangedPropName)
```

<a id="sym-1251801"></a>

## FTransactionObjectId::FTransactionObjectId

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 64 · prototype

```
FTransactionObjectId::FTransactionObjectId()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1251802"></a>

## FTransactionObjectId::FTransactionObjectId

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 66 · function

```
FTransactionObjectId::FTransactionObjectId(const UObject * Object)
```

Передаёт управление SetObject с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает SetObject(Object)
```

<a id="sym-1251803"></a>

## FTransactionObjectId::FTransactionObjectId

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 71 · function

```
FTransactionObjectId::FTransactionObjectId(const FName InObjectPackageName,const FName InObjectName,const FName InObjectPathName,const FName InObjectOuterPathName,const FName InObjectExternalPackageName,const FName InObjectClassPathName)
```

AST · строки 71–79

```
72 Инициализирует — : ObjectPackageName(InObjectPackageName) , ObjectName(InObjectName) , ObjectPathName(InObjectPathName) , ObjectOuterPathName(InObjectOuterPathName) , ObjectExternalPackageName(InObjectExternalPackageName) , ObjectClassPathName(InObjectClassPathName)
78 Пустое тело функции.
```

<a id="sym-1251804"></a>

## FTransactionObjectId::SetObject

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 81 · prototype

```
void FTransactionObjectId::SetObject(const UObject * Object)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239733)

<a id="sym-1251805"></a>

## FTransactionObjectId::Reset

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 83 · function

```
void FTransactionObjectId::Reset()
```

AST · строки 83–91

```
85 Записывает в ObjectPackageName значение FName()
86 Записывает в ObjectName значение FName()
87 Записывает в ObjectPathName значение FName()
88 Записывает в ObjectOuterPathName значение FName()
89 Записывает в ObjectExternalPackageName значение FName()
90 Записывает в ObjectClassPathName значение FName()
```

<a id="sym-1251806"></a>

## FTransactionObjectId::Swap

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 93 · function

```
void FTransactionObjectId::Swap(FTransactionObjectId & Other)
```

AST · строки 93–101

```
95 Вызывает Exchange(ObjectPackageName, Other.ObjectPackageName)
96 Вызывает Exchange(ObjectName, Other.ObjectName)
97 Вызывает Exchange(ObjectPathName, Other.ObjectPathName)
98 Вызывает Exchange(ObjectOuterPathName, Other.ObjectOuterPathName)
99 Вызывает Exchange(ObjectExternalPackageName, Other.ObjectExternalPackageName)
100 Вызывает Exchange(ObjectClassPathName, Other.ObjectClassPathName)
```

<a id="sym-1251807"></a>

## operator ==

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 103 · function

```
bool operator ==(const FTransactionObjectId & LHS,const FTransactionObjectId & RHS)
```

AST · строки 103–109

```
106 Возвращает LHS.ObjectPathName == RHS.ObjectPathName && LHS.ObjectExternalPackageName == RHS.ObjectExternalPackageName && LHS.ObjectClassPathName == RHS.ObjectClassPathName
```

<a id="sym-1251808"></a>

## operator !=

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 111 · function

```
bool operator !=(const FTransactionObjectId & LHS,const FTransactionObjectId & RHS)
```

AST · строки 111–114

```
113 Возвращает !(LHS == RHS)
```

<a id="sym-1251809"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 116 · function

```
uint32 GetTypeHash(const FTransactionObjectId & Id)
```

Возвращает результат GetTypeHash с аргументами Id.ObjectPathName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает GetTypeHash(Id.ObjectPathName)
```

<a id="sym-1251810"></a>

## FTransactionObjectEvent::FTransactionObjectEvent

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 183 · prototype

```
FTransactionObjectEvent::FTransactionObjectEvent()
```

Явное объявление · строки 183–183

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1251811"></a>

## FTransactionObjectEvent::FTransactionObjectEvent

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 185 · function

```
FTransactionObjectEvent::FTransactionObjectEvent(const FGuid & InTransactionId,const FGuid & InOperationId,const ETransactionObjectEventType InEventType,const ETransactionObjectChangeCreatedBy InObjectChangeCreatedBy,const FTransactionObjectChange & InObjectChange,const TSharedPtr<ITransactionObjectAnnotation> & InAnnotation)
```

AST · строки 185–195

```
186 Инициализирует — : TransactionId(InTransactionId) , OperationId(InOperationId) , EventType(InEventType) , ObjectChangeCreatedBy(InObjectChangeCreatedBy) , ObjectChange(InObjectChange) , Annotation(InAnnotation)
193 Вызывает check(TransactionId.IsValid())
194 Вызывает check(OperationId.IsValid())
```

<a id="sym-1251812"></a>

## FTransactionObjectEvent::GetTransactionId

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 198 · function

```
const FGuid & FTransactionObjectEvent::GetTransactionId() const
```

Границы Ctags · строки 198–201

```
200 Возвращает TransactionId
```

<a id="sym-1251813"></a>

## FTransactionObjectEvent::GetOperationId

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 204 · function

```
const FGuid & FTransactionObjectEvent::GetOperationId() const
```

Границы Ctags · строки 204–207

```
206 Возвращает OperationId
```

<a id="sym-1251814"></a>

## FTransactionObjectEvent::GetEventType

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 210 · function

```
ETransactionObjectEventType FTransactionObjectEvent::GetEventType() const
```

AST · строки 210–213

```
212 Возвращает EventType
```

<a id="sym-1251815"></a>

## FTransactionObjectEvent::GetObjectChangeCreatedBy

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 216 · function

```
ETransactionObjectChangeCreatedBy FTransactionObjectEvent::GetObjectChangeCreatedBy() const
```

AST · строки 216–219

```
218 Возвращает ObjectChangeCreatedBy
```

<a id="sym-1251816"></a>

## FTransactionObjectEvent::HasPendingKillChange

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 222 · function

```
bool FTransactionObjectEvent::HasPendingKillChange() const
```

AST · строки 222–225

```
224 Возвращает ObjectChange.DeltaChange.bHasPendingKillChange
```

<a id="sym-1251817"></a>

## FTransactionObjectEvent::HasNameChange

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 228 · function

```
bool FTransactionObjectEvent::HasNameChange() const
```

AST · строки 228–231

```
230 Возвращает ObjectChange.DeltaChange.bHasNameChange
```

<a id="sym-1251818"></a>

## FTransactionObjectEvent::GetOriginalObjectId

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 234 · function

```
const FTransactionObjectId & FTransactionObjectEvent::GetOriginalObjectId() const
```

Границы Ctags · строки 234–237

```
236 Возвращает ObjectChange.OriginalId
```

<a id="sym-1251819"></a>

## FTransactionObjectEvent::GetOriginalObjectFlags

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 240 · function

```
EObjectFlags FTransactionObjectEvent::GetOriginalObjectFlags() const
```

AST · строки 240–243

```
242 Возвращает ObjectChange.OriginalObjectFlags
```

<a id="sym-1251820"></a>

## FTransactionObjectEvent::GetOriginalObjectPackageName

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 246 · function

```
FName FTransactionObjectEvent::GetOriginalObjectPackageName() const
```

AST · строки 246–249

```
248 Возвращает ObjectChange.OriginalId.ObjectPackageName
```

<a id="sym-1251821"></a>

## FTransactionObjectEvent::GetOriginalObjectName

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 252 · function

```
FName FTransactionObjectEvent::GetOriginalObjectName() const
```

AST · строки 252–255

```
254 Возвращает ObjectChange.OriginalId.ObjectName
```

<a id="sym-1251822"></a>

## FTransactionObjectEvent::GetOriginalObjectPathName

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 258 · function

```
FName FTransactionObjectEvent::GetOriginalObjectPathName() const
```

AST · строки 258–261

```
260 Возвращает ObjectChange.OriginalId.ObjectPathName
```

<a id="sym-1251823"></a>

## FTransactionObjectEvent::GetOriginalObjectClassPathName

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 263 · function

```
FName FTransactionObjectEvent::GetOriginalObjectClassPathName() const
```

AST · строки 263–266

```
265 Возвращает ObjectChange.OriginalId.ObjectClassPathName
```

<a id="sym-1251824"></a>

## FTransactionObjectEvent::HasOuterChange

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 269 · function

```
bool FTransactionObjectEvent::HasOuterChange() const
```

AST · строки 269–272

```
271 Возвращает ObjectChange.DeltaChange.bHasOuterChange
```

<a id="sym-1251825"></a>

## FTransactionObjectEvent::HasExternalPackageChange

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 275 · function

```
bool FTransactionObjectEvent::HasExternalPackageChange() const
```

AST · строки 275–278

```
277 Возвращает ObjectChange.DeltaChange.bHasExternalPackageChange
```

<a id="sym-1251826"></a>

## FTransactionObjectEvent::GetOriginalObjectOuterPathName

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 281 · function

```
FName FTransactionObjectEvent::GetOriginalObjectOuterPathName() const
```

AST · строки 281–284

```
283 Возвращает ObjectChange.OriginalId.ObjectOuterPathName
```

<a id="sym-1251827"></a>

## FTransactionObjectEvent::GetOriginalObjectExternalPackageName

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 287 · function

```
FName FTransactionObjectEvent::GetOriginalObjectExternalPackageName() const
```

AST · строки 287–290

```
289 Возвращает ObjectChange.OriginalId.ObjectExternalPackageName
```

<a id="sym-1251828"></a>

## FTransactionObjectEvent::HasIdOrPendingKillChanges

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 293 · function

```
bool FTransactionObjectEvent::HasIdOrPendingKillChanges() const
```

AST · строки 293–296

```
295 Возвращает ObjectChange.DeltaChange.bHasNameChange || ObjectChange.DeltaChange.bHasOuterChange || ObjectChange.DeltaChange.bHasExternalPackageChange || ObjectChange.DeltaChange.bHasPendingKillChange
```

<a id="sym-1251829"></a>

## FTransactionObjectEvent::HasNonPropertyChanges

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 299 · function

```
bool FTransactionObjectEvent::HasNonPropertyChanges(const bool InSerializationOnly=false) const
```

AST · строки 299–302

```
301 Возвращает (!InSerializationOnly && HasIdOrPendingKillChanges()) || ObjectChange.DeltaChange.bHasNonPropertyChanges
```

<a id="sym-1251830"></a>

## FTransactionObjectEvent::HasPropertyChanges

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 305 · function

```
bool FTransactionObjectEvent::HasPropertyChanges() const
```

AST · строки 305–308

```
307 Возвращает ObjectChange.DeltaChange.ChangedProperties.Num() > 0
```

<a id="sym-1251831"></a>

## FTransactionObjectEvent::GetChangedProperties

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 311 · function

```
const TArray<FName> & FTransactionObjectEvent::GetChangedProperties() const
```

Границы Ctags · строки 311–314

```
313 Возвращает ObjectChange.DeltaChange.ChangedProperties
```

<a id="sym-1251832"></a>

## FTransactionObjectEvent::GetAnnotation

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 317 · function

```
TSharedPtr<ITransactionObjectAnnotation> FTransactionObjectEvent::GetAnnotation() const
```

AST · строки 317–320

```
319 Возвращает Annotation
```

<a id="sym-1251833"></a>

## FTransactionObjectEvent::Merge

Source/Runtime/CoreUObject/Public/Misc/TransactionObjectEvent.h, строка 323 · function

```
void FTransactionObjectEvent::Merge(const FTransactionObjectEvent & InOther)
```

AST · строки 323–331

```
325 Если (EventType == ETransactionObjectEventType::Snapshot)
327   Записывает в EventType значение InOther.EventType
330 Вызывает ObjectChange.DeltaChange.Merge(InOther.ObjectChange.DeltaChange)
```

<a id="sym-1251834"></a>

## UE::CoreUObject::TestEqual

Source/Runtime/CoreUObject/Public/Misc/UObjectTestUtils.h, строка 15 · function

```
bool UE::CoreUObject::TestEqual(const FString & What,const UEnumType Actual,const UEnumType Expected,FAutomationTestBase & InTestInstance)
```

AST с фрагментами · строки 15–40

```
18 Если (Actual != Expected)
20   Объявляет — const UEnum* EnumType = StaticEnum<UEnumType>();
21   Фрагмент с неоднозначным синтаксисом — const FString EnumNameStr =
22   Ветка препроцессора — #if WITH_EDITORONLY_DATA
23     Вызывает EnumType->GetDisplayNameText().ToString()
24     Ветка препроцессора — #else
25       Вызывает EnumType->GetName()
27   Объявляет — const FText ActualName = EnumType->GetDisplayNameTextByIndex(static_cast<int32>(Actual));
28   Объявляет — const FText ExpectedName = EnumType->GetDisplayNameTextByIndex(static_cast<int32>(Expected));
30   Вызывает InTestInstance.AddError(FString::Printf(TEXT("Expected '%s' to be %s::%s, but it was %s::%s."), *What, *EnumNameStr, *ExpectedName.ToString(), *EnumNameStr, *ActualName.ToString()), 1)
36   Возвращает false
39 Возвращает true
```

<a id="sym-1251835"></a>

## UE::CoreUObject::TestNotEqual

Source/Runtime/CoreUObject/Public/Misc/UObjectTestUtils.h, строка 45 · function

```
bool UE::CoreUObject::TestNotEqual(const FString & What,const UEnumType Actual,const UEnumType Expected,FAutomationTestBase & InTestInstance)
```

AST с фрагментами · строки 45–70

```
48 Если (Actual == Expected)
50   Объявляет — const UEnum* EnumType = StaticEnum<UEnumType>();
51   Фрагмент с неоднозначным синтаксисом — const FString EnumNameStr =
52   Ветка препроцессора — #if WITH_EDITORONLY_DATA
53     Вызывает EnumType->GetDisplayNameText().ToString()
54     Ветка препроцессора — #else
55       Вызывает EnumType->GetName()
57   Объявляет — const FText ActualName = EnumType->GetDisplayNameTextByIndex(static_cast<int32>(Actual));
58   Объявляет — const FText ExpectedName = EnumType->GetDisplayNameTextByIndex(static_cast<int32>(Expected));
60   Вызывает InTestInstance.AddError(FString::Printf(TEXT("Expected '%s' to differ from %s::%s, but it was %s::%s."), *What, *EnumNameStr, *ExpectedName.ToString(), *EnumNameStr, *ActualName.ToString()), 1)
66   Возвращает false
69 Возвращает true
```

<a id="sym-1251836"></a>

## FAutomationTestUObjectClassBase::FAutomationTestUObjectClassBase

Source/Runtime/CoreUObject/Public/Misc/UObjectTestUtils.h, строка 76 · function

```
FAutomationTestUObjectClassBase::FAutomationTestUObjectClassBase(const FString & InName,const bool bInComplexTask)
```

AST · строки 76–78

```
77 Инициализирует — : FAutomationTestBase(InName, bInComplexTask)
78 Пустое тело функции.
```

<a id="sym-1251837"></a>

## FAutomationTestUObjectClassBase::SuppressLogErrors

Source/Runtime/CoreUObject/Public/Misc/UObjectTestUtils.h, строка 80 · function

```
bool FAutomationTestUObjectClassBase::SuppressLogErrors()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–80

```
80 Возвращает false
```

<a id="sym-1251838"></a>

## FAutomationTestUObjectClassBase::SuppressLogWarnings

Source/Runtime/CoreUObject/Public/Misc/UObjectTestUtils.h, строка 81 · function

```
bool FAutomationTestUObjectClassBase::SuppressLogWarnings()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–81

```
81 Возвращает true
```

<a id="sym-1251839"></a>

## FAutomationTestUObjectClassBase::ElevateLogWarningsToErrors

Source/Runtime/CoreUObject/Public/Misc/UObjectTestUtils.h, строка 82 · function

```
bool FAutomationTestUObjectClassBase::ElevateLogWarningsToErrors()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–82

```
82 Возвращает false
```

<a id="sym-1251840"></a>

## FAutomationTestUObjectClassBase::TestEqual

Source/Runtime/CoreUObject/Public/Misc/UObjectTestUtils.h, строка 86 · function

```
bool FAutomationTestUObjectClassBase::TestEqual(const TCHAR * What,const UEnumType Actual,const UEnumType Expected,const FAutomationTestBase & InTestInstance)
```

Возвращает результат UE::CoreUObject::TestEqual с аргументами What, Actual, Expected, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает UE::CoreUObject::TestEqual(What, Actual, Expected, *this)
```

<a id="sym-1251841"></a>

## FAutomationTestUObjectClassBase::TestNotEqual

Source/Runtime/CoreUObject/Public/Misc/UObjectTestUtils.h, строка 93 · function

```
bool FAutomationTestUObjectClassBase::TestNotEqual(const TCHAR * What,const UEnumType Actual,const UEnumType Expected,const FAutomationTestBase & InTestInstance)
```

Возвращает результат UE::CoreUObject::TestNotEqual с аргументами What, Actual, Expected, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает UE::CoreUObject::TestNotEqual(What, Actual, Expected, *this)
```

<a id="sym-1251842"></a>

## FUObjectToken::Create

Source/Runtime/CoreUObject/Public/Misc/UObjectToken.h, строка 23 · prototype

```
TSharedRef<FUObjectToken> FUObjectToken::Create(const UObject * InObject,const FText & InLabelOverride=FText ())
```

[Разбор связанной реализации](symbols-1240.md#sym-1239737)

Комментарий исходника

```
Factory method, tokens can only be constructed as shared refs
```

<a id="sym-1251843"></a>

## FUObjectToken::GetType

Source/Runtime/CoreUObject/Public/Misc/UObjectToken.h, строка 26 · function

```
EMessageToken::Type FUObjectToken::GetType() const
```

AST · строки 26–29

```
28 Возвращает EMessageToken::Object
```

<a id="sym-1251844"></a>

## FUObjectToken::GetOnMessageTokenActivated

Source/Runtime/CoreUObject/Public/Misc/UObjectToken.h, строка 31 · prototype

```
const FOnMessageTokenActivated & FUObjectToken::GetOnMessageTokenActivated() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239738)

<a id="sym-1251845"></a>

## FUObjectToken::GetObject

Source/Runtime/CoreUObject/Public/Misc/UObjectToken.h, строка 35 · function

```
const FWeakObjectPtr & FUObjectToken::GetObject() const
```

Границы Ctags · строки 35–38

```
37 Возвращает ObjectBeingReferenced
```

<a id="sym-1251846"></a>

## FUObjectToken::GetOriginalObjectPathName

Source/Runtime/CoreUObject/Public/Misc/UObjectToken.h, строка 41 · function

```
const FString & FUObjectToken::GetOriginalObjectPathName() const
```

Границы Ctags · строки 41–44

```
43 Возвращает OriginalObjectPathName
```

<a id="sym-1251847"></a>

## FUObjectToken::DefaultOnMessageTokenActivated

Source/Runtime/CoreUObject/Public/Misc/UObjectToken.h, строка 47 · function

```
FOnMessageTokenActivated & FUObjectToken::DefaultOnMessageTokenActivated()
```

Границы Ctags · строки 47–50

```
49 Возвращает DefaultMessageTokenActivated
```

<a id="sym-1251848"></a>

## FUObjectToken::DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/CoreUObject/Public/Misc/UObjectToken.h, строка 53 · prototype

```
FUObjectToken::DECLARE_DELEGATE_RetVal_TwoParams(FText,FOnGetDisplayName,const UObject *,bool)
```

Явное объявление · строки 53–53

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FOnGetDisplayName,const UObject *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1251849"></a>

## FUObjectToken::DefaultOnGetObjectDisplayName

Source/Runtime/CoreUObject/Public/Misc/UObjectToken.h, строка 54 · function

```
FOnGetDisplayName & FUObjectToken::DefaultOnGetObjectDisplayName()
```

Границы Ctags · строки 54–57

```
56 Возвращает DefaultGetObjectDisplayName
```

<a id="sym-1251850"></a>

## FUObjectToken::FUObjectToken

Source/Runtime/CoreUObject/Public/Misc/UObjectToken.h, строка 61 · prototype

```
FUObjectToken::FUObjectToken(const UObject * InObject,const FText & InLabelOverride)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239736)

Комментарий исходника

```
Private constructor
```

<a id="sym-1251851"></a>

## FWarnIfAssetsLoadedInScope::FWarnIfAssetsLoadedInScope

Source/Runtime/CoreUObject/Public/Misc/WarnIfAssetsLoadedInScope.h, строка 17 · prototype

```
FWarnIfAssetsLoadedInScope::FWarnIfAssetsLoadedInScope()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239739)

<a id="sym-1251852"></a>

## FWarnIfAssetsLoadedInScope::FWarnIfAssetsLoadedInScope

Source/Runtime/CoreUObject/Public/Misc/WarnIfAssetsLoadedInScope.h, строка 18 · prototype

```
FWarnIfAssetsLoadedInScope::FWarnIfAssetsLoadedInScope(TConstArrayView<FAssetData> InSpecificAssets)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239740)

<a id="sym-1251853"></a>

## FWarnIfAssetsLoadedInScope::~FWarnIfAssetsLoadedInScope

Source/Runtime/CoreUObject/Public/Misc/WarnIfAssetsLoadedInScope.h, строка 20 · prototype

```
FWarnIfAssetsLoadedInScope::~FWarnIfAssetsLoadedInScope()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239741)

<a id="sym-1251854"></a>

## FWarnIfAssetsLoadedInScope::IsEnabled

Source/Runtime/CoreUObject/Public/Misc/WarnIfAssetsLoadedInScope.h, строка 23 · prototype

```
bool FWarnIfAssetsLoadedInScope::IsEnabled() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239744)

<a id="sym-1251855"></a>

## FWarnIfAssetsLoadedInScope::OnAssetLoaded

Source/Runtime/CoreUObject/Public/Misc/WarnIfAssetsLoadedInScope.h, строка 24 · prototype

```
void FWarnIfAssetsLoadedInScope::OnAssetLoaded(UObject * InObject)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239742)

<a id="sym-1251856"></a>

## FWorldTileLayer::FWorldTileLayer

Source/Runtime/CoreUObject/Public/Misc/WorldCompositionUtility.h, строка 29 · function

```
FWorldTileLayer::FWorldTileLayer()
```

AST · строки 29–36

```
30 Инициализирует — : Name(TEXT("Uncategorized")) , Reserved0(0) , Reserved1(ForceInit) , StreamingDistance(50000) , DistanceStreamingEnabled(true)
35 Пустое тело функции.
```

<a id="sym-1251857"></a>

## FWorldTileLayer::operator ==

Source/Runtime/CoreUObject/Public/Misc/WorldCompositionUtility.h, строка 38 · function

```
bool FWorldTileLayer::operator ==(const FWorldTileLayer & OtherLayer) const
```

AST · строки 38–44

```
40 Возвращает (Name == OtherLayer.Name) && (StreamingDistance == OtherLayer.StreamingDistance) && (DistanceStreamingEnabled == OtherLayer.DistanceStreamingEnabled)
```

<a id="sym-1251858"></a>

## FWorldTileLODInfo::FWorldTileLODInfo

Source/Runtime/CoreUObject/Public/Misc/WorldCompositionUtility.h, строка 65 · function

```
FWorldTileLODInfo::FWorldTileLODInfo()
```

AST · строки 65–72

```
66 Инициализирует — : RelativeStreamingDistance(10000) , Reserved0(0) , Reserved1(0) , Reserved2(0) , Reserved3(0)
71 Пустое тело функции.
```

<a id="sym-1251859"></a>

## FWorldTileLODInfo::operator ==

Source/Runtime/CoreUObject/Public/Misc/WorldCompositionUtility.h, строка 77 · function

```
bool FWorldTileLODInfo::operator ==(const FWorldTileLODInfo & OtherInfo) const
```

Результат определяет оператор == для левого операнда RelativeStreamingDistance и правого операнда OtherInfo.RelativeStreamingDistance.

AST · строки 77–80

```
79 Возвращает RelativeStreamingDistance == OtherInfo.RelativeStreamingDistance
```

<a id="sym-1251860"></a>

## FWorldTileInfo::FWorldTileInfo

Source/Runtime/CoreUObject/Public/Misc/WorldCompositionUtility.h, строка 100 · function

```
FWorldTileInfo::FWorldTileInfo()
```

AST · строки 100–107

```
101 Инициализирует — : Position(0,0,0) , AbsolutePosition(0,0,0) , Bounds(ForceInit) , bHideInTileView(false) , ZOrder(0)
106 Пустое тело функции.
```

<a id="sym-1251861"></a>

## operator <<

Source/Runtime/CoreUObject/Public/Misc/WorldCompositionUtility.h, строка 109 · function

```
FArchive & operator <<(FArchive & Ar,FWorldTileInfo & D)
```

Границы Ctags · строки 109–109

```
109 Вызывает D.StreamArchive(Ar)
109 Возвращает Ar
```

<a id="sym-1251862"></a>

## operator <<

Source/Runtime/CoreUObject/Public/Misc/WorldCompositionUtility.h, строка 110 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FWorldTileInfo & D)
```

Передаёт управление D.StreamStructuredArchive с аргументами Slot. Сам вызов записан как отдельная инструкция.

AST · строки 110–110

```
110 Вызывает D.StreamStructuredArchive(Slot)
```

<a id="sym-1251863"></a>

## FWorldTileInfo::operator ==

Source/Runtime/CoreUObject/Public/Misc/WorldCompositionUtility.h, строка 112 · function

```
bool FWorldTileInfo::operator ==(const FWorldTileInfo & OtherInfo) const
```

AST · строки 112–122

```
114 Возвращает (Position == OtherInfo.Position) && (Bounds.Min.Equals(OtherInfo.Bounds.Min, 0.5f)) && (Bounds.Max.Equals(OtherInfo.Bounds.Max, 0.5f)) && (ParentTilePackageName == OtherInfo.ParentTilePackageName) && (Layer == OtherInfo.Layer) && (bHideInTileView == OtherInfo.bHideInTileView) && (ZOrder == OtherInfo.ZOrder) && (LODList == OtherInfo.LODList)
```

<a id="sym-1251864"></a>

## FWorldTileInfo::GetStreamingDistance

Source/Runtime/CoreUObject/Public/Misc/WorldCompositionUtility.h, строка 125 · function

```
int32 FWorldTileInfo::GetStreamingDistance(int32 LODIndex) const
```

AST · строки 125–133

```
127 Объявляет — int32 Distance = Layer.StreamingDistance;
128 Если (LODList.IsValidIndex(LODIndex))
130   Обновляет Distance операцией += с LODList[LODIndex].RelativeStreamingDistance
132 Возвращает Distance
```

<a id="sym-1251865"></a>

## FWorldTileInfo::Read

Source/Runtime/CoreUObject/Public/Misc/WorldCompositionUtility.h, строка 136 · prototype

```
bool FWorldTileInfo::Read(const FString & InPackageFileName,FWorldTileInfo & OutInfo)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239752)

Комментарий исходника

```
Reads FWorldTileInfo from a specified package
```

<a id="sym-1251866"></a>

## FWorldTileInfo::StreamArchive

Source/Runtime/CoreUObject/Public/Misc/WorldCompositionUtility.h, строка 157 · prototype

```
void FWorldTileInfo::StreamArchive(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239750)

<a id="sym-1251867"></a>

## FWorldTileInfo::StreamStructuredArchive

Source/Runtime/CoreUObject/Public/Misc/WorldCompositionUtility.h, строка 158 · prototype

```
void FWorldTileInfo::StreamStructuredArchive(FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239751)

<a id="sym-1251868"></a>

## FArchiveCountMem::FArchiveCountMem

Source/Runtime/CoreUObject/Public/Serialization/ArchiveCountMem.h, строка 15 · function

```
FArchiveCountMem::FArchiveCountMem(UObject * Src,bool bFilterEditorOnly=false)
```

AST · строки 15–25

```
16 Инициализирует — : Num(0) , Max(0)
19 Записывает в ArIsCountingMemory значение true
20 Записывает в ArIsFilterEditorOnly значение bFilterEditorOnly
21 Если ( Src )
23   Вызывает Src->Serialize( *this )
```

<a id="sym-1251869"></a>

## FArchiveCountMem::GetNum

Source/Runtime/CoreUObject/Public/Serialization/ArchiveCountMem.h, строка 26 · function

```
SIZE_T FArchiveCountMem::GetNum() const
```

AST · строки 26–29

```
28 Возвращает Num
```

<a id="sym-1251870"></a>

## FArchiveCountMem::GetMax

Source/Runtime/CoreUObject/Public/Serialization/ArchiveCountMem.h, строка 30 · function

```
SIZE_T FArchiveCountMem::GetMax() const
```

AST · строки 30–33

```
32 Возвращает Max
```

<a id="sym-1251871"></a>

## FArchiveCountMem::CountBytes

Source/Runtime/CoreUObject/Public/Serialization/ArchiveCountMem.h, строка 35 · function

```
void FArchiveCountMem::CountBytes(SIZE_T InNum,SIZE_T InMax)
```

AST · строки 35–39

```
37 Обновляет Num операцией += с InNum
38 Обновляет Max операцией += с InMax
```

<a id="sym-1251872"></a>

## FArchiveCountMem::GetArchiveName

Source/Runtime/CoreUObject/Public/Serialization/ArchiveCountMem.h, строка 46 · function

```
FString FArchiveCountMem::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FArchiveCountMem". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает TEXT("FArchiveCountMem")
```

<a id="sym-1251873"></a>

## FArchiveCrc32::FArchiveCrc32

Source/Runtime/CoreUObject/Public/Serialization/ArchiveCrc32.h, строка 26 · prototype

```
FArchiveCrc32::FArchiveCrc32(uint32 InCRC=0,UObject * InRootObject=nullptr)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239753)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1251874"></a>

## FArchiveCrc32::GetCrc

Source/Runtime/CoreUObject/Public/Serialization/ArchiveCrc32.h, строка 31 · function

```
uint32 FArchiveCrc32::GetCrc() const
```

AST · строки 31–31

```
31 Возвращает CRC
```

<a id="sym-1251875"></a>

## FArchiveCrc32::Serialize

Source/Runtime/CoreUObject/Public/Serialization/ArchiveCrc32.h, строка 34 · prototype

```
void FArchiveCrc32::Serialize(void * Data,int64 Num)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239754)

Комментарий исходника

```
~ Begin FArchive Interface
```

<a id="sym-1251876"></a>

## FArchiveCrc32::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveCrc32.h, строка 35 · prototype

```
FArchive & FArchiveCrc32::operator <<(class FName & Name)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239755)

<a id="sym-1251877"></a>

## FArchiveCrc32::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveCrc32.h, строка 36 · prototype

```
FArchive & FArchiveCrc32::operator <<(class UObject * & Object)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239756)

<a id="sym-1251878"></a>

## FArchiveCrc32::Reset

Source/Runtime/CoreUObject/Public/Serialization/ArchiveCrc32.h, строка 37 · prototype

```
void FArchiveCrc32::Reset()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239757)

<a id="sym-1251879"></a>

## FArchiveCrc32::GetArchiveName

Source/Runtime/CoreUObject/Public/Serialization/ArchiveCrc32.h, строка 38 · function

```
FString FArchiveCrc32::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FArchiveCrc32". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает TEXT("FArchiveCrc32")
```

<a id="sym-1251880"></a>

## operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveCrc32.h, строка 49 · function

```
FArchiveCrc32 & operator <<(FArchiveCrc32 & Ar,const StructType & Value)
```

Границы Ctags · строки 49–54

```
51 Объявляет — StructType* MutableValue = const_cast<StructType*>(&Value);
52 Вызывает StructType::StaticStruct()->SerializeItem(Ar, MutableValue, nullptr)
53 Возвращает Ar
```

<a id="sym-1251881"></a>

## FArchiveFindCulprit::FArchiveFindCulprit

Source/Runtime/CoreUObject/Public/Serialization/ArchiveFindCulprit.h, строка 31 · prototype

```
FArchiveFindCulprit::FArchiveFindCulprit(UObject * InFind,UObject * Src,bool InPretendSaving)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239768)

Комментарий исходника

```
Constructor

@param	InFind	the object that we'll be searching for references to
@param	Src		the object to serialize which may contain a reference to InFind
@param	InPretendSaving		if true, marks the archive as saving and persistent, so that a different serialization codepath is followed
```

<a id="sym-1251882"></a>

## FArchiveFindCulprit::GetCount

Source/Runtime/CoreUObject/Public/Serialization/ArchiveFindCulprit.h, строка 33 · function

```
int32 FArchiveFindCulprit::GetCount() const
```

AST · строки 33–36

```
35 Возвращает Count
```

<a id="sym-1251883"></a>

## FArchiveFindCulprit::GetCount

Source/Runtime/CoreUObject/Public/Serialization/ArchiveFindCulprit.h, строка 37 · function

```
int32 FArchiveFindCulprit::GetCount(TArray<const FProperty * > & Properties)
```

AST · строки 37–41

```
39 Записывает в Properties значение Referencers
40 Возвращает Count
```

<a id="sym-1251884"></a>

## FArchiveFindCulprit::GetArchiveName

Source/Runtime/CoreUObject/Public/Serialization/ArchiveFindCulprit.h, строка 49 · function

```
FString FArchiveFindCulprit::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FArchiveFindCulprit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает TEXT("FArchiveFindCulprit")
```

<a id="sym-1251885"></a>

## FArchiveFindCulprit::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveFindCulprit.h, строка 58 · prototype

```
FArchive & FArchiveFindCulprit::operator <<(class UObject * & Obj)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239769)

<a id="sym-1251886"></a>

## FArchiveHasReferences::FArchiveHasReferences

Source/Runtime/CoreUObject/Public/Serialization/ArchiveHasReferences.h, строка 16 · prototype

```
FArchiveHasReferences::FArchiveHasReferences(UObject * InTarget,const TSet<UObject * > & InPotentiallyReferencedObjects)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239770)

<a id="sym-1251887"></a>

## FArchiveHasReferences::HasReferences

Source/Runtime/CoreUObject/Public/Serialization/ArchiveHasReferences.h, строка 18 · function

```
bool FArchiveHasReferences::HasReferences() const
```

AST · строки 18–18

```
18 Возвращает Result
```

<a id="sym-1251888"></a>

## FArchiveHasReferences::GetAllReferencers

Source/Runtime/CoreUObject/Public/Serialization/ArchiveHasReferences.h, строка 20 · prototype

```
TArray<UObject * > FArchiveHasReferences::GetAllReferencers(const TArray<UObject * > & Referencees,const TSet<UObject * > * ObjectsToIgnore)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239777)

<a id="sym-1251889"></a>

## FArchiveHasReferences::GetAllReferencers

Source/Runtime/CoreUObject/Public/Serialization/ArchiveHasReferences.h, строка 21 · prototype

```
TArray<UObject * > FArchiveHasReferences::GetAllReferencers(const TSet<UObject * > & Referencees,const TSet<UObject * > * ObjectsToIgnore)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239778)

<a id="sym-1251890"></a>

## FArchiveHasReferences::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveHasReferences.h, строка 24 · prototype

```
FArchive & FArchiveHasReferences::operator <<(UObject * & Obj)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239776)

<a id="sym-1251891"></a>

## FArchiveObjectCrc32::FArchiveObjectCrc32

Source/Runtime/CoreUObject/Public/Serialization/ArchiveObjectCrc32.h, строка 29 · prototype

```
FArchiveObjectCrc32::FArchiveObjectCrc32()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239780)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1251892"></a>

## FArchiveObjectCrc32::~FArchiveObjectCrc32

Source/Runtime/CoreUObject/Public/Serialization/ArchiveObjectCrc32.h, строка 30 · prototype

```
FArchiveObjectCrc32::~FArchiveObjectCrc32()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239781)

<a id="sym-1251893"></a>

## FArchiveObjectCrc32::Serialize

Source/Runtime/CoreUObject/Public/Serialization/ArchiveObjectCrc32.h, строка 33 · prototype

```
void FArchiveObjectCrc32::Serialize(void * Data,int64 Length)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239782)

Комментарий исходника

```
~ Begin FArchive Interface
```

<a id="sym-1251894"></a>

## FArchiveObjectCrc32::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveObjectCrc32.h, строка 34 · prototype

```
FArchive & FArchiveObjectCrc32::operator <<(class FName & Name)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239783)

<a id="sym-1251895"></a>

## FArchiveObjectCrc32::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveObjectCrc32.h, строка 35 · prototype

```
FArchive & FArchiveObjectCrc32::operator <<(class UObject * & Object)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239784)

<a id="sym-1251896"></a>

## FArchiveObjectCrc32::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveObjectCrc32.h, строка 36 · prototype

```
FArchive & FArchiveObjectCrc32::operator <<(FObjectPtr & ObjectPtr)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239785)

<a id="sym-1251897"></a>

## FArchiveObjectCrc32::GetArchiveName

Source/Runtime/CoreUObject/Public/Serialization/ArchiveObjectCrc32.h, строка 37 · function

```
FString FArchiveObjectCrc32::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FArchiveObjectCrc32". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает TEXT("FArchiveObjectCrc32")
```

<a id="sym-1251898"></a>

## FArchiveObjectCrc32::Crc32

Source/Runtime/CoreUObject/Public/Serialization/ArchiveObjectCrc32.h, строка 43 · prototype

```
uint32 FArchiveObjectCrc32::Crc32(UObject * Object,uint32 CRC=0)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239787)

Комментарий исходника

```
Serialize the given object, calculate and return its checksum.
```

<a id="sym-1251899"></a>

## FArchiveObjectCrc32::Crc32

Source/Runtime/CoreUObject/Public/Serialization/ArchiveObjectCrc32.h, строка 44 · prototype

```
uint32 FArchiveObjectCrc32::Crc32(UObject * Object,UObject * Root,uint32 CRC)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239786)

<a id="sym-1251900"></a>

## FArchiveObjectCrc32::CustomSerialize

Source/Runtime/CoreUObject/Public/Serialization/ArchiveObjectCrc32.h, строка 48 · function

```
bool FArchiveObjectCrc32::CustomSerialize(class UObject * Object)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-1251901"></a>

## FArchiveObjectPropertyMapper::FArchiveObjectPropertyMapper

Source/Runtime/CoreUObject/Public/Serialization/ArchiveObjectPropertyMapper.h, строка 33 · function

```
FArchiveObjectPropertyMapper::FArchiveObjectPropertyMapper(TMap<FProperty *,UObject * > * InObjectGraph,UObject * InOuter=NULL,UClass * InLimitClass=NULL,bool bInRequireDirectOuter=true,bool bInSerializeRecursively=true)
```

AST · строки 33–38

```
34 Инициализирует — : ObjectGraph( InObjectGraph ), LimitOuter(InOuter), LimitClass(InLimitClass), bRequireDirectOuter(bInRequireDirectOuter), bSerializeRecursively(bInSerializeRecursively)
36 Записывает в ArIsObjectReferenceCollector значение true
37 Записывает в bSerializeRecursively значение bInSerializeRecursively && LimitOuter != NULL
```

<a id="sym-1251902"></a>

## FArchiveObjectPropertyMapper::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveObjectPropertyMapper.h, строка 46 · function

```
FArchive & FArchiveObjectPropertyMapper::operator <<(UObject * & Object)
```

Границы Ctags · строки 46–66

```
49 Если ( Object != NULL )
51   Если ((LimitClass == NULL || Object->IsA(LimitClass)) && (LimitOuter == NULL || (Object->GetOuter() == LimitOuter || (!bRequireDirectOuter && Object->IsIn(LimitOuter)))) )
54     Вызывает ObjectGraph->Add(GetSerializedProperty(), Object)
55     Если ( bSerializeRecursively && !ObjectArray.Contains(Object) )
57       Вызывает ObjectArray.Add( Object )
60       Вызывает Object->Serialize(*this)
65 Возвращает *this
```

<a id="sym-1251903"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/Serialization/ArchiveReferenceMarker.h, строка 15 · prototype

```
ENUM_CLASS_FLAGS(EArchiveReferenceMarkerFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1251904"></a>

## FArchiveReferenceMarker::FArchiveReferenceMarker

Source/Runtime/CoreUObject/Public/Serialization/ArchiveReferenceMarker.h, строка 23 · function

```
FArchiveReferenceMarker::FArchiveReferenceMarker(TArray<UObject * > & SourceObjects,EArchiveReferenceMarkerFlags InFlags=EArchiveReferenceMarkerFlags::None)
```

AST · строки 23–43

```
25 Записывает в ArIsObjectReferenceCollector значение true
26 Записывает в ArIgnoreOuterRef значение true
27 Вызывает SetShouldSkipCompilingAssets((InFlags & EArchiveReferenceMarkerFlags::SkipCompilingAssets) != EArchiveReferenceMarkerFlags::None)
29 Цикл — for ( int32 ObjectIndex = 0; ObjectIndex < SourceObjects.Num(); ObjectIndex++ )
31   Объявляет — UObject* Object = SourceObjects[ObjectIndex];
32   Вызывает Object->Mark(OBJECTMARK_TagImp)
35   Вызывает Object->Serialize(*this)
38 Цикл — for ( int32 ObjectIndex = 0; ObjectIndex < SourceObjects.Num(); ObjectIndex++ )
40   Объявляет — UObject* Object = SourceObjects[ObjectIndex];
41   Вызывает Object->UnMark(OBJECTMARK_TagImp)
```

<a id="sym-1251905"></a>

## FArchiveReferenceMarker::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveReferenceMarker.h, строка 51 · function

```
FArchive & FArchiveReferenceMarker::operator <<(UObject * & Object)
```

Границы Ctags · строки 51–71

```
53 Если (Object != NULL && !(Object->HasAnyMarks(OBJECTMARK_TagExp) || !IsValidChecked(Object) || Object->IsUnreachable()) )
55   Вызывает Object->Mark(OBJECTMARK_TagExp)
57   Объявляет — const bool bIgnoreObject = // No need to call Serialize from here for any objects that were part of our root set. // By preventing re-entrant serialization using the OBJECTMARK_TagImp flag (instead of just marking each object in the root set with // OBJECTMARK_TagExp prior to calling Serialize) we can determine which objects from our root set are being referenced // by other objects in our root set. Object->HasAnyMarks(OBJECTMARK_TagImp);
64   Если ( bIgnoreObject == false )
66     Вызывает Object->Serialize( *this )
70 Возвращает *this
```

<a id="sym-1251906"></a>

## FArchiveReplaceObjectAndStructPropertyRef::FArchiveReplaceObjectAndStructPropertyRef

Source/Runtime/CoreUObject/Public/Serialization/ArchiveReplaceObjectAndStructPropertyRef.h, строка 29 · function

```
FArchiveReplaceObjectAndStructPropertyRef::FArchiveReplaceObjectAndStructPropertyRef(UObject * InSearchObject,const TMap<T *,T * > & InReplacementMap,EArchiveReplaceObjectFlags Flags=EArchiveReplaceObjectFlags::None)
```

AST · строки 29–38

```
30 Инициализирует — : FArchiveReplaceObjectRef<T>(InSearchObject, InReplacementMap, Flags | EArchiveReplaceObjectFlags::DelayStart)
34 Если (!(Flags & EArchiveReplaceObjectFlags::DelayStart))
36   Вызывает FArchiveReplaceObjectRef<T>::SerializeSearchObject()
```

<a id="sym-1251907"></a>

## FArchiveReplaceObjectAndStructPropertyRef::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveReplaceObjectAndStructPropertyRef.h, строка 43 · function

```
FArchive & FArchiveReplaceObjectAndStructPropertyRef::operator <<(FField * & InField)
```

Границы Ctags · строки 43–93

```
45 Если (InField)
50   Объявляет — UStruct* OldOwnerStruct = InField->GetOwner<UStruct>();
51   Если (OldOwnerStruct)
53     Объявляет — T* const* ReplaceWith = (T* const*)((const TMap<UObject*, UObject*>*)&this->ReplacementMap)->Find(OldOwnerStruct);
54     Если (ReplaceWith)
58       Объявляет — UStruct* NewOwnerStruct = *ReplaceWith ? CastChecked<UStruct>(*ReplaceWith) : nullptr;
59       Объявляет — FField* ReplaceWithField = NewOwnerStruct ? NewOwnerStruct->FindPropertyByName(InField->GetFName()) : nullptr;
62       Записывает в InField значение ReplaceWithField
63       Если (this->bTrackReplacedReferences)
65         Вызывает this->ReplacedReferences.FindOrAdd(OldOwnerStruct).AddUnique(this->GetSerializedProperty())
67       Операция — this->Count++
70     Иначе
70       Если (OldOwnerStruct == this->SearchObject || OldOwnerStruct->IsIn(this->SearchObject))
72         Объявляет — bool bAlreadyAdded = false;
73         Вызывает this->SerializedObjects.Add(OldOwnerStruct, &bAlreadyAdded)
74         Если (!bAlreadyAdded)
77           Вызывает this->PendingSerializationObjects.Add(OldOwnerStruct)
80       Иначе
80         Если (this->bNullPrivateReferences && !OldOwnerStruct->HasAnyFlags(RF_Public))
82           Вызывает checkf(false, TEXT("Can't null a reference to %s on property %s as it would be equivalent to nulling UObject's Outer."), *OldOwnerStruct->GetPathName(), *InField->GetName())
86   Иначе
89     Вызывает InField->Serialize(*this)
92 Возвращает *this
```

<a id="sym-1251908"></a>

## FArchiveReplaceObjectRefBase::GetCount

Source/Runtime/CoreUObject/Public/Serialization/ArchiveReplaceObjectRef.h, строка 19 · function

```
int64 FArchiveReplaceObjectRefBase::GetCount() const
```

AST · строки 19–19

```
19 Возвращает Count
```

<a id="sym-1251909"></a>

## FArchiveReplaceObjectRefBase::GetSearchObject

Source/Runtime/CoreUObject/Public/Serialization/ArchiveReplaceObjectRef.h, строка 24 · function

```
const UObject * FArchiveReplaceObjectRefBase::GetSearchObject() const
```

AST · строки 24–24

```
24 Возвращает SearchObject
```

<a id="sym-1251910"></a>

## FArchiveReplaceObjectRefBase::GetReplacedReferences

Source/Runtime/CoreUObject/Public/Serialization/ArchiveReplaceObjectRef.h, строка 29 · prototype

```
const TMap<UObject *,TArray<FProperty * >> & FArchiveReplaceObjectRefBase::GetReplacedReferences() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239827)

Комментарий исходника

```
Returns a reference to the replaced references map
```

<a id="sym-1251911"></a>

## FArchiveReplaceObjectRefBase::GetArchiveName

Source/Runtime/CoreUObject/Public/Serialization/ArchiveReplaceObjectRef.h, строка 34 · function

```
FString FArchiveReplaceObjectRefBase::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "ReplaceObjectRef". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает TEXT("ReplaceObjectRef")
```

<a id="sym-1251912"></a>

## FArchiveReplaceObjectRefBase::ShouldSkipReplacementCheckForObjectPtr

Source/Runtime/CoreUObject/Public/Serialization/ArchiveReplaceObjectRef.h, строка 39 · function

```
bool FArchiveReplaceObjectRefBase::ShouldSkipReplacementCheckForObjectPtr(FObjectPtr & Obj,const ContainerType & ReplacementContainer,const ElementToObjectType & ElementToObject)
```

AST · строки 39–93

```
41 Если (Obj.IsResolved())
43   Возвращает false
46 Если (!CanIgnoreUnresolvedImports.IsSet())
48   Объявляет — bool bCanIgnoreUnresolvedImportsLocal = ReplacementContainer.Num() == 0;
49   Если (!bCanIgnoreUnresolvedImportsLocal)
51     Записывает в bCanIgnoreUnresolvedImportsLocal значение true
52     Перебор — for (const auto& ReplacementElem : ReplacementContainer)
54       Если (const UObject* ReplacementObject = ElementToObject(ReplacementElem))
56         Если (ReplacementObject->GetOutermost() != GetTransientPackage())
58           Записывает в bCanIgnoreUnresolvedImportsLocal значение false
59           Выходит из ближайшего цикла или switch — break;
64   Записывает в CanIgnoreUnresolvedImports значение bCanIgnoreUnresolvedImportsLocal
67 Если (CanIgnoreUnresolvedImports.GetValue())
69   Возвращает true
72 Если (UClass* ReferenceClass = Obj.GetClass())
74   Объявляет — bool bReferenceTypeIsRelatedToReplacementType = false;
75   Перебор — for (const auto& ReplacementElem : ReplacementContainer)
77     Если (const UObject* ReplacementObject = ElementToObject(ReplacementElem))
79       Если (ReplacementObject->IsA(ReferenceClass) || Obj.IsA(ReplacementObject->GetClass()))
81         Записывает в bReferenceTypeIsRelatedToReplacementType значение true
82         Выходит из ближайшего цикла или switch — break;
86   Если (!bReferenceTypeIsRelatedToReplacementType)
88     Возвращает true
92 Возвращает false
```

<a id="sym-1251913"></a>

## FArchiveReplaceObjectRefBase::SerializeObject

Source/Runtime/CoreUObject/Public/Serialization/ArchiveReplaceObjectRef.h, строка 98 · prototype

```
void FArchiveReplaceObjectRefBase::SerializeObject(UObject * ObjectToSerialize)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239828)

Комментарий исходника

```
Serializes a single object
```

<a id="sym-1251914"></a>

## FArchiveReplaceObjectRef::FArchiveReplaceObjectRef

Source/Runtime/CoreUObject/Public/Serialization/ArchiveReplaceObjectRef.h, строка 187 · function

```
FArchiveReplaceObjectRef::FArchiveReplaceObjectRef(UObject * InSearchObject,const TMap<T *,T * > & InReplacementMap,EArchiveReplaceObjectFlags Flags=EArchiveReplaceObjectFlags::None)
```

AST · строки 187–206

```
188 Инициализирует — : ReplacementMap(InReplacementMap)
190 Записывает в bTrackReplacedReferences значение !!(Flags & EArchiveReplaceObjectFlags::TrackReplacedReferences)
192 Записывает в SearchObject значение InSearchObject
193 Записывает в Count значение 0
194 Записывает в bNullPrivateReferences значение !!(Flags & EArchiveReplaceObjectFlags::NullPrivateRefs)
196 Записывает в ArIsObjectReferenceCollector значение true
197 Записывает в ArIsModifyingWeakAndStrongReferences значение true
198 Записывает в ArIgnoreArchetypeRef значение !!(Flags & EArchiveReplaceObjectFlags::IgnoreArchetypeRef)
199 Записывает в ArIgnoreOuterRef значение !!(Flags & EArchiveReplaceObjectFlags::IgnoreOuterRef)
200 Записывает в ArIgnoreClassGeneratedByRef значение !(Flags & EArchiveReplaceObjectFlags::IncludeClassGeneratedByRef)
202 Если (!(Flags & EArchiveReplaceObjectFlags::DelayStart))
204   Вызывает SerializeSearchObject()
```

<a id="sym-1251915"></a>

## FArchiveReplaceObjectRef::SerializeSearchObject

Source/Runtime/CoreUObject/Public/Serialization/ArchiveReplaceObjectRef.h, строка 211 · function

```
void FArchiveReplaceObjectRef::SerializeSearchObject()
```

AST · строки 211–229

```
213 Вызывает ReplacedReferences.Reset()
215 Если (SearchObject != NULL && !SerializedObjects.Find(SearchObject) && (ReplacementMap.Num() > 0 || bNullPrivateReferences))
219   Вызывает SerializedObjects.Add(SearchObject)
220   Записывает в SerializingObject значение SearchObject
221   Вызывает SerializeObject(SearchObject)
222   Цикл — for (int32 Iter = 0; Iter < PendingSerializationObjects.Num(); Iter++)
224     Записывает в SerializingObject значение PendingSerializationObjects[Iter]
225     Вызывает SerializeObject(SerializingObject)
227   Вызывает PendingSerializationObjects.Reset()
```

<a id="sym-1251916"></a>

## FArchiveReplaceObjectRef::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveReplaceObjectRef.h, строка 234 · function

```
FArchive & FArchiveReplaceObjectRef::operator <<(UObject * & Obj)
```

Границы Ctags · строки 234–273

```
236 Если (Obj != NULL)
239   Если (T* const* ReplaceWith = (T* const*)((const TMap<UObject*, UObject*>*)&ReplacementMap)->Find(Obj))
241     Записывает в Obj значение *ReplaceWith
242     Если (bTrackReplacedReferences)
244       Вызывает ReplacedReferences.FindOrAdd(SerializingObject).AddUnique(GetSerializedProperty())
246     Операция — Count++
249   Иначе
249     Если ( Obj == SearchObject || Obj->IsIn(SearchObject) )
251       Ветка препроцессора — #if 0
253         Если (Obj == SearchObject)
255           Объявляет — FString ObjName = Obj->GetPathName();
256           Вызывает UE_LOGF(LogSerialization, Log, "FArchiveReplaceObjectRef: Obj == SearchObject : '%ls'", *ObjName )
259       Объявляет — bool bAlreadyAdded = false;
260       Вызывает SerializedObjects.Add(Obj, &bAlreadyAdded)
261       Если (!bAlreadyAdded)
264         Вызывает PendingSerializationObjects.Add(Obj)
267     Иначе
267       Если ( bNullPrivateReferences && !Obj->HasAnyFlags(RF_Public) )
269         Записывает в Obj значение NULL
272 Возвращает *this
```

<a id="sym-1251917"></a>

## FArchiveReplaceObjectRef::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveReplaceObjectRef.h, строка 278 · function

```
FArchive & FArchiveReplaceObjectRef::operator <<(FObjectPtr & Obj)
```

Границы Ctags · строки 278–290

```
280 Если (ShouldSkipReplacementCheckForObjectPtr(Obj, ReplacementMap, [] (const TPair<T*, T*>& ReplacementPair) -> const UObject* { return ReplacementPair.Key; }))
285   Возвращает *this
289 Возвращает FArchiveReplaceObjectRefBase::operator<<(Obj)
```

<a id="sym-1251918"></a>

## FArchiveReplaceObjectRef::operator <<::__anond9e30eff0102

Source/Runtime/CoreUObject/Public/Serialization/ArchiveReplaceObjectRef.h, строка 281 · function

```
const UObject * FArchiveReplaceObjectRef::operator <<::__anond9e30eff0102(const TPair<T*, T*>& ReplacementPair)
```

Лямбда AST · строки 281–283

```
280 Захват лямбды — []
282 Возвращает ReplacementPair.Key
```

<a id="sym-1251919"></a>

## FArchiveReplaceObjectRef::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveReplaceObjectRef.h, строка 292 · function

```
FArchive & FArchiveReplaceObjectRef::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 292–304

```
294 Если (UObject* Obj = Value.ResolveObject())
296   Операция — *this << Obj
297   Записывает в Value значение Obj
299 Иначе
301   Вызывает FArchiveReplaceObjectRefBase::operator<<(Value)
303 Возвращает *this
```

<a id="sym-1251920"></a>

## FArchiveReplaceObjectRef::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveReplaceObjectRef.h, строка 307 · function

```
FArchive & FArchiveReplaceObjectRef::operator <<(Verse::VCell * & Cell)
```

Границы Ctags · строки 307–319

```
309 Если (Cell && Cell->GetCppClassInfo()->InstancedCell)
311   Объявляет — bool bIsAlreadyInSet = false;
312   Вызывает SerializedCells.Add(Cell, &bIsAlreadyInSet)
313   Если (!bIsAlreadyInSet)
315     Вызывает PendingSerializationCells.Add(Cell)
318 Возвращает *this
```

<a id="sym-1251921"></a>

## FArchiveReplaceOrClearExternalReferences::FArchiveReplaceOrClearExternalReferences

Source/Runtime/CoreUObject/Public/Serialization/ArchiveReplaceOrClearExternalReferences.h, строка 23 · function

```
FArchiveReplaceOrClearExternalReferences::FArchiveReplaceOrClearExternalReferences(UObject * InSearchObject,const TMap<T *,T * > & InReplacementMap,UPackage * InDestPackage,EArchiveReplaceObjectFlags Flags=EArchiveReplaceObjectFlags::None)
```

AST · строки 23–35

```
28 Инициализирует — : TSuper(InSearchObject, InReplacementMap, EArchiveReplaceObjectFlags::DelayStart | Flags) , DestPackage(InDestPackage)
31 Если (!(Flags & EArchiveReplaceObjectFlags::DelayStart))
33   Вызывает this->SerializeSearchObject()
```

<a id="sym-1251922"></a>

## FArchiveReplaceOrClearExternalReferences::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveReplaceOrClearExternalReferences.h, строка 37 · function

```
FArchive & FArchiveReplaceOrClearExternalReferences::operator <<(UObject * & Obj)
```

Границы Ctags · строки 37–59

```
39 Объявляет — UObject* Resolved = Obj;
40 Вызывает TSuper::operator<<(Resolved)
42 Если (Resolved)
44   Объявляет — UPackage* ObjPackage = Resolved->GetPackage();
45   Если (ObjPackage)
47     Вызывает CA_SUPPRESS(6011)
48     Если (ObjPackage != Obj && DestPackage != ObjPackage && Obj->GetOutermostObject() != TSuper::GetSearchObject()->GetOutermostObject() && !Obj->HasAnyFlags(RF_Public))
53       Записывает в Resolved значение nullptr
57 Записывает в Obj значение Resolved
58 Возвращает *this
```

<a id="sym-1251923"></a>

## FArchiveSavePackageDataBuffer::FArchiveSavePackageDataBuffer

Source/Runtime/CoreUObject/Public/Serialization/ArchiveSavePackageDataBuffer.h, строка 25 · function

```
FArchiveSavePackageDataBuffer::FArchiveSavePackageDataBuffer(const ITargetPlatform * InTargetPlatform=nullptr,UPackage * Package=nullptr,UE::Cook::ICookInfo * CookInfo=nullptr)
```

AST · строки 25–36

```
29 Инициализирует — : FArchiveSavePackageData(ObjectSavePackageSerializeContextBuffer, nullptr, nullptr) // -V1050 , ObjectSaveContextData(FObjectSaveContextData()) , ObjectSavePackageSerializeContextBuffer(*ObjectSaveContextData) , CookContextBuffer(Package, UE::Cook::ECookType::Unknown, UE::Cook::ECookingDLC::Unknown, InTargetPlatform, CookInfo)
35 Вызывает SetConstructorTargetPlatform(InTargetPlatform)
```

<a id="sym-1251924"></a>

## FArchiveSavePackageDataBuffer::FArchiveSavePackageDataBuffer

Source/Runtime/CoreUObject/Public/Serialization/ArchiveSavePackageDataBuffer.h, строка 38 · function

```
FArchiveSavePackageDataBuffer::FArchiveSavePackageDataBuffer(FArchiveCookContext InContext)
```

AST · строки 38–45

```
39 Инициализирует — : FArchiveSavePackageData(ObjectSavePackageSerializeContextBuffer, nullptr, nullptr) , ObjectSaveContextData(FObjectSaveContextData()) , ObjectSavePackageSerializeContextBuffer(*ObjectSaveContextData) , CookContextBuffer(MoveTemp(InContext))
44 Вызывает SetConstructorTargetPlatform(InContext.GetTargetPlatform())
```

<a id="sym-1251925"></a>

## FArchiveSavePackageDataBuffer::FArchiveSavePackageDataBuffer

Source/Runtime/CoreUObject/Public/Serialization/ArchiveSavePackageDataBuffer.h, строка 47 · function

```
FArchiveSavePackageDataBuffer::FArchiveSavePackageDataBuffer(FObjectSaveContextData & InData,UPackage * InPackage=nullptr)
```

AST · строки 47–53

```
48 Инициализирует — : FArchiveSavePackageData(ObjectSavePackageSerializeContextBuffer, nullptr, nullptr) , ObjectSavePackageSerializeContextBuffer(InData) , CookContextBuffer(InPackage, InData.CookType, InData.CookingDLC, InData.TargetPlatform, InData.CookInfo)
52 Вызывает SetConstructorTargetPlatform(InData.TargetPlatform)
```

<a id="sym-1251926"></a>

## FArchiveSavePackageDataBuffer::SetConstructorTargetPlatform

Source/Runtime/CoreUObject/Public/Serialization/ArchiveSavePackageDataBuffer.h, строка 60 · function

```
void FArchiveSavePackageDataBuffer::SetConstructorTargetPlatform(const ITargetPlatform * InTargetPlatform)
```

AST · строки 60–67

```
62 Если (InTargetPlatform)
64   Записывает в TargetPlatform значение InTargetPlatform
65   Записывает в CookContext значение &CookContextBuffer
```

<a id="sym-1251927"></a>

## FPropertyReferenceCollector::FPropertyReferenceCollector

Source/Runtime/CoreUObject/Public/Serialization/ArchiveScriptReferenceCollector.h, строка 20 · function

```
FPropertyReferenceCollector::FPropertyReferenceCollector(UObject * InExcludeOwner,TArray<UObject * > & InUniqueReferences)
```

AST · строки 20–24

```
21 Инициализирует — : ExcludeOwner(InExcludeOwner) , UniqueReferences(InUniqueReferences)
23 Пустое тело функции.
```

<a id="sym-1251928"></a>

## FPropertyReferenceCollector::IsIgnoringArchetypeRef

Source/Runtime/CoreUObject/Public/Serialization/ArchiveScriptReferenceCollector.h, строка 26 · function

```
bool FPropertyReferenceCollector::IsIgnoringArchetypeRef() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-1251929"></a>

## FPropertyReferenceCollector::IsIgnoringTransient

Source/Runtime/CoreUObject/Public/Serialization/ArchiveScriptReferenceCollector.h, строка 27 · function

```
bool FPropertyReferenceCollector::IsIgnoringTransient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-1251930"></a>

## FPropertyReferenceCollector::HandleObjectReference

Source/Runtime/CoreUObject/Public/Serialization/ArchiveScriptReferenceCollector.h, строка 28 · function

```
void FPropertyReferenceCollector::HandleObjectReference(UObject * & InObject,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

AST · строки 28–39

```
31 Если (InObject != nullptr && InObject != ExcludeOwner)
34   Если (!InObject->HasAnyInternalFlags(EInternalObjectFlags::Native) && !GUObjectArray.IsDisregardForGC(InObject) && !UniqueReferences.Contains(InObject))
36     Вызывает UniqueReferences.Add(InObject)
```

<a id="sym-1251931"></a>

## FArchiveScriptReferenceCollector::FArchiveScriptReferenceCollector

Source/Runtime/CoreUObject/Public/Serialization/ArchiveScriptReferenceCollector.h, строка 54 · function

```
FArchiveScriptReferenceCollector::FArchiveScriptReferenceCollector(TArray<UObject * > & InObjectArray,UObject * InExcludeOwner=nullptr)
```

AST · строки 54–61

```
55 Инициализирует — : ObjectArray(InObjectArray) , ExcludeOwner(InExcludeOwner)
58 Записывает в ArIsObjectReferenceCollector значение true
59 Вызывает this->SetIsPersistent(false)
60 Записывает в ArIgnoreArchetypeRef значение false
```

<a id="sym-1251932"></a>

## FArchiveScriptReferenceCollector::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveScriptReferenceCollector.h, строка 69 · function

```
FArchive & FArchiveScriptReferenceCollector::operator <<(UObject * & Object)
```

Границы Ctags · строки 69–78

```
72 Если (Object != nullptr && Object != ExcludeOwner && !ObjectArray.Contains(Object))
74   Вызывает check(Object->IsValidLowLevel())
75   Вызывает ObjectArray.Add(Object)
77 Возвращает *this
```

<a id="sym-1251933"></a>

## FArchiveScriptReferenceCollector::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveScriptReferenceCollector.h, строка 80 · function

```
FArchive & FArchiveScriptReferenceCollector::operator <<(FObjectPtr & Object)
```

Границы Ctags · строки 80–89

```
82 Если (Object.IsResolved())
84   Объявляет — UObject* Obj = Object.Get();
85   Объявляет — FArchive& Ar = *this << Obj;
86   Возвращает Ar
88 Возвращает *this
```

<a id="sym-1251934"></a>

## FArchiveScriptReferenceCollector::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveScriptReferenceCollector.h, строка 97 · function

```
FArchive & FArchiveScriptReferenceCollector::operator <<(FField * & Field)
```

Границы Ctags · строки 97–106

```
99 Если (Field != nullptr)
102   Объявляет — FPropertyReferenceCollector Collector(ExcludeOwner, ObjectArray);
103   Вызывает Field->AddReferencedObjects(Collector)
105 Возвращает *this
```

<a id="sym-1251935"></a>

## FArchiveShowReferences::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveShowReferences.h, строка 28 · prototype

```
FArchive & FArchiveShowReferences::operator <<(UObject * & Obj)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239789)

Комментарий исходника

```
I/O function.  Called when an object reference is encountered.

@param	Obj		a pointer to the object that was encountered
```

<a id="sym-1251936"></a>

## FArchiveShowReferences::FArchiveShowReferences

Source/Runtime/CoreUObject/Public/Serialization/ArchiveShowReferences.h, строка 60 · prototype

```
FArchiveShowReferences::FArchiveShowReferences(FOutputDevice & inOutputAr,UObject * inOuter,UObject * inSource,TArray<UObject * > & InExclude)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239788)

Комментарий исходника

```
Constructor

@param	inOutputAr		archive to use for logging results
@param	inOuter			only consider objects that do not have this object as its Outer
@param	inSource		object to show references for
@param	inExclude		list of objects that should be ignored if encountered while serializing SourceObject
```

<a id="sym-1251937"></a>

## FArchiveShowReferences::GetArchiveName

Source/Runtime/CoreUObject/Public/Serialization/ArchiveShowReferences.h, строка 68 · function

```
FString FArchiveShowReferences::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FArchiveShowReferences". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает TEXT("FArchiveShowReferences")
```

<a id="sym-1251938"></a>

## FArchiveDiffStats::FArchiveDiffStats

Source/Runtime/CoreUObject/Public/Serialization/ArchiveStackTrace.h, строка 37 · function

```
FArchiveDiffStats::FArchiveDiffStats()
```

AST · строки 37–42

```
38 Инициализирует — : DiffSize(0) , NumDiffs(0) , OriginalFileTotalSize(0) , NewFileTotalSize(0)
42 Пустое тело функции.
```

<a id="sym-1251939"></a>

## FArchiveStackTraceIgnoreScope::FArchiveStackTraceIgnoreScope

Source/Runtime/CoreUObject/Public/Serialization/ArchiveStackTrace.h, строка 50 · prototype

```
FArchiveStackTraceIgnoreScope::FArchiveStackTraceIgnoreScope(bool bInIgnore=true)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239800)

<a id="sym-1251940"></a>

## FArchiveStackTraceIgnoreScope::~FArchiveStackTraceIgnoreScope

Source/Runtime/CoreUObject/Public/Serialization/ArchiveStackTrace.h, строка 51 · prototype

```
FArchiveStackTraceIgnoreScope::~FArchiveStackTraceIgnoreScope()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239801)

<a id="sym-1251941"></a>

## FArchiveStackTraceDisabledScope::FArchiveStackTraceDisabledScope

Source/Runtime/CoreUObject/Public/Serialization/ArchiveStackTrace.h, строка 61 · prototype

```
FArchiveStackTraceDisabledScope::FArchiveStackTraceDisabledScope()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239802)

<a id="sym-1251942"></a>

## FArchiveStackTraceDisabledScope::~FArchiveStackTraceDisabledScope

Source/Runtime/CoreUObject/Public/Serialization/ArchiveStackTrace.h, строка 62 · prototype

```
FArchiveStackTraceDisabledScope::~FArchiveStackTraceDisabledScope()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239803)

<a id="sym-1251943"></a>

## UE::ArchiveStackTrace::FDeleteByFree::operator ()

Source/Runtime/CoreUObject/Public/Serialization/ArchiveStackTrace.h, строка 78 · function

```
void UE::ArchiveStackTrace::FDeleteByFree::operator ()(void * Ptr) const
```

Передаёт управление FMemory::Free с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает FMemory::Free(Ptr)
```

<a id="sym-1251944"></a>

## UE::ArchiveStackTrace::LoadPackageIntoMemory

Source/Runtime/CoreUObject/Public/Serialization/ArchiveStackTrace.h, строка 85 · prototype

```
bool UE::ArchiveStackTrace::LoadPackageIntoMemory(const TCHAR * InFilename,FPackageData & OutPackageData,TUniquePtr<uint8,FDeleteByFree> & OutLoadedBytes)
```

Комментарий исходника

```
Helper function to load package contents into memory. Supports EDL packages.
```

<a id="sym-1251945"></a>

## UE::ArchiveStackTrace::ForceKillPackageAndLinker

Source/Runtime/CoreUObject/Public/Serialization/ArchiveStackTrace.h, строка 88 · prototype

```
void UE::ArchiveStackTrace::ForceKillPackageAndLinker(FLinkerLoad * Linker)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239805)

<a id="sym-1251946"></a>

## UE::ArchiveStackTrace::ShouldIgnoreDiff

Source/Runtime/CoreUObject/Public/Serialization/ArchiveStackTrace.h, строка 89 · prototype

```
bool UE::ArchiveStackTrace::ShouldIgnoreDiff()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239806)

<a id="sym-1251947"></a>

## UE::ArchiveStackTrace::ShouldBypassDiff

Source/Runtime/CoreUObject/Public/Serialization/ArchiveStackTrace.h, строка 90 · prototype

```
bool UE::ArchiveStackTrace::ShouldBypassDiff()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239807)

<a id="sym-1251948"></a>

## FArchiveDiffInfo::FArchiveDiffInfo

Source/Runtime/CoreUObject/Public/Serialization/ArchiveStackTrace.h, строка 100 · function

```
FArchiveDiffInfo::FArchiveDiffInfo()
```

AST · строки 100–104

```
101 Инициализирует — : Offset(0) , Size(0)
103 Пустое тело функции.
```

<a id="sym-1251949"></a>

## FArchiveDiffInfo::FArchiveDiffInfo

Source/Runtime/CoreUObject/Public/Serialization/ArchiveStackTrace.h, строка 105 · function

```
FArchiveDiffInfo::FArchiveDiffInfo(int64 InOffset,int64 InSize)
```

AST · строки 105–109

```
106 Инициализирует — : Offset(InOffset) , Size(InSize)
108 Пустое тело функции.
```

<a id="sym-1251950"></a>

## FArchiveDiffInfo::operator ==

Source/Runtime/CoreUObject/Public/Serialization/ArchiveStackTrace.h, строка 110 · function

```
bool FArchiveDiffInfo::operator ==(const FArchiveDiffInfo & InOther) const
```

Результат определяет оператор == для левого операнда Offset и правого операнда InOther.Offset.

AST · строки 110–113

```
112 Возвращает Offset == InOther.Offset
```

<a id="sym-1251951"></a>

## FArchiveDiffInfo::operator <

Source/Runtime/CoreUObject/Public/Serialization/ArchiveStackTrace.h, строка 114 · function

```
bool FArchiveDiffInfo::operator <(const FArchiveDiffInfo & InOther) const
```

Результат определяет оператор < для левого операнда Offset и правого операнда InOther.Offset.

AST · строки 114–117

```
116 Возвращает Offset < InOther.Offset
```

<a id="sym-1251952"></a>

## operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveStackTrace.h, строка 118 · function

```
FArchive & operator <<(FArchive & Ar,FArchiveDiffInfo & InDiffInfo)
```

Границы Ctags · строки 118–123

```
120 Операция — Ar << InDiffInfo.Offset
121 Операция — Ar << InDiffInfo.Size
122 Возвращает Ar
```

<a id="sym-1251953"></a>

## FArchiveStackTraceReader::FSerializeData::FSerializeData

Source/Runtime/CoreUObject/Public/Serialization/ArchiveStackTrace.h, строка 131 · function

```
FArchiveStackTraceReader::FSerializeData::FSerializeData()
```

AST · строки 131–137

```
132 Инициализирует — : Offset(0) , Size(0) , Count(0) , Object(nullptr) , PropertyName(NAME_None)
137 Пустое тело функции.
```

<a id="sym-1251954"></a>

## FArchiveStackTraceReader::FSerializeData::FSerializeData

Source/Runtime/CoreUObject/Public/Serialization/ArchiveStackTrace.h, строка 138 · prototype

```
FArchiveStackTraceReader::FSerializeData::FSerializeData(int64 InOffset,int64 InSize,UObject * InObject,FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239808)

<a id="sym-1251955"></a>

## FArchiveStackTraceReader::FSerializeData::IsContiguousSerialization

Source/Runtime/CoreUObject/Public/Serialization/ArchiveStackTrace.h, строка 146 · function

```
bool FArchiveStackTraceReader::FSerializeData::IsContiguousSerialization(const FSerializeData & Other) const
```

AST · строки 146–151

```
149 Возвращает Object == Other.Object && PropertyName == Other.PropertyName && (Offset == Other.Offset || (Offset + Size) == Other.Offset)
```

<a id="sym-1251956"></a>

## FArchiveStackTraceReader::FArchiveStackTraceReader

Source/Runtime/CoreUObject/Public/Serialization/ArchiveStackTrace.h, строка 159 · prototype

```
FArchiveStackTraceReader::FArchiveStackTraceReader(const TCHAR * InFilename,const uint8 * InData,const int64 Num)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239809)

<a id="sym-1251957"></a>

## FArchiveStackTraceReader::Serialize

Source/Runtime/CoreUObject/Public/Serialization/ArchiveStackTrace.h, строка 161 · prototype

```
void FArchiveStackTraceReader::Serialize(void * OutData,int64 Num)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239810)

<a id="sym-1251958"></a>

## FArchiveStackTraceReader::GetSerializeTrace

Source/Runtime/CoreUObject/Public/Serialization/ArchiveStackTrace.h, строка 162 · function

```
const TArray<FSerializeData> & FArchiveStackTraceReader::GetSerializeTrace() const
```

Границы Ctags · строки 162–165

```
164 Возвращает SerializeTrace
```

<a id="sym-1251959"></a>

## FArchiveStackTraceReader::CreateFromFile

Source/Runtime/CoreUObject/Public/Serialization/ArchiveStackTrace.h, строка 166 · prototype

```
FArchiveStackTraceReader * FArchiveStackTraceReader::CreateFromFile(const TCHAR * InFilename)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239811)

<a id="sym-1251960"></a>

## FArchiveUObject::SerializeLazyObjectPtr

Source/Runtime/CoreUObject/Public/Serialization/ArchiveUObject.h, строка 20 · prototype

```
FArchive & FArchiveUObject::SerializeLazyObjectPtr(FArchive & Ar,FLazyObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239813)

<a id="sym-1251961"></a>

## FArchiveUObject::SerializeObjectPtr

Source/Runtime/CoreUObject/Public/Serialization/ArchiveUObject.h, строка 21 · prototype

```
FArchive & FArchiveUObject::SerializeObjectPtr(FArchive & Ar,FObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239814)

<a id="sym-1251962"></a>

## FArchiveUObject::SerializeSoftObjectPtr

Source/Runtime/CoreUObject/Public/Serialization/ArchiveUObject.h, строка 22 · prototype

```
FArchive & FArchiveUObject::SerializeSoftObjectPtr(FArchive & Ar,FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239815)

<a id="sym-1251963"></a>

## FArchiveUObject::SerializeSoftObjectPath

Source/Runtime/CoreUObject/Public/Serialization/ArchiveUObject.h, строка 23 · prototype

```
FArchive & FArchiveUObject::SerializeSoftObjectPath(FArchive & Ar,FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239816)

<a id="sym-1251964"></a>

## FArchiveUObject::SerializeWeakObjectPtr

Source/Runtime/CoreUObject/Public/Serialization/ArchiveUObject.h, строка 24 · prototype

```
FArchive & FArchiveUObject::SerializeWeakObjectPtr(FArchive & Ar,FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239817)

<a id="sym-1251965"></a>

## FArchiveUObject::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveUObject.h, строка 29 · function

```
FArchive & FArchiveUObject::operator <<(FLazyObjectPtr & Value)
```

Возвращает результат SerializeLazyObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 29–29

```
29 Возвращает SerializeLazyObjectPtr(*this, Value)
```

<a id="sym-1251966"></a>

## FArchiveUObject::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveUObject.h, строка 30 · function

```
FArchive & FArchiveUObject::operator <<(FObjectPtr & Value)
```

Возвращает результат SerializeObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 30–30

```
30 Возвращает SerializeObjectPtr(*this, Value)
```

<a id="sym-1251967"></a>

## FArchiveUObject::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveUObject.h, строка 31 · function

```
FArchive & FArchiveUObject::operator <<(FSoftObjectPtr & Value)
```

Возвращает результат SerializeSoftObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 31–31

```
31 Возвращает SerializeSoftObjectPtr(*this, Value)
```

<a id="sym-1251968"></a>

## FArchiveUObject::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveUObject.h, строка 32 · function

```
FArchive & FArchiveUObject::operator <<(FSoftObjectPath & Value)
```

Возвращает результат SerializeSoftObjectPath с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 32–32

```
32 Возвращает SerializeSoftObjectPath(*this, Value)
```

<a id="sym-1251969"></a>

## FArchiveUObject::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveUObject.h, строка 33 · function

```
FArchive & FArchiveUObject::operator <<(FWeakObjectPtr & Value)
```

Возвращает результат SerializeWeakObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 33–33

```
33 Возвращает SerializeWeakObjectPtr(*this, Value)
```

<a id="sym-1251970"></a>

## FArchiveUObjectFromStructuredArchiveImpl::FArchiveUObjectFromStructuredArchiveImpl

Source/Runtime/CoreUObject/Public/Serialization/ArchiveUObjectFromStructuredArchive.h, строка 30 · prototype

```
FArchiveUObjectFromStructuredArchiveImpl::FArchiveUObjectFromStructuredArchiveImpl(FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239835)

<a id="sym-1251971"></a>

## FArchiveUObjectFromStructuredArchiveImpl::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveUObjectFromStructuredArchive.h, строка 35 · prototype

```
FArchive & FArchiveUObjectFromStructuredArchiveImpl::operator <<(FLazyObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239836)

Комментарий исходника

```
~ Begin FArchive Interface
```

<a id="sym-1251972"></a>

## FArchiveUObjectFromStructuredArchiveImpl::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveUObjectFromStructuredArchive.h, строка 36 · prototype

```
FArchive & FArchiveUObjectFromStructuredArchiveImpl::operator <<(FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239837)

<a id="sym-1251973"></a>

## FArchiveUObjectFromStructuredArchiveImpl::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveUObjectFromStructuredArchive.h, строка 37 · prototype

```
FArchive & FArchiveUObjectFromStructuredArchiveImpl::operator <<(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239838)

<a id="sym-1251974"></a>

## FArchiveUObjectFromStructuredArchiveImpl::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveUObjectFromStructuredArchive.h, строка 38 · prototype

```
FArchive & FArchiveUObjectFromStructuredArchiveImpl::operator <<(FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239839)

<a id="sym-1251975"></a>

## FArchiveUObjectFromStructuredArchiveImpl::operator <<

Source/Runtime/CoreUObject/Public/Serialization/ArchiveUObjectFromStructuredArchive.h, строка 39 · prototype

```
FArchive & FArchiveUObjectFromStructuredArchiveImpl::operator <<(FObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239840)

<a id="sym-1251976"></a>

## FArchiveUObjectFromStructuredArchiveImpl::PushFileRegionType

Source/Runtime/CoreUObject/Public/Serialization/ArchiveUObjectFromStructuredArchive.h, строка 42 · prototype

```
void FArchiveUObjectFromStructuredArchiveImpl::PushFileRegionType(EFileRegionType Type)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239841)

<a id="sym-1251977"></a>

## FArchiveUObjectFromStructuredArchiveImpl::PopFileRegionType

Source/Runtime/CoreUObject/Public/Serialization/ArchiveUObjectFromStructuredArchive.h, строка 43 · prototype

```
void FArchiveUObjectFromStructuredArchiveImpl::PopFileRegionType()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239842)

<a id="sym-1251978"></a>

## FArchiveUObjectFromStructuredArchiveImpl::Finalize

Source/Runtime/CoreUObject/Public/Serialization/ArchiveUObjectFromStructuredArchive.h, строка 60 · prototype

```
bool FArchiveUObjectFromStructuredArchiveImpl::Finalize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239843)

<a id="sym-1251979"></a>

## FArchiveUObjectFromStructuredArchive::FArchiveUObjectFromStructuredArchive

Source/Runtime/CoreUObject/Public/Serialization/ArchiveUObjectFromStructuredArchive.h, строка 66 · function

```
FArchiveUObjectFromStructuredArchive::FArchiveUObjectFromStructuredArchive(FStructuredArchive::FSlot InSlot)
```

AST · строки 66–69

```
67 Инициализирует — : Impl(InSlot)
68 Пустое тело функции.
```

<a id="sym-1251980"></a>

## FArchiveUObjectFromStructuredArchive::GetArchive

Source/Runtime/CoreUObject/Public/Serialization/ArchiveUObjectFromStructuredArchive.h, строка 71 · function

```
FArchive & FArchiveUObjectFromStructuredArchive::GetArchive()
```

Границы Ctags · строки 71–71

```
71 Возвращает Impl
```

<a id="sym-1251981"></a>

## FArchiveUObjectFromStructuredArchive::GetArchive

Source/Runtime/CoreUObject/Public/Serialization/ArchiveUObjectFromStructuredArchive.h, строка 72 · function

```
const FArchive & FArchiveUObjectFromStructuredArchive::GetArchive() const
```

Границы Ctags · строки 72–72

```
72 Возвращает Impl
```

<a id="sym-1251982"></a>

## FArchiveUObjectFromStructuredArchive::Close

Source/Runtime/CoreUObject/Public/Serialization/ArchiveUObjectFromStructuredArchive.h, строка 74 · function

```
void FArchiveUObjectFromStructuredArchive::Close()
```

Передаёт управление Impl.Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–74

```
74 Вызывает Impl.Close()
```

<a id="sym-1251983"></a>

## FArchiveUObjectFromStructuredArchive::FArchiveUObjectFromStructuredArchive

Source/Runtime/CoreUObject/Public/Serialization/ArchiveUObjectFromStructuredArchive.h, строка 86 · function

```
FArchiveUObjectFromStructuredArchive::FArchiveUObjectFromStructuredArchive(FStructuredArchive::FSlot InSlot)
```

AST · строки 86–90

```
87 Инициализирует — : FArchiveFromStructuredArchive(InSlot)
88 Пустое тело функции.
```

<a id="sym-1251984"></a>

## FPackageImportReference::FPackageImportReference

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 37 · function

```
FPackageImportReference::FPackageImportReference(uint32 InImportedPackageIndex,uint32 InImportedPublicExportHashIndex)
```

AST · строки 37–41

```
38 Инициализирует — : ImportedPackageIndex(InImportedPackageIndex) , ImportedPublicExportHashIndex(InImportedPublicExportHashIndex)
40 Пустое тело функции.
```

<a id="sym-1251985"></a>

## FPackageImportReference::GetImportedPackageIndex

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 43 · function

```
uint32 FPackageImportReference::GetImportedPackageIndex() const
```

AST · строки 43–46

```
45 Возвращает ImportedPackageIndex
```

<a id="sym-1251986"></a>

## FPackageImportReference::GetImportedPublicExportHashIndex

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 48 · function

```
uint32 FPackageImportReference::GetImportedPublicExportHashIndex() const
```

AST · строки 48–51

```
50 Возвращает ImportedPublicExportHashIndex
```

<a id="sym-1251987"></a>

## FPackageObjectIndex::FPackageObjectIndex

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 78 · function

```
FPackageObjectIndex::FPackageObjectIndex(EType InType,uint64 InId)
```

AST · строки 78–78

```
78 Инициализирует — : TypeAndId((uint64(InType) << TypeShift) | InId)
78 Пустое тело функции.
```

<a id="sym-1251988"></a>

## FPackageObjectIndex::GenerateImportHashFromObjectPath

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 80 · prototype

```
uint64 FPackageObjectIndex::GenerateImportHashFromObjectPath(const FStringView & ObjectPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239900)

<a id="sym-1251989"></a>

## FPackageObjectIndex::GenerateImportHashFromVersePath

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 81 · prototype

```
uint64 FPackageObjectIndex::GenerateImportHashFromVersePath(FUtf8StringView VersePath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239901)

<a id="sym-1251990"></a>

## FPackageObjectIndex::FPackageObjectIndex

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 84 · prototype

```
FPackageObjectIndex::FPackageObjectIndex()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1251991"></a>

## FPackageObjectIndex::FromExportIndex

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 86 · function

```
FPackageObjectIndex FPackageObjectIndex::FromExportIndex(const int32 Index)
```

Возвращает результат FPackageObjectIndex с аргументами Export, Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает FPackageObjectIndex(Export, Index)
```

<a id="sym-1251992"></a>

## FPackageObjectIndex::FromScriptPath

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 91 · function

```
FPackageObjectIndex FPackageObjectIndex::FromScriptPath(const FStringView & ScriptObjectPath)
```

AST · строки 91–94

```
93 Возвращает FPackageObjectIndex(ScriptImport, GenerateImportHashFromObjectPath(ScriptObjectPath))
```

<a id="sym-1251993"></a>

## FPackageObjectIndex::FromVersePath

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 97 · function

```
FPackageObjectIndex FPackageObjectIndex::FromVersePath(Verse::VUniqueString * VersePath)
```

AST · строки 97–100

```
99 Возвращает FromVersePath(VersePath->AsStringView())
```

<a id="sym-1251994"></a>

## FPackageObjectIndex::FromVersePath

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 102 · function

```
FPackageObjectIndex FPackageObjectIndex::FromVersePath(FUtf8StringView VersePath)
```

AST · строки 102–105

```
104 Возвращает FPackageObjectIndex(ScriptImport, GenerateImportHashFromVersePath(VersePath))
```

<a id="sym-1251995"></a>

## FPackageObjectIndex::FromPackageImportRef

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 107 · function

```
FPackageObjectIndex FPackageObjectIndex::FromPackageImportRef(const FPackageImportReference & PackageImportRef)
```

AST · строки 107–112

```
109 Объявляет — uint64 Id = static_cast<uint64>(PackageImportRef.GetImportedPackageIndex()) << 32 | PackageImportRef.GetImportedPublicExportHashIndex();
110 Вызывает check(!(Id & TypeMask))
111 Возвращает FPackageObjectIndex(PackageImport, Id)
```

<a id="sym-1251996"></a>

## FPackageObjectIndex::IsNull

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 114 · function

```
bool FPackageObjectIndex::IsNull() const
```

Результат определяет оператор == для левого операнда TypeAndId и правого операнда Invalid.

AST · строки 114–117

```
116 Возвращает TypeAndId == Invalid
```

<a id="sym-1251997"></a>

## FPackageObjectIndex::IsExport

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 119 · function

```
bool FPackageObjectIndex::IsExport() const
```

AST · строки 119–122

```
121 Возвращает (TypeAndId >> TypeShift) == Export
```

<a id="sym-1251998"></a>

## FPackageObjectIndex::IsImport

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 124 · function

```
bool FPackageObjectIndex::IsImport() const
```

AST · строки 124–127

```
126 Возвращает IsScriptImport() || IsPackageImport()
```

<a id="sym-1251999"></a>

## FPackageObjectIndex::IsScriptImport

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 129 · function

```
bool FPackageObjectIndex::IsScriptImport() const
```

AST · строки 129–132

```
131 Возвращает (TypeAndId >> TypeShift) == ScriptImport
```

<a id="sym-1252000"></a>

## FPackageObjectIndex::IsPackageImport

Source/Runtime/CoreUObject/Public/Serialization/AsyncLoading2.h, строка 134 · function

```
bool FPackageObjectIndex::IsPackageImport() const
```

AST · строки 134–137

```
136 Возвращает (TypeAndId >> TypeShift) == PackageImport
```

