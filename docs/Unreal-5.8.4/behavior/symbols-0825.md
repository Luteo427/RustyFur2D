# Записи 824001–825000

[По модулям](README.md) · [Предыдущий том](symbols-0824.md) · [Следующий том](symbols-0826.md)

<a id="sym-824001"></a>

## TextureGraphEngine::GetMixManager

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 154 · function

```
MixManager * TextureGraphEngine::GetMixManager()
```

AST · строки 154–154

```
154 Возвращает GInstance ? GInstance->MixMgrObj.get() : nullptr
```

<a id="sym-824002"></a>

## TextureGraphEngine::GetMaterialManager

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 155 · function

```
UMaterialManager * TextureGraphEngine::GetMaterialManager()
```

Границы Ctags · строки 155–155

```
155 Возвращает GInstance ? GInstance->MaterialMgrObj.Get() : nullptr
```

<a id="sym-824003"></a>

## TextureGraphEngine::GetScheduler

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 156 · function

```
Scheduler * TextureGraphEngine::GetScheduler()
```

AST · строки 156–156

```
156 Возвращает GInstance ? GInstance->SchedulerObj.get() : nullptr
```

<a id="sym-824004"></a>

## TextureGraphEngine::GetDeviceManager

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 157 · function

```
DeviceManager * TextureGraphEngine::GetDeviceManager()
```

Границы Ctags · строки 157–157

```
157 Возвращает GInstance ? GInstance->DeviceManagerObj.get() : nullptr
```

<a id="sym-824005"></a>

## TextureGraphEngine::GetBlobber

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 158 · function

```
Blobber * TextureGraphEngine::GetBlobber()
```

AST · строки 158–158

```
158 Возвращает GInstance ? GInstance->BlobberObj.get() : nullptr
```

<a id="sym-824006"></a>

## TextureGraphEngine::GetFrameId

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 159 · function

```
int64 TextureGraphEngine::GetFrameId()
```

Выбирает возвращаемое выражение по условию GInstance. При истинном условии вычисляется GInstance->FrameId, при ложном — 0.

AST · строки 159–159

```
159 Возвращает GInstance ? GInstance->FrameId : 0
```

<a id="sym-824007"></a>

## TextureGraphEngine::GetRenderDocManager

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 160 · function

```
TextureGraphEditor::RenderDocManager * TextureGraphEngine::GetRenderDocManager()
```

Границы Ctags · строки 160–160

```
160 Возвращает GInstance ? GInstance->RenderDocMgrObj.get() : nullptr
```

<a id="sym-824008"></a>

## TextureGraphEngine::IsTestMode

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 162 · function

```
bool TextureGraphEngine::IsTestMode()
```

Выбирает возвращаемое выражение по условию GInstance. При истинном условии вычисляется GInstance->bIsTestMode, при ложном — false.

AST · строки 162–162

```
162 Возвращает GInstance ? GInstance->bIsTestMode : false
```

<a id="sym-824009"></a>

## TextureGraphEngine::IsDestroying

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 164 · function

```
bool TextureGraphEngine::IsDestroying()
```

AST · строки 164–164

```
164 Возвращает bGIsEngineDestroying
```

<a id="sym-824010"></a>

## TextureGraphEngine::GetObserverSource

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 165 · function

```
EngineObserverSourcePtr TextureGraphEngine::GetObserverSource()
```

AST · строки 165–165

```
165 Возвращает GObserverSource
```

<a id="sym-824011"></a>

## TextureGraphEngine::GetErrorReporter

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 166 · function

```
FTextureGraphErrorReporter * TextureGraphEngine::GetErrorReporter(UMixInterface * MixKey)
```

Границы Ctags · строки 166–166

```
166 Возвращает GInstance ? GInstance->ErrorReporters.Find(MixKey)->get() : nullptr
```

<a id="sym-824012"></a>

## TextureGraphEngine::IsRunning

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 168 · function

```
bool TextureGraphEngine::IsRunning()
```

AST · строки 168–168

```
168 Возвращает GInstance ? GInstance->bRunEngine.load() : false
```

<a id="sym-824013"></a>

## TextureGraphEngine::BlockCommandlets

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 169 · prototype

```
bool TextureGraphEngine::BlockCommandlets()
```

[Разбор связанной реализации](symbols-0824.md#sym-823971)

<a id="sym-824014"></a>

## DEFINE_LOG_CATEGORY

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphErrorReporter.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogTextureGraphError)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-824015"></a>

## FTextureGraphErrorReporter::ReportLog

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphErrorReporter.cpp, строка 9 · function

```
FTextureGraphErrorReport FTextureGraphErrorReporter::ReportLog(int32 ErrorId,const FString & ErrorMsg,UObject * ReferenceObj)
```

AST · строки 9–14

```
11 Объявляет — FTextureGraphErrorReport Report{ErrorId, ErrorMsg, ReferenceObj};
12 Вызывает UE_LOGF(LogTextureGraphError, Log, "ErrorReporter: %ls", *Report.GetFormattedMessage())
13 Возвращает Report
```

<a id="sym-824016"></a>

## FTextureGraphErrorReporter::ReportWarning

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphErrorReporter.cpp, строка 16 · function

```
FTextureGraphErrorReport FTextureGraphErrorReporter::ReportWarning(int32 ErrorId,const FString & ErrorMsg,UObject * ReferenceObj)
```

AST · строки 16–25

```
18 Объявляет — FTextureGraphErrorReport Report{ErrorId, ErrorMsg, ReferenceObj};
20 Если (!TextureGraphEngine::IsTestMode())
22   Вызывает UE_LOGF(LogTextureGraphError, Warning, "ErrorReporter: %ls", *Report.GetFormattedMessage())
24 Возвращает Report
```

<a id="sym-824017"></a>

## FTextureGraphErrorReporter::ReportError

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphErrorReporter.cpp, строка 27 · function

```
FTextureGraphErrorReport FTextureGraphErrorReporter::ReportError(int32 ErrorId,const FString & ErrorMsg,UObject * ReferenceObj)
```

AST · строки 27–36

```
29 Объявляет — FTextureGraphErrorReport Report{ErrorId, ErrorMsg, ReferenceObj};
31 Если (!TextureGraphEngine::IsTestMode())
33   Вызывает UE_LOGF(LogTextureGraphError, Error, "ErrorReporter: %ls", *Report.GetFormattedMessage())
35 Возвращает Report
```

<a id="sym-824018"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphErrorReporter.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureGraphError,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-824019"></a>

## FTextureGraphErrorReport::GetFormattedMessage

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphErrorReporter.h, строка 14 · function

```
FString FTextureGraphErrorReport::GetFormattedMessage()
```

AST · строки 14–17

```
16 Возвращает FString::Format(TEXT("({0}) {1}"), { ErrorId, *ErrorMsg })
```

<a id="sym-824020"></a>

## FTextureGraphErrorReporter::FTextureGraphErrorReporter

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphErrorReporter.h, строка 33 · function

```
FTextureGraphErrorReporter::FTextureGraphErrorReporter()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-824021"></a>

## FTextureGraphErrorReporter::~FTextureGraphErrorReporter

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphErrorReporter.h, строка 37 · prototype

```
FTextureGraphErrorReporter::~FTextureGraphErrorReporter()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-824022"></a>

## FTextureGraphErrorReporter::ReportLog

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphErrorReporter.h, строка 39 · prototype

```
UE_API FTextureGraphErrorReport FTextureGraphErrorReporter::ReportLog(int32 ErrorId,const FString & ErrorMsg,UObject * ReferenceObj=nullptr)
```

[Разбор связанной реализации](symbols-0825.md#sym-824015)

<a id="sym-824023"></a>

## FTextureGraphErrorReporter::ReportWarning

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphErrorReporter.h, строка 41 · prototype

```
UE_API FTextureGraphErrorReport FTextureGraphErrorReporter::ReportWarning(int32 ErrorId,const FString & ErrorMsg,UObject * ReferenceObj=nullptr)
```

[Разбор связанной реализации](symbols-0825.md#sym-824016)

<a id="sym-824024"></a>

## FTextureGraphErrorReporter::ReportError

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphErrorReporter.h, строка 43 · prototype

```
UE_API FTextureGraphErrorReport FTextureGraphErrorReporter::ReportError(int32 ErrorId,const FString & ErrorMsg,UObject * ReferenceObj=nullptr)
```

[Разбор связанной реализации](symbols-0825.md#sym-824017)

<a id="sym-824025"></a>

## FTextureGraphErrorReporter::Clear

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphErrorReporter.h, строка 45 · function

```
void FTextureGraphErrorReporter::Clear()
```

Передаёт управление CompilationErrors.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает CompilationErrors.Empty()
```

<a id="sym-824026"></a>

## FTextureGraphErrorReporter::GetCompilationErrors

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphErrorReporter.h, строка 53 · function

```
ErrorReportMap FTextureGraphErrorReporter::GetCompilationErrors() const
```

AST · строки 53–56

```
55 Возвращает CompilationErrors
```

<a id="sym-824027"></a>

## DEFINE_LOG_CATEGORY

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogBlobTransform)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-824028"></a>

## BlobTransform::BlobTransform

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.cpp, строка 11 · function

```
BlobTransform::BlobTransform(FString Name_)
```

AST · строки 11–15

```
12 Инициализирует — : Name(!Name_.IsEmpty() ? Name_ : FString("<Unknown>")) , HashValue(std::make_shared<CHash>(DataUtil::Hash_GenericString_Name(Name), true))
14 Пустое тело функции.
```

<a id="sym-824029"></a>

## BlobTransform::~BlobTransform

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.cpp, строка 17 · function

```
BlobTransform::~BlobTransform()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-824030"></a>

## BlobTransform::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.cpp, строка 32 · function

```
AsyncBufferResultPtr BlobTransform::Bind(BlobPtr BlobObj,const ResourceBindInfo & BindInfo)
```

Возвращает результат BlobObj->Bind с аргументами this, BindInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает BlobObj->Bind(this, BindInfo)
```

<a id="sym-824031"></a>

## BlobTransform::GeneratesData

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.cpp, строка 37 · function

```
bool BlobTransform::GeneratesData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–40

```
39 Возвращает true
```

<a id="sym-824032"></a>

## BlobTransform::CanHandleTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.cpp, строка 42 · function

```
bool BlobTransform::CanHandleTiles() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–45

```
44 Возвращает true
```

<a id="sym-824033"></a>

## BlobTransform::PrepareResources

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.cpp, строка 47 · function

```
AsyncPrepareResult BlobTransform::PrepareResources(const TransformArgs & Args)
```

Возвращает результат cti::make_ready_continuable с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-824034"></a>

## BlobTransform::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.cpp, строка 52 · function

```
AsyncBufferResultPtr BlobTransform::Unbind(BlobPtr BlobObj,const ResourceBindInfo & BindInfo)
```

Возвращает результат BlobObj->Unbind с аргументами this, BindInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает BlobObj->Unbind(this, BindInfo)
```

<a id="sym-824035"></a>

## BlobTransform::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.cpp, строка 57 · function

```
CHashPtr BlobTransform::Hash() const
```

AST · строки 57–65

```
59 Если (HashValue)
60   Возвращает HashValue
62 Записывает в HashValue значение std::make_shared<CHash>(DataUtil::Hash_GenericString_Name(Name), true)
64 Возвращает HashValue
```

<a id="sym-824036"></a>

## BlobTransform::ExecutionThread

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.cpp, строка 67 · function

```
ENamedThreads::Type BlobTransform::ExecutionThread() const
```

AST · строки 67–70

```
69 Возвращает ENamedThreads::AnyThread
```

<a id="sym-824037"></a>

## BlobTransform::IsAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.cpp, строка 72 · function

```
bool BlobTransform::IsAsync() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 72–75

```
74 Возвращает false
```

<a id="sym-824038"></a>

## BlobTransform::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.cpp, строка 77 · function

```
void BlobTransform::Bind(const Vector3 & InValue,const ResourceBindInfo & BindInfo)
```

AST · строки 77–81

```
79 Объявляет — const FLinearColor Value(InValue.X, InValue.Y, InValue.Z, 0.0f);
80 Вызывает Bind(Value, BindInfo)
```

<a id="sym-824039"></a>

## BlobTransform::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.cpp, строка 83 · function

```
void BlobTransform::Unbind(const Vector3 & InValue,const ResourceBindInfo & BindInfo)
```

AST · строки 83–87

```
85 Объявляет — const FLinearColor Value(InValue.X, InValue.Y, InValue.Z, 0.0f);
86 Вызывает Bind(Value, BindInfo)
```

<a id="sym-824040"></a>

## BlobTransform::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.cpp, строка 89 · function

```
void BlobTransform::Bind(const Vector4 & InValue,const ResourceBindInfo & BindInfo)
```

AST · строки 89–93

```
91 Объявляет — const FLinearColor Value(InValue);
92 Вызывает Bind(Value, BindInfo)
```

<a id="sym-824041"></a>

## BlobTransform::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.cpp, строка 95 · function

```
void BlobTransform::Unbind(const Vector4 & InValue,const ResourceBindInfo & BindInfo)
```

AST · строки 95–99

```
97 Объявляет — const FLinearColor Value(InValue);
98 Вызывает Bind(Value, BindInfo)
```

<a id="sym-824042"></a>

## BlobTransform::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.cpp, строка 101 · function

```
void BlobTransform::Bind(const Tangent & InValue,const ResourceBindInfo & BindInfo)
```

AST · строки 101–105

```
103 Объявляет — FLinearColor Value(GraphicsUtil::ConvertTangent(InValue));
104 Вызывает Bind(Value, BindInfo)
```

<a id="sym-824043"></a>

## BlobTransform::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.cpp, строка 107 · function

```
void BlobTransform::Unbind(const Tangent & InValue,const ResourceBindInfo & BindInfo)
```

AST · строки 107–111

```
109 Объявляет — FLinearColor Value(GraphicsUtil::ConvertTangent(InValue));
110 Вызывает Bind(Value, BindInfo)
```

<a id="sym-824044"></a>

## Null_Transform::Null_Transform

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.cpp, строка 114 · function

```
Null_Transform::Null_Transform(Device * Dev,FString Name,bool bIsAsync_,bool bGeneratesData_)
```

AST · строки 114–121

```
115 Инициализирует — : BlobTransform(Name) , Dev(Dev) , bIsAsync(bIsAsync_) , bGeneratesData(bGeneratesData_)
120 Вызывает verify(Dev)
```

<a id="sym-824045"></a>

## Null_Transform::TargetDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.cpp, строка 123 · function

```
Device * Null_Transform::TargetDevice(size_t index) const
```

AST · строки 123–126

```
125 Возвращает Dev
```

<a id="sym-824046"></a>

## Null_Transform::IsAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.cpp, строка 128 · function

```
bool Null_Transform::IsAsync() const
```

AST · строки 128–131

```
130 Возвращает bIsAsync
```

<a id="sym-824047"></a>

## Null_Transform::GeneratesData

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.cpp, строка 133 · function

```
bool Null_Transform::GeneratesData() const
```

AST · строки 133–136

```
135 Возвращает bGeneratesData
```

<a id="sym-824048"></a>

## Null_Transform::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.cpp, строка 138 · function

```
AsyncTransformResultPtr Null_Transform::Exec(const TransformArgs & Args)
```

AST · строки 138–141

```
140 Возвращает cti::make_ready_continuable(std::make_shared<TransformResult>())
```

<a id="sym-824049"></a>

## Null_Transform::DuplicateInstance

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.cpp, строка 143 · function

```
std::shared_ptr<BlobTransform> Null_Transform::DuplicateInstance(FString TransformName)
```

AST · строки 143–146

```
145 Возвращает std::make_shared<Null_Transform>(Dev, TransformName)
```

<a id="sym-824050"></a>

## Null_Transform::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.cpp, строка 148 · function

```
AsyncBufferResultPtr Null_Transform::Bind(BlobPtr BlobObj,const ResourceBindInfo & BindInfo)
```

AST · строки 148–151

```
150 Возвращает cti::make_ready_continuable<BufferResultPtr>(std::make_shared<BufferResult>())
```

<a id="sym-824051"></a>

## Null_Transform::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.cpp, строка 153 · function

```
AsyncBufferResultPtr Null_Transform::Unbind(BlobPtr BlobObj,const ResourceBindInfo & BindInfo)
```

AST · строки 153–156

```
155 Возвращает cti::make_ready_continuable<BufferResultPtr>(std::make_shared<BufferResult>())
```

<a id="sym-824052"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 19 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBlobTransform,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-824053"></a>

## BlobTransform::BlobTransform

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 91 · prototype

```
UE_API BlobTransform::BlobTransform(FString Name)
```

[Разбор связанной реализации](symbols-0825.md#sym-824028)

<a id="sym-824054"></a>

## BlobTransform::~BlobTransform

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 92 · prototype

```
UE_API BlobTransform::~BlobTransform()
```

[Разбор связанной реализации](symbols-0825.md#sym-824029)

<a id="sym-824055"></a>

## BlobTransform::NumTargetDevices

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 94 · function

```
size_t BlobTransform::NumTargetDevices() const
```

AST · строки 94–94

```
94 Возвращает 1
```

<a id="sym-824056"></a>

## BlobTransform::TargetDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 95 · prototype

```
Device * BlobTransform::TargetDevice(size_t Index) const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-824057"></a>

## BlobTransform::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 96 · prototype

```
AsyncTransformResultPtr BlobTransform::Exec(const TransformArgs & Args)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-824058"></a>

## BlobTransform::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 97 · prototype

```
UE_API CHashPtr BlobTransform::Hash() const
```

[Разбор связанной реализации](symbols-0825.md#sym-824035)

<a id="sym-824059"></a>

## BlobTransform::DuplicateInstance

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 98 · function

```
std::shared_ptr<BlobTransform> BlobTransform::DuplicateInstance(FString TransformName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 98–98

```
98 Возвращает nullptr
```

<a id="sym-824060"></a>

## BlobTransform::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 103 · prototype

```
UE_API AsyncBufferResultPtr BlobTransform::Bind(BlobPtr BlobObj,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0825.md#sym-824030)

<a id="sym-824061"></a>

## BlobTransform::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 104 · prototype

```
UE_API AsyncBufferResultPtr BlobTransform::Unbind(BlobPtr BlobObj,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0825.md#sym-824034)

<a id="sym-824062"></a>

## BlobTransform::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 106 · function

```
void BlobTransform::Bind(int32 InValue,const ResourceBindInfo & BindInfo)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-824063"></a>

## BlobTransform::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 107 · function

```
void BlobTransform::Bind(float InValue,const ResourceBindInfo & BindInfo)
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-824064"></a>

## BlobTransform::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 108 · function

```
void BlobTransform::Bind(const FLinearColor & InValue,const ResourceBindInfo & BindInfo)
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-824065"></a>

## BlobTransform::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 109 · function

```
void BlobTransform::Bind(const FIntVector4 & InValue,const ResourceBindInfo & BindInfo)
```

AST · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-824066"></a>

## BlobTransform::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 110 · function

```
void BlobTransform::Bind(const FMatrix & InValue,const ResourceBindInfo & BindInfo)
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-824067"></a>

## BlobTransform::BindStruct

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 111 · function

```
void BlobTransform::BindStruct(const char * ValueAddress,size_t StructSize,const ResourceBindInfo & BindInfo)
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-824068"></a>

## BlobTransform::BindScalarArray

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 112 · function

```
void BlobTransform::BindScalarArray(const char * StartingAddress,size_t TypeSize,size_t ArraySize,const ResourceBindInfo & BindInfo)
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-824069"></a>

## BlobTransform::BindScalarArray

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 115 · function

```
void BlobTransform::BindScalarArray(const TArray<Type> & InValue,const ResourceBindInfo & BindInfo)
```

AST · строки 115–119

```
117 Объявляет — const char* valueAddress = reinterpret_cast<const char*>(&InValue[0]);
118 Вызывает BindScalarArray(valueAddress, sizeof(Type), InValue.Num(), BindInfo)
```

<a id="sym-824070"></a>

## BlobTransform::BindStruct

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 122 · function

```
void BlobTransform::BindStruct(const StructType & InValue,const ResourceBindInfo & BindInfo)
```

AST · строки 122–126

```
124 Объявляет — const char* valueAddress = reinterpret_cast<const char*>(&InValue);
125 Вызывает BindStruct(valueAddress, sizeof(StructType), BindInfo)
```

<a id="sym-824071"></a>

## BlobTransform::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 127 · prototype

```
UE_API void BlobTransform::Bind(const Vector3 & InValue,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0825.md#sym-824038)

<a id="sym-824072"></a>

## BlobTransform::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 128 · prototype

```
UE_API void BlobTransform::Bind(const Vector4 & InValue,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0825.md#sym-824040)

<a id="sym-824073"></a>

## BlobTransform::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 129 · prototype

```
UE_API void BlobTransform::Bind(const Tangent & InValue,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0825.md#sym-824042)

<a id="sym-824074"></a>

## BlobTransform::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 130 · function

```
void BlobTransform::Bind(const FString & InValue,const ResourceBindInfo & BindInfo)
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-824075"></a>

## BlobTransform::GeneratesData

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 132 · prototype

```
UE_API bool BlobTransform::GeneratesData() const
```

[Разбор связанной реализации](symbols-0825.md#sym-824031)

<a id="sym-824076"></a>

## BlobTransform::CanHandleTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 133 · prototype

```
UE_API bool BlobTransform::CanHandleTiles() const
```

[Разбор связанной реализации](symbols-0825.md#sym-824032)

<a id="sym-824077"></a>

## BlobTransform::PrepareResources

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 135 · prototype

```
UE_API AsyncPrepareResult BlobTransform::PrepareResources(const TransformArgs & Args)
```

[Разбор связанной реализации](symbols-0825.md#sym-824033)

<a id="sym-824078"></a>

## BlobTransform::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 139 · function

```
void BlobTransform::Unbind(int32 InValue,const ResourceBindInfo & BindInfo)
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-824079"></a>

## BlobTransform::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 140 · function

```
void BlobTransform::Unbind(float InValue,const ResourceBindInfo & BindInfo)
```

AST · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-824080"></a>

## BlobTransform::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 141 · function

```
void BlobTransform::Unbind(const FLinearColor & InValue,const ResourceBindInfo & BindInfo)
```

AST · строки 141–141

```
141 Пустое тело функции.
```

<a id="sym-824081"></a>

## BlobTransform::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 142 · function

```
void BlobTransform::Unbind(const FIntVector4 & InValue,const ResourceBindInfo & BindInfo)
```

AST · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-824082"></a>

## BlobTransform::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 143 · function

```
void BlobTransform::Unbind(const FMatrix & InValue,const ResourceBindInfo & BindInfo)
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-824083"></a>

## BlobTransform::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 144 · prototype

```
UE_API void BlobTransform::Unbind(const Vector3 & InValue,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0825.md#sym-824039)

<a id="sym-824084"></a>

## BlobTransform::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 145 · prototype

```
UE_API void BlobTransform::Unbind(const Vector4 & InValue,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0825.md#sym-824041)

<a id="sym-824085"></a>

## BlobTransform::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 146 · prototype

```
UE_API void BlobTransform::Unbind(const Tangent & InValue,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0825.md#sym-824043)

<a id="sym-824086"></a>

## BlobTransform::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 147 · function

```
void BlobTransform::Unbind(const FString & InValue,const ResourceBindInfo & BindInfo)
```

AST · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-824087"></a>

## BlobTransform::ExecutionThread

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 149 · prototype

```
UE_API ENamedThreads::Type BlobTransform::ExecutionThread() const
```

[Разбор связанной реализации](symbols-0825.md#sym-824036)

<a id="sym-824088"></a>

## BlobTransform::IsAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 150 · prototype

```
UE_API bool BlobTransform::IsAsync() const
```

[Разбор связанной реализации](symbols-0825.md#sym-824037)

<a id="sym-824089"></a>

## BlobTransform::GetName

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 151 · function

```
FString BlobTransform::GetName() const
```

AST · строки 151–151

```
151 Возвращает Name
```

<a id="sym-824090"></a>

## BlobTransform::GetErrorOwner

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 157 · function

```
UObject * BlobTransform::GetErrorOwner() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 157–157

```
157 Возвращает nullptr
```

<a id="sym-824091"></a>

## Null_Transform::Null_Transform

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 177 · prototype

```
UE_API Null_Transform::Null_Transform(Device * Dev,FString Name,bool bIsAsync_=false,bool bGeneratesData_=false)
```

[Разбор связанной реализации](symbols-0825.md#sym-824044)

<a id="sym-824092"></a>

## Null_Transform::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 178 · prototype

```
UE_API AsyncBufferResultPtr Null_Transform::Bind(BlobPtr InValue,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0825.md#sym-824050)

<a id="sym-824093"></a>

## Null_Transform::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 179 · prototype

```
UE_API AsyncBufferResultPtr Null_Transform::Unbind(BlobPtr BlobObj,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0825.md#sym-824051)

<a id="sym-824094"></a>

## Null_Transform::IsAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 180 · prototype

```
UE_API bool Null_Transform::IsAsync() const
```

[Разбор связанной реализации](symbols-0825.md#sym-824046)

<a id="sym-824095"></a>

## Null_Transform::GeneratesData

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 181 · prototype

```
UE_API bool Null_Transform::GeneratesData() const
```

[Разбор связанной реализации](symbols-0825.md#sym-824047)

<a id="sym-824096"></a>

## Null_Transform::TargetDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 182 · prototype

```
UE_API Device * Null_Transform::TargetDevice(size_t Index) const
```

[Разбор связанной реализации](symbols-0825.md#sym-824045)

<a id="sym-824097"></a>

## Null_Transform::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 183 · prototype

```
UE_API AsyncTransformResultPtr Null_Transform::Exec(const TransformArgs & Args)
```

[Разбор связанной реализации](symbols-0825.md#sym-824048)

<a id="sym-824098"></a>

## Null_Transform::DuplicateInstance

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/BlobTransform.h, строка 184 · prototype

```
UE_API std::shared_ptr<BlobTransform> Null_Transform::DuplicateInstance(FString TransformName)
```

[Разбор связанной реализации](symbols-0825.md#sym-824049)

<a id="sym-824099"></a>

## Job_ArrayGrid::Job_ArrayGrid

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ArrayGrid.cpp, строка 27 · function

```
Job_ArrayGrid::Job_ArrayGrid(UMixInterface * InMix,int32 TargetId,TArray<TiledBlobPtr> InInputs,int32 InNumRows,int32 InNumCols,uint32 InMaxColWidth,uint32 InMaxRowHeight,BufferDescriptor & InDesiredOutputDesc_,TiledBlob_PromisePtr InTiledInput)
```

AST · строки 27–40

```
30 Инициализирует — : Job(InMix, TargetId, std::make_shared<Null_Transform>(Device_FX::Get(), TEXT("T_ArrayGrid"), true, true)) , Inputs(InInputs) , NumRows(InNumRows) , NumCols(InNumCols) , MaxColWidth(InMaxColWidth) , MaxRowHeight(InMaxRowHeight) , InDesiredOutputDesc(InDesiredOutputDesc_) , TiledInput(InTiledInput)
39 Записывает в Name значение TEXT("T_ArrayGrid")
```

<a id="sym-824100"></a>

## Job_ArrayGrid::GetTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ArrayGrid.cpp, строка 42 · function

```
BlobPtrTiles Job_ArrayGrid::GetTiles(TArray<TiledBlobPtr> & Inputs,int32 InNumRows,int32 InNumCols,int32 NumRows,int32 NumCols,uint32 * OutMaxRowHeight=nullptr,uint32 * OutMaxColWidth=nullptr,uint32 * OutWidth=nullptr,uint32 * OutHeight=nullptr,bool * bIsWellDefinedOut=nullptr,CHashPtrVec * OutHashes=nullptr)
```

AST · строки 42–116

```
47 Объявляет — BlobPtrTiles ResultTiles(InNumRows * NumRows, InNumCols * NumCols);
48 Объявляет — CHashPtrVec InputHashes(NumRows * NumCols);
49 Объявляет — bool bIsWellDefined = true;
50 Объявляет — uint32 MaxRowHeight = 0;
51 Объявляет — uint32 MaxColWidth = 0;
52 Объявляет — uint32 Width = 0;
53 Объявляет — uint32 Height = 0;
54 Объявляет — size_t HashIndex = 0;
57 Цикл — for (int32 ArrRowIter = 0; ArrRowIter < NumRows; ArrRowIter++)
59   Объявляет — int32 RowIndex = ArrRowIter * InNumCols;
60   Объявляет — uint32 RowWidth = 0;
61   Цикл — for (int32 ArrColIter = 0; ArrColIter < NumCols; ArrColIter++)
63     Объявляет — int32 TileIndex = ArrRowIter * NumCols + ArrColIter;
64     Вызывает check(TileIndex < Inputs.Num())
65     Объявляет — TiledBlobPtr Input = Inputs[TileIndex];
66     Объявляет — int32 ColIndex = ArrColIter * InNumCols;
68     Записывает в MaxRowHeight значение std::max(MaxRowHeight, Input->GetHeight())
69     Записывает в MaxColWidth значение std::max(MaxColWidth, Input->GetWidth())
70     Обновляет RowWidth операцией += с Input->GetWidth()
72     Вызывает check(HashIndex < InputHashes.size())
73     Вызывает check(Input->Hash())
74     Записывает в InputHashes[HashIndex++] значение Input->Hash()
76     Обновляет bIsWellDefined операцией &= с Input->IsWellDefined()
81     Цикл — for (int32 RowId = 0; RowId < InNumRows; RowId++)
83       Объявляет — int32 InputRowId = std::min<int32>(RowId, (int32)Input->Rows() - 1);
84       Цикл — for (int32 ColId = 0; ColId < InNumCols; ColId++)
86         Объявляет — int32 InputColId = std::min<int32>(ColId, (int32)Input->Cols() - 1);
87         Объявляет — BlobPtr Tile = Input->GetTile(InputRowId, InputColId);
88         Записывает в ResultTiles[RowIndex + RowId][ColIndex + ColId] значение Tile
90         Если (Tile)
91           Обновляет bIsWellDefined операцией &= с Tile->IsWellDefined()
92         Иначе
93           Записывает в bIsWellDefined значение false
98   Записывает в Width значение std::max(Width, RowWidth)
99   Обновляет Height операцией += с MaxRowHeight
102 Если (OutWidth)
103   Записывает в *OutWidth значение Width
104 Если (OutHeight)
105   Записывает в *OutHeight значение Height
106 Если (OutMaxRowHeight)
107   Записывает в *OutMaxRowHeight значение MaxRowHeight
108 Если (OutMaxColWidth)
109   Записывает в *OutMaxColWidth значение MaxColWidth
110 Если (bIsWellDefinedOut)
111   Записывает в *bIsWellDefinedOut значение bIsWellDefined
112 Если (OutHashes)
113   Записывает в *OutHashes значение std::move(InputHashes)
115 Возвращает ResultTiles
```

<a id="sym-824101"></a>

## Job_ArrayGrid::PrepareTargets

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ArrayGrid.cpp, строка 119 · function

```
AsyncPrepareResult Job_ArrayGrid::PrepareTargets(JobBatch * Batch)
```

AST · строки 119–148

```
121 Объявляет — int32 InNumRows = Inputs[0]->Rows();
122 Объявляет — int32 InNumCols = Inputs[0]->Cols();
123 Объявляет — uint32 Width = 0, Height = 0;
124 Объявляет — BlobPtrTiles ResultTiles = GetTiles(Inputs, InNumRows, InNumCols, NumRows, NumCols, &MaxRowHeight, &MaxColWidth, &Width, &Height);
127 Объявляет — const BufferDescriptor& InputDesc = Inputs[0]->GetDescriptor();
128 Объявляет — BufferDescriptor DesiredOutputDesc = BufferDescriptor::Combine(InputDesc, InDesiredOutputDesc);
130 Если (DesiredOutputDesc.IsLateBound())
131   Записывает в DesiredOutputDesc.Format значение InputDesc.Format
133 Записывает в DesiredOutputDesc.Width значение Width
134 Записывает в DesiredOutputDesc.Height значение Height
136 Объявляет — TiledBlobPtr CombinedResultTiled = TiledBlob::InitFromTiles(DesiredOutputDesc, ResultTiles);
138 Если (ResultOrg)
139   Вызывает ResultOrg->ResolveLateBound(DesiredOutputDesc, true)
141 Если (Result && Result.get().get() != ResultOrg.get())
142   Вызывает Result->ResolveLateBound(DesiredOutputDesc, true)
144 Объявляет — std::shared_ptr<CombineTiledBlob_Transform> CombinedTiledBlobMat = std::make_shared<CombineTiledBlob_Transform>(Name, CombinedResultTiled);
145 Записывает в Job::Transform значение CombinedTiledBlobMat
147 Возвращает Job::PrepareTargets(Batch)
```

<a id="sym-824102"></a>

## T_ArrayGrid::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ArrayGrid.cpp, строка 152 · function

```
TiledBlobPtr T_ArrayGrid::Create(MixUpdateCyclePtr Cycle,BufferDescriptor & InDesiredOutputDesc,TArray<TiledBlobPtr> Inputs,int32 NumRows,int32 NumCols,FLinearColor BackgroundColor,int32 TargetId)
```

AST · строки 152–217

```
155 Вызывает check(!Inputs.IsEmpty())
157 Объявляет — int32 InNumRows = Cycle->GetMix()->GetNumXTiles();
158 Объявляет — int32 InNumCols = Cycle->GetMix()->GetNumYTiles();
160 Объявляет — CHashPtrVec InputHashes(Inputs.Num());
161 Объявляет — bool bIsWellDefined = true;
162 Объявляет — uint32 MaxRowHeight = 0;
163 Объявляет — uint32 MaxColWidth = 0;
164 Объявляет — uint32 Width = 0;
165 Объявляет — uint32 Height = 0;
167 Объявляет — BlobPtrTiles ResultTiles = Job_ArrayGrid::GetTiles(Inputs, InNumRows, InNumCols, NumRows, NumCols, &MaxColWidth, &MaxRowHeight, &Width, &Height, &bIsWellDefined, &InputHashes);
170 Объявляет — TiledBlobPtr FinalResult;
172 Объявляет — CombineSettings Settings { .bFixed = false, .bMaintainAspectRatio = true, .BackgroundColor = BackgroundColor };
179 Объявляет — BufferDescriptor InputDesc = Inputs[0]->GetDescriptor();
180 Записывает в InputDesc.Width значение Width
181 Записывает в InputDesc.Height значение Height
183 Объявляет — BufferDescriptor DesiredOutputDesc = BufferDescriptor::CombineWithPreference(&InputDesc, &InDesiredOutputDesc, nullptr);
186 Если (!bIsWellDefined)
188   Объявляет — CHashPtr Hash = CHash::ConstructFromSources(InputHashes);
189   Объявляет — BufferDescriptor Desc = InDesiredOutputDesc;
190   Записывает в Desc.Format значение BufferFormat::LateBound
191   Записывает в Desc.Width значение Desc.Height = 0
192   Объявляет — TiledBlob_PromisePtr CombinedResultTiled = std::make_shared<TiledBlob_Promise>(Desc, InNumRows * NumRows, InNumCols * NumCols, Hash);
193   Объявляет — JobUPtr JobObj = std::make_unique<Job_ArrayGrid>(Cycle->GetMix(), TargetId, Inputs, NumRows, NumCols, MaxColWidth, MaxRowHeight, InDesiredOutputDesc, CombinedResultTiled);
195   Цикл — for (int32 InputIndex = 0; InputIndex < Inputs.Num(); InputIndex++)
196     Вызывает JobObj->AddArg(WithUnbounded(ARG_BLOB(Inputs[InputIndex], "Input")))
198   Объявляет — TiledBlobPtr CombinedResult = T_CombineTiledBlob::Create(Cycle, InputDesc, TargetId, CombinedResultTiled, std::move(JobObj), nullptr);
199   Объявляет — TiledBlobPtr CombinedResultOne = CombinedResult;
201   Если (InDesiredOutputDesc.Width != 0 || InDesiredOutputDesc.Height != 0)
202     Записывает в CombinedResultOne значение T_CombineTiledBlob::Create(Cycle, DesiredOutputDesc, TargetId, CombinedResult, nullptr, &Settings)
204   Записывает в FinalResult значение T_SplitToTiles::Create(Cycle, TargetId, CombinedResultOne)
206 Иначе
209   Объявляет — TiledBlobPtr CombinedResultTiled = TiledBlob::InitFromTiles(InputDesc, ResultTiles);
210   Объявляет — TiledBlobPtr CombinedResultOne = T_CombineTiledBlob::Create(Cycle, DesiredOutputDesc, TargetId, CombinedResultTiled, nullptr, &Settings);
212   Если (DesiredOutputDesc.Width > 1 && DesiredOutputDesc.Height > 1)
213     Записывает в FinalResult значение T_SplitToTiles::Create(Cycle, TargetId, CombinedResultOne)
216 Возвращает FinalResult
```

<a id="sym-824103"></a>

## T_ArrayGrid::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ArrayGrid.h, строка 18 · prototype

```
UE_API TiledBlobPtr T_ArrayGrid::Create(MixUpdateCyclePtr Cycle,BufferDescriptor & DesiredOutputDesc,TArray<TiledBlobPtr> Inputs,int32 NumRows,int32 NumCols,FLinearColor BackgroundColor,int32 TargetId=0)
```

[Разбор связанной реализации](symbols-0825.md#sym-824102)

<a id="sym-824104"></a>

## T_Blend::T_Blend

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.cpp, строка 23 · function

```
T_Blend::T_Blend()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-824105"></a>

## T_Blend::~T_Blend

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.cpp, строка 27 · function

```
T_Blend::~T_Blend()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-824106"></a>

## T_Blend::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.cpp, строка 31 · function

```
TiledBlobPtr T_Blend::Create(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,int InTargetId,EBlendModes::Type InBlendMode,const FBlendSettings * InBlendSettings)
```

AST · строки 31–63

```
33 Выбор ветви — switch(InBlendMode)
35   Ветка EBlendModes::Normal
36     Возвращает CreateNormal(InCycle, DesiredDesc, InTargetId, InBlendSettings)
37   Ветка EBlendModes::Add
38     Возвращает CreateAdd(InCycle, DesiredDesc, InTargetId, InBlendSettings)
39   Ветка EBlendModes::Subtract
40     Возвращает CreateSubtract(InCycle, DesiredDesc, InTargetId, InBlendSettings)
41   Ветка EBlendModes::Multiply
42     Возвращает CreateMultiply(InCycle, DesiredDesc, InTargetId, InBlendSettings)
43   Ветка EBlendModes::Divide
44     Возвращает CreateDivide(InCycle, DesiredDesc, InTargetId, InBlendSettings)
45   Ветка EBlendModes::Difference
46     Возвращает CreateDifference(InCycle, DesiredDesc, InTargetId, InBlendSettings)
47   Ветка EBlendModes::Max
48     Возвращает CreateMax(InCycle, DesiredDesc, InTargetId, InBlendSettings)
49   Ветка EBlendModes::Min
50     Возвращает CreateMin(InCycle, DesiredDesc, InTargetId, InBlendSettings)
51   Ветка EBlendModes::Step
52     Возвращает CreateStep(InCycle, DesiredDesc, InTargetId, InBlendSettings)
53   Ветка EBlendModes::Overlay
54     Возвращает CreateOverlay(InCycle, DesiredDesc, InTargetId, InBlendSettings)
58   Ветка default
60     Вызывает checkNoEntry()
61     Возвращает TextureHelper::GetBlack()
```

<a id="sym-824107"></a>

## CreateGenericBlend

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.cpp, строка 66 · function

```
TiledBlobPtr CreateGenericBlend(MixUpdateCyclePtr InCycle,int32 InTargetId,BufferDescriptor DesiredDesc,FString InTransformName,const T_Blend::FBlendSettings * InBlendSettings)
```

AST · строки 66–112

```
68 Объявляет — FSH_BlendBase::FPermutationDomain PermutationVector;
69 Вызывает PermutationVector.Set<FSH_BlendBase::FIgnoreAlpha>(InBlendSettings->bIgnoreAlpha)
70 Вызывает PermutationVector.Set<FSH_BlendBase::FClamp>(InBlendSettings->bClamp)
72 Объявляет — const RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_Type>(InTransformName, PermutationVector);
73 Вызывает check(RenderMaterial)
75 Объявляет — TiledBlobPtr BackgroundTexture = InBlendSettings->BackgroundTexture;
76 Объявляет — TiledBlobPtr ForegroundTexture = InBlendSettings->ForegroundTexture;
77 Объявляет — TiledBlobPtr MaskTexture = InBlendSettings->Mask;
79 Если (!BackgroundTexture)
81   Записывает в BackgroundTexture значение TextureHelper::GetBlack()
84 Если (!ForegroundTexture)
86   Записывает в ForegroundTexture значение TextureHelper::GetBlack()
89 Если (!MaskTexture)
91   Записывает в MaskTexture значение TextureHelper::GetWhite()
94 Объявляет — JobUPtr JobPtr = std::make_unique<Job>(InCycle->GetMix(), InTargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
96 Вызывает JobPtr ->AddArg(ARG_BLOB(BackgroundTexture, "BackgroundTexture")) ->AddArg(ARG_BLOB(ForegroundTexture, "ForegroundTexture")) ->AddArg(ARG_BLOB(MaskTexture, "MaskTexture")) ->AddArg(ARG_FLOAT(InBlendSettings->Opacity, "Opacity")) ->AddArg(WithUnbounded(ARG_BOOL(InBlendSettings->bIgnoreAlpha, "IgnoreAlpha"))) ->AddArg(WithUnbounded(ARG_BOOL(InBlendSettings->bClamp, "Clamp")))
105 Объявляет — const FString Name = FString::Printf(TEXT("[%llu] - Blend - %s"), InCycle->GetBatch()->GetBatchId(), *InTransformName);
107 Объявляет — TiledBlobPtr Result = JobPtr->InitResult(Name, &DesiredDesc);
109 Вызывает InCycle->AddJob(InTargetId, std::move(JobPtr))
111 Возвращает Result
```

<a id="sym-824108"></a>

## T_Blend::CreateNormal

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.cpp, строка 114 · function

```
TiledBlobPtr T_Blend::CreateNormal(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,int InTargetId,const FBlendSettings * InBlendSettings)
```

AST · строки 114–117

```
116 Возвращает CreateGenericBlend<FSH_BlendNormal>(InCycle, InTargetId, DesiredDesc, "T_BlendNormal", InBlendSettings)
```

<a id="sym-824109"></a>

## T_Blend::CreateAdd

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.cpp, строка 119 · function

```
TiledBlobPtr T_Blend::CreateAdd(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,int InTargetId,const FBlendSettings * InBlendSettings)
```

AST · строки 119–122

```
121 Возвращает CreateGenericBlend<FSH_BlendAdd>(InCycle, InTargetId, DesiredDesc, "T_BlendAdd", InBlendSettings)
```

<a id="sym-824110"></a>

## T_Blend::CreateSubtract

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.cpp, строка 124 · function

```
TiledBlobPtr T_Blend::CreateSubtract(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,int InTargetId,const FBlendSettings * InBlendSettings)
```

AST · строки 124–127

```
126 Возвращает CreateGenericBlend<FSH_BlendSubtract>(InCycle, InTargetId, DesiredDesc, "T_BlendSubtract", InBlendSettings)
```

<a id="sym-824111"></a>

## T_Blend::CreateMultiply

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.cpp, строка 129 · function

```
TiledBlobPtr T_Blend::CreateMultiply(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,int InTargetId,const FBlendSettings * InBlendSettings)
```

AST · строки 129–132

```
131 Возвращает CreateGenericBlend<FSH_BlendMultiply>(InCycle, InTargetId, DesiredDesc, "T_BlendMultiply", InBlendSettings)
```

<a id="sym-824112"></a>

## T_Blend::CreateDivide

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.cpp, строка 134 · function

```
TiledBlobPtr T_Blend::CreateDivide(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,int InTargetId,const FBlendSettings * InBlendSettings)
```

AST · строки 134–137

```
136 Возвращает CreateGenericBlend<FSH_BlendDivide>(InCycle, InTargetId, DesiredDesc, "T_BlendDivide", InBlendSettings)
```

<a id="sym-824113"></a>

## T_Blend::CreateDifference

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.cpp, строка 139 · function

```
TiledBlobPtr T_Blend::CreateDifference(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,int InTargetId,const FBlendSettings * InBlendSettings)
```

AST · строки 139–142

```
141 Возвращает CreateGenericBlend<FSH_BlendDifference>(InCycle, InTargetId, DesiredDesc, "T_BlendDifference", InBlendSettings)
```

<a id="sym-824114"></a>

## T_Blend::CreateMax

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.cpp, строка 144 · function

```
TiledBlobPtr T_Blend::CreateMax(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,int InTargetId,const FBlendSettings * InBlendSettings)
```

AST · строки 144–147

```
146 Возвращает CreateGenericBlend<FSH_BlendMax>(InCycle, InTargetId, DesiredDesc, "T_BlendMax", InBlendSettings)
```

<a id="sym-824115"></a>

## T_Blend::CreateMin

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.cpp, строка 149 · function

```
TiledBlobPtr T_Blend::CreateMin(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,int InTargetId,const FBlendSettings * InBlendSettings)
```

AST · строки 149–152

```
151 Возвращает CreateGenericBlend<FSH_BlendMin>(InCycle, InTargetId, DesiredDesc, "T_BlendMin", InBlendSettings)
```

<a id="sym-824116"></a>

## T_Blend::CreateStep

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.cpp, строка 154 · function

```
TiledBlobPtr T_Blend::CreateStep(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,int InTargetId,const FBlendSettings * InBlendSettings)
```

AST · строки 154–157

```
156 Возвращает CreateGenericBlend<FSH_BlendStep>(InCycle, InTargetId, DesiredDesc, "T_BlendStep", InBlendSettings)
```

<a id="sym-824117"></a>

## T_Blend::CreateOverlay

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.cpp, строка 159 · function

```
TiledBlobPtr T_Blend::CreateOverlay(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,int InTargetId,const FBlendSettings * InBlendSettings)
```

AST · строки 159–162

```
161 Возвращает CreateGenericBlend<FSH_BlendOverlay>(InCycle, InTargetId, DesiredDesc, "T_BlendOverlay", InBlendSettings)
```

<a id="sym-824118"></a>

## T_Blend::CreateDistort

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.cpp, строка 164 · function

```
TiledBlobPtr T_Blend::CreateDistort(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,int InTargetId,const FBlendSettings * InBlendSettings)
```

AST · строки 164–167

```
166 Возвращает CreateGenericBlend<FSH_BlendDistort>(InCycle, InTargetId, DesiredDesc, "T_BlendDistort", InBlendSettings)
```

<a id="sym-824119"></a>

## FSH_BlendBase::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 21 · prototype

```
FSH_BlendBase::SHADER_USE_PARAMETER_STRUCT(FSH_BlendBase,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824120"></a>

## FSH_BlendBase::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 35 · function

```
bool FSH_BlendBase::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 35–38

```
37 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824121"></a>

## FSH_BlendBase::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 40 · function

```
void FSH_BlendBase::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParams,FShaderCompilerEnvironment & InEnv)
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-824122"></a>

## FSH_BlendNormal::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 51 · prototype

```
FSH_BlendNormal::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_BlendNormal,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824123"></a>

## FSH_BlendNormal::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 52 · prototype

```
FSH_BlendNormal::SHADER_USE_PARAMETER_STRUCT(FSH_BlendNormal,FSH_BlendBase)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824124"></a>

## FSH_BlendAdd::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 61 · prototype

```
FSH_BlendAdd::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_BlendAdd,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824125"></a>

## FSH_BlendAdd::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 62 · prototype

```
FSH_BlendAdd::SHADER_USE_PARAMETER_STRUCT(FSH_BlendAdd,FSH_BlendBase)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824126"></a>

## FSH_BlendSubtract::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 71 · prototype

```
FSH_BlendSubtract::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_BlendSubtract,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824127"></a>

## FSH_BlendSubtract::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 72 · prototype

```
FSH_BlendSubtract::SHADER_USE_PARAMETER_STRUCT(FSH_BlendSubtract,FSH_BlendBase)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824128"></a>

## FSH_BlendMultiply::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 81 · prototype

```
FSH_BlendMultiply::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_BlendMultiply,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824129"></a>

## FSH_BlendMultiply::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 82 · prototype

```
FSH_BlendMultiply::SHADER_USE_PARAMETER_STRUCT(FSH_BlendMultiply,FSH_BlendBase)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824130"></a>

## FSH_BlendDivide::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 91 · prototype

```
FSH_BlendDivide::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_BlendDivide,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824131"></a>

## FSH_BlendDivide::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 92 · prototype

```
FSH_BlendDivide::SHADER_USE_PARAMETER_STRUCT(FSH_BlendDivide,FSH_BlendBase)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824132"></a>

## FSH_BlendDifference::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 100 · prototype

```
FSH_BlendDifference::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_BlendDifference,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824133"></a>

## FSH_BlendDifference::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 101 · prototype

```
FSH_BlendDifference::SHADER_USE_PARAMETER_STRUCT(FSH_BlendDifference,FSH_BlendBase)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824134"></a>

## FSH_BlendMax::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 110 · prototype

```
FSH_BlendMax::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_BlendMax,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824135"></a>

## FSH_BlendMax::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 111 · prototype

```
FSH_BlendMax::SHADER_USE_PARAMETER_STRUCT(FSH_BlendMax,FSH_BlendBase)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824136"></a>

## FSH_BlendMin::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 120 · prototype

```
FSH_BlendMin::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_BlendMin,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824137"></a>

## FSH_BlendMin::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 121 · prototype

```
FSH_BlendMin::SHADER_USE_PARAMETER_STRUCT(FSH_BlendMin,FSH_BlendBase)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824138"></a>

## FSH_BlendStep::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 130 · prototype

```
FSH_BlendStep::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_BlendStep,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824139"></a>

## FSH_BlendStep::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 131 · prototype

```
FSH_BlendStep::SHADER_USE_PARAMETER_STRUCT(FSH_BlendStep,FSH_BlendBase)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824140"></a>

## FSH_BlendOverlay::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 140 · prototype

```
FSH_BlendOverlay::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_BlendOverlay,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824141"></a>

## FSH_BlendOverlay::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 141 · prototype

```
FSH_BlendOverlay::SHADER_USE_PARAMETER_STRUCT(FSH_BlendOverlay,FSH_BlendBase)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824142"></a>

## FSH_BlendDistort::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 150 · prototype

```
FSH_BlendDistort::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_BlendDistort,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824143"></a>

## FSH_BlendDistort::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 151 · prototype

```
FSH_BlendDistort::SHADER_USE_PARAMETER_STRUCT(FSH_BlendDistort,FSH_BlendBase)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824144"></a>

## T_Blend::T_Blend

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 159 · prototype

```
UE_API T_Blend::T_Blend()
```

[Разбор связанной реализации](symbols-0825.md#sym-824104)

<a id="sym-824145"></a>

## T_Blend::~T_Blend

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 160 · prototype

```
UE_API T_Blend::~T_Blend()
```

[Разбор связанной реализации](symbols-0825.md#sym-824105)

<a id="sym-824146"></a>

## T_Blend::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 175 · prototype

```
UE_API TiledBlobPtr T_Blend::Create(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,int InTargetId,EBlendModes::Type InBlendMode,const FBlendSettings * InBlendSettings)
```

[Разбор связанной реализации](symbols-0825.md#sym-824106)

<a id="sym-824147"></a>

## T_Blend::CreateNormal

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 176 · prototype

```
UE_API TiledBlobPtr T_Blend::CreateNormal(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,int InTargetId,const FBlendSettings * InBlendSettings)
```

[Разбор связанной реализации](symbols-0825.md#sym-824108)

<a id="sym-824148"></a>

## T_Blend::CreateAdd

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 177 · prototype

```
UE_API TiledBlobPtr T_Blend::CreateAdd(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,int InTargetId,const FBlendSettings * InBlendSettings)
```

[Разбор связанной реализации](symbols-0825.md#sym-824109)

<a id="sym-824149"></a>

## T_Blend::CreateSubtract

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 178 · prototype

```
UE_API TiledBlobPtr T_Blend::CreateSubtract(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,int InTargetId,const FBlendSettings * InBlendSettings)
```

[Разбор связанной реализации](symbols-0825.md#sym-824110)

<a id="sym-824150"></a>

## T_Blend::CreateMultiply

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 179 · prototype

```
UE_API TiledBlobPtr T_Blend::CreateMultiply(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,int InTargetId,const FBlendSettings * InBlendSettings)
```

[Разбор связанной реализации](symbols-0825.md#sym-824111)

<a id="sym-824151"></a>

## T_Blend::CreateDivide

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 180 · prototype

```
UE_API TiledBlobPtr T_Blend::CreateDivide(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,int InTargetId,const FBlendSettings * InBlendSettings)
```

[Разбор связанной реализации](symbols-0825.md#sym-824112)

<a id="sym-824152"></a>

## T_Blend::CreateDifference

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 181 · prototype

```
UE_API TiledBlobPtr T_Blend::CreateDifference(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,int InTargetId,const FBlendSettings * InBlendSettings)
```

[Разбор связанной реализации](symbols-0825.md#sym-824113)

<a id="sym-824153"></a>

## T_Blend::CreateMax

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 182 · prototype

```
UE_API TiledBlobPtr T_Blend::CreateMax(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,int InTargetId,const FBlendSettings * InBlendSettings)
```

[Разбор связанной реализации](symbols-0825.md#sym-824114)

<a id="sym-824154"></a>

## T_Blend::CreateMin

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 183 · prototype

```
UE_API TiledBlobPtr T_Blend::CreateMin(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,int InTargetId,const FBlendSettings * InBlendSettings)
```

[Разбор связанной реализации](symbols-0825.md#sym-824115)

<a id="sym-824155"></a>

## T_Blend::CreateStep

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 184 · prototype

```
UE_API TiledBlobPtr T_Blend::CreateStep(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,int InTargetId,const FBlendSettings * InBlendSettings)
```

[Разбор связанной реализации](symbols-0825.md#sym-824116)

<a id="sym-824156"></a>

## T_Blend::CreateOverlay

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 185 · prototype

```
UE_API TiledBlobPtr T_Blend::CreateOverlay(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,int InTargetId,const FBlendSettings * InBlendSettings)
```

[Разбор связанной реализации](symbols-0825.md#sym-824117)

<a id="sym-824157"></a>

## T_Blend::CreateDistort

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blend.h, строка 186 · prototype

```
UE_API TiledBlobPtr T_Blend::CreateDistort(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,int InTargetId,const FBlendSettings * InBlendSettings)
```

[Разбор связанной реализации](symbols-0825.md#sym-824118)

<a id="sym-824158"></a>

## T_Blur::T_Blur

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blur.cpp, строка 14 · function

```
T_Blur::T_Blur()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-824159"></a>

## T_Blur::~T_Blur

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blur.cpp, строка 18 · function

```
T_Blur::~T_Blur()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-824160"></a>

## T_Blur::CreateGaussian

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blur.cpp, строка 22 · function

```
TiledBlobPtr T_Blur::CreateGaussian(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,TiledBlobPtr SourceTexture,int32 InRadius,int InTargetId)
```

AST · строки 22–50

```
24 Если (SourceTexture)
26   Объявляет — RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_GaussianBlur>(TEXT("T_GaussianBlur"));
27   Вызывает check(RenderMaterial)
30   Объявляет — TiledBlobPtr CombinedBlob = T_CombineTiledBlob::Create(InCycle, SourceTexture->GetDescriptor(), InTargetId, SourceTexture);
32   Объявляет — FTileInfo TileInfo;
34   Объявляет — JobUPtr RenderJob = std::make_unique<Job>(InCycle->GetMix(), InTargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
35   Вызывает RenderJob ->AddArg(ARG_TILEINFO(TileInfo, "TileInfo")) ->AddArg(ARG_BLOB(CombinedBlob, "SourceTexture")) ->AddArg(ARG_INT(InRadius, "Radius"))
41   Объявляет — const FString Name = FString::Printf(TEXT("T_GaussianBlur.[%llu]"), InCycle->GetBatch()->GetBatchId());
43   Объявляет — TiledBlobPtr Result = RenderJob->InitResult(Name, &DesiredDesc);
44   Вызывает InCycle->AddJob(InTargetId, std::move(RenderJob))
46   Возвращает Result
49 Возвращает TextureHelper::GetBlack()
```

<a id="sym-824161"></a>

## T_Blur::CreateDirectional

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blur.cpp, строка 52 · function

```
TiledBlobPtr T_Blur::CreateDirectional(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,TiledBlobPtr SourceTexture,float InAngle,float InStrength,int InTargetId)
```

AST · строки 52–84

```
54 Если (SourceTexture)
56   Объявляет — RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_DirectionalBlur>(TEXT("T_DirectionalBlur"));
57   Вызывает check(RenderMaterial)
60   Объявляет — TiledBlobPtr CombinedBlob = T_CombineTiledBlob::Create(InCycle, SourceTexture->GetDescriptor(), InTargetId, SourceTexture);
62   Объявляет — FTileInfo TileInfo;
64   Объявляет — JobUPtr RenderJob = std::make_unique<Job>(InCycle->GetMix(), InTargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
65   Вызывает RenderJob ->AddArg(ARG_TILEINFO(TileInfo, "TileInfo")) ->AddArg(ARG_BLOB(CombinedBlob, "SourceTexture")) ->AddArg(ARG_FLOAT(InAngle, "Angle")) ->AddArg(ARG_FLOAT(InStrength, "Strength")) ->AddArg(ARG_FLOAT(50, "Steps")) ->AddArg(ARG_FLOAT(2, "Sigma")) ->AddArg(ARG_FLOAT(20, "StrengthMultiplier"))
75   Объявляет — const FString Name = FString::Printf(TEXT("T_DirectionalBlur.[%llu]"), InCycle->GetBatch()->GetBatchId());
77   Объявляет — TiledBlobPtr Result = RenderJob->InitResult(Name, &DesiredDesc);
78   Вызывает InCycle->AddJob(InTargetId, std::move(RenderJob))
80   Возвращает Result
83 Возвращает TextureHelper::GetBlack()
```

<a id="sym-824162"></a>

## T_Blur::CreateRadial

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blur.cpp, строка 86 · function

```
TiledBlobPtr T_Blur::CreateRadial(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,TiledBlobPtr SourceTexture,float InRadius,float InStrength,int InTargetId)
```

AST · строки 86–118

```
88 Если (SourceTexture)
90   Объявляет — RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_RadialBlur>(TEXT("T_RadialBlur"));
91   Вызывает check(RenderMaterial)
94   Объявляет — TiledBlobPtr CombinedBlob = T_CombineTiledBlob::Create(InCycle, SourceTexture->GetDescriptor(), InTargetId, SourceTexture);
96   Объявляет — FTileInfo TileInfo;
98   Объявляет — JobUPtr RenderJob = std::make_unique<Job>(InCycle->GetMix(), InTargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
99   Вызывает RenderJob ->AddArg(ARG_TILEINFO(TileInfo, "TileInfo")) ->AddArg(ARG_BLOB(CombinedBlob, "SourceTexture")) ->AddArg(ARG_INT(InRadius, "Radius")) ->AddArg(ARG_FLOAT(InStrength, "Strength")) ->AddArg(ARG_FLOAT(RadialBlurCenter.X, "CenterX")) ->AddArg(ARG_FLOAT(RadialBlurCenter.Y, "CenterY")) ->AddArg(ARG_FLOAT(50, "Samples"))
109   Объявляет — const FString Name = FString::Printf(TEXT("T_RadialBlur.[%llu]"), InCycle->GetBatch()->GetBatchId());
111   Объявляет — TiledBlobPtr Result = RenderJob->InitResult(Name, &DesiredDesc);
112   Вызывает InCycle->AddJob(InTargetId, std::move(RenderJob))
114   Возвращает Result
117 Возвращает TextureHelper::GetBlack()
```

<a id="sym-824163"></a>

## FSH_GaussianBlur::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blur.h, строка 20 · prototype

```
FSH_GaussianBlur::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_GaussianBlur,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824164"></a>

## FSH_GaussianBlur::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blur.h, строка 21 · prototype

```
FSH_GaussianBlur::SHADER_USE_PARAMETER_STRUCT(FSH_GaussianBlur,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824165"></a>

## FSH_GaussianBlur::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blur.h, строка 30 · function

```
bool FSH_GaussianBlur::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 30–33

```
32 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824166"></a>

## FSH_DirectionalBlur::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blur.h, строка 41 · prototype

```
FSH_DirectionalBlur::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_DirectionalBlur,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824167"></a>

## FSH_DirectionalBlur::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blur.h, строка 42 · prototype

```
FSH_DirectionalBlur::SHADER_USE_PARAMETER_STRUCT(FSH_DirectionalBlur,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824168"></a>

## FSH_DirectionalBlur::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blur.h, строка 55 · function

```
bool FSH_DirectionalBlur::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 55–58

```
57 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824169"></a>

## FSH_RadialBlur::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blur.h, строка 67 · prototype

```
FSH_RadialBlur::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_RadialBlur,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824170"></a>

## FSH_RadialBlur::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blur.h, строка 68 · prototype

```
FSH_RadialBlur::SHADER_USE_PARAMETER_STRUCT(FSH_RadialBlur,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824171"></a>

## FSH_RadialBlur::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blur.h, строка 81 · function

```
bool FSH_RadialBlur::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 81–84

```
83 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824172"></a>

## T_Blur::T_Blur

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blur.h, строка 96 · prototype

```
UE_API T_Blur::T_Blur()
```

[Разбор связанной реализации](symbols-0825.md#sym-824158)

<a id="sym-824173"></a>

## T_Blur::~T_Blur

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blur.h, строка 97 · prototype

```
UE_API T_Blur::~T_Blur()
```

[Разбор связанной реализации](symbols-0825.md#sym-824159)

<a id="sym-824174"></a>

## T_Blur::CreateGaussian

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blur.h, строка 102 · prototype

```
UE_API TiledBlobPtr T_Blur::CreateGaussian(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,TiledBlobPtr SourceTexture,int32 InRadius,int InTargetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824160)

Комментарий исходника

```

Static functions
```

<a id="sym-824175"></a>

## T_Blur::CreateDirectional

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blur.h, строка 103 · prototype

```
UE_API TiledBlobPtr T_Blur::CreateDirectional(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,TiledBlobPtr SourceTexture,float InAngle,float InStrength,int InTargetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824161)

<a id="sym-824176"></a>

## T_Blur::CreateRadial

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Blur.h, строка 104 · prototype

```
UE_API TiledBlobPtr T_Blur::CreateRadial(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,TiledBlobPtr SourceTexture,float InRadius,float InStrength,int InTargetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824162)

<a id="sym-824177"></a>

## T_Brightness::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Brightness.cpp, строка 13 · function

```
TiledBlobPtr T_Brightness::Create(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,TiledBlobPtr Source,float Brightness,float Contrast,int32 TargetId)
```

AST · строки 13–32

```
15 Объявляет — const RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_Brightness>(TEXT("T_Brightness"));
17 Вызывает check(RenderMaterial)
19 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(Cycle->GetMix(), TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
20 Вызывает RenderJob ->AddArg(ARG_BLOB(Source, "SourceTexture")) ->AddArg(ARG_FLOAT(Brightness, "Brightness")) ->AddArg(ARG_FLOAT(Contrast, "Contrast"))
26 Объявляет — FString Name = TEXT("Brightness");
28 Объявляет — TiledBlobPtr Result = RenderJob->InitResult(Name, &DesiredOutputDesc);
29 Вызывает Cycle->AddJob(TargetId, std::move(RenderJob))
31 Возвращает Result
```

<a id="sym-824178"></a>

## FSH_Brightness::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Brightness.h, строка 18 · prototype

```
FSH_Brightness::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_Brightness,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824179"></a>

## FSH_Brightness::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Brightness.h, строка 19 · prototype

```
FSH_Brightness::SHADER_USE_PARAMETER_STRUCT(FSH_Brightness,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824180"></a>

## FSH_Brightness::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Brightness.h, строка 29 · function

```
bool FSH_Brightness::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 29–32

```
31 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824181"></a>

## FSH_Brightness::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Brightness.h, строка 33 · function

```
void FSH_Brightness::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & params,FShaderCompilerEnvironment & env)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-824182"></a>

## T_Brightness::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Brightness.h, строка 42 · prototype

```
UE_API TiledBlobPtr T_Brightness::Create(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,TiledBlobPtr Source,float Brightness,float Contrast,int32 TargetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824177)

Комментарий исходника

```

Static functions
```

<a id="sym-824183"></a>

## FSH_ChannelSplitter::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Channel.h, строка 28 · prototype

```
FSH_ChannelSplitter::SHADER_USE_PARAMETER_STRUCT(FSH_ChannelSplitter,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824184"></a>

## FSH_ChannelSplitter::SHADER_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Channel.h, строка 31 · prototype

```
FParameters, FSH_ChannelSplitter::SHADER_PARAMETER_STRUCT(FStandardSamplerStates,SamplerStates)
```

[Одноимённые определения макроса](macros.md#macro-1788)

<a id="sym-824185"></a>

## FSH_ChannelSplitter_Red::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Channel.h, строка 45 · prototype

```
FSH_ChannelSplitter_Red::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_ChannelSplitter_Red,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824186"></a>

## FSH_ChannelSplitter_Red::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Channel.h, строка 46 · prototype

```
FSH_ChannelSplitter_Red::SHADER_USE_PARAMETER_STRUCT(FSH_ChannelSplitter_Red,FSH_ChannelSplitter)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824187"></a>

## FSH_ChannelSplitter_Green::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Channel.h, строка 55 · prototype

```
FSH_ChannelSplitter_Green::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_ChannelSplitter_Green,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824188"></a>

## FSH_ChannelSplitter_Green::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Channel.h, строка 56 · prototype

```
FSH_ChannelSplitter_Green::SHADER_USE_PARAMETER_STRUCT(FSH_ChannelSplitter_Green,FSH_ChannelSplitter)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824189"></a>

## FSH_ChannelSplitter_Blue::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Channel.h, строка 65 · prototype

```
FSH_ChannelSplitter_Blue::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_ChannelSplitter_Blue,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824190"></a>

## FSH_ChannelSplitter_Blue::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Channel.h, строка 66 · prototype

```
FSH_ChannelSplitter_Blue::SHADER_USE_PARAMETER_STRUCT(FSH_ChannelSplitter_Blue,FSH_ChannelSplitter)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824191"></a>

## FSH_ChannelSplitter_Alpha::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Channel.h, строка 75 · prototype

```
FSH_ChannelSplitter_Alpha::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_ChannelSplitter_Alpha,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824192"></a>

## FSH_ChannelSplitter_Alpha::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Channel.h, строка 76 · prototype

```
FSH_ChannelSplitter_Alpha::SHADER_USE_PARAMETER_STRUCT(FSH_ChannelSplitter_Alpha,FSH_ChannelSplitter)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824193"></a>

## FSH_ChannelCombiner::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Channel.h, строка 85 · prototype

```
FSH_ChannelCombiner::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_ChannelCombiner,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824194"></a>

## FSH_ChannelCombiner::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Channel.h, строка 86 · prototype

```
FSH_ChannelCombiner::SHADER_USE_PARAMETER_STRUCT(FSH_ChannelCombiner,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824195"></a>

## FSH_ChannelCombiner::SHADER_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Channel.h, строка 89 · prototype

```
FParameters, FSH_ChannelCombiner::SHADER_PARAMETER_STRUCT(FStandardSamplerStates,SamplerStates)
```

[Одноимённые определения макроса](macros.md#macro-1788)

<a id="sym-824196"></a>

## FSH_ChannelSwizzle::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Channel.h, строка 111 · prototype

```
FSH_ChannelSwizzle::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_ChannelSwizzle,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824197"></a>

## FSH_ChannelSwizzle::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Channel.h, строка 112 · prototype

```
FSH_ChannelSwizzle::SHADER_USE_PARAMETER_STRUCT(FSH_ChannelSwizzle,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824198"></a>

## T_Clamp::CreateClamp

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Clamp.cpp, строка 16 · function

```
TiledBlobPtr T_Clamp::CreateClamp(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,TiledBlobPtr Source,TiledBlobPtr MinValue,TiledBlobPtr MaxValue,int32 TargetId)
```

AST · строки 16–35

```
18 Объявляет — const RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_Clamp>(TEXT("T_Clamp"));
20 Вызывает check(RenderMaterial)
22 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(Cycle->GetMix(), TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
23 Вызывает RenderJob ->AddArg(ARG_BLOB(Source, "SourceTexture")) ->AddArg(ARG_BLOB(MinValue, "MinValue")) ->AddArg(ARG_BLOB(MaxValue, "MaxValue"))
29 Объявляет — FString Name = TEXT("Clamp");
31 Объявляет — TiledBlobPtr Result = RenderJob->InitResult(Name, &DesiredOutputDesc);
32 Вызывает Cycle->AddJob(TargetId, std::move(RenderJob))
34 Возвращает Result
```

<a id="sym-824199"></a>

## T_Clamp::CreateSmoothStep

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Clamp.cpp, строка 37 · function

```
TiledBlobPtr T_Clamp::CreateSmoothStep(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,TiledBlobPtr Source,TiledBlobPtr MinValue,TiledBlobPtr MaxValue,int32 TargetId)
```

AST · строки 37–56

```
39 Объявляет — const RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_SmoothStep>(TEXT("T_SmoothStep"));
41 Вызывает check(RenderMaterial)
43 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(Cycle->GetMix(), TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
44 Вызывает RenderJob ->AddArg(ARG_BLOB(Source, "SourceTexture")) ->AddArg(ARG_BLOB(MinValue, "MinValue")) ->AddArg(ARG_BLOB(MaxValue, "MaxValue"))
50 Объявляет — FString Name = TEXT("SmoothStep");
52 Объявляет — TiledBlobPtr Result = RenderJob->InitResult(Name, &DesiredOutputDesc);
53 Вызывает Cycle->AddJob(TargetId, std::move(RenderJob))
55 Возвращает Result
```

<a id="sym-824200"></a>

## T_Clamp::CreateMin

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Clamp.cpp, строка 58 · function

```
TiledBlobPtr T_Clamp::CreateMin(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,TiledBlobPtr Input1,TiledBlobPtr Input2,int32 TargetId)
```

AST · строки 58–76

```
60 Объявляет — const RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_Min>(TEXT("T_Min"));
62 Вызывает check(RenderMaterial)
64 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(Cycle->GetMix(), TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
65 Вызывает RenderJob ->AddArg(ARG_BLOB(Input1, "Input1")) ->AddArg(ARG_BLOB(Input2, "Input2"))
70 Объявляет — FString Name = TEXT("Clamp");
72 Объявляет — TiledBlobPtr Result = RenderJob->InitResult(Name, &DesiredOutputDesc);
73 Вызывает Cycle->AddJob(TargetId, std::move(RenderJob))
75 Возвращает Result
```

<a id="sym-824201"></a>

## T_Clamp::CreateMax

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Clamp.cpp, строка 78 · function

```
TiledBlobPtr T_Clamp::CreateMax(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,TiledBlobPtr Input1,TiledBlobPtr Input2,int32 TargetId)
```

AST · строки 78–96

```
80 Объявляет — const RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_Max>(TEXT("T_Max"));
82 Вызывает check(RenderMaterial)
84 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(Cycle->GetMix(), TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
85 Вызывает RenderJob ->AddArg(ARG_BLOB(Input1, "Input1")) ->AddArg(ARG_BLOB(Input2, "Input2"))
90 Объявляет — FString Name = TEXT("Clamp");
92 Объявляет — TiledBlobPtr Result = RenderJob->InitResult(Name, &DesiredOutputDesc);
93 Вызывает Cycle->AddJob(TargetId, std::move(RenderJob))
95 Возвращает Result
```

<a id="sym-824202"></a>

## FSH_Clamp::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Clamp.h, строка 18 · prototype

```
FSH_Clamp::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_Clamp,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824203"></a>

## FSH_Clamp::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Clamp.h, строка 19 · prototype

```
FSH_Clamp::SHADER_USE_PARAMETER_STRUCT(FSH_Clamp,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824204"></a>

## FSH_SmoothStep::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Clamp.h, строка 40 · prototype

```
FSH_SmoothStep::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_SmoothStep,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824205"></a>

## FSH_SmoothStep::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Clamp.h, строка 41 · prototype

```
FSH_SmoothStep::SHADER_USE_PARAMETER_STRUCT(FSH_SmoothStep,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824206"></a>

## FSH_Min::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Clamp.h, строка 62 · prototype

```
FSH_Min::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_Min,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824207"></a>

## FSH_Min::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Clamp.h, строка 63 · prototype

```
FSH_Min::SHADER_USE_PARAMETER_STRUCT(FSH_Min,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824208"></a>

## FSH_Max::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Clamp.h, строка 83 · prototype

```
FSH_Max::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_Max,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824209"></a>

## FSH_Max::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Clamp.h, строка 84 · prototype

```
FSH_Max::SHADER_USE_PARAMETER_STRUCT(FSH_Max,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824210"></a>

## T_Clamp::CreateClamp

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Clamp.h, строка 104 · prototype

```
UE_API TiledBlobPtr T_Clamp::CreateClamp(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,TiledBlobPtr Source,TiledBlobPtr MinValue,TiledBlobPtr MaxValue,int32 TargetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824198)

Комментарий исходника

```

Static functions
```

<a id="sym-824211"></a>

## T_Clamp::CreateSmoothStep

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Clamp.h, строка 105 · prototype

```
UE_API TiledBlobPtr T_Clamp::CreateSmoothStep(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,TiledBlobPtr Source,TiledBlobPtr MinValue,TiledBlobPtr MaxValue,int32 TargetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824199)

<a id="sym-824212"></a>

## T_Clamp::CreateMin

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Clamp.h, строка 106 · prototype

```
UE_API TiledBlobPtr T_Clamp::CreateMin(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,TiledBlobPtr Input1,TiledBlobPtr Input2,int32 TargetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824200)

<a id="sym-824213"></a>

## T_Clamp::CreateMax

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Clamp.h, строка 107 · prototype

```
UE_API TiledBlobPtr T_Clamp::CreateMax(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,TiledBlobPtr Input1,TiledBlobPtr Input2,int32 TargetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824201)

<a id="sym-824214"></a>

## FSH_Grayscale::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Color.h, строка 18 · prototype

```
FSH_Grayscale::SHADER_USE_PARAMETER_STRUCT(FSH_Grayscale,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824215"></a>

## FSH_Grayscale::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Color.h, строка 19 · prototype

```
FSH_Grayscale::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_Grayscale,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824216"></a>

## FSH_Grayscale::SHADER_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Color.h, строка 22 · prototype

```
FParameters, FSH_Grayscale::SHADER_PARAMETER_STRUCT(FStandardSamplerStates,SamplerStates)
```

[Одноимённые определения макроса](macros.md#macro-1788)

<a id="sym-824217"></a>

## FSH_Threshold::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Color.h, строка 36 · prototype

```
FSH_Threshold::SHADER_USE_PARAMETER_STRUCT(FSH_Threshold,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824218"></a>

## FSH_Threshold::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Color.h, строка 37 · prototype

```
FSH_Threshold::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_Threshold,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824219"></a>

## FSH_Threshold::SHADER_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Color.h, строка 40 · prototype

```
FParameters, FSH_Threshold::SHADER_PARAMETER_STRUCT(FStandardSamplerStates,SamplerStates)
```

[Одноимённые определения макроса](macros.md#macro-1788)

<a id="sym-824220"></a>

## FSH_HSV::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Color.h, строка 55 · prototype

```
FSH_HSV::SHADER_USE_PARAMETER_STRUCT(FSH_HSV,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824221"></a>

## FSH_HSV::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Color.h, строка 56 · prototype

```
FSH_HSV::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_HSV,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824222"></a>

## FSH_HSV::SHADER_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Color.h, строка 59 · prototype

```
FParameters, FSH_HSV::SHADER_PARAMETER_STRUCT(FStandardSamplerStates,SamplerStates)
```

[Одноимённые определения макроса](macros.md#macro-1788)

<a id="sym-824223"></a>

## FSH_RGB2HSV::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Color.h, строка 76 · prototype

```
FSH_RGB2HSV::SHADER_USE_PARAMETER_STRUCT(FSH_RGB2HSV,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824224"></a>

## FSH_RGB2HSV::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Color.h, строка 77 · prototype

```
FSH_RGB2HSV::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_RGB2HSV,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824225"></a>

## FSH_RGB2HSV::SHADER_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Color.h, строка 80 · prototype

```
FParameters, FSH_RGB2HSV::SHADER_PARAMETER_STRUCT(FStandardSamplerStates,SamplerStates)
```

[Одноимённые определения макроса](macros.md#macro-1788)

<a id="sym-824226"></a>

## FSH_HSV2RGB::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Color.h, строка 94 · prototype

```
FSH_HSV2RGB::SHADER_USE_PARAMETER_STRUCT(FSH_HSV2RGB,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824227"></a>

## FSH_HSV2RGB::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Color.h, строка 95 · prototype

```
FSH_HSV2RGB::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_HSV2RGB,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824228"></a>

## FSH_HSV2RGB::SHADER_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Color.h, строка 98 · prototype

```
FParameters, FSH_HSV2RGB::SHADER_PARAMETER_STRUCT(FStandardSamplerStates,SamplerStates)
```

[Одноимённые определения макроса](macros.md#macro-1788)

<a id="sym-824229"></a>

## FSH_Premult::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Color.h, строка 112 · prototype

```
FSH_Premult::SHADER_USE_PARAMETER_STRUCT(FSH_Premult,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824230"></a>

## FSH_Premult::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Color.h, строка 113 · prototype

```
FSH_Premult::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_Premult,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824231"></a>

## FSH_Premult::SHADER_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Color.h, строка 116 · prototype

```
FParameters, FSH_Premult::SHADER_PARAMETER_STRUCT(FStandardSamplerStates,SamplerStates)
```

[Одноимённые определения макроса](macros.md#macro-1788)

<a id="sym-824232"></a>

## FSH_ColorCorrection::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Color.h, строка 130 · prototype

```
FSH_ColorCorrection::SHADER_USE_PARAMETER_STRUCT(FSH_ColorCorrection,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824233"></a>

## FSH_ColorCorrection::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Color.h, строка 131 · prototype

```
FSH_ColorCorrection::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_ColorCorrection,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824234"></a>

## FSH_ColorCorrection::SHADER_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Color.h, строка 134 · prototype

```
FParameters, FSH_ColorCorrection::SHADER_PARAMETER_STRUCT(FStandardSamplerStates,SamplerStates)
```

[Одноимённые определения макроса](macros.md#macro-1788)

<a id="sym-824235"></a>

## T_Conversions::CreateNormalFromHeightMap

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Conversions.cpp, строка 11 · function

```
TiledBlobPtr T_Conversions::CreateNormalFromHeightMap(MixUpdateCyclePtr InCycle,TiledBlobPtr HeightMapTexture,float Offset,float Strength,int InTargetId,BufferDescriptor DesiredOutputDesc)
```

AST · строки 11–40

```
13 Если (HeightMapTexture)
15   Объявляет — RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_NormalFromHeightMap>(TEXT("T_NormalFromHeightMap"));
16   Вызывает check(RenderMaterial)
19   Объявляет — TiledBlobPtr CombinedBlob = T_CombineTiledBlob::Create(InCycle, HeightMapTexture->GetDescriptor(), InTargetId, HeightMapTexture);
21   Объявляет — FTileInfo TileInfo;
23   Объявляет — JobUPtr RenderJob = std::make_unique<Job>(InCycle->GetMix(), InTargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
24   Вызывает RenderJob ->AddArg(ARG_TILEINFO(TileInfo, "TileInfo")) ->AddArg(ARG_BLOB(CombinedBlob, "SourceTexture")) ->AddArg(ARG_FLOAT(Offset, "Offset")) ->AddArg(ARG_FLOAT(Strength, "Strength"))
31   Объявляет — const FString Name = FString::Printf(TEXT("NormalFromHeightMap.[%llu]"), InCycle->GetBatch()->GetBatchId());
33   Объявляет — TiledBlobPtr Result = RenderJob->InitResult(Name, &DesiredOutputDesc);
34   Вызывает InCycle->AddJob(InTargetId, std::move(RenderJob))
36   Возвращает Result
39 Возвращает TextureHelper::GetBlack()
```

<a id="sym-824236"></a>

## FSH_NormalFromHeightMap::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Conversions.h, строка 19 · prototype

```
FSH_NormalFromHeightMap::SHADER_USE_PARAMETER_STRUCT(FSH_NormalFromHeightMap,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824237"></a>

## FSH_NormalFromHeightMap::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Conversions.h, строка 20 · prototype

```
FSH_NormalFromHeightMap::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_NormalFromHeightMap,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824238"></a>

## FSH_NormalFromHeightMap::SHADER_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Conversions.h, строка 23 · function

```
FParameters, FSH_NormalFromHeightMap::SHADER_PARAMETER_STRUCT(FTileInfo,TileInfo)
```

Границы Ctags · строки 23–33

```
32 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824239"></a>

## FSH_NormalFromHeightMap::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Conversions.h, строка 34 · function

```
void FSH_NormalFromHeightMap::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Params,FShaderCompilerEnvironment & Env)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-824240"></a>

## T_Conversions::T_Conversions

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Conversions.h, строка 43 · prototype

```
UE_API T_Conversions::T_Conversions()
```

Реализация для этой записи пока не установлена.

<a id="sym-824241"></a>

## T_Conversions::~T_Conversions

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Conversions.h, строка 44 · prototype

```
UE_API T_Conversions::~T_Conversions()
```

Реализация для этой записи пока не установлена.

<a id="sym-824242"></a>

## T_Conversions::CreateNormalFromHeightMap

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Conversions.h, строка 50 · prototype

```
UE_API TiledBlobPtr T_Conversions::CreateNormalFromHeightMap(MixUpdateCyclePtr InCycle,TiledBlobPtr HeightMapTexture,float Offset,float Strength,int InTargetId,BufferDescriptor DesiredOutputDesc)
```

[Разбор связанной реализации](symbols-0825.md#sym-824235)

Комментарий исходника

```

Static functions
```

<a id="sym-824243"></a>

## IsAlreadyInList

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.cpp, строка 18 · function

```
bool IsAlreadyInList(TArray<FLinearColor> UniqueColors,FLinearColor Color,FIntVector3 Hsv,HSVBucket * Bucket)
```

AST · строки 18–55

```
20 Объявляет — int SrcBucket = (int)(Hsv.X / HSVBucket::HCount);
22 Перебор — for(auto UniqueColor : UniqueColors)
24   Объявляет — FLinearColor HSV = Color.LinearRGBToHSV();
27   Объявляет — FIntVector3 Uhsv = FIntVector3((int)(HSV.R), (int)(HSV.G * HSVBucket::SRange), (int)(HSV.B * HSVBucket::VRange));
28   Объявляет — int CheckBucket = (int)(Uhsv.X / HSVBucket::HCount);
30   Если (/*GetSquaredDistance(c, uclr) < 0.01f ||*/ SrcBucket == CheckBucket && FMath::Abs(HSV.G - Uhsv.Y) < 5 && FMath::Abs(HSV.B - Uhsv.Z) < 5)
33     Возвращает true
37   Если (HSV.B >= 90 && HSV.G <= 10)
39     Если (Uhsv.Z >= 90 && Uhsv.Y <= 10)
41       Возвращает true
46   Если (HSV.B <= 5)
48     Если (Uhsv.Z <= 5)
50       Возвращает true
54 Возвращает false
```

<a id="sym-824244"></a>

## CheckColorBucketMatch

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.cpp, строка 57 · function

```
bool CheckColorBucketMatch(FLinearColor Color1,FLinearColor Color2)
```

AST · строки 57–70

```
59 Объявляет — int32 H1, S1, V1;
60 Объявляет — int32 H2, S2, V2;
61 Объявляет — auto Color1HSVBucket = HSVBucket::GetBucket(Color1, H1, S1, V1);
62 Объявляет — auto Color2HSVBucket = HSVBucket::GetBucket(Color2, H2, S2, V2);
64 Если (Color1HSVBucket == Color2HSVBucket || ColorUtil::GetSquaredDistance(Color1, Color2) < 0.01f)
66   Возвращает true
69 Возвращает false
```

<a id="sym-824245"></a>

## GetHSVBuckets_Range

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.cpp, строка 72 · function

```
Bucket3dArray GetHSVBuckets_Range(const TArray<FLinearColor> Pixels,int32 Width,int32 Height,int32 XStart,int32 XEnd,int32 YStart,int32 YEnd)
```

AST · строки 72–139

```
74 Объявляет — Bucket3dArray Buckets;
77 Объявляет — const int32 SizeX = HSVBucket::HBuckets;
78 Объявляет — const int32 SizeY = HSVBucket::SBuckets;
79 Объявляет — const int32 SizeZ = HSVBucket::VBuckets;
81 Вызывает Buckets.SetNum(SizeX)
83 Цикл — for (int32 X = 0; X < SizeX; X++)
85   Вызывает Buckets[X].SetNum(SizeY)
87   Цикл — for (int32 Y = 0; Y < SizeY; Y++)
89     Вызывает Buckets[X][Y].SetNum(SizeZ)
93 Объявляет — auto Epsilon = std::numeric_limits<float>::epsilon();
95 Объявляет — double StartTime = FPlatformTime::Seconds();
97 Цикл — for (int i = XStart; i < XEnd; i++)
99   Цикл — for (int j = YStart; j < YEnd; j++)
101     Объявляет — int H, S, V;
102     Объявляет — int PixelIndex = j * Width + i;
104     Объявляет — auto Pixel = Pixels[PixelIndex];
106     Объявляет — auto Bucket = HSVBucket::GetBucket(Pixel, H, S, V);
111     Если (Bucket.X >= 0)
114       Объявляет — auto LeftPixelIndex = FMath::Max(j - 1, 0) * Width + i;
115       Объявляет — auto RightPixelIndex = FMath::Min(j + 1, Height - 1) * Width + i;
116       Объявляет — auto BottomPixelIndex = j * Width + FMath::Max(i - 1, 0);
117       Объявляет — auto TopPixelIndex = j * Width + FMath::Min(i + 1, Width - 1);
120       Если (ColorUtil::GetSquaredDistance(Pixel, Pixels[LeftPixelIndex]) < Epsilon || ColorUtil::GetSquaredDistance(Pixel, Pixels[RightPixelIndex]) < Epsilon || ColorUtil::GetSquaredDistance(Pixel, Pixels[BottomPixelIndex]) < Epsilon || ColorUtil::GetSquaredDistance(Pixel, Pixels[TopPixelIndex]) < Epsilon)
125         Если (Buckets[Bucket.X][Bucket.Y][Bucket.Z] == nullptr)
126           Записывает в Buckets[Bucket.X][Bucket.Y][Bucket.Z] значение new HSVBucket(Bucket.X, Bucket.Y, Bucket.Z)
129         Вызывает Buckets[Bucket.X][Bucket.Y][Bucket.Z]->Add(Pixel, H, S, V, FVector2f((float)i, (float)j))
135 Объявляет — const double EndTime = FPlatformTime::Seconds();
136 Объявляет — const double ExecutionTime = EndTime - StartTime;
138 Возвращает Buckets
```

<a id="sym-824246"></a>

## GetHSVBuckets

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.cpp, строка 141 · function

```
Bucket3dArray GetHSVBuckets(const TArray<FLinearColor> Pixels,int32 Width,int32 Height)
```

AST · строки 141–225

```
143 Объявляет — const int MaxThreads = FPlatformMisc::NumberOfCores() * 2;
144 Объявляет — const double StartTime = FPlatformTime::Seconds();
146 Объявляет — int DeltaX = FMath::Max(Width / MaxThreads, 512.0f);
147 Объявляет — int DeltaY = FMath::Max(Height / MaxThreads, 512.0f);
149 Объявляет — TArray<UE::Tasks::TTask<Bucket3dArray>> Tasks;
151 Объявляет — int Xiter = 0;
153 Цикл с условием — while (Xiter < Width)
155   Объявляет — int Xend = Xiter + FMath::Min(DeltaX, Width - Xiter);
157   Объявляет — int Yiter = 0;
159   Цикл с условием — while (Yiter < Height)
161     Объявляет — int Yend = Yiter + FMath::Min(DeltaY, Height - Yiter);
163     Объявляет — UE::Tasks::TTask<Bucket3dArray> Task = UE::Tasks::Launch(UE_SOURCE_LOCATION, [&Pixels, Width, Height, Xiter, Xend, Yiter, Yend] { return GetHSVBuckets_Range(Pixels, Width, Height, Xiter, Xend, Yiter, Yend); }, LowLevelTasks::ETaskPriority::BackgroundHigh);
168     Вызывает Tasks.Add(Task)
169     Записывает в Yiter значение Yend
172   Записывает в Xiter значение Xend
175 Вызывает UE::Tasks::Wait(Tasks)
177 Объявляет — const double EndTime = FPlatformTime::Seconds();
178 Объявляет — const double ExecutionTime = EndTime - StartTime;
180 Вызывает UE_LOGF(LogData, Log, "T_ExtractMaterialIds : GetHSVBuckets : Execution Time: %f seconds", ExecutionTime)
182 Объявляет — Bucket3dArray Buckets;
185 Объявляет — const int32 SizeX = HSVBucket::HBuckets;
186 Объявляет — const int32 SizeY = HSVBucket::SBuckets;
187 Объявляет — const int32 SizeZ = HSVBucket::VBuckets;
189 Вызывает Buckets.SetNum(SizeX)
191 Цикл — for (int32 X = 0; X < SizeX; X++)
193   Вызывает Buckets[X].SetNum(SizeY)
195   Цикл — for (int32 Y = 0; Y < SizeY; Y++)
197     Вызывает Buckets[X][Y].SetNum(SizeZ)
201 Перебор — for (auto Task : Tasks)
203   Объявляет — auto TaskBuckets = Task.GetResult();
204   Цикл — for (int hi = 0; hi < HSVBucket::HBuckets; hi++)
206     Цикл — for (int si = 0; si < HSVBucket::SBuckets; si++)
208       Цикл — for (int vi = 0; vi < HSVBucket::VBuckets; vi++)
210         Если (TaskBuckets[hi][si][vi] != nullptr)
212           Если (Buckets[hi][si][vi] == nullptr)
214             Записывает в Buckets[hi][si][vi] значение new HSVBucket(hi, si, vi)
217           Вызывает Buckets[hi][si][vi]->Add(*TaskBuckets[hi][si][vi])
224 Возвращает Buckets
```

<a id="sym-824247"></a>

## GetHSVBuckets::__anon46f5e11b0102

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.cpp, строка 164 · function

```
GetHSVBuckets::__anon46f5e11b0102
```

Лямбда AST · строки 164–166

```
163 Захват лямбды — [&Pixels, Width, Height, Xiter, Xend, Yiter, Yend]
165 Возвращает GetHSVBuckets_Range(Pixels, Width, Height, Xiter, Xend, Yiter, Yend)
```

<a id="sym-824248"></a>

## GetUniqueColors

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.cpp, строка 227 · function

```
TArray<FLinearColor> GetUniqueColors(const TArray<FLinearColor> & Pixels,const int32 & Width,const int32 & Height)
```

AST · строки 227–263

```
229 Объявляет — const double StartTime = FPlatformTime::Seconds();
231 Объявляет — Bucket3dArray Buckets = GetHSVBuckets(Pixels, Width, Height);
233 Объявляет — TArray<FLinearColor> UniqueColors;
235 Цикл — for (int hi = 0; hi < HSVBucket::HBuckets; hi++)
237   Цикл — for (int si = 0; si < HSVBucket::SBuckets; si++)
239     Цикл — for (int vi = 0; vi < HSVBucket::VBuckets; vi++)
241       Если (Buckets[hi][si][vi] != nullptr)
243         Объявляет — FIntVector3 HsvVector;
244         Объявляет — FLinearColor UniqueColor = Buckets[hi][si][vi]->GetColor(HsvVector);
245         Если (Buckets[hi][si][vi]->ShouldConsider(Width, Height))
247           Если (!IsAlreadyInList(UniqueColors, UniqueColor, HsvVector, Buckets[hi][si][vi]))
249             Вызывает UniqueColors.Add(UniqueColor)
257 Объявляет — const double EndTime = FPlatformTime::Seconds();
258 Объявляет — const double ExecutionTime = EndTime - StartTime;
260 Вызывает UE_LOGF(LogData, Log, "T_ExtractMaterialIds : GetUniqueColors : Execution Time: %f seconds", ExecutionTime)
262 Возвращает UniqueColors
```

<a id="sym-824249"></a>

## HSVBucket::HSVBucket

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.cpp, строка 265 · function

```
HSVBucket::HSVBucket(int32 InHBucket,int32 InSBucket,int32 InVBucket)
```

AST · строки 265–283

```
267 Записывает в HSVStart значение FIntVector3(InHBucket * HCount, InSBucket * SCount, InVBucket * VCount)
268 Записывает в MinPos значение MathUtils::MaxFVector2()
269 Записывает в MaxPos значение MathUtils::MinFVector2()
270 Записывает в MaxIndex значение FIntVector3(-1,-1, -1)
272 Вызывает ColorCount.SetNum(HCount)
274 Цикл — for (int32 X = 0; X < HCount; X++)
276   Вызывает ColorCount[X].SetNum(SCount)
278   Цикл — for (int32 Y = 0; Y < SCount; Y++)
280     Вызывает ColorCount[X][Y].SetNum(VCount)
```

<a id="sym-824250"></a>

## HSVBucket::Add

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.cpp, строка 285 · function

```
void HSVBucket::Add(const FLinearColor Color,int H,int S,int V,FVector2f Position)
```

AST · строки 285–308

```
287 Объявляет — int32 Dh = H - HSVStart.X;
288 Объявляет — int32 Ds = S - HSVStart.Y;
289 Объявляет — int32 Dv = V - HSVStart.Z;
291 Операция — ColorCount[Dh][Ds][Dv]++
293 Если (ColorCount[Dh][Ds][Dv] > MaxIndividualCount || MaxIndex.X < 0)
295   Записывает в MaxIndividualCount значение ColorCount[Dh][Ds][Dv]
296   Записывает в MaxIndex значение FIntVector3(Dh, Ds, Dv)
299 Вызывает Positions.Add(Position)
301 Записывает в MinPos.X значение FMath::Min(Position.X, MinPos.X)
302 Записывает в MinPos.Y значение FMath::Min(Position.Y, MinPos.Y)
304 Записывает в MaxPos.X значение FMath::Max(Position.X, MaxPos.X)
305 Записывает в MaxPos.Y значение FMath::Max(Position.Y, MaxPos.Y)
307 Операция — TotalCount++
```

<a id="sym-824251"></a>

## HSVBucket::Add

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.cpp, строка 310 · function

```
void HSVBucket::Add(HSVBucket Rhs)
```

AST · строки 310–338

```
312 Обновляет TotalCount операцией += с Rhs.TotalCount
314 Цикл — for (int Hi = 0; Hi < HCount; Hi++)
316   Цикл — for (int Si = 0; Si < SCount; Si++)
318     Цикл — for (int Vi = 0; Vi < VCount; Vi++)
320       Обновляет ColorCount[Hi][Si][Vi] операцией += с Rhs.ColorCount[Hi][Si][Vi]
322       Если (ColorCount[Hi][Si][Vi] > MaxIndividualCount)
324         Записывает в MaxIndividualCount значение ColorCount[Hi][Si][Vi]
325         Записывает в MaxIndex значение FIntVector3(Hi, Si, Vi)
331 Записывает в MinPos.X значение FMath::Min(Rhs.MinPos.X, MinPos.X)
332 Записывает в MinPos.Y значение FMath::Min(Rhs.MinPos.Y, MinPos.Y)
334 Записывает в MaxPos.X значение FMath::Max(Rhs.MaxPos.X, MaxPos.X)
335 Записывает в MaxPos.Y значение FMath::Max(Rhs.MaxPos.Y, MaxPos.Y)
337 Вызывает Positions.Append(Rhs.Positions)
```

<a id="sym-824252"></a>

## HSVBucket::GetBucket

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.cpp, строка 340 · function

```
FIntVector3 HSVBucket::GetBucket(const FLinearColor Pixel,int & OutH,int & OutS,int & OutV)
```

AST · строки 340–365

```
342 Записывает в OutH значение OutS = OutV = 0
345 Объявляет — FLinearColor HSVColor = Pixel.LinearRGBToHSV();
347 Объявляет — float Hue = HSVColor.R;
348 Объявляет — float Sat = HSVColor.G;
349 Объявляет — float Val = HSVColor.B;
351 Если (Pixel.A > 0)
353   Записывает в OutH значение (int)Hue
354   Записывает в OutS значение (int)(Sat * SRange)
355   Записывает в OutV значение (int)(Val * VRange)
357   Объявляет — int hbucket = (int)(OutH / (float)HCount);
358   Объявляет — int sbucket = (int)(OutS / (float)SCount);
359   Объявляет — int vbucket = (int)(OutV / (float)VCount);
361   Возвращает FIntVector3(hbucket, sbucket, vbucket)
364 Возвращает FIntVector3(-1, -1, -1)
```

<a id="sym-824253"></a>

## HSVBucket::GetColor

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.cpp, строка 367 · function

```
FLinearColor HSVBucket::GetColor(FIntVector3 & OutHsv)
```

AST · строки 367–376

```
369 Записывает в OutHsv значение HSVStart + MaxIndex
370 Объявляет — float H = OutHsv.X;
371 Объявляет — float S = OutHsv.Y / SRange;
372 Объявляет — float V = OutHsv.Z / VRange;
374 Объявляет — FLinearColor HSV(H, S, V, 1);
375 Возвращает HSV.HSVToLinearRGB()
```

<a id="sym-824254"></a>

## HSVBucket::ShouldConsider

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.cpp, строка 378 · function

```
bool HSVBucket::ShouldConsider(int32 Width,int32 Height)
```

AST · строки 378–390

```
380 Если (TotalCount <= MinPixelsCountThreshold || MaxIndividualCount <= MinPixelsCountThreshold)
381   Возвращает false
383 Объявляет — float P1 = (TotalCount * 100.0f) / (Width * Height);
384 Объявляет — float P2 = (MaxIndividualCount * 100.0f) / (Width * Height);
386 Если ((P1 > MinPixelsInTextureThreshold && P2 > MinPixelsInTextureThreshold) || P1 > MinPixelsOccurance)
387   Возвращает true
389 Возвращает false
```

<a id="sym-824255"></a>

## Job_ExtractMaterialIds::Job_ExtractMaterialIds

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.cpp, строка 396 · function

```
Job_ExtractMaterialIds::Job_ExtractMaterialIds(int32 targetId,TiledBlobRef InSourceTexture,FMaterialIDCollection & InMaterialIDInfoCollection,TArray<FMaterialIDMaskInfo> & InMaterialIDMaskInfo,int32 & InActiveColorsCount,UObject * InErrorOwner,uint16 priority,uint64 id)
```

AST · строки 396–405

```
398 Инициализирует — : Job(targetId, std::make_shared<Null_Transform>(Device_Mem::Get(), TEXT("T_ExtractMaterialIds"), true, false), InErrorOwner, priority) , SourceTexture(InSourceTexture) , MaterialIDMaskInfo(InMaterialIDMaskInfo) , MaterialIDCollection(InMaterialIDInfoCollection) , ActiveColorsCount(InActiveColorsCount)
404 Записывает в DeviceNativeTask::Name значение TEXT("ExtractMaterialIds")
```

<a id="sym-824256"></a>

## Job_ExtractMaterialIds::PreExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.cpp, строка 407 · function

```
cti::continuable<int32> Job_ExtractMaterialIds::PreExecAsync(ENamedThreads::Type execThread,ENamedThreads::Type returnThread)
```

AST с фрагментами · строки 407–476

```
410 Объявляет — auto HashPtr = Job::Hash();
411 Объявляет — BlobRef CachedResult = TextureGraphEngine::GetBlobber()->Find(HashPtr->Value());
413 Если (CachedResult)
416   Вызывает UE_LOGF(LogData, Log, "[ExtractMaterialIds] Found cached result!")
418   Возвращает CachedResult->GetBufferRef()->Raw().then([this](RawBufferPtr Raw) { auto ElementSize = sizeof(FMaterialIDInfo); check(Raw->GetDescriptor().Width == ElementSize) check(Raw->GetDescriptor().Size() == Raw->GetLength()) check(Raw->HasData()) int ElementNum = Raw->GetLength()/ElementSize; const uint8* RawData = Raw->GetData(); if(RawData) { // 3. If we have cached data, we try to create Mat ID Collection FMaterialIDCollection CachedMaterialIDCollection; for(int i = 0; i < ElementNum; i++) { auto MatIdInfo = *(FMaterialIDInfo*)(RawData + (i * ElementSize)); CachedMaterialIDCollection.Infos.Add(MatIdInfo); } // 4. There are two possible cases. // - Hash is same : We dont do anything // - Hash is different : We clear the existing collection and masking information // and replace it with cached collection. if(CachedMaterialIDCollection.HashValue() != MaterialIDCollection.HashValue()) { MaterialIDCollection.Infos.Empty(); MaterialIDMaskInfo.Empty(); ActiveColorsCount = 0; for(int i = 0; i < CachedMaterialIDCollection.Infos.Num(); i++) { auto MatIdInfo = CachedMaterialIDCollection.Infos[i]; MaterialIDCollection.Infos.Add(FMaterialIDInfo(MatIdInfo.Id, MatIdInfo.RGBColor, MatIdInfo.SrgbLinearColor)); UE_LOGF(LogData, Log, "FoundColor R :%f, G :%f, B :%f, ColorName : %ls", MatIdInfo.SrgbLinearColor.R, MatIdInfo.SrgbLinearColor.G, MatIdInfo.SrgbLinearColor.B, *ColorUtil::GetColorName(MatIdInfo.SrgbLinearColor)); } for(const FMaterialIDInfo& MatIdInfo : MaterialIDCollection.Infos) { MaterialIDMaskInfo.Add(FMaterialIDMaskInfo(MatIdInfo.Id, MatIdInfo.RGBColor)); } } bIsCulled = true; bIsDone = true; MarkJobDone(); } return cti::make_ready_continuable(0); })
475 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-824257"></a>

## Job_ExtractMaterialIds::PreExecAsync::__anon46f5e11b0202

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.cpp, строка 419 · function

```
Job_ExtractMaterialIds::PreExecAsync::__anon46f5e11b0202(RawBufferPtr Raw)
```

Лямбда AST с фрагментами · строки 419–472

```
418 Захват лямбды — [this]
420 Объявляет — auto ElementSize = sizeof(FMaterialIDInfo);
422 Вызывает check(Raw->GetDescriptor().Width == ElementSize)
423 Вызывает check(Raw->GetDescriptor().Size() == Raw->GetLength())
424 Вызывает check(Raw->HasData())
426 Объявляет — int ElementNum = Raw->GetLength()/ElementSize;
428 Объявляет — const uint8* RawData = Raw->GetData();
430 Если (RawData)
433   Объявляет — FMaterialIDCollection CachedMaterialIDCollection;
434   Цикл — for(int i = 0; i < ElementNum; i++)
436     Объявляет — auto MatIdInfo = *(FMaterialIDInfo*)(RawData + (i * ElementSize));
437     Вызывает CachedMaterialIDCollection.Infos.Add(MatIdInfo)
444   Если (CachedMaterialIDCollection.HashValue() != MaterialIDCollection.HashValue())
446     Вызывает MaterialIDCollection.Infos.Empty()
447     Вызывает MaterialIDMaskInfo.Empty()
448     Записывает в ActiveColorsCount значение 0
450     Цикл — for(int i = 0; i < CachedMaterialIDCollection.Infos.Num(); i++)
452       Объявляет — auto MatIdInfo = CachedMaterialIDCollection.Infos[i];
453       Вызывает MaterialIDCollection.Infos.Add(FMaterialIDInfo(MatIdInfo.Id, MatIdInfo.RGBColor, MatIdInfo.SrgbLinearColor))
455       Вызывает UE_LOGF(LogData, Log, "FoundColor R :%f, G :%f, B :%f, ColorName : %ls", MatIdInfo.SrgbLinearColor.R, MatIdInfo.SrgbLinearColor.G, MatIdInfo.SrgbLinearColor.B, *ColorUtil::GetColorName(MatIdInfo.SrgbLinearColor))
458     Перебор — for(const FMaterialIDInfo& MatIdInfo : MaterialIDCollection.Infos)
460       Вызывает MaterialIDMaskInfo.Add(FMaterialIDMaskInfo(MatIdInfo.Id, MatIdInfo.RGBColor))
464   Записывает в bIsCulled значение true
465   Записывает в bIsDone значение true
467   Вызывает MarkJobDone()
471 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-824258"></a>

## Job_ExtractMaterialIds::ExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.cpp, строка 478 · function

```
cti::continuable<int32> Job_ExtractMaterialIds::ExecAsync(ENamedThreads::Type ExecThread,ENamedThreads::Type ReturnThread)
```

AST · строки 478–605

```
480 Вызывает UE_LOGF(LogData, Log, "Extracting unique colors: %ls", *SourceTexture->Name())
482 Если (IsDone())
484   Вызывает MarkJobDone()
485   Возвращает cti::make_ready_continuable(0)
491 Возвращает Job::BeginNative(RunInfo) .then([this]() { return PromiseUtil::OnGameThread(); }) .then([this]() { return SourceTexture->OnFinalise(); }) .then([this]() { auto Blob = SourceTexture->GetTile(0, 0); check(Blob); return Blob->Raw(); // TODO: Combined Source should have raw data //return SourceTexture->Raw(); }) .then([this](RawBufferPtr BufferPtr) { TArray<FLinearColor> Pixels; BufferPtr->GetAsLinearColor(Pixels); if(Pixels.Num() > 0) { // 3. Get unique colors by converting colors into HSVBuckets // We are doing this asynchronously and on multiple threads. TArray<FLinearColor> UniqueColors = GetUniqueColors(Pixels, SourceTexture->GetWidth(), SourceTexture->GetHeight()); if(UniqueColors.Num() > 0) { // 4. Create Material ID collection from unique colors FMaterialIDCollection CachedMaterialIDCollection; UE_LOGF(LogData, Log, "T_ExtractMaterialIds : ExecAsyc : UniqueColors : Count : %i", UniqueColors.Num()); for(int i = 0; i < UniqueColors.Num(); i++) { auto Color = UniqueColors[i]; CachedMaterialIDCollection.Infos.Add(FMaterialIDInfo(i, Color.ToFColor(false) ,Color)); } // 5. Convert the data in raw buffer. // So that we can cache it for the next time. const auto ElementSize = sizeof(FMaterialIDInfo); const int32 NumberOfElements = CachedMaterialIDCollection.Infos.Num(); int32 DataSize = ElementSize * NumberOfElements; // Make a copy of the data. uint8* Buffer = new uint8[DataSize]; FMemory::Memcpy(Buffer, CachedMaterialIDCollection.Infos.GetData(), DataSize ); // 6. Cache the data by converting it to blob and passing it to our Blobber. BufferDescriptor Desc; Desc.Format = BufferFormat::Byte; Desc.Type = BufferType::Generic; Desc.Name = "MaterialIDInfos"; Desc.Width = ElementSize; Desc.Height = NumberOfElements; Desc.ItemsPerPoint = 1; HashType FinalHash = DataUtil::Hash(Buffer, DataSize); auto Hash = std::make_shared<CHash>(FinalHash, true); RawBufferPtr RawBufferPtr = std::make_shared<RawBuffer>(Buffer, DataSize, Desc, Hash); Device* Device = TextureGraphEngine::GetDeviceManager()->GetDevice(DeviceType::Mem); auto Blob = TextureGraphEngine::GetBlobber()->Create(Device, RawBufferPtr); auto JobHash = Job::Hash(); auto FinalBlob = TextureGraphEngine::GetBlobber()->AddResult(JobHash, Blob); // Record the loaded blob under the job JobHash so it is cached TextureGraphEngine::GetBlobber()->UpdateBlobHash(JobHash->Value(), Blob); // If existing collection is not same. if(CachedMaterialIDCollection.HashValue() != MaterialIDCollection.HashValue()) { // 7. Clear the existing ids MaterialIDCollection.Infos.Empty(); MaterialIDMaskInfo.Empty(); ActiveColorsCount = 0; for(int i = 0; i < CachedMaterialIDCollection.Infos.Num(); i++) { MaterialIDCollection.Infos.Add(CachedMaterialIDCollection.Infos[i]); } // 8. Create Material ID Mask info used to active/deactive colors // Clear existing Ids for(const FMaterialIDInfo& MatIdInfo : MaterialIDCollection.Infos) { MaterialIDMaskInfo.Add(FMaterialIDMaskInfo(MatIdInfo.Id, MatIdInfo.RGBColor)); UE_LOGF(LogData, Log, "FoundColor R :%f, G :%f, B :%f, ColorName : %ls", MatIdInfo.SrgbLinearColor.R, MatIdInfo.SrgbLinearColor.G, MatIdInfo.SrgbLinearColor.B, *ColorUtil::GetColorName(MatIdInfo.SrgbLinearColor)); } } } else { MaterialIDCollection.Infos.Empty(); MaterialIDMaskInfo.Empty(); ActiveColorsCount = 0; } } EndNative(); SetPromise(0); return 0; })
```

<a id="sym-824259"></a>

## Job_ExtractMaterialIds::ExecAsync::__anon46f5e11b0302

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.cpp, строка 493 · function

```
Job_ExtractMaterialIds::ExecAsync::__anon46f5e11b0302()
```

Лямбда AST · строки 493–495

```
492 Захват лямбды — [this]
494 Возвращает PromiseUtil::OnGameThread()
```

<a id="sym-824260"></a>

## Job_ExtractMaterialIds::ExecAsync::__anon46f5e11b0402

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.cpp, строка 497 · function

```
Job_ExtractMaterialIds::ExecAsync::__anon46f5e11b0402()
```

Лямбда AST · строки 497–499

```
496 Захват лямбды — [this]
498 Возвращает SourceTexture->OnFinalise()
```

<a id="sym-824261"></a>

## Job_ExtractMaterialIds::ExecAsync::__anon46f5e11b0502

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.cpp, строка 501 · function

```
Job_ExtractMaterialIds::ExecAsync::__anon46f5e11b0502()
```

Лямбда AST · строки 501–509

```
500 Захват лямбды — [this]
502 Объявляет — auto Blob = SourceTexture->GetTile(0, 0);
503 Вызывает check(Blob)
505 Возвращает Blob->Raw()
```

<a id="sym-824262"></a>

## Job_ExtractMaterialIds::ExecAsync::__anon46f5e11b0602

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.cpp, строка 511 · function

```
Job_ExtractMaterialIds::ExecAsync::__anon46f5e11b0602(RawBufferPtr BufferPtr)
```

Лямбда AST · строки 511–604

```
510 Захват лямбды — [this]
512 Объявляет — TArray<FLinearColor> Pixels;
513 Вызывает BufferPtr->GetAsLinearColor(Pixels)
515 Если (Pixels.Num() > 0)
519   Объявляет — TArray<FLinearColor> UniqueColors = GetUniqueColors(Pixels, SourceTexture->GetWidth(), SourceTexture->GetHeight());
521   Если (UniqueColors.Num() > 0)
524     Объявляет — FMaterialIDCollection CachedMaterialIDCollection;
526     Вызывает UE_LOGF(LogData, Log, "T_ExtractMaterialIds : ExecAsyc : UniqueColors : Count : %i", UniqueColors.Num())
528     Цикл — for(int i = 0; i < UniqueColors.Num(); i++)
530       Объявляет — auto Color = UniqueColors[i];
531       Вызывает CachedMaterialIDCollection.Infos.Add(FMaterialIDInfo(i, Color.ToFColor(false) ,Color))
536     Объявляет — const auto ElementSize = sizeof(FMaterialIDInfo);
537     Объявляет — const int32 NumberOfElements = CachedMaterialIDCollection.Infos.Num();
538     Объявляет — int32 DataSize = ElementSize * NumberOfElements;
541     Объявляет — uint8* Buffer = new uint8[DataSize];
542     Вызывает FMemory::Memcpy(Buffer, CachedMaterialIDCollection.Infos.GetData(), DataSize )
545     Объявляет — BufferDescriptor Desc;
546     Записывает в Desc.Format значение BufferFormat::Byte
547     Записывает в Desc.Type значение BufferType::Generic
548     Записывает в Desc.Name значение "MaterialIDInfos"
549     Записывает в Desc.Width значение ElementSize
550     Записывает в Desc.Height значение NumberOfElements
551     Записывает в Desc.ItemsPerPoint значение 1
553     Объявляет — HashType FinalHash = DataUtil::Hash(Buffer, DataSize);
554     Объявляет — auto Hash = std::make_shared<CHash>(FinalHash, true);
556     Объявляет — RawBufferPtr RawBufferPtr = std::make_shared<RawBuffer>(Buffer, DataSize, Desc, Hash);
558     Объявляет — Device* Device = TextureGraphEngine::GetDeviceManager()->GetDevice(DeviceType::Mem);
560     Объявляет — auto Blob = TextureGraphEngine::GetBlobber()->Create(Device, RawBufferPtr);
562     Объявляет — auto JobHash = Job::Hash();
563     Объявляет — auto FinalBlob = TextureGraphEngine::GetBlobber()->AddResult(JobHash, Blob);
566     Вызывает TextureGraphEngine::GetBlobber()->UpdateBlobHash(JobHash->Value(), Blob)
569     Если (CachedMaterialIDCollection.HashValue() != MaterialIDCollection.HashValue())
572       Вызывает MaterialIDCollection.Infos.Empty()
573       Вызывает MaterialIDMaskInfo.Empty()
574       Записывает в ActiveColorsCount значение 0
576       Цикл — for(int i = 0; i < CachedMaterialIDCollection.Infos.Num(); i++)
578         Вызывает MaterialIDCollection.Infos.Add(CachedMaterialIDCollection.Infos[i])
583       Перебор — for(const FMaterialIDInfo& MatIdInfo : MaterialIDCollection.Infos)
585         Вызывает MaterialIDMaskInfo.Add(FMaterialIDMaskInfo(MatIdInfo.Id, MatIdInfo.RGBColor))
587         Вызывает UE_LOGF(LogData, Log, "FoundColor R :%f, G :%f, B :%f, ColorName : %ls", MatIdInfo.SrgbLinearColor.R, MatIdInfo.SrgbLinearColor.G, MatIdInfo.SrgbLinearColor.B, *ColorUtil::GetColorName(MatIdInfo.SrgbLinearColor))
592   Иначе
594     Вызывает MaterialIDCollection.Infos.Empty()
595     Вызывает MaterialIDMaskInfo.Empty()
596     Записывает в ActiveColorsCount значение 0
600 Вызывает EndNative()
601 Вызывает SetPromise(0)
603 Возвращает 0
```

<a id="sym-824263"></a>

## T_ExtractMaterialIds::T_ExtractMaterialIds

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.cpp, строка 610 · function

```
T_ExtractMaterialIds::T_ExtractMaterialIds()
```

AST · строки 610–612

```
611 Пустое тело функции.
```

<a id="sym-824264"></a>

## T_ExtractMaterialIds::~T_ExtractMaterialIds

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.cpp, строка 614 · function

```
T_ExtractMaterialIds::~T_ExtractMaterialIds()
```

AST · строки 614–616

```
615 Пустое тело функции.
```

<a id="sym-824265"></a>

## T_ExtractMaterialIds::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.cpp, строка 618 · function

```
TiledBlobPtr T_ExtractMaterialIds::Create(MixUpdateCyclePtr InCycle,TiledBlobPtr InMaterialIDTexture,FMaterialIDCollection & MaterialIDInfoCollection,TArray<FMaterialIDMaskInfo> & InMaterialIDMaskInfo,int32 & ActiveColorsCount,int InTargetId)
```

AST · строки 618–630

```
621 Объявляет — TiledBlobPtr CombinedBlob = T_CombineTiledBlob::Create(InCycle, InMaterialIDTexture->GetDescriptor(), InTargetId, InMaterialIDTexture);
624 Объявляет — auto JobPtr = std::make_unique<Job_ExtractMaterialIds>(InTargetId, CombinedBlob, MaterialIDInfoCollection, InMaterialIDMaskInfo, ActiveColorsCount);
625 Вызывает JobPtr->AddArg(ARG_BLOB(InMaterialIDTexture, "SourceTexture"))
627 Вызывает InCycle->AddJob(InTargetId, std::move(JobPtr))
629 Возвращает CombinedBlob
```

<a id="sym-824266"></a>

## FMaterialIDInfo::FMaterialIDInfo

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 22 · function

```
FMaterialIDInfo::FMaterialIDInfo()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-824267"></a>

## FMaterialIDInfo::FMaterialIDInfo

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 24 · function

```
FMaterialIDInfo::FMaterialIDInfo(int32 InId,FColor InSrgbColor,FLinearColor InSrgbLinearColor)
```

AST · строки 24–29

```
26 Записывает в Id значение InId
27 Записывает в RGBColor значение InSrgbColor
28 Записывает в SrgbLinearColor значение InSrgbLinearColor
```

<a id="sym-824268"></a>

## FMaterialIDInfo::HashValue

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 40 · function

```
HashType FMaterialIDInfo::HashValue() const
```

AST · строки 40–50

```
42 Объявляет — std::vector<HashType> Hashes = { DataUtil::Hash_Simple(Id), DataUtil::Hash_Simple(RGBColor), DataUtil::Hash_Simple(SrgbLinearColor) };
49 Возвращает DataUtil::Hash(Hashes)
```

<a id="sym-824269"></a>

## FMaterialIDMaskInfo::FMaterialIDMaskInfo

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 58 · function

```
FMaterialIDMaskInfo::FMaterialIDMaskInfo()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-824270"></a>

## FMaterialIDMaskInfo::FMaterialIDMaskInfo

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 60 · function

```
FMaterialIDMaskInfo::FMaterialIDMaskInfo(const int32 InId,FColor InDisplayColor)
```

AST · строки 60–64

```
62 Записывает в MaterialIdReferenceId значение InId
63 Записывает в Color значение InDisplayColor
```

<a id="sym-824271"></a>

## FMaterialIDCollection::FMaterialIDCollection

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 81 · function

```
FMaterialIDCollection::FMaterialIDCollection()
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-824272"></a>

## FMaterialIDCollection::Num

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 86 · function

```
int32 FMaterialIDCollection::Num() const
```

Возвращает результат Infos.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает Infos.Num()
```

<a id="sym-824273"></a>

## FMaterialIDCollection::GetColor

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 91 · function

```
bool FMaterialIDCollection::GetColor(const int32 Id,FLinearColor & OutColor)
```

AST · строки 91–103

```
93 Перебор — for(const FMaterialIDInfo& MatIdInfo : Infos)
95   Если (MatIdInfo.Id == Id)
97     Записывает в OutColor значение MatIdInfo.SrgbLinearColor
98     Возвращает true
102 Возвращает false
```

<a id="sym-824274"></a>

## FMaterialIDCollection::HashValue

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 105 · function

```
HashType FMaterialIDCollection::HashValue() const
```

AST · строки 105–120

```
107 Если (Infos.Num() > 0)
109   Объявляет — std::vector<HashType> Hashes;
111   Перебор — for (const FMaterialIDInfo& MaterialIDInfo : Infos)
112     Вызывает Hashes.push_back(MaterialIDInfo.HashValue())
114   Возвращает DataUtil::Hash(Hashes)
116 Иначе
118   Возвращает DataUtil::GNullHash
```

<a id="sym-824275"></a>

## FMaterialIDCollection::GetColorName

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 122 · function

```
FString FMaterialIDCollection::GetColorName(const int32 Id)
```

AST · строки 122–129

```
124 Объявляет — FLinearColor FoundColor = FLinearColor::Black;
126 Вызывает GetColor(Id, FoundColor)
128 Возвращает ColorUtil::GetColorName(FoundColor)
```

<a id="sym-824276"></a>

## FMaterialIDCollection::GetIdInfo

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 131 · function

```
const FMaterialIDInfo * FMaterialIDCollection::GetIdInfo(int32 Id)
```

AST · строки 131–141

```
133 Объявляет — const FMaterialIDInfo* MaterialIDInfo = nullptr;
135 Если (Infos.Num() > 0 && Infos.Num() < Id)
137   Записывает в MaterialIDInfo значение &Infos[Id]
140 Возвращает MaterialIDInfo
```

<a id="sym-824277"></a>

## HSVBucket::HSVBucket

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 173 · prototype

```
HSVBucket::HSVBucket(int32 InHBucket,int32 InSBucket,int32 InVBucket)
```

[Разбор связанной реализации](symbols-0825.md#sym-824249)

<a id="sym-824278"></a>

## HSVBucket::Add

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 175 · prototype

```
void HSVBucket::Add(const FLinearColor Color,int H,int S,int V,FVector2f Position)
```

[Разбор связанной реализации](symbols-0825.md#sym-824250)

<a id="sym-824279"></a>

## HSVBucket::Add

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 176 · prototype

```
void HSVBucket::Add(HSVBucket Rhs)
```

[Разбор связанной реализации](symbols-0825.md#sym-824251)

<a id="sym-824280"></a>

## HSVBucket::GetBucket

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 177 · prototype

```
FIntVector3 HSVBucket::GetBucket(const FLinearColor Pixel,int & OutH,int & OutS,int & OutV)
```

[Разбор связанной реализации](symbols-0825.md#sym-824252)

<a id="sym-824281"></a>

## HSVBucket::GetColor

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 178 · prototype

```
FLinearColor HSVBucket::GetColor(FIntVector3 & OutHsv)
```

[Разбор связанной реализации](symbols-0825.md#sym-824253)

<a id="sym-824282"></a>

## HSVBucket::ShouldConsider

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 179 · prototype

```
bool HSVBucket::ShouldConsider(int32 Width,int32 Height)
```

[Разбор связанной реализации](symbols-0825.md#sym-824254)

<a id="sym-824283"></a>

## Job_ExtractMaterialIds::Job_ExtractMaterialIds

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 192 · prototype

```
UE_API Job_ExtractMaterialIds::Job_ExtractMaterialIds(int32 targetId,TiledBlobRef InSourceTexture,FMaterialIDCollection & MaterialIDInfoCollection,TArray<FMaterialIDMaskInfo> & InMaterialIDMaskInfo,int32 & ActiveColorsCount,UObject * InErrorOwner=nullptr,uint16 priority=(uint16)E_Priority::kHigh,uint64 id=0)
```

[Разбор связанной реализации](symbols-0825.md#sym-824255)

<a id="sym-824284"></a>

## Job_ExtractMaterialIds::GetDependencies

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 195 · function

```
void Job_ExtractMaterialIds::GetDependencies(JobPtrVec & prior,JobPtrVec & after,JobRunInfo runInfo)
```

AST · строки 195–195

```
195 Записывает в RunInfo значение runInfo
195 Вызывает Prev.clear()
```

<a id="sym-824285"></a>

## Job_ExtractMaterialIds::PrepareTargets

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 196 · function

```
AsyncPrepareResult Job_ExtractMaterialIds::PrepareTargets(JobBatch * batch)
```

Возвращает результат cti::make_ready_continuable с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-824286"></a>

## Job_ExtractMaterialIds::PrepareResources

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 197 · function

```
AsyncPrepareResult Job_ExtractMaterialIds::PrepareResources(JobBatch * batch)
```

Возвращает результат cti::make_ready_continuable с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-824287"></a>

## Job_ExtractMaterialIds::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 199 · function

```
int32 Job_ExtractMaterialIds::Exec()
```

AST · строки 199–199

```
199 Возвращает 0
```

<a id="sym-824288"></a>

## Job_ExtractMaterialIds::BindArgs_All

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 200 · function

```
cti::continuable<int32> Job_ExtractMaterialIds::BindArgs_All(JobRunInfo runInfo)
```

Возвращает результат cti::make_ready_continuable с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–200

```
200 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-824289"></a>

## Job_ExtractMaterialIds::UnbindArgs_All

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 201 · function

```
cti::continuable<int32> Job_ExtractMaterialIds::UnbindArgs_All(JobRunInfo runInfo)
```

Возвращает результат cti::make_ready_continuable с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–201

```
201 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-824290"></a>

## Job_ExtractMaterialIds::CanHandleTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 202 · function

```
bool Job_ExtractMaterialIds::CanHandleTiles() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 202–202

```
202 Возвращает false
```

<a id="sym-824291"></a>

## Job_ExtractMaterialIds::PreExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 204 · prototype

```
UE_API cti::continuable<int32> Job_ExtractMaterialIds::PreExecAsync(ENamedThreads::Type execThread,ENamedThreads::Type returnThread)
```

[Разбор связанной реализации](symbols-0825.md#sym-824256)

<a id="sym-824292"></a>

## Job_ExtractMaterialIds::ExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 205 · prototype

```
UE_API cti::continuable<int32> Job_ExtractMaterialIds::ExecAsync(ENamedThreads::Type ExecThread,ENamedThreads::Type ReturnThread)
```

[Разбор связанной реализации](symbols-0825.md#sym-824258)

<a id="sym-824293"></a>

## T_ExtractMaterialIds::T_ExtractMaterialIds

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 214 · prototype

```
UE_API T_ExtractMaterialIds::T_ExtractMaterialIds()
```

[Разбор связанной реализации](symbols-0825.md#sym-824263)

<a id="sym-824294"></a>

## T_ExtractMaterialIds::~T_ExtractMaterialIds

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 215 · prototype

```
UE_API T_ExtractMaterialIds::~T_ExtractMaterialIds()
```

[Разбор связанной реализации](symbols-0825.md#sym-824264)

<a id="sym-824295"></a>

## T_ExtractMaterialIds::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_ExtractMaterialIds.h, строка 221 · prototype

```
UE_API TiledBlobPtr T_ExtractMaterialIds::Create(MixUpdateCyclePtr InCycle,TiledBlobPtr MaterialIDTexture,FMaterialIDCollection & MaterialIDCollection,TArray<FMaterialIDMaskInfo> & InMaterialIDMaskInfo,int32 & ActiveColorsCount,int InTargetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824265)

<a id="sym-824296"></a>

## T_Filter::CreateEdgeDetect

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Filter.cpp, строка 16 · function

```
TiledBlobPtr T_Filter::CreateEdgeDetect(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,TiledBlobPtr SourceTexture,float Thickness,int32 InTargetId)
```

AST · строки 16–45

```
18 Если (!SourceTexture)
19   Возвращает TextureHelper::GetBlack()
21 Объявляет — RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_EdgeDetect>(TEXT("T_EdgeDetect"));
22 Вызывает check(RenderMaterial)
25 Объявляет — TiledBlobPtr CombinedBlob = T_CombineTiledBlob::Create(InCycle, SourceTexture->GetDescriptor(), InTargetId, SourceTexture);
26 Объявляет — float StepX = Thickness / (float)SourceTexture->GetWidth();
27 Объявляет — float StepY = Thickness / (float)SourceTexture->GetHeight();
29 Объявляет — BufferDescriptor Desc = BufferDescriptor::Combine(DesiredDesc, SourceTexture->GetDescriptor());
31 Объявляет — FTileInfo TileInfo;
32 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(InCycle->GetMix(), InTargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
33 Вызывает RenderJob ->AddArg(ARG_TILEINFO(TileInfo, "TileInfo")) ->AddArg(ARG_BLOB(CombinedBlob, "SourceTexture")) ->AddArg(ARG_FLOAT(Thickness, "Thickness"))
39 Объявляет — const FString Name = FString::Printf(TEXT("T_EdgeDetect.[%llu]"), InCycle->GetBatch()->GetBatchId());
41 Объявляет — TiledBlobPtr Result = RenderJob->InitResult(Name, &Desc);
42 Вызывает InCycle->AddJob(InTargetId, std::move(RenderJob))
44 Возвращает Result
```

<a id="sym-824297"></a>

## CreateWarp

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Filter.cpp, строка 48 · function

```
JobUPtr CreateWarp(FString Name,MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,TiledBlobPtr SourceTexture,TiledBlobPtr Mask,float Intensity,int32 InTargetId,BufferDescriptor & Desc)
```

AST · строки 48–74

```
52 Если (!Mask)
53   Записывает в Mask значение TextureHelper::GetWhite()
55 Объявляет — RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_Type>(Name);
56 Вызывает check(RenderMaterial)
59 Объявляет — TiledBlobPtr CombinedSourceTexture = T_CombineTiledBlob::Create(InCycle, SourceTexture->GetDescriptor(), InTargetId, SourceTexture);
60 Объявляет — TiledBlobPtr CombinedMask = T_CombineTiledBlob::Create(InCycle, Mask->GetDescriptor(), InTargetId, Mask);
61 Объявляет — BufferDescriptor CombinedDesc = BufferDescriptor::Combine(SourceTexture->GetDescriptor(), Mask->GetDescriptor());
62 Записывает в Desc значение BufferDescriptor::Combine(DesiredDesc, CombinedDesc)
64 Объявляет — FTileInfo TileInfo;
65 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(InCycle->GetMix(), InTargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
66 Вызывает RenderJob ->AddArg(ARG_TILEINFO(TileInfo, "TileInfo")) ->AddArg(ARG_BLOB(CombinedSourceTexture, "SourceTexture")) ->AddArg(ARG_BLOB(CombinedMask, "Mask")) ->AddArg(ARG_FLOAT(Intensity, "Intensity"))
73 Возвращает RenderJob
```

<a id="sym-824298"></a>

## T_Filter::CreateDirectionalWarp

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Filter.cpp, строка 76 · function

```
TiledBlobPtr T_Filter::CreateDirectionalWarp(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,TiledBlobPtr SourceTexture,TiledBlobPtr Mask,float Intensity,float AngleRad,int32 InTargetId)
```

AST · строки 76–93

```
78 Если (!SourceTexture)
79   Возвращает TextureHelper::GetBlack()
81 Объявляет — BufferDescriptor Desc;
82 Объявляет — JobUPtr RenderJob = CreateWarp<FSH_DirectionalWarp>(TEXT("T_DirectionalWarp"), InCycle, DesiredDesc, SourceTexture, Mask, Intensity, InTargetId, Desc);
83 Вызывает RenderJob ->AddArg(ARG_FLOAT(AngleRad, "AngleRad"))
87 Объявляет — const FString Name = FString::Printf(TEXT("T_DirectionalWarp.[%llu]"), InCycle->GetBatch()->GetBatchId());
89 Объявляет — TiledBlobPtr Result = RenderJob->InitResult(Name, &Desc);
90 Вызывает InCycle->AddJob(InTargetId, std::move(RenderJob))
92 Возвращает Result
```

<a id="sym-824299"></a>

## T_Filter::CreateNormalWarp

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Filter.cpp, строка 95 · function

```
TiledBlobPtr T_Filter::CreateNormalWarp(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,TiledBlobPtr SourceTexture,TiledBlobPtr Mask,float Intensity,int32 InTargetId)
```

AST · строки 95–108

```
97 Если (!SourceTexture)
98   Возвращает TextureHelper::GetBlack()
100 Объявляет — BufferDescriptor Desc;
101 Объявляет — JobUPtr RenderJob = CreateWarp<FSH_NormalWarp>(TEXT("T_NormalWarp"), InCycle, DesiredDesc, SourceTexture, Mask, Intensity, InTargetId, Desc);
102 Объявляет — const FString Name = FString::Printf(TEXT("T_NormalWarp.[%llu]"), InCycle->GetBatch()->GetBatchId());
104 Объявляет — TiledBlobPtr Result = RenderJob->InitResult(Name, &Desc);
105 Вызывает InCycle->AddJob(InTargetId, std::move(RenderJob))
107 Возвращает Result
```

<a id="sym-824300"></a>

## T_Filter::CreateSineWarp

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Filter.cpp, строка 110 · function

```
TiledBlobPtr T_Filter::CreateSineWarp(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,TiledBlobPtr SourceTexture,TiledBlobPtr Mask,float Intensity,float PhaseU,float PhaseV,int32 InTargetId)
```

AST · строки 110–128

```
112 Если (!SourceTexture)
113   Возвращает TextureHelper::GetBlack()
115 Объявляет — BufferDescriptor Desc;
116 Объявляет — JobUPtr RenderJob = CreateWarp<FSH_SineWarp>(TEXT("T_SineWarp"), InCycle, DesiredDesc, SourceTexture, Mask, Intensity, InTargetId, Desc);
117 Вызывает RenderJob ->AddArg(ARG_FLOAT(PhaseU, "PhaseU")) ->AddArg(ARG_FLOAT(PhaseV, "PhaseV"))
122 Объявляет — const FString Name = FString::Printf(TEXT("T_SineWarp.[%llu]"), InCycle->GetBatch()->GetBatchId());
124 Объявляет — TiledBlobPtr Result = RenderJob->InitResult(Name, &Desc);
125 Вызывает InCycle->AddJob(InTargetId, std::move(RenderJob))
127 Возвращает Result
```

<a id="sym-824301"></a>

## FSH_EdgeDetect::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Filter.h, строка 21 · prototype

```
FSH_EdgeDetect::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_EdgeDetect,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824302"></a>

## FSH_EdgeDetect::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Filter.h, строка 22 · prototype

```
FSH_EdgeDetect::SHADER_USE_PARAMETER_STRUCT(FSH_EdgeDetect,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824303"></a>

## FSH_DirectionalWarp::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Filter.h, строка 52 · prototype

```
FSH_DirectionalWarp::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_DirectionalWarp,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824304"></a>

## FSH_DirectionalWarp::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Filter.h, строка 53 · prototype

```
FSH_DirectionalWarp::SHADER_USE_PARAMETER_STRUCT(FSH_DirectionalWarp,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824305"></a>

## FSH_NormalWarp::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Filter.h, строка 74 · prototype

```
FSH_NormalWarp::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_NormalWarp,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824306"></a>

## FSH_NormalWarp::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Filter.h, строка 75 · prototype

```
FSH_NormalWarp::SHADER_USE_PARAMETER_STRUCT(FSH_NormalWarp,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824307"></a>

## FSH_SineWarp::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Filter.h, строка 95 · prototype

```
FSH_SineWarp::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_SineWarp,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824308"></a>

## FSH_SineWarp::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Filter.h, строка 96 · prototype

```
FSH_SineWarp::SHADER_USE_PARAMETER_STRUCT(FSH_SineWarp,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824309"></a>

## FSH_ErodeDilate::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Filter.h, строка 121 · prototype

```
FSH_ErodeDilate::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_ErodeDilate,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824310"></a>

## FSH_ErodeDilate::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Filter.h, строка 122 · prototype

```
FSH_ErodeDilate::SHADER_USE_PARAMETER_STRUCT(FSH_ErodeDilate,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824311"></a>

## T_Filter::CreateEdgeDetect

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Filter.h, строка 144 · prototype

```
UE_API TiledBlobPtr T_Filter::CreateEdgeDetect(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,TiledBlobPtr SourceTexture,float Thickness,int32 InTargetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824296)

Комментарий исходника

```

Static functions
```

<a id="sym-824312"></a>

## T_Filter::CreateDirectionalWarp

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Filter.h, строка 145 · prototype

```
UE_API TiledBlobPtr T_Filter::CreateDirectionalWarp(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,TiledBlobPtr SourceTexture,TiledBlobPtr Mask,float Intensity,float AngleRad,int32 InTargetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824298)

<a id="sym-824313"></a>

## T_Filter::CreateNormalWarp

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Filter.h, строка 146 · prototype

```
UE_API TiledBlobPtr T_Filter::CreateNormalWarp(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,TiledBlobPtr SourceTexture,TiledBlobPtr Mask,float Intensity,int32 InTargetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824299)

<a id="sym-824314"></a>

## T_Filter::CreateSineWarp

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Filter.h, строка 147 · prototype

```
UE_API TiledBlobPtr T_Filter::CreateSineWarp(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredDesc,TiledBlobPtr SourceTexture,TiledBlobPtr Mask,float Intensity,float PhaseU,float PhaseV,int32 InTargetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824300)

<a id="sym-824315"></a>

## T_FlatColorTexture::GetFlatColorDesc

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_FlatColorTexture.cpp, строка 15 · function

```
BufferDescriptor T_FlatColorTexture::GetFlatColorDesc(FString name,BufferFormat InBufferFormat)
```

AST · строки 15–27

```
17 Объявляет — BufferDescriptor Desc;
19 Записывает в Desc.Name значение name
20 Записывает в Desc.Format значение InBufferFormat
21 Записывает в Desc.ItemsPerPoint значение 4
22 Записывает в Desc.Width значение 1
23 Записывает в Desc.Height значение 1
24 Записывает в Desc.bMipMaps значение false
26 Возвращает Desc
```

<a id="sym-824316"></a>

## T_FlatColorTexture::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_FlatColorTexture.cpp, строка 29 · function

```
TiledBlobPtr T_FlatColorTexture::Create(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredOutputDesc,FLinearColor Color,int InTargetId)
```

AST · строки 29–65

```
31 Объявляет — const RenderMaterial_FXPtr SimpleColor = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_FlatColorTexture>(TEXT("T_FlatColorTexture"));
33 Вызывает check(SimpleColor)
35 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(InCycle->GetMix(), InTargetId, std::static_pointer_cast<BlobTransform>(SimpleColor));
37 Объявляет — BufferDescriptor Desc;
39 Записывает в Desc.Width значение InCycle->GetMix()->GetNumXTiles()
40 Записывает в Desc.Height значение InCycle->GetMix()->GetNumYTiles()
41 Записывает в Desc.Format значение BufferFormat::Byte
42 Записывает в Desc.ItemsPerPoint значение 4
43 Записывает в Desc.bMipMaps значение false
45 Объявляет — BufferDescriptor OutputDesc = BufferDescriptor::Combine(Desc, DesiredOutputDesc);
46 Если (OutputDesc.Format == BufferFormat::Byte)
48   Записывает в OutputDesc.bIsSRGB значение true
51 Записывает в OutputDesc.DefaultValue значение Color
53 Вызывает RenderJob->AddArg(ARG_LINEAR_COLOR(Color, "Color")) ->AddArg(WithUnbounded(ARG_INT(OutputDesc.ItemsPerPoint,"ItemsPerPoint"))) ->AddArg(WithUnbounded(ARG_INT(OutputDesc.Height, "Height"))) ->AddArg(WithUnbounded(ARG_INT(OutputDesc.Width, "Width"))) ->AddArg(WithUnbounded(ARG_INT((int32)OutputDesc.Format, "Format"))) ->AddArg(WithUnbounded(ARG_INT((int32)OutputDesc.bMipMaps, "MipMaps")))
60 Объявляет — auto JobResult = RenderJob->InitResult(SimpleColor->GetName(), &OutputDesc);
62 Вызывает InCycle->AddJob(InTargetId, std::move(RenderJob))
64 Возвращает JobResult
```

<a id="sym-824317"></a>

## FSH_FlatColorTexture::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_FlatColorTexture.h, строка 19 · prototype

```
FSH_FlatColorTexture::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_FlatColorTexture,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824318"></a>

## FSH_FlatColorTexture::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_FlatColorTexture.h, строка 20 · prototype

```
FSH_FlatColorTexture::SHADER_USE_PARAMETER_STRUCT(FSH_FlatColorTexture,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824319"></a>

## T_FlatColorTexture::GetFlatColorDesc

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_FlatColorTexture.h, строка 39 · prototype

```
UE_API BufferDescriptor T_FlatColorTexture::GetFlatColorDesc(FString name,BufferFormat InBufferFormat=BufferFormat::Byte)
```

[Разбор связанной реализации](symbols-0825.md#sym-824315)

Комментарий исходника

```

Static functions
```

<a id="sym-824320"></a>

## T_FlatColorTexture::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_FlatColorTexture.h, строка 40 · prototype

```
UE_API TiledBlobPtr T_FlatColorTexture::Create(MixUpdateCyclePtr InCycle,BufferDescriptor DesiredOutputDesc,FLinearColor Color,int InTargetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824316)

<a id="sym-824321"></a>

## T_Invert::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Invert.cpp, строка 13 · function

```
TiledBlobPtr T_Invert::Create(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,TiledBlobPtr Source,float MaxValue,int32 TargetId,bool bIncludeAlpha,bool bClamp)
```

AST · строки 13–36

```
15 Объявляет — FSH_Invert::FPermutationDomain PermutationVector;
16 Вызывает PermutationVector.Set<FSH_Invert::FInvertIncludeAlpha>(bIncludeAlpha)
17 Вызывает PermutationVector.Set<FSH_Invert::FInvertClamp>(bClamp)
19 Объявляет — RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_Invert>(TEXT("T_Invert"), PermutationVector);
20 Вызывает check(RenderMaterial)
22 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(Cycle->GetMix(), TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
23 Вызывает RenderJob ->AddArg(ARG_BLOB(Source, "SourceTexture")) ->AddArg(ARG_FLOAT(MaxValue, "MaxValue")) ->AddArg(WithUnbounded(ARG_BOOL(bIncludeAlpha, "IncludeAlpha"))) ->AddArg(WithUnbounded(ARG_BOOL(bClamp, "Clamp")))
30 Объявляет — FString Name = TEXT("Invert");
32 Объявляет — TiledBlobPtr Result = RenderJob->InitResult(Name, &DesiredOutputDesc);
33 Вызывает Cycle->AddJob(TargetId, std::move(RenderJob))
35 Возвращает Result
```

<a id="sym-824322"></a>

## FSH_Invert::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Invert.h, строка 18 · prototype

```
FSH_Invert::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_Invert,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824323"></a>

## FSH_Invert::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Invert.h, строка 19 · prototype

```
FSH_Invert::SHADER_USE_PARAMETER_STRUCT(FSH_Invert,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824324"></a>

## FSH_Invert::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Invert.h, строка 32 · function

```
bool FSH_Invert::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 32–35

```
34 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824325"></a>

## FSH_Invert::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Invert.h, строка 36 · function

```
void FSH_Invert::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & params,FShaderCompilerEnvironment & env)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-824326"></a>

## T_Invert::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Invert.h, строка 45 · prototype

```
UE_API TiledBlobPtr T_Invert::Create(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,TiledBlobPtr Source,float MaxValue,int32 TargetId,bool bIncludeAlpha,bool bClamp)
```

[Разбор связанной реализации](symbols-0825.md#sym-824321)

Комментарий исходника

```

Static functions
```

<a id="sym-824327"></a>

## FLevels::SetHigh

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 14 · function

```
bool FLevels::SetHigh(float InValue)
```

AST · строки 14–24

```
16 Объявляет — float NewValue = std::min(1.f, std::max(InValue, Low));
17 Если (NewValue != High)
19   Объявляет — float CurveExponent = EvalMidExponent();
20   Записывает в High значение NewValue
21   Возвращает SetMidFromMidExponent(CurveExponent)
23 Возвращает false
```

<a id="sym-824328"></a>

## FLevels::SetLow

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 26 · function

```
bool FLevels::SetLow(float InValue)
```

AST · строки 26–36

```
28 Объявляет — float NewValue = std::max(0.f, std::min(InValue, High));
29 Если (NewValue != Low)
31   Объявляет — float CurveExponent = EvalMidExponent();
32   Записывает в Low значение NewValue
33   Возвращает SetMidFromMidExponent(CurveExponent)
35 Возвращает false
```

<a id="sym-824329"></a>

## FLevels::SetMid

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 38 · function

```
bool FLevels::SetMid(float InValue)
```

AST · строки 38–47

```
40 Объявляет — float NewValue = std::max(Low, std::min(InValue, High));
41 Если (NewValue != Mid)
43   Записывает в Mid значение NewValue
44   Возвращает true
46 Возвращает false
```

<a id="sym-824330"></a>

## FLevels::EvalRange

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 49 · function

```
float FLevels::EvalRange(float Val) const
```

AST · строки 49–52

```
51 Возвращает std::max(0.f, std::min((Val - Low)/(High - Low), 1.f))
```

<a id="sym-824331"></a>

## FLevels::EvalRangeInv

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 53 · function

```
float FLevels::EvalRangeInv(float Val) const
```

AST · строки 53–56

```
55 Возвращает Val * (High - Low) + Low
```

<a id="sym-824332"></a>

## FLevels::EvalMidExponent

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 58 · function

```
float FLevels::EvalMidExponent() const
```

AST · строки 58–66

```
62 Объявляет — float MidRanged = EvalRange(Mid);
63 Записывает в MidRanged значение std::max(0.001f, std::min(9.999f, MidRanged))
65 Возвращает log(0.5) / log(MidRanged)
```

<a id="sym-824333"></a>

## FLevels::SetMidFromMidExponent

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 68 · function

```
bool FLevels::SetMidFromMidExponent(float InExponent)
```

AST · строки 68–80

```
72 Объявляет — float NewValue = EvalRangeInv(pow(0.5, 1.0/InExponent));
74 Если (NewValue != Mid)
76   Записывает в Mid значение NewValue
77   Возвращает true
79 Возвращает false
```

<a id="sym-824334"></a>

## FLevels::InitFromLowMidHigh

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 82 · function

```
void FLevels::InitFromLowMidHigh(float LowValue,float MidValue,float HighValue,float OutLowValue,float OutHighValue)
```

AST · строки 82–92

```
84 Записывает в Low значение std::max(0.0f, LowValue)
85 Записывает в Mid значение MidValue
86 Записывает в High значение std::min(1.0f, HighValue)
88 Записывает в OutLow значение OutLowValue
89 Записывает в OutHigh значение OutHighValue
91 Записывает в IsAutoLevels значение false
```

<a id="sym-824335"></a>

## FLevels::InitFromAutoLevels

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 94 · function

```
void FLevels::InitFromAutoLevels(float InMidPercentage)
```

AST · строки 94–98

```
96 Записывает в IsAutoLevels значение true
97 Записывает в MidPercentage значение std::min(std::max(0.0f, InMidPercentage), 1.0f)
```

<a id="sym-824336"></a>

## FLevels::InitFromHistogramScan

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 100 · function

```
void FLevels::InitFromHistogramScan(float InPosition,float InContrast)
```

AST · строки 100–121

```
109 Объявляет — float P = 1.0f - FMath::Clamp(InPosition, 0, 1);
111 Объявляет — float C = (1.0 - FMath::Clamp(InContrast, 0, 1)) * 0.5f;
112 Объявляет — float D = 1.0f - FMath::Abs(0.5f - P) * 2.0f;
113 Объявляет — float ScaledC = C * D;
115 Записывает в Low значение P - ScaledC
116 Записывает в High значение P + ScaledC
118 Записывает в Mid значение Low + (High - Low) * 0.5f
120 Записывает в IsAutoLevels значение false
```

<a id="sym-824337"></a>

## FLevels::InitFromHistogramRange

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 123 · function

```
void FLevels::InitFromHistogramRange(float InPosition,float InRange)
```

AST · строки 123–134

```
127 Объявляет — float range = FMath::Clamp(InRange, 0.0f, 1.0f) * 0.5f;
128 Объявляет — float pos = FMath::Clamp(InPosition, 0.0f, 1.0f);
130 Записывает в OutLow значение FMath::Clamp(pos - range, 0.0f, 1.0f)
131 Записывает в OutHigh значение FMath::Clamp(pos + range, 0.0f, 1.0f)
133 Записывает в IsAutoLevels значение false
```

<a id="sym-824338"></a>

## RenderMaterial_FX_Levels::RenderMaterial_FX_Levels

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 143 · prototype

```
RenderMaterial_FX_Levels::RenderMaterial_FX_Levels(FString InName,FxMaterialPtr InMaterial,const FLevelsPtr & InLevels)
```

[Разбор связанной реализации](symbols-0825.md#sym-824342)

<a id="sym-824339"></a>

## RenderMaterial_FX_Levels::PrepareResources

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 146 · prototype

```
AsyncPrepareResult RenderMaterial_FX_Levels::PrepareResources(const TransformArgs & Args)
```

[Разбор связанной реализации](symbols-0825.md#sym-824344)

<a id="sym-824340"></a>

## RenderMaterial_FX_Levels::DuplicateInstance

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 147 · prototype

```
BlobTransformPtr RenderMaterial_FX_Levels::DuplicateInstance(FString InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-824341"></a>

## RenderMaterial_FX_Levels::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 149 · prototype

```
AsyncTransformResultPtr RenderMaterial_FX_Levels::Exec(const TransformArgs & Args)
```

[Разбор связанной реализации](symbols-0825.md#sym-824346)

<a id="sym-824342"></a>

## RenderMaterial_FX_Levels::RenderMaterial_FX_Levels

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 153 · function

```
RenderMaterial_FX_Levels::RenderMaterial_FX_Levels(FString InName,FxMaterialPtr InMaterial,const FLevelsPtr & InLevels)
```

AST · строки 153–158

```
153 Инициализирует — : RenderMaterial_FX(InName, InMaterial), Levels(InLevels)
156 Пустое тело функции.
```

<a id="sym-824343"></a>

## RenderMaterial_FX_Levels::~RenderMaterial_FX_Levels

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 160 · function

```
RenderMaterial_FX_Levels::~RenderMaterial_FX_Levels()
```

AST · строки 160–163

```
161 Пустое тело функции.
```

<a id="sym-824344"></a>

## RenderMaterial_FX_Levels::PrepareResources

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 165 · function

```
AsyncPrepareResult RenderMaterial_FX_Levels::PrepareResources(const TransformArgs & Args)
```

Возвращает результат Super::PrepareResources с аргументами Args. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает Super::PrepareResources(Args)
```

<a id="sym-824345"></a>

## RenderMaterial_FX_Levels::DuplicateInstance

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 171 · function

```
std::shared_ptr<BlobTransform> RenderMaterial_FX_Levels::DuplicateInstance(FString InName)
```

AST · строки 171–181

```
173 Если (InName.IsEmpty())
174   Записывает в InName значение Name
176 Вызывает check(FXMaterial)
177 Объявляет — FxMaterialPtr Clone = FXMaterial->Clone();
178 Вызывает check(Clone)
180 Возвращает std::static_pointer_cast<BlobTransform>(std::make_shared<RenderMaterial_FX_Levels>(InName, Clone, Levels))
```

<a id="sym-824346"></a>

## RenderMaterial_FX_Levels::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 183 · function

```
AsyncTransformResultPtr RenderMaterial_FX_Levels::Exec(const TransformArgs & Args)
```

AST · строки 183–203

```
185 Если (Levels->IsAutoLevels)
187   Объявляет — float Low = Levels->HistogramData.HistogramData[256 + 2].X;
188   Объявляет — float High = Levels->HistogramData.HistogramData[256 + 3].X;
189   Объявляет — float Mid = Levels->MidPercentage * (High - Low) + Low;
192   Записывает в Levels->Low значение Low
193   Записывает в Levels->High значение High
194   Записывает в Levels->Mid значение Mid
197   Вызывает SetFloat(TEXT("LowValue"), Low)
198   Вызывает SetFloat(TEXT("MidValue"), Mid)
199   Вызывает SetFloat(TEXT("HighValue"), High)
202 Возвращает Super::Exec(Args)
```

<a id="sym-824347"></a>

## Job_Levels::Job_Levels

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 214 · prototype

```
Job_Levels::Job_Levels(UMixInterface * InMix,int32 targetId,BlobTransformPtr InTransform,TiledBlobRef InHistogram,const FLevelsPtr & InLevels,UObject * InErrorOwner=nullptr,uint16 priority=(uint16)E_Priority::kHigh,uint64 id=0)
```

[Разбор связанной реализации](symbols-0825.md#sym-824349)

<a id="sym-824348"></a>

## Job_Levels::PreExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 218 · prototype

```
cti::continuable<int32> Job_Levels::PreExecAsync(ENamedThreads::Type execThread,ENamedThreads::Type returnThread)
```

[Разбор связанной реализации](symbols-0825.md#sym-824350)

<a id="sym-824349"></a>

## Job_Levels::Job_Levels

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 221 · function

```
Job_Levels::Job_Levels(UMixInterface * InMix,int32 targetId,BlobTransformPtr InTransform,TiledBlobRef InSourceHistogram,const FLevelsPtr & InLevels,UObject * InErrorOwner,uint16 priority,uint64 id)
```

AST · строки 221–228

```
223 Инициализирует — : Job(InMix, targetId, InTransform, InErrorOwner, priority) , Histogram(InSourceHistogram) , Levels(InLevels)
227 Записывает в DeviceNativeTask::Name значение TEXT("Levels")
```

<a id="sym-824350"></a>

## Job_Levels::PreExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 230 · function

```
cti::continuable<int32> Job_Levels::PreExecAsync(ENamedThreads::Type execThread,ENamedThreads::Type returnThread)
```

AST с фрагментами · строки 230–287

```
243 Если (!Levels->IsAutoLevels)
245   Возвращает cti::make_ready_continuable(0)
249 Объявляет — BlobRef HistoBuffer = Histogram->GetTile(0,0);
250 Если (HistoBuffer)
260   Возвращает HistoBuffer->GetBufferRef()->GetRawOrMaketIt().then([this](RawBufferPtr Raw) { // TODO: This should NOT happen ? if (!Raw) { check(Raw) return cti::make_ready_continuable(0); } check(Raw->GetDescriptor().Width == 256) check(Raw->GetDescriptor().Height == 2) check(Raw->GetDescriptor().Size() == Raw->GetLength()) check(Raw->HasData()) int32 NumBins = 256; int32 NumMetaBins = 5; const uint8* RawData = Raw->GetData(); if (RawData) { Levels->HistogramData.HistogramData.Append((FVector4f*)RawData, (NumBins + NumMetaBins)); } return cti::make_ready_continuable(0); })
286 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-824351"></a>

## Job_Levels::PreExecAsync::__anonedc4b3fc0102

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 261 · function

```
Job_Levels::PreExecAsync::__anonedc4b3fc0102(RawBufferPtr Raw)
```

Лямбда AST с фрагментами · строки 261–281

```
260 Захват лямбды — [this]
263 Если (!Raw)
265   Фрагмент с неоднозначным синтаксисом — check(Raw)
266   Возвращает cti::make_ready_continuable(0)
268 Вызывает check(Raw->GetDescriptor().Width == 256)
269 Вызывает check(Raw->GetDescriptor().Height == 2)
270 Вызывает check(Raw->GetDescriptor().Size() == Raw->GetLength())
271 Вызывает check(Raw->HasData())
273 Объявляет — int32 NumBins = 256;
274 Объявляет — int32 NumMetaBins = 5;
275 Объявляет — const uint8* RawData = Raw->GetData();
276 Если (RawData)
278   Вызывает Levels->HistogramData.HistogramData.Append((FVector4f*)RawData, (NumBins + NumMetaBins))
280 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-824352"></a>

## T_Levels::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.cpp, строка 290 · function

```
TiledBlobPtr T_Levels::Create(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,TiledBlobPtr Source,const FLevelsPtr & InLevels,int32 TargetId)
```

AST с фрагментами · строки 290–351

```
292 Объявляет — bool NeedsConvertToGrayscale = (Source->GetDescriptor().ItemsPerPoint > 1) ;
294 Если (!Source)
296   Возвращает TextureHelper::GBlack
299 Объявляет — bool bNeedHistogramRaw = false;
300 Объявляет — TiledBlobPtr Histogram = TextureHelper::GBlack;
302 Если (InLevels->IsAutoLevels)
304   Записывает в bNeedHistogramRaw значение true
305   Записывает в Histogram значение T_TextureHistogram::Create(Cycle, Source, TargetId)
308 Если (!Histogram)
310   Записывает в Histogram значение TextureHelper::GBlack
311   Записывает в bNeedHistogramRaw значение false
314 Объявляет — FSH_Levels::FPermutationDomain PermutationVector;
315 Вызывает PermutationVector.Set<FSH_Levels::FConvertToGrayscale>(NeedsConvertToGrayscale)
316 Вызывает PermutationVector.Set<FSH_Levels::FIsAutoLevels>(InLevels->IsAutoLevels)
318 Объявляет — std::shared_ptr<FxMaterial_Normal<VSH_Simple, FSH_Levels>> Mat = std::make_shared<FxMaterial_Normal<VSH_Simple, FSH_Levels>>(typename VSH_Simple::FPermutationDomain(), PermutationVector);
321 Объявляет — const RenderMaterial_FXPtr RenderMaterial = std::make_shared<RenderMaterial_FX_Levels>(TEXT("T_Levels"), Mat, InLevels);
322 Вызывает check(RenderMaterial)
324 Объявляет — float OutputRange = FMath::Clamp(InLevels->OutHigh - InLevels->OutLow, 0.0f, 1.0f);
326 Объявляет — JobUPtr RenderJob = std::make_unique<Job_Levels>(Cycle->GetMix(), TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial), Histogram, InLevels);
327 Вызывает RenderJob ->AddArg(ARG_BLOB(Source, "SourceTexture")) ->AddArg(ARG_FLOAT(InLevels->Low, "LowValue")) ->AddArg(ARG_FLOAT(InLevels->High, "HighValue")) ->AddArg(ARG_FLOAT(InLevels->Mid, "MidValue")) ->AddArg(ARG_FLOAT(float(InLevels->IsAutoLevels), "DoAutoLevel")) ->AddArg(ARG_FLOAT(InLevels->MidPercentage, "MidPercentage")) ->AddArg(ARG_FLOAT(InLevels->OutLow, "OutLow")) ->AddArg(ARG_FLOAT(InLevels->OutHigh, "OutHigh")) ->AddArg(ARG_FLOAT(OutputRange, "OutputRange")) ->AddArg(WithIgnoreDesc(std::make_shared<JobArg_Blob>(JobArg_Blob(Histogram, "Histogram").WithNotHandleTiles())))
341 Если (DesiredOutputDesc.Format == BufferFormat::Auto)
343   Записывает в DesiredOutputDesc.Format значение Source->GetDescriptor().Format
346 Объявляет — TiledBlobPtr Result = RenderJob->InitResult(TEXT("Levels"), &DesiredOutputDesc);
347 Вызывает Cycle->AddJob(TargetId, std::move(RenderJob))
349 Возвращает Result
```

<a id="sym-824353"></a>

## FSH_Levels::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.h, строка 19 · prototype

```
FSH_Levels::SHADER_USE_PARAMETER_STRUCT(FSH_Levels,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824354"></a>

## FSH_Levels::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.h, строка 20 · prototype

```
FSH_Levels::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_Levels,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824355"></a>

## FSH_Levels::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.h, строка 40 · function

```
bool FSH_Levels::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 40–43

```
42 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824356"></a>

## FSH_Levels::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.h, строка 44 · function

```
void FSH_Levels::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & params,FShaderCompilerEnvironment & env)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-824357"></a>

## FLevels::SetLow

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.h, строка 76 · prototype

```
UE_API bool FLevels::SetLow(float InValue)
```

[Разбор связанной реализации](symbols-0825.md#sym-824328)

<a id="sym-824358"></a>

## FLevels::SetMid

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.h, строка 77 · prototype

```
UE_API bool FLevels::SetMid(float InValue)
```

[Разбор связанной реализации](symbols-0825.md#sym-824329)

<a id="sym-824359"></a>

## FLevels::SetHigh

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.h, строка 78 · prototype

```
UE_API bool FLevels::SetHigh(float InValue)
```

[Разбор связанной реализации](symbols-0825.md#sym-824327)

<a id="sym-824360"></a>

## FLevels::EvalRange

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.h, строка 81 · prototype

```
UE_API float FLevels::EvalRange(float Val) const
```

[Разбор связанной реализации](symbols-0825.md#sym-824330)

Комментарий исходника

```
Eval Low-High range mapping on value
```

<a id="sym-824361"></a>

## FLevels::EvalRangeInv

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.h, строка 83 · prototype

```
UE_API float FLevels::EvalRangeInv(float Val) const
```

[Разбор связанной реализации](symbols-0825.md#sym-824331)

Комментарий исходника

```
Eval reverse Low-High range mapping on value
```

<a id="sym-824362"></a>

## FLevels::EvalMidExponent

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.h, строка 86 · prototype

```
UE_API float FLevels::EvalMidExponent() const
```

[Разбор связанной реализации](symbols-0825.md#sym-824332)

Комментарий исходника

```
Evaluate the MidExponent of the power curve applying the midpoint filter
```

<a id="sym-824363"></a>

## FLevels::SetMidFromMidExponent

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.h, строка 87 · prototype

```
UE_API bool FLevels::SetMidFromMidExponent(float InExponent)
```

[Разбор связанной реализации](symbols-0825.md#sym-824333)

<a id="sym-824364"></a>

## FLevels::InitFromLowMidHigh

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.h, строка 90 · prototype

```
UE_API void FLevels::InitFromLowMidHigh(float LowValue,float MidValue,float HighValue,float OutLow,float OutHigh)
```

[Разбор связанной реализации](symbols-0825.md#sym-824334)

Комментарий исходника

```
various init from different parameter set
```

<a id="sym-824365"></a>

## FLevels::InitFromAutoLevels

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.h, строка 91 · prototype

```
UE_API void FLevels::InitFromAutoLevels(float MidPercentage)
```

[Разбор связанной реализации](symbols-0825.md#sym-824335)

<a id="sym-824366"></a>

## FLevels::InitFromHistogramScan

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.h, строка 92 · prototype

```
UE_API void FLevels::InitFromHistogramScan(float InPosition,float InContrast)
```

[Разбор связанной реализации](symbols-0825.md#sym-824336)

<a id="sym-824367"></a>

## FLevels::InitFromHistogramRange

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.h, строка 93 · prototype

```
UE_API void FLevels::InitFromHistogramRange(float InPosition,float InRange)
```

[Разбор связанной реализации](symbols-0825.md#sym-824337)

<a id="sym-824368"></a>

## T_Levels::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Levels.h, строка 103 · prototype

```
UE_API TiledBlobPtr T_Levels::Create(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,TiledBlobPtr Source,const FLevelsPtr & Levels,int32 TargetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824352)

<a id="sym-824369"></a>

## T_MaterialIDMask::T_MaterialIDMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_MaterialIDMask.cpp, строка 10 · function

```
T_MaterialIDMask::T_MaterialIDMask()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-824370"></a>

## T_MaterialIDMask::~T_MaterialIDMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_MaterialIDMask.cpp, строка 14 · function

```
T_MaterialIDMask::~T_MaterialIDMask()
```

AST · строки 14–17

```
15 Пустое тело функции.
```

<a id="sym-824371"></a>

## T_MaterialIDMask::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_MaterialIDMask.cpp, строка 19 · function

```
TiledBlobPtr T_MaterialIDMask::Create(MixUpdateCyclePtr InCycle,TiledBlobPtr InMaterialIDTexture,const TArray<FLinearColor> & InActiveColors,const int32 & ActiveColorsCount,BufferDescriptor DesiredDesc,int InTargetId)
```

AST · строки 19–79

```
21 Объявляет — TArray<FVector4f>Buckets;
23 Вызывает Buckets.SetNum(HSVBucket::HBuckets * HSVBucket::SBuckets * HSVBucket::VBuckets)
25 Цикл — for (int i = 0; i < Buckets.Num(); i++)
27   Записывает в Buckets[i] значение FVector4f::Zero()
30 Цикл — for (int i = 0; i < ActiveColorsCount; i++)
32   Объявляет — int32 H, S, V;
33   Объявляет — FIntVector3 Bucket = HSVBucket::GetBucket(InActiveColors[i], H, S, V);
35   Объявляет — int BucketId = Bucket.X + Bucket.Y * HSVBucket::HBuckets + Bucket.Z * (HSVBucket::SBuckets * HSVBucket::HBuckets);
37   Вызывает check(BucketId >= 0 && BucketId < Buckets.Num())
39   Записывает в Buckets[BucketId] значение FVector4f(1, 0 ,0 ,0)
42 Объявляет — const RenderMaterial_FXPtr MaterialIDMaskMat = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_MaterialIDMask>(TEXT("T_MaterialIDMask"));
44 Вызывает check(MaterialIDMaskMat)
46 Объявляет — JobUPtr JobPtr = std::make_unique<Job>(InCycle->GetMix(), InTargetId, std::static_pointer_cast<BlobTransform>(MaterialIDMaskMat));
48 Вызывает JobPtr ->AddArg(ARG_BLOB(InMaterialIDTexture, "MaterialIDTexture")) ->AddArg(ARG_ARRAY(FVector4f, Buckets, "Buckets")) ->AddArg(ARG_ARRAY(FLinearColor, InActiveColors, "ActiveColors")) ->AddArg(ARG_INT(ActiveColorsCount, "ActiveColorsCount"))
54 Объявляет — BufferDescriptor Desc = DesiredDesc;
57 Если (Desc.Format == BufferFormat::Auto)
58   Записывает в Desc.Format значение BufferFormat::Byte
59 Если (Desc.ItemsPerPoint == 0)
60   Записывает в Desc.ItemsPerPoint значение 4
62 Записывает в Desc.DefaultValue значение FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)
64 Если (Desc.Width <= 0)
66   Записывает в Desc.Width значение InMaterialIDTexture->GetWidth()
69 Если (Desc.Height <= 0)
71   Записывает в Desc.Height значение InMaterialIDTexture->GetHeight()
74 Объявляет — auto Result = JobPtr->InitResult(MaterialIDMaskMat->GetName(), &Desc);
76 Вызывает InCycle->AddJob(InTargetId, std::move(JobPtr))
78 Возвращает Result
```

<a id="sym-824372"></a>

## FSH_MaterialIDMask::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_MaterialIDMask.h, строка 23 · prototype

```
FSH_MaterialIDMask::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_MaterialIDMask,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824373"></a>

## FSH_MaterialIDMask::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_MaterialIDMask.h, строка 24 · prototype

```
FSH_MaterialIDMask::SHADER_USE_PARAMETER_STRUCT(FSH_MaterialIDMask,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824374"></a>

## FSH_MaterialIDMask::SHADER_PARAMETER_TEXTURE

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_MaterialIDMask.h, строка 27 · function

```
FParameters, FSH_MaterialIDMask::SHADER_PARAMETER_TEXTURE(Texture2D,MaterialIDTexture)
```

Границы Ctags · строки 27–37

```
36 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824375"></a>

## FSH_MaterialIDMask::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_MaterialIDMask.h, строка 39 · function

```
void FSH_MaterialIDMask::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParams,FShaderCompilerEnvironment & InEnv)
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-824376"></a>

## T_MaterialIDMask::T_MaterialIDMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_MaterialIDMask.h, строка 51 · prototype

```
UE_API T_MaterialIDMask::T_MaterialIDMask()
```

[Разбор связанной реализации](symbols-0825.md#sym-824369)

<a id="sym-824377"></a>

## T_MaterialIDMask::~T_MaterialIDMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_MaterialIDMask.h, строка 52 · prototype

```
UE_API T_MaterialIDMask::~T_MaterialIDMask()
```

[Разбор связанной реализации](symbols-0825.md#sym-824370)

<a id="sym-824378"></a>

## T_MaterialIDMask::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_MaterialIDMask.h, строка 58 · prototype

```
UE_API TiledBlobPtr T_MaterialIDMask::Create(MixUpdateCyclePtr InCycle,TiledBlobPtr InMaterialIDTexture,const TArray<FLinearColor> & InActiveColors,const int32 & ActiveColorsCount,BufferDescriptor DesiredDesc,int InTargetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824371)

<a id="sym-824379"></a>

## CreateGenericOneInput

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.cpp, строка 37 · function

```
TiledBlobPtr CreateGenericOneInput(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Input,FString TransformName)
```

AST · строки 37–54

```
39 Объявляет — const RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_Type>(TransformName);
41 Вызывает check(RenderMaterial)
43 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(Cycle->GetMix(), TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
44 Вызывает RenderJob ->AddArg(ARG_BLOB(Input, "Input"))
48 Объявляет — const FString Name = FString::Printf(TEXT("Maths_OneInput_%s"), *TransformName);
50 Объявляет — TiledBlobPtr Result = RenderJob->InitResult(Name, &DesiredOutputDesc);
51 Вызывает Cycle->AddJob(TargetId, std::move(RenderJob))
53 Возвращает Result
```

<a id="sym-824380"></a>

## T_Maths_OneInput::CreateTrigonometry

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.cpp, строка 57 · function

```
TiledBlobPtr T_Maths_OneInput::CreateTrigonometry(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Input,ETrigFunction Function)
```

AST · строки 57–79

```
59 Выбор ветви — switch (Function)
61   Ветка ETrigFunction::Sin
62     Возвращает CreateGenericOneInput<FSH_Sin>(Cycle, DesiredOutputDesc, TargetId, Input, "T_Sin")
63   Ветка ETrigFunction::Cos
64     Возвращает CreateGenericOneInput<FSH_Cos>(Cycle, DesiredOutputDesc, TargetId, Input, "T_Cos")
65   Ветка ETrigFunction::Tan
66     Возвращает CreateGenericOneInput<FSH_Tan>(Cycle, DesiredOutputDesc, TargetId, Input, "T_Tan")
67   Ветка ETrigFunction::ASin
68     Возвращает CreateGenericOneInput<FSH_ASin>(Cycle, DesiredOutputDesc, TargetId, Input, "T_ASin")
69   Ветка ETrigFunction::ACos
70     Возвращает CreateGenericOneInput<FSH_ACos>(Cycle, DesiredOutputDesc, TargetId, Input, "T_ACos")
71   Ветка ETrigFunction::ATan
72     Возвращает CreateGenericOneInput<FSH_ATan>(Cycle, DesiredOutputDesc, TargetId, Input, "T_ATan")
73   Ветка default
74     Вызывает check(false)
75     Выходит из ближайшего цикла или switch — break;
78 Возвращает nullptr
```

<a id="sym-824381"></a>

## IMPL_SINGLE_ARG_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.cpp, строка 87 · prototype

```
IMPL_SINGLE_ARG_SHADER(Abs)
```

[Одноимённые определения макроса](macros.md#macro-686)

<a id="sym-824382"></a>

## IMPL_SINGLE_ARG_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.cpp, строка 88 · prototype

```
IMPL_SINGLE_ARG_SHADER(Sqrt)
```

[Одноимённые определения макроса](macros.md#macro-686)

<a id="sym-824383"></a>

## IMPL_SINGLE_ARG_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.cpp, строка 89 · prototype

```
IMPL_SINGLE_ARG_SHADER(Square)
```

[Одноимённые определения макроса](macros.md#macro-686)

<a id="sym-824384"></a>

## IMPL_SINGLE_ARG_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.cpp, строка 90 · prototype

```
IMPL_SINGLE_ARG_SHADER(Cube)
```

[Одноимённые определения макроса](macros.md#macro-686)

<a id="sym-824385"></a>

## IMPL_SINGLE_ARG_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.cpp, строка 91 · prototype

```
IMPL_SINGLE_ARG_SHADER(Cbrt)
```

[Одноимённые определения макроса](macros.md#macro-686)

<a id="sym-824386"></a>

## IMPL_SINGLE_ARG_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.cpp, строка 92 · prototype

```
IMPL_SINGLE_ARG_SHADER(Exp)
```

[Одноимённые определения макроса](macros.md#macro-686)

<a id="sym-824387"></a>

## IMPL_SINGLE_ARG_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.cpp, строка 93 · prototype

```
IMPL_SINGLE_ARG_SHADER(Log2)
```

[Одноимённые определения макроса](macros.md#macro-686)

<a id="sym-824388"></a>

## IMPL_SINGLE_ARG_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.cpp, строка 94 · prototype

```
IMPL_SINGLE_ARG_SHADER(Log10)
```

[Одноимённые определения макроса](macros.md#macro-686)

<a id="sym-824389"></a>

## IMPL_SINGLE_ARG_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.cpp, строка 95 · prototype

```
IMPL_SINGLE_ARG_SHADER(Log)
```

[Одноимённые определения макроса](macros.md#macro-686)

<a id="sym-824390"></a>

## IMPL_SINGLE_ARG_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.cpp, строка 96 · prototype

```
IMPL_SINGLE_ARG_SHADER(Floor)
```

[Одноимённые определения макроса](macros.md#macro-686)

<a id="sym-824391"></a>

## IMPL_SINGLE_ARG_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.cpp, строка 97 · prototype

```
IMPL_SINGLE_ARG_SHADER(Ceil)
```

[Одноимённые определения макроса](macros.md#macro-686)

<a id="sym-824392"></a>

## IMPL_SINGLE_ARG_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.cpp, строка 98 · prototype

```
IMPL_SINGLE_ARG_SHADER(Round)
```

[Одноимённые определения макроса](macros.md#macro-686)

<a id="sym-824393"></a>

## FSH_MathsOp_OneInput::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 20 · prototype

```
FSH_MathsOp_OneInput::SHADER_USE_PARAMETER_STRUCT(FSH_MathsOp_OneInput,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824394"></a>

## FSH_MathsOp_OneInput::SHADER_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 23 · prototype

```
FParameters, FSH_MathsOp_OneInput::SHADER_PARAMETER_STRUCT(FStandardSamplerStates,SamplerStates)
```

[Одноимённые определения макроса](macros.md#macro-1788)

<a id="sym-824395"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 31 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_Sin,FSH_MathsOp_OneInput)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824396"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 32 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_Cos,FSH_MathsOp_OneInput)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824397"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 33 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_Tan,FSH_MathsOp_OneInput)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824398"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 34 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_ASin,FSH_MathsOp_OneInput)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824399"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 35 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_ACos,FSH_MathsOp_OneInput)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824400"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 36 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_ATan,FSH_MathsOp_OneInput)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824401"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 38 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_ToRadians,FSH_MathsOp_OneInput)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824402"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 39 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_ToDegrees,FSH_MathsOp_OneInput)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824403"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 41 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_Abs,FSH_MathsOp_OneInput)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824404"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 42 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_Sqrt,FSH_MathsOp_OneInput)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824405"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 43 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_Square,FSH_MathsOp_OneInput)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824406"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 44 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_Cube,FSH_MathsOp_OneInput)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824407"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 45 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_Cbrt,FSH_MathsOp_OneInput)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824408"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 46 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_Exp,FSH_MathsOp_OneInput)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824409"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 47 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_Log2,FSH_MathsOp_OneInput)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824410"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 48 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_Log10,FSH_MathsOp_OneInput)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824411"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 49 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_Log,FSH_MathsOp_OneInput)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824412"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 50 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_Floor,FSH_MathsOp_OneInput)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824413"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 51 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_Ceil,FSH_MathsOp_OneInput)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824414"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 52 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_Round,FSH_MathsOp_OneInput)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824415"></a>

## T_Maths_OneInput::CreateTrigonometry

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 78 · prototype

```
UE_API TiledBlobPtr T_Maths_OneInput::CreateTrigonometry(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Input,ETrigFunction Function)
```

[Разбор связанной реализации](symbols-0825.md#sym-824380)

Комментарий исходника

```

Static functions
```

<a id="sym-824416"></a>

## T_Maths_OneInput::CreateToRadians

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 79 · prototype

```
UE_API TiledBlobPtr T_Maths_OneInput::CreateToRadians(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Input)
```

Реализация для этой записи пока не установлена.

<a id="sym-824417"></a>

## T_Maths_OneInput::CreateToDegrees

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 80 · prototype

```
UE_API TiledBlobPtr T_Maths_OneInput::CreateToDegrees(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Input)
```

Реализация для этой записи пока не установлена.

<a id="sym-824418"></a>

## T_Maths_OneInput::CreateAbs

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 81 · prototype

```
UE_API TiledBlobPtr T_Maths_OneInput::CreateAbs(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Input)
```

Реализация для этой записи пока не установлена.

<a id="sym-824419"></a>

## T_Maths_OneInput::CreateSqrt

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 82 · prototype

```
UE_API TiledBlobPtr T_Maths_OneInput::CreateSqrt(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Input)
```

Реализация для этой записи пока не установлена.

<a id="sym-824420"></a>

## T_Maths_OneInput::CreateSquare

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 83 · prototype

```
UE_API TiledBlobPtr T_Maths_OneInput::CreateSquare(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Input)
```

Реализация для этой записи пока не установлена.

<a id="sym-824421"></a>

## T_Maths_OneInput::CreateCbrt

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 84 · prototype

```
UE_API TiledBlobPtr T_Maths_OneInput::CreateCbrt(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Input)
```

Реализация для этой записи пока не установлена.

<a id="sym-824422"></a>

## T_Maths_OneInput::CreateCube

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 85 · prototype

```
UE_API TiledBlobPtr T_Maths_OneInput::CreateCube(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Input)
```

Реализация для этой записи пока не установлена.

<a id="sym-824423"></a>

## T_Maths_OneInput::CreateExp

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 86 · prototype

```
UE_API TiledBlobPtr T_Maths_OneInput::CreateExp(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Input)
```

Реализация для этой записи пока не установлена.

<a id="sym-824424"></a>

## T_Maths_OneInput::CreateLog2

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 87 · prototype

```
UE_API TiledBlobPtr T_Maths_OneInput::CreateLog2(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Input)
```

Реализация для этой записи пока не установлена.

<a id="sym-824425"></a>

## T_Maths_OneInput::CreateLog10

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 88 · prototype

```
UE_API TiledBlobPtr T_Maths_OneInput::CreateLog10(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Input)
```

Реализация для этой записи пока не установлена.

<a id="sym-824426"></a>

## T_Maths_OneInput::CreateLog

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 89 · prototype

```
UE_API TiledBlobPtr T_Maths_OneInput::CreateLog(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Input)
```

Реализация для этой записи пока не установлена.

<a id="sym-824427"></a>

## T_Maths_OneInput::CreateFloor

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 90 · prototype

```
UE_API TiledBlobPtr T_Maths_OneInput::CreateFloor(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Input)
```

Реализация для этой записи пока не установлена.

<a id="sym-824428"></a>

## T_Maths_OneInput::CreateCeil

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 91 · prototype

```
UE_API TiledBlobPtr T_Maths_OneInput::CreateCeil(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Input)
```

Реализация для этой записи пока не установлена.

<a id="sym-824429"></a>

## T_Maths_OneInput::CreateRound

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_OneInput.h, строка 92 · prototype

```
UE_API TiledBlobPtr T_Maths_OneInput::CreateRound(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Input)
```

Реализация для этой записи пока не установлена.

<a id="sym-824430"></a>

## CreateGenericThreeInput

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_ThreeInputs.cpp, строка 15 · function

```
TiledBlobPtr CreateGenericThreeInput(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Operand1,TiledBlobPtr Operand2,TiledBlobPtr Operand3,FString TransformName)
```

AST · строки 15–56

```
19 Если (!Operand1 && !Operand2)
21   Записывает в Operand1 значение Operand2 = TextureHelper::GBlack
23 Иначе
25   Если (!Operand1)
27     Записывает в Operand1 значение TextureHelper::GWhite
29   Если (!Operand2)
31     Записывает в Operand2 значение TextureHelper::GWhite
34 Если (!Operand3)
36   Записывает в Operand3 значение TextureHelper::GBlack
39 Объявляет — const RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_Type>(TransformName);
41 Вызывает check(RenderMaterial)
43 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(Cycle->GetMix(), TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
44 Вызывает RenderJob ->AddArg(ARG_BLOB(Operand1, "Operand1")) ->AddArg(ARG_BLOB(Operand2, "Operand2")) ->AddArg(ARG_BLOB(Operand3, "Operand3"))
50 Объявляет — const FString Name = FString(TEXT("BasicMathOp_T_")) + TransformName;
52 Объявляет — TiledBlobPtr Result = RenderJob->InitResult(Name, &DesiredOutputDesc);
53 Вызывает Cycle->AddJob(TargetId, std::move(RenderJob))
55 Возвращает Result
```

<a id="sym-824431"></a>

## T_Maths_ThreeInputs::CreateMad

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_ThreeInputs.cpp, строка 59 · function

```
TiledBlobPtr T_Maths_ThreeInputs::CreateMad(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Operand1,TiledBlobPtr Operand2,TiledBlobPtr Operand3)
```

AST · строки 59–62

```
61 Возвращает CreateGenericThreeInput<FSH_Mad>(Cycle, DesiredOutputDesc, TargetId, Operand1, Operand2, Operand3, "T_Mad")
```

<a id="sym-824432"></a>

## T_Maths_ThreeInputs::CreateLerp

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_ThreeInputs.cpp, строка 64 · function

```
TiledBlobPtr T_Maths_ThreeInputs::CreateLerp(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Operand1,TiledBlobPtr Operand2,TiledBlobPtr Operand3)
```

AST · строки 64–67

```
66 Возвращает CreateGenericThreeInput<FSH_Lerp>(Cycle, DesiredOutputDesc, TargetId, Operand1, Operand2, Operand3, "T_Lerp")
```

<a id="sym-824433"></a>

## FSH_ThreeInputs::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_ThreeInputs.h, строка 20 · prototype

```
FSH_ThreeInputs::SHADER_USE_PARAMETER_STRUCT(FSH_ThreeInputs,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824434"></a>

## FSH_ThreeInputs::SHADER_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_ThreeInputs.h, строка 23 · prototype

```
FParameters, FSH_ThreeInputs::SHADER_PARAMETER_STRUCT(FStandardSamplerStates,SamplerStates)
```

[Одноимённые определения макроса](macros.md#macro-1788)

<a id="sym-824435"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_ThreeInputs.h, строка 33 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_Mad,FSH_ThreeInputs)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824436"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_ThreeInputs.h, строка 34 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_Lerp,FSH_ThreeInputs)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824437"></a>

## T_Maths_ThreeInputs::CreateMad

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_ThreeInputs.h, строка 45 · prototype

```
UE_API TiledBlobPtr T_Maths_ThreeInputs::CreateMad(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Operand1,TiledBlobPtr Operand2,TiledBlobPtr Operand3)
```

[Разбор связанной реализации](symbols-0825.md#sym-824431)

Комментарий исходника

```

Static functions
```

<a id="sym-824438"></a>

## T_Maths_ThreeInputs::CreateLerp

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_ThreeInputs.h, строка 46 · prototype

```
UE_API TiledBlobPtr T_Maths_ThreeInputs::CreateLerp(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Operand1,TiledBlobPtr Operand2,TiledBlobPtr Operand3)
```

[Разбор связанной реализации](symbols-0825.md#sym-824432)

<a id="sym-824439"></a>

## CreateGenericMathOp

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.cpp, строка 50 · function

```
TiledBlobPtr CreateGenericMathOp(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Operand1,TiledBlobPtr Operand2,FString TransformName)
```

AST · строки 50–68

```
52 Объявляет — const RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_Type>(TransformName);
54 Вызывает check(RenderMaterial)
56 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(Cycle->GetMix(), TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
57 Вызывает RenderJob ->AddArg(ARG_BLOB(Operand1, "Operand1")) ->AddArg(ARG_BLOB(Operand2, "Operand2"))
62 Объявляет — const FString Name = FString::Printf(TEXT("BasicMathOp_%s"), *TransformName);
64 Объявляет — TiledBlobPtr Result = RenderJob->InitResult(Name, &DesiredOutputDesc);
65 Вызывает Cycle->AddJob(TargetId, std::move(RenderJob))
67 Возвращает Result
```

<a id="sym-824440"></a>

## T_Maths_TwoInputs::CreateAdd

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.cpp, строка 70 · function

```
TiledBlobPtr T_Maths_TwoInputs::CreateAdd(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Operand1,TiledBlobPtr Operand2)
```

AST · строки 70–73

```
72 Возвращает CreateGenericMathOp<FSH_Add>(Cycle, DesiredOutputDesc, TargetId, Operand1, Operand2, "T_Add")
```

<a id="sym-824441"></a>

## T_Maths_TwoInputs::CreateSubtract

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.cpp, строка 75 · function

```
TiledBlobPtr T_Maths_TwoInputs::CreateSubtract(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Operand1,TiledBlobPtr Operand2)
```

AST · строки 75–78

```
77 Возвращает CreateGenericMathOp<FSH_Subtract>(Cycle, DesiredOutputDesc, TargetId, Operand1, Operand2, "T_Subtract")
```

<a id="sym-824442"></a>

## T_Maths_TwoInputs::CreateMultiply

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.cpp, строка 80 · function

```
TiledBlobPtr T_Maths_TwoInputs::CreateMultiply(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Operand1,TiledBlobPtr Operand2)
```

AST · строки 80–83

```
82 Возвращает CreateGenericMathOp<FSH_Multiply>(Cycle, DesiredOutputDesc, TargetId, Operand1, Operand2, "T_Multiply")
```

<a id="sym-824443"></a>

## T_Maths_TwoInputs::CreateDivide

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.cpp, строка 85 · function

```
TiledBlobPtr T_Maths_TwoInputs::CreateDivide(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Operand1,TiledBlobPtr Operand2)
```

AST · строки 85–88

```
87 Возвращает CreateGenericMathOp<FSH_Divide>(Cycle, DesiredOutputDesc, TargetId, Operand1, Operand2, "T_Divide")
```

<a id="sym-824444"></a>

## T_Maths_TwoInputs::CreateDot

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.cpp, строка 90 · function

```
TiledBlobPtr T_Maths_TwoInputs::CreateDot(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Operand1,TiledBlobPtr Operand2)
```

AST · строки 90–93

```
92 Возвращает CreateGenericMathOp<FSH_Dot>(Cycle, DesiredOutputDesc, TargetId, Operand1, Operand2, "T_Dot")
```

<a id="sym-824445"></a>

## T_Maths_TwoInputs::CreateCross

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.cpp, строка 95 · function

```
TiledBlobPtr T_Maths_TwoInputs::CreateCross(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Operand1,TiledBlobPtr Operand2)
```

AST · строки 95–98

```
97 Возвращает CreateGenericMathOp<FSH_Cross>(Cycle, DesiredOutputDesc, TargetId, Operand1, Operand2, "T_Cross")
```

<a id="sym-824446"></a>

## T_Maths_TwoInputs::CreatePow

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.cpp, строка 100 · function

```
TiledBlobPtr T_Maths_TwoInputs::CreatePow(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Operand1,TiledBlobPtr Operand2)
```

AST · строки 100–103

```
102 Возвращает CreateGenericMathOp<FSH_Pow>(Cycle, DesiredOutputDesc, TargetId, Operand1, Operand2, "T_Pow")
```

<a id="sym-824447"></a>

## T_Maths_TwoInputs::CreateStep

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.cpp, строка 105 · function

```
TiledBlobPtr T_Maths_TwoInputs::CreateStep(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Operand1,TiledBlobPtr Operand2)
```

AST · строки 105–108

```
107 Возвращает CreateGenericMathOp<FSH_Step>(Cycle, DesiredOutputDesc, TargetId, Operand1, Operand2, "T_Step")
```

<a id="sym-824448"></a>

## GetIfThenElseMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.cpp, строка 110 · function

```
RenderMaterial_FXPtr GetIfThenElseMaterial(EIfThenElseOperator Operator,EIfThenElseType Type)
```

AST · строки 110–170

```
112 Выбор ветви — switch (Operator)
114   Ветка EIfThenElseOperator::GT
115     Если (Type == EIfThenElseType::IndividualComponent)
116       Возвращает TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_IfThenElse_GT_Component>("FSH_IfThenElse_GT_Component")
117     Иначе
117       Если (Type == EIfThenElseType::AllComponents)
118         Возвращает TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_IfThenElse_GT_All>("FSH_IfThenElse_GT_All")
119       Иначе
119         Если (Type == EIfThenElseType::Grayscale)
120           Возвращает TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_IfThenElse_GT_Grayscale>("FSH_IfThenElse_GT_Grayscale")
121     Выходит из ближайшего цикла или switch — break;
123   Ветка EIfThenElseOperator::GTE
124     Если (Type == EIfThenElseType::IndividualComponent)
125       Возвращает TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_IfThenElse_GTE_Component>("FSH_IfThenElse_GTE_Component")
126     Иначе
126       Если (Type == EIfThenElseType::AllComponents)
127         Возвращает TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_IfThenElse_GTE_All>("FSH_IfThenElse_GTE_All")
128       Иначе
128         Если (Type == EIfThenElseType::Grayscale)
129           Возвращает TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_IfThenElse_GTE_Grayscale>("FSH_IfThenElse_GTE_Grayscale")
130     Выходит из ближайшего цикла или switch — break;
132   Ветка EIfThenElseOperator::LT
133     Если (Type == EIfThenElseType::IndividualComponent)
134       Возвращает TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_IfThenElse_LT_Component>("FSH_IfThenElse_LT_Component")
135     Иначе
135       Если (Type == EIfThenElseType::AllComponents)
136         Возвращает TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_IfThenElse_LT_All>("FSH_IfThenElse_LT_All")
137       Иначе
137         Если (Type == EIfThenElseType::Grayscale)
138           Возвращает TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_IfThenElse_LT_Grayscale>("FSH_IfThenElse_LT_Grayscale")
139     Выходит из ближайшего цикла или switch — break;
141   Ветка EIfThenElseOperator::LTE
142     Если (Type == EIfThenElseType::IndividualComponent)
143       Возвращает TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_IfThenElse_LTE_Component>("FSH_IfThenElse_LTE_Component")
144     Иначе
144       Если (Type == EIfThenElseType::AllComponents)
145         Возвращает TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_IfThenElse_LTE_All>("FSH_IfThenElse_LTE_All")
146       Иначе
146         Если (Type == EIfThenElseType::Grayscale)
147           Возвращает TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_IfThenElse_LTE_Grayscale>("FSH_IfThenElse_LTE_Grayscale")
148     Выходит из ближайшего цикла или switch — break;
150   Ветка EIfThenElseOperator::EQ
151     Если (Type == EIfThenElseType::IndividualComponent)
152       Возвращает TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_IfThenElse_EQ_Component>("FSH_IfThenElse_EQ_Component")
153     Иначе
153       Если (Type == EIfThenElseType::AllComponents)
154         Возвращает TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_IfThenElse_EQ_All>("FSH_IfThenElse_EQ_All")
155       Иначе
155         Если (Type == EIfThenElseType::Grayscale)
156           Возвращает TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_IfThenElse_EQ_Grayscale>("FSH_IfThenElse_EQ_Grayscale")
157     Выходит из ближайшего цикла или switch — break;
159   Ветка EIfThenElseOperator::NEQ
160     Если (Type == EIfThenElseType::IndividualComponent)
161       Возвращает TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_IfThenElse_NEQ_Component>("FSH_IfThenElse_NEQ_Component")
162     Иначе
162       Если (Type == EIfThenElseType::AllComponents)
163         Возвращает TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_IfThenElse_NEQ_All>("FSH_IfThenElse_NEQ_All")
164       Иначе
164         Если (Type == EIfThenElseType::Grayscale)
165           Возвращает TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_IfThenElse_NEQ_Grayscale>("FSH_IfThenElse_NEQ_Grayscale")
166     Выходит из ближайшего цикла или switch — break;
169 Возвращает nullptr
```

<a id="sym-824449"></a>

## T_Maths_TwoInputs::CreateIfThenElse

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.cpp, строка 172 · function

```
TiledBlobPtr T_Maths_TwoInputs::CreateIfThenElse(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr LHS,TiledBlobPtr RHS,TiledBlobPtr Then,TiledBlobPtr Else,EIfThenElseOperator Operator,EIfThenElseType Type)
```

AST · строки 172–190

```
175 Объявляет — const RenderMaterial_FXPtr RenderMaterial = GetIfThenElseMaterial(Operator, Type);
176 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(Cycle->GetMix(), TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
177 Вызывает RenderJob ->AddArg(ARG_BLOB(LHS, "LHS")) ->AddArg(ARG_BLOB(RHS, "RHS")) ->AddArg(ARG_BLOB(Then, "Then")) ->AddArg(ARG_BLOB(Else, "Else"))
184 Объявляет — const FString Name(TEXT("IfThenElse"));
186 Объявляет — TiledBlobPtr Result = RenderJob->InitResult(Name, &DesiredOutputDesc);
187 Вызывает Cycle->AddJob(TargetId, std::move(RenderJob))
189 Возвращает Result
```

<a id="sym-824450"></a>

## FSH_BasicMathOp::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 20 · prototype

```
FSH_BasicMathOp::SHADER_USE_PARAMETER_STRUCT(FSH_BasicMathOp,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824451"></a>

## FSH_BasicMathOp::SHADER_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 23 · prototype

```
FParameters, FSH_BasicMathOp::SHADER_PARAMETER_STRUCT(FStandardSamplerStates,SamplerStates)
```

[Одноимённые определения макроса](macros.md#macro-1788)

<a id="sym-824452"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 32 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_Multiply,FSH_BasicMathOp)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824453"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 33 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_Divide,FSH_BasicMathOp)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824454"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 34 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_Add,FSH_BasicMathOp)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824455"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 35 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_Subtract,FSH_BasicMathOp)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824456"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 37 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_Dot,FSH_BasicMathOp)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824457"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 38 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_Cross,FSH_BasicMathOp)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824458"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 39 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_Pow,FSH_BasicMathOp)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824459"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 40 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_Step,FSH_BasicMathOp)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824460"></a>

## FSH_IfThenElse::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 67 · prototype

```
FSH_IfThenElse::SHADER_USE_PARAMETER_STRUCT(FSH_IfThenElse,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824461"></a>

## FSH_IfThenElse::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 68 · prototype

```
FSH_IfThenElse::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_IfThenElse,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824462"></a>

## FSH_IfThenElse::SHADER_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 71 · function

```
FParameters, FSH_IfThenElse::SHADER_PARAMETER_STRUCT(FStandardSamplerStates,SamplerStates)
```

Границы Ctags · строки 71–81

```
80 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824463"></a>

## FSH_IfThenElse::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 82 · function

```
void FSH_IfThenElse::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & params,FShaderCompilerEnvironment & env)
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-824464"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 85 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_IfThenElse_GT_Component,FSH_IfThenElse)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824465"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 86 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_IfThenElse_GT_All,FSH_IfThenElse)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824466"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 87 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_IfThenElse_GT_Grayscale,FSH_IfThenElse)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824467"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 89 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_IfThenElse_GTE_Component,FSH_IfThenElse)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824468"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 90 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_IfThenElse_GTE_All,FSH_IfThenElse)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824469"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 91 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_IfThenElse_GTE_Grayscale,FSH_IfThenElse)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824470"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 93 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_IfThenElse_LT_Component,FSH_IfThenElse)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824471"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 94 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_IfThenElse_LT_All,FSH_IfThenElse)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824472"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 95 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_IfThenElse_LT_Grayscale,FSH_IfThenElse)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824473"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 97 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_IfThenElse_LTE_Component,FSH_IfThenElse)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824474"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 98 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_IfThenElse_LTE_All,FSH_IfThenElse)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824475"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 99 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_IfThenElse_LTE_Grayscale,FSH_IfThenElse)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824476"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 101 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_IfThenElse_EQ_Component,FSH_IfThenElse)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824477"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 102 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_IfThenElse_EQ_All,FSH_IfThenElse)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824478"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 103 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_IfThenElse_EQ_Grayscale,FSH_IfThenElse)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824479"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 105 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_IfThenElse_NEQ_Component,FSH_IfThenElse)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824480"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 106 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_IfThenElse_NEQ_All,FSH_IfThenElse)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824481"></a>

## DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 107 · prototype

```
DECLARE_EMPTY_GLOBAL_SHADER_DERIVED_FROM(FSH_IfThenElse_NEQ_Grayscale,FSH_IfThenElse)
```

[Одноимённые определения макроса](macros.md#macro-301)

<a id="sym-824482"></a>

## T_Maths_TwoInputs::CreateMultiply

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 118 · prototype

```
UE_API TiledBlobPtr T_Maths_TwoInputs::CreateMultiply(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Operand1,TiledBlobPtr Operand2)
```

[Разбор связанной реализации](symbols-0825.md#sym-824442)

Комментарий исходника

```

Static functions
```

<a id="sym-824483"></a>

## T_Maths_TwoInputs::CreateDivide

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 119 · prototype

```
UE_API TiledBlobPtr T_Maths_TwoInputs::CreateDivide(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Operand1,TiledBlobPtr Operand2)
```

[Разбор связанной реализации](symbols-0825.md#sym-824443)

<a id="sym-824484"></a>

## T_Maths_TwoInputs::CreateAdd

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 120 · prototype

```
UE_API TiledBlobPtr T_Maths_TwoInputs::CreateAdd(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Operand1,TiledBlobPtr Operand2)
```

[Разбор связанной реализации](symbols-0825.md#sym-824440)

<a id="sym-824485"></a>

## T_Maths_TwoInputs::CreateSubtract

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 121 · prototype

```
UE_API TiledBlobPtr T_Maths_TwoInputs::CreateSubtract(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Operand1,TiledBlobPtr Operand2)
```

[Разбор связанной реализации](symbols-0825.md#sym-824441)

<a id="sym-824486"></a>

## T_Maths_TwoInputs::CreateDot

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 122 · prototype

```
UE_API TiledBlobPtr T_Maths_TwoInputs::CreateDot(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Operand1,TiledBlobPtr Operand2)
```

[Разбор связанной реализации](symbols-0825.md#sym-824444)

<a id="sym-824487"></a>

## T_Maths_TwoInputs::CreateCross

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 123 · prototype

```
UE_API TiledBlobPtr T_Maths_TwoInputs::CreateCross(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Operand1,TiledBlobPtr Operand2)
```

[Разбор связанной реализации](symbols-0825.md#sym-824445)

<a id="sym-824488"></a>

## T_Maths_TwoInputs::CreatePow

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 124 · prototype

```
UE_API TiledBlobPtr T_Maths_TwoInputs::CreatePow(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Operand1,TiledBlobPtr Operand2)
```

[Разбор связанной реализации](symbols-0825.md#sym-824446)

<a id="sym-824489"></a>

## T_Maths_TwoInputs::CreateStep

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 125 · prototype

```
UE_API TiledBlobPtr T_Maths_TwoInputs::CreateStep(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr Operand1,TiledBlobPtr Operand2)
```

[Разбор связанной реализации](symbols-0825.md#sym-824447)

<a id="sym-824490"></a>

## T_Maths_TwoInputs::CreateIfThenElse

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Maths_TwoInputs.h, строка 127 · prototype

```
UE_API TiledBlobPtr T_Maths_TwoInputs::CreateIfThenElse(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr LHS,TiledBlobPtr RHS,TiledBlobPtr Then,TiledBlobPtr Else,EIfThenElseOperator Operator,EIfThenElseType Type)
```

[Разбор связанной реализации](symbols-0825.md#sym-824449)

<a id="sym-824491"></a>

## T_Transform::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Transform.cpp, строка 16 · function

```
TiledBlobPtr T_Transform::Create(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,TiledBlobPtr Source,const TransformParameter & TransformParam,const CellParameter & CellParam,const ColorParameter & ColorParam,int32 TargetId)
```

AST · строки 16–75

```
19 Объявляет — RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_TransformBlit>(TEXT("T_Transform"));
21 Вызывает check(RenderMaterial)
24 Объявляет — TiledBlobPtr CombinedBlob;
25 Если (Source)
27   Записывает в CombinedBlob значение T_CombineTiledBlob::Create(Cycle, Source->GetDescriptor(), TargetId, Source)
29 Иначе
31   Записывает в CombinedBlob значение TextureHelper::GBlack
38 Объявляет — FTileInfo TileInfo;
40 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(Cycle->GetMix(), TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
41 Вызывает RenderJob ->AddArg(ARG_TILEINFO(TileInfo, "TileInfo")) ->AddArg(ARG_BLOB(CombinedBlob, "SourceTexture")) ->AddArg(ARG_LINEAR_COLOR(ColorParam.FillColor, "FillColor")) ->AddArg(ARG_FLOAT((TransformParam.Coverage.X < 0.005 ? 0.005 : TransformParam.Coverage.X), "CoverageX")) ->AddArg(ARG_FLOAT((TransformParam.Coverage.Y < 0.005 ? 0.005 : TransformParam.Coverage.Y), "CoverageY")) ->AddArg(ARG_FLOAT(TransformParam.Translation.X, "TranslationX")) ->AddArg(ARG_FLOAT(TransformParam.Translation.Y, "TranslationY")) ->AddArg(ARG_FLOAT(TransformParam.Pivot.X, "PivotX")) ->AddArg(ARG_FLOAT(TransformParam.Pivot.Y, "PivotY")) ->AddArg(ARG_FLOAT(cos(TransformParam.RotationXY), "RotationX")) ->AddArg(ARG_FLOAT(sin(TransformParam.RotationXY), "RotationY")) ->AddArg(ARG_FLOAT(TransformParam.Scale.X, "ScaleX")) ->AddArg(ARG_FLOAT(TransformParam.Scale.Y, "ScaleY")) ->AddArg(ARG_FLOAT(CellParam.Stagger.X, "StaggerX")) ->AddArg(ARG_FLOAT(CellParam.Stagger.Y, "StaggerY")) ->AddArg(ARG_FLOAT(CellParam.Stride.X, "StrideX")) ->AddArg(ARG_FLOAT(CellParam.Stride.Y, "StrideY")) ->AddArg(ARG_FLOAT(CellParam.Zoom, "Zoom")) ->AddArg(ARG_FLOAT(CellParam.StretchToFit, "StretchToFit")) ->AddArg(ARG_FLOAT(CellParam.Spacing.X, "SpacingX")) ->AddArg(ARG_FLOAT(CellParam.Spacing.Y, "SpacingY")) ->AddArg(ARG_FLOAT(float(ColorParam.WrapFilterMode), "FilterMode")) ->AddArg(ARG_FLOAT(float(ColorParam.MirrorX), "MirrorX")) ->AddArg(ARG_FLOAT(float(ColorParam.MirrorY), "MirrorY")) ->AddArg(ARG_FLOAT(ColorParam.ShowDebugGrid, "BlendDebugGrid"))
69 Объявляет — FString Name = TEXT("T_Transform");
71 Объявляет — TiledBlobPtr Result = RenderJob->InitResult(Name, &DesiredOutputDesc);
72 Вызывает Cycle->AddJob(TargetId, std::move(RenderJob))
74 Возвращает Result
```

<a id="sym-824492"></a>

## FSH_TransformBlit::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Transform.h, строка 20 · prototype

```
FSH_TransformBlit::SHADER_USE_PARAMETER_STRUCT(FSH_TransformBlit,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824493"></a>

## FSH_TransformBlit::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Transform.h, строка 21 · prototype

```
FSH_TransformBlit::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_TransformBlit,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824494"></a>

## FSH_TransformBlit::SHADER_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Transform.h, строка 24 · function

```
FParameters, FSH_TransformBlit::SHADER_PARAMETER_STRUCT(FTileInfo,TileInfo)
```

Границы Ctags · строки 24–55

```
54 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824495"></a>

## FSH_TransformBlit::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Transform.h, строка 56 · function

```
void FSH_TransformBlit::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & params,FShaderCompilerEnvironment & env)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-824496"></a>

## T_Transform::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Expressions/T_Transform.h, строка 94 · prototype

```
UE_API TiledBlobPtr T_Transform::Create(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,TiledBlobPtr Source,const TransformParameter & TransformParam,const CellParameter & CellParam,const ColorParameter & ColorParam,int32 TargetId=0)
```

[Разбор связанной реализации](symbols-0825.md#sym-824491)

<a id="sym-824497"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustColor.cpp, строка 12 · function

```
void SetupDefaultParameters(FSH_AdjustColor::FParameters & params)
```

Передаёт управление FStandardSamplerStates_Setup с аргументами params.SamplerStates. Сам вызов записан как отдельная инструкция.

AST · строки 12–14

```
13 Вызывает FStandardSamplerStates_Setup(params.SamplerStates)
```

<a id="sym-824498"></a>

## T_AdjustColor::T_AdjustColor

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustColor.cpp, строка 16 · function

```
T_AdjustColor::T_AdjustColor()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-824499"></a>

## T_AdjustColor::~T_AdjustColor

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustColor.cpp, строка 20 · function

```
T_AdjustColor::~T_AdjustColor()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-824500"></a>

## FSH_AdjustColor::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustColor.h, строка 24 · prototype

```
FSH_AdjustColor::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_AdjustColor,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824501"></a>

## FSH_AdjustColor::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustColor.h, строка 25 · prototype

```
FSH_AdjustColor::SHADER_USE_PARAMETER_STRUCT(FSH_AdjustColor,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824502"></a>

## FSH_AdjustColor::RemapPermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustColor.h, строка 41 · function

```
FPermutationDomain FSH_AdjustColor::RemapPermutation(FPermutationDomain PermutationVector)
```

AST · строки 41–44

```
43 Возвращает PermutationVector
```

<a id="sym-824503"></a>

## FSH_AdjustColor::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustColor.h, строка 46 · function

```
bool FSH_AdjustColor::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 46–49

```
48 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824504"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustColor.h, строка 52 · prototype

```
void SetupDefaultParameters(FSH_AdjustColor::FParameters & params)
```

[Разбор связанной реализации](symbols-0825.md#sym-824497)

<a id="sym-824505"></a>

## T_AdjustColor::T_AdjustColor

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustColor.h, строка 57 · prototype

```
UE_API T_AdjustColor::T_AdjustColor()
```

[Разбор связанной реализации](symbols-0825.md#sym-824498)

<a id="sym-824506"></a>

## T_AdjustColor::~T_AdjustColor

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustColor.h, строка 58 · prototype

```
UE_API T_AdjustColor::~T_AdjustColor()
```

[Разбор связанной реализации](symbols-0825.md#sym-824499)

<a id="sym-824507"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustFrequency.cpp, строка 17 · function

```
void SetupDefaultParameters(FSH_AdjustFrequency::FParameters & params)
```

Передаёт управление FStandardSamplerStates_Setup с аргументами params.SamplerStates. Сам вызов записан как отдельная инструкция.

AST · строки 17–19

```
18 Вызывает FStandardSamplerStates_Setup(params.SamplerStates)
```

<a id="sym-824508"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustFrequency.cpp, строка 21 · function

```
void SetupDefaultParameters(FSH_AdjustFrequencyNormals::FParameters & params)
```

Передаёт управление FStandardSamplerStates_Setup с аргументами params.SamplerStates. Сам вызов записан как отдельная инструкция.

AST · строки 21–23

```
22 Вызывает FStandardSamplerStates_Setup(params.SamplerStates)
```

<a id="sym-824509"></a>

## T_AdjustFrequency::T_AdjustFrequency

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustFrequency.cpp, строка 26 · function

```
T_AdjustFrequency::T_AdjustFrequency()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-824510"></a>

## T_AdjustFrequency::~T_AdjustFrequency

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustFrequency.cpp, строка 30 · function

```
T_AdjustFrequency::~T_AdjustFrequency()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-824511"></a>

## FSH_AdjustFrequency::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustFrequency.h, строка 16 · prototype

```
FSH_AdjustFrequency::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_AdjustFrequency,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824512"></a>

## FSH_AdjustFrequency::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustFrequency.h, строка 17 · prototype

```
FSH_AdjustFrequency::SHADER_USE_PARAMETER_STRUCT(FSH_AdjustFrequency,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824513"></a>

## FSH_AdjustFrequency::RemapPermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustFrequency.h, строка 31 · function

```
FPermutationDomain FSH_AdjustFrequency::RemapPermutation(FPermutationDomain PermutationVector)
```

AST · строки 31–33

```
32 Возвращает PermutationVector
```

<a id="sym-824514"></a>

## FSH_AdjustFrequency::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustFrequency.h, строка 35 · function

```
bool FSH_AdjustFrequency::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 35–38

```
37 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824515"></a>

## FSH_AdjustFrequency::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustFrequency.h, строка 40 · function

```
void FSH_AdjustFrequency::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 40–41

```
40 Пустое тело функции.
```

<a id="sym-824516"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustFrequency.h, строка 43 · prototype

```
void SetupDefaultParameters(FSH_AdjustFrequency::FParameters & params)
```

[Разбор связанной реализации](symbols-0825.md#sym-824507)

<a id="sym-824517"></a>

## FSH_AdjustFrequencyNormals::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustFrequency.h, строка 53 · prototype

```
FSH_AdjustFrequencyNormals::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_AdjustFrequencyNormals,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824518"></a>

## FSH_AdjustFrequencyNormals::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustFrequency.h, строка 54 · prototype

```
FSH_AdjustFrequencyNormals::SHADER_USE_PARAMETER_STRUCT(FSH_AdjustFrequencyNormals,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824519"></a>

## FSH_AdjustFrequencyNormals::RemapPermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustFrequency.h, строка 70 · function

```
FPermutationDomain FSH_AdjustFrequencyNormals::RemapPermutation(FPermutationDomain PermutationVector)
```

AST · строки 70–72

```
71 Возвращает PermutationVector
```

<a id="sym-824520"></a>

## FSH_AdjustFrequencyNormals::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustFrequency.h, строка 74 · function

```
bool FSH_AdjustFrequencyNormals::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 74–77

```
76 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824521"></a>

## FSH_AdjustFrequencyNormals::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustFrequency.h, строка 79 · function

```
void FSH_AdjustFrequencyNormals::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 79–80

```
79 Пустое тело функции.
```

<a id="sym-824522"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustFrequency.h, строка 82 · prototype

```
void SetupDefaultParameters(FSH_AdjustFrequencyNormals::FParameters & params)
```

[Разбор связанной реализации](symbols-0825.md#sym-824508)

<a id="sym-824523"></a>

## T_AdjustFrequency::T_AdjustFrequency

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustFrequency.h, строка 93 · prototype

```
UE_API T_AdjustFrequency::T_AdjustFrequency()
```

[Разбор связанной реализации](symbols-0825.md#sym-824509)

<a id="sym-824524"></a>

## T_AdjustFrequency::~T_AdjustFrequency

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_AdjustFrequency.h, строка 94 · prototype

```
UE_API T_AdjustFrequency::~T_AdjustFrequency()
```

[Разбор связанной реализации](symbols-0825.md#sym-824510)

<a id="sym-824525"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_BlendWithHeightMask.cpp, строка 16 · function

```
void SetupDefaultParameters(FSH_NormalBlendWithHeightMask::FParameters & params)
```

Передаёт управление FStandardSamplerStates_Setup с аргументами params.SamplerStates. Сам вызов записан как отдельная инструкция.

AST · строки 16–18

```
17 Вызывает FStandardSamplerStates_Setup(params.SamplerStates)
```

<a id="sym-824526"></a>

## MaxSizeBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_BlendWithHeightMask.cpp, строка 20 · function

```
TiledBlobPtr MaxSizeBlob(const TiledBlobPtr lhs,const TiledBlobPtr rhs)
```

AST · строки 20–23

```
22 Возвращает (lhs->GetDescriptor().Size() > rhs->GetDescriptor().Size()) ? lhs : rhs
```

<a id="sym-824527"></a>

## FSH_NormalBlendWithHeightMask::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_BlendWithHeightMask.h, строка 20 · prototype

```
FSH_NormalBlendWithHeightMask::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_NormalBlendWithHeightMask,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824528"></a>

## FSH_NormalBlendWithHeightMask::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_BlendWithHeightMask.h, строка 21 · prototype

```
FSH_NormalBlendWithHeightMask::SHADER_USE_PARAMETER_STRUCT(FSH_NormalBlendWithHeightMask,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824529"></a>

## FSH_NormalBlendWithHeightMask::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_BlendWithHeightMask.h, строка 35 · function

```
bool FSH_NormalBlendWithHeightMask::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 35–38

```
37 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824530"></a>

## FSH_NormalBlendWithHeightMask::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_BlendWithHeightMask.h, строка 40 · function

```
void FSH_NormalBlendWithHeightMask::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & params,FShaderCompilerEnvironment & env)
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-824531"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_BlendWithHeightMask.h, строка 44 · prototype

```
void SetupDefaultParameters(FSH_NormalBlendWithHeightMask::FParameters & params)
```

[Разбор связанной реализации](symbols-0825.md#sym-824525)

<a id="sym-824532"></a>

## T_Displacement::T_Displacement

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_Displacement.cpp, строка 8 · function

```
T_Displacement::T_Displacement()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-824533"></a>

## T_Displacement::~T_Displacement

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_Displacement.cpp, строка 12 · function

```
T_Displacement::~T_Displacement()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-824534"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_Displacement.cpp, строка 16 · function

```
void SetupDefaultParameters(FSH_LayerDisplacement::FParameters & params)
```

Передаёт управление FStandardSamplerStates_Setup с аргументами params.SamplerStates. Сам вызов записан как отдельная инструкция.

AST · строки 16–18

```
17 Вызывает FStandardSamplerStates_Setup(params.SamplerStates)
```

<a id="sym-824535"></a>

## FSH_LayerDisplacement::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_Displacement.h, строка 17 · prototype

```
FSH_LayerDisplacement::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_LayerDisplacement,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824536"></a>

## FSH_LayerDisplacement::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_Displacement.h, строка 18 · prototype

```
FSH_LayerDisplacement::SHADER_USE_PARAMETER_STRUCT(FSH_LayerDisplacement,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824537"></a>

## FSH_LayerDisplacement::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_Displacement.h, строка 38 · function

```
bool FSH_LayerDisplacement::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 38–41

```
40 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824538"></a>

## FSH_LayerDisplacement::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_Displacement.h, строка 43 · function

```
void FSH_LayerDisplacement::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & params,FShaderCompilerEnvironment & env)
```

AST · строки 43–46

```
44 Пустое тело функции.
```

<a id="sym-824539"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_Displacement.h, строка 48 · prototype

```
void SetupDefaultParameters(FSH_LayerDisplacement::FParameters & params)
```

[Разбор связанной реализации](symbols-0825.md#sym-824534)

<a id="sym-824540"></a>

## T_Displacement::T_Displacement

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_Displacement.h, строка 56 · prototype

```
UE_API T_Displacement::T_Displacement()
```

[Разбор связанной реализации](symbols-0825.md#sym-824532)

<a id="sym-824541"></a>

## T_Displacement::~T_Displacement

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_Displacement.h, строка 57 · prototype

```
UE_API T_Displacement::~T_Displacement()
```

[Разбор связанной реализации](symbols-0825.md#sym-824533)

<a id="sym-824542"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_LayerMask.cpp, строка 16 · function

```
void SetupDefaultParameters(FSH_LayerMask::FParameters & params)
```

Передаёт управление FStandardSamplerStates_Setup с аргументами params.SamplerStates. Сам вызов записан как отдельная инструкция.

AST · строки 16–18

```
17 Вызывает FStandardSamplerStates_Setup(params.SamplerStates)
```

<a id="sym-824543"></a>

## T_LayerMask::T_LayerMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_LayerMask.cpp, строка 22 · function

```
T_LayerMask::T_LayerMask()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-824544"></a>

## T_LayerMask::~T_LayerMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_LayerMask.cpp, строка 26 · function

```
T_LayerMask::~T_LayerMask()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-824545"></a>

## FSH_LayerMask::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_LayerMask.h, строка 35 · prototype

```
FSH_LayerMask::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_LayerMask,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824546"></a>

## FSH_LayerMask::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_LayerMask.h, строка 36 · prototype

```
FSH_LayerMask::SHADER_USE_PARAMETER_STRUCT(FSH_LayerMask,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824547"></a>

## FSH_LayerMask::RemapPermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_LayerMask.h, строка 69 · function

```
FPermutationDomain FSH_LayerMask::RemapPermutation(FPermutationDomain PermutationVector)
```

AST · строки 69–72

```
71 Возвращает PermutationVector
```

<a id="sym-824548"></a>

## FSH_LayerMask::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_LayerMask.h, строка 74 · function

```
bool FSH_LayerMask::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 74–77

```
76 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824549"></a>

## FSH_LayerMask::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_LayerMask.h, строка 79 · function

```
void FSH_LayerMask::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FGlobalShader::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-824550"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_LayerMask.h, строка 84 · prototype

```
void SetupDefaultParameters(FSH_LayerMask::FParameters & params)
```

[Разбор связанной реализации](symbols-0825.md#sym-824542)

<a id="sym-824551"></a>

## T_LayerMask::T_LayerMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_LayerMask.h, строка 94 · prototype

```
UE_API T_LayerMask::T_LayerMask()
```

[Разбор связанной реализации](symbols-0825.md#sym-824543)

<a id="sym-824552"></a>

## T_LayerMask::~T_LayerMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_LayerMask.h, строка 95 · prototype

```
UE_API T_LayerMask::~T_LayerMask()
```

[Разбор связанной реализации](symbols-0825.md#sym-824544)

<a id="sym-824553"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_Normal.cpp, строка 9 · function

```
void SetupDefaultParameters(FSH_LayerNormal::FParameters & params)
```

Передаёт управление FStandardSamplerStates_Setup с аргументами params.SamplerStates. Сам вызов записан как отдельная инструкция.

AST · строки 9–11

```
10 Вызывает FStandardSamplerStates_Setup(params.SamplerStates)
```

<a id="sym-824554"></a>

## T_Normal::T_Normal

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_Normal.cpp, строка 13 · function

```
T_Normal::T_Normal()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-824555"></a>

## T_Normal::~T_Normal

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_Normal.cpp, строка 17 · function

```
T_Normal::~T_Normal()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-824556"></a>

## FSH_LayerNormal::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_Normal.h, строка 17 · prototype

```
FSH_LayerNormal::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_LayerNormal,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824557"></a>

## FSH_LayerNormal::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_Normal.h, строка 18 · prototype

```
FSH_LayerNormal::SHADER_USE_PARAMETER_STRUCT(FSH_LayerNormal,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824558"></a>

## FSH_LayerNormal::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_Normal.h, строка 38 · function

```
bool FSH_LayerNormal::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 38–41

```
40 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824559"></a>

## FSH_LayerNormal::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_Normal.h, строка 43 · function

```
void FSH_LayerNormal::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & params,FShaderCompilerEnvironment & env)
```

AST · строки 43–46

```
44 Пустое тело функции.
```

<a id="sym-824560"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_Normal.h, строка 48 · prototype

```
void SetupDefaultParameters(FSH_LayerNormal::FParameters & params)
```

[Разбор связанной реализации](symbols-0825.md#sym-824553)

<a id="sym-824561"></a>

## T_Normal::T_Normal

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_Normal.h, строка 56 · prototype

```
UE_API T_Normal::T_Normal()
```

[Разбор связанной реализации](symbols-0825.md#sym-824554)

<a id="sym-824562"></a>

## T_Normal::~T_Normal

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_Normal.h, строка 57 · prototype

```
UE_API T_Normal::~T_Normal()
```

[Разбор связанной реализации](symbols-0825.md#sym-824555)

<a id="sym-824563"></a>

## AddThumbJobToCycle

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_Thumbnail.cpp, строка 14 · function

```
JobBatchPtr AddThumbJobToCycle(TiledBlobPtr InBlobToBind,JobUPtr JobPtr,UObject * Model,int32 InTargetId)
```

AST · строки 14–24

```
16 Объявляет — ThumbnailsServicePtr SvcThumbnail = TextureGraphEngine::GetScheduler()->GetThumbnailsService().lock();
17 Если (!SvcThumbnail)
18   Возвращает nullptr
20 Объявляет — UMixInterface* Mix = JobPtr->GetMix();
21 Вызывает check(Mix)
22 Вызывает SvcThumbnail->AddUniqueJobToCycle(Model, Mix, std::move(JobPtr), InTargetId)
23 Возвращает SvcThumbnail->GetCurrentBatch()
```

<a id="sym-824564"></a>

## T_Thumbnail::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_Thumbnail.cpp, строка 26 · function

```
TiledBlobRef T_Thumbnail::Bind(UMixInterface * Mix,UObject * Model,TiledBlobPtr InBlobToBind,int32 InTargetId)
```

AST · строки 26–68

```
28 Если (!TextureGraphEngine::GetBlobber()->IsCacheEnabled())
29   Возвращает TextureHelper::GetBlack()
31 Если (InBlobToBind.get() == nullptr)
32   Возвращает TextureHelper::GetBlack()
34 Если (InBlobToBind->IsTransient())
35   Возвращает TextureHelper::GetBlack()
37 Вызывает check(InBlobToBind)
39 Вызывает UE_LOGF(LogJob, VeryVerbose, "T_Thumbnail::Bind [%ls]", *InBlobToBind->Name())
41 Объявляет — FString ThmJobName = FString::Printf(TEXT("Thm [%s]"), *InBlobToBind->GetDescriptor().Name);
42 Объявляет — RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterialOfType_FX<Fx_FullScreenCopy>(ThmJobName);
44 Объявляет — JobUPtr JobPtr = std::make_unique<Job>(Mix, InTargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
45 Вызывает JobPtr ->AddArg(ARG_BLOB(InBlobToBind, "SourceTexture")) ->SetTiled(false)
50 Объявляет — BufferDescriptor Desc = InBlobToBind->GetDescriptor();
53 Объявляет — const float MaxDimension = FMath::Max(Desc.Width, Desc.Height);
54 Если (MaxDimension > 0)
56   Записывает в Desc.Width значение RenderMaterial_Thumbnail::GThumbWidth * Desc.Width / MaxDimension
57   Записывает в Desc.Height значение RenderMaterial_Thumbnail::GThumbHeight * Desc.Height / MaxDimension
60 Объявляет — FString Name = FString::Printf(TEXT("T_Thumbnail [%s]"), *InBlobToBind->GetDescriptor().Name);
62 Объявляет — TiledBlobPtr Result = JobPtr->InitResult(Name, &Desc);
63 Вызывает Result->MakeSingleBlob()
65 Вызывает AddThumbJobToCycle(InBlobToBind, std::move(JobPtr), Model, InTargetId)
67 Возвращает Result
```

<a id="sym-824565"></a>

## T_Thumbnail::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Layer/T_Thumbnail.h, строка 21 · prototype

```
UE_API TiledBlobRef T_Thumbnail::Bind(UMixInterface * Mix,UObject * Model,TiledBlobPtr InBlobToBind,int32 TargetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824564)

Комментарий исходника

```

Static functions
```

<a id="sym-824566"></a>

## Create_Linear_1

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_Gradient.cpp, строка 22 · function

```
TiledBlobPtr Create_Linear_1(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,const T_Gradient::Params & InParams,int32 TargetId)
```

AST · строки 22–47

```
24 Объявляет — RenderMaterial_FXPtr RenderMaterial;
26 Объявляет — FSH_GradientLinear_1::FPermutationDomain PermutationVector;
27 Вызывает PermutationVector.Set<FVar_GradientInterpolation>((int32)InParams.Interpolation)
28 Вызывает PermutationVector.Set<FVar_GradientRotation>(InParams.Rotation)
29 Записывает в RenderMaterial значение TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_GradientLinear_1>(TEXT("T_Gradient_Linear_1"), PermutationVector)
31 Объявляет — FString Name = FString::Printf(TEXT("%s-%d.[%llu]"), *RenderMaterial->GetName(), (int32)InParams.Type, Cycle->GetBatch()->GetBatchId());
33 Вызывает check(RenderMaterial)
35 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(Cycle->GetMix(), TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
36 Объявляет — FTileInfo TileInfo;
37 Вызывает RenderJob ->AddArg(ARG_TILEINFO(TileInfo, "TileInfo")) ->AddArg(WithUnbounded(ARG_INT((int32)InParams.Interpolation, "Interpolation"))) ->AddArg(WithUnbounded(ARG_INT((int32)InParams.Rotation, "Rotation")))
43 Объявляет — TiledBlobPtr Result = RenderJob->InitResult(Name, &DesiredOutputDesc);
44 Вызывает Cycle->AddJob(TargetId, std::move(RenderJob))
46 Возвращает Result
```

<a id="sym-824567"></a>

## Create_Linear_2

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_Gradient.cpp, строка 49 · function

```
TiledBlobPtr Create_Linear_2(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,const T_Gradient::Params & InParams,int32 TargetId)
```

AST · строки 49–74

```
51 Объявляет — RenderMaterial_FXPtr RenderMaterial;
53 Объявляет — FSH_GradientLinear_2::FPermutationDomain PermutationVector;
54 Вызывает PermutationVector.Set<FVar_GradientInterpolation>((int32)InParams.Interpolation)
55 Вызывает PermutationVector.Set<FVar_GradientRotation>(InParams.Rotation)
56 Записывает в RenderMaterial значение TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_GradientLinear_2>(TEXT("T_Gradient_Linear_2"), PermutationVector)
58 Объявляет — FString Name = FString::Printf(TEXT("%s-%d.[%llu]"), *RenderMaterial->GetName(), (int32)InParams.Type, Cycle->GetBatch()->GetBatchId());
60 Вызывает check(RenderMaterial)
62 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(Cycle->GetMix(), TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
63 Объявляет — FTileInfo TileInfo;
64 Вызывает RenderJob ->AddArg(ARG_TILEINFO(TileInfo, "TileInfo")) ->AddArg(WithUnbounded(ARG_INT((int32)InParams.Interpolation, "Interpolation"))) ->AddArg(WithUnbounded(ARG_INT((int32)InParams.Rotation, "Rotation")))
70 Объявляет — TiledBlobPtr Result = RenderJob->InitResult(Name, &DesiredOutputDesc);
71 Вызывает Cycle->AddJob(TargetId, std::move(RenderJob))
73 Возвращает Result
```

<a id="sym-824568"></a>

## Create_Radial

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_Gradient.cpp, строка 76 · function

```
TiledBlobPtr Create_Radial(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,const T_Gradient::Params & InParams,int32 TargetId)
```

AST · строки 76–99

```
78 Объявляет — RenderMaterial_FXPtr RenderMaterial;
80 Объявляет — FSH_GradientRadial::FPermutationDomain PermutationVector;
81 Вызывает PermutationVector.Set<FVar_GradientInterpolation>((int32)InParams.Interpolation)
82 Записывает в RenderMaterial значение TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_GradientRadial>(TEXT("T_Gradient_Radial"), PermutationVector)
84 Объявляет — FString Name = FString::Printf(TEXT("%s-%d.[%llu]"), *RenderMaterial->GetName(), (int32)InParams.Type, Cycle->GetBatch()->GetBatchId());
86 Вызывает check(RenderMaterial)
88 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(Cycle->GetMix(), TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
89 Объявляет — FTileInfo TileInfo;
90 Вызывает RenderJob ->AddArg(ARG_TILEINFO(TileInfo, "TileInfo")) ->AddArg(ARG_VECTOR(FLinearColor(InParams.Center.X, InParams.Center.Y, InParams.Radius, 0), "Center"))
95 Объявляет — TiledBlobPtr Result = RenderJob->InitResult(Name, &DesiredOutputDesc);
96 Вызывает Cycle->AddJob(TargetId, std::move(RenderJob))
98 Возвращает Result
```

<a id="sym-824569"></a>

## Create_Axial

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_Gradient.cpp, строка 101 · function

```
TiledBlobPtr Create_Axial(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,const T_Gradient::Params & InParams,int32 TargetId)
```

AST · строки 101–138

```
103 Объявляет — RenderMaterial_FXPtr RenderMaterial;
105 Объявляет — FSH_GradientRadial::FPermutationDomain PermutationVector;
106 Вызывает PermutationVector.Set<FVar_GradientInterpolation>((int32)InParams.Interpolation)
108 Если (InParams.Type == EGradientType::GT_Axial_1)
109   Записывает в RenderMaterial значение TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_GradientAxial1>(TEXT("T_Gradient_Axial1"), PermutationVector)
110 Иначе
111   Записывает в RenderMaterial значение TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_GradientAxial2>(TEXT("T_Gradient_Axial2"), PermutationVector)
113 Объявляет — FString Name = FString::Printf(TEXT("%s-%d.[%llu]"), *RenderMaterial->GetName(), (int32)InParams.Type, Cycle->GetBatch()->GetBatchId());
115 Вызывает check(RenderMaterial)
117 Объявляет — FVector2f Line = InParams.Point2 - InParams.Point1;
118 Объявляет — float LineLen = Line.Length();
119 Объявляет — FVector2f LineDir = Line;
120 Вызывает LineDir.Normalize()
123 Если (abs(LineLen) < 0.0001f)
124   Возвращает TextureHelper::GetBlack()
126 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(Cycle->GetMix(), TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
127 Объявляет — FTileInfo TileInfo;
128 Вызывает RenderJob ->AddArg(ARG_TILEINFO(TileInfo, "TileInfo")) ->AddArg(ARG_VECTOR(FLinearColor(InParams.Point1.X, InParams.Point1.Y, Line.X, Line.Y), "Line")) ->AddArg(ARG_VECTOR(FLinearColor(LineDir.X, LineDir.Y, Line.SquaredLength(), Line.Length()), "LineDir"))
134 Объявляет — TiledBlobPtr Result = RenderJob->InitResult(Name, &DesiredOutputDesc);
135 Вызывает Cycle->AddJob(TargetId, std::move(RenderJob))
137 Возвращает Result
```

<a id="sym-824570"></a>

## T_Gradient::InitOutputDesc

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_Gradient.cpp, строка 140 · function

```
BufferDescriptor T_Gradient::InitOutputDesc(BufferDescriptor DesiredOutputDesc)
```

AST · строки 140–159

```
142 Объявляет — int32 MaxSize = std::max(DesiredOutputDesc.Width, DesiredOutputDesc.Height);
143 Если (DesiredOutputDesc.Width <= 0 || DesiredOutputDesc.Height <= 0)
145   Записывает в MaxSize значение (MaxSize > 0 ? MaxSize : DefaultSize)
146   Записывает в DesiredOutputDesc.Width значение DesiredOutputDesc.Height = MaxSize
149 Если (DesiredOutputDesc.Format == BufferFormat::Auto)
150   Записывает в DesiredOutputDesc.Format значение BufferFormat::Byte
152 Если (DesiredOutputDesc.ItemsPerPoint == 0)
153   Записывает в DesiredOutputDesc.ItemsPerPoint значение 4
155 Записывает в DesiredOutputDesc.bIsSRGB значение true
156 Записывает в DesiredOutputDesc.DefaultValue значение FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)
158 Возвращает DesiredOutputDesc
```

<a id="sym-824571"></a>

## T_Gradient::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_Gradient.cpp, строка 161 · function

```
TiledBlobPtr T_Gradient::Create(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,const Params & InParams,int32 TargetId)
```

AST · строки 161–181

```
163 Объявляет — RenderMaterial_FXPtr RenderMaterial;
165 Записывает в DesiredOutputDesc значение InitOutputDesc(DesiredOutputDesc)
167 Выбор ветви — switch (InParams.Type)
169   Ветка EGradientType::GT_Linear_1
170     Возвращает Create_Linear_1(Cycle, DesiredOutputDesc, InParams, TargetId)
171   Ветка EGradientType::GT_Linear_2
172     Возвращает Create_Linear_2(Cycle, DesiredOutputDesc, InParams, TargetId)
173   Ветка EGradientType::GT_Radial
174     Возвращает Create_Radial(Cycle, DesiredOutputDesc, InParams, TargetId)
175   Ветка EGradientType::GT_Axial_1
176   Ветка EGradientType::GT_Axial_2
177     Возвращает Create_Axial(Cycle, DesiredOutputDesc, InParams, TargetId)
180 Возвращает nullptr
```

<a id="sym-824572"></a>

## FSH_GradientLinear_1::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_Gradient.h, строка 59 · prototype

```
FSH_GradientLinear_1::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_GradientLinear_1,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824573"></a>

## FSH_GradientLinear_1::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_Gradient.h, строка 60 · prototype

```
FSH_GradientLinear_1::SHADER_USE_PARAMETER_STRUCT(FSH_GradientLinear_1,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824574"></a>

## FSH_GradientLinear_2::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_Gradient.h, строка 75 · prototype

```
FSH_GradientLinear_2::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_GradientLinear_2,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824575"></a>

## FSH_GradientLinear_2::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_Gradient.h, строка 76 · prototype

```
FSH_GradientLinear_2::SHADER_USE_PARAMETER_STRUCT(FSH_GradientLinear_2,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824576"></a>

## FSH_GradientRadial::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_Gradient.h, строка 91 · prototype

```
FSH_GradientRadial::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_GradientRadial,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824577"></a>

## FSH_GradientRadial::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_Gradient.h, строка 92 · prototype

```
FSH_GradientRadial::SHADER_USE_PARAMETER_STRUCT(FSH_GradientRadial,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824578"></a>

## FSH_GradientAxial1::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_Gradient.h, строка 108 · prototype

```
FSH_GradientAxial1::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_GradientAxial1,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824579"></a>

## FSH_GradientAxial1::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_Gradient.h, строка 109 · prototype

```
FSH_GradientAxial1::SHADER_USE_PARAMETER_STRUCT(FSH_GradientAxial1,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824580"></a>

## FSH_GradientAxial2::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_Gradient.h, строка 126 · prototype

```
FSH_GradientAxial2::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_GradientAxial2,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824581"></a>

## FSH_GradientAxial2::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_Gradient.h, строка 127 · prototype

```
FSH_GradientAxial2::SHADER_USE_PARAMETER_STRUCT(FSH_GradientAxial2,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824582"></a>

## T_Gradient::InitOutputDesc

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_Gradient.h, строка 148 · prototype

```
UE_API BufferDescriptor T_Gradient::InitOutputDesc(BufferDescriptor DesiredOutputDesc)
```

[Разбор связанной реализации](symbols-0825.md#sym-824570)

<a id="sym-824583"></a>

## T_Gradient::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_Gradient.h, строка 160 · prototype

```
UE_API TiledBlobPtr T_Gradient::Create(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,const Params & InParams,int32 TargetId=0)
```

[Разбор связанной реализации](symbols-0825.md#sym-824571)

<a id="sym-824584"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_ImageMask.cpp, строка 10 · function

```
void SetupDefaultParameters(FSH_ImageMask::FParameters & params)
```

Передаёт управление FStandardSamplerStates_Setup с аргументами params.SamplerStates. Сам вызов записан как отдельная инструкция.

AST · строки 10–12

```
11 Вызывает FStandardSamplerStates_Setup(params.SamplerStates)
```

<a id="sym-824585"></a>

## T_ImageMask::T_ImageMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_ImageMask.cpp, строка 15 · function

```
T_ImageMask::T_ImageMask()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-824586"></a>

## T_ImageMask::~T_ImageMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_ImageMask.cpp, строка 19 · function

```
T_ImageMask::~T_ImageMask()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-824587"></a>

## FSH_ImageMask::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_ImageMask.h, строка 22 · prototype

```
FSH_ImageMask::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_ImageMask,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824588"></a>

## FSH_ImageMask::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_ImageMask.h, строка 23 · prototype

```
FSH_ImageMask::SHADER_USE_PARAMETER_STRUCT(FSH_ImageMask,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824589"></a>

## FSH_ImageMask::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_ImageMask.h, строка 36 · function

```
bool FSH_ImageMask::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 36–39

```
38 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824590"></a>

## FSH_ImageMask::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_ImageMask.h, строка 41 · function

```
void FSH_ImageMask::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FGlobalShader::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-824591"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_ImageMask.h, строка 46 · prototype

```
void SetupDefaultParameters(FSH_ImageMask::FParameters & params)
```

[Разбор связанной реализации](symbols-0825.md#sym-824584)

<a id="sym-824592"></a>

## T_ImageMask::T_ImageMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_ImageMask.h, строка 58 · prototype

```
UE_API T_ImageMask::T_ImageMask()
```

[Разбор связанной реализации](symbols-0825.md#sym-824585)

<a id="sym-824593"></a>

## T_ImageMask::~T_ImageMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_ImageMask.h, строка 59 · prototype

```
UE_API T_ImageMask::~T_ImageMask()
```

[Разбор связанной реализации](symbols-0825.md#sym-824586)

<a id="sym-824594"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskBlend_Multiply.cpp, строка 9 · function

```
void SetupDefaultParameters(FSH_MaskBlend_Multiply::FParameters & params)
```

Передаёт управление FStandardSamplerStates_Setup с аргументами params.SamplerStates. Сам вызов записан как отдельная инструкция.

AST · строки 9–11

```
10 Вызывает FStandardSamplerStates_Setup(params.SamplerStates)
```

<a id="sym-824595"></a>

## T_MaskBlend_Multiply::T_MaskBlend_Multiply

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskBlend_Multiply.cpp, строка 14 · function

```
T_MaskBlend_Multiply::T_MaskBlend_Multiply()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-824596"></a>

## T_MaskBlend_Multiply::~T_MaskBlend_Multiply

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskBlend_Multiply.cpp, строка 18 · function

```
T_MaskBlend_Multiply::~T_MaskBlend_Multiply()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-824597"></a>

## FSH_MaskBlend_Multiply::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskBlend_Multiply.h, строка 18 · prototype

```
FSH_MaskBlend_Multiply::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_MaskBlend_Multiply,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824598"></a>

## FSH_MaskBlend_Multiply::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskBlend_Multiply.h, строка 19 · prototype

```
FSH_MaskBlend_Multiply::SHADER_USE_PARAMETER_STRUCT(FSH_MaskBlend_Multiply,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824599"></a>

## FSH_MaskBlend_Multiply::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskBlend_Multiply.h, строка 31 · function

```
bool FSH_MaskBlend_Multiply::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 31–34

```
33 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824600"></a>

## FSH_MaskBlend_Multiply::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskBlend_Multiply.h, строка 36 · function

```
void FSH_MaskBlend_Multiply::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FGlobalShader::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-824601"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskBlend_Multiply.h, строка 41 · prototype

```
void SetupDefaultParameters(FSH_MaskBlend_Multiply::FParameters & params)
```

[Разбор связанной реализации](symbols-0825.md#sym-824594)

<a id="sym-824602"></a>

## T_MaskBlend_Multiply::T_MaskBlend_Multiply

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskBlend_Multiply.h, строка 53 · prototype

```
UE_API T_MaskBlend_Multiply::T_MaskBlend_Multiply()
```

[Разбор связанной реализации](symbols-0825.md#sym-824595)

<a id="sym-824603"></a>

## T_MaskBlend_Multiply::~T_MaskBlend_Multiply

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskBlend_Multiply.h, строка 54 · prototype

```
UE_API T_MaskBlend_Multiply::~T_MaskBlend_Multiply()
```

[Разбор связанной реализации](symbols-0825.md#sym-824596)

<a id="sym-824604"></a>

## T_MaskModifier::T_MaskModifier

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.cpp, строка 15 · function

```
T_MaskModifier::T_MaskModifier()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-824605"></a>

## T_MaskModifier::~T_MaskModifier

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.cpp, строка 19 · function

```
T_MaskModifier::~T_MaskModifier()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-824606"></a>

## FSH_BrightnessMaskModifier::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 24 · prototype

```
FSH_BrightnessMaskModifier::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_BrightnessMaskModifier,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824607"></a>

## FSH_BrightnessMaskModifier::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 25 · prototype

```
FSH_BrightnessMaskModifier::SHADER_USE_PARAMETER_STRUCT(FSH_BrightnessMaskModifier,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824608"></a>

## FSH_BrightnessMaskModifier::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 34 · function

```
bool FSH_BrightnessMaskModifier::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 34–37

```
36 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824609"></a>

## FSH_BrightnessMaskModifier::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 38 · function

```
void FSH_BrightnessMaskModifier::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & params,FShaderCompilerEnvironment & env)
```

AST · строки 38–41

```
40 Вызывает env.SetDefine(TEXT("BRIGHTNESS_MODIFIER"), 1)
```

<a id="sym-824610"></a>

## FSH_ClampMaskModifier::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 47 · prototype

```
FSH_ClampMaskModifier::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_ClampMaskModifier,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824611"></a>

## FSH_ClampMaskModifier::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 48 · prototype

```
FSH_ClampMaskModifier::SHADER_USE_PARAMETER_STRUCT(FSH_ClampMaskModifier,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824612"></a>

## FSH_ClampMaskModifier::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 56 · function

```
bool FSH_ClampMaskModifier::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 56–59

```
58 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824613"></a>

## FSH_ClampMaskModifier::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 60 · function

```
void FSH_ClampMaskModifier::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & params,FShaderCompilerEnvironment & env)
```

AST · строки 60–63

```
62 Вызывает env.SetDefine(TEXT("CLAMP_MODIFIER"), 1)
```

<a id="sym-824614"></a>

## FSH_InvertMaskModifier::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 69 · prototype

```
FSH_InvertMaskModifier::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_InvertMaskModifier,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824615"></a>

## FSH_InvertMaskModifier::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 70 · prototype

```
FSH_InvertMaskModifier::SHADER_USE_PARAMETER_STRUCT(FSH_InvertMaskModifier,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824616"></a>

## FSH_InvertMaskModifier::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 77 · function

```
bool FSH_InvertMaskModifier::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 77–80

```
79 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824617"></a>

## FSH_InvertMaskModifier::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 81 · function

```
void FSH_InvertMaskModifier::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & params,FShaderCompilerEnvironment & env)
```

AST · строки 81–84

```
83 Вызывает env.SetDefine(TEXT("INVERT_MODIFIER"), 1)
```

<a id="sym-824618"></a>

## FSH_NormalizeMaskModifier::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 90 · prototype

```
FSH_NormalizeMaskModifier::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_NormalizeMaskModifier,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824619"></a>

## FSH_NormalizeMaskModifier::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 91 · prototype

```
FSH_NormalizeMaskModifier::SHADER_USE_PARAMETER_STRUCT(FSH_NormalizeMaskModifier,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824620"></a>

## FSH_NormalizeMaskModifier::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 98 · function

```
bool FSH_NormalizeMaskModifier::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 98–101

```
100 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824621"></a>

## FSH_NormalizeMaskModifier::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 102 · function

```
void FSH_NormalizeMaskModifier::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & params,FShaderCompilerEnvironment & env)
```

AST · строки 102–105

```
104 Вызывает env.SetDefine(TEXT("NORMALIZE_MODIFIER"), 1)
```

<a id="sym-824622"></a>

## FSH_GradientRemapMaskModifier::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 111 · prototype

```
FSH_GradientRemapMaskModifier::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_GradientRemapMaskModifier,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824623"></a>

## FSH_GradientRemapMaskModifier::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 112 · prototype

```
FSH_GradientRemapMaskModifier::SHADER_USE_PARAMETER_STRUCT(FSH_GradientRemapMaskModifier,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824624"></a>

## FSH_GradientRemapMaskModifier::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 123 · function

```
bool FSH_GradientRemapMaskModifier::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 123–126

```
125 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824625"></a>

## FSH_GradientRemapMaskModifier::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 127 · function

```
void FSH_GradientRemapMaskModifier::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & params,FShaderCompilerEnvironment & env)
```

AST · строки 127–130

```
129 Вызывает env.SetDefine(TEXT("GRADIENT_REMAP_MODIFIER"), 1)
```

<a id="sym-824626"></a>

## FSH_PosterizeMaskModifier::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 136 · prototype

```
FSH_PosterizeMaskModifier::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_PosterizeMaskModifier,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824627"></a>

## FSH_PosterizeMaskModifier::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 137 · prototype

```
FSH_PosterizeMaskModifier::SHADER_USE_PARAMETER_STRUCT(FSH_PosterizeMaskModifier,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824628"></a>

## FSH_PosterizeMaskModifier::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 145 · function

```
bool FSH_PosterizeMaskModifier::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 145–148

```
147 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824629"></a>

## FSH_PosterizeMaskModifier::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 149 · function

```
void FSH_PosterizeMaskModifier::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & params,FShaderCompilerEnvironment & env)
```

AST · строки 149–152

```
151 Вызывает env.SetDefine(TEXT("POSTERIZE_MODIFIER"), 1)
```

<a id="sym-824630"></a>

## T_MaskModifier::T_MaskModifier

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 163 · prototype

```
UE_API T_MaskModifier::T_MaskModifier()
```

[Разбор связанной реализации](symbols-0825.md#sym-824604)

<a id="sym-824631"></a>

## T_MaskModifier::~T_MaskModifier

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_MaskModifier.h, строка 164 · prototype

```
UE_API T_MaskModifier::~T_MaskModifier()
```

[Разбор связанной реализации](symbols-0825.md#sym-824605)

<a id="sym-824632"></a>

## T_NoiseMask::T_NoiseMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_NoiseMask.cpp, строка 13 · function

```
T_NoiseMask::T_NoiseMask()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-824633"></a>

## T_NoiseMask::~T_NoiseMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_NoiseMask.cpp, строка 17 · function

```
T_NoiseMask::~T_NoiseMask()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-824634"></a>

## FSH_NoiseMask::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_NoiseMask.h, строка 36 · prototype

```
FSH_NoiseMask::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_NoiseMask,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824635"></a>

## FSH_NoiseMask::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_NoiseMask.h, строка 37 · prototype

```
FSH_NoiseMask::SHADER_USE_PARAMETER_STRUCT(FSH_NoiseMask,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824636"></a>

## FSH_NoiseMask::RemapPermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_NoiseMask.h, строка 55 · function

```
FPermutationDomain FSH_NoiseMask::RemapPermutation(FPermutationDomain PermutationVector)
```

AST · строки 55–58

```
57 Возвращает PermutationVector
```

<a id="sym-824637"></a>

## FSH_NoiseMask::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_NoiseMask.h, строка 60 · function

```
bool FSH_NoiseMask::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 60–63

```
62 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824638"></a>

## T_NoiseMask::T_NoiseMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_NoiseMask.h, строка 76 · prototype

```
UE_API T_NoiseMask::T_NoiseMask()
```

[Разбор связанной реализации](symbols-0825.md#sym-824632)

<a id="sym-824639"></a>

## T_NoiseMask::~T_NoiseMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_NoiseMask.h, строка 77 · prototype

```
UE_API T_NoiseMask::~T_NoiseMask()
```

[Разбор связанной реализации](symbols-0825.md#sym-824633)

<a id="sym-824640"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_NormalMask.cpp, строка 8 · function

```
void SetupDefaultParameters(FSH_NormalMask::FParameters & params)
```

Передаёт управление FStandardSamplerStates_Setup с аргументами params.SamplerStates. Сам вызов записан как отдельная инструкция.

AST · строки 8–10

```
9 Вызывает FStandardSamplerStates_Setup(params.SamplerStates)
```

<a id="sym-824641"></a>

## T_NormalMask::T_NormalMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_NormalMask.cpp, строка 12 · function

```
T_NormalMask::T_NormalMask()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-824642"></a>

## T_NormalMask::~T_NormalMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_NormalMask.cpp, строка 16 · function

```
T_NormalMask::~T_NormalMask()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-824643"></a>

## FSH_NormalMask::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_NormalMask.h, строка 23 · prototype

```
FSH_NormalMask::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_NormalMask,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824644"></a>

## FSH_NormalMask::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_NormalMask.h, строка 24 · prototype

```
FSH_NormalMask::SHADER_USE_PARAMETER_STRUCT(FSH_NormalMask,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824645"></a>

## FSH_NormalMask::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_NormalMask.h, строка 43 · function

```
bool FSH_NormalMask::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 43–46

```
45 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824646"></a>

## FSH_NormalMask::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_NormalMask.h, строка 48 · function

```
void FSH_NormalMask::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FGlobalShader::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-824647"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_NormalMask.h, строка 53 · prototype

```
void SetupDefaultParameters(FSH_NormalMask::FParameters & params)
```

[Разбор связанной реализации](symbols-0825.md#sym-824640)

<a id="sym-824648"></a>

## T_NormalMask::T_NormalMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_NormalMask.h, строка 65 · prototype

```
UE_API T_NormalMask::T_NormalMask()
```

[Разбор связанной реализации](symbols-0825.md#sym-824641)

<a id="sym-824649"></a>

## T_NormalMask::~T_NormalMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_NormalMask.h, строка 66 · prototype

```
UE_API T_NormalMask::~T_NormalMask()
```

[Разбор связанной реализации](symbols-0825.md#sym-824642)

<a id="sym-824650"></a>

## T_PatternMask::T_PatternMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_PatternMask.cpp, строка 17 · function

```
T_PatternMask::T_PatternMask()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-824651"></a>

## T_PatternMask::~T_PatternMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_PatternMask.cpp, строка 21 · function

```
T_PatternMask::~T_PatternMask()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-824652"></a>

## FSH_PatternMask::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_PatternMask.h, строка 37 · prototype

```
FSH_PatternMask::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_PatternMask,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824653"></a>

## FSH_PatternMask::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_PatternMask.h, строка 38 · prototype

```
FSH_PatternMask::SHADER_USE_PARAMETER_STRUCT(FSH_PatternMask,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824654"></a>

## FSH_PatternMask::RemapPermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_PatternMask.h, строка 70 · function

```
FPermutationDomain FSH_PatternMask::RemapPermutation(FPermutationDomain PermutationVector)
```

AST · строки 70–73

```
72 Возвращает PermutationVector
```

<a id="sym-824655"></a>

## FSH_PatternMask::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_PatternMask.h, строка 75 · function

```
bool FSH_PatternMask::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 75–78

```
77 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824656"></a>

## T_PatternMask::T_PatternMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_PatternMask.h, строка 91 · prototype

```
UE_API T_PatternMask::T_PatternMask()
```

[Разбор связанной реализации](symbols-0825.md#sym-824650)

<a id="sym-824657"></a>

## T_PatternMask::~T_PatternMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_PatternMask.h, строка 92 · prototype

```
UE_API T_PatternMask::~T_PatternMask()
```

[Разбор связанной реализации](symbols-0825.md#sym-824651)

<a id="sym-824658"></a>

## T_PositionGradientMask::T_PositionGradientMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_PositionGradientMask.cpp, строка 10 · function

```
T_PositionGradientMask::T_PositionGradientMask()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-824659"></a>

## T_PositionGradientMask::~T_PositionGradientMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_PositionGradientMask.cpp, строка 14 · function

```
T_PositionGradientMask::~T_PositionGradientMask()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-824660"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_PositionGradientMask.cpp, строка 18 · function

```
void SetupDefaultParameters(FSH_PositionGradientMask::FParameters & params)
```

Передаёт управление FStandardSamplerStates_Setup с аргументами params.SamplerStates. Сам вызов записан как отдельная инструкция.

AST · строки 18–20

```
19 Вызывает FStandardSamplerStates_Setup(params.SamplerStates)
```

<a id="sym-824661"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_PositionGradientMask.cpp, строка 22 · function

```
void SetupDefaultParameters(FSH_CombineDisplacementAndWorldPos::FParameters & params)
```

Передаёт управление FStandardSamplerStates_Setup с аргументами params.SamplerStates. Сам вызов записан как отдельная инструкция.

AST · строки 22–24

```
23 Вызывает FStandardSamplerStates_Setup(params.SamplerStates)
```

<a id="sym-824662"></a>

## FSH_PositionGradientMask::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_PositionGradientMask.h, строка 23 · prototype

```
FSH_PositionGradientMask::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_PositionGradientMask,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824663"></a>

## FSH_PositionGradientMask::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_PositionGradientMask.h, строка 24 · prototype

```
FSH_PositionGradientMask::SHADER_USE_PARAMETER_STRUCT(FSH_PositionGradientMask,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824664"></a>

## FSH_PositionGradientMask::RemapPermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_PositionGradientMask.h, строка 43 · function

```
FPermutationDomain FSH_PositionGradientMask::RemapPermutation(FPermutationDomain PermutationVector)
```

AST · строки 43–46

```
45 Возвращает PermutationVector
```

<a id="sym-824665"></a>

## FSH_PositionGradientMask::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_PositionGradientMask.h, строка 48 · function

```
bool FSH_PositionGradientMask::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 48–51

```
50 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824666"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_PositionGradientMask.h, строка 53 · prototype

```
void SetupDefaultParameters(FSH_PositionGradientMask::FParameters & params)
```

[Разбор связанной реализации](symbols-0825.md#sym-824660)

<a id="sym-824667"></a>

## FSH_CombineDisplacementAndWorldPos::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_PositionGradientMask.h, строка 63 · prototype

```
FSH_CombineDisplacementAndWorldPos::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_CombineDisplacementAndWorldPos,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824668"></a>

## FSH_CombineDisplacementAndWorldPos::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_PositionGradientMask.h, строка 64 · prototype

```
FSH_CombineDisplacementAndWorldPos::SHADER_USE_PARAMETER_STRUCT(FSH_CombineDisplacementAndWorldPos,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824669"></a>

## FSH_CombineDisplacementAndWorldPos::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_PositionGradientMask.h, строка 78 · function

```
bool FSH_CombineDisplacementAndWorldPos::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 78–81

```
80 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824670"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_PositionGradientMask.h, строка 83 · prototype

```
void SetupDefaultParameters(FSH_CombineDisplacementAndWorldPos::FParameters & params)
```

[Разбор связанной реализации](symbols-0825.md#sym-824661)

<a id="sym-824671"></a>

## T_PositionGradientMask::T_PositionGradientMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_PositionGradientMask.h, строка 95 · prototype

```
UE_API T_PositionGradientMask::T_PositionGradientMask()
```

[Разбор связанной реализации](symbols-0825.md#sym-824658)

<a id="sym-824672"></a>

## T_PositionGradientMask::~T_PositionGradientMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_PositionGradientMask.h, строка 96 · prototype

```
UE_API T_PositionGradientMask::~T_PositionGradientMask()
```

[Разбор связанной реализации](symbols-0825.md#sym-824659)

<a id="sym-824673"></a>

## RegularPolygon::SectorAngle

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_ShapeMask.cpp, строка 21 · function

```
float RegularPolygon::SectorAngle(int32 N)
```

AST · строки 21–21

```
21 Возвращает UE_TWO_PI / double(N)
```

<a id="sym-824674"></a>

## RegularPolygon::SectorAngleCos

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_ShapeMask.cpp, строка 22 · function

```
float RegularPolygon::SectorAngleCos(int32 N)
```

AST · строки 22–22

```
22 Возвращает cos(SectorAngle(N))
```

<a id="sym-824675"></a>

## RegularPolygon::SectorAngleSin

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_ShapeMask.cpp, строка 23 · function

```
float RegularPolygon::SectorAngleSin(int32 N)
```

AST · строки 23–23

```
23 Возвращает sin(SectorAngle(N))
```

<a id="sym-824676"></a>

## RegularPolygon::VertexAngle

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_ShapeMask.cpp, строка 26 · function

```
float RegularPolygon::VertexAngle(int32 N)
```

AST · строки 26–26

```
26 Возвращает (UE_PI - SectorAngle(N)) * 0.5
```

<a id="sym-824677"></a>

## RegularPolygon::VertexAngleCos

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_ShapeMask.cpp, строка 27 · function

```
float RegularPolygon::VertexAngleCos(int32 N)
```

AST · строки 27–27

```
27 Возвращает cos(VertexAngle(N))
```

<a id="sym-824678"></a>

## RegularPolygon::VertexAngleSin

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_ShapeMask.cpp, строка 28 · function

```
float RegularPolygon::VertexAngleSin(int32 N)
```

AST · строки 28–28

```
28 Возвращает sin(VertexAngle(N))
```

<a id="sym-824679"></a>

## T_ShapeMask::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_ShapeMask.cpp, строка 34 · function

```
TiledBlobPtr T_ShapeMask::Create(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,EShapeMaskType ShapeType,const FParams & Params,int32 TargetId)
```

AST · строки 34–130

```
38 Объявляет — auto ShaderParams = Params;
39 Объявляет — int32 ShaderShapeType = (int32)ShapeType;
40 Выбор ветви — switch (ShapeType)
42   Ветка EShapeMaskType::Circle
43     Записывает в ShaderParams.Size.X значение std::max(0.0001f, ShaderParams.Size.X)
44     Записывает в ShaderParams.Size.Y значение ShaderParams.Size.X
45     Записывает в ShaderParams.Rounding значение 0
46     Выходит из ближайшего цикла или switch — break;
48   Ветка EShapeMaskType::Ellipse
49     Записывает в ShaderParams.Size.X значение std::max(0.0001f, ShaderParams.Size.X)
50     Записывает в ShaderParams.Size.Y значение std::max(0.0001f, ShaderParams.Size.Y)
53     Если (ShaderParams.Size.X == ShaderParams.Size.Y)
55       Записывает в ShaderShapeType значение (int32)EShapeMaskType::Circle
57     Записывает в ShaderParams.Rounding значение 0
58     Выходит из ближайшего цикла или switch — break;
60   Ветка EShapeMaskType::Segment
61     Записывает в ShaderParams.Rounding значение std::max(0.001f, Params.Rounding)
62     Выходит из ближайшего цикла или switch — break;
64   Ветка EShapeMaskType::Rect
65     Выходит из ближайшего цикла или switch — break;
67   Ветка EShapeMaskType::Triangle
68     Записывает в ShaderParams.Rounding значение std::min(0.98f, Params.Rounding)
69     Выходит из ближайшего цикла или switch — break;
71   Ветка EShapeMaskType::Pentagon
72     Записывает в ShaderParams.Rounding значение std::min(0.98f, Params.Rounding)
73     Выходит из ближайшего цикла или switch — break;
74   Ветка EShapeMaskType::Hexagon
75     Записывает в ShaderParams.Rounding значение std::min(0.98f, Params.Rounding)
76     Выходит из ближайшего цикла или switch — break;
77   Ветка EShapeMaskType::RegularPolygon_7
79   Ветка default
80     Записывает в ShaderParams.Rounding значение std::min(0.98f, Params.Rounding)
81     Выходит из ближайшего цикла или switch — break;
84 Объявляет — FSH_ShapeMask::FPermutationDomain PermutationVector;
85 Вызывает PermutationVector.Set<FVar_ShapeType>(ShaderShapeType)
87 Объявляет — const RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_ShapeMask>(TEXT("T_ShapeMask"), PermutationVector);
88 Вызывает check(RenderMaterial)
91 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(Cycle->GetMix(), TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
92 Объявляет — FTileInfo TileInfo;
93 Вызывает RenderJob ->AddArg(ARG_TILEINFO(TileInfo, "TileInfo")) ->AddArg(ARG_INT(ShaderShapeType, "ShapeType")) /// Adding the shape type arg to hash the job result ->AddArg(ARG_FLOAT(cos(ShaderParams.Rotation), "RotateX")) ->AddArg(ARG_FLOAT(sin(ShaderParams.Rotation), "RotateY")) ->AddArg(ARG_FLOAT(ShaderParams.Size.X, "ParamX")) ->AddArg(ARG_FLOAT(ShaderParams.Size.Y, "ParamY")) ->AddArg(ARG_FLOAT(ShaderParams.Rounding, "Rounding")) ->AddArg(ARG_FLOAT(ShaderParams.BevelWidth, "BevelWidth")) ->AddArg(ARG_FLOAT(ShaderParams.BevelCurve, "BevelCurve")) ->AddArg(ARG_FLOAT(ShaderParams.BlendSDF, "BlendSDF")) ->AddArg(std::make_shared<JobArg_ForceTiling>())
108 Объявляет — FString Name = FString::Printf(TEXT("ShapeMask.[%llu]"), Cycle->GetBatch()->GetBatchId());
111 Объявляет — int32 MaxSize = std::max(DesiredOutputDesc.Width, DesiredOutputDesc.Height);
112 Если (DesiredOutputDesc.Width <= 0 || DesiredOutputDesc.Height <= 0)
114   Записывает в MaxSize значение (MaxSize > 0 ? MaxSize : DefaultSize)
115   Записывает в DesiredOutputDesc.Width значение DesiredOutputDesc.Height = MaxSize
118 Если (DesiredOutputDesc.Format == BufferFormat::Auto)
119   Записывает в DesiredOutputDesc.Format значение BufferFormat::Byte
121 Если (DesiredOutputDesc.ItemsPerPoint == 0)
122   Записывает в DesiredOutputDesc.ItemsPerPoint значение 1
124 Записывает в DesiredOutputDesc.DefaultValue значение FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)
126 Объявляет — TiledBlobPtr Result = RenderJob->InitResult(Name,&DesiredOutputDesc);
127 Вызывает Cycle->AddJob(TargetId, std::move(RenderJob))
129 Возвращает Result
```

<a id="sym-824680"></a>

## FSH_ShapeMask::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_ShapeMask.h, строка 67 · prototype

```
FSH_ShapeMask::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_ShapeMask,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824681"></a>

## FSH_ShapeMask::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_ShapeMask.h, строка 68 · prototype

```
FSH_ShapeMask::SHADER_USE_PARAMETER_STRUCT(FSH_ShapeMask,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824682"></a>

## FSH_ShapeMask::RemapPermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_ShapeMask.h, строка 87 · function

```
FPermutationDomain FSH_ShapeMask::RemapPermutation(FPermutationDomain PermutationVector)
```

AST · строки 87–90

```
89 Возвращает PermutationVector
```

<a id="sym-824683"></a>

## FSH_ShapeMask::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_ShapeMask.h, строка 92 · function

```
bool FSH_ShapeMask::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 92–95

```
94 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824684"></a>

## T_ShapeMask::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mask/T_ShapeMask.h, строка 118 · prototype

```
UE_API TiledBlobPtr T_ShapeMask::Create(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,EShapeMaskType ShapeMaskType,const FParams & Params,int32 TargetId=0)
```

[Разбор связанной реализации](symbols-0825.md#sym-824679)

<a id="sym-824685"></a>

## T_MeshDilateUVs::T_MeshDilateUVs

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshDilateUVs.cpp, строка 14 · function

```
T_MeshDilateUVs::T_MeshDilateUVs()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-824686"></a>

## T_MeshDilateUVs::~T_MeshDilateUVs

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshDilateUVs.cpp, строка 18 · function

```
T_MeshDilateUVs::~T_MeshDilateUVs()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-824687"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshDilateUVs.cpp, строка 22 · function

```
void SetupDefaultParameters(FSH_DilateMeshTexture::FParameters & Params)
```

Передаёт управление FStandardSamplerStates_Setup с аргументами Params.SamplerStates. Сам вызов записан как отдельная инструкция.

AST · строки 22–24

```
23 Вызывает FStandardSamplerStates_Setup(Params.SamplerStates)
```

<a id="sym-824688"></a>

## T_MeshDilateUVs::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshDilateUVs.cpp, строка 26 · function

```
TiledBlobPtr T_MeshDilateUVs::Create(MixUpdateCyclePtr Cycle,int32 TargetId,TiledBlobPtr SourceTexture)
```

AST · строки 26–55

```
28 Объявляет — RenderMaterial_FXPtr transform = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_DilateMeshTexture>(TEXT("T_MeshDilateUVs"));
29 Вызывает check(transform)
31 Объявляет — JobUPtr JobP = std::make_unique<Job>(Cycle->GetMix(), TargetId, std::static_pointer_cast<BlobTransform>(transform));
33 Вызывает JobP ->AddArg(ARG_BLOB(SourceTexture, "SourceTexture")) ->AddArg(ARG_FLOAT(1.0f / (float)SourceTexture->GetWidth(), "InvSourceWidth")) ->AddArg(ARG_FLOAT(1.0f / (float)SourceTexture->GetHeight(), "InvSourceHeight")) ->AddArg(ARG_FLOAT(5.0f, "Steps"))
40 Вызывает JobP->SetTiled(false)
42 Объявляет — FString name = FString::Printf(TEXT("[%s].[TargetId-%d] Dilated"), *SourceTexture->Name(), TargetId);
43 Объявляет — TiledBlobPtr Result;
46 Записывает в Result значение JobP->InitResult(name, &SourceTexture->GetDescriptor())
47 Вызывает Cycle->AddJob(TargetId, std::move(JobP))
50 Вызывает Result->MakeSingleBlob()
52 Вызывает Result->GetBufferRef()->SetDeviceTransferChain({ DeviceType::FX, DeviceType::MemCompressed, DeviceType::Disk })
54 Возвращает Result
```

<a id="sym-824689"></a>

## FSH_DilateMeshTexture::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshDilateUVs.h, строка 18 · prototype

```
FSH_DilateMeshTexture::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_DilateMeshTexture,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824690"></a>

## FSH_DilateMeshTexture::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshDilateUVs.h, строка 19 · prototype

```
FSH_DilateMeshTexture::SHADER_USE_PARAMETER_STRUCT(FSH_DilateMeshTexture,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824691"></a>

## FSH_DilateMeshTexture::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshDilateUVs.h, строка 30 · function

```
bool FSH_DilateMeshTexture::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 30–33

```
32 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824692"></a>

## FSH_DilateMeshTexture::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshDilateUVs.h, строка 35 · function

```
void FSH_DilateMeshTexture::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & params,FShaderCompilerEnvironment & env)
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-824693"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshDilateUVs.h, строка 39 · prototype

```
void SetupDefaultParameters(FSH_DilateMeshTexture::FParameters & params)
```

[Разбор связанной реализации](symbols-0825.md#sym-824687)

<a id="sym-824694"></a>

## T_MeshDilateUVs::T_MeshDilateUVs

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshDilateUVs.h, строка 48 · prototype

```
UE_API T_MeshDilateUVs::T_MeshDilateUVs()
```

[Разбор связанной реализации](symbols-0825.md#sym-824685)

<a id="sym-824695"></a>

## T_MeshDilateUVs::~T_MeshDilateUVs

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshDilateUVs.h, строка 49 · prototype

```
UE_API T_MeshDilateUVs::~T_MeshDilateUVs()
```

[Разбор связанной реализации](symbols-0825.md#sym-824686)

<a id="sym-824696"></a>

## T_MeshDilateUVs::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshDilateUVs.h, строка 54 · prototype

```
UE_API TiledBlobPtr T_MeshDilateUVs::Create(MixUpdateCyclePtr cycle,int32 targetId,TiledBlobPtr sourceTexture)
```

[Разбор связанной реализации](symbols-0825.md#sym-824688)

Комментарий исходника

```

Static functions
```

<a id="sym-824697"></a>

## T_MeshEncodedAsTexture::T_MeshEncodedAsTexture

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.cpp, строка 23 · function

```
T_MeshEncodedAsTexture::T_MeshEncodedAsTexture()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-824698"></a>

## T_MeshEncodedAsTexture::~T_MeshEncodedAsTexture

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.cpp, строка 27 · function

```
T_MeshEncodedAsTexture::~T_MeshEncodedAsTexture()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-824699"></a>

## CreateGenericJob

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.cpp, строка 32 · function

```
JobUPtr CreateGenericJob(MixUpdateCyclePtr Cycle,int32 TargetId,FString Suffix,FLinearColor ClearColor=FLinearColor::Black,int ItemsPerPoint=4)
```

AST · строки 32–71

```
34 Объявляет — FString materialName = FString::Printf(TEXT("T_Mesh_%s"), *Suffix);
35 Объявляет — RenderMaterial_FXPtr transform = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Type, FSH_Type>(materialName);
36 Вызывает check(transform)
38 Объявляет — RenderMeshPtr RMesh = Cycle->GetMix()->GetSettings()->Target(TargetId)->GetMesh();
40 Объявляет — JobUPtr JobP = std::make_unique<Job>(Cycle->GetMix(), TargetId, std::static_pointer_cast<BlobTransform>(transform));
42 Вызывает JobP ->AddArg(ARG_MESH(RMesh, TargetId))
45 Вызывает JobP->SetTiled(false)
47 Объявляет — FString Name = FString::Printf(TEXT("[%s].[%d] %s"), *RMesh->Name(), TargetId, *Suffix);
49 Объявляет — int32 RequiredWidth = FMath::Max(T_MeshEncodedAsTexture::s_minMeshmapRes, Cycle->GetMix()->Width());
50 Объявляет — int32 RequiredHeight = FMath::Max(T_MeshEncodedAsTexture::s_minMeshmapRes, Cycle->GetMix()->Height());
52 Объявляет — BufferDescriptor Desc;
53 Записывает в Desc.Width значение RequiredWidth
54 Записывает в Desc.Height значение RequiredHeight
55 Записывает в Desc.Format значение BufferFormat::Float
56 Записывает в Desc.ItemsPerPoint значение ItemsPerPoint
57 Записывает в Desc.DefaultValue значение ClearColor
61 Объявляет — TiledBlobPtr Result = JobP->InitResult(Name, &Desc);
64 Вызывает Result->MakeSingleBlob()
68 Вызывает Result->GetBufferRef()->SetDeviceTransferChain(DeviceBuffer::FXOnlyTransferChain)
70 Возвращает JobP
```

<a id="sym-824700"></a>

## T_MeshEncodedAsTexture::Create_WorldPos

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.cpp, строка 73 · function

```
TiledBlobPtr T_MeshEncodedAsTexture::Create_WorldPos(MixUpdateCyclePtr Cycle,int32 TargetId)
```

AST · строки 73–87

```
75 Объявляет — JobUPtr JobP = CreateGenericJob<VSH_MeshTexture_WorldPos, FSH_MeshTexture_WorldPos>(Cycle, TargetId, TEXT("WorldPos"), FLinearColor(-2, -2, -2, 0));
77 Объявляет — RenderMeshPtr RMesh = Cycle->GetMix()->GetSettings()->Target(TargetId)->GetMesh();
79 Вызывает JobP ->AddArg(ARG_VECTOR3(RMesh->OriginalBounds().Min, "BoundsMin")) ->AddArg(ARG_VECTOR3(RMesh->InvOriginalBoundsDiameter(), "InvBoundsDiameter"))
84 Объявляет — JobPtrW JobW = Cycle->AddJob(TargetId, std::move(JobP));
86 Возвращает JobW.lock()->GetResult()
```

<a id="sym-824701"></a>

## T_MeshEncodedAsTexture::Create_WorldNormals

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.cpp, строка 89 · function

```
TiledBlobPtr T_MeshEncodedAsTexture::Create_WorldNormals(MixUpdateCyclePtr Cycle,int32 TargetId)
```

AST · строки 89–94

```
91 Объявляет — auto JobP = CreateGenericJob<VSH_MeshTexture, FSH_MeshTexture_WorldNormals>(Cycle, TargetId, TEXT("WorldNormals"), FLinearColor(-2, -2, -2, 0));
92 Объявляет — JobPtrW JobW = Cycle->AddJob(TargetId, std::move(JobP));
93 Возвращает JobW.lock()->GetResult()
```

<a id="sym-824702"></a>

## T_MeshEncodedAsTexture::Create_WorldTangents

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.cpp, строка 96 · function

```
TiledBlobPtr T_MeshEncodedAsTexture::Create_WorldTangents(MixUpdateCyclePtr Cycle,int32 TargetId)
```

AST · строки 96–102

```
98 Объявляет — auto JobP = CreateGenericJob<VSH_MeshTexture, FSH_MeshTexture_WorldTangents>(Cycle, TargetId, TEXT("WorldTangents"), FLinearColor(-2, -2, -2, 0));
99 Объявляет — JobPtrW JobW = Cycle->AddJob(TargetId, std::move(JobP));
100 Возвращает JobW.lock()->GetResult()
```

<a id="sym-824703"></a>

## T_MeshEncodedAsTexture::Create_WorldUVMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.cpp, строка 104 · function

```
TiledBlobPtr T_MeshEncodedAsTexture::Create_WorldUVMask(MixUpdateCyclePtr Cycle,int32 TargetId)
```

AST · строки 104–110

```
106 Объявляет — auto JobP = CreateGenericJob<VSH_MeshTexture, FSH_MeshTexture_WorldUVMask>(Cycle, TargetId, TEXT("WorldUVMask"), FLinearColor::Black, 1);
107 Объявляет — JobPtrW JobW = Cycle->AddJob(TargetId, std::move(JobP));
108 Возвращает JobW.lock()->GetResult()
```

<a id="sym-824704"></a>

## VSH_MeshTexture::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 19 · prototype

```
VSH_MeshTexture::DECLARE_EXPORTED_GLOBAL_SHADER(VSH_MeshTexture,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824705"></a>

## VSH_MeshTexture::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 20 · prototype

```
VSH_MeshTexture::SHADER_USE_PARAMETER_STRUCT(VSH_MeshTexture,VSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824706"></a>

## VSH_MeshTexture::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 26 · function

```
bool VSH_MeshTexture::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 26–29

```
28 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824707"></a>

## VSH_MeshTexture_WorldPos::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 36 · prototype

```
VSH_MeshTexture_WorldPos::DECLARE_EXPORTED_GLOBAL_SHADER(VSH_MeshTexture_WorldPos,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824708"></a>

## VSH_MeshTexture_WorldPos::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 37 · prototype

```
VSH_MeshTexture_WorldPos::SHADER_USE_PARAMETER_STRUCT(VSH_MeshTexture_WorldPos,VSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824709"></a>

## VSH_MeshTexture_WorldPos::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 45 · function

```
bool VSH_MeshTexture_WorldPos::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 45–48

```
47 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824710"></a>

## FSH_MeshTexture_WorldPos::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 55 · prototype

```
FSH_MeshTexture_WorldPos::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_MeshTexture_WorldPos,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824711"></a>

## FSH_MeshTexture_WorldPos::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 56 · prototype

```
FSH_MeshTexture_WorldPos::SHADER_USE_PARAMETER_STRUCT(FSH_MeshTexture_WorldPos,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824712"></a>

## FSH_MeshTexture_WorldPos::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 62 · function

```
bool FSH_MeshTexture_WorldPos::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 62–65

```
64 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824713"></a>

## FSH_MeshTexture_WorldPos::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 67 · function

```
void FSH_MeshTexture_WorldPos::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & params,FShaderCompilerEnvironment & env)
```

AST · строки 67–69

```
68 Пустое тело функции.
```

<a id="sym-824714"></a>

## FSH_MeshTexture_WorldNormals::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 76 · prototype

```
FSH_MeshTexture_WorldNormals::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_MeshTexture_WorldNormals,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824715"></a>

## FSH_MeshTexture_WorldNormals::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 77 · prototype

```
FSH_MeshTexture_WorldNormals::SHADER_USE_PARAMETER_STRUCT(FSH_MeshTexture_WorldNormals,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824716"></a>

## FSH_MeshTexture_WorldNormals::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 83 · function

```
bool FSH_MeshTexture_WorldNormals::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 83–86

```
85 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824717"></a>

## FSH_MeshTexture_WorldNormals::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 88 · function

```
void FSH_MeshTexture_WorldNormals::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & params,FShaderCompilerEnvironment & env)
```

AST · строки 88–90

```
89 Пустое тело функции.
```

<a id="sym-824718"></a>

## FSH_MeshTexture_WorldTangents::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 97 · prototype

```
FSH_MeshTexture_WorldTangents::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_MeshTexture_WorldTangents,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824719"></a>

## FSH_MeshTexture_WorldTangents::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 98 · prototype

```
FSH_MeshTexture_WorldTangents::SHADER_USE_PARAMETER_STRUCT(FSH_MeshTexture_WorldTangents,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824720"></a>

## FSH_MeshTexture_WorldTangents::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 104 · function

```
bool FSH_MeshTexture_WorldTangents::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 104–107

```
106 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824721"></a>

## FSH_MeshTexture_WorldTangents::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 109 · function

```
void FSH_MeshTexture_WorldTangents::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & params,FShaderCompilerEnvironment & env)
```

AST · строки 109–111

```
110 Пустое тело функции.
```

<a id="sym-824722"></a>

## FSH_MeshTexture_WorldUVMask::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 118 · prototype

```
FSH_MeshTexture_WorldUVMask::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_MeshTexture_WorldUVMask,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824723"></a>

## FSH_MeshTexture_WorldUVMask::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 119 · prototype

```
FSH_MeshTexture_WorldUVMask::SHADER_USE_PARAMETER_STRUCT(FSH_MeshTexture_WorldUVMask,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824724"></a>

## FSH_MeshTexture_WorldUVMask::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 125 · function

```
bool FSH_MeshTexture_WorldUVMask::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 125–128

```
127 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824725"></a>

## FSH_MeshTexture_WorldUVMask::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 130 · function

```
void FSH_MeshTexture_WorldUVMask::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & params,FShaderCompilerEnvironment & env)
```

AST · строки 130–132

```
131 Пустое тело функции.
```

<a id="sym-824726"></a>

## T_MeshEncodedAsTexture::T_MeshEncodedAsTexture

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 140 · prototype

```
UE_API T_MeshEncodedAsTexture::T_MeshEncodedAsTexture()
```

[Разбор связанной реализации](symbols-0825.md#sym-824697)

<a id="sym-824727"></a>

## T_MeshEncodedAsTexture::~T_MeshEncodedAsTexture

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 141 · prototype

```
UE_API T_MeshEncodedAsTexture::~T_MeshEncodedAsTexture()
```

[Разбор связанной реализации](symbols-0825.md#sym-824698)

<a id="sym-824728"></a>

## T_MeshEncodedAsTexture::Create_WorldPos

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 146 · prototype

```
UE_API TiledBlobPtr T_MeshEncodedAsTexture::Create_WorldPos(MixUpdateCyclePtr cycle,int32 targetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824700)

Комментарий исходника

```

Static functions
```

<a id="sym-824729"></a>

## T_MeshEncodedAsTexture::Create_WorldNormals

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 147 · prototype

```
UE_API TiledBlobPtr T_MeshEncodedAsTexture::Create_WorldNormals(MixUpdateCyclePtr cycle,int32 targetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824701)

<a id="sym-824730"></a>

## T_MeshEncodedAsTexture::Create_WorldTangents

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 148 · prototype

```
UE_API TiledBlobPtr T_MeshEncodedAsTexture::Create_WorldTangents(MixUpdateCyclePtr cycle,int32 targetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824702)

<a id="sym-824731"></a>

## T_MeshEncodedAsTexture::Create_WorldUVMask

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mesh/T_MeshEncodedAsTexture.h, строка 149 · prototype

```
UE_API TiledBlobPtr T_MeshEncodedAsTexture::Create_WorldUVMask(MixUpdateCyclePtr cycle,int32 targetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824703)

<a id="sym-824732"></a>

## T_InvalidateTiles::T_InvalidateTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_InvalidateTiles.cpp, строка 7 · function

```
T_InvalidateTiles::T_InvalidateTiles()
```

AST · строки 7–9

```
7 Инициализирует — : BlobTransform(TEXT("T_InvalidateTiles"))
8 Пустое тело функции.
```

<a id="sym-824733"></a>

## T_InvalidateTiles::~T_InvalidateTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_InvalidateTiles.cpp, строка 11 · function

```
T_InvalidateTiles::~T_InvalidateTiles()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-824734"></a>

## T_InvalidateTiles::TargetDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_InvalidateTiles.cpp, строка 15 · function

```
Device * T_InvalidateTiles::TargetDevice(size_t index) const
```

Возвращает результат Device_FX::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает Device_FX::Get()
```

<a id="sym-824735"></a>

## T_InvalidateTiles::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_InvalidateTiles.cpp, строка 20 · function

```
AsyncTransformResultPtr T_InvalidateTiles::Exec(const TransformArgs & args)
```

AST · строки 20–35

```
24 Вызывает check(IsInRenderingThread())
28 Вызывает check(args.Target.expired())
29 Вызывает check(args.Cycle)
31 Объявляет — MixUpdateCyclePtr cycle = args.Cycle;
32 Вызывает cycle->GetTarget(args.TargetId)->InvalidateAllTiles()
34 Возвращает cti::make_ready_continuable(std::make_shared<TransformResult>())
```

<a id="sym-824736"></a>

## T_InvalidateTiles::CreateJob

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_InvalidateTiles.cpp, строка 37 · function

```
JobUPtr T_InvalidateTiles::CreateJob(MixUpdateCyclePtr cycle,int32 targetId)
```

AST · строки 37–42

```
39 Объявляет — BlobTransformPtr transform = std::static_pointer_cast<BlobTransform>(std::make_shared<T_InvalidateTiles>());
40 Объявляет — JobUPtr job = std::make_unique<Job>(cycle->GetMix(), targetId, transform);
41 Возвращает job
```

<a id="sym-824737"></a>

## T_InvalidateTiles::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_InvalidateTiles.cpp, строка 44 · function

```
void T_InvalidateTiles::Create(MixUpdateCyclePtr cycle,int32 targetId)
```

AST · строки 44–49

```
46 Объявляет — JobUPtr job = CreateJob(cycle, targetId);
47 Вызывает job->SetPriority((int32)E_Priority::kHighest, false)
48 Вызывает cycle->AddJob(targetId, std::move(job))
```

<a id="sym-824738"></a>

## T_InvalidateTiles::T_InvalidateTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_InvalidateTiles.h, строка 14 · prototype

```
UE_API T_InvalidateTiles::T_InvalidateTiles()
```

[Разбор связанной реализации](symbols-0825.md#sym-824732)

<a id="sym-824739"></a>

## T_InvalidateTiles::~T_InvalidateTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_InvalidateTiles.h, строка 15 · prototype

```
UE_API T_InvalidateTiles::~T_InvalidateTiles()
```

[Разбор связанной реализации](symbols-0825.md#sym-824733)

<a id="sym-824740"></a>

## T_InvalidateTiles::TargetDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_InvalidateTiles.h, строка 17 · prototype

```
UE_API Device * T_InvalidateTiles::TargetDevice(size_t index) const
```

[Разбор связанной реализации](symbols-0825.md#sym-824734)

<a id="sym-824741"></a>

## T_InvalidateTiles::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_InvalidateTiles.h, строка 18 · prototype

```
UE_API AsyncTransformResultPtr T_InvalidateTiles::Exec(const TransformArgs & args)
```

[Разбор связанной реализации](symbols-0825.md#sym-824735)

<a id="sym-824742"></a>

## T_InvalidateTiles::GeneratesData

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_InvalidateTiles.h, строка 20 · function

```
bool T_InvalidateTiles::GeneratesData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-824743"></a>

## T_InvalidateTiles::CreateJob

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_InvalidateTiles.h, строка 25 · prototype

```
UE_API JobUPtr T_InvalidateTiles::CreateJob(MixUpdateCyclePtr cycle,int32 targetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824736)

Комментарий исходника

```

Static functions
```

<a id="sym-824744"></a>

## T_InvalidateTiles::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_InvalidateTiles.h, строка 26 · prototype

```
UE_API void T_InvalidateTiles::Create(MixUpdateCyclePtr cycle,int32 targetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824737)

<a id="sym-824745"></a>

## T_UpdateTargets::T_UpdateTargets

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_UpdateTargets.cpp, строка 18 · function

```
T_UpdateTargets::T_UpdateTargets()
```

AST · строки 18–20

```
18 Инициализирует — : BlobTransform(TEXT("T_UpdateTargets"))
19 Пустое тело функции.
```

<a id="sym-824746"></a>

## T_UpdateTargets::~T_UpdateTargets

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_UpdateTargets.cpp, строка 22 · function

```
T_UpdateTargets::~T_UpdateTargets()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-824747"></a>

## T_UpdateTargets::TargetDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_UpdateTargets.cpp, строка 26 · function

```
Device * T_UpdateTargets::TargetDevice(size_t) const
```

Возвращает результат Device_FX::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает Device_FX::Get()
```

<a id="sym-824748"></a>

## T_UpdateTargets::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_UpdateTargets.cpp, строка 31 · function

```
AsyncTransformResultPtr T_UpdateTargets::Exec(const TransformArgs & Args)
```

AST · строки 31–59

```
35 Вызывает check(IsInRenderingThread())
39 Вызывает check(Args.Target.expired())
40 Вызывает check(Args.Cycle)
43 Объявляет — MixUpdateCyclePtr Cycle = Args.Cycle;
44 Объявляет — TargetTextureSetPtr& Target = Cycle->GetMix()->GetSettings()->Target(Args.TargetId);
45 Вызывает check(Target)
47 Объявляет — TextureSet& LastRender = Cycle->GetTarget(Args.TargetId)->GetLastRender();
50 Перебор — for (const FName& TextureName : LastRender.GetTextureList())
52   Если (LastRender.ContainsTexture(TextureName))
54     Вызывает Target->SetTexture(TextureName, LastRender.GetTexture(TextureName))
58 Возвращает cti::make_ready_continuable(std::make_shared<TransformResult>())
```

<a id="sym-824749"></a>

## T_UpdateTargets::CreateJob

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_UpdateTargets.cpp, строка 62 · function

```
JobUPtr T_UpdateTargets::CreateJob(MixUpdateCyclePtr Cycle,int32 TargetId,bool ShouldUpdate)
```

AST · строки 62–69

```
64 Объявляет — std::shared_ptr<T_UpdateTargets> UpdateTargetsTransform = std::make_shared<T_UpdateTargets>();
65 Вызывает UpdateTargetsTransform->SetShouldUpdate(ShouldUpdate)
66 Объявляет — BlobTransformPtr Transform = std::static_pointer_cast<BlobTransform>(UpdateTargetsTransform);
67 Объявляет — JobUPtr job = std::make_unique<Job>(Cycle->GetMix(), TargetId, Transform);
68 Возвращает job
```

<a id="sym-824750"></a>

## T_UpdateTargets::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_UpdateTargets.cpp, строка 71 · function

```
void T_UpdateTargets::Create(MixUpdateCyclePtr Cycle,int32 TargetId,bool ShouldUpdate)
```

AST с фрагментами · строки 71–76

```
73 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateTargets_Create)
74 Объявляет — JobUPtr job = CreateJob(Cycle, TargetId, ShouldUpdate);
75 Вызывает Cycle->AddJob(TargetId, std::move(job))
```

<a id="sym-824751"></a>

## T_UpdateTargets::T_UpdateTargets

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_UpdateTargets.h, строка 17 · prototype

```
UE_API T_UpdateTargets::T_UpdateTargets()
```

[Разбор связанной реализации](symbols-0825.md#sym-824745)

<a id="sym-824752"></a>

## T_UpdateTargets::~T_UpdateTargets

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_UpdateTargets.h, строка 18 · prototype

```
UE_API T_UpdateTargets::~T_UpdateTargets()
```

[Разбор связанной реализации](symbols-0825.md#sym-824746)

<a id="sym-824753"></a>

## T_UpdateTargets::TargetDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_UpdateTargets.h, строка 19 · prototype

```
UE_API Device * T_UpdateTargets::TargetDevice(size_t index) const
```

[Разбор связанной реализации](symbols-0825.md#sym-824747)

<a id="sym-824754"></a>

## T_UpdateTargets::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_UpdateTargets.h, строка 20 · prototype

```
UE_API AsyncTransformResultPtr T_UpdateTargets::Exec(const TransformArgs & args)
```

[Разбор связанной реализации](symbols-0825.md#sym-824748)

<a id="sym-824755"></a>

## T_UpdateTargets::GeneratesData

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_UpdateTargets.h, строка 22 · function

```
bool T_UpdateTargets::GeneratesData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–22

```
22 Возвращает false
```

<a id="sym-824756"></a>

## T_UpdateTargets::SetShouldUpdate

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_UpdateTargets.h, строка 23 · function

```
void T_UpdateTargets::SetShouldUpdate(bool shouldUpdate)
```

Выполняет присваивание _shouldUpdate из shouldUpdate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–23

```
23 Записывает в _shouldUpdate значение shouldUpdate
```

<a id="sym-824757"></a>

## T_UpdateTargets::SetGPUTesselationFactor

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_UpdateTargets.h, строка 27 · function

```
void T_UpdateTargets::SetGPUTesselationFactor(int tesselationFactor)
```

Выполняет присваивание _gpuTesselationFactor из tesselationFactor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–27

```
27 Записывает в _gpuTesselationFactor значение tesselationFactor
```

<a id="sym-824758"></a>

## T_UpdateTargets::CreateJob

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_UpdateTargets.h, строка 28 · prototype

```
UE_API JobUPtr T_UpdateTargets::CreateJob(MixUpdateCyclePtr cycle,int32 targetId,bool shouldUpdate)
```

[Разбор связанной реализации](symbols-0825.md#sym-824749)

<a id="sym-824759"></a>

## T_UpdateTargets::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Mix/T_UpdateTargets.h, строка 29 · prototype

```
UE_API void T_UpdateTargets::Create(MixUpdateCyclePtr cycle,int32 targetId,bool shouldUpdate)
```

[Разбор связанной реализации](symbols-0825.md#sym-824750)

<a id="sym-824760"></a>

## T_CombineTiledBlob::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_CombineTiledBlob.cpp, строка 9 · function

```
TiledBlobPtr T_CombineTiledBlob::Create(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr SourceTex,JobUPtr JobToUse,const CombineSettings * InSettings)
```

AST · строки 9–61

```
12 Если (SourceTex && SourceTex->IsTiled())
14   Объявляет — JobUPtr JobObj;
16   Если (!JobToUse)
18     Объявляет — FString Name = TEXT("T_CombineTiledBlob");
19     Объявляет — std::shared_ptr<CombineTiledBlob_Transform> CombinedTiledBlobMat = std::make_shared<CombineTiledBlob_Transform>(Name, SourceTex, InSettings);
20     Записывает в JobObj значение std::make_unique<Job>(Cycle->GetMix(), TargetId, std::static_pointer_cast<BlobTransform>(CombinedTiledBlobMat))
22   Иначе
23     Записывает в JobObj значение std::move(JobToUse)
25   Вызывает JobObj->AddArg(WithUnbounded(ARG_BLOB(SourceTex, "Source")))
27   Если (InSettings)
29     Вызывает JobObj->AddArg(WithUnbounded(ARG_LINEAR_COLOR(InSettings->BackgroundColor, "BackgroundColor")))
30     Вызывает JobObj->AddArg(WithUnbounded(ARG_BOOL(InSettings->bMaintainAspectRatio, "MaintainAspectRatio")))
34   Объявляет — auto PrevJob = SourceTex->Job();
35   Если (!PrevJob.expired())
36     Вызывает JobObj->AddPrev(std::static_pointer_cast<DeviceNativeTask>(PrevJob.lock()))
38   Объявляет — TiledBlobPtr Result = JobObj->InitResult(JobObj->GetName(), &DesiredOutputDesc, 1, 1);
40   Вызывает Cycle->AddJob(TargetId, std::move(JobObj))
41   Вызывает Result->MakeSingleBlob()
43   Возвращает Result
46 Возвращает SourceTex
47 Ветка препроцессора — #if 0
48   Объявляет — RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterialOfType_FX<Fx_FullScreenCopy>(TEXT("T_CombineTiledBlob"));
49   Объявляет — JobUPtr JobObj = std::make_unique<Job>(Cycle->GetMix(), TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
50   Вызывает JobObj ->AddArg(ARG_BLOB(SourceTex, "SourceTexture")) ->SetTiled(false)
55   Объявляет — TiledBlobPtr Result = JobObj->InitResult(JobObj->GetName(), &DesiredOutputDesc, 1, 1);
56   Вызывает Cycle->AddJob(TargetId, std::move(JobObj))
57   Вызывает Result->MakeSingleBlob()
59   Возвращает Result
```

<a id="sym-824761"></a>

## CombineTiledBlob_Transform::CombineTiledBlob_Transform

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_CombineTiledBlob.cpp, строка 65 · function

```
CombineTiledBlob_Transform::CombineTiledBlob_Transform(FString InName,TiledBlobPtr InSource,const CombineSettings * InSettings)
```

AST · строки 65–71

```
66 Инициализирует — : BlobTransform(InName) , Source(InSource)
69 Если (InSettings)
70   Записывает в Settings значение *InSettings
```

<a id="sym-824762"></a>

## CombineTiledBlob_Transform::TargetDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_CombineTiledBlob.cpp, строка 73 · function

```
Device * CombineTiledBlob_Transform::TargetDevice(size_t DevIndex) const
```

Возвращает результат Device_FX::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает Device_FX::Get()
```

<a id="sym-824763"></a>

## CombineTiledBlob_Transform::GeneratesData

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_CombineTiledBlob.cpp, строка 78 · function

```
bool CombineTiledBlob_Transform::GeneratesData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–81

```
80 Возвращает true
```

<a id="sym-824764"></a>

## CombineTiledBlob_Transform::CanHandleTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_CombineTiledBlob.cpp, строка 82 · function

```
bool CombineTiledBlob_Transform::CanHandleTiles() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–85

```
84 Возвращает false
```

<a id="sym-824765"></a>

## CombineTiledBlob_Transform::InitDrawSettingsWithoutAspectRatio

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_CombineTiledBlob.cpp, строка 87 · function

```
void CombineTiledBlob_Transform::InitDrawSettingsWithoutAspectRatio(BlobPtr Target,T_Tiles<DeviceBufferRef> & Tiles)
```

AST · строки 87–133

```
89 Объявляет — uint32 TargetWidth = Target->GetWidth();
90 Объявляет — uint32 TargetHeight = Target->GetHeight();
91 Объявляет — uint32 SourceWidth = Source->GetWidth();
92 Объявляет — uint32 SourceHeight = Source->GetHeight();
93 Объявляет — float WidthRatio = (float)TargetWidth / (float)SourceWidth;
94 Объявляет — float HeightRatio = (float)TargetHeight / (float)SourceHeight;
96 Вызывает DrawSettings.Position.Resize(Source->Rows(), Source->Cols())
97 Вызывает DrawSettings.Size.Resize(Source->Rows(), Source->Cols())
99 Объявляет — uint32 YOffset = 0;
100 Цикл — for (int32 RowId = 0; RowId < Source->Rows(); RowId++)
102   Объявляет — uint32 XOffset = 0;
103   Объявляет — uint32 MaxRowHeight = 0;
105   Цикл — for (int32 ColId = 0; ColId < Source->Cols(); ColId++)
107     Вызывает check(Source->GetTile(RowId, ColId))
109     Объявляет — BlobPtr Tile = Source->GetTile(RowId, ColId);
110     Вызывает check(Tile->GetBufferRef())
112     Записывает в Tiles[RowId][ColId] значение Tile->GetBufferRef()
114     Объявляет — uint32 Width = (uint32)(float)Tile->GetWidth() * WidthRatio;
115     Объявляет — uint32 Height = (uint32)(float)Tile->GetHeight() * HeightRatio;
118     Если (ColId == Source->Cols() - 1)
119       Записывает в Width значение TargetWidth - XOffset
120     Если (RowId == Source->Rows() - 1)
121       Записывает в Height значение TargetHeight - YOffset
123     Записывает в MaxRowHeight значение FMath::Max(Height, MaxRowHeight)
125     Записывает в DrawSettings.Position[RowId][ColId] значение FIntPoint(XOffset, YOffset)
126     Записывает в DrawSettings.Size[RowId][ColId] значение FIntPoint(Width, Height)
128     Обновляет XOffset операцией += с Width
131   Обновляет YOffset операцией += с MaxRowHeight
```

<a id="sym-824766"></a>

## CombineTiledBlob_Transform::InitDrawSettingsWithAspectRatio

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_CombineTiledBlob.cpp, строка 135 · function

```
void CombineTiledBlob_Transform::InitDrawSettingsWithAspectRatio(BlobPtr Target,T_Tiles<DeviceBufferRef> & Tiles)
```

AST · строки 135–206

```
137 Объявляет — uint32 TargetWidth = Target->GetWidth();
138 Объявляет — uint32 TargetHeight = Target->GetHeight();
139 Объявляет — uint32 SourceWidth = Source->GetWidth();
140 Объявляет — uint32 SourceHeight = Source->GetHeight();
141 Объявляет — float TargetAspectRatio = (float)TargetWidth / (float)TargetHeight;
142 Объявляет — float SourceAspectRatio = (float)SourceWidth / (float)SourceHeight;
143 Объявляет — uint32 NewTargetWidth = 0;
144 Объявляет — uint32 NewTargetHeight = 0;
146 Если (TargetAspectRatio > SourceAspectRatio)
148   Записывает в NewTargetWidth значение TargetWidth
149   Записывает в NewTargetHeight значение (uint32)((float)TargetWidth / SourceAspectRatio)
151 Иначе
153   Записывает в NewTargetWidth значение (uint32)((float)TargetHeight * SourceAspectRatio)
154   Записывает в NewTargetHeight значение TargetHeight
157 Если (NewTargetHeight > TargetHeight)
159   Записывает в NewTargetHeight значение TargetHeight
160   Записывает в NewTargetWidth значение (uint32)((float)NewTargetHeight * SourceAspectRatio)
162 Иначе
162   Если (NewTargetWidth > TargetWidth)
164     Записывает в NewTargetWidth значение TargetWidth
165     Записывает в NewTargetHeight значение (uint32)((float)TargetWidth / SourceAspectRatio)
168 Объявляет — float WidthRatio = (float)NewTargetWidth / (float)SourceWidth;
169 Объявляет — float HeightRatio = (float)NewTargetHeight / (float)SourceHeight;
171 Вызывает check(NewTargetWidth <= TargetWidth && NewTargetHeight <= TargetHeight)
172 Объявляет — uint32 XMargin = (TargetWidth - NewTargetWidth) >> 1;
173 Объявляет — uint32 YMargin = (TargetHeight - NewTargetHeight) >> 1;
175 Вызывает DrawSettings.Position.Resize(Source->Rows(), Source->Cols())
176 Вызывает DrawSettings.Size.Resize(Source->Rows(), Source->Cols())
178 Объявляет — uint32 YOffset = YMargin;
179 Цикл — for (int32 RowId = 0; RowId < Source->Rows(); RowId++)
181   Объявляет — uint32 XOffset = XMargin;
182   Объявляет — uint32 MaxRowHeight = 0;
184   Цикл — for (int32 ColId = 0; ColId < Source->Cols(); ColId++)
186     Вызывает check(Source->GetTile(RowId, ColId))
188     Объявляет — BlobPtr Tile = Source->GetTile(RowId, ColId);
189     Вызывает check(Tile->GetBufferRef())
191     Записывает в Tiles[RowId][ColId] значение Tile->GetBufferRef()
193     Объявляет — uint32 Width = (uint32)(float)Tile->GetWidth() * WidthRatio;
194     Объявляет — uint32 Height = (uint32)(float)Tile->GetHeight() * HeightRatio;
196     Записывает в MaxRowHeight значение FMath::Max(Height, MaxRowHeight)
198     Записывает в DrawSettings.Position[RowId][ColId] значение FIntPoint(XOffset, YOffset)
199     Записывает в DrawSettings.Size[RowId][ColId] значение FIntPoint(Width, Height)
201     Обновляет XOffset операцией += с Width
204   Обновляет YOffset операцией += с MaxRowHeight
```

<a id="sym-824767"></a>

## CombineTiledBlob_Transform::InitDrawSettings

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_CombineTiledBlob.cpp, строка 208 · function

```
void CombineTiledBlob_Transform::InitDrawSettings(BlobPtr Target,T_Tiles<DeviceBufferRef> & Tiles)
```

AST · строки 208–245

```
210 Объявляет — uint32 TargetWidth = Target->GetWidth();
211 Объявляет — uint32 TargetHeight = Target->GetHeight();
212 Объявляет — uint32 SourceWidth = Source->GetWidth();
213 Объявляет — uint32 SourceHeight = Source->GetHeight();
214 Объявляет — bool bUseDefault = true;
216 Если (TargetWidth != SourceWidth || TargetHeight != SourceHeight)
218   Если (!Settings.bMaintainAspectRatio)
220     Вызывает InitDrawSettingsWithoutAspectRatio(Target, Tiles)
221     Записывает в bUseDefault значение false
223   Иначе
223     Если (Settings.bMaintainAspectRatio)
225       Вызывает InitDrawSettingsWithAspectRatio(Target, Tiles)
226       Записывает в bUseDefault значение false
230 Если (bUseDefault)
232   Цикл — for (int32 RowId = 0; RowId < Source->Rows(); RowId++)
234     Цикл — for (int32 ColId = 0; ColId < Source->Cols(); ColId++)
236       Вызывает check(Source->GetTile(RowId, ColId))
238       Объявляет — BlobPtr Tile = Source->GetTile(RowId, ColId);
239       Вызывает check(Tile->GetBufferRef())
241       Записывает в Tiles[RowId][ColId] значение Tile->GetBufferRef()
```

<a id="sym-824768"></a>

## CombineTiledBlob_Transform::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_CombineTiledBlob.cpp, строка 247 · function

```
AsyncTransformResultPtr CombineTiledBlob_Transform::Exec(const TransformArgs & Args)
```

AST · строки 247–275

```
249 Объявляет — BlobPtr Target = Args.Target.lock();
250 Вызывает check(Target)
252 Вызывает check(Target->GetBufferRef().GetDeviceType() == DeviceType::FX)
253 Объявляет — DeviceBuffer_FX* DevBuffer = static_cast<DeviceBuffer_FX*>(Target->GetBufferRef().get());
255 Объявляет — T_Tiles<DeviceBufferRef> Tiles(Source->Rows(), Source->Cols());
256 Объявляет — DrawTilesSettings* DrawSettingsToUse = nullptr;
257 Вызывает InitDrawSettings(Target, Tiles)
259 Объявляет — FLinearColor* ClearColor = &Settings.BackgroundColor;
261 Если (DrawSettings.Position.Rows() == Tiles.Rows())
263   Записывает в DrawSettingsToUse значение &DrawSettings
264   Записывает в ClearColor значение &Settings.BackgroundColor
267 Объявляет — Device_FX* FXDevice = Device_FX::Get();
268 Возвращает FXDevice->DrawTilesToBuffer_Deferred(Target->GetBufferRef(), Tiles, DrawSettingsToUse, ClearColor) .then([this, Target](DeviceBufferRef) { TransformResultPtr Result = std::make_shared<TransformResult>(); Result->Target = Target; return Result; })
```

<a id="sym-824769"></a>

## CombineTiledBlob_Transform::Exec::__anon872880100102

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_CombineTiledBlob.cpp, строка 270 · function

```
CombineTiledBlob_Transform::Exec::__anon872880100102(DeviceBufferRef)
```

Лямбда AST · строки 270–274

```
269 Захват лямбды — [this, Target]
271 Объявляет — TransformResultPtr Result = std::make_shared<TransformResult>();
272 Записывает в Result->Target значение Target
273 Возвращает Result
```

<a id="sym-824770"></a>

## CombineTiledBlob_Transform::DuplicateInstance

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_CombineTiledBlob.cpp, строка 277 · function

```
std::shared_ptr<BlobTransform> CombineTiledBlob_Transform::DuplicateInstance(FString NewName)
```

AST · строки 277–280

```
279 Возвращает std::make_shared<CombineTiledBlob_Transform>(NewName, Source, &Settings)
```

<a id="sym-824771"></a>

## CombineTiledBlob_Transform::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_CombineTiledBlob.cpp, строка 282 · function

```
AsyncBufferResultPtr CombineTiledBlob_Transform::Bind(BlobPtr BlobObj,const ResourceBindInfo & BindInfo)
```

AST · строки 282–285

```
284 Возвращает cti::make_ready_continuable<BufferResultPtr>(std::make_shared<BufferResult>())
```

<a id="sym-824772"></a>

## CombineTiledBlob_Transform::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_CombineTiledBlob.cpp, строка 287 · function

```
AsyncBufferResultPtr CombineTiledBlob_Transform::Unbind(BlobPtr BlobObj,const ResourceBindInfo & BindInfo)
```

AST · строки 287–290

```
289 Возвращает cti::make_ready_continuable<BufferResultPtr>(std::make_shared<BufferResult>())
```

<a id="sym-824773"></a>

## CombineTiledBlob_Transform::InitDrawSettings

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_CombineTiledBlob.h, строка 39 · prototype

```
UE_API void CombineTiledBlob_Transform::InitDrawSettings(BlobPtr Target,T_Tiles<DeviceBufferRef> & Tiles)
```

[Разбор связанной реализации](symbols-0825.md#sym-824767)

<a id="sym-824774"></a>

## CombineTiledBlob_Transform::InitDrawSettingsWithoutAspectRatio

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_CombineTiledBlob.h, строка 40 · prototype

```
UE_API void CombineTiledBlob_Transform::InitDrawSettingsWithoutAspectRatio(BlobPtr Target,T_Tiles<DeviceBufferRef> & Tiles)
```

[Разбор связанной реализации](symbols-0825.md#sym-824765)

<a id="sym-824775"></a>

## CombineTiledBlob_Transform::InitDrawSettingsWithAspectRatio

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_CombineTiledBlob.h, строка 41 · prototype

```
UE_API void CombineTiledBlob_Transform::InitDrawSettingsWithAspectRatio(BlobPtr Target,T_Tiles<DeviceBufferRef> & Tiles)
```

[Разбор связанной реализации](symbols-0825.md#sym-824766)

<a id="sym-824776"></a>

## CombineTiledBlob_Transform::CombineTiledBlob_Transform

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_CombineTiledBlob.h, строка 44 · prototype

```
UE_API CombineTiledBlob_Transform::CombineTiledBlob_Transform(FString InName,TiledBlobPtr InSource,const CombineSettings * InSettings=nullptr)
```

[Разбор связанной реализации](symbols-0825.md#sym-824761)

<a id="sym-824777"></a>

## CombineTiledBlob_Transform::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_CombineTiledBlob.h, строка 45 · prototype

```
UE_API AsyncBufferResultPtr CombineTiledBlob_Transform::Bind(BlobPtr Value,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0825.md#sym-824771)

<a id="sym-824778"></a>

## CombineTiledBlob_Transform::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_CombineTiledBlob.h, строка 46 · prototype

```
UE_API AsyncBufferResultPtr CombineTiledBlob_Transform::Unbind(BlobPtr BlobObj,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0825.md#sym-824772)

<a id="sym-824779"></a>

## CombineTiledBlob_Transform::TargetDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_CombineTiledBlob.h, строка 47 · prototype

```
UE_API Device * CombineTiledBlob_Transform::TargetDevice(size_t DevIndex) const
```

[Разбор связанной реализации](symbols-0825.md#sym-824762)

<a id="sym-824780"></a>

## CombineTiledBlob_Transform::DuplicateInstance

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_CombineTiledBlob.h, строка 48 · prototype

```
UE_API std::shared_ptr<BlobTransform> CombineTiledBlob_Transform::DuplicateInstance(FString NewName)
```

[Разбор связанной реализации](symbols-0825.md#sym-824770)

<a id="sym-824781"></a>

## CombineTiledBlob_Transform::GeneratesData

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_CombineTiledBlob.h, строка 49 · prototype

```
UE_API bool CombineTiledBlob_Transform::GeneratesData() const
```

[Разбор связанной реализации](symbols-0825.md#sym-824763)

<a id="sym-824782"></a>

## CombineTiledBlob_Transform::CanHandleTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_CombineTiledBlob.h, строка 50 · prototype

```
UE_API bool CombineTiledBlob_Transform::CanHandleTiles() const
```

[Разбор связанной реализации](symbols-0825.md#sym-824764)

<a id="sym-824783"></a>

## CombineTiledBlob_Transform::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_CombineTiledBlob.h, строка 52 · prototype

```
UE_API AsyncTransformResultPtr CombineTiledBlob_Transform::Exec(const TransformArgs & Args)
```

[Разбор связанной реализации](symbols-0825.md#sym-824768)

<a id="sym-824784"></a>

## T_CombineTiledBlob::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_CombineTiledBlob.h, строка 66 · prototype

```
UE_API TiledBlobPtr T_CombineTiledBlob::Create(MixUpdateCyclePtr Cycle,BufferDescriptor DesiredOutputDesc,int32 TargetId,TiledBlobPtr SourceTex,JobUPtr JobToUse=nullptr,const CombineSettings * InSettings=nullptr)
```

[Разбор связанной реализации](symbols-0825.md#sym-824760)

<a id="sym-824785"></a>

## Job_Finalise::Job_Finalise

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_FinaliseBlob.cpp, строка 17 · function

```
Job_Finalise::Job_Finalise(UMixInterface *,int32 InTargetId,JobPtr InOriginalJobObj,UObject * InErrorOWner=nullptr,uint16 InPriority=(uint16)E_Priority::kNormal,uint64 InId=0)
```

AST · строки 17–24

```
18 Инициализирует — : Job(InTargetId, std::make_shared<Null_Transform>(InOriginalJobObj ? InOriginalJobObj->GetTargetDevice() : Device_Mem::Get(), FString::Printf(TEXT("T_Finalise [%s]"), *InOriginalJobObj->GetName()), true, false), InErrorOWner, InPriority) , OriginalJobObj(InOriginalJobObj)
23 Пустое тело функции.
```

<a id="sym-824786"></a>

## Job_Finalise::PrepareTargets

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_FinaliseBlob.cpp, строка 27 · function

```
AsyncPrepareResult Job_Finalise::PrepareTargets(JobBatch * Batch)
```

Возвращает результат cti::make_ready_continuable с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-824787"></a>

## Job_Finalise::GetDependencies

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_FinaliseBlob.cpp, строка 29 · function

```
void Job_Finalise::GetDependencies(JobPtrVec &,JobPtrVec &,JobRunInfo InRunInfo)
```

Выполняет присваивание RunInfo из InRunInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–29

```
29 Записывает в RunInfo значение InRunInfo
```

<a id="sym-824788"></a>

## Job_Finalise::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_FinaliseBlob.cpp, строка 30 · function

```
int32 Job_Finalise::Exec()
```

AST · строки 30–30

```
30 Возвращает 0
```

<a id="sym-824789"></a>

## Job_Finalise::BeginNative

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_FinaliseBlob.cpp, строка 32 · function

```
cti::continuable<int32> Job_Finalise::BeginNative(JobRunInfo InRunInfo)
```

AST · строки 32–37

```
34 Записывает в RunInfo значение InRunInfo
35 Записывает в Stats.BeginNativeTime значение Util::Time()
36 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-824790"></a>

## Job_Finalise::EndNative

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_FinaliseBlob.cpp, строка 39 · function

```
AsyncJobResultPtr Job_Finalise::EndNative()
```

AST · строки 39–43

```
41 Вызывает MarkJobDone()
42 Возвращает cti::make_ready_continuable(FinalJobResult)
```

<a id="sym-824791"></a>

## Job_Finalise::ExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_FinaliseBlob.cpp, строка 45 · function

```
cti::continuable<int32> Job_Finalise::ExecAsync(ENamedThreads::Type ExecThread,ENamedThreads::Type ReturnThread)
```

AST · строки 45–49

```
47 Вызывает check(!OriginalJobObj->IsCulled())
48 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-824792"></a>

## Job_Finalise::PreExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_FinaliseBlob.cpp, строка 51 · function

```
cti::continuable<int32> Job_Finalise::PreExecAsync(ENamedThreads::Type ExecThread,ENamedThreads::Type ReturnThread)
```

AST · строки 51–93

```
53 Вызывает check(!OriginalJobObj->IsCulled())
55 Вызывает UE_LOGF(LogJob, VeryVerbose, "ExecAsync::%ls", *GetName())
57 Записывает в ThreadId значение Util::GetCurrentThreadId()
58 Записывает в Stats.BeginRunTime значение Util::Time()
61 Вызывает BeginNative(RunInfo)
64 Возвращает OriginalJobObj->EndNative() .then([this](JobResultPtr) mutable { TiledBlobPtr JobResult = OriginalJobObj->GetResult(); if (JobResult) { if (!JobResult->IsFinalised()) return JobResult->Finalise(true, nullptr); } return static_cast<AsyncBufferResultPtr>(cti::make_ready_continuable<BufferResultPtr>(std::make_shared<BufferResult>())); }) .then([this](BufferResultPtr) mutable { BlobRef JobResult = OriginalJobObj->GetResultRef(); if (JobResult) { OriginalJobObj->AddResultToBlobber(); TransformResultPtr TResult = std::make_shared<TransformResult>(); TResult->Target = JobResult; } EndNative(); SetPromise(0); return 0; })
```

<a id="sym-824793"></a>

## Job_Finalise::PreExecAsync::__anond39a026c0102

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_FinaliseBlob.cpp, строка 66 · function

```
Job_Finalise::PreExecAsync::__anond39a026c0102(JobResultPtr)
```

Лямбда AST · строки 66–76

```
65 Захват лямбды — [this]
67 Объявляет — TiledBlobPtr JobResult = OriginalJobObj->GetResult();
69 Если (JobResult)
71   Если (!JobResult->IsFinalised())
72     Возвращает JobResult->Finalise(true, nullptr)
75 Возвращает static_cast<AsyncBufferResultPtr>(cti::make_ready_continuable<BufferResultPtr>(std::make_shared<BufferResult>()))
```

<a id="sym-824794"></a>

## Job_Finalise::PreExecAsync::__anond39a026c0202

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_FinaliseBlob.cpp, строка 78 · function

```
Job_Finalise::PreExecAsync::__anond39a026c0202(BufferResultPtr)
```

Лямбда AST · строки 78–92

```
77 Захват лямбды — [this]
79 Объявляет — BlobRef JobResult = OriginalJobObj->GetResultRef();
81 Если (JobResult)
83   Вызывает OriginalJobObj->AddResultToBlobber()
84   Объявляет — TransformResultPtr TResult = std::make_shared<TransformResult>();
85   Записывает в TResult->Target значение JobResult
88 Вызывает EndNative()
90 Вызывает SetPromise(0)
91 Возвращает 0
```

<a id="sym-824795"></a>

## T_FinaliseBlob::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_FinaliseBlob.cpp, строка 97 · function

```
JobPtr T_FinaliseBlob::Create(MixUpdateCyclePtr Cycle,JobPtr JobObj)
```

AST · строки 97–100

```
99 Возвращает std::make_shared<Job_Finalise>(Cycle->GetMix(), - 1, JobObj)
```

<a id="sym-824796"></a>

## T_FinaliseBlob::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_FinaliseBlob.h, строка 17 · prototype

```
UE_API JobPtr T_FinaliseBlob::Create(MixUpdateCyclePtr Cycle,JobPtr JobObj)
```

[Разбор связанной реализации](symbols-0825.md#sym-824795)

Комментарий исходника

```

Static functions
```

<a id="sym-824797"></a>

## Job_LoadStaticImageResource::Job_LoadStaticImageResource

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_LoadStaticResource.cpp, строка 10 · function

```
Job_LoadStaticImageResource::Job_LoadStaticImageResource(UMixInterface * InMix,UStaticImageResource * InSource,int32 TargetId,UObject * InErrorOwner,uint16 Priority)
```

AST · строки 10–17

```
12 Инициализирует — : Job(InMix, TargetId, std::make_shared<Null_Transform>(Device_Mem::Get(), TEXT("T_LoadStaticImageResource"), true, false), InErrorOwner, Priority) , Source(InSource)
15 Вызывает check(InSource)
16 Записывает в Name значение FString::Printf(TEXT("T_LoadStaticImageResource_%s"), *InSource->GetAssetUUID())
```

<a id="sym-824798"></a>

## Job_LoadStaticImageResource::GetReferencerName

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_LoadStaticResource.cpp, строка 19 · function

```
FString Job_LoadStaticImageResource::GetReferencerName() const
```

AST · строки 19–24

```
21 Если (Source)
22   Возвращает Source->GetAssetUUID()
23 Возвращает TEXT("Job_LoadStaticImageResource")
```

<a id="sym-824799"></a>

## Job_LoadStaticImageResource::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_LoadStaticResource.cpp, строка 26 · function

```
void Job_LoadStaticImageResource::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 26–30

```
28 Если (Source)
29   Вызывает Collector.AddReferencedObject(Source)
```

<a id="sym-824800"></a>

## Job_LoadStaticImageResource::PreExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_LoadStaticResource.cpp, строка 32 · function

```
cti::continuable<int32> Job_LoadStaticImageResource::PreExecAsync(ENamedThreads::Type execThread,ENamedThreads::Type returnThread)
```

AST · строки 32–55

```
34 Объявляет — auto JobHash = Job::Hash();
35 Объявляет — BlobRef CachedResult = TextureGraphEngine::GetBlobber()->Find(JobHash->Value());
37 Если (CachedResult)
39   Вызывает UE_LOGF(LogData, Log, "[ChannelSource - %ls] Found cached Result!", *Source->GetAssetUUID())
41   Вызывает check(Source->BlobObj == Result.get())
42   Записывает в Source->BlobObj значение std::static_pointer_cast<TiledBlob>(CachedResult.get())
43   Вызывает Result->CopyResolveLateBound(Source->BlobObj)
44   Вызывает TileInvalidationMatrix.Resize(Result->Rows(), Result->Cols())
45   Вызывает TileInvalidationMatrix.ForEach([this](size_t tx, size_t ty) { TileInvalidationMatrix[tx][ty] = false; })
47   Записывает в bIsCulled значение true
48   Записывает в bIsDone значение true
49   Вызывает MarkJobDone()
51   Возвращает cti::make_ready_continuable(0)
54 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-824801"></a>

## Job_LoadStaticImageResource::PreExecAsync::__anon0fc417920102

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_LoadStaticResource.cpp, строка 45 · function

```
Job_LoadStaticImageResource::PreExecAsync::__anon0fc417920102(size_t tx, size_t ty)
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — [this]
45 Записывает в TileInvalidationMatrix[tx][ty] значение false
```

<a id="sym-824802"></a>

## Job_LoadStaticImageResource::ExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_LoadStaticResource.cpp, строка 57 · function

```
cti::continuable<int32> Job_LoadStaticImageResource::ExecAsync(ENamedThreads::Type execThread,ENamedThreads::Type returnThread)
```

AST · строки 57–114

```
59 Вызывает UE_LOGF(LogData, Log, "Loading ChannelSource: %ls [UUID: %ls]", *Source->GetAssetUUID(), *Source->GetAssetUUID())
61 Если (IsDone())
63   Вызывает MarkJobDone()
64   Возвращает cti::make_ready_continuable(0)
67 Возвращает Job::BeginNative(RunInfo) .then([this]() { UE_LOGF(LogData, Log, "[ChannelSource - %ls] Calling source load ...", *Source->GetAssetUUID()); return Source->Load(RunInfo.Cycle); }) .then([this](TiledBlobRef LoadedSource) mutable { UE_LOGF(LogData, Log, "[ChannelSource - %ls] Source loaded. Setting up the asset!", *Source->GetAssetUUID()); Source->BlobObj = LoadedSource.get(); Result->CopyResolveLateBound(Source->BlobObj); /// Add the Result to blobber AddResultToBlobber(); /// We add this to the mipmap service and generate mipmaps for it. This is useful to /// switch the LOD of the entire system down once we have the user tweaking and /// requiring more feedback from the system #if 0 /// TODO const auto MipMapService = TextureGraphEngine::Scheduler()->MipMap_Service(); if (!MipMapService.expired()) MipMapService.lock()->Add(blob); #endif /// This should have resolved by now check(Result->GetDescriptor().Width > 0 && Result->GetDescriptor().Height > 0); TileInvalidationMatrix.Resize(Result->Rows(), Result->Cols()); TileInvalidationMatrix.ForEach([this](size_t tx, size_t ty) { TileInvalidationMatrix[tx][ty] = true; }); // Record the loaded blob under the job JobHash so it is cached auto JobHash = Job::Hash(); TextureGraphEngine::GetBlobber()->UpdateBlobHash(JobHash->Value(), BlobRef(std::static_pointer_cast<Blob>(Source->BlobObj))); EndNative(); SetPromise(0); return 0; }) .fail([this](std::exception_ptr e) mutable { UE_LOGF(LogData, Log, "[ChannelSource - %ls] Promise failure!", *Source->GetAssetUUID()); EndNative(); return -1; })
```

<a id="sym-824803"></a>

## Job_LoadStaticImageResource::ExecAsync::__anon0fc417920202

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_LoadStaticResource.cpp, строка 69 · function

```
Job_LoadStaticImageResource::ExecAsync::__anon0fc417920202()
```

Лямбда AST · строки 69–72

```
68 Захват лямбды — [this]
70 Вызывает UE_LOGF(LogData, Log, "[ChannelSource - %ls] Calling source load ...", *Source->GetAssetUUID())
71 Возвращает Source->Load(RunInfo.Cycle)
```

<a id="sym-824804"></a>

## Job_LoadStaticImageResource::ExecAsync::__anon0fc417920302

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_LoadStaticResource.cpp, строка 74 · function

```
Job_LoadStaticImageResource::ExecAsync::__anon0fc417920302(TiledBlobRef LoadedSource)
```

Лямбда AST · строки 74–107

```
73 Захват лямбды — [this]
75 Вызывает UE_LOGF(LogData, Log, "[ChannelSource - %ls] Source loaded. Setting up the asset!", *Source->GetAssetUUID())
77 Записывает в Source->BlobObj значение LoadedSource.get()
78 Вызывает Result->CopyResolveLateBound(Source->BlobObj)
81 Вызывает AddResultToBlobber()
86 Ветка препроцессора — #if 0 /// TODO
87   Объявляет — const auto MipMapService = TextureGraphEngine::Scheduler()->MipMap_Service();
89   Если (!MipMapService.expired())
90     Вызывает MipMapService.lock()->Add(blob)
94 Вызывает check(Result->GetDescriptor().Width > 0 && Result->GetDescriptor().Height > 0)
96 Вызывает TileInvalidationMatrix.Resize(Result->Rows(), Result->Cols())
97 Вызывает TileInvalidationMatrix.ForEach([this](size_t tx, size_t ty) { TileInvalidationMatrix[tx][ty] = true; })
100 Объявляет — auto JobHash = Job::Hash();
101 Вызывает TextureGraphEngine::GetBlobber()->UpdateBlobHash(JobHash->Value(), BlobRef(std::static_pointer_cast<Blob>(Source->BlobObj)))
103 Вызывает EndNative()
104 Вызывает SetPromise(0)
106 Возвращает 0
```

<a id="sym-824805"></a>

## Job_LoadStaticImageResource::ExecAsync::__anon0fc417920302::__anon0fc417920402

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_LoadStaticResource.cpp, строка 97 · function

```
Job_LoadStaticImageResource::ExecAsync::__anon0fc417920302::__anon0fc417920402(size_t tx, size_t ty)
```

Лямбда AST · строки 97–97

```
97 Захват лямбды — [this]
97 Записывает в TileInvalidationMatrix[tx][ty] значение true
```

<a id="sym-824806"></a>

## Job_LoadStaticImageResource::ExecAsync::__anon0fc417920502

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_LoadStaticResource.cpp, строка 109 · function

```
Job_LoadStaticImageResource::ExecAsync::__anon0fc417920502(std::exception_ptr e)
```

Лямбда AST · строки 109–113

```
108 Захват лямбды — [this]
110 Вызывает UE_LOGF(LogData, Log, "[ChannelSource - %ls] Promise failure!", *Source->GetAssetUUID())
111 Вызывает EndNative()
112 Возвращает -1
```

<a id="sym-824807"></a>

## Job_LoadStaticImageResource::Job_LoadStaticImageResource

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_LoadStaticResource.h, строка 17 · prototype

```
UE_API Job_LoadStaticImageResource::Job_LoadStaticImageResource(UMixInterface * InMix,UStaticImageResource * InSource,int32 TargetId,UObject * InErrorOwner=nullptr,uint16 Priority=(uint16)E_Priority::kHigh)
```

[Разбор связанной реализации](symbols-0825.md#sym-824797)

<a id="sym-824808"></a>

## Job_LoadStaticImageResource::~Job_LoadStaticImageResource

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_LoadStaticResource.h, строка 18 · prototype

```
Job_LoadStaticImageResource::~Job_LoadStaticImageResource()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-824809"></a>

## Job_LoadStaticImageResource::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_LoadStaticResource.h, строка 23 · prototype

```
UE_API void Job_LoadStaticImageResource::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0825.md#sym-824799)

Комментарий исходника

```

FGCObject
```

<a id="sym-824810"></a>

## Job_LoadStaticImageResource::GetReferencerName

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_LoadStaticResource.h, строка 24 · prototype

```
UE_API FString Job_LoadStaticImageResource::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0825.md#sym-824798)

<a id="sym-824811"></a>

## Job_LoadStaticImageResource::GetDependencies

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_LoadStaticResource.h, строка 27 · function

```
void Job_LoadStaticImageResource::GetDependencies(JobPtrVec & prior,JobPtrVec & after,JobRunInfo runInfo)
```

AST · строки 27–27

```
27 Записывает в RunInfo значение runInfo
27 Вызывает Prev.clear()
```

<a id="sym-824812"></a>

## Job_LoadStaticImageResource::PrepareTargets

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_LoadStaticResource.h, строка 28 · function

```
AsyncPrepareResult Job_LoadStaticImageResource::PrepareTargets(JobBatch * batch)
```

Возвращает результат cti::make_ready_continuable с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-824813"></a>

## Job_LoadStaticImageResource::PrepareResources

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_LoadStaticResource.h, строка 29 · function

```
AsyncPrepareResult Job_LoadStaticImageResource::PrepareResources(JobBatch * batch)
```

Возвращает результат cti::make_ready_continuable с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-824814"></a>

## Job_LoadStaticImageResource::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_LoadStaticResource.h, строка 31 · function

```
int32 Job_LoadStaticImageResource::Exec()
```

AST · строки 31–31

```
31 Возвращает 0
```

<a id="sym-824815"></a>

## Job_LoadStaticImageResource::BindArgs_All

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_LoadStaticResource.h, строка 32 · function

```
cti::continuable<int32> Job_LoadStaticImageResource::BindArgs_All(JobRunInfo runInfo)
```

Возвращает результат cti::make_ready_continuable с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-824816"></a>

## Job_LoadStaticImageResource::UnbindArgs_All

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_LoadStaticResource.h, строка 33 · function

```
cti::continuable<int32> Job_LoadStaticImageResource::UnbindArgs_All(JobRunInfo runInfo)
```

Возвращает результат cti::make_ready_continuable с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-824817"></a>

## Job_LoadStaticImageResource::CanHandleTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_LoadStaticResource.h, строка 34 · function

```
bool Job_LoadStaticImageResource::CanHandleTiles() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-824818"></a>

## Job_LoadStaticImageResource::PreExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_LoadStaticResource.h, строка 36 · prototype

```
UE_API cti::continuable<int32> Job_LoadStaticImageResource::PreExecAsync(ENamedThreads::Type execThread,ENamedThreads::Type returnThread)
```

[Разбор связанной реализации](symbols-0825.md#sym-824800)

<a id="sym-824819"></a>

## Job_LoadStaticImageResource::ExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_LoadStaticResource.h, строка 37 · prototype

```
UE_API cti::continuable<int32> Job_LoadStaticImageResource::ExecAsync(ENamedThreads::Type execThread,ENamedThreads::Type returnThread)
```

[Разбор связанной реализации](symbols-0825.md#sym-824802)

<a id="sym-824820"></a>

## Job_LoadStaticImageResource::IsAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_LoadStaticResource.h, строка 38 · function

```
bool Job_LoadStaticImageResource::IsAsync() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-824821"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MinMax.cpp, строка 18 · function

```
void SetupDefaultParameters(FSH_MinMaxDownsample::FParameters & params)
```

Передаёт управление FStandardSamplerStates_Setup с аргументами params.SamplerStates. Сам вызов записан как отдельная инструкция.

AST · строки 18–20

```
19 Вызывает FStandardSamplerStates_Setup(params.SamplerStates)
```

<a id="sym-824822"></a>

## T_MinMax::T_MinMax

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MinMax.cpp, строка 23 · function

```
T_MinMax::T_MinMax()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-824823"></a>

## T_MinMax::~T_MinMax

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MinMax.cpp, строка 27 · function

```
T_MinMax::~T_MinMax()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-824824"></a>

## CreateRenderMaterial_FX_MinMaxPtr

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MinMax.cpp, строка 32 · function

```
RenderMaterial_FX_MinMaxPtr CreateRenderMaterial_FX_MinMaxPtr(FString name,const typename FSH_Type::FPermutationDomain & fshPermutationDomain,const typename FSH_Type::FPermutationDomain & secondPassFshPermutationDomain)
```

AST с фрагментами · строки 32–37

```
34 Объявляет — std::shared_ptr<FxMaterial_Normal<VSH_Type, FSH_Type>> Material = std::make_shared<FxMaterial_Normal<VSH_Type, FSH_Type>>(typename VSH_Type::FPermutationDomain(), fshPermutationDomain);
35 Объявляет — std::shared_ptr<FxMaterial_Normal<VSH_Type, FSH_Type>> SecondPassMaterial = std::make_shared<FxMaterial_Normal<VSH_Type, FSH_Type>>(typename VSH_Type::FPermutationDomain(), secondPassFshPermutationDomain);
36 Возвращает std::make_shared<RenderMaterial_FX_MinMax>(name, std::static_pointer_cast<FxMaterial>(Material), std::static_pointer_cast<FxMaterial>(SecondPassMaterial))
```

<a id="sym-824825"></a>

## CreateMinMaxDownsample

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MinMax.cpp, строка 39 · function

```
TiledBlobPtr CreateMinMaxDownsample(MixUpdateCyclePtr Cycle,TiledBlobPtr SourceTex,int32 TargetId,bool bUseMeshUVMask)
```

AST · строки 39–91

```
41 Объявляет — FString Name = FString::Printf(TEXT("[%s].[%d].[%llu] MinMaxDownsample"), *SourceTex->DisplayName(), TargetId, Cycle->GetBatch()->GetFrameId());
43 Объявляет — FSH_MinMaxDownsample::FPermutationDomain PermutationVector;
44 Вызывает PermutationVector.Set<MinMax::FVar_UVMask>(bUseMeshUVMask)
45 Вызывает PermutationVector.Set<MinMax::FVar_FirstPass>(true)
47 Объявляет — FSH_MinMaxDownsample::FPermutationDomain secondPassPermutationVector;
48 Вызывает secondPassPermutationVector.Set<MinMax::FVar_UVMask>(false)
49 Вызывает secondPassPermutationVector.Set<MinMax::FVar_FirstPass>(false)
51 Объявляет — TargetTextureSetPtr& Target = Cycle->GetMix()->GetSettings()->Target(TargetId);
52 Вызывает check(Target)
54 Объявляет — TiledBlobPtr MeshUVMask;
55 Если (bUseMeshUVMask)
57   Объявляет — RenderMeshPtr Mesh = Target->GetMesh();
58   Вызывает check(Mesh)
59   Записывает в MeshUVMask значение Target->GetMesh()->WorldUVMaskTexture(Cycle, TargetId)
62 Объявляет — RenderMaterial_FX_MinMaxPtr Material = CreateRenderMaterial_FX_MinMaxPtr<VSH_Simple, FSH_MinMaxDownsample>(Name, PermutationVector, secondPassPermutationVector);
63 Вызывает Material->SetDescriptor(SourceTex->GetDescriptor())
65 Объявляет — JobUPtr JobObj = std::make_unique<Job>(Cycle->GetMix(), TargetId, std::static_pointer_cast<BlobTransform>(Material));
66 Вызывает JobObj ->AddArg(ARG_BLOB(SourceTex, "SourceTexture")) ->AddArg(ARG_FLOAT(1 / (float)SourceTex->GetWidth(), "DX")) ->AddArg(ARG_FLOAT(1 / (float)SourceTex->GetHeight(), "DY"))
71 Если (bUseMeshUVMask)
73   Вызывает JobObj->AddArg(ARG_BLOB(MeshUVMask, "WorldUVMask"))
76 Объявляет — BufferDescriptor Desc;
77 Записывает в Desc.Width значение SourceTex->Cols()
78 Записывает в Desc.Height значение SourceTex->Rows()
79 Записывает в Desc.Format значение BufferFormat::Float
80 Записывает в Desc.ItemsPerPoint значение 2
82 Объявляет — TiledBlobPtr result = JobObj->InitResult(Name, &Desc);
83 Вызывает result->MakeSingleBlob()
85 Вызывает JobObj->SetTiled(false)
88 Вызывает Cycle->AddJob(TargetId, std::move(JobObj))
90 Возвращает result
```

<a id="sym-824826"></a>

## CreateMinMaxDownsampleCompute

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MinMax.cpp, строка 93 · function

```
TiledBlobPtr CreateMinMaxDownsampleCompute(MixUpdateCyclePtr Cycle,const FString & srcName,TiledBlobPtr sourceTex,int32 TargetId,bool SourceToMinMaxPass=false)
```

AST · строки 93–142

```
95 Объявляет — FString Name = FString::Printf(TEXT("[%s].[%d].[%llu] MinMaxDownsample"), *srcName, TargetId, Cycle->GetBatch()->GetFrameId());
97 Объявляет — CSH_MinMaxDownsample::FPermutationDomain PermutationVector;
98 Вызывает PermutationVector.Set<MinMax::FVar_SourceToMinMaxPass>(SourceToMinMaxPass)
101 Объявляет — int32 DstWidth = FMath::Max((int32)sourceTex->GetWidth() >> 1, 1);
102 Объявляет — int32 DstHeight = FMath::Max((int32)sourceTex->GetHeight() >> 1, 1);
104 Объявляет — int32 SrcNumCols = (int32)sourceTex->GetTiles().Cols();
105 Объявляет — int32 SrcNumRows = (int32)sourceTex->GetTiles().Rows();
107 Объявляет — int32 DstNumCols = FMath::Max(SrcNumCols >> 1, 1);
108 Объявляет — int32 DstNumRows = FMath::Max(SrcNumRows >> 1, 1);
110 Объявляет — FIntVector4 SrcDimensions(DstWidth / DstNumCols, DstHeight / DstNumRows, SrcNumCols, SrcNumRows);
112 Объявляет — auto SrcTiles = std::make_shared<JobArg_Blob>(sourceTex, "SourceTiles");
113 Вызывает SrcTiles->WithDownsampled4To1()
115 Объявляет — FString JobName = (SourceToMinMaxPass ? TEXT("T_SourceToMinMaxDownsample"): TEXT("T_MinMaxDownsample"));
117 Объявляет — RenderMaterial_FXPtr Transform = TextureGraphEngine::GetMaterialManager()->CreateMaterial_CmpFX<CSH_MinMaxDownsample>( JobName, TEXT("Result"), PermutationVector, SrcDimensions.X, SrcDimensions.Y, 1);
120 Объявляет — JobUPtr JobObj = std::make_unique<Job>(Cycle->GetMix(), TargetId, std::static_pointer_cast<BlobTransform>(Transform));
121 Вызывает JobObj ->AddArg(std::make_shared<JobArg_SimpleType<FIntVector4>>(SrcDimensions, "TilingDimensions")) ->AddArg(SrcTiles)
125 Объявляет — BufferDescriptor Desc;
126 Записывает в Desc.Width значение DstWidth
127 Записывает в Desc.Height значение DstHeight
128 Записывает в Desc.Format значение BufferFormat::Float
129 Записывает в Desc.ItemsPerPoint значение 2
130 Вызывает Desc.AllowUAV()
132 Объявляет — TiledBlobPtr Result = JobObj->InitResult(Name, &Desc);
133 Если (DstWidth == 1 && DstHeight == 1)
135   Вызывает Result->MakeSingleBlob()
136   Вызывает JobObj->SetTiled(true)
139 Вызывает Cycle->AddJob(TargetId, std::move(JobObj))
141 Возвращает Result
```

<a id="sym-824827"></a>

## CreateMinMaxDownsampleComputeChain

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MinMax.cpp, строка 144 · function

```
TiledBlobPtr CreateMinMaxDownsampleComputeChain(MixUpdateCyclePtr Cycle,TiledBlobPtr SourceTex,int32 TargetId)
```

AST · строки 144–154

```
146 Объявляет — FString SrcName = SourceTex->DisplayName();
147 Объявляет — TiledBlobPtr Result = CreateMinMaxDownsampleCompute(Cycle, SrcName, SourceTex, TargetId, true);
148 Цикл с условием — while (Result->GetWidth() > 1 || Result->GetHeight() > 1)
150   Записывает в Result значение CreateMinMaxDownsampleCompute(Cycle, SrcName, Result, TargetId)
153 Возвращает Result
```

<a id="sym-824828"></a>

## T_MinMax::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MinMax.cpp, строка 156 · function

```
TiledBlobPtr T_MinMax::Create(MixUpdateCyclePtr Cycle,TiledBlobPtr SourceTex,int32 TargetId,bool bUseMeshUVMask)
```

AST · строки 156–172

```
158 Объявляет — TiledBlobPtr Result;
160 Если (bUseMeshUVMask)
162   Записывает в Result значение CreateMinMaxDownsample(Cycle, SourceTex, TargetId, bUseMeshUVMask)
164 Иначе
166   Записывает в Result значение CreateMinMaxDownsampleComputeChain(Cycle, SourceTex, TargetId)
169 Вызывает SourceTex->SetMinMax(Result)
171 Возвращает Result
```

<a id="sym-824829"></a>

## FSH_MinMaxDownsample::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MinMax.h, строка 27 · prototype

```
FSH_MinMaxDownsample::DECLARE_EXPORTED_GLOBAL_SHADER(FSH_MinMaxDownsample,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824830"></a>

## FSH_MinMaxDownsample::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MinMax.h, строка 28 · prototype

```
FSH_MinMaxDownsample::SHADER_USE_PARAMETER_STRUCT(FSH_MinMaxDownsample,FSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824831"></a>

## FSH_MinMaxDownsample::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MinMax.h, строка 41 · function

```
bool FSH_MinMaxDownsample::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 41–44

```
43 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData)
```

<a id="sym-824832"></a>

## FSH_MinMaxDownsample::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MinMax.h, строка 46 · function

```
void FSH_MinMaxDownsample::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FGlobalShader::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-824833"></a>

## SetupDefaultParameters

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MinMax.h, строка 51 · prototype

```
void SetupDefaultParameters(FSH_MinMaxDownsample::FParameters & params)
```

[Разбор связанной реализации](symbols-0825.md#sym-824821)

<a id="sym-824834"></a>

## CSH_MinMaxDownsample::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MinMax.h, строка 59 · prototype

```
CSH_MinMaxDownsample::DECLARE_EXPORTED_GLOBAL_SHADER(CSH_MinMaxDownsample,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824835"></a>

## CSH_MinMaxDownsample::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MinMax.h, строка 60 · prototype

```
CSH_MinMaxDownsample::SHADER_USE_PARAMETER_STRUCT(CSH_MinMaxDownsample,CmpSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824836"></a>

## CSH_MinMaxDownsample::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MinMax.h, строка 71 · function

```
bool CSH_MinMaxDownsample::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 71–75

```
73 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-824837"></a>

## CSH_MinMaxDownsample::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MinMax.h, строка 77 · function

```
void CSH_MinMaxDownsample::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FGlobalShader::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-824838"></a>

## T_MinMax::T_MinMax

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MinMax.h, строка 89 · prototype

```
UE_API T_MinMax::T_MinMax()
```

[Разбор связанной реализации](symbols-0825.md#sym-824822)

<a id="sym-824839"></a>

## T_MinMax::~T_MinMax

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MinMax.h, строка 90 · prototype

```
UE_API T_MinMax::~T_MinMax()
```

[Разбор связанной реализации](symbols-0825.md#sym-824823)

<a id="sym-824840"></a>

## T_MinMax::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MinMax.h, строка 95 · prototype

```
UE_API TiledBlobPtr T_MinMax::Create(MixUpdateCyclePtr Cycle,TiledBlobPtr SourceTex,int32 TargetId,bool bUseMeshUVMask=false)
```

[Разбор связанной реализации](symbols-0825.md#sym-824828)

Комментарий исходника

```

Static functions
=
```

<a id="sym-824841"></a>

## T_MipMap::T_MipMap

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MipMap.cpp, строка 11 · function

```
T_MipMap::T_MipMap()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-824842"></a>

## T_MipMap::~T_MipMap

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MipMap.cpp, строка 15 · function

```
T_MipMap::~T_MipMap()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-824843"></a>

## CreateMipMapDownsampleCompute

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MipMap.cpp, строка 19 · function

```
TiledBlobPtr CreateMipMapDownsampleCompute(MixUpdateCyclePtr cycle,const FString & SrcName,TiledBlobPtr SourceTex,int32 TargetId,TiledBlobPtr OrgSource,int32 MipLevel)
```

AST · строки 19–84

```
21 Объявляет — FString Name = FString::Printf(TEXT("[%s].[%d].[%llu] MipMapDownsample"), *SrcName, TargetId, cycle->GetBatch()->GetFrameId());
23 Объявляет — CSH_MipMapDownsample::FPermutationDomain PermutationVector;
25 Объявляет — auto componentFormat = SourceTex->GetDescriptor().Format;
26 Объявляет — auto numComponents = SourceTex->GetDescriptor().ItemsPerPoint;
28 Объявляет — int32 SrcWidth = SourceTex->GetWidth();
29 Объявляет — int32 SrcHeight = SourceTex->GetHeight();
31 Объявляет — int32 DstWidth = FMath::Max(SrcWidth >> 1, 1);
32 Объявляет — int32 DstHeight = FMath::Max(SrcHeight >> 1, 1);
34 Объявляет — int32 SrcNumCols = (int32)SourceTex->GetTiles().Cols();
35 Объявляет — int32 SrcNumRows = (int32)SourceTex->GetTiles().Rows();
37 Объявляет — int32 DstNumCols = SrcNumCols;
38 Объявляет — int32 DstNumRows = SrcNumRows;
40 Если (SrcWidth == 1 && SrcHeight == 1 && SrcNumCols > 1 && SrcNumRows > 1)
45   Возвращает SourceTex
48 Объявляет — FIntVector4 SrcDimensions(DstWidth / DstNumCols, DstHeight / DstNumRows, SrcNumCols, SrcNumRows);
50 Объявляет — auto SourceTiles = std::make_shared<JobArg_Blob>(SourceTex, "SourceTiles");
53 Объявляет — FString MaterialName = Blob::LODTransformName;
55 Объявляет — RenderMaterial_FXPtr transform = TextureGraphEngine::GetMaterialManager()->CreateMaterial_CmpFX<CSH_MipMapDownsample>( MaterialName, TEXT("Result"), PermutationVector, SrcDimensions.X, SrcDimensions.Y, 1);
58 Объявляет — JobUPtr JobObj = std::make_unique<Job>(cycle->GetMix(), TargetId, std::static_pointer_cast<BlobTransform>(transform));
59 Вызывает JobObj ->AddArg(WithIgnoreHash(SourceTiles)) /// We don't want this to be used in hash calculation ->AddArg(WithUnbounded(ARG_BLOB(OrgSource, ""))) /// [Unbounded] We want this to be used in hash calculation ONLY ->AddArg(WithUnbounded(ARG_FLOAT(DstWidth, ""))) /// [Unbounded] We want this to be used in hash calculation ONLY ->AddArg(WithUnbounded(ARG_FLOAT(DstHeight, "")))
66 Объявляет — BufferDescriptor Desc;
67 Записывает в Desc.Width значение DstWidth
68 Записывает в Desc.Height значение DstHeight
69 Записывает в Desc.Format значение componentFormat
70 Записывает в Desc.ItemsPerPoint значение numComponents
71 Записывает в Desc.Name значение FString::Printf(TEXT("%s - L%d"), *OrgSource->Name(), MipLevel)
72 Вызывает Desc.AllowUAV()
74 Объявляет — TiledBlobPtr Result = JobObj->InitResult(Name, &Desc, DstNumCols, DstNumRows);
75 Если (DstWidth == 1 && DstHeight == 1)
77   Вызывает Result->MakeSingleBlob()
78   Вызывает JobObj->SetTiled(true)
81 Вызывает cycle->AddJob(TargetId, std::move(JobObj))
83 Возвращает Result
```

<a id="sym-824844"></a>

## CreateMipMapDownsampleComputeChain

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MipMap.cpp, строка 86 · function

```
TiledBlobPtr CreateMipMapDownsampleComputeChain(MixUpdateCyclePtr Cycle,TiledBlobPtr SourceTex,int32 TargetId,int32 MipLevel)
```

AST · строки 86–114

```
89 Если (MipLevel == 0)
90   Возвращает SourceTex
94 Объявляет — int32 numMips = TextureHelper::CalcNumMipLevels(std::max(SourceTex->GetWidth(), SourceTex->GetHeight())) - 1;
96 Если (MipLevel < 0)
97   Записывает в MipLevel значение numMips
99 Объявляет — int32 numPasses = std::min(numMips, MipLevel);
101 Объявляет — FString srcName = SourceTex->DisplayName();
103 Объявляет — TiledBlobPtr Parent;
104 Объявляет — TiledBlobPtr Result = SourceTex;
106 Цикл — for (int32 mipNum = 0; mipNum < numPasses; ++mipNum)
108   Записывает в Parent значение Result
109   Записывает в Result значение CreateMipMapDownsampleCompute(Cycle, srcName, Parent, TargetId, SourceTex, mipNum + 1)
110   Вызывает SourceTex->SetLODLevel(mipNum + 1, Result, Result, SourceTex, !Cycle->NoCache())
113 Возвращает Result
```

<a id="sym-824845"></a>

## T_MipMap::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MipMap.cpp, строка 116 · function

```
TiledBlobPtr T_MipMap::Create(MixUpdateCyclePtr Cycle,TiledBlobPtr SourceTex,int32 TargetId,int32 GenMipLevel)
```

AST · строки 116–123

```
119 Если (!TextureHelper::IsPowerOf2(SourceTex->GetWidth()) || !TextureHelper::IsPowerOf2(SourceTex->GetHeight()))
120   Возвращает SourceTex
122 Возвращает CreateMipMapDownsampleComputeChain(Cycle, SourceTex, TargetId, GenMipLevel)
```

<a id="sym-824846"></a>

## CSH_MipMapDownsample::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MipMap.h, строка 21 · prototype

```
CSH_MipMapDownsample::DECLARE_EXPORTED_GLOBAL_SHADER(CSH_MipMapDownsample,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824847"></a>

## CSH_MipMapDownsample::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MipMap.h, строка 22 · prototype

```
CSH_MipMapDownsample::SHADER_USE_PARAMETER_STRUCT(CSH_MipMapDownsample,CmpSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824848"></a>

## CSH_MipMapDownsample::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MipMap.h, строка 30 · function

```
bool CSH_MipMapDownsample::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 30–33

```
31 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-824849"></a>

## CSH_MipMapDownsample::ModifyCompilationEnvironment

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MipMap.h, строка 35 · function

```
void CSH_MipMapDownsample::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FGlobalShader::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 35–37

```
36 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-824850"></a>

## T_MipMap::T_MipMap

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MipMap.h, строка 46 · prototype

```
UE_API T_MipMap::T_MipMap()
```

[Разбор связанной реализации](symbols-0825.md#sym-824841)

<a id="sym-824851"></a>

## T_MipMap::~T_MipMap

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MipMap.h, строка 47 · prototype

```
UE_API T_MipMap::~T_MipMap()
```

[Разбор связанной реализации](symbols-0825.md#sym-824842)

<a id="sym-824852"></a>

## T_MipMap::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_MipMap.h, строка 59 · prototype

```
UE_API TiledBlobPtr T_MipMap::Create(MixUpdateCyclePtr Cycle,TiledBlobPtr SourceTex,int32 TargetId,int32 GenMipLevel=-1)
```

[Разбор связанной реализации](symbols-0825.md#sym-824845)

Комментарий исходника

```
Generate the mip map raster a the specified level
Source must be power of 2 for this to work correctly
THe layout in tile grid is matching the source tile grid
thus if the required level is higher than the actual deepest tile can produce ( aka log2(size of the tile) )
then the transform is returning the deepest level possibly generated with the same tile grid as sourceTex.
@TODO SG: Fix that behavior!
```

<a id="sym-824853"></a>

## Job_Prepare::Job_Prepare

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_PrepareResources.cpp, строка 17 · function

```
Job_Prepare::Job_Prepare(UMixInterface *,int32 InTargetId,JobPtr InJobObj,UObject * InErrorOWner=nullptr,uint16 InPriority=(uint16)E_Priority::kNormal,uint64 InId=0)
```

AST · строки 17–24

```
18 Инициализирует — : Job(InTargetId, std::make_shared<Null_Transform>(InJobObj ? InJobObj->GetTargetDevice() : Device_Mem::Get(), FString::Printf(TEXT("T_PrepareResources [%s]"), *InJobObj->GetName()), true, false), InErrorOWner, InPriority) , OriginalJobObj(InJobObj)
23 Пустое тело функции.
```

<a id="sym-824854"></a>

## Job_Prepare::PrepareTargets

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_PrepareResources.cpp, строка 27 · function

```
AsyncPrepareResult Job_Prepare::PrepareTargets(JobBatch * batch)
```

Возвращает результат cti::make_ready_continuable с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-824855"></a>

## Job_Prepare::GetDependencies

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_PrepareResources.cpp, строка 29 · function

```
void Job_Prepare::GetDependencies(JobPtrVec & prior,JobPtrVec & after,JobRunInfo InRunInfo)
```

Выполняет присваивание RunInfo из InRunInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–29

```
29 Записывает в RunInfo значение InRunInfo
```

<a id="sym-824856"></a>

## Job_Prepare::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_PrepareResources.cpp, строка 30 · function

```
int32 Job_Prepare::Exec()
```

AST · строки 30–30

```
30 Возвращает 0
```

<a id="sym-824857"></a>

## Job_Prepare::BeginNative

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_PrepareResources.cpp, строка 32 · function

```
cti::continuable<int32> Job_Prepare::BeginNative(JobRunInfo InRunInfo)
```

AST · строки 32–37

```
34 Записывает в RunInfo значение InRunInfo
35 Записывает в Stats.BeginNativeTime значение Util::Time()
36 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-824858"></a>

## Job_Prepare::EndNative

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_PrepareResources.cpp, строка 39 · function

```
AsyncJobResultPtr Job_Prepare::EndNative()
```

AST · строки 39–43

```
41 Вызывает MarkJobDone()
42 Возвращает cti::make_ready_continuable(FinalJobResult)
```

<a id="sym-824859"></a>

## Job_Prepare::PreExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_PrepareResources.cpp, строка 45 · function

```
cti::continuable<int32> Job_Prepare::PreExecAsync(ENamedThreads::Type execThread,ENamedThreads::Type returnThread)
```

AST · строки 45–69

```
47 Вызывает check(IsInGameThread())
49 Вызывает BeginNative(RunInfo)
51 Объявляет — JobRunInfo InRunInfo = OriginalJobObj->GetRunInfo();
52 Записывает в InRunInfo.Dev значение OriginalJobObj->GetTransform()->TargetDevice(0)
53 Записывает в InRunInfo.ThisJob значение OriginalJobObj
56 Возвращает OriginalJobObj->BeginNative(InRunInfo) .then([this](int32 JobResult) mutable { EndNative(); SetPromise(JobResult); return JobResult; }) .fail([this]() mutable { EndNative(); SetPromise(-1); return -1; })
```

<a id="sym-824860"></a>

## Job_Prepare::PreExecAsync::__anon63794b0c0102

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_PrepareResources.cpp, строка 58 · function

```
Job_Prepare::PreExecAsync::__anon63794b0c0102(int32 JobResult)
```

Лямбда AST · строки 58–62

```
57 Захват лямбды — [this]
59 Вызывает EndNative()
60 Вызывает SetPromise(JobResult)
61 Возвращает JobResult
```

<a id="sym-824861"></a>

## Job_Prepare::PreExecAsync::__anon63794b0c0202

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_PrepareResources.cpp, строка 64 · function

```
Job_Prepare::PreExecAsync::__anon63794b0c0202()
```

Лямбда AST · строки 64–68

```
63 Захват лямбды — [this]
65 Вызывает EndNative()
66 Вызывает SetPromise(-1)
67 Возвращает -1
```

<a id="sym-824862"></a>

## Job_Prepare::PostExec

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_PrepareResources.cpp, строка 71 · function

```
void Job_Prepare::PostExec()
```

AST · строки 71–74

```
72 Пустое тело функции.
```

<a id="sym-824863"></a>

## Job_Prepare::ExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_PrepareResources.cpp, строка 76 · function

```
cti::continuable<int32> Job_Prepare::ExecAsync(ENamedThreads::Type execThread,ENamedThreads::Type returnThread)
```

AST · строки 76–80

```
78 Вызывает check(!OriginalJobObj->IsCulled())
79 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-824864"></a>

## T_PrepareResources::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_PrepareResources.cpp, строка 84 · function

```
JobPtr T_PrepareResources::Create(MixUpdateCyclePtr Cycle,JobPtr JobObj)
```

AST · строки 84–87

```
86 Возвращает std::make_shared<Job_Prepare>(Cycle->GetMix(), - 1, JobObj)
```

<a id="sym-824865"></a>

## T_PrepareResources::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_PrepareResources.h, строка 17 · prototype

```
UE_API JobPtr T_PrepareResources::Create(MixUpdateCyclePtr Cycle,JobPtr JobObj)
```

[Разбор связанной реализации](symbols-0825.md#sym-824864)

Комментарий исходника

```

Static functions
```

<a id="sym-824866"></a>

## T_BeginRenderCapture::T_BeginRenderCapture

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_RenderCapture.cpp, строка 9 · function

```
T_BeginRenderCapture::T_BeginRenderCapture()
```

AST · строки 9–11

```
9 Инициализирует — : BlobTransform(TEXT("T_BeginRenderCapture"))
10 Пустое тело функции.
```

<a id="sym-824867"></a>

## T_BeginRenderCapture::~T_BeginRenderCapture

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_RenderCapture.cpp, строка 13 · function

```
T_BeginRenderCapture::~T_BeginRenderCapture()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-824868"></a>

## T_BeginRenderCapture::TargetDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_RenderCapture.cpp, строка 17 · function

```
Device * T_BeginRenderCapture::TargetDevice(size_t index) const
```

Возвращает результат Device_FX::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает Device_FX::Get()
```

<a id="sym-824869"></a>

## T_BeginRenderCapture::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_RenderCapture.cpp, строка 22 · function

```
AsyncTransformResultPtr T_BeginRenderCapture::Exec(const TransformArgs & args)
```

AST · строки 22–39

```
26 Вызывает check(IsInRenderingThread())
28 Если (args.Cycle->GetBatch()->IsCaptureRenderDoc())
29   Вызывает TextureGraphEngine::GetRenderDocManager()->BeginCapture()
32 Вызывает check(args.Target.expired())
33 Вызывает check(args.Cycle)
35 Объявляет — MixUpdateCyclePtr cycle = args.Cycle;
36 Вызывает cycle->GetTarget(args.TargetId)->InvalidateAllTiles()
38 Возвращает cti::make_ready_continuable(std::make_shared<TransformResult>())
```

<a id="sym-824870"></a>

## T_BeginRenderCapture::CreateJob

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_RenderCapture.cpp, строка 41 · function

```
JobUPtr T_BeginRenderCapture::CreateJob(MixUpdateCyclePtr cycle,int32 targetId)
```

AST · строки 41–47

```
43 Объявляет — BlobTransformPtr transform = std::static_pointer_cast<BlobTransform>(std::make_shared<T_BeginRenderCapture>());
44 Объявляет — JobUPtr job = std::make_unique<Job>(cycle->GetMix(), targetId, transform);
45 Вызывает job->SetPriority((int32)E_Priority::kHighest, false)
46 Возвращает job
```

<a id="sym-824871"></a>

## T_EndRenderCapture::T_EndRenderCapture

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_RenderCapture.cpp, строка 51 · function

```
T_EndRenderCapture::T_EndRenderCapture()
```

AST · строки 51–53

```
51 Инициализирует — : BlobTransform(TEXT("T_EndRenderCapture"))
52 Пустое тело функции.
```

<a id="sym-824872"></a>

## T_EndRenderCapture::~T_EndRenderCapture

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_RenderCapture.cpp, строка 55 · function

```
T_EndRenderCapture::~T_EndRenderCapture()
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-824873"></a>

## T_EndRenderCapture::TargetDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_RenderCapture.cpp, строка 59 · function

```
Device * T_EndRenderCapture::TargetDevice(size_t index) const
```

Возвращает результат Device_FX::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает Device_FX::Get()
```

<a id="sym-824874"></a>

## T_EndRenderCapture::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_RenderCapture.cpp, строка 64 · function

```
AsyncTransformResultPtr T_EndRenderCapture::Exec(const TransformArgs & args)
```

AST · строки 64–74

```
68 Вызывает check(IsInRenderingThread())
70 Если (args.Cycle->GetBatch() && args.Cycle->GetBatch()->IsCaptureRenderDoc())
71   Вызывает TextureGraphEngine::GetRenderDocManager()->EndCapture()
73 Возвращает cti::make_ready_continuable(std::make_shared<TransformResult>())
```

<a id="sym-824875"></a>

## T_EndRenderCapture::CreateJob

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_RenderCapture.cpp, строка 76 · function

```
JobUPtr T_EndRenderCapture::CreateJob(MixUpdateCyclePtr cycle,int32 targetId)
```

AST · строки 76–82

```
78 Объявляет — BlobTransformPtr transform = std::static_pointer_cast<BlobTransform>(std::make_shared<T_EndRenderCapture>());
79 Объявляет — JobUPtr job = std::make_unique<Job>(cycle->GetMix(), targetId, transform);
81 Возвращает job
```

<a id="sym-824876"></a>

## T_BeginRenderCapture::T_BeginRenderCapture

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_RenderCapture.h, строка 14 · prototype

```
UE_API T_BeginRenderCapture::T_BeginRenderCapture()
```

[Разбор связанной реализации](symbols-0825.md#sym-824866)

<a id="sym-824877"></a>

## T_BeginRenderCapture::~T_BeginRenderCapture

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_RenderCapture.h, строка 15 · prototype

```
UE_API T_BeginRenderCapture::~T_BeginRenderCapture()
```

[Разбор связанной реализации](symbols-0825.md#sym-824867)

<a id="sym-824878"></a>

## T_BeginRenderCapture::TargetDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_RenderCapture.h, строка 17 · prototype

```
UE_API Device * T_BeginRenderCapture::TargetDevice(size_t index) const
```

[Разбор связанной реализации](symbols-0825.md#sym-824868)

<a id="sym-824879"></a>

## T_BeginRenderCapture::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_RenderCapture.h, строка 18 · prototype

```
UE_API AsyncTransformResultPtr T_BeginRenderCapture::Exec(const TransformArgs & args)
```

[Разбор связанной реализации](symbols-0825.md#sym-824869)

<a id="sym-824880"></a>

## T_BeginRenderCapture::GeneratesData

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_RenderCapture.h, строка 20 · function

```
bool T_BeginRenderCapture::GeneratesData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-824881"></a>

## T_BeginRenderCapture::CreateJob

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_RenderCapture.h, строка 25 · prototype

```
UE_API JobUPtr T_BeginRenderCapture::CreateJob(MixUpdateCyclePtr cycle,int32 targetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824870)

Комментарий исходника

```

Static functions
```

<a id="sym-824882"></a>

## T_EndRenderCapture::T_EndRenderCapture

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_RenderCapture.h, строка 32 · prototype

```
UE_API T_EndRenderCapture::T_EndRenderCapture()
```

[Разбор связанной реализации](symbols-0825.md#sym-824871)

<a id="sym-824883"></a>

## T_EndRenderCapture::~T_EndRenderCapture

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_RenderCapture.h, строка 33 · prototype

```
UE_API T_EndRenderCapture::~T_EndRenderCapture()
```

[Разбор связанной реализации](symbols-0825.md#sym-824872)

<a id="sym-824884"></a>

## T_EndRenderCapture::TargetDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_RenderCapture.h, строка 35 · prototype

```
UE_API Device * T_EndRenderCapture::TargetDevice(size_t index) const
```

[Разбор связанной реализации](symbols-0825.md#sym-824873)

<a id="sym-824885"></a>

## T_EndRenderCapture::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_RenderCapture.h, строка 36 · prototype

```
UE_API AsyncTransformResultPtr T_EndRenderCapture::Exec(const TransformArgs & args)
```

[Разбор связанной реализации](symbols-0825.md#sym-824874)

<a id="sym-824886"></a>

## T_EndRenderCapture::GeneratesData

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_RenderCapture.h, строка 38 · function

```
bool T_EndRenderCapture::GeneratesData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-824887"></a>

## T_EndRenderCapture::CreateJob

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_RenderCapture.h, строка 43 · prototype

```
UE_API JobUPtr T_EndRenderCapture::CreateJob(MixUpdateCyclePtr cycle,int32 targetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824875)

Комментарий исходника

```

Static functions
```

<a id="sym-824888"></a>

## T_SplitToTiles::T_SplitToTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_SplitToTiles.cpp, строка 12 · function

```
T_SplitToTiles::T_SplitToTiles()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-824889"></a>

## T_SplitToTiles::~T_SplitToTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_SplitToTiles.cpp, строка 16 · function

```
T_SplitToTiles::~T_SplitToTiles()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-824890"></a>

## CreateSplitToTilesCompute

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_SplitToTiles.cpp, строка 20 · function

```
TiledBlobPtr CreateSplitToTilesCompute(MixUpdateCyclePtr Cycle,TiledBlobPtr SourceTex,int32 TargetId)
```

AST с фрагментами · строки 20–52

```
22 Объявляет — CSH_SplitToTiles::FPermutationDomain PermutationVector;
24 Объявляет — FString Name = FString::Printf(TEXT("[%s]_SplitToTiles"), *SourceTex->Name());
26 Объявляет — int32 DstNumCols = Cycle->GetMix()->GetNumXTiles();
27 Объявляет — int32 DstNumRows = Cycle->GetMix()->GetNumYTiles();
30 Объявляет — FTileInfo TileInfo;
32 Объявляет — std::shared_ptr<FxMaterial_SplitToTiles> Mat = std::make_shared<FxMaterial_SplitToTiles>(TEXT("Result"), DstNumCols, DstNumRows, SourceTex, &PermutationVector);
33 Объявляет — RenderMaterial_FXPtr Transform = std::make_shared<RenderMaterial_FX>(Name, Mat);
35 Объявляет — JobUPtr JobObj = std::make_unique<Job>(Cycle->GetMix(), TargetId, std::static_pointer_cast<BlobTransform>(Transform));
36 Вызывает JobObj ->AddArg(ARG_BLOB(SourceTex, "SourceTexture")) ->AddArg(ARG_TILEINFO(TileInfo, "TileInfo"))
41 Объявляет — BufferDescriptor Desc = SourceTex->GetDescriptor();
42 Записывает в Desc.Name значение Name
43 Вызывает Desc.AllowUAV()
45 Объявляет — TiledBlobPtr Result = JobObj->InitResult(Name, &Desc);
47 Вызывает Cycle->AddJob(TargetId, std::move(JobObj))
49 Вызывает check(Desc.Width == SourceTex->GetWidth() && Desc.Height == SourceTex->GetHeight())
51 Возвращает Result
```

<a id="sym-824891"></a>

## T_SplitToTiles::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_SplitToTiles.cpp, строка 54 · function

```
TiledBlobPtr T_SplitToTiles::Create(MixUpdateCyclePtr Cycle,int32 TargetId,TiledBlobPtr SourceTex)
```

Возвращает результат CreateSplitToTilesCompute с аргументами Cycle, SourceTex, TargetId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–58

```
57 Возвращает CreateSplitToTilesCompute(Cycle, SourceTex, TargetId)
```

<a id="sym-824892"></a>

## CSH_SplitToTiles::DECLARE_EXPORTED_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_SplitToTiles.h, строка 20 · prototype

```
CSH_SplitToTiles::DECLARE_EXPORTED_GLOBAL_SHADER(CSH_SplitToTiles,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-311)

<a id="sym-824893"></a>

## CSH_SplitToTiles::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_SplitToTiles.h, строка 21 · prototype

```
CSH_SplitToTiles::SHADER_USE_PARAMETER_STRUCT(CSH_SplitToTiles,CmpSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824894"></a>

## CSH_SplitToTiles::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_SplitToTiles.h, строка 29 · function

```
bool CSH_SplitToTiles::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 29–32

```
30 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-824895"></a>

## FxMaterial_SplitToTiles::FxMaterial_SplitToTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_SplitToTiles.h, строка 43 · function

```
FxMaterial_SplitToTiles::FxMaterial_SplitToTiles(FString InOutputId,int32 InNumTilesX,int32 InNumTilesY,TiledBlobPtr InRefBlob,const CmpSHPermutationDomain * InPermDomain=nullptr,FUnorderedAccessViewRHIRef InUnorderedAccessView=nullptr)
```

AST · строки 43–50

```
45 Инициализирует — : FxMaterial_Compute<CSH_SplitToTiles>(InOutputId, InPermDomain, 0, 0, 1, InUnorderedAccessView) , NumTilesX(InNumTilesX) , NumTilesY(InNumTilesY) , RefBlob(InRefBlob)
49 Пустое тело функции.
```

<a id="sym-824896"></a>

## FxMaterial_SplitToTiles::Blit

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_SplitToTiles.h, строка 52 · function

```
void FxMaterial_SplitToTiles::Blit(FRHICommandListImmediate & RHI,FRHITexture * Target,const RenderMesh * MeshObj,int32 TargetId,FGraphicsPipelineStateInitializer * PSO=nullptr)
```

AST · строки 52–63

```
54 Если (NumThreadsX == 0 || NumThreadsY == 0)
56   Записывает в NumThreadsX значение FMath::Max((int32)RefBlob->GetWidth() / NumTilesX, 1)
57   Записывает в NumThreadsY значение FMath::Max((int32)RefBlob->GetHeight() / NumTilesY, 1)
60 Вызывает check(NumThreadsX > 0 && NumThreadsY > 0)
62 Возвращает FxMaterial_Compute<CSH_SplitToTiles>::Blit(RHI, Target, MeshObj, TargetId, PSO)
```

<a id="sym-824897"></a>

## FxMaterial_SplitToTiles::Clone

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_SplitToTiles.h, строка 65 · function

```
std::shared_ptr<FxMaterial> FxMaterial_SplitToTiles::Clone()
```

AST · строки 65–69

```
67 Объявляет — std::shared_ptr<FxMaterial_SplitToTiles> Mat = std::make_shared<FxMaterial_SplitToTiles>(OutputId, NumTilesX, NumTilesY, RefBlob, &PermutationDomain, UnorderedAccessView);
68 Возвращает std::static_pointer_cast<FxMaterial>(Mat)
```

<a id="sym-824898"></a>

## T_SplitToTiles::T_SplitToTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_SplitToTiles.h, строка 78 · prototype

```
UE_API T_SplitToTiles::T_SplitToTiles()
```

[Разбор связанной реализации](symbols-0825.md#sym-824888)

<a id="sym-824899"></a>

## T_SplitToTiles::~T_SplitToTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_SplitToTiles.h, строка 79 · prototype

```
UE_API T_SplitToTiles::~T_SplitToTiles()
```

[Разбор связанной реализации](symbols-0825.md#sym-824889)

<a id="sym-824900"></a>

## T_SplitToTiles::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_SplitToTiles.h, строка 85 · prototype

```
UE_API TiledBlobPtr T_SplitToTiles::Create(MixUpdateCyclePtr Cycle,int32 TargetId,TiledBlobPtr SourceTex)
```

[Разбор связанной реализации](symbols-0825.md#sym-824891)

<a id="sym-824901"></a>

## CSH_HistogramPerTile::DECLARE_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_TextureHistogram.cpp, строка 32 · prototype

```
CSH_HistogramPerTile::DECLARE_GLOBAL_SHADER(CSH_HistogramPerTile)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-824902"></a>

## CSH_HistogramPerTile::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_TextureHistogram.cpp, строка 33 · prototype

```
CSH_HistogramPerTile::SHADER_USE_PARAMETER_STRUCT(CSH_HistogramPerTile,CmpSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824903"></a>

## CSH_HistogramPerTile::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_TextureHistogram.cpp, строка 42 · function

```
bool CSH_HistogramPerTile::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 42–46

```
44 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-824904"></a>

## CSH_Histogram::DECLARE_GLOBAL_SHADER

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_TextureHistogram.cpp, строка 52 · prototype

```
CSH_Histogram::DECLARE_GLOBAL_SHADER(CSH_Histogram)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-824905"></a>

## CSH_Histogram::SHADER_USE_PARAMETER_STRUCT

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_TextureHistogram.cpp, строка 53 · prototype

```
CSH_Histogram::SHADER_USE_PARAMETER_STRUCT(CSH_Histogram,CmpSH_Base)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-824906"></a>

## CSH_Histogram::ShouldCompilePermutation

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_TextureHistogram.cpp, строка 61 · function

```
bool CSH_Histogram::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 61–65

```
63 Возвращает IsPCPlatform(Parameters.Platform) && EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-824907"></a>

## FxMaterial_Histogram::FxMaterial_Histogram

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_TextureHistogram.cpp, строка 85 · function

```
FxMaterial_Histogram::FxMaterial_Histogram(FString outputId,const CmpSHPermutationDomain * permDomain=nullptr,int numThreadsX=FxMaterial_Compute<CSH_HistogramPerTile>::GDefaultNumThreadsXY,int numThreadsY=FxMaterial_Compute<CSH_HistogramPerTile>::GDefaultNumThreadsXY,int numThreadsZ=1,FUnorderedAccessViewRHIRef unorderedAccessView=nullptr)
```

AST · строки 85–91

```
88 Инициализирует — : FxMaterial_Compute<CSH_HistogramPerTile>(outputId, permDomain, numThreadsX, numThreadsY, numThreadsZ, unorderedAccessView)
89 Пустое тело функции.
```

<a id="sym-824908"></a>

## FxMaterial_Histogram::Blit

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_TextureHistogram.cpp, строка 93 · function

```
void FxMaterial_Histogram::Blit(FRHICommandListImmediate & RHI,FRHITexture * Target,const RenderMesh * MeshObj,int32 TargetId,FGraphicsPipelineStateInitializer * PSO=nullptr)
```

AST · строки 93–197

```
95 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ShaderPlugin_ComputeShader)
96 Вызывает SCOPED_DRAW_EVENT(RHI, ShaderPlugin_Compute)
98 Объявляет — CSH_HistogramPerTile::FParameters& PerTileParams = Params;
99 Объявляет — CSH_Histogram::FParameters FinalParams;
102 Объявляет — TArray<FRHITexture*> TextureTiles;
103 Объявляет — int32 TilesCount = 0;
104 Если (Textures.size() == 1 && Textures[0].tiles.size())
106   Записывает в TilesCount значение Textures[0].tiles.size()
107   Вызывает TextureTiles.Reserve(TilesCount)
109   Объявляет — int i = 0;
110   Перебор — for (const auto& ti : Textures[0].tiles)
112     Объявляет — FRHITexture* TextureRHI = ti->GetResource()->TextureRHI;
113     Вызывает TextureTiles.Add(TextureRHI)
114     Операция — i++
118 Если (TilesCount == 0)
120   Записывает в TilesCount значение 1
125 Вызывает TilesHistogramBuffer.Initialize(RHI, TEXT("HistogramBuffer"), sizeof(uint32) * 4, NumBins * TilesCount)
126 Вызывает RHI.ClearUAVUint(TilesHistogramBuffer.UAV, FUintVector4(0, 0, 0, 0))
128 Записывает в PerTileParams.TilesHistogramUAV значение TilesHistogramBuffer.UAV
129 Записывает в FinalParams.TilesHistogramSRV значение TilesHistogramBuffer.SRV
133 Если (!OutputId.IsEmpty())
135   Объявляет — FUnorderedAccessViewRHIRef RenderTargetUAV = UnorderedAccessView;
137   Если (!RenderTargetUAV)
139     Записывает в RenderTargetUAV значение RHI.CreateUnorderedAccessView(Target, FRHIViewDesc::CreateTextureUAV().SetDimensionFromTexture(Target))
140     Вызывает RHI.Transition(FRHITransitionInfo(Target, ERHIAccess::Unknown, ERHIAccess::UAVMask))
143   Записывает в FinalParams.Result значение RenderTargetUAV
148 Объявляет — TShaderMapRef<CSH_HistogramPerTile> computeShaderPerTile(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationDomain);
149 Объявляет — FIntVector groupSize = computeShaderPerTile->ThreadGroupSize();
151 Записывает в PerTileParams.InvocationDim.X значение TextureTiles.Num()
152 Записывает в PerTileParams.InvocationDim.Y значение 0
153 Записывает в PerTileParams.InvocationDim.Z значение 0
154 Записывает в PerTileParams.InvocationDim.W значение 0
156 Объявляет — int NumTiles = TextureTiles.Num();
157 Цикл — for (int i = 0; i < NumTiles; ++i)
160   Записывает в PerTileParams.SourceTiles значение TextureTiles[i]
161   Записывает в PerTileParams.InvocationDim.Y значение i
162   Записывает в PerTileParams.InvocationDim.W значение (i + 1 == TextureTiles.Num())
164   Объявляет — FIntPoint TileDim = TextureTiles[i]->GetSizeXY();
166   Вызывает FComputeShaderUtils::Dispatch(RHI, computeShaderPerTile, PerTileParams, FIntVector( FMath::DivideAndRoundUp(TileDim.X, groupSize.X), FMath::DivideAndRoundUp(TileDim.Y, groupSize.Y), FMath::DivideAndRoundUp(1, groupSize.Z) ) )
174   Вызывает RHI.Transition(FRHITransitionInfo(TilesHistogramBuffer.UAV, ERHIAccess::UAVMask, ERHIAccess::UAVMask))
179 Вызывает RHI.Transition(FRHITransitionInfo(TilesHistogramBuffer.UAV, ERHIAccess::UAVMask, ERHIAccess::SRVMask))
182 Объявляет — TShaderMapRef<CSH_Histogram> computeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationDomain);
183 Записывает в groupSize значение computeShader->ThreadGroupSize()
185 Записывает в FinalParams.InvocationDim.X значение TextureTiles.Num()
186 Записывает в FinalParams.InvocationDim.Y значение 0
187 Записывает в FinalParams.InvocationDim.Z значение 0
188 Записывает в FinalParams.InvocationDim.W значение 0
191 Вызывает FComputeShaderUtils::Dispatch(RHI, computeShader, FinalParams, FIntVector(1, 1, 1))
196 Вызывает RHI.Transition(FRHITransitionInfo(Target, ERHIAccess::UAVMask, ERHIAccess::SRVMask))
```

<a id="sym-824909"></a>

## T_TextureHistogram::T_TextureHistogram

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_TextureHistogram.cpp, строка 200 · function

```
T_TextureHistogram::T_TextureHistogram()
```

AST · строки 200–202

```
201 Пустое тело функции.
```

<a id="sym-824910"></a>

## T_TextureHistogram::~T_TextureHistogram

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_TextureHistogram.cpp, строка 204 · function

```
T_TextureHistogram::~T_TextureHistogram()
```

AST · строки 204–206

```
205 Пустое тело функции.
```

<a id="sym-824911"></a>

## T_TextureHistogram::CreateJobAndResult

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_TextureHistogram.cpp, строка 208 · function

```
TiledBlobPtr T_TextureHistogram::CreateJobAndResult(JobUPtr & OutJob,MixUpdateCyclePtr InCycle,TiledBlobPtr SourceTexture,int32 InTargetId)
```

AST с фрагментами · строки 208–246

```
210 Вызывает check(!SourceTexture->HasHistogram())
212 Объявляет — CSH_Histogram::FPermutationDomain PermutationVector;
214 Объявляет — FIntVector4 SrcDimensions(SourceTexture->GetWidth(), SourceTexture->GetHeight(), 1, 1);
216 Объявляет — FString Name = FString::Printf(TEXT("[%s].[%d] Histogram"), *SourceTexture->DisplayName(), InTargetId);
219 Объявляет — std::shared_ptr<FxMaterial_Histogram> FxMat = std::make_shared<FxMaterial_Histogram>(TEXT("Result"), &PermutationVector, SrcDimensions.X, SrcDimensions.Y, 1);
220 Объявляет — RenderMaterial_FXPtr Transform = std::make_shared<RenderMaterial_FX>(TEXT("T_Histogram"), std::static_pointer_cast<FxMaterial>(FxMat));
222 Записывает в OutJob значение std::make_unique<Job>(InCycle->GetMix(), InTargetId, std::static_pointer_cast<BlobTransform>(Transform))
223 Объявляет — auto SourceArg = ARG_BLOB(SourceTexture, "SourceTiles");
224 Вызывает SourceArg->WithArrayOfTiles()
225 Вызывает OutJob->AddArg(SourceArg)
227 Объявляет — BufferDescriptor Desc;
228 Записывает в Desc.Width значение NumBins
229 Записывает в Desc.Height значение 2
230 Записывает в Desc.Format значение BufferFormat::Float
231 Записывает в Desc.ItemsPerPoint значение 4
232 Записывает в Desc.Name значение FString::Printf(TEXT("Histogram - %s"), *SourceTexture->Name())
233 Вызывает Desc.AllowUAV()
235 Вызывает OutJob->SetTiled(false)
237 Объявляет — TiledBlobPtr Result = OutJob->InitResult(Name, &Desc, 1, 1);
238 Вызывает Result->MakeSingleBlob()
240 Если (!SourceTexture->HasHistogram())
243   Вызывает SourceTexture->SetHistogram(Result)
245 Возвращает Result
```

<a id="sym-824912"></a>

## T_TextureHistogram::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_TextureHistogram.cpp, строка 248 · function

```
TiledBlobPtr T_TextureHistogram::Create(MixUpdateCyclePtr Cycle,TiledBlobPtr SourceTex,int32 TargetId)
```

AST · строки 248–262

```
250 Если (SourceTex->HasHistogram())
252   Объявляет — TiledBlobPtr SourceHistogram = std::static_pointer_cast<TiledBlob>(SourceTex->GetHistogram());
253   Возвращает SourceHistogram
256 Объявляет — JobUPtr JobObj;
257 Объявляет — TiledBlobPtr Result = CreateJobAndResult(JobObj, Cycle, SourceTex, TargetId);
259 Вызывает Cycle->AddJob(TargetId, std::move(JobObj))
261 Возвращает Result
```

<a id="sym-824913"></a>

## T_TextureHistogram::CreateOnService

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_TextureHistogram.cpp, строка 264 · function

```
TiledBlobPtr T_TextureHistogram::CreateOnService(UMixInterface * InMix,TiledBlobPtr SourceTex,int32 TargetId)
```

AST · строки 264–293

```
266 Если (SourceTex->HasHistogram())
268   Объявляет — TiledBlobPtr SourceHistogram = std::static_pointer_cast<TiledBlob>(SourceTex->GetHistogram());
269   Возвращает SourceHistogram
272 Вызывает check(InMix)
273 Вызывает check(SourceTex)
277 Если (SourceTex->IsTransient())
278   Возвращает TextureHelper::GetBlack()
280 Объявляет — HistogramServicePtr Service = TextureGraphEngine::GetScheduler()->GetHistogramService().lock();
281 Вызывает check(Service)
283 Объявляет — JobBatchPtr Batch = Service->GetOrCreateNewBatch(InMix);
285 Объявляет — JobUPtr JobObj;
286 Объявляет — TiledBlobPtr Result = CreateJobAndResult(JobObj, Batch->GetCycle(), SourceTex, TargetId);
290 Вызывает Service->AddHistogramJob(Batch->GetCycle(), std::move(JobObj), TargetId, InMix)
292 Возвращает Result
```

<a id="sym-824914"></a>

## T_TextureHistogram::T_TextureHistogram

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_TextureHistogram.h, строка 20 · prototype

```
UE_API T_TextureHistogram::T_TextureHistogram()
```

[Разбор связанной реализации](symbols-0825.md#sym-824909)

<a id="sym-824915"></a>

## T_TextureHistogram::~T_TextureHistogram

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_TextureHistogram.h, строка 21 · prototype

```
UE_API T_TextureHistogram::~T_TextureHistogram()
```

[Разбор связанной реализации](symbols-0825.md#sym-824910)

<a id="sym-824916"></a>

## T_TextureHistogram::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_TextureHistogram.h, строка 23 · prototype

```
UE_API TiledBlobPtr T_TextureHistogram::Create(MixUpdateCyclePtr Cycle,TiledBlobPtr SourceTex,int32 TargetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824912)

<a id="sym-824917"></a>

## T_TextureHistogram::CreateOnService

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_TextureHistogram.h, строка 25 · prototype

```
UE_API TiledBlobPtr T_TextureHistogram::CreateOnService(UMixInterface * InMix,TiledBlobPtr SourceTex,int32 TargetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824913)

<a id="sym-824918"></a>

## T_TextureHistogram::CreateJobAndResult

Plugins/TextureGraph/Source/TextureGraphEngine/Transform/Utility/T_TextureHistogram.h, строка 28 · prototype

```
UE_API TiledBlobPtr T_TextureHistogram::CreateJobAndResult(JobUPtr & OutJob,MixUpdateCyclePtr Cycle,TiledBlobPtr Histogram,int32 TargetId)
```

[Разбор связанной реализации](symbols-0825.md#sym-824911)

<a id="sym-824919"></a>

## TextureGraphInsightDeviceObserver::TextureGraphInsightDeviceObserver

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightObserver.cpp, строка 12 · function

```
TextureGraphInsightDeviceObserver::TextureGraphInsightDeviceObserver()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-824920"></a>

## TextureGraphInsightDeviceObserver::TextureGraphInsightDeviceObserver

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightObserver.cpp, строка 15 · function

```
TextureGraphInsightDeviceObserver::TextureGraphInsightDeviceObserver(DeviceType InDevType)
```

AST · строки 15–17

```
15 Инициализирует — : DevType(InDevType)
16 Пустое тело функции.
```

<a id="sym-824921"></a>

## TextureGraphInsightDeviceObserver::~TextureGraphInsightDeviceObserver

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightObserver.cpp, строка 18 · function

```
TextureGraphInsightDeviceObserver::~TextureGraphInsightDeviceObserver()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-824922"></a>

## TextureGraphInsightDeviceObserver::DeviceBuffersUpdated

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightObserver.cpp, строка 21 · function

```
void TextureGraphInsightDeviceObserver::DeviceBuffersUpdated(HashNDescArray && AddedBuffers,HashArray && RemovedBuffers)
```

AST · строки 21–25

```
23 Вызывает TextureGraphInsight::Instance()->GetSession()->DeviceBuffersUpdated(DevType, std::move(AddedBuffers), std::move(RemovedBuffers))
```

<a id="sym-824923"></a>

## TextureGraphInsightBlobberObserver::TextureGraphInsightBlobberObserver

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightObserver.cpp, строка 27 · function

```
TextureGraphInsightBlobberObserver::TextureGraphInsightBlobberObserver()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-824924"></a>

## TextureGraphInsightBlobberObserver::~TextureGraphInsightBlobberObserver

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightObserver.cpp, строка 30 · function

```
TextureGraphInsightBlobberObserver::~TextureGraphInsightBlobberObserver()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-824925"></a>

## TextureGraphInsightBlobberObserver::BlobberUpdated

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightObserver.cpp, строка 33 · function

```
void TextureGraphInsightBlobberObserver::BlobberUpdated(HashArray && AddedHashes,HashArray && RemappedHashes)
```

AST · строки 33–36

```
35 Вызывает TextureGraphInsight::Instance()->GetSession()->BlobberHashesUpdated(std::move(AddedHashes), std::move(RemappedHashes))
```

<a id="sym-824926"></a>

## TextureGraphInsightSchedulerObserver::TextureGraphInsightSchedulerObserver

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightObserver.cpp, строка 39 · function

```
TextureGraphInsightSchedulerObserver::TextureGraphInsightSchedulerObserver()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-824927"></a>

## TextureGraphInsightSchedulerObserver::~TextureGraphInsightSchedulerObserver

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightObserver.cpp, строка 42 · function

```
TextureGraphInsightSchedulerObserver::~TextureGraphInsightSchedulerObserver()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-824928"></a>

## TextureGraphInsightSchedulerObserver::Start

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightObserver.cpp, строка 46 · function

```
void TextureGraphInsightSchedulerObserver::Start()
```

Передаёт управление UE_LOGF с аргументами LogTextureGraphInsight, Log, "TextureGraphInsightSchedulerObserver::Start". Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает UE_LOGF(LogTextureGraphInsight, Log, "TextureGraphInsightSchedulerObserver::Start")
```

<a id="sym-824929"></a>

## TextureGraphInsightSchedulerObserver::UpdateIdle

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightObserver.cpp, строка 51 · function

```
void TextureGraphInsightSchedulerObserver::UpdateIdle()
```

AST · строки 51–57

```
53 Если (TextureGraphEngine::IsTestMode())
54   Завершает вызов без значения
56 Вызывает TextureGraphInsight::Instance()->GetSession()->UpdateIdle()
```

<a id="sym-824930"></a>

## TextureGraphInsightSchedulerObserver::Stop

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightObserver.cpp, строка 59 · function

```
void TextureGraphInsightSchedulerObserver::Stop()
```

Передаёт управление UE_LOGF с аргументами LogTextureGraphInsight, Log, "TextureGraphInsightSchedulerObserver::Stop". Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает UE_LOGF(LogTextureGraphInsight, Log, "TextureGraphInsightSchedulerObserver::Stop")
```

<a id="sym-824931"></a>

## TextureGraphInsightSchedulerObserver::BatchAdded

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightObserver.cpp, строка 64 · function

```
void TextureGraphInsightSchedulerObserver::BatchAdded(JobBatchPtr Batch)
```

AST · строки 64–70

```
66 Если (TextureGraphEngine::IsTestMode())
67   Завершает вызов без значения
69 Вызывает TextureGraphInsight::Instance()->GetSession()->BatchAdded(Batch)
```

<a id="sym-824932"></a>

## TextureGraphInsightSchedulerObserver::BatchDone

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightObserver.cpp, строка 72 · function

```
void TextureGraphInsightSchedulerObserver::BatchDone(JobBatchPtr Batch)
```

AST · строки 72–78

```
74 Если (TextureGraphEngine::IsTestMode())
75   Завершает вызов без значения
77 Вызывает TextureGraphInsight::Instance()->GetSession()->BatchDone(Batch)
```

<a id="sym-824933"></a>

## TextureGraphInsightSchedulerObserver::BatchJobsDone

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightObserver.cpp, строка 80 · function

```
void TextureGraphInsightSchedulerObserver::BatchJobsDone(JobBatchPtr Batch)
```

AST · строки 80–86

```
82 Если (TextureGraphEngine::IsTestMode())
83   Завершает вызов без значения
85 Вызывает TextureGraphInsight::Instance()->GetSession()->BatchJobsDone(Batch)
```

<a id="sym-824934"></a>

## TextureGraphInsightEngineObserver::TextureGraphInsightEngineObserver

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightObserver.cpp, строка 88 · function

```
TextureGraphInsightEngineObserver::TextureGraphInsightEngineObserver()
```

AST · строки 88–98

```
90 Вызывает UE_LOGF(LogTextureGraphInsight, Log, "TextureGraphInsightEngineObserver::Constructor")
92 Цикл — for (int i = 0; i < (uint32)DeviceType::Count; ++i)
94   Записывает в _deviceObservers[i] значение std::make_shared<TextureGraphInsightDeviceObserver>((DeviceType)i)
96 Записывает в BlobberObserver значение std::make_shared<TextureGraphInsightBlobberObserver>()
97 Записывает в SchedulerObserver значение std::make_shared<TextureGraphInsightSchedulerObserver>()
```

<a id="sym-824935"></a>

## TextureGraphInsightEngineObserver::~TextureGraphInsightEngineObserver

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightObserver.cpp, строка 100 · function

```
TextureGraphInsightEngineObserver::~TextureGraphInsightEngineObserver()
```

Передаёт управление UE_LOGF с аргументами LogTextureGraphInsight, Log, "TextureGraphInsightEngineObserver::Destructor". Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает UE_LOGF(LogTextureGraphInsight, Log, "TextureGraphInsightEngineObserver::Destructor")
```

<a id="sym-824936"></a>

## TextureGraphInsightEngineObserver::Created

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightObserver.cpp, строка 105 · function

```
void TextureGraphInsightEngineObserver::Created()
```

AST · строки 105–127

```
107 Если (TextureGraphEngine::IsTestMode())
108   Завершает вызов без значения
110 Вызывает UE_LOGF(LogTextureGraphInsight, Log, "TextureGraphInsightEngineObserver::Created")
113 Если (TextureGraphEngine::GetInstance())
115   Цикл — for (int i = 0; i < (uint32)DeviceType::Count; ++i)
117     Объявляет — auto Dev = TextureGraphEngine::GetInstance()->GetDeviceManager()->GetDevice(i);
118     Если (Dev)
119       Вызывает Dev->RegisterObserverSource(_deviceObservers[i])
121   Вызывает TextureGraphEngine::GetInstance()->GetBlobber()->RegisterObserverSource(BlobberObserver)
122   Вызывает TextureGraphEngine::GetInstance()->GetScheduler()->RegisterObserverSource(SchedulerObserver)
126 Вызывает TextureGraphInsight::Instance()->GetSession()->EngineCreated()
```

<a id="sym-824937"></a>

## TextureGraphInsightEngineObserver::Destroyed

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightObserver.cpp, строка 130 · function

```
void TextureGraphInsightEngineObserver::Destroyed()
```

AST · строки 130–151

```
132 Если (TextureGraphEngine::IsTestMode())
133   Завершает вызов без значения
135 Вызывает UE_LOGF(LogTextureGraphInsight, Log, "TextureGraphInsightEngineObserver::Destroyed")
138 Если (TextureGraphEngine::GetInstance())
140   Цикл — for (int i = 0; i < (uint32)DeviceType::Count; ++i)
142     Объявляет — auto Dev = TextureGraphEngine::GetInstance()->GetDeviceManager()->GetDevice(i);
143     Если (Dev)
144       Вызывает Dev->RegisterObserverSource(nullptr)
146   Вызывает TextureGraphEngine::GetInstance()->GetBlobber()->RegisterObserverSource(nullptr)
147   Вызывает TextureGraphEngine::GetInstance()->GetScheduler()->RegisterObserverSource(nullptr)
150 Вызывает TextureGraphInsight::Instance()->GetSession()->EngineDestroyed()
```

<a id="sym-824938"></a>

## SessionRecord::FindBatchRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightRecord.cpp, строка 15 · function

```
RecordID SessionRecord::FindBatchRecord(BatchID InBatchID) const
```

AST · строки 15–25

```
17 Объявляет — auto found = RecordFromBatchID.find(InBatchID);
18 Если (found == RecordFromBatchID.end())
20   Возвращает RecordID()
21 Иначе
23   Возвращает found->second
```

<a id="sym-824939"></a>

## SessionRecord::NewBatchRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightRecord.cpp, строка 27 · function

```
RecordID SessionRecord::NewBatchRecord(BatchID InBatchID,BatchRecordConstructor Constructor)
```

AST · строки 27–52

```
30 Объявляет — auto found = RecordFromBatchID.find(InBatchID);
31 Если (found == RecordFromBatchID.end())
33   Объявляет — RecordID recordID = RecordID::fromBatch( Batches.size() );
34   Вызывает RecordFromBatchID.insert({ InBatchID, recordID })
35   Вызывает Batches.emplace_back(Constructor(recordID))
37   Объявляет — auto& newBatchRecord = Batches.back();
38   Записывает в newBatchRecord.SelfID значение recordID
39   Объявляет — int j = 0;
40   Перебор — for (auto& jr : newBatchRecord.Jobs)
42     Записывает в jr.SelfID значение RecordID::fromBatchJob(recordID.Batch(), j)
43     Операция — j++
46   Возвращает recordID
48 Иначе
50   Возвращает RecordID()
```

<a id="sym-824940"></a>

## SessionRecord::EditBatchRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightRecord.cpp, строка 55 · function

```
bool SessionRecord::EditBatchRecord(RecordID RecId,BatchRecordEditor Editor)
```

AST · строки 55–62

```
57 Если (RecId.IsBatch())
59   Возвращает Editor(Batches[RecId.Batch()])
61 Возвращает false
```

<a id="sym-824941"></a>

## SessionRecord::NewDeviceBufferRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightRecord.cpp, строка 65 · function

```
std::tuple<RecordID,bool> SessionRecord::NewDeviceBufferRecord(DeviceType DevType,DeviceBufferID BufferID,const DeviceBufferRecord & Record)
```

AST · строки 65–102

```
68 Объявляет — auto found = BufferFromDeviceBufferIDActive[(int32) DevType].find(BufferID);
69 Если (found == BufferFromDeviceBufferIDActive[(int32) DevType].end())
72   Объявляет — RecordID recordID = RecordID::fromBuffer(Record.DevType, DeviceBuffers[(uint32) Record.DevType].size());
74   Вызывает BufferFromDeviceBufferIDActive[(int32) DevType].insert({ BufferID, recordID })
76   Вызывает DeviceBuffers[(uint32)Record.DevType].emplace_back(std::move(Record))
78   Вызывает BufferFromHash.insert({ Record.HashValue, recordID })
80   Возвращает { recordID, true }
82 Иначе
84   Объявляет — auto& r = DeviceBuffers[(uint32)Record.DevType][found->second.Buffer()];
85   Если (r.HashValue != Record.HashValue)
88     Записывает в r.PrevHashValue значение r.HashValue
89     Записывает в r.HashValue значение Record.HashValue
90     Записывает в r.bLeaked значение false
93     Вызывает BufferFromHash.insert({ r.HashValue, found->second })
95     Возвращает { found->second, false }
97   Иначе
99     Возвращает { RecordID(), false}
```

<a id="sym-824942"></a>

## SessionRecord::EraseDeviceBufferRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightRecord.cpp, строка 104 · function

```
RecordID SessionRecord::EraseDeviceBufferRecord(DeviceType DevType,DeviceBufferID BufferID)
```

AST · строки 104–128

```
107 Объявляет — auto found = BufferFromDeviceBufferIDActive[(int32)DevType].find(BufferID);
108 Если (found == BufferFromDeviceBufferIDActive[(int32)DevType].end())
111   Возвращает RecordID()
113 Иначе
116   Объявляет — auto RecId = found->second;
118   Вызывает BufferFromDeviceBufferIDActive[(int32)DevType].erase(found)
120   Записывает в BufferFromDeviceBufferIDErased[BufferID] значение RecId
123   Записывает в DeviceBuffers[RecId.Buffer_DeviceType()][RecId.Buffer()].bErased значение true
126   Возвращает RecId
```

<a id="sym-824943"></a>

## SessionRecord::FindActiveDeviceBufferRecords

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightRecord.cpp, строка 130 · function

```
RecordIDArray SessionRecord::FindActiveDeviceBufferRecords(DeviceType DevType,const DeviceBufferIDArray & BufferIDs,RecordIDArray & LeakedBuffers)
```

AST · строки 130–157

```
132 Объявляет — RecordIDArray results;
133 Вызывает results.reserve(BufferIDs.size())
135 Объявляет — auto map = BufferFromDeviceBufferIDActive[(int32) DevType];
137 Перебор — for (auto bid : BufferIDs)
139   Объявляет — auto found = map.find(bid);
140   Если (found == map.end())
142     Вызывает results.emplace_back(RecordID())
144   Иначе
146     Вызывает results.emplace_back(found->second)
147     Вызывает map.erase(found)
151 Перебор — for (auto lid : map)
153   Вызывает LeakedBuffers.emplace_back(lid.second)
156 Возвращает results
```

<a id="sym-824944"></a>

## SessionRecord::FindDeviceBufferRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightRecord.cpp, строка 160 · function

```
RecordID SessionRecord::FindDeviceBufferRecord(DeviceBufferID BufferID) const
```

AST · строки 160–184

```
162 Объявляет — RecordFromDeviceBufferIDMap::const_iterator found;
165 Цикл — for (int32 i = 0; i < (int32) DeviceType::Count; ++i)
167   Записывает в found значение BufferFromDeviceBufferIDActive[i].find(BufferID)
168   Если (found != BufferFromDeviceBufferIDActive[i].end())
170     Возвращает found->second
175 Записывает в found значение BufferFromDeviceBufferIDErased.find(BufferID)
176 Если (found != BufferFromDeviceBufferIDErased.end())
178   Возвращает found->second
183 Возвращает RecordID()
```

<a id="sym-824945"></a>

## SessionRecord::FindDeviceBufferRecords

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightRecord.cpp, строка 186 · function

```
RecordIDArray SessionRecord::FindDeviceBufferRecords(const DeviceBufferIDArray & BufferIDs) const
```

AST · строки 186–195

```
188 Объявляет — RecordIDArray results;
189 Вызывает results.reserve(BufferIDs.size())
190 Перебор — for (auto b : BufferIDs)
192   Вызывает results.emplace_back(FindDeviceBufferRecord(b))
194 Возвращает results
```

<a id="sym-824946"></a>

## SessionRecord::FetchActiveDeviceBufferIDs

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightRecord.cpp, строка 197 · function

```
RecordIDArray SessionRecord::FetchActiveDeviceBufferIDs(DeviceType DevType) const
```

AST · строки 197–206

```
199 Объявляет — RecordIDArray results;
200 Вызывает results.reserve(BufferFromDeviceBufferIDActive[(int32) DevType].size())
201 Перебор — for (auto b : BufferFromDeviceBufferIDActive[(int32)DevType])
203   Вызывает results.emplace_back(b.second)
205 Возвращает results
```

<a id="sym-824947"></a>

## SessionRecord::FindDeviceBufferRecordFromHash

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightRecord.cpp, строка 208 · function

```
RecordID SessionRecord::FindDeviceBufferRecordFromHash(HashType InHash) const
```

AST · строки 208–218

```
211 Объявляет — auto found = BufferFromHash.find(InHash);
212 Если (found != BufferFromHash.end())
214   Возвращает found->second
217 Возвращает RecordID()
```

<a id="sym-824948"></a>

## SessionRecord::FindBlobRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightRecord.cpp, строка 221 · function

```
RecordID SessionRecord::FindBlobRecord(BlobID InBlobID) const
```

AST · строки 221–232

```
223 Объявляет — auto found = BlobFromBlobID.find(InBlobID);
224 Если (found == BlobFromBlobID.end())
226   Возвращает RecordID()
228 Иначе
230   Возвращает found->second
```

<a id="sym-824949"></a>

## SessionRecord::NewBlobRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightRecord.cpp, строка 234 · function

```
RecordID SessionRecord::NewBlobRecord(BlobID InBlobID,BlobRecordConstructor Constructor)
```

AST · строки 234–249

```
237 Объявляет — auto found = BlobFromBlobID.find(InBlobID);
238 Если (found == BlobFromBlobID.end())
240   Объявляет — RecordID recordID = RecordID::fromBlob(Blobs.size());
241   Вызывает BlobFromBlobID.insert({ InBlobID, recordID })
242   Вызывает Blobs.emplace_back(Constructor(recordID))
244   Возвращает recordID
245 Иначе
247   Возвращает RecordID()
```

<a id="sym-824950"></a>

## SessionRecord::EditBlobRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightRecord.cpp, строка 251 · function

```
bool SessionRecord::EditBlobRecord(RecordID RecId,BlobRecordEditor Editor)
```

AST · строки 251–258

```
253 Если (RecId.IsBlob())
255   Возвращает Editor(Blobs[RecId.Blob()])
257 Возвращает false
```

<a id="sym-824951"></a>

## SessionRecord::NewActionRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightRecord.cpp, строка 262 · function

```
RecordID SessionRecord::NewActionRecord(ActionID InActionID,const ActionRecord & action)
```

AST · строки 262–278

```
265 Объявляет — auto found = ActionFromActionID.find(InActionID);
266 Если (found == ActionFromActionID.end())
268   Объявляет — RecordID recordID = RecordID::fromAction(Actions.size());
269   Вызывает ActionFromActionID.insert({ InActionID, recordID })
270   Вызывает Actions.emplace_back(std::move(action))
272   Возвращает recordID
274 Иначе
276   Возвращает RecordID()
```

<a id="sym-824952"></a>

## SessionRecord::FindActionRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightRecord.cpp, строка 280 · function

```
RecordID SessionRecord::FindActionRecord(ActionID InActionID) const
```

AST · строки 280–291

```
282 Объявляет — auto found = ActionFromActionID.find(InActionID);
283 Если (found == ActionFromActionID.end())
285   Возвращает RecordID()
287 Иначе
289   Возвращает found->second
```

<a id="sym-824953"></a>

## SessionRecord::FindMixRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightRecord.cpp, строка 298 · function

```
RecordID SessionRecord::FindMixRecord(MixID MixID) const
```

AST · строки 298–309

```
300 Объявляет — auto found = RecordFromMixID.find(MixID);
301 Если (found == RecordFromMixID.end())
303   Возвращает RecordID()
305 Иначе
307   Возвращает found->second
```

<a id="sym-824954"></a>

## SessionRecord::NewMixRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightRecord.cpp, строка 311 · function

```
RecordID SessionRecord::NewMixRecord(MixID mixID,MixRecordConstructor constructor)
```

AST · строки 311–330

```
314 Объявляет — auto found = RecordFromMixID.find(mixID);
315 Если (found == RecordFromMixID.end())
317   Объявляет — RecordID recordID = RecordID::fromMix(Mixes.size());
318   Вызывает RecordFromMixID.insert({ mixID, recordID })
319   Вызывает Mixes.emplace_back(constructor(recordID))
321   Объявляет — auto& newRecord = Mixes.back();
322   Записывает в newRecord.SelfID значение recordID
324   Возвращает recordID
326 Иначе
328   Возвращает RecordID()
```

<a id="sym-824955"></a>

## SessionRecord::EditMixRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightRecord.cpp, строка 332 · function

```
bool SessionRecord::EditMixRecord(RecordID RecId,MixRecordEditor editor)
```

AST · строки 332–339

```
334 Если (RecId.IsMix())
336   Возвращает editor(Mixes[RecId.Mix()])
338 Возвращает false
```

<a id="sym-824956"></a>

## TextureGraphInsightSession::TextureGraphInsightSession

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 18 · function

```
TextureGraphInsightSession::TextureGraphInsightSession()
```

AST · строки 18–22

```
18 Инициализирует — : Record(new SessionRecord()), Cache(new LiveCache(this))
21 Пустое тело функции.
```

<a id="sym-824957"></a>

## TextureGraphInsightSession::~TextureGraphInsightSession

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 23 · function

```
TextureGraphInsightSession::~TextureGraphInsightSession()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-824958"></a>

## TextureGraphInsightSession::LiveCache::AddBlob

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 27 · function

```
void TextureGraphInsightSession::LiveCache::AddBlob(RecordID RecId,BlobPtr BlobObj)
```

Границы Ctags · строки 27–34

```
29 Если (RecId.IsBlob())
31   Вызывает check(RecId.Blob() == Blobs.size())
32   Вызывает Blobs.emplace_back(BlobEntry(BlobObj->Hash()->Value()))
```

<a id="sym-824959"></a>

## TextureGraphInsightSession::LiveCache::GetBlob

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 36 · function

```
BlobPtr TextureGraphInsightSession::LiveCache::GetBlob(RecordID RecId) const
```

Границы Ctags · строки 36–44

```
38 Если (RecId.IsBlob() && RecId.Blob() < Blobs.size())
40   Объявляет — const auto& blobEntry = Blobs[RecId.Blob()];
41   Возвращает TextureGraphEngine::GetInstance()->GetBlobber()->Find<Blob>(blobEntry).get()
43 Возвращает nullptr
```

<a id="sym-824960"></a>

## TextureGraphInsightSession::LiveCache::AddBatch

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 46 · function

```
void TextureGraphInsightSession::LiveCache::AddBatch(RecordID RecId,JobBatchPtr Batch)
```

Границы Ctags · строки 46–53

```
48 Если (RecId.IsBatch())
50   Вызывает check(RecId.Batch() == Batches.size())
51   Вызывает Batches.emplace_back(Batch)
```

<a id="sym-824961"></a>

## TextureGraphInsightSession::LiveCache::GetBatch

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 55 · function

```
JobBatchPtr TextureGraphInsightSession::LiveCache::GetBatch(RecordID RecId) const
```

Границы Ctags · строки 55–62

```
57 Если ((RecId.IsBatch() || RecId.IsJob()) && RecId.Batch() < Batches.size())
59   Возвращает Batches[RecId.Batch()].lock()
61 Возвращает nullptr
```

<a id="sym-824962"></a>

## TextureGraphInsightSession::LiveCache::AddMix

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 64 · function

```
void TextureGraphInsightSession::LiveCache::AddMix(RecordID RecId,MixPtr MixObj)
```

Границы Ctags · строки 64–71

```
66 Если (RecId.IsMix())
68   Вызывает check(RecId.Mix() == Mixes.size())
69   Вызывает Mixes.emplace_back(MixObj)
```

<a id="sym-824963"></a>

## TextureGraphInsightSession::LiveCache::GetMix

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 73 · function

```
MixPtr TextureGraphInsightSession::LiveCache::GetMix(RecordID RecId) const
```

Границы Ctags · строки 73–81

```
75 Если (RecId.IsMix() && RecId.Mix() < Mixes.size())
78   Возвращает Mixes[RecId.Mix()]
80 Возвращает nullptr
```

<a id="sym-824964"></a>

## TextureGraphInsightSession::LiveCache::GetDeviceBuffer

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 84 · function

```
DeviceBufferPtr TextureGraphInsightSession::LiveCache::GetDeviceBuffer(RecordID RecId) const
```

Границы Ctags · строки 84–151

```
86 Если (RecId.IsBuffer())
88   Объявляет — auto BufferRecord = Session->GetRecord().GetBuffer(RecId);
89   Объявляет — auto SourceBlob = BufferRecord.SourceID;
90   Объявляет — auto SourceBlobPtr = GetBlob(SourceBlob);
91   Объявляет — auto Hash = BufferRecord.HashValue;
92   Если (SourceBlobPtr)
93     Записывает в Hash значение SourceBlobPtr->Hash()->Value()
96   Объявляет — auto Dev = TextureGraphEngine::GetInstance()->GetDeviceManager()->GetDevice(RecId.Buffer_DeviceType());
97   Объявляет — auto Buffer = Dev->Find(Hash, false);
100   Если (!Buffer)
101     Если (BufferRecord.PrevHashValue != 0)
103       Записывает в Buffer значение Dev->Find(BufferRecord.PrevHashValue, false)
107   Цикл — for (int32 i = RecId.Buffer_DeviceType() + 1; i < (int32) DeviceType::Count; i++)
109     Записывает в Dev значение TextureGraphEngine::GetInstance()->GetDeviceManager()->GetDevice(i)
110     Если (Dev && !Buffer)
111       Записывает в Buffer значение Dev->Find(Hash, false)
112       Если (Buffer)
113         Выходит из ближайшего цикла или switch — break;
118   Если (!Buffer)
120     Объявляет — auto BlobPtr = TextureGraphEngine::GetInstance()->GetBlobber()->Find(BufferRecord.HashValue);
121     Если (BlobPtr)
122       Записывает в Buffer значение BlobPtr->GetBufferRef()
124     Иначе
126       Вызывает UE_LOGF(LogTextureGraphInsight, Log, "TextureGraphInsightActionManagerObserver::GetDeviceBuffer find the buffer from hash but no buffer")
130   Если (!Buffer)
131     Если (BufferRecord.PrevHashValue != 0)
133       Объявляет — auto blobPtr = TextureGraphEngine::GetInstance()->GetBlobber()->Find(BufferRecord.PrevHashValue);
134       Если (blobPtr)
135         Записывает в Buffer значение blobPtr->GetBufferRef()
137       Иначе
139         Вызывает UE_LOGF(LogTextureGraphInsight, Log, "TextureGraphInsightActionManagerObserver::GetDeviceBuffer find the buffer from prevHash but no buffer")
142     Иначе
144       Вызывает UE_LOGF(LogTextureGraphInsight, Log, "TextureGraphInsightActionManagerObserver::GetDeviceBuffer cannot find the buffer in the cache, missing second hash")
148   Возвращает Buffer
150 Возвращает nullptr
```

<a id="sym-824965"></a>

## TextureGraphInsightSession::EngineCreated

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 153 · function

```
void TextureGraphInsightSession::EngineCreated()
```

AST · строки 153–166

```
155 Если (TextureGraphEngine::IsTestMode())
156   Завершает вызов без значения
158 Вызывает UE_LOGF(LogTextureGraphInsight, Log, "TextureGraphInsightActionManagerObserver::EngineCreated")
161 Объявляет — RecordIDArray addedRecordIDs;
162 Цикл — for (int32 i = 0; i < (int32) DeviceType::Count; ++i)
163   Вызывает ParseDeviceBuffersCache((DeviceType)i, addedRecordIDs)
165 Вызывает EmitOnEngineReset(true)
```

<a id="sym-824966"></a>

## TextureGraphInsightSession::EngineDestroyed

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 168 · function

```
void TextureGraphInsightSession::EngineDestroyed()
```

AST · строки 168–183

```
170 Если (TextureGraphEngine::IsTestMode())
171   Завершает вызов без значения
173 Вызывает UE_LOGF(LogTextureGraphInsight, Log, "TextureGraphInsightActionManagerObserver::EngineDestroyed")
177 Объявляет — std::lock_guard<std::mutex> Lock(RecordMutex);
178 Записывает в Record значение std::make_shared<SessionRecord>()
179 Записывает в Cache значение std::make_shared<LiveCache>(this)
182 Вызывает EmitOnEngineReset(false)
```

<a id="sym-824967"></a>

## TextureGraphInsightSession::EmitOnEngineReset

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 185 · function

```
void TextureGraphInsightSession::EmitOnEngineReset(bool createOrDestroy)
```

AST · строки 185–198

```
187 Объявляет — int32 PrevEngineID = EngineID;
188 Если (createOrDestroy)
190   Записывает в EngineID значение abs(PrevEngineID) + 1
192 Иначе
194   Записывает в EngineID значение -abs(PrevEngineID)
197 Вызывает OnEngineResetEvent.Broadcast(EngineID)
```

<a id="sym-824968"></a>

## TextureGraphInsightSession::ParseDeviceBuffersCache

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 200 · function

```
uint32 TextureGraphInsightSession::ParseDeviceBuffersCache(DeviceType DevType,RecordIDArray & AddedBufferIDs)
```

AST · строки 200–281

```
202 Объявляет — uint32 NumNewBuffers = 0;
204 Объявляет — auto DevIndex = (int32) DevType;
205 Объявляет — auto Dev = TextureGraphEngine::GetInstance()->GetDeviceManager()->GetDevice(DevType);
206 Если (Dev)
208   Объявляет — auto Version = Dev->GetObserverSource()->GetVersion();
209   Если (Version > GetCache().DeviceCacheVersions[DevIndex])
211     Записывает в GetCache().DeviceCacheVersions[DevIndex] значение Version
213     Объявляет — auto NumBuffers = Dev->GetNumDeviceBuffersUsed();
214     Объявляет — DeviceObserverSource::HashArray buffers(NumBuffers, 0);
215     Объявляет — DeviceObserverSource::HashNDescArray hashNDescs(NumBuffers);
216     Вызывает Dev->TraverseBufferCache([this,&buffers, &hashNDescs](const DeviceBufferPtr& buffer, uint32 index) { auto& Entry = hashNDescs[index]; Entry.Raw = (uint64)buffer.get(); Entry.First = buffer->Hash()->Value(); Entry.Second = buffer->Descriptor(); buffers[index] = Entry.Raw; })
226     Если (buffers.size())
229       Объявляет — RecordIDArray LeakedRecIds;
231       Объявляет — auto BufferRecordIDs = GetRecord().FindActiveDeviceBufferRecords(DevType, buffers, LeakedRecIds);
234       Цикл — for (auto i = 0; i < BufferRecordIDs.size(); ++i)
236         Объявляет — auto& RecId = BufferRecordIDs[i];
237         Если (RecId.IsBuffer() && (RecId.Buffer_DeviceType() == DevIndex))
240           Объявляет — auto& BuffRecord = GetRecord().GetBuffer(RecId);
241           Записывает в BuffRecord.Rank значение i
242           Записывает в BuffRecord.bLeaked значение false
244         Иначе
246           Объявляет — DeviceBufferRecord DevBufferRec;
247           Записывает в DevBufferRec.DevType значение DevType
248           Записывает в DevBufferRec.ID значение hashNDescs[i].Raw
249           Записывает в DevBufferRec.HashValue значение hashNDescs[i].First
250           Записывает в DevBufferRec.Descriptor значение hashNDescs[i].Second
252           Записывает в DevBufferRec.bLeaked значение true
253           Записывает в DevBufferRec.Rank значение i
254           Объявляет — bool bAdded = false;
255           Записывает в std::tie(RecId, bAdded) значение GetRecord().NewDeviceBufferRecord(DevType, DevBufferRec.ID, DevBufferRec)
257           Если (bAdded)
258             Вызывает AddedBufferIDs.emplace_back(RecId)
260           Операция — ++NumNewBuffers
264       Перебор — for (auto lid : LeakedRecIds)
266         Объявляет — auto& BufferRecord = GetRecord().GetBuffer(lid);
267         Записывает в BufferRecord.bLeaked значение true
268         Записывает в BufferRecord.Rank значение -1
274 Если (NumNewBuffers)
276   Объявляет — auto t = Device::DeviceType_Names(DevType);
277   Вызывает UE_LOGF(LogTextureGraphInsight, VeryVerbose, "TextureGraphInsightSession::ParseDeviceBuffersCache[%ls]: %d new unknown buffers", *t, NumNewBuffers)
280 Возвращает NumNewBuffers
```

<a id="sym-824969"></a>

## TextureGraphInsightSession::ParseDeviceBuffersCache::__anon878231080102

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 217 · function

```
TextureGraphInsightSession::ParseDeviceBuffersCache::__anon878231080102(const DeviceBufferPtr& buffer, uint32 index)
```

Лямбда AST · строки 217–224

```
216 Захват лямбды — [this,&buffers, &hashNDescs]
218 Объявляет — auto& Entry = hashNDescs[index];
219 Записывает в Entry.Raw значение (uint64)buffer.get()
220 Записывает в Entry.First значение buffer->Hash()->Value()
221 Записывает в Entry.Second значение buffer->Descriptor()
223 Записывает в buffers[index] значение Entry.Raw
```

<a id="sym-824970"></a>

## TextureGraphInsightSession::DeviceBuffersUpdated

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 283 · function

```
void TextureGraphInsightSession::DeviceBuffersUpdated(DeviceType DevType,TextureGraphInsightDeviceObserver::HashNDescArray && AddedBuffers,TextureGraphInsightDeviceObserver::HashArray && RemovedBuffers)
```

AST · строки 283–346

```
285 Объявляет — RecordIDArray AddedRecIds;
286 Перебор — for (auto& AddedBuffer : AddedBuffers)
288   Объявляет — DeviceBufferRecord DevBuffRec;
289   Записывает в DevBuffRec.DevType значение DevType
290   Записывает в DevBuffRec.ID значение AddedBuffer.Raw
291   Записывает в DevBuffRec.HashValue значение AddedBuffer.First
292   Записывает в DevBuffRec.Descriptor значение AddedBuffer.Second
294   Объявляет — auto key = AddedBuffer.Raw;
296   Вызывает UE_LOGF(LogTextureGraphInsight, VeryVerbose, "TextureGraphInsightSession::DeviceBuffersAdded : ptr 0x%llx - hash %llu", key, AddedBuffer.First)
298   Объявляет — RecordID RecId;
299   Объявляет — bool bAdded;
300   Записывает в std::tie(RecId, bAdded) значение GetRecord().NewDeviceBufferRecord(DevType, key, DevBuffRec)
301   Если (RecId.IsValid())
303     Если (bAdded)
305       Вызывает UE_LOGF(LogTextureGraphInsight, VeryVerbose, "TextureGraphInsightSession::DeviceBuffersAdded : %d - hash %llu", RecId.Buffer(), DevBuffRec.HashValue)
306       Вызывает AddedRecIds.emplace_back(RecId)
308     Иначе
310       Вызывает UE_LOGF(LogTextureGraphInsight, VeryVerbose, "TextureGraphInsightSession::DeviceBuffers Updated hash : %d - hash %llu", RecId.Buffer(), DevBuffRec.HashValue)
313   Иначе
315     Вызывает UE_LOGF(LogTextureGraphInsight, VeryVerbose, "TextureGraphInsightSession::DeviceBuffersAdded ERROR invalid buffer: ptr 0x%llx - hash %llu", DevBuffRec.ID, DevBuffRec.HashValue)
319 Объявляет — RecordIDArray RemovedRecIds;
320 Цикл — for (int i = 0; i < RemovedBuffers.size(); ++i)
322   Объявляет — auto bp = RemovedBuffers[i];
323   Операция — ++i
324   Объявляет — auto h = RemovedBuffers[i];
325   Операция — ++i
326   Объявляет — auto ph = RemovedBuffers[i];
328   Вызывает UE_LOGF(LogTextureGraphInsight, VeryVerbose, "TextureGraphInsightSession::DeviceBuffersRemoved : ptr 0x%llx - hash %llu - prevhash %llu", bp, h, ph)
329   Объявляет — auto RecId = GetRecord().EraseDeviceBufferRecord(DevType, bp);
330   Если (RecId.IsValid())
332     Вызывает UE_LOGF(LogTextureGraphInsight, VeryVerbose, "TextureGraphInsightSession::DeviceBuffersRemoved : %d", RecId.Buffer())
333     Вызывает RemovedRecIds.emplace_back(RecId)
335   Иначе
337     Вызывает UE_LOGF(LogTextureGraphInsight, VeryVerbose, "TextureGraphInsightSession::DeviceBuffersAdded ERROR invalid buffer ?")
342 Вызывает ParseDeviceBuffersCache(DevType, AddedRecIds)
344 Вызывает OnDeviceBufferAddedEvent.Broadcast(AddedRecIds)
345 Вызывает OnDeviceBufferRemovedEvent.Broadcast(RemovedRecIds)
```

<a id="sym-824971"></a>

## TextureGraphInsightSession::BlobberHashesUpdated

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 348 · function

```
void TextureGraphInsightSession::BlobberHashesUpdated(TextureGraphInsightBlobberObserver::HashArray && AddedHashes,TextureGraphInsightBlobberObserver::HashArray && RemappedHashes)
```

AST · строки 348–375

```
351 Цикл — for (auto it = AddedHashes.rbegin(); it != AddedHashes.rend(); ++it)
353   Объявляет — auto a = (*it);
361 Объявляет — int32 numRemapped = RemappedHashes.size() >> 1;
362 Цикл — for (int i = 0; i < numRemapped; ++i)
364   Вызывает UE_LOGF(LogTextureGraphInsight, VeryVerbose, "TextureGraphInsightSession::BlobberHashesUpdated::Remapped hash old %llu ==> new %llu", RemappedHashes[2 * i], RemappedHashes[2 * i + 1])
365   Объявляет — auto o = RemappedHashes[2 * i];
366   Объявляет — auto n = RemappedHashes[2 * i + 1];
367   Если (o != n)
369     Объявляет — auto RecId = RemapBlobHash(o, n);
373 Если (numRemapped)
374   Вызывает EmitOnMappedBlob()
```

<a id="sym-824972"></a>

## TextureGraphInsightSession::UpdateIdle

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 379 · function

```
void TextureGraphInsightSession::UpdateIdle()
```

Передаёт управление OnUpdateIdleEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 379–382

```
381 Вызывает OnUpdateIdleEvent.Broadcast()
```

<a id="sym-824973"></a>

## TextureGraphInsightSession::BatchAdded

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 384 · function

```
void TextureGraphInsightSession::BatchAdded(JobBatchPtr Batch)
```

Передаёт управление UE_LOGF с аргументами LogTextureGraphInsight, Log, "TextureGraphInsightSchedulerObserver::BatchAdded". Сам вызов записан как отдельная инструкция.

AST · строки 384–387

```
386 Вызывает UE_LOGF(LogTextureGraphInsight, Log, "TextureGraphInsightSchedulerObserver::BatchAdded")
```

<a id="sym-824974"></a>

## TextureGraphInsightSession::BatchDone

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 389 · function

```
void TextureGraphInsightSession::BatchDone(JobBatchPtr Batch)
```

AST · строки 389–411

```
391 Вызывает UE_LOGF(LogTextureGraphInsight, Log, "TextureGraphInsightSchedulerObserver::BatchDone")
393 Объявляет — auto recordID = Record->NewBatchRecord(Batch->GetBatchId(), [this, Batch](RecordID RecId) -> BatchRecord { return MakeBatchRecord(RecId, Batch); });
399 Если (recordID.IsValid())
402   Вызывает GetCache().AddBatch(recordID, Batch)
404   Вызывает OnBatchAddedEvent.Broadcast(recordID)
407 Если (recordID.IsValid())
409   Вызывает OnBatchDoneEvent.Broadcast(recordID)
```

<a id="sym-824975"></a>

## TextureGraphInsightSession::BatchDone::__anon878231080202

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 395 · function

```
BatchRecord TextureGraphInsightSession::BatchDone::__anon878231080202(RecordID RecId)
```

Лямбда AST · строки 395–397

```
394 Захват лямбды — [this, Batch]
396 Возвращает MakeBatchRecord(RecId, Batch)
```

<a id="sym-824976"></a>

## TextureGraphInsightSession::BatchJobsDone

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 413 · function

```
void TextureGraphInsightSession::BatchJobsDone(JobBatchPtr Batch)
```

AST · строки 413–431

```
415 Вызывает UE_LOGF(LogTextureGraphInsight, Log, "TextureGraphInsightSchedulerObserver::BatchDone")
417 Объявляет — auto recordID = GetRecord().FindBatchRecord(Batch->GetBatchId());
419 Вызывает GetRecord().EditBatchRecord(recordID, [this, Batch](BatchRecord& BufferRecord) { UpdateBatchRecord(Batch, BufferRecord); BufferRecord.bIsJobsDone = true; return true; })
427 Если (recordID.IsValid())
429   Вызывает OnBatchJobsDoneEvent.Broadcast(recordID)
```

<a id="sym-824977"></a>

## TextureGraphInsightSession::BatchJobsDone::__anon878231080302

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 421 · function

```
TextureGraphInsightSession::BatchJobsDone::__anon878231080302(BatchRecord& BufferRecord)
```

Лямбда AST · строки 421–425

```
420 Захват лямбды — [this, Batch]
422 Вызывает UpdateBatchRecord(Batch, BufferRecord)
423 Записывает в BufferRecord.bIsJobsDone значение true
424 Возвращает true
```

<a id="sym-824978"></a>

## TextureGraphInsightSession::SendToInspector

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 434 · function

```
void TextureGraphInsightSession::SendToInspector(RecordID recordID) const
```

AST · строки 434–455

```
436 Если (recordID.IsValid())
438   Если (recordID.IsBatch())
440     Вызывает OnBatchInspectedEvent.Broadcast(recordID)
442   Иначе
442     Если (recordID.IsJob())
444       Вызывает OnJobInspectedEvent.Broadcast(recordID)
446     Иначе
446       Если (recordID.IsBlob())
448         Вызывает OnBlobInspectedEvent.Broadcast(recordID)
450       Иначе
450         Если (recordID.IsBuffer())
452           Вызывает OnBufferInspectedEvent.Broadcast(recordID)
```

<a id="sym-824979"></a>

## TextureGraphInsightSession::MakeBatchRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 458 · function

```
BatchRecord TextureGraphInsightSession::MakeBatchRecord(RecordID RecId,JobBatchPtr Batch,bool isDone)
```

AST · строки 458–506

```
460 Объявляет — auto MixObj = Batch->GetCycle()->GetMix();
461 Объявляет — auto mixRid = AssociateBatchToMix(RecId, MixObj);
463 Объявляет — BatchRecord record;
464 Записывает в record.SelfID значение RecId
465 Записывает в record.BatchID значение Batch->GetBatchId()
466 Записывает в record.FrameID значение Batch->GetFrameId()
467 Записывает в record.BeginTimeMS значение Batch->GetStartTime()
468 Записывает в record.ReplayCount значение Batch->GetReplayCount()
469 Записывает в record.MixID значение mixRid
470 Записывает в record.bIsDone значение isDone
472 Записывает в record.bIsNoCache значение Batch->GetCycle()->NoCache()
473 Записывает в record.bIsFromIdle значение Batch->IsIdle()
476 Объявляет — size_t numJobs = Batch->NumJobs();
477 Вызывает record.Jobs.resize(numJobs)
478 Объявляет — std::vector<Job*> jobPtrs(numJobs, nullptr);
480 Объявляет — size_t jobIndex = 0;
482 Цикл — for (size_t j = 0; j < numJobs; ++j)
484   Объявляет — JobPtrW job = Batch->GetJobAt(j);
485   Записывает в jobPtrs[j] значение job.lock().get()
487   Объявляет — Job* generatorJobPtr = jobPtrs[j]->GeneratorJob().lock().get();
489   Если (generatorJobPtr && generatorJobPtr != jobPtrs[j])
492     Объявляет — auto genJobIdx = std::find(jobPtrs.begin(), jobPtrs.begin() + j, generatorJobPtr);
493     Если (genJobIdx == jobPtrs.end())
494       Вызывает check(false)
496     Записывает в record.Jobs[jobIndex++] значение MakeJobRecord(job, (genJobIdx - jobPtrs.begin()), -1)
498   Иначе
500     Записывает в record.Jobs[jobIndex++] значение MakeJobRecord(job, j)
505 Возвращает record
```

<a id="sym-824980"></a>

## TextureGraphInsightSession::UpdateBatchRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 508 · function

```
void TextureGraphInsightSession::UpdateBatchRecord(JobBatchPtr Batch,BatchRecord & record)
```

AST · строки 508–546

```
509 Записывает в record.BeginTimeMS значение Batch->GetStartTime()
510 Записывает в record.EndTimeMS значение Batch->GetEndTime()
511 Записывает в record.ReplayCount значение Batch->GetReplayCount()
513 Объявляет — auto cycle = Batch->GetCycle();
515 Объявляет — auto numJobs = Batch->NumJobs();
516 Цикл — for (uint64_t j = 0; j < numJobs; ++j)
518   Объявляет — JobPtrW job = Batch->GetJobAt(j);
520   Объявляет — auto& rj = record.Jobs[j];
521   Вызывает UpdateJobRecord(job, rj, record.BeginTimeMS, record.EndTimeMS)
522   Записывает в rj.bIsDone значение record.bIsDone
524   Обновляет record.NumInvalidatedTiles операцией += с rj.GetNumInvalidated()
525   Обновляет record.NumTiles операцией += с rj.GetNumTiles()
530 Вызывает record.ResultBlobs.resize((int32)TextureType::Count)
531 Если (cycle->GetNumTargets() && cycle->GetTarget(0))
533   Объявляет — TextureSet& lastRender = cycle->GetTarget(0)->GetLastRender();
534   Цикл — for (int32 tti = 0; tti < (int32)TextureType::Count; tti++)
536     Объявляет — auto BlobObj = lastRender.GetTexture(tti);
537     Если (BlobObj)
545 Вызывает EmitOnNewBlob()
```

<a id="sym-824981"></a>

## TextureGraphInsightSession::MakeJobRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 548 · function

```
JobRecord TextureGraphInsightSession::MakeJobRecord(JobPtrW job,uint32 idx,int32 phaseIdx)
```

AST · строки 548–581

```
550 Объявляет — JobRecord record;
551 Объявляет — JobPtr sjob = job.lock();
554 Записывает в record.JobIdx значение idx
555 Записывает в record.PhaseIdx значение phaseIdx
557 Записывает в record.Priority значение sjob->GetPriority()
558 Записывает в record.ReplayCount значение sjob->GetReplayCount()
560 Если (sjob->GetTiled())
561   Вызывает record.Tiles.Resize(1, 1)
564 Объявляет — auto r = sjob->GetResult();
565 Если (r)
567   Записывает в record.TexWidth значение r->GetWidth()
568   Записывает в record.TexHeight значение r->GetHeight()
570   Вызывает record.Tiles.Resize(r->Rows(), r->Cols())
573 Объявляет — auto stats = sjob->GetStats();
574 Записывает в record.BeginTimeMS значение stats.BeginNativeTime
575 Записывает в record.BeginRunTimeMS значение stats.BeginRunTime
576 Записывает в record.EndTimeMS значение stats.EndNativeTime
578 Записывает в record.TransformName значение sjob->GetTransform()->GetName()
580 Возвращает record
```

<a id="sym-824982"></a>

## TextureGraphInsightSession::UpdateJobRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 583 · function

```
void TextureGraphInsightSession::UpdateJobRecord(JobPtrW job,JobRecord & record,double batchBeginTime_ms,double batchEndTime_ms)
```

AST · строки 583–658

```
585 Объявляет — JobPtr sjob = job.lock();
587 Если (sjob->IsCulled())
588   Завершает вызов без значения
590 Записывает в record.JobHash значение sjob->Hash()->Value()
592 Объявляет — auto stats = sjob->GetStats();
594 Если (stats.BeginNativeTime < batchBeginTime_ms)
595   Записывает в record.BeginTimeMS значение batchBeginTime_ms
596 Иначе
597   Записывает в record.BeginTimeMS значение stats.BeginNativeTime
599 Если (stats.BeginRunTime == 0)
600   Записывает в record.BeginRunTimeMS значение 0
601 Иначе
602   Записывает в record.BeginRunTimeMS значение stats.BeginRunTime
604 Если (stats.EndNativeTime < record.BeginRunTimeMS)
605   Записывает в record.EndTimeMS значение record.BeginRunTimeMS
606 Иначе
606   Если (stats.EndNativeTime > batchEndTime_ms)
607     Записывает в record.EndTimeMS значение batchEndTime_ms
608   Иначе
609     Записывает в record.EndTimeMS значение stats.EndNativeTime
611 Записывает в record.ReplayCount значение sjob->GetReplayCount()
614 Если (record.ReplayCount == 0)
616   Вызывает record.InputBlobIds.clear()
617   Цикл — for (uint32_t i = 0; i < sjob->NumArgs(); ++i)
619     Объявляет — auto arg = sjob->GetArg(i);
620     Если (arg->IsBlob())
622       Объявляет — auto blobArg = std::static_pointer_cast<JobArg_Blob>(arg);
623       Объявляет — auto inputBlob = blobArg->GetBlob();
625       Если (inputBlob)
627         Вызывает record.InputBlobIds.emplace_back(FindOrCreateBlobRecord(inputBlob.get()))
628         Вызывает record.InputArgNames.emplace_back(blobArg->Target())
636 Объявляет — auto r = sjob->GetResult();
639 Если (record.ReplayCount && record.ResultBlobId.IsValid())
641   Вызывает UpdateBlobRecord(record.ResultBlobId, std::static_pointer_cast<Blob>(r.get()))
644 Иначе
644   Если (r)
646     Записывает в record.ResultBlobId значение FindOrCreateBlobRecord(std::static_pointer_cast<Blob>(r.get()), record.SelfID)
647     Записывает в record.TexWidth значение r->GetWidth()
648     Записывает в record.TexHeight значение r->GetHeight()
650     Вызывает record.Tiles.Resize(r->Rows(), r->Cols())
652     Вызывает record.Tiles.ForEach([&](uint8_t tx, uint8_t ty) { record.Tiles(tx, ty) = sjob->GetTileInvalidation(tx, ty); })
```

<a id="sym-824983"></a>

## TextureGraphInsightSession::UpdateJobRecord::__anon878231080402

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 653 · function

```
TextureGraphInsightSession::UpdateJobRecord::__anon878231080402(uint8_t tx, uint8_t ty)
```

Лямбда AST · строки 653–655

```
652 Захват лямбды — [&]
654 Записывает в record.Tiles(tx, ty) значение sjob->GetTileInvalidation(tx, ty)
```

<a id="sym-824984"></a>

## TextureGraphInsightSession::FindOrCreateBlobRecordFromHash

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 660 · function

```
RecordID TextureGraphInsightSession::FindOrCreateBlobRecordFromHash(HashType hash)
```

AST · строки 660–675

```
663 Объявляет — auto RecId = GetRecord().FindBlobRecord(hash);
664 Если (!RecId.IsValid())
666   Объявляет — auto BlobObj = TextureGraphEngine::GetInstance()->GetBlobber()->Find(hash);
667   Если (BlobObj)
669     Возвращает FindOrCreateBlobRecord(BlobObj.get())
671   Возвращает RecordID()
673 Иначе
674   Возвращает RecId
```

<a id="sym-824985"></a>

## TextureGraphInsightSession::FindOrCreateBlobRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 677 · function

```
RecordID TextureGraphInsightSession::FindOrCreateBlobRecord(BlobPtr BlobObj,RecordID sourceID)
```

AST · строки 677–724

```
679 Если (BlobObj)
681   Объявляет — auto hash = BlobObj->Hash()->Value();
682   Объявляет — auto hashIsFinal = BlobObj->Hash()->IsFinal();
685   Объявляет — auto RecId = GetRecord().FindBlobRecord(hash);
686   Если (!RecId.IsValid())
690     Записывает в RecId значение GetRecord().NewBlobRecord(hash, [this, BlobObj, sourceID](RecordID srid) { return MakeBlobRecord(srid, BlobObj, sourceID); })
697     Вызывает GetCache().AddBlob(RecId, BlobObj)
700     Вызывает NewBlobsToNotify.emplace_back(RecId)
703     Если (BlobObj->IsTiled())
705       Объявляет — TiledBlobPtr tiledBlob = std::static_pointer_cast<TiledBlob>(BlobObj);
707       Объявляет — RecordIDTiles subTiles(tiledBlob->Rows(), tiledBlob->Cols());
708       Вызывает subTiles.ForEach([&](uint8_t tx, uint8_t ty) { subTiles(tx, ty) = FindOrCreateBlobRecord(tiledBlob->GetTile(tx, ty).get(), RecId); })
713       Вызывает GetRecord().EditBlobRecord(RecId, [&](BlobRecord& rd) { EditTiledBlobRecord(rd, std::move(subTiles)); return true; })
720   Возвращает RecId
723 Возвращает RecordID()
```

<a id="sym-824986"></a>

## TextureGraphInsightSession::FindOrCreateBlobRecord::__anon878231080502

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 692 · function

```
TextureGraphInsightSession::FindOrCreateBlobRecord::__anon878231080502(RecordID srid)
```

Лямбда AST · строки 692–694

```
691 Захват лямбды — [this, BlobObj, sourceID]
693 Возвращает MakeBlobRecord(srid, BlobObj, sourceID)
```

<a id="sym-824987"></a>

## TextureGraphInsightSession::FindOrCreateBlobRecord::__anon878231080602

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 708 · function

```
TextureGraphInsightSession::FindOrCreateBlobRecord::__anon878231080602(uint8_t tx, uint8_t ty)
```

Лямбда AST · строки 708–710

```
708 Захват лямбды — [&]
709 Записывает в subTiles(tx, ty) значение FindOrCreateBlobRecord(tiledBlob->GetTile(tx, ty).get(), RecId)
```

<a id="sym-824988"></a>

## TextureGraphInsightSession::FindOrCreateBlobRecord::__anon878231080702

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 714 · function

```
TextureGraphInsightSession::FindOrCreateBlobRecord::__anon878231080702(BlobRecord& rd)
```

Лямбда AST · строки 714–717

```
713 Захват лямбды — [&]
715 Вызывает EditTiledBlobRecord(rd, std::move(subTiles))
716 Возвращает true
```

<a id="sym-824989"></a>

## TextureGraphInsightSession::RemapBlobHash

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 726 · function

```
RecordID TextureGraphInsightSession::RemapBlobHash(HashType oldHash,HashType newHash)
```

AST · строки 726–739

```
728 Объявляет — auto old_rid = GetRecord().FindBlobRecord(oldHash);
729 Объявляет — auto new_rid = GetRecord().FindBlobRecord(newHash);
730 Если (new_rid.IsValid() && old_rid.IsValid())
732   Вызывает GetRecord().EditBlobRecord(old_rid, [=](BlobRecord& BufferRecord) { BufferRecord.MappedID = new_rid; return true; })
733   Вызывает GetRecord().EditBlobRecord(new_rid, [=](BlobRecord& BufferRecord) { BufferRecord.NumMapped++; return true; })
735   Вызывает MappedBlobsToNotify.emplace_back(old_rid)
738 Возвращает old_rid
```

<a id="sym-824990"></a>

## TextureGraphInsightSession::RemapBlobHash::__anon878231080802

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 732 · function

```
TextureGraphInsightSession::RemapBlobHash::__anon878231080802(BlobRecord& BufferRecord)
```

Лямбда AST · строки 732–732

```
732 Захват лямбды — [=]
732 Записывает в BufferRecord.MappedID значение new_rid
732 Возвращает true
```

<a id="sym-824991"></a>

## TextureGraphInsightSession::RemapBlobHash::__anon878231080902

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 733 · function

```
TextureGraphInsightSession::RemapBlobHash::__anon878231080902(BlobRecord& BufferRecord)
```

Лямбда AST · строки 733–733

```
733 Захват лямбды — [=]
733 Операция — BufferRecord.NumMapped++
733 Возвращает true
```

<a id="sym-824992"></a>

## TextureGraphInsightSession::MakeBlobRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 742 · function

```
BlobRecord TextureGraphInsightSession::MakeBlobRecord(RecordID RecId,BlobPtr BlobObj,RecordID sourceID)
```

AST · строки 742–752

```
744 Объявляет — BlobRecord record;
745 Записывает в record.SourceID значение sourceID
746 Записывает в record.Name значение BlobObj->Name()
747 Записывает в record.HashValue значение BlobObj->Hash()->Value()
748 Записывает в record.TexWidth значение BlobObj->GetWidth()
749 Записывает в record.TexHeight значение BlobObj->GetHeight()
751 Возвращает record
```

<a id="sym-824993"></a>

## TextureGraphInsightSession::EditTiledBlobRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 755 · function

```
void TextureGraphInsightSession::EditTiledBlobRecord(BlobRecord & rd,const RecordIDTiles & subTiles)
```

AST · строки 755–770

```
757 Вызывает rd.TileIdxs.Resize(subTiles.Grid())
758 Цикл — for (int i = 0; i < subTiles.Grid().NumTiles(); ++i)
759   Объявляет — auto f = std::find(rd.UniqueBlobs.begin(), rd.UniqueBlobs.end(), subTiles._tiles[i].Blob());
760   Если (f == rd.UniqueBlobs.end())
762     Записывает в rd.TileIdxs._tiles[i] значение (uint8_t)rd.UniqueBlobs.size()
763     Вызывает rd.UniqueBlobs.emplace_back(subTiles._tiles[i].Blob())
765   Иначе
767     Записывает в rd.TileIdxs._tiles[i] значение (uint8_t)(f - rd.UniqueBlobs.begin())
```

<a id="sym-824994"></a>

## TextureGraphInsightSession::UpdateBlobRecord

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 772 · function

```
void TextureGraphInsightSession::UpdateBlobRecord(RecordID RecId,BlobPtr BlobObj)
```

AST · строки 772–797

```
774 Если (BlobObj && RecId.IsBlob())
776   Вызывает GetRecord().EditBlobRecord(RecId, [this, BlobObj](BlobRecord& BufferRecord) { if (!BufferRecord.IsTiled()) BufferRecord.RawBufferMemSize = BlobObj->GetBufferRef()->MemSize(); // Simply update the replay count, should be the only thing changed BufferRecord.ReplayCount = BlobObj->GetReplayCount(); // Blob is really tiled, then dispatch updates to sub tiles if (BlobObj->IsTiled() && BufferRecord.IsTiled()) { TiledBlobPtr tiledBlob = std::static_pointer_cast<TiledBlob>(BlobObj); BufferRecord.TileIdxs._grid.ForEach([&](uint32 tx, uint32 ty) { UpdateBlobRecord(BufferRecord.GetTileBlob(tx, ty), tiledBlob->GetTile(tx, ty).get()); }); } return true; })
```

<a id="sym-824995"></a>

## TextureGraphInsightSession::UpdateBlobRecord::__anon878231080a02

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 777 · function

```
TextureGraphInsightSession::UpdateBlobRecord::__anon878231080a02(BlobRecord& BufferRecord)
```

Лямбда AST · строки 777–795

```
776 Захват лямбды — [this, BlobObj]
778 Если (!BufferRecord.IsTiled())
779   Записывает в BufferRecord.RawBufferMemSize значение BlobObj->GetBufferRef()->MemSize()
782 Записывает в BufferRecord.ReplayCount значение BlobObj->GetReplayCount()
785 Если (BlobObj->IsTiled() && BufferRecord.IsTiled())
787   Объявляет — TiledBlobPtr tiledBlob = std::static_pointer_cast<TiledBlob>(BlobObj);
789   Вызывает BufferRecord.TileIdxs._grid.ForEach([&](uint32 tx, uint32 ty) { UpdateBlobRecord(BufferRecord.GetTileBlob(tx, ty), tiledBlob->GetTile(tx, ty).get()); })
794 Возвращает true
```

<a id="sym-824996"></a>

## TextureGraphInsightSession::UpdateBlobRecord::__anon878231080a02::__anon878231080b02

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 789 · function

```
TextureGraphInsightSession::UpdateBlobRecord::__anon878231080a02::__anon878231080b02(uint32 tx, uint32 ty)
```

Лямбда AST · строки 789–791

```
789 Захват лямбды — [&]
790 Вызывает UpdateBlobRecord(BufferRecord.GetTileBlob(tx, ty), tiledBlob->GetTile(tx, ty).get())
```

<a id="sym-824997"></a>

## TextureGraphInsightSession::EmitOnNewBlob

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 799 · function

```
void TextureGraphInsightSession::EmitOnNewBlob()
```

AST · строки 799–805

```
801 Объявляет — auto addedBlobs = std::move(NewBlobsToNotify);
802 Вызывает NewBlobsToNotify.clear()
804 Вызывает OnBlobAddedEvent.Broadcast(addedBlobs)
```

<a id="sym-824998"></a>

## TextureGraphInsightSession::EmitOnMappedBlob

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 807 · function

```
void TextureGraphInsightSession::EmitOnMappedBlob()
```

AST · строки 807–813

```
809 Объявляет — auto mappedBlobs = std::move(MappedBlobsToNotify);
810 Вызывает MappedBlobsToNotify.clear()
812 Вызывает OnBlobMappedEvent.Broadcast(mappedBlobs)
```

<a id="sym-824999"></a>

## TextureGraphInsightSession::ReplayBatch

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 816 · function

```
bool TextureGraphInsightSession::ReplayBatch(RecordID batchRecordID,bool captureRenderDoc)
```

AST · строки 816–831

```
819 Объявляет — auto batchPtr = GetCache().GetBatch(batchRecordID);
820 Если (batchPtr)
823   Вызывает batchPtr->ResetForReplay()
824   Вызывает batchPtr->SetCaptureRenderDoc(false)
825   Если (captureRenderDoc)
826     Вызывает TextureGraphEngine::GetInstance()->GetScheduler()->SetCaptureRenderDocNextBatch(true)
827   Вызывает TextureGraphEngine::GetInstance()->GetScheduler()->AddBatch(batchPtr)
828   Возвращает true
830 Возвращает false
```

<a id="sym-825000"></a>

## TextureGraphInsightSession::ReplayJob

Plugins/TextureGraph/Source/TextureGraphInsight/Private/Model/TextureGraphInsightSession.cpp, строка 834 · function

```
bool TextureGraphInsightSession::ReplayJob(RecordID jobRecordID,bool captureRenderDoc)
```

AST · строки 834–850

```
837 Объявляет — auto batchPtr = GetCache().GetBatch(jobRecordID);
838 Если (batchPtr)
841   Вызывает batchPtr->ResetForReplay(jobRecordID.Job())
842   Вызывает batchPtr->SetCaptureRenderDoc(false)
843   Если (captureRenderDoc)
844     Вызывает TextureGraphEngine::GetInstance()->GetScheduler()->SetCaptureRenderDocNextBatch(true)
845   Вызывает TextureGraphEngine::GetInstance()->GetScheduler()->AddBatch(batchPtr)
847   Возвращает true
849 Возвращает false
```

