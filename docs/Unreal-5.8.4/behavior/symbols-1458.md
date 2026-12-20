# Записи 1457001–1458000

[По модулям](README.md) · [Предыдущий том](symbols-1457.md) · [Следующий том](symbols-1459.md)

<a id="sym-1457001"></a>

## FOptionalCurveElement::FOptionalCurveElement

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 681 · function

```
FOptionalCurveElement::FOptionalCurveElement(float InValue)
```

AST · строки 681–684

```
682 Инициализирует — : Value(InValue) , bValid(true)
684 Пустое тело функции.
```

<a id="sym-1457002"></a>

## FOptionalCurveElement::FOptionalCurveElement

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 686 · function

```
FOptionalCurveElement::FOptionalCurveElement()
```

AST · строки 686–689

```
687 Инициализирует — : Value(0.f) , bValid(false)
689 Пустое тело функции.
```

<a id="sym-1457003"></a>

## FOptionalCurveElement::IsValid

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 691 · function

```
bool FOptionalCurveElement::IsValid() const
```

AST · строки 691–694

```
693 Возвращает bValid
```

<a id="sym-1457004"></a>

## FOptionalCurveElement::SetValue

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 696 · function

```
void FOptionalCurveElement::SetValue(float InValue)
```

AST · строки 696–700

```
698 Записывает в Value значение InValue
699 Записывает в bValid значение true
```

<a id="sym-1457005"></a>

## FOptionalCurveElement::operator =

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 702 · function

```
FOptionalCurveElement & FOptionalCurveElement::operator =(const FLiveLinkCurveElement & InCurveElement)
```

Границы Ctags · строки 702–706

```
704 Вызывает SetValue(InCurveElement.CurveValue)
705 Возвращает *this
```

<a id="sym-1457006"></a>

## operator <<

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 708 · function

```
FArchive & operator <<(FArchive & Ar,FOptionalCurveElement & InElement)
```

Границы Ctags · строки 708–714

```
710 Операция — Ar << InElement.Value
711 Операция — Ar << InElement.bValid
713 Возвращает Ar
```

<a id="sym-1457007"></a>

## FLiveLinkCurveKey::UpdateCurveKey

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 739 · prototype

```
FLiveLinkCurveIntegrationData FLiveLinkCurveKey::UpdateCurveKey(const TArray<FLiveLinkCurveElement> & CurveElements)
```

Реализация для этой записи пока не установлена.

<a id="sym-1457008"></a>

## FLiveLinkFrame::ExtendCurveData

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 780 · function

```
void FLiveLinkFrame::ExtendCurveData(int32 ExtraCurves)
```

Передаёт управление Curves.AddDefaulted с аргументами ExtraCurves. Сам вызов записан как отдельная инструкция.

AST · строки 780–783

```
782 Вызывает Curves.AddDefaulted(ExtraCurves)
```

<a id="sym-1457009"></a>

## operator <<

Source/Runtime/LiveLinkInterface/Public/LiveLinkTypes.h, строка 785 · function

```
FArchive & operator <<(FArchive & Ar,FLiveLinkFrame & InFrame)
```

Границы Ctags · строки 785–792

```
787 Операция — Ar << InFrame.Transforms
788 Операция — Ar << InFrame.Curves
789 Вызывает FLiveLinkWorldTime::StaticStruct()->SerializeItem(Ar, (void*)& InFrame.WorldTime, nullptr)
791 Возвращает Ar
```

<a id="sym-1457010"></a>

## ULiveLinkVirtualSubject::Initialize

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 34 · prototype

```
void ULiveLinkVirtualSubject::Initialize(FLiveLinkSubjectKey SubjectKey,TSubclassOf<ULiveLinkRole> Role,ILiveLinkClient * LiveLinkClient)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456594)

<a id="sym-1457011"></a>

## ULiveLinkVirtualSubject::Update

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 35 · prototype

```
void ULiveLinkVirtualSubject::Update()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456595)

<a id="sym-1457012"></a>

## ULiveLinkVirtualSubject::EvaluateFrame

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 36 · prototype

```
bool ULiveLinkVirtualSubject::EvaluateFrame(TSubclassOf<ULiveLinkRole> InDesiredRole,FLiveLinkSubjectFrameData & OutFrame)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456596)

<a id="sym-1457013"></a>

## ULiveLinkVirtualSubject::ClearFrames

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 37 · prototype

```
void ULiveLinkVirtualSubject::ClearFrames()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456597)

<a id="sym-1457014"></a>

## ULiveLinkVirtualSubject::GetSubjectKey

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 38 · function

```
FLiveLinkSubjectKey ULiveLinkVirtualSubject::GetSubjectKey() const
```

AST · строки 38–38

```
38 Возвращает SubjectKey
```

<a id="sym-1457015"></a>

## ULiveLinkVirtualSubject::GetRole

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 39 · function

```
TSubclassOf<ULiveLinkRole> ULiveLinkVirtualSubject::GetRole() const
```

AST · строки 39–39

```
39 Возвращает Role
```

<a id="sym-1457016"></a>

## ULiveLinkVirtualSubject::HasValidFrameSnapshot

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 40 · prototype

```
bool ULiveLinkVirtualSubject::HasValidFrameSnapshot() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456598)

<a id="sym-1457017"></a>

## ULiveLinkVirtualSubject::GetStaticData

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 41 · function

```
FLiveLinkStaticDataStruct & ULiveLinkVirtualSubject::GetStaticData(bool bGetOverrideData=true)
```

Границы Ctags · строки 41–41

```
41 Возвращает CurrentFrameSnapshot.StaticData
```

<a id="sym-1457018"></a>

## ULiveLinkVirtualSubject::GetStaticData

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 42 · function

```
const FLiveLinkStaticDataStruct & ULiveLinkVirtualSubject::GetStaticData() const
```

Границы Ctags · строки 42–42

```
42 Возвращает CurrentFrameSnapshot.StaticData
```

<a id="sym-1457019"></a>

## ULiveLinkVirtualSubject::GetFrameTranslators

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 43 · function

```
const TArray<ULiveLinkFrameTranslator::FWorkerSharedPtr> ULiveLinkVirtualSubject::GetFrameTranslators() const
```

AST · строки 43–43

```
43 Возвращает CurrentFrameTranslators
```

<a id="sym-1457020"></a>

## ULiveLinkVirtualSubject::GetFrameRemapper

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 44 · function

```
const ULiveLinkSubjectRemapper::FWorkerSharedPtr ULiveLinkVirtualSubject::GetFrameRemapper() const
```

AST · строки 44–44

```
44 Возвращает CurrentSubjectRemapper
```

<a id="sym-1457021"></a>

## ULiveLinkVirtualSubject::GetFrameTimes

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 45 · prototype

```
TArray<FLiveLinkTime> ULiveLinkVirtualSubject::GetFrameTimes() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456599)

<a id="sym-1457022"></a>

## ULiveLinkVirtualSubject::IsRebroadcasted

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 46 · function

```
bool ULiveLinkVirtualSubject::IsRebroadcasted() const
```

AST · строки 46–46

```
46 Возвращает bRebroadcastSubject
```

<a id="sym-1457023"></a>

## ULiveLinkVirtualSubject::HasStaticDataBeenRebroadcasted

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 47 · function

```
bool ULiveLinkVirtualSubject::HasStaticDataBeenRebroadcasted() const
```

AST · строки 47–47

```
47 Возвращает bHasStaticDataBeenRebroadcast
```

<a id="sym-1457024"></a>

## ULiveLinkVirtualSubject::SetStaticDataAsRebroadcasted

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 48 · function

```
void ULiveLinkVirtualSubject::SetStaticDataAsRebroadcasted(const bool bInSent)
```

Выполняет присваивание bHasStaticDataBeenRebroadcast из bInSent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в bHasStaticDataBeenRebroadcast значение bInSent
```

<a id="sym-1457025"></a>

## ULiveLinkVirtualSubject::IsPaused

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 49 · prototype

```
bool ULiveLinkVirtualSubject::IsPaused() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456600)

<a id="sym-1457026"></a>

## ULiveLinkVirtualSubject::PauseSubject

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 50 · prototype

```
void ULiveLinkVirtualSubject::PauseSubject()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456601)

<a id="sym-1457027"></a>

## ULiveLinkVirtualSubject::UnpauseSubject

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 51 · prototype

```
void ULiveLinkVirtualSubject::UnpauseSubject()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456602)

<a id="sym-1457028"></a>

## ULiveLinkVirtualSubject::GetFrameSnapshot

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 54 · function

```
const FLiveLinkSubjectFrameData & ULiveLinkVirtualSubject::GetFrameSnapshot() const
```

Границы Ctags · строки 54–54

```
54 Возвращает CurrentFrameSnapshot
```

<a id="sym-1457029"></a>

## ULiveLinkVirtualSubject::HasValidStaticData

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 58 · prototype

```
bool ULiveLinkVirtualSubject::HasValidStaticData() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456603)

Комментарий исходника

```
Whether snapshot has valid static data
```

<a id="sym-1457030"></a>

## ULiveLinkVirtualSubject::HasValidFrameData

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 61 · prototype

```
bool ULiveLinkVirtualSubject::HasValidFrameData() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456604)

Комментарий исходника

```
Whether snapshot has valid frame data
```

<a id="sym-1457031"></a>

## ULiveLinkVirtualSubject::PostEditChangeProperty

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 66 · prototype

```
void ULiveLinkVirtualSubject::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456613)

<a id="sym-1457032"></a>

## ULiveLinkVirtualSubject::GetClient

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 70 · function

```
ILiveLinkClient * ULiveLinkVirtualSubject::GetClient() const
```

AST · строки 70–70

```
70 Возвращает LiveLinkClient
```

<a id="sym-1457033"></a>

## ULiveLinkVirtualSubject::GetSubjects

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 73 · function

```
const TArray<FLiveLinkSubjectName> & ULiveLinkVirtualSubject::GetSubjects() const
```

Границы Ctags · строки 73–73

```
73 Возвращает Subjects
```

<a id="sym-1457034"></a>

## ULiveLinkVirtualSubject::GetTranslators

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 76 · function

```
const TArray<ULiveLinkFrameTranslator * > & ULiveLinkVirtualSubject::GetTranslators() const
```

Границы Ctags · строки 76–76

```
76 Возвращает FrameTranslators
```

<a id="sym-1457035"></a>

## ULiveLinkVirtualSubject::GetFrameData

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 79 · function

```
const FLiveLinkFrameDataStruct & ULiveLinkVirtualSubject::GetFrameData() const
```

Границы Ctags · строки 79–79

```
79 Возвращает CurrentFrameSnapshot.FrameData
```

<a id="sym-1457036"></a>

## ULiveLinkVirtualSubject::DependsOnSubject

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 82 · prototype

```
bool ULiveLinkVirtualSubject::DependsOnSubject(FName SubjectName) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456605)

Комментарий исходника

```
Returns true whether this virtual subject depends on the Subject named SubjectName
```

<a id="sym-1457037"></a>

## ULiveLinkVirtualSubject::GetDisplayName

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 85 · function

```
FText ULiveLinkVirtualSubject::GetDisplayName() const
```

Возвращает результат FText::FromName с аргументами SubjectKey.SubjectName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает FText::FromName(SubjectKey.SubjectName)
```

<a id="sym-1457038"></a>

## ULiveLinkVirtualSubject::GetRebroadcastName

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 91 · function

```
FName ULiveLinkVirtualSubject::GetRebroadcastName() const
```

AST · строки 91–94

```
93 Возвращает SubjectKey.SubjectName
```

<a id="sym-1457039"></a>

## ULiveLinkVirtualSubject::GetState

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 97 · prototype

```
ELiveLinkSubjectState ULiveLinkVirtualSubject::GetState() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456606)

Комментарий исходника

```
Get the state of the virtual subject.
```

<a id="sym-1457040"></a>

## ULiveLinkVirtualSubject::UpdateTranslatorsForThisFrame

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 107 · prototype

```
void ULiveLinkVirtualSubject::UpdateTranslatorsForThisFrame()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456607)

Комментарий исходника

```
Updates the list of translators valid for this frame
```

<a id="sym-1457041"></a>

## ULiveLinkVirtualSubject::UpdateStaticDataSnapshot

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 110 · prototype

```
void ULiveLinkVirtualSubject::UpdateStaticDataSnapshot(FLiveLinkStaticDataStruct && NewStaticData)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456608)

Комментарий исходника

```
Updates our snapshot's static data
```

<a id="sym-1457042"></a>

## ULiveLinkVirtualSubject::UpdateFrameDataSnapshot

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 113 · prototype

```
void ULiveLinkVirtualSubject::UpdateFrameDataSnapshot(FLiveLinkFrameDataStruct && NewFrameData)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456609)

Комментарий исходника

```
Updates our snapshot's frame data
```

<a id="sym-1457043"></a>

## ULiveLinkVirtualSubject::InvalidateStaticData

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 116 · prototype

```
void ULiveLinkVirtualSubject::InvalidateStaticData()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456610)

Комментарий исходника

```
Invalidates our snapshot's static data
```

<a id="sym-1457044"></a>

## ULiveLinkVirtualSubject::InvalidateFrameData

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 119 · prototype

```
void ULiveLinkVirtualSubject::InvalidateFrameData()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456611)

Комментарий исходника

```
Invalidates our snapshot's frame data
```

<a id="sym-1457045"></a>

## ULiveLinkVirtualSubject::ValidateTranslators

Source/Runtime/LiveLinkInterface/Public/LiveLinkVirtualSubject.h, строка 160 · prototype

```
bool ULiveLinkVirtualSubject::ValidateTranslators()
```

[Разбор связанной реализации](symbols-1457.md#sym-1456612)

Комментарий исходника

```
Validate that the translators on this subject match its role.
```

<a id="sym-1457046"></a>

## FSubjectMetadata::GENERATED_USTRUCT_BODY

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 26 · prototype

```
FSubjectMetadata::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1457047"></a>

## FCachedSubjectFrame::FCachedSubjectFrame

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 43 · prototype

```
GENERATED_USTRUCT_BODY () FCachedSubjectFrame::FCachedSubjectFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-1457048"></a>

## FCachedSubjectFrame::FCachedSubjectFrame

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 45 · prototype

```
FCachedSubjectFrame::FCachedSubjectFrame(const FLiveLinkSkeletonStaticData * InStaticData,const FLiveLinkAnimationFrameData * InAnimData)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456615)

<a id="sym-1457049"></a>

## FCachedSubjectFrame::~FCachedSubjectFrame

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 47 · prototype

```
FCachedSubjectFrame::~FCachedSubjectFrame()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1457050"></a>

## FCachedSubjectFrame::SetCurvesFromCache

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 49 · prototype

```
void FCachedSubjectFrame::SetCurvesFromCache(TMap<FName,float> & OutCurves) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456616)

<a id="sym-1457051"></a>

## FCachedSubjectFrame::GetCurveValueByName

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 51 · prototype

```
bool FCachedSubjectFrame::GetCurveValueByName(FName InCurveName,float & OutCurveValue) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456617)

<a id="sym-1457052"></a>

## FCachedSubjectFrame::GetSubjectMetadata

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 53 · prototype

```
void FCachedSubjectFrame::GetSubjectMetadata(FSubjectMetadata & OutSubjectMetadata) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456618)

<a id="sym-1457053"></a>

## FCachedSubjectFrame::GetNumberOfTransforms

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 55 · prototype

```
int32 FCachedSubjectFrame::GetNumberOfTransforms() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456619)

<a id="sym-1457054"></a>

## FCachedSubjectFrame::GetTransformNames

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 57 · prototype

```
void FCachedSubjectFrame::GetTransformNames(TArray<FName> & OutTransformNames) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456620)

<a id="sym-1457055"></a>

## FCachedSubjectFrame::GetTransformName

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 59 · prototype

```
void FCachedSubjectFrame::GetTransformName(const int32 InTransformIndex,FName & OutName) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456621)

<a id="sym-1457056"></a>

## FCachedSubjectFrame::GetTransformIndexFromName

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 61 · prototype

```
int32 FCachedSubjectFrame::GetTransformIndexFromName(FName InTransformName) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456622)

<a id="sym-1457057"></a>

## FCachedSubjectFrame::GetParentTransformIndex

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 63 · prototype

```
int32 FCachedSubjectFrame::GetParentTransformIndex(const int32 InTransformIndex) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456623)

<a id="sym-1457058"></a>

## FCachedSubjectFrame::GetChildTransformIndices

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 65 · prototype

```
void FCachedSubjectFrame::GetChildTransformIndices(const int32 InTransformIndex,TArray<int32> & OutChildIndices) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456624)

<a id="sym-1457059"></a>

## FCachedSubjectFrame::GetTransformParentSpace

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 67 · prototype

```
void FCachedSubjectFrame::GetTransformParentSpace(const int32 InTransformIndex,FTransform & OutTransform) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456625)

<a id="sym-1457060"></a>

## FCachedSubjectFrame::GetTransformRootSpace

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 69 · prototype

```
void FCachedSubjectFrame::GetTransformRootSpace(const int32 InTransformIndex,FTransform & OutTransform) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456626)

<a id="sym-1457061"></a>

## FCachedSubjectFrame::GetRootIndex

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 71 · prototype

```
int32 FCachedSubjectFrame::GetRootIndex() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456627)

<a id="sym-1457062"></a>

## FCachedSubjectFrame::GetSourceSkeletonData

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 73 · function

```
const FLiveLinkSkeletonStaticData & FCachedSubjectFrame::GetSourceSkeletonData() const
```

Границы Ctags · строки 73–73

```
73 Возвращает SourceSkeletonData
```

<a id="sym-1457063"></a>

## FCachedSubjectFrame::GetSourceAnimationFrameData

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 75 · function

```
const FLiveLinkAnimationFrameData & FCachedSubjectFrame::GetSourceAnimationFrameData() const
```

Границы Ctags · строки 75–75

```
75 Возвращает SourceAnimationFrameData
```

<a id="sym-1457064"></a>

## FCachedSubjectFrame::CacheCurves

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 87 · prototype

```
void FCachedSubjectFrame::CacheCurves() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456629)

<a id="sym-1457065"></a>

## FCachedSubjectFrame::IsValidTransformIndex

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 89 · prototype

```
bool FCachedSubjectFrame::IsValidTransformIndex(int32 InTransformIndex) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456630)

<a id="sym-1457066"></a>

## FLiveLinkTransform::FLiveLinkTransform

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 97 · prototype

```
GENERATED_USTRUCT_BODY () FLiveLinkTransform::FLiveLinkTransform()
```

Реализация для этой записи пока не установлена.

<a id="sym-1457067"></a>

## FLiveLinkTransform::~FLiveLinkTransform

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 99 · prototype

```
FLiveLinkTransform::~FLiveLinkTransform()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1457068"></a>

## FLiveLinkTransform::GetName

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 101 · prototype

```
void FLiveLinkTransform::GetName(FName & Name) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456632)

<a id="sym-1457069"></a>

## FLiveLinkTransform::GetTransformParentSpace

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 103 · prototype

```
void FLiveLinkTransform::GetTransformParentSpace(FTransform & OutTransform) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456633)

<a id="sym-1457070"></a>

## FLiveLinkTransform::GetTransformRootSpace

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 105 · prototype

```
void FLiveLinkTransform::GetTransformRootSpace(FTransform & OutTransform) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456634)

<a id="sym-1457071"></a>

## FLiveLinkTransform::HasParent

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 107 · prototype

```
bool FLiveLinkTransform::HasParent() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456635)

<a id="sym-1457072"></a>

## FLiveLinkTransform::GetParent

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 109 · prototype

```
void FLiveLinkTransform::GetParent(FLiveLinkTransform & OutParentTransform) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456636)

<a id="sym-1457073"></a>

## FLiveLinkTransform::GetChildCount

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 111 · prototype

```
int32 FLiveLinkTransform::GetChildCount() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456637)

<a id="sym-1457074"></a>

## FLiveLinkTransform::GetChildren

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 113 · prototype

```
void FLiveLinkTransform::GetChildren(TArray<FLiveLinkTransform> & OutChildTransforms) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456638)

<a id="sym-1457075"></a>

## FLiveLinkTransform::SetCachedFrame

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 115 · prototype

```
void FLiveLinkTransform::SetCachedFrame(TSharedPtr<FCachedSubjectFrame> InCachedFrame)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456639)

<a id="sym-1457076"></a>

## FLiveLinkTransform::SetTransformIndex

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 117 · prototype

```
void FLiveLinkTransform::SetTransformIndex(const int32 InTransformIndex)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456640)

<a id="sym-1457077"></a>

## FLiveLinkTransform::GetTransformIndex

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 119 · prototype

```
int32 FLiveLinkTransform::GetTransformIndex() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456641)

<a id="sym-1457078"></a>

## FSubjectFrameHandle::FSubjectFrameHandle

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 131 · prototype

```
GENERATED_USTRUCT_BODY () FSubjectFrameHandle::FSubjectFrameHandle()
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1457079"></a>

## FSubjectFrameHandle::~FSubjectFrameHandle

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 133 · prototype

```
FSubjectFrameHandle::~FSubjectFrameHandle()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1457080"></a>

## FSubjectFrameHandle::GetCurves

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 135 · prototype

```
void FSubjectFrameHandle::GetCurves(TMap<FName,float> & OutCurves) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456642)

<a id="sym-1457081"></a>

## FSubjectFrameHandle::GetCurveValueByName

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 137 · prototype

```
bool FSubjectFrameHandle::GetCurveValueByName(FName CurveName,float & CurveValue) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456643)

<a id="sym-1457082"></a>

## FSubjectFrameHandle::GetSubjectMetadata

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 139 · prototype

```
void FSubjectFrameHandle::GetSubjectMetadata(FSubjectMetadata & OutMetadata) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456644)

<a id="sym-1457083"></a>

## FSubjectFrameHandle::GetNumberOfTransforms

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 141 · prototype

```
int32 FSubjectFrameHandle::GetNumberOfTransforms() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456645)

<a id="sym-1457084"></a>

## FSubjectFrameHandle::GetTransformNames

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 143 · prototype

```
void FSubjectFrameHandle::GetTransformNames(TArray<FName> & OutTransformNames) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456646)

<a id="sym-1457085"></a>

## FSubjectFrameHandle::GetRootTransform

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 145 · prototype

```
void FSubjectFrameHandle::GetRootTransform(FLiveLinkTransform & OutLiveLinkTransform) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456647)

<a id="sym-1457086"></a>

## FSubjectFrameHandle::GetTransformByIndex

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 147 · prototype

```
void FSubjectFrameHandle::GetTransformByIndex(int32 InTransformIndex,FLiveLinkTransform & OutLiveLinkTransform) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456648)

<a id="sym-1457087"></a>

## FSubjectFrameHandle::GetTransformByName

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 149 · prototype

```
void FSubjectFrameHandle::GetTransformByName(FName InTransformName,FLiveLinkTransform & OutLiveLinkTransform) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456649)

<a id="sym-1457088"></a>

## FSubjectFrameHandle::SetCachedFrame

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 151 · prototype

```
void FSubjectFrameHandle::SetCachedFrame(TSharedPtr<FCachedSubjectFrame> InCachedFrame)
```

[Разбор связанной реализации](symbols-1457.md#sym-1456652)

<a id="sym-1457089"></a>

## FSubjectFrameHandle::GetSourceSkeletonStaticData

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 153 · prototype

```
const FLiveLinkSkeletonStaticData * FSubjectFrameHandle::GetSourceSkeletonStaticData() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456650)

<a id="sym-1457090"></a>

## FSubjectFrameHandle::GetSourceAnimationFrameData

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationBlueprintStructs.h, строка 155 · prototype

```
const FLiveLinkAnimationFrameData * FSubjectFrameHandle::GetSourceAnimationFrameData() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456651)

<a id="sym-1457091"></a>

## ULiveLinkAnimationRole::GetStaticDataStruct

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationRole.h, строка 29 · prototype

```
UScriptStruct * ULiveLinkAnimationRole::GetStaticDataStruct() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456653)

Комментарий исходника

```
~ Begin ULiveLinkRole interface
```

<a id="sym-1457092"></a>

## ULiveLinkAnimationRole::GetFrameDataStruct

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationRole.h, строка 30 · prototype

```
UScriptStruct * ULiveLinkAnimationRole::GetFrameDataStruct() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456654)

<a id="sym-1457093"></a>

## ULiveLinkAnimationRole::GetBlueprintDataStruct

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationRole.h, строка 31 · prototype

```
UScriptStruct * ULiveLinkAnimationRole::GetBlueprintDataStruct() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456655)

<a id="sym-1457094"></a>

## ULiveLinkAnimationRole::InitializeBlueprintData

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationRole.h, строка 33 · prototype

```
bool ULiveLinkAnimationRole::InitializeBlueprintData(const FLiveLinkSubjectFrameData & InSourceData,FLiveLinkBlueprintDataStruct & OutBlueprintData) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456656)

<a id="sym-1457095"></a>

## ULiveLinkAnimationRole::GetDisplayName

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationRole.h, строка 35 · prototype

```
FText ULiveLinkAnimationRole::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456657)

<a id="sym-1457096"></a>

## ULiveLinkAnimationRole::IsStaticDataValid

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationRole.h, строка 36 · prototype

```
bool ULiveLinkAnimationRole::IsStaticDataValid(const FLiveLinkStaticDataStruct & InStaticData,bool & bOutShouldLogWarning) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456658)

<a id="sym-1457097"></a>

## ULiveLinkAnimationRole::IsFrameDataValid

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationRole.h, строка 37 · prototype

```
bool ULiveLinkAnimationRole::IsFrameDataValid(const FLiveLinkStaticDataStruct & InStaticData,const FLiveLinkFrameDataStruct & InFrameData,bool & bOutShouldLogWarning) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456659)

<a id="sym-1457098"></a>

## FLiveLinkSkeletonStaticData::SetBoneNames

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationTypes.h, строка 20 · function

```
void FLiveLinkSkeletonStaticData::SetBoneNames(const TArray<FName> & InBoneNames)
```

Выполняет присваивание BoneNames из InBoneNames. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–20

```
20 Записывает в BoneNames значение InBoneNames
```

<a id="sym-1457099"></a>

## FLiveLinkSkeletonStaticData::GetBoneNames

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationTypes.h, строка 23 · function

```
const TArray<FName> & FLiveLinkSkeletonStaticData::GetBoneNames() const
```

Границы Ctags · строки 23–23

```
23 Возвращает BoneNames
```

<a id="sym-1457100"></a>

## FLiveLinkSkeletonStaticData::SetBoneParents

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationTypes.h, строка 26 · function

```
void FLiveLinkSkeletonStaticData::SetBoneParents(const TArray<int32> InBoneParents)
```

Выполняет присваивание BoneParents из InBoneParents. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–26

```
26 Записывает в BoneParents значение InBoneParents
```

<a id="sym-1457101"></a>

## FLiveLinkSkeletonStaticData::GetBoneParents

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationTypes.h, строка 29 · function

```
const TArray<int32> & FLiveLinkSkeletonStaticData::GetBoneParents() const
```

Границы Ctags · строки 29–29

```
29 Возвращает BoneParents
```

<a id="sym-1457102"></a>

## FLiveLinkSkeletonStaticData::FindRootBone

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationTypes.h, строка 32 · function

```
int32 FLiveLinkSkeletonStaticData::FindRootBone() const
```

AST · строки 32–32

```
32 Возвращает BoneParents.IndexOfByPredicate([](int32 BoneParent){ return BoneParent < 0; })
```

<a id="sym-1457103"></a>

## FLiveLinkSkeletonStaticData::FindRootBone::__anon487137610102

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationTypes.h, строка 32 · function

```
FLiveLinkSkeletonStaticData::FindRootBone::__anon487137610102(int32 BoneParent)
```

Лямбда AST · строки 32–32

```
32 Захват лямбды — []
32 Возвращает BoneParent < 0
```

<a id="sym-1457104"></a>

## FLiveLinkFloatAnimationFrameData::FromAnimData

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationTypes.h, строка 67 · function

```
FLiveLinkFloatAnimationFrameData FLiveLinkFloatAnimationFrameData::FromAnimData(const FLiveLinkAnimationFrameData & InAnimData)
```

AST · строки 67–78

```
69 Объявляет — FLiveLinkFloatAnimationFrameData FloatData;
71 Объявляет — const FLiveLinkBaseFrameData* BaseFrameData = &InAnimData;
72 Записывает в *dynamic_cast<FLiveLinkBaseFrameData*>(&FloatData) значение *BaseFrameData
74 Вызывает FloatData.Transforms.Reserve(InAnimData.Transforms.Num())
75 Вызывает Algo::Transform(InAnimData.Transforms, FloatData.Transforms, [](const FTransform& Transform) { return FTransform3f(Transform); })
77 Возвращает FloatData
```

<a id="sym-1457105"></a>

## FLiveLinkFloatAnimationFrameData::FromAnimData::__anon487137610202

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationTypes.h, строка 75 · function

```
FLiveLinkFloatAnimationFrameData::FromAnimData::__anon487137610202(const FTransform& Transform)
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — []
75 Возвращает FTransform3f(Transform)
```

<a id="sym-1457106"></a>

## FLiveLinkFloatAnimationFrameData::ToAnimData

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationTypes.h, строка 81 · function

```
FLiveLinkAnimationFrameData FLiveLinkFloatAnimationFrameData::ToAnimData(const FLiveLinkFloatAnimationFrameData & InFloatData)
```

AST · строки 81–92

```
83 Объявляет — FLiveLinkAnimationFrameData AnimData;
85 Объявляет — const FLiveLinkBaseFrameData* BaseFrameData = &InFloatData;
86 Записывает в *dynamic_cast<FLiveLinkBaseFrameData*>(&AnimData) значение *BaseFrameData
88 Вызывает AnimData.Transforms.Reserve(InFloatData.Transforms.Num())
89 Вызывает Algo::Transform(InFloatData.Transforms, AnimData.Transforms, [](const FTransform3f& Transform) { return FTransform(Transform); })
91 Возвращает AnimData
```

<a id="sym-1457107"></a>

## FLiveLinkFloatAnimationFrameData::ToAnimData::__anon487137610302

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkAnimationTypes.h, строка 89 · function

```
FLiveLinkFloatAnimationFrameData::ToAnimData::__anon487137610302(const FTransform3f& Transform)
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — []
89 Возвращает FTransform(Transform)
```

<a id="sym-1457108"></a>

## ULiveLinkBasicRole::GetStaticDataStruct

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkBasicRole.h, строка 26 · prototype

```
UScriptStruct * ULiveLinkBasicRole::GetStaticDataStruct() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456660)

Комментарий исходника

```
~ Begin ULiveLinkRole interface
```

<a id="sym-1457109"></a>

## ULiveLinkBasicRole::GetFrameDataStruct

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkBasicRole.h, строка 27 · prototype

```
UScriptStruct * ULiveLinkBasicRole::GetFrameDataStruct() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456661)

<a id="sym-1457110"></a>

## ULiveLinkBasicRole::GetBlueprintDataStruct

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkBasicRole.h, строка 28 · prototype

```
UScriptStruct * ULiveLinkBasicRole::GetBlueprintDataStruct() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456662)

<a id="sym-1457111"></a>

## ULiveLinkBasicRole::InitializeBlueprintData

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkBasicRole.h, строка 30 · prototype

```
bool ULiveLinkBasicRole::InitializeBlueprintData(const FLiveLinkSubjectFrameData & InSourceData,FLiveLinkBlueprintDataStruct & OutBlueprintData) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456663)

<a id="sym-1457112"></a>

## ULiveLinkBasicRole::GetDisplayName

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkBasicRole.h, строка 32 · prototype

```
FText ULiveLinkBasicRole::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456664)

<a id="sym-1457113"></a>

## ULiveLinkBasicRole::IsFrameDataValid

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkBasicRole.h, строка 33 · prototype

```
bool ULiveLinkBasicRole::IsFrameDataValid(const FLiveLinkStaticDataStruct & InStaticData,const FLiveLinkFrameDataStruct & InFrameData,bool & bOutShouldLogWarning) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456665)

<a id="sym-1457114"></a>

## ULiveLinkCameraRole::GetStaticDataStruct

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkCameraRole.h, строка 26 · prototype

```
UScriptStruct * ULiveLinkCameraRole::GetStaticDataStruct() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456666)

Комментарий исходника

```
~ Begin ULiveLinkRole interface
```

<a id="sym-1457115"></a>

## ULiveLinkCameraRole::GetFrameDataStruct

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkCameraRole.h, строка 27 · prototype

```
UScriptStruct * ULiveLinkCameraRole::GetFrameDataStruct() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456667)

<a id="sym-1457116"></a>

## ULiveLinkCameraRole::GetBlueprintDataStruct

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkCameraRole.h, строка 28 · prototype

```
UScriptStruct * ULiveLinkCameraRole::GetBlueprintDataStruct() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456668)

<a id="sym-1457117"></a>

## ULiveLinkCameraRole::InitializeBlueprintData

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkCameraRole.h, строка 30 · prototype

```
bool ULiveLinkCameraRole::InitializeBlueprintData(const FLiveLinkSubjectFrameData & InSourceData,FLiveLinkBlueprintDataStruct & OutBlueprintData) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456669)

<a id="sym-1457118"></a>

## ULiveLinkCameraRole::GetDisplayName

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkCameraRole.h, строка 32 · prototype

```
FText ULiveLinkCameraRole::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456670)

<a id="sym-1457119"></a>

## ULiveLinkCharacterRole::GetStaticDataStruct

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkCharacterRole.h, строка 24 · prototype

```
UScriptStruct * ULiveLinkCharacterRole::GetStaticDataStruct() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456671)

Комментарий исходника

```
~ Begin ULiveLinkRole interface
```

<a id="sym-1457120"></a>

## ULiveLinkCharacterRole::GetFrameDataStruct

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkCharacterRole.h, строка 25 · prototype

```
UScriptStruct * ULiveLinkCharacterRole::GetFrameDataStruct() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456672)

<a id="sym-1457121"></a>

## ULiveLinkCharacterRole::GetBlueprintDataStruct

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkCharacterRole.h, строка 26 · prototype

```
UScriptStruct * ULiveLinkCharacterRole::GetBlueprintDataStruct() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456673)

<a id="sym-1457122"></a>

## ULiveLinkCharacterRole::GetDisplayName

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkCharacterRole.h, строка 28 · prototype

```
FText ULiveLinkCharacterRole::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456674)

<a id="sym-1457123"></a>

## ULiveLinkCharacterRole::IsStaticDataValid

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkCharacterRole.h, строка 29 · prototype

```
bool ULiveLinkCharacterRole::IsStaticDataValid(const FLiveLinkStaticDataStruct & InStaticData,bool & bOutShouldLogWarning) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456675)

<a id="sym-1457124"></a>

## ULiveLinkCharacterRole::IsFrameDataValid

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkCharacterRole.h, строка 30 · prototype

```
bool ULiveLinkCharacterRole::IsFrameDataValid(const FLiveLinkStaticDataStruct & InStaticData,const FLiveLinkFrameDataStruct & InFrameData,bool & bOutShouldLogWarning) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456676)

<a id="sym-1457125"></a>

## ULiveLinkInputDeviceRole::GetStaticDataStruct

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkInputDeviceRole.h, строка 25 · prototype

```
UE_API UScriptStruct * ULiveLinkInputDeviceRole::GetStaticDataStruct() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456677)

Комментарий исходника

```
~ Begin ULiveLinkRole interface
```

<a id="sym-1457126"></a>

## ULiveLinkInputDeviceRole::GetFrameDataStruct

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkInputDeviceRole.h, строка 26 · prototype

```
UE_API UScriptStruct * ULiveLinkInputDeviceRole::GetFrameDataStruct() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456678)

<a id="sym-1457127"></a>

## ULiveLinkInputDeviceRole::GetBlueprintDataStruct

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkInputDeviceRole.h, строка 27 · prototype

```
UE_API UScriptStruct * ULiveLinkInputDeviceRole::GetBlueprintDataStruct() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456679)

<a id="sym-1457128"></a>

## ULiveLinkInputDeviceRole::InitializeBlueprintData

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkInputDeviceRole.h, строка 29 · prototype

```
UE_API bool ULiveLinkInputDeviceRole::InitializeBlueprintData(const FLiveLinkSubjectFrameData & InSourceData,FLiveLinkBlueprintDataStruct & OutBlueprintData) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456680)

<a id="sym-1457129"></a>

## ULiveLinkInputDeviceRole::GetDisplayName

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkInputDeviceRole.h, строка 31 · prototype

```
UE_API FText ULiveLinkInputDeviceRole::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456681)

<a id="sym-1457130"></a>

## ULiveLinkLightRole::GetStaticDataStruct

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkLightRole.h, строка 26 · prototype

```
UScriptStruct * ULiveLinkLightRole::GetStaticDataStruct() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456682)

Комментарий исходника

```
~ Begin ULiveLinkRole interface
```

<a id="sym-1457131"></a>

## ULiveLinkLightRole::GetFrameDataStruct

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkLightRole.h, строка 27 · prototype

```
UScriptStruct * ULiveLinkLightRole::GetFrameDataStruct() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456683)

<a id="sym-1457132"></a>

## ULiveLinkLightRole::GetBlueprintDataStruct

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkLightRole.h, строка 28 · prototype

```
UScriptStruct * ULiveLinkLightRole::GetBlueprintDataStruct() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456684)

<a id="sym-1457133"></a>

## ULiveLinkLightRole::InitializeBlueprintData

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkLightRole.h, строка 30 · prototype

```
bool ULiveLinkLightRole::InitializeBlueprintData(const FLiveLinkSubjectFrameData & InSourceData,FLiveLinkBlueprintDataStruct & OutBlueprintData) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456685)

<a id="sym-1457134"></a>

## ULiveLinkLightRole::GetDisplayName

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkLightRole.h, строка 32 · prototype

```
FText ULiveLinkLightRole::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456686)

<a id="sym-1457135"></a>

## ULiveLinkLocatorRole::GetStaticDataStruct

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkLocatorRole.h, строка 25 · prototype

```
UE_API UScriptStruct * ULiveLinkLocatorRole::GetStaticDataStruct() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456687)

Комментарий исходника

```
~ Begin ULiveLinkRole interface
```

<a id="sym-1457136"></a>

## ULiveLinkLocatorRole::GetFrameDataStruct

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkLocatorRole.h, строка 26 · prototype

```
UE_API UScriptStruct * ULiveLinkLocatorRole::GetFrameDataStruct() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456688)

<a id="sym-1457137"></a>

## ULiveLinkLocatorRole::GetBlueprintDataStruct

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkLocatorRole.h, строка 27 · prototype

```
UE_API UScriptStruct * ULiveLinkLocatorRole::GetBlueprintDataStruct() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456689)

<a id="sym-1457138"></a>

## ULiveLinkLocatorRole::InitializeBlueprintData

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkLocatorRole.h, строка 29 · prototype

```
UE_API bool ULiveLinkLocatorRole::InitializeBlueprintData(const FLiveLinkSubjectFrameData & InSourceData,FLiveLinkBlueprintDataStruct & OutBlueprintData) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456690)

<a id="sym-1457139"></a>

## ULiveLinkLocatorRole::GetDisplayName

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkLocatorRole.h, строка 31 · prototype

```
UE_API FText ULiveLinkLocatorRole::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456691)

<a id="sym-1457140"></a>

## ULiveLinkLocatorRole::IsFrameDataValid

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkLocatorRole.h, строка 32 · prototype

```
UE_API bool ULiveLinkLocatorRole::IsFrameDataValid(const FLiveLinkStaticDataStruct & InStaticData,const FLiveLinkFrameDataStruct & InFrameData,bool & bOutShouldLogWarning) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456692)

<a id="sym-1457141"></a>

## FLiveLinkLocatorStaticData::SetLocatorNames

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkLocatorTypes.h, строка 20 · function

```
void FLiveLinkLocatorStaticData::SetLocatorNames(const TArray<FName> & InLocatorNames)
```

Выполняет присваивание LocatorNames из InLocatorNames. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–20

```
20 Записывает в LocatorNames значение InLocatorNames
```

<a id="sym-1457142"></a>

## FLiveLinkLocatorStaticData::GetLocatorNames

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkLocatorTypes.h, строка 23 · function

```
const TArray<FName> & FLiveLinkLocatorStaticData::GetLocatorNames() const
```

Границы Ctags · строки 23–23

```
23 Возвращает LocatorNames
```

<a id="sym-1457143"></a>

## FLiveLinkLocatorStaticData::SetUnlabelledData

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkLocatorTypes.h, строка 26 · function

```
void FLiveLinkLocatorStaticData::SetUnlabelledData(const bool & InbUnlabelledData)
```

Выполняет присваивание bUnlabelledData из InbUnlabelledData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–26

```
26 Записывает в bUnlabelledData значение InbUnlabelledData
```

<a id="sym-1457144"></a>

## ULiveLinkTransformRole::GetStaticDataStruct

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkTransformRole.h, строка 26 · prototype

```
UScriptStruct * ULiveLinkTransformRole::GetStaticDataStruct() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456693)

Комментарий исходника

```
~ Begin ULiveLinkRole interface
```

<a id="sym-1457145"></a>

## ULiveLinkTransformRole::GetFrameDataStruct

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkTransformRole.h, строка 27 · prototype

```
UScriptStruct * ULiveLinkTransformRole::GetFrameDataStruct() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456694)

<a id="sym-1457146"></a>

## ULiveLinkTransformRole::GetBlueprintDataStruct

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkTransformRole.h, строка 28 · prototype

```
UScriptStruct * ULiveLinkTransformRole::GetBlueprintDataStruct() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456695)

<a id="sym-1457147"></a>

## ULiveLinkTransformRole::InitializeBlueprintData

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkTransformRole.h, строка 30 · prototype

```
bool ULiveLinkTransformRole::InitializeBlueprintData(const FLiveLinkSubjectFrameData & InSourceData,FLiveLinkBlueprintDataStruct & OutBlueprintData) const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456696)

<a id="sym-1457148"></a>

## ULiveLinkTransformRole::GetDisplayName

Source/Runtime/LiveLinkInterface/Public/Roles/LiveLinkTransformRole.h, строка 32 · prototype

```
FText ULiveLinkTransformRole::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1457.md#sym-1456697)

<a id="sym-1457149"></a>

## UE::LiveLink::Compression::GetConsoleVariableCompressionType

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkCompression.cpp, строка 30 · function

```
int32 UE::LiveLink::Compression::GetConsoleVariableCompressionType()
```

Возвращает результат CVarCompressionType.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает CVarCompressionType.GetValueOnAnyThread()
```

<a id="sym-1457150"></a>

## UE::LiveLink::Compression::GetConsoleVariableCompressionFlags

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkCompression.cpp, строка 35 · function

```
int32 UE::LiveLink::Compression::GetConsoleVariableCompressionFlags()
```

Возвращает результат CVarCompressionFlags.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает CVarCompressionFlags.GetValueOnAnyThread()
```

<a id="sym-1457151"></a>

## PayloadDetail::ShouldCompress

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkCompression.cpp, строка 45 · function

```
bool PayloadDetail::ShouldCompress(const FLiveLinkSerializedFrameData & InPayload,ELiveLinkPayloadCompressionType CompressionType)
```

AST · строки 45–58

```
47 Если (CompressionType == ELiveLinkPayloadCompressionType::None)
49   Возвращает false
51 Если (CompressionType == ELiveLinkPayloadCompressionType::Heuristic)
53   Возвращает UE::LiveLink::Compression::ShouldCompress(InPayload.PayloadSize)
55 Вызывает check(CompressionType == ELiveLinkPayloadCompressionType::Always)
57 Возвращает InPayload.PayloadSize > 0
```

<a id="sym-1457152"></a>

## PayloadDetail::TryCompressImpl

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkCompression.cpp, строка 60 · function

```
bool PayloadDetail::TryCompressImpl(const UScriptStruct * InEventType,const void * InEventData,FLiveLinkSerializedFrameData & InOutPayload,ELiveLinkPayloadCompressionType CompressionType)
```

AST · строки 60–98

```
62 Записывает в InOutPayload.PayloadSize значение InOutPayload.PayloadBytes.Bytes.Num()
65 Если (ShouldCompress(InOutPayload, CompressionType))
67   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LiveLink::TryCompressImpl)
69   Объявляет — TArray<uint8>& InBytes = InOutPayload.PayloadBytes.Bytes;
70   Объявляет — TArray<uint8> OutCompressedData;
72   Объявляет — FName NamedCompressionAlgo = UE::LiveLink::Compression::GetCompressionAlgorithm();
73   Объявляет — ECompressionFlags CompressFlags = UE::LiveLink::Compression::GetCompressionFlags();
74   Объявляет — int32 CompressedSize = FCompression::CompressMemoryBound(NamedCompressionAlgo, InOutPayload.PayloadSize, CompressFlags);
75   Вызывает OutCompressedData.SetNumUninitialized(CompressedSize)
77   Если (FCompression::CompressMemory(NamedCompressionAlgo, OutCompressedData.GetData(), CompressedSize, InBytes.GetData(), InBytes.Num(), CompressFlags))
79     Вызывает OutCompressedData.SetNum(CompressedSize, EAllowShrinking::No)
80     Записывает в InOutPayload.PayloadBytes.Bytes значение MoveTemp(OutCompressedData)
82     Записывает в InOutPayload.CompressionMethod значение UE::LiveLink::Compression::GetCompressionMethod(NamedCompressionAlgo)
83     Записывает в InOutPayload.CompressionBias значение UE::LiveLink::Compression::GetCompressionBias(CompressFlags)
85   Иначе
87     Вызывает UE_LOGF(LogTemp, Warning, "Unable to compress data for %ls!", *InEventType->GetName())
88     Записывает в InOutPayload.CompressionMethod значение ELiveLinkCompressionMethod::Uncompressed
91 Иначе
93   Записывает в InOutPayload.CompressionMethod значение ELiveLinkCompressionMethod::Uncompressed
97 Возвращает true
```

<a id="sym-1457153"></a>

## PayloadDetail::DecompressImpl

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkCompression.cpp, строка 100 · function

```
TOptional<TArray<uint8>> PayloadDetail::DecompressImpl(const FLiveLinkSerializedFrameData & InPayload)
```

AST · строки 100–124

```
102 Объявляет — ELiveLinkCompressionMethod CompressMethod = InPayload.CompressionMethod;
103 Если (CompressMethod != ELiveLinkCompressionMethod::Uncompressed)
105   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LiveLink::TryDecompress)
107   Объявляет — const TArray<uint8>& InBytes = InPayload.PayloadBytes.Bytes;
108   Объявляет — TArray<uint8> UncompressedData;
109   Вызывает UncompressedData.SetNumUninitialized(InPayload.PayloadSize)
111   Объявляет — ECompressionFlags CompressFlags = UE::LiveLink::Compression::GetCoreCompressionFlags(InPayload.CompressionBias);
112   Объявляет — FName CompressType = UE::LiveLink::Compression::GetCompressionAlgorithm(InPayload.CompressionMethod);
113   Если (FCompression::UncompressMemory(CompressType, UncompressedData.GetData(), UncompressedData.Num(), InBytes.GetData(), InBytes.Num(), CompressFlags))
115     Возвращает TOptional<TArray<uint8>>(MoveTemp(UncompressedData))
117   Иначе
119     Вызывает UE_LOGF(LogTemp, Warning, "Unable to uncompress data for %ls!", *InPayload.PayloadTypeName.ToString())
123 Возвращает TOptional<TArray<uint8>>{}
```

<a id="sym-1457154"></a>

## PayloadDetail::SerializeImpl

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkCompression.cpp, строка 126 · function

```
bool PayloadDetail::SerializeImpl(const UScriptStruct * InSourceEventType,const void * InSourceEventData,FLiveLinkSerializedFrameData & OutSerializedData)
```

AST · строки 126–140

```
128 Если (OutSerializedData.SerializationMethod == ELiveLinkPayloadSerializationMethod::Cbor)
130   Объявляет — FMemoryWriter Writer(OutSerializedData.PayloadBytes.Bytes);
131   Объявляет — FCborStructSerializerBackend Serializer(Writer, EStructSerializerBackendFlags::Default);
132   Вызывает FStructSerializer::Serialize(InSourceEventData, *const_cast<UScriptStruct*>(InSourceEventType), Serializer)
133   Возвращает !Writer.GetError()
136 Объявляет — FMemoryWriter Archive(OutSerializedData.PayloadBytes.Bytes);
137 Вызывает Archive.SetWantBinaryPropertySerialization(true)
138 Вызывает const_cast<UScriptStruct*>(InSourceEventType)->SerializeItem(Archive, (uint8*)InSourceEventData, nullptr)
139 Возвращает !Archive.GetError()
```

<a id="sym-1457155"></a>

## PayloadDetail::DeserializeImpl

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkCompression.cpp, строка 142 · function

```
bool PayloadDetail::DeserializeImpl(const UScriptStruct * InTargetEventType,void * InOutTargetEventData,ELiveLinkPayloadSerializationMethod SerializeMethod,const TArray<uint8> & InBytes)
```

AST · строки 142–155

```
144 Если (SerializeMethod == ELiveLinkPayloadSerializationMethod::Cbor)
146   Объявляет — FMemoryReader Reader(InBytes);
147   Объявляет — FCborStructDeserializerBackend Deserializer(Reader);
148   Возвращает FStructDeserializer::Deserialize(InOutTargetEventData, *const_cast<UScriptStruct*>(InTargetEventType), Deserializer) && !Reader.GetError()
151 Объявляет — FMemoryReader Archive(InBytes);
152 Вызывает Archive.SetWantBinaryPropertySerialization(true)
153 Вызывает const_cast<UScriptStruct*>(InTargetEventType)->SerializeItem(Archive, (uint8*)InOutTargetEventData, nullptr)
154 Возвращает !Archive.GetError()
```

<a id="sym-1457156"></a>

## PayloadDetail::DeserializeAndDecompress

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkCompression.cpp, строка 157 · function

```
bool PayloadDetail::DeserializeAndDecompress(const UScriptStruct * InTargetEventType,void * InOutTargetEventData,const FLiveLinkSerializedFrameData & InPayload)
```

AST · строки 157–168

```
159 Объявляет — TOptional<TArray<uint8>> DecompressedBytes = DecompressImpl(InPayload);
160 Объявляет — ELiveLinkCompressionMethod CompressMethod = InPayload.CompressionMethod;
162 Если (CompressMethod != ELiveLinkCompressionMethod::Uncompressed && !DecompressedBytes.IsSet())
164   Возвращает false
166 Объявляет — const TArray<uint8>& ByteStream = DecompressedBytes.IsSet() ? DecompressedBytes.GetValue() : InPayload.PayloadBytes.Bytes;
167 Возвращает DeserializeImpl(InTargetEventType, InOutTargetEventData, InPayload.SerializationMethod, ByteStream)
```

<a id="sym-1457157"></a>

## PayloadDetail::SerializePreChecks

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkCompression.cpp, строка 170 · function

```
bool PayloadDetail::SerializePreChecks(const UScriptStruct * InSourceEventType,const void * InSourceEventData,FLiveLinkSerializedFrameData & OutSerializedData)
```

AST · строки 170–176

```
172 Записывает в OutSerializedData.PayloadSize значение 0
173 Вызывает OutSerializedData.PayloadBytes.Bytes.Reset()
175 Возвращает InSourceEventType && InSourceEventData
```

<a id="sym-1457158"></a>

## PayloadDetail::DeserializePreChecks

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkCompression.cpp, строка 178 · function

```
bool PayloadDetail::DeserializePreChecks(const UScriptStruct * InEventType,void * InOutEventData,const FLiveLinkSerializedFrameData & Payload)
```

AST · строки 178–181

```
180 Возвращает InEventType && InOutEventData
```

<a id="sym-1457159"></a>

## FLiveLinkSerializedFrameData::SetPayload

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkCompression.cpp, строка 185 · function

```
bool FLiveLinkSerializedFrameData::SetPayload(const FStructOnScope & InPayload,ELiveLinkPayloadCompressionType CompressionType)
```

AST · строки 185–190

```
187 Объявляет — const UStruct* PayloadStruct = InPayload.GetStruct();
188 Вызывает check(PayloadStruct->IsA<UScriptStruct>())
189 Возвращает SetPayload((UScriptStruct*)PayloadStruct, InPayload.GetStructMemory(), CompressionType)
```

<a id="sym-1457160"></a>

## FLiveLinkSerializedFrameData::SetPayload

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkCompression.cpp, строка 192 · function

```
bool FLiveLinkSerializedFrameData::SetPayload(const UScriptStruct * InPayloadType,const void * InPayloadData,ELiveLinkPayloadCompressionType CompressionType)
```

AST · строки 192–199

```
194 Вызывает check(InPayloadType && InPayloadData)
195 Записывает в PayloadTypeName значение *InPayloadType->GetPathName()
196 Возвращает PayloadDetail::SerializePreChecks(InPayloadType, InPayloadData, *this) && PayloadDetail::SerializeImpl(InPayloadType, InPayloadData, *this) && PayloadDetail::TryCompressImpl(InPayloadType, InPayloadData, *this, CompressionType)
```

<a id="sym-1457161"></a>

## FLiveLinkSerializedFrameData::GetPayload

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkCompression.cpp, строка 201 · function

```
bool FLiveLinkSerializedFrameData::GetPayload(FStructOnScope & OutPayload) const
```

AST · строки 201–218

```
203 Объявляет — UStruct* PayloadType = nullptr;
205 Объявляет — FGCScopeGuard Guard;
206 Записывает в PayloadType значение FindObject<UStruct>(nullptr, *PayloadTypeName.ToString())
209 Если (PayloadType)
211   Вызывает OutPayload.Initialize(PayloadType)
212   Объявляет — const UStruct* PayloadStruct = OutPayload.GetStruct();
213   Вызывает check(PayloadStruct->IsA<UScriptStruct>())
214   Возвращает PayloadDetail::DeserializePreChecks((UScriptStruct*)PayloadStruct, OutPayload.GetStructMemory(), *this) && PayloadDetail::DeserializeAndDecompress((UScriptStruct*)PayloadStruct, OutPayload.GetStructMemory(), *this)
217 Возвращает false
```

<a id="sym-1457162"></a>

## FLiveLinkSerializedFrameData::GetPayload

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkCompression.cpp, строка 220 · function

```
bool FLiveLinkSerializedFrameData::GetPayload(const UScriptStruct * InPayloadType,void * InOutPayloadData) const
```

AST · строки 220–226

```
222 Вызывает check(InPayloadType && InOutPayloadData)
223 Возвращает IsTypeChildOf(InPayloadType) && PayloadDetail::DeserializePreChecks((UScriptStruct*)InPayloadType, InOutPayloadData, *this) && PayloadDetail::DeserializeAndDecompress((UScriptStruct*)InPayloadType, InOutPayloadData, *this)
```

<a id="sym-1457163"></a>

## FLiveLinkSerializedFrameData::IsTypeChildOf

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkCompression.cpp, строка 228 · function

```
bool FLiveLinkSerializedFrameData::IsTypeChildOf(const UScriptStruct * InPayloadType) const
```

AST · строки 228–232

```
230 Объявляет — const UStruct* PayloadType = FindObject<UStruct>(nullptr, *PayloadTypeName.ToString());
231 Возвращает PayloadType && InPayloadType->IsChildOf(PayloadType)
```

<a id="sym-1457164"></a>

## FLiveLinkMessageBusFrameworkModule::SupportsDynamicReloading

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkMessageBusFrameworkModule.cpp, строка 10 · function

```
bool FLiveLinkMessageBusFrameworkModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 10–13

```
12 Возвращает false
```

<a id="sym-1457165"></a>

## IMPLEMENT_MODULE

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkMessageBusFrameworkModule.cpp, строка 16 · prototype

```
IMPLEMENT_MODULE(FLiveLinkMessageBusFrameworkModule,LiveLinkMessageBusFramework)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1457166"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLiveLinkMessageBus,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1457167"></a>

## ILiveLinkProvider::CreateLiveLinkProvider

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 25 · prototype

```
TSharedPtr ILiveLinkProvider::CreateLiveLinkProvider(const FString &,FMessageEndpointBuilder &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1457168"></a>

## FTrackedAddress::FTrackedAddress

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 42 · function

```
FTrackedAddress::FTrackedAddress(FMessageAddress InAddress,bool bInSupportsCompressedPayloads)
```

AST · строки 42–46

```
43 Инициализирует — : Address(InAddress) , LastHeartbeatTime(FPlatformTime::Seconds()) , bSupportsCompressedPayloads(bInSupportsCompressedPayloads)
46 Пустое тело функции.
```

<a id="sym-1457169"></a>

## FConnectionValidator::FConnectionValidator

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 57 · function

```
FConnectionValidator::FConnectionValidator()
```

AST · строки 57–59

```
58 Инициализирует — : CutOffTime(FPlatformTime::Seconds() - CONNECTION_TIMEOUT)
59 Пустое тело функции.
```

<a id="sym-1457170"></a>

## FConnectionValidator::operator ()

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 61 · function

```
bool FConnectionValidator::operator ()(const FTrackedAddress & Connection) const
```

Результат определяет оператор >= для левого операнда Connection.LastHeartbeatTime и правого операнда CutOffTime.

AST · строки 61–61

```
61 Возвращает Connection.LastHeartbeatTime >= CutOffTime
```

<a id="sym-1457171"></a>

## FTrackedStaticData::FTrackedStaticData

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 76 · function

```
FTrackedStaticData::FTrackedStaticData()
```

AST · строки 76–78

```
77 Инициализирует — : SubjectName(NAME_None)
78 Пустое тело функции.
```

<a id="sym-1457172"></a>

## FTrackedStaticData::FTrackedStaticData

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 79 · function

```
FTrackedStaticData::FTrackedStaticData(FName InSubjectName,TWeakObjectPtr<UClass> InRoleClass,FLiveLinkStaticDataStruct InStaticData,TMap<FName,FString> && InAnnotations)
```

AST · строки 79–82

```
80 Инициализирует — : SubjectName(InSubjectName), RoleClass(InRoleClass), StaticData(MoveTemp(InStaticData)) , Annotations(MoveTemp(InAnnotations))
82 Пустое тело функции.
```

<a id="sym-1457173"></a>

## FTrackedStaticData::operator ==

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 88 · function

```
bool FTrackedStaticData::operator ==(FName InSubjectName) const
```

Результат определяет оператор == для левого операнда SubjectName и правого операнда InSubjectName.

AST · строки 88–88

```
88 Возвращает SubjectName == InSubjectName
```

<a id="sym-1457174"></a>

## FTrackedFrameData::FTrackedFrameData

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 95 · function

```
FTrackedFrameData::FTrackedFrameData()
```

AST · строки 95–97

```
96 Инициализирует — : SubjectName(NAME_None)
97 Пустое тело функции.
```

<a id="sym-1457175"></a>

## FTrackedFrameData::FTrackedFrameData

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 98 · function

```
FTrackedFrameData::FTrackedFrameData(FName InSubjectName,FLiveLinkFrameDataStruct InFrameData,TMap<FName,FString> && InAnnotations)
```

AST · строки 98–101

```
99 Инициализирует — : SubjectName(InSubjectName), FrameData(MoveTemp(InFrameData)) , Annotations(MoveTemp(InAnnotations))
101 Пустое тело функции.
```

<a id="sym-1457176"></a>

## FTrackedFrameData::operator ==

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 105 · function

```
bool FTrackedFrameData::operator ==(FName InSubjectName) const
```

Результат определяет оператор == для левого операнда SubjectName и правого операнда InSubjectName.

AST · строки 105–105

```
105 Возвращает SubjectName == InSubjectName
```

<a id="sym-1457177"></a>

## FLiveLinkProvider::ValidateConnections

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 111 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FLiveLinkProvider::ValidateConnections()
```

AST · строки 111–134

```
113 Объявляет — FConnectionValidator Validator;
115 Объявляет — TArray<FMessageAddress> RemovedConnections;
119 Вызывает ConnectedAddresses.SetNumUninitialized(Algo::RemoveIf(ConnectedAddresses, [this, &Validator, &RemovedConnections](const FTrackedAddress& Address) mutable { if (!Validator(Address)) { RemovedConnections.Add(Address.Address); return true; } return false; }))
129 Если (RemovedConnections.Num() > 0)
131   Вызывает OnConnectionsClosed(RemovedConnections)
132   Вызывает OnConnectionStatusChanged.Broadcast()
```

<a id="sym-1457178"></a>

## FLiveLinkProvider::ValidateConnections::__anonc544c6060102

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 120 · function

```
FLiveLinkProvider::ValidateConnections::__anonc544c6060102(const FTrackedAddress& Address)
```

Лямбда AST · строки 120–127

```
119 Захват лямбды — [this, &Validator, &RemovedConnections]
121 Если (!Validator(Address))
123   Вызывает RemovedConnections.Add(Address.Address)
124   Возвращает true
126 Возвращает false
```

<a id="sym-1457179"></a>

## FLiveLinkProvider::CloseConnection

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 136 · function

```
void FLiveLinkProvider::CloseConnection(FMessageAddress Address)
```

AST · строки 136–158

```
138 Объявляет — TSet<FMessageAddress> RemovedConnections;
141 Объявляет — FScopeLock Lock(&CriticalSection);
142 Вызывает ConnectedAddresses.SetNumUninitialized(Algo::RemoveIf(ConnectedAddresses, [this, Address, &RemovedConnections](const FTrackedAddress& TrackedAddress) mutable { if (TrackedAddress.Address == Address) { RemovedConnections.Add(TrackedAddress.Address); return true; } return false; }))
153 Если (RemovedConnections.Num() > 0)
155   Вызывает OnConnectionsClosed(RemovedConnections.Array())
156   Вызывает OnConnectionStatusChanged.Broadcast()
```

<a id="sym-1457180"></a>

## FLiveLinkProvider::CloseConnection::__anonc544c6060202

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 143 · function

```
FLiveLinkProvider::CloseConnection::__anonc544c6060202(const FTrackedAddress& TrackedAddress)
```

Лямбда AST · строки 143–150

```
142 Захват лямбды — [this, Address, &RemovedConnections]
144 Если (TrackedAddress.Address == Address)
146   Вызывает RemovedConnections.Add(TrackedAddress.Address)
147   Возвращает true
149 Возвращает false
```

<a id="sym-1457181"></a>

## FLiveLinkProvider::GetTrackedSubject

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 161 · function

```
FTrackedSubject & FLiveLinkProvider::GetTrackedSubject(const FName & SubjectName)
```

Возвращает результат Subjects.FindOrAdd с аргументами SubjectName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 161–164

```
163 Возвращает Subjects.FindOrAdd(SubjectName)
```

<a id="sym-1457182"></a>

## FLiveLinkProvider::SendSubject

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 167 · function

```
void FLiveLinkProvider::SendSubject(FName SubjectName,const FTrackedSubject & Subject)
```

AST · строки 167–177

```
169 Объявляет — FLiveLinkSubjectDataMessage* SubjectData = FMessageEndpoint::MakeMessage<FLiveLinkSubjectDataMessage>();
170 Записывает в SubjectData->RefSkeleton значение Subject.RefSkeleton
171 Записывает в SubjectData->SubjectName значение SubjectName
173 Объявляет — TArray<FMessageAddress> Addresses;
174 Вызывает GetFilteredAddresses(SubjectName, Addresses)
176 Вызывает MessageEndpoint->Send(SubjectData, FLiveLinkSubjectDataMessage::StaticStruct(), EMessageFlags::None, GetAnnotations(), nullptr, Addresses, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-1457183"></a>

## FLiveLinkProvider::SendSubjectFrame

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 180 · function

```
void FLiveLinkProvider::SendSubjectFrame(FName SubjectName,const FTrackedSubject & Subject)
```

AST · строки 180–193

```
182 Объявляет — FLiveLinkSubjectFrameMessage* SubjectFrame = FMessageEndpoint::MakeMessage<FLiveLinkSubjectFrameMessage>();
183 Записывает в SubjectFrame->Transforms значение Subject.Transforms
184 Записывает в SubjectFrame->SubjectName значение SubjectName
185 Записывает в SubjectFrame->Curves значение Subject.Curves
186 Записывает в SubjectFrame->MetaData значение Subject.MetaData
187 Записывает в SubjectFrame->Time значение Subject.Time
189 Объявляет — TArray<FMessageAddress> Addresses;
190 Вызывает GetFilteredAddresses(SubjectName, Addresses)
192 Вызывает MessageEndpoint->Send(SubjectFrame, FLiveLinkSubjectFrameMessage::StaticStruct(), EMessageFlags::None, GetAnnotations(), nullptr, Addresses, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-1457184"></a>

## FLiveLinkProvider::GetLastSubjectStaticDataStruct

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 195 · function

```
TPair<UClass *,FLiveLinkStaticDataStruct * > FLiveLinkProvider::GetLastSubjectStaticDataStruct(FName SubjectName)
```

AST · строки 195–210

```
197 Объявляет — FScopeLock Lock(&CriticalSection);
198 Объявляет — TPair<UClass*, FLiveLinkStaticDataStruct*> Pair = { nullptr, nullptr };
200 Если (FTrackedStaticData* TrackedStaticData = GetLastSubjectStaticData(SubjectName))
202   Если (TrackedStaticData->RoleClass.IsValid() && TrackedStaticData->StaticData.IsValid())
204     Записывает в Pair.Key значение TrackedStaticData->RoleClass.Get()
205     Записывает в Pair.Value значение &TrackedStaticData->StaticData
209 Возвращает Pair
```

<a id="sym-1457185"></a>

## FLiveLinkProvider::GetLastSubjectStaticData

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 213 · function

```
FTrackedStaticData * FLiveLinkProvider::GetLastSubjectStaticData(const FName & SubjectName)
```

Возвращает результат StaticDatas.FindByKey с аргументами SubjectName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает StaticDatas.FindByKey(SubjectName)
```

<a id="sym-1457186"></a>

## FLiveLinkProvider::GetLastSubjectFrameData

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 218 · function

```
FTrackedFrameData * FLiveLinkProvider::GetLastSubjectFrameData(const FName & SubjectName)
```

Возвращает результат FrameDatas.FindByKey с аргументами SubjectName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает FrameDatas.FindByKey(SubjectName)
```

<a id="sym-1457187"></a>

## FLiveLinkProvider::SetLastSubjectStaticData

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 223 · function

```
void FLiveLinkProvider::SetLastSubjectStaticData(FName SubjectName,TSubclassOf<ULiveLinkRole> Role,FLiveLinkStaticDataStruct && StaticData,TMap<FName,FString> && SubjectAnnotations)
```

AST · строки 223–236

```
225 Объявляет — FTrackedStaticData* Result = StaticDatas.FindByKey(SubjectName);
226 Если (Result)
228   Записывает в Result->Annotations значение MoveTemp(SubjectAnnotations)
229   Записывает в Result->StaticData значение MoveTemp(StaticData)
230   Записывает в Result->RoleClass значение Role.Get()
232 Иначе
234   Вызывает StaticDatas.Emplace(SubjectName, Role.Get(), MoveTemp(StaticData), MoveTemp(SubjectAnnotations))
```

<a id="sym-1457188"></a>

## FLiveLinkProvider::SetLastSubjectFrameData

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 238 · function

```
void FLiveLinkProvider::SetLastSubjectFrameData(FName SubjectName,FLiveLinkFrameDataStruct && FrameData,TMap<FName,FString> && SubjectAnnotations)
```

AST · строки 238–250

```
240 Объявляет — FTrackedFrameData* Result = FrameDatas.FindByKey(SubjectName);
241 Если (Result)
243   Записывает в Result->FrameData значение MoveTemp(FrameData)
244   Записывает в Result->Annotations значение MoveTemp(SubjectAnnotations)
246 Иначе
248   Вызывает FrameDatas.Emplace(SubjectName, MoveTemp(FrameData), MoveTemp(SubjectAnnotations))
```

<a id="sym-1457189"></a>

## FLiveLinkProvider::ClearTrackedSubject

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 253 · function

```
void FLiveLinkProvider::ClearTrackedSubject(const FName & SubjectName)
```

AST · строки 253–272

```
255 Вызывает Subjects.Remove(SubjectName)
257 Объявляет — const int32 FrameIndex = FrameDatas.IndexOfByKey(SubjectName);
259 Если (FrameIndex != INDEX_NONE)
261   Вызывает FrameDatas.RemoveAtSwap(FrameIndex)
264 Объявляет — const int32 StaticIndex = StaticDatas.IndexOfByKey(SubjectName);
266 Если (StaticIndex != INDEX_NONE)
268   Вызывает StaticDatas.RemoveAtSwap(StaticIndex)
271 Вызывает SubjectFrameIds.Remove(SubjectName)
```

<a id="sym-1457190"></a>

## FLiveLinkProvider::FLiveLinkProvider

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 274 · function

```
FLiveLinkProvider::FLiveLinkProvider(const FString & InProviderName)
```

AST · строки 274–280

```
275 Инициализирует — : ProviderName(InProviderName) , MachineName(FPlatformProcess::ComputerName())
278 Объявляет — FMessageEndpointBuilder EndpointBuilder = FMessageEndpoint::Builder(*InProviderName);
279 Вызывает CreateMessageEndpoint(EndpointBuilder)
```

<a id="sym-1457191"></a>

## FLiveLinkProvider::FLiveLinkProvider

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 282 · function

```
FLiveLinkProvider::FLiveLinkProvider(const FString & InProviderName,FMessageEndpointBuilder && EndpointBuilder)
```

AST · строки 282–287

```
283 Инициализирует — : ProviderName(InProviderName) , MachineName(FPlatformProcess::ComputerName())
286 Вызывает CreateMessageEndpoint(EndpointBuilder)
```

<a id="sym-1457192"></a>

## FLiveLinkProvider::FLiveLinkProvider

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 289 · function

```
FLiveLinkProvider::FLiveLinkProvider(const FString & InProviderName,bool bInCreateEndpoint)
```

AST · строки 289–298

```
290 Инициализирует — : ProviderName(InProviderName) , MachineName(FPlatformProcess::ComputerName())
293 Если (bInCreateEndpoint)
295   Объявляет — FMessageEndpointBuilder EndpointBuilder = FMessageEndpoint::Builder(*InProviderName);
296   Вызывает CreateMessageEndpoint(EndpointBuilder)
```

<a id="sym-1457193"></a>

## FLiveLinkProvider::~FLiveLinkProvider

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 300 · function

```
FLiveLinkProvider::~FLiveLinkProvider()
```

AST · строки 300–308

```
302 Если (MessageEndpoint.IsValid())
305   Вызывает MessageEndpoint->Disable()
306   Вызывает MessageEndpoint.Reset()
```

<a id="sym-1457194"></a>

## FLiveLinkProvider::UpdateSubject

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 310 · function

```
void FLiveLinkProvider::UpdateSubject(const FName & SubjectName,const TArray<FName> & BoneNames,const TArray<int32> & BoneParents)
```

AST · строки 310–320

```
312 Объявляет — FScopeLock Lock(&CriticalSection);
314 Объявляет — FTrackedSubject& Subject = GetTrackedSubject(SubjectName);
315 Вызывает Subject.RefSkeleton.SetBoneNames(BoneNames)
316 Вызывает Subject.RefSkeleton.SetBoneParents(BoneParents)
317 Вызывает Subject.Transforms.Empty()
319 Вызывает SendSubject(SubjectName, Subject)
```

<a id="sym-1457195"></a>

## FLiveLinkProvider::SendClearSubjectToConnections

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 322 · function

```
void FLiveLinkProvider::SendClearSubjectToConnections(FName SubjectName)
```

AST · строки 322–328

```
324 Объявляет — TArray<FMessageAddress> MessageAddresses;
325 Вызывает GetFilteredAddresses(SubjectName, MessageAddresses)
327 Вызывает MessageEndpoint->Send(FMessageEndpoint::MakeMessage<FLiveLinkClearSubject>(SubjectName), EMessageFlags::Reliable, GetAnnotations(), nullptr, MessageAddresses, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-1457196"></a>

## FLiveLinkProvider::GetEndpointAddress

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 330 · function

```
FMessageAddress FLiveLinkProvider::GetEndpointAddress() const
```

Возвращает результат MessageEndpoint->GetAddress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает MessageEndpoint->GetAddress()
```

<a id="sym-1457197"></a>

## FLiveLinkProvider::UpdateSubjectStaticData

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 335 · function

```
bool FLiveLinkProvider::UpdateSubjectStaticData(const FName SubjectName,TSubclassOf<ULiveLinkRole> Role,FLiveLinkStaticDataStruct && StaticData,const TMap<FName,FString> & ExtraAnnotations)
```

AST · строки 335–372

```
337 Объявляет — FScopeLock Lock(&CriticalSection);
339 Если (SubjectName == NAME_None || Role.Get() == nullptr)
341   Возвращает false
344 Если (Role->GetDefaultObject<ULiveLinkRole>()->GetStaticDataStruct() != StaticData.GetStruct())
346   Возвращает false
349 Если (GetLastSubjectStaticData(SubjectName) != nullptr)
351   Вызывает ClearSubject(SubjectName)
354 Вызывает ValidateConnections()
356 Объявляет — TMap<FName, FString> Annotations;
357 Вызывает Annotations.Add(FLiveLinkMessageAnnotation::SubjectAnnotation, SubjectName.ToString())
358 Вызывает Annotations.Add(FLiveLinkMessageAnnotation::RoleAnnotation, Role->GetName())
359 Вызывает Annotations.Append(ExtraAnnotations)
361 Если (ConnectedAddresses.Num() > 0)
363   Объявляет — TArray<FMessageAddress> Addresses;
364   Вызывает GetFilteredAddresses(SubjectName, Addresses)
366   Вызывает MessageEndpoint->Send(StaticData.CloneData(), const_cast<UScriptStruct*>(StaticData.GetStruct()), EMessageFlags::Reliable, Annotations, nullptr, Addresses, FTimespan::Zero(), FDateTime::MaxValue())
369 Вызывает SetLastSubjectStaticData(SubjectName, Role, MoveTemp(StaticData), MoveTemp(Annotations))
371 Возвращает true
```

<a id="sym-1457198"></a>

## FLiveLinkProvider::ClearSubject

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 374 · function

```
void FLiveLinkProvider::ClearSubject(const FName & SubjectName)
```

AST · строки 374–379

```
376 Объявляет — FScopeLock Lock(&CriticalSection);
378 Вызывает RemoveSubject(SubjectName)
```

<a id="sym-1457199"></a>

## FLiveLinkProvider::RemoveSubject

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 381 · function

```
void FLiveLinkProvider::RemoveSubject(const FName SubjectName)
```

AST · строки 381–387

```
383 Объявляет — FScopeLock Lock(&CriticalSection);
385 Вызывает ClearTrackedSubject(SubjectName)
386 Вызывает SendClearSubjectToConnections(SubjectName)
```

<a id="sym-1457200"></a>

## FLiveLinkProvider::UpdateSubjectFrame

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 389 · function

```
void FLiveLinkProvider::UpdateSubjectFrame(const FName & SubjectName,const TArray<FTransform> & BoneTransforms,const TArray<FLiveLinkCurveElement> & CurveData,double Time)
```

AST · строки 389–400

```
391 Объявляет — FScopeLock Lock(&CriticalSection);
393 Объявляет — FTrackedSubject& Subject = GetTrackedSubject(SubjectName);
395 Записывает в Subject.Transforms значение BoneTransforms
396 Записывает в Subject.Curves значение CurveData
397 Записывает в Subject.Time значение Time
399 Вызывает SendSubjectFrame(SubjectName, Subject)
```

<a id="sym-1457201"></a>

## FLiveLinkProvider::UpdateSubjectFrame

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 402 · function

```
void FLiveLinkProvider::UpdateSubjectFrame(const FName & SubjectName,const TArray<FTransform> & BoneTransforms,const TArray<FLiveLinkCurveElement> & CurveData,const FLiveLinkMetaData & MetaData,double Time)
```

AST · строки 402–415

```
405 Объявляет — FScopeLock Lock(&CriticalSection);
407 Объявляет — FTrackedSubject& Subject = GetTrackedSubject(SubjectName);
409 Записывает в Subject.Transforms значение BoneTransforms
410 Записывает в Subject.Curves значение CurveData
411 Записывает в Subject.MetaData значение MetaData
412 Записывает в Subject.Time значение Time
414 Вызывает SendSubjectFrame(SubjectName, Subject)
```

<a id="sym-1457202"></a>

## FLiveLinkProvider::UpdateSubjectFrameData

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 417 · function

```
bool FLiveLinkProvider::UpdateSubjectFrameData(const FName SubjectName,FLiveLinkFrameDataStruct && FrameData,const TMap<FName,FString> & ExtraAnnotations)
```

AST · строки 417–514

```
419 Объявляет — FScopeLock Lock(&CriticalSection);
421 Если (SubjectName == NAME_None)
423   Возвращает false
426 Объявляет — FTrackedStaticData* StaticData = GetLastSubjectStaticData(SubjectName);
427 Если (StaticData == nullptr)
429   Возвращает false
432 Объявляет — UClass* RoleClass = StaticData->RoleClass.Get();
433 Если (RoleClass == nullptr)
435   Возвращает false
438 Если (RoleClass->GetDefaultObject<ULiveLinkRole>()->GetFrameDataStruct() != FrameData.GetStruct())
440   Возвращает false
445 Если (FLiveLinkBaseFrameData* BaseData = FrameData.GetBaseData())
447   Объявляет — int32& NextFrameId = SubjectFrameIds.FindOrAdd(SubjectName, 0);
449   Если (BaseData->FrameId < 0)
451     Записывает в BaseData->FrameId значение NextFrameId
452     Записывает в NextFrameId значение int32(uint32(NextFrameId) + 1u)
454   Иначе
457     Записывает в NextFrameId значение FMath::Max(NextFrameId, int32(uint32(BaseData->FrameId) + 1u))
461 Вызывает ValidateConnections()
463 Объявляет — TMap<FName, FString> Annotations;
464 Вызывает Annotations.Add(FLiveLinkMessageAnnotation::SubjectAnnotation, SubjectName.ToString())
465 Вызывает Annotations.Append(ExtraAnnotations)
467 Если (ConnectedAddresses.Num() > 0)
469   Объявляет — TArray<FMessageAddress> Addresses;
470   Вызывает GetFilteredAddresses(SubjectName, Addresses)
472   Объявляет — bool bCanCompressData = CVarLiveLinkCompressAnimData.GetValueOnAnyThread() && FrameData.GetStruct() == FLiveLinkAnimationFrameData::StaticStruct();
473   Объявляет — TMap<FMessageAddress, bool> SupportsCompression;
475   Объявляет — bool bAnyClientSupportsCompression = false;
476   Перебор — for (const FMessageAddress& Address : Addresses)
478     Объявляет — FTrackedAddress* TrackedAddress = Algo::FindBy(ConnectedAddresses, Address, &FTrackedAddress::Address);
479     Вызывает check(TrackedAddress)
480     Объявляет — const bool bSupportsCompression = TrackedAddress->bSupportsCompressedPayloads;
481     Вызывает SupportsCompression.Add(Address, bSupportsCompression)
483     Записывает в bAnyClientSupportsCompression значение bAnyClientSupportsCompression || bSupportsCompression
486   Записывает в bCanCompressData значение bCanCompressData && bAnyClientSupportsCompression
488   Объявляет — FLiveLinkSerializedFrameData SerializedData;
489   Если (bCanCompressData && FrameData.GetStruct() == FLiveLinkAnimationFrameData::StaticStruct())
492     Записывает в SerializedData значение SerializeAnimationData(FrameData.Cast<FLiveLinkAnimationFrameData>())
495   Перебор — for (const FMessageAddress& Address : Addresses)
497     Объявляет — const bool bClientSupportsCompression = bCanCompressData && SupportsCompression.FindChecked(Address);
499     Если (bClientSupportsCompression)
501       Объявляет — FLiveLinkSerializedFrameData* SerializedFrameMessage = FMessageEndpoint::MakeMessage<FLiveLinkSerializedFrameData>(SerializedData);
502       Вызывает MessageEndpoint->Send(SerializedFrameMessage, FLiveLinkSerializedFrameData::StaticStruct(), EMessageFlags::None, Annotations, nullptr, { Address }, FTimespan::Zero(), FDateTime::MaxValue())
504     Иначе
506       Вызывает MessageEndpoint->Send(FrameData.CloneData(), const_cast<UScriptStruct*>(FrameData.GetStruct()), EMessageFlags::None, Annotations, nullptr, { Address }, FTimespan::Zero(), FDateTime::MaxValue())
511 Вызывает SetLastSubjectFrameData(SubjectName, MoveTemp(FrameData), MoveTemp(Annotations))
513 Возвращает true
```

<a id="sym-1457203"></a>

## FLiveLinkProvider::SerializeAnimationData

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 516 · function

```
FLiveLinkSerializedFrameData FLiveLinkProvider::SerializeAnimationData(FLiveLinkAnimationFrameData * AnimData)
```

AST · строки 516–525

```
518 Объявляет — FLiveLinkSerializedFrameData SerializedFrameData;
521 Объявляет — FLiveLinkFloatAnimationFrameData FloatTransforms = FLiveLinkFloatAnimationFrameData::FromAnimData(*AnimData);
522 Вызывает SerializedFrameData.SetTypedPayload(FloatTransforms, ELiveLinkPayloadCompressionType::Always)
524 Возвращает SerializedFrameData
```

<a id="sym-1457204"></a>

## FLiveLinkProvider::GetSupportedLiveLinkVersion

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 527 · function

```
int32 FLiveLinkProvider::GetSupportedLiveLinkVersion()
```

AST · строки 527–530

```
529 Возвращает LIVELINK_SupportedVersion
```

<a id="sym-1457205"></a>

## FLiveLinkProvider::HasConnection

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 532 · function

```
bool FLiveLinkProvider::HasConnection() const
```

AST · строки 532–546

```
534 Объявляет — FScopeLock Lock(&CriticalSection);
536 Объявляет — FConnectionValidator Validator;
538 Перебор — for (const FTrackedAddress& Connection : ConnectedAddresses)
540   Если (Validator(Connection))
542     Возвращает true
545 Возвращает false
```

<a id="sym-1457206"></a>

## FLiveLinkProvider::RegisterConnStatusChangedHandle

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 548 · function

```
FDelegateHandle FLiveLinkProvider::RegisterConnStatusChangedHandle(const FLiveLinkProviderConnectionStatusChanged::FDelegate & ConnStatusChanged)
```

Возвращает результат OnConnectionStatusChanged.Add с аргументами ConnStatusChanged. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 548–551

```
550 Возвращает OnConnectionStatusChanged.Add(ConnStatusChanged)
```

<a id="sym-1457207"></a>

## FLiveLinkProvider::UnregisterConnStatusChangedHandle

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 553 · function

```
void FLiveLinkProvider::UnregisterConnStatusChangedHandle(FDelegateHandle Handle)
```

Передаёт управление OnConnectionStatusChanged.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 553–556

```
555 Вызывает OnConnectionStatusChanged.Remove(Handle)
```

<a id="sym-1457208"></a>

## FLiveLinkProvider::HandlePingMessage

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 560 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FLiveLinkProvider::HandlePingMessage(const FLiveLinkPingMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST с фрагментами · строки 560–569

```
562 Если (Message.LiveLinkVersion < LIVELINK_SupportedVersion)
564   Вызывает UE_LOGF(LogLiveLinkMessageBus, Warning, "A unsupported version of LiveLink is trying to communicate. Requested version: '%d'. Supported version: '%d'.", Message.LiveLinkVersion, LIVELINK_SupportedVersion)
568 Вызывает MessageEndpoint->Send(FMessageEndpoint::MakeMessage<FLiveLinkPongMessage>(ProviderName, MachineName, Message.PollRequest, LIVELINK_SupportedVersion), GetAnnotations(), Context->GetSender())
```

<a id="sym-1457209"></a>

## FLiveLinkProvider::HandleConnectMessage

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 571 · function

```
void FLiveLinkProvider::HandleConnectMessage(const FLiveLinkConnectMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST с фрагментами · строки 571–623

```
573 Объявляет — FScopeLock Lock(&CriticalSection);
575 Если (Message.LiveLinkVersion < LIVELINK_SupportedVersion)
577   Вызывает UE_LOGF(LogLiveLinkMessageBus, Error, "A unsupported version of LiveLink is trying to connect. Requested version: '%d'. Supported version: '%d'.", Message.LiveLinkVersion, LIVELINK_SupportedVersion)
581 Объявляет — const FMessageAddress& ConnectionAddress = Context->GetSender();
583 Если (!ConnectedAddresses.ContainsByPredicate([=](const FTrackedAddress& Address) { return Address.Address == ConnectionAddress; }))
586   Объявляет — const bool bSupportsCompressedPayloads = Context->GetAnnotations().Contains(FLiveLinkMessageAnnotation::CompressedPayloadSupport);
587   Вызывает ConnectedAddresses.Add(FTrackedAddress(ConnectionAddress, bSupportsCompressedPayloads))
590   Перебор — for (const auto& Subject : Subjects)
592     Вызывает SendSubject(Subject.Key, Subject.Value)
593     Вызывает FPlatformProcess::Sleep(0.1f)
594     Вызывает SendSubjectFrame(Subject.Key, Subject.Value)
598   Объявляет — TArray<FMessageAddress> MessageAddress;
599   Вызывает MessageAddress.Add(ConnectionAddress)
601   Объявляет — TMap<FName, FString> Annotations = GetAnnotations();
602   Вызывает Annotations.Add(FLiveLinkMessageAnnotation::SubjectAnnotation, TEXT(""))
603   Вызывает Annotations.Add(FLiveLinkMessageAnnotation::RoleAnnotation, TEXT(""))
605   Перебор — for (const FTrackedStaticData& Data : StaticDatas)
607     Объявляет — UClass* RoleClass = Data.RoleClass.Get();
608     Вызывает Annotations.Append(Data.Annotations)
610     Вызывает MessageEndpoint->Send(Data.StaticData.CloneData(), const_cast<UScriptStruct*>(Data.StaticData.GetStruct()), EMessageFlags::Reliable, Annotations, nullptr, MessageAddress, FTimespan::Zero(), FDateTime::MaxValue())
613   Вызывает FPlatformProcess::Sleep(0.1f)
615   Перебор — for (const FTrackedFrameData& Data : FrameDatas)
617     Вызывает Annotations.Append(Data.Annotations)
618     Вызывает MessageEndpoint->Send(Data.FrameData.CloneData(), const_cast<UScriptStruct*>(Data.FrameData.GetStruct()), EMessageFlags::None, Annotations, nullptr, MessageAddress, FTimespan::Zero(), FDateTime::MaxValue())
621   Вызывает OnConnectionStatusChanged.Broadcast()
```

<a id="sym-1457210"></a>

## FLiveLinkProvider::HandleConnectMessage::__anonc544c6060302

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 583 · function

```
FLiveLinkProvider::HandleConnectMessage::__anonc544c6060302(const FTrackedAddress& Address)
```

Лямбда AST · строки 583–583

```
583 Захват лямбды — [=]
583 Возвращает Address.Address == ConnectionAddress
```

<a id="sym-1457211"></a>

## FLiveLinkProvider::HandleHeartbeat

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 625 · function

```
void FLiveLinkProvider::HandleHeartbeat(const FLiveLinkHeartbeatMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 625–637

```
627 Объявляет — FScopeLock Lock(&CriticalSection);
629 Объявляет — FTrackedAddress* TrackedAddress = ConnectedAddresses.FindByPredicate([=](const FTrackedAddress& ConAddress) { return ConAddress.Address == Context->GetSender(); });
630 Если (TrackedAddress)
632   Записывает в TrackedAddress->LastHeartbeatTime значение FPlatformTime::Seconds()
635   Вызывает MessageEndpoint->Send(FMessageEndpoint::MakeMessage<FLiveLinkHeartbeatMessage>(), GetAnnotations(), Context->GetSender())
```

<a id="sym-1457212"></a>

## FLiveLinkProvider::HandleHeartbeat::__anonc544c6060402

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 629 · function

```
FLiveLinkProvider::HandleHeartbeat::__anonc544c6060402(const FTrackedAddress& ConAddress)
```

Лямбда AST · строки 629–629

```
629 Захват лямбды — [=]
629 Возвращает ConAddress.Address == Context->GetSender()
```

<a id="sym-1457213"></a>

## ILiveLinkProvider::CreateLiveLinkProvider

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 639 · function

```
TSharedPtr<ILiveLinkProvider> ILiveLinkProvider::CreateLiveLinkProvider(const FString & ProviderName)
```

AST · строки 639–642

```
641 Возвращает MakeShareable(new FLiveLinkProvider(ProviderName))
```

<a id="sym-1457214"></a>

## FLiveLinkProvider::CreateMessageEndpoint

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 644 · function

```
void FLiveLinkProvider::CreateMessageEndpoint(FMessageEndpointBuilder & EndpointBuilder)
```

AST · строки 644–655

```
646 Записывает в MessageEndpoint значение EndpointBuilder .ReceivingOnAnyThread() .Handling<FLiveLinkPingMessage>(this, &FLiveLinkProvider::HandlePingMessage) .Handling<FLiveLinkConnectMessage>(this, &FLiveLinkProvider::HandleConnectMessage) .Handling<FLiveLinkHeartbeatMessage>(this, &FLiveLinkProvider::HandleHeartbeat) .NotificationHandling(FOnBusNotification::CreateRaw(this, &FLiveLinkProvider::OnMessageBusNotification))
654 Вызывает Subscribe<FLiveLinkPingMessage>()
```

<a id="sym-1457215"></a>

## FLiveLinkProvider::GetConnectedAddresses

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 657 · function

```
void FLiveLinkProvider::GetConnectedAddresses(TArray<FMessageAddress> & Addresses)
```

AST · строки 657–665

```
659 Вызывает ValidateConnections()
660 Вызывает Addresses.Reserve(ConnectedAddresses.Num())
661 Перебор — for (const FTrackedAddress& Address : ConnectedAddresses)
663   Вызывает Addresses.Add(Address.Address)
```

<a id="sym-1457216"></a>

## FLiveLinkProvider::GetFilteredAddresses

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 667 · function

```
void FLiveLinkProvider::GetFilteredAddresses(FName SubjectName,TArray<FMessageAddress> & Addresses)
```

AST · строки 667–675

```
669 Вызывает ValidateConnections()
670 Вызывает Addresses.Reserve(ConnectedAddresses.Num())
672 Вызывает Algo::TransformIf(ConnectedAddresses, Addresses, [this, SubjectName](const FTrackedAddress& Address){ return ShouldTransmitToSubject_AnyThread(SubjectName, Address.Address); }, [](const FTrackedAddress& Address){ return Address.Address; })
```

<a id="sym-1457217"></a>

## FLiveLinkProvider::GetFilteredAddresses::__anonc544c6060502

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 673 · function

```
FLiveLinkProvider::GetFilteredAddresses::__anonc544c6060502(const FTrackedAddress& Address)
```

Лямбда AST · строки 673–673

```
673 Захват лямбды — [this, SubjectName]
673 Возвращает ShouldTransmitToSubject_AnyThread(SubjectName, Address.Address)
```

<a id="sym-1457218"></a>

## FLiveLinkProvider::GetFilteredAddresses::__anonc544c6060602

Source/Runtime/LiveLinkMessageBusFramework/Private/LiveLinkProvider.cpp, строка 674 · function

```
FLiveLinkProvider::GetFilteredAddresses::__anonc544c6060602(const FTrackedAddress& Address)
```

Лямбда AST · строки 674–674

```
674 Захват лямбды — []
674 Возвращает Address.Address
```

<a id="sym-1457219"></a>

## FLiveLinkByteArray::Serialize

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkCompression.h, строка 17 · function

```
bool FLiveLinkByteArray::Serialize(FArchive & Ar)
```

AST · строки 17–27

```
19 Объявляет — int32 Num = Bytes.Num();
20 Операция — Ar << Num
21 Если (Ar.IsLoading())
23   Вызывает Bytes.AddUninitialized(Num)
25 Вызывает Ar.Serialize(Bytes.GetData(), Num)
26 Возвращает true
```

<a id="sym-1457220"></a>

## UE::LiveLink::Compression::GetConsoleVariableCompressionType

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkCompression.h, строка 74 · prototype

```
int32 UE::LiveLink::Compression::GetConsoleVariableCompressionType()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457149)

Комментарий исходника

```
Get the compression type from the console variable setting.
```

<a id="sym-1457221"></a>

## UE::LiveLink::Compression::GetConsoleVariableCompressionFlags

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkCompression.h, строка 77 · prototype

```
int32 UE::LiveLink::Compression::GetConsoleVariableCompressionFlags()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457150)

Комментарий исходника

```
Function to check the console variable for the compression flags. Speed vs size.
```

<a id="sym-1457222"></a>

## UE::LiveLink::Compression::ShouldCompress

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkCompression.h, строка 81 · function

```
bool UE::LiveLink::Compression::ShouldCompress(SizeType DataSize)
```

AST · строки 81–92

```
83 Операция — static_assert(std::is_integral<SizeType>::value);
84 Объявляет — const int32 CompressionLimit = 32;
85 Объявляет — const int32 MinLimit = 512;
86 Если (CompressionLimit <= 0)
88   Возвращает DataSize > MinLimit
90 Объявляет — const SizeType MaxPackageDataSizeForCompression = static_cast<SizeType>(CompressionLimit) * 1024 * 1024;
91 Возвращает DataSize > MinLimit && DataSize <= MaxPackageDataSizeForCompression
```

<a id="sym-1457223"></a>

## UE::LiveLink::Compression::GetCompressionAlgorithm

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkCompression.h, строка 95 · function

```
FName UE::LiveLink::Compression::GetCompressionAlgorithm()
```

AST · строки 95–103

```
97 Объявляет — const int32 CompressionAlgo = GetConsoleVariableCompressionType();
98 Если (CompressionAlgo == 1)
100   Возвращает NAME_Oodle
102 Возвращает NAME_Zlib
```

<a id="sym-1457224"></a>

## UE::LiveLink::Compression::GetCompressionFlags

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkCompression.h, строка 106 · function

```
ECompressionFlags UE::LiveLink::Compression::GetCompressionFlags()
```

AST · строки 106–118

```
108 Объявляет — const int32 CompressionFlags = GetConsoleVariableCompressionFlags();
109 Если (CompressionFlags == 0)
111   Возвращает COMPRESS_NoFlags
113 Если (CompressionFlags == 1)
115   Возвращает COMPRESS_BiasSize
117 Возвращает COMPRESS_BiasSpeed
```

<a id="sym-1457225"></a>

## UE::LiveLink::Compression::GetCompressionAlgorithm

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkCompression.h, строка 121 · function

```
FName UE::LiveLink::Compression::GetCompressionAlgorithm(ELiveLinkCompressionMethod Method)
```

AST · строки 121–124

```
123 Возвращает Method == ELiveLinkCompressionMethod::Oodle ? NAME_Oodle : NAME_Zlib
```

<a id="sym-1457226"></a>

## UE::LiveLink::Compression::GetCoreCompressionFlags

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkCompression.h, строка 127 · function

```
ECompressionFlags UE::LiveLink::Compression::GetCoreCompressionFlags(ELiveLinkCompressionBias InBias)
```

AST · строки 127–138

```
129 Если (InBias == ELiveLinkCompressionBias::Size)
131   Возвращает COMPRESS_BiasSize
133 Иначе
133   Если (InBias == ELiveLinkCompressionBias::Speed)
135     Возвращает COMPRESS_BiasSpeed
137 Возвращает COMPRESS_NoFlags
```

<a id="sym-1457227"></a>

## UE::LiveLink::Compression::GetCompressionBias

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkCompression.h, строка 141 · function

```
ELiveLinkCompressionBias UE::LiveLink::Compression::GetCompressionBias(ECompressionFlags Flags)
```

AST · строки 141–155

```
143 Если (Flags == COMPRESS_BiasMemory)
145   Возвращает ELiveLinkCompressionBias::Size
147 Иначе
147   Если (Flags == COMPRESS_BiasSpeed)
149     Возвращает ELiveLinkCompressionBias::Speed
151   Иначе
153     Возвращает ELiveLinkCompressionBias::None
```

<a id="sym-1457228"></a>

## UE::LiveLink::Compression::GetCompressionMethod

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkCompression.h, строка 158 · function

```
ELiveLinkCompressionMethod UE::LiveLink::Compression::GetCompressionMethod(FName NamedMethod)
```

AST · строки 158–169

```
160 Вызывает check(NamedMethod == NAME_Oodle || NamedMethod == NAME_Zlib)
161 Если (NamedMethod == NAME_Oodle)
163   Возвращает ELiveLinkCompressionMethod::Oodle
165 Иначе
167   Возвращает ELiveLinkCompressionMethod::Zlib
```

<a id="sym-1457229"></a>

## FLiveLinkSerializedFrameData::FLiveLinkSerializedFrameData

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkCompression.h, строка 200 · prototype

```
FLiveLinkSerializedFrameData::FLiveLinkSerializedFrameData()
```

Явное объявление · строки 200–200

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1457230"></a>

## FLiveLinkSerializedFrameData::FLiveLinkSerializedFrameData

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkCompression.h, строка 202 · function

```
FLiveLinkSerializedFrameData::FLiveLinkSerializedFrameData(ELiveLinkPayloadSerializationMethod SerializeMethod)
```

AST · строки 202–205

```
203 Инициализирует — : SerializationMethod(SerializeMethod)
204 Пустое тело функции.
```

<a id="sym-1457231"></a>

## FLiveLinkSerializedFrameData::SetPayload

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkCompression.h, строка 208 · prototype

```
UE_API bool FLiveLinkSerializedFrameData::SetPayload(const FStructOnScope & InPayload,ELiveLinkPayloadCompressionType CompressionType=ELiveLinkPayloadCompressionType::Heuristic)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457159)

Комментарий исходника

```
Initialize this payload from the given data
```

<a id="sym-1457232"></a>

## FLiveLinkSerializedFrameData::SetPayload

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkCompression.h, строка 209 · prototype

```
UE_API bool FLiveLinkSerializedFrameData::SetPayload(const UScriptStruct * InPayloadType,const void * InPayloadData,ELiveLinkPayloadCompressionType CompressionType=ELiveLinkPayloadCompressionType::Heuristic)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457160)

<a id="sym-1457233"></a>

## FLiveLinkSerializedFrameData::SetTypedPayload

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkCompression.h, строка 212 · function

```
bool FLiveLinkSerializedFrameData::SetTypedPayload(const T & InPayloadData,ELiveLinkPayloadCompressionType CompressType=ELiveLinkPayloadCompressionType::Heuristic)
```

AST · строки 212–215

```
214 Возвращает SetPayload(TBaseStructure<T>::Get(), &InPayloadData, CompressType)
```

<a id="sym-1457234"></a>

## FLiveLinkSerializedFrameData::GetPayload

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkCompression.h, строка 218 · prototype

```
UE_API bool FLiveLinkSerializedFrameData::GetPayload(FStructOnScope & OutPayload) const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457161)

Комментарий исходника

```
Extract the payload into an in-memory instance
```

<a id="sym-1457235"></a>

## FLiveLinkSerializedFrameData::GetPayload

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkCompression.h, строка 219 · prototype

```
UE_API bool FLiveLinkSerializedFrameData::GetPayload(const UScriptStruct * InPayloadType,void * InOutPayloadData) const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457162)

<a id="sym-1457236"></a>

## FLiveLinkSerializedFrameData::IsTypeChildOf

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkCompression.h, строка 221 · prototype

```
UE_API bool FLiveLinkSerializedFrameData::IsTypeChildOf(const UScriptStruct * InPayloadType) const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457163)

<a id="sym-1457237"></a>

## FLiveLinkSerializedFrameData::IsTypeChildOf

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkCompression.h, строка 224 · function

```
bool FLiveLinkSerializedFrameData::IsTypeChildOf() const
```

AST · строки 224–227

```
226 Возвращает IsTypeChildOf(TBaseStructure<T>::Get())
```

<a id="sym-1457238"></a>

## FLiveLinkSerializedFrameData::GetTypedPayload

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkCompression.h, строка 230 · function

```
bool FLiveLinkSerializedFrameData::GetTypedPayload(T & OutPayloadData) const
```

AST · строки 230–233

```
232 Возвращает GetPayload(TBaseStructure<T>::Get(), &OutPayloadData)
```

<a id="sym-1457239"></a>

## UE::LiveLink::Messaging::CanReceiveFrom

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkMessages.h, строка 35 · prototype

```
bool UE::LiveLink::Messaging::CanReceiveFrom(ELiveLinkTopologyMode LHSMode,ELiveLinkTopologyMode RHSMode)
```

Комментарий исходника

```
Whether the left hand side mode can receive from the right hand side mode LiveLink Source.
```

<a id="sym-1457240"></a>

## UE::LiveLink::Messaging::CanTransmitTo

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkMessages.h, строка 38 · prototype

```
bool UE::LiveLink::Messaging::CanTransmitTo(ELiveLinkTopologyMode LHSMode,ELiveLinkTopologyMode RHSMode)
```

Комментарий исходника

```
Whether the left hand side mode can transmit to the right hand side mode Client.
```

<a id="sym-1457241"></a>

## FLiveLinkPingMessage::FLiveLinkPingMessage

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkMessages.h, строка 57 · prototype

```
FLiveLinkPingMessage::FLiveLinkPingMessage()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1457242"></a>

## FLiveLinkPingMessage::FLiveLinkPingMessage

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkMessages.h, строка 59 · function

```
FLiveLinkPingMessage::FLiveLinkPingMessage(const FGuid & InPollRequest,int32 InLiveLinkVersion)
```

AST · строки 59–63

```
60 Инициализирует — : PollRequest(InPollRequest) , LiveLinkVersion(InLiveLinkVersion) , DiscoveryProtocolVersion(2)
63 Пустое тело функции.
```

<a id="sym-1457243"></a>

## FLiveLinkPongMessage::FLiveLinkPongMessage

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkMessages.h, строка 91 · prototype

```
FLiveLinkPongMessage::FLiveLinkPongMessage()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1457244"></a>

## FLiveLinkPongMessage::FLiveLinkPongMessage

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkMessages.h, строка 94 · function

```
FLiveLinkPongMessage::FLiveLinkPongMessage(const FString & InProviderName,const FString & InMachineName,const FGuid & InPollRequest)
```

AST · строки 94–94

```
94 Инициализирует — : ProviderName(InProviderName), MachineName(InMachineName), PollRequest(InPollRequest), DiscoveryProtocolVersion(2), CreationPlatformTime(FPlatformTime::Seconds())
94 Пустое тело функции.
```

<a id="sym-1457245"></a>

## FLiveLinkPongMessage::FLiveLinkPongMessage

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkMessages.h, строка 96 · function

```
FLiveLinkPongMessage::FLiveLinkPongMessage(const FString & InProviderName,const FString & InMachineName,const FGuid & InPollRequest,int32 InLiveLinkVersion)
```

AST · строки 96–96

```
96 Инициализирует — : ProviderName(InProviderName), MachineName(InMachineName), PollRequest(InPollRequest), LiveLinkVersion(InLiveLinkVersion), DiscoveryProtocolVersion(2), CreationPlatformTime(FPlatformTime::Seconds())
96 Пустое тело функции.
```

<a id="sym-1457246"></a>

## FLiveLinkClearSubject::FLiveLinkClearSubject

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkMessages.h, строка 123 · function

```
FLiveLinkClearSubject::FLiveLinkClearSubject()
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-1457247"></a>

## FLiveLinkClearSubject::FLiveLinkClearSubject

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkMessages.h, строка 124 · function

```
FLiveLinkClearSubject::FLiveLinkClearSubject(const FName & InSubjectName)
```

AST · строки 124–124

```
124 Инициализирует — : SubjectName(InSubjectName)
124 Пустое тело функции.
```

<a id="sym-1457248"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProvider.h, строка 23 · prototype

```
DECLARE_MULTICAST_DELEGATE(FLiveLinkProviderConnectionStatusChanged)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FLiveLinkProviderConnectionStatusChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1457249"></a>

## ILiveLinkProvider::CreateLiveLinkProvider

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProvider.h, строка 28 · prototype

```
TSharedPtr<ILiveLinkProvider> ILiveLinkProvider::CreateLiveLinkProvider(const FString & ProviderName)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457213)

<a id="sym-1457250"></a>

## ILiveLinkProvider::CreateLiveLinkProvider

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProvider.h, строка 37 · function

```
TSharedPtr<ILiveLinkProvider> ILiveLinkProvider::CreateLiveLinkProvider(const FString & ProviderName,struct FMessageEndpointBuilder && EndpointBuilder)
```

AST · строки 37–41

```
40 Возвращает MakeShared<T>(ProviderName, MoveTemp(EndpointBuilder))
```

<a id="sym-1457251"></a>

## ILiveLinkProvider::~ILiveLinkProvider

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProvider.h, строка 43 · prototype

```
ILiveLinkProvider::~ILiveLinkProvider()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1457252"></a>

## ILiveLinkProvider::UpdateSubjectStaticData

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProvider.h, строка 56 · prototype

```
bool ILiveLinkProvider::UpdateSubjectStaticData(const FName SubjectName,TSubclassOf<ULiveLinkRole> Role,FLiveLinkStaticDataStruct && StaticData,const TMap<FName,FString> & ExtraAnnotations={})
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457253"></a>

## ILiveLinkProvider::RemoveSubject

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProvider.h, строка 62 · prototype

```
void ILiveLinkProvider::RemoveSubject(const FName SubjectName)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457254"></a>

## ILiveLinkProvider::UpdateSubjectFrameData

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProvider.h, строка 74 · prototype

```
bool ILiveLinkProvider::UpdateSubjectFrameData(const FName SubjectName,FLiveLinkFrameDataStruct && FrameData,const TMap<FName,FString> & ExtraAnnotations={})
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457255"></a>

## ILiveLinkProvider::HasConnection

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProvider.h, строка 77 · prototype

```
bool ILiveLinkProvider::HasConnection() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457256"></a>

## ILiveLinkProvider::RegisterConnStatusChangedHandle

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProvider.h, строка 80 · prototype

```
FDelegateHandle ILiveLinkProvider::RegisterConnStatusChangedHandle(const FLiveLinkProviderConnectionStatusChanged::FDelegate & ConnStatusChanged)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457257"></a>

## ILiveLinkProvider::UnregisterConnStatusChangedHandle

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProvider.h, строка 83 · prototype

```
void ILiveLinkProvider::UnregisterConnStatusChangedHandle(FDelegateHandle Handle)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457258"></a>

## FLiveLinkProvider::HandlePingMessage

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 64 · prototype

```
void FLiveLinkProvider::HandlePingMessage(const FLiveLinkPingMessage & Message,const TSharedRef<class IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457208)

Комментарий исходника

```
Handles ping message and sends back a pong
```

<a id="sym-1457259"></a>

## FLiveLinkProvider::HandleHeartbeat

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 66 · prototype

```
void FLiveLinkProvider::HandleHeartbeat(const FLiveLinkHeartbeatMessage & Message,const TSharedRef<class IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457211)

<a id="sym-1457260"></a>

## FLiveLinkProvider::GetTrackedSubject

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 70 · prototype

```
FTrackedSubject & FLiveLinkProvider::GetTrackedSubject(const FName & SubjectName)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457181)

<a id="sym-1457261"></a>

## FLiveLinkProvider::SendSubject

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 72 · prototype

```
void FLiveLinkProvider::SendSubject(FName SubjectName,const struct FTrackedSubject & Subject)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457182)

<a id="sym-1457262"></a>

## FLiveLinkProvider::SendSubjectFrame

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 74 · prototype

```
void FLiveLinkProvider::SendSubjectFrame(FName SubjectName,const struct FTrackedSubject & Subject)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457183)

<a id="sym-1457263"></a>

## FLiveLinkProvider::GetLastSubjectStaticData

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 77 · prototype

```
FTrackedStaticData * FLiveLinkProvider::GetLastSubjectStaticData(const FName & SubjectName)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457185)

Комментарий исходника

```
Get the cached data for the named subject
```

<a id="sym-1457264"></a>

## FLiveLinkProvider::GetLastSubjectFrameData

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 79 · prototype

```
FTrackedFrameData * FLiveLinkProvider::GetLastSubjectFrameData(const FName & SubjectName)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457186)

<a id="sym-1457265"></a>

## FLiveLinkProvider::SetLastSubjectStaticData

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 81 · prototype

```
void FLiveLinkProvider::SetLastSubjectStaticData(FName SubjectName,TSubclassOf<ULiveLinkRole> Role,FLiveLinkStaticDataStruct && StaticData,TMap<FName,FString> && Annotations)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457187)

<a id="sym-1457266"></a>

## FLiveLinkProvider::SetLastSubjectFrameData

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 83 · prototype

```
void FLiveLinkProvider::SetLastSubjectFrameData(FName SubjectName,FLiveLinkFrameDataStruct && FrameData,TMap<FName,FString> && SubjectAnnotations)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457188)

<a id="sym-1457267"></a>

## FLiveLinkProvider::ClearTrackedSubject

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 86 · prototype

```
void FLiveLinkProvider::ClearTrackedSubject(const FName & SubjectName)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457189)

Комментарий исходника

```
Clear a existing track subject
```

<a id="sym-1457268"></a>

## FLiveLinkProvider::GetFilteredAddresses

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 89 · prototype

```
void FLiveLinkProvider::GetFilteredAddresses(FName SubjectName,TArray<FMessageAddress> & Addresses)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457216)

Комментарий исходника

```
Get the connected addresses that should receive livelink data.
```

<a id="sym-1457269"></a>

## FLiveLinkProvider::SerializeAnimationData

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 92 · prototype

```
struct:FLiveLinkSerializedFrameData FLiveLinkProvider::SerializeAnimationData(struct FLiveLinkAnimationFrameData * AnimData)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457203)

Комментарий исходника

```
Serialize animation frame data into a compressed payload to reduce throughput.
```

<a id="sym-1457270"></a>

## FLiveLinkProvider::GetSupportedLiveLinkVersion

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 96 · prototype

```
UE_API int32 FLiveLinkProvider::GetSupportedLiveLinkVersion()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457204)

Комментарий исходника

```
Get the minimum supported version of livelink clients that can connect to this provider.
```

<a id="sym-1457271"></a>

## FLiveLinkProvider::HandleConnectMessage

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 99 · prototype

```
UE_API void FLiveLinkProvider::HandleConnectMessage(const FLiveLinkConnectMessage & Message,const TSharedRef<class IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457209)

Комментарий исходника

```
Update connected addresses and send information to the connected source
```

<a id="sym-1457272"></a>

## FLiveLinkProvider::CreateMessageEndpoint

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 102 · prototype

```
UE_API void FLiveLinkProvider::CreateMessageEndpoint(struct FMessageEndpointBuilder & EndpointBuilder)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457214)

Комментарий исходника

```
Create the message bus message endoing responsble for dispatching message bus messages to their respective handlers
```

<a id="sym-1457273"></a>

## FLiveLinkProvider::GetConnectedAddresses

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 105 · prototype

```
UE_API void FLiveLinkProvider::GetConnectedAddresses(TArray<FMessageAddress> & Addresses)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457215)

Комментарий исходника

```
Get the addresses of all connected instances.
```

<a id="sym-1457274"></a>

## FLiveLinkProvider::ValidateConnections

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 108 · prototype

```
UE_API void FLiveLinkProvider::ValidateConnections()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457177)

Комментарий исходника

```
Validate our current connections, removing those that have timed out.
```

<a id="sym-1457275"></a>

## FLiveLinkProvider::CloseConnection

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 111 · prototype

```
UE_API void FLiveLinkProvider::CloseConnection(FMessageAddress Address)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457179)

Комментарий исходника

```
Close a connection using its address.
```

<a id="sym-1457276"></a>

## FLiveLinkProvider::GetLastSubjectStaticDataStruct

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 114 · prototype

```
UE_API TPair<UClass *,FLiveLinkStaticDataStruct * > FLiveLinkProvider::GetLastSubjectStaticDataStruct(FName SubjectName)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457184)

Комментарий исходника

```
Get the cached data struct for a subject
```

<a id="sym-1457277"></a>

## FLiveLinkProvider::OnMessageBusNotification

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 117 · function

```
void FLiveLinkProvider::OnMessageBusNotification(const FMessageBusNotification & Notification)
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-1457278"></a>

## FLiveLinkProvider::SendMessage

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 121 · function

```
void FLiveLinkProvider::SendMessage(MessageType * Message,EMessageFlags Flags=EMessageFlags::None)
```

AST · строки 121–134

```
123 Если (!Message)
125   Завершает вызов без значения
128 Объявляет — TArray<FMessageAddress> Addresses;
129 Вызывает GetConnectedAddresses(Addresses)
130 Если (Addresses.Num() != 0)
132   Вызывает MessageEndpoint->Send(Message, Flags, {}, nullptr, Addresses, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-1457279"></a>

## FLiveLinkProvider::SendMessage

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 138 · function

```
void FLiveLinkProvider::SendMessage(MessageType * Message,const FMessageAddress & Address,EMessageFlags Flags=EMessageFlags::None,const TMap<FName,FString> & Annotations={})
```

AST · строки 138–146

```
140 Если (!Message || !Address.IsValid())
142   Завершает вызов без значения
145 Вызывает MessageEndpoint->Send(Message, Flags, Annotations, nullptr, { Address }, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-1457280"></a>

## FLiveLinkProvider::SendMessage

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 150 · function

```
void FLiveLinkProvider::SendMessage(MessageType * Message,const TArray<FMessageAddress> & Addresses,EMessageFlags Flags=EMessageFlags::None,const TMap<FName,FString> & Annotations={})
```

AST · строки 150–158

```
152 Если (!Message || !Addresses.Num())
154   Завершает вызов без значения
157 Вызывает MessageEndpoint->Send(Message, Flags, Annotations, nullptr, Addresses, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-1457281"></a>

## FLiveLinkProvider::Publish

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 162 · function

```
void FLiveLinkProvider::Publish(MessageType * Message)
```

AST · строки 162–170

```
164 Если (!Message)
166   Завершает вызов без значения
169 Вызывает MessageEndpoint->Publish(Message)
```

<a id="sym-1457282"></a>

## FLiveLinkProvider::Publish

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 174 · function

```
void FLiveLinkProvider::Publish(MessageType * Message,const TMap<FName,FString> & Annotations)
```

AST · строки 174–182

```
176 Если (!Message)
178   Завершает вызов без значения
181 Вызывает MessageEndpoint->Publish(Message, Annotations)
```

<a id="sym-1457283"></a>

## FLiveLinkProvider::Subscribe

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 186 · function

```
void FLiveLinkProvider::Subscribe()
```

AST · строки 186–192

```
188 Если (MessageEndpoint.IsValid())
190   Вызывает MessageEndpoint->Subscribe<MessageType>()
```

<a id="sym-1457284"></a>

## FLiveLinkProvider::GetProviderName

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 195 · function

```
const FString & FLiveLinkProvider::GetProviderName() const
```

Границы Ctags · строки 195–198

```
197 Возвращает ProviderName
```

<a id="sym-1457285"></a>

## FLiveLinkProvider::GetMachineName

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 201 · function

```
const FString & FLiveLinkProvider::GetMachineName() const
```

Границы Ctags · строки 201–204

```
203 Возвращает MachineName
```

<a id="sym-1457286"></a>

## FLiveLinkProvider::OnConnectionsClosed

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 207 · function

```
void FLiveLinkProvider::OnConnectionsClosed(const TArray<FMessageAddress> & ClosedAddresses)
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-1457287"></a>

## FLiveLinkProvider::GetAnnotations

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 210 · function

```
TMap<FName,FString> FLiveLinkProvider::GetAnnotations() const
```

AST · строки 210–218

```
212 Ветка препроцессора — #if WITH_ENGINE
214   Объявляет — FString TopologyModeValue = StaticEnum<ELiveLinkTopologyMode>()->GetNameStringByValue(static_cast<int64>(ELiveLinkTopologyMode::UnrealClient));
215   Возвращает { {FLiveLinkMessageAnnotation::TopologyModeAnnotation, MoveTemp(TopologyModeValue)} }
217 Возвращает {}
```

<a id="sym-1457288"></a>

## FLiveLinkProvider::ShouldTransmitToSubject_AnyThread

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 221 · function

```
bool FLiveLinkProvider::ShouldTransmitToSubject_AnyThread(FName SubjectName,FMessageAddress Address) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 221–224

```
223 Возвращает true
```

<a id="sym-1457289"></a>

## FLiveLinkProvider::SendClearSubjectToConnections

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 227 · prototype

```
UE_API void FLiveLinkProvider::SendClearSubjectToConnections(FName SubjectName)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457195)

Комментарий исходника

```
Send a clear subject message to indicate that the subject should be removed from the connected client.
```

<a id="sym-1457290"></a>

## FLiveLinkProvider::GetEndpointAddress

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 230 · prototype

```
UE_API FMessageAddress FLiveLinkProvider::GetEndpointAddress() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457196)

Комментарий исходника

```
Get the MessageBus address of the provider.
```

<a id="sym-1457291"></a>

## FLiveLinkProvider::FLiveLinkProvider

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 233 · prototype

```
UE_API FLiveLinkProvider::FLiveLinkProvider(const FString & InProviderName,bool bInCreateEndpoint)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457192)

Комментарий исходника

```
Constructor for derived classes that allows specifying that no endpoint should be created.
```

<a id="sym-1457292"></a>

## FLiveLinkProvider::FLiveLinkProvider

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 236 · prototype

```
UE_API FLiveLinkProvider::FLiveLinkProvider(const FString & InProviderName)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457190)

<a id="sym-1457293"></a>

## FLiveLinkProvider::FLiveLinkProvider

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 238 · prototype

```
UE_API FLiveLinkProvider::FLiveLinkProvider(const FString & InProviderName,struct FMessageEndpointBuilder && EndpointBuilder)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457191)

<a id="sym-1457294"></a>

## FLiveLinkProvider::~FLiveLinkProvider

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 240 · prototype

```
UE_API FLiveLinkProvider::~FLiveLinkProvider()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457193)

<a id="sym-1457295"></a>

## FLiveLinkProvider::UpdateSubject

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 242 · prototype

```
UE_API void FLiveLinkProvider::UpdateSubject(const FName & SubjectName,const TArray<FName> & BoneNames,const TArray<int32> & BoneParents)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457194)

<a id="sym-1457296"></a>

## FLiveLinkProvider::UpdateSubjectStaticData

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 244 · prototype

```
UE_API bool FLiveLinkProvider::UpdateSubjectStaticData(const FName SubjectName,TSubclassOf<ULiveLinkRole> Role,FLiveLinkStaticDataStruct && StaticData,const TMap<FName,FString> & ExtraAnnotations={})
```

[Разбор связанной реализации](symbols-1458.md#sym-1457197)

<a id="sym-1457297"></a>

## FLiveLinkProvider::ClearSubject

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 246 · prototype

```
UE_API void FLiveLinkProvider::ClearSubject(const FName & SubjectName)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457198)

<a id="sym-1457298"></a>

## FLiveLinkProvider::RemoveSubject

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 248 · prototype

```
UE_API void FLiveLinkProvider::RemoveSubject(const FName SubjectName)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457199)

<a id="sym-1457299"></a>

## FLiveLinkProvider::UpdateSubjectFrame

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 251 · prototype

```
UE_API PRAGMA_DISABLE_DEPRECATION_WARNINGS void FLiveLinkProvider::UpdateSubjectFrame(const FName & SubjectName,const TArray<FTransform> & BoneTransforms,const TArray<FLiveLinkCurveElement> & CurveData,double Time)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457200)

<a id="sym-1457300"></a>

## FLiveLinkProvider::UpdateSubjectFrame

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 253 · prototype

```
UE_API void FLiveLinkProvider::UpdateSubjectFrame(const FName & SubjectName,const TArray<FTransform> & BoneTransforms,const TArray<FLiveLinkCurveElement> & CurveData,const FLiveLinkMetaData & MetaData,double Time)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457201)

<a id="sym-1457301"></a>

## FLiveLinkProvider::UpdateSubjectFrameData

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 257 · prototype

```
UE_API PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FLiveLinkProvider::UpdateSubjectFrameData(const FName SubjectName,FLiveLinkFrameDataStruct && FrameData,const TMap<FName,FString> & ExtraAnnotations={})
```

[Разбор связанной реализации](symbols-1458.md#sym-1457202)

<a id="sym-1457302"></a>

## FLiveLinkProvider::HasConnection

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 259 · prototype

```
UE_API bool FLiveLinkProvider::HasConnection() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457205)

<a id="sym-1457303"></a>

## FLiveLinkProvider::RegisterConnStatusChangedHandle

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 261 · prototype

```
UE_API FDelegateHandle FLiveLinkProvider::RegisterConnStatusChangedHandle(const FLiveLinkProviderConnectionStatusChanged::FDelegate & ConnStatusChanged)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457206)

<a id="sym-1457304"></a>

## FLiveLinkProvider::UnregisterConnStatusChangedHandle

Source/Runtime/LiveLinkMessageBusFramework/Public/LiveLinkProviderImpl.h, строка 263 · prototype

```
UE_API void FLiveLinkProvider::UnregisterConnStatusChangedHandle(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457207)

<a id="sym-1457305"></a>

## FMRMeshVertexBuffer::InitRHIWith

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 61 · function

```
void FMRMeshVertexBuffer::InitRHIWith(FRHICommandListBase & RHICmdList,const TArray<DataType> & PerVertexData)
```

AST · строки 61–65

```
63 Записывает в NumVerts значение PerVertexData.Num()
64 Записывает в VertexBufferRHI значение UE::RHIResourceUtils::CreateVertexBufferFromArray(RHICmdList, TEXT("FMRMeshVertexBuffer"), EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource, MakeConstArrayView(PerVertexData))
```

<a id="sym-1457306"></a>

## FMRMeshIndexBuffer::InitRHIWith

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 72 · function

```
void FMRMeshIndexBuffer::InitRHIWith(FRHICommandListBase & RHICmdList,const TArray<uint32> & Indices)
```

AST · строки 72–76

```
74 Записывает в NumIndices значение Indices.Num()
75 Записывает в IndexBufferRHI значение UE::RHIResourceUtils::CreateIndexBufferFromArray(RHICmdList, TEXT("FMRMeshIndexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(Indices))
```

<a id="sym-1457307"></a>

## FMRMeshIndexBuffer::InitRHIWith

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 78 · function

```
void FMRMeshIndexBuffer::InitRHIWith(FRHICommandListBase & RHICmdList,const TArray<uint16> & Indices)
```

AST · строки 78–82

```
80 Записывает в NumIndices значение Indices.Num()
81 Записывает в IndexBufferRHI значение UE::RHIResourceUtils::CreateIndexBufferFromArray(RHICmdList, TEXT("FMRMeshIndexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(Indices))
```

<a id="sym-1457308"></a>

## FMRMeshProxySection::FMRMeshProxySection

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 112 · function

```
FMRMeshProxySection::FMRMeshProxySection(IMRMesh::FBrickId InBrickId,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 112–116

```
113 Инициализирует — : BrickId(InBrickId) , VertexFactory(InFeatureLevel, "FMRMeshProxySection")
115 Пустое тело функции.
```

<a id="sym-1457309"></a>

## FMRMeshProxySection::ReleaseResources

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 118 · function

```
void FMRMeshProxySection::ReleaseResources()
```

AST · строки 118–126

```
120 Вызывает PositionBuffer.ReleaseResource()
121 Вызывает UVBuffer.ReleaseResource()
122 Вызывает TangentXZBuffer.ReleaseResource()
123 Вызывает ColorBuffer.ReleaseResource()
124 Вызывает IndexBuffer.ReleaseResource()
125 Вызывает VertexFactory.ReleaseResource()
```

<a id="sym-1457310"></a>

## FMRMeshProxySection::FMRMeshProxySection

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 128 · prototype

```
FMRMeshProxySection::FMRMeshProxySection(const FLocalVertexFactory &)
```

Явное объявление · строки 128–128

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1457311"></a>

## FMRMeshProxySection::operator ==

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 129 · prototype

```
void FMRMeshProxySection::operator ==(const FLocalVertexFactory &)
```

Явное объявление · строки 129–129

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1457312"></a>

## InitVertexFactory

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 132 · function

```
void InitVertexFactory(FLocalVertexFactory * VertexFactory,const FMRMeshProxySection & MRMeshSection)
```

AST · строки 132–170

```
134 Вызывает ENQUEUE_RENDER_COMMAND(InitMrMeshVertexFactory)( [VertexFactory, &MRMeshSection](FRHICommandListImmediate& RHICmdList) { check(IsInRenderingThread()); // Initialize the vertex factory's stream components. FLocalVertexFactory::FDataType NewData; { NewData.PositionComponentSRV = MRMeshSection.PositionBufferSRV; NewData.PositionComponent = FVertexStreamComponent(&MRMeshSection.PositionBuffer, 0, sizeof(FVector3f), VET_Float3, EVertexStreamUsage::Default); } if (MRMeshSection.UVBuffer.NumVerts != 0) { NewData.TextureCoordinatesSRV = MRMeshSection.UVBufferSRV; NewData.TextureCoordinates.Add(FVertexStreamComponent(&MRMeshSection.UVBuffer, 0, sizeof(FVector2f), VET_Float2, EVertexStreamUsage::ManualFetch)); NewData.NumTexCoords = 1; } if (MRMeshSection.TangentXZBuffer.NumVerts != 0) { NewData.TangentsSRV = MRMeshSection.TangentXZBufferSRV; NewData.TangentBasisComponents[0] = FVertexStreamComponent(&MRMeshSection.TangentXZBuffer, 0, 2 * sizeof(FPackedNormal), VET_PackedNormal, EVertexStreamUsage::ManualFetch); NewData.TangentBasisComponents[1] = FVertexStreamComponent(&MRMeshSection.TangentXZBuffer, sizeof(FPackedNormal), 2 * sizeof(FPackedNormal), VET_PackedNormal, EVertexStreamUsage::ManualFetch); } if (MRMeshSection.ColorBuffer.NumVerts != 0) { NewData.ColorComponentsSRV = MRMeshSection.ColorBufferSRV; NewData.ColorComponent = FVertexStreamComponent(&MRMeshSection.ColorBuffer, 0, sizeof(FColor), VET_Color, EVertexStreamUsage::ManualFetch); } VertexFactory->SetData(RHICmdList, NewData); VertexFactory->InitResource(RHICmdList); })
```

<a id="sym-1457313"></a>

## InitVertexFactory::__anon66aea0ed0102

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 136 · function

```
InitVertexFactory::__anon66aea0ed0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 136–169

```
135 Захват лямбды — [VertexFactory, &MRMeshSection]
137 Вызывает check(IsInRenderingThread())
140 Объявляет — FLocalVertexFactory::FDataType NewData;
143 Записывает в NewData.PositionComponentSRV значение MRMeshSection.PositionBufferSRV
144 Записывает в NewData.PositionComponent значение FVertexStreamComponent(&MRMeshSection.PositionBuffer, 0, sizeof(FVector3f), VET_Float3, EVertexStreamUsage::Default)
147 Если (MRMeshSection.UVBuffer.NumVerts != 0)
149   Записывает в NewData.TextureCoordinatesSRV значение MRMeshSection.UVBufferSRV
150   Вызывает NewData.TextureCoordinates.Add(FVertexStreamComponent(&MRMeshSection.UVBuffer, 0, sizeof(FVector2f), VET_Float2, EVertexStreamUsage::ManualFetch))
151   Записывает в NewData.NumTexCoords значение 1
154 Если (MRMeshSection.TangentXZBuffer.NumVerts != 0)
156   Записывает в NewData.TangentsSRV значение MRMeshSection.TangentXZBufferSRV
157   Записывает в NewData.TangentBasisComponents[0] значение FVertexStreamComponent(&MRMeshSection.TangentXZBuffer, 0, 2 * sizeof(FPackedNormal), VET_PackedNormal, EVertexStreamUsage::ManualFetch)
158   Записывает в NewData.TangentBasisComponents[1] значение FVertexStreamComponent(&MRMeshSection.TangentXZBuffer, sizeof(FPackedNormal), 2 * sizeof(FPackedNormal), VET_PackedNormal, EVertexStreamUsage::ManualFetch)
161 Если (MRMeshSection.ColorBuffer.NumVerts != 0)
163   Записывает в NewData.ColorComponentsSRV значение MRMeshSection.ColorBufferSRV
164   Записывает в NewData.ColorComponent значение FVertexStreamComponent(&MRMeshSection.ColorBuffer, 0, sizeof(FColor), VET_Color, EVertexStreamUsage::ManualFetch)
167 Вызывает VertexFactory->SetData(RHICmdList, NewData)
168 Вызывает VertexFactory->InitResource(RHICmdList)
```

<a id="sym-1457314"></a>

## FMRMeshProxy::GetTypeHash

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 176 · function

```
SIZE_T FMRMeshProxy::GetTypeHash() const
```

AST · строки 176–180

```
178 Объявляет — static size_t UniquePointer;
179 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1457315"></a>

## FMRMeshProxy::FMRMeshProxy

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 182 · function

```
FMRMeshProxy::FMRMeshProxy(const UMRMeshComponent * InComponent)
```

AST · строки 182–189

```
183 Инициализирует — : FPrimitiveSceneProxy(InComponent, InComponent->GetFName()) , MaterialToUse(InComponent->GetMaterialToUse()) , FeatureLevel(GetScene().GetFeatureLevel()) , bEnableOcclusion(InComponent->GetEnableMeshOcclusion()) , bUseWireframe(InComponent->GetUseWireframe())
188 Пустое тело функции.
```

<a id="sym-1457316"></a>

## FMRMeshProxy::~FMRMeshProxy

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 191 · function

```
FMRMeshProxy::~FMRMeshProxy()
```

AST · строки 191–201

```
193 Перебор — for (FMRMeshProxySection* Section : ProxySections)
195   Если (Section != nullptr)
197     Вызывает Section->ReleaseResources()
198     Операция — delete Section
```

<a id="sym-1457317"></a>

## FMRMeshProxy::RenderThread_UploadNewSection

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 203 · function

```
void FMRMeshProxy::RenderThread_UploadNewSection(IMRMesh::FSendBrickDataArgs Args)
```

AST · строки 203–287

```
205 Вызывает check(IsInRenderingThread() || IsInRHIThread())
206 Объявляет — FRHICommandListBase& RHICmdList = FRHICommandListImmediate::Get();
208 Объявляет — FMRMeshProxySection* NewSection = new FMRMeshProxySection(Args.BrickId, FeatureLevel);
209 Вызывает ProxySections.Add(NewSection)
212 Объявляет — const int32 NumVerts = Args.PositionData.Num();
213 Вызывает check((NumVerts == Args.ColorData.Num()))
214 Вызывает check((NumVerts == Args.UVData.Num()))
215 Вызывает check((NumVerts * 2) == Args.TangentXZData.Num())
219 Вызывает NewSection->PositionBuffer.InitResource(RHICmdList)
220 Вызывает NewSection->PositionBuffer.InitRHIWith(RHICmdList, Args.PositionData)
221 Записывает в NewSection->PositionBufferSRV значение RHICmdList.CreateShaderResourceView( NewSection->PositionBuffer.VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_FLOAT))
230 Вызывает NewSection->UVBuffer.InitResource(RHICmdList)
231 Если (Args.UVData.Num())
233   Вызывает NewSection->UVBuffer.InitRHIWith(RHICmdList, Args.UVData)
234   Записывает в NewSection->UVBufferSRV значение RHICmdList.CreateShaderResourceView( NewSection->UVBuffer.VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_G32R32F))
244 Вызывает NewSection->TangentXZBuffer.InitResource(RHICmdList)
245 Если (Args.TangentXZData.Num())
247   Вызывает NewSection->TangentXZBuffer.InitRHIWith(RHICmdList, Args.TangentXZData)
250 Если (RHISupportsManualVertexFetch(GMaxRHIShaderPlatform))
252   Записывает в NewSection->TangentXZBufferSRV значение RHICmdList.CreateShaderResourceView( NewSection->TangentXZBuffer.VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R8G8B8A8_SNORM))
262 Вызывает NewSection->ColorBuffer.InitResource(RHICmdList)
263 Если (Args.ColorData.Num())
265   Вызывает NewSection->ColorBuffer.InitRHIWith(RHICmdList, Args.ColorData)
266   Записывает в NewSection->ColorBufferSRV значение RHICmdList.CreateShaderResourceView( NewSection->ColorBuffer.VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R8G8B8A8))
276 Вызывает NewSection->IndexBuffer.InitResource(RHICmdList)
277 Вызывает NewSection->IndexBuffer.InitRHIWith(RHICmdList, Args.Indices)
282 Вызывает InitVertexFactory(&NewSection->VertexFactory, *NewSection)
286 Записывает в NewSection->Bounds значение Args.Bounds
```

<a id="sym-1457318"></a>

## FMRMeshProxy::RenderThread_RemoveSection

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 289 · function

```
bool FMRMeshProxy::RenderThread_RemoveSection(IMRMesh::FBrickId BrickId)
```

AST · строки 289–303

```
291 Вызывает check(IsInRenderingThread() || IsInRHIThread())
292 Цикл — for (int32 i = 0; i < ProxySections.Num(); ++i)
294   Если (ProxySections[i]->BrickId == BrickId)
296     Вызывает ProxySections[i]->ReleaseResources()
297     Операция — delete ProxySections[i]
298     Вызывает ProxySections.RemoveAtSwap(i)
299     Возвращает true
302 Возвращает false
```

<a id="sym-1457319"></a>

## FMRMeshProxy::RenderThread_RemoveAllSections

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 305 · function

```
void FMRMeshProxy::RenderThread_RemoveAllSections()
```

AST · строки 305–314

```
307 Вызывает check(IsInRenderingThread() || IsInRHIThread())
308 Цикл — for (int32 i = ProxySections.Num()-1; i >=0; i--)
310   Вызывает ProxySections[i]->ReleaseResources()
311   Операция — delete ProxySections[i]
312   Вызывает ProxySections.RemoveAtSwap(i)
```

<a id="sym-1457320"></a>

## FMRMeshProxy::RenderThread_SetMaterial

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 316 · function

```
void FMRMeshProxy::RenderThread_SetMaterial(bool bInUseWireframe,UMaterialInterface * Material)
```

AST · строки 316–329

```
318 Если (ensure(Material))
320   Записывает в bUseWireframe значение bInUseWireframe
321   Записывает в MaterialToUse значение Material
322   Ветка препроцессора — #if WITH_EDITOR
326     Вызывает SetUsedMaterialForVerification(TArray<UMaterialInterface*>(&MaterialToUse, 1))
```

<a id="sym-1457321"></a>

## FMRMeshProxy::SetEnableMeshOcclusion

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 331 · function

```
void FMRMeshProxy::SetEnableMeshOcclusion(bool bEnable)
```

Выполняет присваивание bEnableOcclusion из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 331–334

```
333 Записывает в bEnableOcclusion значение bEnable
```

<a id="sym-1457322"></a>

## FMRMeshProxy::GetDynamicMeshElements

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 339 · function

```
void FMRMeshProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,class FMeshElementCollector & Collector) const
```

AST · строки 339–444

```
341 Объявляет — static const FBoxSphereBounds InfiniteBounds(FSphere(FVector::ZeroVector, HALF_WORLD_MAX));
343 Ветка препроцессора — #ifdef DEBUG_BRICK_CULLING
344   Объявляет — TMap<IMRMesh::FBrickId, TTuple<FBox, bool>> NewVisDataByBrickId;
345   Объявляет — ECullingDebugState CullingDebugState = static_cast<ECullingDebugState>(CVarPauseMRMeshBrickCulling.GetValueOnRenderThread());
350 Перебор — for (const FMRMeshProxySection* Section : ProxySections)
352   Если (Section != nullptr)
354     Объявляет — FMaterialRenderProxy* MaterialProxy = MaterialToUse->GetRenderProxy();
357     Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
359       Если (VisibilityMap & (1 << ViewIndex))
361         Объявляет — const FSceneView* View = Views[ViewIndex];
362         Объявляет — bool IsVisible = Section->Bounds.GetExtent().IsNearlyZero() || View->ViewFrustum. IntersectBox(Section->Bounds.GetCenter(), Section->Bounds.GetExtent());
365         Ветка препроцессора — #ifdef DEBUG_BRICK_CULLING
366           Выбор ветви — switch (CullingDebugState)
368             Ветка ECullingDebugState::Off
369               Выходит из ближайшего цикла или switch — break;
370             Ветка ECullingDebugState::On
371               Вызывает NewVisDataByBrickId.Add(Section->BrickId, MakeTuple(Section->Bounds, IsVisible))
372               Выходит из ближайшего цикла или switch — break;
373             Ветка ECullingDebugState::Paused
374               Объявляет — auto OldVisData = OldVisDataByBrickId.Find(Section->BrickId);
375               Если (OldVisData)
377                 Вызывает NewVisDataByBrickId.Add(Section->BrickId, *OldVisData)
380                 Записывает в IsVisible значение OldVisData->Value
382               Иначе
384                 Записывает в IsVisible значение false
386               Выходит из ближайшего цикла или switch — break;
390         Если (IsVisible)
393           Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
394           Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
395           Записывает в BatchElement.IndexBuffer значение &Section->IndexBuffer
396           Записывает в Mesh.bWireframe значение bUseWireframe
397           Записывает в Mesh.bUseAsOccluder значение bEnableOcclusion
398           Записывает в Mesh.bUseForDepthPass значение bEnableOcclusion
400           Записывает в Mesh.VertexFactory значение &Section->VertexFactory
401           Записывает в Mesh.MaterialRenderProxy значение MaterialProxy
403           Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
404           Вызывает DynamicPrimitiveUniformBuffer.Set(Collector.GetRHICommandList(), GetLocalToWorld(), GetLocalToWorld(), InfiniteBounds, InfiniteBounds, true, false, AlwaysHasVelocity())
405           Записывает в BatchElement.PrimitiveUniformBufferResource значение &DynamicPrimitiveUniformBuffer.UniformBuffer
407           Записывает в BatchElement.FirstIndex значение 0
408           Записывает в BatchElement.NumPrimitives значение Section->IndexBuffer.NumIndices / 3
409           Записывает в BatchElement.MinVertexIndex значение 0
410           Записывает в BatchElement.MaxVertexIndex значение Section->PositionBuffer.NumVerts - 1
411           Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
412           Записывает в Mesh.Type значение PT_TriangleList
413           Записывает в Mesh.DepthPriorityGroup значение SDPG_World
414           Записывает в Mesh.bCanApplyViewModeOverrides значение false
415           Вызывает Collector.AddMesh(ViewIndex, Mesh)
422 Ветка препроцессора — #ifdef DEBUG_BRICK_CULLING
423   Записывает в OldVisDataByBrickId значение NewVisDataByBrickId
425   Если (CullingDebugState != ECullingDebugState::Off)
427     Объявляет — const FColor ColorGray(0x7f, 0x7f, 0x7f, 0xff);
429     Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
431       Если (VisibilityMap & (1 << ViewIndex))
433         Перебор — for (const auto& BrickVisibility : OldVisDataByBrickId)
435           Объявляет — const auto& BrickBounds = BrickVisibility.Value.Key;
436           Объявляет — FColor BoundsColor(BrickVisibility.Value.Value ? FColor::Green : ColorGray);
437           Объявляет — FPrimitiveDrawInterface *PDI = Collector.GetPDI(ViewIndex);
438           Вызывает DrawWireBox(PDI, BrickBounds, BoundsColor, (uint8)GetDepthPriorityGroup(Views[ViewIndex]))
```

<a id="sym-1457323"></a>

## FMRMeshProxy::GetViewRelevance

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 446 · function

```
FPrimitiveViewRelevance FMRMeshProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 446–461

```
448 Объявляет — FPrimitiveViewRelevance Result;
449 Записывает в Result.bDrawRelevance значение IsShown(View)
450 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
451 Записывает в Result.bDynamicRelevance значение true
453 Записывает в Result.bRenderInMainPass значение (bUseWireframe || MaterialToUse != UMaterial::GetDefaultMaterial(MD_Surface)) && ShouldRenderInMainPass()
454 Записывает в Result.bRenderInDepthPass значение bEnableOcclusion
455 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
456 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
457 Объявляет — TMicRecursionGuard RecursionGuard;
458 Записывает в Result.bSeparateTranslucency значение MaterialToUse->GetMaterial_Concurrent(RecursionGuard)->TranslucencyPass == MTP_AfterDOF
460 Возвращает Result
```

<a id="sym-1457324"></a>

## FMRMeshProxy::GetMemoryFootprint

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 462 · function

```
uint32 FMRMeshProxy::GetMemoryFootprint(void) const
```

AST · строки 462–465

```
464 Возвращает (sizeof(*this) + GetAllocatedSize())
```

<a id="sym-1457325"></a>

## FMRMeshProxy::GetAllocatedSize

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 467 · function

```
uint32 FMRMeshProxy::GetAllocatedSize(void) const
```

AST · строки 467–470

```
469 Возвращает ((uint32)FPrimitiveSceneProxy::GetAllocatedSize())
```

<a id="sym-1457326"></a>

## UMRMeshComponent::UMRMeshComponent

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 485 · function

```
UMRMeshComponent::UMRMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 485–490

```
486 Инициализирует — : Super(ObjectInitializer) , bEnableOcclusion(false) , bUseWireframe(false)
489 Пустое тело функции.
```

<a id="sym-1457327"></a>

## UMRMeshComponent::BeginPlay

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 492 · function

```
void UMRMeshComponent::BeginPlay()
```

AST · строки 492–497

```
494 Вызывает Super::BeginPlay()
496 Вызывает SetCustomNavigableGeometry(bCanEverAffectNavigation ? EHasCustomNavigableGeometry::Yes : EHasCustomNavigableGeometry::No)
```

<a id="sym-1457328"></a>

## UMRMeshComponent::EndPlay

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 499 · function

```
void UMRMeshComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 499–504

```
501 Вызывает ClearAllBrickData()
503 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-1457329"></a>

## UMRMeshComponent::OnActorEnableCollisionChanged

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 506 · function

```
void UMRMeshComponent::OnActorEnableCollisionChanged()
```

AST · строки 506–514

```
508 Перебор — for (auto& BodyHolderElement : BodyHolders)
510   Вызывает BodyHolderElement->BodyInstance.UpdatePhysicsFilterData()
513 Вызывает Super::OnActorEnableCollisionChanged()
```

<a id="sym-1457330"></a>

## UMRMeshComponent::ShouldCreatePhysicsState

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 516 · function

```
bool UMRMeshComponent::ShouldCreatePhysicsState() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 516–520

```
519 Возвращает false
```

<a id="sym-1457331"></a>

## UMRMeshComponent::SetCollisionEnabled

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 522 · function

```
void UMRMeshComponent::SetCollisionEnabled(ECollisionEnabled::Type NewType)
```

AST · строки 522–541

```
524 Если (BodyInstance.GetCollisionEnabled() != NewType)
526   Перебор — for (auto& BodyHolderElement : BodyHolders)
528     Вызывает BodyHolderElement->BodyInstance.SetCollisionEnabled(NewType)
531   Если (IsRegistered() && BodyInstance.bSimulatePhysics && !IsWelded())
533     Перебор — for (auto& BodyHolderElement : BodyHolders)
535       Вызывает BodyHolderElement->BodyInstance.ApplyWeldOnChildren()
540 Вызывает Super::SetCollisionEnabled(NewType)
```

<a id="sym-1457332"></a>

## UMRMeshComponent::SetCollisionProfileName

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 543 · function

```
void UMRMeshComponent::SetCollisionProfileName(FName InCollisionProfileName,bool bUpdateOverlaps)
```

AST · строки 543–565

```
545 Вызывает SCOPE_CYCLE_COUNTER(STAT_MrMesh_SetCollisionProfileName)
547 Объявляет — FUObjectThreadContext& ThreadContext = FUObjectThreadContext::Get();
548 Если (ThreadContext.ConstructedObject == this)
551   Перебор — for (auto& BodyHolderElement : BodyHolders)
553     Вызывает BodyHolderElement->BodyInstance.SetCollisionProfileNameDeferred(InCollisionProfileName)
556 Иначе
558   Перебор — for (auto& BodyHolderElement : BodyHolders)
560     Вызывает BodyHolderElement->BodyInstance.SetCollisionProfileName(InCollisionProfileName)
564 Вызывает Super::SetCollisionProfileName(InCollisionProfileName, bUpdateOverlaps)
```

<a id="sym-1457333"></a>

## UMRMeshComponent::SetCollisionObjectType

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 567 · function

```
void UMRMeshComponent::SetCollisionObjectType(ECollisionChannel Channel)
```

AST · строки 567–575

```
569 Перебор — for (auto& BodyHolderElement : BodyHolders)
571   Вызывает BodyHolderElement->BodyInstance.SetObjectType(Channel)
574 Вызывает Super::SetCollisionObjectType(Channel)
```

<a id="sym-1457334"></a>

## UMRMeshComponent::SetCollisionResponseToChannel

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 577 · function

```
void UMRMeshComponent::SetCollisionResponseToChannel(ECollisionChannel Channel,ECollisionResponse NewResponse)
```

AST · строки 577–585

```
579 Перебор — for (auto& BodyHolderElement : BodyHolders)
581   Вызывает BodyHolderElement->BodyInstance.SetResponseToChannel(Channel, NewResponse)
584 Вызывает Super::SetCollisionResponseToChannel(Channel, NewResponse)
```

<a id="sym-1457335"></a>

## UMRMeshComponent::SetCollisionResponseToAllChannels

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 587 · function

```
void UMRMeshComponent::SetCollisionResponseToAllChannels(enum ECollisionResponse NewResponse)
```

AST · строки 587–595

```
589 Перебор — for (auto& BodyHolderElement : BodyHolders)
591   Вызывает BodyHolderElement->BodyInstance.SetResponseToAllChannels(NewResponse)
594 Вызывает Super::SetCollisionResponseToAllChannels(NewResponse)
```

<a id="sym-1457336"></a>

## UMRMeshComponent::SetCollisionResponseToChannels

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 597 · function

```
void UMRMeshComponent::SetCollisionResponseToChannels(const FCollisionResponseContainer & NewResponses)
```

AST · строки 597–605

```
599 Перебор — for (auto& BodyHolderElement : BodyHolders)
601   Вызывает BodyHolderElement->BodyInstance.SetResponseToChannels(NewResponses)
604 Вызывает Super::SetCollisionResponseToChannels(NewResponses)
```

<a id="sym-1457337"></a>

## UMRMeshComponent::UpdatePhysicsToRBChannels

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 607 · function

```
void UMRMeshComponent::UpdatePhysicsToRBChannels()
```

AST · строки 607–618

```
609 Перебор — for (auto& BodyHolderElement : BodyHolders)
611   Если (BodyHolderElement->BodyInstance.IsValidBodyInstance())
613     Вызывает BodyHolderElement->BodyInstance.UpdatePhysicsFilterData()
617 Вызывает Super::UpdatePhysicsToRBChannels()
```

<a id="sym-1457338"></a>

## UMRMeshComponent::SetWalkableSlopeOverride

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 620 · function

```
void UMRMeshComponent::SetWalkableSlopeOverride(const FWalkableSlopeOverride & NewOverride)
```

AST · строки 620–631

```
622 Перебор — for (auto& BodyHolderElement : BodyHolders)
624   Если (BodyHolderElement->BodyInstance.IsValidBodyInstance())
626     Вызывает BodyHolderElement->BodyInstance.SetWalkableSlopeOverride(NewOverride)
630 Вызывает Super::SetWalkableSlopeOverride(NewOverride)
```

<a id="sym-1457339"></a>

## UMRMeshComponent::CreateSceneProxy

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 633 · function

```
FPrimitiveSceneProxy * UMRMeshComponent::CreateSceneProxy()
```

AST · строки 633–638

```
637 Возвращает new FMRMeshProxy(this)
```

<a id="sym-1457340"></a>

## UMRMeshComponent::GetUsedMaterials

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 640 · function

```
void UMRMeshComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

AST · строки 640–650

```
642 Если (Material != nullptr)
644   Вызывает OutMaterials.Add(Material)
646 Если (WireframeMaterial != nullptr)
648   Вызывает OutMaterials.Add(WireframeMaterial)
```

<a id="sym-1457341"></a>

## UMRMeshComponent::CalcBounds

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 652 · function

```
FBoxSphereBounds UMRMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 652–655

```
654 Возвращает FBoxSphereBounds(FSphere(FVector::ZeroVector, HALF_WORLD_MAX))
```

<a id="sym-1457342"></a>

## UMRMeshComponent::SendBrickData

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 657 · function

```
void UMRMeshComponent::SendBrickData(IMRMesh::FSendBrickDataArgs Args)
```

AST · строки 657–666

```
659 Объявляет — auto BrickDataTask = FSimpleDelegateGraphTask::FDelegate::CreateUObject(this, &UMRMeshComponent::SendBrickData_Internal, Args);
661 Вызывает DECLARE_CYCLE_STAT(TEXT("UMRMeshComponent.SendBrickData"), STAT_UMRMeshComponent_SendBrickData, STATGROUP_MRMESH)
665 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(BrickDataTask, GET_STATID(STAT_UMRMeshComponent_SendBrickData), nullptr, ENamedThreads::GameThread)
```

<a id="sym-1457343"></a>

## UMRMeshComponent::ClearAllBrickData

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 668 · function

```
void UMRMeshComponent::ClearAllBrickData()
```

AST · строки 668–677

```
670 Объявляет — auto ClearBrickDataTask = FSimpleDelegateGraphTask::FDelegate::CreateUObject(this, &UMRMeshComponent::ClearAllBrickData_Internal);
672 Вызывает DECLARE_CYCLE_STAT(TEXT("UMRMeshComponent.ClearAllBrickData"), STAT_UMRMeshComponent_ClearAllBrickData, STATGROUP_MRMESH)
676 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(ClearBrickDataTask, GET_STATID(STAT_UMRMeshComponent_ClearAllBrickData), nullptr, ENamedThreads::GameThread)
```

<a id="sym-1457344"></a>

## UMRMeshComponent::SendBrickData_Internal

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 679 · function

```
void UMRMeshComponent::SendBrickData_Internal(IMRMesh::FSendBrickDataArgs Args)
```

AST · строки 679–781

```
681 Вызывает check(IsInGameThread())
682 Объявляет — const bool bHasBrickData = Args.Indices.Num() > 0 && Args.PositionData.Num() > 0;
684 Вызывает OnBrickDataUpdatedDelegate.Broadcast(this, Args)
686 Вызывает UE_LOGF(LogMrMesh, Log, "SendBrickData_Internal() processing brick %llu with %i triangles", Args.BrickId, Args.Indices.Num() / 3)
689 Если (IsValidChecked(this) && !bNeverCreateCollisionMesh)
691   Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateCollision)
693   Объявляет — UWorld* World = GetWorld();
694   Если (World && World->GetPhysicsScene())
696     Объявляет — int32 BodyIndex = BodyIds.Find(Args.BrickId);
698     Если (bHasBrickData)
700       Записывает в bPhysicsStateCreated значение true
702       Если (BodyIndex == INDEX_NONE)
704         Объявляет — TObjectPtr<UMRMeshBodyHolder> NewBodyHolder = NewObject<UMRMeshBodyHolder>(this, NAME_None, (IsTemplate() ? RF_Public | RF_ArchetypeObject : RF_NoFlags));
705         Вызывает NewBodyHolder->Initialize(Args.BrickId)
706         Вызывает BodyHolders.Add(NewBodyHolder)
707         Записывает в BodyIndex значение BodyIds.Add(Args.BrickId)
710       Объявляет — UMRMeshBodyHolder& BodyHolder = *BodyHolders[BodyIndex].Get();
711       Вызывает check(BodyHolder.BrickId == Args.BrickId)
714       Вызывает BodyHolder.AbortCook()
716       Вызывает BodyHolder.Update(Args)
718       Объявляет — const bool bUseAsyncCook = bUseAsyncCooking && World->IsGameWorld();
719       Если (bUseAsyncCook)
721         Записывает в BodyHolder.bCookInProgress значение true
722         Вызывает BodyHolder.BodySetup->CreatePhysicsMeshesAsync(FOnAsyncPhysicsCookFinished::CreateUObject(&BodyHolder, &UMRMeshBodyHolder::FinishPhysicsAsyncCook, BodyHolder.BodySetup.Get()))
724       Иначе
727         Записывает в BodyHolder.BodySetup->bHasCookedCollisionData значение true
728         Вызывает BodyHolder.BodySetup->InvalidatePhysicsData()
729         Вызывает BodyHolder.BodySetup->CreatePhysicsMeshes()
730         Вызывает RecreatePhysicsState()
732         Вызывает SuggestNavMeshUpdate()
735     Иначе
737       Если (BodyIndex != INDEX_NONE)
739         Вызывает RemoveBodyInstance(BodyIndex)
741         Вызывает SuggestNavMeshUpdate()
743       Иначе
750   Иначе
753     Вызывает UE_LOGF(LogMrMesh, Warning, "UMRMeshComponent::SendBrickData_Internal tried to cook collision without a world or in a world without physics!  No collision cooked.")
758 Если (bCreateMeshProxySections)
760   Если (SceneProxy != nullptr && GIsThreadedRendering)
763     Объявляет — UMRMeshComponent* This = this;
764     Вызывает ENQUEUE_RENDER_COMMAND(FSendBrickDataLambda)( [This, Args, bHasBrickData](FRHICommandListImmediate& RHICmdList) { FMRMeshProxy* MRMeshProxy = static_cast<FMRMeshProxy*>(This->SceneProxy); if (MRMeshProxy) { MRMeshProxy->RenderThread_RemoveSection(Args.BrickId); if (bHasBrickData) { MRMeshProxy->RenderThread_UploadNewSection(Args); } } } )
```

<a id="sym-1457345"></a>

## UMRMeshComponent::SendBrickData_Internal::__anon66aea0ed0202

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 766 · function

```
UMRMeshComponent::SendBrickData_Internal::__anon66aea0ed0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 766–777

```
765 Захват лямбды — [This, Args, bHasBrickData]
767 Объявляет — FMRMeshProxy* MRMeshProxy = static_cast<FMRMeshProxy*>(This->SceneProxy);
768 Если (MRMeshProxy)
770   Вызывает MRMeshProxy->RenderThread_RemoveSection(Args.BrickId)
772   Если (bHasBrickData)
774     Вызывает MRMeshProxy->RenderThread_UploadNewSection(Args)
```

<a id="sym-1457346"></a>

## UMRMeshComponent::RemoveBodyInstance

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 783 · function

```
void UMRMeshComponent::RemoveBodyInstance(int32 BodyIndex)
```

AST · строки 783–789

```
785 Объявляет — auto& BH = BodyHolders[BodyIndex];
786 Вызывает BH->Cleanup()
787 Вызывает BodyHolders.RemoveAtSwap(BodyIndex)
788 Вызывает BodyIds.RemoveAtSwap(BodyIndex)
```

<a id="sym-1457347"></a>

## UMRMeshComponent::OnUpdateTransform

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 791 · function

```
void UMRMeshComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

AST · строки 791–800

```
793 Вызывает Super::OnUpdateTransform(UpdateTransformFlags, Teleport)
795 Перебор — for (auto& BH : BodyHolders)
797   Вызывает BH->BodyInstance.SetBodyTransform(GetComponentTransform(), Teleport)
798   Вызывает BH->BodyInstance.UpdateBodyScale(GetComponentTransform().GetScale3D())
```

<a id="sym-1457348"></a>

## UMRMeshComponent::ClearAllBrickData_Internal

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 802 · function

```
void UMRMeshComponent::ClearAllBrickData_Internal()
```

AST · строки 802–828

```
804 Вызывает check(IsInGameThread())
806 Цикл — for (int32 i = BodyIds.Num()-1; i >= 0; i--)
808   Вызывает RemoveBodyInstance(i)
812 Объявляет — UMRMeshComponent* This = this;
813 Вызывает ENQUEUE_RENDER_COMMAND(FClearAllBricksLambda)( [This](FRHICommandListImmediate& RHICmdList) { FMRMeshProxy* MRMeshProxy = static_cast<FMRMeshProxy*>(This->SceneProxy); if (MRMeshProxy) { MRMeshProxy->RenderThread_RemoveAllSections(); } } )
824 Если (OnClear().IsBound())
826   Вызывает OnClear().Broadcast()
```

<a id="sym-1457349"></a>

## UMRMeshComponent::ClearAllBrickData_Internal::__anon66aea0ed0302

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 815 · function

```
UMRMeshComponent::ClearAllBrickData_Internal::__anon66aea0ed0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 815–821

```
814 Захват лямбды — [This]
816 Объявляет — FMRMeshProxy* MRMeshProxy = static_cast<FMRMeshProxy*>(This->SceneProxy);
817 Если (MRMeshProxy)
819   Вызывает MRMeshProxy->RenderThread_RemoveAllSections()
```

<a id="sym-1457350"></a>

## UMRMeshComponent::SetMaterial

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 830 · function

```
void UMRMeshComponent::SetMaterial(int32 ElementIndex,class UMaterialInterface * InMaterial)
```

AST · строки 830–837

```
832 Если (Material != InMaterial)
834   Записывает в Material значение InMaterial
835   Вызывает MarkRenderDynamicDataDirty()
```

<a id="sym-1457351"></a>

## UMRMeshComponent::GetMaterial

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 839 · function

```
UMaterialInterface * UMRMeshComponent::GetMaterial(int32 ElementIndex) const
```

AST · строки 839–842

```
841 Возвращает Material
```

<a id="sym-1457352"></a>

## UMRMeshComponent::SetWireframeMaterial

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 844 · function

```
void UMRMeshComponent::SetWireframeMaterial(class UMaterialInterface * InMaterial)
```

AST · строки 844–851

```
846 Если (WireframeMaterial != InMaterial)
848   Записывает в WireframeMaterial значение InMaterial
849   Вызывает MarkRenderDynamicDataDirty()
```

<a id="sym-1457353"></a>

## UMRMeshComponent::SendRenderDynamicData_Concurrent

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 853 · function

```
void UMRMeshComponent::SendRenderDynamicData_Concurrent()
```

AST · строки 853–873

```
855 Вызывает Super::SendRenderDynamicData_Concurrent()
857 Если (SceneProxy)
860   Объявляет — UMRMeshComponent* This = this;
861   Объявляет — auto InMaterial = GetMaterialToUse();
862   Объявляет — bool bUseWireframeLocal = bUseWireframe;
863   Вызывает ENQUEUE_RENDER_COMMAND(FSetMaterialLambda)( [This, bUseWireframeLocal, InMaterial](FRHICommandListImmediate& RHICmdList) { FMRMeshProxy* MRMeshProxy = static_cast<FMRMeshProxy*>(This->SceneProxy); if (MRMeshProxy) { MRMeshProxy->RenderThread_SetMaterial(bUseWireframeLocal, InMaterial); } })
```

<a id="sym-1457354"></a>

## UMRMeshComponent::SendRenderDynamicData_Concurrent::__anon66aea0ed0402

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 865 · function

```
UMRMeshComponent::SendRenderDynamicData_Concurrent::__anon66aea0ed0402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 865–871

```
864 Захват лямбды — [This, bUseWireframeLocal, InMaterial]
866 Объявляет — FMRMeshProxy* MRMeshProxy = static_cast<FMRMeshProxy*>(This->SceneProxy);
867 Если (MRMeshProxy)
869   Вызывает MRMeshProxy->RenderThread_SetMaterial(bUseWireframeLocal, InMaterial)
```

<a id="sym-1457355"></a>

## UMRMeshComponent::DoCustomNavigableGeometryExport

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 875 · function

```
bool UMRMeshComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

AST · строки 875–886

```
877 Вызывает check(bHasCustomNavigableGeometry)
879 Перебор — for (auto& BH : BodyHolders)
881   Вызывает check(BH->BodySetup)
882   Вызывает GeomExport.ExportRigidBodySetup(*BH->BodySetup, GetComponentTransform())
885 Возвращает false
```

<a id="sym-1457356"></a>

## UMRMeshComponent::SuggestNavMeshUpdate

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 888 · function

```
void UMRMeshComponent::SuggestNavMeshUpdate()
```

AST · строки 888–897

```
890 Записывает в bNavMeshUpdateSuggested значение true
892 Если (bUpdateNavMeshOnMeshUpdate && bHasCustomNavigableGeometry)
894   Записывает в bNavMeshUpdateSuggested значение false
895   Вызывает UpdateNavigationData()
```

<a id="sym-1457357"></a>

## UMRMeshComponent::RequestNavMeshUpdate

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 899 · function

```
void UMRMeshComponent::RequestNavMeshUpdate()
```

AST · строки 899–905

```
901 Если (bNavMeshUpdateSuggested == true)
903   Вызывает ForceNavMeshUpdate()
```

<a id="sym-1457358"></a>

## UMRMeshComponent::ForceNavMeshUpdate

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 907 · function

```
void UMRMeshComponent::ForceNavMeshUpdate()
```

AST · строки 907–918

```
909 Если (bHasCustomNavigableGeometry)
911   Записывает в bNavMeshUpdateSuggested значение false
912   Вызывает UpdateNavigationData()
914 Иначе
916   Вызывает UE_LOGF(LogMrMesh, Log, "ForceNavMeshUpdate() called, but this MRMesh component has bCanEverAffectNavigation==false.  Ignoring forced update.")
```

<a id="sym-1457359"></a>

## UMRMeshComponent::Clear

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 920 · function

```
void UMRMeshComponent::Clear()
```

AST · строки 920–924

```
922 Вызывает ClearAllBrickData()
923 Вызывает UE_LOGF(LogMrMesh, Log, "Clearing all brick data")
```

<a id="sym-1457360"></a>

## FMeshArrayHolder::FMeshArrayHolder

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 937 · function

```
FMeshArrayHolder::FMeshArrayHolder(TArray<FVector3f> & InVertices,TArray<MRMESH_INDEX_TYPE> & InIndices,TArray<FVector2D> & UVData,TArray<FPackedNormal> & TangentXZData,TArray<FColor> & ColorData)
```

AST · строки 937–975

```
938 Инициализирует — : Indices(MoveTemp(InIndices))
940 Объявляет — const int32 CurrentNumVertices = InVertices.Num();
943 Вызывает Vertices.AddUninitialized(CurrentNumVertices)
944 Цикл — for (int i = 0; i < CurrentNumVertices; i++)
946   Записывает в Vertices[i] значение InVertices[i]
949 Если (UVData.Num() == CurrentNumVertices)
951   Записывает в BogusUVs значение MoveTemp(UVData)
953 Иначе
955   Вызывает BogusUVs.AddZeroed(CurrentNumVertices)
958 Если (ColorData.Num() == CurrentNumVertices)
960   Записывает в BogusColors значение MoveTemp(ColorData)
962 Иначе
964   Вызывает BogusColors.AddZeroed(CurrentNumVertices)
967 Если (TangentXZData.Num() == CurrentNumVertices * 2)
969   Записывает в BogusTangents значение MoveTemp(TangentXZData)
971 Иначе
973   Вызывает BogusTangents.AddZeroed(CurrentNumVertices * 2)
```

<a id="sym-1457361"></a>

## FMeshArrayHolder::FMeshArrayHolder

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 977 · function

```
FMeshArrayHolder::FMeshArrayHolder(TArray<FVector> & InVertices,TArray<MRMESH_INDEX_TYPE> & InIndices,TArray<FVector2D> & UVData,TArray<FPackedNormal> & TangentXZData,TArray<FColor> & ColorData)
```

AST · строки 977–1009

```
978 Инициализирует — : Vertices(MoveTemp(InVertices)) , Indices(MoveTemp(InIndices))
981 Объявляет — const int32 CurrentNumVertices = Vertices.Num();
983 Если (UVData.Num() == CurrentNumVertices)
985   Записывает в BogusUVs значение MoveTemp(UVData)
987 Иначе
989   Вызывает BogusUVs.AddZeroed(CurrentNumVertices)
992 Если (ColorData.Num() == CurrentNumVertices)
994   Записывает в BogusColors значение MoveTemp(ColorData)
996 Иначе
998   Вызывает BogusColors.AddZeroed(CurrentNumVertices)
1001 Если (TangentXZData.Num() == CurrentNumVertices * 2)
1003   Записывает в BogusTangents значение MoveTemp(TangentXZData)
1005 Иначе
1007   Вызывает BogusTangents.AddZeroed(CurrentNumVertices * 2)
```

<a id="sym-1457362"></a>

## UMRMeshComponent::UpdateMesh

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 1012 · function

```
void UMRMeshComponent::UpdateMesh(const FVector & InLocation,const FQuat & InRotation,const FVector & Scale,TArray<FVector3f> & Vertices,TArray<MRMESH_INDEX_TYPE> & Indices,TArray<FVector2D> UVData,TArray<FPackedNormal> TangentXZData,TArray<FColor> ColorData)
```

AST · строки 1012–1042

```
1014 Вызывает SetRelativeLocationAndRotation(InLocation, InRotation)
1015 Вызывает SetRelativeScale3D(Scale)
1018 Объявляет — TSharedPtr<FMeshArrayHolder, ESPMode::ThreadSafe> MeshHolder = MakeShared<FMeshArrayHolder>(Vertices, Indices, UVData, TangentXZData, ColorData);
1022 Объявляет — FBox bounds = FBox(ForceInit);
1023 Объявляет — const int Num = Vertices.Num();
1024 Цикл — for (int i = 0; i < Num; i++)
1026   Обновляет bounds операцией += с (FVector)Vertices[i]
1028 Записывает в bounds значение bounds.TransformBy(FTransform(InRotation.Rotator(), InLocation, Scale))
1030 Вызывает SendBrickData_Internal(IMRMesh::FSendBrickDataArgs { MeshHolder, 0, MeshHolder->Vertices, MeshHolder->BogusUVs, MeshHolder->BogusTangents, MeshHolder->BogusColors, MeshHolder->Indices, bounds } )
```

<a id="sym-1457363"></a>

## UMRMeshComponent::UpdateMesh

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 1044 · function

```
void UMRMeshComponent::UpdateMesh(const FVector & InLocation,const FQuat & InRotation,const FVector & Scale,TArray<FVector> & Vertices,TArray<MRMESH_INDEX_TYPE> & Indices,TArray<FVector2D> UVData,TArray<FPackedNormal> TangentXZData,TArray<FColor> ColorData)
```

AST · строки 1044–1068

```
1046 Вызывает SetRelativeLocationAndRotation(InLocation, InRotation)
1047 Вызывает SetRelativeScale3D(Scale)
1050 Объявляет — FBox bounds = FBox(Vertices).TransformBy(FTransform(InRotation.Rotator(), InLocation, Scale));
1053 Объявляет — TSharedPtr<FMeshArrayHolder, ESPMode::ThreadSafe> MeshHolder(new FMeshArrayHolder(Vertices, Indices, UVData, TangentXZData, ColorData));
1056 Вызывает SendBrickData_Internal(IMRMesh::FSendBrickDataArgs { MeshHolder, 0, MeshHolder->Vertices, MeshHolder->BogusUVs, MeshHolder->BogusTangents, MeshHolder->BogusColors, MeshHolder->Indices, bounds } )
```

<a id="sym-1457364"></a>

## UMRMeshComponent::SetEnableMeshOcclusion

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 1070 · function

```
void UMRMeshComponent::SetEnableMeshOcclusion(bool bEnable)
```

AST · строки 1070–1089

```
1072 Записывает в bEnableOcclusion значение bEnable
1075 Если (SceneProxy)
1077   Объявляет — UMRMeshComponent* This = this;
1078   Вызывает ENQUEUE_RENDER_COMMAND(FSetEnableMeshOcclusionLambda)( [This,bEnable](FRHICommandListImmediate& RHICmdList) { FMRMeshProxy* MRMeshProxy = static_cast<FMRMeshProxy*>(This->SceneProxy); if (MRMeshProxy) { MRMeshProxy->SetEnableMeshOcclusion(bEnable); } } )
```

<a id="sym-1457365"></a>

## UMRMeshComponent::SetEnableMeshOcclusion::__anon66aea0ed0502

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 1080 · function

```
UMRMeshComponent::SetEnableMeshOcclusion::__anon66aea0ed0502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1080–1086

```
1079 Захват лямбды — [This,bEnable]
1081 Объявляет — FMRMeshProxy* MRMeshProxy = static_cast<FMRMeshProxy*>(This->SceneProxy);
1082 Если (MRMeshProxy)
1084   Вызывает MRMeshProxy->SetEnableMeshOcclusion(bEnable)
```

<a id="sym-1457366"></a>

## UMRMeshComponent::SetWireframeColor

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 1091 · function

```
void UMRMeshComponent::SetWireframeColor(const FLinearColor & InColor)
```

AST · строки 1091–1105

```
1093 Записывает в WireframeColor значение InColor
1094 Если (auto MaterialInstance = Cast<UMaterialInstanceDynamic>(WireframeMaterial))
1096   Объявляет — static const FName ParamName("Color");
1097   Вызывает MaterialInstance->SetVectorParameterValue(ParamName, InColor)
1098   Вызывает MarkRenderDynamicDataDirty()
1100 Иначе
1102   Записывает в WireframeMaterial значение UMaterialInstanceDynamic::Create(WireframeMaterial, this)
1103   Вызывает SetWireframeColor(InColor)
```

<a id="sym-1457367"></a>

## UMRMeshComponent::SetUseWireframe

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 1107 · function

```
void UMRMeshComponent::SetUseWireframe(bool InbUseWireframe)
```

AST · строки 1107–1111

```
1109 Записывает в bUseWireframe значение InbUseWireframe
1110 Вызывает MarkRenderDynamicDataDirty()
```

<a id="sym-1457368"></a>

## UMRMeshComponent::GetMaterialToUse

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 1113 · function

```
UMaterialInterface * UMRMeshComponent::GetMaterialToUse() const
```

AST · строки 1113–1127

```
1115 Если (bUseWireframe && WireframeMaterial)
1117   Возвращает WireframeMaterial
1119 Иначе
1119   Если (Material)
1121     Возвращает Material
1123   Иначе
1125     Возвращает UMaterial::GetDefaultMaterial(MD_Surface)
```

<a id="sym-1457369"></a>

## UMRMeshBodyHolder::Initialize

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 1129 · function

```
void UMRMeshBodyHolder::Initialize(IMRMesh::FBrickId InBrickId)
```

AST · строки 1129–1143

```
1131 Вызывает check(BodySetup == nullptr)
1133 Записывает в BrickId значение InBrickId
1135 Записывает в BodySetup значение NewObject<UBodySetup>(this, NAME_None, (IsTemplate() ? RF_Public | RF_ArchetypeObject : RF_NoFlags))
1136 Записывает в BodySetup->BodySetupGuid значение FGuid::NewGuid()
1137 Записывает в BodySetup->bGenerateMirroredCollision значение false
1138 Записывает в BodySetup->bHasCookedCollisionData значение true
1140 Записывает в BodySetup->CollisionTraceFlag значение CTF_UseComplexAsSimple
1142 Записывает в bCookInProgress значение false
```

<a id="sym-1457370"></a>

## UMRMeshBodyHolder::Update

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 1145 · function

```
void UMRMeshBodyHolder::Update(const IMRMesh::FSendBrickDataArgs & Args)
```

AST · строки 1145–1153

```
1147 Вызывает check(BodySetup != nullptr)
1148 Вызывает check(BrickId == Args.BrickId)
1149 Записывает в BrickDataReceipt значение Args.BrickDataReceipt
1150 Записывает в PositionData значение &Args.PositionData
1151 Записывает в Indices значение &Args.Indices
1152 Записывает в Bounds значение Args.Bounds
```

<a id="sym-1457371"></a>

## UMRMeshBodyHolder::AbortCook

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 1155 · function

```
void UMRMeshBodyHolder::AbortCook()
```

AST · строки 1155–1164

```
1157 Если (bCookInProgress)
1159   Вызывает BodySetup->AbortPhysicsMeshAsyncCreation()
1160   Записывает в bCookInProgress значение false
1162   Вызывает ReleaseArgData()
```

<a id="sym-1457372"></a>

## UMRMeshBodyHolder::ReleaseArgData

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 1166 · function

```
void UMRMeshBodyHolder::ReleaseArgData()
```

AST · строки 1166–1174

```
1169 Записывает в PositionData значение nullptr
1170 Записывает в Indices значение nullptr
1171 Вызывает BrickDataReceipt.Reset()
```

<a id="sym-1457373"></a>

## UMRMeshBodyHolder::Cleanup

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 1176 · function

```
void UMRMeshBodyHolder::Cleanup()
```

AST · строки 1176–1182

```
1178 Вызывает AbortCook()
1179 Вызывает ReleaseArgData()
1181 Вызывает BodyInstance.TermBody()
```

<a id="sym-1457374"></a>

## UMRMeshBodyHolder::GetTriMeshSizeEstimates

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 1184 · function

```
bool UMRMeshBodyHolder::GetTriMeshSizeEstimates(struct FTriMeshCollisionDataEstimates & OutTriMeshEstimates,bool bInUseAllTriData) const
```

AST · строки 1184–1192

```
1186 Если (BrickDataReceipt.IsValid() && Indices->Num() > 0)
1188   Записывает в OutTriMeshEstimates.VerticeCount значение PositionData->Num()
1191 Возвращает true
```

<a id="sym-1457375"></a>

## UMRMeshBodyHolder::GetPhysicsTriMeshData

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 1194 · function

```
bool UMRMeshBodyHolder::GetPhysicsTriMeshData(struct FTriMeshCollisionData * CollisionData,bool InUseAllTriData)
```

AST · строки 1194–1225

```
1196 Если (BrickDataReceipt.IsValid() && Indices->Num() > 0)
1199   Вызывает CollisionData->Vertices.AddUninitialized(PositionData->Num())
1200   Цикл — for (auto Position = 0; Position < PositionData->Num(); ++Position)
1202     Записывает в CollisionData->Vertices[Position] значение (FVector3f)(*PositionData)[Position]
1206   Объявляет — const auto& IndicesR = *Indices;
1207   Вызывает CollisionData->Indices.Reset(IndicesR.Num() / 3)
1208   Цикл — for (auto Index = 0; Index < IndicesR.Num(); Index += 3)
1210     Объявляет — FTriIndices Face;
1211     Записывает в Face.v0 значение IndicesR[Index]
1212     Записывает в Face.v1 значение IndicesR[Index + 1]
1213     Записывает в Face.v2 значение IndicesR[Index + 2]
1214     Вызывает CollisionData->Indices.Add(Face)
1217   Записывает в CollisionData->bFlipNormals значение true
1218   Записывает в CollisionData->bDeformableMesh значение true
1219   Записывает в CollisionData->bFastCook значение true
1221   Возвращает true
1224 Возвращает false
```

<a id="sym-1457376"></a>

## UMRMeshBodyHolder::ContainsPhysicsTriMeshData

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 1226 · function

```
bool UMRMeshBodyHolder::ContainsPhysicsTriMeshData(bool InUseAllTriData) const
```

AST · строки 1226–1229

```
1228 Возвращает (BrickDataReceipt.IsValid() && Indices->Num() > 0)
```

<a id="sym-1457377"></a>

## UMRMeshBodyHolder::FinishPhysicsAsyncCook

Source/Runtime/MRMesh/Private/MRMeshComponent.cpp, строка 1232 · function

```
void UMRMeshBodyHolder::FinishPhysicsAsyncCook(bool bSuccess,UBodySetup * FinishedBodySetup)
```

AST · строки 1232–1244

```
1234 Объявляет — UMRMeshComponent* MRMeshComponent = Cast<UMRMeshComponent>(GetOuter());
1235 Если (MRMeshComponent)
1237   Объявляет — FTransform BodyTransform = MRMeshComponent->GetComponentTransform();
1238   Вызывает BodyInstance.TermBody()
1239   Вызывает BodyInstance.InitBody(BodySetup, BodyTransform, MRMeshComponent, GetWorld()->GetPhysicsScene())
1240   Вызывает BodyInstance.CopyRuntimeBodyInstancePropertiesFrom(MRMeshComponent->GetBodyInstance())
1242   Вызывает MRMeshComponent->SuggestNavMeshUpdate()
```

<a id="sym-1457378"></a>

## IMPLEMENT_MODULE

Source/Runtime/MRMesh/Private/MRMeshModule.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FMRMeshModule,MRMesh)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1457379"></a>

## FMockDataMeshTrackerImpl::FMockDataMeshTrackerImpl

Source/Runtime/MRMesh/Private/MockDataMeshTrackerComponent.cpp, строка 19 · function

```
FMockDataMeshTrackerImpl::FMockDataMeshTrackerImpl()
```

AST · строки 19–106

```
20 Инициализирует — : MeshBrickIndex(0)
22 Объявляет — const int VertCount = 16;
23 Объявляет — FVector Verts[VertCount] = { FVector(0.0f,0.0f,0.0f), FVector(10.0f,0.0f,0.0f), FVector(20.0f,0.0f,0.0f), FVector(30.0f,0.0f,0.0f), FVector(0.0f,10.0f,0.0f), FVector(10.0f,10.0f,10.0f), FVector(20.0f,10.0f,10.0f), FVector(30.0f,10.0f,0.0f), FVector(0.0f,20.0f,0.0f), FVector(10.0f,20.0f,10.0f), FVector(20.0f,20.0f,10.0f), FVector(30.0f,20.0f,0.0f), FVector(0.0f,30.0f,0.0f), FVector(10.0f,30.0f,0.0f), FVector(20.0f,30.0f,0.0f), FVector(30.0f,30.0f,0.0f), };
45 Объявляет — FVector Normals[VertCount];
46 Объявляет — const FVector Center(0.15f, 0.15f, 0.0f);
47 Цикл — for (int32 i = 0; i < VertCount; ++i)
49   Записывает в Normals[i] значение (Verts[i] - Center)
50   Вызывает Normals[i].Normalize()
52 Объявляет — const int32 IndexCount = 54;
53 Объявляет — MRMESH_INDEX_TYPE Indices[IndexCount] = { 0,4,5, 0,5,1, 1,5,6, 1,6,2, 2,6,7, 2,7,3, 4,8,9, 4,9,5, 5,9,10, 5,10,6, 6,10,11, 6,11,7, 8,12,13, 8,13,9, 9,13,14, 9,14,10, 10,14,15, 10,15,11 };
77 Объявляет — const int NumBlocks = 4;
78 Вызывает RawMockMeshData.AddDefaulted(NumBlocks)
80 Цикл — for (int32 i = 0; i < NumBlocks; ++i)
82   Объявляет — FRawMockMeshData& Data = RawMockMeshData[i];
83   Вызывает Data.Vertices.Reserve(VertCount)
84   Вызывает Data.Normals.Reserve(VertCount)
85   Цикл — for (int32 j = 0; j < VertCount; ++j)
87     Вызывает Data.Vertices.Add(Verts[j])
88     Вызывает Data.Normals.Add(Normals[j])
90   Вызывает Data.Indices.Reserve(IndexCount)
91   Цикл — for (int32 j = 0; j < IndexCount; ++j)
93     Вызывает Data.Indices.Add(Indices[j])
98 Цикл — for (int32 i = 0; i < NumBlocks; ++i)
100   Объявляет — FRawMockMeshData& Data = RawMockMeshData[i];
101   Цикл — for (int32 j = 0; j < VertCount; ++j)
103     Обновляет Data.Vertices[j].X операцией += с i * 30.0f
```

<a id="sym-1457380"></a>

## FMockDataMeshTrackerImpl::FCachedMeshData::Disconnect

Source/Runtime/MRMesh/Private/MockDataMeshTrackerComponent.cpp, строка 141 · function

```
void FMockDataMeshTrackerImpl::FCachedMeshData::Disconnect()
```

Выполняет присваивание Owner из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–144

```
143 Записывает в Owner значение nullptr
```

<a id="sym-1457381"></a>

## FMockDataMeshTrackerImpl::FCachedMeshData::Recycle

Source/Runtime/MRMesh/Private/MockDataMeshTrackerComponent.cpp, строка 147 · function

```
void FMockDataMeshTrackerImpl::FCachedMeshData::Recycle(SharedPtr & MeshData)
```

AST · строки 147–166

```
149 Объявляет — FMockDataMeshTrackerImpl* TempOwner = Owner;
150 Записывает в Owner значение nullptr
152 Записывает в BrickId значение 0
153 Вызывает OffsetVertices.Reset()
154 Вызывает WorldVertices.Reset()
155 Вызывает Triangles.Reset()
156 Вызывает Normals.Reset()
157 Вызывает UV0.Reset()
158 Вызывает VertexColors.Reset()
159 Вызывает Tangents.Reset()
160 Вызывает Confidence.Reset()
162 Если (TempOwner)
164   Вызывает TempOwner->FreeMeshDataCache(MeshData)
```

<a id="sym-1457382"></a>

## FMockDataMeshTrackerImpl::FCachedMeshData::Init

Source/Runtime/MRMesh/Private/MockDataMeshTrackerComponent.cpp, строка 168 · function

```
void FMockDataMeshTrackerImpl::FCachedMeshData::Init(FMockDataMeshTrackerImpl * InOwner)
```

AST · строки 168–172

```
170 Вызывает check(!Owner)
171 Записывает в Owner значение InOwner
```

<a id="sym-1457383"></a>

## FMockDataMeshTrackerImpl::FMeshTrackerComponentBrickDataReceipt::FMeshTrackerComponentBrickDataReceipt

Source/Runtime/MRMesh/Private/MockDataMeshTrackerComponent.cpp, строка 180 · function

```
FMockDataMeshTrackerImpl::FMeshTrackerComponentBrickDataReceipt::FMeshTrackerComponentBrickDataReceipt(FCachedMeshData::SharedPtr & MeshData)
```

AST · строки 180–183

```
180 Инициализирует — : CachedMeshData(MeshData)
182 Пустое тело функции.
```

<a id="sym-1457384"></a>

## FMockDataMeshTrackerImpl::FMeshTrackerComponentBrickDataReceipt::~FMeshTrackerComponentBrickDataReceipt

Source/Runtime/MRMesh/Private/MockDataMeshTrackerComponent.cpp, строка 184 · function

```
FMockDataMeshTrackerImpl::FMeshTrackerComponentBrickDataReceipt::~FMeshTrackerComponentBrickDataReceipt()
```

Передаёт управление CachedMeshData->Recycle с аргументами CachedMeshData. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает CachedMeshData->Recycle(CachedMeshData)
```

<a id="sym-1457385"></a>

## FMockDataMeshTrackerImpl::AquireMeshDataCache

Source/Runtime/MRMesh/Private/MockDataMeshTrackerComponent.cpp, строка 192 · function

```
FCachedMeshData::SharedPtr FMockDataMeshTrackerImpl::AquireMeshDataCache()
```

AST · строки 192–208

```
194 Если (FreeCachedMeshDatas.Num() > 0)
196   Объявляет — FScopeLock ScopeLock(&FreeCachedMeshDatasMutex);
197   Объявляет — FCachedMeshData::SharedPtr CachedMeshData(FreeCachedMeshDatas.Pop(EAllowShrinking::No));
198   Вызывает CachedMeshData->Init(this)
199   Возвращает CachedMeshData
201 Иначе
203   Объявляет — FCachedMeshData::SharedPtr CachedMeshData(new FCachedMeshData());
204   Вызывает CachedMeshData->Init(this)
205   Вызывает CachedMeshDatas.Add(CachedMeshData)
206   Возвращает CachedMeshData
```

<a id="sym-1457386"></a>

## FMockDataMeshTrackerImpl::FreeMeshDataCache

Source/Runtime/MRMesh/Private/MockDataMeshTrackerComponent.cpp, строка 210 · function

```
void FMockDataMeshTrackerImpl::FreeMeshDataCache(FCachedMeshData::SharedPtr & DataCache)
```

AST · строки 210–214

```
212 Объявляет — FScopeLock ScopeLock(&FreeCachedMeshDatasMutex);
213 Вызывает FreeCachedMeshDatas.Add(DataCache)
```

<a id="sym-1457387"></a>

## FMockDataMeshTrackerImpl::Create

Source/Runtime/MRMesh/Private/MockDataMeshTrackerComponent.cpp, строка 219 · function

```
bool FMockDataMeshTrackerImpl::Create(const UMockDataMeshTrackerComponent & MeshTrackerComponent)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 219–222

```
221 Возвращает true
```

<a id="sym-1457388"></a>

## FMockDataMeshTrackerImpl::BeginDestroy

Source/Runtime/MRMesh/Private/MockDataMeshTrackerComponent.cpp, строка 224 · function

```
void FMockDataMeshTrackerImpl::BeginDestroy()
```

AST · строки 224–234

```
228 Перебор — for (FCachedMeshData::SharedPtr& Data : CachedMeshDatas)
230   Вызывает Data->Disconnect()
232 Вызывает CachedMeshDatas.Empty()
233 Вызывает FreeCachedMeshDatas.Empty()
```

<a id="sym-1457389"></a>

## FMockDataMeshTrackerImpl::Destroy

Source/Runtime/MRMesh/Private/MockDataMeshTrackerComponent.cpp, строка 236 · function

```
void FMockDataMeshTrackerImpl::Destroy()
```

AST · строки 236–238

```
237 Пустое тело функции.
```

<a id="sym-1457390"></a>

## UMockDataMeshTrackerComponent::UMockDataMeshTrackerComponent

Source/Runtime/MRMesh/Private/MockDataMeshTrackerComponent.cpp, строка 248 · function

```
UMockDataMeshTrackerComponent::UMockDataMeshTrackerComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 248–275

```
249 Инициализирует — : Super(ObjectInitializer) , VertexColorFromConfidenceZero(FLinearColor::Red) , VertexColorFromConfidenceOne(FLinearColor::Blue) , Impl(new FMockDataMeshTrackerImpl())
256 Записывает в PrimaryComponentTick.bCanEverTick значение true
257 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
258 Записывает в PrimaryComponentTick.TickGroup значение TG_PrePhysics
260 Записывает в bAutoActivate значение true
262 Вызывает BlockVertexColors.Add(FColor::Blue)
263 Вызывает BlockVertexColors.Add(FColor::Red)
264 Вызывает BlockVertexColors.Add(FColor::Green)
265 Вызывает BlockVertexColors.Add(FColor::Yellow)
266 Вызывает BlockVertexColors.Add(FColor::Cyan)
267 Вызывает BlockVertexColors.Add(FColor::Magenta)
269 Ветка препроцессора — #if WITH_EDITOR
270   Если (GIsEditor)
272     Вызывает FEditorDelegates::PrePIEEnded.AddUObject(this, &UMockDataMeshTrackerComponent::PrePIEEnded)
```

<a id="sym-1457391"></a>

## UMockDataMeshTrackerComponent::~UMockDataMeshTrackerComponent

Source/Runtime/MRMesh/Private/MockDataMeshTrackerComponent.cpp, строка 277 · function

```
UMockDataMeshTrackerComponent::~UMockDataMeshTrackerComponent()
```

AST · строки 277–280

```
279 Операция — delete Impl
```

<a id="sym-1457392"></a>

## UMockDataMeshTrackerComponent::ConnectMRMesh

Source/Runtime/MRMesh/Private/MockDataMeshTrackerComponent.cpp, строка 282 · function

```
void UMockDataMeshTrackerComponent::ConnectMRMesh(UMRMeshComponent * InMRMeshPtr)
```

AST · строки 282–307

```
284 Если (!InMRMeshPtr)
286   Вызывает UE_LOGF(LogMockMeshDataTracker, Warning, "MRMesh given is not valid. Ignoring this connect.")
288   Завершает вызов без значения
290 Иначе
290   Если (MRMesh)
292     Вызывает UE_LOGF(LogMockMeshDataTracker, Warning, "MeshTrackerComponent already has a MRMesh connected.  Ignoring this connect.")
294     Завершает вызов без значения
296   Иначе
296     Если (InMRMeshPtr->IsConnected())
298       Вызывает UE_LOGF(LogMockMeshDataTracker, Warning, "MRMesh is already connected to a UMockDataMeshTrackerComponent. Ignoring this connect.")
300       Завершает вызов без значения
302     Иначе
304       Вызывает InMRMeshPtr->SetConnected(true)
305       Записывает в MRMesh значение InMRMeshPtr
```

<a id="sym-1457393"></a>

## UMockDataMeshTrackerComponent::DisconnectMRMesh

Source/Runtime/MRMesh/Private/MockDataMeshTrackerComponent.cpp, строка 309 · function

```
void UMockDataMeshTrackerComponent::DisconnectMRMesh(class UMRMeshComponent * InMRMeshPtr)
```

AST · строки 309–330

```
311 Если (!MRMesh)
313   Вызывает UE_LOGF(LogMockMeshDataTracker, Warning, "MeshTrackerComponent MRMesh is already disconnected. Ignoring this disconnect.")
315   Завершает вызов без значения
317 Иначе
317   Если (InMRMeshPtr != MRMesh)
319     Вызывает UE_LOGF(LogMockMeshDataTracker, Warning, "MeshTrackerComponent MRMesh given is not the MRMesh connected. " "Ignoring this disconnect.")
322     Завершает вызов без значения
324   Иначе
326     Вызывает check(MRMesh->IsConnected())
327     Вызывает MRMesh->SetConnected(false)
329 Записывает в MRMesh значение nullptr
```

<a id="sym-1457394"></a>

## UMockDataMeshTrackerComponent::PostEditChangeProperty

Source/Runtime/MRMesh/Private/MockDataMeshTrackerComponent.cpp, строка 333 · function

```
void UMockDataMeshTrackerComponent::PostEditChangeProperty(FPropertyChangedEvent & e)
```

AST · строки 333–341

```
335 Если (e.Property != nullptr)
337   Вызывает UE_LOGF(LogMockMeshDataTracker, Log, "PostEditChangeProperty is changing MLMeshingSettings")
340 Вызывает Super::PostEditChangeProperty(e)
```

<a id="sym-1457395"></a>

## UMockDataMeshTrackerComponent::TickComponent

Source/Runtime/MRMesh/Private/MockDataMeshTrackerComponent.cpp, строка 344 · function

```
void UMockDataMeshTrackerComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 344–411

```
346 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
348 Если (!MRMesh)
350   Завершает вызов без значения
353 Если (!Impl->Create(*this))
355   Завершает вызов без значения
367 Вызывает MRMesh->SendRelativeTransform(FTransform::Identity)
369 Обновляет CurrentTime операцией += с DeltaTime
371 Если (ScanWorld && CurrentTime > LastUpdateTime + UpdateInterval)
373   Записывает в LastUpdateTime значение CurrentTime
374   Обновляет UpdateCount операцией += с 1
376   Объявляет — static int MockDataPattern = 0;
377   Если (MockDataPattern == 0)
381     Вызывает check(NumBlocks >= 3)
383     Объявляет — const int32 AddBlockIndex = (UpdateCount) % NumBlocks;
385     Объявляет — const int32 UpdateBlockIndex = (UpdateCount - 1) % NumBlocks;
387     Объявляет — const int32 RemoveBlockIndex = (UpdateCount - NumBlocks + 1) % NumBlocks;
389     Вызывает UE_LOGF(LogMockMeshDataTracker, Log, "TickComponent is updating Add: %i Update: %i Remove: %i", AddBlockIndex, UpdateBlockIndex, RemoveBlockIndex)
391     Вызывает UpdateBlock(AddBlockIndex)
392     Вызывает UpdateBlock(UpdateBlockIndex)
393     Вызывает RemoveBlock(RemoveBlockIndex)
395   Иначе
398     Вызывает UE_LOGF(LogMockMeshDataTracker, Log, "TickComponent is adding 4 blocks")
399     Вызывает UpdateBlock(0)
400     Вызывает UpdateBlock(1)
401     Вызывает UpdateBlock(2)
402     Вызывает UpdateBlock(3)
405   Объявляет — static bool bStopScanningEveryUpdate = false;
406   Если (bStopScanningEveryUpdate)
408     Записывает в ScanWorld значение false
```

<a id="sym-1457396"></a>

## UMockDataMeshTrackerComponent::RemoveBlock

Source/Runtime/MRMesh/Private/MockDataMeshTrackerComponent.cpp, строка 413 · function

```
void UMockDataMeshTrackerComponent::RemoveBlock(int32 BlockIndex)
```

AST · строки 413–446

```
416 Если (Impl->MeshBrickCache.Contains(BlockIndex))
418   Объявляет — const static TArray<FVector3f> EmptyVertices;
419   Объявляет — const static TArray<FVector2D> EmptyUVs;
420   Объявляет — const static TArray<FPackedNormal> EmptyTangents;
421   Объявляет — const static TArray<FColor> EmptyVertexColors;
422   Объявляет — const static TArray<MRMESH_INDEX_TYPE> EmptyTriangles;
423   Объявляет — const auto& BrickId = Impl->MeshBrickCache[BlockIndex];
424   Вызывает static_cast<IMRMesh*>(MRMesh)->SendBrickData(IMRMesh::FSendBrickDataArgs { nullptr, BrickId, EmptyVertices, EmptyUVs, EmptyTangents, EmptyVertexColors, EmptyTriangles } )
444   Вызывает Impl->MeshBrickCache.Remove(BlockIndex)
```

<a id="sym-1457397"></a>

## UMockDataMeshTrackerComponent::UpdateBlock

Source/Runtime/MRMesh/Private/MockDataMeshTrackerComponent.cpp, строка 448 · function

```
void UMockDataMeshTrackerComponent::UpdateBlock(int32 BlockIndex)
```

AST · строки 448–625

```
451 Объявляет — bool bBlockIsNew = false;
452 Если (!Impl->MeshBrickCache.Contains(BlockIndex))
454   Вызывает Impl->MeshBrickCache.Add(BlockIndex, Impl->MeshBrickIndex++)
455   Записывает в bBlockIsNew значение true
458 Объявляет — const FMockDataMeshTrackerImpl::FRawMockMeshData& RawMeshData = Impl->RawMockMeshData[BlockIndex];
461 Объявляет — FMockDataMeshTrackerImpl::FCachedMeshData::SharedPtr CurrentMeshDataCache = Impl->AquireMeshDataCache();
462 Объявляет — const auto& BrickId = Impl->MeshBrickCache[BlockIndex];
463 Записывает в CurrentMeshDataCache->BrickId значение BrickId
466 Объявляет — const FVector UpdateShiftVector = bBlockIsNew ? FVector::ZeroVector : FVector(0.0f, 0.0f, 15.0f);
467 Объявляет — const FVector VertexOffset = FVector::ZeroVector;
468 Объявляет — const int32 VertexCount = RawMeshData.Vertices.Num();
469 Вызывает CurrentMeshDataCache->OffsetVertices.Reserve(VertexCount)
470 Вызывает CurrentMeshDataCache->WorldVertices.Reserve(VertexCount)
471 Цикл — for (int32 v = 0; v < VertexCount; ++ v)
473   Вызывает CurrentMeshDataCache->OffsetVertices.Add(RawMeshData.Vertices[v] - VertexOffset + UpdateShiftVector)
474   Вызывает CurrentMeshDataCache->WorldVertices.Add(FVector3f(RawMeshData.Vertices[v] + UpdateShiftVector))
478 Объявляет — const int32 IndexCount = RawMeshData.Indices.Num();
479 Вызывает CurrentMeshDataCache->Triangles.Reserve(IndexCount)
480 Цикл — for (int32 i = 0; i < IndexCount; ++ i)
482   Вызывает CurrentMeshDataCache->Triangles.Add(static_cast<MRMESH_INDEX_TYPE>(RawMeshData.Indices[i]))
486 Вызывает CurrentMeshDataCache->Normals.Reserve(VertexCount)
487 Если (RequestNormals)
489   Цикл — for (int32 n = 0; n < VertexCount; ++ n)
491     Вызывает CurrentMeshDataCache->Normals.Add(RawMeshData.Normals[n])
495 Иначе
497   Цикл — for (int32 n = 0; n < VertexCount; ++ n)
499     Объявляет — FVector FakeNormal = CurrentMeshDataCache->OffsetVertices[n];
500     Вызывает FakeNormal.Normalize()
501     Вызывает CurrentMeshDataCache->Normals.Add(FakeNormal)
506 Вызывает CurrentMeshDataCache->Tangents.Reserve(VertexCount * 2)
507 Цикл — for (int32 t = 0; t < VertexCount; ++ t)
509   Объявляет — const FVector& Norm = CurrentMeshDataCache->Normals[t];
512   Объявляет — auto Perp = Norm.X < Norm.Z ? FVector(1.0f, 0.0f, 0.0f) : FVector(0.0f, 1.0f, 0.0f);
514   Объявляет — auto Tang = FVector::CrossProduct(Norm, Perp);
516   Вызывает CurrentMeshDataCache->Tangents.Add(Tang)
517   Вызывает CurrentMeshDataCache->Tangents.Add(Norm)
521 Если (RequestVertexConfidence)
523   Вызывает CurrentMeshDataCache->Confidence.Reserve(VertexCount)
524   Объявляет — const float Confidence = (float)BlockIndex / (float)NumBlocks;
525   Цикл — for (int32 c = 0; c < VertexCount; ++c)
527     Вызывает CurrentMeshDataCache->Confidence.Add(Confidence)
532 Выбор ветви — switch (VertexColorMode)
534   Ветка EMeshTrackerVertexColorMode::Confidence
536     Если (RequestVertexConfidence)
538       Вызывает CurrentMeshDataCache->VertexColors.Reserve(VertexCount)
539       Цикл — for (int32 v = 0; v < VertexCount; ++ v)
541         Объявляет — const FLinearColor VertexColor = FMath::Lerp(VertexColorFromConfidenceZero, VertexColorFromConfidenceOne, CurrentMeshDataCache->Confidence[v]);
543         Вызывает CurrentMeshDataCache->VertexColors.Add(VertexColor.ToFColor(false))
546     Иначе
548       Вызывает UE_LOGF(LogMockMeshDataTracker, Warning, "MeshTracker vertex color mode is Confidence " "but no confidence values available. Using white for all blocks.")
551     Выходит из ближайшего цикла или switch — break;
553   Ветка EMeshTrackerVertexColorMode::Block
555     Если (BlockVertexColors.Num() > 0)
557       Объявляет — const FColor& VertexColor = BlockVertexColors[BlockIndex % BlockVertexColors.Num()];
559       Вызывает CurrentMeshDataCache->VertexColors.Reserve(VertexCount)
560       Цикл — for (int32 v = 0; v < VertexCount; ++ v)
562         Вызывает CurrentMeshDataCache->VertexColors.Add(VertexColor)
565     Иначе
567       Вызывает UE_LOGF(LogMockMeshDataTracker, Warning, "MeshTracker vertex color mode is Block but " "no BlockVertexColors set. Using white for all blocks.")
570     Выходит из ближайшего цикла или switch — break;
572   Ветка EMeshTrackerVertexColorMode::None
574     Выходит из ближайшего цикла или switch — break;
576   Ветка default
577     Вызывает check(false)
578     Выходит из ближайшего цикла или switch — break;
582 Если (CurrentMeshDataCache->VertexColors.Num() == 0)
584   Вызывает CurrentMeshDataCache->VertexColors.Reserve(VertexCount)
585   Цикл — for (int32 v = 0; v < VertexCount; ++ v)
587     Вызывает CurrentMeshDataCache->VertexColors.Add(FColor::White)
592 Вызывает CurrentMeshDataCache->UV0.Reserve(VertexCount)
593 Цикл — for (int32 v = 0; v < VertexCount; ++ v)
595   Объявляет — const float FakeCoord = static_cast<float>(v) / static_cast<float>(VertexCount);
596   Вызывает CurrentMeshDataCache->UV0.Add(FVector2D(FakeCoord, FakeCoord))
600 Вызывает static_cast<IMRMesh*>(MRMesh)->SendBrickData(IMRMesh::FSendBrickDataArgs { TSharedPtr<IMRMesh::FBrickDataReceipt, ESPMode::ThreadSafe> (new FMockDataMeshTrackerImpl::FMeshTrackerComponentBrickDataReceipt(CurrentMeshDataCache)), CurrentMeshDataCache->BrickId, CurrentMeshDataCache->WorldVertices, CurrentMeshDataCache->UV0, CurrentMeshDataCache->Tangents, CurrentMeshDataCache->VertexColors, CurrentMeshDataCache->Triangles } )
614 Если (OnMeshTrackerUpdated.IsBound())
616   Если (sizeof(MRMESH_INDEX_TYPE) == sizeof(uint32))
619     Объявляет — TArray<int32> Triangles(reinterpret_cast<const int32*>(CurrentMeshDataCache-> Triangles.GetData()), CurrentMeshDataCache->Triangles.Num());
621     Вызывает OnMeshTrackerUpdated.Broadcast((int32)CurrentMeshDataCache->BrickId, CurrentMeshDataCache->OffsetVertices, Triangles, CurrentMeshDataCache->Normals, CurrentMeshDataCache->Confidence)
```

<a id="sym-1457398"></a>

## UMockDataMeshTrackerComponent::BeginDestroy

Source/Runtime/MRMesh/Private/MockDataMeshTrackerComponent.cpp, строка 627 · function

```
void UMockDataMeshTrackerComponent::BeginDestroy()
```

AST · строки 627–636

```
629 Вызывает Impl->BeginDestroy()
631 Если (MRMesh != nullptr)
633   Вызывает DisconnectMRMesh(MRMesh)
635 Вызывает Super::BeginDestroy()
```

<a id="sym-1457399"></a>

## UMockDataMeshTrackerComponent::FinishDestroy

Source/Runtime/MRMesh/Private/MockDataMeshTrackerComponent.cpp, строка 638 · function

```
void UMockDataMeshTrackerComponent::FinishDestroy()
```

AST · строки 638–648

```
640 Ветка препроцессора — #if WITH_EDITOR
641   Если (GIsEditor)
643     Вызывает FEditorDelegates::PrePIEEnded.RemoveAll(this)
646 Вызывает Impl->Destroy()
647 Вызывает Super::FinishDestroy()
```

<a id="sym-1457400"></a>

## UMockDataMeshTrackerComponent::PrePIEEnded

Source/Runtime/MRMesh/Private/MockDataMeshTrackerComponent.cpp, строка 651 · function

```
void UMockDataMeshTrackerComponent::PrePIEEnded(bool bWasSimulatingInEditor)
```

Передаёт управление Impl->Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 651–654

```
653 Вызывает Impl->Destroy()
```

<a id="sym-1457401"></a>

## FBaseMeshReconstructorModule::GetModularFeatureName

Source/Runtime/MRMesh/Public/BaseMeshReconstructorModule.h, строка 25 · function

```
FName FBaseMeshReconstructorModule::GetModularFeatureName()
```

AST · строки 25–29

```
27 Объявляет — static const FName ModularFeatureName = FName("MeshReconstructor");
28 Возвращает ModularFeatureName
```

<a id="sym-1457402"></a>

## FBaseMeshReconstructorModule::Get

Source/Runtime/MRMesh/Public/BaseMeshReconstructorModule.h, строка 36 · function

```
FBaseMeshReconstructorModule & FBaseMeshReconstructorModule::Get()
```

Границы Ctags · строки 36–43

```
40 Объявляет — TArray<FBaseMeshReconstructorModule*> MeshReconstructors = IModularFeatures::Get().GetModularFeatureImplementations<FBaseMeshReconstructorModule>(GetModularFeatureName());
41 Вызывает check(MeshReconstructors.Num() > 0)
42 Возвращает *MeshReconstructors[0]
```

<a id="sym-1457403"></a>

## FBaseMeshReconstructorModule::IsAvailable

Source/Runtime/MRMesh/Public/BaseMeshReconstructorModule.h, строка 50 · function

```
bool FBaseMeshReconstructorModule::IsAvailable()
```

AST · строки 50–53

```
52 Возвращает IModularFeatures::Get().IsModularFeatureAvailable(GetModularFeatureName())
```

<a id="sym-1457404"></a>

## FBaseMeshReconstructorModule::StartupModule

Source/Runtime/MRMesh/Public/BaseMeshReconstructorModule.h, строка 58 · function

```
void FBaseMeshReconstructorModule::StartupModule()
```

AST · строки 58–61

```
60 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-1457405"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 26 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMrMesh,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1457406"></a>

## IMRMesh::FBrickDataReceipt::~FBrickDataReceipt

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 34 · prototype

```
IMRMesh::FBrickDataReceipt::~FBrickDataReceipt()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1457407"></a>

## IMRMesh::SetConnected

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 51 · prototype

```
void IMRMesh::SetConnected(bool value)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457408"></a>

## IMRMesh::IsConnected

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 52 · prototype

```
bool IMRMesh::IsConnected() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457409"></a>

## IMRMesh::SendRelativeTransform

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 54 · prototype

```
void IMRMesh::SendRelativeTransform(const FTransform & Transform)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457410"></a>

## IMRMesh::SendBrickData

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 55 · prototype

```
void IMRMesh::SendBrickData(FSendBrickDataArgs Args)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457411"></a>

## IMRMesh::Clear

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 56 · prototype

```
void IMRMesh::Clear()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457412"></a>

## IMRMesh::ClearAllBrickData

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 57 · prototype

```
void IMRMesh::ClearAllBrickData()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457413"></a>

## UMRMeshBodyHolder::Initialize

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 68 · prototype

```
void UMRMeshBodyHolder::Initialize(IMRMesh::FBrickId InBrickId)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457369)

<a id="sym-1457414"></a>

## UMRMeshBodyHolder::Update

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 69 · prototype

```
void UMRMeshBodyHolder::Update(const IMRMesh::FSendBrickDataArgs & Args)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457370)

<a id="sym-1457415"></a>

## UMRMeshBodyHolder::AbortCook

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 70 · prototype

```
void UMRMeshBodyHolder::AbortCook()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457371)

<a id="sym-1457416"></a>

## UMRMeshBodyHolder::ReleaseArgData

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 71 · prototype

```
void UMRMeshBodyHolder::ReleaseArgData()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457372)

<a id="sym-1457417"></a>

## UMRMeshBodyHolder::Cleanup

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 72 · prototype

```
void UMRMeshBodyHolder::Cleanup()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457373)

<a id="sym-1457418"></a>

## UMRMeshBodyHolder::GetPhysicsTriMeshData

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 75 · prototype

```
bool UMRMeshBodyHolder::GetPhysicsTriMeshData(struct FTriMeshCollisionData * CollisionData,bool InUseAllTriData)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457375)

Комментарий исходника

```
~ Begin Interface_CollisionDataProvider Interface
```

<a id="sym-1457419"></a>

## UMRMeshBodyHolder::GetTriMeshSizeEstimates

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 76 · prototype

```
bool UMRMeshBodyHolder::GetTriMeshSizeEstimates(struct FTriMeshCollisionDataEstimates & OutTriMeshEstimates,bool bInUseAllTriData) const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457374)

<a id="sym-1457420"></a>

## UMRMeshBodyHolder::ContainsPhysicsTriMeshData

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 77 · prototype

```
bool UMRMeshBodyHolder::ContainsPhysicsTriMeshData(bool InUseAllTriData) const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457376)

<a id="sym-1457421"></a>

## UMRMeshBodyHolder::WantsNegXTriMesh

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 78 · function

```
bool UMRMeshBodyHolder::WantsNegXTriMesh()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–78

```
78 Возвращает false
```

<a id="sym-1457422"></a>

## UMRMeshBodyHolder::FinishPhysicsAsyncCook

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 82 · prototype

```
void UMRMeshBodyHolder::FinishPhysicsAsyncCook(bool bSuccess,UBodySetup * FinishedBodySetup)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457377)

Комментарий исходника

```
Once async physics cook is done, create needed state
```

<a id="sym-1457423"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 102 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMRMeshBrickDataUpdatedDelegate,const UMRMeshComponent *,const IMRMesh::FSendBrickDataArgs &)
```

Явное объявление · строки 102–102

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMRMeshBrickDataUpdatedDelegate,const UMRMeshComponent *,const IMRMesh::FSendBrickDataArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1457424"></a>

## UMRMeshComponent::BeginPlay

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 112 · prototype

```
void UMRMeshComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457327)

<a id="sym-1457425"></a>

## UMRMeshComponent::EndPlay

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 113 · prototype

```
void UMRMeshComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457328)

<a id="sym-1457426"></a>

## UMRMeshComponent::IsConnected

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 116 · function

```
bool UMRMeshComponent::IsConnected() const
```

AST · строки 116–116

```
116 Возвращает bConnected
```

<a id="sym-1457427"></a>

## UMRMeshComponent::SetConnected

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 118 · function

```
void UMRMeshComponent::SetConnected(bool value)
```

Выполняет присваивание bConnected из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–118

```
118 Записывает в bConnected значение value
```

<a id="sym-1457428"></a>

## UMRMeshComponent::SendRelativeTransform

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 119 · function

```
void UMRMeshComponent::SendRelativeTransform(const FTransform & Transform)
```

Передаёт управление SetRelativeTransform с аргументами Transform. Сам вызов записан как отдельная инструкция.

AST · строки 119–119

```
119 Вызывает SetRelativeTransform(Transform)
```

<a id="sym-1457429"></a>

## UMRMeshComponent::ForceNavMeshUpdate

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 125 · prototype

```
void UMRMeshComponent::ForceNavMeshUpdate()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457358)

Комментарий исходника

```
Force navmesh generation to run using the current collision data.  This will run even if the collision data has not been udpated! Unless you are changing navmesh settings or similar RequestNavMeshUpdate is reccomended.
```

<a id="sym-1457430"></a>

## UMRMeshComponent::RequestNavMeshUpdate

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 131 · prototype

```
void UMRMeshComponent::RequestNavMeshUpdate()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457357)

Комментарий исходника

```
Generate nav mesh if collision data has changed since the last nav mesh generation.
```

<a id="sym-1457431"></a>

## UMRMeshComponent::Clear

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 134 · prototype

```
void UMRMeshComponent::Clear()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457359)

<a id="sym-1457432"></a>

## UMRMeshComponent::SetMaterial

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 137 · prototype

```
void UMRMeshComponent::SetMaterial(int32 ElementIndex,class UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457350)

Комментарий исходника

```
UPrimitiveComponent.. public BP function needs to stay public to avoid nativization errors. (RR)
```

<a id="sym-1457433"></a>

## UMRMeshComponent::GetMaterial

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 138 · prototype

```
class:UMaterialInterface * UMRMeshComponent::GetMaterial(int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457351)

<a id="sym-1457434"></a>

## UMRMeshComponent::SetWireframeMaterial

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 142 · prototype

```
void UMRMeshComponent::SetWireframeMaterial(class UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457352)

Комментарий исходника

```
Set the wireframe material.
```

<a id="sym-1457435"></a>

## UMRMeshComponent::UpdateMesh

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 145 · prototype

```
void UMRMeshComponent::UpdateMesh(const FVector & InLocation,const FQuat & InRotation,const FVector & Scale,TArray<FVector> & Vertices,TArray<MRMESH_INDEX_TYPE> & Indices,TArray<FVector2D> UVData={},TArray<FPackedNormal> TangentXZData={},TArray<FColor> ColorData={})
```

[Разбор связанной реализации](symbols-1458.md#sym-1457363)

Комментарий исходника

```
Updates from iOS
```

<a id="sym-1457436"></a>

## UMRMeshComponent::UpdateMesh

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 146 · prototype

```
void UMRMeshComponent::UpdateMesh(const FVector & InLocation,const FQuat & InRotation,const FVector & Scale,TArray<FVector3f> & Vertices,TArray<MRMESH_INDEX_TYPE> & Indices,TArray<FVector2D> UVData={},TArray<FPackedNormal> TangentXZData={},TArray<FColor> ColorData={})
```

[Разбор связанной реализации](symbols-1458.md#sym-1457362)

<a id="sym-1457437"></a>

## UMRMeshComponent::SetEnableMeshOcclusion

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 149 · prototype

```
void UMRMeshComponent::SetEnableMeshOcclusion(bool bEnable)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457364)

<a id="sym-1457438"></a>

## UMRMeshComponent::GetEnableMeshOcclusion

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 152 · function

```
bool UMRMeshComponent::GetEnableMeshOcclusion() const
```

AST · строки 152–152

```
152 Возвращает bEnableOcclusion
```

<a id="sym-1457439"></a>

## UMRMeshComponent::SetUseWireframe

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 155 · prototype

```
void UMRMeshComponent::SetUseWireframe(bool bUseWireframe)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457367)

<a id="sym-1457440"></a>

## UMRMeshComponent::GetUseWireframe

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 158 · function

```
bool UMRMeshComponent::GetUseWireframe() const
```

AST · строки 158–158

```
158 Возвращает bUseWireframe
```

<a id="sym-1457441"></a>

## UMRMeshComponent::SetWireframeColor

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 161 · prototype

```
void UMRMeshComponent::SetWireframeColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457366)

<a id="sym-1457442"></a>

## UMRMeshComponent::GetWireframeColor

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 164 · function

```
const FLinearColor & UMRMeshComponent::GetWireframeColor() const
```

Границы Ctags · строки 164–164

```
164 Возвращает WireframeColor
```

<a id="sym-1457443"></a>

## UMRMeshComponent::GetMaterialToUse

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 166 · prototype

```
UMaterialInterface * UMRMeshComponent::GetMaterialToUse() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457368)

<a id="sym-1457444"></a>

## UMRMeshComponent::OnBrickDataUpdated

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 168 · function

```
FOnMRMeshBrickDataUpdatedDelegate & UMRMeshComponent::OnBrickDataUpdated()
```

Границы Ctags · строки 168–168

```
168 Возвращает OnBrickDataUpdatedDelegate
```

<a id="sym-1457445"></a>

## UMRMeshComponent::OnActorEnableCollisionChanged

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 171 · prototype

```
void UMRMeshComponent::OnActorEnableCollisionChanged()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457329)

<a id="sym-1457446"></a>

## UMRMeshComponent::UpdatePhysicsToRBChannels

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 172 · prototype

```
void UMRMeshComponent::UpdatePhysicsToRBChannels()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457337)

<a id="sym-1457447"></a>

## UMRMeshComponent::SetCollisionObjectType

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 174 · prototype

```
void UMRMeshComponent::SetCollisionObjectType(ECollisionChannel Channel)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457333)

<a id="sym-1457448"></a>

## UMRMeshComponent::SetCollisionResponseToChannel

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 175 · prototype

```
void UMRMeshComponent::SetCollisionResponseToChannel(ECollisionChannel Channel,ECollisionResponse NewResponse)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457334)

<a id="sym-1457449"></a>

## UMRMeshComponent::SetCollisionResponseToAllChannels

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 176 · prototype

```
void UMRMeshComponent::SetCollisionResponseToAllChannels(ECollisionResponse NewResponse)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457335)

<a id="sym-1457450"></a>

## UMRMeshComponent::SetCollisionResponseToChannels

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 177 · prototype

```
void UMRMeshComponent::SetCollisionResponseToChannels(const FCollisionResponseContainer & NewResponses)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457336)

<a id="sym-1457451"></a>

## UMRMeshComponent::SetCollisionEnabled

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 178 · prototype

```
void UMRMeshComponent::SetCollisionEnabled(ECollisionEnabled::Type NewType)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457331)

<a id="sym-1457452"></a>

## UMRMeshComponent::SetCollisionProfileName

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 179 · prototype

```
void UMRMeshComponent::SetCollisionProfileName(FName InCollisionProfileName,bool bUpdateOverlaps=true)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457332)

<a id="sym-1457453"></a>

## UMRMeshComponent::SetWalkableSlopeOverride

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 181 · prototype

```
void UMRMeshComponent::SetWalkableSlopeOverride(const FWalkableSlopeOverride & NewOverride)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457338)

<a id="sym-1457454"></a>

## UMRMeshComponent::SetNeverCreateCollisionMesh

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 183 · function

```
void UMRMeshComponent::SetNeverCreateCollisionMesh(bool bNeverCreate)
```

Выполняет присваивание bNeverCreateCollisionMesh из bNeverCreate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 183–183

```
183 Записывает в bNeverCreateCollisionMesh значение bNeverCreate
```

<a id="sym-1457455"></a>

## UMRMeshComponent::SetEnableNavMesh

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 184 · function

```
void UMRMeshComponent::SetEnableNavMesh(bool bEnable)
```

Выполняет присваивание bUpdateNavMeshOnMeshUpdate из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 184–184

```
184 Записывает в bUpdateNavMeshOnMeshUpdate значение bEnable
```

<a id="sym-1457456"></a>

## UMRMeshComponent::SuggestNavMeshUpdate

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 185 · prototype

```
void UMRMeshComponent::SuggestNavMeshUpdate()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457356)

<a id="sym-1457457"></a>

## UMRMeshComponent::DECLARE_EVENT

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 188 · prototype

```
UMRMeshComponent::DECLARE_EVENT(UMRMeshComponent,FOnClear)
```

Явное объявление · строки 188–188

```
Объявляет событие. Аргументы объявления — (UMRMeshComponent,FOnClear). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1457458"></a>

## UMRMeshComponent::OnClear

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 189 · function

```
FOnClear & UMRMeshComponent::OnClear()
```

Границы Ctags · строки 189–189

```
189 Возвращает OnClearEvent
```

<a id="sym-1457459"></a>

## UMRMeshComponent::CreateSceneProxy

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 193 · prototype

```
FPrimitiveSceneProxy * UMRMeshComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457339)

Комментарий исходника

```
~ UPrimitiveComponent
```

<a id="sym-1457460"></a>

## UMRMeshComponent::GetUsedMaterials

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 194 · prototype

```
void UMRMeshComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457340)

<a id="sym-1457461"></a>

## UMRMeshComponent::CalcBounds

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 195 · prototype

```
FBoxSphereBounds UMRMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457341)

<a id="sym-1457462"></a>

## UMRMeshComponent::DoCustomNavigableGeometryExport

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 196 · prototype

```
bool UMRMeshComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457355)

<a id="sym-1457463"></a>

## UMRMeshComponent::ShouldCreatePhysicsState

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 200 · prototype

```
bool UMRMeshComponent::ShouldCreatePhysicsState() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457330)

Комментарий исходника

```
~ UPrimitiveComponent
~ UActorComponent
```

<a id="sym-1457464"></a>

## UMRMeshComponent::SendRenderDynamicData_Concurrent

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 201 · prototype

```
void UMRMeshComponent::SendRenderDynamicData_Concurrent()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457353)

<a id="sym-1457465"></a>

## UMRMeshComponent::SendBrickData

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 205 · prototype

```
void UMRMeshComponent::SendBrickData(FSendBrickDataArgs Args)
```

Комментарий исходника

```
~ IMRMesh
```

<a id="sym-1457466"></a>

## UMRMeshComponent::ClearAllBrickData

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 206 · prototype

```
void UMRMeshComponent::ClearAllBrickData()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457343)

<a id="sym-1457467"></a>

## UMRMeshComponent::SendBrickData_Internal

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 210 · prototype

```
void UMRMeshComponent::SendBrickData_Internal(IMRMesh::FSendBrickDataArgs Args)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457344)

<a id="sym-1457468"></a>

## UMRMeshComponent::RemoveBodyInstance

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 212 · prototype

```
void UMRMeshComponent::RemoveBodyInstance(int32 BodyIndex)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457346)

<a id="sym-1457469"></a>

## UMRMeshComponent::OnUpdateTransform

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 213 · prototype

```
void UMRMeshComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457347)

<a id="sym-1457470"></a>

## UMRMeshComponent::ClearAllBrickData_Internal

Source/Runtime/MRMesh/Public/MRMeshComponent.h, строка 215 · prototype

```
void UMRMeshComponent::ClearAllBrickData_Internal()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457348)

<a id="sym-1457471"></a>

## UMeshReconstructorBase::StartReconstruction

Source/Runtime/MRMesh/Public/MeshReconstructorBase.cpp, строка 8 · function

```
void UMeshReconstructorBase::StartReconstruction()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-1457472"></a>

## UMeshReconstructorBase::StopReconstruction

Source/Runtime/MRMesh/Public/MeshReconstructorBase.cpp, строка 12 · function

```
void UMeshReconstructorBase::StopReconstruction()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1457473"></a>

## UMeshReconstructorBase::PauseReconstruction

Source/Runtime/MRMesh/Public/MeshReconstructorBase.cpp, строка 16 · function

```
void UMeshReconstructorBase::PauseReconstruction()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1457474"></a>

## UMeshReconstructorBase::IsReconstructionStarted

Source/Runtime/MRMesh/Public/MeshReconstructorBase.cpp, строка 20 · function

```
bool UMeshReconstructorBase::IsReconstructionStarted() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–23

```
22 Возвращает false
```

<a id="sym-1457475"></a>

## UMeshReconstructorBase::IsReconstructionPaused

Source/Runtime/MRMesh/Public/MeshReconstructorBase.cpp, строка 25 · function

```
bool UMeshReconstructorBase::IsReconstructionPaused() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–28

```
27 Возвращает false
```

<a id="sym-1457476"></a>

## UMeshReconstructorBase::ConnectMRMesh

Source/Runtime/MRMesh/Public/MeshReconstructorBase.cpp, строка 30 · function

```
void UMeshReconstructorBase::ConnectMRMesh(class UMRMeshComponent * Mesh)
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-1457477"></a>

## UMeshReconstructorBase::DisconnectMRMesh

Source/Runtime/MRMesh/Public/MeshReconstructorBase.cpp, строка 34 · function

```
void UMeshReconstructorBase::DisconnectMRMesh()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-1457478"></a>

## UMeshReconstructorBase::StartReconstruction

Source/Runtime/MRMesh/Public/MeshReconstructorBase.h, строка 31 · prototype

```
void UMeshReconstructorBase::StartReconstruction()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457471)

<a id="sym-1457479"></a>

## UMeshReconstructorBase::StopReconstruction

Source/Runtime/MRMesh/Public/MeshReconstructorBase.h, строка 34 · prototype

```
void UMeshReconstructorBase::StopReconstruction()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457472)

<a id="sym-1457480"></a>

## UMeshReconstructorBase::PauseReconstruction

Source/Runtime/MRMesh/Public/MeshReconstructorBase.h, строка 37 · prototype

```
void UMeshReconstructorBase::PauseReconstruction()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457473)

<a id="sym-1457481"></a>

## UMeshReconstructorBase::IsReconstructionStarted

Source/Runtime/MRMesh/Public/MeshReconstructorBase.h, строка 40 · prototype

```
bool UMeshReconstructorBase::IsReconstructionStarted() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457474)

<a id="sym-1457482"></a>

## UMeshReconstructorBase::IsReconstructionPaused

Source/Runtime/MRMesh/Public/MeshReconstructorBase.h, строка 43 · prototype

```
bool UMeshReconstructorBase::IsReconstructionPaused() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457475)

<a id="sym-1457483"></a>

## UMeshReconstructorBase::ConnectMRMesh

Source/Runtime/MRMesh/Public/MeshReconstructorBase.h, строка 46 · prototype

```
void UMeshReconstructorBase::ConnectMRMesh(UMRMeshComponent * Mesh)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457476)

<a id="sym-1457484"></a>

## UMeshReconstructorBase::DisconnectMRMesh

Source/Runtime/MRMesh/Public/MeshReconstructorBase.h, строка 49 · prototype

```
void UMeshReconstructorBase::DisconnectMRMesh()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457477)

<a id="sym-1457485"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/MRMesh/Public/MockDataMeshTrackerComponent.h, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMockMeshDataTracker,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1457486"></a>

## UMockDataMeshTrackerComponent::~UMockDataMeshTrackerComponent

Source/Runtime/MRMesh/Public/MockDataMeshTrackerComponent.h, строка 39 · prototype

```
UMockDataMeshTrackerComponent::~UMockDataMeshTrackerComponent()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457391)

Комментарий исходника

```
Destroys the FMeshTrackerImpl instance.
```

<a id="sym-1457487"></a>

## UMockDataMeshTrackerComponent::ConnectMRMesh

Source/Runtime/MRMesh/Public/MockDataMeshTrackerComponent.h, строка 46 · prototype

```
void UMockDataMeshTrackerComponent::ConnectMRMesh(class UMRMeshComponent * InMRMeshPtr)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457392)

Комментарий исходника

```
Sets the procedural mesh component that will store and display the environmental mesh results.
@param InMRMeshPtr The procedural mesh component to store the query result in.
```

<a id="sym-1457488"></a>

## UMockDataMeshTrackerComponent::DisconnectMRMesh

Source/Runtime/MRMesh/Public/MockDataMeshTrackerComponent.h, строка 53 · prototype

```
void UMockDataMeshTrackerComponent::DisconnectMRMesh(class UMRMeshComponent * InMRMeshPtr)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457393)

Комментарий исходника

```
Unlinks the current procedural mesh component from the mesh tracking system.
@param InMRMeshPtr The procedural mesh component to unlink from the mesh tracking system.
```

<a id="sym-1457489"></a>

## UMockDataMeshTrackerComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_FiveParams

Source/Runtime/MRMesh/Public/MockDataMeshTrackerComponent.h, строка 63 · prototype

```
UMockDataMeshTrackerComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_FiveParams(FOnMockDataMeshTrackerUpdated,int32,Index,const TArray<FVector> &,Vertices,const TArray<int32> &,Triangles,const TArray<FVector> &,Normals,const TArray<float> &,Confidence)
```

Явное объявление · строки 63–63

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMockDataMeshTrackerUpdated,int32,Index,const TArray<FVector> &,Vertices,const TArray<int32> &,Triangles,const TArray<FVector> &,Normals,const TArray<float> &,Confidence). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:89  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name))
```

<a id="sym-1457490"></a>

## UMockDataMeshTrackerComponent::TickComponent

Source/Runtime/MRMesh/Public/MockDataMeshTrackerComponent.h, строка 121 · prototype

```
void UMockDataMeshTrackerComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457395)

Комментарий исходника

```
Polls for and handles the results of the environmental mesh queries.
```

<a id="sym-1457491"></a>

## UMockDataMeshTrackerComponent::BeginDestroy

Source/Runtime/MRMesh/Public/MockDataMeshTrackerComponent.h, строка 124 · prototype

```
void UMockDataMeshTrackerComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457398)

Комментарий исходника

```
Unlinks the current procedural mesh component from the mesh tracking system.
```

<a id="sym-1457492"></a>

## UMockDataMeshTrackerComponent::FinishDestroy

Source/Runtime/MRMesh/Public/MockDataMeshTrackerComponent.h, строка 127 · prototype

```
void UMockDataMeshTrackerComponent::FinishDestroy()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457399)

Комментарий исходника

```
Destroys the interface object to the mesh tracking api
```

<a id="sym-1457493"></a>

## UMockDataMeshTrackerComponent::PostEditChangeProperty

Source/Runtime/MRMesh/Public/MockDataMeshTrackerComponent.h, строка 130 · prototype

```
void UMockDataMeshTrackerComponent::PostEditChangeProperty(FPropertyChangedEvent & e)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457394)

<a id="sym-1457494"></a>

## UMockDataMeshTrackerComponent::UpdateBlock

Source/Runtime/MRMesh/Public/MockDataMeshTrackerComponent.h, строка 141 · prototype

```
void UMockDataMeshTrackerComponent::UpdateBlock(int32 BlockIndex)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457397)

<a id="sym-1457495"></a>

## UMockDataMeshTrackerComponent::RemoveBlock

Source/Runtime/MRMesh/Public/MockDataMeshTrackerComponent.h, строка 142 · prototype

```
void UMockDataMeshTrackerComponent::RemoveBlock(int32 BlockIndex)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457396)

<a id="sym-1457496"></a>

## UMockDataMeshTrackerComponent::PrePIEEnded

Source/Runtime/MRMesh/Public/MockDataMeshTrackerComponent.h, строка 147 · prototype

```
void UMockDataMeshTrackerComponent::PrePIEEnded(bool bWasSimulatingInEditor)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457400)

<a id="sym-1457497"></a>

## UE::Mass::FArchetypeGroups::operator ==

Source/Runtime/Mass/MassCore/Private/ArchetypeGroup.cpp, строка 11 · function

```
bool UE::Mass::FArchetypeGroups::operator ==(const FArchetypeGroups & OtherGroups) const
```

Результат определяет оператор == для левого операнда IDContainer и правого операнда OtherGroups.IDContainer.

AST · строки 11–14

```
13 Возвращает IDContainer == OtherGroups.IDContainer
```

<a id="sym-1457498"></a>

## UE::Mass::FArchetypeGroups::operator =

Source/Runtime/Mass/MassCore/Private/ArchetypeGroup.cpp, строка 16 · function

```
FArchetypeGroups & UE::Mass::FArchetypeGroups::operator =(FArchetypeGroups && InGroups)
```

Границы Ctags · строки 16–20

```
18 Записывает в IDContainer значение MoveTemp(InGroups.IDContainer)
19 Возвращает *this
```

<a id="sym-1457499"></a>

## UE::Mass::FArchetypeGroups::operator =

Source/Runtime/Mass/MassCore/Private/ArchetypeGroup.cpp, строка 22 · function

```
FArchetypeGroups & UE::Mass::FArchetypeGroups::operator =(const FArchetypeGroups & InGroups)
```

Границы Ctags · строки 22–26

```
24 Записывает в IDContainer значение InGroups.IDContainer
25 Возвращает *this
```

<a id="sym-1457500"></a>

## UE::Mass::FArchetypeGroups::Add

Source/Runtime/Mass/MassCore/Private/ArchetypeGroup.cpp, строка 28 · function

```
void UE::Mass::FArchetypeGroups::Add(FArchetypeGroupHandle GroupHandle)
```

AST · строки 28–39

```
30 Объявляет — const int32 GroupTypeIndex = static_cast<int32>(GroupHandle.GetGroupType());
31 Если (IDContainer.IsValidIndex(GroupTypeIndex))
33   Записывает в IDContainer[GroupTypeIndex] значение GroupHandle.GetGroupID()
35 Иначе
37   Вызывает IDContainer.EmplaceAt(GroupTypeIndex, GroupHandle.GetGroupID())
```

<a id="sym-1457501"></a>

## UE::Mass::FArchetypeGroups::Add

Source/Runtime/Mass/MassCore/Private/ArchetypeGroup.cpp, строка 41 · function

```
FArchetypeGroups UE::Mass::FArchetypeGroups::Add(FArchetypeGroupHandle GroupHandle) const
```

AST · строки 41–55

```
43 Объявляет — FArchetypeGroups Copy = *this;
44 Объявляет — const int32 GroupTypeIndex = static_cast<int32>(GroupHandle.GetGroupType());
45 Если (IDContainer.IsValidIndex(GroupTypeIndex))
47   Записывает в Copy.IDContainer[GroupTypeIndex] значение GroupHandle.GetGroupID()
49 Иначе
51   Вызывает Copy.IDContainer.EmplaceAt(GroupTypeIndex, GroupHandle.GetGroupID())
54 Возвращает MoveTemp(Copy)
```

<a id="sym-1457502"></a>

## UE::Mass::FArchetypeGroups::Remove

Source/Runtime/Mass/MassCore/Private/ArchetypeGroup.cpp, строка 57 · function

```
void UE::Mass::FArchetypeGroups::Remove(FArchetypeGroupType GroupType)
```

AST · строки 57–69

```
59 Объявляет — const int32 GroupTypeIndex = static_cast<int32>(GroupType);
60 Если (IDContainer.IsValidIndex(GroupTypeIndex))
62   Объявляет — const bool bIsLastElement = ((IDContainer.GetMaxIndex() - 1) == GroupTypeIndex);
63   Вызывает IDContainer.RemoveAtUninitialized(GroupTypeIndex)
64   Если (bIsLastElement)
66     Вызывает Shrink()
```

<a id="sym-1457503"></a>

## UE::Mass::FArchetypeGroups::Remove

Source/Runtime/Mass/MassCore/Private/ArchetypeGroup.cpp, строка 71 · function

```
FArchetypeGroups UE::Mass::FArchetypeGroups::Remove(FArchetypeGroupType GroupType) const
```

AST · строки 71–88

```
73 Объявляет — const int32 GroupTypeIndex = static_cast<int32>(GroupType);
74 Если (IDContainer.IsValidIndex(GroupTypeIndex))
76   Объявляет — FArchetypeGroups Copy = *this;
77   Вызывает Copy.IDContainer.RemoveAtUninitialized(GroupTypeIndex)
80   Если (const bool bIsLastElement = ((IDContainer.GetMaxIndex() - 1) == GroupTypeIndex))
82     Вызывает Copy.Shrink()
85   Возвращает MoveTemp(Copy)
87 Возвращает *this
```

<a id="sym-1457504"></a>

## UE::Mass::FArchetypeGroups::Shrink

Source/Runtime/Mass/MassCore/Private/ArchetypeGroup.cpp, строка 90 · function

```
void UE::Mass::FArchetypeGroups::Shrink()
```

Передаёт управление IDContainer.Shrink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает IDContainer.Shrink()
```

<a id="sym-1457505"></a>

## UE::Mass::FArchetypeGroups::IsShrunk

Source/Runtime/Mass/MassCore/Private/ArchetypeGroup.cpp, строка 95 · function

```
bool UE::Mass::FArchetypeGroups::IsShrunk() const
```

AST · строки 95–101

```
97 Объявляет — const int32 MaxIndex = IDContainer.GetMaxIndex();
100 Возвращает MaxIndex == 0 || IDContainer.IsValidIndex(MaxIndex - 1)
```

<a id="sym-1457506"></a>

## UE::Mass::GetTypeHash

Source/Runtime/Mass/MassCore/Private/ArchetypeGroup.cpp, строка 103 · function

```
uint32 UE::Mass::GetTypeHash(const FArchetypeGroups & Instance)
```

AST · строки 103–114

```
105 Объявляет — uint32 Hash = 0;
107 Цикл — for (auto It = Instance.IDContainer.CreateConstIterator(); It; ++It)
109   Объявляет — const FArchetypeGroupHandle GroupHandle(FArchetypeGroupType(It.GetIndex()), Instance.IDContainer[It.GetIndex()]);
110   Записывает в Hash значение HashCombine(Hash, GetTypeHash(GroupHandle))
113 Возвращает Hash
```

<a id="sym-1457507"></a>

## IMPLEMENT_MODULE

Source/Runtime/Mass/MassCore/Private/MassCoreModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,MassCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1457508"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Mass/MassCore/Private/MassTestableEnsures.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogMassTestableEnsures)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1457509"></a>

## UE::Mass::FArchetypeGroupType::FArchetypeGroupType

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 18 · function

```
UE::Mass::FArchetypeGroupType::FArchetypeGroupType(const uint32 Value=InvalidArchetypeGroupTypeIdentifier)
```

AST · строки 18–21

```
19 Инициализирует — : Identifier(Value)
20 Пустое тело функции.
```

<a id="sym-1457510"></a>

## UE::Mass::FArchetypeGroupType::FArchetypeGroupType

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 23 · prototype

```
UE::Mass::FArchetypeGroupType::FArchetypeGroupType(const FArchetypeGroupType & Source)
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1457511"></a>

## UE::Mass::GetTypeHash

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 25 · function

```
uint32 UE::Mass::GetTypeHash(const FArchetypeGroupType & Instance)
```

Возвращает результат GetTypeHash с аргументами Instance.Identifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает GetTypeHash(Instance.Identifier)
```

<a id="sym-1457512"></a>

## UE::Mass::FArchetypeGroupType::operator ==

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 30 · function

```
bool UE::Mass::FArchetypeGroupType::operator ==(const FArchetypeGroupType Other) const
```

Результат определяет оператор == для левого операнда Identifier и правого операнда Other.Identifier.

AST · строки 30–33

```
32 Возвращает Identifier == Other.Identifier
```

<a id="sym-1457513"></a>

## UE::Mass::FArchetypeGroupType::operator <

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 35 · function

```
bool UE::Mass::FArchetypeGroupType::operator <(const FArchetypeGroupType Other) const
```

Результат определяет оператор < для левого операнда Identifier и правого операнда Other.Identifier.

AST · строки 35–38

```
37 Возвращает Identifier < Other.Identifier
```

<a id="sym-1457514"></a>

## UE::Mass::FArchetypeGroupType::operator int32

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 40 · function

```
UE::Mass::FArchetypeGroupType::operator int32() const
```

Границы Ctags · строки 40–43

```
42 Возвращает static_cast<int32>(Identifier)
```

<a id="sym-1457515"></a>

## UE::Mass::FArchetypeGroupType::IsValid

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 45 · function

```
bool UE::Mass::FArchetypeGroupType::IsValid() const
```

Результат определяет оператор != для левого операнда Identifier и правого операнда InvalidArchetypeGroupTypeIdentifier.

AST · строки 45–48

```
47 Возвращает Identifier != InvalidArchetypeGroupTypeIdentifier
```

<a id="sym-1457516"></a>

## UE::Mass::FArchetypeGroupID::FArchetypeGroupID

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 60 · prototype

```
UE::Mass::FArchetypeGroupID::FArchetypeGroupID()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1457517"></a>

## UE::Mass::FArchetypeGroupID::FArchetypeGroupID

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 61 · function

```
UE::Mass::FArchetypeGroupID::FArchetypeGroupID(const uint32 InID)
```

AST · строки 61–64

```
62 Инициализирует — : ID(InID)
63 Пустое тело функции.
```

<a id="sym-1457518"></a>

## UE::Mass::FArchetypeGroupID::operator ==

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 66 · function

```
bool UE::Mass::FArchetypeGroupID::operator ==(const FArchetypeGroupID Other) const
```

Результат определяет оператор == для левого операнда ID и правого операнда Other.ID.

AST · строки 66–69

```
68 Возвращает ID == Other.ID
```

<a id="sym-1457519"></a>

## UE::Mass::FArchetypeGroupID::IsValid

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 71 · function

```
bool UE::Mass::FArchetypeGroupID::IsValid() const
```

Результат определяет оператор != для левого операнда ID и правого операнда InvalidArchetypeGroupID.

AST · строки 71–74

```
73 Возвращает ID != InvalidArchetypeGroupID
```

<a id="sym-1457520"></a>

## UE::Mass::FArchetypeGroupID::operator int32

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 76 · function

```
UE::Mass::FArchetypeGroupID::operator int32() const
```

Границы Ctags · строки 76–79

```
78 Возвращает static_cast<int32>(ID)
```

<a id="sym-1457521"></a>

## UE::Mass::FArchetypeGroupID::First

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 81 · function

```
FArchetypeGroupID UE::Mass::FArchetypeGroupID::First()
```

Возвращает результат FArchetypeGroupID с аргументами FirstGroupID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает FArchetypeGroupID(FirstGroupID)
```

<a id="sym-1457522"></a>

## UE::Mass::FArchetypeGroupID::Next

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 86 · function

```
FArchetypeGroupID UE::Mass::FArchetypeGroupID::Next() const
```

Возвращает результат FArchetypeGroupID с аргументами ID + 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает FArchetypeGroupID(ID + 1)
```

<a id="sym-1457523"></a>

## UE::Mass::FArchetypeGroupHandle::FArchetypeGroupHandle

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 100 · function

```
UE::Mass::FArchetypeGroupHandle::FArchetypeGroupHandle(const FArchetypeGroupType InGroupType,const FArchetypeGroupID InGroupID)
```

AST · строки 100–103

```
101 Инициализирует — : GroupType(InGroupType), GroupID(InGroupID)
102 Пустое тело функции.
```

<a id="sym-1457524"></a>

## UE::Mass::FArchetypeGroupHandle::FArchetypeGroupHandle

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 105 · prototype

```
UE::Mass::FArchetypeGroupHandle::FArchetypeGroupHandle()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1457525"></a>

## UE::Mass::FArchetypeGroupHandle::operator ==

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 107 · function

```
bool UE::Mass::FArchetypeGroupHandle::operator ==(const FArchetypeGroupHandle Other) const
```

AST · строки 107–110

```
109 Возвращает GroupType == Other.GroupType && GroupID == Other.GroupID
```

<a id="sym-1457526"></a>

## UE::Mass::FArchetypeGroupHandle::operator !=

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 112 · function

```
bool UE::Mass::FArchetypeGroupHandle::operator !=(const FArchetypeGroupHandle Other) const
```

AST · строки 112–115

```
114 Возвращает !(*this == Other)
```

<a id="sym-1457527"></a>

## UE::Mass::GetTypeHash

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 117 · function

```
uint32 UE::Mass::GetTypeHash(const FArchetypeGroupHandle & Instance)
```

AST · строки 117–121

```
119 Объявляет — const uint64 CombinedHandle = static_cast<uint64>(static_cast<int32>(Instance.GroupType)) << 32 | Instance.GroupID;
120 Возвращает GetTypeHash(CombinedHandle)
```

<a id="sym-1457528"></a>

## UE::Mass::FArchetypeGroupHandle::GetGroupType

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 123 · function

```
FArchetypeGroupType UE::Mass::FArchetypeGroupHandle::GetGroupType() const
```

AST · строки 123–126

```
125 Возвращает GroupType
```

<a id="sym-1457529"></a>

## UE::Mass::FArchetypeGroupHandle::GetGroupID

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 128 · function

```
FArchetypeGroupID UE::Mass::FArchetypeGroupHandle::GetGroupID() const
```

AST · строки 128–131

```
130 Возвращает GroupID
```

<a id="sym-1457530"></a>

## UE::Mass::FArchetypeGroupHandle::operator <

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 133 · function

```
bool UE::Mass::FArchetypeGroupHandle::operator <(const FArchetypeGroupHandle Other) const
```

AST · строки 133–136

```
135 Возвращает GroupType < Other.GroupType || (GroupType == Other.GroupType && GroupID < Other.GroupID)
```

<a id="sym-1457531"></a>

## UE::Mass::FArchetypeGroupHandle::UpdateID

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 138 · function

```
void UE::Mass::FArchetypeGroupHandle::UpdateID(const FArchetypeGroupHandle Other)
```

AST · строки 138–144

```
140 Если (ensureMsgf(Other.GroupType == GroupType, TEXT("Updating ID is only supported for group handles of the same type")))
142   Операция — new (this) FArchetypeGroupHandle(GroupType, Other.GroupID)
```

<a id="sym-1457532"></a>

## UE::Mass::FArchetypeGroupHandle::IsValid

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 146 · function

```
bool UE::Mass::FArchetypeGroupHandle::IsValid() const
```

AST · строки 146–149

```
148 Возвращает GroupType.IsValid() && GroupID.IsValid()
```

<a id="sym-1457533"></a>

## UE::Mass::FArchetypeGroups::FArchetypeGroups

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 161 · prototype

```
UE::Mass::FArchetypeGroups::FArchetypeGroups()
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1457534"></a>

## UE::Mass::FArchetypeGroups::FArchetypeGroups

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 162 · prototype

```
UE::Mass::FArchetypeGroups::FArchetypeGroups(const FArchetypeGroups & InGroups)
```

Явное объявление · строки 162–162

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1457535"></a>

## UE::Mass::FArchetypeGroups::FArchetypeGroups

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 163 · prototype

```
UE::Mass::FArchetypeGroups::FArchetypeGroups(FArchetypeGroups && InGroups)
```

Явное объявление · строки 163–163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1457536"></a>

## UE::Mass::FArchetypeGroups::operator ==

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 165 · prototype

```
bool UE::Mass::FArchetypeGroups::operator ==(const FArchetypeGroups & OtherGroups) const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457497)

<a id="sym-1457537"></a>

## UE::Mass::FArchetypeGroups::operator =

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 166 · prototype

```
FArchetypeGroups & UE::Mass::FArchetypeGroups::operator =(FArchetypeGroups && InGroups)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457498)

<a id="sym-1457538"></a>

## UE::Mass::FArchetypeGroups::operator =

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 167 · prototype

```
FArchetypeGroups & UE::Mass::FArchetypeGroups::operator =(const FArchetypeGroups & InGroups)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457499)

<a id="sym-1457539"></a>

## UE::Mass::FArchetypeGroups::Add

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 172 · prototype

```
void UE::Mass::FArchetypeGroups::Add(FArchetypeGroupHandle GroupHandle)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457500)

Комментарий исходника

```
Adds or updates the given (GroupType, GroupID) combination to IDContainer
```

<a id="sym-1457540"></a>

## UE::Mass::FArchetypeGroups::Add

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 179 · prototype

```
FArchetypeGroups UE::Mass::FArchetypeGroups::Add(FArchetypeGroupHandle GroupHandle) const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457501)

Комментарий исходника

```
Adds or updates the given (GroupType, GroupID) combination to IDContainer
@return a copy of this FArchetypeGroups container with GroupHandle added to the ID container
@note using [[nodiscard]] to avoid accidental calls on const instances that would not produce any effects
```

<a id="sym-1457541"></a>

## UE::Mass::FArchetypeGroups::Remove

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 185 · prototype

```
void UE::Mass::FArchetypeGroups::Remove(FArchetypeGroupType GroupType)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457502)

Комментарий исходника

```
Removes the stored GroupID associated with the given GroupType.
If the given group type is not stored in IDContainer the request is ignored.
```

<a id="sym-1457542"></a>

## UE::Mass::FArchetypeGroups::Remove

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 193 · prototype

```
FArchetypeGroups UE::Mass::FArchetypeGroups::Remove(FArchetypeGroupType GroupType) const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457503)

Комментарий исходника

```
Removes the stored GroupID associated with the given GroupType.
If the given group type is not stored in IDContainer the request is ignored.
@return a copy of this FArchetypeGroups container with GroupType removed.
@note using [[nodiscard]] to avoid accidental calls on const instances that would not produce any effects
```

<a id="sym-1457543"></a>

## UE::Mass::FArchetypeGroups::Shrink

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 195 · prototype

```
void UE::Mass::FArchetypeGroups::Shrink()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457504)

<a id="sym-1457544"></a>

## UE::Mass::FArchetypeGroups::IsShrunk

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 196 · prototype

```
bool UE::Mass::FArchetypeGroups::IsShrunk() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457505)

<a id="sym-1457545"></a>

## UE::Mass::FArchetypeGroups::GetID

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 198 · function

```
FArchetypeGroupID UE::Mass::FArchetypeGroups::GetID(const FArchetypeGroupType GroupType) const
```

AST · строки 198–201

```
200 Возвращает IDContainer.IsValidIndex(static_cast<int32>(GroupType)) ? IDContainer[static_cast<int32>(GroupType)] : FArchetypeGroupID()
```

<a id="sym-1457546"></a>

## UE::Mass::FArchetypeGroups::ContainsType

Source/Runtime/Mass/MassCore/Public/Mass/ArchetypeGroup.h, строка 203 · function

```
bool UE::Mass::FArchetypeGroups::ContainsType(const FArchetypeGroupType GroupType) const
```

AST · строки 203–206

```
205 Возвращает IDContainer.IsValidIndex(static_cast<int32>(GroupType))
```

<a id="sym-1457547"></a>

## UE::Mass::IsA

Source/Runtime/Mass/MassCore/Public/Mass/EntityElementTypes.h, строка 76 · function

```
bool UE::Mass::IsA(const UStruct *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 76–79

```
78 Возвращает false
```

<a id="sym-1457548"></a>

## UE::Mass::IsA

Source/Runtime/Mass/MassCore/Public/Mass/EntityElementTypes.h, строка 82 · function

```
bool UE::Mass::IsA(const UStruct * Struct)
```

AST · строки 82–86

```
85 Возвращает Struct && Struct->IsChildOf(FMassElement::StaticStruct())
```

<a id="sym-1457549"></a>

## UE::Mass::IsA

Source/Runtime/Mass/MassCore/Public/Mass/EntityElementTypes.h, строка 89 · function

```
bool UE::Mass::IsA(const UStruct * Struct)
```

AST · строки 89–92

```
91 Возвращает Struct && Struct->IsChildOf(FMassFragment::StaticStruct())
```

<a id="sym-1457550"></a>

## UE::Mass::IsA

Source/Runtime/Mass/MassCore/Public/Mass/EntityElementTypes.h, строка 95 · function

```
bool UE::Mass::IsA(const UStruct * Struct)
```

AST · строки 95–98

```
97 Возвращает Struct && Struct->IsChildOf(FMassSparseFragment::StaticStruct())
```

<a id="sym-1457551"></a>

## UE::Mass::IsA

Source/Runtime/Mass/MassCore/Public/Mass/EntityElementTypes.h, строка 101 · function

```
bool UE::Mass::IsA(const UStruct * Struct)
```

AST · строки 101–104

```
103 Возвращает Struct && Struct->IsChildOf(FMassTag::StaticStruct())
```

<a id="sym-1457552"></a>

## UE::Mass::IsA

Source/Runtime/Mass/MassCore/Public/Mass/EntityElementTypes.h, строка 107 · function

```
bool UE::Mass::IsA(const UStruct * Struct)
```

AST · строки 107–110

```
109 Возвращает Struct && Struct->IsChildOf(FMassSparseTag::StaticStruct())
```

<a id="sym-1457553"></a>

## UE::Mass::IsA

Source/Runtime/Mass/MassCore/Public/Mass/EntityElementTypes.h, строка 113 · function

```
bool UE::Mass::IsA(const UStruct * Struct)
```

AST · строки 113–116

```
115 Возвращает Struct && Struct->IsChildOf(FMassChunkFragment::StaticStruct())
```

<a id="sym-1457554"></a>

## UE::Mass::IsA

Source/Runtime/Mass/MassCore/Public/Mass/EntityElementTypes.h, строка 119 · function

```
bool UE::Mass::IsA(const UStruct * Struct)
```

AST · строки 119–122

```
121 Возвращает Struct && Struct->IsChildOf(FMassSharedFragment::StaticStruct())
```

<a id="sym-1457555"></a>

## UE::Mass::IsA

Source/Runtime/Mass/MassCore/Public/Mass/EntityElementTypes.h, строка 125 · function

```
bool UE::Mass::IsA(const UStruct * Struct)
```

AST · строки 125–128

```
127 Возвращает Struct && Struct->IsChildOf(FMassConstSharedFragment::StaticStruct())
```

<a id="sym-1457556"></a>

## UE::Mass::IsSparse

Source/Runtime/Mass/MassCore/Public/Mass/EntityElementTypes.h, строка 130 · function

```
bool UE::Mass::IsSparse(TNotNull<const UStruct * > Struct)
```

AST · строки 130–133

```
132 Возвращает Struct->IsChildOf(FMassSparseFragment::StaticStruct()) || Struct->IsChildOf(FMassSparseTag::StaticStruct())
```

<a id="sym-1457557"></a>

## FTransformFragment::FTransformFragment

Source/Runtime/Mass/MassCore/Public/Mass/EntityFragments.h, строка 14 · prototype

```
FTransformFragment::FTransformFragment()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1457558"></a>

## FTransformFragment::FTransformFragment

Source/Runtime/Mass/MassCore/Public/Mass/EntityFragments.h, строка 15 · function

```
FTransformFragment::FTransformFragment(const FTransform & InTransform)
```

AST · строки 15–18

```
16 Инициализирует — : Transform(InTransform)
17 Пустое тело функции.
```

<a id="sym-1457559"></a>

## FTransformFragment::GetTransform

Source/Runtime/Mass/MassCore/Public/Mass/EntityFragments.h, строка 20 · function

```
const FTransform & FTransformFragment::GetTransform() const
```

Границы Ctags · строки 20–23

```
22 Возвращает Transform
```

<a id="sym-1457560"></a>

## FTransformFragment::SetTransform

Source/Runtime/Mass/MassCore/Public/Mass/EntityFragments.h, строка 25 · function

```
void FTransformFragment::SetTransform(const FTransform & InTransform)
```

Выполняет присваивание Transform из InTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в Transform значение InTransform
```

<a id="sym-1457561"></a>

## FTransformFragment::GetMutableTransform

Source/Runtime/Mass/MassCore/Public/Mass/EntityFragments.h, строка 30 · function

```
FTransform & FTransformFragment::GetMutableTransform()
```

Границы Ctags · строки 30–33

```
32 Возвращает Transform
```

<a id="sym-1457562"></a>

## FMassEntityHandle::FMassEntityHandle

Source/Runtime/Mass/MassCore/Public/Mass/EntityHandle.h, строка 16 · prototype

```
FMassEntityHandle::FMassEntityHandle()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1457563"></a>

## FMassEntityHandle::FMassEntityHandle

Source/Runtime/Mass/MassCore/Public/Mass/EntityHandle.h, строка 17 · function

```
FMassEntityHandle::FMassEntityHandle(const int32 InIndex,const int32 InSerialNumber)
```

AST · строки 17–20

```
18 Инициализирует — : Index(InIndex), SerialNumber(InSerialNumber)
19 Пустое тело функции.
```

<a id="sym-1457564"></a>

## FMassEntityHandle::operator ==

Source/Runtime/Mass/MassCore/Public/Mass/EntityHandle.h, строка 28 · function

```
bool FMassEntityHandle::operator ==(const FMassEntityHandle Other) const
```

AST · строки 28–31

```
30 Возвращает Index == Other.Index && SerialNumber == Other.SerialNumber
```

<a id="sym-1457565"></a>

## FMassEntityHandle::operator !=

Source/Runtime/Mass/MassCore/Public/Mass/EntityHandle.h, строка 33 · function

```
bool FMassEntityHandle::operator !=(const FMassEntityHandle Other) const
```

AST · строки 33–36

```
35 Возвращает !operator==(Other)
```

<a id="sym-1457566"></a>

## FMassEntityHandle::operator <

Source/Runtime/Mass/MassCore/Public/Mass/EntityHandle.h, строка 39 · function

```
bool FMassEntityHandle::operator <(const FMassEntityHandle Other) const
```

Результат определяет оператор < для левого операнда Index и правого операнда Other.Index.

AST · строки 39–42

```
41 Возвращает Index < Other.Index
```

<a id="sym-1457567"></a>

## FMassEntityHandle::IsSet

Source/Runtime/Mass/MassCore/Public/Mass/EntityHandle.h, строка 46 · function

```
bool FMassEntityHandle::IsSet() const
```

AST · строки 46–49

```
48 Возвращает Index != 0 && SerialNumber != 0
```

<a id="sym-1457568"></a>

## FMassEntityHandle::IsValid

Source/Runtime/Mass/MassCore/Public/Mass/EntityHandle.h, строка 51 · function

```
bool FMassEntityHandle::IsValid() const
```

Возвращает результат IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает IsSet()
```

<a id="sym-1457569"></a>

## FMassEntityHandle::Reset

Source/Runtime/Mass/MassCore/Public/Mass/EntityHandle.h, строка 56 · function

```
void FMassEntityHandle::Reset()
```

AST · строки 56–59

```
58 Записывает в Index значение SerialNumber = 0
```

<a id="sym-1457570"></a>

## FMassEntityHandle::AsNumber

Source/Runtime/Mass/MassCore/Public/Mass/EntityHandle.h, строка 63 · function

```
uint64 FMassEntityHandle::AsNumber() const
```

AST · строки 63–66

```
65 Возвращает *reinterpret_cast<const uint64*>(this)
```

<a id="sym-1457571"></a>

## FMassEntityHandle::FromNumber

Source/Runtime/Mass/MassCore/Public/Mass/EntityHandle.h, строка 68 · function

```
FMassEntityHandle FMassEntityHandle::FromNumber(uint64 Value)
```

AST · строки 68–73

```
70 Объявляет — FMassEntityHandle Result;
71 Записывает в *reinterpret_cast<uint64*>(&Result) значение Value
72 Возвращает Result
```

<a id="sym-1457572"></a>

## GetTypeHash

Source/Runtime/Mass/MassCore/Public/Mass/EntityHandle.h, строка 75 · function

```
uint32 GetTypeHash(const FMassEntityHandle Entity)
```

Возвращает результат HashCombine с аргументами Entity.Index, Entity.SerialNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает HashCombine(Entity.Index, Entity.SerialNumber)
```

<a id="sym-1457573"></a>

## LexToString

Source/Runtime/Mass/MassCore/Public/Mass/EntityHandle.h, строка 80 · function

```
FString LexToString(const FMassEntityHandle Entity)
```

Возвращает результат Entity.DebugGetDescription без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает Entity.DebugGetDescription()
```

<a id="sym-1457574"></a>

## FMassEntityHandle::DebugGetDescription

Source/Runtime/Mass/MassCore/Public/Mass/EntityHandle.h, строка 85 · function

```
FString FMassEntityHandle::DebugGetDescription() const
```

AST · строки 85–88

```
87 Возвращает FString::Printf(TEXT("i: %d sn: %d"), Index, SerialNumber)
```

<a id="sym-1457575"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Mass/MassCore/Public/Mass/TestableEnsures.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMassTestableEnsures,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1457576"></a>

## IMPLEMENT_MODULE

Source/Runtime/Mass/MassDeveloper/Private/MassDeveloperModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,MassDeveloper)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1457577"></a>

## UE::Mass::Trace::FMassTraceAnalyzer::FMassTraceAnalyzer

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceAnalyzer.cpp, строка 16 · function

```
UE::Mass::Trace::FMassTraceAnalyzer::FMassTraceAnalyzer(TraceServices::IAnalysisSession & InSession,TSharedRef<FMassTraceProvider> InProvider)
```

AST · строки 16–20

```
17 Инициализирует — : Session(InSession) , MassTraceProvider(InProvider)
19 Пустое тело функции.
```

<a id="sym-1457578"></a>

## UE::Mass::Trace::FMassTraceAnalyzer::OnAnalysisBegin

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceAnalyzer.cpp, строка 22 · function

```
void UE::Mass::Trace::FMassTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 22–35

```
24 Объявляет — FInterfaceBuilder& Builder = Context.InterfaceBuilder;
26 Вызывает Builder.RouteEvent(RouteId_RegisterMassFragment, "MassTrace", "RegisterMassFragment")
27 Вызывает Builder.RouteEvent(RouteId_RegisterMassArchetype, "MassTrace", "RegisterMassArchetype")
29 Вызывает Builder.RouteEvent(RouteId_MassBulkAddEntity, "MassTrace", "MassBulkAddEntity")
30 Вызывает Builder.RouteEvent(RouteId_MassEntityMoved, "MassTrace", "MassEntityMoved")
31 Вызывает Builder.RouteEvent(RouteId_MassBulkEntityDestroyed, "MassTrace", "MassBulkEntityDestroyed")
33 Вызывает Builder.RouteEvent(RouteId_MassPhaseBegin, "MassTrace", "MassPhaseBegin")
34 Вызывает Builder.RouteEvent(RouteId_MassPhaseEnd, "MassTrace", "MassPhaseEnd")
```

<a id="sym-1457579"></a>

## UE::Mass::Trace::FMassTraceAnalyzer::OnAnalysisEnd

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceAnalyzer.cpp, строка 37 · function

```
void UE::Mass::Trace::FMassTraceAnalyzer::OnAnalysisEnd()
```

AST · строки 37–41

```
39 Объявляет — TraceServices::FProviderEditScopeLock RegionProviderScopedLock(MassTraceProvider.Get());
40 Вызывает MassTraceProvider.Get().OnAnalysisSessionEnded()
```

<a id="sym-1457580"></a>

## UE::Mass::Trace::FMassTraceAnalyzer::OnEvent

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceAnalyzer.cpp, строка 43 · function

```
bool UE::Mass::Trace::FMassTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 43–196

```
45 Объявляет — const FEventData& EventData = Context.EventData;
46 Выбор ветви — switch (RouteId)
48   Ветка RouteId_RegisterMassFragment
50     Объявляет — const uint64 FragmentId = EventData.GetValue<uint64>("FragmentId");
51     Объявляет — FString FragmentName;
52     Вызывает EventData.GetString("FragmentName", FragmentName)
54     Объявляет — const uint32 FragmentSize = EventData.GetValue<uint32>("FragmentSize");
55     Объявляет — const EFragmentType FragmentType = static_cast<EFragmentType>(EventData.GetValue<uint8>("FragmentType"));
56     Объявляет — const FFragmentInfo FragmentInfo { .Id = FragmentId, .Name = MoveTemp(FragmentName), .Size = FragmentSize, .Type = FragmentType, };
64     Объявляет — TraceServices::FProviderEditScopeLock Lock(MassTraceProvider.Get());
66     Вызывает MassTraceProvider.Get().AddFragment(FragmentInfo)
67     Выходит из ближайшего цикла или switch — break;
69   Ветка RouteId_RegisterMassArchetype
71     Объявляет — const uint64 Id = EventData.GetValue<uint64>("ArchetypeID");
72     Объявляет — const TArrayView<const uint64> FragmentArrayView = EventData.GetArrayView<uint64>("Fragments");
73     Объявляет — FArchetypeInfo ArchetypeInfo { .Id = Id, };
78     Вызывает ArchetypeInfo.Fragments.Reserve(FragmentArrayView.Num())
80     Объявляет — TraceServices::FProviderReadScopeLock ReadLock(MassTraceProvider.Get());
81     Цикл — for (int32 Index = 0; Index < FragmentArrayView.Num(); ++Index)
83       Объявляет — const uint64 FragmentId = FragmentArrayView[Index];
84       Если (const FFragmentInfo* Info = MassTraceProvider.Get().FindFragmentById(FragmentId))
86         Вызывает ArchetypeInfo.Fragments.Add(Info)
89     Вызывает Algo::Sort(ArchetypeInfo.Fragments, [](const FFragmentInfo* Lhs, const FFragmentInfo* Rhs) { if (Lhs->Type == Rhs->Type) { return Lhs->Name < Rhs->Name; } return Lhs->Type < Rhs->Type; })
99     Объявляет — TraceServices::FProviderEditScopeLock EditLock(MassTraceProvider.Get());
100     Вызывает MassTraceProvider.Get().AddArchetype(ArchetypeInfo)
102     Выходит из ближайшего цикла или switch — break;
104   Ветка RouteId_MassBulkAddEntity
106     Объявляет — const uint64 Cycle = EventData.GetValue<uint64>("Cycle");
107     Объявляет — const double ProfileTime = Context.EventTime.AsSeconds(Cycle);
110     Объявляет — const double RecordingTime = EventData.GetValue<double>("RecordingTime", -1.0);
111     Объявляет — const double EffectiveTime = RecordingTime >= 0.0 ? RecordingTime : ProfileTime;
112     Объявляет — const TArrayView<const uint64> Entities = EventData.GetArrayView<uint64>("Entities");
113     Объявляет — const TArrayView<const uint64> ArchetypeIDs = EventData.GetArrayView<uint64>("ArchetypeIDs");
115     Объявляет — TraceServices::FProviderEditScopeLock EditLock(MassTraceProvider.Get());
116     Вызывает MassTraceProvider.Get().BulkAddEntity(EffectiveTime, ProfileTime, Entities, ArchetypeIDs)
117     Выходит из ближайшего цикла или switch — break;
119   Ветка RouteId_MassEntityMoved
121     Объявляет — const uint64 Cycle = EventData.GetValue<uint64>("Cycle");
122     Объявляет — const double ProfileTime = Context.EventTime.AsSeconds(Cycle);
123     Объявляет — const double RecordingTime = EventData.GetValue<double>("RecordingTime", -1.0);
124     Объявляет — const double EffectiveTime = RecordingTime >= 0.0 ? RecordingTime : ProfileTime;
125     Объявляет — const uint64 Entity = EventData.GetValue<uint64>("Entity");
126     Объявляет — const uint64 Archetype = EventData.GetValue<uint64>("NewArchetypeID");
128     Объявляет — TraceServices::FProviderEditScopeLock EditLock(MassTraceProvider.Get());
129     Вызывает MassTraceProvider.Get().BulkMoveEntity( EffectiveTime, ProfileTime, MakeConstArrayView(&Entity, 1), MakeConstArrayView(&Archetype, 1))
134     Выходит из ближайшего цикла или switch — break;
136   Ветка RouteId_MassBulkEntityDestroyed
138     Объявляет — const uint64 Cycle = EventData.GetValue<uint64>("Cycle");
139     Объявляет — const double ProfileTime = Context.EventTime.AsSeconds(Cycle);
140     Объявляет — const double RecordingTime = EventData.GetValue<double>("RecordingTime", -1.0);
141     Объявляет — const double EffectiveTime = RecordingTime >= 0.0 ? RecordingTime : ProfileTime;
142     Объявляет — const TArrayView<const uint64> Entities = EventData.GetArrayView<uint64>("Entities");
144     Объявляет — TraceServices::FProviderEditScopeLock EditLock(MassTraceProvider.Get());
145     Вызывает MassTraceProvider.Get().BulkDestroyEntity( EffectiveTime, ProfileTime, Entities)
149     Выходит из ближайшего цикла или switch — break;
151   Ветка RouteId_MassPhaseBegin
153     Объявляет — const uint64 Cycle = EventData.GetValue<uint64>("Cycle");
154     Объявляет — FString PhaseName;
155     Вызывает EventData.GetString("PhaseName", PhaseName)
157     Объявляет — const uint64 PhaseId = EventData.GetValue<uint64>("PhaseId", 0);
159     Если (PhaseId > 0)
161       Объявляет — TraceServices::FProviderEditScopeLock RegionProviderScopedLock(MassTraceProvider.Get());
162       Вызывает MassTraceProvider.Get().AppendRegionBegin(*PhaseName, PhaseId, Context.EventTime.AsSeconds(Cycle))
164     Иначе
166       Объявляет — TraceServices::FProviderEditScopeLock RegionProviderScopedLock(MassTraceProvider.Get());
167       Вызывает MassTraceProvider.Get().AppendRegionBegin(*PhaseName, Context.EventTime.AsSeconds(Cycle))
170     Выходит из ближайшего цикла или switch — break;
173   Ветка RouteId_MassPhaseEnd
175     Объявляет — const uint64 Cycle = EventData.GetValue<uint64>("Cycle");
176     Объявляет — const uint64 PhaseID = EventData.GetValue<uint64>("PhaseId", 0);
178     Объявляет — TraceServices::FProviderEditScopeLock RegionProviderScopedLock(MassTraceProvider.Get());
179     Если (PhaseID > 0)
181       Вызывает MassTraceProvider.Get().AppendRegionEnd(PhaseID, Context.EventTime.AsSeconds(Cycle))
183     Иначе
185       Объявляет — FString PhaseName = TEXT("Invalid");
186       Вызывает EventData.GetString("PhaseName", PhaseName)
187       Вызывает MassTraceProvider.Get().AppendRegionEnd(*PhaseName, Context.EventTime.AsSeconds(Cycle))
189     Выходит из ближайшего цикла или switch — break;
191   Ветка default
192     Выходит из ближайшего цикла или switch — break;
195 Возвращает true
```

<a id="sym-1457581"></a>

## UE::Mass::Trace::FMassTraceAnalyzer::OnEvent::__anoncc7188e60102

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceAnalyzer.cpp, строка 90 · function

```
UE::Mass::Trace::FMassTraceAnalyzer::OnEvent::__anoncc7188e60102(const FFragmentInfo* Lhs, const FFragmentInfo* Rhs)
```

Лямбда AST · строки 90–96

```
89 Захват лямбды — []
91 Если (Lhs->Type == Rhs->Type)
93   Возвращает Lhs->Name < Rhs->Name
95 Возвращает Lhs->Type < Rhs->Type
```

<a id="sym-1457582"></a>

## UE::Mass::Trace::FMassTraceAnalyzer::FMassTraceAnalyzer

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceAnalyzer.h, строка 26 · prototype

```
UE::Mass::Trace::FMassTraceAnalyzer::FMassTraceAnalyzer(TraceServices::IAnalysisSession & InSession,TSharedRef<FMassTraceProvider> InProvider)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457577)

<a id="sym-1457583"></a>

## UE::Mass::Trace::FMassTraceAnalyzer::OnAnalysisBegin

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceAnalyzer.h, строка 27 · prototype

```
void UE::Mass::Trace::FMassTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457578)

<a id="sym-1457584"></a>

## UE::Mass::Trace::FMassTraceAnalyzer::OnAnalysisEnd

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceAnalyzer.h, строка 28 · prototype

```
void UE::Mass::Trace::FMassTraceAnalyzer::OnAnalysisEnd()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457579)

<a id="sym-1457585"></a>

## UE::Mass::Trace::FMassTraceAnalyzer::OnEvent

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceAnalyzer.h, строка 29 · prototype

```
bool UE::Mass::Trace::FMassTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457580)

<a id="sym-1457586"></a>

## UE::Mass::Trace::FMassTraceProvider::FMassTraceProvider

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 20 · function

```
UE::Mass::Trace::FMassTraceProvider::FMassTraceProvider(TraceServices::IAnalysisSession & InSession)
```

AST · строки 20–24

```
21 Инициализирует — : Session(InSession) , EntityEvents(InSession.GetLinearAllocator(), EntityEventsPageSize)
23 Пустое тело функции.
```

<a id="sym-1457587"></a>

## UE::Mass::Trace::FMassTraceProvider::GetFragmentCount

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 26 · function

```
int32 UE::Mass::Trace::FMassTraceProvider::GetFragmentCount() const
```

AST · строки 26–30

```
28 Вызывает ReadAccessCheck()
29 Возвращает FragmentInfoByID.Num()
```

<a id="sym-1457588"></a>

## UE::Mass::Trace::FMassTraceProvider::FindFragmentById

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 32 · function

```
const FFragmentInfo * UE::Mass::Trace::FMassTraceProvider::FindFragmentById(const uint64 FragmentId) const
```

AST · строки 32–42

```
34 Вызывает ReadAccessCheck()
36 Объявляет — const FFragmentInfo* const* Result = FragmentInfoByID.Find(FragmentId);
37 Если (Result != nullptr)
39   Возвращает *Result
41 Возвращает nullptr
```

<a id="sym-1457589"></a>

## UE::Mass::Trace::FMassTraceProvider::FindArchetypeById

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 44 · function

```
const FArchetypeInfo * UE::Mass::Trace::FMassTraceProvider::FindArchetypeById(const uint64 ArchetypeId) const
```

AST · строки 44–54

```
46 Вызывает ReadAccessCheck()
48 Объявляет — const FArchetypeInfo* const* Result = ArchetypeByID.Find(ArchetypeId);
49 Если (Result != nullptr)
51   Возвращает *Result
53 Возвращает nullptr
```

<a id="sym-1457590"></a>

## UE::Mass::Trace::FMassTraceProvider::EnumerateFragments

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 56 · function

```
void UE::Mass::Trace::FMassTraceProvider::EnumerateFragments(const TFunctionRef<void (const FFragmentInfo & FragmentInfo,int32 Index)> Callback,const int32 BeginIndex) const
```

AST · строки 56–64

```
58 Вызывает ReadAccessCheck()
59 Цикл — for (int32 Index = BeginIndex, End = FragmentInfos.Num(); Index < End; Index++)
61   Объявляет — const FFragmentInfo& FragmentInfo = FragmentInfos[Index];
62   Вызывает Callback(FragmentInfo, Index)
```

<a id="sym-1457591"></a>

## UE::Mass::Trace::FMassTraceProvider::GetEntityEventCount

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 66 · function

```
uint64 UE::Mass::Trace::FMassTraceProvider::GetEntityEventCount() const
```

AST · строки 66–71

```
68 Вызывает ReadAccessCheck()
70 Возвращает EntityEvents.Num()
```

<a id="sym-1457592"></a>

## UE::Mass::Trace::FMassTraceProvider::GetEntityEvent

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 73 · function

```
TValueOrError<FEntityEventRecord,void> UE::Mass::Trace::FMassTraceProvider::GetEntityEvent(const uint64 EventIndex) const
```

AST · строки 73–83

```
75 Вызывает ReadAccessCheck()
77 Если (EventIndex < EntityEvents.Num())
79   Возвращает MakeValue(EntityEvents[EventIndex])
82 Возвращает MakeError()
```

<a id="sym-1457593"></a>

## UE::Mass::Trace::FMassTraceProvider::EnumerateEntityEvents

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 85 · function

```
void UE::Mass::Trace::FMassTraceProvider::EnumerateEntityEvents(const uint64 StartIndex,const uint64 Count,const TFunctionRef<void (const FEntityEventRecord &,uint64 EventIndex)> Callback) const
```

AST · строки 85–97

```
90 Вызывает ReadAccessCheck()
92 Объявляет — const uint64 EndIndex = FPlatformMath::Min(StartIndex + Count, EntityEvents.Num());
93 Цикл — for (uint64 Index = StartIndex; Index < EndIndex; Index++)
95   Вызывает Callback(EntityEvents[Index], Index)
```

<a id="sym-1457594"></a>

## UE::Mass::Trace::FMassTraceProvider::GetRegionCount

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 99 · function

```
uint64 UE::Mass::Trace::FMassTraceProvider::GetRegionCount() const
```

AST · строки 99–109

```
101 Вызывает ReadAccessCheck()
103 Объявляет — uint64 RegionCount = 0;
104 Перебор — for (const FRegionLane& Lane : Lanes)
106   Обновляет RegionCount операцией += с Lane.Num()
108 Возвращает RegionCount
```

<a id="sym-1457595"></a>

## UE::Mass::Trace::FMassTraceProvider::GetLaneCount

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 111 · function

```
int32 UE::Mass::Trace::FMassTraceProvider::GetLaneCount() const
```

AST · строки 111–115

```
113 Вызывает ReadAccessCheck()
114 Возвращает Lanes.Num()
```

<a id="sym-1457596"></a>

## UE::Mass::Trace::FMassTraceProvider::GetLane

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 117 · function

```
const FRegionLane * UE::Mass::Trace::FMassTraceProvider::GetLane(const int32 Index) const
```

AST · строки 117–126

```
119 Вызывает ReadAccessCheck()
121 Если (Index < Lanes.Num())
123   Возвращает &(Lanes[Index])
125 Возвращает nullptr
```

<a id="sym-1457597"></a>

## UE::Mass::Trace::FMassTraceProvider::AppendRegionBegin

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 128 · function

```
void UE::Mass::Trace::FMassTraceProvider::AppendRegionBegin(const TCHAR * Name,const double Time)
```

AST · строки 128–133

```
130 Вызывает EditAccessCheck()
132 Вызывает AppendRegionBegin(Name, 0, Time)
```

<a id="sym-1457598"></a>

## UE::Mass::Trace::FMassTraceProvider::AddFragment

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 135 · function

```
void UE::Mass::Trace::FMassTraceProvider::AddFragment(const FFragmentInfo & FragmentInfo)
```

AST · строки 135–146

```
137 Вызывает EditAccessCheck()
139 Если (FragmentInfoByID.Find(FragmentInfo.Id) == nullptr)
141   Объявляет — const uint64 Id = FragmentInfo.Id;
142   Объявляет — const int32 AllocatedIndex = FragmentInfos.AddElement(FragmentInfo);
143   Объявляет — const FFragmentInfo* AllocatedFragment = &FragmentInfos[AllocatedIndex];
144   Вызывает FragmentInfoByID.Add(Id, AllocatedFragment)
```

<a id="sym-1457599"></a>

## UE::Mass::Trace::FMassTraceProvider::AddArchetype

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 148 · function

```
void UE::Mass::Trace::FMassTraceProvider::AddArchetype(const FArchetypeInfo & ArchetypeInfo)
```

AST · строки 148–159

```
150 Вызывает EditAccessCheck()
152 Если (ArchetypeByID.Find(ArchetypeInfo.Id) == nullptr)
154   Объявляет — const uint64 Id = ArchetypeInfo.Id;
155   Объявляет — const int32 AllocatedIndex = ArchetypeInfos.AddElement(ArchetypeInfo);
156   Объявляет — const FArchetypeInfo* AllocatedArchetype = &ArchetypeInfos[AllocatedIndex];
157   Вызывает ArchetypeByID.Add(Id, AllocatedArchetype)
```

<a id="sym-1457600"></a>

## UE::Mass::Trace::FMassTraceProvider::BulkAddEntity

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 161 · function

```
void UE::Mass::Trace::FMassTraceProvider::BulkAddEntity(const double RecordingTime,const double ProfileTime,const TConstArrayView<uint64> Entities,const TConstArrayView<uint64> ArchetypeIDs)
```

AST · строки 161–176

```
163 Вызывает EditAccessCheck()
165 Объявляет — FEntityEventRecord Row;
166 Записывает в Row.Time значение RecordingTime
167 Записывает в Row.ProfileTime значение ProfileTime
168 Записывает в Row.Operation значение EEntityEventType::Created
170 Цикл — for (int32 Index = 0, End = Entities.Num(); Index < End; Index++)
172   Записывает в Row.ArchetypeID значение ArchetypeIDs[Index]
173   Записывает в Row.Entity значение Entities[Index]
174   Вызывает EntityEvents.EmplaceBack(Row)
```

<a id="sym-1457601"></a>

## UE::Mass::Trace::FMassTraceProvider::BulkMoveEntity

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 178 · function

```
void UE::Mass::Trace::FMassTraceProvider::BulkMoveEntity(const double RecordingTime,const double ProfileTime,const TConstArrayView<uint64> Entities,const TConstArrayView<uint64> ArchetypeIDs)
```

AST · строки 178–193

```
180 Вызывает EditAccessCheck()
182 Объявляет — FEntityEventRecord Row;
183 Записывает в Row.Time значение RecordingTime
184 Записывает в Row.ProfileTime значение ProfileTime
185 Записывает в Row.Operation значение EEntityEventType::ArchetypeChange
187 Цикл — for (int32 Index = 0, End = Entities.Num(); Index < End; Index++)
189   Записывает в Row.ArchetypeID значение ArchetypeIDs[Index]
190   Записывает в Row.Entity значение Entities[Index]
191   Вызывает EntityEvents.EmplaceBack(Row)
```

<a id="sym-1457602"></a>

## UE::Mass::Trace::FMassTraceProvider::BulkDestroyEntity

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 195 · function

```
void UE::Mass::Trace::FMassTraceProvider::BulkDestroyEntity(const double RecordingTime,const double ProfileTime,const TConstArrayView<uint64> Entities)
```

AST · строки 195–210

```
197 Вызывает EditAccessCheck()
199 Объявляет — FEntityEventRecord Row;
200 Записывает в Row.Time значение RecordingTime
201 Записывает в Row.ProfileTime значение ProfileTime
202 Записывает в Row.Operation значение EEntityEventType::Destroyed
203 Записывает в Row.ArchetypeID значение 0
205 Цикл — for (int32 Index = 0, End = Entities.Num(); Index < End; Index++)
207   Записывает в Row.Entity значение Entities[Index]
208   Вызывает EntityEvents.EmplaceBack(Row)
```

<a id="sym-1457603"></a>

## UE::Mass::Trace::FMassTraceProvider::AppendRegionBegin

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 212 · function

```
void UE::Mass::Trace::FMassTraceProvider::AppendRegionBegin(const TCHAR * Name,const uint64 ID,const double Time)
```

AST с фрагментами · строки 212–258

```
214 Вызывает EditAccessCheck()
216 Объявляет — FRegion** OpenRegion = ID ? OpenRegionsByID.Find(ID) : OpenRegionsByName.Find(Name);
218 Если (OpenRegion)
220   Операция — ++NumWarnings
221   Если (NumWarnings <= MaxWarningMessages)
223     Вызывает UE_LOGF(LogMassTrace, Warning, "[Regions] A region begin event (%ls) was encountered while a region with same name is already open.", Name)
226 Иначе
228   Объявляет — FRegion Region;
229   Записывает в Region.BeginTime значение Time
230   Записывает в Region.Text значение Session.StoreString(Name)
231   Записывает в Region.ID значение ID
232   Записывает в Region.Depth значение CalculateRegionDepth(Region)
234   Если (Region.Depth == Lanes.Num())
236     Вызывает Lanes.Emplace(Session.GetLinearAllocator())
239   Вызывает Lanes[Region.Depth].Regions.EmplaceBack(Region)
240   Объявляет — FRegion* NewOpenRegion = &(Lanes[Region.Depth].Regions.Last());
242   Если (ID)
244     Вызывает OpenRegionsByID.Add(Region.ID, NewOpenRegion)
246   Иначе
248     Вызывает OpenRegionsByName.Add(Region.Text, NewOpenRegion)
250   Операция — UpdateCounter++
255 Объявляет — TraceServices::FAnalysisSessionEditScope SessionEditScope(Session);
256 Вызывает Session.UpdateDurationSeconds(Time)
```

<a id="sym-1457604"></a>

## UE::Mass::Trace::FMassTraceProvider::AppendRegionEnd

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 260 · function

```
void UE::Mass::Trace::FMassTraceProvider::AppendRegionEnd(const uint64 ID,const double Time)
```

AST · строки 260–272

```
262 Вызывает EditAccessCheck()
264 Объявляет — FRegion** OpenRegionPos = OpenRegionsByID.Find(ID);
265 Объявляет — FRegion* OpenRegion = nullptr;
266 Если (OpenRegionPos)
268   Записывает в OpenRegion значение *OpenRegionPos
271 Вызывает AppendRegionEndInternal(OpenRegion, Time)
```

<a id="sym-1457605"></a>

## UE::Mass::Trace::FMassTraceProvider::AppendRegionEnd

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 274 · function

```
void UE::Mass::Trace::FMassTraceProvider::AppendRegionEnd(const TCHAR * Name,const double Time)
```

AST с фрагментами · строки 274–294

```
276 Вызывает EditAccessCheck()
278 Объявляет — FRegion** OpenRegionPos = OpenRegionsByName.Find(Name);
279 Объявляет — FRegion* OpenRegion = nullptr;
280 Если (OpenRegionPos)
282   Записывает в OpenRegion значение *OpenRegionPos
284 Иначе
286   Операция — ++NumWarnings
287   Если (NumWarnings <= MaxWarningMessages)
289     Вызывает UE_LOGF(LogMassTrace, Warning, "[Regions] A region end event (%ls) was encountered without having seen a matching region start event first.", Name)
293 Вызывает AppendRegionEndInternal(OpenRegion, Time)
```

<a id="sym-1457606"></a>

## UE::Mass::Trace::FMassTraceProvider::AppendRegionEndInternal

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 296 · function

```
void UE::Mass::Trace::FMassTraceProvider::AppendRegionEndInternal(FRegion * OpenRegion,const double Time)
```

AST · строки 296–315

```
298 Если (OpenRegion)
300   Записывает в OpenRegion->EndTime значение Time
302   Если (OpenRegion->ID)
304     Вызывает OpenRegionsByID.Remove(OpenRegion->ID)
306   Вызывает OpenRegionsByName.Remove(OpenRegion->Text)
307   Операция — UpdateCounter++
312 Объявляет — TraceServices::FAnalysisSessionEditScope SessionEditScope(Session);
313 Вызывает Session.UpdateDurationSeconds(Time)
```

<a id="sym-1457607"></a>

## UE::Mass::Trace::FMassTraceProvider::OnAnalysisSessionEnded

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 317 · function

```
void UE::Mass::Trace::FMassTraceProvider::OnAnalysisSessionEnded()
```

AST с фрагментами · строки 317–348

```
319 Вызывает EditAccessCheck()
321 Объявляет — auto PrintOpenRegionMessage = [this](const TPair<uint64, FRegion*>& Pair) { const FRegion* Region = Pair.Value; ++NumWarnings; if (NumWarnings <= MaxWarningMessages) { UE_LOGF(LogMassTrace, Warning, "[Regions] A region begin event (%ls) was never closed.", Region->Text) } };
330 Вызывает Algo::ForEach(OpenRegionsByID, PrintOpenRegionMessage)
331 Вызывает Algo::ForEach(OpenRegionsByName, [this](const TPair<FStringView, FRegion*>& Pair) { const FRegion* Region = Pair.Value; ++NumWarnings; if (NumWarnings <= MaxWarningMessages) { UE_LOGF(LogMassTrace, Warning, "[Regions] A region begin event (%ls) was never closed.", Region->Text) } })
341 Если (NumWarnings > 0 || NumErrors > 0)
343   Вызывает UE_LOGF(LogMassTrace, Error, "[Regions] %u warnings; %u errors", NumWarnings, NumErrors)
346 Объявляет — const uint64 TotalRegionCount = GetRegionCount();
347 Вызывает UE_LOGF(LogMassTrace, Log, "[Regions] Analysis completed (%llu regions, %d lanes).", TotalRegionCount, Lanes.Num())
```

<a id="sym-1457608"></a>

## UE::Mass::Trace::FMassTraceProvider::OnAnalysisSessionEnded::__anon23f8a9cb0102

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 322 · function

```
UE::Mass::Trace::FMassTraceProvider::OnAnalysisSessionEnded::__anon23f8a9cb0102(const TPair<uint64, FRegion*>& Pair)
```

Лямбда AST с фрагментами · строки 322–329

```
321 Захват лямбды — [this]
323 Объявляет — const FRegion* Region = Pair.Value;
324 Операция — ++NumWarnings
325 Если (NumWarnings <= MaxWarningMessages)
327   Вызывает UE_LOGF(LogMassTrace, Warning, "[Regions] A region begin event (%ls) was never closed.", Region->Text)
```

<a id="sym-1457609"></a>

## UE::Mass::Trace::FMassTraceProvider::OnAnalysisSessionEnded::__anon23f8a9cb0202

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 332 · function

```
UE::Mass::Trace::FMassTraceProvider::OnAnalysisSessionEnded::__anon23f8a9cb0202(const TPair<FStringView, FRegion*>& Pair)
```

Лямбда AST с фрагментами · строки 332–339

```
331 Захват лямбды — [this]
333 Объявляет — const FRegion* Region = Pair.Value;
334 Операция — ++NumWarnings
335 Если (NumWarnings <= MaxWarningMessages)
337   Вызывает UE_LOGF(LogMassTrace, Warning, "[Regions] A region begin event (%ls) was never closed.", Region->Text)
```

<a id="sym-1457610"></a>

## UE::Mass::Trace::FMassTraceProvider::CalculateRegionDepth

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 350 · function

```
int32 UE::Mass::Trace::FMassTraceProvider::CalculateRegionDepth(const FRegion & Region) const
```

AST · строки 350–375

```
352 Объявляет — constexpr int32 DepthLimit = 100;
354 Объявляет — int32 NewDepth = 0;
357 Цикл с условием — while (NewDepth < DepthLimit)
359   Если (!Lanes.IsValidIndex(NewDepth))
361     Выходит из ближайшего цикла или switch — break;
364   Объявляет — const FRegion& LastRegion = Lanes[NewDepth].Regions.Last();
365   Если (LastRegion.EndTime <= Region.BeginTime)
367     Выходит из ближайшего цикла или switch — break;
369   Операция — NewDepth++
372 Вызывает ensureMsgf(NewDepth < DepthLimit, TEXT("Regions are nested too deep."))
374 Возвращает NewDepth
```

<a id="sym-1457611"></a>

## UE::Mass::Trace::FMassTraceProvider::EnumerateLanes

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 377 · function

```
void UE::Mass::Trace::FMassTraceProvider::EnumerateLanes(const TFunctionRef<void (const FRegionLane &,int32)> Callback) const
```

AST · строки 377–385

```
379 Вызывает ReadAccessCheck()
381 Цикл — for (int32 LaneIndex = 0; LaneIndex < Lanes.Num(); ++LaneIndex)
383   Вызывает Callback(Lanes[LaneIndex], LaneIndex)
```

<a id="sym-1457612"></a>

## UE::Mass::Trace::FMassTraceProvider::EnumerateRegions

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 387 · function

```
bool UE::Mass::Trace::FMassTraceProvider::EnumerateRegions(const double IntervalStart,const double IntervalEnd,const TFunctionRef<bool (const FRegion &)> Callback) const
```

AST · строки 387–405

```
389 Вызывает ReadAccessCheck()
391 Если (IntervalStart > IntervalEnd)
393   Возвращает false
396 Перебор — for (const FRegionLane& Lane : Lanes)
398   Если (!Lane.EnumerateRegions(IntervalStart, IntervalEnd, Callback))
400     Возвращает false
404 Возвращает true
```

<a id="sym-1457613"></a>

## UE::Mass::Trace::FRegionLane::EnumerateRegions

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 407 · function

```
bool UE::Mass::Trace::FRegionLane::EnumerateRegions(const double IntervalStart,const double IntervalEnd,TFunctionRef<bool (const FRegion &)> Callback) const
```

AST · строки 407–427

```
409 Объявляет — const FInt32Interval OverlapRange = GetElementRangeOverlappingGivenRange<FRegion>(Regions, IntervalStart, IntervalEnd, [](const FRegion& Region) { return Region.BeginTime; }, [](const FRegion& Region) { return Region.EndTime; });
413 Если (OverlapRange.Min == -1)
415   Возвращает true
418 Цикл — for (int32 Index = OverlapRange.Min; Index <= OverlapRange.Max; ++Index)
420   Если (!Callback(Regions[Index]))
422     Возвращает false
426 Возвращает true
```

<a id="sym-1457614"></a>

## UE::Mass::Trace::FRegionLane::EnumerateRegions::__anon23f8a9cb0302

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 410 · function

```
UE::Mass::Trace::FRegionLane::EnumerateRegions::__anon23f8a9cb0302(const FRegion& Region)
```

Лямбда AST · строки 410–410

```
410 Захват лямбды — []
410 Возвращает Region.BeginTime
```

<a id="sym-1457615"></a>

## UE::Mass::Trace::FRegionLane::EnumerateRegions::__anon23f8a9cb0402

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 411 · function

```
UE::Mass::Trace::FRegionLane::EnumerateRegions::__anon23f8a9cb0402(const FRegion& Region)
```

Лямбда AST · строки 411–411

```
411 Захват лямбды — []
411 Возвращает Region.EndTime
```

<a id="sym-1457616"></a>

## UE::Mass::Trace::GetProviderName

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 429 · function

```
FName UE::Mass::Trace::GetProviderName()
```

AST · строки 429–433

```
431 Объявляет — static const FName Name("MassTraceProvider");
432 Возвращает Name
```

<a id="sym-1457617"></a>

## UE::Mass::Trace::SetupMassTraceAnalysis

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 435 · function

```
void UE::Mass::Trace::SetupMassTraceAnalysis(TraceServices::IAnalysisSession & InSession)
```

AST · строки 435–440

```
437 Объявляет — const TSharedPtr<FMassTraceProvider> MassProvider = MakeShared<FMassTraceProvider>(InSession);
438 Вызывает InSession.AddProvider(GetProviderName(), MassProvider)
439 Вызывает InSession.AddAnalyzer(MakeShared<FMassTraceAnalyzer>(InSession, MassProvider.ToSharedRef()))
```

<a id="sym-1457618"></a>

## UE::Mass::Trace::ReadMassTraceProvider

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 442 · function

```
const IMassTraceProvider & UE::Mass::Trace::ReadMassTraceProvider(const TraceServices::IAnalysisSession & Session)
```

Границы Ctags · строки 442–445

```
444 Возвращает *Session.ReadProvider<IMassTraceProvider>(GetProviderName())
```

<a id="sym-1457619"></a>

## UE::Mass::Trace::EditMassTraceProvider

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.cpp, строка 447 · function

```
IEditableMassTraceProvider & UE::Mass::Trace::EditMassTraceProvider(TraceServices::IAnalysisSession & Session)
```

Границы Ctags · строки 447–450

```
449 Возвращает *Session.EditProvider<IEditableMassTraceProvider>(GetProviderName())
```

<a id="sym-1457620"></a>

## UE::Mass::Trace::FMassTraceProvider::FMassTraceProvider

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 31 · prototype

```
UE::Mass::Trace::FMassTraceProvider::FMassTraceProvider(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457586)

<a id="sym-1457621"></a>

## UE::Mass::Trace::FMassTraceProvider::~FMassTraceProvider

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 32 · prototype

```
UE::Mass::Trace::FMassTraceProvider::~FMassTraceProvider()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1457622"></a>

## UE::Mass::Trace::FMassTraceProvider::BeginRead

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 36 · function

```
void UE::Mass::Trace::FMassTraceProvider::BeginRead() const
```

Передаёт управление Lock.BeginRead с аргументами GMassInsightsProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает Lock.BeginRead(GMassInsightsProviderLockState)
```

<a id="sym-1457623"></a>

## UE::Mass::Trace::FMassTraceProvider::EndRead

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 40 · function

```
void UE::Mass::Trace::FMassTraceProvider::EndRead() const
```

Передаёт управление Lock.EndRead с аргументами GMassInsightsProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает Lock.EndRead(GMassInsightsProviderLockState)
```

<a id="sym-1457624"></a>

## UE::Mass::Trace::FMassTraceProvider::ReadAccessCheck

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 44 · function

```
void UE::Mass::Trace::FMassTraceProvider::ReadAccessCheck() const
```

Передаёт управление Lock.ReadAccessCheck с аргументами GMassInsightsProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает Lock.ReadAccessCheck(GMassInsightsProviderLockState)
```

<a id="sym-1457625"></a>

## UE::Mass::Trace::FMassTraceProvider::GetFragmentCount

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 49 · prototype

```
int32 UE::Mass::Trace::FMassTraceProvider::GetFragmentCount() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457587)

<a id="sym-1457626"></a>

## UE::Mass::Trace::FMassTraceProvider::FindFragmentById

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 50 · prototype

```
const FFragmentInfo * UE::Mass::Trace::FMassTraceProvider::FindFragmentById(uint64 FragmentId) const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457588)

<a id="sym-1457627"></a>

## UE::Mass::Trace::FMassTraceProvider::FindArchetypeById

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 51 · prototype

```
const FArchetypeInfo * UE::Mass::Trace::FMassTraceProvider::FindArchetypeById(uint64 ArchetypeId) const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457589)

<a id="sym-1457628"></a>

## UE::Mass::Trace::FMassTraceProvider::EnumerateFragments

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 53 · prototype

```
void UE::Mass::Trace::FMassTraceProvider::EnumerateFragments(TFunctionRef<void (const FFragmentInfo & FragmentInfo,int32 Index)> Callback,int32 BeginIndex=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1457629"></a>

## UE::Mass::Trace::FMassTraceProvider::GetEntityEventCount

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 55 · prototype

```
uint64 UE::Mass::Trace::FMassTraceProvider::GetEntityEventCount() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457591)

<a id="sym-1457630"></a>

## UE::Mass::Trace::FMassTraceProvider::GetEntityEvent

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 56 · prototype

```
TValueOrError<FEntityEventRecord,void> UE::Mass::Trace::FMassTraceProvider::GetEntityEvent(uint64 EventIndex) const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457592)

<a id="sym-1457631"></a>

## UE::Mass::Trace::FMassTraceProvider::EnumerateEntityEvents

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 57 · prototype

```
void UE::Mass::Trace::FMassTraceProvider::EnumerateEntityEvents(uint64 StartIndex,uint64 Count,TFunctionRef<void (const FEntityEventRecord &,uint64)> Callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1457632"></a>

## UE::Mass::Trace::FMassTraceProvider::GetRegionCount

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 62 · prototype

```
uint64 UE::Mass::Trace::FMassTraceProvider::GetRegionCount() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457594)

<a id="sym-1457633"></a>

## UE::Mass::Trace::FMassTraceProvider::GetLaneCount

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 63 · prototype

```
int32 UE::Mass::Trace::FMassTraceProvider::GetLaneCount() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457595)

<a id="sym-1457634"></a>

## UE::Mass::Trace::FMassTraceProvider::GetLane

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 65 · prototype

```
const FRegionLane * UE::Mass::Trace::FMassTraceProvider::GetLane(int32 Index) const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457596)

<a id="sym-1457635"></a>

## UE::Mass::Trace::FMassTraceProvider::EnumerateRegions

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 67 · prototype

```
bool UE::Mass::Trace::FMassTraceProvider::EnumerateRegions(double IntervalStart,double IntervalEnd,TFunctionRef<bool (const FRegion &)> Callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1457636"></a>

## UE::Mass::Trace::FMassTraceProvider::EnumerateLanes

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 68 · prototype

```
void UE::Mass::Trace::FMassTraceProvider::EnumerateLanes(TFunctionRef<void (const FRegionLane &,const int32)> Callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1457637"></a>

## UE::Mass::Trace::FMassTraceProvider::GetUpdateCounter

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 70 · function

```
uint64 UE::Mass::Trace::FMassTraceProvider::GetUpdateCounter() const
```

AST · строки 70–74

```
72 Вызывает ReadAccessCheck()
73 Возвращает UpdateCounter
```

<a id="sym-1457638"></a>

## UE::Mass::Trace::FMassTraceProvider::BeginEdit

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 78 · function

```
void UE::Mass::Trace::FMassTraceProvider::BeginEdit() const
```

Передаёт управление Lock.BeginWrite с аргументами GMassInsightsProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает Lock.BeginWrite(GMassInsightsProviderLockState)
```

<a id="sym-1457639"></a>

## UE::Mass::Trace::FMassTraceProvider::EndEdit

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 82 · function

```
void UE::Mass::Trace::FMassTraceProvider::EndEdit() const
```

Передаёт управление Lock.EndWrite с аргументами GMassInsightsProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает Lock.EndWrite(GMassInsightsProviderLockState)
```

<a id="sym-1457640"></a>

## UE::Mass::Trace::FMassTraceProvider::EditAccessCheck

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 86 · function

```
void UE::Mass::Trace::FMassTraceProvider::EditAccessCheck() const
```

Передаёт управление Lock.WriteAccessCheck с аргументами GMassInsightsProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает Lock.WriteAccessCheck(GMassInsightsProviderLockState)
```

<a id="sym-1457641"></a>

## UE::Mass::Trace::FMassTraceProvider::AddFragment

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 91 · prototype

```
void UE::Mass::Trace::FMassTraceProvider::AddFragment(const FFragmentInfo & FragmentInfo)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457598)

<a id="sym-1457642"></a>

## UE::Mass::Trace::FMassTraceProvider::AddArchetype

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 92 · prototype

```
void UE::Mass::Trace::FMassTraceProvider::AddArchetype(const FArchetypeInfo & ArchetypeInfo)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457599)

<a id="sym-1457643"></a>

## UE::Mass::Trace::FMassTraceProvider::BulkAddEntity

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 94 · prototype

```
void UE::Mass::Trace::FMassTraceProvider::BulkAddEntity(double RecordingTime,double ProfileTime,TConstArrayView<uint64> Entities,TConstArrayView<uint64> ArchetypeIDs)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457600)

<a id="sym-1457644"></a>

## UE::Mass::Trace::FMassTraceProvider::BulkMoveEntity

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 95 · prototype

```
void UE::Mass::Trace::FMassTraceProvider::BulkMoveEntity(double RecordingTime,double ProfileTime,TConstArrayView<uint64> Entities,TConstArrayView<uint64> ArchetypeIDs)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457601)

<a id="sym-1457645"></a>

## UE::Mass::Trace::FMassTraceProvider::BulkDestroyEntity

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 96 · prototype

```
void UE::Mass::Trace::FMassTraceProvider::BulkDestroyEntity(double RecordingTime,double ProfileTime,TConstArrayView<uint64> Entities)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457602)

<a id="sym-1457646"></a>

## UE::Mass::Trace::FMassTraceProvider::AppendRegionBegin

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 98 · prototype

```
void UE::Mass::Trace::FMassTraceProvider::AppendRegionBegin(const TCHAR * Name,uint64 ID,double Time)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457603)

<a id="sym-1457647"></a>

## UE::Mass::Trace::FMassTraceProvider::AppendRegionBegin

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 99 · prototype

```
void UE::Mass::Trace::FMassTraceProvider::AppendRegionBegin(const TCHAR * Name,double Time)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457597)

<a id="sym-1457648"></a>

## UE::Mass::Trace::FMassTraceProvider::AppendRegionEnd

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 100 · prototype

```
void UE::Mass::Trace::FMassTraceProvider::AppendRegionEnd(const TCHAR * Name,double Time)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457605)

<a id="sym-1457649"></a>

## UE::Mass::Trace::FMassTraceProvider::AppendRegionEnd

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 101 · prototype

```
void UE::Mass::Trace::FMassTraceProvider::AppendRegionEnd(const uint64 ID,double Time)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457604)

<a id="sym-1457650"></a>

## UE::Mass::Trace::FMassTraceProvider::OnAnalysisSessionEnded

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 103 · prototype

```
void UE::Mass::Trace::FMassTraceProvider::OnAnalysisSessionEnded()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457607)

<a id="sym-1457651"></a>

## UE::Mass::Trace::FMassTraceProvider::CalculateRegionDepth

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 107 · prototype

```
int32 UE::Mass::Trace::FMassTraceProvider::CalculateRegionDepth(const FRegion & Item) const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457610)

Комментарий исходника

```
Update the depth member of a region to allow overlapping regions to be displayed on separate lanes.
```

<a id="sym-1457652"></a>

## UE::Mass::Trace::FMassTraceProvider::AppendRegionEndInternal

Source/Runtime/Mass/MassDeveloper/Private/Trace/MassTraceProvider.h, строка 108 · prototype

```
void UE::Mass::Trace::FMassTraceProvider::AppendRegionEndInternal(FRegion * OpenRegion,double Time)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457606)

<a id="sym-1457653"></a>

## UE::Mass::Trace::FRegionLane::FRegionLane

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 32 · function

```
UE::Mass::Trace::FRegionLane::FRegionLane(TraceServices::ILinearAllocator & InAllocator)
```

AST · строки 32–34

```
32 Инициализирует — : Regions(InAllocator, 512)
33 Пустое тело функции.
```

<a id="sym-1457654"></a>

## UE::Mass::Trace::FRegionLane::Num

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 36 · function

```
int32 UE::Mass::Trace::FRegionLane::Num() const
```

AST · строки 36–39

```
38 Возвращает static_cast<int32>(Regions.Num())
```

<a id="sym-1457655"></a>

## UE::Mass::Trace::FRegionLane::EnumerateRegions

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 48 · prototype

```
UE_API bool UE::Mass::Trace::FRegionLane::EnumerateRegions(double IntervalStart,double IntervalEnd,TFunctionRef<bool (const FRegion &)> Callback) const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457613)

Комментарий исходника

```
Call Callback for every region overlapping the interval defined by IntervalStart and IntervalEnd
@param IntervalStart the start time of the interval to enumerate regions for.
@param IntervalEnd the end time of the interval to enumerate regions for.
@param Callback a callback called for each region. Return false to abort iteration.
@returns true if the enumeration finished, false if it was aborted by the callback returning false
```

<a id="sym-1457656"></a>

## UE::Mass::Trace::FFragmentInfo::GetName

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 72 · function

```
const TCHAR * UE::Mass::Trace::FFragmentInfo::GetName() const
```

AST · строки 72–75

```
74 Возвращает *Name
```

<a id="sym-1457657"></a>

## UE::Mass::Trace::FArchetypeInfo::GetFragments

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 83 · function

```
TConstArrayView<const FFragmentInfo * > UE::Mass::Trace::FArchetypeInfo::GetFragments() const
```

Возвращает результат MakeArrayView с аргументами Fragments. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает MakeArrayView(Fragments)
```

<a id="sym-1457658"></a>

## UE::Mass::Trace::IMassTraceProvider::~IMassTraceProvider

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 114 · prototype

```
UE::Mass::Trace::IMassTraceProvider::~IMassTraceProvider()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1457659"></a>

## UE::Mass::Trace::IMassTraceProvider::GetFragmentCount

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 116 · prototype

```
int32 UE::Mass::Trace::IMassTraceProvider::GetFragmentCount() const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457660"></a>

## UE::Mass::Trace::IMassTraceProvider::FindFragmentById

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 117 · prototype

```
const FFragmentInfo * UE::Mass::Trace::IMassTraceProvider::FindFragmentById(uint64 FragmentId) const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457661"></a>

## UE::Mass::Trace::IMassTraceProvider::FindArchetypeById

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 118 · prototype

```
const FArchetypeInfo * UE::Mass::Trace::IMassTraceProvider::FindArchetypeById(uint64 ArchetypeId) const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457662"></a>

## UE::Mass::Trace::IMassTraceProvider::EnumerateFragments

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 120 · prototype

```
void UE::Mass::Trace::IMassTraceProvider::EnumerateFragments(TFunctionRef<void (const FFragmentInfo & FragmentInfo,int32 Index)> Callback,int32 BeginIndex=0) const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457663"></a>

## UE::Mass::Trace::IMassTraceProvider::GetEntityEvent

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 122 · prototype

```
TValueOrError<FEntityEventRecord,void> UE::Mass::Trace::IMassTraceProvider::GetEntityEvent(uint64 EventIndex) const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457664"></a>

## UE::Mass::Trace::IMassTraceProvider::GetEntityEventCount

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 124 · prototype

```
uint64 UE::Mass::Trace::IMassTraceProvider::GetEntityEventCount() const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457665"></a>

## UE::Mass::Trace::IMassTraceProvider::EnumerateEntityEvents

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 130 · prototype

```
void UE::Mass::Trace::IMassTraceProvider::EnumerateEntityEvents(uint64 StartIndex,uint64 Count,TFunctionRef<void (const FEntityEventRecord &,uint64 EventIndex)> Callback) const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457666"></a>

## UE::Mass::Trace::IMassTraceProvider::GetRegionCount

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 138 · prototype

```
uint64 UE::Mass::Trace::IMassTraceProvider::GetRegionCount() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457667"></a>

## UE::Mass::Trace::IMassTraceProvider::GetLaneCount

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 143 · prototype

```
int32 UE::Mass::Trace::IMassTraceProvider::GetLaneCount() const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457668"></a>

## UE::Mass::Trace::IMassTraceProvider::GetLane

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 150 · prototype

```
const FRegionLane * UE::Mass::Trace::IMassTraceProvider::GetLane(int32 Index) const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457669"></a>

## UE::Mass::Trace::IMassTraceProvider::EnumerateRegions

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 159 · prototype

```
bool UE::Mass::Trace::IMassTraceProvider::EnumerateRegions(double IntervalStart,double IntervalEnd,TFunctionRef<bool (const FRegion &)> Callback) const
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457670"></a>

## UE::Mass::Trace::IMassTraceProvider::EnumerateLanes

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 164 · prototype

```
void UE::Mass::Trace::IMassTraceProvider::EnumerateLanes(TFunctionRef<void (const FRegionLane &,const int32)> Callback) const
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457671"></a>

## UE::Mass::Trace::IMassTraceProvider::GetUpdateCounter

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 170 · prototype

```
uint64 UE::Mass::Trace::IMassTraceProvider::GetUpdateCounter() const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457672"></a>

## UE::Mass::Trace::IEditableMassTraceProvider::~IEditableMassTraceProvider

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 180 · prototype

```
UE::Mass::Trace::IEditableMassTraceProvider::~IEditableMassTraceProvider()
```

Явное объявление · строки 180–180

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1457673"></a>

## UE::Mass::Trace::IEditableMassTraceProvider::AddFragment

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 182 · prototype

```
void UE::Mass::Trace::IEditableMassTraceProvider::AddFragment(const FFragmentInfo & FragmentInfo)
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457674"></a>

## UE::Mass::Trace::IEditableMassTraceProvider::AddArchetype

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 183 · prototype

```
void UE::Mass::Trace::IEditableMassTraceProvider::AddArchetype(const FArchetypeInfo & ArchetypeInfo)
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457675"></a>

## UE::Mass::Trace::IEditableMassTraceProvider::BulkAddEntity

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 185 · prototype

```
void UE::Mass::Trace::IEditableMassTraceProvider::BulkAddEntity(double RecordingTime,double ProfileTime,TConstArrayView<uint64> Entities,TConstArrayView<uint64> ArchetypeIDs)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457676"></a>

## UE::Mass::Trace::IEditableMassTraceProvider::BulkMoveEntity

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 186 · prototype

```
void UE::Mass::Trace::IEditableMassTraceProvider::BulkMoveEntity(double RecordingTime,double ProfileTime,TConstArrayView<uint64> Entities,TConstArrayView<uint64> ArchetypeIDs)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457677"></a>

## UE::Mass::Trace::IEditableMassTraceProvider::BulkDestroyEntity

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 187 · prototype

```
void UE::Mass::Trace::IEditableMassTraceProvider::BulkDestroyEntity(double RecordingTime,double ProfileTime,TConstArrayView<uint64> Entities)
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457678"></a>

## UE::Mass::Trace::IEditableMassTraceProvider::AppendRegionBegin

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 195 · prototype

```
void UE::Mass::Trace::IEditableMassTraceProvider::AppendRegionBegin(const TCHAR * Name,double Time)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457679"></a>

## UE::Mass::Trace::IEditableMassTraceProvider::AppendRegionBegin

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 204 · prototype

```
void UE::Mass::Trace::IEditableMassTraceProvider::AppendRegionBegin(const TCHAR * Name,uint64 ID,double Time)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457680"></a>

## UE::Mass::Trace::IEditableMassTraceProvider::AppendRegionEnd

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 212 · prototype

```
void UE::Mass::Trace::IEditableMassTraceProvider::AppendRegionEnd(const TCHAR * Name,double Time)
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457681"></a>

## UE::Mass::Trace::IEditableMassTraceProvider::AppendRegionEnd

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 220 · prototype

```
void UE::Mass::Trace::IEditableMassTraceProvider::AppendRegionEnd(const uint64 ID,double Time)
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457682"></a>

## UE::Mass::Trace::IEditableMassTraceProvider::OnAnalysisSessionEnded

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 226 · prototype

```
void UE::Mass::Trace::IEditableMassTraceProvider::OnAnalysisSessionEnded()
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457683"></a>

## UE::Mass::Trace::GetProviderName

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 231 · prototype

```
UE_API FName UE::Mass::Trace::GetProviderName()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457616)

<a id="sym-1457684"></a>

## UE::Mass::Trace::SetupMassTraceAnalysis

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 232 · prototype

```
UE_API void UE::Mass::Trace::SetupMassTraceAnalysis(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457617)

<a id="sym-1457685"></a>

## UE::Mass::Trace::ReadMassTraceProvider

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 234 · prototype

```
UE_API const IMassTraceProvider & UE::Mass::Trace::ReadMassTraceProvider(const TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457618)

<a id="sym-1457686"></a>

## UE::Mass::Trace::EditMassTraceProvider

Source/Runtime/Mass/MassDeveloper/Public/Trace/MassTraceTypes.h, строка 235 · prototype

```
UE_API IEditableMassTraceProvider & UE::Mass::Trace::EditMassTraceProvider(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457619)

<a id="sym-1457687"></a>

## UE::NavigationRelevant::IsNavigationRelevant

Source/Runtime/Mass/MassEngine/Private/AI/MassEngineNavigationProcessors.cpp, строка 25 · function

```
bool UE::NavigationRelevant::IsNavigationRelevant(const FMassPhysicsCollisionSettingsFragment & CollisionSettingsFragment,const FMassStaticMeshFragment & MeshFragment,const FTransformFragment & TransformFragment)
```

AST · строки 25–52

```
29 Если (TransformFragment.GetTransform().GetScale3D().IsNearlyZero())
31   Возвращает false
36 Если (!CollisionEnabledHasQuery(CollisionSettingsFragment.CollisionType))
38   Возвращает false
41 Объявляет — const FCollisionResponseContainer& ResponseToChannels = CollisionSettingsFragment.CollisionResponse;
42 Если (!(ResponseToChannels.GetResponse(ECC_Pawn) == ECR_Block || ResponseToChannels.GetResponse(ECC_Vehicle) == ECR_Block))
45   Возвращает false
50 Объявляет — const UStaticMesh* Mesh = MeshFragment.Mesh.Get();
51 Возвращает Mesh != nullptr && !Mesh->IsCompiling() && Mesh->IsNavigationRelevant()
```

<a id="sym-1457688"></a>

## UE::NavigationRelevant::GetNavigationData

Source/Runtime/Mass/MassEngine/Private/AI/MassEngineNavigationProcessors.cpp, строка 54 · function

```
void UE::NavigationRelevant::GetNavigationData(const FNavigationElement & Element,const FMassNavigationRelevantParameters & Parameters,const TWeakObjectPtr<UNavCollisionBase> WeakNavCollision,FNavigationRelevantData & OutData)
```

AST · строки 54–84

```
57 Если (Parameters.bFillCollisionUnderneathForNavData)
59   Объявляет — FCompositeNavModifier CompositeNavModifier;
60   Вызывает CompositeNavModifier.SetFillCollisionUnderneathForNavmesh(true)
61   Вызывает OutData.Modifiers.Add(CompositeNavModifier)
66 Если (UNavCollisionBase* NavCollision = WeakNavCollision.Get())
68   Если (NavCollision->IsDynamicObstacle())
70     Вызывает NavCollision->GetNavigationModifier(OutData.Modifiers, Element.GetTransform())
```

<a id="sym-1457689"></a>

## UE::NavigationRelevant::DoCustomNavigableGeometryExport

Source/Runtime/Mass/MassEngine/Private/AI/MassEngineNavigationProcessors.cpp, строка 86 · function

```
bool UE::NavigationRelevant::DoCustomNavigableGeometryExport(const FNavigationElement & Element,const TWeakObjectPtr<UNavCollisionBase> WeakNavCollision,FNavigableGeometryExport & OutGeomExport)
```

AST · строки 86–107

```
88 Если (const UNavCollisionBase* NavCollision = WeakNavCollision.Get())
91   Если (NavCollision->IsDynamicObstacle())
95     Возвращает false
98   Если (const bool bHasExportedGeometry = NavCollision->ExportGeometry(Element.GetTransform(), OutGeomExport))
102     Возвращает false
106 Возвращает true
```

<a id="sym-1457690"></a>

## UE::NavigationRelevant::ConfigureElement

Source/Runtime/Mass/MassEngine/Private/AI/MassEngineNavigationProcessors.cpp, строка 109 · function

```
void UE::NavigationRelevant::ConfigureElement(const UObject * Owner,FNavigationElement & OutElement,const FMassStaticMeshFragment & MeshFragment,const FTransformFragment & TransformFragment,const FMassNavigationRelevantParameters & NavigationRelevantParameters)
```

AST · строки 109–144

```
116 Объявляет — const UStaticMesh* StaticMesh = MeshFragment.Mesh.Get();
117 Объявляет — const FTransform& Transform = TransformFragment.GetTransform();
118 Если (StaticMesh)
120   Вызывает OutElement.SetBodySetup(StaticMesh->GetBodySetup())
121   Вызывает OutElement.SetBounds(StaticMesh->GetNavigationBounds(Transform))
123 Вызывает OutElement.SetTransform(Transform)
125 Вызывает OutElement.NavigationDataExportDelegate.BindWeakLambda(Owner, [NavigationRelevantParameters, WeakNavCollision = TWeakObjectPtr<UNavCollisionBase>(StaticMesh ? StaticMesh->GetNavCollision() : nullptr)] (const FNavigationElement& Element, FNavigationRelevantData& OutNavigationRelevantData) { GetNavigationData( Element, NavigationRelevantParameters, WeakNavCollision, OutNavigationRelevantData); })
135 Вызывает OutElement.CustomGeometryExportDelegate.BindWeakLambda(Owner, [WeakNavCollision = TWeakObjectPtr<UNavCollisionBase>(StaticMesh ? StaticMesh->GetNavCollision() : nullptr)] (const FNavigationElement& Element, FNavigableGeometryExport& OutGeometry, bool& bOutExportDefaultGeometry) { bOutExportDefaultGeometry = DoCustomNavigableGeometryExport( Element, WeakNavCollision, OutGeometry); })
```

<a id="sym-1457691"></a>

## UE::NavigationRelevant::ConfigureElement::__anonf9f899550102

Source/Runtime/Mass/MassEngine/Private/AI/MassEngineNavigationProcessors.cpp, строка 128 · function

```
UE::NavigationRelevant::ConfigureElement::__anonf9f899550102(const FNavigationElement& Element, FNavigationRelevantData& OutNavigationRelevantData)
```

Лямбда AST · строки 128–134

```
126 Захват лямбды — [NavigationRelevantParameters, WeakNavCollision = TWeakObjectPtr<UNavCollisionBase>(StaticMesh ? StaticMesh->GetNavCollision() : nullptr)]
129 Вызывает GetNavigationData( Element, NavigationRelevantParameters, WeakNavCollision, OutNavigationRelevantData)
```

<a id="sym-1457692"></a>

## UE::NavigationRelevant::ConfigureElement::__anonf9f899550202

Source/Runtime/Mass/MassEngine/Private/AI/MassEngineNavigationProcessors.cpp, строка 138 · function

```
UE::NavigationRelevant::ConfigureElement::__anonf9f899550202(const FNavigationElement& Element, FNavigableGeometryExport& OutGeometry, bool& bOutExportDefaultGeometry)
```

Лямбда AST · строки 138–143

```
136 Захват лямбды — [WeakNavCollision = TWeakObjectPtr<UNavCollisionBase>(StaticMesh ? StaticMesh->GetNavCollision() : nullptr)]
139 Записывает в bOutExportDefaultGeometry значение DoCustomNavigableGeometryExport( Element, WeakNavCollision, OutGeometry)
```

<a id="sym-1457693"></a>

## UMassNavigationElementProcessor::UMassNavigationElementProcessor

Source/Runtime/Mass/MassEngine/Private/AI/MassEngineNavigationProcessors.cpp, строка 150 · function

```
UMassNavigationElementProcessor::UMassNavigationElementProcessor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 150–156

```
151 Инициализирует — : Super(ObjectInitializer) , NewRelevantEntityQuery(*this)
154 Записывает в bRequiresGameThreadExecution значение true
155 Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::AllWorldModes)
```

<a id="sym-1457694"></a>

## UMassNavigationElementProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Private/AI/MassEngineNavigationProcessors.cpp, строка 158 · function

```
void UMassNavigationElementProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 158–164

```
160 Вызывает NewRelevantEntityQuery.AddConstSharedRequirement<FMassPhysicsCollisionSettingsFragment>()
161 Вызывает NewRelevantEntityQuery.AddConstSharedRequirement<FMassStaticMeshFragment>()
162 Вызывает NewRelevantEntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
163 Вызывает NewRelevantEntityQuery.AddTagRequirement<FMassNavigationEvaluatedTag>(EMassFragmentPresence::None)
```

<a id="sym-1457695"></a>

## UMassNavigationElementProcessor::Execute

Source/Runtime/Mass/MassEngine/Private/AI/MassEngineNavigationProcessors.cpp, строка 166 · function

```
void UMassNavigationElementProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext)
```

AST · строки 166–206

```
168 Объявляет — using namespace UE::NavigationRelevant;
170 Объявляет — const UObject* EntityManagerOwner = ExecutionContext.GetEntityManagerChecked().GetOwner();
171 Вызывает check(EntityManagerOwner)
174 Объявляет — FMassNavigationRelevantParameters Parameters;
175 Записывает в Parameters.bFillCollisionUnderneathForNavData значение false
176 Объявляет — const FConstSharedStruct ParametersSharedFragment = EntityManager.GetOrCreateConstSharedFragment(Parameters);
178 Вызывает NewRelevantEntityQuery.ForEachEntityChunk(ExecutionContext, [EntityManagerOwner, ParametersSharedFragment](FMassExecutionContext& Context) { const TConstArrayView<FTransformFragment> TransformFragments = Context.GetFragmentView<FTransformFragment>(); const FMassStaticMeshFragment& MeshFragment = Context.GetConstSharedFragment<FMassStaticMeshFragment>(); const FMassPhysicsCollisionSettingsFragment& CollisionSettingsFragment = Context.GetConstSharedFragment<FMassPhysicsCollisionSettingsFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FMassEntityHandle EntityHandle = Context.GetEntity(EntityIt); // Both paths below add FMassNavigationEvaluatedTag so this entity is excluded from future runs. if (!IsNavigationRelevant(CollisionSettingsFragment, MeshFragment, TransformFragments[EntityIt])) { Context.Defer().AddTag<FMassNavigationEvaluatedTag>(EntityHandle); continue; } FMassArchetypeSharedFragmentValues SharedValues; SharedValues.Add(ParametersSharedFragment); FNavigationElement Element(*EntityManagerOwner, EntityHandle.AsNumber()); ConfigureElement(EntityManagerOwner, Element, MeshFragment, TransformFragments[EntityIt], ParametersSharedFragment.Get<const FMassNavigationRelevantParameters>()); const FNavigationElementHandle NavigationElementHandle = FNavigationSystem::AddNavigationElement(EntityManagerOwner->GetWorld(), MoveTemp(Element)); Context.Defer().AddFragmentInstancesWithSharedFragments(EntityHandle, MoveTemp(SharedValues), FMassNavigationRelevantFragment(NavigationElementHandle), FMassNavigationEvaluatedTag{}); } })
```

<a id="sym-1457696"></a>

## UMassNavigationElementProcessor::Execute::__anonf9f899550302

Source/Runtime/Mass/MassEngine/Private/AI/MassEngineNavigationProcessors.cpp, строка 180 · function

```
UMassNavigationElementProcessor::Execute::__anonf9f899550302(FMassExecutionContext& Context)
```

Лямбда AST · строки 180–205

```
179 Захват лямбды — [EntityManagerOwner, ParametersSharedFragment]
181 Объявляет — const TConstArrayView<FTransformFragment> TransformFragments = Context.GetFragmentView<FTransformFragment>();
182 Объявляет — const FMassStaticMeshFragment& MeshFragment = Context.GetConstSharedFragment<FMassStaticMeshFragment>();
183 Объявляет — const FMassPhysicsCollisionSettingsFragment& CollisionSettingsFragment = Context.GetConstSharedFragment<FMassPhysicsCollisionSettingsFragment>();
185 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
187   Объявляет — const FMassEntityHandle EntityHandle = Context.GetEntity(EntityIt);
190   Если (!IsNavigationRelevant(CollisionSettingsFragment, MeshFragment, TransformFragments[EntityIt]))
192     Вызывает Context.Defer().AddTag<FMassNavigationEvaluatedTag>(EntityHandle)
194     Переходит к следующей итерации — continue;
197   Объявляет — FMassArchetypeSharedFragmentValues SharedValues;
198   Вызывает SharedValues.Add(ParametersSharedFragment)
200   Объявляет — FNavigationElement Element(*EntityManagerOwner, EntityHandle.AsNumber());
201   Вызывает ConfigureElement(EntityManagerOwner, Element, MeshFragment, TransformFragments[EntityIt], ParametersSharedFragment.Get<const FMassNavigationRelevantParameters>())
202   Объявляет — const FNavigationElementHandle NavigationElementHandle = FNavigationSystem::AddNavigationElement(EntityManagerOwner->GetWorld(), MoveTemp(Element));
203   Вызывает Context.Defer().AddFragmentInstancesWithSharedFragments(EntityHandle, MoveTemp(SharedValues), FMassNavigationRelevantFragment(NavigationElementHandle), FMassNavigationEvaluatedTag{})
```

<a id="sym-1457697"></a>

## UMassDirtyNavigationRelevantUpdateProcessor::UMassDirtyNavigationRelevantUpdateProcessor

Source/Runtime/Mass/MassEngine/Private/AI/MassEngineNavigationProcessors.cpp, строка 211 · function

```
UMassDirtyNavigationRelevantUpdateProcessor::UMassDirtyNavigationRelevantUpdateProcessor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 211–216

```
212 Инициализирует — : Super(ObjectInitializer)
214 Записывает в bRequiresGameThreadExecution значение true
215 Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::AllWorldModes)
```

<a id="sym-1457698"></a>

## UMassDirtyNavigationRelevantUpdateProcessor::InitializeInternal

Source/Runtime/Mass/MassEngine/Private/AI/MassEngineNavigationProcessors.cpp, строка 218 · function

```
void UMassDirtyNavigationRelevantUpdateProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 218–230

```
220 Вызывает Super::InitializeInternal(Owner, EntityManager)
222 Если (const UWorld* World = GetWorld())
224   Если (UMassSignalSubsystem* SignalSubsystem = World->GetSubsystem<UMassSignalSubsystem>())
226     Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::TransformChanged)
227     Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::MeshChanged)
```

<a id="sym-1457699"></a>

## UMassDirtyNavigationRelevantUpdateProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Private/AI/MassEngineNavigationProcessors.cpp, строка 232 · function

```
void UMassDirtyNavigationRelevantUpdateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 232–239

```
234 Вызывает EntityQuery.AddConstSharedRequirement<FMassPhysicsCollisionSettingsFragment>()
235 Вызывает EntityQuery.AddConstSharedRequirement<FMassStaticMeshFragment>()
236 Вызывает EntityQuery.AddConstSharedRequirement<FMassNavigationRelevantParameters>()
237 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
238 Вызывает EntityQuery.AddRequirement<FMassNavigationRelevantFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-1457700"></a>

## UMassDirtyNavigationRelevantUpdateProcessor::SignalEntities

Source/Runtime/Mass/MassEngine/Private/AI/MassEngineNavigationProcessors.cpp, строка 241 · function

```
void UMassDirtyNavigationRelevantUpdateProcessor::SignalEntities(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext,FMassSignalNameLookup & EntitySignals)
```

AST · строки 241–285

```
246 Объявляет — using namespace UE::NavigationRelevant;
248 Объявляет — const UObject* EntityManagerOwner = ExecutionContext.GetEntityManagerChecked().GetOwner();
249 Вызывает check(EntityManagerOwner)
251 Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, [EntityManagerOwner, World = GetWorld()](FMassExecutionContext& Context) { const TConstArrayView<FTransformFragment> TransformFragments = Context.GetFragmentView<FTransformFragment>(); const TArrayView<FMassNavigationRelevantFragment> NavigationRelevantFragments = Context.GetMutableFragmentView<FMassNavigationRelevantFragment>(); const FMassPhysicsCollisionSettingsFragment& CollisionSettingsFragment = Context.GetConstSharedFragment<FMassPhysicsCollisionSettingsFragment>(); const FMassStaticMeshFragment& MeshFragment = Context.GetConstSharedFragment<FMassStaticMeshFragment>(); const FMassNavigationRelevantParameters& NavigationRelevantParameters = Context.GetConstSharedFragment<FMassNavigationRelevantParameters>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const bool bWasRelevant = NavigationRelevantFragments[EntityIt].Handle.IsValid(); if (IsNavigationRelevant(CollisionSettingsFragment, MeshFragment, TransformFragments[EntityIt])) { FNavigationElement Element(*EntityManagerOwner, Context.GetEntity(EntityIt).AsNumber()); ConfigureElement(EntityManagerOwner, Element, MeshFragment, TransformFragments[EntityIt], NavigationRelevantParameters); if (bWasRelevant) { FNavigationSystem::UpdateNavigationElement(World, NavigationRelevantFragments[EntityIt].Handle, MoveTemp(Element)); } else { NavigationRelevantFragments[EntityIt].Handle = FNavigationSystem::AddNavigationElement(World, MoveTemp(Element)); } } else if (bWasRelevant) { FNavigationSystem::RemoveNavigationElement(World, NavigationRelevantFragments[EntityIt].Handle); } } })
```

<a id="sym-1457701"></a>

## UMassDirtyNavigationRelevantUpdateProcessor::SignalEntities::__anonf9f899550402

Source/Runtime/Mass/MassEngine/Private/AI/MassEngineNavigationProcessors.cpp, строка 253 · function

```
UMassDirtyNavigationRelevantUpdateProcessor::SignalEntities::__anonf9f899550402(FMassExecutionContext& Context)
```

Лямбда AST · строки 253–284

```
252 Захват лямбды — [EntityManagerOwner, World = GetWorld()]
254 Объявляет — const TConstArrayView<FTransformFragment> TransformFragments = Context.GetFragmentView<FTransformFragment>();
255 Объявляет — const TArrayView<FMassNavigationRelevantFragment> NavigationRelevantFragments = Context.GetMutableFragmentView<FMassNavigationRelevantFragment>();
257 Объявляет — const FMassPhysicsCollisionSettingsFragment& CollisionSettingsFragment = Context.GetConstSharedFragment<FMassPhysicsCollisionSettingsFragment>();
258 Объявляет — const FMassStaticMeshFragment& MeshFragment = Context.GetConstSharedFragment<FMassStaticMeshFragment>();
259 Объявляет — const FMassNavigationRelevantParameters& NavigationRelevantParameters = Context.GetConstSharedFragment<FMassNavigationRelevantParameters>();
261 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
263   Объявляет — const bool bWasRelevant = NavigationRelevantFragments[EntityIt].Handle.IsValid();
265   Если (IsNavigationRelevant(CollisionSettingsFragment, MeshFragment, TransformFragments[EntityIt]))
267     Объявляет — FNavigationElement Element(*EntityManagerOwner, Context.GetEntity(EntityIt).AsNumber());
268     Вызывает ConfigureElement(EntityManagerOwner, Element, MeshFragment, TransformFragments[EntityIt], NavigationRelevantParameters)
270     Если (bWasRelevant)
272       Вызывает FNavigationSystem::UpdateNavigationElement(World, NavigationRelevantFragments[EntityIt].Handle, MoveTemp(Element))
274     Иначе
276       Записывает в NavigationRelevantFragments[EntityIt].Handle значение FNavigationSystem::AddNavigationElement(World, MoveTemp(Element))
279   Иначе
279     Если (bWasRelevant)
281       Вызывает FNavigationSystem::RemoveNavigationElement(World, NavigationRelevantFragments[EntityIt].Handle)
```

<a id="sym-1457702"></a>

## UMassNavigationRelevantMassDeinitializer::UMassNavigationRelevantMassDeinitializer

Source/Runtime/Mass/MassEngine/Private/AI/MassEngineNavigationProcessors.cpp, строка 290 · function

```
UMassNavigationRelevantMassDeinitializer::UMassNavigationRelevantMassDeinitializer()
```

AST · строки 290–301

```
291 Инициализирует — : EntityQuery(*this) , NonRelevantEntityQuery(*this)
294 Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::AllWorldModes)
295 Вызывает ObservedTypes.Append({ FMassStaticMeshFragment::StaticStruct(), FTransformFragment::StaticStruct(), FMassPhysicsCollisionSettingsFragment::StaticStruct()})
299 Записывает в ObservedOperations значение EMassObservedOperationFlags::Remove
300 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-1457703"></a>

## UMassNavigationRelevantMassDeinitializer::ConfigureQueries

Source/Runtime/Mass/MassEngine/Private/AI/MassEngineNavigationProcessors.cpp, строка 303 · function

```
void UMassNavigationRelevantMassDeinitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 303–312

```
305 Вызывает EntityQuery.AddConstSharedRequirement<FMassStaticMeshFragment>(EMassFragmentPresence::All)
306 Вызывает EntityQuery.AddConstSharedRequirement<FMassPhysicsCollisionSettingsFragment>(EMassFragmentPresence::All)
307 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
308 Вызывает EntityQuery.AddRequirement<FMassNavigationRelevantFragment>(EMassFragmentAccess::ReadOnly)
310 Вызывает NonRelevantEntityQuery.AddTagRequirement<FMassNavigationEvaluatedTag>(EMassFragmentPresence::All)
311 Вызывает NonRelevantEntityQuery.AddRequirement<FMassNavigationRelevantFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::None)
```

<a id="sym-1457704"></a>

## UMassNavigationRelevantMassDeinitializer::Execute

Source/Runtime/Mass/MassEngine/Private/AI/MassEngineNavigationProcessors.cpp, строка 314 · function

```
void UMassNavigationRelevantMassDeinitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext)
```

AST · строки 314–337

```
316 Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, [World = GetWorld()](FMassExecutionContext& Context) { const TConstArrayView<FMassNavigationRelevantFragment> NavigationRelevantFragments = Context.GetFragmentView<FMassNavigationRelevantFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { if (NavigationRelevantFragments[EntityIt].Handle.IsValid()) { FNavigationSystem::RemoveNavigationElement(World, NavigationRelevantFragments[EntityIt].Handle); } } Context.Defer().RemoveElements<FMassNavigationRelevantFragment, FMassNavigationRelevantParameters, FMassNavigationEvaluatedTag>(Context.GetEntities()); })
332 Вызывает NonRelevantEntityQuery.ForEachEntityChunk(ExecutionContext, [](FMassExecutionContext& Context) { Context.Defer().RemoveElements<FMassNavigationEvaluatedTag>(Context.GetEntities()); })
```

<a id="sym-1457705"></a>

## UMassNavigationRelevantMassDeinitializer::Execute::__anonf9f899550502

Source/Runtime/Mass/MassEngine/Private/AI/MassEngineNavigationProcessors.cpp, строка 318 · function

```
UMassNavigationRelevantMassDeinitializer::Execute::__anonf9f899550502(FMassExecutionContext& Context)
```

Лямбда AST · строки 318–329

```
317 Захват лямбды — [World = GetWorld()]
319 Объявляет — const TConstArrayView<FMassNavigationRelevantFragment> NavigationRelevantFragments = Context.GetFragmentView<FMassNavigationRelevantFragment>();
320 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
322   Если (NavigationRelevantFragments[EntityIt].Handle.IsValid())
324     Вызывает FNavigationSystem::RemoveNavigationElement(World, NavigationRelevantFragments[EntityIt].Handle)
328 Вызывает Context.Defer().RemoveElements<FMassNavigationRelevantFragment, FMassNavigationRelevantParameters, FMassNavigationEvaluatedTag>(Context.GetEntities())
```

<a id="sym-1457706"></a>

## UMassNavigationRelevantMassDeinitializer::Execute::__anonf9f899550602

Source/Runtime/Mass/MassEngine/Private/AI/MassEngineNavigationProcessors.cpp, строка 334 · function

```
UMassNavigationRelevantMassDeinitializer::Execute::__anonf9f899550602(FMassExecutionContext& Context)
```

Лямбда AST · строки 334–336

```
333 Захват лямбды — []
335 Вызывает Context.Defer().RemoveElements<FMassNavigationEvaluatedTag>(Context.GetEntities())
```

<a id="sym-1457707"></a>

## FMassEngineModule::StartupModule

Source/Runtime/Mass/MassEngine/Private/MassEngineModule.cpp, строка 8 · prototype

```
void FMassEngineModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-1457708"></a>

## FMassEngineModule::ShutdownModule

Source/Runtime/Mass/MassEngine/Private/MassEngineModule.cpp, строка 9 · prototype

```
void FMassEngineModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457710)

<a id="sym-1457709"></a>

## IMPLEMENT_MODULE

Source/Runtime/Mass/MassEngine/Private/MassEngineModule.cpp, строка 12 · function

```
IMPLEMENT_MODULE(FMassEngineModule,MassEngine)
```

Границы Ctags · строки 12–17

```
15 Пустое тело функции.
```

<a id="sym-1457710"></a>

## FMassEngineModule::ShutdownModule

Source/Runtime/Mass/MassEngine/Private/MassEngineModule.cpp, строка 19 · function

```
void FMassEngineModule::ShutdownModule()
```

AST · строки 19–23

```
20 Пустое тело функции.
```

<a id="sym-1457711"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Mass/MassEngine/Private/MassEngineTypes.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogMassEngine)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1457712"></a>

## FMassDestroyRenderStateContext::FMassDestroyRenderStateContext

Source/Runtime/Mass/MassEngine/Private/Mesh/MassDestroyRenderStateContext.cpp, строка 8 · function

```
FMassDestroyRenderStateContext::FMassDestroyRenderStateContext(FSceneInterface * InScene)
```

AST · строки 8–11

```
9 Инициализирует — : Scene(InScene)
10 Пустое тело функции.
```

<a id="sym-1457713"></a>

## FMassDestroyRenderStateContext::~FMassDestroyRenderStateContext

Source/Runtime/Mass/MassEngine/Private/Mesh/MassDestroyRenderStateContext.cpp, строка 13 · function

```
FMassDestroyRenderStateContext::~FMassDestroyRenderStateContext()
```

Передаёт управление Process без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает Process()
```

<a id="sym-1457714"></a>

## FMassDestroyRenderStateContext::Process

Source/Runtime/Mass/MassEngine/Private/Mesh/MassDestroyRenderStateContext.cpp, строка 18 · function

```
void FMassDestroyRenderStateContext::Process()
```

AST · строки 18–42

```
20 Если (!PrimitiveSceneProxies.IsEmpty())
22   Вызывает checkf(Scene, TEXT("Nothing should have been queued up if the scene was not set"))
23   Вызывает Scene->BatchRemovePrimitives(MoveTemp(PrimitiveSceneProxies))
24   Вызывает PrimitiveSceneProxies.Reset()
26 Если (!DeferredDecalProxies.IsEmpty())
28   Вызывает checkf(Scene, TEXT("Nothing should have been queued up if the scene was not set"))
29   Объявляет — TArray<FDeferredDecalUpdateParams> BatchParams;
30   Вызывает BatchParams.Reserve(DeferredDecalProxies.Num())
31   Перебор — for (FDeferredDecalProxy* Proxy : DeferredDecalProxies)
33     Вызывает BatchParams.Add( { .DecalProxy = Proxy, .OperationType = FDeferredDecalUpdateParams::EOperationType::RemoveFromSceneAndDelete })
39   Вызывает Scene->BatchUpdateDecals(MoveTemp(BatchParams))
40   Вызывает DeferredDecalProxies.Reset()
```

<a id="sym-1457715"></a>

## FMassDestroyRenderStateContext::DestroyProxy

Source/Runtime/Mass/MassEngine/Private/Mesh/MassDestroyRenderStateContext.cpp, строка 44 · function

```
void FMassDestroyRenderStateContext::DestroyProxy(FMassDestroyRenderStateContext * InContext,FPrimitiveSceneProxy * InPrimitiveSceneProxy,FSceneInterface * InScene)
```

AST · строки 44–58

```
46 Вызывает check(InScene)
47 Вызывает check(InPrimitiveSceneProxy)
49 Если (InContext)
51   Вызывает checkf(InScene == InContext->Scene, TEXT("Expecting the scene to match the context one"))
52   Вызывает InContext->PrimitiveSceneProxies.Add(InPrimitiveSceneProxy)
54 Иначе
56   Вызывает InScene->BatchRemovePrimitives({ InPrimitiveSceneProxy })
```

<a id="sym-1457716"></a>

## FMassDestroyRenderStateContext::DestroyProxy

Source/Runtime/Mass/MassEngine/Private/Mesh/MassDestroyRenderStateContext.cpp, строка 60 · function

```
void FMassDestroyRenderStateContext::DestroyProxy(FMassDestroyRenderStateContext * InContext,FDeferredDecalProxy * InDeferredDecalProxy,FSceneInterface * InScene)
```

AST · строки 60–80

```
62 Вызывает check(InScene)
63 Вызывает check(InDeferredDecalProxy)
65 Если (InContext)
67   Вызывает checkf(InScene == InContext->Scene, TEXT("Expecting the scene to match the context one"))
68   Вызывает InContext->DeferredDecalProxies.Add(InDeferredDecalProxy)
70 Иначе
72   Объявляет — TArray<FDeferredDecalUpdateParams> BatchParams;
73   Вызывает BatchParams.Add( { .DecalProxy = InDeferredDecalProxy, .OperationType = FDeferredDecalUpdateParams::EOperationType::RemoveFromSceneAndDelete })
78   Вызывает InScene->BatchUpdateDecals(MoveTemp(BatchParams))
```

<a id="sym-1457717"></a>

## FMassDestroyRenderStateContext::FMassDestroyRenderStateContext

Source/Runtime/Mass/MassEngine/Private/Mesh/MassDestroyRenderStateContext.h, строка 17 · prototype

```
FMassDestroyRenderStateContext::FMassDestroyRenderStateContext(FSceneInterface * InScene)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457712)

<a id="sym-1457718"></a>

## FMassDestroyRenderStateContext::~FMassDestroyRenderStateContext

Source/Runtime/Mass/MassEngine/Private/Mesh/MassDestroyRenderStateContext.h, строка 18 · prototype

```
FMassDestroyRenderStateContext::~FMassDestroyRenderStateContext()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457713)

<a id="sym-1457719"></a>

## FMassDestroyRenderStateContext::IsInitialized

Source/Runtime/Mass/MassEngine/Private/Mesh/MassDestroyRenderStateContext.h, строка 20 · function

```
bool FMassDestroyRenderStateContext::IsInitialized() const
```

Результат определяет оператор != для левого операнда Scene и правого операнда nullptr.

AST · строки 20–23

```
22 Возвращает Scene != nullptr
```

<a id="sym-1457720"></a>

## FMassDestroyRenderStateContext::Initialize

Source/Runtime/Mass/MassEngine/Private/Mesh/MassDestroyRenderStateContext.h, строка 25 · function

```
void FMassDestroyRenderStateContext::Initialize(FSceneInterface * InScene)
```

AST · строки 25–29

```
27 Вызывает checkf(!IsInitialized(), TEXT("Context is already initialized"))
28 Записывает в Scene значение InScene
```

<a id="sym-1457721"></a>

## FMassDestroyRenderStateContext::Process

Source/Runtime/Mass/MassEngine/Private/Mesh/MassDestroyRenderStateContext.h, строка 31 · prototype

```
void FMassDestroyRenderStateContext::Process()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457714)

<a id="sym-1457722"></a>

## FMassDestroyRenderStateContext::DestroyProxy

Source/Runtime/Mass/MassEngine/Private/Mesh/MassDestroyRenderStateContext.h, строка 33 · prototype

```
void FMassDestroyRenderStateContext::DestroyProxy(FMassDestroyRenderStateContext * InContext,FPrimitiveSceneProxy * InPrimitiveSceneProxy,FSceneInterface * InScene)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457715)

<a id="sym-1457723"></a>

## FMassDestroyRenderStateContext::DestroyProxy

Source/Runtime/Mass/MassEngine/Private/Mesh/MassDestroyRenderStateContext.h, строка 34 · prototype

```
void FMassDestroyRenderStateContext::DestroyProxy(FMassDestroyRenderStateContext * InContext,FDeferredDecalProxy * InDeferredDecalProxy,FSceneInterface * InScene)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457716)

<a id="sym-1457724"></a>

## FMassStaticMeshFragment::FMassStaticMeshFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineMeshFragments.cpp, строка 14 · function

```
FMassStaticMeshFragment::FMassStaticMeshFragment(TNotNull<const UStaticMesh * > InMesh)
```

AST · строки 14–17

```
15 Инициализирует — : Mesh(InMesh)
16 Пустое тело функции.
```

<a id="sym-1457725"></a>

## FMassRenderStaticMeshFragment::FMassRenderStaticMeshFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineMeshFragments.cpp, строка 19 · function

```
FMassRenderStaticMeshFragment::FMassRenderStaticMeshFragment()
```

AST · строки 19–22

```
20 Инициализирует — : StaticMeshSceneProxyDesc(MakeShared<FStaticMeshSceneProxyDesc>())
21 Пустое тело функции.
```

<a id="sym-1457726"></a>

## FMassRenderStaticMeshFragment::FMassRenderStaticMeshFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineMeshFragments.cpp, строка 24 · function

```
FMassRenderStaticMeshFragment::FMassRenderStaticMeshFragment(const TSharedRef<FStaticMeshSceneProxyDesc> & InStaticMeshSceneProxyDesc)
```

AST · строки 24–27

```
25 Инициализирует — : StaticMeshSceneProxyDesc(InStaticMeshSceneProxyDesc)
26 Пустое тело функции.
```

<a id="sym-1457727"></a>

## FMassRenderStaticMeshFragment::GetStaticMesh

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineMeshFragments.cpp, строка 29 · function

```
UStaticMesh * FMassRenderStaticMeshFragment::GetStaticMesh()
```

Выбирает возвращаемое выражение по условию StaticMeshSceneProxyDesc. При истинном условии вычисляется StaticMeshSceneProxyDesc->StaticMesh, при ложном — nullptr.

AST · строки 29–32

```
31 Возвращает StaticMeshSceneProxyDesc ? StaticMeshSceneProxyDesc->StaticMesh : nullptr
```

<a id="sym-1457728"></a>

## FMassRenderStaticMeshFragment::GetStaticMesh

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineMeshFragments.cpp, строка 34 · function

```
const UStaticMesh * FMassRenderStaticMeshFragment::GetStaticMesh() const
```

Выбирает возвращаемое выражение по условию StaticMeshSceneProxyDesc. При истинном условии вычисляется StaticMeshSceneProxyDesc->StaticMesh, при ложном — nullptr.

AST · строки 34–37

```
36 Возвращает StaticMeshSceneProxyDesc ? StaticMeshSceneProxyDesc->StaticMesh : nullptr
```

<a id="sym-1457729"></a>

## IMPLEMENT_HIT_PROXY

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineMeshFragments.cpp, строка 43 · prototype

```
IMPLEMENT_HIT_PROXY(HTypeElementHandleHitProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

Комментарий исходника

```
----------------------------------------------------------------------//
HTypeElementHandleHitProxy
----------------------------------------------------------------------//
```

<a id="sym-1457730"></a>

## HTypeElementHandleHitProxy::GetMouseCursor

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineMeshFragments.cpp, строка 45 · function

```
EMouseCursor::Type HTypeElementHandleHitProxy::GetMouseCursor()
```

AST · строки 45–48

```
47 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-1457731"></a>

## FMassRenderISMFragment::FMassRenderISMFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineMeshFragments.cpp, строка 54 · function

```
FMassRenderISMFragment::FMassRenderISMFragment()
```

AST · строки 54–57

```
55 Инициализирует — : InstancedStaticMeshSceneProxyDesc(MakeShared<FInstancedStaticMeshSceneProxyDesc>())
56 Пустое тело функции.
```

<a id="sym-1457732"></a>

## FMassRenderISMFragment::FMassRenderISMFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineMeshFragments.cpp, строка 59 · function

```
FMassRenderISMFragment::FMassRenderISMFragment(const TSharedRef<FInstancedStaticMeshSceneProxyDesc> & InInstancedStaticMeshSceneProxyDesc)
```

AST · строки 59–62

```
60 Инициализирует — : InstancedStaticMeshSceneProxyDesc(InInstancedStaticMeshSceneProxyDesc)
61 Пустое тело функции.
```

<a id="sym-1457733"></a>

## FMassRenderISMFragment::GetStaticMesh

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineMeshFragments.cpp, строка 64 · function

```
UStaticMesh * FMassRenderISMFragment::GetStaticMesh()
```

Выбирает возвращаемое выражение по условию InstancedStaticMeshSceneProxyDesc. При истинном условии вычисляется InstancedStaticMeshSceneProxyDesc->StaticMesh, при ложном — nullptr.

AST · строки 64–67

```
66 Возвращает InstancedStaticMeshSceneProxyDesc ? InstancedStaticMeshSceneProxyDesc->StaticMesh : nullptr
```

<a id="sym-1457734"></a>

## FMassRenderISMFragment::GetStaticMesh

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineMeshFragments.cpp, строка 69 · function

```
const UStaticMesh * FMassRenderISMFragment::GetStaticMesh() const
```

Выбирает возвращаемое выражение по условию InstancedStaticMeshSceneProxyDesc. При истинном условии вычисляется InstancedStaticMeshSceneProxyDesc->StaticMesh, при ложном — nullptr.

AST · строки 69–72

```
71 Возвращает InstancedStaticMeshSceneProxyDesc ? InstancedStaticMeshSceneProxyDesc->StaticMesh : nullptr
```

<a id="sym-1457735"></a>

## UE::MassEngine::Mesh::InitializePrimitiveFragmentsFromComponent

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineMeshUtils.cpp, строка 11 · function

```
void UE::MassEngine::Mesh::InitializePrimitiveFragmentsFromComponent(TNotNull<const UActorComponent * > Component,FTransformFragment & TransformFragment,FMassRenderPrimitiveFragment & RenderPrimitiveFragment)
```

AST · строки 11–21

```
14 Объявляет — const UPrimitiveComponent* PrimitiveComponent = CastChecked<UPrimitiveComponent>(Component);
15 Вызывает TransformFragment.SetTransform(PrimitiveComponent->GetComponentToWorld())
16 Записывает в RenderPrimitiveFragment.bIsVisible значение PrimitiveComponent->IsVisible()
17 Записывает в RenderPrimitiveFragment.bRasterizeAsFilledConvexVolume значение PrimitiveComponent->bRasterizeAsFilledConvexVolume
18 Записывает в RenderPrimitiveFragment.CustomPrimitiveData значение PrimitiveComponent->GetCustomPrimitiveData()
19 Записывает в RenderPrimitiveFragment.DetailMode значение PrimitiveComponent->DetailMode
20 Записывает в RenderPrimitiveFragment.RuntimeVirtualTextures значение PrimitiveComponent->GetRuntimeVirtualTextures()
```

<a id="sym-1457736"></a>

## UE::MassEngine::Mesh::InitializeStaticMeshFragmentsFromComponent

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineMeshUtils.cpp, строка 23 · function

```
void UE::MassEngine::Mesh::InitializeStaticMeshFragmentsFromComponent(TNotNull<const UActorComponent * > Component,FTransformFragment & TransformFragment,FMassRenderPrimitiveFragment & RenderPrimitiveFragment,FMassRenderStaticMeshFragment & RenderStaticMeshFragment)
```

AST · строки 23–37

```
25 Вызывает InitializePrimitiveFragmentsFromComponent(Component, TransformFragment, RenderPrimitiveFragment)
27 Объявляет — const UStaticMeshComponent* StaticMeshComponent = CastChecked<const UStaticMeshComponent>(Component);
29 Вызывает checkf(RenderStaticMeshFragment.StaticMeshSceneProxyDesc.IsValid(), TEXT("Expecting a valid scene proxy desc"))
30 Вызывает RenderStaticMeshFragment.StaticMeshSceneProxyDesc->InitializeFromStaticMeshComponent(StaticMeshComponent)
32 Объявляет — UStaticMesh* StaticMesh = RenderStaticMeshFragment.StaticMeshSceneProxyDesc->StaticMesh;
33 Вызывает checkf(StaticMesh, TEXT("Expecting a valid static mesh at this point"))
35 Записывает в RenderPrimitiveFragment.LocalBounds значение StaticMesh->GetBounds()
36 Записывает в RenderPrimitiveFragment.WorldBounds значение RenderPrimitiveFragment.LocalBounds.TransformBy(TransformFragment.GetTransform())
```

<a id="sym-1457737"></a>

## UE::MassEngine::Mesh::CalculateInstancedStaticMeshBounds

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineMeshUtils.cpp, строка 39 · function

```
FBoxSphereBounds UE::MassEngine::Mesh::CalculateInstancedStaticMeshBounds(const FTransformFragment & TransformFragment,const FMassRenderISMFragment & RenderISMFragment,const EBoundsType BoundsType)
```

AST · строки 39–67

```
41 Объявляет — UStaticMesh* StaticMesh = RenderISMFragment.InstancedStaticMeshSceneProxyDesc ? RenderISMFragment.InstancedStaticMeshSceneProxyDesc->StaticMesh : nullptr;
42 Вызывает checkf(StaticMesh, TEXT("Expecting a valid static mesh at this point"))
44 Если (RenderISMFragment.PerInstanceSMData.Num() > 0)
46   Объявляет — const bool bWorldSpace = (BoundsType != EBoundsType::LocalBounds);
47   Объявляет — const FBox InstanceBounds = (BoundsType == EBoundsType::NavigationBounds) ? FInstancedStaticMeshComponentHelper::GetInstanceNavigationBounds(RenderISMFragment) : StaticMesh->GetBounds().GetBox();
48   Объявляет — const FMatrix ComponentTransformMatrix = TransformFragment.GetTransform().ToMatrixWithScale();
49   Если (InstanceBounds.IsValid)
51     Объявляет — FBoxSphereBounds::Builder BoundsBuilder;
52     Перебор — for (const FInstancedStaticMeshInstanceData& InstanceSMData : RenderISMFragment.PerInstanceSMData)
54       Если (bWorldSpace)
56         Обновляет BoundsBuilder операцией += с InstanceBounds.TransformBy(InstanceSMData.Transform * ComponentTransformMatrix)
58       Иначе
60         Обновляет BoundsBuilder операцией += с InstanceBounds.TransformBy(InstanceSMData.Transform)
63     Возвращает BoundsBuilder
66 Возвращает FBoxSphereBounds(FVector::ZeroVector, FVector::ZeroVector, 0.f)
```

<a id="sym-1457738"></a>

## UE::MassEngine::Mesh::InitializeISMFragmentsFromComponent

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineMeshUtils.cpp, строка 69 · function

```
void UE::MassEngine::Mesh::InitializeISMFragmentsFromComponent(TNotNull<const UActorComponent * > Component,FTransformFragment & TransformFragment,FMassRenderPrimitiveFragment & RenderPrimitiveFragment,FMassRenderISMFragment & RenderISMFragment)
```

AST · строки 69–92

```
71 Вызывает InitializePrimitiveFragmentsFromComponent(Component, TransformFragment, RenderPrimitiveFragment)
73 Объявляет — const UInstancedStaticMeshComponent* ISMComponent = CastChecked<const UInstancedStaticMeshComponent>(Component);
75 Вызывает checkf(RenderISMFragment.InstancedStaticMeshSceneProxyDesc.IsValid(), TEXT("Expecting a valid scene proxy desc"))
76 Вызывает RenderISMFragment.InstancedStaticMeshSceneProxyDesc->InitializeFromStaticMeshComponent(ISMComponent)
78 Записывает в RenderISMFragment.InstancedStaticMeshSceneProxyDesc->bCollisionEnabled значение !!RenderISMFragment.InstancedStaticMeshSceneProxyDesc->bCollisionEnabled && !ISMComponent->bDisableCollision
79 Записывает в RenderISMFragment.AdditionalRandomSeeds значение ISMComponent->AdditionalRandomSeeds
81 Вызывает RenderISMFragment.PerInstanceSMData.Reset()
82 Вызывает RenderISMFragment.PerInstanceSMData.Reserve(ISMComponent->PerInstanceSMData.Num())
83 Перебор — for (const FInstancedStaticMeshInstanceData& Data : ISMComponent->PerInstanceSMData)
85   Вызывает RenderISMFragment.PerInstanceSMData.Add(Data)
87 Записывает в RenderISMFragment.PerInstanceSMCustomData значение ISMComponent->PerInstanceSMCustomData
88 Записывает в RenderISMFragment.InstancingRandomSeed значение ISMComponent->InstancingRandomSeed
90 Записывает в RenderPrimitiveFragment.LocalBounds значение CalculateInstancedStaticMeshBounds(TransformFragment, RenderISMFragment, EBoundsType::LocalBounds)
91 Записывает в RenderPrimitiveFragment.WorldBounds значение CalculateInstancedStaticMeshBounds(TransformFragment, RenderISMFragment, EBoundsType::WorldBounds)
```

<a id="sym-1457739"></a>

## UE::MassEngine::Mesh::InitializePrimitiveSceneProxyDescFromEditorFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineMeshUtils.cpp, строка 96 · function

```
void UE::MassEngine::Mesh::InitializePrimitiveSceneProxyDescFromEditorFragment(const FMassEditorVisualizationMeshFragment & EditorMeshFragment,FPrimitiveSceneProxyDesc & PrimitiveSceneProxyDesc)
```

AST · строки 96–105

```
98 Записывает в PrimitiveSceneProxyDesc.bShouldRenderSelected значение EditorMeshFragment.bShouldRenderSelected
99 Записывает в PrimitiveSceneProxyDesc.bSelected значение EditorMeshFragment.bShouldRenderSelected
100 Записывает в PrimitiveSceneProxyDesc.bIndividuallySelected значение false
101 Записывает в PrimitiveSceneProxyDesc.bIsHiddenEd значение EditorMeshFragment.bHiddenInEditor
102 Записывает в PrimitiveSceneProxyDesc.bIsVisibleEditor значение !EditorMeshFragment.bHiddenInEditor
103 Записывает в PrimitiveSceneProxyDesc.bLevelInstanceEditingState значение EditorMeshFragment.bLevelInstanceEditingState
```

<a id="sym-1457740"></a>

## UE::MassEngine::Mesh::InitializeStaticMeshSceneProxyDescFromFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineMeshUtils.cpp, строка 108 · function

```
void UE::MassEngine::Mesh::InitializeStaticMeshSceneProxyDescFromFragment(const FMassStaticMeshFragment & StaticMeshFragment,const FMassVisualizationMeshFragment & MeshFragment,const FTransformFragment & TransformFragment,FStaticMeshSceneProxyDesc & StaticMeshSceneProxyDesc)
```

AST · строки 108–142

```
110 Записывает в StaticMeshSceneProxyDesc.StaticMesh значение const_cast<UStaticMesh*>(StaticMeshFragment.Mesh.Get())
114 Если (FStaticMeshRenderData* RenderData = StaticMeshSceneProxyDesc.StaticMesh ? StaticMeshSceneProxyDesc.StaticMesh->GetRenderData() : nullptr)
116   Записывает в StaticMeshSceneProxyDesc.NaniteResources значение RenderData->NaniteResourcesPtr.Get()
118 Ветка препроцессора — #if WITH_EDITOR
119   Записывает в StaticMeshSceneProxyDesc.TextureStreamingTransformScale значение TransformFragment.GetTransform().GetMaximumAxisScale()
124 Записывает в StaticMeshSceneProxyDesc.TranslucencySortPriority значение MeshFragment.TranslucencySortPriority
125 Записывает в StaticMeshSceneProxyDesc.CastShadow значение MeshFragment.CastShadow
126 Записывает в StaticMeshSceneProxyDesc.bCastShadowAsTwoSided значение MeshFragment.CastShadowAsTwoSided
127 Записывает в StaticMeshSceneProxyDesc.bCastHiddenShadow значение MeshFragment.CastHiddenShadow
128 Записывает в StaticMeshSceneProxyDesc.bCastFarShadow значение MeshFragment.CastFarShadow
129 Записывает в StaticMeshSceneProxyDesc.bCastInsetShadow значение MeshFragment.CastInsetShadow
130 Записывает в StaticMeshSceneProxyDesc.bCastContactShadow значение MeshFragment.CastContactShadow
131 Записывает в StaticMeshSceneProxyDesc.bAffectDynamicIndirectLighting значение MeshFragment.AffectDynamicIndirectLighting
132 Записывает в StaticMeshSceneProxyDesc.bAffectIndirectLightingWhileHidden значение MeshFragment.AffectIndirectLightingWhileHidden
133 Записывает в StaticMeshSceneProxyDesc.bReceivesDecals значение MeshFragment.ReceivesDecals
134 Записывает в StaticMeshSceneProxyDesc.bRenderCustomDepth значение MeshFragment.RenderCustomDepth
135 Записывает в StaticMeshSceneProxyDesc.CustomDepthStencilValue значение (int32)MeshFragment.CustomDepthStencilValue
136 Записывает в StaticMeshSceneProxyDesc.LightingChannels значение MeshFragment.LightingChannels
138 Если (MeshFragment.NeverDistanceCull)
140   Записывает в StaticMeshSceneProxyDesc.CachedMaxDrawDistance значение 0.0f
```

<a id="sym-1457741"></a>

## UE::MassEngine::Mesh::InitializeInstanceStaticMeshSceneProxyDescFromFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineMeshUtils.cpp, строка 144 · function

```
void UE::MassEngine::Mesh::InitializeInstanceStaticMeshSceneProxyDescFromFragment(const FMassStaticMeshFragment & StaticMeshFragment,const FMassVisualizationMeshFragment & MeshFragment,const FTransformFragment & TransformFragment,FInstancedStaticMeshSceneProxyDesc & ISMSceneProxyDesc)
```

Передаёт управление InitializeStaticMeshSceneProxyDescFromFragment с аргументами StaticMeshFragment, MeshFragment, TransformFragment, ISMSceneProxyDesc. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает InitializeStaticMeshSceneProxyDescFromFragment(StaticMeshFragment, MeshFragment, TransformFragment, ISMSceneProxyDesc)
```

<a id="sym-1457742"></a>

## UMassInstantiateStaticMeshAndCreateISMRenderStateProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderISMProcessors.cpp, строка 23 · function

```
void UMassInstantiateStaticMeshAndCreateISMRenderStateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 23–57

```
25 Вызывает Super::ConfigureQueries(EntityManager)
26 Вызывает EntityQuery.AddRequirement<FMassTypeElementFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
27 Вызывает EntityQuery.AddTagRequirement<FMassRenderISMCandidateTag>(EMassFragmentPresence::All)
28 Вызывает EntityQuery.AddConstSharedRequirement<FMassRenderISMLinkFragment>(EMassFragmentPresence::None)
29 Вызывает EntityQuery.AddRequirement<FMassRenderISMInstanceFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::None)
30 Вызывает EntityQuery.AddConstSharedRequirement<FMassISMGroupingFragment>(EMassFragmentPresence::Optional)
32 Вызывает ISMEntityComposition.Add<FTransformFragment>()
33 Вызывает ISMEntityComposition.Add<FMassVisualizationMeshFragment>()
34 Вызывает ISMEntityComposition.Add<FMassRenderStateFragment>()
35 Вызывает ISMEntityComposition.Add<FMassRenderPrimitiveFragment>()
36 Вызывает ISMEntityComposition.Add<FMassRenderISMFragment>()
37 Записывает в ISMEntityArchetype значение EntityManager->CreateArchetype(ISMEntityComposition, FMassArchetypeCreationParams{"RenderISM"})
38 Вызывает ProcessorEntityCreationRequirements.AddCreatedArchetype(ISMEntityComposition)
40 Записывает в ISMEntityCompositionWithMaterialOverrides значение ISMEntityComposition
41 Вызывает ISMEntityCompositionWithMaterialOverrides.Add<FMassOverrideMaterialsFragment>()
42 Записывает в ISMEntityArchetypeWithMaterialOverrides значение EntityManager->CreateArchetype(ISMEntityCompositionWithMaterialOverrides, FMassArchetypeCreationParams{"RenderISMwMaterialOverrides"})
43 Вызывает ProcessorEntityCreationRequirements.AddCreatedArchetype(ISMEntityCompositionWithMaterialOverrides)
45 Ветка препроцессора — #if WITH_EDITOR
46   Записывает в ISMEntityCompositionWithEditorMesh значение ISMEntityComposition
47   Вызывает ISMEntityCompositionWithEditorMesh.Add<FMassEditorVisualizationMeshFragment>()
48   Записывает в ISMEntityArchetypeWithEditorMesh значение EntityManager->CreateArchetype(ISMEntityCompositionWithEditorMesh, FMassArchetypeCreationParams{"RenderISMwEditorMesh"})
49   Вызывает ProcessorEntityCreationRequirements.AddCreatedArchetype(ISMEntityCompositionWithEditorMesh)
51   Записывает в ISMEntityCompositionWithMaterialOverridesAndEditorMesh значение ISMEntityCompositionWithMaterialOverrides
52   Вызывает ISMEntityCompositionWithMaterialOverridesAndEditorMesh.Add<FMassEditorVisualizationMeshFragment>()
53   Записывает в ISMEntityArchetypeWithMaterialOverridesAndEditorMesh значение EntityManager->CreateArchetype(ISMEntityCompositionWithMaterialOverridesAndEditorMesh, FMassArchetypeCreationParams{"RenderISMwMaterialOverridesAndEditorMesh"})
54   Вызывает ProcessorEntityCreationRequirements.AddCreatedArchetype(ISMEntityCompositionWithMaterialOverridesAndEditorMesh)
```

<a id="sym-1457743"></a>

## UMassInstantiateStaticMeshAndCreateISMRenderStateProcessor::Execute

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderISMProcessors.cpp, строка 59 · function

```
void UMassInstantiateStaticMeshAndCreateISMRenderStateProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext)
```

AST с фрагментами · строки 59–282

```
61 Операция — struct FISMEntityInfo { uint32 SourceSharedFragmentHash = 0; const FMassStaticMeshFragment& StaticMeshFragment; const FMassVisualizationMeshFragment& MeshFragment; uint32 InstanceCount = 0; uint32 CurrentInstance = 0; }
69 Операция — struct FISMEntityBatch { const FMassOverrideMaterialsFragment* OverrideMaterialsFragment = nullptr; const FMassEditorVisualizationMeshFragment* EditorMeshFragment = nullptr; TArray<FISMEntityInfo> EntitiesInfo; TArray<FMassEntityHandle> CreatedEntities; }
77 Объявляет — TArray<FISMEntityBatch> ISMEntityBatches;
79 Объявляет — auto RetrieveISMEntityInfo = [&ISMEntityBatches]( const FMassStaticMeshFragment& StaticMeshFragment, const FMassVisualizationMeshFragment& MeshFragment, const FMassOverrideMaterialsFragment* OverrideMaterialsFragment, const FMassEditorVisualizationMeshFragment* EditorMeshFragment, const FMassISMGroupingFragment* ISMGrouping, bool bCreateIfNotFound, FMassEntityHandle* ISMEntityHandle = nullptr) -> FISMEntityInfo* { FISMEntityBatch* Batch = ISMEntityBatches.FindByPredicate( [OverrideMaterialsFragment, EditorMeshFragment](const FISMEntityBatch& Batch) { return Batch.OverrideMaterialsFragment == OverrideMaterialsFragment && Batch.EditorMeshFragment == EditorMeshFragment; }); if (!Batch) { if (!bCreateIfNotFound) { return nullptr; } Batch = &ISMEntityBatches.Emplace_GetRef(OverrideMaterialsFragment, EditorMeshFragment); } // Build the source shared fragment hash. // Include ISM grouping ID when present so entities with different group scoping // (e.g., per-cell) get separate ISM entities even with the same mesh/vis flags. FHashBuilder SourceSharedFragmentsHash; SourceSharedFragmentsHash << &StaticMeshFragment << &MeshFragment; if (ISMGrouping) { SourceSharedFragmentsHash << ISMGrouping->GroupId; } // Find if the ISM entity already exist, if not add it FISMEntityInfo* ISMEntity; int32 Index = Batch->EntitiesInfo.IndexOfByPredicate([Hash = SourceSharedFragmentsHash.GetHash()](const FISMEntityInfo& ISMEntityInfo) { return ISMEntityInfo.SourceSharedFragmentHash == Hash; }); if (Index == INDEX_NONE) { if (!bCreateIfNotFound) { return nullptr; } Index = Batch->EntitiesInfo.Num(); ISMEntity = &Batch->EntitiesInfo.Emplace_GetRef(SourceSharedFragmentsHash.GetHash(), StaticMeshFragment, MeshFragment); } else { ISMEntity = &Batch->EntitiesInfo[Index]; } if (ISMEntityHandle) { checkf(Index < Batch->CreatedEntities.Num(), TEXT("Expecting all the entities to be created at this point")); *ISMEntityHandle = Batch->CreatedEntities[Index]; } return ISMEntity; };
140 Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, [&RetrieveISMEntityInfo](FMassExecutionContext& Context) { const FMassStaticMeshFragment& StaticMeshFragment = Context.GetConstSharedFragment<FMassStaticMeshFragment>(); const FMassVisualizationMeshFragment& MeshFragment = Context.GetConstSharedFragment<FMassVisualizationMeshFragment>(); const FMassOverrideMaterialsFragment* OverrideMaterialsFragment = Context.GetConstSharedFragmentPtr<FMassOverrideMaterialsFragment>(); #if WITH_EDITOR const FMassEditorVisualizationMeshFragment* EditorMeshFragment = Context.GetConstSharedFragmentPtr<FMassEditorVisualizationMeshFragment>(); #else const FMassEditorVisualizationMeshFragment* EditorMeshFragment = nullptr; #endif // WITH_EDITOR // Find the batch matching the shared fragment const FMassISMGroupingFragment* ISMGrouping = Context.GetConstSharedFragmentPtr<FMassISMGroupingFragment>(); FISMEntityInfo* ISMEntityInfo = RetrieveISMEntityInfo(StaticMeshFragment, MeshFragment, OverrideMaterialsFragment, EditorMeshFragment, ISMGrouping, /*bCreateIfNotFound*/true); checkf(ISMEntityInfo, TEXT("Expecting the ISM to be created")); ISMEntityInfo->InstanceCount += Context.GetNumEntities(); })
161 Перебор — for (FISMEntityBatch& Batch : ISMEntityBatches)
163   Объявляет — FMassArchetypeHandle ArchetypeHandle;
164   Объявляет — FMassArchetypeSharedFragmentValues SharedFragmentValues;
165   Если (!Batch.OverrideMaterialsFragment && !Batch.EditorMeshFragment)
167     Записывает в ArchetypeHandle значение ISMEntityArchetype
169   Иначе
169     Если (Batch.OverrideMaterialsFragment && !Batch.EditorMeshFragment)
171       Вызывает SharedFragmentValues.Add(FConstSharedStruct::Make(*Batch.OverrideMaterialsFragment))
172       Записывает в ArchetypeHandle значение ISMEntityArchetypeWithMaterialOverrides
174   Ветка препроцессора — #if WITH_EDITOR
175     Объявляет — else if (!Batch.OverrideMaterialsFragment && Batch.EditorMeshFragment)
177     Вызывает SharedFragmentValues.Add(FConstSharedStruct::Make(*Batch.EditorMeshFragment))
178     Записывает в ArchetypeHandle значение ISMEntityArchetypeWithEditorMesh
180     Объявляет — else if (Batch.OverrideMaterialsFragment && Batch.EditorMeshFragment)
182     Вызывает SharedFragmentValues.Add(FConstSharedStruct::Make(*Batch.OverrideMaterialsFragment))
183     Вызывает SharedFragmentValues.Add(FConstSharedStruct::Make(*Batch.EditorMeshFragment))
184     Записывает в ArchetypeHandle значение ISMEntityArchetypeWithMaterialOverridesAndEditorMesh
188   Перебор — for (const FISMEntityInfo& EntityInfo : Batch.EntitiesInfo)
190     Объявляет — FMassArchetypeSharedFragmentValues EntitySharedFragmentValues(SharedFragmentValues);
191     Вызывает EntitySharedFragmentValues.Add(FConstSharedStruct::Make(EntityInfo.MeshFragment))
192     Вызывает EntitySharedFragmentValues.Sort()
193     Вызывает Batch.CreatedEntities.Add(ExecutionContext.CreateEntity(ArchetypeHandle, EntitySharedFragmentValues))
199 Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, [&EntityManager, &RetrieveISMEntityInfo](FMassExecutionContext& Context) { const FMassStaticMeshFragment& StaticMeshFragment = Context.GetConstSharedFragment<FMassStaticMeshFragment>(); const FMassVisualizationMeshFragment& MeshFragment = Context.GetConstSharedFragment<FMassVisualizationMeshFragment>(); const FMassOverrideMaterialsFragment* OverrideMaterialsFragment = Context.GetConstSharedFragmentPtr<FMassOverrideMaterialsFragment>(); const TConstArrayView<FTransformFragment> TransformFragments = Context.GetFragmentView<FTransformFragment>(); const TConstArrayView<FMassTypeElementFragment> TypeElementFragments = Context.GetFragmentView<FMassTypeElementFragment>(); #if WITH_EDITOR const FMassEditorVisualizationMeshFragment* EditorMeshFragment = Context.GetConstSharedFragmentPtr<FMassEditorVisualizationMeshFragment>(); #else const FMassEditorVisualizationMeshFragment* EditorMeshFragment = nullptr; #endif // WITH_EDITOR FMassEntityHandle ISMEntityHandle; const FMassISMGroupingFragment* ISMGrouping = Context.GetConstSharedFragmentPtr<FMassISMGroupingFragment>(); FISMEntityInfo* ISMEntityInfo = RetrieveISMEntityInfo(StaticMeshFragment, MeshFragment, OverrideMaterialsFragment, EditorMeshFragment, ISMGrouping, /*bCreateIfNotFound*/false, &ISMEntityHandle); checkf(ISMEntityInfo, TEXT("Expecting the ISM to be created")); FMassEntityView ISMEntityView(EntityManager, ISMEntityHandle); FMassRenderISMLinkFragment LinkedISMEntityFragmentValues; LinkedISMEntityFragmentValues.LinkedEntityHandle = ISMEntityHandle; const FConstSharedStruct LinkedISMEntityFragment = EntityManager.GetOrCreateConstSharedFragment(LinkedISMEntityFragmentValues); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassRenderISMFragment& ISMDescFragment = ISMEntityView.GetFragmentData<FMassRenderISMFragment>(); if (ISMDescFragment.PerInstanceSMData.Num() == 0) { ISMDescFragment.PerInstanceSMData.Reset(); ISMDescFragment.PerInstanceSMData.Reserve(ISMEntityInfo->InstanceCount); #if WITH_EDITOR ISMDescFragment.PerInstanceHitProxy.Reset(); ISMDescFragment.PerInstanceHitProxy.Reserve(ISMEntityInfo->InstanceCount); #endif // WITH_EDITOR } FMassRenderISMInstanceFragment ISMInfoFragment; ISMInfoFragment.InstanceIndex = ISMDescFragment.PerInstanceSMData.Add(TransformFragments[*EntityIt].GetTransform().ToMatrixWithScale()); #if WITH_EDITOR ISMInfoFragment.HitProxyIndex = ISMDescFragment.PerInstanceHitProxy.Add(new HTypeElementHandleHitProxy(TypeElementFragments.Num()? TypeElementFragments[*EntityIt].TypeElementHandle : FTypedElementHandle{})); #endif // WITH_EDITOR const FMassEntityHandle EntityHandle = Context.GetEntity(*EntityIt); FMassArchetypeSharedFragmentValues SharedValues; SharedValues.Add(LinkedISMEntityFragment); Context.Defer().AddFragmentInstancesWithSharedFragments(EntityHandle, MoveTemp(SharedValues), MoveTemp(ISMInfoFragment)); ISMEntityInfo->CurrentInstance++; } })
252 Перебор — for (const FISMEntityBatch& Batch : ISMEntityBatches)
254   Цикл — for (int32 i = 0; i < Batch.EntitiesInfo.Num(); ++i)
256     Объявляет — const FISMEntityInfo& ISMInfo = Batch.EntitiesInfo[i];
257     Объявляет — const FMassEntityHandle ISMEntityHandle = Batch.CreatedEntities[i];
258     Объявляет — const FMassEntityView ISMEntityView(EntityManager, ISMEntityHandle);
260     Объявляет — FTransformFragment& TransformFragment = ISMEntityView.GetFragmentData<FTransformFragment>();
261     Объявляет — FMassRenderPrimitiveFragment& RenderPrimitiveFragment = ISMEntityView.GetFragmentData<FMassRenderPrimitiveFragment>();
262     Объявляет — FMassRenderISMFragment& ISMDescFragment = ISMEntityView.GetFragmentData<FMassRenderISMFragment>();
263     Объявляет — FMassRenderStateFragment& RenderStateFragment = ISMEntityView.GetFragmentData<FMassRenderStateFragment>();
266     Вызывает checkf(ISMDescFragment.InstancedStaticMeshSceneProxyDesc, TEXT("Expecting a valid proxy desc"))
267     Вызывает UE::MassEngine::Mesh::InitializeInstanceStaticMeshSceneProxyDescFromFragment(ISMInfo.StaticMeshFragment, ISMInfo.MeshFragment, TransformFragment, *ISMDescFragment.InstancedStaticMeshSceneProxyDesc)
268     Ветка препроцессора — #if WITH_EDITOR
269       Если (Batch.EditorMeshFragment)
271         Вызывает UE::MassEngine::Mesh::InitializePrimitiveSceneProxyDescFromEditorFragment(*Batch.EditorMeshFragment, *ISMDescFragment.InstancedStaticMeshSceneProxyDesc)
275     Записывает в RenderPrimitiveFragment.bIsVisible значение true
276     Записывает в RenderPrimitiveFragment.LocalBounds значение UE::MassEngine::Mesh::CalculateInstancedStaticMeshBounds(TransformFragment, ISMDescFragment, UE::MassEngine::Mesh::EBoundsType::LocalBounds)
277     Записывает в RenderPrimitiveFragment.WorldBounds значение UE::MassEngine::Mesh::CalculateInstancedStaticMeshBounds(TransformFragment, ISMDescFragment, UE::MassEngine::Mesh::EBoundsType::WorldBounds)
279     Вызывает RenderStateFragment.CreateRenderStateHelper<FMassISMRenderStateHelper>(ISMEntityHandle, &EntityManager, RenderPrimitiveFragment, Batch.OverrideMaterialsFragment, ISMDescFragment)
```

<a id="sym-1457744"></a>

## UMassInstantiateStaticMeshAndCreateISMRenderStateProcessor::Execute::__anonb5a7c3d10102

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderISMProcessors.cpp, строка 87 · function

```
FISMEntityInfo * UMassInstantiateStaticMeshAndCreateISMRenderStateProcessor::Execute::__anonb5a7c3d10102( const FMassStaticMeshFragment& StaticMeshFragment, const FMassVisualizationMeshFragment& MeshFragment, const FMassOverrideMaterialsFragment* OverrideMaterialsFragment, const FMassEditorVisualizationMeshFragment* EditorMeshFragment, const FMassISMGroupingFragment* ISMGrouping, bool bCreateIfNotFound, FMassEntityHandle* ISMEntityHandle = nullptr)
```

Лямбда AST · строки 87–136

```
79 Захват лямбды — [&ISMEntityBatches]
88 Объявляет — FISMEntityBatch* Batch = ISMEntityBatches.FindByPredicate( [OverrideMaterialsFragment, EditorMeshFragment](const FISMEntityBatch& Batch) { return Batch.OverrideMaterialsFragment == OverrideMaterialsFragment && Batch.EditorMeshFragment == EditorMeshFragment; });
94 Если (!Batch)
96   Если (!bCreateIfNotFound)
98     Возвращает nullptr
100   Записывает в Batch значение &ISMEntityBatches.Emplace_GetRef(OverrideMaterialsFragment, EditorMeshFragment)
106 Объявляет — FHashBuilder SourceSharedFragmentsHash;
107 Операция — SourceSharedFragmentsHash << &StaticMeshFragment << &MeshFragment
108 Если (ISMGrouping)
110   Операция — SourceSharedFragmentsHash << ISMGrouping->GroupId
114 Объявляет — FISMEntityInfo* ISMEntity;
115 Объявляет — int32 Index = Batch->EntitiesInfo.IndexOfByPredicate([Hash = SourceSharedFragmentsHash.GetHash()](const FISMEntityInfo& ISMEntityInfo) { return ISMEntityInfo.SourceSharedFragmentHash == Hash; });
116 Если (Index == INDEX_NONE)
118   Если (!bCreateIfNotFound)
120     Возвращает nullptr
122   Записывает в Index значение Batch->EntitiesInfo.Num()
123   Записывает в ISMEntity значение &Batch->EntitiesInfo.Emplace_GetRef(SourceSharedFragmentsHash.GetHash(), StaticMeshFragment, MeshFragment)
125 Иначе
127   Записывает в ISMEntity значение &Batch->EntitiesInfo[Index]
130 Если (ISMEntityHandle)
132   Вызывает checkf(Index < Batch->CreatedEntities.Num(), TEXT("Expecting all the entities to be created at this point"))
133   Записывает в *ISMEntityHandle значение Batch->CreatedEntities[Index]
135 Возвращает ISMEntity
```

<a id="sym-1457745"></a>

## UMassInstantiateStaticMeshAndCreateISMRenderStateProcessor::Execute::__anonb5a7c3d10102::__anonb5a7c3d10202

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderISMProcessors.cpp, строка 90 · function

```
UMassInstantiateStaticMeshAndCreateISMRenderStateProcessor::Execute::__anonb5a7c3d10102::__anonb5a7c3d10202(const FISMEntityBatch& Batch)
```

Лямбда AST · строки 90–93

```
89 Захват лямбды — [OverrideMaterialsFragment, EditorMeshFragment]
91 Возвращает Batch.OverrideMaterialsFragment == OverrideMaterialsFragment && Batch.EditorMeshFragment == EditorMeshFragment
```

<a id="sym-1457746"></a>

## UMassInstantiateStaticMeshAndCreateISMRenderStateProcessor::Execute::__anonb5a7c3d10102::__anonb5a7c3d10302

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderISMProcessors.cpp, строка 115 · function

```
UMassInstantiateStaticMeshAndCreateISMRenderStateProcessor::Execute::__anonb5a7c3d10102::__anonb5a7c3d10302(const FISMEntityInfo& ISMEntityInfo)
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — [Hash = SourceSharedFragmentsHash.GetHash()]
115 Возвращает ISMEntityInfo.SourceSharedFragmentHash == Hash
```

<a id="sym-1457747"></a>

## UMassInstantiateStaticMeshAndCreateISMRenderStateProcessor::Execute::__anonb5a7c3d10402

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderISMProcessors.cpp, строка 142 · function

```
UMassInstantiateStaticMeshAndCreateISMRenderStateProcessor::Execute::__anonb5a7c3d10402(FMassExecutionContext& Context)
```

Лямбда AST · строки 142–157

```
141 Захват лямбды — [&RetrieveISMEntityInfo]
143 Объявляет — const FMassStaticMeshFragment& StaticMeshFragment = Context.GetConstSharedFragment<FMassStaticMeshFragment>();
144 Объявляет — const FMassVisualizationMeshFragment& MeshFragment = Context.GetConstSharedFragment<FMassVisualizationMeshFragment>();
145 Объявляет — const FMassOverrideMaterialsFragment* OverrideMaterialsFragment = Context.GetConstSharedFragmentPtr<FMassOverrideMaterialsFragment>();
146 Ветка препроцессора — #if WITH_EDITOR
147   Объявляет — const FMassEditorVisualizationMeshFragment* EditorMeshFragment = Context.GetConstSharedFragmentPtr<FMassEditorVisualizationMeshFragment>();
148   Ветка препроцессора — #else
149     Объявляет — const FMassEditorVisualizationMeshFragment* EditorMeshFragment = nullptr;
153 Объявляет — const FMassISMGroupingFragment* ISMGrouping = Context.GetConstSharedFragmentPtr<FMassISMGroupingFragment>();
154 Объявляет — FISMEntityInfo* ISMEntityInfo = RetrieveISMEntityInfo(StaticMeshFragment, MeshFragment, OverrideMaterialsFragment, EditorMeshFragment, ISMGrouping, /*bCreateIfNotFound*/true);
155 Вызывает checkf(ISMEntityInfo, TEXT("Expecting the ISM to be created"))
156 Обновляет ISMEntityInfo->InstanceCount операцией += с Context.GetNumEntities()
```

<a id="sym-1457748"></a>

## UMassInstantiateStaticMeshAndCreateISMRenderStateProcessor::Execute::__anonb5a7c3d10502

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderISMProcessors.cpp, строка 201 · function

```
UMassInstantiateStaticMeshAndCreateISMRenderStateProcessor::Execute::__anonb5a7c3d10502(FMassExecutionContext& Context)
```

Лямбда AST · строки 201–248

```
200 Захват лямбды — [&EntityManager, &RetrieveISMEntityInfo]
202 Объявляет — const FMassStaticMeshFragment& StaticMeshFragment = Context.GetConstSharedFragment<FMassStaticMeshFragment>();
203 Объявляет — const FMassVisualizationMeshFragment& MeshFragment = Context.GetConstSharedFragment<FMassVisualizationMeshFragment>();
204 Объявляет — const FMassOverrideMaterialsFragment* OverrideMaterialsFragment = Context.GetConstSharedFragmentPtr<FMassOverrideMaterialsFragment>();
205 Объявляет — const TConstArrayView<FTransformFragment> TransformFragments = Context.GetFragmentView<FTransformFragment>();
206 Объявляет — const TConstArrayView<FMassTypeElementFragment> TypeElementFragments = Context.GetFragmentView<FMassTypeElementFragment>();
207 Ветка препроцессора — #if WITH_EDITOR
208   Объявляет — const FMassEditorVisualizationMeshFragment* EditorMeshFragment = Context.GetConstSharedFragmentPtr<FMassEditorVisualizationMeshFragment>();
209   Ветка препроцессора — #else
210     Объявляет — const FMassEditorVisualizationMeshFragment* EditorMeshFragment = nullptr;
213 Объявляет — FMassEntityHandle ISMEntityHandle;
214 Объявляет — const FMassISMGroupingFragment* ISMGrouping = Context.GetConstSharedFragmentPtr<FMassISMGroupingFragment>();
215 Объявляет — FISMEntityInfo* ISMEntityInfo = RetrieveISMEntityInfo(StaticMeshFragment, MeshFragment, OverrideMaterialsFragment, EditorMeshFragment, ISMGrouping, /*bCreateIfNotFound*/false, &ISMEntityHandle);
216 Вызывает checkf(ISMEntityInfo, TEXT("Expecting the ISM to be created"))
217 Объявляет — FMassEntityView ISMEntityView(EntityManager, ISMEntityHandle);
219 Объявляет — FMassRenderISMLinkFragment LinkedISMEntityFragmentValues;
220 Записывает в LinkedISMEntityFragmentValues.LinkedEntityHandle значение ISMEntityHandle
221 Объявляет — const FConstSharedStruct LinkedISMEntityFragment = EntityManager.GetOrCreateConstSharedFragment(LinkedISMEntityFragmentValues);
223 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
225   Объявляет — FMassRenderISMFragment& ISMDescFragment = ISMEntityView.GetFragmentData<FMassRenderISMFragment>();
226   Если (ISMDescFragment.PerInstanceSMData.Num() == 0)
228     Вызывает ISMDescFragment.PerInstanceSMData.Reset()
229     Вызывает ISMDescFragment.PerInstanceSMData.Reserve(ISMEntityInfo->InstanceCount)
230     Ветка препроцессора — #if WITH_EDITOR
231       Вызывает ISMDescFragment.PerInstanceHitProxy.Reset()
232       Вызывает ISMDescFragment.PerInstanceHitProxy.Reserve(ISMEntityInfo->InstanceCount)
235   Объявляет — FMassRenderISMInstanceFragment ISMInfoFragment;
236   Записывает в ISMInfoFragment.InstanceIndex значение ISMDescFragment.PerInstanceSMData.Add(TransformFragments[*EntityIt].GetTransform().ToMatrixWithScale())
237   Ветка препроцессора — #if WITH_EDITOR
238     Записывает в ISMInfoFragment.HitProxyIndex значение ISMDescFragment.PerInstanceHitProxy.Add(new HTypeElementHandleHitProxy(TypeElementFragments.Num()? TypeElementFragments[*EntityIt].TypeElementHandle : FTypedElementHandle{}))
241   Объявляет — const FMassEntityHandle EntityHandle = Context.GetEntity(*EntityIt);
242   Объявляет — FMassArchetypeSharedFragmentValues SharedValues;
243   Вызывает SharedValues.Add(LinkedISMEntityFragment)
244   Вызывает Context.Defer().AddFragmentInstancesWithSharedFragments(EntityHandle, MoveTemp(SharedValues), MoveTemp(ISMInfoFragment))
246   Операция — ISMEntityInfo->CurrentInstance++
```

<a id="sym-1457749"></a>

## UMassDirtyRenderISMInstanceProcessor::UMassDirtyRenderISMInstanceProcessor

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderISMProcessors.cpp, строка 287 · function

```
UMassDirtyRenderISMInstanceProcessor::UMassDirtyRenderISMInstanceProcessor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 287–292

```
288 Инициализирует — : Super(ObjectInitializer)
290 Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::AllWorldModes)
291 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::SetupRenderState
```

<a id="sym-1457750"></a>

## UMassDirtyRenderISMInstanceProcessor::InitializeInternal

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderISMProcessors.cpp, строка 294 · function

```
void UMassDirtyRenderISMInstanceProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 294–308

```
296 Вызывает Super::InitializeInternal(Owner, EntityManager)
298 Если (const UWorld* World = GetWorld())
300   Если (UMassSignalSubsystem* SignalSubsystem = World->GetSubsystem<UMassSignalSubsystem>())
302     Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::TransformChanged)
303     Ветка препроцессора — #if WITH_EDITOR
304       Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::SelectionChanged)
```

<a id="sym-1457751"></a>

## UMassDirtyRenderISMInstanceProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderISMProcessors.cpp, строка 310 · function

```
void UMassDirtyRenderISMInstanceProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 310–317

```
312 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
313 Вызывает EntityQuery.AddRequirement<FMassRenderISMInstanceFragment>(EMassFragmentAccess::ReadOnly)
314 Вызывает EntityQuery.AddConstSharedRequirement<FMassRenderISMLinkFragment>()
315 Вызывает EntityQuery.AddLinkedEntityRequirement<FMassRenderISMFragment, FMassRenderISMLinkFragment>(EMassFragmentAccess::ReadWrite)
316 Вызывает EntityQuery.AddLinkedEntityRequirement<FMassRenderStateFragment, FMassRenderISMLinkFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-1457752"></a>

## UMassDirtyRenderISMInstanceProcessor::SignalEntities

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderISMProcessors.cpp, строка 319 · function

```
void UMassDirtyRenderISMInstanceProcessor::SignalEntities(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext,FMassSignalNameLookup & EntitySignals)
```

AST · строки 319–380

```
321 Объявляет — const UObject* EntityManagerOwner = ExecutionContext.GetEntityManagerChecked().GetOwner();
322 Вызывает check(EntityManagerOwner)
324 Объявляет — TArray<FName> SignalsForEntity;
325 Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, [&EntitySignals, &SignalsForEntity](FMassExecutionContext& Context) { const TConstArrayView<FMassRenderISMInstanceFragment> ISMInfoFragments = Context.GetFragmentView<FMassRenderISMInstanceFragment>(); const FMassRenderISMLinkFragment LinkedISMEntityFragment = Context.GetConstSharedFragment<FMassRenderISMLinkFragment>(); FMassRenderISMFragment* ISMDescFragment = Context.GetIndirectFragmentPtr<FMassRenderISMFragment>(LinkedISMEntityFragment.LinkedEntityHandle); checkf(ISMDescFragment, TEXT("Expecting a ISM desc fragment")); FMassRenderStateFragment* RenderStateFragment = Context.GetIndirectFragmentPtr<FMassRenderStateFragment>(LinkedISMEntityFragment.LinkedEntityHandle); checkf(RenderStateFragment, TEXT("Expecting a render state fragment")); const TConstArrayView<FTransformFragment> TransformFragments = Context.GetFragmentView<FTransformFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const int32 InstanceIndex = ISMInfoFragments[*EntityIt].InstanceIndex; checkf(ISMDescFragment->PerInstanceSMData.IsValidIndex(InstanceIndex), TEXT("The entity is out of sync with its instance")); #if WITH_EDITOR const int32 HitProxyIndex = ISMInfoFragments[*EntityIt].HitProxyIndex; checkf(ISMDescFragment->PerInstanceHitProxy.IsValidIndex(HitProxyIndex), TEXT("The entity is out of sync with its instance type element")); checkf(ISMDescFragment->PerInstanceSMData.Num() == ISMDescFragment->PerInstanceHitProxy.Num(), TEXT("The ISM entity is out of sync")); #endif // WITH_EDITOR SignalsForEntity.Reset(); EntitySignals.GetSignalsForEntity(Context.GetEntity(*EntityIt), SignalsForEntity); const bool bTransformChanged = SignalsForEntity.Contains(UE::Mass::Signals::TransformChanged); if (SignalsForEntity.Num() == 1 && bTransformChanged) { ISMDescFragment->PerInstanceSMData[InstanceIndex] = TransformFragments[*EntityIt].GetTransform().ToMatrixWithScale(); // @TODO optimize this to use updatable ISM Scene proxy, but for now Trigger an ISM recreation RenderStateFragment->GetRenderStateHelper().DestroyRenderState(nullptr); Context.Defer().RemoveTag<FMassSceneProxyCreatedTag>(LinkedISMEntityFragment.LinkedEntityHandle); } else { Context.Defer().RemoveElements<FMassRenderISMInstanceFragment, FMassRenderISMLinkFragment>(Context.GetEntity(*EntityIt)); // Delete the ism entity if this is the last instance in the desc if (ISMDescFragment->PerInstanceSMData.Num() == 1) { Context.Defer().DestroyEntity(LinkedISMEntityFragment.LinkedEntityHandle); } else { // Remove the transform of that instance and trigger a SetupRenderState ISMDescFragment->PerInstanceSMData.RemoveAt(InstanceIndex); #if WITH_EDITOR ISMDescFragment->PerInstanceHitProxy.RemoveAt(HitProxyIndex); #endif // WITH_EDITOR // @TODO optimize this to use updatable ISM Scene proxy, but for now Trigger an ISM recreation RenderStateFragment->GetRenderStateHelper().DestroyRenderState(nullptr); Context.Defer().RemoveTag<FMassSceneProxyCreatedTag>(LinkedISMEntityFragment.LinkedEntityHandle); } } } })
```

<a id="sym-1457753"></a>

## UMassDirtyRenderISMInstanceProcessor::SignalEntities::__anonb5a7c3d10602

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderISMProcessors.cpp, строка 327 · function

```
UMassDirtyRenderISMInstanceProcessor::SignalEntities::__anonb5a7c3d10602(FMassExecutionContext& Context)
```

Лямбда AST · строки 327–379

```
326 Захват лямбды — [&EntitySignals, &SignalsForEntity]
328 Объявляет — const TConstArrayView<FMassRenderISMInstanceFragment> ISMInfoFragments = Context.GetFragmentView<FMassRenderISMInstanceFragment>();
329 Объявляет — const FMassRenderISMLinkFragment LinkedISMEntityFragment = Context.GetConstSharedFragment<FMassRenderISMLinkFragment>();
330 Объявляет — FMassRenderISMFragment* ISMDescFragment = Context.GetIndirectFragmentPtr<FMassRenderISMFragment>(LinkedISMEntityFragment.LinkedEntityHandle);
331 Вызывает checkf(ISMDescFragment, TEXT("Expecting a ISM desc fragment"))
332 Объявляет — FMassRenderStateFragment* RenderStateFragment = Context.GetIndirectFragmentPtr<FMassRenderStateFragment>(LinkedISMEntityFragment.LinkedEntityHandle);
333 Вызывает checkf(RenderStateFragment, TEXT("Expecting a render state fragment"))
334 Объявляет — const TConstArrayView<FTransformFragment> TransformFragments = Context.GetFragmentView<FTransformFragment>();
336 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
338   Объявляет — const int32 InstanceIndex = ISMInfoFragments[*EntityIt].InstanceIndex;
339   Вызывает checkf(ISMDescFragment->PerInstanceSMData.IsValidIndex(InstanceIndex), TEXT("The entity is out of sync with its instance"))
340   Ветка препроцессора — #if WITH_EDITOR
341     Объявляет — const int32 HitProxyIndex = ISMInfoFragments[*EntityIt].HitProxyIndex;
342     Вызывает checkf(ISMDescFragment->PerInstanceHitProxy.IsValidIndex(HitProxyIndex), TEXT("The entity is out of sync with its instance type element"))
343     Вызывает checkf(ISMDescFragment->PerInstanceSMData.Num() == ISMDescFragment->PerInstanceHitProxy.Num(), TEXT("The ISM entity is out of sync"))
346   Вызывает SignalsForEntity.Reset()
347   Вызывает EntitySignals.GetSignalsForEntity(Context.GetEntity(*EntityIt), SignalsForEntity)
349   Объявляет — const bool bTransformChanged = SignalsForEntity.Contains(UE::Mass::Signals::TransformChanged);
350   Если (SignalsForEntity.Num() == 1 && bTransformChanged)
352     Записывает в ISMDescFragment->PerInstanceSMData[InstanceIndex] значение TransformFragments[*EntityIt].GetTransform().ToMatrixWithScale()
354     Вызывает RenderStateFragment->GetRenderStateHelper().DestroyRenderState(nullptr)
355     Вызывает Context.Defer().RemoveTag<FMassSceneProxyCreatedTag>(LinkedISMEntityFragment.LinkedEntityHandle)
357   Иначе
359     Вызывает Context.Defer().RemoveElements<FMassRenderISMInstanceFragment, FMassRenderISMLinkFragment>(Context.GetEntity(*EntityIt))
362     Если (ISMDescFragment->PerInstanceSMData.Num() == 1)
364       Вызывает Context.Defer().DestroyEntity(LinkedISMEntityFragment.LinkedEntityHandle)
366     Иначе
369       Вызывает ISMDescFragment->PerInstanceSMData.RemoveAt(InstanceIndex)
370       Ветка препроцессора — #if WITH_EDITOR
371         Вызывает ISMDescFragment->PerInstanceHitProxy.RemoveAt(HitProxyIndex)
374       Вызывает RenderStateFragment->GetRenderStateHelper().DestroyRenderState(nullptr)
375       Вызывает Context.Defer().RemoveTag<FMassSceneProxyCreatedTag>(LinkedISMEntityFragment.LinkedEntityHandle)
```

<a id="sym-1457754"></a>

## UMassISMDestroyRenderStateProcessor::UMassISMDestroyRenderStateProcessor

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderISMProcessors.cpp, строка 385 · function

```
UMassISMDestroyRenderStateProcessor::UMassISMDestroyRenderStateProcessor()
```

AST · строки 385–390

```
387 Вызывает ObservedTypes.Add(FMassRenderISMInstanceFragment::StaticStruct())
388 Вызывает ObservedTypes.Add(FMassRenderISMLinkFragment::StaticStruct())
389 Вызывает ObservedTypes.Add(FMassRenderISMCandidateTag::StaticStruct())
```

<a id="sym-1457755"></a>

## UMassISMDestroyRenderStateProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderISMProcessors.cpp, строка 392 · function

```
void UMassISMDestroyRenderStateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 392–400

```
394 Вызывает Super::ConfigureQueries(EntityManager)
396 Вызывает EntityQuery.AddRequirement<FMassRenderISMInstanceFragment>(EMassFragmentAccess::ReadWrite)
397 Вызывает EntityQuery.AddConstSharedRequirement<FMassRenderISMLinkFragment>()
398 Вызывает EntityQuery.AddLinkedEntityRequirement<FMassRenderISMFragment, FMassRenderISMLinkFragment>(EMassFragmentAccess::ReadOnly)
399 Вызывает EntityQuery.AddLinkedEntityRequirement<FMassRenderStateFragment, FMassRenderISMLinkFragment>(EMassFragmentAccess::ReadOnly)
```

<a id="sym-1457756"></a>

## UMassISMDestroyRenderStateProcessor::Execute

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderISMProcessors.cpp, строка 402 · function

```
void UMassISMDestroyRenderStateProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext)
```

AST с фрагментами · строки 402–473

```
404 Объявляет — FMassDestroyRenderStateContext BatchingContext(nullptr);
406 Объявляет — TArray<FMassEntityHandle> EntitiesToDestroy;
408 Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, [&BatchingContext, &EntitiesToDestroy](FMassExecutionContext& Context) { const TArrayView<FMassRenderISMInstanceFragment> ISMInfoFragments = Context.GetMutableFragmentView<FMassRenderISMInstanceFragment>(); const FMassRenderISMLinkFragment LinkedISMEntityFragment = Context.GetConstSharedFragment<FMassRenderISMLinkFragment>(); FMassRenderISMFragment* ISMDescFragment = Context.GetIndirectFragmentPtr<FMassRenderISMFragment>(LinkedISMEntityFragment.LinkedEntityHandle); checkf(ISMDescFragment, TEXT("Expecting a ISM desc fragment")); FMassRenderStateFragment* RenderStateFragment = Context.GetIndirectFragmentPtr<FMassRenderStateFragment>(LinkedISMEntityFragment.LinkedEntityHandle); checkf(RenderStateFragment, TEXT("Expecting a render state fragment")); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const int32 InstanceIndex = ISMInfoFragments[*EntityIt].InstanceIndex; // @Todo: Temps fix for a bug in Mass that prevents us from adding right requirements which would prevent multiple observer call // Check description of the problem here: UMassBaseStaticMeshDestroyRenderStateProcessor::ConfigureQueries if (InstanceIndex == INDEX_NONE) { continue; } checkf(ISMDescFragment->PerInstanceSMData.IsValidIndex(InstanceIndex), TEXT("The entity is out of sync with its instance")); #if WITH_EDITOR const int32 HitProxyIndex = ISMInfoFragments[*EntityIt].HitProxyIndex; checkf(ISMDescFragment->PerInstanceHitProxy.IsValidIndex(HitProxyIndex), TEXT("The entity is out of sync with its instance type element")); checkf(ISMDescFragment->PerInstanceSMData.Num() == ISMDescFragment->PerInstanceHitProxy.Num(), TEXT("The ISM entity is out of sync")) #endif // WITH_EDITOR // Whether we remove one instance or it is the last one, let destroy the render state. if (!BatchingContext.IsInitialized()) { BatchingContext.Initialize(RenderStateFragment->GetRenderStateHelper().GetScene()); } RenderStateFragment->GetRenderStateHelper().DestroyRenderState(&BatchingContext); // Delete the ism entity if this is the last instance in the desc if (ISMDescFragment->PerInstanceSMData.Num() == 1) { EntitiesToDestroy.Add(LinkedISMEntityFragment.LinkedEntityHandle); } else { // Remove the transform of that instance and trigger a CreateRenderState ISMDescFragment->PerInstanceSMData.RemoveAt(InstanceIndex); #if WITH_EDITOR ISMDescFragment->PerInstanceHitProxy.RemoveAt(HitProxyIndex); #endif // WITH_EDITOR Context.Defer().RemoveTag<FMassSceneProxyCreatedTag>(LinkedISMEntityFragment.LinkedEntityHandle); } FMassEntityHandle EntityHandle = Context.GetEntity(*EntityIt); ISMInfoFragments[*EntityIt].InstanceIndex = INDEX_NONE; Context.Defer().RemoveElements<FMassRenderISMInstanceFragment, FMassRenderISMLinkFragment>(EntityHandle); } })
464 Если (BatchingContext.IsInitialized())
466   Вызывает BatchingContext.Process()
469 Если (EntitiesToDestroy.Num())
471   Вызывает ExecutionContext.Defer().DestroyEntities(EntitiesToDestroy)
```

<a id="sym-1457757"></a>

## UMassISMDestroyRenderStateProcessor::Execute::__anonb5a7c3d10702

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderISMProcessors.cpp, строка 410 · function

```
UMassISMDestroyRenderStateProcessor::Execute::__anonb5a7c3d10702(FMassExecutionContext& Context)
```

Лямбда AST с фрагментами · строки 410–462

```
409 Захват лямбды — [&BatchingContext, &EntitiesToDestroy]
411 Объявляет — const TArrayView<FMassRenderISMInstanceFragment> ISMInfoFragments = Context.GetMutableFragmentView<FMassRenderISMInstanceFragment>();
412 Объявляет — const FMassRenderISMLinkFragment LinkedISMEntityFragment = Context.GetConstSharedFragment<FMassRenderISMLinkFragment>();
413 Объявляет — FMassRenderISMFragment* ISMDescFragment = Context.GetIndirectFragmentPtr<FMassRenderISMFragment>(LinkedISMEntityFragment.LinkedEntityHandle);
414 Вызывает checkf(ISMDescFragment, TEXT("Expecting a ISM desc fragment"))
415 Объявляет — FMassRenderStateFragment* RenderStateFragment = Context.GetIndirectFragmentPtr<FMassRenderStateFragment>(LinkedISMEntityFragment.LinkedEntityHandle);
416 Вызывает checkf(RenderStateFragment, TEXT("Expecting a render state fragment"))
418 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
420   Объявляет — const int32 InstanceIndex = ISMInfoFragments[*EntityIt].InstanceIndex;
424   Если (InstanceIndex == INDEX_NONE)
426     Переходит к следующей итерации — continue;
428   Вызывает checkf(ISMDescFragment->PerInstanceSMData.IsValidIndex(InstanceIndex), TEXT("The entity is out of sync with its instance"))
429   Ветка препроцессора — #if WITH_EDITOR
430     Объявляет — const int32 HitProxyIndex = ISMInfoFragments[*EntityIt].HitProxyIndex;
431     Вызывает checkf(ISMDescFragment->PerInstanceHitProxy.IsValidIndex(HitProxyIndex), TEXT("The entity is out of sync with its instance type element"))
432     Вызывает checkf(ISMDescFragment->PerInstanceSMData.Num() == ISMDescFragment->PerInstanceHitProxy.Num(), TEXT("The ISM entity is out of sync"))
436   Если (!BatchingContext.IsInitialized())
438     Вызывает BatchingContext.Initialize(RenderStateFragment->GetRenderStateHelper().GetScene())
440   Вызывает RenderStateFragment->GetRenderStateHelper().DestroyRenderState(&BatchingContext)
443   Если (ISMDescFragment->PerInstanceSMData.Num() == 1)
445     Вызывает EntitiesToDestroy.Add(LinkedISMEntityFragment.LinkedEntityHandle)
447   Иначе
450     Вызывает ISMDescFragment->PerInstanceSMData.RemoveAt(InstanceIndex)
451     Ветка препроцессора — #if WITH_EDITOR
452       Вызывает ISMDescFragment->PerInstanceHitProxy.RemoveAt(HitProxyIndex)
454     Вызывает Context.Defer().RemoveTag<FMassSceneProxyCreatedTag>(LinkedISMEntityFragment.LinkedEntityHandle)
457   Объявляет — FMassEntityHandle EntityHandle = Context.GetEntity(*EntityIt);
459   Записывает в ISMInfoFragments[*EntityIt].InstanceIndex значение INDEX_NONE
460   Вызывает Context.Defer().RemoveElements<FMassRenderISMInstanceFragment, FMassRenderISMLinkFragment>(EntityHandle)
```

<a id="sym-1457758"></a>

## UMassCreateRenderStateProcessor::UMassCreateRenderStateProcessor

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStateProcessors.cpp, строка 22 · function

```
UMassCreateRenderStateProcessor::UMassCreateRenderStateProcessor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–30

```
23 Инициализирует — : Super(ObjectInitializer) , EntityQuery(*this)
26 Записывает в bRequiresGameThreadExecution значение true
27 Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::AllWorldModes)
28 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::CreateRenderState
29 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::SetupRenderState)
```

<a id="sym-1457759"></a>

## UMassCreateRenderStateProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStateProcessors.cpp, строка 32 · function

```
void UMassCreateRenderStateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 32–36

```
34 Вызывает EntityQuery.AddRequirement<FMassRenderStateFragment>(EMassFragmentAccess::ReadWrite)
35 Вызывает EntityQuery.AddTagRequirement<FMassSceneProxyCreatedTag>(EMassFragmentPresence::None)
```

<a id="sym-1457760"></a>

## UMassCreateRenderStateProcessor::Execute

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStateProcessors.cpp, строка 38 · function

```
void UMassCreateRenderStateProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext)
```

AST · строки 38–76

```
40 Объявляет — FRegisterComponentContext BatchingContext(nullptr);
42 Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, [&BatchingContext](FMassExecutionContext& Context) { const TArrayView<FMassRenderStateFragment>& RenderStateFragments = Context.GetMutableFragmentView<FMassRenderStateFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassPrimitiveRenderStateHelper& Helper = RenderStateFragments[*EntityIt].GetRenderStateHelper<FMassPrimitiveRenderStateHelper>(); if (!Helper.IsRenderStateCreated() && Helper.ShouldCreateRenderState()) { if (!BatchingContext.IsInitialized()) { BatchingContext.Initialize(Helper.GetWorld()); } Helper.CreateRenderState(&BatchingContext); } else { Context.Defer().AddTag<FMassSceneProxyCreatedTag>(Context.GetEntity(*EntityIt)); } } })
65 Если (BatchingContext.IsInitialized())
67   Вызывает BatchingContext.Process()
68   Ветка препроцессора — #if WITH_EDITOR
70     Если (GEditor)
72       Вызывает GEditor->RedrawLevelEditingViewports(/*bInvalidateProxies*/true)
```

<a id="sym-1457761"></a>

## UMassCreateRenderStateProcessor::Execute::__anon3cbc5f090102

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStateProcessors.cpp, строка 44 · function

```
UMassCreateRenderStateProcessor::Execute::__anon3cbc5f090102(FMassExecutionContext& Context)
```

Лямбда AST · строки 44–63

```
43 Захват лямбды — [&BatchingContext]
45 Объявляет — const TArrayView<FMassRenderStateFragment>& RenderStateFragments = Context.GetMutableFragmentView<FMassRenderStateFragment>();
47 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
49   Объявляет — FMassPrimitiveRenderStateHelper& Helper = RenderStateFragments[*EntityIt].GetRenderStateHelper<FMassPrimitiveRenderStateHelper>();
50   Если (!Helper.IsRenderStateCreated() && Helper.ShouldCreateRenderState())
52     Если (!BatchingContext.IsInitialized())
54       Вызывает BatchingContext.Initialize(Helper.GetWorld())
56     Вызывает Helper.CreateRenderState(&BatchingContext)
58   Иначе
60     Вызывает Context.Defer().AddTag<FMassSceneProxyCreatedTag>(Context.GetEntity(*EntityIt))
```

<a id="sym-1457762"></a>

## UMassRenderStateDirtyUpdateProcessor::UMassRenderStateDirtyUpdateProcessor

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStateProcessors.cpp, строка 81 · function

```
UMassRenderStateDirtyUpdateProcessor::UMassRenderStateDirtyUpdateProcessor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 81–88

```
82 Инициализирует — : Super(ObjectInitializer)
84 Записывает в bRequiresGameThreadExecution значение true
85 Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::AllWorldModes)
86 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::CreateRenderState
87 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::SetupRenderState)
```

<a id="sym-1457763"></a>

## UMassRenderStateDirtyUpdateProcessor::InitializeInternal

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStateProcessors.cpp, строка 90 · function

```
void UMassRenderStateDirtyUpdateProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 90–108

```
92 Вызывает Super::InitializeInternal(Owner, EntityManager)
94 Если (const UWorld* World = GetWorld())
96   Если (UMassSignalSubsystem* SignalSubsystem = World->GetSubsystem<UMassSignalSubsystem>())
98     Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::TransformChanged)
99     Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::MeshVisualPropertyChanged)
100     Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::MeshChanged)
101     Ветка препроцессора — #if WITH_EDITOR
102       Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::SelectionChanged)
103       Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::LevelEditingStateChanged)
105     Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::RenderStateDirty)
```

<a id="sym-1457764"></a>

## UMassRenderStateDirtyUpdateProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStateProcessors.cpp, строка 110 · function

```
void UMassRenderStateDirtyUpdateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 110–113

```
112 Вызывает EntityQuery.AddRequirement<FMassRenderStateFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-1457765"></a>

## UMassRenderStateDirtyUpdateProcessor::SignalEntities

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStateProcessors.cpp, строка 115 · function

```
void UMassRenderStateDirtyUpdateProcessor::SignalEntities(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext,FMassSignalNameLookup & EntitySignals)
```

AST с фрагментами · строки 115–164

```
120 Объявляет — const UObject* EntityManagerOwner = ExecutionContext.GetEntityManagerChecked().GetOwner();
121 Вызывает check(EntityManagerOwner)
123 Объявляет — TArray<FName> SignalsForEntity;
124 Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, [&EntitySignals, &SignalsForEntity](FMassExecutionContext& Context) { const TArrayView<FMassRenderStateFragment>& RenderStateFragments = Context.GetMutableFragmentView<FMassRenderStateFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassPrimitiveRenderStateHelper& Helper = RenderStateFragments[*EntityIt].GetRenderStateHelper<FMassPrimitiveRenderStateHelper>(); SignalsForEntity.Reset(); EntitySignals.GetSignalsForEntity(Context.GetEntity(*EntityIt), SignalsForEntity); bool bHandled = false; if (SignalsForEntity.Num() == 1) { if (SignalsForEntity[0] == UE::Mass::Signals::TransformChanged) { Helper.UpdateTransform(); bHandled = true; } #if WITH_EDITOR else if (SignalsForEntity[0] == UE::Mass::Signals::SelectionChanged) { Helper.UpdateSelection(); bHandled = true; } else if (SignalsForEntity[0] == UE::Mass::Signals::LevelEditingStateChanged) { Helper.UpdateLevelInstanceEditingState(); bHandled = true; } #endif // WITH_EDITOR } if (!bHandled) { Helper.DestroyRenderState(); Context.Defer().RemoveTag<FMassSceneProxyCreatedTag>(Context.GetEntity(*EntityIt)); } } })
```

<a id="sym-1457766"></a>

## UMassRenderStateDirtyUpdateProcessor::SignalEntities::__anon3cbc5f090202

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStateProcessors.cpp, строка 126 · function

```
UMassRenderStateDirtyUpdateProcessor::SignalEntities::__anon3cbc5f090202(FMassExecutionContext& Context)
```

Лямбда AST с фрагментами · строки 126–163

```
125 Захват лямбды — [&EntitySignals, &SignalsForEntity]
127 Объявляет — const TArrayView<FMassRenderStateFragment>& RenderStateFragments = Context.GetMutableFragmentView<FMassRenderStateFragment>();
129 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
131   Объявляет — FMassPrimitiveRenderStateHelper& Helper = RenderStateFragments[*EntityIt].GetRenderStateHelper<FMassPrimitiveRenderStateHelper>();
132   Вызывает SignalsForEntity.Reset()
133   Вызывает EntitySignals.GetSignalsForEntity(Context.GetEntity(*EntityIt), SignalsForEntity)
135   Объявляет — bool bHandled = false;
136   Если (SignalsForEntity.Num() == 1)
138     Если (SignalsForEntity[0] == UE::Mass::Signals::TransformChanged)
140       Вызывает Helper.UpdateTransform()
141       Записывает в bHandled значение true
143     Ветка препроцессора — #if WITH_EDITOR
144       Объявляет — else if (SignalsForEntity[0] == UE::Mass::Signals::SelectionChanged)
146       Вызывает Helper.UpdateSelection()
147       Записывает в bHandled значение true
149       Объявляет — else if (SignalsForEntity[0] == UE::Mass::Signals::LevelEditingStateChanged)
151       Вызывает Helper.UpdateLevelInstanceEditingState()
152       Записывает в bHandled значение true
157   Если (!bHandled)
159     Вызывает Helper.DestroyRenderState()
160     Вызывает Context.Defer().RemoveTag<FMassSceneProxyCreatedTag>(Context.GetEntity(*EntityIt))
```

<a id="sym-1457767"></a>

## UMassDestroyRenderStateProcessor::UMassDestroyRenderStateProcessor

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStateProcessors.cpp, строка 169 · function

```
UMassDestroyRenderStateProcessor::UMassDestroyRenderStateProcessor()
```

AST · строки 169–176

```
170 Инициализирует — : EntityQuery(*this)
172 Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::AllWorldModes)
173 Вызывает ObservedTypes.Add(FMassRenderStateFragment::StaticStruct())
174 Записывает в ObservedOperations значение EMassObservedOperationFlags::Remove
175 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-1457768"></a>

## UMassDestroyRenderStateProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStateProcessors.cpp, строка 178 · function

```
void UMassDestroyRenderStateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 178–181

```
180 Вызывает EntityQuery.AddRequirement<FMassRenderStateFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-1457769"></a>

## UMassDestroyRenderStateProcessor::Execute

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStateProcessors.cpp, строка 183 · function

```
void UMassDestroyRenderStateProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext)
```

AST · строки 183–209

```
185 Объявляет — FMassDestroyRenderStateContext BatchingContext(nullptr);
187 Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, [&BatchingContext](FMassExecutionContext& Context) { const TArrayView<FMassRenderStateFragment>& RenderStateFragments = Context.GetMutableFragmentView<FMassRenderStateFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassPrimitiveRenderStateHelper& Helper = RenderStateFragments[*EntityIt].GetRenderStateHelper<FMassPrimitiveRenderStateHelper>(); if (!BatchingContext.IsInitialized()) { BatchingContext.Initialize(Helper.GetScene()); } Helper.DestroyRenderState(&BatchingContext); RenderStateFragments[*EntityIt].DestroyRenderStateHelper(); Context.Defer().RemoveTag<FMassSceneProxyCreatedTag>(Context.GetEntity(*EntityIt)); } })
205 Если (BatchingContext.IsInitialized())
207   Вызывает BatchingContext.Process()
```

<a id="sym-1457770"></a>

## UMassDestroyRenderStateProcessor::Execute::__anon3cbc5f090302

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStateProcessors.cpp, строка 189 · function

```
UMassDestroyRenderStateProcessor::Execute::__anon3cbc5f090302(FMassExecutionContext& Context)
```

Лямбда AST · строки 189–203

```
188 Захват лямбды — [&BatchingContext]
190 Объявляет — const TArrayView<FMassRenderStateFragment>& RenderStateFragments = Context.GetMutableFragmentView<FMassRenderStateFragment>();
192 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
194   Объявляет — FMassPrimitiveRenderStateHelper& Helper = RenderStateFragments[*EntityIt].GetRenderStateHelper<FMassPrimitiveRenderStateHelper>();
195   Если (!BatchingContext.IsInitialized())
197     Вызывает BatchingContext.Initialize(Helper.GetScene())
199   Вызывает Helper.DestroyRenderState(&BatchingContext)
200   Вызывает RenderStateFragments[*EntityIt].DestroyRenderStateHelper()
201   Вызывает Context.Defer().RemoveTag<FMassSceneProxyCreatedTag>(Context.GetEntity(*EntityIt))
```

<a id="sym-1457771"></a>

## UMassBaseStaticMeshSetupRenderStateProcessor::UMassBaseStaticMeshSetupRenderStateProcessor

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStaticMeshProcessors.cpp, строка 24 · function

```
UMassBaseStaticMeshSetupRenderStateProcessor::UMassBaseStaticMeshSetupRenderStateProcessor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–31

```
25 Инициализирует — : Super(ObjectInitializer) , EntityQuery(*this)
28 Записывает в bRequiresGameThreadExecution значение true
29 Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::AllWorldModes)
30 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::SetupRenderState
```

<a id="sym-1457772"></a>

## UMassBaseStaticMeshSetupRenderStateProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStaticMeshProcessors.cpp, строка 33 · function

```
void UMassBaseStaticMeshSetupRenderStateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 33–45

```
35 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
36 Вызывает EntityQuery.AddConstSharedRequirement<FMassStaticMeshFragment>()
37 Вызывает EntityQuery.AddConstSharedRequirement<FMassVisualizationMeshFragment>()
38 Вызывает EntityQuery.AddConstSharedRequirement<FMassOverrideMaterialsFragment>(EMassFragmentPresence::Optional)
39 Ветка препроцессора — #if WITH_EDITOR
40   Вызывает EntityQuery.AddConstSharedRequirement<FMassEditorVisualizationMeshFragment>(EMassFragmentPresence::Optional)
43 Вызывает EntityQuery.AddRequirement<FMassRenderPrimitiveFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::None)
44 Вызывает EntityQuery.AddRequirement<FMassRenderStateFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::None)
```

<a id="sym-1457773"></a>

## UMassStaticMeshSetupRenderStateProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStaticMeshProcessors.cpp, строка 50 · function

```
void UMassStaticMeshSetupRenderStateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 50–55

```
52 Вызывает Super::ConfigureQueries(EntityManager)
53 Вызывает EntityQuery.AddTagRequirement<FMassRenderISMCandidateTag>(EMassFragmentPresence::None)
54 Вызывает EntityQuery.AddRequirement<FMassRenderStaticMeshFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::None)
```

<a id="sym-1457774"></a>

## UMassStaticMeshSetupRenderStateProcessor::Execute

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStaticMeshProcessors.cpp, строка 57 · function

```
void UMassStaticMeshSetupRenderStateProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext)
```

AST · строки 57–95

```
59 Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, [&EntityManager](FMassExecutionContext& Context) { const FMassStaticMeshFragment& StaticMeshFragment = Context.GetConstSharedFragment<FMassStaticMeshFragment>(); const FMassVisualizationMeshFragment& MeshFragment = Context.GetConstSharedFragment<FMassVisualizationMeshFragment>(); const FMassOverrideMaterialsFragment* OverrideMaterialsFragment = Context.GetConstSharedFragmentPtr<FMassOverrideMaterialsFragment>(); #if WITH_EDITOR const FMassEditorVisualizationMeshFragment* EditorMeshFragment = Context.GetConstSharedFragmentPtr<FMassEditorVisualizationMeshFragment>(); #endif // WITH_EDITOR const TConstArrayView<FTransformFragment> TransformFragments = Context.GetFragmentView<FTransformFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassRenderPrimitiveFragment RenderPrimitiveFragment; RenderPrimitiveFragment.bIsVisible = true; RenderPrimitiveFragment.LocalBounds = StaticMeshFragment.Mesh.Get()->GetBounds(); RenderPrimitiveFragment.WorldBounds = RenderPrimitiveFragment.LocalBounds.TransformBy(TransformFragments[*EntityIt].GetTransform()); FMassRenderStaticMeshFragment RenderStaticMeshFragment; checkf(RenderStaticMeshFragment.StaticMeshSceneProxyDesc, TEXT("Expecting a valid prxy desc here")); UE::MassEngine::Mesh::InitializeStaticMeshSceneProxyDescFromFragment(StaticMeshFragment, MeshFragment, TransformFragments[*EntityIt], *RenderStaticMeshFragment.StaticMeshSceneProxyDesc); #if WITH_EDITOR if (EditorMeshFragment) { UE::MassEngine::Mesh::InitializePrimitiveSceneProxyDescFromEditorFragment(*EditorMeshFragment, *RenderStaticMeshFragment.StaticMeshSceneProxyDesc); } #endif // WITH_EDITOR FMassRenderStateFragment RenderStateFragment; RenderStateFragment.CreateRenderStateHelper<FMassStaticMeshRenderStateHelper>(Context.GetEntity(*EntityIt), &EntityManager, RenderPrimitiveFragment, OverrideMaterialsFragment, RenderStaticMeshFragment); // Add new fragments Context.Defer().PushCommand<FMassCommandAddFragmentInstances>(Context.GetEntity(*EntityIt), MoveTemp(RenderPrimitiveFragment), MoveTemp(RenderStaticMeshFragment), MoveTemp(RenderStateFragment)); } })
```

<a id="sym-1457775"></a>

## UMassStaticMeshSetupRenderStateProcessor::Execute::__anon90fdaf9d0102

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStaticMeshProcessors.cpp, строка 61 · function

```
UMassStaticMeshSetupRenderStateProcessor::Execute::__anon90fdaf9d0102(FMassExecutionContext& Context)
```

Лямбда AST · строки 61–94

```
60 Захват лямбды — [&EntityManager]
62 Объявляет — const FMassStaticMeshFragment& StaticMeshFragment = Context.GetConstSharedFragment<FMassStaticMeshFragment>();
63 Объявляет — const FMassVisualizationMeshFragment& MeshFragment = Context.GetConstSharedFragment<FMassVisualizationMeshFragment>();
64 Объявляет — const FMassOverrideMaterialsFragment* OverrideMaterialsFragment = Context.GetConstSharedFragmentPtr<FMassOverrideMaterialsFragment>();
65 Ветка препроцессора — #if WITH_EDITOR
66   Объявляет — const FMassEditorVisualizationMeshFragment* EditorMeshFragment = Context.GetConstSharedFragmentPtr<FMassEditorVisualizationMeshFragment>();
68 Объявляет — const TConstArrayView<FTransformFragment> TransformFragments = Context.GetFragmentView<FTransformFragment>();
70 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
72   Объявляет — FMassRenderPrimitiveFragment RenderPrimitiveFragment;
73   Записывает в RenderPrimitiveFragment.bIsVisible значение true
74   Записывает в RenderPrimitiveFragment.LocalBounds значение StaticMeshFragment.Mesh.Get()->GetBounds()
75   Записывает в RenderPrimitiveFragment.WorldBounds значение RenderPrimitiveFragment.LocalBounds.TransformBy(TransformFragments[*EntityIt].GetTransform())
77   Объявляет — FMassRenderStaticMeshFragment RenderStaticMeshFragment;
78   Вызывает checkf(RenderStaticMeshFragment.StaticMeshSceneProxyDesc, TEXT("Expecting a valid prxy desc here"))
80   Вызывает UE::MassEngine::Mesh::InitializeStaticMeshSceneProxyDescFromFragment(StaticMeshFragment, MeshFragment, TransformFragments[*EntityIt], *RenderStaticMeshFragment.StaticMeshSceneProxyDesc)
81   Ветка препроцессора — #if WITH_EDITOR
82     Если (EditorMeshFragment)
84       Вызывает UE::MassEngine::Mesh::InitializePrimitiveSceneProxyDescFromEditorFragment(*EditorMeshFragment, *RenderStaticMeshFragment.StaticMeshSceneProxyDesc)
88   Объявляет — FMassRenderStateFragment RenderStateFragment;
89   Вызывает RenderStateFragment.CreateRenderStateHelper<FMassStaticMeshRenderStateHelper>(Context.GetEntity(*EntityIt), &EntityManager, RenderPrimitiveFragment, OverrideMaterialsFragment, RenderStaticMeshFragment)
92   Вызывает Context.Defer().PushCommand<FMassCommandAddFragmentInstances>(Context.GetEntity(*EntityIt), MoveTemp(RenderPrimitiveFragment), MoveTemp(RenderStaticMeshFragment), MoveTemp(RenderStateFragment))
```

<a id="sym-1457776"></a>

## UMassStaticMeshUpdateRenderStateProcessor::UMassStaticMeshUpdateRenderStateProcessor

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStaticMeshProcessors.cpp, строка 100 · function

```
UMassStaticMeshUpdateRenderStateProcessor::UMassStaticMeshUpdateRenderStateProcessor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 100–106

```
101 Инициализирует — : Super(ObjectInitializer)
103 Записывает в bRequiresGameThreadExecution значение true
104 Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::AllWorldModes)
105 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::SetupRenderState
```

<a id="sym-1457777"></a>

## UMassStaticMeshUpdateRenderStateProcessor::InitializeInternal

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStaticMeshProcessors.cpp, строка 108 · function

```
void UMassStaticMeshUpdateRenderStateProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 108–125

```
110 Вызывает Super::InitializeInternal(Owner, EntityManager)
112 Если (const UWorld* World = GetWorld())
114   Если (UMassSignalSubsystem* SignalSubsystem = World->GetSubsystem<UMassSignalSubsystem>())
116     Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::TransformChanged)
117     Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::MeshVisualPropertyChanged)
118     Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::MeshChanged)
119     Ветка препроцессора — #if WITH_EDITOR
120       Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::SelectionChanged)
121       Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::LevelEditingStateChanged)
```

<a id="sym-1457778"></a>

## UMassStaticMeshUpdateRenderStateProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStaticMeshProcessors.cpp, строка 127 · function

```
void UMassStaticMeshUpdateRenderStateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 127–138

```
129 Вызывает EntityQuery.AddConstSharedRequirement<FMassStaticMeshFragment>()
130 Вызывает EntityQuery.AddConstSharedRequirement<FMassVisualizationMeshFragment>()
131 Ветка препроцессора — #if WITH_EDITOR
132   Вызывает EntityQuery.AddConstSharedRequirement<FMassEditorVisualizationMeshFragment>(EMassFragmentPresence::Optional)
134 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
136 Вызывает EntityQuery.AddRequirement<FMassRenderPrimitiveFragment>(EMassFragmentAccess::ReadWrite)
137 Вызывает EntityQuery.AddRequirement<FMassRenderStaticMeshFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-1457779"></a>

## UMassStaticMeshUpdateRenderStateProcessor::SignalEntities

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStaticMeshProcessors.cpp, строка 140 · function

```
void UMassStaticMeshUpdateRenderStateProcessor::SignalEntities(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext,FMassSignalNameLookup & EntitySignals)
```

AST · строки 140–196

```
145 Объявляет — const UObject* EntityManagerOwner = ExecutionContext.GetEntityManagerChecked().GetOwner();
146 Вызывает check(EntityManagerOwner)
148 Объявляет — TArray<FName> SignalsForEntity;
149 Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, [&EntitySignals, &SignalsForEntity](FMassExecutionContext& Context) { const FMassStaticMeshFragment& StaticMeshFragment = Context.GetConstSharedFragment<FMassStaticMeshFragment>(); const FMassVisualizationMeshFragment& MeshFragment = Context.GetConstSharedFragment<FMassVisualizationMeshFragment>(); #if WITH_EDITOR const FMassEditorVisualizationMeshFragment* EditorMeshFragment = Context.GetConstSharedFragmentPtr<FMassEditorVisualizationMeshFragment>(); #endif // WITH_EDITOR const TConstArrayView<FTransformFragment> TransformFragments = Context.GetFragmentView<FTransformFragment>(); const TArrayView<FMassRenderPrimitiveFragment>& RenderPrimitiveFragments = Context.GetMutableFragmentView<FMassRenderPrimitiveFragment>(); const TArrayView<FMassRenderStaticMeshFragment>& RenderStaticMeshFragments = Context.GetMutableFragmentView<FMassRenderStaticMeshFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { SignalsForEntity.Reset(); EntitySignals.GetSignalsForEntity(Context.GetEntity(*EntityIt), SignalsForEntity); const bool bTransformChanged = SignalsForEntity.Contains(UE::Mass::Signals::TransformChanged); const bool bVisualPropertyChanged = SignalsForEntity.Contains(UE::Mass::Signals::MeshVisualPropertyChanged); const bool bMeshChanged = SignalsForEntity.Contains(UE::Mass::Signals::MeshChanged); #if WITH_EDITOR const bool bSelectionChanged = SignalsForEntity.Contains(UE::Mass::Signals::SelectionChanged); const bool bLevelEditingStateChanged = SignalsForEntity.Contains(UE::Mass::Signals::LevelEditingStateChanged); #endif // WITH_EDITOR if (bTransformChanged) { RenderPrimitiveFragments[*EntityIt].bIsVisible = true; RenderPrimitiveFragments[*EntityIt].LocalBounds = StaticMeshFragment.Mesh.Get()->GetBounds(); RenderPrimitiveFragments[*EntityIt].WorldBounds = RenderPrimitiveFragments[*EntityIt].LocalBounds.TransformBy(TransformFragments[*EntityIt].GetTransform()); } checkf(RenderStaticMeshFragments[*EntityIt].StaticMeshSceneProxyDesc, TEXT("Expecting a valid prxy desc here")); if (bTransformChanged || bMeshChanged || bVisualPropertyChanged) { UE::MassEngine::Mesh::InitializeStaticMeshSceneProxyDescFromFragment(StaticMeshFragment, MeshFragment, TransformFragments[*EntityIt], *RenderStaticMeshFragments[*EntityIt].StaticMeshSceneProxyDesc); } #if WITH_EDITOR if (EditorMeshFragment && (bVisualPropertyChanged || bSelectionChanged || bLevelEditingStateChanged) ) { UE::MassEngine::Mesh::InitializePrimitiveSceneProxyDescFromEditorFragment(*EditorMeshFragment, *RenderStaticMeshFragments[*EntityIt].StaticMeshSceneProxyDesc); } #endif // WITH_EDITOR } })
```

<a id="sym-1457780"></a>

## UMassStaticMeshUpdateRenderStateProcessor::SignalEntities::__anon90fdaf9d0202

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStaticMeshProcessors.cpp, строка 151 · function

```
UMassStaticMeshUpdateRenderStateProcessor::SignalEntities::__anon90fdaf9d0202(FMassExecutionContext& Context)
```

Лямбда AST · строки 151–195

```
150 Захват лямбды — [&EntitySignals, &SignalsForEntity]
152 Объявляет — const FMassStaticMeshFragment& StaticMeshFragment = Context.GetConstSharedFragment<FMassStaticMeshFragment>();
153 Объявляет — const FMassVisualizationMeshFragment& MeshFragment = Context.GetConstSharedFragment<FMassVisualizationMeshFragment>();
154 Ветка препроцессора — #if WITH_EDITOR
155   Объявляет — const FMassEditorVisualizationMeshFragment* EditorMeshFragment = Context.GetConstSharedFragmentPtr<FMassEditorVisualizationMeshFragment>();
157 Объявляет — const TConstArrayView<FTransformFragment> TransformFragments = Context.GetFragmentView<FTransformFragment>();
159 Объявляет — const TArrayView<FMassRenderPrimitiveFragment>& RenderPrimitiveFragments = Context.GetMutableFragmentView<FMassRenderPrimitiveFragment>();
160 Объявляет — const TArrayView<FMassRenderStaticMeshFragment>& RenderStaticMeshFragments = Context.GetMutableFragmentView<FMassRenderStaticMeshFragment>();
162 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
164   Вызывает SignalsForEntity.Reset()
165   Вызывает EntitySignals.GetSignalsForEntity(Context.GetEntity(*EntityIt), SignalsForEntity)
167   Объявляет — const bool bTransformChanged = SignalsForEntity.Contains(UE::Mass::Signals::TransformChanged);
168   Объявляет — const bool bVisualPropertyChanged = SignalsForEntity.Contains(UE::Mass::Signals::MeshVisualPropertyChanged);
169   Объявляет — const bool bMeshChanged = SignalsForEntity.Contains(UE::Mass::Signals::MeshChanged);
170   Ветка препроцессора — #if WITH_EDITOR
171     Объявляет — const bool bSelectionChanged = SignalsForEntity.Contains(UE::Mass::Signals::SelectionChanged);
172     Объявляет — const bool bLevelEditingStateChanged = SignalsForEntity.Contains(UE::Mass::Signals::LevelEditingStateChanged);
175   Если (bTransformChanged)
177     Записывает в RenderPrimitiveFragments[*EntityIt].bIsVisible значение true
178     Записывает в RenderPrimitiveFragments[*EntityIt].LocalBounds значение StaticMeshFragment.Mesh.Get()->GetBounds()
179     Записывает в RenderPrimitiveFragments[*EntityIt].WorldBounds значение RenderPrimitiveFragments[*EntityIt].LocalBounds.TransformBy(TransformFragments[*EntityIt].GetTransform())
182   Вызывает checkf(RenderStaticMeshFragments[*EntityIt].StaticMeshSceneProxyDesc, TEXT("Expecting a valid prxy desc here"))
183   Если (bTransformChanged || bMeshChanged || bVisualPropertyChanged)
185     Вызывает UE::MassEngine::Mesh::InitializeStaticMeshSceneProxyDescFromFragment(StaticMeshFragment, MeshFragment, TransformFragments[*EntityIt], *RenderStaticMeshFragments[*EntityIt].StaticMeshSceneProxyDesc)
187   Ветка препроцессора — #if WITH_EDITOR
188     Если (EditorMeshFragment && (bVisualPropertyChanged || bSelectionChanged || bLevelEditingStateChanged) )
190       Вызывает UE::MassEngine::Mesh::InitializePrimitiveSceneProxyDescFromEditorFragment(*EditorMeshFragment, *RenderStaticMeshFragments[*EntityIt].StaticMeshSceneProxyDesc)
```

<a id="sym-1457781"></a>

## UMassBaseStaticMeshDestroyRenderStateProcessor::UMassBaseStaticMeshDestroyRenderStateProcessor

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStaticMeshProcessors.cpp, строка 201 · function

```
UMassBaseStaticMeshDestroyRenderStateProcessor::UMassBaseStaticMeshDestroyRenderStateProcessor()
```

AST · строки 201–209

```
202 Инициализирует — : EntityQuery(*this)
204 Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::AllWorldModes)
205 Вызывает ObservedTypes.Add(FTransformFragment::StaticStruct())
206 Вызывает ObservedTypes.Add(FMassStaticMeshFragment::StaticStruct())
207 Вызывает ObservedTypes.Add(FMassVisualizationMeshFragment::StaticStruct())
208 Записывает в ObservedOperations значение EMassObservedOperationFlags::Remove
```

<a id="sym-1457782"></a>

## UMassBaseStaticMeshDestroyRenderStateProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStaticMeshProcessors.cpp, строка 211 · function

```
void UMassBaseStaticMeshDestroyRenderStateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 211–219

```
212 Пустое тело функции.
```

<a id="sym-1457783"></a>

## UMassStaticMeshDestroyRenderStateProcessor::ConfigureQueries

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStaticMeshProcessors.cpp, строка 224 · function

```
void UMassStaticMeshDestroyRenderStateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 224–231

```
226 Вызывает Super::ConfigureQueries(EntityManager)
228 Вызывает EntityQuery.AddRequirement<FMassRenderStateFragment>(EMassFragmentAccess::ReadOnly)
229 Вызывает EntityQuery.AddRequirement<FMassRenderPrimitiveFragment>(EMassFragmentAccess::ReadOnly)
230 Вызывает EntityQuery.AddRequirement<FMassRenderStaticMeshFragment>(EMassFragmentAccess::ReadOnly)
```

<a id="sym-1457784"></a>

## UMassStaticMeshDestroyRenderStateProcessor::Execute

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStaticMeshProcessors.cpp, строка 233 · function

```
void UMassStaticMeshDestroyRenderStateProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext)
```

AST · строки 233–243

```
235 Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, [](FMassExecutionContext& Context) { for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { Context.Defer().PushCommand<FMassCommandRemoveFragments<FMassRenderStateFragment, FMassRenderPrimitiveFragment, FMassRenderStaticMeshFragment>>(Context.GetEntity(*EntityIt)); } })
```

<a id="sym-1457785"></a>

## UMassStaticMeshDestroyRenderStateProcessor::Execute::__anon90fdaf9d0302

Source/Runtime/Mass/MassEngine/Private/Mesh/MassEngineRenderStaticMeshProcessors.cpp, строка 237 · function

```
UMassStaticMeshDestroyRenderStateProcessor::Execute::__anon90fdaf9d0302(FMassExecutionContext& Context)
```

Лямбда AST · строки 237–242

```
236 Захват лямбды — []
238 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
240   Вызывает Context.Defer().PushCommand<FMassCommandRemoveFragments<FMassRenderStateFragment, FMassRenderPrimitiveFragment, FMassRenderStaticMeshFragment>>(Context.GetEntity(*EntityIt))
```

<a id="sym-1457786"></a>

## FMassISMRenderStateHelper::FMassISMRenderStateHelper

Source/Runtime/Mass/MassEngine/Private/Mesh/MassISMRenderStateHelper.cpp, строка 12 · function

```
FMassISMRenderStateHelper::FMassISMRenderStateHelper(FMassEntityHandle InEntityHandle,TNotNull<FMassEntityManager * > InEntityManager,const FMassRenderPrimitiveFragment & RenderPrimitiveFragment,const FMassOverrideMaterialsFragment * OverrideMaterialsFragment,const FMassRenderISMFragment & RenderStaticMeshFragment)
```

AST · строки 12–15

```
13 Инициализирует — : Super(InEntityHandle, InEntityManager, RenderPrimitiveFragment, OverrideMaterialsFragment)
14 Пустое тело функции.
```

<a id="sym-1457787"></a>

## FMassISMRenderStateHelper::ResetSceneProxyDescUnsupportedProperties

Source/Runtime/Mass/MassEngine/Private/Mesh/MassISMRenderStateHelper.cpp, строка 17 · function

```
void FMassISMRenderStateHelper::ResetSceneProxyDescUnsupportedProperties()
```

AST · строки 17–28

```
19 Вызывает Super::ResetSceneProxyDescUnsupportedProperties()
21 Объявляет — FMassRenderISMFragment& RenderISMFragment = GetMutableRenderISMFragment();
23 Вызывает checkf(RenderISMFragment.InstancedStaticMeshSceneProxyDesc, TEXT("Expecting a valid scene proxy desc"))
24 Записывает в RenderISMFragment.InstancedStaticMeshSceneProxyDesc->InstanceDataSceneProxy значение nullptr
25 Ветка препроцессора — #if WITH_EDITOR
26   Записывает в RenderISMFragment.InstancedStaticMeshSceneProxyDesc->bHasSelectedInstances значение false
```

<a id="sym-1457788"></a>

## FMassISMRenderStateHelper::BuildInstanceData

Source/Runtime/Mass/MassEngine/Private/Mesh/MassISMRenderStateHelper.cpp, строка 30 · function

```
TSharedPtr<FInstanceDataSceneProxy,ESPMode::ThreadSafe> & FMassISMRenderStateHelper::BuildInstanceData()
```

Границы Ctags · строки 30–100

```
32 Объявляет — FInstanceSceneDataBuffers InstanceSceneDataBuffers{};
33 Объявляет — FInstanceSceneDataBuffers::FAccessTag AccessTag(PointerHash(this));
34 Объявляет — auto View = InstanceSceneDataBuffers.BeginWriteAccess(AccessTag);
37 Вызывает InstanceSceneDataBuffers.SetPrimitiveLocalToWorld(GetRenderMatrix(), AccessTag)
40 Объявляет — const FPrimitiveMaterialPropertyDescriptor PrimitiveMaterialDesc = GetUsedMaterialPropertyDesc(GetScene()->GetShaderPlatform());
41 Объявляет — const float LocalAbsMaxDisplacement = FMath::Max(-PrimitiveMaterialDesc.MinMaxMaterialDisplacement.X, PrimitiveMaterialDesc.MinMaxMaterialDisplacement.Y) + PrimitiveMaterialDesc.MaxWorldPositionOffsetDisplacement;
42 Объявляет — const FVector3f PadExtent = FISMCInstanceDataSceneProxy::GetLocalBoundsPadExtent(View.PrimitiveToRelativeWorld, LocalAbsMaxDisplacement);
43 Объявляет — FRenderBounds InstanceLocalBounds = GetStaticMesh()->GetBounds();
44 Обновляет InstanceLocalBounds.Min операцией -= с PadExtent
45 Обновляет InstanceLocalBounds.Max операцией += с PadExtent
46 Вызывает check(!View.Flags.bHasPerInstanceLocalBounds)
47 Вызывает View.InstanceLocalBounds.Add(InstanceLocalBounds)
49 Объявляет — const FMassRenderISMFragment& RenderISMFragment = GetRenderISMFragment();
52 Вызывает View.InstanceToPrimitiveRelative.Reserve(RenderISMFragment.PerInstanceSMData.Num())
53 Перебор — for (const auto& SM : RenderISMFragment.PerInstanceSMData)
55   Объявляет — FRenderTransform InstanceToPrimitive = SM.Transform;
56   Объявляет — FRenderTransform LocalToPrimitiveRelativeWorld = InstanceToPrimitive * View.PrimitiveToRelativeWorld;
57   Вызывает LocalToPrimitiveRelativeWorld.Orthogonalize()
58   Вызывает View.InstanceToPrimitiveRelative.Add(LocalToPrimitiveRelativeWorld)
62 Записывает в View.InstanceCustomData значение RenderISMFragment.PerInstanceSMCustomData
63 Записывает в View.NumCustomDataFloats значение RenderISMFragment.PerInstanceSMCustomData.Num() && RenderISMFragment.PerInstanceSMData.Num() ? RenderISMFragment.PerInstanceSMCustomData.Num() / RenderISMFragment.PerInstanceSMData.Num() : 0
64 Записывает в View.Flags.bHasPerInstanceCustomData значение PrimitiveMaterialDesc.bAnyMaterialHasPerInstanceCustomData && View.NumCustomDataFloats != 0
65 Если (!View.Flags.bHasPerInstanceCustomData)
67   Записывает в View.NumCustomDataFloats значение 0
68   Вызывает View.InstanceCustomData.Reset()
72 Записывает в View.Flags.bHasPerInstanceRandom значение PrimitiveMaterialDesc.bAnyMaterialHasPerInstanceRandom && (RenderISMFragment.PerInstanceSMData.Num() > 0)
73 Если (View.Flags.bHasPerInstanceRandom)
75   Вызывает InstanceRandomIDs.SetNumUninitialized(RenderISMFragment.PerInstanceSMData.Num())
76   Вызывает FInstanceDataHelpers::GenerateInstanceRandomIDs(RenderISMFragment.InstancingRandomSeed, RenderISMFragment.AdditionalRandomSeeds, InstanceRandomIDs)
78 Записывает в View.InstanceRandomIDs значение InstanceRandomIDs
80 Ветка препроцессора — #if WITH_EDITOR
82   Если (RenderISMFragment.PerInstanceHitProxy.Num())
84     Объявляет — const FMassEditorVisualizationMeshFragment* EditorMeshFragment = GetEditorMeshFragment();
85     Объявляет — const bool bSelected = EditorMeshFragment ? EditorMeshFragment->bShouldRenderSelected : false;
87     Записывает в View.Flags.bHasPerInstanceEditorData значение true
88     Вызывает View.InstanceEditorData.Reserve(RenderISMFragment.PerInstanceHitProxy.Num())
89     Перебор — for (HHitProxy* HitProxy : RenderISMFragment.PerInstanceHitProxy)
91       Вызывает View.InstanceEditorData.Add(FInstanceEditorData::Pack(HitProxy->Id.GetColor(), bSelected))
95 Вызывает InstanceSceneDataBuffers.EndWriteAccess(AccessTag)
96 Вызывает InstanceSceneDataBuffers.ValidateData()
98 Записывает в DataProxy значение MakeShared<FInstanceDataSceneProxy, ESPMode::ThreadSafe>(MoveTemp(InstanceSceneDataBuffers))
99 Возвращает DataProxy
```

<a id="sym-1457789"></a>

## FMassISMRenderStateHelper::CreateStaticMeshSceneProxy

Source/Runtime/Mass/MassEngine/Private/Mesh/MassISMRenderStateHelper.cpp, строка 102 · function

```
FPrimitiveSceneProxy * FMassISMRenderStateHelper::CreateStaticMeshSceneProxy(const Nanite::FMaterialAudit & NaniteMaterials,bool bCreateNanite)
```

AST · строки 102–121

```
104 Объявляет — FMassRenderISMFragment& RenderISMFragment = GetMutableRenderISMFragment();
106 Вызывает check(GetWorld())
107 Вызывает check(RenderISMFragment.InstancedStaticMeshSceneProxyDesc)
108 Вызывает check(RenderISMFragment.InstancedStaticMeshSceneProxyDesc->Scene)
109 Вызывает check(RenderISMFragment.PerInstanceSMData.Num() > 0)
111 Записывает в RenderISMFragment.InstancedStaticMeshSceneProxyDesc->InstanceDataSceneProxy значение BuildInstanceData()
112 Если (bCreateNanite)
114   Записывает в PrimitiveSceneData.SceneProxy значение ::new Nanite::FSceneProxy(NaniteMaterials, *RenderISMFragment.InstancedStaticMeshSceneProxyDesc)
116 Иначе
118   Записывает в PrimitiveSceneData.SceneProxy значение ::new FInstancedStaticMeshSceneProxy(*RenderISMFragment.InstancedStaticMeshSceneProxyDesc, RenderISMFragment.InstancedStaticMeshSceneProxyDesc->FeatureLevel)
120 Возвращает PrimitiveSceneData.SceneProxy
```

<a id="sym-1457790"></a>

## FMassISMRenderStateHelper::CollectPSOPrecacheData

Source/Runtime/Mass/MassEngine/Private/Mesh/MassISMRenderStateHelper.cpp, строка 124 · function

```
void FMassISMRenderStateHelper::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

AST · строки 124–128

```
125 Пустое тело функции.
```

<a id="sym-1457791"></a>

## FMassISMRenderStateHelper::GetRenderISMFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassISMRenderStateHelper.cpp, строка 132 · function

```
const FMassRenderISMFragment & FMassISMRenderStateHelper::GetRenderISMFragment() const
```

Границы Ctags · строки 132–135

```
134 Возвращает GetEntityManager().GetFragmentDataChecked<FMassRenderISMFragment>(EntityHandle)
```

<a id="sym-1457792"></a>

## FMassISMRenderStateHelper::GetMutableRenderISMFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassISMRenderStateHelper.cpp, строка 137 · function

```
FMassRenderISMFragment & FMassISMRenderStateHelper::GetMutableRenderISMFragment()
```

Границы Ctags · строки 137–140

```
139 Возвращает GetEntityManager().GetFragmentDataChecked<FMassRenderISMFragment>(EntityHandle)
```

<a id="sym-1457793"></a>

## FMassISMRenderStateHelper::InitializeSceneProxyDescDynamicProperties

Source/Runtime/Mass/MassEngine/Private/Mesh/MassISMRenderStateHelper.cpp, строка 142 · function

```
void FMassISMRenderStateHelper::InitializeSceneProxyDescDynamicProperties()
```

AST · строки 142–152

```
144 Вызывает FMassBaseStaticMeshRenderStateHelper::InitializeSceneProxyDescDynamicProperties()
146 Ветка препроцессора — #if WITH_EDITOR
147   Объявляет — FStaticMeshSceneProxyDesc& SceneProxyDesc = GetStaticMeshSceneProxyDesc();
149   Объявляет — FMassRenderISMFragment& RenderISMFragment = GetMutableRenderISMFragment();
150   Записывает в SceneProxyDesc.bHasPerInstanceHitProxies значение RenderISMFragment.PerInstanceHitProxy.Num() > 0
```

<a id="sym-1457794"></a>

## FMassISMRenderStateHelper::GetSceneProxyDesc

Source/Runtime/Mass/MassEngine/Private/Mesh/MassISMRenderStateHelper.cpp, строка 154 · function

```
FPrimitiveSceneProxyDesc & FMassISMRenderStateHelper::GetSceneProxyDesc()
```

Возвращает результат GetStaticMeshSceneProxyDesc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 154–157

```
156 Возвращает GetStaticMeshSceneProxyDesc()
```

<a id="sym-1457795"></a>

## FMassISMRenderStateHelper::GetSceneProxyDesc

Source/Runtime/Mass/MassEngine/Private/Mesh/MassISMRenderStateHelper.cpp, строка 159 · function

```
const FPrimitiveSceneProxyDesc & FMassISMRenderStateHelper::GetSceneProxyDesc() const
```

Возвращает результат GetStaticMeshSceneProxyDesc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 159–162

```
161 Возвращает GetStaticMeshSceneProxyDesc()
```

<a id="sym-1457796"></a>

## FMassISMRenderStateHelper::GetStaticMeshSceneProxyDesc

Source/Runtime/Mass/MassEngine/Private/Mesh/MassISMRenderStateHelper.cpp, строка 164 · function

```
FStaticMeshSceneProxyDesc & FMassISMRenderStateHelper::GetStaticMeshSceneProxyDesc()
```

Границы Ctags · строки 164–169

```
166 Объявляет — FMassRenderISMFragment& RenderISMFragment = GetMutableRenderISMFragment();
167 Вызывает checkf(RenderISMFragment.InstancedStaticMeshSceneProxyDesc, TEXT("Expecting a valid scene proxy desc"))
168 Возвращает *RenderISMFragment.InstancedStaticMeshSceneProxyDesc
```

<a id="sym-1457797"></a>

## FMassISMRenderStateHelper::GetStaticMeshSceneProxyDesc

Source/Runtime/Mass/MassEngine/Private/Mesh/MassISMRenderStateHelper.cpp, строка 171 · function

```
const FStaticMeshSceneProxyDesc & FMassISMRenderStateHelper::GetStaticMeshSceneProxyDesc() const
```

Границы Ctags · строки 171–176

```
173 Объявляет — const FMassRenderISMFragment& RenderISMFragment = GetRenderISMFragment();
174 Вызывает checkf(RenderISMFragment.InstancedStaticMeshSceneProxyDesc, TEXT("Expecting a valid scene proxy desc"))
175 Возвращает *RenderISMFragment.InstancedStaticMeshSceneProxyDesc
```

<a id="sym-1457798"></a>

## FMassISMRenderStateHelper::FMassISMRenderStateHelper

Source/Runtime/Mass/MassEngine/Private/Mesh/MassISMRenderStateHelper.h, строка 18 · prototype

```
FMassISMRenderStateHelper::FMassISMRenderStateHelper(FMassEntityHandle InEntityHandle,TNotNull<FMassEntityManager * > InEntityManager,const FMassRenderPrimitiveFragment & RenderPrimitiveFragment,const FMassOverrideMaterialsFragment * OverrideMaterialsFragment,const FMassRenderISMFragment & RenderStaticMeshFragment)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457786)

<a id="sym-1457799"></a>

## FMassISMRenderStateHelper::~FMassISMRenderStateHelper

Source/Runtime/Mass/MassEngine/Private/Mesh/MassISMRenderStateHelper.h, строка 19 · prototype

```
FMassISMRenderStateHelper::~FMassISMRenderStateHelper()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1457800"></a>

## FMassISMRenderStateHelper::GetSceneProxyDesc

Source/Runtime/Mass/MassEngine/Private/Mesh/MassISMRenderStateHelper.h, строка 23 · prototype

```
FPrimitiveSceneProxyDesc & FMassISMRenderStateHelper::GetSceneProxyDesc()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457794)

Комментарий исходника

```
~ Begin FMassPrimitiveRenderStateHelper interface
```

<a id="sym-1457801"></a>

## FMassISMRenderStateHelper::GetSceneProxyDesc

Source/Runtime/Mass/MassEngine/Private/Mesh/MassISMRenderStateHelper.h, строка 24 · prototype

```
const FPrimitiveSceneProxyDesc & FMassISMRenderStateHelper::GetSceneProxyDesc() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457795)

<a id="sym-1457802"></a>

## FMassISMRenderStateHelper::ResetSceneProxyDescUnsupportedProperties

Source/Runtime/Mass/MassEngine/Private/Mesh/MassISMRenderStateHelper.h, строка 25 · prototype

```
void FMassISMRenderStateHelper::ResetSceneProxyDescUnsupportedProperties()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457787)

<a id="sym-1457803"></a>

## FMassISMRenderStateHelper::GetStaticMeshSceneProxyDesc

Source/Runtime/Mass/MassEngine/Private/Mesh/MassISMRenderStateHelper.h, строка 29 · prototype

```
FStaticMeshSceneProxyDesc & FMassISMRenderStateHelper::GetStaticMeshSceneProxyDesc()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457796)

Комментарий исходника

```
~ Begin FMassBaseStaticMeshRenderStateHelper interface
```

<a id="sym-1457804"></a>

## FMassISMRenderStateHelper::GetStaticMeshSceneProxyDesc

Source/Runtime/Mass/MassEngine/Private/Mesh/MassISMRenderStateHelper.h, строка 30 · prototype

```
const FStaticMeshSceneProxyDesc & FMassISMRenderStateHelper::GetStaticMeshSceneProxyDesc() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457797)

<a id="sym-1457805"></a>

## FMassISMRenderStateHelper::CreateStaticMeshSceneProxy

Source/Runtime/Mass/MassEngine/Private/Mesh/MassISMRenderStateHelper.h, строка 31 · prototype

```
FPrimitiveSceneProxy * FMassISMRenderStateHelper::CreateStaticMeshSceneProxy(const Nanite::FMaterialAudit & NaniteMaterials,bool bCreateNanite)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457789)

<a id="sym-1457806"></a>

## FMassISMRenderStateHelper::CollectPSOPrecacheData

Source/Runtime/Mass/MassEngine/Private/Mesh/MassISMRenderStateHelper.h, строка 33 · prototype

```
void FMassISMRenderStateHelper::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457790)

<a id="sym-1457807"></a>

## FMassISMRenderStateHelper::BuildInstanceData

Source/Runtime/Mass/MassEngine/Private/Mesh/MassISMRenderStateHelper.h, строка 37 · prototype

```
TSharedPtr<FInstanceDataSceneProxy,ESPMode::ThreadSafe> & FMassISMRenderStateHelper::BuildInstanceData()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457788)

<a id="sym-1457808"></a>

## FMassISMRenderStateHelper::GetRenderISMFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassISMRenderStateHelper.h, строка 39 · prototype

```
const FMassRenderISMFragment & FMassISMRenderStateHelper::GetRenderISMFragment() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457791)

<a id="sym-1457809"></a>

## FMassISMRenderStateHelper::GetMutableRenderISMFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassISMRenderStateHelper.h, строка 40 · prototype

```
FMassRenderISMFragment & FMassISMRenderStateHelper::GetMutableRenderISMFragment()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457792)

<a id="sym-1457810"></a>

## FMassISMRenderStateHelper::InitializeSceneProxyDescDynamicProperties

Source/Runtime/Mass/MassEngine/Private/Mesh/MassISMRenderStateHelper.h, строка 44 · prototype

```
void FMassISMRenderStateHelper::InitializeSceneProxyDescDynamicProperties()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457793)

<a id="sym-1457811"></a>

## FMassMeshRenderStateHelper::FMassMeshRenderStateHelper

Source/Runtime/Mass/MassEngine/Private/Mesh/MassMeshRenderStateHelper.cpp, строка 9 · function

```
FMassMeshRenderStateHelper::FMassMeshRenderStateHelper(FMassEntityHandle InEntityHandle,TNotNull<FMassEntityManager * > InEntityManager,const FMassRenderPrimitiveFragment & RenderPrimitiveFragment,const FMassOverrideMaterialsFragment * OverrideMaterialsFragment)
```

AST · строки 9–12

```
10 Инициализирует — : Super(InEntityHandle, InEntityManager, RenderPrimitiveFragment)
11 Пустое тело функции.
```

<a id="sym-1457812"></a>

## FMassMeshRenderStateHelper::GetMaterialSlotsOverlayMaterial

Source/Runtime/Mass/MassEngine/Private/Mesh/MassMeshRenderStateHelper.cpp, строка 14 · function

```
void FMassMeshRenderStateHelper::GetMaterialSlotsOverlayMaterial(TArray<TObjectPtr<UMaterialInterface>> & OutMaterialSlotOverlayMaterials) const
```

Передаёт управление FMeshComponentHelper::GetMaterialSlotsOverlayMaterial с аргументами *this, OutMaterialSlotOverlayMaterials. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает FMeshComponentHelper::GetMaterialSlotsOverlayMaterial(*this, OutMaterialSlotOverlayMaterials)
```

<a id="sym-1457813"></a>

## FMassMeshRenderStateHelper::GetMaterialRelevance

Source/Runtime/Mass/MassEngine/Private/Mesh/MassMeshRenderStateHelper.cpp, строка 19 · function

```
FMaterialRelevance FMassMeshRenderStateHelper::GetMaterialRelevance(EShaderPlatform InShaderPlatform) const
```

Возвращает результат FMeshComponentHelper::GetMaterialRelevance с аргументами *this, InShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FMeshComponentHelper::GetMaterialRelevance(*this, InShaderPlatform)
```

<a id="sym-1457814"></a>

## FMassMeshRenderStateHelper::GetOverrideMaterialsFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassMeshRenderStateHelper.cpp, строка 24 · function

```
const FMassOverrideMaterialsFragment * FMassMeshRenderStateHelper::GetOverrideMaterialsFragment() const
```

AST · строки 24–27

```
26 Возвращает GetEntityManager().GetConstSharedFragmentDataPtr<FMassOverrideMaterialsFragment>(EntityHandle)
```

<a id="sym-1457815"></a>

## FMassMeshRenderStateHelper::GetMeshFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassMeshRenderStateHelper.cpp, строка 29 · function

```
const FMassVisualizationMeshFragment & FMassMeshRenderStateHelper::GetMeshFragment() const
```

Границы Ctags · строки 29–32

```
31 Возвращает GetEntityManager().GetConstSharedFragmentDataChecked<FMassVisualizationMeshFragment>(EntityHandle)
```

<a id="sym-1457816"></a>

## FMassMeshRenderStateHelper::GetEditorMeshFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassMeshRenderStateHelper.cpp, строка 35 · function

```
const FMassEditorVisualizationMeshFragment * FMassMeshRenderStateHelper::GetEditorMeshFragment() const
```

AST · строки 35–38

```
37 Возвращает GetEntityManager().GetConstSharedFragmentDataPtr<FMassEditorVisualizationMeshFragment>(EntityHandle)
```

<a id="sym-1457817"></a>

## FMassMeshRenderStateHelper::GetOverrideMaterials

Source/Runtime/Mass/MassEngine/Private/Mesh/MassMeshRenderStateHelper.cpp, строка 41 · function

```
TConstArrayView<TObjectPtr<UMaterialInterface>> FMassMeshRenderStateHelper::GetOverrideMaterials() const
```

AST · строки 41–48

```
43 Если (const FMassOverrideMaterialsFragment* OverrideMaterialFragment = GetOverrideMaterialsFragment())
45   Возвращает OverrideMaterialFragment->OverrideMaterials
47 Возвращает TConstArrayView<TObjectPtr<UMaterialInterface>>()
```

<a id="sym-1457818"></a>

## FMassMeshRenderStateHelper::FMassMeshRenderStateHelper

Source/Runtime/Mass/MassEngine/Private/Mesh/MassMeshRenderStateHelper.h, строка 21 · prototype

```
FMassMeshRenderStateHelper::FMassMeshRenderStateHelper(FMassEntityHandle InEntityHandle,TNotNull<FMassEntityManager * > InEntityManager,const FMassRenderPrimitiveFragment & RenderPrimitiveFragment,const FMassOverrideMaterialsFragment * OverrideMaterialsFragment)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457811)

<a id="sym-1457819"></a>

## FMassMeshRenderStateHelper::~FMassMeshRenderStateHelper

Source/Runtime/Mass/MassEngine/Private/Mesh/MassMeshRenderStateHelper.h, строка 22 · prototype

```
FMassMeshRenderStateHelper::~FMassMeshRenderStateHelper()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1457820"></a>

## FMassMeshRenderStateHelper::GetMaterialRelevance

Source/Runtime/Mass/MassEngine/Private/Mesh/MassMeshRenderStateHelper.h, строка 24 · prototype

```
FMaterialRelevance FMassMeshRenderStateHelper::GetMaterialRelevance(EShaderPlatform InShaderPlatform) const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457813)

<a id="sym-1457821"></a>

## FMassMeshRenderStateHelper::GetMaterialSlotsOverlayMaterial

Source/Runtime/Mass/MassEngine/Private/Mesh/MassMeshRenderStateHelper.h, строка 26 · prototype

```
void FMassMeshRenderStateHelper::GetMaterialSlotsOverlayMaterial(TArray<TObjectPtr<UMaterialInterface>> & OutMaterialSlotOverlayMaterials) const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457812)

<a id="sym-1457822"></a>

## FMassMeshRenderStateHelper::GetDefaultMaterialSlotsOverlayMaterial

Source/Runtime/Mass/MassEngine/Private/Mesh/MassMeshRenderStateHelper.h, строка 29 · prototype

```
void FMassMeshRenderStateHelper::GetDefaultMaterialSlotsOverlayMaterial(TArray<TObjectPtr<UMaterialInterface>> & AssetMaterialSlotOverlayMaterials) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457823"></a>

## FMassMeshRenderStateHelper::GetComponentMaterialSlotsOverlayMaterial

Source/Runtime/Mass/MassEngine/Private/Mesh/MassMeshRenderStateHelper.h, строка 31 · prototype

```
const TArray<TObjectPtr<UMaterialInterface>> & FMassMeshRenderStateHelper::GetComponentMaterialSlotsOverlayMaterial() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457824"></a>

## FMassMeshRenderStateHelper::GetOverlayMaterial

Source/Runtime/Mass/MassEngine/Private/Mesh/MassMeshRenderStateHelper.h, строка 32 · prototype

```
UMaterialInterface * FMassMeshRenderStateHelper::GetOverlayMaterial() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457825"></a>

## FMassMeshRenderStateHelper::GetOverrideMaterialsFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassMeshRenderStateHelper.h, строка 34 · prototype

```
const FMassOverrideMaterialsFragment * FMassMeshRenderStateHelper::GetOverrideMaterialsFragment() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457814)

<a id="sym-1457826"></a>

## FMassMeshRenderStateHelper::GetMeshFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassMeshRenderStateHelper.h, строка 35 · prototype

```
const FMassVisualizationMeshFragment & FMassMeshRenderStateHelper::GetMeshFragment() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457815)

<a id="sym-1457827"></a>

## FMassMeshRenderStateHelper::GetEditorMeshFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassMeshRenderStateHelper.h, строка 37 · prototype

```
const FMassEditorVisualizationMeshFragment * FMassMeshRenderStateHelper::GetEditorMeshFragment() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457816)

<a id="sym-1457828"></a>

## FMassMeshRenderStateHelper::GetOverrideMaterials

Source/Runtime/Mass/MassEngine/Private/Mesh/MassMeshRenderStateHelper.h, строка 40 · prototype

```
TConstArrayView<TObjectPtr<UMaterialInterface>> FMassMeshRenderStateHelper::GetOverrideMaterials() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457817)

<a id="sym-1457829"></a>

## FMassPrimitiveRenderStateHelper::FMassPrimitiveRenderStateHelper

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 24 · function

```
FMassPrimitiveRenderStateHelper::FMassPrimitiveRenderStateHelper(FMassEntityHandle InEntityHandle,TNotNull<FMassEntityManager * > InEntityManager,const FMassRenderPrimitiveFragment & RenderPrimitiveFragment)
```

AST · строки 24–29

```
25 Инициализирует — : Super(InEntityHandle, InEntityManager)
28 Записывает в CustomPrimitiveData значение RenderPrimitiveFragment.CustomPrimitiveData
```

<a id="sym-1457830"></a>

## FMassPrimitiveRenderStateHelper::GetRenderPrimitiveFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 31 · function

```
const FMassRenderPrimitiveFragment & FMassPrimitiveRenderStateHelper::GetRenderPrimitiveFragment() const
```

Границы Ctags · строки 31–34

```
33 Возвращает GetEntityManager().GetFragmentDataChecked<FMassRenderPrimitiveFragment>(EntityHandle)
```

<a id="sym-1457831"></a>

## FMassPrimitiveRenderStateHelper::GetMutableRenderPrimitiveFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 36 · function

```
FMassRenderPrimitiveFragment & FMassPrimitiveRenderStateHelper::GetMutableRenderPrimitiveFragment()
```

Границы Ctags · строки 36–39

```
38 Возвращает GetEntityManager().GetFragmentDataChecked<FMassRenderPrimitiveFragment>(EntityHandle)
```

<a id="sym-1457832"></a>

## FMassPrimitiveRenderStateHelper::ResetSceneProxyDescUnsupportedProperties

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 41 · function

```
void FMassPrimitiveRenderStateHelper::ResetSceneProxyDescUnsupportedProperties()
```

AST · строки 41–79

```
44 Объявляет — FPrimitiveSceneProxyDesc& SceneProxyDesc = GetSceneProxyDesc();
47 Записывает в SceneProxyDesc.bUseEditorCompositing значение false
48 Записывает в SceneProxyDesc.bIsBeingMovedByEditor значение false
52 Записывает в SceneProxyDesc.bWantsEditorEffects значение false
53 Записывает в SceneProxyDesc.bIsHiddenEd значение false
54 Записывает в SceneProxyDesc.bIsOwnerEditorOnly значение false
55 Ветка препроцессора — #if WITH_EDITOR
56   Записывает в SceneProxyDesc.bIsOwnedByFoliage значение false
58 Записывает в SceneProxyDesc.HiddenEditorViews значение 0
59 Ветка препроцессора — #if WITH_EDITOR
60   Записывает в SceneProxyDesc.OverlayColor значение FColor(EForceInit::ForceInitToZero)
62 Записывает в SceneProxyDesc.Component значение nullptr
65 Записывает в SceneProxyDesc.ComponentId значение FPrimitiveComponentId()
66 Записывает в SceneProxyDesc.StatId значение TStatId()
67 Записывает в SceneProxyDesc.Owner значение nullptr
68 Записывает в SceneProxyDesc.World значение nullptr
69 Записывает в SceneProxyDesc.CustomPrimitiveData значение nullptr
70 Записывает в SceneProxyDesc.Scene значение nullptr
71 Записывает в SceneProxyDesc.PrimitiveComponentInterface значение nullptr
72 Записывает в SceneProxyDesc.FeatureLevel значение ERHIFeatureLevel::Num
73 Записывает в SceneProxyDesc.RuntimeVirtualTextures значение TArrayView<URuntimeVirtualTexture*>()
74 Записывает в SceneProxyDesc.bIsVisible значение false
75 Записывает в SceneProxyDesc.bUsePSOPrecacheFallbackMaterial значение false
76 Ветка препроцессора — #if MESH_DRAW_COMMAND_STATS
77   Записывает в SceneProxyDesc.MeshDrawCommandStatsCategory значение NAME_None
```

<a id="sym-1457833"></a>

## FMassPrimitiveRenderStateHelper::IsDrawnInGame

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 81 · function

```
bool FMassPrimitiveRenderStateHelper::IsDrawnInGame() const
```

AST · строки 81–86

```
85 Возвращает GetSceneProxyDesc().bIsVisible && !GetSceneProxyDesc().bIsHidden
```

<a id="sym-1457834"></a>

## FMassPrimitiveRenderStateHelper::GetMobility

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 88 · function

```
EComponentMobility::Type FMassPrimitiveRenderStateHelper::GetMobility() const
```

AST · строки 88–91

```
90 Возвращает GetSceneProxyDesc().Mobility
```

<a id="sym-1457835"></a>

## FMassPrimitiveRenderStateHelper::UpdateVisibility

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 93 · function

```
void FMassPrimitiveRenderStateHelper::UpdateVisibility()
```

AST · строки 93–100

```
95 Объявляет — const FMassRenderPrimitiveFragment& RenderPrimitiveFragment = GetRenderPrimitiveFragment();
98 Объявляет — FPrimitiveSceneProxyDesc& SceneProxyDesc = GetSceneProxyDesc();
99 Записывает в SceneProxyDesc.bIsVisible значение RenderPrimitiveFragment.bIsVisible
```

<a id="sym-1457836"></a>

## FMassPrimitiveRenderStateHelper::UpdateTransform

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 102 · function

```
void FMassPrimitiveRenderStateHelper::UpdateTransform()
```

AST · строки 102–115

```
104 Объявляет — FMassRenderPrimitiveFragment& RenderPrimitiveFragment = GetMutableRenderPrimitiveFragment();
106 Объявляет — FSceneInterface* Scene = GetScene();
107 Вызывает checkf(Scene, TEXT("Expecting a scene if this method is called"))
109 Записывает в SceneDesc.RenderMatrix значение GetRenderMatrix()
110 Записывает в SceneDesc.AttachmentRootPosition значение GetTransform().GetTranslation()
111 Записывает в SceneDesc.LocalBounds значение RenderPrimitiveFragment.LocalBounds
112 Записывает в SceneDesc.Bounds значение GetBounds()
114 Вызывает Scene->UpdatePrimitiveTransform(&SceneDesc)
```

<a id="sym-1457837"></a>

## FMassPrimitiveRenderStateHelper::UpdateSelection

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 118 · function

```
void FMassPrimitiveRenderStateHelper::UpdateSelection()
```

AST · строки 118–125

```
120 Объявляет — FPrimitiveSceneProxyDesc& SceneProxyDesc = GetSceneProxyDesc();
121 Если (PrimitiveSceneData.SceneProxy)
123   Вызывает PrimitiveSceneData.SceneProxy->SetSelection_GameThread(SceneProxyDesc.ShouldRenderSelected())
```

<a id="sym-1457838"></a>

## FMassPrimitiveRenderStateHelper::UpdateLevelInstanceEditingState

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 127 · function

```
void FMassPrimitiveRenderStateHelper::UpdateLevelInstanceEditingState()
```

AST · строки 127–134

```
129 Объявляет — FPrimitiveSceneProxyDesc& SceneProxyDesc = GetSceneProxyDesc();
130 Если (PrimitiveSceneData.SceneProxy)
132   Вызывает PrimitiveSceneData.SceneProxy->SetLevelInstanceEditingState_GameThread(SceneProxyDesc.GetLevelInstanceEditingState())
```

<a id="sym-1457839"></a>

## FMassPrimitiveRenderStateHelper::InitializeSceneProxyDescDynamicProperties

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 137 · function

```
void FMassPrimitiveRenderStateHelper::InitializeSceneProxyDescDynamicProperties()
```

AST · строки 137–168

```
139 Вызывает check(GetWorld())
140 Вызывает check(GetScene())
142 Вызывает ResetSceneProxyDescUnsupportedProperties()
145 Объявляет — FPrimitiveSceneProxyDesc& SceneProxyDesc = GetSceneProxyDesc();
146 Записывает в SceneProxyDesc.ComponentId значение GetPrimitiveSceneId()
147 Объявляет — UObject const* AdditionalStatObjectPtr = AdditionalStatObject();
148 Записывает в SceneProxyDesc.StatId значение AdditionalStatObjectPtr ? AdditionalStatObjectPtr->GetStatID(true) : TStatId()
149 Записывает в SceneProxyDesc.Owner значение GetOwner()
150 Ветка препроцессора — #if !WITH_STATE_STREAM
151   Записывает в SceneProxyDesc.World значение GetWorld()
152   Ветка препроцессора — #else
153     Записывает в SceneProxyDesc.World значение nullptr
155 Записывает в SceneProxyDesc.CustomPrimitiveData значение &CustomPrimitiveData
156 Записывает в SceneProxyDesc.Scene значение GetScene()
157 Записывает в SceneProxyDesc.PrimitiveComponentInterface значение this
158 Записывает в SceneProxyDesc.FeatureLevel значение SceneProxyDesc.Scene->GetFeatureLevel()
159 Объявляет — TConstArrayView<URuntimeVirtualTexture*> RuntimeVirtualTextures = GetRuntimeVirtualTextures();
160 Записывает в SceneProxyDesc.RuntimeVirtualTextures значение (TArrayView<URuntimeVirtualTexture*>&)RuntimeVirtualTextures
161 Записывает в SceneProxyDesc.bUsePSOPrecacheFallbackMaterial значение UsePSOPrecacheFallbackMaterial()
162 Ветка препроцессора — #if MESH_DRAW_COMMAND_STATS
163   Объявляет — static FName NAME_FastGeoPrimitiveComponent(TEXT("FastGeoPrimitiveComponent"));
164   Записывает в SceneProxyDesc.MeshDrawCommandStatsCategory значение NAME_FastGeoPrimitiveComponent
167 Вызывает UpdateVisibility()
```

<a id="sym-1457840"></a>

## FMassPrimitiveRenderStateHelper::BuildSceneDesc

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 170 · function

```
FPrimitiveSceneDesc FMassPrimitiveRenderStateHelper::BuildSceneDesc()
```

AST · строки 170–190

```
172 Объявляет — FMassRenderPrimitiveFragment& RenderPrimitiveFragment = GetMutableRenderPrimitiveFragment();
174 Вызывает check(GetSceneProxy())
176 Объявляет — FPrimitiveSceneProxyDesc& SceneProxyDesc = GetSceneProxyDesc();
177 Записывает в SceneDesc.SceneProxy значение GetSceneProxy()
178 Записывает в SceneDesc.ProxyDesc значение &SceneProxyDesc
179 Записывает в SceneDesc.PrimitiveSceneData значение &PrimitiveSceneData
180 Ветка препроцессора — #if WITH_EDITOR
181   Записывает в SceneDesc.PrimitiveComponentInterface значение this
183 Записывает в SceneDesc.RenderMatrix значение GetRenderMatrix()
184 Записывает в SceneDesc.AttachmentRootPosition значение GetTransform().GetTranslation()
185 Записывает в SceneDesc.LocalBounds значение RenderPrimitiveFragment.LocalBounds
186 Записывает в SceneDesc.Bounds значение GetBounds()
187 Записывает в SceneDesc.Mobility значение SceneProxyDesc.Mobility
189 Возвращает SceneDesc
```

<a id="sym-1457841"></a>

## FMassPrimitiveRenderStateHelper::CreateRenderState

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 192 · function

```
void FMassPrimitiveRenderStateHelper::CreateRenderState(FRegisterComponentContext * Context)
```

AST · строки 192–224

```
195 Вызывает check(ProxyState == EProxyCreationState::None)
196 Записывает в ProxyState значение EProxyCreationState::Creating
197 Записывает в bRenderStateDirty значение false
199 Ветка препроцессора — #if WITH_EDITOR
200   Вызывает NotifyRenderStateChanged()
203 Объявляет — FSceneInterface* Scene = GetScene();
204 Вызывает check(Scene)
206 Объявляет — ESceneProxyCreationError Error = ESceneProxyCreationError::None;
207 Если (FPrimitiveSceneProxy* SceneProxy = CreateSceneProxy(&Error))
210   Вызывает check(GetSceneProxy())
211   Объявляет — FPrimitiveSceneDesc Desc = BuildSceneDesc();
212   Вызывает Scene->AddPrimitive(&Desc)
214   Записывает в ProxyState значение EProxyCreationState::Created
216 Иначе
216   Если (Error == ESceneProxyCreationError::WaitingPSOs)
218     Записывает в ProxyState значение EProxyCreationState::Delayed
220   Иначе
222     Записывает в ProxyState значение EProxyCreationState::None
```

<a id="sym-1457842"></a>

## FMassPrimitiveRenderStateHelper::GetName

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 226 · function

```
FString FMassPrimitiveRenderStateHelper::GetName() const
```

AST · строки 226–229

```
228 Возвращает GetNameSafe(GetEntityManager().GetOwner())
```

<a id="sym-1457843"></a>

## FMassPrimitiveRenderStateHelper::GetFullName

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 231 · function

```
FString FMassPrimitiveRenderStateHelper::GetFullName() const
```

AST · строки 231–234

```
233 Возвращает GetFullNameSafe(GetEntityManager().GetOwner())
```

<a id="sym-1457844"></a>

## FMassPrimitiveRenderStateHelper::DestroyRenderState

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 236 · function

```
void FMassPrimitiveRenderStateHelper::DestroyRenderState(FMassDestroyRenderStateContext * Context)
```

AST · строки 236–263

```
239 Если (GetSceneProxy())
241   Объявляет — FSceneInterface* Scene = GetScene();
242   Вызывает check(Scene)
244   Вызывает check(ProxyState == EProxyCreationState::Created)
246   Вызывает FMassDestroyRenderStateContext::DestroyProxy(Context, GetSceneProxy(), Scene)
248   Записывает в PrimitiveSceneData.SceneProxy значение nullptr
250   Записывает в ProxyState значение EProxyCreationState::None
252   Записывает в bRenderStateDirty значение false
254   Ветка препроцессора — #if WITH_EDITOR
255     Вызывает NotifyRenderStateChanged()
258 Иначе
260   Вызывает check(ProxyState == EProxyCreationState::None || ProxyState == EProxyCreationState::Delayed)
261   Записывает в ProxyState значение EProxyCreationState::None
```

<a id="sym-1457845"></a>

## FMassPrimitiveRenderStateHelper::NotifyRenderStateChanged

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 266 · function

```
void FMassPrimitiveRenderStateHelper::NotifyRenderStateChanged()
```

Передаёт управление FObjectCacheEventSink::NotifyRenderStateChanged_Concurrent с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 266–269

```
268 Вызывает FObjectCacheEventSink::NotifyRenderStateChanged_Concurrent(this)
```

<a id="sym-1457846"></a>

## FMassPrimitiveRenderStateHelper::IsRenderStateDirty

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 272 · function

```
bool FMassPrimitiveRenderStateHelper::IsRenderStateDirty() const
```

Возвращает результат Super::IsRenderStateDirty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает Super::IsRenderStateDirty()
```

<a id="sym-1457847"></a>

## FMassPrimitiveRenderStateHelper::IsRenderStateCreated

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 277 · function

```
bool FMassPrimitiveRenderStateHelper::IsRenderStateCreated() const
```

Возвращает результат Super::IsRenderStateCreated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–280

```
279 Возвращает Super::IsRenderStateCreated()
```

<a id="sym-1457848"></a>

## FMassPrimitiveRenderStateHelper::ShouldCreateRenderState

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 282 · function

```
bool FMassPrimitiveRenderStateHelper::ShouldCreateRenderState() const
```

AST · строки 282–301

```
284 Объявляет — const FMassRenderPrimitiveFragment& RenderPrimitiveFragment = GetRenderPrimitiveFragment();
286 Если (!FApp::CanEverRender())
288   Возвращает false
292 Объявляет — const bool bDetailModeAllowsRendering = RenderPrimitiveFragment.DetailMode <= GetCachedScalabilityCVars().DetailMode;
293 Если (!bDetailModeAllowsRendering)
295   Возвращает false
298 Объявляет — const FPrimitiveSceneProxyDesc& SceneProxyDesc = GetSceneProxyDesc();
299 Объявляет — const bool bShouldCreateRenderState = (RenderPrimitiveFragment.bIsVisible && !SceneProxyDesc.bIsHidden) || SceneProxyDesc.bCastHiddenShadow || SceneProxyDesc.bAffectIndirectLightingWhileHidden || SceneProxyDesc.bRayTracingFarField;
300 Возвращает bShouldCreateRenderState
```

<a id="sym-1457849"></a>

## FMassPrimitiveRenderStateHelper::IsRegistered

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 303 · function

```
bool FMassPrimitiveRenderStateHelper::IsRegistered() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 303–307

```
306 Возвращает true
```

<a id="sym-1457850"></a>

## FMassPrimitiveRenderStateHelper::IsUnreachable

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 309 · function

```
bool FMassPrimitiveRenderStateHelper::IsUnreachable() const
```

AST · строки 309–313

```
311 Объявляет — const UObject* OwnerPtr = GetEntityManager().GetOwner();
312 Возвращает !OwnerPtr || OwnerPtr->IsUnreachable()
```

<a id="sym-1457851"></a>

## FMassPrimitiveRenderStateHelper::IsStaticMobility

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 315 · function

```
bool FMassPrimitiveRenderStateHelper::IsStaticMobility() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 315–318

```
317 Возвращает true
```

<a id="sym-1457852"></a>

## FMassPrimitiveRenderStateHelper::IsMipStreamingForced

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 320 · function

```
bool FMassPrimitiveRenderStateHelper::IsMipStreamingForced() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 320–323

```
322 Возвращает false
```

<a id="sym-1457853"></a>

## FMassPrimitiveRenderStateHelper::GetWorld

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 325 · function

```
UWorld * FMassPrimitiveRenderStateHelper::GetWorld() const
```

Возвращает результат Super::GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает Super::GetWorld()
```

<a id="sym-1457854"></a>

## FMassPrimitiveRenderStateHelper::GetScene

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 330 · function

```
FSceneInterface * FMassPrimitiveRenderStateHelper::GetScene() const
```

Возвращает результат Super::GetScene без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает Super::GetScene()
```

<a id="sym-1457855"></a>

## FMassPrimitiveRenderStateHelper::GetRuntimeVirtualTextures

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 335 · function

```
TConstArrayView<URuntimeVirtualTexture * > FMassPrimitiveRenderStateHelper::GetRuntimeVirtualTextures() const
```

AST · строки 335–339

```
337 Объявляет — const FMassRenderPrimitiveFragment& RenderPrimitiveFragment = GetRenderPrimitiveFragment();
338 Возвращает RenderPrimitiveFragment.RuntimeVirtualTextures
```

<a id="sym-1457856"></a>

## FMassPrimitiveRenderStateHelper::IsFirstPersonRelevant

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 341 · function

```
bool FMassPrimitiveRenderStateHelper::IsFirstPersonRelevant() const
```

AST · строки 341–344

```
343 Возвращает GetSceneProxyDesc().IsFirstPersonRelevant()
```

<a id="sym-1457857"></a>

## FMassPrimitiveRenderStateHelper::GetPrimitiveSceneId

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 346 · function

```
FPrimitiveComponentId FMassPrimitiveRenderStateHelper::GetPrimitiveSceneId() const
```

AST · строки 346–349

```
348 Возвращает PrimitiveSceneData.PrimitiveSceneId
```

<a id="sym-1457858"></a>

## FMassPrimitiveRenderStateHelper::GetSceneProxy

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 351 · function

```
FPrimitiveSceneProxy * FMassPrimitiveRenderStateHelper::GetSceneProxy() const
```

AST · строки 351–354

```
353 Возвращает PrimitiveSceneData.SceneProxy
```

<a id="sym-1457859"></a>

## FMassPrimitiveRenderStateHelper::MarkRenderStateDirty

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 356 · function

```
void FMassPrimitiveRenderStateHelper::MarkRenderStateDirty()
```

Передаёт управление Super::MarkRenderStateDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 356–359

```
358 Вызывает Super::MarkRenderStateDirty()
```

<a id="sym-1457860"></a>

## FMassPrimitiveRenderStateHelper::DestroyRenderState

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 361 · function

```
void FMassPrimitiveRenderStateHelper::DestroyRenderState()
```

Передаёт управление DestroyRenderState с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 361–364

```
363 Вызывает DestroyRenderState(nullptr)
```

<a id="sym-1457861"></a>

## FMassPrimitiveRenderStateHelper::GetTransform

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 366 · function

```
FTransform FMassPrimitiveRenderStateHelper::GetTransform() const
```

AST · строки 366–370

```
368 Объявляет — const FTransformFragment& TransformFragment = GetEntityManager().GetFragmentDataChecked<FTransformFragment>(EntityHandle);
369 Возвращает TransformFragment.GetTransform()
```

<a id="sym-1457862"></a>

## FMassPrimitiveRenderStateHelper::GetBounds

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 372 · function

```
const FBoxSphereBounds & FMassPrimitiveRenderStateHelper::GetBounds() const
```

Границы Ctags · строки 372–376

```
374 Объявляет — const FMassRenderPrimitiveFragment& RenderPrimitiveFragment = GetRenderPrimitiveFragment();
375 Возвращает RenderPrimitiveFragment.WorldBounds
```

<a id="sym-1457863"></a>

## FMassPrimitiveRenderStateHelper::GetPrimitiveStats

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 378 · function

```
void FMassPrimitiveRenderStateHelper::GetPrimitiveStats(FPrimitiveStats & PrimitiveStats) const
```

AST · строки 378–380

```
379 Пустое тело функции.
```

<a id="sym-1457864"></a>

## FMassPrimitiveRenderStateHelper::GetUObject

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 382 · function

```
UObject * FMassPrimitiveRenderStateHelper::GetUObject()
```

AST · строки 382–385

```
384 Возвращает GetEntityManager().GetOwner()
```

<a id="sym-1457865"></a>

## FMassPrimitiveRenderStateHelper::GetUObject

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 387 · function

```
const UObject * FMassPrimitiveRenderStateHelper::GetUObject() const
```

AST · строки 387–390

```
389 Возвращает GetEntityManager().GetOwner()
```

<a id="sym-1457866"></a>

## FMassPrimitiveRenderStateHelper::GetRenderMatrix

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 392 · function

```
FMatrix FMassPrimitiveRenderStateHelper::GetRenderMatrix() const
```

AST · строки 392–395

```
394 Возвращает GetTransform().ToMatrixWithScale()
```

<a id="sym-1457867"></a>

## FMassPrimitiveRenderStateHelper::GetLastRenderTimeOnScreen

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 397 · function

```
float FMassPrimitiveRenderStateHelper::GetLastRenderTimeOnScreen() const
```

Возвращает результат PrimitiveSceneData.GetLastRenderTimeOnScreen без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–400

```
399 Возвращает PrimitiveSceneData.GetLastRenderTimeOnScreen()
```

<a id="sym-1457868"></a>

## FMassPrimitiveRenderStateHelper::SetCollisionEnabled

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 402 · function

```
void FMassPrimitiveRenderStateHelper::SetCollisionEnabled(bool bInCollisionEnabled)
```

AST · строки 402–406

```
404 Объявляет — FPrimitiveSceneProxyDesc& SceneProxyDesc = GetSceneProxyDesc();
405 Записывает в SceneProxyDesc.bCollisionEnabled значение bInCollisionEnabled
```

<a id="sym-1457869"></a>

## FMassPrimitiveRenderStateHelper::OnPrecacheFinished

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 409 · function

```
void FMassPrimitiveRenderStateHelper::OnPrecacheFinished(int32 JobSetThatJustCompleted)
```

AST · строки 409–415

```
411 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_PSOPrecacheFinishedTask)
412 Объявляет — int32 CurrJobSetCompleted = LatestPSOPrecacheJobSetCompleted.load();
413 Цикл с условием — while (CurrJobSetCompleted < JobSetThatJustCompleted && !LatestPSOPrecacheJobSetCompleted.compare_exchange_weak(CurrJobSetCompleted, JobSetThatJustCompleted))
414 Вызывает MarkRenderStateDirty()
```

<a id="sym-1457870"></a>

## FMassPrimitiveRenderStateHelper::RequestRecreateRenderStateWhenPSOPrecacheFinished

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 417 · function

```
void FMassPrimitiveRenderStateHelper::RequestRecreateRenderStateWhenPSOPrecacheFinished(const FGraphEventArray & PSOPrecacheCompileEvents)
```

AST · строки 417–427

```
421 Если (GetPSOPrecacheProxyCreationStrategy() != EPSOPrecacheProxyCreationStrategy::AlwaysCreate)
423   Операция — LatestPSOPrecacheJobSet++
424   Вызывает MarkRenderStateDirty()
426 Записывает в bPSOPrecacheCalled значение true
```

<a id="sym-1457871"></a>

## FMassPrimitiveRenderStateHelper::SetupPrecachePSOParams

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 429 · function

```
void FMassPrimitiveRenderStateHelper::SetupPrecachePSOParams(FPSOPrecacheParams & Params)
```

AST · строки 429–456

```
431 Объявляет — const FPrimitiveSceneProxyDesc& SceneProxyDesc = GetSceneProxyDesc();
433 Записывает в Params.bRenderInMainPass значение SceneProxyDesc.bRenderInMainPass
434 Записывает в Params.bRenderInDepthPass значение SceneProxyDesc.bRenderInDepthPass
435 Записывает в Params.bStaticLighting значение SceneProxyDesc.bHasStaticLighting
436 Записывает в Params.bUsesIndirectLightingCache значение Params.bStaticLighting && SceneProxyDesc.IndirectLightingCacheQuality != ILCQ_Off
437 Записывает в Params.bAffectDynamicIndirectLighting значение SceneProxyDesc.bAffectDynamicIndirectLighting
438 Записывает в Params.bCastShadow значение SceneProxyDesc.CastShadow
441 Записывает в Params.bRenderCustomDepth значение SceneProxyDesc.bRenderInDepthPass
442 Записывает в Params.bCastShadowAsTwoSided значение SceneProxyDesc.bCastShadowAsTwoSided
443 Вызывает Params.SetMobility(SceneProxyDesc.Mobility)
444 Вызывает Params.SetStencilWriteMask(FRendererStencilMaskEvaluation::ToStencilMask(SceneProxyDesc.CustomDepthStencilWriteMask))
446 Объявляет — TArray<UMaterialInterface*> UsedMaterials;
447 Вызывает GetUsedMaterials(UsedMaterials)
448 Перебор — for (const UMaterialInterface* MaterialInterface : UsedMaterials)
450   Если (MaterialInterface && MaterialInterface->IsUsingWorldPositionOffset_Concurrent(GMaxRHIShaderPlatform))
452     Записывает в Params.bAnyMaterialHasWorldPositionOffset значение true
453     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1457872"></a>

## FMassPrimitiveRenderStateHelper::IsPSOPrecaching

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 460 · function

```
bool FMassPrimitiveRenderStateHelper::IsPSOPrecaching() const
```

AST · строки 460–468

```
462 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
464   Возвращает bPSOPrecacheRequired || (LatestPSOPrecacheJobSetCompleted != LatestPSOPrecacheJobSet)
465   Ветка препроцессора — #else
466     Возвращает false
```

<a id="sym-1457873"></a>

## FMassPrimitiveRenderStateHelper::UsePSOPrecacheFallbackMaterial

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 470 · function

```
bool FMassPrimitiveRenderStateHelper::UsePSOPrecacheFallbackMaterial() const
```

AST · строки 470–477

```
472 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
473   Возвращает IsPSOPrecaching() && GetPSOPrecacheProxyCreationStrategy() == EPSOPrecacheProxyCreationStrategy::UseFallbackMaterialUntilPSOPrecached
474   Ветка препроцессора — #else
475     Возвращает false
```

<a id="sym-1457874"></a>

## FMassPrimitiveRenderStateHelper::CheckPSOPrecachingAndBoostPriority

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 479 · function

```
bool FMassPrimitiveRenderStateHelper::CheckPSOPrecachingAndBoostPriority(EPSOPrecachePriority NewPSOPrecachePriority)
```

AST · строки 479–500

```
481 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
482   Объявляет — bool bPrecacheStillRunning = IsPSOPrecaching();
484   Вызывает ensure(!IsComponentPSOPrecachingEnabled() || bPSOPrecacheCalled || bPSOPrecacheRequired)
485   Вызывает check(NewPSOPrecachePriority == EPSOPrecachePriority::High || NewPSOPrecachePriority == EPSOPrecachePriority::Highest)
487   Если (bPrecacheStillRunning && PSOPrecacheRequestPriority < NewPSOPrecachePriority)
490     Если (LatestPSOPrecacheJobSetCompleted != LatestPSOPrecacheJobSet)
492       Вызывает BoostPSOPriority(NewPSOPrecachePriority, MaterialPSOPrecacheRequestIDs)
494     Записывает в PSOPrecacheRequestPriority значение NewPSOPrecachePriority
496   Возвращает bPrecacheStillRunning
497   Ветка препроцессора — #else
498     Возвращает false
```

<a id="sym-1457875"></a>

## FMassPrimitiveRenderStateHelper::MarkPrecachePSOsRequired

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 503 · function

```
void FMassPrimitiveRenderStateHelper::MarkPrecachePSOsRequired()
```

AST · строки 503–513

```
505 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
506   Если (bPSOPrecacheCalled || !FApp::CanEverRender() || !IsComponentPSOPrecachingEnabled())
508     Завершает вызов без значения
510   Записывает в bPSOPrecacheRequired значение true
511   Записывает в PSOPrecacheRequestPriority значение EPSOPrecachePriority::Medium
```

<a id="sym-1457876"></a>

## FMassPrimitiveRenderStateHelper::PrecachePSOs

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 515 · function

```
void FMassPrimitiveRenderStateHelper::PrecachePSOs()
```

AST · строки 515–545

```
517 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
518   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMassPrimitiveRenderStateHelper::PrecachePSOs)
520   Если (!bPSOPrecacheRequired)
522     Завершает вызов без значения
526   Вызывает MaterialPSOPrecacheRequestIDs.Empty()
529   Объявляет — FPSOPrecacheParams PSOPrecacheParams;
530   Вызывает SetupPrecachePSOParams(PSOPrecacheParams)
531   Объявляет — FMaterialInterfacePSOPrecacheParamsList PSOPrecacheDataArray;
532   Вызывает CollectPSOPrecacheData(PSOPrecacheParams, PSOPrecacheDataArray)
534   Перебор — for (FMaterialInterfacePSOPrecacheParams& Params : PSOPrecacheDataArray)
536     Записывает в Params.Priority значение PSOPrecacheRequestPriority
539   Объявляет — FGraphEventArray GraphEvents;
540   Вызывает PrecacheMaterialPSOs(PSOPrecacheDataArray, MaterialPSOPrecacheRequestIDs, GraphEvents)
542   Вызывает RequestRecreateRenderStateWhenPSOPrecacheFinished(GraphEvents)
543   Записывает в bPSOPrecacheRequired значение false
```

<a id="sym-1457877"></a>

## FMassPrimitiveRenderStateHelper::GetOwner

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 547 · function

```
UObject * FMassPrimitiveRenderStateHelper::GetOwner() const
```

AST · строки 547–550

```
549 Возвращает GetEntityManager().GetOwner()
```

<a id="sym-1457878"></a>

## FMassPrimitiveRenderStateHelper::GetOwnerName

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 552 · function

```
FString FMassPrimitiveRenderStateHelper::GetOwnerName() const
```

AST · строки 552–555

```
554 Возвращает GetNameSafe(GetEntityManager().GetOwner())
```

<a id="sym-1457879"></a>

## FMassPrimitiveRenderStateHelper::CreateSceneProxy

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 557 · function

```
FPrimitiveSceneProxy * FMassPrimitiveRenderStateHelper::CreateSceneProxy()
```

Возвращает результат CreateSceneProxy с аргументами /*OutError*/nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 557–560

```
559 Возвращает CreateSceneProxy(/*OutError*/nullptr)
```

<a id="sym-1457880"></a>

## FMassPrimitiveRenderStateHelper::GetStreamingState

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 565 · function

```
FRenderAssetOwnerStreamingState & FMassPrimitiveRenderStateHelper::GetStreamingState() const
```

Границы Ctags · строки 565–568

```
567 Возвращает GFastGeoStreamingStateStub
```

<a id="sym-1457881"></a>

## FMassPrimitiveRenderStateHelper::GetComponentLevel

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 570 · function

```
ULevel * FMassPrimitiveRenderStateHelper::GetComponentLevel() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 570–573

```
572 Возвращает nullptr
```

<a id="sym-1457882"></a>

## FMassPrimitiveRenderStateHelper::GetLODParentPrimitive

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 575 · function

```
IPrimitiveComponent * FMassPrimitiveRenderStateHelper::GetLODParentPrimitive() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 575–578

```
577 Возвращает nullptr
```

<a id="sym-1457883"></a>

## FMassPrimitiveRenderStateHelper::GetMinDrawDistance

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 580 · function

```
float FMassPrimitiveRenderStateHelper::GetMinDrawDistance() const
```

AST · строки 580–583

```
582 Возвращает 0.0f
```

<a id="sym-1457884"></a>

## FMassPrimitiveRenderStateHelper::GetStreamingScale

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 585 · function

```
float FMassPrimitiveRenderStateHelper::GetStreamingScale() const
```

AST · строки 585–588

```
587 Возвращает 1.0f
```

<a id="sym-1457885"></a>

## FMassPrimitiveRenderStateHelper::OnRenderAssetFirstLodChange

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 590 · function

```
void FMassPrimitiveRenderStateHelper::OnRenderAssetFirstLodChange(const UStreamableRenderAsset * RenderAsset,int32 FirstLodIndex)
```

AST · строки 590–592

```
591 Пустое тело функции.
```

<a id="sym-1457886"></a>

## FMassPrimitiveRenderStateHelper::GetStreamableNaniteAsset

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 594 · function

```
UStreamableRenderAsset * FMassPrimitiveRenderStateHelper::GetStreamableNaniteAsset() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 594–597

```
596 Возвращает nullptr
```

<a id="sym-1457887"></a>

## FMassPrimitiveRenderStateHelper::GetStreamingRenderAssetInfo

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 599 · function

```
void FMassPrimitiveRenderStateHelper::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

AST · строки 599–601

```
600 Пустое тело функции.
```

<a id="sym-1457888"></a>

## FMassPrimitiveRenderStateHelper::CreateMeshHitProxy

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 604 · function

```
HHitProxy * FMassPrimitiveRenderStateHelper::CreateMeshHitProxy(int32 SectionIndex,int32 MaterialIndex)
```

AST · строки 604–611

```
606 Если (FMassTypeElementFragment* TypeElementFragment = GetEntityManager().GetFragmentDataPtr<FMassTypeElementFragment>(EntityHandle))
608   Возвращает new HTypeElementHandleHitProxy(TypeElementFragment->TypeElementHandle, MaterialIndex, SectionIndex)
610 Возвращает nullptr
```

<a id="sym-1457889"></a>

## FMassPrimitiveRenderStateHelper::CreatePrimitiveHitProxies

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 614 · function

```
HHitProxy * FMassPrimitiveRenderStateHelper::CreatePrimitiveHitProxies(TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

AST · строки 614–625

```
616 Ветка препроцессора — #if WITH_EDITOR
617   Если (FMassTypeElementFragment* TypeElementFragment = GetEntityManager().GetFragmentDataPtr<FMassTypeElementFragment>(EntityHandle))
619     Объявляет — HTypeElementHandleHitProxy* HitProxy = new HTypeElementHandleHitProxy(TypeElementFragment->TypeElementHandle);
620     Вызывает OutHitProxies.Add(HitProxy)
621     Возвращает HitProxy
624 Возвращает nullptr
```

<a id="sym-1457890"></a>

## FMassPrimitiveRenderStateHelper::GetUsedMaterialPropertyDesc

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.cpp, строка 627 · function

```
FPrimitiveMaterialPropertyDescriptor FMassPrimitiveRenderStateHelper::GetUsedMaterialPropertyDesc(EShaderPlatform InShaderPlatform) const
```

Возвращает результат FPrimitiveComponentHelper::GetUsedMaterialPropertyDesc с аргументами *this, InShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 627–630

```
629 Возвращает FPrimitiveComponentHelper::GetUsedMaterialPropertyDesc(*this, InShaderPlatform)
```

<a id="sym-1457891"></a>

## FMassPrimitiveRenderStateHelper::FMassPrimitiveRenderStateHelper

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 31 · prototype

```
FMassPrimitiveRenderStateHelper::FMassPrimitiveRenderStateHelper(FMassEntityHandle InEntityHandle,TNotNull<FMassEntityManager * > InEntityManager,const FMassRenderPrimitiveFragment & RenderPrimitiveFragment)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457829)

<a id="sym-1457892"></a>

## FMassPrimitiveRenderStateHelper::~FMassPrimitiveRenderStateHelper

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 32 · prototype

```
FMassPrimitiveRenderStateHelper::~FMassPrimitiveRenderStateHelper()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1457893"></a>

## FMassPrimitiveRenderStateHelper::GetRuntimeVirtualTextures

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 34 · prototype

```
TConstArrayView<URuntimeVirtualTexture * > FMassPrimitiveRenderStateHelper::GetRuntimeVirtualTextures() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457855)

<a id="sym-1457894"></a>

## FMassPrimitiveRenderStateHelper::IsFirstPersonRelevant

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 35 · prototype

```
bool FMassPrimitiveRenderStateHelper::IsFirstPersonRelevant() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457856)

<a id="sym-1457895"></a>

## FMassPrimitiveRenderStateHelper::GetPrimitiveSceneId

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 37 · prototype

```
FPrimitiveComponentId FMassPrimitiveRenderStateHelper::GetPrimitiveSceneId() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457857)

<a id="sym-1457896"></a>

## FMassPrimitiveRenderStateHelper::AdditionalStatObject

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 38 · function

```
UObject const * FMassPrimitiveRenderStateHelper::AdditionalStatObject() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 38–41

```
40 Возвращает nullptr
```

<a id="sym-1457897"></a>

## FMassPrimitiveRenderStateHelper::GetRenderMatrix

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 43 · prototype

```
FMatrix FMassPrimitiveRenderStateHelper::GetRenderMatrix() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457866)

<a id="sym-1457898"></a>

## FMassPrimitiveRenderStateHelper::GetComponentTransform

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 46 · function

```
FTransform FMassPrimitiveRenderStateHelper::GetComponentTransform() const
```

Возвращает результат GetTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает GetTransform()
```

<a id="sym-1457899"></a>

## FMassPrimitiveRenderStateHelper::GetRenderPrimitiveFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 49 · prototype

```
const FMassRenderPrimitiveFragment & FMassPrimitiveRenderStateHelper::GetRenderPrimitiveFragment() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457830)

Комментарий исходника

```
Primitive Fragments helpers
```

<a id="sym-1457900"></a>

## FMassPrimitiveRenderStateHelper::GetMutableRenderPrimitiveFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 50 · prototype

```
FMassRenderPrimitiveFragment & FMassPrimitiveRenderStateHelper::GetMutableRenderPrimitiveFragment()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457831)

<a id="sym-1457901"></a>

## FMassPrimitiveRenderStateHelper::NotifyRenderStateChanged

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 53 · prototype

```
void FMassPrimitiveRenderStateHelper::NotifyRenderStateChanged()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457845)

<a id="sym-1457902"></a>

## FMassPrimitiveRenderStateHelper::UpdateSelection

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 54 · prototype

```
void FMassPrimitiveRenderStateHelper::UpdateSelection()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457837)

<a id="sym-1457903"></a>

## FMassPrimitiveRenderStateHelper::UpdateLevelInstanceEditingState

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 55 · prototype

```
void FMassPrimitiveRenderStateHelper::UpdateLevelInstanceEditingState()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457838)

<a id="sym-1457904"></a>

## FMassPrimitiveRenderStateHelper::IsDrawnInGame

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 57 · prototype

```
bool FMassPrimitiveRenderStateHelper::IsDrawnInGame() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457833)

<a id="sym-1457905"></a>

## FMassPrimitiveRenderStateHelper::CheckPSOPrecachingAndBoostPriority

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 58 · prototype

```
bool FMassPrimitiveRenderStateHelper::CheckPSOPrecachingAndBoostPriority(EPSOPrecachePriority NewPSOPrecachePriority=EPSOPrecachePriority::High)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457874)

<a id="sym-1457906"></a>

## FMassPrimitiveRenderStateHelper::IsPSOPrecaching

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 59 · prototype

```
bool FMassPrimitiveRenderStateHelper::IsPSOPrecaching() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457872)

<a id="sym-1457907"></a>

## FMassPrimitiveRenderStateHelper::SetCollisionEnabled

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 60 · prototype

```
void FMassPrimitiveRenderStateHelper::SetCollisionEnabled(bool bInCollisionEnabled)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457868)

<a id="sym-1457908"></a>

## FMassPrimitiveRenderStateHelper::UpdateVisibility

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 61 · prototype

```
void FMassPrimitiveRenderStateHelper::UpdateVisibility()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457835)

<a id="sym-1457909"></a>

## FMassPrimitiveRenderStateHelper::UpdateTransform

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 62 · prototype

```
void FMassPrimitiveRenderStateHelper::UpdateTransform()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457836)

<a id="sym-1457910"></a>

## FMassPrimitiveRenderStateHelper::GetMobility

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 64 · prototype

```
EComponentMobility::Type FMassPrimitiveRenderStateHelper::GetMobility() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457834)

<a id="sym-1457911"></a>

## FMassPrimitiveRenderStateHelper::IsRenderStateDirty

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 67 · prototype

```
bool FMassPrimitiveRenderStateHelper::IsRenderStateDirty() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457846)

Комментарий исходника

```
~ Begin IPrimitiveComponent interface
```

<a id="sym-1457912"></a>

## FMassPrimitiveRenderStateHelper::IsRenderStateCreated

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 68 · prototype

```
bool FMassPrimitiveRenderStateHelper::IsRenderStateCreated() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457847)

<a id="sym-1457913"></a>

## FMassPrimitiveRenderStateHelper::ShouldCreateRenderState

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 69 · prototype

```
bool FMassPrimitiveRenderStateHelper::ShouldCreateRenderState() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457848)

<a id="sym-1457914"></a>

## FMassPrimitiveRenderStateHelper::IsRegistered

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 70 · prototype

```
bool FMassPrimitiveRenderStateHelper::IsRegistered() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457849)

<a id="sym-1457915"></a>

## FMassPrimitiveRenderStateHelper::IsUnreachable

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 71 · prototype

```
bool FMassPrimitiveRenderStateHelper::IsUnreachable() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457850)

<a id="sym-1457916"></a>

## FMassPrimitiveRenderStateHelper::IsStaticMobility

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 72 · prototype

```
bool FMassPrimitiveRenderStateHelper::IsStaticMobility() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457851)

<a id="sym-1457917"></a>

## FMassPrimitiveRenderStateHelper::IsMipStreamingForced

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 73 · prototype

```
bool FMassPrimitiveRenderStateHelper::IsMipStreamingForced() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457852)

<a id="sym-1457918"></a>

## FMassPrimitiveRenderStateHelper::GetWorld

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 74 · prototype

```
UWorld * FMassPrimitiveRenderStateHelper::GetWorld() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457853)

<a id="sym-1457919"></a>

## FMassPrimitiveRenderStateHelper::GetScene

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 75 · prototype

```
FSceneInterface * FMassPrimitiveRenderStateHelper::GetScene() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457854)

<a id="sym-1457920"></a>

## FMassPrimitiveRenderStateHelper::GetSceneProxy

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 76 · prototype

```
FPrimitiveSceneProxy * FMassPrimitiveRenderStateHelper::GetSceneProxy() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457858)

<a id="sym-1457921"></a>

## FMassPrimitiveRenderStateHelper::MarkRenderStateDirty

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 77 · prototype

```
void FMassPrimitiveRenderStateHelper::MarkRenderStateDirty()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457859)

<a id="sym-1457922"></a>

## FMassPrimitiveRenderStateHelper::DestroyRenderState

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 78 · prototype

```
void FMassPrimitiveRenderStateHelper::DestroyRenderState()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457860)

<a id="sym-1457923"></a>

## FMassPrimitiveRenderStateHelper::CreateRenderState

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 79 · prototype

```
void FMassPrimitiveRenderStateHelper::CreateRenderState(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457841)

<a id="sym-1457924"></a>

## FMassPrimitiveRenderStateHelper::GetName

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 80 · prototype

```
FString FMassPrimitiveRenderStateHelper::GetName() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457842)

<a id="sym-1457925"></a>

## FMassPrimitiveRenderStateHelper::GetFullName

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 81 · prototype

```
FString FMassPrimitiveRenderStateHelper::GetFullName() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457843)

<a id="sym-1457926"></a>

## FMassPrimitiveRenderStateHelper::GetTransform

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 82 · prototype

```
FTransform FMassPrimitiveRenderStateHelper::GetTransform() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457861)

<a id="sym-1457927"></a>

## FMassPrimitiveRenderStateHelper::GetBounds

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 83 · prototype

```
const FBoxSphereBounds & FMassPrimitiveRenderStateHelper::GetBounds() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457862)

<a id="sym-1457928"></a>

## FMassPrimitiveRenderStateHelper::GetLastRenderTimeOnScreen

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 84 · prototype

```
float FMassPrimitiveRenderStateHelper::GetLastRenderTimeOnScreen() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457867)

<a id="sym-1457929"></a>

## FMassPrimitiveRenderStateHelper::GetPrimitiveStats

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 85 · prototype

```
void FMassPrimitiveRenderStateHelper::GetPrimitiveStats(FPrimitiveStats & PrimitiveStats) const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457863)

<a id="sym-1457930"></a>

## FMassPrimitiveRenderStateHelper::GetUObject

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 86 · prototype

```
UObject * FMassPrimitiveRenderStateHelper::GetUObject()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457864)

<a id="sym-1457931"></a>

## FMassPrimitiveRenderStateHelper::GetUObject

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 87 · prototype

```
const UObject * FMassPrimitiveRenderStateHelper::GetUObject() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457865)

<a id="sym-1457932"></a>

## FMassPrimitiveRenderStateHelper::PrecachePSOs

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 88 · prototype

```
void FMassPrimitiveRenderStateHelper::PrecachePSOs()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457876)

<a id="sym-1457933"></a>

## FMassPrimitiveRenderStateHelper::GetOwner

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 89 · prototype

```
UObject * FMassPrimitiveRenderStateHelper::GetOwner() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457877)

<a id="sym-1457934"></a>

## FMassPrimitiveRenderStateHelper::GetOwnerName

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 90 · prototype

```
FString FMassPrimitiveRenderStateHelper::GetOwnerName() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457878)

<a id="sym-1457935"></a>

## FMassPrimitiveRenderStateHelper::CreateSceneProxy

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 91 · prototype

```
FPrimitiveSceneProxy * FMassPrimitiveRenderStateHelper::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457879)

<a id="sym-1457936"></a>

## FMassPrimitiveRenderStateHelper::GetStreamingState

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 92 · prototype

```
FRenderAssetOwnerStreamingState & FMassPrimitiveRenderStateHelper::GetStreamingState() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457880)

<a id="sym-1457937"></a>

## FMassPrimitiveRenderStateHelper::GetComponentLevel

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 93 · prototype

```
ULevel * FMassPrimitiveRenderStateHelper::GetComponentLevel() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457881)

<a id="sym-1457938"></a>

## FMassPrimitiveRenderStateHelper::GetLODParentPrimitive

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 94 · prototype

```
IPrimitiveComponent * FMassPrimitiveRenderStateHelper::GetLODParentPrimitive() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457882)

<a id="sym-1457939"></a>

## FMassPrimitiveRenderStateHelper::GetMinDrawDistance

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 95 · prototype

```
float FMassPrimitiveRenderStateHelper::GetMinDrawDistance() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457883)

<a id="sym-1457940"></a>

## FMassPrimitiveRenderStateHelper::GetStreamingScale

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 96 · prototype

```
float FMassPrimitiveRenderStateHelper::GetStreamingScale() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457884)

<a id="sym-1457941"></a>

## FMassPrimitiveRenderStateHelper::OnRenderAssetFirstLodChange

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 97 · prototype

```
void FMassPrimitiveRenderStateHelper::OnRenderAssetFirstLodChange(const UStreamableRenderAsset * RenderAsset,int32 FirstLodIndex)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457885)

<a id="sym-1457942"></a>

## FMassPrimitiveRenderStateHelper::GetStreamableNaniteAsset

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 98 · prototype

```
UStreamableRenderAsset * FMassPrimitiveRenderStateHelper::GetStreamableNaniteAsset() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457886)

<a id="sym-1457943"></a>

## FMassPrimitiveRenderStateHelper::GetStreamingRenderAssetInfo

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 99 · prototype

```
void FMassPrimitiveRenderStateHelper::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457887)

<a id="sym-1457944"></a>

## FMassPrimitiveRenderStateHelper::CreateMeshHitProxy

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 101 · prototype

```
HHitProxy * FMassPrimitiveRenderStateHelper::CreateMeshHitProxy(int32 SectionIndex,int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457888)

<a id="sym-1457945"></a>

## FMassPrimitiveRenderStateHelper::CreatePrimitiveHitProxies

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 103 · prototype

```
HHitProxy * FMassPrimitiveRenderStateHelper::CreatePrimitiveHitProxies(TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457889)

<a id="sym-1457946"></a>

## FMassPrimitiveRenderStateHelper::DestroyRenderState

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 107 · prototype

```
void FMassPrimitiveRenderStateHelper::DestroyRenderState(FMassDestroyRenderStateContext * Context)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457844)

Комментарий исходника

```
~ Begin FMassRenderStateHelper interface
```

<a id="sym-1457947"></a>

## FMassPrimitiveRenderStateHelper::MarkPrecachePSOsRequired

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 108 · prototype

```
void FMassPrimitiveRenderStateHelper::MarkPrecachePSOsRequired()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457875)

<a id="sym-1457948"></a>

## FMassPrimitiveRenderStateHelper::GetMaterial

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 112 · prototype

```
UMaterialInterface * FMassPrimitiveRenderStateHelper::GetMaterial(int32 ElementIndex) const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457949"></a>

## FMassPrimitiveRenderStateHelper::GetNumMaterials

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 113 · prototype

```
int32 FMassPrimitiveRenderStateHelper::GetNumMaterials() const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457950"></a>

## FMassPrimitiveRenderStateHelper::GetUsedMaterialPropertyDesc

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 114 · prototype

```
FPrimitiveMaterialPropertyDescriptor FMassPrimitiveRenderStateHelper::GetUsedMaterialPropertyDesc(EShaderPlatform InShaderPlatform) const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457890)

<a id="sym-1457951"></a>

## FMassPrimitiveRenderStateHelper::InitializeSceneProxyDescDynamicProperties

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 118 · prototype

```
void FMassPrimitiveRenderStateHelper::InitializeSceneProxyDescDynamicProperties()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457839)

<a id="sym-1457952"></a>

## FMassPrimitiveRenderStateHelper::ResetSceneProxyDescUnsupportedProperties

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 119 · prototype

```
void FMassPrimitiveRenderStateHelper::ResetSceneProxyDescUnsupportedProperties()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457832)

<a id="sym-1457953"></a>

## FMassPrimitiveRenderStateHelper::GetSceneProxyDesc

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 120 · prototype

```
FPrimitiveSceneProxyDesc & FMassPrimitiveRenderStateHelper::GetSceneProxyDesc()
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457954"></a>

## FMassPrimitiveRenderStateHelper::GetSceneProxyDesc

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 121 · prototype

```
const FPrimitiveSceneProxyDesc & FMassPrimitiveRenderStateHelper::GetSceneProxyDesc() const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457955"></a>

## FMassPrimitiveRenderStateHelper::CreateSceneProxy

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 122 · prototype

```
FPrimitiveSceneProxy * FMassPrimitiveRenderStateHelper::CreateSceneProxy(ESceneProxyCreationError * OutError)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1457956"></a>

## FMassPrimitiveRenderStateHelper::BuildSceneDesc

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 123 · prototype

```
FPrimitiveSceneDesc FMassPrimitiveRenderStateHelper::BuildSceneDesc()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457840)

<a id="sym-1457957"></a>

## FMassPrimitiveRenderStateHelper::UsePSOPrecacheFallbackMaterial

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 127 · prototype

```
bool FMassPrimitiveRenderStateHelper::UsePSOPrecacheFallbackMaterial() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457873)

<a id="sym-1457958"></a>

## FMassPrimitiveRenderStateHelper::OnPrecacheFinished

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 131 · prototype

```
void FMassPrimitiveRenderStateHelper::OnPrecacheFinished(int32 JobSetThatJustCompleted)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457869)

<a id="sym-1457959"></a>

## FMassPrimitiveRenderStateHelper::RequestRecreateRenderStateWhenPSOPrecacheFinished

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 134 · prototype

```
void FMassPrimitiveRenderStateHelper::RequestRecreateRenderStateWhenPSOPrecacheFinished(const FGraphEventArray & PSOPrecacheCompileEvents)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457870)

<a id="sym-1457960"></a>

## FMassPrimitiveRenderStateHelper::SetupPrecachePSOParams

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 135 · prototype

```
void FMassPrimitiveRenderStateHelper::SetupPrecachePSOParams(FPSOPrecacheParams & Params)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457871)

<a id="sym-1457961"></a>

## FMassPrimitiveRenderStateHelper::CollectPSOPrecacheData

Source/Runtime/Mass/MassEngine/Private/Mesh/MassPrimitiveRenderStateHelper.h, строка 136 · function

```
void FMassPrimitiveRenderStateHelper::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-1457962"></a>

## FMassRenderStateFragment::DestroyRenderStateHelper

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.cpp, строка 14 · function

```
void FMassRenderStateFragment::DestroyRenderStateHelper()
```

Выполняет присваивание RenderStateHelper из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–17

```
16 Записывает в RenderStateHelper значение nullptr
```

<a id="sym-1457963"></a>

## FMassRenderStateHelper::FMassRenderStateHelper

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.cpp, строка 22 · function

```
FMassRenderStateHelper::FMassRenderStateHelper(FMassEntityHandle InEntityHandle,TNotNull<FMassEntityManager * > InEntityManager)
```

AST · строки 22–26

```
23 Инициализирует — : EntityHandle(InEntityHandle) , EntityManager(InEntityManager->AsShared())
25 Пустое тело функции.
```

<a id="sym-1457964"></a>

## FMassRenderStateHelper::GetWorld

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.cpp, строка 28 · function

```
UWorld * FMassRenderStateHelper::GetWorld() const
```

AST · строки 28–31

```
30 Возвращает GetEntityManager().GetWorld()
```

<a id="sym-1457965"></a>

## FMassRenderStateHelper::GetScene

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.cpp, строка 33 · function

```
FSceneInterface * FMassRenderStateHelper::GetScene() const
```

AST · строки 33–40

```
35 Если (UWorld* World = GetWorld())
37   Возвращает World->Scene
39 Возвращает nullptr
```

<a id="sym-1457966"></a>

## FMassRenderStateHelper::GetEntityManager

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.cpp, строка 42 · function

```
FMassEntityManager & FMassRenderStateHelper::GetEntityManager() const
```

Возвращает результат EntityManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 42–45

```
44 Возвращает EntityManager.Get()
```

<a id="sym-1457967"></a>

## FMassRenderStateHelper::GetRenderStateFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.cpp, строка 47 · function

```
const FMassRenderStateFragment & FMassRenderStateHelper::GetRenderStateFragment() const
```

Границы Ctags · строки 47–50

```
49 Возвращает GetEntityManager().GetFragmentDataChecked<FMassRenderStateFragment>(EntityHandle)
```

<a id="sym-1457968"></a>

## FMassRenderStateHelper::GetMutableRenderStateFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.cpp, строка 52 · function

```
FMassRenderStateFragment & FMassRenderStateHelper::GetMutableRenderStateFragment()
```

Границы Ctags · строки 52–55

```
54 Возвращает GetEntityManager().GetFragmentDataChecked<FMassRenderStateFragment>(EntityHandle)
```

<a id="sym-1457969"></a>

## FMassRenderStateHelper::IsRenderStateCreated

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.cpp, строка 57 · function

```
bool FMassRenderStateHelper::IsRenderStateCreated() const
```

Результат определяет оператор == для левого операнда ProxyState и правого операнда EProxyCreationState::Created.

AST · строки 57–60

```
59 Возвращает ProxyState == EProxyCreationState::Created
```

<a id="sym-1457970"></a>

## FMassRenderStateHelper::ShouldCreateRenderState

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.cpp, строка 62 · function

```
bool FMassRenderStateHelper::ShouldCreateRenderState() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–65

```
64 Возвращает false
```

<a id="sym-1457971"></a>

## FMassRenderStateHelper::CreateRenderState

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.cpp, строка 67 · function

```
void FMassRenderStateHelper::CreateRenderState(FRegisterComponentContext * Context)
```

AST · строки 67–69

```
68 Пустое тело функции.
```

<a id="sym-1457972"></a>

## FMassRenderStateHelper::DestroyRenderState

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.cpp, строка 71 · function

```
void FMassRenderStateHelper::DestroyRenderState(FMassDestroyRenderStateContext * Context)
```

AST · строки 71–73

```
72 Пустое тело функции.
```

<a id="sym-1457973"></a>

## FMassRenderStateHelper::UpdateVisibility

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.cpp, строка 75 · function

```
void FMassRenderStateHelper::UpdateVisibility()
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-1457974"></a>

## FMassRenderStateHelper::MarkPrecachePSOsRequired

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.cpp, строка 79 · function

```
void FMassRenderStateHelper::MarkPrecachePSOsRequired()
```

AST · строки 79–81

```
80 Пустое тело функции.
```

<a id="sym-1457975"></a>

## FMassRenderStateHelper::PrecachePSOs

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.cpp, строка 83 · function

```
void FMassRenderStateHelper::PrecachePSOs()
```

AST · строки 83–85

```
84 Пустое тело функции.
```

<a id="sym-1457976"></a>

## FMassRenderStateHelper::OnPrecacheFinished

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.cpp, строка 88 · function

```
void FMassRenderStateHelper::OnPrecacheFinished(int32 JobSetThatJustCompleted)
```

AST · строки 88–90

```
89 Пустое тело функции.
```

<a id="sym-1457977"></a>

## FMassRenderStateHelper::IsRenderStateDelayed

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.cpp, строка 93 · function

```
bool FMassRenderStateHelper::IsRenderStateDelayed() const
```

Результат определяет оператор == для левого операнда ProxyState и правого операнда EProxyCreationState::Delayed.

AST · строки 93–96

```
95 Возвращает ProxyState == EProxyCreationState::Delayed
```

<a id="sym-1457978"></a>

## FMassRenderStateHelper::IsRenderStateDirty

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.cpp, строка 98 · function

```
bool FMassRenderStateHelper::IsRenderStateDirty() const
```

AST · строки 98–101

```
100 Возвращает bRenderStateDirty
```

<a id="sym-1457979"></a>

## FMassRenderStateHelper::MarkRenderStateDirty

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.cpp, строка 103 · function

```
void FMassRenderStateHelper::MarkRenderStateDirty()
```

AST · строки 103–114

```
105 Если ((IsRenderStateCreated() || IsRenderStateDelayed()) && !bRenderStateDirty)
107   Записывает в bRenderStateDirty значение true
109   Если (UMassSignalSubsystem* SignalSubsystem = UWorld::GetSubsystem<UMassSignalSubsystem>(GetWorld()))
111     Вызывает SignalSubsystem->SignalEntity(UE::Mass::Signals::RenderStateDirty, EntityHandle)
```

<a id="sym-1457980"></a>

## FMassRenderStateFragment::FMassRenderStateFragment

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.h, строка 35 · prototype

```
FMassRenderStateFragment::FMassRenderStateFragment()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1457981"></a>

## FMassRenderStateFragment::DestroyRenderStateHelper

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.h, строка 36 · prototype

```
void FMassRenderStateFragment::DestroyRenderStateHelper()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457962)

<a id="sym-1457982"></a>

## FMassRenderStateFragment::GetRenderStateHelper

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.h, строка 39 · function

```
const T & FMassRenderStateFragment::GetRenderStateHelper() const
```

Границы Ctags · строки 39–44

```
41 Вызывает checkf(RenderStateHelper, TEXT("Expecting the ptr to be set"))
43 Возвращает static_cast<T&>(*RenderStateHelper)
```

<a id="sym-1457983"></a>

## FMassRenderStateFragment::GetRenderStateHelper

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.h, строка 47 · function

```
T & FMassRenderStateFragment::GetRenderStateHelper()
```

Границы Ctags · строки 47–52

```
49 Вызывает checkf(RenderStateHelper, TEXT("Expecting the ptr to be set"))
51 Возвращает static_cast<T&>(*RenderStateHelper)
```

<a id="sym-1457984"></a>

## FMassRenderStateFragment::CreateRenderStateHelper

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.h, строка 55 · function

```
T * FMassRenderStateFragment::CreateRenderStateHelper(TArgs &&...InArgs)
```

AST · строки 55–61

```
57 Вызывает checkf(!RenderStateHelper, TEXT("Render State Helper already exist"))
58 Объявляет — TSharedPtr<T> CreatedRenderState = MakeShared<T>(Forward<TArgs>(InArgs)...);
59 Записывает в RenderStateHelper значение CreatedRenderState
60 Возвращает CreatedRenderState.Get()
```

<a id="sym-1457985"></a>

## FMassRenderStateHelper::FMassRenderStateHelper

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.h, строка 84 · prototype

```
FMassRenderStateHelper::FMassRenderStateHelper(FMassEntityHandle InEntityHandle,TNotNull<FMassEntityManager * > InEntityManager)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457963)

<a id="sym-1457986"></a>

## FMassRenderStateHelper::~FMassRenderStateHelper

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.h, строка 85 · prototype

```
FMassRenderStateHelper::~FMassRenderStateHelper()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1457987"></a>

## FMassRenderStateHelper::MarkRenderStateDirty

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.h, строка 87 · prototype

```
void FMassRenderStateHelper::MarkRenderStateDirty()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457979)

<a id="sym-1457988"></a>

## FMassRenderStateHelper::IsRenderStateDirty

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.h, строка 88 · prototype

```
bool FMassRenderStateHelper::IsRenderStateDirty() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457978)

<a id="sym-1457989"></a>

## FMassRenderStateHelper::IsRenderStateDelayed

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.h, строка 89 · prototype

```
bool FMassRenderStateHelper::IsRenderStateDelayed() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457977)

<a id="sym-1457990"></a>

## FMassRenderStateHelper::IsRenderStateCreated

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.h, строка 90 · prototype

```
bool FMassRenderStateHelper::IsRenderStateCreated() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457969)

<a id="sym-1457991"></a>

## FMassRenderStateHelper::ShouldCreateRenderState

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.h, строка 91 · prototype

```
bool FMassRenderStateHelper::ShouldCreateRenderState() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457970)

<a id="sym-1457992"></a>

## FMassRenderStateHelper::CreateRenderState

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.h, строка 92 · prototype

```
void FMassRenderStateHelper::CreateRenderState(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457971)

<a id="sym-1457993"></a>

## FMassRenderStateHelper::DestroyRenderState

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.h, строка 93 · prototype

```
void FMassRenderStateHelper::DestroyRenderState(FMassDestroyRenderStateContext * Context)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457972)

<a id="sym-1457994"></a>

## FMassRenderStateHelper::UpdateVisibility

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.h, строка 94 · prototype

```
void FMassRenderStateHelper::UpdateVisibility()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457973)

<a id="sym-1457995"></a>

## FMassRenderStateHelper::MarkPrecachePSOsRequired

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.h, строка 95 · prototype

```
void FMassRenderStateHelper::MarkPrecachePSOsRequired()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457974)

<a id="sym-1457996"></a>

## FMassRenderStateHelper::PrecachePSOs

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.h, строка 96 · prototype

```
void FMassRenderStateHelper::PrecachePSOs()
```

[Разбор связанной реализации](symbols-1458.md#sym-1457975)

<a id="sym-1457997"></a>

## FMassRenderStateHelper::OnPrecacheFinished

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.h, строка 98 · prototype

```
void FMassRenderStateHelper::OnPrecacheFinished(int32 JobSetThatJustCompleted)
```

[Разбор связанной реализации](symbols-1458.md#sym-1457976)

<a id="sym-1457998"></a>

## FMassRenderStateHelper::GetWorld

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.h, строка 101 · prototype

```
UWorld * FMassRenderStateHelper::GetWorld() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457964)

<a id="sym-1457999"></a>

## FMassRenderStateHelper::GetScene

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.h, строка 102 · prototype

```
FSceneInterface * FMassRenderStateHelper::GetScene() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457965)

<a id="sym-1458000"></a>

## FMassRenderStateHelper::GetEntityManager

Source/Runtime/Mass/MassEngine/Private/Mesh/MassRenderStateHelper.h, строка 104 · prototype

```
FMassEntityManager & FMassRenderStateHelper::GetEntityManager() const
```

[Разбор связанной реализации](symbols-1458.md#sym-1457966)

