# Записи 1262001–1263000

[По модулям](README.md) · [Предыдущий том](symbols-1262.md) · [Следующий том](symbols-1264.md)

<a id="sym-1262001"></a>

## UVerseClass::GetShape

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMVerseClassInline.h, строка 25 · function

```
Verse::VShape * UVerseClass::GetShape(Verse::FAllocationContext Context,UClass * Class)
```

AST · строки 25–36

```
27 Объявляет — using namespace Verse;
28 Если (UVerseClass* VerseClass = Cast<UVerseClass>(Class))
30   Возвращает &VerseClass->Shape.Get(Context).StaticCast<VShape>()
32 Иначе
34   Возвращает GlobalProgram->LookupShape(Context, Class)
```

<a id="sym-1262002"></a>

## UVerseClass::GetShapeForLoadField

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMVerseClassInline.h, строка 38 · function

```
Verse::VShape & UVerseClass::GetShapeForLoadField(Verse::FAllocationContext Context,UClass * Class)
```

Границы Ctags · строки 38–53

```
40 Объявляет — using namespace Verse;
41 Цикл — for (;;)
43   Если (VShape* Shape = GetShape(Context, Class))
45     Возвращает *Shape
50   Записывает в Class значение Class->GetSuperClass()
51   Вызывает V_DIE_UNLESS(Class)
```

<a id="sym-1262003"></a>

## UVerseClass::LoadField

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMVerseClassInline.h, строка 55 · function

```
Verse::FOpResult UVerseClass::LoadField(Verse::FAllocationContext Context,UObject * Object,Verse::VUniqueString & FieldName,Verse::VValue Self)
```

AST · строки 55–63

```
57 Объявляет — using namespace Verse;
59 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
61 Объявляет — VShape& Shape = GetShapeForLoadField(Context, Object->GetClass());
62 Возвращает LoadField(Context, Object, Shape.GetField(FieldName), Self)
```

<a id="sym-1262004"></a>

## Verse::VWeakCellMap::ForEach

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMWeakCellMapInline.h, строка 13 · function

```
void Verse::VWeakCellMap::ForEach(FunctorType && F)
```

AST · строки 13–20

```
15 Объявляет — FCellUniqueLock Lock(Mutex);
16 Перебор — for (const TPair<VCell*, VCell*>& Pair : Map)
18   Вызывает F(Pair.Key, Pair.Value)
```

<a id="sym-1262005"></a>

## Verse::TWriteBarrier::SetTrailed

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMWriteBarrierInline.h, строка 13 · function

```
void Verse::TWriteBarrier::SetTrailed(FAllocationContext Context,FTrail & Trail,TValue NewValue)
```

AST · строки 13–17

```
15 Вызывает Trail.LogBeforeWrite(Context, *this)
16 Вызывает Set(Context, NewValue)
```

<a id="sym-1262006"></a>

## Verse::TWriteBarrier::SetNonCellNorPlaceholderTrailed

Source/Runtime/CoreUObject/Public/VerseVM/Inline/VVMWriteBarrierInline.h, строка 20 · function

```
void Verse::TWriteBarrier::SetNonCellNorPlaceholderTrailed(FAllocationContext Context,FTrail & Trail,VValue NewValue)
```

AST · строки 20–25

```
23 Вызывает Trail.LogBeforeWrite(Context, *this)
24 Вызывает SetNonCellNorPlaceholder(NewValue)
```

<a id="sym-1262007"></a>

## FVerseDynamicProperty::FVerseDynamicProperty

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMDynamicProperty.h, строка 17 · prototype

```
FVerseDynamicProperty::FVerseDynamicProperty(FFieldVariant InOwner,const FName & InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262008"></a>

## FVerseDynamicProperty::FVerseDynamicProperty

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMDynamicProperty.h, строка 24 · prototype

```
FVerseDynamicProperty::FVerseDynamicProperty(FFieldVariant InOwner,const UECodeGen_Private::FVerseValuePropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248785)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param Prop Pointer to the compiled in structure describing the property
```

<a id="sym-1262009"></a>

## FVerseDynamicProperty::FVerseDynamicProperty

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMDynamicProperty.h, строка 27 · function

```
FVerseDynamicProperty::FVerseDynamicProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams)
```

AST · строки 27–30

```
28 Инициализирует — : Super(InBaseParams)
29 Пустое тело функции.
```

<a id="sym-1262010"></a>

## FVerseDynamicProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMDynamicProperty.h, строка 34 · prototype

```
FString FVerseDynamicProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248786)

Комментарий исходника

```
UHT interface
```

<a id="sym-1262011"></a>

## FVerseDynamicProperty::InstanceSubobjects

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMDynamicProperty.h, строка 38 · prototype

```
void FVerseDynamicProperty::InstanceSubobjects(void * Data,void const * DefaultData,TNotNull<UObject * > Owner,struct FObjectInstancingGraph * InstanceGraph)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248787)

Комментарий исходника

```
FProperty interface
```

<a id="sym-1262012"></a>

## FVerseDynamicProperty::Identical

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMDynamicProperty.h, строка 39 · prototype

```
bool FVerseDynamicProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248788)

<a id="sym-1262013"></a>

## FVerseDynamicProperty::SerializeItem

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMDynamicProperty.h, строка 40 · prototype

```
void FVerseDynamicProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248789)

<a id="sym-1262014"></a>

## FVerseDynamicProperty::ExportText_Internal

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMDynamicProperty.h, строка 41 · prototype

```
void FVerseDynamicProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248790)

<a id="sym-1262015"></a>

## FVerseDynamicProperty::ImportText_Internal

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMDynamicProperty.h, строка 42 · prototype

```
const TCHAR * FVerseDynamicProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248791)

<a id="sym-1262016"></a>

## FVerseDynamicProperty::ContainsObjectReference

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMDynamicProperty.h, строка 43 · prototype

```
bool FVerseDynamicProperty::ContainsObjectReference(TArray<const FStructProperty * > & EncounteredStructProps,EPropertyObjectReferenceType InReferenceType=EPropertyObjectReferenceType::Strong) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248792)

<a id="sym-1262017"></a>

## FVerseDynamicProperty::EmitReferenceInfo

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMDynamicProperty.h, строка 44 · prototype

```
void FVerseDynamicProperty::EmitReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248793)

<a id="sym-1262018"></a>

## FVerseDynamicProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMDynamicProperty.h, строка 45 · prototype

```
uint32 FVerseDynamicProperty::GetValueTypeHashInternal(const void * Src) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248794)

<a id="sym-1262019"></a>

## FVerseDynamicProperty::HasIntrusiveUnsetOptionalState

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMDynamicProperty.h, строка 46 · function

```
bool FVerseDynamicProperty::HasIntrusiveUnsetOptionalState() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–49

```
48 Возвращает false
```

<a id="sym-1262020"></a>

## UE::Verse::FRuntimeType::FRuntimeType

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 50 · function

```
UE::Verse::FRuntimeType::FRuntimeType(EKind InKind,SIZE_T InNumBytes,uint8 InMinAlignmentLogTwo,EContainsReferences InContainsReferences)
```

AST · строки 50–55

```
51 Инициализирует — : FDynamicallyTypedValueType(InNumBytes, InMinAlignmentLogTwo, InContainsReferences) , Kind(InKind)
54 Вызывает checkf(!(GetNumBytes() & (GetMinAlignment() - 1)), TEXT("Misaligned runtime type: kind %u, %zu bytes, %u alignment"), static_cast<uint32>(InKind), GetNumBytes(), GetMinAlignment())
```

<a id="sym-1262021"></a>

## UE::Verse::FRuntimeType::~FRuntimeType

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 57 · function

```
UE::Verse::FRuntimeType::~FRuntimeType()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1262022"></a>

## UE::Verse::FRuntimeType::InitializeValueFromCopy

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 59 · function

```
void UE::Verse::FRuntimeType::InitializeValueFromCopy(void * DestData,const void * SourceData) const
```

Передаёт управление InitializeValueFrom с аргументами DestData, SourceData, *this. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает InitializeValueFrom(DestData, SourceData, *this)
```

<a id="sym-1262023"></a>

## UE::Verse::FRuntimeType::AppendDiagnosticString

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 64 · prototype

```
void UE::Verse::FRuntimeType::AppendDiagnosticString(FUtf8StringBuilderBase & Builder,const void * Data,uint32 RecursionDepth) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262024"></a>

## UE::Verse::FRuntimeType::MarkReachable

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 66 · function

```
void UE::Verse::FRuntimeType::MarkReachable(FReferenceCollector & Collector)
```

Передаёт управление bIsReachable.store с аргументами true, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает bIsReachable.store(true, std::memory_order_relaxed)
```

<a id="sym-1262025"></a>

## UE::Verse::FRuntimeType::UnmarkReachable

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 70 · function

```
void UE::Verse::FRuntimeType::UnmarkReachable()
```

Передаёт управление bIsReachable.store с аргументами false, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает bIsReachable.store(false, std::memory_order_relaxed)
```

<a id="sym-1262026"></a>

## UE::Verse::FRuntimeType::IsReachable

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 74 · function

```
bool UE::Verse::FRuntimeType::IsReachable() const
```

Возвращает результат bIsReachable.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает bIsReachable.load(std::memory_order_relaxed)
```

<a id="sym-1262027"></a>

## UE::Verse::GetTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 79 · function

```
uint32 UE::Verse::GetTypeHash(const FRuntimeType & Type)
```

Возвращает результат PointerHash с аргументами &Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает PointerHash(&Type)
```

<a id="sym-1262028"></a>

## UE::Verse::GetTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 83 · function

```
uint32 UE::Verse::GetTypeHash(const TArray<FRuntimeType * > & Types)
```

AST · строки 83–91

```
85 Объявляет — uint32 CombinedHash = ::GetTypeHash(Types.Num());
86 Перебор — for (FRuntimeType* Type : Types)
88   Записывает в CombinedHash значение HashCombine(CombinedHash, GetTypeHash(*Type))
90 Возвращает CombinedHash
```

<a id="sym-1262029"></a>

## UE::Verse::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 92 · function

```
bool UE::Verse::operator ==(FRuntimeType & Lhs,FRuntimeType & Rhs)
```

AST · строки 92–95

```
94 Возвращает &Lhs == &Rhs
```

<a id="sym-1262030"></a>

## UE::Verse::FRuntimeType::AreEquivalent

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 97 · prototype

```
bool UE::Verse::FRuntimeType::AreEquivalent(const void * DataA,const FRuntimeType & TypeB,const void * DataB) const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262031"></a>

## UE::Verse::FRuntimeType::ExportValueToText

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 98 · prototype

```
void UE::Verse::FRuntimeType::ExportValueToText(FString & OutputString,const void * Data,const void * DefaultData,UObject * Parent,UObject * ExportRootScope) const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262032"></a>

## UE::Verse::FRuntimeType::ImportValueFromText

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 99 · prototype

```
bool UE::Verse::FRuntimeType::ImportValueFromText(const TCHAR * & InputString,void * Data,UObject * Parent,FOutputDevice * ErrorText) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262033"></a>

## UE::Verse::FRuntimeType::InstanceSubobjects

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 101 · function

```
void UE::Verse::FRuntimeType::InstanceSubobjects(void * Data,void const * DefaultData,TNotNull<UObject * > Owner,FObjectInstancingGraph * InstanceGraph) const
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1262034"></a>

## UE::Verse::FRuntimeType::IsValid

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 103 · function

```
bool UE::Verse::FRuntimeType::IsValid(const void * Data) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–103

```
103 Возвращает true
```

<a id="sym-1262035"></a>

## UE::Verse::FRuntimeType::HasIntrusiveUnsetOptionalState

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 105 · function

```
bool UE::Verse::FRuntimeType::HasIntrusiveUnsetOptionalState() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 105–105

```
105 Возвращает false
```

<a id="sym-1262036"></a>

## UE::Verse::FRuntimeType::InitializeIntrusiveUnsetOptionalValue

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 106 · function

```
void UE::Verse::FRuntimeType::InitializeIntrusiveUnsetOptionalValue(void * Data) const
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 106–106

```
106 Вызывает check(false)
```

<a id="sym-1262037"></a>

## UE::Verse::FRuntimeType::IsIntrusiveOptionalValueSet

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 107 · function

```
bool UE::Verse::FRuntimeType::IsIntrusiveOptionalValueSet(const void * Data) const
```

AST · строки 107–111

```
109 Вызывает check(false)
110 Возвращает true
```

<a id="sym-1262038"></a>

## UE::Verse::AreEquivalent

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 138 · prototype

```
bool UE::Verse::AreEquivalent(const FRuntimeType & TypeA,const void * DataA,const FDynamicallyTypedValue & ValueB)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248795)

<a id="sym-1262039"></a>

## UE::Verse::FRuntimeTypeDynamic::Get

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 142 · prototype

```
FRuntimeTypeDynamic & UE::Verse::FRuntimeTypeDynamic::Get()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 26](symbols-1249.md#sym-1248787) · [строка 39](symbols-1249.md#sym-1248789) · [строка 47](symbols-1249.md#sym-1248790) · [строка 76](symbols-1249.md#sym-1248794)

<a id="sym-1262040"></a>

## UE::Verse::FRuntimeTypeDynamic::AppendDiagnosticString

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 145 · prototype

```
void UE::Verse::FRuntimeTypeDynamic::AppendDiagnosticString(FUtf8StringBuilderBase & Builder,const void * Data,uint32 RecursionDepth) const
```

Комментарий исходника

```
Verse::FRuntimeType interface.
```

<a id="sym-1262041"></a>

## UE::Verse::FRuntimeTypeDynamic::MarkValueReachable

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 148 · prototype

```
void UE::Verse::FRuntimeTypeDynamic::MarkValueReachable(void * Data,FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248797)

Комментарий исходника

```
FDynamicallyTypedValueType interface.
```

<a id="sym-1262042"></a>

## UE::Verse::FRuntimeTypeDynamic::InitializeValue

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 150 · prototype

```
void UE::Verse::FRuntimeTypeDynamic::InitializeValue(void * Data) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248799)

<a id="sym-1262043"></a>

## UE::Verse::FRuntimeTypeDynamic::InitializeValueFrom

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 151 · prototype

```
void UE::Verse::FRuntimeTypeDynamic::InitializeValueFrom(void * DestData,const void * SourceData,const FRuntimeType & SourceType) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248800)

<a id="sym-1262044"></a>

## UE::Verse::FRuntimeTypeDynamic::DestroyValue

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 152 · prototype

```
void UE::Verse::FRuntimeTypeDynamic::DestroyValue(void * Data) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248798)

<a id="sym-1262045"></a>

## UE::Verse::FRuntimeTypeDynamic::ToVValue

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 155 · prototype

```
AUTORTFM_DISABLE::Verse::VValue UE::Verse::FRuntimeTypeDynamic::ToVValue(::Verse::FAllocationContext Context,const void * Data) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1262046"></a>

## UE::Verse::FRuntimeTypeDynamic::SerializeValue

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 158 · prototype

```
void UE::Verse::FRuntimeTypeDynamic::SerializeValue(FStructuredArchive::FSlot Slot,void * Data,const void * DefaultData) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248802)

<a id="sym-1262047"></a>

## UE::Verse::FRuntimeTypeDynamic::ExportValueToText

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 160 · prototype

```
void UE::Verse::FRuntimeTypeDynamic::ExportValueToText(FString & OutputString,const void * Data,const void * DefaultData,UObject * Parent,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248803)

<a id="sym-1262048"></a>

## UE::Verse::FRuntimeTypeDynamic::ImportValueFromText

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 161 · prototype

```
bool UE::Verse::FRuntimeTypeDynamic::ImportValueFromText(const TCHAR * & InputString,void * Data,UObject * Parent,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248804)

<a id="sym-1262049"></a>

## UE::Verse::FRuntimeTypeDynamic::GetValueHash

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 163 · prototype

```
uint32 UE::Verse::FRuntimeTypeDynamic::GetValueHash(const void * Data) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248805)

<a id="sym-1262050"></a>

## UE::Verse::FRuntimeTypeDynamic::AreIdentical

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 164 · prototype

```
bool UE::Verse::FRuntimeTypeDynamic::AreIdentical(const void * DataA,const void * DataB) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248806)

<a id="sym-1262051"></a>

## UE::Verse::FRuntimeTypeDynamic::AreEquivalent

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 165 · prototype

```
bool UE::Verse::FRuntimeTypeDynamic::AreEquivalent(const void * DataA,const FRuntimeType & TypeB,const void * DataB) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248807)

<a id="sym-1262052"></a>

## UE::Verse::FRuntimeTypeDynamic::InstanceSubobjects

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 167 · prototype

```
void UE::Verse::FRuntimeTypeDynamic::InstanceSubobjects(void * Data,void const * DefaultData,TNotNull<UObject * > Owner,FObjectInstancingGraph * InstanceGraph) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248808)

<a id="sym-1262053"></a>

## UE::Verse::FRuntimeTypeDynamic::IsValid

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 169 · prototype

```
bool UE::Verse::FRuntimeTypeDynamic::IsValid(const void * Data) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248809)

<a id="sym-1262054"></a>

## UE::Verse::FRuntimeTypeDynamic::ForEachSubobject

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 171 · prototype

```
void UE::Verse::FRuntimeTypeDynamic::ForEachSubobject(const void * Data,TFunctionRef<void (const UObject *)> ObjectFunc) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248810)

<a id="sym-1262055"></a>

## UE::Verse::FRuntimeTypeDynamic::FRuntimeTypeDynamic

Source/Runtime/CoreUObject/Public/VerseVM/VBPVMRuntimeType.h, строка 174 · function

```
UE::Verse::FRuntimeTypeDynamic::FRuntimeTypeDynamic()
```

AST · строки 174–181

```
175 Инициализирует — : FRuntimeType( FRuntimeType::EKind::Dynamic, sizeof(FDynamicallyTypedValue), UE_FORCE_CONSTEVAL(FMath::ConstExprCeilLogTwo(alignof(FDynamicallyTypedValue))), EContainsReferences::Maybe)
180 Пустое тело функции.
```

<a id="sym-1262056"></a>

## Verse::FAbstractVisitor::UE_NONCOPYABLE

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 23 · prototype

```
Verse::FAbstractVisitor::UE_NONCOPYABLE(FAbstractVisitor)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1262057"></a>

## Verse::FAbstractVisitor::FReferrerContext::FReferrerContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 30 · prototype

```
Verse::FAbstractVisitor::FReferrerContext::FReferrerContext(FAbstractVisitor & InVisitor,FReferenceToken InReferrer)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261757)

<a id="sym-1262058"></a>

## Verse::FAbstractVisitor::FReferrerContext::~FReferrerContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 31 · prototype

```
Verse::FAbstractVisitor::FReferrerContext::~FReferrerContext()
```

[Разбор связанной реализации](symbols-1262.md#sym-1261758)

<a id="sym-1262059"></a>

## Verse::FAbstractVisitor::FReferrerContext::GetReferrer

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 33 · function

```
FReferenceToken Verse::FAbstractVisitor::FReferrerContext::GetReferrer() const
```

AST · строки 33–33

```
33 Возвращает Referrer
```

<a id="sym-1262060"></a>

## Verse::FAbstractVisitor::FReferrerContext::GetPrevious

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 34 · function

```
FReferrerContext * Verse::FAbstractVisitor::FReferrerContext::GetPrevious() const
```

AST · строки 34–34

```
34 Возвращает Previous
```

<a id="sym-1262061"></a>

## Verse::FAbstractVisitor::~FAbstractVisitor

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 42 · prototype

```
Verse::FAbstractVisitor::~FAbstractVisitor()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1262062"></a>

## Verse::FAbstractVisitor::GetContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 45 · function

```
FReferrerContext * Verse::FAbstractVisitor::GetContext() const
```

AST · строки 45–48

```
47 Возвращает Context
```

<a id="sym-1262063"></a>

## Verse::FAbstractVisitor::VisitNonNull

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 52 · prototype

```
void Verse::FAbstractVisitor::VisitNonNull(VCell * InCell,const TCHAR * ElementName)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262064"></a>

## Verse::FAbstractVisitor::VisitNonNull

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 53 · prototype

```
void Verse::FAbstractVisitor::VisitNonNull(UObject * InObject,const TCHAR * ElementName)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262065"></a>

## Verse::FAbstractVisitor::VisitAuxNonNull

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 54 · prototype

```
void Verse::FAbstractVisitor::VisitAuxNonNull(void * InAux,const TCHAR * ElementName)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262066"></a>

## Verse::FAbstractVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 58 · prototype

```
void Verse::FAbstractVisitor::Visit(VCell * InCell,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248811)

<a id="sym-1262067"></a>

## Verse::FAbstractVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 59 · prototype

```
void Verse::FAbstractVisitor::Visit(UObject * InObject,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248812)

<a id="sym-1262068"></a>

## Verse::FAbstractVisitor::VisitAux

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 60 · prototype

```
void Verse::FAbstractVisitor::VisitAux(void * InAux,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248813)

<a id="sym-1262069"></a>

## Verse::FAbstractVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 62 · prototype

```
void Verse::FAbstractVisitor::Visit(VValue Value,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248814)

<a id="sym-1262070"></a>

## Verse::FAbstractVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 65 · function

```
void Verse::FAbstractVisitor::Visit(TWriteBarrier<T> & Value,const TCHAR * ElementName)
```

AST · строки 65–68

```
67 Вызывает Visit(Value.Get(), ElementName)
```

<a id="sym-1262071"></a>

## Verse::FAbstractVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 71 · function

```
void Verse::FAbstractVisitor::Visit(TObjectPtr<T> & Value,const TCHAR * ElementName)
```

AST · строки 71–74

```
73 Вызывает Visit(Value.Get(), ElementName)
```

<a id="sym-1262072"></a>

## Verse::FAbstractVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 77 · prototype

```
void Verse::FAbstractVisitor::Visit(T & Value,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261759)

<a id="sym-1262073"></a>

## Verse::FAbstractVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 81 · prototype

```
void Verse::FAbstractVisitor::Visit(T Begin,T End,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261760)

Комментарий исходника

```
Simple arrays
```

<a id="sym-1262074"></a>

## Verse::FAbstractVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 84 · function

```
void Verse::FAbstractVisitor::Visit(T * Values,uint64 Count,const TCHAR * ElementName)
```

Передаёт управление Visit с аргументами Values, Values + Count, ElementName. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает Visit(Values, Values + Count, ElementName)
```

<a id="sym-1262075"></a>

## Verse::FAbstractVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 91 · prototype

```
void Verse::FAbstractVisitor::Visit(TArray<ElementType,AllocatorType> & Values,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261761)

Комментарий исходника

```
Arrays
```

<a id="sym-1262076"></a>

## Verse::FAbstractVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 95 · prototype

```
void Verse::FAbstractVisitor::Visit(TSet<ElementType,KeyFuncs,Allocator> & Values,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261762)

Комментарий исходника

```
Sets
```

<a id="sym-1262077"></a>

## Verse::FAbstractVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 99 · prototype

```
void Verse::FAbstractVisitor::Visit(TMap<KeyType,ValueType,SetAllocator,KeyFuncs> & Values,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261763)

Комментарий исходника

```
Maps
```

<a id="sym-1262078"></a>

## Verse::FAbstractVisitor::IsMarked

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 103 · prototype

```
bool Verse::FAbstractVisitor::IsMarked(VCell * InCell,const TCHAR * ElementName)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262079"></a>

## Verse::FAbstractVisitor::ReportNativeBytes

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 104 · prototype

```
void Verse::FAbstractVisitor::ReportNativeBytes(size_t Bytes)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262080"></a>

## Verse::FAbstractVisitor::MarkNativeStructAsReachable

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 105 · prototype

```
void Verse::FAbstractVisitor::MarkNativeStructAsReachable(VNativeStruct * NativeStruct)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262081"></a>

## Verse::FAbstractVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 109 · function

```
void Verse::FAbstractVisitor::Visit(uint8 Value,const TCHAR * ElementName)
```

AST · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-1262082"></a>

## Verse::FAbstractVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 110 · function

```
void Verse::FAbstractVisitor::Visit(uint32 Value,const TCHAR * ElementName)
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-1262083"></a>

## Verse::FAbstractVisitor::FAbstractVisitor

Source/Runtime/CoreUObject/Public/VerseVM/VVMAbstractVisitor.h, строка 113 · prototype

```
Verse::FAbstractVisitor::FAbstractVisitor()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1262084"></a>

## Verse::VAccessor::NewUninitialized

Source/Runtime/CoreUObject/Public/VerseVM/VVMAccessor.h, строка 24 · function

```
VAccessor & Verse::VAccessor::NewUninitialized(FAllocationContext Context,uint32 InNumAccessors)
```

Границы Ctags · строки 24–28

```
26 Объявляет — FLayout Layout = CalcLayout(InNumAccessors);
27 Возвращает *new (Context.AllocateFastCell(Layout.TotalSize)) VAccessor(Context, InNumAccessors)
```

<a id="sym-1262085"></a>

## Verse::VAccessor::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMAccessor.h, строка 30 · prototype

```
void Verse::VAccessor::SerializeLayout(FAllocationContext Context,VAccessor * & This,FStructuredArchiveVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248817)

<a id="sym-1262086"></a>

## Verse::VAccessor::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMAccessor.h, строка 31 · prototype

```
void Verse::VAccessor::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248818)

<a id="sym-1262087"></a>

## Verse::VAccessor::FindGetter

Source/Runtime/CoreUObject/Public/VerseVM/VVMAccessor.h, строка 34 · function

```
TWriteBarrier<VUniqueString> & Verse::VAccessor::FindGetter(uint32 NumParams)
```

Границы Ctags · строки 34–37

```
36 Возвращает GetGettersBegin()[NumParams - 1]
```

<a id="sym-1262088"></a>

## Verse::VAccessor::FindSetter

Source/Runtime/CoreUObject/Public/VerseVM/VVMAccessor.h, строка 38 · function

```
TWriteBarrier<VUniqueString> & Verse::VAccessor::FindSetter(uint32 NumParams)
```

Границы Ctags · строки 38–41

```
40 Возвращает GetSettersBegin()[NumParams - 2]
```

<a id="sym-1262089"></a>

## Verse::VAccessor::AddGetter

Source/Runtime/CoreUObject/Public/VerseVM/VVMAccessor.h, строка 42 · function

```
void Verse::VAccessor::AddGetter(FAllocationContext Context,uint32 NumParams,VUniqueString & Name)
```

AST · строки 42–45

```
44 Вызывает FindGetter(NumParams).Set(Context, Name)
```

<a id="sym-1262090"></a>

## Verse::VAccessor::AddSetter

Source/Runtime/CoreUObject/Public/VerseVM/VVMAccessor.h, строка 46 · function

```
void Verse::VAccessor::AddSetter(FAllocationContext Context,uint32 NumParams,VUniqueString & Name)
```

AST · строки 46–49

```
48 Вызывает FindSetter(NumParams).Set(Context, Name)
```

<a id="sym-1262091"></a>

## Verse::VAccessor::GetGettersBegin

Source/Runtime/CoreUObject/Public/VerseVM/VVMAccessor.h, строка 52 · function

```
TWriteBarrier<VUniqueString> * Verse::VAccessor::GetGettersBegin()
```

AST · строки 52–52

```
52 Возвращает BitCast<TWriteBarrier<VUniqueString>*>(BitCast<std::byte*>(this) + GetLayout().GettersOffset)
```

<a id="sym-1262092"></a>

## Verse::VAccessor::GetGettersEnd

Source/Runtime/CoreUObject/Public/VerseVM/VVMAccessor.h, строка 53 · function

```
TWriteBarrier<VUniqueString> * Verse::VAccessor::GetGettersEnd()
```

AST · строки 53–53

```
53 Возвращает GetGettersBegin() + NumAccessors
```

<a id="sym-1262093"></a>

## Verse::VAccessor::GetSettersBegin

Source/Runtime/CoreUObject/Public/VerseVM/VVMAccessor.h, строка 55 · function

```
TWriteBarrier<VUniqueString> * Verse::VAccessor::GetSettersBegin()
```

AST · строки 55–55

```
55 Возвращает BitCast<TWriteBarrier<VUniqueString>*>(BitCast<std::byte*>(this) + GetLayout().SettersOffset)
```

<a id="sym-1262094"></a>

## Verse::VAccessor::GetSettersEnd

Source/Runtime/CoreUObject/Public/VerseVM/VVMAccessor.h, строка 56 · function

```
TWriteBarrier<VUniqueString> * Verse::VAccessor::GetSettersEnd()
```

AST · строки 56–56

```
56 Возвращает GetSettersBegin() + NumAccessors
```

<a id="sym-1262095"></a>

## Verse::VAccessor::CalcLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMAccessor.h, строка 68 · function

```
FLayout Verse::VAccessor::CalcLayout(uint32 NumAccessors)
```

AST · строки 68–78

```
70 Объявляет — FStructBuilder StructBuilder;
71 Вызывает StructBuilder.AddMember(offsetof(VAccessor, Trailing), alignof(VAccessor))
73 Объявляет — FLayout Layout;
74 Записывает в Layout.GettersOffset значение StructBuilder.AddMember(sizeof(TWriteBarrier<VUniqueString>) * NumAccessors, alignof(TWriteBarrier<VUniqueString>))
75 Записывает в Layout.SettersOffset значение StructBuilder.AddMember(sizeof(TWriteBarrier<VUniqueString>) * NumAccessors, alignof(TWriteBarrier<VUniqueString>))
76 Записывает в Layout.TotalSize значение StructBuilder.GetSize()
77 Возвращает Layout
```

<a id="sym-1262096"></a>

## Verse::VAccessor::GetLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMAccessor.h, строка 80 · function

```
FLayout Verse::VAccessor::GetLayout() const
```

Возвращает результат CalcLayout с аргументами NumAccessors. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает CalcLayout(NumAccessors)
```

<a id="sym-1262097"></a>

## Verse::VAccessor::VAccessor

Source/Runtime/CoreUObject/Public/VerseVM/VVMAccessor.h, строка 85 · function

```
Verse::VAccessor::VAccessor(FAllocationContext Context,uint32 InNumAccessors)
```

AST · строки 85–97

```
86 Инициализирует — : VCell(Context, &GlobalTrivialEmergentType.Get(Context)) , NumAccessors(InNumAccessors)
89 Цикл — for (TWriteBarrier<VUniqueString>* Getter = GetGettersBegin(); Getter != GetGettersEnd(); ++Getter)
91   Операция — new (Getter) TWriteBarrier<VUniqueString>{}
93 Цикл — for (TWriteBarrier<VUniqueString>* Setter = GetSettersBegin(); Setter != GetSettersEnd(); ++Setter)
95   Операция — new (Setter) TWriteBarrier<VUniqueString>{}
```

<a id="sym-1262098"></a>

## Verse::VAccessorRef::Flatten

Source/Runtime/CoreUObject/Public/VerseVM/VVMAccessor.h, строка 113 · prototype

```
VAccessorRef & Verse::VAccessorRef::Flatten(FAllocationContext Context,TArray<TWriteBarrier<VValue>> & OutArguments,int32 Depth)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248821)

<a id="sym-1262099"></a>

## Verse::VAccessorRef::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMAccessor.h, строка 115 · function

```
VAccessorRef & Verse::VAccessorRef::New(FAllocationContext Context,VValue Base,VAccessor & Member)
```

Границы Ctags · строки 115–118

```
117 Возвращает *new (Context.AllocateFastCell(sizeof(VAccessorRef))) VAccessorRef(Context, Base, Member)
```

<a id="sym-1262100"></a>

## Verse::VAccessorRef::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMAccessor.h, строка 120 · function

```
VAccessorRef & Verse::VAccessorRef::New(FAllocationContext Context,VAccessorRef & Base,VValue Member)
```

Границы Ctags · строки 120–123

```
122 Возвращает *new (Context.AllocateFastCell(sizeof(VAccessorRef))) VAccessorRef(Context, Base, Member)
```

<a id="sym-1262101"></a>

## Verse::VAccessorRef::VAccessorRef

Source/Runtime/CoreUObject/Public/VerseVM/VVMAccessor.h, строка 126 · function

```
Verse::VAccessorRef::VAccessorRef(FAllocationContext Context,VValue InBase,VValue InMember)
```

AST · строки 126–131

```
127 Инициализирует — : VHeapValue(Context, &GlobalTrivialEmergentType.Get(Context)) , Base(Context, InBase) , Member(Context, InMember)
130 Пустое тело функции.
```

<a id="sym-1262102"></a>

## Verse::VAccessorSuspension::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMAccessor.h, строка 146 · function

```
VAccessorSuspension & Verse::VAccessorSuspension::New(FAllocationContext Context,VAccessorRef & Ref,VValue Value)
```

Границы Ctags · строки 146–149

```
148 Возвращает *new (Context.AllocateFastCell(sizeof(VAccessorSuspension))) VAccessorSuspension(Context, Ref, Value)
```

<a id="sym-1262103"></a>

## Verse::VAccessorSuspension::Append

Source/Runtime/CoreUObject/Public/VerseVM/VVMAccessor.h, строка 151 · function

```
void Verse::VAccessorSuspension::Append(FAllocationContext Context,VAccessorSuspension & Other)
```

AST · строки 151–157

```
153 Вызывает Prev->Next.Set(Context, Other)
154 Вызывает Other.Prev.Set(Context, *Prev)
155 Вызывает Other.Next.Set(Context, *this)
156 Вызывает Prev.Set(Context, Other)
```

<a id="sym-1262104"></a>

## Verse::VAccessorSuspension::VAccessorSuspension

Source/Runtime/CoreUObject/Public/VerseVM/VVMAccessor.h, строка 160 · function

```
Verse::VAccessorSuspension::VAccessorSuspension(FAllocationContext Context,VAccessorRef & InRef,VValue InValue)
```

AST · строки 160–167

```
161 Инициализирует — : VCell(Context, &GlobalTrivialEmergentType.Get(Context)) , Next(Context, this) , Prev(Context, this) , Ref(Context, InRef) , Value(Context, InValue)
166 Пустое тело функции.
```

<a id="sym-1262105"></a>

## Verse::VArray::Concat

Source/Runtime/CoreUObject/Public/VerseVM/VVMArray.h, строка 23 · prototype

```
AUTORTFM_DISABLE VArray & Verse::VArray::Concat(FRunningContext Context,VArrayBase & Lhs,VArrayBase & Rhs)
```

[Одноимённые определения макроса](macros.md#macro-218)

<a id="sym-1262106"></a>

## Verse::VArray::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMArray.h, строка 25 · function

```
AUTORTFM_DISABLE VArray & Verse::VArray::New(FAllocationContext Context,uint32 NumValues,EArrayType ArrayType)
```

Границы Ctags · строки 25–28

```
27 Возвращает *new (Context.AllocateFastCell(sizeof(VArray))) VArray(Context, NumValues, ArrayType)
```

<a id="sym-1262107"></a>

## Verse::VArray::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMArray.h, строка 30 · function

```
AUTORTFM_DISABLE VArray & Verse::VArray::New(FAllocationContext Context,std::initializer_list<VValue> InitList)
```

Границы Ctags · строки 30–33

```
32 Возвращает *new (Context.AllocateFastCell(sizeof(VArray))) VArray(Context, InitList)
```

<a id="sym-1262108"></a>

## Verse::VArray::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMArray.h, строка 36 · function

```
AUTORTFM_DISABLE VArray & Verse::VArray::New(FAllocationContext Context,uint32 NumValues,InitIndexFunc && InitFunc)
```

Границы Ctags · строки 36–39

```
38 Возвращает *new (Context.AllocateFastCell(sizeof(VArray))) VArray(Context, NumValues, InitFunc)
```

<a id="sym-1262109"></a>

## Verse::VArray::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMArray.h, строка 41 · function

```
AUTORTFM_DISABLE VArray & Verse::VArray::New(FAllocationContext Context,FUtf8StringView String)
```

Границы Ctags · строки 41–44

```
43 Возвращает *new (Context.AllocateFastCell(sizeof(VArray))) VArray(Context, String, &GlobalTrivialEmergentType.Get(Context))
```

<a id="sym-1262110"></a>

## Verse::VArray::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMArray.h, строка 46 · function

```
AUTORTFM_DISABLE VArray & Verse::VArray::New(FAllocationContext Context)
```

Возвращает результат VArray::New с аргументами Context, 0, EArrayType::None. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 46–49

```
48 Возвращает VArray::New(Context, 0, EArrayType::None)
```

<a id="sym-1262111"></a>

## Verse::VArray::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMArray.h, строка 52 · function

```
AUTORTFM_DISABLE void Verse::VArray::SerializeLayout(FAllocationContext Context,VArray * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 52–52

```
52 Вызывает SerializeLayoutImpl<VArray>(Context, This, Visitor)
```

<a id="sym-1262112"></a>

## Verse::VArray::VArray

Source/Runtime/CoreUObject/Public/VerseVM/VVMArray.h, строка 56 · function

```
AUTORTFM_DISABLE Verse::VArray::VArray(FAllocationContext Context,uint32 InNumValues,EArrayType ArrayType)
```

Границы Ctags · строки 56–57

```
57 Пустое тело функции.
```

<a id="sym-1262113"></a>

## Verse::VArray::VArray

Source/Runtime/CoreUObject/Public/VerseVM/VVMArray.h, строка 59 · function

```
AUTORTFM_DISABLE Verse::VArray::VArray(FAllocationContext Context,std::initializer_list<VValue> InitList)
```

Границы Ctags · строки 59–60

```
60 Пустое тело функции.
```

<a id="sym-1262114"></a>

## Verse::VArray::VArray

Source/Runtime/CoreUObject/Public/VerseVM/VVMArray.h, строка 63 · function

```
AUTORTFM_DISABLE Verse::VArray::VArray(FAllocationContext Context,uint32 InNumValues,InitIndexFunc && InitFunc)
```

Границы Ctags · строки 63–64

```
64 Пустое тело функции.
```

<a id="sym-1262115"></a>

## Verse::VArray::VArray

Source/Runtime/CoreUObject/Public/VerseVM/VVMArray.h, строка 67 · function

```
AUTORTFM_DISABLE Verse::VArray::VArray(FAllocationContext Context,FUtf8StringView String,VEmergentType * Type)
```

Границы Ctags · строки 67–68

```
68 Пустое тело функции.
```

<a id="sym-1262116"></a>

## Verse::ArrayTypeToString

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 37 · function

```
const char * Verse::ArrayTypeToString(EArrayType ArrayType)
```

AST · строки 37–52

```
39 Выбор ветви — switch (ArrayType)
41   Ветка EArrayType::None
42     Возвращает "None"
43   Ветка EArrayType::VValue
44     Возвращает "VValue"
45   Ветка EArrayType::Int32
46     Возвращает "Int32"
47   Ветка EArrayType::Char8
48     Возвращает "Char8"
49   Ветка EArrayType::Char32
50     Возвращает "Char32"
```

<a id="sym-1262117"></a>

## Verse::IsNullTerminatedString

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 54 · function

```
bool Verse::IsNullTerminatedString(EArrayType Type)
```

Результат определяет оператор == для левого операнда Type и правого операнда EArrayType::Char8.

AST · строки 54–57

```
56 Возвращает Type == EArrayType::Char8
```

<a id="sym-1262118"></a>

## Verse::ByteLength

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 59 · function

```
size_t Verse::ByteLength(EArrayType ArrayType)
```

AST · строки 59–76

```
61 Выбор ветви — switch (ArrayType)
63   Ветка EArrayType::None
64     Возвращает 0
65   Ветка EArrayType::VValue
66     Возвращает sizeof(TWriteBarrier<VValue>)
67   Ветка EArrayType::Int32
68     Возвращает sizeof(int32)
69   Ветка EArrayType::Char8
70     Возвращает sizeof(UTF8CHAR)
71   Ветка EArrayType::Char32
72     Возвращает sizeof(UTF32CHAR)
73   Ветка default
74     Вызывает V_DIE("Unhandled EArrayType encountered!")
```

<a id="sym-1262119"></a>

## Verse::VBuffer::VBuffer

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 91 · prototype

```
Verse::VBuffer::VBuffer()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1262120"></a>

## Verse::VBuffer::VBuffer

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 93 · function

```
AUTORTFM_DISABLE Verse::VBuffer::VBuffer(FAllocationContext Context,uint32 NumValues,uint32 Capacity,EArrayType Type)
```

AST · строки 93–109

```
95 Вызывает V_DIE_IF(Type == EArrayType::None)
96 Вызывает V_DIE_UNLESS(Capacity >= NumValues)
99 Объявляет — uint32 AllocationCapacity = Capacity + (IsNullTerminatedString(Type) ? 1 : 0);
100 Вызывает V_DIE_UNLESS(AllocationCapacity > 0)
102 Записывает в Ptr значение Context.AllocateAuxCell(sizeof(Header) + ::Verse::ByteLength(Type) * AllocationCapacity)
103 Операция — new (GetHeader()) Header{NumValues, Capacity, Type}
105 Если (IsNullTerminatedString(Type))
107   Вызывает SetNullTerminator()
```

<a id="sym-1262121"></a>

## Verse::VBuffer::VBuffer

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 111 · function

```
Verse::VBuffer::VBuffer(FAllocationContext Context,uint32 NumValues,EArrayType Type)
```

AST · строки 111–114

```
112 Инициализирует — : VBuffer(Context, NumValues, NumValues, Type)
113 Пустое тело функции.
```

<a id="sym-1262122"></a>

## Verse::VBuffer::GetHeader

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 116 · function

```
Header * Verse::VBuffer::GetHeader() const
```

AST · строки 116–119

```
118 Возвращает static_cast<Header*>(Ptr)
```

<a id="sym-1262123"></a>

## Verse::VBuffer::GetDataStart

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 121 · function

```
void * Verse::VBuffer::GetDataStart()
```

AST · строки 121–124

```
123 Возвращает Ptr ? static_cast<char*>(Ptr) + sizeof(Header) : nullptr
```

<a id="sym-1262124"></a>

## Verse::VBuffer::GetDataStart

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 126 · function

```
const void * Verse::VBuffer::GetDataStart() const
```

AST · строки 126–129

```
128 Возвращает const_cast<VBuffer*>(this)->GetDataStart()
```

<a id="sym-1262125"></a>

## Verse::VBuffer::GetArrayType

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 131 · function

```
EArrayType Verse::VBuffer::GetArrayType() const
```

AST · строки 131–139

```
133 Если (Header* Header = GetHeader())
135   Вызывает checkSlow(Header->Type != EArrayType::None)
136   Возвращает Header->Type
138 Возвращает EArrayType::None
```

<a id="sym-1262126"></a>

## Verse::VBuffer::Num

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 141 · function

```
uint32 Verse::VBuffer::Num() const
```

AST · строки 141–148

```
143 Если (Header* Header = GetHeader())
145   Возвращает Header->NumValues
147 Возвращает 0
```

<a id="sym-1262127"></a>

## Verse::VBuffer::Capacity

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 150 · function

```
uint32 Verse::VBuffer::Capacity() const
```

AST · строки 150–157

```
152 Если (Header* Header = GetHeader())
154   Возвращает Header->Capacity
156 Возвращает 0
```

<a id="sym-1262128"></a>

## Verse::VBuffer::ByteLength

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 159 · function

```
size_t Verse::VBuffer::ByteLength() const
```

AST · строки 159–162

```
161 Возвращает Num() * ::Verse::ByteLength(GetArrayType())
```

<a id="sym-1262129"></a>

## Verse::VBuffer::SetNullTerminator

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 165 · function

```
void Verse::VBuffer::SetNullTerminator()
```

AST · строки 165–168

```
167 Вызывает SetChar<WriteMode>(Num(), static_cast<UTF8CHAR>(0))
```

<a id="sym-1262130"></a>

## Verse::VBuffer::SetVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 171 · prototype

```
void Verse::VBuffer::SetVValue(FAllocationContext,uint32 Index,VValue)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261764)

<a id="sym-1262131"></a>

## Verse::VBuffer::SetInt32

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 174 · function

```
void Verse::VBuffer::SetInt32(uint32 Index,int32 Value)
```

AST · строки 174–187

```
176 Вызывает checkSlow(GetArrayType() == EArrayType::Int32)
177 Объявляет — int32& Element = GetData<int32>()[Index];
178 Если (IsTransactional<WriteMode>())
180   Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
181   Вызывает AutoRTFM::Assign(Element, Value)
183 Иначе
185   Записывает в Element значение Value
```

<a id="sym-1262132"></a>

## Verse::VBuffer::SetChar

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 190 · function

```
void Verse::VBuffer::SetChar(uint32 Index,UTF8CHAR Value)
```

AST · строки 190–203

```
192 Вызывает checkSlow(GetArrayType() == EArrayType::Char8)
193 Объявляет — UTF8CHAR& Element = GetData<UTF8CHAR>()[Index];
194 Если (IsTransactional<WriteMode>())
196   Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
197   Вызывает AutoRTFM::Assign(Element, Value)
199 Иначе
201   Записывает в Element значение Value
```

<a id="sym-1262133"></a>

## Verse::VBuffer::SetChar32

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 206 · function

```
void Verse::VBuffer::SetChar32(uint32 Index,UTF32CHAR Value)
```

AST · строки 206–219

```
208 Вызывает checkSlow(GetArrayType() == EArrayType::Char32)
209 Объявляет — UTF32CHAR& Element = GetData<UTF32CHAR>()[Index];
210 Если (IsTransactional<WriteMode>())
212   Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
213   Вызывает AutoRTFM::Assign(Element, Value)
215 Иначе
217   Записывает в Element значение Value
```

<a id="sym-1262134"></a>

## Verse::VBuffer::GetData

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 222 · function

```
T * Verse::VBuffer::GetData()
```

AST · строки 222–222

```
222 Возвращает BitCast<T*>(GetDataStart())
```

<a id="sym-1262135"></a>

## Verse::VBuffer::GetData

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 225 · function

```
const T * Verse::VBuffer::GetData() const
```

AST · строки 225–225

```
225 Возвращает BitCast<T*>(GetDataStart())
```

<a id="sym-1262136"></a>

## Verse::VArrayBase::SetBufferWithoutStoreBarrier

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 238 · function

```
void Verse::VArrayBase::SetBufferWithoutStoreBarrier(FAllocationContext Context,VBuffer NewBuffer)
```

AST · строки 238–241

```
240 Вызывает Buffer.Set<WriteMode>(Context, NewBuffer)
```

<a id="sym-1262137"></a>

## Verse::VArrayBase::SetBufferWithStoreBarrier

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 244 · function

```
void Verse::VArrayBase::SetBufferWithStoreBarrier(FAllocationContext Context,VBuffer NewBuffer)
```

AST · строки 244–248

```
246 Вызывает StoreStoreFence()
247 Вызывает SetBufferWithoutStoreBarrier<WriteMode>(Context, NewBuffer)
```

<a id="sym-1262138"></a>

## Verse::VArrayBase::DetermineArrayType

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 250 · function

```
EArrayType Verse::VArrayBase::DetermineArrayType(VValue Value)
```

AST · строки 250–265

```
252 Если (Value.IsInt32())
254   Возвращает EArrayType::Int32
256 Если (Value.IsChar())
258   Возвращает EArrayType::Char8
260 Если (Value.IsChar32())
262   Возвращает EArrayType::Char32
264 Возвращает EArrayType::VValue
```

<a id="sym-1262139"></a>

## Verse::VArrayBase::DetermineCombinedType

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 267 · function

```
EArrayType Verse::VArrayBase::DetermineCombinedType(EArrayType A,EArrayType B)
```

AST · строки 267–285

```
269 Если (B == EArrayType::None)
271   Возвращает A
273 Иначе
273   Если (A == EArrayType::None)
275     Возвращает B
277   Иначе
277     Если (A == B)
279       Возвращает A
281     Иначе
283       Возвращает EArrayType::VValue
```

<a id="sym-1262140"></a>

## Verse::VArrayBase::VArrayBase

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 287 · function

```
Verse::VArrayBase::VArrayBase(FAllocationContext Context,uint32 NumValues,uint32 Capacity,EArrayType ArrayType,VEmergentType * Type)
```

AST · строки 287–308

```
288 Инициализирует — : VHeapValue(Context, Type)
290 Вызывает SetIsDeeplyMutable()
292 Вызывает V_DIE_UNLESS(Capacity >= NumValues)
293 Если (ArrayType != EArrayType::None && Capacity)
295   Вызывает SetBufferWithoutStoreBarrier(Context, VBuffer(Context, NumValues, Capacity, ArrayType))
297   Если (ArrayType == EArrayType::VValue)
301     Вызывает FMemory::Memzero(GetData(), ByteLength())
304 Иначе
306   Вызывает V_DIE_IF(NumValues)
```

<a id="sym-1262141"></a>

## Verse::VArrayBase::VArrayBase

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 310 · function

```
Verse::VArrayBase::VArrayBase(FAllocationContext Context,std::initializer_list<VValue> InitList,VEmergentType * Type)
```

AST · строки 310–325

```
311 Инициализирует — : VHeapValue(Context, Type)
313 Вызывает SetIsDeeplyMutable()
315 Если (InitList.size())
317   Вызывает SetBufferWithoutStoreBarrier(Context, VBuffer(Context, InitList.size(), DetermineArrayType(*InitList.begin())))
318   Объявляет — uint32 Index = 0;
319   Перебор — for (VValue Value : InitList)
321     Вызывает V_DIE_UNLESS(Value)
322     Вызывает SetValue(Context, Index++, Value)
```

<a id="sym-1262142"></a>

## Verse::VArrayBase::VArrayBase

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 328 · function

```
Verse::VArrayBase::VArrayBase(FAllocationContext Context,uint32 NumValues,InitIndexFunc && InitFunc,VEmergentType * Type)
```

AST · строки 328–365

```
329 Инициализирует — : VHeapValue(Context, Type)
331 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
333 Вызывает SetIsDeeplyMutable()
335 Если (NumValues)
339   Если (VValue Elem0 = InitFunc(0); Elem0)
342     Вызывает SetBufferWithoutStoreBarrier(Context, VBuffer(Context, NumValues, DetermineArrayType(Elem0)))
343     Вызывает SetValue(Context, 0, Elem0)
345   Иначе
347     Завершает вызов без значения
352   Цикл — for (uint32 Index = 1; Index < NumValues; ++Index)
354     Если (VValue ElemN = InitFunc(Index); ElemN)
356       Вызывает SetValue(Context, Index, ElemN)
358     Иначе
360       Вызывает SetBufferWithoutStoreBarrier(Context, VBuffer())
361       Завершает вызов без значения
```

<a id="sym-1262143"></a>

## Verse::VArrayBase::VArrayBase

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 367 · function

```
Verse::VArrayBase::VArrayBase(FAllocationContext Context,FUtf8StringView String,VEmergentType * Type)
```

AST · строки 367–376

```
368 Инициализирует — : VHeapValue(Context, Type) , Buffer(Context, VBuffer(Context, String.Len(), EArrayType::Char8))
371 Вызывает SetIsDeeplyMutable()
372 Если (String.Len())
374   Вызывает FMemory::Memcpy(GetData(), String.GetData(), String.Len())
```

<a id="sym-1262144"></a>

## Verse::VArrayBase::SetNullTerminator

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 379 · function

```
void Verse::VArrayBase::SetNullTerminator()
```

AST · строки 379–382

```
381 Вызывает Buffer.Get().SetNullTerminator<WriteMode>()
```

<a id="sym-1262145"></a>

## Verse::VArrayBase::Num

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 385 · function

```
uint32 Verse::VArrayBase::Num() const
```

AST · строки 385–385

```
385 Возвращает Buffer.Get().Num()
```

<a id="sym-1262146"></a>

## Verse::VArrayBase::Capacity

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 386 · function

```
uint32 Verse::VArrayBase::Capacity() const
```

AST · строки 386–386

```
386 Возвращает Buffer.Get().Capacity()
```

<a id="sym-1262147"></a>

## Verse::VArrayBase::IsInBounds

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 387 · prototype

```
bool Verse::VArrayBase::IsInBounds(uint32 Index) const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261765)

<a id="sym-1262148"></a>

## Verse::VArrayBase::IsInBounds

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 388 · prototype

```
bool Verse::VArrayBase::IsInBounds(const VInt & Index,const uint32 Bounds) const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261766)

<a id="sym-1262149"></a>

## Verse::VArrayBase::GetValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 389 · prototype

```
VValue Verse::VArrayBase::GetValue(uint32 Index)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261767)

<a id="sym-1262150"></a>

## Verse::VArrayBase::GetValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 390 · prototype

```
const VValue Verse::VArrayBase::GetValue(uint32 Index) const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261768)

<a id="sym-1262151"></a>

## Verse::VArrayBase::ConvertDataToVValues

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 393 · prototype

```
AUTORTFM_DISABLE void Verse::VArrayBase::ConvertDataToVValues(FAllocationContext Context,uint32 NewCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262152"></a>

## Verse::VArrayBase::ConvertDataToVValues

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 396 · function

```
AUTORTFM_DISABLE void Verse::VArrayBase::ConvertDataToVValues(FAllocationContext Context)
```

AST · строки 396–399

```
398 Вызывает ConvertDataToVValues<WriteMode>(Context, Capacity() ? Capacity() : 4)
```

<a id="sym-1262153"></a>

## Verse::VArrayBase::SetValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 402 · prototype

```
AUTORTFM_DISABLE void Verse::VArrayBase::SetValue(FAllocationContext,uint32 Index,VValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 322](symbols-1263.md#sym-1262141) · [строка 343](symbols-1263.md#sym-1262142)

<a id="sym-1262154"></a>

## Verse::VArrayBase::SetValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 403 · prototype

```
AUTORTFM_DISABLE void Verse::VArrayBase::SetValue(FAllocationContext Context,uint32 Index,VValue Value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 322](symbols-1263.md#sym-1262141) · [строка 343](symbols-1263.md#sym-1262142)

<a id="sym-1262155"></a>

## Verse::VArrayBase::SetValueTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 404 · prototype

```
AUTORTFM_DISABLE void Verse::VArrayBase::SetValueTransactionally(FAllocationContext Context,uint32 Index,VValue Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262156"></a>

## Verse::VArrayBase::SetVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 406 · function

```
void Verse::VArrayBase::SetVValue(FAllocationContext Context,uint32 Index,VValue Value)
```

AST · строки 406–409

```
408 Вызывает Buffer.Get().SetVValue<WriteMode>(Context, Index, Value)
```

<a id="sym-1262157"></a>

## Verse::VArrayBase::SetInt32

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 411 · function

```
void Verse::VArrayBase::SetInt32(uint32 Index,int32 Value)
```

AST · строки 411–414

```
413 Вызывает Buffer.Get().SetInt32<WriteMode>(Index, Value)
```

<a id="sym-1262158"></a>

## Verse::VArrayBase::SetChar

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 416 · function

```
void Verse::VArrayBase::SetChar(uint32 Index,UTF8CHAR Value)
```

AST · строки 416–419

```
418 Вызывает Buffer.Get().SetChar<WriteMode>(Index, Value)
```

<a id="sym-1262159"></a>

## Verse::VArrayBase::SetChar32

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 421 · function

```
void Verse::VArrayBase::SetChar32(uint32 Index,UTF32CHAR Value)
```

AST · строки 421–424

```
423 Вызывает Buffer.Get().SetChar32<WriteMode>(Index, Value)
```

<a id="sym-1262160"></a>

## Verse::VArrayBase::GetData

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 426 · function

```
void * Verse::VArrayBase::GetData()
```

AST · строки 426–426

```
426 Возвращает Buffer.Get().GetData()
```

<a id="sym-1262161"></a>

## Verse::VArrayBase::GetData

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 427 · function

```
const void * Verse::VArrayBase::GetData() const
```

AST · строки 427–427

```
427 Возвращает Buffer.Get().GetData()
```

<a id="sym-1262162"></a>

## Verse::VArrayBase::GetData

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 430 · function

```
T * Verse::VArrayBase::GetData()
```

AST · строки 430–430

```
430 Возвращает Buffer.Get().GetData<T>()
```

<a id="sym-1262163"></a>

## Verse::VArrayBase::GetData

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 432 · function

```
const T * Verse::VArrayBase::GetData() const
```

AST · строки 432–432

```
432 Возвращает Buffer.Get().GetData<T>()
```

<a id="sym-1262164"></a>

## Verse::VArrayBase::GetArrayType

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 434 · function

```
EArrayType Verse::VArrayBase::GetArrayType() const
```

AST · строки 434–434

```
434 Возвращает Buffer.Get().GetArrayType()
```

<a id="sym-1262165"></a>

## Verse::VArrayBase::ByteLength

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 436 · function

```
size_t Verse::VArrayBase::ByteLength() const
```

AST · строки 436–436

```
436 Возвращает Buffer.Get().ByteLength()
```

<a id="sym-1262166"></a>

## Verse::VArrayBase::AsOptionalUtf8String

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 438 · function

```
TOptional<FUtf8String> Verse::VArrayBase::AsOptionalUtf8String() const
```

AST · строки 438–463

```
440 Если (GetArrayType() == EArrayType::None || GetArrayType() == EArrayType::VValue)
442   Объявляет — uint32 Len = Num();
443   Объявляет — FUtf8String String;
444   Вызывает String.Reserve(Len)
445   Цикл — for (uint32 Index = 0; Index < Len; ++Index)
447     Если (VValue Value = GetValue(Index); LIKELY(Value.IsChar()))
449       Вызывает String.AppendChar(Value.AsChar())
451     Иначе
453       Возвращает {}
456   Возвращает String
458 Если (::Verse::IsNullTerminatedString(GetArrayType()))
460   Возвращает FUtf8String(FUtf8StringView(GetData<UTF8CHAR>(), Num()))
462 Возвращает {}
```

<a id="sym-1262167"></a>

## Verse::VArrayBase::AsString

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 465 · function

```
FString Verse::VArrayBase::AsString() const
```

AST · строки 465–472

```
467 Если (TOptional<FUtf8String> Utf8String = AsOptionalUtf8String())
469   Возвращает FString(*Utf8String)
471 Вызывает V_DIE("Couldn't convert Array to String!")
```

<a id="sym-1262168"></a>

## Verse::VArrayBase::AsOptionalStringView

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 474 · function

```
TOptional<FUtf8StringView> Verse::VArrayBase::AsOptionalStringView() const
```

AST · строки 474–485

```
476 Если (GetArrayType() == EArrayType::None)
478   Возвращает FUtf8StringView()
480 Если (::Verse::IsNullTerminatedString(GetArrayType()))
482   Возвращает FUtf8StringView(GetData<UTF8CHAR>(), Num())
484 Возвращает {}
```

<a id="sym-1262169"></a>

## Verse::VArrayBase::AsStringView

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 487 · function

```
FUtf8StringView Verse::VArrayBase::AsStringView() const
```

AST · строки 487–494

```
489 Если (TOptional<FUtf8StringView> View = AsOptionalStringView())
491   Возвращает *View
493 Вызывает V_DIE("Couldn't convert Array to StringView!")
```

<a id="sym-1262170"></a>

## Verse::VArrayBase::Equals

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 496 · function

```
bool Verse::VArrayBase::Equals(const FUtf8StringView String) const
```

AST · строки 496–515

```
498 Если (GetArrayType() == EArrayType::VValue)
500   Цикл — for (uint32 Index = 0, End = Num(); Index < End; ++Index)
502     Объявляет — VValue Val = GetValue(Index);
503     Если (!Val.IsChar() || Val.AsChar() != String[Index])
505       Возвращает false
508   Возвращает true
510 Иначе
510   Если (::Verse::IsNullTerminatedString(GetArrayType()))
512     Возвращает AsStringView().Equals(String)
514 Возвращает false
```

<a id="sym-1262171"></a>

## Verse::VArrayBase::EqualImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 517 · prototype

```
AUTORTFM_DISABLE ECompares Verse::VArrayBase::EqualImpl(FAllocationContext Context,VCell * Other,const TFunction<void (::Verse::VValue,::Verse::VValue)> & HandlePlaceholder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262172"></a>

## Verse::VArrayBase::GetTypeHashImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 519 · prototype

```
uint32 Verse::VArrayBase::GetTypeHashImpl()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248830)

<a id="sym-1262173"></a>

## Verse::VArrayBase::MeltImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 521 · prototype

```
AUTORTFM_DISABLE VValue Verse::VArrayBase::MeltImpl(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262174"></a>

## Verse::VArrayBase::VisitMembersImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 523 · prototype

```
void Verse::VArrayBase::VisitMembersImpl(FAllocationContext Context,FDebuggerVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248832)

<a id="sym-1262175"></a>

## Verse::VArrayBase::AppendToStringImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 525 · prototype

```
AUTORTFM_DISABLE void Verse::VArrayBase::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262176"></a>

## Verse::VArrayBase::ToJSONImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 526 · prototype

```
AUTORTFM_DISABLE TSharedPtr<FJsonValue> Verse::VArrayBase::ToJSONImpl(FRunningContext,EValueJSONFormat,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback,uint32 RecursionDepth,FJsonObject * Defs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262177"></a>

## Verse::VArrayBase::SerializeLayoutImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 529 · prototype

```
AUTORTFM_DISABLE void Verse::VArrayBase::SerializeLayoutImpl(FAllocationContext Context,ArrayType * & This,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262178"></a>

## Verse::VArrayBase::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 530 · prototype

```
AUTORTFM_DISABLE void Verse::VArrayBase::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262179"></a>

## Verse::VArrayBase::FConstIterator::operator *

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 548 · function

```
VValue Verse::VArrayBase::FConstIterator::operator *() const
```

AST · строки 548–564

```
550 Выбор ветви — switch (ArrayType)
552   Ветка EArrayType::VValue
553     Возвращает Barrier->Get().Follow()
554   Ветка EArrayType::Int32
555     Возвращает VValue::FromInt32(*Int32)
556   Ветка EArrayType::Char8
557     Возвращает VValue::Char(*Char)
558   Ветка EArrayType::Char32
559     Возвращает VValue::Char32(*Char32)
560   Ветка EArrayType::None
561   Ветка default
562     Вызывает V_DIE("Unhandled EArrayType (%u) encountered!", static_cast<uint32>(ArrayType))
```

<a id="sym-1262180"></a>

## Verse::VArrayBase::FConstIterator::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 567 · function

```
V_FORCEINLINE bool Verse::VArrayBase::FConstIterator::operator ==(const FConstIterator & Rhs) const
```

Результат определяет оператор == для левого операнда Barrier и правого операнда Rhs.Barrier.

AST · строки 567–567

```
567 Возвращает Barrier == Rhs.Barrier
```

<a id="sym-1262181"></a>

## Verse::VArrayBase::FConstIterator::operator !=

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 568 · function

```
V_FORCEINLINE bool Verse::VArrayBase::FConstIterator::operator !=(const FConstIterator & Rhs) const
```

Результат определяет оператор != для левого операнда Barrier и правого операнда Rhs.Barrier.

AST · строки 568–568

```
568 Возвращает Barrier != Rhs.Barrier
```

<a id="sym-1262182"></a>

## Verse::VArrayBase::FConstIterator::operator ++

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 570 · function

```
FConstIterator & Verse::VArrayBase::FConstIterator::operator ++()
```

Границы Ctags · строки 570–591

```
572 Выбор ветви — switch (ArrayType)
574   Ветка EArrayType::VValue
575     Операция — ++Barrier
576     Выходит из ближайшего цикла или switch — break;
577   Ветка EArrayType::Int32
578     Операция — ++Int32
579     Выходит из ближайшего цикла или switch — break;
580   Ветка EArrayType::Char8
581     Операция — ++Char
582     Выходит из ближайшего цикла или switch — break;
583   Ветка EArrayType::Char32
584     Операция — ++Char32
585     Выходит из ближайшего цикла или switch — break;
586   Ветка EArrayType::None
587   Ветка default
588     Вызывает V_DIE("Unhandled EArrayType (%u) encountered!", static_cast<uint32>(ArrayType))
590 Возвращает *this
```

<a id="sym-1262183"></a>

## Verse::VArrayBase::FConstIterator::FConstIterator

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 595 · function

```
Verse::VArrayBase::FConstIterator::FConstIterator(const TWriteBarrier<VValue> * InCurrentValue)
```

AST · строки 595–597

```
596 Инициализирует — : Barrier(InCurrentValue) , ArrayType(EArrayType::VValue)
597 Пустое тело функции.
```

<a id="sym-1262184"></a>

## Verse::VArrayBase::FConstIterator::FConstIterator

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 598 · function

```
Verse::VArrayBase::FConstIterator::FConstIterator(const int32 * InCurrentValue)
```

AST · строки 598–600

```
599 Инициализирует — : Int32(InCurrentValue) , ArrayType(EArrayType::Int32)
600 Пустое тело функции.
```

<a id="sym-1262185"></a>

## Verse::VArrayBase::FConstIterator::FConstIterator

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 601 · function

```
Verse::VArrayBase::FConstIterator::FConstIterator(const UTF8CHAR * InCurrentValue)
```

AST · строки 601–603

```
602 Инициализирует — : Char(InCurrentValue) , ArrayType(EArrayType::Char8)
603 Пустое тело функции.
```

<a id="sym-1262186"></a>

## Verse::VArrayBase::FConstIterator::FConstIterator

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 604 · function

```
Verse::VArrayBase::FConstIterator::FConstIterator(const UTF32CHAR * InCurrentValue)
```

AST · строки 604–606

```
605 Инициализирует — : Char32(InCurrentValue) , ArrayType(EArrayType::Char32)
606 Пустое тело функции.
```

<a id="sym-1262187"></a>

## Verse::VArrayBase::FConstIterator::FConstIterator

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 607 · function

```
Verse::VArrayBase::FConstIterator::FConstIterator(const void * InCurrentValue)
```

AST · строки 607–609

```
608 Инициализирует — : None(InCurrentValue) , ArrayType(EArrayType::None)
609 Пустое тело функции.
```

<a id="sym-1262188"></a>

## Verse::VArrayBase::begin

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 612 · prototype

```
FConstIterator Verse::VArrayBase::begin() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248838)

<a id="sym-1262189"></a>

## Verse::VArrayBase::end

Source/Runtime/CoreUObject/Public/VerseVM/VVMArrayBase.h, строка 613 · prototype

```
FConstIterator Verse::VArrayBase::end() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248839)

<a id="sym-1262190"></a>

## Verse::CompilerFence

Source/Runtime/CoreUObject/Public/VerseVM/VVMAtomics.h, строка 16 · function

```
void Verse::CompilerFence()
```

AST · строки 16–24

```
18 Ветка препроцессора — #if PLATFORM_WINDOWS
19   Вызывает _ReadWriteBarrier()
20   Ветка препроцессора — #else
21     Операция — asm volatile("" :: : "memory")
```

<a id="sym-1262191"></a>

## Verse::ArmDmb

Source/Runtime/CoreUObject/Public/VerseVM/VVMAtomics.h, строка 29 · function

```
void Verse::ArmDmb()
```

AST · строки 29–33

```
31 Операция — asm volatile("dmb ish" :: : "memory")
```

<a id="sym-1262192"></a>

## Verse::ArmDmbSt

Source/Runtime/CoreUObject/Public/VerseVM/VVMAtomics.h, строка 36 · function

```
void Verse::ArmDmbSt()
```

AST · строки 36–40

```
38 Операция — asm volatile("dmb ishst" :: : "memory")
```

<a id="sym-1262193"></a>

## Verse::ArmIsb

Source/Runtime/CoreUObject/Public/VerseVM/VVMAtomics.h, строка 42 · function

```
void Verse::ArmIsb()
```

AST · строки 42–46

```
44 Операция — asm volatile("isb" :: : "memory")
```

<a id="sym-1262194"></a>

## Verse::LoadLoadFence

Source/Runtime/CoreUObject/Public/VerseVM/VVMAtomics.h, строка 48 · function

```
void Verse::LoadLoadFence()
```

Передаёт управление ArmDmb без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает ArmDmb()
```

<a id="sym-1262195"></a>

## Verse::LoadStoreFence

Source/Runtime/CoreUObject/Public/VerseVM/VVMAtomics.h, строка 52 · function

```
void Verse::LoadStoreFence()
```

Передаёт управление ArmDmb без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает ArmDmb()
```

<a id="sym-1262196"></a>

## Verse::StoreLoadFence

Source/Runtime/CoreUObject/Public/VerseVM/VVMAtomics.h, строка 56 · function

```
void Verse::StoreLoadFence()
```

Передаёт управление ArmDmb без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает ArmDmb()
```

<a id="sym-1262197"></a>

## Verse::StoreStoreFence

Source/Runtime/CoreUObject/Public/VerseVM/VVMAtomics.h, строка 60 · function

```
void Verse::StoreStoreFence()
```

Передаёт управление ArmDmbSt без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает ArmDmbSt()
```

<a id="sym-1262198"></a>

## Verse::CrossModifyingCodeFence

Source/Runtime/CoreUObject/Public/VerseVM/VVMAtomics.h, строка 64 · function

```
void Verse::CrossModifyingCodeFence()
```

Передаёт управление ArmIsb без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает ArmIsb()
```

<a id="sym-1262199"></a>

## Verse::X86Ortop

Source/Runtime/CoreUObject/Public/VerseVM/VVMAtomics.h, строка 71 · function

```
void Verse::X86Ortop()
```

AST · строки 71–79

```
73 Ветка препроцессора — #if PLATFORM_WINDOWS
74   Вызывает FGenericPlatformMisc::MemoryBarrier()
75   Ветка препроцессора — #else
76     Операция — asm volatile("lock; orl $0, (%%rsp)" :: : "memory")
```

<a id="sym-1262200"></a>

## Verse::X86Cpuid

Source/Runtime/CoreUObject/Public/VerseVM/VVMAtomics.h, строка 81 · function

```
void Verse::X86Cpuid()
```

AST · строки 81–94

```
83 Ветка препроцессора — #if PLATFORM_WINDOWS
84   Объявляет — int info[4];
85   Вызывает __cpuid(info, 0)
86   Ветка препроцессора — #else
87     Объявляет — intptr_t a = 0, b, c, d;
88     Операция — asm volatile( "cpuid" : "+a"(a), "=b"(b), "=c"(c), "=d"(d) : : "memory")
```

<a id="sym-1262201"></a>

## Verse::LoadLoadFence

Source/Runtime/CoreUObject/Public/VerseVM/VVMAtomics.h, строка 96 · function

```
void Verse::LoadLoadFence()
```

Передаёт управление CompilerFence без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает CompilerFence()
```

<a id="sym-1262202"></a>

## Verse::LoadStoreFence

Source/Runtime/CoreUObject/Public/VerseVM/VVMAtomics.h, строка 100 · function

```
void Verse::LoadStoreFence()
```

Передаёт управление CompilerFence без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает CompilerFence()
```

<a id="sym-1262203"></a>

## Verse::StoreLoadFence

Source/Runtime/CoreUObject/Public/VerseVM/VVMAtomics.h, строка 104 · function

```
void Verse::StoreLoadFence()
```

Передаёт управление X86Ortop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает X86Ortop()
```

<a id="sym-1262204"></a>

## Verse::StoreStoreFence

Source/Runtime/CoreUObject/Public/VerseVM/VVMAtomics.h, строка 108 · function

```
void Verse::StoreStoreFence()
```

Передаёт управление CompilerFence без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает CompilerFence()
```

<a id="sym-1262205"></a>

## Verse::CrossModifyingCodeFence

Source/Runtime/CoreUObject/Public/VerseVM/VVMAtomics.h, строка 112 · function

```
void Verse::CrossModifyingCodeFence()
```

Передаёт управление X86Cpuid без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает X86Cpuid()
```

<a id="sym-1262206"></a>

## Verse::LoadLoadFence

Source/Runtime/CoreUObject/Public/VerseVM/VVMAtomics.h, строка 119 · function

```
void Verse::LoadLoadFence()
```

Передаёт управление std::atomic_thread_fence с аргументами std::memory_order_seq_cst. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает std::atomic_thread_fence(std::memory_order_seq_cst)
```

<a id="sym-1262207"></a>

## Verse::LoadStoreFence

Source/Runtime/CoreUObject/Public/VerseVM/VVMAtomics.h, строка 123 · function

```
void Verse::LoadStoreFence()
```

Передаёт управление std::atomic_thread_fence с аргументами std::memory_order_seq_cst. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает std::atomic_thread_fence(std::memory_order_seq_cst)
```

<a id="sym-1262208"></a>

## Verse::StoreLoadFence

Source/Runtime/CoreUObject/Public/VerseVM/VVMAtomics.h, строка 127 · function

```
void Verse::StoreLoadFence()
```

Передаёт управление std::atomic_thread_fence с аргументами std::memory_order_seq_cst. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает std::atomic_thread_fence(std::memory_order_seq_cst)
```

<a id="sym-1262209"></a>

## Verse::StoreStoreFence

Source/Runtime/CoreUObject/Public/VerseVM/VVMAtomics.h, строка 131 · function

```
void Verse::StoreStoreFence()
```

Передаёт управление std::atomic_thread_fence с аргументами std::memory_order_seq_cst. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает std::atomic_thread_fence(std::memory_order_seq_cst)
```

<a id="sym-1262210"></a>

## Verse::CrossModifyingCodeFence

Source/Runtime/CoreUObject/Public/VerseVM/VVMAtomics.h, строка 135 · function

```
void Verse::CrossModifyingCodeFence()
```

Передаёт управление std::atomic_thread_fence с аргументами std::memory_order_seq_cst. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает std::atomic_thread_fence(std::memory_order_seq_cst)
```

<a id="sym-1262211"></a>

## Verse::TAux::TAux

Source/Runtime/CoreUObject/Public/VerseVM/VVMAux.h, строка 22 · function

```
Verse::TAux::TAux()
```

AST · строки 22–23

```
23 Инициализирует — : Ptr(nullptr)
23 Пустое тело функции.
```

<a id="sym-1262212"></a>

## Verse::TAux::TAux

Source/Runtime/CoreUObject/Public/VerseVM/VVMAux.h, строка 24 · function

```
Verse::TAux::TAux(void * InPtr)
```

AST · строки 24–25

```
25 Инициализирует — : Ptr(static_cast<T*>(InPtr))
25 Пустое тело функции.
```

<a id="sym-1262213"></a>

## Verse::TAux::GetPtr

Source/Runtime/CoreUObject/Public/VerseVM/VVMAux.h, строка 27 · function

```
T * Verse::TAux::GetPtr()
```

AST · строки 27–27

```
27 Возвращает Ptr
```

<a id="sym-1262214"></a>

## Verse::TAux::operator bool

Source/Runtime/CoreUObject/Public/VerseVM/VVMAux.h, строка 29 · function

```
Verse::TAux::operator bool() const
```

Границы Ctags · строки 29–29

```
29 Возвращает !!(Ptr)
```

<a id="sym-1262215"></a>

## Verse::TAux::operator *

Source/Runtime/CoreUObject/Public/VerseVM/VVMAux.h, строка 31 · function

```
T & Verse::TAux::operator *()
```

Границы Ctags · строки 31–35

```
33 Вызывает check(Ptr)
34 Возвращает *Ptr
```

<a id="sym-1262216"></a>

## Verse::TAux::operator ->

Source/Runtime/CoreUObject/Public/VerseVM/VVMAux.h, строка 36 · function

```
T * Verse::TAux::operator ->()
```

AST · строки 36–40

```
38 Вызывает check(Ptr)
39 Возвращает Ptr
```

<a id="sym-1262217"></a>

## Verse::TAux::operator []

Source/Runtime/CoreUObject/Public/VerseVM/VVMAux.h, строка 41 · function

```
T & Verse::TAux::operator [](size_t Index)
```

Возвращает результат индексирования Ptr значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Ptr.

Границы Ctags · строки 41–44

```
43 Возвращает Ptr[Index]
```

<a id="sym-1262218"></a>

## Verse::TAux::TAux

Source/Runtime/CoreUObject/Public/VerseVM/VVMAux.h, строка 54 · function

```
Verse::TAux::TAux()
```

AST · строки 54–55

```
55 Инициализирует — : Ptr(nullptr)
55 Пустое тело функции.
```

<a id="sym-1262219"></a>

## Verse::TAux::TAux

Source/Runtime/CoreUObject/Public/VerseVM/VVMAux.h, строка 56 · function

```
Verse::TAux::TAux(void * InPtr)
```

AST · строки 56–57

```
57 Инициализирует — : Ptr(InPtr)
57 Пустое тело функции.
```

<a id="sym-1262220"></a>

## Verse::TAux::GetPtr

Source/Runtime/CoreUObject/Public/VerseVM/VVMAux.h, строка 59 · function

```
void * Verse::TAux::GetPtr()
```

AST · строки 59–59

```
59 Возвращает Ptr
```

<a id="sym-1262221"></a>

## Verse::TAux::operator bool

Source/Runtime/CoreUObject/Public/VerseVM/VVMAux.h, строка 61 · function

```
Verse::TAux::operator bool() const
```

Границы Ctags · строки 61–61

```
61 Возвращает !!(Ptr)
```

<a id="sym-1262222"></a>

## Verse::VBitMap::VBitMap

Source/Runtime/CoreUObject/Public/VerseVM/VVMBitMap.h, строка 21 · prototype

```
Verse::VBitMap::VBitMap()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1262223"></a>

## Verse::VBitMap::VBitMap

Source/Runtime/CoreUObject/Public/VerseVM/VVMBitMap.h, строка 23 · function

```
AUTORTFM_DISABLE Verse::VBitMap::VBitMap(FAllocationContext Context,uint32 InSize,bool bSet=false)
```

Передаёт управление Init с аргументами Context, InSize, bSet. Сам вызов записан как отдельная инструкция.

AST · строки 23–23

```
23 Вызывает Init(Context, InSize, bSet)
```

<a id="sym-1262224"></a>

## Verse::VBitMap::VBitMap

Source/Runtime/CoreUObject/Public/VerseVM/VVMBitMap.h, строка 24 · function

```
AUTORTFM_DISABLE Verse::VBitMap::VBitMap(FAllocationContext Context,const VBitMap & Other)
```

AST · строки 24–34

```
26 Если (VHeapInt* HeapInt = Other.Storage.Get().DynamicCast<VHeapInt>())
28   Вызывает Storage.Set(Context, VInt(VValue(*VHeapInt::Copy(Context, *HeapInt))))
30 Иначе
32   Записывает в Storage значение Other.Storage
```

<a id="sym-1262225"></a>

## Verse::VBitMap::Init

Source/Runtime/CoreUObject/Public/VerseVM/VVMBitMap.h, строка 36 · function

```
AUTORTFM_DISABLE void Verse::VBitMap::Init(FAllocationContext Context,uint32 InSize,bool bSet=false)
```

AST · строки 36–62

```
38 Если (InSize < NumDigitBits)
40   Объявляет — int32 Int32 = 0;
41   Если (bSet)
43     Записывает в Int32 значение (1 << InSize) - 1
45   Вызывает Storage.Set(Context, VInt(Int32))
47 Иначе
49   Объявляет — uint64 Size = FMath::DivideAndRoundUp<uint64>(InSize, NumDigitBits);
50   Объявляет — VHeapInt* HeapInt = VHeapInt::CreateWithLength(Context, Size);
51   Вызывает HeapInt->Initialize(VHeapInt::InitializationType::WithZero)
52   Если (bSet)
54     Цикл — for (uint32 Index = 0; Index < HeapInt->GetLength() - 1; ++Index)
56       Вызывает HeapInt->SetDigit(Index, UINT32_MAX)
58     Вызывает HeapInt->SetDigit(HeapInt->GetLength() - 1, InSize % NumDigitBits == 0 ? UINT32_MAX : (1 << InSize % NumDigitBits) - 1)
60   Вызывает Storage.Set(Context, VInt(VValue(*HeapInt)))
```

<a id="sym-1262226"></a>

## Verse::VBitMap::Equals

Source/Runtime/CoreUObject/Public/VerseVM/VVMBitMap.h, строка 64 · function

```
AUTORTFM_DISABLE bool Verse::VBitMap::Equals(FAllocationContext Context,const VBitMap & Other) const
```

AST · строки 64–71

```
66 Если (!Storage || !Other.Storage)
68   Возвращает Storage == Other.Storage
70 Возвращает VInt::Eq(Context, Storage.Get(), Other.Storage.Get())
```

<a id="sym-1262227"></a>

## Verse::VBitMap::SetBit

Source/Runtime/CoreUObject/Public/VerseVM/VVMBitMap.h, строка 73 · function

```
void Verse::VBitMap::SetBit(FAllocationContext Context,uint32 BitIndex)
```

AST · строки 73–84

```
75 Вызывает checkSlow(BitIndex < Size())
76 Если (IsInt32())
78   Вызывает Storage.Set(Context, VInt(AsInt32() | (1 << BitIndex)))
80 Иначе
82   Обновляет DigitRef(BitIndex) операцией |= с (1 << BitIndex % NumDigitBits)
```

<a id="sym-1262228"></a>

## Verse::VBitMap::UnsetBit

Source/Runtime/CoreUObject/Public/VerseVM/VVMBitMap.h, строка 86 · function

```
void Verse::VBitMap::UnsetBit(FAllocationContext Context,uint32 BitIndex)
```

AST · строки 86–97

```
88 Вызывает checkSlow(BitIndex < Size())
89 Если (IsInt32())
91   Вызывает Storage.Set(Context, VInt(AsInt32() & ~(1 << BitIndex)))
93 Иначе
95   Обновляет DigitRef(BitIndex) операцией &= с ~(1 << BitIndex % NumDigitBits)
```

<a id="sym-1262229"></a>

## Verse::VBitMap::CheckBit

Source/Runtime/CoreUObject/Public/VerseVM/VVMBitMap.h, строка 100 · function

```
bool Verse::VBitMap::CheckBit(uint32 BitIndex)
```

AST · строки 100–111

```
102 Вызывает checkSlow(BitIndex < Size())
103 Если (IsInt32())
105   Возвращает AsInt32() & (1 << BitIndex)
107 Иначе
109   Возвращает DigitRef(BitIndex) & (1 << BitIndex % NumDigitBits)
```

<a id="sym-1262230"></a>

## Verse::VBitMap::Clear

Source/Runtime/CoreUObject/Public/VerseVM/VVMBitMap.h, строка 113 · function

```
void Verse::VBitMap::Clear(FAllocationContext Context)
```

AST · строки 113–124

```
115 Если (IsInt32())
117   Вызывает Storage.Set(Context, VInt(0))
119 Иначе
121   Объявляет — VHeapInt& HeapInt = Storage.Get().StaticCast<VHeapInt>();
122   Вызывает memset(HeapInt.DataStorage(), 0, HeapInt.GetLength() * sizeof(VHeapInt::Digit))
```

<a id="sym-1262231"></a>

## Verse::VBitMap::IsZero

Source/Runtime/CoreUObject/Public/VerseVM/VVMBitMap.h, строка 126 · function

```
bool Verse::VBitMap::IsZero()
```

AST · строки 126–129

```
128 Возвращает Storage.Get().IsZero()
```

<a id="sym-1262232"></a>

## Verse::VBitMap::Size

Source/Runtime/CoreUObject/Public/VerseVM/VVMBitMap.h, строка 131 · function

```
uint64 Verse::VBitMap::Size()
```

AST · строки 131–142

```
133 Если (IsInt32())
135   Возвращает NumDigitBits
137 Иначе
139   Объявляет — VHeapInt& HeapInt = Storage.Get().StaticCast<VHeapInt>();
140   Возвращает HeapInt.GetLength() * NumDigitBits
```

<a id="sym-1262233"></a>

## Verse::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMBitMap.h, строка 145 · function

```
void Verse::Visit(TVisitor & Visitor,VBitMap & Value)
```

AST · строки 145–148

```
147 Вызывает Visitor.Visit(Value.Storage, TEXT("Storage"))
```

<a id="sym-1262234"></a>

## Verse::VBitMap::DigitRef

Source/Runtime/CoreUObject/Public/VerseVM/VVMBitMap.h, строка 151 · function

```
uint32 & Verse::VBitMap::DigitRef(uint64 BitIndex)
```

Границы Ctags · строки 151–154

```
153 Возвращает Storage.Get().StaticCast<VHeapInt>().DataStorage()[BitIndex / NumDigitBits]
```

<a id="sym-1262235"></a>

## Verse::VBitMap::AsInt32

Source/Runtime/CoreUObject/Public/VerseVM/VVMBitMap.h, строка 156 · function

```
int32 Verse::VBitMap::AsInt32()
```

AST · строки 156–159

```
158 Возвращает Storage.Get().AsInt32()
```

<a id="sym-1262236"></a>

## Verse::VBitMap::IsInt32

Source/Runtime/CoreUObject/Public/VerseVM/VVMBitMap.h, строка 161 · function

```
bool Verse::VBitMap::IsInt32()
```

AST · строки 161–164

```
163 Возвращает Storage.Get().IsInt32()
```

<a id="sym-1262237"></a>

## Verse::GetTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMBitMap.h, строка 167 · function

```
uint32 Verse::GetTypeHash(const VBitMap & BitMap)
```

Возвращает результат GetTypeHash с аргументами BitMap.Storage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает GetTypeHash(BitMap.Storage)
```

<a id="sym-1262238"></a>

## Verse::ToString

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 37 · prototype

```
const char * Verse::ToString(EOpcode Opcode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262239"></a>

## Verse::IsBranch

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 39 · function

```
bool Verse::IsBranch(EOpcode Opcode)
```

AST · строки 39–68

```
41 Выбор ветви — switch (Opcode)
43   Ветка EOpcode::Jump
44   Ветка EOpcode::JumpIfInitialized
45   Ветка EOpcode::Switch
46   Ветка EOpcode::LtFastFail
47   Ветка EOpcode::LteFastFail
48   Ветка EOpcode::GtFastFail
49   Ветка EOpcode::GteFastFail
50   Ветка EOpcode::EqFastFail
51   Ветка EOpcode::NeqFastFail
52   Ветка EOpcode::ArrayIndexFastFail
53   Ветка EOpcode::TypeCastFastFail
54   Ветка EOpcode::QueryFastFail
55   Ветка EOpcode::CanFastAppendToArrayFastFail
56   Ветка EOpcode::CreateField
57   Ветка EOpcode::CreateFieldICValueObjectConstant
58   Ветка EOpcode::CreateFieldICValueObjectField
59   Ветка EOpcode::CreateFieldICNativeStruct
60   Ветка EOpcode::CreateFieldICUObject
61   Ветка EOpcode::EndTask
62   Ветка EOpcode::Yield
63   Ветка EOpcode::JumpIfDefaultSubObject
64     Возвращает true
65   Ветка default
66     Возвращает false
```

<a id="sym-1262240"></a>

## Verse::IsTerminal

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 70 · function

```
bool Verse::IsTerminal(EOpcode Opcode)
```

AST · строки 70–82

```
72 Выбор ветви — switch (Opcode)
74   Ветка EOpcode::Err
75   Ветка EOpcode::ResumeUnwind
76   Ветка EOpcode::Return
77   Ветка EOpcode::ReturnTrailed
78     Возвращает true
79   Ветка default
80     Возвращает false
```

<a id="sym-1262241"></a>

## Verse::MightFallThrough

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 84 · function

```
bool Verse::MightFallThrough(EOpcode Opcode)
```

AST · строки 84–127

```
86 Если (IsTerminal(Opcode))
88   Возвращает false
91 Если (!IsBranch(Opcode))
93   Возвращает true
96 Выбор ветви — switch (Opcode)
98   Ветка EOpcode::Jump
99   Ветка EOpcode::Switch
100   Ветка EOpcode::EndTask
101   Ветка EOpcode::Yield
102     Возвращает false
103   Ветка EOpcode::JumpIfInitialized
104   Ветка EOpcode::LtFastFail
105   Ветка EOpcode::LteFastFail
106   Ветка EOpcode::GtFastFail
107   Ветка EOpcode::GteFastFail
108   Ветка EOpcode::EqFastFail
109   Ветка EOpcode::NeqFastFail
110   Ветка EOpcode::ArrayIndexFastFail
111   Ветка EOpcode::TypeCastFastFail
112   Ветка EOpcode::QueryFastFail
113   Ветка EOpcode::CanFastAppendToArrayFastFail
114   Ветка EOpcode::CreateField
115   Ветка EOpcode::CreateFieldICValueObjectConstant
116   Ветка EOpcode::CreateFieldICValueObjectField
117   Ветка EOpcode::CreateFieldICNativeStruct
118   Ветка EOpcode::CreateFieldICUObject
119   Ветка EOpcode::JumpIfDefaultSubObject
120     Возвращает true
121   Ветка default
122     Выходит из ближайшего цикла или switch — break;
125 Вызывает VERSE_UNREACHABLE()
126 Возвращает false
```

<a id="sym-1262242"></a>

## Verse::IsAnyDef

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 138 · function

```
bool Verse::IsAnyDef(EOperandRole Role)
```

AST · строки 138–149

```
140 Выбор ветви — switch (Role)
142   Ветка EOperandRole::Use
143   Ветка EOperandRole::Immediate
144     Возвращает false
145   Ветка EOperandRole::ClobberDef
146   Ветка EOperandRole::UnifyDef
147     Возвращает true
```

<a id="sym-1262243"></a>

## Verse::IsAnyUse

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 151 · function

```
bool Verse::IsAnyUse(EOperandRole Role)
```

AST · строки 151–162

```
153 Выбор ветви — switch (Role)
155   Ветка EOperandRole::Use
156   Ветка EOperandRole::UnifyDef
157     Возвращает true
158   Ветка EOperandRole::Immediate
159   Ветка EOperandRole::ClobberDef
160     Возвращает false
```

<a id="sym-1262244"></a>

## Verse::FRegisterIndex::operator bool

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 176 · function

```
Verse::FRegisterIndex::operator bool() const
```

Результат определяет оператор < для левого операнда Index и правого операнда UNINITIALIZED.

Границы Ctags · строки 176–176

```
176 Возвращает Index < UNINITIALIZED
```

<a id="sym-1262245"></a>

## Verse::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 177 · function

```
bool Verse::operator ==(FRegisterIndex Left,FRegisterIndex Right)
```

Результат определяет оператор == для левого операнда Left.Index и правого операнда Right.Index.

AST · строки 177–177

```
177 Возвращает Left.Index == Right.Index
```

<a id="sym-1262246"></a>

## Verse::operator !=

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 178 · function

```
bool Verse::operator !=(FRegisterIndex Left,FRegisterIndex Right)
```

Результат определяет оператор != для левого операнда Left.Index и правого операнда Right.Index.

AST · строки 178–178

```
178 Возвращает Left.Index != Right.Index
```

<a id="sym-1262247"></a>

## Verse::FRegisterIndex::operator <

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 179 · function

```
bool Verse::FRegisterIndex::operator <(const FRegisterIndex & Other) const
```

Результат определяет оператор < для левого операнда Index и правого операнда Other.Index.

AST · строки 179–179

```
179 Возвращает Index < Other.Index
```

<a id="sym-1262248"></a>

## Verse::FRegisterIndex::operator >=

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 180 · function

```
bool Verse::FRegisterIndex::operator >=(const FRegisterIndex & Other) const
```

Результат определяет оператор >= для левого операнда Index и правого операнда Other.Index.

AST · строки 180–180

```
180 Возвращает Index >= Other.Index
```

<a id="sym-1262249"></a>

## Verse::FRegisterIndex::operator ++

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 181 · function

```
FRegisterIndex & Verse::FRegisterIndex::operator ++()
```

Границы Ctags · строки 181–185

```
183 Операция — ++Index
184 Возвращает *this
```

<a id="sym-1262250"></a>

## Verse::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 188 · function

```
void Verse::Visit(TVisitor & Visitor,FRegisterIndex & Value)
```

AST · строки 188–191

```
190 Вызывает Visitor.Visit(Value.Index, TEXT("Index"))
```

<a id="sym-1262251"></a>

## Verse::GetTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 194 · function

```
uint32 Verse::GetTypeHash(FRegisterIndex Register)
```

AST · строки 194–197

```
196 Возвращает ::GetTypeHash(Register.Index)
```

<a id="sym-1262252"></a>

## Verse::FValueOperand::FValueOperand

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 218 · function

```
Verse::FValueOperand::FValueOperand()
```

AST · строки 218–221

```
219 Инициализирует — : Index(UNINITIALIZED)
220 Пустое тело функции.
```

<a id="sym-1262253"></a>

## Verse::FValueOperand::FValueOperand

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 223 · function

```
Verse::FValueOperand::FValueOperand(FRegisterIndex Register)
```

AST · строки 223–228

```
224 Инициализирует — : Index(Register.Index)
226 Вызывает check(Register.Index < UNINITIALIZED)
227 Вызывает check(IsRegister())
```

<a id="sym-1262254"></a>

## Verse::FValueOperand::FValueOperand

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 229 · function

```
Verse::FValueOperand::FValueOperand(FConstantIndex Constant)
```

AST · строки 229–234

```
230 Инициализирует — : Index{~Constant.Index}
232 Вызывает check(Constant.Index <= UNINITIALIZED)
233 Вызывает check(IsConstant())
```

<a id="sym-1262255"></a>

## Verse::FValueOperand::IsRegister

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 236 · function

```
V_FORCEINLINE bool Verse::FValueOperand::IsRegister() const
```

Результат определяет оператор < для левого операнда Index и правого операнда UNINITIALIZED.

AST · строки 236–236

```
236 Возвращает Index < UNINITIALIZED
```

<a id="sym-1262256"></a>

## Verse::FValueOperand::IsConstant

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 237 · function

```
V_FORCEINLINE bool Verse::FValueOperand::IsConstant() const
```

Результат определяет оператор < для левого операнда UNINITIALIZED и правого операнда Index.

AST · строки 237–237

```
237 Возвращает UNINITIALIZED < Index
```

<a id="sym-1262257"></a>

## Verse::FValueOperand::operator bool

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 238 · function

```
V_FORCEINLINE Verse::FValueOperand::operator bool() const
```

Результат определяет оператор != для левого операнда Index и правого операнда UNINITIALIZED.

Границы Ctags · строки 238–238

```
238 Возвращает Index != UNINITIALIZED
```

<a id="sym-1262258"></a>

## Verse::FValueOperand::AsRegister

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 240 · function

```
V_FORCEINLINE FRegisterIndex & Verse::FValueOperand::AsRegister()
```

Границы Ctags · строки 240–244

```
242 Вызывает checkSlow(IsRegister())
243 Возвращает Register
```

<a id="sym-1262259"></a>

## Verse::FValueOperand::AsConstant

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 246 · function

```
V_FORCEINLINE FConstantIndex Verse::FValueOperand::AsConstant() const
```

AST · строки 246–250

```
248 Вызывает checkSlow(IsConstant())
249 Возвращает FConstantIndex{~Index}
```

<a id="sym-1262260"></a>

## Verse::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 253 · function

```
void Verse::Visit(TVisitor & Visitor,FValueOperand & Value)
```

AST · строки 253–256

```
255 Вызывает Visitor.Visit(Value.Index, TEXT("Index"))
```

<a id="sym-1262261"></a>

## Verse::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 266 · function

```
void Verse::Visit(TVisitor & Visitor,TOperandRange & Value)
```

AST · строки 266–266

```
266 Пустое тело функции.
```

<a id="sym-1262262"></a>

## Verse::FOp::FOp

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 280 · function

```
Verse::FOp::FOp(const EOpcode InOpcode)
```

AST · строки 280–281

```
281 Инициализирует — : Opcode(InOpcode)
281 Пустое тело функции.
```

<a id="sym-1262263"></a>

## Verse::FOp::ForEachReg

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 286 · prototype

```
void Verse::FOp::ForEachReg(VProcedure & Procedure,FunctionType && Function)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261774)

Комментарий исходника

```
Function should take as parameters (EOperandRole, FRegisterIndex) where FRegisterIndex can be a reference or a value.
This vends the registers used in this FOp.
```

<a id="sym-1262264"></a>

## Verse::FOp::ForEachJump

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 291 · prototype

```
void Verse::FOp::ForEachJump(VProcedure &,FunctionType && Function)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261780)

Комментарий исходника

```
Function should take as parameters (FLabelOffset, const TCHAR*) where FLabelOffset can be a reference or a value.
This vends the jumps used in this FOp.
```

<a id="sym-1262265"></a>

## Verse::FOp::ForEachRegImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 295 · prototype

```
void Verse::FOp::ForEachRegImpl(VProcedure &,FRegisterIndex & Register,FunctionType && Function)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261775)

<a id="sym-1262266"></a>

## Verse::FOp::ForEachRegImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 298 · prototype

```
void Verse::FOp::ForEachRegImpl(VProcedure &,FValueOperand & Operand,FunctionType && Function)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261776)

<a id="sym-1262267"></a>

## Verse::FOp::ForEachRegImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 301 · prototype

```
void Verse::FOp::ForEachRegImpl(VProcedure &,TWriteBarrier<CellType> &,FunctionType &&)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261777)

<a id="sym-1262268"></a>

## Verse::FOp::ForEachRegImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 304 · prototype

```
void Verse::FOp::ForEachRegImpl(VProcedure & Procedure,TOperandRange<FValueOperand> ValueOperands,FunctionType && Function)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261778)

<a id="sym-1262269"></a>

## Verse::FOp::ForEachRegImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 307 · prototype

```
void Verse::FOp::ForEachRegImpl(VProcedure &,TOperandRange<TWriteBarrier<CellType>>,FunctionType &&)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261779)

<a id="sym-1262270"></a>

## Verse::FOp::ForEachJumpImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 310 · prototype

```
void Verse::FOp::ForEachJumpImpl(VProcedure &,TOperandRange<FLabelOffset> LabelOffsets,const TCHAR * Name,FunctionType &&)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261781)

<a id="sym-1262271"></a>

## Verse::FOp::ForEachJumpImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 313 · prototype

```
void Verse::FOp::ForEachJumpImpl(VProcedure &,FLabelOffset &,const TCHAR * Name,FunctionType &&)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261782)

<a id="sym-1262272"></a>

## Verse::FLabelOffset::GetLabeledPC

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 320 · function

```
FOp * Verse::FLabelOffset::GetLabeledPC() const
```

AST · строки 320–323

```
322 Возвращает const_cast<FOp*>(BitCast<const FOp*>(BitCast<const uint8*>(this) + Offset))
```

<a id="sym-1262273"></a>

## Verse::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 326 · function

```
void Verse::Visit(TVisitor & Visitor,FLabelOffset & Value)
```

AST · строки 326–329

```
328 Вызывает Visitor.Visit(Value.Offset, TEXT("Index"))
```

<a id="sym-1262274"></a>

## Verse::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 341 · function

```
void Verse::Visit(TVisitor & Visitor,FUnwindEdge & Value)
```

AST · строки 341–346

```
343 Вызывает Visitor.Visit(Value.Begin, TEXT("Begin"))
344 Вызывает Visitor.Visit(Value.End, TEXT("End"))
345 Вызывает Visitor.Visit(Value.OnUnwind, TEXT("OnUnwind"))
```

<a id="sym-1262275"></a>

## Verse::FNamedParam::FNamedParam

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 355 · prototype

```
Verse::FNamedParam::FNamedParam()
```

Явное объявление · строки 355–355

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1262276"></a>

## Verse::FNamedParam::FNamedParam

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 357 · function

```
Verse::FNamedParam::FNamedParam(FAccessContext Context,VUniqueString & InName,FRegisterIndex InIndex)
```

AST · строки 357–361

```
358 Инициализирует — : Name(Context, InName) , Index(InIndex)
360 Пустое тело функции.
```

<a id="sym-1262277"></a>

## Verse::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 364 · function

```
void Verse::Visit(TVisitor & Visitor,FNamedParam & Value)
```

AST · строки 364–368

```
366 Вызывает Visitor.Visit(Value.Name, TEXT("Name"))
367 Вызывает Visitor.Visit(Value.Index, TEXT("Index"))
```

<a id="sym-1262278"></a>

## Verse::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 379 · function

```
void Verse::Visit(TVisitor & Visitor,FOpLocation & Value)
```

AST · строки 379–383

```
381 Вызывает Visitor.Visit(Value.Begin, TEXT("Begin"))
382 Вызывает Visitor.Visit(Value.Location, TEXT("Location"))
```

<a id="sym-1262279"></a>

## Verse::GetLocation

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 386 · prototype

```
const FLocation * Verse::GetLocation(FOpLocation * First,FOpLocation * Last,uint32 OpOffset)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 127](symbols-1264.md#sym-1263814)

<a id="sym-1262280"></a>

## Verse::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 392 · function

```
bool Verse::operator ==(FFailureContextId Left,FFailureContextId Right)
```

Результат определяет оператор == для левого операнда Left.Id и правого операнда Right.Id.

AST · строки 392–395

```
394 Возвращает Left.Id == Right.Id
```

<a id="sym-1262281"></a>

## Verse::GetTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecode.h, строка 397 · function

```
uint32 Verse::GetTypeHash(FFailureContextId Arg)
```

AST · строки 397–401

```
399 Объявляет — using ::GetTypeHash;
400 Возвращает GetTypeHash(Arg.Id)
```

<a id="sym-1262282"></a>

## Verse::BytecodeAnalysis::FBasicBlock::First

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 25 · function

```
uint32 Verse::BytecodeAnalysis::FBasicBlock::First() const
```

Возвращает результат индексирования Bytecodes значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Bytecodes.

AST · строки 25–25

```
25 Возвращает Bytecodes[0]
```

<a id="sym-1262283"></a>

## Verse::BytecodeAnalysis::FBasicBlock::Last

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 26 · function

```
uint32 Verse::BytecodeAnalysis::FBasicBlock::Last() const
```

Возвращает результат Bytecodes.Last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает Bytecodes.Last()
```

<a id="sym-1262284"></a>

## Verse::BytecodeAnalysis::FBasicBlock::Contains

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 28 · function

```
bool Verse::BytecodeAnalysis::FBasicBlock::Contains(uint32 BytecodeOffset) const
```

AST · строки 28–28

```
28 Возвращает First() <= BytecodeOffset && BytecodeOffset <= Last()
```

<a id="sym-1262285"></a>

## Verse::BytecodeAnalysis::FFailureContext::FFailureContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 40 · function

```
Verse::BytecodeAnalysis::FFailureContext::FFailureContext(FFailureContextId Id,FOp * FailurePC,FFailureContext * Parent)
```

AST · строки 40–45

```
41 Инициализирует — : Id(Id) , FailurePC(FailurePC) , Parent(Parent)
44 Пустое тело функции.
```

<a id="sym-1262286"></a>

## Verse::BytecodeAnalysis::FTask::FTask

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 53 · function

```
Verse::BytecodeAnalysis::FTask::FTask(FOp * YieldPC)
```

AST · строки 53–56

```
54 Инициализирует — : YieldPC(YieldPC)
55 Пустое тело функции.
```

<a id="sym-1262287"></a>

## Verse::BytecodeAnalysis::FCFG::GetJumpTarget

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 76 · prototype

```
FBasicBlock & Verse::BytecodeAnalysis::FCFG::GetJumpTarget(uint32 BytecodeOffset)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248863)

<a id="sym-1262288"></a>

## Verse::BytecodeAnalysis::FCFG::FindCurrentFailureContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 78 · prototype

```
FFailureContext * Verse::BytecodeAnalysis::FCFG::FindCurrentFailureContext(uint32 BytecodeOffset)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248865)

Комментарий исходника

```
Returns the innermost failure context we're in, if we're in one.
```

<a id="sym-1262289"></a>

## Verse::BytecodeAnalysis::FCFG::FindCurrentTask

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 80 · prototype

```
FTask * Verse::BytecodeAnalysis::FCFG::FindCurrentTask(uint32 BytecodeOffset)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248866)

Комментарий исходника

```
Returns the innermost task we're in, if we're in one.
```

<a id="sym-1262290"></a>

## Verse::BytecodeAnalysis::FCFG::NumBlocks

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 82 · function

```
uint32 Verse::BytecodeAnalysis::FCFG::NumBlocks() const
```

Возвращает результат Blocks.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает Blocks.Num()
```

<a id="sym-1262291"></a>

## Verse::BytecodeAnalysis::FLiveSet::FLiveSet

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 93 · function

```
Verse::BytecodeAnalysis::FLiveSet::FLiveSet(uint32 Num)
```

Передаёт управление Live.Init с аргументами false, Num. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает Live.Init(false, Num)
```

<a id="sym-1262292"></a>

## Verse::BytecodeAnalysis::FLiveSet::FLiveSet

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 97 · prototype

```
Verse::BytecodeAnalysis::FLiveSet::FLiveSet(const FLiveSet &)
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1262293"></a>

## Verse::BytecodeAnalysis::FLiveSet::Union

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 100 · function

```
bool Verse::BytecodeAnalysis::FLiveSet::Union(const FLiveSet & Other)
```

AST · строки 100–111

```
102 Вызывает V_DIE_UNLESS(Other.Live.Num() == Live.Num())
103 Объявляет — FBitArray NewLive = Live;
104 Вызывает NewLive.CombineWithBitwiseOR(Other.Live, EBitwiseOperatorFlags::MaintainSize)
105 Если (NewLive != Live)
107   Записывает в Live значение NewLive
108   Возвращает true
110 Возвращает false
```

<a id="sym-1262294"></a>

## Verse::BytecodeAnalysis::FLiveSet::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 113 · function

```
bool Verse::BytecodeAnalysis::FLiveSet::operator ==(const FLiveSet & Other) const
```

Результат определяет оператор == для левого операнда Live и правого операнда Other.Live.

AST · строки 113–116

```
115 Возвращает Live == Other.Live
```

<a id="sym-1262295"></a>

## Verse::BytecodeAnalysis::FLiveSet::operator !=

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 117 · function

```
bool Verse::BytecodeAnalysis::FLiveSet::operator !=(const FLiveSet & Other) const
```

AST · строки 117–120

```
119 Возвращает !(*this == Other)
```

<a id="sym-1262296"></a>

## Verse::BytecodeAnalysis::FLiveSet::ForEach

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 123 · function

```
void Verse::BytecodeAnalysis::FLiveSet::ForEach(FunctionType && Function) const
```

AST · строки 123–129

```
125 Цикл — for (TConstSetBitIterator<> Iter(Live); Iter; ++Iter)
127   Вызывает Function(FRegisterIndex{static_cast<uint32>(Iter.GetIndex())})
```

<a id="sym-1262297"></a>

## Verse::BytecodeAnalysis::FLiveSet::operator []

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 131 · function

```
FBitReference Verse::BytecodeAnalysis::FLiveSet::operator [](FRegisterIndex Register)
```

Возвращает результат индексирования Live значением Register.Index. Проверка допустимости индекса внутри оператора [] зависит от типа Live.

AST · строки 131–134

```
133 Возвращает Live[Register.Index]
```

<a id="sym-1262298"></a>

## Verse::BytecodeAnalysis::FLiveness::FLocalCalc::FLocalCalc

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 147 · prototype

```
Verse::BytecodeAnalysis::FLiveness::FLocalCalc::FLocalCalc(FLiveness *,FBasicBlock *,VProcedure &)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248878)

<a id="sym-1262299"></a>

## Verse::BytecodeAnalysis::FLiveness::FLocalCalc::Step

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 148 · prototype

```
void Verse::BytecodeAnalysis::FLiveness::FLocalCalc::Step(FOp *)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248879)

<a id="sym-1262300"></a>

## Verse::BytecodeAnalysis::FLiveRange::IsDead

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 161 · function

```
bool Verse::BytecodeAnalysis::FLiveRange::IsDead() const
```

Результат определяет оператор > для левого операнда Begin и правого операнда End.

AST · строки 161–164

```
163 Возвращает Begin > End
```

<a id="sym-1262301"></a>

## Verse::BytecodeAnalysis::FLiveRange::Join

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 166 · function

```
void Verse::BytecodeAnalysis::FLiveRange::Join(uint32 BytecodeOffset)
```

AST · строки 166–170

```
168 Записывает в Begin значение std::min(Begin, BytecodeOffset)
169 Записывает в End значение std::max(End, BytecodeOffset)
```

<a id="sym-1262302"></a>

## Verse::BytecodeAnalysis::FLiveRange::Join

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 172 · function

```
void Verse::BytecodeAnalysis::FLiveRange::Join(FLiveRange Right)
```

AST · строки 172–176

```
174 Записывает в Begin значение std::min(Begin, Right.Begin)
175 Записывает в End значение std::max(End, Right.End)
```

<a id="sym-1262303"></a>

## Verse::BytecodeAnalysis::FLiveRange::Contains

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 178 · function

```
bool Verse::BytecodeAnalysis::FLiveRange::Contains(uint32 BytecodeOffset) const
```

AST · строки 178–181

```
180 Возвращает Begin <= BytecodeOffset && BytecodeOffset <= End
```

<a id="sym-1262304"></a>

## Verse::BytecodeAnalysis::operator <

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 183 · function

```
bool Verse::BytecodeAnalysis::operator <(const FLiveRange & Left,const FLiveRange & Right)
```

AST · строки 183–194

```
185 Если (Left.Begin < Right.Begin)
187   Возвращает true
189 Если (Right.Begin < Left.Begin)
191   Возвращает false
193 Возвращает Left.End < Right.End
```

<a id="sym-1262305"></a>

## Verse::BytecodeAnalysis::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 197 · function

```
void Verse::BytecodeAnalysis::Visit(TVisitor & Visitor,FLiveRange & Value)
```

AST · строки 197–201

```
199 Вызывает Visitor.Visit(Value.Begin, TEXT("Begin"))
200 Вызывает Visitor.Visit(Value.End, TEXT("End"))
```

<a id="sym-1262306"></a>

## Verse::BytecodeAnalysis::FLiveRange::Top

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 203 · function

```
FLiveRange Verse::BytecodeAnalysis::FLiveRange::Top()
```

AST · строки 203–206

```
205 Возвращает {0, std::numeric_limits<uint32>::max()}
```

<a id="sym-1262307"></a>

## Verse::BytecodeAnalysis::MakeBytecodeCFG

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 214 · prototype

```
TUniquePtr<FCFG> Verse::BytecodeAnalysis::MakeBytecodeCFG(VProcedure &)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248855)

<a id="sym-1262308"></a>

## Verse::BytecodeAnalysis::ComputeBytecodeLiveness

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 215 · prototype

```
TUniquePtr<FLiveness> Verse::BytecodeAnalysis::ComputeBytecodeLiveness(FCFG &,VProcedure &)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248883)

<a id="sym-1262309"></a>

## Verse::BytecodeAnalysis::ComputeLiveRanges

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 216 · prototype

```
TArray<FLiveRange> Verse::BytecodeAnalysis::ComputeLiveRanges(VProcedure & Procedure,FLiveness & Liveness)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248886)

<a id="sym-1262310"></a>

## Verse::BytecodeAnalysis::AllocateRegisters

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 217 · prototype

```
void Verse::BytecodeAnalysis::AllocateRegisters(VProcedure &,FCFG &)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248897)

<a id="sym-1262311"></a>

## Verse::BytecodeAnalysis::AnalyzeAndTransformResets

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeAnalysis.h, строка 218 · prototype

```
void Verse::BytecodeAnalysis::AnalyzeAndTransformResets(VProcedure &,FCFG &)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248926)

<a id="sym-1262312"></a>

## Verse::DispatchOp

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeDispatcher.h, строка 17 · function

```
decltype(auto) Verse::DispatchOp(FOp & Op,HandlerType && Handler)
```

AST с фрагментами · строки 17–30

```
19 Выбор ветви — switch (Op.Opcode)
21   Операция — #define VISIT_OP(Name) \ case EOpcode::Name: \ return Handler(static_cast<FOp##Name&>(Op));
25   Вызывает VERSE_ENUM_OPS(VISIT_OP)
27   Операция — #undef VISIT_OP
29 Вызывает V_DIE("Invalid opcode: %u", static_cast<FOpcodeInt>(Op.Opcode))
```

<a id="sym-1262313"></a>

## Verse::DispatchOps

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeDispatcher.h, строка 33 · function

```
void Verse::DispatchOps(FOp * OpsBegin,FOp * OpsEnd,HandlerType && Handler)
```

AST · строки 33–43

```
35 Объявляет — FOp* Op = OpsBegin;
36 Цикл с условием — while (Op < OpsEnd)
38   Записывает в Op значение DispatchOp(*Op, [&](auto&& Op) -> FOp* { Handler(Op); return &Op + 1; })
```

<a id="sym-1262314"></a>

## Verse::DispatchOps::__anon7232f1060102

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeDispatcher.h, строка 38 · function

```
FOp * Verse::DispatchOps::__anon7232f1060102(auto&& Op)
```

Лямбда AST · строки 38–41

```
38 Захват лямбды — [&]
39 Вызывает Handler(Op)
40 Возвращает &Op + 1
```

<a id="sym-1262315"></a>

## Verse::DispatchOps

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeDispatcher.h, строка 48 · function

```
void Verse::DispatchOps(VProcedure & Procedure,HandlerType && Handler)
```

AST · строки 48–51

```
50 Вызывает DispatchOps(Procedure.GetOpsBegin(), Procedure.GetOpsEnd(), Forward<HandlerType>(Handler))
```

<a id="sym-1262316"></a>

## Verse::FOpEmitter::FLabel::FLabel

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 28 · function

```
Verse::FOpEmitter::FLabel::FLabel(uint32 InIndex)
```

AST · строки 28–31

```
29 Инициализирует — : Index(InIndex)
30 Пустое тело функции.
```

<a id="sym-1262317"></a>

## Verse::FOpEmitter::FOpEmitter

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 34 · function

```
Verse::FOpEmitter::FOpEmitter(FAllocationContext Context,VUniqueString & FilePath,VUniqueString & ProcedureName,uint32 NumPositionalParameters,uint32 NumNamedParameters)
```

AST · строки 34–43

```
35 Инициализирует — : FilePath(Context, FilePath) , ProcedureName(Context, ProcedureName) , NumRegisters(FRegisterIndex::PARAMETER_START + NumPositionalParameters + NumNamedParameters) , NumPositionalParameters(NumPositionalParameters) , NumNamedParameters(NumNamedParameters)
42 Вызывает UnwindStack.Push(FUnwindRegion{FLabel(0), 0, false})
```

<a id="sym-1262318"></a>

## Verse::FOpEmitter::GetFilePath

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 45 · function

```
VUniqueString & Verse::FOpEmitter::GetFilePath()
```

Границы Ctags · строки 45–48

```
47 Возвращает *FilePath
```

<a id="sym-1262319"></a>

## Verse::FOpEmitter::GetProcedureName

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 50 · function

```
VUniqueString & Verse::FOpEmitter::GetProcedureName()
```

Границы Ctags · строки 50–53

```
52 Возвращает *ProcedureName
```

<a id="sym-1262320"></a>

## Verse::FOpEmitter::IsEmpty

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 55 · function

```
bool Verse::FOpEmitter::IsEmpty() const
```

Возвращает результат OpBytes.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает OpBytes.IsEmpty()
```

<a id="sym-1262321"></a>

## Verse::FOpEmitter::AllocateConstant

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 57 · function

```
FConstantIndex Verse::FOpEmitter::AllocateConstant(VValue Constant)
```

AST · строки 57–61

```
59 Объявляет — const uint32 ConstantIndex = Constants.Add(Constant);
60 Возвращает FConstantIndex{ConstantIndex}
```

<a id="sym-1262322"></a>

## Verse::FOpEmitter::BindConstant

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 63 · function

```
void Verse::FOpEmitter::BindConstant(FConstantIndex Constant,VValue Value)
```

AST · строки 63–66

```
65 Записывает в Constants[Constant.Index] значение Value
```

<a id="sym-1262323"></a>

## Verse::FOpEmitter::NoRegister

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 68 · function

```
FRegisterIndex Verse::FOpEmitter::NoRegister()
```

AST · строки 68–71

```
70 Возвращает FRegisterIndex{FRegisterIndex::UNINITIALIZED}
```

<a id="sym-1262324"></a>

## Verse::FOpEmitter::Self

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 73 · function

```
FRegisterIndex Verse::FOpEmitter::Self()
```

AST · строки 73–76

```
75 Возвращает FRegisterIndex{FRegisterIndex::SELF}
```

<a id="sym-1262325"></a>

## Verse::FOpEmitter::Scope

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 78 · function

```
FRegisterIndex Verse::FOpEmitter::Scope()
```

AST · строки 78–81

```
80 Возвращает FRegisterIndex{FRegisterIndex::SCOPE}
```

<a id="sym-1262326"></a>

## Verse::FOpEmitter::Argument

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 83 · function

```
FRegisterIndex Verse::FOpEmitter::Argument(uint32 ArgumentIndex)
```

AST · строки 83–87

```
85 Вызывает V_DIE_UNLESS(ArgumentIndex < NumPositionalParameters + NumNamedParameters)
86 Возвращает FRegisterIndex{FRegisterIndex::PARAMETER_START + ArgumentIndex}
```

<a id="sym-1262327"></a>

## Verse::FOpEmitter::AddRegisterName

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 89 · function

```
void Verse::FOpEmitter::AddRegisterName(FAccessContext Context,FRegisterIndex Index,VUniqueString & Name)
```

Передаёт управление RegisterNames.Emplace с аргументами Context, Index, Name. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает RegisterNames.Emplace(Context, Index, Name)
```

<a id="sym-1262328"></a>

## Verse::FOpEmitter::AllocateRegisterNoReset

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 94 · function

```
FRegisterIndex Verse::FOpEmitter::AllocateRegisterNoReset()
```

AST · строки 94–98

```
96 Объявляет — const uint32 RegisterIndex = NumRegisters++;
97 Возвращает FRegisterIndex{RegisterIndex}
```

<a id="sym-1262329"></a>

## Verse::FOpEmitter::AllocateRegisterNoReset

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 100 · function

```
FRegisterIndex Verse::FOpEmitter::AllocateRegisterNoReset(FAccessContext Context,VUniqueString & Name)
```

AST · строки 100–105

```
102 Объявляет — FRegisterIndex Result = AllocateRegisterNoReset();
103 Вызывает AddRegisterName(Context, Result, Name)
104 Возвращает Result
```

<a id="sym-1262330"></a>

## Verse::FOpEmitter::AllocateRegister

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 107 · function

```
FRegisterIndex Verse::FOpEmitter::AllocateRegister(const FLocation & Location)
```

AST · строки 107–112

```
109 Объявляет — const FRegisterIndex Register = AllocateRegisterNoReset();
110 Вызывает Reset(Location, Register)
111 Возвращает Register
```

<a id="sym-1262331"></a>

## Verse::FOpEmitter::AllocateRegister

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 114 · function

```
FRegisterIndex Verse::FOpEmitter::AllocateRegister(FAccessContext Context,VUniqueString & Name,const FLocation & Location)
```

AST · строки 114–119

```
116 Объявляет — const FRegisterIndex Register = AllocateRegisterNoReset(Context, Name);
117 Вызывает Reset(Location, Register)
118 Возвращает Register
```

<a id="sym-1262332"></a>

## Verse::FOpEmitter::AllocateLabel

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 121 · function

```
FLabel Verse::FOpEmitter::AllocateLabel()
```

AST · строки 121–125

```
123 Объявляет — const uint32 LabelIndex = LabelOffsets.Add(UINT32_MAX);
124 Возвращает FLabel(LabelIndex)
```

<a id="sym-1262333"></a>

## Verse::FOpEmitter::BindLabel

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 127 · function

```
void Verse::FOpEmitter::BindLabel(FLabel Label)
```

AST · строки 127–130

```
129 Записывает в LabelOffsets[Label.Index] значение OpBytes.Num()
```

<a id="sym-1262334"></a>

## Verse::FOpEmitter::AllocateAndBindLabel

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 132 · function

```
FLabel Verse::FOpEmitter::AllocateAndBindLabel()
```

AST · строки 132–137

```
134 Объявляет — FLabel Label = AllocateLabel();
135 Вызывает BindLabel(Label)
136 Возвращает Label
```

<a id="sym-1262335"></a>

## Verse::FOpEmitter::GetOffsetForLabel

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 139 · function

```
uint32 Verse::FOpEmitter::GetOffsetForLabel(FLabel Label) const
```

Возвращает результат индексирования LabelOffsets значением Label.Index. Проверка допустимости индекса внутри оператора [] зависит от типа LabelOffsets.

AST · строки 139–142

```
141 Возвращает LabelOffsets[Label.Index]
```

<a id="sym-1262336"></a>

## Verse::FOpEmitter::EnterUnwindRegion

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 144 · function

```
void Verse::FOpEmitter::EnterUnwindRegion(FLabel OnUnwind)
```

AST · строки 144–159

```
146 Объявляет — int32 Offset = OpBytes.Num();
149 Объявляет — FUnwindRegion& Outer = UnwindStack.Top();
150 Если (Outer.bHandlesUnwind)
152   Вызывает UnwindEdges.Add(FUnwindEdge{Outer.Begin, Offset, CoerceOperand(Outer.OnUnwind)})
155 Объявляет — FUnwindRegion& Inner = UnwindStack.Emplace_GetRef(OnUnwind);
156 Записывает в Inner.Begin значение Offset
157 Записывает в Inner.bHandlesUnwind значение false
158 Записывает в Inner.bLabelInvoked значение false
```

<a id="sym-1262337"></a>

## Verse::FOpEmitter::NoteUnwind

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 161 · function

```
void Verse::FOpEmitter::NoteUnwind()
```

AST · строки 161–170

```
164 Если (UnwindStack.Num() > 1)
166   Объявляет — FUnwindRegion& Region = UnwindStack.Top();
167   Записывает в Region.bHandlesUnwind значение true
168   Записывает в Region.bLabelInvoked значение true
```

<a id="sym-1262338"></a>

## Verse::FOpEmitter::LeaveUnwindRegion

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 173 · function

```
bool Verse::FOpEmitter::LeaveUnwindRegion()
```

AST · строки 173–189

```
175 Объявляет — int32 Offset = OpBytes.Num();
177 Объявляет — FUnwindRegion Inner = UnwindStack.Pop();
178 Если (Inner.bHandlesUnwind)
180   Вызывает UnwindEdges.Add(FUnwindEdge{Inner.Begin, Offset, CoerceOperand(Inner.OnUnwind)})
184 Объявляет — FUnwindRegion& Outer = UnwindStack.Top();
185 Записывает в Outer.Begin значение Offset
186 Записывает в Outer.bHandlesUnwind значение false
188 Возвращает Inner.bLabelInvoked
```

<a id="sym-1262339"></a>

## Verse::FOpEmitter::MakeProcedure

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 191 · prototype

```
AUTORTFM_DISABLE VProcedure & Verse::FOpEmitter::MakeProcedure(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262340"></a>

## Verse::FOpEmitter::VERSE_ENUM_OPS

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 199 · function

```
Verse::FOpEmitter::VERSE_ENUM_OPS(VISIT_OP)
```

Границы Ctags · строки 199–205

```
204 Возвращает Query(Location, AllocateRegister(Location), AllocateConstant(VValue(GlobalFalse())))
```

<a id="sym-1262341"></a>

## Verse::FOpEmitter::EmitOp

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 208 · function

```
int32 Verse::FOpEmitter::EmitOp(const FLocation & Location,ArgumentTypes &&...Arguments)
```

AST · строки 208–224

```
210 Объявляет — const int32 Offset = OpBytes.AddUninitialized(sizeof(Opcode));
211 Объявляет — Opcode* NewOp = new (std::launder(OpBytes.GetData() + Offset)) Opcode(CoerceOperand(Forward<ArgumentTypes>(Arguments))...);
212 Вызывает checkSlow((BitCast<uint64>(NewOp) % alignof(Opcode)) == 0)
213 Если (OpLocations.IsEmpty() || OpLocations.Top().Location != Location)
215   Вызывает OpLocations.Emplace(Offset, Location)
217 Если (std::is_same_v<Opcode, FOpReset>)
219   Вызывает ResetOffsets.Add(Offset)
221 Вызывает RegisterJumpRelocation(*NewOp)
222 Вызывает MaybeNoteUnwind(*NewOp)
223 Возвращает Offset
```

<a id="sym-1262342"></a>

## Verse::FOpEmitter::GetNumPositionalParameters

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 226 · function

```
uint32 Verse::FOpEmitter::GetNumPositionalParameters() const
```

AST · строки 226–226

```
226 Возвращает NumPositionalParameters
```

<a id="sym-1262343"></a>

## Verse::FOpEmitter::GetNumNamedParameters

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 227 · function

```
uint32 Verse::FOpEmitter::GetNumNamedParameters() const
```

AST · строки 227–227

```
227 Возвращает NumNamedParameters
```

<a id="sym-1262344"></a>

## Verse::FOpEmitter::GetNextFailureContextId

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 231 · function

```
FFailureContextId Verse::FOpEmitter::GetNextFailureContextId()
```

Возвращает результат FFailureContextId с аргументами NextFailureContextId++. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–231

```
231 Возвращает FFailureContextId(NextFailureContextId++)
```

<a id="sym-1262345"></a>

## Verse::FOpEmitter::DisableRegisterAllocation

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 233 · function

```
void Verse::FOpEmitter::DisableRegisterAllocation()
```

Выполняет присваивание bEnableRegisterAllocation из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 233–233

```
233 Записывает в bEnableRegisterAllocation значение false
```

<a id="sym-1262346"></a>

## Verse::FOpEmitter::CoerceOperand

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 271 · function

```
decltype(auto) Verse::FOpEmitter::CoerceOperand(ArgumentType && Operand)
```

AST · строки 271–274

```
273 Возвращает Forward<ArgumentType>(Operand)
```

<a id="sym-1262347"></a>

## Verse::FOpEmitter::CoerceOperand

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 277 · function

```
TOperandRange<TWriteBarrier<CellType>> Verse::FOpEmitter::CoerceOperand(TArray<TWriteBarrier<CellType>,AllocatorType> InOperands)
```

AST · строки 277–292

```
279 Объявляет — int32 Index = Constants.Num();
280 Перебор — for (TWriteBarrier<CellType>& Operand : InOperands)
282   Если (TWriteBarrier<CellType>::bIsVValue)
284     Вызывает Constants.Add(Operand.Get())
286   Иначе
288     Вызывает Constants.Add(*Operand)
291 Возвращает TOperandRange<TWriteBarrier<CellType>>{Index, InOperands.Num()}
```

<a id="sym-1262348"></a>

## Verse::FOpEmitter::CoerceOperand

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 295 · function

```
TOperandRange<FValueOperand> Verse::FOpEmitter::CoerceOperand(TArray<FValueOperand,AllocatorType> InOperands)
```

AST · строки 295–300

```
297 Объявляет — int32 Index = Operands.Num();
298 Вызывает Operands.Append(InOperands)
299 Возвращает TOperandRange<FValueOperand>{Index, InOperands.Num()}
```

<a id="sym-1262349"></a>

## Verse::FOpEmitter::CoerceOperand

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 302 · function

```
FLabelOffset Verse::FOpEmitter::CoerceOperand(FLabel Label)
```

AST · строки 302–307

```
305 Вызывает check(Label.Index < INT32_MAX)
306 Возвращает FLabelOffset{static_cast<int32>(Label.Index)}
```

<a id="sym-1262350"></a>

## Verse::FOpEmitter::CoerceOperand

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 310 · function

```
TOperandRange<FLabelOffset> Verse::FOpEmitter::CoerceOperand(TArray<FLabel,AllocatorType> InLabels)
```

AST · строки 310–319

```
312 Перебор — for (FLabel Label : InLabels)
314   Вызывает check(Label.Index < INT32_MAX)
316 Объявляет — int32 Index = Labels.Num();
317 Вызывает Labels.Append(InLabels)
318 Возвращает TOperandRange<FLabelOffset>{Index, InLabels.Num()}
```

<a id="sym-1262351"></a>

## Verse::FOpEmitter::CoerceOperand

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 322 · prototype

```
FLabelOffset Verse::FOpEmitter::CoerceOperand(FLabelOffset LabelOffset)
```

Явное объявление · строки 322–322

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1262352"></a>

## Verse::FOpEmitter::CoerceOperand

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 323 · prototype

```
FLabelOffset Verse::FOpEmitter::CoerceOperand(const TArrayView<FLabel> & LabelOffset)
```

Явное объявление · строки 323–323

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1262353"></a>

## Verse::FOpEmitter::RegisterJumpRelocation

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 326 · function

```
void Verse::FOpEmitter::RegisterJumpRelocation(OpType & Op)
```

AST · строки 326–331

```
328 Вызывает Op.ForEachJump([&](auto& Label, const TCHAR* Name) { RegisterLabelRelocation(Label); })
```

<a id="sym-1262354"></a>

## Verse::FOpEmitter::RegisterJumpRelocation::__anon802486390102

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 328 · function

```
Verse::FOpEmitter::RegisterJumpRelocation::__anon802486390102(auto& Label, const TCHAR* Name)
```

Лямбда AST · строки 328–330

```
328 Захват лямбды — [&]
329 Вызывает RegisterLabelRelocation(Label)
```

<a id="sym-1262355"></a>

## Verse::FOpEmitter::RegisterLabelRelocation

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 333 · function

```
void Verse::FOpEmitter::RegisterLabelRelocation(FLabelOffset & LabelOffset)
```

AST · строки 333–339

```
336 Объявляет — const size_t LabelOffsetOffset = BitCast<uint8*>(&LabelOffset) - OpBytes.GetData();
337 Вызывает check(LabelOffsetOffset <= UINT32_MAX)
338 Вызывает LabelOffsetOffsets.Add(static_cast<uint32>(LabelOffsetOffset))
```

<a id="sym-1262356"></a>

## Verse::FOpEmitter::RegisterLabelRelocation

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 341 · function

```
void Verse::FOpEmitter::RegisterLabelRelocation(TOperandRange<FLabelOffset> & InLabelOffsets)
```

AST · строки 341–344

```
342 Пустое тело функции.
```

<a id="sym-1262357"></a>

## Verse::FOpEmitter::MaybeNoteUnwind

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 347 · function

```
void Verse::FOpEmitter::MaybeNoteUnwind(OpType & Op)
```

AST · строки 347–353

```
349 Если (OpType::bYields)
351   Вызывает NoteUnwind()
```

<a id="sym-1262358"></a>

## Verse::FOpEmitter::MaybeNoteUnwind

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 355 · function

```
void Verse::FOpEmitter::MaybeNoteUnwind(FOpYield & Op)
```

AST · строки 355–358

```
356 Пустое тело функции.
```

<a id="sym-1262359"></a>

## Verse::FOpEmitter::MaybeNoteUnwind

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 360 · function

```
void Verse::FOpEmitter::MaybeNoteUnwind(FOpCall & Op)
```

AST · строки 360–366

```
362 Если (Op.bCalleeYields)
364   Вызывает NoteUnwind()
```

<a id="sym-1262360"></a>

## Verse::FOpEmitter::MaybeNoteUnwind

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodeEmitter.h, строка 368 · function

```
void Verse::FOpEmitter::MaybeNoteUnwind(FOpCallWithSelf & Op)
```

AST · строки 368–374

```
370 Если (Op.bCalleeYields)
372   Вызывает NoteUnwind()
```

<a id="sym-1262361"></a>

## Verse::PrintProcedure

Source/Runtime/CoreUObject/Public/VerseVM/VVMBytecodePrinting.h, строка 17 · prototype

```
AUTORTFM_DISABLE FString Verse::PrintProcedure(FAllocationContext,VProcedure & Function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262362"></a>

## Verse::GetTraceFuncList

Source/Runtime/CoreUObject/Public/VerseVM/VVMCVars.h, строка 14 · prototype

```
const TArray<FString> & Verse::GetTraceFuncList()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248953)

<a id="sym-1262363"></a>

## Verse::VCell::DECLARE_BASE_VCPPCLASSINFO

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 59 · prototype

```
Verse::VCell::DECLARE_BASE_VCPPCLASSINFO()
```

[Одноимённые определения макроса](macros.md#macro-239)

<a id="sym-1262364"></a>

## Verse::VCell::VCell

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 84 · prototype

```
Verse::VCell::VCell(const VCell &)
```

Явное объявление · строки 84–84

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1262365"></a>

## Verse::VCell::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 85 · prototype

```
VCell & Verse::VCell::operator =(const VCell &)
```

Явное объявление · строки 85–85

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1262366"></a>

## Verse::VCell::VCell

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 87 · prototype

```
Verse::VCell::VCell(FAllocationContext Context,const VEmergentType * EmergentType)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248957)

<a id="sym-1262367"></a>

## Verse::VCell::GetEmergentType

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 89 · prototype

```
VEmergentType * Verse::VCell::GetEmergentType() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261783)

<a id="sym-1262368"></a>

## Verse::VCell::GetCppClassInfo

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 90 · prototype

```
const VCppClassInfo * Verse::VCell::GetCppClassInfo() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261784)

<a id="sym-1262369"></a>

## Verse::VCell::VisitReferences

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 98 · prototype

```
void Verse::VCell::VisitReferences(FMarkStackVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248983)

Комментарий исходника

```
FIXME: In the future maybe these will take a FRunningContext or FAccessContext rather than
the MarkStack or nothing. That's because:
1) Nothing wrong with saying that the GC threads allocate or run arbitrary code if the GC is
concurrent by design. Like, maybe we'll want GC-time hash-consing.
2) In a parallel GC, we'll probably want to just reuse the fact that each context has a
MarkStack.
```

<a id="sym-1262370"></a>

## Verse::VCell::VisitReferences

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 99 · prototype

```
void Verse::VCell::VisitReferences(FAbstractVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248984)

<a id="sym-1262371"></a>

## Verse::VCell::ConductCensus

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 100 · prototype

```
void Verse::VCell::ConductCensus()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248961)

<a id="sym-1262372"></a>

## Verse::VCell::RunDestructor

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 101 · prototype

```
void Verse::VCell::RunDestructor()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248962)

<a id="sym-1262373"></a>

## Verse::VCell::AddRef

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 103 · prototype

```
void Verse::VCell::AddRef(FAccessContext Context)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261785)

<a id="sym-1262374"></a>

## Verse::VCell::ReleaseRef

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 104 · prototype

```
void Verse::VCell::ReleaseRef()
```

[Разбор связанной реализации](symbols-1262.md#sym-1261786)

<a id="sym-1262375"></a>

## Verse::VCell::Equal

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 106 · prototype

```
AUTORTFM_DISABLE ECompares Verse::VCell::Equal(FAllocationContext Context,VCell * Other,const TFunction<void (::Verse::VValue,::Verse::VValue)> & HandlePlaceholder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262376"></a>

## Verse::VCell::Melt

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 107 · prototype

```
AUTORTFM_DISABLE VValue Verse::VCell::Melt(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262377"></a>

## Verse::VCell::Freeze

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 108 · prototype

```
AUTORTFM_DISABLE FOpResult Verse::VCell::Freeze(FAllocationContext Context,VTask * Task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262378"></a>

## Verse::VCell::Subsumes

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 109 · prototype

```
AUTORTFM_DISABLE bool Verse::VCell::Subsumes(FAllocationContext Context,VValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262379"></a>

## Verse::VCell::VisitMembers

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 110 · prototype

```
AUTORTFM_DISABLE void Verse::VCell::VisitMembers(FAllocationContext Context,FDebuggerVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262380"></a>

## Verse::VCell::AppendToString

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 111 · prototype

```
AUTORTFM_DISABLE void Verse::VCell::AppendToString(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262381"></a>

## Verse::VCell::ToString

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 112 · prototype

```
AUTORTFM_DISABLE FUtf8String Verse::VCell::ToString(FAllocationContext Context,EValueStringFormat Format,uint32 RecursionDepth=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262382"></a>

## Verse::VCell::ToJSON

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 113 · prototype

```
AUTORTFM_DISABLE TSharedPtr<FJsonValue> Verse::VCell::ToJSON(FRunningContext,EValueJSONFormat,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback,uint32 RecursionDepth=0,FJsonObject * Defs=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262383"></a>

## Verse::VCell::FromJSON

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 114 · prototype

```
AUTORTFM_DISABLE VValue Verse::VCell::FromJSON(FRunningContext,const FJsonValue &,EValueJSONFormat,FFromJsonCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262384"></a>

## Verse::VCell::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 115 · prototype

```
AUTORTFM_DISABLE void Verse::VCell::SerializeLayout(FAllocationContext Context,const VCppClassInfo * CppClassInfo,VCell * & This,FArchive & Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262385"></a>

## Verse::VCell::Serialize

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 116 · prototype

```
AUTORTFM_DISABLE void Verse::VCell::Serialize(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262386"></a>

## Verse::VCell::Serialize

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 117 · prototype

```
AUTORTFM_DISABLE void Verse::VCell::Serialize(FAllocationContext Context,FArchive & Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262387"></a>

## Verse::VCell::IsDeeplyMutable

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 119 · function

```
bool Verse::VCell::IsDeeplyMutable() const
```

AST · строки 119–119

```
119 Возвращает Misc2 & DeeplyMutableTag
```

<a id="sym-1262388"></a>

## Verse::VCell::SetIsDeeplyMutable

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 120 · function

```
bool Verse::VCell::SetIsDeeplyMutable()
```

AST · строки 120–120

```
120 Возвращает Misc2 |= DeeplyMutableTag
```

<a id="sym-1262389"></a>

## Verse::VCell::IsMeltedNativeStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 122 · function

```
bool Verse::VCell::IsMeltedNativeStruct() const
```

AST · строки 122–122

```
122 Возвращает Misc2 & MeltedNativeStructTag
```

<a id="sym-1262390"></a>

## Verse::VCell::SetIsMeltedNativeStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 123 · function

```
bool Verse::VCell::SetIsMeltedNativeStruct()
```

AST · строки 123–123

```
123 Возвращает Misc2 |= MeltedNativeStructTag
```

<a id="sym-1262391"></a>

## Verse::VCell::InitializeGlobals

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 125 · prototype

```
void Verse::VCell::InitializeGlobals(FAllocationContext Context)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248971)

<a id="sym-1262392"></a>

## Verse::VCell::VisitReferencesImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 143 · prototype

```
void Verse::VCell::VisitReferencesImpl(TVisitor &)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261793)

Комментарий исходника

```
Use this if your cell subtype has any outgoing strong references.  It is used by both the
GC system and the abstract visitor to collect strong references.

Note that this function will run concurrently to the mutator (this function is being called in
some collector thread while the VM's other threads are calling other methods on your object)
and in parallel (the collector will run multiple threads calling this function). However,
you're guaranteed that this function will only be called once per object per collection cycle;
i.e. the GC will never call this function simultaneously for the same object.

It is defined implicitly by DECLARE_DERIVED_VCPPCLASSINFO, and so you must either implement it
or use the DEFINE_TRIVIAL_VISIT_REFERENCES macro to explicitly define a trivial implementation.

Visit outgoing references for self. Don't call visit on your super class, or visit references
defined by your super class.
```

<a id="sym-1262393"></a>

## Verse::VCell::ConductCensusImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 165 · prototype

```
void Verse::VCell::ConductCensusImpl()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248972)

Комментарий исходника

```
Override this if your cell subtype has any outgoing weak references. Call ClearWeakDuringCensus
on those pointers in this function.

Note that this function may run concurrently to the mutator, in parallel, or from within the
mutator's allocation slow paths. This means that this function cannot allocate, since it may be
called while internal allocator locks are held. It may also be called while mutator locks are
held, if those locks are held across allocations. So, this function cannot acquire locks,
unless those locks are never held while either handshaking or allocating.

This function is called exactly once per collection cycle for any marked objects that belong to
the CensusSpace or the DestructorAndCensusSpace. This function is guaranteed to be called only
after all marking is finished, so you can use FHeap::IsMarked and that will tell you if the
object survived the collection or not. Because census runs before destruction and sweep, you're
also guaranteed that any pointed-to dead objects are still fully intact and usable.

It's not meaningful to override this function unless the cell is allocated from the CensusSpace
or the DestructorAndCensusSpace.
```

<a id="sym-1262394"></a>

## Verse::VCell::EqualImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 168 · prototype

```
ECompares Verse::VCell::EqualImpl(FAllocationContext Context,VCell * Other,const TFunction<void (::Verse::VValue,::Verse::VValue)> & HandlePlaceholder)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248973)

Комментарий исходника

```
Override this if your cell requries deep comparison (simple comparisons should be inlined in VValue::Equal).
```

<a id="sym-1262395"></a>

## Verse::VCell::GetTypeHashImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 171 · prototype

```
uint32 Verse::VCell::GetTypeHashImpl()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248974)

Комментарий исходника

```
Override this if your cell subtype requires a deep hash.
```

<a id="sym-1262396"></a>

## Verse::VCell::MeltImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 179 · prototype

```
VValue Verse::VCell::MeltImpl(FAllocationContext Context)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248975)

Комментарий исходника

```
Override this if your cell requires deep copying.

Note: This also acts as "Clone"  for mutable types which is defined as 'Freeze->Melt'.
We can ignore the possibility that the skipped 'freeze' could error on placeholders
as the mutable data we are operating on requires all values be concrete on creation
or we would've suspended.
```

<a id="sym-1262397"></a>

## Verse::VCell::FreezeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 182 · prototype

```
FOpResult Verse::VCell::FreezeImpl(FAllocationContext Context,VTask * Task)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248976)

Комментарий исходника

```
Override this if your cell is a mutable representation and requires deep copying.
```

<a id="sym-1262398"></a>

## Verse::VCell::SubsumesImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 185 · prototype

```
bool Verse::VCell::SubsumesImpl(FAllocationContext,VValue)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248977)

Комментарий исходника

```
Override this if your cell represents a type that can be used in casts.
```

<a id="sym-1262399"></a>

## Verse::VCell::VisitMembersImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 188 · prototype

```
void Verse::VCell::VisitMembersImpl(FAllocationContext,FDebuggerVisitor &)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248978)

Комментарий исходника

```
Override this if your cell has members that should be visible in the debugger.
```

<a id="sym-1262400"></a>

## Verse::VCell::AppendToStringImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 191 · prototype

```
AUTORTFM_DISABLE void Verse::VCell::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

Комментарий исходника

```
Override this to customize how your cell is displayed, in the debugger and elsewhere.
```

<a id="sym-1262401"></a>

## Verse::VCell::ToJSONImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 195 · prototype

```
TSharedPtr<FJsonValue> Verse::VCell::ToJSONImpl(FRunningContext,EValueJSONFormat,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback,uint32 RecursionDepth,FJsonObject * Defs)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249650)

Комментарий исходника

```
Override this to customize how your cell is printed for JSON formats [Analytics, Persistence, Persona]
Note: This runs in the closed! So any allocations / most Ref accesses will require an AutoRTFM::Open
```

<a id="sym-1262402"></a>

## Verse::VCell::FromJSONImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 199 · prototype

```
VValue Verse::VCell::FromJSONImpl(FRunningContext,const FJsonValue &,EValueJSONFormat,FFromJsonCallback)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249652)

Комментарий исходника

```
Override this if you are a supported Persistence/Persona type
TODO: Make a new vtable for VType which inherits our VCell vtable and appends this to it
```

<a id="sym-1262403"></a>

## Verse::VCell::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 213 · function

```
AUTORTFM_DISABLE void Verse::VCell::SerializeLayout(FAllocationContext,CellType * &,FStructuredArchiveVisitor &)
```

Передаёт управление V_DIE с аргументами "VCell subtype without `SerializeLayout` override called!". Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает V_DIE("VCell subtype without `SerializeLayout` override called!")
```

<a id="sym-1262404"></a>

## Verse::VCell::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 218 · prototype

```
void Verse::VCell::SerializeImpl(FAllocationContext,FStructuredArchiveVisitor &)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248979)

<a id="sym-1262405"></a>

## Verse::VCell::VCell

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 226 · function

```
Verse::VCell::VCell()
```

AST · строки 226–230

```
227 Инициализирует — : EmergentTypeOffset(0)
229 Вызывает checkSlow(FHeap::OwnsAddress(this))
```

<a id="sym-1262406"></a>

## Verse::VCell::SetEmergentType

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 233 · prototype

```
void Verse::VCell::SetEmergentType(FAccessContext,VEmergentType * EmergentType)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248958)

<a id="sym-1262407"></a>

## Verse::VCell::SetEmergentType

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 234 · prototype

```
void Verse::VCell::SetEmergentType(FAccessContext,uint32 Offset)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248959)

<a id="sym-1262408"></a>

## Verse::VCell::~VCell

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 255 · prototype

```
Verse::VCell::~VCell()
```

Явное объявление · строки 255–255

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1262409"></a>

## Verse::VCell::IsA

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 258 · prototype

```
bool Verse::VCell::IsA() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261787)

<a id="sym-1262410"></a>

## Verse::VCell::StaticCast

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 261 · prototype

```
const CastType & Verse::VCell::StaticCast() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261788)

<a id="sym-1262411"></a>

## Verse::VCell::StaticCast

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 264 · prototype

```
CastType & Verse::VCell::StaticCast()
```

[Разбор связанной реализации](symbols-1262.md#sym-1261789)

<a id="sym-1262412"></a>

## Verse::VCell::DynamicCast

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 267 · prototype

```
CastType * Verse::VCell::DynamicCast()
```

[Разбор связанной реализации](symbols-1262.md#sym-1261790)

<a id="sym-1262413"></a>

## Verse::VCell::DynamicCast

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 270 · prototype

```
CastType * Verse::VCell::DynamicCast() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261791)

<a id="sym-1262414"></a>

## Verse::VCell::DebugName

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 272 · prototype

```
FString Verse::VCell::DebugName() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248960)

<a id="sym-1262415"></a>

## Verse::VCell::AddWeakMapping

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 278 · prototype

```
void Verse::VCell::AddWeakMapping(VCell * Map,VCell * Value)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248980)

Комментарий исходника

```
Inform the GC that this cell is now a key in the following weak map and it keeps the given value alive.
For sound concurrent GC handling of weak maps, both the map and the key must know about the mapping.
Hence, every cell in the VVM has the secret ability to become a weak key. This costs just one bit per
object if unused. It costs horrors and nightmares if used (but at least the terror is O(1)ish).
```

<a id="sym-1262416"></a>

## Verse::VCell::RemoveWeakMapping

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 279 · prototype

```
void Verse::VCell::RemoveWeakMapping(VCell * Map)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248981)

<a id="sym-1262417"></a>

## Verse::VCell::HasWeakMappings

Source/Runtime/CoreUObject/Public/VerseVM/VVMCell.h, строка 285 · prototype

```
bool Verse::VCell::HasWeakMappings()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248982)

Комментарий исходника

```
This function is a test-only function because it has a very limited kind of meaning. Requesting the size (or
checking the emptiness) of a weap map (including a "transposed" weak map, like the weak key map) gives a kind
of upper bound: it means that the map has at most this many entries. But we cannot tell you which of those
entries are real. When you query them, you are likely to find fewer entries.
```

<a id="sym-1262418"></a>

## Verse::FEmergentTypesCacheKeyFuncs::Matches

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 43 · prototype

```
bool Verse::FEmergentTypesCacheKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262419"></a>

## Verse::FEmergentTypesCacheKeyFuncs::Matches

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 44 · prototype

```
bool Verse::FEmergentTypesCacheKeyFuncs::Matches(KeyInitType A,const VUniqueStringSet & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262420"></a>

## Verse::FEmergentTypesCacheKeyFuncs::GetKeyHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 45 · prototype

```
uint32 Verse::FEmergentTypesCacheKeyFuncs::GetKeyHash(KeyInitType Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262421"></a>

## Verse::FEmergentTypesCacheKeyFuncs::GetKeyHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 46 · prototype

```
uint32 Verse::FEmergentTypesCacheKeyFuncs::GetKeyHash(const VUniqueStringSet & Key)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261798)

<a id="sym-1262422"></a>

## Verse::VArchetype::VEntry::Constant

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 77 · prototype

```
VEntry Verse::VArchetype::VEntry::Constant(FAllocationContext Context,VUniqueString & InQualifiedField,VValue InType,VValue InValue)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261802)

<a id="sym-1262423"></a>

## Verse::VArchetype::VEntry::Field

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 78 · prototype

```
VEntry Verse::VArchetype::VEntry::Field(FAllocationContext Context,VUniqueString & InQualifiedField,VValue InType)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261803)

<a id="sym-1262424"></a>

## Verse::VArchetype::VEntry::InitializedField

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 79 · prototype

```
VEntry Verse::VArchetype::VEntry::InitializedField(FAllocationContext Context,VUniqueString & InQualifiedField,VValue InType)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261804)

<a id="sym-1262425"></a>

## Verse::VArchetype::VEntry::ObjectField

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 81 · prototype

```
VEntry Verse::VArchetype::VEntry::ObjectField(FAllocationContext Context,VUniqueString & InQualifiedField)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261805)

<a id="sym-1262426"></a>

## Verse::VArchetype::VEntry::IsConstant

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 83 · prototype

```
bool Verse::VArchetype::VEntry::IsConstant() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261806)

<a id="sym-1262427"></a>

## Verse::VArchetype::VEntry::IsNativeRepresentation

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 84 · prototype

```
bool Verse::VArchetype::VEntry::IsNativeRepresentation() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261807)

<a id="sym-1262428"></a>

## Verse::VArchetype::VEntry::UseCRCName

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 85 · prototype

```
bool Verse::VArchetype::VEntry::UseCRCName() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261808)

<a id="sym-1262429"></a>

## Verse::VArchetype::VEntry::HasDefaultValueExpression

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 86 · prototype

```
bool Verse::VArchetype::VEntry::HasDefaultValueExpression() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261809)

<a id="sym-1262430"></a>

## Verse::VArchetype::VEntry::IsInstanced

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 87 · prototype

```
bool Verse::VArchetype::VEntry::IsInstanced() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261810)

<a id="sym-1262431"></a>

## Verse::VArchetype::VEntry::IsPredicts

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 88 · prototype

```
bool Verse::VArchetype::VEntry::IsPredicts() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261811)

<a id="sym-1262432"></a>

## Verse::VArchetype::VEntry::IsVar

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 89 · prototype

```
bool Verse::VArchetype::VEntry::IsVar() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261812)

<a id="sym-1262433"></a>

## Verse::VArchetype::VEntry::IsMethod

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 92 · prototype

```
bool Verse::VArchetype::VEntry::IsMethod() const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248986)

Комментарий исходника

```
Checks if the entry refers to a method that is unbound (i.e. has no `Self`).
```

<a id="sym-1262434"></a>

## Verse::VArchetype::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 127 · prototype

```
AUTORTFM_DISABLE VArchetype & Verse::VArchetype::New(FAllocationContext Context,VValue InNextArchetype,const TArray<VEntry> & InEntries)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262435"></a>

## Verse::VArchetype::AppendToStringImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 129 · prototype

```
AUTORTFM_DISABLE void Verse::VArchetype::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262436"></a>

## Verse::VArchetype::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 131 · prototype

```
AUTORTFM_DISABLE void Verse::VArchetype::SerializeLayout(FAllocationContext Context,VArchetype * & This,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262437"></a>

## Verse::VArchetype::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 132 · prototype

```
AUTORTFM_DISABLE void Verse::VArchetype::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262438"></a>

## Verse::VArchetype::LoadFunction

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 135 · prototype

```
AUTORTFM_DISABLE VValue Verse::VArchetype::LoadFunction(FAllocationContext Context,VUniqueString & FieldName,VValue SelfObject)
```

Комментарий исходника

```
This loads the method that matches the given name. If it does not exist, returns `VValue()`.
```

<a id="sym-1262439"></a>

## Verse::VArchetype::NewUninitialized

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 138 · function

```
VArchetype & Verse::VArchetype::NewUninitialized(FAllocationContext Context,const uint32 InNumEntries)
```

Границы Ctags · строки 138–142

```
140 Объявляет — size_t NumBytes = offsetof(VArchetype, Entries) + InNumEntries * sizeof(Entries[0]);
141 Возвращает *new (Context.AllocateFastCell(NumBytes)) VArchetype(Context, InNumEntries)
```

<a id="sym-1262440"></a>

## Verse::VArchetype::VArchetype

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 144 · prototype

```
Verse::VArchetype::VArchetype(FAllocationContext Context,VValue InNextArchetype,const TArray<VEntry> & InEntries)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261800)

<a id="sym-1262441"></a>

## Verse::VArchetype::VArchetype

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 145 · prototype

```
Verse::VArchetype::VArchetype(FAllocationContext Context,const uint32 InNumEntries)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261801)

<a id="sym-1262442"></a>

## Verse::VClass::GetKind

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 179 · function

```
EKind Verse::VClass::GetKind() const
```

AST · строки 179–179

```
179 Возвращает Kind
```

<a id="sym-1262443"></a>

## Verse::VClass::IsStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 180 · function

```
bool Verse::VClass::IsStruct() const
```

AST · строки 180–180

```
180 Возвращает GetKind() == EKind::Struct
```

<a id="sym-1262444"></a>

## Verse::VClass::IsInterface

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 181 · function

```
bool Verse::VClass::IsInterface() const
```

AST · строки 181–181

```
181 Возвращает GetKind() == EKind::Interface
```

<a id="sym-1262445"></a>

## Verse::VClass::IsNativeRepresentation

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 183 · function

```
bool Verse::VClass::IsNativeRepresentation() const
```

Возвращает результат EnumHasAllFlags с аргументами Flags, EFlags::NativeRepresentation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–183

```
183 Возвращает EnumHasAllFlags(Flags, EFlags::NativeRepresentation)
```

<a id="sym-1262446"></a>

## Verse::VClass::IsNativeStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 184 · function

```
bool Verse::VClass::IsNativeStruct() const
```

AST · строки 184–184

```
184 Возвращает IsNativeRepresentation() && IsStruct()
```

<a id="sym-1262447"></a>

## Verse::VClass::IsNativeStructWithObjectReferences

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 185 · function

```
bool Verse::VClass::IsNativeStructWithObjectReferences() const
```

Возвращает результат EnumHasAllFlags с аргументами Flags, EFlags::NativeStructWithObjectReferences. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает EnumHasAllFlags(Flags, EFlags::NativeStructWithObjectReferences)
```

<a id="sym-1262448"></a>

## Verse::VClass::IsPredicts

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 186 · function

```
bool Verse::VClass::IsPredicts() const
```

Возвращает результат EnumHasAllFlags с аргументами Flags, EFlags::Predicts. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–186

```
186 Возвращает EnumHasAllFlags(Flags, EFlags::Predicts)
```

<a id="sym-1262449"></a>

## Verse::VClass::IsPersonaConstructible

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 187 · function

```
bool Verse::VClass::IsPersonaConstructible() const
```

Возвращает результат EnumHasAllFlags с аргументами Flags, EFlags::PersonaConstructible. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–187

```
187 Возвращает EnumHasAllFlags(Flags, EFlags::PersonaConstructible)
```

<a id="sym-1262450"></a>

## Verse::VClass::IsUnique

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 188 · function

```
bool Verse::VClass::IsUnique() const
```

Возвращает результат EnumHasAllFlags с аргументами Flags, EFlags::Unique. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает EnumHasAllFlags(Flags, EFlags::Unique)
```

<a id="sym-1262451"></a>

## Verse::VClass::IsEpicInternal

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 189 · function

```
bool Verse::VClass::IsEpicInternal() const
```

Возвращает результат EnumHasAllFlags с аргументами Flags, EFlags::EpicInternal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает EnumHasAllFlags(Flags, EFlags::EpicInternal)
```

<a id="sym-1262452"></a>

## Verse::VClass::GetInherited

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 191 · function

```
TArrayView<TWriteBarrier<VClass>> Verse::VClass::GetInherited()
```

AST · строки 191–191

```
191 Возвращает {Inherited, NumInherited}
```

<a id="sym-1262453"></a>

## Verse::VClass::GetArchetype

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 192 · function

```
VArchetype & Verse::VClass::GetArchetype() const
```

Границы Ctags · строки 192–192

```
192 Возвращает *Archetype
```

<a id="sym-1262454"></a>

## Verse::VClass::GetConstructor

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 193 · function

```
VFunction & Verse::VClass::GetConstructor() const
```

Границы Ctags · строки 193–193

```
193 Возвращает *Constructor
```

<a id="sym-1262455"></a>

## Verse::VClass::GetBlocks

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 194 · function

```
VFunction & Verse::VClass::GetBlocks() const
```

Границы Ctags · строки 194–194

```
194 Возвращает *Blocks
```

<a id="sym-1262456"></a>

## Verse::VClass::NewVObject

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 197 · prototype

```
AUTORTFM_DISABLE VValueObject & Verse::VClass::NewVObject(FAllocationContext Context,VArchetype & InArchetype)
```

Комментарий исходника

```
Allocates a new `VValueObject` that has enough space to accommodate the entries in the archetype.
```

<a id="sym-1262457"></a>

## Verse::VClass::NewVObjectOfEmergentType

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 199 · prototype

```
AUTORTFM_DISABLE VValueObject & Verse::VClass::NewVObjectOfEmergentType(FAllocationContext Context,VEmergentType & EmergentType)
```

Комментарий исходника

```
Allocates a new `VValueObject` of a known emergent type.
```

<a id="sym-1262458"></a>

## Verse::VClass::NewNativeStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 201 · prototype

```
AUTORTFM_DISABLE VNativeConstructorWrapper & Verse::VClass::NewNativeStruct(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262459"></a>

## Verse::VClass::NewNativeStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 205 · prototype

```
VNativeStruct & Verse::VClass::NewNativeStruct(FAllocationContext Context,CppStructType && Struct)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261813)

Комментарий исходника

```
Allocate a new VNativeStruct and move an existing struct into it
```

<a id="sym-1262460"></a>

## Verse::VClass::NewUObject

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 208 · prototype

```
AUTORTFM_DISABLE FOpResult Verse::VClass::NewUObject(FAllocationContext Context,VArchetype & InArchetype)
```

Комментарий исходника

```
Allocate a new `UObject`, wrapped in a data structure that tracks which fields have been initialized.
```

<a id="sym-1262461"></a>

## Verse::VClass::GetOrCreateEmergentTypeForVObject

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 210 · prototype

```
AUTORTFM_DISABLE VEmergentType & Verse::VClass::GetOrCreateEmergentTypeForVObject(FAllocationContext Context,VCppClassInfo * CppClassInfo,VArchetype & InArchetype)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262462"></a>

## Verse::VClass::GetOrCreateEmergentTypeForNativeStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 211 · prototype

```
AUTORTFM_DISABLE VEmergentType & Verse::VClass::GetOrCreateEmergentTypeForNativeStruct(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262463"></a>

## Verse::VClass::GetOrCreateEmergentTypeForNativeConstructorWrapper

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 212 · prototype

```
AUTORTFM_DISABLE VEmergentType & Verse::VClass::GetOrCreateEmergentTypeForNativeConstructorWrapper(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262464"></a>

## Verse::VClass::GetOrCreateNativeType

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 213 · prototype

```
UStruct * Verse::VClass::GetOrCreateNativeType(FAllocationContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249022)

<a id="sym-1262465"></a>

## Verse::VClass::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 231 · prototype

```
VClass & Verse::VClass::New(FAllocationContext Context,VPackage * InPackageScope,VArray * InRelativePath,VArray * InClassName,VArray * InAttributeIndices,VArray * InAttributes,VValue InImportStruct,bool bNativeBound,EKind InKind,EFlags InFlags,const TArray<VClass * > & InInherited,VArchetype & InArchetype,VProcedure & InConstructor,VProcedure * InBlocks=nullptr)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261814)

Комментарий исходника

```
Creates a new class.

@param InPackageScope        Containing package or null.
@param InRelativePath        Path within containing package.
@param InClassName           Unqualified name.
@param InAttributeIndices
@param InAttributes
@param InImportStruct        The Unreal class/struct that is being reflected by this Verse VM type.
@param bNativeBound
@param InKind                Class, Struct or Interface.
@param InFlags
@param InInherited           An array of base classes, in order of inheritance.
@param InArchetype           The sequence of fields and blocks in the class body.
@param InConstructor         The class body's bytecode that initializes its fields.
```

<a id="sym-1262466"></a>

## Verse::VClass::SubsumesImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 247 · prototype

```
bool Verse::VClass::SubsumesImpl(FAllocationContext,VValue)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249032)

<a id="sym-1262467"></a>

## Verse::VClass::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 249 · prototype

```
AUTORTFM_DISABLE void Verse::VClass::SerializeLayout(FAllocationContext Context,VClass * & This,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262468"></a>

## Verse::VClass::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 250 · prototype

```
AUTORTFM_DISABLE void Verse::VClass::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262469"></a>

## Verse::VClass::ToJSONImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 252 · prototype

```
AUTORTFM_DISABLE TSharedPtr<FJsonValue> Verse::VClass::ToJSONImpl(FRunningContext,EValueJSONFormat,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback,uint32 RecursionDepth,FJsonObject * Defs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262470"></a>

## Verse::VClass::FromJSONImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 253 · prototype

```
AUTORTFM_DISABLE VValue Verse::VClass::FromJSONImpl(FRunningContext,const FJsonValue &,EValueJSONFormat,FFromJsonCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262471"></a>

## Verse::VClass::VClass

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 256 · prototype

```
AUTORTFM_DISABLE Verse::VClass::VClass(FAllocationContext Context,VPackage * InPackageScope,VArray * InRelativePath,VArray * InClassName,VArray * InAttributeIndices,VArray * InAttributes,VValue InImportStruct,bool bInNativeBound,EKind InKind,EFlags InFlags,const TArray<VClass * > & InInherited,VArchetype & InArchetype,VProcedure & InConstructor,VProcedure * InBlocks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262472"></a>

## Verse::VClass::VClass

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 272 · prototype

```
AUTORTFM_DISABLE Verse::VClass::VClass(FAllocationContext Context,int32 NumInherited)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262473"></a>

## Verse::VClass::WalkArchetypeFields

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 276 · prototype

```
AUTORTFM_DISABLE void Verse::VClass::WalkArchetypeFields(FAllocationContext Context,VArchetype & InArchetype,VClass & InClass,VArchetype * InNextArchetype,int32 & BaseIndex,TFunction<void (int32 &)> WalkSuper,TFunction<void (VArchetype::VEntry &,int32,VClass &)> FieldCallbackProc)
```

Комментарий исходника

```
Walks a chain of archetypes recursively, calling FieldCallbackProc for each entry.
BaseIndex is added to the entry indices passed to FieldCallbackProc; initial callers probably just want 0.
```

<a id="sym-1262474"></a>

## Verse::VClass::BindNativeClass

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 286 · prototype

```
AUTORTFM_DISABLE FOpResult Verse::VClass::BindNativeClass(FAllocationContext Context,bool bImported)
```

Комментарий исходника

```
Creates an associated UClass or UScriptStruct for this VClass
```

<a id="sym-1262475"></a>

## Verse::VClass::CommonPrepare

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 288 · prototype

```
void Verse::VClass::CommonPrepare(FAllocationContext Context,FInitOrValidateUStruct & InitOrValidate,UStruct * Type)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249018)

<a id="sym-1262476"></a>

## Verse::VClass::Prepare

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 289 · prototype

```
void Verse::VClass::Prepare(FAllocationContext Context,FInitOrValidateUVerseStruct & InitOrValidate,UVerseStruct * Type)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249019)

<a id="sym-1262477"></a>

## Verse::VClass::Prepare

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 290 · prototype

```
void Verse::VClass::Prepare(FAllocationContext Context,FInitOrValidateUVerseClass & InitOrValidate,UVerseClass * Type)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249020)

<a id="sym-1262478"></a>

## Verse::VClass::LinkSuperInterface

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 291 · prototype

```
void Verse::VClass::LinkSuperInterface(FAllocationContext Context,FInitOrValidateUVerseClass & InitOrValidate,VClass & SuperInterface,EAddInterfaceType InterfaceType)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249021)

<a id="sym-1262479"></a>

## Verse::VClass::CreateShapeForUStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 293 · prototype

```
AUTORTFM_DISABLE VShape * Verse::VClass::CreateShapeForUStruct(FAllocationContext Context,TFunction<FProperty * (VArchetype::VEntry &,int32)> && CreateProperty,TFunction<UFunction * (VArchetype::VEntry &)> && CreateFunction)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 798](symbols-1250.md#sym-1249014)

<a id="sym-1262480"></a>

## Verse::VClass::CreateShapeForExistingUStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 297 · prototype

```
AUTORTFM_DISABLE VShape * Verse::VClass::CreateShapeForExistingUStruct(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262481"></a>

## Verse::VClass::MaybeCreateUFunctionForCallee

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 298 · prototype

```
UFunction * Verse::VClass::MaybeCreateUFunctionForCallee(Verse::FAllocationContext Context,VFunction & Callee)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249017)

<a id="sym-1262482"></a>

## Verse::VClass::ConstructNativeDefaultObject

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 300 · prototype

```
AUTORTFM_DISABLE FOpResult Verse::VClass::ConstructNativeDefaultObject(FRunningContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262483"></a>

## Verse::VClass::InitSuperDefaultObject

Source/Runtime/CoreUObject/Public/VerseVM/VVMClass.h, строка 301 · prototype

```
AUTORTFM_DISABLE FOpResult Verse::VClass::InitSuperDefaultObject(FRunningContext Context,VValue Self,TArrayView<VValue> Arguments)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262484"></a>

## Verse::FCollectionCycleRequest::FCollectionCycleRequest

Source/Runtime/CoreUObject/Public/VerseVM/VVMCollectionCycleRequest.h, строка 15 · prototype

```
Verse::FCollectionCycleRequest::FCollectionCycleRequest()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1262485"></a>

## Verse::FCollectionCycleRequest::IsDone

Source/Runtime/CoreUObject/Public/VerseVM/VVMCollectionCycleRequest.h, строка 17 · prototype

```
bool Verse::FCollectionCycleRequest::IsDone() const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249044)

<a id="sym-1262486"></a>

## Verse::FCollectionCycleRequest::Wait

Source/Runtime/CoreUObject/Public/VerseVM/VVMCollectionCycleRequest.h, строка 22 · prototype

```
void Verse::FCollectionCycleRequest::Wait(FIOContext Context) const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249045)

Комментарий исходника

```
This needs an IO context because waiting for the GC in a running context is sure to deadlock.

Waiting on one of these requests is totally optional.
```

<a id="sym-1262487"></a>

## Verse::FCollectionCycleRequest::Previous

Source/Runtime/CoreUObject/Public/VerseVM/VVMCollectionCycleRequest.h, строка 24 · function

```
FCollectionCycleRequest Verse::FCollectionCycleRequest::Previous() const
```

AST · строки 24–34

```
26 Если (!RequestedCycleVersion)
28   Возвращает *this
30 Иначе
32   Возвращает FCollectionCycleRequest(RequestedCycleVersion - 1)
```

<a id="sym-1262488"></a>

## Verse::FCollectionCycleRequest::FCollectionCycleRequest

Source/Runtime/CoreUObject/Public/VerseVM/VVMCollectionCycleRequest.h, строка 39 · function

```
Verse::FCollectionCycleRequest::FCollectionCycleRequest(uint64 InRequestedCycleVersion)
```

AST · строки 39–42

```
40 Инициализирует — : RequestedCycleVersion(InRequestedCycleVersion)
41 Пустое тело функции.
```

<a id="sym-1262489"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FContentScopeCleanupSignature,bool)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FContentScopeCleanupSignature,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1262490"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 22 · prototype

```
UE_API DECLARE_LOG_CATEGORY_EXTERN(LogContentScope,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1262491"></a>

## verse::FContentScope::FContentScope

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 37 · function

```
verse::FContentScope::FContentScope(const UObject * InInstantiationOuter)
```

AST · строки 37–40

```
38 Инициализирует — : InstantiationOuter(InInstantiationOuter)
39 Пустое тело функции.
```

<a id="sym-1262492"></a>

## verse::FContentScope::~FContentScope

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 42 · prototype

```
verse::FContentScope::~FContentScope()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1262493"></a>

## verse::FContentScope::ShouldExecuteCodeWithThisScope

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 44 · function

```
bool verse::FContentScope::ShouldExecuteCodeWithThisScope() const
```

AST · строки 44–44

```
44 Возвращает !WasTerminated()
```

<a id="sym-1262494"></a>

## verse::FContentScope::WasTerminated

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 45 · function

```
bool verse::FContentScope::WasTerminated() const
```

AST · строки 45–45

```
45 Возвращает bTerminated
```

<a id="sym-1262495"></a>

## verse::FContentScope::GetInstantiationOuter

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 47 · function

```
const UObject * verse::FContentScope::GetInstantiationOuter() const
```

Возвращает результат InstantiationOuter.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает InstantiationOuter.Get()
```

<a id="sym-1262496"></a>

## verse::FContentScope::GetWorldContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 48 · function

```
const UObject * verse::FContentScope::GetWorldContext() const
```

Возвращает результат InstantiationOuter.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает InstantiationOuter.Get()
```

<a id="sym-1262497"></a>

## verse::FContentScope::GetTaskGroup

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 51 · prototype

```
verse::task_group * verse::FContentScope::GetTaskGroup()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262498"></a>

## verse::FContentScope::GetTaskGroup

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 53 · prototype

```
Verse::VTaskGroup * verse::FContentScope::GetTaskGroup()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262499"></a>

## verse::FContentScope::HasActiveTasks

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 56 · prototype

```
bool verse::FContentScope::HasActiveTasks() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262500"></a>

## verse::FContentScope::Terminate

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 57 · prototype

```
void verse::FContentScope::Terminate()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262501"></a>

## verse::FContentScope::ResetTerminationState

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 58 · prototype

```
void verse::FContentScope::ResetTerminationState()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262502"></a>

## verse::FContentScope::ReserveActorFromQuota

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 60 · prototype

```
bool verse::FContentScope::ReserveActorFromQuota()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262503"></a>

## verse::FContentScope::CanReserveActorFromQuota

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 61 · prototype

```
bool verse::FContentScope::CanReserveActorFromQuota() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262504"></a>

## verse::FContentScope::ReleaseActorToQuota

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 62 · prototype

```
void verse::FContentScope::ReleaseActorToQuota()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262505"></a>

## verse::FContentScope::HasContent

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 64 · prototype

```
bool verse::FContentScope::HasContent() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262506"></a>

## verse::FContentScope::ShouldRuntimeErrorOnNullObjectAccess

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 67 · function

```
bool verse::FContentScope::ShouldRuntimeErrorOnNullObjectAccess()
```

AST · строки 67–70

```
69 Возвращает bShouldRuntimeErrorOnNullObjectAccess
```

<a id="sym-1262507"></a>

## verse::FContentScope::SetShouldRuntimeErrorOnNullObjectAccess

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 71 · function

```
void verse::FContentScope::SetShouldRuntimeErrorOnNullObjectAccess(bool bShould)
```

Выполняет присваивание bShouldRuntimeErrorOnNullObjectAccess из bShould. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–71

```
71 Записывает в bShouldRuntimeErrorOnNullObjectAccess значение bShould
```

<a id="sym-1262508"></a>

## verse::FContentScope::GetCreatorDebugName

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 74 · prototype

```
UE_API FString verse::FContentScope::GetCreatorDebugName() const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249049)

<a id="sym-1262509"></a>

## verse::FContentScope::SetCreatorDebugName

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 75 · prototype

```
UE_API void verse::FContentScope::SetCreatorDebugName(const FStringView & InCreatorDebugName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249047)

<a id="sym-1262510"></a>

## verse::FContentScope::SetCreatorDebugNameFromObject

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 76 · prototype

```
UE_API void verse::FContentScope::SetCreatorDebugNameFromObject(const UObject * Object)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249048)

<a id="sym-1262511"></a>

## verse::FContentScope::SetOwner

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 80 · function

```
void verse::FContentScope::SetOwner(const UObject * InOwner)
```

Выполняет присваивание Owner из InOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–80

```
80 Записывает в Owner значение InOwner
```

<a id="sym-1262512"></a>

## verse::FContentScope::GetOwner

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 81 · function

```
const UObject * verse::FContentScope::GetOwner() const
```

Возвращает результат Owner.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает Owner.Get()
```

<a id="sym-1262513"></a>

## verse::FContentScopeGuard::FContentScopeGuard

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 105 · prototype

```
UE_API verse::FContentScopeGuard::FContentScopeGuard(const TSharedRef<FContentScope> & InContent)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249050)

<a id="sym-1262514"></a>

## verse::FContentScopeGuard::~FContentScopeGuard

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 106 · prototype

```
UE_API verse::FContentScopeGuard::~FContentScopeGuard()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249051)

<a id="sym-1262515"></a>

## verse::FContentScopeGuard::FContentScopeGuard

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 108 · prototype

```
verse::FContentScopeGuard::FContentScopeGuard(const FContentScopeGuard &)
```

Явное объявление · строки 108–108

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1262516"></a>

## verse::FContentScopeGuard::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 109 · prototype

```
FContentScopeGuard & verse::FContentScopeGuard::operator =(const FContentScopeGuard &)
```

Явное объявление · строки 109–109

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1262517"></a>

## verse::FContentScopeGuard::IsActive

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 111 · function

```
bool verse::FContentScopeGuard::IsActive()
```

AST · строки 111–111

```
111 Возвращает GetActiveScopeGuard() != nullptr
```

<a id="sym-1262518"></a>

## verse::FContentScopeGuard::GetActiveScope

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 112 · function

```
const TSharedRef<FContentScope> & verse::FContentScopeGuard::GetActiveScope()
```

Границы Ctags · строки 112–112

```
112 Возвращает GetActiveScopeGuard()->ContentScope
```

<a id="sym-1262519"></a>

## verse::FContentScopeGuard::ScheduleTerminateContentScope

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 114 · prototype

```
UE_API void verse::FContentScopeGuard::ScheduleTerminateContentScope(TSharedRef<FContentScope> ContentScope)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249052)

<a id="sym-1262520"></a>

## verse::FContentScopeGuard::OnInactive

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 118 · prototype

```
UE_API void verse::FContentScopeGuard::OnInactive(TFunction<void ()> && Callback)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249054)

Комментарий исходника

```
If there is an active content scope, enqueues Callback to be called when the last active content scope is popped from the stack.
IF there is no active content scope, calls Callback immediately.
```

<a id="sym-1262521"></a>

## verse::FContentScopeGuard::EnforceExecutionTimeForActiveContentScope

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 120 · prototype

```
UE_API bool verse::FContentScopeGuard::EnforceExecutionTimeForActiveContentScope()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249055)

<a id="sym-1262522"></a>

## verse::FContentScopeGuard::GetActiveScopeGuard

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 123 · prototype

```
UE_API FContentScopeGuard * & verse::FContentScopeGuard::GetActiveScopeGuard()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249056)

<a id="sym-1262523"></a>

## verse::FContentScopeGuard::GetRootScopeGuard

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 124 · prototype

```
UE_API FContentScopeGuard * verse::FContentScopeGuard::GetRootScopeGuard()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249057)

<a id="sym-1262524"></a>

## verse::FContentScopeGuard::EnforceExecutionTime

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 126 · prototype

```
UE_API bool verse::FContentScopeGuard::EnforceExecutionTime()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249058)

<a id="sym-1262525"></a>

## verse::GetInstantiationOuter

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 135 · prototype

```
UE_API UObject * verse::GetInstantiationOuter()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249059)

<a id="sym-1262526"></a>

## verse::GetInstantiationFlags

Source/Runtime/CoreUObject/Public/VerseVM/VVMContentScope.h, строка 136 · prototype

```
UE_API EObjectFlags verse::GetInstantiationFlags()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249060)

<a id="sym-1262527"></a>

## Verse::FContext::FContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 58 · prototype

```
Verse::FContext::FContext()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1262528"></a>

## Verse::FContext::FContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 60 · function

```
Verse::FContext::FContext(const FContext & Other)
```

AST · строки 60–64

```
61 Инициализирует — : EncodedWord(Other.EncodedWord)
63 Вызывает CheckBaseInvariants()
```

<a id="sym-1262529"></a>

## Verse::FContext::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 66 · prototype

```
FContext & Verse::FContext::operator =(const FContext &)
```

Явное объявление · строки 66–66

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1262530"></a>

## Verse::FContext::IsInHandshake

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 68 · function

```
EIsInHandshake Verse::FContext::IsInHandshake() const
```

AST · строки 68–71

```
70 Возвращает (EncodedWord & IsInHandshakeBit) ? EIsInHandshake::Yes : EIsInHandshake::No
```

<a id="sym-1262531"></a>

## Verse::FContext::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 73 · function

```
bool Verse::FContext::operator ==(const FContext & Other) const
```

AST · строки 73–76

```
75 Возвращает GetImpl() == Other.GetImpl()
```

<a id="sym-1262532"></a>

## Verse::FContext::operator bool

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 78 · function

```
Verse::FContext::operator bool() const
```

Границы Ctags · строки 78–81

```
80 Возвращает !!GetImpl()
```

<a id="sym-1262533"></a>

## Verse::FContext::GetHeapRole

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 83 · function

```
EContextHeapRole Verse::FContext::GetHeapRole() const
```

AST · строки 83–86

```
85 Возвращает GetImpl()->GetHeapRole()
```

<a id="sym-1262534"></a>

## Verse::FContext::EnableManualStackScanning

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 88 · function

```
void Verse::FContext::EnableManualStackScanning() const
```

AST · строки 88–91

```
90 Вызывает GetImpl()->EnableManualStackScanning()
```

<a id="sym-1262535"></a>

## Verse::FContext::UsesManualStackScanning

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 93 · function

```
bool Verse::FContext::UsesManualStackScanning() const
```

AST · строки 93–96

```
95 Возвращает GetImpl()->UsesManualStackScanning()
```

<a id="sym-1262536"></a>

## Verse::FContext::ManualStackScanRequested

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 100 · function

```
bool Verse::FContext::ManualStackScanRequested() const
```

AST · строки 100–103

```
102 Возвращает GetImpl()->ManualStackScanRequested()
```

<a id="sym-1262537"></a>

## Verse::FContext::ClearManualStackScanRequest

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 115 · function

```
void Verse::FContext::ClearManualStackScanRequest() const
```

AST · строки 115–118

```
117 Вызывает GetImpl()->ClearManualStackScanRequest()
```

<a id="sym-1262538"></a>

## Verse::FContext::IsInManuallyEmptyStack

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 120 · function

```
bool Verse::FContext::IsInManuallyEmptyStack() const
```

AST · строки 120–123

```
122 Возвращает GetImpl()->IsInManuallyEmptyStack()
```

<a id="sym-1262539"></a>

## Verse::FContext::SetIsInManuallyEmptyStack

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 125 · function

```
void Verse::FContext::SetIsInManuallyEmptyStack(bool bInIsInManuallyEmptyStack) const
```

AST · строки 125–128

```
127 Вызывает GetImpl()->SetIsInManuallyEmptyStack(bInIsInManuallyEmptyStack)
```

<a id="sym-1262540"></a>

## Verse::FContext::NativeFrame

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 130 · function

```
FNativeFrame * Verse::FContext::NativeFrame()
```

AST · строки 130–134

```
132 Объявляет — FContextImpl* Impl = FContextImpl::GetCurrentImpl();
133 Возвращает (Impl && Impl->IsLive()) ? Impl->NativeFrame() : nullptr
```

<a id="sym-1262541"></a>

## Verse::FContext::AttachedDebugger

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 136 · function

```
void Verse::FContext::AttachedDebugger()
```

Передаёт управление FContextImpl::AttachedDebugger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает FContextImpl::AttachedDebugger()
```

<a id="sym-1262542"></a>

## Verse::FContext::DetachedDebugger

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 140 · function

```
void Verse::FContext::DetachedDebugger()
```

Передаёт управление FContextImpl::DetachedDebugger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает FContextImpl::DetachedDebugger()
```

<a id="sym-1262543"></a>

## Verse::FContext::RaiseVerseRuntimeError

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 145 · prototype

```
void Verse::FContext::RaiseVerseRuntimeError(const Verse::ERuntimeDiagnostic Diagnostic,const FText & ErrorMsg)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250002)

<a id="sym-1262544"></a>

## Verse::FContext::FContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 153 · function

```
Verse::FContext::FContext(FContextImpl * Impl,EIsInHandshake IsInHandshake)
```

AST · строки 153–158

```
155 Вызывает SetImpl(Impl)
156 Вызывает SetIsInHandshake(IsInHandshake)
157 Вызывает CheckBaseInvariants()
```

<a id="sym-1262545"></a>

## Verse::FContext::CheckBaseInvariants

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 160 · function

```
void Verse::FContext::CheckBaseInvariants() const
```

AST · строки 160–163

```
162 Вызывает checkSlow(GetImpl()->IsLive() || IsInHandshake() == EIsInHandshake::Yes)
```

<a id="sym-1262546"></a>

## Verse::FContext::GetImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 165 · function

```
FContextImpl * Verse::FContext::GetImpl() const
```

AST · строки 165–168

```
167 Возвращает reinterpret_cast<FContextImpl*>(EncodedWord & ~IsInHandshakeBit)
```

<a id="sym-1262547"></a>

## Verse::FContext::SetImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 170 · function

```
void Verse::FContext::SetImpl(FContextImpl * Impl)
```

AST · строки 170–173

```
172 Записывает в EncodedWord значение (EncodedWord & IsInHandshakeBit) | reinterpret_cast<uintptr_t>(Impl)
```

<a id="sym-1262548"></a>

## Verse::FContext::SetIsInHandshake

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 175 · function

```
void Verse::FContext::SetIsInHandshake(EIsInHandshake IsInHandshake)
```

AST · строки 175–178

```
177 Записывает в EncodedWord значение (EncodedWord & ~IsInHandshakeBit) | (IsInHandshake == EIsInHandshake::Yes ? IsInHandshakeBit : 0)
```

<a id="sym-1262549"></a>

## Verse::FIOContextPromise::FIOContextPromise

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 187 · prototype

```
Verse::FIOContextPromise::FIOContextPromise()
```

Явное объявление · строки 187–187

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1262550"></a>

## Verse::FIOContext::FIOContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 202 · function

```
Verse::FIOContext::FIOContext(const FIOContext & Other)
```

AST · строки 202–206

```
203 Инициализирует — : FContext(Other)
205 Вызывает CheckIOInvariants()
```

<a id="sym-1262551"></a>

## Verse::FIOContext::FIOContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 208 · function

```
Verse::FIOContext::FIOContext(const FIOContextPromise & Other)
```

AST · строки 208–212

```
209 Инициализирует — : FContext(FContextImpl::GetCurrentImpl(), EIsInHandshake::No)
211 Вызывает CheckIOInvariants()
```

<a id="sym-1262552"></a>

## Verse::FIOContext::Create

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 217 · function

```
void Verse::FIOContext::Create(AUTORTFM_IMPLICIT_DISABLE const TFunc & Func,EContextHeapRole HeapRole=EContextHeapRole::Mutator)
```

AST · строки 217–223

```
219 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
220 Объявляет — FIOContext Context(FContextImpl::ClaimOrAllocateContext(HeapRole), EIsInHandshake::No);
221 Вызывает Func(Context)
222 Вызывает Context.GetImpl()->ReleaseContext()
```

<a id="sym-1262553"></a>

## Verse::FIOContext::AcquireAccess

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 226 · prototype

```
void Verse::FIOContext::AcquireAccess(AUTORTFM_IMPLICIT_DISABLE const TFunc & Func) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1262554"></a>

## Verse::FIOContext::CreateForManualStackScanning

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 230 · function

```
FIOContext Verse::FIOContext::CreateForManualStackScanning()
```

AST · строки 230–235

```
232 Объявляет — FIOContext Context(FContextImpl::ClaimOrAllocateContext(EContextHeapRole::Mutator), EIsInHandshake::No);
233 Вызывает Context.EnableManualStackScanning()
234 Возвращает Context
```

<a id="sym-1262555"></a>

## Verse::FIOContext::ReleaseForManualStackScanning

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 237 · function

```
void Verse::FIOContext::ReleaseForManualStackScanning()
```

AST · строки 237–241

```
239 Вызывает checkSlow(UsesManualStackScanning())
240 Вызывает GetImpl()->ReleaseContext()
```

<a id="sym-1262556"></a>

## Verse::FIOContext::AcquireAccessForManualStackScanning

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 243 · prototype

```
FRunningContext Verse::FIOContext::AcquireAccessForManualStackScanning()
```

[Разбор связанной реализации](symbols-1263.md#sym-1262667)

<a id="sym-1262557"></a>

## Verse::FIOContext::PairHandshake

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 247 · prototype

```
void Verse::FIOContext::PairHandshake(FContext Context,AUTORTFM_IMPLICIT_DISABLE TFunctionRef<void (FHandshakeContext)> HandshakeAction) const
```

Комментарий исходника

```
Wait until the target context runs the given function. If that context doesn't have access, the action
runs immediately and on the calling thread.
```

<a id="sym-1262558"></a>

## Verse::FIOContext::SoftHandshake

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 253 · prototype

```
void Verse::FIOContext::SoftHandshake(AUTORTFM_IMPLICIT_DISABLE TFunctionRef<void (FHandshakeContext)> HandshakeAction) const
```

Комментарий исходника

```
Wait until all currently running contexts run the given function. For contexts that don't have access,
the action runs immediately and on the calling thread. Also calls the function for the calling thread.

The soft handshake is the basis for the Verse concurrent GC.
```

<a id="sym-1262559"></a>

## Verse::FIOContext::HardHandshake

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 271 · prototype

```
void Verse::FIOContext::HardHandshake(AUTORTFM_IMPLICIT_DISABLE TFunctionRef<void (FHardHandshakeContext)> HandshakeAction) const
```

Комментарий исходника

```
This is the structured stop-the-world API. Threads are stopped before HandshakeAction runs and resumed
after it returns. HandshakeAction is a FHardHandshakeContext, which is a subclass of FIOContext - so you
can do anything an IO context can do while inside the handshake, including:
- Acquiring access and then doing anything a running context lets you do
- Start new threads (which aren't going to be stopped)
- Do soft and pair handshakes (stopped threads show up as not having access)

Of course, that's super dangerous, since who knows what locks are being held by stopped threads. For sure,
you won't want to acquire locks that would be held in a running context while inside a hard handshake.

Only one hard handshake can happen at any time. Attempting to hard handshake while one is already
happening blocks until that one finishes. That's because hard handshakes use StopTheWorld under the
hood, and StopTheWorld grabs a lock.

FIXME: We should allow hard handshaking a subset of threads. For example, we want to be able to hard
handshake all but the GC threads.
```

<a id="sym-1262560"></a>

## Verse::FIOContext::StopTheWorld

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 293 · prototype

```
FStoppedWorld Verse::FIOContext::StopTheWorld() const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249064)

Комментарий исходника

```
This is the unstructured stop-the-world API. Threads are resumed whenever the FStoppedWorld object dies. It
has move semantics, so you can keep it alive by moving it around. Additionally, the FStoppedWorld can tell
you about all of the threads that were stopped and it gives you an access context to each of them.

The calling thread is not stopped.

It's legal to stop the world and then execute anything that an IO context would let you execute,
including:
- Acquiring access and then doing anything a running context lets you do
- Start new threads (which aren't going to be stopped)
- Do soft and pair handshakes (stopped threads show up as not having access)

Of course, that's super dangerous, since who knows what locks are being held by stopped threads. For sure,
you won't want to stop the world and acquire locks that would be held in a running context.

Only one thread can stop the world at any time. Hard handshakes use the StopTheWorld mechanism, so if
a hard handshake is happening then stop-the-world blocks and vice-versa.

FIXME: We should allow stopping just a subset of threads. For example, we want to be able to hard
handshake all but the GC threads.
```

<a id="sym-1262561"></a>

## Verse::FIOContext::FIOContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 296 · prototype

```
Verse::FIOContext::FIOContext()
```

Явное объявление · строки 296–296

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1262562"></a>

## Verse::FIOContext::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 297 · prototype

```
FIOContext & Verse::FIOContext::operator =(const FIOContext &)
```

Явное объявление · строки 297–297

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1262563"></a>

## Verse::FIOContext::CheckIOInvariants

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 299 · function

```
void Verse::FIOContext::CheckIOInvariants() const
```

AST · строки 299–302

```
301 Вызывает checkSlow(!GetImpl()->HasAccess())
```

<a id="sym-1262564"></a>

## Verse::FIOContext::DieIfInvariantsBroken

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 304 · prototype

```
void Verse::FIOContext::DieIfInvariantsBroken() const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249061)

<a id="sym-1262565"></a>

## Verse::FIOContext::CheckInvariants

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 305 · function

```
void Verse::FIOContext::CheckInvariants() const
```

AST · строки 305–309

```
307 Вызывает CheckBaseInvariants()
308 Вызывает CheckIOInvariants()
```

<a id="sym-1262566"></a>

## Verse::FIOContext::FIOContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 311 · function

```
Verse::FIOContext::FIOContext(FContextImpl * Impl,EIsInHandshake IsInHandshake)
```

AST · строки 311–315

```
312 Инициализирует — : FContext(Impl, IsInHandshake)
314 Вызывает CheckIOInvariants()
```

<a id="sym-1262567"></a>

## Verse::FIOContext::FIOContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 320 · prototype

```
Verse::FIOContext::FIOContext(const FRunningContext & Other)
```

[Разбор связанной реализации](symbols-1263.md#sym-1262664)

<a id="sym-1262568"></a>

## Verse::FPackageScope::FPackageScope

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 337 · function

```
Verse::FPackageScope::FPackageScope(FInitializer Initializer)
```

AST · строки 337–341

```
338 Инициализирует — : Impl(Initializer.Impl) , OldPackage(Impl->SetCurrentPackage(Initializer.NewPackage))
340 Пустое тело функции.
```

<a id="sym-1262569"></a>

## Verse::FPackageScope::FPackageScope

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 343 · prototype

```
Verse::FPackageScope::FPackageScope(const FPackageScope &)
```

Явное объявление · строки 343–343

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1262570"></a>

## Verse::FPackageScope::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 344 · prototype

```
FPackageScope & Verse::FPackageScope::operator =(const FPackageScope &)
```

Явное объявление · строки 344–344

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1262571"></a>

## Verse::FPackageScope::FPackageScope

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 345 · prototype

```
Verse::FPackageScope::FPackageScope(FPackageScope &&)
```

Явное объявление · строки 345–345

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1262572"></a>

## Verse::FPackageScope::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 346 · prototype

```
FPackageScope & Verse::FPackageScope::operator =(FPackageScope && Other)
```

Явное объявление · строки 346–346

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1262573"></a>

## Verse::FPackageScope::~FPackageScope

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 348 · function

```
Verse::FPackageScope::~FPackageScope()
```

Передаёт управление Impl->SetCurrentPackage с аргументами OldPackage. Сам вызов записан как отдельная инструкция.

AST · строки 348–348

```
348 Вызывает Impl->SetCurrentPackage(OldPackage)
```

<a id="sym-1262574"></a>

## Verse::FAccessContextPromise::FAccessContextPromise

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 354 · prototype

```
Verse::FAccessContextPromise::FAccessContextPromise()
```

Явное объявление · строки 354–354

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1262575"></a>

## Verse::FAccessContext::FAccessContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 365 · function

```
Verse::FAccessContext::FAccessContext(const FAccessContext & Other)
```

AST · строки 365–369

```
366 Инициализирует — : FContext(Other)
368 Вызывает CheckAccessInvariants()
```

<a id="sym-1262576"></a>

## Verse::FAccessContext::FAccessContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 371 · function

```
Verse::FAccessContext::FAccessContext(const FAccessContextPromise & Other)
```

AST · строки 371–375

```
372 Инициализирует — : FContext(FContextImpl::GetCurrentImpl(), EIsInHandshake::No)
374 Вызывает CheckAccessInvariants()
```

<a id="sym-1262577"></a>

## Verse::FAccessContext::StopAllocators

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 377 · function

```
void Verse::FAccessContext::StopAllocators() const
```

AST · строки 377–380

```
379 Вызывает GetImpl()->StopAllocators()
```

<a id="sym-1262578"></a>

## Verse::FAccessContext::GetMarkStack

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 382 · function

```
FMarkStack & Verse::FAccessContext::GetMarkStack() const
```

Границы Ctags · строки 382–385

```
384 Возвращает GetImpl()->MarkStack
```

<a id="sym-1262579"></a>

## Verse::FAccessContext::RunWriteBarrier

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 387 · function

```
void Verse::FAccessContext::RunWriteBarrier(VCell * Cell) const
```

AST · строки 387–390

```
389 Вызывает GetImpl()->RunWriteBarrier(Cell)
```

<a id="sym-1262580"></a>

## Verse::FAccessContext::RunWriteBarrierNonNull

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 392 · function

```
void Verse::FAccessContext::RunWriteBarrierNonNull(const VCell * Cell) const
```

AST · строки 392–395

```
394 Вызывает GetImpl()->RunWriteBarrierNonNull(Cell)
```

<a id="sym-1262581"></a>

## Verse::FAccessContext::RunWriteBarrierNonNullDuringMarking

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 397 · function

```
void Verse::FAccessContext::RunWriteBarrierNonNullDuringMarking(VCell * Cell) const
```

AST · строки 397–400

```
399 Вызывает GetImpl()->RunWriteBarrierNonNullDuringMarking(Cell)
```

<a id="sym-1262582"></a>

## Verse::FAccessContext::RunWriteBarrierDuringMarking

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 402 · function

```
void Verse::FAccessContext::RunWriteBarrierDuringMarking(VCell * Cell) const
```

AST · строки 402–405

```
404 Вызывает GetImpl()->RunWriteBarrierDuringMarking(Cell)
```

<a id="sym-1262583"></a>

## Verse::FAccessContext::RunWeakReadBarrier

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 407 · function

```
VCell * Verse::FAccessContext::RunWeakReadBarrier(VCell * Cell) const
```

AST · строки 407–410

```
409 Возвращает GetImpl()->RunWeakReadBarrier(Cell)
```

<a id="sym-1262584"></a>

## Verse::FAccessContext::RunWeakReadBarrierUnmarkedWhenActive

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 412 · function

```
VCell * Verse::FAccessContext::RunWeakReadBarrierUnmarkedWhenActive(VCell * Cell) const
```

AST · строки 412–416

```
414 Возвращает GetImpl()->RunWeakReadBarrierUnmarkedWhenActive(Cell, [this](const VCell* Cell) { GetImpl()->MarkStack.MarkNonNull(Cell); })
```

<a id="sym-1262585"></a>

## Verse::FAccessContext::RunWeakReadBarrierUnmarkedWhenActive::__anonca882af50102

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 415 · function

```
Verse::FAccessContext::RunWeakReadBarrierUnmarkedWhenActive::__anonca882af50102(const VCell* Cell)
```

Лямбда AST · строки 415–415

```
415 Захват лямбды — [this]
415 Вызывает GetImpl()->MarkStack.MarkNonNull(Cell)
```

<a id="sym-1262586"></a>

## Verse::FAccessContext::RunAuxWriteBarrier

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 418 · function

```
void Verse::FAccessContext::RunAuxWriteBarrier(void * Aux) const
```

AST · строки 418–421

```
420 Вызывает GetImpl()->RunAuxWriteBarrier(Aux)
```

<a id="sym-1262587"></a>

## Verse::FAccessContext::RunAuxWriteBarrierNonNull

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 423 · function

```
void Verse::FAccessContext::RunAuxWriteBarrierNonNull(const void * Aux) const
```

AST · строки 423–426

```
425 Вызывает GetImpl()->RunAuxWriteBarrierNonNull(Aux)
```

<a id="sym-1262588"></a>

## Verse::FAccessContext::RunAuxWriteBarrierNonNullDuringMarking

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 428 · function

```
void Verse::FAccessContext::RunAuxWriteBarrierNonNullDuringMarking(void * Aux) const
```

AST · строки 428–431

```
430 Вызывает GetImpl()->RunAuxWriteBarrierNonNullDuringMarking(Aux)
```

<a id="sym-1262589"></a>

## Verse::FAccessContext::RunAuxWriteBarrierDuringMarking

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 433 · function

```
void Verse::FAccessContext::RunAuxWriteBarrierDuringMarking(void * Aux) const
```

AST · строки 433–436

```
435 Вызывает GetImpl()->RunAuxWriteBarrierDuringMarking(Aux)
```

<a id="sym-1262590"></a>

## Verse::FAccessContext::RunAuxWeakReadBarrier

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 438 · function

```
void * Verse::FAccessContext::RunAuxWeakReadBarrier(void * Aux) const
```

AST · строки 438–441

```
440 Возвращает GetImpl()->RunAuxWeakReadBarrier(Aux)
```

<a id="sym-1262591"></a>

## Verse::FAccessContext::RunAuxWeakReadBarrierUnmarkedWhenActive

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 443 · function

```
void * Verse::FAccessContext::RunAuxWeakReadBarrierUnmarkedWhenActive(void * Aux) const
```

AST · строки 443–447

```
445 Возвращает GetImpl()->RunWeakReadBarrierUnmarkedWhenActive(Aux, [this](const void* Aux) { GetImpl()->MarkStack.MarkAuxNonNull(Aux); })
```

<a id="sym-1262592"></a>

## Verse::FAccessContext::RunAuxWeakReadBarrierUnmarkedWhenActive::__anonca882af50202

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 446 · function

```
Verse::FAccessContext::RunAuxWeakReadBarrierUnmarkedWhenActive::__anonca882af50202(const void* Aux)
```

Лямбда AST · строки 446–446

```
446 Захват лямбды — [this]
446 Вызывает GetImpl()->MarkStack.MarkAuxNonNull(Aux)
```

<a id="sym-1262593"></a>

## Verse::FAccessContext::CurrentTransaction

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 449 · function

```
FTransaction * Verse::FAccessContext::CurrentTransaction() const
```

AST · строки 449–452

```
451 Возвращает GetImpl()->CurrentTransaction()
```

<a id="sym-1262594"></a>

## Verse::FAccessContext::SetCurrentTransaction

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 454 · function

```
void Verse::FAccessContext::SetCurrentTransaction(FTransaction * Transaction) const
```

AST · строки 454–457

```
456 Вызывает GetImpl()->SetCurrentTransaction(Transaction)
```

<a id="sym-1262595"></a>

## Verse::FAccessContext::CurrentTaskGroup

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 459 · function

```
VTaskGroup * Verse::FAccessContext::CurrentTaskGroup() const
```

AST · строки 459–462

```
461 Возвращает GetImpl()->CurrentTaskGroup()
```

<a id="sym-1262596"></a>

## Verse::FAccessContext::SetCurrentTaskGroup

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 464 · function

```
void Verse::FAccessContext::SetCurrentTaskGroup(VTaskGroup * TaskGroup) const
```

AST · строки 464–467

```
466 Вызывает GetImpl()->SetCurrentTaskGroup(TaskGroup)
```

<a id="sym-1262597"></a>

## Verse::FAccessContext::NativeFrame

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 469 · function

```
FNativeFrame * Verse::FAccessContext::NativeFrame() const
```

AST · строки 469–472

```
471 Возвращает GetImpl()->NativeFrame()
```

<a id="sym-1262598"></a>

## Verse::FAccessContext::PushNativeFrame

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 477 · function

```
auto Verse::FAccessContext::PushNativeFrame(VFailureContext * FailureContext,VTask * Task,VBatchedRefs * BatchedRefs,VValue & EffectToken,const VNativeProcedure * Callee,const FOp * CallerPC,VFrame * CallerFrame,const TFunctor & F)
```

AST · строки 477–496

```
487 Возвращает GetImpl()->PushNativeFrame( FailureContext, Task, BatchedRefs, EffectToken, Callee, CallerPC, CallerFrame, F)
```

<a id="sym-1262599"></a>

## Verse::FAccessContext::HandleAutoRTFMFailure

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 501 · prototype

```
AUTORTFM_DISABLE FOpResult Verse::FAccessContext::HandleAutoRTFMFailure(AutoRTFM::ETransactionStatus TransactionResult)
```

Комментарий исходника

```
Called when a native call to C++, via AutoRTFM::Close() returns a result
that is not Executing. This function will handle the failure based on the
failure kind.
```

<a id="sym-1262600"></a>

## Verse::FAccessContext::Close

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 511 · function

```
requires (std::is_same_v<FunctorReturnType,void>||std::is_same_v<FunctorReturnType,FOpResult>)AUTORTFM_DISABLE FOpResult Verse::FAccessContext::Close(AUTORTFM_IMPLICIT_ENABLE FunctorType && Functor)
```

AST · строки 511–529

```
513 Объявляет — FOpResult Result{FOpResult::Return};
514 Объявляет — AutoRTFM::ETransactionStatus Status = AutoRTFM::Close([&] { if constexpr (std::is_same_v<FunctorReturnType, FOpResult>) { Result = Functor(); } else { Functor(); } });
524 Если (Status != AutoRTFM::ETransactionStatus::Executing)
526   Возвращает {HandleAutoRTFMFailure(Status)}
528 Возвращает Result
```

<a id="sym-1262601"></a>

## Verse::FAccessContext::Close::__anonca882af50302

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 514 · function

```
Verse::FAccessContext::Close::__anonca882af50302
```

Лямбда AST · строки 514–523

```
514 Захват лямбды — [&]
515 Если (std::is_same_v<FunctorReturnType, FOpResult>)
517   Записывает в Result значение Functor()
519 Иначе
521   Вызывает Functor()
```

<a id="sym-1262602"></a>

## Verse::FAccessContext::CloseIf

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 535 · function

```
AUTORTFM_DISABLE FOpResult Verse::FAccessContext::CloseIf(bool bCondition,AUTORTFM_IMPLICIT_ENABLE FunctorType && Functor)
```

AST · строки 535–544

```
537 Если (bCondition)
539   Возвращает Close(Functor)
542 Вызывает Functor()
543 Возвращает {FOpResult::Return}
```

<a id="sym-1262603"></a>

## Verse::FAccessContext::GetWriteEpoch

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 546 · function

```
uint64 Verse::FAccessContext::GetWriteEpoch()
```

AST · строки 546–549

```
548 Возвращает GetImpl()->CurrentWriteEpoch
```

<a id="sym-1262604"></a>

## Verse::FAccessContext::BumpWriteEpoch

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 551 · function

```
void Verse::FAccessContext::BumpWriteEpoch()
```

AST · строки 551–554

```
553 Операция — GetImpl()->CurrentWriteEpoch++
```

<a id="sym-1262605"></a>

## Verse::FAccessContext::SetCurrentPackage

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 556 · function

```
FPackageScope::FInitializer Verse::FAccessContext::SetCurrentPackage(VPackage * Package)
```

AST · строки 556–559

```
558 Возвращает FPackageScope::FInitializer(GetImpl(), Package)
```

<a id="sym-1262606"></a>

## Verse::FAccessContext::GetCurrentPackage

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 561 · function

```
VPackage * Verse::FAccessContext::GetCurrentPackage()
```

AST · строки 561–564

```
563 Возвращает GetImpl()->GetCurrentPackage()
```

<a id="sym-1262607"></a>

## Verse::FAccessContext::RecordCell

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 566 · function

```
void Verse::FAccessContext::RecordCell(VCell * Cell)
```

AST · строки 566–569

```
568 Вызывает GetImpl()->RecordCell(Cell)
```

<a id="sym-1262608"></a>

## Verse::FAccessContext::PackageForCell

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 571 · function

```
VPackage * Verse::FAccessContext::PackageForCell(VCell * Cell)
```

AST · строки 571–574

```
573 Возвращает GetImpl()->PackageForCell(Cell)
```

<a id="sym-1262609"></a>

## Verse::FAccessContext::PushImport

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 576 · function

```
void Verse::FAccessContext::PushImport(FTopLevelAssetPath Path)
```

AST · строки 576–579

```
578 Возвращает GetImpl()->PushImport(Path)
```

<a id="sym-1262610"></a>

## Verse::FAccessContext::PopImport

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 580 · function

```
FTopLevelAssetPath Verse::FAccessContext::PopImport()
```

AST · строки 580–583

```
582 Возвращает GetImpl()->PopImport()
```

<a id="sym-1262611"></a>

## Verse::FAccessContext::FAccessContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 588 · prototype

```
Verse::FAccessContext::FAccessContext()
```

Явное объявление · строки 588–588

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1262612"></a>

## Verse::FAccessContext::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 589 · prototype

```
FAccessContext & Verse::FAccessContext::operator =(const FAccessContext &)
```

Явное объявление · строки 589–589

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1262613"></a>

## Verse::FAccessContext::FAccessContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 591 · function

```
Verse::FAccessContext::FAccessContext(FContextImpl * Impl,EIsInHandshake IsInHandshake)
```

AST · строки 591–595

```
592 Инициализирует — : FContext(Impl, IsInHandshake)
594 Вызывает CheckAccessInvariants()
```

<a id="sym-1262614"></a>

## Verse::FAccessContext::CheckAccessInvariants

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 596 · function

```
void Verse::FAccessContext::CheckAccessInvariants() const
```

AST · строки 596–599

```
598 Вызывает checkSlow(GetImpl()->HasAccess() || IsInHandshake() == EIsInHandshake::Yes)
```

<a id="sym-1262615"></a>

## Verse::FRunningContextPromise::FRunningContextPromise

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 608 · prototype

```
Verse::FRunningContextPromise::FRunningContextPromise()
```

Явное объявление · строки 608–608

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1262616"></a>

## Verse::FRunningContext::FRunningContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 622 · function

```
Verse::FRunningContext::FRunningContext(const FRunningContext & Other)
```

AST · строки 622–626

```
623 Инициализирует — : FAccessContext(Other)
625 Вызывает CheckRunningInvariants()
```

<a id="sym-1262617"></a>

## Verse::FRunningContext::FRunningContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 628 · function

```
Verse::FRunningContext::FRunningContext(const FRunningContextPromise & Promise)
```

AST · строки 628–632

```
629 Инициализирует — : FAccessContext(FContextImpl::GetCurrentImpl(), EIsInHandshake::No)
631 Вызывает CheckRunningInvariants()
```

<a id="sym-1262618"></a>

## Verse::FRunningContext::FRunningContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 636 · prototype

```
Verse::FRunningContext::FRunningContext(const FAccessContext &)
```

Явное объявление · строки 636–636

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1262619"></a>

## Verse::FRunningContext::FRunningContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 639 · prototype

```
Verse::FRunningContext::FRunningContext(const FAllocationContext &)
```

Явное объявление · строки 639–639

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1262620"></a>

## Verse::FRunningContext::Create

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 644 · function

```
void Verse::FRunningContext::Create(const TFunc & Func)
```

AST · строки 644–649

```
646 Вызывает FIOContext::Create([&Func](FIOContext Context) { Context.AcquireAccess(Func); })
```

<a id="sym-1262621"></a>

## Verse::FRunningContext::Create::__anonca882af50402

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 646 · function

```
Verse::FRunningContext::Create::__anonca882af50402(FIOContext Context)
```

Лямбда AST · строки 646–648

```
646 Захват лямбды — [&Func]
647 Вызывает Context.AcquireAccess(Func)
```

<a id="sym-1262622"></a>

## Verse::FRunningContext::RelinquishAccess

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 652 · function

```
void Verse::FRunningContext::RelinquishAccess(const TFunc & Func) const
```

AST · строки 652–661

```
654 Вызывает CheckInvariants()
655 Вызывает GetImpl()->ExitConservativeStack([this, &Func]() { GetImpl()->RelinquishAccess(); Func(FIOContext(*this)); GetImpl()->AcquireAccess(); })
660 Вызывает CheckInvariants()
```

<a id="sym-1262623"></a>

## Verse::FRunningContext::RelinquishAccess::__anonca882af50502

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 655 · function

```
Verse::FRunningContext::RelinquishAccess::__anonca882af50502()
```

Лямбда AST · строки 655–659

```
655 Захват лямбды — [this, &Func]
656 Вызывает GetImpl()->RelinquishAccess()
657 Вызывает Func(FIOContext(*this))
658 Вызывает GetImpl()->AcquireAccess()
```

<a id="sym-1262624"></a>

## Verse::FRunningContext::RelinquishAccessForManualStackScanning

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 663 · function

```
FIOContext Verse::FRunningContext::RelinquishAccessForManualStackScanning()
```

AST · строки 663–669

```
665 Вызывает checkSlow(UsesManualStackScanning())
666 Вызывает CheckInvariants()
667 Вызывает GetImpl()->RelinquishAccess()
668 Возвращает FIOContext(*this)
```

<a id="sym-1262625"></a>

## Verse::FRunningContext::CheckForHandshake

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 672 · function

```
void Verse::FRunningContext::CheckForHandshake(IfDebuggerOrProfilerCallback Callback) const
```

AST · строки 672–676

```
674 Вызывает CheckInvariants()
675 Вызывает GetImpl()->CheckForHandshake(Callback)
```

<a id="sym-1262626"></a>

## Verse::FRunningContext::CheckForHandshake

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 678 · function

```
void Verse::FRunningContext::CheckForHandshake() const
```

Передаёт управление CheckForHandshake с аргументами [] {}. Сам вызов записан как отдельная инструкция.

AST · строки 678–681

```
680 Вызывает CheckForHandshake([] {})
```

<a id="sym-1262627"></a>

## Verse::FRunningContext::CheckForHandshake::__anonca882af50602

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 680 · function

```
Verse::FRunningContext::CheckForHandshake::__anonca882af50602
```

Лямбда AST · строки 680–680

```
680 Захват лямбды — []
680 Пустое тело функции.
```

<a id="sym-1262628"></a>

## Verse::FRunningContext::RequestRuntimeError

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 684 · function

```
void Verse::FRunningContext::RequestRuntimeError()
```

AST · строки 684–684

```
684 Вызывает GetImpl()->RequestRuntimeError()
```

<a id="sym-1262629"></a>

## Verse::FRunningContext::ClearRuntimeErrorRequest

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 685 · function

```
void Verse::FRunningContext::ClearRuntimeErrorRequest()
```

AST · строки 685–685

```
685 Вызывает GetImpl()->ClearRuntimeErrorRequest()
```

<a id="sym-1262630"></a>

## Verse::FRunningContext::IsRuntimeErrorRequested

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 686 · function

```
bool Verse::FRunningContext::IsRuntimeErrorRequested()
```

AST · строки 686–686

```
686 Возвращает GetImpl()->IsRuntimeErrorRequested()
```

<a id="sym-1262631"></a>

## Verse::FRunningContext::EnterVM

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 689 · function

```
void Verse::FRunningContext::EnterVM(AUTORTFM_IMPLICIT_DISABLE TFunctor F)
```

AST · строки 689–693

```
691 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
692 Вызывает EnterVM_Internal(EEnterVMMode::Auto, ::MoveTemp(F))
```

<a id="sym-1262632"></a>

## Verse::FRunningContext::TransactThenEnterVM

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 697 · function

```
void Verse::FRunningContext::TransactThenEnterVM(AUTORTFM_IMPLICIT_DISABLE TFunctor F)
```

AST · строки 697–702

```
699 Вызывает AutoRTFM::TransactThenOpen([&] { EnterVM_Internal(EEnterVMMode::NewTransaction, F); })
```

<a id="sym-1262633"></a>

## Verse::FRunningContext::TransactThenEnterVM::__anonca882af50702

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 699 · function

```
Verse::FRunningContext::TransactThenEnterVM::__anonca882af50702
```

Лямбда AST · строки 699–701

```
699 Захват лямбды — [&]
700 Вызывает EnterVM_Internal(EEnterVMMode::NewTransaction, F)
```

<a id="sym-1262634"></a>

## Verse::FRunningContext::EnterVM_Internal

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 709 · prototype

```
void Verse::FRunningContext::EnterVM_Internal(EEnterVMMode Mode,TFunctor F)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261816)

Комментарий исходника

```
The entry point that all `C++` calls into Verse should go through
```

<a id="sym-1262635"></a>

## Verse::FRunningContext::FRunningContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 711 · function

```
Verse::FRunningContext::FRunningContext(const FIOContext & Other)
```

AST · строки 711–715

```
712 Инициализирует — : FAccessContext(Other.GetImpl(), EIsInHandshake::No)
714 Вызывает CheckRunningInvariants()
```

<a id="sym-1262636"></a>

## Verse::FRunningContext::FRunningContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 721 · function

```
Verse::FRunningContext::FRunningContext(FContextImpl * Impl,EIsInHandshake IsInHandshake)
```

AST · строки 721–725

```
722 Инициализирует — : FAccessContext(Impl, IsInHandshake)
724 Вызывает CheckRunningInvariants()
```

<a id="sym-1262637"></a>

## Verse::FRunningContext::CheckRunningInvariants

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 727 · function

```
void Verse::FRunningContext::CheckRunningInvariants() const
```

AST · строки 727–730

```
729 Вызывает checkSlow(IsInHandshake() == EIsInHandshake::No)
```

<a id="sym-1262638"></a>

## Verse::FRunningContext::CheckInvariants

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 732 · function

```
void Verse::FRunningContext::CheckInvariants() const
```

AST · строки 732–737

```
734 Вызывает CheckBaseInvariants()
735 Вызывает CheckAccessInvariants()
736 Вызывает CheckRunningInvariants()
```

<a id="sym-1262639"></a>

## Verse::FAllocationContextPromise::FAllocationContextPromise

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 742 · prototype

```
Verse::FAllocationContextPromise::FAllocationContextPromise()
```

Явное объявление · строки 742–742

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1262640"></a>

## Verse::FAllocationContext::FAllocationContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 757 · function

```
Verse::FAllocationContext::FAllocationContext(const FAllocationContext & Other)
```

AST · строки 757–761

```
758 Инициализирует — : FAccessContext(Other)
760 Вызывает CheckAllocationInvariants()
```

<a id="sym-1262641"></a>

## Verse::FAllocationContext::FAllocationContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 762 · function

```
Verse::FAllocationContext::FAllocationContext(const FRunningContext & Other)
```

AST · строки 762–766

```
763 Инициализирует — : FAccessContext(Other)
765 Вызывает CheckAllocationInvariants()
```

<a id="sym-1262642"></a>

## Verse::FAllocationContext::FAllocationContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 768 · function

```
Verse::FAllocationContext::FAllocationContext(const FAllocationContextPromise & Promise)
```

AST · строки 768–772

```
769 Инициализирует — : FAllocationContext(FContextImpl::GetCurrentImpl(), EIsInHandshake::No)
771 Вызывает CheckAllocationInvariants()
```

<a id="sym-1262643"></a>

## Verse::FAllocationContext::FAllocationContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 775 · prototype

```
Verse::FAllocationContext::FAllocationContext(const FAccessContext &)
```

Явное объявление · строки 775–775

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1262644"></a>

## Verse::FAllocationContext::~FAllocationContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 777 · function

```
Verse::FAllocationContext::~FAllocationContext()
```

Передаёт управление CheckInvariants без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 777–780

```
779 Вызывает CheckInvariants()
```

<a id="sym-1262645"></a>

## Verse::FAllocationContext::AllocateFastCell

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 784 · function

```
AUTORTFM_DISABLE std::byte * Verse::FAllocationContext::AllocateFastCell(size_t NumBytes) const
```

AST · строки 784–788

```
786 Вызывает CheckInvariants()
787 Возвращает GetImpl()->AllocateFastCell(NumBytes)
```

<a id="sym-1262646"></a>

## Verse::FAllocationContext::TryAllocateFastCell

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 790 · function

```
AUTORTFM_DISABLE std::byte * Verse::FAllocationContext::TryAllocateFastCell(size_t NumBytes) const
```

AST · строки 790–794

```
792 Вызывает CheckInvariants()
793 Возвращает GetImpl()->TryAllocateFastCell(NumBytes)
```

<a id="sym-1262647"></a>

## Verse::FAllocationContext::AllocateAuxCell

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 796 · function

```
AUTORTFM_DISABLE std::byte * Verse::FAllocationContext::AllocateAuxCell(size_t NumBytes) const
```

AST · строки 796–800

```
798 Вызывает CheckInvariants()
799 Возвращает GetImpl()->AllocateAuxCell(NumBytes)
```

<a id="sym-1262648"></a>

## Verse::FAllocationContext::TryAllocateAuxCell

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 802 · function

```
AUTORTFM_DISABLE std::byte * Verse::FAllocationContext::TryAllocateAuxCell(size_t NumBytes) const
```

AST · строки 802–806

```
804 Вызывает CheckInvariants()
805 Возвращает GetImpl()->TryAllocateAuxCell(NumBytes)
```

<a id="sym-1262649"></a>

## Verse::FAllocationContext::AllocateEmergentType

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 809 · function

```
AUTORTFM_DISABLE std::byte * Verse::FAllocationContext::AllocateEmergentType(size_t NumBytes) const
```

AST · строки 809–813

```
811 Вызывает CheckInvariants()
812 Возвращает FHeap::EmergentSpace->Allocate(NumBytes)
```

<a id="sym-1262650"></a>

## Verse::FAllocationContext::TryAllocate

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 815 · function

```
AUTORTFM_DISABLE std::byte * Verse::FAllocationContext::TryAllocate(FSubspace * Subspace,size_t NumBytes) const
```

AST · строки 815–819

```
817 Вызывает CheckInvariants()
818 Возвращает Subspace->TryAllocate(NumBytes)
```

<a id="sym-1262651"></a>

## Verse::FAllocationContext::TryAllocate

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 820 · function

```
AUTORTFM_DISABLE std::byte * Verse::FAllocationContext::TryAllocate(FSubspace * Subspace,size_t NumBytes,size_t Alignment) const
```

AST · строки 820–824

```
822 Вызывает CheckInvariants()
823 Возвращает Subspace->TryAllocate(NumBytes, Alignment)
```

<a id="sym-1262652"></a>

## Verse::FAllocationContext::Allocate

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 825 · function

```
AUTORTFM_DISABLE std::byte * Verse::FAllocationContext::Allocate(FSubspace * Subspace,size_t NumBytes) const
```

AST · строки 825–829

```
827 Вызывает CheckInvariants()
828 Возвращает Subspace->Allocate(NumBytes)
```

<a id="sym-1262653"></a>

## Verse::FAllocationContext::Allocate

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 830 · function

```
AUTORTFM_DISABLE std::byte * Verse::FAllocationContext::Allocate(FSubspace * Subspace,size_t NumBytes,size_t Alignment) const
```

AST · строки 830–834

```
832 Вызывает CheckInvariants()
833 Возвращает Subspace->Allocate(NumBytes, Alignment)
```

<a id="sym-1262654"></a>

## Verse::FAllocationContext::FAllocationContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 839 · function

```
Verse::FAllocationContext::FAllocationContext(FContextImpl * Impl,EIsInHandshake IsInHandshake)
```

AST · строки 839–843

```
840 Инициализирует — : FAccessContext(Impl, IsInHandshake)
842 Вызывает CheckAllocationInvariants()
```

<a id="sym-1262655"></a>

## Verse::FAllocationContext::CheckAllocationInvariants

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 845 · function

```
void Verse::FAllocationContext::CheckAllocationInvariants() const
```

AST · строки 845–848

```
847 Вызывает checkSlow(IsInHandshake() == EIsInHandshake::No)
```

<a id="sym-1262656"></a>

## Verse::FAllocationContext::CheckInvariants

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 850 · function

```
void Verse::FAllocationContext::CheckInvariants() const
```

AST · строки 850–855

```
852 Вызывает CheckBaseInvariants()
853 Вызывает CheckAccessInvariants()
854 Вызывает CheckAllocationInvariants()
```

<a id="sym-1262657"></a>

## Verse::FHandshakeContext::FHandshakeContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 860 · prototype

```
Verse::FHandshakeContext::FHandshakeContext(const FHandshakeContext & Other)
```

Явное объявление · строки 860–860

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1262658"></a>

## Verse::FHandshakeContext::RequestStop

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 861 · prototype

```
FStopRequest Verse::FHandshakeContext::RequestStop() const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249066)

<a id="sym-1262659"></a>

## Verse::FHandshakeContext::MarkConservativeStack

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 863 · function

```
void Verse::FHandshakeContext::MarkConservativeStack() const
```

AST · строки 863–866

```
865 Вызывает GetImpl()->MarkConservativeStack()
```

<a id="sym-1262660"></a>

## Verse::FHandshakeContext::MarkReferencedCells

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 868 · function

```
void Verse::FHandshakeContext::MarkReferencedCells() const
```

AST · строки 868–871

```
870 Вызывает GetImpl()->MarkReferencedCells()
```

<a id="sym-1262661"></a>

## Verse::FHandshakeContext::FHandshakeContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 875 · function

```
Verse::FHandshakeContext::FHandshakeContext(FContextImpl * Impl)
```

AST · строки 875–878

```
876 Инициализирует — : FAccessContext(Impl, EIsInHandshake::Yes)
877 Пустое тело функции.
```

<a id="sym-1262662"></a>

## Verse::FStopRequest::CancelStop

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 883 · function

```
void Verse::FStopRequest::CancelStop() const
```

AST · строки 883–886

```
885 Вызывает GetImpl()->CancelStop()
```

<a id="sym-1262663"></a>

## Verse::FStopRequest::FStopRequest

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 890 · function

```
Verse::FStopRequest::FStopRequest(FHandshakeContext Context)
```

AST · строки 890–893

```
891 Инициализирует — : FAccessContext(Context)
892 Пустое тело функции.
```

<a id="sym-1262664"></a>

## Verse::FIOContext::FIOContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 896 · function

```
Verse::FIOContext::FIOContext(const FRunningContext & Other)
```

AST · строки 896–900

```
897 Инициализирует — : FContext(Other)
899 Вызывает checkSlow(!GetImpl()->HasAccess())
```

<a id="sym-1262665"></a>

## Verse::FIOContext::AcquireAccess

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 903 · function

```
void Verse::FIOContext::AcquireAccess(const TFunc & Func) const
```

AST · строки 903–911

```
905 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
906 Вызывает GetImpl()->AcquireAccess()
907 Вызывает GetImpl()->EnterConservativeStack([this, &Func]() { Func(FRunningContext(*this)); })
910 Вызывает GetImpl()->RelinquishAccess()
```

<a id="sym-1262666"></a>

## Verse::FIOContext::AcquireAccess::__anonca882af50802

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 907 · function

```
Verse::FIOContext::AcquireAccess::__anonca882af50802()
```

Лямбда AST · строки 907–909

```
907 Захват лямбды — [this, &Func]
908 Вызывает Func(FRunningContext(*this))
```

<a id="sym-1262667"></a>

## Verse::FIOContext::AcquireAccessForManualStackScanning

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 913 · function

```
FRunningContext Verse::FIOContext::AcquireAccessForManualStackScanning()
```

AST · строки 913–918

```
915 Вызывает checkSlow(UsesManualStackScanning())
916 Вызывает GetImpl()->AcquireAccess()
917 Возвращает FRunningContext(*this)
```

<a id="sym-1262668"></a>

## Verse::FContextImpl::PushNativeFrame

Source/Runtime/CoreUObject/Public/VerseVM/VVMContext.h, строка 921 · function

```
auto Verse::FContextImpl::PushNativeFrame(VFailureContext * FailureContext,VTask * Task,VBatchedRefs * BatchedRefs,VValue & EffectToken,const VNativeProcedure * Callee,const FOp * CallerPC,VFrame * CallerFrame,const TFunctor & F)
```

AST с фрагментами · строки 921–947

```
931 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
932 Объявляет — FNativeFrame NativeContext{ .FailureContext = FailureContext, .Task = Task, .BatchedRefs = BatchedRefs, .EffectToken = EffectToken, .Callee = Callee, .CallerPC = CallerPC, .CallerFrame = CallerFrame, .PreviousNativeFrame = _NativeFrame};
941 Объявляет — TGuardValue<FNativeFrame*> NativeFrameGuard(_NativeFrame, &NativeContext);
942 Операция — ON_SCOPE_EXIT { EffectToken = NativeContext.EffectToken; }
946 Возвращает F()
```

<a id="sym-1262669"></a>

## Verse::FNativeFrame::Start

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 106 · prototype

```
void Verse::FNativeFrame::Start(FRunningContext Context) const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249114)

<a id="sym-1262670"></a>

## Verse::FNativeFrame::IsCurrent

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 107 · prototype

```
bool Verse::FNativeFrame::IsCurrent(FAccessContext Context) const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249115)

<a id="sym-1262671"></a>

## Verse::FNativeFrame::CommitIfNoAbort

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 108 · prototype

```
void Verse::FNativeFrame::CommitIfNoAbort(FRunningContext Context) const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249116)

<a id="sym-1262672"></a>

## Verse::FNativeFrame::GetStackDescription

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 110 · prototype

```
void Verse::FNativeFrame::GetStackDescription(FStringBuilderBase & StringBuilder) const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249118)

<a id="sym-1262673"></a>

## Verse::FNativeFrame::RootFailureContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 114 · prototype

```
VFailureContext * Verse::FNativeFrame::RootFailureContext() const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249117)

Комментарий исходника

```
Chases VFailureContext::Parent pointers from FailureContext until
reaching and returning the root VFailureContext.
```

<a id="sym-1262674"></a>

## Verse::FNativeFrame::WalkCallstackFrames

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 127 · prototype

```
AUTORTFM_INFER void Verse::FNativeFrame::WalkCallstackFrames(const FOp * InPC,VFrame * InFrame,VTask * InTask,VFrameCallback FrameCallback,NativeFrameCallback NativeCallback) const
```

Комментарий исходника

```
Walks frames in this order:
- 'this' native frame if its caller is 'Frame' to handle native call's being the starting point
- Loops over VFrame->CallerFrame till we hit a null CallerFrame:
- if we hit the 'root frame' of the current task during this loop, swaps to Yield Task/Frame and continues
- If 'PreviousNativeFrame', recurses at end with CallerFrame and Task

FrameCallback receives (const FOp* PC, VFrame*) where PC is the bytecode op
at which that VFrame is paused: InPC for the topmost frame, the previous
frame's CallerPC walking down the chain, the parent task's YieldPC across
a task-spawn pivot, or the native frame's CallerPC across a native boundary.
```

<a id="sym-1262675"></a>

## Verse::FNativeFrame::WalkTaskFrames

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 130 · function

```
void Verse::FNativeFrame::WalkTaskFrames(VTask * InTask,FrameCallback Callback) const
```

AST · строки 130–136

```
132 Цикл — for (const FNativeFrame* I = this; I && I->Task == InTask; I = I->PreviousNativeFrame)
134   Вызывает Callback(*I)
```

<a id="sym-1262676"></a>

## Verse::FContextImpl::EnterConservativeStack

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 145 · prototype

```
void Verse::FContextImpl::EnterConservativeStack(AUTORTFM_IMPLICIT_DISABLE TFunctionRef<void ()>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262677"></a>

## Verse::FContextImpl::ExitConservativeStack

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 146 · prototype

```
void Verse::FContextImpl::ExitConservativeStack(AUTORTFM_IMPLICIT_DISABLE TFunctionRef<void ()>)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 750](symbols-1250.md#sym-1249103)

<a id="sym-1262678"></a>

## Verse::FContextImpl::InConservativeStack

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 148 · function

```
bool Verse::FContextImpl::InConservativeStack() const
```

AST · строки 148–166

```
150 Если (TopEntryFrame)
152   Если (TopExitFrame)
154     Возвращает reinterpret_cast<void*>(TopEntryFrame) < reinterpret_cast<void*>(TopExitFrame)
156   Иначе
158     Возвращает true
161 Иначе
163   Вызывает check(!TopExitFrame)
164   Возвращает false
```

<a id="sym-1262679"></a>

## Verse::FContextImpl::AcquireAccess

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 168 · function

```
void Verse::FContextImpl::AcquireAccess()
```

AST · строки 168–180

```
174 Вызывает check(!InConservativeStack())
175 Объявляет — TState Expected = 0;
176 Если (!State.compare_exchange_weak(Expected, HasAccessBit, std::memory_order_acquire))
178   Вызывает AcquireAccessSlow()
```

<a id="sym-1262680"></a>

## Verse::FContextImpl::RelinquishAccess

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 182 · function

```
void Verse::FContextImpl::RelinquishAccess()
```

AST · строки 182–190

```
184 Вызывает check(!InConservativeStack())
185 Объявляет — TState Expected = HasAccessBit;
186 Если (!State.compare_exchange_weak(Expected, 0, std::memory_order_release))
188   Вызывает RelinquishAccessSlow()
```

<a id="sym-1262681"></a>

## Verse::FContextImpl::CheckForHandshake

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 193 · function

```
void Verse::FContextImpl::CheckForHandshake(IfDebuggerOrProfilerCallback Callback)
```

AST · строки 193–204

```
195 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
197 Вызывает std::atomic_signal_fence(std::memory_order_seq_cst)
198 Объявляет — uint8 CurrentState = State.load(std::memory_order_relaxed);
199 Если (CurrentState != HasAccessBit)
201   Вызывает CheckForHandshakeSlow()
202   Вызывает Callback()
```

<a id="sym-1262682"></a>

## Verse::FContextImpl::RequestStop

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 206 · prototype

```
void Verse::FContextImpl::RequestStop()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249087)

<a id="sym-1262683"></a>

## Verse::FContextImpl::WaitForStop

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 207 · prototype

```
void Verse::FContextImpl::WaitForStop()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249088)

<a id="sym-1262684"></a>

## Verse::FContextImpl::CancelStop

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 208 · prototype

```
void Verse::FContextImpl::CancelStop()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249089)

<a id="sym-1262685"></a>

## Verse::FContextImpl::RequestRuntimeError

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 210 · prototype

```
void Verse::FContextImpl::RequestRuntimeError()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249090)

<a id="sym-1262686"></a>

## Verse::FContextImpl::ClearRuntimeErrorRequest

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 211 · prototype

```
void Verse::FContextImpl::ClearRuntimeErrorRequest()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249091)

<a id="sym-1262687"></a>

## Verse::FContextImpl::PairHandshake

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 213 · prototype

```
void Verse::FContextImpl::PairHandshake(FContextImpl * TargetContext,TFunctionRef<void (FHandshakeContext)> HandshakeAction)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249092)

<a id="sym-1262688"></a>

## Verse::FContextImpl::SoftHandshake

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 214 · prototype

```
void Verse::FContextImpl::SoftHandshake(TFunctionRef<void (FHandshakeContext)> HandshakeAction)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249094)

<a id="sym-1262689"></a>

## Verse::FContextImpl::HardHandshake

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 215 · prototype

```
void Verse::FContextImpl::HardHandshake(TFunctionRef<void (FHardHandshakeContext)> HandshakeAction)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249097)

<a id="sym-1262690"></a>

## Verse::FContextImpl::StopTheWorld

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 217 · prototype

```
FStoppedWorld Verse::FContextImpl::StopTheWorld()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249096)

<a id="sym-1262691"></a>

## Verse::FContextImpl::IsLive

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 219 · function

```
bool Verse::FContextImpl::IsLive() const
```

Результат определяет оператор != для левого операнда LifecycleState и правого операнда EContextLifecycleState::Free.

AST · строки 219–222

```
221 Возвращает LifecycleState != EContextLifecycleState::Free
```

<a id="sym-1262692"></a>

## Verse::FContextImpl::HasAccess

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 224 · function

```
bool Verse::FContextImpl::HasAccess() const
```

AST · строки 224–227

```
226 Возвращает State.load(std::memory_order_relaxed) & HasAccessBit
```

<a id="sym-1262693"></a>

## Verse::FContextImpl::IsHandshakeRequested

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 228 · function

```
bool Verse::FContextImpl::IsHandshakeRequested() const
```

AST · строки 228–231

```
230 Возвращает State.load(std::memory_order_relaxed) & HandshakeRequestedBit
```

<a id="sym-1262694"></a>

## Verse::FContextImpl::IsStopRequested

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 232 · function

```
bool Verse::FContextImpl::IsStopRequested() const
```

AST · строки 232–235

```
234 Возвращает State.load(std::memory_order_relaxed) & StopRequestedBit
```

<a id="sym-1262695"></a>

## Verse::FContextImpl::HasDebugger

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 236 · function

```
bool Verse::FContextImpl::HasDebugger() const
```

AST · строки 236–239

```
238 Возвращает State.load(std::memory_order_relaxed) & HasDebuggerBit
```

<a id="sym-1262696"></a>

## Verse::FContextImpl::IsRuntimeErrorRequested

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 240 · function

```
bool Verse::FContextImpl::IsRuntimeErrorRequested()
```

AST · строки 240–243

```
242 Возвращает State.load(std::memory_order_relaxed) & RuntimeErrorRequestedBit
```

<a id="sym-1262697"></a>

## Verse::FContextImpl::RunWriteBarrierNonNull

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 245 · function

```
void Verse::FContextImpl::RunWriteBarrierNonNull(const VCell * Cell)
```

AST · строки 245–251

```
247 Если (FHeap::IsMarking())
249   Вызывает MarkStack.MarkNonNull(Cell)
```

<a id="sym-1262698"></a>

## Verse::FContextImpl::RunWriteBarrier

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 253 · function

```
void Verse::FContextImpl::RunWriteBarrier(VCell * Cell)
```

AST · строки 253–259

```
255 Если (Cell)
257   Вызывает RunWriteBarrierNonNull(Cell)
```

<a id="sym-1262699"></a>

## Verse::FContextImpl::RunWriteBarrierNonNullDuringMarking

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 261 · function

```
void Verse::FContextImpl::RunWriteBarrierNonNullDuringMarking(VCell * Cell)
```

AST · строки 261–265

```
263 Вызывает checkSlow(FHeap::IsMarking())
264 Вызывает MarkStack.MarkNonNull(Cell)
```

<a id="sym-1262700"></a>

## Verse::FContextImpl::RunWriteBarrierDuringMarking

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 267 · function

```
void Verse::FContextImpl::RunWriteBarrierDuringMarking(VCell * Cell)
```

AST · строки 267–274

```
269 Вызывает checkSlow(FHeap::IsMarking())
270 Если (Cell)
272   Вызывает MarkStack.MarkNonNull(Cell)
```

<a id="sym-1262701"></a>

## Verse::FContextImpl::RunWeakReadBarrier

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 276 · function

```
VCell * Verse::FContextImpl::RunWeakReadBarrier(VCell * Cell)
```

AST · строки 276–286

```
278 Если (!Cell || FHeap::GetWeakBarrierState() == EWeakBarrierState::Inactive)
280   Возвращает Cell
282 Иначе
284   Возвращает RunWeakReadBarrierNonNullSlow(Cell)
```

<a id="sym-1262702"></a>

## Verse::FContextImpl::RunAuxWriteBarrierNonNull

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 288 · function

```
void Verse::FContextImpl::RunAuxWriteBarrierNonNull(const void * Aux)
```

AST · строки 288–294

```
290 Если (FHeap::IsMarking())
292   Вызывает MarkStack.MarkAuxNonNull(Aux)
```

<a id="sym-1262703"></a>

## Verse::FContextImpl::RunAuxWriteBarrier

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 296 · function

```
void Verse::FContextImpl::RunAuxWriteBarrier(void * Aux)
```

AST · строки 296–302

```
298 Если (Aux)
300   Вызывает RunAuxWriteBarrierNonNull(Aux)
```

<a id="sym-1262704"></a>

## Verse::FContextImpl::RunAuxWriteBarrierNonNullDuringMarking

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 304 · function

```
void Verse::FContextImpl::RunAuxWriteBarrierNonNullDuringMarking(void * Aux)
```

AST · строки 304–308

```
306 Вызывает checkSlow(FHeap::IsMarking())
307 Вызывает MarkStack.MarkAuxNonNull(Aux)
```

<a id="sym-1262705"></a>

## Verse::FContextImpl::RunAuxWriteBarrierDuringMarking

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 310 · function

```
void Verse::FContextImpl::RunAuxWriteBarrierDuringMarking(void * Aux)
```

AST · строки 310–317

```
312 Вызывает checkSlow(FHeap::IsMarking())
313 Если (Aux)
315   Вызывает MarkStack.MarkAuxNonNull(Aux)
```

<a id="sym-1262706"></a>

## Verse::FContextImpl::RunAuxWeakReadBarrier

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 319 · function

```
void * Verse::FContextImpl::RunAuxWeakReadBarrier(void * Aux)
```

AST · строки 319–329

```
321 Если (!Aux || FHeap::GetWeakBarrierState() == EWeakBarrierState::Inactive)
323   Возвращает Aux
325 Иначе
327   Возвращает RunAuxWeakReadBarrierNonNullSlow(Aux)
```

<a id="sym-1262707"></a>

## Verse::FContextImpl::RunWeakReadBarrierUnmarkedWhenActive

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 332 · function

```
T * Verse::FContextImpl::RunWeakReadBarrierUnmarkedWhenActive(T * Cell,MarkFunction && MarkFunc)
```

AST · строки 332–395

```
334 Объявляет — using namespace UE;
336 Объявляет — EWeakBarrierState WeakBarrierState = FHeap::GetWeakBarrierState();
337 Если (WeakBarrierState == EWeakBarrierState::Inactive)
339   Возвращает Cell
342 Если (WeakBarrierState == EWeakBarrierState::CheckMarkedOnRead)
344   Возвращает nullptr
347 Возвращает AutoRTFM::Open([&]() -> T* { if (WeakBarrierState == EWeakBarrierState::MarkOnRead) { MarkFunc(Cell); return Cell; } V_DIE_UNLESS(WeakBarrierState == EWeakBarrierState::AttemptingToTerminate); // means that `AttemptToTerminate()` was called TUniqueLock Lock(FHeap::Mutex); WeakBarrierState = FHeap::GetWeakBarrierState(); /* * We can hit this TOCTOU race on the following conditions: * - The GC is attempting to terminate. We've read the weak barrier state by this point, but haven't yet acquired the lock. * - During the soft handshake with mutator threads, one of them ends up marking items and thus cancels termination. The weak barrier state is now inactive. * - We then acquire the lock and read the barrier state which is inactive. * In this case, we should be safe to return the cell because the GC is inactive and the memory should be safe to read from. */ if (WeakBarrierState == EWeakBarrierState::Inactive) { return Cell; } if (WeakBarrierState == EWeakBarrierState::CheckMarkedOnRead) { // This means that we've since terminated, so the object could have become marked. if (FHeap::IsMarked(Cell)) { return Cell; } else { return nullptr; } } if (WeakBarrierState == EWeakBarrierState::MarkOnRead) { MarkFunc(Cell); return Cell; } V_DIE_UNLESS(WeakBarrierState == EWeakBarrierState::AttemptingToTerminate); FHeap::WeakBarrierState = EWeakBarrierState::MarkOnRead; FHeap::ConditionVariable.NotifyAll(); MarkFunc(Cell); return Cell; })
```

<a id="sym-1262708"></a>

## Verse::FContextImpl::RunWeakReadBarrierUnmarkedWhenActive::__anon17739d270102

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 347 · function

```
T * Verse::FContextImpl::RunWeakReadBarrierUnmarkedWhenActive::__anon17739d270102()
```

Лямбда AST · строки 347–394

```
347 Захват лямбды — [&]
348 Если (WeakBarrierState == EWeakBarrierState::MarkOnRead)
350   Вызывает MarkFunc(Cell)
351   Возвращает Cell
354 Вызывает V_DIE_UNLESS(WeakBarrierState == EWeakBarrierState::AttemptingToTerminate)
355 Объявляет — TUniqueLock Lock(FHeap::Mutex);
356 Записывает в WeakBarrierState значение FHeap::GetWeakBarrierState()
365 Если (WeakBarrierState == EWeakBarrierState::Inactive)
367   Возвращает Cell
370 Если (WeakBarrierState == EWeakBarrierState::CheckMarkedOnRead)
373   Если (FHeap::IsMarked(Cell))
375     Возвращает Cell
377   Иначе
379     Возвращает nullptr
383 Если (WeakBarrierState == EWeakBarrierState::MarkOnRead)
385   Вызывает MarkFunc(Cell)
386   Возвращает Cell
389 Вызывает V_DIE_UNLESS(WeakBarrierState == EWeakBarrierState::AttemptingToTerminate)
390 Записывает в FHeap::WeakBarrierState значение EWeakBarrierState::MarkOnRead
391 Вызывает FHeap::ConditionVariable.NotifyAll()
392 Вызывает MarkFunc(Cell)
393 Возвращает Cell
```

<a id="sym-1262709"></a>

## Verse::FContextImpl::AllocateFastCell

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 397 · function

```
std::byte * Verse::FContextImpl::AllocateFastCell(size_t NumBytes)
```

Возвращает результат AllocateFastCell_Internal с аргументами NumBytes, FastSpaceAllocators, FHeap::FastSpace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–400

```
399 Возвращает AllocateFastCell_Internal(NumBytes, FastSpaceAllocators, FHeap::FastSpace)
```

<a id="sym-1262710"></a>

## Verse::FContextImpl::TryAllocateFastCell

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 402 · function

```
std::byte * Verse::FContextImpl::TryAllocateFastCell(size_t NumBytes)
```

Возвращает результат TryAllocateFastCell_Internal с аргументами NumBytes, FastSpaceAllocators, FHeap::FastSpace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–405

```
404 Возвращает TryAllocateFastCell_Internal(NumBytes, FastSpaceAllocators, FHeap::FastSpace)
```

<a id="sym-1262711"></a>

## Verse::FContextImpl::AllocateAuxCell

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 407 · function

```
std::byte * Verse::FContextImpl::AllocateAuxCell(size_t NumBytes)
```

Возвращает результат AllocateFastCell_Internal с аргументами NumBytes, AuxSpaceAllocators, FHeap::AuxSpace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает AllocateFastCell_Internal(NumBytes, AuxSpaceAllocators, FHeap::AuxSpace)
```

<a id="sym-1262712"></a>

## Verse::FContextImpl::TryAllocateAuxCell

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 412 · function

```
std::byte * Verse::FContextImpl::TryAllocateAuxCell(size_t NumBytes)
```

Возвращает результат TryAllocateFastCell_Internal с аргументами NumBytes, AuxSpaceAllocators, FHeap::AuxSpace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–415

```
414 Возвращает TryAllocateFastCell_Internal(NumBytes, AuxSpaceAllocators, FHeap::AuxSpace)
```

<a id="sym-1262713"></a>

## Verse::FContextImpl::StopAllocators

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 417 · prototype

```
void Verse::FContextImpl::StopAllocators()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249098)

<a id="sym-1262714"></a>

## Verse::FContextImpl::EnableManualStackScanning

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 420 · function

```
void Verse::FContextImpl::EnableManualStackScanning()
```

Выполняет присваивание bUsesManualStackScanning из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 420–423

```
422 Записывает в bUsesManualStackScanning значение true
```

<a id="sym-1262715"></a>

## Verse::FContextImpl::UsesManualStackScanning

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 425 · function

```
bool Verse::FContextImpl::UsesManualStackScanning() const
```

AST · строки 425–428

```
427 Возвращает bUsesManualStackScanning
```

<a id="sym-1262716"></a>

## Verse::FContextImpl::ManualStackScanRequested

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 430 · function

```
bool Verse::FContextImpl::ManualStackScanRequested() const
```

AST · строки 430–433

```
432 Возвращает bManualStackScanRequested
```

<a id="sym-1262717"></a>

## Verse::FContextImpl::IsInManuallyEmptyStack

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 435 · function

```
bool Verse::FContextImpl::IsInManuallyEmptyStack() const
```

AST · строки 435–438

```
437 Возвращает bIsInManuallyEmptyStack
```

<a id="sym-1262718"></a>

## Verse::FContextImpl::SetIsInManuallyEmptyStack

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 440 · prototype

```
void Verse::FContextImpl::SetIsInManuallyEmptyStack(bool bInIsInManuallyEmptyStack)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249084)

<a id="sym-1262719"></a>

## Verse::FContextImpl::MarkConservativeStack

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 442 · prototype

```
void Verse::FContextImpl::MarkConservativeStack()
```

Реализация для этой записи пока не установлена.

<a id="sym-1262720"></a>

## Verse::FContextImpl::MarkReferencedCells

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 444 · prototype

```
void Verse::FContextImpl::MarkReferencedCells()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249100)

<a id="sym-1262721"></a>

## Verse::FContextImpl::ClearManualStackScanRequest

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 446 · prototype

```
void Verse::FContextImpl::ClearManualStackScanRequest()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249085)

<a id="sym-1262722"></a>

## Verse::FContextImpl::GetHeapRole

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 450 · function

```
EContextHeapRole Verse::FContextImpl::GetHeapRole() const
```

AST · строки 450–453

```
452 Возвращает HeapRole
```

<a id="sym-1262723"></a>

## Verse::FContextImpl::CurrentTransaction

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 455 · function

```
FTransaction * Verse::FContextImpl::CurrentTransaction() const
```

AST · строки 455–458

```
457 Возвращает _CurrentTransaction
```

<a id="sym-1262724"></a>

## Verse::FContextImpl::SetCurrentTransaction

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 460 · function

```
void Verse::FContextImpl::SetCurrentTransaction(FTransaction * Transaction)
```

Выполняет присваивание _CurrentTransaction из Transaction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 460–463

```
462 Записывает в _CurrentTransaction значение Transaction
```

<a id="sym-1262725"></a>

## Verse::FContextImpl::CurrentTaskGroup

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 465 · function

```
VTaskGroup * Verse::FContextImpl::CurrentTaskGroup() const
```

AST · строки 465–468

```
467 Возвращает _CurrentTaskGroup
```

<a id="sym-1262726"></a>

## Verse::FContextImpl::SetCurrentTaskGroup

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 470 · function

```
void Verse::FContextImpl::SetCurrentTaskGroup(VTaskGroup * TaskGroup)
```

Выполняет присваивание _CurrentTaskGroup из TaskGroup. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 470–473

```
472 Записывает в _CurrentTaskGroup значение TaskGroup
```

<a id="sym-1262727"></a>

## Verse::FContextImpl::NativeFrame

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 475 · function

```
FNativeFrame * Verse::FContextImpl::NativeFrame() const
```

AST · строки 475–478

```
477 Возвращает _NativeFrame
```

<a id="sym-1262728"></a>

## Verse::FContextImpl::PushNativeFrame

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 483 · prototype

```
auto Verse::FContextImpl::PushNativeFrame(VFailureContext * FailureContext,VTask * Task,VBatchedRefs * BatchedRefs,VValue & EffectToken,const VNativeProcedure * Callee,const FOp * CallerPC,VFrame * CallerFrame,const TFunctor &)
```

[Разбор связанной реализации](symbols-1263.md#sym-1262668)

Комментарий исходника

```
Run the functor in the same transaction with the given native context stashed in this context
TFunctor is ()->void
```

<a id="sym-1262729"></a>

## Verse::FContextImpl::StartComputationWatchdog

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 493 · prototype

```
void Verse::FContextImpl::StartComputationWatchdog()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249119)

<a id="sym-1262730"></a>

## Verse::FContextImpl::AddOverheadTime

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 494 · prototype

```
void Verse::FContextImpl::AddOverheadTime(double Duration)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249123)

<a id="sym-1262731"></a>

## Verse::FContextImpl::PauseComputationWatchdog

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 495 · function

```
void Verse::FContextImpl::PauseComputationWatchdog()
```

Передаёт управление bVerseIsRunning.store с аргументами false, std::memory_order_seq_cst. Сам вызов записан как отдельная инструкция.

AST · строки 495–495

```
495 Вызывает bVerseIsRunning.store(false, std::memory_order_seq_cst)
```

<a id="sym-1262732"></a>

## Verse::FContextImpl::ResumeComputationWatchdog

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 496 · prototype

```
void Verse::FContextImpl::ResumeComputationWatchdog()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249124)

<a id="sym-1262733"></a>

## Verse::FContextImpl::StopComputationWatchdog

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 497 · prototype

```
void Verse::FContextImpl::StopComputationWatchdog()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249125)

<a id="sym-1262734"></a>

## Verse::FContextImpl::AttachedDebugger

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 498 · prototype

```
void Verse::FContextImpl::AttachedDebugger()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249110)

<a id="sym-1262735"></a>

## Verse::FContextImpl::DetachedDebugger

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 499 · prototype

```
void Verse::FContextImpl::DetachedDebugger()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249112)

<a id="sym-1262736"></a>

## Verse::FContextImpl::SetCurrentPackage

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 501 · prototype

```
AUTORTFM_DISABLE VPackage * Verse::FContextImpl::SetCurrentPackage(VPackage * Package)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262737"></a>

## Verse::FContextImpl::GetCurrentPackage

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 502 · function

```
VPackage * Verse::FContextImpl::GetCurrentPackage()
```

AST · строки 502–509

```
504 Ветка препроцессора — #if WITH_EDITORONLY_DATA
505   Возвращает CurrentPackage
506   Ветка препроцессора — #else
507     Возвращает nullptr
```

<a id="sym-1262738"></a>

## Verse::FContextImpl::RecordCell

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 510 · prototype

```
void Verse::FContextImpl::RecordCell(VCell * Cell)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249127)

<a id="sym-1262739"></a>

## Verse::FContextImpl::PackageForCell

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 511 · prototype

```
VPackage * Verse::FContextImpl::PackageForCell(VCell * Cell)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249128)

<a id="sym-1262740"></a>

## Verse::FContextImpl::PushImport

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 513 · function

```
void Verse::FContextImpl::PushImport(FTopLevelAssetPath Path)
```

AST · строки 513–519

```
515 Ветка препроцессора — #if WITH_EDITORONLY_DATA
516   Вызывает V_DIE_UNLESS(ImportQueue.IsNull() && !Path.IsNull())
517   Записывает в ImportQueue значение Path
```

<a id="sym-1262741"></a>

## Verse::FContextImpl::PopImport

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 521 · function

```
FTopLevelAssetPath Verse::FContextImpl::PopImport()
```

AST · строки 521–531

```
523 Ветка препроцессора — #if WITH_EDITORONLY_DATA
524   Вызывает V_DIE_UNLESS(ImportQueue.IsValid())
525   Объявляет — FTopLevelAssetPath Result = ImportQueue;
526   Вызывает ImportQueue.Reset()
527   Возвращает Result
528   Ветка препроцессора — #else
529     Вызывает VERSE_UNREACHABLE()
```

<a id="sym-1262742"></a>

## Verse::FContextImpl::AllocateFastCell_Internal

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 546 · function

```
std::byte * Verse::FContextImpl::AllocateFastCell_Internal(size_t NumBytes,FastAllocatorArray & Allocators,FSubspace * Subspace)
```

AST · строки 546–572

```
561 Объявляет — size_t Index = (NumBytes + VERSE_HEAP_MIN_ALIGN - 1) >> VERSE_HEAP_MIN_ALIGN_SHIFT;
562 Объявляет — std::byte* Result;
563 Если (Index >= Allocators.size())
565   Записывает в Result значение Subspace->Allocate(NumBytes)
567 Иначе
569   Записывает в Result значение Allocators[Index].Allocate()
571 Возвращает Result
```

<a id="sym-1262743"></a>

## Verse::FContextImpl::TryAllocateFastCell_Internal

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 574 · function

```
std::byte * Verse::FContextImpl::TryAllocateFastCell_Internal(size_t NumBytes,FastAllocatorArray & Allocators,FSubspace * Subspace)
```

AST · строки 574–587

```
576 Объявляет — size_t Index = (NumBytes + VERSE_HEAP_MIN_ALIGN - 1) >> VERSE_HEAP_MIN_ALIGN_SHIFT;
577 Объявляет — std::byte* Result;
578 Если (Index >= Allocators.size())
580   Записывает в Result значение Subspace->TryAllocate(NumBytes)
582 Иначе
584   Записывает в Result значение Allocators[Index].TryAllocate()
586 Возвращает Result
```

<a id="sym-1262744"></a>

## Verse::FContextImpl::ClaimOrAllocateContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 589 · prototype

```
FContextImpl * Verse::FContextImpl::ClaimOrAllocateContext(EContextHeapRole)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249075)

<a id="sym-1262745"></a>

## Verse::FContextImpl::ReleaseContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 590 · prototype

```
void Verse::FContextImpl::ReleaseContext()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249077)

<a id="sym-1262746"></a>

## Verse::FContextImpl::FreeContextDueToThreadDeath

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 591 · prototype

```
void Verse::FContextImpl::FreeContextDueToThreadDeath()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249078)

<a id="sym-1262747"></a>

## Verse::FContextImpl::ValidateUnclaimedContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 593 · prototype

```
void Verse::FContextImpl::ValidateUnclaimedContext()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249073)

<a id="sym-1262748"></a>

## Verse::FContextImpl::ValidateContextHasEmptyStack

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 594 · prototype

```
void Verse::FContextImpl::ValidateContextHasEmptyStack()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249074)

<a id="sym-1262749"></a>

## Verse::FContextImpl::FContextImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 596 · prototype

```
Verse::FContextImpl::FContextImpl()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249070)

<a id="sym-1262750"></a>

## Verse::FContextImpl::~FContextImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 597 · prototype

```
Verse::FContextImpl::~FContextImpl()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249072)

<a id="sym-1262751"></a>

## Verse::FContextImpl::GetCurrentImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 599 · prototype

```
FContextImpl * Verse::FContextImpl::GetCurrentImpl()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249067)

<a id="sym-1262752"></a>

## Verse::FContextImpl::AcquireAccessSlow

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 601 · prototype

```
void Verse::FContextImpl::AcquireAccessSlow()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249101)

<a id="sym-1262753"></a>

## Verse::FContextImpl::RelinquishAccessSlow

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 602 · prototype

```
void Verse::FContextImpl::RelinquishAccessSlow()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249102)

<a id="sym-1262754"></a>

## Verse::FContextImpl::CheckForHandshakeSlow

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 603 · prototype

```
void Verse::FContextImpl::CheckForHandshakeSlow()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249103)

<a id="sym-1262755"></a>

## Verse::FContextImpl::RunWeakReadBarrierNonNullSlow

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 605 · prototype

```
VCell * Verse::FContextImpl::RunWeakReadBarrierNonNullSlow(VCell * Cell)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249105)

<a id="sym-1262756"></a>

## Verse::FContextImpl::RunAuxWeakReadBarrierNonNullSlow

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 606 · prototype

```
void * Verse::FContextImpl::RunAuxWeakReadBarrierNonNullSlow(void * Aux)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249107)

<a id="sym-1262757"></a>

## Verse::FContextImpl::RequestHandshake

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 608 · prototype

```
void Verse::FContextImpl::RequestHandshake(TUniqueFunction<void (FHandshakeContext)> && HandshakeAction)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249079)

<a id="sym-1262758"></a>

## Verse::FContextImpl::AttemptHandshakeAcknowledgement

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 609 · prototype

```
bool Verse::FContextImpl::AttemptHandshakeAcknowledgement()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249080)

<a id="sym-1262759"></a>

## Verse::FContextImpl::WaitForHandshakeAcknowledgement

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 610 · prototype

```
void Verse::FContextImpl::WaitForHandshakeAcknowledgement()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249081)

<a id="sym-1262760"></a>

## Verse::FContextImpl::AcknowledgeHandshakeRequest

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 611 · prototype

```
void Verse::FContextImpl::AcknowledgeHandshakeRequest()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249082)

<a id="sym-1262761"></a>

## Verse::FContextImpl::AcknowledgeHandshakeRequestWhileHoldingLock

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 612 · prototype

```
void Verse::FContextImpl::AcknowledgeHandshakeRequestWhileHoldingLock()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249083)

<a id="sym-1262762"></a>

## Verse::FContextImpl::ClearManualStackScanRequestWhileHoldingLock

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 614 · prototype

```
void Verse::FContextImpl::ClearManualStackScanRequestWhileHoldingLock()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249086)

<a id="sym-1262763"></a>

## Verse::FContextImpl::AttachedOrDetachedDebuggerOrProfilerImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMContextImpl.h, строка 617 · prototype

```
void Verse::FContextImpl::AttachedOrDetachedDebuggerOrProfilerImpl(Function F)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249109)

<a id="sym-1262764"></a>

## Verse::VCppClassInfo::IsA

Source/Runtime/CoreUObject/Public/VerseVM/VVMCppClassInfo.h, строка 203 · function

```
bool Verse::VCppClassInfo::IsA(const VCppClassInfo * Other) const
```

AST · строки 203–213

```
205 Цикл — for (const VCppClassInfo* Current = this; Current; Current = Current->SuperClass)
207   Если (Current == Other)
209     Возвращает true
212 Возвращает false
```

<a id="sym-1262765"></a>

## Verse::VCppClassInfo::VisitReferences

Source/Runtime/CoreUObject/Public/VerseVM/VVMCppClassInfo.h, строка 215 · function

```
V_FORCEINLINE void Verse::VCppClassInfo::VisitReferences(VCell * This,FMarkStackVisitor & Visitor)
```

Передаёт управление MarkReferencesImpl с аргументами This, Visitor. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает MarkReferencesImpl(This, Visitor)
```

<a id="sym-1262766"></a>

## Verse::VCppClassInfo::VisitReferences

Source/Runtime/CoreUObject/Public/VerseVM/VVMCppClassInfo.h, строка 220 · function

```
V_FORCEINLINE void Verse::VCppClassInfo::VisitReferences(VCell * This,FAbstractVisitor & Visitor)
```

Передаёт управление VisitReferencesImpl с аргументами This, Visitor. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает VisitReferencesImpl(This, Visitor)
```

<a id="sym-1262767"></a>

## Verse::VCppClassInfo::DebugName

Source/Runtime/CoreUObject/Public/VerseVM/VVMCppClassInfo.h, строка 225 · prototype

```
FString Verse::VCppClassInfo::DebugName() const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249130)

<a id="sym-1262768"></a>

## Verse::VCppClassInfoRegister::VCppClassInfoRegister

Source/Runtime/CoreUObject/Public/VerseVM/VVMCppClassInfo.h, строка 233 · prototype

```
Verse::VCppClassInfoRegister::VCppClassInfoRegister(VCppClassInfo * InCppClassInfo)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249132)

<a id="sym-1262769"></a>

## Verse::VCppClassInfoRegister::~VCppClassInfoRegister

Source/Runtime/CoreUObject/Public/VerseVM/VVMCppClassInfo.h, строка 234 · prototype

```
Verse::VCppClassInfoRegister::~VCppClassInfoRegister()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249133)

<a id="sym-1262770"></a>

## Verse::VCppClassInfoRegistry::GetCppClassInfo

Source/Runtime/CoreUObject/Public/VerseVM/VVMCppClassInfo.h, строка 239 · prototype

```
VCppClassInfo * Verse::VCppClassInfoRegistry::GetCppClassInfo(FStringView Name)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249134)

<a id="sym-1262771"></a>

## Verse::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMCppClassInfo.h, строка 244 · prototype

```
void Verse::Visit(VisitorType & Visitor,ValueType & Value)
```

Явное объявление · строки 244–244

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1262772"></a>

## Verse::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMCppClassInfo.h, строка 247 · function

```
void Verse::Visit(VisitorType & Visitor,TPair<KeyType,ValueType> & Value)
```

AST · строки 247–251

```
249 Вызывает Visitor.Visit(Value.Key, TEXT("Key"))
250 Вызывает Visitor.Visit(Value.Value, TEXT("Value"))
```

<a id="sym-1262773"></a>

## Verse::FCreateFieldCacheCase::operator bool

Source/Runtime/CoreUObject/Public/VerseVM/VVMCreateFieldInlineCache.h, строка 27 · function

```
Verse::FCreateFieldCacheCase::operator bool()
```

Результат определяет оператор != для левого операнда Kind и правого операнда EKind::Invalid.

Границы Ctags · строки 27–27

```
27 Возвращает Kind != EKind::Invalid
```

<a id="sym-1262774"></a>

## Verse::CAttributeValue::CAttributeValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMCustomAttributeHandler.h, строка 24 · function

```
Verse::CAttributeValue::CAttributeValue(EAttributeValueType InType)
```

AST · строки 24–27

```
25 Инициализирует — : Type(InType)
26 Пустое тело функции.
```

<a id="sym-1262775"></a>

## Verse::CAttributeLogicValue::CAttributeLogicValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMCustomAttributeHandler.h, строка 35 · function

```
Verse::CAttributeLogicValue::CAttributeLogicValue(bool InValue)
```

AST · строки 35–39

```
36 Инициализирует — : CAttributeValue(EAttributeValueType::Logic) , Value(InValue)
38 Пустое тело функции.
```

<a id="sym-1262776"></a>

## Verse::CAttributeIntValue::CAttributeIntValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMCustomAttributeHandler.h, строка 47 · function

```
Verse::CAttributeIntValue::CAttributeIntValue(int64 InValue)
```

AST · строки 47–51

```
48 Инициализирует — : CAttributeValue(EAttributeValueType::Int) , Value(InValue)
50 Пустое тело функции.
```

<a id="sym-1262777"></a>

## Verse::CAttributeFloatValue::CAttributeFloatValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMCustomAttributeHandler.h, строка 59 · function

```
Verse::CAttributeFloatValue::CAttributeFloatValue(double InValue)
```

AST · строки 59–63

```
60 Инициализирует — : CAttributeValue(EAttributeValueType::Float) , Value(InValue)
62 Пустое тело функции.
```

<a id="sym-1262778"></a>

## Verse::CAttributeTypeValue::CAttributeTypeValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMCustomAttributeHandler.h, строка 71 · function

```
Verse::CAttributeTypeValue::CAttributeTypeValue()
```

AST · строки 71–74

```
72 Инициализирует — : CAttributeValue(EAttributeValueType::Type)
73 Пустое тело функции.
```

<a id="sym-1262779"></a>

## Verse::CAttributeClassValue::CAttributeClassValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMCustomAttributeHandler.h, строка 86 · function

```
Verse::CAttributeClassValue::CAttributeClassValue()
```

AST · строки 86–89

```
87 Инициализирует — : CAttributeValue(EAttributeValueType::Class)
88 Пустое тело функции.
```

<a id="sym-1262780"></a>

## Verse::CAttributeArrayValue::CAttributeArrayValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMCustomAttributeHandler.h, строка 98 · function

```
Verse::CAttributeArrayValue::CAttributeArrayValue()
```

AST · строки 98–101

```
99 Инициализирует — : CAttributeValue(EAttributeValueType::Array)
100 Пустое тело функции.
```

<a id="sym-1262781"></a>

## Verse::CAttributeStringValue::CAttributeStringValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMCustomAttributeHandler.h, строка 109 · function

```
Verse::CAttributeStringValue::CAttributeStringValue(FString InValue)
```

AST · строки 109–113

```
110 Инициализирует — : CAttributeValue(EAttributeValueType::String) , Value(InValue)
112 Пустое тело функции.
```

<a id="sym-1262782"></a>

## Verse::FClassDefinition::FClassDefinition

Source/Runtime/CoreUObject/Public/VerseVM/VVMCustomAttributeHandler.h, строка 123 · function

```
Verse::FClassDefinition::FClassDefinition(UStruct * InClass)
```

AST · строки 123–126

```
124 Инициализирует — : UeClass(InClass)
125 Пустое тело функции.
```

<a id="sym-1262783"></a>

## Verse::FDataDefinition::FDataDefinition

Source/Runtime/CoreUObject/Public/VerseVM/VVMCustomAttributeHandler.h, строка 143 · function

```
Verse::FDataDefinition::FDataDefinition(FProperty * InProperty,EKind InKind,bool bInIsAccessibleFromEngineGameplay,bool bInHasNativeRepresentation)
```

AST · строки 143–149

```
144 Инициализирует — : UeProperty(InProperty) , Kind(InKind) , bIsAccessibleFromEngineGameplay(bInIsAccessibleFromEngineGameplay) , bHasNativeRepresentation(bInHasNativeRepresentation)
148 Пустое тело функции.
```

<a id="sym-1262784"></a>

## Verse::FFunctionDefinition::FFunctionDefinition

Source/Runtime/CoreUObject/Public/VerseVM/VVMCustomAttributeHandler.h, строка 165 · function

```
Verse::FFunctionDefinition::FFunctionDefinition(UFunction * InFunction)
```

AST · строки 165–168

```
166 Инициализирует — : UeFunction(InFunction)
167 Пустое тело функции.
```

<a id="sym-1262785"></a>

## Verse::FEnumDefinition::FEnumDefinition

Source/Runtime/CoreUObject/Public/VerseVM/VVMCustomAttributeHandler.h, строка 178 · function

```
Verse::FEnumDefinition::FEnumDefinition(UEnum * InEnum)
```

AST · строки 178–181

```
179 Инициализирует — : UeEnum(InEnum)
180 Пустое тело функции.
```

<a id="sym-1262786"></a>

## Verse::ICustomAttributeHandler::~ICustomAttributeHandler

Source/Runtime/CoreUObject/Public/VerseVM/VVMCustomAttributeHandler.h, строка 206 · prototype

```
Verse::ICustomAttributeHandler::~ICustomAttributeHandler()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249135)

<a id="sym-1262787"></a>

## Verse::ICustomAttributeHandler::FindHandlerForAttribute

Source/Runtime/CoreUObject/Public/VerseVM/VVMCustomAttributeHandler.h, строка 209 · prototype

```
ICustomAttributeHandler * Verse::ICustomAttributeHandler::FindHandlerForAttribute(const FName AttributeName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249136)

Комментарий исходника

```
Static helper to search for a handler registered for a given custom attribute name
```

<a id="sym-1262788"></a>

## Verse::ICustomAttributeHandler::ProcessAttribute

Source/Runtime/CoreUObject/Public/VerseVM/VVMCustomAttributeHandler.h, строка 215 · prototype

```
bool Verse::ICustomAttributeHandler::ProcessAttribute(const CAttributeValue & Payload,const FClassDefinition & Definition,TArray<FString> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249137)

Комментарий исходника

```
Handlers to be implemented by each custom attribute, for each type that custom attributes can be applied to.  Returns false if
we were unable to process for the specified name, and implies the linker task will retry again until it succeeds.
```

<a id="sym-1262789"></a>

## Verse::ICustomAttributeHandler::ProcessAttribute

Source/Runtime/CoreUObject/Public/VerseVM/VVMCustomAttributeHandler.h, строка 216 · prototype

```
bool Verse::ICustomAttributeHandler::ProcessAttribute(const CAttributeValue & Payload,const FDataDefinition & Definition,TArray<FString> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249138)

<a id="sym-1262790"></a>

## Verse::ICustomAttributeHandler::ProcessAttribute

Source/Runtime/CoreUObject/Public/VerseVM/VVMCustomAttributeHandler.h, строка 217 · prototype

```
bool Verse::ICustomAttributeHandler::ProcessAttribute(const CAttributeValue & Payload,const FFunctionDefinition & Definition,TArray<FString> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249139)

<a id="sym-1262791"></a>

## Verse::ICustomAttributeHandler::ProcessAttribute

Source/Runtime/CoreUObject/Public/VerseVM/VVMCustomAttributeHandler.h, строка 218 · prototype

```
bool Verse::ICustomAttributeHandler::ProcessAttribute(const CAttributeValue & Payload,const FEnumDefinition & Definition,TArray<FString> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249140)

<a id="sym-1262792"></a>

## Verse::FDebugger::~FDebugger

Source/Runtime/CoreUObject/Public/VerseVM/VVMDebugger.h, строка 22 · prototype

```
Verse::FDebugger::~FDebugger()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1262793"></a>

## Verse::FDebugger::Notify

Source/Runtime/CoreUObject/Public/VerseVM/VVMDebugger.h, строка 23 · prototype

```
void Verse::FDebugger::Notify(FRunningContext,const FOp &,VFrame &,VTask &)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262794"></a>

## Verse::FDebugger::AddLocation

Source/Runtime/CoreUObject/Public/VerseVM/VVMDebugger.h, строка 24 · prototype

```
void Verse::FDebugger::AddLocation(FAllocationContext,VUniqueString & FilePath,const FLocation &)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262795"></a>

## Verse::FDebugger::AddTask

Source/Runtime/CoreUObject/Public/VerseVM/VVMDebugger.h, строка 25 · prototype

```
void Verse::FDebugger::AddTask(FAccessContext,VTask &)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262796"></a>

## Verse::FDebugger::HasConnectedClient

Source/Runtime/CoreUObject/Public/VerseVM/VVMDebugger.h, строка 26 · prototype

```
bool Verse::FDebugger::HasConnectedClient()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262797"></a>

## Verse::GetDebugger

Source/Runtime/CoreUObject/Public/VerseVM/VVMDebugger.h, строка 29 · prototype

```
FDebugger * Verse::GetDebugger()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249141)

<a id="sym-1262798"></a>

## Verse::SetDebugger

Source/Runtime/CoreUObject/Public/VerseVM/VVMDebugger.h, строка 31 · prototype

```
void Verse::SetDebugger(FDebugger *)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249142)

<a id="sym-1262799"></a>

## Verse::Debugger::FFrame::FFrame

Source/Runtime/CoreUObject/Public/VerseVM/VVMDebugger.h, строка 39 · function

```
Verse::Debugger::FFrame::FFrame(FAccessContext Context,VUniqueString & Name)
```

AST · строки 39–42

```
40 Инициализирует — : Name{Context, &Name}
41 Пустое тело функции.
```

<a id="sym-1262800"></a>

## Verse::Debugger::FFrame::FFrame

Source/Runtime/CoreUObject/Public/VerseVM/VVMDebugger.h, строка 44 · function

```
Verse::Debugger::FFrame::FFrame(FAccessContext Context,VUniqueString & Name,VUniqueString & FilePath,FRegisters Registers)
```

AST · строки 44–49

```
45 Инициализирует — : Name{Context, &Name} , FilePath{Context, &FilePath} , Registers{::MoveTemp(Registers)}
48 Пустое тело функции.
```

<a id="sym-1262801"></a>

## Verse::Debugger::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMDebugger.h, строка 52 · function

```
void Verse::Debugger::Visit(TVisitor & Visitor,FFrame & Value)
```

AST · строки 52–57

```
54 Вызывает Visitor.Visit(Value.Name, TEXT("Name"))
55 Вызывает Visitor.Visit(Value.FilePath, TEXT("FilePath"))
56 Вызывает Visitor.Visit(Value.Registers, TEXT("Registers"))
```

<a id="sym-1262802"></a>

## Verse::Debugger::ForEachStackFrame

Source/Runtime/CoreUObject/Public/VerseVM/VVMDebugger.h, строка 64 · prototype

```
AUTORTFM_DISABLE void Verse::Debugger::ForEachStackFrame(FRunningContext,const FOp *,VFrame *,VTask *,const FNativeFrame *,AUTORTFM_IMPLICIT_DISABLE TFunctionRef<void (const FLocation *,FFrame)>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262803"></a>

## Verse::FDebuggerVisitor::UE_NONCOPYABLE

Source/Runtime/CoreUObject/Public/VerseVM/VVMDebuggerVisitor.h, строка 17 · prototype

```
Verse::FDebuggerVisitor::UE_NONCOPYABLE(FDebuggerVisitor)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1262804"></a>

## Verse::FDebuggerVisitor::~FDebuggerVisitor

Source/Runtime/CoreUObject/Public/VerseVM/VVMDebuggerVisitor.h, строка 19 · prototype

```
Verse::FDebuggerVisitor::~FDebuggerVisitor()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1262805"></a>

## Verse::FDebuggerVisitor::VisitArray

Source/Runtime/CoreUObject/Public/VerseVM/VVMDebuggerVisitor.h, строка 21 · prototype

```
void Verse::FDebuggerVisitor::VisitArray(TFunctionRef<void ()> VisitElements)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262806"></a>

## Verse::FDebuggerVisitor::VisitMap

Source/Runtime/CoreUObject/Public/VerseVM/VVMDebuggerVisitor.h, строка 23 · prototype

```
void Verse::FDebuggerVisitor::VisitMap(TFunctionRef<void ()> VisitElements)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262807"></a>

## Verse::FDebuggerVisitor::VisitOption

Source/Runtime/CoreUObject/Public/VerseVM/VVMDebuggerVisitor.h, строка 25 · prototype

```
void Verse::FDebuggerVisitor::VisitOption(TFunctionRef<void ()> VisitElement)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262808"></a>

## Verse::FDebuggerVisitor::VisitObject

Source/Runtime/CoreUObject/Public/VerseVM/VVMDebuggerVisitor.h, строка 27 · prototype

```
void Verse::FDebuggerVisitor::VisitObject(TFunctionRef<void ()> VisitFields)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262809"></a>

## Verse::FDebuggerVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMDebuggerVisitor.h, строка 29 · prototype

```
void Verse::FDebuggerVisitor::Visit(VValue Value,FUtf8StringView ElementName)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262810"></a>

## Verse::FDebuggerVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMDebuggerVisitor.h, строка 31 · prototype

```
void Verse::FDebuggerVisitor::Visit(const FOpResult & Value,FUtf8StringView ElementName)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262811"></a>

## Verse::FDebuggerVisitor::FDebuggerVisitor

Source/Runtime/CoreUObject/Public/VerseVM/VVMDebuggerVisitor.h, строка 34 · prototype

```
Verse::FDebuggerVisitor::FDebuggerVisitor()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1262812"></a>

## Verse::FDuplicationContext::WriteCellReference

Source/Runtime/CoreUObject/Public/VerseVM/VVMDuplication.h, строка 23 · prototype

```
void Verse::FDuplicationContext::WriteCellReference(VCell * Cell)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249147)

Комментарий исходника

```
Record a VCell's presence and dependency information in the old object graph.
```

<a id="sym-1262813"></a>

## Verse::FDuplicationContext::WriteUnserializedCells

Source/Runtime/CoreUObject/Public/VerseVM/VVMDuplication.h, строка 25 · prototype

```
void Verse::FDuplicationContext::WriteUnserializedCells(FAllocationContext Context,FArchive & Writer)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249148)

Комментарий исходника

```
Write out the contents of discovered VCells. May discover more UObject references.
```

<a id="sym-1262814"></a>

## Verse::FDuplicationContext::CreateSerializedCells

Source/Runtime/CoreUObject/Public/VerseVM/VVMDuplication.h, строка 28 · prototype

```
void Verse::FDuplicationContext::CreateSerializedCells(FAllocationContext Context,FArchive & Reader)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249149)

Комментарий исходника

```
Populate the new object graph's VCells. Call after the whole graph has been written.
```

<a id="sym-1262815"></a>

## Verse::FDuplicationContext::ReadCellReference

Source/Runtime/CoreUObject/Public/VerseVM/VVMDuplication.h, строка 31 · prototype

```
VCell * Verse::FDuplicationContext::ReadCellReference(VCell * SourceCell)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249150)

Комментарий исходника

```
Remap a VCell reference to its equivalent in the new object graph.
```

<a id="sym-1262816"></a>

## Verse::FDuplicationContext::ReadSerializedCells

Source/Runtime/CoreUObject/Public/VerseVM/VVMDuplication.h, строка 33 · prototype

```
void Verse::FDuplicationContext::ReadSerializedCells(FAllocationContext Context,FArchive & Reader)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249151)

Комментарий исходника

```
Read in the contents of the new object graph's VCells. Must be prepared to remap UObject references.
```

<a id="sym-1262817"></a>

## Verse::FDuplicationContext::TopologicalSortCells

Source/Runtime/CoreUObject/Public/VerseVM/VVMDuplication.h, строка 36 · prototype

```
TArray<int32> Verse::FDuplicationContext::TopologicalSortCells()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249152)

<a id="sym-1262818"></a>

## Verse::FDuplicationContext::GatherCellDependencies

Source/Runtime/CoreUObject/Public/VerseVM/VVMDuplication.h, строка 37 · prototype

```
void Verse::FDuplicationContext::GatherCellDependencies(int32 SerializedIndex,TBitArray<> & Visited,TArray<int32> & OutOrder)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249153)

<a id="sym-1262819"></a>

## Verse::VEmergentType::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMEmergentType.h, строка 33 · function

```
AUTORTFM_DISABLE VEmergentType * Verse::VEmergentType::New(FAllocationContext Context,VType * Type,VCppClassInfo * CppClassInfo)
```

Границы Ctags · строки 33–36

```
35 Возвращает new (Context.AllocateEmergentType(sizeof(VEmergentType))) VEmergentType(Context, VEmergentTypeCreator::EmergentTypeForEmergentType.Get(), Type, CppClassInfo)
```

<a id="sym-1262820"></a>

## Verse::VEmergentType::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMEmergentType.h, строка 38 · function

```
AUTORTFM_DISABLE VEmergentType * Verse::VEmergentType::New(FAllocationContext Context,VShape * InShape,VType * Type,VCppClassInfo * CppClassInfo)
```

Границы Ctags · строки 38–41

```
40 Возвращает new (Context.AllocateEmergentType(sizeof(VEmergentType))) VEmergentType(Context, InShape, VEmergentTypeCreator::EmergentTypeForEmergentType.Get(), Type, CppClassInfo)
```

<a id="sym-1262821"></a>

## Verse::VEmergentType::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMEmergentType.h, строка 43 · function

```
AUTORTFM_DISABLE VEmergentType * Verse::VEmergentType::New(FAllocationContext Context,const VEmergentType * Other,const VBitMap * InCreatedFields)
```

Границы Ctags · строки 43–46

```
45 Возвращает new (Context.AllocateEmergentType(sizeof(VEmergentType))) VEmergentType(Context, Other, InCreatedFields)
```

<a id="sym-1262822"></a>

## Verse::VEmergentType::GetOrCreateMeltTransition

Source/Runtime/CoreUObject/Public/VerseVM/VVMEmergentType.h, строка 48 · function

```
AUTORTFM_DISABLE VEmergentType & Verse::VEmergentType::GetOrCreateMeltTransition(FAllocationContext Context)
```

Границы Ctags · строки 48–55

```
50 Если (VEmergentType* Transition = MeltTransition.Get())
52   Возвращает *Transition
54 Возвращает GetOrCreateMeltTransitionSlow(Context)
```

<a id="sym-1262823"></a>

## Verse::VEmergentType::Equals

Source/Runtime/CoreUObject/Public/VerseVM/VVMEmergentType.h, строка 57 · function

```
bool Verse::VEmergentType::Equals(const VEmergentType & EmergentType,VType * Type,VCppClassInfo * CppClassInfo)
```

AST · строки 57–60

```
59 Возвращает EmergentType.Shape.Get() == nullptr && EmergentType.Type.Get() == Type && EmergentType.CppClassInfo == CppClassInfo
```

<a id="sym-1262824"></a>

## Verse::VEmergentType::Equals

Source/Runtime/CoreUObject/Public/VerseVM/VVMEmergentType.h, строка 62 · function

```
bool Verse::VEmergentType::Equals(const VEmergentType & EmergentType,const VShape * InShape,VType * Type,VCppClassInfo * CppClassInfo)
```

AST · строки 62–65

```
64 Возвращает EmergentType.Shape.Get() == InShape && EmergentType.Type.Get() == Type && EmergentType.CppClassInfo == CppClassInfo
```

<a id="sym-1262825"></a>

## Verse::VEmergentType::Equals

Source/Runtime/CoreUObject/Public/VerseVM/VVMEmergentType.h, строка 67 · prototype

```
AUTORTFM_DISABLE bool Verse::VEmergentType::Equals(FAllocationContext Context,const VEmergentType & EmergentType,const VEmergentType * Other,const VBitMap * InCreatedFields)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262826"></a>

## Verse::GetTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMEmergentType.h, строка 69 · function

```
uint32 Verse::GetTypeHash(const VEmergentType & EmergentType)
```

AST · строки 69–75

```
71 Объявляет — uint32 Hash = HashCombineFast(::GetTypeHash(EmergentType.Shape.Get()), ::GetTypeHash(EmergentType.Type.Get()));
72 Записывает в Hash значение HashCombineFast(Hash, ::GetTypeHash(EmergentType.CppClassInfo))
73 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(EmergentType.CreatedFields))
74 Возвращает Hash
```

<a id="sym-1262827"></a>

## Verse::VEmergentType::IsFieldCreated

Source/Runtime/CoreUObject/Public/VerseVM/VVMEmergentType.h, строка 77 · prototype

```
bool Verse::VEmergentType::IsFieldCreated(uint32 FieldIndex)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249160)

<a id="sym-1262828"></a>

## Verse::VEmergentType::MarkFieldAsCreated

Source/Runtime/CoreUObject/Public/VerseVM/VVMEmergentType.h, строка 78 · prototype

```
AUTORTFM_DISABLE VEmergentType * Verse::VEmergentType::MarkFieldAsCreated(FAllocationContext Context,uint32 FieldIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262829"></a>

## Verse::VEmergentType::NewIncomplete

Source/Runtime/CoreUObject/Public/VerseVM/VVMEmergentType.h, строка 87 · function

```
AUTORTFM_DISABLE VEmergentType * Verse::VEmergentType::NewIncomplete(FAllocationContext Context,VCppClassInfo * CppClassInfo)
```

Границы Ctags · строки 87–90

```
89 Возвращает new (Context.AllocateEmergentType(sizeof(VEmergentType))) VEmergentType(Context, CppClassInfo)
```

<a id="sym-1262830"></a>

## Verse::VEmergentType::GetOrCreateMeltTransitionSlow

Source/Runtime/CoreUObject/Public/VerseVM/VVMEmergentType.h, строка 92 · prototype

```
AUTORTFM_DISABLE VEmergentType & Verse::VEmergentType::GetOrCreateMeltTransitionSlow(FAllocationContext)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 54](symbols-1263.md#sym-1262822)

<a id="sym-1262831"></a>

## Verse::VEmergentType::SetEmergentType

Source/Runtime/CoreUObject/Public/VerseVM/VVMEmergentType.h, строка 94 · function

```
void Verse::VEmergentType::SetEmergentType(FAccessContext Context,VEmergentType * EmergentType)
```

Передаёт управление VCell::SetEmergentType с аргументами Context, EmergentType. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает VCell::SetEmergentType(Context, EmergentType)
```

<a id="sym-1262832"></a>

## Verse::VEmergentType::VEmergentType

Source/Runtime/CoreUObject/Public/VerseVM/VVMEmergentType.h, строка 99 · function

```
AUTORTFM_DISABLE Verse::VEmergentType::VEmergentType(FAllocationContext Context,VCppClassInfo * CppClassInfo)
```

Границы Ctags · строки 99–103

```
102 Пустое тело функции.
```

<a id="sym-1262833"></a>

## Verse::VEmergentType::VEmergentType

Source/Runtime/CoreUObject/Public/VerseVM/VVMEmergentType.h, строка 105 · function

```
AUTORTFM_DISABLE Verse::VEmergentType::VEmergentType(FAllocationContext Context,VEmergentType * EmergentType,VType * T,VCppClassInfo * CppClassInfo)
```

Границы Ctags · строки 105–110

```
109 Пустое тело функции.
```

<a id="sym-1262834"></a>

## Verse::VEmergentType::VEmergentType

Source/Runtime/CoreUObject/Public/VerseVM/VVMEmergentType.h, строка 112 · prototype

```
AUTORTFM_DISABLE Verse::VEmergentType::VEmergentType(FAllocationContext Context,VShape * InShape,VEmergentType * EmergentType,VType * InType,VCppClassInfo * InCppClassInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262835"></a>

## Verse::VEmergentType::VEmergentType

Source/Runtime/CoreUObject/Public/VerseVM/VVMEmergentType.h, строка 114 · prototype

```
AUTORTFM_DISABLE Verse::VEmergentType::VEmergentType(FAllocationContext Context,const VEmergentType * Other,const VBitMap * InCreatedFields)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262836"></a>

## Verse::VEmergentTypeCreator::VEmergentTypeCreator

Source/Runtime/CoreUObject/Public/VerseVM/VVMEmergentTypeCreator.h, строка 32 · prototype

```
Verse::VEmergentTypeCreator::VEmergentTypeCreator()
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1262837"></a>

## Verse::VEmergentTypeCreator::Initialize

Source/Runtime/CoreUObject/Public/VerseVM/VVMEmergentTypeCreator.h, строка 35 · prototype

```
AUTORTFM_DISABLE void Verse::VEmergentTypeCreator::Initialize(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262838"></a>

## Verse::VEmergentTypeCreator::GetOrCreate

Source/Runtime/CoreUObject/Public/VerseVM/VVMEmergentTypeCreator.h, строка 36 · prototype

```
AUTORTFM_DISABLE VEmergentType * Verse::VEmergentTypeCreator::GetOrCreate(FAllocationContext Context,VType * Type,VCppClassInfo * CppClassInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262839"></a>

## Verse::VEmergentTypeCreator::GetOrCreate

Source/Runtime/CoreUObject/Public/VerseVM/VVMEmergentTypeCreator.h, строка 37 · prototype

```
AUTORTFM_DISABLE VEmergentType * Verse::VEmergentTypeCreator::GetOrCreate(FAllocationContext Context,VShape * InShape,VType * Type,VCppClassInfo * CppClassInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262840"></a>

## Verse::IEngineEnvironment::AddPersistentVars

Source/Runtime/CoreUObject/Public/VerseVM/VVMEngineEnvironment.h, строка 46 · prototype

```
void Verse::IEngineEnvironment::AddPersistentVars(UObject * Object,const TArray<FVersePersistentVar> & Vars)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262841"></a>

## Verse::IEngineEnvironment::GetPersistence

Source/Runtime/CoreUObject/Public/VerseVM/VVMEngineEnvironment.h, строка 49 · prototype

```
TSharedRef<IVersePersistence> Verse::IEngineEnvironment::GetPersistence()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262842"></a>

## Verse::IEngineEnvironment::FitsInPlayerMap

Source/Runtime/CoreUObject/Public/VerseVM/VVMEngineEnvironment.h, строка 52 · prototype

```
bool Verse::IEngineEnvironment::FitsInPlayerMap(VValue Value)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262843"></a>

## Verse::IEngineEnvironment::IsValidWeakMapKey

Source/Runtime/CoreUObject/Public/VerseVM/VVMEngineEnvironment.h, строка 54 · prototype

```
bool Verse::IEngineEnvironment::IsValidWeakMapKey(VValue Value)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262844"></a>

## Verse::IEngineEnvironment::AddSessionVars

Source/Runtime/CoreUObject/Public/VerseVM/VVMEngineEnvironment.h, строка 58 · prototype

```
void Verse::IEngineEnvironment::AddSessionVars(UObject * Object,const TArray<FVerseSessionVar> & Vars)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262845"></a>

## Verse::IEngineEnvironment::ArchiveType

Source/Runtime/CoreUObject/Public/VerseVM/VVMEngineEnvironment.h, строка 60 · prototype

```
void Verse::IEngineEnvironment::ArchiveType(FStructuredArchive::FSlot Slot,UE::Verse::FRuntimeType * & Type)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262846"></a>

## Verse::IEngineEnvironment::ImportRuntimeTypeFromText

Source/Runtime/CoreUObject/Public/VerseVM/VVMEngineEnvironment.h, строка 61 · prototype

```
UE::Verse::FRuntimeType * Verse::IEngineEnvironment::ImportRuntimeTypeFromText(const TCHAR * & InputCursor,FOutputDevice * ErrorText)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262847"></a>

## Verse::IEngineEnvironment::ExportRuntimeTypeToText

Source/Runtime/CoreUObject/Public/VerseVM/VVMEngineEnvironment.h, строка 62 · prototype

```
void Verse::IEngineEnvironment::ExportRuntimeTypeToText(FString & OutputString,UE::Verse::FRuntimeType & Type)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262848"></a>

## Verse::IEngineEnvironment::TryBindVniType

Source/Runtime/CoreUObject/Public/VerseVM/VVMEngineEnvironment.h, строка 65 · prototype

```
void Verse::IEngineEnvironment::TryBindVniType(UField * Type)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262849"></a>

## Verse::IEngineEnvironment::CreateProperty

Source/Runtime/CoreUObject/Public/VerseVM/VVMEngineEnvironment.h, строка 69 · prototype

```
FProperty * Verse::IEngineEnvironment::CreateProperty(FAllocationContext Context,UPackage * Package,UStruct * Struct,FUtf8StringView PropertyName,FUtf8StringView CRCPropertyName,VValue Type,bool bIsNative,bool bIsInstanced)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262850"></a>

## Verse::IEngineEnvironment::CreateLegacyProperty

Source/Runtime/CoreUObject/Public/VerseVM/VVMEngineEnvironment.h, строка 70 · prototype

```
FProperty * Verse::IEngineEnvironment::CreateLegacyProperty(FAllocationContext Context,FVRestValueProperty * Property)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262851"></a>

## Verse::IEngineEnvironment::ValidateProperty

Source/Runtime/CoreUObject/Public/VerseVM/VVMEngineEnvironment.h, строка 73 · prototype

```
bool Verse::IEngineEnvironment::ValidateProperty(FAllocationContext Context,const FName & Name,VType * Type,const FProperty * ExistingProperty,bool bIsNative,bool bIsInstanced)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262852"></a>

## Verse::IEngineEnvironment::TryBindVniType

Source/Runtime/CoreUObject/Public/VerseVM/VVMEngineEnvironment.h, строка 76 · prototype

```
void Verse::IEngineEnvironment::TryBindVniType(VPackage * Scope,UStruct * Struct)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262853"></a>

## Verse::IEngineEnvironment::TryBindVniModule

Source/Runtime/CoreUObject/Public/VerseVM/VVMEngineEnvironment.h, строка 79 · prototype

```
void Verse::IEngineEnvironment::TryBindVniModule(VPackage * Scope,const FTopLevelAssetPath & Path)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262854"></a>

## Verse::IEngineEnvironment::CreateUPackage

Source/Runtime/CoreUObject/Public/VerseVM/VVMEngineEnvironment.h, строка 82 · prototype

```
UPackage * Verse::IEngineEnvironment::CreateUPackage(FAllocationContext Context,const TCHAR * PackageName)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262855"></a>

## Verse::EnsureStillAliveHere

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnsureStillAlive.h, строка 12 · function

```
void Verse::EnsureStillAliveHere(const void * Pointer)
```

AST · строки 12–22

```
14 Ветка препроцессора — #if PLATFORM_COMPILER_CLANG
15   Операция — asm volatile("" : : "g"(Pointer) : "memory")
19   Ветка препроцессора — #else
20     Вызывает VERSE_UNREACHABLE()
```

<a id="sym-1262856"></a>

## Verse::StaticVEnumeration

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnumeration.h, строка 19 · prototype

```
VEnumeration & Verse::StaticVEnumeration()
```

Реализация для этой записи пока не установлена.

<a id="sym-1262857"></a>

## Verse::VEnumeration::GetEnumeratorChecked

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnumeration.h, строка 29 · prototype

```
VEnumerator & Verse::VEnumeration::GetEnumeratorChecked(int32 IntValue) const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261819)

Комментарий исходника

```
Find enumerator for a given int value
```

<a id="sym-1262858"></a>

## Verse::VEnumeration::GetEnumerator

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnumeration.h, строка 31 · prototype

```
VEnumerator * Verse::VEnumeration::GetEnumerator(const VUniqueString & Name) const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249166)

<a id="sym-1262859"></a>

## Verse::VEnumeration::GetOrCreateUEType

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnumeration.h, строка 34 · prototype

```
SubTypeOfUStruct * Verse::VEnumeration::GetOrCreateUEType(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262860"></a>

## Verse::VEnumeration::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnumeration.h, строка 46 · prototype

```
AUTORTFM_DISABLE VEnumeration & Verse::VEnumeration::New(FAllocationContext Context,VPackage * Package,VArray * RelativePath,VArray * EnumName,VArray * AttributeIndices,VArray * Attributes,UEnum * ImportEnum,bool bNative,const TArray<VEnumerator * > & Enumerators)
```

Комментарий исходника

```
Creates a new enumeration.

@param Scope         Containing package or null.
@param Name          Name or null.
@param UEMangledName Name to be used when creating the UE version of the class or the UE package.  Can be null.
@param ImportStruct  The Unreal class/struct that is being reflected by this Verse VM type.
@param bNative       `true` if this represents a native class (i.e. defined in C++).
@param Enumerators   The members of this enumeration.
```

<a id="sym-1262861"></a>

## Verse::VEnumeration::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnumeration.h, строка 48 · prototype

```
AUTORTFM_DISABLE void Verse::VEnumeration::SerializeLayout(FAllocationContext Context,VEnumeration * & This,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262862"></a>

## Verse::VEnumeration::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnumeration.h, строка 49 · prototype

```
AUTORTFM_DISABLE void Verse::VEnumeration::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262863"></a>

## Verse::VEnumeration::ToJSONImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnumeration.h, строка 51 · prototype

```
AUTORTFM_DISABLE TSharedPtr<FJsonValue> Verse::VEnumeration::ToJSONImpl(FRunningContext,EValueJSONFormat,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback,uint32 RecursionDepth,FJsonObject * Defs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262864"></a>

## Verse::VEnumeration::FromJSONImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnumeration.h, строка 52 · prototype

```
AUTORTFM_DISABLE VValue Verse::VEnumeration::FromJSONImpl(FRunningContext,const FJsonValue &,EValueJSONFormat,FFromJsonCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262865"></a>

## Verse::VEnumeration::VEnumeration

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnumeration.h, строка 55 · prototype

```
AUTORTFM_DISABLE Verse::VEnumeration::VEnumeration(FAllocationContext Context,VPackage * InPackage,VArray * InRelativePath,VArray * InEnumName,VArray * InAttributeIndices,VArray * InAttributes,UEnum * InImportEnum,bool bInNative,const TArray<VEnumerator * > & InEnumerators)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262866"></a>

## Verse::VEnumeration::VEnumeration

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnumeration.h, строка 56 · prototype

```
AUTORTFM_DISABLE Verse::VEnumeration::VEnumeration(FAllocationContext Context,int32 InNumEnumerators)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262867"></a>

## Verse::VEnumeration::CreateUEType

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnumeration.h, строка 59 · prototype

```
UEnum * Verse::VEnumeration::CreateUEType(FAllocationContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249175)

Комментарий исходника

```
Creates an associated UEnum for this VEnumeration
```

<a id="sym-1262868"></a>

## Verse::VEnumeration::Prepare

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnumeration.h, строка 61 · prototype

```
void Verse::VEnumeration::Prepare(const FInitOrValidateUVerseEnum & InitOrValidate)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249174)

<a id="sym-1262869"></a>

## Verse::VEnumeration::GetOrCreateUEType

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnumeration.h, строка 67 · function

```
SubTypeOfUEnum * Verse::VEnumeration::GetOrCreateUEType(FAllocationContext Context)
```

AST · строки 67–70

```
69 Возвращает HasUEType() ? GetUETypeChecked<SubTypeOfUEnum>() : CastChecked<SubTypeOfUEnum>(CreateUEType(Context))
```

<a id="sym-1262870"></a>

## Verse::VEnumerator::GetIntValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnumerator.h, строка 23 · function

```
int32 Verse::VEnumerator::GetIntValue() const
```

AST · строки 23–23

```
23 Возвращает IntValue
```

<a id="sym-1262871"></a>

## Verse::VEnumerator::SetEnumeration

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnumerator.h, строка 25 · function

```
void Verse::VEnumerator::SetEnumeration(FAccessContext Context,VEnumeration * InEnumeration)
```

AST · строки 25–29

```
27 Вызывает checkf(!Enumeration.Get(), TEXT("Cannot set VEnumerator::Enumeration after it is initialized."))
28 Вызывает Enumeration.Set(Context, InEnumeration)
```

<a id="sym-1262872"></a>

## Verse::VEnumerator::GetEnumeration

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnumerator.h, строка 30 · function

```
VEnumeration * Verse::VEnumerator::GetEnumeration() const
```

Возвращает результат Enumeration.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает Enumeration.Get()
```

<a id="sym-1262873"></a>

## Verse::VEnumerator::GetName

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnumerator.h, строка 34 · function

```
VUniqueString * Verse::VEnumerator::GetName() const
```

Возвращает результат Name.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает Name.Get()
```

<a id="sym-1262874"></a>

## Verse::VEnumerator::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnumerator.h, строка 39 · function

```
VEnumerator & Verse::VEnumerator::New(FAllocationContext Context,VUniqueString * InName,int32 IntValue)
```

Границы Ctags · строки 39–42

```
41 Возвращает *new (Context.AllocateFastCell(sizeof(VEnumerator))) VEnumerator(Context, InName, IntValue)
```

<a id="sym-1262875"></a>

## Verse::VEnumerator::AppendToStringImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnumerator.h, строка 44 · prototype

```
AUTORTFM_DISABLE void Verse::VEnumerator::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262876"></a>

## Verse::VEnumerator::ToJSONImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnumerator.h, строка 45 · prototype

```
TSharedPtr<FJsonValue> Verse::VEnumerator::ToJSONImpl(FRunningContext,EValueJSONFormat,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback,uint32 RecursionDepth,FJsonObject * Defs)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249180)

<a id="sym-1262877"></a>

## Verse::VEnumerator::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnumerator.h, строка 46 · prototype

```
AUTORTFM_DISABLE void Verse::VEnumerator::SerializeLayout(FAllocationContext Context,VEnumerator * & This,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262878"></a>

## Verse::VEnumerator::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnumerator.h, строка 47 · prototype

```
AUTORTFM_DISABLE void Verse::VEnumerator::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262879"></a>

## Verse::VEnumerator::GetTypeHashImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnumerator.h, строка 50 · prototype

```
uint32 Verse::VEnumerator::GetTypeHashImpl()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249178)

<a id="sym-1262880"></a>

## Verse::VEnumerator::VEnumerator

Source/Runtime/CoreUObject/Public/VerseVM/VVMEnumerator.h, строка 52 · function

```
Verse::VEnumerator::VEnumerator(FAllocationContext Context,VUniqueString * InName,int32 InIntValue)
```

AST · строки 52–57

```
53 Инициализирует — : VHeapValue(Context, &GlobalTrivialEmergentType.Get(Context)) , Name(Context, InName) , IntValue(InIntValue)
56 Пустое тело функции.
```

<a id="sym-1262881"></a>

## verse::FExecutionContextImpl::Claim

Source/Runtime/CoreUObject/Public/VerseVM/VVMExecutionContext.cpp, строка 11 · function

```
FExecutionContextImpl * verse::FExecutionContextImpl::Claim()
```

AST · строки 11–24

```
13 Объявляет — FExecutionContextImpl* Result = CurrentImpl.Get();
14 Если (!Result)
16   Записывает в Result значение new FExecutionContextImpl
17   Вызывает CurrentImpl.Reset(Result)
20 Вызывает ensureMsgf(!Result->bActive, TEXT("Creating a new Verse execution context when one is already active!"))
21 Записывает в Result->bActive значение true
23 Возвращает Result
```

<a id="sym-1262882"></a>

## verse::FExecutionContextImpl::Release

Source/Runtime/CoreUObject/Public/VerseVM/VVMExecutionContext.cpp, строка 26 · function

```
void verse::FExecutionContextImpl::Release()
```

AST · строки 26–31

```
28 Вызывает ensure(bActive)
29 Вызывает ensure(CurrentImpl.Get() == this)
30 Записывает в bActive значение false
```

<a id="sym-1262883"></a>

## verse::FExecutionContextImpl::GetCurrent

Source/Runtime/CoreUObject/Public/VerseVM/VVMExecutionContext.cpp, строка 33 · function

```
FExecutionContextImpl * verse::FExecutionContextImpl::GetCurrent()
```

Возвращает результат CurrentImpl.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает CurrentImpl.Get()
```

<a id="sym-1262884"></a>

## verse::FEnsureGameThreadScope::FEnsureGameThreadScope

Source/Runtime/CoreUObject/Public/VerseVM/VVMExecutionContext.cpp, строка 44 · function

```
verse::FEnsureGameThreadScope::FEnsureGameThreadScope()
```

AST · строки 44–54

```
45 Инициализирует — : bOriginalValue(bInGameThreadScope)
47 Записывает в bInGameThreadScope значение true
48 Если (!bOriginalValue)
52   Вызывает ensure(IsInGameThread() && (!IsInAsyncLoadingThread() || FUObjectThreadContext::Get().IsRoutingPostLoad))
```

<a id="sym-1262885"></a>

## verse::FEnsureGameThreadScope::~FEnsureGameThreadScope

Source/Runtime/CoreUObject/Public/VerseVM/VVMExecutionContext.cpp, строка 56 · function

```
verse::FEnsureGameThreadScope::~FEnsureGameThreadScope()
```

Выполняет присваивание bInGameThreadScope из bOriginalValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–59

```
58 Записывает в bInGameThreadScope значение bOriginalValue
```

<a id="sym-1262886"></a>

## verse::FExecutionContextImpl::FExecutionContextImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMExecutionContext.h, строка 21 · prototype

```
verse::FExecutionContextImpl::FExecutionContextImpl()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1262887"></a>

## verse::FExecutionContextImpl::Claim

Source/Runtime/CoreUObject/Public/VerseVM/VVMExecutionContext.h, строка 23 · prototype

```
FExecutionContextImpl * verse::FExecutionContextImpl::Claim()
```

[Разбор связанной реализации](symbols-1263.md#sym-1262881)

<a id="sym-1262888"></a>

## verse::FExecutionContextImpl::Release

Source/Runtime/CoreUObject/Public/VerseVM/VVMExecutionContext.h, строка 24 · prototype

```
void verse::FExecutionContextImpl::Release()
```

[Разбор связанной реализации](symbols-1263.md#sym-1262882)

<a id="sym-1262889"></a>

## verse::FExecutionContextImpl::GetCurrent

Source/Runtime/CoreUObject/Public/VerseVM/VVMExecutionContext.h, строка 26 · prototype

```
FExecutionContextImpl * verse::FExecutionContextImpl::GetCurrent()
```

[Разбор связанной реализации](symbols-1263.md#sym-1262883)

<a id="sym-1262890"></a>

## verse::FExecutionContext::FExecutionContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMExecutionContext.h, строка 35 · function

```
verse::FExecutionContext::FExecutionContext(const FExecutionContext & Other)
```

AST · строки 35–39

```
36 Инициализирует — : Impl(Other.Impl)
38 Вызывает ensure(!bBlockAllExecution)
```

<a id="sym-1262891"></a>

## verse::FExecutionContext::Create

Source/Runtime/CoreUObject/Public/VerseVM/VVMExecutionContext.h, строка 42 · function

```
FExecutionContext verse::FExecutionContext::Create()
```

AST · строки 42–46

```
44 Вызывает ensure(!bBlockAllExecution)
45 Возвращает FExecutionContext(FExecutionContextImpl::Claim())
```

<a id="sym-1262892"></a>

## verse::FExecutionContext::GetActiveContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMExecutionContext.h, строка 49 · function

```
FExecutionContext verse::FExecutionContext::GetActiveContext()
```

AST · строки 49–57

```
51 Вызывает ensure(!bBlockAllExecution)
52 Ветка препроцессора — #if WITH_VERSE_BPVM
53   Возвращает FExecutionContext(FExecutionContextImpl::GetCurrent())
54   Ветка препроцессора — #else
55     Возвращает FExecutionContext(::Verse::FRunningContextPromise{})
```

<a id="sym-1262893"></a>

## verse::FExecutionContext::GetContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMExecutionContext.h, строка 60 · function

```
::Verse::FRunningContext verse::FExecutionContext::GetContext()
```

AST · строки 60–63

```
62 Возвращает Impl
```

<a id="sym-1262894"></a>

## verse::FExecutionContext::SetBlockExecution

Source/Runtime/CoreUObject/Public/VerseVM/VVMExecutionContext.h, строка 66 · function

```
bool verse::FExecutionContext::SetBlockExecution(bool ShouldBlock)
```

AST · строки 66–71

```
68 Объявляет — bool bWasBlocked = bBlockAllExecution;
69 Записывает в bBlockAllExecution значение ShouldBlock
70 Возвращает bWasBlocked
```

<a id="sym-1262895"></a>

## verse::FExecutionContext::IsExecutionBlocked

Source/Runtime/CoreUObject/Public/VerseVM/VVMExecutionContext.h, строка 72 · function

```
bool verse::FExecutionContext::IsExecutionBlocked()
```

AST · строки 72–72

```
72 Возвращает bBlockAllExecution
```

<a id="sym-1262896"></a>

## verse::FExecutionContext::FExecutionContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMExecutionContext.h, строка 76 · function

```
verse::FExecutionContext::FExecutionContext(FExecutionContextImpl * InImpl)
```

AST · строки 76–80

```
77 Инициализирует — : Impl(InImpl)
79 Вызывает ensureMsgf(Impl != nullptr && Impl->bActive, TEXT("Running Verse code outside of an execution context!"))
```

<a id="sym-1262897"></a>

## verse::FEnsureGameThreadScope::FEnsureGameThreadScope

Source/Runtime/CoreUObject/Public/VerseVM/VVMExecutionContext.h, строка 104 · prototype

```
verse::FEnsureGameThreadScope::FEnsureGameThreadScope()
```

[Разбор связанной реализации](symbols-1263.md#sym-1262884)

<a id="sym-1262898"></a>

## verse::FEnsureGameThreadScope::~FEnsureGameThreadScope

Source/Runtime/CoreUObject/Public/VerseVM/VVMExecutionContext.h, строка 105 · prototype

```
verse::FEnsureGameThreadScope::~FEnsureGameThreadScope()
```

[Разбор связанной реализации](symbols-1263.md#sym-1262885)

<a id="sym-1262899"></a>

## Verse::VFailureContext::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMFailureContext.h, строка 59 · function

```
VFailureContext & Verse::VFailureContext::New(FAllocationContext Context,VTask * Task,VFailureContext * Parent,VFrame & Frame,VValue IncomingEffectToken,VBatchedRefs * BatchedRefs,FOp * FailurePC)
```

Границы Ctags · строки 59–76

```
68 Возвращает *new (Context.AllocateFastCell(sizeof(VFailureContext))) VFailureContext( Context, Task, Parent, Frame, IncomingEffectToken, BatchedRefs, FailurePC)
```

<a id="sym-1262900"></a>

## Verse::VFailureContext::FinishedExecuting

Source/Runtime/CoreUObject/Public/VerseVM/VVMFailureContext.h, строка 78 · function

```
void Verse::VFailureContext::FinishedExecuting(FAllocationContext Context)
```

Передаёт управление Detach с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает Detach(Context)
```

<a id="sym-1262901"></a>

## Verse::VFailureContext::Fail

Source/Runtime/CoreUObject/Public/VerseVM/VVMFailureContext.h, строка 84 · function

```
void Verse::VFailureContext::Fail(FAccessContext Context)
```

AST · строки 84–126

```
104 Объявляет — uint32 NumActiveTransactions = 0;
105 Объявляет — TArray<FTrail*, TInlineAllocator<4>> PreOrder;
106 Вызывает ForEachInPreOrder([&](VFailureContext& FailureContext) { PreOrder.Push(&FailureContext.Trail); if (FailureContext.Transaction.IsActive()) { ++NumActiveTransactions; } FailureContext.bFailed = true; })
115 Цикл — for (uint32 I = 0; I < NumActiveTransactions; ++I)
117   Вызывает Context.CurrentTransaction()->Abort<AbortMode>(Context)
121 Перебор — for (FTrail* T : ReverseIterate(PreOrder))
123   Вызывает T->Log.Backtrack(Context)
124   Вызывает T->Log.Empty()
```

<a id="sym-1262902"></a>

## Verse::VFailureContext::Fail::__anonfce4c71d0102

Source/Runtime/CoreUObject/Public/VerseVM/VVMFailureContext.h, строка 106 · function

```
Verse::VFailureContext::Fail::__anonfce4c71d0102(VFailureContext& FailureContext)
```

Лямбда AST · строки 106–113

```
106 Захват лямбды — [&]
107 Вызывает PreOrder.Push(&FailureContext.Trail)
108 Если (FailureContext.Transaction.IsActive())
110   Операция — ++NumActiveTransactions
112 Записывает в FailureContext.bFailed значение true
```

<a id="sym-1262903"></a>

## Verse::VFailureContext::VFailureContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMFailureContext.h, строка 128 · function

```
Verse::VFailureContext::VFailureContext(FAllocationContext Context,VTask * Task,VFailureContext * Parent,VFrame & Frame,VValue IncomingEffectToken,VBatchedRefs * BatchedRefs,FOp * FailurePC)
```

AST · строки 128–145

```
136 Инициализирует — : VCell(Context, &GlobalTrivialEmergentType.Get(Context)) , TIntrusiveTree(Context, Parent) , Task(Context, Task) , Frame(Context, Frame) , IncomingEffectToken(Context, IncomingEffectToken) , BatchedRefs(Context, BatchedRefs) , FailurePC(FailurePC) , Trail(Parent ? &Parent->Trail : nullptr)
144 Пустое тело функции.
```

<a id="sym-1262904"></a>

## Verse::VFalse::InitializeGlobals

Source/Runtime/CoreUObject/Public/VerseVM/VVMFalse.h, строка 22 · prototype

```
AUTORTFM_DISABLE void Verse::VFalse::InitializeGlobals(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262905"></a>

## Verse::VFalse::AppendToStringImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMFalse.h, строка 24 · prototype

```
AUTORTFM_DISABLE void Verse::VFalse::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262906"></a>

## Verse::VFalse::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMFalse.h, строка 27 · prototype

```
AUTORTFM_DISABLE void Verse::VFalse::SerializeLayout(FAllocationContext Context,VFalse * & This,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262907"></a>

## Verse::VFalse::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMFalse.h, строка 28 · prototype

```
AUTORTFM_DISABLE void Verse::VFalse::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262908"></a>

## Verse::VFalse::VFalse

Source/Runtime/CoreUObject/Public/VerseVM/VVMFalse.h, строка 31 · function

```
AUTORTFM_DISABLE Verse::VFalse::VFalse(FAllocationContext Context)
```

Границы Ctags · строки 31–34

```
33 Пустое тело функции.
```

<a id="sym-1262909"></a>

## Verse::VFalse::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMFalse.h, строка 36 · function

```
AUTORTFM_DISABLE VFalse & Verse::VFalse::New(FAllocationContext Context)
```

Границы Ctags · строки 36–39

```
38 Возвращает *new (Context.AllocateFastCell(sizeof(VFalse))) VFalse(Context)
```

<a id="sym-1262910"></a>

## Verse::GlobalTrue

Source/Runtime/CoreUObject/Public/VerseVM/VVMFalse.h, строка 46 · function

```
VOption & Verse::GlobalTrue()
```

Границы Ctags · строки 46–49

```
48 Возвращает *GlobalTruePtr.Get()
```

<a id="sym-1262911"></a>

## Verse::GlobalFalse

Source/Runtime/CoreUObject/Public/VerseVM/VVMFalse.h, строка 51 · function

```
VFalse & Verse::GlobalFalse()
```

Границы Ctags · строки 51–54

```
53 Возвращает *GlobalFalsePtr.Get()
```

<a id="sym-1262912"></a>

## Verse::AppendDecimalToString

Source/Runtime/CoreUObject/Public/VerseVM/VVMFloatPrinting.h, строка 17 · prototype

```
void Verse::AppendDecimalToString(FUtf8StringBuilderBase & Builder,VFloat Float,EFloatStringFormat Format=EFloatStringFormat::ShortestOfFixedOrScientific)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249196)

<a id="sym-1262913"></a>

## Verse::FFloatStateSaveRestoreGuard::FFloatStateSaveRestoreGuard

Source/Runtime/CoreUObject/Public/VerseVM/VVMFloatStateSaveRestore.h, строка 17 · prototype

```
Verse::FFloatStateSaveRestoreGuard::FFloatStateSaveRestoreGuard()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249211)

<a id="sym-1262914"></a>

## Verse::FFloatStateSaveRestoreGuard::~FFloatStateSaveRestoreGuard

Source/Runtime/CoreUObject/Public/VerseVM/VVMFloatStateSaveRestore.h, строка 18 · prototype

```
Verse::FFloatStateSaveRestoreGuard::~FFloatStateSaveRestoreGuard()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249213)

<a id="sym-1262915"></a>

## Verse::VFloatType::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMFloatType.h, строка 20 · function

```
VFloatType & Verse::VFloatType::New(FAllocationContext Context,VFloat InMin,VFloat InMax)
```

Границы Ctags · строки 20–23

```
22 Возвращает *new (Context.AllocateFastCell(sizeof(VFloatType))) VFloatType(Context, InMin, InMax)
```

<a id="sym-1262916"></a>

## Verse::VFloatType::Equals

Source/Runtime/CoreUObject/Public/VerseVM/VVMFloatType.h, строка 24 · function

```
bool Verse::VFloatType::Equals(const VType & Type,VFloat Min,VFloat Max)
```

AST · строки 24–32

```
26 Если (Type.IsA<VFloatType>())
28   Объявляет — const VFloatType& Other = Type.StaticCast<VFloatType>();
29   Возвращает Min == Other.GetMin() && Max == Other.GetMax()
31 Возвращает false
```

<a id="sym-1262917"></a>

## Verse::VFloatType::GetMin

Source/Runtime/CoreUObject/Public/VerseVM/VVMFloatType.h, строка 34 · function

```
const VFloat & Verse::VFloatType::GetMin() const
```

Границы Ctags · строки 34–37

```
36 Возвращает Min
```

<a id="sym-1262918"></a>

## Verse::VFloatType::GetMax

Source/Runtime/CoreUObject/Public/VerseVM/VVMFloatType.h, строка 39 · function

```
const VFloat & Verse::VFloatType::GetMax() const
```

Границы Ctags · строки 39–42

```
41 Возвращает Max
```

<a id="sym-1262919"></a>

## Verse::VFloatType::SubsumesImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMFloatType.h, строка 44 · prototype

```
bool Verse::VFloatType::SubsumesImpl(FAllocationContext Context,VValue)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249218)

<a id="sym-1262920"></a>

## Verse::VFloatType::AppendToStringImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMFloatType.h, строка 46 · prototype

```
AUTORTFM_DISABLE void Verse::VFloatType::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262921"></a>

## Verse::VFloatType::ToJSONImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMFloatType.h, строка 47 · prototype

```
TSharedPtr<FJsonValue> Verse::VFloatType::ToJSONImpl(FRunningContext,EValueJSONFormat,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback,uint32 RecursionDepth,FJsonObject * Defs)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249220)

<a id="sym-1262922"></a>

## Verse::VFloatType::FromJSONImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMFloatType.h, строка 48 · prototype

```
VValue Verse::VFloatType::FromJSONImpl(FRunningContext,const FJsonValue &,EValueJSONFormat,FFromJsonCallback)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249221)

<a id="sym-1262923"></a>

## Verse::VFloatType::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMFloatType.h, строка 51 · prototype

```
AUTORTFM_DISABLE void Verse::VFloatType::SerializeLayout(FAllocationContext Context,VFloatType * & This,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262924"></a>

## Verse::VFloatType::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMFloatType.h, строка 52 · prototype

```
AUTORTFM_DISABLE void Verse::VFloatType::SerializeImpl(FAllocationContext,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262925"></a>

## Verse::VFloatType::VFloatType

Source/Runtime/CoreUObject/Public/VerseVM/VVMFloatType.h, строка 55 · function

```
Verse::VFloatType::VFloatType(FAllocationContext & Context,VFloat InMin,VFloat InMax)
```

AST · строки 55–60

```
56 Инициализирует — : VType(Context, &GlobalTrivialEmergentType.Get(Context)) , Min(InMin) , Max(InMax)
59 Пустое тело функции.
```

<a id="sym-1262926"></a>

## Verse::VFrame::GetStackDescription

Source/Runtime/CoreUObject/Public/VerseVM/VVMFrame.h, строка 35 · prototype

```
AUTORTFM_DISABLE void Verse::VFrame::GetStackDescription(FStringBuilderBase & StringBuilder,const FOp * PC) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1262927"></a>

## Verse::VFrame::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMFrame.h, строка 38 · function

```
AUTORTFM_DISABLE VFrame & Verse::VFrame::New(FAllocationContext Context,FOp * CallerPC,VFrame * CallerFrame,ReturnSlotType ReturnSlot,VProcedure & Procedure)
```

Границы Ctags · строки 38–42

```
40 Объявляет — uint32 NumRegisters = Procedure.NumRegisters;
41 Возвращает *new (Context.AllocateFastCell(offsetof(VFrame, Registers) + sizeof(VRestValue) * NumRegisters)) VFrame(Context, CallerPC, CallerFrame, ReturnSlot, Procedure)
```

<a id="sym-1262928"></a>

## Verse::VFrame::CloneWithoutCallerInfo

Source/Runtime/CoreUObject/Public/VerseVM/VVMFrame.h, строка 44 · function

```
AUTORTFM_DISABLE VFrame & Verse::VFrame::CloneWithoutCallerInfo(FAllocationContext Context)
```

Возвращает результат VFrame::New с аргументами Context, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 44–47

```
46 Возвращает VFrame::New(Context, *this)
```

<a id="sym-1262929"></a>

## Verse::VFrame::InitializeGlobals

Source/Runtime/CoreUObject/Public/VerseVM/VVMFrame.h, строка 49 · prototype

```
AUTORTFM_DISABLE void Verse::VFrame::InitializeGlobals(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262930"></a>

## Verse::VFrame::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMFrame.h, строка 52 · function

```
AUTORTFM_DISABLE VFrame & Verse::VFrame::New(FAllocationContext Context,VFrame & Other)
```

Границы Ctags · строки 52–55

```
54 Возвращает *new (Context.AllocateFastCell(offsetof(VFrame, Registers) + sizeof(VRestValue) * Other.NumRegisters)) VFrame(Context, Other)
```

<a id="sym-1262931"></a>

## Verse::VFrame::VFrame

Source/Runtime/CoreUObject/Public/VerseVM/VVMFrame.h, строка 58 · function

```
AUTORTFM_DISABLE Verse::VFrame::VFrame(FAllocationContext Context,FOp * CallerPC,VFrame * CallerFrame,ReturnSlotType ReturnSlot,VProcedure & Procedure)
```

Границы Ctags · строки 58–71

```
66 Цикл — for (uint32 RegisterIndex = 0; RegisterIndex < NumRegisters; ++RegisterIndex)
69   Операция — new (&Registers[RegisterIndex]) VRestValue(0)
```

<a id="sym-1262932"></a>

## Verse::VFrame::VFrame

Source/Runtime/CoreUObject/Public/VerseVM/VVMFrame.h, строка 75 · function

```
AUTORTFM_DISABLE Verse::VFrame::VFrame(FAllocationContext Context,VFrame & Other)
```

Границы Ctags · строки 75–88

```
81 Вызывает ReturnSlot.EffectToken.Set(Context, Other.ReturnSlot.EffectToken.Get(Context))
82 Цикл — for (uint32 RegisterIndex = 0; RegisterIndex < NumRegisters; ++RegisterIndex)
85   Операция — new (&Registers[RegisterIndex]) VRestValue(0)
86   Вызывает Registers[RegisterIndex].Set(Context, Other.Registers[RegisterIndex].Get(Context))
```

<a id="sym-1262933"></a>

## Verse::VFunction::Invoke

Source/Runtime/CoreUObject/Public/VerseVM/VVMFunction.h, строка 37 · function

```
AUTORTFM_DISABLE V_FORCEINLINE FOpResult Verse::VFunction::Invoke(FRunningContext Context,VValue Argument,TWriteBarrier<VUniqueString> * NamedArg=nullptr)
```

AST · строки 37–40

```
39 Возвращает InvokeWithSelf(Context, Self.Get(), Argument, NamedArg)
```

<a id="sym-1262934"></a>

## Verse::VFunction::Invoke

Source/Runtime/CoreUObject/Public/VerseVM/VVMFunction.h, строка 41 · function

```
AUTORTFM_DISABLE V_FORCEINLINE FOpResult Verse::VFunction::Invoke(FRunningContext Context,Args && Arguments,TArrayView<TWriteBarrier<VUniqueString>> NamedArgs={},TArrayView<VValue> NamedArgVals={})
```

AST · строки 41–44

```
43 Возвращает InvokeWithSelf(Context, Self.Get(), MoveTemp(Arguments), NamedArgs, NamedArgVals)
```

<a id="sym-1262935"></a>

## Verse::VFunction::InvokeWithSelf

Source/Runtime/CoreUObject/Public/VerseVM/VVMFunction.h, строка 45 · prototype

```
AUTORTFM_DISABLE FOpResult Verse::VFunction::InvokeWithSelf(FRunningContext Context,VValue Self,VValue Argument,TWriteBarrier<VUniqueString> * NamedArg=nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 39](symbols-1263.md#sym-1262933) · [строка 43](symbols-1263.md#sym-1262934)

<a id="sym-1262936"></a>

## Verse::VFunction::InvokeWithSelf

Source/Runtime/CoreUObject/Public/VerseVM/VVMFunction.h, строка 46 · prototype

```
AUTORTFM_DISABLE FOpResult Verse::VFunction::InvokeWithSelf(FRunningContext Context,VValue Self,Args && Arguments,TArrayView<TWriteBarrier<VUniqueString>> NamedArgs={},TArrayView<VValue> NamedArgVals={},bool bRequireConcreteEffectToken=true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 39](symbols-1263.md#sym-1262933) · [строка 43](symbols-1263.md#sym-1262934)

<a id="sym-1262937"></a>

## Verse::VFunction::Spawn

Source/Runtime/CoreUObject/Public/VerseVM/VVMFunction.h, строка 47 · prototype

```
AUTORTFM_DISABLE FOpResult Verse::VFunction::Spawn(FRunningContext Context,Args && Arguments,TArrayView<TWriteBarrier<VUniqueString>> NamedArgs={},TArrayView<VValue> NamedArgVals={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1262938"></a>

## Verse::VFunction::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMFunction.h, строка 49 · function

```
AUTORTFM_DISABLE VFunction & Verse::VFunction::New(FAllocationContext Context,VValue Procedure,VValue Self,VScope * ParentScope=nullptr)
```

Границы Ctags · строки 49–52

```
51 Возвращает *new (Context.AllocateFastCell(sizeof(VFunction))) VFunction(Context, Procedure, Self, ParentScope)
```

<a id="sym-1262939"></a>

## Verse::VFunction::NewUnbound

Source/Runtime/CoreUObject/Public/VerseVM/VVMFunction.h, строка 56 · function

```
AUTORTFM_DISABLE VFunction & Verse::VFunction::NewUnbound(FAllocationContext Context,VValue Procedure,VScope & InScope)
```

Границы Ctags · строки 56–59

```
58 Возвращает *new (Context.AllocateFastCell(sizeof(VFunction))) VFunction(Context, Procedure, VValue(), &InScope)
```

<a id="sym-1262940"></a>

## Verse::VFunction::Bind

Source/Runtime/CoreUObject/Public/VerseVM/VVMFunction.h, строка 61 · function

```
AUTORTFM_DISABLE VFunction & Verse::VFunction::Bind(FAllocationContext Context,VValue InSelf)
```

Границы Ctags · строки 61–66

```
63 Вызывает checkf(!HasSelf(), TEXT("Attempting to bind `Self` to a `VFunction` that already has it set; this is probably a mistake in the code generation."))
64 Вызывает checkf(ParentScope, TEXT("The function should already have had its scope set; this is probably a mistake in the code generation."))
65 Возвращает *new (Context.AllocateFastCell(sizeof(VFunction))) VFunction(Context, Procedure.Get(), InSelf, ParentScope.Get())
```

<a id="sym-1262941"></a>

## Verse::VFunction::HasSelf

Source/Runtime/CoreUObject/Public/VerseVM/VVMFunction.h, строка 69 · prototype

```
bool Verse::VFunction::HasSelf() const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249233)

Комментарий исходника

```
Checks if the function is already bound.
```

<a id="sym-1262942"></a>

## Verse::VFunction::AppendToStringImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMFunction.h, строка 71 · prototype

```
AUTORTFM_DISABLE void Verse::VFunction::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262943"></a>

## Verse::VFunction::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMFunction.h, строка 73 · prototype

```
AUTORTFM_DISABLE void Verse::VFunction::SerializeLayout(FAllocationContext Context,VFunction * & This,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262944"></a>

## Verse::VFunction::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMFunction.h, строка 74 · prototype

```
AUTORTFM_DISABLE void Verse::VFunction::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1262945"></a>

## Verse::VFunction::VFunction

Source/Runtime/CoreUObject/Public/VerseVM/VVMFunction.h, строка 79 · function

```
AUTORTFM_DISABLE Verse::VFunction::VFunction(FAllocationContext Context,VValue InProcedure,VValue InSelf,VScope * InParentScope)
```

Границы Ctags · строки 79–85

```
84 Пустое тело функции.
```

<a id="sym-1262946"></a>

## Verse::FGlobalHeapCensusRoot::FGlobalHeapCensusRoot

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalHeapCensusRoot.h, строка 22 · prototype

```
Verse::FGlobalHeapCensusRoot::FGlobalHeapCensusRoot()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249234)

<a id="sym-1262947"></a>

## Verse::FGlobalHeapCensusRoot::ConductCensus

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalHeapCensusRoot.h, строка 24 · prototype

```
void Verse::FGlobalHeapCensusRoot::ConductCensus()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262948"></a>

## Verse::TGlobalHeapPtrImpl::TGlobalHeapPtrImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalHeapPtr.h, строка 21 · prototype

```
Verse::TGlobalHeapPtrImpl::TGlobalHeapPtrImpl()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1262949"></a>

## Verse::TGlobalHeapPtrImpl::TGlobalHeapPtrImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalHeapPtr.h, строка 23 · function

```
Verse::TGlobalHeapPtrImpl::TGlobalHeapPtrImpl(FAccessContext Context,typename TWriteBarrier<T>::TValue Value)
```

AST · строки 23–27

```
24 Инициализирует — : FGlobalHeapRoot() , TWriteBarrier<T>(Context, Value)
26 Пустое тело функции.
```

<a id="sym-1262950"></a>

## Verse::TGlobalHeapPtrImpl::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalHeapPtr.h, строка 29 · function

```
void Verse::TGlobalHeapPtrImpl::Visit(FMarkStackVisitor & Visitor)
```

Передаёт управление VisitImpl с аргументами Visitor. Сам вызов записан как отдельная инструкция.

AST · строки 29–29

```
29 Вызывает VisitImpl(Visitor)
```

<a id="sym-1262951"></a>

## Verse::TGlobalHeapPtrImpl::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalHeapPtr.h, строка 30 · function

```
void Verse::TGlobalHeapPtrImpl::Visit(FAbstractVisitor & Visitor)
```

Передаёт управление VisitImpl с аргументами Visitor. Сам вызов записан как отдельная инструкция.

AST · строки 30–30

```
30 Вызывает VisitImpl(Visitor)
```

<a id="sym-1262952"></a>

## Verse::TGlobalHeapPtrImpl::VisitImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalHeapPtr.h, строка 33 · function

```
void Verse::TGlobalHeapPtrImpl::VisitImpl(VisitorType & Visitor)
```

AST · строки 33–37

```
35 Объявляет — TWriteBarrier<T>& GlobalHeapPtr = *this;
36 Вызывает Visitor.Visit(GlobalHeapPtr, TEXT("GlobalHeapPtr"))
```

<a id="sym-1262953"></a>

## Verse::TGlobalHeapPtr::TGlobalHeapPtr

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalHeapPtr.h, строка 46 · prototype

```
Verse::TGlobalHeapPtr::TGlobalHeapPtr()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1262954"></a>

## Verse::TGlobalHeapPtr::TGlobalHeapPtr

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalHeapPtr.h, строка 48 · prototype

```
Verse::TGlobalHeapPtr::TGlobalHeapPtr(const TGlobalHeapPtr &)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1262955"></a>

## Verse::TGlobalHeapPtr::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalHeapPtr.h, строка 49 · prototype

```
TGlobalHeapPtr & Verse::TGlobalHeapPtr::operator =(const TGlobalHeapPtr &)
```

Явное объявление · строки 49–49

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1262956"></a>

## Verse::TGlobalHeapPtr::TGlobalHeapPtr

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalHeapPtr.h, строка 50 · prototype

```
Verse::TGlobalHeapPtr::TGlobalHeapPtr(TGlobalHeapPtr &&)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1262957"></a>

## Verse::TGlobalHeapPtr::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalHeapPtr.h, строка 51 · prototype

```
TGlobalHeapPtr & Verse::TGlobalHeapPtr::operator =(TGlobalHeapPtr &&)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1262958"></a>

## Verse::TGlobalHeapPtr::Set

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalHeapPtr.h, строка 53 · function

```
void Verse::TGlobalHeapPtr::Set(FAccessContext Context,TValue NewValue)
```

Передаёт управление Impl->Set с аргументами Context, NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает Impl->Set(Context, NewValue)
```

<a id="sym-1262959"></a>

## Verse::TGlobalHeapPtr::SetNonCellNorPlaceholder

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalHeapPtr.h, строка 59 · function

```
std::enable_if_t<bIsVValue,TResult> Verse::TGlobalHeapPtr::SetNonCellNorPlaceholder(VValue NewValue)
```

Передаёт управление Impl->SetNonCellNorPlaceholder с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Impl->SetNonCellNorPlaceholder(NewValue)
```

<a id="sym-1262960"></a>

## Verse::TGlobalHeapPtr::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalHeapPtr.h, строка 64 · function

```
TValue Verse::TGlobalHeapPtr::Get() const
```

Возвращает результат Impl->Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает Impl->Get()
```

<a id="sym-1262961"></a>

## Verse::TGlobalHeapPtr::operator ->

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalHeapPtr.h, строка 70 · function

```
std::enable_if_t<!bIsVValue,TResult> Verse::TGlobalHeapPtr::operator ->() const
```

Возвращает результат Impl->Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает Impl->Get()
```

<a id="sym-1262962"></a>

## Verse::TGlobalHeapPtr::operator *

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalHeapPtr.h, строка 73 · function

```
std::enable_if_t<!bIsVValue,TResult &> Verse::TGlobalHeapPtr::operator *() const
```

AST · строки 73–73

```
73 Возвращает *Impl->Get()
```

<a id="sym-1262963"></a>

## Verse::TGlobalHeapPtr::operator bool

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalHeapPtr.h, строка 75 · function

```
Verse::TGlobalHeapPtr::operator bool() const
```

Границы Ctags · строки 75–75

```
75 Возвращает !!Impl->Get()
```

<a id="sym-1262964"></a>

## Verse::FGlobalHeapRoot::FGlobalHeapRoot

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalHeapRoot.h, строка 20 · prototype

```
Verse::FGlobalHeapRoot::FGlobalHeapRoot()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249235)

<a id="sym-1262965"></a>

## Verse::FGlobalHeapRoot::~FGlobalHeapRoot

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalHeapRoot.h, строка 21 · prototype

```
Verse::FGlobalHeapRoot::~FGlobalHeapRoot()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1262966"></a>

## Verse::FGlobalHeapRoot::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalHeapRoot.h, строка 23 · prototype

```
void Verse::FGlobalHeapRoot::Visit(FMarkStackVisitor & Visitor)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262967"></a>

## Verse::FGlobalHeapRoot::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalHeapRoot.h, строка 24 · prototype

```
void Verse::FGlobalHeapRoot::Visit(FAbstractVisitor & Visitor)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1262968"></a>

## Verse::FGlobalTrivialEmergentTypePtr::FGlobalTrivialEmergentTypePtr

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalTrivialEmergentTypePtr.h, строка 18 · prototype

```
Verse::FGlobalTrivialEmergentTypePtr::FGlobalTrivialEmergentTypePtr()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1262969"></a>

## Verse::FGlobalTrivialEmergentTypePtr::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalTrivialEmergentTypePtr.h, строка 21 · function

```
AUTORTFM_DISABLE VEmergentType & Verse::FGlobalTrivialEmergentTypePtr::Get(FAllocationContext Context,VCppClassInfo * ClassInfo,bool bWithShape)
```

Границы Ctags · строки 21–33

```
23 Объявляет — VEmergentType* Result = EmergentType.load(std::memory_order_relaxed);
24 Вызывает std::atomic_signal_fence(std::memory_order_seq_cst)
25 Если (Result)
27   Возвращает *Result
29 Иначе
31   Возвращает GetSlow(Context, ClassInfo, bWithShape)
```

<a id="sym-1262970"></a>

## Verse::FGlobalTrivialEmergentTypePtr::GetSlow

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalTrivialEmergentTypePtr.h, строка 35 · prototype

```
AUTORTFM_DISABLE VEmergentType & Verse::FGlobalTrivialEmergentTypePtr::GetSlow(FAllocationContext Context,VCppClassInfo * ClassInfo,bool bWithShape)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 31](symbols-1263.md#sym-1262969)

<a id="sym-1262971"></a>

## Verse::TGlobalTrivialEmergentTypePtr::TGlobalTrivialEmergentTypePtr

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalTrivialEmergentTypePtr.h, строка 43 · prototype

```
Verse::TGlobalTrivialEmergentTypePtr::TGlobalTrivialEmergentTypePtr()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1262972"></a>

## Verse::TGlobalTrivialEmergentTypePtr::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMGlobalTrivialEmergentTypePtr.h, строка 45 · function

```
AUTORTFM_DISABLE VEmergentType & Verse::TGlobalTrivialEmergentTypePtr::Get(FAllocationContext Context,bool bWithShape=false)
```

Возвращает результат FGlobalTrivialEmergentTypePtr::Get с аргументами Context, ClassInfo, bWithShape. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 45–48

```
47 Возвращает FGlobalTrivialEmergentTypePtr::Get(Context, ClassInfo, bWithShape)
```

<a id="sym-1262973"></a>

## Verse::FHardHandshakeContext::FHardHandshakeContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMHardHandshakeContext.h, строка 19 · prototype

```
Verse::FHardHandshakeContext::FHardHandshakeContext(const FHardHandshakeContext &)
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1262974"></a>

## Verse::FHardHandshakeContext::GetStoppedContexts

Source/Runtime/CoreUObject/Public/VerseVM/VVMHardHandshakeContext.h, строка 21 · function

```
const TArray<FAccessContext> & Verse::FHardHandshakeContext::GetStoppedContexts()
```

Возвращает результат StoppedWorld->GetContexts без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 21–21

```
21 Возвращает StoppedWorld->GetContexts()
```

<a id="sym-1262975"></a>

## Verse::FHardHandshakeContext::FHardHandshakeContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMHardHandshakeContext.h, строка 26 · function

```
Verse::FHardHandshakeContext::FHardHandshakeContext(FContextImpl * Impl,FStoppedWorld * StoppedWorld)
```

AST · строки 26–30

```
27 Инициализирует — : FIOContext(Impl, EIsInHandshake::No) , StoppedWorld(StoppedWorld)
29 Пустое тело функции.
```

<a id="sym-1262976"></a>

## Verse::FHeap::Initialize

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 66 · prototype

```
AUTORTFM_DISABLE void Verse::FHeap::Initialize()
```

Комментарий исходника

```
Must call this before doing anything with the heap.
```

<a id="sym-1262977"></a>

## Verse::FHeap::Deinitialize

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 68 · prototype

```
void Verse::FHeap::Deinitialize()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249246)

<a id="sym-1262978"></a>

## Verse::FHeap::IsMarking

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 107 · function

```
bool Verse::FHeap::IsMarking()
```

Результат определяет оператор == для левого операнда State и правого операнда EState::Marking.

AST · строки 107–110

```
109 Возвращает State == EState::Marking
```

<a id="sym-1262979"></a>

## Verse::FHeap::IsDestroying

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 112 · function

```
bool Verse::FHeap::IsDestroying()
```

Результат определяет оператор == для левого операнда State и правого операнда EState::Destroying.

AST · строки 112–115

```
114 Возвращает State == EState::Destroying
```

<a id="sym-1262980"></a>

## Verse::FHeap::IsCollecting

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 117 · function

```
bool Verse::FHeap::IsCollecting()
```

Результат определяет оператор != для левого операнда State и правого операнда EState::Idle.

AST · строки 117–120

```
119 Возвращает State != EState::Idle
```

<a id="sym-1262981"></a>

## Verse::FHeap::GetWeakBarrierState

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 122 · function

```
EWeakBarrierState Verse::FHeap::GetWeakBarrierState()
```

AST · строки 122–125

```
124 Возвращает WeakBarrierState
```

<a id="sym-1262982"></a>

## Verse::FHeap::GetMarkBitWord

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 127 · function

```
std::atomic<uint32> * Verse::FHeap::GetMarkBitWord(const void * Ptr)
```

AST · строки 127–135

```
129 Объявляет — uintptr_t Address = reinterpret_cast<uintptr_t>(Ptr);
130 Объявляет — uintptr_t ChunkBase = Address & ~(static_cast<uintptr_t>(VERSE_HEAP_CHUNK_SIZE) - 1);
131 Объявляет — uintptr_t ChunkOffset = Address & (static_cast<uintptr_t>(VERSE_HEAP_CHUNK_SIZE) - 1);
132 Объявляет — uintptr_t BitIndex = ChunkOffset >> VERSE_HEAP_MIN_ALIGN_SHIFT;
133 Объявляет — uintptr_t WordIndex = BitIndex >> 5;
134 Возвращает reinterpret_cast<std::atomic<uint32>*>(ChunkBase) + WordIndex
```

<a id="sym-1262983"></a>

## Verse::FHeap::GetMarkBitIndex

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 137 · function

```
uint32 Verse::FHeap::GetMarkBitIndex(const void * Ptr)
```

AST · строки 137–142

```
139 Объявляет — uintptr_t Address = reinterpret_cast<uintptr_t>(Ptr);
140 Вызывает checkSlow(!(Address & (static_cast<uintptr_t>(VERSE_HEAP_MIN_ALIGN) - 1)))
141 Возвращает static_cast<uint32>(Address >> VERSE_HEAP_MIN_ALIGN_SHIFT)
```

<a id="sym-1262984"></a>

## Verse::FHeap::GetMarkBitMask

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 144 · function

```
uint32 Verse::FHeap::GetMarkBitMask(const void * Ptr)
```

AST · строки 144–147

```
146 Возвращает static_cast<uint32>(1) << (GetMarkBitIndex(Ptr) & 31)
```

<a id="sym-1262985"></a>

## Verse::FHeap::IsMarked

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 149 · function

```
bool Verse::FHeap::IsMarked(const void * Ptr)
```

AST · строки 149–154

```
151 Объявляет — std::atomic<uint32>* Word = GetMarkBitWord(Ptr);
152 Объявляет — uint32 Mask = GetMarkBitMask(Ptr);
153 Возвращает Word->load(std::memory_order_relaxed) & Mask
```

<a id="sym-1262986"></a>

## Verse::FHeap::EmergentTypePtrToOffset

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 156 · function

```
uint32 Verse::FHeap::EmergentTypePtrToOffset(const VEmergentType * EmergentType)
```

AST · строки 156–165

```
158 Объявляет — uint32 Offset = (BitCast<uint8*>(EmergentType) - BitCast<uint8*>(FHeap::EmergentTypeBase)) / FHeap::EmergentAlignment;
159 Вызывает checkf(EmergentType == EmergentTypeOffsetToPtr(Offset), TEXT("EmergentType could not be translated to an offset (pointer 0x%p, offset 0x%x => 0x%p)."), EmergentType, Offset, EmergentTypeOffsetToPtr(Offset))
164 Возвращает Offset
```

<a id="sym-1262987"></a>

## Verse::FHeap::EmergentTypeOffsetToPtr

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 167 · function

```
VEmergentType * Verse::FHeap::EmergentTypeOffsetToPtr(uint32 Offset)
```

AST · строки 167–170

```
169 Возвращает BitCast<VEmergentType*>(BitCast<uint8*>(FHeap::EmergentTypeBase) + static_cast<size_t>(Offset) * FHeap::EmergentAlignment)
```

<a id="sym-1262988"></a>

## Verse::FHeap::ReportAllocatedNativeBytes

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 172 · function

```
void Verse::FHeap::ReportAllocatedNativeBytes(ptrdiff_t Bytes)
```

AST · строки 172–179

```
174 Если (Bytes)
176   Обновляет LiveNativeBytes операцией += с static_cast<size_t>(Bytes)
177   Вызывает V_DIE_IF(static_cast<ptrdiff_t>(LiveNativeBytes) < 0)
```

<a id="sym-1262989"></a>

## Verse::FHeap::ReportDeallocatedNativeBytes

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 181 · function

```
void Verse::FHeap::ReportDeallocatedNativeBytes(size_t Bytes)
```

AST · строки 181–189

```
183 Если (Bytes)
185   Объявляет — size_t AllocatedBytes = static_cast<size_t>(-static_cast<ptrdiff_t>(Bytes));
186   Вызывает V_DIE_IF(AllocatedBytes == Bytes)
187   Вызывает ReportAllocatedNativeBytes(AllocatedBytes)
```

<a id="sym-1262990"></a>

## Verse::FHeap::GetLiveNativeBytes

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 191 · function

```
size_t Verse::FHeap::GetLiveNativeBytes()
```

AST · строки 191–194

```
193 Возвращает LiveNativeBytes
```

<a id="sym-1262991"></a>

## Verse::FHeap::StartCollectingIfNotCollecting

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 209 · prototype

```
FCollectionCycleRequest Verse::FHeap::StartCollectingIfNotCollecting()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249274)

Комментарий исходника

```
If a collection cycle is going right now, then do nothing except return a request object that
allows us to wait for when it's done.

If a collection cycle is not going right now, then start one, and return a request object that
allows us to wait for when it's done.

The fact that this won't start a GC cycle if one is already going is quite significant. GC
cycles float garbage: anything allocated in this cycle will not be freed in this cycle. So, if
you create some garbage, call this function, and then wait, then you're not guaranteed that the
garbage you created will be deleted. It might float!

This function forms the basis of GC triggers. If you want to trigger GC when there is too much
of something (like live bytes in the heap), then use this.
```

<a id="sym-1262992"></a>

## Verse::FHeap::RequestFreshCollectionCycle

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 227 · prototype

```
FCollectionCycleRequest Verse::FHeap::RequestFreshCollectionCycle()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249275)

Комментарий исходника

```
If a collection cycle is going right now, then request another collection cycle to start
immediately after this one. Note that this cycle might be unique to us, since if multiple calls
happen to this function within a cycle, then they'll all request the same fresh cycle.

If a collection cycle is not going right now, then start one.

Either way, return a request object that allows us to wait for the cycle we started.

The point of this function is that it allows you to handle floating garbage. If you allocate
some garbage, call this function, and then wait, then you're guaranteed that the garbage you
created will get collected. It may float in the *current* cycle (if there was one), but it
cannot possibly float in the fresh cycle that this requested.

Hence this function forms the basis of STW "GC now" equivalents. Like, if you wanted to
"synchronously GC" in a concurrent GC, then that means calling this function and then waiting
for the request.
```

<a id="sym-1262993"></a>

## Verse::FHeap::GetCompletedCycleVersion

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 229 · function

```
uint64 Verse::FHeap::GetCompletedCycleVersion()
```

AST · строки 229–232

```
231 Возвращает CompletedCycleVersion
```

<a id="sym-1262994"></a>

## Verse::FHeap::EnableExternalControl

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 236 · prototype

```
void Verse::FHeap::EnableExternalControl(FIOContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249280)

Комментарий исходника

```
Request that the collector allow external control. This will crash if the GC is already externally
controlled.
```

<a id="sym-1262995"></a>

## Verse::FHeap::DisableExternalControl

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 239 · prototype

```
void Verse::FHeap::DisableExternalControl()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249281)

Комментарий исходника

```
Disable external control.
```

<a id="sym-1262996"></a>

## Verse::FHeap::IsExternallyControlled

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 241 · function

```
bool Verse::FHeap::IsExternallyControlled()
```

AST · строки 241–244

```
243 Возвращает bIsExternallyControlled
```

<a id="sym-1262997"></a>

## Verse::FHeap::IsGCStartPendingExternalSignal

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 246 · prototype

```
bool Verse::FHeap::IsGCStartPendingExternalSignal()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249283)

<a id="sym-1262998"></a>

## Verse::FHeap::ExternallySynchronouslyStartGC

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 247 · prototype

```
void Verse::FHeap::ExternallySynchronouslyStartGC(FIOContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249284)

<a id="sym-1262999"></a>

## Verse::FHeap::IsGCTerminationPendingExternalSignal

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 254 · prototype

```
bool Verse::FHeap::IsGCTerminationPendingExternalSignal(FIOContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249286)

Комментарий исходника

```
To be called from an external control system: Check if the GC wants to terminate. This means that the
Verse GC has no more objects to mark. If the Verse GC has no more objects to mark, and other GCs in
the system also have no more objects to mark, then it's safe to permit GC termination.

This can only be called if the GC is marking. Otherwise it crashes.
```

<a id="sym-1263000"></a>

## Verse::FHeap::ExternallySynchronouslyTerminateGC

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 261 · prototype

```
void Verse::FHeap::ExternallySynchronouslyTerminateGC(FIOContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249289)

Комментарий исходника

```
To be called from an external control system: Permit the GC to terminate. This crashes if the Verse
GC is not pending termination.

NOTE: It's only safe to use this if there is no concurrent mutator activity while you're trying to do
this.
```

