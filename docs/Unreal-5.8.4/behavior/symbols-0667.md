# Записи 666001–667000

[По модулям](README.md) · [Предыдущий том](symbols-0666.md) · [Следующий том](symbols-0668.md)

<a id="sym-666001"></a>

## UMassEntityEQSSpawnPointsGenerator::PostEditChangeProperty

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityEQSSpawnPointsGenerator.h, строка 28 · prototype

```
void UMassEntityEQSSpawnPointsGenerator::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0666.md#sym-665875)

<a id="sym-666002"></a>

## UMassEntityEQSSpawnPointsGenerator::OnEQSQueryFinished

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityEQSSpawnPointsGenerator.h, строка 31 · prototype

```
void UMassEntityEQSSpawnPointsGenerator::OnEQSQueryFinished(TSharedPtr<FEnvQueryResult> EQSResult,TArray<FMassEntitySpawnDataGeneratorResult> Results,FFinishedGeneratingSpawnDataSignature FinishedGeneratingSpawnPointsDelegate) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665873)

<a id="sym-666003"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntitySpawnDataGeneratorBase.h, строка 45 · prototype

```
DECLARE_DELEGATE_OneParam(FFinishedGeneratingSpawnDataSignature,TConstArrayView<FMassEntitySpawnDataGeneratorResult>)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (FFinishedGeneratingSpawnDataSignature,TConstArrayView<FMassEntitySpawnDataGeneratorResult>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-666004"></a>

## UMassEntitySpawnDataGeneratorBase::Generate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntitySpawnDataGeneratorBase.h, строка 63 · prototype

```
void UMassEntitySpawnDataGeneratorBase::Generate(UObject & QueryOwner,TConstArrayView<FMassSpawnedEntityType> EntityTypes,int32 Count,FFinishedGeneratingSpawnDataSignature & FinishedGeneratingSpawnPointsDelegate) const
```

Явное объявление · строки 63–63

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-666005"></a>

## UMassEntitySpawnDataGeneratorBase::BuildResultsFromEntityTypes

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntitySpawnDataGeneratorBase.h, строка 70 · prototype

```
void UMassEntitySpawnDataGeneratorBase::BuildResultsFromEntityTypes(const int32 SpawnCount,TConstArrayView<FMassSpawnedEntityType> EntityTypes,TArray<FMassEntitySpawnDataGeneratorResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665876)

Комментарий исходника

```
Populates empty generator results from EntityTypes based on the provided proportions. 
@param SpawnCount How many entities to distributed among the EntityTypes
@param EntityTypes Types of entities to generate data for.
@param OutResults Generator result for each entity type that had > 0 entities assigned to it.
```

<a id="sym-666006"></a>

## UMassEntitySpawnDataGeneratorBase::GetRandomSelectionSeed

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntitySpawnDataGeneratorBase.h, строка 73 · function

```
int32 UMassEntitySpawnDataGeneratorBase::GetRandomSelectionSeed() const
```

Выбирает возвращаемое выражение по условию bUseCustomSeed. При истинном условии вычисляется RandomSelectionSeed, при ложном — GFrameNumber.

AST · строки 73–73

```
73 Возвращает bUseCustomSeed ? RandomSelectionSeed : GFrameNumber
```

<a id="sym-666007"></a>

## FMassEntityTemplateID::FMassEntityTemplateID

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 35 · function

```
FMassEntityTemplateID::FMassEntityTemplateID()
```

AST · строки 35–37

```
36 Инициализирует — : FlavorHash(0), TotalHash(InvalidHash)
37 Пустое тело функции.
```

<a id="sym-666008"></a>

## FMassEntityTemplateID::FMassEntityTemplateID

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 42 · function

```
FMassEntityTemplateID::FMassEntityTemplateID(const FGuid & InGuid,const int32 InFlavorHash=0)
```

AST · строки 42–47

```
43 Инициализирует — : ConfigGuid(InGuid), FlavorHash(InFlavorHash)
45 Объявляет — const uint64 GuidHash = CityHash64((char*)&ConfigGuid, sizeof(FGuid));
46 Записывает в TotalHash значение CityHash128to64({GuidHash, (uint64)InFlavorHash})
```

<a id="sym-666009"></a>

## FMassEntityTemplateID::GetHash64

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 50 · function

```
uint64 FMassEntityTemplateID::GetHash64() const
```

AST · строки 50–53

```
52 Возвращает TotalHash
```

<a id="sym-666010"></a>

## FMassEntityTemplateID::Invalidate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 55 · function

```
void FMassEntityTemplateID::Invalidate()
```

Выполняет присваивание TotalHash из InvalidHash. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в TotalHash значение InvalidHash
```

<a id="sym-666011"></a>

## FMassEntityTemplateID::operator ==

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 60 · function

```
bool FMassEntityTemplateID::operator ==(const FMassEntityTemplateID & Other) const
```

AST · строки 60–63

```
62 Возвращает (TotalHash == Other.TotalHash)
```

<a id="sym-666012"></a>

## FMassEntityTemplateID::operator !=

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 65 · function

```
bool FMassEntityTemplateID::operator !=(const FMassEntityTemplateID & Other) const
```

AST · строки 65–68

```
67 Возвращает !(*this == Other)
```

<a id="sym-666013"></a>

## GetTypeHash

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 75 · function

```
uint32 GetTypeHash(const FMassEntityTemplateID & TemplateID)
```

Возвращает результат GetTypeHash с аргументами TemplateID.TotalHash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает GetTypeHash(TemplateID.TotalHash)
```

<a id="sym-666014"></a>

## FMassEntityTemplateID::IsValid

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 80 · function

```
bool FMassEntityTemplateID::IsValid() const
```

AST · строки 80–83

```
82 Возвращает (TotalHash != InvalidHash)
```

<a id="sym-666015"></a>

## FMassEntityTemplateID::ToString

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 85 · prototype

```
FString FMassEntityTemplateID::ToString() const
```

[Разбор связанной реализации](symbols-0666.md#sym-665877)

<a id="sym-666016"></a>

## FMassEntityTemplateData::FMassEntityTemplateData

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 114 · prototype

```
FMassEntityTemplateData::FMassEntityTemplateData()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-666017"></a>

## FMassEntityTemplateData::FMassEntityTemplateData

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 115 · prototype

```
FMassEntityTemplateData::FMassEntityTemplateData(const FMassEntityTemplate & InFinalizedTemplate)
```

[Разбор связанной реализации](symbols-0666.md#sym-665878)

<a id="sym-666018"></a>

## FMassEntityTemplateData::IsEmpty

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 117 · prototype

```
bool FMassEntityTemplateData::IsEmpty() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666078)

<a id="sym-666019"></a>

## FMassEntityTemplateData::GetObjectFragmentInitializers

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 119 · prototype

```
TConstArrayView<FObjectFragmentInitializerFunction> FMassEntityTemplateData::GetObjectFragmentInitializers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-666020"></a>

## FMassEntityTemplateData::GetTemplateName

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 120 · prototype

```
const FString & FMassEntityTemplateData::GetTemplateName() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666080)

<a id="sym-666021"></a>

## FMassEntityTemplateData::GetCompositionDescriptor

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 121 · prototype

```
const FMassArchetypeCompositionDescriptor & FMassEntityTemplateData::GetCompositionDescriptor() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666081)

<a id="sym-666022"></a>

## FMassEntityTemplateData::GetSharedFragmentValues

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 122 · prototype

```
const FMassArchetypeSharedFragmentValues & FMassEntityTemplateData::GetSharedFragmentValues() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666082)

<a id="sym-666023"></a>

## FMassEntityTemplateData::GetInitialFragmentValues

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 123 · prototype

```
TConstArrayView<FInstancedStruct> FMassEntityTemplateData::GetInitialFragmentValues() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666083)

<a id="sym-666024"></a>

## FMassEntityTemplateData::GetMutableObjectFragmentInitializers

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 125 · prototype

```
TArray<FMassEntityTemplateData::FObjectFragmentInitializerFunction> & FMassEntityTemplateData::GetMutableObjectFragmentInitializers()
```

[Разбор связанной реализации](symbols-0667.md#sym-666084)

<a id="sym-666025"></a>

## FMassEntityTemplateData::SetTemplateName

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 127 · prototype

```
void FMassEntityTemplateData::SetTemplateName(const FString & Name)
```

[Разбор связанной реализации](symbols-0667.md#sym-666085)

<a id="sym-666026"></a>

## FMassEntityTemplateData::AddFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 130 · function

```
void FMassEntityTemplateData::AddFragment()
```

AST · строки 130–134

```
132 Вызывает MASS_STATIC_CHECK_FRAGMENT(T)
133 Вызывает Composition.GetElementsBitSet().Add<T>()
```

<a id="sym-666027"></a>

## FMassEntityTemplateData::AddFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 136 · function

```
void FMassEntityTemplateData::AddFragment(TNotNull<const UScriptStruct * > FragmentType)
```

AST · строки 136–141

```
139 Вызывает checkf(UE::Mass::IsA<FMassFragment>(FragmentType), TEXT(MASS_INVALID_FRAGMENT_MSG_F), *FragmentType->GetName())
140 Вызывает Composition.GetElementsBitSet().Add(FragmentType)
```

<a id="sym-666028"></a>

## FMassEntityTemplateData::AddFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 144 · function

```
void FMassEntityTemplateData::AddFragment(const UScriptStruct & FragmentType)
```

AST · строки 144–147

```
146 Вызывает AddFragment(TNotNull<const UScriptStruct*>(&FragmentType))
```

<a id="sym-666029"></a>

## FMassEntityTemplateData::AddFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 150 · function

```
void FMassEntityTemplateData::AddFragment(FConstStructView Fragment)
```

AST · строки 150–164

```
152 Объявляет — const UScriptStruct* FragmentType = Fragment.GetScriptStruct();
153 Вызывает checkf(UE::Mass::IsA<FMassFragment>(FragmentType), TEXT(MASS_INVALID_FRAGMENT_MSG_F), *GetNameSafe(FragmentType))
155 Если (!Composition.GetElementsBitSet().Contains(FragmentType))
157   Вызывает Composition.GetElementsBitSet().Add(FragmentType)
158   Вызывает InitialFragmentValues.Emplace(Fragment)
160 Иначе
160   Если (!InitialFragmentValues.ContainsByPredicate(FStructTypeEqualOperator(FragmentType)))
162     Вызывает InitialFragmentValues.Emplace(Fragment)
```

<a id="sym-666030"></a>

## FMassEntityTemplateData::AddFragment_GetRef

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 167 · function

```
T & FMassEntityTemplateData::AddFragment_GetRef()
```

Границы Ctags · строки 167–181

```
169 Вызывает MASS_STATIC_CHECK_FRAGMENT(T)
170 Если (!Composition.GetElementsBitSet().Contains<T>())
172   Вызывает Composition.GetElementsBitSet().Add<T>()
174 Иначе
174   Если (FInstancedStruct* Fragment = InitialFragmentValues.FindByPredicate(FStructTypeEqualOperator(T::StaticStruct())))
176     Возвращает Fragment->template GetMutable<T>()
180 Возвращает InitialFragmentValues.Emplace_GetRef(T::StaticStruct()).template GetMutable<T>()
```

<a id="sym-666031"></a>

## FMassEntityTemplateData::GetMutableFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 184 · function

```
T * FMassEntityTemplateData::GetMutableFragment()
```

AST · строки 184–189

```
186 Вызывает MASS_STATIC_CHECK_FRAGMENT(T)
187 Объявляет — FInstancedStruct* Fragment = InitialFragmentValues.FindByPredicate(FStructTypeEqualOperator(T::StaticStruct()));
188 Возвращает Fragment ? &Fragment->template GetMutable<T>() : (T*)nullptr
```

<a id="sym-666032"></a>

## FMassEntityTemplateData::AddTag

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 192 · function

```
void FMassEntityTemplateData::AddTag()
```

AST · строки 192–196

```
194 Операция — static_assert(UE::Mass::CTag<T>, "Given struct doesn't represent a valid mass tag type. Make sure to inherit from FMassTag or one of its child-types.");
195 Вызывает Composition.GetElementsBitSet().Add<T>()
```

<a id="sym-666033"></a>

## FMassEntityTemplateData::AddTag

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 198 · function

```
void FMassEntityTemplateData::AddTag(TNotNull<const UScriptStruct * > TagType)
```

AST · строки 198–202

```
200 Вызывает checkf(UE::Mass::IsA<FMassTag>(TagType), TEXT("Given struct doesn't represent a valid mass tag type. Make sure to inherit from FMassTag or one of its child-types."))
201 Вызывает Composition.GetElementsBitSet().Add(TagType)
```

<a id="sym-666034"></a>

## FMassEntityTemplateData::AddTag

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 205 · function

```
void FMassEntityTemplateData::AddTag(const UScriptStruct & TagType)
```

Передаёт управление AddTag с аргументами &TagType. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает AddTag(&TagType)
```

<a id="sym-666035"></a>

## FMassEntityTemplateData::RemoveTag

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 211 · function

```
void FMassEntityTemplateData::RemoveTag()
```

AST · строки 211–215

```
213 Операция — static_assert(UE::Mass::CTag<T>, "Given struct doesn't represent a valid mass tag type. Make sure to inherit from FMassTag or one of its child-types.");
214 Вызывает Composition.GetElementsBitSet().Remove<T>()
```

<a id="sym-666036"></a>

## FMassEntityTemplateData::RemoveTag

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 217 · function

```
void FMassEntityTemplateData::RemoveTag(TNotNull<const UScriptStruct * > TagType)
```

AST · строки 217–221

```
219 Вызывает checkf(UE::Mass::IsA<FMassTag>(TagType), TEXT("Given struct doesn't represent a valid mass tag type. Make sure to inherit from FMassTag or one of its child-types."))
220 Вызывает Composition.GetElementsBitSet().Remove(TagType)
```

<a id="sym-666037"></a>

## FMassEntityTemplateData::RemoveTag

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 224 · function

```
void FMassEntityTemplateData::RemoveTag(const UScriptStruct & TagType)
```

Передаёт управление RemoveTag с аргументами &TagType. Сам вызов записан как отдельная инструкция.

AST · строки 224–227

```
226 Вызывает RemoveTag(&TagType)
```

<a id="sym-666038"></a>

## FMassEntityTemplateData::GetTags

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 229 · prototype

```
FMassTagBitSet FMassEntityTemplateData::GetTags() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666086)

<a id="sym-666039"></a>

## FMassEntityTemplateData::GetMutableTags

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 230 · prototype

```
FMassElementBitSet & FMassEntityTemplateData::GetMutableTags()
```

[Разбор связанной реализации](symbols-0667.md#sym-666087)

<a id="sym-666040"></a>

## FMassEntityTemplateData::AddChunkFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 233 · function

```
void FMassEntityTemplateData::AddChunkFragment()
```

AST · строки 233–237

```
235 Операция — static_assert(UE::Mass::CChunkFragment<T>, "Given struct doesn't represent a valid chunk fragment type. Make sure to inherit from FMassChunkFragment or one of its child-types.");
236 Вызывает Composition.GetElementsBitSet().Add<T>()
```

<a id="sym-666041"></a>

## FMassEntityTemplateData::AddConstSharedFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 239 · function

```
void FMassEntityTemplateData::AddConstSharedFragment(const FConstSharedStruct & SharedFragment)
```

AST с фрагментами · строки 239–258

```
241 Объявляет — const UScriptStruct* FragmentType = SharedFragment.GetScriptStruct();
242 Если (ensureMsgf(UE::Mass::IsA<FMassConstSharedFragment>(FragmentType), TEXT("Given struct doesn't represent a valid const shared fragment type. Make sure to inherit from FMassConstSharedFragment or one of its child-types.")))
244   Если (!Composition.GetElementsBitSet().Contains(FragmentType))
246     Вызывает Composition.GetElementsBitSet().Add(FragmentType)
247     Вызывает SharedFragmentValues.Add(SharedFragment)
249   Ветка препроцессора — #if DO_ENSURE
250     Операция — else { const FConstSharedStruct* Struct = SharedFragmentValues.GetConstSharedFragments().FindByPredicate(FStructTypeEqualOperator(SharedFragment)); ensureMsgf(Struct && *Struct == SharedFragment, TEXT("Adding 2 different const shared fragment of the same type is not allowed")); }
```

<a id="sym-666042"></a>

## FMassEntityTemplateData::AddSharedFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 260 · function

```
void FMassEntityTemplateData::AddSharedFragment(const FSharedStruct & SharedFragment)
```

AST с фрагментами · строки 260–279

```
262 Объявляет — const UScriptStruct* FragmentType = SharedFragment.GetScriptStruct();
263 Если (ensureMsgf(UE::Mass::IsA<FMassSharedFragment>(FragmentType), TEXT("Given struct doesn't represent a valid shared fragment type. Make sure to inherit from FMassSharedFragment or one of its child-types.")))
265   Если (!Composition.GetElementsBitSet().Contains(FragmentType))
267     Вызывает Composition.GetElementsBitSet().Add(FragmentType)
268     Вызывает SharedFragmentValues.Add(SharedFragment)
270   Ветка препроцессора — #if DO_ENSURE
271     Операция — else { const FSharedStruct* Struct = SharedFragmentValues.GetSharedFragments().FindByPredicate(FStructTypeEqualOperator(SharedFragment)); ensureMsgf(Struct && *Struct == SharedFragment, TEXT("Adding 2 different shared fragment of the same type is not allowed")); }
```

<a id="sym-666043"></a>

## FMassEntityTemplateData::HasFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 282 · function

```
bool FMassEntityTemplateData::HasFragment() const
```

AST · строки 282–285

```
284 Возвращает Composition.GetElementsBitSet().Contains<T>()
```

<a id="sym-666044"></a>

## FMassEntityTemplateData::HasFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 287 · function

```
bool FMassEntityTemplateData::HasFragment(TNotNull<const UScriptStruct * > ScriptStruct) const
```

AST с фрагментами · строки 287–291

```
289 Вызывает check(UE::Mass::IsA<FMassFragment>(ScriptStruct))
290 Возвращает Composition.GetElementsBitSet().Contains(ScriptStruct)
```

<a id="sym-666045"></a>

## FMassEntityTemplateData::HasFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 294 · function

```
void FMassEntityTemplateData::HasFragment(const UScriptStruct & ScriptStruct)
```

Передаёт управление HasFragment с аргументами &ScriptStruct. Сам вызов записан как отдельная инструкция.

AST · строки 294–297

```
296 Вызывает HasFragment(&ScriptStruct)
```

<a id="sym-666046"></a>

## FMassEntityTemplateData::HasTag

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 300 · function

```
bool FMassEntityTemplateData::HasTag() const
```

AST · строки 300–303

```
302 Возвращает Composition.GetElementsBitSet().Contains<T>()
```

<a id="sym-666047"></a>

## FMassEntityTemplateData::HasChunkFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 306 · function

```
bool FMassEntityTemplateData::HasChunkFragment() const
```

AST · строки 306–309

```
308 Возвращает Composition.GetElementsBitSet().Contains<T>()
```

<a id="sym-666048"></a>

## FMassEntityTemplateData::HasSharedFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 312 · function

```
bool FMassEntityTemplateData::HasSharedFragment() const
```

AST · строки 312–315

```
314 Возвращает Composition.GetElementsBitSet().Contains<T>()
```

<a id="sym-666049"></a>

## FMassEntityTemplateData::HasSharedFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 317 · function

```
bool FMassEntityTemplateData::HasSharedFragment(TNotNull<const UScriptStruct * > ScriptStruct) const
```

AST с фрагментами · строки 317–321

```
319 Вызывает check(UE::Mass::IsA<FMassSharedFragment>(ScriptStruct))
320 Возвращает Composition.GetElementsBitSet().Contains(ScriptStruct)
```

<a id="sym-666050"></a>

## FMassEntityTemplateData::HasSharedFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 324 · function

```
void FMassEntityTemplateData::HasSharedFragment(const UScriptStruct & ScriptStruct)
```

Передаёт управление HasSharedFragment с аргументами &ScriptStruct. Сам вызов записан как отдельная инструкция.

AST · строки 324–327

```
326 Вызывает HasSharedFragment(&ScriptStruct)
```

<a id="sym-666051"></a>

## FMassEntityTemplateData::HasConstSharedFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 330 · function

```
bool FMassEntityTemplateData::HasConstSharedFragment() const
```

AST · строки 330–333

```
332 Возвращает Composition.GetElementsBitSet().Contains<T>()
```

<a id="sym-666052"></a>

## FMassEntityTemplateData::HasConstSharedFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 335 · function

```
bool FMassEntityTemplateData::HasConstSharedFragment(TNotNull<const UScriptStruct * > ScriptStruct) const
```

AST с фрагментами · строки 335–339

```
337 Вызывает check(UE::Mass::IsA<FMassConstSharedFragment>(ScriptStruct))
338 Возвращает Composition.GetElementsBitSet().Contains(ScriptStruct)
```

<a id="sym-666053"></a>

## FMassEntityTemplateData::HasConstSharedFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 342 · function

```
void FMassEntityTemplateData::HasConstSharedFragment(const UScriptStruct & ScriptStruct)
```

Передаёт управление HasConstSharedFragment с аргументами &ScriptStruct. Сам вызов записан как отдельная инструкция.

AST · строки 342–345

```
344 Вызывает HasConstSharedFragment(&ScriptStruct)
```

<a id="sym-666054"></a>

## FMassEntityTemplateData::Sort

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 347 · function

```
void FMassEntityTemplateData::Sort()
```

Передаёт управление SharedFragmentValues.Sort без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает SharedFragmentValues.Sort()
```

<a id="sym-666055"></a>

## FMassEntityTemplateData::SlowIsEquivalent

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 354 · prototype

```
bool FMassEntityTemplateData::SlowIsEquivalent(const FMassEntityTemplateData & Other) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665879)

Комментарий исходника

```
Compares contents of two archetypes (this and Other). Returns whether both are equivalent.
 @Note that the function can be slow, depending on how elaborate the template is. This function is meant for debugging purposes.
```

<a id="sym-666056"></a>

## FMassEntityTemplateData::GetArchetypeCreationParams

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 356 · prototype

```
FMassArchetypeCreationParams & FMassEntityTemplateData::GetArchetypeCreationParams()
```

[Разбор связанной реализации](symbols-0667.md#sym-666088)

<a id="sym-666057"></a>

## FMassEntityTemplateData::CreateEntityBuilder

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 358 · prototype

```
UE::Mass::FEntityBuilder FMassEntityTemplateData::CreateEntityBuilder(const TSharedRef<FMassEntityManager> & InEntityManager) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665881)

<a id="sym-666058"></a>

## FMassEntityTemplate::FMassEntityTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 384 · prototype

```
FMassEntityTemplate::FMassEntityTemplate()
```

Явное объявление · строки 384–384

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-666059"></a>

## FMassEntityTemplate::FMassEntityTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 385 · prototype

```
FMassEntityTemplate::FMassEntityTemplate(const FMassEntityTemplateData & InData,FMassEntityManager & EntityManager,FMassEntityTemplateID InTemplateID)
```

[Разбор связанной реализации](symbols-0666.md#sym-665884)

<a id="sym-666060"></a>

## FMassEntityTemplate::FMassEntityTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 386 · prototype

```
FMassEntityTemplate::FMassEntityTemplate(FMassEntityTemplateData && InData,FMassEntityManager & EntityManager,FMassEntityTemplateID InTemplateID)
```

[Разбор связанной реализации](symbols-0666.md#sym-665885)

<a id="sym-666061"></a>

## FMassEntityTemplate::SetArchetype

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 389 · prototype

```
void FMassEntityTemplate::SetArchetype(const FMassArchetypeHandle & InArchetype)
```

[Разбор связанной реализации](symbols-0666.md#sym-665886)

Комментарий исходника

```
InArchetype is expected to be valid. The function will crash-check it.
```

<a id="sym-666062"></a>

## FMassEntityTemplate::GetArchetype

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 390 · prototype

```
const FMassArchetypeHandle & FMassEntityTemplate::GetArchetype() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666089)

<a id="sym-666063"></a>

## FMassEntityTemplate::IsValid

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 392 · prototype

```
bool FMassEntityTemplate::IsValid() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666090)

<a id="sym-666064"></a>

## FMassEntityTemplate::SetTemplateID

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 394 · prototype

```
void FMassEntityTemplate::SetTemplateID(FMassEntityTemplateID InTemplateID)
```

[Разбор связанной реализации](symbols-0667.md#sym-666091)

<a id="sym-666065"></a>

## FMassEntityTemplate::GetTemplateID

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 395 · prototype

```
FMassEntityTemplateID FMassEntityTemplate::GetTemplateID() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666092)

<a id="sym-666066"></a>

## FMassEntityTemplate::DebugGetDescription

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 397 · prototype

```
FString FMassEntityTemplate::DebugGetDescription(FMassEntityManager * EntityManager=nullptr) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665888)

<a id="sym-666067"></a>

## FMassEntityTemplate::DebugGetArchetypeDescription

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 398 · prototype

```
FString FMassEntityTemplate::DebugGetArchetypeDescription(FMassEntityManager & EntityManager) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665887)

<a id="sym-666068"></a>

## FMassEntityTemplate::MakeFinalTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 400 · prototype

```
TSharedRef<FMassEntityTemplate> FMassEntityTemplate::MakeFinalTemplate(FMassEntityManager & EntityManager,FMassEntityTemplateData && TempTemplateData,FMassEntityTemplateID InTemplateID)
```

[Разбор связанной реализации](symbols-0666.md#sym-665883)

<a id="sym-666069"></a>

## FMassEntityTemplate::GetObjectFragmentInitializers

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 405 · prototype

```
TConstArrayView<FMassEntityTemplateData::FObjectFragmentInitializerFunction> FMassEntityTemplate::GetObjectFragmentInitializers() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666093)

Комментарий исходника

```
-----------------------------------------------------------------------------
FMassEntityTemplateData getters
-----------------------------------------------------------------------------
```

<a id="sym-666070"></a>

## FMassEntityTemplate::GetTemplateName

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 406 · prototype

```
const FString & FMassEntityTemplate::GetTemplateName() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666094)

<a id="sym-666071"></a>

## FMassEntityTemplate::GetCompositionDescriptor

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 407 · prototype

```
const FMassArchetypeCompositionDescriptor & FMassEntityTemplate::GetCompositionDescriptor() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666095)

<a id="sym-666072"></a>

## FMassEntityTemplate::GetSharedFragmentValues

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 408 · prototype

```
const FMassArchetypeSharedFragmentValues & FMassEntityTemplate::GetSharedFragmentValues() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666096)

<a id="sym-666073"></a>

## FMassEntityTemplate::GetInitialFragmentValues

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 409 · prototype

```
TConstArrayView<FInstancedStruct> FMassEntityTemplate::GetInitialFragmentValues() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666097)

<a id="sym-666074"></a>

## FMassEntityTemplate::GetTemplateData

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 410 · prototype

```
const FMassEntityTemplateData & FMassEntityTemplate::GetTemplateData() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666098)

<a id="sym-666075"></a>

## FMassEntityTemplate::CreateEntityBuilder

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 412 · prototype

```
UE::Mass::FEntityBuilder FMassEntityTemplate::CreateEntityBuilder(const TSharedRef<FMassEntityManager> & InEntityManager) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665889)

<a id="sym-666076"></a>

## FMassEntityTemplateIDFactory::Make

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 423 · prototype

```
FMassEntityTemplateID FMassEntityTemplateIDFactory::Make(const FGuid & ConfigGuid)
```

[Разбор связанной реализации](symbols-0666.md#sym-665890)

<a id="sym-666077"></a>

## FMassEntityTemplateIDFactory::MakeFlavor

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 424 · prototype

```
FMassEntityTemplateID FMassEntityTemplateIDFactory::MakeFlavor(const FMassEntityTemplateID & SourceTemplateID,const int32 Flavor)
```

[Разбор связанной реализации](symbols-0666.md#sym-665891)

<a id="sym-666078"></a>

## FMassEntityTemplateData::IsEmpty

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 432 · function

```
bool FMassEntityTemplateData::IsEmpty() const
```

Возвращает результат Composition.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–435

```
434 Возвращает Composition.IsEmpty()
```

<a id="sym-666079"></a>

## FMassEntityTemplateData::GetObjectFragmentInitializers

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 437 · function

```
TConstArrayView<FMassEntityTemplateData::FObjectFragmentInitializerFunction> FMassEntityTemplateData::GetObjectFragmentInitializers() const
```

AST · строки 437–440

```
439 Возвращает ObjectInitializers
```

<a id="sym-666080"></a>

## FMassEntityTemplateData::GetTemplateName

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 442 · function

```
const FString & FMassEntityTemplateData::GetTemplateName() const
```

Границы Ctags · строки 442–445

```
444 Возвращает TemplateName
```

<a id="sym-666081"></a>

## FMassEntityTemplateData::GetCompositionDescriptor

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 447 · function

```
const FMassArchetypeCompositionDescriptor & FMassEntityTemplateData::GetCompositionDescriptor() const
```

Границы Ctags · строки 447–450

```
449 Возвращает Composition
```

<a id="sym-666082"></a>

## FMassEntityTemplateData::GetSharedFragmentValues

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 452 · function

```
const FMassArchetypeSharedFragmentValues & FMassEntityTemplateData::GetSharedFragmentValues() const
```

Границы Ctags · строки 452–455

```
454 Возвращает SharedFragmentValues
```

<a id="sym-666083"></a>

## FMassEntityTemplateData::GetInitialFragmentValues

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 457 · function

```
TConstArrayView<FInstancedStruct> FMassEntityTemplateData::GetInitialFragmentValues() const
```

AST · строки 457–460

```
459 Возвращает InitialFragmentValues
```

<a id="sym-666084"></a>

## FMassEntityTemplateData::GetMutableObjectFragmentInitializers

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 462 · function

```
TArray<FMassEntityTemplateData::FObjectFragmentInitializerFunction> & FMassEntityTemplateData::GetMutableObjectFragmentInitializers()
```

Границы Ctags · строки 462–465

```
464 Возвращает ObjectInitializers
```

<a id="sym-666085"></a>

## FMassEntityTemplateData::SetTemplateName

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 467 · function

```
void FMassEntityTemplateData::SetTemplateName(const FString & Name)
```

Выполняет присваивание TemplateName из Name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 467–470

```
469 Записывает в TemplateName значение Name
```

<a id="sym-666086"></a>

## FMassEntityTemplateData::GetTags

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 472 · function

```
FMassTagBitSet FMassEntityTemplateData::GetTags() const
```

AST · строки 472–475

```
474 Возвращает Composition.GetElementsBitSet().Get<FMassTagBitSet>()
```

<a id="sym-666087"></a>

## FMassEntityTemplateData::GetMutableTags

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 477 · function

```
FMassElementBitSet & FMassEntityTemplateData::GetMutableTags()
```

Возвращает результат Composition.GetElementsBitSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 477–480

```
479 Возвращает Composition.GetElementsBitSet()
```

<a id="sym-666088"></a>

## FMassEntityTemplateData::GetArchetypeCreationParams

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 482 · function

```
FMassArchetypeCreationParams & FMassEntityTemplateData::GetArchetypeCreationParams()
```

Границы Ctags · строки 482–485

```
484 Возвращает CreationParams
```

<a id="sym-666089"></a>

## FMassEntityTemplate::GetArchetype

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 487 · function

```
const FMassArchetypeHandle & FMassEntityTemplate::GetArchetype() const
```

Границы Ctags · строки 487–490

```
489 Возвращает Archetype
```

<a id="sym-666090"></a>

## FMassEntityTemplate::IsValid

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 492 · function

```
bool FMassEntityTemplate::IsValid() const
```

Возвращает результат Archetype.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–495

```
494 Возвращает Archetype.IsValid()
```

<a id="sym-666091"></a>

## FMassEntityTemplate::SetTemplateID

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 497 · function

```
void FMassEntityTemplate::SetTemplateID(FMassEntityTemplateID InTemplateID)
```

Выполняет присваивание TemplateID из InTemplateID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 497–500

```
499 Записывает в TemplateID значение InTemplateID
```

<a id="sym-666092"></a>

## FMassEntityTemplate::GetTemplateID

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 502 · function

```
FMassEntityTemplateID FMassEntityTemplate::GetTemplateID() const
```

AST · строки 502–505

```
504 Возвращает TemplateID
```

<a id="sym-666093"></a>

## FMassEntityTemplate::GetObjectFragmentInitializers

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 507 · function

```
TConstArrayView<FMassEntityTemplateData::FObjectFragmentInitializerFunction> FMassEntityTemplate::GetObjectFragmentInitializers() const
```

Возвращает результат TemplateData.GetObjectFragmentInitializers без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 507–510

```
509 Возвращает TemplateData.GetObjectFragmentInitializers()
```

<a id="sym-666094"></a>

## FMassEntityTemplate::GetTemplateName

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 512 · function

```
const FString & FMassEntityTemplate::GetTemplateName() const
```

Возвращает результат TemplateData.GetTemplateName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 512–515

```
514 Возвращает TemplateData.GetTemplateName()
```

<a id="sym-666095"></a>

## FMassEntityTemplate::GetCompositionDescriptor

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 517 · function

```
const FMassArchetypeCompositionDescriptor & FMassEntityTemplate::GetCompositionDescriptor() const
```

Возвращает результат TemplateData.GetCompositionDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 517–520

```
519 Возвращает TemplateData.GetCompositionDescriptor()
```

<a id="sym-666096"></a>

## FMassEntityTemplate::GetSharedFragmentValues

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 522 · function

```
const FMassArchetypeSharedFragmentValues & FMassEntityTemplate::GetSharedFragmentValues() const
```

Возвращает результат TemplateData.GetSharedFragmentValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 522–525

```
524 Возвращает TemplateData.GetSharedFragmentValues()
```

<a id="sym-666097"></a>

## FMassEntityTemplate::GetInitialFragmentValues

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 527 · function

```
TConstArrayView<FInstancedStruct> FMassEntityTemplate::GetInitialFragmentValues() const
```

Возвращает результат TemplateData.GetInitialFragmentValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–530

```
529 Возвращает TemplateData.GetInitialFragmentValues()
```

<a id="sym-666098"></a>

## FMassEntityTemplate::GetTemplateData

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplate.h, строка 532 · function

```
const FMassEntityTemplateData & FMassEntityTemplate::GetTemplateData() const
```

Границы Ctags · строки 532–535

```
534 Возвращает TemplateData
```

<a id="sym-666099"></a>

## FMassMissingTraitMessage::FMassMissingTraitMessage

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 28 · function

```
FMassMissingTraitMessage::FMassMissingTraitMessage(const UMassEntityTraitBase * InRequestingTrait=nullptr,const UStruct * InMissingType=nullptr,const UMassEntityTraitBase * InRemovedByTrait=nullptr)
```

AST · строки 28–30

```
29 Инициализирует — : RequestingTrait(InRequestingTrait), MissingType(InMissingType), RemovedByTrait(InRemovedByTrait)
30 Пустое тело функции.
```

<a id="sym-666100"></a>

## FMassEntityTemplateBuildContext::FMassEntityTemplateBuildContext

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 67 · function

```
FMassEntityTemplateBuildContext::FMassEntityTemplateBuildContext(FMassEntityTemplateData & InTemplate,FMassEntityTemplateID InTemplateID=FMassEntityTemplateID ())
```

AST · строки 67–70

```
68 Инициализирует — : TemplateData(InTemplate) , TemplateID(InTemplateID)
70 Пустое тело функции.
```

<a id="sym-666101"></a>

## FMassEntityTemplateBuildContext::SetTemplateName

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 72 · function

```
void FMassEntityTemplateBuildContext::SetTemplateName(const FString & Name)
```

Передаёт управление TemplateData.SetTemplateName с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает TemplateData.SetTemplateName(Name)
```

<a id="sym-666102"></a>

## FMassEntityTemplateBuildContext::AddFragment_GetRef

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 81 · function

```
T & FMassEntityTemplateBuildContext::AddFragment_GetRef()
```

Границы Ctags · строки 81–85

```
83 Вызывает TypeAdded(T::StaticStruct())
84 Возвращает TemplateData.AddFragment_GetRef<T>()
```

<a id="sym-666103"></a>

## FMassEntityTemplateBuildContext::AddFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 88 · function

```
void FMassEntityTemplateBuildContext::AddFragment()
```

AST · строки 88–92

```
90 Вызывает TypeAdded(T::StaticStruct())
91 Вызывает TemplateData.AddFragment<T>()
```

<a id="sym-666104"></a>

## FMassEntityTemplateBuildContext::AddFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 94 · function

```
void FMassEntityTemplateBuildContext::AddFragment(FConstStructView InFragment)
```

AST · строки 94–99

```
96 Вызывает checkf(InFragment.GetScriptStruct(), TEXT("Expecting a valid fragment type"))
97 Вызывает TypeAdded(InFragment.GetScriptStruct())
98 Вызывает TemplateData.AddFragment(InFragment)
```

<a id="sym-666105"></a>

## FMassEntityTemplateBuildContext::AddTag

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 102 · function

```
void FMassEntityTemplateBuildContext::AddTag()
```

AST · строки 102–107

```
105 Вызывает TemplateData.AddTag<T>()
106 Вызывает TypeAdded(T::StaticStruct())
```

<a id="sym-666106"></a>

## FMassEntityTemplateBuildContext::AddTag

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 109 · function

```
void FMassEntityTemplateBuildContext::AddTag(TNotNull<const UScriptStruct * > TagType)
```

AST · строки 109–114

```
112 Вызывает TemplateData.AddTag(TagType)
113 Вызывает TypeAdded(TagType)
```

<a id="sym-666107"></a>

## FMassEntityTemplateBuildContext::AddTag

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 117 · function

```
void FMassEntityTemplateBuildContext::AddTag(const UScriptStruct & TagType)
```

Передаёт управление AddTag с аргументами &TagType. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает AddTag(&TagType)
```

<a id="sym-666108"></a>

## FMassEntityTemplateBuildContext::AddChunkFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 123 · function

```
void FMassEntityTemplateBuildContext::AddChunkFragment()
```

AST · строки 123–127

```
125 Вызывает TypeAdded(T::StaticStruct())
126 Вызывает TemplateData.AddChunkFragment<T>()
```

<a id="sym-666109"></a>

## FMassEntityTemplateBuildContext::AddConstSharedFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 129 · function

```
void FMassEntityTemplateBuildContext::AddConstSharedFragment(const FConstSharedStruct & InSharedFragment)
```

AST · строки 129–134

```
131 Вызывает checkf(InSharedFragment.GetScriptStruct(), TEXT("Expecting a valid shared fragment type"))
132 Вызывает TypeAdded(InSharedFragment.GetScriptStruct())
133 Вызывает TemplateData.AddConstSharedFragment(InSharedFragment)
```

<a id="sym-666110"></a>

## FMassEntityTemplateBuildContext::AddSharedFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 136 · function

```
void FMassEntityTemplateBuildContext::AddSharedFragment(const FSharedStruct & InSharedFragment)
```

AST · строки 136–141

```
138 Вызывает checkf(InSharedFragment.GetScriptStruct(), TEXT("Expecting a valid shared fragment type"))
139 Вызывает TypeAdded(InSharedFragment.GetScriptStruct())
140 Вызывает TemplateData.AddSharedFragment(InSharedFragment)
```

<a id="sym-666111"></a>

## FMassEntityTemplateBuildContext::RemoveTag

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 149 · function

```
void FMassEntityTemplateBuildContext::RemoveTag(TNotNull<const UScriptStruct * > TagType)
```

AST файла с фрагментами · строки 149–411

```
151 Вызывает checkf(UE::Mass::IsA<FMassTag>(TagType), TEXT("Given struct doesn't represent a valid mass tag type. Make sure to inherit from FMassTag or one of its child-types."))
152 Вызывает RemovedTypes.Add({TagType #if WITH_EDITORONLY_DATA , TraitsData.Last().Trait #endif // WITH_EDITORONLY_DATA }); } UE_DEPRECATED(5.8, "Use overload taking TNotNull")
160 Вложенное определение — void RemoveTag(const UScriptStruct& TagType)
165 Операция — template<typename T> void RemoveTag() { RemoveTag(T::StaticStruct()); }
171 Операция — template<typename T> T* GetFragment() { return TemplateData.GetMutableFragment<T>(); }
177 Операция — template<typename T> bool HasFragment() const { ENSURE_SUPPORTED_TRAIT_OPERATION(); return TemplateData.HasFragment<T>(); }
184 Вложенное определение — bool HasFragment(TNotNull<const UScriptStruct*> ScriptStruct) const
190 Вызывает UE_DEPRECATED(5.8, "Use overload taking TNotNull")
191 Вложенное определение — void HasFragment(const UScriptStruct& ScriptStruct)
196 Операция — template<typename T> bool HasTag() const { return TemplateData.HasTag<T>(); }
202 Операция — template<typename T> bool HasChunkFragment() const { ENSURE_SUPPORTED_TRAIT_OPERATION(); return TemplateData.HasChunkFragment<T>(); }
209 Операция — template<typename T> bool HasSharedFragment() const { ENSURE_SUPPORTED_TRAIT_OPERATION(); return TemplateData.HasSharedFragment<T>(); }
216 Вложенное определение — bool HasSharedFragment(TNotNull<const UScriptStruct*> ScriptStruct) const
222 Вызывает UE_DEPRECATED(5.8, "Use overload taking TNotNull")
223 Вложенное определение — void HasSharedFragment(const UScriptStruct& ScriptStruct)
228 Операция — template<typename T> bool HasConstSharedFragment() const { ENSURE_SUPPORTED_TRAIT_OPERATION(); return TemplateData.HasConstSharedFragment<T>(); }
235 Вложенное определение — bool HasConstSharedFragment(TNotNull<const UScriptStruct*> ScriptStruct) const
241 Вызывает UE_DEPRECATED(5.8, "Use overload taking TNotNull")
242 Вложенное определение — void HasConstSharedFragment(const UScriptStruct& ScriptStruct)
250 Операция — template<typename T> void AddTranslator() { TypeAdded(T::StaticClass()); TemplateData.GetMutableTags() += GetDefault<T>()->GetRequiredTags(); }
260 Операция — template<typename T> void RequireFragment() { static_assert(UE::Mass::CTag<T> == false, "Given struct type is a valid fragment type."); AddDependency(T::StaticStruct()); }
267 Операция — template<typename T> void RequireTag() { static_assert(UE::Mass::CTag<T>, "Given struct type is not a valid tag type."); AddDependency(T::StaticStruct()); }
274 Вложенное определение — void AddDependency(const UStruct* Dependency)
282 Вложенное определение — FMassEntityTemplateID GetTemplateID() const { return TemplateID; }
283 Вложенное определение — TArray<FMassEntityTemplateData::FObjectFragmentInitializerFunction>& GetMutableObjectFragmentInitializers() { return TemplateData.GetMutableObjectFragmentInitializers(); }
295 Объявляет — bool BuildFromTraits(TConstArrayView<UMassEntityTraitBase*> Traits, const UWorld& World);
306 Ветка препроцессора — #if WITH_EDITORONLY_DATA
307   Вложенное определение — bool IsInspectingData() const
311   Ветка препроцессора — #else
312     Вложенное определение — constexpr bool IsInspectingData() const
318 Ветка препроцессора — #if WITH_EDITORONLY_DATA
319   Вложенное определение — void EnableDataInvestigationMode()
326 Вложенное определение — void RegisterOverriddenTrait(TNotNull<UMassEntityTraitBase*> Trait)
331 Операция — protected: /** * Validate the build context for fragment trait ownership and trait fragment missing dependency * @param World owning the MassEntitySubsystem for which the entity template is validated against * @return true if there were no validation errors */ bool ValidateBuildContext(const UWorld& World);
340 Вложенное определение — void TypeAdded(TNotNull<const UStruct*> Type)
346 Вызывает UE_DEPRECATED(5.8, "Use overload taking TNotNull")
347 Вложенное определение — void TypeAdded(const UScriptStruct& Type)
359 Объявляет — MASSSPAWNER_API bool SetTraitBeingProcessed(const UMassEntityTraitBase* Trait);
361 Вложенное определение — void ResetBuildTimeData()
370 Операция — struct FTraitData { const UMassEntityTraitBase* Trait = nullptr; TArray<const UStruct*> TypesAdded; TArray<const UStruct*> TypesRequired; }
376 Объявляет — TArray<FTraitData> TraitsData;
377 Объявляет — TSet<const UMassEntityTraitBase*> TraitsProcessed;
378 Объявляет — TSet<const UMassEntityTraitBase*> IgnoredTraits;
379 Объявляет — TSet<const UMassEntityTraitBase*> OverriddenTraits;
381 Операция — struct FRemovedType { const UStruct* TypeRemoved = nullptr; #if WITH_EDITOR const UMassEntityTraitBase* Remover = nullptr; #endif // WITH_EDITOR bool operator==(const FRemovedType& Other) const { return TypeRemoved == Other.TypeRemoved; } }
396 Объявляет — TArray<FRemovedType> RemovedTypes;
398 Объявляет — bool bBuildInProgress = false;
400 Объявляет — FMassEntityTemplateData& TemplateData;
401 Объявляет — FMassEntityTemplateID TemplateID;
403 Ветка препроцессора — #if WITH_EDITORONLY_DATA
404   Операция — private: /** * This being set to `true` indicates that the context is being used to gather information, not to create actual * entity templates. */ bool bIsInspectingData = false;
```

<a id="sym-666112"></a>

## FMassEntityTemplateBuildContext::RemoveTag

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 160 · function

```
void FMassEntityTemplateBuildContext::RemoveTag(const UScriptStruct & TagType)
```

Передаёт управление RemoveTag с аргументами &TagType. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает RemoveTag(&TagType)
```

<a id="sym-666113"></a>

## FMassEntityTemplateBuildContext::RemoveTag

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 166 · function

```
void FMassEntityTemplateBuildContext::RemoveTag()
```

AST · строки 166–169

```
168 Вызывает RemoveTag(T::StaticStruct())
```

<a id="sym-666114"></a>

## FMassEntityTemplateBuildContext::GetFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 172 · function

```
T * FMassEntityTemplateBuildContext::GetFragment()
```

AST · строки 172–175

```
174 Возвращает TemplateData.GetMutableFragment<T>()
```

<a id="sym-666115"></a>

## FMassEntityTemplateBuildContext::HasFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 178 · function

```
bool FMassEntityTemplateBuildContext::HasFragment() const
```

AST · строки 178–182

```
180 Вызывает ENSURE_SUPPORTED_TRAIT_OPERATION()
181 Возвращает TemplateData.HasFragment<T>()
```

<a id="sym-666116"></a>

## FMassEntityTemplateBuildContext::HasFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 184 · function

```
bool FMassEntityTemplateBuildContext::HasFragment(TNotNull<const UScriptStruct * > ScriptStruct) const
```

AST · строки 184–188

```
186 Вызывает ENSURE_SUPPORTED_TRAIT_OPERATION()
187 Возвращает TemplateData.HasFragment(ScriptStruct)
```

<a id="sym-666117"></a>

## FMassEntityTemplateBuildContext::HasFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 191 · function

```
void FMassEntityTemplateBuildContext::HasFragment(const UScriptStruct & ScriptStruct)
```

Передаёт управление HasFragment с аргументами &ScriptStruct. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает HasFragment(&ScriptStruct)
```

<a id="sym-666118"></a>

## FMassEntityTemplateBuildContext::HasTag

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 197 · function

```
bool FMassEntityTemplateBuildContext::HasTag() const
```

AST · строки 197–200

```
199 Возвращает TemplateData.HasTag<T>()
```

<a id="sym-666119"></a>

## FMassEntityTemplateBuildContext::HasChunkFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 203 · function

```
bool FMassEntityTemplateBuildContext::HasChunkFragment() const
```

AST · строки 203–207

```
205 Вызывает ENSURE_SUPPORTED_TRAIT_OPERATION()
206 Возвращает TemplateData.HasChunkFragment<T>()
```

<a id="sym-666120"></a>

## FMassEntityTemplateBuildContext::HasSharedFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 210 · function

```
bool FMassEntityTemplateBuildContext::HasSharedFragment() const
```

AST · строки 210–214

```
212 Вызывает ENSURE_SUPPORTED_TRAIT_OPERATION()
213 Возвращает TemplateData.HasSharedFragment<T>()
```

<a id="sym-666121"></a>

## FMassEntityTemplateBuildContext::HasSharedFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 216 · function

```
bool FMassEntityTemplateBuildContext::HasSharedFragment(TNotNull<const UScriptStruct * > ScriptStruct) const
```

AST · строки 216–220

```
218 Вызывает ENSURE_SUPPORTED_TRAIT_OPERATION()
219 Возвращает TemplateData.HasSharedFragment(ScriptStruct)
```

<a id="sym-666122"></a>

## FMassEntityTemplateBuildContext::HasSharedFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 223 · function

```
void FMassEntityTemplateBuildContext::HasSharedFragment(const UScriptStruct & ScriptStruct)
```

Передаёт управление HasSharedFragment с аргументами &ScriptStruct. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает HasSharedFragment(&ScriptStruct)
```

<a id="sym-666123"></a>

## FMassEntityTemplateBuildContext::HasConstSharedFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 229 · function

```
bool FMassEntityTemplateBuildContext::HasConstSharedFragment() const
```

AST · строки 229–233

```
231 Вызывает ENSURE_SUPPORTED_TRAIT_OPERATION()
232 Возвращает TemplateData.HasConstSharedFragment<T>()
```

<a id="sym-666124"></a>

## FMassEntityTemplateBuildContext::HasConstSharedFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 235 · function

```
bool FMassEntityTemplateBuildContext::HasConstSharedFragment(TNotNull<const UScriptStruct * > ScriptStruct) const
```

AST · строки 235–239

```
237 Вызывает ENSURE_SUPPORTED_TRAIT_OPERATION()
238 Возвращает TemplateData.HasConstSharedFragment(ScriptStruct)
```

<a id="sym-666125"></a>

## FMassEntityTemplateBuildContext::HasConstSharedFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 242 · function

```
void FMassEntityTemplateBuildContext::HasConstSharedFragment(const UScriptStruct & ScriptStruct)
```

Передаёт управление HasConstSharedFragment с аргументами &ScriptStruct. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает HasConstSharedFragment(&ScriptStruct)
```

<a id="sym-666126"></a>

## FMassEntityTemplateBuildContext::AddTranslator

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 251 · function

```
void FMassEntityTemplateBuildContext::AddTranslator()
```

AST · строки 251–255

```
253 Вызывает TypeAdded(T::StaticClass())
254 Обновляет TemplateData.GetMutableTags() операцией += с GetDefault<T>()->GetRequiredTags()
```

<a id="sym-666127"></a>

## FMassEntityTemplateBuildContext::RequireFragment

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 261 · function

```
void FMassEntityTemplateBuildContext::RequireFragment()
```

AST · строки 261–265

```
263 Операция — static_assert(UE::Mass::CTag<T> == false, "Given struct type is a valid fragment type.");
264 Вызывает AddDependency(T::StaticStruct())
```

<a id="sym-666128"></a>

## FMassEntityTemplateBuildContext::RequireTag

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 268 · function

```
void FMassEntityTemplateBuildContext::RequireTag()
```

AST · строки 268–272

```
270 Операция — static_assert(UE::Mass::CTag<T>, "Given struct type is not a valid tag type.");
271 Вызывает AddDependency(T::StaticStruct())
```

<a id="sym-666129"></a>

## FMassEntityTemplateBuildContext::AddDependency

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 274 · function

```
void FMassEntityTemplateBuildContext::AddDependency(const UStruct * Dependency)
```

AST · строки 274–277

```
276 Вызывает TraitsData.Last().TypesRequired.Add(Dependency)
```

<a id="sym-666130"></a>

## FMassEntityTemplateBuildContext::GetTemplateID

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 282 · function

```
FMassEntityTemplateID FMassEntityTemplateBuildContext::GetTemplateID() const
```

AST · строки 282–282

```
282 Возвращает TemplateID
```

<a id="sym-666131"></a>

## FMassEntityTemplateBuildContext::GetMutableObjectFragmentInitializers

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 283 · function

```
TArray<FMassEntityTemplateData::FObjectFragmentInitializerFunction> & FMassEntityTemplateBuildContext::GetMutableObjectFragmentInitializers()
```

Возвращает результат TemplateData.GetMutableObjectFragmentInitializers без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 283–283

```
283 Возвращает TemplateData.GetMutableObjectFragmentInitializers()
```

<a id="sym-666132"></a>

## FMassEntityTemplateBuildContext::BuildFromTraits

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 295 · prototype

```
bool FMassEntityTemplateBuildContext::BuildFromTraits(TConstArrayView<UMassEntityTraitBase * > Traits,const UWorld & World)
```

[Разбор связанной реализации](symbols-0666.md#sym-665901)

Комментарий исходника

```
Builds context from a list of traits
@param Traits is the list of all the traits to build an entity
@param World owning the MassEntitySubsystem for which the entity template is built
@return true if there were no validation errors
```

<a id="sym-666133"></a>

## FMassEntityTemplateBuildContext::IsInspectingData

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 307 · function

```
bool FMassEntityTemplateBuildContext::IsInspectingData() const
```

AST · строки 307–310

```
309 Возвращает bIsInspectingData
```

<a id="sym-666134"></a>

## FMassEntityTemplateBuildContext::IsInspectingData

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 312 · function

```
bool FMassEntityTemplateBuildContext::IsInspectingData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 312–315

```
314 Возвращает false
```

<a id="sym-666135"></a>

## FMassEntityTemplateBuildContext::EnableDataInvestigationMode

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 319 · function

```
void FMassEntityTemplateBuildContext::EnableDataInvestigationMode()
```

AST · строки 319–323

```
321 Вызывает checkf(TemplateData.IsEmpty(), TEXT("Marking a FMassEntityTemplateBuildContext as being in 'investigation mode` is only supported before the context is first used."))
322 Записывает в bIsInspectingData значение true
```

<a id="sym-666136"></a>

## FMassEntityTemplateBuildContext::RegisterOverriddenTrait

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 326 · function

```
void FMassEntityTemplateBuildContext::RegisterOverriddenTrait(TNotNull<UMassEntityTraitBase * > Trait)
```

Передаёт управление OverriddenTraits.Add с аргументами Trait. Сам вызов записан как отдельная инструкция.

AST · строки 326–329

```
328 Вызывает OverriddenTraits.Add(Trait)
```

<a id="sym-666137"></a>

## FMassEntityTemplateBuildContext::ValidateBuildContext

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 338 · prototype

```
bool FMassEntityTemplateBuildContext::ValidateBuildContext(const UWorld & World)
```

[Разбор связанной реализации](symbols-0666.md#sym-665903)

Комментарий исходника

```
Validate the build context for fragment trait ownership and trait fragment missing dependency
@param World owning the MassEntitySubsystem for which the entity template is validated against
@return true if there were no validation errors
```

<a id="sym-666138"></a>

## FMassEntityTemplateBuildContext::TypeAdded

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 340 · function

```
void FMassEntityTemplateBuildContext::TypeAdded(TNotNull<const UStruct * > Type)
```

AST · строки 340–344

```
342 Вызывает checkf(TraitsData.Num(), TEXT("Adding elements to the build context before BuildFromTraits or SetTraitBeingProcessed was called is unsupported"))
343 Вызывает TraitsData.Last().TypesAdded.Add(Type)
```

<a id="sym-666139"></a>

## FMassEntityTemplateBuildContext::TypeAdded

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 347 · function

```
void FMassEntityTemplateBuildContext::TypeAdded(const UScriptStruct & Type)
```

Передаёт управление TypeAdded с аргументами &Type. Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает TypeAdded(&Type)
```

<a id="sym-666140"></a>

## FMassEntityTemplateBuildContext::SetTraitBeingProcessed

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 359 · prototype

```
bool FMassEntityTemplateBuildContext::SetTraitBeingProcessed(const UMassEntityTraitBase * Trait)
```

[Разбор связанной реализации](symbols-0666.md#sym-665902)

Комментарий исходника

```
Return true if the given trait can be used. The function will fail if a trait instance of the given class has already 
been processed. The function will also fail the very same trait instance is used multiple times.
Note that it's ok for Trait to be nullptr to indicate the subsequent additions to the build context are procedural
in nature and are not associated with any traits. In that case it's ok to have multiple SetTraitBeingProcessed(nullptr)
calls.
```

<a id="sym-666141"></a>

## FMassEntityTemplateBuildContext::ResetBuildTimeData

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 361 · function

```
void FMassEntityTemplateBuildContext::ResetBuildTimeData()
```

AST · строки 361–368

```
363 Вызывает TraitsData.Reset()
364 Вызывает TraitsProcessed.Reset()
365 Вызывает IgnoredTraits.Reset()
366 Вызывает RemovedTypes.Reset()
367 Записывает в bBuildInProgress значение false
```

<a id="sym-666142"></a>

## FMassEntityTemplateBuildContext::FRemovedType::operator ==

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 387 · function

```
bool FMassEntityTemplateBuildContext::FRemovedType::operator ==(const FRemovedType & Other) const
```

Результат определяет оператор == для левого операнда TypeRemoved и правого операнда Other.TypeRemoved.

AST · строки 387–390

```
389 Возвращает TypeRemoved == Other.TypeRemoved
```

<a id="sym-666143"></a>

## FMassEntityTemplateRegistry::DECLARE_DELEGATE_ThreeParams

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 420 · prototype

```
FMassEntityTemplateRegistry::DECLARE_DELEGATE_ThreeParams(FStructToTemplateBuilderDelegate,const UWorld *,const FConstStructView,FMassEntityTemplateBuildContext &)
```

Явное объявление · строки 420–420

```
Объявляет одноадресный делегат. Аргументы объявления — (FStructToTemplateBuilderDelegate,const UWorld *,const FConstStructView,FMassEntityTemplateBuildContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-666144"></a>

## FMassEntityTemplateRegistry::FMassEntityTemplateRegistry

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 422 · prototype

```
FMassEntityTemplateRegistry::FMassEntityTemplateRegistry(UObject * InOwner=nullptr)
```

[Разбор связанной реализации](symbols-0666.md#sym-665892)

<a id="sym-666145"></a>

## FMassEntityTemplateRegistry::Initialize

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 427 · prototype

```
void FMassEntityTemplateRegistry::Initialize(const TSharedPtr<FMassEntityManager> & InEntityManager)
```

[Разбор связанной реализации](symbols-0666.md#sym-665896)

Комментарий исходника

```
Initializes and stores the EntityManager the templates will be associated with. Needs to be called before any template operations.
 Note that the function will only let users set the EntityManager once. Once it's set the subsequent calls will
 have no effect. If attempting to set a different EntityManaget an ensure will trigger.
```

<a id="sym-666146"></a>

## FMassEntityTemplateRegistry::ShutDown

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 429 · prototype

```
void FMassEntityTemplateRegistry::ShutDown()
```

[Разбор связанной реализации](symbols-0666.md#sym-665893)

<a id="sym-666147"></a>

## FMassEntityTemplateRegistry::GetWorld

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 431 · prototype

```
UWorld * FMassEntityTemplateRegistry::GetWorld() const
```

[Разбор связанной реализации](symbols-0666.md#sym-665894)

<a id="sym-666148"></a>

## FMassEntityTemplateRegistry::FindOrAdd

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 433 · prototype

```
FStructToTemplateBuilderDelegate & FMassEntityTemplateRegistry::FindOrAdd(const UScriptStruct & DataType)
```

[Разбор связанной реализации](symbols-0666.md#sym-665895)

<a id="sym-666149"></a>

## FMassEntityTemplateRegistry::DebugReset

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 436 · prototype

```
void FMassEntityTemplateRegistry::DebugReset()
```

[Разбор связанной реализации](symbols-0666.md#sym-665897)

Комментарий исходника

```
Removes all the cached template instances
```

<a id="sym-666150"></a>

## FMassEntityTemplateRegistry::FindTemplateFromTemplateID

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 438 · prototype

```
const TSharedRef<FMassEntityTemplate> * FMassEntityTemplateRegistry::FindTemplateFromTemplateID(FMassEntityTemplateID TemplateID) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665898)

<a id="sym-666151"></a>

## FMassEntityTemplateRegistry::FindOrAddTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 443 · prototype

```
const TSharedRef<FMassEntityTemplate> & FMassEntityTemplateRegistry::FindOrAddTemplate(FMassEntityTemplateID TemplateID,FMassEntityTemplateData && TemplateData)
```

[Разбор связанной реализации](symbols-0666.md#sym-665899)

Комментарий исходника

```
Adds a template based on TemplateData
```

<a id="sym-666152"></a>

## FMassEntityTemplateRegistry::DestroyTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 445 · prototype

```
void FMassEntityTemplateRegistry::DestroyTemplate(FMassEntityTemplateID TemplateID)
```

[Разбор связанной реализации](symbols-0666.md#sym-665900)

<a id="sym-666153"></a>

## FMassEntityTemplateRegistry::GetEntityManagerChecked

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTemplateRegistry.h, строка 447 · function

```
FMassEntityManager & FMassEntityTemplateRegistry::GetEntityManagerChecked()
```

Границы Ctags · строки 447–447

```
447 Вызывает check(EntityManager)
447 Возвращает *EntityManager
```

<a id="sym-666154"></a>

## UMassEntityTraitBase::FAdditionalTraitRequirements::FAdditionalTraitRequirements

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTraitBase.h, строка 29 · function

```
UMassEntityTraitBase::FAdditionalTraitRequirements::FAdditionalTraitRequirements(TArray<const UStruct * > & InTargetContainer)
```

AST · строки 29–32

```
30 Инициализирует — : TargetContainer(InTargetContainer)
31 Пустое тело функции.
```

<a id="sym-666155"></a>

## UMassEntityTraitBase::FAdditionalTraitRequirements::FAdditionalTraitRequirements

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTraitBase.h, строка 36 · prototype

```
UMassEntityTraitBase::FAdditionalTraitRequirements::FAdditionalTraitRequirements(const FAdditionalTraitRequirements &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-666156"></a>

## UMassEntityTraitBase::FAdditionalTraitRequirements::operator =

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTraitBase.h, строка 37 · prototype

```
FAdditionalTraitRequirements & UMassEntityTraitBase::FAdditionalTraitRequirements::operator =(const FAdditionalTraitRequirements &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-666157"></a>

## UMassEntityTraitBase::FAdditionalTraitRequirements::Add

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTraitBase.h, строка 39 · function

```
FAdditionalTraitRequirements & UMassEntityTraitBase::FAdditionalTraitRequirements::Add(const UScriptStruct * RequiredType)
```

Границы Ctags · строки 39–43

```
41 Вызывает TargetContainer.Add(RequiredType)
42 Возвращает *this
```

<a id="sym-666158"></a>

## UMassEntityTraitBase::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTraitBase.h, строка 51 · prototype

```
void UMassEntityTraitBase::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

Явное объявление · строки 51–51

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-666159"></a>

## UMassEntityTraitBase::DestroyTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTraitBase.h, строка 53 · function

```
void UMassEntityTraitBase::DestroyTemplate(const UWorld & World) const
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-666160"></a>

## UMassEntityTraitBase::ValidateTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTraitBase.h, строка 64 · prototype

```
bool UMassEntityTraitBase::ValidateTemplate(const FMassEntityTemplateBuildContext & BuildContext,const UWorld & World,FAdditionalTraitRequirements & OutTraitRequirements) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665904)

Комментарий исходника

```
Called once all traits have been processed and fragment requirements have been checked. Override this function
to perform additional Trait's configuration validation. Returning `false` will indicate that the trait instance
is not happy with the validation results - this result will be treated as an error.
@param OutTraitRequirements contains requirements declared by this trait and gives ValidateTemplate a chance to add 
	to the dependencies based on the state of BuildContext, which by this point should contain all the elements 
	added by all the relevant traits.
@return whether the validation was successful
```

<a id="sym-666161"></a>

## UMassEntityTraitBase::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTraitBase.h, строка 67 · prototype

```
UMassEntityTraitBase::DECLARE_MULTICAST_DELEGATE_OneParam(FOnNewTraitType,UMassEntityTraitBase &)
```

Явное объявление · строки 67–67

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNewTraitType,UMassEntityTraitBase &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-666162"></a>

## UMassEntityTraitBase::GetOnNewTraitTypeEvent

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTraitBase.h, строка 68 · function

```
FOnNewTraitType & UMassEntityTraitBase::GetOnNewTraitTypeEvent()
```

Границы Ctags · строки 68–71

```
70 Возвращает OnNewTraitTypeEvent
```

<a id="sym-666163"></a>

## UMassEntityTraitBase::PostInitProperties

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityTraitBase.h, строка 74 · prototype

```
void UMassEntityTraitBase::PostInitProperties()
```

[Разбор связанной реализации](symbols-0666.md#sym-665905)

<a id="sym-666164"></a>

## UMassEntityZoneGraphSpawnPointsGenerator::Generate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityZoneGraphSpawnPointsGenerator.h, строка 23 · prototype

```
void UMassEntityZoneGraphSpawnPointsGenerator::Generate(UObject & QueryOwner,TConstArrayView<FMassSpawnedEntityType> EntityTypes,int32 Count,FFinishedGeneratingSpawnDataSignature & FinishedGeneratingSpawnPointsDelegate) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665906)

<a id="sym-666165"></a>

## UMassEntityZoneGraphSpawnPointsGenerator::GeneratePointsForZoneGraphData

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassEntityZoneGraphSpawnPointsGenerator.h, строка 26 · prototype

```
void UMassEntityZoneGraphSpawnPointsGenerator::GeneratePointsForZoneGraphData(const::AZoneGraphData & ZoneGraphData,TArray<FVector> & Locations,const FRandomStream & RandomStream) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665908)

<a id="sym-666166"></a>

## UMassSpawnLocationProcessor::UMassSpawnLocationProcessor

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawnLocationProcessor.h, строка 17 · prototype

```
UE_API UMassSpawnLocationProcessor::UMassSpawnLocationProcessor()
```

[Разбор связанной реализации](symbols-0666.md#sym-665909)

<a id="sym-666167"></a>

## UMassSpawnLocationProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawnLocationProcessor.h, строка 20 · prototype

```
UE_API void UMassSpawnLocationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0666.md#sym-665910)

<a id="sym-666168"></a>

## UMassSpawnLocationProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawnLocationProcessor.h, строка 21 · prototype

```
UE_API void UMassSpawnLocationProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0666.md#sym-665911)

<a id="sym-666169"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 16 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FMassSpawnerOnSpawningFinishedEvent)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FMassSpawnerOnSpawningFinishedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-666170"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 17 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FMassSpawnerOnDespawningFinishedEvent)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FMassSpawnerOnDespawningFinishedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-666171"></a>

## AMassSpawner::AMassSpawner

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 25 · prototype

```
UE_API AMassSpawner::AMassSpawner()
```

[Разбор связанной реализации](symbols-0666.md#sym-665918)

<a id="sym-666172"></a>

## AMassSpawner::BeginPlay

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 28 · prototype

```
UE_API void AMassSpawner::BeginPlay()
```

[Разбор связанной реализации](symbols-0666.md#sym-665924)

<a id="sym-666173"></a>

## AMassSpawner::EndPlay

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 29 · prototype

```
UE_API void AMassSpawner::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0666.md#sym-665926)

<a id="sym-666174"></a>

## AMassSpawner::PostLoad

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 30 · prototype

```
UE_API void AMassSpawner::PostLoad()
```

[Разбор связанной реализации](symbols-0666.md#sym-665920)

<a id="sym-666175"></a>

## AMassSpawner::PostRegisterAllComponents

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 31 · prototype

```
UE_API void AMassSpawner::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0666.md#sym-665921)

<a id="sym-666176"></a>

## AMassSpawner::BeginDestroy

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 32 · prototype

```
UE_API void AMassSpawner::BeginDestroy()
```

[Разбор связанной реализации](symbols-0666.md#sym-665923)

<a id="sym-666177"></a>

## AMassSpawner::DEBUG_Spawn

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 37 · prototype

```
UE_API void AMassSpawner::DEBUG_Spawn()
```

[Разбор связанной реализации](symbols-0666.md#sym-665928)

<a id="sym-666178"></a>

## AMassSpawner::DEBUG_Clear

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 41 · prototype

```
UE_API void AMassSpawner::DEBUG_Clear()
```

[Разбор связанной реализации](symbols-0666.md#sym-665929)

Комментарий исходника

```
Remove all the entities
```

<a id="sym-666179"></a>

## AMassSpawner::PostEditChangeProperty

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 46 · prototype

```
UE_API void AMassSpawner::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0666.md#sym-665927)

<a id="sym-666180"></a>

## AMassSpawner::RegisterEntityTemplates

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 49 · prototype

```
UE_API void AMassSpawner::RegisterEntityTemplates()
```

[Разбор связанной реализации](symbols-0666.md#sym-665930)

<a id="sym-666181"></a>

## AMassSpawner::DoSpawning

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 56 · prototype

```
UE_API void AMassSpawner::DoSpawning()
```

[Разбор связанной реализации](symbols-0666.md#sym-665931)

Комментарий исходника

```
Starts the spawning of all the agent types of this spawner
```

<a id="sym-666182"></a>

## AMassSpawner::DoDespawning

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 62 · prototype

```
UE_API void AMassSpawner::DoDespawning()
```

[Разбор связанной реализации](symbols-0666.md#sym-665938)

Комментарий исходника

```
Despawn all mass agent that was spawned by this spawner
```

<a id="sym-666183"></a>

## AMassSpawner::DoDespawning

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 69 · prototype

```
UE_API void AMassSpawner::DoDespawning(TConstArrayView<FMassEntityHandle> EntitiesToIgnore)
```

[Разбор связанной реализации](symbols-0666.md#sym-665939)

Комментарий исходника

```
Despawn all mass agent that was spawned by this spawner, except EntitiesToIgnore.

Any EntitiesToIgnore previously spawned by this spawner will remain spawned and tracked by this spawner.
```

<a id="sym-666184"></a>

## AMassSpawner::ClearTemplates

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 72 · prototype

```
UE_API void AMassSpawner::ClearTemplates()
```

[Разбор связанной реализации](symbols-0666.md#sym-665943)

<a id="sym-666185"></a>

## AMassSpawner::UnloadConfig

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 75 · prototype

```
UE_API void AMassSpawner::UnloadConfig()
```

[Разбор связанной реализации](symbols-0666.md#sym-665944)

<a id="sym-666186"></a>

## AMassSpawner::DespawnEntity

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 82 · prototype

```
UE_API bool AMassSpawner::DespawnEntity(const FMassEntityHandle Entity)
```

[Разбор связанной реализации](symbols-0666.md#sym-665940)

Комментарий исходника

```
If given entity has been spawned by this MassSpawner instance then it will get destroyed and all the book keeping 
updated. Otherwise the call has no effect.
@return true if the entity got removed. False otherwise.
```

<a id="sym-666187"></a>

## AMassSpawner::ScaleSpawningCount

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 89 · function

```
void AMassSpawner::ScaleSpawningCount(float Scale)
```

Выполняет присваивание SpawningCountScale из Scale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–89

```
89 Записывает в SpawningCountScale значение Scale
```

<a id="sym-666188"></a>

## AMassSpawner::GetCount

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 92 · prototype

```
UE_API int32 AMassSpawner::GetCount() const
```

[Разбор связанной реализации](symbols-0666.md#sym-665941)

<a id="sym-666189"></a>

## AMassSpawner::GetSpawningCountScale

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 95 · prototype

```
UE_API float AMassSpawner::GetSpawningCountScale() const
```

[Разбор связанной реализации](symbols-0666.md#sym-665942)

<a id="sym-666190"></a>

## AMassSpawner::OnPostWorldInit

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 106 · prototype

```
UE_API void AMassSpawner::OnPostWorldInit(UWorld * World,const UWorld::InitializationValues)
```

[Разбор связанной реализации](symbols-0666.md#sym-665922)

<a id="sym-666191"></a>

## AMassSpawner::SpawnGeneratedEntities

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 107 · prototype

```
UE_API void AMassSpawner::SpawnGeneratedEntities(TConstArrayView<FMassEntitySpawnDataGeneratorResult> Results)
```

[Разбор связанной реализации](symbols-0666.md#sym-665937)

<a id="sym-666192"></a>

## AMassSpawner::OnSpawnDataGenerationFinished

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 108 · prototype

```
UE_API void AMassSpawner::OnSpawnDataGenerationFinished(TConstArrayView<FMassEntitySpawnDataGeneratorResult> Results,FMassSpawnDataGenerator * FinishedGenerator)
```

[Разбор связанной реализации](symbols-0666.md#sym-665933)

<a id="sym-666193"></a>

## AMassSpawner::GetSpawnCount

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 110 · prototype

```
UE_API int32 AMassSpawner::GetSpawnCount() const
```

[Разбор связанной реализации](symbols-0666.md#sym-665934)

<a id="sym-666194"></a>

## AMassSpawner::GetPostSpawnProcessor

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawner.h, строка 111 · prototype

```
UE_API UMassProcessor * AMassSpawner::GetPostSpawnProcessor(TSubclassOf<UMassProcessor> ProcessorClass)
```

[Разбор связанной реализации](symbols-0666.md#sym-665935)

<a id="sym-666195"></a>

## UMassSpawnerSubsystem::UMassSpawnerSubsystem

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawnerSubsystem.h, строка 24 · prototype

```
UMassSpawnerSubsystem::UMassSpawnerSubsystem()
```

[Разбор связанной реализации](symbols-0666.md#sym-665950)

<a id="sym-666196"></a>

## UMassSpawnerSubsystem::SpawnEntities

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawnerSubsystem.h, строка 33 · prototype

```
TSharedPtr<FMassEntityManager::FEntityCreationContext> UMassSpawnerSubsystem::SpawnEntities(const FMassEntityTemplate & EntityTemplate,const uint32 NumberToSpawn,TArray<FMassEntityHandle> & OutEntities)
```

[Разбор связанной реализации](symbols-0666.md#sym-665953)

Комментарий исходника

```
Spawns entities of the kind described by the given EntityTemplate. The spawned entities are fully initialized
 meaning the EntityTemplate.InitializationPipeline gets run for all spawned entities.
 @param EntityTemplate template to use for spawning entities
 @param NumberToSpawn number of entities to spawn
 @param OutEntities where the IDs of created entities get added. Note that the contents of OutEntities get overridden by the function.
 @return shared pointer to the entity creation context, that, one released, will cause all the accumulated observers and commands executed
```

<a id="sym-666197"></a>

## UMassSpawnerSubsystem::SpawnEntities

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawnerSubsystem.h, строка 35 · prototype

```
TSharedPtr<FMassEntityManager::FEntityCreationContext> UMassSpawnerSubsystem::SpawnEntities(FMassEntityTemplateID TemplateID,const uint32 NumberToSpawn,FConstStructView SpawnData,TSubclassOf<UMassProcessor> InitializerClass,TArray<FMassEntityHandle> & OutEntities)
```

[Разбор связанной реализации](symbols-0666.md#sym-665954)

<a id="sym-666198"></a>

## UMassSpawnerSubsystem::DestroyEntities

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawnerSubsystem.h, строка 37 · prototype

```
void UMassSpawnerSubsystem::DestroyEntities(TConstArrayView<FMassEntityHandle> Entities)
```

[Разбор связанной реализации](symbols-0666.md#sym-665955)

<a id="sym-666199"></a>

## UMassSpawnerSubsystem::GetTemplateRegistryInstance

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawnerSubsystem.h, строка 39 · function

```
const FMassEntityTemplateRegistry & UMassSpawnerSubsystem::GetTemplateRegistryInstance() const
```

Границы Ctags · строки 39–39

```
39 Возвращает TemplateRegistryInstance
```

<a id="sym-666200"></a>

## UMassSpawnerSubsystem::GetMutableTemplateRegistryInstance

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawnerSubsystem.h, строка 40 · function

```
FMassEntityTemplateRegistry & UMassSpawnerSubsystem::GetMutableTemplateRegistryInstance()
```

Границы Ctags · строки 40–40

```
40 Возвращает TemplateRegistryInstance
```

<a id="sym-666201"></a>

## UMassSpawnerSubsystem::GetMassEntityTemplate

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawnerSubsystem.h, строка 42 · prototype

```
const FMassEntityTemplate * UMassSpawnerSubsystem::GetMassEntityTemplate(FMassEntityTemplateID TemplateID) const
```

[Разбор связанной реализации](symbols-0666.md#sym-665959)

<a id="sym-666202"></a>

## UMassSpawnerSubsystem::GetEntityManagerChecked

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawnerSubsystem.h, строка 44 · function

```
FMassEntityManager & UMassSpawnerSubsystem::GetEntityManagerChecked()
```

Границы Ctags · строки 44–48

```
46 Вызывает check(EntityManager.IsValid())
47 Возвращает *EntityManager.Get()
```

<a id="sym-666203"></a>

## UMassSpawnerSubsystem::Initialize

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawnerSubsystem.h, строка 52 · prototype

```
void UMassSpawnerSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0666.md#sym-665951)

Комментарий исходника

```
UWorldSubsystem BEGIN
```

<a id="sym-666204"></a>

## UMassSpawnerSubsystem::Deinitialize

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawnerSubsystem.h, строка 53 · prototype

```
void UMassSpawnerSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0666.md#sym-665952)

<a id="sym-666205"></a>

## UMassSpawnerSubsystem::DoSpawning

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawnerSubsystem.h, строка 56 · prototype

```
TSharedPtr<FMassEntityManager::FEntityCreationContext> UMassSpawnerSubsystem::DoSpawning(const FMassEntityTemplate & EntityTemplate,const int32 NumToSpawn,FConstStructView SpawnData,TSubclassOf<UMassProcessor> InitializerClass,TArray<FMassEntityHandle> & OutEntities)
```

[Разбор связанной реализации](symbols-0666.md#sym-665958)

<a id="sym-666206"></a>

## UMassSpawnerSubsystem::GetSpawnDataInitializer

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawnerSubsystem.h, строка 58 · prototype

```
UMassProcessor * UMassSpawnerSubsystem::GetSpawnDataInitializer(TSubclassOf<UMassProcessor> InitializerClass)
```

[Разбор связанной реализации](symbols-0666.md#sym-665956)

<a id="sym-666207"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawnerTypes.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMassSpawner,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-666208"></a>

## UE::MassSpawner::HashTraits

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawnerTypes.h, строка 20 · prototype

```
uint32 UE::MassSpawner::HashTraits(TConstArrayView<UMassEntityTraitBase * > CombinedTraits)
```

[Разбор связанной реализации](symbols-0666.md#sym-665960)

<a id="sym-666209"></a>

## FMassTransformsSpawnData::FMassTransformsSpawnData

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawnerTypes.h, строка 28 · function

```
FMassTransformsSpawnData::FMassTransformsSpawnData()
```

AST · строки 28–30

```
29 Инициализирует — : bRandomize(true)
30 Пустое тело функции.
```

<a id="sym-666210"></a>

## FMassSpawnedEntityType::IsLoaded

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawnerTypes.h, строка 61 · function

```
bool FMassSpawnedEntityType::IsLoaded() const
```

Результат определяет оператор != для левого операнда EntityConfigPtr и правого операнда nullptr.

AST · строки 61–61

```
61 Возвращает EntityConfigPtr != nullptr
```

<a id="sym-666211"></a>

## FMassSpawnedEntityType::UnloadEntityConfig

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawnerTypes.h, строка 63 · function

```
void FMassSpawnedEntityType::UnloadEntityConfig()
```

AST · строки 63–67

```
65 Записывает в EntityConfigPtr значение nullptr
66 Вызывает EntityConfig.ResetWeakPtr()
```

<a id="sym-666212"></a>

## FMassSpawnedEntityType::GetEntityConfig

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawnerTypes.h, строка 69 · prototype

```
const UMassEntityConfigAsset * FMassSpawnedEntityType::GetEntityConfig() const
```

[Разбор связанной реализации](symbols-0666.md#sym-665962)

<a id="sym-666213"></a>

## FMassSpawnedEntityType::GetEntityConfig

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassSpawnerTypes.h, строка 70 · prototype

```
UMassEntityConfigAsset * FMassSpawnedEntityType::GetEntityConfig()
```

[Разбор связанной реализации](symbols-0666.md#sym-665963)

<a id="sym-666214"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassTranslator.h, строка 21 · prototype

```
ENUM_CLASS_FLAGS(EMassTranslationDirection)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-666215"></a>

## UMassTranslator::UMassTranslator

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassTranslator.h, строка 34 · prototype

```
UE_API UMassTranslator::UMassTranslator()
```

[Разбор связанной реализации](symbols-0666.md#sym-665964)

<a id="sym-666216"></a>

## UMassTranslator::AppendRequiredTags

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassTranslator.h, строка 43 · function

```
void UMassTranslator::AppendRequiredTags(FMassTagBitSet & InOutTags) const
```

AST · строки 43–46

```
45 Обновляет InOutTags операцией += с RequiredTags
```

<a id="sym-666217"></a>

## UMassTranslator::GetRequiredTags

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassTranslator.h, строка 48 · function

```
FMassTagBitSet UMassTranslator::GetRequiredTags() const
```

AST · строки 48–51

```
50 Возвращает RequiredTags
```

<a id="sym-666218"></a>

## UMassTranslator::AddRequiredTagsToQuery

Plugins/Runtime/MassGameplay/Source/MassSpawner/Public/MassTranslator.h, строка 54 · prototype

```
UE_API void UMassTranslator::AddRequiredTagsToQuery(FMassEntityQuery & EntityQuery)
```

[Разбор связанной реализации](symbols-0666.md#sym-665965)

<a id="sym-666219"></a>

## UAddPrimitiveToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 44 · function

```
bool UAddPrimitiveToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–47

```
46 Возвращает true
```

<a id="sym-666220"></a>

## UAddPrimitiveToolBuilder::BuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 49 · function

```
UInteractiveTool * UAddPrimitiveToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 49–89

```
51 Объявляет — UAddPrimitiveTool* NewTool = nullptr;
52 Выбор ветви — switch (ShapeType)
54   Ветка EMakeMeshShapeType::Box
55     Записывает в NewTool значение NewObject<UAddBoxPrimitiveTool>(SceneState.ToolManager)
56     Выходит из ближайшего цикла или switch — break;
57   Ветка EMakeMeshShapeType::Cylinder
58     Записывает в NewTool значение NewObject<UAddCylinderPrimitiveTool>(SceneState.ToolManager)
59     Выходит из ближайшего цикла или switch — break;
60   Ветка EMakeMeshShapeType::Cone
61     Записывает в NewTool значение NewObject<UAddConePrimitiveTool>(SceneState.ToolManager)
62     Выходит из ближайшего цикла или switch — break;
63   Ветка EMakeMeshShapeType::Arrow
64     Записывает в NewTool значение NewObject<UAddArrowPrimitiveTool>(SceneState.ToolManager)
65     Выходит из ближайшего цикла или switch — break;
66   Ветка EMakeMeshShapeType::Rectangle
67     Записывает в NewTool значение NewObject<UAddRectanglePrimitiveTool>(SceneState.ToolManager)
68     Выходит из ближайшего цикла или switch — break;
69   Ветка EMakeMeshShapeType::Disc
70     Записывает в NewTool значение NewObject<UAddDiscPrimitiveTool>(SceneState.ToolManager)
71     Выходит из ближайшего цикла или switch — break;
72   Ветка EMakeMeshShapeType::Torus
73     Записывает в NewTool значение NewObject<UAddTorusPrimitiveTool>(SceneState.ToolManager)
74     Выходит из ближайшего цикла или switch — break;
75   Ветка EMakeMeshShapeType::Sphere
76     Записывает в NewTool значение NewObject<UAddSpherePrimitiveTool>(SceneState.ToolManager)
77     Выходит из ближайшего цикла или switch — break;
78   Ветка EMakeMeshShapeType::Stairs
79     Записывает в NewTool значение NewObject<UAddStairsPrimitiveTool>(SceneState.ToolManager)
80     Выходит из ближайшего цикла или switch — break;
81   Ветка EMakeMeshShapeType::Capsule
82     Записывает в NewTool значение NewObject<UAddCapsulePrimitiveTool>(SceneState.ToolManager)
83     Выходит из ближайшего цикла или switch — break;
84   Ветка default
85     Выходит из ближайшего цикла или switch — break;
87 Вызывает NewTool->SetWorld(SceneState.World)
88 Возвращает NewTool
```

<a id="sym-666221"></a>

## UAddPrimitiveTool::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 91 · function

```
void UAddPrimitiveTool::SetWorld(UWorld * World)
```

Выполняет присваивание this->TargetWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–94

```
93 Записывает в this->TargetWorld значение World
```

<a id="sym-666222"></a>

## UAddPrimitiveTool::UAddPrimitiveTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 96 · function

```
UAddPrimitiveTool::UAddPrimitiveTool(const FObjectInitializer &)
```

AST · строки 96–101

```
98 Записывает в ShapeSettings значение CreateDefaultSubobject<UProceduralShapeToolProperties>(TEXT("ShapeSettings"))
100 Вызывает ShapeSettings->ClearFlags(RF_Transactional)
```

<a id="sym-666223"></a>

## UAddPrimitiveTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 103 · function

```
bool UAddPrimitiveTool::CanAccept() const
```

Результат определяет оператор == для левого операнда CurrentState и правого операнда EState::AdjustingSettings.

AST · строки 103–106

```
105 Возвращает CurrentState == EState::AdjustingSettings
```

<a id="sym-666224"></a>

## UAddPrimitiveTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 108 · function

```
void UAddPrimitiveTool::Setup()
```

AST · строки 108–158

```
110 Вызывает USingleClickTool::Setup()
112 Объявляет — UMouseHoverBehavior* HoverBehavior = NewObject<UMouseHoverBehavior>(this);
113 Вызывает HoverBehavior->Initialize(this)
114 Вызывает AddInputBehavior(HoverBehavior)
116 Записывает в OutputTypeProperties значение NewObject<UCreateMeshObjectTypeProperties>(this)
117 Вызывает OutputTypeProperties->RestoreProperties(this)
118 Вызывает OutputTypeProperties->InitializeDefault()
119 Вызывает OutputTypeProperties->WatchProperty(OutputTypeProperties->OutputType, [this](FString) { OutputTypeProperties->UpdatePropertyVisibility(); })
120 Вызывает AddToolPropertySource(OutputTypeProperties)
122 Вызывает AddToolPropertySource(ShapeSettings)
124 Вызывает ShapeSettings->WatchProperty(ShapeSettings->TargetSurface, [this](EMakeMeshPlacementType){UpdateTargetSurface();})
125 Записывает в ShapeSettings->PolygroupMode значение GetDefaultPolygroupMode()
126 Вызывает ShapeSettings->RestoreProperties(this)
128 Записывает в MaterialProperties значение NewObject<UNewMeshMaterialProperties>(this)
129 Вызывает AddToolPropertySource(MaterialProperties)
130 Вызывает MaterialProperties->RestoreProperties(this)
133 Записывает в PreviewMesh значение NewObject<UPreviewMesh>(this)
134 Вызывает PreviewMesh->CreateInWorld(TargetWorld, FTransform::Identity)
135 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(PreviewMesh, nullptr)
136 Вызывает PreviewMesh->SetVisible(false)
137 Вызывает PreviewMesh->SetMaterial(MaterialProperties->Material.Get())
138 Вызывает PreviewMesh->EnableWireframe(MaterialProperties->bShowWireframe)
140 Объявляет — UTransformProxy* TransformProxy = NewObject<UTransformProxy>(this);
141 Вызывает TransformProxy->OnTransformChanged.AddWeakLambda(this, [this](UTransformProxy*, FTransform NewTransform) { PreviewMesh->SetTransform(NewTransform); })
148 Записывает в Gizmo значение UE::TransformGizmoUtil::CreateCustomTransformGizmo(GetToolManager(), ETransformGizmoSubElements::StandardTranslateRotate, this)
150 Вызывает Gizmo->SetActiveTarget(TransformProxy, GetToolManager())
152 Записывает в DragAlignmentMechanic значение NewObject<UDragAlignmentMechanic>(this)
153 Вызывает DragAlignmentMechanic->Setup(this)
154 Вызывает DragAlignmentMechanic->AddToGizmo(Gizmo)
156 Вызывает UpdatePreviewMesh()
157 Вызывает SetState(EState::PlacingPrimitive)
```

<a id="sym-666225"></a>

## UAddPrimitiveTool::Setup::__anon23429c550102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 119 · function

```
UAddPrimitiveTool::Setup::__anon23429c550102(FString)
```

Лямбда AST · строки 119–119

```
119 Захват лямбды — [this]
119 Вызывает OutputTypeProperties->UpdatePropertyVisibility()
```

<a id="sym-666226"></a>

## UAddPrimitiveTool::Setup::__anon23429c550202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 124 · function

```
UAddPrimitiveTool::Setup::__anon23429c550202(EMakeMeshPlacementType)
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — [this]
124 Вызывает UpdateTargetSurface()
```

<a id="sym-666227"></a>

## UAddPrimitiveTool::Setup::__anon23429c550302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 142 · function

```
UAddPrimitiveTool::Setup::__anon23429c550302(UTransformProxy*, FTransform NewTransform)
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [this]
143 Вызывает PreviewMesh->SetTransform(NewTransform)
```

<a id="sym-666228"></a>

## UAddPrimitiveTool::SetState

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 160 · function

```
void UAddPrimitiveTool::SetState(EState NewState)
```

AST · строки 160–184

```
162 Записывает в CurrentState значение NewState
164 Объявляет — bool bGizmoActive = (CurrentState == EState::AdjustingSettings);
165 Вызывает Gizmo->SetVisibility(bGizmoActive && ShapeSettings->bShowGizmo)
166 Записывает в ShapeSettings->bShowGizmoOptions значение bGizmoActive
167 Вызывает NotifyOfPropertyChangeByTool(ShapeSettings)
169 Если (CurrentState == EState::PlacingPrimitive)
171   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartAddPrimitiveTool", "This Tool creates new shapes. Click in the scene to choose initial placement of mesh."), EToolMessageLevel::UserNotification)
175 Иначе
178   Вызывает Gizmo->ReinitializeGizmoTransform(PreviewMesh->GetTransform())
180   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartAddPrimitiveTool2", "Alter shape settings in the detail panel or modify placement with gizmo, then accept the tool."), EToolMessageLevel::UserNotification)
```

<a id="sym-666229"></a>

## UAddPrimitiveTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 187 · function

```
void UAddPrimitiveTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 187–206

```
189 Если (ShutdownType == EToolShutdownType::Accept)
191   Вызывает GenerateAsset()
194 Вызывает DragAlignmentMechanic->Shutdown()
195 Записывает в DragAlignmentMechanic значение nullptr
196 Вызывает GetToolManager()->GetPairedGizmoManager()->DestroyAllGizmosByOwner(this)
197 Записывает в Gizmo значение nullptr
199 Вызывает PreviewMesh->SetVisible(false)
200 Вызывает PreviewMesh->Disconnect()
201 Записывает в PreviewMesh значение nullptr
203 Вызывает OutputTypeProperties->SaveProperties(this)
204 Вызывает ShapeSettings->SaveProperties(this)
205 Вызывает MaterialProperties->SaveProperties(this)
```

<a id="sym-666230"></a>

## UAddPrimitiveTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 209 · function

```
void UAddPrimitiveTool::Render(IToolsContextRenderAPI * RenderAPI)
```

Передаёт управление DragAlignmentMechanic->Render с аргументами RenderAPI. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает DragAlignmentMechanic->Render(RenderAPI)
```

<a id="sym-666231"></a>

## UAddPrimitiveTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 216 · function

```
void UAddPrimitiveTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 216–232

```
221 Если (PreviewMesh)
223   Вызывает PreviewMesh->EnableWireframe(MaterialProperties->bShowWireframe)
224   Вызывает PreviewMesh->SetMaterial(MaterialProperties->Material.Get())
225   Вызывает UpdatePreviewMesh()
228 Если (Gizmo)
230   Вызывает Gizmo->SetVisibility(CurrentState == EState::AdjustingSettings && ShapeSettings->bShowGizmo)
```

<a id="sym-666232"></a>

## UAddPrimitiveTool::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 237 · function

```
FInputRayHit UAddPrimitiveTool::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 237–242

```
239 Объявляет — FInputRayHit Result(0);
240 Записывает в Result.bHit значение (CurrentState == EState::PlacingPrimitive)
241 Возвращает Result
```

<a id="sym-666233"></a>

## UAddPrimitiveTool::OnBeginHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 244 · function

```
void UAddPrimitiveTool::OnBeginHover(const FInputDeviceRay & DevicePos)
```

Передаёт управление UpdatePreviewPosition с аргументами DevicePos. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает UpdatePreviewPosition(DevicePos)
```

<a id="sym-666234"></a>

## UAddPrimitiveTool::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 249 · function

```
bool UAddPrimitiveTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 249–253

```
251 Вызывает UpdatePreviewPosition(DevicePos)
252 Возвращает true
```

<a id="sym-666235"></a>

## UAddPrimitiveTool::OnEndHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 255 · function

```
void UAddPrimitiveTool::OnEndHover()
```

AST · строки 255–258

```
256 Пустое тело функции.
```

<a id="sym-666236"></a>

## UAddPrimitiveTool::UpdatePreviewPosition

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 262 · function

```
void UAddPrimitiveTool::UpdatePreviewPosition(const FInputDeviceRay & DeviceClickPos)
```

AST · строки 262–344

```
264 Объявляет — FRay ClickPosWorldRay = DeviceClickPos.WorldRay;
267 Объявляет — bool bHit = false;
269 Объявляет — auto RaycastPlaneWithFallback = [](const FVector3d& Origin, const FVector3d& Direction, const FPlane& Plane, double FallbackDistance = 1000) -> FVector3d { double IntersectTime = FMath::RayPlaneIntersectionParam(Origin, Direction, Plane); if (IntersectTime < 0 || !FMath::IsFinite(IntersectTime)) { IntersectTime = FallbackDistance; } return Origin + Direction * IntersectTime; };
279 Объявляет — FPlane DrawPlane(FVector::ZeroVector, FVector(0, 0, 1));
280 Если (ShapeSettings->TargetSurface == EMakeMeshPlacementType::GroundPlane)
282   Объявляет — FVector3d DrawPlanePos = RaycastPlaneWithFallback(ClickPosWorldRay.Origin, ClickPosWorldRay.Direction, DrawPlane);
283   Записывает в bHit значение true
284   Записывает в ShapeFrame значение FFrame3d(DrawPlanePos)
286 Иначе
286   Если (ShapeSettings->TargetSurface == EMakeMeshPlacementType::OnScene)
289     Объявляет — FHitResult Result;
290     Записывает в bHit значение ToolSceneQueriesUtil::FindNearestVisibleObjectHit(this, Result, ClickPosWorldRay)
291     Если (bHit)
293       Объявляет — FVector3d Normal = (FVector3d)Result.ImpactNormal;
294       Если (!ShapeSettings->bAlignToNormal)
296         Записывает в Normal значение FVector3d::UnitZ()
298       Записывает в ShapeFrame значение FFrame3d((FVector3d)Result.ImpactPoint, Normal)
299       Вызывает ShapeFrame.ConstrainedAlignPerpAxes()
301     Иначе
304       Объявляет — FVector3d DrawPlanePos = RaycastPlaneWithFallback(ClickPosWorldRay.Origin, ClickPosWorldRay.Direction, DrawPlane);
305       Записывает в bHit значение true
306       Записывает в ShapeFrame значение FFrame3d(DrawPlanePos)
309   Иначе
311     Записывает в bHit значение true
312     Записывает в ShapeFrame значение FFrame3d()
316 Объявляет — USceneSnappingManager* SnapManager = USceneSnappingManager::Find(GetToolManager());
317 Если (SnapManager)
319   Объявляет — FSceneSnapQueryRequest Request;
320   Записывает в Request.RequestType значение ESceneSnapQueryType::Position
321   Записывает в Request.TargetTypes значение ESceneSnapQueryTargetType::Grid
322   Записывает в Request.Position значение (FVector)ShapeFrame.Origin
323   Объявляет — TArray<FSceneSnapQueryResult> Results;
324   Если (SnapManager->ExecuteSceneSnapQuery(Request, Results))
326     Записывает в ShapeFrame.Origin значение (FVector3d)Results[0].Position
330 Если (ShapeSettings->Rotation != 0)
332   Вызывает ShapeFrame.Rotate(FQuaterniond(ShapeFrame.Z(), ShapeSettings->Rotation, true))
335 Если (bHit)
337   Вызывает PreviewMesh->SetVisible(true)
338   Вызывает PreviewMesh->SetTransform(ShapeFrame.ToFTransform())
340 Иначе
342   Вызывает PreviewMesh->SetVisible(false)
```

<a id="sym-666237"></a>

## UAddPrimitiveTool::UpdatePreviewPosition::__anon23429c550402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 270 · function

```
FVector3d UAddPrimitiveTool::UpdatePreviewPosition::__anon23429c550402(const FVector3d& Origin, const FVector3d& Direction, const FPlane& Plane, double FallbackDistance = 1000)
```

Лямбда AST · строки 270–277

```
269 Захват лямбды — []
271 Объявляет — double IntersectTime = FMath::RayPlaneIntersectionParam(Origin, Direction, Plane);
272 Если (IntersectTime < 0 || !FMath::IsFinite(IntersectTime))
274   Записывает в IntersectTime значение FallbackDistance
276 Возвращает Origin + Direction * IntersectTime
```

<a id="sym-666238"></a>

## UAddPrimitiveTool::UpdatePreviewMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 346 · function

```
void UAddPrimitiveTool::UpdatePreviewMesh() const
```

AST · строки 346–390

```
348 Объявляет — FDynamicMesh3 NewMesh;
349 Вызывает GenerateMesh( &NewMesh )
351 Если (ShapeSettings->PolygroupMode == EMakeMeshPolygroupMode::PerShape)
353   Вызывает FaceGroupUtil::SetGroupID(NewMesh, 0)
356 Если (MaterialProperties->UVScale != 1.0 || MaterialProperties->bWorldSpaceUVScale)
358   Объявляет — FDynamicMeshEditor Editor(&NewMesh);
359   Объявляет — const float WorldUnitsInMetersFactor = MaterialProperties->bWorldSpaceUVScale ? .01f : 1.0f;
360   Вызывает Editor.RescaleAttributeUVs(MaterialProperties->UVScale * WorldUnitsInMetersFactor, MaterialProperties->bWorldSpaceUVScale)
364 Объявляет — const FAxisAlignedBox3d Bounds = NewMesh.GetBounds(true);
365 Объявляет — FVector3d TargetOrigin = Bounds.Center();
366 Если (!ShouldCenterXY())
368   Записывает в TargetOrigin.X значение TargetOrigin.Y = 0
370 Если (ShapeSettings->PivotLocation == EMakeMeshPivotLocation::Base)
372   Записывает в TargetOrigin.Z значение Bounds.Min.Z
374 Иначе
374   Если (ShapeSettings->PivotLocation == EMakeMeshPivotLocation::Top)
376     Записывает в TargetOrigin.Z значение Bounds.Max.Z
378 Перебор — for (const int Vid : NewMesh.VertexIndicesItr())
380   Объявляет — FVector3d Pos = NewMesh.GetVertex(Vid);
381   Обновляет Pos операцией -= с TargetOrigin
382   Вызывает NewMesh.SetVertex(Vid, Pos)
385 Вызывает PreviewMesh->UpdatePreview(&NewMesh)
387 Вызывает PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
388 Объявляет — const bool CalculateTangentsSuccessful = PreviewMesh->CalculateTangents();
389 Вызывает checkSlow(CalculateTangentsSuccessful)
```

<a id="sym-666239"></a>

## UAddPrimitiveTool::UpdateTargetSurface

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 392 · function

```
void UAddPrimitiveTool::UpdateTargetSurface()
```

AST · строки 392–407

```
394 Если (ShapeSettings->TargetSurface == EMakeMeshPlacementType::AtOrigin)
397   Объявляет — const FInputDeviceRay DefaultRay = FInputDeviceRay();
398   Вызывает UpdatePreviewPosition(DefaultRay)
400   Вызывает SetState(EState::AdjustingSettings)
401   Вызывает GetToolManager()->EmitObjectChange(this, MakeUnique<FStateChange>(PreviewMesh->GetTransform()), LOCTEXT("PlaceMeshTransaction", "Place Mesh"))
403 Иначе
405   Вызывает SetState(EState::PlacingPrimitive)
```

<a id="sym-666240"></a>

## UAddPrimitiveTool::SupportsWorldSpaceFocusBox

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 411 · function

```
bool UAddPrimitiveTool::SupportsWorldSpaceFocusBox()
```

Результат определяет оператор != для левого операнда PreviewMesh и правого операнда nullptr.

AST · строки 411–414

```
413 Возвращает PreviewMesh != nullptr
```

<a id="sym-666241"></a>

## UAddPrimitiveTool::GetWorldSpaceFocusBox

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 416 · function

```
FBox UAddPrimitiveTool::GetWorldSpaceFocusBox()
```

AST · строки 416–426

```
418 Если (PreviewMesh)
420   Если (UPrimitiveComponent* Component = PreviewMesh->GetRootComponent())
422     Возвращает Component->Bounds.GetBox()
425 Возвращает FBox()
```

<a id="sym-666242"></a>

## UAddPrimitiveTool::SupportsWorldSpaceFocusPoint

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 428 · function

```
bool UAddPrimitiveTool::SupportsWorldSpaceFocusPoint()
```

Результат определяет оператор != для левого операнда PreviewMesh и правого операнда nullptr.

AST · строки 428–432

```
430 Возвращает PreviewMesh != nullptr
```

<a id="sym-666243"></a>

## UAddPrimitiveTool::GetWorldSpaceFocusPoint

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 434 · function

```
bool UAddPrimitiveTool::GetWorldSpaceFocusPoint(const FRay & WorldRay,FVector & PointOut)
```

AST · строки 434–446

```
436 Если (PreviewMesh)
438   Объявляет — FHitResult HitResult;
439   Если (PreviewMesh->FindRayIntersection(WorldRay, HitResult))
441     Записывает в PointOut значение HitResult.ImpactPoint
442     Возвращает true
445 Возвращает false
```

<a id="sym-666244"></a>

## UAddPrimitiveTool::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 449 · function

```
FInputRayHit UAddPrimitiveTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 449–454

```
451 Объявляет — FInputRayHit Result(0);
452 Записывает в Result.bHit значение (CurrentState == EState::PlacingPrimitive)
453 Возвращает Result
```

<a id="sym-666245"></a>

## UAddPrimitiveTool::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 456 · function

```
void UAddPrimitiveTool::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 456–467

```
458 Если (!ensure(CurrentState == EState::PlacingPrimitive))
460   Завершает вызов без значения
463 Вызывает UpdatePreviewPosition(ClickPos)
464 Вызывает SetState(EState::AdjustingSettings)
465 Вызывает GetToolManager()->EmitObjectChange(this, MakeUnique<FStateChange>(PreviewMesh->GetTransform()), LOCTEXT("PlaceMeshTransaction", "Place Mesh"))
```

<a id="sym-666246"></a>

## UAddPrimitiveTool::GenerateAsset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 469 · function

```
void UAddPrimitiveTool::GenerateAsset()
```

AST · строки 469–495

```
471 Объявляет — UMaterialInterface* Material = PreviewMesh->GetMaterial();
473 Объявляет — const FDynamicMesh3* CurMesh = PreviewMesh->GetPreviewDynamicMesh();
475 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("AddPrimitiveToolTransactionName", "Add Primitive Tool"))
477 Объявляет — FCreateMeshObjectParams NewMeshObjectParams;
478 Записывает в NewMeshObjectParams.TargetWorld значение TargetWorld
479 Записывает в NewMeshObjectParams.Transform значение PreviewMesh->GetTransform()
480 Записывает в NewMeshObjectParams.BaseName значение AssetName
481 Вызывает NewMeshObjectParams.Materials.Add(Material)
482 Вызывает NewMeshObjectParams.SetMesh(CurMesh)
483 Вызывает OutputTypeProperties->ConfigureCreateMeshObjectParams(NewMeshObjectParams)
484 Объявляет — FCreateMeshObjectResult Result = UE::Modeling::CreateMeshObject(GetToolManager(), MoveTemp(NewMeshObjectParams));
485 Если (Result.IsOK() )
487   Если (Result.NewActor != nullptr)
490     Вызывает ToolSelectionUtil::SetNewActorSelection(GetToolManager(), Result.NewActor)
494 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-666247"></a>

## UAddPrimitiveTool::FStateChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 497 · function

```
void UAddPrimitiveTool::FStateChange::Apply(UObject * Object)
```

Границы Ctags · строки 497–505

```
499 Объявляет — UAddPrimitiveTool* Tool = Cast<UAddPrimitiveTool>(Object);
502 Вызывает Tool->PreviewMesh->SetTransform(MeshTransform)
504 Вызывает Tool->SetState(EState::AdjustingSettings)
```

<a id="sym-666248"></a>

## UAddPrimitiveTool::FStateChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 507 · function

```
void UAddPrimitiveTool::FStateChange::Revert(UObject * Object)
```

Границы Ctags · строки 507–511

```
509 Объявляет — UAddPrimitiveTool* Tool = Cast<UAddPrimitiveTool>(Object);
510 Вызывает Tool->SetState(EState::PlacingPrimitive)
```

<a id="sym-666249"></a>

## UAddBoxPrimitiveTool::UAddBoxPrimitiveTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 514 · function

```
UAddBoxPrimitiveTool::UAddBoxPrimitiveTool(const FObjectInitializer & ObjectInitializer)
```

AST · строки 514–519

```
515 Инициализирует — : Super(ObjectInitializer.SetDefaultSubobjectClass<UProceduralBoxToolProperties>(TEXT("ShapeSettings")))
517 Записывает в AssetName значение TEXT("Box")
518 Вызывает UInteractiveTool::SetToolDisplayName(LOCTEXT("BoxToolName", "Create Box"))
```

<a id="sym-666250"></a>

## UAddBoxPrimitiveTool::GenerateMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 521 · function

```
void UAddBoxPrimitiveTool::GenerateMesh(FDynamicMesh3 * OutMesh) const
```

AST · строки 521–532

```
523 Объявляет — FGridBoxMeshGenerator BoxGen;
524 Объявляет — const UProceduralBoxToolProperties* BoxSettings = Cast<UProceduralBoxToolProperties>(ShapeSettings);
525 Записывает в BoxGen.Box значение UE::Geometry::FOrientedBox3d(FVector3d::Zero(), 0.5*FVector3d(BoxSettings->Depth, BoxSettings->Width, BoxSettings->Height))
526 Записывает в BoxGen.EdgeVertices значение FIndex3i(BoxSettings->DepthSubdivisions + 1, BoxSettings->WidthSubdivisions + 1, BoxSettings->HeightSubdivisions + 1)
529 Записывает в BoxGen.bPolygroupPerQuad значение ShapeSettings->PolygroupMode == EMakeMeshPolygroupMode::PerQuad
530 Вызывает BoxGen.Generate()
531 Вызывает OutMesh->Copy(&BoxGen)
```

<a id="sym-666251"></a>

## UAddRectanglePrimitiveTool::UAddRectanglePrimitiveTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 536 · function

```
UAddRectanglePrimitiveTool::UAddRectanglePrimitiveTool(const FObjectInitializer & ObjectInitializer)
```

AST · строки 536–541

```
537 Инициализирует — : Super(ObjectInitializer.SetDefaultSubobjectClass<UProceduralRectangleToolProperties>(TEXT("ShapeSettings")))
539 Записывает в AssetName значение TEXT("Rectangle")
540 Вызывает UInteractiveTool::SetToolDisplayName(LOCTEXT("RectToolName", "Create Rectangle"))
```

<a id="sym-666252"></a>

## UAddRectanglePrimitiveTool::GenerateMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 543 · function

```
void UAddRectanglePrimitiveTool::GenerateMesh(FDynamicMesh3 * OutMesh) const
```

AST · строки 543–590

```
545 Объявляет — auto* RectangleSettings = Cast<UProceduralRectangleToolProperties>(ShapeSettings);
546 Выбор ветви — switch (RectangleSettings->RectangleType)
548   Ветка EProceduralRectType::Rectangle
550     Объявляет — FRectangleMeshGenerator RectGen;
551     Записывает в RectGen.Width значение RectangleSettings->Depth
552     Записывает в RectGen.Height значение RectangleSettings->Width
553     Записывает в RectGen.WidthVertexCount значение RectangleSettings->DepthSubdivisions + 1
554     Записывает в RectGen.HeightVertexCount значение RectangleSettings->WidthSubdivisions + 1
555     Записывает в RectGen.bSinglePolyGroup значение (ShapeSettings->PolygroupMode != EMakeMeshPolygroupMode::PerQuad)
556     Вызывает RectGen.Generate()
557     Вызывает OutMesh->Copy(&RectGen)
558     Выходит из ближайшего цикла или switch — break;
560   Ветка EProceduralRectType::RoundedRectangle
562     Объявляет — FRoundedRectangleMeshGenerator RectGen;
563     Записывает в RectGen.Width значение RectangleSettings->Depth
564     Записывает в RectGen.Height значение RectangleSettings->Width
565     Записывает в RectGen.Radius значение RectangleSettings->CornerRadius
566     Если (RectangleSettings->bMaintainDimension)
568       Объявляет — constexpr double MinSide = UE_DOUBLE_KINDA_SMALL_NUMBER;
569       Объявляет — constexpr double MinRadius = MinSide * .5;
570       Объявляет — double SmallSide = FMath::Min(RectGen.Width, RectGen.Height);
571       Записывает в RectGen.Radius значение FMath::Clamp(RectGen.Radius, MinRadius, (SmallSide - MinSide) * .5)
572       Записывает в RectGen.Width значение FMath::Max(MinSide, RectGen.Width - RectGen.Radius * 2)
573       Записывает в RectGen.Height значение FMath::Max(MinSide, RectGen.Height - RectGen.Radius * 2)
575       Если (RectGen.Radius != RectangleSettings->CornerRadius)
577         Записывает в RectangleSettings->CornerRadius значение RectGen.Radius
578         Вызывает NotifyOfPropertyChangeByTool(RectangleSettings)
581     Записывает в RectGen.WidthVertexCount значение RectangleSettings->DepthSubdivisions + 1
582     Записывает в RectGen.HeightVertexCount значение RectangleSettings->WidthSubdivisions + 1
583     Записывает в RectGen.bSinglePolyGroup значение (ShapeSettings->PolygroupMode != EMakeMeshPolygroupMode::PerQuad)
584     Записывает в RectGen.AngleSamples значение RectangleSettings->CornerSlices - 1
585     Вызывает RectGen.Generate()
586     Вызывает OutMesh->Copy(&RectGen)
587     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-666253"></a>

## UAddDiscPrimitiveTool::UAddDiscPrimitiveTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 593 · function

```
UAddDiscPrimitiveTool::UAddDiscPrimitiveTool(const FObjectInitializer & ObjectInitializer)
```

AST · строки 593–598

```
594 Инициализирует — : Super(ObjectInitializer.SetDefaultSubobjectClass<UProceduralDiscToolProperties>(TEXT("ShapeSettings")))
596 Записывает в AssetName значение TEXT("Disc")
597 Вызывает UInteractiveTool::SetToolDisplayName(LOCTEXT("DiscToolName", "Create Disc"))
```

<a id="sym-666254"></a>

## UAddDiscPrimitiveTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 600 · function

```
void UAddDiscPrimitiveTool::Setup()
```

AST · строки 600–626

```
602 Вызывает Super::Setup()
607 Объявляет — UProceduralDiscToolProperties* DiscSettings = Cast<UProceduralDiscToolProperties>(ShapeSettings);
609 Объявляет — int32 HoleRadiusWatchID = DiscSettings->WatchProperty(DiscSettings->HoleRadius, [DiscSettings](float HR) { if (DiscSettings->DiscType == EProceduralDiscType::PuncturedDisc) { DiscSettings->HoleRadius = FMath::Min(DiscSettings->Radius, HR); } });
617 Вызывает DiscSettings->WatchProperty(DiscSettings->Radius, [DiscSettings, HoleRadiusWatchID](float R) { if (DiscSettings->DiscType == EProceduralDiscType::PuncturedDisc) { DiscSettings->HoleRadius = FMath::Min(DiscSettings->HoleRadius, R); DiscSettings->SilentUpdateWatcherAtIndex(HoleRadiusWatchID); } })
```

<a id="sym-666255"></a>

## UAddDiscPrimitiveTool::Setup::__anon23429c550502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 611 · function

```
UAddDiscPrimitiveTool::Setup::__anon23429c550502(float HR)
```

Лямбда AST · строки 611–616

```
610 Захват лямбды — [DiscSettings]
612 Если (DiscSettings->DiscType == EProceduralDiscType::PuncturedDisc)
614   Записывает в DiscSettings->HoleRadius значение FMath::Min(DiscSettings->Radius, HR)
```

<a id="sym-666256"></a>

## UAddDiscPrimitiveTool::Setup::__anon23429c550602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 619 · function

```
UAddDiscPrimitiveTool::Setup::__anon23429c550602(float R)
```

Лямбда AST · строки 619–625

```
618 Захват лямбды — [DiscSettings, HoleRadiusWatchID]
620 Если (DiscSettings->DiscType == EProceduralDiscType::PuncturedDisc)
622   Записывает в DiscSettings->HoleRadius значение FMath::Min(DiscSettings->HoleRadius, R)
623   Вызывает DiscSettings->SilentUpdateWatcherAtIndex(HoleRadiusWatchID)
```

<a id="sym-666257"></a>

## UAddDiscPrimitiveTool::GenerateMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 628 · function

```
void UAddDiscPrimitiveTool::GenerateMesh(FDynamicMesh3 * OutMesh) const
```

AST · строки 628–657

```
630 Объявляет — const UProceduralDiscToolProperties* DiscSettings = Cast<UProceduralDiscToolProperties>(ShapeSettings);
631 Выбор ветви — switch (DiscSettings->DiscType)
633   Ветка EProceduralDiscType::Disc
635     Объявляет — FDiscMeshGenerator Gen;
636     Записывает в Gen.Radius значение DiscSettings->Radius
637     Записывает в Gen.AngleSamples значение DiscSettings->RadialSlices
638     Записывает в Gen.RadialSamples значение DiscSettings->RadialSubdivisions
639     Записывает в Gen.bSinglePolygroup значение (ShapeSettings->PolygroupMode != EMakeMeshPolygroupMode::PerQuad)
640     Вызывает Gen.Generate()
641     Вызывает OutMesh->Copy(&Gen)
642     Выходит из ближайшего цикла или switch — break;
644   Ветка EProceduralDiscType::PuncturedDisc
646     Объявляет — FPuncturedDiscMeshGenerator Gen;
647     Записывает в Gen.Radius значение DiscSettings->Radius
648     Записывает в Gen.HoleRadius значение FMath::Min(DiscSettings->HoleRadius, Gen.Radius * .999f)
649     Записывает в Gen.AngleSamples значение DiscSettings->RadialSlices
650     Записывает в Gen.RadialSamples значение DiscSettings->RadialSubdivisions
651     Записывает в Gen.bSinglePolygroup значение (ShapeSettings->PolygroupMode != EMakeMeshPolygroupMode::PerQuad)
652     Вызывает Gen.Generate()
653     Вызывает OutMesh->Copy(&Gen)
654     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-666258"></a>

## UAddTorusPrimitiveTool::UAddTorusPrimitiveTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 661 · function

```
UAddTorusPrimitiveTool::UAddTorusPrimitiveTool(const FObjectInitializer & ObjectInitializer)
```

AST · строки 661–666

```
662 Инициализирует — : Super(ObjectInitializer.SetDefaultSubobjectClass<UProceduralTorusToolProperties>(TEXT("ShapeSettings")))
664 Записывает в AssetName значение TEXT("Torus")
665 Вызывает UInteractiveTool::SetToolDisplayName(LOCTEXT("TorusToolName", "Create Torus"))
```

<a id="sym-666259"></a>

## UAddTorusPrimitiveTool::GenerateMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 668 · function

```
void UAddTorusPrimitiveTool::GenerateMesh(FDynamicMesh3 * OutMesh) const
```

AST · строки 668–684

```
670 Объявляет — FGeneralizedCylinderGenerator Gen;
671 Объявляет — const UProceduralTorusToolProperties* TorusSettings = Cast<UProceduralTorusToolProperties>(ShapeSettings);
672 Записывает в Gen.CrossSection значение FPolygon2d::MakeCircle(TorusSettings->MinorRadius, TorusSettings->MinorSlices)
673 Объявляет — FPolygon2d PathCircle = FPolygon2d::MakeCircle(TorusSettings->MajorRadius, TorusSettings->MajorSlices);
674 Цикл — for (int Idx = 0; Idx < PathCircle.VertexCount(); Idx++)
676   Вызывает Gen.Path.Add( FVector3d(PathCircle[Idx].X, PathCircle[Idx].Y, 0) )
678 Записывает в Gen.bLoop значение true
679 Записывает в Gen.bCapped значение false
680 Записывает в Gen.bPolygroupPerQuad значение ShapeSettings->PolygroupMode == EMakeMeshPolygroupMode::PerQuad
681 Записывает в Gen.InitialFrame значение FFrame3d(Gen.Path[0])
682 Вызывает Gen.Generate()
683 Вызывает OutMesh->Copy(&Gen)
```

<a id="sym-666260"></a>

## UAddCylinderPrimitiveTool::UAddCylinderPrimitiveTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 688 · function

```
UAddCylinderPrimitiveTool::UAddCylinderPrimitiveTool(const FObjectInitializer & ObjectInitializer)
```

AST · строки 688–693

```
689 Инициализирует — : Super(ObjectInitializer.SetDefaultSubobjectClass<UProceduralCylinderToolProperties>(TEXT("ShapeSettings")))
691 Записывает в AssetName значение TEXT("Cylinder")
692 Вызывает UInteractiveTool::SetToolDisplayName(LOCTEXT("CylinderToolName", "Create Cylinder"))
```

<a id="sym-666261"></a>

## UAddCylinderPrimitiveTool::GenerateMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 695 · function

```
void UAddCylinderPrimitiveTool::GenerateMesh(FDynamicMesh3 * OutMesh) const
```

AST · строки 695–707

```
697 Объявляет — FCylinderGenerator CylGen;
698 Объявляет — const UProceduralCylinderToolProperties* CylinderSettings = Cast<UProceduralCylinderToolProperties>(ShapeSettings);
699 Записывает в CylGen.Radius[1] значение CylGen.Radius[0] = CylinderSettings->Radius
700 Записывает в CylGen.Height значение CylinderSettings->Height
701 Записывает в CylGen.AngleSamples значение CylinderSettings->RadialSlices
702 Записывает в CylGen.LengthSamples значение CylinderSettings->HeightSubdivisions - 1
703 Записывает в CylGen.bCapped значение true
704 Записывает в CylGen.bPolygroupPerQuad значение ShapeSettings->PolygroupMode == EMakeMeshPolygroupMode::PerQuad
705 Вызывает CylGen.Generate()
706 Вызывает OutMesh->Copy(&CylGen)
```

<a id="sym-666262"></a>

## UAddCapsulePrimitiveTool::UAddCapsulePrimitiveTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 710 · function

```
UAddCapsulePrimitiveTool::UAddCapsulePrimitiveTool(const FObjectInitializer & ObjectInitializer)
```

AST · строки 710–715

```
711 Инициализирует — : Super(ObjectInitializer.SetDefaultSubobjectClass<UProceduralCapsuleToolProperties>(TEXT("ShapeSettings")))
713 Записывает в AssetName значение TEXT("Capsule")
714 Вызывает UInteractiveTool::SetToolDisplayName(LOCTEXT("CapsuleToolName", "Create Capsule"))
```

<a id="sym-666263"></a>

## UAddCapsulePrimitiveTool::GenerateMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 717 · function

```
void UAddCapsulePrimitiveTool::GenerateMesh(FDynamicMesh3 * OutMesh) const
```

AST · строки 717–729

```
719 Объявляет — FCapsuleGenerator CapGen;
720 Объявляет — const UProceduralCapsuleToolProperties* CapsuleSettings = Cast<UProceduralCapsuleToolProperties>(ShapeSettings);
721 Записывает в CapGen.Radius значение CapsuleSettings->Radius
722 Записывает в CapGen.SegmentLength значение CapsuleSettings->CylinderLength
723 Записывает в CapGen.NumHemisphereArcSteps значение CapsuleSettings->HemisphereSlices
724 Записывает в CapGen.NumCircleSteps значение CapsuleSettings->CylinderSlices
725 Записывает в CapGen.NumSegmentSteps значение CapsuleSettings->CylinderSubdivisions
726 Записывает в CapGen.bPolygroupPerQuad значение ShapeSettings->PolygroupMode == EMakeMeshPolygroupMode::PerQuad
727 Вызывает CapGen.Generate()
728 Вызывает OutMesh->Copy(&CapGen)
```

<a id="sym-666264"></a>

## UAddConePrimitiveTool::UAddConePrimitiveTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 732 · function

```
UAddConePrimitiveTool::UAddConePrimitiveTool(const FObjectInitializer & ObjectInitializer)
```

AST · строки 732–737

```
733 Инициализирует — : Super(ObjectInitializer.SetDefaultSubobjectClass<UProceduralConeToolProperties>(TEXT("ShapeSettings")))
735 Записывает в AssetName значение TEXT("Cone")
736 Вызывает UInteractiveTool::SetToolDisplayName(LOCTEXT("ConeToolName", "Create Cone"))
```

<a id="sym-666265"></a>

## UAddConePrimitiveTool::GenerateMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 739 · function

```
void UAddConePrimitiveTool::GenerateMesh(FDynamicMesh3 * OutMesh) const
```

AST · строки 739–753

```
742 Объявляет — FCylinderGenerator CylGen;
743 Объявляет — const UProceduralConeToolProperties* ConeSettings = Cast<UProceduralConeToolProperties>(ShapeSettings);
744 Записывает в CylGen.Radius[0] значение ConeSettings->Radius
745 Записывает в CylGen.Radius[1] значение .01f
746 Записывает в CylGen.Height значение ConeSettings->Height
747 Записывает в CylGen.AngleSamples значение ConeSettings->RadialSlices
748 Записывает в CylGen.LengthSamples значение ConeSettings->HeightSubdivisions - 1
749 Записывает в CylGen.bCapped значение true
750 Записывает в CylGen.bPolygroupPerQuad значение ShapeSettings->PolygroupMode == EMakeMeshPolygroupMode::PerQuad
751 Вызывает CylGen.Generate()
752 Вызывает OutMesh->Copy(&CylGen)
```

<a id="sym-666266"></a>

## UAddArrowPrimitiveTool::UAddArrowPrimitiveTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 756 · function

```
UAddArrowPrimitiveTool::UAddArrowPrimitiveTool(const FObjectInitializer & ObjectInitializer)
```

AST · строки 756–761

```
757 Инициализирует — : Super(ObjectInitializer.SetDefaultSubobjectClass<UProceduralArrowToolProperties>(TEXT("ShapeSettings")))
759 Записывает в AssetName значение TEXT("Arrow")
760 Вызывает UInteractiveTool::SetToolDisplayName(LOCTEXT("ArrowToolName", "Create Arrow"))
```

<a id="sym-666267"></a>

## UAddArrowPrimitiveTool::GenerateMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 763 · function

```
void UAddArrowPrimitiveTool::GenerateMesh(FDynamicMesh3 * OutMesh) const
```

AST · строки 763–784

```
765 Объявляет — FArrowGenerator ArrowGen;
766 Объявляет — const UProceduralArrowToolProperties* ArrowSettings = Cast<UProceduralArrowToolProperties>(ShapeSettings);
767 Записывает в ArrowGen.StickRadius значение ArrowSettings->ShaftRadius
768 Записывает в ArrowGen.StickLength значение ArrowSettings->ShaftHeight
769 Записывает в ArrowGen.HeadBaseRadius значение ArrowSettings->HeadRadius
770 Записывает в ArrowGen.HeadTipRadius значение .01f
771 Записывает в ArrowGen.HeadLength значение ArrowSettings->HeadHeight
772 Записывает в ArrowGen.AngleSamples значение ArrowSettings->RadialSlices
773 Записывает в ArrowGen.bCapped значение true
774 Записывает в ArrowGen.bPolygroupPerQuad значение ShapeSettings->PolygroupMode == EMakeMeshPolygroupMode::PerQuad
775 Если (ArrowSettings->HeightSubdivisions > 1)
777   Объявляет — const int AdditionalLengthsSamples = ArrowSettings->HeightSubdivisions - 1;
778   Записывает в ArrowGen.AdditionalLengthSamples[0] значение AdditionalLengthsSamples
779   Записывает в ArrowGen.AdditionalLengthSamples[1] значение AdditionalLengthsSamples
780   Записывает в ArrowGen.AdditionalLengthSamples[2] значение AdditionalLengthsSamples
782 Вызывает ArrowGen.Generate()
783 Вызывает OutMesh->Copy(&ArrowGen)
```

<a id="sym-666268"></a>

## UAddSpherePrimitiveTool::UAddSpherePrimitiveTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 788 · function

```
UAddSpherePrimitiveTool::UAddSpherePrimitiveTool(const FObjectInitializer & ObjectInitializer)
```

AST · строки 788–793

```
789 Инициализирует — : Super(ObjectInitializer.SetDefaultSubobjectClass<UProceduralSphereToolProperties>(TEXT("ShapeSettings")))
791 Записывает в AssetName значение TEXT("Sphere")
792 Вызывает UInteractiveTool::SetToolDisplayName(LOCTEXT("SphereToolName", "Create Sphere"))
```

<a id="sym-666269"></a>

## UAddSpherePrimitiveTool::GenerateMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 795 · function

```
void UAddSpherePrimitiveTool::GenerateMesh(FDynamicMesh3 * OutMesh) const
```

AST · строки 795–830

```
797 Объявляет — const UProceduralSphereToolProperties* SphereSettings = Cast<UProceduralSphereToolProperties>(ShapeSettings);
798 Выбор ветви — switch (SphereSettings->SubdivisionType)
800   Ветка EProceduralSphereType::LatLong
802     Объявляет — FSphereGenerator SphereGen;
803     Записывает в SphereGen.Radius значение SphereSettings->Radius
804     Записывает в SphereGen.NumTheta значение SphereSettings->VerticalSlices
805     Записывает в SphereGen.NumPhi значение SphereSettings->HorizontalSlices + 1
809     Записывает в SphereGen.bPolygroupPerQuad значение (ShapeSettings->PolygroupMode != EMakeMeshPolygroupMode::PerShape)
810     Вызывает SphereGen.Generate()
811     Вызывает OutMesh->Copy(&SphereGen)
812     Выходит из ближайшего цикла или switch — break;
814   Ветка EProceduralSphereType::Box
816     Объявляет — FBoxSphereGenerator SphereGen;
817     Записывает в SphereGen.Radius значение SphereSettings->Radius
818     Записывает в SphereGen.Box значение FOrientedBox3d(FVector3d::Zero(), 0.5 * FVector3d(SphereSettings->Subdivisions + 1, SphereSettings->Subdivisions + 1, SphereSettings->Subdivisions + 1))
822     Объявляет — int EdgeNum = SphereSettings->Subdivisions + 1;
823     Записывает в SphereGen.EdgeVertices значение FIndex3i(EdgeNum, EdgeNum, EdgeNum)
824     Записывает в SphereGen.bPolygroupPerQuad значение (ShapeSettings->PolygroupMode == EMakeMeshPolygroupMode::PerQuad)
825     Вызывает SphereGen.Generate()
826     Вызывает OutMesh->Copy(&SphereGen)
827     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-666270"></a>

## UAddStairsPrimitiveTool::UAddStairsPrimitiveTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 834 · function

```
UAddStairsPrimitiveTool::UAddStairsPrimitiveTool(const FObjectInitializer & ObjectInitializer)
```

AST · строки 834–839

```
835 Инициализирует — : Super(ObjectInitializer.SetDefaultSubobjectClass<UProceduralStairsToolProperties>(TEXT("ShapeSettings")))
837 Записывает в AssetName значение TEXT("Stairs")
838 Вызывает UInteractiveTool::SetToolDisplayName(LOCTEXT("StairsToolName", "Create Stairs"))
```

<a id="sym-666271"></a>

## UAddStairsPrimitiveTool::GenerateMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/AddPrimitiveTool.cpp, строка 841 · function

```
void UAddStairsPrimitiveTool::GenerateMesh(FDynamicMesh3 * OutMesh) const
```

AST · строки 841–897

```
843 Объявляет — const UProceduralStairsToolProperties* StairSettings = Cast<UProceduralStairsToolProperties>(ShapeSettings);
844 Выбор ветви — switch (StairSettings->StairsType)
846   Ветка EProceduralStairsType::Linear
848     Объявляет — FLinearStairGenerator StairGen;
849     Записывает в StairGen.StepWidth значение StairSettings->StepWidth
850     Записывает в StairGen.StepHeight значение StairSettings->StepHeight
851     Записывает в StairGen.StepDepth значение StairSettings->StepDepth
852     Записывает в StairGen.NumSteps значение StairSettings->NumSteps
853     Записывает в StairGen.bPolygroupPerQuad значение (ShapeSettings->PolygroupMode == EMakeMeshPolygroupMode::PerQuad)
854     Вызывает StairGen.Generate()
855     Вызывает OutMesh->Copy(&StairGen)
856     Выходит из ближайшего цикла или switch — break;
858   Ветка EProceduralStairsType::Floating
860     Объявляет — FFloatingStairGenerator StairGen;
861     Записывает в StairGen.StepWidth значение StairSettings->StepWidth
862     Записывает в StairGen.StepHeight значение StairSettings->StepHeight
863     Записывает в StairGen.StepDepth значение StairSettings->StepDepth
864     Записывает в StairGen.NumSteps значение StairSettings->NumSteps
865     Записывает в StairGen.bPolygroupPerQuad значение (ShapeSettings->PolygroupMode == EMakeMeshPolygroupMode::PerQuad)
866     Вызывает StairGen.Generate()
867     Вызывает OutMesh->Copy(&StairGen)
868     Выходит из ближайшего цикла или switch — break;
870   Ветка EProceduralStairsType::Curved
872     Объявляет — FCurvedStairGenerator StairGen;
873     Записывает в StairGen.StepWidth значение StairSettings->StepWidth
874     Записывает в StairGen.StepHeight значение StairSettings->StepHeight
875     Записывает в StairGen.NumSteps значение StairSettings->NumSteps
876     Записывает в StairGen.InnerRadius значение StairSettings->InnerRadius
877     Записывает в StairGen.CurveAngle значение StairSettings->CurveAngle
878     Записывает в StairGen.bPolygroupPerQuad значение (ShapeSettings->PolygroupMode == EMakeMeshPolygroupMode::PerQuad)
879     Вызывает StairGen.Generate()
880     Вызывает OutMesh->Copy(&StairGen)
881     Выходит из ближайшего цикла или switch — break;
883   Ветка EProceduralStairsType::Spiral
885     Объявляет — FSpiralStairGenerator StairGen;
886     Записывает в StairGen.StepWidth значение StairSettings->StepWidth
887     Записывает в StairGen.StepHeight значение StairSettings->StepHeight
888     Записывает в StairGen.NumSteps значение StairSettings->NumSteps
889     Записывает в StairGen.InnerRadius значение StairSettings->InnerRadius
890     Записывает в StairGen.CurveAngle значение StairSettings->SpiralAngle
891     Записывает в StairGen.bPolygroupPerQuad значение (ShapeSettings->PolygroupMode == EMakeMeshPolygroupMode::PerQuad)
892     Вызывает StairGen.Generate()
893     Вызывает OutMesh->Copy(&StairGen)
894     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-666272"></a>

## UCSGMeshesTool::EnableTrimMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CSGMeshesTool.cpp, строка 21 · function

```
void UCSGMeshesTool::EnableTrimMode()
```

AST · строки 21–25

```
23 Вызывает check(OriginalDynamicMeshes.Num() == 0)
24 Записывает в bTrimMode значение true
```

<a id="sym-666273"></a>

## UCSGMeshesTool::SetupProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CSGMeshesTool.cpp, строка 27 · function

```
void UCSGMeshesTool::SetupProperties()
```

AST · строки 27–89

```
29 Вызывает Super::SetupProperties()
31 Если (bTrimMode)
33   Записывает в TrimProperties значение NewObject<UTrimMeshesToolProperties>(this)
34   Вызывает TrimProperties->RestoreProperties(this)
35   Вызывает AddToolPropertySource(TrimProperties)
37   Вызывает TrimProperties->WatchProperty(TrimProperties->WhichMesh, [this](ETrimOperation) { UpdateGizmoVisibility(); UpdatePreviewsVisibility(); })
42   Вызывает TrimProperties->WatchProperty(TrimProperties->bShowTrimmingMesh, [this](bool) { UpdatePreviewsVisibility(); })
46   Вызывает TrimProperties->WatchProperty(TrimProperties->ColorOfTrimmingMesh, [this](FLinearColor) { UpdatePreviewsMaterial(); })
50   Вызывает TrimProperties->WatchProperty(TrimProperties->OpacityOfTrimmingMesh, [this](float) { UpdatePreviewsMaterial(); })
55   Вызывает SetToolDisplayName(LOCTEXT("TrimMeshesToolName", "Trim"))
56   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTrimTool", "Trim one mesh with another. Use the transform gizmos to tweak the positions of the input objects (can help to resolve errors/failures)"), EToolMessageLevel::UserNotification)
60 Иначе
62   Записывает в CSGProperties значение NewObject<UCSGMeshesToolProperties>(this)
63   Вызывает CSGProperties->RestoreProperties(this)
64   Вызывает AddToolPropertySource(CSGProperties)
66   Вызывает CSGProperties->WatchProperty(CSGProperties->Operation, [this](ECSGOperation) { UpdateGizmoVisibility(); UpdatePreviewsVisibility(); })
71   Вызывает CSGProperties->WatchProperty(CSGProperties->bShowSubtractedMesh, [this](bool) { UpdatePreviewsVisibility(); })
75   Вызывает CSGProperties->WatchProperty(CSGProperties->SubtractedMeshColor, [this](FLinearColor) { UpdatePreviewsMaterial(); })
79   Вызывает CSGProperties->WatchProperty(CSGProperties->SubtractedMeshOpacity, [this](float) { UpdatePreviewsMaterial(); })
84   Вызывает SetToolDisplayName(LOCTEXT("CSGMeshesToolName", "Mesh Boolean"))
85   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool", "Perform Boolean operations on the input meshes; any interior faces will be removed. Use the transform gizmos to modify the position and orientation of the input objects."), EToolMessageLevel::UserNotification)
```

<a id="sym-666274"></a>

## UCSGMeshesTool::SetupProperties::__anon542774150102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CSGMeshesTool.cpp, строка 38 · function

```
UCSGMeshesTool::SetupProperties::__anon542774150102(ETrimOperation)
```

Лямбда AST · строки 38–41

```
37 Захват лямбды — [this]
39 Вызывает UpdateGizmoVisibility()
40 Вызывает UpdatePreviewsVisibility()
```

<a id="sym-666275"></a>

## UCSGMeshesTool::SetupProperties::__anon542774150202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CSGMeshesTool.cpp, строка 43 · function

```
UCSGMeshesTool::SetupProperties::__anon542774150202(bool)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — [this]
44 Вызывает UpdatePreviewsVisibility()
```

<a id="sym-666276"></a>

## UCSGMeshesTool::SetupProperties::__anon542774150302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CSGMeshesTool.cpp, строка 47 · function

```
UCSGMeshesTool::SetupProperties::__anon542774150302(FLinearColor)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [this]
48 Вызывает UpdatePreviewsMaterial()
```

<a id="sym-666277"></a>

## UCSGMeshesTool::SetupProperties::__anon542774150402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CSGMeshesTool.cpp, строка 51 · function

```
UCSGMeshesTool::SetupProperties::__anon542774150402(float)
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — [this]
52 Вызывает UpdatePreviewsMaterial()
```

<a id="sym-666278"></a>

## UCSGMeshesTool::SetupProperties::__anon542774150502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CSGMeshesTool.cpp, строка 67 · function

```
UCSGMeshesTool::SetupProperties::__anon542774150502(ECSGOperation)
```

Лямбда AST · строки 67–70

```
66 Захват лямбды — [this]
68 Вызывает UpdateGizmoVisibility()
69 Вызывает UpdatePreviewsVisibility()
```

<a id="sym-666279"></a>

## UCSGMeshesTool::SetupProperties::__anon542774150602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CSGMeshesTool.cpp, строка 72 · function

```
UCSGMeshesTool::SetupProperties::__anon542774150602(bool)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — [this]
73 Вызывает UpdatePreviewsVisibility()
```

<a id="sym-666280"></a>

## UCSGMeshesTool::SetupProperties::__anon542774150702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CSGMeshesTool.cpp, строка 76 · function

```
UCSGMeshesTool::SetupProperties::__anon542774150702(FLinearColor)
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — [this]
77 Вызывает UpdatePreviewsMaterial()
```

<a id="sym-666281"></a>

## UCSGMeshesTool::SetupProperties::__anon542774150802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CSGMeshesTool.cpp, строка 80 · function

```
UCSGMeshesTool::SetupProperties::__anon542774150802(float)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [this]
81 Вызывает UpdatePreviewsMaterial()
```

<a id="sym-666282"></a>

## UCSGMeshesTool::UpdatePreviewsMaterial

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CSGMeshesTool.cpp, строка 91 · function

```
void UCSGMeshesTool::UpdatePreviewsMaterial()
```

AST · строки 91–111

```
93 Если (!PreviewsGhostMaterial)
95   Записывает в PreviewsGhostMaterial значение ToolSetupUtil::GetSimpleCustomMaterial(GetToolManager(), FLinearColor::Black, .2f)
97 Объявляет — FLinearColor Color;
98 Объявляет — float Opacity;
99 Если (bTrimMode)
101   Записывает в Color значение TrimProperties->ColorOfTrimmingMesh
102   Записывает в Opacity значение TrimProperties->OpacityOfTrimmingMesh
104 Иначе
106   Записывает в Color значение CSGProperties->SubtractedMeshColor
107   Записывает в Opacity значение CSGProperties->SubtractedMeshOpacity
109 Вызывает PreviewsGhostMaterial->SetVectorParameterValue(TEXT("Color"), Color)
110 Вызывает PreviewsGhostMaterial->SetScalarParameterValue(TEXT("Opacity"), Opacity)
```

<a id="sym-666283"></a>

## UCSGMeshesTool::UpdatePreviewsVisibility

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CSGMeshesTool.cpp, строка 113 · function

```
void UCSGMeshesTool::UpdatePreviewsVisibility()
```

AST · строки 113–135

```
115 Объявляет — int32 ShowPreviewIdx = -1;
116 Если (bTrimMode && TrimProperties->bShowTrimmingMesh)
118   Записывает в ShowPreviewIdx значение TrimProperties->WhichMesh == ETrimOperation::TrimA ? OriginalMeshPreviews.Num() - 1 : 0
120 Иначе
120   Если (!bTrimMode && CSGProperties->bShowSubtractedMesh)
122     Если (CSGProperties->Operation == ECSGOperation::DifferenceAB)
124       Записывает в ShowPreviewIdx значение OriginalMeshPreviews.Num() - 1
126     Иначе
126       Если (CSGProperties->Operation == ECSGOperation::DifferenceBA)
128         Записывает в ShowPreviewIdx значение 0
131 Цикл — for (int32 MeshIdx = 0; MeshIdx < OriginalMeshPreviews.Num(); MeshIdx++)
133   Вызывает OriginalMeshPreviews[MeshIdx]->SetVisible(ShowPreviewIdx == MeshIdx)
```

<a id="sym-666284"></a>

## UCSGMeshesTool::GetHiddenGizmoIndex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CSGMeshesTool.cpp, строка 137 · function

```
int32 UCSGMeshesTool::GetHiddenGizmoIndex() const
```

AST · строки 137–160

```
139 Объявляет — int32 ParentHiddenIndex = Super::GetHiddenGizmoIndex();
140 Если (ParentHiddenIndex != -1)
142   Возвращает ParentHiddenIndex
144 Если (bTrimMode)
146   Возвращает TrimProperties->WhichMesh == ETrimOperation::TrimA ? 0 : 1
148 Иначе
148   Если (CSGProperties->Operation == ECSGOperation::DifferenceAB)
150     Возвращает 0
152   Иначе
152     Если (CSGProperties->Operation == ECSGOperation::DifferenceBA)
154       Возвращает 1
156     Иначе
158       Возвращает -1
```

<a id="sym-666285"></a>

## UCSGMeshesTool::SaveProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CSGMeshesTool.cpp, строка 162 · function

```
void UCSGMeshesTool::SaveProperties()
```

AST · строки 162–173

```
164 Вызывает Super::SaveProperties()
165 Если (bTrimMode)
167   Вызывает TrimProperties->SaveProperties(this)
169 Иначе
171   Вызывает CSGProperties->SaveProperties(this)
```

<a id="sym-666286"></a>

## UCSGMeshesTool::ConvertInputsAndSetPreviewMaterials

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CSGMeshesTool.cpp, строка 176 · function

```
void UCSGMeshesTool::ConvertInputsAndSetPreviewMaterials(bool bSetPreviewMesh)
```

AST · строки 176–251

```
178 Вызывает OriginalDynamicMeshes.SetNum(Targets.Num())
179 Объявляет — FComponentMaterialSet AllMaterialSet;
180 Объявляет — TMap<UMaterialInterface*, int> KnownMaterials;
181 Объявляет — TArray<TArray<int>> MaterialRemap;
181 Вызывает MaterialRemap.SetNum(Targets.Num())
183 Если (bTrimMode || !CSGProperties->bUseFirstMeshMaterials)
185   Цикл — for (int ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
187     Объявляет — const FComponentMaterialSet ComponentMaterialSet = UE::ToolTarget::GetMaterialSet(Targets[ComponentIdx]);
188     Перебор — for (UMaterialInterface* Mat : ComponentMaterialSet.Materials)
190       Объявляет — int* FoundMatIdx = KnownMaterials.Find(Mat);
191       Объявляет — int MatIdx;
192       Если (FoundMatIdx)
194         Записывает в MatIdx значение *FoundMatIdx
196       Иначе
198         Записывает в MatIdx значение AllMaterialSet.Materials.Add(Mat)
199         Вызывает KnownMaterials.Add(Mat, MatIdx)
201       Вызывает MaterialRemap[ComponentIdx].Add(MatIdx)
205 Иначе
207   Записывает в AllMaterialSet значение UE::ToolTarget::GetMaterialSet(Targets[0])
208   Цикл — for (int MatIdx = 0; MatIdx < AllMaterialSet.Materials.Num(); MatIdx++)
210     Вызывает MaterialRemap[0].Add(MatIdx)
212   Цикл — for (int ComponentIdx = 1; ComponentIdx < Targets.Num(); ComponentIdx++)
214     Вызывает MaterialRemap[ComponentIdx].Init(0, Cast<IMaterialProvider>(Targets[ComponentIdx])->GetNumMaterials())
218 Вызывает UpdatePreviewsMaterial()
219 Цикл — for (int ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
221   Записывает в OriginalDynamicMeshes[ComponentIdx] значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>()
222   Записывает в *OriginalDynamicMeshes[ComponentIdx] значение UE::ToolTarget::GetDynamicMeshCopy(Targets[ComponentIdx])
225   Вызывает OriginalDynamicMeshes[ComponentIdx]->EnableAttributes()
226   Вызывает OriginalDynamicMeshes[ComponentIdx]->Attributes()->EnableMaterialID()
227   Объявляет — FDynamicMeshMaterialAttribute* MaterialIDs = OriginalDynamicMeshes[ComponentIdx]->Attributes()->GetMaterialID();
228   Объявляет — int32 NumComponentMaterials = MaterialRemap[ComponentIdx].Num();
230   Если (NumComponentMaterials > 0)
232     Перебор — for (int TID : OriginalDynamicMeshes[ComponentIdx]->TriangleIndicesItr())
234       Объявляет — int32 MID = MaterialIDs->GetValue(TID);
235       Вызывает MaterialIDs->SetValue(TID, MaterialRemap[ComponentIdx][MID >= 0 && MID < NumComponentMaterials ? MID : 0])
239   Если (bSetPreviewMesh)
241     Объявляет — UPreviewMesh* OriginalMeshPreview = OriginalMeshPreviews.Add_GetRef(NewObject<UPreviewMesh>());
242     Вызывает OriginalMeshPreview->CreateInWorld(GetTargetWorld(), (FTransform) UE::ToolTarget::GetLocalToWorldTransform(Targets[ComponentIdx]))
243     Вызывает OriginalMeshPreview->UpdatePreview(OriginalDynamicMeshes[ComponentIdx].Get())
245     Вызывает OriginalMeshPreview->SetMaterial(0, PreviewsGhostMaterial)
246     Вызывает OriginalMeshPreview->SetVisible(false)
247     Вызывает TransformProxies[ComponentIdx]->AddComponent(OriginalMeshPreview->GetRootComponent())
250 Вызывает Preview->ConfigureMaterials(AllMaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()))
```

<a id="sym-666287"></a>

## UCSGMeshesTool::SetPreviewCallbacks

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CSGMeshesTool.cpp, строка 254 · function

```
void UCSGMeshesTool::SetPreviewCallbacks()
```

AST · строки 254–275

```
256 Записывает в DrawnLineSet значение NewObject<ULineSetComponent>(Preview->PreviewMesh->GetRootComponent())
257 Вызывает DrawnLineSet->SetupAttachment(Preview->PreviewMesh->GetRootComponent())
258 Вызывает DrawnLineSet->SetLineMaterial(ToolSetupUtil::GetDefaultLineComponentMaterial(GetToolManager()))
259 Вызывает DrawnLineSet->RegisterComponent()
261 Вызывает Preview->OnOpCompleted.AddLambda( [this](const FDynamicMeshOperator* Op) { const FBooleanMeshesOp* BooleanOp = (const FBooleanMeshesOp*)(Op); CreatedBoundaryEdges = BooleanOp->GetCreatedBoundaryEdges(); } )
268 Вызывает Preview->OnMeshUpdated.AddLambda( [this](const UMeshOpPreviewWithBackgroundCompute*) { GetToolManager()->PostInvalidation(); UpdateVisualization(); } )
```

<a id="sym-666288"></a>

## UCSGMeshesTool::SetPreviewCallbacks::__anon542774150902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CSGMeshesTool.cpp, строка 263 · function

```
UCSGMeshesTool::SetPreviewCallbacks::__anon542774150902(const FDynamicMeshOperator* Op)
```

Лямбда AST · строки 263–266

```
262 Захват лямбды — [this]
264 Объявляет — const FBooleanMeshesOp* BooleanOp = (const FBooleanMeshesOp*)(Op);
265 Записывает в CreatedBoundaryEdges значение BooleanOp->GetCreatedBoundaryEdges()
```

<a id="sym-666289"></a>

## UCSGMeshesTool::SetPreviewCallbacks::__anon542774150a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CSGMeshesTool.cpp, строка 270 · function

```
UCSGMeshesTool::SetPreviewCallbacks::__anon542774150a02(const UMeshOpPreviewWithBackgroundCompute*)
```

Лямбда AST · строки 270–273

```
269 Захват лямбды — [this]
271 Вызывает GetToolManager()->PostInvalidation()
272 Вызывает UpdateVisualization()
```

<a id="sym-666290"></a>

## UCSGMeshesTool::UpdateVisualization

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CSGMeshesTool.cpp, строка 278 · function

```
void UCSGMeshesTool::UpdateVisualization()
```

AST · строки 278–296

```
280 Объявляет — FColor BoundaryEdgeColor(240, 15, 15);
281 Объявляет — float BoundaryEdgeThickness = 2.0;
282 Объявляет — float BoundaryEdgeDepthBias = 2.0f;
284 Объявляет — const FDynamicMesh3* TargetMesh = Preview->PreviewMesh->GetPreviewDynamicMesh();
285 Объявляет — FVector3d A, B;
287 Вызывает DrawnLineSet->Clear()
288 Если (!bTrimMode && CSGProperties->bShowNewBoundaries)
290   Перебор — for (int EID : CreatedBoundaryEdges)
292     Вызывает TargetMesh->GetEdgeV(EID, A, B)
293     Вызывает DrawnLineSet->AddLine((FVector)A, (FVector)B, BoundaryEdgeColor, BoundaryEdgeThickness, BoundaryEdgeDepthBias)
```

<a id="sym-666291"></a>

## UCSGMeshesTool::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CSGMeshesTool.cpp, строка 299 · function

```
TUniquePtr<FDynamicMeshOperator> UCSGMeshesTool::MakeNewOperator()
```

AST · строки 299–331

```
301 Объявляет — TUniquePtr<FBooleanMeshesOp> BooleanOp = MakeUnique<FBooleanMeshesOp>();
303 Записывает в BooleanOp->bTrimMode значение bTrimMode
304 Если (bTrimMode)
306   Записывает в BooleanOp->WindingThreshold значение TrimProperties->WindingThreshold
307   Записывает в BooleanOp->TrimOperation значение TrimProperties->WhichMesh
308   Записывает в BooleanOp->TrimSide значение TrimProperties->TrimSide
309   Записывает в BooleanOp->bAttemptFixHoles значение false
310   Записывает в BooleanOp->bTryCollapseExtraEdges значение false
312 Иначе
314   Записывает в BooleanOp->WindingThreshold значение CSGProperties->WindingThreshold
315   Записывает в BooleanOp->CSGOperation значение CSGProperties->Operation
316   Записывает в BooleanOp->bAttemptFixHoles значение CSGProperties->bTryFixHoles
317   Записывает в BooleanOp->bTryCollapseExtraEdges значение CSGProperties->bTryCollapseEdges
320 Вызывает check(OriginalDynamicMeshes.Num() == 2)
321 Вызывает check(Targets.Num() == 2)
322 Вызывает BooleanOp->Transforms.SetNum(2)
323 Вызывает BooleanOp->Meshes.SetNum(2)
324 Цикл — for (int Idx = 0; Idx < 2; Idx++)
326   Записывает в BooleanOp->Meshes[Idx] значение OriginalDynamicMeshes[Idx]
327   Записывает в BooleanOp->Transforms[Idx] значение TransformProxies[Idx]->GetTransform()
330 Возвращает BooleanOp
```

<a id="sym-666292"></a>

## UCSGMeshesTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CSGMeshesTool.cpp, строка 335 · function

```
void UCSGMeshesTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 335–386

```
337 Если (Property && (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UCSGMeshesToolProperties, bUseFirstMeshMaterials)))
339   Если (!AreAllTargetsValid())
341     Вызывает GetToolManager()->DisplayMessage(LOCTEXT("InvalidTargets", "Target meshes are no longer valid"), EToolMessageLevel::UserWarning)
342     Завершает вызов без значения
344   Вызывает ConvertInputsAndSetPreviewMaterials(false)
345   Вызывает Preview->InvalidateResult()
347 Иначе
347   Если (Property && (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UCSGMeshesToolProperties, bShowNewBoundaries)))
349     Вызывает GetToolManager()->PostInvalidation()
350     Вызывает UpdateVisualization()
352   Иначе
357     Объявляет — bool bVisualUpdate = false;
358     Если (bTrimMode)
360       Записывает в bVisualUpdate значение Property && (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UTrimMeshesToolProperties, bShowTrimmingMesh) || Property->GetFName() == GET_MEMBER_NAME_CHECKED(UTrimMeshesToolProperties, OpacityOfTrimmingMesh) || Property->GetFName() == GET_MEMBER_NAME_CHECKED(UTrimMeshesToolProperties, ColorOfTrimmingMesh) || Property->GetFName() == FName("R") || Property->GetFName() == FName("G") || Property->GetFName() == FName("B") || Property->GetFName() == FName("A"))
368     Иначе
370       Записывает в bVisualUpdate значение Property && (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UCSGMeshesToolProperties, bShowSubtractedMesh) || Property->GetFName() == GET_MEMBER_NAME_CHECKED(UCSGMeshesToolProperties, SubtractedMeshColor) || Property->GetFName() == GET_MEMBER_NAME_CHECKED(UCSGMeshesToolProperties, SubtractedMeshOpacity) || Property->GetFName() == FName("R") || Property->GetFName() == FName("G") || Property->GetFName() == FName("B") || Property->GetFName() == FName("A"))
381     Если (bVisualUpdate == false)
383       Вызывает Super::OnPropertyModified(PropertySet, Property)
```

<a id="sym-666293"></a>

## UCSGMeshesTool::GetCreatedAssetName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CSGMeshesTool.cpp, строка 389 · function

```
FString UCSGMeshesTool::GetCreatedAssetName() const
```

AST · строки 389–399

```
391 Если (bTrimMode)
393   Возвращает TEXT("Trim")
395 Иначе
397   Возвращает TEXT("Boolean")
```

<a id="sym-666294"></a>

## UCSGMeshesTool::GetActionName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CSGMeshesTool.cpp, строка 402 · function

```
FText UCSGMeshesTool::GetActionName() const
```

AST · строки 402–412

```
404 Если (bTrimMode)
406   Возвращает LOCTEXT("TrimActionName", "Trim Meshes")
408 Иначе
410   Возвращает LOCTEXT("BooleanActionName", "Boolean Meshes")
```

<a id="sym-666295"></a>

## UCSGMeshesTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CSGMeshesTool.cpp, строка 416 · function

```
void UCSGMeshesTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 416–426

```
418 Вызывает Super::OnShutdown(ShutdownType)
420 Перебор — for (UPreviewMesh* MeshPreview : OriginalMeshPreviews)
422   Вызывает MeshPreview->SetVisible(false)
423   Вызывает MeshPreview->Disconnect()
424   Записывает в MeshPreview значение nullptr
```

<a id="sym-666296"></a>

## CombineMeshesToolLocals::SetNewMaterialID

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CombineMeshesTool.cpp, строка 35 · function

```
void CombineMeshesToolLocals::SetNewMaterialID(int32 ComponentIdx,FDynamicMeshMaterialAttribute * MatAttrib,int32 TID,TArray<TArray<int32>> & MaterialIDRemaps,TArray<UMaterialInterface * > & AllMaterials)
```

AST · строки 35–66

```
38 Объявляет — int MatID = MatAttrib->GetValue(TID);
39 Если (!ensure(MatID >= 0))
41   Завершает вызов без значения
43 Если (MatID >= MaterialIDRemaps[ComponentIdx].Num())
45   Вызывает UE_LOGF(LogGeometry, Warning, "UCombineMeshesTool: Component %d had at least one material ID (%d) " "that was not in its material list.", ComponentIdx, MatID)
57   Объявляет — int32 NumElementsToAdd = MatID - MaterialIDRemaps[ComponentIdx].Num() + 1;
58   Цикл — for (int32 i = 0; i < NumElementsToAdd; ++i)
60     Вызывает MaterialIDRemaps[ComponentIdx].Add(AllMaterials.Num())
61     Вызывает AllMaterials.Add(nullptr)
63   Вызывает checkSlow(MaterialIDRemaps[ComponentIdx].Num() == MatID + 1)
65 Вызывает MatAttrib->SetValue(TID, MaterialIDRemaps[ComponentIdx][MatID])
```

<a id="sym-666297"></a>

## UCombineMeshesToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CombineMeshesTool.cpp, строка 73 · function

```
bool UCombineMeshesToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 73–78

```
75 Возвращает (bIsDuplicateTool) ? (SceneState.TargetManager->CountSelectedAndTargetable(SceneState, GetTargetRequirements()) == 1) : (SceneState.TargetManager->CountSelectedAndTargetable(SceneState, GetTargetRequirements()) > 1)
```

<a id="sym-666298"></a>

## UCombineMeshesToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CombineMeshesTool.cpp, строка 80 · function

```
UMultiSelectionMeshEditingTool * UCombineMeshesToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 80–85

```
82 Объявляет — UCombineMeshesTool* NewTool = NewObject<UCombineMeshesTool>(SceneState.ToolManager);
83 Вызывает NewTool->SetDuplicateMode(bIsDuplicateTool)
84 Возвращает NewTool
```

<a id="sym-666299"></a>

## UCombineMeshesToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CombineMeshesTool.cpp, строка 87 · function

```
const FToolTargetTypeRequirements & UCombineMeshesToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 87–101

```
89 Объявляет — static FToolTargetTypeRequirements CombineTypeRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshProvider::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass(), UDynamicMeshCommitter::StaticClass() });
95 Объявляет — static FToolTargetTypeRequirements DuplicateTypeRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshProvider::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass() });
100 Возвращает bIsDuplicateTool ? DuplicateTypeRequirements : CombineTypeRequirements
```

<a id="sym-666300"></a>

## UCombineMeshesTool::SetDuplicateMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CombineMeshesTool.cpp, строка 109 · function

```
void UCombineMeshesTool::SetDuplicateMode(bool bDuplicateModeIn)
```

Выполняет присваивание this->bDuplicateMode из bDuplicateModeIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–112

```
111 Записывает в this->bDuplicateMode значение bDuplicateModeIn
```

<a id="sym-666301"></a>

## UCombineMeshesTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CombineMeshesTool.cpp, строка 114 · function

```
void UCombineMeshesTool::Setup()
```

AST · строки 114–176

```
116 Вызывает UInteractiveTool::Setup()
118 Записывает в BasicProperties значение NewObject<UCombineMeshesToolProperties>(this)
119 Вызывает AddToolPropertySource(BasicProperties)
120 Вызывает BasicProperties->RestoreProperties(this)
121 Записывает в BasicProperties->bIsDuplicateMode значение this->bDuplicateMode
123 Записывает в OutputTypeProperties значение NewObject<UCreateMeshObjectTypeProperties>(this)
124 Вызывает OutputTypeProperties->InitializeDefaultWithAuto()
125 Записывает в OutputTypeProperties->OutputType значение UCreateMeshObjectTypeProperties::AutoIdentifier
126 Вызывает OutputTypeProperties->RestoreProperties(this, TEXT("OutputTypeFromInputTool"))
127 Вызывает OutputTypeProperties->WatchProperty(OutputTypeProperties->OutputType, [this](FString) { OutputTypeProperties->UpdatePropertyVisibility(); })
128 Вызывает AddToolPropertySource(OutputTypeProperties)
130 Вызывает BasicProperties->WatchProperty(BasicProperties->OutputWriteTo, [&](EBaseCreateFromSelectedTargetType NewType) { if (NewType == EBaseCreateFromSelectedTargetType::NewObject) { BasicProperties->OutputExistingName = TEXT(""); SetToolPropertySourceEnabled(OutputTypeProperties, true); } else { int32 Index = (BasicProperties->OutputWriteTo == EBaseCreateFromSelectedTargetType::FirstInputObject) ? 0 : Targets.Num() - 1; BasicProperties->OutputExistingName = UE::Modeling::GetComponentAssetBaseName(UE::ToolTarget::GetTargetComponent(Targets[Index]), false); SetToolPropertySourceEnabled(OutputTypeProperties, false); } })
145 Вызывает SetToolPropertySourceEnabled(OutputTypeProperties, BasicProperties->OutputWriteTo == EBaseCreateFromSelectedTargetType::NewObject)
147 Если (bDuplicateMode)
149   Вызывает SetToolDisplayName(LOCTEXT("DuplicateMeshesToolName", "Duplicate"))
150   Записывает в BasicProperties->OutputNewName значение UE::Modeling::GetComponentAssetBaseName(UE::ToolTarget::GetTargetComponent(Targets[0]))
152 Иначе
154   Вызывает SetToolDisplayName(LOCTEXT("CombineMeshesToolName", "Append"))
155   Записывает в BasicProperties->OutputNewName значение FString("Combined")
158 Записывает в HandleSourceProperties значение bDuplicateMode ? static_cast<UOnAcceptHandleSourcesPropertiesBase*>(NewObject<UOnAcceptHandleSourcesPropertiesSingle>(this)) : static_cast<UOnAcceptHandleSourcesPropertiesBase*>(NewObject<UOnAcceptHandleSourcesProperties>(this))
161 Вызывает AddToolPropertySource(HandleSourceProperties)
162 Вызывает HandleSourceProperties->RestoreProperties(this)
164 Если (bDuplicateMode)
166   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartToolDuplicate", "This tool duplicates a single input object to create new objects, and optionally replaces the input object."), EToolMessageLevel::UserNotification)
170 Иначе
172   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartToolCombine", "This tool appends multiple input object to create new objects, and optionally replaces the one of the input objects."), EToolMessageLevel::UserNotification)
```

<a id="sym-666302"></a>

## UCombineMeshesTool::Setup::__anon99fcb3b50102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CombineMeshesTool.cpp, строка 127 · function

```
UCombineMeshesTool::Setup::__anon99fcb3b50102(FString)
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — [this]
127 Вызывает OutputTypeProperties->UpdatePropertyVisibility()
```

<a id="sym-666303"></a>

## UCombineMeshesTool::Setup::__anon99fcb3b50202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CombineMeshesTool.cpp, строка 131 · function

```
UCombineMeshesTool::Setup::__anon99fcb3b50202(EBaseCreateFromSelectedTargetType NewType)
```

Лямбда AST · строки 131–143

```
130 Захват лямбды — [&]
132 Если (NewType == EBaseCreateFromSelectedTargetType::NewObject)
134   Записывает в BasicProperties->OutputExistingName значение TEXT("")
135   Вызывает SetToolPropertySourceEnabled(OutputTypeProperties, true)
137 Иначе
139   Объявляет — int32 Index = (BasicProperties->OutputWriteTo == EBaseCreateFromSelectedTargetType::FirstInputObject) ? 0 : Targets.Num() - 1;
140   Записывает в BasicProperties->OutputExistingName значение UE::Modeling::GetComponentAssetBaseName(UE::ToolTarget::GetTargetComponent(Targets[Index]), false)
141   Вызывает SetToolPropertySourceEnabled(OutputTypeProperties, false)
```

<a id="sym-666304"></a>

## UCombineMeshesTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CombineMeshesTool.cpp, строка 179 · function

```
void UCombineMeshesTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 179–196

```
181 Вызывает BasicProperties->SaveProperties(this)
182 Вызывает OutputTypeProperties->SaveProperties(this, TEXT("OutputTypeFromInputTool"))
183 Вызывает HandleSourceProperties->SaveProperties(this)
185 Если (ShutdownType == EToolShutdownType::Accept)
187   Если (bDuplicateMode || BasicProperties->OutputWriteTo == EBaseCreateFromSelectedTargetType::NewObject)
189     Вызывает CreateNewAsset()
191   Иначе
193     Вызывает UpdateExistingAsset()
```

<a id="sym-666305"></a>

## UCombineMeshesTool::CreateNewAsset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CombineMeshesTool.cpp, строка 199 · function

```
void UCombineMeshesTool::CreateNewAsset()
```

AST · строки 199–383

```
201 Объявляет — using namespace CombineMeshesToolLocals;
205 Объявляет — static FGetMeshParameters GetMeshParams;
206 Записывает в GetMeshParams.bWantMeshTangents значение true
207 Объявляет — TArray<FDynamicMesh3> InputMeshes;
208 Вызывает InputMeshes.Reserve(Targets.Num())
209 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
211   Вызывает InputMeshes.Add(UE::ToolTarget::GetDynamicMeshCopy(Targets[ComponentIdx], GetMeshParams))
214 Вызывает GetToolManager()->BeginUndoTransaction( bDuplicateMode ? LOCTEXT("DuplicateMeshToolTransactionName", "Duplicate Mesh") : LOCTEXT("CombineMeshesToolTransactionName", "Merge Meshes"))
218 Объявляет — FBox Box(ForceInit);
219 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
221   Обновляет Box операцией += с UE::ToolTarget::GetTargetComponent(Targets[ComponentIdx])->Bounds.GetBox()
224 Объявляет — TArray<UMaterialInterface*> AllMaterials;
225 Объявляет — TArray<TArray<int32>> MaterialIDRemaps;
226 Вызывает BuildCombinedMaterialSet(AllMaterials, MaterialIDRemaps)
228 Объявляет — FDynamicMesh3 AccumulateDMesh;
229 Вызывает AccumulateDMesh.EnableTriangleGroups()
230 Вызывает AccumulateDMesh.EnableAttributes()
231 Вызывает AccumulateDMesh.Attributes()->EnableTangents()
232 Вызывает AccumulateDMesh.Attributes()->EnableMaterialID()
233 Вызывает AccumulateDMesh.Attributes()->EnablePrimaryColors()
234 Объявляет — constexpr bool bCenterPivot = false;
235 Объявляет — FVector3d Origin = FVector3d::ZeroVector;
236 Если (bCenterPivot)
239   Записывает в Origin значение Box.GetCenter()
241 Иначе
241   Если (!Targets.IsEmpty())
244     Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
246       Обновляет Origin операцией += с UE::ToolTarget::GetLocalToWorldTransform(Targets[ComponentIdx]).TransformPosition(FVector3d::ZeroVector)
248     Обновляет Origin операцией /= с Targets.Num()
250 Объявляет — FTransform3d AccumToWorld(Origin);
251 Объявляет — FTransform3d ToAccum(-Origin);
253 Объявляет — FSimpleShapeSet3d SimpleCollision;
254 Объявляет — UE::Geometry::FComponentCollisionSettings CollisionSettings;
257 Ветка препроцессора — #if WITH_EDITOR
258   Объявляет — FScopedSlowTask SlowTask(Targets.Num()+1, bDuplicateMode ? LOCTEXT("DuplicateMeshBuild", "Building duplicate mesh ...") : LOCTEXT("CombineMeshesBuild", "Building merged mesh ..."));
262   Вызывает SlowTask.MakeDialog()
264 Объявляет — bool bNeedColorAttr = false;
265 Объявляет — int MatIndexBase = 0;
266 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
268   Ветка препроцессора — #if WITH_EDITOR
269     Вызывает SlowTask.EnterProgressFrame(1)
271   Объявляет — UPrimitiveComponent* PrimitiveComponent = UE::ToolTarget::GetTargetComponent(Targets[ComponentIdx]);
273   Объявляет — FDynamicMesh3& ComponentDMesh = InputMeshes[ComponentIdx];
274   Записывает в bNeedColorAttr значение bNeedColorAttr || (ComponentDMesh.HasAttributes() && ComponentDMesh.Attributes()->HasPrimaryColors())
276   Если (ComponentDMesh.HasAttributes())
278     Вызывает AccumulateDMesh.Attributes()->EnableMatchingAttributes(*ComponentDMesh.Attributes(), false)
282   Если (FDynamicMeshMaterialAttribute* MatAttrib = ComponentDMesh.Attributes()->GetMaterialID())
284     Перебор — for (int TID : ComponentDMesh.TriangleIndicesItr())
286       Вызывает SetNewMaterialID(ComponentIdx, MatAttrib, TID, MaterialIDRemaps, AllMaterials)
290   Объявляет — FDynamicMeshEditor Editor(&AccumulateDMesh);
291   Объявляет — FMeshIndexMappings IndexMapping;
292   Если (bDuplicateMode)
294     Вызывает Editor.AppendMesh(&ComponentDMesh, IndexMapping)
296     Если (UE::Geometry::ComponentTypeSupportsCollision(PrimitiveComponent))
298       Записывает в CollisionSettings значение UE::Geometry::GetCollisionSettings(PrimitiveComponent)
299       Вызывает UE::Geometry::AppendSimpleCollision(PrimitiveComponent, &SimpleCollision, FTransform3d::Identity)
302   Иначе
304     Объявляет — FTransformSRT3d XF = (UE::ToolTarget::GetLocalToWorldTransform(Targets[ComponentIdx]) * ToAccum);
305     Если (XF.GetDeterminant() < 0)
307       Вызывает ComponentDMesh.ReverseOrientation(false)
310     Вызывает Editor.AppendMesh(&ComponentDMesh, IndexMapping, [&XF](int Unused, const FVector3d P) { return XF.TransformPosition(P); }, [&XF](int Unused, const FVector3d N) { return XF.TransformNormal(N); })
313     Если (UE::Geometry::ComponentTypeSupportsCollision(PrimitiveComponent))
315       Вызывает UE::Geometry::AppendSimpleCollision(PrimitiveComponent, &SimpleCollision, XF)
319   Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Targets[ComponentIdx]);
320   Обновляет MatIndexBase операцией += с MaterialSet.Materials.Num()
323 Если (!bNeedColorAttr)
325   Вызывает AccumulateDMesh.Attributes()->DisablePrimaryColors()
328 Ветка препроцессора — #if WITH_EDITOR
329   Вызывает SlowTask.EnterProgressFrame(1)
332 Если (bDuplicateMode)
335   Вызывает check(Targets.Num() == 1)
336   Записывает в AccumToWorld значение (FTransform3d)UE::ToolTarget::GetLocalToWorldTransform(Targets[0])
340 Объявляет — FString UseBaseName = BasicProperties->OutputNewName.Left(250);
341 Если (UseBaseName.IsEmpty())
343   Записывает в UseBaseName значение (bDuplicateMode) ? TEXT("Duplicate") : TEXT("Merge")
346 Объявляет — FCreateMeshObjectParams NewMeshObjectParams;
347 Записывает в NewMeshObjectParams.TargetWorld значение GetTargetWorld()
348 Записывает в NewMeshObjectParams.Transform значение (FTransform)AccumToWorld
349 Записывает в NewMeshObjectParams.BaseName значение UseBaseName
350 Записывает в NewMeshObjectParams.Materials значение AllMaterials
351 Вызывает NewMeshObjectParams.SetMesh(&AccumulateDMesh)
352 Если (OutputTypeProperties->OutputType == UCreateMeshObjectTypeProperties::AutoIdentifier)
354   Вызывает UE::ToolTarget::ConfigureCreateMeshObjectParams(Targets[0], NewMeshObjectParams)
356 Иначе
358   Вызывает OutputTypeProperties->ConfigureCreateMeshObjectParams(NewMeshObjectParams)
360 Объявляет — FCreateMeshObjectResult Result = UE::Modeling::CreateMeshObject(GetToolManager(), MoveTemp(NewMeshObjectParams));
361 Если (Result.IsOK() && Result.NewActor != nullptr)
364   Если (UE::Geometry::ComponentTypeSupportsCollision(Result.NewComponent) && SimpleCollision.TotalElementsNum() > 0)
366     Вызывает UE::Geometry::SetSimpleCollision(Result.NewComponent, &SimpleCollision, CollisionSettings)
370   Вызывает ToolSelectionUtil::SetNewActorSelection(GetToolManager(), Result.NewActor)
374 Объявляет — TArray<AActor*> Actors;
375 Цикл — for (int32 Idx = 0; Idx < Targets.Num(); Idx++)
377   Вызывает Actors.Add(UE::ToolTarget::GetTargetActor(Targets[Idx]))
379 Вызывает HandleSourceProperties->ApplyMethod(Actors, GetToolManager())
382 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-666306"></a>

## UCombineMeshesTool::CreateNewAsset::__anon99fcb3b50302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CombineMeshesTool.cpp, строка 311 · function

```
UCombineMeshesTool::CreateNewAsset::__anon99fcb3b50302(int Unused, const FVector3d P)
```

Лямбда AST · строки 311–311

```
311 Захват лямбды — [&XF]
311 Возвращает XF.TransformPosition(P)
```

<a id="sym-666307"></a>

## UCombineMeshesTool::CreateNewAsset::__anon99fcb3b50402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CombineMeshesTool.cpp, строка 312 · function

```
UCombineMeshesTool::CreateNewAsset::__anon99fcb3b50402(int Unused, const FVector3d N)
```

Лямбда AST · строки 312–312

```
312 Захват лямбды — [&XF]
312 Возвращает XF.TransformNormal(N)
```

<a id="sym-666308"></a>

## UCombineMeshesTool::UpdateExistingAsset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CombineMeshesTool.cpp, строка 386 · function

```
void UCombineMeshesTool::UpdateExistingAsset()
```

AST · строки 386–535

```
388 Объявляет — using namespace CombineMeshesToolLocals;
392 Объявляет — static FGetMeshParameters GetMeshParams;
393 Записывает в GetMeshParams.bWantMeshTangents значение true
394 Объявляет — TArray<FDynamicMesh3> InputMeshes;
395 Вызывает InputMeshes.Reserve(Targets.Num())
396 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
398   Вызывает InputMeshes.Add(UE::ToolTarget::GetDynamicMeshCopy(Targets[ComponentIdx], GetMeshParams))
401 Вызывает check(!bDuplicateMode)
402 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("CombineMeshesToolTransactionName", "Merge Meshes"))
404 Объявляет — AActor* SkipActor = nullptr;
406 Объявляет — TArray<UMaterialInterface*> AllMaterials;
407 Объявляет — TArray<TArray<int32>> MaterialIDRemaps;
408 Вызывает BuildCombinedMaterialSet(AllMaterials, MaterialIDRemaps)
410 Объявляет — FDynamicMesh3 AccumulateDMesh;
411 Вызывает AccumulateDMesh.EnableTriangleGroups()
412 Вызывает AccumulateDMesh.EnableAttributes()
413 Вызывает AccumulateDMesh.Attributes()->EnableTangents()
414 Вызывает AccumulateDMesh.Attributes()->EnableMaterialID()
415 Вызывает AccumulateDMesh.Attributes()->EnablePrimaryColors()
417 Объявляет — int32 SkipIndex = (BasicProperties->OutputWriteTo == EBaseCreateFromSelectedTargetType::FirstInputObject) ? 0 : (Targets.Num() - 1);
418 Объявляет — UPrimitiveComponent* UpdateComponent = UE::ToolTarget::GetTargetComponent(Targets[SkipIndex]);
419 Записывает в SkipActor значение UE::ToolTarget::GetTargetActor(Targets[SkipIndex])
421 Объявляет — FTransform3d TargetToWorld = UE::ToolTarget::GetLocalToWorldTransform(Targets[SkipIndex]);
423 Объявляет — FSimpleShapeSet3d SimpleCollision;
424 Объявляет — UE::Geometry::FComponentCollisionSettings CollisionSettings;
425 Объявляет — bool bOutputComponentSupportsCollision = UE::Geometry::ComponentTypeSupportsCollision(UpdateComponent);
426 Если (bOutputComponentSupportsCollision)
428   Записывает в CollisionSettings значение UE::Geometry::GetCollisionSettings(UpdateComponent)
430 Объявляет — TArray<FTransform3d> Transforms;
431 Вызывает Transforms.SetNum(2)
434 Ветка препроцессора — #if WITH_EDITOR
435   Объявляет — FScopedSlowTask SlowTask(Targets.Num()+1, bDuplicateMode ? LOCTEXT("DuplicateMeshBuild", "Building duplicate mesh ...") : LOCTEXT("CombineMeshesBuild", "Building merged mesh ..."));
439   Вызывает SlowTask.MakeDialog()
441 Объявляет — bool bNeedColorAttr = false;
442 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
444   Ветка препроцессора — #if WITH_EDITOR
445     Вызывает SlowTask.EnterProgressFrame(1)
447   Объявляет — UPrimitiveComponent* PrimitiveComponent = UE::ToolTarget::GetTargetComponent(Targets[ComponentIdx]);
449   Объявляет — FDynamicMesh3& ComponentDMesh = InputMeshes[ComponentIdx];
450   Записывает в bNeedColorAttr значение bNeedColorAttr || (ComponentDMesh.HasAttributes() && ComponentDMesh.Attributes()->HasPrimaryColors())
453   Объявляет — FDynamicMeshMaterialAttribute* MatAttrib = ComponentDMesh.Attributes()->GetMaterialID();
454   Перебор — for (int TID : ComponentDMesh.TriangleIndicesItr())
456     Вызывает SetNewMaterialID(ComponentIdx, MatAttrib, TID, MaterialIDRemaps, AllMaterials)
459   Если (ComponentIdx != SkipIndex)
461     Объявляет — FTransform3d ComponentToWorld = (FTransform3d)UE::ToolTarget::GetLocalToWorldTransform(Targets[ComponentIdx]);
462     Вызывает MeshTransforms::ApplyTransform(ComponentDMesh, ComponentToWorld, true)
463     Вызывает MeshTransforms::ApplyTransformInverse(ComponentDMesh, TargetToWorld, true)
464     Записывает в Transforms[0] значение ComponentToWorld
465     Если (TargetToWorld.GetRotation().IsIdentity() || TargetToWorld.GetScale3D().IsUniform())
468       Записывает в Transforms[1] значение TargetToWorld.Inverse()
470     Иначе
473       Объявляет — FQuat4d WorldToTargetR = TargetToWorld.GetRotation().Inverse();
474       Объявляет — FTransform3d WorldToTargetRT(WorldToTargetR, WorldToTargetR * (-TargetToWorld.GetTranslation()), FVector3d::One());
475       Объявляет — FTransform3d WorldToTargetS = FTransform3d::Identity;
476       Вызывает WorldToTargetS.SetScale3D(FTransform3d::GetSafeScaleReciprocal(TargetToWorld.GetScale3D()))
478       Записывает в Transforms[1] значение WorldToTargetRT
479       Вызывает Transforms.Add(WorldToTargetS)
481     Если (bOutputComponentSupportsCollision && UE::Geometry::ComponentTypeSupportsCollision(PrimitiveComponent))
483       Вызывает UE::Geometry::AppendSimpleCollision(PrimitiveComponent, &SimpleCollision, Transforms)
486   Иначе
488     Если (bOutputComponentSupportsCollision && UE::Geometry::ComponentTypeSupportsCollision(PrimitiveComponent))
490       Вызывает UE::Geometry::AppendSimpleCollision(PrimitiveComponent, &SimpleCollision, FTransform3d::Identity)
494   Объявляет — FDynamicMeshEditor Editor(&AccumulateDMesh);
495   Объявляет — FMeshIndexMappings IndexMapping;
496   Вызывает Editor.AppendMesh(&ComponentDMesh, IndexMapping)
499 Если (!bNeedColorAttr)
501   Вызывает AccumulateDMesh.Attributes()->DisablePrimaryColors()
504 Ветка препроцессора — #if WITH_EDITOR
505   Вызывает SlowTask.EnterProgressFrame(1)
508 Объявляет — FComponentMaterialSet NewMaterialSet;
509 Записывает в NewMaterialSet.Materials значение AllMaterials
510 Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Targets[SkipIndex], AccumulateDMesh, true, FConversionToMeshDescriptionOptions(), &NewMaterialSet)
514 Вызывает UE::ToolTarget::CommitMaterialSetUpdate(Targets[SkipIndex], NewMaterialSet, false)
516 Если (bOutputComponentSupportsCollision)
518   Вызывает UE::Geometry::SetSimpleCollision(UpdateComponent, &SimpleCollision, CollisionSettings)
522 Вызывает ToolSelectionUtil::SetNewActorSelection(GetToolManager(), SkipActor)
526 Объявляет — TArray<AActor*> Actors;
527 Цикл — for (int Idx = 0; Idx < Targets.Num(); Idx++)
529   Объявляет — AActor* Actor = UE::ToolTarget::GetTargetActor(Targets[Idx]);
530   Вызывает Actors.Add(Actor)
532 Вызывает HandleSourceProperties->ApplyMethod(Actors, GetToolManager(), SkipActor)
534 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-666309"></a>

## UCombineMeshesTool::BuildCombinedMaterialSet

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CombineMeshesTool.cpp, строка 538 · function

```
void UCombineMeshesTool::BuildCombinedMaterialSet(TArray<UMaterialInterface * > & NewMaterialsOut,TArray<TArray<int32>> & MaterialIDRemapsOut)
```

AST · строки 538–566

```
540 Вызывает NewMaterialsOut.Reset()
542 Объявляет — TMap<UMaterialInterface*, int> KnownMaterials;
544 Вызывает MaterialIDRemapsOut.SetNum(Targets.Num())
545 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
547   Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Targets[ComponentIdx]);
548   Объявляет — int32 NumMaterials = MaterialSet.Materials.Num();
549   Цикл — for (int MaterialIdx = 0; MaterialIdx < NumMaterials; MaterialIdx++)
551     Объявляет — UMaterialInterface* Mat = MaterialSet.Materials[MaterialIdx];
552     Объявляет — int32 NewMaterialIdx = 0;
553     Если (KnownMaterials.Contains(Mat) == false)
555       Записывает в NewMaterialIdx значение NewMaterialsOut.Num()
556       Вызывает KnownMaterials.Add(Mat, NewMaterialIdx)
557       Вызывает NewMaterialsOut.Add(Mat)
559     Иначе
561       Записывает в NewMaterialIdx значение KnownMaterials[Mat]
563     Вызывает MaterialIDRemapsOut[ComponentIdx].Add(NewMaterialIdx)
```

<a id="sym-666310"></a>

## UDeleteGeometrySelectionCommand::GetCommandShortString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/DeleteGeometrySelectionCommand.cpp, строка 23 · function

```
FText UDeleteGeometrySelectionCommand::GetCommandShortString() const
```

Возвращает результат LOCTEXT с аргументами "ShortString", "Delete Selection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("ShortString", "Delete Selection")
```

<a id="sym-666311"></a>

## UDeleteGeometrySelectionCommand::CanExecuteCommandForSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/DeleteGeometrySelectionCommand.cpp, строка 29 · function

```
bool UDeleteGeometrySelectionCommand::CanExecuteCommandForSelection(UGeometrySelectionEditCommandArguments * SelectionArgs)
```

Возвращает результат SelectionArgs->IsMatchingType с аргументами FGeometryIdentifier::ETargetType::MeshContainer, FGeometryIdentifier::EObjectType::DynamicMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает SelectionArgs->IsMatchingType(FGeometryIdentifier::ETargetType::MeshContainer, FGeometryIdentifier::EObjectType::DynamicMesh)
```

<a id="sym-666312"></a>

## UDeleteGeometrySelectionCommand::ExecuteCommandForSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/DeleteGeometrySelectionCommand.cpp, строка 35 · function

```
void UDeleteGeometrySelectionCommand::ExecuteCommandForSelection(UGeometrySelectionEditCommandArguments * SelectionArgs,UInteractiveCommandResult ** Result)
```

AST · строки 35–159

```
37 Объявляет — IGeometrySelector* BaseSelector = SelectionArgs->SelectionHandle.Selector;
38 Если (!ensure(BaseSelector != nullptr))
40   Вызывает UE_LOGF(LogGeometry, Warning, "UDeleteGeometrySelectionCommand: Delete Selection requires Selector be provided in Selection Arguments")
41   Завершает вызов без значения
45 Если (Result != nullptr)
47   Записывает в *Result значение nullptr
51 Вызывает check(SelectionArgs->IsMatchingType(FGeometryIdentifier::ETargetType::MeshContainer, FGeometryIdentifier::EObjectType::DynamicMesh))
56 Объявляет — FBaseDynamicMeshSelector* BaseDynamicMeshSelector = static_cast<FBaseDynamicMeshSelector*>(BaseSelector);
59 Объявляет — UDynamicMesh* MeshObject = SelectionArgs->SelectionHandle.Identifier.GetAsObjectType<UDynamicMesh>();
60 Вызывает check(MeshObject != nullptr)
61 Объявляет — const FGeometrySelection* Selection = SelectionArgs->SelectionHandle.Selection;
62 Если (Selection->Selection.Num() == 0)
64   Завершает вызов без значения
67 Объявляет — const bool bTrackChanges = SelectionArgs->HasTransactionsAPI();
68 Объявляет — TUniquePtr<FDynamicMeshChange> DynamicMeshChange;
71 Вызывает MeshObject->EditMesh([&](FDynamicMesh3& EditMesh) { FDynamicMeshChangeTracker ChangeTracker(&EditMesh); // handles the case of deleting polygroup edge by merging adjoining groups to match behavior in PolyEdit if (SelectionArgs->TopologyMode == UE::Geometry::EGeometryTopologyType::Polygroup && SelectionArgs->ElementType == UE::Geometry::EGeometryElementType::Edge) { FMeshConnectedComponents Components(&EditMesh); // retrieve all selected edges TSet<int32> EdgeIDs; UE::Geometry::EnumeratePolygroupSelectionEdges(*Selection, EditMesh, FPolygroupSet(&EditMesh), [&](const int32 EdgeID) { EdgeIDs.Add(EdgeID); }); // similar but simplified version of work done in EnumeratePolygroupSelectionTriangles // retrieves the TriIDs of the triangles adjacent to all edges in the PolyEdge as they will all be merged into one Polygroup TSet<int32> SeedTriangleIDs; for (int32 Edge : EdgeIDs.Array()) { FIndex2i AdjacentTriangles = EditMesh.GetEdgeT(Edge); EdgeIDs.Add(Edge); SeedTriangleIDs.Add(AdjacentTriangles.A); if (AdjacentTriangles.B != FDynamicMesh3::InvalidID) { SeedTriangleIDs.Add(AdjacentTriangles.B); } } // retrieve the rest of the connected components which will be in the merged PolyGroup Components.FindTrianglesConnectedToSeeds(SeedTriangleIDs.Array(), [&EditMesh, &EdgeIDs](const int32 Tri0, const int32 Tri1) { return EditMesh.GetTriangleGroup(Tri0) == EditMesh.GetTriangleGroup(Tri1) || EdgeIDs.Contains(EditMesh.FindEdgeFromTriPair(Tri0,Tri1)); }); // mark triangles for change if (bTrackChanges) { ChangeTracker.BeginChange(); for (FMeshConnectedComponents::FComponent& Component : Components.Components) { ChangeTracker.SaveTriangles(Component.Indices, true); int32 NewGroupID = EditMesh.GetTriangleGroup(Component.Indices[0]); FaceGroupUtil::SetGroupID(EditMesh, Component.Indices, NewGroupID); } } } else { // build list of triangles from whatever the selection contains TSet<int32> TriangleList; //UE::Geometry::FPolygroupSet UsePolygroupSet = ...; // need to support this eventually UE::Geometry::EnumerateSelectionTriangles(*Selection, EditMesh, [&](const int32 TriangleID) { TriangleList.Add(TriangleID); }); // mark triangles for change if (bTrackChanges) { ChangeTracker.BeginChange(); ChangeTracker.SaveTriangles(TriangleList, true); } // actually delete them FDynamicMeshEditor Editor(&EditMesh); Editor.RemoveTriangles(TriangleList.Array(), true); } // extract the change record if (bTrackChanges) { DynamicMeshChange = ChangeTracker.EndChange(); } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
149 Если ( bTrackChanges && DynamicMeshChange.IsValid() )
151   Вызывает SelectionArgs->GetTransactionsAPI()->BeginUndoTransaction(GetCommandShortString())
153   Вызывает BaseDynamicMeshSelector->UpdateAfterGeometryEdit( SelectionArgs->GetTransactionsAPI(), true, MoveTemp(DynamicMeshChange), GetCommandShortString())
156   Вызывает SelectionArgs->GetTransactionsAPI()->EndUndoTransaction()
```

<a id="sym-666313"></a>

## UDeleteGeometrySelectionCommand::ExecuteCommandForSelection::__anonb60d1d9a0102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/DeleteGeometrySelectionCommand.cpp, строка 72 · function

```
UDeleteGeometrySelectionCommand::ExecuteCommandForSelection::__anonb60d1d9a0102(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 72–145

```
71 Захват лямбды — [&]
73 Объявляет — FDynamicMeshChangeTracker ChangeTracker(&EditMesh);
76 Если (SelectionArgs->TopologyMode == UE::Geometry::EGeometryTopologyType::Polygroup && SelectionArgs->ElementType == UE::Geometry::EGeometryElementType::Edge)
79   Объявляет — FMeshConnectedComponents Components(&EditMesh);
82   Объявляет — TSet<int32> EdgeIDs;
83   Вызывает UE::Geometry::EnumeratePolygroupSelectionEdges(*Selection, EditMesh, FPolygroupSet(&EditMesh), [&](const int32 EdgeID) { EdgeIDs.Add(EdgeID); })
88   Объявляет — TSet<int32> SeedTriangleIDs;
89   Перебор — for (int32 Edge : EdgeIDs.Array())
91     Объявляет — FIndex2i AdjacentTriangles = EditMesh.GetEdgeT(Edge);
92     Вызывает EdgeIDs.Add(Edge)
93     Вызывает SeedTriangleIDs.Add(AdjacentTriangles.A)
94     Если (AdjacentTriangles.B != FDynamicMesh3::InvalidID)
96       Вызывает SeedTriangleIDs.Add(AdjacentTriangles.B)
101   Вызывает Components.FindTrianglesConnectedToSeeds(SeedTriangleIDs.Array(), [&EditMesh, &EdgeIDs](const int32 Tri0, const int32 Tri1) { return EditMesh.GetTriangleGroup(Tri0) == EditMesh.GetTriangleGroup(Tri1) || EdgeIDs.Contains(EditMesh.FindEdgeFromTriPair(Tri0,Tri1)); })
107   Если (bTrackChanges)
109     Вызывает ChangeTracker.BeginChange()
111     Перебор — for (FMeshConnectedComponents::FComponent& Component : Components.Components)
113       Вызывает ChangeTracker.SaveTriangles(Component.Indices, true)
114       Объявляет — int32 NewGroupID = EditMesh.GetTriangleGroup(Component.Indices[0]);
115       Вызывает FaceGroupUtil::SetGroupID(EditMesh, Component.Indices, NewGroupID)
119 Иначе
122   Объявляет — TSet<int32> TriangleList;
124   Вызывает UE::Geometry::EnumerateSelectionTriangles(*Selection, EditMesh, [&](const int32 TriangleID) { TriangleList.Add(TriangleID); })
128   Если (bTrackChanges)
130     Вызывает ChangeTracker.BeginChange()
131     Вызывает ChangeTracker.SaveTriangles(TriangleList, true)
135   Объявляет — FDynamicMeshEditor Editor(&EditMesh);
136   Вызывает Editor.RemoveTriangles(TriangleList.Array(), true)
140 Если (bTrackChanges)
142   Записывает в DynamicMeshChange значение ChangeTracker.EndChange()
```

<a id="sym-666314"></a>

## UDeleteGeometrySelectionCommand::ExecuteCommandForSelection::__anonb60d1d9a0102::__anonb60d1d9a0202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/DeleteGeometrySelectionCommand.cpp, строка 84 · function

```
UDeleteGeometrySelectionCommand::ExecuteCommandForSelection::__anonb60d1d9a0102::__anonb60d1d9a0202(const int32 EdgeID)
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — [&]
84 Вызывает EdgeIDs.Add(EdgeID)
```

<a id="sym-666315"></a>

## UDeleteGeometrySelectionCommand::ExecuteCommandForSelection::__anonb60d1d9a0102::__anonb60d1d9a0302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/DeleteGeometrySelectionCommand.cpp, строка 102 · function

```
UDeleteGeometrySelectionCommand::ExecuteCommandForSelection::__anonb60d1d9a0102::__anonb60d1d9a0302(const int32 Tri0, const int32 Tri1)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [&EditMesh, &EdgeIDs]
103 Возвращает EditMesh.GetTriangleGroup(Tri0) == EditMesh.GetTriangleGroup(Tri1) || EdgeIDs.Contains(EditMesh.FindEdgeFromTriPair(Tri0,Tri1))
```

<a id="sym-666316"></a>

## UDeleteGeometrySelectionCommand::ExecuteCommandForSelection::__anonb60d1d9a0102::__anonb60d1d9a0402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/DeleteGeometrySelectionCommand.cpp, строка 125 · function

```
UDeleteGeometrySelectionCommand::ExecuteCommandForSelection::__anonb60d1d9a0102::__anonb60d1d9a0402(const int32 TriangleID)
```

Лямбда AST · строки 125–125

```
125 Захват лямбды — [&]
125 Вызывает TriangleList.Add(TriangleID)
```

<a id="sym-666317"></a>

## UDisconnectGeometrySelectionCommand::GetCommandShortString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/DisconnectGeometrySelectionCommand.cpp, строка 20 · function

```
FText UDisconnectGeometrySelectionCommand::GetCommandShortString() const
```

Возвращает результат LOCTEXT с аргументами "ShortString", "Disconnect Selection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает LOCTEXT("ShortString", "Disconnect Selection")
```

<a id="sym-666318"></a>

## UDisconnectGeometrySelectionCommand::CanExecuteCommandForSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/DisconnectGeometrySelectionCommand.cpp, строка 26 · function

```
bool UDisconnectGeometrySelectionCommand::CanExecuteCommandForSelection(UGeometrySelectionEditCommandArguments * SelectionArgs)
```

Возвращает результат SelectionArgs->IsMatchingType с аргументами FGeometryIdentifier::ETargetType::MeshContainer, FGeometryIdentifier::EObjectType::DynamicMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает SelectionArgs->IsMatchingType(FGeometryIdentifier::ETargetType::MeshContainer, FGeometryIdentifier::EObjectType::DynamicMesh)
```

<a id="sym-666319"></a>

## UDisconnectGeometrySelectionCommand::ExecuteCommandForSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/DisconnectGeometrySelectionCommand.cpp, строка 32 · function

```
void UDisconnectGeometrySelectionCommand::ExecuteCommandForSelection(UGeometrySelectionEditCommandArguments * SelectionArgs,UInteractiveCommandResult ** Result)
```

AST · строки 32–101

```
34 Если (Result != nullptr)
36   Записывает в *Result значение nullptr
40 Вызывает check(SelectionArgs->IsMatchingType(FGeometryIdentifier::ETargetType::MeshContainer, FGeometryIdentifier::EObjectType::DynamicMesh))
43 Объявляет — UDynamicMesh* MeshObject = SelectionArgs->SelectionHandle.Identifier.GetAsObjectType<UDynamicMesh>();
44 Вызывает check(MeshObject != nullptr)
45 Объявляет — const FGeometrySelection* Selection = SelectionArgs->SelectionHandle.Selection;
46 Если (Selection->Selection.Num() == 0)
48   Завершает вызов без значения
51 Объявляет — bool bTrackChanges = SelectionArgs->HasTransactionsAPI();
52 Объявляет — TUniquePtr<FDynamicMeshChange> DynamicMeshChange;
55 Вызывает MeshObject->EditMesh([&](FDynamicMesh3& EditMesh) { // build list of triangles from whatever the selection contains TSet<int32> TriangleList; //UE::Geometry::FPolygroupSet UsePolygroupSet = ...; // need to support this eventually UE::Geometry::EnumerateSelectionTriangles(*Selection, EditMesh, [&](int32 TriangleID) { TriangleList.Add(TriangleID); }); // mark triangles for change FDynamicMeshChangeTracker ChangeTracker(&EditMesh); if (bTrackChanges) { ChangeTracker.BeginChange(); ChangeTracker.SaveTriangles(TriangleList, true); } // actually Disconnect them FDynamicMeshEditor Editor(&EditMesh); Editor.DisconnectTriangles(TriangleList.Array(), false); // extract the change record if (bTrackChanges) { DynamicMeshChange = ChangeTracker.EndChange(); } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
85 Если ( bTrackChanges && DynamicMeshChange.IsValid() )
87   Вызывает SelectionArgs->GetTransactionsAPI()->BeginUndoTransaction(GetCommandShortString())
88   Вызывает SelectionArgs->GetTransactionsAPI()->AppendChange(MeshObject, MakeUnique<FMeshChange>(MoveTemp(DynamicMeshChange)), GetCommandShortString())
90   Вызывает SelectionArgs->GetTransactionsAPI()->EndUndoTransaction()
93 Если (Result != nullptr)
95   Объявляет — UGeometrySelectionEditCommandResult* NewResult = NewObject<UGeometrySelectionEditCommandResult>();
96   Записывает в NewResult->SourceHandle значение SelectionArgs->SelectionHandle
97   Записывает в NewResult->OutputSelection значение *NewResult->SourceHandle.Selection
98   Записывает в *Result значение NewResult
```

<a id="sym-666320"></a>

## UDisconnectGeometrySelectionCommand::ExecuteCommandForSelection::__anon5f609cb10102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/DisconnectGeometrySelectionCommand.cpp, строка 56 · function

```
UDisconnectGeometrySelectionCommand::ExecuteCommandForSelection::__anon5f609cb10102(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 56–81

```
55 Захват лямбды — [&]
58 Объявляет — TSet<int32> TriangleList;
60 Вызывает UE::Geometry::EnumerateSelectionTriangles(*Selection, EditMesh, [&](int32 TriangleID) { TriangleList.Add(TriangleID); })
64 Объявляет — FDynamicMeshChangeTracker ChangeTracker(&EditMesh);
65 Если (bTrackChanges)
67   Вызывает ChangeTracker.BeginChange()
68   Вызывает ChangeTracker.SaveTriangles(TriangleList, true)
72 Объявляет — FDynamicMeshEditor Editor(&EditMesh);
73 Вызывает Editor.DisconnectTriangles(TriangleList.Array(), false)
76 Если (bTrackChanges)
78   Записывает в DynamicMeshChange значение ChangeTracker.EndChange()
```

<a id="sym-666321"></a>

## UDisconnectGeometrySelectionCommand::ExecuteCommandForSelection::__anon5f609cb10102::__anon5f609cb10202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/DisconnectGeometrySelectionCommand.cpp, строка 61 · function

```
UDisconnectGeometrySelectionCommand::ExecuteCommandForSelection::__anon5f609cb10102::__anon5f609cb10202(int32 TriangleID)
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — [&]
61 Вызывает TriangleList.Add(TriangleID)
```

<a id="sym-666322"></a>

## UModifyGeometrySelectionCommand::GetCommandShortString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/ModifyGeometrySelectionCommand.cpp, строка 20 · function

```
FText UModifyGeometrySelectionCommand::GetCommandShortString() const
```

AST · строки 20–40

```
22 Выбор ветви — switch (GetModificationType())
24   Ветка default
25   Ветка EModificationType::SelectAll
26     Возвращает LOCTEXT("ShortString_SelectAll", "Select All")
27   Ветка EModificationType::ExpandToConnected
28     Возвращает LOCTEXT("ShortString_ExpandToConnected", "Expand To Connected")
30   Ветка EModificationType::Invert
31     Возвращает LOCTEXT("ShortString_Invert", "Invert Selection")
32   Ветка EModificationType::InvertConnected
33     Возвращает LOCTEXT("ShortString_InvertConnected", "Invert Selection (Connected)")
35   Ветка EModificationType::Expand
36     Возвращает LOCTEXT("ShortString_Expand", "Expand/Grow Selection")
37   Ветка EModificationType::Contract
38     Возвращает LOCTEXT("ShortString_Contract", "Contract/Shrink Selection")
```

<a id="sym-666323"></a>

## UModifyGeometrySelectionCommand::CanExecuteCommandForSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/ModifyGeometrySelectionCommand.cpp, строка 43 · function

```
bool UModifyGeometrySelectionCommand::CanExecuteCommandForSelection(UGeometrySelectionEditCommandArguments * SelectionArgs)
```

Возвращает результат SelectionArgs->IsMatchingType с аргументами FGeometryIdentifier::ETargetType::MeshContainer, FGeometryIdentifier::EObjectType::DynamicMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает SelectionArgs->IsMatchingType(FGeometryIdentifier::ETargetType::MeshContainer, FGeometryIdentifier::EObjectType::DynamicMesh)
```

<a id="sym-666324"></a>

## UModifyGeometrySelectionCommand::ExecuteCommandForSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/ModifyGeometrySelectionCommand.cpp, строка 49 · function

```
void UModifyGeometrySelectionCommand::ExecuteCommandForSelection(UGeometrySelectionEditCommandArguments * SelectionArgs,UInteractiveCommandResult ** Result)
```

AST · строки 49–128

```
51 Если (!ensure(Result != nullptr))
53   Вызывает UE_LOGF(LogGeometry, Warning, "UModifyGeometrySelectionCommand: Selection-Modify commands are no-ops unless Result is provided and used")
54   Завершает вызов без значения
56 Если (!ensure(SelectionArgs->SelectionHandle.Selector != nullptr))
58   Вызывает UE_LOGF(LogGeometry, Warning, "UModifyGeometrySelectionCommand: Selection-Modify commands require Selector be provided in Selection Arguments")
59   Завершает вызов без значения
63 Вызывает check(SelectionArgs->IsMatchingType(FGeometryIdentifier::ETargetType::MeshContainer, FGeometryIdentifier::EObjectType::DynamicMesh))
66 Объявляет — UDynamicMesh* MeshObject = SelectionArgs->SelectionHandle.Identifier.GetAsObjectType<UDynamicMesh>();
67 Вызывает check(MeshObject != nullptr)
68 Объявляет — const FGeometrySelection* InitialSelection = SelectionArgs->SelectionHandle.Selection;
76 Объявляет — UGeometrySelectionEditCommandResult* NewResult = NewObject<UGeometrySelectionEditCommandResult>();
77 Записывает в NewResult->SourceHandle значение SelectionArgs->SelectionHandle
78 Вызывает NewResult->OutputSelection.InitializeTypes(*InitialSelection)
80 Если (GetModificationType() == EModificationType::SelectAll)
82   Вызывает SelectionArgs->SelectionHandle.Selector->InitializeSelectionFromPredicate( NewResult->OutputSelection, [&](FGeoSelectionID) { return true;}, IGeometrySelector::EInitializeSelectionMode::All, nullptr )
85 Иначе
85   Если (GetModificationType() == EModificationType::ExpandToConnected)
87     Вызывает SelectionArgs->SelectionHandle.Selector->InitializeSelectionFromPredicate( NewResult->OutputSelection, [&](FGeoSelectionID) { return true;}, IGeometrySelector::EInitializeSelectionMode::Connected, InitialSelection )
91   Иначе
91     Если (GetModificationType() == EModificationType::Invert)
93       Объявляет — FGeometrySelectionEditor TmpReadOnlyEditor;
94       Вызывает TmpReadOnlyEditor.Initialize(const_cast<FGeometrySelection*>(InitialSelection), InitialSelection->TopologyType == EGeometryTopologyType::Polygroup)
95       Вызывает SelectionArgs->SelectionHandle.Selector->InitializeSelectionFromPredicate( NewResult->OutputSelection, [&](FGeoSelectionID SelectionID) { return TmpReadOnlyEditor.IsSelected(SelectionID.Encoded()) == false; }, IGeometrySelector::EInitializeSelectionMode::All, nullptr)
100     Иначе
100       Если (GetModificationType() == EModificationType::InvertConnected)
102         Вызывает SelectionArgs->SelectionHandle.Selector->InitializeSelectionFromPredicate( NewResult->OutputSelection, [&](FGeoSelectionID) { return true;}, IGeometrySelector::EInitializeSelectionMode::Connected, InitialSelection )
105         Вызывает UE::Geometry::CombineSelectionInPlace(NewResult->OutputSelection, *InitialSelection, UE::Geometry::EGeometrySelectionCombineModes::Subtract)
107       Иначе
107         Если (GetModificationType() == EModificationType::Expand)
110           Вызывает SelectionArgs->SelectionHandle.Selector->InitializeSelectionFromPredicate( NewResult->OutputSelection, [&](FGeoSelectionID) { return true;}, IGeometrySelector::EInitializeSelectionMode::AdjacentToBorder, InitialSelection )
113           Вызывает UE::Geometry::CombineSelectionInPlace(NewResult->OutputSelection, *InitialSelection, UE::Geometry::EGeometrySelectionCombineModes::Add)
115         Иначе
115           Если (GetModificationType() == EModificationType::Contract)
118             Объявляет — FGeometrySelection TmpSelection;
119             Вызывает TmpSelection.InitializeTypes(NewResult->OutputSelection)
120             Вызывает SelectionArgs->SelectionHandle.Selector->InitializeSelectionFromPredicate( TmpSelection, [&](FGeoSelectionID) { return true;}, IGeometrySelector::EInitializeSelectionMode::AdjacentToBorder, InitialSelection )
123             Записывает в NewResult->OutputSelection значение *InitialSelection
124             Вызывает UE::Geometry::CombineSelectionInPlace(NewResult->OutputSelection, TmpSelection, UE::Geometry::EGeometrySelectionCombineModes::Subtract)
127 Записывает в *Result значение NewResult
```

<a id="sym-666325"></a>

## UModifyGeometrySelectionCommand::ExecuteCommandForSelection::__anonb7d58e0f0102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/ModifyGeometrySelectionCommand.cpp, строка 83 · function

```
UModifyGeometrySelectionCommand::ExecuteCommandForSelection::__anonb7d58e0f0102(FGeoSelectionID)
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — [&]
83 Возвращает true
```

<a id="sym-666326"></a>

## UModifyGeometrySelectionCommand::ExecuteCommandForSelection::__anonb7d58e0f0202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/ModifyGeometrySelectionCommand.cpp, строка 88 · function

```
UModifyGeometrySelectionCommand::ExecuteCommandForSelection::__anonb7d58e0f0202(FGeoSelectionID)
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — [&]
88 Возвращает true
```

<a id="sym-666327"></a>

## UModifyGeometrySelectionCommand::ExecuteCommandForSelection::__anonb7d58e0f0302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/ModifyGeometrySelectionCommand.cpp, строка 97 · function

```
UModifyGeometrySelectionCommand::ExecuteCommandForSelection::__anonb7d58e0f0302(FGeoSelectionID SelectionID)
```

Лямбда AST · строки 97–97

```
97 Захват лямбды — [&]
97 Возвращает TmpReadOnlyEditor.IsSelected(SelectionID.Encoded()) == false
```

<a id="sym-666328"></a>

## UModifyGeometrySelectionCommand::ExecuteCommandForSelection::__anonb7d58e0f0402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/ModifyGeometrySelectionCommand.cpp, строка 103 · function

```
UModifyGeometrySelectionCommand::ExecuteCommandForSelection::__anonb7d58e0f0402(FGeoSelectionID)
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — [&]
103 Возвращает true
```

<a id="sym-666329"></a>

## UModifyGeometrySelectionCommand::ExecuteCommandForSelection::__anonb7d58e0f0502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/ModifyGeometrySelectionCommand.cpp, строка 111 · function

```
UModifyGeometrySelectionCommand::ExecuteCommandForSelection::__anonb7d58e0f0502(FGeoSelectionID)
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — [&]
111 Возвращает true
```

<a id="sym-666330"></a>

## UModifyGeometrySelectionCommand::ExecuteCommandForSelection::__anonb7d58e0f0602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/ModifyGeometrySelectionCommand.cpp, строка 121 · function

```
UModifyGeometrySelectionCommand::ExecuteCommandForSelection::__anonb7d58e0f0602(FGeoSelectionID)
```

Лямбда AST · строки 121–121

```
121 Захват лямбды — [&]
121 Возвращает true
```

<a id="sym-666331"></a>

## URetriangulateGeometrySelectionCommand::GetCommandShortString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/RetriangulateGeometrySelectionCommand.cpp, строка 26 · function

```
FText URetriangulateGeometrySelectionCommand::GetCommandShortString() const
```

Возвращает результат LOCTEXT с аргументами "ShortString", "Retriangulate Selection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("ShortString", "Retriangulate Selection")
```

<a id="sym-666332"></a>

## URetriangulateGeometrySelectionCommand::CanExecuteCommandForSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/RetriangulateGeometrySelectionCommand.cpp, строка 32 · function

```
bool URetriangulateGeometrySelectionCommand::CanExecuteCommandForSelection(UGeometrySelectionEditCommandArguments * SelectionArgs)
```

AST · строки 32–37

```
34 Возвращает SelectionArgs->IsMatchingType(FGeometryIdentifier::ETargetType::MeshContainer, FGeometryIdentifier::EObjectType::DynamicMesh) && (SelectionArgs->SelectionHandle.Selection->ElementType == EGeometryElementType::Face) && (SelectionArgs->SelectionHandle.Selection->TopologyType == EGeometryTopologyType::Polygroup)
```

<a id="sym-666333"></a>

## URetriangulateGeometrySelectionCommand::ExecuteCommandForSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/RetriangulateGeometrySelectionCommand.cpp, строка 40 · function

```
void URetriangulateGeometrySelectionCommand::ExecuteCommandForSelection(UGeometrySelectionEditCommandArguments * SelectionArgs,UInteractiveCommandResult ** Result)
```

AST · строки 40–200

```
42 Объявляет — IGeometrySelector* BaseSelector = SelectionArgs->SelectionHandle.Selector;
43 Если (!ensure(BaseSelector != nullptr))
45   Вызывает UE_LOGF(LogGeometry, Warning, "URetriangulateGeometrySelectionCommand: Retriangulate Selection requires Selector be provided in Selection Arguments")
46   Завершает вызов без значения
49 Если (Result != nullptr)
51   Записывает в *Result значение nullptr
55 Вызывает check(SelectionArgs->IsMatchingType(FGeometryIdentifier::ETargetType::MeshContainer, FGeometryIdentifier::EObjectType::DynamicMesh))
60 Объявляет — FBaseDynamicMeshSelector* BaseDynamicMeshSelector = static_cast<FBaseDynamicMeshSelector*>(BaseSelector);
63 Объявляет — UDynamicMesh* MeshObject = SelectionArgs->SelectionHandle.Identifier.GetAsObjectType<UDynamicMesh>();
64 Вызывает check(MeshObject != nullptr)
65 Объявляет — const FGeometrySelection* Selection = SelectionArgs->SelectionHandle.Selection;
67 Объявляет — bool bTrackChanges = SelectionArgs->HasTransactionsAPI();
68 Объявляет — TUniquePtr<FDynamicMeshChange> DynamicMeshChange;
71 Вызывает MeshObject->EditMesh([&](FDynamicMesh3& EditMesh) { // build list of triangles from whatever the selection contains TSet<int32> TriangleList; //UE::Geometry::FPolygroupSet UsePolygroupSet = ...; // need to support this eventually UE::Geometry::EnumerateSelectionTriangles(*Selection, EditMesh, [&](int32 TriangleID) { TriangleList.Add(TriangleID); }); if (TriangleList.Num() == 0) { for (int32 tid : EditMesh.TriangleIndicesItr()) { TriangleList.Add(tid); } } // mark triangles for change FDynamicMeshChangeTracker ChangeTracker(&EditMesh); FGroupTopology Topology(&EditMesh, true); if (bTrackChanges) { ChangeTracker.BeginChange(); } if ( TriangleList.Num() == EditMesh.TriangleCount() ) { if (bTrackChanges) { ChangeTracker.SaveTriangles(TriangleList, true); } FPolygroupRemesh Remesh(&EditMesh, &Topology, ConstrainedDelaunayTriangulate<double>); bool bSuccess = Remesh.Compute(); } else { // ported from UEditMeshPolygonsTool::ApplyRetriangulate(), should be moved to a standalone geometry op const FDynamicMeshAttributeSet* Attributes = EditMesh.HasAttributes() ? EditMesh.Attributes() : nullptr; TSet<int32> SelectedGroupIDs; for (int32 tid : TriangleList) { SelectedGroupIDs.Add( Topology.GetGroupID(tid) ); } int32 nCompleted = 0; FDynamicMeshEditor Editor(&EditMesh); for (int32 GroupID : SelectedGroupIDs) { const TArray<int32>& Triangles = Topology.GetGroupTriangles(GroupID); ChangeTracker.SaveTriangles(Triangles, true); FMeshRegionBoundaryLoops RegionLoops(&EditMesh, Triangles, true); if (!RegionLoops.bFailed && RegionLoops.Loops.Num() == 1 && Triangles.Num() > 1) { TArray<FMeshRegionBoundaryLoops::VidOverlayMap<FVector2f>> VidUVMaps; if (Attributes) { for (int i = 0; i < Attributes->NumUVLayers(); ++i) { VidUVMaps.Emplace(); RegionLoops.GetLoopOverlayMap(RegionLoops.Loops[0], *Attributes->GetUVLayer(i), VidUVMaps.Last()); } } // We don't want to remove isolated vertices while removing triangles because we don't // want to throw away boundary verts. However, this means that we'll have to go back // through these vertices later to throw away isolated internal verts. TArray<int32> OldVertices; UE::Geometry::TriangleToVertexIDs(&EditMesh, Triangles, OldVertices); Editor.RemoveTriangles(Topology.GetGroupTriangles(GroupID), false); RegionLoops.Loops[0].Reverse(); FSimpleHoleFiller Filler(&EditMesh, RegionLoops.Loops[0]); Filler.FillType = FSimpleHoleFiller::EFillType::PolygonEarClipping; Filler.Fill(GroupID); // Throw away any of the old verts that are still isolated (they were in the interior of the group) for (int32 Vid : OldVertices) { if ( !EditMesh.IsReferencedVertex(Vid) ) { constexpr bool bPreserveManifold = false; EditMesh.RemoveVertex(Vid, bPreserveManifold); } } if (Attributes) { for (int i = 0; i < Attributes->NumUVLayers(); ++i) { RegionLoops.UpdateLoopOverlayMapValidity(VidUVMaps[i], *Attributes->GetUVLayer(i)); } Filler.UpdateAttributes(VidUVMaps); } nCompleted++; } } } // extract the change record if (bTrackChanges) { DynamicMeshChange = ChangeTracker.EndChange(); } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
183 Если ( bTrackChanges && DynamicMeshChange.IsValid() )
185   Вызывает SelectionArgs->GetTransactionsAPI()->BeginUndoTransaction(GetCommandShortString())
186   Вызывает BaseDynamicMeshSelector->UpdateAfterGeometryEdit( SelectionArgs->GetTransactionsAPI(), true, MoveTemp(DynamicMeshChange), GetCommandShortString())
188   Вызывает SelectionArgs->GetTransactionsAPI()->EndUndoTransaction()
191 Если (Result != nullptr)
193   Объявляет — UGeometrySelectionEditCommandResult* NewResult = NewObject<UGeometrySelectionEditCommandResult>();
194   Записывает в NewResult->SourceHandle значение SelectionArgs->SelectionHandle
197   Записывает в *Result значение NewResult
```

<a id="sym-666334"></a>

## URetriangulateGeometrySelectionCommand::ExecuteCommandForSelection::__anoncf3d675e0102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/RetriangulateGeometrySelectionCommand.cpp, строка 72 · function

```
URetriangulateGeometrySelectionCommand::ExecuteCommandForSelection::__anoncf3d675e0102(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 72–180

```
71 Захват лямбды — [&]
74 Объявляет — TSet<int32> TriangleList;
76 Вызывает UE::Geometry::EnumerateSelectionTriangles(*Selection, EditMesh, [&](int32 TriangleID) { TriangleList.Add(TriangleID); })
79 Если (TriangleList.Num() == 0)
81   Перебор — for (int32 tid : EditMesh.TriangleIndicesItr())
83     Вызывает TriangleList.Add(tid)
88 Объявляет — FDynamicMeshChangeTracker ChangeTracker(&EditMesh);
89 Объявляет — FGroupTopology Topology(&EditMesh, true);
91 Если (bTrackChanges)
93   Вызывает ChangeTracker.BeginChange()
96 Если ( TriangleList.Num() == EditMesh.TriangleCount() )
98   Если (bTrackChanges)
100     Вызывает ChangeTracker.SaveTriangles(TriangleList, true)
103   Объявляет — FPolygroupRemesh Remesh(&EditMesh, &Topology, ConstrainedDelaunayTriangulate<double>);
104   Объявляет — bool bSuccess = Remesh.Compute();
106 Иначе
110   Объявляет — const FDynamicMeshAttributeSet* Attributes = EditMesh.HasAttributes() ? EditMesh.Attributes() : nullptr;
112   Объявляет — TSet<int32> SelectedGroupIDs;
113   Перебор — for (int32 tid : TriangleList)
115     Вызывает SelectedGroupIDs.Add( Topology.GetGroupID(tid) )
118   Объявляет — int32 nCompleted = 0;
119   Объявляет — FDynamicMeshEditor Editor(&EditMesh);
120   Перебор — for (int32 GroupID : SelectedGroupIDs)
122     Объявляет — const TArray<int32>& Triangles = Topology.GetGroupTriangles(GroupID);
123     Вызывает ChangeTracker.SaveTriangles(Triangles, true)
124     Объявляет — FMeshRegionBoundaryLoops RegionLoops(&EditMesh, Triangles, true);
125     Если (!RegionLoops.bFailed && RegionLoops.Loops.Num() == 1 && Triangles.Num() > 1)
127       Объявляет — TArray<FMeshRegionBoundaryLoops::VidOverlayMap<FVector2f>> VidUVMaps;
128       Если (Attributes)
130         Цикл — for (int i = 0; i < Attributes->NumUVLayers(); ++i)
132           Вызывает VidUVMaps.Emplace()
133           Вызывает RegionLoops.GetLoopOverlayMap(RegionLoops.Loops[0], *Attributes->GetUVLayer(i), VidUVMaps.Last())
140       Объявляет — TArray<int32> OldVertices;
141       Вызывает UE::Geometry::TriangleToVertexIDs(&EditMesh, Triangles, OldVertices)
142       Вызывает Editor.RemoveTriangles(Topology.GetGroupTriangles(GroupID), false)
144       Вызывает RegionLoops.Loops[0].Reverse()
145       Объявляет — FSimpleHoleFiller Filler(&EditMesh, RegionLoops.Loops[0]);
146       Записывает в Filler.FillType значение FSimpleHoleFiller::EFillType::PolygonEarClipping
147       Вызывает Filler.Fill(GroupID)
150       Перебор — for (int32 Vid : OldVertices)
152         Если ( !EditMesh.IsReferencedVertex(Vid) )
154           Объявляет — constexpr bool bPreserveManifold = false;
155           Вызывает EditMesh.RemoveVertex(Vid, bPreserveManifold)
159       Если (Attributes)
161         Цикл — for (int i = 0; i < Attributes->NumUVLayers(); ++i)
163           Вызывает RegionLoops.UpdateLoopOverlayMapValidity(VidUVMaps[i], *Attributes->GetUVLayer(i))
165         Вызывает Filler.UpdateAttributes(VidUVMaps)
168       Операция — nCompleted++
175 Если (bTrackChanges)
177   Записывает в DynamicMeshChange значение ChangeTracker.EndChange()
```

<a id="sym-666335"></a>

## URetriangulateGeometrySelectionCommand::ExecuteCommandForSelection::__anoncf3d675e0102::__anoncf3d675e0202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Commands/RetriangulateGeometrySelectionCommand.cpp, строка 77 · function

```
URetriangulateGeometrySelectionCommand::ExecuteCommandForSelection::__anoncf3d675e0102::__anoncf3d675e0202(int32 TriangleID)
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — [&]
77 Вызывает TriangleList.Add(TriangleID)
```

<a id="sym-666336"></a>

## UConvertToPolygonsToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 48 · function

```
USingleTargetWithSelectionTool * UConvertToPolygonsToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 48–51

```
50 Возвращает NewObject<UConvertToPolygonsTool>(SceneState.ToolManager)
```

<a id="sym-666337"></a>

## UConvertToPolygonsToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 53 · function

```
bool UConvertToPolygonsToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 53–58

```
55 Возвращает USingleTargetWithSelectionToolBuilder::CanBuildTool(SceneState) && SceneState.TargetManager->CountSelectedAndTargetableWithPredicate(SceneState, GetTargetRequirements(), [](UActorComponent& Component) { return !ToolBuilderUtil::IsVolume(Component); }) >= 1
```

<a id="sym-666338"></a>

## UConvertToPolygonsToolBuilder::CanBuildTool::__anonf0fd72120102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 57 · function

```
UConvertToPolygonsToolBuilder::CanBuildTool::__anonf0fd72120102(UActorComponent& Component)
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — []
57 Возвращает !ToolBuilderUtil::IsVolume(Component)
```

<a id="sym-666339"></a>

## FConvertToPolygonsOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 92 · function

```
void FConvertToPolygonsOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 92–214

```
94 Если ((Progress && Progress->Cancelled()) || OriginalMesh.IsValid() == false)
96   Завершает вызов без значения
99 Вызывает OriginalMesh->AccessSharedObject([&](const FDynamicMesh3& ReadMesh) { ResultMesh->Copy(ReadMesh, true, true, true, true); })
104 Если (Progress && Progress->Cancelled())
106   Завершает вызов без значения
109 Если (ConversionMode == EConvertToPolygonsMode::CopyFromLayer)
111   Если (!ensure(SourcePolyGroups.IsValid()))
111     Завершает вызов без значения
112   Перебор — for (int32 tid : ResultMesh->TriangleIndicesItr())
114     Вызывает ResultMesh->SetTriangleGroup(tid, SourcePolyGroups->GetGroup(tid))
116   Завершает вызов без значения
119 Записывает в Generator значение FPolygroupsGenerator(ResultMesh.Get())
120 Записывает в Generator.MinGroupSize значение MinGroupSize
121 Записывает в Generator.InitialGroupID значение InitialGroupID
123 Выбор ветви — switch (ConversionMode)
125   Ветка EConvertToPolygonsMode::FromUVIslands
127     Вызывает Generator.FindPolygroupsFromUVIslands()
128     Выходит из ближайшего цикла или switch — break;
130   Ветка EConvertToPolygonsMode::FromNormalSeams
132     Вызывает Generator.FindPolygroupsFromHardNormalSeams()
133     Выходит из ближайшего цикла или switch — break;
135   Ветка EConvertToPolygonsMode::FromMaterialIDs
137     Вызывает Generator.FindPolygroupsFromMaterialIDs()
138     Выходит из ближайшего цикла или switch — break;
140   Ветка EConvertToPolygonsMode::FromConnectedTris
142     Вызывает Generator.FindPolygroupsFromConnectedTris()
143     Выходит из ближайшего цикла или switch — break;
145   Ветка EConvertToPolygonsMode::FaceNormalDeviation
147     Объявляет — double DotTolerance = 1.0 - FMathd::Cos(AngleTolerance * FMathd::DegToRad);
148     Вызывает Generator.FindPolygroupsFromFaceNormals( DotTolerance, bRespectUVSeams, bRespectHardNormals, bUseAverageGroupNormal)
153     Выходит из ближайшего цикла или switch — break;
155   Ветка EConvertToPolygonsMode::FindPolygons
157     Вызывает Generator.FindSourceMeshPolygonPolygroups( bRespectUVSeams, bRespectHardNormals, QuadMetricClamp, QuadAdjacencyWeight, FMath::Clamp(QuadSearchRounds, 1, 100) )
164     Выходит из ближайшего цикла или switch — break;
166   Ветка EConvertToPolygonsMode::FromFurthestPointSampling
168     Если (bSubdivideExisting)
170       Вызывает OriginalMesh->AccessSharedObject([&](const FDynamicMesh3& ReadMesh) { FPolygroupSet InputGroups(&ReadMesh); Generator.FindPolygroupsFromFurthestPointSampling(NumPoints, WeightingType, WeightingCoeffs, &InputGroups); })
176     Иначе
178       Вызывает Generator.FindPolygroupsFromFurthestPointSampling(NumPoints, WeightingType, WeightingCoeffs, nullptr)
180     Выходит из ближайшего цикла или switch — break;
182   Ветка default
183     Вызывает check(0)
186 Вызывает Generator.FindPolygroupEdges()
188 Если (bCalculateNormals && ConversionMode == EConvertToPolygonsMode::FaceNormalDeviation)
190   Если (ResultMesh->HasAttributes() == false)
192     Вызывает ResultMesh->EnableAttributes()
195   Объявляет — FDynamicMeshNormalOverlay* NormalOverlay = ResultMesh->Attributes()->PrimaryNormals();
196   Вызывает NormalOverlay->ClearElements()
198   Объявляет — FDynamicMeshEditor Editor(ResultMesh.Get());
199   Перебор — for (const TArray<int>& Polygon : Generator.FoundPolygroups)
201     Если (Polygon.IsEmpty())
203       Переходит к следующей итерации — continue;
205     Объявляет — FVector3f Normal = (FVector3f)ResultMesh->GetTriNormal(Polygon[0]);
206     Вызывает Editor.SetTriangleNormals(Polygon, Normal)
209   Объявляет — FMeshNormals Normals(ResultMesh.Get());
210   Вызывает Normals.RecomputeOverlayNormals(ResultMesh->Attributes()->PrimaryNormals())
211   Вызывает Normals.CopyToOverlay(NormalOverlay, false)
```

<a id="sym-666340"></a>

## FConvertToPolygonsOp::CalculateResult::__anonf0fd72120202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 100 · function

```
FConvertToPolygonsOp::CalculateResult::__anonf0fd72120202(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — [&]
101 Вызывает ResultMesh->Copy(ReadMesh, true, true, true, true)
```

<a id="sym-666341"></a>

## FConvertToPolygonsOp::CalculateResult::__anonf0fd72120302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 171 · function

```
FConvertToPolygonsOp::CalculateResult::__anonf0fd72120302(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 171–174

```
170 Захват лямбды — [&]
172 Объявляет — FPolygroupSet InputGroups(&ReadMesh);
173 Вызывает Generator.FindPolygroupsFromFurthestPointSampling(NumPoints, WeightingType, WeightingCoeffs, &InputGroups)
```

<a id="sym-666342"></a>

## FConvertToPolygonsOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 216 · function

```
void FConvertToPolygonsOp::SetTransform(const FTransformSRT3d & Transform)
```

Выполняет присваивание ResultTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–219

```
218 Записывает в ResultTransform значение Transform
```

<a id="sym-666343"></a>

## UConvertToPolygonsOperatorFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 224 · function

```
TUniquePtr<FDynamicMeshOperator> UConvertToPolygonsOperatorFactory::MakeNewOperator()
```

AST · строки 224–237

```
227 Вызывает check(ConvertToPolygonsTool)
230 Объявляет — TUniquePtr<FConvertToPolygonsOp> MeshOp = MakeUnique<FConvertToPolygonsOp>();
233 Вызывает ConvertToPolygonsTool->UpdateOpParameters(*MeshOp)
236 Возвращает MeshOp
```

<a id="sym-666344"></a>

## UConvertToPolygonsTool::UConvertToPolygonsTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 242 · function

```
UConvertToPolygonsTool::UConvertToPolygonsTool()
```

AST · строки 242–245

```
244 Вызывает SetToolDisplayName(LOCTEXT("ConvertToPolygonsToolName", "Generate PolyGroups"))
```

<a id="sym-666345"></a>

## UConvertToPolygonsTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 247 · function

```
bool UConvertToPolygonsTool::CanAccept() const
```

AST · строки 247–250

```
249 Возвращает Super::CanAccept() && (PreviewCompute == nullptr || PreviewCompute->HaveValidResult())
```

<a id="sym-666346"></a>

## UConvertToPolygonsTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 252 · function

```
void UConvertToPolygonsTool::Setup()
```

AST · строки 252–449

```
254 Вызывает UInteractiveTool::Setup()
256 Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target);
258 Записывает в OriginalDynamicMesh значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(UE::ToolTarget::GetDynamicMeshCopy(Target))
261 Записывает в SelectionTriangleROI значение MakeShared<TSet<int32>, ESPMode::ThreadSafe>()
262 Объявляет — TArray<int> TriangleROI;
263 Если (HasGeometrySelection())
265   Объявляет — const FGeometrySelection& InputSelection = GetGeometrySelection();
267   Вызывает UE::Geometry::EnumerateSelectionTriangles(InputSelection, *OriginalDynamicMesh, [&](int32 TriangleID) { SelectionTriangleROI->Add(TriangleID); })
270   Записывает в TriangleROI значение SelectionTriangleROI->Array()
272   Записывает в OriginalSubmesh значение MakeShared<FDynamicSubmesh3, ESPMode::ThreadSafe>(OriginalDynamicMesh.Get(), TriangleROI)
273   Записывает в bUsingSelection значение true
276 Если (bUsingSelection)
278   Записывает в ComputeOperatorSharedMesh значение MakeShared<FSharedConstDynamicMesh3>(&OriginalSubmesh->GetSubmesh())
280 Иначе
282   Записывает в ComputeOperatorSharedMesh значение MakeShared<FSharedConstDynamicMesh3>(OriginalDynamicMesh.Get())
285 Записывает в Settings значение NewObject<UConvertToPolygonsToolProperties>(this)
286 Вызывает Settings->RestoreProperties(this)
287 Вызывает AddToolPropertySource(Settings)
288 Объявляет — FTransform MeshTransform = (FTransform)UE::ToolTarget::GetLocalToWorldTransform(Target);
289 Вызывает UE::ToolTarget::HideSourceObject(Target)
293 Объявляет — UConvertToPolygonsOperatorFactory* ConvertToPolygonsOperatorFactory = NewObject<UConvertToPolygonsOperatorFactory>(this);
294 Записывает в ConvertToPolygonsOperatorFactory->ConvertToPolygonsTool значение this
296 Записывает в PreviewCompute значение NewObject<UMeshOpPreviewWithBackgroundCompute>(ConvertToPolygonsOperatorFactory)
297 Вызывает PreviewCompute->Setup(GetTargetWorld(), ConvertToPolygonsOperatorFactory)
298 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(PreviewCompute->PreviewMesh, Target)
299 Вызывает PreviewCompute->SetIsMeshTopologyConstant(true, EMeshRenderAttributeFlags::Positions | EMeshRenderAttributeFlags::VertexNormals)
302 Вызывает PreviewCompute->PreviewMesh->SetTransform(MeshTransform)
303 Вызывает PreviewCompute->PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
304 Вызывает PreviewCompute->PreviewMesh->UpdatePreview(OriginalDynamicMesh.Get())
306 Вызывает PreviewCompute->ConfigureMaterials(MaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()) )
311 Вызывает PreviewCompute->SetVisibility(true)
314 Вызывает PreviewCompute->OnOpCompleted.AddLambda([this](const FDynamicMeshOperator* MeshOp) { const FConvertToPolygonsOp* ConvertToPolygonsOp = static_cast<const FConvertToPolygonsOp*>(MeshOp); this->PolygonEdges = ConvertToPolygonsOp->Generator.PolygroupEdges; UpdateVisualization(); })
323 Если (bUsingSelection)
326   Записывает в UnmodifiedAreaPreviewMesh значение NewObject<UPreviewMesh>()
327   Вызывает UnmodifiedAreaPreviewMesh->CreateInWorld(GetTargetWorld(), MeshTransform)
328   Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(UnmodifiedAreaPreviewMesh, Target)
329   Вызывает UnmodifiedAreaPreviewMesh->SetMaterials(MaterialSet.Materials)
330   Вызывает UnmodifiedAreaPreviewMesh->EnableSecondaryTriangleBuffers( [this](const FDynamicMesh3* Mesh, int32 TriangleID) { return SelectionTriangleROI->Contains(TriangleID); })
333   Вызывает UnmodifiedAreaPreviewMesh->SetSecondaryBuffersVisibility(false)
334   Вызывает UnmodifiedAreaPreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
335   Вызывает UnmodifiedAreaPreviewMesh->UpdatePreview(OriginalDynamicMesh.Get())
339 Записывает в PreviewGeometry значение NewObject<UPreviewGeometry>(this)
340 Вызывает PreviewGeometry->CreateInWorld(GetTargetWorld(), MeshTransform)
342 Вызывает Settings->WatchProperty(Settings->ConversionMode, [this](EConvertToPolygonsMode) { OnSettingsModified(); })
343 Вызывает Settings->WatchProperty(Settings->bShowGroupColors, [this](bool) { UpdateVisualization(); })
344 Вызывает Settings->WatchProperty(Settings->AngleTolerance, [this](float) { OnSettingsModified(); })
345 Вызывает Settings->WatchProperty(Settings->bUseAverageGroupNormal, [this](float) { OnSettingsModified(); })
346 Вызывает Settings->WatchProperty(Settings->NumPoints, [this](int32) { OnSettingsModified(); })
347 Вызывает Settings->WatchProperty(Settings->bSplitExisting, [this](bool) { OnSettingsModified(); })
348 Вызывает Settings->WatchProperty(Settings->bNormalWeighted, [this](bool) { OnSettingsModified(); })
349 Вызывает Settings->WatchProperty(Settings->NormalWeighting, [this](float) { OnSettingsModified(); })
350 Вызывает Settings->WatchProperty(Settings->MinGroupSize, [this](int32) { OnSettingsModified(); })
351 Вызывает Settings->WatchProperty(Settings->QuadAdjacencyWeight, [this](float) { OnSettingsModified(); })
352 Вызывает Settings->WatchProperty(Settings->QuadMetricClamp, [this](float) { OnSettingsModified(); })
353 Вызывает Settings->WatchProperty(Settings->QuadSearchRounds, [this](int) { OnSettingsModified(); })
354 Вызывает Settings->WatchProperty(Settings->bRespectUVSeams, [this](int) { OnSettingsModified(); })
355 Вызывает Settings->WatchProperty(Settings->bRespectHardNormals, [this](int) { OnSettingsModified(); })
358 Записывает в CopyFromLayerProperties значение NewObject<UPolygroupLayersProperties>(this)
359 Записывает в CopyFromLayerProperties->bSupportLabels значение true
360 Вызывает CopyFromLayerProperties->InitializeGroupLayers(OriginalDynamicMesh.Get())
361 Вызывает CopyFromLayerProperties->WatchProperty(CopyFromLayerProperties->ActiveGroupLayer, [&](FName) { OnSelectedFromGroupLayerChanged(); })
362 Вызывает AddToolPropertySource(CopyFromLayerProperties)
363 Вызывает UpdateFromGroupLayer()
364 Вызывает SetToolPropertySourceEnabled(CopyFromLayerProperties, Settings->ConversionMode == EConvertToPolygonsMode::CopyFromLayer)
367 Вызывает Settings->OptionsList.Reset()
368 Вызывает Settings->OptionsList.Add(UE::PolygroupUtilLocals::DefaultLayer)
369 Если (FDynamicMeshAttributeSet* Attributes = OriginalDynamicMesh->Attributes())
371   Цикл — for (int32 k = 0; k < Attributes->NumPolygroupLayers(); k++)
373     Объявляет — FName Name = Attributes->GetPolygroupLayer(k)->GetName();
374     Вызывает Settings->OptionsList.Add(Name.ToString())
376   Перебор — for (const auto&[Name, LayerAttr]: Attributes->GetTriangleLabelAttributes())
378     Вызывает Settings->OptionsList.Add(Name.ToString())
382 Вызывает Settings->OptionsList.Add(UE::PolygroupUtilLocals::NewLayer)
384 Вызывает Settings->WatchProperty(Settings->GroupLayer, [&](FName NewName) { Settings->bShowNewLayerName = (NewName == UE::PolygroupUtilLocals::NewLayer); if (NewName == UE::PolygroupUtilLocals::DefaultLayer) { Settings->LayerType = EPerTriangleAttributeType::Integer; } else if (NewName != UE::PolygroupUtilLocals::NewLayer) { if (FDynamicMeshAttributeSet* Attributes = OriginalDynamicMesh->Attributes()) { bool bPolygroupFound = false; for (int32 k = 0; k < Attributes->NumPolygroupLayers(); k++) { if (Attributes->GetPolygroupLayer(k)->GetName() == NewName) { Settings->LayerType = EPerTriangleAttributeType::Integer; bPolygroupFound = true; break; } } if (!bPolygroupFound) { if (Attributes->FindTriangleLabelAttribute(NewName)) { Settings->LayerType = EPerTriangleAttributeType::Label; } } } } })
418 Если (bUsingSelection)
420   Записывает в GeometrySelectionVizProperties значение NewObject<UGeometrySelectionVisualizationProperties>(this)
421   Вызывает GeometrySelectionVizProperties->RestoreProperties(this)
422   Вызывает AddToolPropertySource(GeometrySelectionVizProperties)
423   Вызывает GeometrySelectionVizProperties->Initialize(this)
424   Записывает в GeometrySelectionVizProperties->bEnableShowTriangleROIBorder значение true
425   Записывает в GeometrySelectionVizProperties->SelectionElementType значение static_cast<EGeometrySelectionElementType>(GeometrySelection.ElementType)
426   Записывает в GeometrySelectionVizProperties->SelectionTopologyType значение static_cast<EGeometrySelectionTopologyType>(GeometrySelection.TopologyType)
428   Записывает в GeometrySelectionViz значение NewObject<UPreviewGeometry>(this)
429   Вызывает GeometrySelectionViz->CreateInWorld(GetTargetWorld(), MeshTransform)
430   Вызывает UE::Geometry::InitializeGeometrySelectionVisualization( GeometrySelectionViz, GeometrySelectionVizProperties, *OriginalDynamicMesh, GeometrySelection, nullptr, nullptr, &TriangleROI)
441 Вызывает PreviewCompute->InvalidateResult()
444 Вызывает UpdateVisualization()
446 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool", "Cluster triangles of the Mesh into PolyGroups using various strategies"), EToolMessageLevel::UserNotification)
```

<a id="sym-666347"></a>

## UConvertToPolygonsTool::Setup::__anonf0fd72120402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 268 · function

```
UConvertToPolygonsTool::Setup::__anonf0fd72120402(int32 TriangleID)
```

Лямбда AST · строки 268–268

```
268 Захват лямбды — [&]
268 Вызывает SelectionTriangleROI->Add(TriangleID)
```

<a id="sym-666348"></a>

## UConvertToPolygonsTool::Setup::__anonf0fd72120502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 315 · function

```
UConvertToPolygonsTool::Setup::__anonf0fd72120502(const FDynamicMeshOperator* MeshOp)
```

Лямбда AST · строки 315–319

```
314 Захват лямбды — [this]
316 Объявляет — const FConvertToPolygonsOp* ConvertToPolygonsOp = static_cast<const FConvertToPolygonsOp*>(MeshOp);
317 Записывает в this->PolygonEdges значение ConvertToPolygonsOp->Generator.PolygroupEdges
318 Вызывает UpdateVisualization()
```

<a id="sym-666349"></a>

## UConvertToPolygonsTool::Setup::__anonf0fd72120602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 330 · function

```
UConvertToPolygonsTool::Setup::__anonf0fd72120602(const FDynamicMesh3* Mesh, int32 TriangleID)
```

Лямбда AST · строки 330–332

```
330 Захват лямбды — [this]
331 Возвращает SelectionTriangleROI->Contains(TriangleID)
```

<a id="sym-666350"></a>

## UConvertToPolygonsTool::Setup::__anonf0fd72120702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 342 · function

```
UConvertToPolygonsTool::Setup::__anonf0fd72120702(EConvertToPolygonsMode)
```

Лямбда AST · строки 342–342

```
342 Захват лямбды — [this]
342 Вызывает OnSettingsModified()
```

<a id="sym-666351"></a>

## UConvertToPolygonsTool::Setup::__anonf0fd72120802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 343 · function

```
UConvertToPolygonsTool::Setup::__anonf0fd72120802(bool)
```

Лямбда AST · строки 343–343

```
343 Захват лямбды — [this]
343 Вызывает UpdateVisualization()
```

<a id="sym-666352"></a>

## UConvertToPolygonsTool::Setup::__anonf0fd72120902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 344 · function

```
UConvertToPolygonsTool::Setup::__anonf0fd72120902(float)
```

Лямбда AST · строки 344–344

```
344 Захват лямбды — [this]
344 Вызывает OnSettingsModified()
```

<a id="sym-666353"></a>

## UConvertToPolygonsTool::Setup::__anonf0fd72120a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 345 · function

```
UConvertToPolygonsTool::Setup::__anonf0fd72120a02(float)
```

Лямбда AST · строки 345–345

```
345 Захват лямбды — [this]
345 Вызывает OnSettingsModified()
```

<a id="sym-666354"></a>

## UConvertToPolygonsTool::Setup::__anonf0fd72120b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 346 · function

```
UConvertToPolygonsTool::Setup::__anonf0fd72120b02(int32)
```

Лямбда AST · строки 346–346

```
346 Захват лямбды — [this]
346 Вызывает OnSettingsModified()
```

<a id="sym-666355"></a>

## UConvertToPolygonsTool::Setup::__anonf0fd72120c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 347 · function

```
UConvertToPolygonsTool::Setup::__anonf0fd72120c02(bool)
```

Лямбда AST · строки 347–347

```
347 Захват лямбды — [this]
347 Вызывает OnSettingsModified()
```

<a id="sym-666356"></a>

## UConvertToPolygonsTool::Setup::__anonf0fd72120d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 348 · function

```
UConvertToPolygonsTool::Setup::__anonf0fd72120d02(bool)
```

Лямбда AST · строки 348–348

```
348 Захват лямбды — [this]
348 Вызывает OnSettingsModified()
```

<a id="sym-666357"></a>

## UConvertToPolygonsTool::Setup::__anonf0fd72120e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 349 · function

```
UConvertToPolygonsTool::Setup::__anonf0fd72120e02(float)
```

Лямбда AST · строки 349–349

```
349 Захват лямбды — [this]
349 Вызывает OnSettingsModified()
```

<a id="sym-666358"></a>

## UConvertToPolygonsTool::Setup::__anonf0fd72120f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 350 · function

```
UConvertToPolygonsTool::Setup::__anonf0fd72120f02(int32)
```

Лямбда AST · строки 350–350

```
350 Захват лямбды — [this]
350 Вызывает OnSettingsModified()
```

<a id="sym-666359"></a>

## UConvertToPolygonsTool::Setup::__anonf0fd72121002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 351 · function

```
UConvertToPolygonsTool::Setup::__anonf0fd72121002(float)
```

Лямбда AST · строки 351–351

```
351 Захват лямбды — [this]
351 Вызывает OnSettingsModified()
```

<a id="sym-666360"></a>

## UConvertToPolygonsTool::Setup::__anonf0fd72121102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 352 · function

```
UConvertToPolygonsTool::Setup::__anonf0fd72121102(float)
```

Лямбда AST · строки 352–352

```
352 Захват лямбды — [this]
352 Вызывает OnSettingsModified()
```

<a id="sym-666361"></a>

## UConvertToPolygonsTool::Setup::__anonf0fd72121202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 353 · function

```
UConvertToPolygonsTool::Setup::__anonf0fd72121202(int)
```

Лямбда AST · строки 353–353

```
353 Захват лямбды — [this]
353 Вызывает OnSettingsModified()
```

<a id="sym-666362"></a>

## UConvertToPolygonsTool::Setup::__anonf0fd72121302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 354 · function

```
UConvertToPolygonsTool::Setup::__anonf0fd72121302(int)
```

Лямбда AST · строки 354–354

```
354 Захват лямбды — [this]
354 Вызывает OnSettingsModified()
```

<a id="sym-666363"></a>

## UConvertToPolygonsTool::Setup::__anonf0fd72121402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 355 · function

```
UConvertToPolygonsTool::Setup::__anonf0fd72121402(int)
```

Лямбда AST · строки 355–355

```
355 Захват лямбды — [this]
355 Вызывает OnSettingsModified()
```

<a id="sym-666364"></a>

## UConvertToPolygonsTool::Setup::__anonf0fd72121502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 361 · function

```
UConvertToPolygonsTool::Setup::__anonf0fd72121502(FName)
```

Лямбда AST · строки 361–361

```
361 Захват лямбды — [&]
361 Вызывает OnSelectedFromGroupLayerChanged()
```

<a id="sym-666365"></a>

## UConvertToPolygonsTool::Setup::__anonf0fd72121602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 385 · function

```
UConvertToPolygonsTool::Setup::__anonf0fd72121602(FName NewName)
```

Лямбда AST · строки 385–416

```
384 Захват лямбды — [&]
386 Записывает в Settings->bShowNewLayerName значение (NewName == UE::PolygroupUtilLocals::NewLayer)
388 Если (NewName == UE::PolygroupUtilLocals::DefaultLayer)
390   Записывает в Settings->LayerType значение EPerTriangleAttributeType::Integer
392 Иначе
392   Если (NewName != UE::PolygroupUtilLocals::NewLayer)
394     Если (FDynamicMeshAttributeSet* Attributes = OriginalDynamicMesh->Attributes())
396       Объявляет — bool bPolygroupFound = false;
397       Цикл — for (int32 k = 0; k < Attributes->NumPolygroupLayers(); k++)
399         Если (Attributes->GetPolygroupLayer(k)->GetName() == NewName)
401           Записывает в Settings->LayerType значение EPerTriangleAttributeType::Integer
402           Записывает в bPolygroupFound значение true
403           Выходит из ближайшего цикла или switch — break;
407       Если (!bPolygroupFound)
409         Если (Attributes->FindTriangleLabelAttribute(NewName))
411           Записывает в Settings->LayerType значение EPerTriangleAttributeType::Label
```

<a id="sym-666366"></a>

## UConvertToPolygonsTool::UpdateOpParameters

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 451 · function

```
void UConvertToPolygonsTool::UpdateOpParameters(FConvertToPolygonsOp & ConvertToPolygonsOp) const
```

AST · строки 451–486

```
453 Записывает в ConvertToPolygonsOp.bCalculateNormals значение Settings->bCalculateNormals
454 Записывает в ConvertToPolygonsOp.ConversionMode значение Settings->ConversionMode
455 Записывает в ConvertToPolygonsOp.AngleTolerance значение Settings->AngleTolerance
456 Записывает в ConvertToPolygonsOp.bUseAverageGroupNormal значение Settings->bUseAverageGroupNormal
457 Записывает в ConvertToPolygonsOp.NumPoints значение Settings->NumPoints
458 Записывает в ConvertToPolygonsOp.bSubdivideExisting значение Settings->bSplitExisting
459 Записывает в ConvertToPolygonsOp.WeightingType значение (Settings->bNormalWeighted) ? FPolygroupsGenerator::EWeightingType::NormalDeviation : FPolygroupsGenerator::EWeightingType::None
460 Записывает в ConvertToPolygonsOp.WeightingCoeffs значение FVector3d(Settings->NormalWeighting, 1.0, 1.0)
461 Записывает в ConvertToPolygonsOp.MinGroupSize значение Settings->MinGroupSize
462 Записывает в ConvertToPolygonsOp.QuadMetricClamp значение Settings->QuadMetricClamp
463 Записывает в ConvertToPolygonsOp.QuadAdjacencyWeight значение Settings->QuadAdjacencyWeight
464 Записывает в ConvertToPolygonsOp.QuadSearchRounds значение Settings->QuadSearchRounds
465 Записывает в ConvertToPolygonsOp.bRespectUVSeams значение Settings->bRespectUVSeams
466 Записывает в ConvertToPolygonsOp.bRespectHardNormals значение Settings->bRespectHardNormals
468 Записывает в ConvertToPolygonsOp.OriginalMesh значение ComputeOperatorSharedMesh
470 Если (bUsingSelection)
472   Записывает в ConvertToPolygonsOp.InitialGroupID значение OriginalDynamicMesh->MaxGroupID()
475 Если (ActiveFromGroupSetAdapter.IsValid())
477   Записывает в ConvertToPolygonsOp.SourcePolyGroups значение ActiveFromGroupSetAdapter
478   Если (bUsingSelection)
480     Записывает в ConvertToPolygonsOp.InitialGroupID значение ActiveFromGroupSetAdapter->GetMaxGroupID()
484 Объявляет — FTransform LocalToWorld = (FTransform)UE::ToolTarget::GetLocalToWorldTransform(Target);
485 Вызывает ConvertToPolygonsOp.SetTransform(LocalToWorld)
```

<a id="sym-666367"></a>

## UConvertToPolygonsTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 490 · function

```
void UConvertToPolygonsTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 490–562

```
492 Вызывает Settings->SaveProperties(this)
493 Вызывает UE::ToolTarget::ShowSourceObject(Target)
495 Если (PreviewGeometry)
497   Вызывает PreviewGeometry->Disconnect()
498   Записывает в PreviewGeometry значение nullptr
501 Если (UnmodifiedAreaPreviewMesh != nullptr)
503   Вызывает UnmodifiedAreaPreviewMesh->Disconnect()
504   Записывает в UnmodifiedAreaPreviewMesh значение nullptr
507 Если (PreviewCompute)
509   Объявляет — FDynamicMeshOpResult Result = PreviewCompute->Shutdown();
510   Если (ShutdownType == EToolShutdownType::Accept)
512     Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("ConvertToPolygonsToolTransactionName", "Find PolyGroups"))
513     Объявляет — FDynamicMesh3* DynamicMeshResult = Result.Mesh.Get();
514     Если (ensure(DynamicMeshResult != nullptr))
516       Если (Settings->GroupLayer != UE::PolygroupUtilLocals::DefaultLayer)
518         Вызывает DoUpdateMeshAttribute(*DynamicMeshResult)
520       Иначе
524         Если (bUsingSelection)
526           Перебор — for (int32 tid : *SelectionTriangleROI)
528             Объявляет — int32 GroupID = DynamicMeshResult->GetTriangleGroup(OriginalSubmesh->MapTriangleToSubmesh(tid));
529             Вызывает OriginalDynamicMesh->SetTriangleGroup(tid, GroupID)
531           Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, *OriginalDynamicMesh, true)
533         Иначе
535           Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, *DynamicMeshResult, true)
540     Если (bUsingSelection)
544       Объявляет — FGeometrySelection OutputSelection;
545       Перебор — for (int32 tid : *SelectionTriangleROI)
547         Вызывает OutputSelection.Selection.Add(FGeoSelectionID::MeshTriangle(tid).Encoded())
549       Вызывает UE::Geometry::SetToolOutputGeometrySelectionForTarget(this, Target, OutputSelection)
552     Вызывает GetToolManager()->EndUndoTransaction()
556 Если (ComputeOperatorSharedMesh.IsValid())
558   Вызывает ComputeOperatorSharedMesh->ReleaseSharedObject()
561 Вызывает Super::OnShutdown(ShutdownType)
```

<a id="sym-666368"></a>

## UConvertToPolygonsTool::OnSettingsModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 564 · function

```
void UConvertToPolygonsTool::OnSettingsModified()
```

AST · строки 564–569

```
566 Вызывает SetToolPropertySourceEnabled(CopyFromLayerProperties, Settings->ConversionMode == EConvertToPolygonsMode::CopyFromLayer)
568 Вызывает PreviewCompute->InvalidateResult()
```

<a id="sym-666369"></a>

## UConvertToPolygonsTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 572 · function

```
void UConvertToPolygonsTool::OnTick(float DeltaTime)
```

AST · строки 572–577

```
574 Вызывает Super::OnTick(DeltaTime)
576 Вызывает PreviewCompute->Tick(DeltaTime)
```

<a id="sym-666370"></a>

## UConvertToPolygonsTool::OnSelectedFromGroupLayerChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 580 · function

```
void UConvertToPolygonsTool::OnSelectedFromGroupLayerChanged()
```

AST · строки 580–584

```
582 Вызывает UpdateFromGroupLayer()
583 Вызывает PreviewCompute->InvalidateResult()
```

<a id="sym-666371"></a>

## UConvertToPolygonsTool::UpdateFromGroupLayer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 586 · function

```
void UConvertToPolygonsTool::UpdateFromGroupLayer()
```

AST · строки 586–611

```
588 Вызывает ComputeOperatorSharedMesh->AccessSharedObject([&](const FDynamicMesh3& ReadMesh) { if (CopyFromLayerProperties->HasSelectedPolygroup() == false) { ActiveFromGroupSetAdapter = MakeShared<FPolygroupLayerAdapter, ESPMode::ThreadSafe>(&ReadMesh, nullptr); } else { const FName SelectedName = CopyFromLayerProperties->ActiveGroupLayer; const FDynamicMeshPolygroupAttribute* FoundAttrib = FindPolygroupLayerByName(ReadMesh, SelectedName); if (!FoundAttrib) { if (const FDynamicMeshTriangleLabelAttribute* Labels = FindTriangleLabelLayerByName(ReadMesh, SelectedName)) { ActiveFromGroupSetAdapter = MakeShared<FTriangleReadOnlyLabelAdapter>(&ReadMesh, Labels); return; } } ensureMsgf(FoundAttrib, TEXT("Selected Attribute Not Found! Falling back to Default group layer.")); ActiveFromGroupSetAdapter = MakeShared<FPolygroupLayerAdapter, ESPMode::ThreadSafe>(&ReadMesh, FoundAttrib); } })
```

<a id="sym-666372"></a>

## UConvertToPolygonsTool::UpdateFromGroupLayer::__anonf0fd72121702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 589 · function

```
UConvertToPolygonsTool::UpdateFromGroupLayer::__anonf0fd72121702(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 589–610

```
588 Захват лямбды — [&]
590 Если (CopyFromLayerProperties->HasSelectedPolygroup() == false)
592   Записывает в ActiveFromGroupSetAdapter значение MakeShared<FPolygroupLayerAdapter, ESPMode::ThreadSafe>(&ReadMesh, nullptr)
594 Иначе
596   Объявляет — const FName SelectedName = CopyFromLayerProperties->ActiveGroupLayer;
597   Объявляет — const FDynamicMeshPolygroupAttribute* FoundAttrib = FindPolygroupLayerByName(ReadMesh, SelectedName);
598   Если (!FoundAttrib)
600     Если (const FDynamicMeshTriangleLabelAttribute* Labels = FindTriangleLabelLayerByName(ReadMesh, SelectedName))
602       Записывает в ActiveFromGroupSetAdapter значение MakeShared<FTriangleReadOnlyLabelAdapter>(&ReadMesh, Labels)
603       Завершает вызов без значения
607   Вызывает ensureMsgf(FoundAttrib, TEXT("Selected Attribute Not Found! Falling back to Default group layer."))
608   Записывает в ActiveFromGroupSetAdapter значение MakeShared<FPolygroupLayerAdapter, ESPMode::ThreadSafe>(&ReadMesh, FoundAttrib)
```

<a id="sym-666373"></a>

## UConvertToPolygonsTool::UpdateVisualization

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 614 · function

```
void UConvertToPolygonsTool::UpdateVisualization()
```

AST · строки 614–656

```
616 Если (!PreviewCompute)
618   Завершает вызов без значения
621 Объявляет — IMaterialProvider* MaterialTarget = Cast<IMaterialProvider>(Target);
622 Объявляет — FComponentMaterialSet MaterialSet;
623 Если (Settings->bShowGroupColors)
625   Объявляет — int32 NumMaterials = MaterialTarget->GetNumMaterials();
626   Цикл — for (int32 i = 0; i < NumMaterials; ++i)
628     Вызывает MaterialSet.Materials.Add(ToolSetupUtil::GetVertexColorMaterial(GetToolManager()))
630   Вызывает PreviewCompute->PreviewMesh->SetTriangleColorFunction([this](const FDynamicMesh3* Mesh, int TriangleID) { return LinearColors::SelectFColor(Mesh->GetTriangleGroup(TriangleID)); }, UPreviewMesh::ERenderUpdateMode::FastUpdate)
636 Иначе
638   Вызывает MaterialTarget->GetMaterialSet(MaterialSet)
639   Вызывает PreviewCompute->PreviewMesh->ClearTriangleColorFunction(UPreviewMesh::ERenderUpdateMode::FastUpdate)
641 Вызывает PreviewCompute->ConfigureMaterials(MaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()))
644 Объявляет — FColor GroupLineColor = FColor::Red;
645 Объявляет — float GroupLineThickness = 2.0f;
647 Вызывает ComputeOperatorSharedMesh->AccessSharedObject([&](const FDynamicMesh3& ReadMesh) { PreviewGeometry->CreateOrUpdateLineSet(TEXT("GroupBorders"), PolygonEdges.Num(), [&](int32 k, TArray<FRenderableLine>& LinesOut) { FVector3d A, B; ReadMesh.GetEdgeV(PolygonEdges[k], A, B); LinesOut.Add(FRenderableLine(A, B, GroupLineColor, GroupLineThickness)); }, 1); })
```

<a id="sym-666374"></a>

## UConvertToPolygonsTool::UpdateVisualization::__anonf0fd72121802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 631 · function

```
UConvertToPolygonsTool::UpdateVisualization::__anonf0fd72121802(const FDynamicMesh3* Mesh, int TriangleID)
```

Лямбда AST · строки 631–633

```
630 Захват лямбды — [this]
632 Возвращает LinearColors::SelectFColor(Mesh->GetTriangleGroup(TriangleID))
```

<a id="sym-666375"></a>

## UConvertToPolygonsTool::UpdateVisualization::__anonf0fd72121902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 648 · function

```
UConvertToPolygonsTool::UpdateVisualization::__anonf0fd72121902(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 648–655

```
647 Захват лямбды — [&]
649 Вызывает PreviewGeometry->CreateOrUpdateLineSet(TEXT("GroupBorders"), PolygonEdges.Num(), [&](int32 k, TArray<FRenderableLine>& LinesOut) { FVector3d A, B; ReadMesh.GetEdgeV(PolygonEdges[k], A, B); LinesOut.Add(FRenderableLine(A, B, GroupLineColor, GroupLineThickness)); }, 1)
```

<a id="sym-666376"></a>

## UConvertToPolygonsTool::UpdateVisualization::__anonf0fd72121902::__anonf0fd72121a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 650 · function

```
UConvertToPolygonsTool::UpdateVisualization::__anonf0fd72121902::__anonf0fd72121a02(int32 k, TArray<FRenderableLine>& LinesOut)
```

Лямбда AST · строки 650–654

```
650 Захват лямбды — [&]
651 Объявляет — FVector3d A, B;
652 Вызывает ReadMesh.GetEdgeV(PolygonEdges[k], A, B)
653 Вызывает LinesOut.Add(FRenderableLine(A, B, GroupLineColor, GroupLineThickness))
```

<a id="sym-666377"></a>

## UConvertToPolygonsTool::DoUpdateMeshAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 658 · function

```
void UConvertToPolygonsTool::DoUpdateMeshAttribute(const FDynamicMesh3 & InMesh) const
```

AST · строки 658–773

```
660 Если (Settings->GroupLayer == UE::PolygroupUtilLocals::DefaultLayer)
662   Завершает вызов без значения
665 Объявляет — FDynamicMesh3 UseResultMesh = *OriginalDynamicMesh;
666 Если (UseResultMesh.HasAttributes() == false)
668   Вызывает UseResultMesh.EnableAttributes()
671 Выбор ветви — switch(Settings->LayerType)
673   Ветка EPerTriangleAttributeType::Integer
676     Объявляет — FDynamicMeshPolygroupAttribute* UseAttribLayer = nullptr;
677     Если (Settings->GroupLayer == UE::PolygroupUtilLocals::NewLayer)
680       Объявляет — int32 TargetLayerIdx = UseResultMesh.Attributes()->NumPolygroupLayers();
681       Вызывает UseResultMesh.Attributes()->SetNumPolygroupLayers(TargetLayerIdx + 1)
682       Записывает в UseAttribLayer значение UseResultMesh.Attributes()->GetPolygroupLayer(TargetLayerIdx)
683       Объявляет — FString UseUniqueName = MakeUniqueGroupLayerName(UseResultMesh, Settings->NewLayerName);
684       Вызывает UseAttribLayer->SetName( FName(UseUniqueName) )
686     Иначе
688       Записывает в UseAttribLayer значение FindPolygroupLayerByName(UseResultMesh, Settings->GroupLayer)
691     Если (UseAttribLayer)
694       Если (bUsingSelection)
696         Перебор — for (int32 tid : *SelectionTriangleROI)
698           Объявляет — int32 GroupID = InMesh.GetTriangleGroup(OriginalSubmesh->MapTriangleToSubmesh(tid));
699           Вызывает UseAttribLayer->SetValue(tid, GroupID)
702       Иначе
704         Перебор — for (int32 tid : UseResultMesh.TriangleIndicesItr())
706           Вызывает UseAttribLayer->SetValue(tid, InMesh.GetTriangleGroup(tid))
709       Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, UseResultMesh, true)
711     Иначе
715       Вызывает UE_LOGF(LogGeometry, Warning, "Output group layer missing?")
717     Завершает вызов без значения
719   Ветка EPerTriangleAttributeType::Label
722     Объявляет — FDynamicMeshTriangleLabelAttribute* LabelLayer = [&UseResultMesh, LayerName = Settings->GroupLayer, NewName = Settings->NewLayerName] { if (LayerName == UE::PolygroupUtilLocals::NewLayer) { FName NewAttrName(NewName); int32 NumberCounter = 0; while (UseResultMesh.Attributes()->FindTriangleLabelAttribute(NewAttrName)) { NewAttrName.SetNumber(NumberCounter++); } FDynamicMeshTriangleLabelAttribute* NewAttr = new FDynamicMeshTriangleLabelAttribute(&UseResultMesh); UseResultMesh.Attributes()->AttachTriangleLabelAttribute(NewAttrName, NewAttr); return NewAttr; } return UseResultMesh.Attributes()->FindTriangleLabelAttribute(LayerName); }();
740     Если (LabelLayer)
742       Объявляет — FTriangleLabelAdapter LabelAdapter(&UseResultMesh, LabelLayer);
745       Если (bUsingSelection)
747         Перебор — for (int32 tid : *SelectionTriangleROI)
749           Объявляет — int32 GroupID = InMesh.GetTriangleGroup(OriginalSubmesh->MapTriangleToSubmesh(tid));
750           Вызывает LabelAdapter.SetGroup(tid, GroupID)
753       Иначе
755         Перебор — for (int32 tid : UseResultMesh.TriangleIndicesItr())
757           Вызывает LabelAdapter.SetGroup(tid, InMesh.GetTriangleGroup(tid))
760       Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, UseResultMesh, true)
762     Иначе
766       Вызывает UE_LOGF(LogGeometry, Warning, "Output group layer missing?")
768     Завершает вызов без значения
770   Ветка default
771     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-666378"></a>

## UConvertToPolygonsTool::DoUpdateMeshAttribute::__anonf0fd72121b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ConvertToPolygonsTool.cpp, строка 723 · function

```
UConvertToPolygonsTool::DoUpdateMeshAttribute::__anonf0fd72121b02
```

Лямбда AST · строки 723–738

```
722 Захват лямбды — [&UseResultMesh, LayerName = Settings->GroupLayer, NewName = Settings->NewLayerName]
724 Если (LayerName == UE::PolygroupUtilLocals::NewLayer)
726   Объявляет — FName NewAttrName(NewName);
727   Объявляет — int32 NumberCounter = 0;
728   Цикл с условием — while (UseResultMesh.Attributes()->FindTriangleLabelAttribute(NewAttrName))
730     Вызывает NewAttrName.SetNumber(NumberCounter++)
732   Объявляет — FDynamicMeshTriangleLabelAttribute* NewAttr = new FDynamicMeshTriangleLabelAttribute(&UseResultMesh);
733   Вызывает UseResultMesh.Attributes()->AttachTriangleLabelAttribute(NewAttrName, NewAttr)
734   Возвращает NewAttr
737 Возвращает UseResultMesh.Attributes()->FindTriangleLabelAttribute(LayerName)
```

<a id="sym-666379"></a>

## UCutMeshWithMeshTool::SetupProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CutMeshWithMeshTool.cpp, строка 39 · function

```
void UCutMeshWithMeshTool::SetupProperties()
```

AST · строки 39–59

```
41 Вызывает Super::SetupProperties()
43 Записывает в CutProperties значение NewObject<UCutMeshWithMeshToolProperties>(this)
44 Вызывает CutProperties->RestoreProperties(this)
45 Вызывает AddToolPropertySource(CutProperties)
47 Вызывает SetToolDisplayName(LOCTEXT("CutMeshWithMeshToolName", "Cut With Mesh"))
48 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool", "Cut the first input mesh with the second input mesh. Use the transform gizmos to modify the position and orientation of the input objects."), EToolMessageLevel::UserNotification)
54 Записывает в IntersectPreviewMesh значение NewObject<UPreviewMesh>(this)
55 Вызывает IntersectPreviewMesh->CreateInWorld(GetTargetWorld(), FTransform::Identity)
56 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(IntersectPreviewMesh, nullptr)
57 Вызывает IntersectPreviewMesh->SetVisible(true)
58 Вызывает IntersectPreviewMesh->SetMaterial(ToolSetupUtil::GetDefaultBrushVolumeMaterial(GetToolManager()))
```

<a id="sym-666380"></a>

## UCutMeshWithMeshTool::SaveProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CutMeshWithMeshTool.cpp, строка 61 · function

```
void UCutMeshWithMeshTool::SaveProperties()
```

AST · строки 61–67

```
63 Вызывает Super::SaveProperties()
64 Вызывает CutProperties->SaveProperties(this)
66 Вызывает IntersectPreviewMesh->Disconnect()
```

<a id="sym-666381"></a>

## UCutMeshWithMeshTool::ConvertInputsAndSetPreviewMaterials

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CutMeshWithMeshTool.cpp, строка 70 · function

```
void UCutMeshWithMeshTool::ConvertInputsAndSetPreviewMaterials(bool bSetPreviewMesh)
```

AST · строки 70–155

```
74 Вызывает SetToolPropertySourceEnabled(HandleSourcesProperties, false)
75 Вызывает SetToolPropertySourceEnabled(OutputTypeProperties, false)
77 Объявляет — FComponentMaterialSet AllMaterialSet;
78 Объявляет — TArray<TArray<int>> MaterialRemap;
78 Вызывает MaterialRemap.SetNum(Targets.Num())
80 Если (!CutProperties->bUseFirstMeshMaterials)
83   Объявляет — TMap<UMaterialInterface*, int> KnownMaterials;
84   Цикл — for (int ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
86     Объявляет — const FComponentMaterialSet ComponentMaterialSet = UE::ToolTarget::GetMaterialSet(Targets[ComponentIdx]);
87     Перебор — for (UMaterialInterface* Mat : ComponentMaterialSet.Materials)
89       Объявляет — int* FoundMatIdx = KnownMaterials.Find(Mat);
90       Объявляет — int MatIdx;
91       Если (FoundMatIdx)
93         Записывает в MatIdx значение *FoundMatIdx
95       Иначе
97         Записывает в MatIdx значение AllMaterialSet.Materials.Add(Mat)
98         Вызывает KnownMaterials.Add(Mat, MatIdx)
100       Вызывает MaterialRemap[ComponentIdx].Add(MatIdx)
104 Иначе
106   Записывает в AllMaterialSet значение UE::ToolTarget::GetMaterialSet(Targets[0])
107   Цикл — for (int MatIdx = 0; MatIdx < AllMaterialSet.Materials.Num(); MatIdx++)
109     Вызывает MaterialRemap[0].Add(MatIdx)
111   Цикл — for (int ComponentIdx = 1; ComponentIdx < Targets.Num(); ComponentIdx++)
113     Вызывает MaterialRemap[ComponentIdx].Init(0, Cast<IMaterialProvider>(Targets[ComponentIdx])->GetNumMaterials())
117 Цикл — for (int ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
119   Объявляет — TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> Mesh = MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>();
120   Записывает в *Mesh значение UE::ToolTarget::GetDynamicMeshCopy(Targets[ComponentIdx])
123   Вызывает Mesh->EnableAttributes()
124   Вызывает Mesh->Attributes()->EnableMaterialID()
125   Объявляет — FDynamicMeshMaterialAttribute* MaterialIDs = Mesh->Attributes()->GetMaterialID();
126   Объявляет — int32 NumComponentMaterials = MaterialRemap[ComponentIdx].Num();
128   Если (NumComponentMaterials > 0)
130     Перебор — for (int TID : Mesh->TriangleIndicesItr())
132       Объявляет — int32 MID = MaterialIDs->GetValue(TID);
133       Вызывает MaterialIDs->SetValue(TID, MaterialRemap[ComponentIdx][MID >= 0 && MID < NumComponentMaterials ? MID : 0])
137   Если (ComponentIdx == 0)
139     Записывает в OriginalTargetMesh значение Mesh
141   Иначе
143     Записывает в OriginalCuttingMesh значение Mesh
146 Вызывает Preview->ConfigureMaterials(AllMaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()))
149 Если (Cast<IAssetBackedTarget>(Targets[0]) != nullptr && Cast<IAssetBackedTarget>(Targets[0])->HasSameSourceData(Targets[1]))
151   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("SameSourceError", "WARNING: Both input meshes have the same Asset; both inputs will be affected."), EToolMessageLevel::UserWarning)
```

<a id="sym-666382"></a>

## FCutMeshWithMeshOp::~FCutMeshWithMeshOp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CutMeshWithMeshTool.cpp, строка 163 · function

```
FCutMeshWithMeshOp::~FCutMeshWithMeshOp()
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-666383"></a>

## FCutMeshWithMeshOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CutMeshWithMeshTool.cpp, строка 174 · function

```
void FCutMeshWithMeshOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 174–215

```
176 Объявляет — TUniquePtr<FBooleanMeshesOp> SubtractOp = MakeUnique<FBooleanMeshesOp>();
177 Записывает в SubtractOp->CSGOperation значение ECSGOperation::DifferenceAB
178 Записывает в SubtractOp->bAttemptFixHoles значение bAttemptToFixHoles
179 Записывает в SubtractOp->bTryCollapseExtraEdges значение bCollapseExtraEdges
180 Записывает в SubtractOp->WindingThreshold значение WindingThreshold
181 Вызывает SubtractOp->Meshes.Add(TargetMesh)
182 Вызывает SubtractOp->Transforms.Add(TargetMeshTransform)
183 Вызывает SubtractOp->Meshes.Add(CuttingMesh)
184 Вызывает SubtractOp->Transforms.Add(CuttingMeshTransform)
186 Объявляет — TUniquePtr<FBooleanMeshesOp> IntersectOp = MakeUnique<FBooleanMeshesOp>();
187 Записывает в IntersectOp->CSGOperation значение ECSGOperation::Intersect
188 Записывает в IntersectOp->bAttemptFixHoles значение bAttemptToFixHoles
189 Записывает в IntersectOp->bTryCollapseExtraEdges значение bCollapseExtraEdges
190 Записывает в IntersectOp->WindingThreshold значение WindingThreshold
191 Вызывает IntersectOp->Meshes.Add(TargetMesh)
192 Вызывает IntersectOp->Transforms.Add(TargetMeshTransform)
193 Вызывает IntersectOp->Meshes.Add(CuttingMesh)
194 Вызывает IntersectOp->Transforms.Add(CuttingMeshTransform)
196 Объявляет — TFuture<void> SubtractFuture = Async(CutMeshWithMeshToolAsyncExecTarget, [&]() { SubtractOp->CalculateResult(Progress); });
200 Объявляет — TFuture<void> IntersectFuture = Async(CutMeshWithMeshToolAsyncExecTarget, [&]() { IntersectOp->CalculateResult(Progress); });
205 Вызывает SubtractFuture.Wait()
206 Вызывает IntersectFuture.Wait()
208 Записывает в this->ResultMesh значение SubtractOp->ExtractResult()
209 Вызывает SetResultTransform(SubtractOp->GetResultTransform())
211 Записывает в IntersectMesh значение IntersectOp->ExtractResult()
213 Записывает в CreatedSubtractBoundaryEdges значение SubtractOp->GetCreatedBoundaryEdges()
214 Записывает в CreatedIntersectBoundaryEdges значение IntersectOp->GetCreatedBoundaryEdges()
```

<a id="sym-666384"></a>

## FCutMeshWithMeshOp::CalculateResult::__anon12434b350202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CutMeshWithMeshTool.cpp, строка 197 · function

```
FCutMeshWithMeshOp::CalculateResult::__anon12434b350202()
```

Лямбда AST · строки 197–199

```
196 Захват лямбды — [&]
198 Вызывает SubtractOp->CalculateResult(Progress)
```

<a id="sym-666385"></a>

## FCutMeshWithMeshOp::CalculateResult::__anon12434b350302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CutMeshWithMeshTool.cpp, строка 201 · function

```
FCutMeshWithMeshOp::CalculateResult::__anon12434b350302()
```

Лямбда AST · строки 201–203

```
200 Захват лямбды — [&]
202 Вызывает IntersectOp->CalculateResult(Progress)
```

<a id="sym-666386"></a>

## UCutMeshWithMeshTool::SetPreviewCallbacks

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CutMeshWithMeshTool.cpp, строка 226 · function

```
void UCutMeshWithMeshTool::SetPreviewCallbacks()
```

AST · строки 226–251

```
228 Записывает в DrawnLineSet значение NewObject<ULineSetComponent>(Preview->PreviewMesh->GetRootComponent())
229 Вызывает DrawnLineSet->SetupAttachment(Preview->PreviewMesh->GetRootComponent())
230 Вызывает DrawnLineSet->SetLineMaterial(ToolSetupUtil::GetDefaultLineComponentMaterial(GetToolManager()))
231 Вызывает DrawnLineSet->RegisterComponent()
233 Вызывает Preview->OnOpCompleted.AddLambda( [this](const FDynamicMeshOperator* Op) { const FCutMeshWithMeshOp* CuttingOp = (const FCutMeshWithMeshOp*)(Op); CreatedSubtractBoundaryEdges = CuttingOp->CreatedSubtractBoundaryEdges; CreatedIntersectBoundaryEdges = CuttingOp->CreatedIntersectBoundaryEdges; IntersectionMesh = *CuttingOp->IntersectMesh; // cannot steal this here because it is const... IntersectPreviewMesh->UpdatePreview(&IntersectionMesh); IntersectPreviewMesh->SetTransform((FTransform)Op->GetResultTransform()); } )
244 Вызывает Preview->OnMeshUpdated.AddLambda( [this](const UMeshOpPreviewWithBackgroundCompute*) { GetToolManager()->PostInvalidation(); UpdateVisualization(); } )
```

<a id="sym-666387"></a>

## UCutMeshWithMeshTool::SetPreviewCallbacks::__anon12434b350402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CutMeshWithMeshTool.cpp, строка 235 · function

```
UCutMeshWithMeshTool::SetPreviewCallbacks::__anon12434b350402(const FDynamicMeshOperator* Op)
```

Лямбда AST · строки 235–242

```
234 Захват лямбды — [this]
236 Объявляет — const FCutMeshWithMeshOp* CuttingOp = (const FCutMeshWithMeshOp*)(Op);
237 Записывает в CreatedSubtractBoundaryEdges значение CuttingOp->CreatedSubtractBoundaryEdges
238 Записывает в CreatedIntersectBoundaryEdges значение CuttingOp->CreatedIntersectBoundaryEdges
239 Записывает в IntersectionMesh значение *CuttingOp->IntersectMesh
240 Вызывает IntersectPreviewMesh->UpdatePreview(&IntersectionMesh)
241 Вызывает IntersectPreviewMesh->SetTransform((FTransform)Op->GetResultTransform())
```

<a id="sym-666388"></a>

## UCutMeshWithMeshTool::SetPreviewCallbacks::__anon12434b350502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CutMeshWithMeshTool.cpp, строка 246 · function

```
UCutMeshWithMeshTool::SetPreviewCallbacks::__anon12434b350502(const UMeshOpPreviewWithBackgroundCompute*)
```

Лямбда AST · строки 246–249

```
245 Захват лямбды — [this]
247 Вызывает GetToolManager()->PostInvalidation()
248 Вызывает UpdateVisualization()
```

<a id="sym-666389"></a>

## UCutMeshWithMeshTool::UpdateVisualization

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CutMeshWithMeshTool.cpp, строка 254 · function

```
void UCutMeshWithMeshTool::UpdateVisualization()
```

AST · строки 254–277

```
256 Объявляет — constexpr FColor BoundaryEdgeColor(240, 15, 15);
257 Объявляет — constexpr float BoundaryEdgeThickness = 2.0;
258 Объявляет — constexpr float BoundaryEdgeDepthBias = 2.0f;
260 Вызывает DrawnLineSet->Clear()
261 Если (CutProperties->bShowNewBoundaries)
263   Объявляет — const FDynamicMesh3* TargetMesh = Preview->PreviewMesh->GetPreviewDynamicMesh();
264   Объявляет — FVector3d A, B;
265   Перебор — for (int EID : CreatedSubtractBoundaryEdges)
267     Вызывает TargetMesh->GetEdgeV(EID, A, B)
268     Вызывает DrawnLineSet->AddLine((FVector)A, (FVector)B, BoundaryEdgeColor, BoundaryEdgeThickness, BoundaryEdgeDepthBias)
271   Перебор — for (int EID : CreatedIntersectBoundaryEdges)
273     Вызывает IntersectionMesh.GetEdgeV(EID, A, B)
274     Вызывает DrawnLineSet->AddLine((FVector)A, (FVector)B, BoundaryEdgeColor, BoundaryEdgeThickness, BoundaryEdgeDepthBias)
```

<a id="sym-666390"></a>

## UCutMeshWithMeshTool::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CutMeshWithMeshTool.cpp, строка 281 · function

```
TUniquePtr<FDynamicMeshOperator> UCutMeshWithMeshTool::MakeNewOperator()
```

AST · строки 281–296

```
283 Объявляет — TUniquePtr<FCutMeshWithMeshOp> CuttingOp = MakeUnique<FCutMeshWithMeshOp>();
285 Записывает в CuttingOp->TargetMesh значение OriginalTargetMesh
286 Записывает в CuttingOp->TargetMeshTransform значение TransformProxies[0]->GetTransform()
288 Записывает в CuttingOp->CuttingMesh значение OriginalCuttingMesh
289 Записывает в CuttingOp->CuttingMeshTransform значение TransformProxies[1]->GetTransform()
291 Записывает в CuttingOp->bAttemptToFixHoles значение CutProperties->bTryFixHoles
292 Записывает в CuttingOp->bCollapseExtraEdges значение CutProperties->bTryCollapseEdges
293 Записывает в CuttingOp->WindingThreshold значение CutProperties->WindingThreshold
295 Возвращает CuttingOp
```

<a id="sym-666391"></a>

## UCutMeshWithMeshTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CutMeshWithMeshTool.cpp, строка 300 · function

```
void UCutMeshWithMeshTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 300–321

```
302 Если (Property && (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UCutMeshWithMeshToolProperties, bUseFirstMeshMaterials)))
304   Если (!AreAllTargetsValid())
306     Вызывает GetToolManager()->DisplayMessage(LOCTEXT("InvalidTargets", "Input meshes are no longer valid"), EToolMessageLevel::UserWarning)
307     Завершает вызов без значения
309   Вызывает ConvertInputsAndSetPreviewMaterials(false)
310   Вызывает Preview->InvalidateResult()
312 Иначе
312   Если (Property && (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UCutMeshWithMeshToolProperties, bShowNewBoundaries)))
314     Вызывает GetToolManager()->PostInvalidation()
315     Вызывает UpdateVisualization()
317   Иначе
319     Вызывает Super::OnPropertyModified(PropertySet, Property)
```

<a id="sym-666392"></a>

## UCutMeshWithMeshTool::GetCreatedAssetName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CutMeshWithMeshTool.cpp, строка 324 · function

```
FString UCutMeshWithMeshTool::GetCreatedAssetName() const
```

Возвращает результат TEXT с аргументами "Boolean". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–327

```
326 Возвращает TEXT("Boolean")
```

<a id="sym-666393"></a>

## UCutMeshWithMeshTool::GetActionName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CutMeshWithMeshTool.cpp, строка 330 · function

```
FText UCutMeshWithMeshTool::GetActionName() const
```

Возвращает результат LOCTEXT с аргументами "CutMeshWithMeshActionName", "Cut Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает LOCTEXT("CutMeshWithMeshActionName", "Cut Mesh")
```

<a id="sym-666394"></a>

## UCutMeshWithMeshTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/CutMeshWithMeshTool.cpp, строка 336 · function

```
void UCutMeshWithMeshTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 336–402

```
338 Вызывает SaveProperties()
339 Вызывает HandleSourcesProperties->SaveProperties(this)
340 Вызывает TransformProperties->SaveProperties(this)
342 Объявляет — FDynamicMeshOpResult OpResult = Preview->Shutdown();
344 Цикл — for ( int32 ci = 0; ci < Targets.Num(); ++ci)
346   Вызывает UE::ToolTarget::ShowSourceObject(Targets[ci])
349 Если (ShutdownType == EToolShutdownType::Accept)
351   Вызывает GetToolManager()->BeginUndoTransaction(GetActionName())
353   Объявляет — TArray<AActor*> SelectActors;
355   Объявляет — FComponentMaterialSet MaterialSet;
356   Записывает в MaterialSet.Materials значение GetOutputMaterials()
359   Объявляет — FTransform3d TargetToWorld = UE::ToolTarget::GetLocalToWorldTransform(Targets[0]);
361   Если (OpResult.Mesh->TriangleCount() > 0)
363     Вызывает MeshTransforms::ApplyTransform(*OpResult.Mesh, OpResult.Transform, true)
364     Вызывает MeshTransforms::ApplyTransformInverse(*OpResult.Mesh, TargetToWorld, true)
365     Вызывает UE::ToolTarget::CommitMeshDescriptionUpdateViaDynamicMesh(Targets[0], *OpResult.Mesh, true)
366     Вызывает Cast<IMaterialProvider>(Targets[0])->CommitMaterialSetUpdate(MaterialSet, true)
369   Вызывает SelectActors.Add(UE::ToolTarget::GetTargetActor(Targets[0]))
372   Если ( IntersectionMesh.TriangleCount() > 0)
374     Вызывает MeshTransforms::ApplyTransform(IntersectionMesh, OpResult.Transform, true)
375     Вызывает MeshTransforms::ApplyTransformInverse(IntersectionMesh, TargetToWorld, true)
376     Объявляет — FTransform3d NewTransform = TargetToWorld;
378     Объявляет — FString CurName = UE::Modeling::GetComponentAssetBaseName(UE::ToolTarget::GetTargetComponent(Targets[0]));
379     Объявляет — FString UseBaseName = FString::Printf(TEXT("%s_%s"), *CurName, TEXT("CutPart") );
381     Объявляет — FCreateMeshObjectParams NewMeshObjectParams;
382     Записывает в NewMeshObjectParams.TargetWorld значение GetTargetWorld()
383     Записывает в NewMeshObjectParams.Transform значение (FTransform)NewTransform
384     Записывает в NewMeshObjectParams.BaseName значение UseBaseName
385     Записывает в NewMeshObjectParams.Materials значение GetOutputMaterials()
386     Вызывает NewMeshObjectParams.SetMesh(&IntersectionMesh)
388     Вызывает UE::ToolTarget::ConfigureCreateMeshObjectParams(Targets[0], NewMeshObjectParams)
389     Объявляет — FCreateMeshObjectResult Result = UE::Modeling::CreateMeshObject(GetToolManager(), MoveTemp(NewMeshObjectParams));
390     Если (Result.IsOK() && Result.NewActor != nullptr)
392       Вызывает SelectActors.Add(Result.NewActor)
396   Вызывает ToolSelectionUtil::SetNewActorSelection(GetToolManager(), SelectActors)
397   Вызывает GetToolManager()->EndUndoTransaction()
400 Объявляет — UInteractiveGizmoManager* GizmoManager = GetToolManager()->GetPairedGizmoManager();
401 Вызывает GizmoManager->DestroyAllGizmosByOwner(this)
```

<a id="sym-666395"></a>

## FDeformerVertexConstraintData::operator =

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 29 · function

```
FDeformerVertexConstraintData & FDeformerVertexConstraintData::operator =(const FDeformerVertexConstraintData & other)
```

Границы Ctags · строки 29–35

```
31 Записывает в Position значение other.Position
32 Записывает в Weight значение other.Weight
33 Записывает в bPostFix значение other.bPostFix
34 Возвращает *this
```

<a id="sym-666396"></a>

## FConstrainedMeshDeformerTask::FConstrainedMeshDeformerTask

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 84 · function

```
FConstrainedMeshDeformerTask::FConstrainedMeshDeformerTask(const ELaplacianWeightScheme SelectedWeightScheme)
```

AST · строки 84–87

```
85 Инициализирует — : LaplacianWeightScheme(SelectedWeightScheme)
86 Пустое тело функции.
```

<a id="sym-666397"></a>

## FConstrainedMeshDeformerTask::~FConstrainedMeshDeformerTask

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 89 · function

```
FConstrainedMeshDeformerTask::~FConstrainedMeshDeformerTask()
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-666398"></a>

## FConstrainedMeshDeformerTask::GetStatId

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 92 · function

```
TStatId FConstrainedMeshDeformerTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FConstrainedMeshDeformerTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FConstrainedMeshDeformerTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-666399"></a>

## FConstrainedMeshDeformerTask::UpdateDeformer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 100 · prototype

```
void FConstrainedMeshDeformerTask::UpdateDeformer(const ELaplacianWeightScheme SelectedWeightScheme,const FDynamicMesh3 & Mesh,const TArray<FDeformerVertexConstraintData> & ConstraintArray,const TArray<int32> & SrcIDBufferSubset,bool bNewTransaction,const FRichCurve * Curve)
```

[Разбор связанной реализации](symbols-0667.md#sym-666426)

Комментарий исходника

```
Called by the main thread in the tool, this copies the Constraint buffer right before the task begins on another thread.
Ensures the FConstrainedMeshDeformer is using correct mesh subset and the selected settings, then updates on change in properties, i.e. weight scheme
```

<a id="sym-666400"></a>

## FConstrainedMeshDeformerTask::SetAbortSource

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 105 · function

```
void FConstrainedMeshDeformerTask::SetAbortSource(bool * bAbort)
```

Выполняет присваивание bAbortSource из bAbort. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–108

```
107 Записывает в bAbortSource значение bAbort
```

<a id="sym-666401"></a>

## FConstrainedMeshDeformerTask::DoWork

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 111 · prototype

```
void FConstrainedMeshDeformerTask::DoWork()
```

[Разбор связанной реализации](symbols-0667.md#sym-666427)

Комментарий исходника

```
Called by the FAsyncTask<FDeformTask> object for background computation.
```

<a id="sym-666402"></a>

## FConstrainedMeshDeformerTask::ExportResults

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 115 · prototype

```
void FConstrainedMeshDeformerTask::ExportResults(FDynamicMesh3 & TargetMesh) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666429)

Комментарий исходника

```
Updates the positions in the target mesh for regions that correspond to the subset mesh
```

<a id="sym-666403"></a>

## FConstrainedMeshDeformerTask::InitializeSubsetMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 119 · prototype

```
void FConstrainedMeshDeformerTask::InitializeSubsetMesh(const FDynamicMesh3 & SrcMesh,const TArray<int32> & SrcIDBufferSubset)
```

[Разбор связанной реализации](symbols-0667.md#sym-666428)

Комментарий исходника

```
Creates the mesh (i.e. SubsetMesh) that corresponds to the region of the SrcMesh defined by the partial index buffer SrcIDBufferSubset
```

<a id="sym-666404"></a>

## FConstrainedMeshDeformerTask::ApplyAttenuation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 122 · prototype

```
void FConstrainedMeshDeformerTask::ApplyAttenuation()
```

[Разбор связанной реализации](symbols-0667.md#sym-666430)

Комментарий исходника

```
Attenuates the weights of the constraints using the selected curve
```

<a id="sym-666405"></a>

## FGroupTopologyLaplacianDeformer::FGroupTopologyLaplacianDeformer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 161 · prototype

```
FGroupTopologyLaplacianDeformer::FGroupTopologyLaplacianDeformer()
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-666406"></a>

## FGroupTopologyLaplacianDeformer::~FGroupTopologyLaplacianDeformer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 163 · prototype

```
FGroupTopologyLaplacianDeformer::~FGroupTopologyLaplacianDeformer()
```

[Разбор связанной реализации](symbols-0667.md#sym-666443)

<a id="sym-666407"></a>

## FGroupTopologyLaplacianDeformer::ResetModifiedVertices

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 166 · function

```
void FGroupTopologyLaplacianDeformer::ResetModifiedVertices()
```

Передаёт управление ModifiedVertices.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает ModifiedVertices.Empty()
```

<a id="sym-666408"></a>

## FGroupTopologyLaplacianDeformer::RecordModifiedVertices

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 173 · function

```
void FGroupTopologyLaplacianDeformer::RecordModifiedVertices(const ValidSetAppendContainerType & Container)
```

AST · строки 173–177

```
175 Вызывает ModifiedVertices.Empty()
176 Вызывает ModifiedVertices.Append(Container)
```

<a id="sym-666409"></a>

## FGroupTopologyLaplacianDeformer::RecordModifiedVertex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 180 · function

```
void FGroupTopologyLaplacianDeformer::RecordModifiedVertex(int32 VertexID)
```

Передаёт управление ModifiedVertices.Add с аргументами VertexID. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает ModifiedVertices.Add(VertexID)
```

<a id="sym-666410"></a>

## FGroupTopologyLaplacianDeformer::SetActiveHandleFaces

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 186 · prototype

```
void FGroupTopologyLaplacianDeformer::SetActiveHandleFaces(const TArray<int> & FaceGroupIDs)
```

[Разбор связанной реализации](symbols-0667.md#sym-666436)

<a id="sym-666411"></a>

## FGroupTopologyLaplacianDeformer::SetActiveHandleEdges

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 187 · prototype

```
void FGroupTopologyLaplacianDeformer::SetActiveHandleEdges(const TArray<int> & TopologyEdgeIDs)
```

[Разбор связанной реализации](symbols-0667.md#sym-666437)

<a id="sym-666412"></a>

## FGroupTopologyLaplacianDeformer::SetActiveHandleCorners

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 188 · prototype

```
void FGroupTopologyLaplacianDeformer::SetActiveHandleCorners(const TArray<int> & TopologyCornerIDs)
```

[Разбор связанной реализации](symbols-0667.md#sym-666438)

<a id="sym-666413"></a>

## FGroupTopologyLaplacianDeformer::SetActiveHandle

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 189 · prototype

```
void FGroupTopologyLaplacianDeformer::SetActiveHandle(const TArray<int> & FaceGroupIDs,const TArray<int> & TopologyEdgeIDs,const TArray<int> & TopologyCornerIDs)
```

[Разбор связанной реализации](symbols-0667.md#sym-666439)

<a id="sym-666414"></a>

## FGroupTopologyLaplacianDeformer::InitBackgroundWorker

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 193 · prototype

```
void FGroupTopologyLaplacianDeformer::InitBackgroundWorker(const ELaplacianWeightScheme WeightScheme)
```

[Разбор связанной реализации](symbols-0667.md#sym-666432)

Комментарий исходника

```
Allocates shared storage for use in task synchronization
```

<a id="sym-666415"></a>

## FGroupTopologyLaplacianDeformer::UpdateAndLaunchdWorker

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 197 · prototype

```
bool FGroupTopologyLaplacianDeformer::UpdateAndLaunchdWorker(const ELaplacianWeightScheme WeightScheme,const FRichCurve * Curve=nullptr)
```

[Разбор связанной реализации](symbols-0667.md#sym-666435)

Комментарий исходника

```
Coordinates the background tasks. Returns false if the worker was already running
```

<a id="sym-666416"></a>

## FGroupTopologyLaplacianDeformer::IsTaskInFlight

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 200 · prototype

```
bool FGroupTopologyLaplacianDeformer::IsTaskInFlight() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666434)

Комментарий исходника

```
Capture data about background task state.
```

<a id="sym-666417"></a>

## FGroupTopologyLaplacianDeformer::InitializeConstraintBuffer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 204 · prototype

```
void FGroupTopologyLaplacianDeformer::InitializeConstraintBuffer()
```

[Разбор связанной реализации](symbols-0667.md#sym-666433)

Комментарий исходника

```
Sets the SrcMeshConstraintBuffer to have a size of MaxVertexID, and initializes with the current mesh positions, but weight zero
```

<a id="sym-666418"></a>

## FGroupTopologyLaplacianDeformer::UpdateSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 207 · prototype

```
void FGroupTopologyLaplacianDeformer::UpdateSelection(const FDynamicMesh3 * TargetMesh,const TArray<int> & Groups,bool bLocalizeDeformation)
```

[Разбор связанной реализации](symbols-0667.md#sym-666440)

Комментарий исходника

```
Given an array of Group IDs, update the selection and record vertices
```

<a id="sym-666419"></a>

## FGroupTopologyLaplacianDeformer::UpdateSolution

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 210 · prototype

```
void FGroupTopologyLaplacianDeformer::UpdateSolution(FDynamicMesh3 * TargetMesh,const TFunction<FVector3d (FDynamicMesh3 * Mesh,int)> & HandleVertexDeformFunc)
```

[Разбор связанной реализации](symbols-0667.md#sym-666441)

Комментарий исходника

```
Updates the mesh preview and/or solvers upon user input, provided a deformation strategy
```

<a id="sym-666420"></a>

## FGroupTopologyLaplacianDeformer::ExportDeformedPositions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 214 · prototype

```
void FGroupTopologyLaplacianDeformer::ExportDeformedPositions(FDynamicMesh3 * TargetMesh)
```

[Разбор связанной реализации](symbols-0667.md#sym-666442)

Комментарий исходника

```
Updates the vertex positions of the mesh with the result from the last deformation solve.
```

<a id="sym-666421"></a>

## FGroupTopologyLaplacianDeformer::IsDone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 217 · function

```
bool FGroupTopologyLaplacianDeformer::IsDone()
```

AST · строки 217–220

```
219 Возвращает AsyncMeshDeformTask == nullptr || AsyncMeshDeformTask->IsDone()
```

<a id="sym-666422"></a>

## FGroupTopologyLaplacianDeformer::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 223 · prototype

```
void FGroupTopologyLaplacianDeformer::Shutdown()
```

[Разбор связанной реализации](symbols-0667.md#sym-666444)

Комментарий исходника

```
Triggers abort on task and passes off ownership to deleter object
```

<a id="sym-666423"></a>

## FGroupTopologyLaplacianDeformer::GetROIFaces

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 225 · function

```
const TArray<FROIFace> & FGroupTopologyLaplacianDeformer::GetROIFaces() const
```

Границы Ctags · строки 225–228

```
227 Возвращает ROIFaces
```

<a id="sym-666424"></a>

## UDeformMeshPolygonsToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 282 · function

```
UMeshSurfacePointTool * UDeformMeshPolygonsToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 282–287

```
284 Объявляет — UDeformMeshPolygonsTool* DeformTool = NewObject<UDeformMeshPolygonsTool>(SceneState.ToolManager);
285 Вызывает DeformTool->SetWorld(SceneState.World)
286 Возвращает DeformTool
```

<a id="sym-666425"></a>

## UDeformMeshPolygonsTransformProperties::UDeformMeshPolygonsTransformProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 292 · function

```
UDeformMeshPolygonsTransformProperties::UDeformMeshPolygonsTransformProperties()
```

AST · строки 292–300

```
294 Записывает в DeformationStrategy значение EGroupTopologyDeformationStrategy::Laplacian
295 Записывает в TransformMode значение EQuickTransformerMode::AxisTranslation
296 Записывает в bSelectVertices значение true
297 Записывает в bSelectFaces значение true
298 Записывает в bSelectEdges значение true
299 Записывает в bShowWireframe значение false
```

<a id="sym-666426"></a>

## FConstrainedMeshDeformerTask::UpdateDeformer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 307 · function

```
void FConstrainedMeshDeformerTask::UpdateDeformer(const ELaplacianWeightScheme SelectedWeightScheme,const FDynamicMesh3 & SrcMesh,const TArray<FDeformerVertexConstraintData> & ConstraintArray,const TArray<int32> & SrcIDBufferSubset,bool bNewTransaction,const FRichCurve * Curve)
```

AST · строки 307–345

```
313 Записывает в bIsNewTransaction значение bNewTransaction
314 Записывает в SrcMeshMaxVertexID значение SrcMesh.MaxVertexID()
316 Записывает в LaplacianWeightScheme значение SelectedWeightScheme
318 Записывает в bAttenuateWeights значение (Curve != nullptr)
319 Если (bAttenuateWeights)
321   Записывает в WeightAttenuationCurve значение *Curve
325 Если (bIsNewTransaction)
328   Вызывает InitializeSubsetMesh(SrcMesh, SrcIDBufferSubset)
333 Объявляет — const int32 NumSubsetVerts = SubsetVertexIDToSrcVertexIDMap.Num();
334 Вызывает SubsetConstraintBuffer.Empty(NumSubsetVerts)
335 Вызывает SubsetConstraintBuffer.AddUninitialized(NumSubsetVerts)
337 Цикл — for (int32 SubVertexID = 0; SubVertexID < SubsetVertexIDToSrcVertexIDMap.Num(); ++SubVertexID)
339   Объявляет — int32 SrcVtxID = SubsetVertexIDToSrcVertexIDMap[SubVertexID];
340   Записывает в SubsetConstraintBuffer[SubVertexID] значение ConstraintArray[SrcVtxID]
344 Вызывает check(bIsNewTransaction || ConstrainedDeformer.IsValid())
```

<a id="sym-666427"></a>

## FConstrainedMeshDeformerTask::DoWork

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 348 · function

```
void FConstrainedMeshDeformerTask::DoWork()
```

AST · строки 348–411

```
354 Если (*bAbortSource == true)
356   Завершает вызов без значения
359 Если (bIsNewTransaction)
362   Записывает в ConstrainedDeformer значение UE::MeshDeformation::ConstructConstrainedMeshDeformer(LaplacianWeightScheme, SubsetMesh)
364   Если (bAttenuateWeights)
366     Вызывает ApplyAttenuation()
370   Цикл — for (int32 SubsetVertexID = 0; SubsetVertexID < SubsetConstraintBuffer.Num(); ++SubsetVertexID)
372     Объявляет — FDeformerVertexConstraintData& CData = SubsetConstraintBuffer[SubsetVertexID];
373     Вызывает ConstrainedDeformer->AddConstraint(SubsetVertexID, CData.Weight, CData.Position, CData.bPostFix)
376   Записывает в bIsNewTransaction значение false
378 Иначе
383   Цикл — for (int32 SubsetVertexID = 0; SubsetVertexID < SubsetConstraintBuffer.Num(); ++SubsetVertexID)
385     Объявляет — FDeformerVertexConstraintData& CData = SubsetConstraintBuffer[SubsetVertexID];
386     Вызывает ConstrainedDeformer->UpdateConstraintPosition(SubsetVertexID, CData.Position, CData.bPostFix)
390 Если (*bAbortSource == true)
392   Завершает вызов без значения
397 Объявляет — const bool bSuccessfulSolve = ConstrainedDeformer->Deform(SubsetPositionBuffer);
400 Если (bSuccessfulSolve)
402   Если (*bAbortSource == true)
404     Завершает вызов без значения
407 Иначе
```

<a id="sym-666428"></a>

## FConstrainedMeshDeformerTask::InitializeSubsetMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 413 · function

```
void FConstrainedMeshDeformerTask::InitializeSubsetMesh(const FDynamicMesh3 & SrcMesh,const TArray<int32> & SrcIDBufferSubset)
```

AST · строки 413–460

```
417 Вызывает SubsetMesh.Clear()
418 Вызывает SubsetPositionBuffer.Reset()
421 Объявляет — TArray<int32> SrcVertexIDToSubsetVertexIDMap;
422 Вызывает SrcVertexIDToSubsetVertexIDMap.Init(INACTIVE_SUBSET_ID, SrcMeshMaxVertexID)
426 Цикл — for (int32 i = 0; i < SrcIDBufferSubset.Num(); i += 3)
429   Объявляет — FIndex3i Triangle;
430   Цикл — for (int32 v = 0; v < 3; ++v)
433     Объявляет — const int32 SrcVertexID = SrcIDBufferSubset[i + v];
434     Объявляет — int32& SubsetID = SrcVertexIDToSubsetVertexIDMap[SrcVertexID];
436     Если (SubsetID == INACTIVE_SUBSET_ID)
438       Объявляет — const FVector3d Vertex = SrcMesh.GetVertex(SrcVertexID);
439       Записывает в SubsetID значение SubsetMesh.AppendVertex(Vertex)
442     Записывает в Triangle[v] значение SubsetID
444   Вызывает SubsetMesh.AppendTriangle(Triangle)
448 Объявляет — int32 MaxSubMeshVertexID = SubsetMesh.MaxVertexID();
449 Вызывает SubsetVertexIDToSrcVertexIDMap.Reset(MaxSubMeshVertexID)
450 Вызывает SubsetVertexIDToSrcVertexIDMap.AddUninitialized(MaxSubMeshVertexID)
452 Цикл — for (int32 SrcID = 0; SrcID < SrcVertexIDToSubsetVertexIDMap.Num(); ++SrcID)
454   Объявляет — const int32 SubsetVertexID = SrcVertexIDToSubsetVertexIDMap[SrcID];
455   Если (SubsetVertexID != INACTIVE_SUBSET_ID)
457     Записывает в SubsetVertexIDToSrcVertexIDMap[SubsetVertexID] значение SrcID
```

<a id="sym-666429"></a>

## FConstrainedMeshDeformerTask::ExportResults

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 462 · function

```
void FConstrainedMeshDeformerTask::ExportResults(FDynamicMesh3 & TargetMesh) const
```

AST · строки 462–474

```
465 Цикл — for (int32 SubsetVertexID = 0; SubsetVertexID < SubsetVertexIDToSrcVertexIDMap.Num(); ++SubsetVertexID)
467   Объявляет — const int32 SrcVertexID = SubsetVertexIDToSrcVertexIDMap[SubsetVertexID];
468   Объявляет — const FVector3d Position = SubsetPositionBuffer[SubsetVertexID];
470   Вызывает TargetMesh.SetVertex(SrcVertexID, Position)
473 Вызывает FMeshNormals::QuickRecomputeOverlayNormals(TargetMesh)
```

<a id="sym-666430"></a>

## FConstrainedMeshDeformerTask::ApplyAttenuation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 476 · function

```
void FConstrainedMeshDeformerTask::ApplyAttenuation()
```

AST · строки 476–536

```
478 Объявляет — TSet<int> Handles;
480 Объявляет — auto InPlaceMinMaxElements = [](FVector3d& Min, FVector3d& Max, const FVector3d Test) { for (uint8 i = 0; i < 3; ++i) { Min[i] = Test[i] < Min[i] ? Test[i] : Min[i]; Max[i] = Test[i] > Max[i] ? Test[i] : Max[i]; } };
498 Объявляет — FVector3d Min{std::numeric_limits<double>::max(), std::numeric_limits<double>::max(), std::numeric_limits<double>::max()};
500 Объявляет — FVector3d Max{std::numeric_limits<double>::min(), std::numeric_limits<double>::min(), std::numeric_limits<double>::min()};
502 Объявляет — FVector3d MinHandles = Min;
503 Объявляет — FVector3d MaxHandles = Max;
504 Объявляет — double LeastWeight = std::numeric_limits<double>::max();
507 Цикл — for (int32 SubVertexID = 0; SubVertexID < SubsetConstraintBuffer.Num(); ++SubVertexID)
509   Объявляет — FDeformerVertexConstraintData& CData = SubsetConstraintBuffer[SubVertexID];
511   Вызывает InPlaceMinMaxElements(Min, Max, CData.Position)
513   Если (CData.Weight > 0.0)
515     Записывает в LeastWeight значение CData.Weight < LeastWeight ? CData.Weight : LeastWeight
518     Вызывает InPlaceMinMaxElements(MinHandles, MaxHandles, CData.Position)
519     Вызывает Handles.Add(SubVertexID)
523 Объявляет — double ExtentLength = Distance(Min, Max);
526 Цикл — for (int32 SubVertexID = 0; SubVertexID < SubsetConstraintBuffer.Num(); ++SubVertexID)
528   Если (!Handles.Contains(SubVertexID))
530     Объявляет — FDeformerVertexConstraintData& CData = SubsetConstraintBuffer[SubVertexID];
531     Объявляет — FVector3d OtherPoint = (FVector3d)FMath::ClosestPointOnSegment((FVector)CData.Position, (FVector)MinHandles, (FVector)MaxHandles);
532     Объявляет — double T = Distance(CData.Position, OtherPoint) / ExtentLength;
533     Записывает в CData.Weight значение WeightAttenuationCurve.Eval(T) * LeastWeight
```

<a id="sym-666431"></a>

## FConstrainedMeshDeformerTask::ApplyAttenuation::__anon1ba935f80202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 480 · function

```
FConstrainedMeshDeformerTask::ApplyAttenuation::__anon1ba935f80202(FVector3d& Min, FVector3d& Max, const FVector3d Test)
```

Лямбда AST · строки 480–486

```
480 Захват лямбды — []
481 Цикл — for (uint8 i = 0; i < 3; ++i)
483   Записывает в Min[i] значение Test[i] < Min[i] ? Test[i] : Min[i]
484   Записывает в Max[i] значение Test[i] > Max[i] ? Test[i] : Max[i]
```

<a id="sym-666432"></a>

## FGroupTopologyLaplacianDeformer::InitBackgroundWorker

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 544 · function

```
void FGroupTopologyLaplacianDeformer::InitBackgroundWorker(const ELaplacianWeightScheme WeightScheme)
```

AST · строки 544–551

```
547 Если (AsyncMeshDeformTask == nullptr)
549   Записывает в AsyncMeshDeformTask значение new FAsyncTaskExecuterWithAbort<FConstrainedMeshDeformerTask>(WeightScheme)
```

<a id="sym-666433"></a>

## FGroupTopologyLaplacianDeformer::InitializeConstraintBuffer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 553 · function

```
void FGroupTopologyLaplacianDeformer::InitializeConstraintBuffer()
```

AST · строки 553–567

```
556 Объявляет — int MaxVertexID = Mesh->MaxVertexID();
558 Вызывает SrcMeshConstraintBuffer.SetNum(MaxVertexID)
560 Перебор — for (int32 VertexID : Mesh->VertexIndicesItr())
562   Объявляет — FDeformerVertexConstraintData& CD = SrcMeshConstraintBuffer[VertexID];
563   Записывает в CD.Position значение Mesh->GetVertex(VertexID)
564   Записывает в CD.Weight значение 0.0
565   Записывает в CD.bPostFix значение false
```

<a id="sym-666434"></a>

## FGroupTopologyLaplacianDeformer::IsTaskInFlight

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 569 · function

```
bool FGroupTopologyLaplacianDeformer::IsTaskInFlight() const
```

AST · строки 569–572

```
571 Возвращает (AsyncMeshDeformTask != nullptr && !AsyncMeshDeformTask->IsDone())
```

<a id="sym-666435"></a>

## FGroupTopologyLaplacianDeformer::UpdateAndLaunchdWorker

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 574 · function

```
bool FGroupTopologyLaplacianDeformer::UpdateAndLaunchdWorker(const ELaplacianWeightScheme SelectedWeightScheme,const FRichCurve * Curve)
```

AST · строки 574–607

```
578 Если (AsyncMeshDeformTask == nullptr)
580   Вызывает InitBackgroundWorker(SelectedWeightScheme)
583 Если (bDeformerNeedsToRun && AsyncMeshDeformTask->IsDone())
585   Объявляет — bool bRebuildSubsetMesh = bTaskSubmeshIsDirty;
587   Объявляет — FConstrainedMeshDeformerTask& Task = AsyncMeshDeformTask->GetTask();
591   Вызывает Task.UpdateDeformer(SelectedWeightScheme, *Mesh, SrcMeshConstraintBuffer, SubsetIDBuffer, bRebuildSubsetMesh, Curve)
596   Записывает в bTaskSubmeshIsDirty значение false
599   Вызывает AsyncMeshDeformTask->StartBackgroundTask()
601   Записывает в bDeformerNeedsToRun значение false
602   Записывает в bVertexPositionsNeedSync значение true
604   Возвращает true
606 Возвращает false
```

<a id="sym-666436"></a>

## FGroupTopologyLaplacianDeformer::SetActiveHandleFaces

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 609 · function

```
void FGroupTopologyLaplacianDeformer::SetActiveHandleFaces(const TArray<int> & FaceGroupIDs)
```

AST · строки 609–645

```
611 Вызывает Reset()
613 Вызывает check(FaceGroupIDs.Num() == 1)
614 Объявляет — int GroupID = FaceGroupIDs[0];
617 Вызывает Topology->CollectGroupVertices(GroupID, HandleVertices)
618 Вызывает Topology->CollectGroupBoundaryVertices(GroupID, HandleBoundaryVertices)
619 Записывает в ModifiedVertices значение HandleVertices
623 Объявляет — TArray<int> AdjGroups;
624 Перебор — for (int BoundaryVert : HandleBoundaryVertices)
626   Вызывает Topology->FindVertexNbrGroups(BoundaryVert, AdjGroups)
630 Объявляет — TArray<int> NeighborhoodGroups;
633 Вызывает NeighborhoodGroups.Add(GroupID)
634 Перебор — for (int AdjGroup : AdjGroups)
636   Вызывает NeighborhoodGroups.AddUnique(AdjGroup)
639 Вызывает CalculateROI(FaceGroupIDs, NeighborhoodGroups)
641 Вызывает UpdateSelection(Mesh, NeighborhoodGroups, bLocalize)
644 Вызывает SaveInitialPositions()
```

<a id="sym-666437"></a>

## FGroupTopologyLaplacianDeformer::SetActiveHandleEdges

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 648 · function

```
void FGroupTopologyLaplacianDeformer::SetActiveHandleEdges(const TArray<int> & TopologyEdgeIDs)
```

AST · строки 648–673

```
650 Вызывает Reset()
652 Перебор — for (int EdgeID : TopologyEdgeIDs)
654   Объявляет — const TArray<int>& EdgeVerts = Topology->GetGroupEdgeVertices(EdgeID);
655   Перебор — for (int VertID : EdgeVerts)
657     Вызывает HandleVertices.Add(VertID)
660 Записывает в HandleBoundaryVertices значение HandleVertices
661 Записывает в ModifiedVertices значение HandleVertices
663 Объявляет — TArray<int> HandleGroups;
664 Объявляет — TArray<int> NbrGroups;
665 Вызывает Topology->FindEdgeNbrGroups(TopologyEdgeIDs, NbrGroups)
667 Вызывает CalculateROI(HandleGroups, NbrGroups)
669 Вызывает UpdateSelection(Mesh, NbrGroups, bLocalize)
672 Вызывает SaveInitialPositions()
```

<a id="sym-666438"></a>

## FGroupTopologyLaplacianDeformer::SetActiveHandleCorners

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 675 · function

```
void FGroupTopologyLaplacianDeformer::SetActiveHandleCorners(const TArray<int> & CornerIDs)
```

AST · строки 675–702

```
677 Вызывает Reset()
679 Перебор — for (int CornerID : CornerIDs)
681   Объявляет — int VertID = Topology->GetCornerVertexID(CornerID);
682   Если (VertID >= 0)
684     Вызывает HandleVertices.Add(VertID)
687 Записывает в HandleBoundaryVertices значение HandleVertices
688 Записывает в ModifiedVertices значение HandleVertices
690 Объявляет — TArray<int> HandleGroups;
691 Объявляет — TArray<int> NbrGroups;
693 Вызывает Topology->FindCornerNbrGroups(CornerIDs, NbrGroups)
696 Вызывает CalculateROI(HandleGroups, NbrGroups)
698 Вызывает UpdateSelection(Mesh, NbrGroups, bLocalize)
701 Вызывает SaveInitialPositions()
```

<a id="sym-666439"></a>

## FGroupTopologyLaplacianDeformer::SetActiveHandle

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 704 · function

```
void FGroupTopologyLaplacianDeformer::SetActiveHandle(const TArray<int> & FaceGroupIDs,const TArray<int> & TopologyEdgeIDs,const TArray<int> & TopologyCornerIDs)
```

AST · строки 704–729

```
709 Если (!FaceGroupIDs.IsEmpty())
711   Вызывает check(TopologyEdgeIDs.IsEmpty() && TopologyCornerIDs.IsEmpty())
712   Вызывает SetActiveHandleFaces(FaceGroupIDs)
713   Завершает вызов без значения
716 Если (!TopologyEdgeIDs.IsEmpty())
718   Вызывает check(FaceGroupIDs.IsEmpty() && TopologyCornerIDs.IsEmpty())
719   Вызывает SetActiveHandleEdges(TopologyEdgeIDs)
720   Завершает вызов без значения
723 Если (!TopologyCornerIDs.IsEmpty())
725   Вызывает check(FaceGroupIDs.IsEmpty() && TopologyEdgeIDs.IsEmpty())
726   Вызывает SetActiveHandleCorners(TopologyCornerIDs)
727   Завершает вызов без значения
```

<a id="sym-666440"></a>

## FGroupTopologyLaplacianDeformer::UpdateSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 732 · function

```
void FGroupTopologyLaplacianDeformer::UpdateSelection(const FDynamicMesh3 * TargetMesh,const TArray<int> & Groups,bool bLocalizeDeformation)
```

AST · строки 732–777

```
737 Если (bLocalizeDeformation)
740   Объявляет — TSet<int> TriSet;
741   Перебор — for (const int32& GroupID : Groups)
743     Вызывает TriSet.Append(Topology->GetGroupFaces(GroupID))
747   Вызывает SubsetIDBuffer.Reset(3 * TriSet.Num())
749   Перебор — for (const int& Tri : TriSet)
751     Объявляет — FIndex3i Triple = TargetMesh->GetTriangle(Tri);
752     Вызывает SubsetIDBuffer.Add(Triple.A)
753     Вызывает SubsetIDBuffer.Add(Triple.B)
754     Вызывает SubsetIDBuffer.Add(Triple.C)
757 Иначе
760   Объявляет — const int32 NumTris = TargetMesh->TriangleCount();
761   Вызывает SubsetIDBuffer.Reset(3 * NumTris)
762   Перебор — for (int TriId : TargetMesh->TriangleIndicesItr())
764     Объявляет — FIndex3i Triple = TargetMesh->GetTriangle(TriId);
765     Вызывает SubsetIDBuffer.Add(Triple.A)
766     Вызывает SubsetIDBuffer.Add(Triple.B)
767     Вызывает SubsetIDBuffer.Add(Triple.C)
772 Вызывает ResetModifiedVertices()
773 Перебор — for (int32 VertexID : SubsetIDBuffer)
775   Вызывает RecordModifiedVertex(VertexID)
```

<a id="sym-666441"></a>

## FGroupTopologyLaplacianDeformer::UpdateSolution

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 780 · function

```
void FGroupTopologyLaplacianDeformer::UpdateSolution(FDynamicMesh3 * TargetMesh,const TFunction<FVector3d (FDynamicMesh3 * Mesh,int)> & HandleVertexDeformFunc)
```

AST · строки 780–824

```
784 Объявляет — FVertexPositionCache CurrentPositions;
785 Перебор — for (int VertexID : InitialPositions.Vertices)
787   Вызывает CurrentPositions.AddVertex(TargetMesh, VertexID)
792 Вызывает InitialPositions.SetPositions(TargetMesh)
795 Перебор — for (int32 VertexID : ModifiedVertices)
798   Объявляет — FDeformerVertexConstraintData& CData = SrcMeshConstraintBuffer[VertexID];
800   Записывает в CData.Position значение TargetMesh->GetVertex(VertexID)
801   Записывает в CData.Weight значение 0.0
802   Записывает в CData.bPostFix значение false
806 Перебор — for (int VertexID : HandleVertices)
808   Объявляет — const FVector3d DeformPos = HandleVertexDeformFunc(TargetMesh, VertexID);
811   Объявляет — FDeformerVertexConstraintData& CData = SrcMeshConstraintBuffer[VertexID];
814   Записывает в CData.Position значение DeformPos
815   Записывает в CData.Weight значение HandleWeights
816   Записывает в CData.bPostFix значение bPostfixHandles
821 Вызывает CurrentPositions.SetPositions(TargetMesh)
823 Записывает в bDeformerNeedsToRun значение true
```

<a id="sym-666442"></a>

## FGroupTopologyLaplacianDeformer::ExportDeformedPositions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 826 · function

```
void FGroupTopologyLaplacianDeformer::ExportDeformedPositions(FDynamicMesh3 * TargetMesh)
```

AST · строки 826–834

```
828 Объявляет — bool bIsWorking = IsTaskInFlight();
829 Если (AsyncMeshDeformTask != nullptr && !bIsWorking)
831   Объявляет — const FConstrainedMeshDeformerTask& Task = AsyncMeshDeformTask->GetTask();
832   Вызывает Task.ExportResults(*TargetMesh)
```

<a id="sym-666443"></a>

## FGroupTopologyLaplacianDeformer::~FGroupTopologyLaplacianDeformer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 836 · function

```
FGroupTopologyLaplacianDeformer::~FGroupTopologyLaplacianDeformer()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 836–839

```
838 Вызывает Shutdown()
```

<a id="sym-666444"></a>

## FGroupTopologyLaplacianDeformer::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 841 · function

```
void FGroupTopologyLaplacianDeformer::Shutdown()
```

AST · строки 841–856

```
843 Если (AsyncMeshDeformTask != nullptr)
845   Если (AsyncMeshDeformTask->IsDone())
847     Операция — delete AsyncMeshDeformTask
849   Иначе
851     Вызывает AsyncMeshDeformTask->CancelAndDelete()
854   Записывает в AsyncMeshDeformTask значение nullptr
```

<a id="sym-666445"></a>

## UDeformMeshPolygonsTool::UDeformMeshPolygonsTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 862 · function

```
UDeformMeshPolygonsTool::UDeformMeshPolygonsTool()
```

AST · строки 862–865

```
864 Вызывает UInteractiveTool::SetToolDisplayName(LOCTEXT("DeformPolygroupsToolName", "PolyGroup Deform"))
```

<a id="sym-666446"></a>

## UDeformMeshPolygonsTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 867 · function

```
void UDeformMeshPolygonsTool::Setup()
```

AST · строки 867–966

```
869 Вызывает UMeshSurfacePointTool::Setup()
871 Записывает в LaplacianDeformer значение MakePimpl<FGroupTopologyLaplacianDeformer>()
874 Вызывает check(TargetWorld.IsValid())
875 Объявляет — FActorSpawnParameters SpawnInfo;
876 Записывает в PreviewMeshActor значение TargetWorld->SpawnActor<AInternalToolFrameworkActor>(FVector::ZeroVector, FRotator::ZeroRotator, SpawnInfo)
878 Записывает в DynamicMeshComponent значение NewObject<UDynamicMeshComponent>(PreviewMeshActor)
879 Вызывает DynamicMeshComponent->SetupAttachment(PreviewMeshActor->GetRootComponent())
880 Вызывает DynamicMeshComponent->RegisterComponent()
881 Записывает в WorldTransform значение UE::ToolTarget::GetLocalToWorldTransform(Target)
882 Вызывает DynamicMeshComponent->SetWorldTransform((FTransform)WorldTransform)
883 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(DynamicMeshComponent, Target)
886 Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target);
887 Цикл — for (int k = 0; k < MaterialSet.Materials.Num(); ++k)
889   Вызывает DynamicMeshComponent->SetMaterial(k, MaterialSet.Materials[k])
893 Вызывает DynamicMeshComponent->SetTangentsType(EDynamicMeshComponentTangentsMode::AutoCalculated)
894 Вызывает DynamicMeshComponent->SetMesh(UE::ToolTarget::GetDynamicMeshCopy(Target))
895 Записывает в OnDynamicMeshComponentChangedHandle значение DynamicMeshComponent->OnMeshChanged.Add(FSimpleMulticastDelegate::FDelegate::CreateUObject( this, &UDeformMeshPolygonsTool::OnDynamicMeshComponentChanged))
901 Записывает в TransformProps значение NewObject<UDeformMeshPolygonsTransformProperties>(this)
902 Вызывает AddToolPropertySource(TransformProps)
905 Вызывает MeshSpatial.SetMesh(DynamicMeshComponent->GetMesh())
906 Вызывает PrecomputeTopology()
909 Вызывает TopoSelector.Initialize(DynamicMeshComponent->GetMesh(), &Topology)
910 Вызывает TopoSelector.SetSpatialSource([this]() { return &GetSpatial(); })
911 Записывает в TopoSelector.PointsWithinToleranceTest значение [this](const FVector3d& Position1, const FVector3d& Position2, double TolScale) { return ToolSceneQueriesUtil::PointSnapQuery(CameraState, WorldTransform.TransformPosition(Position1), WorldTransform.TransformPosition(Position2), ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD() * TolScale); }
917 Вызывает UE::ToolTarget::HideSourceObject(Target)
920 Записывает в bInDrag значение false
923 Вызывает QuickAxisTranslater.Initialize()
924 Вызывает QuickAxisRotator.Initialize()
927 Записывает в PolyEdgesRenderer.LineColor значение FLinearColor::Red
928 Записывает в PolyEdgesRenderer.LineThickness значение 2.0
929 Записывает в HilightRenderer.LineColor значение FLinearColor::Green
930 Записывает в HilightRenderer.LineThickness значение 4.0f
934 Объявляет — const ELaplacianWeightScheme LaplacianWeightScheme = ConvertToLaplacianWeightScheme(TransformProps->SelectedWeightScheme);
936 Вызывает LaplacianDeformer->InitBackgroundWorker(LaplacianWeightScheme)
955 Если (Topology.Groups.Num() < 2)
957   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("NoGroupsWarning", "This object has only a single PolyGroup. Use the GrpGen, GrpPnt or TriSel (Create PolyGroup) tools to modify PolyGroups."), EToolMessageLevel::UserWarning)
963 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("DeformMeshPolygonsToolDescription", "Deform the mesh by directly manipulating (i.e. click-and-drag) the PolyGroup edges, faces, and vertices."), EToolMessageLevel::UserNotification)
```

<a id="sym-666447"></a>

## UDeformMeshPolygonsTool::Setup::__anon1ba935f80302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 910 · function

```
UDeformMeshPolygonsTool::Setup::__anon1ba935f80302()
```

Лямбда AST · строки 910–910

```
910 Захват лямбды — [this]
910 Возвращает &GetSpatial()
```

<a id="sym-666448"></a>

## UDeformMeshPolygonsTool::Setup::__anon1ba935f80402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 911 · function

```
UDeformMeshPolygonsTool::Setup::__anon1ba935f80402(const FVector3d& Position1, const FVector3d& Position2, double TolScale)
```

Лямбда AST · строки 911–914

```
911 Захват лямбды — [this]
912 Возвращает ToolSceneQueriesUtil::PointSnapQuery(CameraState, WorldTransform.TransformPosition(Position1), WorldTransform.TransformPosition(Position2), ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD() * TolScale)
```

<a id="sym-666449"></a>

## UDeformMeshPolygonsTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 968 · function

```
void UDeformMeshPolygonsTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 968–1006

```
970 Вызывает LongTransactions.CloseAll(GetToolManager())
973 Вызывает LaplacianDeformer.Reset()
975 Если (DynamicMeshComponent != nullptr)
977   Вызывает DynamicMeshComponent->OnMeshChanged.Remove(OnDynamicMeshComponentChangedHandle)
979   Вызывает UE::ToolTarget::ShowSourceObject(Target)
981   Если (ShutdownType == EToolShutdownType::Accept)
984     Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("DeformMeshPolygonsToolTransactionName", "PolyGroup Deform"))
985     Вызывает DynamicMeshComponent->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { FConversionToMeshDescriptionOptions ConversionOptions; ConversionOptions.bSetPolyGroups = false; // don't save polygroups, as we may change these temporarily in this tool just to get a different edit effect UE::ToolTarget::CommitDynamicMeshUpdate(Target, ReadMesh, false, ConversionOptions); })
992     Вызывает GetToolManager()->EndUndoTransaction()
995   Вызывает DynamicMeshComponent->UnregisterComponent()
996   Вызывает DynamicMeshComponent->DestroyComponent()
997   Записывает в DynamicMeshComponent значение nullptr
1000 Если (PreviewMeshActor != nullptr)
1002   Вызывает PreviewMeshActor->Destroy()
1003   Записывает в PreviewMeshActor значение nullptr
```

<a id="sym-666450"></a>

## UDeformMeshPolygonsTool::Shutdown::__anon1ba935f80502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 986 · function

```
UDeformMeshPolygonsTool::Shutdown::__anon1ba935f80502(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 986–991

```
985 Захват лямбды — [&]
987 Объявляет — FConversionToMeshDescriptionOptions ConversionOptions;
988 Записывает в ConversionOptions.bSetPolyGroups значение false
990 Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, ReadMesh, false, ConversionOptions)
```

<a id="sym-666451"></a>

## UDeformMeshPolygonsTool::NextTransformTypeAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1009 · function

```
void UDeformMeshPolygonsTool::NextTransformTypeAction()
```

AST · строки 1009–1023

```
1011 Если (bInDrag == false)
1013   Если (TransformProps->TransformMode == EQuickTransformerMode::AxisRotation)
1015     Записывает в TransformProps->TransformMode значение EQuickTransformerMode::AxisTranslation
1017   Иначе
1019     Записывает в TransformProps->TransformMode значение EQuickTransformerMode::AxisRotation
1021   Вызывает UpdateQuickTransformer()
```

<a id="sym-666452"></a>

## UDeformMeshPolygonsTool::RegisterActions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1026 · function

```
void UDeformMeshPolygonsTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

AST · строки 1026–1032

```
1028 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 2, TEXT("DeformNextTransformType"), LOCTEXT("DeformNextTransformType", "Next Transform Type"), LOCTEXT("DeformNextTransformTypeTooltip", "Cycle to next transform type"), EModifierKey::None, EKeys::Q, [this]() { NextTransformTypeAction(); })
```

<a id="sym-666453"></a>

## UDeformMeshPolygonsTool::RegisterActions::__anon1ba935f80602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1031 · function

```
UDeformMeshPolygonsTool::RegisterActions::__anon1ba935f80602()
```

Лямбда AST · строки 1031–1031

```
1031 Захват лямбды — [this]
1031 Вызывает NextTransformTypeAction()
```

<a id="sym-666454"></a>

## UDeformMeshPolygonsTool::OnDynamicMeshComponentChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1035 · function

```
void UDeformMeshPolygonsTool::OnDynamicMeshComponentChanged()
```

AST · строки 1035–1059

```
1037 Записывает в bSpatialDirty значение true
1038 Вызывает TopoSelector.Invalidate(true, false)
1042 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1046 Перебор — for (int VertexID : Mesh->VertexIndicesItr())
1048   Объявляет — const FVector3d Position = Mesh->GetVertex(VertexID);
1049   Записывает в LaplacianDeformer->SrcMeshConstraintBuffer[VertexID].Position значение Position
1053 Если (LaplacianDeformer->AsyncMeshDeformTask != nullptr)
1055   Вызывает LaplacianDeformer->AsyncMeshDeformTask->CancelAndDelete()
1056   Записывает в LaplacianDeformer->AsyncMeshDeformTask значение nullptr
1057   Записывает в LaplacianDeformer->bTaskSubmeshIsDirty значение true
```

<a id="sym-666455"></a>

## UDeformMeshPolygonsTool::GetSpatial

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1061 · function

```
FDynamicMeshAABBTree3 & UDeformMeshPolygonsTool::GetSpatial()
```

Границы Ctags · строки 1061–1069

```
1063 Если (bSpatialDirty)
1065   Вызывает MeshSpatial.Build()
1066   Записывает в bSpatialDirty значение false
1068 Возвращает MeshSpatial
```

<a id="sym-666456"></a>

## UDeformMeshPolygonsTool::HitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1072 · function

```
bool UDeformMeshPolygonsTool::HitTest(const FRay & WorldRay,FHitResult & OutHit)
```

AST · строки 1072–1114

```
1074 Объявляет — FRay3d LocalRay(WorldTransform.InverseTransformPosition((FVector3d)WorldRay.Origin), WorldTransform.InverseTransformVector((FVector3d)WorldRay.Direction));
1076 Вызывает UE::Geometry::Normalize(LocalRay.Direction)
1078 Объявляет — FGroupTopologySelection Selection;
1079 Объявляет — FVector3d LocalPosition, LocalNormal;
1080 Объявляет — FGroupTopologySelector::FSelectionSettings TopoSelectorSettings = GetTopoSelectorSettings();
1081 Если (TopoSelector.FindSelectedElement(TopoSelectorSettings, LocalRay, Selection, LocalPosition, LocalNormal) == false)
1083   Возвращает false
1086 Если (Selection.SelectedCornerIDs.Num() > 0)
1088   Записывает в OutHit.FaceIndex значение Selection.GetASelectedCornerID()
1089   Записывает в OutHit.Distance значение LocalRay.GetParameter(LocalPosition)
1090   Записывает в OutHit.ImpactPoint значение (FVector)WorldTransform.TransformPosition(LocalRay.PointAt(OutHit.Distance))
1092 Иначе
1092   Если (Selection.SelectedEdgeIDs.Num() > 0)
1094     Записывает в OutHit.FaceIndex значение Selection.GetASelectedEdgeID()
1095     Записывает в OutHit.Distance значение LocalRay.GetParameter(LocalPosition)
1096     Записывает в OutHit.ImpactPoint значение (FVector)WorldTransform.TransformPosition(LocalRay.PointAt(OutHit.Distance))
1098   Иначе
1100     Объявляет — int HitTID = GetSpatial().FindNearestHitTriangle(LocalRay);
1101     Если (HitTID != IndexConstants::InvalidID)
1103       Объявляет — FTriangle3d Triangle;
1104       Вызывает GetSpatial().GetMesh()->GetTriVertices(HitTID, Triangle.V[0], Triangle.V[1], Triangle.V[2])
1105       Объявляет — FIntrRay3Triangle3d Query(LocalRay, Triangle);
1106       Вызывает Query.Find()
1107       Записывает в OutHit.FaceIndex значение HitTID
1108       Записывает в OutHit.Distance значение Query.RayParameter
1109       Записывает в OutHit.Normal значение (FVector)WorldTransform.TransformVectorNoScale(GetSpatial().GetMesh()->GetTriNormal(HitTID))
1110       Записывает в OutHit.ImpactPoint значение (FVector)WorldTransform.TransformPosition(LocalRay.PointAt(Query.RayParameter))
1113 Возвращает true
```

<a id="sym-666457"></a>

## UDeformMeshPolygonsTool::OnBeginDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1117 · function

```
void UDeformMeshPolygonsTool::OnBeginDrag(const FRay & WorldRay)
```

AST · строки 1117–1222

```
1119 Объявляет — FRay3d LocalRay(WorldTransform.InverseTransformPosition((FVector3d)WorldRay.Origin), WorldTransform.InverseTransformVector((FVector3d)WorldRay.Direction));
1121 Вызывает UE::Geometry::Normalize(LocalRay.Direction)
1123 Вызывает HilightSelection.Clear()
1125 Объявляет — FGroupTopologySelection Selection;
1126 Объявляет — FVector3d LocalPosition, LocalNormal;
1127 Объявляет — FGroupTopologySelector::FSelectionSettings TopoSelectorSettings = GetTopoSelectorSettings();
1128 Объявляет — bool bHit = TopoSelector.FindSelectedElement(TopoSelectorSettings, LocalRay, Selection, LocalPosition, LocalNormal);
1130 Если (bHit == false)
1132   Записывает в bInDrag значение false
1133   Завершает вызов без значения
1136 Записывает в HilightSelection значение Selection
1138 Объявляет — FVector3d WorldHitPos = WorldTransform.TransformPosition(LocalPosition);
1139 Объявляет — FVector3d WorldHitNormal = WorldTransform.TransformVector(LocalNormal);
1141 Записывает в bInDrag значение true
1142 Записывает в StartHitPosWorld значение (FVector)WorldHitPos
1143 Записывает в LastHitPosWorld значение StartHitPosWorld
1144 Записывает в StartHitNormalWorld значение (FVector)WorldHitNormal
1146 Вызывает QuickAxisRotator.ClearAxisLock()
1147 Вызывает UpdateActiveSurfaceFrame(HilightSelection)
1148 Вызывает UpdateQuickTransformer()
1150 Записывает в LastBrushPosLocal значение (FVector)WorldTransform.InverseTransformPosition((FVector3d)LastHitPosWorld)
1151 Записывает в StartBrushPosLocal значение LastBrushPosLocal
1155 Записывает в DeformationStrategy значение TransformProps->DeformationStrategy
1159 Если (DeformationStrategy == EGroupTopologyDeformationStrategy::Laplacian)
1161   Записывает в LaplacianDeformer->bLocalize значение true
1164   Если (Selection.SelectedCornerIDs.Num() > 0)
1167     Вызывает LaplacianDeformer->SetActiveHandleCorners(Selection.SelectedCornerIDs.Array())
1169   Иначе
1169     Если (Selection.SelectedEdgeIDs.Num() > 0)
1172       Вызывает LaplacianDeformer->SetActiveHandleEdges(Selection.SelectedEdgeIDs.Array())
1174     Иначе
1174       Если (Selection.SelectedGroupIDs.Num() > 0)
1176         Вызывает LaplacianDeformer->SetActiveHandleFaces(Selection.SelectedGroupIDs.Array())
1181   Объявляет — bool bHasInteriorVerts = false;
1182   Объявляет — const auto& ROIFaces = LaplacianDeformer->GetROIFaces();
1183   Перебор — for (const auto& Face : ROIFaces)
1185     Записывает в bHasInteriorVerts значение bHasInteriorVerts || (Face.InteriorVerts.Num() != 0)
1188   Если (!bHasInteriorVerts)
1192     Записывает в DeformationStrategy значение EGroupTopologyDeformationStrategy::Linear
1194   Иначе
1198     Записывает в LaplacianDeformer->bTaskSubmeshIsDirty значение true
1202 Если (DeformationStrategy == EGroupTopologyDeformationStrategy::Linear)
1205   Если (Selection.SelectedCornerIDs.Num() > 0)
1208     Вызывает LinearDeformer.SetActiveHandleCorners(Selection.SelectedCornerIDs.Array())
1210   Иначе
1210     Если (Selection.SelectedEdgeIDs.Num() > 0)
1213       Вызывает LinearDeformer.SetActiveHandleEdges(Selection.SelectedEdgeIDs.Array())
1215     Иначе
1215       Если (Selection.SelectedGroupIDs.Num() > 0)
1217         Вызывает LinearDeformer.SetActiveHandleFaces(Selection.SelectedGroupIDs.Array())
1221 Вызывает BeginChange()
```

<a id="sym-666458"></a>

## UDeformMeshPolygonsTool::UpdateActiveSurfaceFrame

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1225 · function

```
void UDeformMeshPolygonsTool::UpdateActiveSurfaceFrame(FGroupTopologySelection & Selection)
```

AST · строки 1225–1246

```
1228 Записывает в ActiveSurfaceFrame.Origin значение (FVector3d)StartHitPosWorld
1229 Если (HilightSelection.SelectedCornerIDs.Num() == 1)
1233 Иначе
1235   Вызывает ActiveSurfaceFrame.AlignAxis(2, (FVector3d)StartHitNormalWorld)
1236   Если (HilightSelection.SelectedEdgeIDs.Num() == 1)
1238     Объявляет — FVector3d Tangent;
1239     Если (Topology.GetGroupEdgeTangent(HilightSelection.GetASelectedEdgeID(), Tangent))
1241       Записывает в Tangent значение WorldTransform.TransformVector(Tangent)
1242       Вызывает ActiveSurfaceFrame.ConstrainedAlignAxis(0, Tangent, ActiveSurfaceFrame.Z())
```

<a id="sym-666459"></a>

## UDeformMeshPolygonsTool::GetActiveQuickTransformer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1249 · function

```
FQuickTransformer * UDeformMeshPolygonsTool::GetActiveQuickTransformer()
```

AST · строки 1249–1259

```
1251 Если (TransformProps->TransformMode == EQuickTransformerMode::AxisRotation)
1253   Возвращает &QuickAxisRotator
1255 Иначе
1257   Возвращает &QuickAxisTranslater
```

<a id="sym-666460"></a>

## UDeformMeshPolygonsTool::UpdateQuickTransformer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1262 · function

```
void UDeformMeshPolygonsTool::UpdateQuickTransformer()
```

AST · строки 1262–1274

```
1264 Объявляет — bool bUseLocalAxes = (GetToolManager()->GetContextQueriesAPI()->GetCurrentCoordinateSystem() == EToolContextCoordinateSystem::Local);
1266 Если (bUseLocalAxes)
1268   Вызывает GetActiveQuickTransformer()->SetActiveWorldFrame(ActiveSurfaceFrame)
1270 Иначе
1272   Вызывает GetActiveQuickTransformer()->SetActiveFrameFromWorldAxes((FVector3d)StartHitPosWorld)
```

<a id="sym-666461"></a>

## UDeformMeshPolygonsTool::UpdateChangeFromROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1277 · function

```
void UDeformMeshPolygonsTool::UpdateChangeFromROI(bool bFinal)
```

AST · строки 1277–1292

```
1279 Если (ActiveVertexChange == nullptr)
1281   Завершает вызов без значения
1283 Объявляет — const bool bIsLaplacian = (DeformationStrategy == EGroupTopologyDeformationStrategy::Laplacian);
1285 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1286 Объявляет — const TSet<int>& ModifiedVertices = (bIsLaplacian) ? LaplacianDeformer->GetModifiedVertices() : LinearDeformer.GetModifiedVertices();
1288 Вызывает ActiveVertexChange->SaveVertices(Mesh, ModifiedVertices, !bFinal)
1289 Объявляет — const TSet<int>& ModifiedNormals = (bIsLaplacian) ? LaplacianDeformer->GetModifiedOverlayNormals() : LinearDeformer.GetModifiedOverlayNormals();
1291 Вызывает ActiveVertexChange->SaveOverlayNormals(Mesh, ModifiedNormals, !bFinal)
```

<a id="sym-666462"></a>

## UDeformMeshPolygonsTool::OnUpdateDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1295 · function

```
void UDeformMeshPolygonsTool::OnUpdateDrag(const FRay & Ray)
```

AST · строки 1295–1302

```
1297 Если (bInDrag)
1299   Записывает в bUpdatePending значение true
1300   Записывает в UpdateRay значение Ray
```

<a id="sym-666463"></a>

## UDeformMeshPolygonsTool::OnEndDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1304 · function

```
void UDeformMeshPolygonsTool::OnEndDrag(const FRay & Ray)
```

AST · строки 1304–1323

```
1306 Записывает в bInDrag значение false
1307 Записывает в bUpdatePending значение false
1310 Записывает в bSpatialDirty значение true
1312 Вызывает HilightSelection.Clear()
1313 Вызывает TopoSelector.Invalidate(true, false)
1314 Вызывает QuickAxisRotator.Reset()
1315 Вызывает QuickAxisTranslater.Reset()
1318 Если (DeformationStrategy == EGroupTopologyDeformationStrategy::Linear)
1321   Вызывает EndChange()
```

<a id="sym-666464"></a>

## UDeformMeshPolygonsTool::OnCancelDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1325 · function

```
void UDeformMeshPolygonsTool::OnCancelDrag()
```

AST · строки 1325–1341

```
1327 Записывает в bInDrag значение false
1328 Записывает в bUpdatePending значение false
1330 Вызывает HilightSelection.Clear()
1331 Вызывает TopoSelector.Invalidate(true, false)
1332 Вызывает QuickAxisRotator.Reset()
1333 Вызывает QuickAxisTranslater.Reset()
1335 Если (ActiveVertexChange)
1337   Вызывает LongTransactions.Close(GetToolManager())
1338   Операция — delete ActiveVertexChange
1339   Записывает в ActiveVertexChange значение nullptr
```

<a id="sym-666465"></a>

## UDeformMeshPolygonsTool::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1344 · function

```
bool UDeformMeshPolygonsTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 1344–1368

```
1347 Если (ActiveVertexChange == nullptr)
1349   Объявляет — FRay3d LocalRay(WorldTransform.InverseTransformPosition((FVector3d)DevicePos.WorldRay.Origin), WorldTransform.InverseTransformVector((FVector3d)DevicePos.WorldRay.Direction));
1351   Вызывает UE::Geometry::Normalize(LocalRay.Direction)
1353   Вызывает HilightSelection.Clear()
1354   Объявляет — FVector3d LocalPosition, LocalNormal;
1355   Объявляет — FGroupTopologySelector::FSelectionSettings TopoSelectorSettings = GetTopoSelectorSettings();
1356   Объявляет — bool bHit = TopoSelector.FindSelectedElement(TopoSelectorSettings, LocalRay, HilightSelection, LocalPosition, LocalNormal);
1358   Если (bHit)
1360     Записывает в StartHitPosWorld значение (FVector)WorldTransform.TransformPosition(LocalPosition)
1361     Записывает в StartHitNormalWorld значение (FVector)WorldTransform.TransformVector(LocalNormal)
1363     Вызывает UpdateActiveSurfaceFrame(HilightSelection)
1364     Вызывает UpdateQuickTransformer()
1367 Возвращает true
```

<a id="sym-666466"></a>

## UDeformMeshPolygonsTool::ComputeUpdate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1371 · function

```
void UDeformMeshPolygonsTool::ComputeUpdate()
```

AST · строки 1371–1437

```
1373 Если (bUpdatePending == true)
1379   Если (TransformProps->TransformMode == EQuickTransformerMode::AxisRotation)
1381     Вызывает ComputeUpdate_Rotate()
1383   Иначе
1385     Вызывает ComputeUpdate_Translate()
1389 Если (DeformationStrategy == EGroupTopologyDeformationStrategy::Laplacian)
1391   Объявляет — bool bIsWorking = LaplacianDeformer->IsTaskInFlight();
1393   Если (!bIsWorking)
1396     Если (LaplacianDeformer->bVertexPositionsNeedSync)
1399       Вызывает LaplacianDeformer->ExportDeformedPositions(DynamicMeshComponent->GetMesh())
1401       Записывает в LaplacianDeformer->bVertexPositionsNeedSync значение false
1404       Вызывает DynamicMeshComponent->FastNotifyPositionsUpdated(true, false, false)
1406       Вызывает GetToolManager()->PostInvalidation()
1407       Записывает в bSpatialDirty значение true
1408       Вызывает TopoSelector.Invalidate(true, false)
1412     Если (!LaplacianDeformer->bDeformerNeedsToRun && !bInDrag)
1414       Вызывает EndChange()
1419     Если (LaplacianDeformer->bDeformerNeedsToRun)
1421       Объявляет — FRichCurve* Curve = NULL;
1431       Объявляет — const ELaplacianWeightScheme LaplacianWeightScheme = ConvertToLaplacianWeightScheme(TransformProps->SelectedWeightScheme);
1433       Вызывает LaplacianDeformer->UpdateAndLaunchdWorker(LaplacianWeightScheme, Curve)
```

<a id="sym-666467"></a>

## UDeformMeshPolygonsTool::ComputeUpdate_Rotate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1440 · function

```
void UDeformMeshPolygonsTool::ComputeUpdate_Rotate()
```

AST · строки 1440–1521

```
1442 Объявляет — const bool bIsLaplacian = (DeformationStrategy == EGroupTopologyDeformationStrategy::Laplacian);
1443 Объявляет — FGroupTopologyDeformer& SelectedDeformer = (bIsLaplacian) ? *LaplacianDeformer : LinearDeformer;
1445 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1446 Объявляет — FVector NewHitPosWorld;
1448 Объявляет — FVector3d SnappedPoint;
1449 Если (QuickAxisRotator.UpdateSnap(FRay3d(UpdateRay), SnappedPoint))
1451   Записывает в NewHitPosWorld значение (FVector)SnappedPoint
1453 Иначе
1455   Завершает вызов без значения
1459 Объявляет — FVector3d SphereCenter = QuickAxisRotator.GetActiveWorldFrame().Origin;
1460 Если (QuickAxisRotator.HaveActiveSnapRotation() && QuickAxisRotator.GetHaveLockedToAxis() == false)
1462   Объявляет — FVector3d ToSnapPointVec = (SnappedPoint - SphereCenter);
1463   Объявляет — FVector3d ToEyeVec = (SnappedPoint - (FVector3d)CameraState.Position);
1464   Если (ToSnapPointVec.Dot(ToEyeVec) > 0)
1466     Завершает вызов без значения
1472 Если (QuickAxisRotator.HaveActiveSnapRotation() == false)
1474   Вызывает QuickAxisRotator.ClearAxisLock()
1476   Вызывает SelectedDeformer.ClearSolution(Mesh)
1479   Если (DeformationStrategy == EGroupTopologyDeformationStrategy::Linear)
1481     Вызывает DynamicMeshComponent->FastNotifyPositionsUpdated(true)
1482     Вызывает GetToolManager()->PostInvalidation()
1484   Записывает в bUpdatePending значение false
1485   Завершает вызов без значения
1489 Если (QuickAxisRotator.GetHaveLockedToAxis() == false)
1491   Вызывает QuickAxisRotator.SetAxisLock()
1492   Записывает в RotationStartPointWorld значение SnappedPoint
1493   Записывает в RotationStartFrame значение QuickAxisRotator.GetActiveRotationFrame()
1496 Объявляет — FVector2d RotateStartVec = RotationStartFrame.ToPlaneUV(RotationStartPointWorld, 2);
1497 Вызывает UE::Geometry::Normalize(RotateStartVec)
1498 Объявляет — FVector2d RotateToVec = RotationStartFrame.ToPlaneUV((FVector3d)NewHitPosWorld, 2);
1499 Вызывает UE::Geometry::Normalize(RotateToVec)
1500 Объявляет — double AngleRad = UE::Geometry::SignedAngleR(RotateStartVec, RotateToVec);
1501 Объявляет — FQuaterniond Rotation(WorldTransform.InverseTransformVectorNoScale(RotationStartFrame.Z()), AngleRad, false);
1502 Объявляет — FVector3d LocalOrigin = WorldTransform.InverseTransformPosition(RotationStartFrame.Origin);
1506 Вызывает SelectedDeformer.UpdateSolution(Mesh, [this, LocalOrigin, Rotation](FDynamicMesh3* TargetMesh, int VertIdx) { FVector3d V = TargetMesh->GetVertex(VertIdx); V -= LocalOrigin; V = Rotation * V; V += LocalOrigin; return V; })
1515 Если (!bIsLaplacian)
1517   Вызывает DynamicMeshComponent->FastNotifyPositionsUpdated(true)
1518   Вызывает GetToolManager()->PostInvalidation()
1520 Записывает в bUpdatePending значение false
```

<a id="sym-666468"></a>

## UDeformMeshPolygonsTool::ComputeUpdate_Rotate::__anon1ba935f80702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1506 · function

```
UDeformMeshPolygonsTool::ComputeUpdate_Rotate::__anon1ba935f80702(FDynamicMesh3* TargetMesh, int VertIdx)
```

Лямбда AST · строки 1506–1512

```
1506 Захват лямбды — [this, LocalOrigin, Rotation]
1507 Объявляет — FVector3d V = TargetMesh->GetVertex(VertIdx);
1508 Обновляет V операцией -= с LocalOrigin
1509 Записывает в V значение Rotation * V
1510 Обновляет V операцией += с LocalOrigin
1511 Возвращает V
```

<a id="sym-666469"></a>

## UDeformMeshPolygonsTool::ComputeUpdate_Translate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1524 · function

```
void UDeformMeshPolygonsTool::ComputeUpdate_Translate()
```

AST · строки 1524–1583

```
1526 Объявляет — const bool bIsLaplacian = (DeformationStrategy == EGroupTopologyDeformationStrategy::Laplacian);
1527 Объявляет — FGroupTopologyDeformer& SelectedDeformer = (bIsLaplacian) ? *LaplacianDeformer : LinearDeformer;
1529 Объявляет — TFunction<FVector3d(const FVector3d&)> PointConstraintFunc = nullptr;
1530 Если (GetToolManager()->GetContextQueriesAPI()->GetCurrentCoordinateSystem() == EToolContextCoordinateSystem::World)
1533   Записывает в PointConstraintFunc значение [&](const FVector3d& Pos) { FVector3d GridSnapPos; return ToolSceneQueriesUtil::FindWorldGridSnapPoint(this, Pos, GridSnapPos) ? GridSnapPos : Pos; }
1539 Объявляет — FVector NewHitPosWorld;
1540 Объявляет — FVector3d SnappedPoint;
1541 Если (QuickAxisTranslater.UpdateSnap(FRay3d(UpdateRay), SnappedPoint, PointConstraintFunc))
1543   Записывает в NewHitPosWorld значение (FVector)SnappedPoint
1545 Иначе
1547   Завершает вызов без значения
1550 Объявляет — FVector3d NewBrushPosLocal = WorldTransform.InverseTransformPosition(NewHitPosWorld);
1551 Объявляет — FVector3d NewMoveDelta = NewBrushPosLocal - (FVector3d)StartBrushPosLocal;
1553 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1554 Если (LastMoveDelta.SquaredLength() > 0.)
1556   Если (NewMoveDelta.SquaredLength() > 0.)
1561     Вызывает SelectedDeformer.UpdateSolution(Mesh, [this, NewMoveDelta](FDynamicMesh3* TargetMesh, int VertIdx) { return TargetMesh->GetVertex(VertIdx) + NewMoveDelta; })
1565   Иначе
1569     Вызывает SelectedDeformer.ClearSolution(Mesh)
1572   Если (!bIsLaplacian)
1574     Вызывает DynamicMeshComponent->FastNotifyPositionsUpdated(true)
1575     Вызывает GetToolManager()->PostInvalidation()
1579 Записывает в LastMoveDelta значение NewMoveDelta
1580 Записывает в LastBrushPosLocal значение NewBrushPosLocal
1582 Записывает в bUpdatePending значение false
```

<a id="sym-666470"></a>

## UDeformMeshPolygonsTool::ComputeUpdate_Translate::__anon1ba935f80802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1533 · function

```
UDeformMeshPolygonsTool::ComputeUpdate_Translate::__anon1ba935f80802(const FVector3d& Pos)
```

Лямбда AST · строки 1533–1536

```
1533 Захват лямбды — [&]
1534 Объявляет — FVector3d GridSnapPos;
1535 Возвращает ToolSceneQueriesUtil::FindWorldGridSnapPoint(this, Pos, GridSnapPos) ? GridSnapPos : Pos
```

<a id="sym-666471"></a>

## UDeformMeshPolygonsTool::ComputeUpdate_Translate::__anon1ba935f80902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1561 · function

```
UDeformMeshPolygonsTool::ComputeUpdate_Translate::__anon1ba935f80902(FDynamicMesh3* TargetMesh, int VertIdx)
```

Лямбда AST · строки 1561–1563

```
1561 Захват лямбды — [this, NewMoveDelta]
1562 Возвращает TargetMesh->GetVertex(VertIdx) + NewMoveDelta
```

<a id="sym-666472"></a>

## UDeformMeshPolygonsTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1586 · function

```
void UDeformMeshPolygonsTool::OnTick(float DeltaTime)
```

AST · строки 1586–1590

```
1588 Записывает в LaplacianDeformer->HandleWeights значение TransformProps->HandleWeight
1589 Записывает в LaplacianDeformer->bPostfixHandles значение TransformProps->bPostFixHandles
```

<a id="sym-666473"></a>

## UDeformMeshPolygonsTool::PrecomputeTopology

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1593 · function

```
void UDeformMeshPolygonsTool::PrecomputeTopology()
```

AST · строки 1593–1603

```
1595 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1596 Записывает в Topology значение FGroupTopology(Mesh, true)
1598 Вызывает LinearDeformer.Initialize(Mesh, &Topology)
1599 Вызывает LaplacianDeformer->Initialize(Mesh, &Topology)
1602 Вызывает LaplacianDeformer->InitializeConstraintBuffer()
```

<a id="sym-666474"></a>

## UDeformMeshPolygonsTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1606 · function

```
void UDeformMeshPolygonsTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 1606–1680

```
1608 Вызывает ComputeUpdate()
1610 Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
1611 Вызывает GetActiveQuickTransformer()->UpdateCameraState(CameraState)
1613 Записывает в DynamicMeshComponent->bExplicitShowWireframe значение TransformProps->bShowWireframe
1614 Объявляет — FDynamicMesh3* TargetMesh = DynamicMeshComponent->GetMesh();
1616 Вызывает PolyEdgesRenderer.BeginFrame(RenderAPI, CameraState)
1617 Вызывает PolyEdgesRenderer.SetTransform((FTransform)WorldTransform)
1620 Перебор — for (FGroupTopology::FGroupEdge& Edge : Topology.Edges)
1622   Объявляет — FVector3d A, B;
1623   Перебор — for (int eid : Edge.Span.Edges)
1625     Вызывает TargetMesh->GetEdgeV(eid, A, B)
1626     Вызывает PolyEdgesRenderer.DrawLine(A, B)
1630 Вызывает PolyEdgesRenderer.EndFrame()
1633 Вызывает HilightRenderer.BeginFrame(RenderAPI, CameraState)
1634 Вызывает HilightRenderer.SetTransform((FTransform)WorldTransform)
1636 Ветка препроцессора — #ifdef DEBUG_ROI_WEIGHTS
1637   Объявляет — FDynamicMesh3* MeshPtr = DynamicMeshComponent->GetMesh();
1638   Перебор — for (int32 VertexID : DynamicMeshComponent->GetMesh()->VertexIndicesItr())
1640     Объявляет — float Color = 1.f - SrcMeshConstraintBuffer[VertexID].Weight;
1641     Вызывает HilightRenderer.DrawPoint(MeshPtr->GetVertex(VertexID), FLinearColor(Color, Color, Color, 1.f), 8, true)
1646 Ветка препроцессора — #ifdef DEBUG_ROI_HANDLES
1647   Объявляет — const FLinearColor FOOF{1.f, 0.f, 1.f, 1.f};
1648   Перебор — for (int VertIdx : HandleVertices)
1650     Вызывает HilightRenderer.DrawViewFacingCircle(TargetMesh->GetVertex(VertIdx), 0.8f, 8, FOOF, 3, false)
1654 Ветка препроцессора — #ifdef DEBUG_ROI_TRIANGLES
1655   Объявляет — const FLinearColor Whiteish{0.67f, 0.67f, 0.67f, 1.f};
1656   Цикл — for (int32 i = 0; i < SubsetIDBuffer.Num(); i += 3)
1658     Объявляет — FVector3d A = TargetMesh->GetVertex(SubsetIDBuffer[i]);
1659     Объявляет — FVector3d B = TargetMesh->GetVertex(SubsetIDBuffer[i + 1]);
1660     Объявляет — FVector3d C = TargetMesh->GetVertex(SubsetIDBuffer[i + 2]);
1661     Вызывает HilightRenderer.DrawLine(A, B, Whiteish, 2.7f, true)
1662     Вызывает HilightRenderer.DrawLine(B, C, Whiteish, 2.7f, true)
1663     Вызывает HilightRenderer.DrawLine(C, A, Whiteish, 2.7f, true)
1667 Записывает в TopoSelector.VisualAngleSnapThreshold значение this->VisualAngleSnapThreshold
1668 Вызывает TopoSelector.DrawSelection(HilightSelection, &HilightRenderer, &CameraState)
1669 Вызывает HilightRenderer.EndFrame()
1672 Если (bInDrag)
1674   Вызывает GetActiveQuickTransformer()->Render(RenderAPI)
1676 Иначе
1678   Вызывает GetActiveQuickTransformer()->PreviewRender(RenderAPI)
```

<a id="sym-666475"></a>

## UDeformMeshPolygonsTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1683 · function

```
void UDeformMeshPolygonsTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 1683–1683

```
1683 Пустое тело функции.
```

<a id="sym-666476"></a>

## UDeformMeshPolygonsTool::GetTopoSelectorSettings

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1685 · function

```
FGroupTopologySelector::FSelectionSettings UDeformMeshPolygonsTool::GetTopoSelectorSettings()
```

AST · строки 1685–1693

```
1687 Объявляет — FGroupTopologySelector::FSelectionSettings TopoSelectorSettings;
1688 Записывает в TopoSelectorSettings.bEnableFaceHits значение TransformProps->bSelectFaces
1689 Записывает в TopoSelectorSettings.bEnableEdgeHits значение TransformProps->bSelectEdges
1690 Записывает в TopoSelectorSettings.bEnableCornerHits значение TransformProps->bSelectVertices
1692 Возвращает TopoSelectorSettings
```

<a id="sym-666477"></a>

## UDeformMeshPolygonsTool::BeginChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1700 · function

```
void UDeformMeshPolygonsTool::BeginChange()
```

AST · строки 1700–1713

```
1702 Объявляет — const bool bIsLaplacian = (DeformationStrategy == EGroupTopologyDeformationStrategy::Laplacian);
1703 Если (!bIsLaplacian || LaplacianDeformer->IsDone())
1705   Если (ActiveVertexChange == nullptr)
1707     Записывает в ActiveVertexChange значение new FMeshVertexChangeBuilder(EMeshVertexChangeComponents::VertexPositions | EMeshVertexChangeComponents::OverlayNormals)
1709     Вызывает UpdateChangeFromROI(false)
1710     Вызывает LongTransactions.Open(LOCTEXT("PolyMeshDeformationChange", "PolyMesh Edit"), GetToolManager())
```

<a id="sym-666478"></a>

## UDeformMeshPolygonsTool::EndChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DeformMeshPolygonsTool.cpp, строка 1716 · function

```
void UDeformMeshPolygonsTool::EndChange()
```

AST · строки 1716–1728

```
1718 Если (ActiveVertexChange != nullptr)
1720   Вызывает UpdateChangeFromROI(true)
1721   Вызывает GetToolManager()->EmitObjectChange(DynamicMeshComponent, MoveTemp(ActiveVertexChange->Change), LOCTEXT("PolyMeshDeformationChange", "PolyMesh Edit"))
1723   Вызывает LongTransactions.Close(GetToolManager())
1726 Операция — delete ActiveVertexChange
1727 Записывает в ActiveVertexChange значение nullptr
```

<a id="sym-666479"></a>

## DisplaceMeshToolLocals::ComputeDisplacement::FDirectionalFilter::FilterValue

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 54 · function

```
double DisplaceMeshToolLocals::ComputeDisplacement::FDirectionalFilter::FilterValue(const FVector3d & EvalNormal) const
```

AST · строки 54–67

```
56 Если (!bEnableFilter)
56   Возвращает 1.0
58 Объявляет — double DotWithFilterDirection = EvalNormal.Dot(FilterDirection);
59 Объявляет — double Offset = 1.0 / RampSlope;
60 Объявляет — double MinX = 1.0 - (2.0 + Offset) * FilterWidth;
61 Объявляет — double MaxX = FMathd::Min(1.0, MinX + Offset);
63 Если (FMathd::Abs(MaxX - MinX) < FMathd::ZeroTolerance)
63   Возвращает 0.0
65 Объявляет — double Y = (DotWithFilterDirection - MinX) / (MaxX - MinX);
66 Возвращает FMathd::Clamp(Y, 0.0, 1.0)
```

<a id="sym-666480"></a>

## DisplaceMeshToolLocals::ComputeDisplacement::ParallelDisplace

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 71 · function

```
void DisplaceMeshToolLocals::ComputeDisplacement::ParallelDisplace(const FDynamicMesh3 & Mesh,const TArray<FVector3d> & Positions,const FMeshNormals & Normals,TArray<FVector3d> & DisplacedPositions,TArray<int> * VerticesToDisplace,DisplaceFunc Displace,bool bUseParallel=true)
```

AST · строки 71–111

```
79 Вызывает ensure(Positions.Num() == Normals.GetNormals().Num())
80 Вызывает ensure(Positions.Num() == DisplacedPositions.Num())
81 Вызывает ensure(Mesh.VertexCount() == Positions.Num())
83 Если (VerticesToDisplace)
86   Перебор — for (int VID : Mesh.VertexIndicesItr())
88     Записывает в DisplacedPositions[VID] значение Positions[VID]
91   Вызывает ParallelFor(VerticesToDisplace->Num(), [&](int32 Idx) { const int VID = (*VerticesToDisplace)[Idx]; if (ensure(Mesh.IsVertex(VID))) // if this test fails then VerticesToDisplace is invalid { DisplacedPositions[VID] = Displace(VID, Positions[VID], Normals[VID]); } }, bUseParallel ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread)
100 Иначе
103   Вызывает ParallelFor(Mesh.MaxVertexID(), [&](int32 VID) { if (Mesh.IsVertex(VID)) { DisplacedPositions[VID] = Displace(VID, Positions[VID], Normals[VID]); } }, bUseParallel ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread)
```

<a id="sym-666481"></a>

## DisplaceMeshToolLocals::ComputeDisplacement::ParallelDisplace::__anon1fdb40050102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 92 · function

```
DisplaceMeshToolLocals::ComputeDisplacement::ParallelDisplace::__anon1fdb40050102(int32 Idx)
```

Лямбда AST · строки 92–98

```
91 Захват лямбды — [&]
93 Объявляет — const int VID = (*VerticesToDisplace)[Idx];
94 Если (ensure(Mesh.IsVertex(VID)))
96   Записывает в DisplacedPositions[VID] значение Displace(VID, Positions[VID], Normals[VID])
```

<a id="sym-666482"></a>

## DisplaceMeshToolLocals::ComputeDisplacement::ParallelDisplace::__anon1fdb40050202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 104 · function

```
DisplaceMeshToolLocals::ComputeDisplacement::ParallelDisplace::__anon1fdb40050202(int32 VID)
```

Лямбда AST · строки 104–109

```
103 Захват лямбды — [&]
105 Если (Mesh.IsVertex(VID))
107   Записывает в DisplacedPositions[VID] значение Displace(VID, Positions[VID], Normals[VID])
```

<a id="sym-666483"></a>

## DisplaceMeshToolLocals::ComputeDisplacement::Constant

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 114 · function

```
void DisplaceMeshToolLocals::ComputeDisplacement::Constant(const FDynamicMesh3 & Mesh,const TArray<FVector3d> & Positions,const FMeshNormals & Normals,TFunctionRef<float (int32,const FVector3d &,const FVector3d &)> IntensityFunc,TArray<FVector3d> & DisplacedPositions,TArray<int> * VerticesToDisplace=nullptr)
```

AST · строки 114–127

```
121 Вызывает ParallelDisplace(Mesh, Positions, Normals, DisplacedPositions, VerticesToDisplace, [&](int32 vid, const FVector3d& Position, const FVector3d& Normal) { double Intensity = IntensityFunc(vid, Position, Normal); return Position + (Intensity * Normal); })
```

<a id="sym-666484"></a>

## DisplaceMeshToolLocals::ComputeDisplacement::Constant::__anon1fdb40050302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 123 · function

```
DisplaceMeshToolLocals::ComputeDisplacement::Constant::__anon1fdb40050302(int32 vid, const FVector3d& Position, const FVector3d& Normal)
```

Лямбда AST · строки 123–126

```
122 Захват лямбды — [&]
124 Объявляет — double Intensity = IntensityFunc(vid, Position, Normal);
125 Возвращает Position + (Intensity * Normal)
```

<a id="sym-666485"></a>

## DisplaceMeshToolLocals::ComputeDisplacement::RandomNoise

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 130 · function

```
void DisplaceMeshToolLocals::ComputeDisplacement::RandomNoise(const FDynamicMesh3 & Mesh,const TArray<FVector3d> & Positions,const FMeshNormals & Normals,TFunctionRef<float (int32,const FVector3d &,const FVector3d &)> IntensityFunc,int RandomSeed,TArray<FVector3d> & DisplacedPositions,TArray<int> * VerticesToDisplace=nullptr)
```

AST · строки 130–149

```
138 Вызывает FMath::SRandInit(RandomSeed)
139 Вызывает ParallelDisplace(Mesh, Positions, Normals, DisplacedPositions, VerticesToDisplace, [&](int32 vid, const FVector3d& Position, const FVector3d& Normal) { // FMath::SRand() is not thread safe, hence we pass bUseParallel = false to ParallelDisplace to force // displacement to be single threaded double RandVal = 2.0 * (FMath::SRand() - 0.5); double Intensity = IntensityFunc(vid, Position, Normal); return Position + (Normal * RandVal * Intensity); }, false)
```

<a id="sym-666486"></a>

## DisplaceMeshToolLocals::ComputeDisplacement::RandomNoise::__anon1fdb40050402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 141 · function

```
DisplaceMeshToolLocals::ComputeDisplacement::RandomNoise::__anon1fdb40050402(int32 vid, const FVector3d& Position, const FVector3d& Normal)
```

Лямбда AST · строки 141–147

```
140 Захват лямбды — [&]
144 Объявляет — double RandVal = 2.0 * (FMath::SRand() - 0.5);
145 Объявляет — double Intensity = IntensityFunc(vid, Position, Normal);
146 Возвращает Position + (Normal * RandVal * Intensity)
```

<a id="sym-666487"></a>

## DisplaceMeshToolLocals::ComputeDisplacement::PerlinNoise

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 151 · function

```
void DisplaceMeshToolLocals::ComputeDisplacement::PerlinNoise(const FDynamicMesh3 & Mesh,const TArray<FVector3d> & Positions,const FMeshNormals & Normals,TFunctionRef<float (int32,const FVector3d &,const FVector3d &)> IntensityFunc,const TArray<FPerlinLayerProperties> & PerlinLayerProperties,int RandomSeed,TArray<FVector3d> & DisplacedPositions,TArray<int> * VerticesToDisplace=nullptr)
```

AST · строки 151–176

```
160 Вызывает FMath::SRandInit(RandomSeed)
161 Объявляет — const float RandomOffset = 10000.0f * FMath::SRand();
163 Вызывает ParallelDisplace(Mesh, Positions, Normals, DisplacedPositions, VerticesToDisplace, [&](int32 vid, const FVector3d& Position, const FVector3d& Normal) { // Compute the sum of Perlin noise evaluations for this point FVector EvalLocation(Position + RandomOffset); double TotalNoiseValue = 0.0; for (int32 Layer = 0; Layer < PerlinLayerProperties.Num(); ++Layer) { TotalNoiseValue += PerlinLayerProperties[Layer].Intensity * FMath::PerlinNoise3D(PerlinLayerProperties[Layer].Frequency * EvalLocation); } double Intensity = IntensityFunc(vid, Position, Normal); return Position + (TotalNoiseValue * Intensity * Normal); })
```

<a id="sym-666488"></a>

## DisplaceMeshToolLocals::ComputeDisplacement::PerlinNoise::__anon1fdb40050502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 165 · function

```
DisplaceMeshToolLocals::ComputeDisplacement::PerlinNoise::__anon1fdb40050502(int32 vid, const FVector3d& Position, const FVector3d& Normal)
```

Лямбда AST · строки 165–175

```
164 Захват лямбды — [&]
167 Объявляет — FVector EvalLocation(Position + RandomOffset);
168 Объявляет — double TotalNoiseValue = 0.0;
169 Цикл — for (int32 Layer = 0; Layer < PerlinLayerProperties.Num(); ++Layer)
171   Обновляет TotalNoiseValue операцией += с PerlinLayerProperties[Layer].Intensity * FMath::PerlinNoise3D(PerlinLayerProperties[Layer].Frequency * EvalLocation)
173 Объявляет — double Intensity = IntensityFunc(vid, Position, Normal);
174 Возвращает Position + (TotalNoiseValue * Intensity * Normal)
```

<a id="sym-666489"></a>

## DisplaceMeshToolLocals::ComputeDisplacement::Map

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 178 · function

```
void DisplaceMeshToolLocals::ComputeDisplacement::Map(const FDynamicMesh3 & Mesh,const TArray<FVector3d> & Positions,const FMeshNormals & Normals,TFunctionRef<float (int32,const FVector3d &,const FVector3d &)> IntensityFunc,const FSampledScalarField2f & DisplaceField,TArray<FVector3d> & DisplacedPositions,float DisplaceFieldBaseValue=128.0/255,FVector2f UVScale=FVector2f (1,1),FVector2f UVOffset=FVector2f (0,0),TArray<int> * VerticesToDisplace=nullptr,FRichCurve * AdjustmentCurve=nullptr,bool bUseParallel=true)
```

AST · строки 178–284

```
191 Объявляет — const FDynamicMeshUVOverlay* UVOverlay = Mesh.Attributes()->GetUVLayer(0);
196 Объявляет — float VHeight = DisplaceField.Height() * DisplaceField.CellDimensions.Y;
199 Объявляет — TArray<double> OffsetArray;
200 Вызывает OffsetArray.SetNumZeroed(Mesh.MaxVertexID())
202 Объявляет — auto ComputeOffsetForElement = [&](int32 ElementID) { if (!UVOverlay->IsElement(ElementID)) { return 0.0; } FVector2f UV = UVOverlay->GetElement(ElementID); // Adjust UV value and tile it. // Note that we're effectively stretching the texture to be square before tiling, since this
				// seems to be what non square textures do by default in UE. If we decide to tile without 
				// stretching by default someday, we'd do UV - FVector2f(FMath::Floor(UV.X), FMath:Floor(UV.Y/VHeight)*VHeight) // without multiplying by VHeight afterward. UV = UV * UVScale + UVOffset; UV = UV - FVector2f(FMath::Floor(UV.X), FMath::Floor(UV.Y)); UV.Y *= VHeight; double Offset = DisplaceField.BilinearSampleClamped(UV); if (AdjustmentCurve) { Offset = AdjustmentCurve->Eval(Offset); } Offset -= DisplaceFieldBaseValue; return Offset; };
232 Если (VerticesToDisplace)
234   Перебор — for (int VID : Mesh.VertexIndicesItr())
236     Записывает в DisplacedPositions[VID] значение Positions[VID]
240 Объявляет — const int NumVertices = VerticesToDisplace ? VerticesToDisplace->Num() : Mesh.MaxVertexID();
242 Вызывает ParallelFor(NumVertices, [&](int32 Idx) { const int VID = VerticesToDisplace ? (*VerticesToDisplace)[Idx] : Idx; if (Mesh.IsVertex(VID) == false) { return; } if (UVOverlay->IsSeamVertex(VID)) { // If the vertex is on a UV seam edge then average out offsets for all elements sharing the vertex FDynamicMesh3::FLocalIntArray TrianglesOut; Mesh.GetVtxTriangles(VID, TrianglesOut); for (const int TID : TrianglesOut) { int ElementID = UVOverlay->GetElementIDAtVertex(TID, VID); double Offset = ComputeOffsetForElement(ElementID); OffsetArray[VID] += Offset; } checkSlow(TrianglesOut.Num() > 0); OffsetArray[VID] /= TrianglesOut.Num(); } else { // Grab any triangle if it's not a uv seam vertex int TID = Mesh.GetVtxSingleTriangle(VID); if (Mesh.IsTriangle(TID)) { int ElementID = UVOverlay->GetElementIDAtVertex(TID, VID); double Offset = ComputeOffsetForElement(ElementID); OffsetArray[VID] = Offset; } } double Intensity = IntensityFunc(VID, Positions[VID], Normals[VID]); DisplacedPositions[VID] = Positions[VID] + (OffsetArray[VID] * Intensity * Normals[VID]); }, bUseParallel ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread)
```

<a id="sym-666490"></a>

## DisplaceMeshToolLocals::ComputeDisplacement::Map::__anon1fdb40050602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 203 · function

```
DisplaceMeshToolLocals::ComputeDisplacement::Map::__anon1fdb40050602(int32 ElementID)
```

Лямбда AST · строки 203–229

```
202 Захват лямбды — [&]
204 Если (!UVOverlay->IsElement(ElementID))
206   Возвращает 0.0
209 Объявляет — FVector2f UV = UVOverlay->GetElement(ElementID);
216 Записывает в UV значение UV * UVScale + UVOffset
217 Записывает в UV значение UV - FVector2f(FMath::Floor(UV.X), FMath::Floor(UV.Y))
218 Обновляет UV.Y операцией *= с VHeight
220 Объявляет — double Offset = DisplaceField.BilinearSampleClamped(UV);
221 Если (AdjustmentCurve)
223   Записывает в Offset значение AdjustmentCurve->Eval(Offset)
226 Обновляет Offset операцией -= с DisplaceFieldBaseValue
228 Возвращает Offset
```

<a id="sym-666491"></a>

## DisplaceMeshToolLocals::ComputeDisplacement::Map::__anon1fdb40050702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 243 · function

```
DisplaceMeshToolLocals::ComputeDisplacement::Map::__anon1fdb40050702(int32 Idx)
```

Лямбда AST · строки 243–283

```
242 Захват лямбды — [&]
244 Объявляет — const int VID = VerticesToDisplace ? (*VerticesToDisplace)[Idx] : Idx;
246 Если (Mesh.IsVertex(VID) == false)
248   Завершает вызов без значения
252 Если (UVOverlay->IsSeamVertex(VID))
255   Объявляет — FDynamicMesh3::FLocalIntArray TrianglesOut;
256   Вызывает Mesh.GetVtxTriangles(VID, TrianglesOut)
258   Перебор — for (const int TID : TrianglesOut)
260     Объявляет — int ElementID = UVOverlay->GetElementIDAtVertex(TID, VID);
261     Объявляет — double Offset = ComputeOffsetForElement(ElementID);
262     Обновляет OffsetArray[VID] операцией += с Offset
265   Вызывает checkSlow(TrianglesOut.Num() > 0)
266   Обновляет OffsetArray[VID] операцией /= с TrianglesOut.Num()
268 Иначе
271   Объявляет — int TID = Mesh.GetVtxSingleTriangle(VID);
272   Если (Mesh.IsTriangle(TID))
274     Объявляет — int ElementID = UVOverlay->GetElementIDAtVertex(TID, VID);
275     Объявляет — double Offset = ComputeOffsetForElement(ElementID);
276     Записывает в OffsetArray[VID] значение Offset
280 Объявляет — double Intensity = IntensityFunc(VID, Positions[VID], Normals[VID]);
281 Записывает в DisplacedPositions[VID] значение Positions[VID] + (OffsetArray[VID] * Intensity * Normals[VID])
```

<a id="sym-666492"></a>

## DisplaceMeshToolLocals::ComputeDisplacement::Sine

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 286 · function

```
void DisplaceMeshToolLocals::ComputeDisplacement::Sine(const FDynamicMesh3 & Mesh,const TArray<FVector3d> & Positions,const FMeshNormals & Normals,TFunctionRef<float (int32,const FVector3d &,const FVector3d &)> IntensityFunc,double Frequency,double PhaseShift,const FVector3d & Direction,TArray<FVector3d> & DisplacedPositions,TArray<int> * VerticesToDisplace=nullptr)
```

AST · строки 286–308

```
296 Объявляет — FQuaterniond RotateToDirection(Direction, { 0.0, 0.0, 1.0 });
298 Вызывает ParallelDisplace(Mesh, Positions, Normals, DisplacedPositions, VerticesToDisplace, [&](int32 vid, const FVector3d& Position, const FVector3d& Normal) { FVector3d RotatedPosition = RotateToDirection * Position; double DistXY = FMath::Sqrt(RotatedPosition.X * RotatedPosition.X + RotatedPosition.Y * RotatedPosition.Y); double Intensity = IntensityFunc(vid, Position, Normal); FVector3d Offset = Intensity * FMath::Sin(Frequency * DistXY + PhaseShift) * Direction; return Position + Offset; })
```

<a id="sym-666493"></a>

## DisplaceMeshToolLocals::ComputeDisplacement::Sine::__anon1fdb40050802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 300 · function

```
DisplaceMeshToolLocals::ComputeDisplacement::Sine::__anon1fdb40050802(int32 vid, const FVector3d& Position, const FVector3d& Normal)
```

Лямбда AST · строки 300–307

```
299 Захват лямбды — [&]
301 Объявляет — FVector3d RotatedPosition = RotateToDirection * Position;
302 Объявляет — double DistXY = FMath::Sqrt(RotatedPosition.X * RotatedPosition.X + RotatedPosition.Y * RotatedPosition.Y);
303 Объявляет — double Intensity = IntensityFunc(vid, Position, Normal);
304 Объявляет — FVector3d Offset = Intensity * FMath::Sin(Frequency * DistXY + PhaseShift) * Direction;
305 Возвращает Position + Offset
```

<a id="sym-666494"></a>

## DisplaceMeshToolLocals::FSubdivideMeshOp::FSubdivideMeshOp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 329 · prototype

```
DisplaceMeshToolLocals::FSubdivideMeshOp::FSubdivideMeshOp(const FDynamicMesh3 & SourceMesh,const FSubdivideParameters & InParameters,EDisplaceMeshToolSubdivisionType InSubdivisionType)
```

[Разбор связанной реализации](symbols-0667.md#sym-666497)

<a id="sym-666495"></a>

## DisplaceMeshToolLocals::FSubdivideMeshOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 330 · prototype

```
void DisplaceMeshToolLocals::FSubdivideMeshOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0667.md#sym-666498)

<a id="sym-666496"></a>

## DisplaceMeshToolLocals::FSubdivideMeshOp::ExtractVerticesToDisplace

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 332 · function

```
TUniquePtr<TArray<int>> DisplaceMeshToolLocals::FSubdivideMeshOp::ExtractVerticesToDisplace()
```

Возвращает результат MoveTemp с аргументами VerticesToDisplace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–335

```
334 Возвращает MoveTemp(VerticesToDisplace)
```

<a id="sym-666497"></a>

## DisplaceMeshToolLocals::FSubdivideMeshOp::FSubdivideMeshOp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 344 · function

```
DisplaceMeshToolLocals::FSubdivideMeshOp::FSubdivideMeshOp(const FDynamicMesh3 & SourceMesh,const FSubdivideParameters & InParameters,EDisplaceMeshToolSubdivisionType InSubdivisionType)
```

AST · строки 344–368

```
345 Инициализирует — : Parameters(InParameters), SubdivisionType(InSubdivisionType)
348 Вызывает ResultMesh->Copy(SourceMesh)
353 Вызывает ResultMesh->EnableVertexUVs(FVector2f::Zero())
354 Если (Parameters.WeightMap != nullptr)
356   Перебор — for (int32 vid : ResultMesh->VertexIndicesItr())
358     Вызывает ResultMesh->SetVertexUV(vid, FVector2f(Parameters.WeightMap->GetValue(vid), 0))
361 Иначе
363   Перебор — for (int32 vid : ResultMesh->VertexIndicesItr())
365     Вызывает ResultMesh->SetVertexUV(vid, FVector2f::One())
```

<a id="sym-666498"></a>

## DisplaceMeshToolLocals::FSubdivideMeshOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 370 · function

```
void DisplaceMeshToolLocals::FSubdivideMeshOp::CalculateResult(FProgressCancel * ProgressCancel)
```

AST · строки 370–471

```
372 Объявляет — const int SubdivisionsCount = Parameters.SubdivisionsCount;
373 Объявляет — bool bUsingSelection = Parameters.SelectedTriangles.Num() != ResultMesh->TriangleCount();
374 Если (SubdivisionType == EDisplaceMeshToolSubdivisionType::Flat)
376   Если (Parameters.SelectionType.IsSet())
378     Объявляет — EDisplaceMeshToolTriangleSelectionType SelectionType = Parameters.SelectionType.GetValue();
379     Если (SelectionType == EDisplaceMeshToolTriangleSelectionType::Material && Parameters.ActiveMaterialID.IsSet() && Parameters.ActiveMaterialID.GetValue() != INDEX_NONE)
383       Объявляет — TUniquePtr<FTessellationPattern> Pattern;
384       Если (bUsingSelection)
386         Записывает в Pattern значение FSelectiveTessellate::CreateConcentricRingsPatternFromSelectionAndMaterial(ResultMesh.Get(), SubdivisionsCount, Parameters.ActiveMaterialID.GetValue(), Parameters.SelectedTriangles)
388       Иначе
390         Записывает в Pattern значение FSelectiveTessellate::CreateConcentricRingsPatternFromMaterial(ResultMesh.Get(), SubdivisionsCount, Parameters.ActiveMaterialID.GetValue())
393       Объявляет — FDynamicMesh3 OutMesh;
394       Объявляет — FSelectiveTessellate Tessellator(ResultMesh.Get(), &OutMesh);
395       Записывает в Tessellator.Progress значение ProgressCancel
396       Вызывает Tessellator.SetPattern(Pattern.Get())
398       Записывает в VerticesToDisplace значение MakeUnique<TArray<int>>()
399       Записывает в Tessellator.TessInfo.SelectedVertices значение VerticesToDisplace.Get()
401       Если (ensureMsgf(Tessellator.Validate() == EOperationValidationResult::Ok, TEXT("The tessellator parameters are invalid.")))
403         Если (Tessellator.Compute())
405           Записывает в *ResultMesh значение MoveTemp(OutMesh)
409     Иначе
409       Если (bUsingSelection)
411         Объявляет — TUniquePtr<FTessellationPattern> Pattern =FSelectiveTessellate::CreateConcentricRingsTessellationPattern(ResultMesh.Get(), SubdivisionsCount, Parameters.SelectedTriangles);
413         Объявляет — FDynamicMesh3 OutMesh;
414         Объявляет — FSelectiveTessellate Tessellator(ResultMesh.Get(), &OutMesh);
415         Записывает в Tessellator.Progress значение ProgressCancel
416         Вызывает Tessellator.SetPattern(Pattern.Get())
418         Записывает в VerticesToDisplace значение MakeUnique<TArray<int>>()
419         Записывает в Tessellator.TessInfo.SelectedVertices значение VerticesToDisplace.Get()
421         Если (ensureMsgf(Tessellator.Validate() == EOperationValidationResult::Ok, TEXT("The tessellator parameters are invalid.")))
423           Если (Tessellator.Compute())
425             Записывает в *ResultMesh значение MoveTemp(OutMesh)
429       Иначе
433         Объявляет — FUniformTessellate Tessellator(ResultMesh.Get());
434         Записывает в Tessellator.Progress значение ProgressCancel
435         Записывает в Tessellator.TessellationNum значение SubdivisionsCount
437         Если (ensureMsgf(Tessellator.Validate() == EOperationValidationResult::Ok, TEXT("The tessellator parameters are invalid.")))
439           Вызывает Tessellator.Compute()
443   Иначе
445     Объявляет — FUniformTessellate Tessellator(ResultMesh.Get());
446     Записывает в Tessellator.Progress значение ProgressCancel
447     Записывает в Tessellator.TessellationNum значение SubdivisionsCount
449     Если (ensureMsgf(Tessellator.Validate() == EOperationValidationResult::Ok, TEXT("The tessellator parameters are invalid.")))
451       Вызывает Tessellator.Compute()
455 Иначе
455   Если (SubdivisionType == EDisplaceMeshToolSubdivisionType::PNTriangles)
457     Объявляет — FPNTriangles PNTriangles(ResultMesh.Get());
458     Записывает в PNTriangles.Progress значение ProgressCancel
459     Записывает в PNTriangles.TessellationLevel значение SubdivisionsCount
461     Если (ensureMsgf(PNTriangles.Validate() == EOperationValidationResult::Ok, TEXT("The tessellator parameters are invalid.")))
463       Вызывает PNTriangles.Compute()
466   Иначе
469     Вызывает checkNoEntry()
```

<a id="sym-666499"></a>

## DisplaceMeshToolLocals::FSubdivideMeshOpFactory::FSubdivideMeshOpFactory

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 476 · function

```
DisplaceMeshToolLocals::FSubdivideMeshOpFactory::FSubdivideMeshOpFactory(FDynamicMesh3 & SourceMeshIn,const FSubdivideParameters & InParameters,EDisplaceMeshToolSubdivisionType SubdivisionTypeIn)
```

AST · строки 476–482

```
479 Инициализирует — : SourceMesh(SourceMeshIn), Parameters(InParameters), SubdivisionType(SubdivisionTypeIn)
481 Пустое тело функции.
```

<a id="sym-666500"></a>

## DisplaceMeshToolLocals::FSubdivideMeshOpFactory::SetSubdivisionType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 484 · prototype

```
void DisplaceMeshToolLocals::FSubdivideMeshOpFactory::SetSubdivisionType(EDisplaceMeshToolSubdivisionType SubdivisionTypeIn)
```

[Разбор связанной реализации](symbols-0667.md#sym-666508)

<a id="sym-666501"></a>

## DisplaceMeshToolLocals::FSubdivideMeshOpFactory::GetSubdivisionType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 485 · prototype

```
EDisplaceMeshToolSubdivisionType DisplaceMeshToolLocals::FSubdivideMeshOpFactory::GetSubdivisionType() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666509)

<a id="sym-666502"></a>

## DisplaceMeshToolLocals::FSubdivideMeshOpFactory::SetSubdivisionsCount

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 487 · prototype

```
void DisplaceMeshToolLocals::FSubdivideMeshOpFactory::SetSubdivisionsCount(int SubdivisionsCountIn)
```

[Разбор связанной реализации](symbols-0667.md#sym-666510)

<a id="sym-666503"></a>

## DisplaceMeshToolLocals::FSubdivideMeshOpFactory::GetSubdivisionsCount

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 488 · prototype

```
int DisplaceMeshToolLocals::FSubdivideMeshOpFactory::GetSubdivisionsCount() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666511)

<a id="sym-666504"></a>

## DisplaceMeshToolLocals::FSubdivideMeshOpFactory::SetWeightMap

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 490 · prototype

```
void DisplaceMeshToolLocals::FSubdivideMeshOpFactory::SetWeightMap(TSharedPtr<FIndexedWeightMap,ESPMode::ThreadSafe> WeightMapIn)
```

[Разбор связанной реализации](symbols-0667.md#sym-666512)

<a id="sym-666505"></a>

## DisplaceMeshToolLocals::FSubdivideMeshOpFactory::SetSelectionType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 492 · function

```
void DisplaceMeshToolLocals::FSubdivideMeshOpFactory::SetSelectionType(EDisplaceMeshToolTriangleSelectionType SelectionTypeIn)
```

Выполняет присваивание Parameters.SelectionType из SelectionTypeIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 492–495

```
494 Записывает в Parameters.SelectionType значение SelectionTypeIn
```

<a id="sym-666506"></a>

## DisplaceMeshToolLocals::FSubdivideMeshOpFactory::SetActiveMaterialID

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 498 · function

```
void DisplaceMeshToolLocals::FSubdivideMeshOpFactory::SetActiveMaterialID(int ActiveMaterialID)
```

Выполняет присваивание Parameters.ActiveMaterialID из ActiveMaterialID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 498–501

```
500 Записывает в Parameters.ActiveMaterialID значение ActiveMaterialID
```

<a id="sym-666507"></a>

## DisplaceMeshToolLocals::FSubdivideMeshOpFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 503 · function

```
TUniquePtr<FDynamicMeshOperator> DisplaceMeshToolLocals::FSubdivideMeshOpFactory::MakeNewOperator()
```

AST · строки 503–506

```
505 Возвращает MakeUnique<FSubdivideMeshOp>(SourceMesh, Parameters, SubdivisionType)
```

<a id="sym-666508"></a>

## DisplaceMeshToolLocals::FSubdivideMeshOpFactory::SetSubdivisionType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 513 · function

```
void DisplaceMeshToolLocals::FSubdivideMeshOpFactory::SetSubdivisionType(EDisplaceMeshToolSubdivisionType SubdivisionTypeIn)
```

Выполняет присваивание SubdivisionType из SubdivisionTypeIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 513–516

```
515 Записывает в SubdivisionType значение SubdivisionTypeIn
```

<a id="sym-666509"></a>

## DisplaceMeshToolLocals::FSubdivideMeshOpFactory::GetSubdivisionType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 518 · function

```
EDisplaceMeshToolSubdivisionType DisplaceMeshToolLocals::FSubdivideMeshOpFactory::GetSubdivisionType() const
```

AST · строки 518–521

```
520 Возвращает SubdivisionType
```

<a id="sym-666510"></a>

## DisplaceMeshToolLocals::FSubdivideMeshOpFactory::SetSubdivisionsCount

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 523 · function

```
void DisplaceMeshToolLocals::FSubdivideMeshOpFactory::SetSubdivisionsCount(int SubdivisionsCountIn)
```

Выполняет присваивание Parameters.SubdivisionsCount из SubdivisionsCountIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 523–526

```
525 Записывает в Parameters.SubdivisionsCount значение SubdivisionsCountIn
```

<a id="sym-666511"></a>

## DisplaceMeshToolLocals::FSubdivideMeshOpFactory::GetSubdivisionsCount

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 528 · function

```
int DisplaceMeshToolLocals::FSubdivideMeshOpFactory::GetSubdivisionsCount() const
```

AST · строки 528–531

```
530 Возвращает Parameters.SubdivisionsCount
```

<a id="sym-666512"></a>

## DisplaceMeshToolLocals::FSubdivideMeshOpFactory::SetWeightMap

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 533 · function

```
void DisplaceMeshToolLocals::FSubdivideMeshOpFactory::SetWeightMap(TSharedPtr<FIndexedWeightMap,ESPMode::ThreadSafe> WeightMapIn)
```

Выполняет присваивание Parameters.WeightMap из WeightMapIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 533–536

```
535 Записывает в Parameters.WeightMap значение WeightMapIn
```

<a id="sym-666513"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOp::FDisplaceMeshOp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 572 · prototype

```
DisplaceMeshToolLocals::FDisplaceMeshOp::FDisplaceMeshOp(TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> SourceMeshIn,const DisplaceMeshParameters & DisplaceParametersIn,EDisplaceMeshToolDisplaceType DisplacementTypeIn)
```

[Разбор связанной реализации](symbols-0667.md#sym-666515)

<a id="sym-666514"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 575 · prototype

```
void DisplaceMeshToolLocals::FDisplaceMeshOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0667.md#sym-666516)

<a id="sym-666515"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOp::FDisplaceMeshOp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 586 · function

```
DisplaceMeshToolLocals::FDisplaceMeshOp::FDisplaceMeshOp(TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> SourceMeshIn,const DisplaceMeshParameters & DisplaceParametersIn,EDisplaceMeshToolDisplaceType DisplacementTypeIn)
```

AST · строки 586–594

```
589 Инициализирует — : SourceMesh(MoveTemp(SourceMeshIn)), Parameters(DisplaceParametersIn), DisplacementType(DisplacementTypeIn)
593 Пустое тело функции.
```

<a id="sym-666516"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 596 · function

```
void DisplaceMeshToolLocals::FDisplaceMeshOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 596–732

```
598 Если (Progress && Progress->Cancelled())
598   Завершает вызов без значения
599 Вызывает ResultMesh->Copy(*SourceMesh)
601 Если (Progress && Progress->Cancelled())
601   Завершает вызов без значения
603 Если (DisplacementType == EDisplaceMeshToolDisplaceType::DisplacementMap && !Parameters.DisplacementMap)
605   Завершает вызов без значения
608 Записывает в SourceNormals значение FMeshNormals(SourceMesh.Get())
609 Вызывает SourceNormals.ComputeVertexNormals()
611 Если (Progress && Progress->Cancelled())
611   Завершает вызов без значения
613 Вызывает SourcePositions.SetNum(SourceMesh->MaxVertexID())
614 Перебор — for (int vid : SourceMesh->VertexIndicesItr())
616   Записывает в SourcePositions[vid] значение SourceMesh->GetVertex(vid)
619 Если (Progress && Progress->Cancelled())
619   Завершает вызов без значения
620 Вызывает DisplacedPositions.SetNum(SourceMesh->MaxVertexID())
622 Если (Progress && Progress->Cancelled())
622   Завершает вызов без значения
624 Объявляет — ComputeDisplacement::FDirectionalFilter DirectionalFilter{ Parameters.bEnableFilter, FVector3d(Parameters.FilterDirection), Parameters.FilterWidth };
627 Объявляет — double Intensity = Parameters.DisplaceIntensity;
629 Объявляет — TUniqueFunction<float(int32 vid, const FVector3d&)> WeightMapQueryFunc = [&](int32, const FVector3d&) { return 1.0f; };
630 Если (Parameters.WeightMap.IsValid())
632   Если (SourceMesh->IsCompactV() && SourceMesh->VertexCount() == Parameters.WeightMap->Num())
634     Записывает в WeightMapQueryFunc значение [&](int32 vid, const FVector3d& Pos) { return Parameters.WeightMap->GetValue(vid); }
636   Иначе
640     Записывает в WeightMapQueryFunc значение [&](int32 vid, const FVector3d& Pos) { return SourceMesh->GetVertexUV(vid).X; }
643 Объявляет — auto IntensityFunc = [&](int32 vid, const FVector3d& Position, const FVector3d& Normal) { return Intensity * DirectionalFilter.FilterValue(Normal) * WeightMapQueryFunc(vid, Position); };
651 Выбор ветви — switch (DisplacementType)
653   Ветка default
654   Ветка EDisplaceMeshToolDisplaceType::Constant
655     Вызывает ComputeDisplacement::Constant(*SourceMesh, SourcePositions, SourceNormals, IntensityFunc, DisplacedPositions, Parameters.VerticesToDisplace.Get())
661     Выходит из ближайшего цикла или switch — break;
663   Ветка EDisplaceMeshToolDisplaceType::RandomNoise
664     Вызывает ComputeDisplacement::RandomNoise(*SourceMesh, SourcePositions, SourceNormals, IntensityFunc, Parameters.RandomSeed, DisplacedPositions, Parameters.VerticesToDisplace.Get())
671     Выходит из ближайшего цикла или switch — break;
673   Ветка EDisplaceMeshToolDisplaceType::PerlinNoise
674     Вызывает ComputeDisplacement::PerlinNoise(*SourceMesh, SourcePositions, SourceNormals, IntensityFunc, Parameters.PerlinLayerProperties, Parameters.RandomSeed, DisplacedPositions, Parameters.VerticesToDisplace.Get())
682     Выходит из ближайшего цикла или switch — break;
684   Ветка EDisplaceMeshToolDisplaceType::DisplacementMap
685     Вызывает ComputeDisplacement::Map(*SourceMesh, SourcePositions, SourceNormals, IntensityFunc, Parameters.DisplaceField, DisplacedPositions, Parameters.DisplacementMapBaseValue, Parameters.UVScale, Parameters.UVOffset, Parameters.VerticesToDisplace.Get(), Parameters.AdjustmentCurve.Get())
696     Выходит из ближайшего цикла или switch — break;
698   Ветка EDisplaceMeshToolDisplaceType::SineWave
699     Вызывает ComputeDisplacement::Sine(*SourceMesh, SourcePositions, SourceNormals, IntensityFunc, Parameters.SineWaveFrequency, Parameters.SineWavePhaseShift, (FVector3d)Parameters.SineWaveDirection, DisplacedPositions, Parameters.VerticesToDisplace.Get())
708     Выходит из ближайшего цикла или switch — break;
712 Перебор — for (int vid : ResultMesh->VertexIndicesItr())
714   Вызывает ResultMesh->SetVertex(vid, DisplacedPositions[vid])
718 Если (Parameters.bRecalculateNormals)
720   Если (ResultMesh->HasAttributes())
722     Объявляет — FMeshNormals Normals(ResultMesh.Get());
723     Объявляет — FDynamicMeshNormalOverlay* NormalOverlay = ResultMesh->Attributes()->PrimaryNormals();
724     Вызывает Normals.RecomputeOverlayNormals(NormalOverlay)
725     Вызывает Normals.CopyToOverlay(NormalOverlay)
727   Иначе
729     Вызывает FMeshNormals::QuickComputeVertexNormals(*ResultMesh)
```

<a id="sym-666517"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOp::CalculateResult::__anon1fdb40050902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 629 · function

```
DisplaceMeshToolLocals::FDisplaceMeshOp::CalculateResult::__anon1fdb40050902(int32, const FVector3d&)
```

Лямбда AST · строки 629–629

```
629 Захват лямбды — [&]
629 Возвращает 1.0f
```

<a id="sym-666518"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOp::CalculateResult::__anon1fdb40050a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 634 · function

```
DisplaceMeshToolLocals::FDisplaceMeshOp::CalculateResult::__anon1fdb40050a02(int32 vid, const FVector3d& Pos)
```

Лямбда AST · строки 634–634

```
634 Захват лямбды — [&]
634 Возвращает Parameters.WeightMap->GetValue(vid)
```

<a id="sym-666519"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOp::CalculateResult::__anon1fdb40050b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 640 · function

```
DisplaceMeshToolLocals::FDisplaceMeshOp::CalculateResult::__anon1fdb40050b02(int32 vid, const FVector3d& Pos)
```

Лямбда AST · строки 640–640

```
640 Захват лямбды — [&]
640 Возвращает SourceMesh->GetVertexUV(vid).X
```

<a id="sym-666520"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOp::CalculateResult::__anon1fdb40050c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 644 · function

```
DisplaceMeshToolLocals::FDisplaceMeshOp::CalculateResult::__anon1fdb40050c02(int32 vid, const FVector3d& Position, const FVector3d& Normal)
```

Лямбда AST · строки 644–646

```
643 Захват лямбды — [&]
645 Возвращает Intensity * DirectionalFilter.FilterValue(Normal) * WeightMapQueryFunc(vid, Position)
```

<a id="sym-666521"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::FDisplaceMeshOpFactory

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 737 · function

```
DisplaceMeshToolLocals::FDisplaceMeshOpFactory::FDisplaceMeshOpFactory(TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> & SourceMeshIn,const DisplaceMeshParameters & DisplaceParametersIn,EDisplaceMeshToolDisplaceType DisplacementTypeIn)
```

AST · строки 737–764

```
740 Инициализирует — : SourceMesh(SourceMeshIn)
743 Вызывает SetIntensity(DisplaceParametersIn.DisplaceIntensity)
744 Вызывает SetRandomSeed(DisplaceParametersIn.RandomSeed)
745 Вызывает SetDisplacementMap(DisplaceParametersIn.DisplacementMap, DisplaceParametersIn.DisplacementMapChannel)
746 Вызывает SetFrequency(DisplaceParametersIn.SineWaveFrequency)
747 Вызывает SetPhaseShift(DisplaceParametersIn.SineWavePhaseShift)
748 Вызывает SetSineWaveDirection(DisplaceParametersIn.SineWaveDirection)
749 Вызывает SetEnableDirectionalFilter(DisplaceParametersIn.bEnableFilter)
750 Вызывает SetFilterDirection(DisplaceParametersIn.FilterDirection)
751 Вызывает SetFilterFalloffWidth(DisplaceParametersIn.FilterWidth)
752 Вызывает SetPerlinNoiseLayerProperties(DisplaceParametersIn.PerlinLayerProperties)
753 Вызывает SetDisplacementType(DisplacementTypeIn)
754 Вызывает SetVerticesToDisplace(DisplaceParametersIn.VerticesToDisplace)
756 Записывает в Parameters.WeightMap значение DisplaceParametersIn.WeightMap
757 Записывает в Parameters.WeightMapQueryFunc значение DisplaceParametersIn.WeightMapQueryFunc
759 Записывает в Parameters.DisplacementMapBaseValue значение DisplaceParametersIn.DisplacementMapBaseValue
760 Записывает в Parameters.UVScale значение DisplaceParametersIn.UVScale
761 Записывает в Parameters.UVOffset значение DisplaceParametersIn.UVOffset
763 Записывает в Parameters.AdjustmentCurve значение DisplaceParametersIn.AdjustmentCurve
```

<a id="sym-666522"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetIntensity

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 766 · prototype

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetIntensity(float IntensityIn)
```

[Разбор связанной реализации](symbols-0667.md#sym-666541)

<a id="sym-666523"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetRandomSeed

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 767 · prototype

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetRandomSeed(int RandomSeedIn)
```

[Разбор связанной реализации](symbols-0667.md#sym-666542)

<a id="sym-666524"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetDisplacementMap

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 768 · prototype

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetDisplacementMap(UTexture2D * DisplacementMapIn,int32 ChannelIn)
```

[Разбор связанной реализации](symbols-0667.md#sym-666543)

<a id="sym-666525"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetDisplacementMapUVAdjustment

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 769 · prototype

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetDisplacementMapUVAdjustment(const FVector2f & UVScale,const FVector2f & UVOffset)
```

[Разбор связанной реализации](symbols-0667.md#sym-666544)

<a id="sym-666526"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetDisplacementMapBaseValue

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 770 · prototype

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetDisplacementMapBaseValue(float DisplacementMapBaseValue)
```

[Разбор связанной реализации](symbols-0667.md#sym-666545)

<a id="sym-666527"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetAdjustmentCurve

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 771 · prototype

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetAdjustmentCurve(UCurveFloat * CurveFloat)
```

[Разбор связанной реализации](symbols-0667.md#sym-666546)

<a id="sym-666528"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetFrequency

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 772 · prototype

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetFrequency(float FrequencyIn)
```

[Разбор связанной реализации](symbols-0667.md#sym-666547)

<a id="sym-666529"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetPhaseShift

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 773 · prototype

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetPhaseShift(float PhaseShiftIn)
```

[Разбор связанной реализации](symbols-0667.md#sym-666548)

<a id="sym-666530"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetSineWaveDirection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 774 · prototype

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetSineWaveDirection(const FVector & Direction)
```

[Разбор связанной реализации](symbols-0667.md#sym-666549)

<a id="sym-666531"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetDisplacementType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 775 · prototype

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetDisplacementType(EDisplaceMeshToolDisplaceType TypeIn)
```

[Разбор связанной реализации](symbols-0667.md#sym-666550)

<a id="sym-666532"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetEnableDirectionalFilter

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 776 · prototype

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetEnableDirectionalFilter(bool EnableDirectionalFilter)
```

[Разбор связанной реализации](symbols-0667.md#sym-666552)

<a id="sym-666533"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetFilterDirection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 777 · prototype

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetFilterDirection(const FVector & Direction)
```

[Разбор связанной реализации](symbols-0667.md#sym-666553)

<a id="sym-666534"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetFilterFalloffWidth

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 778 · prototype

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetFilterFalloffWidth(float FalloffWidth)
```

[Разбор связанной реализации](symbols-0667.md#sym-666554)

<a id="sym-666535"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetPerlinNoiseLayerProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 779 · prototype

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetPerlinNoiseLayerProperties(const TArray<FPerlinLayerProperties> & PerlinLayerProperties)
```

[Разбор связанной реализации](symbols-0667.md#sym-666555)

<a id="sym-666536"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetWeightMap

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 780 · prototype

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetWeightMap(TSharedPtr<FIndexedWeightMap,ESPMode::ThreadSafe> WeightMap)
```

[Разбор связанной реализации](symbols-0667.md#sym-666556)

<a id="sym-666537"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetRecalculateNormals

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 781 · prototype

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetRecalculateNormals(bool bRecalculateNormals)
```

[Разбор связанной реализации](symbols-0667.md#sym-666557)

<a id="sym-666538"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetVerticesToDisplace

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 782 · prototype

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetVerticesToDisplace(TSharedPtr<TArray<int>,ESPMode::ThreadSafe> VerticesToDisplace)
```

[Разбор связанной реализации](symbols-0667.md#sym-666558)

<a id="sym-666539"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 784 · function

```
TUniquePtr<FDynamicMeshOperator> DisplaceMeshToolLocals::FDisplaceMeshOpFactory::MakeNewOperator()
```

AST · строки 784–787

```
786 Возвращает MakeUnique<FDisplaceMeshOp>(SourceMesh, Parameters, DisplacementType)
```

<a id="sym-666540"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::UpdateMap

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 789 · prototype

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::UpdateMap()
```

[Разбор связанной реализации](symbols-0667.md#sym-666551)

<a id="sym-666541"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetIntensity

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 797 · function

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetIntensity(float IntensityIn)
```

Выполняет присваивание Parameters.DisplaceIntensity из IntensityIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 797–800

```
799 Записывает в Parameters.DisplaceIntensity значение IntensityIn
```

<a id="sym-666542"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetRandomSeed

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 802 · function

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetRandomSeed(int RandomSeedIn)
```

Выполняет присваивание Parameters.RandomSeed из RandomSeedIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 802–805

```
804 Записывает в Parameters.RandomSeed значение RandomSeedIn
```

<a id="sym-666543"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetDisplacementMap

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 807 · function

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetDisplacementMap(UTexture2D * DisplacementMapIn,int32 ChannelIn)
```

AST · строки 807–815

```
809 Записывает в Parameters.DisplacementMap значение DisplacementMapIn
810 Записывает в Parameters.DisplacementMapChannel значение ChannelIn
814 Вызывает UpdateMap()
```

<a id="sym-666544"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetDisplacementMapUVAdjustment

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 817 · function

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetDisplacementMapUVAdjustment(const FVector2f & UVScale,const FVector2f & UVOffset)
```

AST · строки 817–821

```
819 Записывает в Parameters.UVScale значение UVScale
820 Записывает в Parameters.UVOffset значение UVOffset
```

<a id="sym-666545"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetDisplacementMapBaseValue

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 823 · function

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetDisplacementMapBaseValue(float DisplacementMapBaseValue)
```

Выполняет присваивание Parameters.DisplacementMapBaseValue из DisplacementMapBaseValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 823–828

```
827 Записывает в Parameters.DisplacementMapBaseValue значение DisplacementMapBaseValue
```

<a id="sym-666546"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetAdjustmentCurve

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 830 · function

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetAdjustmentCurve(UCurveFloat * CurveFloat)
```

AST · строки 830–835

```
832 Записывает в Parameters.AdjustmentCurve значение CurveFloat ? TSharedPtr<FRichCurve, ESPMode::ThreadSafe>( static_cast<FRichCurve*>(CurveFloat->FloatCurve.Duplicate())) : nullptr
```

<a id="sym-666547"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetFrequency

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 837 · function

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetFrequency(float FrequencyIn)
```

Выполняет присваивание Parameters.SineWaveFrequency из FrequencyIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 837–840

```
839 Записывает в Parameters.SineWaveFrequency значение FrequencyIn
```

<a id="sym-666548"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetPhaseShift

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 842 · function

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetPhaseShift(float PhaseShiftIn)
```

Выполняет присваивание Parameters.SineWavePhaseShift из PhaseShiftIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 842–845

```
844 Записывает в Parameters.SineWavePhaseShift значение PhaseShiftIn
```

<a id="sym-666549"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetSineWaveDirection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 847 · function

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetSineWaveDirection(const FVector & Direction)
```

AST · строки 847–850

```
849 Записывает в Parameters.SineWaveDirection значение Direction.GetSafeNormal()
```

<a id="sym-666550"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetDisplacementType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 852 · function

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetDisplacementType(EDisplaceMeshToolDisplaceType TypeIn)
```

Выполняет присваивание DisplacementType из TypeIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 852–855

```
854 Записывает в DisplacementType значение TypeIn
```

<a id="sym-666551"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::UpdateMap

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 857 · function

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::UpdateMap()
```

AST · строки 857–893

```
859 Если (Parameters.DisplacementMap == nullptr || Parameters.DisplacementMap->GetPlatformData() == nullptr || Parameters.DisplacementMap->GetPlatformData()->Mips.Num() < 1)
863   Записывает в Parameters.DisplaceField значение FSampledScalarField2f()
864   Вызывает Parameters.DisplaceField.GridValues.Assign(0)
865   Завершает вызов без значения
868 Объявляет — TImageBuilder<FVector4f> DisplacementMapValues;
869 Если (!UE::AssetUtils::ReadTexture(Parameters.DisplacementMap, DisplacementMapValues, false))
871   Записывает в Parameters.DisplaceField значение FSampledScalarField2f()
872   Вызывает Parameters.DisplaceField.GridValues.Assign(0)
874 Иначе
876   Объявляет — const FImageDimensions DisplacementMapDimensions = DisplacementMapValues.GetDimensions();
877   Объявляет — int64 TextureWidth = DisplacementMapDimensions.GetWidth();
878   Объявляет — int64 TextureHeight = DisplacementMapDimensions.GetHeight();
879   Вызывает Parameters.DisplaceField.Resize(TextureWidth, TextureHeight, 0.0f)
882   Вызывает Parameters.DisplaceField.SetCellSize(1.0f / (float)TextureWidth)
884   Цикл — for (int64 y = 0; y < TextureHeight; ++y)
886     Цикл — for (int64 x = 0; x < TextureWidth; ++x)
888       Записывает в Parameters.DisplaceField.GridValues[y * TextureWidth + x] значение DisplacementMapValues.GetPixel(y * TextureWidth + x)[Parameters.DisplacementMapChannel]
```

<a id="sym-666552"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetEnableDirectionalFilter

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 895 · function

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetEnableDirectionalFilter(bool EnableDirectionalFilter)
```

Выполняет присваивание Parameters.bEnableFilter из EnableDirectionalFilter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 895–898

```
897 Записывает в Parameters.bEnableFilter значение EnableDirectionalFilter
```

<a id="sym-666553"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetFilterDirection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 900 · function

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetFilterDirection(const FVector & Direction)
```

AST · строки 900–903

```
902 Записывает в Parameters.FilterDirection значение Direction.GetSafeNormal()
```

<a id="sym-666554"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetFilterFalloffWidth

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 905 · function

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetFilterFalloffWidth(float FalloffWidth)
```

Выполняет присваивание Parameters.FilterWidth из FalloffWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 905–908

```
907 Записывает в Parameters.FilterWidth значение FalloffWidth
```

<a id="sym-666555"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetPerlinNoiseLayerProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 910 · function

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetPerlinNoiseLayerProperties(const TArray<FPerlinLayerProperties> & LayerProperties)
```

Выполняет присваивание Parameters.PerlinLayerProperties из LayerProperties. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 910–913

```
912 Записывает в Parameters.PerlinLayerProperties значение LayerProperties
```

<a id="sym-666556"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetWeightMap

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 915 · function

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetWeightMap(TSharedPtr<FIndexedWeightMap,ESPMode::ThreadSafe> WeightMap)
```

Выполняет присваивание Parameters.WeightMap из WeightMap. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 915–918

```
917 Записывает в Parameters.WeightMap значение WeightMap
```

<a id="sym-666557"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetRecalculateNormals

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 920 · function

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetRecalculateNormals(bool RecalcNormalsIn)
```

Выполняет присваивание Parameters.bRecalculateNormals из RecalcNormalsIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 920–923

```
922 Записывает в Parameters.bRecalculateNormals значение RecalcNormalsIn
```

<a id="sym-666558"></a>

## DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetVerticesToDisplace

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 925 · function

```
void DisplaceMeshToolLocals::FDisplaceMeshOpFactory::SetVerticesToDisplace(TSharedPtr<TArray<int>,ESPMode::ThreadSafe> VerticesToDisplace)
```

Выполняет присваивание Parameters.VerticesToDisplace из VerticesToDisplace. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 925–928

```
927 Записывает в Parameters.VerticesToDisplace значение VerticesToDisplace
```

<a id="sym-666559"></a>

## UDisplaceMeshToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 935 · function

```
USingleTargetWithSelectionTool * UDisplaceMeshToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 935–938

```
937 Возвращает NewObject<UDisplaceMeshTool>(SceneState.ToolManager)
```

<a id="sym-666560"></a>

## UDisplaceMeshToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 940 · function

```
const FToolTargetTypeRequirements & UDisplaceMeshToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 940–949

```
942 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UMeshDescriptionProvider::StaticClass(), UMeshDescriptionCommitter::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass() });
948 Возвращает TypeRequirements
```

<a id="sym-666561"></a>

## UDisplaceMeshCommonProperties::GetWeightMapsFunc

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 955 · function

```
TArray<FString> UDisplaceMeshCommonProperties::GetWeightMapsFunc()
```

AST · строки 955–958

```
957 Возвращает WeightMapsList
```

<a id="sym-666562"></a>

## UDisplaceMeshTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 960 · function

```
void UDisplaceMeshTool::Setup()
```

AST · строки 960–1149

```
962 Объявляет — using namespace DisplaceMeshToolLocals;
964 Вызывает UInteractiveTool::Setup()
967 Записывает в NoiseProperties значение NewObject<UDisplaceMeshPerlinNoiseProperties>()
968 Вызывает NoiseProperties->RestoreProperties(this)
969 Записывает в CommonProperties значение NewObject<UDisplaceMeshCommonProperties>()
970 Вызывает CommonProperties->RestoreProperties(this)
971 Записывает в DirectionalFilterProperties значение NewObject<UDisplaceMeshDirectionalFilterProperties>()
972 Вызывает DirectionalFilterProperties->RestoreProperties(this)
973 Записывает в TextureMapProperties значение NewObject<UDisplaceMeshTextureMapProperties>()
974 Вызывает TextureMapProperties->RestoreProperties(this)
975 Записывает в SineWaveProperties значение NewObject<UDisplaceMeshSineWaveProperties>()
976 Вызывает SineWaveProperties->RestoreProperties(this)
977 Записывает в SelectiveTessellationProperties значение NewObject<USelectiveTessellationProperties>()
978 Вызывает SelectiveTessellationProperties->RestoreProperties(this)
980 Если (TextureMapProperties->DisplacementMap != nullptr && TextureMapProperties->DisplacementMap->IsValidLowLevel() == false)
982   Записывает в TextureMapProperties->DisplacementMap значение nullptr
984 Если (TextureMapProperties->AdjustmentCurve == nullptr)
987   Записывает в TextureMapProperties->AdjustmentCurve значение ToolSetupUtil::GetContrastAdjustmentCurve(GetToolManager())
991 Объявляет — const FMeshDescription* MeshDescription = UE::ToolTarget::GetMeshDescription(Target);
992 Объявляет — TArray<FName> WeightMaps;
993 Вызывает UE::WeightMaps::FindVertexWeightMaps(MeshDescription, WeightMaps)
994 Вызывает CommonProperties->WeightMapsList.Add(TEXT("None"))
995 Перебор — for (FName Name : WeightMaps)
997   Вызывает CommonProperties->WeightMapsList.Add(Name.ToString())
999 Если (WeightMaps.Contains(CommonProperties->WeightMap) == false)
1001   Записывает в CommonProperties->WeightMap значение FName(CommonProperties->WeightMapsList[0])
1003 Вызывает UpdateActiveWeightMap()
1007 Объявляет — FActorSpawnParameters SpawnInfo;
1008 Записывает в PreviewMeshActor значение TargetWorld->SpawnActor<AInternalToolFrameworkActor>(FVector::ZeroVector, FRotator::ZeroRotator, SpawnInfo)
1010 Записывает в DynamicMeshComponent значение NewObject<UDynamicMeshComponent>(PreviewMeshActor)
1011 Вызывает DynamicMeshComponent->SetupAttachment(PreviewMeshActor->GetRootComponent())
1012 Вызывает DynamicMeshComponent->RegisterComponent()
1013 Вызывает DynamicMeshComponent->SetWorldTransform((FTransform)UE::ToolTarget::GetLocalToWorldTransform(Target))
1014 Записывает в DynamicMeshComponent->bExplicitShowWireframe значение CommonProperties->bShowWireframe
1015 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(DynamicMeshComponent, Target)
1018 Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target);
1019 Цикл — for (int k = 0; k < MaterialSet.Materials.Num(); ++k)
1021   Вызывает DynamicMeshComponent->SetMaterial(k, MaterialSet.Materials[k])
1024 Вызывает DynamicMeshComponent->SetTangentsType(EDynamicMeshComponentTangentsMode::AutoCalculated)
1025 Вызывает DynamicMeshComponent->SetMesh(UE::ToolTarget::GetDynamicMeshCopy(Target))
1028 Объявляет — TArray<int> TrianglesSelectedInMesh;
1029 Если (HasGeometrySelection())
1031   Объявляет — const FGeometrySelection& InputSelection = GetGeometrySelection();
1032   Вызывает UE::Geometry::EnumerateSelectionTriangles(InputSelection, *DynamicMeshComponent->GetMesh(), [&](int32 TriangleID){ TrianglesSelectedInMesh.Add(TriangleID); })
1035 Иначе
1037   Перебор — for (int32 TriangleID : DynamicMeshComponent->GetMesh()->TriangleIndicesItr())
1039     Вызывает TrianglesSelectedInMesh.Add(TriangleID)
1042 Записывает в NumTrianglesInSelection значение TrianglesSelectedInMesh.Num()
1044 Вызывает OriginalMesh.Copy(*DynamicMeshComponent->GetMesh())
1045 Вызывает OriginalMeshSpatial.SetMesh(&OriginalMesh, true)
1047 Объявляет — DisplaceMeshParameters Parameters;
1048 Записывает в Parameters.DisplaceIntensity значение CommonProperties->DisplaceIntensity
1049 Записывает в Parameters.RandomSeed значение CommonProperties->RandomSeed
1050 Записывает в Parameters.DisplacementMap значение TextureMapProperties->DisplacementMap
1051 Записывает в Parameters.bRecalculateNormals значение TextureMapProperties->bRecalcNormals
1052 Записывает в Parameters.SineWaveFrequency значение SineWaveProperties->SineWaveFrequency
1053 Записывает в Parameters.SineWavePhaseShift значение SineWaveProperties->SineWavePhaseShift
1054 Записывает в Parameters.SineWaveDirection значение SineWaveProperties->SineWaveDirection.GetSafeNormal()
1055 Записывает в Parameters.bEnableFilter значение DirectionalFilterProperties->bEnableFilter
1056 Записывает в Parameters.FilterDirection значение DirectionalFilterProperties->FilterDirection.GetSafeNormal()
1057 Записывает в Parameters.FilterWidth значение DirectionalFilterProperties->FilterWidth
1058 Записывает в Parameters.PerlinLayerProperties значение NoiseProperties->PerlinLayerProperties
1059 Записывает в Parameters.WeightMap значение ActiveWeightMap
1060 Записывает в Parameters.WeightMapQueryFunc значение [this](const FVector3d& Position, const FIndexedWeightMap& WeightMap) { return WeightMapQuery(Position, WeightMap); }
1062 Записывает в Displacer значение MakeUnique<FDisplaceMeshOpFactory>(SubdividedMesh, Parameters, CommonProperties->DisplacementType)
1065 Вызывает UE::ToolTarget::HideSourceObject(Target)
1068 Вызывает SelectiveTessellationProperties->MaterialIDList.Reset()
1069 Цикл — for (int32 Idx = 0; Idx < MaterialSet.Materials.Num(); ++Idx)
1071   Объявляет — UMaterialInterface* Mat = MaterialSet.Materials[Idx];
1072   Объявляет — FString MatName = (Mat != nullptr) ? Mat->GetName() : "(none)";
1073   Объявляет — FString UseName = FString::Printf(TEXT("[%d] %s"), Idx, *MatName);
1074   Вызывает SelectiveTessellationProperties->MaterialIDList.Add(UseName)
1077 Если (SelectiveTessellationProperties->MaterialIDList.IsEmpty())
1079   Записывает в SelectiveTessellationProperties->ActiveMaterial значение NAME_None
1081 Иначе
1081   Если (SelectiveTessellationProperties->MaterialIDList.Contains(SelectiveTessellationProperties->ActiveMaterial.ToString()) == false)
1083     Записывает в SelectiveTessellationProperties->ActiveMaterial значение NAME_None
1087 Вызывает ToolPropertyObjects.Add(this)
1089 Вызывает AddToolPropertySource(CommonProperties)
1090 Вызывает SetToolPropertySourceEnabled(CommonProperties, true)
1092 Вызывает AddToolPropertySource(DirectionalFilterProperties)
1093 Вызывает SetToolPropertySourceEnabled(DirectionalFilterProperties, true)
1095 Вызывает AddToolPropertySource(TextureMapProperties)
1096 Вызывает SetToolPropertySourceEnabled(TextureMapProperties, CommonProperties->DisplacementType == EDisplaceMeshToolDisplaceType::DisplacementMap)
1098 Вызывает AddToolPropertySource(SineWaveProperties)
1099 Вызывает SetToolPropertySourceEnabled(SineWaveProperties, CommonProperties->DisplacementType == EDisplaceMeshToolDisplaceType::SineWave)
1101 Вызывает AddToolPropertySource(SelectiveTessellationProperties)
1102 Вызывает SetToolPropertySourceEnabled(SelectiveTessellationProperties, CommonProperties->SubdivisionType == EDisplaceMeshToolSubdivisionType::Flat)
1104 Вызывает AddToolPropertySource(NoiseProperties)
1105 Вызывает SetToolPropertySourceEnabled(NoiseProperties, CommonProperties->DisplacementType == EDisplaceMeshToolDisplaceType::PerlinNoise)
1108 Вызывает CommonProperties->WatchProperty(CommonProperties->DisplacementType, [this](EDisplaceMeshToolDisplaceType NewType) { SetToolPropertySourceEnabled(NoiseProperties, (NewType == EDisplaceMeshToolDisplaceType::PerlinNoise)); SetToolPropertySourceEnabled(SineWaveProperties, (NewType == EDisplaceMeshToolDisplaceType::SineWave)); SetToolPropertySourceEnabled(TextureMapProperties, (NewType == EDisplaceMeshToolDisplaceType::DisplacementMap)); } )
1116 Вызывает CommonProperties->WatchProperty(CommonProperties->SubdivisionType, [this](EDisplaceMeshToolSubdivisionType NewType) { SetToolPropertySourceEnabled(SelectiveTessellationProperties, (NewType == EDisplaceMeshToolSubdivisionType::Flat)); } )
1123 Вызывает ValidateSubdivisions()
1125 Объявляет — FSubdivideParameters SubParameters;
1126 Записывает в SubParameters.SubdivisionsCount значение CommonProperties->Subdivisions
1127 Записывает в SubParameters.WeightMap значение ActiveWeightMap
1128 Записывает в SubParameters.SelectionType значение SelectiveTessellationProperties->SelectionType
1129 Записывает в SubParameters.SelectedTriangles значение MoveTemp(TrianglesSelectedInMesh)
1131 Если (SelectiveTessellationProperties->ActiveMaterial.IsNone() == false)
1133   Объявляет — int32 Index = SelectiveTessellationProperties->MaterialIDList.Find(SelectiveTessellationProperties->ActiveMaterial.ToString());
1134   Записывает в SubParameters.ActiveMaterialID значение Index
1137 Записывает в Subdivider значение MakeUnique<FSubdivideMeshOpFactory>(OriginalMesh, SubParameters, CommonProperties->SubdivisionType)
1139 Записывает в MeshStatistics значение NewObject<UMeshStatisticsProperties>(this)
1140 Вызывает MeshStatistics->Update(OriginalMesh)
1141 Вызывает AddToolPropertySource(MeshStatistics)
1143 Вызывает StartComputation()
1145 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Displace"))
1146 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartDisplaceMesh", "Subdivide and Displace the input mesh using different noise functions and maps"), EToolMessageLevel::UserNotification)
```

<a id="sym-666563"></a>

## UDisplaceMeshTool::Setup::__anon1fdb40050d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 1033 · function

```
UDisplaceMeshTool::Setup::__anon1fdb40050d02(int32 TriangleID)
```

Лямбда AST · строки 1033–1033

```
1033 Захват лямбды — [&]
1033 Вызывает TrianglesSelectedInMesh.Add(TriangleID)
```

<a id="sym-666564"></a>

## UDisplaceMeshTool::Setup::__anon1fdb40050e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 1060 · function

```
UDisplaceMeshTool::Setup::__anon1fdb40050e02(const FVector3d& Position, const FIndexedWeightMap& WeightMap)
```

Лямбда AST · строки 1060–1060

```
1060 Захват лямбды — [this]
1060 Возвращает WeightMapQuery(Position, WeightMap)
```

<a id="sym-666565"></a>

## UDisplaceMeshTool::Setup::__anon1fdb40050f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 1110 · function

```
UDisplaceMeshTool::Setup::__anon1fdb40050f02(EDisplaceMeshToolDisplaceType NewType)
```

Лямбда AST · строки 1110–1114

```
1109 Захват лямбды — [this]
1111 Вызывает SetToolPropertySourceEnabled(NoiseProperties, (NewType == EDisplaceMeshToolDisplaceType::PerlinNoise))
1112 Вызывает SetToolPropertySourceEnabled(SineWaveProperties, (NewType == EDisplaceMeshToolDisplaceType::SineWave))
1113 Вызывает SetToolPropertySourceEnabled(TextureMapProperties, (NewType == EDisplaceMeshToolDisplaceType::DisplacementMap))
```

<a id="sym-666566"></a>

## UDisplaceMeshTool::Setup::__anon1fdb40051002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 1118 · function

```
UDisplaceMeshTool::Setup::__anon1fdb40051002(EDisplaceMeshToolSubdivisionType NewType)
```

Лямбда AST · строки 1118–1120

```
1117 Захват лямбды — [this]
1119 Вызывает SetToolPropertySourceEnabled(SelectiveTessellationProperties, (NewType == EDisplaceMeshToolSubdivisionType::Flat))
```

<a id="sym-666567"></a>

## UDisplaceMeshTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 1151 · function

```
void UDisplaceMeshTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 1151–1210

```
1154 Вызывает DisconnectActiveContrastCurveTarget()
1156 Вызывает CommonProperties->SaveProperties(this)
1157 Вызывает NoiseProperties->SaveProperties(this)
1158 Вызывает DirectionalFilterProperties->SaveProperties(this)
1159 Вызывает SineWaveProperties->SaveProperties(this)
1160 Вызывает TextureMapProperties->SaveProperties(this)
1161 Вызывает SelectiveTessellationProperties->SaveProperties(this)
1164 Если (DynamicMeshComponent != nullptr)
1166   Вызывает UE::ToolTarget::ShowSourceObject(Target)
1168   Если (ShutdownType == EToolShutdownType::Accept)
1171     Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("DisplaceMeshToolTransactionName", "Displace Mesh"))
1175     Если (CommonProperties->DisplacementType == EDisplaceMeshToolDisplaceType::DisplacementMap && TextureMapProperties->bRecalcNormals == false)
1177       Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(UE::ToolTarget::GetTargetComponent(Target));
1178       Если (StaticMeshComponent)
1180         Если (UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh())
1182           Вызывает StaticMesh->Modify()
1185           Объявляет — UE::MeshDescription::FStaticMeshBuildSettingChange SettingsChange;
1186           Записывает в SettingsChange.AutoGeneratedNormals значение UE::MeshDescription::EBuildSettingBoolChange::Disable
1187           Вызывает UE::MeshDescription::ConfigureBuildSettings(StaticMesh, 0, SettingsChange)
1192     Вызывает DynamicMeshComponent->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { UE::ToolTarget::CommitDynamicMeshUpdate(Target, ReadMesh, CommonProperties->Subdivisions > 0); })
1196     Вызывает GetToolManager()->EndUndoTransaction()
1199   Вызывает DynamicMeshComponent->UnregisterComponent()
1200   Вызывает DynamicMeshComponent->DestroyComponent()
1201   Записывает в DynamicMeshComponent значение nullptr
1204 Если (PreviewMeshActor != nullptr)
1206   Вызывает PreviewMeshActor->Destroy()
1207   Записывает в PreviewMeshActor значение nullptr
```

<a id="sym-666568"></a>

## UDisplaceMeshTool::OnShutdown::__anon1fdb40051102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 1193 · function

```
UDisplaceMeshTool::OnShutdown::__anon1fdb40051102(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 1193–1195

```
1192 Захват лямбды — [&]
1194 Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, ReadMesh, CommonProperties->Subdivisions > 0)
```

<a id="sym-666569"></a>

## UDisplaceMeshTool::ValidateSubdivisions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 1213 · function

```
void UDisplaceMeshTool::ValidateSubdivisions()
```

AST · строки 1213–1246

```
1215 Если (CommonProperties->bDisableSizeWarning)
1217   Вызывает GetToolManager()->DisplayMessage(FText::GetEmpty(), EToolMessageLevel::UserWarning)
1218   Завершает вызов без значения
1221 Объявляет — bool bIsInitialized = (Subdivider != nullptr);
1223 Объявляет — constexpr int MaxTriangles = 3000000;
1224 Объявляет — double NumTriangles = NumTrianglesInSelection;
1225 Объявляет — int MaxSubdivisions = (int)(FMath::Sqrt(MaxTriangles/NumTriangles) - 1);
1226 Если (CommonProperties->Subdivisions > MaxSubdivisions)
1228   Если (bIsInitialized)
1230     Объявляет — FText WarningText = FText::Format(LOCTEXT("SubdivisionsTooHigh", "Desired number of Subdivisions ({0}) exceeds maximum number ({1}) for a mesh of this number of triangles."), FText::AsNumber(CommonProperties->Subdivisions), FText::AsNumber(MaxSubdivisions));
1233     Вызывает GetToolManager()->DisplayMessage(WarningText, EToolMessageLevel::UserWarning)
1235   Записывает в CommonProperties->Subdivisions значение MaxSubdivisions
1237 Иначе
1239   Объявляет — FText ClearWarningText;
1240   Вызывает GetToolManager()->DisplayMessage(ClearWarningText, EToolMessageLevel::UserWarning)
1242 Если (CommonProperties->Subdivisions < 0)
1244   Записывает в CommonProperties->Subdivisions значение 0
```

<a id="sym-666570"></a>

## UDisplaceMeshTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 1250 · function

```
void UDisplaceMeshTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 1250–1400

```
1252 Объявляет — using namespace DisplaceMeshToolLocals;
1254 Если (AreAllTargetsValid() == false)
1256   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("InvalidTargets", "Target mesh is no longer valid"), EToolMessageLevel::UserWarning)
1257   Завершает вызов без значения
1260 Если (PropertySet && Property)
1262   Объявляет — FDisplaceMeshOpFactory* DisplacerDownCast = static_cast<FDisplaceMeshOpFactory*>(Displacer.Get());
1263   Объявляет — FSubdivideMeshOpFactory* SubdividerDownCast = static_cast<FSubdivideMeshOpFactory*>(Subdivider.Get());
1265   Объявляет — const FString PropertySetName = PropertySet->GetFName().GetPlainNameString();
1266   Объявляет — const FName PropName = Property->GetFName();
1268   Записывает в bNeedsDisplaced значение true
1270   Если (PropName == GET_MEMBER_NAME_CHECKED(UDisplaceMeshCommonProperties, SubdivisionType))
1272     Если (CommonProperties->SubdivisionType != SubdividerDownCast->GetSubdivisionType())
1274       Вызывает SubdividerDownCast->SetSubdivisionType(CommonProperties->SubdivisionType)
1275       Записывает в bNeedsSubdivided значение true
1277     Иначе
1279       Завершает вызов без значения
1282   Иначе
1282     Если (PropName == GET_MEMBER_NAME_CHECKED(UDisplaceMeshCommonProperties, Subdivisions))
1284       Вызывает ValidateSubdivisions()
1285       Если (CommonProperties->Subdivisions != SubdividerDownCast->GetSubdivisionsCount())
1287         Вызывает SubdividerDownCast->SetSubdivisionsCount(CommonProperties->Subdivisions)
1288         Записывает в bNeedsSubdivided значение true
1290       Иначе
1292         Завершает вызов без значения
1295     Иначе
1295       Если (PropName == GET_MEMBER_NAME_CHECKED(UDisplaceMeshCommonProperties, RandomSeed))
1297         Вызывает DisplacerDownCast->SetRandomSeed(CommonProperties->RandomSeed)
1299       Иначе
1299         Если (PropName == GET_MEMBER_NAME_CHECKED(UDisplaceMeshCommonProperties, DisplacementType))
1301           Вызывает DisplacerDownCast->SetDisplacementType(CommonProperties->DisplacementType)
1303         Иначе
1303           Если (PropName == GET_MEMBER_NAME_CHECKED(UDisplaceMeshCommonProperties, DisplaceIntensity))
1305             Вызывает DisplacerDownCast->SetIntensity(CommonProperties->DisplaceIntensity)
1307           Иначе
1307             Если (PropName == GET_MEMBER_NAME_CHECKED(UDisplaceMeshCommonProperties, bShowWireframe))
1309               Записывает в DynamicMeshComponent->bExplicitShowWireframe значение CommonProperties->bShowWireframe
1311             Иначе
1311               Если (PropName == GET_MEMBER_NAME_CHECKED(UDisplaceMeshSineWaveProperties, SineWaveFrequency))
1313                 Вызывает DisplacerDownCast->SetFrequency(SineWaveProperties->SineWaveFrequency)
1315               Иначе
1315                 Если (PropName == GET_MEMBER_NAME_CHECKED(UDisplaceMeshSineWaveProperties, SineWavePhaseShift))
1317                   Вызывает DisplacerDownCast->SetPhaseShift(SineWaveProperties->SineWavePhaseShift)
1319                 Иначе
1319                   Если (PropName == GET_MEMBER_NAME_CHECKED(UDisplaceMeshTextureMapProperties, DisplacementMap))
1321                     Если (TextureMapProperties->DisplacementMap != nullptr && TextureMapProperties->DisplacementMap->VirtualTextureStreaming)
1324                       Вызывает GetToolManager()->DisplayMessage( LOCTEXT("DisplaceToolVirtualTextureMessage", "Virtual Texture must be disabled on the selected Texture2D to use it as a Displacement Map in this Tool"), EToolMessageLevel::UserWarning)
1328                     Иначе
1330                       Вызывает GetToolManager()->DisplayMessage(FText::GetEmpty(), EToolMessageLevel::UserWarning)
1333                     Вызывает DisplacerDownCast->SetDisplacementMap(TextureMapProperties->DisplacementMap, static_cast<int32>(TextureMapProperties->Channel))
1335                   Иначе
1335                     Если (PropName == GET_MEMBER_NAME_CHECKED(UDisplaceMeshTextureMapProperties, Channel))
1337                       Вызывает DisplacerDownCast->SetDisplacementMap(TextureMapProperties->DisplacementMap, static_cast<int32>(TextureMapProperties->Channel))
1339                     Иначе
1339                       Если (PropName == GET_MEMBER_NAME_CHECKED(UDisplaceMeshTextureMapProperties, DisplacementMapBaseValue))
1341                         Вызывает DisplacerDownCast->SetDisplacementMapBaseValue(TextureMapProperties->DisplacementMapBaseValue)
1343                       Иначе
1343                         Если (PropName == GET_MEMBER_NAME_CHECKED(UDisplaceMeshTextureMapProperties, bRecalcNormals))
1345                           Вызывает DisplacerDownCast->SetRecalculateNormals(TextureMapProperties->bRecalcNormals)
1348                         Иначе
1348                           Если (PropName == GET_MEMBER_NAME_CHECKED(UDisplaceMeshTextureMapProperties, bApplyAdjustmentCurve) || PropName == GET_MEMBER_NAME_CHECKED(UDisplaceMeshTextureMapProperties, AdjustmentCurve))
1351                             Вызывает DisplacerDownCast->SetAdjustmentCurve(TextureMapProperties->bApplyAdjustmentCurve ? TextureMapProperties->AdjustmentCurve : nullptr)
1353                           Иначе
1353                             Если (PropName == GET_MEMBER_NAME_CHECKED(UDisplaceMeshCommonProperties, WeightMap) || PropName == GET_MEMBER_NAME_CHECKED(UDisplaceMeshCommonProperties, bInvertWeightMap))
1356                               Вызывает UpdateActiveWeightMap()
1357                               Вызывает SubdividerDownCast->SetWeightMap(ActiveWeightMap)
1358                               Вызывает DisplacerDownCast->SetWeightMap(ActiveWeightMap)
1359                               Записывает в bNeedsSubdivided значение true
1361                             Иначе
1361                               Если (PropName == GET_MEMBER_NAME_CHECKED(UDisplaceMeshDirectionalFilterProperties, bEnableFilter))
1363                                 Вызывает DisplacerDownCast->SetEnableDirectionalFilter(DirectionalFilterProperties->bEnableFilter)
1365                               Иначе
1365                                 Если (PropName == GET_MEMBER_NAME_CHECKED(UDisplaceMeshDirectionalFilterProperties, FilterWidth))
1367                                   Вызывает DisplacerDownCast->SetFilterFalloffWidth(DirectionalFilterProperties->FilterWidth)
1369                                 Иначе
1369                                   Если (PropertySet == NoiseProperties)
1371                                     Вызывает DisplacerDownCast->SetPerlinNoiseLayerProperties(NoiseProperties->PerlinLayerProperties)
1376                                   Иначе
1376                                     Если (PropName == "X" || PropName == "Y" || PropName == "Z" || PropName == GET_MEMBER_NAME_CHECKED(UDisplaceMeshDirectionalFilterProperties, FilterDirection) || PropName == GET_MEMBER_NAME_CHECKED(UDisplaceMeshSineWaveProperties, SineWaveDirection) || PropName == GET_MEMBER_NAME_CHECKED(UDisplaceMeshTextureMapProperties, UVScale) || PropName == GET_MEMBER_NAME_CHECKED(UDisplaceMeshTextureMapProperties, UVOffset))
1382                                       Вызывает DisplacerDownCast->SetFilterDirection(DirectionalFilterProperties->FilterDirection)
1383                                       Вызывает DisplacerDownCast->SetSineWaveDirection(SineWaveProperties->SineWaveDirection)
1384                                       Вызывает DisplacerDownCast->SetDisplacementMapUVAdjustment(FVector2f(TextureMapProperties->UVScale), FVector2f(TextureMapProperties->UVOffset))
1386                                     Иначе
1386                                       Если (PropName == GET_MEMBER_NAME_CHECKED(USelectiveTessellationProperties, SelectionType))
1388                                         Вызывает SubdividerDownCast->SetSelectionType(SelectiveTessellationProperties->SelectionType)
1389                                         Записывает в bNeedsSubdivided значение true
1391                                       Иначе
1391                                         Если (PropName == GET_MEMBER_NAME_CHECKED(USelectiveTessellationProperties, ActiveMaterial))
1393                                           Объявляет — int32 Index = SelectiveTessellationProperties->MaterialIDList.Find(SelectiveTessellationProperties->ActiveMaterial.ToString());
1394                                           Вызывает SubdividerDownCast->SetActiveMaterialID(Index)
1395                                           Записывает в bNeedsSubdivided значение true
1398   Вызывает StartComputation()
```

<a id="sym-666571"></a>

## UDisplaceMeshTool::UpdateActiveContrastCurveTarget

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 1404 · function

```
void UDisplaceMeshTool::UpdateActiveContrastCurveTarget()
```

AST · строки 1404–1439

```
1406 Объявляет — using namespace DisplaceMeshToolLocals;
1410 Если (TextureMapProperties->AdjustmentCurve == nullptr)
1412   Объявляет — using namespace DisplaceMeshToolLocals;
1413   Записывает в TextureMapProperties->AdjustmentCurve значение ToolSetupUtil::GetContrastAdjustmentCurve(GetToolManager())
1414   Записывает в bNeedsDisplaced значение true
1417 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1419   Если (TextureMapProperties->AdjustmentCurve != ActiveContrastCurveTarget)
1421     Вызывает DisconnectActiveContrastCurveTarget()
1423     Если (TextureMapProperties->AdjustmentCurve != nullptr)
1425       Записывает в ActiveContrastCurveTarget значение TextureMapProperties->AdjustmentCurve
1426       Записывает в ActiveContrastCurveListenerHandle значение ActiveContrastCurveTarget->OnUpdateCurve.AddWeakLambda(this, [this](UCurveBase* Curve, EPropertyChangeType::Type ChangeType) { if (TextureMapProperties->bApplyAdjustmentCurve) { FDisplaceMeshOpFactory* DisplacerDownCast = static_cast<FDisplaceMeshOpFactory*>(Displacer.Get()); DisplacerDownCast->SetAdjustmentCurve(TextureMapProperties->AdjustmentCurve); bNeedsDisplaced = true; StartComputation(); } })
```

<a id="sym-666572"></a>

## UDisplaceMeshTool::UpdateActiveContrastCurveTarget::__anon1fdb40051202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 1427 · function

```
UDisplaceMeshTool::UpdateActiveContrastCurveTarget::__anon1fdb40051202(UCurveBase* Curve, EPropertyChangeType::Type ChangeType)
```

Лямбда AST · строки 1427–1435

```
1427 Захват лямбды — [this]
1428 Если (TextureMapProperties->bApplyAdjustmentCurve)
1430   Объявляет — FDisplaceMeshOpFactory* DisplacerDownCast = static_cast<FDisplaceMeshOpFactory*>(Displacer.Get());
1431   Вызывает DisplacerDownCast->SetAdjustmentCurve(TextureMapProperties->AdjustmentCurve)
1432   Записывает в bNeedsDisplaced значение true
1433   Вызывает StartComputation()
```

<a id="sym-666573"></a>

## UDisplaceMeshTool::DisconnectActiveContrastCurveTarget

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 1441 · function

```
void UDisplaceMeshTool::DisconnectActiveContrastCurveTarget()
```

AST · строки 1441–1456

```
1443 Объявляет — using namespace DisplaceMeshToolLocals;
1445 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1446   Если (ActiveContrastCurveTarget != nullptr)
1448     Вызывает ActiveContrastCurveTarget->OnUpdateCurve.Remove(ActiveContrastCurveListenerHandle)
1449     Записывает в ActiveContrastCurveListenerHandle значение FDelegateHandle()
1450     Записывает в ActiveContrastCurveTarget значение nullptr
1452     Объявляет — FDisplaceMeshOpFactory* DisplacerDownCast = static_cast<FDisplaceMeshOpFactory*>(Displacer.Get());
1453     Вызывает DisplacerDownCast->SetAdjustmentCurve(nullptr)
```

<a id="sym-666574"></a>

## UDisplaceMeshTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 1459 · function

```
void UDisplaceMeshTool::OnTick(float DeltaTime)
```

AST · строки 1459–1464

```
1461 Вызывает UpdateActiveContrastCurveTarget()
1463 Вызывает AdvanceComputation()
```

<a id="sym-666575"></a>

## UDisplaceMeshTool::StartComputation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 1466 · function

```
void UDisplaceMeshTool::StartComputation()
```

AST · строки 1466–1486

```
1468 Если ( bNeedsSubdivided )
1470   Если (SubdivideTask)
1472     Вызывает SubdivideTask->CancelAndDelete()
1474   Записывает в SubdividedMesh значение nullptr
1475   Записывает в SubdivideTask значение new FAsyncTaskExecuterWithAbort<TModelingOpTask<FDynamicMeshOperator>>(Subdivider->MakeNewOperator())
1476   Вызывает SubdivideTask->StartBackgroundTask()
1477   Записывает в bNeedsSubdivided значение false
1479 Если (bNeedsDisplaced && DisplaceTask)
1481   Вызывает DisplaceTask->CancelAndDelete()
1482   Записывает в DisplaceTask значение nullptr
1484 Записывает в ComputationStartTime значение FPlatformTime::Seconds()
1485 Вызывает AdvanceComputation()
```

<a id="sym-666576"></a>

## UDisplaceMeshTool::AdvanceComputation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 1488 · function

```
void UDisplaceMeshTool::AdvanceComputation()
```

AST · строки 1488–1534

```
1490 Объявляет — using namespace DisplaceMeshToolLocals;
1492 Объявляет — const float ElapsedTime = (float)(FPlatformTime::Seconds() - ComputationStartTime);
1493 Если (ElapsedTime > 0.75f && DisplaceTask && !DisplaceTask->IsDone())
1495   Вызывает DynamicMeshComponent->SetOverrideRenderMaterial(ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()))
1498 Если (SubdivideTask && SubdivideTask->IsDone())
1500   Объявляет — TUniquePtr<FDynamicMeshOperator> SubOp = SubdivideTask->GetTask().ExtractOperator();
1501   Объявляет — FSubdivideMeshOp* SubOpDownCast = static_cast<FSubdivideMeshOp*>(SubOp.Get());
1503   Записывает в SubdividedMesh значение TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe>(SubOp->ExtractResult().Release())
1504   Записывает в VerticesToDisplace значение TSharedPtr<TArray<int>, ESPMode::ThreadSafe>(SubOpDownCast->ExtractVerticesToDisplace().Release())
1506   Вызывает MeshStatistics->Update(*SubdividedMesh)
1508   Операция — delete SubdivideTask
1509   Записывает в SubdivideTask значение nullptr
1511 Если (SubdividedMesh && bNeedsDisplaced)
1514   Объявляет — FDisplaceMeshOpFactory* DisplacerDownCast = static_cast<FDisplaceMeshOpFactory*>(Displacer.Get());
1515   Вызывает DisplacerDownCast->SetAdjustmentCurve(TextureMapProperties->bApplyAdjustmentCurve ? TextureMapProperties->AdjustmentCurve : nullptr)
1516   Вызывает DisplacerDownCast->SetVerticesToDisplace(VerticesToDisplace)
1518   Записывает в DisplaceTask значение new FAsyncTaskExecuterWithAbort<TModelingOpTask<FDynamicMeshOperator>>(Displacer->MakeNewOperator())
1519   Вызывает DisplaceTask->StartBackgroundTask()
1520   Записывает в bNeedsDisplaced значение false
1522 Если (DisplaceTask && DisplaceTask->IsDone())
1524   Объявляет — TUniquePtr<FDynamicMesh3> DisplacedMesh = DisplaceTask->GetTask().ExtractOperator()->ExtractResult();
1525   Вызывает MeshStatistics->Update(*SubdividedMesh)
1527   Операция — delete DisplaceTask
1528   Записывает в DisplaceTask значение nullptr
1529   Вызывает DynamicMeshComponent->ClearOverrideRenderMaterial()
1530   Вызывает DynamicMeshComponent->GetMesh()->Copy(*DisplacedMesh)
1531   Вызывает DynamicMeshComponent->NotifyMeshUpdated()
1532   Вызывает GetToolManager()->PostInvalidation()
```

<a id="sym-666577"></a>

## UDisplaceMeshTool::UpdateActiveWeightMap

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 1538 · function

```
void UDisplaceMeshTool::UpdateActiveWeightMap()
```

AST · строки 1538–1565

```
1540 Если (CommonProperties->WeightMap == FName(TEXT("None")))
1542   Записывает в ActiveWeightMap значение nullptr
1544 Иначе
1546   Объявляет — TSharedPtr<FIndexedWeightMap, ESPMode::ThreadSafe> NewWeightMap = MakeShared<FIndexedWeightMap, ESPMode::ThreadSafe>();
1547   Объявляет — const FMeshDescription* MeshDescription = UE::ToolTarget::GetMeshDescription(Target);
1548   Объявляет — bool bFound = UE::WeightMaps::GetVertexWeightMap(MeshDescription, CommonProperties->WeightMap, *NewWeightMap, 1.0f);
1549   Если (CommonProperties->bInvertWeightMap)
1551     Вызывает NewWeightMap->InvertWeightMap()
1555   Если (bFound)
1557     Записывает в ActiveWeightMap значение NewWeightMap
1559   Иначе
1561     Записывает в CommonProperties->WeightMap значение FName(CommonProperties->WeightMapsList[0])
1562     Записывает в ActiveWeightMap значение nullptr
```

<a id="sym-666578"></a>

## UDisplaceMeshTool::WeightMapQuery

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DisplaceMeshTool.cpp, строка 1568 · function

```
float UDisplaceMeshTool::WeightMapQuery(const FVector3d & Position,const FIndexedWeightMap & WeightMap) const
```

AST · строки 1568–1579

```
1570 Объявляет — double NearDistSqr;
1571 Объявляет — int32 NearTID = OriginalMeshSpatial.FindNearestTriangle(Position, NearDistSqr);
1572 Если (NearTID < 0)
1574   Возвращает 1.0f
1576 Объявляет — FDistPoint3Triangle3d Distance = TMeshQueries<FDynamicMesh3>::TriangleDistance(OriginalMesh, NearTID, Position);
1577 Объявляет — FIndex3i Tri = OriginalMesh.GetTriangle(NearTID);
1578 Возвращает WeightMap.GetInterpValue(Tri, Distance.TriangleBaryCoords)
```

<a id="sym-666579"></a>

## UDrawAndRevolveToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawAndRevolveTool.cpp, строка 31 · function

```
bool UDrawAndRevolveToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–34

```
33 Возвращает true
```

<a id="sym-666580"></a>

## UDrawAndRevolveToolBuilder::BuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawAndRevolveTool.cpp, строка 36 · function

```
UInteractiveTool * UDrawAndRevolveToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 36–43

```
38 Объявляет — UDrawAndRevolveTool* NewTool = NewObject<UDrawAndRevolveTool>(SceneState.ToolManager);
39 Вызывает NewTool->SetWorld(SceneState.World)
40 Объявляет — FQuaterniond DefaultOrientation = (FQuaterniond)FRotator(90, 0, 0);
41 Вызывает NewTool->SetInitialDrawFrame(ToolSetupUtil::GetDefaultWorldReferenceFrame(SceneState.ToolManager, DefaultOrientation))
42 Возвращает NewTool
```

<a id="sym-666581"></a>

## URevolveOperatorFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawAndRevolveTool.cpp, строка 48 · function

```
TUniquePtr<FDynamicMeshOperator> URevolveOperatorFactory::MakeNewOperator()
```

AST · строки 48–79

```
50 Объявляет — TUniquePtr<FCurveSweepOp> CurveSweepOp = MakeUnique<FCurveSweepOp>();
53 Вызывает CurveSweepOp->ProfileCurve.Reserve(RevolveTool->ControlPointsMechanic->GetNumPoints() + 2)
54 Вызывает RevolveTool->ControlPointsMechanic->ExtractPointPositions(CurveSweepOp->ProfileCurve)
55 Записывает в CurveSweepOp->bProfileCurveIsClosed значение RevolveTool->ControlPointsMechanic->GetIsLoop()
58 Если (!CurveSweepOp->bProfileCurveIsClosed && RevolveTool->Settings->bClosePathToAxis)
61   Объявляет — FVector3d FirstPoint = CurveSweepOp->ProfileCurve[0];
62   Объявляет — FVector3d LastPoint = CurveSweepOp->ProfileCurve.Last();
63   Объявляет — double DistanceAlongAxis = RevolveTool->RevolutionAxisDirection.Dot(LastPoint - RevolveTool->RevolutionAxisOrigin);
64   Объявляет — FVector3d ProjectedPoint = RevolveTool->RevolutionAxisOrigin + (RevolveTool->RevolutionAxisDirection * DistanceAlongAxis);
66   Вызывает CurveSweepOp->ProfileCurve.Add(ProjectedPoint)
68   Записывает в DistanceAlongAxis значение RevolveTool->RevolutionAxisDirection.Dot(FirstPoint - RevolveTool->RevolutionAxisOrigin)
69   Записывает в ProjectedPoint значение RevolveTool->RevolutionAxisOrigin + (RevolveTool->RevolutionAxisDirection * DistanceAlongAxis)
71   Вызывает CurveSweepOp->ProfileCurve.Add(ProjectedPoint)
72   Записывает в CurveSweepOp->bProfileCurveIsClosed значение true
75 Вызывает RevolveTool->Settings->ApplyToCurveSweepOp(*RevolveTool->MaterialProperties, RevolveTool->RevolutionAxisOrigin, RevolveTool->RevolutionAxisDirection, *CurveSweepOp)
78 Возвращает CurveSweepOp
```

<a id="sym-666582"></a>

## UDrawAndRevolveTool::RegisterActions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawAndRevolveTool.cpp, строка 84 · function

```
void UDrawAndRevolveTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

AST · строки 84–98

```
86 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 1, TEXT("DeletePointBackspaceKey"), LOCTEXT("DeletePointUIName", "Delete Point"), LOCTEXT("DeletePointTooltip", "Delete currently selected point(s)"), EModifierKey::None, EKeys::BackSpace, [this]() { OnPointDeletionKeyPress(); })
92 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 2, TEXT("DeletePointDeleteKey"), LOCTEXT("DeletePointUIName", "Delete Point"), LOCTEXT("DeletePointTooltip", "Delete currently selected point(s)"), EModifierKey::None, EKeys::Delete, [this]() { OnPointDeletionKeyPress(); })
```

<a id="sym-666583"></a>

## UDrawAndRevolveTool::RegisterActions::__anonf338c6d70102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawAndRevolveTool.cpp, строка 91 · function

```
UDrawAndRevolveTool::RegisterActions::__anonf338c6d70102()
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — [this]
91 Вызывает OnPointDeletionKeyPress()
```

<a id="sym-666584"></a>

## UDrawAndRevolveTool::RegisterActions::__anonf338c6d70202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawAndRevolveTool.cpp, строка 97 · function

```
UDrawAndRevolveTool::RegisterActions::__anonf338c6d70202()
```

Лямбда AST · строки 97–97

```
97 Захват лямбды — [this]
97 Вызывает OnPointDeletionKeyPress()
```

<a id="sym-666585"></a>

## UDrawAndRevolveTool::OnPointDeletionKeyPress

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawAndRevolveTool.cpp, строка 100 · function

```
void UDrawAndRevolveTool::OnPointDeletionKeyPress()
```

AST · строки 100–106

```
102 Если (ControlPointsMechanic)
104   Вызывает ControlPointsMechanic->DeleteSelectedPoints()
```

<a id="sym-666586"></a>

## UDrawAndRevolveTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawAndRevolveTool.cpp, строка 108 · function

```
bool UDrawAndRevolveTool::CanAccept() const
```

AST · строки 108–111

```
110 Возвращает Preview != nullptr && Preview->HaveValidNonEmptyResult()
```

<a id="sym-666587"></a>

## UDrawAndRevolveTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawAndRevolveTool.cpp, строка 113 · function

```
void UDrawAndRevolveTool::Setup()
```

AST · строки 113–207

```
115 Вызывает UInteractiveTool::Setup()
117 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Revolve PolyPath"))
118 Вызывает GetToolManager()->DisplayMessage(InitializationModeMessage, EToolMessageLevel::UserNotification)
120 Записывает в OutputTypeProperties значение NewObject<UCreateMeshObjectTypeProperties>(this)
121 Вызывает OutputTypeProperties->RestoreProperties(this)
122 Вызывает OutputTypeProperties->InitializeDefault()
123 Вызывает OutputTypeProperties->WatchProperty(OutputTypeProperties->OutputType, [this](FString) { OutputTypeProperties->UpdatePropertyVisibility(); })
124 Вызывает AddToolPropertySource(OutputTypeProperties)
126 Записывает в Settings значение NewObject<URevolveToolProperties>(this, TEXT("Revolve Tool Settings"))
127 Вызывает Settings->RestoreProperties(this)
128 Записывает в Settings->bAllowedToEditDrawPlane значение true
129 Вызывает AddToolPropertySource(Settings)
131 Записывает в Settings->DrawPlaneOrigin значение InitialDrawFrame.Origin
132 Записывает в Settings->DrawPlaneOrientation значение (FRotator)InitialDrawFrame.Rotation
134 Записывает в MaterialProperties значение NewObject<UNewMeshMaterialProperties>(this)
135 Вызывает AddToolPropertySource(MaterialProperties)
136 Вызывает MaterialProperties->RestoreProperties(this)
138 Записывает в ControlPointsMechanic значение NewObject<UCurveControlPointsMechanic>(this)
139 Вызывает ControlPointsMechanic->Setup(this)
140 Вызывает ControlPointsMechanic->SetWorld(TargetWorld)
141 Вызывает ControlPointsMechanic->OnPointsChanged.AddLambda([this]() { if (Preview) { Preview->InvalidateResult(); } bool bAllowedToEditDrawPlane = (ControlPointsMechanic->GetNumPoints() == 0); if (Settings->bAllowedToEditDrawPlane != bAllowedToEditDrawPlane) { Settings->bAllowedToEditDrawPlane = bAllowedToEditDrawPlane; NotifyOfPropertyChangeByTool(Settings); } })
154 Вызывает ControlPointsMechanic->OnModeChanged.AddLambda([this]() { if (ControlPointsMechanic->IsInInteractiveIntialization()) { // We're back to initializing so hide the preview if (Preview) { Preview->Cancel(); Preview = nullptr; } GetToolManager()->DisplayMessage(InitializationModeMessage, EToolMessageLevel::UserNotification); } else { StartPreview(); GetToolManager()->DisplayMessage(EditModeMessage, EToolMessageLevel::UserNotification); } })
171 Вызывает ControlPointsMechanic->SetSnappingEnabled(Settings->bEnableSnapping)
173 Вызывает UpdateRevolutionAxis()
177 Объявляет — FFrame3d ProfileDrawPlane(Settings->DrawPlaneOrigin, Settings->DrawPlaneOrientation.Quaternion());
178 Записывает в PlaneMechanic значение NewObject<UConstructionPlaneMechanic>(this)
179 Вызывает PlaneMechanic->Setup(this)
180 Вызывает PlaneMechanic->Initialize(TargetWorld, ProfileDrawPlane)
181 Вызывает PlaneMechanic->UpdateClickPriority(ControlPointsMechanic->ClickBehavior->GetPriority().MakeHigher())
182 Записывает в PlaneMechanic->CanUpdatePlaneFunc значение [this]() { return ControlPointsMechanic->GetNumPoints() == 0; }
186 Вызывает PlaneMechanic->OnPlaneChanged.AddLambda([this]() { Settings->DrawPlaneOrigin = (FVector)PlaneMechanic->Plane.Origin; Settings->DrawPlaneOrientation = ((FQuat)PlaneMechanic->Plane.Rotation).Rotator(); NotifyOfPropertyChangeByTool(Settings); if (ControlPointsMechanic) { ControlPointsMechanic->SetPlane(PlaneMechanic->Plane); } UpdateRevolutionAxis(); })
197 Вызывает ControlPointsMechanic->SetPlane(PlaneMechanic->Plane)
198 Вызывает ControlPointsMechanic->SetInteractiveInitialization(true)
199 Вызывает ControlPointsMechanic->SetAutoRevertToInteractiveInitialization(true)
206 Вызывает ControlPointsMechanic->SetMinPointsToLeaveInteractiveInitialization(3, 2)
```

<a id="sym-666588"></a>

## UDrawAndRevolveTool::Setup::__anonf338c6d70302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawAndRevolveTool.cpp, строка 123 · function

```
UDrawAndRevolveTool::Setup::__anonf338c6d70302(FString)
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — [this]
123 Вызывает OutputTypeProperties->UpdatePropertyVisibility()
```

<a id="sym-666589"></a>

## UDrawAndRevolveTool::Setup::__anonf338c6d70402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawAndRevolveTool.cpp, строка 141 · function

```
UDrawAndRevolveTool::Setup::__anonf338c6d70402()
```

Лямбда AST · строки 141–152

```
141 Захват лямбды — [this]
142 Если (Preview)
144   Вызывает Preview->InvalidateResult()
146 Объявляет — bool bAllowedToEditDrawPlane = (ControlPointsMechanic->GetNumPoints() == 0);
147 Если (Settings->bAllowedToEditDrawPlane != bAllowedToEditDrawPlane)
149   Записывает в Settings->bAllowedToEditDrawPlane значение bAllowedToEditDrawPlane
150   Вызывает NotifyOfPropertyChangeByTool(Settings)
```

<a id="sym-666590"></a>

## UDrawAndRevolveTool::Setup::__anonf338c6d70502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawAndRevolveTool.cpp, строка 154 · function

```
UDrawAndRevolveTool::Setup::__anonf338c6d70502()
```

Лямбда AST · строки 154–170

```
154 Захват лямбды — [this]
155 Если (ControlPointsMechanic->IsInInteractiveIntialization())
158   Если (Preview)
160     Вызывает Preview->Cancel()
161     Записывает в Preview значение nullptr
163   Вызывает GetToolManager()->DisplayMessage(InitializationModeMessage, EToolMessageLevel::UserNotification)
165 Иначе
167   Вызывает StartPreview()
168   Вызывает GetToolManager()->DisplayMessage(EditModeMessage, EToolMessageLevel::UserNotification)
```

<a id="sym-666591"></a>

## UDrawAndRevolveTool::Setup::__anonf338c6d70602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawAndRevolveTool.cpp, строка 183 · function

```
UDrawAndRevolveTool::Setup::__anonf338c6d70602()
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — [this]
184 Возвращает ControlPointsMechanic->GetNumPoints() == 0
```

<a id="sym-666592"></a>

## UDrawAndRevolveTool::Setup::__anonf338c6d70702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawAndRevolveTool.cpp, строка 186 · function

```
UDrawAndRevolveTool::Setup::__anonf338c6d70702()
```

Лямбда AST · строки 186–195

```
186 Захват лямбды — [this]
187 Записывает в Settings->DrawPlaneOrigin значение (FVector)PlaneMechanic->Plane.Origin
188 Записывает в Settings->DrawPlaneOrientation значение ((FQuat)PlaneMechanic->Plane.Rotation).Rotator()
189 Вызывает NotifyOfPropertyChangeByTool(Settings)
190 Если (ControlPointsMechanic)
192   Вызывает ControlPointsMechanic->SetPlane(PlaneMechanic->Plane)
194 Вызывает UpdateRevolutionAxis()
```

<a id="sym-666593"></a>

## UDrawAndRevolveTool::UpdateRevolutionAxis

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawAndRevolveTool.cpp, строка 210 · function

```
void UDrawAndRevolveTool::UpdateRevolutionAxis()
```

AST · строки 210–218

```
212 Записывает в RevolutionAxisOrigin значение (FVector3d)Settings->DrawPlaneOrigin
213 Записывает в RevolutionAxisDirection значение (FVector3d)Settings->DrawPlaneOrientation.RotateVector(FVector(1,0,0))
215 Объявляет — const int32 AXIS_SNAP_TARGET_ID = 1;
216 Вызывает ControlPointsMechanic->RemoveSnapLine(AXIS_SNAP_TARGET_ID)
217 Вызывает ControlPointsMechanic->AddSnapLine(AXIS_SNAP_TARGET_ID, FLine3d(RevolutionAxisOrigin, RevolutionAxisDirection))
```

<a id="sym-666594"></a>

## UDrawAndRevolveTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawAndRevolveTool.cpp, строка 220 · function

```
void UDrawAndRevolveTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 220–241

```
222 Вызывает OutputTypeProperties->SaveProperties(this)
223 Вызывает Settings->SaveProperties(this)
224 Вызывает MaterialProperties->SaveProperties(this)
226 Вызывает PlaneMechanic->Shutdown()
227 Вызывает ControlPointsMechanic->Shutdown()
229 Если (Preview)
231   Если (ShutdownType == EToolShutdownType::Accept)
233     Вызывает Preview->PreviewMesh->CalculateTangents()
234     Вызывает GenerateAsset(Preview->Shutdown())
236   Иначе
238     Вызывает Preview->Cancel()
```

<a id="sym-666595"></a>

## UDrawAndRevolveTool::GenerateAsset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawAndRevolveTool.cpp, строка 243 · function

```
void UDrawAndRevolveTool::GenerateAsset(const FDynamicMeshOpResult & OpResult)
```

AST · строки 243–266

```
245 Если (OpResult.Mesh->TriangleCount() <= 0)
247   Завершает вызов без значения
250 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("RevolveToolTransactionName", "Path Revolve Tool"))
252 Объявляет — FCreateMeshObjectParams NewMeshObjectParams;
253 Записывает в NewMeshObjectParams.TargetWorld значение TargetWorld
254 Записывает в NewMeshObjectParams.Transform значение (FTransform)OpResult.Transform
255 Записывает в NewMeshObjectParams.BaseName значение TEXT("Revolve")
256 Вызывает NewMeshObjectParams.Materials.Add(MaterialProperties->Material.Get())
257 Вызывает NewMeshObjectParams.SetMesh(OpResult.Mesh.Get())
258 Вызывает OutputTypeProperties->ConfigureCreateMeshObjectParams(NewMeshObjectParams)
259 Объявляет — FCreateMeshObjectResult Result = UE::Modeling::CreateMeshObject(GetToolManager(), MoveTemp(NewMeshObjectParams));
260 Если (Result.IsOK() && Result.NewActor != nullptr)
262   Вызывает ToolSelectionUtil::SetNewActorSelection(GetToolManager(), Result.NewActor)
265 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-666596"></a>

## UDrawAndRevolveTool::StartPreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawAndRevolveTool.cpp, строка 268 · function

```
void UDrawAndRevolveTool::StartPreview()
```

AST · строки 268–294

```
270 Объявляет — URevolveOperatorFactory* RevolveOpCreator = NewObject<URevolveOperatorFactory>();
271 Записывает в RevolveOpCreator->RevolveTool значение this
275 Записывает в Preview значение NewObject<UMeshOpPreviewWithBackgroundCompute>(RevolveOpCreator, "RevolveToolPreview")
277 Вызывает Preview->Setup(TargetWorld, RevolveOpCreator)
278 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(Preview->PreviewMesh, nullptr)
279 Вызывает Preview->PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
281 Вызывает Preview->ConfigureMaterials(MaterialProperties->Material.Get(), ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()))
283 Вызывает Preview->PreviewMesh->EnableWireframe(MaterialProperties->bShowWireframe)
285 Вызывает Preview->OnMeshUpdated.AddLambda( [this](const UMeshOpPreviewWithBackgroundCompute* UpdatedPreview) { UpdateAcceptWarnings(UpdatedPreview->HaveEmptyResult() ? EAcceptWarning::EmptyForbidden : EAcceptWarning::NoWarning); } )
292 Вызывает Preview->SetVisibility(true)
293 Вызывает Preview->InvalidateResult()
```

<a id="sym-666597"></a>

## UDrawAndRevolveTool::StartPreview::__anonf338c6d70802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawAndRevolveTool.cpp, строка 287 · function

```
UDrawAndRevolveTool::StartPreview::__anonf338c6d70802(const UMeshOpPreviewWithBackgroundCompute* UpdatedPreview)
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — [this]
288 Вызывает UpdateAcceptWarnings(UpdatedPreview->HaveEmptyResult() ? EAcceptWarning::EmptyForbidden : EAcceptWarning::NoWarning)
```

<a id="sym-666598"></a>

## UDrawAndRevolveTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawAndRevolveTool.cpp, строка 296 · function

```
void UDrawAndRevolveTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 296–316

```
298 Объявляет — FFrame3d ProfileDrawPlane(Settings->DrawPlaneOrigin, Settings->DrawPlaneOrientation.Quaternion());
299 Вызывает ControlPointsMechanic->SetPlane(ProfileDrawPlane)
300 Вызывает PlaneMechanic->SetPlaneWithoutBroadcast(ProfileDrawPlane)
301 Вызывает UpdateRevolutionAxis()
303 Вызывает ControlPointsMechanic->SetSnappingEnabled(Settings->bEnableSnapping)
305 Если (Preview)
307   Если (Property && (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UNewMeshMaterialProperties, Material)))
309     Вызывает Preview->ConfigureMaterials(MaterialProperties->Material.Get(), ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()))
313   Вызывает Preview->PreviewMesh->EnableWireframe(MaterialProperties->bShowWireframe)
314   Вызывает Preview->InvalidateResult()
```

<a id="sym-666599"></a>

## UDrawAndRevolveTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawAndRevolveTool.cpp, строка 319 · function

```
void UDrawAndRevolveTool::OnTick(float DeltaTime)
```

AST · строки 319–330

```
321 Если (PlaneMechanic != nullptr)
323   Вызывает PlaneMechanic->Tick(DeltaTime)
326 Если (Preview)
328   Вызывает Preview->Tick(DeltaTime)
```

<a id="sym-666600"></a>

## UDrawAndRevolveTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawAndRevolveTool.cpp, строка 333 · function

```
void UDrawAndRevolveTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 333–360

```
335 Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
337 Если (PlaneMechanic != nullptr)
339   Вызывает PlaneMechanic->Render(RenderAPI)
342   Объявляет — float PdiScale = CameraState.GetPDIScalingFactor();
343   Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
345   Объявляет — FColor AxisColor(240, 16, 240);
346   Объявляет — double AxisThickness = 1.0 * PdiScale;
347   Объявляет — double AxisHalfLength = ToolSceneQueriesUtil::CalculateDimensionFromVisualAngleD(CameraState, RevolutionAxisOrigin, 90);
349   Объявляет — FVector3d StartPoint = RevolutionAxisOrigin - (RevolutionAxisDirection * (AxisHalfLength * PdiScale));
350   Объявляет — FVector3d EndPoint = RevolutionAxisOrigin + (RevolutionAxisDirection * (AxisHalfLength * PdiScale));
352   Вызывает PDI->DrawLine((FVector)StartPoint, (FVector)EndPoint, AxisColor, SDPG_Foreground, AxisThickness, 0.0f, true)
356 Если (ControlPointsMechanic != nullptr)
358   Вызывает ControlPointsMechanic->Render(RenderAPI)
```

<a id="sym-666601"></a>

## UDrawAndRevolveTool::CanGenerateAsset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawAndRevolveTool.cpp, строка 362 · function

```
bool UDrawAndRevolveTool::CanGenerateAsset() const
```

AST · строки 362–369

```
364 Если (Preview)
366   Возвращает 0 < Preview->PreviewMesh->GetPreviewDynamicMesh()->TriangleCount()
368 Возвращает false
```

<a id="sym-666602"></a>

## UDrawPolygonToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 56 · function

```
bool UDrawPolygonToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–59

```
58 Возвращает true
```

<a id="sym-666603"></a>

## UDrawPolygonToolBuilder::BuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 61 · function

```
UInteractiveTool * UDrawPolygonToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 61–67

```
63 Объявляет — UDrawPolygonTool* NewTool = NewObject<UDrawPolygonTool>(SceneState.ToolManager);
64 Вызывает NewTool->SetWorld(SceneState.World)
65 Вызывает NewTool->SetInitialDrawFrame(ToolSetupUtil::GetDefaultWorldReferenceFrame(SceneState.ToolManager))
66 Возвращает NewTool
```

<a id="sym-666604"></a>

## UDrawPolygonToolStandardProperties::UDrawPolygonToolStandardProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 72 · function

```
UDrawPolygonToolStandardProperties::UDrawPolygonToolStandardProperties()
```

AST · строки 72–74

```
73 Пустое тело функции.
```

<a id="sym-666605"></a>

## UDrawPolygonTool::UDrawPolygonTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 79 · function

```
UDrawPolygonTool::UDrawPolygonTool()
```

AST · строки 79–83

```
81 Записывает в bInInteractiveExtrude значение false
82 Вызывает UInteractiveTool::SetToolDisplayName(LOCTEXT("ToolName", "Polygon Extrude"))
```

<a id="sym-666606"></a>

## UDrawPolygonTool::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 85 · function

```
void UDrawPolygonTool::SetWorld(UWorld * World)
```

Выполняет присваивание this->TargetWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–88

```
87 Записывает в this->TargetWorld значение World
```

<a id="sym-666607"></a>

## UDrawPolygonTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 90 · function

```
void UDrawPolygonTool::Setup()
```

AST · строки 90–163

```
92 Вызывает UInteractiveTool::Setup()
95 Объявляет — UMultiClickSequenceInputBehavior* MouseBehavior = NewObject<UMultiClickSequenceInputBehavior>();
96 Вызывает MouseBehavior->Initialize(this)
97 Вызывает MouseBehavior->Modifiers.RegisterModifier(IgnoreSnappingModifier, FInputDeviceState::IsShiftKeyDown)
98 Вызывает AddInputBehavior(MouseBehavior)
100 Записывает в OutputTypeProperties значение NewObject<UCreateMeshObjectTypeProperties>(this)
101 Вызывает OutputTypeProperties->RestoreProperties(this)
102 Вызывает OutputTypeProperties->InitializeDefault()
103 Вызывает OutputTypeProperties->WatchProperty(OutputTypeProperties->OutputType, [this](FString) { OutputTypeProperties->UpdatePropertyVisibility(); })
105 Записывает в PolygonProperties значение NewObject<UDrawPolygonToolStandardProperties>(this)
106 Вызывает PolygonProperties->RestoreProperties(this)
107 Вызывает PolygonProperties->WatchProperty(PolygonProperties->bShowGridGizmo, [this](bool bNewValue) { PlaneMechanic->PlaneTransformGizmo->SetVisibility(bNewValue); })
110 Записывает в PlaneMechanic значение NewObject<UConstructionPlaneMechanic>(this)
111 Вызывает PlaneMechanic->Setup(this)
112 Записывает в PlaneMechanic->CanUpdatePlaneFunc значение [this]() { return AllowDrawPlaneUpdates(); }
113 Вызывает PlaneMechanic->OnPlaneChanged.AddLambda([this]() { SnapEngine.Plane = PlaneMechanic->Plane; })
114 Вызывает PlaneMechanic->Initialize(TargetWorld, InitialDrawFrame)
116 Записывает в DragAlignmentMechanic значение NewObject<UDragAlignmentMechanic>(this)
117 Вызывает DragAlignmentMechanic->Setup(this)
118 Вызывает DragAlignmentMechanic->AddToGizmo(PlaneMechanic->PlaneTransformGizmo)
121 Записывает в MaterialProperties значение NewObject<UNewMeshMaterialProperties>(this)
122 Вызывает MaterialProperties->RestoreProperties(this)
123 Записывает в MaterialProperties->bShowExtendedOptions значение true
126 Записывает в PreviewMesh значение NewObject<UPreviewMesh>(this)
127 Вызывает PreviewMesh->CreateInWorld(this->TargetWorld, FTransform::Identity)
128 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(PreviewMesh, nullptr)
129 Вызывает PreviewMesh->SetVisible(false)
131 Объявляет — UMaterialInterface* Material = nullptr;
132 Если ( MaterialProperties->Material.IsValid() )
134   Записывает в Material значение MaterialProperties->Material.Get()
136 Вызывает PreviewMesh->SetMaterial(Material)
138 Записывает в bPreviewUpdatePending значение false
141 Записывает в SnapEngine.SnapMetricTolerance значение ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD()
142 Записывает в SnapEngine.SnapMetricFunc значение [this](const FVector3d& Position1, const FVector3d& Position2) { return ToolSceneQueriesUtil::CalculateNormalizedViewVisualAngleD(this->CameraState, Position1, Position2); }
145 Записывает в SnapEngine.Plane значение PlaneMechanic->Plane
147 Записывает в SnapProperties значение NewObject<UDrawPolygonToolSnapProperties>(this)
148 Вызывает SnapProperties->RestoreProperties(this)
150 Объявляет — const FToolContextSnappingConfiguration SnappingSettings = GetToolManager()->GetContextQueriesAPI()->GetCurrentSnappingSettings();
151 Записывает в SnapProperties->bSnapToWorldGrid значение SnappingSettings.IsPositionGridSnappingActive()
154 Если (OutputTypeProperties->ShouldShowPropertySet())
156   Вызывает AddToolPropertySource(OutputTypeProperties)
158 Вызывает AddToolPropertySource(PolygonProperties)
159 Вызывает AddToolPropertySource(SnapProperties)
160 Вызывает AddToolPropertySource(MaterialProperties)
162 Вызывает ShowStartupMessage()
```

<a id="sym-666608"></a>

## UDrawPolygonTool::Setup::__anon773c7fc90102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 103 · function

```
UDrawPolygonTool::Setup::__anon773c7fc90102(FString)
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — [this]
103 Вызывает OutputTypeProperties->UpdatePropertyVisibility()
```

<a id="sym-666609"></a>

## UDrawPolygonTool::Setup::__anon773c7fc90202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 108 · function

```
UDrawPolygonTool::Setup::__anon773c7fc90202(bool bNewValue)
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — [this]
108 Вызывает PlaneMechanic->PlaneTransformGizmo->SetVisibility(bNewValue)
```

<a id="sym-666610"></a>

## UDrawPolygonTool::Setup::__anon773c7fc90302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 112 · function

```
UDrawPolygonTool::Setup::__anon773c7fc90302()
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — [this]
112 Возвращает AllowDrawPlaneUpdates()
```

<a id="sym-666611"></a>

## UDrawPolygonTool::Setup::__anon773c7fc90402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 113 · function

```
UDrawPolygonTool::Setup::__anon773c7fc90402()
```

Лямбда AST · строки 113–113

```
113 Захват лямбды — [this]
113 Записывает в SnapEngine.Plane значение PlaneMechanic->Plane
```

<a id="sym-666612"></a>

## UDrawPolygonTool::Setup::__anon773c7fc90502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 142 · function

```
UDrawPolygonTool::Setup::__anon773c7fc90502(const FVector3d& Position1, const FVector3d& Position2)
```

Лямбда AST · строки 142–144

```
142 Захват лямбды — [this]
143 Возвращает ToolSceneQueriesUtil::CalculateNormalizedViewVisualAngleD(this->CameraState, Position1, Position2)
```

<a id="sym-666613"></a>

## UDrawPolygonTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 166 · function

```
void UDrawPolygonTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 166–188

```
168 Если (bHasSavedExtrudeHeight)
170   Записывает в PolygonProperties->ExtrudeHeight значение SavedExtrudeHeight
171   Записывает в bHasSavedExtrudeHeight значение false
174 Вызывает PreviewMesh->Disconnect()
175 Записывает в PreviewMesh значение nullptr
177 Вызывает DragAlignmentMechanic->Shutdown()
179 Вызывает PlaneMechanic->Shutdown()
180 Записывает в PlaneMechanic значение nullptr
182 Вызывает GetToolManager()->GetPairedGizmoManager()->DestroyAllGizmosByOwner(this)
184 Вызывает OutputTypeProperties->SaveProperties(this)
185 Вызывает PolygonProperties->SaveProperties(this)
186 Вызывает SnapProperties->SaveProperties(this)
187 Вызывает MaterialProperties->SaveProperties(this)
```

<a id="sym-666614"></a>

## UDrawPolygonTool::RegisterActions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 190 · function

```
void UDrawPolygonTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

AST · строки 190–201

```
195 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 2, TEXT("ToggleGizmoVisibility"), LOCTEXT("ToggleGizmoVisibilityUIName", "Toggle Gizmo"), LOCTEXT("ToggleGizmoVisibilityTooltip", "Toggle visibility of the transformation gizmo"), EModifierKey::None, EKeys::Invalid, [this]() { PolygonProperties->bShowGridGizmo = !PolygonProperties->bShowGridGizmo; })
```

<a id="sym-666615"></a>

## UDrawPolygonTool::RegisterActions::__anon773c7fc90602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 200 · function

```
UDrawPolygonTool::RegisterActions::__anon773c7fc90602()
```

Лямбда AST · строки 200–200

```
200 Захват лямбды — [this]
200 Записывает в PolygonProperties->bShowGridGizmo значение !PolygonProperties->bShowGridGizmo
```

<a id="sym-666616"></a>

## UDrawPolygonTool::ApplyUndoPoints

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 205 · function

```
void UDrawPolygonTool::ApplyUndoPoints(const TArray<FVector3d> & ClickPointsIn,const TArray<FVector3d> & PolygonVerticesIn)
```

AST · строки 205–232

```
207 Если (bInInteractiveExtrude || PolygonVertices.Num() == 0)
209   Завершает вызов без значения
212 Записывает в bHaveSelfIntersection значение false
214 Если (bInFixedPolygonMode == false)
216   Записывает в PolygonVertices значение PolygonVerticesIn
217   Если ( PolygonVertices.Num() == 0 )
219     Записывает в bAbortActivePolygonDraw значение true
220     Операция — CurrentCurveTimestamp++
223 Иначе
225   Записывает в FixedPolygonClickPoints значение ClickPointsIn
226   Если ( FixedPolygonClickPoints.Num() == 0 )
228     Записывает в bAbortActivePolygonDraw значение true
229     Операция — CurrentCurveTimestamp++
```

<a id="sym-666617"></a>

## UDrawPolygonTool::IsInputSelectionValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 234 · function

```
bool UDrawPolygonTool::IsInputSelectionValidOnOutput()
```

AST · строки 234–237

```
236 Возвращает bRestoreInputSelection
```

<a id="sym-666618"></a>

## UDrawPolygonTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 240 · function

```
void UDrawPolygonTool::OnTick(float DeltaTime)
```

AST · строки 240–252

```
242 Если (SnapProperties)
244   Объявляет — const FToolContextSnappingConfiguration SnappingSettings = GetToolManager()->GetContextQueriesAPI()->GetCurrentSnappingSettings();
245   Объявляет — const bool bSnappingEnabledInViewport = SnappingSettings.IsPositionGridSnappingActive();
246   Если (SnapProperties->bSnapToWorldGrid != bSnappingEnabledInViewport)
248     Записывает в SnapProperties->bSnapToWorldGrid значение bSnappingEnabledInViewport
249     Вызывает NotifyOfPropertyChangeByTool(SnapProperties)
```

<a id="sym-666619"></a>

## DrawEdgeTicks

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 256 · function

```
void DrawEdgeTicks(FPrimitiveDrawInterface * PDI,const FSegment3d & Segment,float Height,const FVector3d & PlaneNormal,const FLinearColor & Color,uint8 DepthPriorityGroup,float LineThickness,bool bIsScreenSpace)
```

AST · строки 256–271

```
261 Объявляет — FVector3d Center = Segment.Center;
262 Объявляет — FVector3d X = Segment.Direction;
263 Объявляет — FVector3d Y = X.Cross(PlaneNormal);
264 Вызывает UE::Geometry::Normalize(Y)
265 Объявляет — FVector3d A = Center - Height * 0.25*X - Height * Y;
266 Объявляет — FVector3d B = Center + Height * 0.25*X + Height * Y;
267 Вызывает PDI->DrawLine((FVector)A, (FVector)B, Color, DepthPriorityGroup, LineThickness, 0.0f, bIsScreenSpace)
268 Обновляет A операцией += с Height * 0.5*X
269 Обновляет B операцией += с Height * 0.5*X
270 Вызывает PDI->DrawLine((FVector)A, (FVector)B, Color, DepthPriorityGroup, LineThickness, 0.0f, bIsScreenSpace)
```

<a id="sym-666620"></a>

## UDrawPolygonTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 273 · function

```
void UDrawPolygonTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 273–462

```
275 Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
277 Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
279 Объявляет — FViewCameraState RenderCameraState = RenderAPI->GetCameraState();
280 Объявляет — float PDIScale = RenderCameraState.GetPDIScalingFactor();
282 Если (bPreviewUpdatePending)
284   Вызывает UpdateLivePreview()
285   Записывает в bPreviewUpdatePending значение false
288 Объявляет — double CurViewSizeFactor = ToolSceneQueriesUtil::CalculateDimensionFromVisualAngleD(RenderCameraState, PreviewVertex, 1.0);
290 Объявляет — FColor PreviewColor = FColor::Green;
291 Объявляет — FColor OpenPolygonColor = FColor::Orange;
292 Объявляет — FColor ClosedPolygonColor = FColor::Yellow;
293 Объявляет — FColor ErrorColor = FColor::Magenta;
294 Объявляет — float HiddenLineThickness = 1.0f*PDIScale;
295 Объявляет — float LineThickness = 4.0f*PDIScale;
296 Объявляет — FColor SnapLineColor = FColor::Yellow;
297 Объявляет — FColor SnapHighlightColor = SnapLineColor;
298 Объявляет — float ElementSize = CurViewSizeFactor;
300 Объявляет — bool bIsClosed = bInInteractiveExtrude || (SnapEngine.HaveActiveSnap() && SnapEngine.GetActiveSnapTargetID() == StartPointSnapID);
306 Записывает в PlaneMechanic->bShowGrid значение !bInInteractiveExtrude
307 Вызывает PlaneMechanic->Render(RenderAPI)
312 Если ((bInFixedPolygonMode) && (FixedPolygonClickPoints.Num() > 0))
314   Объявляет — TArray<FVector3d> PreviewClickPoints = FixedPolygonClickPoints;
315   Если ( !bInInteractiveExtrude )
315     Вызывает PreviewClickPoints.Add(PreviewVertex)
316   Вызывает GenerateFixedPolygon(PreviewClickPoints, PolygonVertices, PolygonHolesVertices)
318 Обновляет bIsClosed операцией |= с bInFixedPolygonMode
320 Объявляет — int NumVerts = PolygonVertices.Num();
325 Если (SnapEngine.HaveActiveSnap())
327   Вызывает PDI->DrawPoint((FVector)SnapEngine.GetActiveSnapToPoint(), ClosedPolygonColor, 10.0f*PDIScale, SDPG_Foreground)
329   Вызывает PDI->DrawPoint((FVector)SnapEngine.GetActiveSnapFromPoint(), SnapHighlightColor, 15.0f*PDIScale, SDPG_Foreground)
330   Вызывает PDI->DrawLine((FVector)SnapEngine.GetActiveSnapToPoint(), (FVector)SnapEngine.GetActiveSnapFromPoint(), ClosedPolygonColor, SDPG_Foreground, 0.5f*PDIScale, 0.0f, true)
332   Если (SnapEngine.GetActiveSnapTargetID() == CurrentSceneSnapID)
334     Если (LastSnapGeometry.PointCount == 1)
335       Вызывает DrawCircle(PDI, (FVector)LastSnapGeometry.Points[0], RenderCameraState.Right(), RenderCameraState.Up(), SnapHighlightColor, ElementSize, 32, SDPG_Foreground, 1.0f*PDIScale, 0.0f, true)
338     Иначе
340       Вызывает PDI->DrawLine((FVector)LastSnapGeometry.Points[0], (FVector)LastSnapGeometry.Points[1], SnapHighlightColor, SDPG_Foreground, 1.0f*PDIScale, 0.0f, true)
344   Иначе
344     Если (SnapEngine.GetActiveSnapTargetID() == CurrentGridSnapID)
346       Вызывает DrawCircle(PDI, (FVector)LastGridSnapPoint, RenderCameraState.Right(), RenderCameraState.Up(), SnapHighlightColor, ElementSize, 4, SDPG_Foreground, 1.0f*PDIScale, 0.0f, true)
350   Если (SnapEngine.HaveActiveSnapLine())
354     Объявляет — FLine3d DrawSnapLine = SnapEngine.GetActiveSnapLine();
355     Объявляет — FVector3d P0(DrawSnapLine.PointAt(-99999.0)), P1(DrawSnapLine.PointAt(99999.0));
356     Если (RenderCameraState.bIsOrthographic == false)
358       Объявляет — UE::Geometry::FPlane3d CameraPlane((FVector3d)RenderCameraState.Forward(), (FVector3d)RenderCameraState.Position + 1.0*(FVector3d)RenderCameraState.Forward());
359       Вызывает CameraPlane.ClipSegment(P0, P1)
361     Вызывает PDI->DrawLine((FVector)P0, (FVector)P1, SnapLineColor, SDPG_Foreground, 0.5 * PDIScale, 0.0f, true)
363     Если (SnapEngine.HaveActiveSnapDistance())
365       Объявляет — int iSegment = SnapEngine.GetActiveSnapDistanceID();
366       Объявляет — TArray<FVector3d>& HistoryPoints = (bInFixedPolygonMode) ? FixedPolygonClickPoints : PolygonVertices;
367       Объявляет — FVector3d UseNormal = PlaneMechanic->Plane.Rotation.AxisZ();
368       Вызывает DrawEdgeTicks(PDI, FSegment3d(HistoryPoints[iSegment], HistoryPoints[iSegment+1]), 0.75f*ElementSize, UseNormal, SnapHighlightColor, SDPG_Foreground, 1.0f*PDIScale, true)
370       Вызывает DrawEdgeTicks(PDI, FSegment3d(HistoryPoints[HistoryPoints.Num()-1], PreviewVertex), 0.75f*ElementSize, UseNormal, SnapHighlightColor, SDPG_Foreground, 1.0f*PDIScale, true)
373       Вызывает PDI->DrawLine((FVector)HistoryPoints[iSegment], (FVector)HistoryPoints[iSegment + 1], SnapHighlightColor, SDPG_Foreground, 2.0f*PDIScale, 1.0f, true)
382 Если (bHaveSurfaceHit)
384   Вызывает PDI->DrawPoint((FVector)SurfaceHitPoint, ClosedPolygonColor, 10*PDIScale, SDPG_Foreground)
385   Если (SnapProperties->SnapToSurfacesOffset != 0)
387     Вызывает PDI->DrawPoint((FVector)SurfaceOffsetPoint, OpenPolygonColor, 15*PDIScale, SDPG_Foreground)
388     Вызывает PDI->DrawLine((FVector)SurfaceOffsetPoint, (FVector)SurfaceHitPoint, ClosedPolygonColor, SDPG_Foreground, 0.5f*PDIScale, 0.0f, true)
391   Вызывает PDI->DrawLine((FVector)SurfaceOffsetPoint, (FVector)PreviewVertex, ClosedPolygonColor, SDPG_Foreground, 0.5f*PDIScale, 0.0f, true)
399 Если (PolygonVertices.Num() > 0)
401   Объявляет — FColor UseColor = bIsClosed ? ClosedPolygonColor : bHaveSelfIntersection ? ErrorColor : OpenPolygonColor;
403   Объявляет — FColor LastSegmentColor = bIsClosed ? ClosedPolygonColor : bHaveSelfIntersection ? ErrorColor : PreviewColor;
405   Объявляет — FVector3d UseLastVertex = bIsClosed ? PolygonVertices[0] : PreviewVertex;
407   Объявляет — auto DrawVertices = [&PDI, &UseColor](const TArray<FVector3d>& Vertices, ESceneDepthPriorityGroup Group, float Thickness) { for (int lasti = Vertices.Num() - 1, i = 0, NumVertices = Vertices.Num(); i < NumVertices; lasti = i++) { PDI->DrawLine((FVector)Vertices[lasti], (FVector)Vertices[i], UseColor, Group, Thickness, 0.0f, true); } };
418   Цикл — for (int i = 0; i < NumVerts - 1; ++i)
420     Вызывает PDI->DrawLine((FVector)PolygonVertices[i], (FVector)PolygonVertices[i + 1], UseColor, SDPG_Foreground, HiddenLineThickness, 0.0f, true)
423   Вызывает PDI->DrawLine((FVector)PolygonVertices[NumVerts - 1], (FVector)UseLastVertex, LastSegmentColor, SDPG_Foreground, HiddenLineThickness, 0.0f, true)
425   Цикл — for (int HoleIdx = 0; HoleIdx < PolygonHolesVertices.Num(); HoleIdx++)
427     Вызывает DrawVertices(PolygonHolesVertices[HoleIdx], SDPG_Foreground, HiddenLineThickness)
432   Цикл — for (int i = 0; i < NumVerts - 1; ++i)
434     Вызывает PDI->DrawLine((FVector)PolygonVertices[i], (FVector)PolygonVertices[i + 1], UseColor, SDPG_World, LineThickness, 0.0f, true)
437   Вызывает PDI->DrawLine((FVector)PolygonVertices[NumVerts - 1], (FVector)UseLastVertex, LastSegmentColor, SDPG_World, LineThickness, 0.0f, true)
439   Цикл — for (int HoleIdx = 0; HoleIdx < PolygonHolesVertices.Num(); HoleIdx++)
441     Вызывает DrawVertices(PolygonHolesVertices[HoleIdx], SDPG_World, LineThickness)
445   Если (bHaveSelfIntersection && !bInInteractiveExtrude)
447     Вызывает PDI->DrawPoint((FVector)SelfIntersectionPoint, SnapHighlightColor, 12*PDIScale, SDPG_Foreground)
452 Если (!bInInteractiveExtrude)
454   Вызывает PDI->DrawPoint((FVector)PreviewVertex, PreviewColor, 10 * PDIScale, SDPG_Foreground)
458 Если (bInInteractiveExtrude)
460   Вызывает HeightMechanic->Render(RenderAPI)
```

<a id="sym-666621"></a>

## UDrawPolygonTool::Render::__anon773c7fc90702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 408 · function

```
UDrawPolygonTool::Render::__anon773c7fc90702(const TArray<FVector3d>& Vertices, ESceneDepthPriorityGroup Group, float Thickness)
```

Лямбда AST · строки 408–414

```
407 Захват лямбды — [&PDI, &UseColor]
409 Цикл — for (int lasti = Vertices.Num() - 1, i = 0, NumVertices = Vertices.Num(); i < NumVertices; lasti = i++)
412   Вызывает PDI->DrawLine((FVector)Vertices[lasti], (FVector)Vertices[i], UseColor, Group, Thickness, 0.0f, true)
```

<a id="sym-666622"></a>

## UDrawPolygonTool::ResetPolygon

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 465 · function

```
void UDrawPolygonTool::ResetPolygon()
```

AST · строки 465–474

```
467 Вызывает PolygonVertices.Reset()
468 Вызывает PolygonHolesVertices.Reset()
469 Вызывает SnapEngine.Reset()
470 Записывает в bHaveSurfaceHit значение false
471 Записывает в bInFixedPolygonMode значение false
472 Записывает в bHaveSelfIntersection значение false
473 Операция — CurrentCurveTimestamp++
```

<a id="sym-666623"></a>

## UDrawPolygonTool::UpdatePreviewVertex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 476 · function

```
void UDrawPolygonTool::UpdatePreviewVertex(const FVector3d & PreviewVertexIn)
```

AST · строки 476–520

```
478 Записывает в PreviewVertex значение PreviewVertexIn
481 Если (PolygonVertices.Num() > 0)
483   Объявляет — const FVector3d LastVertex = PolygonVertices[PolygonVertices.Num() - 1];
484   Если (bInFixedPolygonMode)
486     Объявляет — double FixedDistance = 0;
487     Если (FixedPolygonClickPoints.Num() > 0)
490       Объявляет — TArray<FVector3d> PreviewClickPoints = FixedPolygonClickPoints;
491       Вызывает PreviewClickPoints.Add(PreviewVertex)
492       Объявляет — FVector2d FirstReferencePt, BoxSize;
493       Объявляет — double YSign, AngleRad;
494       Вызывает GetPolygonParametersFromFixedPoints(PreviewClickPoints, FirstReferencePt, BoxSize, YSign, AngleRad)
495       Объявляет — double Width = BoxSize.X, Height = BoxSize.Y;
497       Если (PolygonProperties->PolygonDrawMode == EDrawPolygonDrawMode::Rectangle || PolygonProperties->PolygonDrawMode == EDrawPolygonDrawMode::RoundedRectangle)
499         Если (PreviewClickPoints.Num() == 2)
501           Записывает в FixedDistance значение Width
503         Иначе
505           Записывает в FixedDistance значение Height
508       Иначе
510         Записывает в FixedDistance значение Width
513     Записывает в PolygonProperties->Distance значение (float)FixedDistance
515   Иначе
517     Записывает в PolygonProperties->Distance значение Distance(LastVertex, PreviewVertex)
```

<a id="sym-666624"></a>

## UDrawPolygonTool::AppendVertex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 522 · function

```
void UDrawPolygonTool::AppendVertex(const FVector3d & Vertex)
```

Передаёт управление PolygonVertices.Add с аргументами Vertex. Сам вызов записан как отдельная инструкция.

AST · строки 522–525

```
524 Вызывает PolygonVertices.Add(Vertex)
```

<a id="sym-666625"></a>

## UDrawPolygonTool::FindDrawPlaneHitPoint

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 527 · function

```
bool UDrawPolygonTool::FindDrawPlaneHitPoint(const FInputDeviceRay & ClickPos,FVector3d & HitPosOut)
```

AST · строки 527–635

```
529 Записывает в bHaveSurfaceHit значение false
531 Объявляет — const FFrame3d& Frame = PlaneMechanic->Plane;
532 Объявляет — FVector3d HitPos;
533 Объявляет — FVector3d SceneSnapPos;
534 Объявляет — bool bHitPlane = Frame.RayPlaneIntersection((FVector3d)ClickPos.WorldRay.Origin, (FVector3d)ClickPos.WorldRay.Direction, 2, HitPos);
535 Если (!bHitPlane && (!SnapProperties->bEnableSnapping || bIgnoreSnappingToggle))
537   Возвращает false
541 Если (bIgnoreSnappingToggle || SnapProperties->bEnableSnapping == false)
544   Вызывает SnapEngine.Reset()
545   Если (bInFixedPolygonMode == false && PolygonVertices.Num() > 0)
547     Вызывает SnapEngine.AddPointTarget(PolygonVertices[0], StartPointSnapID, 1)
550 Иначе
554   Объявляет — FVector3d WorldGridSnapPos;
555   Если (bHitPlane && ToolSceneQueriesUtil::FindWorldGridSnapPoint(this, HitPos, WorldGridSnapPos))
557     Записывает в WorldGridSnapPos значение Frame.ToPlane(WorldGridSnapPos, 2)
558     Вызывает SnapEngine.AddPointTarget(WorldGridSnapPos, CurrentGridSnapID, FBasePositionSnapSolver3::FCustomMetric::Replace(999), SnapEngine.MinInternalPriority() - 5)
560     Записывает в LastGridSnapPoint значение WorldGridSnapPos
563   Если (SnapProperties->bSnapToVertices || SnapProperties->bSnapToEdges)
565     Объявляет — const FVector3d PointOnWorldRay = ClickPos.WorldRay.PointAt(1);
566     Если (ToolSceneQueriesUtil::FindSceneSnapPoint(this, bHitPlane ? HitPos : PointOnWorldRay, SceneSnapPos, SnapProperties->bSnapToVertices, SnapProperties->bSnapToEdges, 0, &LastSnapGeometry))
568       Вызывает SnapEngine.AddPointTarget(SceneSnapPos, CurrentSceneSnapID, SnapEngine.MinInternalPriority() - 10)
572   Объявляет — const TArray<FVector3d>& HistoryPoints = (bInFixedPolygonMode) ? FixedPolygonClickPoints : PolygonVertices;
573   Вызывает SnapEngine.UpdatePointHistory(HistoryPoints)
574   Если (SnapProperties->bSnapToAxes)
576     Вызывает SnapEngine.RegenerateTargetLines(true, true)
578   Записывает в SnapEngine.bEnableSnapToKnownLengths значение SnapProperties->bSnapToLengths
582 Если (bInFixedPolygonMode == false && PolygonVertices.Num() > 0)
584   Если (PolygonVertices.Num() < 3)
586     Вызывает SnapEngine.AddIgnoreTarget(StartPointSnapID)
588   Иначе
590     Вызывает SnapEngine.RemoveIgnoreTarget(StartPointSnapID)
594 Вызывает SnapEngine.UpdateSnappedPoint(bHitPlane ? HitPos : SceneSnapPos)
597 Вызывает SnapEngine.RemovePointTargetsByID(CurrentSceneSnapID)
598 Вызывает SnapEngine.RemovePointTargetsByID(CurrentGridSnapID)
601 Если (SnapEngine.HaveActiveSnap())
603   Записывает в HitPosOut значение SnapEngine.GetActiveSnapToPoint()
604   Возвращает true
608 Если (SnapProperties->bEnableSnapping && SnapProperties->bSnapToSurfaces && !bIgnoreSnappingToggle)
610   Объявляет — FHitResult Result;
611   Объявляет — bool bWorldHit = ToolSceneQueriesUtil::FindNearestVisibleObjectHit(this, Result, ClickPos.WorldRay);
614   Если (bWorldHit)
616     Записывает в bHaveSurfaceHit значение true
617     Записывает в SurfaceHitPoint значение (FVector3d)Result.ImpactPoint
618     Объявляет — const FVector3d UseHitPos = Result.ImpactPoint + static_cast<double>(SnapProperties->SnapToSurfacesOffset) * Result.Normal;
619     Записывает в HitPos значение Frame.ToPlane(UseHitPos, 2)
620     Записывает в SurfaceOffsetPoint значение UseHitPos
622     Записывает в HitPosOut значение HitPos
623     Возвращает true
628 Если (bHitPlane)
630   Записывает в HitPosOut значение HitPos
631   Возвращает true
634 Возвращает false
```

<a id="sym-666626"></a>

## UDrawPolygonTool::OnBeginSequencePreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 637 · function

```
void UDrawPolygonTool::OnBeginSequencePreview(const FInputDeviceRay & DevicePos)
```

AST · строки 637–646

```
640 Объявляет — FVector3d HitPos;
641 Если (FindDrawPlaneHitPoint(DevicePos, HitPos))
643   Записывает в PreviewVertex значение HitPos
```

<a id="sym-666627"></a>

## UDrawPolygonTool::CanBeginClickSequence

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 648 · function

```
bool UDrawPolygonTool::CanBeginClickSequence(const FInputDeviceRay & ClickPos)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 648–651

```
650 Возвращает true
```

<a id="sym-666628"></a>

## UDrawPolygonTool::OnBeginClickSequence

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 653 · function

```
void UDrawPolygonTool::OnBeginClickSequence(const FInputDeviceRay & ClickPos)
```

AST · строки 653–680

```
655 Вызывает ResetPolygon()
657 Объявляет — FVector3d HitPos;
658 Объявляет — bool bHit = FindDrawPlaneHitPoint(ClickPos, HitPos);
659 Если (bHit == false)
661   Записывает в bAbortActivePolygonDraw значение true
662   Завершает вызов без значения
664 Если (ToolSceneQueriesUtil::IsPointVisible(CameraState, HitPos) == false)
666   Записывает в bAbortActivePolygonDraw значение true
667   Завершает вызов без значения
670 Вызывает UpdatePreviewVertex(HitPos)
672 Записывает в bInFixedPolygonMode значение (PolygonProperties->PolygonDrawMode != EDrawPolygonDrawMode::Freehand)
673 Вызывает FixedPolygonClickPoints.Reset()
679 Вызывает OnNextSequenceClick(ClickPos)
```

<a id="sym-666629"></a>

## UDrawPolygonTool::OnNextSequencePreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 682 · function

```
void UDrawPolygonTool::OnNextSequencePreview(const FInputDeviceRay & ClickPos)
```

AST · строки 682–712

```
684 Если (bInInteractiveExtrude)
686   Вызывает HeightMechanic->UpdateCurrentDistance(ClickPos.WorldRay)
687   Записывает в PolygonProperties->ExtrudeHeight значение HeightMechanic->CurrentHeight
688   Записывает в bPreviewUpdatePending значение true
689   Завершает вызов без значения
692 Объявляет — FVector3d HitPos;
693 Объявляет — bool bHit = FindDrawPlaneHitPoint(ClickPos, HitPos);
694 Если (bHit == false)
696   Завершает вызов без значения
699 Если (bInFixedPolygonMode)
701   Вызывает UpdatePreviewVertex(HitPos)
702   Записывает в bPreviewUpdatePending значение true
703   Завершает вызов без значения
706 Вызывает UpdatePreviewVertex(HitPos)
707 Вызывает UpdateSelfIntersection()
708 Если (PolygonVertices.Num() > 2)
710   Записывает в bPreviewUpdatePending значение true
```

<a id="sym-666630"></a>

## UDrawPolygonTool::OnNextSequenceClick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 714 · function

```
bool UDrawPolygonTool::OnNextSequenceClick(const FInputDeviceRay & ClickPos)
```

AST · строки 714–821

```
716 Если (bInInteractiveExtrude)
718   Вызывает EndInteractiveExtrude()
719   Возвращает false
722 Объявляет — FVector3d HitPos;
723 Объявляет — bool bHit = FindDrawPlaneHitPoint(ClickPos, HitPos);
724 Если (bHit == false)
726   Возвращает true
731 Объявляет — TUniquePtr<FDrawPolygonStateChange> Change = MakeUnique<FDrawPolygonStateChange>(CurrentCurveTimestamp, FixedPolygonClickPoints, PolygonVertices);
734 Объявляет — bool bDonePolygon;
735 Если (bInFixedPolygonMode)
738   Если (FixedPolygonClickPoints.Num() > 0 && ToolSceneQueriesUtil::PointSnapQuery(this, FixedPolygonClickPoints[FixedPolygonClickPoints.Num()-1], HitPos) )
740     Возвращает true
743   Вызывает FixedPolygonClickPoints.Add(HitPos)
744   Объявляет — int NumTargetPoints = (PolygonProperties->PolygonDrawMode == EDrawPolygonDrawMode::Rectangle || PolygonProperties->PolygonDrawMode == EDrawPolygonDrawMode::RoundedRectangle) ? 3 : 2;
745   Записывает в bDonePolygon значение (FixedPolygonClickPoints.Num() == NumTargetPoints)
746   Если (bDonePolygon)
748     Вызывает GenerateFixedPolygon(FixedPolygonClickPoints, PolygonVertices, PolygonHolesVertices)
751 Иначе
754   Если (PolygonVertices.Num() > 0 && ToolSceneQueriesUtil::PointSnapQuery(this, PolygonVertices[PolygonVertices.Num()-1], HitPos))
756     Возвращает true
759   Если (bHaveSelfIntersection)
762     Если (SelfIntersectSegmentIdx < PolygonVertices.Num()-1 && FVector3d::PointsAreSame(SelfIntersectionPoint, PolygonVertices[SelfIntersectSegmentIdx+1]))
764       Операция — ++SelfIntersectSegmentIdx
768     Цикл — for (int j = SelfIntersectSegmentIdx; j < PolygonVertices.Num(); ++j)
770       Записывает в PolygonVertices[j-SelfIntersectSegmentIdx] значение PolygonVertices[j]
772     Вызывает PolygonVertices.SetNum(PolygonVertices.Num() - SelfIntersectSegmentIdx)
773     Записывает в PolygonVertices[0] значение PreviewVertex = SelfIntersectionPoint
774     Записывает в bDonePolygon значение true
776   Иначе
779     Записывает в bDonePolygon значение SnapEngine.HaveActiveSnap() && SnapEngine.GetActiveSnapTargetID() == StartPointSnapID
784 Вызывает GetToolManager()->EmitObjectChange(this, MoveTemp(Change), LOCTEXT("DrawPolyAddPoint", "Add Point"))
786 Если (bDonePolygon)
789   Записывает в bHaveSurfaceHit значение false
790   Если (PolygonProperties->ExtrudeMode == EDrawPolygonExtrudeMode::Interactive)
792     Вызывает BeginInteractiveExtrude()
794     Вызывает PreviewMesh->ClearPreview()
795     Вызывает PreviewMesh->SetVisible(true)
797     Возвращает true
799   Иначе
801     Вызывает EmitCurrentPolygon()
803     Вызывает PreviewMesh->ClearPreview()
804     Вызывает PreviewMesh->SetVisible(false)
806     Возвращает false
810 Вызывает AppendVertex(HitPos)
814 Если (bInFixedPolygonMode == false && PolygonVertices.Num() == 1)
816   Вызывает SnapEngine.AddPointTarget(PolygonVertices[0], StartPointSnapID, 1)
819 Вызывает UpdatePreviewVertex(HitPos)
820 Возвращает true
```

<a id="sym-666631"></a>

## UDrawPolygonTool::OnTerminateClickSequence

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 823 · function

```
void UDrawPolygonTool::OnTerminateClickSequence()
```

Передаёт управление ResetPolygon без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 823–826

```
825 Вызывает ResetPolygon()
```

<a id="sym-666632"></a>

## UDrawPolygonTool::RequestAbortClickSequence

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 828 · function

```
bool UDrawPolygonTool::RequestAbortClickSequence()
```

AST · строки 828–836

```
830 Если (bAbortActivePolygonDraw)
832   Записывает в bAbortActivePolygonDraw значение false
833   Возвращает true
835 Возвращает false
```

<a id="sym-666633"></a>

## UDrawPolygonTool::OnUpdateModifierState

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 838 · function

```
void UDrawPolygonTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 838–848

```
840 Если (ModifierID == IgnoreSnappingModifier)
842   Записывает в bIgnoreSnappingToggle значение bIsOn
844 Иначе
844   Если (ModifierID == AngleSnapModifier)
```

<a id="sym-666634"></a>

## UDrawPolygonTool::UpdateSelfIntersection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 850 · function

```
bool UDrawPolygonTool::UpdateSelfIntersection()
```

AST · строки 850–884

```
852 Записывает в bHaveSelfIntersection значение false
853 Если (bInFixedPolygonMode || PolygonProperties->bAllowSelfIntersections == true)
855   Возвращает false
858 Объявляет — int NumVertices = PolygonVertices.Num();
859 Если (NumVertices < 3)
861   Возвращает false
864 Объявляет — const FFrame3d& DrawFrame = PlaneMechanic->Plane;
865 Объявляет — FSegment2d PreviewSegment(DrawFrame.ToPlaneUV(PolygonVertices[NumVertices - 1],2), DrawFrame.ToPlaneUV(PreviewVertex,2));
867 Объявляет — double BestIntersectionParameter = FMathd::MaxReal;
868 Цикл — for (int k = 0; k < NumVertices - 2; ++k)
870   Объявляет — FSegment2d Segment(DrawFrame.ToPlaneUV(PolygonVertices[k],2), DrawFrame.ToPlaneUV(PolygonVertices[k + 1],2));
871   Объявляет — FIntrSegment2Segment2d Intersection(PreviewSegment, Segment);
872   Если (Intersection.Find())
874     Записывает в bHaveSelfIntersection значение true
875     Если (Intersection.Parameter0 < BestIntersectionParameter)
877       Записывает в BestIntersectionParameter значение Intersection.Parameter0
878       Записывает в SelfIntersectSegmentIdx значение k
879       Записывает в SelfIntersectionPoint значение DrawFrame.FromPlaneUV(Intersection.Point0, 2)
883 Возвращает bHaveSelfIntersection
```

<a id="sym-666635"></a>

## UDrawPolygonTool::GetPolygonParametersFromFixedPoints

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 886 · function

```
void UDrawPolygonTool::GetPolygonParametersFromFixedPoints(const TArray<FVector3d> & FixedPoints,FVector2d & FirstReferencePt,FVector2d & BoxSize,double & YSign,double & AngleRad)
```

AST · строки 886–909

```
888 Если (FixedPoints.Num() < 2)
890   Завершает вызов без значения
893 Объявляет — const FFrame3d& DrawFrame = PlaneMechanic->Plane;
894 Записывает в FirstReferencePt значение DrawFrame.ToPlaneUV(FixedPoints[0], 2)
896 Объявляет — FVector2d EdgePt = DrawFrame.ToPlaneUV(FixedPoints[1], 2);
897 Объявляет — FVector2d Delta = EdgePt - FirstReferencePt;
898 Записывает в AngleRad значение FMathd::Atan2(Delta.Y, Delta.X)
900 Объявляет — double Radius = Delta.Length();
901 Объявляет — FVector2d AxisX = Radius != 0 ? Delta / Radius : FVector2d(1,0);
903 Объявляет — FVector2d AxisY = -UE::Geometry::PerpCW(AxisX);
904 Объявляет — FVector2d HeightPt = DrawFrame.ToPlaneUV((FixedPoints.Num() == 3) ? FixedPoints[2] : FixedPoints[1], 2);
905 Объявляет — FVector2d HeightDelta = HeightPt - FirstReferencePt;
906 Записывает в YSign значение FMathd::Sign(HeightDelta.Dot(AxisY))
907 Записывает в BoxSize.X значение Radius
908 Записывает в BoxSize.Y значение FMathd::Abs(HeightDelta.Dot(AxisY))
```

<a id="sym-666636"></a>

## UDrawPolygonTool::GenerateFixedPolygon

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 911 · function

```
void UDrawPolygonTool::GenerateFixedPolygon(const TArray<FVector3d> & FixedPoints,TArray<FVector3d> & VerticesOut,TArray<TArray<FVector3d>> & HolesVerticesOut)
```

AST · строки 911–969

```
913 Объявляет — FVector2d FirstReferencePt, BoxSize;
914 Объявляет — double YSign, AngleRad;
915 Вызывает GetPolygonParametersFromFixedPoints(FixedPoints, FirstReferencePt, BoxSize, YSign, AngleRad)
916 Объявляет — double Width = BoxSize.X, Height = BoxSize.Y;
917 Объявляет — FMatrix2d RotationMat = FMatrix2d::RotationRad(AngleRad);
919 Объявляет — FPolygon2d Polygon;
920 Объявляет — TArray<FPolygon2d> PolygonHoles;
921 Если (PolygonProperties->PolygonDrawMode == EDrawPolygonDrawMode::Square)
923   Записывает в Polygon значение FPolygon2d::MakeRectangle(FVector2d::Zero(), 2*Width, 2*Width)
925 Иначе
925   Если (PolygonProperties->PolygonDrawMode == EDrawPolygonDrawMode::Rectangle || PolygonProperties->PolygonDrawMode == EDrawPolygonDrawMode::RoundedRectangle)
927     Если (PolygonProperties->PolygonDrawMode == EDrawPolygonDrawMode::Rectangle)
929       Записывает в Polygon значение FPolygon2d::MakeRectangle(FVector2d(Width / 2, YSign*Height / 2), Width, Height)
931     Иначе
933       Записывает в Polygon значение FPolygon2d::MakeRoundedRectangle(FVector2d(Width / 2, YSign*Height / 2), Width, Height, FMathd::Min(Width,Height) * FMathd::Clamp(PolygonProperties->FeatureSizeRatio, .01, .99) * .5, PolygonProperties->RadialSlices)
936   Иначе
938     Записывает в Polygon значение FPolygon2d::MakeCircle(Width, PolygonProperties->RadialSlices, 0)
939     Если (PolygonProperties->PolygonDrawMode == EDrawPolygonDrawMode::Ring)
941       Вызывает PolygonHoles.Add(FPolygon2d::MakeCircle(Width * FMathd::Clamp(PolygonProperties->FeatureSizeRatio, .01, .99), PolygonProperties->RadialSlices, 0))
944 Вызывает Polygon.Transform([RotationMat](const FVector2d& Pt) { return RotationMat * Pt; })
945 Перебор — for (FPolygon2d& Hole : PolygonHoles)
947   Вызывает Hole.Transform([RotationMat](const FVector2d& Pt) { return RotationMat * Pt; })
950 Объявляет — const FFrame3d& DrawFrame = PlaneMechanic->Plane;
951 Вызывает VerticesOut.SetNum(Polygon.VertexCount())
952 Цикл — for (int k = 0; k < Polygon.VertexCount(); ++k)
954   Объявляет — FVector2d NewPt = FirstReferencePt + Polygon[k];
955   Записывает в VerticesOut[k] значение DrawFrame.FromPlaneUV(NewPt, 2)
958 Вызывает HolesVerticesOut.SetNum(PolygonHoles.Num())
959 Цикл — for (int HoleIdx = 0; HoleIdx < PolygonHoles.Num(); HoleIdx++)
961   Объявляет — int NumHoleVerts = PolygonHoles[HoleIdx].VertexCount();
962   Вызывает HolesVerticesOut[HoleIdx].SetNum(NumHoleVerts)
963   Цикл — for (int k = 0; k < NumHoleVerts; ++k)
965     Объявляет — FVector2d NewPt = FirstReferencePt + PolygonHoles[HoleIdx][k];
966     Записывает в HolesVerticesOut[HoleIdx][k] значение DrawFrame.FromPlaneUV(NewPt, 2)
```

<a id="sym-666637"></a>

## UDrawPolygonTool::GenerateFixedPolygon::__anon773c7fc90802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 944 · function

```
UDrawPolygonTool::GenerateFixedPolygon::__anon773c7fc90802(const FVector2d& Pt)
```

Лямбда AST · строки 944–944

```
944 Захват лямбды — [RotationMat]
944 Возвращает RotationMat * Pt
```

<a id="sym-666638"></a>

## UDrawPolygonTool::GenerateFixedPolygon::__anon773c7fc90902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 947 · function

```
UDrawPolygonTool::GenerateFixedPolygon::__anon773c7fc90902(const FVector2d& Pt)
```

Лямбда AST · строки 947–947

```
947 Захват лямбды — [RotationMat]
947 Возвращает RotationMat * Pt
```

<a id="sym-666639"></a>

## UDrawPolygonTool::BeginInteractiveExtrude

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 972 · function

```
void UDrawPolygonTool::BeginInteractiveExtrude()
```

AST · строки 972–1008

```
974 Записывает в bInInteractiveExtrude значение true
976 Записывает в bHasSavedExtrudeHeight значение true
977 Записывает в SavedExtrudeHeight значение PolygonProperties->ExtrudeHeight
979 Вызывает SnapEngine.ResetActiveSnap()
981 Записывает в HeightMechanic значение NewObject<UPlaneDistanceFromHitMechanic>(this)
982 Вызывает HeightMechanic->Setup(this)
984 Записывает в HeightMechanic->WorldHitQueryFunc значение [this](const FRay& WorldRay, FHitResult& HitResult) { if (this->bIgnoreSnappingToggle == false) { return ToolSceneQueriesUtil::FindNearestVisibleObjectHit(this, HitResult, WorldRay); } return false; }
992 Записывает в HeightMechanic->WorldPointSnapFunc значение [this](const FVector3d& WorldPos, FVector3d& SnapPos) { if (bIgnoreSnappingToggle == false && SnapProperties->bEnableSnapping) { return ToolSceneQueriesUtil::FindWorldGridSnapPoint(this, WorldPos, SnapPos); } return false; }
1000 Записывает в HeightMechanic->CurrentHeight значение 1.0f
1002 Объявляет — FDynamicMesh3 HeightMesh;
1003 Объявляет — FFrame3d WorldMeshFrame;
1004 Вызывает GeneratePolygonMesh(PolygonVertices, PolygonHolesVertices, &HeightMesh, WorldMeshFrame, false, 99999, true)
1005 Вызывает HeightMechanic->Initialize( MoveTemp(HeightMesh), WorldMeshFrame, false)
1007 Вызывает ShowExtrudeMessage()
```

<a id="sym-666640"></a>

## UDrawPolygonTool::BeginInteractiveExtrude::__anon773c7fc90a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 985 · function

```
UDrawPolygonTool::BeginInteractiveExtrude::__anon773c7fc90a02(const FRay& WorldRay, FHitResult& HitResult)
```

Лямбда AST · строки 985–991

```
984 Захват лямбды — [this]
986 Если (this->bIgnoreSnappingToggle == false)
988   Возвращает ToolSceneQueriesUtil::FindNearestVisibleObjectHit(this, HitResult, WorldRay)
990 Возвращает false
```

<a id="sym-666641"></a>

## UDrawPolygonTool::BeginInteractiveExtrude::__anon773c7fc90b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 993 · function

```
UDrawPolygonTool::BeginInteractiveExtrude::__anon773c7fc90b02(const FVector3d& WorldPos, FVector3d& SnapPos)
```

Лямбда AST · строки 993–999

```
992 Захват лямбды — [this]
994 Если (bIgnoreSnappingToggle == false && SnapProperties->bEnableSnapping)
996   Возвращает ToolSceneQueriesUtil::FindWorldGridSnapPoint(this, WorldPos, SnapPos)
998 Возвращает false
```

<a id="sym-666642"></a>

## UDrawPolygonTool::EndInteractiveExtrude

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 1010 · function

```
void UDrawPolygonTool::EndInteractiveExtrude()
```

AST · строки 1010–1021

```
1012 Вызывает EmitCurrentPolygon()
1014 Вызывает PreviewMesh->ClearPreview()
1015 Вызывает PreviewMesh->SetVisible(false)
1017 Записывает в bInInteractiveExtrude значение false
1018 Записывает в HeightMechanic значение nullptr
1020 Вызывает ShowStartupMessage()
```

<a id="sym-666643"></a>

## UDrawPolygonTool::AllowDrawPlaneUpdates

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 1024 · function

```
bool UDrawPolygonTool::AllowDrawPlaneUpdates()
```

AST · строки 1024–1038

```
1026 Если (bInInteractiveExtrude)
1028   Возвращает false
1030 Если (bInFixedPolygonMode)
1032   Возвращает FixedPolygonClickPoints.IsEmpty()
1034 Иначе
1036   Возвращает PolygonVertices.IsEmpty()
```

<a id="sym-666644"></a>

## UDrawPolygonTool::EmitCurrentPolygon

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 1041 · function

```
void UDrawPolygonTool::EmitCurrentPolygon()
```

AST · строки 1041–1084

```
1043 Объявляет — FString BaseName = (PolygonProperties->ExtrudeMode == EDrawPolygonExtrudeMode::Flat) ? TEXT("Polygon") : TEXT("Extrude");
1047 Объявляет — FFrame3d PlaneFrameOut;
1048 Объявляет — FDynamicMesh3 Mesh;
1049 Объявляет — const double ExtrudeDist = (PolygonProperties->ExtrudeMode == EDrawPolygonExtrudeMode::Flat) ? 0 : PolygonProperties->ExtrudeHeight;
1051 Объявляет — bool bSucceeded = GeneratePolygonMesh(PolygonVertices, PolygonHolesVertices, &Mesh, PlaneFrameOut, false, ExtrudeDist, false);
1052 Если (!bSucceeded)
1054   Вызывает ResetPolygon()
1055   Завершает вызов без значения
1057 Вызывает UE::Geometry::FMeshTangentsf::ComputeDefaultOverlayTangents(Mesh)
1059 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("CreatePolygon", "Create Polygon"))
1061 Объявляет — FCreateMeshObjectParams NewMeshObjectParams;
1062 Записывает в NewMeshObjectParams.TargetWorld значение TargetWorld
1063 Записывает в NewMeshObjectParams.Transform значение PlaneFrameOut.ToFTransform()
1064 Записывает в NewMeshObjectParams.BaseName значение BaseName
1065 Вызывает NewMeshObjectParams.Materials.Add(MaterialProperties->Material.Get())
1066 Вызывает NewMeshObjectParams.SetMesh(&Mesh)
1067 Вызывает OutputTypeProperties->ConfigureCreateMeshObjectParams(NewMeshObjectParams)
1068 Объявляет — FCreateMeshObjectResult Result = UE::Modeling::CreateMeshObject(GetToolManager(), MoveTemp(NewMeshObjectParams));
1069 Если (Result.IsOK() && Result.NewActor != nullptr)
1071   Записывает в bRestoreInputSelection значение false
1072   Вызывает ToolSelectionUtil::SetNewActorSelection(GetToolManager(), Result.NewActor)
1075 Вызывает GetToolManager()->EndUndoTransaction()
1077 Если (bHasSavedExtrudeHeight)
1079   Записывает в PolygonProperties->ExtrudeHeight значение SavedExtrudeHeight
1080   Записывает в bHasSavedExtrudeHeight значение false
1083 Вызывает ResetPolygon()
```

<a id="sym-666645"></a>

## UDrawPolygonTool::UpdateLivePreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 1086 · function

```
void UDrawPolygonTool::UpdateLivePreview()
```

AST · строки 1086–1105

```
1088 Объявляет — int NumVerts = PolygonVertices.Num();
1089 Если (NumVerts < 2 || PreviewMesh == nullptr || PreviewMesh->IsVisible() == false)
1091   Завершает вызов без значения
1094 Объявляет — FFrame3d PlaneFrame;
1095 Объявляет — FDynamicMesh3 Mesh;
1096 Объявляет — const double ExtrudeDist = (PolygonProperties->ExtrudeMode == EDrawPolygonExtrudeMode::Flat) ? 0 : PolygonProperties->ExtrudeHeight;
1098 Если (GeneratePolygonMesh(PolygonVertices, PolygonHolesVertices, &Mesh, PlaneFrame, false, ExtrudeDist, false))
1100   Вызывает PreviewMesh->SetTransform(PlaneFrame.ToFTransform())
1101   Вызывает PreviewMesh->SetMaterial(MaterialProperties->Material.Get())
1102   Вызывает PreviewMesh->EnableWireframe(MaterialProperties->bShowWireframe)
1103   Вызывает PreviewMesh->UpdatePreview(&Mesh)
```

<a id="sym-666646"></a>

## UDrawPolygonTool::GeneratePolygonMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 1107 · function

```
bool UDrawPolygonTool::GeneratePolygonMesh(const TArray<FVector3d> & Polygon,const TArray<TArray<FVector3d>> & PolygonHoles,FDynamicMesh3 * ResultMeshOut,FFrame3d & WorldFrameOut,bool bIncludePreviewVtx,double ExtrudeDistance,bool bExtrudeSymmetric)
```

AST · строки 1107–1297

```
1110 Записывает в WorldFrameOut значение PlaneMechanic->Plane
1112 Объявляет — int NumVerts = Polygon.Num();
1113 Объявляет — FVector3d Centroid3d(0, 0, 0);
1114 Цикл — for (int k = 0; k < NumVerts; ++k)
1116   Обновляет Centroid3d операцией += с Polygon[k]
1118 Обновляет Centroid3d операцией /= с (double)NumVerts
1119 Объявляет — FVector2d CentroidInDrawPlane = WorldFrameOut.ToPlaneUV(Centroid3d);
1120 Записывает в WorldFrameOut.Origin значение Centroid3d
1123 Объявляет — auto VertexArrayToPolygon = [&WorldFrameOut](const TArray<FVector3d>& Vertices) { FPolygon2d OutPolygon; for (int k = 0, N = Vertices.Num(); k < N; ++k) { OutPolygon.AppendVertex(WorldFrameOut.ToPlaneUV(Vertices[k], 2)); } return OutPolygon; };
1132 Объявляет — FPolygon2d OuterPolygon = VertexArrayToPolygon(Polygon);
1134 Если (bIncludePreviewVtx)
1136   Если (Distance(PreviewVertex, Polygon[NumVerts-1]) > 0.1)
1138     Вызывает OuterPolygon.AppendVertex(WorldFrameOut.ToPlaneUV(PreviewVertex, 2))
1141 Объявляет — FAxisAlignedBox2d Bounds(OuterPolygon.Bounds());
1144 Если (PolygonProperties->PolygonDrawMode == EDrawPolygonDrawMode::Ring || PolygonProperties->PolygonDrawMode == EDrawPolygonDrawMode::Circle || PolygonProperties->PolygonDrawMode == EDrawPolygonDrawMode::RoundedRectangle)
1147   Объявляет — FVector2d FirstReferencePt, BoxSize;
1148   Объявляет — double YSign, AngleRad;
1149   Вызывает GetPolygonParametersFromFixedPoints(FixedPolygonClickPoints, FirstReferencePt, BoxSize, YSign, AngleRad)
1150   Обновляет FirstReferencePt операцией -= с CentroidInDrawPlane
1151   Объявляет — FMatrix2d RotationMat = FMatrix2d::RotationRad(AngleRad);
1154   Если (PolygonProperties->PolygonDrawMode == EDrawPolygonDrawMode::Ring)
1156     Объявляет — FPuncturedDiscMeshGenerator HCGen;
1157     Записывает в HCGen.AngleSamples значение PolygonProperties->RadialSlices
1158     Записывает в HCGen.RadialSamples значение 1
1159     Записывает в HCGen.Radius значение BoxSize.X
1160     Записывает в HCGen.HoleRadius значение BoxSize.X * FMathd::Clamp(PolygonProperties->FeatureSizeRatio, .01f, .99f)
1161     Вызывает ResultMeshOut->Copy(&HCGen.Generate())
1163   Иначе
1163     Если (PolygonProperties->PolygonDrawMode == EDrawPolygonDrawMode::Circle)
1165       Объявляет — FDiscMeshGenerator CGen;
1166       Записывает в CGen.AngleSamples значение PolygonProperties->RadialSlices
1167       Записывает в CGen.RadialSamples значение 1
1168       Записывает в CGen.Radius значение BoxSize.X
1169       Вызывает ResultMeshOut->Copy(&CGen.Generate())
1171     Иначе
1171       Если (PolygonProperties->PolygonDrawMode == EDrawPolygonDrawMode::RoundedRectangle)
1173         Объявляет — FRoundedRectangleMeshGenerator RRGen;
1174         Обновляет FirstReferencePt операцией += с RotationMat * (FVector2d(BoxSize.X, BoxSize.Y * YSign)*.5f)
1175         Записывает в RRGen.AngleSamples значение PolygonProperties->RadialSlices
1176         Записывает в RRGen.Radius значение .5 * FMathd::Min(BoxSize.X, BoxSize.Y) * FMathd::Clamp(PolygonProperties->FeatureSizeRatio, .01f, .99f)
1177         Записывает в RRGen.Height значение BoxSize.Y - RRGen.Radius * 2.
1178         Записывает в RRGen.Width значение BoxSize.X - RRGen.Radius * 2.
1179         Записывает в RRGen.WidthVertexCount значение 1
1180         Записывает в RRGen.HeightVertexCount значение 1
1181         Вызывает ResultMeshOut->Copy(&RRGen.Generate())
1185   Перебор — for (int VertIdx : ResultMeshOut->VertexIndicesItr())
1187     Объявляет — FVector3d V = ResultMeshOut->GetVertex(VertIdx);
1188     Объявляет — FVector2d VTransformed = RotationMat * FVector2d(V.X, V.Y) + FirstReferencePt;
1189     Вызывает ResultMeshOut->SetVertex(VertIdx, FVector3d(VTransformed.X, VTransformed.Y, 0))
1192 Иначе
1195   Объявляет — FGeneralPolygon2d GeneralPolygon;
1196   Объявляет — FFlatTriangulationMeshGenerator TriangulationMeshGen;
1198   Если (OuterPolygon.IsClockwise() == false)
1200     Вызывает OuterPolygon.Reverse()
1203   Вызывает GeneralPolygon.SetOuter(OuterPolygon)
1205   Цикл — for (int HoleIdx = 0; HoleIdx < PolygonHoles.Num(); HoleIdx++)
1208     Вызывает GeneralPolygon.AddHole(VertexArrayToPolygon(PolygonHoles[HoleIdx]), true, false /*currently don't care about hole orientation; we'll just set the triangulation algo not to care*/)
1211   Объявляет — FConstrainedDelaunay2d Triangulator;
1212   Если (PolygonProperties->bAllowSelfIntersections)
1214     Объявляет — FArrangement2d Arrangement(OuterPolygon.Bounds());
1216     Записывает в Triangulator.FillRule значение FConstrainedDelaunay2d::EFillRule::Odd
1217     Записывает в Triangulator.bOrientedEdges значение false
1218     Записывает в Triangulator.bSplitBowties значение true
1219     Перебор — for (FSegment2d Seg : GeneralPolygon.GetOuter().Segments())
1221       Вызывает Arrangement.Insert(Seg)
1223     Вызывает Triangulator.Add(Arrangement.Graph)
1224     Перебор — for (const FPolygon2d& Hole : GeneralPolygon.GetHoles())
1226       Вызывает Triangulator.Add(Hole, true)
1229   Иначе
1231     Вызывает Triangulator.Add(GeneralPolygon)
1235   Вызывает Triangulator.Triangulate([&GeneralPolygon](const TArray<FVector2d>& Vertices, FIndex3i Tri) { // keep triangles based on the input polygon's winding return GeneralPolygon.Contains((Vertices[Tri.A] + Vertices[Tri.B] + Vertices[Tri.C]) / 3.0); })
1241   Если (Triangulator.Triangles.Num() == 0)
1243     Возвращает false
1246   Записывает в TriangulationMeshGen.Vertices2D значение Triangulator.Vertices
1247   Записывает в TriangulationMeshGen.Triangles2D значение Triangulator.Triangles
1249   Вызывает ResultMeshOut->Copy(&TriangulationMeshGen.Generate())
1253 Если (bExtrudeSymmetric)
1255   Объявляет — FVector3d ShiftNormal = FVector3d::UnitZ();
1256   Перебор — for (int vid : ResultMeshOut->VertexIndicesItr())
1258     Объявляет — FVector3d Pos = ResultMeshOut->GetVertex(vid);
1259     Вызывает ResultMeshOut->SetVertex(vid, Pos - ExtrudeDistance * ShiftNormal)
1262   Обновляет ExtrudeDistance операцией *= с 2.0
1265 Если (ExtrudeDistance != 0)
1267   Объявляет — FExtrudeMesh Extruder(ResultMeshOut);
1268   Записывает в Extruder.DefaultExtrudeDistance значение ExtrudeDistance
1270   Записывает в Extruder.UVScaleFactor значение 1.0 / Bounds.MaxDim()
1271   Если (ExtrudeDistance < 0)
1273     Записывает в Extruder.IsPositiveOffset значение false
1276   Объявляет — FVector3d ExtrudeNormal = FVector3d::UnitZ();
1277   Записывает в Extruder.ExtrudedPositionFunc значение [&ExtrudeDistance, &ExtrudeNormal](const FVector3d& Position, const FVector3f& Normal, int VertexID) { return Position + ExtrudeDistance * (FVector3d)ExtrudeNormal; }
1282   Вызывает Extruder.Apply()
1285 Объявляет — FDynamicMeshEditor Editor(ResultMeshOut);
1286 Объявляет — float InitialUVScale = 1.0 / Bounds.MaxDim();
1288 Объявляет — float GlobalUVRescale = MaterialProperties->UVScale / FMathf::Max(1.0f, FMathd::Abs(ExtrudeDistance) * InitialUVScale);
1289 Если (MaterialProperties->bWorldSpaceUVScale)
1292   Записывает в GlobalUVRescale значение MaterialProperties->UVScale * .01 / InitialUVScale
1294 Вызывает Editor.RescaleAttributeUVs(GlobalUVRescale, false)
1296 Возвращает true
```

<a id="sym-666647"></a>

## UDrawPolygonTool::GeneratePolygonMesh::__anon773c7fc90c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 1124 · function

```
UDrawPolygonTool::GeneratePolygonMesh::__anon773c7fc90c02(const TArray<FVector3d>& Vertices)
```

Лямбда AST · строки 1124–1131

```
1123 Захват лямбды — [&WorldFrameOut]
1125 Объявляет — FPolygon2d OutPolygon;
1126 Цикл — for (int k = 0, N = Vertices.Num(); k < N; ++k)
1128   Вызывает OutPolygon.AppendVertex(WorldFrameOut.ToPlaneUV(Vertices[k], 2))
1130 Возвращает OutPolygon
```

<a id="sym-666648"></a>

## UDrawPolygonTool::GeneratePolygonMesh::__anon773c7fc90d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 1236 · function

```
UDrawPolygonTool::GeneratePolygonMesh::__anon773c7fc90d02(const TArray<FVector2d>& Vertices, FIndex3i Tri)
```

Лямбда AST · строки 1236–1239

```
1235 Захват лямбды — [&GeneralPolygon]
1238 Возвращает GeneralPolygon.Contains((Vertices[Tri.A] + Vertices[Tri.B] + Vertices[Tri.C]) / 3.0)
```

<a id="sym-666649"></a>

## UDrawPolygonTool::GeneratePolygonMesh::__anon773c7fc90e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 1278 · function

```
UDrawPolygonTool::GeneratePolygonMesh::__anon773c7fc90e02(const FVector3d& Position, const FVector3f& Normal, int VertexID)
```

Лямбда AST · строки 1278–1280

```
1277 Захват лямбды — [&ExtrudeDistance, &ExtrudeNormal]
1279 Возвращает Position + ExtrudeDistance * (FVector3d)ExtrudeNormal
```

<a id="sym-666650"></a>

## UDrawPolygonTool::ShowStartupMessage

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 1302 · function

```
void UDrawPolygonTool::ShowStartupMessage()
```

AST · строки 1302–1307

```
1304 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartDraw", "Draw a polygon on the drawing plane, and extrude it. Left-click to place polygon vertices. Hold Shift to ignore snapping while drawing."), EToolMessageLevel::UserNotification)
```

<a id="sym-666651"></a>

## UDrawPolygonTool::ShowExtrudeMessage

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 1309 · function

```
void UDrawPolygonTool::ShowExtrudeMessage()
```

AST · строки 1309–1314

```
1311 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartExtrude", "Set the height of the extrusion by positioning the mouse over the extrusion volume, or over objects to snap to their heights. Hold Shift to ignore snapping."), EToolMessageLevel::UserNotification)
```

<a id="sym-666652"></a>

## UDrawPolygonTool::UndoCurrentOperation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 1319 · function

```
void UDrawPolygonTool::UndoCurrentOperation(const TArray<FVector3d> & ClickPointsIn,const TArray<FVector3d> & PolygonVerticesIn)
```

AST · строки 1319–1328

```
1321 Если (bInInteractiveExtrude)
1323   Вызывает PreviewMesh->ClearPreview()
1324   Вызывает PreviewMesh->SetVisible(false)
1325   Записывает в bInInteractiveExtrude значение false
1327 Вызывает ApplyUndoPoints(ClickPointsIn, PolygonVerticesIn)
```

<a id="sym-666653"></a>

## FDrawPolygonStateChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 1331 · function

```
void FDrawPolygonStateChange::Revert(UObject * Object)
```

AST · строки 1331–1335

```
1333 Вызывает Cast<UDrawPolygonTool>(Object)->UndoCurrentOperation( FixedVertexPoints, PolyPoints )
1334 Записывает в bHaveDoneUndo значение true
```

<a id="sym-666654"></a>

## FDrawPolygonStateChange::HasExpired

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 1336 · function

```
bool FDrawPolygonStateChange::HasExpired(UObject * Object) const
```

AST · строки 1336–1339

```
1338 Возвращает bHaveDoneUndo || (Cast<UDrawPolygonTool>(Object)->CheckInCurve(CurveTimestamp) == false)
```

<a id="sym-666655"></a>

## FDrawPolygonStateChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DrawPolygonTool.cpp, строка 1340 · function

```
FString FDrawPolygonStateChange::ToString() const
```

Возвращает результат TEXT с аргументами "FDrawPolygonStateChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1340–1343

```
1342 Возвращает TEXT("FDrawPolygonStateChange")
```

<a id="sym-666656"></a>

## UDynamicMeshBrushTool::UDynamicMeshBrushTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshBrushTool.cpp, строка 20 · function

```
UDynamicMeshBrushTool::UDynamicMeshBrushTool()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-666657"></a>

## UDynamicMeshBrushTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshBrushTool.cpp, строка 25 · function

```
void UDynamicMeshBrushTool::Setup()
```

AST · строки 25–65

```
27 Записывает в PreviewMesh значение NewObject<UPreviewMesh>(this)
28 Записывает в PreviewMesh->bBuildSpatialDataStructure значение true
29 Вызывает PreviewMesh->CreateInWorld(GetTargetWorld(), FTransform::Identity)
30 Записывает в BakedTargetTransform значение UE::ToolTarget::GetLocalToWorldTransform(Target)
31 Записывает в CurrentTargetTransform значение BakedTargetTransform
32 Вызывает PreviewMesh->SetTransform((FTransform)BakedTargetTransform)
34 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(PreviewMesh, Target)
36 Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target);
37 Вызывает PreviewMesh->SetMaterials(MaterialSet.Materials)
39 Вызывает PreviewMesh->ReplaceMesh(UE::ToolTarget::GetDynamicMeshCopy(Target))
41 Если (bBakeRotateScale)
43   Если (UDynamicMeshComponent* MeshComponent = Cast<UDynamicMeshComponent>(PreviewMesh->GetRootComponent()))
46     Вызывает BakedTargetTransform.ClampMinimumScale(0.01)
47     Объявляет — FVector3d Translation = BakedTargetTransform.GetTranslation();
48     Вызывает BakedTargetTransform.SetTranslation(FVector3d::Zero())
49     Вызывает MeshComponent->ApplyTransform(BakedTargetTransform, false)
50     Записывает в CurrentTargetTransform значение FTransformSRT3d(Translation)
51     Вызывает PreviewMesh->SetTransform(CurrentTargetTransform)
55 Записывает в OnBaseMeshComponentChangedHandle значение PreviewMesh->GetOnMeshChanged().Add( FSimpleMulticastDelegate::FDelegate::CreateUObject(this, &UDynamicMeshBrushTool::OnBaseMeshComponentChanged))
59 Записывает в InputMeshBoundsLocal значение PreviewMesh->GetPreviewDynamicMesh()->GetBounds()
60 Объявляет — double ScaledDim = CurrentTargetTransform.TransformVector(FVector::OneVector).Size();
61 Записывает в this->WorldToLocalScale значение FMathd::Sqrt3 / FMathd::Max(FMathf::ZeroTolerance, ScaledDim)
62 Вызывает UBaseBrushTool::Setup()
64 Вызывает UE::ToolTarget::HideSourceObject(Target)
```

<a id="sym-666658"></a>

## UDynamicMeshBrushTool::EstimateMaximumTargetDimension

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshBrushTool.cpp, строка 69 · function

```
double UDynamicMeshBrushTool::EstimateMaximumTargetDimension()
```

Возвращает результат InputMeshBoundsLocal.MaxDim без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает InputMeshBoundsLocal.MaxDim()
```

<a id="sym-666659"></a>

## UDynamicMeshBrushTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshBrushTool.cpp, строка 75 · function

```
void UDynamicMeshBrushTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 75–94

```
77 Вызывает UBaseBrushTool::Shutdown(ShutdownType)
79 Вызывает LongTransactions.CloseAll(GetToolManager())
81 Вызывает UE::ToolTarget::ShowSourceObject(Target)
83 Если (PreviewMesh != nullptr)
85   Вызывает PreviewMesh->GetOnMeshChanged().Remove(OnBaseMeshComponentChangedHandle)
87   Вызывает OnShutdown(ShutdownType)
89   Вызывает PreviewMesh->SetVisible(false)
90   Вызывает PreviewMesh->Disconnect()
91   Записывает в PreviewMesh значение nullptr
```

<a id="sym-666660"></a>

## UDynamicMeshBrushTool::HitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshBrushTool.cpp, строка 99 · function

```
bool UDynamicMeshBrushTool::HitTest(const FRay & Ray,FHitResult & OutHit)
```

AST · строки 99–102

```
101 Возвращает PreviewMesh->FindRayIntersection(FRay3d(Ray), OutHit)
```

<a id="sym-666661"></a>

## UDynamicMeshSculptToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 66 · function

```
UMeshSurfacePointTool * UDynamicMeshSculptToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 66–72

```
68 Объявляет — UDynamicMeshSculptTool* SculptTool = NewObject<UDynamicMeshSculptTool>(SceneState.ToolManager);
69 Вызывает SculptTool->SetEnableRemeshing(this->bEnableRemeshing)
70 Вызывает SculptTool->SetWorld(SceneState.World)
71 Возвращает SculptTool
```

<a id="sym-666662"></a>

## UDynamicMeshSculptToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 74 · function

```
const FToolTargetTypeRequirements & UDynamicMeshSculptToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 74–83

```
76 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshCommitter::StaticClass(), UDynamicMeshProvider::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass() });
82 Возвращает TypeRequirements
```

<a id="sym-666663"></a>

## UDynamicSculptToolActions::DiscardAttributes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 86 · function

```
void UDynamicSculptToolActions::DiscardAttributes()
```

Передаёт управление ParentTool->DiscardAttributes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает ParentTool->DiscardAttributes()
```

<a id="sym-666664"></a>

## UDynamicMeshSculptTool::UDynamicMeshSculptTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 96 · function

```
UDynamicMeshSculptTool::UDynamicMeshSculptTool()
```

Выполняет присваивание bEnableRemeshing из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–100

```
99 Записывает в bEnableRemeshing значение true
```

<a id="sym-666665"></a>

## UDynamicMeshSculptTool::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 102 · function

```
void UDynamicMeshSculptTool::SetWorld(UWorld * World)
```

Выполняет присваивание this->TargetWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–105

```
104 Записывает в this->TargetWorld значение World
```

<a id="sym-666666"></a>

## UDynamicMeshSculptTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 112 · function

```
void UDynamicMeshSculptTool::Setup()
```

AST · строки 112–373

```
114 Вызывает UMeshSurfacePointTool::Setup()
116 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "DynaSculpt"))
119 Объявляет — FActorSpawnParameters SpawnInfo;
120 Записывает в PreviewMeshActor значение TargetWorld->SpawnActor<AInternalToolFrameworkActor>(FVector::ZeroVector, FRotator::ZeroRotator, SpawnInfo)
121 Записывает в DynamicMeshComponent значение NewObject<UOctreeDynamicMeshComponent>(PreviewMeshActor)
122 Вызывает DynamicMeshComponent->SetShadowsEnabled(false)
123 Вызывает DynamicMeshComponent->SetupAttachment(PreviewMeshActor->GetRootComponent())
124 Вызывает DynamicMeshComponent->SetWorldTransform((FTransform)UE::ToolTarget::GetLocalToWorldTransform(Target))
125 Вызывает DynamicMeshComponent->RegisterComponent()
126 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(DynamicMeshComponent, Target)
129 Вызывает DynamicMeshComponent->SetMesh(UE::ToolTarget::GetDynamicMeshCopy(Target))
133 Записывает в InitialTargetTransform значение UE::ToolTarget::GetLocalToWorldTransform(Target)
135 Вызывает InitialTargetTransform.ClampMinimumScale(0.01)
136 Объявляет — FVector3d Translation = InitialTargetTransform.GetTranslation();
137 Вызывает InitialTargetTransform.SetTranslation(FVector3d::Zero())
138 Вызывает DynamicMeshComponent->ApplyTransform(InitialTargetTransform, false)
140 Записывает в CurTargetTransform значение FTransformSRT3d(Translation)
141 Вызывает DynamicMeshComponent->SetWorldTransform((FTransform)CurTargetTransform)
144 Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target);
145 Если (MaterialSet.Materials.Num() > 0)
147   Вызывает DynamicMeshComponent->SetMaterial(0, MaterialSet.Materials[0])
150 Записывает в OnDynamicMeshComponentChangedHandle значение DynamicMeshComponent->OnMeshChanged.Add( FSimpleMulticastDelegate::FDelegate::CreateUObject(this, &UDynamicMeshSculptTool::OnDynamicMeshComponentChanged))
154 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
155 Вызывает FMeshNormals::QuickComputeVertexNormals(*Mesh)
161 Вызывает UpdateTarget()
162 Записывает в bTargetDirty значение false
163 Вызывает PendingTargetUpdate.Wait()
166 Объявляет — FAxisAlignedBox3d Bounds = DynamicMeshComponent->GetMesh()->GetBounds(true);
167 Объявляет — double MaxDimension = Bounds.MaxDim();
168 Записывает в BrushRelativeSizeRange значение FInterval1d(MaxDimension*0.01, MaxDimension)
169 Записывает в BrushProperties значение NewObject<UDynamicMeshBrushProperties>(this)
170 Вызывает BrushProperties->BrushSize.InitializeWorldSizeRange( TInterval<float>((float)BrushRelativeSizeRange.Min, (float)BrushRelativeSizeRange.Max))
172 Вызывает CalculateBrushRadius()
175 Записывает в SculptProperties значение NewObject<UDynamicMeshBrushSculptProperties>(this)
176 Записывает в KelvinBrushProperties значение NewObject<UKelvinBrushProperties>(this)
178 Записывает в RemeshProperties значение NewObject<UBrushRemeshProperties>(this)
179 Вызывает RemeshProperties->RestoreProperties(this)
181 Записывает в InitialEdgeLength значение EstimateIntialSafeTargetLength(*Mesh, 5000)
184 Вызывает UE::ToolTarget::HideSourceObject(Target)
187 Записывает в bInDrag значение false
188 Записывает в bHaveRemeshed значение false
189 Записывает в bRemeshPending значение false
190 Записывает в bStampPending значение false
191 Записывает в ActiveVertexChange значение nullptr
194 Вызывает GetToolManager()->GetPairedGizmoManager()->RegisterGizmoType(BrushIndicatorGizmoType, NewObject<UBrushStampIndicatorBuilder>())
195 Записывает в BrushIndicator значение GetToolManager()->GetPairedGizmoManager()->CreateGizmo<UBrushStampIndicator>(BrushIndicatorGizmoType, FString(), this)
196 Записывает в BrushIndicatorMesh значение MakeDefaultSphereMesh(this, TargetWorld)
197 Записывает в BrushIndicator->AttachedComponent значение BrushIndicatorMesh->GetRootComponent()
198 Записывает в BrushIndicator->LineThickness значение 1.0
199 Записывает в BrushIndicator->bDrawIndicatorLines значение true
200 Записывает в BrushIndicator->bDrawRadiusCircle значение false
201 Записывает в BrushIndicator->LineColor значение FLinearColor(0.9f, 0.4f, 0.4f)
204 Вызывает AddToolPropertySource(BrushProperties)
205 Вызывает AddToolPropertySource(SculptProperties)
208 Записывает в SculptMaxBrushProperties значение NewObject<USculptMaxBrushProperties>()
209 Вызывает SculptMaxBrushProperties->RestoreProperties(this)
210 Вызывает AddToolPropertySource(SculptMaxBrushProperties)
212 Вызывает AddToolPropertySource(KelvinBrushProperties)
213 Вызывает KelvinBrushProperties->RestoreProperties(this)
215 Записывает в GizmoProperties значение NewObject<UFixedPlaneBrushProperties>()
216 Вызывает GizmoProperties->RestoreProperties(this)
217 Вызывает AddToolPropertySource(GizmoProperties)
218 Вызывает GizmoProperties->RecenterGizmoIfFar(CurTargetTransform.TransformPosition(Bounds.Center()), Bounds.MaxDim())
220 Если (this->bEnableRemeshing)
222   Записывает в SculptProperties->bIsRemeshingEnabled значение true
223   Вызывает AddToolPropertySource(RemeshProperties)
225   Записывает в SculptToolActions значение NewObject<UDynamicSculptToolActions>()
226   Вызывает SculptToolActions->Initialize(this)
227   Вызывает AddToolPropertySource(SculptToolActions)
230 Вызывает BrushProperties->RestoreProperties(this)
231 Вызывает CalculateBrushRadius()
232 Вызывает SculptProperties->RestoreProperties(this)
235 Вызывает SetToolPropertySourceEnabled(GizmoProperties, false)
236 Вызывает SetToolPropertySourceEnabled(SculptMaxBrushProperties, false)
237 Вызывает SetToolPropertySourceEnabled(KelvinBrushProperties, false)
239 Записывает в ViewProperties значение NewObject<UMeshEditingViewProperties>()
240 Вызывает ViewProperties->RestoreProperties(this)
241 Вызывает AddToolPropertySource(ViewProperties)
244 Вызывает ShowWireframeWatcher.Initialize( [this]() { return ViewProperties->bShowWireframe; }, [this](bool bNewValue) { DynamicMeshComponent->bExplicitShowWireframe = bNewValue; }, ViewProperties->bShowWireframe)
247 Вызывает MaterialModeWatcher.Initialize( [this]() { return ViewProperties->MaterialMode; }, [this](EMeshEditingMaterialModes NewMode) { UpdateMaterialMode(NewMode); }, EMeshEditingMaterialModes::ExistingMaterial)
250 Вызывает CustomMaterialWatcher.Initialize( [this]() { return ViewProperties->CustomMaterial; }, [this](TWeakObjectPtr<UMaterialInterface> NewMaterial) { UpdateCustomMaterial(NewMaterial); }, ViewProperties->CustomMaterial)
253 Вызывает FlatShadingWatcher.Initialize( [this]() { return ViewProperties->bFlatShading; }, [this](bool bNewValue) { UpdateFlatShadingSetting(bNewValue); }, ViewProperties->bFlatShading)
256 Вызывает ColorWatcher.Initialize( [this]() { return ViewProperties->Color; }, [this](FLinearColor NewColor) { UpdateColorSetting(NewColor); }, ViewProperties->Color)
259 Вызывает ImageWatcher.Initialize( [this]() { return ViewProperties->Image; }, [this](UTexture2D* NewImage) { UpdateImageSetting(NewImage); }, ViewProperties->Image)
262 Вызывает TransparentColorWatcher.Initialize( [this]() { return ViewProperties->TransparentMaterialColor; }, [this](FLinearColor NewColor) { UpdateColorSetting(NewColor); }, ViewProperties->TransparentMaterialColor)
265 Вызывает OpacityWatcher.Initialize( [this]() { return ViewProperties->Opacity; }, [this](double Opacity) { UpdateOpacitySetting(Opacity); }, ViewProperties->Opacity)
268 Вызывает TwoSidedWatcher.Initialize( [this]() { return ViewProperties->bTwoSided; }, [this](bool bOn) { UpdateTwoSidedSetting(bOn); }, ViewProperties->bTwoSided)
271 Вызывает BrushTypeWatcher.Initialize( [this]() { return SculptProperties->PrimaryBrushType; }, [this](EDynamicMeshSculptBrushType NewBrushType) { UpdateBrushType(NewBrushType); }, SculptProperties->PrimaryBrushType)
274 Вызывает GizmoPositionWatcher.Initialize( [this]() { return GizmoProperties->Position; }, [this](FVector NewPosition) { UpdateGizmoFromProperties(); }, GizmoProperties->Position)
277 Вызывает GizmoRotationWatcher.Initialize( [this]() { return GizmoProperties->Rotation; }, [this](FQuat NewRotation) { UpdateGizmoFromProperties(); }, GizmoProperties->Rotation)
281 Записывает в DynamicMeshComponent->bExplicitShowWireframe значение ViewProperties->bShowWireframe
285 Записывает в PlaneTransformProxy значение NewObject<UTransformProxy>(this)
286 Вызывает PlaneTransformProxy->OnTransformChanged.AddUObject(this, &UDynamicMeshSculptTool::PlaneTransformChanged)
288 Если (bEnableRemeshing)
290   Вызывает PrecomputeRemeshInfo()
291   Если (bHaveUVSeams)
293     Вызывает GetToolManager()->DisplayMessage( LOCTEXT("UVSeamWarning", "This mesh has UV seams which may limit remeshing. Consider clearing the UV layers using \"Discard Attributes\" or the Remesh Tool."), EToolMessageLevel::UserWarning)
297   Иначе
297     Если (bHaveNormalSeams)
299       Вызывает GetToolManager()->DisplayMessage( LOCTEXT("NormalSeamWarning", "This mesh has Hard Normal seams which may limit remeshing. Consider clearing Hard Normals using \"Discard Attributes,\" or the Remesh or Normals Tool."), EToolMessageLevel::UserWarning)
305 Вызывает UpdateBrushType(SculptProperties->PrimaryBrushType)
309 Записывает в BrushEditBehavior значение NewObject<ULocalTwoAxisPropertyEditInputBehavior>(this)
311 Записывает в BrushEditBehavior->HorizontalProperty.GetValueFunc значение [this]() { if (BrushProperties->BrushSize.SizeType == EBrushToolSizeType::Adaptive) { return BrushProperties->BrushSize.AdaptiveSize; } else { return BrushProperties->BrushSize.WorldRadius; } }
322 Записывает в BrushEditBehavior->HorizontalProperty.SetValueFunc значение [this](float NewValue) { if (BrushProperties->BrushSize.SizeType == EBrushToolSizeType::Adaptive) { BrushProperties->BrushSize.AdaptiveSize = FMath::Clamp(NewValue, 0.f, 1.f); } else { BrushProperties->BrushSize.WorldRadius = FMath::Max(NewValue, 0.01f); } #if WITH_EDITOR FPropertyChangedEvent PropertyChangedEvent(UDynamicMeshBrushProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDynamicMeshBrushProperties, BrushSize))); BrushProperties->PostEditChangeProperty(PropertyChangedEvent); #endif }
338 Записывает в BrushEditBehavior->HorizontalProperty.MutateDeltaFunc значение [this](float Delta) { // Scale delta if brush size is in world units. return Delta * (BrushProperties->BrushSize.SizeType == EBrushToolSizeType::World ? (CameraState.Position - LastBrushPosWorld).Length() : 1.f); }
343 Записывает в BrushEditBehavior->HorizontalProperty.Name значение LOCTEXT("BrushRadius", "Radius")
344 Записывает в BrushEditBehavior->HorizontalProperty.bEnabled значение true
346 Записывает в BrushEditBehavior->VerticalProperty.GetValueFunc значение [this]() { return SculptProperties->PrimaryBrushSpeed; }
350 Записывает в BrushEditBehavior->VerticalProperty.SetValueFunc значение [this](float NewValue) { SculptProperties->PrimaryBrushSpeed = FMath::Clamp(NewValue, 0.f, 1.f); #if WITH_EDITOR FPropertyChangedEvent PropertyChangedEvent(UDynamicMeshBrushSculptProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDynamicMeshBrushSculptProperties, PrimaryBrushSpeed))); BrushProperties->PostEditChangeProperty(PropertyChangedEvent); #endif }
359 Записывает в BrushEditBehavior->VerticalProperty.Name значение LOCTEXT("BrushStrength", "Strength")
360 Записывает в BrushEditBehavior->VerticalProperty.bEnabled значение true
364 Вызывает BrushEditBehavior->OnDragUpdated.AddWeakLambda(this, [this]() { CalculateBrushRadius(); NotifyOfPropertyChangeByTool(BrushProperties); })
370 Вызывает BrushEditBehavior->Initialize()
371 Вызывает AddInputBehavior(BrushEditBehavior.Get())
```

<a id="sym-666667"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a800302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 245 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a800302()
```

Лямбда AST · строки 245–245

```
245 Захват лямбды — [this]
245 Возвращает ViewProperties->bShowWireframe
```

<a id="sym-666668"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a800402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 246 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a800402(bool bNewValue)
```

Лямбда AST · строки 246–246

```
246 Захват лямбды — [this]
246 Записывает в DynamicMeshComponent->bExplicitShowWireframe значение bNewValue
```

<a id="sym-666669"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a800502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 248 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a800502()
```

Лямбда AST · строки 248–248

```
248 Захват лямбды — [this]
248 Возвращает ViewProperties->MaterialMode
```

<a id="sym-666670"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a800602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 249 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a800602(EMeshEditingMaterialModes NewMode)
```

Лямбда AST · строки 249–249

```
249 Захват лямбды — [this]
249 Вызывает UpdateMaterialMode(NewMode)
```

<a id="sym-666671"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a800702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 251 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a800702()
```

Лямбда AST · строки 251–251

```
251 Захват лямбды — [this]
251 Возвращает ViewProperties->CustomMaterial
```

<a id="sym-666672"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a800802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 252 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a800802(TWeakObjectPtr<UMaterialInterface> NewMaterial)
```

Лямбда AST · строки 252–252

```
252 Захват лямбды — [this]
252 Вызывает UpdateCustomMaterial(NewMaterial)
```

<a id="sym-666673"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a800902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 254 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a800902()
```

Лямбда AST · строки 254–254

```
254 Захват лямбды — [this]
254 Возвращает ViewProperties->bFlatShading
```

<a id="sym-666674"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a800a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 255 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a800a02(bool bNewValue)
```

Лямбда AST · строки 255–255

```
255 Захват лямбды — [this]
255 Вызывает UpdateFlatShadingSetting(bNewValue)
```

<a id="sym-666675"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a800b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 257 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a800b02()
```

Лямбда AST · строки 257–257

```
257 Захват лямбды — [this]
257 Возвращает ViewProperties->Color
```

<a id="sym-666676"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a800c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 258 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a800c02(FLinearColor NewColor)
```

Лямбда AST · строки 258–258

```
258 Захват лямбды — [this]
258 Вызывает UpdateColorSetting(NewColor)
```

<a id="sym-666677"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a800d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 260 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a800d02()
```

Лямбда AST · строки 260–260

```
260 Захват лямбды — [this]
260 Возвращает ViewProperties->Image
```

<a id="sym-666678"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a800e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 261 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a800e02(UTexture2D* NewImage)
```

Лямбда AST · строки 261–261

```
261 Захват лямбды — [this]
261 Вызывает UpdateImageSetting(NewImage)
```

<a id="sym-666679"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a800f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 263 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a800f02()
```

Лямбда AST · строки 263–263

```
263 Захват лямбды — [this]
263 Возвращает ViewProperties->TransparentMaterialColor
```

<a id="sym-666680"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a801002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 264 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a801002(FLinearColor NewColor)
```

Лямбда AST · строки 264–264

```
264 Захват лямбды — [this]
264 Вызывает UpdateColorSetting(NewColor)
```

<a id="sym-666681"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a801102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 266 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a801102()
```

Лямбда AST · строки 266–266

```
266 Захват лямбды — [this]
266 Возвращает ViewProperties->Opacity
```

<a id="sym-666682"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a801202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 267 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a801202(double Opacity)
```

Лямбда AST · строки 267–267

```
267 Захват лямбды — [this]
267 Вызывает UpdateOpacitySetting(Opacity)
```

<a id="sym-666683"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a801302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 269 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a801302()
```

Лямбда AST · строки 269–269

```
269 Захват лямбды — [this]
269 Возвращает ViewProperties->bTwoSided
```

<a id="sym-666684"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a801402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 270 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a801402(bool bOn)
```

Лямбда AST · строки 270–270

```
270 Захват лямбды — [this]
270 Вызывает UpdateTwoSidedSetting(bOn)
```

<a id="sym-666685"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a801502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 272 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a801502()
```

Лямбда AST · строки 272–272

```
272 Захват лямбды — [this]
272 Возвращает SculptProperties->PrimaryBrushType
```

<a id="sym-666686"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a801602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 273 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a801602(EDynamicMeshSculptBrushType NewBrushType)
```

Лямбда AST · строки 273–273

```
273 Захват лямбды — [this]
273 Вызывает UpdateBrushType(NewBrushType)
```

<a id="sym-666687"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a801702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 275 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a801702()
```

Лямбда AST · строки 275–275

```
275 Захват лямбды — [this]
275 Возвращает GizmoProperties->Position
```

<a id="sym-666688"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a801802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 276 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a801802(FVector NewPosition)
```

Лямбда AST · строки 276–276

```
276 Захват лямбды — [this]
276 Вызывает UpdateGizmoFromProperties()
```

<a id="sym-666689"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a801902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 278 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a801902()
```

Лямбда AST · строки 278–278

```
278 Захват лямбды — [this]
278 Возвращает GizmoProperties->Rotation
```

<a id="sym-666690"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a801a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 279 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a801a02(FQuat NewRotation)
```

Лямбда AST · строки 279–279

```
279 Захват лямбды — [this]
279 Вызывает UpdateGizmoFromProperties()
```

<a id="sym-666691"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a801b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 312 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a801b02()
```

Лямбда AST · строки 312–321

```
311 Захват лямбды — [this]
313 Если (BrushProperties->BrushSize.SizeType == EBrushToolSizeType::Adaptive)
315   Возвращает BrushProperties->BrushSize.AdaptiveSize
317 Иначе
319   Возвращает BrushProperties->BrushSize.WorldRadius
```

<a id="sym-666692"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a801c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 323 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a801c02(float NewValue)
```

Лямбда AST · строки 323–337

```
322 Захват лямбды — [this]
324 Если (BrushProperties->BrushSize.SizeType == EBrushToolSizeType::Adaptive)
326   Записывает в BrushProperties->BrushSize.AdaptiveSize значение FMath::Clamp(NewValue, 0.f, 1.f)
328 Иначе
330   Записывает в BrushProperties->BrushSize.WorldRadius значение FMath::Max(NewValue, 0.01f)
333 Ветка препроцессора — #if WITH_EDITOR
334   Объявляет — FPropertyChangedEvent PropertyChangedEvent(UDynamicMeshBrushProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDynamicMeshBrushProperties, BrushSize)));
335   Вызывает BrushProperties->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-666693"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a801d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 339 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a801d02(float Delta)
```

Лямбда AST · строки 339–342

```
338 Захват лямбды — [this]
341 Возвращает Delta * (BrushProperties->BrushSize.SizeType == EBrushToolSizeType::World ? (CameraState.Position - LastBrushPosWorld).Length() : 1.f)
```

<a id="sym-666694"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a801e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 347 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a801e02()
```

Лямбда AST · строки 347–349

```
346 Захват лямбды — [this]
348 Возвращает SculptProperties->PrimaryBrushSpeed
```

<a id="sym-666695"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a801f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 351 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a801f02(float NewValue)
```

Лямбда AST · строки 351–358

```
350 Захват лямбды — [this]
352 Записывает в SculptProperties->PrimaryBrushSpeed значение FMath::Clamp(NewValue, 0.f, 1.f)
354 Ветка препроцессора — #if WITH_EDITOR
355   Объявляет — FPropertyChangedEvent PropertyChangedEvent(UDynamicMeshBrushSculptProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDynamicMeshBrushSculptProperties, PrimaryBrushSpeed)));
356   Вызывает BrushProperties->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-666696"></a>

## UDynamicMeshSculptTool::Setup::__anonda253a802002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 365 · function

```
UDynamicMeshSculptTool::Setup::__anonda253a802002()
```

Лямбда AST · строки 365–368

```
364 Захват лямбды — [this]
366 Вызывает CalculateBrushRadius()
367 Вызывает NotifyOfPropertyChangeByTool(BrushProperties)
```

<a id="sym-666697"></a>

## UDynamicMeshSculptTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 375 · function

```
void UDynamicMeshSculptTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 375–430

```
377 Вызывает LongTransactions.CloseAll(GetToolManager())
379 Если (ShutdownType == EToolShutdownType::Accept && AreAllTargetsValid() == false)
381   Вызывает UE_LOGF(LogTemp, Error, "Tool Target has become Invalid (possibly it has been Force Deleted). Aborting Tool.")
382   Записывает в ShutdownType значение EToolShutdownType::Cancel
385 Вызывает BrushIndicatorMesh->Disconnect()
386 Записывает в BrushIndicatorMesh значение nullptr
388 Вызывает GetToolManager()->GetPairedGizmoManager()->DestroyAllGizmosByOwner(this)
389 Записывает в BrushIndicator значение nullptr
390 Вызывает GetToolManager()->GetPairedGizmoManager()->DeregisterGizmoType(BrushIndicatorGizmoType)
392 Если (DynamicMeshComponent != nullptr)
394   Вызывает DynamicMeshComponent->OnMeshChanged.Remove(OnDynamicMeshComponentChangedHandle)
396   Вызывает UE::ToolTarget::ShowSourceObject(Target)
398   Если (ShutdownType == EToolShutdownType::Accept)
401     Вызывает DynamicMeshComponent->ApplyTransform(InitialTargetTransform, true)
404     Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("SculptMeshToolTransactionName", "Sculpt Mesh"))
405     Вызывает DynamicMeshComponent->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { UE::ToolTarget::CommitDynamicMeshUpdate(Target, ReadMesh, bHaveRemeshed); })
409     Вызывает GetToolManager()->EndUndoTransaction()
412   Вызывает DynamicMeshComponent->UnregisterComponent()
413   Вызывает DynamicMeshComponent->DestroyComponent()
414   Записывает в DynamicMeshComponent значение nullptr
417 Если (PreviewMeshActor != nullptr)
419   Вызывает PreviewMeshActor->Destroy()
420   Записывает в PreviewMeshActor значение nullptr
423 Вызывает BrushProperties->SaveProperties(this)
424 Вызывает SculptProperties->SaveProperties(this)
425 Вызывает KelvinBrushProperties->SaveProperties(this)
426 Вызывает ViewProperties->SaveProperties(this)
427 Вызывает GizmoProperties->SaveProperties(this)
428 Вызывает SculptMaxBrushProperties->SaveProperties(this)
429 Вызывает RemeshProperties->SaveProperties(this)
```

<a id="sym-666698"></a>

## UDynamicMeshSculptTool::Shutdown::__anonda253a802102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 406 · function

```
UDynamicMeshSculptTool::Shutdown::__anonda253a802102(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 406–408

```
405 Захват лямбды — [&]
407 Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, ReadMesh, bHaveRemeshed)
```

<a id="sym-666699"></a>

## UDynamicMeshSculptTool::OnDynamicMeshComponentChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 432 · function

```
void UDynamicMeshSculptTool::OnDynamicMeshComponentChanged()
```

AST · строки 432–436

```
434 Записывает в bNormalUpdatePending значение true
435 Записывает в bTargetDirty значение true
```

<a id="sym-666700"></a>

## UDynamicMeshSculptTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 438 · function

```
void UDynamicMeshSculptTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

Передаёт управление CalculateBrushRadius без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 438–441

```
440 Вызывает CalculateBrushRadius()
```

<a id="sym-666701"></a>

## UDynamicMeshSculptTool::GetWorldSpaceFocusBox

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 444 · function

```
FBox UDynamicMeshSculptTool::GetWorldSpaceFocusBox()
```

AST · строки 444–453

```
446 Если (LastBrushTriangleID == INDEX_NONE)
448   Возвращает Super::GetWorldSpaceFocusBox()
450 Объявляет — FVector Center = LastBrushPosWorld;
451 Объявляет — double Size = CurrentBrushRadius;
452 Возвращает FBox(Center - FVector(Size), Center + FVector(Size))
```

<a id="sym-666702"></a>

## UDynamicMeshSculptTool::HitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 456 · function

```
bool UDynamicMeshSculptTool::HitTest(const FRay & Ray,FHitResult & OutHit)
```

AST · строки 456–478

```
458 Объявляет — FRay3d LocalRay(CurTargetTransform.InverseTransformPosition((FVector3d)Ray.Origin), CurTargetTransform.InverseTransformVector((FVector3d)Ray.Direction));
460 Вызывает UE::Geometry::Normalize(LocalRay.Direction)
461 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
463 Объявляет — int HitTID = FindHitSculptMeshTriangle(LocalRay);
464 Если (HitTID != IndexConstants::InvalidID)
466   Объявляет — FTriangle3d Triangle;
467   Вызывает Mesh->GetTriVertices(HitTID, Triangle.V[0], Triangle.V[1], Triangle.V[2])
468   Объявляет — FIntrRay3Triangle3d Query(LocalRay, Triangle);
469   Вызывает Query.Find()
471   Записывает в OutHit.FaceIndex значение HitTID
472   Записывает в OutHit.Distance значение Query.RayParameter
473   Записывает в OutHit.Normal значение (FVector)CurTargetTransform.TransformNormal(Mesh->GetTriNormal(HitTID))
474   Записывает в OutHit.ImpactPoint значение (FVector)CurTargetTransform.TransformPosition(LocalRay.PointAt(Query.RayParameter))
475   Возвращает true
477 Возвращает false
```

<a id="sym-666703"></a>

## UDynamicMeshSculptTool::OnBeginDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 480 · function

```
void UDynamicMeshSculptTool::OnBeginDrag(const FRay & Ray)
```

AST · строки 480–518

```
482 Записывает в bSmoothing значение GetShiftToggle()
483 Записывает в bInvert значение GetCtrlToggle()
485 Объявляет — FHitResult OutHit;
486 Если (HitTest(Ray, OutHit))
488   Записывает в BrushStartCenterWorld значение (FVector3d)Ray.PointAt(OutHit.Distance) + (double)BrushProperties->Depth*CurrentBrushRadius*(FVector3d)Ray.Direction
490   Записывает в bInDrag значение true
492   Записывает в ActiveDragPlane значение FFrame3d(BrushStartCenterWorld, -(FVector3d)Ray.Direction)
493   Вызывает ActiveDragPlane.RayPlaneIntersection((FVector3d)Ray.Origin, (FVector3d)Ray.Direction, 2, LastHitPosWorld)
495   Записывает в LastBrushPosWorld значение LastHitPosWorld
496   Записывает в LastBrushPosNormalWorld значение ActiveDragPlane.Z()
497   Записывает в LastBrushPosLocal значение CurTargetTransform.InverseTransformPosition(LastHitPosWorld)
498   Записывает в LastSmoothBrushPosLocal значение LastBrushPosLocal
500   Вызывает BeginChange(bEnableRemeshing == false)
502   Вызывает UpdateROI(LastBrushPosLocal)
504   Если (SculptProperties->PrimaryBrushType == EDynamicMeshSculptBrushType::Plane)
506     Записывает в ActiveFixedBrushPlane значение ComputeROIBrushPlane(LastBrushPosLocal, false, false)
508   Иначе
508     Если (SculptProperties->PrimaryBrushType == EDynamicMeshSculptBrushType::PlaneViewAligned)
510       Вызывает AlignBrushToView()
511       Записывает в ActiveFixedBrushPlane значение ComputeROIBrushPlane(LastBrushPosLocal, false, true)
515   Записывает в PendingStampRay значение Ray
516   Записывает в bStampPending значение true
```

<a id="sym-666704"></a>

## UDynamicMeshSculptTool::UpdateROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 521 · function

```
void UDynamicMeshSculptTool::UpdateROI(const FVector3d & BrushPos)
```

AST · строки 521–581

```
523 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_UpdateROI)
525 Объявляет — float RadiusSqr = CurrentBrushRadius * CurrentBrushRadius;
527 Объявляет — FAxisAlignedBox3d BrushBox( BrushPos - CurrentBrushRadius * FVector3d::One(), BrushPos + CurrentBrushRadius * FVector3d::One());
531 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
532 Объявляет — FDynamicMeshOctree3* Octree = DynamicMeshComponent->GetOctree();
535 Вызывает UpdateROITriBuffer.Reset()
537 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_UpdateROI_1RangeQuery)
538 Вызывает Octree->ParallelRangeQuery(BrushBox, UpdateROITriBuffer)
542 Вызывает VertexROIBuilder.Initialize(Mesh->MaxVertexID())
544 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_UpdateROI_2Collect)
545 Перебор — for (int32 TriIdx : UpdateROITriBuffer)
547   Объявляет — FIndex3i TriV = Mesh->GetTriangle(TriIdx);
548   Цикл — for (int j = 0; j < 3; ++j)
550     Если (VertexROIBuilder.Contains(TriV[j]) == false)
553       Объявляет — FVector3d Position = Mesh->GetVertex(TriV[j]);
554       Если (DistanceSquared(BrushPos, Position) < RadiusSqr)
556         Вызывает VertexROIBuilder.Add(TriV[j])
561 Вызывает VertexROI.Reset()
562 Вызывает VertexROIBuilder.SwapValuesWith(VertexROI)
567 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_UpdateROI_3TriangleROI)
568 Вызывает TriangleROIBuilder.Initialize(Mesh->MaxTriangleID())
569 Перебор — for (int32 vid : VertexROI)
571   Вызывает Mesh->EnumerateVertexEdges(vid, [&](int32 eid) { FDynamicMesh3::FEdge Edge = Mesh->GetEdge(eid); TriangleROIBuilder.Add(Edge.Tri.A); if (Edge.Tri.B != IndexConstants::InvalidID) TriangleROIBuilder.Add(Edge.Tri.B); })
578 Вызывает TriangleROI.Reset()
579 Вызывает TriangleROIBuilder.Collect(TriangleROI)
```

<a id="sym-666705"></a>

## UDynamicMeshSculptTool::UpdateROI::__anonda253a802202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 572 · function

```
UDynamicMeshSculptTool::UpdateROI::__anonda253a802202(int32 eid)
```

Лямбда AST · строки 572–576

```
571 Захват лямбды — [&]
573 Объявляет — FDynamicMesh3::FEdge Edge = Mesh->GetEdge(eid);
574 Вызывает TriangleROIBuilder.Add(Edge.Tri.A)
575 Если (Edge.Tri.B != IndexConstants::InvalidID)
575   Вызывает TriangleROIBuilder.Add(Edge.Tri.B)
```

<a id="sym-666706"></a>

## UDynamicMeshSculptTool::OnUpdateDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 583 · function

```
void UDynamicMeshSculptTool::OnUpdateDrag(const FRay & WorldRay)
```

AST · строки 583–590

```
585 Если (bInDrag)
587   Записывает в PendingStampRay значение WorldRay
588   Записывает в bStampPending значение true
```

<a id="sym-666707"></a>

## UDynamicMeshSculptTool::CalculateBrushRadius

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 592 · function

```
void UDynamicMeshSculptTool::CalculateBrushRadius()
```

AST · строки 592–595

```
594 Записывает в CurrentBrushRadius значение BrushProperties->BrushSize.GetWorldRadius()
```

<a id="sym-666708"></a>

## UDynamicMeshSculptTool::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 597 · function

```
void UDynamicMeshSculptTool::ApplyStamp(const FRay & WorldRay)
```

AST · строки 597–720

```
599 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_ApplyStamp)
601 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
602 Объявляет — FDynamicMeshOctree3* Octree = DynamicMeshComponent->GetOctree();
605 Операция — StampTimestamp++
606 Если (LastStampType != PendingStampType)
608   Если (BrushTypeHistoryIndex != BrushTypeHistory.Num() - 1)
610     Если (LastStampType != EDynamicMeshSculptBrushType::LastValue)
612       Вызывает BrushTypeHistory.Add(LastStampType)
614     Записывает в BrushTypeHistoryIndex значение BrushTypeHistory.Num()-1
616   Записывает в LastStampType значение PendingStampType
617   Если (BrushTypeHistory.Num() == 0 || BrushTypeHistory[BrushTypeHistory.Num()-1] != PendingStampType)
619     Вызывает BrushTypeHistory.Add(PendingStampType)
620     Записывает в BrushTypeHistoryIndex значение BrushTypeHistory.Num() - 1
624 Вызывает CalculateBrushRadius()
626 Объявляет — TFuture<void> DirtyOctreeFuture = Async(DynamicSculptToolAsyncExecTarget, [&]() { TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_ApplyStamp_DirtyOctree); Octree->NotifyPendingModification(TriangleROI); });
632 Объявляет — TFuture<void> SaveROIFuture = Async(DynamicSculptToolAsyncExecTarget, [&]() { TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_ApplyStamp_SaveActiveROI); SaveActiveROI(); });
643 Объявляет — EDynamicMeshSculptBrushType ApplyBrushType = (bSmoothing) ? EDynamicMeshSculptBrushType::Smooth : SculptProperties->PrimaryBrushType;
646 Объявляет — bool bBrushApplied = false;
647 Выбор ветви — switch (ApplyBrushType)
649   Ветка EDynamicMeshSculptBrushType::Offset
650     Записывает в bBrushApplied значение ApplyOffsetBrush(WorldRay, false)
651     Выходит из ближайшего цикла или switch — break;
652   Ветка EDynamicMeshSculptBrushType::SculptView
653     Записывает в bBrushApplied значение ApplyOffsetBrush(WorldRay, true)
654     Выходит из ближайшего цикла или switch — break;
655   Ветка EDynamicMeshSculptBrushType::SculptMax
656     Записывает в bBrushApplied значение ApplySculptMaxBrush(WorldRay)
657     Выходит из ближайшего цикла или switch — break;
658   Ветка EDynamicMeshSculptBrushType::Move
659     Записывает в bBrushApplied значение ApplyMoveBrush(WorldRay)
660     Выходит из ближайшего цикла или switch — break;
661   Ветка EDynamicMeshSculptBrushType::PullKelvin
662     Записывает в bBrushApplied значение ApplyPullKelvinBrush(WorldRay)
663     Выходит из ближайшего цикла или switch — break;
664   Ветка EDynamicMeshSculptBrushType::PullSharpKelvin
665     Записывает в bBrushApplied значение ApplyPullSharpKelvinBrush(WorldRay)
666     Выходит из ближайшего цикла или switch — break;
667   Ветка EDynamicMeshSculptBrushType::Smooth
668     Записывает в bBrushApplied значение ApplySmoothBrush(WorldRay)
669     Выходит из ближайшего цикла или switch — break;
670   Ветка EDynamicMeshSculptBrushType::Pinch
671     Записывает в bBrushApplied значение ApplyPinchBrush(WorldRay)
672     Выходит из ближайшего цикла или switch — break;
673   Ветка EDynamicMeshSculptBrushType::TwistKelvin
674     Записывает в bBrushApplied значение ApplyTwistKelvinBrush(WorldRay)
675     Выходит из ближайшего цикла или switch — break;
676   Ветка EDynamicMeshSculptBrushType::Inflate
677     Записывает в bBrushApplied значение ApplyInflateBrush(WorldRay)
678     Выходит из ближайшего цикла или switch — break;
679   Ветка EDynamicMeshSculptBrushType::ScaleKelvin
680     Записывает в bBrushApplied значение ApplyScaleKelvinBrush(WorldRay)
681     Выходит из ближайшего цикла или switch — break;
682   Ветка EDynamicMeshSculptBrushType::Flatten
683     Записывает в bBrushApplied значение ApplyFlattenBrush(WorldRay)
684     Выходит из ближайшего цикла или switch — break;
685   Ветка EDynamicMeshSculptBrushType::Plane
686     Записывает в bBrushApplied значение ApplyPlaneBrush(WorldRay)
687     Выходит из ближайшего цикла или switch — break;
688   Ветка EDynamicMeshSculptBrushType::PlaneViewAligned
689     Записывает в bBrushApplied значение ApplyPlaneBrush(WorldRay)
690     Выходит из ближайшего цикла или switch — break;
691   Ветка EDynamicMeshSculptBrushType::FixedPlane
692     Записывает в bBrushApplied значение ApplyFixedPlaneBrush(WorldRay)
693     Выходит из ближайшего цикла или switch — break;
694   Ветка EDynamicMeshSculptBrushType::Resample
695     Записывает в bBrushApplied значение ApplyResampleBrush(WorldRay)
696     Выходит из ближайшего цикла или switch — break;
697   Ветка EDynamicMeshSculptBrushType::LastValue
698     Выходит из ближайшего цикла или switch — break;
702 Вызывает SaveROIFuture.Wait()
703 Вызывает DirtyOctreeFuture.Wait()
706 Объявляет — TFuture<void> OctreeRemoveFuture = Async(DynamicSculptToolAsyncExecTarget, [&]() { TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_ApplyStamp_OctreeRemove); Octree->RemoveTriangles(TriangleROI, false); // already marked dirty above });
713 Если (bBrushApplied)
715   Вызывает SyncMeshWithPositionBuffer(Mesh)
719 Вызывает OctreeRemoveFuture.Wait()
```

<a id="sym-666709"></a>

## UDynamicMeshSculptTool::ApplyStamp::__anonda253a802302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 627 · function

```
UDynamicMeshSculptTool::ApplyStamp::__anonda253a802302()
```

Лямбда AST · строки 627–630

```
626 Захват лямбды — [&]
628 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_ApplyStamp_DirtyOctree)
629 Вызывает Octree->NotifyPendingModification(TriangleROI)
```

<a id="sym-666710"></a>

## UDynamicMeshSculptTool::ApplyStamp::__anonda253a802402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 633 · function

```
UDynamicMeshSculptTool::ApplyStamp::__anonda253a802402()
```

Лямбда AST · строки 633–636

```
632 Захват лямбды — [&]
634 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_ApplyStamp_SaveActiveROI)
635 Вызывает SaveActiveROI()
```

<a id="sym-666711"></a>

## UDynamicMeshSculptTool::ApplyStamp::__anonda253a802502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 707 · function

```
UDynamicMeshSculptTool::ApplyStamp::__anonda253a802502()
```

Лямбда AST · строки 707–710

```
706 Захват лямбды — [&]
708 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_ApplyStamp_OctreeRemove)
709 Вызывает Octree->RemoveTriangles(TriangleROI, false)
```

<a id="sym-666712"></a>

## UDynamicMeshSculptTool::CalculateBrushFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 722 · function

```
double UDynamicMeshSculptTool::CalculateBrushFalloff(double Distance)
```

AST · строки 722–734

```
724 Объявляет — double f = FMathd::Clamp(1.0 - BrushProperties->BrushFalloffAmount, 0.0, 1.0);
725 Объявляет — double d = Distance / CurrentBrushRadius;
726 Объявляет — double w = 1;
727 Если (d > f)
729   Записывает в d значение FMathd::Clamp((d - f) / (1.0 - f), 0.0, 1.0)
730   Записывает в w значение (1.0 - d * d)
731   Записывает в w значение w * w * w
733 Возвращает w
```

<a id="sym-666713"></a>

## UDynamicMeshSculptTool::SyncMeshWithPositionBuffer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 738 · function

```
void UDynamicMeshSculptTool::SyncMeshWithPositionBuffer(FDynamicMesh3 * Mesh)
```

AST · строки 738–760

```
740 Объявляет — const int NumV = ROIPositionBuffer.Num();
741 Вызывает checkSlow(VertexROI.Num() <= NumV)
744 Если (ActiveVertexChange != nullptr)
746   Цикл — for (int k = 0; k < NumV; ++k)
748     Объявляет — int VertIdx = VertexROI[k];
749     Вызывает ActiveVertexChange->UpdateVertex(VertIdx, Mesh->GetVertex(VertIdx), ROIPositionBuffer[k])
753 Вызывает ParallelFor(NumV, [&](int32 k) { int VertIdx = VertexROI[k]; const FVector3d& NewPos = ROIPositionBuffer[k]; Mesh->SetVertex(VertIdx, NewPos, false); })
759 Вызывает Mesh->UpdateChangeStamps(true, false)
```

<a id="sym-666714"></a>

## UDynamicMeshSculptTool::SyncMeshWithPositionBuffer::__anonda253a802602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 754 · function

```
UDynamicMeshSculptTool::SyncMeshWithPositionBuffer::__anonda253a802602(int32 k)
```

Лямбда AST · строки 754–758

```
753 Захват лямбды — [&]
755 Объявляет — int VertIdx = VertexROI[k];
756 Объявляет — const FVector3d& NewPos = ROIPositionBuffer[k];
757 Вызывает Mesh->SetVertex(VertIdx, NewPos, false)
```

<a id="sym-666715"></a>

## UDynamicMeshSculptTool::ApplySmoothBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 762 · function

```
bool UDynamicMeshSculptTool::ApplySmoothBrush(const FRay & WorldRay)
```

AST · строки 762–795

```
764 Объявляет — bool bHit = UpdateBrushPositionOnSculptMesh(WorldRay, true);
765 Если (bHit == false)
767   Возвращает false
770 Объявляет — FVector3d NewBrushPosLocal = CurTargetTransform.InverseTransformPosition(LastBrushPosWorld);
772 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
773 Объявляет — int NumV = VertexROI.Num();
774 Вызывает ROIPositionBuffer.SetNum(NumV, EAllowShrinking::No)
776 Вызывает ParallelFor(NumV, [this, Mesh, NewBrushPosLocal](int k) { int VertIdx = VertexROI[k]; FVector3d OrigPos = Mesh->GetVertex(VertIdx); double Falloff = CalculateBrushFalloff(Distance(OrigPos, NewBrushPosLocal)); FVector3d SmoothedPos = (SculptProperties->bPreserveUVFlow) ? FMeshWeights::CotanCentroidSafe(*Mesh, VertIdx, 10.0) : FMeshWeights::UniformCentroid(*Mesh, VertIdx); FVector3d NewPos = UE::Geometry::Lerp(OrigPos, SmoothedPos, Falloff*SculptProperties->SmoothBrushSpeed); ROIPositionBuffer[k] = NewPos; })
792 Вызывает ScheduleRemeshPass()
793 Записывает в LastBrushPosLocal значение NewBrushPosLocal
794 Возвращает true
```

<a id="sym-666716"></a>

## UDynamicMeshSculptTool::ApplySmoothBrush::__anonda253a802702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 777 · function

```
UDynamicMeshSculptTool::ApplySmoothBrush::__anonda253a802702(int k)
```

Лямбда AST · строки 777–790

```
776 Захват лямбды — [this, Mesh, NewBrushPosLocal]
778 Объявляет — int VertIdx = VertexROI[k];
780 Объявляет — FVector3d OrigPos = Mesh->GetVertex(VertIdx);
782 Объявляет — double Falloff = CalculateBrushFalloff(Distance(OrigPos, NewBrushPosLocal));
784 Объявляет — FVector3d SmoothedPos = (SculptProperties->bPreserveUVFlow) ? FMeshWeights::CotanCentroidSafe(*Mesh, VertIdx, 10.0) : FMeshWeights::UniformCentroid(*Mesh, VertIdx);
787 Объявляет — FVector3d NewPos = UE::Geometry::Lerp(OrigPos, SmoothedPos, Falloff*SculptProperties->SmoothBrushSpeed);
789 Записывает в ROIPositionBuffer[k] значение NewPos
```

<a id="sym-666717"></a>

## UDynamicMeshSculptTool::ApplyMoveBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 797 · function

```
bool UDynamicMeshSculptTool::ApplyMoveBrush(const FRay & WorldRay)
```

AST · строки 797–832

```
799 Вызывает UpdateBrushPositionOnActivePlane(WorldRay)
801 Объявляет — FVector3d NewBrushPosLocal = CurTargetTransform.InverseTransformPosition(LastBrushPosWorld);
802 Объявляет — FVector3d MoveVec = NewBrushPosLocal - LastBrushPosLocal;
804 Если (MoveVec.SquaredLength() <= 0)
806   Записывает в LastBrushPosLocal значение NewBrushPosLocal
807   Возвращает false
810 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
811 Объявляет — int NumV = VertexROI.Num();
812 Вызывает ROIPositionBuffer.SetNum(NumV, EAllowShrinking::No)
814 Вызывает ParallelFor(NumV, [this, Mesh, NewBrushPosLocal, MoveVec](int k) { int VertIdx = VertexROI[k]; FVector3d OrigPos = Mesh->GetVertex(VertIdx); double PrevDist = (OrigPos - LastBrushPosLocal).Length(); double NewDist = (OrigPos - NewBrushPosLocal).Length(); double UseDist = FMath::Min(PrevDist, NewDist); double Falloff = CalculateBrushFalloff(UseDist) * ActivePressure; FVector3d NewPos = OrigPos + Falloff * MoveVec; ROIPositionBuffer[k] = NewPos; })
829 Вызывает ScheduleRemeshPass()
830 Записывает в LastBrushPosLocal значение NewBrushPosLocal
831 Возвращает true
```

<a id="sym-666718"></a>

## UDynamicMeshSculptTool::ApplyMoveBrush::__anonda253a802802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 815 · function

```
UDynamicMeshSculptTool::ApplyMoveBrush::__anonda253a802802(int k)
```

Лямбда AST · строки 815–827

```
814 Захват лямбды — [this, Mesh, NewBrushPosLocal, MoveVec]
816 Объявляет — int VertIdx = VertexROI[k];
817 Объявляет — FVector3d OrigPos = Mesh->GetVertex(VertIdx);
819 Объявляет — double PrevDist = (OrigPos - LastBrushPosLocal).Length();
820 Объявляет — double NewDist = (OrigPos - NewBrushPosLocal).Length();
821 Объявляет — double UseDist = FMath::Min(PrevDist, NewDist);
823 Объявляет — double Falloff = CalculateBrushFalloff(UseDist) * ActivePressure;
825 Объявляет — FVector3d NewPos = OrigPos + Falloff * MoveVec;
826 Записывает в ROIPositionBuffer[k] значение NewPos
```

<a id="sym-666719"></a>

## UDynamicMeshSculptTool::ApplyOffsetBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 834 · function

```
bool UDynamicMeshSculptTool::ApplyOffsetBrush(const FRay & WorldRay,bool bUseViewDirection)
```

AST · строки 834–875

```
836 Вызывает UpdateBrushPositionOnTargetMesh(WorldRay, bUseViewDirection)
837 Если (bUseViewDirection)
839   Вызывает AlignBrushToView()
842 Объявляет — FVector3d NewBrushPosLocal = CurTargetTransform.InverseTransformPosition(LastBrushPosWorld);
843 Объявляет — FVector3d LocalNormal = CurTargetTransform.InverseTransformNormal(LastBrushPosNormalWorld);
845 Объявляет — double Direction = (bInvert) ? -1.0 : 1.0;
846 Объявляет — double UseSpeed = 0.5 * Direction * FMathd::Sqrt(CurrentBrushRadius) * (SculptProperties->PrimaryBrushSpeed) * ActivePressure;
847 Объявляет — double MaxOffset = CurrentBrushRadius;
849 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
850 Объявляет — int NumV = VertexROI.Num();
851 Вызывает ROIPositionBuffer.SetNum(NumV, EAllowShrinking::No)
853 Вызывает ParallelFor(NumV, [&](int k) { int VertIdx = VertexROI[k]; FVector3d OrigPos = Mesh->GetVertex(VertIdx); FVector3d BasePos, BaseNormal; if (GetTargetMeshNearest(OrigPos, (double)(4 * CurrentBrushRadius), BasePos, BaseNormal) == false) { ROIPositionBuffer[k] = OrigPos; } else { FVector3d MoveVec = (bUseViewDirection) ? (UseSpeed*LocalNormal) : (UseSpeed*BaseNormal); double Falloff = CalculateBrushFalloff(Distance(OrigPos, NewBrushPosLocal)); FVector3d NewPos = OrigPos + Falloff * MoveVec; ROIPositionBuffer[k] = NewPos; } })
872 Вызывает ScheduleRemeshPass()
873 Записывает в LastBrushPosLocal значение NewBrushPosLocal
874 Возвращает true
```

<a id="sym-666720"></a>

## UDynamicMeshSculptTool::ApplyOffsetBrush::__anonda253a802902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 854 · function

```
UDynamicMeshSculptTool::ApplyOffsetBrush::__anonda253a802902(int k)
```

Лямбда AST · строки 854–870

```
853 Захват лямбды — [&]
855 Объявляет — int VertIdx = VertexROI[k];
856 Объявляет — FVector3d OrigPos = Mesh->GetVertex(VertIdx);
858 Объявляет — FVector3d BasePos, BaseNormal;
859 Если (GetTargetMeshNearest(OrigPos, (double)(4 * CurrentBrushRadius), BasePos, BaseNormal) == false)
861   Записывает в ROIPositionBuffer[k] значение OrigPos
863 Иначе
865   Объявляет — FVector3d MoveVec = (bUseViewDirection) ? (UseSpeed*LocalNormal) : (UseSpeed*BaseNormal);
866   Объявляет — double Falloff = CalculateBrushFalloff(Distance(OrigPos, NewBrushPosLocal));
867   Объявляет — FVector3d NewPos = OrigPos + Falloff * MoveVec;
868   Записывает в ROIPositionBuffer[k] значение NewPos
```

<a id="sym-666721"></a>

## UDynamicMeshSculptTool::ApplySculptMaxBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 877 · function

```
bool UDynamicMeshSculptTool::ApplySculptMaxBrush(const FRay & WorldRay)
```

AST · строки 877–926

```
879 Вызывает UpdateBrushPositionOnTargetMesh(WorldRay, true)
880 Объявляет — FVector3d NewBrushPosLocal = CurTargetTransform.InverseTransformPosition(LastBrushPosWorld);
882 Объявляет — double Direction = (bInvert) ? -1.0 : 1.0;
883 Объявляет — double UseSpeed = Direction * FMathd::Sqrt(CurrentBrushRadius) * (SculptProperties->PrimaryBrushSpeed) * ActivePressure;
885 Объявляет — double MaxOffset = CurrentBrushRadius * SculptMaxBrushProperties->MaxHeight;
886 Если (SculptMaxBrushProperties->bFreezeCurrentHeight && SculptMaxFixedHeight >= 0)
888   Записывает в MaxOffset значение SculptMaxFixedHeight
890 Записывает в SculptMaxFixedHeight значение MaxOffset
892 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
893 Объявляет — int NumV = VertexROI.Num();
894 Вызывает ROIPositionBuffer.SetNum(NumV, EAllowShrinking::No)
896 Вызывает ParallelFor(NumV, [this, Mesh, NewBrushPosLocal, UseSpeed, MaxOffset](int k) { int VertIdx = VertexROI[k]; FVector3d OrigPos = Mesh->GetVertex(VertIdx); FVector3d BasePos, BaseNormal; if (GetTargetMeshNearest(OrigPos, (double)(2 * CurrentBrushRadius), BasePos, BaseNormal) == false) { ROIPositionBuffer[k] = OrigPos; } else { FVector3d MoveVec = UseSpeed * BaseNormal; double Falloff = CalculateBrushFalloff(Distance(OrigPos, NewBrushPosLocal)); FVector3d NewPos = OrigPos + Falloff * MoveVec; FVector3d DeltaPos = NewPos - BasePos; if (DeltaPos.SquaredLength() > MaxOffset*MaxOffset) { UE::Geometry::Normalize(DeltaPos); NewPos = BasePos + MaxOffset * DeltaPos; } ROIPositionBuffer[k] = NewPos; } })
923 Вызывает ScheduleRemeshPass()
924 Записывает в LastBrushPosLocal значение NewBrushPosLocal
925 Возвращает true
```

<a id="sym-666722"></a>

## UDynamicMeshSculptTool::ApplySculptMaxBrush::__anonda253a802a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 897 · function

```
UDynamicMeshSculptTool::ApplySculptMaxBrush::__anonda253a802a02(int k)
```

Лямбда AST · строки 897–921

```
896 Захват лямбды — [this, Mesh, NewBrushPosLocal, UseSpeed, MaxOffset]
898 Объявляет — int VertIdx = VertexROI[k];
900 Объявляет — FVector3d OrigPos = Mesh->GetVertex(VertIdx);
902 Объявляет — FVector3d BasePos, BaseNormal;
903 Если (GetTargetMeshNearest(OrigPos, (double)(2 * CurrentBrushRadius), BasePos, BaseNormal) == false)
905   Записывает в ROIPositionBuffer[k] значение OrigPos
907 Иначе
909   Объявляет — FVector3d MoveVec = UseSpeed * BaseNormal;
910   Объявляет — double Falloff = CalculateBrushFalloff(Distance(OrigPos, NewBrushPosLocal));
911   Объявляет — FVector3d NewPos = OrigPos + Falloff * MoveVec;
913   Объявляет — FVector3d DeltaPos = NewPos - BasePos;
914   Если (DeltaPos.SquaredLength() > MaxOffset*MaxOffset)
916     Вызывает UE::Geometry::Normalize(DeltaPos)
917     Записывает в NewPos значение BasePos + MaxOffset * DeltaPos
919   Записывает в ROIPositionBuffer[k] значение NewPos
```

<a id="sym-666723"></a>

## UDynamicMeshSculptTool::ApplyPinchBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 928 · function

```
bool UDynamicMeshSculptTool::ApplyPinchBrush(const FRay & WorldRay)
```

AST · строки 928–978

```
930 Вызывает UpdateBrushPositionOnTargetMesh(WorldRay, true)
931 Объявляет — FVector3d NewBrushPosLocal = CurTargetTransform.InverseTransformPosition(LastBrushPosWorld);
932 Объявляет — FVector3d BrushNormalLocal = CurTargetTransform.InverseTransformNormal(LastBrushPosNormalWorld);
933 Объявляет — FVector3d OffsetBrushPosLocal = NewBrushPosLocal - BrushProperties->Depth * CurrentBrushRadius * BrushNormalLocal;
936 Объявляет — FVector3d NewSmoothBrushPosLocal = (0.75f)*LastSmoothBrushPosLocal + (0.25f)*NewBrushPosLocal;
938 Объявляет — double Direction = (bInvert) ? -1.0 : 1.0;
939 Объявляет — double UseSpeed = Direction * FMathd::Sqrt(CurrentBrushRadius) * (SculptProperties->PrimaryBrushSpeed*0.05) * ActivePressure;
941 Объявляет — FVector3d MotionVec = NewSmoothBrushPosLocal - LastSmoothBrushPosLocal;
942 Объявляет — bool bHaveMotion = (MotionVec.Length() > FMathf::ZeroTolerance);
943 Вызывает UE::Geometry::Normalize(MotionVec)
944 Объявляет — FLine3d MoveLine(LastSmoothBrushPosLocal, MotionVec);
946 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
947 Объявляет — int NumV = VertexROI.Num();
948 Вызывает ROIPositionBuffer.SetNum(NumV, EAllowShrinking::No)
950 Вызывает ParallelFor(NumV, [this, Mesh, NewBrushPosLocal, OffsetBrushPosLocal, bHaveMotion, MotionVec, UseSpeed](int k) { int VertIdx = VertexROI[k]; FVector3d OrigPos = Mesh->GetVertex(VertIdx); FVector3d Delta = OffsetBrushPosLocal - OrigPos; FVector3d MoveVec = UseSpeed * Delta; // pinch uses 1/x falloff, shifted so that double Dist = Distance(OrigPos, NewBrushPosLocal); double NormalizedDistance = Dist / CurrentBrushRadius + FMathf::ZeroTolerance; double Falloff = (1.0/NormalizedDistance) - 1.0; Falloff = FMathd::Clamp(Falloff, 0.0, 1.0); if (bHaveMotion && Falloff < 0.8f) { double AnglePower = 1.0 - FMathd::Abs(UE::Geometry::Normalized(MoveVec).Dot(MotionVec)); Falloff *= AnglePower; } FVector3d NewPos = OrigPos + Falloff * MoveVec; ROIPositionBuffer[k] = NewPos; })
974 Вызывает ScheduleRemeshPass()
975 Записывает в LastBrushPosLocal значение NewBrushPosLocal
976 Записывает в LastSmoothBrushPosLocal значение NewSmoothBrushPosLocal
977 Возвращает true
```

<a id="sym-666724"></a>

## UDynamicMeshSculptTool::ApplyPinchBrush::__anonda253a802b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 951 · function

```
UDynamicMeshSculptTool::ApplyPinchBrush::__anonda253a802b02(int k)
```

Лямбда AST · строки 951–972

```
950 Захват лямбды — [this, Mesh, NewBrushPosLocal, OffsetBrushPosLocal, bHaveMotion, MotionVec, UseSpeed]
952 Объявляет — int VertIdx = VertexROI[k];
953 Объявляет — FVector3d OrigPos = Mesh->GetVertex(VertIdx);
954 Объявляет — FVector3d Delta = OffsetBrushPosLocal - OrigPos;
956 Объявляет — FVector3d MoveVec = UseSpeed * Delta;
959 Объявляет — double Dist = Distance(OrigPos, NewBrushPosLocal);
960 Объявляет — double NormalizedDistance = Dist / CurrentBrushRadius + FMathf::ZeroTolerance;
961 Объявляет — double Falloff = (1.0/NormalizedDistance) - 1.0;
962 Записывает в Falloff значение FMathd::Clamp(Falloff, 0.0, 1.0)
964 Если (bHaveMotion && Falloff < 0.8f)
966   Объявляет — double AnglePower = 1.0 - FMathd::Abs(UE::Geometry::Normalized(MoveVec).Dot(MotionVec));
967   Обновляет Falloff операцией *= с AnglePower
970 Объявляет — FVector3d NewPos = OrigPos + Falloff * MoveVec;
971 Записывает в ROIPositionBuffer[k] значение NewPos
```

<a id="sym-666725"></a>

## UDynamicMeshSculptTool::ComputeROIBrushPlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 980 · function

```
FFrame3d UDynamicMeshSculptTool::ComputeROIBrushPlane(const FVector3d & BrushCenter,bool bIgnoreDepth,bool bViewAligned)
```

AST · строки 980–1010

```
982 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
983 Объявляет — FVector3d AverageNormal(0, 0, 0);
984 Объявляет — FVector3d AveragePos(0, 0, 0);
985 Объявляет — double WeightSum = 0;
986 Перебор — for (int TriID : TriangleROI)
988   Объявляет — FVector3d Centroid = Mesh->GetTriCentroid(TriID);
989   Объявляет — double Weight = CalculateBrushFalloff(Distance(BrushCenter, Centroid));
991   Обновляет AverageNormal операцией += с Weight * Mesh->GetTriNormal(TriID)
992   Обновляет AveragePos операцией += с Weight * Centroid
993   Обновляет WeightSum операцией += с Weight
995 Вызывает UE::Geometry::Normalize(AverageNormal)
996 Обновляет AveragePos операцией /= с WeightSum
998 Если (bViewAligned)
1000   Записывает в AverageNormal значение -(FVector3d)CameraState.Forward()
1003 Объявляет — FFrame3d Result = FFrame3d(AveragePos, AverageNormal);
1004 Если (bIgnoreDepth == false)
1006   Обновляет Result.Origin операцией -= с BrushProperties->Depth * CurrentBrushRadius * Result.Z()
1009 Возвращает Result
```

<a id="sym-666726"></a>

## UDynamicMeshSculptTool::ApplyPlaneBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1012 · function

```
bool UDynamicMeshSculptTool::ApplyPlaneBrush(const FRay & WorldRay)
```

AST · строки 1012–1051

```
1014 Объявляет — bool bHit = UpdateBrushPositionOnSculptMesh(WorldRay, true);
1015 Если (bHit == false)
1017   Возвращает false
1020 Объявляет — static const double PlaneSigns[3] = { 0, -1, 1 };
1021 Объявляет — double PlaneSign = PlaneSigns[0];
1023 Объявляет — FVector3d NewBrushPosLocal = CurTargetTransform.InverseTransformPosition(LastBrushPosWorld);
1024 Объявляет — FVector3d BrushNormalLocal = CurTargetTransform.InverseTransformNormal(LastBrushPosNormalWorld);
1025 Объявляет — double UseSpeed = FMathd::Sqrt(CurrentBrushRadius) * FMathd::Sqrt(SculptProperties->PrimaryBrushSpeed) * 0.05 * ActivePressure;
1027 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1028 Объявляет — int NumV = VertexROI.Num();
1029 Вызывает ROIPositionBuffer.SetNum(NumV, EAllowShrinking::No)
1031 Вызывает ParallelFor(NumV, [&](int k) { int VertIdx = VertexROI[k]; FVector3d OrigPos = Mesh->GetVertex(VertIdx); FVector3d PlanePos = ActiveFixedBrushPlane.ToPlane(OrigPos, 2); FVector3d Delta = PlanePos - OrigPos; double Dot = Delta.Dot(ActiveFixedBrushPlane.Z()); FVector3d NewPos = OrigPos; if (Dot * PlaneSign >= 0) { FVector3d MoveVec = UseSpeed * Delta; double Falloff = CalculateBrushFalloff(Distance(OrigPos, NewBrushPosLocal)); NewPos = OrigPos + Falloff * MoveVec; } ROIPositionBuffer[k] = NewPos; })
1048 Вызывает ScheduleRemeshPass()
1049 Записывает в LastBrushPosLocal значение NewBrushPosLocal
1050 Возвращает true
```

<a id="sym-666727"></a>

## UDynamicMeshSculptTool::ApplyPlaneBrush::__anonda253a802c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1032 · function

```
UDynamicMeshSculptTool::ApplyPlaneBrush::__anonda253a802c02(int k)
```

Лямбда AST · строки 1032–1046

```
1031 Захват лямбды — [&]
1033 Объявляет — int VertIdx = VertexROI[k];
1034 Объявляет — FVector3d OrigPos = Mesh->GetVertex(VertIdx);
1035 Объявляет — FVector3d PlanePos = ActiveFixedBrushPlane.ToPlane(OrigPos, 2);
1036 Объявляет — FVector3d Delta = PlanePos - OrigPos;
1037 Объявляет — double Dot = Delta.Dot(ActiveFixedBrushPlane.Z());
1038 Объявляет — FVector3d NewPos = OrigPos;
1039 Если (Dot * PlaneSign >= 0)
1041   Объявляет — FVector3d MoveVec = UseSpeed * Delta;
1042   Объявляет — double Falloff = CalculateBrushFalloff(Distance(OrigPos, NewBrushPosLocal));
1043   Записывает в NewPos значение OrigPos + Falloff * MoveVec
1045 Записывает в ROIPositionBuffer[k] значение NewPos
```

<a id="sym-666728"></a>

## UDynamicMeshSculptTool::ApplyFixedPlaneBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1053 · function

```
bool UDynamicMeshSculptTool::ApplyFixedPlaneBrush(const FRay & WorldRay)
```

AST · строки 1053–1098

```
1055 Объявляет — bool bHit = UpdateBrushPositionOnSculptMesh(WorldRay, true);
1056 Если (bHit == false)
1058   Возвращает false
1061 Объявляет — static const double PlaneSigns[3] = { 0, -1, 1 };
1062 Объявляет — double PlaneSign = PlaneSigns[0];
1064 Объявляет — FVector3d NewBrushPosLocal = CurTargetTransform.InverseTransformPosition(LastBrushPosWorld);
1065 Объявляет — FVector3d BrushNormalLocal = CurTargetTransform.InverseTransformNormal(LastBrushPosNormalWorld);
1066 Объявляет — double UseSpeed = CurrentBrushRadius * FMathd::Sqrt(SculptProperties->PrimaryBrushSpeed) * 0.1 * ActivePressure;
1068 Объявляет — FFrame3d FixedPlaneLocal( CurTargetTransform.InverseTransformPosition((FVector3d)GizmoProperties->Position), CurTargetTransform.GetRotation().Inverse() * (FQuaterniond)GizmoProperties->Rotation);
1072 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1073 Объявляет — int NumV = VertexROI.Num();
1074 Вызывает ROIPositionBuffer.SetNum(NumV, EAllowShrinking::No)
1076 Вызывает ParallelFor(NumV, [&](int k) { int VertIdx = VertexROI[k]; FVector3d OrigPos = Mesh->GetVertex(VertIdx); FVector3d PlanePos = FixedPlaneLocal.ToPlane(OrigPos, 2); FVector3d Delta = PlanePos - OrigPos; double Dot = Delta.Dot(FixedPlaneLocal.Z()); FVector3d NewPos = OrigPos; if (Dot * PlaneSign >= 0) { double MaxDist = UE::Geometry::Normalize(Delta); double Falloff = CalculateBrushFalloff(Distance(OrigPos, NewBrushPosLocal)); FVector3d MoveVec = Falloff * UseSpeed * Delta; NewPos = (MoveVec.SquaredLength() > MaxDist* MaxDist) ? PlanePos : OrigPos + Falloff * MoveVec; } ROIPositionBuffer[k] = NewPos; })
1095 Вызывает ScheduleRemeshPass()
1096 Записывает в LastBrushPosLocal значение NewBrushPosLocal
1097 Возвращает true
```

<a id="sym-666729"></a>

## UDynamicMeshSculptTool::ApplyFixedPlaneBrush::__anonda253a802d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1077 · function

```
UDynamicMeshSculptTool::ApplyFixedPlaneBrush::__anonda253a802d02(int k)
```

Лямбда AST · строки 1077–1093

```
1076 Захват лямбды — [&]
1078 Объявляет — int VertIdx = VertexROI[k];
1079 Объявляет — FVector3d OrigPos = Mesh->GetVertex(VertIdx);
1080 Объявляет — FVector3d PlanePos = FixedPlaneLocal.ToPlane(OrigPos, 2);
1081 Объявляет — FVector3d Delta = PlanePos - OrigPos;
1082 Объявляет — double Dot = Delta.Dot(FixedPlaneLocal.Z());
1083 Объявляет — FVector3d NewPos = OrigPos;
1084 Если (Dot * PlaneSign >= 0)
1086   Объявляет — double MaxDist = UE::Geometry::Normalize(Delta);
1087   Объявляет — double Falloff = CalculateBrushFalloff(Distance(OrigPos, NewBrushPosLocal));
1088   Объявляет — FVector3d MoveVec = Falloff * UseSpeed * Delta;
1089   Записывает в NewPos значение (MoveVec.SquaredLength() > MaxDist* MaxDist) ? PlanePos : OrigPos + Falloff * MoveVec
1092 Записывает в ROIPositionBuffer[k] значение NewPos
```

<a id="sym-666730"></a>

## UDynamicMeshSculptTool::ApplyFlattenBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1100 · function

```
bool UDynamicMeshSculptTool::ApplyFlattenBrush(const FRay & WorldRay)
```

AST · строки 1100–1146

```
1102 Объявляет — bool bHit = UpdateBrushPositionOnSculptMesh(WorldRay, true);
1103 Если (bHit == false)
1105   Возвращает false
1108 Объявляет — static const double PlaneSigns[3] = { 0, -1, 1 };
1109 Объявляет — double PlaneSign = PlaneSigns[0];
1111 Объявляет — FVector3d NewBrushPosLocal = CurTargetTransform.InverseTransformPosition(LastBrushPosWorld);
1112 Объявляет — FVector3d BrushNormalLocal = CurTargetTransform.InverseTransformNormal(LastBrushPosNormalWorld);
1114 Объявляет — double UseSpeed = FMathd::Sqrt(CurrentBrushRadius) * FMathd::Sqrt(SculptProperties->PrimaryBrushSpeed) * 0.05 * ActivePressure;
1115 Объявляет — FFrame3d StampFlattenPlane = ComputeROIBrushPlane(NewBrushPosLocal, true, false);
1118 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1119 Объявляет — int NumV = VertexROI.Num();
1120 Вызывает ROIPositionBuffer.SetNum(NumV, EAllowShrinking::No)
1122 Вызывает ParallelFor(NumV, [&](int k) { int VertIdx = VertexROI[k]; FVector3d OrigPos = Mesh->GetVertex(VertIdx); FVector3d PlanePos = StampFlattenPlane.ToPlane(OrigPos, 2); FVector3d Delta = PlanePos - OrigPos; double Dot = Delta.Dot(StampFlattenPlane.Z()); FVector3d NewPos = OrigPos; if (Dot * PlaneSign >= 0) { double MaxDist = UE::Geometry::Normalize(Delta); double Falloff = CalculateBrushFalloff(Distance(OrigPos, NewBrushPosLocal)); FVector3d MoveVec = Falloff * UseSpeed * Delta; NewPos = (MoveVec.SquaredLength() > MaxDist*MaxDist) ? PlanePos : OrigPos + Falloff * MoveVec; } ROIPositionBuffer[k] = NewPos; })
1143 Вызывает ScheduleRemeshPass()
1144 Записывает в LastBrushPosLocal значение NewBrushPosLocal
1145 Возвращает true
```

<a id="sym-666731"></a>

## UDynamicMeshSculptTool::ApplyFlattenBrush::__anonda253a802e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1123 · function

```
UDynamicMeshSculptTool::ApplyFlattenBrush::__anonda253a802e02(int k)
```

Лямбда AST · строки 1123–1141

```
1122 Захват лямбды — [&]
1124 Объявляет — int VertIdx = VertexROI[k];
1125 Объявляет — FVector3d OrigPos = Mesh->GetVertex(VertIdx);
1126 Объявляет — FVector3d PlanePos = StampFlattenPlane.ToPlane(OrigPos, 2);
1127 Объявляет — FVector3d Delta = PlanePos - OrigPos;
1129 Объявляет — double Dot = Delta.Dot(StampFlattenPlane.Z());
1130 Объявляет — FVector3d NewPos = OrigPos;
1131 Если (Dot * PlaneSign >= 0)
1133   Объявляет — double MaxDist = UE::Geometry::Normalize(Delta);
1134   Объявляет — double Falloff = CalculateBrushFalloff(Distance(OrigPos, NewBrushPosLocal));
1135   Объявляет — FVector3d MoveVec = Falloff * UseSpeed * Delta;
1136   Записывает в NewPos значение (MoveVec.SquaredLength() > MaxDist*MaxDist) ? PlanePos : OrigPos + Falloff * MoveVec
1140 Записывает в ROIPositionBuffer[k] значение NewPos
```

<a id="sym-666732"></a>

## UDynamicMeshSculptTool::ApplyInflateBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1148 · function

```
bool UDynamicMeshSculptTool::ApplyInflateBrush(const FRay & WorldRay)
```

AST · строки 1148–1190

```
1150 Объявляет — bool bHit = UpdateBrushPositionOnSculptMesh(WorldRay, true);
1151 Если (bHit == false)
1153   Возвращает false
1156 Объявляет — FVector3d NewBrushPosLocal = CurTargetTransform.InverseTransformPosition(LastBrushPosWorld);
1158 Объявляет — double Direction = (bInvert) ? -1.0 : 1.0;
1159 Объявляет — double UseSpeed = Direction * CurrentBrushRadius * SculptProperties->PrimaryBrushSpeed * 0.05 * ActivePressure;
1161 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1162 Объявляет — int NumV = VertexROI.Num();
1163 Вызывает ROIPositionBuffer.SetNum(NumV, EAllowShrinking::No)
1166 Вызывает ParallelFor(VertexROI.Num(), [this, Mesh](int Index) { int VertIdx = VertexROI[Index]; FVector3d Normal = FMeshNormals::ComputeVertexNormal(*Mesh, VertIdx); Mesh->SetVertexNormal(VertIdx, (FVector3f)Normal); })
1173 Вызывает ParallelFor(VertexROI.Num(), [this, Mesh, UseSpeed, NewBrushPosLocal](int k) { int VertIdx = VertexROI[k]; FVector3d OrigPos = Mesh->GetVertex(VertIdx); FVector3d Normal = (FVector3d)Mesh->GetVertexNormal(VertIdx); FVector3d MoveVec = UseSpeed * Normal; double Falloff = CalculateBrushFalloff(Distance(OrigPos, NewBrushPosLocal)); FVector3d NewPos = OrigPos + Falloff*MoveVec; ROIPositionBuffer[k] = NewPos; })
1187 Вызывает ScheduleRemeshPass()
1188 Записывает в LastBrushPosLocal значение NewBrushPosLocal
1189 Возвращает true
```

<a id="sym-666733"></a>

## UDynamicMeshSculptTool::ApplyInflateBrush::__anonda253a802f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1166 · function

```
UDynamicMeshSculptTool::ApplyInflateBrush::__anonda253a802f02(int Index)
```

Лямбда AST · строки 1166–1170

```
1166 Захват лямбды — [this, Mesh]
1167 Объявляет — int VertIdx = VertexROI[Index];
1168 Объявляет — FVector3d Normal = FMeshNormals::ComputeVertexNormal(*Mesh, VertIdx);
1169 Вызывает Mesh->SetVertexNormal(VertIdx, (FVector3f)Normal)
```

<a id="sym-666734"></a>

## UDynamicMeshSculptTool::ApplyInflateBrush::__anonda253a803002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1174 · function

```
UDynamicMeshSculptTool::ApplyInflateBrush::__anonda253a803002(int k)
```

Лямбда AST · строки 1174–1185

```
1173 Захват лямбды — [this, Mesh, UseSpeed, NewBrushPosLocal]
1175 Объявляет — int VertIdx = VertexROI[k];
1176 Объявляет — FVector3d OrigPos = Mesh->GetVertex(VertIdx);
1177 Объявляет — FVector3d Normal = (FVector3d)Mesh->GetVertexNormal(VertIdx);
1179 Объявляет — FVector3d MoveVec = UseSpeed * Normal;
1181 Объявляет — double Falloff = CalculateBrushFalloff(Distance(OrigPos, NewBrushPosLocal));
1183 Объявляет — FVector3d NewPos = OrigPos + Falloff*MoveVec;
1184 Записывает в ROIPositionBuffer[k] значение NewPos
```

<a id="sym-666735"></a>

## UDynamicMeshSculptTool::ApplyResampleBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1193 · function

```
bool UDynamicMeshSculptTool::ApplyResampleBrush(const FRay & WorldRay)
```

AST · строки 1193–1212

```
1195 Вызывает UpdateBrushPositionOnTargetMesh(WorldRay, true)
1196 Объявляет — FVector3d NewBrushPosLocal = CurTargetTransform.InverseTransformPosition(LastBrushPosWorld);
1197 Объявляет — FVector3d LocalNormal = CurTargetTransform.InverseTransformNormal(LastBrushPosNormalWorld);
1199 Объявляет — double UseSpeed = FMathd::Sqrt(CurrentBrushRadius) * (SculptProperties->PrimaryBrushSpeed) * ActivePressure;
1201 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1202 Объявляет — int NumV = VertexROI.Num();
1203 Вызывает ROIPositionBuffer.SetNum(NumV, EAllowShrinking::No)
1204 Вызывает ParallelFor(NumV, [&](int k) { ROIPositionBuffer[k] = Mesh->GetVertex(VertexROI[k]); })
1209 Вызывает ScheduleRemeshPass()
1210 Записывает в LastBrushPosLocal значение NewBrushPosLocal
1211 Возвращает true
```

<a id="sym-666736"></a>

## UDynamicMeshSculptTool::ApplyResampleBrush::__anonda253a803102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1205 · function

```
UDynamicMeshSculptTool::ApplyResampleBrush::__anonda253a803102(int k)
```

Лямбда AST · строки 1205–1207

```
1204 Захват лямбды — [&]
1206 Записывает в ROIPositionBuffer[k] значение Mesh->GetVertex(VertexROI[k])
```

<a id="sym-666737"></a>

## UDynamicMeshSculptTool::ApplyPullKelvinBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1215 · function

```
bool UDynamicMeshSculptTool::ApplyPullKelvinBrush(const FRay & WorldRay)
```

AST · строки 1215–1244

```
1217 Вызывает UpdateBrushPositionOnActivePlane(WorldRay)
1218 Объявляет — FVector3d BrushNormalLocal = CurTargetTransform.InverseTransformNormal(LastBrushPosNormalWorld);
1219 Объявляет — FVector3d NewBrushPosLocal = CurTargetTransform.InverseTransformPosition(LastBrushPosWorld);
1220 Объявляет — FVector3d MoveVec = NewBrushPosLocal - LastBrushPosLocal;
1222 Если (MoveVec.SquaredLength() <= 0)
1224   Записывает в LastBrushPosLocal значение NewBrushPosLocal
1225   Возвращает false
1228 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1229 Объявляет — FKelvinletBrushOp KelvinBrushOp(*Mesh);
1231 Объявляет — const EKelvinletBrushMode KelvinMode = EKelvinletBrushMode::PullKelvinlet;
1233 Объявляет — FKelvinletBrushOp::FKelvinletBrushOpProperties KelvinletBrushOpProperties(KelvinMode, *KelvinBrushProperties, CurrentBrushRadius, BrushProperties->BrushFalloffAmount);
1234 Записывает в KelvinletBrushOpProperties.Direction значение FVector(MoveVec.X, MoveVec.Y, MoveVec.Z)
1235 Обновляет KelvinletBrushOpProperties.Size операцией *= с 0.6
1237 Объявляет — FMatrix ToBrush;
1237 Вызывает ToBrush.SetIdentity()
1237 Вызывает ToBrush.SetOrigin(-FVector(NewBrushPosLocal.X, NewBrushPosLocal.Y, NewBrushPosLocal.Z))
1239 Вызывает KelvinBrushOp.ApplyBrush(KelvinletBrushOpProperties, ToBrush, VertexROI, ROIPositionBuffer)
1241 Вызывает ScheduleRemeshPass()
1242 Записывает в LastBrushPosLocal значение NewBrushPosLocal
1243 Возвращает true
```

<a id="sym-666738"></a>

## UDynamicMeshSculptTool::ApplyPullSharpKelvinBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1247 · function

```
bool UDynamicMeshSculptTool::ApplyPullSharpKelvinBrush(const FRay & WorldRay)
```

AST · строки 1247–1276

```
1249 Вызывает UpdateBrushPositionOnActivePlane(WorldRay)
1250 Объявляет — FVector3d BrushNormalLocal = CurTargetTransform.InverseTransformNormal(LastBrushPosNormalWorld);
1251 Объявляет — FVector3d NewBrushPosLocal = CurTargetTransform.InverseTransformPosition(LastBrushPosWorld);
1252 Объявляет — FVector3d MoveVec = NewBrushPosLocal - LastBrushPosLocal;
1254 Если (MoveVec.SquaredLength() <= 0)
1256   Записывает в LastBrushPosLocal значение NewBrushPosLocal
1257   Возвращает false
1260 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1261 Объявляет — FKelvinletBrushOp KelvinBrushOp(*Mesh);
1263 Объявляет — const EKelvinletBrushMode KelvinMode = EKelvinletBrushMode::SharpPullKelvinlet;
1265 Объявляет — FKelvinletBrushOp::FKelvinletBrushOpProperties KelvinletBrushOpProperties(KelvinMode, *KelvinBrushProperties, CurrentBrushRadius, BrushProperties->BrushFalloffAmount);
1266 Записывает в KelvinletBrushOpProperties.Direction значение FVector(MoveVec.X, MoveVec.Y, MoveVec.Z)
1267 Обновляет KelvinletBrushOpProperties.Size операцией *= с 0.6
1269 Объявляет — FMatrix ToBrush;
1269 Вызывает ToBrush.SetIdentity()
1269 Вызывает ToBrush.SetOrigin(-FVector(NewBrushPosLocal.X, NewBrushPosLocal.Y, NewBrushPosLocal.Z))
1271 Вызывает KelvinBrushOp.ApplyBrush(KelvinletBrushOpProperties, ToBrush, VertexROI, ROIPositionBuffer)
1273 Вызывает ScheduleRemeshPass()
1274 Записывает в LastBrushPosLocal значение NewBrushPosLocal
1275 Возвращает true
```

<a id="sym-666739"></a>

## UDynamicMeshSculptTool::ApplyTwistKelvinBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1278 · function

```
bool UDynamicMeshSculptTool::ApplyTwistKelvinBrush(const FRay & WorldRay)
```

AST · строки 1278–1302

```
1280 Вызывает UpdateBrushPositionOnTargetMesh(WorldRay, true)
1282 Объявляет — FVector3d BrushNormalLocal = CurTargetTransform.InverseTransformNormal(LastBrushPosNormalWorld);
1283 Объявляет — FVector3d NewBrushPosLocal = CurTargetTransform.InverseTransformPosition(LastBrushPosWorld);
1285 Объявляет — double Direction = (bInvert) ? -1.0 : 1.0;
1286 Объявляет — double UseSpeed = Direction * FMathd::Sqrt(CurrentBrushRadius) * (SculptProperties->PrimaryBrushSpeed) * ActivePressure;
1288 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1289 Объявляет — FKelvinletBrushOp KelvinBrushOp(*Mesh);
1291 Объявляет — FKelvinletBrushOp::FKelvinletBrushOpProperties KelvinletBrushOpProperties(EKelvinletBrushMode::TwistKelvinlet, *KelvinBrushProperties, CurrentBrushRadius, BrushProperties->BrushFalloffAmount);
1292 Записывает в KelvinletBrushOpProperties.Direction значение UseSpeed * FVector(BrushNormalLocal.X, BrushNormalLocal.Y, BrushNormalLocal.Z)
1293 Обновляет KelvinletBrushOpProperties.Size операцией *= с 0.35
1295 Объявляет — FMatrix ToBrush;
1295 Вызывает ToBrush.SetIdentity()
1295 Вызывает ToBrush.SetOrigin(-FVector(NewBrushPosLocal.X, NewBrushPosLocal.Y, NewBrushPosLocal.Z))
1297 Вызывает KelvinBrushOp.ApplyBrush(KelvinletBrushOpProperties, ToBrush, VertexROI, ROIPositionBuffer)
1299 Вызывает ScheduleRemeshPass()
1300 Записывает в LastBrushPosLocal значение NewBrushPosLocal
1301 Возвращает true
```

<a id="sym-666740"></a>

## UDynamicMeshSculptTool::ApplyScaleKelvinBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1304 · function

```
bool UDynamicMeshSculptTool::ApplyScaleKelvinBrush(const FRay & WorldRay)
```

AST · строки 1304–1329

```
1306 Вызывает UpdateBrushPositionOnSculptMesh(WorldRay, true)
1308 Объявляет — FVector3d NewBrushPosLocal = CurTargetTransform.InverseTransformPosition(LastBrushPosWorld);
1309 Объявляет — FVector3d BrushNormalLocal = CurTargetTransform.InverseTransformNormal(LastBrushPosNormalWorld);
1310 Объявляет — FVector3d OffsetBrushPosLocal = NewBrushPosLocal - BrushProperties->Depth * CurrentBrushRadius * BrushNormalLocal;
1312 Объявляет — double Direction = (bInvert) ? -1.0 : 1.0;
1313 Объявляет — double UseSpeed = Direction * FMath::Sqrt(CurrentBrushRadius) * SculptProperties->PrimaryBrushSpeed * 0.025 * ActivePressure;
1313 Операция — ;
1315 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1316 Объявляет — FKelvinletBrushOp KelvinBrushOp(*Mesh);
1318 Объявляет — FKelvinletBrushOp::FKelvinletBrushOpProperties KelvinletBrushOpProperties(EKelvinletBrushMode::ScaleKelvinlet, *KelvinBrushProperties, CurrentBrushRadius, BrushProperties->BrushFalloffAmount);
1319 Записывает в KelvinletBrushOpProperties.Direction значение FVector(UseSpeed, 0., 0.)
1320 Обновляет KelvinletBrushOpProperties.Size операцией *= с 0.35
1322 Объявляет — FMatrix ToBrush;
1322 Вызывает ToBrush.SetIdentity()
1322 Вызывает ToBrush.SetOrigin(-FVector(OffsetBrushPosLocal.X, OffsetBrushPosLocal.Y, OffsetBrushPosLocal.Z))
1324 Вызывает KelvinBrushOp.ApplyBrush(KelvinletBrushOpProperties, ToBrush, VertexROI, ROIPositionBuffer)
1326 Вызывает ScheduleRemeshPass()
1327 Записывает в LastBrushPosLocal значение NewBrushPosLocal
1328 Возвращает true
```

<a id="sym-666741"></a>

## UDynamicMeshSculptTool::IsHitTriangleBackFacing

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1331 · function

```
bool UDynamicMeshSculptTool::IsHitTriangleBackFacing(int32 TriangleID,const FDynamicMesh3 * QueryMesh)
```

AST · строки 1331–1346

```
1333 Если (TriangleID != IndexConstants::InvalidID)
1335   Объявляет — FViewCameraState StateOut;
1336   Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(StateOut)
1337   Объявляет — FVector3d LocalEyePosition(CurTargetTransform.InverseTransformPosition((FVector3d)StateOut.Position));
1339   Объявляет — FVector3d Normal, Centroid;
1340   Объявляет — double Area;
1341   Вызывает QueryMesh->GetTriInfo(TriangleID, Normal, Area, Centroid)
1343   Возвращает (Normal.Dot((Centroid - LocalEyePosition)) >= 0)
1345 Возвращает false
```

<a id="sym-666742"></a>

## UDynamicMeshSculptTool::FindHitSculptMeshTriangle

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1348 · function

```
int UDynamicMeshSculptTool::FindHitSculptMeshTriangle(const FRay3d & LocalRay)
```

AST · строки 1348–1356

```
1350 Объявляет — int32 HitTID = DynamicMeshComponent->GetOctree()->FindNearestHitObject(LocalRay);
1351 Если (BrushProperties->bHitBackFaces == false && IsHitTriangleBackFacing(HitTID, DynamicMeshComponent->GetMesh()) )
1353   Записывает в HitTID значение IndexConstants::InvalidID
1355 Возвращает HitTID
```

<a id="sym-666743"></a>

## UDynamicMeshSculptTool::FindHitTargetMeshTriangle

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1358 · function

```
int UDynamicMeshSculptTool::FindHitTargetMeshTriangle(const FRay3d & LocalRay)
```

AST · строки 1358–1368

```
1360 Вызывает PendingTargetUpdate.Wait()
1362 Объявляет — int32 HitTID = BrushTargetMeshSpatial.FindNearestHitTriangle(LocalRay);
1363 Если (BrushProperties->bHitBackFaces == false && IsHitTriangleBackFacing(HitTID, &BrushTargetMesh))
1365   Записывает в HitTID значение IndexConstants::InvalidID
1367 Возвращает HitTID
```

<a id="sym-666744"></a>

## UDynamicMeshSculptTool::UpdateBrushPositionOnActivePlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1370 · function

```
bool UDynamicMeshSculptTool::UpdateBrushPositionOnActivePlane(const FRay & WorldRay)
```

AST · строки 1370–1377

```
1372 Объявляет — FVector3d NewHitPosWorld;
1373 Вызывает ActiveDragPlane.RayPlaneIntersection((FVector3d)WorldRay.Origin, (FVector3d)WorldRay.Direction, 2, NewHitPosWorld)
1374 Записывает в LastBrushPosWorld значение NewHitPosWorld
1375 Записывает в LastBrushPosNormalWorld значение ActiveDragPlane.Z()
1376 Возвращает true
```

<a id="sym-666745"></a>

## UDynamicMeshSculptTool::UpdateBrushPositionOnTargetMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1379 · function

```
bool UDynamicMeshSculptTool::UpdateBrushPositionOnTargetMesh(const FRay & WorldRay,bool bFallbackToViewPlane)
```

AST · строки 1379–1413

```
1381 Вызывает PendingTargetUpdate.Wait()
1383 Объявляет — FRay3d LocalRay(CurTargetTransform.InverseTransformPosition((FVector3d)WorldRay.Origin), CurTargetTransform.InverseTransformVector((FVector3d)WorldRay.Direction));
1385 Вызывает UE::Geometry::Normalize(LocalRay.Direction)
1387 Объявляет — const FDynamicMesh3* TargetMesh = BrushTargetMeshSpatial.GetMesh();
1389 Объявляет — int HitTID = FindHitTargetMeshTriangle(LocalRay);
1390 Если (HitTID != IndexConstants::InvalidID)
1392   Объявляет — FTriangle3d Triangle;
1393   Вызывает TargetMesh->GetTriVertices(HitTID, Triangle.V[0], Triangle.V[1], Triangle.V[2])
1394   Объявляет — FIntrRay3Triangle3d Query(LocalRay, Triangle);
1395   Вызывает Query.Find()
1397   Записывает в LastBrushPosNormalWorld значение CurTargetTransform.TransformNormal(TargetMesh->GetTriNormal(HitTID))
1398   Записывает в LastBrushPosWorld значение CurTargetTransform.TransformPosition(LocalRay.PointAt(Query.RayParameter))
1399   Возвращает true
1402 Если (bFallbackToViewPlane)
1404   Объявляет — FFrame3d BrushPlane(LastBrushPosWorld, (FVector3d)CameraState.Forward());
1405   Объявляет — FVector3d NewHitPosWorld;
1406   Вызывает BrushPlane.RayPlaneIntersection((FVector3d)WorldRay.Origin, (FVector3d)WorldRay.Direction, 2, NewHitPosWorld)
1407   Записывает в LastBrushPosWorld значение NewHitPosWorld
1408   Записывает в LastBrushPosNormalWorld значение ActiveDragPlane.Z()
1409   Возвращает true
1412 Возвращает false
```

<a id="sym-666746"></a>

## UDynamicMeshSculptTool::UpdateBrushPositionOnSculptMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1415 · function

```
bool UDynamicMeshSculptTool::UpdateBrushPositionOnSculptMesh(const FRay & WorldRay,bool bFallbackToViewPlane)
```

AST · строки 1415–1449

```
1417 Объявляет — FRay3d LocalRay(CurTargetTransform.InverseTransformPosition((FVector3d)WorldRay.Origin), CurTargetTransform.InverseTransformVector((FVector3d)WorldRay.Direction));
1419 Вызывает UE::Geometry::Normalize(LocalRay.Direction)
1421 Объявляет — int HitTID = FindHitSculptMeshTriangle(LocalRay);
1422 Если (HitTID != IndexConstants::InvalidID)
1424   Объявляет — const FDynamicMesh3* SculptMesh = DynamicMeshComponent->GetMesh();
1426   Объявляет — FTriangle3d Triangle;
1427   Вызывает SculptMesh->GetTriVertices(HitTID, Triangle.V[0], Triangle.V[1], Triangle.V[2])
1428   Объявляет — FIntrRay3Triangle3d Query(LocalRay, Triangle);
1429   Вызывает Query.Find()
1431   Записывает в LastBrushPosNormalWorld значение CurTargetTransform.TransformNormal(SculptMesh->GetTriNormal(HitTID))
1432   Записывает в LastBrushPosWorld значение CurTargetTransform.TransformPosition(LocalRay.PointAt(Query.RayParameter))
1433   Записывает в LastBrushTriangleID значение HitTID
1434   Возвращает true
1437 Если (bFallbackToViewPlane)
1439   Объявляет — FFrame3d BrushPlane(LastBrushPosWorld, (FVector3d)CameraState.Forward());
1440   Объявляет — FVector3d NewHitPosWorld;
1441   Вызывает BrushPlane.RayPlaneIntersection((FVector3d)WorldRay.Origin, (FVector3d)WorldRay.Direction, 2, NewHitPosWorld)
1442   Записывает в LastBrushPosWorld значение NewHitPosWorld
1443   Записывает в LastBrushPosNormalWorld значение ActiveDragPlane.Z()
1444   Записывает в LastBrushTriangleID значение -1
1445   Возвращает true
1448 Возвращает false
```

<a id="sym-666747"></a>

## UDynamicMeshSculptTool::AlignBrushToView

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1451 · function

```
void UDynamicMeshSculptTool::AlignBrushToView()
```

AST · строки 1451–1454

```
1453 Записывает в LastBrushPosNormalWorld значение -(FVector3d)CameraState.Forward()
```

<a id="sym-666748"></a>

## UDynamicMeshSculptTool::UpdateBrushPosition

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1457 · function

```
bool UDynamicMeshSculptTool::UpdateBrushPosition(const FRay & WorldRay)
```

AST · строки 1457–1506

```
1461 Если (bSmoothing)
1463   Возвращает UpdateBrushPositionOnSculptMesh(WorldRay, false)
1466 Объявляет — bool bHit = false;
1467 Выбор ветви — switch (SculptProperties->PrimaryBrushType)
1469   Ветка EDynamicMeshSculptBrushType::Offset
1470   Ветка EDynamicMeshSculptBrushType::SculptMax
1471   Ветка EDynamicMeshSculptBrushType::Pinch
1472   Ветка EDynamicMeshSculptBrushType::Resample
1473     Записывает в bHit значение UpdateBrushPositionOnTargetMesh(WorldRay, false)
1474     Выходит из ближайшего цикла или switch — break;
1476   Ветка EDynamicMeshSculptBrushType::SculptView
1477   Ветка EDynamicMeshSculptBrushType::PlaneViewAligned
1478     Записывает в bHit значение UpdateBrushPositionOnTargetMesh(WorldRay, false)
1479     Вызывает AlignBrushToView()
1480     Выходит из ближайшего цикла или switch — break;
1482   Ветка EDynamicMeshSculptBrushType::Move
1484     Записывает в bHit значение UpdateBrushPositionOnSculptMesh(WorldRay, false)
1485     Выходит из ближайшего цикла или switch — break;
1487   Ветка EDynamicMeshSculptBrushType::Smooth
1488   Ветка EDynamicMeshSculptBrushType::Inflate
1489   Ветка EDynamicMeshSculptBrushType::Flatten
1490   Ветка EDynamicMeshSculptBrushType::Plane
1491   Ветка EDynamicMeshSculptBrushType::FixedPlane
1492   Ветка EDynamicMeshSculptBrushType::PullSharpKelvin
1493   Ветка EDynamicMeshSculptBrushType::PullKelvin
1494   Ветка EDynamicMeshSculptBrushType::TwistKelvin
1495   Ветка EDynamicMeshSculptBrushType::ScaleKelvin
1496     Записывает в bHit значение UpdateBrushPositionOnSculptMesh(WorldRay, false)
1497     Выходит из ближайшего цикла или switch — break;
1499   Ветка default
1500     Вызывает UE_LOGF(LogTemp, Warning, "UDynamicMeshSculptTool: unknown brush type in UpdateBrushPosition")
1501     Записывает в bHit значение UpdateBrushPositionOnSculptMesh(WorldRay, false)
1502     Выходит из ближайшего цикла или switch — break;
1505 Возвращает bHit
```

<a id="sym-666749"></a>

## UDynamicMeshSculptTool::OnEndDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1510 · function

```
void UDynamicMeshSculptTool::OnEndDrag(const FRay & Ray)
```

AST · строки 1510–1529

```
1512 Записывает в bInDrag значение false
1515 Записывает в bStampPending значение false
1516 Записывает в bRemeshPending значение false
1519 Записывает в bTargetDirty значение true
1522 Вызывает EndChange()
1525 Если (ActiveRemesher)
1527   Записывает в ActiveRemesher значение nullptr
```

<a id="sym-666750"></a>

## UDynamicMeshSculptTool::OnCancelDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1531 · function

```
void UDynamicMeshSculptTool::OnCancelDrag()
```

AST · строки 1531–1541

```
1533 Записывает в bInDrag значение false
1534 Записывает в bStampPending значение false
1535 Записывает в bRemeshPending значение false
1537 Вызывает CancelChange()
1540 Записывает в ActiveRemesher значение nullptr
```

<a id="sym-666751"></a>

## UDynamicMeshSculptTool::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1544 · function

```
FInputRayHit UDynamicMeshSculptTool::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

Возвращает результат UMeshSurfacePointTool::BeginHoverSequenceHitTest с аргументами PressPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1544–1547

```
1546 Возвращает UMeshSurfacePointTool::BeginHoverSequenceHitTest(PressPos)
```

<a id="sym-666752"></a>

## UDynamicMeshSculptTool::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1549 · function

```
bool UDynamicMeshSculptTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 1549–1575

```
1552 Записывает в UMeshSurfacePointTool::LastWorldRay значение DevicePos.WorldRay
1554 Записывает в PendingStampType значение SculptProperties->PrimaryBrushType
1556 Если (bInDrag)
1558   Объявляет — FVector3d NewHitPosWorld;
1559   Вызывает ActiveDragPlane.RayPlaneIntersection((FVector3d)DevicePos.WorldRay.Origin, (FVector3d)DevicePos.WorldRay.Direction, 2, NewHitPosWorld)
1560   Записывает в LastBrushPosWorld значение NewHitPosWorld
1561   Записывает в LastBrushPosNormalWorld значение ActiveDragPlane.Z()
1563 Иначе
1565   Вызывает UpdateBrushPosition(DevicePos.WorldRay)
1574 Возвращает true
```

<a id="sym-666753"></a>

## UDynamicMeshSculptTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1578 · function

```
void UDynamicMeshSculptTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 1578–1626

```
1580 Вызывает UMeshSurfacePointTool::Render(RenderAPI)
1582 Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
1584 Объявляет — FViewCameraState RenderCameraState = RenderAPI->GetCameraState();
1586 Объявляет — constexpr float Falloff = 0.5f;
1587 Объявляет — constexpr float Strength = 1.0f;
1588 Вызывает BrushIndicator->Update( (float)this->CurrentBrushRadius, (FVector)this->LastBrushPosWorld, (FVector)this->LastBrushPosNormalWorld, Falloff, Strength)
1595 Если (BrushIndicatorMaterial)
1597   Объявляет — double FixedDimScale = ToolSceneQueriesUtil::CalculateDimensionFromVisualAngleD(RenderCameraState, LastBrushPosWorld, 1.5f);
1598   Вызывает BrushIndicatorMaterial->SetScalarParameterValue(TEXT("FalloffWidth"), FixedDimScale)
1600   Если (BrushEditBehavior.IsValid())
1602     Объявляет — FLinearColor IndicatorColor;
1604     Если (BrushEditBehavior->IsEditing())
1606       Записывает в IndicatorColor значение FLinearColor::White
1608     Иначе
1610       Вызывает BrushIndicatorMaterial->GetVectorParameterDefaultValue(TEXT("IndicatorColor"), IndicatorColor)
1613     Вызывает BrushIndicatorMaterial->SetVectorParameterValue(TEXT("IndicatorColor"), IndicatorColor)
1617 Если (SculptProperties->PrimaryBrushType == EDynamicMeshSculptBrushType::FixedPlane)
1619   Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
1620   Объявляет — FColor GridColor(128, 128, 128, 32);
1621   Объявляет — float GridThickness = 0.5f*RenderCameraState.GetPDIScalingFactor();
1622   Объявляет — int NumGridLines = 10;
1623   Объявляет — FFrame3d DrawFrame(GizmoProperties->Position, GizmoProperties->Rotation);
1624   Вызывает MeshDebugDraw::DrawSimpleFixedScreenAreaGrid(RenderCameraState, DrawFrame, NumGridLines, 45.0, GridThickness, GridColor, false, PDI, FTransform::Identity)
```

<a id="sym-666754"></a>

## UDynamicMeshSculptTool::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1628 · function

```
void UDynamicMeshSculptTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 1628–1635

```
1630 Вызывает Super::DrawHUD(Canvas, RenderAPI)
1631 Если (BrushEditBehavior.IsValid())
1633   Вызывает BrushEditBehavior->DrawHUD(Canvas, RenderAPI)
```

<a id="sym-666755"></a>

## UDynamicMeshSculptTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1637 · function

```
void UDynamicMeshSculptTool::OnTick(float DeltaTime)
```

AST · строки 1637–1846

```
1639 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_OnTick)
1641 Записывает в ActivePressure значение GetCurrentDevicePressure()
1646 Объявляет — static int TICK_SKIP_HACK = 0;
1647 Если (TICK_SKIP_HACK++ % 2 == 0)
1649   Завершает вызов без значения
1652 Вызывает ShowWireframeWatcher.CheckAndUpdate()
1653 Вызывает MaterialModeWatcher.CheckAndUpdate()
1654 Вызывает CustomMaterialWatcher.CheckAndUpdate()
1655 Вызывает FlatShadingWatcher.CheckAndUpdate()
1656 Вызывает ColorWatcher.CheckAndUpdate()
1657 Вызывает TransparentColorWatcher.CheckAndUpdate()
1658 Вызывает OpacityWatcher.CheckAndUpdate()
1659 Вызывает TwoSidedWatcher.CheckAndUpdate()
1660 Вызывает ImageWatcher.CheckAndUpdate()
1661 Вызывает BrushTypeWatcher.CheckAndUpdate()
1662 Вызывает GizmoPositionWatcher.CheckAndUpdate()
1663 Вызывает GizmoRotationWatcher.CheckAndUpdate()
1665 Объявляет — bool bGizmoVisible = (SculptProperties->PrimaryBrushType == EDynamicMeshSculptBrushType::FixedPlane) && (GizmoProperties->bShowGizmo);
1667 Вызывает UpdateFixedPlaneGizmoVisibility(bGizmoVisible)
1668 Записывает в GizmoProperties->bPropertySetEnabled значение (SculptProperties->PrimaryBrushType == EDynamicMeshSculptBrushType::FixedPlane)
1670 Если (PendingWorkPlaneUpdate != EPendingWorkPlaneUpdate::NoUpdatePending)
1673   Объявляет — FRay CursorWorldRay = UMeshSurfacePointTool::LastWorldRay;
1674   Объявляет — FHitResult Result;
1675   Объявляет — bool bWorldHit = ToolSceneQueriesUtil::FindNearestVisibleObjectHit(this, Result, CursorWorldRay);
1676   Объявляет — FRay3d LocalRay(CurTargetTransform.InverseTransformPosition((FVector3d)CursorWorldRay.Origin), CurTargetTransform.InverseTransformVector((FVector3d)CursorWorldRay.Direction));
1678   Вызывает UE::Geometry::Normalize(LocalRay.Direction)
1679   Объявляет — bool bObjectHit = (FindHitSculptMeshTriangle(LocalRay) != IndexConstants::InvalidID);
1680   Если (bWorldHit && (bObjectHit == false || (CursorWorldRay.GetParameter(Result.ImpactPoint) < CursorWorldRay.GetParameter((FVector)LastBrushPosWorld))))
1683     Вызывает SetFixedSculptPlaneFromWorldPos(Result.ImpactPoint, Result.ImpactNormal, PendingWorkPlaneUpdate)
1685   Иначе
1687     Вызывает SetFixedSculptPlaneFromWorldPos((FVector)LastBrushPosWorld, (FVector)LastBrushPosNormalWorld, PendingWorkPlaneUpdate)
1690   Записывает в PendingWorkPlaneUpdate значение EPendingWorkPlaneUpdate::NoUpdatePending
1694 Если (bCachedFreezeTarget != SculptProperties->bFreezeTarget)
1696   Вызывает UpdateTarget()
1697   Вызывает PendingTargetUpdate.Wait()
1700 Объявляет — bool bMeshModified = false;
1701 Объявляет — bool bMeshShapeModified = false;
1703 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1704 Объявляет — FDynamicMeshOctree3* Octree = DynamicMeshComponent->GetOctree();
1712 Объявляет — bool bROIUpdatePending = false;
1713 Объявляет — bool bOctreeUpdatePending = false;
1715 Объявляет — TFuture<void> InitializeRemesher;
1716 Объявляет — TFuture<void> PrecomputeRemeshROI;
1718 Если (bStampPending)
1721   Если (ActiveRemesher == nullptr)
1723     Записывает в InitializeRemesher значение Async(DynamicSculptToolAsyncExecTarget, [&]() { InitializeActiveRemesher(); })
1731   Вызывает UpdateBrushPosition(PendingStampRay)
1732   Объявляет — FVector3d BrushPos = CurTargetTransform.InverseTransformPosition(LastBrushPosWorld);
1733   Вызывает UpdateROI(BrushPos)
1737   Записывает в PrecomputeRemeshROI значение Async(DynamicSculptToolAsyncExecTarget, [&]() { // make sure our remesher is initialized InitializeRemesher.Wait(); // initialize the ROI PrecomputeRemesherROI(); })
1746   Вызывает ApplyStamp(PendingStampRay)
1747   Записывает в bStampPending значение (bInDrag) ? true : false
1749   Записывает в bNormalUpdatePending значение true
1750   Записывает в bROIUpdatePending значение true
1751   Записывает в bMeshModified значение true
1752   Записывает в bMeshShapeModified значение true
1753   Записывает в bOctreeUpdatePending значение true
1755   Если (bRemeshPending)
1757     Вызывает check(bInDrag == true)
1760     Вызывает InitializeRemesher.Wait()
1762     Вызывает PrecomputeRemeshROI.Wait()
1765     Если (ActiveRemesher)
1767       Вызывает RemeshROIPass_ActiveRemesher(true)
1769     Иначе
1771       Вызывает check(false)
1772       Вызывает RemeshROIPass()
1776     Перебор — for (int32 tid : RemeshFinalTriangleROI)
1778       Вызывает TriangleROI.Add(tid)
1781     Записывает в bMeshModified значение true
1782     Записывает в bMeshShapeModified значение true
1783     Записывает в bRemeshPending значение false
1784     Записывает в bNormalUpdatePending значение true
1785     Записывает в bROIUpdatePending значение true
1786     Записывает в bOctreeUpdatePending значение true
1787     Записывает в bHaveRemeshed значение true
1790 Вызывает check(bRemeshPending == false)
1793 Объявляет — TFuture<void> UpdateOctreeFuture;
1794 Если (bOctreeUpdatePending)
1797   Записывает в UpdateOctreeFuture значение Async(DynamicSculptToolAsyncExecTarget, [&]() { TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_OctreeReinsert); Octree->ReinsertTriangles(TriangleROI); //Octree->CheckValidity(EValidityCheckFailMode::Check, false, true); })
1802   Записывает в bOctreeUpdatePending значение false
1807 Если (bNormalUpdatePending)
1809   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_UpdateNormals)
1811   Если (Mesh->HasAttributes() && Mesh->Attributes()->PrimaryNormals() != nullptr)
1813     Вызывает RecalculateNormals_Overlay(TriangleROI)
1815   Иначе
1817     Вызывает RecalculateNormals_PerVertex(TriangleROI)
1819   Записывает в bNormalUpdatePending значение false
1820   Записывает в bMeshModified значение true
1824 Вызывает UpdateOctreeFuture.Wait()
1827 Если (bTargetDirty)
1829   Вызывает UpdateTarget()
1830   Записывает в bTargetDirty значение false
1834 Если (bMeshModified)
1836   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_UpdateRenderMesh)
1837   Вызывает DynamicMeshComponent->NotifyMeshUpdated()
1838   Вызывает GetToolManager()->PostInvalidation()
1840   Записывает в bMeshModified значение false
1844 Вызывает InitializeRemesher.Wait()
1845 Вызывает PrecomputeRemeshROI.Wait()
```

<a id="sym-666756"></a>

## UDynamicMeshSculptTool::OnTick::__anonda253a803202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1724 · function

```
UDynamicMeshSculptTool::OnTick::__anonda253a803202()
```

Лямбда AST · строки 1724–1726

```
1723 Захват лямбды — [&]
1725 Вызывает InitializeActiveRemesher()
```

<a id="sym-666757"></a>

## UDynamicMeshSculptTool::OnTick::__anonda253a803302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1738 · function

```
UDynamicMeshSculptTool::OnTick::__anonda253a803302()
```

Лямбда AST · строки 1738–1743

```
1737 Захват лямбды — [&]
1740 Вызывает InitializeRemesher.Wait()
1742 Вызывает PrecomputeRemesherROI()
```

<a id="sym-666758"></a>

## UDynamicMeshSculptTool::OnTick::__anonda253a803402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1797 · function

```
UDynamicMeshSculptTool::OnTick::__anonda253a803402()
```

Лямбда AST · строки 1797–1801

```
1797 Захват лямбды — [&]
1798 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_OctreeReinsert)
1799 Вызывает Octree->ReinsertTriangles(TriangleROI)
```

<a id="sym-666759"></a>

## UDynamicMeshSculptTool::PrecomputeRemeshInfo

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1848 · function

```
void UDynamicMeshSculptTool::PrecomputeRemeshInfo()
```

AST · строки 1848–1876

```
1850 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1853 Записывает в bHaveMeshBoundaries значение false
1854 Перебор — for (int eid : Mesh->EdgeIndicesItr())
1856   Если (Mesh->IsBoundaryEdge(eid))
1858     Записывает в bHaveMeshBoundaries значение true
1859     Выходит из ближайшего цикла или switch — break;
1864 Записывает в bHaveUVSeams значение false
1865 Записывает в bHaveNormalSeams значение false
1866 Если (Mesh->HasAttributes())
1868   Объявляет — FDynamicMeshAttributeSet* Attribs = Mesh->Attributes();
1869   Цикл — for (int k = 0; k < Attribs->NumUVLayers(); ++k)
1871     Записывает в bHaveUVSeams значение bHaveUVSeams || Attribs->GetUVLayer(k)->HasInteriorSeamEdges()
1874   Записывает в bHaveNormalSeams значение Attribs->PrimaryNormals()->HasInteriorSeamEdges()
```

<a id="sym-666760"></a>

## UDynamicMeshSculptTool::ScheduleRemeshPass

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1878 · function

```
void UDynamicMeshSculptTool::ScheduleRemeshPass()
```

AST · строки 1878–1884

```
1880 Если (bEnableRemeshing && RemeshProperties != nullptr && RemeshProperties->bEnableRemeshing)
1882   Записывает в bRemeshPending значение true
```

<a id="sym-666761"></a>

## FPersistentStampRemesher::FPersistentStampRemesher

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1901 · function

```
FPersistentStampRemesher::FPersistentStampRemesher(FDynamicMesh3 * MeshIn)
```

AST · строки 1901–1905

```
1903 Записывает в this->Mesh значение MeshIn
1904 Записывает в Remesher значение MakeUnique<FSubRegionRemesher>(MeshIn)
```

<a id="sym-666762"></a>

## UDynamicMeshSculptTool::ConfigureRemesher

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1919 · function

```
void UDynamicMeshSculptTool::ConfigureRemesher(FSubRegionRemesher & Remesher)
```

AST · строки 1919–1998

```
1921 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1923 Объявляет — const double SizeRange = 5;
1924 Объявляет — double LengthMultiplier = (RemeshProperties->TriangleSize >= 0) ? FMathd::Lerp(1.0, 5.0, FMathd::Pow( (double)RemeshProperties->TriangleSize / SizeRange, 2.0) ) : FMathd::Lerp(0.25, 1.0, 1.0 - FMathd::Pow(FMathd::Abs((double)RemeshProperties->TriangleSize) / SizeRange, 2.0) );
1927 Объявляет — double TargetEdgeLength = LengthMultiplier * InitialEdgeLength;
1929 Вызывает Remesher.SetTargetEdgeLength(TargetEdgeLength)
1931 Объявляет — double DetailT = (double)(RemeshProperties->PreserveDetail) / 5.0;
1932 Объявляет — double UseSmoothing = RemeshProperties->SmoothingStrength * 0.25;
1933 Обновляет UseSmoothing операцией *= с FMathd::Lerp(1.0, 0.25, DetailT)
1934 Записывает в Remesher.SmoothSpeedT значение UseSmoothing
1937 Если (SculptProperties->PrimaryBrushType == EDynamicMeshSculptBrushType::Pinch && bSmoothing == false)
1939   Записывает в Remesher.MinEdgeLength значение TargetEdgeLength * 0.1
1941   Записывает в Remesher.CustomSmoothSpeedF значение [this, UseSmoothing](const FDynamicMesh3& Mesh, int vID) { FVector3d Pos = Mesh.GetVertex(vID); double Falloff = CalculateBrushFalloff(Distance(Pos, (FVector3d)LastBrushPosLocal)); return (1.0f - Falloff) * UseSmoothing; }
1948 Иначе
1948   Если (bSmoothing && SculptProperties->bDetailPreservingSmooth)
1951     Записывает в Remesher.MaxEdgeLength значение 3 * InitialEdgeLength
1952     Записывает в Remesher.MinEdgeLength значение InitialEdgeLength * 0.05
1954   Иначе
1956     Если (RemeshProperties->PreserveDetail > 0)
1958       Обновляет Remesher.MinEdgeLength операцией *= с FMathd::Lerp(1.0, 0.1, DetailT)
1959       Записывает в Remesher.CustomSmoothSpeedF значение [this, UseSmoothing, DetailT](const FDynamicMesh3& Mesh, int vID) { FVector3d Pos = Mesh.GetVertex(vID); double FalloffT = 1.0 - CalculateBrushFalloff(Distance(Pos, (FVector3d)LastBrushPosLocal)); FalloffT = FMathd::Lerp(1.0, FalloffT, DetailT); return FalloffT * UseSmoothing; }
1970 Если (SculptProperties->bPreserveUVFlow)
1972   Записывает в Remesher.SmoothType значение FRemesher::ESmoothTypes::MeanValue
1973   Записывает в Remesher.FlipMetric значение FRemesher::EFlipMetric::MinEdgeLength
1975 Иначе
1977   Записывает в Remesher.SmoothType значение FRemesher::ESmoothTypes::Uniform
1978   Записывает в Remesher.FlipMetric значение FRemesher::EFlipMetric::OptimalValence
1980 Записывает в Remesher.bEnableCollapses значение RemeshProperties->bCollapses
1981 Записывает в Remesher.bEnableFlips значение RemeshProperties->bFlips
1982 Записывает в Remesher.bEnableSplits значение RemeshProperties->bSplits
1983 Записывает в Remesher.bPreventNormalFlips значение RemeshProperties->bPreventNormalFlips
1985 Объявляет — FMeshConstraints Constraints;
1986 Объявляет — bool bConstraintAllowSplits = true;
1988 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_RemeshROI_Configure_Constraints)
1990 Вызывает FMeshConstraintsUtil::ConstrainAllBoundariesAndSeams(Constraints, *Mesh, (EEdgeRefineFlags)RemeshProperties->MeshBoundaryConstraint, (EEdgeRefineFlags)RemeshProperties->GroupBoundaryConstraint, (EEdgeRefineFlags)RemeshProperties->MaterialBoundaryConstraint, bConstraintAllowSplits, !RemeshProperties->bPreserveSharpEdges)
1996 Вызывает Remesher.SetExternalConstraints(MoveTemp(Constraints))
```

<a id="sym-666763"></a>

## UDynamicMeshSculptTool::ConfigureRemesher::__anonda253a803502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1942 · function

```
UDynamicMeshSculptTool::ConfigureRemesher::__anonda253a803502(const FDynamicMesh3& Mesh, int vID)
```

Лямбда AST · строки 1942–1946

```
1941 Захват лямбды — [this, UseSmoothing]
1943 Объявляет — FVector3d Pos = Mesh.GetVertex(vID);
1944 Объявляет — double Falloff = CalculateBrushFalloff(Distance(Pos, (FVector3d)LastBrushPosLocal));
1945 Возвращает (1.0f - Falloff) * UseSmoothing
```

<a id="sym-666764"></a>

## UDynamicMeshSculptTool::ConfigureRemesher::__anonda253a803602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 1960 · function

```
UDynamicMeshSculptTool::ConfigureRemesher::__anonda253a803602(const FDynamicMesh3& Mesh, int vID)
```

Лямбда AST · строки 1960–1965

```
1959 Захват лямбды — [this, UseSmoothing, DetailT]
1961 Объявляет — FVector3d Pos = Mesh.GetVertex(vID);
1962 Объявляет — double FalloffT = 1.0 - CalculateBrushFalloff(Distance(Pos, (FVector3d)LastBrushPosLocal));
1963 Записывает в FalloffT значение FMathd::Lerp(1.0, FalloffT, DetailT)
1964 Возвращает FalloffT * UseSmoothing
```

<a id="sym-666765"></a>

## UDynamicMeshSculptTool::InitializeRemesherROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2001 · function

```
void UDynamicMeshSculptTool::InitializeRemesherROI(FSubRegionRemesher & Remesher)
```

AST · строки 2001–2006

```
2003 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_RemeshROI_Configure_InitializeROI)
2004 Вызывает Remesher.SetInitialVertexROI(this->VertexROI)
2005 Вызывает Remesher.InitializeFromVertexROI()
```

<a id="sym-666766"></a>

## UDynamicMeshSculptTool::InitializeActiveRemesher

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2010 · function

```
void UDynamicMeshSculptTool::InitializeActiveRemesher()
```

AST · строки 2010–2017

```
2012 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_InitializeActiveRemesher)
2014 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
2015 Записывает в ActiveRemesher значение MakeShared<FPersistentStampRemesher>(Mesh)
2016 Вызывает ConfigureRemesher(* ActiveRemesher->Remesher)
```

<a id="sym-666767"></a>

## UDynamicMeshSculptTool::PrecomputeRemesherROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2019 · function

```
void UDynamicMeshSculptTool::PrecomputeRemesherROI()
```

AST · строки 2019–2024

```
2021 Объявляет — FSubRegionRemesher& Remesher = *ActiveRemesher->Remesher;
2022 Вызывает Remesher.Reset()
2023 Вызывает InitializeRemesherROI(Remesher)
```

<a id="sym-666768"></a>

## UDynamicMeshSculptTool::RemeshROIPass_ActiveRemesher

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2027 · function

```
void UDynamicMeshSculptTool::RemeshROIPass_ActiveRemesher(bool bHasPrecomputedROI)
```

AST · строки 2027–2099

```
2029 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_RemeshROIActive)
2031 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
2032 Объявляет — FDynamicMeshOctree3* Octree = DynamicMeshComponent->GetOctree();
2034 Объявляет — FSubRegionRemesher& Remesher = *ActiveRemesher->Remesher;
2036 Если (bHasPrecomputedROI == false)
2038   Вызывает PrecomputeRemesherROI()
2043 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_RemeshROI_CopyROIStep)
2044 Записывает в RemeshRemovedTriangles значение Remesher.GetCurrentTriangleROI()
2047 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_RemeshROI_OctreeRemoveStep)
2048 Вызывает Octree->RemoveTriangles(RemeshRemovedTriangles, true)
2051 Если (ActiveMeshChange != nullptr)
2053   Вызывает Remesher.SetMeshChangeTracker(ActiveMeshChange)
2056 Объявляет — bool bIsUniformSmooth = (Remesher.SmoothType == FRemesher::ESmoothTypes::Uniform);
2057 Цикл — for (int k = 0; k < RemeshProperties->Iterations; ++k)
2059   Если ((bIsUniformSmooth == false) && (k > 1))
2061     Записывает в Remesher.bEnableFlips значение false
2065   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_RemeshROI_UpdateStep)
2067   Вызывает Remesher.UpdateROI()
2069   Если (ActiveMeshChange != nullptr)
2074     Вызывает Remesher.SaveActiveROI(ActiveMeshChange)
2078   Вызывает Remesher.BeginTrackRemovedTrisInPass()
2082   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_RemeshROI_RemeshStep)
2083   Вызывает Remesher.BasicRemeshPass()
2087   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_RemeshROI_OctreeStep)
2088   Объявляет — const TSet<int32>& TrisRemovedInPass = Remesher.EndTrackRemovedTrisInPass();
2089   Вызывает Octree->RemoveTriangles(TrisRemovedInPass)
2090   Перебор — for (int32 tid : TrisRemovedInPass)
2092     Вызывает RemeshRemovedTriangles.Add(tid)
2098 Записывает в RemeshFinalTriangleROI значение Remesher.ExtractFinalTriangleROI()
```

<a id="sym-666769"></a>

## UDynamicMeshSculptTool::RemeshROIPass

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2103 · function

```
void UDynamicMeshSculptTool::RemeshROIPass()
```

AST · строки 2103–2168

```
2105 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_RemeshROI)
2107 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
2108 Объявляет — FDynamicMeshOctree3* Octree = DynamicMeshComponent->GetOctree();
2110 Объявляет — FSubRegionRemesher Remesher(Mesh);
2112 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_RemeshROI_Configure)
2113 Вызывает ConfigureRemesher(Remesher)
2114 Вызывает InitializeRemesherROI(Remesher)
2118 Записывает в RemeshRemovedTriangles значение Remesher.GetCurrentTriangleROI()
2119 Вызывает Octree->RemoveTriangles(RemeshRemovedTriangles)
2121 Если (ActiveMeshChange != nullptr)
2123   Вызывает Remesher.SetMeshChangeTracker(ActiveMeshChange)
2126 Объявляет — bool bIsUniformSmooth = (Remesher.SmoothType == FRemesher::ESmoothTypes::Uniform);
2127 Цикл — for (int k = 0; k < 5; ++k)
2129   Если ( ( bIsUniformSmooth == false ) && ( k > 1 ) )
2131     Записывает в Remesher.bEnableFlips значение false
2135   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_RemeshROI_UpdateStep)
2137   Вызывает Remesher.UpdateROI()
2139   Если (ActiveMeshChange != nullptr)
2144     Вызывает Remesher.SaveActiveROI(ActiveMeshChange)
2148   Вызывает Remesher.BeginTrackRemovedTrisInPass()
2152   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_RemeshROI_RemeshStep)
2153   Вызывает Remesher.BasicRemeshPass()
2157   Объявляет — const TSet<int32>& TrisRemovedInPass = Remesher.EndTrackRemovedTrisInPass();
2158   Вызывает Octree->RemoveTriangles(TrisRemovedInPass)
2159   Перебор — for (int32 tid : TrisRemovedInPass)
2161     Вызывает RemeshRemovedTriangles.Add(tid)
2167 Записывает в RemeshFinalTriangleROI значение Remesher.ExtractFinalTriangleROI()
```

<a id="sym-666770"></a>

## UDynamicMeshSculptTool::RecalculateNormals_PerVertex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2170 · function

```
void UDynamicMeshSculptTool::RecalculateNormals_PerVertex(const TSet<int32> & Triangles)
```

AST · строки 2170–2208

```
2172 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
2174 Объявляет — int MaxVertexID = Mesh->MaxVertexID();
2175 Если (NormalsVertexFlags.Num() < MaxVertexID)
2177   Вызывает NormalsVertexFlags.Init(false, MaxVertexID * 2)
2181 Вызывает NormalsBuffer.Reset()
2182 Перебор — for (int TriangleID : Triangles)
2184   Если (Mesh->IsTriangle(TriangleID))
2186     Объявляет — FIndex3i TriV = Mesh->GetTriangle(TriangleID);
2187     Цикл — for (int j = 0; j < 3; ++j)
2189       Объявляет — int vid = TriV[j];
2190       Если (NormalsVertexFlags[vid] == false)
2192         Вызывает NormalsBuffer.Add(vid)
2193         Записывает в NormalsVertexFlags[vid] значение true
2201 Вызывает ParallelFor(NormalsBuffer.Num(), [&](int k) { int vid = NormalsBuffer[k]; FVector3d NewNormal = FMeshNormals::ComputeVertexNormal(*Mesh, vid); Mesh->SetVertexNormal(vid, (FVector3f)NewNormal); NormalsVertexFlags[vid] = false; })
```

<a id="sym-666771"></a>

## UDynamicMeshSculptTool::RecalculateNormals_PerVertex::__anonda253a803702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2201 · function

```
UDynamicMeshSculptTool::RecalculateNormals_PerVertex::__anonda253a803702(int k)
```

Лямбда AST · строки 2201–2206

```
2201 Захват лямбды — [&]
2202 Объявляет — int vid = NormalsBuffer[k];
2203 Объявляет — FVector3d NewNormal = FMeshNormals::ComputeVertexNormal(*Mesh, vid);
2204 Вызывает Mesh->SetVertexNormal(vid, (FVector3f)NewNormal)
2205 Записывает в NormalsVertexFlags[vid] значение false
```

<a id="sym-666772"></a>

## UDynamicMeshSculptTool::RecalculateNormals_Overlay

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2210 · function

```
void UDynamicMeshSculptTool::RecalculateNormals_Overlay(const TSet<int32> & Triangles)
```

AST · строки 2210–2254

```
2212 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
2213 Объявляет — FDynamicMeshNormalOverlay* Normals = Mesh->HasAttributes() ? Mesh->Attributes()->PrimaryNormals() : nullptr;
2214 Вызывает check(Normals != nullptr)
2216 Объявляет — int MaxElementID = Normals->MaxElementID();
2217 Если (NormalsVertexFlags.Num() < MaxElementID)
2219   Вызывает NormalsVertexFlags.Init(false, MaxElementID * 2)
2223 Вызывает NormalsBuffer.Reset()
2224 Перебор — for (int TriangleID : Triangles)
2226   Если (Mesh->IsTriangle(TriangleID))
2228     Объявляет — FIndex3i TriElems = Normals->GetTriangle(TriangleID);
2229     Если (TriElems.A == FDynamicMesh3::InvalidID)
2231       Переходит к следующей итерации — continue;
2233     Цикл — for (int j = 0; j < 3; ++j)
2235       Объявляет — int elemid = TriElems[j];
2236       Если (NormalsVertexFlags[elemid] == false)
2238         Вызывает NormalsBuffer.Add(elemid)
2239         Записывает в NormalsVertexFlags[elemid] значение true
2247 Вызывает ParallelFor(NormalsBuffer.Num(), [&](int k) { int elemid = NormalsBuffer[k]; FVector3d NewNormal = FMeshNormals::ComputeOverlayNormal(*Mesh, Normals, elemid); Normals->SetElement(elemid, (FVector3f)NewNormal); NormalsVertexFlags[elemid] = false; })
```

<a id="sym-666773"></a>

## UDynamicMeshSculptTool::RecalculateNormals_Overlay::__anonda253a803802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2247 · function

```
UDynamicMeshSculptTool::RecalculateNormals_Overlay::__anonda253a803802(int k)
```

Лямбда AST · строки 2247–2252

```
2247 Захват лямбды — [&]
2248 Объявляет — int elemid = NormalsBuffer[k];
2249 Объявляет — FVector3d NewNormal = FMeshNormals::ComputeOverlayNormal(*Mesh, Normals, elemid);
2250 Вызывает Normals->SetElement(elemid, (FVector3f)NewNormal)
2251 Записывает в NormalsVertexFlags[elemid] значение false
```

<a id="sym-666774"></a>

## UDynamicMeshSculptTool::UpdateTarget

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2257 · function

```
void UDynamicMeshSculptTool::UpdateTarget()
```

AST · строки 2257–2291

```
2259 Если (SculptProperties != nullptr )
2261   Записывает в bCachedFreezeTarget значение SculptProperties->bFreezeTarget
2262   Если (SculptProperties->bFreezeTarget)
2264     Завершает вызов без значения
2269 Вызывает PendingTargetUpdate.Wait()
2272 Записывает в PendingTargetUpdate значение Async(DynamicSculptToolAsyncExecTarget, [this]() { TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_UpdateTarget); BrushTargetMesh.Copy(*DynamicMeshComponent->GetMesh(), false, false, false, false); TFuture<void> TargetSpatialUpdate = Async(DynamicSculptToolAsyncExecTarget, [this]() { TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_UpdateTarget_Spatial); BrushTargetMeshSpatial.SetMesh(&BrushTargetMesh, true); }); TFuture<void> TargetNormalsUpdate = Async(DynamicSculptToolAsyncExecTarget, [this]() { TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_UpdateTarget_Normals); BrushTargetNormals.SetMesh(&BrushTargetMesh); BrushTargetNormals.ComputeVertexNormals(); }); TargetSpatialUpdate.Wait(); TargetNormalsUpdate.Wait(); })
```

<a id="sym-666775"></a>

## UDynamicMeshSculptTool::UpdateTarget::__anonda253a803902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2273 · function

```
UDynamicMeshSculptTool::UpdateTarget::__anonda253a803902()
```

Лямбда AST · строки 2273–2289

```
2272 Захват лямбды — [this]
2274 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_UpdateTarget)
2275 Вызывает BrushTargetMesh.Copy(*DynamicMeshComponent->GetMesh(), false, false, false, false)
2277 Объявляет — TFuture<void> TargetSpatialUpdate = Async(DynamicSculptToolAsyncExecTarget, [this]() { TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_UpdateTarget_Spatial); BrushTargetMeshSpatial.SetMesh(&BrushTargetMesh, true); });
2281 Объявляет — TFuture<void> TargetNormalsUpdate = Async(DynamicSculptToolAsyncExecTarget, [this]() { TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_UpdateTarget_Normals); BrushTargetNormals.SetMesh(&BrushTargetMesh); BrushTargetNormals.ComputeVertexNormals(); });
2287 Вызывает TargetSpatialUpdate.Wait()
2288 Вызывает TargetNormalsUpdate.Wait()
```

<a id="sym-666776"></a>

## UDynamicMeshSculptTool::UpdateTarget::__anonda253a803902::__anonda253a803a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2277 · function

```
UDynamicMeshSculptTool::UpdateTarget::__anonda253a803902::__anonda253a803a02()
```

Лямбда AST · строки 2277–2280

```
2277 Захват лямбды — [this]
2278 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_UpdateTarget_Spatial)
2279 Вызывает BrushTargetMeshSpatial.SetMesh(&BrushTargetMesh, true)
```

<a id="sym-666777"></a>

## UDynamicMeshSculptTool::UpdateTarget::__anonda253a803902::__anonda253a803b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2281 · function

```
UDynamicMeshSculptTool::UpdateTarget::__anonda253a803902::__anonda253a803b02()
```

Лямбда AST · строки 2281–2285

```
2281 Захват лямбды — [this]
2282 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_UpdateTarget_Normals)
2283 Вызывает BrushTargetNormals.SetMesh(&BrushTargetMesh)
2284 Вызывает BrushTargetNormals.ComputeVertexNormals()
```

<a id="sym-666778"></a>

## UDynamicMeshSculptTool::GetTargetMeshNearest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2293 · function

```
bool UDynamicMeshSculptTool::GetTargetMeshNearest(const FVector3d & Position,double SearchRadius,FVector3d & TargetPosOut,FVector3d & TargetNormalOut)
```

AST · строки 2293–2315

```
2295 Вызывает PendingTargetUpdate.Wait()
2297 Объявляет — double fDistSqr;
2298 Объявляет — int NearTID = BrushTargetMeshSpatial.FindNearestTriangle(Position, fDistSqr, SearchRadius);
2299 Если (NearTID <= 0)
2301   Возвращает false
2303 Объявляет — FTriangle3d Triangle;
2304 Вызывает BrushTargetMesh.GetTriVertices(NearTID, Triangle.V[0], Triangle.V[1], Triangle.V[2])
2305 Объявляет — FDistPoint3Triangle3d Query(Position, Triangle);
2306 Вызывает Query.Get()
2307 Объявляет — FIndex3i Tri = BrushTargetMesh.GetTriangle(NearTID);
2308 Записывает в TargetNormalOut значение Query.TriangleBaryCoords.X*BrushTargetNormals[Tri.A] + Query.TriangleBaryCoords.Y*BrushTargetNormals[Tri.B] + Query.TriangleBaryCoords.Z*BrushTargetNormals[Tri.C]
2312 Вызывает UE::Geometry::Normalize(TargetNormalOut)
2313 Записывает в TargetPosOut значение Query.ClosestTrianglePoint
2314 Возвращает true
```

<a id="sym-666779"></a>

## UDynamicMeshSculptTool::EstimateIntialSafeTargetLength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2317 · function

```
double UDynamicMeshSculptTool::EstimateIntialSafeTargetLength(const FDynamicMesh3 & Mesh,int MinTargetTriCount)
```

AST · строки 2317–2338

```
2319 Объявляет — double AreaSum = 0;
2320 Перебор — for (int tid : Mesh.TriangleIndicesItr())
2322   Обновляет AreaSum операцией += с Mesh.GetTriArea(tid)
2325 Объявляет — int TriCount = Mesh.TriangleCount();
2326 Объявляет — double TargetTriArea = 1.0;
2327 Если (TriCount < MinTargetTriCount)
2329   Записывает в TargetTriArea значение AreaSum / (double)MinTargetTriCount
2331 Иначе
2333   Записывает в TargetTriArea значение AreaSum / (double)TriCount
2336 Объявляет — double EdgeLen = TriangleUtil::EquilateralEdgeLengthForArea(TargetTriArea);
2337 Возвращает (double)FMath::RoundToInt(EdgeLen*100.0) / 100.0
```

<a id="sym-666780"></a>

## UDynamicMeshSculptTool::MakeDefaultSphereMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2340 · function

```
UPreviewMesh * UDynamicMeshSculptTool::MakeDefaultSphereMesh(UObject * Parent,UWorld * World,int Resolution)
```

AST · строки 2340–2361

```
2342 Объявляет — UPreviewMesh* SphereMesh = NewObject<UPreviewMesh>(Parent);
2343 Вызывает SphereMesh->CreateInWorld(World, FTransform::Identity)
2344 Объявляет — FSphereGenerator SphereGen;
2345 Записывает в SphereGen.NumPhi значение SphereGen.NumTheta = Resolution
2346 Вызывает SphereGen.Generate()
2347 Объявляет — FDynamicMesh3 Mesh(&SphereGen);
2348 Вызывает SphereMesh->UpdatePreview(&Mesh)
2350 Записывает в BrushIndicatorMaterial значение ToolSetupUtil::GetDefaultBrushVolumeMaterial(GetToolManager())
2351 Если (BrushIndicatorMaterial)
2353   Вызывает SphereMesh->SetMaterial(BrushIndicatorMaterial)
2357 Вызывает Cast<UDynamicMeshComponent>(SphereMesh->GetRootComponent())->SetEnableRaytracing(false)
2358 Вызывает SphereMesh->SetShadowsEnabled(false)
2360 Возвращает SphereMesh
```

<a id="sym-666781"></a>

## UDynamicMeshSculptTool::IncreaseBrushRadiusAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2363 · function

```
void UDynamicMeshSculptTool::IncreaseBrushRadiusAction()
```

AST · строки 2363–2368

```
2365 Вызывает BrushProperties->BrushSize.IncreaseRadius(false)
2366 Вызывает NotifyOfPropertyChangeByTool(BrushProperties)
2367 Вызывает CalculateBrushRadius()
```

<a id="sym-666782"></a>

## UDynamicMeshSculptTool::DecreaseBrushRadiusAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2370 · function

```
void UDynamicMeshSculptTool::DecreaseBrushRadiusAction()
```

AST · строки 2370–2375

```
2372 Вызывает BrushProperties->BrushSize.DecreaseRadius(false)
2373 Вызывает NotifyOfPropertyChangeByTool(BrushProperties)
2374 Вызывает CalculateBrushRadius()
```

<a id="sym-666783"></a>

## UDynamicMeshSculptTool::IncreaseBrushRadiusSmallStepAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2377 · function

```
void UDynamicMeshSculptTool::IncreaseBrushRadiusSmallStepAction()
```

AST · строки 2377–2382

```
2379 Вызывает BrushProperties->BrushSize.IncreaseRadius(true)
2380 Вызывает NotifyOfPropertyChangeByTool(BrushProperties)
2381 Вызывает CalculateBrushRadius()
```

<a id="sym-666784"></a>

## UDynamicMeshSculptTool::DecreaseBrushRadiusSmallStepAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2384 · function

```
void UDynamicMeshSculptTool::DecreaseBrushRadiusSmallStepAction()
```

AST · строки 2384–2389

```
2386 Вызывает BrushProperties->BrushSize.DecreaseRadius(true)
2387 Вызывает NotifyOfPropertyChangeByTool(BrushProperties)
2388 Вызывает CalculateBrushRadius()
```

<a id="sym-666785"></a>

## UDynamicMeshSculptTool::IncreaseBrushSpeedAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2391 · function

```
void UDynamicMeshSculptTool::IncreaseBrushSpeedAction()
```

AST · строки 2391–2395

```
2393 Записывает в SculptProperties->PrimaryBrushSpeed значение FMath::Clamp(SculptProperties->PrimaryBrushSpeed + 0.05f, 0.0f, 1.0f)
2394 Вызывает NotifyOfPropertyChangeByTool(SculptProperties)
```

<a id="sym-666786"></a>

## UDynamicMeshSculptTool::DecreaseBrushSpeedAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2397 · function

```
void UDynamicMeshSculptTool::DecreaseBrushSpeedAction()
```

AST · строки 2397–2401

```
2399 Записывает в SculptProperties->PrimaryBrushSpeed значение FMath::Clamp(SculptProperties->PrimaryBrushSpeed - 0.05f, 0.0f, 1.0f)
2400 Вызывает NotifyOfPropertyChangeByTool(SculptProperties)
```

<a id="sym-666787"></a>

## UDynamicMeshSculptTool::NextHistoryBrushModeAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2404 · function

```
void UDynamicMeshSculptTool::NextHistoryBrushModeAction()
```

AST · строки 2404–2413

```
2406 Объявляет — int MaxHistory = BrushTypeHistory.Num() - 1;
2407 Если (BrushTypeHistoryIndex < MaxHistory)
2409   Операция — BrushTypeHistoryIndex++
2410   Записывает в SculptProperties->PrimaryBrushType значение BrushTypeHistory[BrushTypeHistoryIndex]
2411   Записывает в LastStampType значение SculptProperties->PrimaryBrushType
```

<a id="sym-666788"></a>

## UDynamicMeshSculptTool::PreviousHistoryBrushModeAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2415 · function

```
void UDynamicMeshSculptTool::PreviousHistoryBrushModeAction()
```

AST · строки 2415–2423

```
2417 Если (BrushTypeHistoryIndex > 0)
2419   Операция — BrushTypeHistoryIndex--
2420   Записывает в SculptProperties->PrimaryBrushType значение BrushTypeHistory[BrushTypeHistoryIndex]
2421   Записывает в LastStampType значение SculptProperties->PrimaryBrushType
```

<a id="sym-666789"></a>

## UDynamicMeshSculptTool::RegisterActions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2425 · function

```
void UDynamicMeshSculptTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

AST · строки 2425–2535

```
2427 Объявляет — constexpr EToolActionKeyRepeatMode KeyRepeatOnBrushAdjust = EToolActionKeyRepeatMode::Enabled;
2428 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::IncreaseBrushSize, TEXT("SculptIncreaseRadius"), LOCTEXT("SculptIncreaseRadius", "Increase Sculpt Radius"), LOCTEXT("SculptIncreaseRadiusTooltip", "Increase radius of sculpting brush"), EModifierKey::None, EKeys::RightBracket, [this]() { IncreaseBrushRadiusAction(); }, KeyRepeatOnBrushAdjust)
2436 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::DecreaseBrushSize, TEXT("SculptDecreaseRadius"), LOCTEXT("SculptDecreaseRadius", "Decrease Sculpt Radius"), LOCTEXT("SculptDecreaseRadiusTooltip", "Decrease radius of sculpting brush"), EModifierKey::None, EKeys::LeftBracket, [this]() { DecreaseBrushRadiusAction(); }, KeyRepeatOnBrushAdjust)
2459 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 50, TEXT("SculptIncreaseSize"), LOCTEXT("SculptIncreaseSize", "Increase Size"), LOCTEXT("SculptIncreaseSizeTooltip", "Increase Brush Size"), EModifierKey::None, EKeys::D, [this]() { IncreaseBrushRadiusAction(); })
2466 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 51, TEXT("SculptDecreaseSize"), LOCTEXT("SculptDecreaseSize", "Decrease Size"), LOCTEXT("SculptDecreaseSizeTooltip", "Decrease Brush Size"), EModifierKey::None, EKeys::S, [this]() { DecreaseBrushRadiusAction(); })
2473 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 52, TEXT("SculptIncreaseSizeSmallStep"), LOCTEXT("SculptIncreaseSize", "Increase Size"), LOCTEXT("SculptIncreaseSizeTooltip", "Increase Brush Size"), EModifierKey::Shift, EKeys::D, [this]() { IncreaseBrushRadiusSmallStepAction(); })
2480 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 53, TEXT("SculptDecreaseSizeSmallStemp"), LOCTEXT("SculptDecreaseSize", "Decrease Size"), LOCTEXT("SculptDecreaseSizeTooltip", "Decrease Brush Size"), EModifierKey::Shift, EKeys::S, [this]() { DecreaseBrushRadiusSmallStepAction(); })
2490 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 60, TEXT("SculptIncreaseSpeed"), LOCTEXT("SculptIncreaseSpeed", "Increase Speed"), LOCTEXT("SculptIncreaseSpeedTooltip", "Increase Brush Speed"), EModifierKey::None, EKeys::E, [this]() { IncreaseBrushSpeedAction(); })
2497 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 61, TEXT("SculptDecreaseSpeed"), LOCTEXT("SculptDecreaseSpeed", "Decrease Speed"), LOCTEXT("SculptDecreaseSpeedTooltip", "Decrease Brush Speed"), EModifierKey::None, EKeys::W, [this]() { DecreaseBrushSpeedAction(); })
2506 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::ToggleWireframe, TEXT("ToggleWireframe"), LOCTEXT("ToggleWireframe", "Toggle Wireframe"), LOCTEXT("ToggleWireframeTooltip", "Toggle visibility of wireframe overlay"), EModifierKey::Alt, EKeys::W, [this]() { ViewProperties->bShowWireframe = !ViewProperties->bShowWireframe; })
2514 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 100, TEXT("SetSculptWorkSurfacePosNormal"), LOCTEXT("SetSculptWorkSurfacePosNormal", "Reorient Work Surface"), LOCTEXT("SetSculptWorkSurfacePosNormalTooltip", "Move the Sculpting Work Plane/Surface to Position and Normal of World hit point under cursor"), EModifierKey::Shift, EKeys::T, [this]() { PendingWorkPlaneUpdate = EPendingWorkPlaneUpdate::MoveToHitPositionNormal; })
2521 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 101, TEXT("SetSculptWorkSurfacePos"), LOCTEXT("SetSculptWorkSurfacePos", "Reposition Work Surface"), LOCTEXT("SetSculptWorkSurfacePosTooltip", "Move the Sculpting Work Plane/Surface to World hit point under cursor (keep current Orientation)"), EModifierKey::None, EKeys::T, [this]() { PendingWorkPlaneUpdate = EPendingWorkPlaneUpdate::MoveToHitPosition; })
2528 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 102, TEXT("SetSculptWorkSurfaceView"), LOCTEXT("SetSculptWorkSurfaceView", "View-Align Work Surface"), LOCTEXT("SetSculptWorkSurfaceViewTooltip", "Move the Sculpting Work Plane/Surface to World hit point under cursor and align to View"), EModifierKey::Control | EModifierKey::Shift, EKeys::T, [this]() { PendingWorkPlaneUpdate = EPendingWorkPlaneUpdate::MoveToHitPositionViewAligned; })
```

<a id="sym-666790"></a>

## UDynamicMeshSculptTool::RegisterActions::__anonda253a803c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2433 · function

```
UDynamicMeshSculptTool::RegisterActions::__anonda253a803c02()
```

Лямбда AST · строки 2433–2433

```
2433 Захват лямбды — [this]
2433 Вызывает IncreaseBrushRadiusAction()
```

<a id="sym-666791"></a>

## UDynamicMeshSculptTool::RegisterActions::__anonda253a803d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2441 · function

```
UDynamicMeshSculptTool::RegisterActions::__anonda253a803d02()
```

Лямбда AST · строки 2441–2441

```
2441 Захват лямбды — [this]
2441 Вызывает DecreaseBrushRadiusAction()
```

<a id="sym-666792"></a>

## UDynamicMeshSculptTool::RegisterActions::__anonda253a803e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2464 · function

```
UDynamicMeshSculptTool::RegisterActions::__anonda253a803e02()
```

Лямбда AST · строки 2464–2464

```
2464 Захват лямбды — [this]
2464 Вызывает IncreaseBrushRadiusAction()
```

<a id="sym-666793"></a>

## UDynamicMeshSculptTool::RegisterActions::__anonda253a803f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2471 · function

```
UDynamicMeshSculptTool::RegisterActions::__anonda253a803f02()
```

Лямбда AST · строки 2471–2471

```
2471 Захват лямбды — [this]
2471 Вызывает DecreaseBrushRadiusAction()
```

<a id="sym-666794"></a>

## UDynamicMeshSculptTool::RegisterActions::__anonda253a804002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2478 · function

```
UDynamicMeshSculptTool::RegisterActions::__anonda253a804002()
```

Лямбда AST · строки 2478–2478

```
2478 Захват лямбды — [this]
2478 Вызывает IncreaseBrushRadiusSmallStepAction()
```

<a id="sym-666795"></a>

## UDynamicMeshSculptTool::RegisterActions::__anonda253a804102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2485 · function

```
UDynamicMeshSculptTool::RegisterActions::__anonda253a804102()
```

Лямбда AST · строки 2485–2485

```
2485 Захват лямбды — [this]
2485 Вызывает DecreaseBrushRadiusSmallStepAction()
```

<a id="sym-666796"></a>

## UDynamicMeshSculptTool::RegisterActions::__anonda253a804202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2495 · function

```
UDynamicMeshSculptTool::RegisterActions::__anonda253a804202()
```

Лямбда AST · строки 2495–2495

```
2495 Захват лямбды — [this]
2495 Вызывает IncreaseBrushSpeedAction()
```

<a id="sym-666797"></a>

## UDynamicMeshSculptTool::RegisterActions::__anonda253a804302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2502 · function

```
UDynamicMeshSculptTool::RegisterActions::__anonda253a804302()
```

Лямбда AST · строки 2502–2502

```
2502 Захват лямбды — [this]
2502 Вызывает DecreaseBrushSpeedAction()
```

<a id="sym-666798"></a>

## UDynamicMeshSculptTool::RegisterActions::__anonda253a804402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2511 · function

```
UDynamicMeshSculptTool::RegisterActions::__anonda253a804402()
```

Лямбда AST · строки 2511–2511

```
2511 Захват лямбды — [this]
2511 Записывает в ViewProperties->bShowWireframe значение !ViewProperties->bShowWireframe
```

<a id="sym-666799"></a>

## UDynamicMeshSculptTool::RegisterActions::__anonda253a804502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2519 · function

```
UDynamicMeshSculptTool::RegisterActions::__anonda253a804502()
```

Лямбда AST · строки 2519–2519

```
2519 Захват лямбды — [this]
2519 Записывает в PendingWorkPlaneUpdate значение EPendingWorkPlaneUpdate::MoveToHitPositionNormal
```

<a id="sym-666800"></a>

## UDynamicMeshSculptTool::RegisterActions::__anonda253a804602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2526 · function

```
UDynamicMeshSculptTool::RegisterActions::__anonda253a804602()
```

Лямбда AST · строки 2526–2526

```
2526 Захват лямбды — [this]
2526 Записывает в PendingWorkPlaneUpdate значение EPendingWorkPlaneUpdate::MoveToHitPosition
```

<a id="sym-666801"></a>

## UDynamicMeshSculptTool::RegisterActions::__anonda253a804702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2533 · function

```
UDynamicMeshSculptTool::RegisterActions::__anonda253a804702()
```

Лямбда AST · строки 2533–2533

```
2533 Захват лямбды — [this]
2533 Записывает в PendingWorkPlaneUpdate значение EPendingWorkPlaneUpdate::MoveToHitPositionViewAligned
```

<a id="sym-666802"></a>

## UDynamicMeshSculptTool::BeginChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2540 · function

```
void UDynamicMeshSculptTool::BeginChange(bool bIsVertexChange)
```

AST · строки 2540–2554

```
2542 Вызывает check(ActiveVertexChange == nullptr)
2543 Вызывает check(ActiveMeshChange == nullptr)
2544 Вызывает LongTransactions.Open(LOCTEXT("MeshSculptChange", "Brush Stroke"), GetToolManager())
2545 Если (bIsVertexChange)
2547   Записывает в ActiveVertexChange значение new FMeshVertexChangeBuilder()
2549 Иначе
2551   Записывает в ActiveMeshChange значение new FDynamicMeshChangeTracker(DynamicMeshComponent->GetMesh())
2552   Вызывает ActiveMeshChange->BeginChange()
```

<a id="sym-666803"></a>

## UDynamicMeshSculptTool::EndChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2556 · function

```
void UDynamicMeshSculptTool::EndChange()
```

AST · строки 2556–2578

```
2558 Если (ActiveVertexChange != nullptr)
2560   Вызывает GetToolManager()->EmitObjectChange(DynamicMeshComponent, MoveTemp(ActiveVertexChange->Change), LOCTEXT("MeshSculptChange", "Brush Stroke"))
2562   Операция — delete ActiveVertexChange
2563   Записывает в ActiveVertexChange значение nullptr
2566 Если (ActiveMeshChange != nullptr)
2568   Объявляет — FMeshChange* NewMeshChange = new FMeshChange();
2569   Записывает в NewMeshChange->DynamicMeshChange значение ActiveMeshChange->EndChange()
2571   Объявляет — TUniquePtr<FMeshChange> NewChange(NewMeshChange);
2572   Вызывает GetToolManager()->EmitObjectChange(DynamicMeshComponent, MoveTemp(NewChange), LOCTEXT("MeshSculptChange", "Brush Stroke"))
2573   Операция — delete ActiveMeshChange
2574   Записывает в ActiveMeshChange значение nullptr
2577 Вызывает LongTransactions.Close(GetToolManager())
```

<a id="sym-666804"></a>

## UDynamicMeshSculptTool::CancelChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2580 · function

```
void UDynamicMeshSculptTool::CancelChange()
```

AST · строки 2580–2588

```
2582 Вызывает LongTransactions.Close(GetToolManager())
2583 Операция — delete ActiveVertexChange
2584 Записывает в ActiveVertexChange значение nullptr
2586 Операция — delete ActiveMeshChange
2587 Записывает в ActiveMeshChange значение nullptr
```

<a id="sym-666805"></a>

## UDynamicMeshSculptTool::SaveActiveROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2590 · function

```
void UDynamicMeshSculptTool::SaveActiveROI()
```

AST · строки 2590–2597

```
2592 Если (ActiveMeshChange != nullptr)
2595   Вызывает ActiveMeshChange->SaveVertexOneRingTriangles(VertexROI, true)
```

<a id="sym-666806"></a>

## UDynamicMeshSculptTool::UpdateMaterialMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2600 · function

```
void UDynamicMeshSculptTool::UpdateMaterialMode(EMeshEditingMaterialModes MaterialMode)
```

AST · строки 2600–2670

```
2602 Если (MaterialMode == EMeshEditingMaterialModes::ExistingMaterial)
2604   Вызывает DynamicMeshComponent->ClearOverrideRenderMaterial()
2605   Вызывает DynamicMeshComponent->SetShadowsEnabled(UE::ToolTarget::GetTargetComponent(Target)->bCastDynamicShadow)
2606   Записывает в ActiveOverrideMaterial значение nullptr
2608 Иначе
2610   Если (MaterialMode == EMeshEditingMaterialModes::Custom)
2612     Если (ViewProperties->CustomMaterial.IsValid())
2614       Записывает в ActiveOverrideMaterial значение UMaterialInstanceDynamic::Create(ViewProperties->CustomMaterial.Get(), this)
2616     Иначе
2618       Вызывает DynamicMeshComponent->ClearOverrideRenderMaterial()
2619       Записывает в ActiveOverrideMaterial значение nullptr
2622   Иначе
2622     Если (MaterialMode == EMeshEditingMaterialModes::CustomImage)
2624       Записывает в ActiveOverrideMaterial значение ToolSetupUtil::GetCustomImageBasedSculptMaterial(GetToolManager(), ViewProperties->Image)
2625       Если (ViewProperties->Image != nullptr)
2627         Вызывает ActiveOverrideMaterial->SetTextureParameterValue(TEXT("ImageTexture"), ViewProperties->Image)
2630     Иначе
2630       Если (MaterialMode == EMeshEditingMaterialModes::Transparent)
2632         Записывает в ActiveOverrideMaterial значение ToolSetupUtil::GetTransparentSculptMaterial(GetToolManager(), ViewProperties->TransparentMaterialColor, ViewProperties->Opacity, ViewProperties->bTwoSided)
2635       Иначе
2637         Объявляет — UMaterialInterface* SculptMaterial = nullptr;
2638         Выбор ветви — switch (MaterialMode)
2640           Ветка EMeshEditingMaterialModes::Diffuse
2641             Записывает в SculptMaterial значение ToolSetupUtil::GetDefaultSculptMaterial(GetToolManager())
2642             Выходит из ближайшего цикла или switch — break;
2643           Ветка EMeshEditingMaterialModes::Grey
2644             Записывает в SculptMaterial значение ToolSetupUtil::GetImageBasedSculptMaterial(GetToolManager(), ToolSetupUtil::ImageMaterialType::DefaultBasic)
2645             Выходит из ближайшего цикла или switch — break;
2646           Ветка EMeshEditingMaterialModes::Soft
2647             Записывает в SculptMaterial значение ToolSetupUtil::GetImageBasedSculptMaterial(GetToolManager(), ToolSetupUtil::ImageMaterialType::DefaultSoft)
2648             Выходит из ближайшего цикла или switch — break;
2649           Ветка EMeshEditingMaterialModes::TangentNormal
2650             Записывает в SculptMaterial значение ToolSetupUtil::GetImageBasedSculptMaterial(GetToolManager(), ToolSetupUtil::ImageMaterialType::TangentNormalFromView)
2651             Выходит из ближайшего цикла или switch — break;
2652           Ветка EMeshEditingMaterialModes::VertexColor
2653             Записывает в SculptMaterial значение ToolSetupUtil::GetVertexColorMaterial(GetToolManager())
2654             Выходит из ближайшего цикла или switch — break;
2656         Если (SculptMaterial != nullptr)
2658           Записывает в ActiveOverrideMaterial значение UMaterialInstanceDynamic::Create(SculptMaterial, this)
2662   Если (ActiveOverrideMaterial != nullptr)
2664     Вызывает DynamicMeshComponent->SetOverrideRenderMaterial(ActiveOverrideMaterial)
2665     Вызывает ActiveOverrideMaterial->SetScalarParameterValue(TEXT("FlatShading"), (ViewProperties->bFlatShading) ? 1.0f : 0.0f)
2668   Вызывает DynamicMeshComponent->SetShadowsEnabled(false)
```

<a id="sym-666807"></a>

## UDynamicMeshSculptTool::UpdateFlatShadingSetting

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2673 · function

```
void UDynamicMeshSculptTool::UpdateFlatShadingSetting(bool bNewValue)
```

AST · строки 2673–2679

```
2675 Если (ActiveOverrideMaterial != nullptr)
2677   Вызывает ActiveOverrideMaterial->SetScalarParameterValue(TEXT("FlatShading"), (bNewValue) ? 1.0f : 0.0f)
```

<a id="sym-666808"></a>

## UDynamicMeshSculptTool::UpdateColorSetting

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2682 · function

```
void UDynamicMeshSculptTool::UpdateColorSetting(FLinearColor NewColor)
```

AST · строки 2682–2688

```
2684 Если (ActiveOverrideMaterial != nullptr)
2686   Вызывает ActiveOverrideMaterial->SetVectorParameterValue(TEXT("Color"), NewColor)
```

<a id="sym-666809"></a>

## UDynamicMeshSculptTool::UpdateOpacitySetting

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2690 · function

```
void UDynamicMeshSculptTool::UpdateOpacitySetting(double Opacity)
```

AST · строки 2690–2696

```
2692 Если (ActiveOverrideMaterial != nullptr)
2694   Вызывает ActiveOverrideMaterial->SetScalarParameterValue(TEXT("Opacity"), Opacity)
```

<a id="sym-666810"></a>

## UDynamicMeshSculptTool::UpdateTwoSidedSetting

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2698 · function

```
void UDynamicMeshSculptTool::UpdateTwoSidedSetting(bool bOn)
```

AST · строки 2698–2706

```
2700 Записывает в ActiveOverrideMaterial значение ToolSetupUtil::GetTransparentSculptMaterial(GetToolManager(), ViewProperties->TransparentMaterialColor, ViewProperties->Opacity, bOn)
2702 Если (ActiveOverrideMaterial)
2704   Вызывает DynamicMeshComponent->SetOverrideRenderMaterial(ActiveOverrideMaterial)
```

<a id="sym-666811"></a>

## UDynamicMeshSculptTool::UpdateCustomMaterial

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2708 · function

```
void UDynamicMeshSculptTool::UpdateCustomMaterial(TWeakObjectPtr<UMaterialInterface> NewMaterial)
```

AST · строки 2708–2723

```
2710 Если (ViewProperties->MaterialMode == EMeshEditingMaterialModes::Custom)
2712   Если (NewMaterial.IsValid())
2714     Записывает в ActiveOverrideMaterial значение UMaterialInstanceDynamic::Create(NewMaterial.Get(), this)
2715     Вызывает DynamicMeshComponent->SetOverrideRenderMaterial(ActiveOverrideMaterial)
2717   Иначе
2719     Вызывает DynamicMeshComponent->ClearOverrideRenderMaterial()
2720     Записывает в ActiveOverrideMaterial значение nullptr
```

<a id="sym-666812"></a>

## UDynamicMeshSculptTool::UpdateImageSetting

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2725 · function

```
void UDynamicMeshSculptTool::UpdateImageSetting(UTexture2D * NewImage)
```

AST · строки 2725–2731

```
2727 Если (ActiveOverrideMaterial != nullptr)
2729   Вызывает ActiveOverrideMaterial->SetTextureParameterValue(TEXT("ImageTexture"), NewImage)
```

<a id="sym-666813"></a>

## UDynamicMeshSculptTool::UpdateBrushType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2733 · function

```
void UDynamicMeshSculptTool::UpdateBrushType(EDynamicMeshSculptBrushType BrushType)
```

AST · строки 2733–2753

```
2735 Объявляет — static const FText BaseMessage = LOCTEXT("OnStartSculptTool", "Hold Shift to Smooth, Ctrl to Invert (where applicable). [/] and S/D change Size (+Shift to small-step), W/E changes Strength.");
2736 Объявляет — FTextBuilder Builder;
2737 Вызывает Builder.AppendLine(BaseMessage)
2739 Вызывает SetToolPropertySourceEnabled(GizmoProperties, false)
2740 Вызывает SetToolPropertySourceEnabled(SculptMaxBrushProperties, false)
2742 Если (BrushType == EDynamicMeshSculptBrushType::FixedPlane)
2744   Вызывает Builder.AppendLine(LOCTEXT("FixedPlaneTip", "Use T to reposition Work Plane at cursor, Shift+T to align to Normal, Ctrl+Shift+T to align to View"))
2745   Вызывает SetToolPropertySourceEnabled(GizmoProperties, true)
2747 Если (BrushType == EDynamicMeshSculptBrushType::SculptMax)
2749   Вызывает SetToolPropertySourceEnabled(SculptMaxBrushProperties, true)
2752 Вызывает GetToolManager()->DisplayMessage(Builder.ToText(), EToolMessageLevel::UserNotification)
```

<a id="sym-666814"></a>

## UDynamicMeshSculptTool::SetFixedSculptPlaneFromWorldPos

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2756 · function

```
void UDynamicMeshSculptTool::SetFixedSculptPlaneFromWorldPos(const FVector & Position,const FVector & Normal,EPendingWorkPlaneUpdate UpdateType)
```

AST · строки 2756–2781

```
2758 Если (UpdateType == EPendingWorkPlaneUpdate::MoveToHitPositionNormal)
2760   Вызывает UpdateFixedSculptPlanePosition(Position)
2761   Объявляет — FFrame3d CurFrame(FVector::ZeroVector, GizmoProperties->Rotation);
2762   Вызывает CurFrame.AlignAxis(2, (FVector3d)Normal )
2763   Вызывает UpdateFixedSculptPlaneRotation( (FQuat)CurFrame.Rotation )
2765 Иначе
2765   Если (UpdateType == EPendingWorkPlaneUpdate::MoveToHitPositionViewAligned)
2767     Вызывает UpdateFixedSculptPlanePosition(Position)
2768     Объявляет — FFrame3d CurFrame(FVector::ZeroVector, GizmoProperties->Rotation);
2769     Вызывает CurFrame.AlignAxis(2, -(FVector3d)CameraState.Forward())
2770     Вызывает UpdateFixedSculptPlaneRotation((FQuat)CurFrame.Rotation)
2772   Иначе
2774     Вызывает UpdateFixedSculptPlanePosition(Position)
2777 Если (PlaneTransformGizmo != nullptr)
2779   Вызывает PlaneTransformGizmo->SetNewGizmoTransform(FTransform(GizmoProperties->Rotation, GizmoProperties->Position))
```

<a id="sym-666815"></a>

## UDynamicMeshSculptTool::PlaneTransformChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2783 · function

```
void UDynamicMeshSculptTool::PlaneTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

AST · строки 2783–2787

```
2785 Вызывает UpdateFixedSculptPlaneRotation(Transform.GetRotation())
2786 Вызывает UpdateFixedSculptPlanePosition(Transform.GetLocation())
```

<a id="sym-666816"></a>

## UDynamicMeshSculptTool::UpdateFixedSculptPlanePosition

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2789 · function

```
void UDynamicMeshSculptTool::UpdateFixedSculptPlanePosition(const FVector & Position)
```

AST · строки 2789–2793

```
2791 Записывает в GizmoProperties->Position значение Position
2792 Вызывает GizmoPositionWatcher.SilentUpdate()
```

<a id="sym-666817"></a>

## UDynamicMeshSculptTool::UpdateFixedSculptPlaneRotation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2795 · function

```
void UDynamicMeshSculptTool::UpdateFixedSculptPlaneRotation(const FQuat & Rotation)
```

AST · строки 2795–2799

```
2797 Записывает в GizmoProperties->Rotation значение Rotation
2798 Вызывает GizmoRotationWatcher.SilentUpdate()
```

<a id="sym-666818"></a>

## UDynamicMeshSculptTool::UpdateGizmoFromProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2801 · function

```
void UDynamicMeshSculptTool::UpdateGizmoFromProperties()
```

AST · строки 2801–2807

```
2803 Если (PlaneTransformGizmo != nullptr)
2805   Вызывает PlaneTransformGizmo->SetNewGizmoTransform(FTransform(GizmoProperties->Rotation, GizmoProperties->Position))
```

<a id="sym-666819"></a>

## UDynamicMeshSculptTool::UpdateFixedPlaneGizmoVisibility

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2809 · function

```
void UDynamicMeshSculptTool::UpdateFixedPlaneGizmoVisibility(bool bVisible)
```

AST · строки 2809–2831

```
2811 Если (bVisible == false)
2813   Если (PlaneTransformGizmo != nullptr)
2815     Вызывает GetToolManager()->GetPairedGizmoManager()->DestroyGizmo(PlaneTransformGizmo)
2816     Записывает в PlaneTransformGizmo значение nullptr
2819 Иначе
2821   Если (PlaneTransformGizmo == nullptr)
2823     Записывает в PlaneTransformGizmo значение UE::TransformGizmoUtil::CreateCustomTransformGizmo(GetToolManager(), ETransformGizmoSubElements::StandardTranslateRotate, this)
2825     Записывает в PlaneTransformGizmo->bUseContextCoordinateSystem значение false
2826     Записывает в PlaneTransformGizmo->CurrentCoordinateSystem значение EToolContextCoordinateSystem::Local
2827     Вызывает PlaneTransformGizmo->SetActiveTarget(PlaneTransformProxy, GetToolManager())
2828     Вызывает PlaneTransformGizmo->ReinitializeGizmoTransform(FTransform(GizmoProperties->Rotation, GizmoProperties->Position))
```

<a id="sym-666820"></a>

## UDynamicMeshSculptTool::DiscardAttributes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/DynamicMeshSculptTool.cpp, строка 2835 · function

```
void UDynamicMeshSculptTool::DiscardAttributes()
```

AST · строки 2835–2854

```
2837 Объявляет — TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> BeforeMesh = MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(*DynamicMeshComponent->GetMesh());
2838 Объявляет — TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> AfterMesh = MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(*BeforeMesh);
2841 Вызывает AfterMesh->DiscardAttributes()
2842 Вызывает AfterMesh->EnableAttributes()
2843 Вызывает FMeshNormals::InitializeOverlayToPerVertexNormals(AfterMesh->Attributes()->PrimaryNormals(), false)
2845 Объявляет — TUniquePtr<FMeshReplacementChange> ReplaceChange = MakeUnique<FMeshReplacementChange>(BeforeMesh, AfterMesh);
2846 Вызывает DynamicMeshComponent->ApplyChange(ReplaceChange.Get(), false)
2850 Вызывает GetToolManager()->EmitObjectChange(DynamicMeshComponent, MoveTemp(ReplaceChange), LOCTEXT("SculptDiscardAttribsChange", "Discard Attributes"))
2853 Вызывает GetToolManager()->DisplayMessage(FText(), EToolMessageLevel::UserWarning)
```

<a id="sym-666821"></a>

## EditMeshPolygonsToolLocals::GetPropertyCacheIdentifier

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 86 · function

```
FString EditMeshPolygonsToolLocals::GetPropertyCacheIdentifier(bool bTriangleMode)
```

AST · строки 86–89

```
88 Возвращает bTriangleMode ? TEXT("TriEditTool") : TEXT("PolyEditTool")
```

<a id="sym-666822"></a>

## EditMeshPolygonsToolLocals::FExtraCornerChange::FExtraCornerChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 111 · function

```
EditMeshPolygonsToolLocals::FExtraCornerChange::FExtraCornerChange(const TSet<int32> & BeforeIn,const TSet<int32> & AfterIn)
```

AST · строки 111–115

```
112 Инициализирует — : Before(BeforeIn) , After(AfterIn)
114 Пустое тело функции.
```

<a id="sym-666823"></a>

## EditMeshPolygonsToolLocals::FExtraCornerChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 116 · function

```
void EditMeshPolygonsToolLocals::FExtraCornerChange::Apply(UObject * Object)
```

AST · строки 116–119

```
118 Вызывает Cast<UEditMeshPolygonsTool>(Object)->RebuildTopologyWithGivenExtraCorners(After)
```

<a id="sym-666824"></a>

## EditMeshPolygonsToolLocals::FExtraCornerChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 120 · function

```
void EditMeshPolygonsToolLocals::FExtraCornerChange::Revert(UObject * Object)
```

AST · строки 120–123

```
122 Вызывает Cast<UEditMeshPolygonsTool>(Object)->RebuildTopologyWithGivenExtraCorners(Before)
```

<a id="sym-666825"></a>

## EditMeshPolygonsToolLocals::FExtraCornerChange::HasExpired

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 124 · function

```
bool EditMeshPolygonsToolLocals::FExtraCornerChange::HasExpired(UObject * Object) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 124–127

```
126 Возвращает false
```

<a id="sym-666826"></a>

## EditMeshPolygonsToolLocals::FExtraCornerChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 128 · function

```
FString EditMeshPolygonsToolLocals::FExtraCornerChange::ToString() const
```

Возвращает результат TEXT с аргументами "FExtraCornerChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает TEXT("FExtraCornerChange")
```

<a id="sym-666827"></a>

## EditMeshPolygonsToolLocals::ConvertCornerSelectionToGroupEdgeSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 142 · function

```
void EditMeshPolygonsToolLocals::ConvertCornerSelectionToGroupEdgeSelection(const FGroupTopology * Topology,const TSet<int32> & CornerIDs,TSet<int32> & GroupEdgeIDs)
```

AST · строки 142–156

```
144 Перебор — for (int32 CornerID : CornerIDs)
146   Вызывает Topology->ForCornerNbrEdges(CornerID, [CornerID, &CornerIDs, &GroupEdgeIDs, Topology](int32 EdgeID) { if (CornerIDs.Contains(Topology->Edges[EdgeID].EndpointCorners.A) && CornerIDs.Contains(Topology->Edges[EdgeID].EndpointCorners.B)) { GroupEdgeIDs.Add(EdgeID); } return true; })
```

<a id="sym-666828"></a>

## EditMeshPolygonsToolLocals::ConvertCornerSelectionToGroupEdgeSelection::__anon1428ed610102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 147 · function

```
EditMeshPolygonsToolLocals::ConvertCornerSelectionToGroupEdgeSelection::__anon1428ed610102(int32 EdgeID)
```

Лямбда AST · строки 147–154

```
146 Захват лямбды — [CornerID, &CornerIDs, &GroupEdgeIDs, Topology]
148 Если (CornerIDs.Contains(Topology->Edges[EdgeID].EndpointCorners.A) && CornerIDs.Contains(Topology->Edges[EdgeID].EndpointCorners.B))
151   Вызывает GroupEdgeIDs.Add(EdgeID)
153 Возвращает true
```

<a id="sym-666829"></a>

## EditMeshPolygonsToolLocals::LinkBoundaryGroupEdges

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 178 · function

```
bool EditMeshPolygonsToolLocals::LinkBoundaryGroupEdges(const FGroupTopology * Topology,const FDynamicMesh3 * Mesh,const TArray<int32> & GroupEdgesIn,TArray<int32> & GroupEdgesAOut,TArray<int32> & GroupEdgesBOut,bool & bShouldReverseAForIteration)
```

AST · строки 178–328

```
182 Если (GroupEdgesIn.IsEmpty() || !Topology || !Mesh)
184   Возвращает false
187 Записывает в bShouldReverseAForIteration значение false
188 Если (GroupEdgesIn.Num() == 1)
190   Вызывает GroupEdgesAOut.Add(GroupEdgesIn[0])
191   Возвращает Topology->IsIsolatedLoop(GroupEdgesAOut[0])
194 Перебор — for (int32 GroupEdgeID : GroupEdgesIn)
196   Если (Topology->IsIsolatedLoop(GroupEdgeID) || !Topology->IsBoundaryEdge(GroupEdgeID))
198     Возвращает false
202 Если (GroupEdgesIn.Num() == 2)
204   Вызывает GroupEdgesAOut.Add(GroupEdgesIn[0])
205   Вызывает GroupEdgesBOut.Add(GroupEdgesIn[1])
206   Возвращает true
212 Объявляет — TMap<int32, FIndex2i> EdgeToStartEnd;
214 Объявляет — TMap<TPair<int32, bool>, int32> StartEndToEdge;
215 Перебор — for (int32 GroupEdgeID : GroupEdgesIn)
217   Объявляет — const FEdgeSpan& Span = Topology->Edges[GroupEdgeID].Span;
218   Объявляет — FIndex2i OrientedEdgeVids = Mesh->GetOrientedBoundaryEdgeV(Span.Edges[0]);
219   Объявляет — bool bReversed = OrientedEdgeVids.A != Span.Vertices[0];
221   Объявляет — TPair<int32, bool> KeyForFirst(Span.Vertices[0], !bReversed);
222   Объявляет — TPair<int32, bool> KeyForLast(Span.Vertices.Last(), bReversed);
223   Если (StartEndToEdge.Contains(KeyForFirst) || StartEndToEdge.Contains(KeyForLast))
227     Возвращает false
229   Вызывает StartEndToEdge.Add(KeyForFirst, GroupEdgeID)
230   Вызывает StartEndToEdge.Add(KeyForLast, GroupEdgeID)
231   Вызывает EdgeToStartEnd.Add(GroupEdgeID, bReversed ? FIndex2i(Span.Vertices.Last(), Span.Vertices[0]) : FIndex2i(Span.Vertices[0], Span.Vertices.Last()))
235 Объявляет — TSet<int32> PartitionedEdges;
237 Объявляет — auto GetEdgeSequence = [&PartitionedEdges, &EdgeToStartEnd, &StartEndToEdge](int32 StartEdge, TArray<int32>& EdgeSequenceOut) { bool bAlreadyProcessed = false; PartitionedEdges.Add(StartEdge, &bAlreadyProcessed); if (bAlreadyProcessed) return; // Go backwards and forwards through the graph to get our adjoining edges. // We'll start by going backwards (we'll reverse this output in a bit so that it is in the correct order) FIndex2i StartEnd = EdgeToStartEnd[StartEdge]; int32 CurrentEndpoint = StartEnd.A; while (int32* CurrentEdge = StartEndToEdge.Find(TPair<int32, bool>(CurrentEndpoint, false))) { PartitionedEdges.Add(*CurrentEdge, &bAlreadyProcessed); if (bAlreadyProcessed) break; EdgeSequenceOut.Add(*CurrentEdge); CurrentEndpoint = EdgeToStartEnd[*CurrentEdge].A; } Algo::Reverse(EdgeSequenceOut); // Now that we have the preceding edges, add this one and search forwards EdgeSequenceOut.Add(StartEdge); CurrentEndpoint = StartEnd.B; while (int32* CurrentEdge = StartEndToEdge.Find(TPair<int32, bool>(CurrentEndpoint, true))) { PartitionedEdges.Add(*CurrentEdge, &bAlreadyProcessed); if (bAlreadyProcessed) break; EdgeSequenceOut.Add(*CurrentEdge); CurrentEndpoint = EdgeToStartEnd[*CurrentEdge].B; } };
270 Перебор — for (int32 GroupEdgeID : GroupEdgesIn)
272   Если (PartitionedEdges.Contains(GroupEdgeID))
274     Переходит к следующей итерации — continue;
276   Если (GroupEdgesAOut.IsEmpty())
278     Вызывает GetEdgeSequence(GroupEdgeID, GroupEdgesAOut)
280   Иначе
280     Если (GroupEdgesBOut.IsEmpty())
282       Вызывает GetEdgeSequence(GroupEdgeID, GroupEdgesBOut)
284     Иначе
287       Возвращает false
291 Если (GroupEdgesBOut.IsEmpty())
294   Возвращает !GroupEdgesAOut.IsEmpty() && EdgeToStartEnd[GroupEdgesAOut[0]].A == EdgeToStartEnd[GroupEdgesAOut.Last()].B
309 Если (ensure(!GroupEdgesAOut.IsEmpty()))
311   Если (GroupEdgesAOut.Num() > GroupEdgesBOut.Num())
314     Записывает в bShouldReverseAForIteration значение GroupEdgesIn.IndexOfByKey(GroupEdgesAOut.Last()) < GroupEdgesIn.IndexOfByKey(GroupEdgesAOut[0])
316   Иначе
316     Если (GroupEdgesBOut.Num() > GroupEdgesAOut.Num())
320       Записывает в bShouldReverseAForIteration значение GroupEdgesIn.IndexOfByKey(GroupEdgesBOut[0]) < GroupEdgesIn.IndexOfByKey(GroupEdgesBOut.Last())
325 Возвращает !GroupEdgesAOut.IsEmpty() && EdgeToStartEnd[GroupEdgesAOut[0]].A != EdgeToStartEnd[GroupEdgesAOut.Last()].B && EdgeToStartEnd[GroupEdgesBOut[0]].A != EdgeToStartEnd[GroupEdgesBOut.Last()].B
```

<a id="sym-666830"></a>

## EditMeshPolygonsToolLocals::LinkBoundaryGroupEdges::__anon1428ed610202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 238 · function

```
EditMeshPolygonsToolLocals::LinkBoundaryGroupEdges::__anon1428ed610202(int32 StartEdge, TArray<int32>& EdgeSequenceOut)
```

Лямбда AST · строки 238–268

```
237 Захват лямбды — [&PartitionedEdges, &EdgeToStartEnd, &StartEndToEdge]
239 Объявляет — bool bAlreadyProcessed = false;
240 Вызывает PartitionedEdges.Add(StartEdge, &bAlreadyProcessed)
241 Если (bAlreadyProcessed)
241   Завершает вызов без значения
245 Объявляет — FIndex2i StartEnd = EdgeToStartEnd[StartEdge];
246 Объявляет — int32 CurrentEndpoint = StartEnd.A;
247 Цикл с условием — while (int32* CurrentEdge = StartEndToEdge.Find(TPair<int32, bool>(CurrentEndpoint, false)))
249   Вызывает PartitionedEdges.Add(*CurrentEdge, &bAlreadyProcessed)
250   Если (bAlreadyProcessed)
250     Выходит из ближайшего цикла или switch — break;
252   Вызывает EdgeSequenceOut.Add(*CurrentEdge)
253   Записывает в CurrentEndpoint значение EdgeToStartEnd[*CurrentEdge].A
255 Вызывает Algo::Reverse(EdgeSequenceOut)
258 Вызывает EdgeSequenceOut.Add(StartEdge)
259 Записывает в CurrentEndpoint значение StartEnd.B
260 Цикл с условием — while (int32* CurrentEdge = StartEndToEdge.Find(TPair<int32, bool>(CurrentEndpoint, true)))
262   Вызывает PartitionedEdges.Add(*CurrentEdge, &bAlreadyProcessed)
263   Если (bAlreadyProcessed)
263     Выходит из ближайшего цикла или switch — break;
265   Вызывает EdgeSequenceOut.Add(*CurrentEdge)
266   Записывает в CurrentEndpoint значение EdgeToStartEnd[*CurrentEdge].B
```

<a id="sym-666831"></a>

## EditMeshPolygonsToolLocals::RetriangulateGroups

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 331 · function

```
int32 EditMeshPolygonsToolLocals::RetriangulateGroups(FDynamicMesh3 * Mesh,FGroupTopology * Topology,TSet<int32> GroupIDs,FDynamicMeshChangeTracker & ChangeTracker)
```

AST · строки 331–392

```
333 Объявляет — FDynamicMeshEditor Editor(Mesh);
334 Объявляет — int32 NumCompleted = 0;
335 Перебор — for (int32 GroupID : GroupIDs)
337   Объявляет — const TArray<int32>& Triangles = Topology->GetGroupTriangles(GroupID);
338   Вызывает ChangeTracker.SaveTriangles(Triangles, true)
339   Объявляет — FMeshRegionBoundaryLoops RegionLoops(Mesh, Triangles, true);
340   Если (!RegionLoops.bFailed && RegionLoops.Loops.Num() == 1 && Triangles.Num() > 1)
342     Объявляет — TArray<FMeshRegionBoundaryLoops::VidOverlayMap<FVector2f>> VidUVMaps;
343     Если (Mesh->HasAttributes())
345       Объявляет — const FDynamicMeshAttributeSet* Attributes = Mesh->Attributes();
346       Цикл — for (int i = 0; i < Attributes->NumUVLayers(); ++i)
348         Вызывает VidUVMaps.Emplace()
349         Вызывает RegionLoops.GetLoopOverlayMap(RegionLoops.Loops[0], *Attributes->GetUVLayer(i), VidUVMaps.Last())
356     Объявляет — TArray<int32> OldVertices;
357     Вызывает UE::Geometry::TriangleToVertexIDs(Mesh, Triangles, OldVertices)
358     Вызывает Editor.RemoveTriangles(Topology->GetGroupTriangles(GroupID), false)
360     Вызывает RegionLoops.Loops[0].Reverse()
361     Объявляет — FSimpleHoleFiller Filler(Mesh, RegionLoops.Loops[0]);
362     Записывает в Filler.FillType значение FSimpleHoleFiller::EFillType::PolygonEarClipping
363     Вызывает Filler.Fill(GroupID)
366     Вызывает Algo::ForEachIf(OldVertices, [Mesh](int32 Vid) { return !Mesh->IsReferencedVertex(Vid); }, [Mesh](int32 Vid) { checkSlow(!Mesh->IsReferencedVertex(Vid)); constexpr bool bPreserveManifold = false; Mesh->RemoveVertex(Vid, bPreserveManifold); })
378     Если (Mesh->HasAttributes())
380       Объявляет — const FDynamicMeshAttributeSet* Attributes = Mesh->Attributes();
381       Цикл — for (int i = 0; i < Attributes->NumUVLayers(); ++i)
383         Вызывает RegionLoops.UpdateLoopOverlayMapValidity(VidUVMaps[i], *Attributes->GetUVLayer(i))
385       Вызывает Filler.UpdateAttributes(VidUVMaps)
388     Операция — NumCompleted++
391 Возвращает NumCompleted
```

<a id="sym-666832"></a>

## EditMeshPolygonsToolLocals::RetriangulateGroups::__anon1428ed610302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 368 · function

```
EditMeshPolygonsToolLocals::RetriangulateGroups::__anon1428ed610302(int32 Vid)
```

Лямбда AST · строки 368–370

```
367 Захват лямбды — [Mesh]
369 Возвращает !Mesh->IsReferencedVertex(Vid)
```

<a id="sym-666833"></a>

## EditMeshPolygonsToolLocals::RetriangulateGroups::__anon1428ed610402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 372 · function

```
EditMeshPolygonsToolLocals::RetriangulateGroups::__anon1428ed610402(int32 Vid)
```

Лямбда AST · строки 372–376

```
371 Захват лямбды — [Mesh]
373 Вызывает checkSlow(!Mesh->IsReferencedVertex(Vid))
374 Объявляет — constexpr bool bPreserveManifold = false;
375 Вызывает Mesh->RemoveVertex(Vid, bPreserveManifold)
```

<a id="sym-666834"></a>

## EditMeshPolygonsToolLocals::RemoveEdgeTrisIfNotLast

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 400 · function

```
bool EditMeshPolygonsToolLocals::RemoveEdgeTrisIfNotLast(FDynamicMesh3 & Mesh,int32 Eid)
```

AST · строки 400–420

```
402 Если (!Mesh.IsEdge(Eid))
404   Возвращает false
407 Объявляет — FIndex2i EdgeTids = Mesh.GetEdgeT(Eid);
409 Если (Mesh.TriangleCount() > 2 || (Mesh.TriangleCount() > 1 && EdgeTids.B == IndexConstants::InvalidID))
412   Вызывает Mesh.RemoveTriangle(EdgeTids.A)
413   Если (EdgeTids.B != IndexConstants::InvalidID)
415     Вызывает Mesh.RemoveTriangle(EdgeTids.B)
417   Возвращает true
419 Возвращает false
```

<a id="sym-666835"></a>

## UEditMeshPolygonsToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 428 · function

```
USingleTargetWithSelectionTool * UEditMeshPolygonsToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 428–431

```
430 Возвращает NewObject<UEditMeshPolygonsTool>(SceneState.ToolManager)
```

<a id="sym-666836"></a>

## UEditMeshPolygonsToolBuilder::InitializeNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 433 · function

```
void UEditMeshPolygonsToolBuilder::InitializeNewTool(USingleTargetWithSelectionTool * Tool,const FToolBuilderState & SceneState) const
```

AST · строки 433–441

```
435 Вызывает USingleTargetWithSelectionToolBuilder::InitializeNewTool(Tool, SceneState)
436 Объявляет — UEditMeshPolygonsTool* EditPolygonsTool = CastChecked<UEditMeshPolygonsTool>(Tool);
437 Если (bTriangleMode)
439   Вызывает EditPolygonsTool->EnableTriangleMode()
```

<a id="sym-666837"></a>

## UEditMeshPolygonsActionModeToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 444 · function

```
bool UEditMeshPolygonsActionModeToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 444–490

```
446 Если (UEditMeshPolygonsToolBuilder::CanBuildTool(SceneState))
448   Если ( UGeometrySelectionManager* SelectionManager = SceneState.ToolManager->GetContextObjectStore()->FindContext<UGeometrySelectionManager>() )
450     Объявляет — EGeometryTopologyType TopologyType = EGeometryTopologyType::Triangle;
451     Объявляет — EGeometryElementType ElementType = EGeometryElementType::Face;
452     Объявляет — int NumTargets;
453     Объявляет — bool bIsEmpty = false;
454     Вызывает SelectionManager->GetActiveSelectionInfo(TopologyType, ElementType, NumTargets, bIsEmpty)
457     Если (SelectionManager->GetMeshTopologyMode() == UGeometrySelectionManager::EMeshTopologyMode::None)
459       Записывает в TopologyType значение EGeometryTopologyType::Polygroup
462     Объявляет — bool bCanBuild = false;
463     Если (StartupAction == EEditMeshPolygonsToolActions::Extrude || StartupAction == EEditMeshPolygonsToolActions::PushPull || StartupAction == EEditMeshPolygonsToolActions::Offset || StartupAction == EEditMeshPolygonsToolActions::Inset || StartupAction == EEditMeshPolygonsToolActions::Outset || StartupAction == EEditMeshPolygonsToolActions::CutFaces)
470       Записывает в bCanBuild значение (TopologyType == EGeometryTopologyType::Polygroup && ElementType == EGeometryElementType::Face && bIsEmpty == false)
472     Иначе
472       Если (StartupAction == EEditMeshPolygonsToolActions::BevelAuto)
474         Записывает в bCanBuild значение (TopologyType == EGeometryTopologyType::Polygroup && ElementType != EGeometryElementType::Vertex && bIsEmpty == false)
476       Иначе
476         Если (StartupAction == EEditMeshPolygonsToolActions::ExtrudeEdges)
478           Записывает в bCanBuild значение (ElementType == EGeometryElementType::Edge && !bIsEmpty)
480         Иначе
480           Если ( StartupAction == EEditMeshPolygonsToolActions::SimplifyByGroups || StartupAction == EEditMeshPolygonsToolActions::InsertEdge || StartupAction == EEditMeshPolygonsToolActions::InsertEdgeLoop )
484             Записывает в bCanBuild значение (TopologyType == EGeometryTopologyType::Polygroup)
486     Возвращает bCanBuild
489 Возвращает false
```

<a id="sym-666838"></a>

## UEditMeshPolygonsActionModeToolBuilder::InitializeNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 493 · function

```
void UEditMeshPolygonsActionModeToolBuilder::InitializeNewTool(USingleTargetWithSelectionTool * Tool,const FToolBuilderState & SceneState) const
```

AST · строки 493–521

```
495 Вызывает UEditMeshPolygonsToolBuilder::InitializeNewTool(Tool, SceneState)
500 Если (UGeometrySelectionManager* SelectionManager = SceneState.ToolManager->GetContextObjectStore()->FindContext<UGeometrySelectionManager>())
504   Если (SelectionManager->GetMeshTopologyMode() == UGeometrySelectionManager::EMeshTopologyMode::Triangle)
506     Если (UEditMeshPolygonsTool* EditPolygonsTool = Cast<UEditMeshPolygonsTool>(Tool))
508       Вызывает EditPolygonsTool->EnableTriangleMode()
513 Объявляет — UEditMeshPolygonsTool* EditPolygonsTool = CastChecked<UEditMeshPolygonsTool>(Tool);
515 Объявляет — EEditMeshPolygonsToolActions UseAction = StartupAction;
516 Записывает в EditPolygonsTool->PostSetupFunction значение [UseAction](UEditMeshPolygonsTool* PolyTool) { PolyTool->SetToSelectionModeInterface(); PolyTool->RequestSingleShotAction(UseAction); }
```

<a id="sym-666839"></a>

## UEditMeshPolygonsActionModeToolBuilder::InitializeNewTool::__anon1428ed610502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 517 · function

```
UEditMeshPolygonsActionModeToolBuilder::InitializeNewTool::__anon1428ed610502(UEditMeshPolygonsTool* PolyTool)
```

Лямбда AST · строки 517–520

```
516 Захват лямбды — [UseAction]
518 Вызывает PolyTool->SetToSelectionModeInterface()
519 Вызывает PolyTool->RequestSingleShotAction(UseAction)
```

<a id="sym-666840"></a>

## UEditMeshPolygonsSelectionModeToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 525 · function

```
bool UEditMeshPolygonsSelectionModeToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 525–549

```
527 Если (UEditMeshPolygonsToolBuilder::CanBuildTool(SceneState))
529   Если ( UGeometrySelectionManager* SelectionManager = SceneState.ToolManager->GetContextObjectStore()->FindContext<UGeometrySelectionManager>() )
532     Если (SelectionManager->GetMeshTopologyMode() == UGeometrySelectionManager::EMeshTopologyMode::None)
534       Возвращает true
537     Объявляет — EGeometryTopologyType TopologyType = EGeometryTopologyType::Triangle;
538     Объявляет — EGeometryElementType ElementType = EGeometryElementType::Face;
539     Объявляет — int NumTargets;
540     Объявляет — bool bIsEmpty = false;
541     Вызывает SelectionManager->GetActiveSelectionInfo(TopologyType, ElementType, NumTargets, bIsEmpty)
542     Если (TopologyType == EGeometryTopologyType::Polygroup)
544       Возвращает ElementType != EGeometryElementType::Vertex
548 Возвращает false
```

<a id="sym-666841"></a>

## UEditMeshPolygonsSelectionModeToolBuilder::InitializeNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 551 · function

```
void UEditMeshPolygonsSelectionModeToolBuilder::InitializeNewTool(USingleTargetWithSelectionTool * Tool,const FToolBuilderState & SceneState) const
```

AST · строки 551–620

```
553 Вызывает UEditMeshPolygonsToolBuilder::InitializeNewTool(Tool, SceneState)
554 Объявляет — UEditMeshPolygonsTool* EditPolygonsTool = CastChecked<UEditMeshPolygonsTool>(Tool);
557 Если (UGeometrySelectionManager* SelectionManager = SceneState.ToolManager->GetContextObjectStore()->FindContext<UGeometrySelectionManager>())
559   Если (SelectionManager->GetMeshTopologyMode() == UGeometrySelectionManager::EMeshTopologyMode::None)
561     Завершает вызов без значения
565   Объявляет — EGeometryTopologyType TopologyType = EGeometryTopologyType::Triangle;
566   Объявляет — EGeometryElementType ElementType = EGeometryElementType::Face;
567   Объявляет — int NumTargets;
568   Объявляет — bool bIsEmpty = false;
569   Вызывает SelectionManager->GetActiveSelectionInfo(TopologyType, ElementType, NumTargets, bIsEmpty)
570   Если (TopologyType != EGeometryTopologyType::Polygroup)
572     Завершает вызов без значения
575   Объявляет — EEditMeshPolygonsToolSelectionMode UseMode = EEditMeshPolygonsToolSelectionMode::Faces;
576   Объявляет — bool bIsEdgeSelection = false;
577   Если (ElementType == EGeometryElementType::Edge)
579     Записывает в bIsEdgeSelection значение true
580     Записывает в UseMode значение EEditMeshPolygonsToolSelectionMode::Edges
582   Иначе
582     Если (ElementType == EGeometryElementType::Vertex)
584       Записывает в UseMode значение EEditMeshPolygonsToolSelectionMode::Vertices
587   Записывает в EditPolygonsTool->PostSetupFunction значение [UseMode, bIsEdgeSelection](UEditMeshPolygonsTool* PolyTool) { PolyTool->SetToolPropertySourceEnabled(PolyTool->EditActions, !bIsEdgeSelection); PolyTool->SetToolPropertySourceEnabled(PolyTool->EditEdgeActions, bIsEdgeSelection); PolyTool->SetToolPropertySourceEnabled(PolyTool->EditUVActions, !bIsEdgeSelection); PolyTool->SetToolPropertySourceEnabled(PolyTool->TopologyProperties, false); UPolygonSelectionMechanic* SelectionMechanic = PolyTool->SelectionMechanic; UMeshTopologySelectionMechanicProperties* SelectionProps = SelectionMechanic->Properties; SelectionProps->bSelectFaces = SelectionProps->bSelectEdges = SelectionProps->bSelectVertices = false; SelectionProps->bSelectEdgeLoops = SelectionProps->bSelectEdgeRings = false; switch (UseMode) { default: case EEditMeshPolygonsToolSelectionMode::Faces: SelectionProps->bSelectFaces = true; break; case EEditMeshPolygonsToolSelectionMode::Edges: SelectionProps->bSelectEdges = true; break; case EEditMeshPolygonsToolSelectionMode::Vertices: SelectionProps->bSelectVertices = true; break; } PolyTool->SetToolPropertySourceEnabled(SelectionProps, false); }
```

<a id="sym-666842"></a>

## UEditMeshPolygonsSelectionModeToolBuilder::InitializeNewTool::__anon1428ed610602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 588 · function

```
UEditMeshPolygonsSelectionModeToolBuilder::InitializeNewTool::__anon1428ed610602(UEditMeshPolygonsTool* PolyTool)
```

Лямбда AST · строки 588–615

```
587 Захват лямбды — [UseMode, bIsEdgeSelection]
589 Вызывает PolyTool->SetToolPropertySourceEnabled(PolyTool->EditActions, !bIsEdgeSelection)
590 Вызывает PolyTool->SetToolPropertySourceEnabled(PolyTool->EditEdgeActions, bIsEdgeSelection)
591 Вызывает PolyTool->SetToolPropertySourceEnabled(PolyTool->EditUVActions, !bIsEdgeSelection)
593 Вызывает PolyTool->SetToolPropertySourceEnabled(PolyTool->TopologyProperties, false)
595 Объявляет — UPolygonSelectionMechanic* SelectionMechanic = PolyTool->SelectionMechanic;
596 Объявляет — UMeshTopologySelectionMechanicProperties* SelectionProps = SelectionMechanic->Properties;
597 Записывает в SelectionProps->bSelectFaces значение SelectionProps->bSelectEdges = SelectionProps->bSelectVertices = false
598 Записывает в SelectionProps->bSelectEdgeLoops значение SelectionProps->bSelectEdgeRings = false
600 Выбор ветви — switch (UseMode)
602   Ветка default
603   Ветка EEditMeshPolygonsToolSelectionMode::Faces
604     Записывает в SelectionProps->bSelectFaces значение true
605     Выходит из ближайшего цикла или switch — break;
606   Ветка EEditMeshPolygonsToolSelectionMode::Edges
607     Записывает в SelectionProps->bSelectEdges значение true
608     Выходит из ближайшего цикла или switch — break;
609   Ветка EEditMeshPolygonsToolSelectionMode::Vertices
610     Записывает в SelectionProps->bSelectVertices значение true
611     Выходит из ближайшего цикла или switch — break;
614 Вызывает PolyTool->SetToolPropertySourceEnabled(SelectionProps, false)
```

<a id="sym-666843"></a>

## UEditMeshPolygonsTool::SetToSelectionModeInterface

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 623 · function

```
void UEditMeshPolygonsTool::SetToSelectionModeInterface()
```

AST · строки 623–628

```
625 Если (EditActions)
625   Вызывает SetToolPropertySourceEnabled(EditActions, false)
626 Если (EditEdgeActions)
626   Вызывает SetToolPropertySourceEnabled(EditEdgeActions, false)
627 Если (EditUVActions)
627   Вызывает SetToolPropertySourceEnabled(EditUVActions, false)
```

<a id="sym-666844"></a>

## UEditMeshPolygonsToolActionPropertySet::PostAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 632 · function

```
void UEditMeshPolygonsToolActionPropertySet::PostAction(EEditMeshPolygonsToolActions Action)
```

AST · строки 632–638

```
634 Если (ParentTool.IsValid())
636   Вызывает ParentTool->RequestAction(Action)
```

<a id="sym-666845"></a>

## UEditMeshPolygonsTool::UEditMeshPolygonsTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 644 · function

```
UEditMeshPolygonsTool::UEditMeshPolygonsTool()
```

AST · строки 644–647

```
646 Вызывает SetToolDisplayName(LOCTEXT("EditMeshPolygonsToolName", "PolyGroup Edit"))
```

<a id="sym-666846"></a>

## UEditMeshPolygonsTool::EnableTriangleMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 649 · function

```
void UEditMeshPolygonsTool::EnableTriangleMode()
```

AST · строки 649–653

```
651 Вызывает check(Preview == nullptr)
652 Записывает в bTriangleMode значение true
```

<a id="sym-666847"></a>

## UEditMeshPolygonsTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 655 · function

```
void UEditMeshPolygonsTool::Setup()
```

AST · строки 655–1053

```
657 Объявляет — using namespace EditMeshPolygonsToolLocals;
662 Объявляет — int32 MaxEdges = CVarEdgeLimit.GetValueOnGameThread();
664 Записывает в CurrentMesh значение MakeShared<FDynamicMesh3>(UE::ToolTarget::GetDynamicMeshCopy(Target))
665 Записывает в WorldTransform значение UE::ToolTarget::GetLocalToWorldTransform(Target)
666 Объявляет — FVector ScaleToBake = WorldTransform.GetScale();
667 Записывает в BakedTransform значение FTransformSRT3d(FQuaterniond::Identity(), FVector::Zero(), ScaleToBake)
668 Вызывает WorldTransform.SetScale(FVector::One())
669 Вызывает MeshTransforms::ApplyTransform(*CurrentMesh, BakedTransform, true)
671 Если (bTriangleMode)
673   Записывает в bToolDisabled значение CurrentMesh->EdgeCount() > MaxEdges
674   Если (bToolDisabled)
676     Вызывает GetToolManager()->DisplayMessage(FText::Format( LOCTEXT("TriEditTooManyEdges", "This tool is currently disallowed from operating on a mesh of this resolution. " "Current limit set by \"modeling.PolyEdit.EdgeLimit\" is {0} edges, and mesh has " "{1}. Limit can be changed but exists to avoid hanging the editor when trying to " "render too many edges using the current system, so make sure to save your work " "if you change the upper limit and try to edit a very dense mesh."), MaxEdges, CurrentMesh->EdgeCount()), EToolMessageLevel::UserError)
684     Завершает вызов без значения
687   Записывает в Topology значение MakeShared<FTriangleGroupTopology, ESPMode::ThreadSafe>(CurrentMesh.Get(), false)
689 Иначе
691   Записывает в Topology значение MakeShared<FGroupTopology, ESPMode::ThreadSafe>(CurrentMesh.Get(), false)
693   Записывает в Topology->ShouldAddExtraCornerAtVert значение [this](const FGroupTopology& GroupTopology, int32 Vid, const FIndex2i& AttachedGroupEdgeEids) { // Note: it's important that we don't use CurrentMesh here. It's possible that an activity might create a copy of // the topology that uses the same corner forcing function but points to a different mesh, so we want to use // whatever mesh the passed-in topology uses. return TopologyProperties->bAddExtraCorners && FGroupTopology::IsEdgeAngleSharp(GroupTopology.GetMesh(), Vid, AttachedGroupEdgeEids, ExtraCornerDotProductThreshold); }
704 Записывает в TopologyProperties значение NewObject<UPolyEditTopologyProperties>(this)
705 Вызывает TopologyProperties->Initialize(this)
706 Вызывает TopologyProperties->RestoreProperties(this, GetPropertyCacheIdentifier(bTriangleMode))
708 Объявляет — auto UpdateExtraCornerThreshold = [this]() { ExtraCornerDotProductThreshold = FMathd::Cos(TopologyProperties->ExtraCornerAngleThresholdDegrees * FMathd::DegToRad); };
709 Вызывает UpdateExtraCornerThreshold()
710 Вызывает TopologyProperties->WatchProperty(TopologyProperties->ExtraCornerAngleThresholdDegrees, // Note: it may seem tempting to auto-rebuild the topology as the user drags the threshold slider (rather than waiting for // the button click or next topology rebuild), but we have to transact corner additions/removals so that selection events in the // undo stack are able to refer to the same edges/corners (this is also why we store the current extra corners in FEditMeshPolygonsToolMeshChange). // In an ideal world, we would know the end of a slider drag and only transact at that point, but we don't have that. [this, UpdateExtraCornerThreshold](double) { UpdateExtraCornerThreshold(); })
717 Вызывает Topology->RebuildTopology()
719 Если (!bTriangleMode)
721   Объявляет — int32 NumEdgesToRender = 0;
722   Перебор — for (const FGroupTopology::FGroupEdge& Edge : Topology->Edges)
724     Обновляет NumEdgesToRender операцией += с Edge.Span.Edges.Num()
727   Записывает в bToolDisabled значение NumEdgesToRender > MaxEdges
728   Если (bToolDisabled)
730     Вызывает GetToolManager()->DisplayMessage(FText::Format( LOCTEXT("PolyEditTooManyEdges", "This tool is currently disallowed from operating on a group topology of this resolution. " "Current limit set by \"modeling.PolyEdit.EdgeLimit\" is {0} displayed edges, and topology has " "{1} edge segments to display. Limit can be changed, but it exists to avoid hanging the editor " "when trying to render too many edges using the current system, so make sure to save your work " "if you change the upper limit and try to edit a very complicated topology."), MaxEdges, NumEdgesToRender), EToolMessageLevel::UserError)
738     Завершает вызов без значения
743 Если (bTriangleMode)
745   Записывает в EditActions_Triangles значение NewObject<UEditMeshPolygonsToolActions_Triangles>()
746   Вызывает EditActions_Triangles->Initialize(this)
747   Вызывает AddToolPropertySource(EditActions_Triangles)
749   Записывает в EditEdgeActions_Triangles значение NewObject<UEditMeshPolygonsToolEdgeActions_Triangles>()
750   Вызывает EditEdgeActions_Triangles->Initialize(this)
751   Вызывает AddToolPropertySource(EditEdgeActions_Triangles)
753   Вызывает SetToolDisplayName(LOCTEXT("EditMeshTrianglesToolName", "Triangle Edit"))
754   Записывает в DefaultMessage значение PolyEditDefaultMessage
756 Иначе
758   Записывает в EditActions значение NewObject<UEditMeshPolygonsToolActions>()
759   Вызывает EditActions->Initialize(this)
760   Вызывает AddToolPropertySource(EditActions)
762   Записывает в EditEdgeActions значение NewObject<UEditMeshPolygonsToolEdgeActions>()
763   Вызывает EditEdgeActions->Initialize(this)
764   Вызывает AddToolPropertySource(EditEdgeActions)
766   Записывает в EditUVActions значение NewObject<UEditMeshPolygonsToolUVActions>()
767   Вызывает EditUVActions->Initialize(this)
768   Вызывает AddToolPropertySource(EditUVActions)
770   Записывает в DefaultMessage значение TriEditDefaultMessage
773 Вызывает GetToolManager()->DisplayMessage(DefaultMessage, EToolMessageLevel::UserNotification)
777 Вызывает GetToolManager()->DisplayMessage(FText(), EToolMessageLevel::UserWarning)
780 Записывает в CommonProps значение NewObject<UPolyEditCommonProperties>(this)
781 Вызывает CommonProps->RestoreProperties(this, GetPropertyCacheIdentifier(bTriangleMode))
783 Вызывает CommonProps->WatchProperty(CommonProps->LocalFrameMode, [this](ELocalFrameMode) { UpdateGizmoFrame(); })
785 Вызывает CommonProps->WatchProperty(CommonProps->bLockRotation, [this](bool) { LockedTransfomerFrame = LastTransformerFrame; })
787 Вызывает CommonProps->WatchProperty(CommonProps->bGizmoVisible, [this](bool) { if (!CurrentActivity) { UpdateGizmoVisibility(); ResetUserMessage(); } })
799 Вызывает CommonProps->SilentUpdateWatched()
802 Вызывает FMeshNormals::QuickComputeVertexNormals(*CurrentMesh)
805 Записывает в Preview значение NewObject<UMeshOpPreviewWithBackgroundCompute>()
806 Вызывает Preview->Setup(GetTargetWorld())
807 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(Preview->PreviewMesh, Target)
808 Вызывает Preview->PreviewMesh->SetTransform((FTransform)WorldTransform)
811 Записывает в Preview->PreviewMesh->bBuildSpatialDataStructure значение true
814 Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target);
815 Вызывает Preview->ConfigureMaterials(MaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()))
818 Объявляет — UMaterialInterface* SelectionMaterial = ToolSetupUtil::GetSelectionMaterial(FLinearColor::Yellow, GetToolManager());
819 Если (SelectionMaterial != nullptr)
823   Записывает в Preview->SecondaryMaterial значение SelectionMaterial
826 Вызывает Preview->PreviewMesh->EnableSecondaryTriangleBuffers( [this](const FDynamicMesh3* Mesh, int32 TriangleID) { return SelectionMechanic->GetActiveSelection().IsSelectedTriangle(Mesh, Topology.Get(), TriangleID); })
832 Вызывает Preview->PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
833 Вызывает Preview->PreviewMesh->UpdatePreview(CurrentMesh.Get())
834 Вызывает Preview->PreviewMesh->EnableWireframe(CommonProps->bShowWireframe)
835 Вызывает Preview->SetVisibility(true)
838 Записывает в MeshSpatial значение MakeShared<FDynamicMeshAABBTree3>()
839 Вызывает MeshSpatial->SetMesh(CurrentMesh.Get())
842 Записывает в SelectionMechanic значение NewObject<UPolygonSelectionMechanic>(this)
843 Записывает в SelectionMechanic->bAddSelectionFilterPropertiesToParentTool значение false
844 Вызывает SelectionMechanic->Setup(this)
845 Вызывает SelectionMechanic->SetShowSelectableCorners(CommonProps->bShowSelectableCorners)
846 Вызывает SelectionMechanic->Properties->RestoreProperties(this, GetPropertyCacheIdentifier(bTriangleMode))
847 Записывает в SelectionMechanic->Properties->bDisplayPolygroupReliantControls значение !bTriangleMode
848 Вызывает SelectionMechanic->OnSelectionChanged.AddUObject(this, &UEditMeshPolygonsTool::OnSelectionModifiedEvent)
849 Вызывает SelectionMechanic->OnFaceSelectionPreviewChanged.AddWeakLambda(this, [this]() { Preview->PreviewMesh->FastNotifySecondaryTrianglesChanged(); })
852 Если (bTriangleMode)
854   Записывает в SelectionMechanic->PolyEdgesRenderer.LineThickness значение 1.0
856 Вызывает SelectionMechanic->Initialize(CurrentMesh.Get(), (FTransform3d)Preview->PreviewMesh->GetTransform(), GetTargetWorld(), Topology.Get(), [this]() { return &GetSpatial(); } )
863 Вызывает LinearDeformer.Initialize(CurrentMesh.Get(), Topology.Get())
866 Если (HasGeometrySelection())
868   Объявляет — const FGeometrySelection& CurSelection = GetGeometrySelection();
870   Объявляет — FGeometrySelection ConvertedSelection;
871   Объявляет — const FGeometrySelection* UseSelection = &CurSelection;
872   Объявляет — bool bCanUseSelection = true;
874   Если (!bTriangleMode && CurSelection.TopologyType == EGeometryTopologyType::Polygroup && CurSelection.ElementType == EGeometryElementType::Edge && TopologyProperties->bAddExtraCorners)
879     Вызывает ConvertedSelection.InitializeTypes(EGeometryElementType::Edge, EGeometryTopologyType::Polygroup)
880     Объявляет — FGeometrySelection TempTriSelection;
881     Вызывает TempTriSelection.InitializeTypes(EGeometryElementType::Edge, EGeometryTopologyType::Triangle)
882     Объявляет — FGroupTopology GroupTopology(CurrentMesh.Get(), true);
883     Записывает в bCanUseSelection значение UE::Geometry::ConvertSelection(*CurrentMesh, &GroupTopology, CurSelection, TempTriSelection, EEnumerateSelectionConversionParams::ContainSelection)
884     Записывает в bCanUseSelection значение bCanUseSelection && UE::Geometry::ConvertSelection(*CurrentMesh, Topology.Get(), TempTriSelection, ConvertedSelection, EEnumerateSelectionConversionParams::ContainSelection)
885     Записывает в UseSelection значение &ConvertedSelection
888   Иначе
888     Если ((CurSelection.TopologyType == EGeometryTopologyType::Triangle) != bTriangleMode)
890       Вызывает ConvertedSelection.InitializeTypes(CurSelection.ElementType, bTriangleMode ? EGeometryTopologyType::Triangle : EGeometryTopologyType::Polygroup)
891       Объявляет — const FGroupTopology* UseTopology = Topology.Get();
893       Объявляет — FGroupTopology DefaultGroupTopology(CurrentMesh.Get(), false);
894       Если (bTriangleMode)
896         Вызывает DefaultGroupTopology.RebuildTopology()
897         Записывает в UseTopology значение &DefaultGroupTopology
899       Записывает в bCanUseSelection значение UE::Geometry::ConvertSelection(*CurrentMesh, UseTopology, CurSelection, ConvertedSelection, EEnumerateSelectionConversionParams::ContainSelection)
900       Записывает в UseSelection значение &ConvertedSelection
902   Если (bCanUseSelection && UseSelection->TopologyType == EGeometryTopologyType::Triangle && bTriangleMode)
904     Вызывает SelectionMechanic->SetSelection_AsTriangleTopology(*UseSelection)
906   Иначе
906     Если (bCanUseSelection && UseSelection->TopologyType == EGeometryTopologyType::Polygroup && bTriangleMode == false)
908       Вызывает SelectionMechanic->SetSelection_AsGroupTopology(*UseSelection)
912 Записывает в bSelectionStateDirty значение SelectionMechanic->HasSelection()
915 Объявляет — float BoundsMaxDim = CurrentMesh->GetBounds().MaxDim();
916 Если (BoundsMaxDim > 0)
918   Записывает в UVScaleFactor значение 1.0 / BoundsMaxDim
922 Записывает в ActivityContext значение NewObject<UPolyEditActivityContext>()
923 Записывает в ActivityContext->bTriangleMode значение bTriangleMode
924 Записывает в ActivityContext->CommonProperties значение CommonProps
925 Записывает в ActivityContext->CurrentMesh значение CurrentMesh
926 Записывает в ActivityContext->Preview значение Preview
927 Записывает в ActivityContext->CurrentTopology значение Topology
928 Записывает в ActivityContext->MeshSpatial значение MeshSpatial
929 Записывает в ActivityContext->SelectionMechanic значение SelectionMechanic
930 Записывает в ActivityContext->EmitActivityStart значение [this](const FText& TransactionLabel) { EmitActivityStart(TransactionLabel); }
934 Записывает в ActivityContext->EmitCurrentMeshChangeAndUpdate значение [this](const FText& TransactionLabel, TUniquePtr<UE::Geometry::FDynamicMeshChange> MeshChangeIn, const UE::Geometry::FGroupTopologySelection& OutputSelection) { EmitCurrentMeshChangeAndUpdate(TransactionLabel, MoveTemp(MeshChangeIn), OutputSelection); }
940 Вызывает GetToolManager()->GetContextObjectStore()->RemoveContextObjectsOfType(UPolyEditActivityContext::StaticClass())
941 Вызывает GetToolManager()->GetContextObjectStore()->AddContextObject(ActivityContext)
943 Записывает в ExtrudeActivity значение NewObject<UPolyEditExtrudeActivity>()
944 Вызывает ExtrudeActivity->Setup(this)
948 Записывает в InsetOutsetActivity значение NewObject<UPolyEditInsetOutsetActivity>()
949 Вызывает InsetOutsetActivity->Setup(this)
953 Записывает в CutFacesActivity значение NewObject<UPolyEditCutFacesActivity>()
954 Вызывает CutFacesActivity->Setup(this)
955 Вызывает ActivityLabels.Add(CutFacesActivity, LOCTEXT("CutFacesActivityLabel", "Cut Faces"))
956 Вызывает ActivityIconNames.Add(CutFacesActivity, "PolyEd.CutFaces")
958 Записывает в PlanarProjectionUVActivity значение NewObject<UPolyEditPlanarProjectionUVActivity>()
959 Вызывает PlanarProjectionUVActivity->Setup(this)
960 Вызывает ActivityLabels.Add(PlanarProjectionUVActivity, LOCTEXT("UVProjectActivityLabel", "UV Project"))
961 Вызывает ActivityIconNames.Add(PlanarProjectionUVActivity, "PolyEd.ProjectUVs")
963 Записывает в InsertEdgeLoopActivity значение NewObject<UPolyEditInsertEdgeLoopActivity>()
964 Вызывает InsertEdgeLoopActivity->Setup(this)
965 Вызывает ActivityLabels.Add(InsertEdgeLoopActivity, LOCTEXT("InsertEdgeLoopsActivityLabel", "Insert Edge Loops"))
966 Вызывает ActivityIconNames.Add(InsertEdgeLoopActivity, "PolyEd.InsertEdgeLoop")
968 Записывает в InsertEdgeActivity значение NewObject<UPolyEditInsertEdgeActivity>()
969 Вызывает InsertEdgeActivity->Setup(this)
970 Вызывает ActivityLabels.Add(InsertEdgeActivity, LOCTEXT("InsertEdgesActivityLabel", "Insert Edges"))
971 Вызывает ActivityIconNames.Add(InsertEdgeActivity, "PolyEd.InsertGroupEdge")
973 Записывает в BevelEdgeActivity значение NewObject<UPolyEditBevelEdgeActivity>()
974 Вызывает BevelEdgeActivity->Setup(this)
975 Вызывает ActivityLabels.Add(BevelEdgeActivity, LOCTEXT("BevelActivityLabel", "Bevel"))
976 Вызывает ActivityIconNames.Add(BevelEdgeActivity, "PolyEd.Bevel")
978 Записывает в ExtrudeEdgeActivity значение NewObject<UPolyEditExtrudeEdgeActivity>()
979 Вызывает ExtrudeEdgeActivity->Setup(this)
980 Вызывает ActivityLabels.Add(ExtrudeEdgeActivity, LOCTEXT("EdgeExtrudeActivityLabel", "Extrude Edges"))
981 Вызывает ActivityIconNames.Add(ExtrudeEdgeActivity, "PolyEd.ExtrudeEdge")
985 Вызывает AddToolPropertySource(SelectionMechanic->Properties)
986 Вызывает AddToolPropertySource(CommonProps)
987 Если (!bTriangleMode)
989   Вызывает AddToolPropertySource(TopologyProperties)
991 Иначе
994   Записывает в TopologyProperties->bAddExtraCorners значение false
998 Вызывает UE::ToolTarget::HideSourceObject(Target)
1000 Объявляет — UInteractiveGizmoManager* GizmoManager = GetToolManager()->GetPairedGizmoManager();
1002 Записывает в TransformGizmo значение UE::TransformGizmoUtil::CreateCustomRepositionableTransformGizmo(GizmoManager, ETransformGizmoSubElements::FullTranslateRotateScale, this)
1004 Если (ensure(TransformGizmo))
1007   Вызывает TransformGizmo->SetDisallowNegativeScaling(true)
1010   Вызывает TransformGizmo->SetIsNonUniformScaleAllowedFunction([]() { return true; })
1015   Записывает в TransformProxy значение NewObject<UTransformProxy>(this)
1016   Вызывает TransformProxy->OnTransformChanged.AddUObject(this, &UEditMeshPolygonsTool::OnGizmoTransformChanged)
1017   Вызывает TransformProxy->OnBeginTransformEdit.AddUObject(this, &UEditMeshPolygonsTool::OnBeginGizmoTransform)
1018   Вызывает TransformProxy->OnEndTransformEdit.AddUObject(this, &UEditMeshPolygonsTool::OnEndGizmoTransform)
1019   Вызывает TransformProxy->OnEndPivotEdit.AddWeakLambda(this, [this](UTransformProxy* Proxy) { LastTransformerFrame = FFrame3d(Proxy->GetTransform()); if (CommonProps->bLockRotation) { LockedTransfomerFrame = LastTransformerFrame; } })
1026   Вызывает TransformGizmo->SetActiveTarget(TransformProxy, GetToolManager())
1027   Вызывает TransformGizmo->SetVisibility(false)
1030 Записывает в DragAlignmentMechanic значение NewObject<UDragAlignmentMechanic>(this)
1031 Вызывает DragAlignmentMechanic->Setup(this)
1032 Вызывает DragAlignmentMechanic->InitializeDeformedMeshRayCast( [this]() { return &GetSpatial(); }, WorldTransform, &LinearDeformer)
1036 Если (TransformGizmo)
1038   Вызывает DragAlignmentMechanic->AddToGizmo(TransformGizmo)
1041 Если (Topology->Groups.Num() < 2)
1043   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("NoGroupsWarning", "This object has only a single Polygroup. Use the GrpGen, GrpPnt or TriSel (Create Polygroup) tools to modify PolyGroups."), EToolMessageLevel::UserWarning)
1049 Если (PostSetupFunction)
1051   Вызывает PostSetupFunction(this)
```

<a id="sym-666848"></a>

## UEditMeshPolygonsTool::Setup::__anon1428ed610702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 695 · function

```
UEditMeshPolygonsTool::Setup::__anon1428ed610702(const FGroupTopology& GroupTopology, int32 Vid, const FIndex2i& AttachedGroupEdgeEids)
```

Лямбда AST · строки 695–701

```
694 Захват лямбды — [this]
699 Возвращает TopologyProperties->bAddExtraCorners && FGroupTopology::IsEdgeAngleSharp(GroupTopology.GetMesh(), Vid, AttachedGroupEdgeEids, ExtraCornerDotProductThreshold)
```

<a id="sym-666849"></a>

## UEditMeshPolygonsTool::Setup::__anon1428ed610802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 708 · function

```
UEditMeshPolygonsTool::Setup::__anon1428ed610802()
```

Лямбда AST · строки 708–708

```
708 Захват лямбды — [this]
708 Записывает в ExtraCornerDotProductThreshold значение FMathd::Cos(TopologyProperties->ExtraCornerAngleThresholdDegrees * FMathd::DegToRad)
```

<a id="sym-666850"></a>

## UEditMeshPolygonsTool::Setup::__anon1428ed610902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 715 · function

```
UEditMeshPolygonsTool::Setup::__anon1428ed610902(double)
```

Лямбда AST · строки 715–715

```
715 Захват лямбды — [this, UpdateExtraCornerThreshold]
715 Вызывает UpdateExtraCornerThreshold()
```

<a id="sym-666851"></a>

## UEditMeshPolygonsTool::Setup::__anon1428ed610a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 784 · function

```
UEditMeshPolygonsTool::Setup::__anon1428ed610a02(ELocalFrameMode)
```

Лямбда AST · строки 784–784

```
784 Захват лямбды — [this]
784 Вызывает UpdateGizmoFrame()
```

<a id="sym-666852"></a>

## UEditMeshPolygonsTool::Setup::__anon1428ed610b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 786 · function

```
UEditMeshPolygonsTool::Setup::__anon1428ed610b02(bool)
```

Лямбда AST · строки 786–786

```
786 Захват лямбды — [this]
786 Записывает в LockedTransfomerFrame значение LastTransformerFrame
```

<a id="sym-666853"></a>

## UEditMeshPolygonsTool::Setup::__anon1428ed610c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 789 · function

```
UEditMeshPolygonsTool::Setup::__anon1428ed610c02(bool)
```

Лямбда AST · строки 789–795

```
788 Захват лямбды — [this]
790 Если (!CurrentActivity)
792   Вызывает UpdateGizmoVisibility()
793   Вызывает ResetUserMessage()
```

<a id="sym-666854"></a>

## UEditMeshPolygonsTool::Setup::__anon1428ed610d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 828 · function

```
UEditMeshPolygonsTool::Setup::__anon1428ed610d02(const FDynamicMesh3* Mesh, int32 TriangleID)
```

Лямбда AST · строки 828–830

```
827 Захват лямбды — [this]
829 Возвращает SelectionMechanic->GetActiveSelection().IsSelectedTriangle(Mesh, Topology.Get(), TriangleID)
```

<a id="sym-666855"></a>

## UEditMeshPolygonsTool::Setup::__anon1428ed610e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 849 · function

```
UEditMeshPolygonsTool::Setup::__anon1428ed610e02()
```

Лямбда AST · строки 849–851

```
849 Захват лямбды — [this]
850 Вызывает Preview->PreviewMesh->FastNotifySecondaryTrianglesChanged()
```

<a id="sym-666856"></a>

## UEditMeshPolygonsTool::Setup::__anon1428ed610f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 860 · function

```
UEditMeshPolygonsTool::Setup::__anon1428ed610f02()
```

Лямбда AST · строки 860–860

```
860 Захват лямбды — [this]
860 Возвращает &GetSpatial()
```

<a id="sym-666857"></a>

## UEditMeshPolygonsTool::Setup::__anon1428ed611002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 931 · function

```
UEditMeshPolygonsTool::Setup::__anon1428ed611002(const FText& TransactionLabel)
```

Лямбда AST · строки 931–933

```
930 Захват лямбды — [this]
932 Вызывает EmitActivityStart(TransactionLabel)
```

<a id="sym-666858"></a>

## UEditMeshPolygonsTool::Setup::__anon1428ed611102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 937 · function

```
UEditMeshPolygonsTool::Setup::__anon1428ed611102(const FText& TransactionLabel, TUniquePtr<UE::Geometry::FDynamicMeshChange> MeshChangeIn, const UE::Geometry::FGroupTopologySelection& OutputSelection)
```

Лямбда AST · строки 937–939

```
934 Захват лямбды — [this]
938 Вызывает EmitCurrentMeshChangeAndUpdate(TransactionLabel, MoveTemp(MeshChangeIn), OutputSelection)
```

<a id="sym-666859"></a>

## UEditMeshPolygonsTool::Setup::__anon1428ed611202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1010 · function

```
UEditMeshPolygonsTool::Setup::__anon1428ed611202()
```

Лямбда AST · строки 1010–1012

```
1010 Захват лямбды — []
1011 Возвращает true
```

<a id="sym-666860"></a>

## UEditMeshPolygonsTool::Setup::__anon1428ed611302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1019 · function

```
UEditMeshPolygonsTool::Setup::__anon1428ed611302(UTransformProxy* Proxy)
```

Лямбда AST · строки 1019–1025

```
1019 Захват лямбды — [this]
1020 Записывает в LastTransformerFrame значение FFrame3d(Proxy->GetTransform())
1021 Если (CommonProps->bLockRotation)
1023   Записывает в LockedTransfomerFrame значение LastTransformerFrame
```

<a id="sym-666861"></a>

## UEditMeshPolygonsTool::Setup::__anon1428ed611402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1033 · function

```
UEditMeshPolygonsTool::Setup::__anon1428ed611402()
```

Лямбда AST · строки 1033–1033

```
1033 Захват лямбды — [this]
1033 Возвращает &GetSpatial()
```

<a id="sym-666862"></a>

## UEditMeshPolygonsTool::ResetUserMessage

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1055 · function

```
void UEditMeshPolygonsTool::ResetUserMessage()
```

AST · строки 1055–1070

```
1058 Если (!TransformGizmo->IsVisible())
1060   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("ToggleTransformGizmoNotify", "Transform gizmo hidden, unhide by toggling \"Gizmo Visible\" (or using hotkey, if set)"), EToolMessageLevel::UserNotification)
1064 Иначе
1066   Вызывает GetToolManager()->DisplayMessage( DefaultMessage, EToolMessageLevel::UserNotification)
```

<a id="sym-666863"></a>

## UEditMeshPolygonsTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1073 · function

```
void UEditMeshPolygonsTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 1073–1209

```
1075 Объявляет — using namespace EditMeshPolygonsToolLocals;
1077 Если (bToolDisabled)
1079   Вызывает CurrentMesh.Reset()
1080   Вызывает Topology.Reset()
1081   Завершает вызов без значения
1084 Если (CurrentActivity)
1086   Если (IToolHostCustomizationAPI* ButtonCustomizer = IToolHostCustomizationAPI::Find(GetToolManager()).GetInterface())
1088     Вызывает ButtonCustomizer->ClearButtonOverrides()
1090   Вызывает CurrentActivity->End(ShutdownType)
1091   Записывает в CurrentActivity значение nullptr
1093 Вызывает CommonProps->SaveProperties(this, GetPropertyCacheIdentifier(bTriangleMode))
1094 Вызывает SelectionMechanic->Properties->SaveProperties(this, GetPropertyCacheIdentifier(bTriangleMode))
1095 Вызывает TopologyProperties->SaveProperties(this, GetPropertyCacheIdentifier(bTriangleMode))
1097 Вызывает GetToolManager()->GetContextObjectStore()->RemoveContextObjectsOfType(UPolyEditActivityContext::StaticClass())
1098 Записывает в ActivityContext значение nullptr
1100 Вызывает ExtrudeActivity->Shutdown(ShutdownType)
1101 Вызывает InsetOutsetActivity->Shutdown(ShutdownType)
1102 Вызывает CutFacesActivity->Shutdown(ShutdownType)
1103 Вызывает PlanarProjectionUVActivity->Shutdown(ShutdownType)
1104 Вызывает InsertEdgeActivity->Shutdown(ShutdownType)
1105 Вызывает InsertEdgeLoopActivity->Shutdown(ShutdownType)
1106 Вызывает BevelEdgeActivity->Shutdown(ShutdownType)
1107 Вызывает ExtrudeEdgeActivity->Shutdown(ShutdownType)
1109 Вызывает GetToolManager()->GetPairedGizmoManager()->DestroyAllGizmosByOwner(this)
1111 Вызывает DragAlignmentMechanic->Shutdown()
1114 Если (Preview != nullptr)
1116   Вызывает UE::ToolTarget::ShowSourceObject(Target)
1118   Если (ShutdownType == EToolShutdownType::Accept)
1120     Объявляет — FGeometrySelection OutputSelection;
1121     Объявляет — EGeometryElementType CurElemType = EGeometryElementType::Face;
1122     Если (SelectionMechanic->GetActiveSelection().SelectedCornerIDs.Num() > 0)
1124       Записывает в CurElemType значение EGeometryElementType::Vertex
1126     Иначе
1126       Если (SelectionMechanic->GetActiveSelection().SelectedEdgeIDs.Num() > 0)
1128         Записывает в CurElemType значение EGeometryElementType::Edge
1130     Вызывает OutputSelection.InitializeTypes( CurElemType, (bTriangleMode) ? EGeometryTopologyType::Triangle : EGeometryTopologyType::Polygroup)
1132     Объявляет — FCompactMaps CompactMaps;
1134     Объявляет — bool bIsBrushComponent = false;
1135     Объявляет — bool bWantSelection = (SelectionMechanic->GetActiveSelection().IsEmpty() == false);
1139     Объявляет — bool bModifiedTriangleTopology = bTriangleMode ? ModifiedTopologyCounter > 0 : true;
1142     Если (bModifiedTriangleTopology)
1145       Вызывает CurrentMesh->CompactInPlace(bWantSelection ? &CompactMaps : nullptr)
1149     Если (bWantSelection)
1151       Если (bTriangleMode)
1153         Вызывает SelectionMechanic->GetSelection_AsTriangleTopology(OutputSelection, bModifiedTriangleTopology ? &CompactMaps : nullptr)
1155       Иначе
1157         Вызывает SelectionMechanic->GetSelection_AsGroupTopology(OutputSelection, bModifiedTriangleTopology ? &CompactMaps : nullptr)
1162     Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("EditMeshPolygonsToolTransactionName", "Deform Mesh"))
1163     Вызывает MeshTransforms::ApplyTransformInverse(*CurrentMesh, BakedTransform, true)
1164     Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, *CurrentMesh, bModifiedTriangleTopology)
1166     Если (OutputSelection.IsEmpty() == false)
1168       Вызывает UE::Geometry::SetToolOutputGeometrySelectionForTarget(this, Target, OutputSelection)
1171     Вызывает GetToolManager()->EndUndoTransaction()
1174   Вызывает Preview->Shutdown()
1175   Записывает в Preview значение nullptr
1179 Вызывает SelectionMechanic->Shutdown()
1183 Записывает в CommonProps значение nullptr
1184 Записывает в EditActions значение nullptr
1185 Записывает в EditActions_Triangles значение nullptr
1186 Записывает в EditEdgeActions значение nullptr
1187 Записывает в EditEdgeActions_Triangles значение nullptr
1188 Записывает в EditUVActions значение nullptr
1190 Записывает в ExtrudeActivity значение nullptr
1191 Записывает в InsetOutsetActivity значение nullptr
1192 Записывает в CutFacesActivity значение nullptr
1193 Записывает в PlanarProjectionUVActivity значение nullptr
1194 Записывает в InsertEdgeActivity значение nullptr
1195 Записывает в InsertEdgeLoopActivity значение nullptr
1196 Записывает в BevelEdgeActivity значение nullptr
1197 Записывает в ExtrudeEdgeActivity значение nullptr
1199 Записывает в SelectionMechanic значение nullptr
1200 Записывает в DragAlignmentMechanic значение nullptr
1202 Записывает в TransformGizmo значение nullptr
1203 Записывает в TransformProxy значение nullptr
1205 Вызывает CurrentMesh.Reset()
1206 Вызывает Topology.Reset()
1207 Вызывает MeshSpatial.Reset()
```

<a id="sym-666864"></a>

## UEditMeshPolygonsTool::RegisterActions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1212 · function

```
void UEditMeshPolygonsTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

AST · строки 1212–1263

```
1214 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 2, TEXT("ToggleLockRotation"), LOCTEXT("ToggleLockRotationUIName", "Lock Rotation"), LOCTEXT("ToggleLockRotationTooltip", "Toggle Frame Rotation Lock on and off"), EModifierKey::Control, EKeys::R, [this]() { CommonProps->bLockRotation = !CommonProps->bLockRotation; })
1222 Объявляет — auto OnDeletionKeyPress = [this]() { if ((EditActions && EditActions->IsPropertySetEnabled()) || (EditActions_Triangles && EditActions_Triangles->IsPropertySetEnabled()) || (EditEdgeActions && EditEdgeActions->IsPropertySetEnabled()) ) { RequestAction(EEditMeshPolygonsToolActions::Delete); } };
1232 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 3, TEXT("DeleteSelectionBackSpaceKey"), LOCTEXT("DeleteSelectionUIName", "Delete Selection"), LOCTEXT("DeleteSelectionTooltip", "Delete Selection"), EModifierKey::None, EKeys::BackSpace, OnDeletionKeyPress)
1238 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 4, TEXT("DeleteSelectionDeleteKey"), LOCTEXT("DeleteSelectionUIName", "Delete Selection"), LOCTEXT("DeleteSelectionTooltip", "Delete Selection"), EModifierKey::None, EKeys::Delete, OnDeletionKeyPress)
1247 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 5, TEXT("ToggleGizmoVisibilityKey"), LOCTEXT("ToggleGizmoVisibilityUIName", "Toggle Transform Gizmo Visibility"), LOCTEXT("ToggleGizmoVisibilityTooltip", "Toggle the visibility of the transform gizmo"), EModifierKey::None, EKeys::Invalid, [this]() { if (!CurrentActivity) { CommonProps->bGizmoVisible = !CommonProps->bGizmoVisible; } })
```

<a id="sym-666865"></a>

## UEditMeshPolygonsTool::RegisterActions::__anon1428ed611502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1219 · function

```
UEditMeshPolygonsTool::RegisterActions::__anon1428ed611502()
```

Лямбда AST · строки 1219–1219

```
1219 Захват лямбды — [this]
1219 Записывает в CommonProps->bLockRotation значение !CommonProps->bLockRotation
```

<a id="sym-666866"></a>

## UEditMeshPolygonsTool::RegisterActions::__anon1428ed611602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1223 · function

```
UEditMeshPolygonsTool::RegisterActions::__anon1428ed611602()
```

Лямбда AST · строки 1223–1231

```
1222 Захват лямбды — [this]
1224 Если ((EditActions && EditActions->IsPropertySetEnabled()) || (EditActions_Triangles && EditActions_Triangles->IsPropertySetEnabled()) || (EditEdgeActions && EditEdgeActions->IsPropertySetEnabled()) )
1229   Вызывает RequestAction(EEditMeshPolygonsToolActions::Delete)
```

<a id="sym-666867"></a>

## UEditMeshPolygonsTool::RegisterActions::__anon1428ed611702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1253 · function

```
UEditMeshPolygonsTool::RegisterActions::__anon1428ed611702()
```

Лямбда AST · строки 1253–1258

```
1252 Захват лямбды — [this]
1254 Если (!CurrentActivity)
1256   Записывает в CommonProps->bGizmoVisible значение !CommonProps->bGizmoVisible
```

<a id="sym-666868"></a>

## UEditMeshPolygonsTool::RequestAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1266 · function

```
void UEditMeshPolygonsTool::RequestAction(EEditMeshPolygonsToolActions ActionType)
```

AST · строки 1266–1283

```
1268 Если (SelectionMechanic && SelectionMechanic->IsCurrentlyMarqueeDragging())
1270   Записывает в PendingAction значение EEditMeshPolygonsToolActions::NoAction
1271   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("CannotActDuringMarquee", "Cannot perform action while marquee selecting"), EToolMessageLevel::UserWarning)
1274   Завершает вызов без значения
1277 Если (PendingAction != EEditMeshPolygonsToolActions::NoAction)
1279   Завершает вызов без значения
1282 Записывает в PendingAction значение ActionType
```

<a id="sym-666869"></a>

## UEditMeshPolygonsTool::RequestSingleShotAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1286 · function

```
void UEditMeshPolygonsTool::RequestSingleShotAction(EEditMeshPolygonsToolActions ActionType)
```

AST · строки 1286–1303

```
1288 Записывает в bTerminateOnPendingActionComplete значение true
1290 Если ( ActionType == EEditMeshPolygonsToolActions::BevelAuto )
1292   Если (SelectionMechanic->GetActiveSelection().SelectedEdgeIDs.Num() > 0)
1294     Записывает в ActionType значение EEditMeshPolygonsToolActions::BevelEdges
1296   Иначе
1298     Записывает в ActionType значение EEditMeshPolygonsToolActions::BevelFaces
1302 Вызывает RequestAction(ActionType)
```

<a id="sym-666870"></a>

## UEditMeshPolygonsTool::GetSpatial

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1306 · function

```
FDynamicMeshAABBTree3 & UEditMeshPolygonsTool::GetSpatial()
```

Границы Ctags · строки 1306–1314

```
1308 Если (bSpatialDirty)
1310   Вызывает MeshSpatial->Build()
1311   Записывает в bSpatialDirty значение false
1313 Возвращает *MeshSpatial
```

<a id="sym-666871"></a>

## UEditMeshPolygonsTool::UpdateGizmoFrame

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1316 · function

```
void UEditMeshPolygonsTool::UpdateGizmoFrame(const FFrame3d * UseFrame)
```

AST · строки 1316–1347

```
1318 Объявляет — FFrame3d SetFrame = LastTransformerFrame;
1319 Если (UseFrame == nullptr)
1321   Если (CommonProps->LocalFrameMode == ELocalFrameMode::FromGeometry)
1323     Записывает в SetFrame значение LastGeometryFrame
1325   Иначе
1327     Записывает в SetFrame значение FFrame3d(LastGeometryFrame.Origin, WorldTransform.GetRotation())
1330 Иначе
1332   Записывает в SetFrame значение *UseFrame
1335 Если (CommonProps->bLockRotation)
1337   Записывает в SetFrame.Rotation значение LockedTransfomerFrame.Rotation
1340 Записывает в LastTransformerFrame значение SetFrame
1342 Если (TransformGizmo)
1345   Вызывает TransformGizmo->ReinitializeGizmoTransform(SetFrame.ToFTransform())
```

<a id="sym-666872"></a>

## UEditMeshPolygonsTool::GetWorldSpaceFocusBox

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1350 · function

```
FBox UEditMeshPolygonsTool::GetWorldSpaceFocusBox()
```

AST · строки 1350–1358

```
1352 Если (ensure(SelectionMechanic))
1354   Объявляет — FAxisAlignedBox3d Bounds = SelectionMechanic->GetSelectionBounds(true);
1355   Возвращает (FBox)Bounds
1357 Возвращает FBox(EForceInit::ForceInit)
```

<a id="sym-666873"></a>

## UEditMeshPolygonsTool::GetWorldSpaceFocusPoint

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1360 · function

```
bool UEditMeshPolygonsTool::GetWorldSpaceFocusPoint(const FRay & WorldRay,FVector & PointOut)
```

AST · строки 1360–1375

```
1362 Объявляет — FRay3d LocalRay(WorldTransform.InverseTransformPosition((FVector3d)WorldRay.Origin), WorldTransform.InverseTransformVector((FVector3d)WorldRay.Direction));
1364 Вызывает UE::Geometry::Normalize(LocalRay.Direction)
1366 Объявляет — int32 HitTID = GetSpatial().FindNearestHitTriangle(LocalRay);
1367 Если (HitTID != IndexConstants::InvalidID)
1369   Объявляет — FIntrRay3Triangle3d TriHit = TMeshQueries<FDynamicMesh3>::TriangleIntersection(*GetSpatial().GetMesh(), HitTID, LocalRay);
1370   Объявляет — FVector3d LocalPos = LocalRay.PointAt(TriHit.RayParameter);
1371   Записывает в PointOut значение (FVector)WorldTransform.TransformPosition(LocalPos)
1372   Возвращает true
1374 Возвращает false
```

<a id="sym-666874"></a>

## UEditMeshPolygonsTool::OnSelectionModifiedEvent

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1378 · function

```
void UEditMeshPolygonsTool::OnSelectionModifiedEvent()
```

AST · строки 1378–1382

```
1380 Записывает в bSelectionStateDirty значение true
1381 Записывает в LastGeometryFrame значение FFrame3d()
```

<a id="sym-666875"></a>

## UEditMeshPolygonsTool::OnBeginGizmoTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1385 · function

```
void UEditMeshPolygonsTool::OnBeginGizmoTransform(UTransformProxy * Proxy)
```

AST · строки 1385–1397

```
1387 Вызывает SelectionMechanic->ClearHighlight()
1388 Вызывает UpdateDeformerFromSelection( SelectionMechanic->GetActiveSelection() )
1390 Объявляет — FTransform Transform = Proxy->GetTransform();
1391 Записывает в InitialGizmoFrame значение FFrame3d(Transform)
1392 Записывает в InitialGizmoScale значение FVector3d(Transform.GetScale3D())
1394 Вызывает BeginDeformerChange()
1396 Записывает в bInGizmoDrag значение true
```

<a id="sym-666876"></a>

## UEditMeshPolygonsTool::OnGizmoTransformChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1399 · function

```
void UEditMeshPolygonsTool::OnGizmoTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

AST · строки 1399–1409

```
1401 Если (bInGizmoDrag)
1403   Записывает в LastUpdateGizmoFrame значение FFrame3d(Transform)
1404   Записывает в LastUpdateGizmoScale значение FVector3d(Transform.GetScale3D())
1405   Вызывает GetToolManager()->PostInvalidation()
1406   Записывает в bGizmoUpdatePending значение true
1407   Записывает в bLastUpdateUsedWorldFrame значение (TransformGizmo ? TransformGizmo->CurrentCoordinateSystem == EToolContextCoordinateSystem::World : false)
```

<a id="sym-666877"></a>

## UEditMeshPolygonsTool::OnEndGizmoTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1411 · function

```
void UEditMeshPolygonsTool::OnEndGizmoTransform(UTransformProxy * Proxy)
```

AST · строки 1411–1445

```
1413 Записывает в bInGizmoDrag значение false
1417 Если (bGizmoUpdatePending)
1419   Вызывает ComputeUpdate_Gizmo()
1421 Записывает в bGizmoUpdatePending значение false
1422 Записывает в bSpatialDirty значение true
1423 Вызывает SelectionMechanic->NotifyMeshChanged(false)
1425 Объявляет — FFrame3d TransformFrame(Proxy->GetTransform());
1427 Если (TransformGizmo)
1429   Если (CommonProps->bLockRotation)
1431     Объявляет — FFrame3d SetFrame = TransformFrame;
1432     Записывает в SetFrame.Rotation значение LockedTransfomerFrame.Rotation
1433     Вызывает TransformGizmo->ReinitializeGizmoTransform(SetFrame.ToFTransform())
1435   Иначе
1437     Вызывает TransformGizmo->SetNewChildScale(FVector::OneVector)
1441 Записывает в LastTransformerFrame значение TransformFrame
1444 Вызывает EndDeformerChange()
```

<a id="sym-666878"></a>

## UEditMeshPolygonsTool::UpdateDeformerFromSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1448 · function

```
void UEditMeshPolygonsTool::UpdateDeformerFromSelection(const FGroupTopologySelection & Selection)
```

AST · строки 1448–1465

```
1451 Если (Selection.SelectedCornerIDs.Num() > 0)
1454   Вызывает LinearDeformer.SetActiveHandleCorners(Selection.SelectedCornerIDs.Array())
1456 Иначе
1456   Если (Selection.SelectedEdgeIDs.Num() > 0)
1459     Вызывает LinearDeformer.SetActiveHandleEdges(Selection.SelectedEdgeIDs.Array())
1461   Иначе
1461     Если (Selection.SelectedGroupIDs.Num() > 0)
1463       Вызывает LinearDeformer.SetActiveHandleFaces(Selection.SelectedGroupIDs.Array())
```

<a id="sym-666879"></a>

## UEditMeshPolygonsTool::ComputeUpdate_Gizmo

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1467 · function

```
void UEditMeshPolygonsTool::ComputeUpdate_Gizmo()
```

AST · строки 1467–1530

```
1469 Если (SelectionMechanic->HasSelection() == false || bGizmoUpdatePending == false)
1471   Завершает вызов без значения
1473 Записывает в bGizmoUpdatePending значение false
1475 Объявляет — FFrame3d CurFrame = LastUpdateGizmoFrame;
1476 Объявляет — FVector3d CurScale = LastUpdateGizmoScale;
1477 Объявляет — FVector3d TranslationDelta = CurFrame.Origin - InitialGizmoFrame.Origin;
1478 Объявляет — FQuaterniond RotateDelta = CurFrame.Rotation - InitialGizmoFrame.Rotation;
1479 Объявляет — FVector3d CurScaleDelta = CurScale - InitialGizmoScale;
1480 Объявляет — FVector3d LocalTranslation = WorldTransform.InverseTransformVector(TranslationDelta);
1482 Объявляет — FDynamicMesh3* Mesh = CurrentMesh.Get();
1483 Если (TranslationDelta.SquaredLength() > 0.0001 || RotateDelta.SquaredLength() > 0.0001 || CurScaleDelta.SquaredLength() > 0.0001)
1485   Если (bLastUpdateUsedWorldFrame)
1489     Объявляет — FQuaterniond RotationToApply = CurFrame.Rotation * InitialGizmoFrame.Rotation.Inverse();
1490     Вызывает LinearDeformer.UpdateSolution(Mesh, [&](FDynamicMesh3* TargetMesh, int VertIdx) { FVector3d PosLocal = TargetMesh->GetVertex(VertIdx); FVector3d PosWorld = WorldTransform.TransformPosition(PosLocal); FVector3d PosWorldGizmo = PosWorld - InitialGizmoFrame.Origin; FVector3d NewPosWorld = RotationToApply * (PosWorldGizmo * CurScale) + CurFrame.Origin; FVector3d NewPosLocal = WorldTransform.InverseTransformPosition(NewPosWorld); return NewPosLocal; })
1501   Иначе
1503     Вызывает LinearDeformer.UpdateSolution(Mesh, [&](FDynamicMesh3* TargetMesh, int VertIdx) { // For a local gizmo, we just get the coordinates in the original frame, scale in that frame, // then interpret them as coordinates in the new frame. FVector3d PosLocal = TargetMesh->GetVertex(VertIdx); FVector3d PosWorld = WorldTransform.TransformPosition(PosLocal); FVector3d PosGizmo = InitialGizmoFrame.ToFramePoint(PosWorld); PosGizmo = CurScale * PosGizmo; FVector3d NewPosWorld = CurFrame.FromFramePoint(PosGizmo); FVector3d NewPosLocal = WorldTransform.InverseTransformPosition(NewPosWorld); return NewPosLocal; })
1517 Иначе
1520   Вызывает LinearDeformer.ClearSolution(Mesh)
1523 Вызывает Preview->PreviewMesh->UpdatePreview(CurrentMesh.Get(), // It's important to use the fast update path for the gizmo manipulations that only // affect positions. UPreviewMesh::ERenderUpdateMode::FastUpdate, EMeshRenderAttributeFlags::Positions | EMeshRenderAttributeFlags::VertexNormals)
1529 Вызывает GetToolManager()->PostInvalidation()
```

<a id="sym-666880"></a>

## UEditMeshPolygonsTool::ComputeUpdate_Gizmo::__anon1428ed611802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1491 · function

```
UEditMeshPolygonsTool::ComputeUpdate_Gizmo::__anon1428ed611802(FDynamicMesh3* TargetMesh, int VertIdx)
```

Лямбда AST · строки 1491–1499

```
1490 Захват лямбды — [&]
1492 Объявляет — FVector3d PosLocal = TargetMesh->GetVertex(VertIdx);
1493 Объявляет — FVector3d PosWorld = WorldTransform.TransformPosition(PosLocal);
1494 Объявляет — FVector3d PosWorldGizmo = PosWorld - InitialGizmoFrame.Origin;
1496 Объявляет — FVector3d NewPosWorld = RotationToApply * (PosWorldGizmo * CurScale) + CurFrame.Origin;
1497 Объявляет — FVector3d NewPosLocal = WorldTransform.InverseTransformPosition(NewPosWorld);
1498 Возвращает NewPosLocal
```

<a id="sym-666881"></a>

## UEditMeshPolygonsTool::ComputeUpdate_Gizmo::__anon1428ed611902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1504 · function

```
UEditMeshPolygonsTool::ComputeUpdate_Gizmo::__anon1428ed611902(FDynamicMesh3* TargetMesh, int VertIdx)
```

Лямбда AST · строки 1504–1514

```
1503 Захват лямбды — [&]
1507 Объявляет — FVector3d PosLocal = TargetMesh->GetVertex(VertIdx);
1508 Объявляет — FVector3d PosWorld = WorldTransform.TransformPosition(PosLocal);
1509 Объявляет — FVector3d PosGizmo = InitialGizmoFrame.ToFramePoint(PosWorld);
1510 Записывает в PosGizmo значение CurScale * PosGizmo
1511 Объявляет — FVector3d NewPosWorld = CurFrame.FromFramePoint(PosGizmo);
1512 Объявляет — FVector3d NewPosLocal = WorldTransform.InverseTransformPosition(NewPosWorld);
1513 Возвращает NewPosLocal
```

<a id="sym-666882"></a>

## UEditMeshPolygonsTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1534 · function

```
void UEditMeshPolygonsTool::OnTick(float DeltaTime)
```

AST · строки 1534–1759

```
1536 Если (bToolDisabled)
1538   Завершает вызов без значения
1541 Вызывает Preview->Tick(DeltaTime)
1543 Если (CurrentActivity)
1545   Вызывает CurrentActivity->Tick(DeltaTime)
1548 Объявляет — bool bLocalCoordSystem = GetToolManager()->GetPairedGizmoManager() ->GetContextQueriesAPI()->GetCurrentCoordinateSystem() == EToolContextCoordinateSystem::Local;
1550 Если (CommonProps->bLocalCoordSystem != bLocalCoordSystem)
1552   Записывает в CommonProps->bLocalCoordSystem значение bLocalCoordSystem
1553   Вызывает NotifyOfPropertyChangeByTool(CommonProps)
1556 Если (bGizmoUpdatePending)
1558   Вызывает ComputeUpdate_Gizmo()
1561 Если (bSelectionStateDirty)
1564   Вызывает Preview->PreviewMesh->FastNotifySecondaryTrianglesChanged()
1566   Вызывает UpdateGizmoVisibility()
1568   Записывает в bSelectionStateDirty значение false
1571 Если (PendingAction != EEditMeshPolygonsToolActions::NoAction)
1574   Вызывает GetToolManager()->DisplayMessage(FText(), EToolMessageLevel::UserWarning)
1576   Выбор ветви — switch (PendingAction)
1580     Ветка EEditMeshPolygonsToolActions::Extrude
1582       Если (SelectionMechanic->GetActiveSelection().SelectedGroupIDs.IsEmpty() && !SelectionMechanic->GetActiveSelection().SelectedEdgeIDs.IsEmpty())
1589         Вызывает StartActivity(ExtrudeEdgeActivity)
1590         Выходит из ближайшего цикла или switch — break;
1592       Записывает в ExtrudeActivity->ExtrudeMode значение FExtrudeOp::EExtrudeMode::MoveAndStitch
1593       Записывает в ExtrudeActivity->PropertySetToUse значение UPolyEditExtrudeActivity::EPropertySetToUse::Extrude
1595       Вызывает ActivityLabels.Add(ExtrudeActivity, LOCTEXT("ExtrudeActivityLabel", "Extrude"))
1596       Вызывает ActivityIconNames.Add(ExtrudeActivity, "PolyEd.Extrude")
1598       Вызывает StartActivity(ExtrudeActivity)
1599       Выходит из ближайшего цикла или switch — break;
1601     Ветка EEditMeshPolygonsToolActions::PushPull
1603       Записывает в ExtrudeActivity->ExtrudeMode значение FExtrudeOp::EExtrudeMode::Boolean
1604       Записывает в ExtrudeActivity->PropertySetToUse значение UPolyEditExtrudeActivity::EPropertySetToUse::PushPull
1606       Вызывает ActivityLabels.Add(ExtrudeActivity, LOCTEXT("PushPullActivityLabel", "Push/Pull"))
1607       Вызывает ActivityIconNames.Add(ExtrudeActivity, "PolyEd.PushPull")
1609       Вызывает StartActivity(ExtrudeActivity)
1610       Выходит из ближайшего цикла или switch — break;
1612     Ветка EEditMeshPolygonsToolActions::Offset
1614       Записывает в ExtrudeActivity->ExtrudeMode значение FExtrudeOp::EExtrudeMode::MoveAndStitch
1615       Записывает в ExtrudeActivity->PropertySetToUse значение UPolyEditExtrudeActivity::EPropertySetToUse::Offset
1617       Вызывает ActivityLabels.Add(ExtrudeActivity, LOCTEXT("OffsetActivityLabel", "Offset"))
1618       Вызывает ActivityIconNames.Add(ExtrudeActivity, "PolyEd.Offset")
1620       Вызывает StartActivity(ExtrudeActivity)
1621       Выходит из ближайшего цикла или switch — break;
1623     Ветка EEditMeshPolygonsToolActions::Inset
1625       Записывает в InsetOutsetActivity->Settings->bOutset значение false
1627       Вызывает ActivityLabels.Add(InsetOutsetActivity, LOCTEXT("InsetActivityLabel", "Inset"))
1628       Вызывает ActivityIconNames.Add(InsetOutsetActivity, "PolyEd.Inset")
1630       Вызывает StartActivity(InsetOutsetActivity)
1631       Выходит из ближайшего цикла или switch — break;
1633     Ветка EEditMeshPolygonsToolActions::Outset
1635       Записывает в InsetOutsetActivity->Settings->bOutset значение true
1637       Вызывает ActivityLabels.Add(InsetOutsetActivity, LOCTEXT("OutsetActivityLabel", "Outset"))
1638       Вызывает ActivityIconNames.Add(InsetOutsetActivity, "PolyEd.Outset")
1640       Вызывает StartActivity(InsetOutsetActivity)
1641       Выходит из ближайшего цикла или switch — break;
1643     Ветка EEditMeshPolygonsToolActions::CutFaces
1645       Вызывает StartActivity(CutFacesActivity)
1646       Выходит из ближайшего цикла или switch — break;
1648     Ветка EEditMeshPolygonsToolActions::PlanarProjectionUV
1650       Вызывает StartActivity(PlanarProjectionUVActivity)
1651       Выходит из ближайшего цикла или switch — break;
1653     Ветка EEditMeshPolygonsToolActions::InsertEdge
1655       Вызывает StartActivity(InsertEdgeActivity)
1656       Выходит из ближайшего цикла или switch — break;
1658     Ветка EEditMeshPolygonsToolActions::InsertEdgeLoop
1660       Вызывает StartActivity(InsertEdgeLoopActivity)
1661       Выходит из ближайшего цикла или switch — break;
1663     Ветка EEditMeshPolygonsToolActions::ExtrudeEdges
1669       Если (bTerminateOnPendingActionComplete && HasGeometrySelection())
1671         Объявляет — const FGeometrySelection& CurSelection = GetGeometrySelection();
1672         Если (CurSelection.TopologyType == EGeometryTopologyType::Polygroup && bTriangleMode == false)
1674           Объявляет — TSet<int32> EmptySet;
1675           Вызывает RebuildTopologyWithGivenExtraCorners(EmptySet)
1676           Вызывает SelectionMechanic->SetSelection_AsGroupTopology(CurSelection)
1680       Вызывает StartActivity(ExtrudeEdgeActivity)
1681       Выходит из ближайшего цикла или switch — break;
1684     Ветка EEditMeshPolygonsToolActions::BevelFaces
1685     Ветка EEditMeshPolygonsToolActions::BevelEdges
1687       Вызывает StartActivity(BevelEdgeActivity)
1688       Выходит из ближайшего цикла или switch — break;
1692     Ветка EEditMeshPolygonsToolActions::Merge
1693       Вызывает ApplyMerge()
1694       Выходит из ближайшего цикла или switch — break;
1695     Ветка EEditMeshPolygonsToolActions::Delete
1696       Вызывает ApplyDelete()
1697       Выходит из ближайшего цикла или switch — break;
1698     Ветка EEditMeshPolygonsToolActions::RecalculateNormals
1699       Вызывает ApplyRecalcNormals()
1700       Выходит из ближайшего цикла или switch — break;
1701     Ветка EEditMeshPolygonsToolActions::FlipNormals
1702       Вызывает ApplyFlipNormals()
1703       Выходит из ближайшего цикла или switch — break;
1704     Ветка EEditMeshPolygonsToolActions::CollapseEdge
1705       Вызывает ApplyCollapseEdge()
1706       Выходит из ближайшего цикла или switch — break;
1707     Ветка EEditMeshPolygonsToolActions::WeldEdges
1708       Вызывает ApplyWeldEdges()
1709       Выходит из ближайшего цикла или switch — break;
1710     Ветка EEditMeshPolygonsToolActions::WeldEdgesCentered
1711       Вызывает ApplyWeldEdges(0.5)
1712       Выходит из ближайшего цикла или switch — break;
1713     Ветка EEditMeshPolygonsToolActions::StraightenEdge
1714       Вызывает ApplyStraightenEdges()
1715       Выходит из ближайшего цикла или switch — break;
1716     Ветка EEditMeshPolygonsToolActions::FillHole
1717       Вызывает ApplyFillHole()
1718       Выходит из ближайшего цикла или switch — break;
1719     Ветка EEditMeshPolygonsToolActions::BridgeEdges
1720       Вызывает ApplyBridgeEdges()
1721       Выходит из ближайшего цикла или switch — break;
1722     Ветка EEditMeshPolygonsToolActions::SimplifyAlongEdges
1723       Вызывает ApplySimplifyAlongEdges()
1724       Выходит из ближайшего цикла или switch — break;
1725     Ветка EEditMeshPolygonsToolActions::Retriangulate
1726       Вызывает ApplyRetriangulate()
1727       Выходит из ближайшего цикла или switch — break;
1728     Ветка EEditMeshPolygonsToolActions::Decompose
1729       Вызывает ApplyDecompose()
1730       Выходит из ближайшего цикла или switch — break;
1731     Ветка EEditMeshPolygonsToolActions::Disconnect
1732       Вызывает ApplyDisconnect()
1733       Выходит из ближайшего цикла или switch — break;
1734     Ветка EEditMeshPolygonsToolActions::Duplicate
1735       Вызывает ApplyDuplicate()
1736       Выходит из ближайшего цикла или switch — break;
1737     Ветка EEditMeshPolygonsToolActions::PokeSingleFace
1738       Вызывает ApplyPokeSingleFace()
1739       Выходит из ближайшего цикла или switch — break;
1740     Ветка EEditMeshPolygonsToolActions::SplitSingleEdge
1741       Вызывает ApplySplitSingleEdge()
1742       Выходит из ближайшего цикла или switch — break;
1743     Ветка EEditMeshPolygonsToolActions::CollapseSingleEdge
1744       Вызывает ApplyCollapseEdge()
1745       Выходит из ближайшего цикла или switch — break;
1746     Ветка EEditMeshPolygonsToolActions::FlipSingleEdge
1747       Вызывает ApplyFlipSingleEdge()
1748       Выходит из ближайшего цикла или switch — break;
1749     Ветка EEditMeshPolygonsToolActions::SimplifyByGroups
1750       Вызывает SimplifyByGroups()
1751       Выходит из ближайшего цикла или switch — break;
1752     Ветка EEditMeshPolygonsToolActions::RegenerateExtraCorners
1753       Вызывает ApplyRegenerateExtraCorners()
1754       Выходит из ближайшего цикла или switch — break;
1757   Записывает в PendingAction значение EEditMeshPolygonsToolActions::NoAction
```

<a id="sym-666883"></a>

## UEditMeshPolygonsTool::StartActivity

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1761 · function

```
void UEditMeshPolygonsTool::StartActivity(TObjectPtr<UInteractiveToolActivity> Activity)
```

AST · строки 1761–1841

```
1763 Вызывает EndCurrentActivity(EToolShutdownType::Accept)
1768 Если (Activity->Start() == EToolActivityStartResult::Running)
1770   Если (TransformGizmo)
1772     Вызывает TransformGizmo->SetVisibility(false)
1774   Вызывает SelectionMechanic->SetIsEnabled(false)
1775   Вызывает SetToolPropertySourceEnabled(SelectionMechanic->Properties, false)
1776   Вызывает SetToolPropertySourceEnabled(TopologyProperties, false)
1777   Записывает в CurrentActivity значение Activity
1779   Если ( bTerminateOnPendingActionComplete == false )
1782     Если (IToolHostCustomizationAPI* ButtonCustomizer = IToolHostCustomizationAPI::Find(GetToolManager()).GetInterface())
1784       Объявляет — const FText SubActionFallbackLabel = LOCTEXT("SubActionFallbackLabel", "Current Action");
1785       Если (CurrentActivity->HasAccept())
1787         Объявляет — IToolHostCustomizationAPI::FAcceptCancelButtonOverrideParams Params;
1788         Записывает в Params.Label значение ActivityLabels.Contains(CurrentActivity) ? ActivityLabels[CurrentActivity] : SubActionFallbackLabel
1789         Если (ActivityIconNames.Contains(CurrentActivity))
1791           Записывает в Params.IconName значение ActivityIconNames[CurrentActivity]
1793         Записывает в Params.OverrideAcceptButtonText значение LOCTEXT("AcceptSubActionButton", "Accept Action")
1794         Записывает в Params.OverrideAcceptButtonTooltip значение LOCTEXT("AcceptSubActionTooltip", "Accept the action currently being performed.")
1795         Записывает в Params.OverrideCancelButtonText значение LOCTEXT("CancelSubActionButton", "Cancel Action")
1796         Записывает в Params.OverrideCancelButtonTooltip значение LOCTEXT("CancelSubActionTooltip", "Cancel the action currently being performed.")
1797         Записывает в Params.CanAccept значение [this]() { return CurrentActivity->CanAccept(); }
1798         Записывает в Params.OnAcceptCancelTriggered значение [this](bool bAccept) { EndCurrentActivity(bAccept ? EToolShutdownType::Accept : EToolShutdownType::Cancel); return FReply::Handled(); }
1804         Вызывает ButtonCustomizer->RequestAcceptCancelButtonOverride(Params)
1806       Иначе
1808         Объявляет — IToolHostCustomizationAPI::FCompleteButtonOverrideParams Params;
1809         Записывает в Params.Label значение ActivityLabels.Contains(CurrentActivity) ? ActivityLabels[CurrentActivity] : SubActionFallbackLabel
1810         Если (ActivityIconNames.Contains(CurrentActivity))
1812           Записывает в Params.IconName значение ActivityIconNames[CurrentActivity]
1814         Записывает в Params.OverrideCompleteButtonText значение LOCTEXT("CompleteSubActionButton", "Done")
1815         Записывает в Params.OverrideCompleteButtonTooltip значение LOCTEXT("CompleteSubActionTooltip", "Exit the current activity.")
1816         Записывает в Params.OnCompleteTriggered значение [this]() { EndCurrentActivity(EToolShutdownType::Completed); return FReply::Handled(); }
1822         Вызывает ButtonCustomizer->RequestCompleteButtonOverride(Params)
1826   Иначе
1828     Вызывает SetToolPropertySourceEnabled(CommonProps, false)
1831   Вызывает SetActionButtonPanelsVisible(false)
1833 Иначе
1835   Если (bTerminateOnPendingActionComplete)
1837     Вызывает GetToolManager()->PostActiveToolShutdownRequest(this, EToolShutdownType::Cancel)
1838     Завершает вызов без значения
```

<a id="sym-666884"></a>

## UEditMeshPolygonsTool::StartActivity::__anon1428ed611a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1797 · function

```
UEditMeshPolygonsTool::StartActivity::__anon1428ed611a02()
```

Лямбда AST · строки 1797–1797

```
1797 Захват лямбды — [this]
1797 Возвращает CurrentActivity->CanAccept()
```

<a id="sym-666885"></a>

## UEditMeshPolygonsTool::StartActivity::__anon1428ed611b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1799 · function

```
UEditMeshPolygonsTool::StartActivity::__anon1428ed611b02(bool bAccept)
```

Лямбда AST · строки 1799–1802

```
1798 Захват лямбды — [this]
1800 Вызывает EndCurrentActivity(bAccept ? EToolShutdownType::Accept : EToolShutdownType::Cancel)
1801 Возвращает FReply::Handled()
```

<a id="sym-666886"></a>

## UEditMeshPolygonsTool::StartActivity::__anon1428ed611c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1817 · function

```
UEditMeshPolygonsTool::StartActivity::__anon1428ed611c02()
```

Лямбда AST · строки 1817–1820

```
1816 Захват лямбды — [this]
1818 Вызывает EndCurrentActivity(EToolShutdownType::Completed)
1819 Возвращает FReply::Handled()
```

<a id="sym-666887"></a>

## UEditMeshPolygonsTool::EndCurrentActivity

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1843 · function

```
void UEditMeshPolygonsTool::EndCurrentActivity(EToolShutdownType ShutdownType)
```

AST · строки 1843–1875

```
1845 Если (CurrentActivity)
1847   Если (CurrentActivity->IsRunning())
1849     Вызывает CurrentActivity->End(ShutdownType)
1852   Записывает в CurrentActivity значение nullptr
1853   Операция — ++ActivityTimestamp
1855   Если (bTerminateOnPendingActionComplete)
1857     Вызывает GetToolManager()->PostActiveToolShutdownRequest(this, ShutdownType)
1858     Завершает вызов без значения
1861   Если (IToolHostCustomizationAPI* ButtonCustomizer = IToolHostCustomizationAPI::Find(GetToolManager()).GetInterface())
1863     Вызывает ButtonCustomizer->ClearButtonOverrides()
1865   Вызывает SetActionButtonPanelsVisible(true)
1866   Вызывает SelectionMechanic->SetIsEnabled(true)
1867   Вызывает SetToolPropertySourceEnabled(TopologyProperties, true)
1868   Вызывает SetToolPropertySourceEnabled(SelectionMechanic->Properties, true)
1869   Вызывает UpdateGizmoVisibility()
1874 Вызывает ResetUserMessage()
```

<a id="sym-666888"></a>

## UEditMeshPolygonsTool::NotifyActivitySelfEnded

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1877 · function

```
void UEditMeshPolygonsTool::NotifyActivitySelfEnded(UInteractiveToolActivity * Activity)
```

Передаёт управление EndCurrentActivity с аргументами EToolShutdownType::Accept. Сам вызов записан как отдельная инструкция.

AST · строки 1877–1880

```
1879 Вызывает EndCurrentActivity(EToolShutdownType::Accept)
```

<a id="sym-666889"></a>

## UEditMeshPolygonsTool::UpdateGizmoVisibility

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1882 · function

```
void UEditMeshPolygonsTool::UpdateGizmoVisibility()
```

AST · строки 1882–1902

```
1886 Если (SelectionMechanic->HasSelection() && CommonProps->bGizmoVisible && !CurrentActivity)
1888   Если (TransformGizmo)
1890     Вызывает TransformGizmo->SetVisibility(true)
1895   Записывает в LastGeometryFrame значение SelectionMechanic->GetSelectionFrame(true, &LastGeometryFrame)
1896   Вызывает UpdateGizmoFrame()
1898 Иначе
1898   Если (TransformGizmo)
1900     Вызывает TransformGizmo->SetVisibility(false)
```

<a id="sym-666890"></a>

## UEditMeshPolygonsTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1904 · function

```
void UEditMeshPolygonsTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 1904–1919

```
1906 Если (bToolDisabled)
1908   Завершает вызов без значения
1911 Вызывает Preview->PreviewMesh->EnableWireframe(CommonProps->bShowWireframe)
1912 Вызывает SelectionMechanic->Render(RenderAPI)
1913 Вызывает DragAlignmentMechanic->Render(RenderAPI)
1915 Если (CurrentActivity)
1917   Вызывает CurrentActivity->Render(RenderAPI)
```

<a id="sym-666891"></a>

## UEditMeshPolygonsTool::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1921 · function

```
void UEditMeshPolygonsTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 1921–1929

```
1923 Если (bToolDisabled)
1925   Завершает вызов без значения
1928 Вызывает SelectionMechanic->DrawHUD(Canvas, RenderAPI)
```

<a id="sym-666892"></a>

## UEditMeshPolygonsTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1931 · function

```
void UEditMeshPolygonsTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 1931–1937

```
1933 Если (Property && (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPolyEditCommonProperties, bShowSelectableCorners)))
1935   Вызывает SelectionMechanic->SetShowSelectableCorners(CommonProps->bShowSelectableCorners)
```

<a id="sym-666893"></a>

## UEditMeshPolygonsTool::UpdateDeformerChangeFromROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1942 · function

```
void UEditMeshPolygonsTool::UpdateDeformerChangeFromROI(bool bFinal)
```

AST · строки 1942–1952

```
1944 Если (ActiveVertexChange == nullptr)
1946   Завершает вызов без значения
1949 Объявляет — FDynamicMesh3* Mesh = CurrentMesh.Get();
1950 Вызывает ActiveVertexChange->SaveVertices(Mesh, LinearDeformer.GetModifiedVertices(), !bFinal)
1951 Вызывает ActiveVertexChange->SaveOverlayNormals(Mesh, LinearDeformer.GetModifiedOverlayNormals(), !bFinal)
```

<a id="sym-666894"></a>

## UEditMeshPolygonsTool::BeginDeformerChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1954 · function

```
void UEditMeshPolygonsTool::BeginDeformerChange()
```

AST · строки 1954–1961

```
1956 Если (ActiveVertexChange == nullptr)
1958   Записывает в ActiveVertexChange значение new FMeshVertexChangeBuilder(EMeshVertexChangeComponents::VertexPositions | EMeshVertexChangeComponents::OverlayNormals)
1959   Вызывает UpdateDeformerChangeFromROI(false)
```

<a id="sym-666895"></a>

## UEditMeshPolygonsTool::EndDeformerChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1963 · function

```
void UEditMeshPolygonsTool::EndDeformerChange()
```

AST · строки 1963–1974

```
1965 Если (ActiveVertexChange != nullptr)
1967   Вызывает UpdateDeformerChangeFromROI(true)
1968   Вызывает GetToolManager()->EmitObjectChange(this, MoveTemp(ActiveVertexChange->Change), LOCTEXT("PolyMeshDeformationChange", "PolyMesh Edit"))
1972 Операция — delete ActiveVertexChange
1973 Записывает в ActiveVertexChange значение nullptr
```

<a id="sym-666896"></a>

## UEditMeshPolygonsTool::ApplyChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1977 · function

```
void UEditMeshPolygonsTool::ApplyChange(const FMeshVertexChange * Change,bool bRevert)
```

AST · строки 1977–1985

```
1979 Вызывает Preview->PreviewMesh->ApplyChange(Change, bRevert)
1980 Вызывает CurrentMesh->Copy(*Preview->PreviewMesh->GetMesh())
1981 Записывает в bSpatialDirty значение true
1982 Вызывает SelectionMechanic->NotifyMeshChanged(false)
```

<a id="sym-666897"></a>

## UEditMeshPolygonsTool::UpdateFromCurrentMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 1988 · function

```
void UEditMeshPolygonsTool::UpdateFromCurrentMesh(bool bUpdateTopology)
```

AST · строки 1988–1998

```
1990 Вызывает Preview->PreviewMesh->UpdatePreview(CurrentMesh.Get(), UPreviewMesh::ERenderUpdateMode::FullUpdate)
1991 Записывает в bSpatialDirty значение true
1992 Вызывает SelectionMechanic->NotifyMeshChanged(bUpdateTopology)
1994 Если (bUpdateTopology)
1996   Вызывает Topology->RebuildTopology()
```

<a id="sym-666898"></a>

## UEditMeshPolygonsTool::ApplyDelete

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2002 · function

```
void UEditMeshPolygonsTool::ApplyDelete()
```

AST · строки 2002–2018

```
2004 Если (BeginMeshFaceEditChange())
2006   Вызывает ApplyDeleteFaces()
2008 Иначе
2008   Если (BeginMeshEdgeEditChange())
2010     Вызывает ApplyDeleteEdges()
2012   Иначе
2014     Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnDeleteFailedMessage", "Cannot Delete Current Selection"), EToolMessageLevel::UserWarning)
```

<a id="sym-666899"></a>

## UEditMeshPolygonsTool::ApplyMerge

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2022 · function

```
void UEditMeshPolygonsTool::ApplyMerge()
```

AST · строки 2022–2048

```
2024 Если (BeginMeshFaceEditChange() == false)
2026   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnMergeFailedMessage", "Cannot Merge Current Selection"), EToolMessageLevel::UserWarning)
2029   Завершает вызов без значения
2032 Объявляет — FDynamicMesh3* Mesh = CurrentMesh.Get();
2033 Объявляет — FDynamicMeshChangeTracker ChangeTracker(Mesh);
2034 Вызывает ChangeTracker.BeginChange()
2035 Вызывает ChangeTracker.SaveTriangles(ActiveTriangleSelection, true)
2036 Объявляет — FMeshConnectedComponents Components(Mesh);
2037 Вызывает Components.FindConnectedTriangles(ActiveTriangleSelection)
2038 Объявляет — FGroupTopologySelection NewSelection;
2039 Перебор — for (const FMeshConnectedComponents::FComponent& Component : Components)
2041   Объявляет — int32 NewGroupID = Mesh->AllocateTriangleGroup();
2042   Вызывает FaceGroupUtil::SetGroupID(*Mesh, Component.Indices, NewGroupID)
2043   Вызывает NewSelection.SelectedGroupIDs.Add(NewGroupID)
2046 Вызывает EmitCurrentMeshChangeAndUpdate(LOCTEXT("PolyMeshMergeChange", "Merge"), ChangeTracker.EndChange(), NewSelection)
```

<a id="sym-666900"></a>

## UEditMeshPolygonsTool::ApplyDeleteFaces

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2055 · function

```
void UEditMeshPolygonsTool::ApplyDeleteFaces()
```

AST · строки 2055–2077

```
2057 Объявляет — FDynamicMesh3* Mesh = CurrentMesh.Get();
2060 Если (ActiveTriangleSelection.Num() >= Mesh->TriangleCount())
2062   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnDeleteAllFailedMessage", "Cannot Delete Entire Mesh"), EToolMessageLevel::UserWarning)
2065   Завершает вызов без значения
2068 Объявляет — FDynamicMeshChangeTracker ChangeTracker(Mesh);
2069 Вызывает ChangeTracker.BeginChange()
2070 Вызывает ChangeTracker.SaveTriangles(ActiveTriangleSelection, true)
2071 Объявляет — FDynamicMeshEditor Editor(Mesh);
2072 Вызывает Editor.RemoveTriangles(ActiveTriangleSelection, true)
2074 Объявляет — FGroupTopologySelection NewSelection;
2075 Вызывает EmitCurrentMeshChangeAndUpdate(LOCTEXT("PolyMeshDeleteFacesChange", "Delete Faces"), ChangeTracker.EndChange(), NewSelection)
```

<a id="sym-666901"></a>

## UEditMeshPolygonsTool::ApplyRecalcNormals

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2081 · function

```
void UEditMeshPolygonsTool::ApplyRecalcNormals()
```

AST · строки 2081–2107

```
2083 Если (BeginMeshFaceEditChange() == false)
2085   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnRecalcNormalsFailedMessage", "Cannot Recalculate Normals for Current Selection"), EToolMessageLevel::UserWarning)
2088   Завершает вызов без значения
2091 Объявляет — FDynamicMesh3* Mesh = CurrentMesh.Get();
2092 Объявляет — FDynamicMeshChangeTracker ChangeTracker(Mesh);
2093 Вызывает ChangeTracker.BeginChange()
2094 Объявляет — FDynamicMeshEditor Editor(Mesh);
2095 Объявляет — FGroupTopologySelection ActiveSelection = SelectionMechanic->GetActiveSelection();
2096 Перебор — for (int32 GroupID : ActiveSelection.SelectedGroupIDs)
2098   Вызывает ChangeTracker.SaveTriangles(Topology->GetGroupTriangles(GroupID), true)
2099   Вызывает Editor.SetTriangleNormals(Topology->GetGroupTriangles(GroupID))
2105 Вызывает EmitCurrentMeshChangeAndUpdate(LOCTEXT("PolyMeshRecalcNormalsChange", "Recalculate Normals"), ChangeTracker.EndChange(), ActiveSelection)
```

<a id="sym-666902"></a>

## UEditMeshPolygonsTool::ApplyFlipNormals

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2110 · function

```
void UEditMeshPolygonsTool::ApplyFlipNormals()
```

AST · строки 2110–2137

```
2112 Если (BeginMeshFaceEditChange() == false)
2114   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnFlipNormalsFailedMessage", "Cannot Flip Normals for Current  Selection"), EToolMessageLevel::UserWarning)
2117   Завершает вызов без значения
2120 Объявляет — FDynamicMesh3* Mesh = CurrentMesh.Get();
2121 Объявляет — FDynamicMeshChangeTracker ChangeTracker(Mesh);
2122 Вызывает ChangeTracker.BeginChange()
2123 Объявляет — FDynamicMeshEditor Editor(Mesh);
2124 Объявляет — FGroupTopologySelection ActiveSelection = SelectionMechanic->GetActiveSelection();
2125 Перебор — for (int32 GroupID : ActiveSelection.SelectedGroupIDs)
2127   Перебор — for ( int32 tid : Topology->GetGroupTriangles(GroupID) )
2129     Вызывает ChangeTracker.SaveTriangle(tid, true)
2130     Вызывает Mesh->ReverseTriOrientation(tid)
2135 Вызывает EmitCurrentMeshChangeAndUpdate(LOCTEXT("PolyMeshFlipNormalsChange", "Flip Normals"), ChangeTracker.EndChange(), ActiveSelection)
```

<a id="sym-666903"></a>

## UEditMeshPolygonsTool::ApplyRetriangulate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2140 · function

```
void UEditMeshPolygonsTool::ApplyRetriangulate()
```

AST · строки 2140–2163

```
2142 Объявляет — using namespace EditMeshPolygonsToolLocals;
2143 Если (BeginMeshFaceEditChange() == false)
2145   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnRetriangulateFailed", "Cannot Retriangulate Current Selection"), EToolMessageLevel::UserWarning)
2146   Завершает вызов без значения
2149 Объявляет — FDynamicMesh3* Mesh = CurrentMesh.Get();
2150 Объявляет — FDynamicMeshChangeTracker ChangeTracker(Mesh);
2151 Вызывает ChangeTracker.BeginChange()
2152 Объявляет — FGroupTopologySelection ActiveSelection = SelectionMechanic->GetActiveSelection();
2154 Объявляет — int32 nCompleted = RetriangulateGroups(Mesh, Topology.Get(), ActiveSelection.SelectedGroupIDs, ChangeTracker);
2156 Если (nCompleted != ActiveSelection.SelectedGroupIDs.Num())
2158   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("OnRetriangulateFailures", "Some faces could not be retriangulated"), EToolMessageLevel::UserWarning)
2161 Вызывает EmitCurrentMeshChangeAndUpdate(LOCTEXT("PolyMeshRetriangulateChange", "Retriangulate"), ChangeTracker.EndChange(), ActiveSelection)
```

<a id="sym-666904"></a>

## UEditMeshPolygonsTool::SimplifyByGroups

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2167 · function

```
void UEditMeshPolygonsTool::SimplifyByGroups()
```

AST · строки 2167–2185

```
2169 Объявляет — FDynamicMesh3* Mesh = CurrentMesh.Get();
2170 Объявляет — FDynamicMeshChangeTracker ChangeTracker(Mesh);
2171 Вызывает ChangeTracker.BeginChange()
2172 Вызывает ChangeTracker.SaveTriangles(Mesh->TriangleIndicesItr(), true)
2174 Объявляет — FPolygroupRemesh Remesh(Mesh, Topology.Get(), ConstrainedDelaunayTriangulate<double>);
2175 Объявляет — bool bSuccess = Remesh.Compute();
2176 Если (!bSuccess)
2178   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("OnSimplifyByGroupFailures", "Some polygroups could not be correctly simplified"), EToolMessageLevel::UserWarning)
2181 Объявляет — FGroupTopologySelection NewSelection;
2183 Вызывает EmitCurrentMeshChangeAndUpdate(LOCTEXT("PolyMeshSimplifyByGroup", "Simplify by Group"), ChangeTracker.EndChange(), NewSelection)
```

<a id="sym-666905"></a>

## UEditMeshPolygonsTool::ApplyRegenerateExtraCorners

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2189 · function

```
void UEditMeshPolygonsTool::ApplyRegenerateExtraCorners()
```

AST · строки 2189–2226

```
2191 Если (!ensure(!bTriangleMode && Topology))
2193   Завершает вызов без значения
2198 Объявляет — TSet<int32> PreviousExtraCorners(Topology->GetCurrentExtraCornerVids());
2199 Вызывает Topology->RebuildTopology()
2200 Объявляет — const TSet<int32>& NewExtraCorners = Topology->GetCurrentExtraCornerVids();
2202 Объявляет — bool bCornersChanged = PreviousExtraCorners.Num() != NewExtraCorners.Num() || !PreviousExtraCorners.Includes(NewExtraCorners);
2203 Если (bCornersChanged)
2205   Объявляет — const FText TransactionLabel = LOCTEXT("RegenerateCornersTransactionName", "Regenerate Corners");
2207   Вызывает GetToolManager()->BeginUndoTransaction(TransactionLabel)
2208   Если (SelectionMechanic && !SelectionMechanic->GetActiveSelection().IsEmpty())
2210     Вызывает SelectionMechanic->BeginChange()
2211     Вызывает SelectionMechanic->ClearSelection()
2212     Вызывает GetToolManager()->EmitObjectChange(SelectionMechanic, SelectionMechanic->EndChange(), TransactionLabel)
2215   Вызывает GetToolManager()->EmitObjectChange(this, MakeUnique<EditMeshPolygonsToolLocals::FExtraCornerChange>(PreviousExtraCorners, NewExtraCorners), TransactionLabel)
2219   Вызывает GetToolManager()->EndUndoTransaction()
2222 Если (SelectionMechanic)
2224   Вызывает SelectionMechanic->NotifyMeshChanged(true)
```

<a id="sym-666906"></a>

## UEditMeshPolygonsTool::RebuildTopologyWithGivenExtraCorners

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2229 · function

```
void UEditMeshPolygonsTool::RebuildTopologyWithGivenExtraCorners(const TSet<int32> & Vids)
```

AST · строки 2229–2233

```
2231 Вызывает Topology->RebuildTopologyWithSpecificExtraCorners(Vids)
2232 Вызывает SelectionMechanic->NotifyMeshChanged(true)
```

<a id="sym-666907"></a>

## UEditMeshPolygonsTool::ApplyDecompose

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2237 · function

```
void UEditMeshPolygonsTool::ApplyDecompose()
```

AST · строки 2237–2263

```
2239 Если (BeginMeshFaceEditChange() == false)
2241   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("OnDecomposeFailed", "Cannot Decompose Current Selection"), EToolMessageLevel::UserWarning)
2242   Завершает вызов без значения
2245 Объявляет — FDynamicMesh3* Mesh = CurrentMesh.Get();
2246 Объявляет — FDynamicMeshChangeTracker ChangeTracker(Mesh);
2247 Вызывает ChangeTracker.BeginChange()
2248 Объявляет — FGroupTopologySelection NewSelection;
2249 Перебор — for (int32 GroupID : SelectionMechanic->GetActiveSelection().SelectedGroupIDs)
2251   Объявляет — const TArray<int32>& Triangles = Topology->GetGroupTriangles(GroupID);
2252   Вызывает ChangeTracker.SaveTriangles(Triangles, true)
2253   Перебор — for (int32 tid : Triangles)
2255     Объявляет — int32 NewGroupID = Mesh->AllocateTriangleGroup();
2256     Вызывает Mesh->SetTriangleGroup(tid, NewGroupID)
2257     Вызывает NewSelection.SelectedGroupIDs.Add(NewGroupID)
2261 Вызывает EmitCurrentMeshChangeAndUpdate(LOCTEXT("PolyMeshDecomposeChange", "Decompose"), ChangeTracker.EndChange(), NewSelection)
```

<a id="sym-666908"></a>

## UEditMeshPolygonsTool::ApplyDisconnect

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2266 · function

```
void UEditMeshPolygonsTool::ApplyDisconnect()
```

AST · строки 2266–2289

```
2268 Если (BeginMeshFaceEditChange() == false)
2270   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("OnDisconnectFailed", "Cannot Disconnect Current Selection"), EToolMessageLevel::UserWarning)
2271   Завершает вызов без значения
2274 Объявляет — FDynamicMesh3* Mesh = CurrentMesh.Get();
2275 Объявляет — FDynamicMeshChangeTracker ChangeTracker(Mesh);
2276 Вызывает ChangeTracker.BeginChange()
2277 Объявляет — FGroupTopologySelection ActiveSelection = SelectionMechanic->GetActiveSelection();
2278 Объявляет — TArray<int32> AllTriangles;
2279 Перебор — for (int32 GroupID : ActiveSelection.SelectedGroupIDs)
2281   Вызывает AllTriangles.Append(Topology->GetGroupTriangles(GroupID))
2283 Вызывает ChangeTracker.SaveTriangles(AllTriangles, true)
2284 Объявляет — FDynamicMeshEditor Editor(Mesh);
2285 Вызывает Editor.DisconnectTriangles(AllTriangles, false)
2287 Вызывает EmitCurrentMeshChangeAndUpdate(LOCTEXT("PolyMeshDisconnectChange", "Disconnect"), ChangeTracker.EndChange(), ActiveSelection)
```

<a id="sym-666909"></a>

## UEditMeshPolygonsTool::ApplyDuplicate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2294 · function

```
void UEditMeshPolygonsTool::ApplyDuplicate()
```

AST · строки 2294–2321

```
2296 Если (BeginMeshFaceEditChange() == false)
2298   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("OnDuplicateFailed", "Cannot Duplicate Current Selection"), EToolMessageLevel::UserWarning)
2299   Завершает вызов без значения
2302 Объявляет — FDynamicMesh3* Mesh = CurrentMesh.Get();
2303 Объявляет — FDynamicMeshChangeTracker ChangeTracker(Mesh);
2304 Вызывает ChangeTracker.BeginChange()
2305 Объявляет — FGroupTopologySelection ActiveSelection = SelectionMechanic->GetActiveSelection();
2306 Объявляет — TArray<int32> AllTriangles;
2307 Перебор — for (int32 GroupID : ActiveSelection.SelectedGroupIDs)
2309   Вызывает AllTriangles.Append(Topology->GetGroupTriangles(GroupID))
2311 Объявляет — FDynamicMeshEditor Editor(Mesh);
2312 Объявляет — FMeshIndexMappings Mappings;
2313 Объявляет — FDynamicMeshEditResult EditResult;
2314 Вызывает Editor.DuplicateTriangles(AllTriangles, Mappings, EditResult)
2316 Объявляет — FGroupTopologySelection NewSelection;
2317 Вызывает NewSelection.SelectedGroupIDs.Append(bTriangleMode ? EditResult.NewTriangles : EditResult.NewGroups)
2319 Вызывает EmitCurrentMeshChangeAndUpdate(LOCTEXT("PolyMeshDisconnectChange", "Disconnect"), ChangeTracker.EndChange(), NewSelection)
```

<a id="sym-666910"></a>

## UEditMeshPolygonsTool::ApplyCollapseSingleEdge

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2326 · function

```
void UEditMeshPolygonsTool::ApplyCollapseSingleEdge()
```

Передаёт управление ApplyCollapseEdge без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2326–2329

```
2328 Вызывает ApplyCollapseEdge()
```

<a id="sym-666911"></a>

## UEditMeshPolygonsTool::ApplyWeldEdges

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2333 · function

```
void UEditMeshPolygonsTool::ApplyWeldEdges()
```

Передаёт управление ApplyWeldEdges с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 2333–2336

```
2335 Вызывает ApplyWeldEdges(0)
```

<a id="sym-666912"></a>

## UEditMeshPolygonsTool::ApplyWeldEdges

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2338 · function

```
void UEditMeshPolygonsTool::ApplyWeldEdges(double InterpolationT)
```

AST · строки 2338–2578

```
2340 Объявляет — using namespace EditMeshPolygonsToolLocals;
2342 Объявляет — FGroupTopologySelection CurrentSelection = SelectionMechanic->GetActiveSelection();
2344 Объявляет — TSet<int32> GroupEdges;
2345 Если (!CurrentSelection.SelectedCornerIDs.IsEmpty())
2347   Если (CurrentSelection.SelectedCornerIDs.Num() == 2)
2349     Вызывает ApplyWeldVertices(InterpolationT)
2350     Завершает вызов без значения
2352   Вызывает ConvertCornerSelectionToGroupEdgeSelection(Topology.Get(), CurrentSelection.SelectedCornerIDs, GroupEdges)
2353   Если (GroupEdges.Num() < 2)
2355     Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnWeldVerticesFailedInvalidCount", "Cannot Weld current selection, " "selection must be either 2 vertices or convertible to at least 2 edges."), EToolMessageLevel::UserWarning)
2359     Завершает вызов без значения
2362 Иначе
2364   Записывает в GroupEdges значение CurrentSelection.SelectedEdgeIDs
2367 Если (GroupEdges.Num() < 2)
2369   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnWeldEdgesFailedTooFew", "Cannot Weld current selection, selection must be at least 2 edges."), EToolMessageLevel::UserWarning)
2372   Завершает вызов без значения
2375 Объявляет — FDynamicMesh3* Mesh = CurrentMesh.Get();
2376 Объявляет — TArray<int32> GroupEdgesA;
2377 Объявляет — TArray<int32> GroupEdgesB;
2378 Объявляет — bool bShouldReverseA = false;
2379 Если (!LinkBoundaryGroupEdges(Topology.Get(), Mesh, GroupEdges.Array(), GroupEdgesA, GroupEdgesB, bShouldReverseA) // We don't allow a single loop || GroupEdgesB.IsEmpty())
2383   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnWeldEdgesFailedEdgeCount", "Cannot Weld current selection, selection could not be partitioned into two non-loop open-boundary sequences."), EToolMessageLevel::UserWarning)
2386   Завершает вызов без значения
2391 Вызывает Algo::Reverse(bShouldReverseA ? GroupEdgesA : GroupEdgesB)
2393 Объявляет — FDynamicMeshChangeTracker ChangeTracker(Mesh);
2394 Вызывает ChangeTracker.BeginChange()
2396 Объявляет — bool bAllSucceeded = true;
2397 Объявляет — bool bHaveSeam = false;
2408 Объявляет — TArray<int32> ConcatenatedKeptEids;
2409 Объявляет — TArray<int32> ConcatenatedDiscardEids;
2411 Объявляет — auto PrepGroupEdgePair = [&ChangeTracker, Mesh, &bAllSucceeded, &ConcatenatedKeptEids, &ConcatenatedDiscardEids, bShouldReverseA](FEdgeSpan& SpanA, FEdgeSpan& SpanB) { // Save one ring tri's for vertices along both edges. The kept edge is necessary // because we might be splitting its triangles if needed. for (int32 Vid : SpanA.Vertices) { if (!ensure(Mesh->IsVertex(Vid))) { return false; } Mesh->EnumerateVertexTriangles(Vid, [&ChangeTracker](int32 Tid) { ChangeTracker.SaveTriangle(Tid, true); }); } for (int32 Vid : SpanB.Vertices) { if (!ensure(Mesh->IsVertex(Vid))) { return false; } Mesh->EnumerateVertexTriangles(Vid, [&ChangeTracker](int32 Tid) { ChangeTracker.SaveTriangle(Tid, true); }); } SpanA.SetCorrectOrientation(); SpanB.SetCorrectOrientation(); FWeldEdgeSequence::EWeldResult Result = FWeldEdgeSequence::SplitEdgesToEqualizeSpanLengths(*Mesh, SpanA, SpanB); if (bShouldReverseA) { ConcatenatedDiscardEids.Insert(SpanA.Edges, 0); ConcatenatedKeptEids.Append(SpanB.Edges); } else { ConcatenatedDiscardEids.Append(SpanA.Edges); ConcatenatedKeptEids.Insert(SpanB.Edges, 0); } if (Result != FWeldEdgeSequence::EWeldResult::Ok) { bAllSucceeded = false; return false; } return true; };
2463 Объявляет — int32 NumMatched = GroupEdgesA.Num() == GroupEdgesB.Num() ? GroupEdgesA.Num() : FMath::Min(GroupEdgesA.Num(), GroupEdgesB.Num()) - 1;
2465 Цикл — for (int32 i = 0; i < NumMatched; ++i)
2467   Объявляет — FEdgeSpan& SpanA = Topology->Edges[GroupEdgesA[i]].Span;
2468   Объявляет — FEdgeSpan& SpanB = Topology->Edges[GroupEdgesB[i]].Span;
2469   Вызывает PrepGroupEdgePair(SpanA, SpanB)
2474 Если (NumMatched < GroupEdgesA.Num())
2477   Объявляет — TArray<int32> SpanAEids;
2478   Цикл — for (int32 i = 0; i < GroupEdgesA.Num() - NumMatched; ++i)
2480     Объявляет — int32 Index = bShouldReverseA ? GroupEdgesA.Num() - 1 - i : NumMatched + i;
2481     Объявляет — FEdgeSpan Span = Topology->Edges[GroupEdgesA[Index]].Span;
2482     Вызывает Span.SetCorrectOrientation()
2483     Вызывает SpanAEids.Append(Span.Edges)
2485   Объявляет — TArray<int32> SpanBEids;
2486   Цикл — for (int32 i = 0; i < GroupEdgesB.Num() - NumMatched; ++i)
2488     Объявляет — int32 Index = !bShouldReverseA ? GroupEdgesB.Num() - 1 - i : NumMatched + i;
2489     Объявляет — FEdgeSpan Span = Topology->Edges[GroupEdgesB[Index]].Span;
2490     Вызывает Span.SetCorrectOrientation()
2491     Вызывает SpanBEids.Append(Span.Edges)
2494   Объявляет — FEdgeSpan SpanA;
2495   Вызывает SpanA.InitializeFromEdges(Mesh, SpanAEids)
2496   Объявляет — FEdgeSpan SpanB;
2497   Вызывает SpanB.InitializeFromEdges(Mesh, SpanBEids)
2499   Вызывает PrepGroupEdgePair(SpanA, SpanB)
2502 Объявляет — FEdgeSpan ConcatenatedKeptSpan(Mesh), ConcatenatedDiscardSpan(Mesh);
2503 Вызывает ConcatenatedKeptSpan.InitializeFromEdges(ConcatenatedKeptEids)
2504 Вызывает ConcatenatedDiscardSpan.InitializeFromEdges(ConcatenatedDiscardEids)
2506 Объявляет — FWeldEdgeSequence EdgeWelder(Mesh, ConcatenatedDiscardSpan, ConcatenatedKeptSpan);
2507 Записывает в EdgeWelder.bAllowIntermediateTriangleDeletion значение true
2508 Записывает в EdgeWelder.bAllowFailedMerge значение true
2509 Записывает в EdgeWelder.InterpolationT значение InterpolationT
2511 Объявляет — FWeldEdgeSequence::EWeldResult Result = EdgeWelder.Weld();
2512 Если (EdgeWelder.UnmergedEdgePairsOut.Num() != 0)
2514   Записывает в bHaveSeam значение true
2516 Если (Result != FWeldEdgeSequence::EWeldResult::Ok)
2518   Записывает в bAllSucceeded значение false
2521 Если (CurrentMesh->TriangleCount() == 0)
2523   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("WeldEdgesWouldDeleteAll", "Could not weld current selection because doing so would discard entire mesh."), EToolMessageLevel::UserWarning)
2528   Вызывает ChangeTracker.EndChange()->Apply(CurrentMesh.Get(), /*bRevert*/ true)
2530   Вызывает UpdateFromCurrentMesh(false)
2536   Объявляет — TSet<int32> ExtraCorners = Topology->GetCurrentExtraCornerVids();
2537   Вызывает Topology->RebuildTopologyWithSpecificExtraCorners(ExtraCorners)
2538   Завершает вызов без значения
2541 Объявляет — FText TransactionName = LOCTEXT("PolyMeshWeldEdgeChange", "Weld Edges");
2542 Вызывает GetToolManager()->BeginUndoTransaction(TransactionName)
2543 Вызывает EmitCurrentMeshChangeAndUpdate(TransactionName, ChangeTracker.EndChange(), FGroupTopologySelection())
2546 Объявляет — FGroupTopologySelection NewSelection;
2547 Объявляет — TSet<int32> SelectedEids;
2548 Перебор — for (int32 Eid : ConcatenatedKeptEids)
2550   Если (Mesh->IsEdge(Eid) && !SelectedEids.Contains(Eid))
2552     Объявляет — int32 GroupEdgeID = Topology->FindGroupEdgeID(Eid);
2553     Если (GroupEdgeID != IndexConstants::InvalidID)
2555       Вызывает NewSelection.SelectedEdgeIDs.Add(GroupEdgeID)
2556       Вызывает SelectedEids.Append(Topology->GetGroupEdgeEdges(GroupEdgeID))
2562 Если (!NewSelection.IsEmpty())
2564   Вызывает SelectionMechanic->SetSelection(NewSelection)
2567 Если (bHaveSeam)
2569   Вызывает GetToolManager()->DisplayMessage(WeldIncompleteMessage, EToolMessageLevel::UserWarning)
2571 Иначе
2571   Если (!bAllSucceeded)
2573     Вызывает GetToolManager()->DisplayMessage(LOCTEXT("OnWeldEdgesPartialFailure", "Warning: some edges could not be welded."), EToolMessageLevel::UserWarning)
2577 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-666913"></a>

## UEditMeshPolygonsTool::ApplyWeldEdges::__anon1428ed611d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2413 · function

```
UEditMeshPolygonsTool::ApplyWeldEdges::__anon1428ed611d02(FEdgeSpan& SpanA, FEdgeSpan& SpanB)
```

Лямбда AST · строки 2413–2461

```
2411 Захват лямбды — [&ChangeTracker, Mesh, &bAllSucceeded, &ConcatenatedKeptEids, &ConcatenatedDiscardEids, bShouldReverseA]
2416 Перебор — for (int32 Vid : SpanA.Vertices)
2418   Если (!ensure(Mesh->IsVertex(Vid)))
2420     Возвращает false
2422   Вызывает Mesh->EnumerateVertexTriangles(Vid, [&ChangeTracker](int32 Tid) { ChangeTracker.SaveTriangle(Tid, true); })
2427 Перебор — for (int32 Vid : SpanB.Vertices)
2429   Если (!ensure(Mesh->IsVertex(Vid)))
2431     Возвращает false
2433   Вызывает Mesh->EnumerateVertexTriangles(Vid, [&ChangeTracker](int32 Tid) { ChangeTracker.SaveTriangle(Tid, true); })
2439 Вызывает SpanA.SetCorrectOrientation()
2440 Вызывает SpanB.SetCorrectOrientation()
2442 Объявляет — FWeldEdgeSequence::EWeldResult Result = FWeldEdgeSequence::SplitEdgesToEqualizeSpanLengths(*Mesh, SpanA, SpanB);
2444 Если (bShouldReverseA)
2446   Вызывает ConcatenatedDiscardEids.Insert(SpanA.Edges, 0)
2447   Вызывает ConcatenatedKeptEids.Append(SpanB.Edges)
2449 Иначе
2451   Вызывает ConcatenatedDiscardEids.Append(SpanA.Edges)
2452   Вызывает ConcatenatedKeptEids.Insert(SpanB.Edges, 0)
2455 Если (Result != FWeldEdgeSequence::EWeldResult::Ok)
2457   Записывает в bAllSucceeded значение false
2458   Возвращает false
2460 Возвращает true
```

<a id="sym-666914"></a>

## UEditMeshPolygonsTool::ApplyWeldEdges::__anon1428ed611d02::__anon1428ed611e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2423 · function

```
UEditMeshPolygonsTool::ApplyWeldEdges::__anon1428ed611d02::__anon1428ed611e02(int32 Tid)
```

Лямбда AST · строки 2423–2425

```
2422 Захват лямбды — [&ChangeTracker]
2424 Вызывает ChangeTracker.SaveTriangle(Tid, true)
```

<a id="sym-666915"></a>

## UEditMeshPolygonsTool::ApplyWeldEdges::__anon1428ed611d02::__anon1428ed611f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2434 · function

```
UEditMeshPolygonsTool::ApplyWeldEdges::__anon1428ed611d02::__anon1428ed611f02(int32 Tid)
```

Лямбда AST · строки 2434–2436

```
2433 Захват лямбды — [&ChangeTracker]
2435 Вызывает ChangeTracker.SaveTriangle(Tid, true)
```

<a id="sym-666916"></a>

## UEditMeshPolygonsTool::ApplyWeldVertices

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2580 · function

```
void UEditMeshPolygonsTool::ApplyWeldVertices(double InterpolationT)
```

AST · строки 2580–2701

```
2582 Объявляет — using namespace EditMeshPolygonsToolLocals;
2584 Объявляет — FGroupTopologySelection CurrentSelection = SelectionMechanic->GetActiveSelection();
2586 Объявляет — TArray<int32> CornerIDs = CurrentSelection.SelectedCornerIDs.Array();
2587 Если (CornerIDs.Num() != 2)
2589   Завершает вызов без значения
2592 Объявляет — FDynamicMeshChangeTracker ChangeTracker(CurrentMesh.Get());
2593 Вызывает ChangeTracker.BeginChange()
2597 Объявляет — TSet<int32> GroupEdges;
2598 Вызывает ConvertCornerSelectionToGroupEdgeSelection(Topology.Get(), CurrentSelection.SelectedCornerIDs, GroupEdges)
2599 Если (GroupEdges.Num() != 0)
2601   Вызывает GetToolManager()->BeginUndoTransaction(CollapseEdgeTransactionLabel)
2602   Вызывает CollapseGroupEdges(GroupEdges, ChangeTracker)
2603   Вызывает GetToolManager()->EndUndoTransaction()
2604   Завершает вызов без значения
2608 Объявляет — int32 KeptVid = Topology->GetCornerVertexID(CornerIDs[1]);
2609 Объявляет — int32 DiscardedVid = Topology->GetCornerVertexID(CornerIDs[0]);
2611 Вызывает CurrentMesh->EnumerateVertexTriangles(DiscardedVid, [&ChangeTracker](int32 Tid) { ChangeTracker.SaveTriangle(Tid, true); })
2615 Вызывает CurrentMesh->EnumerateVertexTriangles(KeptVid, [&ChangeTracker](int32 Tid) { ChangeTracker.SaveTriangle(Tid, true); })
2621 Объявляет — auto MoveToDestination = [this, KeptVid, DiscardedVid, InterpolationT]() { FVector3d Destination = Lerp(CurrentMesh->GetVertex(KeptVid), CurrentMesh->GetVertex(DiscardedVid), InterpolationT); CurrentMesh->SetVertex(DiscardedVid, Destination); CurrentMesh->SetVertex(KeptVid, Destination); };
2628 Объявляет — FDynamicMesh3::FMergeVerticesInfo MergeInfo;
2629 Объявляет — FDynamicMesh3::FMergeVerticesOptions Options;
2630 Записывает в Options.bAllowNonBoundaryBowtieCreation значение bAllowBowtieWeldAtInternalVertex
2631 Объявляет — EMeshResult Result = CurrentMesh->MergeVertices(KeptVid, DiscardedVid, InterpolationT, Options, MergeInfo);
2633 Если (Result == EMeshResult::Failed_CollapseTriangle || Result == EMeshResult::Failed_CollapseQuad || Result == EMeshResult::Failed_FoundDuplicateTriangle)
2637   Объявляет — bool bSuccessful = RemoveEdgeTrisIfNotLast(*CurrentMesh, CurrentMesh->FindEdge(KeptVid, DiscardedVid));
2638   Если (!bSuccessful)
2640     Вызывает GetToolManager()->DisplayMessage(LOCTEXT("WeldVerticesCannotDeleteAll", "Could not weld vertices because it would delete remainder of mesh."), EToolMessageLevel::UserWarning)
2642     Завершает вызов без значения
2646 Иначе
2646   Если (Result == EMeshResult::Failed_InvalidNeighbourhood)
2648     Если (CurrentMesh->FindEdge(KeptVid, DiscardedVid) != IndexConstants::InvalidID)
2651       Вызывает GetToolManager()->DisplayMessage(LOCTEXT("WeldVerticesCollapseInvalidTopology", "Could not weld vertices because the collapse would create an edge with more than " "two triangles (non-manifold geometry)."), EToolMessageLevel::UserWarning)
2654       Завершает вызов без значения
2656     Иначе
2659       Вызывает MoveToDestination()
2660       Вызывает GetToolManager()->DisplayMessage(WeldIncompleteMessage, EToolMessageLevel::UserWarning)
2663   Иначе
2663     Если (Result == EMeshResult::Failed_WouldCreateBowtie)
2665       Вызывает MoveToDestination()
2666       Вызывает GetToolManager()->DisplayMessage(LOCTEXT("WeldVerticesDisallowInternalBowtie", "Could not weld vertices because it would create a non-boundary edge bowtie. Vertices " "were moved to their destination without actually welding. Set " "modeling.PolyEdit.AllowWeldInternalBowtie to true to allow a true weld."), EToolMessageLevel::UserWarning)
2672     Иначе
2672       Если (Result == EMeshResult::Failed_NotABoundaryEdge)
2676         Вызывает MoveToDestination()
2677         Вызывает GetToolManager()->DisplayMessage(WeldIncompleteMessage, EToolMessageLevel::UserWarning)
2679       Иначе
2679         Если (!ensure(Result == EMeshResult::Ok))
2681           Вызывает GetToolManager()->DisplayMessage(LOCTEXT("WeldVerticesGenericFailure", "Could not weld vertices."), EToolMessageLevel::UserWarning)
2683           Завершает вызов без значения
2687 Объявляет — FText TransactionName = LOCTEXT("PolyMeshWeldVerticesChange", "Weld Vertices");
2688 Вызывает GetToolManager()->BeginUndoTransaction(TransactionName)
2689 Вызывает EmitCurrentMeshChangeAndUpdate(TransactionName, ChangeTracker.EndChange(), FGroupTopologySelection())
2692 Объявляет — int32 RemainingCornerID = Topology->GetCornerIDFromVertexID(KeptVid);
2693 Если (RemainingCornerID != IndexConstants::InvalidID)
2695   Объявляет — FGroupTopologySelection NewSelection;
2696   Вызывает NewSelection.SelectedCornerIDs.Add(RemainingCornerID)
2697   Вызывает SelectionMechanic->SetSelection(NewSelection)
2700 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-666917"></a>

## UEditMeshPolygonsTool::ApplyWeldVertices::__anon1428ed612002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2612 · function

```
UEditMeshPolygonsTool::ApplyWeldVertices::__anon1428ed612002(int32 Tid)
```

Лямбда AST · строки 2612–2614

```
2611 Захват лямбды — [&ChangeTracker]
2613 Вызывает ChangeTracker.SaveTriangle(Tid, true)
```

<a id="sym-666918"></a>

## UEditMeshPolygonsTool::ApplyWeldVertices::__anon1428ed612102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2616 · function

```
UEditMeshPolygonsTool::ApplyWeldVertices::__anon1428ed612102(int32 Tid)
```

Лямбда AST · строки 2616–2618

```
2615 Захват лямбды — [&ChangeTracker]
2617 Вызывает ChangeTracker.SaveTriangle(Tid, true)
```

<a id="sym-666919"></a>

## UEditMeshPolygonsTool::ApplyWeldVertices::__anon1428ed612202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2622 · function

```
UEditMeshPolygonsTool::ApplyWeldVertices::__anon1428ed612202()
```

Лямбда AST · строки 2622–2626

```
2621 Захват лямбды — [this, KeptVid, DiscardedVid, InterpolationT]
2623 Объявляет — FVector3d Destination = Lerp(CurrentMesh->GetVertex(KeptVid), CurrentMesh->GetVertex(DiscardedVid), InterpolationT);
2624 Вызывает CurrentMesh->SetVertex(DiscardedVid, Destination)
2625 Вызывает CurrentMesh->SetVertex(KeptVid, Destination)
```

<a id="sym-666920"></a>

## UEditMeshPolygonsTool::ApplyStraightenEdges

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2703 · function

```
void UEditMeshPolygonsTool::ApplyStraightenEdges()
```

AST · строки 2703–2742

```
2705 Если (BeginMeshEdgeEditChange() == false)
2707   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("OnStraightenEdgesFailed", "Cannot Straighten current selection"), EToolMessageLevel::UserWarning)
2708   Завершает вызов без значения
2711 Объявляет — FDynamicMesh3* Mesh = CurrentMesh.Get();
2713 Объявляет — FDynamicMeshChangeTracker ChangeTracker(Mesh);
2714 Вызывает ChangeTracker.BeginChange()
2716 Перебор — for (const FSelectedEdge& Edge : ActiveEdgeSelection)
2718   Объявляет — const TArray<int32>& EdgeVerts = Topology->GetGroupEdgeVertices(Edge.EdgeTopoID);
2719   Объявляет — int32 NumV = EdgeVerts.Num();
2720   Если ( NumV > 2 )
2722     Вызывает ChangeTracker.SaveVertexOneRingTriangles(EdgeVerts, true)
2723     Объявляет — FVector3d A(Mesh->GetVertex(EdgeVerts[0])), B(Mesh->GetVertex(EdgeVerts[NumV-1]));
2724     Объявляет — TArray<double> VtxArcLengths;
2725     Объявляет — double EdgeArcLen = Topology->GetEdgeArcLength(Edge.EdgeTopoID, &VtxArcLengths);
2726     Цикл — for (int k = 1; k < NumV-1; ++k)
2728       Объявляет — double t = VtxArcLengths[k] / EdgeArcLen;
2729       Вызывает Mesh->SetVertex(EdgeVerts[k], UE::Geometry::Lerp(A, B, t))
2739 Объявляет — FGroupTopologySelection NewSelection;
2740 Вызывает EmitCurrentMeshChangeAndUpdate(LOCTEXT("PolyMeshStraightenEdgeChange", "Straighten Edges"), ChangeTracker.EndChange(), NewSelection)
```

<a id="sym-666921"></a>

## UEditMeshPolygonsTool::ApplyDeleteEdges

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2744 · function

```
void UEditMeshPolygonsTool::ApplyDeleteEdges()
```

AST · строки 2744–2785

```
2746 Объявляет — FDynamicMesh3* Mesh = CurrentMesh.Get();
2747 Объявляет — FDynamicMeshChangeTracker ChangeTracker(Mesh);
2748 Объявляет — FGroupTopologySelection NewSelection;
2749 Объявляет — FMeshConnectedComponents Components(Mesh);
2752 Объявляет — TSet<int32> EdgeIDs;
2753 Объявляет — TSet<int32> SeedTriangleIDs;
2754 Перебор — for (FSelectedEdge& Edge : ActiveEdgeSelection)
2756   Перебор — for (int32 Eid : Edge.EdgeIDs)
2758     Объявляет — FIndex2i AdjacentTriangles = Mesh->GetEdgeT(Eid);
2759     Вызывает EdgeIDs.Add(Eid)
2760     Вызывает SeedTriangleIDs.Add(AdjacentTriangles.A)
2761     Если (AdjacentTriangles.B != FDynamicMesh3::InvalidID)
2763       Вызывает SeedTriangleIDs.Add(AdjacentTriangles.B)
2768 Вызывает Components.FindTrianglesConnectedToSeeds(SeedTriangleIDs.Array(), [&Mesh, &EdgeIDs](int32 t0, int32 t1) { return Mesh->GetTriangleGroup(t0) == Mesh->GetTriangleGroup(t1) || EdgeIDs.Contains(Mesh->FindEdgeFromTriPair(t0,t1)); })
2773 Вызывает ChangeTracker.BeginChange()
2775 Перебор — for (FMeshConnectedComponents::FComponent& Component : Components.Components)
2777   Вызывает ChangeTracker.SaveTriangles(Component.Indices, true)
2778   Объявляет — int32 NewGroupID = Mesh->GetTriangleGroup(Component.Indices[0]);
2779   Вызывает FaceGroupUtil::SetGroupID(*Mesh, Component.Indices, NewGroupID)
2780   Вызывает NewSelection.SelectedGroupIDs.Add(NewGroupID)
2783 Вызывает EmitCurrentMeshChangeAndUpdate(LOCTEXT("PolyMeshDeleteEdgesChange", "Delete Edges"), ChangeTracker.EndChange(), NewSelection)
```

<a id="sym-666922"></a>

## UEditMeshPolygonsTool::ApplyDeleteEdges::__anon1428ed612302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2769 · function

```
UEditMeshPolygonsTool::ApplyDeleteEdges::__anon1428ed612302(int32 t0, int32 t1)
```

Лямбда AST · строки 2769–2771

```
2768 Захват лямбды — [&Mesh, &EdgeIDs]
2770 Возвращает Mesh->GetTriangleGroup(t0) == Mesh->GetTriangleGroup(t1) || EdgeIDs.Contains(Mesh->FindEdgeFromTriPair(t0,t1))
```

<a id="sym-666923"></a>

## UEditMeshPolygonsTool::ApplySimplifyAlongEdges

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2787 · function

```
void UEditMeshPolygonsTool::ApplySimplifyAlongEdges()
```

AST · строки 2787–2829

```
2789 Если (BeginMeshEdgeEditChange() == false)
2791   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("OnSimplifyAlongEdgesFailed", "Cannot Simplify current selection"), EToolMessageLevel::UserWarning)
2792   Завершает вызов без значения
2795 Объявляет — FDynamicMesh3* Mesh = CurrentMesh.Get();
2797 Объявляет — FDynamicMeshChangeTracker ChangeTracker(Mesh);
2798 Вызывает ChangeTracker.BeginChange()
2801 Объявляет — TSet<int32> SimplifyEdgeSet;
2804 Перебор — for (const FSelectedEdge& Edge : ActiveEdgeSelection)
2806   Если (Edge.EdgeIDs.Num() > 1)
2808     Объявляет — const TArray<int32>& EdgeVerts = Topology->GetGroupEdgeVertices(Edge.EdgeTopoID);
2809     Вызывает ChangeTracker.SaveVertexOneRingTriangles(EdgeVerts, true)
2814 Перебор — for (const FSelectedEdge& Edge : ActiveEdgeSelection)
2816   Если (Edge.EdgeIDs.Num() > 1)
2818     Вызывает SimplifyEdgeSet.Reset()
2819     Вызывает SimplifyEdgeSet.Append(Edge.EdgeIDs)
2820     Объявляет — FLocalPlanarSimplify LocalSimplify;
2821     Записывает в LocalSimplify.bPreserveVertexNormals значение false
2822     Вызывает LocalSimplify.SimplifyAlongEdges(*Mesh, SimplifyEdgeSet)
2826 Объявляет — FGroupTopologySelection NewSelection;
2827 Вызывает EmitCurrentMeshChangeAndUpdate(LOCTEXT("PolyMeshSimplifyAlongEdgesChange", "Simplify Along Edges"), ChangeTracker.EndChange(), NewSelection)
```

<a id="sym-666924"></a>

## UEditMeshPolygonsTool::ApplyFillHole

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2832 · function

```
void UEditMeshPolygonsTool::ApplyFillHole()
```

AST · строки 2832–2886

```
2834 Если (BeginMeshBoundaryEdgeEditChange(false) == false)
2836   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnEdgeFillFailed", "Cannot Fill current selection"), EToolMessageLevel::UserWarning)
2837   Завершает вызов без значения
2840 Объявляет — FDynamicMesh3* Mesh = CurrentMesh.Get();
2841 Объявляет — FDynamicMeshChangeTracker ChangeTracker(Mesh);
2842 Вызывает ChangeTracker.BeginChange()
2843 Объявляет — FGroupTopologySelection NewSelection;
2844 Перебор — for (FSelectedEdge& FillEdge : ActiveEdgeSelection)
2846   Если (Mesh->IsBoundaryEdge(FillEdge.EdgeIDs[0]))
2848     Объявляет — FMeshBoundaryLoops BoundaryLoops(Mesh);
2849     Объявляет — int32 LoopID = BoundaryLoops.FindLoopContainingEdge(FillEdge.EdgeIDs[0]);
2850     Если (LoopID >= 0)
2852       Объявляет — FEdgeLoop& Loop = BoundaryLoops.Loops[LoopID];
2853       Объявляет — FSimpleHoleFiller Filler(Mesh, Loop);
2854       Записывает в Filler.FillType значение FSimpleHoleFiller::EFillType::PolygonEarClipping
2855       Объявляет — int32 NewGroupID = Mesh->AllocateTriangleGroup();
2856       Вызывает Filler.Fill(NewGroupID)
2857       Если (!bTriangleMode)
2859         Вызывает NewSelection.SelectedGroupIDs.Add(NewGroupID)
2861       Иначе
2863         Вызывает NewSelection.SelectedGroupIDs.Append(Filler.NewTriangles)
2867       Если (Mesh->HasAttributes())
2869         Объявляет — TArray<FVector3d> VertexPositions;
2870         Вызывает Loop.GetVertices(VertexPositions)
2871         Объявляет — FVector3d PlaneOrigin;
2872         Объявляет — FVector3d PlaneNormal;
2873         Вызывает PolygonTriangulation::ComputePolygonPlane<double>(VertexPositions, PlaneNormal, PlaneOrigin)
2875         Объявляет — FDynamicMeshEditor Editor(Mesh);
2876         Объявляет — FFrame3d ProjectionFrame(PlaneOrigin, PlaneNormal);
2877         Вызывает Editor.SetTriangleNormals(Filler.NewTriangles)
2878         Вызывает Editor.SetTriangleUVsFromProjection(Filler.NewTriangles, ProjectionFrame, UVScaleFactor)
2884 Вызывает EmitCurrentMeshChangeAndUpdate(LOCTEXT("PolyMeshFillHoleChange", "Fill Hole"), ChangeTracker.EndChange(), NewSelection)
```

<a id="sym-666925"></a>

## UEditMeshPolygonsTool::ApplyBridgeEdges

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2888 · function

```
void UEditMeshPolygonsTool::ApplyBridgeEdges()
```

AST · строки 2888–3086

```
2890 Объявляет — using namespace EditMeshPolygonsToolLocals;
2892 Объявляет — const FText BridgeFailMessage = LOCTEXT("OnEdgeBridgeFailed", "Cannot Bridge current selection");
2894 Объявляет — FGroupTopologySelection CurrentSelection = SelectionMechanic->GetActiveSelection();
2896 Объявляет — TSet<int32> GroupEdges;
2897 Если (!CurrentSelection.SelectedCornerIDs.IsEmpty())
2899   Вызывает ConvertCornerSelectionToGroupEdgeSelection(Topology.Get(), CurrentSelection.SelectedCornerIDs, GroupEdges)
2901 Иначе
2903   Записывает в GroupEdges значение CurrentSelection.SelectedEdgeIDs
2906 Объявляет — FDynamicMesh3* Mesh = CurrentMesh.Get();
2907 Объявляет — TArray<int32> GroupEdgesA;
2908 Объявляет — TArray<int32> GroupEdgesB;
2909 Объявляет — bool bShouldReverseA = false;
2910 Если (!LinkBoundaryGroupEdges(Topology.Get(), Mesh, GroupEdges.Array(), GroupEdgesA, GroupEdgesB, bShouldReverseA))
2912   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("OnEdgeBridgeFailedInvalidSelection", "Cannot bridge current selection, selection could not be partitioned into a single hole or two " "non-loop open-boundary sequences."), EToolMessageLevel::UserWarning)
2915   Завершает вызов без значения
2918 Объявляет — TArray<int32> TrianglesToSelect;
2920 Объявляет — auto BridgeEdges = [&](const TArray<int32>& LoopVids) { TArray<int32> LoopEdges; FEdgeLoop::VertexLoopToEdgeLoop(Mesh, LoopVids, LoopEdges); FEdgeLoop Loop(Mesh, LoopVids, LoopEdges); // We could always use the minimal hole filler, but it doesn't quite do what "bridge" would suggest when
		// the area to be bridged is concave (across two curved-inward edges). Meanwhile simple ear clipping
		// seems to fail in some common cases for reasons that we should investigate. For now, start with ear
		// clipping, and revert to minimal if needed.
		FSimpleHoleFiller SimpleHoleFiller(Mesh, Loop, FSimpleHoleFiller::EFillType::PolygonEarClipping);
		TArray<int32> NewTriangles;

		// Fill the hole
		if (!SimpleHoleFiller.Fill())
		{
			//Ear clipping doesn't add vertices, so don't need to delete isolated verts
			FDynamicMeshEditor Editor(Mesh);
			Editor.RemoveTriangles(SimpleHoleFiller.NewTriangles, false);

			FMinimalHoleFiller MinimalHoleFiller(Mesh, Loop);

			if (!MinimalHoleFiller.Fill())
			{
				Editor.RemoveTriangles(MinimalHoleFiller.NewTriangles, false);
				GetToolManager()->DisplayMessage(BridgeFailMessage, EToolMessageLevel::UserWarning);
				// Even though we've manually 'undone' the changes, this will still change mesh timestamps, so we need to register the mesh update UpdateFromCurrentMesh(false); return; } NewTriangles = MinimalHoleFiller.NewTriangles; } else { NewTriangles = SimpleHoleFiller.NewTriangles; } TrianglesToSelect.Append(NewTriangles); // Compute normals and UVs if (Mesh->HasAttributes()) { TArray<FVector3d> VertexPositions; Loop.GetVertices(VertexPositions); FVector3d PlaneOrigin; FVector3d PlaneNormal; PolygonTriangulation::ComputePolygonPlane<double>(VertexPositions, PlaneNormal, PlaneOrigin); FDynamicMeshEditor Editor(Mesh); FFrame3d ProjectionFrame(PlaneOrigin, PlaneNormal); Editor.SetTriangleNormals(NewTriangles); Editor.SetTriangleUVsFromProjection(NewTriangles, ProjectionFrame, UVScaleFactor); } };
2975 Объявляет — FDynamicMeshChangeTracker ChangeTracker(Mesh);
2976 Вызывает ChangeTracker.BeginChange()
2978 Если (GroupEdgesB.IsEmpty())
2982   Объявляет — TArray<int32> LoopVertices;
2983   Цикл — for (int32 i = 0; i < GroupEdgesA.Num(); ++i)
2985     Объявляет — FEdgeSpan Span = Topology->Edges[GroupEdgesA[i]].Span;
2986     Вызывает Span.SetCorrectOrientation()
2987     Если (LoopVertices.Num() > 0 && LoopVertices.Last() == Span.Vertices[0])
2989       Вызывает LoopVertices.Pop()
2991     Вызывает LoopVertices.Append(Span.Vertices)
2993   Если (!ensure(LoopVertices.Num() > 0 && LoopVertices.Last() == LoopVertices[0]))
2995     Вызывает GetToolManager()->DisplayMessage(BridgeFailMessage, EToolMessageLevel::UserWarning)
2996     Завершает вызов без значения
2998   Вызывает LoopVertices.Pop()
3000   Вызывает BridgeEdges(LoopVertices)
3002 Иначе
3009   Вызывает Algo::Reverse(bShouldReverseA ? GroupEdgesA : GroupEdgesB)
3012   Объявляет — FIndex2i LastVids(IndexConstants::InvalidID, IndexConstants::InvalidID);
3014   Объявляет — int32 NumMatched = FMath::Min(GroupEdgesA.Num(), GroupEdgesB.Num());
3015   Цикл — for (int32 i = 0; i < NumMatched; ++i)
3017     Объявляет — FEdgeSpan SpanA = Topology->Edges[GroupEdgesA[i]].Span;
3018     Вызывает SpanA.SetCorrectOrientation()
3019     Объявляет — FEdgeSpan SpanB = Topology->Edges[GroupEdgesB[i]].Span;
3020     Вызывает SpanB.SetCorrectOrientation()
3022     Объявляет — TArray<int32> LoopVertices;
3023     Вызывает LoopVertices.Append(SpanA.Vertices)
3024     Вызывает LoopVertices.Append(SpanB.Vertices)
3026     Записывает в LastVids.A значение SpanA.Vertices[bShouldReverseA ? 0 : SpanA.Vertices.Num() - 1]
3027     Записывает в LastVids.B значение SpanB.Vertices[!bShouldReverseA ? 0 : SpanB.Vertices.Num() - 1]
3029     Вызывает BridgeEdges(LoopVertices)
3032   Если (GroupEdgesA.Num() != GroupEdgesB.Num())
3034     Объявляет — bool bAIsLonger = GroupEdgesA.Num() > GroupEdgesB.Num();
3035     Объявляет — TArray<int32>& LongerSequence = bAIsLonger ? GroupEdgesA : GroupEdgesB;
3036     Объявляет — TArray<int32> RemainingEdges;
3037     Цикл — for (int32 i = NumMatched; i < LongerSequence.Num(); ++i)
3039       Вызывает RemainingEdges.Add(LongerSequence[i])
3041     Если (bAIsLonger == bShouldReverseA)
3045       Вызывает Algo::Reverse(RemainingEdges)
3048     Объявляет — int32 OtherLastVid = bAIsLonger ? LastVids.B : LastVids.A;
3049     Если (ensure(OtherLastVid != IndexConstants::InvalidID))
3051       Объявляет — TArray<int32> LoopVertices;
3052       Цикл — for (int32 i = 0; i < RemainingEdges.Num(); ++i)
3054         Объявляет — FEdgeSpan Span = Topology->Edges[RemainingEdges[i]].Span;
3055         Вызывает Span.SetCorrectOrientation()
3056         Если (LoopVertices.Num() > 0 && ensure(LoopVertices.Last() == Span.Vertices[0]))
3058           Вызывает LoopVertices.Pop()
3060         Вызывает LoopVertices.Append(Span.Vertices)
3062       Вызывает LoopVertices.Add(OtherLastVid)
3064       Вызывает BridgeEdges(LoopVertices)
3069 Объявляет — FText TransactionName = LOCTEXT("PolyMeshBridgeEdgeChange", "Bridge Edge");
3070 Вызывает GetToolManager()->BeginUndoTransaction(TransactionName)
3072 Вызывает EmitCurrentMeshChangeAndUpdate(TransactionName, ChangeTracker.EndChange(), FGroupTopologySelection())
3075 Объявляет — FGroupTopologySelection NewSelection;
3076 Перебор — for (int32 Tid : TrianglesToSelect)
3078   Вызывает NewSelection.SelectedGroupIDs.Add(Topology->GetGroupID(Tid))
3080 Если (ensure(!NewSelection.IsEmpty()))
3082   Вызывает SelectionMechanic->SetSelection(NewSelection)
3085 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-666926"></a>

## UEditMeshPolygonsTool::ApplyBridgeEdges::__anon1428ed612402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 2921 · function

```
UEditMeshPolygonsTool::ApplyBridgeEdges::__anon1428ed612402(const TArray<int32>& LoopVids)
```

Лямбда AST · строки 2921–2973

```
2920 Захват лямбды — [&]
2922 Объявляет — TArray<int32> LoopEdges;
2923 Вызывает FEdgeLoop::VertexLoopToEdgeLoop(Mesh, LoopVids, LoopEdges)
2924 Объявляет — FEdgeLoop Loop(Mesh, LoopVids, LoopEdges);
2930 Объявляет — FSimpleHoleFiller SimpleHoleFiller(Mesh, Loop, FSimpleHoleFiller::EFillType::PolygonEarClipping);
2931 Объявляет — TArray<int32> NewTriangles;
2934 Если (!SimpleHoleFiller.Fill())
2937   Объявляет — FDynamicMeshEditor Editor(Mesh);
2938   Вызывает Editor.RemoveTriangles(SimpleHoleFiller.NewTriangles, false)
2940   Объявляет — FMinimalHoleFiller MinimalHoleFiller(Mesh, Loop);
2942   Если (!MinimalHoleFiller.Fill())
2944     Вызывает Editor.RemoveTriangles(MinimalHoleFiller.NewTriangles, false)
2945     Вызывает GetToolManager()->DisplayMessage(BridgeFailMessage, EToolMessageLevel::UserWarning)
2947     Вызывает UpdateFromCurrentMesh(false)
2948     Завершает вызов без значения
2950   Записывает в NewTriangles значение MinimalHoleFiller.NewTriangles
2952 Иначе
2954   Записывает в NewTriangles значение SimpleHoleFiller.NewTriangles
2957 Вызывает TrianglesToSelect.Append(NewTriangles)
2960 Если (Mesh->HasAttributes())
2962   Объявляет — TArray<FVector3d> VertexPositions;
2963   Вызывает Loop.GetVertices(VertexPositions)
2964   Объявляет — FVector3d PlaneOrigin;
2965   Объявляет — FVector3d PlaneNormal;
2966   Вызывает PolygonTriangulation::ComputePolygonPlane<double>(VertexPositions, PlaneNormal, PlaneOrigin)
2968   Объявляет — FDynamicMeshEditor Editor(Mesh);
2969   Объявляет — FFrame3d ProjectionFrame(PlaneOrigin, PlaneNormal);
2970   Вызывает Editor.SetTriangleNormals(NewTriangles)
2971   Вызывает Editor.SetTriangleUVsFromProjection(NewTriangles, ProjectionFrame, UVScaleFactor)
```

<a id="sym-666927"></a>

## UEditMeshPolygonsTool::ApplyPokeSingleFace

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3089 · function

```
void UEditMeshPolygonsTool::ApplyPokeSingleFace()
```

AST · строки 3089–3115

```
3091 Если (BeginMeshFaceEditChange() == false)
3093   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("OnPokeFailedMessage", "Cannot Poke Current Selection"), EToolMessageLevel::UserWarning)
3094   Завершает вызов без значения
3097 Объявляет — FDynamicMesh3* Mesh = CurrentMesh.Get();
3098 Объявляет — FDynamicMeshChangeTracker ChangeTracker(Mesh);
3099 Вызывает ChangeTracker.BeginChange()
3100 Вызывает ChangeTracker.SaveTriangles(ActiveTriangleSelection, true)
3101 Объявляет — FGroupTopologySelection NewSelection;
3102 Перебор — for (int32 tid : ActiveTriangleSelection)
3104   Объявляет — FDynamicMesh3::FPokeTriangleInfo PokeInfo;
3105   Вызывает NewSelection.SelectedGroupIDs.Add(tid)
3106   Если (Mesh->PokeTriangle(tid, PokeInfo) == EMeshResult::Ok)
3108     Вызывает NewSelection.SelectedGroupIDs.Add(PokeInfo.NewTriangles.A)
3109     Вызывает NewSelection.SelectedGroupIDs.Add(PokeInfo.NewTriangles.B)
3113 Вызывает EmitCurrentMeshChangeAndUpdate(LOCTEXT("PolyMeshPokeChange", "Poke Faces"), ChangeTracker.EndChange(), NewSelection)
```

<a id="sym-666928"></a>

## UEditMeshPolygonsTool::ApplyFlipSingleEdge

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3119 · function

```
void UEditMeshPolygonsTool::ApplyFlipSingleEdge()
```

AST · строки 3119–3162

```
3121 Объявляет — FDynamicMesh3* Mesh = CurrentMesh.Get();
3123 Если (!BeginMeshEdgeEditChange([Mesh](int32 Eid) {return !Mesh->IsBoundaryEdge(Eid) && !Mesh->Attributes()->IsSeamEdge(Eid); }))
3125   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("OnFlipFailedMessage", "Cannot Flip Current Selection (no non-seam edges selected)"), EToolMessageLevel::UserWarning)
3126   Завершает вызов без значения
3129 Объявляет — FDynamicMeshChangeTracker ChangeTracker(Mesh);
3130 Вызывает ChangeTracker.BeginChange()
3131 Перебор — for (FSelectedEdge& Edge : ActiveEdgeSelection)
3133   Объявляет — int32 eid = Edge.EdgeIDs[0];
3134   Если (Mesh->IsEdge(eid) && Mesh->IsBoundaryEdge(eid) == false && Mesh->Attributes()->IsSeamEdge(eid) == false)
3136     Объявляет — FIndex2i et = Mesh->GetEdgeT(eid);
3137     Вызывает ChangeTracker.SaveTriangle(et.A, true)
3138     Вызывает ChangeTracker.SaveTriangle(et.B, true)
3139     Объявляет — FDynamicMesh3::FEdgeFlipInfo FlipInfo;
3140     Вызывает Mesh->FlipEdge(eid, FlipInfo)
3149 Объявляет — FGroupTopologySelection NewSelection;
3150 Вызывает Topology->RebuildTopology()
3151 Перебор — for (FSelectedEdge& Edge : ActiveEdgeSelection)
3153   Объявляет — int32 Eid = Edge.EdgeIDs[0];
3154   Если (Mesh->IsEdge(Eid))
3156     Вызывает NewSelection.SelectedEdgeIDs.Add(Topology->FindGroupEdgeID(Eid))
3160 Вызывает EmitCurrentMeshChangeAndUpdate(LOCTEXT("PolyMeshFlipChange", "Flip Edges"), ChangeTracker.EndChange(), FGroupTopologySelection())
```

<a id="sym-666929"></a>

## UEditMeshPolygonsTool::ApplyFlipSingleEdge::__anon1428ed612502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3123 · function

```
UEditMeshPolygonsTool::ApplyFlipSingleEdge::__anon1428ed612502(int32 Eid)
```

Лямбда AST · строки 3123–3123

```
3123 Захват лямбды — [Mesh]
3123 Возвращает !Mesh->IsBoundaryEdge(Eid) && !Mesh->Attributes()->IsSeamEdge(Eid)
```

<a id="sym-666930"></a>

## UEditMeshPolygonsTool::ApplyCollapseEdge

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3164 · function

```
void UEditMeshPolygonsTool::ApplyCollapseEdge()
```

AST · строки 3164–3213

```
3166 Объявляет — using namespace EditMeshPolygonsToolLocals;
3168 Объявляет — FDynamicMesh3* Mesh = CurrentMesh.Get();
3169 Объявляет — FGroupTopologySelection ActiveSelection = SelectionMechanic->GetActiveSelection();
3170 Если (ActiveSelection.IsEmpty())
3172   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("OnCollapseFailedMessage", "Cannot collapse empty selection"), EToolMessageLevel::UserWarning)
3173   Завершает вызов без значения
3176 Вызывает GetToolManager()->BeginUndoTransaction(CollapseEdgeTransactionLabel)
3178 Объявляет — FDynamicMeshChangeTracker ChangeTracker(Mesh);
3179 Вызывает ChangeTracker.BeginChange()
3181 Объявляет — TSet<int32> GroupEdgesToCollapse = ActiveSelection.SelectedEdgeIDs;
3182 Если (!ActiveSelection.SelectedGroupIDs.IsEmpty())
3187   Объявляет — int32 NumCompleted = RetriangulateGroups(Mesh, Topology.Get(), ActiveSelection.SelectedGroupIDs, ChangeTracker);
3188   Если (NumCompleted != ActiveSelection.SelectedGroupIDs.Num())
3190     Вызывает GetToolManager()->DisplayMessage(PartialCollapseFailureMessage, EToolMessageLevel::UserWarning)
3195   Вызывает Topology->RebuildTopology()
3197   Перебор — for (int32 GroupID : ActiveSelection.SelectedGroupIDs)
3199     Вызывает Topology->ForGroupEdges(GroupID, [&GroupEdgesToCollapse](const FGroupTopology::FGroupEdge&, int32 GroupEdgeID) { GroupEdgesToCollapse.Add(GroupEdgeID); })
3205 Иначе
3205   Если (!ActiveSelection.SelectedCornerIDs.IsEmpty())
3207     Вызывает ConvertCornerSelectionToGroupEdgeSelection(Topology.Get(), ActiveSelection.SelectedCornerIDs, GroupEdgesToCollapse)
3210 Вызывает CollapseGroupEdges(GroupEdgesToCollapse, ChangeTracker)
3212 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-666931"></a>

## UEditMeshPolygonsTool::ApplyCollapseEdge::__anon1428ed612602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3200 · function

```
UEditMeshPolygonsTool::ApplyCollapseEdge::__anon1428ed612602(const FGroupTopology::FGroupEdge&, int32 GroupEdgeID)
```

Лямбда AST · строки 3200–3202

```
3199 Захват лямбды — [&GroupEdgesToCollapse]
3201 Вызывает GroupEdgesToCollapse.Add(GroupEdgeID)
```

<a id="sym-666932"></a>

## UEditMeshPolygonsTool::CollapseGroupEdges

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3215 · function

```
void UEditMeshPolygonsTool::CollapseGroupEdges(TSet<int32> & GroupEdgesToCollapse,UE::Geometry::FDynamicMeshChangeTracker & ChangeTracker)
```

AST · строки 3215–3346

```
3218 Объявляет — using namespace EditMeshPolygonsToolLocals;
3220 Объявляет — FDynamicMesh3* Mesh = CurrentMesh.Get();
3222 Объявляет — FDynamicMesh3::FCollapseEdgeOptions CollapseOptions;
3223 Записывает в CollapseOptions.bAllowHoleCollapse значение true
3224 Записывает в CollapseOptions.bAllowCollapsingInternalEdgeWithBoundaryVertices значение true
3225 Записывает в CollapseOptions.bAllowTetrahedronCollapse значение true
3227 Объявляет — TSet<int32> EidsToCollapse;
3228 Перебор — for (int32 GroupEdgeID : GroupEdgesToCollapse)
3230   Вызывает EidsToCollapse.Append(Topology->GetGroupEdgeEdges(GroupEdgeID))
3235 Объявляет — TArray<TSet<int32>> EidComponents;
3236 Объявляет — TSet<int32> PartitionedEids;
3237 Объявляет — TArray<int32> TempQueue;
3238 Перебор — for (int32 Eid : EidsToCollapse)
3240   Если (PartitionedEids.Contains(Eid))
3242     Переходит к следующей итерации — continue;
3245   Объявляет — TSet<int32>& ComponentEids = EidComponents.Emplace_GetRef();
3246   Вызывает ComponentEids.Add(Eid)
3247   Вызывает FMeshConnectedComponents::GrowToConnectedEdges(*Mesh, { Eid }, ComponentEids, &TempQueue, [&EidsToCollapse](int32 CurrentEid, int32 NeighborEid) { return EidsToCollapse.Contains(NeighborEid); })
3252   Вызывает PartitionedEids.Append(ComponentEids)
3256 Объявляет — bool bAllCollapsesSuccessful = true;
3257 Объявляет — TSet<int32> NewSelectionVids;
3258 Перебор — for (TSet<int32>& Component : EidComponents)
3260   Объявляет — FVector3d Centroid = FVector3d::Zero();
3261   Перебор — for (int32 Eid : Component)
3263     Обновляет Centroid операцией += с Mesh->GetEdgePoint(Eid, 0.5)
3265   Обновляет Centroid операцией /= с Component.Num()
3268   Объявляет — TSet<int32> UnfilteredVidsToMove;
3270   Перебор — for (int32 Eid : Component)
3273     Если (!Mesh->IsEdge(Eid))
3275       Переходит к следующей итерации — continue;
3278     Объявляет — FIndex2i EdgeVids = Mesh->GetEdgeV(Eid);
3279     Вызывает ChangeTracker.SaveVertexOneRingTriangles(EdgeVids.A, true)
3280     Вызывает ChangeTracker.SaveVertexOneRingTriangles(EdgeVids.B, true)
3281     Объявляет — FDynamicMesh3::FEdgeCollapseInfo CollapseInfo;
3282     Объявляет — EMeshResult Result = Mesh->CollapseEdge(EdgeVids.A, EdgeVids.B, CollapseOptions, CollapseInfo);
3286     Если (Result == EMeshResult::Failed_CollapseTriangle || Result == EMeshResult::Failed_CollapseQuad || Result == EMeshResult::Failed_FoundDuplicateTriangle)
3290       Записывает в bAllCollapsesSuccessful значение RemoveEdgeTrisIfNotLast(*CurrentMesh, Eid) && bAllCollapsesSuccessful
3296     Иначе
3296       Если (Result == EMeshResult::Ok)
3298         Вызывает UnfilteredVidsToMove.Add(CollapseInfo.KeptVertex)
3300       Иначе
3302         Записывает в bAllCollapsesSuccessful значение false
3306   Перебор — for (int32 Vid : UnfilteredVidsToMove)
3308     Если (Mesh->IsVertex(Vid))
3310       Вызывает Mesh->SetVertex(Vid, Centroid)
3311       Вызывает NewSelectionVids.Add(Vid)
3316 Если (!bAllCollapsesSuccessful)
3318   Вызывает GetToolManager()->DisplayMessage(PartialCollapseFailureMessage, EToolMessageLevel::UserWarning)
3321 Вызывает EmitCurrentMeshChangeAndUpdate(CollapseEdgeTransactionLabel, ChangeTracker.EndChange(), FGroupTopologySelection())
3325 Объявляет — FGroupTopologySelection NewSelection;
3326 Перебор — for (int32 Vid : NewSelectionVids)
3330   Если (!Mesh->IsVertex(Vid))
3332     Переходит к следующей итерации — continue;
3334   Объявляет — int32 CornerID = Topology->GetCornerIDFromVertexID(Vid);
3335   Если (CornerID != IndexConstants::InvalidID)
3337     Вызывает NewSelection.SelectedCornerIDs.Add(CornerID)
3342 Если (!NewSelection.IsEmpty())
3344   Вызывает SelectionMechanic->SetSelection(NewSelection)
```

<a id="sym-666933"></a>

## UEditMeshPolygonsTool::CollapseGroupEdges::__anon1428ed612702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3249 · function

```
UEditMeshPolygonsTool::CollapseGroupEdges::__anon1428ed612702(int32 CurrentEid, int32 NeighborEid)
```

Лямбда AST · строки 3249–3251

```
3248 Захват лямбды — [&EidsToCollapse]
3250 Возвращает EidsToCollapse.Contains(NeighborEid)
```

<a id="sym-666934"></a>

## UEditMeshPolygonsTool::ApplySplitSingleEdge

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3348 · function

```
void UEditMeshPolygonsTool::ApplySplitSingleEdge()
```

AST · строки 3348–3387

```
3350 Если (BeginMeshEdgeEditChange() == false)
3352   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("OnSplitFailedMessage", "Cannot Split Current Selection"), EToolMessageLevel::UserWarning)
3353   Завершает вызов без значения
3356 Объявляет — FDynamicMesh3* Mesh = CurrentMesh.Get();
3357 Объявляет — FGroupTopologySelection NewSelection;
3358 Объявляет — FDynamicMeshChangeTracker ChangeTracker(Mesh);
3359 Вызывает ChangeTracker.BeginChange()
3360 Перебор — for (FSelectedEdge& Edge : ActiveEdgeSelection)
3362   Объявляет — int32 eid = Edge.EdgeIDs[0];
3363   Если (Mesh->IsEdge(eid))
3365     Объявляет — FIndex2i et = Mesh->GetEdgeT(eid);
3366     Вызывает ChangeTracker.SaveTriangle(et.A, true)
3367     Вызывает NewSelection.SelectedGroupIDs.Add(et.A)
3368     Если (et.B != FDynamicMesh3::InvalidID)
3370       Вызывает ChangeTracker.SaveTriangle(et.B, true)
3371       Вызывает NewSelection.SelectedGroupIDs.Add(et.B)
3373     Объявляет — FDynamicMesh3::FEdgeSplitInfo SplitInfo;
3374     Если (Mesh->SplitEdge(eid, SplitInfo) == EMeshResult::Ok)
3376       Вызывает NewSelection.SelectedGroupIDs.Add(SplitInfo.NewTriangles.A)
3377       Если (SplitInfo.NewTriangles.B != FDynamicMesh3::InvalidID)
3379         Вызывает NewSelection.SelectedGroupIDs.Add(SplitInfo.NewTriangles.B)
3385 Вызывает EmitCurrentMeshChangeAndUpdate(LOCTEXT("PolyMeshSplitChange", "Split Edges"), ChangeTracker.EndChange(), NewSelection)
```

<a id="sym-666935"></a>

## UEditMeshPolygonsTool::BeginMeshFaceEditChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3392 · function

```
bool UEditMeshPolygonsTool::BeginMeshFaceEditChange()
```

AST · строки 3392–3417

```
3394 Вызывает ActiveTriangleSelection.Reset()
3397 Объявляет — const FGroupTopologySelection& ActiveSelection = SelectionMechanic->GetActiveSelection();
3398 Вызывает Topology->GetSelectedTriangles(ActiveSelection, ActiveTriangleSelection)
3399 Если (ActiveSelection.SelectedGroupIDs.Num() == 0 || ActiveTriangleSelection.Num() == 0)
3401   Возвращает false
3404 Объявляет — const FDynamicMesh3* Mesh = CurrentMesh.Get();
3405 Записывает в ActiveSelectionBounds значение FAxisAlignedBox3d::Empty()
3406 Перебор — for (int tid : ActiveTriangleSelection)
3408   Вызывает ActiveSelectionBounds.Contain(Mesh->GetTriBounds(tid))
3412 Записывает в ActiveSelectionFrameLocal значение Topology->GetSelectionFrame(ActiveSelection)
3413 Записывает в ActiveSelectionFrameWorld значение ActiveSelectionFrameLocal
3414 Вызывает ActiveSelectionFrameWorld.Transform(WorldTransform)
3416 Возвращает true
```

<a id="sym-666936"></a>

## UEditMeshPolygonsTool::EmitCurrentMeshChangeAndUpdate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3419 · function

```
void UEditMeshPolygonsTool::EmitCurrentMeshChangeAndUpdate(const FText & TransactionLabel,TUniquePtr<FDynamicMeshChange> MeshChangeIn,const FGroupTopologySelection & OutputSelection)
```

AST · строки 3419–3490

```
3427 Объявляет — constexpr bool bGroupTopologyModified = true;
3430 Вызывает GetToolManager()->BeginUndoTransaction(TransactionLabel)
3435 Объявляет — bool bReferencingSameSelection = (&SelectionMechanic->GetActiveSelection() == &OutputSelection);
3441 Объявляет — FGroupTopologySelection TempSelection;
3442 Объявляет — const FGroupTopologySelection* OutputSelectionToUse = &OutputSelection;
3445 Если (!SelectionMechanic->GetActiveSelection().IsEmpty() /* && (bSelectionModified || bGroupTopologyModified) */)
3447   Если (bReferencingSameSelection)
3450     Записывает в TempSelection значение OutputSelection
3451     Записывает в OutputSelectionToUse значение &TempSelection
3454   Вызывает SelectionMechanic->BeginChange()
3455   Вызывает SelectionMechanic->ClearSelection()
3456   Вызывает GetToolManager()->EmitObjectChange(SelectionMechanic, SelectionMechanic->EndChange(), LOCTEXT("ClearSelection", "Clear Selection"))
3461 Объявляет — TUniquePtr<FEditMeshPolygonsToolMeshChange> ChangeToEmit = MakeUnique<FEditMeshPolygonsToolMeshChange>(MoveTemp(MeshChangeIn));
3462 Если (!Topology->GetCurrentExtraCornerVids().IsEmpty())
3464   Записывает в ChangeToEmit->ExtraCornerVidsBefore значение Topology->GetCurrentExtraCornerVids()
3466 Вызывает Topology->RebuildTopology()
3467 Если (!Topology->GetCurrentExtraCornerVids().IsEmpty())
3469   Записывает в ChangeToEmit->ExtraCornerVidsAfter значение Topology->GetCurrentExtraCornerVids()
3471 Вызывает GetToolManager()->EmitObjectChange(this, MoveTemp(ChangeToEmit), TransactionLabel)
3476 Вызывает UpdateFromCurrentMesh(false)
3477 Вызывает SelectionMechanic->NotifyMeshChanged(true)
3478 Обновляет ModifiedTopologyCounter операцией += с bGroupTopologyModified
3482 Если (!OutputSelectionToUse->IsEmpty() /* && (bSelectionModified || bGroupTopologyModified) */)
3484   Вызывает SelectionMechanic->BeginChange()
3485   Вызывает SelectionMechanic->SetSelection(*OutputSelectionToUse)
3486   Вызывает GetToolManager()->EmitObjectChange(SelectionMechanic, SelectionMechanic->EndChange(), LOCTEXT("SetSelection", "Set Selection"))
3489 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-666937"></a>

## UEditMeshPolygonsTool::EmitActivityStart

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3492 · function

```
void UEditMeshPolygonsTool::EmitActivityStart(const FText & TransactionLabel)
```

AST · строки 3492–3501

```
3494 Операция — ++ActivityTimestamp
3496 Вызывает GetToolManager()->BeginUndoTransaction(TransactionLabel)
3497 Вызывает GetToolManager()->EmitObjectChange(this, MakeUnique<FPolyEditActivityStartChange>(ActivityTimestamp), TransactionLabel)
3500 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-666938"></a>

## UEditMeshPolygonsTool::BeginMeshEdgeEditChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3504 · function

```
bool UEditMeshPolygonsTool::BeginMeshEdgeEditChange()
```

AST · строки 3504–3507

```
3506 Возвращает BeginMeshEdgeEditChange([](int32) {return true; })
```

<a id="sym-666939"></a>

## UEditMeshPolygonsTool::BeginMeshEdgeEditChange::__anon1428ed612802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3506 · function

```
UEditMeshPolygonsTool::BeginMeshEdgeEditChange::__anon1428ed612802(int32)
```

Лямбда AST · строки 3506–3506

```
3506 Захват лямбды — []
3506 Возвращает true
```

<a id="sym-666940"></a>

## UEditMeshPolygonsTool::BeginMeshBoundaryEdgeEditChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3509 · function

```
bool UEditMeshPolygonsTool::BeginMeshBoundaryEdgeEditChange(bool bOnlySimple)
```

AST · строки 3509–3521

```
3511 Если (bOnlySimple)
3513   Возвращает BeginMeshEdgeEditChange( [&](int32 GroupEdgeID) { return Topology->IsBoundaryEdge(GroupEdgeID) && Topology->IsSimpleGroupEdge(GroupEdgeID); })
3516 Иначе
3518   Возвращает BeginMeshEdgeEditChange( [&](int32 GroupEdgeID) { return Topology->IsBoundaryEdge(GroupEdgeID); })
```

<a id="sym-666941"></a>

## UEditMeshPolygonsTool::BeginMeshBoundaryEdgeEditChange::__anon1428ed612902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3514 · function

```
UEditMeshPolygonsTool::BeginMeshBoundaryEdgeEditChange::__anon1428ed612902(int32 GroupEdgeID)
```

Лямбда AST · строки 3514–3514

```
3514 Захват лямбды — [&]
3514 Возвращает Topology->IsBoundaryEdge(GroupEdgeID) && Topology->IsSimpleGroupEdge(GroupEdgeID)
```

<a id="sym-666942"></a>

## UEditMeshPolygonsTool::BeginMeshBoundaryEdgeEditChange::__anon1428ed612a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3519 · function

```
UEditMeshPolygonsTool::BeginMeshBoundaryEdgeEditChange::__anon1428ed612a02(int32 GroupEdgeID)
```

Лямбда AST · строки 3519–3519

```
3519 Захват лямбды — [&]
3519 Возвращает Topology->IsBoundaryEdge(GroupEdgeID)
```

<a id="sym-666943"></a>

## UEditMeshPolygonsTool::BeginMeshEdgeEditChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3523 · function

```
bool UEditMeshPolygonsTool::BeginMeshEdgeEditChange(TFunctionRef<bool (int32)> GroupEdgeIDFilterFunc)
```

AST · строки 3523–3545

```
3525 Вызывает ActiveEdgeSelection.Reset()
3527 Объявляет — const FGroupTopologySelection& ActiveSelection = SelectionMechanic->GetActiveSelection();
3528 Объявляет — int NumEdges = ActiveSelection.SelectedEdgeIDs.Num();
3529 Если (NumEdges == 0)
3531   Возвращает false
3533 Вызывает ActiveEdgeSelection.Reserve(NumEdges)
3534 Перебор — for (int32 EdgeID : ActiveSelection.SelectedEdgeIDs)
3536   Если (GroupEdgeIDFilterFunc(EdgeID))
3538     Объявляет — FSelectedEdge& Edge = ActiveEdgeSelection.Emplace_GetRef();
3539     Записывает в Edge.EdgeTopoID значение EdgeID
3540     Записывает в Edge.EdgeIDs значение Topology->GetGroupEdgeEdges(EdgeID)
3544 Возвращает ActiveEdgeSelection.Num() > 0
```

<a id="sym-666944"></a>

## UEditMeshPolygonsTool::SetActionButtonPanelsVisible

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3547 · function

```
void UEditMeshPolygonsTool::SetActionButtonPanelsVisible(bool bVisible)
```

AST · строки 3547–3575

```
3549 Если (bTriangleMode == false)
3551   Если (EditActions)
3553     Вызывает SetToolPropertySourceEnabled(EditActions, bVisible)
3555   Если (EditEdgeActions)
3557     Вызывает SetToolPropertySourceEnabled(EditEdgeActions, bVisible)
3559   Если (EditUVActions)
3561     Вызывает SetToolPropertySourceEnabled(EditUVActions, bVisible)
3564 Иначе
3566   Если (EditActions_Triangles)
3568     Вызывает SetToolPropertySourceEnabled(EditActions_Triangles, bVisible)
3570   Если (EditEdgeActions_Triangles)
3572     Вызывает SetToolPropertySourceEnabled(EditEdgeActions_Triangles, bVisible)
```

<a id="sym-666945"></a>

## UEditMeshPolygonsTool::CanCurrentlyNestedCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3578 · function

```
bool UEditMeshPolygonsTool::CanCurrentlyNestedCancel()
```

AST · строки 3578–3584

```
3580 Если ( bTerminateOnPendingActionComplete )
3580   Возвращает false
3582 Возвращает CurrentActivity != nullptr || (SelectionMechanic && !SelectionMechanic->GetActiveSelection().IsEmpty())
```

<a id="sym-666946"></a>

## UEditMeshPolygonsTool::ExecuteNestedCancelCommand

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3586 · function

```
bool UEditMeshPolygonsTool::ExecuteNestedCancelCommand()
```

AST · строки 3586–3601

```
3588 Если (CurrentActivity)
3590   Вызывает EndCurrentActivity(EToolShutdownType::Cancel)
3591   Возвращает true
3593 Иначе
3593   Если (SelectionMechanic && !SelectionMechanic->GetActiveSelection().IsEmpty())
3595     Вызывает SelectionMechanic->BeginChange()
3596     Вызывает SelectionMechanic->ClearSelection()
3597     Вызывает GetToolManager()->EmitObjectChange(SelectionMechanic, SelectionMechanic->EndChange(), LOCTEXT("ClearSelection", "Clear Selection"))
3598     Возвращает true
3600 Возвращает false
```

<a id="sym-666947"></a>

## UEditMeshPolygonsTool::CanCurrentlyNestedAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3603 · function

```
bool UEditMeshPolygonsTool::CanCurrentlyNestedAccept()
```

AST · строки 3603–3607

```
3605 Если ( bTerminateOnPendingActionComplete )
3605   Возвращает false
3606 Возвращает CurrentActivity != nullptr
```

<a id="sym-666948"></a>

## UEditMeshPolygonsTool::ExecuteNestedAcceptCommand

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3609 · function

```
bool UEditMeshPolygonsTool::ExecuteNestedAcceptCommand()
```

AST · строки 3609–3617

```
3611 Если (CurrentActivity)
3613   Вызывает EndCurrentActivity(EToolShutdownType::Accept)
3614   Возвращает true
3616 Возвращает false
```

<a id="sym-666949"></a>

## FEditMeshPolygonsToolMeshChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3619 · function

```
void FEditMeshPolygonsToolMeshChange::Apply(UObject * Object)
```

AST · строки 3619–3630

```
3621 Объявляет — UEditMeshPolygonsTool* Tool = Cast<UEditMeshPolygonsTool>(Object);
3623 Вызывает MeshChange->Apply(Tool->CurrentMesh.Get(), false)
3624 Вызывает Tool->UpdateFromCurrentMesh(false)
3625 Операция — ++Tool->ModifiedTopologyCounter
3627 Вызывает Tool->RebuildTopologyWithGivenExtraCorners(ExtraCornerVidsAfter)
3629 Вызывает Tool->ActivityContext->OnUndoRedo.Broadcast(true)
```

<a id="sym-666950"></a>

## FEditMeshPolygonsToolMeshChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3632 · function

```
void FEditMeshPolygonsToolMeshChange::Revert(UObject * Object)
```

AST · строки 3632–3643

```
3634 Объявляет — UEditMeshPolygonsTool* Tool = Cast<UEditMeshPolygonsTool>(Object);
3636 Вызывает MeshChange->Apply(Tool->CurrentMesh.Get(), true)
3637 Вызывает Tool->UpdateFromCurrentMesh(false)
3638 Операция — ++Tool->ModifiedTopologyCounter
3640 Вызывает Tool->RebuildTopologyWithGivenExtraCorners(ExtraCornerVidsBefore)
3642 Вызывает Tool->ActivityContext->OnUndoRedo.Broadcast(true)
```

<a id="sym-666951"></a>

## FEditMeshPolygonsToolMeshChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3645 · function

```
FString FEditMeshPolygonsToolMeshChange::ToString() const
```

Возвращает результат TEXT с аргументами "FEditMeshPolygonsToolMeshChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3645–3648

```
3647 Возвращает TEXT("FEditMeshPolygonsToolMeshChange")
```

<a id="sym-666952"></a>

## FPolyEditActivityStartChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3650 · function

```
void FPolyEditActivityStartChange::Revert(UObject * Object)
```

AST · строки 3650–3655

```
3653 Вызывает Cast<UEditMeshPolygonsTool>(Object)->EndCurrentActivity(EToolShutdownType::Cancel)
3654 Записывает в bHaveDoneUndo значение true
```

<a id="sym-666953"></a>

## FPolyEditActivityStartChange::HasExpired

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3656 · function

```
bool FPolyEditActivityStartChange::HasExpired(UObject * Object) const
```

AST · строки 3656–3660

```
3658 Возвращает bHaveDoneUndo || Cast<UEditMeshPolygonsTool>(Object)->ActivityTimestamp != ActivityTimestamp
```

<a id="sym-666954"></a>

## FPolyEditActivityStartChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/EditMeshPolygonsTool.cpp, строка 3661 · function

```
FString FPolyEditActivityStartChange::ToString() const
```

Возвращает результат TEXT с аргументами "FPolyEditActivityStartChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3661–3664

```
3663 Возвращает TEXT("FPolyEditActivityStartChange")
```

<a id="sym-666955"></a>

## UHoleFillToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 31 · function

```
USingleSelectionMeshEditingTool * UHoleFillToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 31–34

```
33 Возвращает NewObject<UHoleFillTool>(SceneState.ToolManager)
```

<a id="sym-666956"></a>

## UHoleFillToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 36 · function

```
bool UHoleFillToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 36–42

```
39 Возвращает USingleSelectionMeshEditingToolBuilder::CanBuildTool(SceneState) && SceneState.TargetManager->CountSelectedAndTargetableWithPredicate(SceneState, GetTargetRequirements(), [](UActorComponent& Component) { return !ToolBuilderUtil::IsVolume(Component); }) >= 1
```

<a id="sym-666957"></a>

## UHoleFillToolBuilder::CanBuildTool::__anon9c1e3d620102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 41 · function

```
UHoleFillToolBuilder::CanBuildTool::__anon9c1e3d620102(UActorComponent& Component)
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — []
41 Возвращает !ToolBuilderUtil::IsVolume(Component)
```

<a id="sym-666958"></a>

## UHoleFillToolActions::PostAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 47 · function

```
void UHoleFillToolActions::PostAction(EHoleFillToolActions Action)
```

AST · строки 47–53

```
49 Если (ParentTool.IsValid())
51   Вызывает ParentTool->RequestAction(Action)
```

<a id="sym-666959"></a>

## UHoleFillStatisticsProperties::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 56 · function

```
void UHoleFillStatisticsProperties::Initialize(const UHoleFillTool & HoleFillTool)
```

AST · строки 56–74

```
58 Если (!HoleFillTool.BoundaryLoops.IsValid())
60   Завершает вызов без значения
63 Объявляет — int Initial = HoleFillTool.BoundaryLoops->Loops.Num();
64 Объявляет — int Selected = 0;
65 Объявляет — int Successful = 0;
66 Объявляет — int Failed = 0;
67 Объявляет — int Remaining = Initial;
69 Записывает в InitialHoles значение FString::FromInt(Initial)
70 Записывает в SelectedHoles значение FString::FromInt(Selected)
71 Записывает в SuccessfulFills значение FString::FromInt(Successful)
72 Записывает в FailedFills значение FString::FromInt(Failed)
73 Записывает в RemainingHoles значение FString::FromInt(Remaining)
```

<a id="sym-666960"></a>

## UHoleFillStatisticsProperties::Update

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 76 · function

```
void UHoleFillStatisticsProperties::Update(const UHoleFillTool & HoleFillTool,const FHoleFillOp & Op)
```

AST · строки 76–94

```
78 Если (!HoleFillTool.BoundaryLoops.IsValid())
80   Завершает вызов без значения
83 Объявляет — int Initial = HoleFillTool.BoundaryLoops->Loops.Num();
84 Объявляет — int Selected = Op.Loops.Num();
85 Объявляет — int Failed = Op.NumFailedLoops;
86 Объявляет — int Successful = Selected - Failed;
87 Объявляет — int Remaining = Initial - Successful;
89 Записывает в InitialHoles значение FString::FromInt(Initial)
90 Записывает в SelectedHoles значение FString::FromInt(Selected)
91 Записывает в SuccessfulFills значение FString::FromInt(Successful)
92 Записывает в FailedFills значение FString::FromInt(Failed)
93 Записывает в RemainingHoles значение FString::FromInt(Remaining)
```

<a id="sym-666961"></a>

## UHoleFillOperatorFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 100 · function

```
TUniquePtr<FDynamicMeshOperator> UHoleFillOperatorFactory::MakeNewOperator()
```

AST · строки 100–118

```
102 Объявляет — TUniquePtr<FHoleFillOp> FillOp = MakeUnique<FHoleFillOp>();
104 Объявляет — FTransform LocalToWorld = Cast<IPrimitiveComponentBackedTarget>(FillTool->Target)->GetWorldTransform();
105 Вызывает FillOp->SetResultTransform((FTransformSRT3d)LocalToWorld)
106 Записывает в FillOp->OriginalMesh значение FillTool->OriginalMesh
107 Записывает в FillOp->MeshUVScaleFactor значение FillTool->MeshUVScaleFactor
108 Вызывает FillTool->GetLoopsToFill(FillOp->Loops)
109 Записывает в FillOp->FillType значение FillTool->Properties->FillType
111 Записывает в FillOp->FillOptions.bRemoveIsolatedTriangles значение FillTool->Properties->bRemoveIsolatedTriangles
112 Записывает в FillOp->FillOptions.bQuickFillSmallHoles значение FillTool->Properties->bQuickFillSmallHoles
115 Записывает в FillOp->SmoothFillOptions значение FillTool->SmoothHoleFillProperties->ToSmoothFillOptions()
117 Возвращает FillOp
```

<a id="sym-666962"></a>

## UHoleFillTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 125 · function

```
void UHoleFillTool::Setup()
```

AST · строки 125–260

```
127 Вызывает USingleSelectionTool::Setup()
129 Если (!Target)
131   Завершает вызов без значения
135 Записывает в OriginalMesh значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>()
136 Записывает в *OriginalMesh значение UE::ToolTarget::GetDynamicMeshCopy(Target)
139 Записывает в Properties значение NewObject<UHoleFillToolProperties>(this, TEXT("Hole Fill Settings"))
140 Вызывает Properties->RestoreProperties(this)
141 Вызывает AddToolPropertySource(Properties)
142 Вызывает SetToolPropertySourceEnabled(Properties, true)
144 Записывает в SmoothHoleFillProperties значение NewObject<USmoothHoleFillProperties>(this, TEXT("Smooth Fill Settings"))
145 Вызывает SmoothHoleFillProperties->RestoreProperties(this)
146 Вызывает AddToolPropertySource(SmoothHoleFillProperties)
147 Вызывает SetToolPropertySourceEnabled(SmoothHoleFillProperties, Properties->FillType == EHoleFillOpFillType::Smooth)
150 Вызывает Properties->WatchProperty(Properties->FillType, [this](EHoleFillOpFillType NewType) { SetToolPropertySourceEnabled(SmoothHoleFillProperties, (NewType == EHoleFillOpFillType::Smooth)); })
156 Записывает в Actions значение NewObject<UHoleFillToolActions>(this, TEXT("Hole Fill Actions"))
157 Вызывает Actions->Initialize(this)
158 Вызывает AddToolPropertySource(Actions)
159 Вызывает SetToolPropertySourceEnabled(Actions, true)
161 Записывает в Statistics значение NewObject<UHoleFillStatisticsProperties>()
162 Вызывает AddToolPropertySource(Statistics)
163 Вызывает SetToolPropertySourceEnabled(Statistics, true)
165 Вызывает ToolPropertyObjects.Add(this)
168 Вызывает MeshSpatial.SetMesh(OriginalMesh.Get())
171 Объявляет — constexpr bool bAutoComputeLoops = true;
172 Записывает в BoundaryLoops значение MakeUnique<UE::Geometry::FMeshBoundaryLoops>(OriginalMesh.Get(), bAutoComputeLoops)
173 Объявляет — const bool bLoopsOK = !BoundaryLoops->bAborted;
175 Если (bLoopsOK && BoundaryLoops->Spans.Num() > 0)
180   Перебор — for (const FEdgeSpan& Span : BoundaryLoops->Spans)
183     Если (Span.Vertices.Num() < 2 || FDynamicMesh3::InvalidID == OriginalMesh->FindEdge(Span.Vertices[0], Span.Vertices.Last()))
185       Переходит к следующей итерации — continue;
187     Объявляет — FEdgeLoop SpanLoop(OriginalMesh.Get());
188     Если (SpanLoop.InitializeFromVertices(Span.Vertices))
190       Вызывает BoundaryLoops->Loops.Add(SpanLoop)
193   Вызывает BoundaryLoops->Spans.Empty()
198 Объявляет — IPrimitiveComponentBackedTarget* TargetComponent = Cast<IPrimitiveComponentBackedTarget>(Target);
199 Записывает в SelectionMechanic значение NewObject<UBoundarySelectionMechanic>(this)
200 Записывает в SelectionMechanic->bAddSelectionFilterPropertiesToParentTool значение false
201 Вызывает SelectionMechanic->Setup(this)
202 Записывает в SelectionMechanic->Properties->bSelectEdges значение true
203 Записывает в SelectionMechanic->Properties->bSelectFaces значение false
204 Записывает в SelectionMechanic->Properties->bSelectVertices значение false
205 Вызывает SelectionMechanic->Initialize(OriginalMesh.Get(), (FTransform3d)TargetComponent->GetWorldTransform(), GetTargetWorld(), BoundaryLoops.Get(), [this]() { return &MeshSpatial; } )
212 Вызывает SelectionMechanic->SetShouldAddToSelectionFunc([]() {return true; })
213 Вызывает SelectionMechanic->SetShouldRemoveFromSelectionFunc([]() {return true; })
215 Вызывает SelectionMechanic->OnSelectionChanged.AddUObject(this, &UHoleFillTool::OnSelectionModified)
218 Записывает в MeshUVScaleFactor значение (1.0 / OriginalMesh->GetBounds().MaxDim())
220 Вызывает Statistics->Initialize(*this)
223 Вызывает SetupPreview()
224 Вызывает InvalidatePreviewResult()
226 Если (!bLoopsOK)
228   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("LoopFindError", "Error finding hole boundary loops."), EToolMessageLevel::UserWarning)
232   Вызывает SetToolPropertySourceEnabled(Properties, false)
233   Вызывает SetToolPropertySourceEnabled(SmoothHoleFillProperties, false)
234   Вызывает SetToolPropertySourceEnabled(Actions, false)
236 Иначе
236   Если (BoundaryLoops->Loops.Num() == 0)
238     Вызывает GetToolManager()->DisplayMessage( LOCTEXT("NoHoleNotification", "This mesh has no holes to fill."), EToolMessageLevel::UserWarning)
242     Вызывает SetToolPropertySourceEnabled(Properties, false)
243     Вызывает SetToolPropertySourceEnabled(SmoothHoleFillProperties, false)
244     Вызывает SetToolPropertySourceEnabled(Actions, false)
246   Иначе
248     Вызывает GetToolManager()->DisplayMessage( LOCTEXT("HoleFillToolHighlighted", "Holes in the mesh are highlighted. Select individual holes to fill or use the Select All or Clear buttons."), EToolMessageLevel::UserNotification)
253     Вызывает TargetComponent->SetOwnerVisibility(false)
256 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Fill Holes"))
257 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("HoleFillToolDescription", "Fill Holes in the selected Mesh by adding triangles. Click on individual holes to fill them, or use the Select All button to fill all holes."), EToolMessageLevel::UserNotification)
```

<a id="sym-666963"></a>

## UHoleFillTool::Setup::__anon9c1e3d620202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 152 · function

```
UHoleFillTool::Setup::__anon9c1e3d620202(EHoleFillOpFillType NewType)
```

Лямбда AST · строки 152–154

```
151 Захват лямбды — [this]
153 Вызывает SetToolPropertySourceEnabled(SmoothHoleFillProperties, (NewType == EHoleFillOpFillType::Smooth))
```

<a id="sym-666964"></a>

## UHoleFillTool::Setup::__anon9c1e3d620302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 209 · function

```
UHoleFillTool::Setup::__anon9c1e3d620302()
```

Лямбда AST · строки 209–209

```
209 Захват лямбды — [this]
209 Возвращает &MeshSpatial
```

<a id="sym-666965"></a>

## UHoleFillTool::Setup::__anon9c1e3d620402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 212 · function

```
UHoleFillTool::Setup::__anon9c1e3d620402()
```

Лямбда AST · строки 212–212

```
212 Захват лямбды — []
212 Возвращает true
```

<a id="sym-666966"></a>

## UHoleFillTool::Setup::__anon9c1e3d620502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 213 · function

```
UHoleFillTool::Setup::__anon9c1e3d620502()
```

Лямбда AST · строки 213–213

```
213 Захват лямбды — []
213 Возвращает true
```

<a id="sym-666967"></a>

## UHoleFillTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 262 · function

```
void UHoleFillTool::OnTick(float DeltaTime)
```

AST · строки 262–275

```
264 Если (Preview)
266   Вызывает Preview->Tick(DeltaTime)
269 Если (bHavePendingAction)
271   Вызывает ApplyAction(PendingAction)
272   Записывает в bHavePendingAction значение false
273   Записывает в PendingAction значение EHoleFillToolActions::NoAction
```

<a id="sym-666968"></a>

## UHoleFillTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 277 · function

```
void UHoleFillTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

Передаёт управление InvalidatePreviewResult без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 277–280

```
279 Вызывает InvalidatePreviewResult()
```

<a id="sym-666969"></a>

## UHoleFillTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 282 · function

```
bool UHoleFillTool::CanAccept() const
```

AST · строки 282–285

```
284 Возвращает Super::CanAccept() && Preview->HaveValidResult()
```

<a id="sym-666970"></a>

## UHoleFillTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 287 · function

```
void UHoleFillTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 287–309

```
289 Вызывает Properties->SaveProperties(this)
290 Вызывает SmoothHoleFillProperties->SaveProperties(this)
292 Если (SelectionMechanic)
294   Вызывает SelectionMechanic->Shutdown()
297 Вызывает Cast<IPrimitiveComponentBackedTarget>(Target)->SetOwnerVisibility(true)
299 Объявляет — FDynamicMeshOpResult Result = Preview->Shutdown();
300 Если (ShutdownType == EToolShutdownType::Accept)
302   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("HoleFillToolTransactionName", "Hole Fill Tool"))
304   Вызывает check(Result.Mesh.Get() != nullptr)
305   Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, *Result.Mesh.Get(), true)
307   Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-666971"></a>

## UHoleFillTool::OnSelectionModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 311 · function

```
void UHoleFillTool::OnSelectionModified()
```

AST · строки 311–315

```
313 Вызывает UpdateActiveBoundaryLoopSelection()
314 Вызывает InvalidatePreviewResult()
```

<a id="sym-666972"></a>

## UHoleFillTool::RequestAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 317 · function

```
void UHoleFillTool::RequestAction(EHoleFillToolActions ActionType)
```

AST · строки 317–326

```
319 Если (bHavePendingAction)
321   Завершает вызов без значения
324 Записывает в PendingAction значение ActionType
325 Записывает в bHavePendingAction значение true
```

<a id="sym-666973"></a>

## UHoleFillTool::InvalidatePreviewResult

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 329 · function

```
void UHoleFillTool::InvalidatePreviewResult()
```

AST · строки 329–334

```
332 Вызывает GetToolManager()->DisplayMessage({}, EToolMessageLevel::UserWarning)
333 Вызывает Preview->InvalidateResult()
```

<a id="sym-666974"></a>

## UHoleFillTool::SetupPreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 336 · function

```
void UHoleFillTool::SetupPreview()
```

AST · строки 336–387

```
338 Объявляет — UHoleFillOperatorFactory* OpFactory = NewObject<UHoleFillOperatorFactory>();
339 Записывает в OpFactory->FillTool значение this
341 Записывает в Preview значение NewObject<UMeshOpPreviewWithBackgroundCompute>(OpFactory, "Preview")
342 Вызывает Preview->Setup(GetTargetWorld(), OpFactory)
343 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(Preview->PreviewMesh, Target)
345 Объявляет — FComponentMaterialSet MaterialSet;
346 Вызывает Cast<IMaterialProvider>(Target)->GetMaterialSet(MaterialSet)
347 Вызывает Preview->ConfigureMaterials(MaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()) )
352 Объявляет — UMaterialInterface* SelectionMaterial = ToolSetupUtil::GetSelectionMaterial(FLinearColor(0.8f, 0.75f, 0.0f), GetToolManager());
353 Если (SelectionMaterial != nullptr)
355   Вызывает Preview->PreviewMesh->SetSecondaryRenderMaterial(SelectionMaterial)
359 Вызывает Preview->OnOpCompleted.AddLambda( [this](const FDynamicMeshOperator* Op) { const FHoleFillOp* HoleFillOp = (const FHoleFillOp*)(Op); NewTriangleIDs = TSet<int32>(HoleFillOp->NewTriangles); // Notify the user if any holes could not be filled if (HoleFillOp->NumFailedLoops > 0) { GetToolManager()->DisplayMessage( FText::Format(LOCTEXT("FillFailNotification", "Failed to fill {0} holes."), HoleFillOp->NumFailedLoops), EToolMessageLevel::UserWarning); } Statistics->Update(*this, *HoleFillOp); })
376 Вызывает Preview->PreviewMesh->EnableSecondaryTriangleBuffers( [this](const FDynamicMesh3* Mesh, int32 TriangleID) { return NewTriangleIDs.Contains(TriangleID); })
383 Вызывает Preview->PreviewMesh->SetTransform(Cast<IPrimitiveComponentBackedTarget>(Target)->GetWorldTransform())
384 Вызывает Preview->PreviewMesh->UpdatePreview(OriginalMesh.Get())
386 Вызывает Preview->SetVisibility(true)
```

<a id="sym-666975"></a>

## UHoleFillTool::SetupPreview::__anon9c1e3d620602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 361 · function

```
UHoleFillTool::SetupPreview::__anon9c1e3d620602(const FDynamicMeshOperator* Op)
```

Лямбда AST · строки 361–374

```
360 Захват лямбды — [this]
362 Объявляет — const FHoleFillOp* HoleFillOp = (const FHoleFillOp*)(Op);
363 Записывает в NewTriangleIDs значение TSet<int32>(HoleFillOp->NewTriangles)
366 Если (HoleFillOp->NumFailedLoops > 0)
368   Вызывает GetToolManager()->DisplayMessage( FText::Format(LOCTEXT("FillFailNotification", "Failed to fill {0} holes."), HoleFillOp->NumFailedLoops), EToolMessageLevel::UserWarning)
373 Вызывает Statistics->Update(*this, *HoleFillOp)
```

<a id="sym-666976"></a>

## UHoleFillTool::SetupPreview::__anon9c1e3d620702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 378 · function

```
UHoleFillTool::SetupPreview::__anon9c1e3d620702(const FDynamicMesh3* Mesh, int32 TriangleID)
```

Лямбда AST · строки 378–380

```
377 Захват лямбды — [this]
379 Возвращает NewTriangleIDs.Contains(TriangleID)
```

<a id="sym-666977"></a>

## UHoleFillTool::ApplyAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 390 · function

```
void UHoleFillTool::ApplyAction(EHoleFillToolActions ActionType)
```

AST · строки 390–401

```
392 Выбор ветви — switch (ActionType)
394   Ветка EHoleFillToolActions::SelectAll
395     Вызывает SelectAll()
396     Выходит из ближайшего цикла или switch — break;
397   Ветка EHoleFillToolActions::ClearSelection
398     Вызывает ClearSelection()
399     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-666978"></a>

## UHoleFillTool::SelectAll

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 403 · function

```
void UHoleFillTool::SelectAll()
```

AST · строки 403–414

```
405 Объявляет — FGroupTopologySelection NewSelection;
406 Цикл — for (int32 i = 0; i < BoundaryLoops->Loops.Num(); ++i)
408   Вызывает NewSelection.SelectedEdgeIDs.Add(i)
411 Вызывает SelectionMechanic->SetSelection(NewSelection)
412 Вызывает UpdateActiveBoundaryLoopSelection()
413 Вызывает InvalidatePreviewResult()
```

<a id="sym-666979"></a>

## UHoleFillTool::ClearSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 417 · function

```
void UHoleFillTool::ClearSelection()
```

AST · строки 417–422

```
419 Вызывает SelectionMechanic->ClearSelection()
420 Вызывает UpdateActiveBoundaryLoopSelection()
421 Вызывает InvalidatePreviewResult()
```

<a id="sym-666980"></a>

## UHoleFillTool::UpdateActiveBoundaryLoopSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 424 · function

```
void UHoleFillTool::UpdateActiveBoundaryLoopSelection()
```

AST · строки 424–442

```
426 Вызывает ActiveBoundaryLoopSelection.Reset()
428 Объявляет — const FGroupTopologySelection& ActiveSelection = SelectionMechanic->GetActiveSelection();
429 Объявляет — int NumEdges = ActiveSelection.SelectedEdgeIDs.Num();
430 Если (NumEdges == 0)
432   Завершает вызов без значения
435 Вызывает ActiveBoundaryLoopSelection.Reserve(NumEdges)
436 Перебор — for (int32 EdgeID : ActiveSelection.SelectedEdgeIDs)
438   Объявляет — FSelectedBoundaryLoop& Loop = ActiveBoundaryLoopSelection.Emplace_GetRef();
439   Записывает в Loop.EdgeTopoID значение EdgeID
440   Записывает в Loop.EdgeIDs значение BoundaryLoops->Loops[EdgeID].Edges
```

<a id="sym-666981"></a>

## UHoleFillTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 445 · function

```
void UHoleFillTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 445–451

```
447 Если (SelectionMechanic)
449   Вызывает SelectionMechanic->Render(RenderAPI)
```

<a id="sym-666982"></a>

## UHoleFillTool::GetLoopsToFill

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/HoleFillTool.cpp, строка 454 · function

```
void UHoleFillTool::GetLoopsToFill(TArray<FEdgeLoop> & OutLoops) const
```

AST · строки 454–470

```
456 Вызывает OutLoops.Reset()
457 Вызывает check(BoundaryLoops.IsValid())
459 Перебор — for (const FSelectedBoundaryLoop& FillEdge : ActiveBoundaryLoopSelection)
461   Если (OriginalMesh->IsBoundaryEdge(FillEdge.EdgeIDs[0]))
463     Объявляет — int32 LoopID = BoundaryLoops->FindLoopContainingEdge(FillEdge.EdgeIDs[0]);
464     Если (LoopID >= 0)
466       Вызывает OutLoops.Add(BoundaryLoops->Loops[LoopID])
```

<a id="sym-666983"></a>

## __anon7583256d0111::MakeLatticeGraph

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 44 · function

```
void __anon7583256d0111::MakeLatticeGraph(const FFFDLattice & Lattice,FDynamicGraph3d & Graph)
```

AST · строки 44–99

```
46 Объявляет — const FVector3i& Dims = Lattice.GetDimensions();
47 Объявляет — const FVector3d& CellSize = Lattice.GetCellSize();
48 Объявляет — const FAxisAlignedBox3d& InitialBounds = Lattice.GetInitialBounds();
52 Цикл — for (int i = 0; i < Dims.X; ++i)
54   Объявляет — const double X = CellSize.X * i;
55   Цикл — for (int j = 0; j < Dims.Y; ++j)
57     Объявляет — const double Y = CellSize.Y * j;
58     Цикл — for (int k = 0; k < Dims.Z; ++k)
60       Объявляет — const double Z = CellSize.Z * k;
62       Объявляет — const FVector3d Position = InitialBounds.Min + FVector3d{ X,Y,Z };
63       Объявляет — const int P = Lattice.ControlPointIndexFromCoordinates(i, j, k);
64       Объявляет — const int VID = Graph.AppendVertex(Position);
65       Вызывает ensure(VID == P)
72 Цикл — for (int i = 0; i < Dims.X; ++i)
74   Цикл — for (int j = 0; j < Dims.Y; ++j)
76     Цикл — for (int k = 0; k < Dims.Z; ++k)
78       Объявляет — const int P = Lattice.ControlPointIndexFromCoordinates(i, j, k);
79       Если (i + 1 < Dims.X)
81         Объявляет — const int Pi = Lattice.ControlPointIndexFromCoordinates(i + 1, j, k);
82         Вызывает Graph.AppendEdge(P, Pi)
85       Если (j + 1 < Dims.Y)
87         Объявляет — const int Pj = Lattice.ControlPointIndexFromCoordinates(i, j + 1, k);
88         Вызывает Graph.AppendEdge(P, Pj)
91       Если (k + 1 < Dims.Z)
93         Объявляет — const int Pk = Lattice.ControlPointIndexFromCoordinates(i, j, k + 1);
94         Вызывает Graph.AppendEdge(P, Pk)
```

<a id="sym-666984"></a>

## ULatticeDeformerToolProperties::PostAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 104 · function

```
void ULatticeDeformerToolProperties::PostAction(ELatticeDeformerToolAction Action)
```

AST · строки 104–110

```
106 Если (ParentTool.IsValid())
108   Вызывает ParentTool->RequestAction(Action)
```

<a id="sym-666985"></a>

## ULatticeDeformerToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 115 · function

```
UMultiTargetWithSelectionTool * ULatticeDeformerToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 115–133

```
117 Объявляет — const TObjectPtr<ULatticeDeformerTool> Tool = NewObject<ULatticeDeformerTool>(SceneState.ToolManager);
120 Вызывает ensure(SceneState.TargetManager->CountSelectedAndTargetable(SceneState, GetTargetRequirements()) == 1)
121 Вызывает SceneState.TargetManager->EnumerateSelectedAndTargetableComponents(SceneState, GetTargetRequirements(), [&Tool](UActorComponent* Component) { if (Component->GetClass()->ImplementsInterface(ULatticeStateStorage::StaticClass())) { TScriptInterface<ILatticeStateStorage> LatticeInterface; LatticeInterface.SetObject(Component); LatticeInterface.SetInterface(Cast<ILatticeStateStorage>(Component)); Tool->SetLatticeStorage(LatticeInterface); } })
132 Возвращает Tool
```

<a id="sym-666986"></a>

## ULatticeDeformerToolBuilder::CreateNewTool::__anon7583256d0202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 122 · function

```
ULatticeDeformerToolBuilder::CreateNewTool::__anon7583256d0202(UActorComponent* Component)
```

Лямбда AST · строки 122–130

```
121 Захват лямбды — [&Tool]
123 Если (Component->GetClass()->ImplementsInterface(ULatticeStateStorage::StaticClass()))
125   Объявляет — TScriptInterface<ILatticeStateStorage> LatticeInterface;
126   Вызывает LatticeInterface.SetObject(Component)
127   Вызывает LatticeInterface.SetInterface(Cast<ILatticeStateStorage>(Component))
128   Вызывает Tool->SetLatticeStorage(LatticeInterface)
```

<a id="sym-666987"></a>

## ULatticeDeformerToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 135 · function

```
bool ULatticeDeformerToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 135–144

```
137 Если (RequiresInputSelection() && UE::Geometry::HaveAvailableGeometrySelection(SceneState) == false )
139   Возвращает false
143 Возвращает SceneState.TargetManager->CountSelectedAndTargetable(SceneState, GetTargetRequirements()) == 1
```

<a id="sym-666988"></a>

## ULatticeDeformerToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 146 · function

```
const FToolTargetTypeRequirements & ULatticeDeformerToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 146–155

```
148 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshProvider::StaticClass(), UDynamicMeshCommitter::StaticClass(), USceneComponentBackedTarget::StaticClass() });
154 Возвращает TypeRequirements
```

<a id="sym-666989"></a>

## ULatticeDeformerOperatorFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 160 · function

```
TUniquePtr<FDynamicMeshOperator> ULatticeDeformerOperatorFactory::MakeNewOperator()
```

AST · строки 160–191

```
162 Объявляет — ELatticeInterpolation OpInterpolationType = (LatticeDeformerTool->Settings->InterpolationType == ELatticeInterpolationType::Cubic) ? ELatticeInterpolation::Cubic : ELatticeInterpolation::Linear;
167 Объявляет — TUniquePtr<FLatticeDeformerOp> LatticeDeformOp = nullptr;
169 Если (!LatticeDeformerTool->bHasSelection)
171   Записывает в LatticeDeformOp значение MakeUnique<FLatticeDeformerOp>( LatticeDeformerTool->OriginalMesh, LatticeDeformerTool->Lattice, LatticeDeformerTool->ControlPointsMechanic->GetControlPoints(), OpInterpolationType, LatticeDeformerTool->Settings->bDeformNormals)
178 Иначе
180   Записывает в LatticeDeformOp значение MakeUnique<FLatticeDeformerOp>( LatticeDeformerTool->OriginalMesh, LatticeDeformerTool->Submesh, LatticeDeformerTool->WorldTransform, LatticeDeformerTool->Lattice, LatticeDeformerTool->ControlPointsMechanic->GetControlPoints(), OpInterpolationType, LatticeDeformerTool->Settings->bDeformNormals)
190 Возвращает LatticeDeformOp
```

<a id="sym-666990"></a>

## ULatticeDeformerTool::GetLatticeResolution

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 196 · function

```
FVector3i ULatticeDeformerTool::GetLatticeResolution() const
```

AST · строки 196–199

```
198 Возвращает FVector3i{ Settings->XAxisResolution, Settings->YAxisResolution, Settings->ZAxisResolution }
```

<a id="sym-666991"></a>

## ULatticeDeformerTool::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 201 · function

```
void ULatticeDeformerTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

Передаёт управление ControlPointsMechanic->DrawHUD с аргументами Canvas, RenderAPI. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает ControlPointsMechanic->DrawHUD(Canvas, RenderAPI)
```

<a id="sym-666992"></a>

## ULatticeDeformerTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 206 · function

```
bool ULatticeDeformerTool::CanAccept() const
```

AST · строки 206–209

```
208 Возвращает Preview != nullptr && Preview->HaveValidResult()
```

<a id="sym-666993"></a>

## ULatticeDeformerTool::InitializeLattice

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 211 · function

```
void ULatticeDeformerTool::InitializeLattice(TArray<FVector3d> & OutLatticePoints,TArray<FVector2i> & OutLatticeEdges)
```

AST · строки 211–246

```
213 Объявляет — UE::Geometry::FDynamicMesh3* MeshToDeform = nullptr;
215 Если (bHasSelection && Submesh)
217   Записывает в MeshToDeform значение &Submesh->GetSubmesh()
219 Иначе
221   Записывает в MeshToDeform значение OriginalMesh.Get()
224 Если (!LatticeStorage)
226   Записывает в Lattice значение MakeShared<FFFDLattice, ESPMode::ThreadSafe>(GetLatticeResolution(), *MeshToDeform, Settings->Padding)
228 Иначе
230   Записывает в Lattice значение MakeShared<FFFDLattice, ESPMode::ThreadSafe>(GetLatticeResolution(), MeshToDeform, 0.0f, LatticeStorage->GetInitialBounds(), LatticeStorage->GetTransform())
233 Вызывает Lattice->GenerateInitialLatticePositions(OutLatticePoints)
236 Если (!LatticeStorage)
238   Объявляет — FTransform3d LocalToWorld(Cast<ISceneComponentBackedTarget>(Targets[0])->GetWorldTransform());
239   Вызывает Algo::ForEach(OutLatticePoints, [&LocalToWorld](FVector3d& Point) { Point = LocalToWorld.TransformPosition(Point); })
245 Вызывает Lattice->GenerateLatticeEdges(OutLatticeEdges)
```

<a id="sym-666994"></a>

## ULatticeDeformerTool::InitializeLattice::__anon7583256d0302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 240 · function

```
ULatticeDeformerTool::InitializeLattice::__anon7583256d0302(FVector3d& Point)
```

Лямбда AST · строки 240–242

```
239 Захват лямбды — [&LocalToWorld]
241 Записывает в Point значение LocalToWorld.TransformPosition(Point)
```

<a id="sym-666995"></a>

## ULatticeDeformerTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 248 · function

```
void ULatticeDeformerTool::Setup()
```

AST · строки 248–408

```
250 Вызывает UInteractiveTool::Setup()
252 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Lattice Deform"))
253 Вызывает GetToolManager()->DisplayMessage(LOCTEXT("LatticeDeformerToolMessage", "Drag the lattice control points to deform the mesh"), EToolMessageLevel::UserNotification)
258 Записывает в OriginalMesh значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>()
259 Записывает в *OriginalMesh значение UE::ToolTarget::GetDynamicMeshCopy(Targets[0])
261 Записывает в bHasSelection значение HasGeometrySelection(0)
262 Если (bHasSelection)
264   Объявляет — TSet<int32> SelectionTriangleROI;
265   Объявляет — const FGeometrySelection& InputSelection = GetGeometrySelection(0);
266   Вызывает EnumerateSelectionTriangles(InputSelection, *OriginalMesh, [&](int32 TriangleID) { SelectionTriangleROI.Add(TriangleID);})
269   Записывает в Submesh значение MakeShared<FDynamicSubmesh3, ESPMode::ThreadSafe>(OriginalMesh.Get(), SelectionTriangleROI.Array())
273 Вызывает MeshTransforms::ReverseOrientationIfNeeded(*OriginalMesh, (Cast<ISceneComponentBackedTarget>(Targets[0])->GetWorldTransform()))
275 Записывает в Settings значение NewObject<ULatticeDeformerToolProperties>(this, TEXT("Lattice Deformer Tool Settings"))
276 Вызывает Settings->Initialize(this)
277 Вызывает Settings->RestoreProperties(this)
278 Вызывает AddToolPropertySource(Settings)
281 Вызывает Settings->WatchProperty(Settings->XAxisResolution, [this](int) { bShouldRebuild = true; })
282 Вызывает Settings->WatchProperty(Settings->YAxisResolution, [this](int) { bShouldRebuild = true; })
283 Вызывает Settings->WatchProperty(Settings->ZAxisResolution, [this](int) { bShouldRebuild = true; })
284 Вызывает Settings->WatchProperty(Settings->Padding, [this](float) { bShouldRebuild = true; })
285 Вызывает Settings->WatchProperty(Settings->InterpolationType, [this](ELatticeInterpolationType) { Preview->InvalidateResult(); })
289 Вызывает Settings->WatchProperty(Settings->bDeformNormals, [this](bool) { Preview->InvalidateResult(); })
293 Вызывает Settings->WatchProperty(Settings->GizmoCoordinateSystem, [this](EToolContextCoordinateSystem) { ControlPointsMechanic->SetCoordinateSystem(Settings->GizmoCoordinateSystem); })
297 Вызывает Settings->WatchProperty(Settings->bSetPivotMode, [this](bool) { ControlPointsMechanic->UpdateSetPivotMode(Settings->bSetPivotMode); })
301 Вызывает Settings->WatchProperty(Settings->bSoftDeformation, [this](bool) { if (Settings->bSoftDeformation) { RebuildDeformer(); } })
309 Если (LatticeStorage)
311   Объявляет — const FVector3i StoredResolution = LatticeStorage->GetResolution();
312   Записывает в Settings->XAxisResolution значение StoredResolution[0]
313   Записывает в Settings->YAxisResolution значение StoredResolution[1]
314   Записывает в Settings->ZAxisResolution значение StoredResolution[2]
317 Объявляет — TArray<FVector3d> LatticePoints;
318 Объявляет — TArray<FVector2i> LatticeEdges;
319 Вызывает InitializeLattice(LatticePoints, LatticeEdges)
322 Записывает в ControlPointsMechanic значение NewObject<ULatticeControlPointsMechanic>(this)
323 Вызывает ControlPointsMechanic->Setup(this)
324 Вызывает ControlPointsMechanic->SetWorld(GetTargetWorld())
325 Объявляет — FTransform3d LocalToWorld(Cast<ISceneComponentBackedTarget>(Targets[0])->GetWorldTransform());
326 Записывает в WorldTransform значение LocalToWorld
327 Вызывает ControlPointsMechanic->Initialize(LatticePoints, LatticeEdges, LocalToWorld)
329 Объявляет — auto OnPointsChangedLambda = [this]() { if (Settings->bSoftDeformation) { SoftDeformLattice(); } ResetConstrainedPoints(); Preview->InvalidateResult(); Settings->bCanChangeResolution = !ControlPointsMechanic->bHasChanged; if (SculptLayerProperties) { SculptLayerProperties->bCanEditLayers = !ControlPointsMechanic->bHasChanged; } };
343 Вызывает ControlPointsMechanic->OnPointsChanged.AddLambda(OnPointsChangedLambda)
345 Вызывает ControlPointsMechanic->OnSelectionChanged.AddLambda([this]() { if (Settings->bSoftDeformation) { RebuildDeformer(); } })
353 Вызывает ControlPointsMechanic->SetCoordinateSystem(Settings->GizmoCoordinateSystem)
354 Вызывает ControlPointsMechanic->UpdateSetPivotMode(Settings->bSetPivotMode)
357 Записывает в ControlPointsMechanic->ShouldHideGizmo значение ULatticeControlPointsMechanic::FShouldHideGizmo::CreateLambda([this]()->bool { for (int32 VID : ControlPointsMechanic->GetSelectedPointIDs()) { if (!ConstrainedLatticePoints.Contains(VID)) { return false; // found a selected point that is not constrained } } return true; })
370 Вызывает StartPreview()
373 Если (ISceneComponentBackedTarget* SceneComponentTarget = Cast<ISceneComponentBackedTarget>(Targets[0]))
375   Если (IMeshSculptLayersManager* SculptLayersManager = Cast<IMeshSculptLayersManager>(SceneComponentTarget->GetOwnerSceneComponent()))
377     Если (SculptLayersManager->HasSculptLayers())
379       Записывает в SculptLayerProperties значение NewObject<UMeshSculptLayerProperties>(this)
380       Вызывает SculptLayerProperties->Init(this, SculptLayersManager->NumLockedBaseSculptLayers())
381       Вызывает AddToolPropertySource(SculptLayerProperties)
386 Если (LatticeStorage)
388   Объявляет — TArray<FVector3d> SavedPoints;
389   Вызывает LatticeStorage->ReadLatticePoints(SavedPoints)
390   Если (SavedPoints.Num() == LatticePoints.Num())
392     Вызывает ControlPointsMechanic->UpdatePointLocations(SavedPoints)
393     Записывает в ControlPointsMechanic->bHasChanged значение true
394     Вызывает OnPointsChangedLambda()
397   Записывает в Settings->InterpolationType значение LatticeStorage->ReadInterpolationType()
399   Вызывает LatticeStorage->InteractiveToolStarted()
402 Если (Settings->bSoftDeformation)
404   Вызывает RebuildDeformer()
407 Вызывает Settings->SilentUpdateWatched()
```

<a id="sym-666996"></a>

## ULatticeDeformerTool::Setup::__anon7583256d0402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 267 · function

```
ULatticeDeformerTool::Setup::__anon7583256d0402(int32 TriangleID)
```

Лямбда AST · строки 267–267

```
267 Захват лямбды — [&]
267 Вызывает SelectionTriangleROI.Add(TriangleID)
```

<a id="sym-666997"></a>

## ULatticeDeformerTool::Setup::__anon7583256d0502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 281 · function

```
ULatticeDeformerTool::Setup::__anon7583256d0502(int)
```

Лямбда AST · строки 281–281

```
281 Захват лямбды — [this]
281 Записывает в bShouldRebuild значение true
```

<a id="sym-666998"></a>

## ULatticeDeformerTool::Setup::__anon7583256d0602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 282 · function

```
ULatticeDeformerTool::Setup::__anon7583256d0602(int)
```

Лямбда AST · строки 282–282

```
282 Захват лямбды — [this]
282 Записывает в bShouldRebuild значение true
```

<a id="sym-666999"></a>

## ULatticeDeformerTool::Setup::__anon7583256d0702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 283 · function

```
ULatticeDeformerTool::Setup::__anon7583256d0702(int)
```

Лямбда AST · строки 283–283

```
283 Захват лямбды — [this]
283 Записывает в bShouldRebuild значение true
```

<a id="sym-667000"></a>

## ULatticeDeformerTool::Setup::__anon7583256d0802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 284 · function

```
ULatticeDeformerTool::Setup::__anon7583256d0802(float)
```

Лямбда AST · строки 284–284

```
284 Захват лямбды — [this]
284 Записывает в bShouldRebuild значение true
```

