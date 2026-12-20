# Записи 1460001–1461000

[По модулям](README.md) · [Предыдущий том](symbols-1460.md) · [Следующий том](symbols-1462.md)

<a id="sym-1460001"></a>

## UE::Mass::Debug::FBreakpoint::FilterTypeToString

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 96 · prototype

```
FString UE::Mass::Debug::FBreakpoint::FilterTypeToString(FBreakpoint::EFilterType InType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458662)

<a id="sym-1460002"></a>

## UE::Mass::Debug::FBreakpoint::StringToFilterType

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 97 · prototype

```
bool UE::Mass::Debug::FBreakpoint::StringToFilterType(const FString & InString,FBreakpoint::EFilterType & OutType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458663)

<a id="sym-1460003"></a>

## UE::Mass::Debug::FBreakpoint::ApplyEntityFilterByFragments

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 124 · prototype

```
bool UE::Mass::Debug::FBreakpoint::ApplyEntityFilterByFragments(const TArray<const UScriptStruct * > & Fragments) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458657)

Комментарий исходника

```
Apply the breakpoint Filter based on a list of fragment types

@param Fragments	Array of fragment types to evaluate the breakpoint filter against

@return True if the filter is set to an applicable type it evaluates to true for the provided Fragments
```

<a id="sym-1460004"></a>

## UE::Mass::Debug::FBreakpoint::ApplyEntityFilterByArchetype

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 133 · prototype

```
bool UE::Mass::Debug::FBreakpoint::ApplyEntityFilterByArchetype(const FMassArchetypeHandle & ArchetypeHandle) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458658)

Комментарий исходника

```
Apply the breakpoint Filter based on an FMassArchetypeHandle

@param ArchetypeHandle	The archetype to evaluate breakpoint filter against

@return True if the filter is set to an applicable type it evaluates to true for the provided ArchetypeHandle
```

<a id="sym-1460005"></a>

## UE::Mass::Debug::FBreakpoint::ApplyEntityFilter

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 143 · prototype

```
bool UE::Mass::Debug::FBreakpoint::ApplyEntityFilter(const FMassEntityManager & EntityManager,const FMassEntityHandle & Entity) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458659)

Комментарий исходника

```
Evaluate the breakpoint filter against a specific entity

@param EntityManager	The FMassEntityManager that owns the entity
@param Entity	The handle of the entity against which to evaluate the filter

@return True if the filter is set to an applicable type it evaluates to true for the provided Entity
```

<a id="sym-1460006"></a>

## UE::Mass::Debug::FBreakpoint::CheckFragmentAddBreakpoints

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 153 · prototype

```
bool UE::Mass::Debug::FBreakpoint::CheckFragmentAddBreakpoints(const FMassEntityHandle & Handle,const UScriptStruct * FragmentType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458666)

Комментарий исходника

```
Checks if a fragment add on a given entity should trigger a breakpoint

@param FMassEntityHandle	The entity being modified
@param FragmentType	The type of fragment being added

@return True if any breakpoints are set and enabled that match this event
```

<a id="sym-1460007"></a>

## UE::Mass::Debug::FBreakpoint::CheckFragmentAddBreakpoints

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 164 · function

```
bool UE::Mass::Debug::FBreakpoint::CheckFragmentAddBreakpoints(const FMassEntityHandle & Handle,TFragments...InFragments)
```

AST · строки 164–171

```
166 Если (LIKELY(!bHasBreakpoint))
168   Возвращает false
170 Возвращает (... || CheckFragmentAddBreakpoints(Handle, TFragments::StaticStruct()))
```

<a id="sym-1460008"></a>

## UE::Mass::Debug::FBreakpoint::CheckFragmentAddBreakpoints

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 181 · prototype

```
bool UE::Mass::Debug::FBreakpoint::CheckFragmentAddBreakpoints(TConstArrayView<FMassEntityHandle> Entities,const UScriptStruct * FragmentType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458667)

Комментарий исходника

```
Checks if a fragment add on a group of entities should trigger a breakpoint

@param Entities	The list of entities being modified
@param FragmentType	The type of fragment being added

@return True if any breakpoints are set and enabled that match this event
```

<a id="sym-1460009"></a>

## UE::Mass::Debug::FBreakpoint::CheckFragmentAddBreakpoints

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 192 · function

```
bool UE::Mass::Debug::FBreakpoint::CheckFragmentAddBreakpoints(TConstArrayView<FMassEntityHandle> Entities,TFragments...InFragments)
```

AST · строки 192–200

```
194 Если (LIKELY(!bHasBreakpoint))
196   Возвращает false
199 Возвращает (... || CheckFragmentAddBreakpoints(Entities, TFragments::StaticStruct()))
```

<a id="sym-1460010"></a>

## UE::Mass::Debug::FBreakpoint::CheckFragmentAddBreakpointsByInstances

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 211 · function

```
bool UE::Mass::Debug::FBreakpoint::CheckFragmentAddBreakpointsByInstances(const FMassEntityHandle & Handle,TFragments...InFragments)
```

AST · строки 211–218

```
213 Если (LIKELY(!bHasBreakpoint))
215   Возвращает false
217 Возвращает (... || CheckFragmentAddBreakpoints(Handle, std::remove_reference_t<decltype(InFragments)>::StaticStruct()))
```

<a id="sym-1460011"></a>

## UE::Mass::Debug::FBreakpoint::CheckFragmentAddBreakpointsByInstances

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 229 · function

```
bool UE::Mass::Debug::FBreakpoint::CheckFragmentAddBreakpointsByInstances(TConstArrayView<FMassEntityHandle> Entities,TFragments...InFragments)
```

AST · строки 229–237

```
231 Если (LIKELY(!bHasBreakpoint))
233   Возвращает false
236 Возвращает (... || CheckFragmentAddBreakpoints(Entities, std::remove_reference_t<decltype(InFragments)>::StaticStruct()))
```

<a id="sym-1460012"></a>

## UE::Mass::Debug::FBreakpoint::CheckFragmentRemoveBreakpoints

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 247 · prototype

```
bool UE::Mass::Debug::FBreakpoint::CheckFragmentRemoveBreakpoints(const FMassEntityHandle & Handle,const UScriptStruct * FragmentType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458668)

Комментарий исходника

```
Checks if a fragment remove on a given entity should trigger a breakpoint

@param FMassEntityHandle	The entity being modified
@param FragmentType	The type of fragment being removed

@return True if any breakpoints are set and enabled that match this event
```

<a id="sym-1460013"></a>

## UE::Mass::Debug::FBreakpoint::CheckFragmentRemoveBreakpoints

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 258 · function

```
bool UE::Mass::Debug::FBreakpoint::CheckFragmentRemoveBreakpoints(const FMassEntityHandle & Handle,TFragments...InFragments)
```

AST · строки 258–265

```
260 Если (LIKELY(!bHasBreakpoint))
262   Возвращает false
264 Возвращает (... || CheckFragmentRemoveBreakpoints(Handle, std::remove_reference_t<decltype(InFragments)>::StaticStruct()))
```

<a id="sym-1460014"></a>

## UE::Mass::Debug::FBreakpoint::CheckFragmentRemoveBreakpoints

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 275 · prototype

```
bool UE::Mass::Debug::FBreakpoint::CheckFragmentRemoveBreakpoints(TConstArrayView<FMassEntityHandle> Entities,const UScriptStruct * FragmentType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458669)

Комментарий исходника

```
Checks if a fragment remove on a group of entities should trigger a breakpoint

@param Entities	The list of entities being modified
@param FragmentType	The type of fragment being removed

@return True if any breakpoints are set and enabled that match this event
```

<a id="sym-1460015"></a>

## UE::Mass::Debug::FBreakpoint::CheckFragmentRemoveBreakpoints

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 286 · function

```
bool UE::Mass::Debug::FBreakpoint::CheckFragmentRemoveBreakpoints(TConstArrayView<FMassEntityHandle> Entities,TFragments...InFragments)
```

AST · строки 286–293

```
288 Если (LIKELY(!bHasBreakpoint))
290   Возвращает false
292 Возвращает (... || CheckFragmentRemoveBreakpoints(Entities, TFragments::StaticStruct()))
```

<a id="sym-1460016"></a>

## UE::Mass::Debug::FBreakpoint::CheckCreateEntityBreakpoints

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 302 · prototype

```
bool UE::Mass::Debug::FBreakpoint::CheckCreateEntityBreakpoints(TArray<const UScriptStruct * > Fragments)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458670)

Комментарий исходника

```
Checks if an entity creation event should trigger a breakpoint

@param Fragments	array of fragment types that compose the entity being created

@return True if any breakpoints are set and enabled that match this event
```

<a id="sym-1460017"></a>

## UE::Mass::Debug::FBreakpoint::CheckCreateEntityBreakpoints

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 312 · function

```
bool UE::Mass::Debug::FBreakpoint::CheckCreateEntityBreakpoints(TFragments...InFragments)
```

AST · строки 312–320

```
314 Если (LIKELY(!bHasBreakpoint))
316   Возвращает false
319 Возвращает CheckCreateEntityBreakpoints({ TFragments::StaticStruct()... })
```

<a id="sym-1460018"></a>

## UE::Mass::Debug::FBreakpoint::CheckCreateEntityBreakpoints

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 329 · prototype

```
bool UE::Mass::Debug::FBreakpoint::CheckCreateEntityBreakpoints(const FMassArchetypeHandle & ArchetypeHandle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458671)

Комментарий исходника

```
Checks if an entity creation event should trigger a breakpoint (archetype version)

@param ArchetypeHandle	The archetype of the entity being created

@return True if any breakpoints are set and enabled that match this event
```

<a id="sym-1460019"></a>

## UE::Mass::Debug::FBreakpoint::CheckDestroyEntityBreakpoints

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 338 · prototype

```
bool UE::Mass::Debug::FBreakpoint::CheckDestroyEntityBreakpoints(const FMassEntityHandle & Entity)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458664)

Комментарий исходника

```
Checks if an entity destruction event should trigger a breakpoint

@param Entity	The entity being destroyed

@return True if any breakpoints are set and enabled that match this event
```

<a id="sym-1460020"></a>

## UE::Mass::Debug::FBreakpoint::CheckDestroyEntityBreakpoints

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 347 · prototype

```
bool UE::Mass::Debug::FBreakpoint::CheckDestroyEntityBreakpoints(TConstArrayView<FMassEntityHandle> Entities)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458665)

Комментарий исходника

```
Checks if an entity destruction event should trigger a breakpoint

@param Entities	The array entities being destroyed

@return True if any breakpoints are set and enabled that match this event
```

<a id="sym-1460021"></a>

## UE::Mass::Debug::FBreakpoint::DisableActiveBreakpoint

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 352 · prototype

```
void UE::Mass::Debug::FBreakpoint::DisableActiveBreakpoint()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458672)

Комментарий исходника

```
Disable the currently-active breakpoint (if any)
```

<a id="sym-1460022"></a>

## UE::Mass::Debug::FBreakpoint::HasBreakpoint

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 359 · function

```
bool UE::Mass::Debug::FBreakpoint::HasBreakpoint()
```

AST · строки 359–362

```
361 Возвращает bHasBreakpoint
```

<a id="sym-1460023"></a>

## UE::Mass::Debug::FBreakpoint::DebugBreak

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 367 · prototype

```
void UE::Mass::Debug::FBreakpoint::DebugBreak()
```

Комментарий исходника

```
Triggers a breakpoint in the attached debugger (if present)
```

<a id="sym-1460024"></a>

## DECLARE_CLASSTYPEBITSET_EXPORTED

Source/Runtime/MassEntity/Public/MassElement.h, строка 12 · prototype

```
DECLARE_CLASSTYPEBITSET_EXPORTED(UE_API,FMassExternalSubsystemBitSet,USubsystem)
```

[Одноимённые определения макроса](macros.md#macro-243)

<a id="sym-1460025"></a>

## UE::Mass::DECLARE_STRUCTTYPEBITSET_EXPORTED

Source/Runtime/MassEntity/Public/MassElement.h, строка 16 · prototype

```
UE::Mass::DECLARE_STRUCTTYPEBITSET_EXPORTED(UE_API,FElementBitSetBase,FMassElement)
```

[Одноимённые определения макроса](macros.md#macro-368)

<a id="sym-1460026"></a>

## UE::Mass::FElementBitSet::FElementBitSet

Source/Runtime/MassEntity/Public/MassElement.h, строка 43 · function

```
UE::Mass::FElementBitSet::FElementBitSet(const FElementBitSetBase & OtherBitSet)
```

AST · строки 43–46

```
44 Инициализирует — : FElementBitSetBase(OtherBitSet)
45 Пустое тело функции.
```

<a id="sym-1460027"></a>

## UE::Mass::FElementBitSet::Get

Source/Runtime/MassEntity/Public/MassElement.h, строка 49 · prototype

```
TBitSet UE::Mass::FElementBitSet::Get() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460043)

<a id="sym-1460028"></a>

## UE::Mass::FElementBitSet::HasAny

Source/Runtime/MassEntity/Public/MassElement.h, строка 52 · prototype

```
bool UE::Mass::FElementBitSet::HasAny() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460044)

<a id="sym-1460029"></a>

## UE::Mass::FElementBitSet::HasAll

Source/Runtime/MassEntity/Public/MassElement.h, строка 55 · prototype

```
bool UE::Mass::FElementBitSet::HasAll() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460045)

<a id="sym-1460030"></a>

## UE::Mass::FElementBitSet::HasAnySharedElements

Source/Runtime/MassEntity/Public/MassElement.h, строка 58 · prototype

```
bool UE::Mass::FElementBitSet::HasAnySharedElements() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460046)

Комментарий исходника

```
@todo this is a temporary construct, until shared fragments get removed as a concept
```

<a id="sym-1460031"></a>

## UE::Mass::FElementBitSet::ContainsOnlyTagsAndFragments

Source/Runtime/MassEntity/Public/MassElement.h, строка 60 · prototype

```
bool UE::Mass::FElementBitSet::ContainsOnlyTagsAndFragments() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460047)

<a id="sym-1460032"></a>

## UE::Mass::FElementBitSet::GetFragmentsAndTags

Source/Runtime/MassEntity/Public/MassElement.h, строка 61 · prototype

```
FElementBitSet UE::Mass::FElementBitSet::GetFragmentsAndTags() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460048)

<a id="sym-1460033"></a>

## UE::Mass::FElementBitSet::GetSparseElements

Source/Runtime/MassEntity/Public/MassElement.h, строка 62 · prototype

```
FElementBitSet UE::Mass::FElementBitSet::GetSparseElements() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460049)

<a id="sym-1460034"></a>

## UE::Mass::FElementBitSet::GetSharedFragments

Source/Runtime/MassEntity/Public/MassElement.h, строка 63 · prototype

```
FElementBitSet UE::Mass::FElementBitSet::GetSharedFragments() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460050)

<a id="sym-1460035"></a>

## UE::Mass::FElementBitSet::DetermineElementType

Source/Runtime/MassEntity/Public/MassElement.h, строка 65 · function

```
EElementType UE::Mass::FElementBitSet::DetermineElementType(const TNotNull<const UStruct * > ElementType)
```

AST с фрагментами · строки 65–90

```
67 Если (UE::Mass::IsA<FMassFragment>(ElementType))
69   Возвращает EElementType::Fragment
71 Иначе
71   Если (UE::Mass::IsA<FMassTag>(ElementType))
73     Возвращает EElementType::Tag
75   Иначе
75     Если (UE::Mass::IsA<FMassSharedFragment>(ElementType))
77       Возвращает EElementType::SharedFragment
79     Иначе
79       Если (UE::Mass::IsA<FMassConstSharedFragment>(ElementType))
81         Возвращает EElementType::ConstSharedFragment
83       Иначе
83         Если (UE::Mass::IsA<FMassChunkFragment>(ElementType))
85           Возвращает EElementType::ChunkFragment
88 Вызывает checkf(false, TEXT("%hs: Unhandled element type %s"), __FUNCTION__, *ElementType->GetName())
89 Возвращает EElementType::MAX
```

<a id="sym-1460036"></a>

## UE::Mass::FElementBitSet::OnTypeRegistered

Source/Runtime/MassEntity/Public/MassElement.h, строка 92 · prototype

```
void UE::Mass::FElementBitSet::OnTypeRegistered(const TNotNull<const UStruct * > Type,int32 Index)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458675)

<a id="sym-1460037"></a>

## UE::Mass::FElementBitSet::OnModuleInitialized

Source/Runtime/MassEntity/Public/MassElement.h, строка 94 · prototype

```
void UE::Mass::FElementBitSet::OnModuleInitialized()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458676)

<a id="sym-1460038"></a>

## UE::Mass::FElementBitSet::OnModuleShutdown

Source/Runtime/MassEntity/Public/MassElement.h, строка 96 · function

```
void UE::Mass::FElementBitSet::OnModuleShutdown()
```

Передаёт управление FElementBitSetBaseStructTrackerWrapper::StructTracker.OnTypeRegistered.Remove с аргументами OnTypeRegisteredDelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает FElementBitSetBaseStructTrackerWrapper::StructTracker.OnTypeRegistered.Remove(OnTypeRegisteredDelegateHandle)
```

<a id="sym-1460039"></a>

## UE::Mass::FElementBitSet::GetAllFragmentsAndTags

Source/Runtime/MassEntity/Public/MassElement.h, строка 101 · function

```
const FElementBitSet & UE::Mass::FElementBitSet::GetAllFragmentsAndTags()
```

Границы Ctags · строки 101–104

```
103 Возвращает AllFragmentsAndTagsBitSet
```

<a id="sym-1460040"></a>

## UE::Mass::FElementBitSet::GetAllSharedFragments

Source/Runtime/MassEntity/Public/MassElement.h, строка 106 · function

```
const FElementBitSet & UE::Mass::FElementBitSet::GetAllSharedFragments()
```

Границы Ctags · строки 106–109

```
108 Возвращает AllSharedFragmentsBitSet
```

<a id="sym-1460041"></a>

## UE::Mass::FElementBitSet::GetAllSparseElements

Source/Runtime/MassEntity/Public/MassElement.h, строка 111 · function

```
const FElementBitSet & UE::Mass::FElementBitSet::GetAllSparseElements()
```

Границы Ctags · строки 111–114

```
113 Возвращает AllSparseElementsBitSet
```

<a id="sym-1460042"></a>

## UE::Mass::FElementBitSet::GetTypeBitArray

Source/Runtime/MassEntity/Public/MassElement.h, строка 127 · function

```
FElementBitSetBase & UE::Mass::FElementBitSet::GetTypeBitArray(const EElementType ElementType)
```

Границы Ctags · строки 127–130

```
129 Возвращает ElementTypeBitArrays[static_cast<uint8>(ElementType)]
```

<a id="sym-1460043"></a>

## UE::Mass::FElementBitSet::Get

Source/Runtime/MassEntity/Public/MassElement.h, строка 134 · function

```
TBitSet UE::Mass::FElementBitSet::Get() const
```

AST · строки 134–137

```
136 Возвращает GetTypeBitArray(TBitSetTraits<TBitSet>::ElementType) & *this
```

<a id="sym-1460044"></a>

## UE::Mass::FElementBitSet::HasAny

Source/Runtime/MassEntity/Public/MassElement.h, строка 140 · function

```
bool UE::Mass::FElementBitSet::HasAny() const
```

AST · строки 140–143

```
142 Возвращает HasAny(GetTypeBitArray(TElementTraits<TElementType>::ElementType))
```

<a id="sym-1460045"></a>

## UE::Mass::FElementBitSet::HasAll

Source/Runtime/MassEntity/Public/MassElement.h, строка 146 · function

```
bool UE::Mass::FElementBitSet::HasAll() const
```

AST · строки 146–149

```
148 Возвращает HasAll(GetTypeBitArray(TElementTraits<TElementType>::ElementType))
```

<a id="sym-1460046"></a>

## UE::Mass::FElementBitSet::HasAnySharedElements

Source/Runtime/MassEntity/Public/MassElement.h, строка 151 · function

```
bool UE::Mass::FElementBitSet::HasAnySharedElements() const
```

AST · строки 151–154

```
153 Возвращает FElementBitSetBase::HasAny(GetTypeBitArray(EElementType::SharedFragment)) || FElementBitSetBase::HasAny(GetTypeBitArray(EElementType::ConstSharedFragment))
```

<a id="sym-1460047"></a>

## UE::Mass::FElementBitSet::ContainsOnlyTagsAndFragments

Source/Runtime/MassEntity/Public/MassElement.h, строка 156 · function

```
bool UE::Mass::FElementBitSet::ContainsOnlyTagsAndFragments() const
```

AST · строки 156–159

```
158 Возвращает GetFragmentsAndTags().IsEquivalent(*this)
```

<a id="sym-1460048"></a>

## UE::Mass::FElementBitSet::GetFragmentsAndTags

Source/Runtime/MassEntity/Public/MassElement.h, строка 161 · function

```
FElementBitSet UE::Mass::FElementBitSet::GetFragmentsAndTags() const
```

AST · строки 161–164

```
163 Возвращает (*this) & GetAllFragmentsAndTags()
```

<a id="sym-1460049"></a>

## UE::Mass::FElementBitSet::GetSparseElements

Source/Runtime/MassEntity/Public/MassElement.h, строка 166 · function

```
FElementBitSet UE::Mass::FElementBitSet::GetSparseElements() const
```

AST · строки 166–169

```
168 Возвращает (*this) & GetAllSparseElements()
```

<a id="sym-1460050"></a>

## UE::Mass::FElementBitSet::GetSharedFragments

Source/Runtime/MassEntity/Public/MassElement.h, строка 171 · function

```
FElementBitSet UE::Mass::FElementBitSet::GetSharedFragments() const
```

AST · строки 171–174

```
173 Возвращает (*this) & GetAllSharedFragments()
```

<a id="sym-1460051"></a>

## UE::Mass::DoesContainOnlySharedFragments

Source/Runtime/MassEntity/Public/MassElement.h, строка 180 · function

```
bool UE::Mass::DoesContainOnlySharedFragments(const FElementBitSet & BitSet)
```

AST · строки 180–183

```
182 Возвращает FElementBitSet::GetAllSharedFragments().HasAll(BitSet)
```

<a id="sym-1460052"></a>

## UE::Mass::DoContainEquivalentSharedFragments

Source/Runtime/MassEntity/Public/MassElement.h, строка 186 · function

```
bool UE::Mass::DoContainEquivalentSharedFragments(const FElementBitSet & BitSetA,const FElementBitSet & BitSetB)
```

AST · строки 186–189

```
188 Возвращает BitSetA.IsEquivalentFiltered(BitSetB, FElementBitSet::GetAllSharedFragments())
```

<a id="sym-1460053"></a>

## UE::Mass::DECLARE_NEWTYPEBITSET

Source/Runtime/MassEntity/Public/MassElement.h, строка 218 · prototype

```
UE::Mass::DECLARE_NEWTYPEBITSET(FFragmentBitSet,FMassFragment,EElementType::Fragment)
```

[Одноимённые определения макроса](macros.md#macro-345)

<a id="sym-1460054"></a>

## UE::Mass::DECLARE_NEWTYPEBITSET

Source/Runtime/MassEntity/Public/MassElement.h, строка 219 · prototype

```
UE::Mass::DECLARE_NEWTYPEBITSET(FTagBitSet,FMassTag,EElementType::Tag)
```

[Одноимённые определения макроса](macros.md#macro-345)

<a id="sym-1460055"></a>

## UE::Mass::DECLARE_NEWTYPEBITSET

Source/Runtime/MassEntity/Public/MassElement.h, строка 220 · prototype

```
UE::Mass::DECLARE_NEWTYPEBITSET(FChunkFragmentBitSet,FMassChunkFragment,EElementType::ChunkFragment)
```

[Одноимённые определения макроса](macros.md#macro-345)

<a id="sym-1460056"></a>

## UE::Mass::DECLARE_NEWTYPEBITSET

Source/Runtime/MassEntity/Public/MassElement.h, строка 221 · prototype

```
UE::Mass::DECLARE_NEWTYPEBITSET(FSharedFragmentBitSet,FMassSharedFragment,EElementType::SharedFragment)
```

[Одноимённые определения макроса](macros.md#macro-345)

<a id="sym-1460057"></a>

## UE::Mass::DECLARE_NEWTYPEBITSET

Source/Runtime/MassEntity/Public/MassElement.h, строка 222 · prototype

```
UE::Mass::DECLARE_NEWTYPEBITSET(FConstSharedFragmentBitSet,FMassConstSharedFragment,EElementType::ConstSharedFragment)
```

[Одноимённые определения макроса](macros.md#macro-345)

<a id="sym-1460058"></a>

## UE::Mass::FEntityBuilder::FEntityBuilder

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 63 · prototype

```
UE_API UE::Mass::FEntityBuilder::FEntityBuilder(FMassEntityManager & InEntityManager)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458682)

Комментарий исходника

```
Constructs a FEntityBuilder using a reference to a FMassEntityManager.
```

<a id="sym-1460059"></a>

## UE::Mass::FEntityBuilder::FEntityBuilder

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 66 · prototype

```
UE_API UE::Mass::FEntityBuilder::FEntityBuilder(const TSharedRef<FMassEntityManager> & InEntityManager)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458683)

Комментарий исходника

```
Constructs a FEntityBuilder using a shared reference to a FMassEntityManager.
```

<a id="sym-1460060"></a>

## UE::Mass::FEntityBuilder::FEntityBuilder

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 69 · prototype

```
UE_API UE::Mass::FEntityBuilder::FEntityBuilder(const FEntityBuilder & Other)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458684)

Комментарий исходника

```
Copy constructor - copies-create a new instance that represents a new entity and does not carry over reserved handle.
```

<a id="sym-1460061"></a>

## UE::Mass::FEntityBuilder::operator =

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 72 · prototype

```
UE_API FEntityBuilder & UE::Mass::FEntityBuilder::operator =(const FEntityBuilder & Other)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458685)

Комментарий исходника

```
Assignment operator - copies represent new entities, with no carryover of reserved handle from the original.
```

<a id="sym-1460062"></a>

## UE::Mass::FEntityBuilder::operator =

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 75 · prototype

```
UE_API FEntityBuilder & UE::Mass::FEntityBuilder::operator =(FEntityBuilder && Other)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458686)

Комментарий исходника

```
Move assignment operator - moves over all the data from Other, including the internal state (like whether the entity handle has already been reserved)
```

<a id="sym-1460063"></a>

## UE::Mass::FEntityBuilder::~FEntityBuilder

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 78 · prototype

```
UE_API UE::Mass::FEntityBuilder::~FEntityBuilder()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458687)

Комментарий исходника

```
Destructor - automatically commits entity creation if not explicitly aborted or committed beforehand.
```

<a id="sym-1460064"></a>

## UE::Mass::FEntityBuilder::Make

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 81 · prototype

```
UE_API FEntityBuilder UE::Mass::FEntityBuilder::Make(const TSharedRef<FMassEntityManager> & InEntityManager,const FMassArchetypeCompositionDescriptor & Composition,TConstArrayView<FInstancedStruct> InitialFragmentValues={} ,TConstArrayView<FConstSharedStruct> ConstSharedFragments={} ,TConstArrayView<FSharedStruct> SharedFragments={})
```

[Разбор связанной реализации](symbols-1459.md#sym-1458688)

Комментарий исходника

```
Creates an instance of FEntityBuilder and populates it with provided data
```

<a id="sym-1460065"></a>

## UE::Mass::FEntityBuilder::Make

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 88 · prototype

```
UE_API FEntityBuilder UE::Mass::FEntityBuilder::Make(const TSharedRef<FMassEntityManager> & InEntityManager,const FMassArchetypeCompositionDescriptor & Composition,TArray<FInstancedStruct> && InitialFragmentValues,TArray<FConstSharedStruct> && ConstSharedFragments,TArray<FSharedStruct> && SharedFragments)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458689)

Комментарий исходника

```
Creates an instance of FEntityBuilder and populates it with provided data, using move-semantics on said data
```

<a id="sym-1460066"></a>

## UE::Mass::FEntityBuilder::SetForceDeferredCommit

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 98 · prototype

```
FEntityBuilder & UE::Mass::FEntityBuilder::SetForceDeferredCommit(bool bNewValue)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460121)

Комментарий исходника

```
Configured given EntityBuilder instance's commit behavior. Using `true` will result in all Commit calls
resulting in issuing Mass commands, regardless of EntityManager.IsProcessing() value.
```

<a id="sym-1460067"></a>

## UE::Mass::FEntityBuilder::Commit

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 104 · prototype

```
UE_API FMassEntityHandle UE::Mass::FEntityBuilder::Commit()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458690)

Комментарий исходника

```
Finalizes the creation of the entity with the specified fragments and configurations.
Note that this function needs to be called manually, no automated entity creation will take place upon builder's destruction.
```

<a id="sym-1460068"></a>

## UE::Mass::FEntityBuilder::CommitAndReprepare

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 111 · prototype

```
UE_API FMassEntityHandle UE::Mass::FEntityBuilder::CommitAndReprepare()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458693)

Комментарий исходника

```
A wrapper for "Commit" call that, once that's done, prepares the builder for another commit, forgetting the
handle for the entity just created, and reverting the state back to "ReadyToCommit"
@see Commit
```

<a id="sym-1460069"></a>

## UE::Mass::FEntityBuilder::Reprepare

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 114 · prototype

```
UE_API void UE::Mass::FEntityBuilder::Reprepare()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458694)

Комментарий исходника

```
if the builder is in "Committed" state it will roll back to ReadyToSubmit and reset the stored entity handle
```

<a id="sym-1460070"></a>

## UE::Mass::FEntityBuilder::Reset

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 120 · prototype

```
UE_API void UE::Mass::FEntityBuilder::Reset(const bool bReleaseEntityHandleIfReserved=true)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458695)

Комментарий исходника

```
Resets the builder to its initial state, discarding all previous entity configurations.
@param bReleaseEntityHandleIfReserved configures what to do with the reserved entity handle, if it's valid.
```

<a id="sym-1460071"></a>

## UE::Mass::FEntityBuilder::SetReservedEntityHandle

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 128 · prototype

```
UE_API bool UE::Mass::FEntityBuilder::SetReservedEntityHandle(const FMassEntityHandle ReservedEntityHandle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458696)

Комментарий исходника

```
Stores ReservedEntityHandle as the cached EntityHandle. The ReservedEntityHandle is expected to be valid
and represent a reserved entity. These expectations will be checked via ensures.
If the existing EntityHandle also represents a valid, reserved entity, that handle will be released.
@return whether the ReservedEntityHandle has been stored.
```

<a id="sym-1460072"></a>

## UE::Mass::FEntityBuilder::AppendDataFromEntity

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 135 · prototype

```
UE_API bool UE::Mass::FEntityBuilder::AppendDataFromEntity(const FMassEntityHandle SourceEntityHandle,EIncludeSparseElements IncludeSparseElements=EIncludeSparseElements::Yes)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458697)

Комментарий исходника

```
Appends all element types and values stored by the entity indicated by SourceEntityHandle.
@param SourceEntityHandle valid handle for a fully constructed, built entity.
@return whether the operation was successful
```

<a id="sym-1460073"></a>

## UE::Mass::FEntityBuilder::CopyDataFromEntity

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 142 · prototype

```
UE_API bool UE::Mass::FEntityBuilder::CopyDataFromEntity(const FMassEntityHandle SourceEntityHandle,EIncludeSparseElements IncludeSparseElements=EIncludeSparseElements::Yes)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458699)

Комментарий исходника

```
Copies all element types and values stored by the entity indicated by SourceEntityHandle. Any existing builder data will be overridden
@param SourceEntityHandle valid handle for a fully constructed, built entity.
@return whether the operation was successful
```

<a id="sym-1460074"></a>

## UE::Mass::FEntityBuilder::Add_GetRef

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 152 · prototype

```
T & UE::Mass::FEntityBuilder::Add_GetRef(TArgs &&...InArgs)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460112)

Комментарий исходника

```
Adds a fragment of type T to the entity and returns a reference to it, constructing it with the provided arguments.
The function will assert if an element of type T already exists.
@param T - The type of fragment to add.
@param InArgs - Constructor arguments for initializing the fragment.
@return A reference to the added fragment.
```

<a id="sym-1460075"></a>

## UE::Mass::FEntityBuilder::GetOrCreate

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 160 · prototype

```
T & UE::Mass::FEntityBuilder::GetOrCreate(TArgs &&...InArgs)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460113)

Комментарий исходника

```
Adds a fragment of type T to the entity and returns a reference to it, constructing it with the provided arguments.
If a fragment of the given type already exists then it will be overriden and its reference returned.
@return A reference to the added fragment.
```

<a id="sym-1460076"></a>

## UE::Mass::FEntityBuilder::Add

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 167 · prototype

```
FEntityBuilder & UE::Mass::FEntityBuilder::Add()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1461.md#sym-1460109) · [вариант 2](symbols-1461.md#sym-1460110)

Комментарий исходника

```
Adds a tag of type T to the entity.
@return Reference to this FEntityBuilder for method chaining.
```

<a id="sym-1460077"></a>

## UE::Mass::FEntityBuilder::Add

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 174 · prototype

```
FEntityBuilder & UE::Mass::FEntityBuilder::Add()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1461.md#sym-1460109) · [вариант 2](symbols-1461.md#sym-1460110)

Комментарий исходника

```
Adds a chunk fragment of type T to the entity.
@return Reference to this FEntityBuilder for method chaining.
```

<a id="sym-1460078"></a>

## UE::Mass::FEntityBuilder::Add

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 181 · prototype

```
FEntityBuilder & UE::Mass::FEntityBuilder::Add(TArgs &&...InArgs)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460111)

Комментарий исходника

```
Adds a fragment of type T to the entity, constructing it with the provided arguments.
@return Reference to this FEntityBuilder for method chaining.
```

<a id="sym-1460079"></a>

## UE::Mass::FEntityBuilder::Add

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 186 · prototype

```
UE_API FEntityBuilder & UE::Mass::FEntityBuilder::Add(const FInstancedStruct & ElementInstance)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458709)

Комментарий исходника

```
Adds a fragment instance to the Entity Builder, treating the contents according to its type
```

<a id="sym-1460080"></a>

## UE::Mass::FEntityBuilder::Add

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 187 · prototype

```
UE_API FEntityBuilder & UE::Mass::FEntityBuilder::Add(FInstancedStruct && ElementInstance)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458710)

<a id="sym-1460081"></a>

## UE::Mass::FEntityBuilder::Add

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 190 · prototype

```
UE_API FEntityBuilder & UE::Mass::FEntityBuilder::Add(TNotNull<const UScriptStruct * > ElementType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458711)

Комментарий исходника

```
Adds the ElementType to the target archetype's composition
```

<a id="sym-1460082"></a>

## UE::Mass::FEntityBuilder::AddRelation

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 205 · prototype

```
UE_API FEntityBuilder & UE::Mass::FEntityBuilder::AddRelation(UE::Mass::FTypeHandle RelationTypeHandle,FMassEntityHandle OtherEntity,Relations::ERelationRole InputEntityRole=Relations::ERelationRole::Object)
```

Комментарий исходника

```
Adds information about a specific relation instance to be added once the entity gets created.
The function will simply store the information without any checks for validity or duplication.
If you want to override existing relation data call ForEachRelation.
```

<a id="sym-1460083"></a>

## UE::Mass::FEntityBuilder::AddRelation

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 209 · prototype

```
FEntityBuilder & UE::Mass::FEntityBuilder::AddRelation(FMassEntityHandle OtherEntity,Relations::ERelationRole InputEntityRole=Relations::ERelationRole::Object)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460115)

Комментарий исходника

```
templated helper function for calling the other AddRelation function
```

<a id="sym-1460084"></a>

## UE::Mass::FEntityBuilder::ForEachRelation

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 217 · prototype

```
UE_API void UE::Mass::FEntityBuilder::ForEachRelation(const TFunctionRef<bool (FPendingRelationParams &)> & Operator)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458713)

Комментарий исходника

```
Calls the provided Operator function for every stored pending relation data instance.
The return value of the Operator is used to determine whether the relation data instance
should be kept (meaning: return `false` for each element you want to remove).
The potential element removal is stable.
```

<a id="sym-1460085"></a>

## UE::Mass::FEntityBuilder::Find

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 225 · prototype

```
T * UE::Mass::FEntityBuilder::Find()
```

[Разбор связанной реализации](symbols-1461.md#sym-1460114)

Комментарий исходника

```
Finds and retrieves a pointer to a fragment of type T if it exists.
@param T - The type of fragment to find.
@return Pointer to the fragment, or nullptr if it does not exist.
```

<a id="sym-1460086"></a>

## UE::Mass::FEntityBuilder::ConfigureArchetypeCreation

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 232 · prototype

```
void UE::Mass::FEntityBuilder::ConfigureArchetypeCreation(const FMassArchetypeCreationParams & InCreationParams)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460120)

Комментарий исходника

```
Advanced functionality. Can be used to provide additional parameters that will be used to
create the entity's target archetype. Note that these parameters will take effect only if
the target archetype doesn't exist yet.
```

<a id="sym-1460087"></a>

## UE::Mass::FEntityBuilder::GetEntityHandle

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 235 · prototype

```
UE_API FMassEntityHandle UE::Mass::FEntityBuilder::GetEntityHandle() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458700)

Комментарий исходника

```
Converts the builder to a FMassEntityHandle, reserving the entity handle if not already committed.
```

<a id="sym-1460088"></a>

## UE::Mass::FEntityBuilder::GetArchetypeHandle

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 237 · prototype

```
UE_API FMassArchetypeHandle UE::Mass::FEntityBuilder::GetArchetypeHandle()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458705)

<a id="sym-1460089"></a>

## UE::Mass::FEntityBuilder::IsValid

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 240 · prototype

```
bool UE::Mass::FEntityBuilder::IsValid() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460116)

Комментарий исходника

```
Checks whether the builder is in a valid, expected state
```

<a id="sym-1460090"></a>

## UE::Mass::FEntityBuilder::HasReservedEntityHandle

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 243 · prototype

```
bool UE::Mass::FEntityBuilder::HasReservedEntityHandle() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460117)

Комментарий исходника

```
@return whether the builder has an entity handle reserved and the data has not been committed yet
```

<a id="sym-1460091"></a>

## UE::Mass::FEntityBuilder::IsCommitted

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 246 · prototype

```
bool UE::Mass::FEntityBuilder::IsCommitted() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460118)

Комментарий исходника

```
@return whether the builder has already committed the data
```

<a id="sym-1460092"></a>

## UE::Mass::FEntityBuilder::GetEntityManager

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 249 · prototype

```
TSharedRef<FMassEntityManager> UE::Mass::FEntityBuilder::GetEntityManager()
```

[Разбор связанной реализации](symbols-1461.md#sym-1460119)

Комментарий исходника

```
@return the EntityManager instance this entity builder is working for
```

<a id="sym-1460093"></a>

## UE::Mass::FEntityBuilder::GetDefaultValueOfForceDeferredCommit

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 252 · prototype

```
UE_API bool UE::Mass::FEntityBuilder::GetDefaultValueOfForceDeferredCommit()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458714)

Комментарий исходника

```
Retrieves the default value used to initialize EntityBuilder.bForceDeferred
```

<a id="sym-1460094"></a>

## UE::Mass::FEntityBuilder::CacheSharedFragmentValue

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 257 · prototype

```
UE_API void UE::Mass::FEntityBuilder::CacheSharedFragmentValue()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458706)

<a id="sym-1460095"></a>

## UE::Mass::FEntityBuilder::CacheArchetypeHandle

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 258 · prototype

```
UE_API void UE::Mass::FEntityBuilder::CacheArchetypeHandle()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458703)

<a id="sym-1460096"></a>

## UE::Mass::FEntityBuilder::InvalidateCachedData

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 259 · prototype

```
UE_API void UE::Mass::FEntityBuilder::InvalidateCachedData()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458704)

<a id="sym-1460097"></a>

## UE::Mass::FEntityBuilder::FStructInstanceFindingPredicate::operator ()

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 264 · function

```
bool UE::Mass::FEntityBuilder::FStructInstanceFindingPredicate::operator ()(const TInstancedStruct & Instance) const
```

AST · строки 264–267

```
266 Возвращает Instance.GetScriptStruct() == SearchedType
```

<a id="sym-1460098"></a>

## UE::Mass::FEntityBuilder::AddInternal

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 273 · prototype

```
FEntityBuilder & UE::Mass::FEntityBuilder::AddInternal(TInstancedStruct && ElementInstance)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458708)

<a id="sym-1460099"></a>

## UE::Mass::FEntityBuilder::HandleTypeInstance

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 276 · prototype

```
bool UE::Mass::FEntityBuilder::HandleTypeInstance(const UScriptStruct * Type,TArray<FInstancedStruct> * & OutTargetContainer,bool & bOutAlreadyInComposition)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458707)

<a id="sym-1460100"></a>

## UE::Mass::FEntityBuilder::GetInstancedStructContainerInternal

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 290 · function

```
TArray<FInstancedStruct> & UE::Mass::FEntityBuilder::GetInstancedStructContainerInternal()
```

Границы Ctags · строки 290–293

```
292 Возвращает Fragments
```

<a id="sym-1460101"></a>

## UE::Mass::FEntityBuilder::GetInstancedStructContainerInternal

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 296 · function

```
TArray<FInstancedStruct> & UE::Mass::FEntityBuilder::GetInstancedStructContainerInternal()
```

Границы Ctags · строки 296–303

```
301 Вызывает CachedSharedFragmentValues.Reset()
302 Возвращает SharedFragments
```

<a id="sym-1460102"></a>

## UE::Mass::FEntityBuilder::GetInstancedStructContainerInternal

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 306 · function

```
TArray<FInstancedStruct> & UE::Mass::FEntityBuilder::GetInstancedStructContainerInternal()
```

Границы Ctags · строки 306–310

```
308 Вызывает CachedSharedFragmentValues.Reset()
309 Возвращает ConstSharedFragments
```

<a id="sym-1460103"></a>

## UE::Mass::FEntityBuilder::ConditionallyReleaseEntityHandle

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 313 · prototype

```
void UE::Mass::FEntityBuilder::ConditionallyReleaseEntityHandle()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458701)

Комментарий исходника

```
Releases reserved handle if it has not been committed yet
```

<a id="sym-1460104"></a>

## UE::Mass::FEntityBuilder::CacheEntityHandle

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 315 · prototype

```
void UE::Mass::FEntityBuilder::CacheEntityHandle() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458702)

<a id="sym-1460105"></a>

## UE::Mass::FEntityBuilder::CreateEntityImpl

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 317 · prototype

```
void UE::Mass::FEntityBuilder::CreateEntityImpl(FMassEntityManager & EntityManager,FMassEntityHandle EntityHandle,const FMassArchetypeHandle & ArchetypeHandle,const FMassArchetypeSharedFragmentValues & SharedFragmentValues,TConstArrayView<FInstancedStruct> Fragments,TConstArrayView<FPendingRelationParams> RelationsParams,const FMassElementBitSet & CompositionBitSet)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458692)

<a id="sym-1460106"></a>

## UE::Mass::FScopedEntityBuilder::UE_NONCOPYABLE

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 341 · prototype

```
UE::Mass::FScopedEntityBuilder::UE_NONCOPYABLE(FScopedEntityBuilder)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1460107"></a>

## UE::Mass::FScopedEntityBuilder::FScopedEntityBuilder

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 344 · function

```
UE::Mass::FScopedEntityBuilder::FScopedEntityBuilder(TArgs &&...InArgs)
```

AST · строки 344–347

```
345 Инициализирует — : FEntityBuilder(Forward<TArgs>(InArgs)...)
346 Пустое тело функции.
```

<a id="sym-1460108"></a>

## UE::Mass::FScopedEntityBuilder::~FScopedEntityBuilder

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 349 · function

```
UE::Mass::FScopedEntityBuilder::~FScopedEntityBuilder()
```

Передаёт управление Commit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 349–352

```
351 Вызывает Commit()
```

<a id="sym-1460109"></a>

## UE::Mass::FEntityBuilder::Add

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 359 · function

```
FEntityBuilder & UE::Mass::FEntityBuilder::Add()
```

Границы Ctags · строки 359–365

```
361 Вызывает Composition.Add<T>()
362 Записывает в State значение EState::ReadyToCommit
363 Записывает в CachedArchetypeHandle значение FMassArchetypeHandle()
364 Возвращает *this
```

<a id="sym-1460110"></a>

## UE::Mass::FEntityBuilder::Add

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 368 · function

```
FEntityBuilder & UE::Mass::FEntityBuilder::Add()
```

Границы Ctags · строки 368–374

```
370 Вызывает Composition.Add<T>()
371 Записывает в State значение EState::ReadyToCommit
372 Записывает в CachedArchetypeHandle значение FMassArchetypeHandle()
373 Возвращает *this
```

<a id="sym-1460111"></a>

## UE::Mass::FEntityBuilder::Add

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 377 · function

```
FEntityBuilder & UE::Mass::FEntityBuilder::Add(TArgs &&...InArgs)
```

Границы Ctags · строки 377–381

```
379 Вызывает Add_GetRef<T>(InArgs...)
380 Возвращает *this
```

<a id="sym-1460112"></a>

## UE::Mass::FEntityBuilder::Add_GetRef

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 384 · function

```
T & UE::Mass::FEntityBuilder::Add_GetRef(TArgs &&...InArgs)
```

Границы Ctags · строки 384–398

```
386 Записывает в State значение EState::ReadyToCommit
388 Если (ensureMsgf(Composition.GetElementsBitSet().Contains<T>() == false, TEXT("Element of type %s has already been added"), *T::StaticStruct()->GetName()))
390   Вызывает Composition.GetElementsBitSet().Add<T>()
391   Записывает в CachedArchetypeHandle значение FMassArchetypeHandle()
393   Возвращает GetInstancedStructContainerInternal<T>().Add_GetRef(FInstancedStruct::Make<T>(InArgs...)).template GetMutable<T>()
396 Возвращает GetInstancedStructContainerInternal<T>().FindByPredicate(FStructInstanceFindingPredicate{T::StaticStruct()}) ->template GetMutable<T>()
```

<a id="sym-1460113"></a>

## UE::Mass::FEntityBuilder::GetOrCreate

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 401 · function

```
T & UE::Mass::FEntityBuilder::GetOrCreate(TArgs &&...InArgs)
```

Границы Ctags · строки 401–423

```
403 Записывает в State значение EState::ReadyToCommit
405 Объявляет — FInstancedStruct* ElementFound = nullptr;
406 Если (Composition.GetElementsBitSet().Contains<T>())
409   Записывает в ElementFound значение GetInstancedStructContainerInternal<T>().FindByPredicate(FStructInstanceFindingPredicate{T::StaticStruct()})
411   Вызывает checkf(ElementFound, TEXT("We expect the element to be found since we already tested the Composition"))
412   Записывает в ElementFound->GetMutable<T>() значение T(InArgs...)
414 Иначе
416   Вызывает Composition.GetElementsBitSet().Add<T>()
417   Записывает в CachedArchetypeHandle значение FMassArchetypeHandle()
419   Записывает в ElementFound значение &GetInstancedStructContainerInternal<T>().Add_GetRef(FInstancedStruct::Make<T>(InArgs...))
422 Возвращает ElementFound->GetMutable<T>()
```

<a id="sym-1460114"></a>

## UE::Mass::FEntityBuilder::Find

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 426 · function

```
T * UE::Mass::FEntityBuilder::Find()
```

AST · строки 426–437

```
428 Если (Composition.GetElementsBitSet().Contains<T>())
430   Объявляет — FInstancedStruct* ElementFound = GetInstancedStructContainerInternal<T>().FindByPredicate(FStructInstanceFindingPredicate{T::StaticStruct()});
432   Вызывает checkf(ElementFound, TEXT("We expect the element to be found since we already tested the Composition"))
433   Возвращает ElementFound->GetMutablePtr<T>()
436 Возвращает nullptr
```

<a id="sym-1460115"></a>

## UE::Mass::FEntityBuilder::AddRelation

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 440 · function

```
FEntityBuilder & UE::Mass::FEntityBuilder::AddRelation(const FMassEntityHandle OtherEntity,const Relations::ERelationRole InputEntityRole)
```

Границы Ctags · строки 440–443

```
442 Возвращает AddRelation(FTypeManager::MakeTypeHandle(T::StaticStruct()), OtherEntity, InputEntityRole)
```

<a id="sym-1460116"></a>

## UE::Mass::FEntityBuilder::IsValid

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 445 · function

```
bool UE::Mass::FEntityBuilder::IsValid() const
```

Результат определяет оператор != для левого операнда State и правого операнда EState::Invalid.

AST · строки 445–448

```
447 Возвращает State != EState::Invalid
```

<a id="sym-1460117"></a>

## UE::Mass::FEntityBuilder::HasReservedEntityHandle

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 450 · function

```
bool UE::Mass::FEntityBuilder::HasReservedEntityHandle() const
```

AST · строки 450–453

```
452 Возвращает State != EState::Committed && EntityHandle.IsValid()
```

<a id="sym-1460118"></a>

## UE::Mass::FEntityBuilder::IsCommitted

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 455 · function

```
bool UE::Mass::FEntityBuilder::IsCommitted() const
```

Результат определяет оператор == для левого операнда State и правого операнда EState::Committed.

AST · строки 455–458

```
457 Возвращает State == EState::Committed
```

<a id="sym-1460119"></a>

## UE::Mass::FEntityBuilder::GetEntityManager

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 460 · function

```
TSharedRef<FMassEntityManager> UE::Mass::FEntityBuilder::GetEntityManager()
```

AST · строки 460–463

```
462 Возвращает EntityManager
```

<a id="sym-1460120"></a>

## UE::Mass::FEntityBuilder::ConfigureArchetypeCreation

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 465 · function

```
void UE::Mass::FEntityBuilder::ConfigureArchetypeCreation(const FMassArchetypeCreationParams & InCreationParams)
```

Выполняет присваивание ArchetypeCreationParams из InCreationParams. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 465–468

```
467 Записывает в ArchetypeCreationParams значение InCreationParams
```

<a id="sym-1460121"></a>

## UE::Mass::FEntityBuilder::SetForceDeferredCommit

Source/Runtime/MassEntity/Public/MassEntityBuilder.h, строка 470 · function

```
FEntityBuilder & UE::Mass::FEntityBuilder::SetForceDeferredCommit(const bool bNewValue)
```

Границы Ctags · строки 470–474

```
472 Записывает в bForceDeferred значение bNewValue
473 Возвращает *this
```

<a id="sym-1460122"></a>

## UE::Mass::FEntityCollection::FEntityCollection

Source/Runtime/MassEntity/Public/MassEntityCollection.h, строка 27 · prototype

```
UE::Mass::FEntityCollection::FEntityCollection()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1460123"></a>

## UE::Mass::FEntityCollection::FEntityCollection

Source/Runtime/MassEntity/Public/MassEntityCollection.h, строка 33 · prototype

```
UE::Mass::FEntityCollection::FEntityCollection(FMassArchetypeEntityCollection && InEntityCollection)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458715)

Комментарий исходника

```
The following constructor are equivalent to using the default constructor and subsequently
calling AppendCollection or AppendHandles.
```

<a id="sym-1460124"></a>

## UE::Mass::FEntityCollection::FEntityCollection

Source/Runtime/MassEntity/Public/MassEntityCollection.h, строка 34 · prototype

```
UE::Mass::FEntityCollection::FEntityCollection(const FMassArchetypeEntityCollection & InEntityCollection)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458716)

<a id="sym-1460125"></a>

## UE::Mass::FEntityCollection::FEntityCollection

Source/Runtime/MassEntity/Public/MassEntityCollection.h, строка 35 · prototype

```
UE::Mass::FEntityCollection::FEntityCollection(const TConstArrayView<FMassEntityHandle> InEntityHandles)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458717)

<a id="sym-1460126"></a>

## UE::Mass::FEntityCollection::FEntityCollection

Source/Runtime/MassEntity/Public/MassEntityCollection.h, строка 36 · prototype

```
UE::Mass::FEntityCollection::FEntityCollection(const TConstArrayView<FMassEntityHandle> InEntityHandles,FMassArchetypeEntityCollection && InEntityCollection)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458718)

<a id="sym-1460127"></a>

## UE::Mass::FEntityCollection::AppendHandles

Source/Runtime/MassEntity/Public/MassEntityCollection.h, строка 44 · prototype

```
void UE::Mass::FEntityCollection::AppendHandles(TConstArrayView<FMassEntityHandle> Handles)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458720)

Комментарий исходника

```
Appends Handles to stored EntityHandles. Results in marking cached FMassArchetypeEntityCollection as dirty.
```

<a id="sym-1460128"></a>

## UE::Mass::FEntityCollection::AppendHandles

Source/Runtime/MassEntity/Public/MassEntityCollection.h, строка 53 · prototype

```
void UE::Mass::FEntityCollection::AppendHandles(TConstArrayView<FMassEntityHandle> Handles,FMassArchetypeEntityCollection && InEntityCollection)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458721)

Комментарий исходника

```
Appends Handles to stored EntityHandles.
The second parameter is relevant if, at the moment of calling, the cached FMassArchetypeEntityCollection instances
are in sync with stored entity handles (meaning all entities stored in EntityHandles are also captured by one of
FMassArchetypeEntityCollection). If that's the case then the InEntityCollection gets stored along with
existing collections. Otherwise, InEntityCollection will be ignored.
```

<a id="sym-1460129"></a>

## UE::Mass::FEntityCollection::AppendHandles

Source/Runtime/MassEntity/Public/MassEntityCollection.h, строка 58 · prototype

```
void UE::Mass::FEntityCollection::AppendHandles(TArray<FMassEntityHandle> && Handles)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458722)

Комментарий исходника

```
Appends Handles to stored EntityHandles. Results in marking cached FMassArchetypeEntityCollection as dirty.
```

<a id="sym-1460130"></a>

## UE::Mass::FEntityCollection::AddHandle

Source/Runtime/MassEntity/Public/MassEntityCollection.h, строка 63 · prototype

```
void UE::Mass::FEntityCollection::AddHandle(FMassEntityHandle Handle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458723)

Комментарий исходника

```
Appends the Handle to stored EntityHandles. Results in marking cached FMassArchetypeEntityCollection as dirty.
```

<a id="sym-1460131"></a>

## UE::Mass::FEntityCollection::AppendCollection

Source/Runtime/MassEntity/Public/MassEntityCollection.h, строка 71 · function

```
requires std::is_same_v<typename TDecay<T>::Type,FMassArchetypeEntityCollection> void UE::Mass::FEntityCollection::AppendCollection(T && InEntityCollection)
```

AST · строки 71–83

```
73 Если (UNLIKELY(InEntityCollection.IsEmpty()))
75   Завершает вызов без значения
78 Объявляет — const bool bWasEmpty = EntityHandles.IsEmpty();
79 Если (InEntityCollection.ExportEntityHandles(EntityHandles))
81   Вызывает ConditionallyStoreCollection(bWasEmpty, Forward<T>(InEntityCollection))
```

<a id="sym-1460132"></a>

## UE::Mass::FEntityCollection::UpdateAndRemoveDuplicates

Source/Runtime/MassEntity/Public/MassEntityCollection.h, строка 96 · prototype

```
bool UE::Mass::FEntityCollection::UpdateAndRemoveDuplicates(const FMassEntityManager & EntityManager,bool bForceOperation=false)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458724)

Комментарий исходника

```
Results in duplicate handles being removed from EntityHandles, the cached collections being up-to-date
and CollectionCreationDuplicatesHandling being set to FMassArchetypeEntityCollection::NoDuplicates

@param bForceOperation by default the entity handles will be re-exported only if
CollectionCreationDuplicatesHandling == FMassArchetypeEntityCollection::FoldDuplicates
(which means we cannot rule out that there are duplicates). Using bForceOperation = true
will perform the operation regardless.

@return whether any duplicates were detected
```

<a id="sym-1460133"></a>

## UE::Mass::FEntityCollection::MarkDirty

Source/Runtime/MassEntity/Public/MassEntityCollection.h, строка 101 · function

```
void UE::Mass::FEntityCollection::MarkDirty()
```

Передаёт управление CachedCollections.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает CachedCollections.Reset()
```

<a id="sym-1460134"></a>

## UE::Mass::FEntityCollection::IsEmpty

Source/Runtime/MassEntity/Public/MassEntityCollection.h, строка 106 · function

```
bool UE::Mass::FEntityCollection::IsEmpty() const
```

AST · строки 106–110

```
108 Вызывает ensureMsgf(!(EntityHandles.Num() == 0 && CachedCollections.Num() != 0), TEXT("Stored entity array is empty while there are stored collections. This is unexpected."))
109 Возвращает EntityHandles.IsEmpty()
```

<a id="sym-1460135"></a>

## UE::Mass::FEntityCollection::IsUpToDate

Source/Runtime/MassEntity/Public/MassEntityCollection.h, строка 117 · prototype

```
bool UE::Mass::FEntityCollection::IsUpToDate() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458725)

Комментарий исходника

```
Checks if cached collection data is up to date
If CachedCollections are not up-to-date we reset them to cache the information (and make the subsequent tests cheaper)
Note that, depending on the contents, the test might be non-trivial. Use responsibly.
```

<a id="sym-1460136"></a>

## UE::Mass::FEntityCollection::GetEntityHandlesView

Source/Runtime/MassEntity/Public/MassEntityCollection.h, строка 122 · function

```
TConstArrayView<FMassEntityHandle> UE::Mass::FEntityCollection::GetEntityHandlesView() const
```

AST · строки 122–125

```
124 Возвращает EntityHandles
```

<a id="sym-1460137"></a>

## UE::Mass::FEntityCollection::GetCachedPerArchetypeCollections

Source/Runtime/MassEntity/Public/MassEntityCollection.h, строка 131 · function

```
TConstArrayView<FMassArchetypeEntityCollection> UE::Mass::FEntityCollection::GetCachedPerArchetypeCollections() const
```

AST · строки 131–134

```
133 Возвращает CachedCollections
```

<a id="sym-1460138"></a>

## UE::Mass::FEntityCollection::GetUpToDatePerArchetypeCollections

Source/Runtime/MassEntity/Public/MassEntityCollection.h, строка 140 · function

```
TConstArrayView<FMassArchetypeEntityCollection> UE::Mass::FEntityCollection::GetUpToDatePerArchetypeCollections(const FMassEntityManager & EntityManager) const
```

AST · строки 140–144

```
142 Вызывает ConditionallyUpdate(EntityManager)
143 Возвращает CachedCollections
```

<a id="sym-1460139"></a>

## UE::Mass::FEntityCollection::ConsumeArchetypeCollections

Source/Runtime/MassEntity/Public/MassEntityCollection.h, строка 149 · function

```
TArray<FMassArchetypeEntityCollection> UE::Mass::FEntityCollection::ConsumeArchetypeCollections(const FMassEntityManager & EntityManager)
```

AST · строки 149–153

```
151 Вызывает ConditionallyUpdate(EntityManager)
152 Возвращает MoveTemp(CachedCollections)
```

<a id="sym-1460140"></a>

## UE::Mass::FEntityCollection::ConditionallyStoreCollection

Source/Runtime/MassEntity/Public/MassEntityCollection.h, строка 157 · function

```
requires std::is_same_v<typename TDecay<T>::Type,FMassArchetypeEntityCollection> void UE::Mass::FEntityCollection::ConditionallyStoreCollection(const bool bWasEmpty,T && InEntityCollection)
```

AST · строки 157–179

```
163 Если (bWasEmpty || !CachedCollections.IsEmpty())
165   Если (!CachedCollections.IsEmpty() && CachedCollections.Last().IsSameArchetype(InEntityCollection))
168     Вызывает CachedCollections.Last().Append(Forward<T>(InEntityCollection))
170   Иначе
172     Вызывает CachedCollections.Emplace(Forward<T>(InEntityCollection))
175 Иначе
177   Вызывает CachedCollections.Reset()
```

<a id="sym-1460141"></a>

## UE::Mass::FEntityCollection::ConditionallyUpdate

Source/Runtime/MassEntity/Public/MassEntityCollection.h, строка 181 · prototype

```
void UE::Mass::FEntityCollection::ConditionallyUpdate(const FMassEntityManager & EntityManager) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458719)

<a id="sym-1460142"></a>

## UE::Mass::IsSparse

Source/Runtime/MassEntity/Public/MassEntityConcepts.h, строка 64 · function

```
bool UE::Mass::IsSparse()
```

AST · строки 64–68

```
66 Объявляет — constexpr bool bIsSparse = CSparse<typename TRemoveReference<T>::Type>;
67 Возвращает bIsSparse
```

<a id="sym-1460143"></a>

## FMassEntityManager::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 103 · prototype

```
FMassEntityManager::DECLARE_MULTICAST_DELEGATE_OneParam(FOnNewArchetypeDelegate,const FMassArchetypeHandle &)
```

Явное объявление · строки 103–103

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNewArchetypeDelegate,const FMassArchetypeHandle &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1460144"></a>

## FMassEntityManager::FScopedProcessing::FScopedProcessing

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 112 · function

```
FMassEntityManager::FScopedProcessing::FScopedProcessing(std::atomic<int32> & InProcessingScopeCount)
```

AST с фрагментами · строки 112–122

```
112 Инициализирует — : ScopedProcessingCount(InProcessingScopeCount)
114 Операция — UE_AUTORTFM_OPEN { ScopedProcessingCount.fetch_add(1, std::memory_order_relaxed); }
118 Вызывает AutoRTFM::PushOnAbortHandler(this, [this] { ScopedProcessingCount.fetch_sub(1, std::memory_order_relaxed); })
```

<a id="sym-1460145"></a>

## FMassEntityManager::FScopedProcessing::FScopedProcessing::__anonb0835b280102

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 119 · function

```
FMassEntityManager::FScopedProcessing::FScopedProcessing::__anonb0835b280102
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [this]
120 Вызывает ScopedProcessingCount.fetch_sub(1, std::memory_order_relaxed)
```

<a id="sym-1460146"></a>

## FMassEntityManager::FScopedProcessing::~FScopedProcessing

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 123 · function

```
FMassEntityManager::FScopedProcessing::~FScopedProcessing()
```

AST с фрагментами · строки 123–130

```
125 Операция — UE_AUTORTFM_OPEN { ScopedProcessingCount.fetch_sub(1, std::memory_order_relaxed); }
129 Вызывает AutoRTFM::PopOnAbortHandler(this)
```

<a id="sym-1460147"></a>

## FMassEntityManager::FMassEntityManager

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 138 · prototype

```
UE_API FMassEntityManager::FMassEntityManager(UObject * InOwner=nullptr)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458738)

<a id="sym-1460148"></a>

## FMassEntityManager::FMassEntityManager

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 139 · prototype

```
FMassEntityManager::FMassEntityManager(const FMassEntityManager & Other)
```

Явное объявление · строки 139–139

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1460149"></a>

## FMassEntityManager::~FMassEntityManager

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 140 · prototype

```
UE_API FMassEntityManager::~FMassEntityManager()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458739)

<a id="sym-1460150"></a>

## FMassEntityManager::AddReferencedObjects

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 143 · prototype

```
UE_API void FMassEntityManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458741)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1460151"></a>

## FMassEntityManager::GetReferencerName

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 144 · function

```
FString FMassEntityManager::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMassEntityManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает TEXT("FMassEntityManager")
```

<a id="sym-1460152"></a>

## FMassEntityManager::GetResourceSizeEx

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 149 · prototype

```
UE_API void FMassEntityManager::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458740)

Комментарий исходника

```
End of FGCObject interface
```

<a id="sym-1460153"></a>

## FMassEntityManager::Initialize

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 153 · prototype

```
UE_API void FMassEntityManager::Initialize()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458742)

Комментарий исходника

```
Default to use single threaded implementation
```

<a id="sym-1460154"></a>

## FMassEntityManager::Initialize

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 154 · prototype

```
UE_API void FMassEntityManager::Initialize(const FMassEntityManagerStorageInitParams & InitializationParams)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458745)

<a id="sym-1460155"></a>

## FMassEntityManager::PostInitialize

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 155 · prototype

```
UE_API void FMassEntityManager::PostInitialize()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458746)

<a id="sym-1460156"></a>

## FMassEntityManager::Deinitialize

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 156 · prototype

```
UE_API void FMassEntityManager::Deinitialize()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458747)

<a id="sym-1460157"></a>

## FMassEntityManager::CreateArchetype

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 162 · prototype

```
UE_API FMassArchetypeHandle FMassEntityManager::CreateArchetype(TConstArrayView<const UScriptStruct * > FragmentsAndTagsList,const FMassArchetypeCreationParams & CreationParams=FMassArchetypeCreationParams ())
```

[Разбор связанной реализации](symbols-1459.md#sym-1458749)

Комментарий исходника

```
A special, relaxed but slower version of CreateArchetype functions that allows FragmentAngTagsList to contain 
both fragments and tags.
```

<a id="sym-1460158"></a>

## FMassEntityManager::CreateArchetype

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 172 · prototype

```
UE_API FMassArchetypeHandle FMassEntityManager::CreateArchetype(FMassArchetypeHandle SourceArchetype,TConstArrayView<const UScriptStruct * > FragmentsAndTagsList)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458750)

Комментарий исходника

```
A special, relaxed but slower version of CreateArchetype functions that allows FragmentAngTagsList to contain
both fragments and tags. This version takes an original archetype and copies it layout, then appends any fragments and tags from the
provided list if they're not already in the original archetype.

@param SourceArchetype The archetype where the composition will be copied from.
@param FragmentsAndTagsList The list of fragments and tags to add to the copied composition.
```

<a id="sym-1460159"></a>

## FMassEntityManager::CreateArchetype

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 183 · prototype

```
UE_API FMassArchetypeHandle FMassEntityManager::CreateArchetype(FMassArchetypeHandle SourceArchetype,TConstArrayView<const UScriptStruct * > FragmentsAndTagsList,const FMassArchetypeCreationParams & CreationParams)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458751)

Комментарий исходника

```
A special, relaxed but slower version of CreateArchetype functions that allows FragmentAngTagsList to contain
both fragments and tags. This version takes an original archetype and copies it layout, then appends any fragments and tags from the
provided list if they're not already in the original archetype.

@param SourceArchetype The archetype where the composition will be copied from.
@param FragmentsAndTagsList The list of fragments and tags to add to the copied composition.
@param CreationParams Additional arguments used to create the new archetype.
```

<a id="sym-1460160"></a>

## FMassEntityManager::CreateArchetype

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 193 · prototype

```
UE_API FMassArchetypeHandle FMassEntityManager::CreateArchetype(const FMassArchetypeCompositionDescriptor & Composition,const FMassArchetypeCreationParams & CreationParams=FMassArchetypeCreationParams ())
```

[Разбор связанной реализации](symbols-1459.md#sym-1458756)

Комментарий исходника

```
CreateArchetype from a composition descriptor and initial values

@param Composition of fragment, tag and chunk fragment types
@param CreationParams Parameters used during archetype construction
@return a handle of a new archetype
```

<a id="sym-1460161"></a>

## FMassEntityManager::CreateArchetype

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 202 · prototype

```
UE_API FMassArchetypeHandle FMassEntityManager::CreateArchetype(const FMassElementBitSet & ElementBitSet,const FMassArchetypeCreationParams & CreationParams=FMassArchetypeCreationParams ())
```

[Разбор связанной реализации](symbols-1459.md#sym-1458757)

Комментарий исходника

```
CreateArchetype from a mass element bitset and initial values

@param ElementBitSet Bitset of fragment, tag and chunk fragment types
@param CreationParams Parameters used during archetype construction
@return a handle of a new archetype
```

<a id="sym-1460162"></a>

## FMassEntityManager::CreateArchetype

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 214 · prototype

```
UE_API FMassArchetypeHandle FMassEntityManager::CreateArchetype(const TSharedPtr<FMassArchetypeData> & SourceArchetype,const FMassFragmentBitSet & InFragments)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458752)

Комментарий исходника

```
Creates an archetype like SourceArchetype + InFragments.
 @param SourceArchetype the archetype used to initially populate the list of fragments of the archetype being created.
 @param InFragments list of unique fragments to add to fragments fetched from SourceArchetype. Note that
  adding an empty list is not supported and doing so will result in failing a `check`
 @return a handle of a new archetype
 @note it's caller's responsibility to ensure that NewFragmentList is not empty and contains only fragment
  types that SourceArchetype doesn't already have. If the caller cannot guarantee it use of AddFragment functions
  family is recommended.
```

<a id="sym-1460163"></a>

## FMassEntityManager::CreateArchetype

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 227 · prototype

```
UE_API FMassArchetypeHandle FMassEntityManager::CreateArchetype(const TSharedPtr<FMassArchetypeData> & SourceArchetype,const FMassFragmentBitSet & InFragments,const FMassArchetypeCreationParams & CreationParams)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458753)

Комментарий исходника

```
Creates an archetype like SourceArchetype + InFragments. 
 @param SourceArchetype the archetype used to initially populate the list of fragments of the archetype being created. 
 @param InFragments list of unique fragments to add to fragments fetched from SourceArchetype. Note that 
  adding an empty list is not supported and doing so will result in failing a `check`
 @param CreationParams Parameters used during archetype construction
 @return a handle of a new archetype
 @note it's caller's responsibility to ensure that NewFragmentList is not empty and contains only fragment
  types that SourceArchetype doesn't already have. If the caller cannot guarantee it use of AddFragment functions
  family is recommended.
```

<a id="sym-1460164"></a>

## FMassEntityManager::GetOrCreateSuitableArchetype

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 237 · prototype

```
UE_API FMassArchetypeHandle FMassEntityManager::GetOrCreateSuitableArchetype(const FMassArchetypeHandle & ArchetypeHandle,const FMassSharedFragmentBitSet & SharedFragmentBitSet,const FMassConstSharedFragmentBitSet & ConstSharedFragmentBitSet,const FMassArchetypeCreationParams & CreationParams=FMassArchetypeCreationParams ())
```

[Разбор связанной реализации](symbols-1459.md#sym-1458754)

Комментарий исходника

```
A helper function to be used when creating entities with shared fragments provided, or when adding shared fragments
to existing entities
@param ArchetypeHandle that's the assumed target archetype. But we'll be making sure its composition matches SharedFragmentsBitSet
@param SharedFragmentBitSet indicates which shared fragments we want the target archetype to have. If ArchetypeHandle 
doesn't have these a new archetype will be created.
```

<a id="sym-1460165"></a>

## FMassEntityManager::GetOrCreateSuitableArchetype

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 242 · prototype

```
UE_API FMassArchetypeHandle FMassEntityManager::GetOrCreateSuitableArchetype(const FMassArchetypeHandle & ArchetypeHandle,const FMassElementBitSet & SharedElementsBitSet,const FMassArchetypeCreationParams & CreationParams=FMassArchetypeCreationParams ())
```

[Разбор связанной реализации](symbols-1459.md#sym-1458755)

<a id="sym-1460166"></a>

## FMassEntityManager::GetArchetypeForEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 247 · prototype

```
UE_API FMassArchetypeHandle FMassEntityManager::GetArchetypeForEntity(FMassEntityHandle EntityHandle) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458762)

Комментарий исходника

```
Fetches the archetype for a given EntityHandle. If EntityHandle is not valid it will still return a handle, just with an invalid archetype
```

<a id="sym-1460167"></a>

## FMassEntityManager::GetArchetypeForEntityUnsafe

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 252 · prototype

```
UE_API FMassArchetypeHandle FMassEntityManager::GetArchetypeForEntityUnsafe(FMassEntityHandle EntityHandle) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458763)

Комментарий исходника

```
Fetches the archetype for a given EntityHandle. Note that it's callers responsibility the given EntityHandle handle is valid.
If you can't ensure that call GetArchetypeForEntity.
```

<a id="sym-1460168"></a>

## FMassEntityManager::GetMatchingArchetypes

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 259 · prototype

```
UE_API void FMassEntityManager::GetMatchingArchetypes(const FMassFragmentRequirements & Requirements,TArray<FMassArchetypeHandle> & OutValidArchetypes) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458764)

Комментарий исходника

```
Searches through all known archetypes and matches them to the provided requirements. All archetypes that pass the requirement check are returned.
@param Requirements The set of fragments and tags that need to be on available in the request form on an archetype before it's added.
@param OutValidArchetypes Archetypes that pass the requirements test are added here.
```

<a id="sym-1460169"></a>

## FMassEntityManager::ForEachArchetypeElementType

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 265 · prototype

```
UE_API void FMassEntityManager::ForEachArchetypeElementType(const FMassArchetypeHandle & ArchetypeHandle,TFunctionRef<bool (const UScriptStruct *)> Function)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458765)

Комментарий исходника

```
Method to iterate on all the element (fragments, tags, etc.) types of an archetype.
Note that sparse elements are not archetype characteristics and therefore not included in this call.
```

<a id="sym-1460170"></a>

## FMassEntityManager::ForEachArchetypeFragmentType

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 268 · prototype

```
UE_API void FMassEntityManager::ForEachArchetypeFragmentType(const FMassArchetypeHandle & ArchetypeHandle,TFunction<void (const UScriptStruct *)> Function)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458766)

Комментарий исходника

```
Method to iterate on all the fragment types of an archetype
```

<a id="sym-1460171"></a>

## FMassEntityManager::ForEachArchetypeChunkEntityList

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 271 · prototype

```
UE_API void FMassEntityManager::ForEachArchetypeChunkEntityList(const FMassArchetypeHandle & ArchetypeHandle,TFunctionRef<void (TConstArrayView<FMassEntityHandle>)> Function)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458767)

Комментарий исходника

```
List all entities in an archetype per chunk.
```

<a id="sym-1460172"></a>

## FMassEntityManager::DoEntityCompaction

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 277 · prototype

```
UE_API void FMassEntityManager::DoEntityCompaction(const double TimeAllowed)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458768)

Комментарий исходника

```
Go through all archetypes and compact entities
@param TimeAllowed to do entity compaction, once it reach that time it will stop and return
```

<a id="sym-1460173"></a>

## FMassEntityManager::CreateEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 284 · prototype

```
UE_API FMassEntityHandle FMassEntityManager::CreateEntity(const FMassArchetypeHandle & ArchetypeHandle,const FMassArchetypeSharedFragmentValues & SharedFragmentValues={})
```

[Разбор связанной реализации](symbols-1459.md#sym-1458769)

Комментарий исходника

```
Creates fully built entity ready to be used by the subsystem
@param ArchetypeHandle you want this entity to be
@param SharedFragmentValues to be associated with the entity
@return FMassEntityHandle id of the newly created entity
```

<a id="sym-1460174"></a>

## FMassEntityManager::CreateEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 291 · prototype

```
UE_API FMassEntityHandle FMassEntityManager::CreateEntity(TConstArrayView<FInstancedStruct> FragmentInstanceList,const FMassArchetypeSharedFragmentValues & SharedFragmentValues={},const FMassArchetypeCreationParams & CreationParams=FMassArchetypeCreationParams ())
```

[Разбор связанной реализации](symbols-1459.md#sym-1458770)

Комментарий исходника

```
Creates fully built entity ready to be used by the subsystem
@param FragmentInstanceList is the fragments to create the entity from and initialize values
@param SharedFragmentValues to be associated with the entity
@return FMassEntityHandle id of the newly created entity
```

<a id="sym-1460175"></a>

## FMassEntityManager::GetOrMakeCreationContext

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 310 · prototype

```
UE_API TSharedRef<FEntityCreationContext> FMassEntityManager::GetOrMakeCreationContext()
```

Комментарий исходника

```
The main use-case for this function is to create a blank FEntityCreationContext and hold on to it while creating 
a bunch of entities (with multiple calls to BatchCreate* and/or BatchBuild*) and modifying them (with mutating batched API)
while not causing multiple Observers to trigger. All the observers will be triggered at one go, once the FEntityCreationContext 
instance gets destroyed.

!Important note: the "Creation Context" is a specialized wrapper for an "Observers Lock" (@see GetOrMakeObserversLock).
As long as the creation context is alive all the operations will be assumed to affect the newly created entities.
The consequence of that is operations performed on already existing entities won't be tracked, as long
as the creation context is alive.
Note that you can hold a FMassObserverManager::FObserverLock instance while the creation lock gets destroyed, the
observers lock is a lower-level concept than the creation context.

@return the existing (if valid) or a newly created creation context
```

<a id="sym-1460176"></a>

## FMassEntityManager::GetOrMakeObserversLock

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 323 · prototype

```
TSharedRef<UE::Mass::ObserverManager::FObserverLock> FMassEntityManager::GetOrMakeObserversLock()
```

Комментарий исходника

```
Fetches the observers lock (as hosted by FMassObserverManager). If one is not currently active,
one will be created. While the lock is active all the observers notifications are suspended, and
will be sent out when FMassObserverManager::FObserverLock instance gets destroyed.
Locking observers needs to be used when entities are being configured with multiple operations,
and we want observers to be triggered only once all the operations are executed.

Note that while the observers are locked we're unable to send "Remove" notifications, so once
the lock is released and the observers get notified, the data being removed won't be available anymore
(which is a difference in behavior as compared to removal notifications while the observers are not locked).
```

<a id="sym-1460177"></a>

## FMassEntityManager::BatchCreateReservedEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 331 · prototype

```
UE_API TSharedRef<FEntityCreationContext> FMassEntityManager::BatchCreateReservedEntities(const FMassArchetypeHandle & ArchetypeHandle,const FMassArchetypeSharedFragmentValues & SharedFragmentValues,TConstArrayView<FMassEntityHandle> ReservedEntities)
```

Комментарий исходника

```
A version of CreateEntity that's creating a number of entities (Count) in one go
@param ArchetypeHandle you want this entity to be
@param SharedFragmentValues to be associated with the entities
@param ReservedEntities a list of reserved entities that have not yet been assigned to an archetype.
@return a creation context that will notify all the interested observers about newly created fragments once the context is released
```

<a id="sym-1460178"></a>

## FMassEntityManager::BatchCreateReservedEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 333 · function

```
TSharedRef<FEntityCreationContext> FMassEntityManager::BatchCreateReservedEntities(const FMassArchetypeHandle & ArchetypeHandle,TConstArrayView<FMassEntityHandle> OutEntities)
```

AST · строки 333–337

```
336 Возвращает BatchCreateReservedEntities(ArchetypeHandle, FMassArchetypeSharedFragmentValues(), OutEntities)
```

<a id="sym-1460179"></a>

## FMassEntityManager::BatchCreateEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 345 · prototype

```
UE_API TSharedRef<FEntityCreationContext> FMassEntityManager::BatchCreateEntities(const FMassArchetypeHandle & ArchetypeHandle,const FMassArchetypeSharedFragmentValues & SharedFragmentValues,const int32 Count,TArray<FMassEntityHandle> & InOutEntities)
```

Комментарий исходника

```
A version of CreateEntity that's creating a number of entities (Count) in one go
@param ArchetypeHandle you want this entity to be
@param SharedFragmentValues to be associated with the entities
@param Count number of entities to create
@param InOutEntities the newly created entities are appended to given array, i.e. the pre-existing content of OutEntities won't be affected by the call
@return a creation context that will notify all the interested observers about newly created fragments once the context is released
```

<a id="sym-1460180"></a>

## FMassEntityManager::BatchCreateEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 346 · function

```
TSharedRef<FEntityCreationContext> FMassEntityManager::BatchCreateEntities(const FMassArchetypeHandle & ArchetypeHandle,const int32 Count,TArray<FMassEntityHandle> & InOutEntities)
```

AST · строки 346–349

```
348 Возвращает BatchCreateEntities(ArchetypeHandle, FMassArchetypeSharedFragmentValues(), Count, InOutEntities)
```

<a id="sym-1460181"></a>

## FMassEntityManager::DestroyEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 354 · prototype

```
UE_API void FMassEntityManager::DestroyEntity(FMassEntityHandle EntityHandle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458786)

Комментарий исходника

```
Destroys a fully built entity, use ReleaseReservedEntity if entity was not yet built.
@param EntityHandle identifying the entity to destroy
```

<a id="sym-1460182"></a>

## FMassEntityManager::ReserveEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 359 · prototype

```
UE_API FMassEntityHandle FMassEntityManager::ReserveEntity()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458773)

Комментарий исходника

```
Reserves an entity in the subsystem, the entity is still not ready to be used by the subsystem, need to call BuildEntity()
@return FMassEntityHandle id of the reserved entity
```

<a id="sym-1460183"></a>

## FMassEntityManager::BuildEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 367 · prototype

```
UE_API void FMassEntityManager::BuildEntity(FMassEntityHandle EntityHandle,const FMassArchetypeHandle & ArchetypeHandle,const FMassArchetypeSharedFragmentValues & SharedFragmentValues={})
```

[Разбор связанной реализации](symbols-1459.md#sym-1458775)

Комментарий исходника

```
Builds an entity for it to be ready to be used by the subsystem
@param EntityHandle identifying the entity to build, which was retrieved with ReserveEntity() method
@param ArchetypeHandle you want this entity to be
@param SharedFragmentValues to be associated with the entity
```

<a id="sym-1460184"></a>

## FMassEntityManager::BuildEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 375 · prototype

```
UE_API void FMassEntityManager::BuildEntity(FMassEntityHandle EntityHandle,TConstArrayView<FInstancedStruct> FragmentInstanceList,const FMassArchetypeSharedFragmentValues & SharedFragmentValues={})
```

[Разбор связанной реализации](symbols-1459.md#sym-1458776)

Комментарий исходника

```
Builds an entity for it to be ready to be used by the subsystem
@param EntityHandle identifying the entity to build, which was retrieved with ReserveEntity() method
@param FragmentInstanceList is the fragments to create the entity from and initialize values
@param SharedFragmentValues to be associated with the entity
```

<a id="sym-1460185"></a>

## FMassEntityManager::ReleaseReservedEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 380 · prototype

```
UE_API void FMassEntityManager::ReleaseReservedEntity(FMassEntityHandle EntityHandle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458774)

Комментарий исходника

```
Releases a previously reserved entity handle that was not yet built, otherwise call DestroyEntity
@param EntityHandle to release
```

<a id="sym-1460186"></a>

## FMassEntityManager::BatchDestroyEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 388 · prototype

```
UE_API void FMassEntityManager::BatchDestroyEntities(TConstArrayView<FMassEntityHandle> InEntities)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458787)

Комментарий исходника

```
Destroys all the entities in the provided array of entities. The function will also gracefully handle entities
that have been reserved but not created yet.
@note the function doesn't handle duplicates in InEntities.
@param InEntities to destroy
```

<a id="sym-1460187"></a>

## FMassEntityManager::BatchDestroyEntityChunks

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 395 · prototype

```
UE_API void FMassEntityManager::BatchDestroyEntityChunks(const FMassArchetypeEntityCollection & Collection)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458788)

Комментарий исходника

```
Destroys all the entities provided via the Collection. The function will also gracefully handle entities
that have been reserved but not created yet.
@param Collection to destroy
```

<a id="sym-1460188"></a>

## FMassEntityManager::BatchDestroyEntityChunks

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 396 · prototype

```
UE_API void FMassEntityManager::BatchDestroyEntityChunks(TConstArrayView<FMassArchetypeEntityCollection> Collections)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458789)

<a id="sym-1460189"></a>

## FMassEntityManager::BatchGroupEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 403 · prototype

```
UE_API void FMassEntityManager::BatchGroupEntities(const UE::Mass::FArchetypeGroupHandle GroupHandle,TConstArrayView<FMassArchetypeEntityCollection> Collections)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458790)

Комментарий исходника

```
Assigns all entities indicated by Collections to a given archetype group.
Note that depending on their individual composition each entity can end up in a different archetype.
@param GroupHandle indicates the target group. Passing an invalid group handle will get logged as warning and ignored.
```

<a id="sym-1460190"></a>

## FMassEntityManager::BatchGroupEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 410 · prototype

```
UE_API void FMassEntityManager::BatchGroupEntities(const UE::Mass::FArchetypeGroupHandle GroupHandle,TConstArrayView<FMassEntityHandle> InEntities)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458791)

Комментарий исходника

```
Assigns all entities indicated by InEntities to a given archetype group.
Note that depending on their individual composition each entity can end up in a different archetype.
@param GroupHandle indicates the target group. Passing an invalid group handle will get logged as warning and ignored.
```

<a id="sym-1460191"></a>

## FMassEntityManager::FindOrAddArchetypeGroupType

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 416 · prototype

```
UE_API UE::Mass::FArchetypeGroupType FMassEntityManager::FindOrAddArchetypeGroupType(const FName GroupName)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458794)

Комментарий исходника

```
Fetches FArchetypeGroupType instance (copy) associated with the given GroupName. A new group type
is created if GroupName has not been used in the past.
```

<a id="sym-1460192"></a>

## FMassEntityManager::GetGroupsForArchetype

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 418 · prototype

```
UE_API const UE::Mass::FArchetypeGroups & FMassEntityManager::GetGroupsForArchetype(const FMassArchetypeHandle & ArchetypeHandle) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458795)

<a id="sym-1460193"></a>

## FMassEntityManager::AddFragmentToEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 420 · prototype

```
UE_API void FMassEntityManager::AddFragmentToEntity(FMassEntityHandle EntityHandle,TNotNull<const UScriptStruct * > FragmentType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458796)

<a id="sym-1460194"></a>

## FMassEntityManager::AddFragmentToEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 421 · prototype

```
UE_API void FMassEntityManager::AddFragmentToEntity(FMassEntityHandle EntityHandle,TNotNull<const UScriptStruct * > FragmentType,const FStructInitializationCallback & Initializer)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458797)

<a id="sym-1460195"></a>

## FMassEntityManager::AddFragmentListToEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 427 · prototype

```
UE_API void FMassEntityManager::AddFragmentListToEntity(FMassEntityHandle EntityHandle,TConstArrayView<const UScriptStruct * > FragmentList)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458798)

Комментарий исходника

```
Ensures that only unique fragments are added. 
 @note It's caller's responsibility to ensure EntityHandle's and FragmentList's validity.
```

<a id="sym-1460196"></a>

## FMassEntityManager::AddFragmentInstanceListToEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 429 · prototype

```
UE_API void FMassEntityManager::AddFragmentInstanceListToEntity(FMassEntityHandle EntityHandle,TConstArrayView<FInstancedStruct> FragmentInstanceList)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458806)

<a id="sym-1460197"></a>

## FMassEntityManager::RemoveFragmentFromEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 430 · prototype

```
UE_API void FMassEntityManager::RemoveFragmentFromEntity(FMassEntityHandle EntityHandle,const UScriptStruct * FragmentType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458807)

<a id="sym-1460198"></a>

## FMassEntityManager::RemoveFragmentListFromEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 431 · prototype

```
UE_API void FMassEntityManager::RemoveFragmentListFromEntity(FMassEntityHandle EntityHandle,TConstArrayView<const UScriptStruct * > FragmentList)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458808)

<a id="sym-1460199"></a>

## FMassEntityManager::AddTagToEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 433 · prototype

```
UE_API void FMassEntityManager::AddTagToEntity(FMassEntityHandle EntityHandle,TNotNull<const UScriptStruct * > TagType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458810)

<a id="sym-1460200"></a>

## FMassEntityManager::RemoveTagFromEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 434 · prototype

```
UE_API void FMassEntityManager::RemoveTagFromEntity(FMassEntityHandle EntityHandle,TNotNull<const UScriptStruct * > TagType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458811)

<a id="sym-1460201"></a>

## FMassEntityManager::SwapTagsForEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 435 · prototype

```
UE_API void FMassEntityManager::SwapTagsForEntity(FMassEntityHandle EntityHandle,TNotNull<const UScriptStruct * > FromFragmentType,TNotNull<const UScriptStruct * > ToFragmentType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458809)

<a id="sym-1460202"></a>

## FMassEntityManager::AddSparseElementToEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 442 · prototype

```
UE_API FStructView FMassEntityManager::AddSparseElementToEntity(FMassEntityHandle EntityHandle,TNotNull<const UScriptStruct * > ElementType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458812)

Комментарий исходника

```
Adds sparse element indicated by ElementType to the entity indicated by EntityHandle.
Works with tags too, but returns an empty struct view
For more information on Sparse Elements see FSparseElementsStorage
```

<a id="sym-1460203"></a>

## FMassEntityManager::AddSparseElementToEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 450 · function

```
requires UE::Mass::CSparse<T> T & FMassEntityManager::AddSparseElementToEntity(FMassEntityHandle EntityHandle)
```

Границы Ctags · строки 450–454

```
452 Вызывает CheckIfEntityIsActive(EntityHandle)
453 Возвращает AddSparseElementToEntity(EntityHandle, T::StaticStruct()).template Get<T>()
```

<a id="sym-1460204"></a>

## FMassEntityManager::AddSparseElementToEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 458 · function

```
requires UE::Mass::CSparse<T> void FMassEntityManager::AddSparseElementToEntity(FMassEntityHandle EntityHandle)
```

AST · строки 458–461

```
460 Объявляет — FStructView _ = AddSparseElementToEntity(EntityHandle, T::StaticStruct());
```

<a id="sym-1460205"></a>

## FMassEntityManager::RemoveSparseElementFromEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 463 · prototype

```
UE_API void FMassEntityManager::RemoveSparseElementFromEntity(FMassEntityHandle EntityHandle,TNotNull<const UScriptStruct * > ElementType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458814)

<a id="sym-1460206"></a>

## FMassEntityManager::RemoveSparseElementFromEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 465 · function

```
void FMassEntityManager::RemoveSparseElementFromEntity(FMassEntityHandle EntityHandle)
```

AST · строки 465–468

```
467 Вызывает RemoveSparseElementFromEntity(EntityHandle, T::StaticStruct())
```

<a id="sym-1460207"></a>

## FMassEntityManager::AddSparseElementsToEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 474 · prototype

```
UE_API void FMassEntityManager::AddSparseElementsToEntity(FMassEntityHandle EntityHandle,const FMassElementBitSet & ElementsBitset)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458813)

Комментарий исходника

```
Adds sparse elements indicated by ElementsBitset to the entity indicated by EntityHandle.
For more information on Sparse Elements see FSparseElementsStorage
```

<a id="sym-1460208"></a>

## FMassEntityManager::BatchAddElementToEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 480 · prototype

```
UE_API void FMassEntityManager::BatchAddElementToEntities(TConstArrayView<FMassEntityHandle> Entities,TNotNull<const UScriptStruct * > ElementType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458816)

Комментарий исходника

```
Adds ElementType to the entities, treating it accordingly based on which element type it represents (i.e. Fragment or Tag).
The function will assert on unhandled types.
```

<a id="sym-1460209"></a>

## FMassEntityManager::AddElementToEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 487 · prototype

```
UE_API void FMassEntityManager::AddElementToEntity(FMassEntityHandle Entity,TNotNull<const UScriptStruct * > ElementType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458817)

Комментарий исходника

```
Adds ElementType to the entity, treating it accordingly based on which element type it represents (i.e. Fragment or Tag).
This function handles sparse elements.
The function will assert on unhandled types.
```

<a id="sym-1460210"></a>

## FMassEntityManager::BatchRemoveElementFromEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 493 · prototype

```
UE_API void FMassEntityManager::BatchRemoveElementFromEntities(TConstArrayView<FMassEntityHandle> Entities,TNotNull<const UScriptStruct * > ElementType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458818)

Комментарий исходника

```
Removes ElementType from the entities, treating it accordingly based on which element type it represents (i.e. Fragment or Tag).
The function will assert on unhandled types.
```

<a id="sym-1460211"></a>

## FMassEntityManager::RemoveElementFromEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 499 · prototype

```
UE_API void FMassEntityManager::RemoveElementFromEntity(FMassEntityHandle Entity,TNotNull<const UScriptStruct * > ElementType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458819)

Комментарий исходника

```
Removes ElementType from the entity, treating it accordingly based on which element type it represents (i.e. Fragment or Tag).
The function will assert on unhandled types.
```

<a id="sym-1460212"></a>

## FMassEntityManager::DoesEntityHaveElement

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 502 · prototype

```
UE_API bool FMassEntityManager::DoesEntityHaveElement(FMassEntityHandle Entity,TNotNull<const UScriptStruct * > ElementType) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458815)

Комментарий исходника

```
@return whether Entity has an element of ElementType
```

<a id="sym-1460213"></a>

## FMassEntityManager::DoesEntityHaveElement

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 505 · function

```
bool FMassEntityManager::DoesEntityHaveElement(FMassEntityHandle Entity) const
```

AST · строки 505–508

```
507 Возвращает DoesEntityHaveElement(Entity, T::StaticStruct())
```

<a id="sym-1460214"></a>

## FMassEntityManager::SwapConstSharedFragmentForEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 517 · prototype

```
UE_API bool FMassEntityManager::SwapConstSharedFragmentForEntity(const FMassEntityHandle EntityHandle,const FConstSharedStruct & InConstSharedFragment)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458820)

Комментарий исходника

```
Adds a new const shared fragment to the given entity if it doesn't have a shared fragment of the given type, 
moves it to its new archetype and notify observers.
In case a fragment of that type is already present, then it replaces it,
moves the entity to its new chunk within the archetype and notifies the observers.
@return whether the Fragment value is valid and successfully assigned to the entity (added or replaced)
```

<a id="sym-1460215"></a>

## FMassEntityManager::AddConstSharedFragmentToEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 527 · prototype

```
UE_API bool FMassEntityManager::AddConstSharedFragmentToEntity(const FMassEntityHandle EntityHandle,const FConstSharedStruct & InConstSharedFragment)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458821)

Комментарий исходника

```
Adds a new const shared fragment to the given entity. Note that it only works if the given entity doesn't have
a shared fragment of the given type. The function will give a soft "pass" if the entity has the shared fragment
of the same value. Setting shared fragment value (i.e. changing) is not supported and the function will log
a warning if that's attempted.
@return whether the entity has the Fragment value assigned to it, regardless of its original state (i.e. the function will
return true also if the entity already had the same values associated with it)
```

<a id="sym-1460216"></a>

## FMassEntityManager::RemoveConstSharedFragmentFromEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 534 · prototype

```
UE_API bool FMassEntityManager::RemoveConstSharedFragmentFromEntity(const FMassEntityHandle EntityHandle,TNotNull<const UScriptStruct * > ConstSharedFragmentType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458822)

Комментарий исходника

```
Removes a const shared fragment of the given type from the entity.
Will do nothing if entity did not have the shared fragment.
@return True if fragment removed from entity, false otherwise.
```

<a id="sym-1460217"></a>

## FMassEntityManager::RemoveConstSharedFragmentFromEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 537 · function

```
bool FMassEntityManager::RemoveConstSharedFragmentFromEntity(const FMassEntityHandle EntityHandle)
```

AST · строки 537–540

```
539 Возвращает RemoveConstSharedFragmentFromEntity(EntityHandle, T::StaticStruct())
```

<a id="sym-1460218"></a>

## FMassEntityManager::RemoveConstSharedFragmentFromEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 543 · function

```
bool FMassEntityManager::RemoveConstSharedFragmentFromEntity(const FMassEntityHandle EntityHandle,const UScriptStruct & ConstSharedFragmentType)
```

Возвращает результат RemoveConstSharedFragmentFromEntity с аргументами EntityHandle, &ConstSharedFragmentType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 543–546

```
545 Возвращает RemoveConstSharedFragmentFromEntity(EntityHandle, &ConstSharedFragmentType)
```

<a id="sym-1460219"></a>

## FMassEntityManager::AddSharedFragmentToEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 556 · prototype

```
UE_API bool FMassEntityManager::AddSharedFragmentToEntity(const FMassEntityHandle EntityHandle,const FSharedStruct & InSharedFragment)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458823)

Комментарий исходника

```
Adds a new shared fragment to the given entity. Note that it only works if the given entity doesn't have
a shared fragment of the given type. The function will give a soft "pass" if the entity has the shared fragment
of the same value. Setting shared fragment value (i.e. changing) is not supported and the function will log
a warning if that's attempted.
@return whether the entity has the Fragment value assigned to it, regardless of its original state (i.e. the function will
return true also if the entity already had the same values associated with it)
```

<a id="sym-1460220"></a>

## FMassEntityManager::RemoveSharedFragmentFromEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 563 · prototype

```
UE_API bool FMassEntityManager::RemoveSharedFragmentFromEntity(const FMassEntityHandle EntityHandle,TNotNull<const UScriptStruct * > SharedFragmentType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458824)

Комментарий исходника

```
Removes a shared fragment of the given type from the entity.
Will do nothing if entity did not have the shared fragment.
@return True if fragment removed from entity, false otherwise.
```

<a id="sym-1460221"></a>

## FMassEntityManager::RemoveSharedFragmentFromEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 566 · function

```
bool FMassEntityManager::RemoveSharedFragmentFromEntity(const FMassEntityHandle EntityHandle,const UScriptStruct & SharedFragmentType)
```

Возвращает результат RemoveSharedFragmentFromEntity с аргументами EntityHandle, &SharedFragmentType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 566–569

```
568 Возвращает RemoveSharedFragmentFromEntity(EntityHandle, &SharedFragmentType)
```

<a id="sym-1460222"></a>

## FMassEntityManager::RemoveEntityFromGroupType

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 575 · prototype

```
UE_API void FMassEntityManager::RemoveEntityFromGroupType(FMassEntityHandle EntityHandle,UE::Mass::FArchetypeGroupType GroupType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458792)

Комментарий исходника

```
Removes EntityHandle from any-and-all groups of given type - i.e. the entity will be moved to an archetype
not in any of the groups of the given type.
```

<a id="sym-1460223"></a>

## FMassEntityManager::GetGroupForEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 580 · prototype

```
UE_API UE::Mass::FArchetypeGroupHandle FMassEntityManager::GetGroupForEntity(FMassEntityHandle EntityHandle,UE::Mass::FArchetypeGroupType GroupType) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458793)

Комментарий исходника

```
@return the group handle of the specific group of type GroupType that the entity belongs to
```

<a id="sym-1460224"></a>

## FMassEntityManager::BatchReserveEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 586 · prototype

```
UE_API TConstArrayView<FMassEntityHandle> FMassEntityManager::BatchReserveEntities(const int32 Count,TArray<FMassEntityHandle> & InOutEntities)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458777)

Комментарий исходника

```
Reserves Count number of entities and appends them to InOutEntities
@return a view into InOutEntities containing only the freshly reserved entities
```

<a id="sym-1460225"></a>

## FMassEntityManager::BatchReserveEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 593 · prototype

```
UE_API int32 FMassEntityManager::BatchReserveEntities(TArrayView<FMassEntityHandle> InOutEntities)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458778)

Комментарий исходника

```
Reserves number of entities corresponding to number of entries in the provided array view InOutEntities.
As a result InOutEntities gets filled with handles of reserved entities
@return the number of entities reserved
```

<a id="sym-1460226"></a>

## FMassEntityManager::BatchBuildEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 595 · prototype

```
UE_API TSharedRef<FEntityCreationContext> FMassEntityManager::BatchBuildEntities(const FMassArchetypeEntityCollectionWithPayload & EncodedEntitiesWithPayload,const FMassFragmentBitSet & FragmentsAffected,const FMassArchetypeSharedFragmentValues & SharedFragmentValues={} ,const FMassArchetypeCreationParams & CreationParams=FMassArchetypeCreationParams ())
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1988](symbols-1459.md#sym-1458826) · [строка 2117](symbols-1459.md#sym-1458830)

<a id="sym-1460227"></a>

## FMassEntityManager::BatchBuildEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 601 · prototype

```
UE_API TSharedRef<FEntityCreationContext> FMassEntityManager::BatchBuildEntities(const FMassArchetypeEntityCollectionWithPayload & EncodedEntitiesWithPayload,const FMassArchetypeCompositionDescriptor & Composition,const FMassArchetypeSharedFragmentValues & SharedFragmentValues={} ,const FMassArchetypeCreationParams & CreationParams=FMassArchetypeCreationParams ())
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1988](symbols-1459.md#sym-1458826) · [строка 2117](symbols-1459.md#sym-1458830)

<a id="sym-1460228"></a>

## FMassEntityManager::BatchBuildEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 607 · prototype

```
UE_API TSharedRef<FEntityCreationContext> FMassEntityManager::BatchBuildEntities(const FMassArchetypeEntityCollectionWithPayload & EncodedEntitiesWithPayload,const FMassElementBitSet & Composition,const FMassArchetypeSharedFragmentValues & SharedFragmentValues={} ,const FMassArchetypeCreationParams & CreationParams=FMassArchetypeCreationParams ())
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1988](symbols-1459.md#sym-1458826) · [строка 2117](symbols-1459.md#sym-1458830)

<a id="sym-1460229"></a>

## FMassEntityManager::BatchChangeCompositionForEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 613 · prototype

```
UE_API void FMassEntityManager::BatchChangeCompositionForEntities(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,const FMassElementBitSet & ElementsToAdd,const FMassElementBitSet & ElementsToRemove)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458825)

<a id="sym-1460230"></a>

## FMassEntityManager::BatchChangeCompositionForEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 623 · prototype

```
UE_API void FMassEntityManager::BatchChangeCompositionForEntities(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,const FMassElementBitSet & ElementsToAdd,const FMassElementBitSet & ElementsToRemove,const FMassArchetypeSharedFragmentValues & SharedFragmentValuesToAdd)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458826)

Комментарий исходника

```
Overload that also adds shared fragment values during the same entity move.
ElementsToAdd must include the shared fragment bits from SharedFragmentValuesToAdd.
Sparse element types must not appear in ElementsToAdd; use the dedicated sparse element APIs instead.
```

<a id="sym-1460231"></a>

## FMassEntityManager::BatchChangeTagsForEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 629 · function

```
void FMassEntityManager::BatchChangeTagsForEntities(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,const FMassTagBitSet & TagsToAdd,const FMassTagBitSet & TagsToRemove)
```

AST · строки 629–633

```
631 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Mass_BatchChangeTagsForEntities)
632 Вызывает BatchChangeCompositionForEntities(EntityCollections, TagsToAdd, TagsToRemove)
```

<a id="sym-1460232"></a>

## FMassEntityManager::BatchChangeFragmentCompositionForEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 634 · function

```
void FMassEntityManager::BatchChangeFragmentCompositionForEntities(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,const FMassFragmentBitSet & FragmentsToAdd,const FMassFragmentBitSet & FragmentsToRemove)
```

AST · строки 634–638

```
636 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Mass_BatchChangeFragmentCompositionForEntities)
637 Вызывает BatchChangeCompositionForEntities(EntityCollections, FragmentsToAdd, FragmentsToRemove)
```

<a id="sym-1460233"></a>

## FMassEntityManager::BatchAddFragmentInstancesForEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 640 · prototype

```
UE_API void FMassEntityManager::BatchAddFragmentInstancesForEntities(TConstArrayView<FMassArchetypeEntityCollectionWithPayload> EntityCollections,const FMassFragmentBitSet & FragmentsAffected)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458827)

<a id="sym-1460234"></a>

## FMassEntityManager::BatchAddFragmentInstancesForEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 646 · prototype

```
UE_API void FMassEntityManager::BatchAddFragmentInstancesForEntities(TConstArrayView<FMassArchetypeEntityCollectionWithPayload> EntityCollections,const FMassFragmentBitSet & FragmentsAffected,const FMassTagBitSet & TagsToAdd)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458828)

Комментарий исходника

```
Adds fragment types with per-entity values AND tags to entities in a single entity move.
Tags are included in the composition change but excluded from value payload (tags have zero-size storage).
```

<a id="sym-1460235"></a>

## FMassEntityManager::BatchAddFragmentInstancesForEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 652 · prototype

```
UE_API void FMassEntityManager::BatchAddFragmentInstancesForEntities(TConstArrayView<FMassArchetypeEntityCollectionWithPayload> EntityCollections,const FMassFragmentBitSet & FragmentsAffected,const FMassTagBitSet & TagsToAdd,const FMassArchetypeSharedFragmentValues & SharedFragmentValuesToAdd)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458830)

Комментарий исходника

```
Adds fragment types with per-entity values, tags, and shared fragment values — all in a single entity move.
Tags are included in composition but excluded from value payload. Shared fragment values are set per-chunk.
```

<a id="sym-1460236"></a>

## FMassEntityManager::BatchAddFragmentInstancesForEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 658 · prototype

```
UE_API void FMassEntityManager::BatchAddFragmentInstancesForEntities(TConstArrayView<FMassArchetypeEntityCollectionWithPayload> EntityCollections,const FMassFragmentBitSet & FragmentsAffected,const FMassArchetypeSharedFragmentValues & SharedFragmentValuesToAdd)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458829)

Комментарий исходника

```
Adds fragment types, sets their per-entity values, and adds shared fragment values — all in a single entity move.
Combines the functionality of BatchAddFragmentInstancesForEntities and BatchAddSharedFragmentsForEntities.
```

<a id="sym-1460237"></a>

## FMassEntityManager::BatchAddSharedFragmentsForEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 663 · prototype

```
UE_API void FMassEntityManager::BatchAddSharedFragmentsForEntities(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,const FMassArchetypeSharedFragmentValues & AddedFragmentValues)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458831)

Комментарий исходника

```
Adds a new const and non-const shared fragments to all entities provided via EntityCollections
```

<a id="sym-1460238"></a>

## FMassEntityManager::BatchAddSparseElementToEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 665 · prototype

```
UE_API void FMassEntityManager::BatchAddSparseElementToEntities(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,TNotNull<const UScriptStruct * > ElementType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458832)

<a id="sym-1460239"></a>

## FMassEntityManager::BatchRemoveSparseElementFromEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 667 · prototype

```
UE_API void FMassEntityManager::BatchRemoveSparseElementFromEntities(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,TNotNull<const UScriptStruct * > ElementType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458833)

Комментарий исходника

```
@todo add a version with FMassArchetypeEntityCollectionWithPayload to add pre-configured fragment instances
```

<a id="sym-1460240"></a>

## FMassEntityManager::BatchRemoveSharedFragmentFromEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 675 · prototype

```
UE_API void FMassEntityManager::BatchRemoveSharedFragmentFromEntities(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,const FMassSharedFragmentBitSet & ToRemove)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458834)

Комментарий исходника

```
Removes the specified shared fragment types from all entities in the provided collections.
Entities are moved to new archetypes without the removed shared fragment types.
@param EntityCollections the entity collections to process
@param ToRemove bitset of shared fragment types to remove
```

<a id="sym-1460241"></a>

## FMassEntityManager::BatchRemoveConstSharedFragmentFromEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 683 · prototype

```
UE_API void FMassEntityManager::BatchRemoveConstSharedFragmentFromEntities(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,const FMassConstSharedFragmentBitSet & ToRemove)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458835)

Комментарий исходника

```
Removes the specified const shared fragment types from all entities in the provided collections.
Entities are moved to new archetypes without the removed shared fragment types.
@param EntityCollections the entity collections to process
@param ToRemove bitset of const shared fragment types to remove
```

<a id="sym-1460242"></a>

## FMassEntityManager::AddCompositionToEntity_GetDelta

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 692 · prototype

```
UE_API void FMassEntityManager::AddCompositionToEntity_GetDelta(FMassEntityHandle EntityHandle,FMassArchetypeCompositionDescriptor & InOutDescriptor,const FMassArchetypeSharedFragmentValues * AddedSharedFragmentValues=nullptr)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458799)

Комментарий исходника

```
Adds elements indicated by InOutDescriptor to the entity indicated by EntityHandle. The function also figures out which elements
in InOutDescriptor are missing from the current composition of the given entity and then returns the resulting 
delta via InOutDescriptor.
If InOutDescriptor indicates shared fragments to be added the caller is required to provide matching values for the indicated
shared fragment types, via AddedSharedFragmentValues.
```

<a id="sym-1460243"></a>

## FMassEntityManager::RemoveCompositionFromEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 693 · prototype

```
UE_API void FMassEntityManager::RemoveCompositionFromEntity(FMassEntityHandle EntityHandle,const FMassArchetypeCompositionDescriptor & InDescriptor)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458800)

<a id="sym-1460244"></a>

## FMassEntityManager::GetArchetypeComposition

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 695 · prototype

```
UE_API FMassArchetypeCompositionDescriptor FMassEntityManager::GetArchetypeComposition(const FMassArchetypeHandle & ArchetypeHandle) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458801)

<a id="sym-1460245"></a>

## FMassEntityManager::MoveEntityToAnotherArchetype

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 703 · prototype

```
UE_API void FMassEntityManager::MoveEntityToAnotherArchetype(FMassEntityHandle EntityHandle,FMassArchetypeHandle NewArchetypeHandle,const FMassArchetypeSharedFragmentValues * SharedFragmentValuesOverride=nullptr)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458837)

Комментарий исходника

```
Moves an entity over to a new archetype by copying over fragments common to both archetypes
@param EntityHandle indicates the entity to move 
@param NewArchetypeHandle the handle to the new archetype
@param SharedFragmentValuesOverride if provided will override all given entity's shared fragment values
```

<a id="sym-1460246"></a>

## FMassEntityManager::SetEntityFragmentValues

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 710 · prototype

```
void FMassEntityManager::SetEntityFragmentValues(FMassEntityHandle EntityHandle,TArrayView<const FInstancedStruct> FragmentInstanceList)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460380)

Комментарий исходника

```
Copies values from FragmentInstanceList over to target entity's fragment. Caller is responsible for ensuring that 
 the given entity does have given fragments. Failing this assumption will cause a check-fail.
 @param EntityHandle indicates the target entity
```

<a id="sym-1460247"></a>

## FMassEntityManager::SetEntityFragmentValues

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 713 · prototype

```
void FMassEntityManager::SetEntityFragmentValues(FMassEntityHandle EntityHandle,TConstArrayView<TStruct> FragmentInstanceList)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458838)

<a id="sym-1460248"></a>

## FMassEntityManager::BatchSetEntityFragmentValues

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 718 · prototype

```
void FMassEntityManager::BatchSetEntityFragmentValues(const FMassArchetypeEntityCollection & SparseEntities,TArrayView<const FInstancedStruct> FragmentInstanceList)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460381)

Комментарий исходника

```
Copies values from FragmentInstanceList over to fragments of given entities collection. The caller is responsible 
 for ensuring that the given entity archetype (FMassArchetypeEntityCollection .Archetype) does have given fragments. 
 Failing this assumption will cause a check-fail.
```

<a id="sym-1460249"></a>

## FMassEntityManager::BatchSetEntityFragmentValues

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 721 · prototype

```
void FMassEntityManager::BatchSetEntityFragmentValues(const FMassArchetypeEntityCollection & SparseEntities,TConstArrayView<TStruct> FragmentInstanceList)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458839)

<a id="sym-1460250"></a>

## FMassEntityManager::BatchSetEntityFragmentValues

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 723 · prototype

```
void FMassEntityManager::BatchSetEntityFragmentValues(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,TArrayView<const FInstancedStruct> FragmentInstanceList)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460382)

<a id="sym-1460251"></a>

## FMassEntityManager::BatchSetEntityFragmentValues

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 726 · prototype

```
void FMassEntityManager::BatchSetEntityFragmentValues(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,TConstArrayView<TStruct> FragmentInstanceList)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458840)

<a id="sym-1460252"></a>

## FMassEntityManager::IsEntityActive

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 732 · prototype

```
UE_API bool FMassEntityManager::IsEntityActive(FMassEntityHandle EntityHandle) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458845)

Комментарий исходника

```
@return whether the given handle represents a valid and built entity
 (i.e., the handle is valid and the entity represent has been constructed already)
```

<a id="sym-1460253"></a>

## FMassEntityManager::IsEntityValid

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 738 · prototype

```
UE_API bool FMassEntityManager::IsEntityValid(FMassEntityHandle EntityHandle) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458846)

Комментарий исходника

```
@return whether the given entity handle is valid, i.e. it points
 to a valid spot in the entity storage and the handle's serial number is up to date
```

<a id="sym-1460254"></a>

## FMassEntityManager::IsEntityBuilt

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 741 · prototype

```
UE_API bool FMassEntityManager::IsEntityBuilt(FMassEntityHandle EntityHandle) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458847)

Комментарий исходника

```
whether the entity handle represents an entity that has been fully built (expecting a valid EntityHandle)
```

<a id="sym-1460255"></a>

## FMassEntityManager::IsEntityReserved

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 747 · prototype

```
UE_API bool FMassEntityManager::IsEntityReserved(FMassEntityHandle EntityHandle) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458848)

Комментарий исходника

```
@return whether the given EntityHandle is valid and the entity it represents is in `Reserved` state
 (i.e. it will also fail if the entity has already been `Created`)
```

<a id="sym-1460256"></a>

## FMassEntityManager::CheckIfEntityIsValid

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 750 · function

```
void FMassEntityManager::CheckIfEntityIsValid(FMassEntityHandle EntityHandle) const
```

AST · строки 750–754

```
752 Вызывает checkf(IsEntityValid(EntityHandle), TEXT("Invalid entity (ID: %d, SN:%d, %s)"), EntityHandle.Index, EntityHandle.SerialNumber, (EntityHandle.Index == 0) ? TEXT("was never initialized") : TEXT("already destroyed"))
```

<a id="sym-1460257"></a>

## FMassEntityManager::CheckIfEntityIsActive

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 757 · function

```
void FMassEntityManager::CheckIfEntityIsActive(FMassEntityHandle EntityHandle) const
```

AST · строки 757–760

```
759 Вызывает checkf(IsEntityBuilt(EntityHandle), TEXT("Entity not yet created(ID: %d, SN:%d)"), EntityHandle.Index, EntityHandle.SerialNumber)
```

<a id="sym-1460258"></a>

## FMassEntityManager::CreateEntityIndexHandle

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 765 · prototype

```
UE_API FMassEntityHandle FMassEntityManager::CreateEntityIndexHandle(const int32 EntityIndex) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458849)

Комментарий исходника

```
Generate valid, up-to-date entity handle for the entity at given index.
```

<a id="sym-1460259"></a>

## FMassEntityManager::GetFragmentDataChecked

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 768 · function

```
FragmentType & FMassEntityManager::GetFragmentDataChecked(FMassEntityHandle EntityHandle) const
```

Границы Ctags · строки 768–772

```
770 Вызывает MASS_STATIC_CHECK_FRAGMENT(FragmentType)
771 Возвращает *((FragmentType*)InternalGetFragmentDataChecked(EntityHandle, FragmentType::StaticStruct()))
```

<a id="sym-1460260"></a>

## FMassEntityManager::GetFragmentDataPtr

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 775 · function

```
FragmentType * FMassEntityManager::GetFragmentDataPtr(FMassEntityHandle EntityHandle) const
```

AST · строки 775–779

```
777 Вызывает MASS_STATIC_CHECK_FRAGMENT(FragmentType)
778 Возвращает (FragmentType*)InternalGetFragmentDataPtr(EntityHandle, FragmentType::StaticStruct())
```

<a id="sym-1460261"></a>

## FMassEntityManager::GetFragmentDataStruct

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 788 · function

```
FStructView FMassEntityManager::GetFragmentDataStruct(FMassEntityHandle EntityHandle,const UScriptStruct * FragmentType) const
```

AST · строки 788–793

```
790 Вызывает checkf(UE::Mass::IsA<FMassFragment>(FragmentType) , TEXT("GetFragmentDataStruct called with an invalid fragment type '%s'"), *GetPathNameSafe(FragmentType))
792 Возвращает FStructView(FragmentType, static_cast<uint8*>(InternalGetFragmentDataPtr(EntityHandle, FragmentType)))
```

<a id="sym-1460262"></a>

## FMassEntityManager::GetConstSharedFragmentDataPtr

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 796 · function

```
ConstSharedFragmentType * FMassEntityManager::GetConstSharedFragmentDataPtr(FMassEntityHandle EntityHandle) const
```

AST · строки 796–801

```
798 Операция — static_assert(UE::Mass::CConstSharedFragment<ConstSharedFragmentType>, "Given struct doesn't represent a valid const shared fragment type. Make sure to inherit from FMassConstSharedFragment or one of its child-types.");
799 Объявляет — const FConstSharedStruct* ConstSharedStruct = InternalGetConstSharedFragmentPtr(EntityHandle, ConstSharedFragmentType::StaticStruct());
800 Возвращает (ConstSharedFragmentType*)(ConstSharedStruct ? ConstSharedStruct->GetMemory() : nullptr)
```

<a id="sym-1460263"></a>

## FMassEntityManager::GetConstSharedFragmentDataChecked

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 804 · function

```
ConstSharedFragmentType & FMassEntityManager::GetConstSharedFragmentDataChecked(FMassEntityHandle EntityHandle) const
```

Границы Ctags · строки 804–809

```
806 Объявляет — ConstSharedFragmentType* TypePtr = GetConstSharedFragmentDataPtr<ConstSharedFragmentType>(EntityHandle);
807 Вызывает check(TypePtr)
808 Возвращает *TypePtr
```

<a id="sym-1460264"></a>

## FMassEntityManager::GetConstSharedFragmentDataStruct

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 811 · function

```
FConstStructView FMassEntityManager::GetConstSharedFragmentDataStruct(FMassEntityHandle EntityHandle,const UScriptStruct * ConstSharedFragmentType) const
```

AST · строки 811–819

```
813 Вызывает checkf(UE::Mass::IsA<FMassConstSharedFragment>(ConstSharedFragmentType) , TEXT("GetConstSharedFragmentDataStruct called with an invalid fragment type '%s'"), *GetPathNameSafe(ConstSharedFragmentType))
815 Объявляет — const FConstSharedStruct* ConstSharedStruct = InternalGetConstSharedFragmentPtr(EntityHandle, ConstSharedFragmentType);
816 Возвращает ConstSharedStruct ? FConstStructView(*ConstSharedStruct) : FConstStructView()
```

<a id="sym-1460265"></a>

## FMassEntityManager::GetSharedFragmentsOfType

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 822 · function

```
TConstArrayView<FSharedStruct> FMassEntityManager::GetSharedFragmentsOfType()
```

AST · строки 822–829

```
824 Операция — static_assert(UE::Mass::CSharedFragment<SharedFragmentType> , "Given struct doesn't represent a valid shared fragment type. Make sure to inherit from FMassSharedFragment or one of its child-types.");
827 Объявляет — TArray<FSharedStruct>* InstancesOfType = SharedFragmentsContainer.Find(SharedFragmentType::StaticStruct());
828 Возвращает InstancesOfType ? *InstancesOfType : TConstArrayView<FSharedStruct>()
```

<a id="sym-1460266"></a>

## FMassEntityManager::GetSharedFragmentDataPtr

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 832 · function

```
SharedFragmentType * FMassEntityManager::GetSharedFragmentDataPtr(FMassEntityHandle EntityHandle) const
```

AST · строки 832–838

```
834 Операция — static_assert(UE::Mass::CSharedFragment<SharedFragmentType> , "Given struct doesn't represent a valid shared fragment type. Make sure to inherit from FMassSharedFragment or one of its child-types.");
836 Объявляет — const FSharedStruct* FragmentPtr = InternalGetSharedFragmentPtr(EntityHandle, SharedFragmentType::StaticStruct());
837 Возвращает (SharedFragmentType*)(FragmentPtr ? FragmentPtr->GetMemory() : nullptr)
```

<a id="sym-1460267"></a>

## FMassEntityManager::GetSharedFragmentDataChecked

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 841 · function

```
SharedFragmentType & FMassEntityManager::GetSharedFragmentDataChecked(FMassEntityHandle EntityHandle) const
```

Границы Ctags · строки 841–846

```
843 Объявляет — SharedFragmentType* TypePtr = GetSharedFragmentDataPtr<SharedFragmentType>(EntityHandle);
844 Вызывает check(TypePtr)
845 Возвращает *TypePtr
```

<a id="sym-1460268"></a>

## FMassEntityManager::GetSharedFragmentDataStruct

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 848 · function

```
FConstStructView FMassEntityManager::GetSharedFragmentDataStruct(FMassEntityHandle EntityHandle,const UScriptStruct * SharedFragmentType) const
```

AST · строки 848–856

```
850 Вызывает checkf(UE::Mass::IsA<FMassSharedFragment>(SharedFragmentType) , TEXT("GetSharedFragmentDataStruct called with an invalid fragment type '%s'"), *GetPathNameSafe(SharedFragmentType))
852 Объявляет — const FSharedStruct* FragmentPtr = InternalGetSharedFragmentPtr(EntityHandle, SharedFragmentType);
853 Возвращает FragmentPtr ? FConstStructView(*FragmentPtr) : FConstStructView()
```

<a id="sym-1460269"></a>

## FMassEntityManager::GetElementDataStruct

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 859 · function

```
FConstStructView FMassEntityManager::GetElementDataStruct(FMassEntityHandle EntityHandle,TNotNull<const UScriptStruct * > FragmentType) const
```

AST · строки 859–878

```
861 Если (std::is_same_v<T, FMassFragment>)
863   Возвращает GetFragmentDataStruct(EntityHandle, FragmentType)
865 Иначе
865   Если (std::is_same_v<T, FMassSharedFragment>)
867     Возвращает GetSharedFragmentDataStruct(EntityHandle, FragmentType)
869   Иначе
869     Если (std::is_same_v<T, FMassConstSharedFragment>)
871       Возвращает GetConstSharedFragmentDataStruct(EntityHandle, FragmentType)
873     Иначе
875       Операция — static_assert(UE::Mass::TAlwaysFalse<T>, "Unsupported element type passed to GetElementDataStruct");
876       Возвращает {}
```

<a id="sym-1460270"></a>

## FMassEntityManager::GetMutableSparseElementDataForEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 880 · prototype

```
UE_API FStructView FMassEntityManager::GetMutableSparseElementDataForEntity(TNotNull<const UScriptStruct * > ElementType,const FMassEntityHandle EntityHandle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458851)

<a id="sym-1460271"></a>

## FMassEntityManager::GetSparseElementDataForEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 881 · prototype

```
UE_API FConstStructView FMassEntityManager::GetSparseElementDataForEntity(TNotNull<const UScriptStruct * > ElementType,const FMassEntityHandle EntityHandle) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458852)

<a id="sym-1460272"></a>

## FMassEntityManager::GetSparseElementsBitSetForEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 883 · prototype

```
FMassElementBitSet FMassEntityManager::GetSparseElementsBitSetForEntity(const FMassEntityHandle EntityHandle) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458853)

<a id="sym-1460273"></a>

## FMassEntityManager::GetArchetypeDataVersion

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 885 · function

```
uint32 FMassEntityManager::GetArchetypeDataVersion() const
```

AST · строки 885–888

```
887 Возвращает ArchetypeDataVersion
```

<a id="sym-1460274"></a>

## FMassEntityManager::CreateExecutionContext

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 893 · prototype

```
UE_API FMassExecutionContext FMassEntityManager::CreateExecutionContext(const float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458854)

Комментарий исходника

```
Creates and initializes a FMassExecutionContext instance.
```

<a id="sym-1460275"></a>

## FMassEntityManager::NewProcessingScope

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 895 · function

```
FScopedProcessing FMassEntityManager::NewProcessingScope()
```

Возвращает результат FScopedProcessing с аргументами ProcessingScopeCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 895–898

```
897 Возвращает FScopedProcessing(ProcessingScopeCount)
```

<a id="sym-1460276"></a>

## FMassEntityManager::IsProcessing

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 905 · function

```
bool FMassEntityManager::IsProcessing() const
```

Результат определяет оператор > для левого операнда ProcessingScopeCount и правого операнда 0.

AST · строки 905–908

```
907 Возвращает ProcessingScopeCount > 0
```

<a id="sym-1460277"></a>

## FMassEntityManager::Defer

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 910 · function

```
FMassCommandBuffer & FMassEntityManager::Defer() const
```

Границы Ctags · строки 910–913

```
912 Возвращает *DeferredCommandBuffers[OpenedCommandBufferIndex].Get()
```

<a id="sym-1460278"></a>

## FMassEntityManager::FlushCommands

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 919 · prototype

```
UE_API void FMassEntityManager::FlushCommands(const TSharedPtr<FMassCommandBuffer> & InCommandBuffer)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458855)

Комментарий исходника

```
@param InCommandBuffer if not set then the default command buffer will be flushed. If set and there's already 
	a command buffer being flushed (be it the main one or a previously requested one) then this command buffer 
	will be queued itself.
```

<a id="sym-1460279"></a>

## FMassEntityManager::FlushCommands

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 921 · prototype

```
UE_API void FMassEntityManager::FlushCommands()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458856)

<a id="sym-1460280"></a>

## FMassEntityManager::AppendCommands

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 928 · prototype

```
UE_API void FMassEntityManager::AppendCommands(const TSharedPtr<FMassCommandBuffer> & InOutCommandBuffer)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458857)

Комментарий исходника

```
Depending on the current state of Manager's command buffer the function will either move all the commands out of 
InOutCommandBuffer into the main command buffer or append it to the list of command buffers waiting to be flushed.
@note as a consequence of the call InOutCommandBuffer can get its contents emptied due some of the underlying code using Move semantics
```

<a id="sym-1460281"></a>

## FMassEntityManager::GetOrCreateSharedFragmentByHash

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 932 · function

```
const FSharedStruct & FMassEntityManager::GetOrCreateSharedFragmentByHash(const uint32 Hash,TArgs &&...InArgs)
```

Границы Ctags · строки 932–936

```
934 Операция — static_assert(UE::Mass::CSharedFragment<T>, "Given struct doesn't represent a valid shared fragment type. Make sure to inherit from FMassSharedFragment or one of its child-types.");
935 Возвращает SharedFragmentsContainer.FindOrAdd<T>(Hash, Forward<TArgs>(InArgs)...)
```

<a id="sym-1460282"></a>

## FMassEntityManager::GetOrCreateConstSharedFragmentByHash

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 939 · function

```
const FConstSharedStruct & FMassEntityManager::GetOrCreateConstSharedFragmentByHash(const uint32 Hash,const T & Fragment)
```

Границы Ctags · строки 939–943

```
941 Операция — static_assert(UE::Mass::CConstSharedFragment<T>, "Given struct doesn't represent a valid const shared fragment type. Make sure to inherit from FMassConstSharedFragment or one of its child-types.");
942 Возвращает ConstSharedFragmentsContainer.FindOrAdd(Hash, T::StaticStruct(), reinterpret_cast<const uint8*>(&Fragment))
```

<a id="sym-1460283"></a>

## FMassEntityManager::GetOrCreateSharedFragmentByHash

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 946 · function

```
const FSharedStruct & FMassEntityManager::GetOrCreateSharedFragmentByHash(const uint32 Hash,const T & Fragment)
```

Границы Ctags · строки 946–950

```
948 Операция — static_assert(UE::Mass::CSharedFragment<T>, "Given struct doesn't represent a valid shared fragment type. Make sure to inherit from FMassSharedFragment or one of its child-types.");
949 Возвращает SharedFragmentsContainer.FindOrAdd(Hash, T::StaticStruct(), reinterpret_cast<const uint8*>(&Fragment))
```

<a id="sym-1460284"></a>

## FMassEntityManager::GetOrCreateConstSharedFragmentByHash

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 952 · function

```
const FConstSharedStruct & FMassEntityManager::GetOrCreateConstSharedFragmentByHash(const uint32 Hash,const UScriptStruct * InScriptStruct,const uint8 * InStructMemory)
```

Возвращает результат ConstSharedFragmentsContainer.FindOrAdd с аргументами Hash, InScriptStruct, InStructMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 952–955

```
954 Возвращает ConstSharedFragmentsContainer.FindOrAdd(Hash, InScriptStruct, InStructMemory)
```

<a id="sym-1460285"></a>

## FMassEntityManager::GetOrCreateSharedFragmentByHash

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 957 · function

```
const FSharedStruct & FMassEntityManager::GetOrCreateSharedFragmentByHash(const uint32 Hash,const UScriptStruct * InScriptStruct,const uint8 * InStructMemory)
```

Возвращает результат SharedFragmentsContainer.FindOrAdd с аргументами Hash, InScriptStruct, InStructMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 957–960

```
959 Возвращает SharedFragmentsContainer.FindOrAdd(Hash, InScriptStruct, InStructMemory)
```

<a id="sym-1460286"></a>

## FMassEntityManager::GetOrCreateConstSharedFragmentByHash

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 963 · function

```
const FConstSharedStruct & FMassEntityManager::GetOrCreateConstSharedFragmentByHash(const uint32 Hash,TArgs &&...InArgs)
```

Границы Ctags · строки 963–967

```
965 Операция — static_assert(UE::Mass::CConstSharedFragment<T>, "Given struct doesn't represent a valid const shared fragment type. Make sure to inherit from FMassConstSharedFragment or one of its child-types.");
966 Возвращает ConstSharedFragmentsContainer.FindOrAdd<T>(Hash, Forward<TArgs>(InArgs)...)
```

<a id="sym-1460287"></a>

## FMassEntityManager::CreateEntityAsyncUnsafe

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 977 · prototype

```
UE_API FMassEntityHandle FMassEntityManager::CreateEntityAsyncUnsafe(const FMassArchetypeHandle & ArchetypeHandle,const FMassArchetypeSharedFragmentValues & SharedFragmentValues={})
```

[Разбор связанной реализации](symbols-1459.md#sym-1458771)

Комментарий исходника

```
Creates fully built entity ready to be used by the subsystem
Does not check for synchronous execution and should only be used by processors through the execution context
This should only ever be used by FMassExecutionContext which will validate data access safety.
@param ArchetypeHandle the archetype you want this entity to be
@param SharedFragmentValues to be associated with the entity
@return FMassEntityHandle id of the newly created entity
```

<a id="sym-1460288"></a>

## FMassEntityManager::BuildEntityAsyncUnsafe

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 987 · prototype

```
UE_API void FMassEntityManager::BuildEntityAsyncUnsafe(const FMassArchetypeHandle & ArchetypeHandle,const FMassEntityHandle & ReservedEntityHandle,const FMassArchetypeSharedFragmentValues & SharedFragmentValues={})
```

[Разбор связанной реализации](symbols-1459.md#sym-1458772)

Комментарий исходника

```
Fully buils an entity with a reserved handle ready to be used by the subsystem
Does not check for synchronous execution and should only be used by processors through the execution context
This should only ever be used by FMassExecutionContext which will validate data access safety.
@param ArchetypeHandle the archetype you want this entity to be
@param ReservedEntityHandle the already reserved handle to use for the new enetity
@param SharedFragmentValues to be associated with the entity
```

<a id="sym-1460289"></a>

## FMassEntityManager::BatchCreateEntitiesAsyncUnsafe

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 998 · prototype

```
UE_API void FMassEntityManager::BatchCreateEntitiesAsyncUnsafe(const FMassArchetypeHandle & ArchetypeHandle,const FMassArchetypeSharedFragmentValues & SharedFragmentValues,const int32 Count,TArray<FMassEntityHandle> & InOutEntities)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458784)

Комментарий исходника

```
A version of CreateEntity that's creating a number of entities (Count) in one go
Unsafe version only for use in processors via ExecutionContext
Note: this does not create or return a FEntityCreationContext because it's assumed that observers are already locked by the processing phase.
@param ArchetypeHandle you want this entity to be
@param SharedFragmentValues to be associated with the entities
@param Count number of entities to create
@param InOutEntities the newly created entities are appended to given array, i.e. the pre-existing content of OutEntities won't be affected by the call
```

<a id="sym-1460290"></a>

## FMassEntityManager::BatchCreateEntitiesAsyncUnsafe

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 999 · function

```
void FMassEntityManager::BatchCreateEntitiesAsyncUnsafe(const FMassArchetypeHandle & ArchetypeHandle,const int32 Count,TArray<FMassEntityHandle> & InOutEntities)
```

AST · строки 999–1002

```
1001 Вызывает BatchCreateEntitiesAsyncUnsafe(ArchetypeHandle, FMassArchetypeSharedFragmentValues(), Count, InOutEntities)
```

<a id="sym-1460291"></a>

## FMassEntityManager::ForEachArchetype

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1008 · function

```
void FMassEntityManager::ForEachArchetype(int32 BeginRange,int32 EndRange,const CallableT & Callable) const
```

AST · строки 1008–1019

```
1010 Если (EndRange > AllArchetypes.Num())
1012   Записывает в EndRange значение AllArchetypes.Num()
1014 Цикл — for (int32 Cursor = BeginRange; Cursor < EndRange; ++Cursor)
1016   Объявляет — FMassArchetypeHandle Handle(AllArchetypes[Cursor]);
1017   Вызывает Callable(*this, Handle)
```

<a id="sym-1460292"></a>

## FMassEntityManager::GetOrCreateConstSharedFragment

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1048 · function

```
const FConstSharedStruct & FMassEntityManager::GetOrCreateConstSharedFragment(const T & Fragment)
```

Границы Ctags · строки 1048–1054

```
1050 Операция — static_assert(UE::Mass::CConstSharedFragment<T>, "Given struct doesn't represent a valid const shared fragment type. Make sure to inherit from FMassConstSharedFragment or one of its child-types.");
1052 Объявляет — const uint32 Hash = UE::StructUtils::GetStructInstanceCrc32(FConstStructView::Make(Fragment));
1053 Возвращает GetOrCreateConstSharedFragmentByHash(Hash, Fragment)
```

<a id="sym-1460293"></a>

## FMassEntityManager::GetOrCreateSharedFragment

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1079 · function

```
const FSharedStruct & FMassEntityManager::GetOrCreateSharedFragment(const T & Fragment)
```

Границы Ctags · строки 1079–1085

```
1081 Операция — static_assert(UE::Mass::CSharedFragment<T>, "Given struct doesn't represent a valid shared fragment type. Make sure to inherit from FMassSharedFragment or one of its child-types.");
1083 Объявляет — const uint32 Hash = UE::StructUtils::GetStructInstanceCrc32(FConstStructView::Make(Fragment));
1084 Возвращает GetOrCreateSharedFragmentByHash(Hash, Fragment)
```

<a id="sym-1460294"></a>

## FMassEntityManager::GetOrCreateConstSharedFragment

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1110 · function

```
const FConstSharedStruct & FMassEntityManager::GetOrCreateConstSharedFragment(TArgs &&...InArgs)
```

Границы Ctags · строки 1110–1117

```
1112 Операция — static_assert(UE::Mass::CConstSharedFragment<T>, "Given struct doesn't represent a valid const shared fragment type. Make sure to inherit from FMassConstSharedFragment or one of its child-types.");
1114 Объявляет — T Struct(Forward<TArgs>(InArgs)...);
1115 Объявляет — const uint32 Hash = UE::StructUtils::GetStructInstanceCrc32(FConstStructView::Make(Struct));
1116 Возвращает GetOrCreateConstSharedFragmentByHash(Hash, MoveTemp(Struct))
```

<a id="sym-1460295"></a>

## FMassEntityManager::GetOrCreateSharedFragment

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1142 · function

```
const FSharedStruct & FMassEntityManager::GetOrCreateSharedFragment(TArgs &&...InArgs)
```

Границы Ctags · строки 1142–1149

```
1144 Операция — static_assert(UE::Mass::CSharedFragment<T>, "Given struct doesn't represent a valid shared fragment type. Make sure to inherit from FMassSharedFragment or one of its child-types.");
1146 Объявляет — T Struct(Forward<TArgs>(InArgs)...);
1147 Объявляет — const uint32 Hash = UE::StructUtils::GetStructInstanceCrc32(FConstStructView::Make(Struct));
1148 Возвращает GetOrCreateSharedFragmentByHash(Hash, MoveTemp(Struct))
```

<a id="sym-1460296"></a>

## FMassEntityManager::GetOrCreateConstSharedFragment

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1163 · function

```
const FConstSharedStruct & FMassEntityManager::GetOrCreateConstSharedFragment(const UScriptStruct & InScriptStruct,const uint8 * InStructMemory)
```

Границы Ctags · строки 1163–1169

```
1165 Вызывает checkf(InScriptStruct.IsChildOf(TBaseStructure<FMassConstSharedFragment>::Get()), TEXT("Given struct doesn't represent a valid const shared fragment type. Make sure to inherit from FMassConstSharedFragment or one of its child-types."))
1167 Объявляет — const uint32 Hash = UE::StructUtils::GetStructInstanceCrc32(InScriptStruct, InStructMemory);
1168 Возвращает GetOrCreateConstSharedFragmentByHash(Hash, &InScriptStruct, InStructMemory)
```

<a id="sym-1460297"></a>

## FMassEntityManager::GetOrCreateSharedFragment

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1183 · function

```
const FSharedStruct & FMassEntityManager::GetOrCreateSharedFragment(const UScriptStruct & InScriptStruct,const uint8 * InStructMemory)
```

Границы Ctags · строки 1183–1189

```
1185 Вызывает checkf(InScriptStruct.IsChildOf(TBaseStructure<FMassSharedFragment>::Get()), TEXT("Given struct doesn't represent a valid shared fragment type. Make sure to inherit from FMassSharedFragment or one of its child-types."))
1187 Объявляет — const uint32 Hash = UE::StructUtils::GetStructInstanceCrc32(InScriptStruct, InStructMemory);
1188 Возвращает GetOrCreateSharedFragmentByHash(Hash, &InScriptStruct, InStructMemory)
```

<a id="sym-1460298"></a>

## FMassEntityManager::GetOrCreateConstSharedFragment

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1227 · function

```
const FConstSharedStruct & FMassEntityManager::GetOrCreateConstSharedFragment(const FConstStructView HashingHelperStruct,TArgs &&...InArgs)
```

Границы Ctags · строки 1227–1234

```
1229 Операция — static_assert(UE::Mass::CConstSharedFragment<T>, "Given struct doesn't represent a valid const shared fragment type. Make sure to inherit from FMassConstSharedFragment or one of its child-types.");
1231 Объявляет — T Fragment(Forward<TArgs>(InArgs)...);
1232 Объявляет — const uint32 Hash = UE::StructUtils::GetStructInstanceCrc32(HashingHelperStruct);
1233 Возвращает GetOrCreateConstSharedFragmentByHash(Hash, MoveTemp(Fragment))
```

<a id="sym-1460299"></a>

## FMassEntityManager::GetOrCreateSharedFragment

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1272 · function

```
const FSharedStruct & FMassEntityManager::GetOrCreateSharedFragment(const FConstStructView HashingHelperStruct,TArgs &&...InArgs)
```

Границы Ctags · строки 1272–1279

```
1274 Операция — static_assert(UE::Mass::CSharedFragment<T>, "Given struct doesn't represent a valid shared fragment type. Make sure to inherit from FMassSharedFragment or one of its child-types.");
1276 Объявляет — T Fragment(Forward<TArgs>(InArgs)...);
1277 Объявляет — const uint32 Hash = UE::StructUtils::GetStructInstanceCrc32(HashingHelperStruct);
1278 Возвращает GetOrCreateSharedFragmentByHash(Hash, MoveTemp(Fragment))
```

<a id="sym-1460300"></a>

## FMassEntityManager::ForEachSharedFragment

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1282 · prototype

```
void FMassEntityManager::ForEachSharedFragment(TFunctionRef<void (T &)> ExecuteFunction)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460370)

<a id="sym-1460301"></a>

## FMassEntityManager::ForEachSharedFragmentConditional

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1285 · prototype

```
void FMassEntityManager::ForEachSharedFragmentConditional(TFunctionRef<bool (T &)> ConditionFunction,TFunctionRef<void (T &)> ExecuteFunction)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460371)

<a id="sym-1460302"></a>

## FMassEntityManager::ForEachConstSharedFragment

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1288 · prototype

```
void FMassEntityManager::ForEachConstSharedFragment(TFunctionRef<void (const T &)> ExecuteFunction)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460372)

<a id="sym-1460303"></a>

## FMassEntityManager::ForEachConstSharedFragmentConditional

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1291 · prototype

```
void FMassEntityManager::ForEachConstSharedFragmentConditional(TFunctionRef<bool (const T &)> ConditionFunction,TFunctionRef<void (const T &)> ExecuteFunction)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460373)

<a id="sym-1460304"></a>

## FMassEntityManager::CreateSparseElementsIterator

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1297 · function

```
UE::Mass::FSparseElementIterator FMassEntityManager::CreateSparseElementsIterator(TNotNull<const UScriptStruct * > ElementType)
```

AST · строки 1297–1302

```
1299 Возвращает UE::Mass::IsA<FMassSparseFragment>(ElementType) ? SparseElementsStorage.CreateElementIterator(ElementType) : UE::Mass::FSparseElementIterator()
```

<a id="sym-1460305"></a>

## FMassEntityManager::CreateSparseElementsIterator

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1306 · function

```
requires UE::Mass::CFragment<T> UE::Mass::FSparseElementIterator FMassEntityManager::CreateSparseElementsIterator()
```

AST · строки 1306–1309

```
1308 Возвращает SparseElementsStorage.CreateElementIterator(T::StaticStruct())
```

<a id="sym-1460306"></a>

## FMassEntityManager::GetRelationManager

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1314 · prototype

```
UE::Mass::FRelationManager & FMassEntityManager::GetRelationManager()
```

[Разбор связанной реализации](symbols-1461.md#sym-1460378)

Комментарий исходника

```
-----------------------------------------------------------------------------
Relations
-----------------------------------------------------------------------------
```

<a id="sym-1460307"></a>

## FMassEntityManager::BatchCreateRelations

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1317 · prototype

```
bool FMassEntityManager::BatchCreateRelations(TArrayView<FMassEntityHandle> Subjects,TArrayView<FMassEntityHandle> Objects)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460379)

<a id="sym-1460308"></a>

## FMassEntityManager::BatchCreateRelations

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1318 · prototype

```
UE_API bool FMassEntityManager::BatchCreateRelations(const UE::Mass::FTypeHandle RelationTypeHandle,TArrayView<FMassEntityHandle> Subjects,TArrayView<FMassEntityHandle> Objects)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458862)

<a id="sym-1460309"></a>

## FMassEntityManager::OnNewTypeRegistered

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1323 · prototype

```
UE_API void FMassEntityManager::OnNewTypeRegistered(UE::Mass::FTypeHandle RegisteredTypeHandle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458860)

Комментарий исходника

```
-----------------------------------------------------------------------------
Type management
-----------------------------------------------------------------------------
```

<a id="sym-1460310"></a>

## FMassEntityManager::OnRelationTypeRegistered

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1326 · prototype

```
void FMassEntityManager::OnRelationTypeRegistered(UE::Mass::FTypeHandle RegisteredTypeHandle,const UE::Mass::FRelationTypeTraits & RelationTypeTraits)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458861)

<a id="sym-1460311"></a>

## FMassEntityManager::MakeEntityBuilder

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1332 · prototype

```
UE_API UE::Mass::FEntityBuilder FMassEntityManager::MakeEntityBuilder()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458859)

Комментарий исходника

```
-----------------------------------------------------------------------------
Entity Builder
-----------------------------------------------------------------------------
```

<a id="sym-1460312"></a>

## FMassEntityManager::GetTypeManager

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1337 · prototype

```
const UE::Mass::FTypeManager & FMassEntityManager::GetTypeManager() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460374)

Комментарий исходника

```
-----------------------------------------------------------------------------
Sub-Managers
-----------------------------------------------------------------------------
```

<a id="sym-1460313"></a>

## FMassEntityManager::GetTypeManager

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1338 · prototype

```
UE::Mass::FTypeManager & FMassEntityManager::GetTypeManager()
```

[Разбор связанной реализации](symbols-1461.md#sym-1460375)

<a id="sym-1460314"></a>

## FMassEntityManager::GetObserverManager

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1340 · function

```
FMassObserverManager & FMassEntityManager::GetObserverManager()
```

Границы Ctags · строки 1340–1343

```
1342 Возвращает ObserverManager
```

<a id="sym-1460315"></a>

## FMassEntityManager::GetOnNewArchetypeEvent

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1345 · function

```
FOnNewArchetypeDelegate & FMassEntityManager::GetOnNewArchetypeEvent()
```

Границы Ctags · строки 1345–1348

```
1347 Возвращает OnNewArchetypeEvent
```

<a id="sym-1460316"></a>

## FMassEntityManager::GetWorld

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1353 · function

```
UWorld * FMassEntityManager::GetWorld() const
```

AST · строки 1353–1356

```
1355 Возвращает Owner.IsValid() ? Owner->GetWorld() : nullptr
```

<a id="sym-1460317"></a>

## FMassEntityManager::GetOwner

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1357 · function

```
UObject * FMassEntityManager::GetOwner() const
```

Возвращает результат Owner.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1357–1360

```
1359 Возвращает Owner.Get()
```

<a id="sym-1460318"></a>

## FMassEntityManager::IsDuringEntityCreation

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1362 · prototype

```
bool FMassEntityManager::IsDuringEntityCreation() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460376)

<a id="sym-1460319"></a>

## FMassEntityManager::SetDebugName

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1364 · prototype

```
UE_API void FMassEntityManager::SetDebugName(const FString & NewDebugGame)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458864)

<a id="sym-1460320"></a>

## FMassEntityManager::DebugPrintArchetypes

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1366 · prototype

```
UE_API void FMassEntityManager::DebugPrintArchetypes(FOutputDevice & Ar,const bool bIncludeEmpty=true) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458865)

<a id="sym-1460321"></a>

## FMassEntityManager::DebugGetArchetypesStringDetails

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1367 · prototype

```
UE_API void FMassEntityManager::DebugGetArchetypesStringDetails(FOutputDevice & Ar,const bool bIncludeEmpty=true) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458866)

<a id="sym-1460322"></a>

## FMassEntityManager::DebugGetArchetypeFragmentTypes

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1368 · prototype

```
UE_API void FMassEntityManager::DebugGetArchetypeFragmentTypes(const FMassArchetypeHandle & Archetype,TArray<const UScriptStruct * > & InOutFragmentList) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458867)

<a id="sym-1460323"></a>

## FMassEntityManager::DebugGetArchetypeEntitiesCount

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1369 · prototype

```
UE_API int32 FMassEntityManager::DebugGetArchetypeEntitiesCount(const FMassArchetypeHandle & Archetype) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458868)

<a id="sym-1460324"></a>

## FMassEntityManager::DebugGetArchetypeEntitiesCountPerChunk

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1370 · prototype

```
UE_API int32 FMassEntityManager::DebugGetArchetypeEntitiesCountPerChunk(const FMassArchetypeHandle & Archetype) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458869)

<a id="sym-1460325"></a>

## FMassEntityManager::DebugGetEntityCount

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1371 · prototype

```
UE_API int32 FMassEntityManager::DebugGetEntityCount() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458870)

<a id="sym-1460326"></a>

## FMassEntityManager::DebugGetArchetypesCount

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1372 · prototype

```
UE_API int32 FMassEntityManager::DebugGetArchetypesCount() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458871)

<a id="sym-1460327"></a>

## FMassEntityManager::DebugRemoveAllEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1373 · prototype

```
UE_API void FMassEntityManager::DebugRemoveAllEntities()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458872)

<a id="sym-1460328"></a>

## FMassEntityManager::DebugForceArchetypeDataVersionBump

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1374 · prototype

```
UE_API void FMassEntityManager::DebugForceArchetypeDataVersionBump()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458873)

<a id="sym-1460329"></a>

## FMassEntityManager::DebugGetArchetypeStrings

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1375 · prototype

```
UE_API void FMassEntityManager::DebugGetArchetypeStrings(const FMassArchetypeHandle & Archetype,TArray<FName> & OutFragmentNames,TArray<FName> & OutTagNames)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458874)

<a id="sym-1460330"></a>

## FMassEntityManager::DebugGetEntityIndexHandle

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1377 · prototype

```
UE_API FMassEntityHandle FMassEntityManager::DebugGetEntityIndexHandle(const int32 EntityIndex) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458875)

<a id="sym-1460331"></a>

## FMassEntityManager::DebugGetName

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1378 · prototype

```
UE_API const FString & FMassEntityManager::DebugGetName() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458876)

<a id="sym-1460332"></a>

## FMassEntityManager::DebugEnableDebugFeature

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1387 · prototype

```
UE_API void FMassEntityManager::DebugEnableDebugFeature(EDebugFeatures Features)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458877)

<a id="sym-1460333"></a>

## FMassEntityManager::DebugDisableDebugFeature

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1388 · prototype

```
UE_API void FMassEntityManager::DebugDisableDebugFeature(EDebugFeatures Features)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458878)

<a id="sym-1460334"></a>

## FMassEntityManager::DebugHasAllDebugFeatures

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1389 · prototype

```
UE_API bool FMassEntityManager::DebugHasAllDebugFeatures(EDebugFeatures Features) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458879)

<a id="sym-1460335"></a>

## FMassEntityManager::GetRequirementAccessDetector

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1391 · prototype

```
UE_API FMassRequirementAccessDetector & FMassEntityManager::GetRequirementAccessDetector()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458880)

<a id="sym-1460336"></a>

## FMassEntityManager::DebugGetEntityStorageInterface

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1394 · prototype

```
UE_API UE::Mass::FStorageType & FMassEntityManager::DebugGetEntityStorageInterface()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458881)

Комментарий исходника

```
For use by the friend MassDebugger
```

<a id="sym-1460337"></a>

## FMassEntityManager::DebugGetEntityStorageInterface

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1396 · prototype

```
UE_API const UE::Mass::FStorageType & FMassEntityManager::DebugGetEntityStorageInterface() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458882)

Комментарий исходника

```
For use by the friend MassDebugger
```

<a id="sym-1460338"></a>

## FMassEntityManager::DebugHasCommandsToFlush

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1398 · prototype

```
UE_API bool FMassEntityManager::DebugHasCommandsToFlush() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458883)

<a id="sym-1460339"></a>

## FMassEntityManager::DebugGetSparseElementsStorage

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1400 · prototype

```
UE_API UE::Mass::FSparseElementsStorage & FMassEntityManager::DebugGetSparseElementsStorage()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458884)

<a id="sym-1460340"></a>

## FMassEntityManager::OnPostFork

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1405 · prototype

```
UE_API void FMassEntityManager::OnPostFork(EForkProcessRole Role)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458748)

Комментарий исходника

```
Called on the child process upon process's forking
```

<a id="sym-1460341"></a>

## FMassEntityManager::GetMatchingArchetypes

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1407 · prototype

```
UE_API void FMassEntityManager::GetMatchingArchetypes(const FMassFragmentRequirements & Requirements,TArray<FMassArchetypeHandle> & OutValidArchetypes,const uint32 FromArchetypeDataVersion) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458850)

<a id="sym-1460342"></a>

## FMassEntityManager::InternalCreateSimilarArchetype

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1413 · prototype

```
UE_API FMassArchetypeHandle FMassEntityManager::InternalCreateSimilarArchetype(const TSharedPtr<FMassArchetypeData> & SourceArchetype,FMassElementBitSet && NewCompositionBitSet)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458758)

Комментарий исходника

```
A "similar" archetype is an archetype exactly the same as SourceArchetype except for one composition aspect 
like Fragments or "Tags"
```

<a id="sym-1460343"></a>

## FMassEntityManager::InternalCreateSimilarArchetype

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1414 · prototype

```
UE_API FMassArchetypeHandle FMassEntityManager::InternalCreateSimilarArchetype(const TSharedPtr<FMassArchetypeData> & SourceArchetype,const UE::Mass::FArchetypeGroups & GroupsOverride)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458759)

<a id="sym-1460344"></a>

## FMassEntityManager::InternalCreateSimilarArchetype

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1415 · prototype

```
UE_API FMassArchetypeHandle FMassEntityManager::InternalCreateSimilarArchetype(const FMassArchetypeData & SourceArchetypeRef,FMassArchetypeCompositionDescriptor && NewComposition,const UE::Mass::FArchetypeGroups & GroupsOverride)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458760)

<a id="sym-1460345"></a>

## FMassEntityManager::InternalAppendFragmentsAndTagsToArchetypeCompositionDescriptor

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1417 · prototype

```
UE_API void FMassEntityManager::InternalAppendFragmentsAndTagsToArchetypeCompositionDescriptor(FMassArchetypeCompositionDescriptor & InOutComposition,TConstArrayView<const UScriptStruct * > FragmentsAndTagsList) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458761)

<a id="sym-1460346"></a>

## FMassEntityManager::InternalBatchRemoveSharedFragmentsFromEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1421 · prototype

```
void FMassEntityManager::InternalBatchRemoveSharedFragmentsFromEntities(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,const FMassElementBitSet & ElementsToRemoveBitSet,const FMassSharedFragmentBitSet * SharedFragmentToRemoveBitSet,const FMassConstSharedFragmentBitSet * ConstSharedFragmentToRemoveBitSet)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458836)

<a id="sym-1460347"></a>

## FMassEntityManager::InternalBuildEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1427 · prototype

```
void FMassEntityManager::InternalBuildEntity(FMassEntityHandle EntityHandle,const FMassArchetypeHandle & ArchetypeHandle,const FMassArchetypeSharedFragmentValues & SharedFragmentValues)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458802)

<a id="sym-1460348"></a>

## FMassEntityManager::InternalReleaseEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1428 · prototype

```
void FMassEntityManager::InternalReleaseEntity(FMassEntityHandle EntityHandle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458803)

<a id="sym-1460349"></a>

## FMassEntityManager::InternalAddFragmentListToEntityChecked

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1434 · prototype

```
FMassElementBitSet FMassEntityManager::InternalAddFragmentListToEntityChecked(FMassEntityHandle EntityHandle,const FMassElementBitSet & FragmentList)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458804)

Комментарий исходника

```
Adds fragments in FragmentList to the entity indicated by EntityHandle. Only the unique fragments will be added.
 @return Bitset for the added fragments (might be empty or a subset of `InFragments` depending on the current archetype fragments)
```

<a id="sym-1460350"></a>

## FMassEntityManager::InternalAddFragmentListToEntity

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1440 · prototype

```
void FMassEntityManager::InternalAddFragmentListToEntity(FMassEntityHandle EntityHandle,const FMassElementBitSet & FragmentList)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458805)

Комментарий исходника

```
Similar to InternalAddFragmentListToEntity but expects NewFragmentList not overlapping with current entity's
 fragment list. It's callers responsibility to ensure that's true. Failing this will cause a `check` fail.
```

<a id="sym-1460351"></a>

## FMassEntityManager::InternalGetFragmentDataChecked

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1442 · prototype

```
UE_API void * FMassEntityManager::InternalGetFragmentDataChecked(FMassEntityHandle EntityHandle,const UScriptStruct * FragmentType) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458841)

Комментарий исходника

```
Note that it's the caller's responsibility to ensure `FragmentType` is a kind of FMassFragment
```

<a id="sym-1460352"></a>

## FMassEntityManager::InternalGetFragmentDataPtr

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1444 · prototype

```
UE_API void * FMassEntityManager::InternalGetFragmentDataPtr(FMassEntityHandle EntityHandle,const UScriptStruct * FragmentType) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458842)

Комментарий исходника

```
Note that it's the caller's responsibility to ensure `FragmentType` is a kind of FMassFragment
```

<a id="sym-1460353"></a>

## FMassEntityManager::InternalGetConstSharedFragmentPtr

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1446 · prototype

```
UE_API const FConstSharedStruct * FMassEntityManager::InternalGetConstSharedFragmentPtr(FMassEntityHandle EntityHandle,const UScriptStruct * ConstSharedFragmentType) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458843)

Комментарий исходника

```
Note that it's the caller's responsibility to ensure `ConstSharedFragmentType` is a kind of FMassSharedFragment
```

<a id="sym-1460354"></a>

## FMassEntityManager::InternalGetSharedFragmentPtr

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1448 · prototype

```
UE_API const FSharedStruct * FMassEntityManager::InternalGetSharedFragmentPtr(FMassEntityHandle EntityHandle,const UScriptStruct * SharedFragmentType) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458844)

Комментарий исходника

```
Note that it's the caller's responsibility to ensure `SharedFragmentType` is a kind of FMassSharedFragment
```

<a id="sym-1460355"></a>

## FMassEntityManager::InternalBatchCreateReservedEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1450 · prototype

```
TSharedPtr<FMassEntityManager::FEntityCreationContext> FMassEntityManager::InternalBatchCreateReservedEntities(const FMassArchetypeHandle & ArchetypeHandle,const FMassArchetypeSharedFragmentValues & SharedFragmentValues,TConstArrayView<FMassEntityHandle> ReservedEntities,const bool bCreateContext)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458785)

<a id="sym-1460356"></a>

## FMassEntityManager::GetEntityStorageInterface

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1454 · function

```
UE::Mass::FStorageType & FMassEntityManager::GetEntityStorageInterface() const
```

Границы Ctags с фрагментами · строки 1454–1483

```
1456 Ветка препроцессора — #if WITH_MASS_CONCURRENT_RESERVE
1457   Объявляет — using namespace UE::Mass;
1458   Операция — struct StorageSelector { UE::Mass::IEntityStorageInterface* operator()(FEmptyVariantState&) const { checkf(false, TEXT("Attempt to use EntityStorageInterface without initialization")); return nullptr; } PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Mass::IEntityStorageInterface* operator()(FSingleThreadedEntityStorage& Storage) const PRAGMA_ENABLE_DEPRECATION_WARNINGS { return &Storage; } UE::Mass::IEntityStorageInterface* operator()(FConcurrentEntityStorage& Storage) const { return &Storage; } }
1477   Объявляет — UE::Mass::IEntityStorageInterface* Interface = Visit(StorageSelector{}, EntityStorage);
1479   Возвращает *Interface
1480   Ветка препроцессора — #else
1481     Возвращает EntityStorage.Get<UE::Mass::FSingleThreadedEntityStorage>()
```

<a id="sym-1460357"></a>

## FMassEntityManager::GetEntityStorageInterface::StorageSelector::operator ()

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1460 · function

```
UE::Mass::IEntityStorageInterface * FMassEntityManager::GetEntityStorageInterface::StorageSelector::operator ()(FEmptyVariantState &) const
```

AST · строки 1460–1464

```
1462 Вызывает checkf(false, TEXT("Attempt to use EntityStorageInterface without initialization"))
1463 Возвращает nullptr
```

<a id="sym-1460358"></a>

## FMassEntityManager::GetEntityStorageInterface::StorageSelector::operator ()

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1466 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Mass::IEntityStorageInterface * FMassEntityManager::GetEntityStorageInterface::StorageSelector::operator ()(FSingleThreadedEntityStorage & Storage) const
```

Применяет унарный оператор & к Storage и возвращает результат.

AST · строки 1466–1470

```
1469 Возвращает &Storage
```

<a id="sym-1460359"></a>

## FMassEntityManager::GetEntityStorageInterface::StorageSelector::operator ()

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1471 · function

```
UE::Mass::IEntityStorageInterface * FMassEntityManager::GetEntityStorageInterface::StorageSelector::operator ()(FConcurrentEntityStorage & Storage) const
```

Применяет унарный оператор & к Storage и возвращает результат.

AST · строки 1471–1474

```
1473 Возвращает &Storage
```

<a id="sym-1460360"></a>

## FMassEntityManager::DebugDoCollectionsOverlapCreationContext

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1485 · prototype

```
bool FMassEntityManager::DebugDoCollectionsOverlapCreationContext(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458863)

<a id="sym-1460361"></a>

## FMassEntityManager::TSharedFragmentsContainer::Find

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1523 · function

```
TArray<TSharedStructType> * FMassEntityManager::TSharedFragmentsContainer::Find(const UScriptStruct * Type)
```

Возвращает результат TypeToInstanceMap.Find с аргументами Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1523–1526

```
1525 Возвращает TypeToInstanceMap.Find(Type)
```

<a id="sym-1460362"></a>

## FMassEntityManager::TSharedFragmentsContainer::FindOrAdd

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1528 · function

```
TSharedStructType & FMassEntityManager::TSharedFragmentsContainer::FindOrAdd(const uint32 Hash,const UScriptStruct * Type,const uint8 * Data)
```

Границы Ctags · строки 1528–1544

```
1530 Цикл — for (TMultiMap<uint32, int32>::TConstKeyIterator It = HashToInstanceIndexMap.CreateConstKeyIterator(Hash); It; ++It)
1532   Объявляет — TSharedStructType& Instance = Instances[It.Value()];
1534   Если (Instance.GetScriptStruct() == Type && Type->CompareScriptStruct(Instance.GetMemory(), Data, PPF_None))
1537     Возвращает Instance
1541 Объявляет — int32 Index = Add(TSharedStructType::Make(Type, Data));
1542 Вызывает HashToInstanceIndexMap.Add(Hash, Index)
1543 Возвращает Instances[Index]
```

<a id="sym-1460363"></a>

## FMassEntityManager::TSharedFragmentsContainer::FindOrAdd

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1547 · function

```
TSharedStructType & FMassEntityManager::TSharedFragmentsContainer::FindOrAdd(const uint32 Hash,TArgs &&...InArgs)
```

Границы Ctags · строки 1547–1566

```
1550 Объявляет — TSharedStructType TempInstance = TSharedStructType::template Make<T>(Forward<TArgs>(InArgs)...);
1552 Цикл — for (TMultiMap<uint32, int32>::TConstKeyIterator It = HashToInstanceIndexMap.CreateConstKeyIterator(Hash); It; ++It)
1554   Объявляет — TSharedStructType& Instance = Instances[It.Value()];
1556   Если (Instance.GetScriptStruct() == T::StaticStruct() && T::StaticStruct()->CompareScriptStruct(Instance.GetMemory(), TempInstance.GetMemory(), PPF_None))
1559     Возвращает Instance
1563 Объявляет — int32 Index = Add(MoveTemp(TempInstance));
1564 Вызывает HashToInstanceIndexMap.Add(Hash, Index)
1565 Возвращает Instances[Index]
```

<a id="sym-1460364"></a>

## FMassEntityManager::TSharedFragmentsContainer::operator []

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1568 · function

```
TSharedStructType & FMassEntityManager::TSharedFragmentsContainer::operator [](const int32 Index)
```

Возвращает результат индексирования Instances значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Instances.

Границы Ctags · строки 1568–1571

```
1570 Возвращает Instances[Index]
```

<a id="sym-1460365"></a>

## FMassEntityManager::TSharedFragmentsContainer::GetAllInstances

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1573 · function

```
TArrayView<TSharedStructType> FMassEntityManager::TSharedFragmentsContainer::GetAllInstances()
```

AST · строки 1573–1576

```
1575 Возвращает Instances
```

<a id="sym-1460366"></a>

## FMassEntityManager::TSharedFragmentsContainer::Add

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1579 · function

```
int32 FMassEntityManager::TSharedFragmentsContainer::Add(TSharedStructType && SharedStruct)
```

AST · строки 1579–1587

```
1581 Объявляет — TArray<TSharedStructType>& InstancesOfType = TypeToInstanceMap.FindOrAdd(SharedStruct.GetScriptStruct(), {});
1582 Объявляет — const int32 Index = Instances.Add(Forward<TSharedStructType>(SharedStruct));
1585 Вызывает InstancesOfType.Add(Instances[Index])
1586 Возвращает Index
```

<a id="sym-1460367"></a>

## FMassEntityManager::AddElementToEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1650 · function

```
void FMassEntityManager::AddElementToEntities(TConstArrayView<FMassEntityHandle> Entities,TNotNull<const UScriptStruct * > ElementType)
```

Передаёт управление BatchAddElementToEntities с аргументами Entities, ElementType. Сам вызов записан как отдельная инструкция.

AST · строки 1650–1653

```
1652 Вызывает BatchAddElementToEntities(Entities, ElementType)
```

<a id="sym-1460368"></a>

## FMassEntityManager::RemoveElementFromEntities

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1655 · function

```
void FMassEntityManager::RemoveElementFromEntities(TConstArrayView<FMassEntityHandle> Entities,TNotNull<const UScriptStruct * > ElementType)
```

Передаёт управление BatchRemoveElementFromEntities с аргументами Entities, ElementType. Сам вызов записан как отдельная инструкция.

AST · строки 1655–1658

```
1657 Вызывает BatchRemoveElementFromEntities(Entities, ElementType)
```

<a id="sym-1460369"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1666 · prototype

```
ENUM_CLASS_FLAGS(FMassEntityManager::EDebugFeatures)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1460370"></a>

## FMassEntityManager::ForEachSharedFragment

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1670 · function

```
void FMassEntityManager::ForEachSharedFragment(TFunctionRef<void (T &)> ExecuteFunction)
```

AST · строки 1670–1679

```
1672 Если (TArray<FSharedStruct>* InstancesOfType = SharedFragmentsContainer.Find(T::StaticStruct()))
1674   Перебор — for (const FSharedStruct& SharedStruct : *InstancesOfType)
1676     Вызывает ExecuteFunction(SharedStruct.Get<T>())
```

<a id="sym-1460371"></a>

## FMassEntityManager::ForEachSharedFragmentConditional

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1682 · function

```
void FMassEntityManager::ForEachSharedFragmentConditional(TFunctionRef<bool (T &)> ConditionFunction,TFunctionRef<void (T &)> ExecuteFunction)
```

AST · строки 1682–1695

```
1684 Если (TArray<FSharedStruct>* InstancesOfType = SharedFragmentsContainer.Find(T::StaticStruct()))
1686   Перебор — for (const FSharedStruct& SharedStruct : *InstancesOfType)
1688     Объявляет — T& StructInstanceRef = SharedStruct.Get<T>();
1689     Если (ConditionFunction(StructInstanceRef))
1691       Вызывает ExecuteFunction(StructInstanceRef)
```

<a id="sym-1460372"></a>

## FMassEntityManager::ForEachConstSharedFragment

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1698 · function

```
void FMassEntityManager::ForEachConstSharedFragment(TFunctionRef<void (const T &)> ExecuteFunction)
```

AST · строки 1698–1707

```
1700 Если (TArray<FConstSharedStruct>* InstancesOfType = ConstSharedFragmentsContainer.Find(T::StaticStruct()))
1702   Перебор — for (const FConstSharedStruct& SharedStruct : *InstancesOfType)
1704     Вызывает ExecuteFunction(SharedStruct.Get<const T>())
```

<a id="sym-1460373"></a>

## FMassEntityManager::ForEachConstSharedFragmentConditional

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1710 · function

```
void FMassEntityManager::ForEachConstSharedFragmentConditional(TFunctionRef<bool (const T &)> ConditionFunction,TFunctionRef<void (const T &)> ExecuteFunction)
```

AST · строки 1710–1723

```
1712 Если (TArray<FConstSharedStruct>* InstancesOfType = ConstSharedFragmentsContainer.Find(T::StaticStruct()))
1714   Перебор — for (const FConstSharedStruct& SharedStruct : *InstancesOfType)
1716     Объявляет — const T& StructInstanceRef = SharedStruct.Get<const T>();
1717     Если (ConditionFunction(StructInstanceRef))
1719       Вызывает ExecuteFunction(StructInstanceRef)
```

<a id="sym-1460374"></a>

## FMassEntityManager::GetTypeManager

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1725 · function

```
const UE::Mass::FTypeManager & FMassEntityManager::GetTypeManager() const
```

Границы Ctags · строки 1725–1728

```
1727 Возвращает *TypeManager
```

<a id="sym-1460375"></a>

## FMassEntityManager::GetTypeManager

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1730 · function

```
UE::Mass::FTypeManager & FMassEntityManager::GetTypeManager()
```

Границы Ctags · строки 1730–1733

```
1732 Возвращает *TypeManager
```

<a id="sym-1460376"></a>

## FMassEntityManager::IsDuringEntityCreation

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1735 · function

```
bool FMassEntityManager::IsDuringEntityCreation() const
```

AST · строки 1735–1738

```
1737 Возвращает ObserverManager.GetCreationContext().IsValid()
```

<a id="sym-1460377"></a>

## FMassEntityManager::GetOrMakeObserversLock

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1740 · function

```
TSharedRef<FMassObserverManager::FObserverLock> FMassEntityManager::GetOrMakeObserversLock()
```

Возвращает результат ObserverManager.GetOrMakeObserverLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1740–1743

```
1742 Возвращает ObserverManager.GetOrMakeObserverLock()
```

<a id="sym-1460378"></a>

## FMassEntityManager::GetRelationManager

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1745 · function

```
UE::Mass::FRelationManager & FMassEntityManager::GetRelationManager()
```

Границы Ctags · строки 1745–1748

```
1747 Возвращает RelationManager
```

<a id="sym-1460379"></a>

## FMassEntityManager::BatchCreateRelations

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1751 · function

```
bool FMassEntityManager::BatchCreateRelations(TArrayView<FMassEntityHandle> Subjects,TArrayView<FMassEntityHandle> Objects)
```

AST · строки 1751–1754

```
1753 Возвращает BatchCreateRelations(UE::Mass::FTypeManager::MakeTypeHandle(T::StaticStruct()), Subjects, Objects)
```

<a id="sym-1460380"></a>

## FMassEntityManager::SetEntityFragmentValues

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1756 · function

```
void FMassEntityManager::SetEntityFragmentValues(FMassEntityHandle EntityHandle,TArrayView<const FInstancedStruct> FragmentInstanceList)
```

AST · строки 1756–1759

```
1758 Вызывает SetEntityFragmentValues<FInstancedStruct>(EntityHandle, FragmentInstanceList)
```

<a id="sym-1460381"></a>

## FMassEntityManager::BatchSetEntityFragmentValues

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1761 · function

```
void FMassEntityManager::BatchSetEntityFragmentValues(const FMassArchetypeEntityCollection & SparseEntities,TArrayView<const FInstancedStruct> FragmentInstanceList)
```

AST · строки 1761–1764

```
1763 Вызывает BatchSetEntityFragmentValues<FInstancedStruct>(SparseEntities, FragmentInstanceList)
```

<a id="sym-1460382"></a>

## FMassEntityManager::BatchSetEntityFragmentValues

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1766 · function

```
void FMassEntityManager::BatchSetEntityFragmentValues(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,TArrayView<const FInstancedStruct> FragmentInstanceList)
```

AST · строки 1766–1769

```
1768 Вызывает BatchSetEntityFragmentValues<FInstancedStruct>(EntityCollections, FragmentInstanceList)
```

<a id="sym-1460383"></a>

## FMassEntityManager::SetEntityFragmentValues

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1771 · prototype

```
UE_API void FMassEntityManager::SetEntityFragmentValues(FMassEntityHandle EntityHandle,TConstArrayView<FInstancedStruct> FragmentInstanceList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1460384"></a>

## FMassEntityManager::SetEntityFragmentValues

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1772 · prototype

```
UE_API void FMassEntityManager::SetEntityFragmentValues(FMassEntityHandle EntityHandle,TConstArrayView<FStructView> FragmentInstanceList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1460385"></a>

## FMassEntityManager::SetEntityFragmentValues

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1773 · prototype

```
UE_API void FMassEntityManager::SetEntityFragmentValues(FMassEntityHandle EntityHandle,TConstArrayView<FConstStructView> FragmentInstanceList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1460386"></a>

## FMassEntityManager::BatchSetEntityFragmentValues

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1774 · prototype

```
UE_API void FMassEntityManager::BatchSetEntityFragmentValues(const FMassArchetypeEntityCollection & SparseEntities,TConstArrayView<FInstancedStruct> FragmentInstanceList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1460387"></a>

## FMassEntityManager::BatchSetEntityFragmentValues

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1775 · prototype

```
UE_API void FMassEntityManager::BatchSetEntityFragmentValues(const FMassArchetypeEntityCollection & SparseEntities,TConstArrayView<FStructView> FragmentInstanceList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1460388"></a>

## FMassEntityManager::BatchSetEntityFragmentValues

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1776 · prototype

```
UE_API void FMassEntityManager::BatchSetEntityFragmentValues(const FMassArchetypeEntityCollection & SparseEntities,TConstArrayView<FConstStructView> FragmentInstanceList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1460389"></a>

## FMassEntityManager::BatchSetEntityFragmentValues

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1777 · prototype

```
UE_API void FMassEntityManager::BatchSetEntityFragmentValues(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,TConstArrayView<FInstancedStruct> FragmentInstanceList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1460390"></a>

## FMassEntityManager::BatchSetEntityFragmentValues

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1778 · prototype

```
UE_API void FMassEntityManager::BatchSetEntityFragmentValues(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,TConstArrayView<FStructView> FragmentInstanceList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1460391"></a>

## FMassEntityManager::BatchSetEntityFragmentValues

Source/Runtime/MassEntity/Public/MassEntityManager.h, строка 1779 · prototype

```
UE_API void FMassEntityManager::BatchSetEntityFragmentValues(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,TConstArrayView<FConstStructView> FragmentInstanceList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1460392"></a>

## UE::Mass::IEntityStorageInterface::~IEntityStorageInterface

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 68 · prototype

```
UE::Mass::IEntityStorageInterface::~IEntityStorageInterface()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1460393"></a>

## UE::Mass::IEntityStorageInterface::GetArchetype

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 70 · prototype

```
FMassArchetypeData * UE::Mass::IEntityStorageInterface::GetArchetype(int32 Index)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1460394"></a>

## UE::Mass::IEntityStorageInterface::GetArchetype

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 71 · prototype

```
const FMassArchetypeData * UE::Mass::IEntityStorageInterface::GetArchetype(int32 Index) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1460395"></a>

## UE::Mass::IEntityStorageInterface::GetArchetypeAsShared

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 72 · prototype

```
TSharedPtr<FMassArchetypeData> & UE::Mass::IEntityStorageInterface::GetArchetypeAsShared(int32 Index)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1460396"></a>

## UE::Mass::IEntityStorageInterface::GetArchetypeAsShared

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 73 · prototype

```
const TSharedPtr<FMassArchetypeData> & UE::Mass::IEntityStorageInterface::GetArchetypeAsShared(int32 Index) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1460397"></a>

## UE::Mass::IEntityStorageInterface::SetArchetypeFromShared

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 75 · prototype

```
void UE::Mass::IEntityStorageInterface::SetArchetypeFromShared(int32 Index,TSharedPtr<FMassArchetypeData> & Archetype)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1460398"></a>

## UE::Mass::IEntityStorageInterface::SetArchetypeFromShared

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 76 · prototype

```
void UE::Mass::IEntityStorageInterface::SetArchetypeFromShared(int32 Index,const TSharedPtr<FMassArchetypeData> & Archetype)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1460399"></a>

## UE::Mass::IEntityStorageInterface::GetEntityState

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 82 · prototype

```
EEntityState UE::Mass::IEntityStorageInterface::GetEntityState(int32 Index) const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1460400"></a>

## UE::Mass::IEntityStorageInterface::GetSerialNumber

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 84 · prototype

```
int32 UE::Mass::IEntityStorageInterface::GetSerialNumber(int32 Index) const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1460401"></a>

## UE::Mass::IEntityStorageInterface::IsValidIndex

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 87 · prototype

```
bool UE::Mass::IEntityStorageInterface::IsValidIndex(int32 Index) const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1460402"></a>

## UE::Mass::IEntityStorageInterface::IsValidHandle

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 93 · prototype

```
bool UE::Mass::IEntityStorageInterface::IsValidHandle(FMassEntityHandle EntityHandle) const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1460403"></a>

## UE::Mass::IEntityStorageInterface::IsEntityActive

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 95 · prototype

```
bool UE::Mass::IEntityStorageInterface::IsEntityActive(FMassEntityHandle EntityHandle) const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1460404"></a>

## UE::Mass::IEntityStorageInterface::GetAllocatedSize

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 97 · prototype

```
SIZE_T UE::Mass::IEntityStorageInterface::GetAllocatedSize() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1460405"></a>

## UE::Mass::IEntityStorageInterface::IsValid

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 100 · prototype

```
bool UE::Mass::IEntityStorageInterface::IsValid(int32 Index) const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1460406"></a>

## UE::Mass::IEntityStorageInterface::AcquireOne

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 103 · prototype

```
FMassEntityHandle UE::Mass::IEntityStorageInterface::AcquireOne()
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1460407"></a>

## UE::Mass::IEntityStorageInterface::Acquire

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 108 · prototype

```
int32 UE::Mass::IEntityStorageInterface::Acquire(const int32 Count,TArray<FMassEntityHandle> & OutEntityHandles)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458885)

Комментарий исходника

```
@return number of entities actually added
```

<a id="sym-1460408"></a>

## UE::Mass::IEntityStorageInterface::Acquire

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 109 · prototype

```
int32 UE::Mass::IEntityStorageInterface::Acquire(TArrayView<FMassEntityHandle> OutEntityHandles)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1460409"></a>

## UE::Mass::IEntityStorageInterface::Release

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 111 · prototype

```
int32 UE::Mass::IEntityStorageInterface::Release(TConstArrayView<FMassEntityHandle> Handles)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1460410"></a>

## UE::Mass::IEntityStorageInterface::ReleaseOne

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 112 · prototype

```
int32 UE::Mass::IEntityStorageInterface::ReleaseOne(FMassEntityHandle Handles)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1460411"></a>

## UE::Mass::IEntityStorageInterface::ForceRelease

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 118 · prototype

```
int32 UE::Mass::IEntityStorageInterface::ForceRelease(TConstArrayView<FMassEntityHandle> Handles)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1460412"></a>

## UE::Mass::IEntityStorageInterface::ForceReleaseOne

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 119 · prototype

```
int32 UE::Mass::IEntityStorageInterface::ForceReleaseOne(FMassEntityHandle Handle)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1460413"></a>

## UE::Mass::IEntityStorageInterface::Num

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 125 · prototype

```
int32 UE::Mass::IEntityStorageInterface::Num() const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1460414"></a>

## UE::Mass::IEntityStorageInterface::ComputeFreeSize

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 131 · prototype

```
int32 UE::Mass::IEntityStorageInterface::ComputeFreeSize() const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1460415"></a>

## UE::Mass::FSingleThreadedEntityStorage::Initialize

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 147 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UE::Mass::FSingleThreadedEntityStorage::Initialize(const FMassEntityManager_InitParams_SingleThreaded &)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458886)

<a id="sym-1460416"></a>

## UE::Mass::FSingleThreadedEntityStorage::GetArchetype

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 149 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FMassArchetypeData * UE::Mass::FSingleThreadedEntityStorage::GetArchetype(int32 Index)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458887)

<a id="sym-1460417"></a>

## UE::Mass::FSingleThreadedEntityStorage::GetArchetype

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 150 · prototype

```
const FMassArchetypeData * UE::Mass::FSingleThreadedEntityStorage::GetArchetype(int32 Index) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458888)

<a id="sym-1460418"></a>

## UE::Mass::FSingleThreadedEntityStorage::GetArchetypeAsShared

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 151 · prototype

```
TSharedPtr<FMassArchetypeData> & UE::Mass::FSingleThreadedEntityStorage::GetArchetypeAsShared(int32 Index)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458889)

<a id="sym-1460419"></a>

## UE::Mass::FSingleThreadedEntityStorage::GetArchetypeAsShared

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 152 · prototype

```
const TSharedPtr<FMassArchetypeData> & UE::Mass::FSingleThreadedEntityStorage::GetArchetypeAsShared(int32 Index) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458890)

<a id="sym-1460420"></a>

## UE::Mass::FSingleThreadedEntityStorage::SetArchetypeFromShared

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 153 · prototype

```
void UE::Mass::FSingleThreadedEntityStorage::SetArchetypeFromShared(int32 Index,TSharedPtr<FMassArchetypeData> &)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458891)

<a id="sym-1460421"></a>

## UE::Mass::FSingleThreadedEntityStorage::SetArchetypeFromShared

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 154 · prototype

```
void UE::Mass::FSingleThreadedEntityStorage::SetArchetypeFromShared(int32 Index,const TSharedPtr<FMassArchetypeData> &)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458892)

<a id="sym-1460422"></a>

## UE::Mass::FSingleThreadedEntityStorage::GetEntityState

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 155 · prototype

```
EEntityState UE::Mass::FSingleThreadedEntityStorage::GetEntityState(int32 Index) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458893)

<a id="sym-1460423"></a>

## UE::Mass::FSingleThreadedEntityStorage::GetSerialNumber

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 156 · prototype

```
int32 UE::Mass::FSingleThreadedEntityStorage::GetSerialNumber(int32 Index) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458894)

<a id="sym-1460424"></a>

## UE::Mass::FSingleThreadedEntityStorage::IsValidIndex

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 157 · prototype

```
bool UE::Mass::FSingleThreadedEntityStorage::IsValidIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458895)

<a id="sym-1460425"></a>

## UE::Mass::FSingleThreadedEntityStorage::IsValidHandle

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 158 · prototype

```
bool UE::Mass::FSingleThreadedEntityStorage::IsValidHandle(FMassEntityHandle EntityHandle) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458896)

<a id="sym-1460426"></a>

## UE::Mass::FSingleThreadedEntityStorage::IsEntityActive

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 159 · prototype

```
bool UE::Mass::FSingleThreadedEntityStorage::IsEntityActive(FMassEntityHandle EntityHandle) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458897)

<a id="sym-1460427"></a>

## UE::Mass::FSingleThreadedEntityStorage::GetAllocatedSize

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 160 · prototype

```
SIZE_T UE::Mass::FSingleThreadedEntityStorage::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458898)

<a id="sym-1460428"></a>

## UE::Mass::FSingleThreadedEntityStorage::IsValid

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 161 · prototype

```
bool UE::Mass::FSingleThreadedEntityStorage::IsValid(int32 Index) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458899)

<a id="sym-1460429"></a>

## UE::Mass::FSingleThreadedEntityStorage::AcquireOne

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 162 · prototype

```
FMassEntityHandle UE::Mass::FSingleThreadedEntityStorage::AcquireOne()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458900)

<a id="sym-1460430"></a>

## UE::Mass::FSingleThreadedEntityStorage::Acquire

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 164 · prototype

```
int32 UE::Mass::FSingleThreadedEntityStorage::Acquire(TArrayView<FMassEntityHandle> OutEntityHandles)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458901)

<a id="sym-1460431"></a>

## UE::Mass::FSingleThreadedEntityStorage::Release

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 165 · prototype

```
int32 UE::Mass::FSingleThreadedEntityStorage::Release(TConstArrayView<FMassEntityHandle> Handles)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458902)

<a id="sym-1460432"></a>

## UE::Mass::FSingleThreadedEntityStorage::ReleaseOne

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 166 · prototype

```
int32 UE::Mass::FSingleThreadedEntityStorage::ReleaseOne(FMassEntityHandle Handle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458903)

<a id="sym-1460433"></a>

## UE::Mass::FSingleThreadedEntityStorage::ForceRelease

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 167 · prototype

```
int32 UE::Mass::FSingleThreadedEntityStorage::ForceRelease(TConstArrayView<FMassEntityHandle> Handles)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458904)

<a id="sym-1460434"></a>

## UE::Mass::FSingleThreadedEntityStorage::ForceReleaseOne

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 168 · prototype

```
int32 UE::Mass::FSingleThreadedEntityStorage::ForceReleaseOne(FMassEntityHandle Handle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458905)

<a id="sym-1460435"></a>

## UE::Mass::FSingleThreadedEntityStorage::Num

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 169 · prototype

```
int32 UE::Mass::FSingleThreadedEntityStorage::Num() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458906)

<a id="sym-1460436"></a>

## UE::Mass::FSingleThreadedEntityStorage::ComputeFreeSize

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 170 · prototype

```
int32 UE::Mass::FSingleThreadedEntityStorage::ComputeFreeSize() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458907)

<a id="sym-1460437"></a>

## UE::Mass::FSingleThreadedEntityStorage::FEntityData::~FEntityData

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 178 · prototype

```
UE::Mass::FSingleThreadedEntityStorage::FEntityData::~FEntityData()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458908)

<a id="sym-1460438"></a>

## UE::Mass::FSingleThreadedEntityStorage::FEntityData::Reset

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 179 · prototype

```
void UE::Mass::FSingleThreadedEntityStorage::FEntityData::Reset()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458909)

<a id="sym-1460439"></a>

## UE::Mass::FSingleThreadedEntityStorage::FEntityData::IsValid

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 180 · prototype

```
bool UE::Mass::FSingleThreadedEntityStorage::FEntityData::IsValid() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458910)

<a id="sym-1460440"></a>

## UE::Mass::FSingleThreadedEntityStorage::GenerateSerialNumber

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 186 · function

```
UE_AUTORTFM_ALWAYS_OPEN int32 UE::Mass::FSingleThreadedEntityStorage::GenerateSerialNumber()
```

Возвращает результат NextSerialNumber.fetch_add с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–190

```
189 Возвращает NextSerialNumber.fetch_add(1)
```

<a id="sym-1460441"></a>

## UE::Mass::FConcurrentEntityStorage::Initialize

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 209 · prototype

```
void UE::Mass::FConcurrentEntityStorage::Initialize(const FMassEntityManager_InitParams_Concurrent & InInitializationParams)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458911)

<a id="sym-1460442"></a>

## UE::Mass::FConcurrentEntityStorage::GetArchetype

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 213 · prototype

```
FMassArchetypeData * UE::Mass::FConcurrentEntityStorage::GetArchetype(int32 Index)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458913)

<a id="sym-1460443"></a>

## UE::Mass::FConcurrentEntityStorage::GetArchetype

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 214 · prototype

```
const FMassArchetypeData * UE::Mass::FConcurrentEntityStorage::GetArchetype(int32 Index) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458914)

<a id="sym-1460444"></a>

## UE::Mass::FConcurrentEntityStorage::GetArchetypeAsShared

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 215 · prototype

```
TSharedPtr<FMassArchetypeData> & UE::Mass::FConcurrentEntityStorage::GetArchetypeAsShared(int32 Index)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458915)

<a id="sym-1460445"></a>

## UE::Mass::FConcurrentEntityStorage::GetArchetypeAsShared

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 216 · prototype

```
const TSharedPtr<FMassArchetypeData> & UE::Mass::FConcurrentEntityStorage::GetArchetypeAsShared(int32 Index) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458916)

<a id="sym-1460446"></a>

## UE::Mass::FConcurrentEntityStorage::SetArchetypeFromShared

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 217 · prototype

```
void UE::Mass::FConcurrentEntityStorage::SetArchetypeFromShared(int32 Index,TSharedPtr<FMassArchetypeData> & Archetype)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458917)

<a id="sym-1460447"></a>

## UE::Mass::FConcurrentEntityStorage::SetArchetypeFromShared

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 218 · prototype

```
void UE::Mass::FConcurrentEntityStorage::SetArchetypeFromShared(int32 Index,const TSharedPtr<FMassArchetypeData> & Archetype)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458918)

<a id="sym-1460448"></a>

## UE::Mass::FConcurrentEntityStorage::GetEntityState

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 219 · prototype

```
EEntityState UE::Mass::FConcurrentEntityStorage::GetEntityState(int32 Index) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458920)

<a id="sym-1460449"></a>

## UE::Mass::FConcurrentEntityStorage::GetSerialNumber

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 220 · prototype

```
int32 UE::Mass::FConcurrentEntityStorage::GetSerialNumber(int32 Index) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458921)

<a id="sym-1460450"></a>

## UE::Mass::FConcurrentEntityStorage::IsValidIndex

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 221 · prototype

```
bool UE::Mass::FConcurrentEntityStorage::IsValidIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458922)

<a id="sym-1460451"></a>

## UE::Mass::FConcurrentEntityStorage::IsValidHandle

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 222 · prototype

```
bool UE::Mass::FConcurrentEntityStorage::IsValidHandle(FMassEntityHandle EntityHandle) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458923)

<a id="sym-1460452"></a>

## UE::Mass::FConcurrentEntityStorage::IsEntityActive

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 223 · prototype

```
bool UE::Mass::FConcurrentEntityStorage::IsEntityActive(FMassEntityHandle EntityHandle) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458924)

<a id="sym-1460453"></a>

## UE::Mass::FConcurrentEntityStorage::GetAllocatedSize

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 224 · prototype

```
SIZE_T UE::Mass::FConcurrentEntityStorage::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458925)

<a id="sym-1460454"></a>

## UE::Mass::FConcurrentEntityStorage::IsValid

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 225 · prototype

```
bool UE::Mass::FConcurrentEntityStorage::IsValid(int32 Index) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458926)

<a id="sym-1460455"></a>

## UE::Mass::FConcurrentEntityStorage::AcquireOne

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 226 · prototype

```
FMassEntityHandle UE::Mass::FConcurrentEntityStorage::AcquireOne()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458928)

<a id="sym-1460456"></a>

## UE::Mass::FConcurrentEntityStorage::Acquire

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 228 · prototype

```
int32 UE::Mass::FConcurrentEntityStorage::Acquire(TArrayView<FMassEntityHandle> OutEntityHandles)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458929)

<a id="sym-1460457"></a>

## UE::Mass::FConcurrentEntityStorage::Release

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 229 · prototype

```
int32 UE::Mass::FConcurrentEntityStorage::Release(TConstArrayView<FMassEntityHandle> Handles)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458930)

<a id="sym-1460458"></a>

## UE::Mass::FConcurrentEntityStorage::ReleaseOne

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 230 · prototype

```
int32 UE::Mass::FConcurrentEntityStorage::ReleaseOne(FMassEntityHandle Handle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458932)

<a id="sym-1460459"></a>

## UE::Mass::FConcurrentEntityStorage::ForceRelease

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 231 · prototype

```
int32 UE::Mass::FConcurrentEntityStorage::ForceRelease(TConstArrayView<FMassEntityHandle> Handles)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458933)

<a id="sym-1460460"></a>

## UE::Mass::FConcurrentEntityStorage::ForceReleaseOne

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 232 · prototype

```
int32 UE::Mass::FConcurrentEntityStorage::ForceReleaseOne(FMassEntityHandle Handle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458934)

<a id="sym-1460461"></a>

## UE::Mass::FConcurrentEntityStorage::Num

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 233 · prototype

```
int32 UE::Mass::FConcurrentEntityStorage::Num() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458935)

<a id="sym-1460462"></a>

## UE::Mass::FConcurrentEntityStorage::ComputeFreeSize

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 234 · prototype

```
int32 UE::Mass::FConcurrentEntityStorage::ComputeFreeSize() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458936)

<a id="sym-1460463"></a>

## UE::Mass::FConcurrentEntityStorage::DebugAssumptionsSelfTest

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 237 · prototype

```
bool UE::Mass::FConcurrentEntityStorage::DebugAssumptionsSelfTest()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458940)

Комментарий исходника

```
@return whether the assumptions are still valid
```

<a id="sym-1460464"></a>

## UE::Mass::FConcurrentEntityStorage::FEntityData::~FEntityData

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 251 · prototype

```
UE::Mass::FConcurrentEntityStorage::FEntityData::~FEntityData()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458941)

<a id="sym-1460465"></a>

## UE::Mass::FConcurrentEntityStorage::FEntityData::GetSerialNumber

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 253 · prototype

```
int32 UE::Mass::FConcurrentEntityStorage::FEntityData::GetSerialNumber() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458942)

Комментарий исходника

```
Converts EntityData state into a SerialNumber for public usage
```

<a id="sym-1460466"></a>

## UE::Mass::FConcurrentEntityStorage::FEntityData::operator ==

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 255 · prototype

```
bool UE::Mass::FConcurrentEntityStorage::FEntityData::operator ==(const FEntityData & Other) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458943)

<a id="sym-1460467"></a>

## UE::Mass::FConcurrentEntityStorage::GetEntityStateInternal

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 258 · prototype

```
EEntityState UE::Mass::FConcurrentEntityStorage::GetEntityStateInternal(const FEntityData & EntityData) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458919)

<a id="sym-1460468"></a>

## UE::Mass::FConcurrentEntityStorage::LookupEntity

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 260 · prototype

```
FEntityData & UE::Mass::FConcurrentEntityStorage::LookupEntity(int32 Index)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458937)

<a id="sym-1460469"></a>

## UE::Mass::FConcurrentEntityStorage::LookupEntity

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 261 · prototype

```
const FEntityData & UE::Mass::FConcurrentEntityStorage::LookupEntity(int32 Index) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 284](symbols-1459.md#sym-1458913) · [строка 289](symbols-1459.md#sym-1458914) · [строка 294](symbols-1459.md#sym-1458915) · [строка 299](symbols-1459.md#sym-1458916)

<a id="sym-1460470"></a>

## UE::Mass::FConcurrentEntityStorage::ComputePageSize

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 264 · prototype

```
uint64 UE::Mass::FConcurrentEntityStorage::ComputePageSize() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458939)

Комментарий исходника

```
Returns size of a page in bytes
```

<a id="sym-1460471"></a>

## UE::Mass::FConcurrentEntityStorage::AddPage

Source/Runtime/MassEntity/Public/MassEntityManagerStorage.h, строка 269 · prototype

```
bool UE::Mass::FConcurrentEntityStorage::AddPage()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458927)

Комментарий исходника

```
@return whether the operation was successful. Will return false when OOM
```

<a id="sym-1460472"></a>

## FMassEntityQuery::FMassEntityQuery

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 80 · prototype

```
FMassEntityQuery::FMassEntityQuery()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1460473"></a>

## FMassEntityQuery::FMassEntityQuery

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 81 · prototype

```
UE_API FMassEntityQuery::FMassEntityQuery(UMassProcessor & Owner)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458951)

<a id="sym-1460474"></a>

## FMassEntityQuery::FMassEntityQuery

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 82 · prototype

```
UE_API FMassEntityQuery::FMassEntityQuery(const TSharedPtr<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458952)

<a id="sym-1460475"></a>

## FMassEntityQuery::FMassEntityQuery

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 83 · prototype

```
UE_API FMassEntityQuery::FMassEntityQuery(const TSharedRef<FMassEntityManager> & EntityManager,std::initializer_list<UScriptStruct * > InitList)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458953)

<a id="sym-1460476"></a>

## FMassEntityQuery::FMassEntityQuery

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 84 · prototype

```
UE_API FMassEntityQuery::FMassEntityQuery(const TSharedRef<FMassEntityManager> & EntityManager,TConstArrayView<const UScriptStruct * > InitList)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458954)

<a id="sym-1460477"></a>

## FMassEntityQuery::RegisterWithProcessor

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 86 · prototype

```
UE_API void FMassEntityQuery::RegisterWithProcessor(UMassProcessor & Owner)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458955)

<a id="sym-1460478"></a>

## FMassEntityQuery::ForEachEntityChunk

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 89 · prototype

```
UE_API void FMassEntityQuery::ForEachEntityChunk(FMassExecutionContext & ExecutionContext,const FMassExecuteFunction & ExecuteFunction)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458961)

Комментарий исходника

```
Runs ExecuteFunction on all entities matching Requirements
```

<a id="sym-1460479"></a>

## FMassEntityQuery::ForEachEntityChunk

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 98 · prototype

```
UE_API void FMassEntityQuery::ForEachEntityChunk(FMassExecutionContext & ExecutionContext,UE::Mass::FExecutionLimiter & Limiter,const FMassExecuteFunction & ExecuteFunction)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458962)

Комментарий исходника

```
Runs ExecuteFunction on entities matching Requirements up to the EntityLimit specified in the ExecutionLimiter.
Resumes from last index set in Limiter.
Will always complete the current chunk once the limit is reached.
Does not account for changes to entity count or organization between iterations (Entities could be skipped).
Identical to the unlimited version if the Limit exceeds the number of applicable entities.
```

<a id="sym-1460480"></a>

## FMassEntityQuery::ForEachEntityChunk

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 104 · prototype

```
UE_API void FMassEntityQuery::ForEachEntityChunk(const FMassArchetypeEntityCollection & EntityCollection,FMassExecutionContext & ExecutionContext,const FMassExecuteFunction & ExecuteFunction)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458959)

Комментарий исходника

```
Executes provided ExecuteFunction for entities in EntityCollection. If EntityCollection's archetype
doesn't match the query's requirements then ExecuteFunction won't be executed.
```

<a id="sym-1460481"></a>

## FMassEntityQuery::ForEachEntityChunk

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 107 · prototype

```
UE_API void FMassEntityQuery::ForEachEntityChunk(FMassArchetypeEntityCollection && EntityCollection,FMassExecutionContext & ExecutionContext,const FMassExecuteFunction & ExecuteFunction)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458960)

<a id="sym-1460482"></a>

## FMassEntityQuery::ParallelForEachEntityChunk

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 113 · prototype

```
UE_API void FMassEntityQuery::ParallelForEachEntityChunk(FMassExecutionContext & ExecutionContext,const FMassExecuteFunction & ExecuteFunction,const EParallelExecutionFlags Flags=EParallelExecutionFlags::Default)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458965)

Комментарий исходника

```
Attempts to process every chunk of every affected archetype in parallel.
```

<a id="sym-1460483"></a>

## FMassEntityQuery::ForEachEntityChunkInCollections

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 116 · prototype

```
UE_API void FMassEntityQuery::ForEachEntityChunkInCollections(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,FMassExecutionContext & ExecutionContext,const FMassExecuteFunction & ExecuteFunction)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458958)

<a id="sym-1460484"></a>

## FMassEntityQuery::ParallelForEachEntityChunkInCollection

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 119 · prototype

```
UE_API void FMassEntityQuery::ParallelForEachEntityChunkInCollection(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,FMassExecutionContext & ExecutionContext,const FMassExecuteFunction & ExecuteFunction,const EParallelExecutionFlags Flags=EParallelExecutionFlags::Default)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458963)

<a id="sym-1460485"></a>

## FMassEntityQuery::CacheArchetypes

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 126 · prototype

```
UE_API void FMassEntityQuery::CacheArchetypes()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458956)

Комментарий исходника

```
Will gather all archetypes from InEntityManager matching this->Requirements.
 Note that no work will be done if the cached data is up to date (as tracked by EntitySubsystemHash and 
ArchetypeDataVersion properties).
```

<a id="sym-1460486"></a>

## FMassEntityQuery::Clear

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 128 · function

```
void FMassEntityQuery::Clear()
```

AST · строки 128–134

```
130 Вызывает FMassFragmentRequirements::Reset()
131 Вызывает FMassSubsystemRequirements::Reset()
132 Вызывает ResetGrouping()
133 Вызывает DirtyCachedData()
```

<a id="sym-1460487"></a>

## FMassEntityQuery::DirtyCachedData

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 136 · function

```
void FMassEntityQuery::DirtyCachedData()
```

AST · строки 136–140

```
138 Записывает в EntitySubsystemHash значение 0
139 Записывает в LastUpdatedArchetypeDataVersion значение 0
```

<a id="sym-1460488"></a>

## FMassEntityQuery::AddSubsystemRequirement

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 144 · function

```
FMassSubsystemRequirements & FMassEntityQuery::AddSubsystemRequirement(const TSubclassOf<USubsystem> SubsystemClass,const EMassFragmentAccess AccessMode)
```

Границы Ctags · строки 144–148

```
146 Вызывает FMassSubsystemRequirements::AddSubsystemRequirement(SubsystemClass, AccessMode, CachedEntityManager.ToSharedRef())
147 Возвращает *this
```

<a id="sym-1460489"></a>

## FMassEntityQuery::DoesRequireGameThreadExecution

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 150 · function

```
bool FMassEntityQuery::DoesRequireGameThreadExecution() const
```

AST · строки 150–155

```
152 Возвращает FMassFragmentRequirements::DoesRequireGameThreadExecution() || FMassSubsystemRequirements::DoesRequireGameThreadExecution() || bRequiresMutatingWorldAccess
```

<a id="sym-1460490"></a>

## FMassEntityQuery::RequireMutatingWorldAccess

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 157 · function

```
void FMassEntityQuery::RequireMutatingWorldAccess()
```

Выполняет присваивание bRequiresMutatingWorldAccess из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–160

```
159 Записывает в bRequiresMutatingWorldAccess значение true
```

<a id="sym-1460491"></a>

## FMassEntityQuery::IsEmpty

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 162 · function

```
bool FMassEntityQuery::IsEmpty() const
```

AST · строки 162–165

```
164 Возвращает FMassFragmentRequirements::IsEmpty() && FMassSubsystemRequirements::IsEmpty()
```

<a id="sym-1460492"></a>

## FMassEntityQuery::GetArchetypes

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 167 · function

```
const TArray<FMassArchetypeHandle> & FMassEntityQuery::GetArchetypes() const
```

Границы Ctags · строки 167–170

```
169 Возвращает ValidArchetypes
```

<a id="sym-1460493"></a>

## FMassEntityQuery::CalculateArchetypeEntityOrderHash

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 177 · prototype

```
UE_API uint64 FMassEntityQuery::CalculateArchetypeEntityOrderHash()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458970)

Комментарий исходника

```
Calculates a hash of the entity order revisions in all archetypes. If returned value ever differs from
a previous call it indicates that one or more archetypes associated with this query have been updated
by having the entity order changed.
```

<a id="sym-1460494"></a>

## FMassEntityQuery::CalculateArchetypeVersionHash

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 184 · prototype

```
UE_API uint64 FMassEntityQuery::CalculateArchetypeVersionHash()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458972)

Комментарий исходника

```
Calculates a hash of the version of all archetypes. If returned value ever differs from
a previous call it indicates that one or more archetypes associated with this query have been updated
by having entities added, removed or re-ordered.
```

<a id="sym-1460495"></a>

## FMassEntityQuery::GetNumMatchingEntities

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 191 · prototype

```
UE_API int32 FMassEntityQuery::GetNumMatchingEntities()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458974)

Комментарий исходника

```
Goes through ValidArchetypes and sums up the number of entities contained in them.
Note that the function is not const because calling it can result in re-caching of ValidArchetypes 
@return the number of entities this given query would process if called "now"
```

<a id="sym-1460496"></a>

## FMassEntityQuery::GetNumMatchingEntities

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 198 · prototype

```
UE_API int32 FMassEntityQuery::GetNumMatchingEntities(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458975)

Комментарий исходника

```
Sums the entity range lengths for each collection in EntityCollections, where the collection's 
archetype matches the query's requirements.
@return the number of entities this given query would process if called "now" for EntityCollections
```

<a id="sym-1460497"></a>

## FMassEntityQuery::HasMatchingEntities

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 205 · prototype

```
UE_API bool FMassEntityQuery::HasMatchingEntities()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458976)

Комментарий исходника

```
Checks if any of ValidArchetypes has any entities.
Note that the function is not const because calling it can result in re-caching of ValidArchetypes
@return "true" if any of the ValidArchetypes has any entities, "false" otherwise
```

<a id="sym-1460498"></a>

## FMassEntityQuery::CreateMatchingEntitiesCollection

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 211 · prototype

```
UE_API TArray<FMassArchetypeEntityCollection> FMassEntityQuery::CreateMatchingEntitiesCollection()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458977)

Комментарий исходника

```
Creates an array of FMassArchetypeEntityCollection instances that identify all the entities
currently matching this query.
```

<a id="sym-1460499"></a>

## FMassEntityQuery::GetMatchingEntityHandles

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 216 · prototype

```
UE_API TArray<FMassEntityHandle> FMassEntityQuery::GetMatchingEntityHandles()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458978)

Комментарий исходника

```
Fetches entity handles of all the entities currently matching this query.
```

<a id="sym-1460500"></a>

## FMassEntityQuery::SetChunkFilter

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 223 · prototype

```
void FMassEntityQuery::SetChunkFilter(const FMassChunkConditionFunction & InFunction)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460534)

Комментарий исходника

```
Sets a chunk filter condition that will be applied to each chunk of all valid archetypes. Note 
that this condition won't be applied when a specific entity collection is used (via FMassArchetypeEntityCollection )
The value returned by InFunction controls whether to allow execution (true) or block it (false).
```

<a id="sym-1460501"></a>

## FMassEntityQuery::ClearChunkFilter

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 225 · function

```
void FMassEntityQuery::ClearChunkFilter()
```

Передаёт управление ChunkCondition.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 225–228

```
227 Вызывает ChunkCondition.Reset()
```

<a id="sym-1460502"></a>

## FMassEntityQuery::HasChunkFilter

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 230 · function

```
bool FMassEntityQuery::HasChunkFilter() const
```

Возвращает результат bool с аргументами ChunkCondition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает bool(ChunkCondition)
```

<a id="sym-1460503"></a>

## FMassEntityQuery::GroupBy

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 235 · prototype

```
UE_API void FMassEntityQuery::GroupBy(UE::Mass::FArchetypeGroupType GroupType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458979)

<a id="sym-1460504"></a>

## FMassEntityQuery::GroupBy

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 236 · prototype

```
UE_API void FMassEntityQuery::GroupBy(UE::Mass::FArchetypeGroupType GroupType,const TFunction<bool (const UE::Mass::FArchetypeGroupID,const UE::Mass::FArchetypeGroupID)> & Predicate)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458981)

<a id="sym-1460505"></a>

## FMassEntityQuery::ResetGrouping

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 237 · prototype

```
UE_API void FMassEntityQuery::ResetGrouping()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458982)

<a id="sym-1460506"></a>

## FMassEntityQuery::IsGrouping

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 243 · prototype

```
bool FMassEntityQuery::IsGrouping() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460535)

Комментарий исходника

```
@return whether the query is configured to use archetype group information to group and sort
	archetypes to be processed.
```

<a id="sym-1460507"></a>

## FMassEntityQuery::SetArchetypeMatchOverride

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 247 · prototype

```
requires TArchetypeMatchOverrideConcept<T> void FMassEntityQuery::SetArchetypeMatchOverride(const T & Override)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460532)

<a id="sym-1460508"></a>

## FMassEntityQuery::GetEntityManager

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 250 · prototype

```
const TSharedPtr<FMassEntityManager> & FMassEntityQuery::GetEntityManager() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460536)

<a id="sym-1460509"></a>

## FMassEntityQuery::GetRequirementsMappingForArchetype

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 256 · prototype

```
UE_API const FMassQueryRequirementIndicesMapping & FMassEntityQuery::GetRequirementsMappingForArchetype(const FMassArchetypeHandle ArchetypeHandle) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458987)

Комментарий исходника

```
If ArchetypeHandle is among ValidArchetypes then the function retrieves requirements mapping cached for it,
otherwise an empty mapping will be returned (and the requirements binding will be done the slow way).
```

<a id="sym-1460510"></a>

## FMassEntityQuery::ExportRequirements

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 258 · prototype

```
UE_API void FMassEntityQuery::ExportRequirements(FMassExecutionRequirements & OutRequirements) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458988)

<a id="sym-1460511"></a>

## FMassEntityQuery::SetParallelCommandBufferEnabled

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 264 · function

```
void FMassEntityQuery::SetParallelCommandBufferEnabled(const bool bInAllowParallelCommands)
```

Выполняет присваивание bAllowParallelCommands из bInAllowParallelCommands. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 264–267

```
266 Записывает в bAllowParallelCommands значение bInAllowParallelCommands
```

<a id="sym-1460512"></a>

## FMassEntityQuery::DebugEnableEntityOwnerLogging

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 273 · prototype

```
UE_API void FMassEntityQuery::DebugEnableEntityOwnerLogging()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458989)

Комментарий исходника

```
Configures the query to support per-entity logging based on their individual UObject "owners",
as declared via debug fragments.
```

<a id="sym-1460513"></a>

## FMassEntityQuery::AddCreatedArchetype

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 275 · function

```
void FMassEntityQuery::AddCreatedArchetype(const FMassElementBitSet & InComposition)
```

Передаёт управление EntityCreationRequirements.AddCreatedArchetype с аргументами InComposition. Сам вызов записан как отдельная инструкция.

AST · строки 275–278

```
277 Вызывает EntityCreationRequirements.AddCreatedArchetype(InComposition)
```

<a id="sym-1460514"></a>

## FMassEntityQuery::AddCreatedArchetype

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 280 · function

```
void FMassEntityQuery::AddCreatedArchetype(FMassElementBitSet && InComposition)
```

Передаёт управление EntityCreationRequirements.AddCreatedArchetype с аргументами InComposition. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает EntityCreationRequirements.AddCreatedArchetype(InComposition)
```

<a id="sym-1460515"></a>

## FMassEntityQuery::GetEntityCreationRequirements

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 285 · function

```
FMassEntityCreationRequirements & FMassEntityQuery::GetEntityCreationRequirements()
```

Границы Ctags · строки 285–288

```
287 Возвращает EntityCreationRequirements
```

<a id="sym-1460516"></a>

## FMassEntityQuery::SortArchetypes

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 295 · prototype

```
void FMassEntityQuery::SortArchetypes(const int32 FirstNewArchetypeIndex=0)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458985)

Комментарий исходника

```
Incrementally sorts all ValidArchetypes to fill OrderedArchetypeIndices with the expected order of archetype processing.
This function will only ever get called when there are actual sorting steps registered (@see GroupBy)
```

<a id="sym-1460517"></a>

## FMassEntityQuery::BuildOrderedArchetypeIndices

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 300 · prototype

```
void FMassEntityQuery::BuildOrderedArchetypeIndices(const int32 FirstNewArchetypeIndex=0)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458983)

Комментарий исходника

```
An alternative to SortArchetypes that will get called in the absence of archetype sorting steps to maintain OrderedArchetypeIndices
and have it reflect the order of ValidArchetypes.
```

<a id="sym-1460518"></a>

## FMassEntityQuery::CalculateArchetypeHash_Internal

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 305 · prototype

```
uint64 FMassEntityQuery::CalculateArchetypeHash_Internal(TFunctionRef<uint32 (const FMassArchetypeData *)> HashValueGetter)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458984)

Комментарий исходника

```
Internal function to hash any value for all archetypes associated with this query.
```

<a id="sym-1460519"></a>

## FMassEntityQuery::FArchetypeGroupingStep::FArchetypeGroupingStep

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 323 · prototype

```
FMassEntityQuery::FArchetypeGroupingStep::FArchetypeGroupingStep()
```

Явное объявление · строки 323–323

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1460520"></a>

## FMassEntityQuery::FArchetypeGroupingStep::FArchetypeGroupingStep

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 324 · function

```
FMassEntityQuery::FArchetypeGroupingStep::FArchetypeGroupingStep(UE::Mass::FArchetypeGroupType InGroupType,const TFunction<bool (const UE::Mass::FArchetypeGroupID,const UE::Mass::FArchetypeGroupID)> & InPredicate)
```

AST · строки 324–327

```
325 Инициализирует — : GroupType(InGroupType), Predicate(InPredicate)
326 Пустое тело функции.
```

<a id="sym-1460521"></a>

## FMassEntityQuery::FMassEntityQuery

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 365 · prototype

```
UE_API FMassEntityQuery::FMassEntityQuery(std::initializer_list<UScriptStruct * > InitList)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458990)

Комментарий исходника

```
-----------------------------------------------------------------------------
DEPRECATED
-----------------------------------------------------------------------------
```

<a id="sym-1460522"></a>

## FMassEntityQuery::FMassEntityQuery

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 368 · prototype

```
UE_API FMassEntityQuery::FMassEntityQuery(TConstArrayView<const UScriptStruct * > InitList)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458991)

<a id="sym-1460523"></a>

## FMassEntityQuery::ForEachEntityChunk

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 377 · prototype

```
UE_API void FMassEntityQuery::ForEachEntityChunk(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext,const FMassExecuteFunction & ExecuteFunction)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458992)

<a id="sym-1460524"></a>

## FMassEntityQuery::ForEachEntityChunk

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 380 · prototype

```
UE_API void FMassEntityQuery::ForEachEntityChunk(const FMassArchetypeEntityCollection & EntityCollection,FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext,const FMassExecuteFunction & ExecuteFunction)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458993)

<a id="sym-1460525"></a>

## FMassEntityQuery::ParallelForEachEntityChunk

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 384 · prototype

```
UE_API void FMassEntityQuery::ParallelForEachEntityChunk(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext,const FMassExecuteFunction & ExecuteFunction,const EParallelForMode ParallelMode=Default)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458994)

<a id="sym-1460526"></a>

## FMassEntityQuery::ForEachEntityChunkInCollections

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 388 · prototype

```
UE_API void FMassEntityQuery::ForEachEntityChunkInCollections(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext,const FMassExecuteFunction & ExecuteFunction)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458995)

<a id="sym-1460527"></a>

## FMassEntityQuery::ParallelForEachEntityChunkInCollection

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 392 · prototype

```
UE_API void FMassEntityQuery::ParallelForEachEntityChunkInCollection(TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext,const FMassExecuteFunction & ExecuteFunction,const EParallelForMode ParallelMode)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458996)

<a id="sym-1460528"></a>

## FMassEntityQuery::CacheArchetypes

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 397 · prototype

```
UE_API void FMassEntityQuery::CacheArchetypes(const FMassEntityManager & InEntityManager)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458997)

<a id="sym-1460529"></a>

## FMassEntityQuery::GetNumMatchingEntities

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 400 · prototype

```
UE_API int32 FMassEntityQuery::GetNumMatchingEntities(FMassEntityManager & InEntityManager)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458998)

<a id="sym-1460530"></a>

## FMassEntityQuery::HasMatchingEntities

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 403 · prototype

```
UE_API bool FMassEntityQuery::HasMatchingEntities(FMassEntityManager & InEntityManager)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458999)

<a id="sym-1460531"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 406 · prototype

```
ENUM_CLASS_FLAGS(FMassEntityQuery::EParallelExecutionFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1460532"></a>

## FMassEntityQuery::SetArchetypeMatchOverride

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 413 · function

```
requires TArchetypeMatchOverrideConcept<T> void FMassEntityQuery::SetArchetypeMatchOverride(const T & Context)
```

AST · строки 413–429

```
415 Операция — static_assert(sizeof(T) <= sizeof(FArchetypeMatchOverride));
416 Операция — static_assert(alignof(T) <= alignof(FArchetypeMatchOverride));
417 Операция — static_assert(std::is_trivially_copyable_v<T>);
418 Операция — static_assert(std::is_trivially_destructible_v<T>);
420 Вызывает check(!bHasArchetypeMatchOverride)
421 Записывает в bHasArchetypeMatchOverride значение true
423 Записывает в ArchetypeMatchOverride.Match значение [](const void* TypeErasedContext, const FMassArchetypeCompositionDescriptor& Descriptor)->bool { const T* Context = static_cast<const T*>(TypeErasedContext); return Context->Match(Descriptor); }
428 Вызывает FMemory::Memcpy(&ArchetypeMatchOverride.Data, &Context, sizeof(T))
```

<a id="sym-1460533"></a>

## FMassEntityQuery::SetArchetypeMatchOverride::__anon999ad3430102

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 424 · function

```
bool FMassEntityQuery::SetArchetypeMatchOverride::__anon999ad3430102(const void* TypeErasedContext, const FMassArchetypeCompositionDescriptor& Descriptor)
```

Лямбда AST · строки 424–427

```
423 Захват лямбды — []
425 Объявляет — const T* Context = static_cast<const T*>(TypeErasedContext);
426 Возвращает Context->Match(Descriptor)
```

<a id="sym-1460534"></a>

## FMassEntityQuery::SetChunkFilter

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 432 · function

```
void FMassEntityQuery::SetChunkFilter(const FMassChunkConditionFunction & InFunction)
```

AST · строки 432–436

```
434 Вызывает checkf(!HasChunkFilter(), TEXT("Chunk filter needs to be cleared before setting a new one."))
435 Записывает в ChunkCondition значение InFunction
```

<a id="sym-1460535"></a>

## FMassEntityQuery::IsGrouping

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 438 · function

```
bool FMassEntityQuery::IsGrouping() const
```

AST · строки 438–441

```
440 Возвращает !GroupSortingSteps.IsEmpty()
```

<a id="sym-1460536"></a>

## FMassEntityQuery::GetEntityManager

Source/Runtime/MassEntity/Public/MassEntityQuery.h, строка 443 · function

```
const TSharedPtr<FMassEntityManager> & FMassEntityQuery::GetEntityManager() const
```

Границы Ctags · строки 443–446

```
445 Возвращает CachedEntityManager
```

<a id="sym-1460537"></a>

## UE::Mass::Relations::LexToString

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 52 · function

```
FString UE::Mass::Relations::LexToString(const ERelationRole Value)
```

AST · строки 52–59

```
54 Возвращает Value == ERelationRole::MAX ? TEXT("INVALID") : (Value == ERelationRole::Subject ? TEXT("Subject") : TEXT("Object"))
```

<a id="sym-1460538"></a>

## UE::Mass::Relations::FRoleTraits::operator ==

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 95 · function

```
bool UE::Mass::Relations::FRoleTraits::operator ==(const FRoleTraits & Other) const
```

AST · строки 95–101

```
97 Возвращает Element == Other.Element && DestructionPolicy == Other.DestructionPolicy && bExclusive == Other.bExclusive && RequiresExternalMapping == Other.RequiresExternalMapping
```

<a id="sym-1460539"></a>

## UE::Mass::Relations::FRelationTypeTraits::FRelationTypeTraits

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 106 · prototype

```
UE_API UE::Mass::Relations::FRelationTypeTraits::FRelationTypeTraits(TNotNull<const UScriptStruct * > InRelationTagType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1460540"></a>

## UE::Mass::Relations::FRelationTypeTraits::FRelationTypeTraits

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 107 · prototype

```
UE_API UE::Mass::Relations::FRelationTypeTraits::FRelationTypeTraits(const FRelationTypeTraits & Other,TNotNull<const UScriptStruct * > NewRelationTagType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1460541"></a>

## UE::Mass::Relations::FRelationTypeTraits::FRelationTypeTraits

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 108 · prototype

```
UE::Mass::Relations::FRelationTypeTraits::FRelationTypeTraits(const FRelationTypeTraits & Other)
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1460542"></a>

## UE::Mass::Relations::FRelationTypeTraits::GetRelationTagType

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 110 · function

```
TNotNull<const UScriptStruct * > UE::Mass::Relations::FRelationTypeTraits::GetRelationTagType() const
```

AST · строки 110–113

```
112 Возвращает RelationTagType
```

<a id="sym-1460543"></a>

## UE::Mass::Relations::FRelationTypeTraits::GetFName

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 115 · function

```
FName UE::Mass::Relations::FRelationTypeTraits::GetFName() const
```

AST · строки 115–118

```
117 Возвращает RelationName
```

<a id="sym-1460544"></a>

## UE::Mass::Relations::FRelationTypeTraits::IsValid

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 123 · prototype

```
bool UE::Mass::Relations::FRelationTypeTraits::IsValid() const
```

Комментарий исходника

```
Checks whether the traits are configured properly.
```

<a id="sym-1460545"></a>

## UE::Mass::Relations::FRelationTypeTraits::SetDebugInFix

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 168 · prototype

```
void UE::Mass::Relations::FRelationTypeTraits::SetDebugInFix(FString && InFix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1460546"></a>

## UE::Mass::Relations::FRelationTypeTraits::DebugDescribeRelation

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 170 · prototype

```
UE_API FString UE::Mass::Relations::FRelationTypeTraits::DebugDescribeRelation(FMassEntityHandle A,FMassEntityHandle B) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1460547"></a>

## FMassRelationFragment::GetRole

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 218 · function

```
FMassEntityHandle FMassRelationFragment::GetRole(const int32 Index) const
```

AST · строки 218–221

```
220 Возвращает Index == 0 ? Subject : Object
```

<a id="sym-1460548"></a>

## FMassRelationFragment::GetRole

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 223 · function

```
FMassEntityHandle FMassRelationFragment::GetRole(const UE::Mass::Relations::ERelationRole Role) const
```

AST · строки 223–227

```
225 Вызывает check(Role != UE::Mass::Relations::ERelationRole::MAX)
226 Возвращает GetRole(static_cast<int32>(Role))
```

<a id="sym-1460549"></a>

## FMassRelationRoleInstanceHandle::FMassRelationRoleInstanceHandle

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 245 · prototype

```
FMassRelationRoleInstanceHandle::FMassRelationRoleInstanceHandle()
```

Явное объявление · строки 245–245

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1460550"></a>

## FMassRelationRoleInstanceHandle::Create

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 247 · function

```
FMassRelationRoleInstanceHandle FMassRelationRoleInstanceHandle::Create(UE::Mass::Relations::ERelationRole Role,const FMassEntityHandle RoleHandle,const FMassEntityHandle RelationEntityHandle)
```

AST · строки 247–259

```
249 Вызывает check(Role != UE::Mass::Relations::ERelationRole::MAX)
251 Объявляет — FMassRelationRoleInstanceHandle ReturnHandle;
252 Вызывает ReturnHandle.SetRoleEntityIndex(RoleHandle.Index)
253 Вызывает ReturnHandle.SetRelationEntityIndex(RelationEntityHandle.Index)
254 Вызывает ReturnHandle.SetRole(Role)
255 Вызывает check(ReturnHandle.GetRoleEntityIndex() == RoleHandle.Index)
256 Вызывает check(ReturnHandle.GetRelationEntityIndex() == RelationEntityHandle.Index)
258 Возвращает ReturnHandle
```

<a id="sym-1460551"></a>

## FMassRelationRoleInstanceHandle::GetRoleEntityIndex

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 261 · function

```
int32 FMassRelationRoleInstanceHandle::GetRoleEntityIndex() const
```

AST · строки 261–264

```
263 Возвращает (RoleEntity & EntityIndexMask)
```

<a id="sym-1460552"></a>

## FMassRelationRoleInstanceHandle::GetRoleEntityHandle

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 265 · prototype

```
FMassEntityHandle FMassRelationRoleInstanceHandle::GetRoleEntityHandle(const FMassEntityManager & EntityManager) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459004)

<a id="sym-1460553"></a>

## FMassRelationRoleInstanceHandle::GetRelationEntityIndex

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 267 · function

```
int32 FMassRelationRoleInstanceHandle::GetRelationEntityIndex() const
```

AST · строки 267–270

```
269 Возвращает (RelationEntity & EntityIndexMask)
```

<a id="sym-1460554"></a>

## FMassRelationRoleInstanceHandle::GetRelationEntityHandle

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 271 · prototype

```
FMassEntityHandle FMassRelationRoleInstanceHandle::GetRelationEntityHandle(const FMassEntityManager & EntityManager) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459005)

<a id="sym-1460555"></a>

## FMassRelationRoleInstanceHandle::GetRole

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 273 · function

```
UE::Mass::Relations::ERelationRole FMassRelationRoleInstanceHandle::GetRole() const
```

AST · строки 273–276

```
275 Возвращает static_cast<UE::Mass::Relations::ERelationRole>((RoleEntity & TypeMask) >> EntityIndexBits)
```

<a id="sym-1460556"></a>

## LexToString

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 278 · function

```
FString LexToString(const FMassRelationRoleInstanceHandle Handle)
```

Возвращает результат Handle.DebugGetDescription без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает Handle.DebugGetDescription()
```

<a id="sym-1460557"></a>

## FMassRelationRoleInstanceHandle::DebugGetDescription

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 283 · function

```
FString FMassRelationRoleInstanceHandle::DebugGetDescription() const
```

AST · строки 283–286

```
285 Возвращает FString::Printf(TEXT("Relation %d role %s %d"), GetRelationEntityIndex(), *LexToString(GetRole()), GetRoleEntityIndex())
```

<a id="sym-1460558"></a>

## FMassRelationRoleInstanceHandle::IsValid

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 289 · prototype

```
bool FMassRelationRoleInstanceHandle::IsValid() const
```

Явное объявление · строки 289–289

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1460559"></a>

## FMassRelationRoleInstanceHandle::FMassRelationRoleInstanceHandleFinder::FMassRelationRoleInstanceHandleFinder

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 293 · function

```
FMassRelationRoleInstanceHandle::FMassRelationRoleInstanceHandleFinder::FMassRelationRoleInstanceHandleFinder(const FMassEntityHandle EntityHandle)
```

AST · строки 293–296

```
294 Инициализирует — : EntityIndex(EntityHandle.Index)
295 Пустое тело функции.
```

<a id="sym-1460560"></a>

## FMassRelationRoleInstanceHandle::FMassRelationRoleInstanceHandleFinder::operator ()

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 298 · function

```
bool FMassRelationRoleInstanceHandle::FMassRelationRoleInstanceHandleFinder::operator ()(const FMassRelationRoleInstanceHandle & Element) const
```

AST · строки 298–301

```
300 Возвращает Element.GetRoleEntityIndex() == EntityIndex
```

<a id="sym-1460561"></a>

## FMassRelationRoleInstanceHandle::operator ==

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 306 · function

```
bool FMassRelationRoleInstanceHandle::operator ==(const FMassRelationRoleInstanceHandle & Other) const
```

AST · строки 306–309

```
308 Возвращает RelationEntity == Other.RelationEntity && RoleEntity == Other.RoleEntity
```

<a id="sym-1460562"></a>

## FMassRelationRoleInstanceHandle::SetRoleEntityIndex

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 315 · function

```
void FMassRelationRoleInstanceHandle::SetRoleEntityIndex(const int32 InIndex)
```

AST · строки 315–318

```
317 Записывает в RoleEntity значение (InIndex & EntityIndexMask) | (RoleEntity & TypeMask)
```

<a id="sym-1460563"></a>

## FMassRelationRoleInstanceHandle::SetRelationEntityIndex

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 320 · function

```
void FMassRelationRoleInstanceHandle::SetRelationEntityIndex(const int32 InIndex)
```

AST · строки 320–323

```
322 Записывает в RelationEntity значение (InIndex & EntityIndexMask) | (RelationEntity & TypeMask)
```

<a id="sym-1460564"></a>

## FMassRelationRoleInstanceHandle::SetRole

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 325 · function

```
void FMassRelationRoleInstanceHandle::SetRole(UE::Mass::Relations::ERelationRole InRole)
```

AST · строки 325–328

```
327 Записывает в RoleEntity значение (RoleEntity & EntityIndexMask) | (static_cast<int32>(InRole) << EntityIndexBits)
```

<a id="sym-1460565"></a>

## UE::Mass::IsA

Source/Runtime/MassEntity/Public/MassEntityRelations.h, строка 334 · function

```
bool UE::Mass::IsA(const UStruct * Struct)
```

AST · строки 334–337

```
336 Возвращает Struct && Struct->IsChildOf(FMassRelation::StaticStruct())
```

<a id="sym-1460566"></a>

## UMassEntitySettings::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/MassEntity/Public/MassEntitySettings.h, строка 27 · prototype

```
UMassEntitySettings::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSettingsChange,const FPropertyChangedEvent &)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSettingsChange,const FPropertyChangedEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1460567"></a>

## UMassEntitySettings::DECLARE_MULTICAST_DELEGATE

Source/Runtime/MassEntity/Public/MassEntitySettings.h, строка 29 · prototype

```
UMassEntitySettings::DECLARE_MULTICAST_DELEGATE(FOnInitialized)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInitialized). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1460568"></a>

## UMassEntitySettings::UMassEntitySettings

Source/Runtime/MassEntity/Public/MassEntitySettings.h, строка 31 · prototype

```
UMassEntitySettings::UMassEntitySettings(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1460.md#sym-1459006)

<a id="sym-1460569"></a>

## UMassEntitySettings::BuildProcessorListAndPhases

Source/Runtime/MassEntity/Public/MassEntitySettings.h, строка 33 · prototype

```
void UMassEntitySettings::BuildProcessorListAndPhases()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459012)

<a id="sym-1460570"></a>

## UMassEntitySettings::AddToActiveProcessorsList

Source/Runtime/MassEntity/Public/MassEntitySettings.h, строка 34 · prototype

```
void UMassEntitySettings::AddToActiveProcessorsList(TSubclassOf<UMassProcessor> ProcessorClass)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459016)

<a id="sym-1460571"></a>

## UMassEntitySettings::GetProcessingPhasesConfig

Source/Runtime/MassEntity/Public/MassEntitySettings.h, строка 36 · prototype

```
TConstArrayView<FMassProcessingPhaseConfig> UMassEntitySettings::GetProcessingPhasesConfig()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459017)

<a id="sym-1460572"></a>

## UMassEntitySettings::GetProcessingPhaseConfig

Source/Runtime/MassEntity/Public/MassEntitySettings.h, строка 37 · function

```
const FMassProcessingPhaseConfig & UMassEntitySettings::GetProcessingPhaseConfig(const EMassProcessingPhase ProcessingPhase) const
```

Границы Ctags · строки 37–41

```
39 Вызывает check(ProcessingPhase != EMassProcessingPhase::MAX)
40 Возвращает ProcessingPhasesConfig[static_cast<int32>(ProcessingPhase)]
```

<a id="sym-1460573"></a>

## UMassEntitySettings::GetOnInitialized

Source/Runtime/MassEntity/Public/MassEntitySettings.h, строка 43 · function

```
FOnInitialized & UMassEntitySettings::GetOnInitialized()
```

Границы Ctags · строки 43–46

```
45 Возвращает OnInitializedEvent
```

<a id="sym-1460574"></a>

## UMassEntitySettings::GetOnInitializedEvent

Source/Runtime/MassEntity/Public/MassEntitySettings.h, строка 49 · function

```
FOnInitialized & UMassEntitySettings::GetOnInitializedEvent()
```

Границы Ctags · строки 49–53

```
51 Объявляет — UMassEntitySettings* Settings = GetMutableDefault<UMassEntitySettings>();
52 Возвращает Settings->OnInitializedEvent
```

<a id="sym-1460575"></a>

## UMassEntitySettings::GetOnSettingsChange

Source/Runtime/MassEntity/Public/MassEntitySettings.h, строка 56 · function

```
FOnSettingsChange & UMassEntitySettings::GetOnSettingsChange()
```

Границы Ctags · строки 56–59

```
58 Возвращает OnSettingsChange
```

<a id="sym-1460576"></a>

## UMassEntitySettings::IsInitialized2

Source/Runtime/MassEntity/Public/MassEntitySettings.h, строка 61 · function

```
bool UMassEntitySettings::IsInitialized2() const
```

AST · строки 61–64

```
63 Возвращает bInitialized
```

<a id="sym-1460577"></a>

## UMassEntitySettings::IsInitialized

Source/Runtime/MassEntity/Public/MassEntitySettings.h, строка 67 · function

```
bool UMassEntitySettings::IsInitialized()
```

AST · строки 67–71

```
69 Объявляет — const UMassEntitySettings* Settings = GetDefault<UMassEntitySettings>();
70 Возвращает Settings->bInitialized
```

<a id="sym-1460578"></a>

## UMassEntitySettings::PostEditChangeProperty

Source/Runtime/MassEntity/Public/MassEntitySettings.h, строка 76 · prototype

```
void UMassEntitySettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459018)

<a id="sym-1460579"></a>

## UMassEntitySettings::PostEditChangeChainProperty

Source/Runtime/MassEntity/Public/MassEntitySettings.h, строка 77 · prototype

```
void UMassEntitySettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459019)

<a id="sym-1460580"></a>

## UMassEntitySettings::PostInitProperties

Source/Runtime/MassEntity/Public/MassEntitySettings.h, строка 80 · prototype

```
void UMassEntitySettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459007)

<a id="sym-1460581"></a>

## UMassEntitySettings::BeginDestroy

Source/Runtime/MassEntity/Public/MassEntitySettings.h, строка 81 · prototype

```
void UMassEntitySettings::BeginDestroy()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459008)

<a id="sym-1460582"></a>

## UMassEntitySettings::OnPostEngineInit

Source/Runtime/MassEntity/Public/MassEntitySettings.h, строка 83 · prototype

```
void UMassEntitySettings::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459009)

<a id="sym-1460583"></a>

## UMassEntitySettings::BuildPhases

Source/Runtime/MassEntity/Public/MassEntitySettings.h, строка 84 · prototype

```
void UMassEntitySettings::BuildPhases()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459013)

<a id="sym-1460584"></a>

## UMassEntitySettings::BuildProcessorList

Source/Runtime/MassEntity/Public/MassEntitySettings.h, строка 85 · prototype

```
void UMassEntitySettings::BuildProcessorList()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459014)

<a id="sym-1460585"></a>

## UMassEntitySettings::OnModulePackagesUnloaded

Source/Runtime/MassEntity/Public/MassEntitySettings.h, строка 88 · prototype

```
void UMassEntitySettings::OnModulePackagesUnloaded(TConstArrayView<UPackage * > Packages)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459010)

<a id="sym-1460586"></a>

## UMassEntitySubsystem::Initialize

Source/Runtime/MassEntity/Public/MassEntitySubsystem.h, строка 23 · prototype

```
UE_API void UMassEntitySubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459022)

Комментарий исходника

```
~USubsystem interface
```

<a id="sym-1460587"></a>

## UMassEntitySubsystem::PostInitialize

Source/Runtime/MassEntity/Public/MassEntitySubsystem.h, строка 24 · prototype

```
UE_API void UMassEntitySubsystem::PostInitialize()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459023)

<a id="sym-1460588"></a>

## UMassEntitySubsystem::Deinitialize

Source/Runtime/MassEntity/Public/MassEntitySubsystem.h, строка 25 · prototype

```
UE_API void UMassEntitySubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459024)

<a id="sym-1460589"></a>

## UMassEntitySubsystem::UMassEntitySubsystem

Source/Runtime/MassEntity/Public/MassEntitySubsystem.h, строка 29 · prototype

```
UE_API UMassEntitySubsystem::UMassEntitySubsystem()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459020)

<a id="sym-1460590"></a>

## UMassEntitySubsystem::GetResourceSizeEx

Source/Runtime/MassEntity/Public/MassEntitySubsystem.h, строка 32 · prototype

```
UE_API void UMassEntitySubsystem::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459021)

Комментарий исходника

```
~UObject interface
```

<a id="sym-1460591"></a>

## UMassEntitySubsystem::GetEntityManager

Source/Runtime/MassEntity/Public/MassEntitySubsystem.h, строка 35 · function

```
const FMassEntityManager & UMassEntitySubsystem::GetEntityManager() const
```

Границы Ctags · строки 35–39

```
37 Вызывает check(EntityManager)
38 Возвращает *EntityManager.Get()
```

<a id="sym-1460592"></a>

## UMassEntitySubsystem::GetMutableEntityManager

Source/Runtime/MassEntity/Public/MassEntitySubsystem.h, строка 40 · function

```
FMassEntityManager & UMassEntitySubsystem::GetMutableEntityManager()
```

Границы Ctags · строки 40–44

```
42 Вызывает check(EntityManager)
43 Возвращает *EntityManager.Get()
```

<a id="sym-1460593"></a>

## FMassTrace::FScopedQueryForEachTrace::FScopedQueryForEachTrace

Source/Runtime/MassEntity/Public/MassEntityTrace.h, строка 31 · prototype

```
FMassTrace::FScopedQueryForEachTrace::FScopedQueryForEachTrace(const FMassEntityQuery * InQuery)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459030)

<a id="sym-1460594"></a>

## FMassTrace::FScopedQueryForEachTrace::~FScopedQueryForEachTrace

Source/Runtime/MassEntity/Public/MassEntityTrace.h, строка 32 · prototype

```
FMassTrace::FScopedQueryForEachTrace::~FScopedQueryForEachTrace()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459031)

<a id="sym-1460595"></a>

## FMassTrace::FScopedQueryForEachTrace::ReportArchetype

Source/Runtime/MassEntity/Public/MassEntityTrace.h, строка 34 · prototype

```
void FMassTrace::FScopedQueryForEachTrace::ReportArchetype(const FMassArchetypeData & Archetype)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459032)

<a id="sym-1460596"></a>

## FMassTrace::SetRecordingTime

Source/Runtime/MassEntity/Public/MassEntityTrace.h, строка 45 · prototype

```
void FMassTrace::SetRecordingTime(double InRecordingTime)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459046)

Комментарий исходника

```
Set the current world elapsed time (recording time) for subsequent trace events.
 Should be called once per frame/phase from code that has UWorld access.
 This allows Mass trace events to be aligned with the RewindDebugger's
 ElapsedTime-based scrub time, which pauses when the simulation pauses.
```

<a id="sym-1460597"></a>

## FMassTrace::OutputBeginPhaseWithID

Source/Runtime/MassEntity/Public/MassEntityTrace.h, строка 47 · prototype

```
uint64 FMassTrace::OutputBeginPhaseWithID(const TCHAR * PhaseName)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459047)

<a id="sym-1460598"></a>

## FMassTrace::OutputBeginPhaseRegion

Source/Runtime/MassEntity/Public/MassEntityTrace.h, строка 48 · prototype

```
void FMassTrace::OutputBeginPhaseRegion(const TCHAR * PhaseName)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459048)

<a id="sym-1460599"></a>

## FMassTrace::OutputEndPhaseRegion

Source/Runtime/MassEntity/Public/MassEntityTrace.h, строка 49 · prototype

```
void FMassTrace::OutputEndPhaseRegion(const TCHAR * PhaseName)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459049)

<a id="sym-1460600"></a>

## FMassTrace::OutputEndPhaseRegion

Source/Runtime/MassEntity/Public/MassEntityTrace.h, строка 50 · prototype

```
void FMassTrace::OutputEndPhaseRegion(uint64 PhaseId)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459050)

<a id="sym-1460601"></a>

## FMassTrace::OnPhaseBegin

Source/Runtime/MassEntity/Public/MassEntityTrace.h, строка 52 · prototype

```
void FMassTrace::OnPhaseBegin(uint64 PhaseId)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459035)

<a id="sym-1460602"></a>

## FMassTrace::OnPhaseEnd

Source/Runtime/MassEntity/Public/MassEntityTrace.h, строка 53 · prototype

```
void FMassTrace::OnPhaseEnd(uint64 PhaseId)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459036)

<a id="sym-1460603"></a>

## FMassTrace::OutputRegisterArchetype

Source/Runtime/MassEntity/Public/MassEntityTrace.h, строка 55 · prototype

```
uint64 FMassTrace::OutputRegisterArchetype(uint64 ArchetypeID,const FMassArchetypeCompositionDescriptor & CompositionDescriptor)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459037)

<a id="sym-1460604"></a>

## FMassTrace::RegisterArchetype

Source/Runtime/MassEntity/Public/MassEntityTrace.h, строка 56 · prototype

```
uint64 FMassTrace::RegisterArchetype(const FMassArchetypeHandle & ArchetypeHandle)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459039)

<a id="sym-1460605"></a>

## FMassTrace::RegisterArchetype

Source/Runtime/MassEntity/Public/MassEntityTrace.h, строка 57 · prototype

```
uint64 FMassTrace::RegisterArchetype(const FMassArchetypeData & Data)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459040)

<a id="sym-1460606"></a>

## FMassTrace::OutputRegisterFragment

Source/Runtime/MassEntity/Public/MassEntityTrace.h, строка 59 · prototype

```
void FMassTrace::OutputRegisterFragment(const UScriptStruct * Struct)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459033)

<a id="sym-1460607"></a>

## FMassTrace::RegisterFragment

Source/Runtime/MassEntity/Public/MassEntityTrace.h, строка 60 · prototype

```
void FMassTrace::RegisterFragment(const UScriptStruct * Struct)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459041)

<a id="sym-1460608"></a>

## FMassTrace::EntityCreated

Source/Runtime/MassEntity/Public/MassEntityTrace.h, строка 62 · prototype

```
void FMassTrace::EntityCreated(FMassEntityHandle Entity,const FMassArchetypeData & Archetype)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459042)

<a id="sym-1460609"></a>

## FMassTrace::EntityMoved

Source/Runtime/MassEntity/Public/MassEntityTrace.h, строка 63 · prototype

```
void FMassTrace::EntityMoved(FMassEntityHandle Entity,const FMassArchetypeData & NewArchetype)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459043)

<a id="sym-1460610"></a>

## FMassTrace::EntityDestroyed

Source/Runtime/MassEntity/Public/MassEntityTrace.h, строка 64 · prototype

```
void FMassTrace::EntityDestroyed(FMassEntityHandle Entity)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459044)

<a id="sym-1460611"></a>

## FMassTrace::EntitiesDestroyed

Source/Runtime/MassEntity/Public/MassEntityTrace.h, строка 65 · prototype

```
void FMassTrace::EntitiesDestroyed(TConstArrayView<FMassEntityHandle> Entities)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459045)

<a id="sym-1460612"></a>

## FMassTrace::QueryCreated

Source/Runtime/MassEntity/Public/MassEntityTrace.h, строка 67 · prototype

```
void FMassTrace::QueryCreated(const FMassEntityQuery * Query)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459026)

<a id="sym-1460613"></a>

## FMassTrace::QueryDestroyed

Source/Runtime/MassEntity/Public/MassEntityTrace.h, строка 68 · prototype

```
void FMassTrace::QueryDestroyed(const FMassEntityQuery * Query)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459027)

<a id="sym-1460614"></a>

## FMassTrace::QueryRegisteredToProcessor

Source/Runtime/MassEntity/Public/MassEntityTrace.h, строка 69 · prototype

```
void FMassTrace::QueryRegisteredToProcessor(const FMassEntityQuery * Query,TNotNull<const UMassProcessor * > Processor)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459028)

<a id="sym-1460615"></a>

## FMassTrace::QueryArchetypeAdded

Source/Runtime/MassEntity/Public/MassEntityTrace.h, строка 70 · prototype

```
void FMassTrace::QueryArchetypeAdded(const FMassEntityQuery * Query,const FMassArchetypeHandle & Archetype)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459029)

<a id="sym-1460616"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 26 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMass,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1460617"></a>

## UE::Mass::FExecutionLimiter::FExecutionLimiter

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 48 · function

```
UE::Mass::FExecutionLimiter::FExecutionLimiter(int32 InEntityLimit)
```

AST · строки 48–55

```
49 Инициализирует — : EntityLimit(InEntityLimit) , ChunkIndex(INDEX_NONE) , ArchetypeIndex(INDEX_NONE) , MaxChunkIndex(INDEX_NONE) , EntityCountRemaining(0)
54 Пустое тело функции.
```

<a id="sym-1460618"></a>

## FMassArchetypeCompositionDescriptor::FMassArchetypeCompositionDescriptor

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 78 · prototype

```
FMassArchetypeCompositionDescriptor::FMassArchetypeCompositionDescriptor()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1460619"></a>

## FMassArchetypeCompositionDescriptor::FMassArchetypeCompositionDescriptor

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 79 · function

```
FMassArchetypeCompositionDescriptor::FMassArchetypeCompositionDescriptor(const FMassFragmentBitSet & InFragments,const FMassTagBitSet & InTags,const FMassChunkFragmentBitSet & InChunkFragments,const FMassSharedFragmentBitSet & InSharedFragments,const FMassConstSharedFragmentBitSet & InConstSharedFragments)
```

AST · строки 79–91

```
84 Инициализирует — : Fragments(InFragments) , Tags(InTags) , ChunkFragments(InChunkFragments) , SharedFragments(InSharedFragments) , ConstSharedFragments(InConstSharedFragments)
90 Вызывает SetElementsBitSet()
```

<a id="sym-1460620"></a>

## FMassArchetypeCompositionDescriptor::FMassArchetypeCompositionDescriptor

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 93 · function

```
FMassArchetypeCompositionDescriptor::FMassArchetypeCompositionDescriptor(TConstArrayView<const UScriptStruct * > InFragments,const FMassTagBitSet & InTags,const FMassChunkFragmentBitSet & InChunkFragments,const FMassSharedFragmentBitSet & InSharedFragments,const FMassConstSharedFragmentBitSet & InConstSharedFragments)
```

AST · строки 93–100

```
98 Инициализирует — : FMassArchetypeCompositionDescriptor(FMassFragmentBitSet(InFragments), InTags, InChunkFragments, InSharedFragments, InConstSharedFragments)
99 Пустое тело функции.
```

<a id="sym-1460621"></a>

## FMassArchetypeCompositionDescriptor::FMassArchetypeCompositionDescriptor

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 102 · function

```
FMassArchetypeCompositionDescriptor::FMassArchetypeCompositionDescriptor(TConstArrayView<FInstancedStruct> InFragmentInstances,const FMassTagBitSet & InTags,const FMassChunkFragmentBitSet & InChunkFragments,const FMassSharedFragmentBitSet & InSharedFragments,const FMassConstSharedFragmentBitSet & InConstSharedFragments)
```

AST · строки 102–109

```
107 Инициализирует — : FMassArchetypeCompositionDescriptor(FMassFragmentBitSet(InFragmentInstances), InTags, InChunkFragments, InSharedFragments, InConstSharedFragments)
108 Пустое тело функции.
```

<a id="sym-1460622"></a>

## FMassArchetypeCompositionDescriptor::FMassArchetypeCompositionDescriptor

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 111 · function

```
FMassArchetypeCompositionDescriptor::FMassArchetypeCompositionDescriptor(FMassFragmentBitSet && InFragments,FMassTagBitSet && InTags,FMassChunkFragmentBitSet && InChunkFragments,FMassSharedFragmentBitSet && InSharedFragments,FMassConstSharedFragmentBitSet && InConstSharedFragments)
```

AST · строки 111–123

```
116 Инициализирует — : Fragments(MoveTemp(InFragments)) , Tags(MoveTemp(InTags)) , ChunkFragments(MoveTemp(InChunkFragments)) , SharedFragments(MoveTemp(InSharedFragments)) , ConstSharedFragments(MoveTemp(InConstSharedFragments))
122 Вызывает SetElementsBitSet()
```

<a id="sym-1460623"></a>

## FMassArchetypeCompositionDescriptor::FMassArchetypeCompositionDescriptor

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 125 · function

```
FMassArchetypeCompositionDescriptor::FMassArchetypeCompositionDescriptor(FMassElementBitSet && InElements)
```

AST · строки 125–127

```
126 Инициализирует — : ElementsBitSet(MoveTemp(InElements))
127 Пустое тело функции.
```

<a id="sym-1460624"></a>

## FMassArchetypeCompositionDescriptor::FMassArchetypeCompositionDescriptor

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 133 · function

```
FMassArchetypeCompositionDescriptor::FMassArchetypeCompositionDescriptor(const FMassElementBitSet & InElements)
```

AST · строки 133–135

```
134 Инициализирует — : ElementsBitSet(InElements)
135 Пустое тело функции.
```

<a id="sym-1460625"></a>

## FMassArchetypeCompositionDescriptor::FMassArchetypeCompositionDescriptor

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 137 · prototype

```
FMassArchetypeCompositionDescriptor::FMassArchetypeCompositionDescriptor(const FMassArchetypeHandle & ArchetypeHandle)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459053)

<a id="sym-1460626"></a>

## FMassArchetypeCompositionDescriptor::Reset

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 139 · function

```
void FMassArchetypeCompositionDescriptor::Reset()
```

Передаёт управление ElementsBitSet.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает ElementsBitSet.Reset()
```

<a id="sym-1460627"></a>

## FMassArchetypeCompositionDescriptor::IsEquivalent

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 147 · function

```
bool FMassArchetypeCompositionDescriptor::IsEquivalent(const FMassArchetypeCompositionDescriptor & OtherDescriptor) const
```

AST · строки 147–150

```
149 Возвращает ElementsBitSet.IsEquivalent(OtherDescriptor.GetElementsBitSet())
```

<a id="sym-1460628"></a>

## FMassArchetypeCompositionDescriptor::IsIdentical

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 155 · function

```
bool FMassArchetypeCompositionDescriptor::IsIdentical(const FMassArchetypeCompositionDescriptor & OtherDescriptor) const
```

AST · строки 155–158

```
157 Возвращает ElementsBitSet == OtherDescriptor.GetElementsBitSet()
```

<a id="sym-1460629"></a>

## FMassArchetypeCompositionDescriptor::IsEmpty

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 160 · function

```
bool FMassArchetypeCompositionDescriptor::IsEmpty() const
```

Возвращает результат ElementsBitSet.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает ElementsBitSet.IsEmpty()
```

<a id="sym-1460630"></a>

## FMassArchetypeCompositionDescriptor::HasAll

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 165 · function

```
bool FMassArchetypeCompositionDescriptor::HasAll(const FMassArchetypeCompositionDescriptor & OtherDescriptor) const
```

AST · строки 165–168

```
167 Возвращает ElementsBitSet.HasAll(OtherDescriptor.GetElementsBitSet())
```

<a id="sym-1460631"></a>

## FMassArchetypeCompositionDescriptor::Append

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 170 · function

```
void FMassArchetypeCompositionDescriptor::Append(const FMassArchetypeCompositionDescriptor & OtherDescriptor)
```

AST · строки 170–173

```
172 Обновляет ElementsBitSet операцией += с OtherDescriptor.ElementsBitSet
```

<a id="sym-1460632"></a>

## FMassArchetypeCompositionDescriptor::Remove

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 175 · function

```
void FMassArchetypeCompositionDescriptor::Remove(const FMassArchetypeCompositionDescriptor & OtherDescriptor)
```

AST · строки 175–178

```
177 Обновляет ElementsBitSet операцией -= с OtherDescriptor.ElementsBitSet
```

<a id="sym-1460633"></a>

## FMassArchetypeCompositionDescriptor::CalculateDifference

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 184 · function

```
FMassArchetypeCompositionDescriptor FMassArchetypeCompositionDescriptor::CalculateDifference(const FMassArchetypeCompositionDescriptor & OtherDescriptor) const
```

Возвращает результат FMassArchetypeCompositionDescriptor с аргументами ElementsBitSet - OtherDescriptor.ElementsBitSet. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает FMassArchetypeCompositionDescriptor(ElementsBitSet - OtherDescriptor.ElementsBitSet)
```

<a id="sym-1460634"></a>

## FMassArchetypeCompositionDescriptor::CalculateHash

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 189 · function

```
uint32 FMassArchetypeCompositionDescriptor::CalculateHash() const
```

Возвращает результат GetTypeHash с аргументами ElementsBitSet. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает GetTypeHash(ElementsBitSet)
```

<a id="sym-1460635"></a>

## FMassArchetypeCompositionDescriptor::CalculateHash

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 195 · function

```
uint32 FMassArchetypeCompositionDescriptor::CalculateHash(const FMassFragmentBitSet & InFragments,const FMassTagBitSet & InTags,const FMassChunkFragmentBitSet & InChunkFragments,const FMassSharedFragmentBitSet & InSharedFragmentBitSet,const FMassConstSharedFragmentBitSet & InConstSharedFragmentBitSet)
```

Возвращает результат GetTypeHash с аргументами InFragments + InTags + InChunkFragments + InSharedFragmentBitSet + InConstSharedFragmentBitSet. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–200

```
199 Возвращает GetTypeHash(InFragments + InTags + InChunkFragments + InSharedFragmentBitSet + InConstSharedFragmentBitSet)
```

<a id="sym-1460636"></a>

## FMassArchetypeCompositionDescriptor::CountStoredTypes

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 202 · prototype

```
int32 FMassArchetypeCompositionDescriptor::CountStoredTypes() const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459054)

<a id="sym-1460637"></a>

## FMassArchetypeCompositionDescriptor::DebugOutputDescription

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 204 · prototype

```
void FMassArchetypeCompositionDescriptor::DebugOutputDescription(FOutputDevice & Ar) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459055)

<a id="sym-1460638"></a>

## FMassArchetypeCompositionDescriptor::GetContainer

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 207 · prototype

```
auto FMassArchetypeCompositionDescriptor::GetContainer() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460750)

<a id="sym-1460639"></a>

## FMassArchetypeCompositionDescriptor::GetContainer

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 211 · function

```
auto & FMassArchetypeCompositionDescriptor::GetContainer()
```

Возвращает результат GetElementsBitSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 211–214

```
213 Возвращает GetElementsBitSet()
```

<a id="sym-1460640"></a>

## FMassArchetypeCompositionDescriptor::Contains

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 217 · prototype

```
bool FMassArchetypeCompositionDescriptor::Contains() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460751)

<a id="sym-1460641"></a>

## FMassArchetypeCompositionDescriptor::Contains

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 219 · prototype

```
bool FMassArchetypeCompositionDescriptor::Contains(TNotNull<const UScriptStruct * > ElementType) const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460752)

<a id="sym-1460642"></a>

## FMassArchetypeCompositionDescriptor::Add

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 222 · prototype

```
void FMassArchetypeCompositionDescriptor::Add()
```

[Разбор связанной реализации](symbols-1461.md#sym-1460753)

<a id="sym-1460643"></a>

## FMassArchetypeCompositionDescriptor::Add

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 224 · prototype

```
void FMassArchetypeCompositionDescriptor::Add(TNotNull<const UScriptStruct * > ElementType)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460754)

<a id="sym-1460644"></a>

## FMassArchetypeCompositionDescriptor::Remove

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 227 · prototype

```
void FMassArchetypeCompositionDescriptor::Remove()
```

[Разбор связанной реализации](symbols-1461.md#sym-1460755)

<a id="sym-1460645"></a>

## FMassArchetypeCompositionDescriptor::Remove

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 229 · prototype

```
void FMassArchetypeCompositionDescriptor::Remove(TNotNull<const UScriptStruct * > ElementType)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460756)

<a id="sym-1460646"></a>

## FMassArchetypeCompositionDescriptor::DebugGetFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 231 · prototype

```
FMassFragmentBitSet FMassArchetypeCompositionDescriptor::DebugGetFragments() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460757)

<a id="sym-1460647"></a>

## FMassArchetypeCompositionDescriptor::DebugGetTags

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 232 · prototype

```
FMassTagBitSet FMassArchetypeCompositionDescriptor::DebugGetTags() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460758)

<a id="sym-1460648"></a>

## FMassArchetypeCompositionDescriptor::DebugGetChunkFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 233 · prototype

```
FMassChunkFragmentBitSet FMassArchetypeCompositionDescriptor::DebugGetChunkFragments() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460759)

<a id="sym-1460649"></a>

## FMassArchetypeCompositionDescriptor::DebugGetSharedFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 234 · prototype

```
FMassSharedFragmentBitSet FMassArchetypeCompositionDescriptor::DebugGetSharedFragments() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460760)

<a id="sym-1460650"></a>

## FMassArchetypeCompositionDescriptor::DebugGetConstSharedFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 235 · prototype

```
FMassConstSharedFragmentBitSet FMassArchetypeCompositionDescriptor::DebugGetConstSharedFragments() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460761)

<a id="sym-1460651"></a>

## FMassArchetypeCompositionDescriptor::GetFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 238 · prototype

```
FMassFragmentBitSet FMassArchetypeCompositionDescriptor::GetFragments() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460762)

<a id="sym-1460652"></a>

## FMassArchetypeCompositionDescriptor::GetTags

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 240 · prototype

```
FMassTagBitSet FMassArchetypeCompositionDescriptor::GetTags() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460763)

<a id="sym-1460653"></a>

## FMassArchetypeCompositionDescriptor::GetChunkFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 242 · prototype

```
FMassChunkFragmentBitSet FMassArchetypeCompositionDescriptor::GetChunkFragments() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460764)

<a id="sym-1460654"></a>

## FMassArchetypeCompositionDescriptor::GetSharedFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 244 · prototype

```
FMassSharedFragmentBitSet FMassArchetypeCompositionDescriptor::GetSharedFragments() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460765)

<a id="sym-1460655"></a>

## FMassArchetypeCompositionDescriptor::GetConstSharedFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 246 · prototype

```
FMassConstSharedFragmentBitSet FMassArchetypeCompositionDescriptor::GetConstSharedFragments() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460766)

<a id="sym-1460656"></a>

## FMassArchetypeCompositionDescriptor::SetFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 253 · prototype

```
void FMassArchetypeCompositionDescriptor::SetFragments(const FMassFragmentBitSet & InBitSet)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460767)

Комментарий исходника

```
Functions setting specific type of bits. These functions are a lot slower now.
Consider changing your code to work directly on FMassElementBitSet
```

<a id="sym-1460657"></a>

## FMassArchetypeCompositionDescriptor::SetTags

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 255 · prototype

```
void FMassArchetypeCompositionDescriptor::SetTags(const FMassTagBitSet & InBitSet)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460768)

<a id="sym-1460658"></a>

## FMassArchetypeCompositionDescriptor::SetChunkFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 257 · prototype

```
void FMassArchetypeCompositionDescriptor::SetChunkFragments(const FMassChunkFragmentBitSet & InBitSet)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460769)

<a id="sym-1460659"></a>

## FMassArchetypeCompositionDescriptor::SetSharedFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 259 · prototype

```
void FMassArchetypeCompositionDescriptor::SetSharedFragments(const FMassSharedFragmentBitSet & InBitSet)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460770)

<a id="sym-1460660"></a>

## FMassArchetypeCompositionDescriptor::SetConstSharedFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 261 · prototype

```
void FMassArchetypeCompositionDescriptor::SetConstSharedFragments(const FMassConstSharedFragmentBitSet & InBitSet)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460771)

<a id="sym-1460661"></a>

## FMassArchetypeCompositionDescriptor::SetAllSharedElements

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 263 · prototype

```
void FMassArchetypeCompositionDescriptor::SetAllSharedElements(const FMassElementBitSet & InBitSet)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460772)

<a id="sym-1460662"></a>

## FMassArchetypeCompositionDescriptor::GetAllSharedFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 265 · function

```
FMassElementBitSet FMassArchetypeCompositionDescriptor::GetAllSharedFragments() const
```

AST · строки 265–268

```
267 Возвращает ElementsBitSet & (FMassElementBitSet::GetAllSharedFragments())
```

<a id="sym-1460663"></a>

## FMassArchetypeCompositionDescriptor::GetElementsBitSet

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 270 · function

```
const FMassElementBitSet & FMassArchetypeCompositionDescriptor::GetElementsBitSet() const
```

Границы Ctags · строки 270–273

```
272 Возвращает ElementsBitSet
```

<a id="sym-1460664"></a>

## FMassArchetypeCompositionDescriptor::GetElementsBitSet

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 275 · function

```
FMassElementBitSet & FMassArchetypeCompositionDescriptor::GetElementsBitSet()
```

Границы Ctags · строки 275–278

```
277 Возвращает ElementsBitSet
```

<a id="sym-1460665"></a>

## FMassArchetypeCompositionDescriptor::Get

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 300 · function

```
TBitSet FMassArchetypeCompositionDescriptor::Get() const
```

AST · строки 300–303

```
302 Возвращает ElementsBitSet.Get<TBitSet>()
```

<a id="sym-1460666"></a>

## FMassArchetypeCompositionDescriptor::SetElementsBitSet

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 305 · function

```
void FMassArchetypeCompositionDescriptor::SetElementsBitSet()
```

AST · строки 305–312

```
307 Записывает в ElementsBitSet значение Fragments
308 Обновляет ElementsBitSet операцией += с Tags
309 Обновляет ElementsBitSet операцией += с ChunkFragments
310 Обновляет ElementsBitSet операцией += с SharedFragments
311 Обновляет ElementsBitSet операцией += с ConstSharedFragments
```

<a id="sym-1460667"></a>

## FMassArchetypeCompositionDescriptor::HasAny

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 315 · function

```
bool FMassArchetypeCompositionDescriptor::HasAny() const
```

AST · строки 315–318

```
317 Возвращает ElementsBitSet.HasAny<TElementType>()
```

<a id="sym-1460668"></a>

## FMassArchetypeCompositionDescriptor::HasAll

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 321 · function

```
bool FMassArchetypeCompositionDescriptor::HasAll() const
```

AST · строки 321–324

```
323 Возвращает ElementsBitSet.HasAll<TElementType>()
```

<a id="sym-1460669"></a>

## FMassArchetypeSharedFragmentValues::FMassArchetypeSharedFragmentValues

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 341 · prototype

```
FMassArchetypeSharedFragmentValues::FMassArchetypeSharedFragmentValues()
```

Явное объявление · строки 341–341

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1460670"></a>

## FMassArchetypeSharedFragmentValues::FMassArchetypeSharedFragmentValues

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 343 · function

```
FMassArchetypeSharedFragmentValues::FMassArchetypeSharedFragmentValues(const FMassArchetypeSharedFragmentValues & Other)
```

AST · строки 343–350

```
344 Инициализирует — : HashCache(Other.HashCache) , bSorted(Other.bSorted) , StoredElementsBitSet(Other.StoredElementsBitSet) , ConstSharedFragments(Other.ConstSharedFragments) , SharedFragments(Other.SharedFragments)
349 Пустое тело функции.
```

<a id="sym-1460671"></a>

## FMassArchetypeSharedFragmentValues::FMassArchetypeSharedFragmentValues

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 352 · function

```
FMassArchetypeSharedFragmentValues::FMassArchetypeSharedFragmentValues(FMassArchetypeSharedFragmentValues && Other)
```

AST · строки 352–359

```
353 Инициализирует — : HashCache(Other.HashCache) , bSorted(Other.bSorted) , StoredElementsBitSet(MoveTemp(Other.StoredElementsBitSet)) , ConstSharedFragments(MoveTemp(Other.ConstSharedFragments)) , SharedFragments(MoveTemp(Other.SharedFragments))
358 Пустое тело функции.
```

<a id="sym-1460672"></a>

## FMassArchetypeSharedFragmentValues::operator =

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 361 · function

```
FMassArchetypeSharedFragmentValues & FMassArchetypeSharedFragmentValues::operator =(const FMassArchetypeSharedFragmentValues & Other)
```

Границы Ctags · строки 361–374

```
363 Если (this != &Other)
365   Объявляет — UE::TWriteScopeLock WriteLock{ HashLock };
367   Записывает в StoredElementsBitSet значение Other.StoredElementsBitSet
368   Записывает в ConstSharedFragments значение Other.ConstSharedFragments
369   Записывает в SharedFragments значение Other.SharedFragments
370   Записывает в HashCache значение Other.HashCache
371   Записывает в bSorted значение Other.bSorted
373 Возвращает *this
```

<a id="sym-1460673"></a>

## FMassArchetypeSharedFragmentValues::operator =

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 376 · function

```
FMassArchetypeSharedFragmentValues & FMassArchetypeSharedFragmentValues::operator =(FMassArchetypeSharedFragmentValues && Other)
```

Границы Ctags · строки 376–389

```
378 Если (this != &Other)
380   Объявляет — UE::TWriteScopeLock WriteLock{ HashLock };
382   Записывает в StoredElementsBitSet значение MoveTemp(Other.StoredElementsBitSet)
383   Записывает в ConstSharedFragments значение MoveTemp(Other.ConstSharedFragments)
384   Записывает в SharedFragments значение MoveTemp(Other.SharedFragments)
385   Записывает в HashCache значение Other.HashCache
386   Записывает в bSorted значение Other.bSorted
388 Возвращает *this
```

<a id="sym-1460674"></a>

## FMassArchetypeSharedFragmentValues::CreateCombined

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 396 · prototype

```
FMassArchetypeSharedFragmentValues FMassArchetypeSharedFragmentValues::CreateCombined(const FMassArchetypeSharedFragmentValues & Original,const FMassElementBitSet & NewSharedElementComposition,const FMassArchetypeSharedFragmentValues * SharedFragmentValuesModification)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459056)

Комментарий исходника

```
@param SharedFragmentValuesModification if provided will be used to override or add values already existing in Original.
Needs to be consistent with NewSharedElementComposition, meaning, not add anything that's not already in the bitset. 
Also, if NewSharedElementComposition contains elements not in Original, then SharedFragmentValuesModification has to provide a value for it.
```

<a id="sym-1460675"></a>

## FMassArchetypeSharedFragmentValues::DoesMatchComposition

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 402 · function

```
bool FMassArchetypeSharedFragmentValues::DoesMatchComposition(const FMassArchetypeCompositionDescriptor & InDescriptor) const
```

AST · строки 402–405

```
404 Возвращает DoContainEquivalentSharedFragments(StoredElementsBitSet, InDescriptor.GetElementsBitSet())
```

<a id="sym-1460676"></a>

## FMassArchetypeSharedFragmentValues::DoesMatchComposition

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 407 · function

```
bool FMassArchetypeSharedFragmentValues::DoesMatchComposition(const FMassElementBitSet & CompositionBitSet) const
```

Возвращает результат DoContainEquivalentSharedFragments с аргументами StoredElementsBitSet, CompositionBitSet. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает DoContainEquivalentSharedFragments(StoredElementsBitSet, CompositionBitSet)
```

<a id="sym-1460677"></a>

## FMassArchetypeSharedFragmentValues::IsEquivalent

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 412 · function

```
bool FMassArchetypeSharedFragmentValues::IsEquivalent(const FMassArchetypeSharedFragmentValues & OtherSharedFragmentValues) const
```

AST · строки 412–415

```
414 Возвращает GetTypeHash(*this) == GetTypeHash(OtherSharedFragmentValues)
```

<a id="sym-1460678"></a>

## FMassArchetypeSharedFragmentValues::HasSameValues

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 423 · prototype

```
bool FMassArchetypeSharedFragmentValues::HasSameValues(const FMassArchetypeSharedFragmentValues & Other) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459063)

Комментарий исходника

```
Compares contents of `this` and the Other, and allows different order of elements in both containers.
Note that the function ignores "nulls", i.e. empty FConstSharedStruct and FSharedStruct instances. The function
does care however about matching "mode", meaning ConstSharedFragments and SharedFragments arrays are compared
independently.
```

<a id="sym-1460679"></a>

## FMassArchetypeSharedFragmentValues::ContainsType

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 425 · function

```
bool FMassArchetypeSharedFragmentValues::ContainsType(const UScriptStruct * FragmentType) const
```

AST · строки 425–429

```
427 Возвращает (UE::Mass::IsA<FMassSharedFragment>(FragmentType) || UE::Mass::IsA<FMassConstSharedFragment>(FragmentType)) && StoredElementsBitSet.Contains(FragmentType)
```

<a id="sym-1460680"></a>

## FMassArchetypeSharedFragmentValues::ContainsType

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 432 · function

```
bool FMassArchetypeSharedFragmentValues::ContainsType() const
```

AST · строки 432–442

```
434 Если (UE::Mass::CConstSharedFragment<T> || UE::Mass::CSharedFragment<T>)
436   Возвращает StoredElementsBitSet.Contains(T::StaticStruct())
438 Иначе
440   Возвращает false
```

<a id="sym-1460681"></a>

## FMassArchetypeSharedFragmentValues::Add

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 448 · function

```
void FMassArchetypeSharedFragmentValues::Add(const FConstSharedStruct & Fragment)
```

AST · строки 448–451

```
450 Операция — (void)Add_GetRef(Fragment)
```

<a id="sym-1460682"></a>

## FMassArchetypeSharedFragmentValues::Add_GetRef

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 459 · prototype

```
FConstSharedStruct FMassArchetypeSharedFragmentValues::Add_GetRef(const FConstSharedStruct & Fragment)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459058)

Комментарий исходника

```
Adds Fragment to the collection.
Method will ensure if a fragment of the given FMassConstSharedFragment subclass has already been added.
In that case the method will return the previously added instance if the given type has been added
as a CONST shared fragment and if not it will return an empty FConstSharedStruct.
```

<a id="sym-1460683"></a>

## FMassArchetypeSharedFragmentValues::AddConstSharedFragment

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 462 · function

```
FConstSharedStruct FMassArchetypeSharedFragmentValues::AddConstSharedFragment(const FConstSharedStruct & Fragment)
```

Возвращает результат Add_GetRef с аргументами Fragment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–465

```
464 Возвращает Add_GetRef(Fragment)
```

<a id="sym-1460684"></a>

## FMassArchetypeSharedFragmentValues::Add

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 471 · function

```
void FMassArchetypeSharedFragmentValues::Add(const FSharedStruct & Fragment)
```

AST · строки 471–474

```
473 Операция — (void)Add_GetRef(Fragment)
```

<a id="sym-1460685"></a>

## FMassArchetypeSharedFragmentValues::Add_GetRef

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 482 · prototype

```
FSharedStruct FMassArchetypeSharedFragmentValues::Add_GetRef(const FSharedStruct & Fragment)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459059)

Комментарий исходника

```
Adds Fragment to the collection.
Method will ensure if a fragment of the given FMassSharedFragment subclass has already been added.
In that case the method will return the previously added instance if the given type has been added
as a NON-CONST shared fragment and if not it will return an empty FSharedStruct.
```

<a id="sym-1460686"></a>

## FMassArchetypeSharedFragmentValues::AddSharedFragment

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 485 · function

```
FSharedStruct FMassArchetypeSharedFragmentValues::AddSharedFragment(const FSharedStruct & Fragment)
```

Возвращает результат Add_GetRef с аргументами Fragment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–488

```
487 Возвращает Add_GetRef(Fragment)
```

<a id="sym-1460687"></a>

## FMassArchetypeSharedFragmentValues::ReplaceSharedFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 497 · function

```
void FMassArchetypeSharedFragmentValues::ReplaceSharedFragments(TArrayView<TSharedStruct> Fragments)
```

AST · строки 497–519

```
499 Операция — using FDecayedSharedStruct = TDecay<TSharedStruct>::Type;
501 Вызывает DirtyHashCache()
502 Перебор — for (const TSharedStruct& NewFragment : Fragments)
504   Объявляет — const UScriptStruct* NewFragScriptStruct = NewFragment.GetScriptStruct();
505   Вызывает check(NewFragScriptStruct)
507   Объявляет — bool bEntryFound = false;
508   Перебор — for (FDecayedSharedStruct& MyFragment : GetMutableFragmentsContainer<FDecayedSharedStruct>())
510     Если (MyFragment.GetScriptStruct() == NewFragScriptStruct)
512       Записывает в MyFragment значение NewFragment
513       Записывает в bEntryFound значение true
514       Выходит из ближайшего цикла или switch — break;
517   Вызывает ensureMsgf(bEntryFound, TEXT("Existing fragment of type %s could not be found"), *GetNameSafe(NewFragScriptStruct))
```

<a id="sym-1460688"></a>

## FMassArchetypeSharedFragmentValues::Append

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 527 · prototype

```
int32 FMassArchetypeSharedFragmentValues::Append(const FMassArchetypeSharedFragmentValues & Other)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459064)

Комментарий исходника

```
Appends contents of Other to `this` instance. All common fragments will get overridden with values in Other.
Note that changing a fragments "role" (being const or non-const) is not supported and the function will fail an
ensure when that is attempted.
@return number of fragments added or changed
```

<a id="sym-1460689"></a>

## FMassArchetypeSharedFragmentValues::Remove

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 529 · prototype

```
int32 FMassArchetypeSharedFragmentValues::Remove(const FMassElementBitSet & ElementBitSet)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459065)

<a id="sym-1460690"></a>

## FMassArchetypeSharedFragmentValues::Remove

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 535 · function

```
int32 FMassArchetypeSharedFragmentValues::Remove(const FMassSharedFragmentBitSet & SharedFragmentToRemoveBitSet)
```

AST · строки 535–538

```
537 Возвращает Remove(FMassElementBitSet(SharedFragmentToRemoveBitSet))
```

<a id="sym-1460691"></a>

## FMassArchetypeSharedFragmentValues::Remove

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 544 · function

```
int32 FMassArchetypeSharedFragmentValues::Remove(const FMassConstSharedFragmentBitSet & ConstSharedFragmentToRemoveBitSet)
```

AST · строки 544–547

```
546 Возвращает Remove(FMassElementBitSet(ConstSharedFragmentToRemoveBitSet))
```

<a id="sym-1460692"></a>

## FMassArchetypeSharedFragmentValues::Remove

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 553 · function

```
int32 FMassArchetypeSharedFragmentValues::Remove(const FMassArchetypeCompositionDescriptor & InDescriptor)
```

AST · строки 553–556

```
555 Возвращает Remove(InDescriptor.GetAllSharedFragments())
```

<a id="sym-1460693"></a>

## FMassArchetypeSharedFragmentValues::Remove

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 558 · function

```
int32 FMassArchetypeSharedFragmentValues::Remove(const FMassArchetypeSharedFragmentValues & Other)
```

AST · строки 558–561

```
560 Возвращает Remove(Other.GetBitSet())
```

<a id="sym-1460694"></a>

## FMassArchetypeSharedFragmentValues::GetConstSharedFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 563 · function

```
const TArray<FConstSharedStruct> & FMassArchetypeSharedFragmentValues::GetConstSharedFragments() const
```

Границы Ctags · строки 563–566

```
565 Возвращает ConstSharedFragments
```

<a id="sym-1460695"></a>

## FMassArchetypeSharedFragmentValues::GetMutableSharedFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 568 · function

```
TArray<FSharedStruct> & FMassArchetypeSharedFragmentValues::GetMutableSharedFragments()
```

Границы Ctags · строки 568–571

```
570 Возвращает SharedFragments
```

<a id="sym-1460696"></a>

## FMassArchetypeSharedFragmentValues::GetMutableFragmentsContainer

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 575 · prototype

```
TArray<TSharedStruct> & FMassArchetypeSharedFragmentValues::GetMutableFragmentsContainer()
```

Комментарий исходника

```
depending on TSharedStruct returns Shared or ConstShared fragment container
```

<a id="sym-1460697"></a>

## FMassArchetypeSharedFragmentValues::GetSharedFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 577 · function

```
const TArray<FSharedStruct> & FMassArchetypeSharedFragmentValues::GetSharedFragments() const
```

Границы Ctags · строки 577–580

```
579 Возвращает SharedFragments
```

<a id="sym-1460698"></a>

## FMassArchetypeSharedFragmentValues::GetConstSharedFragmentStruct

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 582 · function

```
FConstSharedStruct FMassArchetypeSharedFragmentValues::GetConstSharedFragmentStruct(const UScriptStruct * StructType) const
```

AST · строки 582–586

```
584 Объявляет — const int32 FragmentIndex = ConstSharedFragments.IndexOfByPredicate(FStructTypeEqualOperator(StructType));
585 Возвращает FragmentIndex != INDEX_NONE ? ConstSharedFragments[FragmentIndex] : FConstSharedStruct()
```

<a id="sym-1460699"></a>

## FMassArchetypeSharedFragmentValues::GetSharedFragmentStruct

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 588 · function

```
FSharedStruct FMassArchetypeSharedFragmentValues::GetSharedFragmentStruct(const UScriptStruct * StructType)
```

AST · строки 588–592

```
590 Объявляет — const int32 FragmentIndex = SharedFragments.IndexOfByPredicate(FStructTypeEqualOperator(StructType));
591 Возвращает FragmentIndex != INDEX_NONE ? SharedFragments[FragmentIndex] : FSharedStruct()
```

<a id="sym-1460700"></a>

## FMassArchetypeSharedFragmentValues::GetSharedFragmentStruct

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 594 · function

```
FConstSharedStruct FMassArchetypeSharedFragmentValues::GetSharedFragmentStruct(const UScriptStruct * StructType) const
```

AST · строки 594–598

```
596 Объявляет — const int32 FragmentIndex = SharedFragments.IndexOfByPredicate(FStructTypeEqualOperator(StructType));
597 Возвращает FragmentIndex != INDEX_NONE ? SharedFragments[FragmentIndex] : FSharedStruct()
```

<a id="sym-1460701"></a>

## FMassArchetypeSharedFragmentValues::GetBitSet

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 600 · function

```
const FMassElementBitSet & FMassArchetypeSharedFragmentValues::GetBitSet() const
```

Границы Ctags · строки 600–603

```
602 Возвращает StoredElementsBitSet
```

<a id="sym-1460702"></a>

## FMassArchetypeSharedFragmentValues::GetSharedFragmentBitSet

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 606 · function

```
FMassSharedFragmentBitSet FMassArchetypeSharedFragmentValues::GetSharedFragmentBitSet() const
```

Возвращает результат GetBitSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 606–609

```
608 Возвращает GetBitSet()
```

<a id="sym-1460703"></a>

## FMassArchetypeSharedFragmentValues::GetConstSharedFragmentBitSet

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 612 · function

```
FMassConstSharedFragmentBitSet FMassArchetypeSharedFragmentValues::GetConstSharedFragmentBitSet() const
```

Возвращает результат GetBitSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 612–615

```
614 Возвращает GetBitSet()
```

<a id="sym-1460704"></a>

## FMassArchetypeSharedFragmentValues::DirtyHashCache

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 617 · function

```
void FMassArchetypeSharedFragmentValues::DirtyHashCache()
```

AST · строки 617–623

```
619 Объявляет — UE::TWriteScopeLock ScopeLock{ HashLock };
620 Записывает в HashCache значение UINT32_MAX
622 Записывает в bSorted значение (SharedFragments.Num() + ConstSharedFragments.Num() <= 1)
```

<a id="sym-1460705"></a>

## FMassArchetypeSharedFragmentValues::CacheHash

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 626 · function

```
uint32 FMassArchetypeSharedFragmentValues::CacheHash() const
```

AST · строки 626–641

```
629 Объявляет — UE::TReadScopeLock ReadLock{ HashLock };
630 Если (HashCache != UINT32_MAX)
632   Возвращает HashCache
637 Объявляет — UE::TWriteScopeLock WriteLock{ HashLock };
638 Записывает в HashCache значение CalculateHash()
639 Возвращает HashCache
```

<a id="sym-1460706"></a>

## GetTypeHash

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 643 · function

```
uint32 GetTypeHash(const FMassArchetypeSharedFragmentValues & SharedFragmentValues)
```

Возвращает результат SharedFragmentValues.CacheHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 643–646

```
645 Возвращает SharedFragmentValues.CacheHash()
```

<a id="sym-1460707"></a>

## FMassArchetypeSharedFragmentValues::CalculateHash

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 648 · prototype

```
uint32 FMassArchetypeSharedFragmentValues::CalculateHash() const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459060)

<a id="sym-1460708"></a>

## FMassArchetypeSharedFragmentValues::GetAllocatedSize

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 649 · prototype

```
SIZE_T FMassArchetypeSharedFragmentValues::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460773)

<a id="sym-1460709"></a>

## FMassArchetypeSharedFragmentValues::Sort

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 651 · function

```
void FMassArchetypeSharedFragmentValues::Sort()
```

AST · строки 651–659

```
653 Если (!bSorted)
655   Вызывает ConstSharedFragments.Sort(FStructTypeSortOperator())
656   Вызывает SharedFragments.Sort(FStructTypeSortOperator())
657   Записывает в bSorted значение true
```

<a id="sym-1460710"></a>

## FMassArchetypeSharedFragmentValues::IsSorted

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 661 · prototype

```
bool FMassArchetypeSharedFragmentValues::IsSorted() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460774)

<a id="sym-1460711"></a>

## FMassArchetypeSharedFragmentValues::IsEmpty

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 663 · prototype

```
bool FMassArchetypeSharedFragmentValues::IsEmpty() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460775)

<a id="sym-1460712"></a>

## FMassArchetypeSharedFragmentValues::Reset

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 665 · prototype

```
void FMassArchetypeSharedFragmentValues::Reset()
```

[Разбор связанной реализации](symbols-1461.md#sym-1460776)

<a id="sym-1460713"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 717 · prototype

```
ENUM_CLASS_FLAGS(EMassObservedOperationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1460714"></a>

## LexToString

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 718 · prototype

```
FString LexToString(const EMassObservedOperationFlags Value)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459052)

<a id="sym-1460715"></a>

## FMassGenericPayloadView::FMassGenericPayloadView

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 733 · prototype

```
FMassGenericPayloadView::FMassGenericPayloadView()
```

Явное объявление · строки 733–733

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1460716"></a>

## FMassGenericPayloadView::FMassGenericPayloadView

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 734 · function

```
FMassGenericPayloadView::FMassGenericPayloadView(TArray<FStructArrayView> & SourceData)
```

AST · строки 734–736

```
735 Инициализирует — : Content(SourceData)
736 Пустое тело функции.
```

<a id="sym-1460717"></a>

## FMassGenericPayloadView::FMassGenericPayloadView

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 737 · function

```
FMassGenericPayloadView::FMassGenericPayloadView(TArrayView<FStructArrayView> SourceData)
```

AST · строки 737–739

```
738 Инициализирует — : Content(SourceData)
739 Пустое тело функции.
```

<a id="sym-1460718"></a>

## FMassGenericPayloadView::Num

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 741 · function

```
int32 FMassGenericPayloadView::Num() const
```

Возвращает результат Content.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 741–744

```
743 Возвращает Content.Num()
```

<a id="sym-1460719"></a>

## FMassGenericPayloadView::Reset

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 746 · function

```
void FMassGenericPayloadView::Reset()
```

AST · строки 746–749

```
748 Записывает в Content значение TArrayView<FStructArrayView>()
```

<a id="sym-1460720"></a>

## FMassGenericPayloadView::Swap

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 751 · function

```
void FMassGenericPayloadView::Swap(const int32 A,const int32 B)
```

AST · строки 751–757

```
753 Перебор — for (FStructArrayView& View : Content)
755   Вызывает View.Swap(A, B)
```

<a id="sym-1460721"></a>

## FMassGenericPayloadView::SwapElementsToEnd

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 760 · prototype

```
void FMassGenericPayloadView::SwapElementsToEnd(int32 StartIndex,int32 NumToMove)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459068)

Комментарий исходника

```
Moves NumToMove elements to the back of the viewed collection.
```

<a id="sym-1460722"></a>

## FMassGenericPayloadViewSlice::FMassGenericPayloadViewSlice

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 771 · prototype

```
FMassGenericPayloadViewSlice::FMassGenericPayloadViewSlice()
```

Явное объявление · строки 771–771

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1460723"></a>

## FMassGenericPayloadViewSlice::FMassGenericPayloadViewSlice

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 772 · function

```
FMassGenericPayloadViewSlice::FMassGenericPayloadViewSlice(const FMassGenericPayloadView & InSource,const int32 InStartIndex,const int32 InCount)
```

AST · строки 772–775

```
773 Инициализирует — : Source(InSource), StartIndex(InStartIndex), Count(InCount)
774 Пустое тело функции.
```

<a id="sym-1460724"></a>

## FMassGenericPayloadViewSlice::operator []

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 777 · function

```
FStructArrayView FMassGenericPayloadViewSlice::operator [](const int32 Index) const
```

AST · строки 777–780

```
779 Возвращает Source.Content[Index].Slice(StartIndex, Count)
```

<a id="sym-1460725"></a>

## FMassGenericPayloadViewSlice::Num

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 783 · function

```
int32 FMassGenericPayloadViewSlice::Num() const
```

Возвращает результат Source.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 783–786

```
785 Возвращает Source.Num()
```

<a id="sym-1460726"></a>

## FMassGenericPayloadViewSlice::IsEmpty

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 788 · function

```
bool FMassGenericPayloadViewSlice::IsEmpty() const
```

AST · строки 788–791

```
790 Возвращает !(Source.Num() > 0 && Count > 0)
```

<a id="sym-1460727"></a>

## UE::Mass::TMultiTypeList::PopulateBitSet

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 816 · function

```
void UE::Mass::TMultiTypeList::PopulateBitSet(TBitSetType & OutBitSet)
```

AST · строки 816–820

```
818 Вызывает Super::PopulateBitSet(OutBitSet)
819 Обновляет OutBitSet операцией += с TBitSetType::template GetTypeBitSet<FType>()
```

<a id="sym-1460728"></a>

## UE::Mass::TMultiTypeList::PopulateBitSet

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 834 · function

```
void UE::Mass::TMultiTypeList::PopulateBitSet(TBitSetType & OutBitSet)
```

AST · строки 834–837

```
836 Обновляет OutBitSet операцией += с TBitSetType::template GetTypeBitSet<FType>()
```

<a id="sym-1460729"></a>

## UE::Mass::TMultiArray::GetAllocatedSize

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 856 · function

```
SIZE_T UE::Mass::TMultiArray::GetAllocatedSize() const
```

AST · строки 856–859

```
858 Возвращает FragmentInstances.GetAllocatedSize() + Super::GetAllocatedSize()
```

<a id="sym-1460730"></a>

## UE::Mass::TMultiArray::GetNumArrays

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 861 · function

```
int UE::Mass::TMultiArray::GetNumArrays() const
```

AST · строки 861–864

```
863 Возвращает Ordinal + 1
```

<a id="sym-1460731"></a>

## UE::Mass::TMultiArray::Add

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 868 · function

```
void UE::Mass::TMultiArray::Add(const FType & Item,TInstances...Rest)
```

AST · строки 868–872

```
870 Вызывает FragmentInstances.Add(Item)
871 Вызывает Super::Add(Forward<TInstances>(Rest)...)
```

<a id="sym-1460732"></a>

## UE::Mass::TMultiArray::Add

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 876 · function

```
void UE::Mass::TMultiArray::Add(FType && Item,TInstances...Rest)
```

AST · строки 876–880

```
878 Вызывает FragmentInstances.Emplace(Forward<FType>(Item))
879 Вызывает Super::Add(Forward<TInstances>(Rest)...)
```

<a id="sym-1460733"></a>

## UE::Mass::TMultiArray::GetAsGenericMultiArray

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 883 · function

```
void UE::Mass::TMultiArray::GetAsGenericMultiArray(TArray<FStructArrayView,AllocatorType> & A)
```

AST · строки 883–887

```
885 Вызывает Super::GetAsGenericMultiArray(A)
886 Вызывает A.Add(FStructArrayView(FragmentInstances))
```

<a id="sym-1460734"></a>

## UE::Mass::TMultiArray::GetAsNonTagGenericMultiArray

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 892 · function

```
void UE::Mass::TMultiArray::GetAsNonTagGenericMultiArray(TArray<FStructArrayView,AllocatorType> & A)
```

AST · строки 892–899

```
894 Вызывает Super::GetAsNonTagGenericMultiArray(A)
895 Если (!TIsDerivedFrom<FType, FMassTag>::Value)
897   Вызывает A.Add(FStructArrayView(FragmentInstances))
```

<a id="sym-1460735"></a>

## UE::Mass::TMultiArray::GatherAffectedFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 901 · function

```
void UE::Mass::TMultiArray::GatherAffectedFragments(FMassFragmentBitSet & OutBitSet) const
```

AST · строки 901–905

```
903 Вызывает Super::GatherAffectedFragments(OutBitSet)
904 Обновляет OutBitSet операцией += с FMassFragmentBitSet::GetTypeBitSet<FType>()
```

<a id="sym-1460736"></a>

## UE::Mass::TMultiArray::GetheredAffectedFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 908 · function

```
void UE::Mass::TMultiArray::GetheredAffectedFragments(FMassFragmentBitSet & OutBitSet) const
```

Передаёт управление GatherAffectedFragments с аргументами OutBitSet. Сам вызов записан как отдельная инструкция.

AST · строки 908–911

```
910 Вызывает GatherAffectedFragments(OutBitSet)
```

<a id="sym-1460737"></a>

## UE::Mass::TMultiArray::Reset

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 913 · function

```
void UE::Mass::TMultiArray::Reset()
```

AST · строки 913–917

```
915 Вызывает Super::Reset()
916 Вызывает FragmentInstances.Reset()
```

<a id="sym-1460738"></a>

## UE::Mass::TMultiArray::GetAllocatedSize

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 929 · function

```
SIZE_T UE::Mass::TMultiArray::GetAllocatedSize() const
```

Возвращает результат FragmentInstances.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 929–932

```
931 Возвращает FragmentInstances.GetAllocatedSize()
```

<a id="sym-1460739"></a>

## UE::Mass::TMultiArray::GetNumArrays

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 934 · function

```
int UE::Mass::TMultiArray::GetNumArrays() const
```

AST · строки 934–937

```
936 Возвращает Ordinal + 1
```

<a id="sym-1460740"></a>

## UE::Mass::TMultiArray::Add

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 939 · function

```
void UE::Mass::TMultiArray::Add(const FType & Item)
```

Передаёт управление FragmentInstances.Add с аргументами Item. Сам вызов записан как отдельная инструкция.

AST · строки 939–942

```
941 Вызывает FragmentInstances.Add(Item)
```

<a id="sym-1460741"></a>

## UE::Mass::TMultiArray::Add

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 944 · function

```
void UE::Mass::TMultiArray::Add(FType && Item)
```

AST · строки 944–947

```
946 Вызывает FragmentInstances.Emplace(Forward<FType>(Item))
```

<a id="sym-1460742"></a>

## UE::Mass::TMultiArray::GetAsGenericMultiArray

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 950 · function

```
void UE::Mass::TMultiArray::GetAsGenericMultiArray(TArray<FStructArrayView,AllocatorType> & A)
```

AST · строки 950–953

```
952 Вызывает A.Add(FStructArrayView(FragmentInstances))
```

<a id="sym-1460743"></a>

## UE::Mass::TMultiArray::GetAsNonTagGenericMultiArray

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 957 · function

```
void UE::Mass::TMultiArray::GetAsNonTagGenericMultiArray(TArray<FStructArrayView,AllocatorType> & A)
```

AST · строки 957–963

```
959 Если (!TIsDerivedFrom<FType, FMassTag>::Value)
961   Вызывает A.Add(FStructArrayView(FragmentInstances))
```

<a id="sym-1460744"></a>

## UE::Mass::TMultiArray::GatherAffectedFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 965 · function

```
void UE::Mass::TMultiArray::GatherAffectedFragments(FMassFragmentBitSet & OutBitSet) const
```

AST · строки 965–968

```
967 Обновляет OutBitSet операцией += с FMassFragmentBitSet::GetTypeBitSet<FType>()
```

<a id="sym-1460745"></a>

## UE::Mass::TMultiArray::GetheredAffectedFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 971 · function

```
void UE::Mass::TMultiArray::GetheredAffectedFragments(FMassFragmentBitSet & OutBitSet) const
```

Передаёт управление GatherAffectedFragments с аргументами OutBitSet. Сам вызов записан как отдельная инструкция.

AST · строки 971–974

```
973 Вызывает GatherAffectedFragments(OutBitSet)
```

<a id="sym-1460746"></a>

## UE::Mass::TMultiArray::Reset

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 976 · function

```
void UE::Mass::TMultiArray::Reset()
```

Передаёт управление FragmentInstances.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 976–979

```
978 Вызывает FragmentInstances.Reset()
```

<a id="sym-1460747"></a>

## FMassArchetypeCreationParams::FMassArchetypeCreationParams

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 989 · prototype

```
FMassArchetypeCreationParams::FMassArchetypeCreationParams()
```

Явное объявление · строки 989–989

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1460748"></a>

## FMassArchetypeCreationParams::FMassArchetypeCreationParams

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 990 · function

```
FMassArchetypeCreationParams::FMassArchetypeCreationParams(const FName DebugName)
```

AST · строки 990–993

```
991 Инициализирует — : DebugName(DebugName)
992 Пустое тело функции.
```

<a id="sym-1460749"></a>

## FMassArchetypeCreationParams::FMassArchetypeCreationParams

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 995 · prototype

```
FMassArchetypeCreationParams::FMassArchetypeCreationParams(const struct FMassArchetypeData & Archetype)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459069)

<a id="sym-1460750"></a>

## FMassArchetypeCompositionDescriptor::GetContainer

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1013 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS auto FMassArchetypeCompositionDescriptor::GetContainer() const
```

AST · строки 1013–1039

```
1015 Если (std::is_same_v<FMassFragment, T>)
1017   Возвращает ElementsBitSet.Get<FMassFragmentBitSet>()
1019 Иначе
1019   Если (std::is_same_v<FMassTag, T>)
1021     Возвращает ElementsBitSet.Get<FMassTagBitSet>()
1023   Иначе
1023     Если (std::is_same_v<FMassChunkFragment, T>)
1025       Возвращает ElementsBitSet.Get<FMassChunkFragmentBitSet>()
1027     Иначе
1027       Если (std::is_same_v<FMassSharedFragment, T>)
1029         Возвращает ElementsBitSet.Get<FMassSharedFragmentBitSet>()
1031       Иначе
1031         Если (std::is_same_v<FMassConstSharedFragment, T>)
1033           Возвращает ElementsBitSet.Get<FMassConstSharedFragmentBitSet>()
1035         Иначе
1037           Операция — static_assert(UE::Mass::TAlwaysFalse<T>, "Unknown element type passed to GetContainer.");
```

<a id="sym-1460751"></a>

## FMassArchetypeCompositionDescriptor::Contains

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1042 · function

```
bool FMassArchetypeCompositionDescriptor::Contains() const
```

AST · строки 1042–1045

```
1044 Возвращает ElementsBitSet.Contains(T::StaticStruct())
```

<a id="sym-1460752"></a>

## FMassArchetypeCompositionDescriptor::Contains

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1047 · function

```
bool FMassArchetypeCompositionDescriptor::Contains(TNotNull<const UScriptStruct * > ElementType) const
```

Возвращает результат ElementsBitSet.Contains с аргументами ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1047–1050

```
1049 Возвращает ElementsBitSet.Contains(ElementType)
```

<a id="sym-1460753"></a>

## FMassArchetypeCompositionDescriptor::Add

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1053 · function

```
void FMassArchetypeCompositionDescriptor::Add()
```

AST · строки 1053–1056

```
1055 Возвращает ElementsBitSet.Add(T::StaticStruct())
```

<a id="sym-1460754"></a>

## FMassArchetypeCompositionDescriptor::Add

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1058 · function

```
void FMassArchetypeCompositionDescriptor::Add(TNotNull<const UScriptStruct * > ElementType)
```

Возвращает результат ElementsBitSet.Add с аргументами ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1058–1061

```
1060 Возвращает ElementsBitSet.Add(ElementType)
```

<a id="sym-1460755"></a>

## FMassArchetypeCompositionDescriptor::Remove

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1064 · function

```
void FMassArchetypeCompositionDescriptor::Remove()
```

AST · строки 1064–1067

```
1066 Возвращает ElementsBitSet.Remove(T::StaticStruct())
```

<a id="sym-1460756"></a>

## FMassArchetypeCompositionDescriptor::Remove

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1069 · function

```
void FMassArchetypeCompositionDescriptor::Remove(TNotNull<const UScriptStruct * > ElementType)
```

Возвращает результат ElementsBitSet.Remove с аргументами ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1069–1072

```
1071 Возвращает ElementsBitSet.Remove(ElementType)
```

<a id="sym-1460757"></a>

## FMassArchetypeCompositionDescriptor::DebugGetFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1074 · function

```
FMassFragmentBitSet FMassArchetypeCompositionDescriptor::DebugGetFragments() const
```

AST · строки 1074–1077

```
1076 Возвращает ElementsBitSet.Get<FMassFragmentBitSet>()
```

<a id="sym-1460758"></a>

## FMassArchetypeCompositionDescriptor::DebugGetTags

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1079 · function

```
FMassTagBitSet FMassArchetypeCompositionDescriptor::DebugGetTags() const
```

AST · строки 1079–1082

```
1081 Возвращает ElementsBitSet.Get<FMassTagBitSet>()
```

<a id="sym-1460759"></a>

## FMassArchetypeCompositionDescriptor::DebugGetChunkFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1084 · function

```
FMassChunkFragmentBitSet FMassArchetypeCompositionDescriptor::DebugGetChunkFragments() const
```

AST · строки 1084–1087

```
1086 Возвращает ElementsBitSet.Get<FMassChunkFragmentBitSet>()
```

<a id="sym-1460760"></a>

## FMassArchetypeCompositionDescriptor::DebugGetSharedFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1089 · function

```
FMassSharedFragmentBitSet FMassArchetypeCompositionDescriptor::DebugGetSharedFragments() const
```

AST · строки 1089–1092

```
1091 Возвращает ElementsBitSet.Get<FMassSharedFragmentBitSet>()
```

<a id="sym-1460761"></a>

## FMassArchetypeCompositionDescriptor::DebugGetConstSharedFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1094 · function

```
FMassConstSharedFragmentBitSet FMassArchetypeCompositionDescriptor::DebugGetConstSharedFragments() const
```

AST · строки 1094–1097

```
1096 Возвращает ElementsBitSet.Get<FMassConstSharedFragmentBitSet>()
```

<a id="sym-1460762"></a>

## FMassArchetypeCompositionDescriptor::GetFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1099 · function

```
FMassFragmentBitSet FMassArchetypeCompositionDescriptor::GetFragments() const
```

Возвращает результат DebugGetFragments без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1099–1102

```
1101 Возвращает DebugGetFragments()
```

<a id="sym-1460763"></a>

## FMassArchetypeCompositionDescriptor::GetTags

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1104 · function

```
FMassTagBitSet FMassArchetypeCompositionDescriptor::GetTags() const
```

Возвращает результат DebugGetTags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1104–1107

```
1106 Возвращает DebugGetTags()
```

<a id="sym-1460764"></a>

## FMassArchetypeCompositionDescriptor::GetChunkFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1109 · function

```
FMassChunkFragmentBitSet FMassArchetypeCompositionDescriptor::GetChunkFragments() const
```

Возвращает результат DebugGetChunkFragments без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1109–1112

```
1111 Возвращает DebugGetChunkFragments()
```

<a id="sym-1460765"></a>

## FMassArchetypeCompositionDescriptor::GetSharedFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1114 · function

```
FMassSharedFragmentBitSet FMassArchetypeCompositionDescriptor::GetSharedFragments() const
```

Возвращает результат DebugGetSharedFragments без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1114–1117

```
1116 Возвращает DebugGetSharedFragments()
```

<a id="sym-1460766"></a>

## FMassArchetypeCompositionDescriptor::GetConstSharedFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1119 · function

```
FMassConstSharedFragmentBitSet FMassArchetypeCompositionDescriptor::GetConstSharedFragments() const
```

Возвращает результат DebugGetConstSharedFragments без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1119–1122

```
1121 Возвращает DebugGetConstSharedFragments()
```

<a id="sym-1460767"></a>

## FMassArchetypeCompositionDescriptor::SetFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1124 · function

```
void FMassArchetypeCompositionDescriptor::SetFragments(const FMassFragmentBitSet & InBitSet)
```

AST · строки 1124–1127

```
1126 Записывает в ElementsBitSet значение (ElementsBitSet - UE::Mass::FElementBitSet::GetTypeBitArray(UE::Mass::EElementType::Fragment)) + InBitSet
```

<a id="sym-1460768"></a>

## FMassArchetypeCompositionDescriptor::SetTags

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1129 · function

```
void FMassArchetypeCompositionDescriptor::SetTags(const FMassTagBitSet & InBitSet)
```

AST · строки 1129–1132

```
1131 Записывает в ElementsBitSet значение (ElementsBitSet - UE::Mass::FElementBitSet::GetTypeBitArray(UE::Mass::EElementType::Tag)) + InBitSet
```

<a id="sym-1460769"></a>

## FMassArchetypeCompositionDescriptor::SetChunkFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1134 · function

```
void FMassArchetypeCompositionDescriptor::SetChunkFragments(const FMassChunkFragmentBitSet & InBitSet)
```

AST · строки 1134–1137

```
1136 Записывает в ElementsBitSet значение (ElementsBitSet - UE::Mass::FElementBitSet::GetTypeBitArray(UE::Mass::EElementType::ChunkFragment)) + InBitSet
```

<a id="sym-1460770"></a>

## FMassArchetypeCompositionDescriptor::SetSharedFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1139 · function

```
void FMassArchetypeCompositionDescriptor::SetSharedFragments(const FMassSharedFragmentBitSet & InBitSet)
```

AST · строки 1139–1142

```
1141 Записывает в ElementsBitSet значение (ElementsBitSet - UE::Mass::FElementBitSet::GetTypeBitArray(UE::Mass::EElementType::SharedFragment)) + InBitSet
```

<a id="sym-1460771"></a>

## FMassArchetypeCompositionDescriptor::SetConstSharedFragments

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1144 · function

```
void FMassArchetypeCompositionDescriptor::SetConstSharedFragments(const FMassConstSharedFragmentBitSet & InBitSet)
```

AST · строки 1144–1147

```
1146 Записывает в ElementsBitSet значение (ElementsBitSet - UE::Mass::FElementBitSet::GetTypeBitArray(UE::Mass::EElementType::ConstSharedFragment)) + InBitSet
```

<a id="sym-1460772"></a>

## FMassArchetypeCompositionDescriptor::SetAllSharedElements

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1149 · function

```
void FMassArchetypeCompositionDescriptor::SetAllSharedElements(const FMassElementBitSet & InBitSet)
```

AST · строки 1149–1152

```
1151 Записывает в ElementsBitSet значение (ElementsBitSet - ElementsBitSet.GetAllSharedFragments()) + InBitSet
```

<a id="sym-1460773"></a>

## FMassArchetypeSharedFragmentValues::GetAllocatedSize

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1155 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS SIZE_T FMassArchetypeSharedFragmentValues::GetAllocatedSize() const
```

AST · строки 1155–1160

```
1157 Возвращает StoredElementsBitSet.GetAllocatedSize() + ConstSharedFragments.GetAllocatedSize() + SharedFragments.GetAllocatedSize()
```

<a id="sym-1460774"></a>

## FMassArchetypeSharedFragmentValues::IsSorted

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1162 · function

```
bool FMassArchetypeSharedFragmentValues::IsSorted() const
```

AST · строки 1162–1165

```
1164 Возвращает bSorted
```

<a id="sym-1460775"></a>

## FMassArchetypeSharedFragmentValues::IsEmpty

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1167 · function

```
bool FMassArchetypeSharedFragmentValues::IsEmpty() const
```

AST · строки 1167–1170

```
1169 Возвращает ConstSharedFragments.IsEmpty() && SharedFragments.IsEmpty()
```

<a id="sym-1460776"></a>

## FMassArchetypeSharedFragmentValues::Reset

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1172 · function

```
void FMassArchetypeSharedFragmentValues::Reset()
```

AST · строки 1172–1181

```
1174 Объявляет — UE::TWriteScopeLock ScopeLock{ HashLock };
1176 Записывает в HashCache значение UINT32_MAX
1177 Записывает в bSorted значение false
1178 Вызывает StoredElementsBitSet.Reset()
1179 Вызывает ConstSharedFragments.Reset()
1180 Вызывает SharedFragments.Reset()
```

<a id="sym-1460777"></a>

## FMassArchetypeSharedFragmentValues::GetMutableFragmentsContainer

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1184 · function

```
TArray<FSharedStruct> & FMassArchetypeSharedFragmentValues::GetMutableFragmentsContainer()
```

Границы Ctags · строки 1184–1187

```
1186 Возвращает SharedFragments
```

<a id="sym-1460778"></a>

## FMassArchetypeSharedFragmentValues::GetMutableFragmentsContainer

Source/Runtime/MassEntity/Public/MassEntityTypes.h, строка 1190 · function

```
TArray<FConstSharedStruct> & FMassArchetypeSharedFragmentValues::GetMutableFragmentsContainer()
```

Границы Ctags · строки 1190–1193

```
1192 Возвращает ConstSharedFragments
```

<a id="sym-1460779"></a>

## UE::Mass::Utils::GetProcessorExecutionFlagsForWorld

Source/Runtime/MassEntity/Public/MassEntityUtils.h, строка 16 · prototype

```
EProcessorExecutionFlags UE::Mass::Utils::GetProcessorExecutionFlagsForWorld(const UWorld & World)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459070)

Комментарий исходника

```
returns the current execution mode for the processors calculated from the world network mode
```

<a id="sym-1460780"></a>

## UE::Mass::Utils::DetermineProcessorExecutionFlags

Source/Runtime/MassEntity/Public/MassEntityUtils.h, строка 19 · prototype

```
EProcessorExecutionFlags UE::Mass::Utils::DetermineProcessorExecutionFlags(const UWorld * World,EProcessorExecutionFlags ExecutionFlagsOverride=EProcessorExecutionFlags::None)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459071)

Комментарий исходника

```
based on the given World (which can be null) and 'ExecutionFlagsOverride', the function determines the execution flags to use
```

<a id="sym-1460781"></a>

## UE::Mass::Utils::DetermineProcessorSupportedTickTypes

Source/Runtime/MassEntity/Public/MassEntityUtils.h, строка 22 · prototype

```
uint8 UE::Mass::Utils::DetermineProcessorSupportedTickTypes(const UWorld * World)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459072)

Комментарий исходника

```
based on the given World (which can be null), the function determines additional level tick types for the processing phases
```

<a id="sym-1460782"></a>

## UE::Mass::Utils::CreateEntityCollections

Source/Runtime/MassEntity/Public/MassEntityUtils.h, строка 28 · prototype

```
void UE::Mass::Utils::CreateEntityCollections(const FMassEntityManager & EntityManager,const TConstArrayView<FMassEntityHandle> Entities,const FMassArchetypeEntityCollection::EDuplicatesHandling DuplicatesHandling,TArray<FMassArchetypeEntityCollection> & OutEntityCollections)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459073)

Комментарий исходника

```
Fills OutEntityCollections with per-archetype FMassArchetypeEntityCollection instances. 
@param DuplicatesHandling used to inform the function whether to expect duplicates.
```

<a id="sym-1460783"></a>

## UE::Mass::Utils::AbstractSort

Source/Runtime/MassEntity/Public/MassEntityUtils.h, строка 52 · function

```
void UE::Mass::Utils::AbstractSort(const int32 NumElements,TPred && Predicate,TSwap && SwapFunctor)
```

AST · строки 52–82

```
54 Если (NumElements == 0)
56   Завершает вызов без значения
59 Объявляет — TArray<int32> Indices;
60 Вызывает Indices.AddUninitialized(NumElements)
61 Объявляет — int i = 0;
62 Тело цикла — do
64   Записывает в Indices[i] значение i
62 Условие продолжения — (++i < NumElements)
67 Вызывает Indices.Sort(Predicate)
69 Цикл — for (i = 0; i < NumElements; ++i)
71   Объявляет — int32 SwapFromIndex = Indices[i];
72   Цикл с условием — while (SwapFromIndex < i)
74     Записывает в SwapFromIndex значение Indices[SwapFromIndex]
77   Если (SwapFromIndex != i)
79     Вызывает SwapFunctor(i, SwapFromIndex)
```

<a id="sym-1460784"></a>

## UE::Mass::Utils::GetEntityManager

Source/Runtime/MassEntity/Public/MassEntityUtils.h, строка 84 · prototype

```
FMassEntityManager * UE::Mass::Utils::GetEntityManager(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459074)

<a id="sym-1460785"></a>

## UE::Mass::Utils::GetEntityManager

Source/Runtime/MassEntity/Public/MassEntityUtils.h, строка 85 · prototype

```
FMassEntityManager * UE::Mass::Utils::GetEntityManager(const UWorld * World)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459075)

<a id="sym-1460786"></a>

## UE::Mass::Utils::GetEntityManagerChecked

Source/Runtime/MassEntity/Public/MassEntityUtils.h, строка 86 · prototype

```
FMassEntityManager & UE::Mass::Utils::GetEntityManagerChecked(const UWorld & World)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459076)

<a id="sym-1460787"></a>

## FMassEntityView::FMassEntityView

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 27 · prototype

```
FMassEntityView::FMassEntityView()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1460788"></a>

## FMassEntityView::FMassEntityView

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 35 · prototype

```
UE_API FMassEntityView::FMassEntityView(const FMassArchetypeHandle & ArchetypeHandle,FMassEntityHandle Entity)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459077)

Комментарий исходника

```
Resolves Entity against ArchetypeHandle. Note that this approach requires the caller to ensure that Entity
 indeed belongs to ArchetypeHandle. If not the call will fail a check. As a remedy calling the 
 FMassEntityManager-flavored constructor is recommended since it will first find the appropriate archetype for
 Entity.
```

<a id="sym-1460789"></a>

## FMassEntityView::FMassEntityView

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 41 · prototype

```
UE_API FMassEntityView::FMassEntityView(const FMassEntityManager & EntityManager,FMassEntityHandle Entity)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459078)

Комментарий исходника

```
Finds the archetype Entity belongs to and then resolves against it. The caller is responsible for ensuring
 that the given Entity is in fact a valid ID tied to any of the archetypes
```

<a id="sym-1460790"></a>

## FMassEntityView::TryMakeView

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 47 · prototype

```
UE_API FMassEntityView FMassEntityView::TryMakeView(const FMassEntityManager & EntityManager,FMassEntityHandle Entity)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459079)

Комментарий исходника

```
If the given handle represents a valid entity the function will create a FMassEntityView just like a constructor 
would. If the entity is not valid the produced view will be "unset".
```

<a id="sym-1460791"></a>

## FMassEntityView::GetEntity

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 49 · function

```
FMassEntityHandle FMassEntityView::GetEntity() const
```

AST · строки 49–52

```
51 Возвращает Entity
```

<a id="sym-1460792"></a>

## FMassEntityView::GetFragmentData

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 56 · function

```
T & FMassEntityView::GetFragmentData() const
```

Границы Ctags · строки 56–63

```
58 Операция — static_assert(!UE::Mass::CTag<T>, "Given struct doesn't represent a valid fragment type but a tag. Use HasTag instead.");
60 Вызывает MASS_STATIC_CHECK_FRAGMENT(T)
62 Возвращает *static_cast<T*>(GetFragmentPtrChecked(*T::StaticStruct()))
```

<a id="sym-1460793"></a>

## FMassEntityView::GetFragmentDataPtr

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 67 · function

```
T * FMassEntityView::GetFragmentDataPtr() const
```

AST · строки 67–74

```
69 Операция — static_assert(!UE::Mass::CTag<T>, "Given struct doesn't represent a valid fragment type but a tag. Use HasTag instead.");
71 Вызывает MASS_STATIC_CHECK_FRAGMENT(T)
73 Возвращает static_cast<T*>(GetFragmentPtr(*T::StaticStruct()))
```

<a id="sym-1460794"></a>

## FMassEntityView::GetFragmentDataStruct

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 76 · function

```
FStructView FMassEntityView::GetFragmentDataStruct(const UScriptStruct * FragmentType) const
```

AST · строки 76–80

```
78 Вызывает check(FragmentType)
79 Возвращает FStructView(FragmentType, static_cast<uint8*>(GetFragmentPtr(*FragmentType)))
```

<a id="sym-1460795"></a>

## FMassEntityView::GetSparseFragmentDataPtr

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 84 · function

```
requires UE::Mass::CFragment<T> const T * FMassEntityView::GetSparseFragmentDataPtr() const
```

AST · строки 84–87

```
86 Возвращает GetSparseFragmentPtr(T::StaticStruct()).template GetPtr<T>()
```

<a id="sym-1460796"></a>

## FMassEntityView::GetSparseFragmentDataPtr

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 91 · function

```
requires UE::Mass::CFragment<T> T * FMassEntityView::GetSparseFragmentDataPtr()
```

AST · строки 91–94

```
93 Возвращает GetSparseFragmentPtr(T::StaticStruct()).template GetPtr<T>()
```

<a id="sym-1460797"></a>

## FMassEntityView::GetConstSharedFragmentDataPtr

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 98 · function

```
const T * FMassEntityView::GetConstSharedFragmentDataPtr() const
```

AST · строки 98–104

```
100 Операция — static_assert(UE::Mass::CConstSharedFragment<T>, "Given struct doesn't represent a valid const shared fragment type. Make sure to inherit from FMassConstSharedFragment or one of its child-types.");
103 Возвращает static_cast<const T*>(GetConstSharedFragmentPtr(*T::StaticStruct()))
```

<a id="sym-1460798"></a>

## FMassEntityView::GetConstSharedFragmentData

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 108 · function

```
const T & FMassEntityView::GetConstSharedFragmentData() const
```

Границы Ctags · строки 108–114

```
110 Операция — static_assert(UE::Mass::CConstSharedFragment<T>, "Given struct doesn't represent a valid const shared fragment type. Make sure to inherit from FMassConstSharedFragment or one of its child-types.");
113 Возвращает *static_cast<const T*>(GetConstSharedFragmentPtrChecked(*T::StaticStruct()))
```

<a id="sym-1460799"></a>

## FMassEntityView::GetConstSharedFragmentDataStruct

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 116 · function

```
FConstStructView FMassEntityView::GetConstSharedFragmentDataStruct(const UScriptStruct * FragmentType) const
```

AST · строки 116–120

```
118 Вызывает check(UE::Mass::IsA<FMassConstSharedFragment>(FragmentType))
119 Возвращает FConstStructView(FragmentType, static_cast<const uint8*>(GetConstSharedFragmentPtr(*FragmentType)))
```

<a id="sym-1460800"></a>

## FMassEntityView::GetSharedFragmentData

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 124 · function

```
T & FMassEntityView::GetSharedFragmentData() const
```

Границы Ctags · строки 124–127

```
126 Возвращает *static_cast<T*>(GetSharedFragmentPtrChecked(*T::StaticStruct()))
```

<a id="sym-1460801"></a>

## FMassEntityView::GetSharedFragmentDataPtr

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 131 · function

```
T * FMassEntityView::GetSharedFragmentDataPtr() const
```

AST · строки 131–134

```
133 Возвращает static_cast<T*>(GetSharedFragmentPtr(*T::StaticStruct()))
```

<a id="sym-1460802"></a>

## FMassEntityView::GetSharedFragmentDataStruct

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 136 · function

```
FStructView FMassEntityView::GetSharedFragmentDataStruct(const UScriptStruct * FragmentType) const
```

AST · строки 136–140

```
138 Вызывает check(UE::Mass::IsA<FMassSharedFragment>(FragmentType))
139 Возвращает FStructView(FragmentType, static_cast<uint8*>(GetSharedFragmentPtr(*FragmentType)))
```

<a id="sym-1460803"></a>

## FMassEntityView::HasTag

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 143 · function

```
bool FMassEntityView::HasTag() const
```

AST · строки 143–146

```
145 Возвращает HasTag(*T::StaticStruct())
```

<a id="sym-1460804"></a>

## FMassEntityView::HasTag

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 148 · prototype

```
UE_API bool FMassEntityView::HasTag(TNotNull<const UScriptStruct * > TagType) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459088)

<a id="sym-1460805"></a>

## FMassEntityView::HasTag

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 149 · function

```
bool FMassEntityView::HasTag(const UScriptStruct & TagType) const
```

Возвращает результат HasTag с аргументами &TagType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает HasTag(&TagType)
```

<a id="sym-1460806"></a>

## FMassEntityView::HasFragment

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 154 · prototype

```
UE_API bool FMassEntityView::HasFragment(TNotNull<const UScriptStruct * > FragmentType) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459089)

<a id="sym-1460807"></a>

## FMassEntityView::HasFragment

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 156 · function

```
bool FMassEntityView::HasFragment() const
```

AST · строки 156–159

```
158 Возвращает HasFragment(T::StaticStruct())
```

<a id="sym-1460808"></a>

## FMassEntityView::HasElement

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 161 · prototype

```
UE_API bool FMassEntityView::HasElement(TNotNull<const UScriptStruct * > ElementType,const UE::Mass::EIncludeSparseElements IncludeSparseElements=UE::Mass::EIncludeSparseElements::Yes) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459090)

<a id="sym-1460809"></a>

## FMassEntityView::HasElement

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 163 · function

```
bool FMassEntityView::HasElement(const UE::Mass::EIncludeSparseElements IncludeSparseElements=UE::Mass::EIncludeSparseElements::Yes) const
```

AST · строки 163–166

```
165 Возвращает HasElement(T::StaticStruct(), IncludeSparseElements)
```

<a id="sym-1460810"></a>

## FMassEntityView::IsSet

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 168 · prototype

```
bool FMassEntityView::IsSet() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460821)

<a id="sym-1460811"></a>

## FMassEntityView::IsValid

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 169 · prototype

```
bool FMassEntityView::IsValid() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460822)

<a id="sym-1460812"></a>

## FMassEntityView::operator ==

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 170 · prototype

```
bool FMassEntityView::operator ==(const FMassEntityView & Other) const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460823)

<a id="sym-1460813"></a>

## FMassEntityView::GetFragmentPtr

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 173 · prototype

```
UE_API void * FMassEntityView::GetFragmentPtr(const UScriptStruct & FragmentType) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459080)

<a id="sym-1460814"></a>

## FMassEntityView::GetFragmentPtrChecked

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 174 · prototype

```
UE_API void * FMassEntityView::GetFragmentPtrChecked(const UScriptStruct & FragmentType) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459081)

<a id="sym-1460815"></a>

## FMassEntityView::GetConstSharedFragmentPtr

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 175 · prototype

```
UE_API const void * FMassEntityView::GetConstSharedFragmentPtr(const UScriptStruct & FragmentType) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459084)

<a id="sym-1460816"></a>

## FMassEntityView::GetConstSharedFragmentPtrChecked

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 176 · prototype

```
UE_API const void * FMassEntityView::GetConstSharedFragmentPtrChecked(const UScriptStruct & FragmentType) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459085)

<a id="sym-1460817"></a>

## FMassEntityView::GetSharedFragmentPtr

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 177 · prototype

```
UE_API void * FMassEntityView::GetSharedFragmentPtr(const UScriptStruct & FragmentType) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459086)

<a id="sym-1460818"></a>

## FMassEntityView::GetSharedFragmentPtrChecked

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 178 · prototype

```
UE_API void * FMassEntityView::GetSharedFragmentPtrChecked(const UScriptStruct & FragmentType) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459087)

<a id="sym-1460819"></a>

## FMassEntityView::GetSparseFragmentPtr

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 179 · prototype

```
UE_API FStructView FMassEntityView::GetSparseFragmentPtr(TNotNull<const UScriptStruct * > FragmentType)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 86](symbols-1461.md#sym-1460795) · [строка 93](symbols-1461.md#sym-1460796)

<a id="sym-1460820"></a>

## FMassEntityView::GetSparseFragmentPtr

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 180 · prototype

```
UE_API FConstStructView FMassEntityView::GetSparseFragmentPtr(TNotNull<const UScriptStruct * > FragmentType) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 86](symbols-1461.md#sym-1460795) · [строка 93](symbols-1461.md#sym-1460796)

<a id="sym-1460821"></a>

## FMassEntityView::IsSet

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 191 · function

```
bool FMassEntityView::IsSet() const
```

Возвращает результат EntityDataHandle.IsValid с аргументами Archetype. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает EntityDataHandle.IsValid(Archetype)
```

<a id="sym-1460822"></a>

## FMassEntityView::IsValid

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 196 · function

```
bool FMassEntityView::IsValid() const
```

Возвращает результат IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает IsSet()
```

<a id="sym-1460823"></a>

## FMassEntityView::operator ==

Source/Runtime/MassEntity/Public/MassEntityView.h, строка 201 · function

```
bool FMassEntityView::operator ==(const FMassEntityView & Other) const
```

AST · строки 201–204

```
203 Возвращает Archetype == Other.Archetype && EntityDataHandle == Other.EntityDataHandle
```

<a id="sym-1460824"></a>

## FMassExecutionContext::TFragmentView::TFragmentView

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 56 · function

```
FMassExecutionContext::TFragmentView::TFragmentView()
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-1460825"></a>

## FMassExecutionContext::TFragmentView::TFragmentView

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 59 · function

```
FMassExecutionContext::TFragmentView::TFragmentView(const FMassFragmentRequirementDescription & InRequirement)
```

AST · строки 59–62

```
60 Инициализирует — : Requirement(InRequirement)
61 Пустое тело функции.
```

<a id="sym-1460826"></a>

## FMassExecutionContext::TFragmentView::operator ==

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 64 · function

```
bool FMassExecutionContext::TFragmentView::operator ==(const UScriptStruct * FragmentType) const
```

Результат определяет оператор == для левого операнда Requirement.StructType и правого операнда FragmentType.

AST · строки 64–67

```
66 Возвращает Requirement.StructType == FragmentType
```

<a id="sym-1460827"></a>

## FMassExecutionContext::FQueryTransientRuntime::GetDummyInstance

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 133 · prototype

```
FQueryTransientRuntime & FMassExecutionContext::FQueryTransientRuntime::GetDummyInstance()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459122)

Комментарий исходника

```
Helper function to create an empty instance with a valid Query ptr
```

<a id="sym-1460828"></a>

## FMassExecutionContext::GetMutableRequirements

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 166 · function

```
TArrayView<FFragmentView> FMassExecutionContext::GetMutableRequirements()
```

AST · строки 166–169

```
168 Возвращает FragmentViews
```

<a id="sym-1460829"></a>

## FMassExecutionContext::GetMutableChunkRequirements

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 170 · function

```
TArrayView<FChunkFragmentView> FMassExecutionContext::GetMutableChunkRequirements()
```

AST · строки 170–173

```
172 Возвращает ChunkFragmentViews
```

<a id="sym-1460830"></a>

## FMassExecutionContext::GetMutableConstSharedRequirements

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 174 · function

```
TArrayView<FConstSharedFragmentView> FMassExecutionContext::GetMutableConstSharedRequirements()
```

AST · строки 174–177

```
176 Возвращает ConstSharedFragmentViews
```

<a id="sym-1460831"></a>

## FMassExecutionContext::GetMutableSharedRequirements

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 178 · function

```
TArrayView<FSharedFragmentView> FMassExecutionContext::GetMutableSharedRequirements()
```

AST · строки 178–181

```
180 Возвращает SharedFragmentViews
```

<a id="sym-1460832"></a>

## FMassExecutionContext::GetSubsystemRequirementBits

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 183 · function

```
void FMassExecutionContext::GetSubsystemRequirementBits(FMassExternalSubsystemBitSet & OutConstSubsystemsBitSet,FMassExternalSubsystemBitSet & OutMutableSubsystemsBitSet)
```

Передаёт управление SubsystemAccessPtr->GetSubsystemRequirementBits с аргументами OutConstSubsystemsBitSet, OutMutableSubsystemsBitSet. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает SubsystemAccessPtr->GetSubsystemRequirementBits(OutConstSubsystemsBitSet, OutMutableSubsystemsBitSet)
```

<a id="sym-1460833"></a>

## FMassExecutionContext::SetSubsystemRequirementBits

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 188 · function

```
void FMassExecutionContext::SetSubsystemRequirementBits(const FMassExternalSubsystemBitSet & InConstSubsystemsBitSet,const FMassExternalSubsystemBitSet & InMutableSubsystemsBitSet)
```

Передаёт управление SubsystemAccessPtr->SetSubsystemRequirementBits с аргументами InConstSubsystemsBitSet, InMutableSubsystemsBitSet. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает SubsystemAccessPtr->SetSubsystemRequirementBits(InConstSubsystemsBitSet, InMutableSubsystemsBitSet)
```

<a id="sym-1460834"></a>

## FMassExecutionContext::GetSparseElementInternal

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 193 · prototype

```
FStructView FMassExecutionContext::GetSparseElementInternal(TNotNull<const UScriptStruct * > ElementType,const FMassEntityHandle EntityHandle) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459118)

<a id="sym-1460835"></a>

## FMassExecutionContext::operator =

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 200 · prototype

```
FMassExecutionContext & FMassExecutionContext::operator =(const FMassExecutionContext & Other)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459094)

Комментарий исходника

```
Explicit assignment used by copy ctor and internal helpers. Intentionally does NOT copy
QueriesStack (callers manage it explicitly) or processing callbacks (set by FProcessorWorker
on the copy after construction).
```

<a id="sym-1460836"></a>

## FMassExecutionContext::FMassExecutionContext

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 203 · prototype

```
FMassExecutionContext::FMassExecutionContext(FMassEntityManager & InEntityManager,const float InDeltaTimeSeconds=0.f,const bool bInFlushDeferredCommands=true)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459091)

<a id="sym-1460837"></a>

## FMassExecutionContext::FMassExecutionContext

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 204 · prototype

```
FMassExecutionContext::FMassExecutionContext(FMassExecutionContext && Other)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459095)

<a id="sym-1460838"></a>

## FMassExecutionContext::FMassExecutionContext

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 205 · prototype

```
FMassExecutionContext::FMassExecutionContext(const FMassExecutionContext & Other)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459092)

<a id="sym-1460839"></a>

## FMassExecutionContext::FMassExecutionContext

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 206 · prototype

```
FMassExecutionContext::FMassExecutionContext(const FMassExecutionContext & Other,FMassEntityQuery & Query,const TSharedPtr<FMassCommandBuffer> & InCommandBuffer={})
```

[Разбор связанной реализации](symbols-1460.md#sym-1459093)

<a id="sym-1460840"></a>

## FMassExecutionContext::~FMassExecutionContext

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 207 · prototype

```
FMassExecutionContext::~FMassExecutionContext()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459096)

<a id="sym-1460841"></a>

## FMassExecutionContext::GetDummyInstance

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 210 · prototype

```
FMassExecutionContext & FMassExecutionContext::GetDummyInstance()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459116)

Комментарий исходника

```
For internal use only, should never be exported as part of API
```

<a id="sym-1460842"></a>

## FMassExecutionContext::GetEntityManagerChecked

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 212 · prototype

```
FMassEntityManager & FMassExecutionContext::GetEntityManagerChecked() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460986)

<a id="sym-1460843"></a>

## FMassExecutionContext::GetSharedEntityManager

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 213 · prototype

```
const TSharedRef<FMassEntityManager> & FMassExecutionContext::GetSharedEntityManager()
```

[Разбор связанной реализации](symbols-1461.md#sym-1460987)

<a id="sym-1460844"></a>

## FMassExecutionContext::DebugGetExecutionDesc

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 216 · function

```
const FString & FMassExecutionContext::DebugGetExecutionDesc() const
```

Границы Ctags · строки 216–219

```
218 Возвращает DebugExecutionDescription
```

<a id="sym-1460845"></a>

## FMassExecutionContext::DebugSetExecutionDesc

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 220 · function

```
void FMassExecutionContext::DebugSetExecutionDesc(const FString & Description)
```

Выполняет присваивание DebugExecutionDescription из Description. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 220–223

```
222 Записывает в DebugExecutionDescription значение Description
```

<a id="sym-1460846"></a>

## FMassExecutionContext::DebugSetExecutionDesc

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 224 · function

```
void FMassExecutionContext::DebugSetExecutionDesc(FString && Description)
```

AST · строки 224–227

```
226 Записывает в DebugExecutionDescription значение MoveTemp(Description)
```

<a id="sym-1460847"></a>

## FMassExecutionContext::DebugGetProcessor

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 229 · function

```
UMassProcessor * FMassExecutionContext::DebugGetProcessor() const
```

Возвращает результат DebugProcessor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает DebugProcessor.Get()
```

<a id="sym-1460848"></a>

## FMassExecutionContext::DebugSetProcessor

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 233 · function

```
void FMassExecutionContext::DebugSetProcessor(UMassProcessor * Processor)
```

Выполняет присваивание DebugProcessor из Processor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 233–236

```
235 Записывает в DebugProcessor значение Processor
```

<a id="sym-1460849"></a>

## FMassExecutionContext::PushQuery

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 239 · prototype

```
void FMassExecutionContext::PushQuery(FMassEntityQuery & InQuery)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459108)

<a id="sym-1460850"></a>

## FMassExecutionContext::PopQuery

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 240 · prototype

```
void FMassExecutionContext::PopQuery(const FMassEntityQuery & InQuery)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459110)

<a id="sym-1460851"></a>

## FMassExecutionContext::GetCurrentQuery

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 241 · prototype

```
const FMassEntityQuery & FMassExecutionContext::GetCurrentQuery() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460995)

<a id="sym-1460852"></a>

## FMassExecutionContext::IsCurrentQuery

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 242 · prototype

```
bool FMassExecutionContext::IsCurrentQuery(const FMassEntityQuery & Query) const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460996)

<a id="sym-1460853"></a>

## FMassExecutionContext::ApplyFragmentRequirements

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 243 · prototype

```
void FMassExecutionContext::ApplyFragmentRequirements(const FMassEntityQuery & RequestingQuery)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460997)

<a id="sym-1460854"></a>

## FMassExecutionContext::ClearFragmentViews

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 244 · prototype

```
void FMassExecutionContext::ClearFragmentViews(const FMassEntityQuery & RequestingQuery)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460998)

<a id="sym-1460855"></a>

## FMassExecutionContext::ExecuteSparseElementsFilter

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 250 · prototype

```
bool FMassExecutionContext::ExecuteSparseElementsFilter(const FSparseEntityIterator & EntityIt) const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460999)

Комментарий исходника

```
@return whether the entity indicated via FSparseEntityIterator meets the sparse element requirements.
	Will always return true if there are no sparse requirements
```

<a id="sym-1460856"></a>

## FMassExecutionContext::FEntityIterator::operator *

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 258 · function

```
int32 FMassExecutionContext::FEntityIterator::operator *() const
```

AST · строки 258–261

```
260 Возвращает EntityIndex
```

<a id="sym-1460857"></a>

## FMassExecutionContext::FEntityIterator::operator !=

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 263 · function

```
bool FMassExecutionContext::FEntityIterator::operator !=(const int & Other) const
```

Результат определяет оператор != для левого операнда EntityIndex и правого операнда Other.

AST · строки 263–266

```
265 Возвращает EntityIndex != Other
```

<a id="sym-1460858"></a>

## FMassExecutionContext::FEntityIterator::operator int32

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 268 · function

```
FMassExecutionContext::FEntityIterator::operator int32() const
```

Границы Ctags · строки 268–271

```
270 Возвращает EntityIndex
```

<a id="sym-1460859"></a>

## FMassExecutionContext::FEntityIterator::operator bool

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 273 · function

```
FMassExecutionContext::FEntityIterator::operator bool() const
```

Границы Ctags · строки 273–276

```
275 Возвращает SerialNumber && EntityIndex < NumEntities
```

<a id="sym-1460860"></a>

## FMassExecutionContext::FEntityIterator::operator <

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 278 · function

```
bool FMassExecutionContext::FEntityIterator::operator <(const int32 Other) const
```

AST · строки 278–281

```
280 Возвращает SerialNumber && EntityIndex != INDEX_NONE && EntityIndex < Other
```

<a id="sym-1460861"></a>

## FMassExecutionContext::FEntityIterator::operator ++

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 283 · function

```
FEntityIterator & FMassExecutionContext::FEntityIterator::operator ++()
```

Границы Ctags · строки 283–294

```
285 Операция — ++EntityIndex
286 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
287   Если (UNLIKELY(QueryRuntime.bCheckProcessorBreaks || QueryRuntime.BreakFragmentsCount != 0) && EntityIndex < NumEntities)
290     Вызывает TestBreakpoints()
293 Возвращает *this
```

<a id="sym-1460862"></a>

## FMassExecutionContext::FEntityIterator::operator ++

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 296 · function

```
void FMassExecutionContext::FEntityIterator::operator ++(int)
```

AST · строки 296–299

```
298 Операция — ++(*this)
```

<a id="sym-1460863"></a>

## FMassExecutionContext::FEntityIterator::begin

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 301 · function

```
FEntityIterator && FMassExecutionContext::FEntityIterator::begin()
```

Возвращает результат MoveTemp с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 301–304

```
303 Возвращает MoveTemp(*this)
```

<a id="sym-1460864"></a>

## FMassExecutionContext::FEntityIterator::end

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 306 · function

```
FEntityIterator FMassExecutionContext::FEntityIterator::end() const
```

AST · строки 306–311

```
308 Объявляет — FEntityIterator End;
309 Записывает в End.EntityIndex значение NumEntities
310 Возвращает End
```

<a id="sym-1460865"></a>

## FMassExecutionContext::FEntityIterator::FEntityIterator

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 313 · prototype

```
FMassExecutionContext::FEntityIterator::FEntityIterator()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459123)

<a id="sym-1460866"></a>

## FMassExecutionContext::FEntityIterator::FEntityIterator

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 314 · prototype

```
FMassExecutionContext::FEntityIterator::FEntityIterator(FEntityIterator &&)
```

Явное объявление · строки 314–314

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1460867"></a>

## FMassExecutionContext::FEntityIterator::operator =

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 316 · prototype

```
FEntityIterator & FMassExecutionContext::FEntityIterator::operator =(const FEntityIterator &)
```

Явное объявление · строки 316–316

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1460868"></a>

## FMassExecutionContext::FEntityIterator::operator =

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 317 · prototype

```
FEntityIterator & FMassExecutionContext::FEntityIterator::operator =(FEntityIterator &&)
```

Явное объявление · строки 317–317

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1460869"></a>

## FMassExecutionContext::FEntityIterator::FEntityIterator

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 322 · prototype

```
FMassExecutionContext::FEntityIterator::FEntityIterator(const FEntityIterator &)
```

Явное объявление · строки 322–322

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1460870"></a>

## FMassExecutionContext::FEntityIterator::GetEntityHandle

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 324 · function

```
FMassEntityHandle FMassExecutionContext::FEntityIterator::GetEntityHandle() const
```

AST · строки 324–327

```
326 Возвращает bool(*this) ? ExecutionContext.GetEntities()[EntityIndex] : FMassEntityHandle()
```

<a id="sym-1460871"></a>

## FMassExecutionContext::FEntityIterator::FEntityIterator

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 331 · prototype

```
FMassExecutionContext::FEntityIterator::FEntityIterator(FMassExecutionContext & InExecutionContext)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459124)

<a id="sym-1460872"></a>

## FMassExecutionContext::FEntityIterator::FEntityIterator

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 332 · prototype

```
FMassExecutionContext::FEntityIterator::FEntityIterator(FMassExecutionContext & InExecutionContext,FQueryTransientRuntime & InQueryRuntime)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459125)

<a id="sym-1460873"></a>

## FMassExecutionContext::FEntityIterator::TestBreakpoints

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 335 · prototype

```
void FMassExecutionContext::FEntityIterator::TestBreakpoints()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 290](symbols-1461.md#sym-1460861)

<a id="sym-1460874"></a>

## FMassExecutionContext::CreateEntityIterator

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 349 · prototype

```
FEntityIterator FMassExecutionContext::CreateEntityIterator()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459111)

Комментарий исходника

```
Creates an Entity Iterator for the current chunk.
Supports range-based for loop and can be used directly as an entity index for the current chunk.
```

<a id="sym-1460875"></a>

## FMassExecutionContext::FSparseEntityIterator::FSparseEntityIterator

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 359 · prototype

```
FMassExecutionContext::FSparseEntityIterator::FSparseEntityIterator()
```

Явное объявление · строки 359–359

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1460876"></a>

## FMassExecutionContext::FSparseEntityIterator::FSparseEntityIterator

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 361 · function

```
FMassExecutionContext::FSparseEntityIterator::FSparseEntityIterator(FEntityIterator && Source)
```

AST · строки 361–368

```
362 Инициализирует — : FEntityIterator(MoveTemp(Source))
364 Если (EntityIndex < NumEntities && ExecutionContext.ExecuteSparseElementsFilter(*this) == false)
366   Операция — ++(*this)
```

<a id="sym-1460877"></a>

## FMassExecutionContext::FSparseEntityIterator::operator ++

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 370 · function

```
FSparseEntityIterator & FMassExecutionContext::FSparseEntityIterator::operator ++()
```

Границы Ctags · строки 370–385

```
372 Тело цикла — do
374   Операция — ++EntityIndex
372 Условие продолжения — (EntityIndex < NumEntities && ExecutionContext.ExecuteSparseElementsFilter(*this) == false)
377 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
378   Если (UNLIKELY(QueryRuntime.bCheckProcessorBreaks || QueryRuntime.BreakFragmentsCount != 0) && EntityIndex < NumEntities)
381     Вызывает TestBreakpoints()
384 Возвращает *this
```

<a id="sym-1460878"></a>

## FMassExecutionContext::FSparseEntityIterator::operator ++

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 387 · function

```
void FMassExecutionContext::FSparseEntityIterator::operator ++(int)
```

AST · строки 387–390

```
389 Операция — ++(*this)
```

<a id="sym-1460879"></a>

## FMassExecutionContext::FSparseEntityIterator::begin

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 392 · function

```
FSparseEntityIterator && FMassExecutionContext::FSparseEntityIterator::begin()
```

Возвращает результат MoveTemp с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 392–395

```
394 Возвращает MoveTemp(*this)
```

<a id="sym-1460880"></a>

## FMassExecutionContext::FSparseEntityIterator::end

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 397 · function

```
FSparseEntityIterator FMassExecutionContext::FSparseEntityIterator::end() const
```

AST · строки 397–402

```
399 Объявляет — FSparseEntityIterator End;
400 Записывает в End.EntityIndex значение NumEntities
401 Возвращает End
```

<a id="sym-1460881"></a>

## FMassExecutionContext::CreateSparseEntityIterator

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 409 · prototype

```
FSparseEntityIterator FMassExecutionContext::CreateSparseEntityIterator()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459112)

Комментарий исходника

```
Creates an entity iterator for the current chunk that's configured to skip entities that are not matching
the current query's sparse element requirements.
```

<a id="sym-1460882"></a>

## FMassExecutionContext::SetFlushDeferredCommands

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 414 · prototype

```
void FMassExecutionContext::SetFlushDeferredCommands(const bool bNewFlushDeferredCommands)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460988)

Комментарий исходника

```
Sets bFlushDeferredCommands. Note that setting to True while the system is being executed doesn't result in
 immediate commands flushing
```

<a id="sym-1460883"></a>

## FMassExecutionContext::SetDeferredCommandBuffer

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 415 · prototype

```
void FMassExecutionContext::SetDeferredCommandBuffer(const TSharedPtr<FMassCommandBuffer> & InDeferredCommandBuffer)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460989)

<a id="sym-1460884"></a>

## FMassExecutionContext::SetEntityCollection

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 416 · prototype

```
void FMassExecutionContext::SetEntityCollection(const FMassArchetypeEntityCollection & InEntityCollection)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459101)

<a id="sym-1460885"></a>

## FMassExecutionContext::SetEntityCollection

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 417 · prototype

```
void FMassExecutionContext::SetEntityCollection(FMassArchetypeEntityCollection && InEntityCollection)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459102)

<a id="sym-1460886"></a>

## FMassExecutionContext::ClearEntityCollection

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 418 · prototype

```
void FMassExecutionContext::ClearEntityCollection()
```

[Разбор связанной реализации](symbols-1461.md#sym-1460990)

<a id="sym-1460887"></a>

## FMassExecutionContext::SetAuxData

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 419 · prototype

```
void FMassExecutionContext::SetAuxData(const FInstancedStruct & InAuxData)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460991)

<a id="sym-1460888"></a>

## FMassExecutionContext::SetExecutionType

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 421 · prototype

```
void FMassExecutionContext::SetExecutionType(EMassExecutionContextType InExecutionType)
```

[Разбор связанной реализации](symbols-1461.md#sym-1460993)

<a id="sym-1460889"></a>

## FMassExecutionContext::GetExecutionType

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 422 · prototype

```
EMassExecutionContextType FMassExecutionContext::GetExecutionType() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460994)

<a id="sym-1460890"></a>

## FMassExecutionContext::BindLinkedEntity

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 425 · prototype

```
void FMassExecutionContext::BindLinkedEntity(const FMassEntityLinkFragment & EntityLinkFragment)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459106)

Комментарий исходника

```
Binds a linked entity with a specific link type, use this if you already have the link fragment you wish to bind
```

<a id="sym-1460891"></a>

## FMassExecutionContext::BindLinkedEntity

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 427 · prototype

```
void FMassExecutionContext::BindLinkedEntity()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459105)

Комментарий исходника

```
Binds a linked entity with the link type specified in the current query
```

<a id="sym-1460892"></a>

## FMassExecutionContext::GetDeltaTimeSeconds

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 429 · prototype

```
float FMassExecutionContext::GetDeltaTimeSeconds() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1460992)

<a id="sym-1460893"></a>

## FMassExecutionContext::GetWorld

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 431 · prototype

```
UWorld * FMassExecutionContext::GetWorld() const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459104)

<a id="sym-1460894"></a>

## FMassExecutionContext::GetSharedDeferredCommandBuffer

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 433 · function

```
TSharedPtr<FMassCommandBuffer> FMassExecutionContext::GetSharedDeferredCommandBuffer() const
```

AST · строки 433–436

```
435 Возвращает DeferredCommandBuffer
```

<a id="sym-1460895"></a>

## FMassExecutionContext::Defer

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 437 · function

```
FMassCommandBuffer & FMassExecutionContext::Defer() const
```

Границы Ctags · строки 437–441

```
439 Вызывает checkSlow(DeferredCommandBuffer.IsValid())
440 Возвращает *DeferredCommandBuffer.Get()
```

<a id="sym-1460896"></a>

## FMassExecutionContext::GetEntities

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 443 · function

```
TConstArrayView<FMassEntityHandle> FMassExecutionContext::GetEntities() const
```

AST · строки 443–446

```
445 Возвращает EntityListView
```

<a id="sym-1460897"></a>

## FMassExecutionContext::GetNumEntities

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 447 · function

```
int32 FMassExecutionContext::GetNumEntities() const
```

Возвращает результат EntityListView.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–450

```
449 Возвращает EntityListView.Num()
```

<a id="sym-1460898"></a>

## FMassExecutionContext::GetEntity

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 452 · function

```
FMassEntityHandle FMassExecutionContext::GetEntity(const int32 Index) const
```

Возвращает результат индексирования EntityListView значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа EntityListView.

AST · строки 452–455

```
454 Возвращает EntityListView[Index]
```

<a id="sym-1460899"></a>

## FMassExecutionContext::ForEachEntityInChunk

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 457 · function

```
void FMassExecutionContext::ForEachEntityInChunk(const FMassEntityExecuteFunction & EntityExecuteFunction)
```

AST · строки 457–463

```
459 Цикл — for (FEntityIterator EntityIterator = CreateEntityIterator(); EntityIterator; ++EntityIterator)
461   Вызывает EntityExecuteFunction(*this, EntityIterator)
```

<a id="sym-1460900"></a>

## FMassExecutionContext::DoesArchetypeHaveElement

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 465 · function

```
bool FMassExecutionContext::DoesArchetypeHaveElement(TNotNull<const UScriptStruct * > ElementType) const
```

Возвращает результат CurrentArchetypeCompositionBitSet.Contains с аргументами ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–468

```
467 Возвращает CurrentArchetypeCompositionBitSet.Contains(ElementType)
```

<a id="sym-1460901"></a>

## FMassExecutionContext::DoesArchetypeHaveElement

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 471 · function

```
bool FMassExecutionContext::DoesArchetypeHaveElement(const UScriptStruct & ElementType) const
```

Возвращает результат DoesArchetypeHaveElement с аргументами &ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–474

```
473 Возвращает DoesArchetypeHaveElement(&ElementType)
```

<a id="sym-1460902"></a>

## FMassExecutionContext::DoesArchetypeHaveElement

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 477 · function

```
bool FMassExecutionContext::DoesArchetypeHaveElement() const
```

AST · строки 477–480

```
479 Возвращает CurrentArchetypeCompositionBitSet.Contains<T>()
```

<a id="sym-1460903"></a>

## FMassExecutionContext::DoesArchetypeHaveFragment

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 482 · function

```
bool FMassExecutionContext::DoesArchetypeHaveFragment(TNotNull<const UScriptStruct * > FragmentType) const
```

Возвращает результат CurrentArchetypeCompositionBitSet.Contains с аргументами FragmentType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает CurrentArchetypeCompositionBitSet.Contains(FragmentType)
```

<a id="sym-1460904"></a>

## FMassExecutionContext::DoesArchetypeHaveFragment

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 488 · function

```
bool FMassExecutionContext::DoesArchetypeHaveFragment(const UScriptStruct & ElementType) const
```

Возвращает результат DoesArchetypeHaveFragment с аргументами &ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 488–491

```
490 Возвращает DoesArchetypeHaveFragment(&ElementType)
```

<a id="sym-1460905"></a>

## FMassExecutionContext::DoesArchetypeHaveFragment

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 494 · function

```
bool FMassExecutionContext::DoesArchetypeHaveFragment() const
```

AST · строки 494–497

```
496 Возвращает CurrentArchetypeCompositionBitSet.Contains<T>()
```

<a id="sym-1460906"></a>

## FMassExecutionContext::DoesArchetypeHaveTag

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 499 · function

```
bool FMassExecutionContext::DoesArchetypeHaveTag(TNotNull<const UScriptStruct * > TagType) const
```

Возвращает результат CurrentArchetypeCompositionBitSet.Contains с аргументами TagType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–502

```
501 Возвращает CurrentArchetypeCompositionBitSet.Contains(TagType)
```

<a id="sym-1460907"></a>

## FMassExecutionContext::DoesArchetypeHaveTag

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 505 · function

```
bool FMassExecutionContext::DoesArchetypeHaveTag(const UScriptStruct & ElementType) const
```

Возвращает результат DoesArchetypeHaveTag с аргументами &ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 505–508

```
507 Возвращает DoesArchetypeHaveTag(&ElementType)
```

<a id="sym-1460908"></a>

## FMassExecutionContext::DoesArchetypeHaveTag

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 511 · function

```
bool FMassExecutionContext::DoesArchetypeHaveTag() const
```

AST · строки 511–514

```
513 Возвращает CurrentArchetypeCompositionBitSet.Contains<T>()
```

<a id="sym-1460909"></a>

## FMassExecutionContext::DebugGetArchetypeColor

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 517 · function

```
FColor FMassExecutionContext::DebugGetArchetypeColor() const
```

AST · строки 517–520

```
519 Возвращает DebugColor
```

<a id="sym-1460910"></a>

## FMassExecutionContext::SetCurrentChunk

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 528 · prototype

```
bool FMassExecutionContext::SetCurrentChunk(int32 ChunkIndex,const FMassArchetypeChunk & Chunk)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459117)

Комментарий исходника

```
@return whether the given chunk is fine to be processed, i.e. `false` indicates the chunk should be skipped
```

<a id="sym-1460911"></a>

## FMassExecutionContext::GetChunkSerialModificationNumber

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 530 · prototype

```
int32 FMassExecutionContext::GetChunkSerialModificationNumber() const
```

[Разбор связанной реализации](symbols-1461.md#sym-1461000)

<a id="sym-1460912"></a>

## FMassExecutionContext::GetMutableChunkFragmentPtr

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 533 · function

```
T * FMassExecutionContext::GetMutableChunkFragmentPtr()
```

AST · строки 533–541

```
535 Операция — static_assert(UE::Mass::CChunkFragment<T>, "Given struct doesn't represent a valid chunk fragment type. Make sure to inherit from FMassChunkFragment or one of its child-types.");
537 Объявляет — const UScriptStruct* Type = T::StaticStruct();
538 Объявляет — FChunkFragmentView* FoundChunkFragmentData = ChunkFragmentViews.FindByPredicate([Type](const FChunkFragmentView& Element) { return Element.Requirement.StructType == Type; } );
539 Вызывает MASS_CHECK_IF_READWRITE(FoundChunkFragmentData)
540 Возвращает FoundChunkFragmentData ? FoundChunkFragmentData->FragmentView.GetPtr<T>() : static_cast<T*>(nullptr)
```

<a id="sym-1460913"></a>

## FMassExecutionContext::GetMutableChunkFragmentPtr::__anonb64b78490102

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 538 · function

```
FMassExecutionContext::GetMutableChunkFragmentPtr::__anonb64b78490102(const FChunkFragmentView& Element)
```

Лямбда AST · строки 538–538

```
538 Захват лямбды — [Type]
538 Возвращает Element.Requirement.StructType == Type
```

<a id="sym-1460914"></a>

## FMassExecutionContext::GetMutableChunkFragment

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 544 · function

```
T & FMassExecutionContext::GetMutableChunkFragment()
```

Границы Ctags · строки 544–549

```
546 Объявляет — T* ChunkFragment = GetMutableChunkFragmentPtr<T>();
547 Вызывает MASS_CHECK_IF_VALID(ChunkFragment, T::StaticStruct())
548 Возвращает *ChunkFragment
```

<a id="sym-1460915"></a>

## FMassExecutionContext::GetChunkFragmentPtr

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 552 · function

```
const T * FMassExecutionContext::GetChunkFragmentPtr() const
```

AST · строки 552–559

```
554 Операция — static_assert(UE::Mass::CChunkFragment<T>, "Given struct doesn't represent a valid chunk fragment type. Make sure to inherit from FMassChunkFragment or one of its child-types.");
556 Объявляет — const UScriptStruct* Type = T::StaticStruct();
557 Объявляет — const FChunkFragmentView* FoundChunkFragmentData = ChunkFragmentViews.FindByPredicate([Type](const FChunkFragmentView& Element) { return Element.Requirement.StructType == Type; } );
558 Возвращает FoundChunkFragmentData ? FoundChunkFragmentData->FragmentView.GetPtr<T>() : static_cast<const T*>(nullptr)
```

<a id="sym-1460916"></a>

## FMassExecutionContext::GetChunkFragmentPtr::__anonb64b78490202

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 557 · function

```
FMassExecutionContext::GetChunkFragmentPtr::__anonb64b78490202(const FChunkFragmentView& Element)
```

Лямбда AST · строки 557–557

```
557 Захват лямбды — [Type]
557 Возвращает Element.Requirement.StructType == Type
```

<a id="sym-1460917"></a>

## FMassExecutionContext::GetChunkFragment

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 562 · function

```
const T & FMassExecutionContext::GetChunkFragment() const
```

Границы Ctags · строки 562–567

```
564 Объявляет — const T* ChunkFragment = GetChunkFragmentPtr<T>();
565 Вызывает MASS_CHECK_IF_VALID(ChunkFragment, T::StaticStruct())
566 Возвращает *ChunkFragment
```

<a id="sym-1460918"></a>

## FMassExecutionContext::GetConstSharedFragmentPtr

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 570 · function

```
const void * FMassExecutionContext::GetConstSharedFragmentPtr(const UScriptStruct & SharedFragmentType) const
```

AST · строки 570–574

```
572 Объявляет — const FConstSharedFragmentView* FoundSharedFragmentData = ConstSharedFragmentViews.FindByPredicate([&SharedFragmentType](const FConstSharedFragmentView& Element) { return Element.Requirement.StructType == &SharedFragmentType; });
573 Возвращает FoundSharedFragmentData ? FoundSharedFragmentData->FragmentView.GetMemory() : nullptr
```

<a id="sym-1460919"></a>

## FMassExecutionContext::GetConstSharedFragmentPtr::__anonb64b78490302

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 572 · function

```
FMassExecutionContext::GetConstSharedFragmentPtr::__anonb64b78490302(const FConstSharedFragmentView& Element)
```

Лямбда AST · строки 572–572

```
572 Захват лямбды — [&SharedFragmentType]
572 Возвращает Element.Requirement.StructType == &SharedFragmentType
```

<a id="sym-1460920"></a>

## FMassExecutionContext::GetConstSharedFragmentPtr

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 577 · function

```
const T * FMassExecutionContext::GetConstSharedFragmentPtr() const
```

AST · строки 577–583

```
579 Операция — static_assert(UE::Mass::CConstSharedFragment<T>, "Given struct doesn't represent a valid const shared fragment type. Make sure to inherit from FMassConstSharedFragment or one of its child-types.");
581 Объявляет — const FConstSharedFragmentView* FoundSharedFragmentData = ConstSharedFragmentViews.FindByPredicate([](const FConstSharedFragmentView& Element) { return Element.Requirement.StructType == T::StaticStruct(); });
582 Возвращает FoundSharedFragmentData ? FoundSharedFragmentData->FragmentView.GetPtr<const T>() : static_cast<const T*>(nullptr)
```

<a id="sym-1460921"></a>

## FMassExecutionContext::GetConstSharedFragmentPtr::__anonb64b78490402

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 581 · function

```
FMassExecutionContext::GetConstSharedFragmentPtr::__anonb64b78490402(const FConstSharedFragmentView& Element)
```

Лямбда AST · строки 581–581

```
581 Захват лямбды — []
581 Возвращает Element.Requirement.StructType == T::StaticStruct()
```

<a id="sym-1460922"></a>

## FMassExecutionContext::GetConstSharedFragment

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 586 · function

```
const T & FMassExecutionContext::GetConstSharedFragment() const
```

Границы Ctags · строки 586–591

```
588 Объявляет — const T* SharedFragment = GetConstSharedFragmentPtr<const T>();
589 Вызывает MASS_CHECK_IF_VALID(SharedFragment, T::StaticStruct())
590 Возвращает *SharedFragment
```

<a id="sym-1460923"></a>

## FMassExecutionContext::GetMutableSharedFragmentPtr

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 594 · function

```
T * FMassExecutionContext::GetMutableSharedFragmentPtr()
```

AST · строки 594–601

```
596 Операция — static_assert(UE::Mass::CSharedFragment<T>, "Given struct doesn't represent a valid shared fragment type. Make sure to inherit from FMassSharedFragment or one of its child-types.");
598 Объявляет — FSharedFragmentView* FoundSharedFragmentData = SharedFragmentViews.FindByPredicate([](const FSharedFragmentView& Element) { return Element.Requirement.StructType == T::StaticStruct(); });
599 Вызывает MASS_CHECK_IF_READWRITE(FoundSharedFragmentData)
600 Возвращает FoundSharedFragmentData ? FoundSharedFragmentData->FragmentView.GetPtr<T>() : static_cast<T*>(nullptr)
```

<a id="sym-1460924"></a>

## FMassExecutionContext::GetMutableSharedFragmentPtr::__anonb64b78490502

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 598 · function

```
FMassExecutionContext::GetMutableSharedFragmentPtr::__anonb64b78490502(const FSharedFragmentView& Element)
```

Лямбда AST · строки 598–598

```
598 Захват лямбды — []
598 Возвращает Element.Requirement.StructType == T::StaticStruct()
```

<a id="sym-1460925"></a>

## FMassExecutionContext::GetSharedFragmentPtr

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 604 · function

```
const T * FMassExecutionContext::GetSharedFragmentPtr() const
```

AST · строки 604–610

```
606 Операция — static_assert(UE::Mass::CSharedFragment<T>, "Given struct doesn't represent a valid shared fragment type. Make sure to inherit from FMassSharedFragment or one of its child-types.");
608 Объявляет — const FSharedFragmentView* FoundSharedFragmentData = SharedFragmentViews.FindByPredicate([](const FSharedFragmentView& Element) { return Element.Requirement.StructType == T::StaticStruct(); });
609 Возвращает FoundSharedFragmentData ? FoundSharedFragmentData->FragmentView.GetPtr<T>() : static_cast<const T*>(nullptr)
```

<a id="sym-1460926"></a>

## FMassExecutionContext::GetSharedFragmentPtr::__anonb64b78490602

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 608 · function

```
FMassExecutionContext::GetSharedFragmentPtr::__anonb64b78490602(const FSharedFragmentView& Element)
```

Лямбда AST · строки 608–608

```
608 Захват лямбды — []
608 Возвращает Element.Requirement.StructType == T::StaticStruct()
```

<a id="sym-1460927"></a>

## FMassExecutionContext::GetMutableSharedFragment

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 613 · function

```
T & FMassExecutionContext::GetMutableSharedFragment()
```

Границы Ctags · строки 613–618

```
615 Объявляет — T* SharedFragment = GetMutableSharedFragmentPtr<T>();
616 Вызывает MASS_CHECK_IF_VALID(SharedFragment, T::StaticStruct())
617 Возвращает *SharedFragment
```

<a id="sym-1460928"></a>

## FMassExecutionContext::GetSharedFragment

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 621 · function

```
const T & FMassExecutionContext::GetSharedFragment() const
```

Границы Ctags · строки 621–626

```
623 Объявляет — const T* SharedFragment = GetSharedFragmentPtr<T>();
624 Вызывает MASS_CHECK_IF_VALID(SharedFragment, T::StaticStruct())
625 Возвращает *SharedFragment
```

<a id="sym-1460929"></a>

## FMassExecutionContext::GetMutableFragmentView

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 630 · function

```
TArrayView<TFragment> FMassExecutionContext::GetMutableFragmentView()
```

AST · строки 630–637

```
632 Объявляет — const UScriptStruct* FragmentType = TFragment::StaticStruct();
633 Объявляет — const FFragmentView* View = FragmentViews.FindByPredicate([FragmentType](const FFragmentView& Element) { return Element.Requirement.StructType == FragmentType; });
634 Вызывает MASS_CHECK_IF_VALID(View, FragmentType)
635 Вызывает MASS_CHECK_IF_READWRITE(View)
636 Возвращает MakeArrayView<TFragment>(static_cast<TFragment*>(View->FragmentView.GetData()), View->FragmentView.Num())
```

<a id="sym-1460930"></a>

## FMassExecutionContext::GetMutableFragmentView::__anonb64b78490702

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 633 · function

```
FMassExecutionContext::GetMutableFragmentView::__anonb64b78490702(const FFragmentView& Element)
```

Лямбда AST · строки 633–633

```
633 Захват лямбды — [FragmentType]
633 Возвращает Element.Requirement.StructType == FragmentType
```

<a id="sym-1460931"></a>

## FMassExecutionContext::GetFragmentView

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 640 · function

```
TConstArrayView<TFragment> FMassExecutionContext::GetFragmentView() const
```

AST · строки 640–646

```
642 Объявляет — const UScriptStruct* FragmentType = TFragment::StaticStruct();
643 Объявляет — const FFragmentView* View = FragmentViews.FindByPredicate([FragmentType](const FFragmentView& Element) { return Element.Requirement.StructType == FragmentType; });
644 Вызывает MASS_CHECK_IF_VALID(View, TFragment::StaticStruct())
645 Возвращает TConstArrayView<TFragment>(static_cast<const TFragment*>(View->FragmentView.GetData()), View->FragmentView.Num())
```

<a id="sym-1460932"></a>

## FMassExecutionContext::GetFragmentView::__anonb64b78490802

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 643 · function

```
FMassExecutionContext::GetFragmentView::__anonb64b78490802(const FFragmentView& Element)
```

Лямбда AST · строки 643–643

```
643 Захват лямбды — [FragmentType]
643 Возвращает Element.Requirement.StructType == FragmentType
```

<a id="sym-1460933"></a>

## FMassExecutionContext::GetFragmentView

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 648 · function

```
TConstArrayView<FMassFragment> FMassExecutionContext::GetFragmentView(const UScriptStruct * FragmentType) const
```

AST · строки 648–653

```
650 Объявляет — const FFragmentView* View = FragmentViews.FindByPredicate([FragmentType](const FFragmentView& Element) { return Element.Requirement.StructType == FragmentType; });
651 Вызывает MASS_CHECK_IF_VALID(View, FragmentType)
652 Возвращает TConstArrayView<FMassFragment>(static_cast<const FMassFragment*>(View->FragmentView.GetData()), View->FragmentView.Num())
```

<a id="sym-1460934"></a>

## FMassExecutionContext::GetFragmentView::__anonb64b78490902

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 650 · function

```
FMassExecutionContext::GetFragmentView::__anonb64b78490902(const FFragmentView& Element)
```

Лямбда AST · строки 650–650

```
650 Захват лямбды — [FragmentType]
650 Возвращает Element.Requirement.StructType == FragmentType
```

<a id="sym-1460935"></a>

## FMassExecutionContext::GetMutableFragmentView

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 655 · function

```
TArrayView<FMassFragment> FMassExecutionContext::GetMutableFragmentView(const UScriptStruct * FragmentType)
```

AST · строки 655–661

```
657 Объявляет — const FFragmentView* View = FragmentViews.FindByPredicate([FragmentType](const FFragmentView& Element) { return Element.Requirement.StructType == FragmentType; });
658 Вызывает MASS_CHECK_IF_VALID(View, FragmentType)
659 Вызывает MASS_CHECK_IF_READWRITE(View)
660 Возвращает View->FragmentView
```

<a id="sym-1460936"></a>

## FMassExecutionContext::GetMutableFragmentView::__anonb64b78490a02

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 657 · function

```
FMassExecutionContext::GetMutableFragmentView::__anonb64b78490a02(const FFragmentView& Element)
```

Лямбда AST · строки 657–657

```
657 Захват лямбды — [FragmentType]
657 Возвращает Element.Requirement.StructType == FragmentType
```

<a id="sym-1460937"></a>

## FMassExecutionContext::GetFragmentView

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 664 · function

```
TConstArrayView<TFragmentBase> FMassExecutionContext::GetFragmentView(TNotNull<const UScriptStruct * > FragmentType) const
```

AST · строки 664–669

```
666 Вызывает check(FragmentType->IsChildOf(TFragmentBase::StaticStruct()))
667 Объявляет — TConstArrayView<FMassFragment> View = GetFragmentView(FragmentType);
668 Возвращает TConstArrayView<TFragmentBase>(reinterpret_cast<const TFragmentBase*>(View.GetData()), View.Num())
```

<a id="sym-1460938"></a>

## FMassExecutionContext::GetMutableFragmentView

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 672 · function

```
TArrayView<TFragmentBase> FMassExecutionContext::GetMutableFragmentView(TNotNull<const UScriptStruct * > FragmentType)
```

AST · строки 672–677

```
674 Вызывает check(FragmentType->IsChildOf(TFragmentBase::StaticStruct()))
675 Объявляет — TArrayView<FMassFragment> View = GetMutableFragmentView(FragmentType);
676 Возвращает TArrayView<TFragmentBase>(reinterpret_cast<TFragmentBase*>(View.GetData()), View.Num())
```

<a id="sym-1460939"></a>

## FMassExecutionContext::GetLinkedEntityFragmentPtr

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 680 · function

```
T * FMassExecutionContext::GetLinkedEntityFragmentPtr()
```

AST · строки 680–688

```
682 Вызывает checkf(QueriesStack.Num(), TEXT("There must be an active query to access fragments on the linked entity"))
683 Вызывает checkf(LinkedEntityView.IsValid(), TEXT("No entity has been linked. Add a FMassEntityLinkFragment to entities in this query to access fragments on a linked entity that isn't in this query."))
684 Вызывает checkfSlow(QueriesStack.Last().Query->HasMutableIndirectEntityRequirement<T>() , TEXT("Attempting to access a fragment from a linked entity without first adding the LinkedEntityFragment requirement to the query"))
687 Возвращает LinkedEntityView.GetFragmentDataPtr<T>()
```

<a id="sym-1460940"></a>

## FMassExecutionContext::GetLinkedEntityConstFragmentPtr

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 691 · function

```
const T * FMassExecutionContext::GetLinkedEntityConstFragmentPtr()
```

AST · строки 691–699

```
693 Вызывает checkf(QueriesStack.Num(), TEXT("There must be an active query to access fragments on the linked entity"))
694 Вызывает checkf(LinkedEntityView.IsValid(), TEXT("No entity has been linked. Add a FMassEntityLinkFragment to entities in this query to access fragments on a linked entity that isn't in this query."))
695 Вызывает checkfSlow(QueriesStack.Last().Query->HasConstIndirectEntityRequirement<T>() , TEXT("Attempting to access a fragment from a linked entity without first adding the LinkedEntityFragment requirement to the query"))
698 Возвращает LinkedEntityView.GetFragmentDataPtr<T>()
```

<a id="sym-1460941"></a>

## FMassExecutionContext::GetIndirectFragmentPtr

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 702 · function

```
T * FMassExecutionContext::GetIndirectFragmentPtr(const FMassEntityHandle & FragmentOwner)
```

AST · строки 702–714

```
704 Вызывает checkf(QueriesStack.Num(), TEXT("There must be an active query to access indirect fragments, otherwise just use direct access with a query"))
705 Вызывает checkfSlow(QueriesStack.Last().Query->HasMutableIndirectEntityRequirement<T>() , TEXT("Attempting indirect fragment access without first adding and IndirectFragment requirement to the query"))
708 Если (CachedIndirectEntityView.GetEntity() != FragmentOwner)
710   Записывает в CachedIndirectEntityView значение FMassEntityView(EntityManager.Get(), FragmentOwner)
713 Возвращает CachedIndirectEntityView.GetFragmentDataPtr<T>()
```

<a id="sym-1460942"></a>

## FMassExecutionContext::GetIndirectConstFragmentPtr

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 717 · function

```
const T * FMassExecutionContext::GetIndirectConstFragmentPtr(const FMassEntityHandle & FragmentOwner)
```

AST · строки 717–729

```
719 Вызывает checkf(QueriesStack.Num(), TEXT("There must be an active query to access indirect fragments, otherwise just use direct access with a query"))
720 Вызывает checkfSlow(QueriesStack.Last().Query->HasConstIndirectEntityRequirement<T>() , TEXT("Attempting indirect fragment access without first adding and IndirectFragment requirement to the query"))
723 Если (CachedIndirectEntityView.GetEntity() != FragmentOwner)
725   Записывает в CachedIndirectEntityView значение FMassEntityView(EntityManager.Get(), FragmentOwner)
728 Возвращает CachedIndirectEntityView.GetFragmentDataPtr<T>()
```

<a id="sym-1460943"></a>

## FMassExecutionContext::GetMutableSubsystem

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 732 · function

```
T * FMassExecutionContext::GetMutableSubsystem()
```

AST · строки 732–735

```
734 Возвращает SubsystemAccessPtr->GetMutableSubsystem<T>()
```

<a id="sym-1460944"></a>

## FMassExecutionContext::GetMutableSubsystemChecked

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 738 · function

```
T & FMassExecutionContext::GetMutableSubsystemChecked()
```

Границы Ctags · строки 738–741

```
740 Возвращает SubsystemAccessPtr->GetMutableSubsystemChecked<T>()
```

<a id="sym-1460945"></a>

## FMassExecutionContext::GetSubsystem

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 744 · function

```
const T * FMassExecutionContext::GetSubsystem()
```

AST · строки 744–747

```
746 Возвращает SubsystemAccessPtr->GetSubsystem<T>()
```

<a id="sym-1460946"></a>

## FMassExecutionContext::GetSubsystemChecked

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 750 · function

```
const T & FMassExecutionContext::GetSubsystemChecked()
```

Границы Ctags · строки 750–753

```
752 Возвращает SubsystemAccessPtr->GetSubsystemChecked<T>()
```

<a id="sym-1460947"></a>

## FMassExecutionContext::GetMutableSubsystem

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 756 · function

```
T * FMassExecutionContext::GetMutableSubsystem(const TSubclassOf<USubsystem> SubsystemClass)
```

AST · строки 756–759

```
758 Возвращает SubsystemAccessPtr->GetMutableSubsystem<T>(SubsystemClass)
```

<a id="sym-1460948"></a>

## FMassExecutionContext::GetMutableSubsystemChecked

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 762 · function

```
T & FMassExecutionContext::GetMutableSubsystemChecked(const TSubclassOf<USubsystem> SubsystemClass)
```

Границы Ctags · строки 762–765

```
764 Возвращает SubsystemAccessPtr->GetMutableSubsystemChecked<T>(SubsystemClass)
```

<a id="sym-1460949"></a>

## FMassExecutionContext::GetSubsystem

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 768 · function

```
const T * FMassExecutionContext::GetSubsystem(const TSubclassOf<USubsystem> SubsystemClass)
```

AST · строки 768–771

```
770 Возвращает SubsystemAccessPtr->GetSubsystem<T>(SubsystemClass)
```

<a id="sym-1460950"></a>

## FMassExecutionContext::GetSubsystemChecked

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 774 · function

```
const T & FMassExecutionContext::GetSubsystemChecked(const TSubclassOf<USubsystem> SubsystemClass)
```

Границы Ctags · строки 774–777

```
776 Возвращает SubsystemAccessPtr->GetSubsystemChecked<T>(SubsystemClass)
```

<a id="sym-1460951"></a>

## FMassExecutionContext::GetMutableSparseElement

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 784 · function

```
requires UE::Mass::CFragment<TFragment> TFragment * FMassExecutionContext::GetMutableSparseElement(const FEntityIterator & EntityIterator) const
```

AST · строки 784–790

```
786 Вызывает MASS_CHECK_IF_SPARSE_REQUIREMENT(TFragment::StaticStruct())
788 Объявляет — FStructView SparseElementView = GetMutableSparseElement(TFragment::StaticStruct(), EntityIterator);
789 Возвращает SparseElementView.GetPtr<TFragment>()
```

<a id="sym-1460952"></a>

## FMassExecutionContext::GetMutableSparseElement

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 794 · function

```
requires UE::Mass::CFragment<TFragmentBase> TFragmentBase * FMassExecutionContext::GetMutableSparseElement(TNotNull<const UScriptStruct * > ElementType,const FEntityIterator & EntityIterator) const
```

AST · строки 794–802

```
796 Вызывает checkf(ElementType->IsChildOf(TFragmentBase::StaticStruct()), TEXT("%s is not derived from %s") , *ElementType->GetName(), *TFragmentBase::StaticStruct()->GetName())
798 Вызывает MASS_CHECK_IF_SPARSE_REQUIREMENT(ElementType)
800 Объявляет — FStructView SparseElementView = GetSparseElementInternal(ElementType, EntityIterator.GetEntityHandle());
801 Возвращает SparseElementView.GetPtr<TFragmentBase>()
```

<a id="sym-1460953"></a>

## FMassExecutionContext::GetMutableSparseElement

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 804 · function

```
FStructView FMassExecutionContext::GetMutableSparseElement(TNotNull<const UScriptStruct * > ElementType,const FEntityIterator & EntityIterator) const
```

AST · строки 804–812

```
806 Вызывает checkf(UE::Mass::IsSparse(ElementType), TEXT("%s doesn't represent a sparse element type"), *ElementType->GetName())
807 Вызывает MASS_CHECK_IF_SPARSE_REQUIREMENT(ElementType)
809 Возвращает UE::Mass::IsA<FMassFragment>(ElementType) ? GetSparseElementInternal(ElementType, EntityIterator.GetEntityHandle()) : FStructView()
```

<a id="sym-1460954"></a>

## FMassExecutionContext::GetSparseElement

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 816 · function

```
requires UE::Mass::CFragment<TFragment> const TFragment * FMassExecutionContext::GetSparseElement(const FEntityIterator & EntityIterator) const
```

AST · строки 816–821

```
818 Вызывает MASS_CHECK_IF_SPARSE_REQUIREMENT(TFragment::StaticStruct())
819 Объявляет — FConstStructView SparseElementView = GetSparseElement(TFragment::StaticStruct(), EntityIterator);
820 Возвращает SparseElementView.GetPtr<const TFragment>()
```

<a id="sym-1460955"></a>

## FMassExecutionContext::GetSparseElement

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 825 · function

```
requires UE::Mass::CFragment<TFragmentBase> const TFragmentBase * FMassExecutionContext::GetSparseElement(TNotNull<const UScriptStruct * > ElementType,const FEntityIterator & EntityIterator) const
```

AST · строки 825–833

```
827 Вызывает checkf(ElementType->IsChildOf(TFragmentBase::StaticStruct()), TEXT("%s is not derived from %s") , *ElementType->GetName(), *TFragmentBase::StaticStruct()->GetName())
829 Вызывает MASS_CHECK_IF_SPARSE_REQUIREMENT(ElementType)
831 Объявляет — FConstStructView SparseElementView = GetSparseElementInternal(ElementType, EntityIterator.GetEntityHandle());
832 Возвращает SparseElementView.GetPtr<const TFragmentBase>()
```

<a id="sym-1460956"></a>

## FMassExecutionContext::GetSparseElement

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 835 · function

```
FConstStructView FMassExecutionContext::GetSparseElement(TNotNull<const UScriptStruct * > ElementType,const FEntityIterator & EntityIterator) const
```

AST · строки 835–843

```
837 Вызывает checkf(UE::Mass::IsSparse(ElementType), TEXT("%s doesn't represent a sparse element type"), *ElementType->GetName())
838 Вызывает MASS_CHECK_IF_SPARSE_REQUIREMENT(ElementType)
840 Возвращает UE::Mass::IsA<FMassFragment>(ElementType) ? GetSparseElementInternal(ElementType, EntityIterator.GetEntityHandle()) : FConstStructView()
```

<a id="sym-1460957"></a>

## FMassExecutionContext::HasSparseElement

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 845 · prototype

```
bool FMassExecutionContext::HasSparseElement(TNotNull<const UScriptStruct * > ElementType,const FEntityIterator & EntityIterator) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459119)

<a id="sym-1460958"></a>

## FMassExecutionContext::GetEntityCollection

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 848 · function

```
const FMassArchetypeEntityCollection & FMassExecutionContext::GetEntityCollection() const
```

Границы Ctags · строки 848–851

```
850 Возвращает EntityCollection
```

<a id="sym-1460959"></a>

## FMassExecutionContext::GetAuxData

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 853 · function

```
const FInstancedStruct & FMassExecutionContext::GetAuxData() const
```

Границы Ctags · строки 853–856

```
855 Возвращает AuxData
```

<a id="sym-1460960"></a>

## FMassExecutionContext::GetMutableAuxData

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 857 · function

```
FInstancedStruct & FMassExecutionContext::GetMutableAuxData()
```

Границы Ctags · строки 857–860

```
859 Возвращает AuxData
```

<a id="sym-1460961"></a>

## FMassExecutionContext::ValidateAuxDataType

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 863 · function

```
bool FMassExecutionContext::ValidateAuxDataType() const
```

AST · строки 863–867

```
865 Объявляет — const UScriptStruct* FragmentType = GetAuxData().GetScriptStruct();
866 Возвращает FragmentType != nullptr && FragmentType == TFragment::StaticStruct()
```

<a id="sym-1460962"></a>

## FMassExecutionContext::FlushDeferred

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 869 · prototype

```
void FMassExecutionContext::FlushDeferred()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459097)

<a id="sym-1460963"></a>

## FMassExecutionContext::ClearExecutionData

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 871 · prototype

```
void FMassExecutionContext::ClearExecutionData()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459098)

<a id="sym-1460964"></a>

## FMassExecutionContext::SetCurrentArchetype

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 873 · prototype

```
void FMassExecutionContext::SetCurrentArchetype(FMassArchetypeData & Archetype)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459099)

<a id="sym-1460965"></a>

## FMassExecutionContext::SetCurrentArchetypeCompositionDescriptor

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 875 · function

```
void FMassExecutionContext::SetCurrentArchetypeCompositionDescriptor(const FMassArchetypeCompositionDescriptor & Descriptor)
```

AST · строки 875–878

```
877 Записывает в CurrentArchetypeCompositionBitSet значение Descriptor.GetElementsBitSet()
```

<a id="sym-1460966"></a>

## FMassExecutionContext::StoreCurrentArchetypeComposition

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 879 · function

```
void FMassExecutionContext::StoreCurrentArchetypeComposition(const FMassElementBitSet & CompositionBitSet)
```

Выполняет присваивание CurrentArchetypeCompositionBitSet из CompositionBitSet. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 879–882

```
881 Записывает в CurrentArchetypeCompositionBitSet значение CompositionBitSet
```

<a id="sym-1460967"></a>

## FMassExecutionContext::CreateEntity

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 888 · prototype

```
FMassEntityHandle FMassExecutionContext::CreateEntity(const FMassArchetypeHandle & ArchetypeHandle,const FMassArchetypeSharedFragmentValues & SharedFragmentValues={})
```

[Разбор связанной реализации](symbols-1460.md#sym-1459113)

Комментарий исходника

```
Validates creation request by the active FMassEntityCreationRequirements and creates an entity
of the declared archetype. Will assert on validation failure.
```

<a id="sym-1460968"></a>

## FMassExecutionContext::BuildEntity

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 889 · prototype

```
void FMassExecutionContext::BuildEntity(const FMassArchetypeHandle & ArchetypeHandle,const FMassEntityHandle & EntityHandle,const FMassArchetypeSharedFragmentValues & SharedFragmentValues={})
```

[Разбор связанной реализации](symbols-1460.md#sym-1459114)

<a id="sym-1460969"></a>

## FMassExecutionContext::BatchCreateEntities

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 891 · prototype

```
void FMassExecutionContext::BatchCreateEntities(const FMassArchetypeHandle & ArchetypeHandle,const FMassArchetypeSharedFragmentValues & SharedFragmentValues,const int32 Count,TArray<FMassEntityHandle> & InOutEntities)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459115)

<a id="sym-1460970"></a>

## FMassExecutionContext::BatchCreateEntities

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 893 · function

```
void FMassExecutionContext::BatchCreateEntities(const FMassArchetypeHandle & ArchetypeHandle,const int32 Count,TArray<FMassEntityHandle> & InOutEntities)
```

AST · строки 893–897

```
895 Вызывает BatchCreateEntities(ArchetypeHandle, FMassArchetypeSharedFragmentValues(), Count, InOutEntities)
```

<a id="sym-1460971"></a>

## FMassExecutionContext::SetActiveArchetypeRequirements

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 900 · function

```
void FMassExecutionContext::SetActiveArchetypeRequirements(const FMassEntityCreationRequirements * InRequirements)
```

Выполняет присваивание ActiveEntityCreationRequirements из InRequirements. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 900–903

```
902 Записывает в ActiveEntityCreationRequirements значение InRequirements
```

<a id="sym-1460972"></a>

## FMassExecutionContext::DebugSetColor

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 906 · function

```
void FMassExecutionContext::DebugSetColor(FColor InColor)
```

Выполняет присваивание DebugColor из InColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 906–909

```
908 Записывает в DebugColor значение InColor
```

<a id="sym-1460973"></a>

## FMassExecutionContext::CacheSubsystemRequirements

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 921 · prototype

```
bool FMassExecutionContext::CacheSubsystemRequirements(const FMassSubsystemRequirements & SubsystemRequirements)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459100)

Комментарий исходника

```
Processes SubsystemRequirements to fetch and cache all the indicated subsystems. If a UWorld is required to fetch
a specific subsystem then the one associated with the stored EntityManager will be used.

@param SubsystemRequirements indicates all the subsystems that are expected to be accessed. Requesting a subsystem 
not indicated by the SubsystemRequirements will result in a failure.

@return `true` if all required subsystems have been found, `false` otherwise.
```

<a id="sym-1460974"></a>

## FMassExecutionContext::SetSubsystemRequirements

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 924 · function

```
void FMassExecutionContext::SetSubsystemRequirements(const FMassSubsystemRequirements & SubsystemRequirements)
```

Передаёт управление SubsystemAccessPtr->SetSubsystemRequirements с аргументами SubsystemRequirements. Сам вызов записан как отдельная инструкция.

AST · строки 924–927

```
926 Вызывает SubsystemAccessPtr->SetSubsystemRequirements(SubsystemRequirements)
```

<a id="sym-1460975"></a>

## FMassExecutionContext::SetFragmentRequirements

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 929 · prototype

```
void FMassExecutionContext::SetFragmentRequirements(const FMassFragmentRequirements & FragmentRequirements)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459103)

<a id="sym-1460976"></a>

## FMassExecutionContext::ClearFragmentViews

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 931 · function

```
void FMassExecutionContext::ClearFragmentViews()
```

AST · строки 931–949

```
933 Перебор — for (FFragmentView& View : FragmentViews)
935   Записывает в View.FragmentView значение TArrayView<FMassFragment>()
937 Перебор — for (FChunkFragmentView& View : ChunkFragmentViews)
939   Вызывает View.FragmentView.Reset()
941 Перебор — for (FConstSharedFragmentView& View : ConstSharedFragmentViews)
943   Вызывает View.FragmentView.Reset()
945 Перебор — for (FSharedFragmentView& View : SharedFragmentViews)
947   Вызывает View.FragmentView.Reset()
```

<a id="sym-1460977"></a>

## FMassExecutionContext::ExecuteSparseElementsFilterImpl

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 951 · prototype

```
bool FMassExecutionContext::ExecuteSparseElementsFilterImpl(const FSparseEntityIterator & EntityIt) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459120)

<a id="sym-1460978"></a>

## FMassExecutionContext::ExecuteSparseChunkFilterImpl

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 952 · prototype

```
bool FMassExecutionContext::ExecuteSparseChunkFilterImpl(const FMassArchetypeChunk & Chunk) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459121)

<a id="sym-1460979"></a>

## FMassExecutionContext::SetPreQueryCallback

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 961 · function

```
void FMassExecutionContext::SetPreQueryCallback(TFunction<void (const FMassEntityQuery *)> Function)
```

Выполняет присваивание PreQueryCallbackFunc из Function. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 961–964

```
963 Записывает в PreQueryCallbackFunc значение Function
```

<a id="sym-1460980"></a>

## FMassExecutionContext::PreQueryCallback

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 966 · function

```
void FMassExecutionContext::PreQueryCallback(const FMassEntityQuery * SourceQuery)
```

AST · строки 966–972

```
968 Если (PreQueryCallbackFunc)
970   Вызывает PreQueryCallbackFunc(SourceQuery)
```

<a id="sym-1460981"></a>

## FMassExecutionContext::SetPostQueryCallback

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 974 · function

```
void FMassExecutionContext::SetPostQueryCallback(TFunction<void (const FMassEntityQuery *)> Function)
```

Выполняет присваивание PostQueryCallbackFunc из Function. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 974–977

```
976 Записывает в PostQueryCallbackFunc значение Function
```

<a id="sym-1460982"></a>

## FMassExecutionContext::HasChunkQueueFunc

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 979 · function

```
bool FMassExecutionContext::HasChunkQueueFunc() const
```

Возвращает результат ChunkQueueFunc.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 979–982

```
981 Возвращает ChunkQueueFunc.IsSet()
```

<a id="sym-1460983"></a>

## FMassExecutionContext::QueueChunkChecked

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 984 · function

```
void FMassExecutionContext::QueueChunkChecked(FMassChunkProcessingQueueParams && Params)
```

AST · строки 984–989

```
986 Вызывает check(ChunkQueueFunc.IsSet())
987 Записывает в Params.SourceContext значение this
988 Вызывает ChunkQueueFunc(MoveTemp(Params))
```

<a id="sym-1460984"></a>

## FMassExecutionContext::SetChunkQueueFunc

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 991 · function

```
void FMassExecutionContext::SetChunkQueueFunc(FMassQueueChunkFunction && InChunkQueueFunc)
```

AST · строки 991–994

```
993 Записывает в ChunkQueueFunc значение MoveTemp(InChunkQueueFunc)
```

<a id="sym-1460985"></a>

## FMassExecutionContext::PostQueryCallback

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 996 · function

```
void FMassExecutionContext::PostQueryCallback(const FMassEntityQuery * SourceQuery)
```

AST · строки 996–1002

```
998 Если (PostQueryCallbackFunc)
1000   Вызывает PostQueryCallbackFunc(SourceQuery)
```

<a id="sym-1460986"></a>

## FMassExecutionContext::GetEntityManagerChecked

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 1008 · function

```
FMassEntityManager & FMassExecutionContext::GetEntityManagerChecked() const
```

Возвращает результат EntityManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1008–1011

```
1010 Возвращает EntityManager.Get()
```

<a id="sym-1460987"></a>

## FMassExecutionContext::GetSharedEntityManager

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 1013 · function

```
const TSharedRef<FMassEntityManager> & FMassExecutionContext::GetSharedEntityManager()
```

Границы Ctags · строки 1013–1016

```
1015 Возвращает EntityManager
```

<a id="sym-1460988"></a>

## FMassExecutionContext::SetFlushDeferredCommands

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 1018 · function

```
void FMassExecutionContext::SetFlushDeferredCommands(const bool bNewFlushDeferredCommands)
```

Выполняет присваивание bFlushDeferredCommands из bNewFlushDeferredCommands. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1018–1021

```
1020 Записывает в bFlushDeferredCommands значение bNewFlushDeferredCommands
```

<a id="sym-1460989"></a>

## FMassExecutionContext::SetDeferredCommandBuffer

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 1023 · function

```
void FMassExecutionContext::SetDeferredCommandBuffer(const TSharedPtr<FMassCommandBuffer> & InDeferredCommandBuffer)
```

Выполняет присваивание DeferredCommandBuffer из InDeferredCommandBuffer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1023–1026

```
1025 Записывает в DeferredCommandBuffer значение InDeferredCommandBuffer
```

<a id="sym-1460990"></a>

## FMassExecutionContext::ClearEntityCollection

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 1028 · function

```
void FMassExecutionContext::ClearEntityCollection()
```

Передаёт управление EntityCollection.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1028–1031

```
1030 Вызывает EntityCollection.Reset()
```

<a id="sym-1460991"></a>

## FMassExecutionContext::SetAuxData

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 1033 · function

```
void FMassExecutionContext::SetAuxData(const FInstancedStruct & InAuxData)
```

Выполняет присваивание AuxData из InAuxData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1033–1036

```
1035 Записывает в AuxData значение InAuxData
```

<a id="sym-1460992"></a>

## FMassExecutionContext::GetDeltaTimeSeconds

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 1038 · function

```
float FMassExecutionContext::GetDeltaTimeSeconds() const
```

AST · строки 1038–1041

```
1040 Возвращает DeltaTimeSeconds
```

<a id="sym-1460993"></a>

## FMassExecutionContext::SetExecutionType

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 1043 · function

```
void FMassExecutionContext::SetExecutionType(EMassExecutionContextType InExecutionType)
```

AST · строки 1043–1047

```
1045 Вызывает check(InExecutionType != EMassExecutionContextType::MAX)
1046 Записывает в ExecutionType значение InExecutionType
```

<a id="sym-1460994"></a>

## FMassExecutionContext::GetExecutionType

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 1049 · function

```
EMassExecutionContextType FMassExecutionContext::GetExecutionType() const
```

AST · строки 1049–1052

```
1051 Возвращает ExecutionType
```

<a id="sym-1460995"></a>

## FMassExecutionContext::GetCurrentQuery

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 1054 · function

```
const FMassEntityQuery & FMassExecutionContext::GetCurrentQuery() const
```

Границы Ctags · строки 1054–1058

```
1056 Вызывает check(QueriesStack.Num())
1057 Возвращает *QueriesStack.Last().Query
```

<a id="sym-1460996"></a>

## FMassExecutionContext::IsCurrentQuery

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 1060 · function

```
bool FMassExecutionContext::IsCurrentQuery(const FMassEntityQuery & Query) const
```

AST · строки 1060–1063

```
1062 Возвращает QueriesStack.Num() && QueriesStack.Last().Query == &Query
```

<a id="sym-1460997"></a>

## FMassExecutionContext::ApplyFragmentRequirements

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 1065 · function

```
void FMassExecutionContext::ApplyFragmentRequirements(const FMassEntityQuery & RequestingQuery)
```

AST · строки 1065–1069

```
1067 Вызывает check(IsCurrentQuery(RequestingQuery))
1068 Вызывает SetFragmentRequirements(RequestingQuery)
```

<a id="sym-1460998"></a>

## FMassExecutionContext::ClearFragmentViews

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 1071 · function

```
void FMassExecutionContext::ClearFragmentViews(const FMassEntityQuery & RequestingQuery)
```

AST · строки 1071–1075

```
1073 Вызывает check(IsCurrentQuery(RequestingQuery))
1074 Вызывает ClearFragmentViews()
```

<a id="sym-1460999"></a>

## FMassExecutionContext::ExecuteSparseElementsFilter

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 1077 · function

```
bool FMassExecutionContext::ExecuteSparseElementsFilter(const FSparseEntityIterator & EntityIt) const
```

AST · строки 1077–1080

```
1079 Возвращает (bHasSparseRequirements == false) || ExecuteSparseElementsFilterImpl(EntityIt)
```

<a id="sym-1461000"></a>

## FMassExecutionContext::GetChunkSerialModificationNumber

Source/Runtime/MassEntity/Public/MassExecutionContext.h, строка 1082 · function

```
int32 FMassExecutionContext::GetChunkSerialModificationNumber() const
```

AST · строки 1082–1085

```
1084 Возвращает ChunkEntityIndex.ChunkSerialNumber
```

