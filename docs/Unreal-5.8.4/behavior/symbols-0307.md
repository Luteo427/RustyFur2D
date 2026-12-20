# Записи 306001–307000

[По модулям](README.md) · [Предыдущий том](symbols-0306.md) · [Следующий том](symbols-0308.md)

<a id="sym-306001"></a>

## PlainProps::BindInnerLeaf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 421 · function

```
FMemberBindType PlainProps::BindInnerLeaf(FOptionalInnerId & OutId,FMemberSpec & OutSpec,FUnpackedLeafType Leaf,FOptionalEnumId Id)
```

AST · строки 421–426

```
423 Записывает в OutId значение ToOptionalInner(Id)
424 Записывает в OutSpec значение FMemberSpec(Leaf, Id)
425 Возвращает FMemberBindType(Leaf)
```

<a id="sym-306002"></a>

## PlainProps::BindInnermostType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 429 · function

```
FMemberBindType PlainProps::BindInnermostType(FOptionalInnerId & OutBindId,FMemberSpec & OutSpec)
```

AST · строки 429–432

```
431 Возвращает BindInnerStruct(OutBindId, OutSpec, GetStructBothId<Ids, Struct>())
```

<a id="sym-306003"></a>

## PlainProps::BindInnermostType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 435 · function

```
FMemberBindType PlainProps::BindInnermostType(FOptionalInnerId & OutId,FMemberSpec & OutSpec)
```

Возвращает результат BindInnerLeaf с аргументами OutId, OutSpec, ReflectArithmetic<Type>, NoId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает BindInnerLeaf(OutId, OutSpec, ReflectArithmetic<Type>, NoId)
```

<a id="sym-306004"></a>

## PlainProps::BindInnermostType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 441 · function

```
FMemberBindType PlainProps::BindInnermostType(FOptionalInnerId & OutId,FMemberSpec & OutSpec)
```

AST · строки 441–444

```
443 Возвращает BindInnerLeaf(OutId, OutSpec, ReflectEnum<Enum>, GetEnumId<Ids, Enum>())
```

<a id="sym-306005"></a>

## PlainProps::CountRangeBindings

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 447 · function

```
uint32 PlainProps::CountRangeBindings()
```

AST · строки 447–451

```
449 Операция — using InnerBinding = RangeBind<typename RangeBinding::ItemType>;
450 Возвращает 1 + CountRangeBindings<InnerBinding>()
```

<a id="sym-306006"></a>

## PlainProps::CountRangeBindings

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 454 · function

```
uint32 PlainProps::CountRangeBindings()
```

AST · строки 454–457

```
456 Возвращает 0
```

<a id="sym-306007"></a>

## PlainProps::GetRangeBindings

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 473 · function

```
TConstArrayView<FRangeBinding> PlainProps::GetRangeBindings()
```

AST с фрагментами · строки 473–511

```
475 Операция — struct FOnce { FOnce(FAnsiStringView RangeBindName) : Instance(Ids::IndexTypename(RangeBindName)) , Binding(Instance, RangeSizeOf(typename RangeBinding::SizeType{})) {} RangeBinding Instance; FRangeBinding Binding; }
485 Если (N == 1)
487   Объявляет — static FOnce Static(ToAnsiView(RangeBinding::BindName));
488   Возвращает MakeArrayView(&Static.Binding, N)
490 Иначе
492   Операция — using InnerType = typename RangeBinding::ItemType;
493   Операция — using InnerRangeBinding = RangeBind<InnerType>;
495   Операция — struct FNestedOnce : FOnce { FNestedOnce() : FOnce(ToAnsiView(InnerRangeBinding::BindName)) { FMemory::Memcpy(NestedBindings, GetRangeBindings<InnerRangeBinding, Ids, N - 1>().GetData(), sizeof(NestedBindings)); } uint8 NestedBindings[sizeof(FRangeBinding) * (N - 1)] = {}; }
505   Операция — static_assert(std::is_trivially_destructible_v<FRangeBinding>);
506   Операция — static_assert(offsetof(FNestedOnce, Binding) + sizeof(FRangeBinding) == offsetof(FNestedOnce, NestedBindings));
508   Объявляет — static FNestedOnce Static;
509   Возвращает MakeArrayView(&Static.Binding, N)
```

<a id="sym-306008"></a>

## PlainProps::GetRangeBindings::FOnce::FOnce

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 477 · function

```
PlainProps::GetRangeBindings::FOnce::FOnce(FAnsiStringView RangeBindName)
```

AST · строки 477–480

```
478 Инициализирует — : Instance(Ids::IndexTypename(RangeBindName)) , Binding(Instance, RangeSizeOf(typename RangeBinding::SizeType{}))
480 Пустое тело функции.
```

<a id="sym-306009"></a>

## PlainProps::GetRangeBindings::FNestedOnce::FNestedOnce

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 497 · function

```
PlainProps::GetRangeBindings::FNestedOnce::FNestedOnce()
```

AST · строки 497–501

```
498 Инициализирует — : FOnce(ToAnsiView(InnerRangeBinding::BindName))
500 Вызывает FMemory::Memcpy(NestedBindings, GetRangeBindings<InnerRangeBinding, Ids, N - 1>().GetData(), sizeof(NestedBindings))
```

<a id="sym-306010"></a>

## PlainProps::BindMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 514 · function

```
FMemberBinding PlainProps::BindMember(uint64 Offset,FMemberSpec & OutSpec)
```

AST · строки 514–519

```
516 Объявляет — FMemberBinding Out(Offset);
517 Записывает в Out.InnermostType значение BindInnermostType<Type, typename Runtime::Ids>(Out.InnermostId, OutSpec)
518 Возвращает Out
```

<a id="sym-306011"></a>

## PlainProps::BindMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 522 · function

```
FMemberBinding PlainProps::BindMember(uint64 Offset,FMemberSpec & OutSpec)
```

AST · строки 522–567

```
524 Операция — using Ids = typename Runtime::Ids;
525 Операция — using CustomBinding = typename Runtime::template CustomBindings<Type>::Type;
527 Объявляет — FMemberBinding Out(Offset);
528 Если (!std::is_void_v<CustomBinding>)
530   Объявляет — FBothStructId Both;
531   Если (TExternallyBound<Type, Runtime>::value)
533     Операция — using Typename = typename TCustomTypename<CustomBinding>::Type;
534     Записывает в Both значение IndexStructBothId<Ids, Typename>()
535     Вызывает check(Runtime::GetCustoms().FindStruct(Both.BindId) != nullptr)
537   Иначе
539     Записывает в Both значение BindCustomStructOnce<Type, CustomBinding, Runtime>()
541   Записывает в Out.InnermostType значение BindInnerStruct(Out.InnermostId, OutSpec, Both)
543 Иначе
545   Операция — using RangeBinding = RangeBind<Type>;
546   Если (!std::is_void_v<RangeBinding>)
548     Объявляет — constexpr uint32 NumRangeBindings = CountRangeBindings<RangeBinding>();
549     Операция — using InnermostType = typename TInnermostType<RangeBinding, NumRangeBindings>::Type;
551     Записывает в Out.RangeBindings значение GetRangeBindings<RangeBinding, Ids, NumRangeBindings>()
552     Записывает в Out.InnermostType значение BindInnermostType<InnermostType, Ids>(Out.InnermostId, OutSpec)
554     Перебор — for (FRangeBinding Range : Out.RangeBindings)
556       Вызывает OutSpec.RangeWrap(Range.GetSizeType())
559   Иначе
561     Объявляет — FBothStructId Both = GetStructBothId<typename Runtime::Ids, Type>();
562     Записывает в Out.InnermostType значение BindInnerStruct(Out.InnermostId, OutSpec, Both)
566 Возвращает Out
```

<a id="sym-306012"></a>

## PlainProps::DeclareNativeEnum

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 572 · function

```
FEnumId PlainProps::DeclareNativeEnum(FEnumDeclarations & Out,ELeafWidth Width)
```

AST · строки 572–589

```
574 Операция — using Ctti = CttiOf<Enum>;
576 Операция — using UnsignedUnderlyingType = std::make_unsigned_t<std::underlying_type_t<typename Ctti::Type>>;
578 Объявляет — FType Type = IndexEnumName<Ids, Enum>();
579 Объявляет — FEnumId Id = Ids::IndexEnum(Type);
580 Объявляет — FEnumerator Enumerators[Ctti::NumEnumerators];
581 Перебор — for (FEnumerator& Enumerator : Enumerators)
583   Записывает в Enumerator.Name значение Ids::IndexName(ToAnsiView(Ctti::Names[&Enumerator - Enumerators]))
584   Записывает в Enumerator.Constant значение static_cast<uint64>(static_cast<UnsignedUnderlyingType>(Ctti::Constants[&Enumerator - Enumerators]))
586 Вызывает Out.Declare(Id, Type, Mode, Width, Enumerators, EEnumAliases::Fail)
588 Возвращает Id
```

<a id="sym-306013"></a>

## PlainProps::BindNativeStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 594 · function

```
void PlainProps::BindNativeStruct(FSchemaBindings & Out,FBothStructId Both,EMemberPresence Occupancy)
```

AST · строки 594–624

```
596 Операция — using Ids = Runtime::Ids;
597 Операция — using SuperType = typename Ctti::Super;
598 Объявляет — FOptionalDeclId SuperId;
599 Если (!std::is_void_v<SuperType>)
601   Записывает в SuperId значение GetStructDeclId<Ids, SuperType>()
604 Если (Ctti::NumVars)
606   Объявляет — FMemberId MemberNames[Ctti::NumVars];
607   Объявляет — FMemberSpec MemberTypes[Ctti::NumVars];
608   Объявляет — FMemberBinding MemberBindings[Ctti::NumVars];
609   Вызывает ForEachVar<Ctti>([&]<class Var>() { MemberNames[Var::Index] = Ids::IndexMember(Var::Name); FMemberSpec& OutSpec = MemberTypes[Var::Index]; MemberBindings[Var::Index] = BindMember<typename Var::Type, Runtime>(Var::Offset, OutSpec); })
616   Объявляет — const FStructSpec Spec = { Both.DeclId, SuperId, /* no CTTI version yet */ 0, Occupancy, MemberNames, MemberTypes };
617   Вызывает Out.BindStruct(Both.BindId, MemberBindings, Spec)
619 Иначе
621   Объявляет — const FStructSpec Spec = { Both.DeclId, SuperId, /* no CTTI version yet */ 0, Occupancy, {}, {} };
622   Вызывает Out.BindStruct(Both.BindId, {}, Spec)
```

<a id="sym-306014"></a>

## PlainProps::BindAuxMembers

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBindCtti.h, строка 636 · function

```
TStaticArray<FAuxMember,Ctti::NumVars> PlainProps::BindAuxMembers()
```

AST · строки 636–648

```
638 Операция — static_assert(std::is_void_v<typename Ctti::Super>, "Inheritance support unimplemented");
640 Объявляет — TStaticArray<FAuxMember, Ctti::NumVars> Out;
641 Вызывает ForEachVar<Ctti>([&]<class Var>() { FAuxMember& Aux = Out[Var::Index]; Aux.Name = Runtime::Ids::IndexMember(Var::Name); Aux.Binding = BindMember<typename Var::Type, Runtime>(Var::Offset, /* out */ Aux.Spec); })
647 Возвращает Out
```

<a id="sym-306015"></a>

## PlainProps::FScratchAllocator::AllocateInNewPage

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 39 · prototype

```
uint8 * PlainProps::FScratchAllocator::AllocateInNewPage(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-0305.md#sym-304372)

<a id="sym-306016"></a>

## PlainProps::FScratchAllocator::UE_NONCOPYABLE

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 42 · prototype

```
PlainProps::FScratchAllocator::UE_NONCOPYABLE(FScratchAllocator)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-306017"></a>

## PlainProps::FScratchAllocator::FScratchAllocator

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 43 · prototype

```
PlainProps::FScratchAllocator::FScratchAllocator()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-306018"></a>

## PlainProps::FScratchAllocator::~FScratchAllocator

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 44 · function

```
PlainProps::FScratchAllocator::~FScratchAllocator()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает Reset()
```

<a id="sym-306019"></a>

## PlainProps::FScratchAllocator::Allocate

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 46 · function

```
void * PlainProps::FScratchAllocator::Allocate(SIZE_T Size,uint32 Alignment)
```

AST · строки 46–56

```
48 Объявляет — uint8* Out = Align(Cursor, Alignment);
49 Если (Out + Size <= PageEnd)
51   Записывает в Cursor значение Out + Size
52   Возвращает Out
55 Возвращает AllocateInNewPage(Size, Alignment)
```

<a id="sym-306020"></a>

## PlainProps::FScratchAllocator::AllocateZeroed

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 58 · function

```
void * PlainProps::FScratchAllocator::AllocateZeroed(SIZE_T Size,uint32 Alignment)
```

AST · строки 58–63

```
60 Объявляет — void* Out = Allocate(Size, Alignment);
61 Вызывает FMemory::Memzero(Out, Size)
62 Возвращает Out
```

<a id="sym-306021"></a>

## PlainProps::FScratchAllocator::AllocateArray

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 66 · function

```
T * PlainProps::FScratchAllocator::AllocateArray(uint64 Num,Ts...ConstructorParams)
```

AST · строки 66–74

```
68 Объявляет — T* Out = static_cast<T*>(Allocate(Num * sizeof(T), alignof(T)));
69 Цикл — for (uint64 Idx = 0; Idx < Num; ++Idx)
71   Операция — new (Out + Idx) T(ConstructorParams...)
73 Возвращает Out
```

<a id="sym-306022"></a>

## PlainProps::FScratchAllocator::CloneArray

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 77 · function

```
T * PlainProps::FScratchAllocator::CloneArray(uint64 Num,const T * In)
```

AST · строки 77–85

```
79 Объявляет — T* Out = static_cast<T*>(Allocate(Num * sizeof(T), alignof(T)));
80 Цикл — for (uint64 Idx = 0; Idx < Num; ++Idx)
82   Операция — new (Out + Idx) T(In[Idx])
84 Возвращает Out
```

<a id="sym-306023"></a>

## PlainProps::FScratchAllocator::Reset

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 87 · prototype

```
void PlainProps::FScratchAllocator::Reset()
```

[Разбор связанной реализации](symbols-0305.md#sym-304373)

<a id="sym-306024"></a>

## PlainProps::FMemberSchema::GetInnerRangeTypes

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 100 · function

```
TConstArrayView<FMemberType> PlainProps::FMemberSchema::GetInnerRangeTypes() const
```

Возвращает результат MakeArrayView с аргументами NestedRangeTypes ? NestedRangeTypes : &InnerRangeType, NumInnerRanges. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает MakeArrayView(NestedRangeTypes ? NestedRangeTypes : &InnerRangeType, NumInnerRanges)
```

<a id="sym-306025"></a>

## PlainProps::FMemberSchema::GetInnermostType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 105 · function

```
FMemberType PlainProps::FMemberSchema::GetInnermostType() const
```

AST · строки 105–108

```
107 Возвращает NumInnerRanges ? GetInnerRangeTypes().Last() : Type
```

<a id="sym-306026"></a>

## PlainProps::FMemberSchema::EditInnermostType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 110 · prototype

```
FMemberType & PlainProps::FMemberSchema::EditInnermostType(FScratchAllocator & Scratch)
```

[Разбор связанной реализации](symbols-0305.md#sym-304374)

<a id="sym-306027"></a>

## PlainProps::FMemberSchema::CheckInvariants

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 112 · function

```
void PlainProps::FMemberSchema::CheckInvariants()
```

AST · строки 112–116

```
114 Вызывает check(Type.IsRange() == !!NumInnerRanges)
115 Вызывает check(!!NestedRangeTypes == (NumInnerRanges > 1))
```

<a id="sym-306028"></a>

## PlainProps::operator ==

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 119 · function

```
bool PlainProps::operator ==(FMemberSchema A,FMemberSchema B)
```

AST · строки 119–127

```
121 Если (FMemory::Memcmp(&A, &B, sizeof(FMemberSchema)) == 0)
123   Возвращает true
126 Возвращает A.Type == B.Type && A.InnerSchema == B.InnerSchema && Algo::Compare(A.GetInnerRangeTypes(), B.GetInnerRangeTypes())
```

<a id="sym-306029"></a>

## PlainProps::Normalize

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 131 · function

```
T PlainProps::Normalize(T Value)
```

AST · строки 131–131

```
131 Возвращает Value
```

<a id="sym-306030"></a>

## PlainProps::Normalize

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 132 · function

```
float PlainProps::Normalize(float Value)
```

AST · строки 132–132

```
132 Возвращает Value
```

<a id="sym-306031"></a>

## PlainProps::Normalize

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 133 · function

```
double PlainProps::Normalize(double Value)
```

AST · строки 133–133

```
133 Возвращает Value
```

<a id="sym-306032"></a>

## PlainProps::ValueCast

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 137 · function

```
uint64 PlainProps::ValueCast(bool Value)
```

AST · строки 137–137

```
137 Возвращает static_cast<uint64>(Value)
```

<a id="sym-306033"></a>

## PlainProps::ValueCast

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 138 · function

```
uint64 PlainProps::ValueCast(int8 Value)
```

AST · строки 138–138

```
138 Возвращает static_cast<uint8>(Value)
```

<a id="sym-306034"></a>

## PlainProps::ValueCast

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 139 · function

```
uint64 PlainProps::ValueCast(int16 Value)
```

AST · строки 139–139

```
139 Возвращает static_cast<uint16>(Value)
```

<a id="sym-306035"></a>

## PlainProps::ValueCast

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 140 · function

```
uint64 PlainProps::ValueCast(int32 Value)
```

AST · строки 140–140

```
140 Возвращает static_cast<uint32>(Value)
```

<a id="sym-306036"></a>

## PlainProps::ValueCast

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 141 · function

```
uint64 PlainProps::ValueCast(int64 Value)
```

AST · строки 141–141

```
141 Возвращает static_cast<uint64>(Value)
```

<a id="sym-306037"></a>

## PlainProps::ValueCast

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 142 · function

```
uint64 PlainProps::ValueCast(uint8 Value)
```

AST · строки 142–142

```
142 Возвращает Value
```

<a id="sym-306038"></a>

## PlainProps::ValueCast

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 143 · function

```
uint64 PlainProps::ValueCast(uint16 Value)
```

AST · строки 143–143

```
143 Возвращает Value
```

<a id="sym-306039"></a>

## PlainProps::ValueCast

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 144 · function

```
uint64 PlainProps::ValueCast(uint32 Value)
```

AST · строки 144–144

```
144 Возвращает Value
```

<a id="sym-306040"></a>

## PlainProps::ValueCast

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 145 · function

```
uint64 PlainProps::ValueCast(uint64 Value)
```

AST · строки 145–145

```
145 Возвращает Value
```

<a id="sym-306041"></a>

## PlainProps::ValueCast

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 146 · prototype

```
uint64 PlainProps::ValueCast(float Value)
```

[Разбор связанной реализации](symbols-0305.md#sym-304389)

<a id="sym-306042"></a>

## PlainProps::ValueCast

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 147 · prototype

```
uint64 PlainProps::ValueCast(double Value)
```

[Разбор связанной реализации](symbols-0305.md#sym-304390)

<a id="sym-306043"></a>

## PlainProps::ValueCast

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 148 · function

```
uint64 PlainProps::ValueCast(char8_t Value)
```

AST · строки 148–148

```
148 Возвращает static_cast<uint8>(Value)
```

<a id="sym-306044"></a>

## PlainProps::ValueCast

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 149 · function

```
uint64 PlainProps::ValueCast(char16_t Value)
```

AST · строки 149–149

```
149 Возвращает static_cast<uint16>(Value)
```

<a id="sym-306045"></a>

## PlainProps::ValueCast

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 150 · function

```
uint64 PlainProps::ValueCast(char32_t Value)
```

AST · строки 150–150

```
150 Возвращает static_cast<uint32>(Value)
```

<a id="sym-306046"></a>

## PlainProps::MakeLeafRangeSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 161 · function

```
FMemberSchema PlainProps::MakeLeafRangeSchema(ESizeType MaxSize)
```

AST · строки 161–164

```
163 Возвращает { FMemberType(MaxSize), ReflectArithmetic<T>.Pack(), 1, NoId, nullptr }
```

<a id="sym-306047"></a>

## PlainProps::MakeLeafRangeSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 167 · function

```
FMemberSchema PlainProps::MakeLeafRangeSchema()
```

AST · строки 167–170

```
169 Возвращает MakeLeafRangeSchema<T>(RangeSizeOf(SizeType{}))
```

<a id="sym-306048"></a>

## PlainProps::MakeHexRangeSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 173 · function

```
FMemberSchema PlainProps::MakeHexRangeSchema(ESizeType MaxSize)
```

AST · строки 173–176

```
175 Возвращает { FMemberType(MaxSize), FMemberType(ELeafType::Hex, ReflectArithmetic<T>.Width), 1, NoId, nullptr }
```

<a id="sym-306049"></a>

## PlainProps::MakeEnumRangeSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 179 · function

```
FMemberSchema PlainProps::MakeEnumRangeSchema(FEnumId Id,ESizeType MaxSize)
```

AST · строки 179–182

```
181 Возвращает { FMemberType(MaxSize), ReflectEnum<T>.Pack(), 1, FInnerId(Id), nullptr }
```

<a id="sym-306050"></a>

## PlainProps::MakeEnumRangeSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 185 · function

```
FMemberSchema PlainProps::MakeEnumRangeSchema(FEnumId Id)
```

AST · строки 185–188

```
187 Возвращает MakeEnumRangeSchema<T>(Id, RangeSizeOf(SizeType{}))
```

<a id="sym-306051"></a>

## PlainProps::MakeEnumRangeSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 191 · function

```
FMemberSchema PlainProps::MakeEnumRangeSchema(FEnumId Id,ESizeType MaxSize)
```

AST · строки 191–194

```
193 Возвращает { FMemberType(MaxSize), FMemberType(ELeafType::Enum, ReflectArithmetic<T>.Width), 1, FInnerId(Id), nullptr }
```

<a id="sym-306052"></a>

## PlainProps::MakeStructRangeSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 201 · function

```
FMemberSchema PlainProps::MakeStructRangeSchema(ESizeType SizeType,FStructId Id)
```

AST · строки 201–204

```
203 Возвращает { FMemberType(SizeType), DefaultStructType, 1, FInnerId(Id), nullptr }
```

<a id="sym-306053"></a>

## PlainProps::MakeDynamicStructRangeSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 206 · function

```
FMemberSchema PlainProps::MakeDynamicStructRangeSchema(ESizeType SizeType)
```

AST · строки 206–209

```
208 Возвращает { FMemberType(SizeType), DynamicStructType, 1, NoId, nullptr }
```

<a id="sym-306054"></a>

## PlainProps::MakeNestedRangeSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 211 · prototype

```
FMemberSchema PlainProps::MakeNestedRangeSchema(FScratchAllocator & Scratch,ESizeType SizeType,FMemberSchema InnerRangeSchema)
```

[Разбор связанной реализации](symbols-0305.md#sym-304377)

<a id="sym-306055"></a>

## PlainProps::CloneLeaves

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 215 · prototype

```
FBuiltRange * PlainProps::CloneLeaves(FScratchAllocator & Scratch,uint64 Num,const void * Data,SIZE_T LeafSize)
```

[Разбор связанной реализации](symbols-0305.md#sym-304378)

<a id="sym-306056"></a>

## PlainProps::BuildLeafRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 218 · function

```
FTypedRange PlainProps::BuildLeafRange(FScratchAllocator & Scratch,ESizeType SizeType,const T * Values,uint64 Num)
```

AST · строки 218–222

```
221 Возвращает { MakeLeafRangeSchema<T>(SizeType), CloneLeaves(Scratch, Num, Values, sizeof(T)) }
```

<a id="sym-306057"></a>

## PlainProps::BuildLeafRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 225 · function

```
FTypedRange PlainProps::BuildLeafRange(FScratchAllocator & Scratch,const T * Values,SizeType Num)
```

AST · строки 225–228

```
227 Возвращает BuildLeafRange(Scratch, RangeSizeOf(SizeType{}), Values, Num)
```

<a id="sym-306058"></a>

## PlainProps::BuildLeafRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 231 · function

```
FTypedRange PlainProps::BuildLeafRange(FScratchAllocator & Scratch,ESizeType SizeType,TConstArrayView<T> Values)
```

AST · строки 231–234

```
233 Возвращает BuildLeafRange(Scratch, SizeType, Values.GetData(), Values.Num())
```

<a id="sym-306059"></a>

## PlainProps::BuildLeafRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 237 · function

```
FTypedRange PlainProps::BuildLeafRange(FScratchAllocator & Scratch,TConstArrayView<T,SizeType> Values)
```

AST · строки 237–240

```
239 Возвращает BuildLeafRange(Scratch, RangeSizeOf(SizeType{}), Values.GetData(), Values.Num())
```

<a id="sym-306060"></a>

## PlainProps::BuildHexRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 243 · function

```
FTypedRange PlainProps::BuildHexRange(FScratchAllocator & Scratch,TConstArrayView<T,SizeType> Values)
```

AST · строки 243–246

```
245 Возвращает { MakeHexRangeSchema<T>(RangeSizeOf(SizeType{})), CloneLeaves(Scratch, Values.Num(), Values.GetData(), sizeof(T)) }
```

<a id="sym-306061"></a>

## PlainProps::BuildHexRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 249 · function

```
FTypedRange PlainProps::BuildHexRange(FScratchAllocator & Scratch,ESizeType SizeType,TConstArrayView<T> Values)
```

AST · строки 249–252

```
251 Возвращает { MakeHexRangeSchema<T>(SizeType), CloneLeaves(Scratch, Values.Num(), Values.GetData(), sizeof(T)) }
```

<a id="sym-306062"></a>

## PlainProps::BuildEnumRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 255 · function

```
FTypedRange PlainProps::BuildEnumRange(FScratchAllocator & Scratch,FEnumId Enum,TConstArrayView<T,SizeType> Values)
```

AST · строки 255–258

```
257 Возвращает { MakeEnumRangeSchema<T, SizeType>(Enum), CloneLeaves(Scratch, Values.Num(), Values.GetData(), sizeof(T)) }
```

<a id="sym-306063"></a>

## PlainProps::BuildEnumRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 261 · function

```
FTypedRange PlainProps::BuildEnumRange(FScratchAllocator & Scratch,FEnumId Enum,ESizeType SizeType,TConstArrayView<T> Values)
```

AST · строки 261–264

```
263 Возвращает { MakeEnumRangeSchema<T>(Enum, SizeType), CloneLeaves(Scratch, Values.Num(), Values.GetData(), sizeof(T)) }
```

<a id="sym-306064"></a>

## PlainProps::MakeStructRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 266 · function

```
FTypedRange PlainProps::MakeStructRange(FStructId Id,ESizeType SizeType,FBuiltRange * Values)
```

AST · строки 266–269

```
268 Возвращает { MakeStructRangeSchema(SizeType, Id), Values }
```

<a id="sym-306065"></a>

## PlainProps::FBuiltMember::FBuiltMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 288 · function

```
PlainProps::FBuiltMember::FBuiltMember(FMemberId InName,FTypedValue In)
```

AST · строки 288–288

```
288 Инициализирует — : FBuiltMember(InName, In.Schema, In.Value)
288 Пустое тело функции.
```

<a id="sym-306066"></a>

## PlainProps::FBuiltMember::FBuiltMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 289 · function

```
PlainProps::FBuiltMember::FBuiltMember(FOptionalMemberId N,FMemberSchema S,FBuiltValue V)
```

AST · строки 289–289

```
289 Инициализирует — : Name(N), Schema(MoveTemp(S)), Value(V)
289 Пустое тело функции.
```

<a id="sym-306067"></a>

## PlainProps::FBuiltMember::FBuiltMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 290 · prototype

```
PlainProps::FBuiltMember::FBuiltMember(FMemberId Name,FUnpackedLeafType Leaf,FOptionalEnumId Id,uint64 Value)
```

[Разбор связанной реализации](symbols-0305.md#sym-304392)

<a id="sym-306068"></a>

## PlainProps::FBuiltMember::FBuiltMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 291 · prototype

```
PlainProps::FBuiltMember::FBuiltMember(FMemberId Name,FTypedRange Range)
```

[Разбор связанной реализации](symbols-0305.md#sym-304393)

<a id="sym-306069"></a>

## PlainProps::FBuiltMember::FBuiltMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 292 · prototype

```
PlainProps::FBuiltMember::FBuiltMember(FMemberId Name,FStructId Id,FBuiltStruct * Value)
```

[Разбор связанной реализации](symbols-0305.md#sym-304394)

<a id="sym-306070"></a>

## PlainProps::FBuiltMember::MakeSuper

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 293 · prototype

```
FBuiltMember PlainProps::FBuiltMember::MakeSuper(FStructId Id,FBuiltStruct * Value)
```

[Разбор связанной реализации](symbols-0305.md#sym-304395)

<a id="sym-306071"></a>

## PlainProps::FMemberBuilder::Add

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 307 · function

```
void PlainProps::FMemberBuilder::Add(FMemberId Name,T Value)
```

AST · строки 307–310

```
309 Вызывает AddLeaf(Name, ReflectArithmetic<T>, NoId, ValueCast(Value))
```

<a id="sym-306072"></a>

## PlainProps::FMemberBuilder::AddEnum

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 313 · function

```
void PlainProps::FMemberBuilder::AddEnum(FMemberId Name,FEnumId Id,T Value)
```

AST · строки 313–316

```
315 Вызывает AddLeaf(Name, ReflectEnum<T>, ToOptional(Id), ValueCast(static_cast<__underlying_type(T)>(Value)))
```

<a id="sym-306073"></a>

## PlainProps::FMemberBuilder::AddEnum

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 319 · function

```
void PlainProps::FMemberBuilder::AddEnum(FMemberId Name,FEnumId Id,T Value)
```

AST · строки 319–322

```
321 Вызывает AddLeaf(Name, {ELeafType::Enum, ReflectArithmetic<T>.Width}, ToOptional(Id), Value)
```

<a id="sym-306074"></a>

## PlainProps::FMemberBuilder::AddHex

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 325 · function

```
void PlainProps::FMemberBuilder::AddHex(FMemberId Name,T Value)
```

Передаёт управление AddLeaf с аргументами Name, {ELeafType::Hex, ReflectArithmetic<T>.Width}, NoId, Value. Сам вызов записан как отдельная инструкция.

AST · строки 325–328

```
327 Вызывает AddLeaf(Name, {ELeafType::Hex, ReflectArithmetic<T>.Width}, NoId, Value)
```

<a id="sym-306075"></a>

## PlainProps::FMemberBuilder::AddLeaf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 330 · function

```
void PlainProps::FMemberBuilder::AddLeaf(FMemberId Name,FUnpackedLeafType Leaf,FOptionalEnumId Enum,uint64 Value)
```

Передаёт управление Members.Emplace с аргументами Name, Leaf, Enum, Value. Сам вызов записан как отдельная инструкция.

AST · строки 330–330

```
330 Вызывает Members.Emplace(Name, Leaf, Enum, Value)
```

<a id="sym-306076"></a>

## PlainProps::FMemberBuilder::AddRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 331 · function

```
void PlainProps::FMemberBuilder::AddRange(FMemberId Name,FTypedRange Range)
```

Передаёт управление Members.Emplace с аргументами Name, Range. Сам вызов записан как отдельная инструкция.

AST · строки 331–331

```
331 Вызывает Members.Emplace(Name, Range)
```

<a id="sym-306077"></a>

## PlainProps::FMemberBuilder::AddStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 333 · function

```
void PlainProps::FMemberBuilder::AddStruct(FMemberId Name,FStructId Id,FBuiltStruct * Struct)
```

AST · строки 333–333

```
333 Вызывает check(Struct)
333 Вызывает Members.Emplace(Name, Id, Struct)
```

<a id="sym-306078"></a>

## PlainProps::FMemberBuilder::Add

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 334 · function

```
void PlainProps::FMemberBuilder::Add(FMemberId Name,FTypedValue TypedValue)
```

Передаёт управление Members.Emplace с аргументами Name, TypedValue. Сам вызов записан как отдельная инструкция.

AST · строки 334–334

```
334 Вызывает Members.Emplace(Name, TypedValue)
```

<a id="sym-306079"></a>

## PlainProps::FMemberBuilder::AddSuperStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 337 · prototype

```
void PlainProps::FMemberBuilder::AddSuperStruct(FStructId SuperSchema,FBuiltStruct * SuperStruct)
```

[Разбор связанной реализации](symbols-0305.md#sym-304383)

Комментарий исходника

```
Add already built super struct, must not be null and must be the first member added
```

<a id="sym-306080"></a>

## PlainProps::FMemberBuilder::BuildSuperStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 340 · prototype

```
void PlainProps::FMemberBuilder::BuildSuperStruct(FScratchAllocator & Scratch,const FStructDeclaration & Super,const FDebugIds & Debug)
```

[Разбор связанной реализации](symbols-0305.md#sym-304384)

Комментарий исходника

```
Build members into a single nested super struct member, no-op if no non-super members has been added
```

<a id="sym-306081"></a>

## PlainProps::FMemberBuilder::BuildAndReset

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 342 · prototype

```
FBuiltStruct * PlainProps::FMemberBuilder::BuildAndReset(FScratchAllocator & Scratch,const FStructDeclaration & Declared,const FDebugIds & Debug)
```

[Разбор связанной реализации](symbols-0305.md#sym-304385)

<a id="sym-306082"></a>

## PlainProps::FMemberBuilder::IsEmpty

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 344 · function

```
bool PlainProps::FMemberBuilder::IsEmpty() const
```

Возвращает результат Members.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–344

```
344 Возвращает Members.IsEmpty()
```

<a id="sym-306083"></a>

## PlainProps::FDenseMemberBuilder::BuildHomogeneous

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 364 · function

```
FBuiltStruct * PlainProps::FDenseMemberBuilder::BuildHomogeneous(const FStructDeclaration & Declaration,T Head,Ts...Tail) const
```

AST с фрагментами · строки 364–369

```
367 Объявляет — FBuiltValue Values[] = { {.Leaf = ValueCast(Head)}, {.Leaf = (ValueCast(Tail))}... };
368 Возвращает BuildHomo(Declaration, FMemberType(ReflectArithmetic<T>.Pack()), Values)
```

<a id="sym-306084"></a>

## PlainProps::FDenseMemberBuilder::BuildHomo

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 372 · prototype

```
FBuiltStruct * PlainProps::FDenseMemberBuilder::BuildHomo(const FStructDeclaration & Declaration,FMemberType Leaf,TConstArrayView<FBuiltValue> Values) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304387)

<a id="sym-306085"></a>

## PlainProps::FStructRangeBuilder::FStructRangeBuilder

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 379 · function

```
PlainProps::FStructRangeBuilder::FStructRangeBuilder(uint64 Num,ESizeType InSizeType)
```

AST · строки 379–383

```
380 Инициализирует — : SizeType(InSizeType)
382 Вызывает Structs.SetNum(Num)
```

<a id="sym-306086"></a>

## PlainProps::FStructRangeBuilder::FStructRangeBuilder

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 386 · function

```
PlainProps::FStructRangeBuilder::FStructRangeBuilder(IntType Num)
```

AST · строки 386–388

```
387 Инициализирует — : FStructRangeBuilder(static_cast<uint64>(Num), RangeSizeOf(Num))
388 Пустое тело функции.
```

<a id="sym-306087"></a>

## PlainProps::FStructRangeBuilder::operator []

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 390 · function

```
FMemberBuilder & PlainProps::FStructRangeBuilder::operator [](uint64 Idx)
```

Возвращает результат индексирования Structs значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа Structs.

Границы Ctags · строки 390–390

```
390 Возвращает Structs[Idx]
```

<a id="sym-306088"></a>

## PlainProps::FStructRangeBuilder::BuildAndReset

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 392 · prototype

```
FTypedRange PlainProps::FStructRangeBuilder::BuildAndReset(FScratchAllocator & Scratch,const FStructDeclaration & Declared,const FDebugIds & Debug)
```

[Разбор связанной реализации](symbols-0305.md#sym-304396)

<a id="sym-306089"></a>

## PlainProps::FNestedRangeBuilder::FNestedRangeBuilder

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 404 · function

```
PlainProps::FNestedRangeBuilder::FNestedRangeBuilder(FMemberSchema InSchema,int64 InitialReserve)
```

AST · строки 404–408

```
405 Инициализирует — : Schema(InSchema)
407 Вызывает Ranges.Reserve(InitialReserve)
```

<a id="sym-306090"></a>

## PlainProps::FNestedRangeBuilder::~FNestedRangeBuilder

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 410 · prototype

```
PlainProps::FNestedRangeBuilder::~FNestedRangeBuilder()
```

[Разбор связанной реализации](symbols-0305.md#sym-304397)

<a id="sym-306091"></a>

## PlainProps::FNestedRangeBuilder::Add

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 412 · function

```
void PlainProps::FNestedRangeBuilder::Add(FTypedRange Range)
```

AST · строки 412–416

```
414 Вызывает check(Range.Values == nullptr || Range.Schema == Schema)
415 Вызывает Ranges.Add(Range.Values)
```

<a id="sym-306092"></a>

## PlainProps::FNestedRangeBuilder::BuildAndReset

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 418 · prototype

```
FTypedRange PlainProps::FNestedRangeBuilder::BuildAndReset(FScratchAllocator & Scratch,ESizeType SizeType)
```

[Разбор связанной реализации](symbols-0305.md#sym-304398)

<a id="sym-306093"></a>

## operator new

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 428 · function

```
void * operator new(std::size_t Size,PlainProps::FScratchAllocator & Scratch)
```

Возвращает результат Scratch.Allocate с аргументами Size, MIN_ALIGNMENT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–431

```
430 Возвращает Scratch.Allocate(Size, MIN_ALIGNMENT)
```

<a id="sym-306094"></a>

## operator new

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuild.h, строка 433 · function

```
void * operator new(std::size_t Size,std::align_val_t Align,PlainProps::FScratchAllocator & Scratch)
```

AST · строки 433–436

```
435 Возвращает Scratch.Allocate(Size, static_cast<uint32>(Align))
```

<a id="sym-306095"></a>

## PlainProps::FSchemasBuilder::FSchemasBuilder

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuildSchema.h, строка 48 · prototype

```
PlainProps::FSchemasBuilder::FSchemasBuilder(const FIds & Names,const IDeclarations & Types,FScratchAllocator & InScratch,ESchemaFormat InFormat)
```

[Разбор связанной реализации](symbols-0305.md#sym-304407)

<a id="sym-306096"></a>

## PlainProps::FSchemasBuilder::~FSchemasBuilder

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuildSchema.h, строка 49 · prototype

```
PlainProps::FSchemasBuilder::~FSchemasBuilder()
```

[Разбор связанной реализации](symbols-0305.md#sym-304408)

<a id="sym-306097"></a>

## PlainProps::FSchemasBuilder::NoteEnum

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuildSchema.h, строка 51 · prototype

```
FEnumSchemaBuilder & PlainProps::FSchemasBuilder::NoteEnum(FEnumId Id)
```

[Разбор связанной реализации](symbols-0305.md#sym-304409)

<a id="sym-306098"></a>

## PlainProps::FSchemasBuilder::NoteStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuildSchema.h, строка 52 · prototype

```
FStructSchemaBuilder & PlainProps::FSchemasBuilder::NoteStruct(FStructId Id)
```

[Разбор связанной реализации](symbols-0305.md#sym-304410)

<a id="sym-306099"></a>

## PlainProps::FSchemasBuilder::NoteStructAndMembers

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuildSchema.h, строка 53 · prototype

```
void PlainProps::FSchemasBuilder::NoteStructAndMembers(FStructId Id,const FBuiltStruct & Struct)
```

[Разбор связанной реализации](symbols-0305.md#sym-304411)

<a id="sym-306100"></a>

## PlainProps::FSchemasBuilder::Build

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuildSchema.h, строка 54 · prototype

```
FBuiltSchemas PlainProps::FSchemasBuilder::Build()
```

[Разбор связанной реализации](symbols-0305.md#sym-304412)

<a id="sym-306101"></a>

## PlainProps::FSchemasBuilder::GetScratch

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuildSchema.h, строка 56 · function

```
FScratchAllocator & PlainProps::FSchemasBuilder::GetScratch() const
```

Границы Ctags · строки 56–56

```
56 Возвращает Scratch
```

<a id="sym-306102"></a>

## PlainProps::FSchemasBuilder::GetIds

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuildSchema.h, строка 57 · function

```
const FIds & PlainProps::FSchemasBuilder::GetIds() const
```

Границы Ctags · строки 57–57

```
57 Возвращает Ids
```

<a id="sym-306103"></a>

## PlainProps::FSchemasBuilder::GetDebug

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuildSchema.h, строка 58 · function

```
FDebugIds PlainProps::FSchemasBuilder::GetDebug() const
```

AST · строки 58–58

```
58 Возвращает Debug
```

<a id="sym-306104"></a>

## PlainProps::FSchemasBuilder::NoteInheritanceChains

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuildSchema.h, строка 72 · prototype

```
void PlainProps::FSchemasBuilder::NoteInheritanceChains()
```

[Разбор связанной реализации](symbols-0305.md#sym-304413)

<a id="sym-306105"></a>

## PlainProps::ExtractRuntimeIds

Plugins/Experimental/PlainProps/Source/Public/PlainPropsBuildSchema.h, строка 76 · prototype

```
TArray<FStructId> PlainProps::ExtractRuntimeIds(const FBuiltSchemas & In)
```

[Разбор связанной реализации](symbols-0305.md#sym-304427)

Комментарий исходника

```
Extract runtime ids to side-channel for loading to avoid reindexing with IndexRuntimeIds()
```

<a id="sym-306106"></a>

## PlainProps::Private::ValidateEnumFlags

Plugins/Experimental/PlainProps/Source/Public/PlainPropsCtti.h, строка 19 · function

```
bool PlainProps::Private::ValidateEnumFlags()
```

AST · строки 19–31

```
21 Операция — using EnumType = Ctti::Type;
22 Операция — using UnsignedUnderlyingType = std::make_unsigned_t<std::underlying_type_t<EnumType>>;
23 Перебор — for (EnumType Constant : Ctti::Constants)
25   Если (FPlatformMath::CountBits64(static_cast<UnsignedUnderlyingType>(Constant)) > 1)
27     Возвращает false
30 Возвращает true
```

<a id="sym-306107"></a>

## PlainProps::ForEachVar

Plugins/Experimental/PlainProps/Source/Public/PlainPropsCtti.h, строка 99 · function

```
void PlainProps::ForEachVar(Fn && Visitor)
```

AST · строки 99–119

```
101 Объявляет — constexpr int N = Ctti::NumVars;
102 Операция — static_assert(N <= 16, "Member overflow");
103 Если (N > 0)
103   Вызывает Visitor.template operator()<typename Ctti::template Var<0>>()
104 Если (N > 1)
104   Вызывает Visitor.template operator()<typename Ctti::template Var<1>>()
105 Если (N > 2)
105   Вызывает Visitor.template operator()<typename Ctti::template Var<2>>()
106 Если (N > 3)
106   Вызывает Visitor.template operator()<typename Ctti::template Var<3>>()
107 Если (N > 4)
107   Вызывает Visitor.template operator()<typename Ctti::template Var<4>>()
108 Если (N > 5)
108   Вызывает Visitor.template operator()<typename Ctti::template Var<5>>()
109 Если (N > 6)
109   Вызывает Visitor.template operator()<typename Ctti::template Var<6>>()
110 Если (N > 7)
110   Вызывает Visitor.template operator()<typename Ctti::template Var<7>>()
111 Если (N > 8)
111   Вызывает Visitor.template operator()<typename Ctti::template Var<8>>()
112 Если (N > 9)
112   Вызывает Visitor.template operator()<typename Ctti::template Var<9>>()
113 Если (N > 10)
113   Вызывает Visitor.template operator()<typename Ctti::template Var<10>>()
114 Если (N > 11)
114   Вызывает Visitor.template operator()<typename Ctti::template Var<11>>()
115 Если (N > 12)
115   Вызывает Visitor.template operator()<typename Ctti::template Var<12>>()
116 Если (N > 13)
116   Вызывает Visitor.template operator()<typename Ctti::template Var<13>>()
117 Если (N > 14)
117   Вызывает Visitor.template operator()<typename Ctti::template Var<14>>()
118 Если (N > 15)
118   Вызывает Visitor.template operator()<typename Ctti::template Var<15>>()
```

<a id="sym-306108"></a>

## PlainProps::FEnumDeclaration::GetEnumerators

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDeclare.h, строка 37 · function

```
TConstArrayView<FEnumerator> PlainProps::FEnumDeclaration::GetEnumerators() const
```

Возвращает результат MakeArrayView с аргументами Enumerators, NumEnumerators. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает MakeArrayView(Enumerators, NumEnumerators)
```

<a id="sym-306109"></a>

## PlainProps::FEnumDeclarations::UE_NONCOPYABLE

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDeclare.h, строка 49 · prototype

```
PlainProps::FEnumDeclarations::UE_NONCOPYABLE(FEnumDeclarations)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-306110"></a>

## PlainProps::FEnumDeclarations::FEnumDeclarations

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDeclare.h, строка 50 · function

```
PlainProps::FEnumDeclarations::FEnumDeclarations(FDebugIds In)
```

AST · строки 50–50

```
50 Инициализирует — : Debug(In)
50 Пустое тело функции.
```

<a id="sym-306111"></a>

## PlainProps::FEnumDeclarations::Declare

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDeclare.h, строка 52 · prototype

```
const FEnumDeclaration & PlainProps::FEnumDeclarations::Declare(FEnumId Id,FType Type,EEnumMode Mode,ELeafWidth Width,TConstArrayView<FEnumerator> Enumerators,EEnumAliases Policy)
```

[Разбор связанной реализации](symbols-0305.md#sym-304431)

<a id="sym-306112"></a>

## PlainProps::FEnumDeclarations::Drop

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDeclare.h, строка 53 · function

```
void PlainProps::FEnumDeclarations::Drop(FEnumId Id)
```

AST · строки 53–53

```
53 Вызывает Check(Id)
53 Вызывает Declarations[Id.Idx].Reset()
```

<a id="sym-306113"></a>

## PlainProps::FEnumDeclarations::Get

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDeclare.h, строка 54 · function

```
const FEnumDeclaration & PlainProps::FEnumDeclarations::Get(FEnumId Id) const
```

Границы Ctags · строки 54–54

```
54 Вызывает Check(Id)
54 Возвращает *Declarations[Id.Idx].Get()
```

<a id="sym-306114"></a>

## PlainProps::FEnumDeclarations::Find

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDeclare.h, строка 55 · function

```
const FEnumDeclaration * PlainProps::FEnumDeclarations::Find(FEnumId Id) const
```

AST · строки 55–55

```
55 Возвращает Id.Idx < (uint32)Declarations.Num() ? Declarations[Id.Idx].Get() : nullptr
```

<a id="sym-306115"></a>

## PlainProps::FEnumDeclarations::GetDebug

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDeclare.h, строка 57 · function

```
FDebugIds PlainProps::FEnumDeclarations::GetDebug() const
```

AST · строки 57–57

```
57 Возвращает Debug
```

<a id="sym-306116"></a>

## PlainProps::FEnumDeclarations::Check

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDeclare.h, строка 64 · prototype

```
void PlainProps::FEnumDeclarations::Check(FEnumId Id) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304432)

<a id="sym-306117"></a>

## PlainProps::FEnumDeclarations::Check

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDeclare.h, строка 66 · function

```
void PlainProps::FEnumDeclarations::Check(FEnumId) const
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-306118"></a>

## PlainProps::FStructDeclaration::GetInnerIds

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDeclare.h, строка 86 · function

```
const FInnerId * PlainProps::FStructDeclaration::GetInnerIds() const
```

AST · строки 86–86

```
86 Возвращает AlignPtr<FInnerId>(MemberNames + NumMembers)
```

<a id="sym-306119"></a>

## PlainProps::FStructDeclaration::GetTypes

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDeclare.h, строка 87 · function

```
const FMemberType * PlainProps::FStructDeclaration::GetTypes() const
```

AST · строки 87–87

```
87 Возвращает AlignPtr<FMemberType>(GetInnerIds() + NumInnerIds)
```

<a id="sym-306120"></a>

## PlainProps::FStructDeclaration::GetInnerRangeTypes

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDeclare.h, строка 88 · function

```
const FMemberType * PlainProps::FStructDeclaration::GetInnerRangeTypes() const
```

AST · строки 88–88

```
88 Возвращает GetTypes() + NumMembers
```

<a id="sym-306121"></a>

## PlainProps::FStructDeclaration::GetMemberOrder

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDeclare.h, строка 89 · function

```
TConstArrayView<FMemberId> PlainProps::FStructDeclaration::GetMemberOrder() const
```

Возвращает результат MakeArrayView с аргументами MemberNames, NumMembers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает MakeArrayView(MemberNames, NumMembers)
```

<a id="sym-306122"></a>

## PlainProps::FStructDeclaration::CalculateSize

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDeclare.h, строка 90 · prototype

```
uint32 PlainProps::FStructDeclaration::CalculateSize() const
```

[Разбор связанной реализации](symbols-0305.md#sym-304433)

<a id="sym-306123"></a>

## PlainProps::FStructDeclaration::AddRef

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDeclare.h, строка 92 · function

```
void PlainProps::FStructDeclaration::AddRef() const
```

Передаёт управление RefCount.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 92–92

```
92 Вызывает RefCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-306124"></a>

## PlainProps::FStructDeclaration::Release

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDeclare.h, строка 93 · prototype

```
bool PlainProps::FStructDeclaration::Release() const
```

[Разбор связанной реализации](symbols-0305.md#sym-304434)

<a id="sym-306125"></a>

## PlainProps::Declare

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDeclare.h, строка 102 · prototype

```
FStructDeclarationPtr PlainProps::Declare(FStructSpec Spec)
```

[Разбор связанной реализации](symbols-0305.md#sym-304435)

<a id="sym-306126"></a>

## PlainProps::IDeclarations::~IDeclarations

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDeclare.h, строка 108 · function

```
PlainProps::IDeclarations::~IDeclarations()
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-306127"></a>

## PlainProps::IDeclarations::Lower

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDeclare.h, строка 109 · prototype

```
FDeclId PlainProps::IDeclarations::Lower(FBindId BindId) const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-306128"></a>

## PlainProps::IDeclarations::Find

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDeclare.h, строка 110 · prototype

```
const FEnumDeclaration * PlainProps::IDeclarations::Find(FEnumId Id) const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-306129"></a>

## PlainProps::IDeclarations::Find

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDeclare.h, строка 111 · prototype

```
const FStructDeclaration * PlainProps::IDeclarations::Find(FStructId Id) const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-306130"></a>

## PlainProps::IDeclarations::Get

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDeclare.h, строка 113 · prototype

```
const FEnumDeclaration & PlainProps::IDeclarations::Get(FEnumId Id) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304439)

<a id="sym-306131"></a>

## PlainProps::IDeclarations::Get

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDeclare.h, строка 114 · prototype

```
const FStructDeclaration & PlainProps::IDeclarations::Get(FStructId Id) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304440)

<a id="sym-306132"></a>

## PlainProps::FDiffContext::AddDiff

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDiff.h, строка 41 · prototype

```
int32 PlainProps::FDiffContext::AddDiff(FDiffNode && Node)
```

[Разбор связанной реализации](symbols-0305.md#sym-304441)

<a id="sym-306133"></a>

## PlainProps::FDiffContext::Reset

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDiff.h, строка 42 · prototype

```
void PlainProps::FDiffContext::Reset()
```

[Разбор связанной реализации](symbols-0305.md#sym-304442)

<a id="sym-306134"></a>

## PlainProps::StopOnFirstDiff

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDiff.h, строка 45 · function

```
bool PlainProps::StopOnFirstDiff(const FDiffContext & Ctx)
```

AST · строки 45–48

```
47 Возвращает (Ctx.GatherMode == EDiffGather::First)
```

<a id="sym-306135"></a>

## PlainProps::StopOnFirstDiff

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDiff.h, строка 50 · function

```
bool PlainProps::StopOnFirstDiff(const FBindContext & Ctx)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–53

```
52 Возвращает true
```

<a id="sym-306136"></a>

## PlainProps::DiffStructs

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDiff.h, строка 60 · prototype

```
bool PlainProps::DiffStructs(const void * A,const void * B,FBindId Id,const FBindContext & Ctx)
```

[Разбор связанной реализации](symbols-0305.md#sym-304456)

<a id="sym-306137"></a>

## PlainProps::DiffStructs

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDiff.h, строка 61 · prototype

```
bool PlainProps::DiffStructs(const void * A,const void * B,FBindId Id,FDiffContext & Ctx)
```

[Разбор связанной реализации](symbols-0305.md#sym-304457)

<a id="sym-306138"></a>

## PlainProps::DiffLeaves

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDiff.h, строка 63 · prototype

```
bool PlainProps::DiffLeaves(float A,float B)
```

[Разбор связанной реализации](symbols-0305.md#sym-304458)

<a id="sym-306139"></a>

## PlainProps::DiffLeaves

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDiff.h, строка 64 · prototype

```
bool PlainProps::DiffLeaves(double A,double B)
```

[Разбор связанной реализации](symbols-0305.md#sym-304459)

<a id="sym-306140"></a>

## PlainProps::DiffLeaves

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDiff.h, строка 65 · function

```
bool PlainProps::DiffLeaves(T A,T B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 65–65

```
65 Возвращает A != B
```

<a id="sym-306141"></a>

## PlainProps::DiffRanges

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDiff.h, строка 67 · prototype

```
bool PlainProps::DiffRanges(const void * A,const void * B,const IItemRangeBinding & Binding,FUnpackedLeafType ItemType)
```

[Разбор связанной реализации](symbols-0305.md#sym-304460)

<a id="sym-306142"></a>

## PlainProps::DiffRanges

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDiff.h, строка 68 · prototype

```
bool PlainProps::DiffRanges(const void * A,const void * B,const IItemRangeBinding & Binding,FBindId ItemType,const FBindContext & Ctx)
```

[Разбор связанной реализации](symbols-0305.md#sym-304461)

<a id="sym-306143"></a>

## PlainProps::DiffRanges

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDiff.h, строка 69 · prototype

```
bool PlainProps::DiffRanges(const void * A,const void * B,const IItemRangeBinding & Binding,FBindId ItemType,FDiffContext & Ctx)
```

[Разбор связанной реализации](symbols-0305.md#sym-304462)

<a id="sym-306144"></a>

## PlainProps::DiffRanges

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDiff.h, строка 70 · prototype

```
bool PlainProps::DiffRanges(const void * A,const void * B,const IItemRangeBinding & Binding,FRangeMemberBinding ItemType,const FBindContext & Ctx)
```

[Разбор связанной реализации](symbols-0305.md#sym-304463)

<a id="sym-306145"></a>

## PlainProps::DiffRanges

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDiff.h, строка 71 · prototype

```
bool PlainProps::DiffRanges(const void * A,const void * B,const IItemRangeBinding & Binding,FRangeMemberBinding ItemType,FDiffContext & Ctx)
```

[Разбор связанной реализации](symbols-0305.md#sym-304464)

<a id="sym-306146"></a>

## PlainProps::DiffStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDiff.h, строка 85 · prototype

```
bool PlainProps::DiffStruct(FStructView A,FStructView B,FReadDiffPath & Out)
```

[Разбор связанной реализации](symbols-0305.md#sym-304485)

<a id="sym-306147"></a>

## PlainProps::DiffSchemas

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDiff.h, строка 86 · prototype

```
bool PlainProps::DiffSchemas(FSchemaBatchId A,FSchemaBatchId B)
```

[Разбор связанной реализации](symbols-0305.md#sym-304475)

<a id="sym-306148"></a>

## PlainProps::operator ==

Plugins/Experimental/PlainProps/Source/Public/PlainPropsDiff.h, строка 98 · prototype

```
bool PlainProps::operator ==(const FDiffPath & A,const FDiffPath & B)
```

[Разбор связанной реализации](symbols-0305.md#sym-304486)

<a id="sym-306149"></a>

## PlainProps::FNestedScopeIndexer::Index

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 15 · prototype

```
FNestedScopeId PlainProps::FNestedScopeIndexer::Index(FNestedScope Scope)
```

[Разбор связанной реализации](symbols-0305.md#sym-304488)

<a id="sym-306150"></a>

## PlainProps::FNestedScopeIndexer::Index

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 16 · function

```
FNestedScopeId PlainProps::FNestedScopeIndexer::Index(FScopeId Outer,FFlatScopeId Inner)
```

Возвращает результат Index с аргументами {Outer, Inner}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает Index({Outer, Inner})
```

<a id="sym-306151"></a>

## PlainProps::FNestedScopeIndexer::Resolve

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 17 · prototype

```
FNestedScope PlainProps::FNestedScopeIndexer::Resolve(FNestedScopeId Id) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304489)

<a id="sym-306152"></a>

## PlainProps::FNestedScopeIndexer::Num

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 18 · function

```
int32 PlainProps::FNestedScopeIndexer::Num() const
```

Возвращает результат Scopes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает Scopes.Num()
```

<a id="sym-306153"></a>

## PlainProps::FNestedScopeIndexer::begin

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 20 · function

```
auto PlainProps::FNestedScopeIndexer::begin() const
```

Возвращает результат Scopes.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает Scopes.begin()
```

<a id="sym-306154"></a>

## PlainProps::FNestedScopeIndexer::end

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 21 · function

```
auto PlainProps::FNestedScopeIndexer::end() const
```

Возвращает результат Scopes.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает Scopes.end()
```

<a id="sym-306155"></a>

## PlainProps::FParametricTypeIndexer::~FParametricTypeIndexer

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 31 · prototype

```
PlainProps::FParametricTypeIndexer::~FParametricTypeIndexer()
```

[Разбор связанной реализации](symbols-0305.md#sym-304493)

<a id="sym-306156"></a>

## PlainProps::FParametricTypeIndexer::Index

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 33 · prototype

```
FParametricTypeId PlainProps::FParametricTypeIndexer::Index(FParametricTypeView View)
```

[Разбор связанной реализации](symbols-0305.md#sym-304494)

<a id="sym-306157"></a>

## PlainProps::FParametricTypeIndexer::Resolve

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 35 · prototype

```
FParametricTypeView PlainProps::FParametricTypeIndexer::Resolve(FParametricTypeId Id) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304495)

Комментарий исходника

```
@return View invalidated by calling Index() (switch Parameters to TPagedArray to avoid)
```

<a id="sym-306158"></a>

## PlainProps::FParametricTypeIndexer::At

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 36 · function

```
FParametricType PlainProps::FParametricTypeIndexer::At(int32 Idx) const
```

Возвращает результат индексирования Types значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа Types.

AST · строки 36–36

```
36 Возвращает Types[Idx]
```

<a id="sym-306159"></a>

## PlainProps::FParametricTypeIndexer::Num

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 37 · function

```
int32 PlainProps::FParametricTypeIndexer::Num() const
```

Возвращает результат Types.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает Types.Num()
```

<a id="sym-306160"></a>

## PlainProps::FParametricTypeIndexer::GetAllTypes

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 38 · function

```
TConstArrayView<FParametricType> PlainProps::FParametricTypeIndexer::GetAllTypes() const
```

AST · строки 38–38

```
38 Возвращает Types
```

<a id="sym-306161"></a>

## PlainProps::FParametricTypeIndexer::GetAllParameters

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 39 · function

```
TConstArrayView<FType> PlainProps::FParametricTypeIndexer::GetAllParameters() const
```

AST · строки 39–39

```
39 Возвращает Parameters
```

<a id="sym-306162"></a>

## PlainProps::FIdIndexerBase::NestFlatScope

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 54 · prototype

```
FScopeId PlainProps::FIdIndexerBase::NestFlatScope(FScopeId Outer,FFlatScopeId Inner)
```

[Разбор связанной реализации](symbols-0305.md#sym-304496)

<a id="sym-306163"></a>

## PlainProps::FIdIndexerBase::NestReversedScopes

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 55 · prototype

```
FScopeId PlainProps::FIdIndexerBase::NestReversedScopes(TConstArrayView<FFlatScopeId> Inners)
```

[Разбор связанной реализации](symbols-0305.md#sym-304497)

<a id="sym-306164"></a>

## PlainProps::FIdIndexerBase::MakeParametricTypeId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 56 · prototype

```
FParametricTypeId PlainProps::FIdIndexerBase::MakeParametricTypeId(FOptionalConcreteTypenameId Name,TConstArrayView<FType> Params)
```

[Разбор связанной реализации](symbols-0305.md#sym-304498)

<a id="sym-306165"></a>

## PlainProps::FIdIndexerBase::MakeParametricType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 57 · prototype

```
FType PlainProps::FIdIndexerBase::MakeParametricType(FType Type,TConstArrayView<FType> Params)
```

[Разбор связанной реализации](symbols-0305.md#sym-304499)

<a id="sym-306166"></a>

## PlainProps::FIdIndexerBase::MakeAnonymousParametricType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 58 · prototype

```
FType PlainProps::FIdIndexerBase::MakeAnonymousParametricType(TConstArrayView<FType> Params)
```

[Разбор связанной реализации](symbols-0305.md#sym-304500)

<a id="sym-306167"></a>

## PlainProps::FIdIndexerBase::MakeLeafParameter

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 59 · function

```
FType PlainProps::FIdIndexerBase::MakeLeafParameter(FUnpackedLeafType Leaf)
```

AST · строки 59–59

```
59 Возвращает { NoId, FTypenameId(Leaves[uint8(Leaf.Type)][uint8(Leaf.Width)]) }
```

<a id="sym-306168"></a>

## PlainProps::FIdIndexerBase::MakeRangeParameter

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 60 · function

```
FType PlainProps::FIdIndexerBase::MakeRangeParameter(ESizeType SizeType)
```

AST · строки 60–60

```
60 Возвращает { NoId, FTypenameId(Ranges[uint8(SizeType)]) }
```

<a id="sym-306169"></a>

## PlainProps::FIdIndexerBase::IndexEnum

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 62 · prototype

```
FEnumId PlainProps::FIdIndexerBase::IndexEnum(FType Type)
```

[Разбор связанной реализации](symbols-0305.md#sym-304501)

<a id="sym-306170"></a>

## PlainProps::FIdIndexerBase::IndexStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 63 · prototype

```
FStructId PlainProps::FIdIndexerBase::IndexStruct(FType Type)
```

[Разбор связанной реализации](symbols-0305.md#sym-304502)

<a id="sym-306171"></a>

## PlainProps::FIdIndexerBase::IndexDeclId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 64 · function

```
FDeclId PlainProps::FIdIndexerBase::IndexDeclId(FType Type)
```

AST · строки 64–64

```
64 Возвращает static_cast<FDeclId>(IndexStruct(Type))
```

<a id="sym-306172"></a>

## PlainProps::FIdIndexerBase::IndexBindId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 65 · function

```
FBindId PlainProps::FIdIndexerBase::IndexBindId(FType Type)
```

AST · строки 65–65

```
65 Возвращает static_cast<FBindId>(IndexStruct(Type))
```

<a id="sym-306173"></a>

## PlainProps::FIdIndexerBase::NumNestedScopes

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 67 · function

```
uint32 PlainProps::FIdIndexerBase::NumNestedScopes() const
```

AST · строки 67–67

```
67 Возвращает IntCastChecked<uint32>(NestedScopes.Num())
```

<a id="sym-306174"></a>

## PlainProps::FIdIndexerBase::NumParametricTypes

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 68 · function

```
uint32 PlainProps::FIdIndexerBase::NumParametricTypes() const
```

AST · строки 68–68

```
68 Возвращает IntCastChecked<uint32>(ParametricTypes.Num())
```

<a id="sym-306175"></a>

## PlainProps::FIdIndexerBase::NumEnums

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 69 · function

```
uint32 PlainProps::FIdIndexerBase::NumEnums() const
```

Возвращает результат Enums.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает Enums.Num()
```

<a id="sym-306176"></a>

## PlainProps::FIdIndexerBase::NumStructs

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 70 · function

```
uint32 PlainProps::FIdIndexerBase::NumStructs() const
```

Возвращает результат Structs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает Structs.Num()
```

<a id="sym-306177"></a>

## PlainProps::FIdIndexerBase::Resolve

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 72 · function

```
FNestedScope PlainProps::FIdIndexerBase::Resolve(FNestedScopeId Id) const
```

Возвращает результат NestedScopes.Resolve с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает NestedScopes.Resolve(Id)
```

<a id="sym-306178"></a>

## PlainProps::FIdIndexerBase::Resolve

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 73 · function

```
FParametricTypeView PlainProps::FIdIndexerBase::Resolve(FParametricTypeId Id) const
```

Возвращает результат ParametricTypes.Resolve с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает ParametricTypes.Resolve(Id)
```

<a id="sym-306179"></a>

## PlainProps::FIdIndexerBase::Resolve

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 74 · prototype

```
FType PlainProps::FIdIndexerBase::Resolve(FEnumId Id) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304503)

<a id="sym-306180"></a>

## PlainProps::FIdIndexerBase::Resolve

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 75 · prototype

```
FType PlainProps::FIdIndexerBase::Resolve(FStructId Id) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304504)

<a id="sym-306181"></a>

## PlainProps::FIdIndexerBase::GetNestedScopes

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 77 · function

```
const FNestedScopeIndexer & PlainProps::FIdIndexerBase::GetNestedScopes() const
```

Границы Ctags · строки 77–77

```
77 Возвращает NestedScopes
```

<a id="sym-306182"></a>

## PlainProps::FIdIndexerBase::GetParametricTypes

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 78 · function

```
const FParametricTypeIndexer & PlainProps::FIdIndexerBase::GetParametricTypes() const
```

Границы Ctags · строки 78–78

```
78 Возвращает ParametricTypes
```

<a id="sym-306183"></a>

## PlainProps::FIdIndexerBase::InitParameterNames

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 87 · prototype

```
void PlainProps::FIdIndexerBase::InitParameterNames()
```

[Разбор связанной реализации](symbols-0306.md#sym-305040)

<a id="sym-306184"></a>

## PlainProps::FIdIndexerBase::InitParameterName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 88 · function

```
FConcreteTypenameId PlainProps::FIdIndexerBase::InitParameterName(FAnsiStringView Name)
```

AST · строки 88–88

```
88 Возвращает {IndexLiteral(Name)}
```

<a id="sym-306185"></a>

## PlainProps::FIdIndexerBase::IndexLiteral

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 92 · prototype

```
FNameId PlainProps::FIdIndexerBase::IndexLiteral(FAnsiStringView Name)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-306186"></a>

## PlainProps::FLiteralIndexerBase::IndexScopeLiteral

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 100 · function

```
FScopeId PlainProps::FLiteralIndexerBase::IndexScopeLiteral(FAnsiStringView Scope)
```

AST · строки 100–100

```
100 Возвращает Scope.Len() ? FScopeId(FFlatScopeId{IndexLiteral(Scope)}) : NoId
```

<a id="sym-306187"></a>

## PlainProps::FLiteralIndexerBase::IndexTypenameLiteral

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 101 · function

```
FConcreteTypenameId PlainProps::FLiteralIndexerBase::IndexTypenameLiteral(FAnsiStringView Type)
```

AST · строки 101–101

```
101 Возвращает {IndexLiteral(Type)}
```

<a id="sym-306188"></a>

## PlainProps::FLiteralIndexerBase::IndexMemberLiteral

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 102 · function

```
FMemberId PlainProps::FLiteralIndexerBase::IndexMemberLiteral(FAnsiStringView Member)
```

AST · строки 102–102

```
102 Возвращает {IndexLiteral(Member)}
```

<a id="sym-306189"></a>

## PlainProps::FLiteralIndexerBase::IndexEnumeratorLiteral

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 103 · function

```
FNameId PlainProps::FLiteralIndexerBase::IndexEnumeratorLiteral(FAnsiStringView Flag)
```

Возвращает результат IndexLiteral с аргументами Flag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает IndexLiteral(Flag)
```

<a id="sym-306190"></a>

## PlainProps::AppendString

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 107 · prototype

```
void PlainProps::AppendString(FUtf8StringBuilderBase & Out,const NameType & Str)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 136](symbols-0307.md#sym-306204) · [строка 272](symbols-0308.md#sym-307360)

<a id="sym-306191"></a>

## PlainProps::TIdIndexer::TIdIndexer

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 116 · function

```
PlainProps::TIdIndexer::TIdIndexer()
```

Передаёт управление InitParameterNames без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–116

```
116 Вызывает InitParameterNames()
```

<a id="sym-306192"></a>

## PlainProps::TIdIndexer::MakeName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 118 · function

```
FNameId PlainProps::TIdIndexer::MakeName(const char (& Name)[N])
```

AST · строки 118–118

```
118 Возвращает MakeName(FAnsiStringView(Name, N - 1))
```

<a id="sym-306193"></a>

## PlainProps::TIdIndexer::MakeName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 119 · function

```
FNameId PlainProps::TIdIndexer::MakeName(T && Name)
```

AST · строки 119–119

```
119 Возвращает { static_cast<uint32>(Names.Add(NameT(Forward<T>(Name))).AsInteger()) }
```

<a id="sym-306194"></a>

## PlainProps::TIdIndexer::NameMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 120 · function

```
FMemberId PlainProps::TIdIndexer::NameMember(T && Name)
```

AST · строки 120–120

```
120 Возвращает { MakeName(Forward<T>(Name)) }
```

<a id="sym-306195"></a>

## PlainProps::TIdIndexer::NameType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 121 · function

```
FConcreteTypenameId PlainProps::TIdIndexer::NameType(T && Name)
```

AST · строки 121–121

```
121 Возвращает { MakeName(Forward<T>(Name)) }
```

<a id="sym-306196"></a>

## PlainProps::TIdIndexer::NameScope

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 122 · function

```
FFlatScopeId PlainProps::TIdIndexer::NameScope(T && Name)
```

AST · строки 122–122

```
122 Возвращает { MakeName(Forward<T>(Name)) }
```

<a id="sym-306197"></a>

## PlainProps::TIdIndexer::MakeScope

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 123 · function

```
FScopeId PlainProps::TIdIndexer::MakeScope(T && Name)
```

AST · строки 123–123

```
123 Возвращает FScopeId(NameScope(Forward<T>(Name)))
```

<a id="sym-306198"></a>

## PlainProps::TIdIndexer::NestScope

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 124 · function

```
FScopeId PlainProps::TIdIndexer::NestScope(FScopeId Outer,T && Inner)
```

AST · строки 124–124

```
124 Возвращает NestFlatScope(Outer, NameScope(Forward<T>(Inner)))
```

<a id="sym-306199"></a>

## PlainProps::TIdIndexer::MakeTypename

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 125 · function

```
FTypenameId PlainProps::TIdIndexer::MakeTypename(T && Name)
```

AST · строки 125–125

```
125 Возвращает FTypenameId(NameType(Forward<T>(Name)))
```

<a id="sym-306200"></a>

## PlainProps::TIdIndexer::MakeType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 126 · function

```
FType PlainProps::TIdIndexer::MakeType(T && Scope,T && Name)
```

AST · строки 126–126

```
126 Возвращает { MakeScope(Forward<T>(Scope)), MakeTypename(Forward<T>(Name)) }
```

<a id="sym-306201"></a>

## PlainProps::TIdIndexer::ResolveName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 128 · function

```
NameT PlainProps::TIdIndexer::ResolveName(FNameId Id) const
```

AST · строки 128–128

```
128 Возвращает Names.Get(FSetElementId::FromInteger(Id.Idx))
```

<a id="sym-306202"></a>

## PlainProps::TIdIndexer::NumNames

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 129 · function

```
uint32 PlainProps::TIdIndexer::NumNames() const
```

AST · строки 129–129

```
129 Возвращает static_cast<uint32>(Names.Num())
```

<a id="sym-306203"></a>

## PlainProps::TIdIndexer::IndexRangeBindName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 131 · function

```
FConcreteTypenameId PlainProps::TIdIndexer::IndexRangeBindName(FAnsiStringView Str)
```

Возвращает результат InitParameterName с аргументами Str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает InitParameterName(Str)
```

<a id="sym-306204"></a>

## PlainProps::TIdIndexer::AppendString

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 136 · function

```
void PlainProps::TIdIndexer::AppendString(FUtf8Builder & Out,FNameId Id) const
```

AST · строки 136–136

```
136 Вызывает PlainProps::AppendString(Out, ResolveName(Id))
```

<a id="sym-306205"></a>

## PlainProps::TIdIndexer::IndexLiteral

Plugins/Experimental/PlainProps/Source/Public/PlainPropsIndex.h, строка 137 · function

```
FNameId PlainProps::TIdIndexer::IndexLiteral(FAnsiStringView Name)
```

AST · строки 137–137

```
137 Возвращает MakeName(NameT(Name))
```

<a id="sym-306206"></a>

## PlainProps::FLoadBatchDeleter::operator ()

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoad.h, строка 19 · prototype

```
void PlainProps::FLoadBatchDeleter::operator ()(FLoadBatch * Ptr) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304792)

<a id="sym-306207"></a>

## PlainProps::CreateLoadPlans

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoad.h, строка 24 · prototype

```
FLoadBatchPtr PlainProps::CreateLoadPlans(FSchemaBatchId BatchId,const FCustomBindings & Customs,const FSchemaBindings & Schemas,TConstArrayView<FStructId> RuntimeIds,ESchemaFormat Format)
```

[Разбор связанной реализации](symbols-0305.md#sym-304825)

<a id="sym-306208"></a>

## PlainProps::UpdateLoadPlans

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoad.h, строка 25 · prototype

```
void PlainProps::UpdateLoadPlans(FLoadBatch & Batch,const FCustomBindings & Customs,const FSchemaBindings & Schemas,TConstArrayView<FStructId> RuntimeIds)
```

[Разбор связанной реализации](symbols-0305.md#sym-304826)

<a id="sym-306209"></a>

## PlainProps::HasLoadPlan

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoad.h, строка 26 · prototype

```
bool PlainProps::HasLoadPlan(FStructSchemaId LoadId,const FLoadBatch & Batch)
```

[Разбор связанной реализации](symbols-0305.md#sym-304802)

<a id="sym-306210"></a>

## PlainProps::LoadStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoad.h, строка 27 · prototype

```
void PlainProps::LoadStruct(void * Dst,FByteReader Src,FStructSchemaId LoadId,const FLoadBatch & Batch)
```

[Разбор связанной реализации](symbols-0305.md#sym-304851)

<a id="sym-306211"></a>

## PlainProps::ConstructAndLoadStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoad.h, строка 28 · prototype

```
void PlainProps::ConstructAndLoadStruct(void * Dst,FByteReader Src,FStructSchemaId LoadId,const FLoadBatch & Batch)
```

[Разбор связанной реализации](symbols-0305.md#sym-304852)

<a id="sym-306212"></a>

## PlainProps::FSchemaLoadHandle::GetInnerLoadIds

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 30 · prototype

```
void PlainProps::FSchemaLoadHandle::GetInnerLoadIds(TArrayView<FOptionalSchemaId> Out) const
```

[Разбор связанной реализации](symbols-0305.md#sym-304865)

Комментарий исходника

```
Experimental API to help bypass FMemberLoader overhead for dense struct ranges

@pre Out.Num() must equal number of members
```

<a id="sym-306213"></a>

## PlainProps::LoadStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 40 · prototype

```
void PlainProps::LoadStruct(void * Dst,FStructLoadView Src)
```

[Разбор связанной реализации](symbols-0305.md#sym-304863)

<a id="sym-306214"></a>

## PlainProps::ConstructAndLoadStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 41 · prototype

```
void PlainProps::ConstructAndLoadStruct(void * Dst,FStructLoadView Src)
```

[Разбор связанной реализации](symbols-0305.md#sym-304864)

<a id="sym-306215"></a>

## PlainProps::LoadSoleStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 44 · prototype

```
void PlainProps::LoadSoleStruct(void * Dst,FStructLoadView Src)
```

[Разбор связанной реализации](symbols-0305.md#sym-304866)

Комментарий исходника

```
Load single struct member faster than LoadStruct(Dst, FMemberLoader(Src).GrabStruct())
```

<a id="sym-306216"></a>

## PlainProps::LoadSole

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 48 · prototype

```
void PlainProps::LoadSole(void * Dst,FStructLoadView Src)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0307.md#sym-306257) · [вариант 2](symbols-0307.md#sym-306258)

Комментарий исходника

```
Load single leaf member faster than FMemberLoader(Src).GrabLeaf().As<T>()
```

<a id="sym-306217"></a>

## PlainProps::LoadSole

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 51 · prototype

```
void PlainProps::LoadSole(void * Dst,FStructLoadView Src)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0307.md#sym-306257) · [вариант 2](symbols-0307.md#sym-306258)

<a id="sym-306218"></a>

## PlainProps::LoadSole

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 54 · function

```
T PlainProps::LoadSole(FStructLoadView Src)
```

AST · строки 54–59

```
56 Объявляет — T Out;
57 Вызывает LoadSole<T>(&Out, Src)
58 Возвращает Out
```

<a id="sym-306219"></a>

## PlainProps::FRangeLoadView::FRangeLoadView

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 77 · function

```
PlainProps::FRangeLoadView::FRangeLoadView(FRangeLoadSchema S,uint64 N,FMemoryView V)
```

AST · строки 77–77

```
77 Инициализирует — : Schema(S), NumItems(N), Values(V)
77 Пустое тело функции.
```

<a id="sym-306220"></a>

## PlainProps::FRangeLoadView::Num

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 79 · function

```
uint64 PlainProps::FRangeLoadView::Num() const
```

AST · строки 79–79

```
79 Возвращает NumItems
```

<a id="sym-306221"></a>

## PlainProps::FRangeLoadView::IsEmpty

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 80 · function

```
bool PlainProps::FRangeLoadView::IsEmpty() const
```

Результат определяет оператор == для левого операнда NumItems и правого операнда 0.

AST · строки 80–80

```
80 Возвращает NumItems == 0
```

<a id="sym-306222"></a>

## PlainProps::FRangeLoadView::IsLeafRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 81 · function

```
bool PlainProps::FRangeLoadView::IsLeafRange() const
```

AST · строки 81–81

```
81 Возвращает Schema.ItemType.GetKind() == EMemberKind::Leaf
```

<a id="sym-306223"></a>

## PlainProps::FRangeLoadView::IsStructRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 82 · function

```
bool PlainProps::FRangeLoadView::IsStructRange() const
```

AST · строки 82–82

```
82 Возвращает Schema.ItemType.GetKind() == EMemberKind::Struct
```

<a id="sym-306224"></a>

## PlainProps::FRangeLoadView::IsNestedRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 83 · function

```
bool PlainProps::FRangeLoadView::IsNestedRange() const
```

AST · строки 83–83

```
83 Возвращает Schema.ItemType.GetKind() == EMemberKind::Range
```

<a id="sym-306225"></a>

## PlainProps::FRangeLoadView::AsLeaves

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 85 · prototype

```
FLeafRangeLoadView PlainProps::FRangeLoadView::AsLeaves() const
```

[Разбор связанной реализации](symbols-0307.md#sym-306236)

<a id="sym-306226"></a>

## PlainProps::FRangeLoadView::AsStructs

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 86 · prototype

```
FStructRangeLoadView PlainProps::FRangeLoadView::AsStructs() const
```

[Разбор связанной реализации](symbols-0305.md#sym-304855)

<a id="sym-306227"></a>

## PlainProps::FRangeLoadView::AsRanges

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 87 · prototype

```
FNestedRangeLoadView PlainProps::FRangeLoadView::AsRanges() const
```

[Разбор связанной реализации](symbols-0305.md#sym-304856)

<a id="sym-306228"></a>

## PlainProps::LoadRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 97 · prototype

```
void PlainProps::LoadRange(void * Dst,FRangeLoadView Src,TConstArrayView<FRangeBinding> InnerBindings)
```

[Разбор связанной реализации](symbols-0305.md#sym-304861)

<a id="sym-306229"></a>

## PlainProps::LoadRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 99 · prototype

```
void PlainProps::LoadRange(void * Dst,FByteReader & SrcBytes,FBitCacheReader & SrcBits,ESizeType MaxSize,FRangeLoadSchema Schema,TConstArrayView<FRangeBinding> InnerBindings)
```

[Разбор связанной реализации](symbols-0305.md#sym-304862)

Комментарий исходника

```
Experimental low-level API bypassing FMemberLoader, internal use only
```

<a id="sym-306230"></a>

## PlainProps::FLeafRangeLoadView::FLeafRangeLoadView

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 112 · function

```
PlainProps::FLeafRangeLoadView::FLeafRangeLoadView(const void * InData,uint64 InNum,FUnpackedLeafType InLeaf)
```

AST · строки 112–116

```
113 Инициализирует — : Data(InData) , NumItems(InNum) , Leaf(InLeaf)
116 Пустое тело функции.
```

<a id="sym-306231"></a>

## PlainProps::FLeafRangeLoadView::Num

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 118 · function

```
uint64 PlainProps::FLeafRangeLoadView::Num() const
```

AST · строки 118–118

```
118 Возвращает NumItems
```

<a id="sym-306232"></a>

## PlainProps::FLeafRangeLoadView::As

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 121 · function

```
auto PlainProps::FLeafRangeLoadView::As() const
```

AST · строки 121–125

```
123 Вызывает check(Leaf == ReflectLeaf<T>)
124 Возвращает TRangeView<T>(static_cast<const T*>(Data), NumItems)
```

<a id="sym-306233"></a>

## PlainProps::FLeafRangeLoadView::As

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 128 · function

```
auto PlainProps::FLeafRangeLoadView::As() const
```

AST · строки 128–132

```
130 Вызывает check(Leaf.Type == ELeafType::Bool && Leaf.Width == ELeafWidth::B8)
131 Возвращает FBoolRangeView(static_cast<const uint8*>(Data), NumItems)
```

<a id="sym-306234"></a>

## PlainProps::FLeafRangeLoadView::AsBitCast

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 135 · function

```
auto PlainProps::FLeafRangeLoadView::AsBitCast() const
```

AST · строки 135–147

```
137 Если (std::is_same_v<T, bool>)
139   Возвращает As<bool>()
141 Иначе
143   Вызывает check(Leaf.Type != ELeafType::Bool)
144   Вызывает check(SizeOf(Leaf.Width) == sizeof(T))
145   Возвращает TRangeView<T>(reinterpret_cast<const T*>(Data), NumItems)
```

<a id="sym-306235"></a>

## PlainProps::FLeafRangeLoadView::AsBitCast

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 150 · function

```
auto PlainProps::FLeafRangeLoadView::AsBitCast() const
```

AST · строки 150–157

```
152 Если (Type == ELeafType::Bool)
152   Возвращает As<bool>()
153 Иначе
153   Если (Width == ELeafWidth::B8)
153     Возвращает AsBitCast<uint8>()
154   Иначе
154     Если (Width == ELeafWidth::B16)
154       Возвращает AsBitCast<uint16>()
155     Иначе
155       Если (Width == ELeafWidth::B32)
155         Возвращает AsBitCast<uint32>()
156       Иначе
156         Если (Width == ELeafWidth::B64)
156           Возвращает AsBitCast<uint64>()
```

<a id="sym-306236"></a>

## PlainProps::FRangeLoadView::AsLeaves

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 160 · function

```
FLeafRangeLoadView PlainProps::FRangeLoadView::AsLeaves() const
```

AST · строки 160–160

```
160 Возвращает { Values.GetData(), NumItems, Schema.ItemType.AsLeaf() }
```

<a id="sym-306237"></a>

## PlainProps::FLeafRangeView::AsLoadView

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 161 · function

```
FLeafRangeLoadView PlainProps::FLeafRangeView::AsLoadView() const
```

AST · строки 161–161

```
161 Возвращает { Values, NumItems, {Type, Width} }
```

<a id="sym-306238"></a>

## PlainProps::FNestedRangeLoadIterator::FNestedRangeLoadIterator

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 173 · function

```
PlainProps::FNestedRangeLoadIterator::FNestedRangeLoadIterator(const FRangeLoadSchema & InSchema,FMemoryView Data)
```

AST · строки 173–176

```
174 Инициализирует — : Schema(InSchema) , ByteIt(Data)
176 Пустое тело функции.
```

<a id="sym-306239"></a>

## PlainProps::FNestedRangeLoadIterator::operator *

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 178 · prototype

```
FRangeLoadView PlainProps::FNestedRangeLoadIterator::operator *() const
```

[Разбор связанной реализации](symbols-0305.md#sym-304853)

<a id="sym-306240"></a>

## PlainProps::FNestedRangeLoadIterator::operator !=

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 179 · function

```
bool PlainProps::FNestedRangeLoadIterator::operator !=(const FNestedRangeLoadIterator & Rhs) const
```

AST · строки 179–179

```
179 Возвращает ByteIt.Peek() != Rhs.ByteIt.Peek()
```

<a id="sym-306241"></a>

## PlainProps::FNestedRangeLoadIterator::operator ++

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 180 · prototype

```
void PlainProps::FNestedRangeLoadIterator::operator ++()
```

[Разбор связанной реализации](symbols-0305.md#sym-304854)

<a id="sym-306242"></a>

## PlainProps::FStructRangeLoadIterator::FStructRangeLoadIterator

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 190 · function

```
PlainProps::FStructRangeLoadIterator::FStructRangeLoadIterator(const FSchemaLoadHandle & InSchema,FMemoryView Data)
```

AST · строки 190–193

```
191 Инициализирует — : Schema(InSchema) , ByteIt(Data)
193 Пустое тело функции.
```

<a id="sym-306243"></a>

## PlainProps::FStructRangeLoadIterator::operator *

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 195 · function

```
FStructLoadView PlainProps::FStructRangeLoadIterator::operator *() const
```

AST · строки 195–195

```
195 Возвращает { Schema, FByteReader(ByteIt.PeekSkippableSlice()) }
```

<a id="sym-306244"></a>

## PlainProps::FStructRangeLoadIterator::operator !=

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 196 · function

```
bool PlainProps::FStructRangeLoadIterator::operator !=(const FStructRangeLoadIterator & Rhs) const
```

AST · строки 196–196

```
196 Возвращает ByteIt.Peek() != Rhs.ByteIt.Peek()
```

<a id="sym-306245"></a>

## PlainProps::FStructRangeLoadIterator::operator ++

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 197 · function

```
void PlainProps::FStructRangeLoadIterator::operator ++()
```

AST · строки 197–197

```
197 Операция — (void)ByteIt.GrabSkippableSlice()
```

<a id="sym-306246"></a>

## PlainProps::FMemberLoader::FMemberLoader

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 205 · prototype

```
PlainProps::FMemberLoader::FMemberLoader(FStructLoadView Struct)
```

[Разбор связанной реализации](symbols-0305.md#sym-304858)

<a id="sym-306247"></a>

## PlainProps::FMemberLoader::HasMore

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 207 · function

```
bool PlainProps::FMemberLoader::HasMore() const
```

Возвращает результат Reader.HasMore без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–207

```
207 Возвращает Reader.HasMore()
```

<a id="sym-306248"></a>

## PlainProps::FMemberLoader::HasSuper

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 208 · function

```
bool PlainProps::FMemberLoader::HasSuper() const
```

Возвращает результат Reader.HasSuper без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает Reader.HasSuper()
```

<a id="sym-306249"></a>

## PlainProps::FMemberLoader::PeekName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 210 · function

```
FOptionalMemberId PlainProps::FMemberLoader::PeekName() const
```

Возвращает результат Reader.PeekName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–210

```
210 Возвращает Reader.PeekName()
```

<a id="sym-306250"></a>

## PlainProps::FMemberLoader::PeekNameUnchecked

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 211 · function

```
FMemberId PlainProps::FMemberLoader::PeekNameUnchecked() const
```

Возвращает результат Reader.PeekNameUnchecked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–211

```
211 Возвращает Reader.PeekNameUnchecked()
```

<a id="sym-306251"></a>

## PlainProps::FMemberLoader::PeekKind

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 212 · function

```
EMemberKind PlainProps::FMemberLoader::PeekKind() const
```

Возвращает результат Reader.PeekKind без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–212

```
212 Возвращает Reader.PeekKind()
```

<a id="sym-306252"></a>

## PlainProps::FMemberLoader::PeekType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 213 · function

```
FMemberType PlainProps::FMemberLoader::PeekType() const
```

Возвращает результат Reader.PeekType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–213

```
213 Возвращает Reader.PeekType()
```

<a id="sym-306253"></a>

## PlainProps::FMemberLoader::GrabLeaf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 215 · function

```
FLeafView PlainProps::FMemberLoader::GrabLeaf()
```

Возвращает результат Reader.GrabLeaf без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает Reader.GrabLeaf()
```

<a id="sym-306254"></a>

## PlainProps::FMemberLoader::GrabRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 216 · prototype

```
FRangeLoadView PlainProps::FMemberLoader::GrabRange()
```

[Разбор связанной реализации](symbols-0305.md#sym-304859)

<a id="sym-306255"></a>

## PlainProps::FMemberLoader::GrabStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 217 · prototype

```
FStructLoadView PlainProps::FMemberLoader::GrabStruct()
```

[Разбор связанной реализации](symbols-0305.md#sym-304860)

<a id="sym-306256"></a>

## PlainProps::TryLoadSuper

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 225 · function

```
void PlainProps::TryLoadSuper(void * Dst,FMemberLoader & Src)
```

AST · строки 225–231

```
227 Если (Src.HasSuper())
229   Вызывает LoadStruct(Dst, Src.GrabStruct())
```

<a id="sym-306257"></a>

## PlainProps::LoadSole

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 236 · function

```
void PlainProps::LoadSole(void * Dst,FStructLoadView Src)
```

AST · строки 236–241

```
238 Вызывает Src.Values.CheckSize(sizeof(T))
239 Вызывает checkSlow(ReflectLeaf<T> == FMemberLoader(Src).GrabLeaf().Leaf)
240 Вызывает FMemory::Memcpy(Dst, Src.Values.Peek(), sizeof(T))
```

<a id="sym-306258"></a>

## PlainProps::LoadSole

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLoadMember.h, строка 244 · function

```
void PlainProps::LoadSole(void * Dst,FStructLoadView Src)
```

AST · строки 244–250

```
246 Вызывает Src.Values.CheckSize(sizeof(bool))
247 Вызывает checkSlow(ReflectLeaf<bool> == FMemberLoader(Src).GrabLeaf().Leaf)
248 Объявляет — FBitCacheReader Bits;
249 Записывает в *static_cast<bool*>(Dst) значение Bits.GrabNext(Src.Values)
```

<a id="sym-306259"></a>

## PlainProps::operator ==

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 42 · function

```
const bool PlainProps::operator ==(FInnermostType A,FInnermostType B)
```

AST · строки 42–42

```
42 Возвращает BitCast<uint8>(A) == BitCast<uint8>(B)
```

<a id="sym-306260"></a>

## PlainProps::IllegalInnermost

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 50 · function

```
FInnermostType PlainProps::IllegalInnermost()
```

AST · строки 50–54

```
52 Операция — static_assert(!sizeof(T), "Unsupported leaf type");
53 Возвращает InnermostFlatEnum
```

<a id="sym-306261"></a>

## PlainProps::ValueCast

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 82 · function

```
uint64 PlainProps::ValueCast(T Value)
```

AST · строки 82–82

```
82 Возвращает static_cast<std::make_unsigned_t<T>>(Value)
```

<a id="sym-306262"></a>

## PlainProps::ValueCast

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 83 · function

```
uint64 PlainProps::ValueCast(float Value)
```

AST · строки 83–83

```
83 Возвращает BitCast<uint32>(Value)
```

<a id="sym-306263"></a>

## PlainProps::ValueCast

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 84 · function

```
uint64 PlainProps::ValueCast(double Value)
```

AST · строки 84–84

```
84 Возвращает BitCast<uint64>(Value)
```

<a id="sym-306264"></a>

## PlainProps::ArithmeticCast

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 86 · function

```
T PlainProps::ArithmeticCast(uint64 Value)
```

AST · строки 86–86

```
86 Возвращает static_cast<T>(IntCastChecked<std::make_unsigned_t<T>>(Value))
```

<a id="sym-306265"></a>

## PlainProps::ArithmeticCast

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 87 · function

```
bool PlainProps::ArithmeticCast(uint64 Value)
```

AST · строки 87–87

```
87 Возвращает IntCastChecked<bool>(Value)
```

<a id="sym-306266"></a>

## PlainProps::ArithmeticCast

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 88 · function

```
float PlainProps::ArithmeticCast(uint64 Value)
```

AST · строки 88–88

```
88 Возвращает BitCast<float>(IntCastChecked<uint32>(Value))
```

<a id="sym-306267"></a>

## PlainProps::ArithmeticCast

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 89 · function

```
double PlainProps::ArithmeticCast(uint64 Value)
```

AST · строки 89–89

```
89 Возвращает BitCast<double>(Value)
```

<a id="sym-306268"></a>

## PlainProps::FLooseType::IsRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 104 · function

```
bool PlainProps::FLooseType::IsRange() const
```

Результат определяет оператор != для левого операнда NumRanges и правого операнда 0.

AST · строки 104–104

```
104 Возвращает NumRanges != 0
```

<a id="sym-306269"></a>

## PlainProps::FLooseType::IsStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 105 · function

```
bool PlainProps::FLooseType::IsStruct() const
```

AST · строки 105–105

```
105 Возвращает NumRanges == 0 && InnermostType.Kind == EInnermostKind::Struct
```

<a id="sym-306270"></a>

## PlainProps::FLooseType::IsLeaf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 106 · function

```
bool PlainProps::FLooseType::IsLeaf() const
```

AST · строки 106–106

```
106 Возвращает NumRanges == 0 && InnermostType.Kind != EInnermostKind::Struct
```

<a id="sym-306271"></a>

## PlainProps::FLooseType::IsEnum

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 107 · function

```
bool PlainProps::FLooseType::IsEnum() const
```

AST · строки 107–107

```
107 Возвращает NumRanges == 0 && InnermostType.Kind == EInnermostKind::Enum
```

<a id="sym-306272"></a>

## PlainProps::FLooseType::InnermostIsStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 108 · function

```
bool PlainProps::FLooseType::InnermostIsStruct() const
```

Результат определяет оператор == для левого операнда InnermostType.Kind и правого операнда EInnermostKind::Struct.

AST · строки 108–108

```
108 Возвращает InnermostType.Kind == EInnermostKind::Struct
```

<a id="sym-306273"></a>

## PlainProps::FLooseType::InnermostIsEnum

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 109 · function

```
bool PlainProps::FLooseType::InnermostIsEnum() const
```

Результат определяет оператор == для левого операнда InnermostType.Kind и правого операнда EInnermostKind::Enum.

AST · строки 109–109

```
109 Возвращает InnermostType.Kind == EInnermostKind::Enum
```

<a id="sym-306274"></a>

## PlainProps::FLooseType::Compare

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 111 · function

```
bool PlainProps::FLooseType::Compare(FLooseType O) const
```

AST · строки 111–111

```
111 Возвращает WithoutMetadata().AsInt() == O.WithoutMetadata().AsInt()
```

<a id="sym-306275"></a>

## PlainProps::FLooseType::CompareAll

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 112 · function

```
bool PlainProps::FLooseType::CompareAll(FLooseType O) const
```

AST · строки 112–112

```
112 Возвращает AsInt() == O.AsInt()
```

<a id="sym-306276"></a>

## PlainProps::FLooseType::WithoutMetadata

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 113 · function

```
FLooseType PlainProps::FLooseType::WithoutMetadata() const
```

AST · строки 113–113

```
113 Возвращает {0, NumRanges, InnermostType, InnermostVersion, InnermostId}
```

<a id="sym-306277"></a>

## PlainProps::FLooseType::AsInt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 115 · function

```
uint64 PlainProps::FLooseType::AsInt() const
```

AST · строки 115–115

```
115 Возвращает BitCast<uint64>(*this)
```

<a id="sym-306278"></a>

## PlainProps::FParameterId::operator ==

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 128 · function

```
bool PlainProps::FParameterId::operator ==(FParameterId O) const
```

Результат определяет оператор == для левого операнда Idx и правого операнда O.Idx.

AST · строки 128–128

```
128 Возвращает Idx == O.Idx
```

<a id="sym-306279"></a>

## PlainProps::GetTypeHash

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 129 · function

```
uint32 PlainProps::GetTypeHash(FParameterId Id)
```

AST · строки 129–129

```
129 Возвращает Id.Idx
```

<a id="sym-306280"></a>

## PlainProps::FEnumeratorId::operator ==

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 137 · function

```
bool PlainProps::FEnumeratorId::operator ==(FEnumeratorId O) const
```

Результат определяет оператор == для левого операнда Idx и правого операнда O.Idx.

AST · строки 137–137

```
137 Возвращает Idx == O.Idx
```

<a id="sym-306281"></a>

## PlainProps::GetTypeHash

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 138 · function

```
uint32 PlainProps::GetTypeHash(FEnumeratorId Id)
```

AST · строки 138–138

```
138 Возвращает Id.Idx
```

<a id="sym-306282"></a>

## PlainProps::FLooseValue::operator bool

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 256 · function

```
PlainProps::FLooseValue::operator bool() const
```

Границы Ctags · строки 256–256

```
256 Возвращает !!Meta.IsSet
```

<a id="sym-306283"></a>

## PlainProps::FLooseValue::IsMismatch

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 257 · function

```
bool PlainProps::FLooseValue::IsMismatch() const
```

Результат определяет оператор != для левого операнда Meta.Mismatch и правого операнда EMismatch::No.

AST · строки 257–257

```
257 Возвращает Meta.Mismatch != EMismatch::No
```

<a id="sym-306284"></a>

## PlainProps::FLooseValue::SetNamed

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 258 · prototype

```
void PlainProps::FLooseValue::SetNamed(FLooseValue In)
```

[Разбор связанной реализации](symbols-0307.md#sym-306286)

<a id="sym-306285"></a>

## PlainProps::FLooseValue::SetFirstMismatch

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 259 · prototype

```
void PlainProps::FLooseValue::SetFirstMismatch(EMismatch Mismatch)
```

[Разбор связанной реализации](symbols-0307.md#sym-306287)

<a id="sym-306286"></a>

## PlainProps::FLooseValue::SetNamed

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 262 · function

```
void PlainProps::FLooseValue::SetNamed(FLooseValue In)
```

AST · строки 262–266

```
264 Записывает в In.Meta.Name значение Meta.Name
265 Записывает в *this значение In
```

<a id="sym-306287"></a>

## PlainProps::FLooseValue::SetFirstMismatch

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 268 · function

```
void PlainProps::FLooseValue::SetFirstMismatch(EMismatch Mismatch)
```

AST · строки 268–274

```
270 Если (Meta.Mismatch == EMismatch::No)
272   Записывает в Meta.Mismatch значение Mismatch
```

<a id="sym-306288"></a>

## PlainProps::FLooseMember::FLooseMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 282 · function

```
PlainProps::FLooseMember::FLooseMember(FLooseType T,FLooseValue V)
```

AST · строки 282–282

```
282 Инициализирует — : Type(T), Value(V)
282 Пустое тело функции.
```

<a id="sym-306289"></a>

## PlainProps::FLooseMember::operator bool

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 284 · function

```
PlainProps::FLooseMember::operator bool() const
```

Границы Ctags · строки 284–284

```
284 Возвращает !!Value.Meta.IsSet
```

<a id="sym-306290"></a>

## PlainProps::FLooseMember::IsMismatch

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 285 · function

```
bool PlainProps::FLooseMember::IsMismatch() const
```

Возвращает результат Value.IsMismatch без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–285

```
285 Возвращает Value.IsMismatch()
```

<a id="sym-306291"></a>

## PlainProps::FLooseMember::IsOptional

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 286 · function

```
bool PlainProps::FLooseMember::IsOptional() const
```

AST · строки 286–286

```
286 Возвращает Type.OptionalParameter
```

<a id="sym-306292"></a>

## PlainProps::FLooseMember::GetType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 287 · function

```
FLooseType PlainProps::FLooseMember::GetType() const
```

AST · строки 287–287

```
287 Возвращает Type
```

<a id="sym-306293"></a>

## PlainProps::FLooseMember::GetValue

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 288 · function

```
FLooseValue PlainProps::FLooseMember::GetValue() const
```

AST · строки 288–288

```
288 Возвращает Value
```

<a id="sym-306294"></a>

## PlainProps::FLooseMember::GetName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 289 · function

```
FParameterId PlainProps::FLooseMember::GetName() const
```

AST · строки 289–289

```
289 Возвращает Value.Meta.Name
```

<a id="sym-306295"></a>

## PlainProps::FLooseMember::Rename

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 290 · function

```
void PlainProps::FLooseMember::Rename(FParameterId Name)
```

Выполняет присваивание Value.Meta.Name из Name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 290–290

```
290 Записывает в Value.Meta.Name значение Name
```

<a id="sym-306296"></a>

## PlainProps::FLooseMember::SetTypechecked

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 291 · function

```
void PlainProps::FLooseMember::SetTypechecked(FLooseValue V)
```

Выполняет присваивание Value из V. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 291–291

```
291 Записывает в Value значение V
```

<a id="sym-306297"></a>

## PlainProps::FLooseMember::EditTypechecked

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 292 · function

```
FLooseValue & PlainProps::FLooseMember::EditTypechecked()
```

Границы Ctags · строки 292–292

```
292 Возвращает Value
```

<a id="sym-306298"></a>

## PlainProps::FLooseMember::RecordDynamicType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 293 · prototype

```
void PlainProps::FLooseMember::RecordDynamicType(FLooseType T)
```

[Разбор связанной реализации](symbols-0306.md#sym-305366)

<a id="sym-306299"></a>

## PlainProps::FLooseMember::MarkEnumRecomposed

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 294 · function

```
void PlainProps::FLooseMember::MarkEnumRecomposed()
```

Выполняет присваивание Type.InnermostType.Enum.IsDecomposed из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 294–294

```
294 Записывает в Type.InnermostType.Enum.IsDecomposed значение 0
```

<a id="sym-306300"></a>

## PlainProps::FLooseMember::MarkStructRecomposed

Plugins/Experimental/PlainProps/Source/Public/PlainPropsLooseTypes.h, строка 295 · function

```
void PlainProps::FLooseMember::MarkStructRecomposed()
```

Выполняет присваивание Type.InnermostType.Struct.IsDecomposed из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 295–295

```
295 Записывает в Type.InnermostType.Struct.IsDecomposed значение 0
```

<a id="sym-306301"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 11 · function

```
TOptional<T> PlainProps::Parse(FUtf8StringView String)
```

AST · строки 11–14

```
13 Операция — static_assert(!sizeof(T), "Unsupported type for Parse");
```

<a id="sym-306302"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 16 · prototype

```
TOptional<ESizeType> PlainProps::Parse(FUtf8StringView String)
```

[Разбор связанной реализации](symbols-0305.md#sym-304872)

<a id="sym-306303"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 17 · prototype

```
TOptional<ELeafWidth> PlainProps::Parse(FUtf8StringView String)
```

[Разбор связанной реализации](symbols-0305.md#sym-304875)

<a id="sym-306304"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 19 · prototype

```
TOptional<FUnpackedLeafType> PlainProps::Parse(FUtf8StringView String)
```

[Разбор связанной реализации](symbols-0305.md#sym-304873)

<a id="sym-306305"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 21 · prototype

```
TOptional<bool> PlainProps::Parse(FUtf8StringView String)
```

[Разбор связанной реализации](symbols-0305.md#sym-304879)

<a id="sym-306306"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 22 · prototype

```
TOptional<int8> PlainProps::Parse(FUtf8StringView String)
```

Реализация для этой записи пока не установлена.

<a id="sym-306307"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 23 · prototype

```
TOptional<int16> PlainProps::Parse(FUtf8StringView String)
```

Реализация для этой записи пока не установлена.

<a id="sym-306308"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 24 · prototype

```
TOptional<int32> PlainProps::Parse(FUtf8StringView String)
```

Реализация для этой записи пока не установлена.

<a id="sym-306309"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 25 · prototype

```
TOptional<int64> PlainProps::Parse(FUtf8StringView String)
```

Реализация для этой записи пока не установлена.

<a id="sym-306310"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 26 · prototype

```
TOptional<uint8> PlainProps::Parse(FUtf8StringView String)
```

Реализация для этой записи пока не установлена.

<a id="sym-306311"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 27 · prototype

```
TOptional<uint16> PlainProps::Parse(FUtf8StringView String)
```

Реализация для этой записи пока не установлена.

<a id="sym-306312"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 28 · prototype

```
TOptional<uint32> PlainProps::Parse(FUtf8StringView String)
```

Реализация для этой записи пока не установлена.

<a id="sym-306313"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 29 · prototype

```
TOptional<uint64> PlainProps::Parse(FUtf8StringView String)
```

Реализация для этой записи пока не установлена.

<a id="sym-306314"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 30 · prototype

```
TOptional<float> PlainProps::Parse(FUtf8StringView String)
```

Реализация для этой записи пока не установлена.

<a id="sym-306315"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 31 · prototype

```
TOptional<double> PlainProps::Parse(FUtf8StringView String)
```

Реализация для этой записи пока не установлена.

<a id="sym-306316"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 32 · prototype

```
TOptional<char> PlainProps::Parse(FUtf8StringView String)
```

Реализация для этой записи пока не установлена.

<a id="sym-306317"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 33 · prototype

```
TOptional<char8_t> PlainProps::Parse(FUtf8StringView String)
```

[Разбор связанной реализации](symbols-0305.md#sym-304882)

<a id="sym-306318"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 34 · prototype

```
TOptional<char16_t> PlainProps::Parse(FUtf8StringView String)
```

[Разбор связанной реализации](symbols-0305.md#sym-304883)

<a id="sym-306319"></a>

## PlainProps::Parse

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 35 · prototype

```
TOptional<char32_t> PlainProps::Parse(FUtf8StringView String)
```

[Разбор связанной реализации](symbols-0305.md#sym-304884)

<a id="sym-306320"></a>

## PlainProps::ParseHex

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 37 · function

```
TOptional<T> PlainProps::ParseHex(FUtf8StringView String)
```

AST · строки 37–40

```
39 Операция — static_assert(!sizeof(T), "Unsupported type for ParseHex");
```

<a id="sym-306321"></a>

## PlainProps::ParseHex

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 41 · prototype

```
TOptional<uint8> PlainProps::ParseHex(FUtf8StringView String)
```

Реализация для этой записи пока не установлена.

<a id="sym-306322"></a>

## PlainProps::ParseHex

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 42 · prototype

```
TOptional<uint16> PlainProps::ParseHex(FUtf8StringView String)
```

Реализация для этой записи пока не установлена.

<a id="sym-306323"></a>

## PlainProps::ParseHex

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 43 · prototype

```
TOptional<uint32> PlainProps::ParseHex(FUtf8StringView String)
```

Реализация для этой записи пока не установлена.

<a id="sym-306324"></a>

## PlainProps::ParseHex

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 44 · prototype

```
TOptional<uint64> PlainProps::ParseHex(FUtf8StringView String)
```

Реализация для этой записи пока не установлена.

<a id="sym-306325"></a>

## PlainProps::ParseYamlBatch

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 48 · prototype

```
void PlainProps::ParseYamlBatch(TArray64<uint8> & OutBinary,FUtf8StringView Yaml)
```

[Разбор связанной реализации](symbols-0306.md#sym-305031)

<a id="sym-306326"></a>

## PlainProps::ParseJsonBatch

Plugins/Experimental/PlainProps/Source/Public/PlainPropsParse.h, строка 49 · prototype

```
void PlainProps::ParseJsonBatch(TArray64<uint8> & OutBinary,FUtf8StringView Json)
```

[Разбор связанной реализации](symbols-0306.md#sym-305030)

<a id="sym-306327"></a>

## PlainProps::ToString

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 18 · prototype

```
FAnsiStringView PlainProps::ToString(ELeafWidth Width)
```

[Разбор связанной реализации](symbols-0306.md#sym-305036)

<a id="sym-306328"></a>

## PlainProps::ToString

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 19 · prototype

```
FAnsiStringView PlainProps::ToString(EMemberKind Kind)
```

[Разбор связанной реализации](symbols-0306.md#sym-305034)

<a id="sym-306329"></a>

## PlainProps::ToString

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 20 · prototype

```
FAnsiStringView PlainProps::ToString(ESizeType Width)
```

[Разбор связанной реализации](symbols-0306.md#sym-305032)

<a id="sym-306330"></a>

## PlainProps::ToString

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 21 · prototype

```
FAnsiStringView PlainProps::ToString(ESchemaFormat Format)
```

[Разбор связанной реализации](symbols-0306.md#sym-305039)

<a id="sym-306331"></a>

## PlainProps::ToString

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 22 · prototype

```
FAnsiStringView PlainProps::ToString(FMemberType Member)
```

[Разбор связанной реализации](symbols-0306.md#sym-305038)

<a id="sym-306332"></a>

## PlainProps::ToString

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 23 · prototype

```
FAnsiStringView PlainProps::ToString(FStructType Struct)
```

[Разбор связанной реализации](symbols-0306.md#sym-305037)

<a id="sym-306333"></a>

## PlainProps::ToString

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 24 · prototype

```
FAnsiStringView PlainProps::ToString(FUnpackedLeafType Leaf)
```

[Разбор связанной реализации](symbols-0306.md#sym-305035)

<a id="sym-306334"></a>

## PlainProps::ToString

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 25 · prototype

```
FAnsiStringView PlainProps::ToString(FRangeType Range)
```

[Разбор связанной реализации](symbols-0306.md#sym-305033)

<a id="sym-306335"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 29 · function

```
void PlainProps::Print(FUtf8Builder & Out,T Value)
```

AST · строки 29–32

```
31 Операция — static_assert(!sizeof(T), "Unsupported type for Print");
```

<a id="sym-306336"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 34 · prototype

```
void PlainProps::Print(FUtf8Builder & Out,ESizeType Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-306337"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 35 · prototype

```
void PlainProps::Print(FUtf8Builder & Out,ELeafWidth Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-306338"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 37 · prototype

```
void PlainProps::Print(FUtf8Builder & Out,bool Value)
```

[Разбор связанной реализации](symbols-0306.md#sym-305047)

<a id="sym-306339"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 38 · prototype

```
void PlainProps::Print(FUtf8Builder & Out,int8 Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-306340"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 39 · prototype

```
void PlainProps::Print(FUtf8Builder & Out,int16 Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-306341"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 40 · prototype

```
void PlainProps::Print(FUtf8Builder & Out,int32 Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-306342"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 41 · prototype

```
void PlainProps::Print(FUtf8Builder & Out,int64 Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-306343"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 42 · prototype

```
void PlainProps::Print(FUtf8Builder & Out,uint8 Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-306344"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 43 · prototype

```
void PlainProps::Print(FUtf8Builder & Out,uint16 Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-306345"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 44 · prototype

```
void PlainProps::Print(FUtf8Builder & Out,uint32 Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-306346"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 45 · prototype

```
void PlainProps::Print(FUtf8Builder & Out,uint64 Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-306347"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 46 · prototype

```
void PlainProps::Print(FUtf8Builder & Out,float Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-306348"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 47 · prototype

```
void PlainProps::Print(FUtf8Builder & Out,double Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-306349"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 48 · prototype

```
void PlainProps::Print(FUtf8Builder & Out,char8_t Value)
```

[Разбор связанной реализации](symbols-0306.md#sym-305048)

<a id="sym-306350"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 49 · prototype

```
void PlainProps::Print(FUtf8Builder & Out,char16_t Value)
```

[Разбор связанной реализации](symbols-0306.md#sym-305049)

<a id="sym-306351"></a>

## PlainProps::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 50 · prototype

```
void PlainProps::Print(FUtf8Builder & Out,char32_t Value)
```

[Разбор связанной реализации](symbols-0306.md#sym-305050)

<a id="sym-306352"></a>

## PlainProps::PrintHex

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 52 · function

```
void PlainProps::PrintHex(FUtf8Builder & Out,T Value)
```

AST · строки 52–55

```
54 Операция — static_assert(!sizeof(T), "Unsupported type for PrintHex");
```

<a id="sym-306353"></a>

## PlainProps::PrintHex

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 56 · prototype

```
void PlainProps::PrintHex(FUtf8Builder & Out,uint8 Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-306354"></a>

## PlainProps::PrintHex

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 57 · prototype

```
void PlainProps::PrintHex(FUtf8Builder & Out,uint16 Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-306355"></a>

## PlainProps::PrintHex

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 58 · prototype

```
void PlainProps::PrintHex(FUtf8Builder & Out,uint32 Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-306356"></a>

## PlainProps::PrintHex

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 59 · prototype

```
void PlainProps::PrintHex(FUtf8Builder & Out,uint64 Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-306357"></a>

## PlainProps::PrintMemberSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 63 · prototype

```
void PlainProps::PrintMemberSchema(FUtf8Builder & Out,const FIds & Ids,FMemberSchema Member)
```

[Разбор связанной реализации](symbols-0306.md#sym-305059)

<a id="sym-306358"></a>

## PlainProps::PrintYamlBatch

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 64 · prototype

```
void PlainProps::PrintYamlBatch(FUtf8Builder & Out,const FBatchIds & Ids,TConstArrayView<FStructView> Objects)
```

[Разбор связанной реализации](symbols-0306.md#sym-305174)

<a id="sym-306359"></a>

## PlainProps::PrintJsonBatch

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 65 · prototype

```
void PlainProps::PrintJsonBatch(FUtf8Builder & Out,const FBatchIds & Ids,TConstArrayView<FStructView> Objects)
```

[Разбор связанной реализации](symbols-0306.md#sym-305175)

<a id="sym-306360"></a>

## PlainProps::PrintDiff

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 66 · prototype

```
void PlainProps::PrintDiff(FUtf8Builder & Out,const FIds & Ids,const FDiffPath & Diff)
```

[Разбор связанной реализации](symbols-0306.md#sym-305253)

<a id="sym-306361"></a>

## PlainProps::PrintDiff

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 67 · prototype

```
void PlainProps::PrintDiff(FUtf8Builder & Out,const FBatchIds & Ids,const FReadDiffPath & Diff)
```

[Разбор связанной реализации](symbols-0306.md#sym-305255)

<a id="sym-306362"></a>

## PlainProps::PrintDiffs

Plugins/Experimental/PlainProps/Source/Public/PlainPropsPrint.h, строка 68 · prototype

```
void PlainProps::PrintDiffs(FUtf8Builder & Out,const FIds & Ids,TConstArrayView<FDiffPath> Diffs)
```

[Разбор связанной реализации](symbols-0306.md#sym-305254)

<a id="sym-306363"></a>

## PlainProps::ValidateSchemas

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 30 · prototype

```
const FSchemaBatch * PlainProps::ValidateSchemas(FMemoryView Schemas)
```

[Разбор связанной реализации](symbols-0306.md#sym-305261)

Комментарий исходника

```
@param Schemas must outlive read batch
```

<a id="sym-306364"></a>

## PlainProps::MountReadSchemas

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 31 · prototype

```
FSchemaBatchId PlainProps::MountReadSchemas(const FSchemaBatch * Schemas)
```

[Разбор связанной реализации](symbols-0306.md#sym-305262)

<a id="sym-306365"></a>

## PlainProps::UnmountReadSchemas

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 32 · prototype

```
const FSchemaBatch * PlainProps::UnmountReadSchemas(FSchemaBatchId Batch)
```

[Разбор связанной реализации](symbols-0306.md#sym-305263)

<a id="sym-306366"></a>

## PlainProps::NumStructSchemas

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 34 · prototype

```
uint32 PlainProps::NumStructSchemas(FSchemaBatchId Batch)
```

[Разбор связанной реализации](symbols-0306.md#sym-305264)

<a id="sym-306367"></a>

## PlainProps::ResolveStructSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 35 · prototype

```
const FStructSchema & PlainProps::ResolveStructSchema(FSchemaBatchId Batch,FStructSchemaId Id)
```

[Разбор связанной реализации](symbols-0306.md#sym-305266)

<a id="sym-306368"></a>

## PlainProps::ResolveEnumSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 36 · prototype

```
const FEnumSchema & PlainProps::ResolveEnumSchema(FSchemaBatchId Batch,FEnumSchemaId Id)
```

[Разбор связанной реализации](symbols-0306.md#sym-305267)

<a id="sym-306369"></a>

## PlainProps::ResolveUntranslatedNestedScope

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 37 · prototype

```
FNestedScope PlainProps::ResolveUntranslatedNestedScope(FSchemaBatchId Batch,FNestedScopeId Id)
```

[Разбор связанной реализации](symbols-0306.md#sym-305268)

<a id="sym-306370"></a>

## PlainProps::ResolveUntranslatedParametricType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 38 · prototype

```
FParametricTypeView PlainProps::ResolveUntranslatedParametricType(FSchemaBatchId Batch,FParametricTypeId Id)
```

[Разбор связанной реализации](symbols-0306.md#sym-305269)

<a id="sym-306371"></a>

## PlainProps::FByteReader::FByteReader

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 49 · prototype

```
PlainProps::FByteReader::FByteReader()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-306372"></a>

## PlainProps::FByteReader::FByteReader

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 50 · function

```
PlainProps::FByteReader::FByteReader(FMemoryView View)
```

AST · строки 50–50

```
50 Инициализирует — : FByteReader(static_cast<const uint8*>(View.GetData()), View.GetSize())
50 Пустое тело функции.
```

<a id="sym-306373"></a>

## PlainProps::FByteReader::FByteReader

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 51 · function

```
PlainProps::FByteReader::FByteReader(const uint8 * Data,uint64 NumBytes)
```

AST · строки 51–51

```
51 Инициализирует — : FByteReader(Data, Data + NumBytes)
51 Пустое тело функции.
```

<a id="sym-306374"></a>

## PlainProps::FByteReader::FByteReader

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 52 · function

```
PlainProps::FByteReader::FByteReader(const uint8 * InBegin,const uint8 * InEnd)
```

AST · строки 52–57

```
53 Инициализирует — : It(InBegin) #if DO_CHECK , End(InEnd)
57 Пустое тело функции.
```

<a id="sym-306375"></a>

## PlainProps::FByteReader::GrabBytes

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 59 · function

```
const uint8 * PlainProps::FByteReader::GrabBytes(uint64 NumBytes)
```

AST · строки 59–67

```
61 Ветка препроцессора — #if DO_CHECK
62   Вызывает check(It + NumBytes <= End)
64 Объявляет — const uint8* Out = It;
65 Обновляет It операцией += с NumBytes
66 Возвращает Out
```

<a id="sym-306376"></a>

## PlainProps::FByteReader::GrabSlice

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 69 · function

```
FMemoryView PlainProps::FByteReader::GrabSlice(uint64 NumBytes)
```

AST · строки 69–72

```
71 Возвращает FMemoryView(GrabBytes(NumBytes), NumBytes)
```

<a id="sym-306377"></a>

## PlainProps::FByteReader::GrabSkippableSlice

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 74 · function

```
FMemoryView PlainProps::FByteReader::GrabSkippableSlice()
```

AST · строки 74–77

```
76 Возвращает GrabSlice(GrabVarIntU())
```

<a id="sym-306378"></a>

## PlainProps::FByteReader::GrabByte

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 79 · function

```
uint8 PlainProps::FByteReader::GrabByte()
```

AST · строки 79–82

```
81 Возвращает *GrabBytes(1)
```

<a id="sym-306379"></a>

## PlainProps::FByteReader::Grab

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 85 · function

```
T PlainProps::FByteReader::Grab()
```

AST · строки 85–88

```
87 Возвращает FPlatformMemory::ReadUnaligned<T>(GrabBytes(sizeof(T)))
```

<a id="sym-306380"></a>

## PlainProps::FByteReader::GrabVarIntU

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 90 · function

```
uint64 PlainProps::FByteReader::GrabVarIntU()
```

AST · строки 90–102

```
92 Ветка препроцессора — #if DO_CHECK
93   Вызывает checkSlow(It < End)
95 Объявляет — uint32 NumBytesRead;
96 Объявляет — uint64 Out = ReadVarUInt(It, NumBytesRead);
97 Обновляет It операцией += с NumBytesRead
98 Ветка препроцессора — #if DO_CHECK
99   Вызывает checkSlow(It <= End)
101 Возвращает Out
```

<a id="sym-306381"></a>

## PlainProps::FByteReader::Peek

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 104 · function

```
const uint8 * PlainProps::FByteReader::Peek() const
```

AST · строки 104–104

```
104 Возвращает It
```

<a id="sym-306382"></a>

## PlainProps::FByteReader::PeekSkippableSlice

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 106 · function

```
FMemoryView PlainProps::FByteReader::PeekSkippableSlice() const
```

AST · строки 106–106

```
106 Возвращает FByteReader(*this).GrabSkippableSlice()
```

<a id="sym-306383"></a>

## PlainProps::FByteReader::SkipAlignmentPadding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 109 · function

```
void PlainProps::FByteReader::SkipAlignmentPadding()
```

AST · строки 109–115

```
111 Цикл — for (; !IsAligned(It, alignof(T)); ++It)
113   Вызывает check(*It == 0)
```

<a id="sym-306384"></a>

## PlainProps::FByteReader::CheckEmpty

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 117 · function

```
void PlainProps::FByteReader::CheckEmpty() const
```

AST · строки 117–122

```
119 Ветка препроцессора — #if DO_CHECK
120   Вызывает check(It == End)
```

<a id="sym-306385"></a>

## PlainProps::FByteReader::CheckNonEmpty

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 123 · function

```
void PlainProps::FByteReader::CheckNonEmpty() const
```

AST · строки 123–128

```
125 Ветка препроцессора — #if DO_CHECK
126   Вызывает check(It != End)
```

<a id="sym-306386"></a>

## PlainProps::FByteReader::CheckSize

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 129 · function

```
void PlainProps::FByteReader::CheckSize(int64 ExpectedSize) const
```

AST · строки 129–134

```
131 Ветка препроцессора — #if DO_CHECK
132   Вызывает check(End - It == ExpectedSize)
```

<a id="sym-306387"></a>

## PlainProps::FByteReader::CheckableSize

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 136 · function

```
uint64 PlainProps::FByteReader::CheckableSize() const
```

AST · строки 136–143

```
138 Ветка препроцессора — #if DO_CHECK
139   Возвращает static_cast<uint64>(End - It)
140   Ветка препроцессора — #else
141     Возвращает 0
```

<a id="sym-306388"></a>

## PlainProps::FBitCacheReader::GrabNext

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 152 · function

```
bool PlainProps::FBitCacheReader::GrabNext(FByteReader & Bytes)
```

AST · строки 152–163

```
154 Обновляет BitIt операцией <<= с 1
156 Если (BitIt == 0)
158   Записывает в Bits значение Bytes.GrabByte()
159   Записывает в BitIt значение 1
162 Возвращает !!(Bits & BitIt)
```

<a id="sym-306389"></a>

## PlainProps::FBitCacheReader::Skip

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 165 · function

```
FORCENOINLINE void PlainProps::FBitCacheReader::Skip(uint32 Num,FByteReader & Bytes)
```

AST · строки 165–182

```
167 Объявляет — uint32 NumCached = 1 + FMath::CountLeadingZeros8(BitIt);
169 Если (NumCached > Num)
171   Обновляет BitIt операцией <<= с Num
173 Иначе
175   Объявляет — uint32 NumUncached = Num - NumCached;
178   Объявляет — uint32 NumBytes = Align(NumUncached + 1, 8) / 8;
179   Записывает в Bits значение Bytes.GrabBytes(NumBytes)[NumBytes - 1]
180   Записывает в BitIt значение 1 << (NumUncached % 8)
```

<a id="sym-306390"></a>

## PlainProps::FStructSchemaHandle::Resolve

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 192 · function

```
const FStructSchema & PlainProps::FStructSchemaHandle::Resolve() const
```

Возвращает результат ResolveStructSchema с аргументами Batch, Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 192–192

```
192 Возвращает ResolveStructSchema(Batch, Id)
```

<a id="sym-306391"></a>

## PlainProps::FLeafView::AsBool

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 216 · function

```
bool PlainProps::FLeafView::AsBool() const
```

AST · строки 216–216

```
216 Возвращает As<bool>()
```

<a id="sym-306392"></a>

## PlainProps::FLeafView::AsS8

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 217 · function

```
int8 PlainProps::FLeafView::AsS8() const
```

AST · строки 217–217

```
217 Возвращает As<int8>()
```

<a id="sym-306393"></a>

## PlainProps::FLeafView::AsU8

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 218 · function

```
uint8 PlainProps::FLeafView::AsU8() const
```

AST · строки 218–218

```
218 Возвращает As<uint8>()
```

<a id="sym-306394"></a>

## PlainProps::FLeafView::AsS16

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 219 · function

```
int16 PlainProps::FLeafView::AsS16() const
```

AST · строки 219–219

```
219 Возвращает As<int16>()
```

<a id="sym-306395"></a>

## PlainProps::FLeafView::AsU16

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 220 · function

```
uint16 PlainProps::FLeafView::AsU16() const
```

AST · строки 220–220

```
220 Возвращает As<uint16>()
```

<a id="sym-306396"></a>

## PlainProps::FLeafView::AsS32

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 221 · function

```
int32 PlainProps::FLeafView::AsS32() const
```

AST · строки 221–221

```
221 Возвращает As<int32>()
```

<a id="sym-306397"></a>

## PlainProps::FLeafView::AsU32

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 222 · function

```
uint32 PlainProps::FLeafView::AsU32() const
```

AST · строки 222–222

```
222 Возвращает As<uint32>()
```

<a id="sym-306398"></a>

## PlainProps::FLeafView::AsS64

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 223 · function

```
int64 PlainProps::FLeafView::AsS64() const
```

AST · строки 223–223

```
223 Возвращает As<int64>()
```

<a id="sym-306399"></a>

## PlainProps::FLeafView::AsU64

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 224 · function

```
uint64 PlainProps::FLeafView::AsU64() const
```

AST · строки 224–224

```
224 Возвращает As<uint64>()
```

<a id="sym-306400"></a>

## PlainProps::FLeafView::AsDouble

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 225 · function

```
double PlainProps::FLeafView::AsDouble() const
```

AST · строки 225–225

```
225 Возвращает As<double>()
```

<a id="sym-306401"></a>

## PlainProps::FLeafView::AsFloat

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 226 · function

```
float PlainProps::FLeafView::AsFloat() const
```

AST · строки 226–226

```
226 Возвращает As<float>()
```

<a id="sym-306402"></a>

## PlainProps::FLeafView::AsHex8

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 227 · function

```
uint8 PlainProps::FLeafView::AsHex8() const
```

AST с фрагментами · строки 227–227

```
227 Возвращает As<uint8, {ELeafType::Hex, ELeafWidth::B8}>()
```

<a id="sym-306403"></a>

## PlainProps::FLeafView::AsHex16

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 228 · function

```
uint16 PlainProps::FLeafView::AsHex16() const
```

AST с фрагментами · строки 228–228

```
228 Возвращает As<uint16, {ELeafType::Hex, ELeafWidth::B16}>()
```

<a id="sym-306404"></a>

## PlainProps::FLeafView::AsHex32

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 229 · function

```
uint32 PlainProps::FLeafView::AsHex32() const
```

AST с фрагментами · строки 229–229

```
229 Возвращает As<uint32, {ELeafType::Hex, ELeafWidth::B32}>()
```

<a id="sym-306405"></a>

## PlainProps::FLeafView::AsHex64

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 230 · function

```
uint64 PlainProps::FLeafView::AsHex64() const
```

AST с фрагментами · строки 230–230

```
230 Возвращает As<uint64, {ELeafType::Hex, ELeafWidth::B64}>()
```

<a id="sym-306406"></a>

## PlainProps::FLeafView::AsChar8

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 231 · function

```
char8_t PlainProps::FLeafView::AsChar8() const
```

AST · строки 231–231

```
231 Возвращает As<char8_t>()
```

<a id="sym-306407"></a>

## PlainProps::FLeafView::AsChar16

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 232 · function

```
char16_t PlainProps::FLeafView::AsChar16() const
```

AST · строки 232–232

```
232 Возвращает As<char16_t>()
```

<a id="sym-306408"></a>

## PlainProps::FLeafView::AsChar32

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 233 · function

```
char32_t PlainProps::FLeafView::AsChar32() const
```

AST · строки 233–233

```
233 Возвращает As<char32_t>()
```

<a id="sym-306409"></a>

## PlainProps::FLeafView::AsUnderlyingValue

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 236 · function

```
T PlainProps::FLeafView::AsUnderlyingValue() const
```

AST · строки 236–239

```
238 Возвращает As<T, FUnpackedLeafType{ELeafType::Enum, ReflectArithmetic<T>.Width}>()
```

<a id="sym-306410"></a>

## PlainProps::FLeafView::As

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 249 · function

```
bool PlainProps::FLeafView::As() const
```

AST · строки 249–253

```
251 Вызывает check(Leaf == ReflectLeaf<bool>)
252 Возвращает Value.bValue
```

<a id="sym-306411"></a>

## PlainProps::FRangeView::Num

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 318 · function

```
uint64 PlainProps::FRangeView::Num() const
```

AST · строки 318–318

```
318 Возвращает NumItems
```

<a id="sym-306412"></a>

## PlainProps::FRangeView::IsEmpty

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 319 · function

```
bool PlainProps::FRangeView::IsEmpty() const
```

Результат определяет оператор == для левого операнда NumItems и правого операнда 0.

AST · строки 319–319

```
319 Возвращает NumItems == 0
```

<a id="sym-306413"></a>

## PlainProps::FRangeView::GetItemType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 320 · function

```
FMemberType PlainProps::FRangeView::GetItemType() const
```

AST · строки 320–320

```
320 Возвращает Schema.ItemType
```

<a id="sym-306414"></a>

## PlainProps::FRangeView::IsLeafRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 321 · function

```
bool PlainProps::FRangeView::IsLeafRange() const
```

AST · строки 321–321

```
321 Возвращает Schema.ItemType.GetKind() == EMemberKind::Leaf
```

<a id="sym-306415"></a>

## PlainProps::FRangeView::IsStructRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 322 · function

```
bool PlainProps::FRangeView::IsStructRange() const
```

AST · строки 322–322

```
322 Возвращает Schema.ItemType.GetKind() == EMemberKind::Struct
```

<a id="sym-306416"></a>

## PlainProps::FRangeView::IsNestedRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 323 · function

```
bool PlainProps::FRangeView::IsNestedRange() const
```

AST · строки 323–323

```
323 Возвращает Schema.ItemType.GetKind() == EMemberKind::Range
```

<a id="sym-306417"></a>

## PlainProps::FRangeView::AsLeaves

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 325 · prototype

```
FLeafRangeView PlainProps::FRangeView::AsLeaves() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305270)

<a id="sym-306418"></a>

## PlainProps::FRangeView::AsStructs

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 326 · prototype

```
FStructRangeView PlainProps::FRangeView::AsStructs() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305271)

<a id="sym-306419"></a>

## PlainProps::FRangeView::AsRanges

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 327 · prototype

```
FNestedRangeView PlainProps::FRangeView::AsRanges() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305272)

<a id="sym-306420"></a>

## PlainProps::FBoolRangeIterator::FBoolRangeIterator

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 345 · function

```
PlainProps::FBoolRangeIterator::FBoolRangeIterator(const uint8 * Data,uint64 Idx)
```

AST · строки 345–348

```
346 Инициализирует — : Byte(Data + Idx / 8) , Mask(1u << (Idx % 8))
348 Пустое тело функции.
```

<a id="sym-306421"></a>

## PlainProps::FBoolRangeIterator::operator *

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 350 · function

```
bool PlainProps::FBoolRangeIterator::operator *() const
```

AST · строки 350–353

```
352 Возвращает !!((*Byte) & Mask)
```

<a id="sym-306422"></a>

## PlainProps::FBoolRangeIterator::operator ++

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 355 · function

```
FBoolRangeIterator & PlainProps::FBoolRangeIterator::operator ++()
```

Границы Ctags · строки 355–364

```
357 Обновляет Mask операцией <<= с 1
358 Если (Mask == 0x100)
360   Операция — ++Byte
361   Записывает в Mask значение 1
363 Возвращает *this
```

<a id="sym-306423"></a>

## PlainProps::FBoolRangeIterator::operator ++

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 366 · function

```
FBoolRangeIterator PlainProps::FBoolRangeIterator::operator ++(int)
```

AST с фрагментами · строки 366–371

```
368 Объявляет — FBoolRangeIterator Tmp(*this);
369 Фрагмент с неоднозначным синтаксисом — operator++()
369 Операция — ;
370 Возвращает Tmp
```

<a id="sym-306424"></a>

## PlainProps::FBoolRangeIterator::operator !=

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 373 · function

```
bool PlainProps::FBoolRangeIterator::operator !=(FBoolRangeIterator Rhs)
```

AST · строки 373–376

```
375 Возвращает Byte != Rhs.Byte || Mask != Rhs.Mask
```

<a id="sym-306425"></a>

## PlainProps::FBoolRangeView::FBoolRangeView

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 386 · function

```
PlainProps::FBoolRangeView::FBoolRangeView(const void * Bits,uint64 Num)
```

AST · строки 386–389

```
387 Инициализирует — : Data(static_cast<const uint8*>(Bits)) , NumBits(Num)
389 Пустое тело функции.
```

<a id="sym-306426"></a>

## PlainProps::FBoolRangeView::Num

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 391 · function

```
uint64 PlainProps::FBoolRangeView::Num() const
```

AST · строки 391–391

```
391 Возвращает NumBits
```

<a id="sym-306427"></a>

## PlainProps::FBoolRangeView::operator []

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 392 · function

```
bool PlainProps::FBoolRangeView::operator [](uint64 Idx) const
```

AST · строки 392–392

```
392 Возвращает *FBoolRangeIterator(Data, Idx)
```

<a id="sym-306428"></a>

## PlainProps::FBoolRangeView::Copy

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 393 · prototype

```
void PlainProps::FBoolRangeView::Copy(void * Dst,uint64 NumBytes) const
```

[Разбор связанной реализации](symbols-0307.md#sym-306441)

<a id="sym-306429"></a>

## PlainProps::FBoolRangeView::begin

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 394 · function

```
FBoolRangeIterator PlainProps::FBoolRangeView::begin() const
```

Возвращает результат FBoolRangeIterator с аргументами Data, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–394

```
394 Возвращает FBoolRangeIterator(Data, 0)
```

<a id="sym-306430"></a>

## PlainProps::FBoolRangeView::end

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 395 · function

```
FBoolRangeIterator PlainProps::FBoolRangeView::end() const
```

Возвращает результат FBoolRangeIterator с аргументами Data, NumBits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–395

```
395 Возвращает FBoolRangeIterator(Data, NumBits)
```

<a id="sym-306431"></a>

## PlainProps::GetNum

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 401 · function

```
uint64 PlainProps::GetNum(const FBoolRangeView & Range)
```

AST · строки 401–401

```
401 Возвращает Range.NumBits
```

<a id="sym-306432"></a>

## PlainProps::TRangeView::TRangeView

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 410 · function

```
PlainProps::TRangeView::TRangeView(const T * InData,uint64 InNum)
```

AST · строки 410–413

```
411 Инициализирует — : Data(InData) , NumItems(InNum)
413 Пустое тело функции.
```

<a id="sym-306433"></a>

## PlainProps::TRangeView::Num

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 415 · function

```
uint64 PlainProps::TRangeView::Num() const
```

AST · строки 415–415

```
415 Возвращает NumItems
```

<a id="sym-306434"></a>

## PlainProps::TRangeView::operator []

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 416 · function

```
T PlainProps::TRangeView::operator [](uint64 Idx) const
```

AST · строки 416–416

```
416 Вызывает check(Idx < NumItems)
416 Возвращает Data[Idx]
```

<a id="sym-306435"></a>

## PlainProps::TRangeView::Copy

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 417 · prototype

```
void PlainProps::TRangeView::Copy(void * Dst,uint64 NumBytes) const
```

[Разбор связанной реализации](symbols-0307.md#sym-306442)

<a id="sym-306436"></a>

## PlainProps::TRangeView::begin

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 418 · function

```
const T * PlainProps::TRangeView::begin() const
```

AST · строки 418–418

```
418 Возвращает Data
```

<a id="sym-306437"></a>

## PlainProps::TRangeView::end

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 419 · function

```
const T * PlainProps::TRangeView::end() const
```

AST · строки 419–419

```
419 Возвращает Data + NumItems
```

<a id="sym-306438"></a>

## PlainProps::GetNum

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 424 · function

```
uint64 PlainProps::GetNum(const TRangeView & Range)
```

AST · строки 424–424

```
424 Возвращает Range.NumItems
```

<a id="sym-306439"></a>

## PlainProps::GetData

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 425 · function

```
const T * PlainProps::GetData(const TRangeView & Range)
```

AST · строки 425–425

```
425 Возвращает Range.Data
```

<a id="sym-306440"></a>

## PlainProps::EqualItems

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 430 · function

```
bool PlainProps::EqualItems(RangeTypeA && A,RangeTypeB && B)
```

AST · строки 430–447

```
432 Если (static_cast<uint64>(GetNum(A)) != static_cast<uint64>(GetNum(B)))
434   Возвращает false
437 Объявляет — auto BIt = std::begin(B);
438 Перебор — for (auto bA : A)
440   Если (bA != *BIt++)
442     Возвращает false
446 Возвращает true
```

<a id="sym-306441"></a>

## PlainProps::FBoolRangeView::Copy

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 449 · function

```
void PlainProps::FBoolRangeView::Copy(void * Dst,uint64 NumBytes) const
```

AST · строки 449–457

```
451 Вызывает check(NumBytes == NumBits)
452 Объявляет — bool* bOut = static_cast<bool*>(Dst);
453 Перебор — for (bool b : *this)
455   Записывает в *bOut++ значение b
```

<a id="sym-306442"></a>

## PlainProps::TRangeView::Copy

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 460 · function

```
void PlainProps::TRangeView::Copy(void * Dst,uint64 NumBytes) const
```

AST · строки 460–467

```
462 Вызывает check(NumBytes == NumItems * sizeof(T))
463 Если (NumBytes)
465   Вызывает FMemory::Memcpy(Dst, Data, NumBytes)
```

<a id="sym-306443"></a>

## PlainProps::FLeafRangeView::FLeafRangeView

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 474 · function

```
PlainProps::FLeafRangeView::FLeafRangeView(FUnpackedLeafType Leaf,FSchemaBatchId InBatch,FOptionalEnumSchemaId InEnum,uint64 Num,const uint8 * Data)
```

AST · строки 474–481

```
475 Инициализирует — : Type(Leaf.Type) , Width(Leaf.Width) , Batch(InBatch) , Enum(InEnum) , NumItems(Num) , Values(Data)
481 Пустое тело функции.
```

<a id="sym-306444"></a>

## PlainProps::FLeafRangeView::Num

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 483 · function

```
uint64 PlainProps::FLeafRangeView::Num() const
```

AST · строки 483–483

```
483 Возвращает NumItems
```

<a id="sym-306445"></a>

## PlainProps::FLeafRangeView::As

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 491 · function

```
auto PlainProps::FLeafRangeView::As() const
```

AST · строки 491–495

```
493 Вызывает check(FUnpackedLeafType(Type, Width) == ExpectedLeaf)
494 Возвращает TRangeView<T>(reinterpret_cast<const T*>(Values), NumItems)
```

<a id="sym-306446"></a>

## PlainProps::FLeafRangeView::As

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 497 · function

```
auto PlainProps::FLeafRangeView::As() const
```

Возвращает результат AsBools без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–497

```
497 Возвращает AsBools()
```

<a id="sym-306447"></a>

## PlainProps::FLeafRangeView::AsBools

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 499 · function

```
FBoolRangeView PlainProps::FLeafRangeView::AsBools() const
```

AST · строки 499–503

```
501 Вызывает check(Type == ELeafType::Bool)
502 Возвращает FBoolRangeView(Values, NumItems)
```

<a id="sym-306448"></a>

## PlainProps::FLeafRangeView::AsUnderlyingValues

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 506 · function

```
auto PlainProps::FLeafRangeView::AsUnderlyingValues() const
```

AST · строки 506–509

```
508 Возвращает As<T, FUnpackedLeafType{ELeafType::Enum, ReflectArithmetic<T>.Width}>()
```

<a id="sym-306449"></a>

## PlainProps::FLeafRangeView::AsS8s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 511 · function

```
TRangeView<int8> PlainProps::FLeafRangeView::AsS8s() const
```

AST · строки 511–511

```
511 Возвращает As< int8>()
```

<a id="sym-306450"></a>

## PlainProps::FLeafRangeView::AsU8s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 512 · function

```
TRangeView<uint8> PlainProps::FLeafRangeView::AsU8s() const
```

AST · строки 512–512

```
512 Возвращает As<uint8>()
```

<a id="sym-306451"></a>

## PlainProps::FLeafRangeView::AsS16s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 513 · function

```
TRangeView<int16> PlainProps::FLeafRangeView::AsS16s() const
```

AST · строки 513–513

```
513 Возвращает As< int16>()
```

<a id="sym-306452"></a>

## PlainProps::FLeafRangeView::AsU16s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 514 · function

```
TRangeView<uint16> PlainProps::FLeafRangeView::AsU16s() const
```

AST · строки 514–514

```
514 Возвращает As<uint16>()
```

<a id="sym-306453"></a>

## PlainProps::FLeafRangeView::AsS32s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 515 · function

```
TRangeView<int32> PlainProps::FLeafRangeView::AsS32s() const
```

AST · строки 515–515

```
515 Возвращает As< int32>()
```

<a id="sym-306454"></a>

## PlainProps::FLeafRangeView::AsU32s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 516 · function

```
TRangeView<uint32> PlainProps::FLeafRangeView::AsU32s() const
```

AST · строки 516–516

```
516 Возвращает As<uint32>()
```

<a id="sym-306455"></a>

## PlainProps::FLeafRangeView::AsS64s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 517 · function

```
TRangeView<int64> PlainProps::FLeafRangeView::AsS64s() const
```

AST · строки 517–517

```
517 Возвращает As< int64>()
```

<a id="sym-306456"></a>

## PlainProps::FLeafRangeView::AsU64s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 518 · function

```
TRangeView<uint64> PlainProps::FLeafRangeView::AsU64s() const
```

AST · строки 518–518

```
518 Возвращает As<uint64>()
```

<a id="sym-306457"></a>

## PlainProps::FLeafRangeView::AsFloats

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 519 · function

```
TRangeView<float> PlainProps::FLeafRangeView::AsFloats() const
```

AST · строки 519–519

```
519 Возвращает As<float>()
```

<a id="sym-306458"></a>

## PlainProps::FLeafRangeView::AsDoubles

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 520 · function

```
TRangeView<double> PlainProps::FLeafRangeView::AsDoubles() const
```

AST · строки 520–520

```
520 Возвращает As<double>()
```

<a id="sym-306459"></a>

## PlainProps::FLeafRangeView::AsHex8s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 521 · function

```
TRangeView<uint8> PlainProps::FLeafRangeView::AsHex8s() const
```

AST с фрагментами · строки 521–521

```
521 Возвращает As<uint8, {ELeafType::Hex, ELeafWidth::B8}>()
```

<a id="sym-306460"></a>

## PlainProps::FLeafRangeView::AsHex16s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 522 · function

```
TRangeView<uint16> PlainProps::FLeafRangeView::AsHex16s() const
```

AST с фрагментами · строки 522–522

```
522 Возвращает As<uint16, {ELeafType::Hex, ELeafWidth::B16}>()
```

<a id="sym-306461"></a>

## PlainProps::FLeafRangeView::AsHex32s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 523 · function

```
TRangeView<uint32> PlainProps::FLeafRangeView::AsHex32s() const
```

AST с фрагментами · строки 523–523

```
523 Возвращает As<uint32, {ELeafType::Hex, ELeafWidth::B32}>()
```

<a id="sym-306462"></a>

## PlainProps::FLeafRangeView::AsHex64s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 524 · function

```
TRangeView<uint64> PlainProps::FLeafRangeView::AsHex64s() const
```

AST с фрагментами · строки 524–524

```
524 Возвращает As<uint64, {ELeafType::Hex, ELeafWidth::B64}>()
```

<a id="sym-306463"></a>

## PlainProps::FLeafRangeView::AsUtf8

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 525 · function

```
TRangeView<char8_t> PlainProps::FLeafRangeView::AsUtf8() const
```

AST · строки 525–525

```
525 Возвращает As<char8_t>()
```

<a id="sym-306464"></a>

## PlainProps::FLeafRangeView::AsUtf16

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 526 · function

```
TRangeView<char16_t> PlainProps::FLeafRangeView::AsUtf16() const
```

AST · строки 526–526

```
526 Возвращает As<char16_t>()
```

<a id="sym-306465"></a>

## PlainProps::FLeafRangeView::AsUtf32

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 527 · function

```
TRangeView<char32_t> PlainProps::FLeafRangeView::AsUtf32() const
```

AST · строки 527–527

```
527 Возвращает As<char32_t>()
```

<a id="sym-306466"></a>

## PlainProps::FLeafRangeView::AsLoadView

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 529 · prototype

```
FLeafRangeLoadView PlainProps::FLeafRangeView::AsLoadView() const
```

[Разбор связанной реализации](symbols-0307.md#sym-306237)

<a id="sym-306467"></a>

## PlainProps::FNestedRangeIterator::FNestedRangeIterator

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 554 · function

```
PlainProps::FNestedRangeIterator::FNestedRangeIterator(const FRangeSchema & InSchema,FMemoryView Data)
```

AST · строки 554–557

```
555 Инициализирует — : Schema(InSchema) , ByteIt(Data)
557 Пустое тело функции.
```

<a id="sym-306468"></a>

## PlainProps::FNestedRangeIterator::operator *

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 559 · prototype

```
FRangeView PlainProps::FNestedRangeIterator::operator *() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305273)

<a id="sym-306469"></a>

## PlainProps::FNestedRangeIterator::operator !=

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 560 · function

```
bool PlainProps::FNestedRangeIterator::operator !=(const FNestedRangeIterator & Rhs) const
```

AST · строки 560–560

```
560 Возвращает ByteIt.Peek() != Rhs.ByteIt.Peek()
```

<a id="sym-306470"></a>

## PlainProps::FNestedRangeIterator::operator ++

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 561 · prototype

```
void PlainProps::FNestedRangeIterator::operator ++()
```

[Разбор связанной реализации](symbols-0306.md#sym-305274)

<a id="sym-306471"></a>

## PlainProps::FStructRangeIterator::FStructRangeIterator

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 571 · function

```
PlainProps::FStructRangeIterator::FStructRangeIterator(const FStructSchemaHandle & InSchema,FMemoryView Data)
```

AST · строки 571–574

```
572 Инициализирует — : Schema(InSchema) , ByteIt(Data)
574 Пустое тело функции.
```

<a id="sym-306472"></a>

## PlainProps::FStructRangeIterator::operator *

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 576 · function

```
FStructView PlainProps::FStructRangeIterator::operator *() const
```

AST · строки 576–576

```
576 Возвращает { Schema, FByteReader(ByteIt.PeekSkippableSlice()) }
```

<a id="sym-306473"></a>

## PlainProps::FStructRangeIterator::operator !=

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 577 · function

```
bool PlainProps::FStructRangeIterator::operator !=(const FStructRangeIterator & Rhs) const
```

AST · строки 577–577

```
577 Возвращает ByteIt.Peek() != Rhs.ByteIt.Peek()
```

<a id="sym-306474"></a>

## PlainProps::FStructRangeIterator::operator ++

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 578 · function

```
void PlainProps::FStructRangeIterator::operator ++()
```

AST · строки 578–578

```
578 Операция — (void)ByteIt.GrabSkippableSlice()
```

<a id="sym-306475"></a>

## PlainProps::TStructuralRangeView::TStructuralRangeView

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 586 · function

```
PlainProps::TStructuralRangeView::TStructuralRangeView(uint64 N,FMemoryView D,SchemaType S)
```

AST · строки 586–586

```
586 Инициализирует — : NumItems(N), Data(D), Schema(S)
586 Пустое тело функции.
```

<a id="sym-306476"></a>

## PlainProps::TStructuralRangeView::Num

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 588 · function

```
uint64 PlainProps::TStructuralRangeView::Num() const
```

AST · строки 588–588

```
588 Возвращает NumItems
```

<a id="sym-306477"></a>

## PlainProps::TStructuralRangeView::GetSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 589 · function

```
const SchemaType & PlainProps::TStructuralRangeView::GetSchema() const
```

Границы Ctags · строки 589–589

```
589 Возвращает Schema
```

<a id="sym-306478"></a>

## PlainProps::TStructuralRangeView::begin

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 590 · function

```
IteratorType PlainProps::TStructuralRangeView::begin() const
```

Возвращает результат IteratorType с аргументами Schema, Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 590–590

```
590 Возвращает IteratorType(Schema, Data)
```

<a id="sym-306479"></a>

## PlainProps::TStructuralRangeView::end

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 591 · function

```
IteratorType PlainProps::TStructuralRangeView::end() const
```

AST · строки 591–591

```
591 Возвращает IteratorType(Schema, FMemoryView(Data.GetDataEnd(), 0))
```

<a id="sym-306480"></a>

## PlainProps::FMemberReader::FMemberReader

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 629 · function

```
PlainProps::FMemberReader::FMemberReader(FStructView Struct)
```

AST · строки 629–629

```
629 Инициализирует — : FMemberReader(Struct.Schema.Resolve(), Struct.Values, Struct.Schema.Batch)
629 Пустое тело функции.
```

<a id="sym-306481"></a>

## PlainProps::FMemberReader::FMemberReader

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 630 · prototype

```
PlainProps::FMemberReader::FMemberReader(const FStructSchema & Schema,FByteReader Values,FSchemaBatchId InBatch)
```

[Разбор связанной реализации](symbols-0306.md#sym-305279)

<a id="sym-306482"></a>

## PlainProps::FMemberReader::HasMore

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 632 · function

```
bool PlainProps::FMemberReader::HasMore() const
```

Результат определяет оператор < для левого операнда MemberIdx и правого операнда NumMembers.

AST · строки 632–632

```
632 Возвращает MemberIdx < NumMembers
```

<a id="sym-306483"></a>

## PlainProps::FMemberReader::HasSuper

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 633 · function

```
bool PlainProps::FMemberReader::HasSuper() const
```

AST · строки 633–633

```
633 Возвращает UsesSuper && MemberIdx == 0
```

<a id="sym-306484"></a>

## PlainProps::FMemberReader::PeekName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 635 · prototype

```
FOptionalMemberId PlainProps::FMemberReader::PeekName() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305280)

<a id="sym-306485"></a>

## PlainProps::FMemberReader::PeekNameUnchecked

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 636 · prototype

```
FMemberId PlainProps::FMemberReader::PeekNameUnchecked() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305281)

<a id="sym-306486"></a>

## PlainProps::FMemberReader::PeekKind

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 637 · prototype

```
EMemberKind PlainProps::FMemberReader::PeekKind() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305282)

<a id="sym-306487"></a>

## PlainProps::FMemberReader::PeekType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 638 · prototype

```
FMemberType PlainProps::FMemberReader::PeekType() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305283)

<a id="sym-306488"></a>

## PlainProps::FMemberReader::GrabLeaf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 640 · prototype

```
FLeafView PlainProps::FMemberReader::GrabLeaf()
```

[Разбор связанной реализации](symbols-0306.md#sym-305290)

<a id="sym-306489"></a>

## PlainProps::FMemberReader::GrabRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 641 · prototype

```
FRangeView PlainProps::FMemberReader::GrabRange()
```

[Разбор связанной реализации](symbols-0306.md#sym-305293)

<a id="sym-306490"></a>

## PlainProps::FMemberReader::GrabStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 642 · prototype

```
FStructView PlainProps::FMemberReader::GrabStruct()
```

[Разбор связанной реализации](symbols-0306.md#sym-305291)

<a id="sym-306491"></a>

## PlainProps::FMemberReader::SkipMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 645 · prototype

```
void PlainProps::FMemberReader::SkipMember()
```

[Разбор связанной реализации](symbols-0306.md#sym-305294)

<a id="sym-306492"></a>

## PlainProps::FMemberReader::GrabLeaves

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 650 · prototype

```
void PlainProps::FMemberReader::GrabLeaves(T * Out,uint32 N)
```

[Разбор связанной реализации](symbols-0307.md#sym-306512)

Комментарий исходника

```
Experimental
@pre Has N more contiguous members of the expected leaf type
```

<a id="sym-306493"></a>

## PlainProps::FMemberReader::GrabEnums

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 655 · prototype

```
void PlainProps::FMemberReader::GrabEnums(T * Out,uint32 N)
```

[Разбор связанной реализации](symbols-0307.md#sym-306513)

Комментарий исходника

```
Experimental
@pre Has N more contiguous members of the expected leaf type
```

<a id="sym-306494"></a>

## PlainProps::FMemberReader::GetMemberTypes

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 675 · prototype

```
const FMemberType * PlainProps::FMemberReader::GetMemberTypes() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305275)

<a id="sym-306495"></a>

## PlainProps::FMemberReader::GetRangeTypes

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 676 · prototype

```
const FMemberType * PlainProps::FMemberReader::GetRangeTypes() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305276)

<a id="sym-306496"></a>

## PlainProps::FMemberReader::GetInnerSchemas

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 677 · prototype

```
const FSchemaId * PlainProps::FMemberReader::GetInnerSchemas() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305277)

<a id="sym-306497"></a>

## PlainProps::FMemberReader::GetMemberNames

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 678 · prototype

```
const FMemberId * PlainProps::FMemberReader::GetMemberNames() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305278)

<a id="sym-306498"></a>

## PlainProps::FMemberReader::AdvanceToNextMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 680 · prototype

```
void PlainProps::FMemberReader::AdvanceToNextMember()
```

[Разбор связанной реализации](symbols-0306.md#sym-305284)

<a id="sym-306499"></a>

## PlainProps::FMemberReader::AdvanceToLaterMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 681 · prototype

```
void PlainProps::FMemberReader::AdvanceToLaterMember(uint32 Num)
```

Реализация для этой записи пока не установлена.

<a id="sym-306500"></a>

## PlainProps::FMemberReader::SkipMissingSparseMembers

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 682 · prototype

```
void PlainProps::FMemberReader::SkipMissingSparseMembers()
```

[Разбор связанной реализации](symbols-0306.md#sym-305285)

<a id="sym-306501"></a>

## PlainProps::FMemberReader::SkipSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 683 · prototype

```
void PlainProps::FMemberReader::SkipSchema(FMemberType InnermostType)
```

[Разбор связанной реализации](symbols-0306.md#sym-305286)

<a id="sym-306502"></a>

## PlainProps::FMemberReader::GrabRangeTypes

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 687 · prototype

```
FMemberTypeRange PlainProps::FMemberReader::GrabRangeTypes()
```

Реализация для этой записи пока не установлена.

<a id="sym-306503"></a>

## PlainProps::FMemberReader::GrabInnerSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 688 · prototype

```
FSchemaId PlainProps::FMemberReader::GrabInnerSchema()
```

[Разбор связанной реализации](symbols-0306.md#sym-305287)

<a id="sym-306504"></a>

## PlainProps::FMemberReader::GrabStructSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 689 · prototype

```
FStructSchemaId PlainProps::FMemberReader::GrabStructSchema(FStructType Type)
```

[Разбор связанной реализации](symbols-0306.md#sym-305288)

<a id="sym-306505"></a>

## PlainProps::FMemberReader::GrabRangeSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 690 · prototype

```
FOptionalSchemaId PlainProps::FMemberReader::GrabRangeSchema(FMemberType InnermostType)
```

[Разбор связанной реализации](symbols-0306.md#sym-305289)

<a id="sym-306506"></a>

## PlainProps::FMemberReader::GrabEnumSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 691 · function

```
FEnumSchemaId PlainProps::FMemberReader::GrabEnumSchema()
```

AST · строки 691–691

```
691 Возвращает static_cast<FEnumSchemaId&&>(GrabInnerSchema())
```

<a id="sym-306507"></a>

## PlainProps::FMemberReader::GrabBit

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 692 · function

```
bool PlainProps::FMemberReader::GrabBit()
```

Возвращает результат Bits.GrabNext с аргументами /* in-out */ ValueIt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 692–692

```
692 Возвращает Bits.GrabNext(/* in-out */ ValueIt)
```

<a id="sym-306508"></a>

## PlainProps::FMemberReader::GrabSkipLength

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 693 · function

```
uint64 PlainProps::FMemberReader::GrabSkipLength()
```

Возвращает результат ValueIt.GrabVarIntU без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 693–693

```
693 Возвращает ValueIt.GrabVarIntU()
```

<a id="sym-306509"></a>

## PlainProps::FMemberReader::GrabBools

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 695 · prototype

```
void PlainProps::FMemberReader::GrabBools(void * Out,uint32 Num)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 707](symbols-0307.md#sym-306512)

<a id="sym-306510"></a>

## PlainProps::FMemberReader::GrabEnums

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 696 · prototype

```
void PlainProps::FMemberReader::GrabEnums(void * Out,uint32 Num,SIZE_T NumBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-306511"></a>

## PlainProps::FMemberReader::GrabLeaves

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 697 · prototype

```
void PlainProps::FMemberReader::GrabLeaves(void * Out,uint32 Num,SIZE_T NumBytes)
```

[Разбор связанной реализации](symbols-0306.md#sym-305295)

<a id="sym-306512"></a>

## PlainProps::FMemberReader::GrabLeaves

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 701 · function

```
void PlainProps::FMemberReader::GrabLeaves(T * Out,uint32 N)
```

AST · строки 701–714

```
703 Если (N)
705   Если (std::is_same_v<bool, T>)
707     Вызывает GrabBools(Out, N)
709   Иначе
711     Вызывает GrabLeaves(Out, N, sizeof(T))
```

<a id="sym-306513"></a>

## PlainProps::FMemberReader::GrabEnums

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 717 · function

```
void PlainProps::FMemberReader::GrabEnums(T * Out,uint32 N)
```

AST · строки 717–724

```
719 Если (N)
721   Вызывает GrabLeaves(Out, N, sizeof(T))
722   Обновляет InnerSchemaIdx операцией += с N
```

<a id="sym-306514"></a>

## PlainProps::FFlatMemberReader::FFlatMemberReader

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 732 · prototype

```
PlainProps::FFlatMemberReader::FFlatMemberReader(FStructView Struct)
```

[Разбор связанной реализации](symbols-0306.md#sym-305298)

<a id="sym-306515"></a>

## PlainProps::FFlatMemberReader::HasMore

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 734 · function

```
bool PlainProps::FFlatMemberReader::HasMore() const
```

Возвращает результат It->HasMore без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 734–734

```
734 Возвращает It->HasMore()
```

<a id="sym-306516"></a>

## PlainProps::FFlatMemberReader::PeekName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 736 · function

```
FMemberId PlainProps::FFlatMemberReader::PeekName() const
```

AST · строки 736–736

```
736 Возвращает It->PeekName().Get()
```

<a id="sym-306517"></a>

## PlainProps::FFlatMemberReader::PeekKind

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 737 · function

```
EMemberKind PlainProps::FFlatMemberReader::PeekKind() const
```

Возвращает результат It->PeekKind без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 737–737

```
737 Возвращает It->PeekKind()
```

<a id="sym-306518"></a>

## PlainProps::FFlatMemberReader::PeekOwner

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 738 · function

```
FType PlainProps::FFlatMemberReader::PeekOwner() const
```

AST · строки 738–738

```
738 Возвращает It->Owner
```

<a id="sym-306519"></a>

## PlainProps::FFlatMemberReader::GrabLeaf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 740 · function

```
FLeafView PlainProps::FFlatMemberReader::GrabLeaf()
```

AST · строки 740–740

```
740 Возвращает Grabbed(It->GrabLeaf())
```

<a id="sym-306520"></a>

## PlainProps::FFlatMemberReader::GrabRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 741 · function

```
FRangeView PlainProps::FFlatMemberReader::GrabRange()
```

AST · строки 741–741

```
741 Возвращает Grabbed(It->GrabRange())
```

<a id="sym-306521"></a>

## PlainProps::FFlatMemberReader::GrabStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 742 · function

```
FStructView PlainProps::FFlatMemberReader::GrabStruct()
```

AST · строки 742–742

```
742 Возвращает Grabbed(It->GrabStruct())
```

<a id="sym-306522"></a>

## PlainProps::FFlatMemberReader::FReader::FReader

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 747 · prototype

```
PlainProps::FFlatMemberReader::FReader::FReader(FStructView Struct)
```

[Разбор связанной реализации](symbols-0306.md#sym-305297)

<a id="sym-306523"></a>

## PlainProps::FFlatMemberReader::Grabbed

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 754 · function

```
ViewType PlainProps::FFlatMemberReader::Grabbed(ViewType Out)
```

AST · строки 754–758

```
756 Обновляет It операцией -= с (It != &Lineage[0] && !It->HasMore())
757 Возвращает Out
```

<a id="sym-306524"></a>

## PlainProps::FBatchIds::FBatchIds

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 770 · prototype

```
PlainProps::FBatchIds::FBatchIds(FSchemaBatchId Batch)
```

[Разбор связанной реализации](symbols-0306.md#sym-305299)

<a id="sym-306525"></a>

## PlainProps::FBatchIds::NumEnums

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 772 · prototype

```
uint32 PlainProps::FBatchIds::NumEnums() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305300)

<a id="sym-306526"></a>

## PlainProps::FBatchIds::NumStructs

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 773 · prototype

```
uint32 PlainProps::FBatchIds::NumStructs() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305301)

<a id="sym-306527"></a>

## PlainProps::FBatchIds::Resolve

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 774 · prototype

```
FType PlainProps::FBatchIds::Resolve(FEnumSchemaId Id) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305302)

<a id="sym-306528"></a>

## PlainProps::FBatchIds::Resolve

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 775 · prototype

```
FType PlainProps::FBatchIds::Resolve(FStructSchemaId Id) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305303)

<a id="sym-306529"></a>

## PlainProps::FBatchIds::AppendString

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 777 · prototype

```
void PlainProps::FBatchIds::AppendString(FUtf8Builder & Out,FEnumSchemaId Enum) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305238)

<a id="sym-306530"></a>

## PlainProps::FBatchIds::AppendString

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 778 · prototype

```
void PlainProps::FBatchIds::AppendString(FUtf8Builder & Out,FStructSchemaId Struct) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305239)

<a id="sym-306531"></a>

## PlainProps::FBatchIds::GetSchemas

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 780 · function

```
const FSchemaBatch & PlainProps::FBatchIds::GetSchemas() const
```

Границы Ctags · строки 780–780

```
780 Возвращает Schemas
```

<a id="sym-306532"></a>

## PlainProps::FBatchIds::GetBatchId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 781 · function

```
FSchemaBatchId PlainProps::FBatchIds::GetBatchId() const
```

AST · строки 781–781

```
781 Возвращает BatchId
```

<a id="sym-306533"></a>

## PlainProps::FMemoryBatchIds::FMemoryBatchIds

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 794 · function

```
PlainProps::FMemoryBatchIds::FMemoryBatchIds(FSchemaBatchId Batch,const FIdsBase & InNames)
```

AST · строки 794–794

```
794 Инициализирует — : FBatchIds(Batch), Names(InNames)
794 Пустое тело функции.
```

<a id="sym-306534"></a>

## PlainProps::FMemoryBatchIds::NumNames

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 796 · function

```
uint32 PlainProps::FMemoryBatchIds::NumNames() const
```

Возвращает результат Names.NumNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 796–796

```
796 Возвращает Names.NumNames()
```

<a id="sym-306535"></a>

## PlainProps::FMemoryBatchIds::NumNestedScopes

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 797 · function

```
uint32 PlainProps::FMemoryBatchIds::NumNestedScopes() const
```

Возвращает результат Names.NumNestedScopes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 797–797

```
797 Возвращает Names.NumNestedScopes()
```

<a id="sym-306536"></a>

## PlainProps::FMemoryBatchIds::NumParametricTypes

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 798 · function

```
uint32 PlainProps::FMemoryBatchIds::NumParametricTypes() const
```

Возвращает результат Names.NumParametricTypes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 798–798

```
798 Возвращает Names.NumParametricTypes()
```

<a id="sym-306537"></a>

## PlainProps::FMemoryBatchIds::Resolve

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 799 · function

```
FNestedScope PlainProps::FMemoryBatchIds::Resolve(FNestedScopeId Id) const
```

Возвращает результат Names.Resolve с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 799–799

```
799 Возвращает Names.Resolve(Id)
```

<a id="sym-306538"></a>

## PlainProps::FMemoryBatchIds::Resolve

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 800 · function

```
FParametricTypeView PlainProps::FMemoryBatchIds::Resolve(FParametricTypeId Id) const
```

Возвращает результат Names.Resolve с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 800–800

```
800 Возвращает Names.Resolve(Id)
```

<a id="sym-306539"></a>

## PlainProps::FMemoryBatchIds::AppendString

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 802 · function

```
void PlainProps::FMemoryBatchIds::AppendString(FUtf8Builder & Out,FNameId Name) const
```

Передаёт управление Names.AppendString с аргументами Out, Name. Сам вызов записан как отдельная инструкция.

AST · строки 802–802

```
802 Вызывает Names.AppendString(Out, Name)
```

<a id="sym-306540"></a>

## PlainProps::FStableBatchIds::NumNestedScopes

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 815 · prototype

```
uint32 PlainProps::FStableBatchIds::NumNestedScopes() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305304)

<a id="sym-306541"></a>

## PlainProps::FStableBatchIds::NumParametricTypes

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 816 · prototype

```
uint32 PlainProps::FStableBatchIds::NumParametricTypes() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305305)

<a id="sym-306542"></a>

## PlainProps::FStableBatchIds::Resolve

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 817 · prototype

```
FNestedScope PlainProps::FStableBatchIds::Resolve(FNestedScopeId Id) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305306)

<a id="sym-306543"></a>

## PlainProps::FStableBatchIds::Resolve

Plugins/Experimental/PlainProps/Source/Public/PlainPropsRead.h, строка 818 · prototype

```
FParametricTypeView PlainProps::FStableBatchIds::Resolve(FParametricTypeId Id) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305307)

<a id="sym-306544"></a>

## PlainProps::MakeSaveContext

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSave.h, строка 19 · function

```
FSaveContext PlainProps::MakeSaveContext(FScratchAllocator & Scratch)
```

AST · строки 19–22

```
21 Возвращает { Runtime::GetTypes(), Runtime::GetSchemas(), Runtime::GetCustoms(), Scratch, Runtime::GetDefaults() }
```

<a id="sym-306545"></a>

## PlainProps::FDefaultLink::FDefaultLink

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSave.h, строка 29 · function

```
PlainProps::FDefaultLink::FDefaultLink(const void * Default)
```

AST · строки 29–29

```
29 Инициализирует — : Ptr(reinterpret_cast<uint64>(Default))
29 Пустое тело функции.
```

<a id="sym-306546"></a>

## PlainProps::FBaseline::FBaseline

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSave.h, строка 42 · function

```
PlainProps::FBaseline::FBaseline(const void * Default)
```

AST · строки 42–42

```
42 Инициализирует — : Ptr(reinterpret_cast<uint64>(Default))
42 Пустое тело функции.
```

<a id="sym-306547"></a>

## PlainProps::FBaseline::FBaseline

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSave.h, строка 43 · prototype

```
PlainProps::FBaseline::FBaseline(FDefaultLink * Chain UE_LIFETIMEBOUND,int32 Num)
```

[Разбор связанной реализации](symbols-0306.md#sym-305308)

<a id="sym-306548"></a>

## PlainProps::FBaseline::Get

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSave.h, строка 45 · prototype

```
const void * PlainProps::FBaseline::Get() const
```

[Разбор связанной реализации](symbols-0307.md#sym-306559)

<a id="sym-306549"></a>

## PlainProps::FBaseline::Super

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSave.h, строка 46 · prototype

```
FBaseline PlainProps::FBaseline::Super() const
```

[Разбор связанной реализации](symbols-0307.md#sym-306560)

<a id="sym-306550"></a>

## PlainProps::FBaseline::FBaseline

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSave.h, строка 51 · function

```
PlainProps::FBaseline::FBaseline(uint64 In)
```

AST · строки 51–51

```
51 Инициализирует — : Ptr(In)
51 Пустое тело функции.
```

<a id="sym-306551"></a>

## PlainProps::SaveStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSave.h, строка 56 · prototype

```
FBuiltStruct * PlainProps::SaveStruct(const void * Struct,FBindId BindId,const FSaveContext & Context)
```

[Разбор связанной реализации](symbols-0306.md#sym-305336)

<a id="sym-306552"></a>

## PlainProps::SaveStructDelta

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSave.h, строка 57 · prototype

```
FBuiltStruct * PlainProps::SaveStructDelta(const void * Struct,FBaseline Base,FBindId BindId,const FSaveContext & Context)
```

[Разбор связанной реализации](symbols-0306.md#sym-305345)

<a id="sym-306553"></a>

## PlainProps::SaveStructDeltaIfDiff

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSave.h, строка 58 · prototype

```
FBuiltStruct * PlainProps::SaveStructDeltaIfDiff(const void * Struct,FBaseline Base,FBindId BindId,const FSaveContext & Context)
```

[Разбор связанной реализации](symbols-0306.md#sym-305346)

<a id="sym-306554"></a>

## PlainProps::SaveRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSave.h, строка 59 · prototype

```
FBuiltRange * PlainProps::SaveRange(const void * Range,FRangeMemberBinding Member,const FSaveContext & Ctx)
```

[Разбор связанной реализации](symbols-0306.md#sym-305325)

<a id="sym-306555"></a>

## PlainProps::SaveLeafRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSave.h, строка 60 · prototype

```
FBuiltRange * PlainProps::SaveLeafRange(const void * Range,const ILeafRangeBinding & Binding,FUnpackedLeafType Leaf,const FSaveContext & Ctx)
```

[Разбор связанной реализации](symbols-0306.md#sym-305322)

<a id="sym-306556"></a>

## PlainProps::SaveStructRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSave.h, строка 61 · prototype

```
FBuiltRange * PlainProps::SaveStructRange(TConstArrayView<FBuiltStruct * > Structs,const FSaveContext & Ctx)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 257](symbols-0306.md#sym-305325)

<a id="sym-306557"></a>

## PlainProps::SaveSuper

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSave.h, строка 63 · prototype

```
void PlainProps::SaveSuper(FMemberBuilder & Out,const void * Super,FBindId SuperId,const FSaveContext & Ctx)
```

[Разбор связанной реализации](symbols-0306.md#sym-305347)

<a id="sym-306558"></a>

## PlainProps::SaveSuperDelta

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSave.h, строка 65 · prototype

```
void PlainProps::SaveSuperDelta(FMemberBuilder & Out,const void * Super,FBaseline SuperBase,FBindId SuperId,const FSaveContext & Ctx)
```

[Разбор связанной реализации](symbols-0306.md#sym-305348)

Комментарий исходника

```
Save Super if any members differ from SuperBase
```

<a id="sym-306559"></a>

## PlainProps::FBaseline::Get

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSave.h, строка 69 · function

```
const void * PlainProps::FBaseline::Get() const
```

AST · строки 69–74

```
72 Объявляет — uint64 Out = (Ptr & TagBit) ? reinterpret_cast<const FDefaultLink*>(Ptr & ~TagBit)->Ptr : Ptr;
73 Возвращает reinterpret_cast<const void*>(Out)
```

<a id="sym-306560"></a>

## PlainProps::FBaseline::Super

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSave.h, строка 76 · function

```
FBaseline PlainProps::FBaseline::Super() const
```

AST · строки 76–88

```
78 Если (Ptr & TagBit)
81   Объявляет — FDefaultLink SuperLink = reinterpret_cast<const FDefaultLink*>(Ptr & ~TagBit)[1];
82   Возвращает (SuperLink.Ptr & TagBit) ? FBaseline(SuperLink.Ptr & ~TagBit) : FBaseline(Ptr + sizeof(FDefaultLink))
87 Возвращает *this
```

<a id="sym-306561"></a>

## PlainProps::Track

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 15 · function

```
bool PlainProps::Track(bool bDiff,const FBindContext &,FMemberBindType,FMemberId,FDiffMetadata,const void *,const void *)
```

AST · строки 15–18

```
17 Возвращает bDiff
```

<a id="sym-306562"></a>

## PlainProps::Track

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 20 · function

```
bool PlainProps::Track(bool bDiff,FDiffContext & Ctx,FMemberBindType Type,FMemberId Name,FDiffMetadata Meta,const void * A,const void * B)
```

AST · строки 20–28

```
22 Если (bDiff)
24   Вызывает Ctx.AddDiff({Type, ToOptional(Name), Meta, A, B, Ctx.LastSibling})
27 Возвращает bDiff
```

<a id="sym-306563"></a>

## PlainProps::TStructSerializer::RegisterInnerStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 40 · prototype

```
Init. PlainProps::TStructSerializer::RegisterInnerStruct(Both,Names)
```

Реализация для этой записи пока не установлена.

<a id="sym-306564"></a>

## PlainProps::TStructSerializer::SpecMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 43 · function

```
FMemberSpec PlainProps::TStructSerializer::SpecMember() const
```

Возвращает результат FMemberSpec с аргументами DeclId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает FMemberSpec(DeclId)
```

<a id="sym-306565"></a>

## PlainProps::TStructSerializer::SaveMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 45 · function

```
FTypedValue PlainProps::TStructSerializer::SaveMember(const T & Value,const FSaveContext & Ctx) const
```

AST · строки 45–49

```
47 Объявляет — FMemberSchema Schema = { DefaultStructType, DefaultStructType, 0, FInnerId(BindId), nullptr};
48 Возвращает { Schema, {.Struct = SaveItem(Value, Ctx)} }
```

<a id="sym-306566"></a>

## PlainProps::TStructSerializer::LoadMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 51 · function

```
void PlainProps::TStructSerializer::LoadMember(T & Dst,FMemberLoader & Src) const
```

AST · строки 51–54

```
53 Вызывает LoadStruct(&Dst, Src.GrabStruct())
```

<a id="sym-306567"></a>

## PlainProps::TStructSerializer::ConstructAndLoadMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 56 · function

```
void PlainProps::TStructSerializer::ConstructAndLoadMember(void * Dst,FMemberLoader & Src) const
```

AST · строки 56–67

```
58 Если (std::is_default_constructible_v<T>)
60   Вызывает LoadMember(*new (Dst) T, Src)
62 Иначе
64   Операция — static_assert(!std::is_void_v<CustomBind<T>>, "Non-default constructible types must load via custom bindings");
65   Вызывает ConstructAndLoadStruct(Dst, Src.GrabStruct())
```

<a id="sym-306568"></a>

## PlainProps::TStructSerializer::DiffMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 70 · function

```
bool PlainProps::TStructSerializer::DiffMember(const T & A,const T & B,FMemberId Name,ContextType & Ctx) const
```

AST · строки 70–73

```
72 Возвращает Track(DiffStructs(&A, &B, BindId, Ctx), Ctx, DefaultStructBindType, Name, {.Struct = BindId}, &A, &B)
```

<a id="sym-306569"></a>

## PlainProps::TStructSerializer::SaveItem

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 79 · function

```
FBuiltStruct * PlainProps::TStructSerializer::SaveItem(const T & Value,const FSaveContext & Ctx) const
```

Возвращает результат SaveStruct с аргументами &Value, BindId, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает SaveStruct(&Value, BindId, Ctx)
```

<a id="sym-306570"></a>

## PlainProps::TStructSerializer::MakeMemberRangeSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 84 · function

```
FMemberSchema PlainProps::TStructSerializer::MakeMemberRangeSchema(ESizeType MaxSize) const
```

AST · строки 84–87

```
86 Возвращает { FMemberType(MaxSize), DefaultStructType, 1, FInnerId(BindId), nullptr }
```

<a id="sym-306571"></a>

## PlainProps::ReflectInnermostType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 93 · function

```
FMemberType PlainProps::ReflectInnermostType()
```

AST · строки 93–96

```
95 Возвращает DefaultStructType
```

<a id="sym-306572"></a>

## PlainProps::ReflectInnermostType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 99 · function

```
FMemberType PlainProps::ReflectInnermostType()
```

AST · строки 99–102

```
101 Возвращает ReflectArithmetic<T>.Pack()
```

<a id="sym-306573"></a>

## PlainProps::ReflectInnermostType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 104 · function

```
FMemberType PlainProps::ReflectInnermostType()
```

AST · строки 104–107

```
106 Возвращает ReflectEnum<T>.Pack()
```

<a id="sym-306574"></a>

## PlainProps::FMemberBindTypeInitializer::FMemberBindTypeInitializer

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 112 · function

```
PlainProps::FMemberBindTypeInitializer::FMemberBindTypeInitializer()
```

AST · строки 112–112

```
112 Инициализирует — : Unused()
112 Пустое тело функции.
```

<a id="sym-306575"></a>

## PlainProps::TRangeSerializer::TRangeSerializer

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 133 · function

```
PlainProps::TRangeSerializer::TRangeSerializer(TCustomInit<Ids> & Init,TConstArrayView<FMemberId> Names)
```

AST · строки 133–156

```
134 Инициализирует — : Bindings(GetRangeBindings<RangeBinding, Ids, NumRanges>().GetData())
136 Цикл — for (uint16 Idx = 0; Idx < NumRanges; ++Idx)
138   Объявляет — ESizeType MaxSize = Bindings[Idx].GetSizeType();
139   Записывает в Types[Idx] значение FMemberType(MaxSize)
140   Записывает в BindTypes[Idx].Value значение FMemberBindType(MaxSize)
143 Операция — using InnermostType = typename TInnermostType<RangeBinding, NumRanges>::Type;
144 Записывает в Types[NumRanges] значение ReflectInnermostType<InnermostType>()
146 Объявляет — FMemberSpec Spec;
147 Записывает в BindTypes[NumRanges].Value значение BindInnermostType<InnermostType, Ids>(/* out */ InnermostId, /* out */ Spec)
148 Записывает в InnermostSpecId значение InnermostId
150 Если (!LeafType<InnermostType>)
152   Объявляет — FBothStructId Both = {InnermostId.Get().AsStructBindId(), GetStructDeclId<Ids, InnermostType>() };
153   Записывает в InnermostSpecId значение FInnerId(Both.DeclId)
154   Вызывает Init.RegisterInnerStruct(Both, Names)
```

<a id="sym-306576"></a>

## PlainProps::TRangeSerializer::SpecMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 158 · function

```
FMemberSpec PlainProps::TRangeSerializer::SpecMember() const
```

Возвращает результат FMemberSpec с аргументами Types, InnermostSpecId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает FMemberSpec(Types, InnermostSpecId)
```

<a id="sym-306577"></a>

## PlainProps::TRangeSerializer::LoadMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 163 · function

```
void PlainProps::TRangeSerializer::LoadMember(T & Dst,FMemberLoader & Src) const
```

AST · строки 163–166

```
165 Вызывает LoadRange(&Dst, Src.GrabRange(), MakeArrayView(Bindings, NumRanges))
```

<a id="sym-306578"></a>

## PlainProps::TRangeSerializer::ConstructAndLoadMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 168 · function

```
void PlainProps::TRangeSerializer::ConstructAndLoadMember(void * Dst,FMemberLoader & Src) const
```

AST с фрагментами · строки 168–172

```
170 Операция — static_assert(std::is_default_constructible_v<T>, TEXT("Ranges must be default-constructible"));
171 Вызывает LoadMember(*new (Dst) T, Src)
```

<a id="sym-306579"></a>

## PlainProps::TRangeSerializer::SaveMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 174 · function

```
FTypedValue PlainProps::TRangeSerializer::SaveMember(const T & Value,const FSaveContext & Ctx) const
```

AST · строки 174–177

```
176 Возвращает { MakeMemberSchema(), {.Range = SaveItem(Value, Ctx)} }
```

<a id="sym-306580"></a>

## PlainProps::TRangeSerializer::DiffItems

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 180 · function

```
bool PlainProps::TRangeSerializer::DiffItems(const void * A,const void * B,const IItemRangeBinding & Binding,ContextType & Ctx) const
```

AST · строки 180–194

```
182 Если (Kind == EMemberKind::Leaf)
184   Возвращает DiffRanges(A, B, Binding, ReflectLeaf<T>)
186 Иначе
186   Если (Kind == EMemberKind::Struct)
188     Возвращает DiffRanges(A, B, Binding, InnermostId.Get().AsStructBindId(), Ctx)
190   Иначе
192     Возвращает DiffRanges(A, B, Binding, MakeInnerRangeBinding(), Ctx)
```

<a id="sym-306581"></a>

## PlainProps::TRangeSerializer::MakeDiffMetadata

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 196 · function

```
FDiffMetadata PlainProps::TRangeSerializer::MakeDiffMetadata() const
```

AST · строки 196–210

```
198 Если (Kind == EMemberKind::Leaf)
200   Возвращает { .Leaf = ToOptionalEnum(InnermostId) }
202 Иначе
202   Если (Kind == EMemberKind::Struct)
204     Возвращает { .Struct = InnermostId.Get().AsStructBindId() }
206   Иначе
208     Возвращает { .Range = Bindings[1] }
```

<a id="sym-306582"></a>

## PlainProps::TRangeSerializer::DiffMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 213 · function

```
bool PlainProps::TRangeSerializer::DiffMember(const T & A,const T & B,FMemberId Name,ContextType & Ctx) const
```

AST · строки 213–218

```
215 Объявляет — bool bDiff = bLeafRange ? Bindings[0].AsLeafBinding().DiffLeaves(&A, &B) : DiffItems(&A, &B, Bindings[0].AsItemBinding(), Ctx);
217 Возвращает Track(bDiff, Ctx, BindTypes[0].Value, Name, MakeDiffMetadata(), &A, &B)
```

<a id="sym-306583"></a>

## PlainProps::TRangeSerializer::MakeMemberSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 220 · function

```
FMemberSchema PlainProps::TRangeSerializer::MakeMemberSchema() const
```

AST · строки 220–223

```
222 Возвращает { Types[0], Types[1], NumRanges, InnermostId, NumRanges > 1 ? Types + 1 : nullptr }
```

<a id="sym-306584"></a>

## PlainProps::TRangeSerializer::MakeInnerRangeBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 225 · function

```
FRangeMemberBinding PlainProps::TRangeSerializer::MakeInnerRangeBinding() const
```

AST · строки 225–228

```
227 Возвращает { &BindTypes[1].Value, Bindings, NumRanges, InnermostId, /* offset */ 0 }
```

<a id="sym-306585"></a>

## PlainProps::TRangeSerializer::MakeMemberRangeSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 234 · function

```
FMemberSchema PlainProps::TRangeSerializer::MakeMemberRangeSchema(ESizeType MaxSize) const
```

AST · строки 234–237

```
236 Возвращает { FMemberType(MaxSize), Types[0], NumTypes, InnermostId, Types }
```

<a id="sym-306586"></a>

## PlainProps::TRangeSerializer::SaveItem

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 239 · function

```
FBuiltRange * PlainProps::TRangeSerializer::SaveItem(const T & Item,const FSaveContext & Ctx) const
```

AST · строки 239–250

```
241 Если (bLeafRange)
243   Возвращает SaveLeafRange(&Item, Bindings[0].AsLeafBinding(), Types[1].AsLeaf(), Ctx)
245 Иначе
247   Объявляет — FRangeMemberBinding MemberBinding = { &BindTypes[1].Value, Bindings, NumRanges, InnermostId, /* offset */ 0 };
248   Возвращает SaveRange(&Item, MakeInnerRangeBinding(), Ctx)
```

<a id="sym-306587"></a>

## PlainProps::TLeafSerializer::LoadMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 259 · function

```
void PlainProps::TLeafSerializer::LoadMember(T & Dst,FMemberLoader & Src)
```

AST · строки 259–262

```
261 Записывает в Dst значение Src.GrabLeaf().As<T>()
```

<a id="sym-306588"></a>

## PlainProps::TLeafSerializer::ConstructAndLoadMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 264 · function

```
void PlainProps::TLeafSerializer::ConstructAndLoadMember(void * Dst,FMemberLoader & Src)
```

AST · строки 264–267

```
266 Вызывает LoadMember(*static_cast<T*>(Dst), Src)
```

<a id="sym-306589"></a>

## PlainProps::TLeafSerializer::SaveLeaf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 269 · function

```
FTypedValue PlainProps::TLeafSerializer::SaveLeaf(FMemberType Type,FOptionalInnerId Id,T Value)
```

AST · строки 269–272

```
271 Возвращает { {Type, Type, 0, Id, nullptr}, {.Leaf = ValueCast(Value)} }
```

<a id="sym-306590"></a>

## PlainProps::TLeafSerializer::SaveItem

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 278 · function

```
T PlainProps::TLeafSerializer::SaveItem(T Value,const FSaveContext &)
```

AST · строки 278–278

```
278 Возвращает Value
```

<a id="sym-306591"></a>

## PlainProps::TArithmeticSerializer::TArithmeticSerializer

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 289 · function

```
PlainProps::TArithmeticSerializer::TArithmeticSerializer(TCustomInit<Ids> &,TConstArrayView<FMemberId>)
```

AST · строки 289–290

```
290 Пустое тело функции.
```

<a id="sym-306592"></a>

## PlainProps::TArithmeticSerializer::SpecMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 292 · function

```
FMemberSpec PlainProps::TArithmeticSerializer::SpecMember()
```

AST · строки 292–295

```
294 Возвращает Specify<T>()
```

<a id="sym-306593"></a>

## PlainProps::TArithmeticSerializer::SaveMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 297 · function

```
FTypedValue PlainProps::TArithmeticSerializer::SaveMember(T Value,const FSaveContext &)
```

AST · строки 297–300

```
299 Возвращает TLeafSerializer<T>::SaveLeaf(MemberType, NoId, Value)
```

<a id="sym-306594"></a>

## PlainProps::TArithmeticSerializer::DiffMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 303 · function

```
bool PlainProps::TArithmeticSerializer::DiffMember(const T & A,const T & B,FMemberId Name,ContextType & Ctx)
```

Возвращает результат Track с аргументами A != B, Ctx, MemberBindType, Name, {.Leaf = NoId}, &A, &B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает Track(A != B, Ctx, MemberBindType, Name, {.Leaf = NoId}, &A, &B)
```

<a id="sym-306595"></a>

## PlainProps::TArithmeticSerializer::MakeMemberRangeSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 310 · function

```
FMemberSchema PlainProps::TArithmeticSerializer::MakeMemberRangeSchema(ESizeType MaxSize) const
```

AST · строки 310–313

```
312 Возвращает { FMemberType(MaxSize), MemberType, 1, NoId, nullptr }
```

<a id="sym-306596"></a>

## PlainProps::TEnumSerializer::TEnumSerializer

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 326 · function

```
PlainProps::TEnumSerializer::TEnumSerializer(TCustomInit<Ids> &,TConstArrayView<FMemberId>)
```

AST · строки 326–328

```
327 Инициализирует — : Id(GetEnumId<Ids, T>())
328 Пустое тело функции.
```

<a id="sym-306597"></a>

## PlainProps::TEnumSerializer::SpecMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 330 · function

```
FMemberSpec PlainProps::TEnumSerializer::SpecMember() const
```

AST · строки 330–333

```
332 Возвращает Specify<T>(Id)
```

<a id="sym-306598"></a>

## PlainProps::TEnumSerializer::SaveMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 335 · function

```
FTypedValue PlainProps::TEnumSerializer::SaveMember(T Value,const FSaveContext & Ctx) const
```

AST · строки 335–338

```
337 Возвращает TLeafSerializer<T>::SaveLeaf(MemberType, Id, Value)
```

<a id="sym-306599"></a>

## PlainProps::TEnumSerializer::DiffMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 341 · function

```
bool PlainProps::TEnumSerializer::DiffMember(const T & A,const T & B,FMemberId Name,ContextType & Ctx) const
```

Возвращает результат Track с аргументами A != B, Ctx, MemberBindType, Name, {.Leaf = Id}, &A, &B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–344

```
343 Возвращает Track(A != B, Ctx, MemberBindType, Name, {.Leaf = Id}, &A, &B)
```

<a id="sym-306600"></a>

## PlainProps::TEnumSerializer::MakeMemberRangeSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 348 · function

```
FMemberSchema PlainProps::TEnumSerializer::MakeMemberRangeSchema(ESizeType MaxSize) const
```

AST · строки 348–351

```
350 Возвращает { FMemberType(MaxSize), MemberType, 1, FInnerId(Id), nullptr }
```

<a id="sym-306601"></a>

## PlainProps::FRangeSaverBase::FRangeSaverBase

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 387 · prototype

```
PlainProps::FRangeSaverBase::FRangeSaverBase(FScratchAllocator & Scratch,uint64 Num,SIZE_T ItemSize)
```

[Разбор связанной реализации](symbols-0306.md#sym-305349)

<a id="sym-306602"></a>

## PlainProps::FRangeSaverBase::AddBuiltItem

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 391 · function

```
void PlainProps::FRangeSaverBase::AddBuiltItem(BuiltItemType Item)
```

AST · строки 391–398

```
393 Ветка препроцессора — #if DO_CHECK
394   Вызывает check(It + sizeof(Item) <= End)
396 Записывает в reinterpret_cast<BuiltItemType&>(*It) значение Item
397 Обновляет It операцией += с sizeof(Item)
```

<a id="sym-306603"></a>

## PlainProps::FRangeSaverBase::Finalize

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 400 · function

```
FTypedRange PlainProps::FRangeSaverBase::Finalize(FMemberSchema RangeSchema)
```

AST · строки 400–406

```
402 Ветка препроцессора — #if DO_CHECK
403   Вызывает check(It == End)
405 Возвращает { RangeSchema, Range }
```

<a id="sym-306604"></a>

## PlainProps::TRangeSaver::TRangeSaver

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 424 · function

```
PlainProps::TRangeSaver::TRangeSaver(const FSaveContext & InCtx,uint64 Num,const FMemberSerializer & InSchema)
```

AST · строки 424–428

```
425 Инициализирует — : FRangeSaverBase(InCtx.Scratch, Num, sizeof(BuiltItemType)) , Schema(InSchema) , Ctx(InCtx)
428 Пустое тело функции.
```

<a id="sym-306605"></a>

## PlainProps::TRangeSaver::AddItem

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 430 · function

```
void PlainProps::TRangeSaver::AddItem(const T & Item)
```

AST · строки 430–433

```
432 Вызывает FRangeSaverBase::AddBuiltItem(Schema.SaveItem(Item, Ctx))
```

<a id="sym-306606"></a>

## PlainProps::TRangeSaver::Finalize

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 435 · function

```
FTypedRange PlainProps::TRangeSaver::Finalize(ESizeType MaxSize)
```

AST · строки 435–438

```
437 Возвращает FRangeSaverBase::Finalize(Schema.MakeMemberRangeSchema(MaxSize))
```

<a id="sym-306607"></a>

## PlainProps::TLeafRangeSaver::TLeafRangeSaver

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 449 · function

```
PlainProps::TLeafRangeSaver::TLeafRangeSaver(FScratchAllocator & Scratch,uint64 Num)
```

AST · строки 449–449

```
449 Инициализирует — : FRangeSaverBase(Scratch, Num, sizeof(LeafType))
449 Пустое тело функции.
```

<a id="sym-306608"></a>

## PlainProps::TLeafRangeSaver::AddItem

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 450 · function

```
void PlainProps::TLeafRangeSaver::AddItem(LeafType Item)
```

Передаёт управление FRangeSaverBase::AddBuiltItem с аргументами Item. Сам вызов записан как отдельная инструкция.

AST · строки 450–450

```
450 Вызывает FRangeSaverBase::AddBuiltItem(Item)
```

<a id="sym-306609"></a>

## PlainProps::FNestedRangeSaver::FNestedRangeSaver

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 457 · function

```
PlainProps::FNestedRangeSaver::FNestedRangeSaver(FScratchAllocator & Scratch,uint64 Num)
```

AST · строки 457–457

```
457 Инициализирует — : FRangeSaverBase(Scratch, Num, sizeof(FBuiltRange*))
457 Пустое тело функции.
```

<a id="sym-306610"></a>

## PlainProps::FNestedRangeSaver::AddItem

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 458 · function

```
void PlainProps::FNestedRangeSaver::AddItem(const FBuiltRange * Item)
```

Передаёт управление FRangeSaverBase::AddBuiltItem с аргументами Item. Сам вызов записан как отдельная инструкция.

AST · строки 458–458

```
458 Вызывает FRangeSaverBase::AddBuiltItem(Item)
```

<a id="sym-306611"></a>

## PlainProps::FStructRangeSaver::FStructRangeSaver

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 465 · function

```
PlainProps::FStructRangeSaver::FStructRangeSaver(FScratchAllocator & Scratch,uint64 Num)
```

AST · строки 465–465

```
465 Инициализирует — : FRangeSaverBase(Scratch, Num, sizeof(FBuiltStruct*))
465 Пустое тело функции.
```

<a id="sym-306612"></a>

## PlainProps::FStructRangeSaver::AddItem

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 466 · function

```
void PlainProps::FStructRangeSaver::AddItem(const FBuiltStruct * Item)
```

Передаёт управление FRangeSaverBase::AddBuiltItem с аргументами Item. Сам вызов записан как отдельная инструкция.

AST · строки 466–466

```
466 Вызывает FRangeSaverBase::AddBuiltItem(Item)
```

<a id="sym-306613"></a>

## PlainProps::SaveMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 472 · prototype

```
void PlainProps::SaveMember(FMemberBuilder & Out,const void * Struct,FMemberId Name,const FSaveContext & Ctx,FLeafMemberBinding Member)
```

[Разбор связанной реализации](symbols-0306.md#sym-305331)

<a id="sym-306614"></a>

## PlainProps::SaveMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 473 · prototype

```
void PlainProps::SaveMember(FMemberBuilder & Out,const void * Struct,FMemberId Name,const FSaveContext & Ctx,FRangeMemberBinding Member)
```

[Разбор связанной реализации](symbols-0306.md#sym-305332)

<a id="sym-306615"></a>

## PlainProps::SaveMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 474 · prototype

```
void PlainProps::SaveMember(FMemberBuilder & Out,const void * Struct,FMemberId Name,const FSaveContext & Ctx,FStructMemberBinding Member)
```

[Разбор связанной реализации](symbols-0306.md#sym-305333)

<a id="sym-306616"></a>

## PlainProps::CreateRangeSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSaveMember.h, строка 478 · prototype

```
FMemberSchema PlainProps::CreateRangeSchema(FScratchAllocator & Scratch,FRangeMemberBinding Member)
```

[Разбор связанной реализации](symbols-0306.md#sym-305330)

<a id="sym-306617"></a>

## PlainProps::FMemberSpec::FMemberSpec

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSpecify.h, строка 31 · function

```
PlainProps::FMemberSpec::FMemberSpec()
```

AST · строки 31–31

```
31 Инициализирует — : bSpecified(false)
31 Пустое тело функции.
```

<a id="sym-306618"></a>

## PlainProps::FMemberSpec::FMemberSpec

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSpecify.h, строка 34 · function

```
PlainProps::FMemberSpec::FMemberSpec(FMemberType Type,FOptionalInnerId Id)
```

AST · строки 34–34

```
34 Инициализирует — : InnermostType(Type), InnermostId(Id)
34 Вызывает check(!Type.IsRange())
```

<a id="sym-306619"></a>

## PlainProps::FMemberSpec::FMemberSpec

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSpecify.h, строка 36 · function

```
PlainProps::FMemberSpec::FMemberSpec(FUnpackedLeafType Leaf,FOptionalEnumId Id)
```

AST · строки 36–36

```
36 Инициализирует — : FMemberSpec(FMemberType(Leaf.Pack()), FOptionalInnerId(Id))
36 Пустое тело функции.
```

<a id="sym-306620"></a>

## PlainProps::FMemberSpec::FMemberSpec

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSpecify.h, строка 37 · function

```
PlainProps::FMemberSpec::FMemberSpec(ELeafType Type,ELeafWidth Width,FOptionalEnumId Id)
```

AST · строки 37–37

```
37 Инициализирует — : FMemberSpec({Type, Width}, Id)
37 Пустое тело функции.
```

<a id="sym-306621"></a>

## PlainProps::FMemberSpec::FMemberSpec

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSpecify.h, строка 38 · function

```
PlainProps::FMemberSpec::FMemberSpec(ESpecBool)
```

AST · строки 38–38

```
38 Инициализирует — : FMemberSpec(ELeafType::Bool, ELeafWidth::B8, NoId)
38 Пустое тело функции.
```

<a id="sym-306622"></a>

## PlainProps::FMemberSpec::FMemberSpec

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSpecify.h, строка 39 · function

```
PlainProps::FMemberSpec::FMemberSpec(ESpecIntS In)
```

AST · строки 39–39

```
39 Инициализирует — : FMemberSpec(ELeafType::IntS, static_cast<ELeafWidth>(In), NoId)
39 Пустое тело функции.
```

<a id="sym-306623"></a>

## PlainProps::FMemberSpec::FMemberSpec

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSpecify.h, строка 40 · function

```
PlainProps::FMemberSpec::FMemberSpec(ESpecIntU In)
```

AST · строки 40–40

```
40 Инициализирует — : FMemberSpec(ELeafType::IntU, static_cast<ELeafWidth>(In), NoId)
40 Пустое тело функции.
```

<a id="sym-306624"></a>

## PlainProps::FMemberSpec::FMemberSpec

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSpecify.h, строка 41 · function

```
PlainProps::FMemberSpec::FMemberSpec(ESpecHex In)
```

AST · строки 41–41

```
41 Инициализирует — : FMemberSpec(ELeafType::Hex, static_cast<ELeafWidth>(In), NoId)
41 Пустое тело функции.
```

<a id="sym-306625"></a>

## PlainProps::FMemberSpec::FMemberSpec

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSpecify.h, строка 42 · function

```
PlainProps::FMemberSpec::FMemberSpec(ESpecChar In)
```

AST · строки 42–42

```
42 Инициализирует — : FMemberSpec(ELeafType::Unicode, static_cast<ELeafWidth>(In), NoId)
42 Пустое тело функции.
```

<a id="sym-306626"></a>

## PlainProps::FMemberSpec::FMemberSpec

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSpecify.h, строка 43 · function

```
PlainProps::FMemberSpec::FMemberSpec(ESpecFloat In)
```

AST · строки 43–43

```
43 Инициализирует — : FMemberSpec(ELeafType::Float, static_cast<ELeafWidth>(In), NoId)
43 Пустое тело функции.
```

<a id="sym-306627"></a>

## PlainProps::FMemberSpec::FMemberSpec

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSpecify.h, строка 46 · function

```
requires (std::is_convertible_v<T,FDeclId>) PlainProps::FMemberSpec::FMemberSpec(T Id)
```

AST · строки 46–46

```
46 Инициализирует — : FMemberSpec(FStructType{EMemberKind::Struct, /* IsDynamic */ 0, /* IsSuper */ 0}, FInnerId(FDeclId(Id)))
46 Пустое тело функции.
```

<a id="sym-306628"></a>

## PlainProps::FMemberSpec::FMemberSpec

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSpecify.h, строка 47 · function

```
PlainProps::FMemberSpec::FMemberSpec(ESpecDynamicStruct)
```

AST · строки 47–47

```
47 Инициализирует — : FMemberSpec(FStructType{EMemberKind::Struct, /* IsDynamic */ 1, /* IsSuper */ 0}, NoId)
47 Пустое тело функции.
```

<a id="sym-306629"></a>

## PlainProps::FMemberSpec::FMemberSpec

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSpecify.h, строка 49 · prototype

```
PlainProps::FMemberSpec::FMemberSpec(ESizeType MaxSize,FMemberSpec Inner)
```

[Разбор связанной реализации](symbols-0305.md#sym-304436)

<a id="sym-306630"></a>

## PlainProps::FMemberSpec::FMemberSpec

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSpecify.h, строка 50 · prototype

```
PlainProps::FMemberSpec::FMemberSpec(TConstArrayView<FMemberType> Members,FOptionalInnerId InInnermostId)
```

[Разбор связанной реализации](symbols-0305.md#sym-304437)

<a id="sym-306631"></a>

## PlainProps::FMemberSpec::FMemberSpec

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSpecify.h, строка 51 · prototype

```
PlainProps::FMemberSpec::FMemberSpec(FMemberType Type,TConstArrayView<FMemberType> InnerRangeTypes,FOptionalInnerId InInnermostId)
```

[Разбор связанной реализации](symbols-0305.md#sym-304438)

<a id="sym-306632"></a>

## PlainProps::FMemberSpec::RangeWrap

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSpecify.h, строка 53 · function

```
void PlainProps::FMemberSpec::RangeWrap(ESizeType MaxSize)
```

Передаёт управление Ranges.Insert с аргументами MaxSize, 0. Сам вызов записан как отдельная инструкция.

AST · строки 53–53

```
53 Вызывает Ranges.Insert(MaxSize, 0)
```

<a id="sym-306633"></a>

## PlainProps::FMemberSpec::RangeWrap

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSpecify.h, строка 54 · function

```
void PlainProps::FMemberSpec::RangeWrap(FMemberType Range)
```

AST · строки 54–54

```
54 Вызывает Ranges.Insert(Range.AsRange().MaxSize, 0)
```

<a id="sym-306634"></a>

## PlainProps::FMemberSpec::operator FMemberSpecView

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSpecify.h, строка 56 · prototype

```
PlainProps::FMemberSpec::operator FMemberSpecView() const
```

[Разбор связанной реализации](symbols-0307.md#sym-306637)

<a id="sym-306635"></a>

## PlainProps::FMemberSpec::operator bool

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSpecify.h, строка 57 · function

```
PlainProps::FMemberSpec::operator bool() const
```

Границы Ctags · строки 57–57

```
57 Возвращает bSpecified
```

<a id="sym-306636"></a>

## PlainProps::FMemberSpec::FMemberSpec

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSpecify.h, строка 67 · function

```
PlainProps::FMemberSpec::FMemberSpec(FStructType Type,FOptionalInnerId Id)
```

AST · строки 67–67

```
67 Инициализирует — : InnermostType(Type), InnermostId(Id)
67 Пустое тело функции.
```

<a id="sym-306637"></a>

## PlainProps::FMemberSpec::operator FMemberSpecView

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSpecify.h, строка 70 · function

```
PlainProps::FMemberSpec::operator FMemberSpecView() const
```

Границы Ctags · строки 70–74

```
72 Вызывает checkf(bSpecified, TEXT("Bug, unspecified members should fail earlier checks."))
73 Возвращает { InnermostType, InnermostId, Ranges }
```

<a id="sym-306638"></a>

## PlainProps::Specify

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSpecify.h, строка 79 · function

```
FMemberSpec PlainProps::Specify()
```

Возвращает результат FMemberSpec с аргументами ReflectArithmetic<T>, NoId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает FMemberSpec(ReflectArithmetic<T>, NoId)
```

<a id="sym-306639"></a>

## PlainProps::Specify

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSpecify.h, строка 85 · function

```
FMemberSpec PlainProps::Specify(FEnumId Id)
```

Возвращает результат FMemberSpec с аргументами ReflectEnum<T>, Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает FMemberSpec(ReflectEnum<T>, Id)
```

<a id="sym-306640"></a>

## PlainProps::FSoleMemberSpec::FSoleMemberSpec

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSpecify.h, строка 108 · function

```
PlainProps::FSoleMemberSpec::FSoleMemberSpec(FDeclId InId,FMemberId Name,FMemberSpec Spec,FOptionalDeclId InSuper=NoId,uint16 Ver=0)
```

AST · строки 108–110

```
109 Инициализирует — : Id(InId), Super(InSuper), Version(Ver), MemberName(Name), MemberType(Spec)
110 Пустое тело функции.
```

<a id="sym-306641"></a>

## PlainProps::FSoleMemberSpec::operator FStructSpec

Plugins/Experimental/PlainProps/Source/Public/PlainPropsSpecify.h, строка 118 · function

```
PlainProps::FSoleMemberSpec::operator FStructSpec() const
```

Границы Ctags · строки 118–121

```
120 Возвращает {Id, Super, Version, EMemberPresence::RequireAll, MakeArrayView(&MemberName, 1), MakeArrayView(&MemberType, 1) }
```

<a id="sym-306642"></a>

## PlainProps::Private::Append

Plugins/Experimental/PlainProps/Source/Public/PlainPropsStringUtil.h, строка 13 · function

```
void PlainProps::Private::Append(char * & ToIt,std::string_view From)
```

AST · строки 13–19

```
15 Перебор — for (char Char : From)
17   Записывает в *ToIt++ значение Char
```

<a id="sym-306643"></a>

## PlainProps::Private::TConcat::__anon1b0ddf0b0102

Plugins/Experimental/PlainProps/Source/Public/PlainPropsStringUtil.h, строка 27 · function

```
PlainProps::Private::TConcat::__anon1b0ddf0b0102()
```

Лямбда AST · строки 27–33

```
26 Захват лямбды — []
28 Объявляет — std::array<char, Len + 1> Out;
29 Объявляет — char* OutIt = Out.data();
30 Операция — (Append(OutIt, Strs), ...)
31 Записывает в *OutIt значение '\0'
32 Возвращает Out
```

<a id="sym-306644"></a>

## PlainProps::Private::THexString::At

Plugins/Experimental/PlainProps/Source/Public/PlainPropsStringUtil.h, строка 41 · function

```
char PlainProps::Private::THexString::At(uint32 Idx)
```

AST · строки 41–45

```
43 Объявляет — uint64 Nibble = (N >> 4 * Idx) & uint64(15);
44 Возвращает static_cast<char>(Nibble > 9 ? Nibble - 10 + 'A' : Nibble + '0')
```

<a id="sym-306645"></a>

## PlainProps::Private::THexString::CalcLen

Plugins/Experimental/PlainProps/Source/Public/PlainPropsStringUtil.h, строка 49 · function

```
uint32 PlainProps::Private::THexString::CalcLen()
```

AST · строки 49–54

```
51 Объявляет — uint32 Idx = 15;
52 Цикл — for (; Idx && (N >> (Idx * 4)) == 0; --Idx)
53 Возвращает Idx + 1
```

<a id="sym-306646"></a>

## PlainProps::Private::TrimWhitespace

Plugins/Experimental/PlainProps/Source/Public/PlainPropsStringUtil.h, строка 60 · function

```
std::string_view PlainProps::Private::TrimWhitespace(std::string_view Str)
```

AST · строки 60–66

```
62 Объявляет — constexpr FAsciiSet Whitespace(" \v\f\t\r\n");
63 Цикл с условием — while (!Str.empty() && Whitespace.Contains(Str.front()))
63   Вызывает Str.remove_prefix(1)
64 Цикл с условием — while (!Str.empty() && Whitespace.Contains(Str.back()))
64   Вызывает Str.remove_suffix(1)
65 Возвращает Str
```

<a id="sym-306647"></a>

## PlainProps::Private::CountTokens

Plugins/Experimental/PlainProps/Source/Public/PlainPropsStringUtil.h, строка 70 · function

```
std::size_t PlainProps::Private::CountTokens(std::string_view Str,char Delimiter)
```

AST · строки 70–75

```
72 Объявляет — std::size_t Num = 1;
73 Перебор — for (char Char : Str)
73   Обновляет Num операцией += с (Char == Delimiter)
74 Возвращает Num > 1 ? Num : !TrimWhitespace(Str).empty()
```

<a id="sym-306648"></a>

## PlainProps::Private::ParseTokensImpl

Plugins/Experimental/PlainProps/Source/Public/PlainPropsStringUtil.h, строка 80 · function

```
std::array<std::string_view,N> PlainProps::Private::ParseTokensImpl(std::string_view Str,char Delimiter)
```

AST · строки 80–92

```
82 Объявляет — std::array<std::string_view, N> Out{};
83 Объявляет — std::size_t Idx = 0;
84 Цикл с условием — while (Idx < N)
86   Объявляет — std::size_t Pos = Str.find(Delimiter);
87   Записывает в Out[Idx++] значение TrimWhitespace(Str.substr(0, Pos))
88   Если (Pos == std::string_view::npos)
88     Выходит из ближайшего цикла или switch — break;
89   Вызывает Str.remove_prefix(Pos + 1)
91 Возвращает Out
```

<a id="sym-306649"></a>

## PlainProps::IllegalArithmetic

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypename.h, строка 61 · function

```
std::string_view PlainProps::IllegalArithmetic()
```

AST · строки 61–65

```
63 Операция — static_assert((int)Type + (int)Width == -1, "Illegal ELeafType/ELeafWidth combination");
64 Возвращает "ERR"
```

<a id="sym-306650"></a>

## PlainProps::SizeOf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 20 · function

```
SIZE_T PlainProps::SizeOf(ELeafWidth Width)
```

AST · строки 20–23

```
22 Возвращает SIZE_T(1) << static_cast<uint32>(Width)
```

<a id="sym-306651"></a>

## PlainProps::WidthOf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 25 · function

```
ELeafWidth PlainProps::WidthOf(SIZE_T Size)
```

AST · строки 25–29

```
27 Вызывает check(Size == 1 || Size == 2 || Size == 4 || Size == 8)
28 Возвращает static_cast<ELeafWidth>(FMath::FloorLog2NonZero_64(Size))
```

<a id="sym-306652"></a>

## PlainProps::SizeOf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 31 · function

```
SIZE_T PlainProps::SizeOf(ESizeType Width)
```

AST · строки 31–35

```
33 Вызывает check(Width != ESizeType::Uni)
34 Возвращает SIZE_T(1) << ((uint8)Width - 1) / 2
```

<a id="sym-306653"></a>

## PlainProps::Max

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 37 · function

```
uint64 PlainProps::Max(ESizeType Width)
```

AST · строки 37–41

```
39 Объявляет — const uint8_t LeadingZeroes[] = {63, 57, 56, 49, 48, 33, 32, 1, 0};
40 Возвращает ~uint64_t(0) >> LeadingZeroes[(uint8)Width]
```

<a id="sym-306654"></a>

## PlainProps::IllegalLeafWidth

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 44 · function

```
ELeafWidth PlainProps::IllegalLeafWidth()
```

AST · строки 44–48

```
46 Операция — static_assert(Size == 1);
47 Возвращает ELeafWidth::B8
```

<a id="sym-306655"></a>

## PlainProps::FMemberType::FMemberType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 84 · prototype

```
PlainProps::FMemberType::FMemberType()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-306656"></a>

## PlainProps::FMemberType::FMemberType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 85 · function

```
PlainProps::FMemberType::FMemberType(FLeafType InLeaf)
```

AST · строки 85–85

```
85 Инициализирует — : Leaf(InLeaf)
85 Пустое тело функции.
```

<a id="sym-306657"></a>

## PlainProps::FMemberType::FMemberType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 86 · function

```
PlainProps::FMemberType::FMemberType(ELeafType Type,ELeafWidth Width)
```

AST · строки 86–86

```
86 Инициализирует — : Leaf({EMemberKind::Leaf, Width, Type})
86 Пустое тело функции.
```

<a id="sym-306658"></a>

## PlainProps::FMemberType::FMemberType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 87 · function

```
PlainProps::FMemberType::FMemberType(FRangeType InRange)
```

AST · строки 87–87

```
87 Инициализирует — : Range(InRange)
87 Пустое тело функции.
```

<a id="sym-306659"></a>

## PlainProps::FMemberType::FMemberType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 88 · function

```
PlainProps::FMemberType::FMemberType(ESizeType MaxSize)
```

AST · строки 88–88

```
88 Инициализирует — : Range({EMemberKind::Range, MaxSize})
88 Пустое тело функции.
```

<a id="sym-306660"></a>

## PlainProps::FMemberType::FMemberType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 89 · function

```
PlainProps::FMemberType::FMemberType(FStructType InStruct)
```

AST · строки 89–89

```
89 Инициализирует — : Struct(InStruct)
89 Пустое тело функции.
```

<a id="sym-306661"></a>

## PlainProps::FMemberType::IsLeaf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 91 · function

```
bool PlainProps::FMemberType::IsLeaf() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда EMemberKind::Leaf.

AST · строки 91–91

```
91 Возвращает Kind == EMemberKind::Leaf
```

<a id="sym-306662"></a>

## PlainProps::FMemberType::IsRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 92 · function

```
bool PlainProps::FMemberType::IsRange() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда EMemberKind::Range.

AST · строки 92–92

```
92 Возвращает Kind == EMemberKind::Range
```

<a id="sym-306663"></a>

## PlainProps::FMemberType::IsStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 93 · function

```
bool PlainProps::FMemberType::IsStruct() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда EMemberKind::Struct.

AST · строки 93–93

```
93 Возвращает Kind == EMemberKind::Struct
```

<a id="sym-306664"></a>

## PlainProps::FMemberType::GetKind

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 94 · function

```
EMemberKind PlainProps::FMemberType::GetKind() const
```

AST · строки 94–94

```
94 Возвращает Kind
```

<a id="sym-306665"></a>

## PlainProps::FMemberType::AsLeaf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 96 · function

```
FLeafType PlainProps::FMemberType::AsLeaf() const
```

AST · строки 96–96

```
96 Вызывает check(IsLeaf())
96 Возвращает Leaf
```

<a id="sym-306666"></a>

## PlainProps::FMemberType::AsRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 97 · function

```
FRangeType PlainProps::FMemberType::AsRange() const
```

AST · строки 97–97

```
97 Вызывает check(IsRange())
97 Возвращает Range
```

<a id="sym-306667"></a>

## PlainProps::FMemberType::AsStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 98 · function

```
FStructType PlainProps::FMemberType::AsStruct() const
```

AST · строки 98–98

```
98 Вызывает check(IsStruct())
98 Возвращает Struct
```

<a id="sym-306668"></a>

## PlainProps::FMemberType::AsByte

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 99 · function

```
uint8 PlainProps::FMemberType::AsByte() const
```

AST · строки 99–99

```
99 Возвращает reinterpret_cast<const uint8&>(*this)
```

<a id="sym-306669"></a>

## PlainProps::operator ==

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 101 · function

```
bool PlainProps::operator ==(FMemberType A,FMemberType B)
```

AST · строки 101–101

```
101 Возвращает A.AsByte() == B.AsByte()
```

<a id="sym-306670"></a>

## PlainProps::FNameId::operator ==

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 115 · function

```
bool PlainProps::FNameId::operator ==(FNameId O) const
```

Результат определяет оператор == для левого операнда Idx и правого операнда O.Idx.

AST · строки 115–115

```
115 Возвращает Idx == O.Idx
```

<a id="sym-306671"></a>

## PlainProps::GetTypeHash

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 116 · function

```
uint32 PlainProps::GetTypeHash(FNameId Id)
```

AST · строки 116–116

```
116 Возвращает Id.Idx
```

<a id="sym-306672"></a>

## PlainProps::FMemberId::operator ==

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 123 · function

```
bool PlainProps::FMemberId::operator ==(FMemberId O) const
```

Результат определяет оператор == для левого операнда Id и правого операнда O.Id.

AST · строки 123–123

```
123 Возвращает Id == O.Id
```

<a id="sym-306673"></a>

## PlainProps::GetTypeHash

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 124 · function

```
uint32 PlainProps::GetTypeHash(FMemberId Member)
```

AST · строки 124–124

```
124 Возвращает Member.Id.Idx
```

<a id="sym-306674"></a>

## PlainProps::GetTypeHash

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 133 · function

```
uint32 PlainProps::GetTypeHash(FEnumId In)
```

Возвращает результат GetTypeHash с аргументами In.Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает GetTypeHash(In.Idx)
```

<a id="sym-306675"></a>

## PlainProps::GetTypeHash

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 141 · function

```
uint32 PlainProps::GetTypeHash(FStructId In)
```

Возвращает результат GetTypeHash с аргументами In.Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает GetTypeHash(In.Idx)
```

<a id="sym-306676"></a>

## PlainProps::LowerCast

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 157 · function

```
FDeclId PlainProps::LowerCast(FBindId Id)
```

AST · строки 157–157

```
157 Возвращает static_cast<FDeclId>(FStructId(Id))
```

<a id="sym-306677"></a>

## PlainProps::UpCast

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 158 · function

```
FBindId PlainProps::UpCast(FDeclId Id)
```

AST · строки 158–158

```
158 Возвращает static_cast<FBindId>(FStructId(Id))
```

<a id="sym-306678"></a>

## PlainProps::FInnerId::FInnerId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 165 · function

```
PlainProps::FInnerId::FInnerId(FEnumId In)
```

AST · строки 165–165

```
165 Инициализирует — : Idx(In.Idx)
165 Пустое тело функции.
```

<a id="sym-306679"></a>

## PlainProps::FInnerId::FInnerId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 166 · function

```
PlainProps::FInnerId::FInnerId(FStructId In)
```

AST · строки 166–166

```
166 Инициализирует — : Idx(In.Idx)
166 Пустое тело функции.
```

<a id="sym-306680"></a>

## PlainProps::FInnerId::AsEnum

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 168 · function

```
FEnumId PlainProps::FInnerId::AsEnum() const
```

AST · строки 168–168

```
168 Возвращает {Idx}
```

<a id="sym-306681"></a>

## PlainProps::FInnerId::AsStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 169 · function

```
FStructId PlainProps::FInnerId::AsStruct() const
```

AST · строки 169–169

```
169 Возвращает {Idx}
```

<a id="sym-306682"></a>

## PlainProps::FInnerId::AsStructDeclId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 170 · function

```
FDeclId PlainProps::FInnerId::AsStructDeclId() const
```

AST · строки 170–170

```
170 Возвращает {Idx}
```

<a id="sym-306683"></a>

## PlainProps::FInnerId::AsStructBindId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 171 · function

```
FBindId PlainProps::FInnerId::AsStructBindId() const
```

AST · строки 171–171

```
171 Возвращает {Idx}
```

<a id="sym-306684"></a>

## PlainProps::GetTypeHash

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 173 · function

```
uint32 PlainProps::GetTypeHash(FInnerId In)
```

Возвращает результат GetTypeHash с аргументами In.Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–173

```
173 Возвращает GetTypeHash(In.Idx)
```

<a id="sym-306685"></a>

## PlainProps::FInnerId::FInnerId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 175 · function

```
PlainProps::FInnerId::FInnerId(uint32 InIdx)
```

AST · строки 175–175

```
175 Инициализирует — : Idx(InIdx)
175 Пустое тело функции.
```

<a id="sym-306686"></a>

## PlainProps::FSchemaId::operator ==

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 185 · function

```
bool PlainProps::FSchemaId::operator ==(FSchemaId O) const
```

Результат определяет оператор == для левого операнда Idx и правого операнда O.Idx.

AST · строки 185–185

```
185 Возвращает Idx == O.Idx
```

<a id="sym-306687"></a>

## PlainProps::GetTypeHash

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 186 · function

```
uint32 PlainProps::GetTypeHash(FSchemaId Schema)
```

Возвращает результат GetTypeHash с аргументами Schema.Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–186

```
186 Возвращает GetTypeHash(Schema.Idx)
```

<a id="sym-306688"></a>

## PlainProps::KeepDebugInfo

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 191 · function

```
void PlainProps::KeepDebugInfo(FStructSchemaId *)
```

Границы Ctags · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-306689"></a>

## PlainProps::KeepDebugInfo

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 195 · function

```
void PlainProps::KeepDebugInfo(FEnumSchemaId *)
```

Границы Ctags · строки 195–195

```
195 Пустое тело функции.
```

<a id="sym-306690"></a>

## PlainProps::FScopeId::FScopeId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 214 · function

```
PlainProps::FScopeId::FScopeId(FNoId)
```

AST · строки 214–214

```
214 Инициализирует — : Handle(Unscoped)
214 Пустое тело функции.
```

<a id="sym-306691"></a>

## PlainProps::FScopeId::FScopeId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 215 · function

```
PlainProps::FScopeId::FScopeId(FFlatScopeId Flat)
```

AST · строки 215–215

```
215 Инициализирует — : Handle(Flat.Name.Idx)
215 Вызывает check(AsFlat().Name == Flat.Name)
```

<a id="sym-306692"></a>

## PlainProps::FScopeId::FScopeId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 216 · function

```
PlainProps::FScopeId::FScopeId(FNestedScopeId Nested)
```

AST · строки 216–216

```
216 Инициализирует — : Handle(Nested.Idx | NestedBit)
216 Вызывает check(AsNested().Idx == Nested.Idx)
```

<a id="sym-306693"></a>

## PlainProps::FScopeId::operator bool

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 218 · function

```
PlainProps::FScopeId::operator bool() const
```

Границы Ctags · строки 218–218

```
218 Возвращает Handle != ~0u
```

<a id="sym-306694"></a>

## PlainProps::FScopeId::IsFlat

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 219 · function

```
bool PlainProps::FScopeId::IsFlat() const
```

AST · строки 219–219

```
219 Возвращает !(Handle & NestedBit)
```

<a id="sym-306695"></a>

## PlainProps::FScopeId::IsNested

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 220 · function

```
bool PlainProps::FScopeId::IsNested() const
```

AST · строки 220–220

```
220 Возвращает !!(*this) & !!(Handle & NestedBit)
```

<a id="sym-306696"></a>

## PlainProps::FScopeId::AsFlat

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 221 · function

```
FFlatScopeId PlainProps::FScopeId::AsFlat() const
```

AST · строки 221–221

```
221 Вызывает check(IsFlat())
221 Возвращает {FNameId{Handle}}
```

<a id="sym-306697"></a>

## PlainProps::FScopeId::AsNested

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 222 · function

```
FNestedScopeId PlainProps::FScopeId::AsNested() const
```

AST · строки 222–222

```
222 Вызывает check(IsNested())
222 Возвращает {Handle & ~NestedBit}
```

<a id="sym-306698"></a>

## PlainProps::FScopeId::AsInt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 223 · function

```
uint32 PlainProps::FScopeId::AsInt() const
```

AST · строки 223–223

```
223 Возвращает Handle
```

<a id="sym-306699"></a>

## PlainProps::FScopeId::operator ==

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 224 · function

```
bool PlainProps::FScopeId::operator ==(FScopeId O) const
```

Результат определяет оператор == для левого операнда Handle и правого операнда O.Handle.

AST · строки 224–224

```
224 Возвращает Handle == O.Handle
```

<a id="sym-306700"></a>

## PlainProps::FConcreteTypenameId::operator ==

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 232 · function

```
bool PlainProps::FConcreteTypenameId::operator ==(FConcreteTypenameId O) const
```

Результат определяет оператор == для левого операнда Id и правого операнда O.Id.

AST · строки 232–232

```
232 Возвращает Id == O.Id
```

<a id="sym-306701"></a>

## PlainProps::FBaseTypenameId::FBaseTypenameId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 237 · function

```
PlainProps::FBaseTypenameId::FBaseTypenameId(uint8 InNumParameters,uint32 InIdx)
```

AST · строки 237–242

```
238 Инициализирует — : NumParameters(InNumParameters) , Idx(InIdx)
241 Вызывает check(Idx == InIdx)
```

<a id="sym-306702"></a>

## PlainProps::FBaseTypenameId::AsInt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 247 · function

```
uint32 PlainProps::FBaseTypenameId::AsInt() const
```

AST · строки 247–247

```
247 Возвращает (Idx << 8) + NumParameters
```

<a id="sym-306703"></a>

## PlainProps::FBaseTypenameId::FromInt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 248 · function

```
FBaseTypenameId PlainProps::FBaseTypenameId::FromInt(uint32 Int)
```

AST · строки 248–248

```
248 Возвращает FBaseTypenameId(static_cast<uint8>(Int), Int >> 8)
```

<a id="sym-306704"></a>

## PlainProps::FBaseTypenameId::operator ==

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 249 · function

```
bool PlainProps::FBaseTypenameId::operator ==(FBaseTypenameId O) const
```

AST · строки 249–249

```
249 Возвращает AsInt() == O.AsInt()
```

<a id="sym-306705"></a>

## PlainProps::FParametricTypeId::FromInt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 255 · function

```
FParametricTypeId PlainProps::FParametricTypeId::FromInt(uint32 Int)
```

AST · строки 255–255

```
255 Возвращает static_cast<FParametricTypeId&&>(FBaseTypenameId::FromInt(Int))
```

<a id="sym-306706"></a>

## PlainProps::FTypenameId::FTypenameId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 260 · function

```
PlainProps::FTypenameId::FTypenameId(FParametricTypeId Parametric)
```

AST · строки 260–260

```
260 Инициализирует — : FBaseTypenameId(Parametric)
260 Вызывает check(AsParametric().AsInt() == Parametric.AsInt())
```

<a id="sym-306707"></a>

## PlainProps::FTypenameId::FTypenameId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 261 · function

```
PlainProps::FTypenameId::FTypenameId(FConcreteTypenameId Concrete)
```

AST · строки 261–261

```
261 Инициализирует — : FBaseTypenameId(0, Concrete.Id.Idx)
261 Вызывает check(AsConcrete().Id == Concrete.Id)
```

<a id="sym-306708"></a>

## PlainProps::FTypenameId::IsConcrete

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 263 · function

```
bool PlainProps::FTypenameId::IsConcrete() const
```

Результат определяет оператор == для левого операнда NumParameters и правого операнда 0.

AST · строки 263–263

```
263 Возвращает NumParameters == 0
```

<a id="sym-306709"></a>

## PlainProps::FTypenameId::IsParametric

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 264 · function

```
bool PlainProps::FTypenameId::IsParametric() const
```

AST · строки 264–264

```
264 Возвращает !IsConcrete()
```

<a id="sym-306710"></a>

## PlainProps::FTypenameId::AsConcrete

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 265 · function

```
FConcreteTypenameId PlainProps::FTypenameId::AsConcrete() const
```

AST · строки 265–265

```
265 Вызывает check(IsConcrete())
265 Возвращает { FNameId{Idx} }
```

<a id="sym-306711"></a>

## PlainProps::FTypenameId::AsParametric

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 266 · function

```
FParametricTypeId PlainProps::FTypenameId::AsParametric() const
```

AST · строки 266–266

```
266 Вызывает check(IsParametric())
266 Возвращает FParametricTypeId(NumParameters, Idx)
```

<a id="sym-306712"></a>

## PlainProps::FType::operator ==

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 276 · function

```
bool PlainProps::FType::operator ==(FType O) const
```

AST · строки 276–276

```
276 Возвращает Scope.AsInt() == O.Scope.AsInt() && Name.AsInt() == O.Name.AsInt()
```

<a id="sym-306713"></a>

## PlainProps::GetTypeHash

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 277 · function

```
uint32 PlainProps::GetTypeHash(FType Type)
```

AST · строки 277–277

```
277 Возвращает HashCombineFast(Type.Scope.AsInt(), Type.Name.Idx)
```

<a id="sym-306714"></a>

## PlainProps::ToIdx

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 283 · function

```
uint32 PlainProps::ToIdx(IdType Id)
```

AST · строки 283–286

```
285 Возвращает Id.Idx
```

<a id="sym-306715"></a>

## PlainProps::ToIdx

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 287 · function

```
uint32 PlainProps::ToIdx(FMemberId Name)
```

AST · строки 287–287

```
287 Возвращает Name.Id.Idx
```

<a id="sym-306716"></a>

## PlainProps::ToIdx

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 288 · function

```
uint32 PlainProps::ToIdx(FParametricTypeId Id)
```

Возвращает результат Id.AsInt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–288

```
288 Возвращает Id.AsInt()
```

<a id="sym-306717"></a>

## PlainProps::ToIdx

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 289 · function

```
uint32 PlainProps::ToIdx(FConcreteTypenameId Name)
```

AST · строки 289–289

```
289 Возвращает Name.Id.Idx
```

<a id="sym-306718"></a>

## PlainProps::FromIdx

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 292 · function

```
IdType PlainProps::FromIdx(uint32 Idx)
```

AST · строки 292–295

```
294 Возвращает {Idx}
```

<a id="sym-306719"></a>

## PlainProps::FromIdx

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 296 · function

```
FMemberId PlainProps::FromIdx(uint32 Idx)
```

AST · строки 296–296

```
296 Возвращает {{Idx}}
```

<a id="sym-306720"></a>

## PlainProps::FromIdx

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 297 · function

```
FInnerId PlainProps::FromIdx(uint32 Idx)
```

Возвращает результат FInnerId с аргументами Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–297

```
297 Возвращает FInnerId(Idx)
```

<a id="sym-306721"></a>

## PlainProps::FromIdx

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 298 · function

```
FParametricTypeId PlainProps::FromIdx(uint32 Idx)
```

Возвращает результат FParametricTypeId::FromInt с аргументами Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–298

```
298 Возвращает FParametricTypeId::FromInt(Idx)
```

<a id="sym-306722"></a>

## PlainProps::FOptionalId::operator bool

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 305 · function

```
PlainProps::FOptionalId::operator bool() const
```

Границы Ctags · строки 305–305

```
305 Возвращает Idx != ~0u
```

<a id="sym-306723"></a>

## PlainProps::GetTypeHash

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 306 · function

```
uint32 PlainProps::GetTypeHash(FOptionalId Id)
```

AST · строки 306–306

```
306 Возвращает Id.Idx
```

<a id="sym-306724"></a>

## PlainProps::TOptionalId::TOptionalId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 313 · prototype

```
PlainProps::TOptionalId::TOptionalId()
```

Явное объявление · строки 313–313

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-306725"></a>

## PlainProps::TOptionalId::TOptionalId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 314 · function

```
PlainProps::TOptionalId::TOptionalId(FNoId)
```

AST · строки 314–314

```
314 Пустое тело функции.
```

<a id="sym-306726"></a>

## PlainProps::TOptionalId::TOptionalId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 317 · function

```
PlainProps::TOptionalId::TOptionalId(U Id)
```

AST · строки 317–320

```
319 Записывает в Idx значение ToIdx(static_cast<T>(Id))
```

<a id="sym-306727"></a>

## PlainProps::TOptionalId::TOptionalId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 323 · function

```
PlainProps::TOptionalId::TOptionalId(TOptionalId<U> In)
```

AST · строки 323–325

```
324 Инициализирует — : FOptionalId(static_cast<const FOptionalId&>(In))
325 Пустое тело функции.
```

<a id="sym-306728"></a>

## PlainProps::TOptionalId::operator TOptionalId<U>

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 328 · function

```
PlainProps::TOptionalId::operator TOptionalId<U>() const
```

Границы Ctags · строки 328–331

```
330 Возвращает static_cast<const TOptionalId<U>&>(static_cast<const FOptionalId&>(*this))
```

<a id="sym-306729"></a>

## PlainProps::TOptionalId::Get

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 333 · function

```
T PlainProps::TOptionalId::Get() const
```

AST · строки 333–337

```
335 Вызывает check(*this)
336 Возвращает FromIdx<T>(Idx)
```

<a id="sym-306730"></a>

## PlainProps::TOptionalId::GetOr

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 339 · function

```
T PlainProps::TOptionalId::GetOr(T Fallback) const
```

AST · строки 339–342

```
341 Возвращает *this ? FromIdx<T>(Idx) : Fallback
```

<a id="sym-306731"></a>

## PlainProps::operator ==

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 344 · function

```
bool PlainProps::operator ==(TOptionalId A,TOptionalId B)
```

Результат определяет оператор == для левого операнда A.Idx и правого операнда B.Idx.

AST · строки 344–344

```
344 Возвращает A.Idx == B.Idx
```

<a id="sym-306732"></a>

## PlainProps::operator !=

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 345 · function

```
bool PlainProps::operator !=(TOptionalId A,TOptionalId B)
```

Результат определяет оператор != для левого операнда A.Idx и правого операнда B.Idx.

AST · строки 345–345

```
345 Возвращает A.Idx != B.Idx
```

<a id="sym-306733"></a>

## PlainProps::ToOptional

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 363 · function

```
TOptionalId<IdType> PlainProps::ToOptional(IdType Id)
```

AST · строки 363–363

```
363 Возвращает Id
```

<a id="sym-306734"></a>

## PlainProps::ToOptionalInner

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 365 · function

```
FOptionalInnerId PlainProps::ToOptionalInner(FOptionalEnumId In)
```

AST · строки 365–365

```
365 Возвращает static_cast<const FOptionalInnerId&>(static_cast<const FOptionalId&>(In))
```

<a id="sym-306735"></a>

## PlainProps::ToOptionalInner

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 366 · function

```
FOptionalInnerId PlainProps::ToOptionalInner(FOptionalStructId In)
```

AST · строки 366–366

```
366 Возвращает static_cast<const FOptionalInnerId&>(static_cast<const FOptionalId&>(In))
```

<a id="sym-306736"></a>

## PlainProps::ToOptionalInner

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 367 · function

```
FOptionalInnerId PlainProps::ToOptionalInner(FOptionalDeclId In)
```

AST · строки 367–367

```
367 Возвращает static_cast<const FOptionalInnerId&>(static_cast<const FOptionalId&>(In))
```

<a id="sym-306737"></a>

## PlainProps::ToOptionalEnum

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 368 · function

```
FOptionalEnumId PlainProps::ToOptionalEnum(FOptionalInnerId In)
```

AST · строки 368–368

```
368 Возвращает static_cast<const FOptionalEnumId&>(static_cast<const FOptionalId&>(In))
```

<a id="sym-306738"></a>

## PlainProps::ToOptionalStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 369 · function

```
FOptionalStructId PlainProps::ToOptionalStruct(FOptionalInnerId In)
```

AST · строки 369–369

```
369 Возвращает static_cast<const FOptionalStructId&>(static_cast<const FOptionalId&>(In))
```

<a id="sym-306739"></a>

## PlainProps::ToOptionalStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 370 · function

```
FOptionalStructId PlainProps::ToOptionalStruct(FOptionalDeclId In)
```

AST · строки 370–370

```
370 Возвращает static_cast<const FOptionalStructId&>(static_cast<const FOptionalId&>(In))
```

<a id="sym-306740"></a>

## PlainProps::ToOptionalStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 371 · function

```
FOptionalStructId PlainProps::ToOptionalStruct(FOptionalBindId In)
```

AST · строки 371–371

```
371 Возвращает static_cast<const FOptionalStructId&>(static_cast<const FOptionalId&>(In))
```

<a id="sym-306741"></a>

## PlainProps::ToOptionalDeclId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 372 · function

```
FOptionalDeclId PlainProps::ToOptionalDeclId(FOptionalInnerId In)
```

AST · строки 372–372

```
372 Возвращает static_cast<const FOptionalDeclId&>(static_cast<const FOptionalId&>(In))
```

<a id="sym-306742"></a>

## PlainProps::ToOptionalSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 373 · function

```
FOptionalSchemaId PlainProps::ToOptionalSchema(FOptionalStructSchemaId In)
```

AST · строки 373–373

```
373 Возвращает static_cast<const FOptionalSchemaId&>(static_cast<const FOptionalId&>(In))
```

<a id="sym-306743"></a>

## PlainProps::ToOptionalSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 374 · function

```
FOptionalSchemaId PlainProps::ToOptionalSchema(FOptionalEnumSchemaId In)
```

AST · строки 374–374

```
374 Возвращает static_cast<const FOptionalSchemaId&>(static_cast<const FOptionalId&>(In))
```

<a id="sym-306744"></a>

## PlainProps::ToOptionalEnum

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 375 · function

```
FOptionalEnumSchemaId PlainProps::ToOptionalEnum(FOptionalSchemaId In)
```

AST · строки 375–375

```
375 Возвращает static_cast<const FOptionalEnumSchemaId&>(static_cast<const FOptionalId&>(In))
```

<a id="sym-306745"></a>

## PlainProps::ToOptionalStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 376 · function

```
FOptionalStructSchemaId PlainProps::ToOptionalStruct(FOptionalSchemaId In)
```

AST · строки 376–376

```
376 Возвращает static_cast<const FOptionalStructSchemaId&>(static_cast<const FOptionalId&>(In))
```

<a id="sym-306746"></a>

## PlainProps::FNestedScope::operator ==

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 386 · function

```
bool PlainProps::FNestedScope::operator ==(FNestedScope O) const
```

AST · строки 386–386

```
386 Возвращает Outer.AsInt() == O.Outer.AsInt() && Inner.Name == O.Inner.Name
```

<a id="sym-306747"></a>

## PlainProps::GetTypeHash

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 387 · function

```
uint32 PlainProps::GetTypeHash(FNestedScope Scope)
```

AST · строки 387–387

```
387 Возвращает HashCombineFast(Scope.Outer.AsInt(), Scope.Inner.Name.Idx)
```

<a id="sym-306748"></a>

## PlainProps::FParametricType::operator ==

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 398 · function

```
bool PlainProps::FParametricType::operator ==(FParametricType O) const
```

AST · строки 398–398

```
398 Возвращает Name == O.Name && Parameters.AsInt() == O.Parameters.AsInt()
```

<a id="sym-306749"></a>

## PlainProps::FParametricTypeView::FParametricTypeView

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 404 · function

```
PlainProps::FParametricTypeView::FParametricTypeView(FConcreteTypenameId InName,uint8 NumParams,const FType * Params)
```

AST · строки 404–404

```
404 Инициализирует — : Name(InName), NumParameters(NumParams), Parameters(Params)
404 Пустое тело функции.
```

<a id="sym-306750"></a>

## PlainProps::FParametricTypeView::FParametricTypeView

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 405 · function

```
PlainProps::FParametricTypeView::FParametricTypeView(FOptionalConcreteTypenameId InName,uint8 NumParams,const FType * Params)
```

AST · строки 405–405

```
405 Инициализирует — : Name(InName), NumParameters(NumParams), Parameters(Params)
405 Пустое тело функции.
```

<a id="sym-306751"></a>

## PlainProps::FParametricTypeView::FParametricTypeView

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 406 · prototype

```
PlainProps::FParametricTypeView::FParametricTypeView(FConcreteTypenameId InName,TConstArrayView<FType> Params)
```

[Разбор связанной реализации](symbols-0305.md#sym-304490)

<a id="sym-306752"></a>

## PlainProps::FParametricTypeView::FParametricTypeView

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 407 · prototype

```
PlainProps::FParametricTypeView::FParametricTypeView(FOptionalConcreteTypenameId InName,TConstArrayView<FType> Params)
```

Реализация для этой записи пока не установлена.

<a id="sym-306753"></a>

## PlainProps::FParametricTypeView::GetParameters

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 413 · function

```
TConstArrayView<FType> PlainProps::FParametricTypeView::GetParameters() const
```

Возвращает результат MakeArrayView с аргументами Parameters, NumParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–413

```
413 Возвращает MakeArrayView(Parameters, NumParameters)
```

<a id="sym-306754"></a>

## PlainProps::FUnpackedLeafType::FUnpackedLeafType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 438 · function

```
PlainProps::FUnpackedLeafType::FUnpackedLeafType(ELeafType InType,ELeafWidth InWidth)
```

AST · строки 438–438

```
438 Инициализирует — : Type(InType), Width(InWidth)
438 Пустое тело функции.
```

<a id="sym-306755"></a>

## PlainProps::FUnpackedLeafType::FUnpackedLeafType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 439 · function

```
PlainProps::FUnpackedLeafType::FUnpackedLeafType(FLeafType In)
```

AST · строки 439–439

```
439 Инициализирует — : Type(In.Type), Width(In.Width)
439 Пустое тело функции.
```

<a id="sym-306756"></a>

## PlainProps::FUnpackedLeafType::AsInt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 441 · function

```
uint16 PlainProps::FUnpackedLeafType::AsInt() const
```

AST · строки 441–441

```
441 Возвращает BitCast<uint16>(*this)
```

<a id="sym-306757"></a>

## PlainProps::FUnpackedLeafType::operator ==

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 442 · function

```
bool PlainProps::FUnpackedLeafType::operator ==(FUnpackedLeafType O) const
```

AST · строки 442–442

```
442 Возвращает AsInt() == O.AsInt()
```

<a id="sym-306758"></a>

## PlainProps::FUnpackedLeafType::Pack

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 443 · function

```
FMemberType PlainProps::FUnpackedLeafType::Pack() const
```

Возвращает результат FMemberType с аргументами Type, Width. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–443

```
443 Возвращает FMemberType(Type, Width)
```

<a id="sym-306759"></a>

## PlainProps::IllegalLeaf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 450 · function

```
FUnpackedLeafType PlainProps::IllegalLeaf()
```

AST · строки 450–454

```
452 Операция — static_assert(!sizeof(T), "Unsupported leaf type");
453 Возвращает { ELeafType::Bool, ELeafWidth::B8 }
```

<a id="sym-306760"></a>

## PlainProps::MakeLeafType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 476 · function

```
FUnpackedLeafType PlainProps::MakeLeafType()
```

AST · строки 476–476

```
476 Возвращает ReflectArithmetic<T>
```

<a id="sym-306761"></a>

## PlainProps::MakeLeafType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 479 · function

```
FUnpackedLeafType PlainProps::MakeLeafType()
```

AST · строки 479–479

```
479 Возвращает ReflectEnum<T>
```

<a id="sym-306762"></a>

## PlainProps::RangeSizeOf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 486 · function

```
ESizeType PlainProps::RangeSizeOf(bool)
```

AST · строки 486–486

```
486 Возвращает ESizeType::Uni
```

<a id="sym-306763"></a>

## PlainProps::RangeSizeOf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 487 · function

```
ESizeType PlainProps::RangeSizeOf(int8)
```

AST · строки 487–487

```
487 Возвращает ESizeType::S8
```

<a id="sym-306764"></a>

## PlainProps::RangeSizeOf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 488 · function

```
ESizeType PlainProps::RangeSizeOf(int16)
```

AST · строки 488–488

```
488 Возвращает ESizeType::S16
```

<a id="sym-306765"></a>

## PlainProps::RangeSizeOf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 489 · function

```
ESizeType PlainProps::RangeSizeOf(int32)
```

AST · строки 489–489

```
489 Возвращает ESizeType::S32
```

<a id="sym-306766"></a>

## PlainProps::RangeSizeOf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 490 · function

```
ESizeType PlainProps::RangeSizeOf(int64)
```

AST · строки 490–490

```
490 Возвращает ESizeType::S64
```

<a id="sym-306767"></a>

## PlainProps::RangeSizeOf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 491 · function

```
ESizeType PlainProps::RangeSizeOf(uint8)
```

AST · строки 491–491

```
491 Возвращает ESizeType::U8
```

<a id="sym-306768"></a>

## PlainProps::RangeSizeOf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 492 · function

```
ESizeType PlainProps::RangeSizeOf(uint16)
```

AST · строки 492–492

```
492 Возвращает ESizeType::U16
```

<a id="sym-306769"></a>

## PlainProps::RangeSizeOf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 493 · function

```
ESizeType PlainProps::RangeSizeOf(uint32)
```

AST · строки 493–493

```
493 Возвращает ESizeType::U32
```

<a id="sym-306770"></a>

## PlainProps::RangeSizeOf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 494 · function

```
ESizeType PlainProps::RangeSizeOf(uint64)
```

AST · строки 494–494

```
494 Возвращает ESizeType::U64
```

<a id="sym-306771"></a>

## PlainProps::AlignPtr

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 499 · function

```
const T * PlainProps::AlignPtr(const void * Ptr)
```

AST · строки 499–502

```
501 Возвращает static_cast<const T*>(Align(Ptr, alignof(T)))
```

<a id="sym-306772"></a>

## PlainProps::FIdsBase::~FIdsBase

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 516 · function

```
PlainProps::FIdsBase::~FIdsBase()
```

AST · строки 516–516

```
516 Пустое тело функции.
```

<a id="sym-306773"></a>

## PlainProps::FIdsBase::NumNames

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 518 · prototype

```
uint32 PlainProps::FIdsBase::NumNames() const
```

Явное объявление · строки 518–518

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-306774"></a>

## PlainProps::FIdsBase::NumNestedScopes

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 519 · prototype

```
uint32 PlainProps::FIdsBase::NumNestedScopes() const
```

Явное объявление · строки 519–519

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-306775"></a>

## PlainProps::FIdsBase::NumParametricTypes

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 520 · prototype

```
uint32 PlainProps::FIdsBase::NumParametricTypes() const
```

Явное объявление · строки 520–520

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-306776"></a>

## PlainProps::FIdsBase::Resolve

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 522 · prototype

```
FNestedScope PlainProps::FIdsBase::Resolve(FNestedScopeId Id) const
```

Явное объявление · строки 522–522

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-306777"></a>

## PlainProps::FIdsBase::Resolve

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 523 · prototype

```
FParametricTypeView PlainProps::FIdsBase::Resolve(FParametricTypeId Id) const
```

Явное объявление · строки 523–523

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-306778"></a>

## PlainProps::FIdsBase::AppendString

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 525 · prototype

```
void PlainProps::FIdsBase::AppendString(FUtf8Builder & Out,FNameId Name) const
```

Явное объявление · строки 525–525

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-306779"></a>

## PlainProps::FIdsBase::AppendString

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 526 · prototype

```
void PlainProps::FIdsBase::AppendString(FUtf8Builder & Out,FMemberId Name) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305231)

<a id="sym-306780"></a>

## PlainProps::FIdsBase::AppendString

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 527 · prototype

```
void PlainProps::FIdsBase::AppendString(FUtf8Builder & Out,FOptionalMemberId Name) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305232)

<a id="sym-306781"></a>

## PlainProps::FIdsBase::AppendString

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 528 · prototype

```
void PlainProps::FIdsBase::AppendString(FUtf8Builder & Out,FScopeId Scope) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305233)

<a id="sym-306782"></a>

## PlainProps::FIdsBase::AppendString

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 529 · prototype

```
void PlainProps::FIdsBase::AppendString(FUtf8Builder & Out,FTypenameId Typename) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305234)

<a id="sym-306783"></a>

## PlainProps::FIdsBase::AppendString

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 530 · prototype

```
void PlainProps::FIdsBase::AppendString(FUtf8Builder & Out,FType Type) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305235)

<a id="sym-306784"></a>

## PlainProps::FIds::NumEnums

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 540 · prototype

```
uint32 PlainProps::FIds::NumEnums() const
```

Явное объявление · строки 540–540

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-306785"></a>

## PlainProps::FIds::NumStructs

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 541 · prototype

```
uint32 PlainProps::FIds::NumStructs() const
```

Явное объявление · строки 541–541

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-306786"></a>

## PlainProps::FIds::Resolve

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 542 · prototype

```
FType PlainProps::FIds::Resolve(FEnumId Id) const
```

Явное объявление · строки 542–542

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-306787"></a>

## PlainProps::FIds::Resolve

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 543 · prototype

```
FType PlainProps::FIds::Resolve(FStructId Id) const
```

Явное объявление · строки 543–543

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-306788"></a>

## PlainProps::FIds::AppendString

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 545 · prototype

```
void PlainProps::FIds::AppendString(FUtf8Builder & Out,FEnumId Enum) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305236)

<a id="sym-306789"></a>

## PlainProps::FIds::AppendString

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 546 · prototype

```
void PlainProps::FIds::AppendString(FUtf8Builder & Out,FStructId Struct) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305237)

<a id="sym-306790"></a>

## PlainProps::FDebugIds::FDebugIds

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 553 · function

```
PlainProps::FDebugIds::FDebugIds(const FIds & InIds)
```

AST · строки 553–553

```
553 Инициализирует — : Ids(InIds)
553 Пустое тело функции.
```

<a id="sym-306791"></a>

## PlainProps::FDebugIds::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 555 · prototype

```
FString PlainProps::FDebugIds::Print(FNameId Name) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305240)

<a id="sym-306792"></a>

## PlainProps::FDebugIds::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 556 · prototype

```
FString PlainProps::FDebugIds::Print(FMemberId Name) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305241)

<a id="sym-306793"></a>

## PlainProps::FDebugIds::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 557 · prototype

```
FString PlainProps::FDebugIds::Print(FOptionalMemberId Name) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305242)

<a id="sym-306794"></a>

## PlainProps::FDebugIds::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 558 · prototype

```
FString PlainProps::FDebugIds::Print(FScopeId Scope) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305244)

<a id="sym-306795"></a>

## PlainProps::FDebugIds::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 559 · prototype

```
FString PlainProps::FDebugIds::Print(FTypenameId Typename) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305246)

<a id="sym-306796"></a>

## PlainProps::FDebugIds::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 560 · prototype

```
FString PlainProps::FDebugIds::Print(FConcreteTypenameId Typename) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305247)

<a id="sym-306797"></a>

## PlainProps::FDebugIds::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 561 · prototype

```
FString PlainProps::FDebugIds::Print(FParametricTypeId Typename) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305248)

<a id="sym-306798"></a>

## PlainProps::FDebugIds::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 562 · prototype

```
FString PlainProps::FDebugIds::Print(FType Type) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305249)

<a id="sym-306799"></a>

## PlainProps::FDebugIds::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 563 · prototype

```
FString PlainProps::FDebugIds::Print(FEnumId Enum) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305250)

<a id="sym-306800"></a>

## PlainProps::FDebugIds::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 564 · prototype

```
FString PlainProps::FDebugIds::Print(FStructId Struct) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305251)

<a id="sym-306801"></a>

## PlainProps::FDebugIds::Print

Plugins/Experimental/PlainProps/Source/Public/PlainPropsTypes.h, строка 565 · prototype

```
FString PlainProps::FDebugIds::Print(const struct FMemberSchema & Schema) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305252)

<a id="sym-306802"></a>

## PlainProps::UE::FSensitiveName::FSensitiveName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 51 · prototype

```
PlainProps::UE::FSensitiveName::FSensitiveName(FName Name)
```

[Разбор связанной реализации](symbols-0307.md#sym-306825)

<a id="sym-306803"></a>

## PlainProps::UE::FSensitiveName::FSensitiveName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 52 · function

```
PlainProps::UE::FSensitiveName::FSensitiveName(FAnsiStringView Name)
```

AST · строки 52–52

```
52 Инициализирует — : FSensitiveName(FName(Name))
52 Пустое тело функции.
```

<a id="sym-306804"></a>

## PlainProps::UE::FSensitiveName::ToName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 53 · function

```
FName PlainProps::UE::FSensitiveName::ToName() const
```

AST · строки 53–53

```
53 Возвращает FName(GetComparisonId(), GetDisplayId(), GetNumber())
```

<a id="sym-306805"></a>

## PlainProps::UE::FSensitiveName::AppendString

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 54 · function

```
void PlainProps::UE::FSensitiveName::AppendString(FUtf8StringBuilderBase & Out) const
```

AST · строки 54–54

```
54 Вызывает ToName().AppendString(Out)
```

<a id="sym-306806"></a>

## PlainProps::UE::FSensitiveName::ToUnstableInt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 55 · prototype

```
IntType PlainProps::UE::FSensitiveName::ToUnstableInt() const
```

[Разбор связанной реализации](symbols-0307.md#sym-306827)

<a id="sym-306807"></a>

## PlainProps::UE::FSensitiveName::FromUnstableInt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 56 · function

```
FSensitiveName PlainProps::UE::FSensitiveName::FromUnstableInt(IntType UnstableInt)
```

Возвращает результат FSensitiveName с аргументами UnstableInt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает FSensitiveName(UnstableInt)
```

<a id="sym-306808"></a>

## PlainProps::UE::FSensitiveName::operator ==

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 57 · function

```
bool PlainProps::UE::FSensitiveName::operator ==(FSensitiveName Other) const
```

AST · строки 57–57

```
57 Возвращает ToUnstableInt() == Other.ToUnstableInt()
```

<a id="sym-306809"></a>

## PlainProps::UE::FSensitiveName::operator !=

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 58 · function

```
bool PlainProps::UE::FSensitiveName::operator !=(FSensitiveName Other) const
```

AST · строки 58–58

```
58 Возвращает !(*this == Other)
```

<a id="sym-306810"></a>

## PlainProps::UE::GetTypeHash

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 59 · function

```
uint32 PlainProps::UE::GetTypeHash(FSensitiveName Name)
```

AST · строки 59–59

```
59 Возвращает ::GetTypeHash(Name.ToUnstableInt())
```

<a id="sym-306811"></a>

## PlainProps::UE::FSensitiveName::FSensitiveName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 62 · prototype

```
PlainProps::UE::FSensitiveName::FSensitiveName(IntType)
```

[Разбор связанной реализации](symbols-0307.md#sym-306826)

<a id="sym-306812"></a>

## PlainProps::UE::FSensitiveName::SameIds

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 68 · function

```
bool PlainProps::UE::FSensitiveName::SameIds() const
```

AST · строки 68–68

```
68 Возвращает (Value & DifferentIdsFlag) == 0
```

<a id="sym-306813"></a>

## PlainProps::UE::FSensitiveName::GetDisplayId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 69 · function

```
FNameEntryId PlainProps::UE::FSensitiveName::GetDisplayId() const
```

Возвращает результат FNameEntryId::FromUnstableInt с аргументами Value & DisplayIdMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает FNameEntryId::FromUnstableInt(Value & DisplayIdMask)
```

<a id="sym-306814"></a>

## PlainProps::UE::FSensitiveName::GetComparisonId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 70 · function

```
FNameEntryId PlainProps::UE::FSensitiveName::GetComparisonId() const
```

AST · строки 70–70

```
70 Возвращает SameIds() ? GetDisplayId() : FName::GetComparisonIdFromDisplayId(GetDisplayId())
```

<a id="sym-306815"></a>

## PlainProps::UE::FSensitiveName::GetUnstableValue

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 71 · function

```
uint32 PlainProps::UE::FSensitiveName::GetUnstableValue() const
```

AST · строки 71–71

```
71 Возвращает Value
```

<a id="sym-306816"></a>

## PlainProps::UE::FSensitiveName::GetDisplayId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 74 · function

```
FNameEntryId PlainProps::UE::FSensitiveName::GetDisplayId() const
```

AST · строки 74–74

```
74 Возвращает DisplayId
```

<a id="sym-306817"></a>

## PlainProps::UE::FSensitiveName::GetComparisonId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 75 · function

```
FNameEntryId PlainProps::UE::FSensitiveName::GetComparisonId() const
```

AST · строки 75–75

```
75 Возвращает DisplayId
```

<a id="sym-306818"></a>

## PlainProps::UE::FSensitiveName::GetUnstableValue

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 76 · function

```
uint32 PlainProps::UE::FSensitiveName::GetUnstableValue() const
```

Возвращает результат DisplayId.ToUnstableInt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает DisplayId.ToUnstableInt()
```

<a id="sym-306819"></a>

## PlainProps::UE::FSensitiveName::GetNumber

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 80 · function

```
uint32 PlainProps::UE::FSensitiveName::GetNumber() const
```

AST · строки 80–80

```
80 Возвращает NAME_NO_NUMBER_INTERNAL
```

<a id="sym-306820"></a>

## PlainProps::UE::FSensitiveName::InitValue

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 81 · prototype

```
uint32 PlainProps::UE::FSensitiveName::InitValue(FName Name)
```

[Разбор связанной реализации](symbols-0306.md#sym-305352)

<a id="sym-306821"></a>

## PlainProps::UE::FSensitiveName::InitDisplayId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 82 · prototype

```
FNameEntryId PlainProps::UE::FSensitiveName::InitDisplayId(FName Name)
```

[Разбор связанной реализации](symbols-0307.md#sym-306829)

<a id="sym-306822"></a>

## PlainProps::UE::FSensitiveName::GetNumber

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 85 · function

```
uint32 PlainProps::UE::FSensitiveName::GetNumber() const
```

AST · строки 85–85

```
85 Возвращает Number
```

<a id="sym-306823"></a>

## PlainProps::UE::FSensitiveName::InitValue

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 86 · prototype

```
uint32 PlainProps::UE::FSensitiveName::InitValue(FName Name)
```

[Разбор связанной реализации](symbols-0306.md#sym-305352)

<a id="sym-306824"></a>

## PlainProps::UE::FSensitiveName::InitDisplayId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 87 · prototype

```
FNameEntryId PlainProps::UE::FSensitiveName::InitDisplayId(FName Name)
```

[Разбор связанной реализации](symbols-0307.md#sym-306829)

<a id="sym-306825"></a>

## PlainProps::UE::FSensitiveName::FSensitiveName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 91 · function

```
PlainProps::UE::FSensitiveName::FSensitiveName(FName Name)
```

Границы Ctags · строки 91–100

```
100 Пустое тело функции.
```

<a id="sym-306826"></a>

## PlainProps::UE::FSensitiveName::FSensitiveName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 102 · function

```
PlainProps::UE::FSensitiveName::FSensitiveName(IntType UnstableInt)
```

Границы Ctags · строки 102–111

```
111 Пустое тело функции.
```

<a id="sym-306827"></a>

## PlainProps::UE::FSensitiveName::ToUnstableInt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 113 · function

```
FSensitiveName::IntType PlainProps::UE::FSensitiveName::ToUnstableInt() const
```

AST · строки 113–120

```
115 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
116   Возвращает GetUnstableValue()
117   Ветка препроцессора — #else
118     Возвращает (uint64(Number) << 32) | GetUnstableValue()
```

<a id="sym-306828"></a>

## PlainProps::UE::FSensitiveName::InitValue

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 124 · function

```
uint32 PlainProps::UE::FSensitiveName::InitValue(FName Name)
```

AST · строки 124–127

```
126 Возвращает Name.GetDisplayIndex().ToUnstableInt() | (Name.GetDisplayIndex() != Name.GetComparisonIndex()) * DifferentIdsFlag
```

<a id="sym-306829"></a>

## PlainProps::UE::FSensitiveName::InitDisplayId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 129 · function

```
FNameEntryId PlainProps::UE::FSensitiveName::InitDisplayId(FName Name)
```

Возвращает результат Name.GetComparisonIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает Name.GetComparisonIndex()
```

<a id="sym-306830"></a>

## PlainProps::UE::FNumeralGenerator::Grow

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 142 · prototype

```
FMemberId PlainProps::UE::FNumeralGenerator::Grow(int32 Max)
```

[Разбор связанной реализации](symbols-0306.md#sym-305353)

<a id="sym-306831"></a>

## PlainProps::UE::FNumeralGenerator::FNumeralGenerator

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 145 · function

```
PlainProps::UE::FNumeralGenerator::FNumeralGenerator(TIdIndexer<FSensitiveName> & InIndexer)
```

AST · строки 145–145

```
145 Инициализирует — : Indexer(InIndexer)
145 Пустое тело функции.
```

<a id="sym-306832"></a>

## PlainProps::UE::FNumeralGenerator::Make

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 147 · function

```
FMemberId PlainProps::UE::FNumeralGenerator::Make(uint16 Numeral)
```

AST · строки 147–150

```
149 Возвращает int32(Numeral) < Cache.Num() ? Cache[Numeral] : Grow(Numeral)
```

<a id="sym-306833"></a>

## PlainProps::UE::FNumeralGenerator::MakeRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 152 · function

```
TConstArrayView<FMemberId> PlainProps::UE::FNumeralGenerator::MakeRange(uint16 Numerals)
```

AST · строки 152–156

```
154 Вызывает Make(Numerals - 1)
155 Возвращает MakeArrayView(Cache.GetData(), Numerals)
```

<a id="sym-306834"></a>

## PlainProps::UE::TArrayBinding::MakeItems

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 250 · function

```
void PlainProps::UE::TArrayBinding::MakeItems(FLoadRangeContext & Ctx) const
```

AST · строки 250–264

```
252 Объявляет — ArrayType& Array = Ctx.Request.GetRange<ArrayType>();
253 Если (std::is_default_constructible_v<T>)
255   Вызывает Array.SetNum(Ctx.Request.NumTotal())
257 Иначе
259   Вызывает Array.SetNumUninitialized(Ctx.Request.NumTotal())
260   Вызывает Ctx.Items.SetUnconstructed()
263 Вызывает Ctx.Items.Set(Array.GetData(), Ctx.Request.NumTotal())
```

<a id="sym-306835"></a>

## PlainProps::UE::TArrayBinding::ReadItems

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 266 · function

```
void PlainProps::UE::TArrayBinding::ReadItems(FSaveRangeContext & Ctx) const
```

AST · строки 266–270

```
268 Объявляет — const ArrayType& Array = Ctx.Request.GetRange<ArrayType>();
269 Вызывает Ctx.Items.SetAll(Array.GetData(), static_cast<uint64>(Array.Num()))
```

<a id="sym-306836"></a>

## PlainProps::UE::TStringBinding::SaveLeaves

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 284 · function

```
void PlainProps::UE::TStringBinding::SaveLeaves(const void * Range,FLeafRangeAllocator & Out) const
```

AST · строки 284–314

```
286 Объявляет — const TArray<CharType>& SrcArray = static_cast<const StringType*>(Range)->GetCharArray();
287 Объявляет — const CharType* Src = SrcArray.GetData();
288 Объявляет — int32 SrcLen = SrcArray.Num() - 1;
289 Если (SrcLen <= 0)
292 Иначе
292   Если (sizeof(CharType) == sizeof(char8_t))
294     Объявляет — char8_t* Utf8 = Out.AllocateRange<char8_t>(SrcLen);
295     Вызывает FMemory::Memcpy(Utf8, Src, SrcLen)
297   Иначе
299     Объявляет — int32 Utf8Len = FPlatformString::ConvertedLength<UTF8CHAR>(Src, SrcLen);
300     Объявляет — char8_t* Utf8 = Out.AllocateRange<char8_t>(Utf8Len);
301     Если (Utf8Len == SrcLen)
303       Цикл — for (int32 Idx = 0; Idx < SrcLen; ++Idx)
305         Записывает в Utf8[Idx] значение static_cast<char8_t>(Src[Idx])
308     Иначе
310       Объявляет — UTF8CHAR* Utf8End = FPlatformString::Convert(reinterpret_cast<UTF8CHAR*>(Utf8), Utf8Len, Src, SrcLen);
311       Вызывает check((char8_t*)Utf8End - Utf8 == Utf8Len)
```

<a id="sym-306837"></a>

## PlainProps::UE::TStringBinding::LoadLeaves

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 316 · function

```
void PlainProps::UE::TStringBinding::LoadLeaves(void * Range,FLeafRangeLoadView Items) const
```

AST · строки 316–353

```
318 Объявляет — TArray<CharType>& Dst = static_cast<StringType*>(Range)->GetCharArray();
319 Объявляет — TRangeView<char8_t> Utf8 = Items.As<char8_t>();
321 Объявляет — const UTF8CHAR* Src = reinterpret_cast<const UTF8CHAR*>(Utf8.begin());
322 Объявляет — int32 SrcLen = static_cast<int32>(Utf8.Num());
323 Если (SrcLen == 0)
325   Вызывает Dst.Reset()
327 Иначе
327   Если (sizeof(CharType) == sizeof(char8_t))
329     Вызывает Dst.SetNumUninitialized(SrcLen + 1)
330     Вызывает FMemory::Memcpy(Dst.GetData(), Src, SrcLen)
331     Записывает в Dst[SrcLen] значение CharType('\0')
333   Иначе
335     Объявляет — int32 DstLen = FPlatformString::ConvertedLength<CharType>(Src, SrcLen);
336     Вызывает Dst.SetNumUninitialized(DstLen + 1)
337     Если (DstLen == SrcLen)
339       Объявляет — CharType* Out = Dst.GetData();
340       Цикл — for (int32 Idx = 0; Idx < SrcLen; ++Idx)
342         Записывает в Out[Idx] значение static_cast<CharType>(Src[Idx])
344       Записывает в Out[SrcLen] значение '\0'
346     Иначе
348       Объявляет — CharType* DstEnd = FPlatformString::Convert(Dst.GetData(), DstLen, Src, SrcLen);
349       Вызывает check(DstEnd - Dst.GetData() == DstLen)
350       Записывает в *DstEnd значение '\0'
```

<a id="sym-306838"></a>

## PlainProps::UE::TStringBinding::DiffLeaves

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 355 · function

```
bool PlainProps::UE::TStringBinding::DiffLeaves(const void * RangeA,const void * RangeB) const
```

AST · строки 355–361

```
357 Объявляет — const StringType& A = *static_cast<const StringType*>(RangeA);
358 Объявляет — const StringType& B = *static_cast<const StringType*>(RangeB);
360 Возвращает Diff(A.Len(), B.Len(), GetData(A), GetData(B), sizeof(CharType))
```

<a id="sym-306839"></a>

## PlainProps::UE::TUniquePtrBinding::MakeItems

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 374 · function

```
void PlainProps::UE::TUniquePtrBinding::MakeItems(FLoadRangeContext & Ctx) const
```

AST · строки 374–398

```
376 Объявляет — TUniquePtr<T>& Ptr = Ctx.Request.GetRange<TUniquePtr<T>>();
378 Если (Ctx.Request.NumTotal() == 0)
380   Вызывает Ptr.Reset()
381   Завершает вызов без значения
384 Если (!Ptr)
386   Если (std::is_default_constructible_v<T>)
388     Вызывает Ptr.Reset(new T)
390   Иначе
392     Вызывает Ptr.Reset(reinterpret_cast<T*>(FMemory::Malloc(sizeof(T), alignof(T))))
393     Вызывает Ctx.Items.SetUnconstructed()
397 Вызывает Ctx.Items.Set(Ptr.Get(), 1)
```

<a id="sym-306840"></a>

## PlainProps::UE::TUniquePtrBinding::ReadItems

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 400 · function

```
void PlainProps::UE::TUniquePtrBinding::ReadItems(FSaveRangeContext & Ctx) const
```

AST · строки 400–404

```
402 Объявляет — const TUniquePtr<T>& Ptr = Ctx.Request.GetRange<TUniquePtr<T>>();
403 Вызывает Ctx.Items.SetAll(Ptr.Get(), Ptr ? 1 : 0)
```

<a id="sym-306841"></a>

## PlainProps::UE::TOptionalBinding::MakeItems

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 417 · function

```
void PlainProps::UE::TOptionalBinding::MakeItems(FLoadRangeContext & Ctx) const
```

AST · строки 417–442

```
419 Объявляет — TOptional<T>& Opt = Ctx.Request.GetRange<TOptional<T>>();
420 Вызывает Opt.Reset()
422 Если (Ctx.Request.NumTotal() == 0)
424   Завершает вызов без значения
427 Если (std::is_default_constructible_v<T>)
429   Вызывает Opt.Emplace()
430   Вызывает Ctx.Items.Set(reinterpret_cast<T*>(&Opt), 1)
432 Иначе
432   Если (Ctx.Request.IsFirstCall())
434     Вызывает Ctx.Items.SetUnconstructed()
435     Вызывает Ctx.Items.RequestFinalCall()
436     Вызывает Ctx.Items.Set(reinterpret_cast<T*>(&Opt), 1)
438   Иначе
440     Вызывает Opt.Emplace(reinterpret_cast<T&&>(Opt))
```

<a id="sym-306842"></a>

## PlainProps::UE::TOptionalBinding::ReadItems

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 444 · function

```
void PlainProps::UE::TOptionalBinding::ReadItems(FSaveRangeContext & Ctx) const
```

AST · строки 444–449

```
446 Объявляет — const TOptional<T>& Opt = Ctx.Request.GetRange<TOptional<T>>();
447 Вызывает check(!Opt || reinterpret_cast<const T*>(&Opt) == &Opt.GetValue())
448 Вызывает Ctx.Items.SetAll(reinterpret_cast<const T*>(Opt ? &Opt : nullptr), Opt ? 1 : 0)
```

<a id="sym-306843"></a>

## PlainProps::UE::TSetBinding::MakeItems

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 463 · function

```
void PlainProps::UE::TSetBinding::MakeItems(FLoadRangeContext & Ctx) const
```

AST · строки 463–526

```
465 Объявляет — SetType& Set = Ctx.Request.GetRange<SetType>();
466 Объявляет — SizeType Num = static_cast<SizeType>(Ctx.Request.NumTotal());
468 Объявляет — static constexpr bool bAllocate = sizeof(T) > sizeof(FLoadRangeContext::Scratch);
469 Объявляет — static constexpr uint64 MaxItems = bAllocate ? 1 : sizeof(FLoadRangeContext::Scratch) / SIZE_T(sizeof(T));
471 Если (Ctx.Request.IsFirstCall())
473   Вызывает Set.Reset()
475   Если (uint64 NumRequested = Ctx.Request.NumTotal())
477     Вызывает Set.Reserve(NumRequested)
480     Объявляет — uint64 NumTmp = FMath::Min(MaxItems, NumRequested);
481     Объявляет — void* Tmp = bAllocate ? FMemory::Malloc(sizeof(T)) : Ctx.Scratch;
482     Вызывает Ctx.Items.Set(Tmp, NumTmp, sizeof(T))
483     Если (std::is_default_constructible_v<T>)
485       Цикл — for (T* It = static_cast<T*>(Tmp), *End = It + NumTmp; It != End; ++It)
487         Операция — ::new (It) T
490     Иначе
492       Вызывает Ctx.Items.SetUnconstructed()
495     Вызывает Ctx.Items.RequestFinalCall()
498 Иначе
501   Объявляет — TArrayView<T> Tmp = Ctx.Items.Get<T>();
502   Перебор — for (T& Item : Tmp)
504     Вызывает Set.Emplace(MoveTemp(Item))
507   Если (Ctx.Request.IsFinalCall())
510     Объявляет — uint64 NumTmp = FMath::Min(MaxItems, Ctx.Request.NumTotal());
511     Перебор — for (T& Item : MakeArrayView(Tmp.GetData(), NumTmp))
513       Вызывает Item.~T()
515     Если (bAllocate)
517       Вызывает FMemory::Free(Tmp.GetData())
520   Иначе
522     Вызывает Ctx.Items.Set(Tmp.GetData(), FMath::Min(static_cast<uint64>(Tmp.Num()), Ctx.Request.NumMore()))
523     Вызывает check(Ctx.Items.Get<T>().Num())
```

<a id="sym-306844"></a>

## PlainProps::UE::TSetBinding::ReadItems

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 529 · function

```
void PlainProps::UE::TSetBinding::ReadItems(FSaveRangeContext & Ctx) const
```

AST · строки 529–541

```
531 Ветка препроцессора — #if UE_TCOMPACT_SET_ARRAY_VIEW
532   Объявляет — const TArrayView<const T> SetData = Ctx.Request.GetRange<SetType>().ArrayView();
533   Вызывает Ctx.Items.SetAll(SetData.GetData(), SetData.Num())
534   Ветка препроцессора — #else
537     Объявляет — const SetType& Set = Ctx.Request.GetRange<SetType>();
538     Объявляет — const T* SetData = Set.FindArbitraryElement();
539     Вызывает Ctx.Items.SetAll(SetData, Set.Num())
```

<a id="sym-306845"></a>

## PlainProps::UE::TSetBinding::ReadItems

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 543 · function

```
void PlainProps::UE::TSetBinding::ReadItems(FSaveRangeContext & Ctx) const
```

AST · строки 543–569

```
545 Операция — static_assert(offsetof(TSparseSetElement<T>, Value) == 0);
546 Объявляет — const TSparseArray<TSparseSetElement<T>>& Elems = Ctx.Request.GetRange<TSparseArray<TSparseSetElement<T>>>();
548 Если (Elems.IsEmpty())
550   Вызывает Ctx.Items.SetAll(nullptr, 0, sizeof(TSparseSetElement<T>))
552 Иначе
552   Если (FExistingItemSlice LastRead = Ctx.Items.Slice)
555     Объявляет — const TSparseSetElement<T>* NextElem = static_cast<const TSparseSetElement<T>*>(LastRead.Data) + LastRead.Num + /* skip known invalid */ 1;
556     Записывает в Ctx.Items.Slice значение GetContiguousSlice(Elems.PointerToIndex(NextElem), Elems)
558   Иначе
558     Если (Elems.IsCompact())
560       Вызывает Ctx.Items.SetAll(&Elems[0], Elems.Num())
562     Иначе
565       Записывает в Ctx.Items.NumTotal значение Elems.Num()
566       Записывает в Ctx.Items.Stride значение sizeof(TSparseSetElement<T>)
567       Записывает в Ctx.Items.Slice значение GetContiguousSlice(0, Elems)
```

<a id="sym-306846"></a>

## PlainProps::UE::TSetBinding::GetContiguousSlice

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 571 · function

```
FExistingItemSlice PlainProps::UE::TSetBinding::GetContiguousSlice(int32 Idx,const TSparseArray<TSparseSetElement<T>> & Elems)
```

AST · строки 571–577

```
573 Объявляет — int32 Num = 1;
574 Цикл — for (;!Elems.IsValidIndex(Idx); ++Idx)
575 Цикл — for (; Elems.IsValidIndex(Idx + Num); ++Num)
576 Возвращает { &Elems[Idx], static_cast<uint64>(Num) }
```

<a id="sym-306847"></a>

## PlainProps::UE::TPairBinding::TPairBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 590 · function

```
PlainProps::UE::TPairBinding::TPairBinding(TCustomSpecifier<Ids,2> & Spec)
```

AST · строки 590–596

```
591 Инициализирует — : MemberIds{Ids::IndexMember("Key"), Ids::IndexMember("Value")} , Key(Spec, { MemberIds[0] }) , Value(Spec, { MemberIds[1] })
595 Вызывает Spec.SetMembers(Key.SpecMember(), Value.SpecMember())
```

<a id="sym-306848"></a>

## PlainProps::UE::TPairBinding::Save

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 598 · function

```
void PlainProps::UE::TPairBinding::Save(FMemberBuilder & Dst,const TPair<K,V> & Src,const Type * Default,const FSaveContext & Ctx) const
```

AST · строки 598–602

```
600 Вызывает Dst.Add(MemberIds[0], Key.SaveMember(Src.Key, Ctx))
601 Вызывает Dst.Add(MemberIds[1], Value.SaveMember(Src.Value, Ctx))
```

<a id="sym-306849"></a>

## PlainProps::UE::TPairBinding::Load

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 604 · function

```
void PlainProps::UE::TPairBinding::Load(TPair<K,V> & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 604–618

```
606 Объявляет — FMemberLoader Members(Src);
607 Вызывает check(Members.PeekName() == MemberIds[0])
608 Если (Method == ECustomLoadMethod::Construct)
610   Вызывает Key.ConstructAndLoadMember(/* out */ &Dst.Key, /* in-out */ Members)
611   Вызывает Value.ConstructAndLoadMember(/* out */ &Dst.Value, /* in-out */ Members)
613 Иначе
615   Вызывает Key.LoadMember(/* out */ Dst.Key, /* in-out */ Members)
616   Вызывает Value.LoadMember(/* out */ Dst.Value, /* in-out */ Members)
```

<a id="sym-306850"></a>

## PlainProps::UE::TPairBinding::Diff

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 621 · function

```
bool PlainProps::UE::TPairBinding::Diff(const TPair<K,V> & A,const TPair<K,V> & B,ContextType & Ctx) const
```

AST · строки 621–625

```
623 Возвращает Key.DiffMember(A.Key, B.Key, MemberIds[0], Ctx) || Value.DiffMember(A.Value, B.Value, MemberIds[1], Ctx)
```

<a id="sym-306851"></a>

## PlainProps::UE::TAuxEnumAsByteBinding::TAuxEnumAsByteBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 654 · function

```
PlainProps::UE::TAuxEnumAsByteBinding::TAuxEnumAsByteBinding(TCustomSpecifier<Ids,1> & Spec)
```

AST · строки 654–659

```
655 Инициализирует — : MemberIds{Ids::IndexMember("Value")} , EnumId(GetEnumId<Ids, E>())
658 Записывает в Spec.Members[0] значение Specify<E>(EnumId)
```

<a id="sym-306852"></a>

## PlainProps::UE::TAuxEnumAsByteBinding::Save

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 661 · function

```
void PlainProps::UE::TAuxEnumAsByteBinding::Save(FMemberBuilder & Dst,const TEnumAsByte<E> & Src,const TEnumAsByte<E> * Default,const FSaveContext & Ctx) const
```

AST · строки 661–664

```
663 Вызывает Dst.AddEnum(MemberIds[0], EnumId, Src.GetValue())
```

<a id="sym-306853"></a>

## PlainProps::UE::TAuxEnumAsByteBinding::Load

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 666 · function

```
void PlainProps::UE::TAuxEnumAsByteBinding::Load(TEnumAsByte<E> & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 666–670

```
668 Объявляет — FMemberLoader Members(Src);
669 Записывает в Dst значение Members.GrabLeaf().As<E>()
```

<a id="sym-306854"></a>

## PlainProps::UE::TAuxEnumAsByteBinding::Diff

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 672 · function

```
bool PlainProps::UE::TAuxEnumAsByteBinding::Diff(TEnumAsByte<E> A,TEnumAsByte<E> B,const FBindContext & Ctx)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 672–672

```
672 Возвращает A != B
```

<a id="sym-306855"></a>

## PlainProps::UE::FTransformBinding::FTransformBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 690 · function

```
PlainProps::UE::FTransformBinding::FTransformBinding(TCustomSpecifier<Ids,3> & Spec)
```

AST · строки 690–696

```
691 Инициализирует — : MemberIds{Ids::IndexMember("Translate"), Ids::IndexMember("Rotate"), Ids::IndexMember("Scale")} , VectorId(GetStructBindId<Ids, FVector>()) , QuatId(GetStructBindId<Ids, FQuat>())
695 Вызывает Spec.SetMembers(VectorId, QuatId, VectorId)
```

<a id="sym-306856"></a>

## PlainProps::UE::FTransformBinding::Save

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 698 · prototype

```
void PlainProps::UE::FTransformBinding::Save(FMemberBuilder & Dst,const FTransform & Src,const FTransform * Default,const FSaveContext & Context) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305354)

<a id="sym-306857"></a>

## PlainProps::UE::FTransformBinding::Load

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 699 · prototype

```
void PlainProps::UE::FTransformBinding::Load(FTransform & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305358)

<a id="sym-306858"></a>

## PlainProps::UE::FTransformBinding::Diff

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 700 · prototype

```
bool PlainProps::UE::FTransformBinding::Diff(const FTransform & A,const FTransform & B,FDiffContext & Ctx) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305356)

<a id="sym-306859"></a>

## PlainProps::UE::FTransformBinding::Diff

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 701 · function

```
bool PlainProps::UE::FTransformBinding::Diff(const FTransform & A,const FTransform & B,const FBindContext &)
```

AST · строки 701–701

```
701 Возвращает !A.Equals(B, 0.0)
```

<a id="sym-306860"></a>

## PlainProps::UE::FGuidBinding::FGuidBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 712 · function

```
PlainProps::UE::FGuidBinding::FGuidBinding(TCustomSpecifier<Ids,4> & Spec)
```

AST · строки 712–716

```
713 Инициализирует — : MemberIds{Ids::IndexMember("A"), Ids::IndexMember("B"), Ids::IndexMember("C"), Ids::IndexMember("D")}
715 Вызывает Spec.FillMembers(SpecHex32)
```

<a id="sym-306861"></a>

## PlainProps::UE::FGuidBinding::Save

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 718 · prototype

```
void PlainProps::UE::FGuidBinding::Save(FMemberBuilder & Dst,const FGuid & Src,const FGuid * Default,const FSaveContext &) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305359)

<a id="sym-306862"></a>

## PlainProps::UE::FGuidBinding::Plan

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 719 · function

```
void PlainProps::UE::FGuidBinding::Plan(FMemcpyLoadPlan & Out)
```

AST · строки 719–719

```
719 Записывает в Out.Size значение sizeof(Type)
```

<a id="sym-306863"></a>

## PlainProps::UE::FGuidBinding::Diff

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 720 · function

```
bool PlainProps::UE::FGuidBinding::Diff(FGuid A,FGuid B,const FBindContext &)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 720–720

```
720 Возвращает A != B
```

<a id="sym-306864"></a>

## PlainProps::UE::FColorBinding::FColorBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 731 · function

```
PlainProps::UE::FColorBinding::FColorBinding(TCustomSpecifier<Ids,4> & Spec)
```

AST · строки 731–735

```
732 Инициализирует — : MemberIds{Ids::IndexMember("B"), Ids::IndexMember("G"), Ids::IndexMember("R"), Ids::IndexMember("A")}
734 Вызывает Spec.FillMembers(Specify<decltype(FColor::R)>())
```

<a id="sym-306865"></a>

## PlainProps::UE::FColorBinding::Save

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 737 · prototype

```
void PlainProps::UE::FColorBinding::Save(FMemberBuilder & Dst,const FColor & Src,const FColor * Default,const FSaveContext &) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305360)

<a id="sym-306866"></a>

## PlainProps::UE::FColorBinding::Plan

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 738 · function

```
void PlainProps::UE::FColorBinding::Plan(FMemcpyLoadPlan & Out)
```

AST · строки 738–738

```
738 Записывает в Out.Size значение sizeof(Type)
```

<a id="sym-306867"></a>

## PlainProps::UE::FColorBinding::Diff

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 739 · function

```
bool PlainProps::UE::FColorBinding::Diff(FColor A,FColor B,const FBindContext &)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 739–739

```
739 Возвращает A != B
```

<a id="sym-306868"></a>

## PlainProps::UE::FLinearColorBinding::FLinearColorBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 750 · function

```
PlainProps::UE::FLinearColorBinding::FLinearColorBinding(TCustomSpecifier<Ids,4> & Spec)
```

AST · строки 750–754

```
751 Инициализирует — : MemberIds{Ids::IndexMember("R"), Ids::IndexMember("G"), Ids::IndexMember("B"), Ids::IndexMember("A")}
753 Вызывает Spec.FillMembers(Specify<decltype(FLinearColor::R)>())
```

<a id="sym-306869"></a>

## PlainProps::UE::FLinearColorBinding::Save

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 756 · prototype

```
void PlainProps::UE::FLinearColorBinding::Save(FMemberBuilder & Dst,const FLinearColor & Src,const FLinearColor * Default,const FSaveContext &) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305361)

<a id="sym-306870"></a>

## PlainProps::UE::FLinearColorBinding::Plan

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 757 · function

```
void PlainProps::UE::FLinearColorBinding::Plan(FMemcpyLoadPlan & Out)
```

AST · строки 757–757

```
757 Записывает в Out.Size значение sizeof(Type)
```

<a id="sym-306871"></a>

## PlainProps::UE::FLinearColorBinding::Diff

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 758 · function

```
bool PlainProps::UE::FLinearColorBinding::Diff(FLinearColor A,FLinearColor B,const FBindContext &)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 758–758

```
758 Возвращает A != B
```

<a id="sym-306872"></a>

## PlainProps::UE::FBaseDeltaBinding::DelId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 767 · function

```
FMemberId PlainProps::UE::FBaseDeltaBinding::DelId() const
```

AST · строки 767–767

```
767 Возвращает MemberIds[(uint32)EOp::Del]
```

<a id="sym-306873"></a>

## PlainProps::UE::FBaseDeltaBinding::AddId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 768 · function

```
FMemberId PlainProps::UE::FBaseDeltaBinding::AddId() const
```

AST · строки 768–768

```
768 Возвращает MemberIds[(uint32)EOp::Add]
```

<a id="sym-306874"></a>

## PlainProps::UE::FBaseDeltaBinding::FBaseDeltaBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 771 · function

```
PlainProps::UE::FBaseDeltaBinding::FBaseDeltaBinding(TInit<Ids>)
```

AST · строки 771–773

```
772 Инициализирует — : MemberIds{Ids::IndexMember("Del"), Ids::IndexMember("Add")}
773 Пустое тело функции.
```

<a id="sym-306875"></a>

## PlainProps::UE::FBaseDeltaBinding::Cache

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 776 · function

```
FBaseDeltaBinding PlainProps::UE::FBaseDeltaBinding::Cache()
```

AST · строки 776–780

```
778 Объявляет — static FBaseDeltaBinding Out(TInit<Ids>{});
779 Возвращает Out
```

<a id="sym-306876"></a>

## PlainProps::UE::TBaseDeltaBinding::TBaseDeltaBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 794 · function

```
PlainProps::UE::TBaseDeltaBinding::TBaseDeltaBinding(TCustomInit<Ids> & Init)
```

AST · строки 794–797

```
795 Инициализирует — : FBaseDeltaBinding(FBaseDeltaBinding::Cache<Ids>()) , Elems(Init, bIsSet ? MakeArrayView(MemberIds) : MakeArrayView({AddId()}))
797 Пустое тело функции.
```

<a id="sym-306877"></a>

## PlainProps::UE::TBaseDeltaBinding::Get

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 800 · function

```
const KeyOrElemType & PlainProps::UE::TBaseDeltaBinding::Get(const ElemType & Elem)
```

Границы Ctags · строки 800–810

```
802 Если (std::is_same_v<KeyOrElemType, ElemType>)
804   Возвращает Elem
806 Иначе
808   Возвращает Elem.Key
```

<a id="sym-306878"></a>

## PlainProps::UE::TBaseDeltaBinding::SaveDelta

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 813 · function

```
void PlainProps::UE::TBaseDeltaBinding::SaveDelta(FMemberBuilder & Dst,const SetType & Src,const SetType * Default,const FSaveContext & Ctx,const TMemberSerializer<KeyType> & Keys) const
```

AST · строки 813–848

```
815 Если (Src.IsEmpty())
817   Если (Default && !Default->IsEmpty())
819     Вызывает Dst.AddRange(DelId(), SaveAll<KeyType>(*Default, Keys, Ctx))
822 Иначе
822   Если (Default && !Default->IsEmpty())
824     Объявляет — TBitArray<> DelSubset(false, Default->GetMaxIndex());
825     Цикл — for (auto It = Default->CreateConstIterator(); It; ++It)
827       Записывает в DelSubset[It.GetId().AsInteger()] значение !Src.Contains(Get<KeyType>(*It))
829     Если (DelSubset.Find(true) != INDEX_NONE)
831       Вызывает Dst.AddRange(DelId(), SaveSome<KeyType>(*Default, DelSubset, Keys, Ctx))
834     Объявляет — TBitArray<> AddSubset(false, Src.GetMaxIndex());
835     Цикл — for (auto It = Src.CreateConstIterator(); It; ++It)
837       Записывает в AddSubset[It.GetId().AsInteger()] значение !ContainsValue(*Default, *It)
839     Если (AddSubset.Find(true) != INDEX_NONE)
841       Вызывает Dst.AddRange(AddId(), SaveSome<ElemType>(Src, AddSubset, Elems, Ctx))
844   Иначе
846     Вызывает Dst.AddRange(AddId(), SaveAll<ElemType>(Src, Elems, Ctx))
```

<a id="sym-306879"></a>

## PlainProps::UE::TBaseDeltaBinding::SaveAll

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 851 · function

```
FTypedRange PlainProps::UE::TBaseDeltaBinding::SaveAll(const SetType & Set,const TMemberSerializer<ItemType> & Schema,const FSaveContext & Ctx) const
```

AST · строки 851–861

```
853 Вызывает check(!Set.IsEmpty())
855 Объявляет — TRangeSaver<ItemType> Items(Ctx, static_cast<uint64>(Set.Num()), Schema);
856 Перебор — for (const ElemType& Elem : Set)
858   Вызывает Items.AddItem(Get<ItemType>(Elem))
860 Возвращает Items.Finalize(MaxSize)
```

<a id="sym-306880"></a>

## PlainProps::UE::TBaseDeltaBinding::SaveSome

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 864 · function

```
FTypedRange PlainProps::UE::TBaseDeltaBinding::SaveSome(const SetType & Set,const TBitArray<> & Subset,const TMemberSerializer<ItemType> & Schema,const FSaveContext & Ctx) const
```

AST · строки 864–876

```
866 Объявляет — TRangeSaver<ItemType> Items(Ctx, Subset.CountSetBits(), Schema);
867 Цикл — for (int32 Idx = 0, Max = Set.GetMaxIndex(); Idx < Max; ++Idx)
869   Если (Subset[Idx])
871     Объявляет — const ElemType& Elem = Set.Get(FSetElementId::FromInteger(Idx));
872     Вызывает Items.AddItem(Get<ItemType>(Elem))
875 Возвращает Items.Finalize(MaxSize)
```

<a id="sym-306881"></a>

## PlainProps::UE::TBaseDeltaBinding::LoadDelta

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 878 · function

```
void PlainProps::UE::TBaseDeltaBinding::LoadDelta(Type & Dst,FStructLoadView Src,ECustomLoadMethod Method,const TMemberSerializer<KeyType> & Keys) const
```

AST · строки 878–899

```
880 Объявляет — FMemberLoader Members(Src);
882 Если (Method == ECustomLoadMethod::Construct)
884   Операция — ::new (&Dst) SetType
887 Цикл с условием — while (Members.HasMore())
889   Если (Members.PeekNameUnchecked() == AddId())
891     Вызывает ApplyItems<EOp::Add, ElemType>(Dst, Members.GrabRange(), Elems)
892     Вызывает check(!Members.HasMore())
893     Выходит из ближайшего цикла или switch — break;
896   Вызывает check(Members.PeekNameUnchecked() == DelId())
897   Вызывает ApplyItems<EOp::Del, KeyType>(Dst, Members.GrabRange(), Keys)
```

<a id="sym-306882"></a>

## PlainProps::UE::TBaseDeltaBinding::ApplyItems

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 902 · function

```
void PlainProps::UE::TBaseDeltaBinding::ApplyItems(SetType & Out,FRangeLoadView Items,const TMemberSerializer<T> & Schema) const
```

AST · строки 902–923

```
904 Вызывает check(!Items.IsEmpty())
906 Если (Op == EOp::Add && !LeafType<T>)
908   Вызывает Out.Reserve(static_cast<int32>(Items.Num()))
911 Если (LeafType<T>)
913   Вызывает ApplyLeaves<Op, T>(Out, Items.AsLeaves())
915 Иначе
915   Если (TMemberSerializer<T>::Kind == EMemberKind::Struct)
917     Вызывает ApplyStructs<Op, T>(Out, Items.AsStructs())
919   Иначе
921     Вызывает ApplyRanges<Op, T>(Out, Items.AsRanges(), Schema)
```

<a id="sym-306883"></a>

## PlainProps::UE::TBaseDeltaBinding::ApplyLeaves

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 926 · function

```
void PlainProps::UE::TBaseDeltaBinding::ApplyLeaves(SetType & Out,FLeafRangeLoadView Items) const
```

AST · строки 926–929

```
928 Вызывает Out.Append(MakeArrayView(Items.As<T>()))
```

<a id="sym-306884"></a>

## PlainProps::UE::TBaseDeltaBinding::ApplyLeaves

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 932 · function

```
void PlainProps::UE::TBaseDeltaBinding::ApplyLeaves(SetType & Out,FLeafRangeLoadView Items) const
```

AST · строки 932–938

```
934 Перебор — for (T Item : Items.As<T>())
936   Вызывает ApplyItem<Op>(Out, Item)
```

<a id="sym-306885"></a>

## PlainProps::UE::TBaseDeltaBinding::ApplyRanges

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 941 · function

```
void PlainProps::UE::TBaseDeltaBinding::ApplyRanges(SetType & Out,FNestedRangeLoadView Items,const TMemberSerializer<T> & Schema) const
```

AST с фрагментами · строки 941–952

```
943 Операция — static_assert(std::is_default_constructible_v<T>, TEXT("Ranges must be default-constructible"));
945 Объявляет — TConstArrayView<FRangeBinding> Bindings(Schema.Bindings, Schema.NumRanges);
946 Перебор — for (FRangeLoadView Item : Items)
948   Объявляет — T Tmp;
949   Вызывает LoadRange(&Tmp, Item, Bindings)
950   Вызывает ApplyItem<Op>(Out, MoveTemp(Tmp))
```

<a id="sym-306886"></a>

## PlainProps::UE::TBaseDeltaBinding::ApplyStructs

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 955 · function

```
void PlainProps::UE::TBaseDeltaBinding::ApplyStructs(SetType & Out,FStructRangeLoadView Items) const
```

AST · строки 955–975

```
957 Перебор — for (FStructLoadView Item : Items)
959   Если (std::is_default_constructible_v<T>)
961     Объявляет — T Tmp;
962     Вызывает LoadStruct(&Tmp, Item)
963     Вызывает ApplyItem<Op>(Out, MoveTemp(Tmp))
965   Иначе
967     Операция — static_assert(sizeof(T) <= 128, "Switch to e.g. TArray<uint8, TInlineAllocator<32>> + SetNumInitialized(sizeof(T) + over-alignment) + AlignPtr(GetData(), alignof(T))");
968     Объявляет — alignas(T) uint8 Buffer[sizeof(T)];
969     Вызывает ConstructAndLoadStruct(Buffer, Item)
970     Объявляет — T& Tmp = *reinterpret_cast<T*>(Buffer);
971     Вызывает ApplyItem<Op>(Out, MoveTemp(Tmp))
972     Вызывает Tmp.~T()
```

<a id="sym-306887"></a>

## PlainProps::UE::TBaseDeltaBinding::ApplyItem

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 978 · function

```
void PlainProps::UE::TBaseDeltaBinding::ApplyItem(SetType & Out,T && Item) const
```

AST · строки 978–988

```
980 Если (Op == EOp::Add)
982   Вызывает Out.Add(MoveTemp(Item))
984 Иначе
986   Вызывает Out.Remove(Item)
```

<a id="sym-306888"></a>

## PlainProps::UE::TBaseDeltaBinding::ContainsValue

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 990 · function

```
bool PlainProps::UE::TBaseDeltaBinding::ContainsValue(const Type & Set,const ElemType & Elem)
```

AST · строки 990–1001

```
992 Если (bIsSet)
994   Возвращает Set.Contains(Elem)
996 Иначе
998   Объявляет — const auto* Value = Set.Find(Elem.Key);
999   Возвращает Value && *Value == Elem.Value
```

<a id="sym-306889"></a>

## PlainProps::UE::TBaseDeltaBinding::Diff

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 1003 · function

```
bool PlainProps::UE::TBaseDeltaBinding::Diff(const Type & As,const Type & Bs,const FBindContext &)
```

AST · строки 1003–1019

```
1005 Если (As.Num() != Bs.Num())
1007   Возвращает true
1010 Перебор — for (const ElemType& A : As)
1012   Если (!ContainsValue(Bs, A))
1014     Возвращает true
1018 Возвращает false
```

<a id="sym-306890"></a>

## PlainProps::UE::TSetDeltaBinding::TSetDeltaBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 1037 · function

```
PlainProps::UE::TSetDeltaBinding::TSetDeltaBinding(TCustomSpecifier<Ids,2> & Spec)
```

AST · строки 1037–1041

```
1038 Инициализирует — : Super(Spec)
1040 Вызывает Spec.FillMembers(FMemberSpec(Super::MaxSize, Super::Elems.SpecMember()))
```

<a id="sym-306891"></a>

## PlainProps::UE::TSetDeltaBinding::Save

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 1043 · function

```
void PlainProps::UE::TSetDeltaBinding::Save(FMemberBuilder & Dst,const SetType & Src,const SetType * Default,const FSaveContext & Ctx) const
```

Передаёт управление Super::SaveDelta с аргументами Dst, Src, Default, Ctx, /* Keys */ Super::Elems. Сам вызов записан как отдельная инструкция.

AST · строки 1043–1046

```
1045 Вызывает Super::SaveDelta(Dst, Src, Default, Ctx, /* Keys */ Super::Elems)
```

<a id="sym-306892"></a>

## PlainProps::UE::TSetDeltaBinding::Load

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 1048 · function

```
void PlainProps::UE::TSetDeltaBinding::Load(SetType & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Передаёт управление Super::LoadDelta с аргументами Dst, Src, Method, /* Keys */ Super::Elems. Сам вызов записан как отдельная инструкция.

AST · строки 1048–1051

```
1050 Вызывает Super::LoadDelta(Dst, Src, Method, /* Keys */ Super::Elems)
```

<a id="sym-306893"></a>

## PlainProps::UE::TMapDeltaBinding::TMapDeltaBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 1071 · function

```
PlainProps::UE::TMapDeltaBinding::TMapDeltaBinding(TCustomSpecifier<Ids,2> & Spec)
```

AST · строки 1071–1077

```
1072 Инициализирует — : Super(Spec) , Keys(Spec, {FBaseDeltaBinding::DelId()})
1075 Записывает в Spec.Members[0] значение FMemberSpec(Super::MaxSize, Keys.SpecMember())
1076 Записывает в Spec.Members[1] значение FMemberSpec(Super::MaxSize, Super::Elems.SpecMember())
```

<a id="sym-306894"></a>

## PlainProps::UE::TMapDeltaBinding::Save

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 1079 · function

```
void PlainProps::UE::TMapDeltaBinding::Save(FMemberBuilder & Dst,const MapType & Src,const MapType * Default,const FSaveContext & Ctx) const
```

Передаёт управление Super::SaveDelta с аргументами Dst, Src, Default, Ctx, Keys. Сам вызов записан как отдельная инструкция.

AST · строки 1079–1082

```
1081 Вызывает Super::SaveDelta(Dst, Src, Default, Ctx, Keys)
```

<a id="sym-306895"></a>

## PlainProps::UE::TMapDeltaBinding::Load

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 1084 · function

```
void PlainProps::UE::TMapDeltaBinding::Load(MapType & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Передаёт управление Super::LoadDelta с аргументами Dst, Src, Method, Keys. Сам вызов записан как отдельная инструкция.

AST · строки 1084–1087

```
1086 Вызывает Super::LoadDelta(Dst, Src, Method, Keys)
```

<a id="sym-306896"></a>

## PlainProps::UE::TVariantMemberSerializer::SaveMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 1096 · function

```
FTypedValue PlainProps::UE::TVariantMemberSerializer::SaveMember(const Type & Src,const TSerializers & Serializers,const FSaveContext & Ctx)
```

AST · строки 1096–1099

```
1098 Возвращает std::get<TMemberSerializer<T>>(Serializers).SaveMember(Src.template Get<T>(), Ctx)
```

<a id="sym-306897"></a>

## PlainProps::UE::TVariantMemberSerializer::LoadMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 1101 · function

```
void PlainProps::UE::TVariantMemberSerializer::LoadMember(Type & Dst,const TSerializers & Serializers,FMemberLoader & Members)
```

AST · строки 1101–1105

```
1103 Операция — new (&Dst) Type(::UE::Core::Private::TUninitializedType<T>())
1104 Вызывает std::get<TMemberSerializer<T>>(Serializers).ConstructAndLoadMember(&Dst.template Get<T>(), Members)
```

<a id="sym-306898"></a>

## PlainProps::UE::TVariantMemberSerializer::DiffMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 1108 · function

```
bool PlainProps::UE::TVariantMemberSerializer::DiffMember(const Type & A,const Type & B,const TSerializers & Serializers,FMemberId MemberId,ContextType & Ctx)
```

AST · строки 1108–1112

```
1110 Вызывает check(A.GetIndex() == B.GetIndex())
1111 Возвращает std::get<TMemberSerializer<T>>(Serializers).DiffMember(A.template Get<T>(), B.template Get<T>(), MemberId, Ctx)
```

<a id="sym-306899"></a>

## PlainProps::UE::TVariantBinding::TVariantBinding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 1143 · function

```
PlainProps::UE::TVariantBinding::TVariantBinding(TCustomSpecifier<Ids,N> & Spec)
```

AST · строки 1143–1148

```
1144 Инициализирует — : MemberIds{Ids::IndexNumeral(::UE::Core::Private::TParameterPackTypeIndex<Ts, Ts...>::Value)...} , Serializers{{Spec, MakeArrayView({MemberIds[::UE::Core::Private::TParameterPackTypeIndex<Ts, Ts...>::Value]})}...}
1147 Вызывает Spec.SetMembers(std::get<TMemberSerializer<Ts>>(Serializers).SpecMember()...)
```

<a id="sym-306900"></a>

## PlainProps::UE::TVariantBinding::Save

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 1150 · function

```
void PlainProps::UE::TVariantBinding::Save(FMemberBuilder & Dst,const Type & Src,const Type * Default,const FSaveContext & Ctx) const
```

AST · строки 1150–1156

```
1152 Объявляет — uint8 MemberIdx = IntCastChecked<uint8>(Src.GetIndex());
1153 Вызывает check(MemberIdx < UE_ARRAY_COUNT(Functions))
1154 Объявляет — FTypedValue Value = Functions[MemberIdx].SaveMember(Src, Serializers, Ctx);
1155 Вызывает Dst.Add(MemberIds[MemberIdx], Value)
```

<a id="sym-306901"></a>

## PlainProps::UE::TVariantBinding::Load

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 1158 · function

```
void PlainProps::UE::TVariantBinding::Load(Type & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 1158–1170

```
1160 Объявляет — FMemberLoader Members(Src);
1161 Объявляет — const FMemberId* DeclaredName = Algo::Find(MemberIds, Members.PeekName());
1162 Вызывает check(DeclaredName)
1163 Объявляет — uint8 MemberIdx = IntCastChecked<uint8>(DeclaredName - &MemberIds[0]);
1164 Вызывает check(MemberIdx < UE_ARRAY_COUNT(Functions))
1165 Если (Method == ECustomLoadMethod::Assign)
1167   Вызывает Dst.~Type()
1169 Вызывает Functions[MemberIdx].LoadMember(Dst, Serializers, Members)
```

<a id="sym-306902"></a>

## PlainProps::UE::TVariantBinding::Diff

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 1172 · function

```
bool PlainProps::UE::TVariantBinding::Diff(const Type & A,const Type & B,const FBindContext & Ctx) const
```

AST · строки 1172–1181

```
1174 Объявляет — uint8 MemberIdx = IntCastChecked<uint8>(A.GetIndex());
1175 Вызывает check(MemberIdx < UE_ARRAY_COUNT(Functions))
1176 Если (MemberIdx != B.GetIndex())
1178   Возвращает true
1180 Возвращает Functions[MemberIdx].DiffMember(A, B, Serializers, MemberIds[MemberIdx], Ctx)
```

<a id="sym-306903"></a>

## PlainProps::UE::TVariantBinding::Diff

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 1183 · function

```
bool PlainProps::UE::TVariantBinding::Diff(const Type & A,const Type & B,FDiffContext & Ctx) const
```

AST · строки 1183–1192

```
1185 Объявляет — uint8 MemberIdx = IntCastChecked<uint8>(A.GetIndex());
1186 Вызывает check(MemberIdx < UE_ARRAY_COUNT(Functions))
1187 Если (MemberIdx != B.GetIndex())
1189   Возвращает true
1191 Возвращает Functions[MemberIdx].DiffAndTrackMember(A, B, Serializers, MemberIds[MemberIdx], Ctx)
```

<a id="sym-306904"></a>

## PlainProps::UE::DeclarePixelFormat

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 1195 · prototype

```
FEnumId PlainProps::UE::DeclarePixelFormat()
```

Реализация для этой записи пока не установлена.

<a id="sym-306905"></a>

## PlainProps::AppendString

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUeCoreBindings.h, строка 1281 · prototype

```
void PlainProps::AppendString(FUtf8StringBuilderBase & Out,const UE::FSensitiveName & Name)
```

[Разбор связанной реализации](symbols-0306.md#sym-305362)

<a id="sym-306906"></a>

## PlainProps::Upgrade::FParameter::operator ~

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 96 · function

```
FParameter PlainProps::Upgrade::FParameter::operator ~()
```

AST · строки 96–96

```
96 Возвращает {Name, NameLen, NumRanges, true, InnermostType, InnermostHandle }
```

<a id="sym-306907"></a>

## PlainProps::Upgrade::FParameter::Range

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 97 · function

```
FParameter PlainProps::Upgrade::FParameter::Range(uint8 Num=1)
```

AST · строки 97–97

```
97 Возвращает {Name, NameLen, static_cast<uint8>(NumRanges + Num), bOptional, InnermostType, InnermostHandle }
```

<a id="sym-306908"></a>

## PlainProps::Upgrade::MakeParam

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 101 · function

```
FParameter PlainProps::Upgrade::MakeParam(const char * Name,std::size_t Len)
```

AST · строки 101–104

```
103 Возвращает { Name, static_cast<uint32>(Len), 0, false, ReflectInnermost<T>, {} }
```

<a id="sym-306909"></a>

## PlainProps::Upgrade::IllegalItem

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 113 · function

```
FInnermostType PlainProps::Upgrade::IllegalItem()
```

AST · строки 113–117

```
115 Операция — static_assert(!sizeof(T), "Illegal item type");
116 Возвращает InnermostStaticStruct
```

<a id="sym-306910"></a>

## PlainProps::Upgrade::operator ""_Bool

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 137 · function

```
FParameter PlainProps::Upgrade::operator ""_Bool(const char * Name,std::size_t Len)
```

AST · строки 137–137

```
137 Возвращает MakeParam<bool>(Name, Len)
```

<a id="sym-306911"></a>

## PlainProps::Upgrade::operator ""_B1

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 138 · function

```
FParameter PlainProps::Upgrade::operator ""_B1(const char * Name,std::size_t Len)
```

AST · строки 138–138

```
138 Возвращает MakeParam<bool>(Name, Len)
```

<a id="sym-306912"></a>

## PlainProps::Upgrade::operator ""_S8

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 139 · function

```
FParameter PlainProps::Upgrade::operator ""_S8(const char * Name,std::size_t Len)
```

AST · строки 139–139

```
139 Возвращает MakeParam<int8>(Name, Len)
```

<a id="sym-306913"></a>

## PlainProps::Upgrade::operator ""_U8

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 140 · function

```
FParameter PlainProps::Upgrade::operator ""_U8(const char * Name,std::size_t Len)
```

AST · строки 140–140

```
140 Возвращает MakeParam<uint8>(Name, Len)
```

<a id="sym-306914"></a>

## PlainProps::Upgrade::operator ""_S16

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 141 · function

```
FParameter PlainProps::Upgrade::operator ""_S16(const char * Name,std::size_t Len)
```

AST · строки 141–141

```
141 Возвращает MakeParam<int16>(Name, Len)
```

<a id="sym-306915"></a>

## PlainProps::Upgrade::operator ""_U16

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 142 · function

```
FParameter PlainProps::Upgrade::operator ""_U16(const char * Name,std::size_t Len)
```

AST · строки 142–142

```
142 Возвращает MakeParam<uint16>(Name, Len)
```

<a id="sym-306916"></a>

## PlainProps::Upgrade::operator ""_S32

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 143 · function

```
FParameter PlainProps::Upgrade::operator ""_S32(const char * Name,std::size_t Len)
```

AST · строки 143–143

```
143 Возвращает MakeParam<int32>(Name, Len)
```

<a id="sym-306917"></a>

## PlainProps::Upgrade::operator ""_U32

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 144 · function

```
FParameter PlainProps::Upgrade::operator ""_U32(const char * Name,std::size_t Len)
```

AST · строки 144–144

```
144 Возвращает MakeParam<uint32>(Name, Len)
```

<a id="sym-306918"></a>

## PlainProps::Upgrade::operator ""_U64

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 145 · function

```
FParameter PlainProps::Upgrade::operator ""_U64(const char * Name,std::size_t Len)
```

AST · строки 145–145

```
145 Возвращает MakeParam<uint64>(Name, Len)
```

<a id="sym-306919"></a>

## PlainProps::Upgrade::operator ""_F32

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 146 · function

```
FParameter PlainProps::Upgrade::operator ""_F32(const char * Name,std::size_t Len)
```

AST · строки 146–146

```
146 Возвращает MakeParam<float>(Name, Len)
```

<a id="sym-306920"></a>

## PlainProps::Upgrade::operator ""_F64

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 147 · function

```
FParameter PlainProps::Upgrade::operator ""_F64(const char * Name,std::size_t Len)
```

AST · строки 147–147

```
147 Возвращает MakeParam<double>(Name, Len)
```

<a id="sym-306921"></a>

## PlainProps::Upgrade::operator ""_Char

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 148 · function

```
FParameter PlainProps::Upgrade::operator ""_Char(const char * Name,std::size_t Len)
```

AST · строки 148–148

```
148 Возвращает MakeParam<char8_t>(Name, Len)
```

<a id="sym-306922"></a>

## PlainProps::Upgrade::operator ""_C8

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 149 · function

```
FParameter PlainProps::Upgrade::operator ""_C8(const char * Name,std::size_t Len)
```

AST · строки 149–149

```
149 Возвращает MakeParam<char8_t>(Name, Len)
```

<a id="sym-306923"></a>

## PlainProps::Upgrade::operator ""_C16

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 150 · function

```
FParameter PlainProps::Upgrade::operator ""_C16(const char * Name,std::size_t Len)
```

AST · строки 150–150

```
150 Возвращает MakeParam<char16_t>(Name, Len)
```

<a id="sym-306924"></a>

## PlainProps::Upgrade::operator ""_C32

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 151 · function

```
FParameter PlainProps::Upgrade::operator ""_C32(const char * Name,std::size_t Len)
```

AST · строки 151–151

```
151 Возвращает MakeParam<char32_t>(Name, Len)
```

<a id="sym-306925"></a>

## PlainProps::Upgrade::operator ""_Bools

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 152 · function

```
FParameter PlainProps::Upgrade::operator ""_Bools(const char * Name,std::size_t Len)
```

AST · строки 152–152

```
152 Возвращает MakeParam<bool>(Name, Len).Range()
```

<a id="sym-306926"></a>

## PlainProps::Upgrade::operator ""_B1s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 153 · function

```
FParameter PlainProps::Upgrade::operator ""_B1s(const char * Name,std::size_t Len)
```

AST · строки 153–153

```
153 Возвращает MakeParam<bool>(Name, Len).Range()
```

<a id="sym-306927"></a>

## PlainProps::Upgrade::operator ""_S8s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 154 · function

```
FParameter PlainProps::Upgrade::operator ""_S8s(const char * Name,std::size_t Len)
```

AST · строки 154–154

```
154 Возвращает MakeParam<int8>(Name, Len).Range()
```

<a id="sym-306928"></a>

## PlainProps::Upgrade::operator ""_U8s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 155 · function

```
FParameter PlainProps::Upgrade::operator ""_U8s(const char * Name,std::size_t Len)
```

AST · строки 155–155

```
155 Возвращает MakeParam<uint8>(Name, Len).Range()
```

<a id="sym-306929"></a>

## PlainProps::Upgrade::operator ""_S16s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 156 · function

```
FParameter PlainProps::Upgrade::operator ""_S16s(const char * Name,std::size_t Len)
```

AST · строки 156–156

```
156 Возвращает MakeParam<int16>(Name, Len).Range()
```

<a id="sym-306930"></a>

## PlainProps::Upgrade::operator ""_U16s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 157 · function

```
FParameter PlainProps::Upgrade::operator ""_U16s(const char * Name,std::size_t Len)
```

AST · строки 157–157

```
157 Возвращает MakeParam<uint16>(Name, Len).Range()
```

<a id="sym-306931"></a>

## PlainProps::Upgrade::operator ""_S32s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 158 · function

```
FParameter PlainProps::Upgrade::operator ""_S32s(const char * Name,std::size_t Len)
```

AST · строки 158–158

```
158 Возвращает MakeParam<int32>(Name, Len).Range()
```

<a id="sym-306932"></a>

## PlainProps::Upgrade::operator ""_U32s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 159 · function

```
FParameter PlainProps::Upgrade::operator ""_U32s(const char * Name,std::size_t Len)
```

AST · строки 159–159

```
159 Возвращает MakeParam<uint32>(Name, Len).Range()
```

<a id="sym-306933"></a>

## PlainProps::Upgrade::operator ""_U64s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 160 · function

```
FParameter PlainProps::Upgrade::operator ""_U64s(const char * Name,std::size_t Len)
```

AST · строки 160–160

```
160 Возвращает MakeParam<uint64>(Name, Len).Range()
```

<a id="sym-306934"></a>

## PlainProps::Upgrade::operator ""_F32s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 161 · function

```
FParameter PlainProps::Upgrade::operator ""_F32s(const char * Name,std::size_t Len)
```

AST · строки 161–161

```
161 Возвращает MakeParam<float>(Name, Len).Range()
```

<a id="sym-306935"></a>

## PlainProps::Upgrade::operator ""_F64s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 162 · function

```
FParameter PlainProps::Upgrade::operator ""_F64s(const char * Name,std::size_t Len)
```

AST · строки 162–162

```
162 Возвращает MakeParam<double>(Name, Len).Range()
```

<a id="sym-306936"></a>

## PlainProps::Upgrade::operator ""_Str

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 163 · function

```
FParameter PlainProps::Upgrade::operator ""_Str(const char * Name,std::size_t Len)
```

AST · строки 163–163

```
163 Возвращает MakeParam<char8_t>(Name, Len).Range()
```

<a id="sym-306937"></a>

## PlainProps::Upgrade::operator ""_C8s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 164 · function

```
FParameter PlainProps::Upgrade::operator ""_C8s(const char * Name,std::size_t Len)
```

AST · строки 164–164

```
164 Возвращает MakeParam<char8_t>(Name, Len).Range()
```

<a id="sym-306938"></a>

## PlainProps::Upgrade::operator ""_C16s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 165 · function

```
FParameter PlainProps::Upgrade::operator ""_C16s(const char * Name,std::size_t Len)
```

AST · строки 165–165

```
165 Возвращает MakeParam<char16_t>(Name, Len).Range()
```

<a id="sym-306939"></a>

## PlainProps::Upgrade::operator ""_C32s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 166 · function

```
FParameter PlainProps::Upgrade::operator ""_C32s(const char * Name,std::size_t Len)
```

AST · строки 166–166

```
166 Возвращает MakeParam<char32_t>(Name, Len).Range()
```

<a id="sym-306940"></a>

## PlainProps::Upgrade::FMemberLiteral::MakeParam

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 175 · function

```
FParameter PlainProps::Upgrade::FMemberLiteral::MakeParam(uint8 NumRanges,FInnermostType InnermostType,FInnermostHandle InnermostHandle) const
```

AST · строки 175–178

```
177 Возвращает { Str, static_cast<uint32>(Len), NumRanges, false, InnermostType, InnermostHandle }
```

<a id="sym-306941"></a>

## PlainProps::Upgrade::FEnumLiteral::operator ()

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 205 · function

```
FParameter PlainProps::Upgrade::FEnumLiteral::operator ()(FOpaqueEnum Enum) const
```

AST · строки 205–208

```
207 Возвращает MakeParam(NumRanges, Enum.bFlagMode ? InnermostFlagEnum : InnermostFlatEnum, {FInnerId(Enum.Id), 0, 0, EAccess::WholeValue})
```

<a id="sym-306942"></a>

## PlainProps::Upgrade::FEnumLiteral::operator ()

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 210 · function

```
FParameter PlainProps::Upgrade::FEnumLiteral::operator ()(FEnumeratorNames Enumerators,EAccess Access=EAccess::AllMembers) const
```

AST · строки 210–213

```
212 Возвращает MakeParam(NumRanges, InnermostDecomposedFlatEnum, {FInnerId(Enumerators.Id), 0, Enumerators.Slice, Access})
```

<a id="sym-306943"></a>

## PlainProps::Upgrade::FEnumLiteral::operator ()

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 215 · function

```
FParameter PlainProps::Upgrade::FEnumLiteral::operator ()(FEnumFlagNames Flags,EAccess Access=EAccess::AllMembers) const
```

AST · строки 215–218

```
217 Возвращает MakeParam(NumRanges, InnermostDecomposedFlagEnum, {FInnerId(Flags.Id), 0, Flags.Slice, Access})
```

<a id="sym-306944"></a>

## PlainProps::Upgrade::operator ""_Enum

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 220 · function

```
FEnumLiteral PlainProps::Upgrade::operator ""_Enum(const char * Name,std::size_t Len)
```

AST · строки 220–220

```
220 Возвращает { {Name, Len}, 0 }
```

<a id="sym-306945"></a>

## PlainProps::Upgrade::operator ""_Enums

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 221 · function

```
FEnumLiteral PlainProps::Upgrade::operator ""_Enums(const char * Name,std::size_t Len)
```

AST · строки 221–221

```
221 Возвращает { {Name, Len}, 1 }
```

<a id="sym-306946"></a>

## PlainProps::Upgrade::FStructLiteral::operator ()

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 235 · function

```
FParameter PlainProps::Upgrade::FStructLiteral::operator ()(FStructId Id,uint16 Version=0) const
```

AST · строки 235–238

```
237 Возвращает MakeParam(NumRanges, InnermostStaticStruct, {FInnerId(Id), Version, 0, EAccess::WholeValue})
```

<a id="sym-306947"></a>

## PlainProps::Upgrade::FStructLiteral::operator ()

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 240 · function

```
FParameter PlainProps::Upgrade::FStructLiteral::operator ()(FStructMemberNames Members,uint16 Version=0,EAccess Access=EAccess::AllMembers) const
```

AST · строки 240–243

```
242 Возвращает MakeParam(NumRanges, InnermostDecomposedStruct, {FInnerId(Members.Id), Version, Members.Slice, Access})
```

<a id="sym-306948"></a>

## PlainProps::Upgrade::FStructLiteral::Any

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 245 · function

```
FParameter PlainProps::Upgrade::FStructLiteral::Any() const
```

Возвращает результат MakeParam с аргументами NumRanges, InnermostDynamicStruct, {NoId, 0, 0, EAccess::WholeValue}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает MakeParam(NumRanges, InnermostDynamicStruct, {NoId, 0, 0, EAccess::WholeValue})
```

<a id="sym-306949"></a>

## PlainProps::Upgrade::operator ""_Struct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 250 · function

```
FStructLiteral PlainProps::Upgrade::operator ""_Struct(const char * Name,std::size_t Len)
```

AST · строки 250–250

```
250 Возвращает { {Name, Len}, 0 }
```

<a id="sym-306950"></a>

## PlainProps::Upgrade::operator ""_Structs

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 251 · function

```
FStructLiteral PlainProps::Upgrade::operator ""_Structs(const char * Name,std::size_t Len)
```

AST · строки 251–251

```
251 Возвращает { {Name, Len}, 1 }
```

<a id="sym-306951"></a>

## PlainProps::Upgrade::ItemOf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 255 · function

```
FLooseType PlainProps::Upgrade::ItemOf(FLooseType Type)
```

AST · строки 255–260

```
257 Вызывает check(Type.NumRanges)
258 Операция — --Type.NumRanges
259 Возвращает Type
```

<a id="sym-306952"></a>

## PlainProps::Upgrade::FContext::FContext

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 271 · function

```
PlainProps::Upgrade::FContext::FContext(FScratchAllocator & In)
```

AST · строки 271–271

```
271 Инициализирует — : Scratch(In)
271 Пустое тело функции.
```

<a id="sym-306953"></a>

## PlainProps::Upgrade::TInItems::TInItems

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 286 · function

```
PlainProps::Upgrade::TInItems::TInItems(FItems Items)
```

AST · строки 286–286

```
286 Инициализирует — : FItems(Items)
286 Вызывает check(Items.Type.NumRanges == N-1)
```

<a id="sym-306954"></a>

## PlainProps::Upgrade::TInItems::Num

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 290 · function

```
uint64 PlainProps::Upgrade::TInItems::Num() const
```

AST · строки 290–290

```
290 Возвращает Value.Num
```

<a id="sym-306955"></a>

## PlainProps::Upgrade::TInItems::operator []

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 291 · function

```
auto && PlainProps::Upgrade::TInItems::operator [](uint64 Idx) const
```

Границы Ctags · строки 291–291

```
291 Вызывает check(Idx < Value.Num)
291 Возвращает *Iterator(*this, Idx)
```

<a id="sym-306956"></a>

## PlainProps::Upgrade::TInItems::begin

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 292 · function

```
Iterator PlainProps::Upgrade::TInItems::begin() const
```

Возвращает результат Iterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–292

```
292 Возвращает Iterator(*this, 0)
```

<a id="sym-306957"></a>

## PlainProps::Upgrade::TInItems::end

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 293 · function

```
Iterator PlainProps::Upgrade::TInItems::end() const
```

Возвращает результат Iterator с аргументами *this, Value.Num. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–293

```
293 Возвращает Iterator(*this, Value.Num)
```

<a id="sym-306958"></a>

## PlainProps::Upgrade::TOutItems::TOutItems

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 304 · function

```
PlainProps::Upgrade::TOutItems::TOutItems(FOutItems Items)
```

AST · строки 304–304

```
304 Инициализирует — : FOutItems(Items)
304 Пустое тело функции.
```

<a id="sym-306959"></a>

## PlainProps::Upgrade::TOutItems::Num

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 308 · function

```
uint64 PlainProps::Upgrade::TOutItems::Num() const
```

AST · строки 308–308

```
308 Возвращает Value.Num
```

<a id="sym-306960"></a>

## PlainProps::Upgrade::TOutItems::operator []

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 309 · function

```
DerefType PlainProps::Upgrade::TOutItems::operator [](uint64 Idx)
```

AST · строки 309–309

```
309 Вызывает check(Idx < Value.Num)
309 Возвращает *Iterator(*this, Idx)
```

<a id="sym-306961"></a>

## PlainProps::Upgrade::TOutItems::begin

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 310 · function

```
Iterator PlainProps::Upgrade::TOutItems::begin() const
```

Возвращает результат Iterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–310

```
310 Возвращает Iterator(*this, 0)
```

<a id="sym-306962"></a>

## PlainProps::Upgrade::TOutItems::end

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 311 · function

```
Iterator PlainProps::Upgrade::TOutItems::end() const
```

Возвращает результат Iterator с аргументами *this, Value.Num. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–311

```
311 Возвращает Iterator(*this, Value.Num)
```

<a id="sym-306963"></a>

## PlainProps::Upgrade::TFiller::TFiller

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 322 · function

```
PlainProps::Upgrade::TFiller::TFiller(Super Items)
```

AST · строки 322–322

```
322 Инициализирует — : Super(Items)
322 Пустое тело функции.
```

<a id="sym-306964"></a>

## PlainProps::Upgrade::TFiller::~TFiller

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 323 · function

```
PlainProps::Upgrade::TFiller::~TFiller()
```

AST · строки 323–323

```
323 Вызывает check(Pos == Super::Num())
```

<a id="sym-306965"></a>

## PlainProps::Upgrade::TFiller::operator <<

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 326 · function

```
TFiller & PlainProps::Upgrade::TFiller::operator <<(InT InItem)
```

Границы Ctags · строки 326–330

```
328 Записывает в Super::operator[](Pos++) значение InItem
329 Возвращает *this
```

<a id="sym-306966"></a>

## PlainProps::Upgrade::TFiller::operator <<

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 333 · function

```
TFiller & PlainProps::Upgrade::TFiller::operator <<(TInItems<InT,N> Items)
```

Границы Ctags · строки 333–344

```
335 Вызывает check(Pos + Items.Num() <= Super::Num())
336 Объявляет — typename Super::Iterator OutIt(*this, Pos);
337 Перебор — for (auto Item : Items)
339   Записывает в *OutIt значение Item
340   Операция — ++OutIt
342 Обновляет Pos операцией += с Items.Num()
343 Возвращает *this
```

<a id="sym-306967"></a>

## PlainProps::Upgrade::FInRange::Items

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 355 · function

```
FItems PlainProps::Upgrade::FInRange::Items() const
```

AST · строки 355–355

```
355 Возвращает {ItemOf(Type), {Value.Meta.Num, Value.Data.Range}, NumNamed}
```

<a id="sym-306968"></a>

## PlainProps::Upgrade::CheckRangeType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 359 · prototype

```
void PlainProps::Upgrade::CheckRangeType(FLooseType Type,uint16 NumNamed,FInnermostType InnermostType,uint8 NumRanges)
```

[Разбор связанной реализации](symbols-0307.md#sym-306969)

<a id="sym-306969"></a>

## PlainProps::Upgrade::CheckRangeType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 361 · function

```
void PlainProps::Upgrade::CheckRangeType(FLooseType Type,uint16 NumNamed,FInnermostType InnermostType,uint8 NumRanges)
```

AST · строки 361–361

```
361 Пустое тело функции.
```

<a id="sym-306970"></a>

## PlainProps::Upgrade::TInRange::TInRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 369 · function

```
PlainProps::Upgrade::TInRange::TInRange(FLooseMember I,uint16 NumNamed)
```

AST · строки 369–369

```
369 Инициализирует — : FInRange({I.GetType(), I.GetValue(), NumNamed})
369 Вызывает CheckRangeType(Type, NumNamed, ReflectItem<T>, N)
```

<a id="sym-306971"></a>

## PlainProps::Upgrade::TInRange::Num

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 370 · function

```
uint64 PlainProps::Upgrade::TInRange::Num() const
```

AST · строки 370–370

```
370 Возвращает Value.Meta.Num
```

<a id="sym-306972"></a>

## PlainProps::Upgrade::TInRange::Items

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 371 · function

```
TInItems<T,N> PlainProps::Upgrade::TInRange::Items() const
```

Возвращает результат FInRange::Items без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–371

```
371 Возвращает FInRange::Items()
```

<a id="sym-306973"></a>

## PlainProps::Upgrade::TOptionalInRange::TOptionalInRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 378 · function

```
PlainProps::Upgrade::TOptionalInRange::TOptionalInRange(FLooseMember I,uint16 NumNamed)
```

AST · строки 378–378

```
378 Инициализирует — : FInRange({I.GetType(), I.GetValue(), NumNamed})
378 Вызывает CheckRangeType(Type, NumNamed, ReflectItem<T>, N)
```

<a id="sym-306974"></a>

## PlainProps::Upgrade::TOptionalInRange::operator bool

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 379 · function

```
PlainProps::Upgrade::TOptionalInRange::operator bool()
```

Границы Ctags · строки 379–379

```
379 Возвращает Value
```

<a id="sym-306975"></a>

## PlainProps::Upgrade::TOptionalInRange::Num

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 380 · function

```
uint64 PlainProps::Upgrade::TOptionalInRange::Num() const
```

AST · строки 380–380

```
380 Возвращает Value.Meta.Num
```

<a id="sym-306976"></a>

## PlainProps::Upgrade::TOptionalInRange::Items

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 381 · function

```
TInItems<T,N> PlainProps::Upgrade::TOptionalInRange::Items() const
```

AST · строки 381–381

```
381 Вызывает check(Value)
381 Возвращает FInRange::Items()
```

<a id="sym-306977"></a>

## PlainProps::Upgrade::FOutRange::FOutRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 391 · function

```
PlainProps::Upgrade::FOutRange::FOutRange(FLooseMember & O,uint16 N)
```

AST · строки 391–391

```
391 Инициализирует — : Out(O), NumNamed(N)
391 Пустое тело функции.
```

<a id="sym-306978"></a>

## PlainProps::Upgrade::FOutRange::Set

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 393 · prototype

```
void PlainProps::Upgrade::FOutRange::Set(const FInRange & In)
```

[Разбор связанной реализации](symbols-0306.md#sym-305437)

<a id="sym-306979"></a>

## PlainProps::Upgrade::FOutRange::Set

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 394 · prototype

```
void PlainProps::Upgrade::FOutRange::Set(FLooseNestedRange Value)
```

[Разбор связанной реализации](symbols-0306.md#sym-305438)

<a id="sym-306980"></a>

## PlainProps::Upgrade::FOutRange::NewNested

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 395 · prototype

```
FRangeData PlainProps::Upgrade::FOutRange::NewNested(uint64 Num,FContext Ctx) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305439)

<a id="sym-306981"></a>

## PlainProps::Upgrade::FOutRange::NewStructs

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 396 · prototype

```
FRangeData PlainProps::Upgrade::FOutRange::NewStructs(uint64 Num,FContext Ctx) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305440)

<a id="sym-306982"></a>

## PlainProps::Upgrade::FOutRange::NewMembers

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 397 · prototype

```
FRangeData PlainProps::Upgrade::FOutRange::NewMembers(uint64 Num,FContext Ctx) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305441)

<a id="sym-306983"></a>

## PlainProps::Upgrade::FOutRange::NewEnums

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 398 · prototype

```
FRangeData PlainProps::Upgrade::FOutRange::NewEnums(uint64 Num,FContext Ctx) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305442)

<a id="sym-306984"></a>

## PlainProps::Upgrade::FOutRange::NewEnumerators

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 399 · prototype

```
FRangeData PlainProps::Upgrade::FOutRange::NewEnumerators(uint64 Num,FContext Ctx) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305443)

<a id="sym-306985"></a>

## PlainProps::Upgrade::FOutRange::NewFlags

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 400 · prototype

```
FRangeData PlainProps::Upgrade::FOutRange::NewFlags(uint64 Num,FContext Ctx) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305444)

<a id="sym-306986"></a>

## PlainProps::Upgrade::FOutRange::NewBools

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 401 · prototype

```
FRangeData PlainProps::Upgrade::FOutRange::NewBools(uint64 Num,FContext Ctx) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305445)

<a id="sym-306987"></a>

## PlainProps::Upgrade::FOutRange::NewArithmetics

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 402 · prototype

```
FRangeData PlainProps::Upgrade::FOutRange::NewArithmetics(uint64 Num,FContext Ctx,uint32 SizeOf) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305446)

<a id="sym-306988"></a>

## PlainProps::Upgrade::FOutRange::NewItems

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 403 · prototype

```
FRangeData PlainProps::Upgrade::FOutRange::NewItems(uint64 Num,FContext Ctx) const
```

[Разбор связанной реализации](symbols-0307.md#sym-306990)

<a id="sym-306989"></a>

## PlainProps::Upgrade::FOutRange::SetItems

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 404 · function

```
FOutItems PlainProps::Upgrade::FOutRange::SetItems(FLooseNestedRange Value)
```

AST · строки 404–408

```
406 Вызывает Set(Value)
407 Возвращает {{ItemOf(Out.GetType()), Value, NumNamed}, Out}
```

<a id="sym-306990"></a>

## PlainProps::Upgrade::FOutRange::NewItems

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 412 · function

```
FRangeData PlainProps::Upgrade::FOutRange::NewItems(uint64 Num,FContext Ctx) const
```

AST · строки 412–423

```
414 Если (Arithmetic<T> && !std::is_same_v<T, bool>)
414   Возвращает NewArithmetics(Num, Ctx, sizeof(T))
415 Иначе
415   Если (std::is_same_v<T, FOutBoolItem>)
415     Возвращает NewBools(Num, Ctx)
416   Иначе
416     Если (std::is_same_v<T, FOutStruct>)
416       Возвращает NewStructs(Num, Ctx)
417     Иначе
417       Если (std::is_same_v<T, FOutAny>)
417         Возвращает NewStructs(Num, Ctx)
418       Иначе
418         Если (std::is_same_v<T, FOutMembers>)
418           Возвращает NewMembers(Num, Ctx)
419         Иначе
419           Если (std::is_same_v<T, FOutEnumItem>)
419             Возвращает NewEnums(Num, Ctx)
420           Иначе
420             Если (std::is_same_v<T, FOutEnumeratorItem>)
420               Возвращает NewEnumerators(Num, Ctx)
421             Иначе
421               Если (std::is_same_v<T, FOutFlagsItem>)
421                 Возвращает NewFlags(Num, Ctx)
422               Иначе
422                 Вызывает static_assert(!sizeof(T), "Illegal item type")
```

<a id="sym-306991"></a>

## PlainProps::Upgrade::TOutRange::TOutRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 428 · function

```
PlainProps::Upgrade::TOutRange::TOutRange(FLooseMember & O,uint16 NumNamed)
```

AST · строки 428–428

```
428 Инициализирует — : FOutRange(O, NumNamed)
428 Вызывает CheckRangeType(Out.GetType(), NumNamed, ReflectItem<T>, N)
```

<a id="sym-306992"></a>

## PlainProps::Upgrade::TOutRange::operator =

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 430 · function

```
void PlainProps::Upgrade::TOutRange::operator =(const TInRange<T,N> & In)
```

Передаёт управление Set с аргументами In. Сам вызов записан как отдельная инструкция.

AST · строки 430–430

```
430 Вызывает Set(In)
```

<a id="sym-306993"></a>

## PlainProps::Upgrade::TOutRange::operator =

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 431 · function

```
void PlainProps::Upgrade::TOutRange::operator =(TInItems<T,N> Items)
```

Передаёт управление Set с аргументами Items. Сам вызов записан как отдельная инструкция.

AST · строки 431–431

```
431 Вызывает Set(Items)
```

<a id="sym-306994"></a>

## PlainProps::Upgrade::TOutRange::New

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 432 · function

```
TOutItems<T,N> PlainProps::Upgrade::TOutRange::New(uint64 Num,FContext Ctx)
```

AST · строки 432–432

```
432 Возвращает SetItems({Num, NewNested(Num, Ctx)})
```

<a id="sym-306995"></a>

## PlainProps::Upgrade::TOutRange::New

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 433 · function

```
TOutItems<T,N> PlainProps::Upgrade::TOutRange::New(uint64 Num,FContext Ctx)
```

AST · строки 433–433

```
433 Возвращает SetItems({Num, NewItems<T>(Num, Ctx)})
```

<a id="sym-306996"></a>

## PlainProps::Upgrade::FIn::FIn

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 442 · function

```
PlainProps::Upgrade::FIn::FIn(const FLooseMember & In)
```

AST · строки 442–442

```
442 Инициализирует — : FLooseMember(In.GetType(), In.GetValue())
442 Пустое тело функции.
```

<a id="sym-306997"></a>

## PlainProps::Upgrade::FIn::Bool

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 445 · function

```
bool PlainProps::Upgrade::FIn::Bool() const
```

AST · строки 445–445

```
445 Возвращает As<bool>()
```

<a id="sym-306998"></a>

## PlainProps::Upgrade::FIn::S32

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 446 · function

```
int32 PlainProps::Upgrade::FIn::S32() const
```

AST · строки 446–446

```
446 Возвращает As<int32>()
```

<a id="sym-306999"></a>

## PlainProps::Upgrade::FIn::U32

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 447 · function

```
uint32 PlainProps::Upgrade::FIn::U32() const
```

AST · строки 447–447

```
447 Возвращает As<uint32>()
```

<a id="sym-307000"></a>

## PlainProps::Upgrade::FIn::U64

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 448 · function

```
uint64 PlainProps::Upgrade::FIn::U64() const
```

AST · строки 448–448

```
448 Возвращает As<uint64>()
```

