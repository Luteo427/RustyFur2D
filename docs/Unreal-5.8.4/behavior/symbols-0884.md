# Записи 883001–884000

[По модулям](README.md) · [Предыдущий том](symbols-0883.md) · [Следующий том](symbols-0885.md)

<a id="sym-883001"></a>

## UPropertyHasNameFilter::DoesAnyOwningPropertyMatch

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/PropertyHasNameFilter.cpp, строка 15 · function

```
bool UPropertyHasNameFilter::DoesAnyOwningPropertyMatch(const FIsPropertyValidParams & Params) const
```

AST · строки 15–26

```
17 Объявляет — FIsPropertyValidParams ModifiableParams = Params;
18 Цикл — for (int32 NameIndex = 0; NameIndex < Params.PropertyPath.Num(); ++NameIndex)
20   Если (GetPropertyMatchResult(Params.PropertyPath[NameIndex]) == EFilterResult::Include)
22     Возвращает true
25 Возвращает false
```

<a id="sym-883002"></a>

## UPropertyHasNameFilter::GetPropertyMatchResult

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/PropertyHasNameFilter.cpp, строка 28 · function

```
EFilterResult::Type UPropertyHasNameFilter::GetPropertyMatchResult(const FString & PropertyNName) const
```

AST · строки 28–96

```
30 Операция — class FNameMatcher { public: FNameMatcher(ENameMatchingRule::Type MatchingRule, const TFieldPath<FProperty>& Property) : MatchingRule(MatchingRule) , PropertyName(Property->GetName()) {} FNameMatcher(ENameMatchingRule::Type MatchingRule, FString PropertyName) : MatchingRule(MatchingRule) , PropertyName(MoveTemp(PropertyName)) {} bool MatchesName(const FString& AllowedName) const { switch(MatchingRule) { case ENameMatchingRule::MatchesExactly: return MatchesExactly(AllowedName); case ENameMatchingRule::MatchesIgnoreCase: return MatchesIgnoreCase(AllowedName); case ENameMatchingRule::ContainsExactly: return ContainsExactly(AllowedName); case ENameMatchingRule::ContainsIgnoreCase: return ContainsIgnoreCase(AllowedName); default: ensure(false); return false; } } private: ENameMatchingRule::Type MatchingRule; const FString PropertyName; bool MatchesExactly(const FString& AllowedName) const { return PropertyName.Equals(AllowedName, ESearchCase::CaseSensitive); } bool MatchesIgnoreCase(const FString& AllowedName) const { return PropertyName.Equals(AllowedName, ESearchCase::IgnoreCase); } bool ContainsExactly(const FString& AllowedName) const { return PropertyName.Find(AllowedName, ESearchCase::CaseSensitive) != INDEX_NONE; } bool ContainsIgnoreCase(const FString& AllowedName) const { return PropertyName.Find(AllowedName, ESearchCase::IgnoreCase) != INDEX_NONE; } }
87 Объявляет — const FNameMatcher NameMatcher(NameMatchingRule, PropertyNName);
88 Перебор — for (const FString& AllowedPropertyName : AllowedNames)
90   Если (NameMatcher.MatchesName(AllowedPropertyName))
92     Возвращает EFilterResult::Include
95 Возвращает EFilterResult::Exclude
```

<a id="sym-883003"></a>

## UPropertyHasNameFilter::GetPropertyMatchResult::FNameMatcher::FNameMatcher

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/PropertyHasNameFilter.cpp, строка 34 · function

```
UPropertyHasNameFilter::GetPropertyMatchResult::FNameMatcher::FNameMatcher(ENameMatchingRule::Type MatchingRule,const TFieldPath<FProperty> & Property)
```

AST · строки 34–37

```
35 Инициализирует — : MatchingRule(MatchingRule) , PropertyName(Property->GetName())
37 Пустое тело функции.
```

<a id="sym-883004"></a>

## UPropertyHasNameFilter::GetPropertyMatchResult::FNameMatcher::FNameMatcher

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/PropertyHasNameFilter.cpp, строка 38 · function

```
UPropertyHasNameFilter::GetPropertyMatchResult::FNameMatcher::FNameMatcher(ENameMatchingRule::Type MatchingRule,FString PropertyName)
```

AST · строки 38–41

```
39 Инициализирует — : MatchingRule(MatchingRule) , PropertyName(MoveTemp(PropertyName))
41 Пустое тело функции.
```

<a id="sym-883005"></a>

## UPropertyHasNameFilter::GetPropertyMatchResult::FNameMatcher::MatchesName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/PropertyHasNameFilter.cpp, строка 43 · function

```
bool UPropertyHasNameFilter::GetPropertyMatchResult::FNameMatcher::MatchesName(const FString & AllowedName) const
```

AST · строки 43–59

```
45 Выбор ветви — switch(MatchingRule)
47   Ветка ENameMatchingRule::MatchesExactly
48     Возвращает MatchesExactly(AllowedName)
49   Ветка ENameMatchingRule::MatchesIgnoreCase
50     Возвращает MatchesIgnoreCase(AllowedName)
51   Ветка ENameMatchingRule::ContainsExactly
52     Возвращает ContainsExactly(AllowedName)
53   Ветка ENameMatchingRule::ContainsIgnoreCase
54     Возвращает ContainsIgnoreCase(AllowedName)
55   Ветка default
56     Вызывает ensure(false)
57     Возвращает false
```

<a id="sym-883006"></a>

## UPropertyHasNameFilter::GetPropertyMatchResult::FNameMatcher::MatchesExactly

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/PropertyHasNameFilter.cpp, строка 66 · function

```
bool UPropertyHasNameFilter::GetPropertyMatchResult::FNameMatcher::MatchesExactly(const FString & AllowedName) const
```

Возвращает результат PropertyName.Equals с аргументами AllowedName, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает PropertyName.Equals(AllowedName, ESearchCase::CaseSensitive)
```

<a id="sym-883007"></a>

## UPropertyHasNameFilter::GetPropertyMatchResult::FNameMatcher::MatchesIgnoreCase

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/PropertyHasNameFilter.cpp, строка 71 · function

```
bool UPropertyHasNameFilter::GetPropertyMatchResult::FNameMatcher::MatchesIgnoreCase(const FString & AllowedName) const
```

Возвращает результат PropertyName.Equals с аргументами AllowedName, ESearchCase::IgnoreCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает PropertyName.Equals(AllowedName, ESearchCase::IgnoreCase)
```

<a id="sym-883008"></a>

## UPropertyHasNameFilter::GetPropertyMatchResult::FNameMatcher::ContainsExactly

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/PropertyHasNameFilter.cpp, строка 76 · function

```
bool UPropertyHasNameFilter::GetPropertyMatchResult::FNameMatcher::ContainsExactly(const FString & AllowedName) const
```

AST · строки 76–79

```
78 Возвращает PropertyName.Find(AllowedName, ESearchCase::CaseSensitive) != INDEX_NONE
```

<a id="sym-883009"></a>

## UPropertyHasNameFilter::GetPropertyMatchResult::FNameMatcher::ContainsIgnoreCase

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/PropertyHasNameFilter.cpp, строка 81 · function

```
bool UPropertyHasNameFilter::GetPropertyMatchResult::FNameMatcher::ContainsIgnoreCase(const FString & AllowedName) const
```

AST · строки 81–84

```
83 Возвращает PropertyName.Find(AllowedName, ESearchCase::IgnoreCase) != INDEX_NONE
```

<a id="sym-883010"></a>

## UPropertySelectorFilter::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/PropertySelector/PropertySelectorFilter.cpp, строка 5 · function

```
EFilterResult::Type UPropertySelectorFilter::IsActorValid(const FIsActorValidParams & Params) const
```

AST · строки 5–8

```
7 Возвращает DefaultResult
```

<a id="sym-883011"></a>

## UPropertySelectorFilter::IsDeletedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/PropertySelector/PropertySelectorFilter.cpp, строка 10 · function

```
EFilterResult::Type UPropertySelectorFilter::IsDeletedActorValid(const FIsDeletedActorValidParams & Params) const
```

AST · строки 10–13

```
12 Возвращает DefaultResult
```

<a id="sym-883012"></a>

## UPropertySelectorFilter::IsAddedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/PropertySelector/PropertySelectorFilter.cpp, строка 15 · function

```
EFilterResult::Type UPropertySelectorFilter::IsAddedActorValid(const FIsAddedActorValidParams & Params) const
```

AST · строки 15–18

```
17 Возвращает DefaultResult
```

<a id="sym-883013"></a>

## UTransformPropertyFilter::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/PropertySelector/TransformPropertyFilter.cpp, строка 14 · function

```
EFilterResult::Type UTransformPropertyFilter::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

AST · строки 14–37

```
16 Объявляет — const FName MemberPropertyName = Params.Property->GetFName();
18 Объявляет — const bool bIsLocation = MemberPropertyName == Name_RelativeLocation;
19 Если (bIsLocation)
21   Возвращает Location
24 Объявляет — const bool bIsRotation = MemberPropertyName == Name_RelativeRotation;
25 Если (bIsRotation)
27   Возвращает Rotation
30 Объявляет — const bool bIsScale = MemberPropertyName == Name_RelativeScale3D;
31 Если (bIsScale)
33   Возвращает Scale
36 Возвращает Super::IsPropertyValid(Params)
```

<a id="sym-883014"></a>

## UPropertyTypeFilter::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/Builtin/PropertyTypeFilter.cpp, строка 7 · function

```
EFilterResult::Type UPropertyTypeFilter::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

AST · строки 7–122

```
9 Объявляет — const FProperty* Property = Params.Property.Get();
10 Перебор — for (const EBlueprintPropertyType::Type AllowedType : AllowedTypes)
12   Выбор ветви — switch(AllowedType)
14     Ветка EBlueprintPropertyType::Byte
15       Если (CastField<FByteProperty>(Property))
17         Возвращает EFilterResult::Include
19       Выходит из ближайшего цикла или switch — break;
20     Ветка EBlueprintPropertyType::Int
21       Если (CastField<FIntProperty>(Property))
23         Возвращает EFilterResult::Include
25       Выходит из ближайшего цикла или switch — break;
26     Ветка EBlueprintPropertyType::Int64
27       Если (CastField<FInt64Property>(Property))
29         Возвращает EFilterResult::Include
31       Выходит из ближайшего цикла или switch — break;
32     Ветка EBlueprintPropertyType::Bool
33       Если (CastField<FBoolProperty>(Property))
35         Возвращает EFilterResult::Include
37       Выходит из ближайшего цикла или switch — break;
38     Ветка EBlueprintPropertyType::Float
39       Если (CastField<FFloatProperty>(Property))
41         Возвращает EFilterResult::Include
43       Выходит из ближайшего цикла или switch — break;
44     Ветка EBlueprintPropertyType::ObjectReference
45       Если (CastField<FObjectProperty>(Property))
47         Возвращает EFilterResult::Include
49       Выходит из ближайшего цикла или switch — break;
50     Ветка EBlueprintPropertyType::Name
51       Если (CastField<FNameProperty>(Property))
53         Возвращает EFilterResult::Include
55       Выходит из ближайшего цикла или switch — break;
56     Ветка EBlueprintPropertyType::Interface
57       Если (CastField<FInterfaceProperty>(Property))
59         Возвращает EFilterResult::Include
61       Выходит из ближайшего цикла или switch — break;
62     Ветка EBlueprintPropertyType::Struct
63       Если (CastField<FStructProperty>(Property))
65         Возвращает EFilterResult::Include
67       Выходит из ближайшего цикла или switch — break;
68     Ветка EBlueprintPropertyType::String
69       Если (CastField<FStrProperty>(Property))
71         Возвращает EFilterResult::Include
73       Выходит из ближайшего цикла или switch — break;
74     Ветка EBlueprintPropertyType::Text
75       Если (CastField<FTextProperty>(Property))
77         Возвращает EFilterResult::Include
79       Выходит из ближайшего цикла или switch — break;
80     Ветка EBlueprintPropertyType::WeakObjectReference
81       Если (CastField<FWeakObjectProperty>(Property))
83         Возвращает EFilterResult::Include
85       Выходит из ближайшего цикла или switch — break;
86     Ветка EBlueprintPropertyType::SoftObjectReference
87       Если (CastField<FSoftObjectProperty>(Property))
89         Возвращает EFilterResult::Include
91       Выходит из ближайшего цикла или switch — break;
92     Ветка EBlueprintPropertyType::Double
93       Если (CastField<FDoubleProperty>(Property))
95         Возвращает EFilterResult::Include
97       Выходит из ближайшего цикла или switch — break;
98     Ветка EBlueprintPropertyType::Array
99       Если (CastField<FArrayProperty>(Property))
101         Возвращает EFilterResult::Include
103       Выходит из ближайшего цикла или switch — break;
104     Ветка EBlueprintPropertyType::Map
105       Если (CastField<FMapProperty>(Property))
107         Возвращает EFilterResult::Include
109       Выходит из ближайшего цикла или switch — break;
110     Ветка EBlueprintPropertyType::Set
111       Если (CastField<FSetProperty>(Property))
113         Возвращает EFilterResult::Include
115       Выходит из ближайшего цикла или switch — break;
116     Ветка default
117       Вызывает checkNoEntry()
121 Возвращает EFilterResult::Exclude
```

<a id="sym-883015"></a>

## UFilterBlueprintFunctionLibrary::CreateFilterByClass

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/FilterBlueprintFunctionLibrary.cpp, строка 8 · function

```
ULevelSnapshotFilter * UFilterBlueprintFunctionLibrary::CreateFilterByClass(const TSubclassOf<ULevelSnapshotFilter> & Class,FName Name,UObject * Outer)
```

AST · строки 8–16

```
10 Если (!IsValid(Outer))
12   Записывает в Outer значение GetTransientPackage()
15 Возвращает NewObject<ULevelSnapshotFilter>(Outer, Class, Name)
```

<a id="sym-883016"></a>

## ULevelSnapshotFilter::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/LevelSnapshotFilters.cpp, строка 5 · function

```
EFilterResult::Type ULevelSnapshotFilter::IsActorValid(const FIsActorValidParams & Params) const
```

AST · строки 5–8

```
7 Возвращает EFilterResult::DoNotCare
```

<a id="sym-883017"></a>

## ULevelSnapshotFilter::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/LevelSnapshotFilters.cpp, строка 10 · function

```
EFilterResult::Type ULevelSnapshotFilter::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

AST · строки 10–13

```
12 Возвращает EFilterResult::DoNotCare
```

<a id="sym-883018"></a>

## ULevelSnapshotFilter::IsDeletedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/LevelSnapshotFilters.cpp, строка 15 · function

```
EFilterResult::Type ULevelSnapshotFilter::IsDeletedActorValid(const FIsDeletedActorValidParams & Params) const
```

AST · строки 15–18

```
17 Возвращает EFilterResult::DoNotCare
```

<a id="sym-883019"></a>

## ULevelSnapshotFilter::IsAddedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/LevelSnapshotFilters.cpp, строка 20 · function

```
EFilterResult::Type ULevelSnapshotFilter::IsAddedActorValid(const FIsAddedActorValidParams & Params) const
```

AST · строки 20–23

```
22 Возвращает EFilterResult::DoNotCare
```

<a id="sym-883020"></a>

## ULevelSnapshotFilter::IsDeletedComponentValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/LevelSnapshotFilters.cpp, строка 25 · function

```
EFilterResult::Type ULevelSnapshotFilter::IsDeletedComponentValid(const FIsDeletedComponentValidParams & Params) const
```

AST · строки 25–28

```
27 Возвращает EFilterResult::DoNotCare
```

<a id="sym-883021"></a>

## ULevelSnapshotFilter::IsAddedComponentValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/LevelSnapshotFilters.cpp, строка 30 · function

```
EFilterResult::Type ULevelSnapshotFilter::IsAddedComponentValid(const FIsAddedComponentValidParams & Params) const
```

AST · строки 30–33

```
32 Возвращает EFilterResult::DoNotCare
```

<a id="sym-883022"></a>

## ULevelSnapshotBlueprintFilter::IsActorValid_Implementation

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/LevelSnapshotFilters.cpp, строка 35 · function

```
EFilterResult::Type ULevelSnapshotBlueprintFilter::IsActorValid_Implementation(const FIsActorValidParams & Params) const
```

AST · строки 35–38

```
37 Возвращает EFilterResult::DoNotCare
```

<a id="sym-883023"></a>

## ULevelSnapshotBlueprintFilter::IsPropertyValid_Implementation

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/LevelSnapshotFilters.cpp, строка 40 · function

```
EFilterResult::Type ULevelSnapshotBlueprintFilter::IsPropertyValid_Implementation(const FIsPropertyValidParams & Params) const
```

AST · строки 40–43

```
42 Возвращает EFilterResult::DoNotCare
```

<a id="sym-883024"></a>

## ULevelSnapshotBlueprintFilter::IsDeletedActorValid_Implementation

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/LevelSnapshotFilters.cpp, строка 45 · function

```
EFilterResult::Type ULevelSnapshotBlueprintFilter::IsDeletedActorValid_Implementation(const FIsDeletedActorValidParams & Params) const
```

AST · строки 45–48

```
47 Возвращает EFilterResult::DoNotCare
```

<a id="sym-883025"></a>

## ULevelSnapshotBlueprintFilter::IsAddedActorValid_Implementation

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/LevelSnapshotFilters.cpp, строка 50 · function

```
EFilterResult::Type ULevelSnapshotBlueprintFilter::IsAddedActorValid_Implementation(const FIsAddedActorValidParams & Params) const
```

AST · строки 50–53

```
52 Возвращает EFilterResult::DoNotCare
```

<a id="sym-883026"></a>

## ULevelSnapshotBlueprintFilter::IsDeletedComponentValid_Implementation

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/LevelSnapshotFilters.cpp, строка 55 · function

```
EFilterResult::Type ULevelSnapshotBlueprintFilter::IsDeletedComponentValid_Implementation(const FIsDeletedComponentValidParams & Params) const
```

AST · строки 55–58

```
57 Возвращает EFilterResult::DoNotCare
```

<a id="sym-883027"></a>

## ULevelSnapshotBlueprintFilter::IsAddedComponentValid_Implementation

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/LevelSnapshotFilters.cpp, строка 60 · function

```
EFilterResult::Type ULevelSnapshotBlueprintFilter::IsAddedComponentValid_Implementation(const FIsAddedComponentValidParams & Params) const
```

AST · строки 60–63

```
62 Возвращает EFilterResult::DoNotCare
```

<a id="sym-883028"></a>

## FLevelSnapshotFiltersModule::StartupModule

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/LevelSnapshotFiltersModule.cpp, строка 7 · function

```
void FLevelSnapshotFiltersModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-883029"></a>

## FLevelSnapshotFiltersModule::ShutdownModule

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/LevelSnapshotFiltersModule.cpp, строка 12 · function

```
void FLevelSnapshotFiltersModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-883030"></a>

## UPropertyBlueprintFunctionLibrary::GetPropertyOriginPath

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/PropertyBlueprintFunctionLibrary.cpp, строка 7 · function

```
FString UPropertyBlueprintFunctionLibrary::GetPropertyOriginPath(const TFieldPath<FProperty> & Property)
```

Возвращает результат Property.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает Property.ToString()
```

<a id="sym-883031"></a>

## UPropertyBlueprintFunctionLibrary::GetPropertyName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/PropertyBlueprintFunctionLibrary.cpp, строка 12 · function

```
FString UPropertyBlueprintFunctionLibrary::GetPropertyName(const TFieldPath<FProperty> & Property)
```

Возвращает результат Property->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает Property->GetName()
```

<a id="sym-883032"></a>

## UPropertyBlueprintFunctionLibrary::LoadSnapshotActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/PropertyBlueprintFunctionLibrary.cpp, строка 17 · function

```
AActor * UPropertyBlueprintFunctionLibrary::LoadSnapshotActor(const FIsDeletedActorValidParams & Params)
```

AST · строки 17–20

```
19 Возвращает ensure(Params.HelperForDeserialization) ? Params.HelperForDeserialization(Params.SavedActorPath) : nullptr
```

<a id="sym-883033"></a>

## UPropertyBlueprintFunctionLibrary::GetActorClassFromDeletedParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Private/PropertyBlueprintFunctionLibrary.cpp, строка 22 · function

```
UClass * UPropertyBlueprintFunctionLibrary::GetActorClassFromDeletedParams(const FIsDeletedActorValidParams & Params)
```

AST · строки 22–25

```
24 Возвращает ensure(Params.ClassGetter) ? Params.ClassGetter(Params.SavedActorPath) : nullptr
```

<a id="sym-883034"></a>

## UActorChangedTransformFilter::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/ActorChangedTransformFilter.h, строка 32 · prototype

```
EFilterResult::Type UActorChangedTransformFilter::IsActorValid(const FIsActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882951)

Комментарий исходника

```
~ Begin ULevelSnapshotFilter Interface
```

<a id="sym-883035"></a>

## UActorDependentPropertyFilter::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/ActorDependentPropertyFilter.h, строка 37 · prototype

```
EFilterResult::Type UActorDependentPropertyFilter::IsActorValid(const FIsActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882952)

Комментарий исходника

```
~ Begin ULevelSnapshotFilter Interface
```

<a id="sym-883036"></a>

## UActorDependentPropertyFilter::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/ActorDependentPropertyFilter.h, строка 38 · prototype

```
EFilterResult::Type UActorDependentPropertyFilter::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882953)

<a id="sym-883037"></a>

## UActorHasTagFilter::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/ActorHasTagFilter.h, строка 43 · prototype

```
EFilterResult::Type UActorHasTagFilter::IsActorValid(const FIsActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882954)

Комментарий исходника

```
~ Begin ULevelSnapshotFilter Interface
```

<a id="sym-883038"></a>

## UActorInMapFilter::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/ActorInMapFilter.h, строка 18 · prototype

```
EFilterResult::Type UActorInMapFilter::IsActorValid(const FIsActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882962)

Комментарий исходника

```
~ Begin ULevelSnapshotFilter Interface
```

<a id="sym-883039"></a>

## UActorInMapFilter::IsAddedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/ActorInMapFilter.h, строка 19 · prototype

```
EFilterResult::Type UActorInMapFilter::IsAddedActorValid(const FIsAddedActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882963)

<a id="sym-883040"></a>

## UActorInMapFilter::IsDeletedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/ActorInMapFilter.h, строка 20 · prototype

```
EFilterResult::Type UActorInMapFilter::IsDeletedActorValid(const FIsDeletedActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882964)

<a id="sym-883041"></a>

## UActorSelectorFilter::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/ActorSelector/ActorSelectorFilter.h, строка 19 · prototype

```
EFilterResult::Type UActorSelectorFilter::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882965)

Комментарий исходника

```
~ Begin ULevelSnapshotFilter Interface
```

<a id="sym-883042"></a>

## UActorSelectorFilter::IsDeletedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/ActorSelector/ActorSelectorFilter.h, строка 20 · prototype

```
EFilterResult::Type UActorSelectorFilter::IsDeletedActorValid(const FIsDeletedActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882966)

<a id="sym-883043"></a>

## UActorSelectorFilter::IsAddedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/ActorSelector/ActorSelectorFilter.h, строка 21 · prototype

```
EFilterResult::Type UActorSelectorFilter::IsAddedActorValid(const FIsAddedActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882967)

<a id="sym-883044"></a>

## UAndFilter::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/BlueprintOnly/AndFilter.h, строка 16 · prototype

```
EFilterResult::Type UAndFilter::IsActorValid(const FIsActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882968)

Комментарий исходника

```
~ Begin ULevelSnapshotFilter Interface
```

<a id="sym-883045"></a>

## UAndFilter::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/BlueprintOnly/AndFilter.h, строка 17 · prototype

```
EFilterResult::Type UAndFilter::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882970)

<a id="sym-883046"></a>

## UAndFilter::IsDeletedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/BlueprintOnly/AndFilter.h, строка 18 · prototype

```
EFilterResult::Type UAndFilter::IsDeletedActorValid(const FIsDeletedActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882972)

<a id="sym-883047"></a>

## UAndFilter::IsAddedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/BlueprintOnly/AndFilter.h, строка 19 · prototype

```
EFilterResult::Type UAndFilter::IsAddedActorValid(const FIsAddedActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882974)

<a id="sym-883048"></a>

## UAndFilter::EvaluateAndChain

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/BlueprintOnly/AndFilter.h, строка 24 · prototype

```
EFilterResult::Type UAndFilter::EvaluateAndChain(TFunction<EFilterResult::Type (ULevelSnapshotFilter *)> EvaluateFilterCallback) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882976)

<a id="sym-883049"></a>

## UNegationFilter::CreateChild

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/BlueprintOnly/NegationFilter.h, строка 28 · prototype

```
ULevelSnapshotFilter * UNegationFilter::CreateChild(const TSubclassOf<ULevelSnapshotFilter> & ChildClass)
```

[Разбор связанной реализации](symbols-0883.md#sym-882978)

Комментарий исходника

```
Creates an instanced child.
If you intend to save this filter, you should use this function instead of SetExternalChild;
```

<a id="sym-883050"></a>

## UNegationFilter::SetExternalChild

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/BlueprintOnly/NegationFilter.h, строка 35 · prototype

```
void UNegationFilter::SetExternalChild(ULevelSnapshotFilter * NewChild)
```

[Разбор связанной реализации](symbols-0883.md#sym-882979)

Комментарий исходника

```
Creates an instanced child.
If you intend to save this filter, you should use CreateChild;
```

<a id="sym-883051"></a>

## UNegationFilter::GetChild

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/BlueprintOnly/NegationFilter.h, строка 38 · prototype

```
ULevelSnapshotFilter * UNegationFilter::GetChild() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882980)

<a id="sym-883052"></a>

## UNegationFilter::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/BlueprintOnly/NegationFilter.h, строка 41 · prototype

```
EFilterResult::Type UNegationFilter::IsActorValid(const FIsActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882981)

Комментарий исходника

```
~ Begin ULevelSnapshotFilter Interface
```

<a id="sym-883053"></a>

## UNegationFilter::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/BlueprintOnly/NegationFilter.h, строка 42 · prototype

```
EFilterResult::Type UNegationFilter::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882982)

<a id="sym-883054"></a>

## UNegationFilter::IsDeletedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/BlueprintOnly/NegationFilter.h, строка 43 · prototype

```
EFilterResult::Type UNegationFilter::IsDeletedActorValid(const FIsDeletedActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882983)

<a id="sym-883055"></a>

## UNegationFilter::IsAddedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/BlueprintOnly/NegationFilter.h, строка 44 · prototype

```
EFilterResult::Type UNegationFilter::IsAddedActorValid(const FIsAddedActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882984)

<a id="sym-883056"></a>

## UOrFilter::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/BlueprintOnly/OrFilter.h, строка 16 · prototype

```
EFilterResult::Type UOrFilter::IsActorValid(const FIsActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882985)

Комментарий исходника

```
~ Begin ULevelSnapshotFilter Interface
```

<a id="sym-883057"></a>

## UOrFilter::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/BlueprintOnly/OrFilter.h, строка 17 · prototype

```
EFilterResult::Type UOrFilter::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882987)

<a id="sym-883058"></a>

## UOrFilter::IsDeletedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/BlueprintOnly/OrFilter.h, строка 18 · prototype

```
EFilterResult::Type UOrFilter::IsDeletedActorValid(const FIsDeletedActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882989)

<a id="sym-883059"></a>

## UOrFilter::IsAddedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/BlueprintOnly/OrFilter.h, строка 19 · prototype

```
EFilterResult::Type UOrFilter::IsAddedActorValid(const FIsAddedActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882991)

<a id="sym-883060"></a>

## UOrFilter::EvaluateOrChain

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/BlueprintOnly/OrFilter.h, строка 24 · prototype

```
EFilterResult::Type UOrFilter::EvaluateOrChain(TFunction<EFilterResult::Type (ULevelSnapshotFilter *)> EvaluateFilterCallback) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882993)

<a id="sym-883061"></a>

## UParentFilter::AddChild

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/BlueprintOnly/ParentFilter.h, строка 22 · prototype

```
void UParentFilter::AddChild(ULevelSnapshotFilter * Filter)
```

[Разбор связанной реализации](symbols-0883.md#sym-882995)

Комментарий исходника

```
Adds a child you already created to this filter

If you intend to save your filter, add children using CreateChild.
```

<a id="sym-883062"></a>

## UParentFilter::RemovedChild

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/BlueprintOnly/ParentFilter.h, строка 26 · prototype

```
bool UParentFilter::RemovedChild(ULevelSnapshotFilter * Filter)
```

[Разбор связанной реализации](symbols-0883.md#sym-882996)

Комментарий исходника

```
Removes a child from this filter
```

<a id="sym-883063"></a>

## UParentFilter::CreateChild

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/BlueprintOnly/ParentFilter.h, строка 33 · prototype

```
ULevelSnapshotFilter * UParentFilter::CreateChild(const TSubclassOf<ULevelSnapshotFilter> & Class)
```

[Разбор связанной реализации](symbols-0883.md#sym-882997)

Комментарий исходника

```
Creates a child and adds it to this filter.
If you intend to save your filter, add children using this function.
```

<a id="sym-883064"></a>

## UParentFilter::GetChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/BlueprintOnly/ParentFilter.h, строка 37 · prototype

```
TArray<ULevelSnapshotFilter * > UParentFilter::GetChildren() const
```

[Разбор связанной реализации](symbols-0883.md#sym-882998)

Комментарий исходника

```
Gets the children in this filter
```

<a id="sym-883065"></a>

## UParentFilter::ForEachChild

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/BlueprintOnly/ParentFilter.h, строка 47 · prototype

```
void UParentFilter::ForEachChild(TFunction<EShouldBreak (ULevelSnapshotFilter * Child)> Callback) const
```

[Разбор связанной реализации](symbols-0883.md#sym-882999)

<a id="sym-883066"></a>

## UConstantFilter::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/ConstantFilter.h, строка 17 · function

```
EFilterResult::Type UConstantFilter::IsActorValid(const FIsActorValidParams & Params) const
```

AST · строки 17–17

```
17 Возвращает IsActorValidResult
```

<a id="sym-883067"></a>

## UConstantFilter::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/ConstantFilter.h, строка 18 · function

```
EFilterResult::Type UConstantFilter::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

AST · строки 18–18

```
18 Возвращает IsPropertyValidResult
```

<a id="sym-883068"></a>

## UConstantFilter::IsDeletedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/ConstantFilter.h, строка 19 · function

```
EFilterResult::Type UConstantFilter::IsDeletedActorValid(const FIsDeletedActorValidParams & Params) const
```

AST · строки 19–19

```
19 Возвращает IsDeletedActorValidResult
```

<a id="sym-883069"></a>

## UConstantFilter::IsAddedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/ConstantFilter.h, строка 20 · function

```
EFilterResult::Type UConstantFilter::IsAddedActorValid(const FIsAddedActorValidParams & Params) const
```

AST · строки 20–20

```
20 Возвращает IsAddedActorValidResult
```

<a id="sym-883070"></a>

## ULambdaFilter::Create

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/LambdaFilter.h, строка 26 · function

```
ULambdaFilter * ULambdaFilter::Create(FIsActorValid IsActorValid,FIsPropertyValid IsPropertyValid,FIsDeletedActorValid IsDeletedActorValid,FIsAddedActorValid IsAddedActorValid,UObject * Outer=GetTransientPackage (),FName Name=FName (),EObjectFlags ObjectFlags=RF_NoFlags)
```

AST · строки 26–34

```
28 Объявляет — ULambdaFilter* Result = NewObject<ULambdaFilter>(Outer, Name, ObjectFlags);
29 Записывает в Result->IsActorValidCallback значение MoveTemp(IsActorValid)
30 Записывает в Result->IsPropertyValidCallback значение MoveTemp(IsPropertyValid)
31 Записывает в Result->IsDeletedActorValidCallback значение MoveTemp(IsDeletedActorValid)
32 Записывает в Result->IsAddedActorValidCallback значение MoveTemp(IsAddedActorValid)
33 Возвращает Result
```

<a id="sym-883071"></a>

## ULambdaFilter::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/LambdaFilter.h, строка 37 · function

```
EFilterResult::Type ULambdaFilter::IsActorValid(const FIsActorValidParams & Params) const
```

AST · строки 37–37

```
37 Возвращает IsActorValidCallback ? IsActorValidCallback(Params) : Super::IsActorValid(Params)
```

<a id="sym-883072"></a>

## ULambdaFilter::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/LambdaFilter.h, строка 38 · function

```
EFilterResult::Type ULambdaFilter::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

AST · строки 38–38

```
38 Возвращает IsPropertyValidCallback ? IsPropertyValidCallback(Params) : Super::IsPropertyValid(Params)
```

<a id="sym-883073"></a>

## ULambdaFilter::IsDeletedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/LambdaFilter.h, строка 39 · function

```
EFilterResult::Type ULambdaFilter::IsDeletedActorValid(const FIsDeletedActorValidParams & Params) const
```

AST · строки 39–39

```
39 Возвращает IsDeletedActorValidCallback ? IsDeletedActorValidCallback(Params) : Super::IsDeletedActorValid(Params)
```

<a id="sym-883074"></a>

## ULambdaFilter::IsAddedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/LambdaFilter.h, строка 40 · function

```
EFilterResult::Type ULambdaFilter::IsAddedActorValid(const FIsAddedActorValidParams & Params) const
```

AST · строки 40–40

```
40 Возвращает IsAddedActorValidCallback ? IsAddedActorValidCallback(Params) : Super::IsAddedActorValid(Params)
```

<a id="sym-883075"></a>

## UPropertyHasNameFilter::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/PropertyHasNameFilter.h, строка 36 · prototype

```
EFilterResult::Type UPropertyHasNameFilter::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

[Разбор связанной реализации](symbols-0883.md#sym-883000)

Комментарий исходника

```
~ Begin ULevelSnapshotFilter Interface
```

<a id="sym-883076"></a>

## UPropertyHasNameFilter::DoesAnyOwningPropertyMatch

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/PropertyHasNameFilter.h, строка 41 · prototype

```
bool UPropertyHasNameFilter::DoesAnyOwningPropertyMatch(const FIsPropertyValidParams & Params) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883001)

<a id="sym-883077"></a>

## UPropertyHasNameFilter::GetPropertyMatchResult

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/PropertyHasNameFilter.h, строка 42 · prototype

```
EFilterResult::Type UPropertyHasNameFilter::GetPropertyMatchResult(const FString & PropertyNName) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883002)

<a id="sym-883078"></a>

## UPropertySelectorFilter::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/PropertySelector/PropertySelectorFilter.h, строка 17 · prototype

```
EFilterResult::Type UPropertySelectorFilter::IsActorValid(const FIsActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883010)

Комментарий исходника

```
~ Begin ULevelSnapshotFilter Interface
```

<a id="sym-883079"></a>

## UPropertySelectorFilter::IsDeletedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/PropertySelector/PropertySelectorFilter.h, строка 18 · prototype

```
EFilterResult::Type UPropertySelectorFilter::IsDeletedActorValid(const FIsDeletedActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883011)

<a id="sym-883080"></a>

## UPropertySelectorFilter::IsAddedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/PropertySelector/PropertySelectorFilter.h, строка 19 · prototype

```
EFilterResult::Type UPropertySelectorFilter::IsAddedActorValid(const FIsAddedActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883012)

<a id="sym-883081"></a>

## UTransformPropertyFilter::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/PropertySelector/TransformPropertyFilter.h, строка 22 · prototype

```
EFilterResult::Type UTransformPropertyFilter::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883013)

Комментарий исходника

```
~ Begin UTransformPropertyFilter Interface
```

<a id="sym-883082"></a>

## UPropertyTypeFilter::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/Builtin/PropertyTypeFilter.h, строка 67 · prototype

```
EFilterResult::Type UPropertyTypeFilter::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883014)

Комментарий исходника

```
~ Begin ULevelSnapshotFilter Interface
```

<a id="sym-883083"></a>

## UFilterBlueprintFunctionLibrary::CreateFilterByClass

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/FilterBlueprintFunctionLibrary.h, строка 18 · prototype

```
ULevelSnapshotFilter * UFilterBlueprintFunctionLibrary::CreateFilterByClass(const TSubclassOf<ULevelSnapshotFilter> & Class,FName Name=NAME_None,UObject * Outer=nullptr)
```

[Разбор связанной реализации](symbols-0884.md#sym-883015)

<a id="sym-883084"></a>

## FIsActorValidParams::FIsActorValidParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilterParams.h, строка 25 · prototype

```
FIsActorValidParams::FIsActorValidParams()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-883085"></a>

## FIsActorValidParams::FIsActorValidParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilterParams.h, строка 26 · function

```
FIsActorValidParams::FIsActorValidParams(AActor * InSnapshotActor,AActor * InLevelActor)
```

AST · строки 26–29

```
27 Инициализирует — : SnapshotActor(InSnapshotActor) , LevelActor(InLevelActor)
29 Пустое тело функции.
```

<a id="sym-883086"></a>

## FIsPropertyValidParams::FIsPropertyValidParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilterParams.h, строка 69 · prototype

```
FIsPropertyValidParams::FIsPropertyValidParams()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-883087"></a>

## FIsPropertyValidParams::FIsPropertyValidParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilterParams.h, строка 70 · function

```
FIsPropertyValidParams::FIsPropertyValidParams(AActor * InSnapshotActor,AActor * InLevelActor,const FPropertyContainerHandle & InSnapshotPropertyContainer,const FPropertyContainerHandle & InLevelPropertyContainers,const TFieldPath<FProperty> & InProperty,const TArray<FString> & InPropertyPath)
```

AST · строки 70–77

```
71 Инициализирует — : SnapshotActor(InSnapshotActor) , LevelActor(InLevelActor) , SnapshotPropertyContainer(InSnapshotPropertyContainer) , LevelPropertyContainers(InLevelPropertyContainers) , Property(InProperty) , PropertyPath(InPropertyPath)
77 Пустое тело функции.
```

<a id="sym-883088"></a>

## FIsDeletedActorValidParams::FIsDeletedActorValidParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilterParams.h, строка 98 · prototype

```
FIsDeletedActorValidParams::FIsDeletedActorValidParams()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-883089"></a>

## FIsDeletedActorValidParams::FIsDeletedActorValidParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilterParams.h, строка 99 · function

```
FIsDeletedActorValidParams::FIsDeletedActorValidParams(FSoftObjectPath SavedActorPath,TFunction<AActor * (const FSoftObjectPath &)> HelperForDeserialization,TFunction<UClass * (const FSoftObjectPath &)> ClassGetter)
```

AST · строки 99–107

```
104 Инициализирует — : SavedActorPath(SavedActorPath) , HelperForDeserialization(HelperForDeserialization) , ClassGetter(ClassGetter)
107 Пустое тело функции.
```

<a id="sym-883090"></a>

## FIsAddedActorValidParams::FIsAddedActorValidParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilterParams.h, строка 119 · prototype

```
FIsAddedActorValidParams::FIsAddedActorValidParams()
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-883091"></a>

## FIsAddedActorValidParams::FIsAddedActorValidParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilterParams.h, строка 120 · function

```
FIsAddedActorValidParams::FIsAddedActorValidParams(AActor * NewActor)
```

AST · строки 120–122

```
121 Инициализирует — : NewActor(NewActor)
122 Пустое тело функции.
```

<a id="sym-883092"></a>

## FIsDeletedComponentValidParams::FIsDeletedComponentValidParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilterParams.h, строка 138 · prototype

```
FIsDeletedComponentValidParams::FIsDeletedComponentValidParams()
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-883093"></a>

## FIsDeletedComponentValidParams::FIsDeletedComponentValidParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilterParams.h, строка 139 · function

```
FIsDeletedComponentValidParams::FIsDeletedComponentValidParams(UActorComponent * DeletedComponent,AActor * EditorActor)
```

AST · строки 139–142

```
140 Инициализирует — : DeletedComponent(DeletedComponent) , EditorActor(EditorActor)
142 Пустое тело функции.
```

<a id="sym-883094"></a>

## FIsAddedComponentValidParams::FIsAddedComponentValidParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilterParams.h, строка 154 · prototype

```
FIsAddedComponentValidParams::FIsAddedComponentValidParams()
```

Явное объявление · строки 154–154

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-883095"></a>

## FIsAddedComponentValidParams::FIsAddedComponentValidParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilterParams.h, строка 155 · function

```
FIsAddedComponentValidParams::FIsAddedComponentValidParams(UActorComponent * AddedComponent)
```

AST · строки 155–157

```
156 Инициализирует — : AddedComponent(AddedComponent)
157 Пустое тело функции.
```

<a id="sym-883096"></a>

## EFilterResult::ShouldInclude

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilters.h, строка 33 · function

```
bool EFilterResult::ShouldInclude(EFilterResult::Type Type)
```

Результат определяет оператор == для левого операнда Type и правого операнда Include.

AST · строки 33–36

```
35 Возвращает Type == Include
```

<a id="sym-883097"></a>

## EFilterResult::CanInclude

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilters.h, строка 38 · function

```
bool EFilterResult::CanInclude(EFilterResult::Type Type)
```

AST · строки 38–41

```
40 Возвращает Type == Include || Type == DoNotCare
```

<a id="sym-883098"></a>

## EFilterResult::CanNegate

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilters.h, строка 43 · function

```
bool EFilterResult::CanNegate(EFilterResult::Type Type)
```

Результат определяет оператор != для левого операнда Type и правого операнда DoNotCare.

AST · строки 43–46

```
45 Возвращает Type != DoNotCare
```

<a id="sym-883099"></a>

## EFilterResult::Negate

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilters.h, строка 48 · function

```
EFilterResult::Type EFilterResult::Negate(EFilterResult::Type Type)
```

AST · строки 48–55

```
50 Если (CanNegate(Type))
52   Возвращает Type == Include ? Exclude : Include
54 Возвращает Type
```

<a id="sym-883100"></a>

## ULevelSnapshotFilter::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilters.h, строка 69 · prototype

```
EFilterResult::Type ULevelSnapshotFilter::IsActorValid(const FIsActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883016)

Комментарий исходника

```
@return Whether this actor should be considered when applying a snapshot to the world.
```

<a id="sym-883101"></a>

## ULevelSnapshotFilter::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilters.h, строка 72 · prototype

```
EFilterResult::Type ULevelSnapshotFilter::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883017)

Комментарий исходника

```
@return Whether the property in LevelActor should be overriden with the value in SnapshotActor.
```

<a id="sym-883102"></a>

## ULevelSnapshotFilter::IsDeletedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilters.h, строка 78 · prototype

```
EFilterResult::Type ULevelSnapshotFilter::IsDeletedActorValid(const FIsDeletedActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883018)

Комментарий исходника

```
This is called when an actor was removed from the world since the snapshot had been taken.
@return Whether to track the removed actor
```

<a id="sym-883103"></a>

## ULevelSnapshotFilter::IsAddedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilters.h, строка 84 · prototype

```
EFilterResult::Type ULevelSnapshotFilter::IsAddedActorValid(const FIsAddedActorValidParams & Params) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883019)

Комментарий исходника

```
This is called when an actor was added to the world since the snapshot had been taken. 
@return Whether to track the added actor
```

<a id="sym-883104"></a>

## ULevelSnapshotFilter::IsDeletedComponentValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilters.h, строка 90 · prototype

```
EFilterResult::Type ULevelSnapshotFilter::IsDeletedComponentValid(const FIsDeletedComponentValidParams & Params) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883020)

Комментарий исходника

```
This is called when a component was removed from an actor since the snapshot had been taken. 
@return Whether to track the removed component
```

<a id="sym-883105"></a>

## ULevelSnapshotFilter::IsAddedComponentValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilters.h, строка 96 · prototype

```
EFilterResult::Type ULevelSnapshotFilter::IsAddedComponentValid(const FIsAddedComponentValidParams & Params) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883021)

Комментарий исходника

```
This is called when a component was added to the world since the snapshot had been taken. 
@return Whether to track the added component
```

<a id="sym-883106"></a>

## ULevelSnapshotBlueprintFilter::IsActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilters.h, строка 113 · prototype

```
EFilterResult::Type ULevelSnapshotBlueprintFilter::IsActorValid(const FIsActorValidParams & Params) const
```

Явное объявление · строки 113–113

```
113 Событие ULevelSnapshotBlueprintFilter::IsActorValid допускает переопределение в Blueprint. Нативная точка реализации — IsActorValid_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0884.md#sym-883022)

<a id="sym-883107"></a>

## ULevelSnapshotBlueprintFilter::IsPropertyValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilters.h, строка 119 · prototype

```
EFilterResult::Type ULevelSnapshotBlueprintFilter::IsPropertyValid(const FIsPropertyValidParams & Params) const
```

Явное объявление · строки 119–119

```
119 Событие ULevelSnapshotBlueprintFilter::IsPropertyValid допускает переопределение в Blueprint. Нативная точка реализации — IsPropertyValid_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0884.md#sym-883023)

<a id="sym-883108"></a>

## ULevelSnapshotBlueprintFilter::IsDeletedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilters.h, строка 126 · prototype

```
EFilterResult::Type ULevelSnapshotBlueprintFilter::IsDeletedActorValid(const FIsDeletedActorValidParams & Params) const
```

Явное объявление · строки 126–126

```
126 Событие ULevelSnapshotBlueprintFilter::IsDeletedActorValid допускает переопределение в Blueprint. Нативная точка реализации — IsDeletedActorValid_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0884.md#sym-883024)

<a id="sym-883109"></a>

## ULevelSnapshotBlueprintFilter::IsAddedActorValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilters.h, строка 133 · prototype

```
EFilterResult::Type ULevelSnapshotBlueprintFilter::IsAddedActorValid(const FIsAddedActorValidParams & Params) const
```

Явное объявление · строки 133–133

```
133 Событие ULevelSnapshotBlueprintFilter::IsAddedActorValid допускает переопределение в Blueprint. Нативная точка реализации — IsAddedActorValid_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0884.md#sym-883025)

<a id="sym-883110"></a>

## ULevelSnapshotBlueprintFilter::IsDeletedComponentValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilters.h, строка 140 · prototype

```
EFilterResult::Type ULevelSnapshotBlueprintFilter::IsDeletedComponentValid(const FIsDeletedComponentValidParams & Params) const
```

Явное объявление · строки 140–140

```
140 Событие ULevelSnapshotBlueprintFilter::IsDeletedComponentValid допускает переопределение в Blueprint. Нативная точка реализации — IsDeletedComponentValid_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0884.md#sym-883026)

<a id="sym-883111"></a>

## ULevelSnapshotBlueprintFilter::IsAddedComponentValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFilters.h, строка 147 · prototype

```
EFilterResult::Type ULevelSnapshotBlueprintFilter::IsAddedComponentValid(const FIsAddedComponentValidParams & Params) const
```

Явное объявление · строки 147–147

```
147 Событие ULevelSnapshotBlueprintFilter::IsAddedComponentValid допускает переопределение в Blueprint. Нативная точка реализации — IsAddedComponentValid_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0884.md#sym-883027)

<a id="sym-883112"></a>

## FLevelSnapshotFiltersModule::StartupModule

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFiltersModule.h, строка 13 · prototype

```
void FLevelSnapshotFiltersModule::StartupModule()
```

[Разбор связанной реализации](symbols-0884.md#sym-883028)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-883113"></a>

## FLevelSnapshotFiltersModule::ShutdownModule

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/LevelSnapshotFiltersModule.h, строка 14 · prototype

```
void FLevelSnapshotFiltersModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0884.md#sym-883029)

<a id="sym-883114"></a>

## UPropertyBlueprintFunctionLibrary::GetPropertyOriginPath

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/PropertyBlueprintFunctionLibrary.h, строка 18 · prototype

```
FString UPropertyBlueprintFunctionLibrary::GetPropertyOriginPath(const TFieldPath<FProperty> & Property)
```

[Разбор связанной реализации](symbols-0884.md#sym-883030)

Комментарий исходника

```
Returns a path containing information which class declare the property.
```

<a id="sym-883115"></a>

## UPropertyBlueprintFunctionLibrary::GetPropertyName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/PropertyBlueprintFunctionLibrary.h, строка 22 · prototype

```
FString UPropertyBlueprintFunctionLibrary::GetPropertyName(const TFieldPath<FProperty> & Property)
```

[Разбор связанной реализации](symbols-0884.md#sym-883031)

Комментарий исходника

```
Gets only the property name of a property.
```

<a id="sym-883116"></a>

## UPropertyBlueprintFunctionLibrary::LoadSnapshotActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/PropertyBlueprintFunctionLibrary.h, строка 26 · prototype

```
AActor * UPropertyBlueprintFunctionLibrary::LoadSnapshotActor(const FIsDeletedActorValidParams & Params)
```

[Разбор связанной реализации](symbols-0884.md#sym-883032)

Комментарий исходника

```
Loads the actor identified by Params. You can use this for advanced filter queries.
```

<a id="sym-883117"></a>

## UPropertyBlueprintFunctionLibrary::GetActorClassFromDeletedParams

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/PropertyBlueprintFunctionLibrary.h, строка 30 · prototype

```
UClass * UPropertyBlueprintFunctionLibrary::GetActorClassFromDeletedParams(const FIsDeletedActorValidParams & Params)
```

[Разбор связанной реализации](symbols-0884.md#sym-883033)

Комментарий исходника

```
Finds the actor class from the given FIsDeletedActorValidParams. Use this for advanced filter queries
```

<a id="sym-883118"></a>

## FPropertyContainerHandle::FPropertyContainerHandle

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/PropertyContainerHandle.h, строка 18 · prototype

```
FPropertyContainerHandle::FPropertyContainerHandle()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-883119"></a>

## FPropertyContainerHandle::FPropertyContainerHandle

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/Public/PropertyContainerHandle.h, строка 19 · function

```
FPropertyContainerHandle::FPropertyContainerHandle(void * InPropertyContainerPtr)
```

AST · строки 19–21

```
20 Инициализирует — : PropertyContainerPtr(InPropertyContainerPtr)
21 Пустое тело функции.
```

<a id="sym-883120"></a>

## UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::ApplyToExistingEditorWorldObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ApplySnapshotToEditorArchive.cpp, строка 16 · function

```
void UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::ApplyToExistingEditorWorldObject(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,FSnapshotDataCache & Cache,UObject * InOriginalObject,UObject * InDeserializedVersion,const FPropertySelectionMap & InSelectionMapForResolvingSubobjects,TOptional<FClassDataIndex> ClassIndex)
```

Границы Ctags · строки 16–52

```
25 Объявляет — const FPropertySelection* Selection = InSelectionMapForResolvingSubobjects.GetObjectSelection(InOriginalObject).GetPropertySelection();
26 Если (!Selection || Selection->IsEmpty())
28   Завершает вызов без значения
31 Вызывает UE_LOGF(LogLevelSnapshots, Verbose, "Applying to existing object %ls (class %ls)", *InOriginalObject->GetPathName(), *InOriginalObject->GetClass()->GetPathName())
32 Объявляет — const FApplySnapshotPropertiesScope NotifySnapshotListeners({ InOriginalObject, InSelectionMapForResolvingSubobjects, Selection, true });
33 Ветка препроцессора — #if WITH_EDITOR
34   Вызывает InOriginalObject->Modify()
35   Вызывает InOriginalObject->PreEditChange(nullptr)
39 Если (ClassIndex)
41   Объявляет — const FSubobjectArchetypeFallbackInfo ClassFallbackInfo{ InOriginalObject->GetOuter(), InOriginalObject->GetFName(), InOriginalObject->GetFlags() };
42   Вызывает SerializeSelectedClassDefaultsIntoSubobject(InOriginalObject, InSharedData, *ClassIndex, Cache, ClassFallbackInfo, *Selection)
46 Объявляет — FApplySnapshotToEditorArchive ApplySavedData(InObjectData, InSharedData, InOriginalObject, InSelectionMapForResolvingSubobjects, Selection, Cache);
47 Вызывает InOriginalObject->Serialize(ApplySavedData)
49 Ветка препроцессора — #if WITH_EDITOR
50   Вызывает InOriginalObject->PostEditChange()
```

<a id="sym-883121"></a>

## UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::ApplyToEditorWorldObjectRecreatedWithArchetype

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ApplySnapshotToEditorArchive.cpp, строка 54 · function

```
void UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::ApplyToEditorWorldObjectRecreatedWithArchetype(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,FSnapshotDataCache & Cache,UObject * InOriginalObject,const FPropertySelectionMap & InSelectionMapForResolvingSubobjects)
```

Границы Ctags · строки 54–67

```
61 Вызывает UE_LOGF(LogLevelSnapshots, Verbose, "Applying to recreated object %ls (class %ls)", *InOriginalObject->GetPathName(), *InOriginalObject->GetClass()->GetPathName())
62 Объявляет — const FApplySnapshotPropertiesScope NotifySnapshotListeners({ InOriginalObject, InSelectionMapForResolvingSubobjects, {}, true });
65 Объявляет — FApplySnapshotToEditorArchive ApplySavedData(InObjectData, InSharedData, InOriginalObject, InSelectionMapForResolvingSubobjects, {}, Cache);
66 Вызывает InOriginalObject->Serialize(ApplySavedData)
```

<a id="sym-883122"></a>

## UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::ApplyToEditorWorldObjectRecreatedWithoutArchetype

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ApplySnapshotToEditorArchive.cpp, строка 69 · function

```
void UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::ApplyToEditorWorldObjectRecreatedWithoutArchetype(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,FSnapshotDataCache & Cache,UObject * InOriginalObject,const FPropertySelectionMap & InSelectionMapForResolvingSubobjects,FClassDataIndex ClassIndex)
```

Границы Ctags · строки 69–84

```
78 Объявляет — const FSubobjectArchetypeFallbackInfo ClassFallbackInfo{ InOriginalObject->GetOuter(), InOriginalObject->GetFName(), InOriginalObject->GetFlags() };
79 Вызывает SerializeClassDefaultsIntoSubobject(InOriginalObject, InSharedData, ClassIndex, Cache, ClassFallbackInfo)
82 Объявляет — FApplySnapshotToEditorArchive ApplySavedData(InObjectData, InSharedData, InOriginalObject, InSelectionMapForResolvingSubobjects, {}, Cache);
83 Вызывает InOriginalObject->Serialize(ApplySavedData)
```

<a id="sym-883123"></a>

## UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::ShouldSkipProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ApplySnapshotToEditorArchive.cpp, строка 86 · function

```
bool UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::ShouldSkipProperty(const FProperty * InProperty) const
```

Границы Ctags · строки 86–98

```
88 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(ShouldSkipProperty)
90 Объявляет — bool bShouldSkipProperty = Super::ShouldSkipProperty(InProperty);
91 Если (!bShouldSkipProperty && !ShouldSerializeAllProperties())
93   Объявляет — const bool bIsAllowed = SelectionSet.GetValue()->ShouldSerializeProperty(GetSerializedPropertyChain(), InProperty);
94   Записывает в bShouldSkipProperty значение !bIsAllowed
97 Возвращает bShouldSkipProperty
```

<a id="sym-883124"></a>

## UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::ResolveObjectDependency

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ApplySnapshotToEditorArchive.cpp, строка 100 · function

```
UObject * UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::ResolveObjectDependency(int32 ObjectIndex,UObject * CurrentValue) const
```

Границы Ctags · строки 100–107

```
102 Объявляет — FString LocalizationNamespace;
103 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
104   Записывает в LocalizationNamespace значение GetLocalizationNamespace()
106 Возвращает ResolveObjectDependencyForEditorWorld(GetSharedData(), Cache, ObjectIndex, LocalizationNamespace, SelectionMapForResolvingSubobjects)
```

<a id="sym-883125"></a>

## UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::FApplySnapshotToEditorArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ApplySnapshotToEditorArchive.cpp, строка 109 · function

```
UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::FApplySnapshotToEditorArchive(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,UObject * InOriginalObject,const FPropertySelectionMap & InSelectionMapForResolvingSubobjects,TOptional<const FPropertySelection * > InSelectionSet,FSnapshotDataCache & Cache)
```

Границы Ctags · строки 109–124

```
121 Ветка препроцессора — #if UE_BUILD_DEBUG
122   Вызывает UE_LOGF(LogLevelSnapshots, VeryVerbose, "FApplySnapshotToEditorArchive: %ls (%ls)", *InOriginalObject->GetPathName(), *InOriginalObject->GetClass()->GetPathName())
```

<a id="sym-883126"></a>

## UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::ShouldSerializeAllProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ApplySnapshotToEditorArchive.cpp, строка 126 · function

```
bool UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::ShouldSerializeAllProperties() const
```

Границы Ctags · строки 126–129

```
128 Возвращает !SelectionSet.IsSet()
```

<a id="sym-883127"></a>

## UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::ApplyToExistingEditorWorldObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ApplySnapshotToEditorArchive.h, строка 24 · prototype

```
void UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::ApplyToExistingEditorWorldObject(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,FSnapshotDataCache & Cache,UObject * InOriginalObject,UObject * InDeserializedVersion,const FPropertySelectionMap & InSelectionMapForResolvingSubobjects,TOptional<FClassDataIndex> ClassIndex={} )
```

[Разбор связанной реализации](symbols-0884.md#sym-883120)

Комментарий исходника

```
Serializes selected snapshot data into an object that existed in the world.
The property selection map contains a set of properties that are supposed to be serialized.
```

<a id="sym-883128"></a>

## UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::ApplyToEditorWorldObjectRecreatedWithArchetype

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ApplySnapshotToEditorArchive.h, строка 38 · prototype

```
void UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::ApplyToEditorWorldObjectRecreatedWithArchetype(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,FSnapshotDataCache & Cache,UObject * InOriginalObject,const FPropertySelectionMap & InSelectionMapForResolvingSubobjects)
```

[Разбор связанной реализации](symbols-0884.md#sym-883121)

Комментарий исходника

```
Serializes all snapshot data into an object that was recreated and was templated using the snapshot saved archetype / CDO.
Because the object was recreated from an archetype, we can skip applying CDO's data into the object.
```

<a id="sym-883129"></a>

## UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::ApplyToEditorWorldObjectRecreatedWithoutArchetype

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ApplySnapshotToEditorArchive.h, строка 50 · prototype

```
void UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::ApplyToEditorWorldObjectRecreatedWithoutArchetype(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,FSnapshotDataCache & Cache,UObject * InOriginalObject,const FPropertySelectionMap & InSelectionMapForResolvingSubobjects,FClassDataIndex ClassIndex)
```

[Разбор связанной реализации](symbols-0884.md#sym-883122)

Комментарий исходника

```
Serializes all snapshot data into an object that was recreated and was templated using the snapshot saved archetype / CDO.
Because the object was not recreated from any archetype, we must also apply the saved CDO's data to the object.
```

<a id="sym-883130"></a>

## UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::ShouldSkipProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ApplySnapshotToEditorArchive.h, строка 60 · prototype

```
bool UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::ShouldSkipProperty(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883123)

Комментарий исходника

```
~ Begin FTakeSnapshotArchiveV2 Interface
```

<a id="sym-883131"></a>

## UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::ResolveObjectDependency

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ApplySnapshotToEditorArchive.h, строка 66 · prototype

```
UObject * UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::ResolveObjectDependency(int32 ObjectIndex,UObject * CurrentValue) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883124)

Комментарий исходника

```
~ Begin FSnapshotArchive Interface
```

<a id="sym-883132"></a>

## UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::FApplySnapshotToEditorArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ApplySnapshotToEditorArchive.h, строка 71 · prototype

```
UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::FApplySnapshotToEditorArchive(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,UObject * InOriginalObject,const FPropertySelectionMap & InSelectionMapForResolvingSubobjects,TOptional<const FPropertySelection * > InSelectionSet,FSnapshotDataCache & Cache)
```

[Разбор связанной реализации](symbols-0884.md#sym-883125)

<a id="sym-883133"></a>

## UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::ShouldSerializeAllProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ApplySnapshotToEditorArchive.h, строка 80 · prototype

```
bool UE::LevelSnapshots::Private::FApplySnapshotToEditorArchive::ShouldSerializeAllProperties() const
```

[Разбор связанной реализации](symbols-0884.md#sym-883126)

<a id="sym-883134"></a>

## UE::LevelSnapshots::Private::FApplyClassDefaulDataArchive::SerializeClassDefaultObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/ApplyClassDefaulDataArchive.cpp, строка 12 · function

```
void UE::LevelSnapshots::Private::FApplyClassDefaulDataArchive::SerializeClassDefaultObject(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,UObject * InCDO)
```

Границы Ctags · строки 12–18

```
14 Вызывает check(!FLevelSnapshotsModule::GetInternalModuleInstance().ShouldSkipClassDefaultSerialization(InCDO->GetClass()))
16 Объявляет — FApplyClassDefaulDataArchive Archive(InObjectData, InSharedData, InCDO, ESerialisationMode::RestoringCDO);
17 Вызывает InCDO->Serialize(Archive)
```

<a id="sym-883135"></a>

## UE::LevelSnapshots::Private::FApplyClassDefaulDataArchive::RestoreChangedClassDefaults

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/ApplyClassDefaulDataArchive.cpp, строка 20 · function

```
void UE::LevelSnapshots::Private::FApplyClassDefaulDataArchive::RestoreChangedClassDefaults(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,UObject * InObjectToRestore)
```

Границы Ctags · строки 20–24

```
22 Объявляет — FApplyClassDefaulDataArchive Archive(InObjectData, InSharedData, InObjectToRestore, ESerialisationMode::RestoringChangedDefaults);
23 Вызывает InObjectToRestore->Serialize(Archive)
```

<a id="sym-883136"></a>

## UE::LevelSnapshots::Private::FApplyClassDefaulDataArchive::RestoreSelectedChangedClassDefaults

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/ApplyClassDefaulDataArchive.cpp, строка 26 · function

```
void UE::LevelSnapshots::Private::FApplyClassDefaulDataArchive::RestoreSelectedChangedClassDefaults(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,UObject * InObjectToRestore,const FPropertySelection & PropertiesToRestore)
```

Границы Ctags · строки 26–30

```
28 Объявляет — FApplyClassDefaulDataArchive Archive(InObjectData, InSharedData, InObjectToRestore, ESerialisationMode::RestoringChangedDefaults, &PropertiesToRestore);
29 Вызывает InObjectToRestore->Serialize(Archive)
```

<a id="sym-883137"></a>

## UE::LevelSnapshots::Private::FApplyClassDefaulDataArchive::ShouldSkipProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/ApplyClassDefaulDataArchive.cpp, строка 32 · function

```
bool UE::LevelSnapshots::Private::FApplyClassDefaulDataArchive::ShouldSkipProperty(const FProperty * InProperty) const
```

Границы Ctags · строки 32–43

```
34 Объявляет — bool bShouldSkipProperty = Super::ShouldSkipProperty(InProperty);
35 Объявляет — const bool bShouldSerializeAllProperties = !SelectionSet.IsSet();
36 Если (!bShouldSkipProperty && !bShouldSerializeAllProperties)
38   Объявляет — const bool bIsAllowed = SelectionSet.GetValue()->ShouldSerializeProperty(GetSerializedPropertyChain(), InProperty);
39   Записывает в bShouldSkipProperty значение !bIsAllowed
42 Возвращает bShouldSkipProperty
```

<a id="sym-883138"></a>

## UE::LevelSnapshots::Private::FApplyClassDefaulDataArchive::FApplyClassDefaulDataArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/ApplyClassDefaulDataArchive.cpp, строка 45 · function

```
UE::LevelSnapshots::Private::FApplyClassDefaulDataArchive::FApplyClassDefaulDataArchive(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,UObject * InObjectToRestore,ESerialisationMode InSerialisationMode,TOptional<const FPropertySelection * > InSelectionSet)
```

Границы Ctags · строки 45–60

```
55 Записывает в ArSerializingDefaults значение InSerialisationMode == ESerialisationMode::RestoringCDO
57 Ветка препроцессора — #if UE_BUILD_DEBUG
58   Вызывает UE_LOGF(LogLevelSnapshots, VeryVerbose, "FApplyClassDefaulDataArchive: %ls (%ls)", *InObjectToRestore->GetPathName(), *InObjectToRestore->GetClass()->GetPathName())
```

<a id="sym-883139"></a>

## UE::LevelSnapshots::Private::FApplyClassDefaulDataArchive::ResolveObjectDependency

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/ApplyClassDefaulDataArchive.cpp, строка 62 · function

```
UObject * UE::LevelSnapshots::Private::FApplyClassDefaulDataArchive::ResolveObjectDependency(int32 ObjectIndex,UObject * CurrentValue) const
```

Границы Ctags · строки 62–65

```
64 Возвращает ResolveObjectDependencyForClassDefaultObject(GetSharedData(), ObjectIndex, CurrentValue)
```

<a id="sym-883140"></a>

## UE::LevelSnapshots::Private::FApplyClassDefaulDataArchive::SerializeClassDefaultObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/ApplyClassDefaulDataArchive.h, строка 23 · prototype

```
void UE::LevelSnapshots::Private::FApplyClassDefaulDataArchive::SerializeClassDefaultObject(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,UObject * InCDO)
```

[Разбор связанной реализации](symbols-0884.md#sym-883134)

Комментарий исходника

```
Archive will be used for reconstructing a CDO
```

<a id="sym-883141"></a>

## UE::LevelSnapshots::Private::FApplyClassDefaulDataArchive::RestoreChangedClassDefaults

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/ApplyClassDefaulDataArchive.h, строка 25 · prototype

```
void UE::LevelSnapshots::Private::FApplyClassDefaulDataArchive::RestoreChangedClassDefaults(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,UObject * ObjectToRestore)
```

[Разбор связанной реализации](symbols-0884.md#sym-883135)

Комментарий исходника

```
Archive will be used to to apply any non-object properties before the object receives its saved snapshot values. This is to handle when a CDO has changed its default values since a snapshot was taken.
```

<a id="sym-883142"></a>

## UE::LevelSnapshots::Private::FApplyClassDefaulDataArchive::RestoreSelectedChangedClassDefaults

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/ApplyClassDefaulDataArchive.h, строка 26 · prototype

```
void UE::LevelSnapshots::Private::FApplyClassDefaulDataArchive::RestoreSelectedChangedClassDefaults(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,UObject * InObjectToRestore,const FPropertySelection & PropertiesToRestore)
```

[Разбор связанной реализации](symbols-0884.md#sym-883136)

<a id="sym-883143"></a>

## UE::LevelSnapshots::Private::FApplyClassDefaulDataArchive::ShouldSkipProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/ApplyClassDefaulDataArchive.h, строка 29 · prototype

```
bool UE::LevelSnapshots::Private::FApplyClassDefaulDataArchive::ShouldSkipProperty(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883137)

Комментарий исходника

```
~ Begin FArchive Interface
```

<a id="sym-883144"></a>

## UE::LevelSnapshots::Private::FApplyClassDefaulDataArchive::FApplyClassDefaulDataArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/ApplyClassDefaulDataArchive.h, строка 43 · prototype

```
UE::LevelSnapshots::Private::FApplyClassDefaulDataArchive::FApplyClassDefaulDataArchive(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,UObject * InObjectToRestore,ESerialisationMode InSerialisationMode,TOptional<const FPropertySelection * > InSelectionSet={})
```

[Разбор связанной реализации](symbols-0884.md#sym-883138)

<a id="sym-883145"></a>

## UE::LevelSnapshots::Private::FApplyClassDefaulDataArchive::ResolveObjectDependency

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/ApplyClassDefaulDataArchive.h, строка 46 · prototype

```
UObject * UE::LevelSnapshots::Private::FApplyClassDefaulDataArchive::ResolveObjectDependency(int32 ObjectIndex,UObject * CurrentValue) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883139)

Комментарий исходника

```
~ Begin FSnapshotArchive Interface
```

<a id="sym-883146"></a>

## UE::LevelSnapshots::Private::FBaseClassDefaultArchive::FBaseClassDefaultArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/BaseClassDefaultArchive.cpp, строка 7 · function

```
UE::LevelSnapshots::Private::FBaseClassDefaultArchive::FBaseClassDefaultArchive(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,bool bIsLoading,UObject * InObjectToRestore)
```

Границы Ctags · строки 7–18

```
12 Записывает в ExcludedPropertyFlags значение CPF_BlueprintAssignable | CPF_Deprecated // Do not save any instanced references when serialising CDOs | CPF_ContainsInstancedReference | CPF_InstancedReference | CPF_PersistentInstance
17 Записывает в ArSerializingDefaults значение true
```

<a id="sym-883147"></a>

## UE::LevelSnapshots::Private::FBaseClassDefaultArchive::FBaseClassDefaultArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/BaseClassDefaultArchive.h, строка 20 · prototype

```
UE::LevelSnapshots::Private::FBaseClassDefaultArchive::FBaseClassDefaultArchive(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,bool bIsLoading,UObject * InObjectToRestore)
```

[Разбор связанной реализации](symbols-0884.md#sym-883146)

<a id="sym-883148"></a>

## UE::LevelSnapshots::Private::FBaseClassDefaultArchive::FixUpReference

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/BaseClassDefaultArchive.h, строка 23 · function

```
void UE::LevelSnapshots::Private::FBaseClassDefaultArchive::FixUpReference(UObject * & Value) const
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-883149"></a>

## UE::LevelSnapshots::Private::FCollectSubobjectPropertyArchive::FCollectSubobjectPropertyArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/TakeClassDefaultObjectSnapshotArchive.cpp, строка 19 · function

```
UE::LevelSnapshots::Private::FCollectSubobjectPropertyArchive::FCollectSubobjectPropertyArchive(const UObject * SerializedObject)
```

AST · строки 19–25

```
20 Инициализирует — : SerializedObject(SerializedObject)
22 Вызывает Super::SetIsSaving(true)
23 Вызывает Super::SetIsPersistent(true)
```

<a id="sym-883150"></a>

## UE::LevelSnapshots::Private::FCollectSubobjectPropertyArchive::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/TakeClassDefaultObjectSnapshotArchive.cpp, строка 27 · function

```
FArchive & UE::LevelSnapshots::Private::FCollectSubobjectPropertyArchive::operator <<(UObject * & Object)
```

Границы Ctags · строки 27–34

```
29 Если (IsSkippedObject(Object) && GetSerializedProperty())
31   Вызывает PropertiesContainingSubobjects.Add(GetSerializedProperty())
33 Возвращает *this
```

<a id="sym-883151"></a>

## UE::LevelSnapshots::Private::FCollectSubobjectPropertyArchive::IsSkippedObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/TakeClassDefaultObjectSnapshotArchive.cpp, строка 36 · function

```
bool UE::LevelSnapshots::Private::FCollectSubobjectPropertyArchive::IsSkippedObject(const UObject * Object)
```

AST · строки 36–50

```
38 Если (Object)
40   Объявляет — const bool bIsClassDefault = Object->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject);
41   Объявляет — const bool bIsPointingToDefaultSubobject = Object->HasAnyFlags(RF_DefaultSubObject);
42   Объявляет — const bool bIsPointingToSelf = Object == SerializedObject;
43   Объявляет — const bool bIsPointingToSubobject = Object->IsIn(SerializedObject);
44   Объявляет — const bool bShouldSkip = bIsClassDefault || bIsPointingToDefaultSubobject || bIsPointingToSelf || bIsPointingToSubobject;
47   Возвращает bShouldSkip
49 Возвращает false
```

<a id="sym-883152"></a>

## UE::LevelSnapshots::Private::FTakeClassDefaultObjectSnapshotArchive::SaveClassDefaultObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/TakeClassDefaultObjectSnapshotArchive.cpp, строка 54 · function

```
void UE::LevelSnapshots::Private::FTakeClassDefaultObjectSnapshotArchive::SaveClassDefaultObject(FClassSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,UObject * SerializedObject)
```

Границы Ctags · строки 54–65

```
57 Объявляет — FCollectSubobjectPropertyArchive CollectSubobjectProperties(SerializedObject);
58 Вызывает SerializedObject->Serialize(CollectSubobjectProperties)
60 Объявляет — FTakeClassDefaultObjectSnapshotArchive SaveClass(InObjectData, InSharedData, SerializedObject, MoveTemp(CollectSubobjectProperties.PropertiesContainingSubobjects));
61 Вызывает SerializedObject->Serialize(SaveClass)
62 Записывает в InObjectData.ObjectFlags значение SerializedObject->GetFlags()
63 Записывает в InObjectData.ClassPath значение SerializedObject->GetClass()
64 Записывает в InObjectData.ClassFlags значение SerializedObject->GetClass()->GetFlags()
```

<a id="sym-883153"></a>

## UE::LevelSnapshots::Private::FTakeClassDefaultObjectSnapshotArchive::ShouldSkipProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/TakeClassDefaultObjectSnapshotArchive.cpp, строка 67 · function

```
bool UE::LevelSnapshots::Private::FTakeClassDefaultObjectSnapshotArchive::ShouldSkipProperty(const FProperty * InProperty) const
```

Границы Ctags · строки 67–72

```
69 Объявляет — const bool bIsSkippedProperty = SkippedProperties.Contains(InProperty);
70 Вызывает UE_CLOGF(bIsSkippedProperty, LogLevelSnapshots, Verbose, "Skipping property %ls of object %ls because it references a subobject.", *InProperty->GetName(), *GetSerializedObject()->GetPathName())
71 Возвращает bIsSkippedProperty || Super::ShouldSkipProperty(InProperty)
```

<a id="sym-883154"></a>

## UE::LevelSnapshots::Private::FTakeClassDefaultObjectSnapshotArchive::FTakeClassDefaultObjectSnapshotArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/TakeClassDefaultObjectSnapshotArchive.cpp, строка 74 · function

```
UE::LevelSnapshots::Private::FTakeClassDefaultObjectSnapshotArchive::FTakeClassDefaultObjectSnapshotArchive(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,UObject * InSerializedObject,TSet<const FProperty * > PropertiesToSkip)
```

Границы Ctags · строки 74–86

```
83 Ветка препроцессора — #if UE_BUILD_DEBUG
84   Вызывает UE_LOGF(LogLevelSnapshots, VeryVerbose, "FTakeClassDefaultObjectSnapshotArchive: %ls (%ls)", *InSerializedObject->GetPathName(), *InSerializedObject->GetClass()->GetPathName())
```

<a id="sym-883155"></a>

## UE::LevelSnapshots::Private::FTakeClassDefaultObjectSnapshotArchive::SaveClassDefaultObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/TakeClassDefaultObjectSnapshotArchive.h, строка 21 · prototype

```
void UE::LevelSnapshots::Private::FTakeClassDefaultObjectSnapshotArchive::SaveClassDefaultObject(FClassSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,UObject * SerializedObject)
```

[Разбор связанной реализации](symbols-0884.md#sym-883152)

<a id="sym-883156"></a>

## UE::LevelSnapshots::Private::FTakeClassDefaultObjectSnapshotArchive::ShouldSkipProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/TakeClassDefaultObjectSnapshotArchive.h, строка 24 · prototype

```
bool UE::LevelSnapshots::Private::FTakeClassDefaultObjectSnapshotArchive::ShouldSkipProperty(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883153)

Комментарий исходника

```
~ Begin FArchive Interface
```

<a id="sym-883157"></a>

## UE::LevelSnapshots::Private::FTakeClassDefaultObjectSnapshotArchive::ResolveObjectDependency

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/TakeClassDefaultObjectSnapshotArchive.h, строка 30 · function

```
UObject * UE::LevelSnapshots::Private::FTakeClassDefaultObjectSnapshotArchive::ResolveObjectDependency(int32 ObjectIndex,UObject * CurrentValue) const
```

AST · строки 30–30

```
30 Вызывает checkNoEntry()
30 Возвращает nullptr
```

<a id="sym-883158"></a>

## UE::LevelSnapshots::Private::FTakeClassDefaultObjectSnapshotArchive::OnAddObjectDependency

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/TakeClassDefaultObjectSnapshotArchive.h, строка 31 · function

```
void UE::LevelSnapshots::Private::FTakeClassDefaultObjectSnapshotArchive::OnAddObjectDependency(int32 ObjectIndex,UObject * Object) const
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-883159"></a>

## UE::LevelSnapshots::Private::FTakeClassDefaultObjectSnapshotArchive::FTakeClassDefaultObjectSnapshotArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/ClassDefaults/TakeClassDefaultObjectSnapshotArchive.h, строка 36 · prototype

```
UE::LevelSnapshots::Private::FTakeClassDefaultObjectSnapshotArchive::FTakeClassDefaultObjectSnapshotArchive(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,UObject * InSerializedObject,TSet<const FProperty * > PropertiesToSkip)
```

[Разбор связанной реализации](symbols-0884.md#sym-883154)

<a id="sym-883160"></a>

## UE::LevelSnapshots::CustomSerialization::FBaseCustomObjectProxyArchive::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/CustomSerialization/BaseCustomObjectProxyArchive.cpp, строка 10 · function

```
FArchive & UE::LevelSnapshots::CustomSerialization::FBaseCustomObjectProxyArchive::operator <<(FWeakObjectPtr & Obj)
```

Возвращает результат FArchiveUObject::SerializeWeakObjectPtr с аргументами *this, Obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 10–13

```
12 Возвращает FArchiveUObject::SerializeWeakObjectPtr(*this, Obj)
```

<a id="sym-883161"></a>

## UE::LevelSnapshots::CustomSerialization::FBaseCustomObjectProxyArchive::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/CustomSerialization/BaseCustomObjectProxyArchive.cpp, строка 15 · function

```
FArchive & UE::LevelSnapshots::CustomSerialization::FBaseCustomObjectProxyArchive::operator <<(FSoftObjectPtr & Value)
```

Границы Ctags · строки 15–23

```
17 Если (IsLoading())
19   Вызывает Value.ResetWeakPtr()
21 Операция — *this << Value.GetUniqueID()
22 Возвращает *this
```

<a id="sym-883162"></a>

## UE::LevelSnapshots::CustomSerialization::FBaseCustomObjectProxyArchive::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/CustomSerialization/BaseCustomObjectProxyArchive.cpp, строка 25 · function

```
FArchive & UE::LevelSnapshots::CustomSerialization::FBaseCustomObjectProxyArchive::operator <<(FObjectPtr & Obj)
```

Возвращает результат FArchiveUObject::SerializeObjectPtr с аргументами *this, Obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 25–28

```
27 Возвращает FArchiveUObject::SerializeObjectPtr(*this, Obj)
```

<a id="sym-883163"></a>

## UE::LevelSnapshots::CustomSerialization::FBaseCustomObjectProxyArchive::FBaseCustomObjectProxyArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/CustomSerialization/BaseCustomObjectProxyArchive.h, строка 15 · function

```
UE::LevelSnapshots::CustomSerialization::FBaseCustomObjectProxyArchive::FBaseCustomObjectProxyArchive(FArchive & InInnerArchive)
```

AST · строки 15–17

```
16 Инициализирует — : FNameAsStringProxyArchive(InInnerArchive)
17 Пустое тело функции.
```

<a id="sym-883164"></a>

## UE::LevelSnapshots::CustomSerialization::FBaseCustomObjectProxyArchive::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/CustomSerialization/BaseCustomObjectProxyArchive.h, строка 19 · prototype

```
FArchive & UE::LevelSnapshots::CustomSerialization::FBaseCustomObjectProxyArchive::operator <<(UObject * & Obj)
```

Явное объявление · строки 19–19

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-883165"></a>

## UE::LevelSnapshots::CustomSerialization::FBaseCustomObjectProxyArchive::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/CustomSerialization/BaseCustomObjectProxyArchive.h, строка 20 · prototype

```
FArchive & UE::LevelSnapshots::CustomSerialization::FBaseCustomObjectProxyArchive::operator <<(FSoftObjectPath & Value)
```

Явное объявление · строки 20–20

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-883166"></a>

## UE::LevelSnapshots::CustomSerialization::FBaseCustomObjectProxyArchive::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/CustomSerialization/BaseCustomObjectProxyArchive.h, строка 22 · prototype

```
FArchive & UE::LevelSnapshots::CustomSerialization::FBaseCustomObjectProxyArchive::operator <<(FWeakObjectPtr & Obj)
```

[Разбор связанной реализации](symbols-0884.md#sym-883160)

<a id="sym-883167"></a>

## UE::LevelSnapshots::CustomSerialization::FBaseCustomObjectProxyArchive::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/CustomSerialization/BaseCustomObjectProxyArchive.h, строка 23 · prototype

```
FArchive & UE::LevelSnapshots::CustomSerialization::FBaseCustomObjectProxyArchive::operator <<(FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0884.md#sym-883161)

<a id="sym-883168"></a>

## UE::LevelSnapshots::CustomSerialization::FBaseCustomObjectProxyArchive::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/CustomSerialization/BaseCustomObjectProxyArchive.h, строка 24 · prototype

```
FArchive & UE::LevelSnapshots::CustomSerialization::FBaseCustomObjectProxyArchive::operator <<(FObjectPtr & Obj)
```

[Разбор связанной реализации](symbols-0884.md#sym-883162)

<a id="sym-883169"></a>

## UE::LevelSnapshots::CustomSerialization::FLoadCustomObjectProxyArchive::FLoadCustomObjectProxyArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/CustomSerialization/LoadCustomObjectProxyArchive.cpp, строка 9 · function

```
UE::LevelSnapshots::CustomSerialization::FLoadCustomObjectProxyArchive::FLoadCustomObjectProxyArchive(FArchive & InInnerArchive,const TArray<FSoftObjectPath> & TargetArray)
```

AST · строки 9–14

```
10 Инициализирует — : FBaseCustomObjectProxyArchive(InInnerArchive) , TargetArray(TargetArray)
13 Вызывает check(InInnerArchive.IsLoading())
```

<a id="sym-883170"></a>

## UE::LevelSnapshots::CustomSerialization::FLoadCustomObjectProxyArchive::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/CustomSerialization/LoadCustomObjectProxyArchive.cpp, строка 16 · function

```
FArchive & UE::LevelSnapshots::CustomSerialization::FLoadCustomObjectProxyArchive::operator <<(UObject * & Obj)
```

Границы Ctags · строки 16–22

```
18 Объявляет — FSoftObjectPath Path;
19 Операция — *this << Path
20 Записывает в Obj значение Path.TryLoad()
21 Возвращает *this
```

<a id="sym-883171"></a>

## UE::LevelSnapshots::CustomSerialization::FLoadCustomObjectProxyArchive::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/CustomSerialization/LoadCustomObjectProxyArchive.cpp, строка 24 · function

```
FArchive & UE::LevelSnapshots::CustomSerialization::FLoadCustomObjectProxyArchive::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 24–30

```
26 Объявляет — int32 ReferenceIndex;
27 Операция — *this << ReferenceIndex
28 Записывает в Value значение TargetArray[ReferenceIndex]
29 Возвращает *this
```

<a id="sym-883172"></a>

## UE::LevelSnapshots::CustomSerialization::FLoadCustomObjectProxyArchive::FLoadCustomObjectProxyArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/CustomSerialization/LoadCustomObjectProxyArchive.h, строка 15 · prototype

```
UE::LevelSnapshots::CustomSerialization::FLoadCustomObjectProxyArchive::FLoadCustomObjectProxyArchive(FArchive & InInnerArchive,const TArray<FSoftObjectPath> & TargetArray)
```

[Разбор связанной реализации](symbols-0884.md#sym-883169)

<a id="sym-883173"></a>

## UE::LevelSnapshots::CustomSerialization::FLoadCustomObjectProxyArchive::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/CustomSerialization/LoadCustomObjectProxyArchive.h, строка 17 · prototype

```
FArchive & UE::LevelSnapshots::CustomSerialization::FLoadCustomObjectProxyArchive::operator <<(UObject * & Obj)
```

[Разбор связанной реализации](symbols-0884.md#sym-883170)

<a id="sym-883174"></a>

## UE::LevelSnapshots::CustomSerialization::FLoadCustomObjectProxyArchive::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/CustomSerialization/LoadCustomObjectProxyArchive.h, строка 18 · prototype

```
FArchive & UE::LevelSnapshots::CustomSerialization::FLoadCustomObjectProxyArchive::operator <<(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-0884.md#sym-883171)

<a id="sym-883175"></a>

## UE::LevelSnapshots::CustomSerialization::FSaveCustomObjectProxyArchive::FSaveCustomObjectProxyArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/CustomSerialization/SaveCustomObjectProxyArchive.cpp, строка 9 · function

```
UE::LevelSnapshots::CustomSerialization::FSaveCustomObjectProxyArchive::FSaveCustomObjectProxyArchive(FArchive & InInnerArchive,TArray<FSoftObjectPath> & TargetArray)
```

AST · строки 9–14

```
10 Инициализирует — : FBaseCustomObjectProxyArchive(InInnerArchive) , TargetArray(TargetArray)
13 Вызывает check(InInnerArchive.IsSaving())
```

<a id="sym-883176"></a>

## UE::LevelSnapshots::CustomSerialization::FSaveCustomObjectProxyArchive::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/CustomSerialization/SaveCustomObjectProxyArchive.cpp, строка 16 · function

```
FArchive & UE::LevelSnapshots::CustomSerialization::FSaveCustomObjectProxyArchive::operator <<(UObject * & Obj)
```

Границы Ctags · строки 16–22

```
19 Объявляет — FSoftObjectPath Path = Obj;
20 Операция — *this << Path
21 Возвращает *this
```

<a id="sym-883177"></a>

## UE::LevelSnapshots::CustomSerialization::FSaveCustomObjectProxyArchive::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/CustomSerialization/SaveCustomObjectProxyArchive.cpp, строка 24 · function

```
FArchive & UE::LevelSnapshots::CustomSerialization::FSaveCustomObjectProxyArchive::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 24–29

```
26 Объявляет — int32 Index = TargetArray.AddUnique(Value);
27 Операция — *this << Index
28 Возвращает *this
```

<a id="sym-883178"></a>

## UE::LevelSnapshots::CustomSerialization::FSaveCustomObjectProxyArchive::FSaveCustomObjectProxyArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/CustomSerialization/SaveCustomObjectProxyArchive.h, строка 15 · prototype

```
UE::LevelSnapshots::CustomSerialization::FSaveCustomObjectProxyArchive::FSaveCustomObjectProxyArchive(FArchive & InInnerArchive,TArray<FSoftObjectPath> & TargetArray)
```

[Разбор связанной реализации](symbols-0884.md#sym-883175)

<a id="sym-883179"></a>

## UE::LevelSnapshots::CustomSerialization::FSaveCustomObjectProxyArchive::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/CustomSerialization/SaveCustomObjectProxyArchive.h, строка 17 · prototype

```
FArchive & UE::LevelSnapshots::CustomSerialization::FSaveCustomObjectProxyArchive::operator <<(UObject * & Obj)
```

[Разбор связанной реализации](symbols-0884.md#sym-883176)

<a id="sym-883180"></a>

## UE::LevelSnapshots::CustomSerialization::FSaveCustomObjectProxyArchive::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/CustomSerialization/SaveCustomObjectProxyArchive.h, строка 18 · prototype

```
FArchive & UE::LevelSnapshots::CustomSerialization::FSaveCustomObjectProxyArchive::operator <<(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-0884.md#sym-883177)

<a id="sym-883181"></a>

## UE::LevelSnapshots::Private::FLoadSnapshotObjectArchive::ApplyToSnapshotWorldObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/LoadSnapshotObjectArchive.cpp, строка 14 · function

```
void UE::LevelSnapshots::Private::FLoadSnapshotObjectArchive::ApplyToSnapshotWorldObject(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,FSnapshotDataCache & Cache,UObject * InObjectToRestore,FProcessObjectDependency ProcessObjectDependency,UPackage * InLocalisationSnapshotPackage)
```

Границы Ctags с фрагментами · строки 14–34

```
22 Вызывает ApplyToSnapshotWorldObject( InObjectData, InSharedData, Cache, InObjectToRestore, ProcessObjectDependency, #if USE_STABLE_LOCALIZATION_KEYS TextNamespaceUtil::EnsurePackageNamespace(InLocalisationSnapshotPackage) #else FString() #endif )
```

<a id="sym-883182"></a>

## UE::LevelSnapshots::Private::FLoadSnapshotObjectArchive::ApplyToSnapshotWorldObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/LoadSnapshotObjectArchive.cpp, строка 36 · function

```
void UE::LevelSnapshots::Private::FLoadSnapshotObjectArchive::ApplyToSnapshotWorldObject(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,FSnapshotDataCache & Cache,UObject * InObjectToRestore,FProcessObjectDependency ProcessObjectDependency,const FString & InLocalisationNamespace)
```

Границы Ctags · строки 36–53

```
44 Вызывает UE_LOGF(LogLevelSnapshots, Verbose, "Loading snapshot object %ls (class %ls)", *InObjectToRestore->GetPathName(), *InObjectToRestore->GetClass()->GetPathName())
46 Объявляет — FLoadSnapshotObjectArchive Archive(InObjectData, InSharedData, InObjectToRestore, ProcessObjectDependency, Cache);
47 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
48   Вызывает Archive.SetLocalizationNamespace(InLocalisationNamespace)
51 Вызывает InObjectToRestore->Serialize(Archive)
52 Вызывает FLevelSnapshotsModule::GetInternalModuleInstance().OnPostLoadSnapshotObject({ InObjectToRestore, InSharedData })
```

<a id="sym-883183"></a>

## UE::LevelSnapshots::Private::FLoadSnapshotObjectArchive::ResolveObjectDependency

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/LoadSnapshotObjectArchive.cpp, строка 55 · function

```
UObject * UE::LevelSnapshots::Private::FLoadSnapshotObjectArchive::ResolveObjectDependency(int32 ObjectIndex,UObject * CurrentValue) const
```

Границы Ctags · строки 55–64

```
57 Объявляет — FString LocalizationNamespace;
58 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
59   Записывает в LocalizationNamespace значение GetLocalizationNamespace()
62 Вызывает ProcessObjectDependency(ObjectIndex)
63 Возвращает ResolveObjectDependencyForSnapshotWorld(GetSharedData(), Cache, ObjectIndex, ProcessObjectDependency, LocalizationNamespace)
```

<a id="sym-883184"></a>

## UE::LevelSnapshots::Private::FLoadSnapshotObjectArchive::FLoadSnapshotObjectArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/LoadSnapshotObjectArchive.cpp, строка 66 · function

```
UE::LevelSnapshots::Private::FLoadSnapshotObjectArchive::FLoadSnapshotObjectArchive(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,UObject * InSerializedObject,FProcessObjectDependency ProcessObjectDependency,FSnapshotDataCache & Cache)
```

Границы Ctags · строки 66–74

```
71 Ветка препроцессора — #if UE_BUILD_DEBUG
72   Вызывает UE_LOGF(LogLevelSnapshots, VeryVerbose, "FLoadSnapshotObjectArchive: %ls (%ls)", *InSerializedObject->GetPathName(), *InSerializedObject->GetClass()->GetPathName())
```

<a id="sym-883185"></a>

## UE::LevelSnapshots::Private::FLoadSnapshotObjectArchive::ApplyToSnapshotWorldObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/LoadSnapshotObjectArchive.h, строка 18 · prototype

```
void UE::LevelSnapshots::Private::FLoadSnapshotObjectArchive::ApplyToSnapshotWorldObject(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,FSnapshotDataCache & Cache,UObject * InObjectToRestore,FProcessObjectDependency ProcessObjectDependency,UPackage * InLocalisationSnapshotPackage)
```

[Разбор связанной реализации](symbols-0884.md#sym-883181)

<a id="sym-883186"></a>

## UE::LevelSnapshots::Private::FLoadSnapshotObjectArchive::ApplyToSnapshotWorldObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/LoadSnapshotObjectArchive.h, строка 19 · prototype

```
void UE::LevelSnapshots::Private::FLoadSnapshotObjectArchive::ApplyToSnapshotWorldObject(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,FSnapshotDataCache & Cache,UObject * InObjectToRestore,FProcessObjectDependency ProcessObjectDependency,const FString & InLocalisationNamespace)
```

[Разбор связанной реализации](symbols-0884.md#sym-883182)

<a id="sym-883187"></a>

## UE::LevelSnapshots::Private::FLoadSnapshotObjectArchive::ResolveObjectDependency

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/LoadSnapshotObjectArchive.h, строка 24 · prototype

```
UObject * UE::LevelSnapshots::Private::FLoadSnapshotObjectArchive::ResolveObjectDependency(int32 ObjectIndex,UObject * CurrentValue) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883183)

Комментарий исходника

```
~ Begin FSnapshotArchive Interface
```

<a id="sym-883188"></a>

## UE::LevelSnapshots::Private::FLoadSnapshotObjectArchive::FLoadSnapshotObjectArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/LoadSnapshotObjectArchive.h, строка 29 · prototype

```
UE::LevelSnapshots::Private::FLoadSnapshotObjectArchive::FLoadSnapshotObjectArchive(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,UObject * InSerializedObject,FProcessObjectDependency ProcessObjectDependency,FSnapshotDataCache & Cache)
```

[Разбор связанной реализации](symbols-0884.md#sym-883184)

<a id="sym-883189"></a>

## UE::LevelSnapshots::Private::FSnapshotArchive::GetArchiveName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/SnapshotArchive.cpp, строка 19 · function

```
FString UE::LevelSnapshots::Private::FSnapshotArchive::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "UE::LevelSnapshots::Private::FSnapshotArchive". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 19–22

```
21 Возвращает TEXT("UE::LevelSnapshots::Private::FSnapshotArchive")
```

<a id="sym-883190"></a>

## UE::LevelSnapshots::Private::FSnapshotArchive::TotalSize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/SnapshotArchive.cpp, строка 24 · function

```
int64 UE::LevelSnapshots::Private::FSnapshotArchive::TotalSize()
```

Возвращает результат ObjectData.SerializedData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 24–27

```
26 Возвращает ObjectData.SerializedData.Num()
```

<a id="sym-883191"></a>

## UE::LevelSnapshots::Private::FSnapshotArchive::Tell

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/SnapshotArchive.cpp, строка 29 · function

```
int64 UE::LevelSnapshots::Private::FSnapshotArchive::Tell()
```

Границы Ctags · строки 29–32

```
31 Возвращает DataIndex
```

<a id="sym-883192"></a>

## UE::LevelSnapshots::Private::FSnapshotArchive::Seek

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/SnapshotArchive.cpp, строка 34 · function

```
void UE::LevelSnapshots::Private::FSnapshotArchive::Seek(int64 InPos)
```

Границы Ctags · строки 34–38

```
36 Вызывает checkSlow(InPos <= TotalSize())
37 Записывает в DataIndex значение InPos
```

<a id="sym-883193"></a>

## UE::LevelSnapshots::Private::FSnapshotArchive::ShouldSkipProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/SnapshotArchive.cpp, строка 40 · function

```
bool UE::LevelSnapshots::Private::FSnapshotArchive::ShouldSkipProperty(const FProperty * InProperty) const
```

Границы Ctags · строки 40–71

```
43 Ветка препроцессора — #if UE_BUILD_DEBUG
44   Объявляет — FString PropertyToDebug = ConsoleVariables::CVarBreakOnSerializedPropertyName.GetValueOnAnyThread();
45   Если (!PropertyToDebug.IsEmpty() && InProperty->GetName().Equals(PropertyToDebug, ESearchCase::IgnoreCase))
47     Вызывает UE_DEBUG_BREAK()
50   Объявляет — const FString PropertyChain = [this, InProperty]() { if (GetSerializedPropertyChain()) { FString Result; for (int32 i = 0; i < GetSerializedPropertyChain()->GetNumProperties(); ++i) { Result += GetSerializedPropertyChain()->GetPropertyFromRoot(i)->GetAuthoredName(); Result += TEXT("."); } Result += InProperty->GetAuthoredName(); return Result; } return InProperty->GetAuthoredName(); }();
66   Вызывает UE_LOGF(LogLevelSnapshots, VeryVerbose, "ShouldSkipProperty(%ls %ls)", *PropertyChain, InProperty->IsNative() ? TEXT("C++") : TEXT("BP"))
69 Объявляет — const bool bIsPropertyUnsupported = InProperty->HasAnyPropertyFlags(ExcludedPropertyFlags);
70 Возвращает bIsPropertyUnsupported || !Restorability::IsPropertyDesirableForCapture(InProperty)
```

<a id="sym-883194"></a>

## UE::LevelSnapshots::Private::FSnapshotArchive::ShouldSkipProperty::__anon1aebdf450102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/SnapshotArchive.cpp, строка 51 · function

```
UE::LevelSnapshots::Private::FSnapshotArchive::ShouldSkipProperty::__anon1aebdf450102()
```

Лямбда AST · строки 51–65

```
50 Захват лямбды — [this, InProperty]
52 Если (GetSerializedPropertyChain())
54   Объявляет — FString Result;
55   Цикл — for (int32 i = 0; i < GetSerializedPropertyChain()->GetNumProperties(); ++i)
57     Обновляет Result операцией += с GetSerializedPropertyChain()->GetPropertyFromRoot(i)->GetAuthoredName()
58     Обновляет Result операцией += с TEXT(".")
60   Обновляет Result операцией += с InProperty->GetAuthoredName()
61   Возвращает Result
64 Возвращает InProperty->GetAuthoredName()
```

<a id="sym-883195"></a>

## UE::LevelSnapshots::Private::FSnapshotArchive::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/SnapshotArchive.cpp, строка 73 · function

```
FArchive & UE::LevelSnapshots::Private::FSnapshotArchive::operator <<(FName & Value)
```

Границы Ctags · строки 73–104

```
75 Если (IsLoading())
77   Объявляет — int32 NameIndex;
78   Операция — *this << NameIndex
80   Если (!ensureAlwaysMsgf(SharedData.SerializedNames.IsValidIndex(NameIndex), TEXT("Data appears to be corrupted")))
82     Вызывает SetError()
83     Возвращает *this
86   Записывает в Value значение SharedData.SerializedNames[NameIndex]
88 Иначе
90   Объявляет — int32 NameIndex;
91   Если (const int32* ExistingIndex = SharedData.NameToIndex.Find(Value))
93     Записывает в NameIndex значение *ExistingIndex
95   Иначе
97     Записывает в NameIndex значение SharedData.SerializedNames.Add(Value)
98     Вызывает SharedData.NameToIndex.Add(Value, NameIndex)
100   Операция — *this << NameIndex
103 Возвращает *this
```

<a id="sym-883196"></a>

## UE::LevelSnapshots::Private::FSnapshotArchive::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/SnapshotArchive.cpp, строка 106 · function

```
FArchive & UE::LevelSnapshots::Private::FSnapshotArchive::operator <<(UObject * & Value)
```

Границы Ctags · строки 106–137

```
108 Если (IsLoading())
110   Объявляет — int32 ReferencedIndex;
111   Операция — *this << ReferencedIndex
113   Если (!ensureAlwaysMsgf(SharedData.SerializedObjectReferences.IsValidIndex(ReferencedIndex), TEXT("Data appears to be corrupted")))
115     Вызывает SetError()
116     Возвращает *this
119   Объявляет — const FSoftObjectPath& ObjectPath = SharedData.SerializedObjectReferences[ReferencedIndex];
120   Если (ObjectPath.IsNull())
122     Записывает в Value значение nullptr
123     Возвращает *this
126   Записывает в Value значение ResolveObjectDependency(ReferencedIndex, Value)
127   Вызывает FixUpReference(Value)
129 Иначе
131   Объявляет — int32 ReferenceIndex = AddObjectDependency(SharedData, Value);
132   Вызывает OnAddObjectDependency(ReferenceIndex, Value)
133   Операция — *this << ReferenceIndex
136 Возвращает *this
```

<a id="sym-883197"></a>

## UE::LevelSnapshots::Private::FSnapshotArchive::Serialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/SnapshotArchive.cpp, строка 139 · function

```
void UE::LevelSnapshots::Private::FSnapshotArchive::Serialize(void * Data,int64 Length)
```

Границы Ctags · строки 139–168

```
141 Если (Length <= 0)
143   Завершает вызов без значения
146 Если (IsLoading())
148   Если (!ensure(DataIndex + Length <= TotalSize()))
150     Вызывает SetError()
151     Завершает вызов без значения
154   Вызывает FMemory::Memcpy(Data, &ObjectData.SerializedData[DataIndex], Length)
155   Обновляет DataIndex операцией += с Length
157 Иначе
159   Объявляет — const int64 RequiredEndIndex = DataIndex + Length;
160   Объявляет — const int32 ToAlloc = RequiredEndIndex - TotalSize();
161   Если (ToAlloc > 0)
163     Вызывает ObjectData.SerializedData.AddUninitialized(ToAlloc)
165   Вызывает FMemory::Memcpy(&ObjectData.SerializedData[DataIndex], Data, Length)
166   Записывает в DataIndex значение RequiredEndIndex
```

<a id="sym-883198"></a>

## UE::LevelSnapshots::Private::FSnapshotArchive::FixUpReference

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/SnapshotArchive.cpp, строка 170 · function

```
void UE::LevelSnapshots::Private::FSnapshotArchive::FixUpReference(UObject * & Value) const
```

Границы Ctags · строки 170–185

```
172 Если (IsValid(Value))
174   Объявляет — const ULevel* ResolvedOwningLevel = Value->GetTypedOuter<ULevel>();
175   Объявляет — const ULevel* SerializedObjectOwningLevel = SerializedObject->GetTypedOuter<ULevel>();
176   Если (ResolvedOwningLevel && ResolvedOwningLevel != SerializedObjectOwningLevel)
181     Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Resolved world object %ls for %ls. Referencing objects from other world / levels is not permitted: Nulling reference.", *Value->GetPathName(), *SerializedObject->GetPathName())
182     Записывает в Value значение nullptr
```

<a id="sym-883199"></a>

## UE::LevelSnapshots::Private::FSnapshotArchive::FSnapshotArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/SnapshotArchive.cpp, строка 187 · function

```
UE::LevelSnapshots::Private::FSnapshotArchive::FSnapshotArchive(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,bool bIsLoading,UObject * InSerializedObject)
```

Границы Ctags · строки 187–218

```
194 Вызывает Super::SetWantBinaryPropertySerialization(false)
195 Вызывает Super::SetIsTransacting(false)
196 Вызывает Super::SetIsPersistent(true)
197 Записывает в ArNoDelta значение true
199 Если (bIsLoading)
202   Обновляет ExcludedPropertyFlags операцией &= с ~CPF_Deprecated
203   Вызывает FArchive::SetPortFlags(PPF_UseDeprecatedProperties)
205   Вызывает Super::SetIsLoading(true)
206   Вызывает Super::SetIsSaving(false)
208 Иначе
210   Вызывает Super::SetIsLoading(false)
211   Вызывает Super::SetIsSaving(true)
214 Если (bIsLoading)
216   Вызывает InSharedData.SnapshotVersionInfo.ApplyToArchive(*this)
```

<a id="sym-883200"></a>

## UE::LevelSnapshots::Private::FSnapshotArchive::GetArchiveName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/SnapshotArchive.h, строка 24 · prototype

```
FString UE::LevelSnapshots::Private::FSnapshotArchive::GetArchiveName() const
```

[Разбор связанной реализации](symbols-0884.md#sym-883189)

Комментарий исходника

```
~ Begin FArchive Interface
```

<a id="sym-883201"></a>

## UE::LevelSnapshots::Private::FSnapshotArchive::TotalSize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/SnapshotArchive.h, строка 25 · prototype

```
int64 UE::LevelSnapshots::Private::FSnapshotArchive::TotalSize()
```

[Разбор связанной реализации](symbols-0884.md#sym-883190)

<a id="sym-883202"></a>

## UE::LevelSnapshots::Private::FSnapshotArchive::Tell

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/SnapshotArchive.h, строка 26 · prototype

```
int64 UE::LevelSnapshots::Private::FSnapshotArchive::Tell()
```

[Разбор связанной реализации](symbols-0884.md#sym-883191)

<a id="sym-883203"></a>

## UE::LevelSnapshots::Private::FSnapshotArchive::Seek

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/SnapshotArchive.h, строка 27 · prototype

```
void UE::LevelSnapshots::Private::FSnapshotArchive::Seek(int64 InPos)
```

[Разбор связанной реализации](symbols-0884.md#sym-883192)

<a id="sym-883204"></a>

## UE::LevelSnapshots::Private::FSnapshotArchive::ShouldSkipProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/SnapshotArchive.h, строка 28 · prototype

```
bool UE::LevelSnapshots::Private::FSnapshotArchive::ShouldSkipProperty(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883193)

<a id="sym-883205"></a>

## UE::LevelSnapshots::Private::FSnapshotArchive::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/SnapshotArchive.h, строка 29 · prototype

```
FArchive & UE::LevelSnapshots::Private::FSnapshotArchive::operator <<(FName & Value)
```

[Разбор связанной реализации](symbols-0884.md#sym-883195)

<a id="sym-883206"></a>

## UE::LevelSnapshots::Private::FSnapshotArchive::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/SnapshotArchive.h, строка 30 · prototype

```
FArchive & UE::LevelSnapshots::Private::FSnapshotArchive::operator <<(UObject * & Value)
```

[Разбор связанной реализации](symbols-0884.md#sym-883196)

<a id="sym-883207"></a>

## UE::LevelSnapshots::Private::FSnapshotArchive::Serialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/SnapshotArchive.h, строка 31 · prototype

```
void UE::LevelSnapshots::Private::FSnapshotArchive::Serialize(void * Data,int64 Length)
```

[Разбор связанной реализации](symbols-0884.md#sym-883197)

<a id="sym-883208"></a>

## UE::LevelSnapshots::Private::FSnapshotArchive::ResolveObjectDependency

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/SnapshotArchive.h, строка 37 · prototype

```
UObject * UE::LevelSnapshots::Private::FSnapshotArchive::ResolveObjectDependency(int32 ObjectIndex,UObject * CurrentValue) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-883209"></a>

## UE::LevelSnapshots::Private::FSnapshotArchive::OnAddObjectDependency

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/SnapshotArchive.h, строка 39 · function

```
void UE::LevelSnapshots::Private::FSnapshotArchive::OnAddObjectDependency(int32 ObjectIndex,UObject * Object) const
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-883210"></a>

## UE::LevelSnapshots::Private::FSnapshotArchive::FixUpReference

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/SnapshotArchive.h, строка 41 · prototype

```
void UE::LevelSnapshots::Private::FSnapshotArchive::FixUpReference(UObject * & Value) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883198)

<a id="sym-883211"></a>

## UE::LevelSnapshots::Private::FSnapshotArchive::GetSharedData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/SnapshotArchive.h, строка 43 · function

```
FWorldSnapshotData & UE::LevelSnapshots::Private::FSnapshotArchive::GetSharedData() const
```

Границы Ctags · строки 43–43

```
43 Возвращает SharedData
```

<a id="sym-883212"></a>

## UE::LevelSnapshots::Private::FSnapshotArchive::GetSerializedObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/SnapshotArchive.h, строка 44 · function

```
UObject * UE::LevelSnapshots::Private::FSnapshotArchive::GetSerializedObject() const
```

AST · строки 44–44

```
44 Возвращает SerializedObject
```

<a id="sym-883213"></a>

## UE::LevelSnapshots::Private::FSnapshotArchive::FSnapshotArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/SnapshotArchive.h, строка 53 · prototype

```
UE::LevelSnapshots::Private::FSnapshotArchive::FSnapshotArchive(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,bool bIsLoading,UObject * InSerializedObject)
```

[Разбор связанной реализации](symbols-0884.md#sym-883199)

Комментарий исходника

```
@param InObjectData Holds the array we're loading from or saving to
@param InSharedData Used to store shared data, e.g. references
@param bIsLoading Whether to load or save
```

<a id="sym-883214"></a>

## UE::LevelSnapshots::Private::FTakeWorldObjectSnapshotArchive::TakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/TakeWorldObjectSnapshotArchive.cpp, строка 13 · function

```
void UE::LevelSnapshots::Private::FTakeWorldObjectSnapshotArchive::TakeSnapshot(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,UObject * InOriginalObject)
```

Границы Ctags · строки 13–25

```
15 Вызывает check(InOriginalObject)
17 Объявляет — FLevelSnapshotsModule& Module = FLevelSnapshotsModule::GetInternalModuleInstance();
18 Вызывает Module.OnPreTakeObjectSnapshot({ InOriginalObject })
20 Объявляет — FTakeWorldObjectSnapshotArchive Archive(InObjectData, InSharedData, InOriginalObject);
21 Вызывает InOriginalObject->Serialize(Archive)
22 Записывает в InObjectData.ObjectFlags значение InOriginalObject->GetFlags()
24 Вызывает Module.OnPostTakeObjectSnapshot({ InOriginalObject })
```

<a id="sym-883215"></a>

## UE::LevelSnapshots::Private::FTakeWorldObjectSnapshotArchive::FTakeWorldObjectSnapshotArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/TakeWorldObjectSnapshotArchive.cpp, строка 27 · function

```
UE::LevelSnapshots::Private::FTakeWorldObjectSnapshotArchive::FTakeWorldObjectSnapshotArchive(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,UObject * InOriginalObject)
```

Границы Ctags · строки 27–34

```
31 Ветка препроцессора — #if UE_BUILD_DEBUG
32   Вызывает UE_LOGF(LogLevelSnapshots, VeryVerbose, "FTakeWorldObjectSnapshotArchive: %ls (%ls)", *InOriginalObject->GetPathName(), *InOriginalObject->GetClass()->GetPathName())
```

<a id="sym-883216"></a>

## UE::LevelSnapshots::Private::FTakeWorldObjectSnapshotArchive::ShouldSkipProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/TakeWorldObjectSnapshotArchive.cpp, строка 36 · function

```
bool UE::LevelSnapshots::Private::FTakeWorldObjectSnapshotArchive::ShouldSkipProperty(const FProperty * InProperty) const
```

Границы Ctags · строки 36–76

```
38 Объявляет — const bool bSuperWantsToSkip = Super::ShouldSkipProperty(InProperty);
40 Если (!bSuperWantsToSkip)
46   Если (!bIsSerializingScriptProperties)
48     Возвращает false
51   Объявляет — const bool bIsRootProperty = [this]() { const FArchiveSerializedPropertyChain* PropertyChain = GetSerializedPropertyChain(); return PropertyChain == nullptr || PropertyChain->GetNumProperties() == 0; }();
56   Если (!bIsRootProperty)
61     Возвращает InProperty->HasAnyPropertyFlags(CPF_Deprecated | CPF_Transient)
64   Объявляет — UObject* OriginalContainer = GetSerializedObject();
65   Объявляет — UObject* ClassDefaultContainer = Archetype;
66   Цикл — for (int32 ArrayDim = 0; ArrayDim < InProperty->ArrayDim; ++ArrayDim)
68     Если (!InProperty->Identical_InContainer(OriginalContainer, ClassDefaultContainer, ArrayDim))
70       Возвращает false
75 Возвращает true
```

<a id="sym-883217"></a>

## UE::LevelSnapshots::Private::FTakeWorldObjectSnapshotArchive::ShouldSkipProperty::__anon15b92f490102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/TakeWorldObjectSnapshotArchive.cpp, строка 52 · function

```
UE::LevelSnapshots::Private::FTakeWorldObjectSnapshotArchive::ShouldSkipProperty::__anon15b92f490102()
```

Лямбда AST · строки 52–55

```
51 Захват лямбды — [this]
53 Объявляет — const FArchiveSerializedPropertyChain* PropertyChain = GetSerializedPropertyChain();
54 Возвращает PropertyChain == nullptr || PropertyChain->GetNumProperties() == 0
```

<a id="sym-883218"></a>

## UE::LevelSnapshots::Private::FTakeWorldObjectSnapshotArchive::TakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/TakeWorldObjectSnapshotArchive.h, строка 20 · prototype

```
void UE::LevelSnapshots::Private::FTakeWorldObjectSnapshotArchive::TakeSnapshot(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,UObject * InOriginalObject)
```

[Разбор связанной реализации](symbols-0884.md#sym-883214)

<a id="sym-883219"></a>

## UE::LevelSnapshots::Private::FTakeWorldObjectSnapshotArchive::ShouldSkipProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/TakeWorldObjectSnapshotArchive.h, строка 23 · prototype

```
bool UE::LevelSnapshots::Private::FTakeWorldObjectSnapshotArchive::ShouldSkipProperty(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883216)

Комментарий исходника

```
~ Begin FSnapshotArchive Interface
```

<a id="sym-883220"></a>

## UE::LevelSnapshots::Private::FTakeWorldObjectSnapshotArchive::MarkScriptSerializationStart

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/TakeWorldObjectSnapshotArchive.h, строка 24 · function

```
void UE::LevelSnapshots::Private::FTakeWorldObjectSnapshotArchive::MarkScriptSerializationStart(const UObject * Obj)
```

Выполняет присваивание bIsSerializingScriptProperties из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–24

```
24 Записывает в bIsSerializingScriptProperties значение true
```

<a id="sym-883221"></a>

## UE::LevelSnapshots::Private::FTakeWorldObjectSnapshotArchive::MarkScriptSerializationEnd

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/TakeWorldObjectSnapshotArchive.h, строка 25 · function

```
void UE::LevelSnapshots::Private::FTakeWorldObjectSnapshotArchive::MarkScriptSerializationEnd(const UObject * Obj)
```

Выполняет присваивание bIsSerializingScriptProperties из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–25

```
25 Записывает в bIsSerializingScriptProperties значение false
```

<a id="sym-883222"></a>

## UE::LevelSnapshots::Private::FTakeWorldObjectSnapshotArchive::ResolveObjectDependency

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/TakeWorldObjectSnapshotArchive.h, строка 31 · function

```
UObject * UE::LevelSnapshots::Private::FTakeWorldObjectSnapshotArchive::ResolveObjectDependency(int32 ObjectIndex,UObject * CurrentValue) const
```

AST · строки 31–31

```
31 Вызывает checkNoEntry()
31 Возвращает nullptr
```

<a id="sym-883223"></a>

## UE::LevelSnapshots::Private::FTakeWorldObjectSnapshotArchive::FTakeWorldObjectSnapshotArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Archive/TakeWorldObjectSnapshotArchive.h, строка 36 · prototype

```
UE::LevelSnapshots::Private::FTakeWorldObjectSnapshotArchive::FTakeWorldObjectSnapshotArchive(FObjectSnapshotData & InObjectData,FWorldSnapshotData & InSharedData,UObject * InOriginalObject)
```

[Разбор связанной реализации](symbols-0884.md#sym-883215)

<a id="sym-883224"></a>

## UE::LevelSnapshots::Private::FExtractNamesAndObjectPathsToArraysArchive::FExtractNamesAndObjectPathsToArraysArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Compression/CompressionUtil.cpp, строка 26 · function

```
UE::LevelSnapshots::Private::FExtractNamesAndObjectPathsToArraysArchive::FExtractNamesAndObjectPathsToArraysArchive(FArchive & InInnerArchive)
```

AST · строки 26–30

```
27 Инициализирует — : FArchiveProxy(InInnerArchive)
29 Вызывает SetIsSaving(true)
```

<a id="sym-883225"></a>

## UE::LevelSnapshots::Private::FExtractNamesAndObjectPathsToArraysArchive::FExtractNamesAndObjectPathsToArraysArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Compression/CompressionUtil.cpp, строка 31 · function

```
UE::LevelSnapshots::Private::FExtractNamesAndObjectPathsToArraysArchive::FExtractNamesAndObjectPathsToArraysArchive(FArchive & InInnerArchive,TArray<FName> Names,TArray<FSoftObjectPath> Paths)
```

AST · строки 31–37

```
32 Инициализирует — : FArchiveProxy(InInnerArchive) , Names(MoveTemp(Names)) , Paths(MoveTemp(Paths))
36 Вызывает SetIsLoading(true)
```

<a id="sym-883226"></a>

## UE::LevelSnapshots::Private::FExtractNamesAndObjectPathsToArraysArchive::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Compression/CompressionUtil.cpp, строка 39 · function

```
FArchive & UE::LevelSnapshots::Private::FExtractNamesAndObjectPathsToArraysArchive::operator <<(FName & Value)
```

Границы Ctags · строки 39–53

```
41 Если (IsSaving())
43   Объявляет — int32 Index = Names.AddUnique(Value);
44   Операция — *this << Index
46 Иначе
48   Объявляет — int32 Index;
49   Операция — *this << Index
50   Записывает в Value значение Names[Index]
52 Возвращает *this
```

<a id="sym-883227"></a>

## UE::LevelSnapshots::Private::FExtractNamesAndObjectPathsToArraysArchive::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Compression/CompressionUtil.cpp, строка 55 · function

```
FArchive & UE::LevelSnapshots::Private::FExtractNamesAndObjectPathsToArraysArchive::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 55–69

```
57 Если (IsSaving())
59   Объявляет — int32 Index = Paths.AddUnique(Value);
60   Операция — *this << Index
62 Иначе
64   Объявляет — int32 Index;
65   Операция — *this << Index
66   Записывает в Value значение Paths[Index]
68 Возвращает *this
```

<a id="sym-883228"></a>

## UE::LevelSnapshots::Private::CompressData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Compression/CompressionUtil.cpp, строка 72 · prototype

```
FCompressedBuffer UE::LevelSnapshots::Private::CompressData(const FSharedBuffer & RawData,const ECompressedBufferCompressor Compressor,const ECompressedBufferCompressionLevel CompressionLevel)
```

[Разбор связанной реализации](symbols-0884.md#sym-883234)

<a id="sym-883229"></a>

## UE::LevelSnapshots::Private::SerializeUncompressableProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Compression/CompressionUtil.cpp, строка 73 · prototype

```
void UE::LevelSnapshots::Private::SerializeUncompressableProperties(FArchive & Archive,FWorldSnapshotData & Data)
```

[Разбор связанной реализации](symbols-0884.md#sym-883239)

<a id="sym-883230"></a>

## UE::LevelSnapshots::Private::SerializeCompressableProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Compression/CompressionUtil.cpp, строка 74 · prototype

```
void UE::LevelSnapshots::Private::SerializeCompressableProperties(FArchive & Archive,FWorldSnapshotData & Data)
```

[Разбор связанной реализации](symbols-0884.md#sym-883240)

<a id="sym-883231"></a>

## UE::LevelSnapshots::Private::CopyVersionInfo

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Compression/CompressionUtil.cpp, строка 75 · prototype

```
void UE::LevelSnapshots::Private::CopyVersionInfo(const FArchive & Source,FArchive & Target)
```

[Разбор связанной реализации](symbols-0884.md#sym-883241)

<a id="sym-883232"></a>

## UE::LevelSnapshots::Compress

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Compression/CompressionUtil.cpp, строка 78 · function

```
void UE::LevelSnapshots::Compress(FArchive & Ar,FWorldSnapshotData & Data)
```

AST · строки 78–103

```
80 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(SerializeAndCompress)
81 Вызывает check(Ar.IsSaving())
84 Вызывает Private::SerializeUncompressableProperties(Ar, Data)
86 Объявляет — FBufferArchive UncompressedDataArchive(Ar.IsPersistent());
87 Вызывает UncompressedDataArchive.SetIsSaving(true)
88 Объявляет — Private::FExtractNamesAndObjectPathsToArraysArchive ProxyArchive(UncompressedDataArchive);
89 Вызывает Private::SerializeCompressableProperties(ProxyArchive, Data)
91 Вызывает Private::CopyVersionInfo(ProxyArchive, Ar)
94 Операция — Ar << ProxyArchive.Names
95 Операция — Ar << ProxyArchive.Paths
98 Объявляет — ULevelSnapshotsSettings* Settings = ULevelSnapshotsSettings::Get();
99 Объявляет — const ECompressedBufferCompressor Compressor = Compression::CastCompressor(Settings->CompressionSettings.CompressorAlgorithm);
100 Объявляет — const ECompressedBufferCompressionLevel CompressionLevel = Compression::CastCompressionLevel(Settings->CompressionSettings.CompressionLevel);
101 Объявляет — const FCompressedBuffer CompressedData = Private::CompressData(FSharedBuffer::MakeView(UncompressedDataArchive.GetData(), UncompressedDataArchive.Num()), Compressor, CompressionLevel);
102 Вызывает CompressedData.Save(Ar)
```

<a id="sym-883233"></a>

## UE::LevelSnapshots::Decompress

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Compression/CompressionUtil.cpp, строка 105 · function

```
void UE::LevelSnapshots::Decompress(FArchive & Ar,FWorldSnapshotData & Data)
```

AST · строки 105–133

```
107 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(Decompress)
108 Вызывает check(Ar.IsLoading())
111 Вызывает Private::SerializeUncompressableProperties(Ar, Data)
114 Объявляет — TArray<FName> Names;
115 Объявляет — TArray<FSoftObjectPath> Paths;
116 Операция — Ar << Names
117 Операция — Ar << Paths
120 Объявляет — const FCompressedBuffer CompressedData = FCompressedBuffer::Load(Ar);
121 Объявляет — const FSharedBuffer UncompressedData = CompressedData.Decompress();
122 Объявляет — FBufferReader UncompressedDataArchive(const_cast<void*>(UncompressedData.GetData()), UncompressedData.GetSize(), false, Ar.IsPersistent());
125 Вызывает UncompressedDataArchive.SetUEVer(Ar.UEVer())
126 Вызывает UncompressedDataArchive.SetEngineVer(Ar.EngineVer())
128 Вызывает UncompressedDataArchive.SetCustomVersions(Ar.GetCustomVersions())
130 Вызывает UncompressedDataArchive.SetIsLoading(true)
131 Объявляет — Private::FExtractNamesAndObjectPathsToArraysArchive ProxyArchive(UncompressedDataArchive, MoveTemp(Names), MoveTemp(Paths));
132 Вызывает Private::SerializeCompressableProperties(ProxyArchive, Data)
```

<a id="sym-883234"></a>

## UE::LevelSnapshots::Private::CompressData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Compression/CompressionUtil.cpp, строка 137 · function

```
FCompressedBuffer UE::LevelSnapshots::Private::CompressData(const FSharedBuffer & RawData,const ECompressedBufferCompressor Compressor,const ECompressedBufferCompressionLevel CompressionLevel)
```

AST · строки 137–141

```
139 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(Compress)
140 Возвращает FCompressedBuffer::Compress(RawData, Compressor, CompressionLevel)
```

<a id="sym-883235"></a>

## UE::LevelSnapshots::Private::FWorldDataArchive::FWorldDataArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Compression/CompressionUtil.cpp, строка 148 · function

```
UE::LevelSnapshots::Private::FWorldDataArchive::FWorldDataArchive(FArchive & Archive,TSet<const FProperty * > AllowedProperties)
```

AST · строки 148–151

```
149 Инициализирует — : FArchiveProxy(Archive) , AllowedProperties(MoveTemp(AllowedProperties))
151 Пустое тело функции.
```

<a id="sym-883236"></a>

## UE::LevelSnapshots::Private::FWorldDataArchive::ShouldSkipProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Compression/CompressionUtil.cpp, строка 153 · function

```
bool UE::LevelSnapshots::Private::FWorldDataArchive::ShouldSkipProperty(const FProperty * InProperty) const
```

AST · строки 153–158

```
155 Объявляет — const bool bIsAllowedProperty = AllowedProperties.Contains(InProperty);
156 Объявляет — const bool bIsInAllowedProperty = IsAllowedPropertyInPropertyChain();
157 Возвращает !bIsAllowedProperty && !bIsInAllowedProperty
```

<a id="sym-883237"></a>

## UE::LevelSnapshots::Private::FWorldDataArchive::IsAllowedPropertyInPropertyChain

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Compression/CompressionUtil.cpp, строка 160 · function

```
bool UE::LevelSnapshots::Private::FWorldDataArchive::IsAllowedPropertyInPropertyChain() const
```

AST · строки 160–173

```
162 Если (const FArchiveSerializedPropertyChain* Chain = GetSerializedPropertyChain())
164   Цикл — for (int32 i = 0; i < Chain->GetNumProperties(); ++i)
166     Если (AllowedProperties.Contains(Chain->GetPropertyFromRoot(i)))
168       Возвращает true
172 Возвращает false
```

<a id="sym-883238"></a>

## UE::LevelSnapshots::Private::GetCompressedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Compression/CompressionUtil.cpp, строка 176 · function

```
TSet<const FProperty * > UE::LevelSnapshots::Private::GetCompressedProperties()
```

AST · строки 176–185

```
178 Возвращает { FWorldSnapshotData::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FWorldSnapshotData, SnapshotVersionInfo)), FWorldSnapshotData::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FWorldSnapshotData, ClassData)), FWorldSnapshotData::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FWorldSnapshotData, ActorData)), FWorldSnapshotData::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FWorldSnapshotData, Subobjects)), FWorldSnapshotData::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FWorldSnapshotData, CustomSubobjectSerializationData)) }
```

<a id="sym-883239"></a>

## UE::LevelSnapshots::Private::SerializeUncompressableProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Compression/CompressionUtil.cpp, строка 187 · function

```
void UE::LevelSnapshots::Private::SerializeUncompressableProperties(FArchive & Archive,FWorldSnapshotData & Data)
```

AST · строки 187–205

```
191 Объявляет — const TSet<const FProperty*> CompressedProperties = GetCompressedProperties();
192 Объявляет — TSet<const FProperty*> UncompressedProperties;
193 Цикл — for (TFieldIterator<FProperty> PropertyIt(FWorldSnapshotData::StaticStruct()); PropertyIt; ++PropertyIt)
195   Если (!PropertyIt->HasAnyPropertyFlags(CPF_Transient) && !CompressedProperties.Contains(*PropertyIt))
198     Вызывает UncompressedProperties.Add(*PropertyIt)
202 Объявляет — FWorldDataArchive ArchiveProxy(Archive, UncompressedProperties);
204 Вызывает FWorldSnapshotData::StaticStruct()->SerializeTaggedProperties(FStructuredArchiveFromArchive(ArchiveProxy).GetSlot(), (uint8*)&Data, FWorldSnapshotData::StaticStruct(), nullptr)
```

<a id="sym-883240"></a>

## UE::LevelSnapshots::Private::SerializeCompressableProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Compression/CompressionUtil.cpp, строка 207 · function

```
void UE::LevelSnapshots::Private::SerializeCompressableProperties(FArchive & Archive,FWorldSnapshotData & Data)
```

AST · строки 207–212

```
209 Объявляет — FWorldDataArchive ArchiveProxy(Archive, GetCompressedProperties());
211 Вызывает FWorldSnapshotData::StaticStruct()->SerializeTaggedProperties(FStructuredArchiveFromArchive(ArchiveProxy).GetSlot(), (uint8*)&Data, FWorldSnapshotData::StaticStruct(), nullptr)
```

<a id="sym-883241"></a>

## UE::LevelSnapshots::Private::CopyVersionInfo

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Compression/CompressionUtil.cpp, строка 214 · function

```
void UE::LevelSnapshots::Private::CopyVersionInfo(const FArchive & Source,FArchive & Target)
```

AST · строки 214–220

```
216 Перебор — for (const FCustomVersion& Version : Source.GetCustomVersions().GetAllVersions())
218   Вызывает Target.UsingCustomVersion(Version.Key)
```

<a id="sym-883242"></a>

## UE::LevelSnapshots::Compress

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Compression/CompressionUtil.h, строка 12 · prototype

```
void UE::LevelSnapshots::Compress(FArchive & Ar,FWorldSnapshotData & Data)
```

[Разбор связанной реализации](symbols-0884.md#sym-883232)

Комментарий исходника

```
Compresses the data when saving
```

<a id="sym-883243"></a>

## UE::LevelSnapshots::Decompress

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Compression/CompressionUtil.h, строка 15 · prototype

```
void UE::LevelSnapshots::Decompress(FArchive & Ar,FWorldSnapshotData & Data)
```

[Разбор связанной реализации](symbols-0884.md#sym-883233)

Комментарий исходника

```
Decompresses the data when loading
```

<a id="sym-883244"></a>

## UE::LevelSnapshots::Private::Internal::PreObjectRestore_SnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.cpp, строка 23 · function

```
FRestoreObjectScope UE::LevelSnapshots::Private::Internal::PreObjectRestore_SnapshotWorld(UObject * SnapshotObject,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,const FProcessObjectDependency & ProcessObjectDependency,UPackage * LocalisationSnapshotPackage,FSerializationDataGetter SerializationDataGetter)
```

AST · строки 23–64

```
32 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(CustomObjectSerialization_PostSnapshotRestore)
34 Объявляет — FLevelSnapshotsModule& LevelSnapshots = FModuleManager::Get().GetModuleChecked<FLevelSnapshotsModule>("LevelSnapshots");
35 Объявляет — TSharedPtr<ICustomObjectSnapshotSerializer> CustomSerializer = LevelSnapshots.GetCustomSerializerForClass(SnapshotObject->GetClass());
36 Если (!CustomSerializer.IsValid() || !ensure(SerializationDataGetter() != nullptr))
38   Возвращает FRestoreObjectScope(nullptr)
41 Объявляет — FCustomSerializationDataReader SerializationDataReader = FCustomSerializationDataReader(FCustomSerializationDataGetter_ReadOnly::CreateLambda([SerializationDataGetter](){ return SerializationDataGetter();}), WorldData);
42 Вызывает CustomSerializer->PreApplyToSnapshotObject(SnapshotObject, SerializationDataReader)
43 Возвращает FRestoreObjectScope([SnapshotObject, SerializationDataGetter, &WorldData, &Cache, &ProcessObjectDependency, LocalisationSnapshotPackage, SerializationDataReader, CustomSerializer]() { for (int32 i = 0; i < SerializationDataReader.GetNumSubobjects(); ++i) { const TSharedPtr<ISnapshotSubobjectMetaData> MetaData = SerializationDataReader.GetSubobjectMetaData(i); UObject* SnapshotSubobject = CustomSerializer->FindOrRecreateSubobjectInSnapshotWorld(SnapshotObject, *MetaData, SerializationDataReader); if (!SnapshotSubobject || !ensure(SnapshotSubobject->IsIn(SnapshotObject))) { UE_LOGF(LogLevelSnapshots, Warning, "FindOrRecreateSubobjectInSnapshotWorld did not return any valid subobject. Skipping subobject restoration..."); return; } // Recursively check whether subobjects also have a registered ICustomObjectSnapshotSerializer const FRestoreObjectScope FinishRestore = PreObjectRestore_SnapshotWorld(SnapshotSubobject, WorldData, Cache, ProcessObjectDependency, LocalisationSnapshotPackage, [&WorldData, OriginalPath = MetaData->GetOriginalPath()](){ return UE::LevelSnapshots::Private::FindCustomSubobjectData(WorldData, OriginalPath);}); FLoadSnapshotObjectArchive::ApplyToSnapshotWorldObject(SerializationDataGetter()->Subobjects[i], WorldData, Cache, SnapshotSubobject, ProcessObjectDependency, LocalisationSnapshotPackage); CustomSerializer->OnPostSerializeSnapshotSubobject(SnapshotSubobject, *MetaData, SerializationDataReader); } CustomSerializer->PostApplyToSnapshotObject(SnapshotObject, SerializationDataReader); })
```

<a id="sym-883245"></a>

## UE::LevelSnapshots::Private::Internal::PreObjectRestore_SnapshotWorld::__anonfd181ec40102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.cpp, строка 41 · function

```
UE::LevelSnapshots::Private::Internal::PreObjectRestore_SnapshotWorld::__anonfd181ec40102()
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — [SerializationDataGetter]
41 Возвращает SerializationDataGetter()
```

<a id="sym-883246"></a>

## UE::LevelSnapshots::Private::Internal::PreObjectRestore_SnapshotWorld::__anonfd181ec40202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.cpp, строка 44 · function

```
UE::LevelSnapshots::Private::Internal::PreObjectRestore_SnapshotWorld::__anonfd181ec40202()
```

Лямбда AST · строки 44–63

```
43 Захват лямбды — [SnapshotObject, SerializationDataGetter, &WorldData, &Cache, &ProcessObjectDependency, LocalisationSnapshotPackage, SerializationDataReader, CustomSerializer]
45 Цикл — for (int32 i = 0; i < SerializationDataReader.GetNumSubobjects(); ++i)
47   Объявляет — const TSharedPtr<ISnapshotSubobjectMetaData> MetaData = SerializationDataReader.GetSubobjectMetaData(i);
48   Объявляет — UObject* SnapshotSubobject = CustomSerializer->FindOrRecreateSubobjectInSnapshotWorld(SnapshotObject, *MetaData, SerializationDataReader);
49   Если (!SnapshotSubobject || !ensure(SnapshotSubobject->IsIn(SnapshotObject)))
51     Вызывает UE_LOGF(LogLevelSnapshots, Warning, "FindOrRecreateSubobjectInSnapshotWorld did not return any valid subobject. Skipping subobject restoration...")
52     Завершает вызов без значения
56   Объявляет — const FRestoreObjectScope FinishRestore = PreObjectRestore_SnapshotWorld(SnapshotSubobject, WorldData, Cache, ProcessObjectDependency, LocalisationSnapshotPackage, [&WorldData, OriginalPath = MetaData->GetOriginalPath()](){ return UE::LevelSnapshots::Private::FindCustomSubobjectData(WorldData, OriginalPath);});
58   Вызывает FLoadSnapshotObjectArchive::ApplyToSnapshotWorldObject(SerializationDataGetter()->Subobjects[i], WorldData, Cache, SnapshotSubobject, ProcessObjectDependency, LocalisationSnapshotPackage)
59   Вызывает CustomSerializer->OnPostSerializeSnapshotSubobject(SnapshotSubobject, *MetaData, SerializationDataReader)
62 Вызывает CustomSerializer->PostApplyToSnapshotObject(SnapshotObject, SerializationDataReader)
```

<a id="sym-883247"></a>

## UE::LevelSnapshots::Private::Internal::PreObjectRestore_SnapshotWorld::__anonfd181ec40202::__anonfd181ec40302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.cpp, строка 57 · function

```
UE::LevelSnapshots::Private::Internal::PreObjectRestore_SnapshotWorld::__anonfd181ec40202::__anonfd181ec40302()
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — [&WorldData, OriginalPath = MetaData->GetOriginalPath()]
57 Возвращает UE::LevelSnapshots::Private::FindCustomSubobjectData(WorldData, OriginalPath)
```

<a id="sym-883248"></a>

## UE::LevelSnapshots::Private::Internal::PreObjectRestore_EditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.cpp, строка 66 · function

```
FRestoreObjectScope UE::LevelSnapshots::Private::Internal::PreObjectRestore_EditorWorld(UObject * SnapshotObject,UObject * EditorObject,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,const FPropertySelectionMap & SelectionMap,UPackage * LocalisationSnapshotPackage,FSerializationDataGetter SerializationDataGetter)
```

AST · строки 66–153

```
76 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(CustomObjectSerialization_PostEditorRestore)
78 Объявляет — FLevelSnapshotsModule& LevelSnapshots = FModuleManager::Get().GetModuleChecked<FLevelSnapshotsModule>("LevelSnapshots");
79 Объявляет — TSharedPtr<ICustomObjectSnapshotSerializer> CustomSerializer = LevelSnapshots.GetCustomSerializerForClass(EditorObject->GetClass());
80 Если (!CustomSerializer.IsValid())
82   Возвращает FRestoreObjectScope(nullptr)
85 Объявляет — FCustomSerializationDataReader SerializationDataReader = FCustomSerializationDataReader(FCustomSerializationDataGetter_ReadOnly::CreateLambda([SerializationDataGetter](){ return SerializationDataGetter(); }), WorldData);
86 Вызывает CustomSerializer->PreApplyToEditorObject(EditorObject, SerializationDataReader, SelectionMap)
87 Возвращает FRestoreObjectScope([SnapshotObject, EditorObject, &WorldData, &Cache, &SelectionMap, LocalisationSnapshotPackage, SerializationDataGetter, SerializationDataReader, CustomSerializer]() { for (int32 i = 0; i < SerializationDataReader.GetNumSubobjects(); ++i) { const TSharedPtr<ISnapshotSubobjectMetaData> MetaData = SerializationDataReader.GetSubobjectMetaData(i); UObject* EditorSubobject = CustomSerializer->FindOrRecreateSubobjectInEditorWorld(EditorObject, *MetaData, SerializationDataReader); UObject* SnapshotSubobject = CustomSerializer->FindOrRecreateSubobjectInSnapshotWorld(SnapshotObject, *MetaData, SerializationDataReader); if (!SnapshotSubobject || !ensure(SnapshotSubobject->IsIn(SnapshotObject))) { UE_LOGF(LogLevelSnapshots, Warning, "FindOrRecreateSubobjectInSnapshotWorld did not return any valid snapshot subobject. Skipping this subobject for %ls", *EditorObject->GetPathName()); continue; } if (!EditorSubobject || !ensure(EditorSubobject->IsIn(EditorObject))) { UE_LOGF(LogLevelSnapshots, Warning, "FindOrRecreateSubobjectInSnapshotWorld did not return any valid editor subobject. Skipping this subobject for %ls", *EditorObject->GetPathName()); continue; } const bool bShouldSkipProperties = SelectionMap.IsSubobjectMarkedForReferenceRestorationOnly(EditorSubobject); if (bShouldSkipProperties) { continue; } if (SelectionMap.GetObjectSelection(EditorSubobject).GetPropertySelection() != nullptr) { // Recursively check whether subobjects also have a registered ICustomObjectSnapshotSerializer const FRestoreObjectScope FinishRestore = PreObjectRestore_EditorWorld(SnapshotSubobject, EditorSubobject, WorldData, Cache, SelectionMap, LocalisationSnapshotPackage, [&WorldData, OriginalPath = MetaData->GetOriginalPath()](){ return UE::LevelSnapshots::Private::FindCustomSubobjectData(WorldData, OriginalPath);} ); FCustomSerializationData* SerializationData = SerializationDataGetter(); FCustomSubbjectSerializationData& DataToRestore = SerializationData->Subobjects[i]; // ClassIndex is only saved starting 5.3. Previous data will default to INDEX_NONE. We don't want to cause a bunch of warning logs by passing in a set class index. const TOptional<FClassDataIndex> ClassIndex = DataToRestore.ClassIndex == INDEX_NONE ? TOptional<uint32>{} : static_cast<FClassDataIndex>(DataToRestore.ClassIndex); FApplySnapshotToEditorArchive::ApplyToExistingEditorWorldObject(DataToRestore, WorldData, Cache, EditorSubobject, SnapshotSubobject, SelectionMap, ClassIndex ); CustomSerializer->OnPostSerializeEditorSubobject(EditorSubobject, *MetaData, SerializationDataReader); continue; } const FCustomSubobjectRestorationInfo* RestorationInfo = SelectionMap.GetObjectSelection(EditorObject).GetCustomSubobjectSelection(); const bool bWasMissingFromExistingActor = RestorationInfo && RestorationInfo->CustomSnapshotSubobjectsToRestore.Contains(SnapshotSubobject); const bool bWasActorRecreated = SelectionMap.GetDeletedActorsToRespawn().Contains(EditorSubobject->GetTypedOuter<AActor>()); if (bWasMissingFromExistingActor || bWasActorRecreated) { // Recursively check whether subobjects also have a registered ICustomObjectSnapshotSerializer const FRestoreObjectScope FinishRestore = PreObjectRestore_EditorWorld(SnapshotSubobject, EditorSubobject, WorldData, Cache, SelectionMap, LocalisationSnapshotPackage, [&WorldData, OriginalPath = MetaData->GetOriginalPath()](){ return UE::LevelSnapshots::Private::FindCustomSubobjectData(WorldData, OriginalPath);} ); FCustomSerializationData* SerializationData = SerializationDataGetter(); FApplySnapshotToEditorArchive::ApplyToEditorWorldObjectRecreatedWithArchetype(SerializationData->Subobjects[i], WorldData, Cache, EditorSubobject, SelectionMap); CustomSerializer->OnPostSerializeEditorSubobject(EditorSubobject, *MetaData, SerializationDataReader); continue; } UE_LOGF(LogLevelSnapshots, Warning, "Editor subobject %ls was not restored", *EditorSubobject->GetPathName()); } CustomSerializer->PostApplyToEditorObject(EditorObject, SerializationDataReader, SelectionMap); })
```

<a id="sym-883249"></a>

## UE::LevelSnapshots::Private::Internal::PreObjectRestore_EditorWorld::__anonfd181ec40402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.cpp, строка 85 · function

```
UE::LevelSnapshots::Private::Internal::PreObjectRestore_EditorWorld::__anonfd181ec40402()
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [SerializationDataGetter]
85 Возвращает SerializationDataGetter()
```

<a id="sym-883250"></a>

## UE::LevelSnapshots::Private::Internal::PreObjectRestore_EditorWorld::__anonfd181ec40502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.cpp, строка 88 · function

```
UE::LevelSnapshots::Private::Internal::PreObjectRestore_EditorWorld::__anonfd181ec40502()
```

Лямбда AST · строки 88–152

```
87 Захват лямбды — [SnapshotObject, EditorObject, &WorldData, &Cache, &SelectionMap, LocalisationSnapshotPackage, SerializationDataGetter, SerializationDataReader, CustomSerializer]
89 Цикл — for (int32 i = 0; i < SerializationDataReader.GetNumSubobjects(); ++i)
91   Объявляет — const TSharedPtr<ISnapshotSubobjectMetaData> MetaData = SerializationDataReader.GetSubobjectMetaData(i);
92   Объявляет — UObject* EditorSubobject = CustomSerializer->FindOrRecreateSubobjectInEditorWorld(EditorObject, *MetaData, SerializationDataReader);
93   Объявляет — UObject* SnapshotSubobject = CustomSerializer->FindOrRecreateSubobjectInSnapshotWorld(SnapshotObject, *MetaData, SerializationDataReader);
94   Если (!SnapshotSubobject || !ensure(SnapshotSubobject->IsIn(SnapshotObject)))
96     Вызывает UE_LOGF(LogLevelSnapshots, Warning, "FindOrRecreateSubobjectInSnapshotWorld did not return any valid snapshot subobject. Skipping this subobject for %ls", *EditorObject->GetPathName())
97     Переходит к следующей итерации — continue;
99   Если (!EditorSubobject || !ensure(EditorSubobject->IsIn(EditorObject)))
101     Вызывает UE_LOGF(LogLevelSnapshots, Warning, "FindOrRecreateSubobjectInSnapshotWorld did not return any valid editor subobject. Skipping this subobject for %ls", *EditorObject->GetPathName())
102     Переходит к следующей итерации — continue;
105   Объявляет — const bool bShouldSkipProperties = SelectionMap.IsSubobjectMarkedForReferenceRestorationOnly(EditorSubobject);
106   Если (bShouldSkipProperties)
108     Переходит к следующей итерации — continue;
111   Если (SelectionMap.GetObjectSelection(EditorSubobject).GetPropertySelection() != nullptr)
114     Объявляет — const FRestoreObjectScope FinishRestore = PreObjectRestore_EditorWorld(SnapshotSubobject, EditorSubobject, WorldData, Cache, SelectionMap, LocalisationSnapshotPackage, [&WorldData, OriginalPath = MetaData->GetOriginalPath()](){ return UE::LevelSnapshots::Private::FindCustomSubobjectData(WorldData, OriginalPath);} );
117     Объявляет — FCustomSerializationData* SerializationData = SerializationDataGetter();
118     Объявляет — FCustomSubbjectSerializationData& DataToRestore = SerializationData->Subobjects[i];
120     Объявляет — const TOptional<FClassDataIndex> ClassIndex = DataToRestore.ClassIndex == INDEX_NONE ? TOptional<uint32>{} : static_cast<FClassDataIndex>(DataToRestore.ClassIndex);
121     Вызывает FApplySnapshotToEditorArchive::ApplyToExistingEditorWorldObject(DataToRestore, WorldData, Cache, EditorSubobject, SnapshotSubobject, SelectionMap, ClassIndex )
129     Вызывает CustomSerializer->OnPostSerializeEditorSubobject(EditorSubobject, *MetaData, SerializationDataReader)
130     Переходит к следующей итерации — continue;
133   Объявляет — const FCustomSubobjectRestorationInfo* RestorationInfo = SelectionMap.GetObjectSelection(EditorObject).GetCustomSubobjectSelection();
134   Объявляет — const bool bWasMissingFromExistingActor = RestorationInfo && RestorationInfo->CustomSnapshotSubobjectsToRestore.Contains(SnapshotSubobject);
135   Объявляет — const bool bWasActorRecreated = SelectionMap.GetDeletedActorsToRespawn().Contains(EditorSubobject->GetTypedOuter<AActor>());
136   Если (bWasMissingFromExistingActor || bWasActorRecreated)
139     Объявляет — const FRestoreObjectScope FinishRestore = PreObjectRestore_EditorWorld(SnapshotSubobject, EditorSubobject, WorldData, Cache, SelectionMap, LocalisationSnapshotPackage, [&WorldData, OriginalPath = MetaData->GetOriginalPath()](){ return UE::LevelSnapshots::Private::FindCustomSubobjectData(WorldData, OriginalPath);} );
142     Объявляет — FCustomSerializationData* SerializationData = SerializationDataGetter();
143     Вызывает FApplySnapshotToEditorArchive::ApplyToEditorWorldObjectRecreatedWithArchetype(SerializationData->Subobjects[i], WorldData, Cache, EditorSubobject, SelectionMap)
144     Вызывает CustomSerializer->OnPostSerializeEditorSubobject(EditorSubobject, *MetaData, SerializationDataReader)
145     Переходит к следующей итерации — continue;
148   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Editor subobject %ls was not restored", *EditorSubobject->GetPathName())
151 Вызывает CustomSerializer->PostApplyToEditorObject(EditorObject, SerializationDataReader, SelectionMap)
```

<a id="sym-883251"></a>

## UE::LevelSnapshots::Private::Internal::PreObjectRestore_EditorWorld::__anonfd181ec40502::__anonfd181ec40602

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.cpp, строка 115 · function

```
UE::LevelSnapshots::Private::Internal::PreObjectRestore_EditorWorld::__anonfd181ec40502::__anonfd181ec40602()
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — [&WorldData, OriginalPath = MetaData->GetOriginalPath()]
115 Возвращает UE::LevelSnapshots::Private::FindCustomSubobjectData(WorldData, OriginalPath)
```

<a id="sym-883252"></a>

## UE::LevelSnapshots::Private::Internal::PreObjectRestore_EditorWorld::__anonfd181ec40502::__anonfd181ec40702

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.cpp, строка 140 · function

```
UE::LevelSnapshots::Private::Internal::PreObjectRestore_EditorWorld::__anonfd181ec40502::__anonfd181ec40702()
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — [&WorldData, OriginalPath = MetaData->GetOriginalPath()]
140 Возвращает UE::LevelSnapshots::Private::FindCustomSubobjectData(WorldData, OriginalPath)
```

<a id="sym-883253"></a>

## UE::LevelSnapshots::Private::TakeSnapshotOfActorCustomSubobjects

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.cpp, строка 156 · function

```
void UE::LevelSnapshots::Private::TakeSnapshotOfActorCustomSubobjects(AActor * EditorActor,FCustomSerializationData & ActorSerializationData,FWorldSnapshotData & WorldData)
```

Границы Ctags · строки 156–176

```
161 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(CustomObjectSerialization_TakeActorSnapshot)
163 Объявляет — FLevelSnapshotsModule& LevelSnapshots = FModuleManager::Get().GetModuleChecked<FLevelSnapshotsModule>("LevelSnapshots");
164 Объявляет — TSharedPtr<ICustomObjectSnapshotSerializer> CustomSerializer = LevelSnapshots.GetCustomSerializerForClass(EditorActor->GetClass());
165 Если (!CustomSerializer.IsValid())
167   Завершает вызов без значения
170 Объявляет — FCustomSerializationDataWriter SerializationDataWriter = FCustomSerializationDataWriter( FCustomSerializationDataGetter_ReadWrite::CreateLambda([&ActorSerializationData]() { return &ActorSerializationData; }), WorldData, EditorActor );
175 Вызывает CustomSerializer->OnTakeSnapshot(EditorActor, SerializationDataWriter)
```

<a id="sym-883254"></a>

## UE::LevelSnapshots::Private::TakeSnapshotOfActorCustomSubobjects::__anonfd181ec40802

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.cpp, строка 171 · function

```
UE::LevelSnapshots::Private::TakeSnapshotOfActorCustomSubobjects::__anonfd181ec40802()
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — [&ActorSerializationData]
171 Возвращает &ActorSerializationData
```

<a id="sym-883255"></a>

## UE::LevelSnapshots::Private::TakeSnapshotForSubobject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.cpp, строка 178 · function

```
void UE::LevelSnapshots::Private::TakeSnapshotForSubobject(UObject * Subobject,FWorldSnapshotData & WorldData)
```

Границы Ctags · строки 178–198

```
182 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(CustomObjectSerialization_TakeSubobjectSnapshot)
184 Объявляет — FLevelSnapshotsModule& LevelSnapshots = FModuleManager::Get().GetModuleChecked<FLevelSnapshotsModule>("LevelSnapshots");
185 Объявляет — TSharedPtr<ICustomObjectSnapshotSerializer> CustomSerializer = LevelSnapshots.GetCustomSerializerForClass(Subobject->GetClass());
186 Если (!CustomSerializer.IsValid())
188   Завершает вызов без значения
191 Объявляет — const int32 SubobjectIndex = AddCustomSubobjectDependency(WorldData, Subobject);
192 Объявляет — FCustomSerializationDataWriter SerializationDataWriter = FCustomSerializationDataWriter( FCustomSerializationDataGetter_ReadWrite::CreateLambda([&WorldData, SubobjectIndex]() { return WorldData.CustomSubobjectSerializationData.Find(SubobjectIndex); }), WorldData, Subobject );
197 Вызывает CustomSerializer->OnTakeSnapshot(Subobject, SerializationDataWriter)
```

<a id="sym-883256"></a>

## UE::LevelSnapshots::Private::TakeSnapshotForSubobject::__anonfd181ec40902

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.cpp, строка 193 · function

```
UE::LevelSnapshots::Private::TakeSnapshotForSubobject::__anonfd181ec40902()
```

Лямбда AST · строки 193–193

```
193 Захват лямбды — [&WorldData, SubobjectIndex]
193 Возвращает WorldData.CustomSubobjectSerializationData.Find(SubobjectIndex)
```

<a id="sym-883257"></a>

## UE::LevelSnapshots::Private::PreActorRestore_SnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.cpp, строка 200 · function

```
UE::LevelSnapshots::Private::FRestoreObjectScope UE::LevelSnapshots::Private::PreActorRestore_SnapshotWorld(AActor * SnapshotActor,FCustomSerializationData & ActorSerializationData,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,const FProcessObjectDependency & ProcessObjectDependency,UPackage * LocalisationSnapshotPackage)
```

Границы Ctags · строки 200–218

```
208 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(CustomObjectSerialization_PreSnapshotActorRestore)
210 Возвращает Internal::PreObjectRestore_SnapshotWorld( SnapshotActor, WorldData, Cache, ProcessObjectDependency, LocalisationSnapshotPackage, [&ActorSerializationData](){ return &ActorSerializationData; } )
```

<a id="sym-883258"></a>

## UE::LevelSnapshots::Private::PreActorRestore_SnapshotWorld::__anonfd181ec40a02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.cpp, строка 216 · function

```
UE::LevelSnapshots::Private::PreActorRestore_SnapshotWorld::__anonfd181ec40a02()
```

Лямбда AST · строки 216–216

```
216 Захват лямбды — [&ActorSerializationData]
216 Возвращает &ActorSerializationData
```

<a id="sym-883259"></a>

## UE::LevelSnapshots::Private::PreActorRestore_EditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.cpp, строка 220 · function

```
UE::LevelSnapshots::Private::FRestoreObjectScope UE::LevelSnapshots::Private::PreActorRestore_EditorWorld(AActor * EditorActor,FCustomSerializationData & ActorSerializationData,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,const FPropertySelectionMap & SelectionMap,UPackage * LocalisationSnapshotPackage)
```

Границы Ctags · строки 220–245

```
228 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(CustomObjectSerialization_PreEditorRestore)
230 Объявляет — const TOptional<TNonNullPtr<AActor>> SnapshotActor = GetDeserializedActor(EditorActor, WorldData, Cache, LocalisationSnapshotPackage);
231 Если (!ensure(SnapshotActor))
233   Возвращает FRestoreObjectScope([](){})
236 Возвращает Internal::PreObjectRestore_EditorWorld( SnapshotActor.GetValue(), EditorActor, WorldData, Cache, SelectionMap, LocalisationSnapshotPackage, [&ActorSerializationData](){ return &ActorSerializationData;} )
```

<a id="sym-883260"></a>

## UE::LevelSnapshots::Private::PreActorRestore_EditorWorld::__anonfd181ec40b02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.cpp, строка 233 · function

```
UE::LevelSnapshots::Private::PreActorRestore_EditorWorld::__anonfd181ec40b02()
```

Лямбда AST · строки 233–233

```
233 Захват лямбды — []
233 Пустое тело функции.
```

<a id="sym-883261"></a>

## UE::LevelSnapshots::Private::PreActorRestore_EditorWorld::__anonfd181ec40c02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.cpp, строка 243 · function

```
UE::LevelSnapshots::Private::PreActorRestore_EditorWorld::__anonfd181ec40c02()
```

Лямбда AST · строки 243–243

```
243 Захват лямбды — [&ActorSerializationData]
243 Возвращает &ActorSerializationData
```

<a id="sym-883262"></a>

## UE::LevelSnapshots::Private::PreSubobjectRestore_SnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.cpp, строка 247 · function

```
UE::LevelSnapshots::Private::FRestoreObjectScope UE::LevelSnapshots::Private::PreSubobjectRestore_SnapshotWorld(UObject * Subobject,const FSoftObjectPath & OriginalSubobjectPath,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,const FProcessObjectDependency & ProcessObjectDependency,UPackage * LocalisationSnapshotPackage)
```

Границы Ctags · строки 247–266

```
256 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(CustomObjectSerialization_PreSnapshotRestore)
258 Возвращает Internal::PreObjectRestore_SnapshotWorld( Subobject, WorldData, Cache, ProcessObjectDependency, LocalisationSnapshotPackage, [&WorldData, OriginalSubobjectPath](){ return FindCustomSubobjectData(WorldData, OriginalSubobjectPath); } )
```

<a id="sym-883263"></a>

## UE::LevelSnapshots::Private::PreSubobjectRestore_SnapshotWorld::__anonfd181ec40d02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.cpp, строка 264 · function

```
UE::LevelSnapshots::Private::PreSubobjectRestore_SnapshotWorld::__anonfd181ec40d02()
```

Лямбда AST · строки 264–264

```
264 Захват лямбды — [&WorldData, OriginalSubobjectPath]
264 Возвращает FindCustomSubobjectData(WorldData, OriginalSubobjectPath)
```

<a id="sym-883264"></a>

## UE::LevelSnapshots::Private::PreSubobjectRestore_EditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.cpp, строка 268 · function

```
UE::LevelSnapshots::Private::FRestoreObjectScope UE::LevelSnapshots::Private::PreSubobjectRestore_EditorWorld(UObject * SnapshotObject,UObject * EditorObject,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,const FPropertySelectionMap & SelectionMap,UPackage * LocalisationSnapshotPackage)
```

Границы Ctags · строки 268–294

```
277 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(CustomObjectSerialization_PreEditorRestore)
279 Объявляет — const FSoftObjectPath SubobjectPath(EditorObject);
280 Если (!FindCustomSubobjectData(WorldData, SubobjectPath))
282   Возвращает FRestoreObjectScope(nullptr)
285 Возвращает Internal::PreObjectRestore_EditorWorld( SnapshotObject, EditorObject, WorldData, Cache, SelectionMap, LocalisationSnapshotPackage, [&WorldData, SubobjectPath](){ return FindCustomSubobjectData(WorldData, SubobjectPath); } )
```

<a id="sym-883265"></a>

## UE::LevelSnapshots::Private::PreSubobjectRestore_EditorWorld::__anonfd181ec40e02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.cpp, строка 292 · function

```
UE::LevelSnapshots::Private::PreSubobjectRestore_EditorWorld::__anonfd181ec40e02()
```

Лямбда AST · строки 292–292

```
292 Захват лямбды — [&WorldData, SubobjectPath]
292 Возвращает FindCustomSubobjectData(WorldData, SubobjectPath)
```

<a id="sym-883266"></a>

## UE::LevelSnapshots::Private::ForEachMatchingCustomSubobjectPair

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.cpp, строка 296 · function

```
void UE::LevelSnapshots::Private::ForEachMatchingCustomSubobjectPair(const FWorldSnapshotData & WorldData,UObject * SnapshotObject,UObject * WorldObject,FHandleCustomSubobjectPair HandleCustomSubobjectPair,FHandleUnmatchedCustomSnapshotSubobject HandleUnmachtedCustomSnapshotSubobject)
```

Границы Ctags · строки 296–332

```
298 Объявляет — FLevelSnapshotsModule& LevelSnapshots = FModuleManager::Get().GetModuleChecked<FLevelSnapshotsModule>("LevelSnapshots");
299 Объявляет — TSharedPtr<ICustomObjectSnapshotSerializer> CustomSerializer = LevelSnapshots.GetCustomSerializerForClass(WorldObject->GetClass());
300 Если (!CustomSerializer.IsValid())
302   Завершает вызов без значения
305 Объявляет — const FCustomSerializationData* SubobjectData = FindCustomActorOrSubobjectData(WorldData, WorldObject);
306 Если (!SubobjectData)
308   Завершает вызов без значения
311 Объявляет — FCustomSerializationDataReader SerializationDataReader = FCustomSerializationDataReader(FCustomSerializationDataGetter_ReadOnly::CreateLambda([SubobjectData](){ return SubobjectData;}), WorldData);
312 Цикл — for (int32 i = 0; i < SerializationDataReader.GetNumSubobjects(); ++i)
314   Объявляет — const TSharedPtr<ISnapshotSubobjectMetaData> MetaData = SerializationDataReader.GetSubobjectMetaData(i);
315   Объявляет — UObject* EditorSubobject = CustomSerializer->FindSubobjectInEditorWorld(WorldObject, *MetaData, SerializationDataReader);
316   Объявляет — UObject* SnapshotCounterpart = CustomSerializer->FindOrRecreateSubobjectInSnapshotWorld(SnapshotObject, *MetaData, SerializationDataReader);
317   Если (!SnapshotCounterpart || !ensure(SnapshotCounterpart->IsIn(SnapshotObject)))
319     Вызывает UE_LOGF(LogLevelSnapshots, Warning, "FindOrRecreateSubobjectInSnapshotWorld did not return any valid subobject. Skipping subobject restoration...")
320     Переходит к следующей итерации — continue;
323   Если (!EditorSubobject)
325     Вызывает HandleUnmachtedCustomSnapshotSubobject(SnapshotCounterpart)
327   Иначе
327     Если (ensure(EditorSubobject->IsIn(WorldObject)))
329       Вызывает HandleCustomSubobjectPair(SnapshotCounterpart, EditorSubobject)
```

<a id="sym-883267"></a>

## UE::LevelSnapshots::Private::ForEachMatchingCustomSubobjectPair::__anonfd181ec40f02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.cpp, строка 311 · function

```
UE::LevelSnapshots::Private::ForEachMatchingCustomSubobjectPair::__anonfd181ec40f02()
```

Лямбда AST · строки 311–311

```
311 Захват лямбды — [SubobjectData]
311 Возвращает SubobjectData
```

<a id="sym-883268"></a>

## UE::LevelSnapshots::Private::FRestoreObjectScope::FRestoreObjectScope

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.h, строка 27 · prototype

```
UE::LevelSnapshots::Private::FRestoreObjectScope::FRestoreObjectScope()
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-883269"></a>

## UE::LevelSnapshots::Private::FRestoreObjectScope::FRestoreObjectScope

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.h, строка 28 · prototype

```
UE::LevelSnapshots::Private::FRestoreObjectScope::FRestoreObjectScope(const FRestoreObjectScope & Other)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-883270"></a>

## UE::LevelSnapshots::Private::FRestoreObjectScope::FRestoreObjectScope

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.h, строка 32 · function

```
UE::LevelSnapshots::Private::FRestoreObjectScope::FRestoreObjectScope(FFinaliseRestorationCallback Callback)
```

AST · строки 32–34

```
33 Инициализирует — : Callback(MoveTemp(Callback))
34 Пустое тело функции.
```

<a id="sym-883271"></a>

## UE::LevelSnapshots::Private::FRestoreObjectScope::~FRestoreObjectScope

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.h, строка 36 · function

```
UE::LevelSnapshots::Private::FRestoreObjectScope::~FRestoreObjectScope()
```

AST · строки 36–42

```
38 Если (Callback)
40   Вызывает Callback()
```

<a id="sym-883272"></a>

## UE::LevelSnapshots::Private::FRestoreObjectScope::FRestoreObjectScope

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.h, строка 44 · function

```
UE::LevelSnapshots::Private::FRestoreObjectScope::FRestoreObjectScope(FRestoreObjectScope && Other)
```

AST · строки 44–48

```
45 Инициализирует — : Callback(Other.Callback)
47 Записывает в Other.Callback значение nullptr
```

<a id="sym-883273"></a>

## UE::LevelSnapshots::Private::TakeSnapshotOfActorCustomSubobjects

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.h, строка 51 · prototype

```
void UE::LevelSnapshots::Private::TakeSnapshotOfActorCustomSubobjects(AActor * EditorActor,FCustomSerializationData & ActorSerializationData,FWorldSnapshotData & WorldData)
```

[Разбор связанной реализации](symbols-0884.md#sym-883253)

<a id="sym-883274"></a>

## UE::LevelSnapshots::Private::TakeSnapshotForSubobject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.h, строка 57 · prototype

```
void UE::LevelSnapshots::Private::TakeSnapshotForSubobject(UObject * Subobject,FWorldSnapshotData & WorldData)
```

[Разбор связанной реализации](symbols-0884.md#sym-883255)

<a id="sym-883275"></a>

## UE::LevelSnapshots::Private::PreActorRestore_SnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.h, строка 64 · prototype

```
FRestoreObjectScope UE::LevelSnapshots::Private::PreActorRestore_SnapshotWorld(AActor * EditorActor,FCustomSerializationData & ActorSerializationData,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,const FProcessObjectDependency & ProcessObjectDependency,UPackage * LocalisationSnapshotPackage)
```

[Разбор связанной реализации](symbols-0884.md#sym-883257)

<a id="sym-883276"></a>

## UE::LevelSnapshots::Private::PreActorRestore_EditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.h, строка 73 · prototype

```
FRestoreObjectScope UE::LevelSnapshots::Private::PreActorRestore_EditorWorld(AActor * EditorActor,FCustomSerializationData & ActorSerializationData,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,const FPropertySelectionMap & SelectionMap,UPackage * LocalisationSnapshotPackage)
```

[Разбор связанной реализации](symbols-0884.md#sym-883259)

<a id="sym-883277"></a>

## UE::LevelSnapshots::Private::PreSubobjectRestore_SnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.h, строка 83 · prototype

```
FRestoreObjectScope UE::LevelSnapshots::Private::PreSubobjectRestore_SnapshotWorld(UObject * Subobject,const FSoftObjectPath & OriginalSubobjectPath,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,const FProcessObjectDependency & ProcessObjectDependency,UPackage * LocalisationSnapshotPackage)
```

[Разбор связанной реализации](symbols-0884.md#sym-883262)

<a id="sym-883278"></a>

## UE::LevelSnapshots::Private::PreSubobjectRestore_EditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.h, строка 92 · prototype

```
FRestoreObjectScope UE::LevelSnapshots::Private::PreSubobjectRestore_EditorWorld(UObject * SnapshotObject,UObject * EditorObject,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,const FPropertySelectionMap & SelectionMap,UPackage * LocalisationSnapshotPackage)
```

[Разбор связанной реализации](symbols-0884.md#sym-883264)

<a id="sym-883279"></a>

## UE::LevelSnapshots::Private::ForEachMatchingCustomSubobjectPair

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomObjectSerializationWrapper.h, строка 105 · prototype

```
void UE::LevelSnapshots::Private::ForEachMatchingCustomSubobjectPair(const FWorldSnapshotData & WorldData,UObject * SnapshotObject,UObject * WorldObject,FHandleCustomSubobjectPair HandleCustomSubobjectPair,FHandleUnmatchedCustomSnapshotSubobject HandleUnmachtedCustomSnapshotSubobject)
```

[Разбор связанной реализации](symbols-0884.md#sym-883266)

<a id="sym-883280"></a>

## UE::LevelSnapshots::Private::Internal::FSnapshotSubobjectMetaDataReader::GetOwningDataSubobjectIndex

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.cpp, строка 32 · function

```
int32 UE::LevelSnapshots::Private::Internal::FSnapshotSubobjectMetaDataReader::GetOwningDataSubobjectIndex() const
```

AST · строки 32–32

```
32 Возвращает OwningDataSubobjectIndex
```

<a id="sym-883281"></a>

## UE::LevelSnapshots::Private::Internal::FSnapshotSubobjectMetaDataReader::FSnapshotSubobjectMetaDataReader

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.cpp, строка 36 · function

```
UE::LevelSnapshots::Private::Internal::FSnapshotSubobjectMetaDataReader::FSnapshotSubobjectMetaDataReader(FSoftObjectPath CachedSubobjectPath,int32 SubobjectIndex,const FWorldSnapshotData & WorldData,FCustomSerializationDataGetter_ReadOnly SerializationDataGetter_ReadOnly)
```

AST · строки 36–46

```
42 Инициализирует — : CachedSubobjectPath(CachedSubobjectPath) , OwningDataSubobjectIndex(SubobjectIndex) , WorldData(WorldData) , SerializationDataGetter_ReadOnly(SerializationDataGetter_ReadOnly)
46 Пустое тело функции.
```

<a id="sym-883282"></a>

## UE::LevelSnapshots::Private::Internal::FSnapshotSubobjectMetaDataReader::GetOriginalPath

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.cpp, строка 48 · function

```
FSoftObjectPath UE::LevelSnapshots::Private::Internal::FSnapshotSubobjectMetaDataReader::GetOriginalPath() const
```

AST · строки 48–51

```
50 Возвращает CachedSubobjectPath
```

<a id="sym-883283"></a>

## UE::LevelSnapshots::Private::Internal::FSnapshotSubobjectMetaDataReader::WriteObjectAnnotation

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.cpp, строка 53 · function

```
void UE::LevelSnapshots::Private::Internal::FSnapshotSubobjectMetaDataReader::WriteObjectAnnotation(const FObjectAnnotator & Writer)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает checkNoEntry()
```

<a id="sym-883284"></a>

## UE::LevelSnapshots::Private::Internal::FSnapshotSubobjectMetaDataReader::ReadObjectAnnotation

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.cpp, строка 58 · function

```
void UE::LevelSnapshots::Private::Internal::FSnapshotSubobjectMetaDataReader::ReadObjectAnnotation(const FObjectAnnotator & Reader) const
```

AST · строки 58–77

```
60 Если (Reader.IsBound() && ensure(SerializationDataGetter_ReadOnly.IsBound()))
62   Если (WorldData.SnapshotVersionInfo.GetSnapshotCustomVersion() >= FSnapshotCustomVersion::CustomSubobjectSoftObjectPathRefactor)
64     Объявляет — FMemoryReader MemoryReader(SerializationDataGetter_ReadOnly.Execute()->Subobjects[OwningDataSubobjectIndex].SubobjectAnnotationData, true);
65     Объявляет — CustomSerialization::FLoadCustomObjectProxyArchive RootArchive(MemoryReader, WorldData.SerializedObjectReferences);
66     Вызывает WorldData.SnapshotVersionInfo.ApplyToArchive(RootArchive)
67     Вызывает Reader.Execute(RootArchive)
69   Иначе
71     Объявляет — FMemoryReader MemoryReader(SerializationDataGetter_ReadOnly.Execute()->Subobjects[OwningDataSubobjectIndex].SubobjectAnnotationData, true);
72     Объявляет — FObjectAndNameAsStringProxyArchive RootArchive(MemoryReader, true);
73     Вызывает WorldData.SnapshotVersionInfo.ApplyToArchive(RootArchive)
74     Вызывает Reader.Execute(RootArchive)
```

<a id="sym-883285"></a>

## UE::LevelSnapshots::Private::Internal::FSnapshotSubobjectMetaDataWriter::FSnapshotSubobjectMetaDataWriter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.cpp, строка 86 · function

```
UE::LevelSnapshots::Private::Internal::FSnapshotSubobjectMetaDataWriter::FSnapshotSubobjectMetaDataWriter(FSoftObjectPath CachedSubobjectPath,int32 SubobjectIndex,FWorldSnapshotData & WorldData,FCustomSerializationDataGetter_ReadOnly SerializationDataGetter_ReadOnly,FCustomSerializationDataGetter_ReadWrite SerializationDataGetter_ReadWrite)
```

AST · строки 86–96

```
93 Инициализирует — : FSnapshotSubobjectMetaDataReader(CachedSubobjectPath, SubobjectIndex, WorldData, SerializationDataGetter_ReadOnly) , WorldData_ReadWrite(WorldData) , SerializationDataGetter_ReadWrite(SerializationDataGetter_ReadWrite)
96 Пустое тело функции.
```

<a id="sym-883286"></a>

## UE::LevelSnapshots::Private::Internal::FSnapshotSubobjectMetaDataWriter::WriteObjectAnnotation

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.cpp, строка 98 · function

```
void UE::LevelSnapshots::Private::Internal::FSnapshotSubobjectMetaDataWriter::WriteObjectAnnotation(const FObjectAnnotator & Writer)
```

AST · строки 98–116

```
100 Если (Writer.IsBound() && ensure(SerializationDataGetter_ReadWrite.IsBound()))
102   Если (WorldData_ReadWrite.SnapshotVersionInfo.GetSnapshotCustomVersion() >= FSnapshotCustomVersion::CustomSubobjectSoftObjectPathRefactor)
104     Объявляет — FMemoryWriter MemoryWriter(SerializationDataGetter_ReadWrite.Execute()->Subobjects[GetOwningDataSubobjectIndex()].SubobjectAnnotationData, true);
105     Объявляет — CustomSerialization::FSaveCustomObjectProxyArchive RootArchive(MemoryWriter, WorldData_ReadWrite.SerializedObjectReferences);
106     Вызывает WorldData_ReadWrite.SnapshotVersionInfo.ApplyToArchive(RootArchive)
107     Вызывает Writer.Execute(RootArchive)
109   Иначе
111     Объявляет — FMemoryWriter MemoryWriter(SerializationDataGetter_ReadWrite.Execute()->Subobjects[GetOwningDataSubobjectIndex()].SubobjectAnnotationData, true);
112     Объявляет — FObjectAndNameAsStringProxyArchive RootArchive(MemoryWriter, false);
113     Вызывает Writer.Execute(RootArchive)
```

<a id="sym-883287"></a>

## UE::LevelSnapshots::Private::FCustomSerializationDataReader::FCustomSerializationDataReader

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.cpp, строка 120 · function

```
UE::LevelSnapshots::Private::FCustomSerializationDataReader::FCustomSerializationDataReader(FCustomSerializationDataGetter_ReadOnly SerializationDataGetter,const FWorldSnapshotData & ConstWorldData)
```

Границы Ctags · строки 120–140

```
124 Если (SerializationDataGetter.IsBound())
126   Объявляет — const FCustomSerializationData* SerializationData = SerializationDataGetter_ReadOnly.Execute();
127   Цикл — for (int32 i = 0; i < SerializationData->Subobjects.Num(); ++i)
129     Объявляет — const FCustomSubbjectSerializationData& SubobjectData = SerializationData->Subobjects[i];
130     Вызывает CachedSubobjectMetaData.Add( MakeShared<Internal::FSnapshotSubobjectMetaDataReader>( ConstWorldData.SerializedObjectReferences[SubobjectData.ObjectPathIndex], i, WorldData_ReadOnly, SerializationDataGetter_ReadOnly ) )
```

<a id="sym-883288"></a>

## UE::LevelSnapshots::Private::FCustomSerializationDataReader::WriteObjectAnnotation

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.cpp, строка 142 · function

```
void UE::LevelSnapshots::Private::FCustomSerializationDataReader::WriteObjectAnnotation(const FObjectAnnotator & Writer)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 142–145

```
144 Вызывает checkNoEntry()
```

<a id="sym-883289"></a>

## UE::LevelSnapshots::Private::FCustomSerializationDataReader::ReadObjectAnnotation

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.cpp, строка 147 · function

```
void UE::LevelSnapshots::Private::FCustomSerializationDataReader::ReadObjectAnnotation(const FObjectAnnotator & Reader) const
```

Границы Ctags · строки 147–166

```
149 Если (Reader.IsBound())
151   Если (WorldData_ReadOnly.SnapshotVersionInfo.GetSnapshotCustomVersion() >= FSnapshotCustomVersion::CustomSubobjectSoftObjectPathRefactor)
153     Объявляет — FMemoryReader MemoryReader(SerializationDataGetter_ReadOnly.Execute()->RootAnnotationData, true);
154     Объявляет — CustomSerialization::FLoadCustomObjectProxyArchive RootArchive(MemoryReader, WorldData_ReadOnly.SerializedObjectReferences);
155     Вызывает WorldData_ReadOnly.SnapshotVersionInfo.ApplyToArchive(RootArchive)
156     Вызывает Reader.Execute(RootArchive)
158   Иначе
160     Объявляет — FMemoryReader MemoryReader(SerializationDataGetter_ReadOnly.Execute()->RootAnnotationData, true);
161     Объявляет — FObjectAndNameAsStringProxyArchive RootArchive(MemoryReader, true);
162     Вызывает WorldData_ReadOnly.SnapshotVersionInfo.ApplyToArchive(RootArchive)
163     Вызывает Reader.Execute(RootArchive)
```

<a id="sym-883290"></a>

## UE::LevelSnapshots::Private::FCustomSerializationDataReader::AddSubobjectSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.cpp, строка 168 · function

```
int32 UE::LevelSnapshots::Private::FCustomSerializationDataReader::AddSubobjectSnapshot(UObject * Subobject)
```

Границы Ctags · строки 168–171

```
170 Возвращает INDEX_NONE
```

<a id="sym-883291"></a>

## UE::LevelSnapshots::Private::FCustomSerializationDataReader::GetSubobjectMetaData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.cpp, строка 173 · function

```
TSharedPtr<UE::LevelSnapshots::ISnapshotSubobjectMetaData> UE::LevelSnapshots::Private::FCustomSerializationDataReader::GetSubobjectMetaData(int32 Index)
```

Границы Ctags · строки 173–176

```
175 Возвращает ensure(CachedSubobjectMetaData.IsValidIndex(Index)) ? CachedSubobjectMetaData[Index] : nullptr
```

<a id="sym-883292"></a>

## UE::LevelSnapshots::Private::FCustomSerializationDataReader::GetSubobjectMetaData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.cpp, строка 178 · function

```
const TSharedPtr<UE::LevelSnapshots::ISnapshotSubobjectMetaData> UE::LevelSnapshots::Private::FCustomSerializationDataReader::GetSubobjectMetaData(int32 Index) const
```

Границы Ctags · строки 178–181

```
180 Возвращает ensure(CachedSubobjectMetaData.IsValidIndex(Index)) ? CachedSubobjectMetaData[Index] : nullptr
```

<a id="sym-883293"></a>

## UE::LevelSnapshots::Private::FCustomSerializationDataReader::GetNumSubobjects

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.cpp, строка 183 · function

```
int32 UE::LevelSnapshots::Private::FCustomSerializationDataReader::GetNumSubobjects() const
```

Границы Ctags · строки 183–186

```
185 Возвращает SerializationDataGetter_ReadOnly.Execute()->Subobjects.Num()
```

<a id="sym-883294"></a>

## UE::LevelSnapshots::Private::FCustomSerializationDataWriter::FCustomSerializationDataWriter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.cpp, строка 188 · function

```
UE::LevelSnapshots::Private::FCustomSerializationDataWriter::FCustomSerializationDataWriter(FCustomSerializationDataGetter_ReadWrite SerializationDataGetter,FWorldSnapshotData & WorldData,UObject * SerializedObject)
```

Границы Ctags · строки 188–210

```
194 Записывает в SerializationDataGetter_ReadOnly значение FCustomSerializationDataGetter_ReadOnly::CreateLambda([this]() -> const FCustomSerializationData* { return SerializationDataGetter_ReadWrite.Execute(); })
196 Объявляет — const FCustomSerializationData* SerializationData = SerializationDataGetter_ReadOnly.Execute();
197 Цикл — for (int32 i = 0; i < SerializationData->Subobjects.Num(); ++i)
199   Объявляет — const FCustomSubbjectSerializationData& SubobjectData = SerializationData->Subobjects[i];
200   Вызывает CachedSubobjectMetaData.Add( MakeShared<Internal::FSnapshotSubobjectMetaDataWriter>( WorldData.SerializedObjectReferences[SubobjectData.ObjectPathIndex], i, WorldData, SerializationDataGetter_ReadOnly, SerializationDataGetter_ReadWrite ) )
```

<a id="sym-883295"></a>

## UE::LevelSnapshots::Private::FCustomSerializationDataWriter::FCustomSerializationDataWriter::__anon1790c6410102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.cpp, строка 194 · function

```
const FCustomSerializationData * UE::LevelSnapshots::Private::FCustomSerializationDataWriter::FCustomSerializationDataWriter::__anon1790c6410102()
```

Лямбда AST · строки 194–194

```
194 Захват лямбды — [this]
194 Возвращает SerializationDataGetter_ReadWrite.Execute()
```

<a id="sym-883296"></a>

## UE::LevelSnapshots::Private::FCustomSerializationDataWriter::WriteObjectAnnotation

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.cpp, строка 212 · function

```
void UE::LevelSnapshots::Private::FCustomSerializationDataWriter::WriteObjectAnnotation(const FObjectAnnotator & Writer)
```

Границы Ctags · строки 212–231

```
214 Если (Writer.IsBound())
216   Если (WorldData_ReadOnly.SnapshotVersionInfo.GetSnapshotCustomVersion() >= FSnapshotCustomVersion::CustomSubobjectSoftObjectPathRefactor)
218     Объявляет — FMemoryWriter MemoryWriter(SerializationDataGetter_ReadWrite.Execute()->RootAnnotationData, true);
219     Объявляет — CustomSerialization::FSaveCustomObjectProxyArchive RootArchive(MemoryWriter, WorldData_ReadWrite.SerializedObjectReferences);
220     Вызывает WorldData_ReadOnly.SnapshotVersionInfo.ApplyToArchive(RootArchive)
221     Вызывает Writer.Execute(RootArchive)
223   Иначе
225     Объявляет — FMemoryWriter MemoryWriter(SerializationDataGetter_ReadWrite.Execute()->RootAnnotationData, true);
226     Объявляет — FObjectAndNameAsStringProxyArchive RootArchive(MemoryWriter, false);
227     Вызывает WorldData_ReadOnly.SnapshotVersionInfo.ApplyToArchive(RootArchive)
228     Вызывает Writer.Execute(RootArchive)
```

<a id="sym-883297"></a>

## UE::LevelSnapshots::Private::FCustomSerializationDataWriter::AddSubobjectSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.cpp, строка 233 · function

```
int32 UE::LevelSnapshots::Private::FCustomSerializationDataWriter::AddSubobjectSnapshot(UObject * Subobject)
```

Границы Ctags · строки 233–275

```
235 Если (!ensure(Subobject) || !ensure(Subobject->IsIn(SerializedObject)))
237   Объявляет — const FString SubobjectPath = Subobject ? Subobject->GetPathName() : FString("None");
238   Объявляет — const FString SerializedObjectPath = SerializedObject ? SerializedObject->GetPathName() : FString("None");
239   Вызывает UE_LOGF(LogLevelSnapshots, Error, "%ls is not in %ls!", *SubobjectPath, *SerializedObjectPath)
240   Возвращает INDEX_NONE
243 Объявляет — FCustomSerializationData* SerializationData = SerializationDataGetter_ReadWrite.Execute();
245 Объявляет — const int32 ObjectIndex = WorldData_ReadWrite.SerializedObjectReferences.Find(Subobject);
246 Объявляет — const int32 ExistingSubobjectIndex = SerializationData->Subobjects.FindLastByPredicate([ObjectIndex](const FCustomSubbjectSerializationData& Data) { return Data.ObjectPathIndex == ObjectIndex; });
251 Если (!ensure(ObjectIndex == INDEX_NONE))
253   Вызывает UE_LOGF(LogLevelSnapshots, Error, "You tried to register an object (%ls) which was already found by standard Level Snapshot serialisation. Is your subobject referenced by an property with a CPF_Edit flag?", *Subobject->GetPathName())
254   Возвращает ExistingSubobjectIndex
256 Если (!ensure(ExistingSubobjectIndex == INDEX_NONE))
258   Вызывает UE_LOGF(LogLevelSnapshots, Error, "You tried to register the same subobject (%ls) twice.", *Subobject->GetPathName())
259   Возвращает ExistingSubobjectIndex
262 Объявляет — FCustomSubbjectSerializationData SubobjectData;
263 Записывает в SubobjectData.ObjectPathIndex значение AddObjectDependency(WorldData_ReadWrite, Subobject, false)
264 Записывает в SubobjectData.ClassIndex значение AddClassArchetype(WorldData_ReadWrite, Subobject)
265 Объявляет — const int32 SubobjectIndex = SerializationData->Subobjects.Emplace( MoveTemp(SubobjectData) // Not profiled );
269 Вызывает FTakeWorldObjectSnapshotArchive::TakeSnapshot(SerializationData->Subobjects[SubobjectIndex], WorldData_ReadWrite, Subobject)
271 Вызывает CachedSubobjectMetaData.Add(MakeShared<Internal::FSnapshotSubobjectMetaDataWriter>(Subobject, SubobjectIndex, WorldData_ReadWrite, SerializationDataGetter_ReadOnly, SerializationDataGetter_ReadWrite))
273 Вызывает TakeSnapshotForSubobject(Subobject, WorldData_ReadWrite)
274 Возвращает SubobjectIndex
```

<a id="sym-883298"></a>

## UE::LevelSnapshots::Private::FCustomSerializationDataWriter::AddSubobjectSnapshot::__anon1790c6410202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.cpp, строка 247 · function

```
UE::LevelSnapshots::Private::FCustomSerializationDataWriter::AddSubobjectSnapshot::__anon1790c6410202(const FCustomSubbjectSerializationData& Data)
```

Лямбда AST · строки 247–249

```
246 Захват лямбды — [ObjectIndex]
248 Возвращает Data.ObjectPathIndex == ObjectIndex
```

<a id="sym-883299"></a>

## UE::LevelSnapshots::Private::DECLARE_DELEGATE_RetVal

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.h, строка 11 · prototype

```
UE::LevelSnapshots::Private::DECLARE_DELEGATE_RetVal(const FCustomSerializationData *,FCustomSerializationDataGetter_ReadOnly)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (const FCustomSerializationData *,FCustomSerializationDataGetter_ReadOnly). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-883300"></a>

## UE::LevelSnapshots::Private::DECLARE_DELEGATE_RetVal

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.h, строка 12 · prototype

```
UE::LevelSnapshots::Private::DECLARE_DELEGATE_RetVal(FCustomSerializationData *,FCustomSerializationDataGetter_ReadWrite)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FCustomSerializationData *,FCustomSerializationDataGetter_ReadWrite). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-883301"></a>

## UE::LevelSnapshots::Private::FCustomSerializationDataReader::FCustomSerializationDataReader

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.h, строка 18 · prototype

```
UE::LevelSnapshots::Private::FCustomSerializationDataReader::FCustomSerializationDataReader(FCustomSerializationDataGetter_ReadOnly SerializationDataGetter,const FWorldSnapshotData & ConstWorldData)
```

[Разбор связанной реализации](symbols-0884.md#sym-883287)

<a id="sym-883302"></a>

## UE::LevelSnapshots::Private::FCustomSerializationDataReader::WriteObjectAnnotation

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.h, строка 20 · prototype

```
void UE::LevelSnapshots::Private::FCustomSerializationDataReader::WriteObjectAnnotation(const FObjectAnnotator & Writer)
```

[Разбор связанной реализации](symbols-0884.md#sym-883288)

<a id="sym-883303"></a>

## UE::LevelSnapshots::Private::FCustomSerializationDataReader::ReadObjectAnnotation

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.h, строка 21 · prototype

```
void UE::LevelSnapshots::Private::FCustomSerializationDataReader::ReadObjectAnnotation(const FObjectAnnotator & Reader) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883289)

<a id="sym-883304"></a>

## UE::LevelSnapshots::Private::FCustomSerializationDataReader::AddSubobjectSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.h, строка 22 · prototype

```
int32 UE::LevelSnapshots::Private::FCustomSerializationDataReader::AddSubobjectSnapshot(UObject * Subobject)
```

[Разбор связанной реализации](symbols-0884.md#sym-883290)

<a id="sym-883305"></a>

## UE::LevelSnapshots::Private::FCustomSerializationDataReader::GetSubobjectMetaData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.h, строка 23 · prototype

```
TSharedPtr<ISnapshotSubobjectMetaData> UE::LevelSnapshots::Private::FCustomSerializationDataReader::GetSubobjectMetaData(int32 Index)
```

Реализация для этой записи пока не установлена.

<a id="sym-883306"></a>

## UE::LevelSnapshots::Private::FCustomSerializationDataReader::GetSubobjectMetaData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.h, строка 24 · prototype

```
const TSharedPtr<ISnapshotSubobjectMetaData> UE::LevelSnapshots::Private::FCustomSerializationDataReader::GetSubobjectMetaData(int32 Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-883307"></a>

## UE::LevelSnapshots::Private::FCustomSerializationDataReader::GetNumSubobjects

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.h, строка 25 · prototype

```
int32 UE::LevelSnapshots::Private::FCustomSerializationDataReader::GetNumSubobjects() const
```

[Разбор связанной реализации](symbols-0884.md#sym-883293)

<a id="sym-883308"></a>

## UE::LevelSnapshots::Private::FCustomSerializationDataWriter::FCustomSerializationDataWriter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.h, строка 43 · prototype

```
UE::LevelSnapshots::Private::FCustomSerializationDataWriter::FCustomSerializationDataWriter(FCustomSerializationDataGetter_ReadWrite SerializationDataGetter,FWorldSnapshotData & WorldData,UObject * SerializedObject)
```

[Разбор связанной реализации](symbols-0884.md#sym-883294)

<a id="sym-883309"></a>

## UE::LevelSnapshots::Private::FCustomSerializationDataWriter::WriteObjectAnnotation

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.h, строка 45 · prototype

```
void UE::LevelSnapshots::Private::FCustomSerializationDataWriter::WriteObjectAnnotation(const FObjectAnnotator & Writer)
```

[Разбор связанной реализации](symbols-0884.md#sym-883296)

<a id="sym-883310"></a>

## UE::LevelSnapshots::Private::FCustomSerializationDataWriter::AddSubobjectSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/CustomSerialization/CustomSerializationDataManager.h, строка 46 · prototype

```
int32 UE::LevelSnapshots::Private::FCustomSerializationDataWriter::AddSubobjectSnapshot(UObject * Subobject)
```

[Разбор связанной реализации](symbols-0884.md#sym-883297)

<a id="sym-883311"></a>

## UE::LevelSnapshots::Private::PopulateActorHash

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/ActorHashUtil.cpp, строка 16 · function

```
void UE::LevelSnapshots::Private::PopulateActorHash(FActorSnapshotHash & ActorData,AActor * WorldActor)
```

Границы Ctags · строки 16–48

```
18 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(PopulateActorHash)
25 Если (GHashSettings.bCanUseCRC)
27   Объявляет — const double StartTime = FPlatformTime::Seconds();
30   Объявляет — FArchiveComputeFullCrc32 CrcArchive;
31   Вызывает SerializeObjectState::SerializeWithSubobjects(CrcArchive, WorldActor)
32   Записывает в ActorData.Crc32DataLength значение CrcArchive.GetSerializedData().Num()
33   Записывает в ActorData.Crc32 значение CrcArchive.GetCrc32()
34   Записывает в ActorData.MicroSecondsForCrc значение FPlatformTime::Seconds() - StartTime
37 Если (GHashSettings.bCanUseMD5)
39   Объявляет — const double StartTime = FPlatformTime::Seconds();
42   Объявляет — FArchiveComputeFullMD5 MD5Archive;
43   Вызывает SerializeObjectState::SerializeWithSubobjects(MD5Archive, WorldActor)
44   Записывает в ActorData.MD5DataLength значение MD5Archive.GetSerializedData().Num()
45   Записывает в ActorData.MD5 значение MD5Archive.GetMD5()
46   Записывает в ActorData.MicroSecondsForMD5 значение FPlatformTime::Seconds() - StartTime
```

<a id="sym-883312"></a>

## UE::LevelSnapshots::Private::Internal::GetCRC32Algorithm

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/ActorHashUtil.cpp, строка 59 · function

```
EHashAlgorithm UE::LevelSnapshots::Private::Internal::GetCRC32Algorithm(const FActorSnapshotHash & ActorData)
```

AST · строки 59–62

```
61 Возвращает ActorData.HasCrc32() ? EHashAlgorithm::CRC32 : EHashAlgorithm::None
```

<a id="sym-883313"></a>

## UE::LevelSnapshots::Private::Internal::GetMD5Algorithm

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/ActorHashUtil.cpp, строка 63 · function

```
EHashAlgorithm UE::LevelSnapshots::Private::Internal::GetMD5Algorithm(const FActorSnapshotHash & ActorData)
```

AST · строки 63–66

```
65 Возвращает ActorData.HasMD5() ? EHashAlgorithm::MD5 : EHashAlgorithm::None
```

<a id="sym-883314"></a>

## UE::LevelSnapshots::Private::Internal::GetFastestAlgorithm

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/ActorHashUtil.cpp, строка 67 · function

```
EHashAlgorithm UE::LevelSnapshots::Private::Internal::GetFastestAlgorithm(const FActorSnapshotHash & ActorData)
```

AST · строки 67–74

```
69 Объявляет — const bool bCrcIsFaster = ActorData.MicroSecondsForCrc < ActorData.MicroSecondsForMD5;
70 Возвращает bCrcIsFaster ? ActorData.HasCrc32() ? EHashAlgorithm::CRC32 : GetMD5Algorithm(ActorData) : ActorData.HasMD5() ? EHashAlgorithm::MD5 : GetCRC32Algorithm(ActorData)
```

<a id="sym-883315"></a>

## UE::LevelSnapshots::Private::Internal::DetermineHashAlgorithm

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/ActorHashUtil.cpp, строка 77 · function

```
EHashAlgorithm UE::LevelSnapshots::Private::Internal::DetermineHashAlgorithm(const FActorSnapshotHash & ActorData)
```

AST · строки 77–95

```
79 Если (!GHashSettings.bUseHashForLoading)
81   Возвращает EHashAlgorithm::None
84 Выбор ветви — switch (GHashSettings.SnapshotDiffAlgorithm)
86   Ветка EHashAlgorithmChooseBehavior::UseCrc32
87     Возвращает GetCRC32Algorithm(ActorData)
88   Ветка EHashAlgorithmChooseBehavior::UseMD5
89     Возвращает GetMD5Algorithm(ActorData)
91   Ветка EHashAlgorithmChooseBehavior::UseFastest
92   Ветка default
93     Возвращает GetFastestAlgorithm(ActorData)
```

<a id="sym-883316"></a>

## UE::LevelSnapshots::Private::HasMatchingHash

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/ActorHashUtil.cpp, строка 98 · function

```
bool UE::LevelSnapshots::Private::HasMatchingHash(const FActorSnapshotHash & ActorData,AActor * WorldActor)
```

Границы Ctags · строки 98–126

```
100 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(HasMatchingHash)
102 Выбор ветви — switch (Internal::DetermineHashAlgorithm(ActorData))
104   Ветка Internal::EHashAlgorithm::CRC32
105     Если (ActorData.MicroSecondsForCrc < GHashSettings.HashCutoffSeconds)
107       Объявляет — FArchiveComputeFullCrc32 Archive;
108       Вызывает SerializeObjectState::SerializeWithSubobjects(Archive, WorldActor)
109       Возвращает ActorData.Crc32DataLength == Archive.GetSerializedData().Num() && Archive.GetSerializedData().Num() && ActorData.Crc32 == Archive.GetCrc32()
111     Возвращает false
113   Ветка Internal::EHashAlgorithm::MD5
114     Если (ActorData.MicroSecondsForCrc < GHashSettings.HashCutoffSeconds)
116       Объявляет — FArchiveComputeFullMD5 Archive;
117       Вызывает SerializeObjectState::SerializeWithSubobjects(Archive, WorldActor)
118       Возвращает ActorData.MD5DataLength == Archive.GetSerializedData().Num() && ActorData.MD5 == Archive.GetMD5()
120     Возвращает false
122   Ветка Internal::EHashAlgorithm::None
123   Ветка default
124     Возвращает false
```

<a id="sym-883317"></a>

## UE::LevelSnapshots::Private::PopulateActorHash

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/ActorHashUtil.h, строка 22 · prototype

```
void UE::LevelSnapshots::Private::PopulateActorHash(FActorSnapshotHash & HashData,AActor * WorldActor)
```

[Разбор связанной реализации](symbols-0884.md#sym-883311)

Комментарий исходника

```
Computes and populates hash data for actor.
```

<a id="sym-883318"></a>

## UE::LevelSnapshots::Private::HasMatchingHash

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/ActorHashUtil.h, строка 28 · prototype

```
bool UE::LevelSnapshots::Private::HasMatchingHash(const FActorSnapshotHash & ActorData,AActor * WorldActor)
```

[Разбор связанной реализации](symbols-0884.md#sym-883316)

Комментарий исходника

```
Computes hash for actor and compares it to saved data.
@return Whether the computed hash matches the saved hash.
```

<a id="sym-883319"></a>

## FActorSnapshotHash::Serialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/ActorSnapshotHash.cpp, строка 7 · function

```
bool FActorSnapshotHash::Serialize(FArchive & Archive)
```

AST · строки 7–25

```
9 Объявляет — using namespace UE::LevelSnapshots;
10 Вызывает Archive.UsingCustomVersion(FSnapshotCustomVersion::GUID)
12 Если (Archive.CustomVer(FSnapshotCustomVersion::GUID) >= FSnapshotCustomVersion::FixActorHashSerialize)
14   Операция — Archive << MicroSecondsForCrc
15   Операция — Archive << MicroSecondsForMD5
16   Операция — Archive << Crc32DataLength
17   Операция — Archive << MD5DataLength
18   Операция — Archive << Crc32
19   Операция — Archive << MD5
20   Возвращает true
24 Возвращает false
```

<a id="sym-883320"></a>

## FArchiveHashBase::FArchiveHashBase

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.cpp, строка 7 · function

```
FArchiveHashBase::FArchiveHashBase()
```

AST · строки 7–11

```
9 Записывает в ArIgnoreOuterRef значение true
10 Вызывает SetIsSaving(true)
```

<a id="sym-883321"></a>

## FArchiveHashBase::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.cpp, строка 13 · function

```
FArchive & FArchiveHashBase::operator <<(FName & Name)
```

Границы Ctags · строки 13–18

```
15 Объявляет — FString SavedString(Name.ToString());
16 Операция — *this << SavedString
17 Возвращает *this
```

<a id="sym-883322"></a>

## FArchiveComputeFullMD5::GetMD5

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.cpp, строка 20 · function

```
FMD5Hash FArchiveComputeFullMD5::GetMD5()
```

AST · строки 20–27

```
22 Объявляет — FMD5 Hasher;
23 Вызывает Hasher.Update(SerializedData.GetData(), SerializedData.Num())
24 Объявляет — FMD5Hash Result;
25 Вызывает Result.Set(Hasher)
26 Возвращает Result
```

<a id="sym-883323"></a>

## FArchiveComputeFullMD5::Serialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.cpp, строка 29 · function

```
void FArchiveComputeFullMD5::Serialize(void * Data,int64 Length)
```

Передаёт управление Writer.Serialize с аргументами Data, Length. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Writer.Serialize(Data, Length)
```

<a id="sym-883324"></a>

## FArchiveComputeIncrementalMD5::GetMD5

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.cpp, строка 34 · function

```
FMD5Hash FArchiveComputeIncrementalMD5::GetMD5()
```

AST · строки 34–39

```
36 Объявляет — FMD5Hash Result;
37 Вызывает Result.Set(HashBuilder)
38 Возвращает Result
```

<a id="sym-883325"></a>

## FArchiveComputeIncrementalMD5::Serialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.cpp, строка 41 · function

```
void FArchiveComputeIncrementalMD5::Serialize(void * Data,int64 Length)
```

AST · строки 41–44

```
43 Вызывает HashBuilder.Update(static_cast<uint8*>(Data), Length)
```

<a id="sym-883326"></a>

## FArchiveComputeFullCrc32::GetCrc32

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.cpp, строка 46 · function

```
uint32 FArchiveComputeFullCrc32::GetCrc32() const
```

AST · строки 46–49

```
48 Возвращает FCrc::MemCrc32(SerializedData.GetData(), SerializedData.Num(), CRC)
```

<a id="sym-883327"></a>

## FArchiveComputeFullCrc32::Serialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.cpp, строка 51 · function

```
void FArchiveComputeFullCrc32::Serialize(void * Data,int64 Length)
```

Передаёт управление Writer.Serialize с аргументами Data, Length. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает Writer.Serialize(Data, Length)
```

<a id="sym-883328"></a>

## FArchiveComputeIncrementalCrc32::GetCrc32

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.cpp, строка 56 · function

```
uint32 FArchiveComputeIncrementalCrc32::GetCrc32() const
```

AST · строки 56–59

```
58 Возвращает CRC
```

<a id="sym-883329"></a>

## FArchiveComputeIncrementalCrc32::Serialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.cpp, строка 61 · function

```
void FArchiveComputeIncrementalCrc32::Serialize(void * Data,int64 Length)
```

AST · строки 61–64

```
63 Записывает в CRC значение FCrc::MemCrc32(Data, Length, CRC)
```

<a id="sym-883330"></a>

## FArchiveHashBase::FArchiveHashBase

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.h, строка 15 · prototype

```
FArchiveHashBase::FArchiveHashBase()
```

[Разбор связанной реализации](symbols-0884.md#sym-883320)

<a id="sym-883331"></a>

## FArchiveHashBase::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.h, строка 18 · prototype

```
FArchive & FArchiveHashBase::operator <<(class FName & Name)
```

[Разбор связанной реализации](symbols-0884.md#sym-883321)

Комментарий исходника

```
~ Begin FArchive Interface
```

<a id="sym-883332"></a>

## FArchiveComputeFullMD5::FArchiveComputeFullMD5

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.h, строка 32 · function

```
FArchiveComputeFullMD5::FArchiveComputeFullMD5()
```

AST · строки 32–35

```
33 Инициализирует — : FArchiveHashBase() , Writer(SerializedData)
35 Пустое тело функции.
```

<a id="sym-883333"></a>

## FArchiveComputeFullMD5::GetMD5

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.h, строка 37 · prototype

```
FMD5Hash FArchiveComputeFullMD5::GetMD5()
```

[Разбор связанной реализации](symbols-0884.md#sym-883322)

<a id="sym-883334"></a>

## FArchiveComputeFullMD5::GetSerializedData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.h, строка 38 · function

```
const TArray<uint8> & FArchiveComputeFullMD5::GetSerializedData() const
```

Границы Ctags · строки 38–38

```
38 Возвращает SerializedData
```

<a id="sym-883335"></a>

## FArchiveComputeFullMD5::Serialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.h, строка 41 · prototype

```
void FArchiveComputeFullMD5::Serialize(void * Data,int64 Length)
```

[Разбор связанной реализации](symbols-0884.md#sym-883323)

Комментарий исходника

```
~ Begin FArchive Interface
```

<a id="sym-883336"></a>

## FArchiveComputeFullMD5::GetArchiveName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.h, строка 42 · function

```
FString FArchiveComputeFullMD5::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FArchiveComputeFullMD5". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает TEXT("FArchiveComputeFullMD5")
```

<a id="sym-883337"></a>

## FArchiveComputeIncrementalMD5::GetMD5

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.h, строка 61 · prototype

```
FMD5Hash FArchiveComputeIncrementalMD5::GetMD5()
```

[Разбор связанной реализации](symbols-0884.md#sym-883324)

<a id="sym-883338"></a>

## FArchiveComputeIncrementalMD5::Serialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.h, строка 64 · prototype

```
void FArchiveComputeIncrementalMD5::Serialize(void * Data,int64 Length)
```

[Разбор связанной реализации](symbols-0884.md#sym-883325)

Комментарий исходника

```
~ Begin FArchive Interface
```

<a id="sym-883339"></a>

## FArchiveComputeIncrementalMD5::GetArchiveName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.h, строка 65 · function

```
FString FArchiveComputeIncrementalMD5::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FArchiveComputeIncrementalMD5". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает TEXT("FArchiveComputeIncrementalMD5")
```

<a id="sym-883340"></a>

## FArchiveComputeFullCrc32::FArchiveComputeFullCrc32

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.h, строка 100 · function

```
FArchiveComputeFullCrc32::FArchiveComputeFullCrc32(uint32 CRC=0)
```

AST · строки 100–104

```
101 Инициализирует — : FArchiveHashBase() , Writer(SerializedData) , CRC(CRC)
104 Пустое тело функции.
```

<a id="sym-883341"></a>

## FArchiveComputeFullCrc32::GetCrc32

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.h, строка 106 · prototype

```
uint32 FArchiveComputeFullCrc32::GetCrc32() const
```

[Разбор связанной реализации](symbols-0884.md#sym-883326)

<a id="sym-883342"></a>

## FArchiveComputeFullCrc32::GetSerializedData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.h, строка 107 · function

```
const TArray<uint8> & FArchiveComputeFullCrc32::GetSerializedData() const
```

Границы Ctags · строки 107–107

```
107 Возвращает SerializedData
```

<a id="sym-883343"></a>

## FArchiveComputeFullCrc32::Serialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.h, строка 110 · prototype

```
void FArchiveComputeFullCrc32::Serialize(void * Data,int64 Length)
```

[Разбор связанной реализации](symbols-0884.md#sym-883327)

Комментарий исходника

```
~ Begin FArchive Interface
```

<a id="sym-883344"></a>

## FArchiveComputeFullCrc32::GetArchiveName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.h, строка 111 · function

```
FString FArchiveComputeFullCrc32::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FArchiveComputeFullCrc32". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает TEXT("FArchiveComputeFullCrc32")
```

<a id="sym-883345"></a>

## FArchiveComputeIncrementalCrc32::FArchiveComputeIncrementalCrc32

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.h, строка 134 · function

```
FArchiveComputeIncrementalCrc32::FArchiveComputeIncrementalCrc32(uint32 CRC=0)
```

AST · строки 134–137

```
135 Инициализирует — : FArchiveHashBase() , CRC(CRC)
137 Пустое тело функции.
```

<a id="sym-883346"></a>

## FArchiveComputeIncrementalCrc32::GetCrc32

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.h, строка 139 · prototype

```
uint32 FArchiveComputeIncrementalCrc32::GetCrc32() const
```

[Разбор связанной реализации](symbols-0884.md#sym-883328)

<a id="sym-883347"></a>

## FArchiveComputeIncrementalCrc32::Serialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.h, строка 142 · prototype

```
void FArchiveComputeIncrementalCrc32::Serialize(void * Data,int64 Length)
```

[Разбор связанной реализации](symbols-0884.md#sym-883329)

Комментарий исходника

```
~ Begin FArchive Interface
```

<a id="sym-883348"></a>

## FArchiveComputeIncrementalCrc32::GetArchiveName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/HashArchive.h, строка 143 · function

```
FString FArchiveComputeIncrementalCrc32::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FArchiveComputeIncrementalCrc32". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает TEXT("FArchiveComputeIncrementalCrc32")
```

<a id="sym-883349"></a>

## __anond0668a7c0111::FSubobjectArchive::FSubobjectArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/SerializeObjectState.cpp, строка 22 · function

```
__anond0668a7c0111::FSubobjectArchive::FSubobjectArchive(FArchive & Archive)
```

AST · строки 22–25

```
23 Инициализирует — : FArchiveProxy(Archive) , SerializedObject()
25 Пустое тело функции.
```

<a id="sym-883350"></a>

## __anond0668a7c0111::FSubobjectArchive::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/SerializeObjectState.cpp, строка 27 · function

```
FArchive & __anond0668a7c0111::FSubobjectArchive::operator <<(FObjectPtr & Object)
```

Границы Ctags · строки 27–31

```
29 Объявляет — UObject* UObject = Object.Get();
30 Возвращает HandleObject(UObject)
```

<a id="sym-883351"></a>

## __anond0668a7c0111::FSubobjectArchive::operator <<

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/SerializeObjectState.cpp, строка 33 · function

```
FArchive & __anond0668a7c0111::FSubobjectArchive::operator <<(UObject * & Object)
```

Возвращает результат HandleObject с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 33–36

```
35 Возвращает HandleObject(Object)
```

<a id="sym-883352"></a>

## __anond0668a7c0111::FSubobjectArchive::HandleObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/SerializeObjectState.cpp, строка 38 · function

```
FArchive & __anond0668a7c0111::FSubobjectArchive::HandleObject(UObject * & Object)
```

Границы Ctags · строки 38–49

```
40 Объявляет — FString UniqueName = GetPathNameSafe(Object);
41 Операция — *this << UniqueName
43 Если (Object && Object->IsIn(SerializedObject))
45   Вызывает ObjectsToSerialize.Enqueue(Object)
48 Возвращает *this
```

<a id="sym-883353"></a>

## __anond0668a7c0111::SerializeObjectStateInternal

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/SerializeObjectState.cpp, строка 52 · function

```
void __anond0668a7c0111::SerializeObjectStateInternal(FSubobjectArchive & Archive,UObject * Root)
```

AST · строки 52–69

```
54 Если (Root)
56   Объявляет — TSet<UObject*> SerializedObjects;
57   Вызывает Archive.ObjectsToSerialize.Enqueue(Root)
58   Цикл с условием — while (Archive.ObjectsToSerialize.Dequeue(Archive.SerializedObject))
60     Объявляет — bool bAlreadyProcessed = false;
61     Вызывает SerializedObjects.Add(Archive.SerializedObject, &bAlreadyProcessed)
63     Если (!bAlreadyProcessed)
65       Вызывает Archive.SerializedObject->Serialize(Archive)
```

<a id="sym-883354"></a>

## SerializeObjectState::SerializeWithSubobjects

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/SerializeObjectState.cpp, строка 72 · function

```
void SerializeObjectState::SerializeWithSubobjects(FArchive & Archive,UObject * Root)
```

AST · строки 72–76

```
74 Объявляет — FSubobjectArchive Proxy(Archive);
75 Вызывает SerializeObjectStateInternal(Proxy, Root)
```

<a id="sym-883355"></a>

## SerializeObjectState::SerializeWithSubobjects

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Hashing/SerializeObjectState.h, строка 13 · prototype

```
void SerializeObjectState::SerializeWithSubobjects(FArchive & Archive,UObject * Root)
```

[Разбор связанной реализации](symbols-0884.md#sym-883354)

Комментарий исходника

```
Serializes the object and all its subobjects.
```

<a id="sym-883356"></a>

## ULevelSnapshot::ApplySnapshotToWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 33 · function

```
void ULevelSnapshot::ApplySnapshotToWorld(UWorld * TargetWorld,const FPropertySelectionMap & SelectionSet)
```

AST с фрагментами · строки 33–63

```
35 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(ApplyToWorld)
36 Если (TargetWorld == nullptr || !ensure(IsInGameThread()))
38   Завершает вызов без значения
41 Вызывает UE_LOGF(LogLevelSnapshots, Log, "Applying snapshot %ls to world %ls. %ls", *GetPathName(), *TargetWorld->GetPathName(), *GenerateDebugLogInfo())
42 Вызывает UE_CLOGF(MapPath != FSoftObjectPath(TargetWorld), LogLevelSnapshots, Log, "Snapshot was taken for different world called '%ls'", *MapPath.ToString())
43 Операция — ON_SCOPE_EXIT { UE_LOGF(LogLevelSnapshots, Log, "Finished applying snapshot"); }
48 Вызывает EnsureWorldInitialised()
50 Объявляет — using namespace UE::LevelSnapshots;
51 Объявляет — using namespace UE::LevelSnapshots::Private;
52 Вызывает OnPreApplySnapshotDelegate.Broadcast()
53 Вызывает ApplyToWorld( SerializedData, Cache, TargetWorld, GetPackage(), SelectionSet, [this, &SelectionSet](){ FLevelSnapshotsModule::GetInternalModuleInstance().OnPreApplySnapshot({FApplySnapshotSharedParams{ *this, SelectionSet }}); }, [this, &SelectionSet](){ FLevelSnapshotsModule::GetInternalModuleInstance().OnPostApplySnapshot({ FApplySnapshotSharedParams{ *this, SelectionSet }}); } )
62 Вызывает OnPostApplySnapshotDelegate.Broadcast()
```

<a id="sym-883357"></a>

## ULevelSnapshot::ApplySnapshotToWorld::__anon3aa438930102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 59 · function

```
ULevelSnapshot::ApplySnapshotToWorld::__anon3aa438930102()
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — [this, &SelectionSet]
59 Вызывает FLevelSnapshotsModule::GetInternalModuleInstance().OnPreApplySnapshot({FApplySnapshotSharedParams{ *this, SelectionSet }})
```

<a id="sym-883358"></a>

## ULevelSnapshot::ApplySnapshotToWorld::__anon3aa438930202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 60 · function

```
ULevelSnapshot::ApplySnapshotToWorld::__anon3aa438930202()
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [this, &SelectionSet]
60 Вызывает FLevelSnapshotsModule::GetInternalModuleInstance().OnPostApplySnapshot({ FApplySnapshotSharedParams{ *this, SelectionSet }})
```

<a id="sym-883359"></a>

## ULevelSnapshot::SnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 65 · function

```
bool ULevelSnapshot::SnapshotWorld(UWorld * TargetWorld)
```

AST · строки 65–108

```
67 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(SnapshotWorld)
69 Если (!ensure(TargetWorld))
71   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Unable To Snapshot World as World was invalid")
72   Возвращает false
75 Если (TargetWorld->WorldType != EWorldType::Editor && TargetWorld->WorldType != EWorldType::EditorPreview)
78   Ветка препроцессора — #if WITH_EDITOR && !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
79     Если (TargetWorld->IsPlayInEditor())
81       Вызывает FMessageLog("PIE").Warning( NSLOCTEXT("LevelSnapshots", "IncompatibleWorlds", "Taking snapshots in PIE is an experimental feature. The snapshot will work in the same PIE session but may no longer work when you start a new PIE session.") )
86   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Level snapshots currently only support editors. Snapshots taken in other world types are experimental any may not function as expected.")
89 Объявляет — UE::LevelSnapshots::Private::FLevelSnapshotsModule& Module = UE::LevelSnapshots::Private::FLevelSnapshotsModule::GetInternalModuleInstance();
90 Если (!Module.CanTakeSnapshot({ this }))
92   Возвращает false
94 Вызывает Module.OnPreTakeSnapshot().Broadcast({ this, TargetWorld })
96 Записывает в MapPath значение TargetWorld
97 Записывает в CaptureTime значение FDateTime::UtcNow()
98 Записывает в SerializedData значение UE::LevelSnapshots::Private::SnapshotWorld(TargetWorld)
100 Вызывает RecreateSnapshotWorld()
101 Вызывает ClearCache()
102 Вызывает Cache.InitFor(SerializedData)
105 Вызывает Module.OnPostTakeSnapshot().Broadcast({ this, TargetWorld })
107 Возвращает true
```

<a id="sym-883360"></a>

## ULevelSnapshot::HasChangedSinceSnapshotWasTaken

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 110 · function

```
bool ULevelSnapshot::HasChangedSinceSnapshotWasTaken(AActor * WorldActor)
```

AST с фрагментами · строки 110–157

```
112 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(HasChangedSinceSnapshotWasTaken)
113 Объявляет — const FSoftObjectPath ActorPath(WorldActor);
115 Объявляет — FActorSnapshotData* SavedActorData = SerializedData.ActorData.Find(ActorPath);
116 Если (!SavedActorData)
118   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "No data found for actor %ls", *ActorPath.ToString())
119   Возвращает false
123 Если (!UE::LevelSnapshots::Restorability::IsActorDesirableForCapture(WorldActor))
125   Возвращает false
128 Объявляет — ECachedDiffResult& CachedDiffResult = CachedDiffedActors.FindOrAdd(WorldActor);
129 Если (CachedDiffResult != ECachedDiffResult::NotInitialized #if !WITH_EDITOR && bIsDiffCacheEnabled #endif )
135   Возвращает CachedDiffResult == ECachedDiffResult::HadChanges
138 Объявляет — const bool bHasChanged = [&]() { // Do not slow down old snapshots by computing hash if they had none saved const bool bHasHashInfo = SerializedData.SnapshotVersionInfo.GetSnapshotCustomVersion() >= UE::LevelSnapshots::FSnapshotCustomVersion::ActorHash; // If the object is already loaded, there is no point in wasting time and computing the hash const bool bNeedsHash = Cache.ActorCache.Find(WorldActor) == nullptr; if (!bHasHashInfo || !bNeedsHash || !UE::LevelSnapshots::Private::HasMatchingHash(SavedActorData->Hash, WorldActor)) { const TOptional<TNonNullPtr<AActor>> DeserializedActor = GetDeserializedActor(WorldActor); UE_CLOGF(!DeserializedActor, LogLevelSnapshots, Warning, "Failed to load snapshot actor %ls. Actor will not be restored.", *WorldActor->GetPathName()); return DeserializedActor && HasOriginalChangedPropertiesSinceSnapshotWasTaken(DeserializedActor.GetValue(), WorldActor); } return false; }();
155 Записывает в CachedDiffResult значение bHasChanged ? ECachedDiffResult::HadChanges : ECachedDiffResult::HadNoChanges
156 Возвращает bHasChanged
```

<a id="sym-883361"></a>

## ULevelSnapshot::HasChangedSinceSnapshotWasTaken::__anon3aa438930302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 139 · function

```
ULevelSnapshot::HasChangedSinceSnapshotWasTaken::__anon3aa438930302()
```

Лямбда AST · строки 139–153

```
138 Захват лямбды — [&]
141 Объявляет — const bool bHasHashInfo = SerializedData.SnapshotVersionInfo.GetSnapshotCustomVersion() >= UE::LevelSnapshots::FSnapshotCustomVersion::ActorHash;
143 Объявляет — const bool bNeedsHash = Cache.ActorCache.Find(WorldActor) == nullptr;
145 Если (!bHasHashInfo || !bNeedsHash || !UE::LevelSnapshots::Private::HasMatchingHash(SavedActorData->Hash, WorldActor))
147   Объявляет — const TOptional<TNonNullPtr<AActor>> DeserializedActor = GetDeserializedActor(WorldActor);
148   Вызывает UE_CLOGF(!DeserializedActor, LogLevelSnapshots, Warning, "Failed to load snapshot actor %ls. Actor will not be restored.", *WorldActor->GetPathName())
149   Возвращает DeserializedActor && HasOriginalChangedPropertiesSinceSnapshotWasTaken(DeserializedActor.GetValue(), WorldActor)
152 Возвращает false
```

<a id="sym-883362"></a>

## ULevelSnapshot::HasOriginalChangedPropertiesSinceSnapshotWasTaken

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 159 · function

```
bool ULevelSnapshot::HasOriginalChangedPropertiesSinceSnapshotWasTaken(AActor * SnapshotActor,AActor * WorldActor)
```

Возвращает результат UE::LevelSnapshots::Private::HasOriginalChangedPropertiesSinceSnapshotWasTaken с аргументами this, SnapshotActor, WorldActor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает UE::LevelSnapshots::Private::HasOriginalChangedPropertiesSinceSnapshotWasTaken(this, SnapshotActor, WorldActor)
```

<a id="sym-883363"></a>

## ULevelSnapshot::GetActorLabel

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 164 · function

```
FString ULevelSnapshot::GetActorLabel(const FSoftObjectPath & OriginalActorPath) const
```

AST · строки 164–175

```
166 Ветка препроцессора — #if WITH_EDITORONLY_DATA
167   Объявляет — const FActorSnapshotData* SerializedActor = SerializedData.ActorData.Find(OriginalActorPath);
168   Если (SerializedActor && !SerializedActor->ActorLabel.IsEmpty())
170     Возвращает SerializedActor->ActorLabel
174 Возвращает UE::LevelSnapshots::Private::ExtractLastSubobjectName(OriginalActorPath)
```

<a id="sym-883364"></a>

## ULevelSnapshot::GetDeserializedActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 177 · function

```
TOptional<TNonNullPtr<AActor>> ULevelSnapshot::GetDeserializedActor(const FSoftObjectPath & OriginalActorPath)
```

AST · строки 177–181

```
179 Вызывает EnsureWorldInitialised()
180 Возвращает UE::LevelSnapshots::Private::GetDeserializedActor(OriginalActorPath, SerializedData, Cache, GetPackage())
```

<a id="sym-883365"></a>

## ULevelSnapshot::GetActorClass

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 183 · function

```
TOptional<TNonNullPtr<UClass>> ULevelSnapshot::GetActorClass(const FSoftObjectPath & OriginalActorPath)
```

Возвращает результат UE::LevelSnapshots::Private::GetActorClass с аргументами OriginalActorPath, SerializedData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает UE::LevelSnapshots::Private::GetActorClass(OriginalActorPath, SerializedData)
```

<a id="sym-883366"></a>

## ULevelSnapshot::GetNumSavedActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 188 · function

```
int32 ULevelSnapshot::GetNumSavedActors() const
```

Возвращает результат SerializedData.ActorData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает SerializedData.ActorData.Num()
```

<a id="sym-883367"></a>

## UE::LevelSnapshots::Private::Internal::ConditionalBreakOnActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 195 · function

```
void UE::LevelSnapshots::Private::Internal::ConditionalBreakOnActor(const FString & NameToSearchFor,const FSoftObjectPath & ActorPath)
```

AST · строки 195–201

```
197 Если (!NameToSearchFor.IsEmpty() && ActorPath.ToString().Contains(NameToSearchFor))
199   Вызывает UE_DEBUG_BREAK()
```

<a id="sym-883368"></a>

## ULevelSnapshot::DiffWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 204 · function

```
void ULevelSnapshot::DiffWorld(UWorld * World,FActorPathConsumer HandleMatchedActor,FActorPathConsumer HandleRemovedActor,FActorConsumer HandleAddedActor)
```

AST · строки 204–207

```
206 Вызывает DiffWorld(World, FActorConsumer::CreateLambda([&HandleMatchedActor](AActor* Actor){ HandleMatchedActor.Execute(Actor); }), HandleRemovedActor, HandleAddedActor)
```

<a id="sym-883369"></a>

## ULevelSnapshot::DiffWorld::__anon3aa438930402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 206 · function

```
ULevelSnapshot::DiffWorld::__anon3aa438930402(AActor* Actor)
```

Лямбда AST · строки 206–206

```
206 Захват лямбды — [&HandleMatchedActor]
206 Вызывает HandleMatchedActor.Execute(Actor)
```

<a id="sym-883370"></a>

## ULevelSnapshot::DiffWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 209 · function

```
void ULevelSnapshot::DiffWorld(UWorld * World,FActorConsumer HandleMatchedActor,FActorPathConsumer HandleRemovedActor,FActorConsumer HandleAddedActor)
```

AST с фрагментами · строки 209–330

```
211 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(DiffWorld)
213 Если (!ensure(World && HandleMatchedActor.IsBound() && HandleRemovedActor.IsBound() && HandleAddedActor.IsBound()))
215   Завершает вызов без значения
217 Вызывает UE_LOGF(LogLevelSnapshots, Log, "Diffing snapshot %ls in world %ls. %ls", *GetPathName(), *World->GetPathName(), *GenerateDebugLogInfo())
218 Операция — ON_SCOPE_EXIT { UE_LOGF(LogLevelSnapshots, Log, "Finished diffing snapshot"); }
223 Объявляет — const FString DebugActorName = UE::LevelSnapshots::ConsoleVariables::CVarBreakOnDiffMatchedActor.GetValueOnAnyThread();
226 Объявляет — TSet<AActor*> AllActors;
227 Объявляет — TSet<FSoftObjectPath> LoadedLevels;
229 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(DiffWorld_FindAllActors)
232 Объявляет — const int32 NumActorsInWorld = Algo::Accumulate(World->GetLevels(), 0, [](int64 Size, const ULevel* Level){ return Size + Level->Actors.Num(); });
233 Вызывает AllActors.Reserve(NumActorsInWorld)
234 Перебор — for (ULevel* Level : World->GetLevels())
236   Вызывает LoadedLevels.Add(UE::LevelSnapshots::Private::ExtractPathWithoutSubobjects(Level))
238   Перебор — for (AActor* ActorInLevel : Level->Actors)
240     Вызывает AllActors.Add(ActorInLevel)
243     Если (!IsValid(ActorInLevel))
245       Переходит к следующей итерации — continue;
248     Объявляет — FText ExclusionReason;
249     Вызывает UE::LevelSnapshots::Private::Internal::ConditionalBreakOnActor(DebugActorName, ActorInLevel)
250     Если (!SerializedData.HasMatchingSavedActor(ActorInLevel) && UE::LevelSnapshots::Restorability::ShouldConsiderNewActorForRemoval(ActorInLevel, &ExclusionReason))
252       Вызывает HandleAddedActor.Execute(ActorInLevel)
254     Иначе
256       Вызывает UE_CLOGF(!ExclusionReason.IsEmpty(), LogLevelSnapshots, Warning, "Actor %ls was not considered for removal. Reason: %ls", *ActorInLevel->GetPathName(), *ExclusionReason.ToString())
266 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(DiffWorld_IteratorAllActors)
267 Объявляет — ULevelSnapshotsSettings* Settings = GetMutableDefault<ULevelSnapshotsSettings>();
269 Объявляет — const bool bShouldLogDiffWorldTimes = UE::LevelSnapshots::ConsoleVariables::CVarLogTimeDiffingMatchedActors.GetValueOnAnyThread();
270 Объявляет — FConditionalSortedScopedLog SortedItems(bShouldLogDiffWorldTimes);
272 Вызывает SerializedData.ForEachOriginalActor([this, World, &HandleMatchedActor, &HandleRemovedActor, &HandleAddedActor, &AllActors, &LoadedLevels, Settings, &DebugActorName, &SortedItems](const FSoftObjectPath& OriginalActorPath, const FActorSnapshotData& SavedData) { const FSoftObjectPath LevelPath = OriginalActorPath.GetAssetPathString(); if (!LoadedLevels.Contains(LevelPath)) { UE_LOGF(LogLevelSnapshots, Log, "Skipping actor %ls because level %ls is not loaded or does not exist (see Levels window).", *OriginalActorPath.ToString(), *LevelPath.ToString()); return; } const FSoftClassPath ClassPath = UE::LevelSnapshots::Private::GetClass(SavedData, SerializedData); UClass* const ActorClass = ClassPath.TryLoadClass<AActor>(); if (!ActorClass) { UE_LOGF(LogLevel, Warning, "Cannot find class %ls. Saved actor %ls will not be restored.", *ClassPath.ToString(), *OriginalActorPath.ToString()); return; } AActor* ResolvedActor = Cast<AActor>(OriginalActorPath.ResolveObject()); // OriginalActorPath may still resolve to a live actor if it was just removed. We need to check the ULevel::Actors to see whether it was removed. const bool bWasRemovedFromWorld = ResolvedActor == nullptr || !AllActors.Contains(Cast<AActor>(ResolvedActor)); if (bWasRemovedFromWorld) { FText ExclusionReason; auto GetDeserializedActorFunc = [this, &OriginalActorPath](){ return GetDeserializedActor(OriginalActorPath); }; const UE::LevelSnapshots::FCanRecreateActorParams Params{ World, ActorClass, OriginalActorPath, SavedData.SerializedActorData.GetObjectFlags(), SerializedData, GetDeserializedActorFunc }; if (UE::LevelSnapshots::Restorability::ShouldConsiderRemovedActorForRecreation(Params, &ExclusionReason)) { HandleRemovedActor.Execute(OriginalActorPath); } UE_CLOGF(!ExclusionReason.IsEmpty(), LogLevelSnapshots, Warning, "Actor %ls was not considered for recreation. Reason: %ls", *OriginalActorPath.ToString(), *ExclusionReason.ToString()); return; } if (Settings->SkippedClasses.SkippedClasses.Contains(ActorClass)) { return; } FText ExclusionReason; // Possible scenario: Right-click actor > Replace Selected Actors with; deletes the original and replaces it with new actor. if (ResolvedActor->GetClass() != ActorClass) { HandleRemovedActor.Execute(OriginalActorPath); HandleAddedActor.Execute(Cast<AActor>(ResolvedActor)); } else if (UE::LevelSnapshots::Restorability::ShouldConsiderMatchedActorForRestoration({ *ResolvedActor, SerializedData }, &ExclusionReason)) { const FScopedLogItem Log = SortedItems.AddScopedLogItem(OriginalActorPath.ToString()); UE::LevelSnapshots::Private::Internal::ConditionalBreakOnActor(DebugActorName, OriginalActorPath); SCOPED_SNAPSHOT_CORE_TRACE(HandleMatchedActor) UE_LOGF(LogLevelSnapshots, VeryVerbose, "Matched actor %ls", *OriginalActorPath.ToString()); HandleMatchedActor.Execute(Cast<AActor>(ResolvedActor)); } UE_CLOGF(!ExclusionReason.IsEmpty(), LogLevelSnapshots, Warning, "Actor %ls was skipped for modification. Reason: %ls", *OriginalActorPath.ToString(), *ExclusionReason.ToString()); })
```

<a id="sym-883371"></a>

## ULevelSnapshot::DiffWorld::__anon3aa438930502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 232 · function

```
ULevelSnapshot::DiffWorld::__anon3aa438930502(int64 Size, const ULevel* Level)
```

Лямбда AST · строки 232–232

```
232 Захват лямбды — []
232 Возвращает Size + Level->Actors.Num()
```

<a id="sym-883372"></a>

## ULevelSnapshot::DiffWorld::__anon3aa438930602

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 273 · function

```
ULevelSnapshot::DiffWorld::__anon3aa438930602(const FSoftObjectPath& OriginalActorPath, const FActorSnapshotData& SavedData)
```

Лямбда AST с фрагментами · строки 273–328

```
272 Захват лямбды — [this, World, &HandleMatchedActor, &HandleRemovedActor, &HandleAddedActor, &AllActors, &LoadedLevels, Settings, &DebugActorName, &SortedItems]
274 Объявляет — const FSoftObjectPath LevelPath = OriginalActorPath.GetAssetPathString();
275 Если (!LoadedLevels.Contains(LevelPath))
277   Вызывает UE_LOGF(LogLevelSnapshots, Log, "Skipping actor %ls because level %ls is not loaded or does not exist (see Levels window).", *OriginalActorPath.ToString(), *LevelPath.ToString())
278   Завершает вызов без значения
281 Объявляет — const FSoftClassPath ClassPath = UE::LevelSnapshots::Private::GetClass(SavedData, SerializedData);
282 Объявляет — UClass* const ActorClass = ClassPath.TryLoadClass<AActor>();
283 Если (!ActorClass)
285   Вызывает UE_LOGF(LogLevel, Warning, "Cannot find class %ls. Saved actor %ls will not be restored.", *ClassPath.ToString(), *OriginalActorPath.ToString())
286   Завершает вызов без значения
289 Объявляет — AActor* ResolvedActor = Cast<AActor>(OriginalActorPath.ResolveObject());
291 Объявляет — const bool bWasRemovedFromWorld = ResolvedActor == nullptr || !AllActors.Contains(Cast<AActor>(ResolvedActor));
292 Если (bWasRemovedFromWorld)
294   Объявляет — FText ExclusionReason;
295   Объявляет — auto GetDeserializedActorFunc = [this, &OriginalActorPath](){ return GetDeserializedActor(OriginalActorPath); };
296   Объявляет — const UE::LevelSnapshots::FCanRecreateActorParams Params{ World, ActorClass, OriginalActorPath, SavedData.SerializedActorData.GetObjectFlags(), SerializedData, GetDeserializedActorFunc };
297   Если (UE::LevelSnapshots::Restorability::ShouldConsiderRemovedActorForRecreation(Params, &ExclusionReason))
299     Вызывает HandleRemovedActor.Execute(OriginalActorPath)
302   Вызывает UE_CLOGF(!ExclusionReason.IsEmpty(), LogLevelSnapshots, Warning, "Actor %ls was not considered for recreation. Reason: %ls", *OriginalActorPath.ToString(), *ExclusionReason.ToString())
303   Завершает вызов без значения
305 Если (Settings->SkippedClasses.SkippedClasses.Contains(ActorClass))
307   Завершает вызов без значения
310 Объявляет — FText ExclusionReason;
312 Если (ResolvedActor->GetClass() != ActorClass)
314   Вызывает HandleRemovedActor.Execute(OriginalActorPath)
315   Вызывает HandleAddedActor.Execute(Cast<AActor>(ResolvedActor))
317 Иначе
317   Если (UE::LevelSnapshots::Restorability::ShouldConsiderMatchedActorForRestoration({ *ResolvedActor, SerializedData }, &ExclusionReason))
319     Объявляет — const FScopedLogItem Log = SortedItems.AddScopedLogItem(OriginalActorPath.ToString());
320     Вызывает UE::LevelSnapshots::Private::Internal::ConditionalBreakOnActor(DebugActorName, OriginalActorPath)
321     Вызывает SCOPED_SNAPSHOT_CORE_TRACE(HandleMatchedActor)
323     Вызывает UE_LOGF(LogLevelSnapshots, VeryVerbose, "Matched actor %ls", *OriginalActorPath.ToString())
324     Вызывает HandleMatchedActor.Execute(Cast<AActor>(ResolvedActor))
327 Вызывает UE_CLOGF(!ExclusionReason.IsEmpty(), LogLevelSnapshots, Warning, "Actor %ls was skipped for modification. Reason: %ls", *OriginalActorPath.ToString(), *ExclusionReason.ToString())
```

<a id="sym-883373"></a>

## ULevelSnapshot::DiffWorld::__anon3aa438930602::__anon3aa438930702

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 295 · function

```
ULevelSnapshot::DiffWorld::__anon3aa438930602::__anon3aa438930702()
```

Лямбда AST · строки 295–295

```
295 Захват лямбды — [this, &OriginalActorPath]
295 Возвращает GetDeserializedActor(OriginalActorPath)
```

<a id="sym-883374"></a>

## ULevelSnapshot::SetSnapshotName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 332 · function

```
void ULevelSnapshot::SetSnapshotName(const FName & InSnapshotName)
```

Выполняет присваивание SnapshotName из InSnapshotName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 332–335

```
334 Записывает в SnapshotName значение InSnapshotName
```

<a id="sym-883375"></a>

## ULevelSnapshot::SetSnapshotDescription

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 337 · function

```
void ULevelSnapshot::SetSnapshotDescription(const FString & InSnapshotDescription)
```

Выполняет присваивание SnapshotDescription из InSnapshotDescription. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 337–340

```
339 Записывает в SnapshotDescription значение InSnapshotDescription
```

<a id="sym-883376"></a>

## ULevelSnapshot::BeginDestroy

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 342 · function

```
void ULevelSnapshot::BeginDestroy()
```

AST · строки 342–350

```
344 Если (RootSnapshotWorld)
346   Вызывает DestroyWorld()
349 Вызывает Super::BeginDestroy()
```

<a id="sym-883377"></a>

## ULevelSnapshot::GenerateDebugLogInfo

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 352 · function

```
FString ULevelSnapshot::GenerateDebugLogInfo() const
```

AST · строки 352–358

```
354 Объявляет — FSnapshotVersionInfo Current;
355 Вызывает Current.Initialize()
357 Возвращает FString::Printf(TEXT("CaptureTime: %s. SnapshotVersionInfo: %s. Current engine version: %s."), *CaptureTime.ToString(), *GetSerializedData().SnapshotVersionInfo.ToString(), *Current.ToString())
```

<a id="sym-883378"></a>

## UE::LevelSnapshots::Private::CreateWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 362 · prototype

```
UWorld * UE::LevelSnapshots::Private::CreateWorld(UObject * Outer,FName WorldName)
```

[Разбор связанной реализации](symbols-0884.md#sym-883385)

<a id="sym-883379"></a>

## UE::LevelSnapshots::Private::ExtractLevelNames

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 363 · prototype

```
TSet<FName> UE::LevelSnapshots::Private::ExtractLevelNames(const FWorldSnapshotData & WorldData)
```

[Разбор связанной реализации](symbols-0884.md#sym-883386)

<a id="sym-883380"></a>

## ULevelSnapshot::EnsureWorldInitialised

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 366 · function

```
void ULevelSnapshot::EnsureWorldInitialised()
```

AST · строки 366–436

```
368 Объявляет — using namespace UE::LevelSnapshots::Private;
370 Если (RootSnapshotWorld == nullptr)
372   Записывает в TransientWorldPackage значение CreatePackage(*FString::Printf(TEXT("/Temp/LevelSnapshots/%s/%s"), *GetName(), *FGuid::NewGuid().ToString()))
373   Вызывает TransientWorldPackage->SetFlags(RF_Transient)
375   Объявляет — const FName RootWorldName = *ExtractPathWithoutSubobjects(MapPath).GetAssetName();
376   Записывает в RootSnapshotWorld значение CreateWorld(TransientWorldPackage, RootWorldName)
378   Объявляет — TSet<FName> Sublevels = ExtractLevelNames(SerializedData);
379   Вызывает Sublevels.Remove(RootWorldName)
380   Вызывает SnapshotSublevels.Reserve(Sublevels.Num())
381   Перебор — for (const FName& SublevelName : Sublevels)
383     Вызывает SnapshotSublevels.Add(CreateWorld(TransientWorldPackage, SublevelName))
389   Если (ensure(GEngine))
391     Записывает в Handle значение GEngine->OnWorldDestroyed().AddLambda([WeakThis = TWeakObjectPtr<ULevelSnapshot>(this)](UWorld* WorldBeingDestroyed) { const bool bIsEditorOrGameMap = WorldBeingDestroyed->WorldType == EWorldType::Editor || WorldBeingDestroyed->WorldType == EWorldType::Game; if (ensureAlways(WeakThis.IsValid()) && bIsEditorOrGameMap) { WeakThis->DestroyWorld(); } })
401   Вызывает Cache.InitFor(SerializedData)
402   Ветка препроцессора — #if WITH_EDITOR
403     Вызывает FCoreUObjectDelegates::OnObjectModified.AddUObject(this, &ULevelSnapshot::ResetDiffCacheToUninitialized)
415     Вызывает FEditorDelegates::OnAssetsPreDelete.AddWeakLambda(this, [this](const TArray<UObject*>& ObjectsAboutToDelete) { const bool bHasInitializedWorld = RootSnapshotWorld != nullptr; if (bHasInitializedWorld && ObjectsAboutToDelete.Contains(this)) { DestroyWorld(); } })
423     Вызывает FEditorDelegates::OnPreDestructiveAssetActionWithArgs.AddWeakLambda(this, [this](FOnPreDestructiveAssetActionArgs& Args) { const bool bHasInitializedWorld = RootSnapshotWorld != nullptr; if (bHasInitializedWorld && Args.Objects.Contains(this)) { DestroyWorld(); } })
434 Записывает в SerializedData.SnapshotWorld значение RootSnapshotWorld
435 Записывает в SerializedData.SnapshotSublevels значение SnapshotSublevels
```

<a id="sym-883381"></a>

## ULevelSnapshot::EnsureWorldInitialised::__anon3aa438930802

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 392 · function

```
ULevelSnapshot::EnsureWorldInitialised::__anon3aa438930802(UWorld* WorldBeingDestroyed)
```

Лямбда AST · строки 392–398

```
391 Захват лямбды — [WeakThis = TWeakObjectPtr<ULevelSnapshot>(this)]
393 Объявляет — const bool bIsEditorOrGameMap = WorldBeingDestroyed->WorldType == EWorldType::Editor || WorldBeingDestroyed->WorldType == EWorldType::Game;
394 Если (ensureAlways(WeakThis.IsValid()) && bIsEditorOrGameMap)
396   Вызывает WeakThis->DestroyWorld()
```

<a id="sym-883382"></a>

## ULevelSnapshot::EnsureWorldInitialised::__anon3aa438930902

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 416 · function

```
ULevelSnapshot::EnsureWorldInitialised::__anon3aa438930902(const TArray<UObject*>& ObjectsAboutToDelete)
```

Лямбда AST · строки 416–422

```
415 Захват лямбды — [this]
417 Объявляет — const bool bHasInitializedWorld = RootSnapshotWorld != nullptr;
418 Если (bHasInitializedWorld && ObjectsAboutToDelete.Contains(this))
420   Вызывает DestroyWorld()
```

<a id="sym-883383"></a>

## ULevelSnapshot::EnsureWorldInitialised::__anon3aa438930a02

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 424 · function

```
ULevelSnapshot::EnsureWorldInitialised::__anon3aa438930a02(FOnPreDestructiveAssetActionArgs& Args)
```

Лямбда AST · строки 424–430

```
423 Захват лямбды — [this]
425 Объявляет — const bool bHasInitializedWorld = RootSnapshotWorld != nullptr;
426 Если (bHasInitializedWorld && Args.Objects.Contains(this))
428   Вызывает DestroyWorld()
```

<a id="sym-883384"></a>

## UE::LevelSnapshots::Private::InitializeWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 440 · function

```
void UE::LevelSnapshots::Private::InitializeWorld(UWorld * World)
```

AST · строки 440–454

```
442 Вызывает World->InitializeNewWorld(UWorld::InitializationValues() .InitializeScenes(false) // This is memory only world: no rendering .AllowAudioPlayback(false) .RequiresHitProxies(false) .CreatePhysicsScene(false) .CreateNavigation(false) .CreateAISystem(false) .ShouldSimulatePhysics(false) .EnableTraceCollision(false) .SetTransactional(false) .CreateFXSystem(false) )
```

<a id="sym-883385"></a>

## UE::LevelSnapshots::Private::CreateWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 456 · function

```
UWorld * UE::LevelSnapshots::Private::CreateWorld(UObject * Outer,FName WorldName)
```

AST · строки 456–465

```
458 Объявляет — UWorld* World = NewObject<UWorld>(Outer, WorldName);
459 Записывает в World->WorldType значение EWorldType::Inactive
463 Вызывает InitializeWorld(World)
464 Возвращает World
```

<a id="sym-883386"></a>

## UE::LevelSnapshots::Private::ExtractLevelNames

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 467 · function

```
TSet<FName> UE::LevelSnapshots::Private::ExtractLevelNames(const FWorldSnapshotData & WorldData)
```

AST · строки 467–476

```
469 Объявляет — TSet<FName> Result;
470 Цикл — for (auto SavedActorIt = WorldData.ActorData.CreateConstIterator(); SavedActorIt; ++SavedActorIt)
472   Объявляет — const FName WorldName = *ExtractPathWithoutSubobjects(SavedActorIt->Key).GetAssetName();
473   Вызывает Result.Add(WorldName)
475 Возвращает Result
```

<a id="sym-883387"></a>

## ULevelSnapshot::DestroyWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 479 · function

```
void ULevelSnapshot::DestroyWorld()
```

AST · строки 479–495

```
481 Если (ensureAlwaysMsgf(RootSnapshotWorld, TEXT("World was already destroyed.")))
483   Если (ensure(GEngine))
485     Вызывает GEngine->OnWorldDestroyed().Remove(Handle)
486     Вызывает Handle.Reset()
488   Ветка препроцессора — #if WITH_EDITOR
489     Вызывает FEditorDelegates::OnAssetsPreDelete.RemoveAll(this)
490     Вызывает FEditorDelegates::OnPreDestructiveAssetActionWithArgs.RemoveAll(this)
493   Вызывает CleanUpWorld()
```

<a id="sym-883388"></a>

## ULevelSnapshot::CleanUpWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 497 · function

```
void ULevelSnapshot::CleanUpWorld()
```

AST · строки 497–520

```
499 Вызывает SerializedData.SnapshotWorld.Reset()
500 Вызывает SerializedData.SnapshotSublevels.Reset()
501 Вызывает ClearCache()
504 Объявляет — const bool bWasStandalone = HasAnyFlags(RF_Standalone);
506 Вызывает RootSnapshotWorld->CleanupWorld()
507 Перебор — for (UWorld* Sublevel : SnapshotSublevels)
509   Вызывает Sublevel->CleanupWorld()
511 Записывает в TransientWorldPackage значение nullptr
512 Записывает в RootSnapshotWorld значение nullptr
513 Вызывает SnapshotSublevels.Reset()
516 Если (bWasStandalone)
518   Вызывает SetFlags(RF_Standalone)
```

<a id="sym-883389"></a>

## ULevelSnapshot::ClearCache

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 522 · function

```
void ULevelSnapshot::ClearCache()
```

AST · строки 522–526

```
524 Вызывает Cache.Reset()
525 Вызывает CachedDiffedActors.Reset()
```

<a id="sym-883390"></a>

## ULevelSnapshot::RecreateSnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 528 · function

```
void ULevelSnapshot::RecreateSnapshotWorld()
```

AST · строки 528–535

```
530 Если (RootSnapshotWorld)
532   Вызывает DestroyWorld()
534 Вызывает EnsureWorldInitialised()
```

<a id="sym-883391"></a>

## ULevelSnapshot::ResetDiffCacheToUninitialized

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 538 · function

```
void ULevelSnapshot::ResetDiffCacheToUninitialized(TArrayView<AActor * > ModifiedActors)
```

AST · строки 538–545

```
540 Вызывает CachedDiffedActors.Reserve(ModifiedActors.Num())
541 Перебор — for (AActor* ModifiedActor : ModifiedActors)
543   Записывает в CachedDiffedActors.FindOrAdd(ModifiedActor) значение ECachedDiffResult::NotInitialized
```

<a id="sym-883392"></a>

## ULevelSnapshot::ResetDiffCacheToUninitialized

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/LevelSnapshot.cpp, строка 547 · function

```
void ULevelSnapshot::ResetDiffCacheToUninitialized(UObject * ModifiedObject)
```

AST · строки 547–554

```
549 Объявляет — AActor* AsActor = ModifiedObject->IsA<AActor>() ? Cast<AActor>(ModifiedObject) : ModifiedObject->GetTypedOuter<AActor>();
550 Если (AsActor && SerializedData.HasMatchingSavedActor(AsActor))
552   Записывает в CachedDiffedActors.FindOrAdd(AsActor) значение ECachedDiffResult::NotInitialized
```

<a id="sym-883393"></a>

## FSnapshotFileVersionInfo::Initialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/SnapshotVersion.cpp, строка 10 · function

```
void FSnapshotFileVersionInfo::Initialize()
```

AST · строки 10–15

```
12 Записывает в FileVersionUE4 значение GPackageFileUEVersion.FileVersionUE4
13 Записывает в FileVersionUE5 значение GPackageFileUEVersion.FileVersionUE5
14 Записывает в FileVersionLicensee значение GPackageFileLicenseeUEVersion
```

<a id="sym-883394"></a>

## FSnapshotFileVersionInfo::ToString

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/SnapshotVersion.cpp, строка 17 · function

```
FString FSnapshotFileVersionInfo::ToString() const
```

AST · строки 17–20

```
19 Возвращает FString::Printf(TEXT("FileVersionUE4=%d FileVersionUE5=%d Licensee=%d"), FileVersionUE4, FileVersionUE5, FileVersionLicensee)
19 Операция — ;
```

<a id="sym-883395"></a>

## FSnapshotEngineVersionInfo::Initialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/SnapshotVersion.cpp, строка 22 · function

```
void FSnapshotEngineVersionInfo::Initialize(const FEngineVersion & InVersion)
```

AST · строки 22–28

```
24 Записывает в Major значение InVersion.GetMajor()
25 Записывает в Minor значение InVersion.GetMinor()
26 Записывает в Patch значение InVersion.GetPatch()
27 Записывает в Changelist значение InVersion.GetChangelist()
```

<a id="sym-883396"></a>

## FSnapshotEngineVersionInfo::ToString

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/SnapshotVersion.cpp, строка 30 · function

```
FString FSnapshotEngineVersionInfo::ToString() const
```

AST · строки 30–33

```
32 Возвращает FString::Printf(TEXT("%u.%u.%u %u"), Major, Minor, Patch, Changelist)
```

<a id="sym-883397"></a>

## FSnapshotCustomVersionInfo::Initialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/SnapshotVersion.cpp, строка 35 · function

```
void FSnapshotCustomVersionInfo::Initialize(const FCustomVersion & InVersion)
```

AST · строки 35–40

```
37 Записывает в FriendlyName значение InVersion.GetFriendlyName()
38 Записывает в Key значение InVersion.Key
39 Записывает в Version значение InVersion.Version
```

<a id="sym-883398"></a>

## FSnapshotVersionInfo::Initialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/SnapshotVersion.cpp, строка 42 · function

```
void FSnapshotVersionInfo::Initialize(bool bWithoutSnapshotVersion)
```

AST · строки 42–57

```
44 Вызывает FileVersion.Initialize()
45 Вызывает EngineVersion.Initialize(FEngineVersion::Current())
47 Вызывает CustomVersions.Empty(CustomVersions.Num())
48 Объявляет — FCustomVersionContainer AllCurrentVersions = FCurrentCustomVersions::GetAll();
49 Перебор — for (const FCustomVersion& EngineCustomVersion : AllCurrentVersions.GetAllVersions())
51   Объявляет — FSnapshotCustomVersionInfo& CustomVersion = CustomVersions.AddDefaulted_GetRef();
52   Если (!bWithoutSnapshotVersion || (bWithoutSnapshotVersion && CustomVersion.Key != UE::LevelSnapshots::FSnapshotCustomVersion::GUID))
54     Вызывает CustomVersion.Initialize(EngineCustomVersion)
```

<a id="sym-883399"></a>

## FSnapshotVersionInfo::IsInitialized

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/SnapshotVersion.cpp, строка 59 · function

```
bool FSnapshotVersionInfo::IsInitialized() const
```

AST · строки 59–62

```
61 Возвращает CustomVersions.Num() > 0
```

<a id="sym-883400"></a>

## FSnapshotVersionInfo::ApplyToArchive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/SnapshotVersion.cpp, строка 64 · function

```
void FSnapshotVersionInfo::ApplyToArchive(FArchive & Archive) const
```

AST · строки 64–78

```
66 Объявляет — FPackageFileVersion UEVersion(FileVersion.FileVersionUE4, (EUnrealEngineObjectUE5Version)FileVersion.FileVersionUE5);
68 Вызывает Archive.SetUEVer(UEVersion)
69 Вызывает Archive.SetLicenseeUEVer(FileVersion.FileVersionLicensee)
70 Вызывает Archive.SetEngineVer(FEngineVersionBase(EngineVersion.Major, EngineVersion.Minor, EngineVersion.Patch, EngineVersion.Changelist))
72 Объявляет — FCustomVersionContainer EngineCustomVersions;
73 Перебор — for (const FSnapshotCustomVersionInfo& CustomVersion : CustomVersions)
75   Вызывает EngineCustomVersions.SetVersion(CustomVersion.Key, CustomVersion.Version, CustomVersion.FriendlyName)
77 Вызывает Archive.SetCustomVersions(EngineCustomVersions)
```

<a id="sym-883401"></a>

## FSnapshotVersionInfo::ToString

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/SnapshotVersion.cpp, строка 80 · function

```
FString FSnapshotVersionInfo::ToString() const
```

AST · строки 80–83

```
82 Возвращает FString::Printf(TEXT("%s %s"), *EngineVersion.ToString(), *FileVersion.ToString())
```

<a id="sym-883402"></a>

## FSnapshotVersionInfo::GetSnapshotCustomVersion

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/SnapshotVersion.cpp, строка 85 · function

```
int32 FSnapshotVersionInfo::GetSnapshotCustomVersion() const
```

AST · строки 85–96

```
87 Перебор — for (const FSnapshotCustomVersionInfo& CustomVersion : CustomVersions)
89   Если (CustomVersion.Key == UE::LevelSnapshots::FSnapshotCustomVersion::GUID)
91     Возвращает CustomVersion.Version
95 Возвращает INDEX_NONE
```

<a id="sym-883403"></a>

## UE::LevelSnapshots::Private::GetSubobjectArchetype

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ClassDataUtil.cpp, строка 22 · function

```
TOptional<TNonNullPtr<UObject>> UE::LevelSnapshots::Private::GetSubobjectArchetype(FWorldSnapshotData & WorldData,FClassDataIndex ClassIndex,FSnapshotDataCache & Cache,const FSubobjectArchetypeFallbackInfo & FallbackInfo)
```

AST · строки 22–50

```
24 Если (Cache.ArchetypeObjects[ClassIndex])
26   Возвращает { Cache.ArchetypeObjects[ClassIndex].Get() }
29 Объявляет — const TOptional<TNonNullPtr<FClassSnapshotData>> ArchetypeData = GetObjectArchetypeData(WorldData, ClassIndex, Cache, FallbackInfo);
30 Если (!ArchetypeData)
32   Возвращает {}
35 Объявляет — UClass* Class = (*ArchetypeData)->ClassPath.TryLoadClass<UObject>();
36 Если (!Class)
38   Возвращает {}
41 Объявляет — UObject* Archetype = NewObject<UObject>( GetTransientPackage(), Class, *FString("SnapshotArchetype_").Append(*MakeUniqueObjectName(GetTransientPackage(), Class).ToString()) );
46 Вызывает FApplyClassDefaulDataArchive::SerializeClassDefaultObject(*ArchetypeData.GetValue(), WorldData, Archetype)
47 Записывает в Cache.ArchetypeObjects[ClassIndex] значение Archetype
49 Возвращает { Archetype }
```

<a id="sym-883404"></a>

## UE::LevelSnapshots::Private::GetObjectArchetypeData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ClassDataUtil.cpp, строка 52 · function

```
TOptional<TNonNullPtr<FClassSnapshotData>> UE::LevelSnapshots::Private::GetObjectArchetypeData(FWorldSnapshotData & WorldData,FClassDataIndex ClassIndex,FSnapshotDataCache & Cache,const FSubobjectArchetypeFallbackInfo & FallbackInfo)
```

AST с фрагментами · строки 52–95

```
54 Если (!ensureMsgf(WorldData.ClassData.IsValidIndex(ClassIndex), TEXT("This data was supposed to be saved when the snapshot was taken. Data is corrupt.")))
56   Вызывает UE_LOGF(LogLevelSnapshots, Error, "Snapshot data is corrupt. ClassIndex %d is out of bounds for ClassData of size %d.", ClassIndex, WorldData.ClassData.Num())
57   Возвращает {}
61 Объявляет — FClassSnapshotData& SavedClassData = WorldData.ClassData[ClassIndex];
62 Объявляет — const bool bHasArchetypeData = SavedClassData.SerializedData.Num() != 0 && (SavedClassData.SnapshotFlags & ESnapshotClassFlags::SerializationSkippedArchetypeData) == ESnapshotClassFlags::NoFlags;
64 Если (bHasArchetypeData)
66   Возвращает { &SavedClassData }
71 Объявляет — TOptional<FClassSnapshotData>& FallbackData = Cache.FallbackArchetypeData[ClassIndex];
72 Если (FallbackData.IsSet())
74   Возвращает { &FallbackData.GetValue() }
77 Объявляет — UClass* Class = SavedClassData.ClassPath.TryLoadClass<UObject>();
78 Если (!Class)
80   Вызывает UE_LOGF(LogLevelSnapshots, Error, "Failed to load class %ls", *SavedClassData.ClassPath.ToString())
81   Возвращает {}
85 Объявляет — UObject* RealArchetype = UObject::GetArchetypeFromRequiredInfo(Class, FallbackInfo.SubobjectOuter, FallbackInfo.SubobjectName, FallbackInfo.SubobjectFlags);
86 Если (ensure(RealArchetype))
88   Записывает в FallbackData значение FClassSnapshotData()
89   Вызывает FTakeClassDefaultObjectSnapshotArchive::SaveClassDefaultObject(FallbackData.GetValue(), WorldData, RealArchetype)
90   Возвращает { &FallbackData.GetValue() }
93 Вызывает UE_LOGF(LogLevelSnapshots, Error, "Failed to determine archetype for class: %ls, outer: %ls name: %ls", *SavedClassData.ClassPath.ToString(), *FallbackInfo.SubobjectOuter->GetPathName(), *FallbackInfo.SubobjectName.ToString())
94 Возвращает {}
```

<a id="sym-883405"></a>

## UE::LevelSnapshots::Private::SerializeClassDefaultsIntoActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ClassDataUtil.cpp, строка 97 · function

```
void UE::LevelSnapshots::Private::SerializeClassDefaultsIntoActor(AActor * Actor,FWorldSnapshotData & WorldData,FClassDataIndex ClassIndex,FSnapshotDataCache & Cache)
```

AST · строки 97–110

```
99 Если (WorldData.ClassData.IsValidIndex(ClassIndex))
101   Вызывает SerializeClassDefaultsInto(Actor, WorldData.ClassData[ClassIndex], WorldData)
103 Иначе
105   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "No CDO saved for class '%ls'. If you changed some class default values for this class, then the affected objects will have the latest values instead of the class defaults at the time the snapshot was taken. Should be nothing major to worry about.", *Actor->GetClass()->GetName() )
```

<a id="sym-883406"></a>

## UE::LevelSnapshots::Private::SerializeClassDefaultsIntoSubobject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ClassDataUtil.cpp, строка 112 · function

```
void UE::LevelSnapshots::Private::SerializeClassDefaultsIntoSubobject(UObject * Object,FWorldSnapshotData & WorldData,FClassDataIndex ClassIndex,FSnapshotDataCache & Cache,const FSubobjectArchetypeFallbackInfo & FallbackInfo)
```

AST · строки 112–125

```
114 Если (const TOptional<TNonNullPtr<FClassSnapshotData>> ArchetypeData = GetObjectArchetypeData(WorldData, ClassIndex, Cache, FallbackInfo))
116   Вызывает SerializeClassDefaultsInto(Object, **ArchetypeData, WorldData)
118 Иначе
120   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "No CDO saved for class '%ls'. If you changed some class default values for this class, then the affected objects will have the latest values instead of the class defaults at the time the snapshot was taken. Should be nothing major to worry about.", *Object->GetClass()->GetName() )
```

<a id="sym-883407"></a>

## UE::LevelSnapshots::Private::SerializeClassDefaultsInto

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ClassDataUtil.cpp, строка 127 · function

```
void UE::LevelSnapshots::Private::SerializeClassDefaultsInto(UObject * Object,FClassSnapshotData & DataToSerialize,FWorldSnapshotData & WorldData)
```

AST · строки 127–134

```
129 Объявляет — const bool bHasData = DataToSerialize.SerializedData.Num() > 0 && (DataToSerialize.SnapshotFlags & ESnapshotClassFlags::SerializationSkippedArchetypeData) == ESnapshotClassFlags::NoFlags;
130 Если (bHasData && !FLevelSnapshotsModule::GetInternalModuleInstance().ShouldSkipClassDefaultSerialization(Object->GetClass()))
132   Вызывает FApplyClassDefaulDataArchive::RestoreChangedClassDefaults(DataToSerialize, WorldData, Object)
```

<a id="sym-883408"></a>

## UE::LevelSnapshots::Private::SerializeSelectedClassDefaultsIntoSubobject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ClassDataUtil.cpp, строка 136 · function

```
void UE::LevelSnapshots::Private::SerializeSelectedClassDefaultsIntoSubobject(UObject * Object,FWorldSnapshotData & WorldData,FClassDataIndex ClassIndex,FSnapshotDataCache & Cache,const FSubobjectArchetypeFallbackInfo & FallbackInfo,const FPropertySelection & PropertiesToRestore)
```

AST · строки 136–149

```
138 Если (const TOptional<TNonNullPtr<FClassSnapshotData>> ArchetypeData = GetObjectArchetypeData(WorldData, ClassIndex, Cache, FallbackInfo))
140   Вызывает FApplyClassDefaulDataArchive::RestoreSelectedChangedClassDefaults(**ArchetypeData, WorldData, Object, PropertiesToRestore)
142 Иначе
144   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "No CDO saved for class '%ls'. If you changed some class default values for this class, then the affected objects will have the latest values instead of the class defaults at the time the snapshot was taken. Should be nothing major to worry about.", *Object->GetClass()->GetName() )
```

<a id="sym-883409"></a>

## UE::LevelSnapshots::Private::GetClass

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ClassDataUtil.cpp, строка 151 · function

```
FSoftClassPath UE::LevelSnapshots::Private::GetClass(const FActorSnapshotData & Data,const FWorldSnapshotData & WorldData)
```

AST · строки 151–154

```
153 Возвращает WorldData.ClassData[Data.ClassIndex].ClassPath
```

<a id="sym-883410"></a>

## UE::LevelSnapshots::Private::GetClass

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ClassDataUtil.cpp, строка 156 · function

```
FSoftClassPath UE::LevelSnapshots::Private::GetClass(const FSubobjectSnapshotData & Data,const FWorldSnapshotData & WorldData)
```

AST · строки 156–159

```
158 Возвращает WorldData.ClassData[Data.ClassIndex].ClassPath
```

<a id="sym-883411"></a>

## UE::LevelSnapshots::Private::AddClassArchetype

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ClassDataUtil.cpp, строка 161 · function

```
FClassDataIndex UE::LevelSnapshots::Private::AddClassArchetype(FWorldSnapshotData & WorldData,UObject * SavedObject)
```

AST · строки 161–194

```
163 Вызывает check(SavedObject)
164 Вызывает checkf(!SavedObject->IsA<UClass>(), TEXT("You are supposed to put in the original object, not its class."))
166 Объявляет — UObject* Archetype = SavedObject->GetArchetype();
167 Если (const FClassDataIndex* Index = WorldData.ArchetypeToClassDataIndex.Find(Archetype))
169   Возвращает *Index
172 Объявляет — UClass* Class = SavedObject->GetClass();
173 Объявляет — FClassSnapshotData ClassData;
174 Записывает в ClassData.ClassPath значение Class
175 Записывает в ClassData.ClassFlags значение Class->GetFlags()
178 Объявляет — const int32 Index = WorldData.ClassData.Add(ClassData);
179 Вызывает WorldData.ArchetypeToClassDataIndex.Add(Archetype, Index)
181 Объявляет — const bool bShouldSkip = FLevelSnapshotsModule::GetInternalModuleInstance().ShouldSkipClassDefaultSerialization(Class);
182 Если (bShouldSkip)
184   Записывает в ClassData.SnapshotFlags значение ESnapshotClassFlags::SerializationSkippedArchetypeData
186 Иначе
188   Вызывает FTakeClassDefaultObjectSnapshotArchive::SaveClassDefaultObject(ClassData, WorldData, Archetype)
192 Записывает в WorldData.ClassData[Index] значение MoveTemp(ClassData)
193 Возвращает Index
```

<a id="sym-883412"></a>

## UE::LevelSnapshots::Private::GetSubobjectArchetype

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ClassDataUtil.h, строка 39 · prototype

```
TOptional<TNonNullPtr<UObject>> UE::LevelSnapshots::Private::GetSubobjectArchetype(FWorldSnapshotData & WorldData,FClassDataIndex ClassIndex,FSnapshotDataCache & Cache,const FSubobjectArchetypeFallbackInfo & FallbackInfo)
```

[Разбор связанной реализации](symbols-0884.md#sym-883403)

Комментарий исходника

```
Gets the archetype to use for constructing a subobject.
```

<a id="sym-883413"></a>

## UE::LevelSnapshots::Private::GetObjectArchetypeData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ClassDataUtil.h, строка 42 · prototype

```
TOptional<TNonNullPtr<FClassSnapshotData>> UE::LevelSnapshots::Private::GetObjectArchetypeData(FWorldSnapshotData & WorldData,FClassDataIndex ClassIndex,FSnapshotDataCache & Cache,const FSubobjectArchetypeFallbackInfo & FallbackInfo)
```

[Разбор связанной реализации](symbols-0884.md#sym-883404)

Комментарий исходника

```
Gets an archetype that was saved when the snapshot was taken. Each subobject in actors can have their own archetypes.
```

<a id="sym-883414"></a>

## UE::LevelSnapshots::Private::SerializeClassDefaultsIntoActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ClassDataUtil.h, строка 45 · prototype

```
void UE::LevelSnapshots::Private::SerializeClassDefaultsIntoActor(AActor * Actor,FWorldSnapshotData & WorldData,FClassDataIndex ClassIndex,FSnapshotDataCache & Cache)
```

[Разбор связанной реализации](symbols-0884.md#sym-883405)

Комментарий исходника

```
Retrieves and serializes class default data into the given actor, if any was saved in the snapshot.
```

<a id="sym-883415"></a>

## UE::LevelSnapshots::Private::SerializeClassDefaultsIntoSubobject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ClassDataUtil.h, строка 47 · prototype

```
void UE::LevelSnapshots::Private::SerializeClassDefaultsIntoSubobject(UObject * Object,FWorldSnapshotData & WorldData,FClassDataIndex ClassIndex,FSnapshotDataCache & Cache,const FSubobjectArchetypeFallbackInfo & FallbackInfo)
```

[Разбор связанной реализации](symbols-0884.md#sym-883406)

Комментарий исходника

```
Retrieves and serializes class default data into the given actor, if any was saved in the snapshot.
```

<a id="sym-883416"></a>

## UE::LevelSnapshots::Private::SerializeClassDefaultsInto

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ClassDataUtil.h, строка 49 · prototype

```
void UE::LevelSnapshots::Private::SerializeClassDefaultsInto(UObject * Object,FClassSnapshotData & DataToSerialize,FWorldSnapshotData & WorldData)
```

[Разбор связанной реализации](symbols-0884.md#sym-883407)

Комментарий исходника

```
Helper that serializes already retrieved class default data into an object. Checks whether this feature is enabled for this class.
```

<a id="sym-883417"></a>

## UE::LevelSnapshots::Private::SerializeSelectedClassDefaultsIntoSubobject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ClassDataUtil.h, строка 52 · prototype

```
void UE::LevelSnapshots::Private::SerializeSelectedClassDefaultsIntoSubobject(UObject * Object,FWorldSnapshotData & WorldData,FClassDataIndex ClassIndex,FSnapshotDataCache & Cache,const FSubobjectArchetypeFallbackInfo & FallbackInfo,const FPropertySelection & PropertiesToRestore)
```

[Разбор связанной реализации](symbols-0884.md#sym-883408)

Комментарий исходника

```
Serializes the class default data into the given subobject but only those allowed by PropertiesToRestore.
```

<a id="sym-883418"></a>

## UE::LevelSnapshots::Private::GetClass

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ClassDataUtil.h, строка 55 · prototype

```
FSoftClassPath UE::LevelSnapshots::Private::GetClass(const FActorSnapshotData & Data,const FWorldSnapshotData & WorldData)
```

[Разбор связанной реализации](symbols-0884.md#sym-883409)

Комментарий исходника

```
Helper for getting an actor's class.
```

<a id="sym-883419"></a>

## UE::LevelSnapshots::Private::GetClass

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ClassDataUtil.h, строка 57 · prototype

```
FSoftClassPath UE::LevelSnapshots::Private::GetClass(const FSubobjectSnapshotData & Data,const FWorldSnapshotData & WorldData)
```

[Разбор связанной реализации](symbols-0884.md#sym-883410)

Комментарий исходника

```
Helper for getting an actor's subobject's class.
```

<a id="sym-883420"></a>

## UE::LevelSnapshots::Private::AddClassArchetype

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ClassDataUtil.h, строка 60 · prototype

```
FClassDataIndex UE::LevelSnapshots::Private::AddClassArchetype(FWorldSnapshotData & WorldData,UObject * SavedObject)
```

[Разбор связанной реализации](symbols-0884.md#sym-883411)

Комментарий исходника

```
Adds a class default entry in the world data
```

<a id="sym-883421"></a>

## UE::LevelSnapshots::Private::Internal::ResolveExternalReference

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ObjectDependencyUtil.cpp, строка 25 · function

```
UObject * UE::LevelSnapshots::Private::Internal::ResolveExternalReference(const FSoftObjectPath & ObjectPath)
```

AST · строки 25–38

```
27 Объявляет — UObject* ExternalReference = ObjectPath.ResolveObject();
28 Объявляет — const bool bNeedsToLoadFromDisk = ExternalReference == nullptr;
29 Если (bNeedsToLoadFromDisk)
31   Записывает в ExternalReference значение ObjectPath.TryLoad()
36 Вызывает ensureMsgf(ExternalReference == nullptr || !ExternalReference->IsInA(UWorld::StaticClass()), TEXT("Something is wrong. We just checked that the reference is not a world object but it is an actor or component."))
37 Возвращает ExternalReference
```

<a id="sym-883422"></a>

## UE::LevelSnapshots::Private::Internal::CreateSubobjectForSnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ObjectDependencyUtil.cpp, строка 40 · function

```
UObject * UE::LevelSnapshots::Private::Internal::CreateSubobjectForSnapshotWorld(FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,int32 ObjectPathIndex,const FSoftObjectPath & SnapshotPathToSubobject,const FProcessObjectDependency & ProcessObjectDependency,const FString & LocalisationNamespace)
```

AST · строки 40–96

```
42 Объявляет — FSubobjectSnapshotData* SubobjectData = WorldData.Subobjects.Find(ObjectPathIndex);
43 Если (!SubobjectData || SubobjectData->bWasSkippedClass)
45   Возвращает nullptr
47 Если (const FSubobjectSnapshotCache* SubobjectCache = Cache.SubobjectCache.Find(SnapshotPathToSubobject); SubobjectCache && SubobjectCache->SnapshotObject)
49   Возвращает SubobjectCache->SnapshotObject.Get()
52 Объявляет — const int32 OuterIndex = SubobjectData->OuterIndex;
53 Вызывает check(OuterIndex != ObjectPathIndex)
54 Объявляет — UObject* SubobjectOuter = ResolveObjectDependencyForSnapshotWorld(WorldData, Cache, OuterIndex, ProcessObjectDependency, LocalisationNamespace);
55 Если (!SubobjectOuter)
57   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Failed to create '%ls' because its outer could not be created.", *SnapshotPathToSubobject.ToString())
58   Возвращает nullptr
61 Объявляет — const FName SubobjectName = *ExtractLastSubobjectName(SnapshotPathToSubobject);
62 Объявляет — const bool bSubobjectNameIsTaken = [SubobjectOuter, SubobjectName]() { TArray<UObject*> Subobjects; GetObjectsWithOuter(SubobjectOuter, Subobjects, EGetObjectsFlags::IncludeNestedObjects); for (UObject* Object : Subobjects) { if (Object->GetFName() == SubobjectName) { return true; } } return false; }();
75 Если (bSubobjectNameIsTaken)
77   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Failed to create '%ls' because subobject name was already taken.", *SnapshotPathToSubobject.ToString())
78   Возвращает nullptr
81 Объявляет — const FSubobjectArchetypeFallbackInfo Fallback{ SubobjectOuter, SubobjectName, SubobjectData->GetObjectFlags() };
82 Объявляет — TOptional<TNonNullPtr<UObject>> Archetype = GetSubobjectArchetype(WorldData, SubobjectData->ClassIndex, Cache, Fallback);
83 Если (!Archetype)
85   Объявляет — const FSoftClassPath ClassPath = GetClass(*SubobjectData, WorldData);
86   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Failed to create '%ls' because class was '%ls' not found. Maybe it was removed?", *SnapshotPathToSubobject.ToString(), *ClassPath.ToString())
87   Возвращает nullptr
90 Объявляет — const UClass* Class = (*Archetype)->GetClass();
91 Объявляет — UObject* Subobject = NewObject<UObject>(SubobjectOuter, Class, SubobjectName, SubobjectData->GetObjectFlags(), Archetype->Get());
92 Объявляет — FSubobjectSnapshotCache& SubobjectCache = Cache.SubobjectCache.FindOrAdd(WorldData.SerializedObjectReferences[ObjectPathIndex]);
93 Записывает в SubobjectCache.SnapshotObject значение Subobject
94 Вызывает FLoadSnapshotObjectArchive::ApplyToSnapshotWorldObject(*SubobjectData, WorldData, Cache, Subobject, ProcessObjectDependency, LocalisationNamespace)
95 Возвращает Subobject
```

<a id="sym-883423"></a>

## UE::LevelSnapshots::Private::Internal::CreateSubobjectForSnapshotWorld::__anoncf08774c0102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ObjectDependencyUtil.cpp, строка 63 · function

```
UE::LevelSnapshots::Private::Internal::CreateSubobjectForSnapshotWorld::__anoncf08774c0102()
```

Лямбда AST · строки 63–74

```
62 Захват лямбды — [SubobjectOuter, SubobjectName]
64 Объявляет — TArray<UObject*> Subobjects;
65 Вызывает GetObjectsWithOuter(SubobjectOuter, Subobjects, EGetObjectsFlags::IncludeNestedObjects)
66 Перебор — for (UObject* Object : Subobjects)
68   Если (Object->GetFName() == SubobjectName)
70     Возвращает true
73 Возвращает false
```

<a id="sym-883424"></a>

## UE::LevelSnapshots::Private::Internal::SerializeOrCreateSubobjectForEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ObjectDependencyUtil.cpp, строка 98 · function

```
UObject * UE::LevelSnapshots::Private::Internal::SerializeOrCreateSubobjectForEditorWorld(FWorldSnapshotData & WorldData,FSubobjectSnapshotData & SubobjectData,FSnapshotDataCache & Cache,UObject * ResolvedObject,const FSoftObjectPath & OriginalObjectPath,const FString & LocalisationNamespace,const FPropertySelectionMap & SelectionMap)
```

AST · строки 98–201

```
100 Объявляет — using namespace UE::LevelSnapshots::Private;
102 Если (SubobjectData.bWasSkippedClass)
104   Возвращает !IsValid(ResolvedObject) || ResolvedObject->IsUnreachable() ? nullptr : ResolvedObject
107 Объявляет — FSubobjectSnapshotCache* SubobjectCache = Cache.SubobjectCache.Find(OriginalObjectPath);
108 Если (!ensureMsgf(SubobjectCache, TEXT("Subobject should already have been cached when snapshot world was created. Investigate.")))
110   Возвращает nullptr
112 Если (SubobjectCache->EditorObject.IsValid())
114   Возвращает SubobjectCache->EditorObject.Get()
117 Объявляет — const FSoftClassPath ClassPath = GetClass(SubobjectData, WorldData);
118 Объявляет — const UClass* ExpectedClass = ClassPath.ResolveClass();
119 Если (!ExpectedClass)
121   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Class '%ls' could not be resolved.", *ClassPath.ToString())
122   Возвращает nullptr
126 Если (ExpectedClass->IsChildOf(UActorComponent::StaticClass()))
128   Вызывает UE_LOGF(LogLevelSnapshots, Error, "Object depends on a component that must be recreated and is owned by another actor. Support for this is not yet implemented.")
129   Возвращает nullptr
133 Если (ResolvedObject)
135   Объявляет — const bool bIsReferencingDeadObject = !IsValid(ResolvedObject) || ResolvedObject->IsUnreachable();
136   Объявляет — const bool bIsReferencingDifferentClass = ResolvedObject && !ResolvedObject->GetClass()->IsChildOf(ExpectedClass);
137   Если (bIsReferencingDeadObject || bIsReferencingDifferentClass)
139     Объявляет — const FName NewName = MakeUniqueObjectName(ResolvedObject->GetOuter(), ExpectedClass, *ResolvedObject->GetName().Append(TEXT("_TRASH")));
140     Вызывает ResolvedObject->Rename(*NewName.ToString())
141     Записывает в ResolvedObject значение nullptr
145 Если (!ensureMsgf(SubobjectCache->SnapshotObject, TEXT("Subobject pointer should have been set. Investigate.")))
147   Возвращает ResolvedObject
150 Объявляет — UObject* SnapshotVersion = SubobjectCache->SnapshotObject.Get();
151 Если (ResolvedObject)
153   Записывает в SubobjectCache->EditorObject значение ResolvedObject
158   Если (SelectionMap.IsSubobjectMarkedForReferenceRestorationOnly(OriginalObjectPath))
162   Иначе
162     Если (SelectionMap.GetObjectSelection(OriginalObjectPath).GetPropertySelection() != nullptr)
164       Вызывает FApplySnapshotToEditorArchive::ApplyToExistingEditorWorldObject(SubobjectData, WorldData, Cache, ResolvedObject, SnapshotVersion, SelectionMap, SubobjectData.ClassIndex)
166     Иначе
169       Вызывает FApplySnapshotToEditorArchive::ApplyToEditorWorldObjectRecreatedWithArchetype(SubobjectData, WorldData, Cache, ResolvedObject, SelectionMap)
172 Иначе
174   Объявляет — UObject* Outer = ResolveObjectDependencyForEditorWorld(WorldData, Cache, SubobjectData.OuterIndex, LocalisationNamespace, SelectionMap);
175   Если (!Outer)
177     Вызывает UE_LOGF(LogLevelSnapshots, Error, "Failed to create object '%ls' because its outer '%ls' could not be resolved", *OriginalObjectPath.ToString(), *WorldData.SerializedObjectReferences[SubobjectData.OuterIndex].ToString())
178     Возвращает nullptr
181   Объявляет — const FName ObjectName = *ExtractLastSubobjectName(OriginalObjectPath);
182   Объявляет — const FSubobjectArchetypeFallbackInfo Fallback{ Outer, ObjectName, SubobjectData.GetObjectFlags() };
183   Объявляет — const TOptional<TNonNullPtr<UObject>> Archetype = GetSubobjectArchetype(WorldData, SubobjectData.ClassIndex, Cache, Fallback);
184   Если (!Archetype)
186     Вызывает UE_LOGF(LogLevelSnapshots, Error, "Failed to create object '%ls' because its archetype could not be resolved", *OriginalObjectPath.ToString())
187     Возвращает nullptr
191   Записывает в ResolvedObject значение NewObject<UObject>(Outer, ExpectedClass, *ExtractLastSubobjectName(OriginalObjectPath), SubobjectData.GetObjectFlags() | RF_Transactional, Archetype.GetValue())
192   Если (ensureMsgf(ResolvedObject, TEXT("Failed to allocate '%s'"), *OriginalObjectPath.ToString()))
194     Записывает в SubobjectCache->EditorObject значение ResolvedObject
195     Вызывает ResolvedObject->SetFlags(SubobjectData.GetObjectFlags())
196     Вызывает FApplySnapshotToEditorArchive::ApplyToEditorWorldObjectRecreatedWithArchetype(SubobjectData, WorldData, Cache, ResolvedObject, SelectionMap)
200 Возвращает ResolvedObject
```

<a id="sym-883425"></a>

## UE::LevelSnapshots::Private::Internal::AddSubobjectDependencyInternal

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ObjectDependencyUtil.cpp, строка 203 · function

```
void UE::LevelSnapshots::Private::Internal::AddSubobjectDependencyInternal(FWorldSnapshotData & WorldData,UObject * ReferenceFromOriginalObject,int32 ObjectIndex)
```

AST · строки 203–235

```
205 Если (!Restorability::IsSubobjectDesirableForCapture(ReferenceFromOriginalObject))
207   Вызывает WorldData.Subobjects.Add(ObjectIndex, FSubobjectSnapshotData::MakeSkippedSubobjectData())
208   Завершает вызов без значения
211 Объявляет — const bool bNeedsToSaveSubobject = !WorldData.Subobjects.Contains(ObjectIndex);
212 Если (bNeedsToSaveSubobject)
215   Вызывает WorldData.Subobjects.Add(ObjectIndex)
218   Если (!ReferenceFromOriginalObject->IsA<UActorComponent>())
220     Объявляет — AActor* OwningActor = ReferenceFromOriginalObject->GetTypedOuter<AActor>();
221     Вызывает check(OwningActor)
222     Вызывает WorldData.ActorData.FindOrAdd(OwningActor).OwnedSubobjects.Add(ObjectIndex)
227   Объявляет — FSubobjectSnapshotData SubobjectData;
228   Записывает в SubobjectData.ClassIndex значение AddClassArchetype(WorldData, ReferenceFromOriginalObject)
229   Записывает в SubobjectData.OuterIndex значение AddObjectDependency(WorldData, ReferenceFromOriginalObject->GetOuter())
231   Вызывает FTakeWorldObjectSnapshotArchive::TakeSnapshot(SubobjectData, WorldData, ReferenceFromOriginalObject)
233   Записывает в WorldData.Subobjects[ObjectIndex] значение MoveTemp(SubobjectData)
```

<a id="sym-883426"></a>

## UE::LevelSnapshots::Private::Internal::EnsureSubobjectIsSerialized

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ObjectDependencyUtil.cpp, строка 237 · function

```
void UE::LevelSnapshots::Private::Internal::EnsureSubobjectIsSerialized(FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,UObject * ExistingObject,int32 ObjectPathIndex,const FProcessObjectDependency & ProcessObjectDependency,const FString & LocalisationNamespace)
```

AST · строки 237–258

```
239 Объявляет — FSubobjectSnapshotData* SubobjectData = WorldData.Subobjects.Find(ObjectPathIndex);
240 Если (!SubobjectData || SubobjectData->bWasSkippedClass)
242   Завершает вызов без значения
245 Объявляет — const FSoftClassPath ClassPath = GetClass(*SubobjectData, WorldData);
246 Если (ClassPath.ResolveClass() != ExistingObject->GetClass())
248   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Skipping serialisation of subobject because classes are different. Snapshot object '%ls' will not contain values saved in snapshot.", *ExistingObject->GetName())
249   Завершает вызов без значения
252 Объявляет — FSubobjectSnapshotCache& SubobjectCache = Cache.SubobjectCache.FindOrAdd(WorldData.SerializedObjectReferences[ObjectPathIndex]);
253 Если (!SubobjectCache.SnapshotObject)
255   Записывает в SubobjectCache.SnapshotObject значение ExistingObject
256   Вызывает FLoadSnapshotObjectArchive::ApplyToSnapshotWorldObject(*SubobjectData, WorldData, Cache, ExistingObject, ProcessObjectDependency, LocalisationNamespace)
```

<a id="sym-883427"></a>

## UE::LevelSnapshots::Private::Internal::AddOrFindObjectReference

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ObjectDependencyUtil.cpp, строка 260 · function

```
int32 UE::LevelSnapshots::Private::Internal::AddOrFindObjectReference(FWorldSnapshotData & WorldData,const FSoftObjectPath & ObjectPath)
```

AST · строки 260–270

```
262 Если (const int32* ExistingIndex = WorldData.ReferenceToIndex.Find(ObjectPath))
264   Возвращает *ExistingIndex
267 Объявляет — const int32 Index = WorldData.SerializedObjectReferences.Add(ObjectPath);
268 Вызывает WorldData.ReferenceToIndex.Add(ObjectPath, Index)
269 Возвращает Index
```

<a id="sym-883428"></a>

## UE::LevelSnapshots::Private::ResolveObjectDependencyForSnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ObjectDependencyUtil.cpp, строка 273 · function

```
UObject * UE::LevelSnapshots::Private::ResolveObjectDependencyForSnapshotWorld(FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,int32 ObjectPathIndex,const FProcessObjectDependency & ProcessObjectDependency,const FString & LocalisationNamespace)
```

Границы Ctags · строки 273–314

```
275 Если (!ensure(WorldData.SerializedObjectReferences.IsValidIndex(ObjectPathIndex)))
277   Возвращает nullptr
280 Объявляет — const FSoftObjectPath& OriginalObjectPath = WorldData.SerializedObjectReferences[ObjectPathIndex];
281 Объявляет — bool bIsPathToActorSubobject;
282 Объявляет — const TOptional<FSoftObjectPath> PathToActor = ExtractActorFromPath(OriginalObjectPath, bIsPathToActorSubobject);
284 Объявляет — const bool bIsExternalAssetReference = !PathToActor.IsSet();
285 Если (bIsExternalAssetReference)
287   Возвращает Internal::ResolveExternalReference(OriginalObjectPath)
290 Объявляет — const TOptional<TNonNullPtr<AActor>> Result = GetPreallocated(*PathToActor, WorldData, Cache);
291 Если (!Result.IsSet())
293   Возвращает nullptr
297 Объявляет — AActor* SnapshotActor = Result.GetValue();
298 Объявляет — const bool bIsPathToActor = !bIsPathToActorSubobject;
299 Если (bIsPathToActor)
301   Возвращает SnapshotActor
305 Объявляет — const FSoftObjectPath SnapshotPathToSubobject = UE::LevelSnapshots::Private::SetActorInPath(SnapshotActor, OriginalObjectPath);
306 Если (UObject* ExistingSubobject = SnapshotPathToSubobject.ResolveObject())
308   Вызывает Internal::EnsureSubobjectIsSerialized(WorldData, Cache, ExistingSubobject, ObjectPathIndex, ProcessObjectDependency, LocalisationNamespace)
309   Возвращает ExistingSubobject
313 Возвращает Internal::CreateSubobjectForSnapshotWorld(WorldData, Cache, ObjectPathIndex, SnapshotPathToSubobject, ProcessObjectDependency, LocalisationNamespace)
```

<a id="sym-883429"></a>

## UE::LevelSnapshots::Private::ResolveObjectDependencyForEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ObjectDependencyUtil.cpp, строка 316 · function

```
UObject * UE::LevelSnapshots::Private::ResolveObjectDependencyForEditorWorld(FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,int32 ObjectPathIndex,const FString & LocalisationNamespace,const FPropertySelectionMap & SelectionMap)
```

Границы Ctags · строки 316–350

```
318 Если (!ensure(WorldData.SerializedObjectReferences.IsValidIndex(ObjectPathIndex)))
320   Возвращает nullptr
323 Объявляет — const FSoftObjectPath& OriginalObjectPath = WorldData.SerializedObjectReferences[ObjectPathIndex];
324 Объявляет — bool bIsPathToActorSubobject;
325 Объявляет — const TOptional<TNonNullPtr<FActorSnapshotData>> SnapshotData = FindSavedActorDataUsingObjectPath(WorldData.ActorData, OriginalObjectPath, bIsPathToActorSubobject);
328 Объявляет — const bool bIsExternalAssetReference = !SnapshotData.IsSet();
329 Если (bIsExternalAssetReference)
331   Возвращает Internal::ResolveExternalReference(OriginalObjectPath)
335 Объявляет — UObject* ResolvedObject = OriginalObjectPath.ResolveObject();
336 Если (ResolvedObject && (ResolvedObject->IsA<AActor>() || ResolvedObject->IsA<UActorComponent>()))
339   Возвращает IsValid(ResolvedObject) ? ResolvedObject : nullptr
342 Если (FSubobjectSnapshotData* const SubobjectData = WorldData.Subobjects.Find(ObjectPathIndex))
344   Возвращает Internal::SerializeOrCreateSubobjectForEditorWorld(WorldData, *SubobjectData, Cache, ResolvedObject, OriginalObjectPath, LocalisationNamespace, SelectionMap)
348 Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Trying to resolve a subobject but found no associated object data.")
349 Возвращает ResolvedObject
```

<a id="sym-883430"></a>

## UE::LevelSnapshots::Private::ResolveObjectDependencyForClassDefaultObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ObjectDependencyUtil.cpp, строка 352 · function

```
UObject * UE::LevelSnapshots::Private::ResolveObjectDependencyForClassDefaultObject(FWorldSnapshotData & WorldData,int32 ObjectPathIndex,UObject * CurrentValue)
```

Границы Ctags · строки 352–360

```
354 Если (ensure(WorldData.SerializedObjectReferences.IsValidIndex(ObjectPathIndex)))
356   Объявляет — const FSoftObjectPath& OriginalObjectPath = WorldData.SerializedObjectReferences[ObjectPathIndex];
357   Возвращает Internal::ResolveExternalReference(OriginalObjectPath)
359 Возвращает nullptr
```

<a id="sym-883431"></a>

## UE::LevelSnapshots::Private::AddObjectDependency

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ObjectDependencyUtil.cpp, строка 362 · function

```
int32 UE::LevelSnapshots::Private::AddObjectDependency(FWorldSnapshotData & WorldData,UObject * ReferenceFromOriginalObject,bool bCheckWhetherSubobject)
```

Границы Ctags · строки 362–377

```
365 Объявляет — const int32 Result = Internal::AddOrFindObjectReference(WorldData, ReferenceFromOriginalObject);
367 Объявляет — const AActor* OwningActor = bCheckWhetherSubobject && ReferenceFromOriginalObject ? ReferenceFromOriginalObject->GetTypedOuter<AActor>() : nullptr;
368 Если (OwningActor // This handles the rare case that ReferenceFromOriginalObject is a reference to a subobject of a CDO actor or in a Blueprint. // In that case, ReferenceFromOriginalObject is not actually a real world object, hence not a subobject we want to save. && !OwningActor->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
373   Вызывает Internal::AddSubobjectDependencyInternal(WorldData, ReferenceFromOriginalObject, Result)
376 Возвращает Result
```

<a id="sym-883432"></a>

## UE::LevelSnapshots::Private::AddCustomSubobjectDependency

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ObjectDependencyUtil.cpp, строка 379 · function

```
int32 UE::LevelSnapshots::Private::AddCustomSubobjectDependency(FWorldSnapshotData & WorldData,UObject * ReferenceFromOriginalObject)
```

Границы Ctags · строки 379–398

```
381 Если (!ensure(ReferenceFromOriginalObject))
383   Возвращает INDEX_NONE
386 Объявляет — const int32 SubobjectIndex = Internal::AddOrFindObjectReference(WorldData, ReferenceFromOriginalObject);
387 Если (WorldData.CustomSubobjectSerializationData.Find(SubobjectIndex) == nullptr)
389   Вызывает WorldData.CustomSubobjectSerializationData.Add(SubobjectIndex)
391 Иначе
393   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Object %ls was already added as dependency. Investigate", *ReferenceFromOriginalObject->GetName())
394   Вызывает UE_DEBUG_BREAK()
397 Возвращает SubobjectIndex
```

<a id="sym-883433"></a>

## UE::LevelSnapshots::Private::FindCustomSubobjectData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ObjectDependencyUtil.cpp, строка 400 · function

```
FCustomSerializationData * UE::LevelSnapshots::Private::FindCustomSubobjectData(FWorldSnapshotData & WorldData,const FSoftObjectPath & ReferenceFromOriginalObject)
```

Границы Ctags · строки 400–404

```
402 Объявляет — const int32 SubobjectIndex = WorldData.SerializedObjectReferences.Find(ReferenceFromOriginalObject);
403 Возвращает WorldData.CustomSubobjectSerializationData.Find(SubobjectIndex)
```

<a id="sym-883434"></a>

## UE::LevelSnapshots::Private::FindCustomActorOrSubobjectData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ObjectDependencyUtil.cpp, строка 406 · function

```
const FCustomSerializationData * UE::LevelSnapshots::Private::FindCustomActorOrSubobjectData(const FWorldSnapshotData & WorldData,UObject * OriginalObject)
```

Границы Ctags · строки 406–427

```
409 Если (const FActorSnapshotData* SavedActorData = WorldData.ActorData.Find(OriginalObject))
411   Возвращает &SavedActorData->CustomActorSerializationData
413 Если (Cast<AActor>(OriginalObject))
416   Возвращает nullptr
420 Объявляет — const int32 ObjectReferenceIndex = WorldData.SerializedObjectReferences.Find(OriginalObject);
421 Если (ObjectReferenceIndex != INDEX_NONE)
423   Возвращает WorldData.CustomSubobjectSerializationData.Find(ObjectReferenceIndex)
426 Возвращает nullptr
```

<a id="sym-883435"></a>

## UE::LevelSnapshots::Private::ResolveObjectDependencyForSnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ObjectDependencyUtil.h, строка 18 · prototype

```
UObject * UE::LevelSnapshots::Private::ResolveObjectDependencyForSnapshotWorld(FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,int32 ObjectPathIndex,const FProcessObjectDependency & ProcessObjectDependency,const FString & LocalisationNamespace)
```

[Разбор связанной реализации](symbols-0884.md#sym-883428)

Комментарий исходника

```
Resolves an object dependency for use in the snapshot world. If the object is a subobject, it gets fully serialized.
```

<a id="sym-883436"></a>

## UE::LevelSnapshots::Private::ResolveObjectDependencyForEditorWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ObjectDependencyUtil.h, строка 27 · prototype

```
UObject * UE::LevelSnapshots::Private::ResolveObjectDependencyForEditorWorld(FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,int32 ObjectPathIndex,const FString & LocalisationNamespace,const FPropertySelectionMap & SelectionMap)
```

[Разбор связанной реализации](symbols-0884.md#sym-883429)

Комментарий исходника

```
Resolves an object dependency for use in the editor world. If the object is a subobject, it is serialized.
Steps for serializing subobject:
 - If an equivalent object with the saved name and class exists, use that and serialize the properties in SelectionMap into it.
 - If object does not exist, allocate a new object and serialize all properties into it
 - If object exists but has different class, skip. Return null.
```

<a id="sym-883437"></a>

## UE::LevelSnapshots::Private::ResolveObjectDependencyForClassDefaultObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ObjectDependencyUtil.h, строка 35 · prototype

```
UObject * UE::LevelSnapshots::Private::ResolveObjectDependencyForClassDefaultObject(FWorldSnapshotData & WorldData,int32 ObjectPathIndex,UObject * CurrentValue)
```

[Разбор связанной реализации](symbols-0884.md#sym-883430)

Комментарий исходника

```
Resolves an object depedency when restoring a class default object. Simply resolves without further checks.
@param WorldData Snapshot data
@param ObjectPathIndex Identifier the reference in FWorldSnapshotData::SerializedObjectReferences
@param CurrentValue The value currently saved in the uproperty that we're resolving for
```

<a id="sym-883438"></a>

## UE::LevelSnapshots::Private::AddObjectDependency

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ObjectDependencyUtil.h, строка 45 · prototype

```
int32 UE::LevelSnapshots::Private::AddObjectDependency(FWorldSnapshotData & WorldData,UObject * ReferenceFromOriginalObject,bool bCheckWhetherSubobject=true)
```

[Разбор связанной реализации](symbols-0884.md#sym-883431)

Комментарий исходника

```
Saves the object's path. Intended for external objects, e.g. to UMaterial in the content browser.

@param ReferenceFromOriginalObject The reference as it was found in a property in the editor world
@param bCheckWhetherSubobject If true, this will check the the object is a subobject of an actor and call AddSubobjectDependency.
```

<a id="sym-883439"></a>

## UE::LevelSnapshots::Private::AddCustomSubobjectDependency

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ObjectDependencyUtil.h, строка 54 · prototype

```
int32 UE::LevelSnapshots::Private::AddCustomSubobjectDependency(FWorldSnapshotData & WorldData,UObject * ReferenceFromOriginalObject)
```

[Разбор связанной реализации](symbols-0884.md#sym-883432)

Комментарий исходника

```
Adds a subobject to SerializedObjectReferences and CustomSubobjectSerializationData.
@return A valid index in SerializedObjectReferences and the corresponding subobject data.
```

<a id="sym-883440"></a>

## UE::LevelSnapshots::Private::FindCustomSubobjectData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ObjectDependencyUtil.h, строка 57 · prototype

```
FCustomSerializationData * UE::LevelSnapshots::Private::FindCustomSubobjectData(FWorldSnapshotData & WorldData,const FSoftObjectPath & ReferenceFromOriginalObject)
```

[Разбор связанной реализации](symbols-0884.md#sym-883433)

Комментарий исходника

```
Tries to find custom serialisation data. Use this when you already know that ReferenceFromOriginalObject is not an actor.
```

<a id="sym-883441"></a>

## UE::LevelSnapshots::Private::FindCustomActorOrSubobjectData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/ObjectDependencyUtil.h, строка 60 · prototype

```
const FCustomSerializationData * UE::LevelSnapshots::Private::FindCustomActorOrSubobjectData(const FWorldSnapshotData & WorldData,UObject * OriginalObject)
```

[Разбор связанной реализации](symbols-0884.md#sym-883434)

Комментарий исходника

```
Tries to find custom serialisation data. Use when OriginalObject might be an actor .
```

<a id="sym-883442"></a>

## UE::LevelSnapshots::Private::Internal::GetAllActorsIn

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 44 · prototype

```
TArray<AActor * > UE::LevelSnapshots::Private::Internal::GetAllActorsIn(UWorld * World)
```

[Разбор связанной реализации](symbols-0884.md#sym-883446)

<a id="sym-883443"></a>

## UE::LevelSnapshots::Private::Internal::CaptureSnapshotData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 46 · prototype

```
void UE::LevelSnapshots::Private::Internal::CaptureSnapshotData(const TArray<AActor * > & ActorsInWorld,FWorldSnapshotData & SnapshotData)
```

[Разбор связанной реализации](symbols-0884.md#sym-883449)

<a id="sym-883444"></a>

## UE::LevelSnapshots::Private::Internal::ComputeActorHashes

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 47 · prototype

```
void UE::LevelSnapshots::Private::Internal::ComputeActorHashes(const TArray<AActor * > & ActorsInWorld,FWorldSnapshotData & SnapshotData)
```

[Разбор связанной реализации](symbols-0884.md#sym-883453)

<a id="sym-883445"></a>

## UE::LevelSnapshots::Private::SnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 50 · function

```
FWorldSnapshotData UE::LevelSnapshots::Private::SnapshotWorld(UWorld * World)
```

Границы Ctags · строки 50–66

```
52 Объявляет — FScopedSlowTask TakeSnapshotTask(2.f, LOCTEXT("TakeSnapshotKey", "Take snapshot"));
53 Вызывает TakeSnapshotTask.MakeDialogDelayed(1.f)
55 Объявляет — const TArray<AActor*> ActorsInWorld = Internal::GetAllActorsIn(World);
56 Объявляет — FWorldSnapshotData SnapshotData;
57 Вызывает SnapshotData.SnapshotVersionInfo.Initialize()
59 Вызывает TakeSnapshotTask.EnterProgressFrame(1.f)
60 Вызывает Internal::CaptureSnapshotData(ActorsInWorld, SnapshotData)
62 Вызывает TakeSnapshotTask.EnterProgressFrame(1.f)
63 Вызывает Internal::ComputeActorHashes(ActorsInWorld, SnapshotData)
65 Возвращает MoveTemp(SnapshotData)
```

<a id="sym-883446"></a>

## UE::LevelSnapshots::Private::Internal::GetAllActorsIn

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 70 · function

```
TArray<AActor * > UE::LevelSnapshots::Private::Internal::GetAllActorsIn(UWorld * World)
```

AST · строки 70–95

```
72 Объявляет — TArray<AActor*> ObjectArray;
74 Объявляет — int32 NumActors = 0;
75 Перебор — for (ULevel* Level : World->GetLevels())
77   Если (Level)
79     Обновляет NumActors операцией += с Level->Actors.Num()
83 Вызывает ObjectArray.Reserve(NumActors)
85 Перебор — for (ULevel* Level : World->GetLevels())
87   Если (Level)
89     Вызывает ObjectArray.Append(Level->Actors)
94 Возвращает MoveTemp(ObjectArray)
```

<a id="sym-883447"></a>

## UE::LevelSnapshots::Private::Internal::SnapshotActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 97 · prototype

```
FActorSnapshotData UE::LevelSnapshots::Private::Internal::SnapshotActor(AActor * OriginalActor,FWorldSnapshotData & WorldData)
```

[Разбор связанной реализации](symbols-0884.md#sym-883451)

<a id="sym-883448"></a>

## UE::LevelSnapshots::Private::Internal::SnapshotComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 98 · prototype

```
TOptional<FComponentSnapshotData> UE::LevelSnapshots::Private::Internal::SnapshotComponent(UActorComponent * OriginalComponent)
```

[Разбор связанной реализации](symbols-0884.md#sym-883452)

<a id="sym-883449"></a>

## UE::LevelSnapshots::Private::Internal::CaptureSnapshotData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 100 · function

```
void UE::LevelSnapshots::Private::Internal::CaptureSnapshotData(const TArray<AActor * > & ActorsInWorld,FWorldSnapshotData & SnapshotData)
```

AST · строки 100–117

```
102 Объявляет — FScopedSlowTask CaptureData(ActorsInWorld.Num(), LOCTEXT("CapturingWorldData", "Capturing data"));
103 Вызывает CaptureData.MakeDialogDelayed(1.f)
105 Объявляет — const bool bShouldLog = ConsoleVariables::CVarLogTimeTakingSnapshots.GetValueOnAnyThread();
106 Объявляет — FConditionalSortedScopedLog SortedLog(bShouldLog);
107 Вызывает Algo::ForEach(ActorsInWorld, [&SnapshotData, &CaptureData, &SortedLog](AActor* Actor) { CaptureData.EnterProgressFrame(); if (Restorability::IsActorDesirableForCapture(Actor)) { FScopedLogItem LogTakeSnapshot = SortedLog.AddScopedLogItem(Actor->GetName()); SnapshotData.ActorData.Add(Actor, Internal::SnapshotActor(Actor, SnapshotData)); } })
```

<a id="sym-883450"></a>

## UE::LevelSnapshots::Private::Internal::CaptureSnapshotData::__anone07499780102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 108 · function

```
UE::LevelSnapshots::Private::Internal::CaptureSnapshotData::__anone07499780102(AActor* Actor)
```

Лямбда AST · строки 108–116

```
107 Захват лямбды — [&SnapshotData, &CaptureData, &SortedLog]
109 Вызывает CaptureData.EnterProgressFrame()
111 Если (Restorability::IsActorDesirableForCapture(Actor))
113   Объявляет — FScopedLogItem LogTakeSnapshot = SortedLog.AddScopedLogItem(Actor->GetName());
114   Вызывает SnapshotData.ActorData.Add(Actor, Internal::SnapshotActor(Actor, SnapshotData))
```

<a id="sym-883451"></a>

## UE::LevelSnapshots::Private::Internal::SnapshotActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 119 · function

```
FActorSnapshotData UE::LevelSnapshots::Private::Internal::SnapshotActor(AActor * OriginalActor,FWorldSnapshotData & WorldData)
```

AST · строки 119–156

```
121 Объявляет — const FString NameToSearchFor = ConsoleVariables::CVarBreakOnSnapshotActor.GetValueOnAnyThread();
122 Если (!NameToSearchFor.IsEmpty() && OriginalActor->GetName().Contains(NameToSearchFor))
124   Вызывает UE_DEBUG_BREAK()
127 Объявляет — FActorSnapshotData Result;
128 Записывает в Result.ClassIndex значение AddClassArchetype(WorldData, OriginalActor)
129 Вызывает FTakeWorldObjectSnapshotArchive::TakeSnapshot(Result.SerializedActorData, WorldData, OriginalActor)
131 Вызывает TakeSnapshotOfActorCustomSubobjects(OriginalActor, Result.CustomActorSerializationData, WorldData)
133 Объявляет — TInlineComponentArray<UActorComponent*> Components;
134 Вызывает OriginalActor->GetComponents(Components)
135 Перебор — for (UActorComponent* Comp : Components)
137   Если (!Restorability::IsComponentDesirableForCapture(Comp))
139     Переходит к следующей итерации — continue;
142   Объявляет — TOptional<FComponentSnapshotData> SerializedComponentData = SnapshotComponent(Comp);
143   Если (SerializedComponentData)
145     Объявляет — const int32 ComponentIndex = AddObjectDependency(WorldData, Comp);
146     Вызывает Result.ComponentData.Add(ComponentIndex, *SerializedComponentData)
148     Вызывает TakeSnapshotForSubobject(Comp, WorldData)
152 Ветка препроцессора — #if WITH_EDITORONLY_DATA
153   Записывает в Result.ActorLabel значение OriginalActor->GetActorLabel()
155 Возвращает Result
```

<a id="sym-883452"></a>

## UE::LevelSnapshots::Private::Internal::SnapshotComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 158 · function

```
TOptional<FComponentSnapshotData> UE::LevelSnapshots::Private::Internal::SnapshotComponent(UActorComponent * OriginalComponent)
```

AST · строки 158–168

```
160 Если (OriginalComponent->CreationMethod == EComponentCreationMethod::UserConstructionScript)
162   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Components created dynamically in the construction script are not supported (%ls). Skipping...", *OriginalComponent->GetPathName())
163   Возвращает {}
165 Объявляет — FComponentSnapshotData Result;
166 Записывает в Result.CreationMethod значение OriginalComponent->CreationMethod
167 Возвращает Result
```

<a id="sym-883453"></a>

## UE::LevelSnapshots::Private::Internal::ComputeActorHashes

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 170 · function

```
void UE::LevelSnapshots::Private::Internal::ComputeActorHashes(const TArray<AActor * > & ActorsInWorld,FWorldSnapshotData & SnapshotData)
```

AST · строки 170–184

```
172 Объявляет — FScopedSlowTask ComputeHash(1.f, LOCTEXT("ComputingDataHashes", "Computing hashes"));
173 Вызывает ComputeHash.MakeDialogDelayed(1.f)
176 Вызывает ParallelFor(ActorsInWorld.Num(), [&SnapshotData, &ActorsInWorld](int32 Index) { AActor* Actor = ActorsInWorld[Index]; if (Restorability::IsActorDesirableForCapture(Actor)) { PopulateActorHash(SnapshotData.ActorData[Actor].Hash, Actor); } })
```

<a id="sym-883454"></a>

## UE::LevelSnapshots::Private::Internal::ComputeActorHashes::__anone07499780202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 177 · function

```
UE::LevelSnapshots::Private::Internal::ComputeActorHashes::__anone07499780202(int32 Index)
```

Лямбда AST · строки 177–183

```
176 Захват лямбды — [&SnapshotData, &ActorsInWorld]
178 Объявляет — AActor* Actor = ActorsInWorld[Index];
179 Если (Restorability::IsActorDesirableForCapture(Actor))
181   Вызывает PopulateActorHash(SnapshotData.ActorData[Actor].Hash, Actor)
```

<a id="sym-883455"></a>

## UE::LevelSnapshots::Private::Internal::PreloadClassesForRestore

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 189 · prototype

```
void UE::LevelSnapshots::Private::Internal::PreloadClassesForRestore(FWorldSnapshotData & WorldData,const FPropertySelectionMap & SelectionMap)
```

[Разбор связанной реализации](symbols-0884.md#sym-883464)

<a id="sym-883456"></a>

## UE::LevelSnapshots::Private::Internal::ApplyToWorld_HandleRemovingActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 190 · prototype

```
void UE::LevelSnapshots::Private::Internal::ApplyToWorld_HandleRemovingActors(UWorld * WorldToApplyTo,const FPropertySelectionMap & PropertiesToSerialize)
```

[Разбор связанной реализации](symbols-0884.md#sym-883465)

<a id="sym-883457"></a>

## UE::LevelSnapshots::Private::Internal::ApplyToWorld_HandleRecreatingActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 191 · prototype

```
void UE::LevelSnapshots::Private::Internal::ApplyToWorld_HandleRecreatingActors(FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,TSet<AActor * > & EvaluatedActors,UPackage * LocalisationSnapshotPackage,const FPropertySelectionMap & PropertiesToSerialize)
```

[Разбор связанной реализации](symbols-0884.md#sym-883468)

<a id="sym-883458"></a>

## UE::LevelSnapshots::Private::Internal::ApplyToWorld_HandleSerializingMatchingActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 192 · prototype

```
void UE::LevelSnapshots::Private::Internal::ApplyToWorld_HandleSerializingMatchingActors(FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,TSet<AActor * > & EvaluatedActors,const TArray<FSoftObjectPath> & SelectedPaths,UPackage * LocalisationSnapshotPackage,const FPropertySelectionMap & PropertiesToSerialize)
```

[Разбор связанной реализации](symbols-0884.md#sym-883471)

<a id="sym-883459"></a>

## UE::LevelSnapshots::Private::Internal::FScopedEditorSelectionClearer::FScopedEditorSelectionClearer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 199 · function

```
UE::LevelSnapshots::Private::Internal::FScopedEditorSelectionClearer::FScopedEditorSelectionClearer()
```

AST · строки 199–203

```
201 Вызывает GEditor->GetSelectionStateOfLevel(SelectionStateOfLevel)
202 Вызывает GEditor->SelectNone(true, true, false)
```

<a id="sym-883460"></a>

## UE::LevelSnapshots::Private::Internal::FScopedEditorSelectionClearer::~FScopedEditorSelectionClearer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 205 · function

```
UE::LevelSnapshots::Private::Internal::FScopedEditorSelectionClearer::~FScopedEditorSelectionClearer()
```

Передаёт управление GEditor->SetSelectionStateOfLevel с аргументами SelectionStateOfLevel. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает GEditor->SetSelectionStateOfLevel(SelectionStateOfLevel)
```

<a id="sym-883461"></a>

## UE::LevelSnapshots::Private::ApplyToWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 213 · function

```
void UE::LevelSnapshots::Private::ApplyToWorld(FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,UWorld * WorldToApplyTo,UPackage * LocalisationSnapshotPackage,const FPropertySelectionMap & PropertiesToSerialize,TFunctionRef<void ()> OnPreApply,TFunctionRef<void ()> OnPostApply)
```

Границы Ctags с фрагментами · строки 213–265

```
222 Вызывает check(WorldToApplyTo)
224 Объявляет — const TArray<FSoftObjectPath> SelectedPaths = PropertiesToSerialize.GetKeys();
225 Объявляет — const int32 NumActorsToRecreate = PropertiesToSerialize.GetDeletedActorsToRespawn().Num();
226 Объявляет — const int32 NumMatchingActors = SelectedPaths.Num();
227 Объявляет — FScopedSlowTask ApplyToWorldTask(NumActorsToRecreate + NumMatchingActors, LOCTEXT("ApplyToWorldKey", "Apply to world"));
228 Вызывает ApplyToWorldTask.MakeDialogDelayed(1.f, true)
231 Вызывает Internal::PreloadClassesForRestore(WorldData, PropertiesToSerialize)
233 Ветка препроцессора — #if WITH_EDITOR
235   Объявляет — Internal::FScopedEditorSelectionClearer RestoreSelection;
236   Объявляет — FScopedTransaction Transaction(LOCTEXT("ApplyToWorldKey", "Apply to world"));
240 Вызывает OnPreApply()
241 Операция — ON_SCOPE_EXIT { OnPostApply(); }
244 Цикл — for (auto SubobjectIt = Cache.SubobjectCache.CreateIterator(); SubobjectIt; ++SubobjectIt)
246   Вызывает SubobjectIt->Value.EditorObject.Reset()
249 Вызывает Internal::ApplyToWorld_HandleRemovingActors(WorldToApplyTo, PropertiesToSerialize)
251 Объявляет — TSet<AActor*> EvaluatedActors;
252 Вызывает ApplyToWorldTask.EnterProgressFrame(NumActorsToRecreate)
253 Вызывает Internal::ApplyToWorld_HandleRecreatingActors(WorldData, Cache, EvaluatedActors, LocalisationSnapshotPackage, PropertiesToSerialize)
255 Вызывает ApplyToWorldTask.EnterProgressFrame(NumMatchingActors)
256 Вызывает Internal::ApplyToWorld_HandleSerializingMatchingActors(WorldData, Cache, EvaluatedActors, SelectedPaths, LocalisationSnapshotPackage, PropertiesToSerialize)
259 Ветка препроцессора — #if WITH_EDITOR
260   Если (GUnrealEd)
262     Вызывает GUnrealEd->UpdatePivotLocationForSelection()
```

<a id="sym-883462"></a>

## UE::LevelSnapshots::Private::HasSavedComponentData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 267 · function

```
bool UE::LevelSnapshots::Private::HasSavedComponentData(const FWorldSnapshotData & WorldData,const FSoftObjectPath & WorldActorPath,const UActorComponent * EditorOrSnapshotComponent)
```

Границы Ctags · строки 267–294

```
269 Объявляет — const FActorSnapshotData* ActorData = WorldData.ActorData.Find(WorldActorPath);
270 Если (!ActorData)
272   Возвращает false
275 Объявляет — const FString ComponentName = EditorOrSnapshotComponent->GetName();
276 Объявляет — const int32 ComponentDataIndex = [&WorldData, ActorData, ComponentName]() -> int32 { // For better performance, instead of iterating through all elements in FWorldSnapshotData::SerializedObjectReferences we can use FActorSnapshotData::ComponentData as hint for (const TPair<int32, FComponentSnapshotData>& ComponentData : ActorData->ComponentData) { if (ensure(WorldData.SerializedObjectReferences.IsValidIndex(ComponentData.Key)) && ExtractLastSubobjectName(WorldData.SerializedObjectReferences[ComponentData.Key]) == ComponentName) { return ComponentData.Key; } } return INDEX_NONE; }();
290 Объявляет — const FSubobjectSnapshotData* ComponentData = WorldData.Subobjects.Find(ComponentDataIndex);
291 Возвращает ComponentData && ensureMsgf(ComponentDataIndex != INDEX_NONE, TEXT("Did not expect FWorldSnapshotData::Subobjects to contain INDEX_NONE. Investigate.")) && ComponentData->SerializedData.Num() > 0
```

<a id="sym-883463"></a>

## UE::LevelSnapshots::Private::HasSavedComponentData::__anone07499780302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 277 · function

```
int32 UE::LevelSnapshots::Private::HasSavedComponentData::__anone07499780302()
```

Лямбда AST · строки 277–288

```
276 Захват лямбды — [&WorldData, ActorData, ComponentName]
279 Перебор — for (const TPair<int32, FComponentSnapshotData>& ComponentData : ActorData->ComponentData)
281   Если (ensure(WorldData.SerializedObjectReferences.IsValidIndex(ComponentData.Key)) && ExtractLastSubobjectName(WorldData.SerializedObjectReferences[ComponentData.Key]) == ComponentName)
284     Возвращает ComponentData.Key
287 Возвращает INDEX_NONE
```

<a id="sym-883464"></a>

## UE::LevelSnapshots::Private::Internal::PreloadClassesForRestore

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 298 · function

```
void UE::LevelSnapshots::Private::Internal::PreloadClassesForRestore(FWorldSnapshotData & WorldData,const FPropertySelectionMap & SelectionMap)
```

AST · строки 298–318

```
300 Объявляет — FScopedSlowTask PreloadClasses(WorldData.ActorData.Num(), LOCTEXT("ApplyToWorld.PreloadClasses", "Preloading classes..."));
301 Вызывает PreloadClasses.MakeDialogDelayed(1.f, false)
304 Перебор — for (const FSoftObjectPath& OriginalRemovedActorPath : SelectionMap.GetDeletedActorsToRespawn())
306   Вызывает PreloadClasses.EnterProgressFrame()
308   Объявляет — FActorSnapshotData* ActorSnapshot = WorldData.ActorData.Find(OriginalRemovedActorPath);
309   Если (ensure(ActorSnapshot))
311     Объявляет — const FSoftClassPath ClassPath = GetClass(*ActorSnapshot, WorldData);
312     Объявляет — UClass* ActorClass = ClassPath.TryLoadClass<AActor>();
313     Вызывает UE_CLOGF(ActorClass == nullptr, LogLevelSnapshots, Warning, "Failed to resolve class '%ls'. Was it removed?", *ClassPath.ToString())
```

<a id="sym-883465"></a>

## UE::LevelSnapshots::Private::Internal::ApplyToWorld_HandleRemovingActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 320 · function

```
void UE::LevelSnapshots::Private::Internal::ApplyToWorld_HandleRemovingActors(UWorld * WorldToApplyTo,const FPropertySelectionMap & PropertiesToSerialize)
```

AST с фрагментами · строки 320–382

```
322 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(ApplyToWorld_RemoveActors)
324 Ветка препроцессора — #if WITH_EDITOR
325   Объявляет — const TSet<TWeakObjectPtr<AActor>>& ActorsToDespawn = PropertiesToSerialize.GetNewActorsToDespawn();
326   Объявляет — const bool bShouldDespawnActors = ActorsToDespawn.Num() > 0;
327   Если (!bShouldDespawnActors || !ensure(GUnrealEd))
329     Завершает вызов без значения
333   Вызывает FEditorDelegates::OnDeleteActorsBegin.Broadcast()
335   Объявляет — FLevelSnapshotsModule& Module = FLevelSnapshotsModule::GetInternalModuleInstance();
336   Объявляет — TArray<AActor*> ActorsToDelete;
338   Объявляет — TArray<AActor*> UserManagedActors;
339   Вызывает ActorsToDelete.Reserve(ActorsToDespawn.Num())
340   Перебор — for (const TWeakObjectPtr<AActor>& ActorToDespawn : ActorsToDespawn)
342     Если (!ActorToDespawn.IsValid())
344       Переходит к следующей итерации — continue;
347     Вызывает Module.OnPreRemoveActor({ PropertiesToSerialize, ActorToDespawn.Get() })
348     Если (FText Dummy; ActorToDespawn->CanDeleteSelectedActor(Dummy))
350       Вызывает ActorsToDelete.Add(ActorToDespawn.Get())
352     Иначе
354       Вызывает UserManagedActors.Add(ActorToDespawn.Get())
359   Объявляет — constexpr bool bVerifyDeletionCanHappen = true;
360   Объявляет — constexpr bool bWarnAboutReferences = false;
361   Вызывает GUnrealEd->DeleteActors(ActorsToDelete, WorldToApplyTo, GUnrealEd->GetSelectedActors()->GetElementSelectionSet(), bVerifyDeletionCanHappen, bWarnAboutReferences, bWarnAboutReferences)
363   Перебор — for (AActor* UserManagedActor : UserManagedActors)
365     Вызывает UserManagedActor->GetWorld()->EditorDestroyActor(UserManagedActor, true)
369   Вызывает FEditorDelegates::OnDeleteActorsEnd.Broadcast()
370   Ветка препроцессора — #else
372     Перебор — for (const TWeakObjectPtr<AActor>& ActorToDespawn: PropertiesToSerialize.GetNewActorsToDespawn())
374       Если (ensureMsgf(ActorToDespawn.IsValid(), TEXT("Actor became invalid since selection set was created")))
376         Вызывает ActorToDespawn->Destroy(true, true)
381 Вызывает Module.OnPostRemoveActors({ PropertiesToSerialize })
```

<a id="sym-883466"></a>

## UE::LevelSnapshots::Private::Internal::HandleNameClash

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 384 · prototype

```
bool UE::LevelSnapshots::Private::Internal::HandleNameClash(const FSoftObjectPath & OriginalRemovedActorPath)
```

[Разбор связанной реализации](symbols-0884.md#sym-883469)

<a id="sym-883467"></a>

## UE::LevelSnapshots::Private::Internal::ExtractActorName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 385 · prototype

```
FString UE::LevelSnapshots::Private::Internal::ExtractActorName(const FSoftObjectPath & OriginalRemovedActorPath)
```

[Разбор связанной реализации](symbols-0884.md#sym-883470)

<a id="sym-883468"></a>

## UE::LevelSnapshots::Private::Internal::ApplyToWorld_HandleRecreatingActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 387 · function

```
void UE::LevelSnapshots::Private::Internal::ApplyToWorld_HandleRecreatingActors(FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,TSet<AActor * > & EvaluatedActors,UPackage * LocalisationSnapshotPackage,const FPropertySelectionMap & PropertiesToSerialize)
```

AST · строки 387–517

```
389 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(ApplyToWorld_RecreateActors)
391 Объявляет — FScopedSlowTask RecreateActors(PropertiesToSerialize.GetDeletedActorsToRespawn().Num() * 2, LOCTEXT("ApplyToWorld.RecreateActorsKey", "Re-creating actors"));
392 Вызывает RecreateActors.MakeDialogDelayed(1.f, false)
394 Объявляет — const bool bShouldLog = ConsoleVariables::CVarLogTimeRecreatingActors.GetValueOnAnyThread();
395 Объявляет — FLevelSnapshotsModule& Module = FLevelSnapshotsModule::GetInternalModuleInstance();
396 Объявляет — TMap<FSoftObjectPath, AActor*> RecreatedActors;
400 Объявляет — FConditionalSortedScopedLog AllocationLog(bShouldLog, TEXT("Recreation - allocation"));
401 Перебор — for (const FSoftObjectPath& OriginalRemovedActorPath : PropertiesToSerialize.GetDeletedActorsToRespawn())
403   Объявляет — const FString ActorName = ExtractActorName(OriginalRemovedActorPath);
404   Объявляет — FScopedLogItem TimedLog = AllocationLog.AddScopedLogItem(ActorName, bShouldLog);
405   Вызывает RecreateActors.EnterProgressFrame(1, FText::FromString(FString::Printf(TEXT("Allocating %s for recreation"), *ActorName)))
407   Объявляет — FActorSnapshotData* ActorSnapshot = WorldData.ActorData.Find(OriginalRemovedActorPath);
408   Если (!ensure(ActorSnapshot))
410     Переходит к следующей итерации — continue;
413   Объявляет — const FSoftClassPath ClassPath = GetClass(*ActorSnapshot, WorldData);
414   Объявляет — UClass* ActorClass = ClassPath.TryLoadClass<AActor>();
415   Если (!ActorClass)
417     Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Skipping recreation of %ls due to missing class", *OriginalRemovedActorPath.ToString())
418     Переходит к следующей итерации — continue;
421   Если (!HandleNameClash(OriginalRemovedActorPath))
423     Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Skipping recreation of %ls due to name clash", *OriginalRemovedActorPath.ToString())
424     Переходит к следующей итерации — continue;
428   Объявляет — const FSoftObjectPath PathToOwningWorldAsset = OriginalRemovedActorPath.GetAssetPathString();
429   Объявляет — UObject* UncastWorld = PathToOwningWorldAsset.ResolveObject();
430   Если (!UncastWorld)
434     Вызывает UE_LOGF(LogLevelSnapshots, Error, "Failed to resolve world '%ls'", *PathToOwningWorldAsset.ToString())
435     Переходит к следующей итерации — continue;
439   Если (UWorld* OwningLevelWorld = ExactCast<UWorld>(UncastWorld))
441     Объявляет — ULevel* OverrideLevel = OwningLevelWorld->PersistentLevel;
443     Объявляет — const FName ActorFName = *ActorName;
444     Объявляет — FActorSpawnParameters SpawnParameters;
446     Записывает в SpawnParameters.bNoFail значение true
447     Записывает в SpawnParameters.Name значение ActorFName
448     Записывает в SpawnParameters.OverrideLevel значение OverrideLevel
449     Записывает в SpawnParameters.NameMode значение FActorSpawnParameters::ESpawnActorNameMode::Required_ErrorAndReturnNull
450     Записывает в SpawnParameters.bDeferConstruction значение true
452     Записывает в SpawnParameters.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
453     Записывает в SpawnParameters.ObjectFlags значение ActorSnapshot->SerializedActorData.GetObjectFlags() // Was wrongly saved for some very old snapshots - if this causes trouble at some point ... consider just deprecating the old snapshots // Note that non-transactional actors cannot be removed from the world (so if you recreate and then remove using Level Snapshots it won't work) | RF_Transactional
458     Вызывает Module.OnPreCreateActor(OwningLevelWorld, ActorClass, SpawnParameters)
459     Вызывает ensureMsgf(SpawnParameters.bNoFail && SpawnParameters.Name == ActorFName && SpawnParameters.OverrideLevel == OverrideLevel && SpawnParameters.NameMode == FActorSpawnParameters::ESpawnActorNameMode::Required_ErrorAndReturnNull && SpawnParameters.bDeferConstruction, TEXT("You cannot override these properties!"))
464     Записывает в SpawnParameters.bNoFail значение true
465     Записывает в SpawnParameters.Name значение ActorFName
466     Записывает в SpawnParameters.OverrideLevel значение OverrideLevel
467     Записывает в SpawnParameters.NameMode значение FActorSpawnParameters::ESpawnActorNameMode::Required_ErrorAndReturnNull
468     Записывает в SpawnParameters.bDeferConstruction значение true
470     Если (AActor* RecreatedActor = OwningLevelWorld->SpawnActor(ActorClass, nullptr, SpawnParameters))
473       Ветка препроцессора — #if WITH_EDITOR
475         Если (ActorSnapshot->ActorLabel.IsEmpty())
478           Вызывает RecreatedActor->SetActorLabel(RecreatedActor->GetName())
480         Иначе
482           Вызывает RecreatedActor->SetActorLabel(ActorSnapshot->ActorLabel)
485       Вызывает RecreatedActor->FinishSpawning(RecreatedActor->GetActorTransform())
486       Вызывает Module.OnPostRecreateActor(RecreatedActor)
487       Вызывает RecreatedActors.Add(OriginalRemovedActorPath, RecreatedActor)
495 Объявляет — FConditionalSortedScopedLog SerializationLog(bShouldLog, TEXT("Recreation - serialization"));
496 Перебор — for (const FSoftObjectPath& OriginalRemovedActorPath : PropertiesToSerialize.GetDeletedActorsToRespawn())
498   Объявляет — const FString ActorName = ExtractActorName(OriginalRemovedActorPath);
499   Объявляет — FScopedLogItem TimedLog = SerializationLog.AddScopedLogItem(ActorName, bShouldLog);
500   Вызывает RecreateActors.EnterProgressFrame(1, FText::FromString(FString::Printf(TEXT("Serializing recreated %s"), *ActorName)))
502   Если (FActorSnapshotData* ActorSnapshot = WorldData.ActorData.Find(OriginalRemovedActorPath))
504     Если (AActor** RecreatedActor = RecreatedActors.Find(OriginalRemovedActorPath))
507       Вызывает EvaluatedActors.Add(*RecreatedActor)
508       Вызывает UE::LevelSnapshots::Private::RestoreIntoRecreatedEditorWorldActor(*RecreatedActor, *ActorSnapshot, WorldData, Cache, LocalisationSnapshotPackage, PropertiesToSerialize)
510     Иначе
512       Вызывает UE_LOGF(LogLevelSnapshots, Error, "Failed to recreate actor %ls", *OriginalRemovedActorPath.ToString())
```

<a id="sym-883469"></a>

## UE::LevelSnapshots::Private::Internal::HandleNameClash

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 519 · function

```
bool UE::LevelSnapshots::Private::Internal::HandleNameClash(const FSoftObjectPath & OriginalRemovedActorPath)
```

AST · строки 519–558

```
521 Объявляет — UObject* FoundObject = FindObject<UObject>(nullptr, *OriginalRemovedActorPath.ToString());
522 Если (!FoundObject)
524   Возвращает true
528 Объявляет — UActorComponent* AsComponent = Cast<UActorComponent>(FoundObject);
529 Объявляет — AActor* AsActor = AsComponent ? AsComponent->GetOwner() : Cast<AActor>(FoundObject);
530 Если (!AsActor)
532   Возвращает false
535 Объявляет — const bool bShouldRename= AsActor != nullptr;
536 Объявляет — const bool bCanDestroy = IsValid(AsActor);
537 Если (bCanDestroy)
539   Вызывает UE_LOGF(LogLevelSnapshots, Verbose, "Handeling name clash for %ls", *OriginalRemovedActorPath.ToString())
541   Ветка препроцессора — #if WITH_EDITOR
542     Вызывает GEditor->SelectActor(AsActor, /*bSelect =*/true, /*bNotifyForActor =*/false, /*bSelectEvenIfHidden =*/true)
543     Объявляет — const bool bVerifyDeletionCanHappen = true;
544     Объявляет — const bool bWarnAboutReferences = false;
545     Вызывает GEditor->edactDeleteSelected(AsActor->GetWorld(), bVerifyDeletionCanHappen, bWarnAboutReferences, bWarnAboutReferences)
546     Ветка препроцессора — #else
547       Вызывает AsActor->Destroy(true, true)
551 Если (bShouldRename)
553   Объявляет — const FName NewName = MakeUniqueObjectName(FoundObject->GetOuter(), FoundObject->GetClass());
554   Возвращает FoundObject->Rename(*NewName.ToString(), nullptr, REN_NonTransactional | REN_DontCreateRedirectors)
557 Возвращает false
```

<a id="sym-883470"></a>

## UE::LevelSnapshots::Private::Internal::ExtractActorName

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 560 · function

```
FString UE::LevelSnapshots::Private::Internal::ExtractActorName(const FSoftObjectPath & OriginalRemovedActorPath)
```

AST · строки 560–569

```
562 Объявляет — const FString& SubObjectPath = OriginalRemovedActorPath.GetSubPathString();
563 Объявляет — const int32 LastDotIndex = SubObjectPath.Find(TEXT("."));
565 Вызывает checkf(LastDotIndex != INDEX_NONE, TEXT("There should always be at least one dot after PersistentLevel"))
566 Объявляет — const int32 NameLength = SubObjectPath.Len() - LastDotIndex - 1;
567 Объявляет — const FString ActorName = SubObjectPath.Right(NameLength);
568 Возвращает ActorName
```

<a id="sym-883471"></a>

## UE::LevelSnapshots::Private::Internal::ApplyToWorld_HandleSerializingMatchingActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.cpp, строка 571 · function

```
void UE::LevelSnapshots::Private::Internal::ApplyToWorld_HandleSerializingMatchingActors(FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,TSet<AActor * > & EvaluatedActors,const TArray<FSoftObjectPath> & SelectedPaths,UPackage * LocalisationSnapshotPackage,const FPropertySelectionMap & PropertiesToSerialize)
```

AST · строки 571–623

```
573 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(ApplyToWorld_SerializeMatchedActors)
575 Объявляет — FScopedSlowTask ExitingActorTask(SelectedPaths.Num(), LOCTEXT("ApplyToWorld.MatchingPropertiesKey", "Writing existing actors"));
576 Вызывает ExitingActorTask.MakeDialogDelayed(1.f, true)
578 Объявляет — const bool bShouldLog = ConsoleVariables::CVarLogTimeRestoringMatchedActors.GetValueOnAnyThread();
579 Объявляет — FConditionalSortedScopedLog SerializationLog(bShouldLog, TEXT("Modified"));
580 Перебор — for (const FSoftObjectPath& SelectedObject : SelectedPaths)
582   Если (ExitingActorTask.ShouldCancel())
584     Завершает вызов без значения
587   Если (SelectedObject.IsValid())
589     Объявляет — AActor* OriginalWorldActor = nullptr;
590     Объявляет — UObject* ResolvedObject = SelectedObject.ResolveObject();
591     Если (AActor* AsActor = Cast<AActor>(ResolvedObject))
593       Записывает в OriginalWorldActor значение AsActor
595     Иначе
595       Если (ResolvedObject)
597         Записывает в OriginalWorldActor значение ResolvedObject->GetTypedOuter<AActor>()
600     Если (!OriginalWorldActor)
602       Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Selection map requested restoration for %ls but the object could not be resolved", *SelectedObject.ToString())
604     Иначе
604       Если (Restorability::IsActorRestorable(OriginalWorldActor) && !EvaluatedActors.Contains(OriginalWorldActor))
606         Объявляет — const FString ActorName = ExtractActorName(OriginalWorldActor);
607         Объявляет — FScopedLogItem TimedLog = SerializationLog.AddScopedLogItem(ActorName, bShouldLog);
608         Вызывает ExitingActorTask.EnterProgressFrame(1, FText::FromString(FString::Printf(TEXT("Serializing matched %s"), *ActorName)))
610         Вызывает EvaluatedActors.Add(OriginalWorldActor)
611         Объявляет — FActorSnapshotData* ActorSnapshot = WorldData.ActorData.Find(OriginalWorldActor);
612         Если (ensure(ActorSnapshot))
614           Вызывает RestoreIntoExistingWorldActor(OriginalWorldActor, *ActorSnapshot, WorldData, Cache, LocalisationSnapshotPackage, PropertiesToSerialize)
617         Переходит к следующей итерации — continue;
621   Вызывает ExitingActorTask.EnterProgressFrame(1)
```

<a id="sym-883472"></a>

## UE::LevelSnapshots::Private::SnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.h, строка 19 · prototype

```
FWorldSnapshotData UE::LevelSnapshots::Private::SnapshotWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0884.md#sym-883445)

Комментарий исходника

```
Captures the state of the world
```

<a id="sym-883473"></a>

## UE::LevelSnapshots::Private::ApplyToWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.h, строка 22 · prototype

```
void UE::LevelSnapshots::Private::ApplyToWorld(FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,UWorld * WorldToApplyTo,UPackage * LocalisationSnapshotPackage,const FPropertySelectionMap & PropertiesToSerialize,TFunctionRef<void ()> OnPreApply,TFunctionRef<void ()> OnPostApply)
```

[Разбор связанной реализации](symbols-0884.md#sym-883461)

Комментарий исходника

```
Applies the saved properties to WorldActor
```

<a id="sym-883474"></a>

## UE::LevelSnapshots::Private::HasSavedComponentData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/Util/WorldDataUtil.h, строка 33 · prototype

```
bool UE::LevelSnapshots::Private::HasSavedComponentData(const FWorldSnapshotData & WorldData,const FSoftObjectPath & WorldActorPath,const UActorComponent * EditorOrSnapshotComponent)
```

[Разбор связанной реализации](symbols-0884.md#sym-883462)

Комментарий исходника

```
Whether the component was saved in the world data
```

<a id="sym-883475"></a>

## FWorldSnapshotData::ForEachOriginalActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/WorldSnapshotData.cpp, строка 16 · function

```
void FWorldSnapshotData::ForEachOriginalActor(TFunctionRef<void (const FSoftObjectPath &,const FActorSnapshotData &)> HandleOriginalActorPath) const
```

AST · строки 16–22

```
18 Цикл — for (auto OriginalPathIt = ActorData.CreateConstIterator(); OriginalPathIt; ++OriginalPathIt)
20   Вызывает HandleOriginalActorPath(OriginalPathIt->Key, OriginalPathIt->Value)
```

<a id="sym-883476"></a>

## FWorldSnapshotData::HasMatchingSavedActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/WorldSnapshotData.cpp, строка 24 · function

```
bool FWorldSnapshotData::HasMatchingSavedActor(const FSoftObjectPath & OriginalObjectPath) const
```

Возвращает результат ActorData.Contains с аргументами OriginalObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает ActorData.Contains(OriginalObjectPath)
```

<a id="sym-883477"></a>

## UE::LevelSnapshots::Private::Internal::CollectActorReferences

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/WorldSnapshotData.cpp, строка 31 · function

```
void UE::LevelSnapshots::Private::Internal::CollectActorReferences(FWorldSnapshotData & WorldData,FArchive & Ar)
```

AST · строки 31–50

```
34 Объявляет — bool bNeedsRehash = false;
35 Цикл — for (auto ActorIt = WorldData.ActorData.CreateIterator(); ActorIt; ++ActorIt)
37   Объявляет — const FSoftObjectPath BeforeSerialization = ActorIt->Key;
38   Операция — Ar << ActorIt->Key
39   Обновляет bNeedsRehash операцией |= с ActorIt->Key != BeforeSerialization
40   Объявляет — FSoftClassPath ClassPath = GetClass(ActorIt->Value, WorldData);
41   Операция — Ar << ClassPath
44 Если (bNeedsRehash)
46   Объявляет — const FMapProperty* MapProperty = CastField<FMapProperty>(FWorldSnapshotData::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FWorldSnapshotData, ActorData)));
47   Объявляет — FScriptMapHelper Helper(MapProperty, &WorldData.ActorData);
48   Вызывает Helper.Rehash()
```

<a id="sym-883478"></a>

## UE::LevelSnapshots::Private::Internal::CollectClassDefaultReferences

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/WorldSnapshotData.cpp, строка 52 · function

```
void UE::LevelSnapshots::Private::Internal::CollectClassDefaultReferences(FWorldSnapshotData & WorldData,FArchive & Ar)
```

AST · строки 52–58

```
54 Цикл — for (auto ClassDefaultIt = WorldData.ClassData.CreateIterator(); ClassDefaultIt; ++ClassDefaultIt)
56   Операция — Ar << ClassDefaultIt->ClassPath
```

<a id="sym-883479"></a>

## UE::LevelSnapshots::Private::Internal::CollectEnums

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/WorldSnapshotData.cpp, строка 60 · function

```
void UE::LevelSnapshots::Private::Internal::CollectEnums(FArchive & Ar)
```

AST · строки 60–73

```
62 Объявляет — TArray<UEnum*> Enums = { StaticEnum<ESnapshotClassFlags>() };
63 Перебор — for (UEnum* Enum : Enums)
65   Объявляет — FName ClassFlagsName = Enum->GetFName();
66   Операция — Ar << ClassFlagsName
67   Цикл — for (int32 i = 0; i < Enum->NumEnums(); ++i)
69     Объявляет — FName ValueName = Enum->GetNameByIndex(i);
70     Операция — Ar << ValueName
```

<a id="sym-883480"></a>

## UE::LevelSnapshots::Private::Internal::CollectReferencesAndNames

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/WorldSnapshotData.cpp, строка 75 · function

```
void UE::LevelSnapshots::Private::Internal::CollectReferencesAndNames(FWorldSnapshotData & WorldData,FArchive & Ar)
```

AST · строки 75–111

```
78 Операция — Ar << WorldData.SerializedObjectReferences
79 Вызывает CollectActorReferences(WorldData, Ar)
80 Вызывает CollectClassDefaultReferences(WorldData, Ar)
83 Операция — Ar << WorldData.SerializedNames
84 Операция — Ar << WorldData.SnapshotVersionInfo.CustomVersions
85 Вызывает CollectEnums(Ar)
88 Цикл — for (int32 i = 0; i < static_cast<int32>(EName::MaxHardcodedNameIndex); ++i)
90   Объявляет — FName HardcodedName(static_cast<EName>(i));
91   Операция — Ar << HardcodedName
94 Объявляет — auto ProcessProperty = [&Ar](const FProperty* Property) { FName PropertyName = Property->GetFName(); Ar << PropertyName; };
99 Объявляет — auto ProcessStruct = [&Ar](UStruct* Struct) { FName StructName = Struct->GetFName(); Ar << StructName; };
105 Вызывает FPropertyIterator(FWorldSnapshotData::StaticStruct(), ProcessProperty, ProcessStruct)
106 Вызывает FPropertyIterator(FSnapshotVersionInfo::StaticStruct(), ProcessProperty, ProcessStruct)
107 Вызывает FPropertyIterator(FActorSnapshotData::StaticStruct(), ProcessProperty, ProcessStruct)
108 Вызывает FPropertyIterator(FSubobjectSnapshotData::StaticStruct(), ProcessProperty, ProcessStruct)
109 Вызывает FPropertyIterator(FCustomSerializationData::StaticStruct(), ProcessProperty, ProcessStruct)
110 Вызывает FPropertyIterator(FClassSnapshotData::StaticStruct(), ProcessProperty, ProcessStruct)
```

<a id="sym-883481"></a>

## UE::LevelSnapshots::Private::Internal::CollectReferencesAndNames::__anon45f1157d0102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/WorldSnapshotData.cpp, строка 95 · function

```
UE::LevelSnapshots::Private::Internal::CollectReferencesAndNames::__anon45f1157d0102(const FProperty* Property)
```

Лямбда AST · строки 95–98

```
94 Захват лямбды — [&Ar]
96 Объявляет — FName PropertyName = Property->GetFName();
97 Операция — Ar << PropertyName
```

<a id="sym-883482"></a>

## UE::LevelSnapshots::Private::Internal::CollectReferencesAndNames::__anon45f1157d0202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/WorldSnapshotData.cpp, строка 100 · function

```
UE::LevelSnapshots::Private::Internal::CollectReferencesAndNames::__anon45f1157d0202(UStruct* Struct)
```

Лямбда AST · строки 100–103

```
99 Захват лямбды — [&Ar]
101 Объявляет — FName StructName = Struct->GetFName();
102 Операция — Ar << StructName
```

<a id="sym-883483"></a>

## UE::LevelSnapshots::Private::Internal::MigrateClassDefaultData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/WorldSnapshotData.cpp, строка 114 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UE::LevelSnapshots::Private::Internal::MigrateClassDefaultData(FWorldSnapshotData & WorldData)
```

AST · строки 114–186

```
116 Объявляет — TMap<FSoftClassPath, int32> PreventDoubleAddition;
119 Цикл — for (auto ActorIt = WorldData.ActorData.CreateIterator(); ActorIt; ++ActorIt)
121   Объявляет — FActorSnapshotData& ActorData = ActorIt->Value;
122   Объявляет — const FSoftClassPath ClassPath = ActorData.ActorClass_DEPRECATED;
123   Вызывает ActorData.ActorClass_DEPRECATED.Reset()
125   Если (const int32* Existing = PreventDoubleAddition.Find(ClassPath))
127     Записывает в ActorData.ClassIndex значение *Existing
128     Переходит к следующей итерации — continue;
131   Объявляет — const FClassDefaultObjectSnapshotData* ClassDefaultData = WorldData.ClassDefaults_DEPRECATED.Find(ClassPath);
132   Если (ClassDefaultData)
134     Объявляет — FClassSnapshotData ClassData;
135     Записывает в ClassData.SerializedData значение ClassDefaultData->SerializedData
136     Записывает в ClassData.ObjectFlags значение ClassDefaultData->ObjectFlags
137     Записывает в ClassData.ClassPath значение ClassPath
139     Объявляет — const int32 ClassIndex = WorldData.ClassData.Add(ClassData);
140     Записывает в ActorData.ClassIndex значение ClassIndex
141     Вызывает PreventDoubleAddition.Add(ClassPath, ClassIndex)
143   Иначе
145     Вызывает checkNoEntry()
150 Цикл — for (auto SubobjectIt = WorldData.Subobjects.CreateIterator(); SubobjectIt; ++SubobjectIt)
152   Объявляет — FSubobjectSnapshotData& SubobjectData = SubobjectIt->Value;
153   Если (SubobjectData.bWasSkippedClass)
155     Переходит к следующей итерации — continue;
158   Объявляет — const FSoftClassPath ClassPath = SubobjectData.Class_DEPRECATED;
159   Вызывает SubobjectData.Class_DEPRECATED.Reset()
161   Если (const int32* Existing = PreventDoubleAddition.Find(ClassPath))
163     Записывает в SubobjectData.ClassIndex значение *Existing
164     Переходит к следующей итерации — continue;
167   Объявляет — const FClassDefaultObjectSnapshotData* ClassDefaultData = WorldData.ClassDefaults_DEPRECATED.Find(ClassPath);
168   Если (ClassDefaultData)
170     Объявляет — FClassSnapshotData ClassData;
171     Записывает в ClassData.SerializedData значение ClassDefaultData->SerializedData
172     Записывает в ClassData.ObjectFlags значение ClassDefaultData->ObjectFlags
173     Записывает в ClassData.ClassPath значение ClassPath
175     Объявляет — const int32 ClassIndex = WorldData.ClassData.Add(ClassData);
176     Записывает в SubobjectData.ClassIndex значение ClassIndex
177     Вызывает PreventDoubleAddition.Add(ClassPath, ClassIndex)
179   Иначе
181     Вызывает checkNoEntry()
185 Вызывает WorldData.ClassDefaults_DEPRECATED.Reset()
```

<a id="sym-883484"></a>

## FWorldSnapshotData::Serialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/WorldSnapshotData.cpp, строка 190 · function

```
bool FWorldSnapshotData::Serialize(FArchive & Ar)
```

AST · строки 190–223

```
192 Объявляет — using namespace UE::LevelSnapshots::Private;
193 Вызывает Ar.UsingCustomVersion(UE::LevelSnapshots::FSnapshotCustomVersion::GUID)
196 Если (Ar.IsObjectReferenceCollector())
198   Вызывает UE::LevelSnapshots::Private::Internal::CollectReferencesAndNames(*this, Ar)
199   Возвращает true
202 Если (Ar.IsSaving())
204   Вызывает UE::LevelSnapshots::Compress(Ar, *this)
205   Возвращает true
208 Если (Ar.IsLoading())
210   Если (Ar.CustomVer(UE::LevelSnapshots::FSnapshotCustomVersion::GUID) >= UE::LevelSnapshots::FSnapshotCustomVersion::OoddleCompression)
212     Вызывает UE::LevelSnapshots::Decompress(Ar, *this)
213     Возвращает true
215   Иначе
218     Возвращает false
222 Возвращает false
```

<a id="sym-883485"></a>

## FWorldSnapshotData::PostSerialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Data/WorldSnapshotData.cpp, строка 225 · function

```
void FWorldSnapshotData::PostSerialize(const FArchive & Ar)
```

AST · строки 225–243

```
227 Объявляет — using namespace UE::LevelSnapshots::Private;
228 Объявляет — using namespace UE::LevelSnapshots::Private::Internal;
230 Если (Ar.IsLoading() && !SnapshotVersionInfo.IsInitialized())
234   Объявляет — const bool bWithoutSnapshotVersion = true;
235   Вызывает SnapshotVersionInfo.Initialize(bWithoutSnapshotVersion)
238 Если (Ar.IsLoading() && Ar.CustomVer(UE::LevelSnapshots::FSnapshotCustomVersion::GUID) < UE::LevelSnapshots::FSnapshotCustomVersion::ClassArchetypeRefactor)
241   Вызывает MigrateClassDefaultData(*this)
```

<a id="sym-883486"></a>

## UE::LevelSnapshots::Private::Internal::AreSubobjectsAllowed

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 26 · function

```
bool UE::LevelSnapshots::Private::Internal::AreSubobjectsAllowed(UObject * SnapshotObject,UObject * WorldObject)
```

AST · строки 26–30

```
28 Возвращает (WorldObject && Restorability::IsSubobjectDesirableForCapture(WorldObject)) || (SnapshotObject && Restorability::IsSubobjectDesirableForCapture(SnapshotObject))
```

<a id="sym-883487"></a>

## UE::LevelSnapshots::Private::Internal::FConditionalHeaderAndFooterLog::FConditionalHeaderAndFooterLog

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 35 · function

```
UE::LevelSnapshots::Private::Internal::FConditionalHeaderAndFooterLog::FConditionalHeaderAndFooterLog(AActor * Actor)
```

AST · строки 35–43

```
37 Объявляет — const bool bLog = ConsoleVariables::CVarLogSelectionMap.GetValueOnAnyThread();
38 Если (bLog)
40   Вызывает UE_LOGF(LogLevel, Log, "=============== %ls ===============", *Actor->GetName())
41   Вызывает UE_LOGF(LogLevel, Log, "Path: %ls", *Actor->GetPathName())
```

<a id="sym-883488"></a>

## UE::LevelSnapshots::Private::Internal::ConditionallyLogSelectionSet

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 46 · function

```
void UE::LevelSnapshots::Private::Internal::ConditionallyLogSelectionSet(const UObject * ForObject,const FPropertySelection & PropertySelection)
```

AST · строки 46–57

```
48 Объявляет — const bool bLog = ConsoleVariables::CVarLogSelectionMap.GetValueOnAnyThread();
49 Если (bLog)
51   Вызывает UE_LOGF(LogLevel, Log, "\t%ls", *ForObject->GetPathName())
52   Перебор — for (const FLevelSnapshotPropertyChain& PropertyChain : PropertySelection.GetSelectedProperties())
54     Вызывает UE_LOGF(LogLevel, Log, "\t\t%ls", *PropertyChain.ToString())
```

<a id="sym-883489"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::Make

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 60 · function

```
UE::LevelSnapshots::Private::FApplySnapshotFilter UE::LevelSnapshots::Private::FApplySnapshotFilter::Make(ULevelSnapshot * Snapshot,AActor * DeserializedSnapshotActor,AActor * WorldActor,const ULevelSnapshotFilter * Filter)
```

Возвращает результат FApplySnapshotFilter с аргументами Snapshot, DeserializedSnapshotActor, WorldActor, Filter. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 60–63

```
62 Возвращает FApplySnapshotFilter(Snapshot, DeserializedSnapshotActor, WorldActor, Filter)
```

<a id="sym-883490"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::ApplyFilterToFindSelectedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 65 · function

```
void UE::LevelSnapshots::Private::FApplySnapshotFilter::ApplyFilterToFindSelectedProperties(FPropertySelectionMap & MapToAddTo)
```

Границы Ctags · строки 65–77

```
67 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(ApplyFilters)
69 Если (EnsureParametersAreValid() && Restorability::IsActorRestorable(WorldActor) && EFilterResult::CanInclude(Filter->IsActorValid({ DeserializedSnapshotActor, WorldActor })))
71   Объявляет — const Internal::FConditionalHeaderAndFooterLog ConditionalHeader(WorldActor);
72   Объявляет — const FConditionalScopeLogTime LogTime(ConsoleVariables::CVarLogSelectionMap.GetValueOnAnyThread(), TEXT("Total Time"));
74   Вызывает FilterActorPair(MapToAddTo)
75   Вызывает AnalyseComponentRestoration(MapToAddTo)
```

<a id="sym-883491"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::FPropertyContainerContext::FPropertyContainerContext

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 79 · function

```
UE::LevelSnapshots::Private::FApplySnapshotFilter::FPropertyContainerContext::FPropertyContainerContext(FPropertySelectionMap & MapToAddTo,FPropertySelection & SelectionToAddTo,UStruct * ContainerClass,void * SnapshotContainer,void * WorldContainer,UObject * AnalysedSnapshotObject,UObject * AnalysedWorldObject,const TArray<FString> & AuthoredPathInformation,const FLevelSnapshotPropertyChain & PropertyChain,UClass * RootClass)
```

Границы Ctags · строки 79–92

```
92 Пустое тело функции.
```

<a id="sym-883492"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::FApplySnapshotFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 94 · function

```
UE::LevelSnapshots::Private::FApplySnapshotFilter::FApplySnapshotFilter(ULevelSnapshot * Snapshot,AActor * DeserializedSnapshotActor,AActor * WorldActor,const ULevelSnapshotFilter * Filter)
```

Передаёт управление EnsureParametersAreValid без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 94–102

```
101 Вызывает EnsureParametersAreValid()
```

<a id="sym-883493"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::EnsureParametersAreValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 104 · function

```
bool UE::LevelSnapshots::Private::FApplySnapshotFilter::EnsureParametersAreValid() const
```

Границы Ctags · строки 104–127

```
106 Если (!ensure(WorldActor && DeserializedSnapshotActor && Filter))
108   Возвращает false
111 Объявляет — UClass* WorldClass = WorldActor->GetClass();
112 Объявляет — UClass* DeserializedClass = DeserializedSnapshotActor->GetClass();
113 Если (WorldClass != DeserializedClass)
115   Вызывает UE_LOGF( LogLevelSnapshots, Error, "FApplySnapshotFilter::ApplyFilterToFindSelectedProperties: WorldActor class '%ls' differs from DerserializedSnapshoatActor class '%ls'. Differing classes are not supported. (Actor: %ls)", *WorldActor->GetClass()->GetName(), *DeserializedSnapshotActor->GetClass()->GetName(), *WorldActor->GetPathName() )
123   Возвращает false
126 Возвращает true
```

<a id="sym-883494"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::AnalyseComponentRestoration

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 129 · function

```
void UE::LevelSnapshots::Private::FApplySnapshotFilter::AnalyseComponentRestoration(FPropertySelectionMap & MapToAddTo)
```

Границы Ctags · строки 129–162

```
131 Объявляет — FAddedAndRemovedComponentInfo ComponentSelection;
133 Объявляет — const bool bShouldAnalyseUnmatchedComponents = Snapshot->GetSerializedData().SnapshotVersionInfo.GetSnapshotCustomVersion() >= FSnapshotCustomVersion::SubobjectSupport;
134 Вызывает IterateRestorableComponents(Snapshot, DeserializedSnapshotActor, WorldActor, [this, &MapToAddTo](UActorComponent* SnapshotComp, UActorComponent* WorldComp) { FilterSubobjectPair(MapToAddTo, SnapshotComp, WorldComp); }, [this, &ComponentSelection, bShouldAnalyseUnmatchedComponents](UActorComponent* UnmatchedSnapshotComp) { if (const EFilterResult::Type FilterResult = Filter->IsDeletedComponentValid(FIsDeletedComponentValidParams(UnmatchedSnapshotComp, WorldActor)); bShouldAnalyseUnmatchedComponents && EFilterResult::CanInclude(FilterResult)) { ComponentSelection.SnapshotComponentsToAdd.Add(UnmatchedSnapshotComp); } }, [this, &ComponentSelection, bShouldAnalyseUnmatchedComponents](UActorComponent* UnmatchedWorldComp) { if (const EFilterResult::Type FilterResult = Filter->IsAddedComponentValid(FIsAddedComponentValidParams(UnmatchedWorldComp)); bShouldAnalyseUnmatchedComponents && EFilterResult::CanInclude(FilterResult)) { ComponentSelection.EditorWorldComponentsToRemove.Add(UnmatchedWorldComp); } } )
157 Объявляет — const bool bIsEmpty = ComponentSelection.SnapshotComponentsToAdd.Num() == 0 && ComponentSelection.EditorWorldComponentsToRemove.Num() == 0;
158 Если (!bIsEmpty)
160   Вызывает MapToAddTo.AddComponentSelection(WorldActor, ComponentSelection)
```

<a id="sym-883495"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::AnalyseComponentRestoration::__anon2d5913770102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 136 · function

```
UE::LevelSnapshots::Private::FApplySnapshotFilter::AnalyseComponentRestoration::__anon2d5913770102(UActorComponent* SnapshotComp, UActorComponent* WorldComp)
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [this, &MapToAddTo]
137 Вызывает FilterSubobjectPair(MapToAddTo, SnapshotComp, WorldComp)
```

<a id="sym-883496"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::AnalyseComponentRestoration::__anon2d5913770202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 140 · function

```
UE::LevelSnapshots::Private::FApplySnapshotFilter::AnalyseComponentRestoration::__anon2d5913770202(UActorComponent* UnmatchedSnapshotComp)
```

Лямбда AST · строки 140–146

```
139 Захват лямбды — [this, &ComponentSelection, bShouldAnalyseUnmatchedComponents]
141 Если (const EFilterResult::Type FilterResult = Filter->IsDeletedComponentValid(FIsDeletedComponentValidParams(UnmatchedSnapshotComp, WorldActor)); bShouldAnalyseUnmatchedComponents && EFilterResult::CanInclude(FilterResult))
144   Вызывает ComponentSelection.SnapshotComponentsToAdd.Add(UnmatchedSnapshotComp)
```

<a id="sym-883497"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::AnalyseComponentRestoration::__anon2d5913770302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 148 · function

```
UE::LevelSnapshots::Private::FApplySnapshotFilter::AnalyseComponentRestoration::__anon2d5913770302(UActorComponent* UnmatchedWorldComp)
```

Лямбда AST · строки 148–154

```
147 Захват лямбды — [this, &ComponentSelection, bShouldAnalyseUnmatchedComponents]
149 Если (const EFilterResult::Type FilterResult = Filter->IsAddedComponentValid(FIsAddedComponentValidParams(UnmatchedWorldComp)); bShouldAnalyseUnmatchedComponents && EFilterResult::CanInclude(FilterResult))
152   Вызывает ComponentSelection.EditorWorldComponentsToRemove.Add(UnmatchedWorldComp)
```

<a id="sym-883498"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::FilterActorPair

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 164 · function

```
void UE::LevelSnapshots::Private::FApplySnapshotFilter::FilterActorPair(FPropertySelectionMap & MapToAddTo)
```

Границы Ctags · строки 164–193

```
166 Вызывает AnalysedSnapshotObjects.Add(DeserializedSnapshotActor)
168 Объявляет — FPropertySelection ActorSelection;
169 Объявляет — FPropertyContainerContext ActorContext( MapToAddTo, ActorSelection, DeserializedSnapshotActor->GetClass(), DeserializedSnapshotActor, WorldActor, DeserializedSnapshotActor, WorldActor, {}, FLevelSnapshotPropertyChain(), WorldActor->GetClass() );
182 Вызывает PreApplyFilter(ActorContext, DeserializedSnapshotActor, WorldActor)
183 Вызывает TrackChangedRootProperties(ActorContext, DeserializedSnapshotActor, WorldActor)
184 Объявляет — const EFilterObjectPropertiesResult FilterResult = FindAndFilterCustomSubobjectPairs(MapToAddTo, DeserializedSnapshotActor, WorldActor);
185 Вызывает PostApplyFilter(ActorContext, DeserializedSnapshotActor, WorldActor)
187 Вызывает ActorSelection.SetHasCustomSerializedSubobjects(FilterResult == EFilterObjectPropertiesResult::HasCustomSubobjects)
188 Если (!ActorSelection.IsEmpty())
190   Вызывает MapToAddTo.AddObjectProperties(WorldActor, ActorSelection)
191   Вызывает Internal::ConditionallyLogSelectionSet(WorldActor, ActorSelection)
```

<a id="sym-883499"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::FilterSubobjectPair

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 195 · function

```
UE::LevelSnapshots::Private::FApplySnapshotFilter::EPropertySearchResult UE::LevelSnapshots::Private::FApplySnapshotFilter::FilterSubobjectPair(FPropertySelectionMap & MapToAddTo,UObject * SnapshotSubobject,UObject * WorldSubobject)
```

Границы Ctags · строки 195–246

```
197 Если (const EPropertySearchResult* Result = AnalysedSnapshotObjects.Find(SnapshotSubobject))
199   Возвращает *Result
201 Если (SnapshotSubobject->GetClass() != WorldSubobject->GetClass())
203   Возвращает EPropertySearchResult::FoundProperties
206 Объявляет — FPropertySelection SubobjectSelection;
207 Объявляет — FPropertyContainerContext ComponentContext( MapToAddTo, SubobjectSelection, SnapshotSubobject->GetClass(), SnapshotSubobject, WorldSubobject, SnapshotSubobject, WorldSubobject, { WorldSubobject->GetName() }, FLevelSnapshotPropertyChain(), WorldSubobject->GetClass() );
220 Вызывает PreApplyFilter(ComponentContext, SnapshotSubobject, WorldSubobject)
221 Вызывает TrackChangedRootProperties(ComponentContext, SnapshotSubobject, WorldSubobject)
222 Объявляет — const EFilterObjectPropertiesResult FilterResult = FindAndFilterCustomSubobjectPairs(MapToAddTo, SnapshotSubobject, WorldSubobject);
223 Вызывает SubobjectSelection.SetHasCustomSerializedSubobjects(FilterResult == EFilterObjectPropertiesResult::HasCustomSubobjects)
226 Объявляет — const bool bAddedProperties = [this, &MapToAddTo, &ComponentContext, SnapshotSubobject, WorldSubobject, &SubobjectSelection]() { PostApplyFilter(ComponentContext, SnapshotSubobject, WorldSubobject); if (SubobjectSelection.IsEmpty()) { // We don't track components because we can efficiently tell whether they're dead or not by asking the parent actor if (!WorldSubobject->IsA<UActorComponent>()) { MapToAddTo.MarkSubobjectForRestoringReferencesButSkipProperties(WorldSubobject); } return false; } MapToAddTo.AddObjectProperties(WorldSubobject, SubobjectSelection); Internal::ConditionallyLogSelectionSet(WorldSubobject, SubobjectSelection); return true; }();
243 Объявляет — EPropertySearchResult Result = bAddedProperties ? EPropertySearchResult::FoundProperties : EPropertySearchResult::NoPropertiesFound;
244 Вызывает AnalysedSnapshotObjects.Add(SnapshotSubobject, Result)
245 Возвращает Result
```

<a id="sym-883500"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::FilterSubobjectPair::__anon2d5913770402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 227 · function

```
UE::LevelSnapshots::Private::FApplySnapshotFilter::FilterSubobjectPair::__anon2d5913770402()
```

Лямбда AST · строки 227–242

```
226 Захват лямбды — [this, &MapToAddTo, &ComponentContext, SnapshotSubobject, WorldSubobject, &SubobjectSelection]
228 Вызывает PostApplyFilter(ComponentContext, SnapshotSubobject, WorldSubobject)
229 Если (SubobjectSelection.IsEmpty())
232   Если (!WorldSubobject->IsA<UActorComponent>())
234     Вызывает MapToAddTo.MarkSubobjectForRestoringReferencesButSkipProperties(WorldSubobject)
236   Возвращает false
239 Вызывает MapToAddTo.AddObjectProperties(WorldSubobject, SubobjectSelection)
240 Вызывает Internal::ConditionallyLogSelectionSet(WorldSubobject, SubobjectSelection)
241 Возвращает true
```

<a id="sym-883501"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::FilterStructPair

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 248 · function

```
UE::LevelSnapshots::Private::FApplySnapshotFilter::EPropertySearchResult UE::LevelSnapshots::Private::FApplySnapshotFilter::FilterStructPair(FPropertyContainerContext & Parent,FStructProperty * StructProperty)
```

Границы Ctags · строки 248–264

```
250 Объявляет — FPropertyContainerContext StructContext( Parent.MapToAddTo, Parent.SelectionToAddTo, StructProperty->Struct, StructProperty->ContainerPtrToValuePtr<uint8>(Parent.SnapshotContainer), StructProperty->ContainerPtrToValuePtr<uint8>(Parent.WorldContainer), Parent.AnalysedSnapshotObject, Parent.AnalysedWorldObject, Parent.AuthoredPathInformation, Parent.PropertyChain.MakeAppended(StructProperty), Parent.RootClass );
262 Вызывает StructContext.AuthoredPathInformation.Add(StructProperty->GetAuthoredName())
263 Возвращает TrackChangedPropertiesInStruct(StructContext)
```

<a id="sym-883502"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::FindAndFilterCustomSubobjectPairs

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 266 · function

```
UE::LevelSnapshots::Private::FApplySnapshotFilter::EFilterObjectPropertiesResult UE::LevelSnapshots::Private::FApplySnapshotFilter::FindAndFilterCustomSubobjectPairs(FPropertySelectionMap & MapToAddTo,UObject * SnapshotOwner,UObject * WorldOwner)
```

Границы Ctags · строки 266–321

```
268 Объявляет — FLevelSnapshotsModule& LevelSnapshots = FModuleManager::Get().GetModuleChecked<FLevelSnapshotsModule>("LevelSnapshots");
269 Объявляет — TSharedPtr<ICustomObjectSnapshotSerializer> ExternalSerializer = LevelSnapshots.GetCustomSerializerForClass(SnapshotOwner->GetClass());
270 Если (!ExternalSerializer.IsValid())
272   Возвращает EFilterObjectPropertiesResult::HasOnlyNormalProperties
275 Объявляет — const FCustomSerializationData* SerializationData = UE::LevelSnapshots::Private::FindCustomActorOrSubobjectData(Snapshot->GetSerializedData(), WorldOwner);
276 Если (!SerializationData)
278   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Custom ICustomObjectSnapshotSerializer is registered for class %ls but no data was saved for it.", *WorldOwner->GetClass()->GetName())
279   Возвращает EFilterObjectPropertiesResult::HasOnlyNormalProperties
282 Объявляет — const FCustomSerializationDataReader SubobjectDataReader( FCustomSerializationDataGetter_ReadOnly::CreateLambda([SerializationData]() -> const FCustomSerializationData* { return SerializationData; }), Snapshot->GetSerializedData() );
286 Объявляет — bool bAtLeastOneSubobjectWasAdded = false;
287 Цикл — for (int32 i = 0; i < SubobjectDataReader.GetNumSubobjects(); ++i)
289   Объявляет — TSharedPtr<ISnapshotSubobjectMetaData> SubobjectMetadata = SubobjectDataReader.GetSubobjectMetaData(i);
290   Объявляет — UObject* SnapshotSubobject = ExternalSerializer->FindOrRecreateSubobjectInSnapshotWorld(SnapshotOwner, *SubobjectMetadata, SubobjectDataReader);
291   Объявляет — UObject* EditorSubobject = ExternalSerializer->FindSubobjectInEditorWorld(WorldOwner, *SubobjectMetadata, SubobjectDataReader);
294   Если (!SnapshotSubobject || !ensureAlwaysMsgf(SnapshotSubobject->IsIn(SnapshotOwner), TEXT("Your interface must return subobjects")))
296     Вызывает UE_CLOGF(!SnapshotSubobject && EditorSubobject, LogLevelSnapshots, Warning, "Snapshot subobject was missing. Removing newly added editor world subobjects is not supported.")
297     Переходит к следующей итерации — continue;
301   Если (!EditorSubobject)
303     Если (ensureAlwaysMsgf(SnapshotSubobject->IsIn(SnapshotOwner), TEXT("Your interface must return subobjects")))
305       Вызывает MapToAddTo.AddCustomEditorSubobjectToRecreate(WorldOwner, SnapshotSubobject)
306       Записывает в bAtLeastOneSubobjectWasAdded значение true
307       Вызывает AnalysedSnapshotObjects.Add(SnapshotSubobject)
309     Переходит к следующей итерации — continue;
313   Если (ensureAlwaysMsgf(EditorSubobject->IsIn(WorldOwner), TEXT("Your interface must return subobjects")) && ensureAlwaysMsgf(!AnalysedSnapshotObjects.Contains(SnapshotSubobject), TEXT("You returned an object that was already found (probably by standard Level Snapshot serialisation)")))
316     Обновляет bAtLeastOneSubobjectWasAdded операцией |= с FilterSubobjectPair(MapToAddTo, SnapshotSubobject, EditorSubobject) == EPropertySearchResult::FoundProperties
320 Возвращает bAtLeastOneSubobjectWasAdded ? EFilterObjectPropertiesResult::HasCustomSubobjects : EFilterObjectPropertiesResult::HasOnlyNormalProperties
```

<a id="sym-883503"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::FindAndFilterCustomSubobjectPairs::__anon2d5913770502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 283 · function

```
const FCustomSerializationData * UE::LevelSnapshots::Private::FApplySnapshotFilter::FindAndFilterCustomSubobjectPairs::__anon2d5913770502()
```

Лямбда AST · строки 283–283

```
283 Захват лямбды — [SerializationData]
283 Возвращает SerializationData
```

<a id="sym-883504"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackChangedRootProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 323 · function

```
void UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackChangedRootProperties(FPropertyContainerContext & ContainerContext,UObject * SnapshotObject,UObject * WorldObject)
```

Границы Ctags · строки 323–349

```
325 Объявляет — FLevelSnapshotsModule& Module = FLevelSnapshotsModule::GetInternalModuleInstance();
326 Объявляет — const FPropertyComparerArray PropertyComparers = Module.GetPropertyComparerForClass(ContainerContext.RootClass);
328 Цикл — for (TFieldIterator<FProperty> FieldIt(ContainerContext.ContainerClass); FieldIt; ++FieldIt)
331   Объявляет — const FPropertyComparisonParams Params { Snapshot, ContainerContext.RootClass, *FieldIt, ContainerContext.SnapshotContainer, ContainerContext.WorldContainer, SnapshotObject, WorldObject, DeserializedSnapshotActor, WorldActor} ;
332   Объявляет — const IPropertyComparer::EPropertyComparison ComparisonResult = Module.ShouldConsiderPropertyEqual(PropertyComparers, Params);
334   Объявляет — bool bSkipEqualityTest = false;
335   Выбор ветви — switch (ComparisonResult)
337     Ветка IPropertyComparer::EPropertyComparison::TreatEqual
338       Переходит к следующей итерации — continue;
340     Ветка IPropertyComparer::EPropertyComparison::TreatUnequal
341       Записывает в bSkipEqualityTest значение true
343     Ветка default
344       Выходит из ближайшего цикла или switch — break;
347   Вызывает TrackPropertyIfChangedRecursive(ContainerContext, *FieldIt, bSkipEqualityTest)
```

<a id="sym-883505"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::HandlePossibleStructProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 351 · function

```
TOptional<UE::LevelSnapshots::Private::FApplySnapshotFilter::EPropertySearchResult> UE::LevelSnapshots::Private::FApplySnapshotFilter::HandlePossibleStructProperty(FPropertyContainerContext & ContainerContext,FProperty * PropertyToHandle)
```

Границы Ctags · строки 351–358

```
353 Если (FStructProperty* StructProperty = CastField<FStructProperty>(PropertyToHandle))
355   Возвращает FilterStructPair(ContainerContext, StructProperty)
357 Возвращает {}
```

<a id="sym-883506"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackChangedPropertiesInStruct

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 360 · function

```
UE::LevelSnapshots::Private::FApplySnapshotFilter::EPropertySearchResult UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackChangedPropertiesInStruct(FPropertyContainerContext & ContainerContext)
```

Границы Ctags · строки 360–368

```
362 Объявляет — bool bFoundAtLeastOneProperty = false;
363 Цикл — for (TFieldIterator<FProperty> FieldIt(ContainerContext.ContainerClass); FieldIt; ++FieldIt)
365   Обновляет bFoundAtLeastOneProperty операцией |= с TrackPropertyIfChangedRecursive(ContainerContext, *FieldIt) == EPropertySearchResult::FoundProperties
367 Возвращает bFoundAtLeastOneProperty ? EPropertySearchResult::FoundProperties : EPropertySearchResult::NoPropertiesFound
```

<a id="sym-883507"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::PreApplyFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 370 · function

```
void UE::LevelSnapshots::Private::FApplySnapshotFilter::PreApplyFilter(FPropertyContainerContext & ContainerContext,UObject * SnapshotObject,UObject * WorldObject)
```

Границы Ctags · строки 370–374

```
372 Объявляет — FLevelSnapshotsModule& Module = FLevelSnapshotsModule::GetInternalModuleInstance();
373 Вызывает Module.PreApplyFilters({ SnapshotObject, WorldObject, Snapshot })
```

<a id="sym-883508"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::PostApplyFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 376 · function

```
void UE::LevelSnapshots::Private::FApplySnapshotFilter::PostApplyFilter(FPropertyContainerContext & ContainerContext,UObject * SnapshotObject,UObject * WorldObject)
```

Передаёт управление ExtendAnalysedProperties с аргументами ContainerContext, SnapshotObject, WorldObject. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 376–379

```
378 Вызывает ExtendAnalysedProperties(ContainerContext, SnapshotObject, WorldObject)
```

<a id="sym-883509"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::ExtendAnalysedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 381 · function

```
void UE::LevelSnapshots::Private::FApplySnapshotFilter::ExtendAnalysedProperties(FPropertyContainerContext & ContainerContext,UObject * SnapshotObject,UObject * WorldObject)
```

Границы Ctags · строки 381–407

```
383 Объявляет — FLevelSnapshotsModule& Module = FLevelSnapshotsModule::GetInternalModuleInstance();
385 Объявляет — const FPostApplyFiltersResult FilterExtension = Module.PostApplyFilters({ ContainerContext.SelectionToAddTo, SnapshotObject, WorldObject });
386 Перебор — for (const FLevelSnapshotPropertyChain& ToFilter : FilterExtension.AdditionalPropertiesToFilter)
388   Объявляет — TArray<FString> Path;
389   Цикл — for (int32 i = 0; i < ToFilter.GetNumProperties(); ++i)
391     Вызывает Path.Emplace(ToFilter.GetPropertyFromRoot(i)->GetAuthoredName())
394   Объявляет — const bool bIsPropertyValid = EFilterResult::CanInclude(Filter->IsPropertyValid( { DeserializedSnapshotActor, WorldActor, ContainerContext.SnapshotContainer, ContainerContext.WorldContainer, ToFilter.GetPropertyFromRoot(ToFilter.GetNumProperties() - 1), Path } ));
397   Если (bIsPropertyValid)
399     Вызывает ContainerContext.SelectionToAddTo.AddProperty(ToFilter)
403 Перебор — for (const FLevelSnapshotPropertyChain& ForceShow : FilterExtension.AdditionalPropertiesToForcefullyShow)
405   Вызывает ContainerContext.SelectionToAddTo.AddProperty(ForceShow)
```

<a id="sym-883510"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::HandlePossibleSubobjectProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 409 · function

```
TOptional<UE::LevelSnapshots::Private::FApplySnapshotFilter::EPropertySearchResult> UE::LevelSnapshots::Private::FApplySnapshotFilter::HandlePossibleSubobjectProperties(FPropertyContainerContext & ContainerContext,FProperty * PropertyToHandle)
```

Границы Ctags · строки 409–432

```
411 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(PropertyToHandle))
413   Возвращает TrackPossibleArraySubobjectProperties(ContainerContext, ArrayProperty)
415 Если (FSetProperty* SetProperty = CastField<FSetProperty>(PropertyToHandle))
417   Возвращает TrackPossibleSetSubobjectProperties(ContainerContext, SetProperty)
419 Если (FMapProperty* MapProperty = CastField<FMapProperty>(PropertyToHandle))
421   Возвращает TrackPossibleMapSubobjectProperties(ContainerContext, MapProperty)
424 Если (FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(PropertyToHandle))
426   Объявляет — void* SnapshotValuePtr = PropertyToHandle->ContainerPtrToValuePtr<void>(ContainerContext.SnapshotContainer, 0);
427   Объявляет — void* WorldValuePtr = PropertyToHandle->ContainerPtrToValuePtr<void>(ContainerContext.WorldContainer, 0);
428   Возвращает TrackPossibleSubobjectProperties(ContainerContext, ObjectProperty, SnapshotValuePtr, WorldValuePtr)
431 Возвращает {}
```

<a id="sym-883511"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleArraySubobjectProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 434 · function

```
TOptional<UE::LevelSnapshots::Private::FApplySnapshotFilter::EPropertySearchResult> UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleArraySubobjectProperties(FPropertyContainerContext & ContainerContext,FArrayProperty * PropertyToHandle)
```

Границы Ctags · строки 434–469

```
436 Операция — struct FArrayData { FScriptArrayHelper SnapshotArray; FScriptArrayHelper WorldArray; const int32 SnapshotNum; const int32 WorldNum; FArrayData(FPropertyContainerContext& ContainerContext, FArrayProperty* ArrayProperty) : SnapshotArray(FScriptArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(ContainerContext.SnapshotContainer, 0))), WorldArray(FScriptArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(ContainerContext.WorldContainer, 0))), SnapshotNum(SnapshotArray.Num()), WorldNum(WorldArray.Num()) {} void* GetSnapshotValuePtrFromIndex(int32 WorldIndex) { return SnapshotArray.GetRawPtr(WorldIndex); } void* GetWorldValuePtrFromIndex(int32 WorldIndex) { return WorldArray.GetRawPtr(WorldIndex); } }
462 Объявляет — FObjectPropertyBase* InnerAsObjectProperty = CastField<FObjectPropertyBase>(PropertyToHandle->Inner);
463 Если (InnerAsObjectProperty && !CastField<FSoftObjectProperty>(PropertyToHandle->Inner))
465   Объявляет — FArrayData ArrayData(ContainerContext, PropertyToHandle);
466   Возвращает TrackPossibleSubobjectsInCollection(ContainerContext, InnerAsObjectProperty, ArrayData)
468 Возвращает {}
```

<a id="sym-883512"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleArraySubobjectProperties::FArrayData::FArrayData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 443 · function

```
UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleArraySubobjectProperties::FArrayData::FArrayData(FPropertyContainerContext & ContainerContext,FArrayProperty * ArrayProperty)
```

AST · строки 443–449

```
444 Инициализирует — : SnapshotArray(FScriptArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(ContainerContext.SnapshotContainer, 0))), WorldArray(FScriptArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(ContainerContext.WorldContainer, 0))), SnapshotNum(SnapshotArray.Num()), WorldNum(WorldArray.Num())
449 Пустое тело функции.
```

<a id="sym-883513"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleArraySubobjectProperties::FArrayData::GetSnapshotValuePtrFromIndex

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 451 · function

```
void * UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleArraySubobjectProperties::FArrayData::GetSnapshotValuePtrFromIndex(int32 WorldIndex)
```

Возвращает результат SnapshotArray.GetRawPtr с аргументами WorldIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–454

```
453 Возвращает SnapshotArray.GetRawPtr(WorldIndex)
```

<a id="sym-883514"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleArraySubobjectProperties::FArrayData::GetWorldValuePtrFromIndex

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 456 · function

```
void * UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleArraySubobjectProperties::FArrayData::GetWorldValuePtrFromIndex(int32 WorldIndex)
```

Возвращает результат WorldArray.GetRawPtr с аргументами WorldIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–459

```
458 Возвращает WorldArray.GetRawPtr(WorldIndex)
```

<a id="sym-883515"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleSetSubobjectProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 471 · function

```
TOptional<UE::LevelSnapshots::Private::FApplySnapshotFilter::EPropertySearchResult> UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleSetSubobjectProperties(FPropertyContainerContext & ContainerContext,FSetProperty * PropertyToHandle)
```

Границы Ctags · строки 471–534

```
473 Операция — struct FSetData { FScriptSetHelper SnapshotSet; FScriptSetHelper WorldSet; const int32 SnapshotNum; const int32 WorldNum; TMap<FName, void*> ObjectNameToSnapshotValuePtr; const FObjectPropertyBase* ObjectProperty; FSetData(FPropertyContainerContext& ContainerContext, FSetProperty* SetProperty) : SnapshotSet(FScriptSetHelper(SetProperty, SetProperty->ContainerPtrToValuePtr<void>(ContainerContext.SnapshotContainer, 0))), WorldSet(FScriptSetHelper(SetProperty, SetProperty->ContainerPtrToValuePtr<void>(ContainerContext.WorldContainer, 0))), SnapshotNum(SnapshotSet.Num()), WorldNum(WorldSet.Num()), ObjectProperty(CastField<FObjectPropertyBase>(SetProperty->ElementProp)) { for (int32 SnapshotIndex = 0; SnapshotIndex < SnapshotSet.Num(); ++SnapshotIndex) { void* SnapshotValuePtr = SnapshotSet.GetElementPtr(SnapshotIndex); if (const UObject* SnapshotObject = ObjectProperty->GetObjectPropertyValue(SnapshotValuePtr)) { ObjectNameToSnapshotValuePtr.Add(SnapshotObject->GetFName(), SnapshotValuePtr); } } } void* GetSnapshotValuePtrFromIndex(int32 LogicalWorldIndex) { // Note: we only look for subobjects with the same name because it is faster; otherwise we'd need to compare all properties (n^2 performance). // This works most of the time but not when some subobject has changed name (unlikely but possible). // In the cases it does not work, we just end up with an additional diff in the results view; a low price to pay. const void* WorldValuePtr = GetWorldValuePtrFromIndex(LogicalWorldIndex); if (!WorldValuePtr) { return nullptr; } if (UObject* WorldObject = ObjectProperty->GetObjectPropertyValue(WorldValuePtr)) { void** PossibleSnapshotObject = ObjectNameToSnapshotValuePtr.Find(WorldObject->GetFName()); return PossibleSnapshotObject ? *PossibleSnapshotObject : nullptr; } return nullptr; } void* GetWorldValuePtrFromIndex(int32 LogicalWorldIndex) { const int32 InternalIndex = WorldSet.FindInternalIndex(LogicalWorldIndex); return WorldSet.IsValidIndex(InternalIndex) ? WorldSet.GetElementPtr(InternalIndex) : nullptr; } }
527 Объявляет — FObjectPropertyBase* InnerAsObjectProperty = CastField<FObjectPropertyBase>(PropertyToHandle->ElementProp);
528 Если (InnerAsObjectProperty && !CastField<FSoftObjectProperty>(PropertyToHandle->ElementProp))
530   Объявляет — FSetData SetData(ContainerContext, PropertyToHandle);
531   Возвращает TrackPossibleSubobjectsInCollection(ContainerContext, InnerAsObjectProperty, SetData)
533 Возвращает {}
```

<a id="sym-883516"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleSetSubobjectProperties::FSetData::FSetData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 483 · function

```
UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleSetSubobjectProperties::FSetData::FSetData(FPropertyContainerContext & ContainerContext,FSetProperty * SetProperty)
```

AST · строки 483–499

```
484 Инициализирует — : SnapshotSet(FScriptSetHelper(SetProperty, SetProperty->ContainerPtrToValuePtr<void>(ContainerContext.SnapshotContainer, 0))), WorldSet(FScriptSetHelper(SetProperty, SetProperty->ContainerPtrToValuePtr<void>(ContainerContext.WorldContainer, 0))), SnapshotNum(SnapshotSet.Num()), WorldNum(WorldSet.Num()), ObjectProperty(CastField<FObjectPropertyBase>(SetProperty->ElementProp))
491 Цикл — for (int32 SnapshotIndex = 0; SnapshotIndex < SnapshotSet.Num(); ++SnapshotIndex)
493   Объявляет — void* SnapshotValuePtr = SnapshotSet.GetElementPtr(SnapshotIndex);
494   Если (const UObject* SnapshotObject = ObjectProperty->GetObjectPropertyValue(SnapshotValuePtr))
496     Вызывает ObjectNameToSnapshotValuePtr.Add(SnapshotObject->GetFName(), SnapshotValuePtr)
```

<a id="sym-883517"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleSetSubobjectProperties::FSetData::GetSnapshotValuePtrFromIndex

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 501 · function

```
void * UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleSetSubobjectProperties::FSetData::GetSnapshotValuePtrFromIndex(int32 LogicalWorldIndex)
```

AST · строки 501–518

```
506 Объявляет — const void* WorldValuePtr = GetWorldValuePtrFromIndex(LogicalWorldIndex);
507 Если (!WorldValuePtr)
509   Возвращает nullptr
512 Если (UObject* WorldObject = ObjectProperty->GetObjectPropertyValue(WorldValuePtr))
514   Объявляет — void** PossibleSnapshotObject = ObjectNameToSnapshotValuePtr.Find(WorldObject->GetFName());
515   Возвращает PossibleSnapshotObject ? *PossibleSnapshotObject : nullptr
517 Возвращает nullptr
```

<a id="sym-883518"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleSetSubobjectProperties::FSetData::GetWorldValuePtrFromIndex

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 520 · function

```
void * UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleSetSubobjectProperties::FSetData::GetWorldValuePtrFromIndex(int32 LogicalWorldIndex)
```

AST · строки 520–524

```
522 Объявляет — const int32 InternalIndex = WorldSet.FindInternalIndex(LogicalWorldIndex);
523 Возвращает WorldSet.IsValidIndex(InternalIndex) ? WorldSet.GetElementPtr(InternalIndex) : nullptr
```

<a id="sym-883519"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleMapSubobjectProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 536 · function

```
TOptional<UE::LevelSnapshots::Private::FApplySnapshotFilter::EPropertySearchResult> UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleMapSubobjectProperties(FPropertyContainerContext & ContainerContext,FMapProperty * PropertyToHandle)
```

Границы Ctags · строки 536–578

```
538 Операция — struct FMapData { FScriptMapHelper SnapshotMap; FScriptMapHelper WorldMap; const int32 SnapshotNum; const int32 WorldNum; FMapData(FPropertyContainerContext& ContainerContext, FMapProperty* MapProperty) : SnapshotMap(FScriptMapHelper(MapProperty, MapProperty->ContainerPtrToValuePtr<void>(ContainerContext.SnapshotContainer, 0))), WorldMap(FScriptMapHelper(MapProperty, MapProperty->ContainerPtrToValuePtr<void>(ContainerContext.WorldContainer, 0))), SnapshotNum(SnapshotMap.Num()), WorldNum(WorldMap.Num()) {} void* GetSnapshotValuePtrFromIndex(int32 LogicalWorldIndex) { const int32 InternalIndex = WorldMap.FindInternalIndex(LogicalWorldIndex); if (SnapshotMap.IsValidIndex(InternalIndex)) { const void* WorldKey = WorldMap.GetKeyPtr(InternalIndex); return SnapshotMap.FindValueFromHash(WorldKey); } return nullptr; } void* GetWorldValuePtrFromIndex(int32 LogicalWorldIndex) { const int32 InternalIndex = WorldMap.FindInternalIndex(LogicalWorldIndex); return WorldMap.IsValidIndex(InternalIndex) ? WorldMap.GetValuePtr(InternalIndex) : nullptr; } }
571 Объявляет — FObjectPropertyBase* InnerAsObjectProperty = CastField<FObjectPropertyBase>(PropertyToHandle->ValueProp);
572 Если (InnerAsObjectProperty && !CastField<FSoftObjectProperty>(PropertyToHandle->ValueProp))
574   Объявляет — FMapData MapData(ContainerContext, PropertyToHandle);
575   Возвращает TrackPossibleSubobjectsInCollection(ContainerContext, InnerAsObjectProperty, MapData)
577 Возвращает {}
```

<a id="sym-883520"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleMapSubobjectProperties::FMapData::FMapData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 545 · function

```
UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleMapSubobjectProperties::FMapData::FMapData(FPropertyContainerContext & ContainerContext,FMapProperty * MapProperty)
```

AST · строки 545–551

```
546 Инициализирует — : SnapshotMap(FScriptMapHelper(MapProperty, MapProperty->ContainerPtrToValuePtr<void>(ContainerContext.SnapshotContainer, 0))), WorldMap(FScriptMapHelper(MapProperty, MapProperty->ContainerPtrToValuePtr<void>(ContainerContext.WorldContainer, 0))), SnapshotNum(SnapshotMap.Num()), WorldNum(WorldMap.Num())
551 Пустое тело функции.
```

<a id="sym-883521"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleMapSubobjectProperties::FMapData::GetSnapshotValuePtrFromIndex

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 553 · function

```
void * UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleMapSubobjectProperties::FMapData::GetSnapshotValuePtrFromIndex(int32 LogicalWorldIndex)
```

AST · строки 553–562

```
555 Объявляет — const int32 InternalIndex = WorldMap.FindInternalIndex(LogicalWorldIndex);
556 Если (SnapshotMap.IsValidIndex(InternalIndex))
558   Объявляет — const void* WorldKey = WorldMap.GetKeyPtr(InternalIndex);
559   Возвращает SnapshotMap.FindValueFromHash(WorldKey)
561 Возвращает nullptr
```

<a id="sym-883522"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleMapSubobjectProperties::FMapData::GetWorldValuePtrFromIndex

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 564 · function

```
void * UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleMapSubobjectProperties::FMapData::GetWorldValuePtrFromIndex(int32 LogicalWorldIndex)
```

AST · строки 564–568

```
566 Объявляет — const int32 InternalIndex = WorldMap.FindInternalIndex(LogicalWorldIndex);
567 Возвращает WorldMap.IsValidIndex(InternalIndex) ? WorldMap.GetValuePtr(InternalIndex) : nullptr
```

<a id="sym-883523"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleSubobjectsInCollection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 581 · function

```
TOptional<UE::LevelSnapshots::Private::FApplySnapshotFilter::EPropertySearchResult> UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleSubobjectsInCollection(FPropertyContainerContext & ContainerContext,FObjectPropertyBase * ObjectProperty,TCollectionData & Detail)
```

Границы Ctags · строки 581–624

```
583 Объявляет — TArray<UObject*> UnchangedSubobjects;
584 Объявляет — bool bFoundChangedProperties = false;
585 Объявляет — bool bHadUnmatchedObjects = Detail.SnapshotNum != Detail.WorldNum;
586 Объявляет — const int32 MaxSharedSize = FMath::Min(Detail.SnapshotNum, Detail.WorldNum);
587 Цикл — for (int32 WorldIndex = 0; WorldIndex < MaxSharedSize; ++WorldIndex)
589   Объявляет — void* SnapshotValuePtr = Detail.GetSnapshotValuePtrFromIndex(WorldIndex);
590   Объявляет — void* WorldValuePtr = SnapshotValuePtr ? Detail.GetWorldValuePtrFromIndex(WorldIndex) : nullptr;
591   Если (!SnapshotValuePtr || !WorldValuePtr)
593     Записывает в bHadUnmatchedObjects значение true
594     Переходит к следующей итерации — continue;
597   Объявляет — const TOptional<EPropertySearchResult> SubobjectPairResult = TrackPossibleSubobjectProperties(ContainerContext, ObjectProperty, SnapshotValuePtr, WorldValuePtr);
598   Если (!SubobjectPairResult.IsSet())
600     Возвращает {}
603   Объявляет — const bool bFoundChangesOnSubobject = SubobjectPairResult == EPropertySearchResult::FoundProperties;
604   Обновляет bFoundChangedProperties операцией |= с bFoundChangesOnSubobject
605   Объявляет — UObject* WorldObject = ObjectProperty->GetObjectPropertyValue(WorldValuePtr);
606   Если (!bFoundChangesOnSubobject && WorldObject)
608     Вызывает UnchangedSubobjects.Add(WorldObject)
612 Объявляет — const bool bHasCollectionChanged = bFoundChangedProperties || bHadUnmatchedObjects;
613 Если (bHasCollectionChanged)
617   Перебор — for (UObject* UnchangedSubobject : UnchangedSubobjects)
619     Вызывает ContainerContext.MapToAddTo.MarkSubobjectForRestoringReferencesButSkipProperties(UnchangedSubobject)
623 Возвращает bHasCollectionChanged ? EPropertySearchResult::FoundProperties : EPropertySearchResult::NoPropertiesFound
```

<a id="sym-883524"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleSubobjectProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 626 · function

```
TOptional<UE::LevelSnapshots::Private::FApplySnapshotFilter::EPropertySearchResult> UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleSubobjectProperties(FPropertyContainerContext & ContainerContext,FObjectPropertyBase * PropertyToHandle,void * SnapshotValuePtr,void * WorldValuePtr)
```

Границы Ctags · строки 626–676

```
629 Если (FSoftObjectProperty* SoftObjectPath = CastField<FSoftObjectProperty>(PropertyToHandle))
632   Возвращает {}
635 Объявляет — const bool bPropertyMarkedAsSubobject = PropertyToHandle->HasAnyPropertyFlags(CPF_PersistentInstance | CPF_InstancedReference | CPF_ContainsInstancedReference);
636 Объявляет — UObject* SnapshotObject = PropertyToHandle->GetObjectPropertyValue(SnapshotValuePtr);
637 Объявляет — UObject* WorldObject = PropertyToHandle->GetObjectPropertyValue(WorldValuePtr);
639 Если (SnapshotObject == nullptr || WorldObject == nullptr)
642   Объявляет — const bool bSnapshotObjectIsSubobject = bPropertyMarkedAsSubobject || (SnapshotObject && SnapshotObject->IsIn(DeserializedSnapshotActor));
643   Объявляет — const bool bWorldObjectIsSubobject = bPropertyMarkedAsSubobject || (WorldObject && WorldObject->IsIn(WorldActor));
646   Объявляет — const bool bIsSnapshotSupportedSubobject = SnapshotObject && bSnapshotObjectIsSubobject && !Restorability::IsSubobjectDesirableForCapture(SnapshotObject);
647   Объявляет — const bool bIsWorldSupportedSubobject = WorldObject && bWorldObjectIsSubobject && !Restorability::IsSubobjectDesirableForCapture(WorldObject);
650   Объявляет — const bool bIsOldSnapshot = Snapshot->GetSerializedData().SnapshotVersionInfo.GetSnapshotCustomVersion() < FSnapshotCustomVersion::SubobjectSupport;
651   Объявляет — const bool bOldSnapshotDataDidNotCaptureSubobjects = bIsOldSnapshot && bWorldObjectIsSubobject && SnapshotObject == nullptr;
653   Возвращает SnapshotObject == WorldObject || bOldSnapshotDataDidNotCaptureSubobjects|| bIsSnapshotSupportedSubobject || bIsWorldSupportedSubobject ? EPropertySearchResult::NoPropertiesFound : bWorldObjectIsSubobject|| bSnapshotObjectIsSubobject ? EPropertySearchResult::FoundProperties : TOptional<FApplySnapshotFilter::EPropertySearchResult>{}
661 Объявляет — const bool bAreComponents = SnapshotObject->IsA<UActorComponent>() || WorldObject->IsA<UActorComponent>();
662 Если (bAreComponents)
664   Возвращает UE::LevelSnapshots::Private::AreObjectPropertiesEquivalent(Snapshot, PropertyToHandle, SnapshotValuePtr, WorldValuePtr, DeserializedSnapshotActor, WorldActor) ? EPropertySearchResult::NoPropertiesFound : EPropertySearchResult::FoundProperties
668 Объявляет — const bool bIsSubobject = bPropertyMarkedAsSubobject || SnapshotObject->IsIn(DeserializedSnapshotActor);
669 Если (bIsSubobject)
671   Возвращает Internal::AreSubobjectsAllowed(SnapshotObject, WorldObject) ? FilterSubobjectPair(ContainerContext.MapToAddTo, SnapshotObject, WorldObject) : EPropertySearchResult::NoPropertiesFound
675 Возвращает {}
```

<a id="sym-883525"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPropertyIfChangedRecursive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 678 · function

```
UE::LevelSnapshots::Private::FApplySnapshotFilter::EPropertySearchResult UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPropertyIfChangedRecursive(FPropertyContainerContext & ContainerContext,FProperty * PropertyInCommon,bool bSkipEqualityTest)
```

Границы Ctags · строки 678–702

```
680 Если (!Restorability::IsRestorableProperty(PropertyInCommon))
682   Возвращает EPropertySearchResult::NoPropertiesFound
685 Вызывает check(ContainerContext.WorldContainer)
686 Вызывает check(ContainerContext.SnapshotContainer)
688 Объявляет — TArray<FString> PropertyPath = ContainerContext.AuthoredPathInformation;
689 Вызывает PropertyPath.Add(PropertyInCommon->GetAuthoredName())
690 Объявляет — const bool bIsPropertyValid = EFilterResult::CanInclude(Filter->IsPropertyValid( { DeserializedSnapshotActor, WorldActor, ContainerContext.SnapshotContainer, ContainerContext.WorldContainer, PropertyInCommon, PropertyPath } ));
694 Если (bIsPropertyValid && (bSkipEqualityTest || TrackChangedProperties(ContainerContext, PropertyInCommon) == EPropertySearchResult::FoundProperties))
698   Вызывает ContainerContext.SelectionToAddTo.AddProperty(ContainerContext.PropertyChain.MakeAppended(PropertyInCommon))
699   Возвращает EPropertySearchResult::FoundProperties
701 Возвращает EPropertySearchResult::NoPropertiesFound
```

<a id="sym-883526"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackChangedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.cpp, строка 704 · function

```
UE::LevelSnapshots::Private::FApplySnapshotFilter::EPropertySearchResult UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackChangedProperties(FPropertyContainerContext & ContainerContext,FProperty * PropertyInCommon)
```

Границы Ctags · строки 704–724

```
706 Объявляет — const TOptional<EPropertySearchResult> StructResult = HandlePossibleStructProperty(ContainerContext, PropertyInCommon);
707 Если (StructResult.IsSet())
709   Возвращает *StructResult
712 Объявляет — const TOptional<EPropertySearchResult> SubobjectResult = HandlePossibleSubobjectProperties(ContainerContext, PropertyInCommon);
713 Если (SubobjectResult.IsSet())
715   Возвращает *SubobjectResult
718 Если (!AreSnapshotAndOriginalPropertiesEquivalent(Snapshot, PropertyInCommon, ContainerContext.SnapshotContainer, ContainerContext.WorldContainer, DeserializedSnapshotActor, WorldActor))
720   Возвращает EPropertySearchResult::FoundProperties
723 Возвращает EPropertySearchResult::NoPropertiesFound
```

<a id="sym-883527"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::Make

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.h, строка 18 · prototype

```
FApplySnapshotFilter UE::LevelSnapshots::Private::FApplySnapshotFilter::Make(ULevelSnapshot * Snapshot,AActor * DeserializedSnapshotActor,AActor * WorldActor,const ULevelSnapshotFilter * Filter)
```

[Разбор связанной реализации](symbols-0884.md#sym-883489)

<a id="sym-883528"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::ApplyFilterToFindSelectedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.h, строка 20 · prototype

```
void UE::LevelSnapshots::Private::FApplySnapshotFilter::ApplyFilterToFindSelectedProperties(FPropertySelectionMap & MapToAddTo)
```

[Разбор связанной реализации](symbols-0884.md#sym-883490)

<a id="sym-883529"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::FPropertyContainerContext::FPropertyContainerContext

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.h, строка 51 · prototype

```
UE::LevelSnapshots::Private::FApplySnapshotFilter::FPropertyContainerContext::FPropertyContainerContext(FPropertySelectionMap & MapToAddTo,FPropertySelection & SelectionToAddTo,UStruct * ContainerClass,void * SnapshotContainer,void * WorldContainer,UObject * AnalysedSnapshotObject,UObject * AnalysedWorldObject,const TArray<FString> & AuthoredPathInformation,const FLevelSnapshotPropertyChain & PropertyChain,UClass * RootClass)
```

[Разбор связанной реализации](symbols-0884.md#sym-883491)

<a id="sym-883530"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::FApplySnapshotFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.h, строка 60 · prototype

```
UE::LevelSnapshots::Private::FApplySnapshotFilter::FApplySnapshotFilter(ULevelSnapshot * Snapshot,AActor * DeserializedSnapshotActor,AActor * WorldActor,const ULevelSnapshotFilter * Filter)
```

[Разбор связанной реализации](symbols-0884.md#sym-883492)

<a id="sym-883531"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::EnsureParametersAreValid

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.h, строка 61 · prototype

```
bool UE::LevelSnapshots::Private::FApplySnapshotFilter::EnsureParametersAreValid() const
```

[Разбор связанной реализации](symbols-0884.md#sym-883493)

<a id="sym-883532"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::AnalyseComponentRestoration

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.h, строка 63 · prototype

```
void UE::LevelSnapshots::Private::FApplySnapshotFilter::AnalyseComponentRestoration(FPropertySelectionMap & MapToAddTo)
```

[Разбор связанной реализации](symbols-0884.md#sym-883494)

<a id="sym-883533"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::FilterActorPair

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.h, строка 66 · prototype

```
void UE::LevelSnapshots::Private::FApplySnapshotFilter::FilterActorPair(FPropertySelectionMap & MapToAddTo)
```

[Разбор связанной реализации](symbols-0884.md#sym-883498)

Комментарий исходника

```
Container types: actors, subobjects, structs, custom subobjects
```

<a id="sym-883534"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::FilterSubobjectPair

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.h, строка 67 · prototype

```
EPropertySearchResult UE::LevelSnapshots::Private::FApplySnapshotFilter::FilterSubobjectPair(FPropertySelectionMap & MapToAddTo,UObject * SnapshotSubobject,UObject * WorldSubobject)
```

[Разбор связанной реализации](symbols-0884.md#sym-883499)

<a id="sym-883535"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::FilterStructPair

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.h, строка 68 · prototype

```
EPropertySearchResult UE::LevelSnapshots::Private::FApplySnapshotFilter::FilterStructPair(FPropertyContainerContext & Parent,FStructProperty * StructProperty)
```

[Разбор связанной реализации](symbols-0884.md#sym-883501)

<a id="sym-883536"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::FindAndFilterCustomSubobjectPairs

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.h, строка 69 · prototype

```
EFilterObjectPropertiesResult UE::LevelSnapshots::Private::FApplySnapshotFilter::FindAndFilterCustomSubobjectPairs(FPropertySelectionMap & MapToAddTo,UObject * SnapshotOwner,UObject * WorldOwner)
```

[Разбор связанной реализации](symbols-0884.md#sym-883502)

<a id="sym-883537"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackChangedRootProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.h, строка 72 · prototype

```
void UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackChangedRootProperties(FPropertyContainerContext & ContainerContext,UObject * SnapshotObject,UObject * WorldObject)
```

[Разбор связанной реализации](symbols-0884.md#sym-883504)

Комментарий исходника

```
Start property recursion
```

<a id="sym-883538"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::HandlePossibleStructProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.h, строка 73 · prototype

```
TOptional<EPropertySearchResult> UE::LevelSnapshots::Private::FApplySnapshotFilter::HandlePossibleStructProperty(FPropertyContainerContext & ContainerContext,FProperty * PropertyToHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-883539"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackChangedPropertiesInStruct

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.h, строка 74 · prototype

```
EPropertySearchResult UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackChangedPropertiesInStruct(FPropertyContainerContext & ContainerContext)
```

[Разбор связанной реализации](symbols-0884.md#sym-883506)

<a id="sym-883540"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::PreApplyFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.h, строка 77 · prototype

```
void UE::LevelSnapshots::Private::FApplySnapshotFilter::PreApplyFilter(FPropertyContainerContext & ContainerContext,UObject * SnapshotObject,UObject * WorldObject)
```

[Разбор связанной реализации](symbols-0884.md#sym-883507)

Комментарий исходника

```
Registered callbacks for ILevelSnapshotsModule
```

<a id="sym-883541"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::PostApplyFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.h, строка 78 · prototype

```
void UE::LevelSnapshots::Private::FApplySnapshotFilter::PostApplyFilter(FPropertyContainerContext & ContainerContext,UObject * SnapshotObject,UObject * WorldObject)
```

[Разбор связанной реализации](symbols-0884.md#sym-883508)

<a id="sym-883542"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::ExtendAnalysedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.h, строка 79 · prototype

```
void UE::LevelSnapshots::Private::FApplySnapshotFilter::ExtendAnalysedProperties(FPropertyContainerContext & ContainerContext,UObject * SnapshotObject,UObject * WorldObject)
```

[Разбор связанной реализации](symbols-0884.md#sym-883509)

<a id="sym-883543"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::HandlePossibleSubobjectProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.h, строка 82 · prototype

```
TOptional<EPropertySearchResult> UE::LevelSnapshots::Private::FApplySnapshotFilter::HandlePossibleSubobjectProperties(FPropertyContainerContext & ContainerContext,FProperty * PropertyToHandle)
```

Комментарий исходника

```
Subobject analysis
```

<a id="sym-883544"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleArraySubobjectProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.h, строка 83 · prototype

```
TOptional<EPropertySearchResult> UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleArraySubobjectProperties(FPropertyContainerContext & ContainerContext,FArrayProperty * PropertyToHandle)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 413](symbols-0884.md#sym-883510)

<a id="sym-883545"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleSetSubobjectProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.h, строка 84 · prototype

```
TOptional<EPropertySearchResult> UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleSetSubobjectProperties(FPropertyContainerContext & ContainerContext,FSetProperty * PropertyToHandle)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 417](symbols-0884.md#sym-883510)

<a id="sym-883546"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleMapSubobjectProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.h, строка 85 · prototype

```
TOptional<EPropertySearchResult> UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleMapSubobjectProperties(FPropertyContainerContext & ContainerContext,FMapProperty * PropertyToHandle)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-0884.md#sym-883510)

<a id="sym-883547"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleSubobjectsInCollection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.h, строка 87 · prototype

```
TOptional<EPropertySearchResult> UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleSubobjectsInCollection(FPropertyContainerContext & ContainerContext,FObjectPropertyBase * ObjectProperty,TCollectionData & Detail)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 466](symbols-0884.md#sym-883511) · [строка 531](symbols-0884.md#sym-883515) · [строка 575](symbols-0884.md#sym-883519)

<a id="sym-883548"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleSubobjectProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.h, строка 88 · prototype

```
TOptional<EPropertySearchResult> UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPossibleSubobjectProperties(FPropertyContainerContext & ContainerContext,FObjectPropertyBase * PropertyToHandle,void * SnapshotValuePtr,void * WorldValuePtr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 428](symbols-0884.md#sym-883510)

<a id="sym-883549"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPropertyIfChangedRecursive

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.h, строка 91 · prototype

```
EPropertySearchResult UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackPropertyIfChangedRecursive(FPropertyContainerContext & ContainerContext,FProperty * PropertyInCommon,bool bSkipEqualityTest=false)
```

[Разбор связанной реализации](symbols-0884.md#sym-883525)

Комментарий исходника

```
Single property analysis
```

<a id="sym-883550"></a>

## UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackChangedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/ApplySnapshotFilter.h, строка 92 · prototype

```
EPropertySearchResult UE::LevelSnapshots::Private::FApplySnapshotFilter::TrackChangedProperties(FPropertyContainerContext & ContainerContext,FProperty * PropertyInCommon)
```

[Разбор связанной реализации](symbols-0884.md#sym-883526)

<a id="sym-883551"></a>

## UE::LevelSnapshots::Private::Internal::HaveDifferentPropertyValues

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.cpp, строка 30 · function

```
bool UE::LevelSnapshots::Private::Internal::HaveDifferentPropertyValues(ULevelSnapshot * Snapshot,UObject * SnapshotObject,UObject * WorldObject,AActor * SnapshotActor,AActor * WorldActor)
```

AST · строки 30–57

```
32 Объявляет — UClass* ClassToIterate = SnapshotObject->GetClass();
34 Объявляет — FLevelSnapshotsModule& Module = FModuleManager::Get().GetModuleChecked<FLevelSnapshotsModule>("LevelSnapshots");
35 Объявляет — const FPropertyComparerArray PropertyComparers = Module.GetPropertyComparerForClass(ClassToIterate);
36 Цикл — for (TFieldIterator<FProperty> FieldIt(ClassToIterate); FieldIt; ++FieldIt)
39   Объявляет — const FPropertyComparisonParams Params { Snapshot, ClassToIterate, *FieldIt, SnapshotObject, WorldObject, SnapshotObject, WorldObject, SnapshotActor, WorldActor} ;
40   Объявляет — const IPropertyComparer::EPropertyComparison ComparisonResult = Module.ShouldConsiderPropertyEqual(PropertyComparers, Params);
42   Выбор ветви — switch (ComparisonResult)
44     Ветка IPropertyComparer::EPropertyComparison::TreatEqual
45       Переходит к следующей итерации — continue;
46     Ветка IPropertyComparer::EPropertyComparison::TreatUnequal
47       Возвращает true
48     Ветка default
49       Если (!UE::LevelSnapshots::Private::AreSnapshotAndOriginalPropertiesEquivalent(Snapshot, *FieldIt, SnapshotObject, WorldObject, SnapshotActor, WorldActor))
51         Возвращает true
56 Возвращает false
```

<a id="sym-883552"></a>

## UE::LevelSnapshots::Private::Internal::EnqueueMatchingCustomSubobjects

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.cpp, строка 59 · function

```
bool UE::LevelSnapshots::Private::Internal::EnqueueMatchingCustomSubobjects(TInlineComponentArray<TPair<UObject *,UObject * >> & SnapshotOriginalPairsToProcess,const FWorldSnapshotData & WorldData,UObject * SnapshotObject,UObject * WorldObject)
```

AST · строки 59–78

```
61 Объявляет — bool bFailedToMatchAllObjects = false;
62 Вызывает ForEachMatchingCustomSubobjectPair(WorldData, SnapshotObject, WorldObject, [&SnapshotOriginalPairsToProcess, &WorldData, &bFailedToMatchAllObjects](UObject* SnapshotSubobject, UObject* WorldSubobject) { SnapshotOriginalPairsToProcess.Add(TPair<UObject*, UObject*>(SnapshotSubobject, WorldSubobject)); if (!bFailedToMatchAllObjects) { bFailedToMatchAllObjects |= EnqueueMatchingCustomSubobjects(SnapshotOriginalPairsToProcess, WorldData, SnapshotSubobject, WorldSubobject); } }, [&bFailedToMatchAllObjects](UObject*) { bFailedToMatchAllObjects = true; } )
77 Возвращает bFailedToMatchAllObjects
```

<a id="sym-883553"></a>

## UE::LevelSnapshots::Private::Internal::EnqueueMatchingCustomSubobjects::__anone30f294b0102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.cpp, строка 64 · function

```
UE::LevelSnapshots::Private::Internal::EnqueueMatchingCustomSubobjects::__anone30f294b0102(UObject* SnapshotSubobject, UObject* WorldSubobject)
```

Лямбда AST · строки 64–70

```
63 Захват лямбды — [&SnapshotOriginalPairsToProcess, &WorldData, &bFailedToMatchAllObjects]
65 Вызывает SnapshotOriginalPairsToProcess.Add(TPair<UObject*, UObject*>(SnapshotSubobject, WorldSubobject))
66 Если (!bFailedToMatchAllObjects)
68   Обновляет bFailedToMatchAllObjects операцией |= с EnqueueMatchingCustomSubobjects(SnapshotOriginalPairsToProcess, WorldData, SnapshotSubobject, WorldSubobject)
```

<a id="sym-883554"></a>

## UE::LevelSnapshots::Private::Internal::EnqueueMatchingCustomSubobjects::__anone30f294b0202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.cpp, строка 72 · function

```
UE::LevelSnapshots::Private::Internal::EnqueueMatchingCustomSubobjects::__anone30f294b0202(UObject*)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — [&bFailedToMatchAllObjects]
73 Записывает в bFailedToMatchAllObjects значение true
```

<a id="sym-883555"></a>

## UE::LevelSnapshots::Private::Internal::TryFindMatchingComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.cpp, строка 80 · function

```
UActorComponent * UE::LevelSnapshots::Private::Internal::TryFindMatchingComponent(AActor * ActorToSearchOn,UActorComponent * CounterpartComponentToMatch)
```

AST · строки 80–94

```
82 Объявляет — UActorComponent* MatchedComponent = FindMatchingComponent(ActorToSearchOn, CounterpartComponentToMatch);
83 Если (MatchedComponent && MatchedComponent->GetClass() != CounterpartComponentToMatch->GetClass())
85   Вызывает UE_LOGF(LogLevelSnapshots, Error, "Components named %ls were matched to each other but had differing classes (%ls and %ls).", *CounterpartComponentToMatch->GetName(), *MatchedComponent->GetClass()->GetName(), *CounterpartComponentToMatch->GetClass()->GetName() )
90   Возвращает nullptr
93 Возвращает MatchedComponent
```

<a id="sym-883556"></a>

## UE::LevelSnapshots::Private::Internal::EnqueueMatchingComponents

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.cpp, строка 97 · function

```
bool UE::LevelSnapshots::Private::Internal::EnqueueMatchingComponents(ULevelSnapshot * Snapshot,TInlineComponentArray<TPair<UObject *,UObject * >> & SnapshotOriginalPairsToProcess,const FWorldSnapshotData & WorldData,AActor * SnapshotActor,AActor * WorldActor)
```

AST · строки 97–116

```
99 Объявляет — bool bFoundUnmatchedObjects = false;
100 Вызывает UE::LevelSnapshots::Private::IterateRestorableComponents(Snapshot, SnapshotActor, WorldActor, [&SnapshotOriginalPairsToProcess, &WorldData, &bFoundUnmatchedObjects](UActorComponent* SnapshotComp, UActorComponent* WorldComp) { bFoundUnmatchedObjects |= EnqueueMatchingCustomSubobjects(SnapshotOriginalPairsToProcess, WorldData, SnapshotComp, WorldComp); SnapshotOriginalPairsToProcess.Add(TPair<UObject*, UObject*>(SnapshotComp, WorldComp)); }, [&bFoundUnmatchedObjects](UActorComponent* SnapshotComp) { bFoundUnmatchedObjects = true; }, [&bFoundUnmatchedObjects](UActorComponent* WorldComp) { bFoundUnmatchedObjects = true; })
115 Возвращает bFoundUnmatchedObjects
```

<a id="sym-883557"></a>

## UE::LevelSnapshots::Private::Internal::EnqueueMatchingComponents::__anone30f294b0302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.cpp, строка 102 · function

```
UE::LevelSnapshots::Private::Internal::EnqueueMatchingComponents::__anone30f294b0302(UActorComponent* SnapshotComp, UActorComponent* WorldComp)
```

Лямбда AST · строки 102–105

```
101 Захват лямбды — [&SnapshotOriginalPairsToProcess, &WorldData, &bFoundUnmatchedObjects]
103 Обновляет bFoundUnmatchedObjects операцией |= с EnqueueMatchingCustomSubobjects(SnapshotOriginalPairsToProcess, WorldData, SnapshotComp, WorldComp)
104 Вызывает SnapshotOriginalPairsToProcess.Add(TPair<UObject*, UObject*>(SnapshotComp, WorldComp))
```

<a id="sym-883558"></a>

## UE::LevelSnapshots::Private::Internal::EnqueueMatchingComponents::__anone30f294b0402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.cpp, строка 107 · function

```
UE::LevelSnapshots::Private::Internal::EnqueueMatchingComponents::__anone30f294b0402(UActorComponent* SnapshotComp)
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — [&bFoundUnmatchedObjects]
108 Записывает в bFoundUnmatchedObjects значение true
```

<a id="sym-883559"></a>

## UE::LevelSnapshots::Private::Internal::EnqueueMatchingComponents::__anone30f294b0502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.cpp, строка 111 · function

```
UE::LevelSnapshots::Private::Internal::EnqueueMatchingComponents::__anone30f294b0502(UActorComponent* WorldComp)
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — [&bFoundUnmatchedObjects]
112 Записывает в bFoundUnmatchedObjects значение true
```

<a id="sym-883560"></a>

## UE::LevelSnapshots::Private::IterateRestorableComponents

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.cpp, строка 119 · function

```
void UE::LevelSnapshots::Private::IterateRestorableComponents(ULevelSnapshot * Snapshot,AActor * SnapshotActor,AActor * WorldActor,FHandleMatchedActorComponent OnComponentsMatched,FHandleUnmatchedActorComponent OnSnapshotComponentUnmatched,FHandleUnmatchedActorComponent OnWorldComponentUnmatched)
```

Границы Ctags · строки 119–149

```
121 Объявляет — const FSoftObjectPath WorldActorPath = WorldActor;
122 Перебор — for (UActorComponent* WorldComp : WorldActor->GetComponents())
124   Если (!Restorability::IsComponentDesirableForCapture(WorldComp))
126     Переходит к следующей итерации — continue;
129   Объявляет — UActorComponent* SnapshotMatchedComp = Internal::TryFindMatchingComponent(SnapshotActor, WorldComp);
130   Если (SnapshotMatchedComp && HasSavedComponentData(Snapshot->GetSerializedData(), WorldActorPath, WorldComp))
132     Вызывает OnComponentsMatched(SnapshotMatchedComp, WorldComp)
134   Иначе
134     Если (!SnapshotMatchedComp)
136       Вызывает OnWorldComponentUnmatched(WorldComp)
140 Перебор — for (UActorComponent* SnapshotComp : SnapshotActor->GetComponents())
142   Если (Restorability::IsComponentDesirableForCapture(SnapshotComp) && HasSavedComponentData(Snapshot->GetSerializedData(), WorldActorPath, SnapshotComp) && Internal::TryFindMatchingComponent(WorldActor, SnapshotComp) == nullptr)
146     Вызывает OnSnapshotComponentUnmatched(SnapshotComp)
```

<a id="sym-883561"></a>

## UE::LevelSnapshots::Private::Internal::ExtractRootToLeafComponentPath

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.cpp, строка 153 · function

```
FString UE::LevelSnapshots::Private::Internal::ExtractRootToLeafComponentPath(const FSoftObjectPath & ComponentPath)
```

AST · строки 153–158

```
155 Объявляет — const TOptional<int32> FirstDotAfterActorName = UE::LevelSnapshots::Private::FindDotAfterActorName(ComponentPath);
157 Возвращает ensure(FirstDotAfterActorName) ? ComponentPath.GetSubPathString().RightChop(*FirstDotAfterActorName) : FString()
```

<a id="sym-883562"></a>

## UE::LevelSnapshots::Private::FindMatchingComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.cpp, строка 161 · function

```
UActorComponent * UE::LevelSnapshots::Private::FindMatchingComponent(AActor * ActorToSearchOn,const FSoftObjectPath & ComponentPath)
```

Границы Ctags · строки 161–179

```
163 Объявляет — const FString RootToLeafPath = Internal::ExtractRootToLeafComponentPath(ComponentPath);
164 Если (!ensure(!RootToLeafPath.IsEmpty()))
166   Возвращает nullptr
169 Перебор — for (UActorComponent* Component : ActorToSearchOn->GetComponents())
171   Объявляет — const FString OtherRootToLeaf = Internal::ExtractRootToLeafComponentPath(Component);
172   Если (RootToLeafPath.Equals(OtherRootToLeaf))
174     Возвращает Component
178 Возвращает nullptr
```

<a id="sym-883563"></a>

## UE::LevelSnapshots::Private::HasOriginalChangedPropertiesSinceSnapshotWasTaken

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.cpp, строка 181 · function

```
bool UE::LevelSnapshots::Private::HasOriginalChangedPropertiesSinceSnapshotWasTaken(ULevelSnapshot * Snapshot,AActor * SnapshotActor,AActor * WorldActor)
```

Границы Ctags · строки 181–222

```
183 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(HasOriginalChangedProperties)
185 Если (!IsValid(SnapshotActor) || !IsValid(WorldActor))
187   Возвращает SnapshotActor != WorldActor
190 Объявляет — UClass* SnapshotClass = SnapshotActor->GetClass();
191 Объявляет — UClass* WorldClass = WorldActor->GetClass();
192 Если (SnapshotClass != WorldClass)
194   Возвращает true
197 Объявляет — TInlineComponentArray<TPair<UObject*, UObject*>> SnapshotOriginalPairsToProcess;
198 Вызывает SnapshotOriginalPairsToProcess.Add(TPair<UObject*, UObject*>(SnapshotActor, WorldActor))
200 Объявляет — const bool bFailedToMatchAllComponentObjects = Internal::EnqueueMatchingComponents(Snapshot, SnapshotOriginalPairsToProcess, Snapshot->GetSerializedData(), SnapshotActor, WorldActor);
201 Если (bFailedToMatchAllComponentObjects)
203   Возвращает true
206 Объявляет — const bool bFailedToMatchAllSubobjects = Internal::EnqueueMatchingCustomSubobjects(SnapshotOriginalPairsToProcess, Snapshot->GetSerializedData(), SnapshotActor, WorldActor);
207 Если (bFailedToMatchAllSubobjects)
209   Возвращает true
212 Перебор — for (const TPair<UObject*, UObject*>& NextPair : SnapshotOriginalPairsToProcess)
214   Объявляет — UObject* const SnapshotObject = NextPair.Key;
215   Объявляет — UObject* const WorldObject = NextPair.Value;
216   Если (Internal::HaveDifferentPropertyValues(Snapshot, SnapshotObject, WorldObject, SnapshotActor, WorldActor))
218     Возвращает true
221 Возвращает false
```

<a id="sym-883564"></a>

## UE::LevelSnapshots::Private::AreMapPropertiesEquivalent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.cpp, строка 226 · prototype

```
bool UE::LevelSnapshots::Private::AreMapPropertiesEquivalent(ULevelSnapshot * Snapshot,const FMapProperty * MapProperty,void * SnapshotValuePtr,void * WorldValuePtr,AActor * SnapshotActor,AActor * WorldActor)
```

[Разбор связанной реализации](symbols-0884.md#sym-883567)

<a id="sym-883565"></a>

## UE::LevelSnapshots::Private::AreSetPropertiesEquivalent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.cpp, строка 227 · prototype

```
bool UE::LevelSnapshots::Private::AreSetPropertiesEquivalent(ULevelSnapshot * Snapshot,const FSetProperty * SetProperty,void * SnapshotValuePtr,void * WorldValuePtr,AActor * SnapshotActor,AActor * WorldActor)
```

[Разбор связанной реализации](symbols-0884.md#sym-883568)

<a id="sym-883566"></a>

## UE::LevelSnapshots::Private::AreSnapshotAndOriginalPropertiesEquivalent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.cpp, строка 230 · function

```
bool UE::LevelSnapshots::Private::AreSnapshotAndOriginalPropertiesEquivalent(ULevelSnapshot * Snapshot,const FProperty * LeafProperty,void * SnapshotContainer,void * WorldContainer,AActor * SnapshotActor,AActor * WorldActor)
```

Границы Ctags · строки 230–317

```
233 Объявляет — const bool bIsInnnerCollectionProperty = IsPropertyInCollection(LeafProperty);
234 Если (!bIsInnnerCollectionProperty && !Restorability::IsRestorableProperty(LeafProperty))
236   Возвращает true
239 Цикл — for (int32 i = 0; i < LeafProperty->ArrayDim; ++i)
241   Объявляет — void* SnapshotValuePtr = LeafProperty->ContainerPtrToValuePtr<void>(SnapshotContainer, i);
242   Объявляет — void* WorldValuePtr = LeafProperty->ContainerPtrToValuePtr<void>(WorldContainer, i);
245   Если (const FNumericProperty* NumericProperty = CastField<FNumericProperty>(LeafProperty))
247     Возвращает AreNumericPropertiesNearlyEqual(NumericProperty, SnapshotValuePtr, WorldValuePtr)
251   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(LeafProperty))
253     Цикл — for (TFieldIterator<FProperty> FieldIt(StructProperty->Struct); FieldIt; ++FieldIt)
255       Если (!AreSnapshotAndOriginalPropertiesEquivalent(Snapshot, *FieldIt, SnapshotValuePtr, WorldValuePtr, SnapshotActor, WorldActor))
257         Возвращает false
260     Возвращает true
264   Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(LeafProperty))
266     Возвращает AreObjectPropertiesEquivalent(Snapshot, ObjectProperty, SnapshotValuePtr, WorldValuePtr, SnapshotActor, WorldActor)
271   Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(LeafProperty))
273     Объявляет — FScriptArrayHelper SnapshotArray(ArrayProperty, SnapshotValuePtr);
274     Объявляет — FScriptArrayHelper WorldArray(ArrayProperty, WorldValuePtr);
275     Если (SnapshotArray.Num() != WorldArray.Num())
277       Возвращает false
280     Цикл — for (int32 j = 0; j < SnapshotArray.Num(); ++j)
282       Объявляет — void* SnapshotElementValuePtr = SnapshotArray.GetRawPtr(j);
283       Объявляет — void* WorldElementValuePtr = WorldArray.GetRawPtr(j);
285       Если (!AreSnapshotAndOriginalPropertiesEquivalent(Snapshot, ArrayProperty->Inner, SnapshotElementValuePtr, WorldElementValuePtr, SnapshotActor, WorldActor))
287         Возвращает false
290     Возвращает true
293   Если (const FMapProperty* MapProperty = CastField<FMapProperty>(LeafProperty))
295     Возвращает AreMapPropertiesEquivalent(Snapshot, MapProperty, SnapshotValuePtr, WorldValuePtr, SnapshotActor, WorldActor)
298   Если (const FSetProperty* SetProperty = CastField<FSetProperty>(LeafProperty))
300     Возвращает AreSetPropertiesEquivalent(Snapshot, SetProperty, SnapshotValuePtr, WorldValuePtr, SnapshotActor, WorldActor)
303   Если (const FTextProperty* TextProperty = CastField<FTextProperty>(LeafProperty))
305     Объявляет — const FText& SnapshotText = TextProperty->GetPropertyValue_InContainer(SnapshotContainer);
306     Объявляет — const FText& WorldText = TextProperty->GetPropertyValue_InContainer(WorldContainer);
307     Возвращает SnapshotText.IdenticalTo(WorldText, ETextIdenticalModeFlags::None) || SnapshotText.ToString().Equals(WorldText.ToString())
311   Если (!LeafProperty->Identical_InContainer(SnapshotContainer, WorldContainer, i, PPF_DeepComparison | PPF_DeepCompareDSOsOnly))
313     Возвращает false
316 Возвращает true
```

<a id="sym-883567"></a>

## UE::LevelSnapshots::Private::AreMapPropertiesEquivalent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.cpp, строка 319 · function

```
bool UE::LevelSnapshots::Private::AreMapPropertiesEquivalent(ULevelSnapshot * Snapshot,const FMapProperty * MapProperty,void * SnapshotValuePtr,void * WorldValuePtr,AActor * SnapshotActor,AActor * WorldActor)
```

Границы Ctags · строки 319–345

```
322 Объявляет — FScriptMapHelper SnapshotMap(MapProperty, SnapshotValuePtr);
323 Объявляет — FScriptMapHelper WorldMap(MapProperty, WorldValuePtr);
324 Если (SnapshotMap.Num() != WorldMap.Num())
326   Возвращает false
329 Объявляет — FScriptMapHelper::FIterator SnapshotMapIterator(SnapshotMap);
330 Объявляет — FScriptMapHelper::FIterator WorldMapIterator(WorldMap);
332 Цикл — for (; SnapshotMapIterator && WorldMapIterator; ++SnapshotMapIterator, ++WorldMapIterator)
334   Объявляет — void* const SnapshotPairPtr = SnapshotMap.GetPairPtr(SnapshotMapIterator);
335   Объявляет — void* const WorldPairPtr = WorldMap.GetPairPtr(WorldMapIterator);
337   Объявляет — const bool bAreKeysEquivalent = AreSnapshotAndOriginalPropertiesEquivalent(Snapshot, SnapshotMap.KeyProp, SnapshotPairPtr, WorldPairPtr, SnapshotActor, WorldActor);
338   Объявляет — const bool bAreValuesEquivalent = AreSnapshotAndOriginalPropertiesEquivalent(Snapshot, SnapshotMap.ValueProp, SnapshotPairPtr, WorldPairPtr, SnapshotActor, WorldActor);
339   Если (!bAreKeysEquivalent || !bAreValuesEquivalent)
341     Возвращает false
344 Возвращает true
```

<a id="sym-883568"></a>

## UE::LevelSnapshots::Private::AreSetPropertiesEquivalent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.cpp, строка 347 · function

```
bool UE::LevelSnapshots::Private::AreSetPropertiesEquivalent(ULevelSnapshot * Snapshot,const FSetProperty * SetProperty,void * SnapshotValuePtr,void * WorldValuePtr,AActor * SnapshotActor,AActor * WorldActor)
```

Границы Ctags · строки 347–368

```
350 Объявляет — FScriptSetHelper SnapshotMap(SetProperty, SnapshotValuePtr);
351 Объявляет — FScriptSetHelper WorldMap(SetProperty, WorldValuePtr);
352 Если (SnapshotMap.Num() != WorldMap.Num())
354   Возвращает false
357 Цикл — for (int32 j = 0; j < SnapshotMap.Num(); ++j)
359   Объявляет — void* const SnapshotElemValuePtr = SnapshotMap.GetElementPtr(j);
360   Объявляет — void* const WorldElemValuePtr = WorldMap.GetElementPtr(j);
362   Если (!AreSnapshotAndOriginalPropertiesEquivalent(Snapshot, SetProperty->ElementProp, SnapshotElemValuePtr, WorldElemValuePtr, SnapshotActor, WorldActor))
364     Возвращает false
367 Возвращает true
```

<a id="sym-883569"></a>

## UE::LevelSnapshots::Private::AreObjectPropertiesEquivalent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.cpp, строка 370 · function

```
bool UE::LevelSnapshots::Private::AreObjectPropertiesEquivalent(ULevelSnapshot * Snapshot,const FObjectPropertyBase * ObjectProperty,void * SnapshotValuePtr,void * WorldValuePtr,AActor * SnapshotActor,AActor * WorldActor)
```

Границы Ctags · строки 370–383

```
375 Если (ObjectProperty->Identical(SnapshotValuePtr, WorldValuePtr, 0))
377   Возвращает true
380 Объявляет — UObject* SnapshotObject = ObjectProperty->GetObjectPropertyValue(SnapshotValuePtr);
381 Объявляет — UObject* WorldObject = ObjectProperty->GetObjectPropertyValue(WorldValuePtr);
382 Возвращает AreReferencesEquivalent(Snapshot, SnapshotObject, WorldObject, SnapshotActor, WorldActor)
```

<a id="sym-883570"></a>

## UE::LevelSnapshots::Private::Internal::HaveSameNames

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.cpp, строка 388 · function

```
bool UE::LevelSnapshots::Private::Internal::HaveSameNames(UObject * SnapshotPropertyValue,UObject * OriginalPropertyValue,const FSnapshotDataCache & Cache)
```

AST · строки 388–419

```
390 Объявляет — AActor* SnapshotOwningActor = SnapshotPropertyValue->GetTypedOuter<AActor>();
391 Объявляет — AActor* OriginalOwningActor = OriginalPropertyValue->GetTypedOuter<AActor>();
392 Если (!ensureMsgf(SnapshotOwningActor && OriginalOwningActor, TEXT("This is weird: the objects are part of a world and not actors, so they should be subobjects of actors, like components. Investigate")))
394   Возвращает false
398 Объявляет — const AActor* EquivalentSnapshotActor = GetRawPointerOrNull(UE::LevelSnapshots::Private::GetPreallocatedIfCached(OriginalOwningActor, Cache));
399 Объявляет — const bool bAreOwnedByEquivalentActors = EquivalentSnapshotActor == SnapshotOwningActor;
400 Если (!bAreOwnedByEquivalentActors)
402   Возвращает false
406 Объявляет — UObject* CurrentSnapshotOuter = SnapshotPropertyValue;
407 Объявляет — UObject* CurrentOriginalOuter = OriginalPropertyValue;
408 Цикл — for (; CurrentSnapshotOuter != SnapshotOwningActor && CurrentOriginalOuter != OriginalOwningActor; CurrentSnapshotOuter = CurrentSnapshotOuter->GetOuter(), CurrentOriginalOuter = CurrentOriginalOuter->GetOuter())
410   Объявляет — const bool bHaveSameName = CurrentSnapshotOuter->GetFName().IsEqual(CurrentOriginalOuter->GetFName());
412   Если (!bHaveSameName)
414     Возвращает false
418 Возвращает true
```

<a id="sym-883571"></a>

## UE::LevelSnapshots::Private::Internal::AreEquivalentSubobjects

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.cpp, строка 421 · function

```
bool UE::LevelSnapshots::Private::Internal::AreEquivalentSubobjects(ULevelSnapshot * Snapshot,UObject * SnapshotPropertyValue,UObject * OriginalPropertyValue,AActor * SnapshotActor,AActor * OriginalActor)
```

AST · строки 421–430

```
423 Объявляет — AActor* OwningSnapshotActor = SnapshotPropertyValue->GetTypedOuter<AActor>();
424 Объявляет — AActor* OwningWorldActor = OriginalPropertyValue->GetTypedOuter<AActor>();
425 Если (ensure(OwningSnapshotActor && OwningWorldActor))
427   Возвращает AreActorsEquivalent(OwningSnapshotActor, OwningWorldActor, Snapshot->GetSerializedData(), Snapshot->GetCache()) && !HaveDifferentPropertyValues(Snapshot, SnapshotPropertyValue, OriginalPropertyValue, SnapshotActor, OriginalActor)
429 Возвращает false
```

<a id="sym-883572"></a>

## UE::LevelSnapshots::Private::AreReferencesEquivalent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.cpp, строка 433 · function

```
bool UE::LevelSnapshots::Private::AreReferencesEquivalent(ULevelSnapshot * Snapshot,UObject * SnapshotPropertyValue,UObject * OriginalPropertyValue,AActor * SnapshotActor,AActor * OriginalActor)
```

Границы Ctags · строки 433–479

```
435 Если (SnapshotPropertyValue == nullptr || OriginalPropertyValue == nullptr)
438   Объявляет — const bool bWorldObjectIsSubobject = OriginalPropertyValue && !OriginalPropertyValue->IsA<AActor>() && OriginalPropertyValue->IsInA(AActor::StaticClass());
439   Объявляет — const bool bIsOldSnapshot = Snapshot->GetSerializedData().SnapshotVersionInfo.GetSnapshotCustomVersion() < FSnapshotCustomVersion::SubobjectSupport;
440   Объявляет — const bool bOldSnapshotDataDidNotCaptureSubobjects = bIsOldSnapshot && bWorldObjectIsSubobject && SnapshotPropertyValue == nullptr;
442   Возвращает bOldSnapshotDataDidNotCaptureSubobjects || SnapshotPropertyValue == OriginalPropertyValue
444 Если (SnapshotPropertyValue->GetClass() != OriginalPropertyValue->GetClass())
446   Возвращает false
449 Если (AActor* OriginalActorReference = Cast<AActor>(OriginalPropertyValue))
451   Возвращает AreActorsEquivalent(SnapshotPropertyValue, OriginalActorReference, Snapshot->GetSerializedData(), Snapshot->GetCache())
455 Объявляет — const bool bIsWorldObject = SnapshotPropertyValue->IsInA(UWorld::StaticClass()) && OriginalPropertyValue->IsInA(UWorld::StaticClass());
456 Если (bIsWorldObject)
459   Объявляет — const bool bAreComponents = SnapshotPropertyValue->IsA<UActorComponent>() && OriginalPropertyValue->IsA<UActorComponent>();
460   Возвращает (bAreComponents && Internal::HaveSameNames(SnapshotPropertyValue, OriginalPropertyValue, Snapshot->GetCache())) || !Restorability::IsSubobjectDesirableForCapture(OriginalPropertyValue) // Iterates through all properties -> possibly slow || (!bAreComponents && Internal::AreEquivalentSubobjects(Snapshot, SnapshotPropertyValue, OriginalPropertyValue, SnapshotActor, OriginalActor))
467 Объявляет — const bool bIsSnapshotObjectTransient = (SnapshotPropertyValue->GetPackage()->GetFlags() & RF_Transient) != 0;
468 Объявляет — const bool bIsWorldObjectTransient = (OriginalPropertyValue->GetPackage()->GetFlags() & RF_Transient) != 0;
469 Объявляет — const bool bAreTransient = bIsSnapshotObjectTransient || bIsWorldObjectTransient;
470 Если (bAreTransient)
472   Возвращает !Restorability::IsSubobjectDesirableForCapture(OriginalPropertyValue) // Iterates through all properties -> possibly slow || !Internal::HaveDifferentPropertyValues(Snapshot, SnapshotPropertyValue, OriginalPropertyValue, SnapshotActor, OriginalActor)
478 Возвращает SnapshotPropertyValue == OriginalPropertyValue
```

<a id="sym-883573"></a>

## UE::LevelSnapshots::Private::AreActorsEquivalent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.cpp, строка 481 · function

```
bool UE::LevelSnapshots::Private::AreActorsEquivalent(UObject * SnapshotPropertyValue,AActor * OriginalActorReference,const FWorldSnapshotData & WorldData,const FSnapshotDataCache & Cache)
```

Границы Ctags · строки 481–493

```
484 Объявляет — const FActorSnapshotData* SavedData = WorldData.ActorData.Find(OriginalActorReference);
485 Если (SavedData == nullptr)
487   Возвращает false
491 Объявляет — const TOptional<TNonNullPtr<AActor>> PreallocatedSnapshotVersion = UE::LevelSnapshots::Private::GetPreallocatedIfCached(OriginalActorReference, Cache);
492 Возвращает GetRawPointerOrNull(PreallocatedSnapshotVersion) == SnapshotPropertyValue
```

<a id="sym-883574"></a>

## UE::LevelSnapshots::Private::IterateRestorableComponents

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.h, строка 30 · prototype

```
void UE::LevelSnapshots::Private::IterateRestorableComponents(ULevelSnapshot * Snapshot,AActor * SnapshotActor,AActor * WorldActor,FHandleMatchedActorComponent OnComponentsMatched,FHandleUnmatchedActorComponent OnSnapshotComponentUnmatched,FHandleUnmatchedActorComponent OnWorldComponentUnmatched)
```

[Разбор связанной реализации](symbols-0884.md#sym-883560)

Комментарий исходника

```
Iterates through both actors' component lists and calls the appropriate callback.

@param SnapshotActor Actor stored in ULevelSnapshot's internal world
@param WorldActor Actor stored in level viewport world
@param OnComponentsMatched Called when component exists on both actors
@param OnSnapshotComponentUnmatched Called when component exists on snapshot but not on editor world
@param OnWorldComponentUnmatched Called when component exists in editor world but not in snapshot world
```

<a id="sym-883575"></a>

## UE::LevelSnapshots::Private::FindMatchingComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.h, строка 33 · prototype

```
UActorComponent * UE::LevelSnapshots::Private::FindMatchingComponent(AActor * ActorToSearchOn,const FSoftObjectPath & ComponentPath)
```

[Разбор связанной реализации](symbols-0884.md#sym-883562)

Комментарий исходника

```
Tries to find an actor component by following its full outer path, e.g. /Game/Map.Map:PersistentLevel.SomeActor.SomeParentComp.SomeChildComp will find SomeChildComp with an outer SomeParentComp.
```

<a id="sym-883576"></a>

## UE::LevelSnapshots::Private::HasOriginalChangedPropertiesSinceSnapshotWasTaken

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.h, строка 38 · prototype

```
bool UE::LevelSnapshots::Private::HasOriginalChangedPropertiesSinceSnapshotWasTaken(ULevelSnapshot * Snapshot,AActor * SnapshotActor,AActor * WorldActor)
```

[Разбор связанной реализации](symbols-0884.md#sym-883563)

Комментарий исходника

```
Checks whether the original actor has any properties that changed since the snapshot was taken.
```

<a id="sym-883577"></a>

## UE::LevelSnapshots::Private::AreSnapshotAndOriginalPropertiesEquivalent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.h, строка 46 · prototype

```
bool UE::LevelSnapshots::Private::AreSnapshotAndOriginalPropertiesEquivalent(ULevelSnapshot * Snapshot,const FProperty * LeafProperty,void * SnapshotContainer,void * WorldContainer,AActor * SnapshotActor,AActor * WorldActor)
```

[Разбор связанной реализации](symbols-0884.md#sym-883566)

Комментарий исходника

```
Checks whether the snapshot and original property value should be considered equal.
Primitive properties are trivial. Special support is needed for object references.

@param IgnoredProperties Properties to ignore
```

<a id="sym-883578"></a>

## UE::LevelSnapshots::Private::AreObjectPropertiesEquivalent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.h, строка 56 · prototype

```
bool UE::LevelSnapshots::Private::AreObjectPropertiesEquivalent(ULevelSnapshot * Snapshot,const FObjectPropertyBase * ObjectProperty,void * SnapshotValuePtr,void * WorldValuePtr,AActor * SnapshotActor,AActor * WorldActor)
```

[Разбор связанной реализации](symbols-0884.md#sym-883569)

Комментарий исходника

```
Two object properties are equivalent if they are
 - both null
 - asset references and point to the same asset
 - actor or component references
 - subobject references where 1. the subobject have the same name, 2. have the same classes, and 3. the properties are equal
```

<a id="sym-883579"></a>

## UE::LevelSnapshots::Private::AreReferencesEquivalent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.h, строка 59 · prototype

```
bool UE::LevelSnapshots::Private::AreReferencesEquivalent(ULevelSnapshot * Snapshot,UObject * SnapshotPropertyValue,UObject * OriginalPropertyValue,AActor * SnapshotActor,AActor * OriginalActor)
```

[Разбор связанной реализации](symbols-0884.md#sym-883572)

Комментарий исходника

```
Checks whether two pointers point to "equivalent" objects.
```

<a id="sym-883580"></a>

## UE::LevelSnapshots::Private::AreActorsEquivalent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/Diffing/EquivalenceUtil.h, строка 62 · prototype

```
bool UE::LevelSnapshots::Private::AreActorsEquivalent(UObject * SnapshotPropertyValue,AActor * OriginalActorReference,const FWorldSnapshotData & WorldData,const FSnapshotDataCache & Cache)
```

[Разбор связанной реализации](symbols-0884.md#sym-883573)

Комментарий исходника

```
Checks whether the two actors are equivalent
```

<a id="sym-883581"></a>

## __anon117a20c00111::TakeFirstElements

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelection.cpp, строка 9 · function

```
FArchiveSerializedPropertyChain __anon117a20c00111::TakeFirstElements(const FArchiveSerializedPropertyChain * Chain,int32 ElementsToTake)
```

AST · строки 9–22

```
11 Если (!ensure(ElementsToTake <= Chain->GetNumProperties()))
13   Возвращает *Chain
16 Объявляет — FArchiveSerializedPropertyChain Result;
17 Цикл — for (int32 i = 0; i < ElementsToTake; ++i)
19   Вызывает Result.PushProperty(Chain->GetPropertyFromStack(i), false)
21 Возвращает Result
```

<a id="sym-883582"></a>

## FLevelSnapshotPropertyChain::FLevelSnapshotPropertyChain

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelection.cpp, строка 25 · function

```
FLevelSnapshotPropertyChain::FLevelSnapshotPropertyChain(const FProperty * RootProperty)
```

Передаёт управление AppendInline с аргументами RootProperty. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает AppendInline(RootProperty)
```

<a id="sym-883583"></a>

## FLevelSnapshotPropertyChain::FLevelSnapshotPropertyChain

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelection.cpp, строка 30 · function

```
FLevelSnapshotPropertyChain::FLevelSnapshotPropertyChain(const FArchiveSerializedPropertyChain * ChainToLeaf,const FProperty * LeafProperty)
```

AST · строки 30–40

```
32 Если (ChainToLeaf)
34   Цикл — for (int32 i = 0; i < ChainToLeaf->GetNumProperties(); ++i)
36     Вызывает AppendInline(ChainToLeaf->GetPropertyFromRoot(i))
39 Вызывает AppendInline(LeafProperty)
```

<a id="sym-883584"></a>

## FLevelSnapshotPropertyChain::MakeAppended

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelection.cpp, строка 42 · function

```
FLevelSnapshotPropertyChain FLevelSnapshotPropertyChain::MakeAppended(const FProperty * Property) const
```

AST · строки 42–47

```
44 Объявляет — FLevelSnapshotPropertyChain Result = *this;
45 Вызывает Result.AppendInline(Property)
46 Возвращает Result
```

<a id="sym-883585"></a>

## FLevelSnapshotPropertyChain::AppendInline

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelection.cpp, строка 49 · function

```
void FLevelSnapshotPropertyChain::AppendInline(const FProperty * Property)
```

AST · строки 49–56

```
51 Если (ensure(Property))
54   Вызывает PushProperty(const_cast<FProperty*>(Property), false)
```

<a id="sym-883586"></a>

## FLevelSnapshotPropertyChain::FindPathToProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelection.cpp, строка 58 · function

```
TOptional<FLevelSnapshotPropertyChain> FLevelSnapshotPropertyChain::FindPathToProperty(const FProperty * InLeafProperty,const UStruct * InStructToSearch,const bool bIncludeLeafPropertyInChain)
```

AST · строки 58–119

```
61 Операция — struct Local { static bool MakePropertyChainFromLeafProperty( const FProperty* InLeafProperty, const UStruct* InStructToSearch, FLevelSnapshotPropertyChain& OutPropertyChain, const bool bIncludeLeafPropertyInChain) { for (TFieldIterator<FProperty> It(InStructToSearch); It; ++It) { const FProperty* Property = *It; if (Property == InLeafProperty) { if (bIncludeLeafPropertyInChain) { OutPropertyChain.AppendInline(InLeafProperty); } return true; } if (const FStructProperty* StructProperty = CastField<FStructProperty>(Property)) { FLevelSnapshotPropertyChain LocalChain = OutPropertyChain; LocalChain.AppendInline(StructProperty); if (MakePropertyChainFromLeafProperty(InLeafProperty, StructProperty->Struct, LocalChain, bIncludeLeafPropertyInChain)) { OutPropertyChain = LocalChain; return true; } } } return false; } }
98 Объявляет — bool bSuccess = false;
100 Объявляет — FLevelSnapshotPropertyChain Result;
102 Если (UE::LevelSnapshots::IsPropertyInCollection(InLeafProperty))
104   Если (const FProperty* ParentProperty = UE::LevelSnapshots::GetParentProperty(InLeafProperty))
106     Записывает в bSuccess значение Local::MakePropertyChainFromLeafProperty(ParentProperty, InStructToSearch, Result, true)
107     Если (bIncludeLeafPropertyInChain)
109       Вызывает Result.AppendInline(InLeafProperty)
113 Иначе
115   Записывает в bSuccess значение Local::MakePropertyChainFromLeafProperty(InLeafProperty, InStructToSearch, Result, bIncludeLeafPropertyInChain)
118 Возвращает bSuccess ? Result : TOptional<FLevelSnapshotPropertyChain>()
```

<a id="sym-883587"></a>

## FLevelSnapshotPropertyChain::FindPathToProperty::Local::MakePropertyChainFromLeafProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelection.cpp, строка 63 · function

```
bool FLevelSnapshotPropertyChain::FindPathToProperty::Local::MakePropertyChainFromLeafProperty(const FProperty * InLeafProperty,const UStruct * InStructToSearch,FLevelSnapshotPropertyChain & OutPropertyChain,const bool bIncludeLeafPropertyInChain)
```

AST · строки 63–95

```
66 Цикл — for (TFieldIterator<FProperty> It(InStructToSearch); It; ++It)
68   Объявляет — const FProperty* Property = *It;
70   Если (Property == InLeafProperty)
72     Если (bIncludeLeafPropertyInChain)
74       Вызывает OutPropertyChain.AppendInline(InLeafProperty)
77     Возвращает true
80   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
82     Объявляет — FLevelSnapshotPropertyChain LocalChain = OutPropertyChain;
83     Вызывает LocalChain.AppendInline(StructProperty)
85     Если (MakePropertyChainFromLeafProperty(InLeafProperty, StructProperty->Struct, LocalChain, bIncludeLeafPropertyInChain))
87       Записывает в OutPropertyChain значение LocalChain
89       Возвращает true
94 Возвращает false
```

<a id="sym-883588"></a>

## FLevelSnapshotPropertyChain::ToString

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelection.cpp, строка 121 · function

```
FString FLevelSnapshotPropertyChain::ToString() const
```

AST · строки 121–134

```
123 Объявляет — FString Result;
124 Цикл — for (int32 i = 0; i < GetNumProperties(); ++i)
126   Объявляет — const FProperty* CurrentProperty = GetPropertyFromRoot(i);
127   Вызывает Result.Append(CurrentProperty->GetName())
128   Если (i != GetNumProperties() - 1)
130     Вызывает Result.Append(TEXT("."))
133 Возвращает Result
```

<a id="sym-883589"></a>

## FLevelSnapshotPropertyChain::EqualsSerializedProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelection.cpp, строка 136 · function

```
bool FLevelSnapshotPropertyChain::EqualsSerializedProperty(const FArchiveSerializedPropertyChain * ContainerChain,const FProperty * LeafProperty) const
```

AST · строки 136–163

```
138 Вызывает check(GetNumProperties() > 0)
140 Объявляет — const bool bHaveSameLeaf = LeafProperty == GetPropertyFromStack(0);
141 Если (!ContainerChain)
143   Возвращает bHaveSameLeaf
146 Объявляет — const bool bHaveSameChainLength = GetNumProperties() == ContainerChain->GetNumProperties() + 1;
147 Если (!bHaveSameLeaf || !bHaveSameChainLength)
150   Возвращает false
154 Цикл — for (int32 i = 0; i < ContainerChain->GetNumProperties(); ++i)
156   Если (ContainerChain->GetPropertyFromRoot(i) != GetPropertyFromRoot(i))
158     Возвращает false
162 Возвращает true
```

<a id="sym-883590"></a>

## FLevelSnapshotPropertyChain::IsEmpty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelection.cpp, строка 165 · function

```
bool FLevelSnapshotPropertyChain::IsEmpty() const
```

AST · строки 165–168

```
167 Возвращает GetNumProperties() == 0
```

<a id="sym-883591"></a>

## FLevelSnapshotPropertyChain::operator ==

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelection.cpp, строка 170 · function

```
bool FLevelSnapshotPropertyChain::operator ==(const FLevelSnapshotPropertyChain & InPropertyChain) const
```

AST · строки 170–191

```
172 Объявляет — const int32 NumberOfProperties = GetNumProperties();
174 Если (NumberOfProperties != InPropertyChain.GetNumProperties())
176   Возвращает false
179 Цикл — for (int32 PropertyItr = 0; PropertyItr < NumberOfProperties; PropertyItr++)
181   Объявляет — FProperty* PropertyA = GetPropertyFromStack(PropertyItr);
182   Объявляет — FProperty* PropertyB = InPropertyChain.GetPropertyFromStack(PropertyItr);
184   Если (PropertyA != PropertyB)
186     Возвращает false
190 Возвращает true
```

<a id="sym-883592"></a>

## FPropertySelection::FPropertySelection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelection.cpp, строка 193 · function

```
FPropertySelection::FPropertySelection(const FProperty * SingleProperty)
```

Передаёт управление AddProperty с аргументами { SingleProperty }. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает AddProperty({ SingleProperty })
```

<a id="sym-883593"></a>

## FPropertySelection::FPropertySelection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelection.cpp, строка 198 · function

```
FPropertySelection::FPropertySelection(const TSet<const FProperty * > & Properties)
```

AST · строки 198–204

```
200 Перебор — for (const FProperty* Property : Properties)
202   Вызывает AddProperty({ Property })
```

<a id="sym-883594"></a>

## FPropertySelection::ShouldSerializeProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelection.cpp, строка 206 · function

```
bool FPropertySelection::ShouldSerializeProperty(const FArchiveSerializedPropertyChain * ContainerChain,const FProperty * LeafProperty) const
```

AST · строки 206–250

```
208 Если (IsPropertySelected(ContainerChain, LeafProperty))
210   Возвращает true
214 Объявляет — const bool bIsRootProperty = !ContainerChain || ContainerChain->GetNumProperties() == 0;
215 Если (bIsRootProperty)
217   Возвращает false
220 Цикл — for (int32 i = 0; i < ContainerChain->GetNumProperties(); ++i)
222   Объявляет — const FProperty* ParentProperty = ContainerChain->GetPropertyFromStack(i);
232   Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(ParentProperty);
233   Если (StructProperty && StructProperty->Struct->UseNativeSerialization())
235     Объявляет — const FArchiveSerializedPropertyChain ChainMinusOne = TakeFirstElements(ContainerChain, i - 1);
237     Возвращает !IsPropertySelected(&ChainMinusOne, StructProperty)
241   Если (UE::LevelSnapshots::IsPropertyCollection(ParentProperty))
245     Возвращает true
249 Возвращает false
```

<a id="sym-883595"></a>

## FPropertySelection::IsPropertySelected

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelection.cpp, строка 252 · function

```
bool FPropertySelection::IsPropertySelected(const FArchiveSerializedPropertyChain * ContainerChain,const FProperty * LeafProperty) const
```

AST · строки 252–255

```
254 Возвращает FindPropertyChain(ContainerChain, LeafProperty) != INDEX_NONE
```

<a id="sym-883596"></a>

## FPropertySelection::IsEmpty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelection.cpp, строка 257 · function

```
bool FPropertySelection::IsEmpty() const
```

AST · строки 257–260

```
259 Возвращает SelectedProperties.Num() == 0 && !HasCustomSerializedSubobjects()
```

<a id="sym-883597"></a>

## FPropertySelection::AddProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelection.cpp, строка 262 · function

```
void FPropertySelection::AddProperty(const FLevelSnapshotPropertyChain & SelectedProperty)
```

AST · строки 262–270

```
264 Если (ensure(SelectedProperty.GetNumProperties() != 0))
266   Вызывает SelectedLeafProperties.Add(SelectedProperty.GetPropertyFromStack(0))
268   Вызывает SelectedProperties.Add(SelectedProperty)
```

<a id="sym-883598"></a>

## FPropertySelection::RemoveProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelection.cpp, строка 271 · function

```
void FPropertySelection::RemoveProperty(const FArchiveSerializedPropertyChain * ContainerChain,const FProperty * LeafProperty)
```

AST · строки 271–281

```
274 Вызывает SelectedLeafProperties.Remove(const_cast<FProperty*>(LeafProperty))
276 Объявляет — const int32 Index = FindPropertyChain(ContainerChain, LeafProperty);
277 Если (Index != INDEX_NONE)
279   Вызывает SelectedProperties.RemoveAtSwap(Index)
```

<a id="sym-883599"></a>

## FPropertySelection::RemoveProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelection.cpp, строка 283 · function

```
void FPropertySelection::RemoveProperty(FArchiveSerializedPropertyChain * ContainerChain)
```

AST · строки 283–290

```
285 Объявляет — FArchiveSerializedPropertyChain CopiedContainerChain = *ContainerChain;
286 Объявляет — FProperty* LeafProperty = CopiedContainerChain.GetPropertyFromStack(0);
287 Вызывает CopiedContainerChain.PopProperty(LeafProperty, LeafProperty->IsEditorOnlyProperty())
289 Вызывает RemoveProperty(&CopiedContainerChain, LeafProperty)
```

<a id="sym-883600"></a>

## FPropertySelection::GetSelectedLeafProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelection.cpp, строка 292 · function

```
const TArray<TFieldPath<FProperty>> & FPropertySelection::GetSelectedLeafProperties() const
```

Границы Ctags · строки 292–295

```
294 Возвращает SelectedLeafProperties
```

<a id="sym-883601"></a>

## FPropertySelection::GetSelectedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelection.cpp, строка 297 · function

```
const TArray<FLevelSnapshotPropertyChain> & FPropertySelection::GetSelectedProperties() const
```

Границы Ctags · строки 297–300

```
299 Возвращает SelectedProperties
```

<a id="sym-883602"></a>

## FPropertySelection::FindPropertyChain

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelection.cpp, строка 302 · function

```
int32 FPropertySelection::FindPropertyChain(const FArchiveSerializedPropertyChain * ContainerChain,const FProperty * LeafProperty) const
```

AST · строки 302–319

```
304 Если (!ensure(LeafProperty))
306   Возвращает false
309 Цикл — for (int32 i = 0; i < SelectedProperties.Num(); ++i)
311   Объявляет — const FLevelSnapshotPropertyChain& SelectedChain = SelectedProperties[i];
312   Если (SelectedChain.EqualsSerializedProperty(ContainerChain, LeafProperty))
314     Возвращает i
318 Возвращает INDEX_NONE
```

<a id="sym-883603"></a>

## FPropertySelectionMap::AddDeletedActorToRespawn

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelectionMap.cpp, строка 12 · function

```
void FPropertySelectionMap::AddDeletedActorToRespawn(const FSoftObjectPath & Original)
```

Передаёт управление DeletedActorsToRespawn.Add с аргументами Original. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает DeletedActorsToRespawn.Add(Original)
```

<a id="sym-883604"></a>

## FPropertySelectionMap::RemoveDeletedActorToRespawn

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelectionMap.cpp, строка 17 · function

```
void FPropertySelectionMap::RemoveDeletedActorToRespawn(const FSoftObjectPath & Original)
```

Передаёт управление DeletedActorsToRespawn.Remove с аргументами Original. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает DeletedActorsToRespawn.Remove(Original)
```

<a id="sym-883605"></a>

## FPropertySelectionMap::AddNewActorToDespawn

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelectionMap.cpp, строка 22 · function

```
void FPropertySelectionMap::AddNewActorToDespawn(AActor * WorldActor)
```

Передаёт управление NewActorsToDespawn.Add с аргументами WorldActor. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает NewActorsToDespawn.Add(WorldActor)
```

<a id="sym-883606"></a>

## FPropertySelectionMap::RemoveNewActorToDespawn

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelectionMap.cpp, строка 27 · function

```
void FPropertySelectionMap::RemoveNewActorToDespawn(AActor * WorldActor)
```

Передаёт управление NewActorsToDespawn.Remove с аргументами WorldActor. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает NewActorsToDespawn.Remove(WorldActor)
```

<a id="sym-883607"></a>

## FPropertySelectionMap::AddObjectProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelectionMap.cpp, строка 32 · function

```
bool FPropertySelectionMap::AddObjectProperties(UObject * WorldObject,const FPropertySelection & SelectedProperties)
```

AST · строки 32–43

```
34 Если (ensure(WorldObject) // Expliticly warn about empty sets for subobjects. See documentation of MarkSubobjectForRestoringReferencesButSkipProperties. && ensureMsgf(!SelectedProperties.IsEmpty(), TEXT("Maybe you meant to call MarkSubobjectForRestoringReferencesButSkipProperties?")) && ensureMsgf(!SubobjectsMarkedForReferencesRestorationOnly.Contains(WorldObject), TEXT("Object was already added via MarkSubobjectForRestoringReferencesButSkipProperties because it had no changed properties. Now we're told that is does have selected properties...")))
39   Записывает в EditorWorldObjectToSelectedProperties.FindOrAdd(WorldObject) значение SelectedProperties
40   Возвращает true
42 Возвращает false
```

<a id="sym-883608"></a>

## FPropertySelectionMap::MarkSubobjectForRestoringReferencesButSkipProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelectionMap.cpp, строка 45 · function

```
void FPropertySelectionMap::MarkSubobjectForRestoringReferencesButSkipProperties(UObject * WorldSubbject)
```

AST · строки 45–60

```
47 Если (ensure(WorldSubbject) && ensureMsgf(!EditorWorldObjectToSelectedProperties.Contains(WorldSubbject), TEXT("Object was already added via AddObjectProperties with changed properties. Now we're told that is has no changed properties...")))
50   Если (UActorComponent* Component = Cast<UActorComponent>(WorldSubbject))
52     Вызывает ensureAlwaysMsgf(Component->CreationMethod == EComponentCreationMethod::Native || Component->CreationMethod == EComponentCreationMethod::UserConstructionScript, TEXT("Native components are expected to wind-up here if they're not referenced by uproperties (see FComponentEditorUtils::CanEditComponentInstance). Instanced and SimpleUserConstructionScriptComponent should never show up here."))
54     Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Reference to component %ls will not be restored. Note: native component are only restored if they're referenced by an EditAnywhere property. See FComponentEditorUtils::CanEditComponentInstance.", *WorldSubbject->GetPathName())
55     Завершает вызов без значения
58   Вызывает SubobjectsMarkedForReferencesRestorationOnly.Add(WorldSubbject)
```

<a id="sym-883609"></a>

## FPropertySelectionMap::IsSubobjectMarkedForReferenceRestorationOnly

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelectionMap.cpp, строка 62 · function

```
bool FPropertySelectionMap::IsSubobjectMarkedForReferenceRestorationOnly(const FSoftObjectPath & WorldSubobjectPath) const
```

Возвращает результат SubobjectsMarkedForReferencesRestorationOnly.Contains с аргументами WorldSubobjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает SubobjectsMarkedForReferencesRestorationOnly.Contains(WorldSubobjectPath)
```

<a id="sym-883610"></a>

## FPropertySelectionMap::RemoveObjectPropertiesFromMap

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelectionMap.cpp, строка 67 · function

```
void FPropertySelectionMap::RemoveObjectPropertiesFromMap(UObject * WorldObject)
```

Передаёт управление EditorWorldObjectToSelectedProperties.Remove с аргументами WorldObject. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает EditorWorldObjectToSelectedProperties.Remove(WorldObject)
```

<a id="sym-883611"></a>

## FPropertySelectionMap::AddComponentSelection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelectionMap.cpp, строка 72 · function

```
void FPropertySelectionMap::AddComponentSelection(AActor * EditorWorldActor,const UE::LevelSnapshots::FAddedAndRemovedComponentInfo & ComponentSelection)
```

AST · строки 72–79

```
74 Объявляет — const bool bIsEmpty = ComponentSelection.SnapshotComponentsToAdd.Num() == 0 && ComponentSelection.EditorWorldComponentsToRemove.Num() == 0;
75 Если (ensure(EditorWorldActor && !bIsEmpty))
77   Вызывает EditorActorToComponentSelection.Add(EditorWorldActor, ComponentSelection)
```

<a id="sym-883612"></a>

## FPropertySelectionMap::RemoveComponentSelection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelectionMap.cpp, строка 81 · function

```
void FPropertySelectionMap::RemoveComponentSelection(AActor * EditorWorldActor)
```

Передаёт управление EditorActorToComponentSelection.Remove с аргументами EditorWorldActor. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает EditorActorToComponentSelection.Remove(EditorWorldActor)
```

<a id="sym-883613"></a>

## FPropertySelectionMap::AddCustomEditorSubobjectToRecreate

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelectionMap.cpp, строка 86 · function

```
void FPropertySelectionMap::AddCustomEditorSubobjectToRecreate(UObject * EditorWorldOwner,UObject * SnapshotSubobject)
```

AST · строки 86–89

```
88 Вызывает EditorWorldObjectToCustomSubobjectSelection.FindOrAdd(EditorWorldOwner).CustomSnapshotSubobjectsToRestore.Add(SnapshotSubobject)
```

<a id="sym-883614"></a>

## FPropertySelectionMap::RemoveCustomEditorSubobjectToRecreate

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelectionMap.cpp, строка 91 · function

```
void FPropertySelectionMap::RemoveCustomEditorSubobjectToRecreate(UObject * EditorWorldOwner,UObject * SnapshotSubobject)
```

AST · строки 91–104

```
93 Если (UE::LevelSnapshots::FCustomSubobjectRestorationInfo* RestorationInfo = EditorWorldObjectToCustomSubobjectSelection.Find(EditorWorldOwner))
95   Если (RestorationInfo->CustomSnapshotSubobjectsToRestore.Num() == 1)
97     Вызывает EditorWorldObjectToCustomSubobjectSelection.Remove(EditorWorldOwner)
99   Иначе
101     Вызывает RestorationInfo->CustomSnapshotSubobjectsToRestore.Remove(SnapshotSubobject)
```

<a id="sym-883615"></a>

## FPropertySelectionMap::GetObjectSelection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelectionMap.cpp, строка 106 · function

```
UE::LevelSnapshots::FRestorableObjectSelection FPropertySelectionMap::GetObjectSelection(const FSoftObjectPath & EditorWorldObject) const
```

Возвращает результат UE::LevelSnapshots::FRestorableObjectSelection с аргументами EditorWorldObject, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает UE::LevelSnapshots::FRestorableObjectSelection(EditorWorldObject, *this)
```

<a id="sym-883616"></a>

## FPropertySelectionMap::GetKeys

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelectionMap.cpp, строка 111 · function

```
TArray<FSoftObjectPath> FPropertySelectionMap::GetKeys() const
```

AST · строки 111–124

```
113 Объявляет — TArray<FSoftObjectPath> Result;
114 Вызывает EditorWorldObjectToSelectedProperties.GenerateKeyArray(Result)
116 Объявляет — TArray<FSoftObjectPath> ComponentPaths;
117 Вызывает EditorActorToComponentSelection.GenerateKeyArray(ComponentPaths)
118 Перебор — for (const FSoftObjectPath& Path : ComponentPaths)
120   Вызывает Result.Add(Path)
123 Возвращает Result
```

<a id="sym-883617"></a>

## FPropertySelectionMap::ForEachModifiedObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelectionMap.cpp, строка 126 · function

```
void FPropertySelectionMap::ForEachModifiedObject(TFunctionRef<void (const FSoftObjectPath &)> Callback) const
```

AST · строки 126–139

```
128 Вызывает Algo::ForEach(EditorWorldObjectToSelectedProperties, [Callback](const TPair<FSoftObjectPath, FPropertySelection>& Pair) { Callback(Pair.Key); })
132 Вызывает Algo::ForEach(EditorActorToComponentSelection, [this, Callback](const TPair<FSoftObjectPath, UE::LevelSnapshots::FAddedAndRemovedComponentInfo>& Pair) { if (!EditorWorldObjectToSelectedProperties.Contains(Pair.Key)) { Callback(Pair.Key); } })
```

<a id="sym-883618"></a>

## FPropertySelectionMap::ForEachModifiedObject::__anonb6aff5de0102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelectionMap.cpp, строка 129 · function

```
FPropertySelectionMap::ForEachModifiedObject::__anonb6aff5de0102(const TPair<FSoftObjectPath, FPropertySelection>& Pair)
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [Callback]
130 Вызывает Callback(Pair.Key)
```

<a id="sym-883619"></a>

## FPropertySelectionMap::ForEachModifiedObject::__anonb6aff5de0202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelectionMap.cpp, строка 133 · function

```
FPropertySelectionMap::ForEachModifiedObject::__anonb6aff5de0202(const TPair<FSoftObjectPath, UE::LevelSnapshots::FAddedAndRemovedComponentInfo>& Pair)
```

Лямбда AST · строки 133–138

```
132 Захват лямбды — [this, Callback]
134 Если (!EditorWorldObjectToSelectedProperties.Contains(Pair.Key))
136   Вызывает Callback(Pair.Key)
```

<a id="sym-883620"></a>

## FPropertySelectionMap::HasAnyModifiedActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelectionMap.cpp, строка 141 · function

```
bool FPropertySelectionMap::HasAnyModifiedActors() const
```

AST · строки 141–144

```
143 Возвращает EditorWorldObjectToSelectedProperties.Num() > 0 || EditorActorToComponentSelection.Num() > 0
```

<a id="sym-883621"></a>

## FPropertySelectionMap::HasChanges

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelectionMap.cpp, строка 146 · function

```
bool FPropertySelectionMap::HasChanges(AActor * EditorWorldActor) const
```

AST · строки 146–175

```
148 Объявляет — using namespace UE::LevelSnapshots;
150 Объявляет — const FRestorableObjectSelection Selection = GetObjectSelection(EditorWorldActor);
152 Объявляет — const FPropertySelection* PropertySelection = Selection.GetPropertySelection();
153 Объявляет — const bool bHasSelectedProperties = PropertySelection && !PropertySelection->IsEmpty();
155 Объявляет — const FAddedAndRemovedComponentInfo* ComponentSelection = Selection.GetComponentSelection();
156 Объявляет — const bool bHasAddedOrRemovedComps = ComponentSelection && (Selection.GetComponentSelection()->SnapshotComponentsToAdd.Num() != 0 || Selection.GetComponentSelection()->EditorWorldComponentsToRemove.Num() != 0);
159 Объявляет — const FCustomSubobjectRestorationInfo* CustomSubobjectInfo = Selection.GetCustomSubobjectSelection();
160 Объявляет — const bool bHasCustomSubobjects = CustomSubobjectInfo != nullptr;
161 Если (bHasSelectedProperties || bHasAddedOrRemovedComps || bHasCustomSubobjects)
163   Возвращает true
166 Перебор — for (UActorComponent* Component : TInlineComponentArray<UActorComponent*>(EditorWorldActor))
168   Если (HasChanges(Component))
170     Возвращает true
174 Возвращает false
```

<a id="sym-883622"></a>

## FPropertySelectionMap::HasChanges

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelectionMap.cpp, строка 177 · function

```
bool FPropertySelectionMap::HasChanges(UActorComponent * EditorWorldComponent) const
```

AST · строки 177–185

```
179 Объявляет — using namespace UE::LevelSnapshots;
181 Объявляет — const FRestorableObjectSelection Selection = GetObjectSelection(EditorWorldComponent);
182 Объявляет — const FPropertySelection* PropertySelection = Selection.GetPropertySelection();
183 Объявляет — const FCustomSubobjectRestorationInfo* CustomSubobjectInfo = Selection.GetCustomSubobjectSelection();
184 Возвращает (PropertySelection && !PropertySelection->IsEmpty()) || CustomSubobjectInfo
```

<a id="sym-883623"></a>

## FPropertySelectionMap::HasChanges

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelectionMap.cpp, строка 187 · function

```
bool FPropertySelectionMap::HasChanges(UObject * EditorWorldObject) const
```

AST · строки 187–199

```
189 Объявляет — using namespace UE::LevelSnapshots;
190 Если (AActor* Actor = Cast<AActor>(EditorWorldObject))
192   Возвращает HasChanges(Actor)
195 Объявляет — const FRestorableObjectSelection Selection = GetObjectSelection(EditorWorldObject);
196 Объявляет — const FPropertySelection* PropertySelection = Selection.GetPropertySelection();
197 Объявляет — const FCustomSubobjectRestorationInfo* CustomSubobjectInfo = Selection.GetCustomSubobjectSelection();
198 Возвращает (PropertySelection && !PropertySelection->IsEmpty()) || CustomSubobjectInfo
```

<a id="sym-883624"></a>

## FPropertySelectionMap::Empty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelectionMap.cpp, строка 201 · function

```
void FPropertySelectionMap::Empty(bool bCanShrink)
```

AST · строки 201–207

```
203 Вызывает EditorWorldObjectToSelectedProperties.Empty(bCanShrink ? EditorWorldObjectToSelectedProperties.Num() : 0)
204 Вызывает EditorActorToComponentSelection.Empty(bCanShrink ? EditorActorToComponentSelection.Num() : 0)
205 Вызывает DeletedActorsToRespawn.Empty(bCanShrink ? DeletedActorsToRespawn.Num() : 0)
206 Вызывает NewActorsToDespawn.Empty(bCanShrink ? NewActorsToDespawn.Num() : 0)
```

<a id="sym-883625"></a>

## FPropertySelectionMap::GetDirectSubobjectsWithProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/PropertySelectionMap.cpp, строка 209 · function

```
TArray<UObject * > FPropertySelectionMap::GetDirectSubobjectsWithProperties(UObject * Root) const
```

AST · строки 209–226

```
211 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(GetDirectSubobjectsWithProperties)
213 Объявляет — TArray<UObject*> Subobjects;
214 Вызывает GetObjectsWithOuter(Root, Subobjects, EGetObjectsFlags::IncludeNestedObjects)
216 Цикл — for (int32 i = Subobjects.Num() - 1; i > 0; --i)
218   Объявляет — const bool bHasSelectedProperties = GetObjectSelection(Subobjects[i]).GetPropertySelection() != nullptr;
219   Если (!bHasSelectedProperties)
221     Вызывает Subobjects.RemoveAt(i)
225 Возвращает Subobjects
```

<a id="sym-883626"></a>

## UE::LevelSnapshots::FRestorableObjectSelection::GetPropertySelection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/RestorableObjectSelection.cpp, строка 9 · function

```
const FPropertySelection * UE::LevelSnapshots::FRestorableObjectSelection::GetPropertySelection() const
```

Возвращает результат Owner.EditorWorldObjectToSelectedProperties.Find с аргументами ObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 9–12

```
11 Возвращает Owner.EditorWorldObjectToSelectedProperties.Find(ObjectPath)
```

<a id="sym-883627"></a>

## UE::LevelSnapshots::FRestorableObjectSelection::GetComponentSelection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/RestorableObjectSelection.cpp, строка 14 · function

```
const UE::LevelSnapshots::FAddedAndRemovedComponentInfo * UE::LevelSnapshots::FRestorableObjectSelection::GetComponentSelection() const
```

Возвращает результат Owner.EditorActorToComponentSelection.Find с аргументами ObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14–17

```
16 Возвращает Owner.EditorActorToComponentSelection.Find(ObjectPath)
```

<a id="sym-883628"></a>

## UE::LevelSnapshots::FRestorableObjectSelection::GetCustomSubobjectSelection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/RestorableObjectSelection.cpp, строка 19 · function

```
const UE::LevelSnapshots::FCustomSubobjectRestorationInfo * UE::LevelSnapshots::FRestorableObjectSelection::GetCustomSubobjectSelection() const
```

Возвращает результат Owner.EditorWorldObjectToCustomSubobjectSelection.Find с аргументами ObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 19–22

```
21 Возвращает Owner.EditorWorldObjectToCustomSubobjectSelection.Find(ObjectPath)
```

<a id="sym-883629"></a>

## UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::DiffAndFilterSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/SnapshotSelectionBuilder.cpp, строка 19 · function

```
FPropertySelectionMap UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::DiffAndFilterSnapshot(UWorld * InWorld,ULevelSnapshot * InSnapshot,const ULevelSnapshotFilter * Filter)
```

AST · строки 19–23

```
21 Объявляет — FSnapshotSelectionBuilder Helper(InWorld, InSnapshot, Filter);
22 Возвращает Helper.DiffAndFilterSnapshot()
```

<a id="sym-883630"></a>

## UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::FSnapshotSelectionBuilder

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/SnapshotSelectionBuilder.cpp, строка 25 · function

```
UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::FSnapshotSelectionBuilder(UWorld * InWorld,ULevelSnapshot * InSnapshot,const ULevelSnapshotFilter * Filter)
```

AST · строки 25–29

```
26 Инициализирует — : World(InWorld) , Snapshot(InSnapshot) , Filter(Filter ? Filter : GetMutableDefault<UConstantFilter>())
29 Пустое тело функции.
```

<a id="sym-883631"></a>

## UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::DiffAndFilterSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/SnapshotSelectionBuilder.cpp, строка 31 · function

```
FPropertySelectionMap UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::DiffAndFilterSnapshot() const
```

AST · строки 31–54

```
33 Объявляет — TArray<AActor*> ModifiedActors;
34 Объявляет — TArray<FSoftObjectPath> RemovedActors;
35 Объявляет — TArray<AActor*> AddedActors;
36 Вызывает Snapshot->DiffWorld( World, ULevelSnapshot::FActorConsumer::CreateLambda([this, &ModifiedActors](AActor* MatchedActor) { if (Snapshot->HasChangedSinceSnapshotWasTaken(MatchedActor)) { ModifiedActors.Add(MatchedActor); } }), ULevelSnapshot::FActorPathConsumer::CreateLambda([&RemovedActors](const FSoftObjectPath& RemovedActor){ RemovedActors.Add(RemovedActor); }), ULevelSnapshot::FActorConsumer::CreateLambda([&AddedActors](AActor* AddedActor){ AddedActors.Add(AddedActor); }) )
49 Объявляет — FPropertySelectionMap Result;
50 Вызывает FilterModified(ModifiedActors, Result)
51 Вызывает FilterRemoved(RemovedActors, Result)
52 Вызывает FilterAdded(AddedActors, Result)
53 Возвращает Result
```

<a id="sym-883632"></a>

## UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::DiffAndFilterSnapshot::__anonfb5e1dd20102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/SnapshotSelectionBuilder.cpp, строка 39 · function

```
UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::DiffAndFilterSnapshot::__anonfb5e1dd20102(AActor* MatchedActor)
```

Лямбда AST · строки 39–44

```
38 Захват лямбды — [this, &ModifiedActors]
40 Если (Snapshot->HasChangedSinceSnapshotWasTaken(MatchedActor))
42   Вызывает ModifiedActors.Add(MatchedActor)
```

<a id="sym-883633"></a>

## UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::DiffAndFilterSnapshot::__anonfb5e1dd20202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/SnapshotSelectionBuilder.cpp, строка 45 · function

```
UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::DiffAndFilterSnapshot::__anonfb5e1dd20202(const FSoftObjectPath& RemovedActor)
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — [&RemovedActors]
45 Вызывает RemovedActors.Add(RemovedActor)
```

<a id="sym-883634"></a>

## UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::DiffAndFilterSnapshot::__anonfb5e1dd20302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/SnapshotSelectionBuilder.cpp, строка 46 · function

```
UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::DiffAndFilterSnapshot::__anonfb5e1dd20302(AActor* AddedActor)
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — [&AddedActors]
46 Вызывает AddedActors.Add(AddedActor)
```

<a id="sym-883635"></a>

## UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::FilterModified

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/SnapshotSelectionBuilder.cpp, строка 56 · function

```
void UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::FilterModified(const TArray<AActor * > & ModifiedActors,FPropertySelectionMap & Result) const
```

AST · строки 56–83

```
58 Цикл — for (auto ModifiedIt = ModifiedActors.CreateConstIterator(); ModifiedIt; ++ModifiedIt)
60   Объявляет — AActor* WorldActor = *ModifiedIt;
61   Если (Snapshot->HasChangedSinceSnapshotWasTaken(WorldActor))
63     Объявляет — const FSoftObjectPath ActorPath = WorldActor;
64     Объявляет — const TOptional<TNonNullPtr<AActor>> DeserializedSnapshotActor = Snapshot->GetDeserializedActor(ActorPath);
65     Если (!ensureAlwaysMsgf(GetRawPointerOrNull(DeserializedSnapshotActor), TEXT("Failed to get TMap value for key %s. Is the snapshot corrupted?"), *ActorPath.ToString()))
67       Переходит к следующей итерации — continue;
70     Объявляет — const EFilterResult::Type ActorInclusionResult = Filter->IsActorValid(FIsActorValidParams(DeserializedSnapshotActor->Get(), WorldActor));
71     Если (EFilterResult::CanInclude(ActorInclusionResult))
73       Вызывает ULevelSnapshotsFilteringLibrary::ApplyFilterToFindSelectedProperties( Snapshot, Result, WorldActor, DeserializedSnapshotActor->Get(), Filter )
```

<a id="sym-883636"></a>

## UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::FilterRemoved

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/SnapshotSelectionBuilder.cpp, строка 85 · function

```
void UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::FilterRemoved(const TArray<FSoftObjectPath> & RemovedActors,FPropertySelectionMap & Result) const
```

AST · строки 85–114

```
87 Цикл — for (auto RemovedActorsIt = RemovedActors.CreateConstIterator(); RemovedActorsIt; ++RemovedActorsIt)
89   Объявляет — const EFilterResult::Type FilterResult = Filter->IsDeletedActorValid( FIsDeletedActorValidParams( // SavedActorPath *RemovedActorsIt, // HelperForDeserialization [this](const FSoftObjectPath& ObjectPath) { return GetRawPointerOrNull(Snapshot->GetDeserializedActor(ObjectPath)); }, // ClassGetter [this](const FSoftObjectPath& ObjectPath) { return GetRawPointerOrNull(Snapshot->GetActorClass(ObjectPath)); } ) );
109   Если (EFilterResult::CanInclude(FilterResult))
111     Вызывает Result.AddDeletedActorToRespawn(*RemovedActorsIt)
```

<a id="sym-883637"></a>

## UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::FilterRemoved::__anonfb5e1dd20402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/SnapshotSelectionBuilder.cpp, строка 97 · function

```
UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::FilterRemoved::__anonfb5e1dd20402(const FSoftObjectPath& ObjectPath)
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — [this]
98 Возвращает GetRawPointerOrNull(Snapshot->GetDeserializedActor(ObjectPath))
```

<a id="sym-883638"></a>

## UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::FilterRemoved::__anonfb5e1dd20502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/SnapshotSelectionBuilder.cpp, строка 103 · function

```
UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::FilterRemoved::__anonfb5e1dd20502(const FSoftObjectPath& ObjectPath)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [this]
104 Возвращает GetRawPointerOrNull(Snapshot->GetActorClass(ObjectPath))
```

<a id="sym-883639"></a>

## UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::FilterAdded

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/SnapshotSelectionBuilder.cpp, строка 116 · function

```
void UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::FilterAdded(const TArray<AActor * > & AddedActors,FPropertySelectionMap & Result) const
```

AST · строки 116–126

```
118 Цикл — for (auto AddedActorsIt = AddedActors.CreateConstIterator(); AddedActorsIt; ++AddedActorsIt)
120   Объявляет — const EFilterResult::Type FilterResult = Filter->IsAddedActorValid(FIsAddedActorValidParams(*AddedActorsIt));
121   Если (EFilterResult::CanInclude(FilterResult))
123     Вызывает Result.AddNewActorToDespawn(*AddedActorsIt)
```

<a id="sym-883640"></a>

## UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::DiffAndFilterSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/SnapshotSelectionBuilder.h, строка 20 · prototype

```
FPropertySelectionMap UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::DiffAndFilterSnapshot(UWorld * InWorld,ULevelSnapshot * InSnapshot,const ULevelSnapshotFilter * Filter)
```

[Разбор связанной реализации](symbols-0884.md#sym-883629)

<a id="sym-883641"></a>

## UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::FSnapshotSelectionBuilder

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/SnapshotSelectionBuilder.h, строка 28 · prototype

```
UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::FSnapshotSelectionBuilder(UWorld * InWorld,ULevelSnapshot * InSnapshot,const ULevelSnapshotFilter * Filter)
```

[Разбор связанной реализации](symbols-0884.md#sym-883630)

<a id="sym-883642"></a>

## UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::DiffAndFilterSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/SnapshotSelectionBuilder.h, строка 30 · prototype

```
FPropertySelectionMap UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::DiffAndFilterSnapshot() const
```

[Разбор связанной реализации](symbols-0884.md#sym-883631)

<a id="sym-883643"></a>

## UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::FilterModified

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/SnapshotSelectionBuilder.h, строка 32 · prototype

```
void UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::FilterModified(const TArray<AActor * > & ModifiedActors,FPropertySelectionMap & Result) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883635)

<a id="sym-883644"></a>

## UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::FilterRemoved

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/SnapshotSelectionBuilder.h, строка 33 · prototype

```
void UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::FilterRemoved(const TArray<FSoftObjectPath> & RemovedActors,FPropertySelectionMap & Result) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883636)

<a id="sym-883645"></a>

## UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::FilterAdded

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Filtering/SnapshotSelectionBuilder.h, строка 34 · prototype

```
void UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::FilterAdded(const TArray<AActor * > & AddedActors,FPropertySelectionMap & Result) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883639)

<a id="sym-883646"></a>

## UE::LevelSnapshots::Private::FSubsystemRestorationListenerAdapter::FSubsystemRestorationListenerAdapter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsEngineSubsystem.cpp, строка 15 · function

```
UE::LevelSnapshots::Private::FSubsystemRestorationListenerAdapter::FSubsystemRestorationListenerAdapter(ULevelSnapshotsEngineSubsystem & OwningSubsystem)
```

AST · строки 15–17

```
16 Инициализирует — : OwningSubsystem(OwningSubsystem)
17 Пустое тело функции.
```

<a id="sym-883647"></a>

## UE::LevelSnapshots::Private::FSubsystemRestorationListenerAdapter::PreApplySnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsEngineSubsystem.cpp, строка 19 · function

```
void UE::LevelSnapshots::Private::FSubsystemRestorationListenerAdapter::PreApplySnapshot(const FPreApplySnapshotParams & Params)
```

Передаёт управление OwningSubsystem.OnPreApplySnapshot.Broadcast с аргументами { &Params.LevelSnapshot }. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает OwningSubsystem.OnPreApplySnapshot.Broadcast({ &Params.LevelSnapshot })
```

<a id="sym-883648"></a>

## UE::LevelSnapshots::Private::FSubsystemRestorationListenerAdapter::PostApplySnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsEngineSubsystem.cpp, строка 24 · function

```
void UE::LevelSnapshots::Private::FSubsystemRestorationListenerAdapter::PostApplySnapshot(const FPostApplySnapshotParams & Params)
```

Передаёт управление OwningSubsystem.OnPostApplySnapshot.Broadcast с аргументами { &Params.LevelSnapshot }. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает OwningSubsystem.OnPostApplySnapshot.Broadcast({ &Params.LevelSnapshot })
```

<a id="sym-883649"></a>

## ULevelSnapshotsEngineSubsystem::Initialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsEngineSubsystem.cpp, строка 31 · function

```
void ULevelSnapshotsEngineSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 31–42

```
33 Вызывает Super::Initialize(Collection)
35 Объявляет — using namespace UE::LevelSnapshots;
36 Объявляет — ILevelSnapshotsModule& Module = ILevelSnapshotsModule::Get();
37 Вызывает Module.OnPreTakeSnapshot().AddUObject(this, &ULevelSnapshotsEngineSubsystem::HandleOnPreTakeSnapshot)
38 Вызывает Module.OnPostTakeSnapshot().AddUObject(this, &ULevelSnapshotsEngineSubsystem::HandleOnPostTakeSnapshot)
40 Записывает в RestorationListener значение MakeShared<Private::FSubsystemRestorationListenerAdapter>(*this)
41 Вызывает Module.RegisterRestorationListener(RestorationListener.ToSharedRef())
```

<a id="sym-883650"></a>

## ULevelSnapshotsEngineSubsystem::Deinitialize

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsEngineSubsystem.cpp, строка 44 · function

```
void ULevelSnapshotsEngineSubsystem::Deinitialize()
```

AST · строки 44–58

```
46 Вызывает Super::Deinitialize()
48 Объявляет — using namespace UE::LevelSnapshots;
49 Если (ILevelSnapshotsModule::IsAvailable())
51   Объявляет — ILevelSnapshotsModule& Module = ILevelSnapshotsModule::Get();
52   Вызывает Module.OnPreTakeSnapshot().RemoveAll(this)
53   Вызывает Module.OnPostTakeSnapshot().RemoveAll(this)
54   Вызывает Module.UnregisterRestorationListener(RestorationListener.ToSharedRef())
57 Вызывает RestorationListener.Reset()
```

<a id="sym-883651"></a>

## ULevelSnapshotsEngineSubsystem::HandleOnPreTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsEngineSubsystem.cpp, строка 60 · function

```
void ULevelSnapshotsEngineSubsystem::HandleOnPreTakeSnapshot(const UE::LevelSnapshots::FPreTakeSnapshotEventData & EventData)
```

Передаёт управление OnPreTakeSnapshot.Broadcast с аргументами { EventData.Snapshot }. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает OnPreTakeSnapshot.Broadcast({ EventData.Snapshot })
```

<a id="sym-883652"></a>

## ULevelSnapshotsEngineSubsystem::HandleOnPostTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsEngineSubsystem.cpp, строка 65 · function

```
void ULevelSnapshotsEngineSubsystem::HandleOnPostTakeSnapshot(const UE::LevelSnapshots::FPostTakeSnapshotEventData & EventData)
```

Передаёт управление OnPostTakeSnapshot.Broadcast с аргументами { EventData.Snapshot }. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает OnPostTakeSnapshot.Broadcast({ EventData.Snapshot })
```

<a id="sym-883653"></a>

## ULevelSnapshotsFilteringLibrary::DiffAndFilterSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsFilteringLibrary.cpp, строка 14 · function

```
FPropertySelectionMap ULevelSnapshotsFilteringLibrary::DiffAndFilterSnapshot(UWorld * InWorld,ULevelSnapshot * InSnapshot,const ULevelSnapshotFilter * Filter)
```

Возвращает результат UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::DiffAndFilterSnapshot с аргументами InWorld, InSnapshot, Filter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает UE::LevelSnapshots::Private::FSnapshotSelectionBuilder::DiffAndFilterSnapshot(InWorld, InSnapshot, Filter)
```

<a id="sym-883654"></a>

## ULevelSnapshotsFilteringLibrary::ApplyFilterToFindSelectedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsFilteringLibrary.cpp, строка 19 · function

```
void ULevelSnapshotsFilteringLibrary::ApplyFilterToFindSelectedProperties(ULevelSnapshot * Snapshot,FPropertySelectionMap & MapToAddTo,AActor * WorldActor,AActor * DeserializedSnapshotActor,const ULevelSnapshotFilter * Filter)
```

AST · строки 19–28

```
21 Если (Filter == nullptr)
23   Записывает в Filter значение GetMutableDefault<UConstantFilter>()
26 Вызывает UE::LevelSnapshots::Private::FApplySnapshotFilter::Make(Snapshot, DeserializedSnapshotActor, WorldActor, Filter) .ApplyFilterToFindSelectedProperties(MapToAddTo)
```

<a id="sym-883655"></a>

## ULevelSnapshotsFunctionLibrary::TakeLevelSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsFunctionLibrary.cpp, строка 14 · function

```
ULevelSnapshot * ULevelSnapshotsFunctionLibrary::TakeLevelSnapshot(const UObject * WorldContextObject,const FName NewSnapshotName,const FString Description)
```

Возвращает результат TakeLevelSnapshot_Internal с аргументами WorldContextObject, NewSnapshotName, nullptr, Description. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает TakeLevelSnapshot_Internal(WorldContextObject, NewSnapshotName, nullptr, Description)
```

<a id="sym-883656"></a>

## ULevelSnapshotsFunctionLibrary::TakeLevelSnapshot_Internal

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsFunctionLibrary.cpp, строка 19 · function

```
ULevelSnapshot * ULevelSnapshotsFunctionLibrary::TakeLevelSnapshot_Internal(const UObject * WorldContextObject,const FName NewSnapshotName,UPackage * InPackage,const FString Description)
```

AST · строки 19–37

```
21 Объявляет — UWorld* TargetWorld = nullptr;
22 Если (WorldContextObject)
24   Записывает в TargetWorld значение WorldContextObject->GetWorld()
27 Если (!ensure(TargetWorld))
29   Возвращает nullptr
32 Объявляет — ULevelSnapshot* NewSnapshot = NewObject<ULevelSnapshot>(InPackage ? InPackage : GetTransientPackage(), NewSnapshotName, RF_NoFlags);
33 Вызывает NewSnapshot->SetSnapshotName(NewSnapshotName)
34 Вызывает NewSnapshot->SetSnapshotDescription(Description)
35 Вызывает NewSnapshot->SnapshotWorld(TargetWorld)
36 Возвращает NewSnapshot
```

<a id="sym-883657"></a>

## ULevelSnapshotsFunctionLibrary::ApplySnapshotToWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsFunctionLibrary.cpp, строка 39 · function

```
void ULevelSnapshotsFunctionLibrary::ApplySnapshotToWorld(const UObject * WorldContextObject,ULevelSnapshot * Snapshot,ULevelSnapshotFilter * OptionalFilter)
```

AST · строки 39–47

```
41 Объявляет — UWorld* TargetWorld = WorldContextObject ? WorldContextObject->GetWorld() : nullptr;
42 Если (ensure(TargetWorld && Snapshot))
44   Объявляет — const FPropertySelectionMap SelectionMap = ULevelSnapshotsFilteringLibrary::DiffAndFilterSnapshot(TargetWorld, Snapshot, OptionalFilter);
45   Вызывает Snapshot->ApplySnapshotToWorld(TargetWorld, SelectionMap)
```

<a id="sym-883658"></a>

## ULevelSnapshotsFunctionLibrary::ApplyFilterToFindSelectedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsFunctionLibrary.cpp, строка 49 · function

```
void ULevelSnapshotsFunctionLibrary::ApplyFilterToFindSelectedProperties(ULevelSnapshot * Snapshot,FPropertySelectionMap & MapToAddTo,AActor * WorldActor,AActor * DeserializedSnapshotActor,const ULevelSnapshotFilter * Filter,bool bAllowUnchangedProperties,bool bAllowNonEditableProperties)
```

Передаёт управление ULevelSnapshotsFilteringLibrary::ApplyFilterToFindSelectedProperties с аргументами Snapshot, MapToAddTo, WorldActor, DeserializedSnapshotActor, Filter. Сам вызов записан как отдельная инструкция.

AST · строки 49–59

```
58 Вызывает ULevelSnapshotsFilteringLibrary::ApplyFilterToFindSelectedProperties(Snapshot, MapToAddTo, WorldActor, DeserializedSnapshotActor, Filter)
```

<a id="sym-883659"></a>

## ULevelSnapshotsFunctionLibrary::ForEachMatchingCustomSubobjectPair

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsFunctionLibrary.cpp, строка 61 · function

```
void ULevelSnapshotsFunctionLibrary::ForEachMatchingCustomSubobjectPair(ULevelSnapshot * Snapshot,UObject * SnapshotRootObject,UObject * WorldRootObject,TFunctionRef<void (UObject * SnapshotSubobject,UObject * EditorWorldSubobject)> HandleCustomSubobjectPair,TFunctionRef<void (UObject * UnmatchedSnapshotSubobject)> HandleUnmatchedSnapshotSubobject)
```

AST · строки 61–69

```
68 Вызывает UE::LevelSnapshots::Private::ForEachMatchingCustomSubobjectPair(Snapshot->GetSerializedData(), SnapshotRootObject, WorldRootObject, HandleCustomSubobjectPair, HandleUnmatchedSnapshotSubobject)
```

<a id="sym-883660"></a>

## UE::LevelSnapshots::Private::CanRestoreActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 24 · function

```
bool UE::LevelSnapshots::Private::CanRestoreActor(const TArray<TSharedRef<IActorSnapshotFilter>> & GlobalFilters,FText * ExclusionReason,TPredicate Predicate)
```

AST · строки 24–44

```
26 Перебор — for (const TSharedRef<IActorSnapshotFilter>& Filter : GlobalFilters)
28   Объявляет — const IActorSnapshotFilter::FFilterResultData Result = Predicate(Filter.Get());
29   Выбор ветви — switch (Result.InclusionResult)
31     Ветка IActorSnapshotFilter::EFilterResult::Allow
31       Возвращает true
32     Ветка IActorSnapshotFilter::EFilterResult::DoNotCare
32       Переходит к следующей итерации — continue;
33     Ветка IActorSnapshotFilter::EFilterResult::Disallow
34       Если (ExclusionReason && !Result.ExclusionReason.IsEmpty())
36         Записывает в *ExclusionReason значение Result.ExclusionReason
38       Возвращает false
39     Ветка default
40       Вызывает checkNoEntry()
42 Операция — ;
43 Возвращает true
```

<a id="sym-883661"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::GetInternalModuleInstance

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 47 · function

```
UE::LevelSnapshots::Private::FLevelSnapshotsModule & UE::LevelSnapshots::Private::FLevelSnapshotsModule::GetInternalModuleInstance()
```

Границы Ctags · строки 47–55

```
49 Объявляет — static UE::LevelSnapshots::Private::FLevelSnapshotsModule& ModuleInstance = *[]() -> UE::LevelSnapshots::Private::FLevelSnapshotsModule* { UE_CLOGF(!FModuleManager::Get().IsModuleLoaded("LevelSnapshots"), LogLevelSnapshots, Fatal, "You called GetInternalModuleInstance before the module was initialised."); return &FModuleManager::GetModuleChecked<FLevelSnapshotsModule>("LevelSnapshots"); }();
54 Возвращает ModuleInstance
```

<a id="sym-883662"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::GetInternalModuleInstance::__anonac1ba1030102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 50 · function

```
UE::LevelSnapshots::Private::FLevelSnapshotsModule * UE::LevelSnapshots::Private::FLevelSnapshotsModule::GetInternalModuleInstance::__anonac1ba1030102()
```

Лямбда AST · строки 50–53

```
49 Захват лямбды — []
51 Вызывает UE_CLOGF(!FModuleManager::Get().IsModuleLoaded("LevelSnapshots"), LogLevelSnapshots, Fatal, "You called GetInternalModuleInstance before the module was initialised.")
52 Возвращает &FModuleManager::GetModuleChecked<FLevelSnapshotsModule>("LevelSnapshots")
```

<a id="sym-883663"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::StartupModule

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 57 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::StartupModule()
```

Границы Ctags · строки 57–89

```
60 Объявляет — const TSharedRef<FClassRestorationSkipper> ClassSkipper = MakeShared<FClassRestorationSkipper>( FClassRestorationSkipper::FGetSkippedClassList::CreateLambda([]() -> const FSkippedClassList& { ULevelSnapshotsSettings* Settings = GetMutableDefault<ULevelSnapshotsSettings>(); return Settings->SkippedClasses; }) );
67 Вызывает RegisterRestorabilityOverrider(ClassSkipper)
71 Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda([this]() { EngineTypesRestorationFence::RegisterSpecialEngineTypeSupport(*this); })
76 Вызывает OnPreTakeSnapshot().AddRaw(this, &FLevelSnapshotsModule::PreTakeSnapshot)
77 Вызывает OnPostTakeSnapshot().AddRaw(this, &FLevelSnapshotsModule::PostTakeSnapshot)
79 Ветка препроцессора — #if WITH_EDITOR
80   Объявляет — ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>("Settings");
83   Вызывает SettingsModule.RegisterSettings("Project", "Plugins", "Level Snapshots", NSLOCTEXT("LevelSnapshots", "LevelSnapshotsSettingsCategoryDisplayName", "Level Snapshots"), NSLOCTEXT("LevelSnapshots", "LevelSnapshotsSettingsDescription", "Configure the Level Snapshots user settings"), GetMutableDefault<ULevelSnapshotsSettings>())
```

<a id="sym-883664"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::StartupModule::__anonac1ba1030202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 62 · function

```
const FSkippedClassList & UE::LevelSnapshots::Private::FLevelSnapshotsModule::StartupModule::__anonac1ba1030202()
```

Лямбда AST · строки 62–65

```
61 Захват лямбды — []
63 Объявляет — ULevelSnapshotsSettings* Settings = GetMutableDefault<ULevelSnapshotsSettings>();
64 Возвращает Settings->SkippedClasses
```

<a id="sym-883665"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::StartupModule::__anonac1ba1030302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 72 · function

```
UE::LevelSnapshots::Private::FLevelSnapshotsModule::StartupModule::__anonac1ba1030302()
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — [this]
73 Вызывает EngineTypesRestorationFence::RegisterSpecialEngineTypeSupport(*this)
```

<a id="sym-883666"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::ShutdownModule

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 91 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::ShutdownModule()
```

Границы Ctags · строки 91–104

```
93 Вызывает Overrides.Reset()
94 Вызывает PropertyComparers.Reset()
95 Вызывает CustomSerializers.Reset()
96 Вызывает RestorationListeners.Reset()
98 Ветка препроцессора — #if WITH_EDITOR
99   Объявляет — ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>("Settings");
101   Вызывает SettingsModule.UnregisterSettings("Project", "Plugins", "Level Snapshots")
```

<a id="sym-883667"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterRestorabilityOverrider

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 106 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterRestorabilityOverrider(TSharedRef<ISnapshotRestorabilityOverrider> Overrider)
```

Передаёт управление Overrides.AddUnique с аргументами Overrider. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 106–109

```
108 Вызывает Overrides.AddUnique(Overrider)
```

<a id="sym-883668"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterRestorabilityOverrider

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 111 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterRestorabilityOverrider(const TSharedRef<ISnapshotRestorabilityOverrider> & Overrider)
```

Передаёт управление Overrides.RemoveSwap с аргументами Overrider. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 111–114

```
113 Вызывает Overrides.RemoveSwap(Overrider)
```

<a id="sym-883669"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::AddSkippedSubobjectClasses

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 116 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::AddSkippedSubobjectClasses(const TSet<UClass * > & Classes)
```

Границы Ctags · строки 116–131

```
118 Перебор — for (UClass* Class : Classes)
120   Вызывает check(Class)
122   Если (!Class || !ensureAlwaysMsgf(!Class->IsChildOf(AActor::StaticClass()), TEXT("Invalid function input: Actors can never be subobjects. Check your code.")) || !ensureAlwaysMsgf(!Class->IsChildOf(UActorComponent::StaticClass()), TEXT("Invalid function input: Disallow components using RegisterRestorabilityOverrider and implementing ISnapshotRestorabilityOverrider::IsComponentDesirableForCapture instead.")))
126     Переходит к следующей итерации — continue;
129   Вызывает SkippedSubobjectClasses.Add(Class)
```

<a id="sym-883670"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RemoveSkippedSubobjectClasses

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 133 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RemoveSkippedSubobjectClasses(const TSet<UClass * > & Classes)
```

Границы Ctags · строки 133–139

```
135 Перебор — for (UClass* Class : Classes)
137   Вызывает SkippedSubobjectClasses.Remove(Class)
```

<a id="sym-883671"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterPropertyComparer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 141 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterPropertyComparer(UClass * Class,TSharedRef<IPropertyComparer> Comparer)
```

Границы Ctags · строки 141–144

```
143 Вызывает PropertyComparers.FindOrAdd(Class).AddUnique(Comparer)
```

<a id="sym-883672"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterPropertyComparer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 146 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterPropertyComparer(UClass * Class,const TSharedRef<IPropertyComparer> & Comparer)
```

Границы Ctags · строки 146–159

```
148 Объявляет — TArray<TSharedRef<IPropertyComparer>>* Comparers = PropertyComparers.Find(Class);
149 Если (!Comparers)
151   Завершает вызов без значения
153 Вызывает Comparers->RemoveSwap(Comparer)
155 Если (Comparers->Num() == 0)
157   Вызывает PropertyComparers.Remove(Class)
```

<a id="sym-883673"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterCustomObjectSerializer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 161 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterCustomObjectSerializer(UClass * Class,TSharedRef<ICustomObjectSnapshotSerializer> CustomSerializer,bool bIncludeBlueprintChildClasses)
```

Границы Ctags · строки 161–181

```
163 Если (!ensureAlways(Class))
165   Завершает вызов без значения
168 Объявляет — const bool bIsBlueprint = Class->IsInBlueprint();
169 Если (!ensureAlwaysMsgf(!bIsBlueprint, TEXT("Registering to Blueprint classes is unsupported because they can be reinstanced at any time")))
171   Завершает вызов без значения
174 Объявляет — FCustomSerializer* ExistingSerializer = CustomSerializers.Find(Class);
175 Если (!ensureAlwaysMsgf(!ExistingSerializer, TEXT("Class already registered")))
177   Завершает вызов без значения
180 Вызывает CustomSerializers.Add(Class, { CustomSerializer, bIncludeBlueprintChildClasses })
```

<a id="sym-883674"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterCustomObjectSerializer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 183 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterCustomObjectSerializer(UClass * Class)
```

Передаёт управление CustomSerializers.Remove с аргументами Class. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 183–186

```
185 Вызывает CustomSerializers.Remove(Class)
```

<a id="sym-883675"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterGlobalActorFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 188 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterGlobalActorFilter(TSharedRef<IActorSnapshotFilter> Filter)
```

Границы Ctags · строки 188–191

```
190 Вызывает GlobalFilters.AddUnique(MoveTemp(Filter))
```

<a id="sym-883676"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterGlobalActorFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 193 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterGlobalActorFilter(const TSharedRef<IActorSnapshotFilter> & Filter)
```

Передаёт управление GlobalFilters.RemoveSingle с аргументами Filter. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 193–196

```
195 Вызывает GlobalFilters.RemoveSingle(Filter)
```

<a id="sym-883677"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterSnapshotLoader

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 198 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterSnapshotLoader(TSharedRef<ISnapshotLoader> Loader)
```

Границы Ctags · строки 198–201

```
200 Вызывает SnapshotLoaders.AddUnique(MoveTemp(Loader))
```

<a id="sym-883678"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterSnapshotLoader

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 203 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterSnapshotLoader(const TSharedRef<ISnapshotLoader> & Loader)
```

Передаёт управление SnapshotLoaders.RemoveSingle с аргументами Loader. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 203–206

```
205 Вызывает SnapshotLoaders.RemoveSingle(Loader)
```

<a id="sym-883679"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterRestorationListener

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 208 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterRestorationListener(TSharedRef<IRestorationListener> Listener)
```

Границы Ctags · строки 208–211

```
210 Вызывает RestorationListeners.AddUnique(MoveTemp(Listener))
```

<a id="sym-883680"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterRestorationListener

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 213 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterRestorationListener(const TSharedRef<IRestorationListener> & Listener)
```

Передаёт управление RestorationListeners.RemoveSingle с аргументами Listener. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 213–216

```
215 Вызывает RestorationListeners.RemoveSingle(Listener)
```

<a id="sym-883681"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterTakeSnapshotListener

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 218 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterTakeSnapshotListener(TSharedRef<ITakeSnapshotListener> Extender)
```

Границы Ctags · строки 218–221

```
220 Вызывает TakeSnapshotListenersListeners.AddUnique(MoveTemp(Extender))
```

<a id="sym-883682"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterTakeSnapshotListener

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 223 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterTakeSnapshotListener(const TSharedRef<ITakeSnapshotListener> & Listener)
```

Передаёт управление TakeSnapshotListenersListeners.RemoveSingle с аргументами Listener. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 223–226

```
225 Вызывает TakeSnapshotListenersListeners.RemoveSingle(Listener)
```

<a id="sym-883683"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterSnapshotFilterExtender

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 228 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterSnapshotFilterExtender(TSharedRef<ISnapshotFilterExtender> Extender)
```

Границы Ctags · строки 228–231

```
230 Вызывает FilterExtenders.AddUnique(MoveTemp(Extender))
```

<a id="sym-883684"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterSnapshotFilterExtender

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 233 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterSnapshotFilterExtender(const TSharedRef<ISnapshotFilterExtender> & Listener)
```

Передаёт управление FilterExtenders.RemoveSingle с аргументами Listener. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 233–236

```
235 Вызывает FilterExtenders.RemoveSingle(Listener)
```

<a id="sym-883685"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::AddExplicitilySupportedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 238 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::AddExplicitilySupportedProperties(const TSet<const FProperty * > & Properties)
```

Границы Ctags · строки 238–244

```
240 Перебор — for (const FProperty* Property : Properties)
242   Вызывает SupportedProperties.Add(Property)
```

<a id="sym-883686"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RemoveAdditionallySupportedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 246 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RemoveAdditionallySupportedProperties(const TSet<const FProperty * > & Properties)
```

Границы Ctags · строки 246–252

```
248 Перебор — for (const FProperty* Property : Properties)
250   Вызывает SupportedProperties.Remove(Property)
```

<a id="sym-883687"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::AddExplicitlyUnsupportedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 254 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::AddExplicitlyUnsupportedProperties(const TSet<const FProperty * > & Properties)
```

Границы Ctags · строки 254–260

```
256 Перебор — for (const FProperty* Property : Properties)
258   Вызывает UnsupportedProperties.Add(Property)
```

<a id="sym-883688"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RemoveExplicitlyUnsupportedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 262 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RemoveExplicitlyUnsupportedProperties(const TSet<const FProperty * > & Properties)
```

Границы Ctags · строки 262–268

```
264 Перебор — for (const FProperty* Property : Properties)
266   Вызывает UnsupportedProperties.Remove(Property)
```

<a id="sym-883689"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::AddSkippedClassDefault

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 270 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::AddSkippedClassDefault(const UClass * Class)
```

Передаёт управление SkippedCDOs.Add с аргументами Class. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 270–273

```
272 Вызывает SkippedCDOs.Add(Class)
```

<a id="sym-883690"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RemoveSkippedClassDefault

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 275 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RemoveSkippedClassDefault(const UClass * Class)
```

Передаёт управление SkippedCDOs.Remove с аргументами Class. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 275–278

```
277 Вызывает SkippedCDOs.Remove(Class)
```

<a id="sym-883691"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::ShouldSkipClassDefaultSerialization

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 280 · function

```
bool UE::LevelSnapshots::Private::FLevelSnapshotsModule::ShouldSkipClassDefaultSerialization(const UClass * Class) const
```

Границы Ctags · строки 280–291

```
282 Цикл — for (const UClass* CurrentClass = Class; CurrentClass; CurrentClass = CurrentClass->GetSuperClass())
284   Если (SkippedCDOs.Contains(CurrentClass))
286     Возвращает true
290 Возвращает false
```

<a id="sym-883692"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::ShouldSkipSubobjectClass

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 293 · function

```
bool UE::LevelSnapshots::Private::FLevelSnapshotsModule::ShouldSkipSubobjectClass(const UClass * Class) const
```

Границы Ctags · строки 293–307

```
295 Если (Class->IsChildOf(UActorComponent::StaticClass()))
297   Возвращает false
300 Объявляет — bool bFoundSkippedClass = false;
301 Цикл — for (const UClass* CurrentClass = Class; !bFoundSkippedClass && CurrentClass; CurrentClass = CurrentClass->GetSuperClass())
303   Записывает в bFoundSkippedClass значение SkippedSubobjectClasses.Contains(CurrentClass)
306 Возвращает bFoundSkippedClass
```

<a id="sym-883693"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::GetOverrides

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 309 · function

```
const TArray<TSharedRef<UE::LevelSnapshots::ISnapshotRestorabilityOverrider>> & UE::LevelSnapshots::Private::FLevelSnapshotsModule::GetOverrides() const
```

Границы Ctags · строки 309–312

```
311 Возвращает Overrides
```

<a id="sym-883694"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::IsPropertyExplicitlySupported

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 314 · function

```
bool UE::LevelSnapshots::Private::FLevelSnapshotsModule::IsPropertyExplicitlySupported(const FProperty * Property) const
```

Возвращает результат SupportedProperties.Contains с аргументами Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 314–317

```
316 Возвращает SupportedProperties.Contains(Property)
```

<a id="sym-883695"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::IsPropertyExplicitlyUnsupported

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 319 · function

```
bool UE::LevelSnapshots::Private::FLevelSnapshotsModule::IsPropertyExplicitlyUnsupported(const FProperty * Property) const
```

Возвращает результат UnsupportedProperties.Contains с аргументами Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 319–322

```
321 Возвращает UnsupportedProperties.Contains(Property)
```

<a id="sym-883696"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::GetPropertyComparerForClass

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 324 · function

```
UE::LevelSnapshots::Private::FPropertyComparerArray UE::LevelSnapshots::Private::FLevelSnapshotsModule::GetPropertyComparerForClass(UClass * Class) const
```

Границы Ctags · строки 324–336

```
326 Объявляет — FPropertyComparerArray Result;
327 Цикл — for (UClass* CurrentClass = Class; CurrentClass; CurrentClass = CurrentClass->GetSuperClass())
329   Объявляет — const TArray<TSharedRef<IPropertyComparer>>* Comparers = PropertyComparers.Find(CurrentClass);
330   Если (Comparers)
332     Вызывает Result.Append(*Comparers)
335 Возвращает Result
```

<a id="sym-883697"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::ShouldConsiderPropertyEqual

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 338 · function

```
UE::LevelSnapshots::IPropertyComparer::EPropertyComparison UE::LevelSnapshots::Private::FLevelSnapshotsModule::ShouldConsiderPropertyEqual(const FPropertyComparerArray & Comparers,const FPropertyComparisonParams & Params) const
```

Границы Ctags · строки 338–349

```
340 Перебор — for (const TSharedRef<IPropertyComparer>& Comparer : Comparers)
342   Объявляет — const IPropertyComparer::EPropertyComparison Result = Comparer->ShouldConsiderPropertyEqual(Params);
343   Если (Result != IPropertyComparer::EPropertyComparison::CheckNormally)
345     Возвращает Result
348 Возвращает IPropertyComparer::EPropertyComparison::CheckNormally
```

<a id="sym-883698"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::GetCustomSerializerForClass

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 351 · function

```
TSharedPtr<UE::LevelSnapshots::ICustomObjectSnapshotSerializer> UE::LevelSnapshots::Private::FLevelSnapshotsModule::GetCustomSerializerForClass(UClass * Class) const
```

Границы Ctags · строки 351–367

```
353 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(GetCustomSerializerForClass)
355 Объявляет — const bool bWasInBlueprint = Class->IsInBlueprint();
356 Цикл с условием — while (Class)
358   Если (const FCustomSerializer* Result = CustomSerializers.Find(Class); Result && (!bWasInBlueprint || Result->bIncludeBlueprintChildren))
360     Возвращает Result->Serializer
363   Записывает в Class значение Class->GetSuperClass()
366 Возвращает nullptr
```

<a id="sym-883699"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::CanModifyMatchedActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 369 · function

```
bool UE::LevelSnapshots::Private::FLevelSnapshotsModule::CanModifyMatchedActor(const FCanModifyMatchedActorParams & Params,FText * ExclusionReason) const
```

Границы Ctags · строки 369–376

```
371 Возвращает CanRestoreActor( GlobalFilters, ExclusionReason, [&Params](IActorSnapshotFilter& Filter){ return Filter.CanModifyMatchedActor(Params); } )
```

<a id="sym-883700"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::CanModifyMatchedActor::__anonac1ba1030402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 374 · function

```
UE::LevelSnapshots::Private::FLevelSnapshotsModule::CanModifyMatchedActor::__anonac1ba1030402(IActorSnapshotFilter& Filter)
```

Лямбда AST · строки 374–374

```
374 Захват лямбды — [&Params]
374 Возвращает Filter.CanModifyMatchedActor(Params)
```

<a id="sym-883701"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::CanRecreateActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 378 · function

```
bool UE::LevelSnapshots::Private::FLevelSnapshotsModule::CanRecreateActor(const FCanRecreateActorParams & Params,FText * ExclusionReason) const
```

Границы Ctags · строки 378–385

```
380 Возвращает CanRestoreActor( GlobalFilters, ExclusionReason, [&Params](IActorSnapshotFilter& Filter){ return Filter.CanRecreateMissingActor(Params); } )
```

<a id="sym-883702"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::CanRecreateActor::__anonac1ba1030502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 383 · function

```
UE::LevelSnapshots::Private::FLevelSnapshotsModule::CanRecreateActor::__anonac1ba1030502(IActorSnapshotFilter& Filter)
```

Лямбда AST · строки 383–383

```
383 Захват лямбды — [&Params]
383 Возвращает Filter.CanRecreateMissingActor(Params)
```

<a id="sym-883703"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::CanDeleteActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 387 · function

```
bool UE::LevelSnapshots::Private::FLevelSnapshotsModule::CanDeleteActor(const AActor * EditorActor,FText * ExclusionReason) const
```

Границы Ctags · строки 387–394

```
389 Возвращает CanRestoreActor( GlobalFilters, ExclusionReason, [EditorActor](IActorSnapshotFilter& Filter){ return Filter.CanDeleteNewActor(EditorActor); } )
```

<a id="sym-883704"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::CanDeleteActor::__anonac1ba1030602

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 392 · function

```
UE::LevelSnapshots::Private::FLevelSnapshotsModule::CanDeleteActor::__anonac1ba1030602(IActorSnapshotFilter& Filter)
```

Лямбда AST · строки 392–392

```
392 Захват лямбды — [EditorActor]
392 Возвращает Filter.CanDeleteNewActor(EditorActor)
```

<a id="sym-883705"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::AddCanTakeSnapshotDelegate

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 396 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::AddCanTakeSnapshotDelegate(FName DelegateName,FCanTakeSnapshot Delegate)
```

Границы Ctags · строки 396–399

```
398 Записывает в CanTakeSnapshotDelegates.FindOrAdd(DelegateName) значение Delegate
```

<a id="sym-883706"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RemoveCanTakeSnapshotDelegate

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 401 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RemoveCanTakeSnapshotDelegate(FName DelegateName)
```

Передаёт управление CanTakeSnapshotDelegates.Remove с аргументами DelegateName. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 401–404

```
403 Вызывает CanTakeSnapshotDelegates.Remove(DelegateName)
```

<a id="sym-883707"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::CanTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 407 · function

```
bool UE::LevelSnapshots::Private::FLevelSnapshotsModule::CanTakeSnapshot(const FPreTakeSnapshotEventData & Event) const
```

Границы Ctags · строки 407–417

```
409 Возвращает Algo::AllOf(CanTakeSnapshotDelegates, [&Event](const TTuple<FName,FCanTakeSnapshot>& Pair) { if (Pair.Get<1>().IsBound()) { return Pair.Get<1>().Execute(Event); } return true; })
```

<a id="sym-883708"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::CanTakeSnapshot::__anonac1ba1030702

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 410 · function

```
UE::LevelSnapshots::Private::FLevelSnapshotsModule::CanTakeSnapshot::__anonac1ba1030702(const TTuple<FName,FCanTakeSnapshot>& Pair)
```

Лямбда AST · строки 410–416

```
409 Захват лямбды — [&Event]
411 Если (Pair.Get<1>().IsBound())
413   Возвращает Pair.Get<1>().Execute(Event)
415 Возвращает true
```

<a id="sym-883709"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostLoadSnapshotObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 419 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostLoadSnapshotObject(const FPostLoadSnapshotObjectParams & Params)
```

Границы Ctags · строки 419–427

```
421 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(SnapshotLoaders)
423 Перебор — for (const TSharedRef<ISnapshotLoader>& Loader : SnapshotLoaders)
425   Вызывает Loader->PostLoadSnapshotObject(Params)
```

<a id="sym-883710"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreApplySnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 429 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreApplySnapshot(const FPreApplySnapshotParams & Params)
```

Границы Ctags · строки 429–437

```
431 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(RestorationListeners)
433 Перебор — for (const TSharedRef<IRestorationListener>& Listener : RestorationListeners)
435   Вызывает Listener->PreApplySnapshot(Params)
```

<a id="sym-883711"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostApplySnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 439 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostApplySnapshot(const FPostApplySnapshotParams & Params)
```

Границы Ctags · строки 439–447

```
441 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(RestorationListeners)
443 Перебор — for (const TSharedRef<IRestorationListener>& Listener : RestorationListeners)
445   Вызывает Listener->PostApplySnapshot(Params)
```

<a id="sym-883712"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreApplySnapshotProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 449 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreApplySnapshotProperties(const FApplySnapshotPropertiesParams & Params)
```

Границы Ctags · строки 449–457

```
451 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(RestorationListeners)
453 Перебор — for (const TSharedRef<IRestorationListener>& Listener : RestorationListeners)
455   Вызывает Listener->PreApplySnapshotProperties(Params)
```

<a id="sym-883713"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostApplySnapshotProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 459 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostApplySnapshotProperties(const FApplySnapshotPropertiesParams & Params)
```

Границы Ctags · строки 459–467

```
461 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(RestorationListeners)
463 Перебор — for (const TSharedRef<IRestorationListener>& Listener : RestorationListeners)
465   Вызывает Listener->PostApplySnapshotProperties(Params)
```

<a id="sym-883714"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreApplySnapshotToActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 469 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreApplySnapshotToActor(const FApplySnapshotToActorParams & Params)
```

Границы Ctags · строки 469–477

```
471 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(RestorationListeners)
473 Перебор — for (const TSharedRef<IRestorationListener>& Listener : RestorationListeners)
475   Вызывает Listener->PreApplySnapshotToActor(Params)
```

<a id="sym-883715"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostApplySnapshotToActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 479 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostApplySnapshotToActor(const FApplySnapshotToActorParams & Params)
```

Границы Ctags · строки 479–487

```
481 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(RestorationListeners)
483 Перебор — for (const TSharedRef<IRestorationListener>& Listener : RestorationListeners)
485   Вызывает Listener->PostApplySnapshotToActor(Params)
```

<a id="sym-883716"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreCreateActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 489 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreCreateActor(UWorld * World,TSubclassOf<AActor> ActorClass,FActorSpawnParameters & InOutSpawnParams)
```

Границы Ctags · строки 489–497

```
491 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(RestorationListeners)
493 Перебор — for (const TSharedRef<IRestorationListener>& Listener : RestorationListeners)
495   Вызывает Listener->PreRecreateActor(World, ActorClass, InOutSpawnParams)
```

<a id="sym-883717"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostRecreateActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 499 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostRecreateActor(AActor * Actor)
```

Границы Ctags · строки 499–507

```
501 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(RestorationListeners)
503 Перебор — for (const TSharedRef<IRestorationListener>& Listener : RestorationListeners)
505   Вызывает Listener->PostRecreateActor(Actor)
```

<a id="sym-883718"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreRemoveActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 509 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreRemoveActor(const FPreRemoveActorParams & Params)
```

Границы Ctags с фрагментами · строки 509–520

```
511 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(RestorationListeners)
513 Перебор — for (const TSharedRef<IRestorationListener>& Listener : RestorationListeners)
515   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Listener->PreRemoveActor(Params.ActorToRemove);
517   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Listener->PreRemoveActor(Params);
```

<a id="sym-883719"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostRemoveActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 522 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostRemoveActors(const FPostRemoveActorsParams & Params)
```

Границы Ctags · строки 522–530

```
524 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(RestorationListeners)
526 Перебор — for (const TSharedRef<IRestorationListener>& Listener : RestorationListeners)
528   Вызывает Listener->PostRemoveActors(Params)
```

<a id="sym-883720"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreRecreateComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 532 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreRecreateComponent(const FPreRecreateComponentParams & Params)
```

Границы Ctags · строки 532–540

```
534 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(RestorationListeners)
536 Перебор — for (const TSharedRef<IRestorationListener>& Listener : RestorationListeners)
538   Вызывает Listener->PreRecreateComponent(Params)
```

<a id="sym-883721"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostRecreateComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 542 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostRecreateComponent(UActorComponent * RecreatedComponent)
```

Границы Ctags · строки 542–550

```
544 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(RestorationListeners)
546 Перебор — for (const TSharedRef<IRestorationListener>& Listener : RestorationListeners)
548   Вызывает Listener->PostRecreateComponent(RecreatedComponent)
```

<a id="sym-883722"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreRemoveComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 552 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreRemoveComponent(UActorComponent * ComponentToRemove)
```

Границы Ctags · строки 552–560

```
554 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(RestorationListeners)
556 Перебор — for (const TSharedRef<IRestorationListener>& Listener : RestorationListeners)
558   Вызывает Listener->PreRemoveComponent(ComponentToRemove)
```

<a id="sym-883723"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostRemoveComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 562 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostRemoveComponent(const FPostRemoveComponentParams & Params)
```

Границы Ctags · строки 562–570

```
564 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(RestorationListeners)
566 Перебор — for (const TSharedRef<IRestorationListener>& Listener : RestorationListeners)
568   Вызывает Listener->PostRemoveComponent(Params)
```

<a id="sym-883724"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreTakeObjectSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 572 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreTakeObjectSnapshot(const FPreTakeObjectSnapshotEvent & Params)
```

Границы Ctags · строки 572–580

```
574 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(TakeSnapshotListeners)
576 Перебор — for (const TSharedRef<ITakeSnapshotListener>& Listener : TakeSnapshotListenersListeners)
578   Вызывает Listener->PreTakeObjectSnapshot(Params)
```

<a id="sym-883725"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostTakeObjectSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 582 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostTakeObjectSnapshot(const FPostTakeObjectSnapshotEvent & Params)
```

Границы Ctags · строки 582–590

```
584 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(TakeSnapshotListeners)
586 Перебор — for (const TSharedRef<ITakeSnapshotListener>& Listener : TakeSnapshotListenersListeners)
588   Вызывает Listener->PostTakeObjectSnapshot(Params)
```

<a id="sym-883726"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::PreTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 592 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::PreTakeSnapshot(const FPreTakeSnapshotEventData & Params)
```

Границы Ctags · строки 592–600

```
594 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(TakeSnapshotListeners)
596 Перебор — for (const TSharedRef<ITakeSnapshotListener>& Listener : TakeSnapshotListenersListeners)
598   Вызывает Listener->PreTakeSnapshot(Params)
```

<a id="sym-883727"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::PostTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 602 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::PostTakeSnapshot(const FPostTakeSnapshotEventData & Params)
```

Границы Ctags · строки 602–610

```
604 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(TakeSnapshotListeners)
606 Перебор — for (const TSharedRef<ITakeSnapshotListener>& Listener : TakeSnapshotListenersListeners)
608   Вызывает Listener->PostTakeSnapshot(Params)
```

<a id="sym-883728"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::PreApplyFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 612 · function

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::PreApplyFilters(const FPreApplyFiltersParams & Params)
```

Границы Ctags · строки 612–618

```
614 Перебор — for (const TSharedRef<ISnapshotFilterExtender>& Extender : FilterExtenders)
616   Вызывает Extender->PreApplyFilters(Params)
```

<a id="sym-883729"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::PostApplyFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.cpp, строка 620 · function

```
UE::LevelSnapshots::FPostApplyFiltersResult UE::LevelSnapshots::Private::FLevelSnapshotsModule::PostApplyFilters(const FPostApplyFiltersParams & Params)
```

Границы Ctags · строки 620–628

```
622 Объявляет — FPostApplyFiltersResult Result;
623 Перебор — for (const TSharedRef<ISnapshotFilterExtender>& Extender : FilterExtenders)
625   Вызывает Result.Combine(Extender->PostApplyFilters(Params))
627 Возвращает Result
```

<a id="sym-883730"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::GetInternalModuleInstance

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 23 · prototype

```
FLevelSnapshotsModule & UE::LevelSnapshots::Private::FLevelSnapshotsModule::GetInternalModuleInstance()
```

[Разбор связанной реализации](symbols-0884.md#sym-883661)

<a id="sym-883731"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::StartupModule

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 26 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0884.md#sym-883663)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-883732"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::ShutdownModule

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 27 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0884.md#sym-883666)

<a id="sym-883733"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterRestorabilityOverrider

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 31 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterRestorabilityOverrider(TSharedRef<ISnapshotRestorabilityOverrider> Overrider)
```

[Разбор связанной реализации](symbols-0884.md#sym-883667)

Комментарий исходника

```
~ Begin ILevelSnapshotsModule Interface
```

<a id="sym-883734"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterRestorabilityOverrider

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 32 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterRestorabilityOverrider(const TSharedRef<ISnapshotRestorabilityOverrider> & Overrider)
```

[Разбор связанной реализации](symbols-0884.md#sym-883668)

<a id="sym-883735"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::AddSkippedSubobjectClasses

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 33 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::AddSkippedSubobjectClasses(const TSet<UClass * > & Classes)
```

[Разбор связанной реализации](symbols-0884.md#sym-883669)

<a id="sym-883736"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RemoveSkippedSubobjectClasses

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 34 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RemoveSkippedSubobjectClasses(const TSet<UClass * > & Classes)
```

[Разбор связанной реализации](symbols-0884.md#sym-883670)

<a id="sym-883737"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterPropertyComparer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 35 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterPropertyComparer(UClass * Class,TSharedRef<IPropertyComparer> Comparer)
```

[Разбор связанной реализации](symbols-0884.md#sym-883671)

<a id="sym-883738"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterPropertyComparer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 36 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterPropertyComparer(UClass * Class,const TSharedRef<IPropertyComparer> & Comparer)
```

[Разбор связанной реализации](symbols-0884.md#sym-883672)

<a id="sym-883739"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterCustomObjectSerializer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 37 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterCustomObjectSerializer(UClass * Class,TSharedRef<ICustomObjectSnapshotSerializer> CustomSerializer,bool bIncludeBlueprintChildClasses=true)
```

[Разбор связанной реализации](symbols-0884.md#sym-883673)

<a id="sym-883740"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterCustomObjectSerializer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 38 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterCustomObjectSerializer(UClass * Class)
```

[Разбор связанной реализации](symbols-0884.md#sym-883674)

<a id="sym-883741"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterGlobalActorFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 39 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterGlobalActorFilter(TSharedRef<IActorSnapshotFilter> Filter)
```

[Разбор связанной реализации](symbols-0884.md#sym-883675)

<a id="sym-883742"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterGlobalActorFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 40 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterGlobalActorFilter(const TSharedRef<IActorSnapshotFilter> & Filter)
```

[Разбор связанной реализации](symbols-0884.md#sym-883676)

<a id="sym-883743"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterSnapshotLoader

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 41 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterSnapshotLoader(TSharedRef<ISnapshotLoader> Loader)
```

[Разбор связанной реализации](symbols-0884.md#sym-883677)

<a id="sym-883744"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterSnapshotLoader

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 42 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterSnapshotLoader(const TSharedRef<ISnapshotLoader> & Loader)
```

[Разбор связанной реализации](symbols-0884.md#sym-883678)

<a id="sym-883745"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterRestorationListener

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 43 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterRestorationListener(TSharedRef<IRestorationListener> Listener)
```

[Разбор связанной реализации](symbols-0884.md#sym-883679)

<a id="sym-883746"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterRestorationListener

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 44 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterRestorationListener(const TSharedRef<IRestorationListener> & Listener)
```

[Разбор связанной реализации](symbols-0884.md#sym-883680)

<a id="sym-883747"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterTakeSnapshotListener

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 45 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterTakeSnapshotListener(TSharedRef<ITakeSnapshotListener> Extender)
```

[Разбор связанной реализации](symbols-0884.md#sym-883681)

<a id="sym-883748"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterTakeSnapshotListener

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 46 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterTakeSnapshotListener(const TSharedRef<ITakeSnapshotListener> & Listener)
```

[Разбор связанной реализации](symbols-0884.md#sym-883682)

<a id="sym-883749"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterSnapshotFilterExtender

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 47 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RegisterSnapshotFilterExtender(TSharedRef<ISnapshotFilterExtender> Extender)
```

[Разбор связанной реализации](symbols-0884.md#sym-883683)

<a id="sym-883750"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterSnapshotFilterExtender

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 48 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::UnregisterSnapshotFilterExtender(const TSharedRef<ISnapshotFilterExtender> & Listener)
```

[Разбор связанной реализации](symbols-0884.md#sym-883684)

<a id="sym-883751"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::AddExplicitilySupportedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 49 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::AddExplicitilySupportedProperties(const TSet<const FProperty * > & Properties)
```

[Разбор связанной реализации](symbols-0884.md#sym-883685)

<a id="sym-883752"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RemoveAdditionallySupportedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 50 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RemoveAdditionallySupportedProperties(const TSet<const FProperty * > & Properties)
```

[Разбор связанной реализации](symbols-0884.md#sym-883686)

<a id="sym-883753"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::AddExplicitlyUnsupportedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 51 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::AddExplicitlyUnsupportedProperties(const TSet<const FProperty * > & Properties)
```

[Разбор связанной реализации](symbols-0884.md#sym-883687)

<a id="sym-883754"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RemoveExplicitlyUnsupportedProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 52 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RemoveExplicitlyUnsupportedProperties(const TSet<const FProperty * > & Properties)
```

[Разбор связанной реализации](symbols-0884.md#sym-883688)

<a id="sym-883755"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::AddSkippedClassDefault

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 53 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::AddSkippedClassDefault(const UClass * Class)
```

[Разбор связанной реализации](symbols-0884.md#sym-883689)

<a id="sym-883756"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RemoveSkippedClassDefault

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 54 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RemoveSkippedClassDefault(const UClass * Class)
```

[Разбор связанной реализации](symbols-0884.md#sym-883690)

<a id="sym-883757"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::ShouldSkipClassDefaultSerialization

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 55 · prototype

```
bool UE::LevelSnapshots::Private::FLevelSnapshotsModule::ShouldSkipClassDefaultSerialization(const UClass * Class) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883691)

<a id="sym-883758"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::ShouldSkipSubobjectClass

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 58 · prototype

```
bool UE::LevelSnapshots::Private::FLevelSnapshotsModule::ShouldSkipSubobjectClass(const UClass * Class) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883692)

<a id="sym-883759"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::GetOverrides

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 60 · prototype

```
const TArray<TSharedRef<ISnapshotRestorabilityOverrider>> & UE::LevelSnapshots::Private::FLevelSnapshotsModule::GetOverrides() const
```

Реализация для этой записи пока не установлена.

<a id="sym-883760"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::IsPropertyExplicitlySupported

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 61 · prototype

```
bool UE::LevelSnapshots::Private::FLevelSnapshotsModule::IsPropertyExplicitlySupported(const FProperty * Property) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883694)

<a id="sym-883761"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::IsPropertyExplicitlyUnsupported

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 62 · prototype

```
bool UE::LevelSnapshots::Private::FLevelSnapshotsModule::IsPropertyExplicitlyUnsupported(const FProperty * Property) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883695)

<a id="sym-883762"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::GetPropertyComparerForClass

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 64 · prototype

```
FPropertyComparerArray UE::LevelSnapshots::Private::FLevelSnapshotsModule::GetPropertyComparerForClass(UClass * Class) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883696)

<a id="sym-883763"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::ShouldConsiderPropertyEqual

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 65 · prototype

```
IPropertyComparer::EPropertyComparison UE::LevelSnapshots::Private::FLevelSnapshotsModule::ShouldConsiderPropertyEqual(const FPropertyComparerArray & Comparers,const FPropertyComparisonParams & Params) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883697)

<a id="sym-883764"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::GetCustomSerializerForClass

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 67 · prototype

```
TSharedPtr<ICustomObjectSnapshotSerializer> UE::LevelSnapshots::Private::FLevelSnapshotsModule::GetCustomSerializerForClass(UClass * Class) const
```

Реализация для этой записи пока не установлена.

<a id="sym-883765"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::CanModifyMatchedActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 69 · prototype

```
bool UE::LevelSnapshots::Private::FLevelSnapshotsModule::CanModifyMatchedActor(const FCanModifyMatchedActorParams & Params,FText * ExclusionReason=nullptr) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883699)

<a id="sym-883766"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::CanRecreateActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 70 · prototype

```
bool UE::LevelSnapshots::Private::FLevelSnapshotsModule::CanRecreateActor(const FCanRecreateActorParams & Params,FText * ExclusionReason=nullptr) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883701)

<a id="sym-883767"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::CanDeleteActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 71 · prototype

```
bool UE::LevelSnapshots::Private::FLevelSnapshotsModule::CanDeleteActor(const AActor * EditorActor,FText * ExclusionReason=nullptr) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883703)

<a id="sym-883768"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::AddCanTakeSnapshotDelegate

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 73 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::AddCanTakeSnapshotDelegate(FName DelegateName,FCanTakeSnapshot Delegate)
```

[Разбор связанной реализации](symbols-0884.md#sym-883705)

<a id="sym-883769"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::RemoveCanTakeSnapshotDelegate

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 74 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::RemoveCanTakeSnapshotDelegate(FName DelegateName)
```

[Разбор связанной реализации](symbols-0884.md#sym-883706)

<a id="sym-883770"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::CanTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 75 · prototype

```
bool UE::LevelSnapshots::Private::FLevelSnapshotsModule::CanTakeSnapshot(const FPreTakeSnapshotEventData & Event) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883707)

<a id="sym-883771"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostLoadSnapshotObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 77 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostLoadSnapshotObject(const FPostLoadSnapshotObjectParams & Params)
```

[Разбор связанной реализации](symbols-0884.md#sym-883709)

<a id="sym-883772"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreApplySnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 79 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreApplySnapshot(const FPreApplySnapshotParams & Params)
```

[Разбор связанной реализации](symbols-0884.md#sym-883710)

<a id="sym-883773"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostApplySnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 80 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostApplySnapshot(const FPostApplySnapshotParams & Params)
```

[Разбор связанной реализации](symbols-0884.md#sym-883711)

<a id="sym-883774"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreApplySnapshotProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 82 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreApplySnapshotProperties(const FApplySnapshotPropertiesParams & Params)
```

[Разбор связанной реализации](symbols-0884.md#sym-883712)

<a id="sym-883775"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostApplySnapshotProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 83 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostApplySnapshotProperties(const FApplySnapshotPropertiesParams & Params)
```

[Разбор связанной реализации](symbols-0884.md#sym-883713)

<a id="sym-883776"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreApplySnapshotToActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 85 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreApplySnapshotToActor(const FApplySnapshotToActorParams & Params)
```

[Разбор связанной реализации](symbols-0884.md#sym-883714)

<a id="sym-883777"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostApplySnapshotToActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 86 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostApplySnapshotToActor(const FApplySnapshotToActorParams & Params)
```

[Разбор связанной реализации](symbols-0884.md#sym-883715)

<a id="sym-883778"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreCreateActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 88 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreCreateActor(UWorld * World,TSubclassOf<AActor> ActorClass,FActorSpawnParameters & InOutSpawnParams)
```

[Разбор связанной реализации](symbols-0884.md#sym-883716)

<a id="sym-883779"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostRecreateActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 89 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostRecreateActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-0884.md#sym-883717)

<a id="sym-883780"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreRemoveActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 91 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreRemoveActor(const FPreRemoveActorParams & Params)
```

[Разбор связанной реализации](symbols-0884.md#sym-883718)

<a id="sym-883781"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostRemoveActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 92 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostRemoveActors(const FPostRemoveActorsParams & Params)
```

[Разбор связанной реализации](symbols-0884.md#sym-883719)

<a id="sym-883782"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreRecreateComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 94 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreRecreateComponent(const FPreRecreateComponentParams & Params)
```

[Разбор связанной реализации](symbols-0884.md#sym-883720)

<a id="sym-883783"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostRecreateComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 95 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostRecreateComponent(UActorComponent * RecreatedComponent)
```

[Разбор связанной реализации](symbols-0884.md#sym-883721)

<a id="sym-883784"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreRemoveComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 97 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreRemoveComponent(UActorComponent * ComponentToRemove)
```

[Разбор связанной реализации](symbols-0884.md#sym-883722)

<a id="sym-883785"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostRemoveComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 98 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostRemoveComponent(const FPostRemoveComponentParams & Params)
```

[Разбор связанной реализации](symbols-0884.md#sym-883723)

<a id="sym-883786"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreTakeObjectSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 100 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPreTakeObjectSnapshot(const FPreTakeObjectSnapshotEvent & Params)
```

[Разбор связанной реализации](symbols-0884.md#sym-883724)

<a id="sym-883787"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostTakeObjectSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 101 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::OnPostTakeObjectSnapshot(const FPostTakeObjectSnapshotEvent & Params)
```

[Разбор связанной реализации](symbols-0884.md#sym-883725)

<a id="sym-883788"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::PreApplyFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 103 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::PreApplyFilters(const FPreApplyFiltersParams & Params)
```

[Разбор связанной реализации](symbols-0884.md#sym-883728)

<a id="sym-883789"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::PostApplyFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 104 · prototype

```
FPostApplyFiltersResult UE::LevelSnapshots::Private::FLevelSnapshotsModule::PostApplyFilters(const FPostApplyFiltersParams & Params)
```

[Разбор связанной реализации](symbols-0884.md#sym-883729)

<a id="sym-883790"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::PreTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 140 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::PreTakeSnapshot(const FPreTakeSnapshotEventData & Params)
```

[Разбор связанной реализации](symbols-0884.md#sym-883726)

<a id="sym-883791"></a>

## UE::LevelSnapshots::Private::FLevelSnapshotsModule::PostTakeSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/LevelSnapshotsModule.h, строка 141 · prototype

```
void UE::LevelSnapshots::Private::FLevelSnapshotsModule::PostTakeSnapshot(const FPostTakeSnapshotEventData & Params)
```

[Разбор связанной реализации](symbols-0884.md#sym-883727)

<a id="sym-883792"></a>

## UE::LevelSnapshots::GetParentProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/PropertyInfoHelpers.cpp, строка 10 · function

```
FProperty * UE::LevelSnapshots::GetParentProperty(const FProperty * Property)
```

Границы Ctags · строки 10–13

```
12 Возвращает Property->GetOwner<FProperty>()
```

<a id="sym-883793"></a>

## UE::LevelSnapshots::IsPropertyContainer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/PropertyInfoHelpers.cpp, строка 15 · function

```
bool UE::LevelSnapshots::IsPropertyContainer(const FProperty * Property)
```

Границы Ctags · строки 15–19

```
17 Возвращает ensure(Property) && (Property->IsA(FStructProperty::StaticClass()) || Property->IsA(FArrayProperty::StaticClass()) || Property->IsA(FMapProperty::StaticClass()) || Property->IsA(FSetProperty::StaticClass()))
```

<a id="sym-883794"></a>

## UE::LevelSnapshots::IsPropertyCollection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/PropertyInfoHelpers.cpp, строка 21 · function

```
bool UE::LevelSnapshots::IsPropertyCollection(const FProperty * Property)
```

Границы Ctags · строки 21–24

```
23 Возвращает ensure(Property) && (Property->IsA(FArrayProperty::StaticClass()) || Property->IsA(FMapProperty::StaticClass()) || Property->IsA(FSetProperty::StaticClass()))
```

<a id="sym-883795"></a>

## UE::LevelSnapshots::IsPropertyInContainer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/PropertyInfoHelpers.cpp, строка 26 · function

```
bool UE::LevelSnapshots::IsPropertyInContainer(const FProperty * Property)
```

Границы Ctags · строки 26–33

```
28 Если (ensure(Property))
30   Возвращает IsPropertyInCollection(Property) || IsPropertyInStruct(Property)
32 Возвращает false
```

<a id="sym-883796"></a>

## UE::LevelSnapshots::IsPropertyInCollection

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/PropertyInfoHelpers.cpp, строка 35 · function

```
bool UE::LevelSnapshots::IsPropertyInCollection(const FProperty * Property)
```

Границы Ctags · строки 35–43

```
37 Если (ensure(Property))
39   Объявляет — const FProperty* ParentProperty = GetParentProperty(Property);
40   Возвращает ParentProperty && IsPropertyCollection(ParentProperty)
42 Возвращает false
```

<a id="sym-883797"></a>

## UE::LevelSnapshots::IsPropertyInStruct

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/PropertyInfoHelpers.cpp, строка 45 · function

```
bool UE::LevelSnapshots::IsPropertyInStruct(const FProperty * Property)
```

Границы Ctags · строки 45–60

```
47 Если (!ensure(Property))
49   Возвращает false
54 Если (FProperty* ParentProperty = GetParentProperty(Property))
56   Возвращает ParentProperty->IsA(FStructProperty::StaticClass())
59 Возвращает IsValid(Property->GetOwner<UScriptStruct>())
```

<a id="sym-883798"></a>

## UE::LevelSnapshots::IsPropertyInMap

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/PropertyInfoHelpers.cpp, строка 62 · function

```
bool UE::LevelSnapshots::IsPropertyInMap(const FProperty * Property)
```

Границы Ctags · строки 62–72

```
64 Если (!ensure(Property))
66   Возвращает false
69 Объявляет — FProperty* ParentProperty = GetParentProperty(Property);
71 Возвращает ParentProperty && ParentProperty->IsA(FMapProperty::StaticClass())
```

<a id="sym-883799"></a>

## UE::LevelSnapshots::IsPropertyComponentOrSubobject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/PropertyInfoHelpers.cpp, строка 74 · function

```
bool UE::LevelSnapshots::IsPropertyComponentOrSubobject(const FProperty * Property)
```

Границы Ctags · строки 74–78

```
76 Объявляет — const bool bIsComponentProp = !!(Property->PropertyFlags & (CPF_InstancedReference | CPF_ContainsInstancedReference));
77 Возвращает bIsComponentProp
```

<a id="sym-883800"></a>

## UE::LevelSnapshots::UpdateDecimalComparisionPrecision

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/PropertyInfoHelpers.cpp, строка 80 · function

```
void UE::LevelSnapshots::UpdateDecimalComparisionPrecision(float FloatPrecision,double DoublePrecision)
```

Границы Ctags · строки 80–84

```
82 Записывает в GFloatComparisonPrecision значение FloatPrecision
83 Записывает в GDoubleComparisonPrecision значение DoublePrecision
```

<a id="sym-883801"></a>

## UE::LevelSnapshots::AreNumericPropertiesNearlyEqual

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/PropertyInfoHelpers.cpp, строка 86 · function

```
bool UE::LevelSnapshots::AreNumericPropertiesNearlyEqual(const FNumericProperty * NumericProperty,const void * ValuePtrA,const void * ValuePtrB)
```

Границы Ctags · строки 86–108

```
88 Вызывает check(NumericProperty)
90 Если (const FFloatProperty* FloatProperty = CastField<FFloatProperty>(NumericProperty))
92   Объявляет — const float ValueA = FloatProperty->GetFloatingPointPropertyValue(ValuePtrA);
93   Объявляет — const float ValueB = FloatProperty->GetFloatingPointPropertyValue(ValuePtrB);
94   Возвращает FMath::IsNearlyEqual(ValueA, ValueB, GFloatComparisonPrecision)
97 Если (const FDoubleProperty* DoubleProperty = CastField<FDoubleProperty>(NumericProperty))
99   Объявляет — const double ValueA = DoubleProperty->GetFloatingPointPropertyValue(ValuePtrA);
100   Объявляет — const double ValueB = DoubleProperty->GetFloatingPointPropertyValue(ValuePtrB);
101   Возвращает FMath::IsNearlyEqual(ValueA, ValueB, GDoubleComparisonPrecision)
105 Объявляет — const int64 ValueA = NumericProperty->GetSignedIntPropertyValue(ValuePtrA);
106 Объявляет — const int64 ValueB = NumericProperty->GetSignedIntPropertyValue(ValuePtrB);
107 Возвращает ValueA == ValueB
```

<a id="sym-883802"></a>

## UE::LevelSnapshots::Private::GetDeserializedActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil.h, строка 21 · prototype

```
TOptional<TNonNullPtr<AActor>> UE::LevelSnapshots::Private::GetDeserializedActor(const FSoftObjectPath & OriginalObjectPath,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,UPackage * LocalisationSnapshotPackage,bool bWarnIfNotFound=true)
```

[Разбор связанной реализации](symbols-0884.md#sym-883832)

Комментарий исходника

```
Allocates the actor, if no yet, and initialises it in the snapshot world.
```

<a id="sym-883803"></a>

## UE::LevelSnapshots::Private::GetActorClass

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil.h, строка 24 · prototype

```
TOptional<TNonNullPtr<UClass>> UE::LevelSnapshots::Private::GetActorClass(const FSoftObjectPath & OriginalActorPath,FWorldSnapshotData & WorldData,bool bWarnIfNotFound=true)
```

[Разбор связанной реализации](symbols-0884.md#sym-883833)

Комментарий исходника

```
Gets the actor class from the original actor soft path
```

<a id="sym-883804"></a>

## UE::LevelSnapshots::Private::GetPreallocatedIfCached

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil.h, строка 26 · prototype

```
TOptional<TNonNullPtr<AActor>> UE::LevelSnapshots::Private::GetPreallocatedIfCached(const FSoftObjectPath & OriginalActorPath,const FSnapshotDataCache & Cache)
```

[Разбор связанной реализации](symbols-0884.md#sym-883834)

<a id="sym-883805"></a>

## UE::LevelSnapshots::Private::GetPreallocated

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil.h, строка 29 · prototype

```
TOptional<TNonNullPtr<AActor>> UE::LevelSnapshots::Private::GetPreallocated(const FSoftObjectPath & OriginalActorPath,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,bool bWarnIfNotFound=true)
```

[Разбор связанной реализации](symbols-0884.md#sym-883835)

Комментарий исходника

```
Gets the actor allocated in the snapshot world or allocates it and all of its subobjects.
```

<a id="sym-883806"></a>

## UE::LevelSnapshots::Private::RestoreIntoExistingWorldActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil.h, строка 32 · prototype

```
void UE::LevelSnapshots::Private::RestoreIntoExistingWorldActor(AActor * OriginalActor,FActorSnapshotData & ActorData,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,UPackage * InLocalisationSnapshotPackage,const FPropertySelectionMap & SelectedProperties)
```

[Разбор связанной реализации](symbols-0884.md#sym-883814)

Комментарий исходника

```
Restores selected properties into the actor and its subobjects: the actor existed before the snapshot was applied.
```

<a id="sym-883807"></a>

## UE::LevelSnapshots::Private::RestoreIntoRecreatedEditorWorldActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil.h, строка 35 · prototype

```
void UE::LevelSnapshots::Private::RestoreIntoRecreatedEditorWorldActor(AActor * OriginalActor,FActorSnapshotData & ActorData,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,UPackage * InLocalisationSnapshotPackage,const FPropertySelectionMap & SelectedProperties)
```

[Разбор связанной реализации](symbols-0884.md#sym-883817)

Комментарий исходника

```
Restores all properties into the actor and its subobjects: the actor was recreated as part of the restoration process.
```

<a id="sym-883808"></a>

## UE::LevelSnapshots::Private::Internal::Restore::DeserializeComponents

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_EditorWorld.cpp, строка 31 · function

```
void UE::LevelSnapshots::Private::Internal::Restore::DeserializeComponents(AActor * IntoActor,const FActorSnapshotData & ActorData,FWorldSnapshotData & WorldData,FHandleFoundComponent HandleComponent)
```

AST · строки 31–54

```
38 Цикл — for (auto CompIt = ActorData.ComponentData.CreateConstIterator(); CompIt; ++CompIt)
40   Объявляет — const EComponentCreationMethod CreationMethod = CompIt->Value.CreationMethod;
41   Если (CreationMethod == EComponentCreationMethod::UserConstructionScript)
43     Переходит к следующей итерации — continue;
46   Объявляет — const int32 SubobjectIndex = CompIt->Key;
47   Объявляет — const FSoftObjectPath& OriginalComponentPath = WorldData.SerializedObjectReferences[SubobjectIndex];
48   Если (UActorComponent* ComponentToRestore = UE::LevelSnapshots::Private::FindMatchingComponent(IntoActor, OriginalComponentPath))
50     Объявляет — FSubobjectSnapshotData& SnapshotData = WorldData.Subobjects[SubobjectIndex];
51     Вызывает HandleComponent(SnapshotData, ComponentToRestore)
```

<a id="sym-883809"></a>

## UE::LevelSnapshots::Private::Internal::Restore::DeserializeIntoEditorWorldActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_EditorWorld.cpp, строка 56 · function

```
void UE::LevelSnapshots::Private::Internal::Restore::DeserializeIntoEditorWorldActor(AActor * OriginalActor,FActorSnapshotData & ActorData,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,UPackage * InLocalisationSnapshotPackage,FSerializeActor SerializeActor,FSerializeComponent SerializeComponent)
```

AST с фрагментами · строки 56–116

```
58 Объявляет — const TOptional<TNonNullPtr<AActor>> Deserialized = UE::LevelSnapshots::Private::GetDeserializedActor(OriginalActor, WorldData, Cache, InLocalisationSnapshotPackage);
59 Если (!Deserialized)
61   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Failed to serialize into actor %ls. Skipping...", *OriginalActor->GetName())
62   Завершает вызов без значения
65 Объявляет — const AActor* AttachParentBeforeRestore = OriginalActor->GetAttachParentActor();
66 Вызывает SerializeActor(OriginalActor, Deserialized.GetValue())
67 Ветка препроцессора — #if WITH_EDITOR
68   Вызывает UE_LOGF(LogLevelSnapshots, Verbose, "ActorLabel is \"%ls\" for \"%ls\"", *OriginalActor->GetActorLabel(), *OriginalActor->GetPathName())
71 Объявляет — TInlineComponentArray<UActorComponent*> DeserializedComponents(Deserialized.GetValue());
72 Вызывает Internal::Restore::DeserializeComponents(OriginalActor, ActorData, WorldData, [&SerializeComponent, &DeserializedComponents]( FSubobjectSnapshotData& SerializedCompData, UActorComponent* Comp ) { const FName OriginalCompName = Comp->GetFName(); UActorComponent** DeserializedCompCounterpart = DeserializedComponents.FindByPredicate([OriginalCompName](UActorComponent* Other) { return Other->GetFName() == OriginalCompName; }); UE_CLOGF(!DeserializedCompCounterpart, LogLevelSnapshots, Warning, "Failed to find component called %ls on temp deserialized snapshot actor. Skipping component...", *OriginalCompName.ToString()) if (DeserializedCompCounterpart) { SerializeComponent(SerializedCompData, Comp, *DeserializedCompCounterpart); } } )
93 Объявляет — const AActor* AttachParentAfterRestore = OriginalActor->GetAttachParentActor();
94 Если (AttachParentAfterRestore && AttachParentAfterRestore->IsAttachedTo(OriginalActor))
96   Вызывает AttachParentAfterRestore->GetRootComponent()->DetachFromComponent(FDetachmentTransformRules::KeepRelativeTransform)
101 Вызывает OriginalActor->ReregisterAllComponents()
104 Объявляет — FEditorScriptExecutionGuard AllowConstructionScript;
105 Вызывает OriginalActor->UserConstructionScript()
108 Ветка препроцессора — #if WITH_EDITOR
110   Объявляет — const bool bAttachParentChanged = AttachParentBeforeRestore != AttachParentAfterRestore;
111   Если (bAttachParentChanged)
113     Вызывает GEngine->BroadcastLevelActorAttached(OriginalActor, AttachParentAfterRestore)
```

<a id="sym-883810"></a>

## UE::LevelSnapshots::Private::Internal::Restore::DeserializeIntoEditorWorldActor::__anon64848db80102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_EditorWorld.cpp, строка 77 · function

```
UE::LevelSnapshots::Private::Internal::Restore::DeserializeIntoEditorWorldActor::__anon64848db80102( FSubobjectSnapshotData& SerializedCompData, UActorComponent* Comp )
```

Лямбда AST с фрагментами · строки 77–89

```
73 Захват лямбды — [&SerializeComponent, &DeserializedComponents]
78 Объявляет — const FName OriginalCompName = Comp->GetFName();
79 Объявляет — UActorComponent** DeserializedCompCounterpart = DeserializedComponents.FindByPredicate([OriginalCompName](UActorComponent* Other) { return Other->GetFName() == OriginalCompName; });
84 Вызывает UE_CLOGF(!DeserializedCompCounterpart, LogLevelSnapshots, Warning, "Failed to find component called %ls on temp deserialized snapshot actor. Skipping component...", *OriginalCompName.ToString())
85 Если (DeserializedCompCounterpart)
87   Вызывает SerializeComponent(SerializedCompData, Comp, *DeserializedCompCounterpart)
```

<a id="sym-883811"></a>

## UE::LevelSnapshots::Private::Internal::Restore::DeserializeIntoEditorWorldActor::__anon64848db80102::__anon64848db80202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_EditorWorld.cpp, строка 80 · function

```
UE::LevelSnapshots::Private::Internal::Restore::DeserializeIntoEditorWorldActor::__anon64848db80102::__anon64848db80202(UActorComponent* Other)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [OriginalCompName]
81 Возвращает Other->GetFName() == OriginalCompName
```

<a id="sym-883812"></a>

## UE::LevelSnapshots::Private::Internal::Restore::PreventAttachParentInfiniteRecursion

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_EditorWorld.cpp, строка 118 · function

```
void UE::LevelSnapshots::Private::Internal::Restore::PreventAttachParentInfiniteRecursion(UActorComponent * Original,const FPropertySelection & PropertySelection)
```

AST · строки 118–130

```
120 Объявляет — static const FProperty* AttachParent = USceneComponent::StaticClass()->FindPropertyByName(FName("AttachParent"));
125 Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(Original);
126 Если (Original && PropertySelection.IsPropertySelected(nullptr, AttachParent))
128   Вызывает SceneComponent->DetachFromComponent(FDetachmentTransformRules::KeepRelativeTransform)
```

<a id="sym-883813"></a>

## UE::LevelSnapshots::Private::Internal::Restore::UpdateAttachParentAttachChildren

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_EditorWorld.cpp, строка 132 · function

```
void UE::LevelSnapshots::Private::Internal::Restore::UpdateAttachParentAttachChildren(UActorComponent * Original)
```

AST · строки 132–145

```
135 Объявляет — USceneComponent* Component = Cast<USceneComponent>(Original);
136 Объявляет — const bool bNeedsToUpdateParentAttachChildren = Component && Component->GetAttachParent() && !Component->GetAttachParent()->GetAttachChildren().Contains(Component);
138 Если (bNeedsToUpdateParentAttachChildren)
141   Вызывает Component->UnregisterComponent()
142   Вызывает Component->SetupAttachment(Component->GetAttachParent(), Component->GetAttachSocketName())
```

<a id="sym-883814"></a>

## UE::LevelSnapshots::Private::RestoreIntoExistingWorldActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_EditorWorld.cpp, строка 148 · function

```
void UE::LevelSnapshots::Private::RestoreIntoExistingWorldActor(AActor * OriginalActor,FActorSnapshotData & ActorData,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,UPackage * InLocalisationSnapshotPackage,const FPropertySelectionMap & SelectedProperties)
```

Границы Ctags · строки 148–176

```
150 Вызывает UE_LOGF(LogLevelSnapshots, Verbose, "========== Apply existing %ls ==========", *OriginalActor->GetPathName())
151 Объявляет — const bool bWasRecreated = false;
152 Объявляет — const FApplySnapshotToActorScope NotifyExternalListeners({ OriginalActor, SelectedProperties, bWasRecreated });
154 Вызывает UE::LevelSnapshots::Private::AddAndRemoveComponentsSelectedForRestore(OriginalActor, WorldData, Cache, SelectedProperties, InLocalisationSnapshotPackage)
156 Объявляет — auto DeserializeActor = [&ActorData, &WorldData, &Cache, InLocalisationSnapshotPackage, &SelectedProperties](AActor* OriginalActor, AActor* DeserializedActor) { const FRestoreObjectScope FinishRestore = PreActorRestore_EditorWorld(OriginalActor, ActorData.CustomActorSerializationData, WorldData, Cache, SelectedProperties, InLocalisationSnapshotPackage); if (SelectedProperties.GetObjectSelection(OriginalActor).GetPropertySelection() != nullptr) { FApplySnapshotToEditorArchive::ApplyToExistingEditorWorldObject(ActorData.SerializedActorData, WorldData, Cache, OriginalActor, DeserializedActor, SelectedProperties, ActorData.ClassIndex); } };
164 Объявляет — auto DeserializeComponent = [&WorldData, &Cache, &SelectedProperties, InLocalisationSnapshotPackage](FSubobjectSnapshotData& SerializedCompData, UActorComponent* Original, UActorComponent* Deserialized) { const FRestoreObjectScope FinishRestore = PreSubobjectRestore_EditorWorld(Deserialized, Original, WorldData, Cache, SelectedProperties, InLocalisationSnapshotPackage); const FPropertySelection* ComponentSelectedProperties = SelectedProperties.GetObjectSelection(Original).GetPropertySelection(); if (ComponentSelectedProperties) { Internal::Restore::PreventAttachParentInfiniteRecursion(Original, *ComponentSelectedProperties); FApplySnapshotToEditorArchive::ApplyToExistingEditorWorldObject(SerializedCompData, WorldData, Cache, Original, Deserialized, SelectedProperties, SerializedCompData.ClassIndex); Internal::Restore::UpdateAttachParentAttachChildren(Original); }; };
175 Вызывает Internal::Restore::DeserializeIntoEditorWorldActor(OriginalActor, ActorData, WorldData, Cache, InLocalisationSnapshotPackage, DeserializeActor, DeserializeComponent)
```

<a id="sym-883815"></a>

## UE::LevelSnapshots::Private::RestoreIntoExistingWorldActor::__anon64848db80302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_EditorWorld.cpp, строка 157 · function

```
UE::LevelSnapshots::Private::RestoreIntoExistingWorldActor::__anon64848db80302(AActor* OriginalActor, AActor* DeserializedActor)
```

Лямбда AST · строки 157–163

```
156 Захват лямбды — [&ActorData, &WorldData, &Cache, InLocalisationSnapshotPackage, &SelectedProperties]
158 Объявляет — const FRestoreObjectScope FinishRestore = PreActorRestore_EditorWorld(OriginalActor, ActorData.CustomActorSerializationData, WorldData, Cache, SelectedProperties, InLocalisationSnapshotPackage);
159 Если (SelectedProperties.GetObjectSelection(OriginalActor).GetPropertySelection() != nullptr)
161   Вызывает FApplySnapshotToEditorArchive::ApplyToExistingEditorWorldObject(ActorData.SerializedActorData, WorldData, Cache, OriginalActor, DeserializedActor, SelectedProperties, ActorData.ClassIndex)
```

<a id="sym-883816"></a>

## UE::LevelSnapshots::Private::RestoreIntoExistingWorldActor::__anon64848db80402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_EditorWorld.cpp, строка 165 · function

```
UE::LevelSnapshots::Private::RestoreIntoExistingWorldActor::__anon64848db80402(FSubobjectSnapshotData& SerializedCompData, UActorComponent* Original, UActorComponent* Deserialized)
```

Лямбда AST · строки 165–174

```
164 Захват лямбды — [&WorldData, &Cache, &SelectedProperties, InLocalisationSnapshotPackage]
166 Объявляет — const FRestoreObjectScope FinishRestore = PreSubobjectRestore_EditorWorld(Deserialized, Original, WorldData, Cache, SelectedProperties, InLocalisationSnapshotPackage);
167 Объявляет — const FPropertySelection* ComponentSelectedProperties = SelectedProperties.GetObjectSelection(Original).GetPropertySelection();
168 Если (ComponentSelectedProperties)
170   Вызывает Internal::Restore::PreventAttachParentInfiniteRecursion(Original, *ComponentSelectedProperties)
171   Вызывает FApplySnapshotToEditorArchive::ApplyToExistingEditorWorldObject(SerializedCompData, WorldData, Cache, Original, Deserialized, SelectedProperties, SerializedCompData.ClassIndex)
172   Вызывает Internal::Restore::UpdateAttachParentAttachChildren(Original)
173 Операция — ;
```

<a id="sym-883817"></a>

## UE::LevelSnapshots::Private::RestoreIntoRecreatedEditorWorldActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_EditorWorld.cpp, строка 178 · function

```
void UE::LevelSnapshots::Private::RestoreIntoRecreatedEditorWorldActor(AActor * OriginalActor,FActorSnapshotData & ActorData,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,UPackage * InLocalisationSnapshotPackage,const FPropertySelectionMap & SelectedProperties)
```

Границы Ctags · строки 178–204

```
180 Вызывает UE_LOGF(LogLevelSnapshots, Verbose, "========== Apply recreated %ls ==========", *OriginalActor->GetPathName())
181 Объявляет — const bool bWasRecreated = true;
182 Объявляет — const FApplySnapshotToActorScope NotifyExternalListeners({ OriginalActor, SelectedProperties, bWasRecreated });
184 Вызывает AllocateMissingComponentsForRecreatedActor(OriginalActor, WorldData, Cache)
186 Объявляет — auto DeserializeActor = [&ActorData, &WorldData, &Cache, InLocalisationSnapshotPackage, &SelectedProperties](AActor* OriginalActor, AActor* DeserializedActor) { const FRestoreObjectScope FinishRestore = PreActorRestore_EditorWorld(OriginalActor, ActorData.CustomActorSerializationData, WorldData, Cache, SelectedProperties, InLocalisationSnapshotPackage); FApplySnapshotToEditorArchive::ApplyToEditorWorldObjectRecreatedWithArchetype(ActorData.SerializedActorData, WorldData, Cache, OriginalActor, SelectedProperties); };
191 Объявляет — auto DeserializeComponent = [&WorldData, &Cache, &SelectedProperties, InLocalisationSnapshotPackage](FSubobjectSnapshotData& SerializedCompData, UActorComponent* Original, UActorComponent* Deserialized) { const FRestoreObjectScope FinishRestore = PreSubobjectRestore_EditorWorld(Deserialized, Original, WorldData, Cache, SelectedProperties, InLocalisationSnapshotPackage); // Components are not recreated with any archetype -> they must go through the full serialization process FApplySnapshotToEditorArchive::ApplyToEditorWorldObjectRecreatedWithoutArchetype(SerializedCompData, WorldData, Cache, Original, SelectedProperties, SerializedCompData.ClassIndex); Internal::Restore::UpdateAttachParentAttachChildren(Original); };
198 Вызывает Internal::Restore::DeserializeIntoEditorWorldActor(OriginalActor, ActorData, WorldData, Cache, InLocalisationSnapshotPackage, DeserializeActor, DeserializeComponent)
200 Ветка препроцессора — #if WITH_EDITOR
202   Вызывает OriginalActor->InvalidateLightingCacheDetailed(false)
```

<a id="sym-883818"></a>

## UE::LevelSnapshots::Private::RestoreIntoRecreatedEditorWorldActor::__anon64848db80502

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_EditorWorld.cpp, строка 187 · function

```
UE::LevelSnapshots::Private::RestoreIntoRecreatedEditorWorldActor::__anon64848db80502(AActor* OriginalActor, AActor* DeserializedActor)
```

Лямбда AST · строки 187–190

```
186 Захват лямбды — [&ActorData, &WorldData, &Cache, InLocalisationSnapshotPackage, &SelectedProperties]
188 Объявляет — const FRestoreObjectScope FinishRestore = PreActorRestore_EditorWorld(OriginalActor, ActorData.CustomActorSerializationData, WorldData, Cache, SelectedProperties, InLocalisationSnapshotPackage);
189 Вызывает FApplySnapshotToEditorArchive::ApplyToEditorWorldObjectRecreatedWithArchetype(ActorData.SerializedActorData, WorldData, Cache, OriginalActor, SelectedProperties)
```

<a id="sym-883819"></a>

## UE::LevelSnapshots::Private::RestoreIntoRecreatedEditorWorldActor::__anon64848db80602

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_EditorWorld.cpp, строка 192 · function

```
UE::LevelSnapshots::Private::RestoreIntoRecreatedEditorWorldActor::__anon64848db80602(FSubobjectSnapshotData& SerializedCompData, UActorComponent* Original, UActorComponent* Deserialized)
```

Лямбда AST · строки 192–197

```
191 Захват лямбды — [&WorldData, &Cache, &SelectedProperties, InLocalisationSnapshotPackage]
193 Объявляет — const FRestoreObjectScope FinishRestore = PreSubobjectRestore_EditorWorld(Deserialized, Original, WorldData, Cache, SelectedProperties, InLocalisationSnapshotPackage);
195 Вызывает FApplySnapshotToEditorArchive::ApplyToEditorWorldObjectRecreatedWithoutArchetype(SerializedCompData, WorldData, Cache, Original, SelectedProperties, SerializedCompData.ClassIndex)
196 Вызывает Internal::Restore::UpdateAttachParentAttachChildren(Original)
```

<a id="sym-883820"></a>

## UE::LevelSnapshots::Private::Internal::PostSerializeSnapshotActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_TransientWorld.cpp, строка 34 · function

```
void UE::LevelSnapshots::Private::Internal::PostSerializeSnapshotActor(AActor * SnapshotActor,const FSoftObjectPath & OriginalActorPath,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,UPackage * InLocalisationSnapshotPackage)
```

AST · строки 34–118

```
36 Операция — struct Local { static void RecreateRootComponentIfInstanced(AActor* OriginalActor, AActor* SnapshotActor) { USceneComponent* OriginalRoot = OriginalActor->GetRootComponent(); const bool bSnapshotIsMissingRoot = SnapshotActor->GetRootComponent() == nullptr; // Some actors, e.g. exact instances of AActor, have no components and the editor creates an instanced root component const bool bSnapshotWasSavedWithoutRootComponentData = OriginalRoot && OriginalRoot->CreationMethod == EComponentCreationMethod::Instance; if (bSnapshotIsMissingRoot && bSnapshotWasSavedWithoutRootComponentData) { USceneComponent* SnapshotRoot = DuplicateObject<USceneComponent>(OriginalRoot, SnapshotActor, OriginalRoot->GetFName()); UE_CLOGF(SnapshotRoot == nullptr, LogLevelSnapshots, Warning, "Failed to recreate instanced root component for %ls's snapshot counterpart", *OriginalActor->GetPathName()); if (SnapshotRoot) { SnapshotActor->SetRootComponent( SnapshotRoot ); } } } static void HandleAttachParentNotSaved(AActor* OriginalActor, AActor* SnapshotActor, FWorldSnapshotData& WorldData, FSnapshotDataCache& Cache, UPackage* InLocalisationSnapshotPackage) { USceneComponent* RootComponent = OriginalActor->GetRootComponent(); // WorldSettings does not have a root component... if (!RootComponent) { return; } USceneComponent* WorldAttachParent = RootComponent->GetAttachParent(); if (!WorldAttachParent) { return; } // We're covering the case of when the attach parent was not saved... if the current attach parent was not saved... we'll create our own warning constexpr bool bWarnIfNotFound = false; const TOptional<TNonNullPtr<AActor>> SnapshotAttachParent = GetDeserializedActor(WorldAttachParent->GetOwner(), WorldData, Cache, InLocalisationSnapshotPackage, bWarnIfNotFound); if (!SnapshotAttachParent) { UE_LOGF(LogLevelSnapshots, Warning, "Actor %ls had no attach parent saved. Its current attach parent %ls was added after the snapshot was added so we when this actor is restored, we'll fallback to unparenting it.", *OriginalActor->GetPathName(), *WorldAttachParent->GetOwner()->GetPathName()); return; } const TInlineComponentArray<USceneComponent*> ComponentArray(SnapshotAttachParent.GetValue()); USceneComponent* const* SnapshotAttachComponent = ComponentArray.FindByPredicate([WorldAttachParent](USceneComponent* Comp) { return Comp->GetFName() == WorldAttachParent->GetFName(); }); if (SnapshotAttachComponent) { SnapshotActor->AttachToComponent( *SnapshotAttachComponent, // Do not change property values: anything other than KeepRelativeTransform will recompute FAttachmentTransformRules::KeepRelativeTransform, RootComponent->GetAttachSocketName() ); } else { UE_LOGF(LogLevelSnapshots, Warning, "Failed to fix up AttachParent for %ls's snapshot counterpart", *OriginalActor->GetPathName()); } } }
107 Объявляет — const int32 SavedVersion = WorldData.SnapshotVersionInfo.GetSnapshotCustomVersion();
108 Объявляет — AActor* OriginalActor = Cast<AActor>(OriginalActorPath.ResolveObject());
111 Если (SavedVersion < FSnapshotCustomVersion::SubobjectSupport && OriginalActor)
114   Вызывает Local::RecreateRootComponentIfInstanced(OriginalActor, SnapshotActor)
116   Вызывает Local::HandleAttachParentNotSaved(OriginalActor, SnapshotActor, WorldData, Cache, InLocalisationSnapshotPackage)
```

<a id="sym-883821"></a>

## UE::LevelSnapshots::Private::Internal::PostSerializeSnapshotActor::Local::RecreateRootComponentIfInstanced

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_TransientWorld.cpp, строка 38 · function

```
void UE::LevelSnapshots::Private::Internal::PostSerializeSnapshotActor::Local::RecreateRootComponentIfInstanced(AActor * OriginalActor,AActor * SnapshotActor)
```

AST · строки 38–56

```
40 Объявляет — USceneComponent* OriginalRoot = OriginalActor->GetRootComponent();
42 Объявляет — const bool bSnapshotIsMissingRoot = SnapshotActor->GetRootComponent() == nullptr;
44 Объявляет — const bool bSnapshotWasSavedWithoutRootComponentData = OriginalRoot && OriginalRoot->CreationMethod == EComponentCreationMethod::Instance;
45 Если (bSnapshotIsMissingRoot && bSnapshotWasSavedWithoutRootComponentData)
47   Объявляет — USceneComponent* SnapshotRoot = DuplicateObject<USceneComponent>(OriginalRoot, SnapshotActor, OriginalRoot->GetFName());
48   Вызывает UE_CLOGF(SnapshotRoot == nullptr, LogLevelSnapshots, Warning, "Failed to recreate instanced root component for %ls's snapshot counterpart", *OriginalActor->GetPathName())
49   Если (SnapshotRoot)
51     Вызывает SnapshotActor->SetRootComponent( SnapshotRoot )
```

<a id="sym-883822"></a>

## UE::LevelSnapshots::Private::Internal::PostSerializeSnapshotActor::Local::HandleAttachParentNotSaved

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_TransientWorld.cpp, строка 58 · function

```
void UE::LevelSnapshots::Private::Internal::PostSerializeSnapshotActor::Local::HandleAttachParentNotSaved(AActor * OriginalActor,AActor * SnapshotActor,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,UPackage * InLocalisationSnapshotPackage)
```

AST · строки 58–104

```
60 Объявляет — USceneComponent* RootComponent = OriginalActor->GetRootComponent();
62 Если (!RootComponent)
64   Завершает вызов без значения
67 Объявляет — USceneComponent* WorldAttachParent = RootComponent->GetAttachParent();
68 Если (!WorldAttachParent)
70   Завершает вызов без значения
74 Объявляет — constexpr bool bWarnIfNotFound = false;
75 Объявляет — const TOptional<TNonNullPtr<AActor>> SnapshotAttachParent = GetDeserializedActor(WorldAttachParent->GetOwner(), WorldData, Cache, InLocalisationSnapshotPackage, bWarnIfNotFound);
76 Если (!SnapshotAttachParent)
78   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Actor %ls had no attach parent saved. Its current attach parent %ls was added after the snapshot was added so we when this actor is restored, we'll fallback to unparenting it.", *OriginalActor->GetPathName(), *WorldAttachParent->GetOwner()->GetPathName())
82   Завершает вызов без значения
85 Объявляет — const TInlineComponentArray<USceneComponent*> ComponentArray(SnapshotAttachParent.GetValue());
86 Объявляет — USceneComponent* const* SnapshotAttachComponent = ComponentArray.FindByPredicate([WorldAttachParent](USceneComponent* Comp) { return Comp->GetFName() == WorldAttachParent->GetFName(); });
91 Если (SnapshotAttachComponent)
93   Вызывает SnapshotActor->AttachToComponent( *SnapshotAttachComponent, // Do not change property values: anything other than KeepRelativeTransform will recompute FAttachmentTransformRules::KeepRelativeTransform, RootComponent->GetAttachSocketName() )
100 Иначе
102   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Failed to fix up AttachParent for %ls's snapshot counterpart", *OriginalActor->GetPathName())
```

<a id="sym-883823"></a>

## UE::LevelSnapshots::Private::Internal::PostSerializeSnapshotActor::Local::HandleAttachParentNotSaved::__anoncb65d4e90102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_TransientWorld.cpp, строка 87 · function

```
UE::LevelSnapshots::Private::Internal::PostSerializeSnapshotActor::Local::HandleAttachParentNotSaved::__anoncb65d4e90102(USceneComponent* Comp)
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — [WorldAttachParent]
88 Возвращает Comp->GetFName() == WorldAttachParent->GetFName()
```

<a id="sym-883824"></a>

## UE::LevelSnapshots::Private::Internal::DeserializeComponents

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_TransientWorld.cpp, строка 122 · function

```
void UE::LevelSnapshots::Private::Internal::DeserializeComponents(const FActorSnapshotData & ActorData,AActor * IntoActor,FWorldSnapshotData & WorldData,FHandleFoundComponent HandleComponent)
```

AST · строки 122–145

```
129 Цикл — for (auto CompIt = ActorData.ComponentData.CreateConstIterator(); CompIt; ++CompIt)
131   Объявляет — const EComponentCreationMethod CreationMethod = CompIt->Value.CreationMethod;
132   Если (CreationMethod == EComponentCreationMethod::UserConstructionScript)
134     Переходит к следующей итерации — continue;
137   Объявляет — const int32 SubobjectIndex = CompIt->Key;
138   Объявляет — const FSoftObjectPath& OriginalComponentPath = WorldData.SerializedObjectReferences[SubobjectIndex];
139   Если (UActorComponent* ComponentToRestore = FindMatchingComponent(IntoActor, OriginalComponentPath))
141     Объявляет — FSubobjectSnapshotData& SnapshotData = WorldData.Subobjects[SubobjectIndex];
142     Вызывает HandleComponent(SnapshotData, ComponentToRestore, OriginalComponentPath, WorldData)
```

<a id="sym-883825"></a>

## UE::LevelSnapshots::Private::Internal::DeserializeSubobjectsForSnapshotActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_TransientWorld.cpp, строка 147 · function

```
void UE::LevelSnapshots::Private::Internal::DeserializeSubobjectsForSnapshotActor(const FActorSnapshotData & ActorData,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,const FProcessObjectDependency & ProcessObjectDependency,UPackage * InLocalisationSnapshotPackage)
```

AST · строки 147–167

```
149 Перебор — for (const int32 SubobjectIndex : ActorData.OwnedSubobjects)
151   Вызывает check(!ActorData.ComponentData.Contains(SubobjectIndex))
153   Объявляет — FString LocalisationNamespace;
154   Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
155     Записывает в LocalisationNamespace значение TextNamespaceUtil::EnsurePackageNamespace(InLocalisationSnapshotPackage)
159   Вызывает ResolveObjectDependencyForSnapshotWorld( WorldData, Cache, SubobjectIndex, ProcessObjectDependency, LocalisationNamespace )
```

<a id="sym-883826"></a>

## UE::LevelSnapshots::Private::Internal::DeserializeIntoTransient

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_TransientWorld.cpp, строка 169 · function

```
void UE::LevelSnapshots::Private::Internal::DeserializeIntoTransient(FSubobjectSnapshotData & SerializedComponentData,UActorComponent * ComponentToDeserializeInto,FWorldSnapshotData & WorldData,const FProcessObjectDependency & ProcessObjectDependency,FSnapshotDataCache & Cache,UPackage * InLocalisationSnapshotPackage)
```

AST · строки 169–198

```
177 Если (ComponentToDeserializeInto->CreationMethod == EComponentCreationMethod::UserConstructionScript)
179   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Components created dynamically in the construction script are not supported (%ls). Skipping...", *ComponentToDeserializeInto->GetPathName())
180   Завершает вызов без значения
194 Объявляет — const FSubobjectArchetypeFallbackInfo Fallback{ ComponentToDeserializeInto->GetOuter(), ComponentToDeserializeInto->GetFName(), SerializedComponentData.GetObjectFlags() };
195 Вызывает SerializeClassDefaultsIntoSubobject(ComponentToDeserializeInto, WorldData, SerializedComponentData.ClassIndex, Cache, Fallback)
197 Вызывает FLoadSnapshotObjectArchive::ApplyToSnapshotWorldObject(SerializedComponentData, WorldData, Cache, ComponentToDeserializeInto, ProcessObjectDependency, InLocalisationSnapshotPackage)
```

<a id="sym-883827"></a>

## UE::LevelSnapshots::Private::Internal::GetDeserialized

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_TransientWorld.cpp, строка 200 · function

```
TOptional<TNonNullPtr<AActor>> UE::LevelSnapshots::Private::Internal::GetDeserialized(const FSoftObjectPath & OriginalActorPath,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,UPackage * InLocalisationSnapshotPackage,bool bWarnIfNotFound)
```

AST · строки 200–260

```
202 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(GetDeserialized)
203 Вызывает UE_LOGF(LogLevelSnapshots, Verbose, "========== Get Deserialized %ls ==========", *OriginalActorPath.ToString())
205 Объявляет — const TOptional<TNonNullPtr<AActor>> Preallocated = GetPreallocated(OriginalActorPath, WorldData, Cache, bWarnIfNotFound);
206 Если (!Preallocated)
208   Возвращает {}
211 Объявляет — FActorSnapshotCache& ActorCache = Cache.ActorCache.FindOrAdd(OriginalActorPath);
212 Записывает в ActorCache.bReceivedSerialisation значение true
214 Объявляет — FActorSnapshotData& ActorData = WorldData.ActorData[OriginalActorPath];
215 Объявляет — const auto ProcessObjectDependency = [&Cache, &WorldData, &OriginalActorPath](int32 OriginalObjectDependency) { check(WorldData.SerializedObjectReferences.IsValidIndex(OriginalObjectDependency)); // This look-up must be done every time because FSnapshotDataCache::ActorCache may have been reallocated FActorSnapshotCache& ActorCache = Cache.ActorCache.FindOrAdd(OriginalActorPath); ActorCache.ObjectDependencies.Add(OriginalObjectDependency); };
224 Объявляет — AActor* PreallocatedActor = Preallocated.GetValue();
226 Объявляет — const FRestoreObjectScope FinishRestore = PreActorRestore_SnapshotWorld(PreallocatedActor, ActorData.CustomActorSerializationData, WorldData, Cache, ProcessObjectDependency, InLocalisationSnapshotPackage);
228 Вызывает SerializeClassDefaultsIntoActor(PreallocatedActor, WorldData, ActorData.ClassIndex, Cache)
229 Вызывает FLoadSnapshotObjectArchive::ApplyToSnapshotWorldObject(ActorData.SerializedActorData, WorldData, Cache, PreallocatedActor, ProcessObjectDependency, InLocalisationSnapshotPackage)
230 Ветка препроцессора — #if WITH_EDITOR
231   Вызывает UE_LOGF(LogLevelSnapshots, Verbose, "ActorLabel is \"%ls\" for \"%ls\" (editor object path \"%ls\")", *PreallocatedActor->GetActorLabel(), *PreallocatedActor->GetPathName(), *OriginalActorPath.ToString())
235 Вызывает DeserializeComponents(ActorData, PreallocatedActor, WorldData, [&WorldData, &ProcessObjectDependency, &Cache, InLocalisationSnapshotPackage]( FSubobjectSnapshotData& SerializedCompData, UActorComponent* Comp, const FSoftObjectPath& OriginalComponentPath, FWorldSnapshotData& SharedData) { FSubobjectSnapshotCache& SubobjectCache = Cache.SubobjectCache.FindOrAdd(OriginalComponentPath); SubobjectCache.SnapshotObject = Comp; const FRestoreObjectScope FinishRestore = PreSubobjectRestore_SnapshotWorld(Comp, OriginalComponentPath, WorldData, Cache , ProcessObjectDependency, InLocalisationSnapshotPackage); DeserializeIntoTransient(SerializedCompData, Comp, SharedData, ProcessObjectDependency, Cache, InLocalisationSnapshotPackage); } )
250 Вызывает DeserializeSubobjectsForSnapshotActor(ActorData, WorldData, Cache, ProcessObjectDependency, InLocalisationSnapshotPackage)
251 Вызывает PostSerializeSnapshotActor(PreallocatedActor, OriginalActorPath, WorldData, Cache, InLocalisationSnapshotPackage)
252 Вызывает PreallocatedActor->UpdateComponentTransforms()
255 Объявляет — FEditorScriptExecutionGuard AllowConstructionScript;
256 Вызывает PreallocatedActor->UserConstructionScript()
259 Возвращает Preallocated
```

<a id="sym-883828"></a>

## UE::LevelSnapshots::Private::Internal::GetDeserialized::__anoncb65d4e90202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_TransientWorld.cpp, строка 216 · function

```
UE::LevelSnapshots::Private::Internal::GetDeserialized::__anoncb65d4e90202(int32 OriginalObjectDependency)
```

Лямбда AST · строки 216–222

```
215 Захват лямбды — [&Cache, &WorldData, &OriginalActorPath]
217 Вызывает check(WorldData.SerializedObjectReferences.IsValidIndex(OriginalObjectDependency))
220 Объявляет — FActorSnapshotCache& ActorCache = Cache.ActorCache.FindOrAdd(OriginalActorPath);
221 Вызывает ActorCache.ObjectDependencies.Add(OriginalObjectDependency)
```

<a id="sym-883829"></a>

## UE::LevelSnapshots::Private::Internal::GetDeserialized::__anoncb65d4e90302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_TransientWorld.cpp, строка 241 · function

```
UE::LevelSnapshots::Private::Internal::GetDeserialized::__anoncb65d4e90302( FSubobjectSnapshotData& SerializedCompData, UActorComponent* Comp, const FSoftObjectPath& OriginalComponentPath, FWorldSnapshotData& SharedData)
```

Лямбда AST · строки 241–247

```
236 Захват лямбды — [&WorldData, &ProcessObjectDependency, &Cache, InLocalisationSnapshotPackage]
242 Объявляет — FSubobjectSnapshotCache& SubobjectCache = Cache.SubobjectCache.FindOrAdd(OriginalComponentPath);
243 Записывает в SubobjectCache.SnapshotObject значение Comp
245 Объявляет — const FRestoreObjectScope FinishRestore = PreSubobjectRestore_SnapshotWorld(Comp, OriginalComponentPath, WorldData, Cache , ProcessObjectDependency, InLocalisationSnapshotPackage);
246 Вызывает DeserializeIntoTransient(SerializedCompData, Comp, SharedData, ProcessObjectDependency, Cache, InLocalisationSnapshotPackage)
```

<a id="sym-883830"></a>

## UE::LevelSnapshots::Private::Internal::ConditionallyRerunConstructionScript

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_TransientWorld.cpp, строка 262 · function

```
void UE::LevelSnapshots::Private::Internal::ConditionallyRerunConstructionScript(AActor * RequiredActor,const TArray<int32> & OriginalObjectDependencies,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,UPackage * LocalisationSnapshotPackage)
```

AST · строки 262–286

```
264 Если (!RequiredActor)
266   Завершает вызов без значения
269 Объявляет — bool bHadActorDependencies = false;
270 Перебор — for (const int32 OriginalObjectIndex : OriginalObjectDependencies)
272   Объявляет — const FSoftObjectPath& ObjectPath = WorldData.SerializedObjectReferences[OriginalObjectIndex];
273   Если (WorldData.ActorData.Contains(ObjectPath))
275     Вызывает GetDeserializedActor(ObjectPath, WorldData, Cache, LocalisationSnapshotPackage)
276     Записывает в bHadActorDependencies значение true
280 Если (bHadActorDependencies && ensure(RequiredActor))
283   Объявляет — FEditorScriptExecutionGuard AllowConstructionScript;
284   Вызывает RequiredActor->UserConstructionScript()
```

<a id="sym-883831"></a>

## UE::LevelSnapshots::Private::Internal::DetermineMostSuitableLevel

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_TransientWorld.cpp, строка 288 · function

```
ULevel * UE::LevelSnapshots::Private::Internal::DetermineMostSuitableLevel(const FSoftObjectPath & ActorPath,const FWorldSnapshotData & WorldData)
```

AST · строки 288–299

```
290 Объявляет — const FName LevelName = *ExtractPathWithoutSubobjects(ActorPath).GetAssetName();
291 Перебор — for (const UWorld* SublevelWorld : WorldData.SnapshotSublevels)
293   Если (SublevelWorld->GetFName() == LevelName)
295     Возвращает SublevelWorld->PersistentLevel
298 Возвращает WorldData.SnapshotWorld->PersistentLevel
```

<a id="sym-883832"></a>

## UE::LevelSnapshots::Private::GetDeserializedActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_TransientWorld.cpp, строка 302 · function

```
TOptional<TNonNullPtr<AActor>> UE::LevelSnapshots::Private::GetDeserializedActor(const FSoftObjectPath & OriginalObjectPath,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,UPackage * LocalisationSnapshotPackage,bool bWarnIfNotFound)
```

Границы Ctags · строки 302–318

```
306 Объявляет — const FActorSnapshotCache& CacheBeforeDeserialize = Cache.ActorCache.FindOrAdd(OriginalObjectPath);
307 Если (CacheBeforeDeserialize.bReceivedSerialisation && CacheBeforeDeserialize.CachedSnapshotActor.IsValid())
309   Возвращает { CacheBeforeDeserialize.CachedSnapshotActor.Get() }
313 Объявляет — const TOptional<TNonNullPtr<AActor>> Result = Internal::GetDeserialized(OriginalObjectPath, WorldData, Cache, LocalisationSnapshotPackage, bWarnIfNotFound);
315 Объявляет — const FActorSnapshotCache& CacheAfterDeserialize = Cache.ActorCache.FindOrAdd(OriginalObjectPath);
316 Вызывает Internal::ConditionallyRerunConstructionScript(GetRawPointerOrNull(Result), CacheAfterDeserialize.ObjectDependencies, WorldData, Cache, LocalisationSnapshotPackage)
317 Возвращает Result
```

<a id="sym-883833"></a>

## UE::LevelSnapshots::Private::GetActorClass

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_TransientWorld.cpp, строка 320 · function

```
TOptional<TNonNullPtr<UClass>> UE::LevelSnapshots::Private::GetActorClass(const FSoftObjectPath & OriginalActorPath,FWorldSnapshotData & WorldData,bool bWarnIfNotFound)
```

Границы Ctags · строки 320–340

```
322 Объявляет — const FActorSnapshotData* ActorData = WorldData.ActorData.Find(OriginalActorPath);
324 Если (!ActorData)
326   Вызывает UE_CLOGF(bWarnIfNotFound, LogLevelSnapshots, Warning, "Failed to get the UClass for actor %ls due to missing data", *OriginalActorPath.ToString())
327   Возвращает {}
330 Объявляет — const FSoftClassPath ClassPath = GetClass(*ActorData, WorldData);
331 Объявляет — UClass* ActorClass = ClassPath.TryLoadClass<AActor>();
333 Если (!ActorClass)
335   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Failed to load the UClass for actor %ls.", *OriginalActorPath.ToString())
336   Возвращает {}
339 Возвращает TOptional<TNonNullPtr<UClass>>(ActorClass)
```

<a id="sym-883834"></a>

## UE::LevelSnapshots::Private::GetPreallocatedIfCached

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_TransientWorld.cpp, строка 342 · function

```
TOptional<TNonNullPtr<AActor>> UE::LevelSnapshots::Private::GetPreallocatedIfCached(const FSoftObjectPath & OriginalActorPath,const FSnapshotDataCache & Cache)
```

Границы Ctags · строки 342–349

```
344 Если (const FActorSnapshotCache* ActorCache = Cache.ActorCache.Find(OriginalActorPath))
346   Возвращает ActorCache->CachedSnapshotActor.IsValid() ? TOptional<TNonNullPtr<AActor>>(ActorCache->CachedSnapshotActor.Get()) : TOptional<TNonNullPtr<AActor>>()
348 Возвращает {}
```

<a id="sym-883835"></a>

## UE::LevelSnapshots::Private::GetPreallocated

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Actor/ActorUtil_TransientWorld.cpp, строка 351 · function

```
TOptional<TNonNullPtr<AActor>> UE::LevelSnapshots::Private::GetPreallocated(const FSoftObjectPath & OriginalActorPath,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,bool bWarnIfNotFound)
```

Границы Ctags · строки 351–397

```
353 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(GetPreallocated)
354 Объявляет — FActorSnapshotCache& ActorCache = Cache.ActorCache.FindOrAdd(OriginalActorPath);
355 Если (!ActorCache.CachedSnapshotActor.IsValid())
357   Объявляет — UWorld* SnapshotWorld = WorldData.SnapshotWorld->GetWorld();
358   Объявляет — const FActorSnapshotData* ActorData = WorldData.ActorData.Find(OriginalActorPath);
359   Если (!ActorData)
361     Вызывает UE_CLOGF(bWarnIfNotFound, LogLevelSnapshots, Warning, "Failed to allocate %ls due to missing data", *OriginalActorPath.ToString())
362     Возвращает {}
365   Объявляет — const FSoftClassPath ClassPath = GetClass(*ActorData, WorldData);
366   Объявляет — UClass* ActorClass = ClassPath.TryLoadClass<AActor>();
367   Если (!ActorClass)
369     Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Failed to allocate %ls due to missing class.", *OriginalActorPath.ToString())
370     Возвращает {}
373   Объявляет — FActorSpawnParameters SpawnParams;
374   Записывает в SpawnParams.NameMode значение FActorSpawnParameters::ESpawnActorNameMode::Requested
375   Записывает в SpawnParams.OverrideLevel значение Internal::DetermineMostSuitableLevel(OriginalActorPath, WorldData)
376   Объявляет — const FName ActorName = *ExtractLastSubobjectName(OriginalActorPath);
378   Записывает в SpawnParams.Name значение FindObjectFast<UObject>(SpawnParams.OverrideLevel, ActorName) ? MakeUniqueObjectName(SpawnParams.OverrideLevel, ActorClass, ActorName) : ActorName
381   Записывает в SpawnParams.bNoFail значение true
382   Записывает в ActorCache.CachedSnapshotActor значение SnapshotWorld->SpawnActor<AActor>(ActorClass, SpawnParams)
384   Объявляет — const bool bSpawnWasSuccess = ActorCache.CachedSnapshotActor.IsValid();
385   Вызывает UE_CLOGF(!bSpawnWasSuccess, LogLevelSnapshots, Error, "Failed to allocate %ls due to missing class.", *OriginalActorPath.ToString())
386   Если (ensure(bSpawnWasSuccess))
388     Ветка препроцессора — #if WITH_EDITOR
390       Вызывает ActorCache.CachedSnapshotActor->SetIsTemporarilyHiddenInEditor(true)
392     Вызывает AllocateMissingComponentsForSnapshotActor(ActorCache.CachedSnapshotActor.Get(), OriginalActorPath, WorldData, Cache)
396 Возвращает ActorCache.CachedSnapshotActor.IsValid() ? TOptional<TNonNullPtr<AActor>>(ActorCache.CachedSnapshotActor.Get()) : TOptional<TNonNullPtr<AActor>>()
```

<a id="sym-883836"></a>

## UE::LevelSnapshots::Private::TBaseComponentRestorer::This

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/BaseComponentRestorer.h, строка 34 · function

```
const TDerived * UE::LevelSnapshots::Private::TBaseComponentRestorer::This() const
```

AST · строки 34–34

```
34 Возвращает static_cast<const TDerived*>(this)
```

<a id="sym-883837"></a>

## UE::LevelSnapshots::Private::TBaseComponentRestorer::TBaseComponentRestorer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/BaseComponentRestorer.h, строка 37 · function

```
UE::LevelSnapshots::Private::TBaseComponentRestorer::TBaseComponentRestorer(AActor * ActorToRestore,const FSoftObjectPath & OriginalActorPath,FWorldSnapshotData & WorldData)
```

AST · строки 37–42

```
38 Инициализирует — : ActorToRestore(ActorToRestore) , OriginalActorPath(OriginalActorPath) , SnapshotData(WorldData.ActorData[OriginalActorPath]) , WorldData(WorldData)
42 Пустое тело функции.
```

<a id="sym-883838"></a>

## UE::LevelSnapshots::Private::TBaseComponentRestorer::RecreateSavedComponents

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/BaseComponentRestorer.h, строка 45 · function

```
void UE::LevelSnapshots::Private::TBaseComponentRestorer::RecreateSavedComponents() const
```

AST · строки 45–57

```
47 Цикл — for (auto CompIt = SnapshotData.ComponentData.CreateConstIterator(); CompIt; ++CompIt)
49   Объявляет — const int32 ReferenceIndex = CompIt->Key;
50   Объявляет — FSubobjectSnapshotData* SubobjectData = WorldData.Subobjects.Find(ReferenceIndex);
51   Если (ensure(SubobjectData))
53     Объявляет — const FSoftObjectPath& ComponentPath = WorldData.SerializedObjectReferences[ReferenceIndex];
54     Вызывает FindOrAllocateComponentInternal(ComponentPath, *SubobjectData, CompIt->Value)
```

<a id="sym-883839"></a>

## UE::LevelSnapshots::Private::TBaseComponentRestorer::GetActorToRestore

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/BaseComponentRestorer.h, строка 61 · function

```
AActor * UE::LevelSnapshots::Private::TBaseComponentRestorer::GetActorToRestore() const
```

AST · строки 61–61

```
61 Возвращает ActorToRestore
```

<a id="sym-883840"></a>

## UE::LevelSnapshots::Private::TBaseComponentRestorer::GetOriginalActorPath

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/BaseComponentRestorer.h, строка 62 · function

```
const FSoftObjectPath & UE::LevelSnapshots::Private::TBaseComponentRestorer::GetOriginalActorPath() const
```

Границы Ctags · строки 62–62

```
62 Возвращает OriginalActorPath
```

<a id="sym-883841"></a>

## UE::LevelSnapshots::Private::TBaseComponentRestorer::GetSnapshotData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/BaseComponentRestorer.h, строка 63 · function

```
const FActorSnapshotData & UE::LevelSnapshots::Private::TBaseComponentRestorer::GetSnapshotData() const
```

Границы Ctags · строки 63–63

```
63 Возвращает SnapshotData
```

<a id="sym-883842"></a>

## UE::LevelSnapshots::Private::TBaseComponentRestorer::GetWorldData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/BaseComponentRestorer.h, строка 64 · function

```
FWorldSnapshotData & UE::LevelSnapshots::Private::TBaseComponentRestorer::GetWorldData() const
```

Границы Ctags · строки 64–64

```
64 Возвращает WorldData
```

<a id="sym-883843"></a>

## UE::LevelSnapshots::Private::TBaseComponentRestorer::FindOrAllocateComponentInternal

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/BaseComponentRestorer.h, строка 71 · function

```
UActorComponent * UE::LevelSnapshots::Private::TBaseComponentRestorer::FindOrAllocateComponentInternal(const FSoftObjectPath & ComponentPath,FSubobjectSnapshotData & SubobjectData,const FComponentSnapshotData & ComponentData) const
```

AST · строки 71–100

```
73 Объявляет — UActorComponent* Component = UE::LevelSnapshots::Private::FindMatchingComponent(ActorToRestore, ComponentPath);
74 Если (!Component)
76   Объявляет — bool bIsOwnedByComponent;
77   Объявляет — const FSoftObjectPath& ComponentOuterPath = WorldData.SerializedObjectReferences[SubobjectData.OuterIndex];
78   Объявляет — const TOptional<TNonNullPtr<FActorSnapshotData>> ComponentOuterData = UE::LevelSnapshots::Private::FindSavedActorDataUsingObjectPath(WorldData.ActorData, ComponentOuterPath, bIsOwnedByComponent);
79   Объявляет — const bool bIsOwnedByOtherActor = GetRawPointerOrNull(ComponentOuterData) != &SnapshotData;
80   Если (!ensureAlwaysMsgf(ComponentOuterData, TEXT("Failed to recreate component %s because its outer %s did not have any associated actor data. Investigate."), *ComponentPath.ToString(), *ComponentOuterPath.ToString()) || !ensureMsgf(!bIsOwnedByOtherActor, TEXT("Failed to recreate component %s because saved data indicates it is owned by another actor %s. Components normally are owned by the actor they're attached to. Investigate."), *ComponentPath.ToString(), *ComponentOuterPath.ToString()))
83     Возвращает nullptr
86   Объявляет — UObject* ComponentOuter = bIsOwnedByComponent ? FindOrAllocateComponentForComponentOuter(ComponentOuterPath) : ActorToRestore;
88   Если (ComponentOuter)
90     Записывает в Component значение AllocateComponent(ComponentPath, SubobjectData, ComponentData, ComponentOuter)
91     Если (Component)
94       Вызывает AddToCorrectComponentArray(ComponentData, Component)
99 Возвращает Component
```

<a id="sym-883844"></a>

## UE::LevelSnapshots::Private::TBaseComponentRestorer::AllocateComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/BaseComponentRestorer.h, строка 104 · function

```
UActorComponent * UE::LevelSnapshots::Private::TBaseComponentRestorer::AllocateComponent(const FSoftObjectPath & ComponentPath,FSubobjectSnapshotData & SubobjectData,const FComponentSnapshotData & ComponentData,UObject * ComponentOuter) const
```

AST с фрагментами · строки 104–134

```
106 Объявляет — const FSoftClassPath ClassPath = GetClass(SubobjectData, WorldData);
107 Объявляет — UClass* ComponentClass = ClassPath.TryLoadClass<UActorComponent>();
108 Если (!ComponentClass)
110   Вызывает UE_LOGF(LogLevelSnapshots, Error, "Failed to load class %ls", *ClassPath.ToString())
111   Возвращает nullptr
114 Объявляет — const FName ComponentName = *UE::LevelSnapshots::Private::ExtractLastSubobjectName(ComponentPath);
115 Объявляет — const EObjectFlags ObjectFlags = SubobjectData.GetObjectFlags();
116 Если (TDerived::IsRestoringIntoSnapshotWorld())
118   Вызывает This()->PreCreateComponent(ComponentName, ComponentClass, ComponentData.CreationMethod)
120   Объявляет — UActorComponent* Component = NewObject<UActorComponent>(ComponentOuter, ComponentClass, ComponentName, ObjectFlags & ~RF_Transactional);
121   Вызывает This()->PostCreateComponent(SubobjectData, Component)
122   Возвращает Component
124 Иначе
126   Вызывает This()->PreCreateComponent(ComponentName, ComponentClass, ComponentData.CreationMethod)
128   Объявляет — UActorComponent* Component = NewObject<UActorComponent>(ComponentOuter, ComponentClass, ComponentName, ObjectFlags | RF_Transactional);
129   Вызывает Component->SetFlags(ObjectFlags)
130   Вызывает This()->PostCreateComponent(SubobjectData, Component)
132   Возвращает Component
```

<a id="sym-883845"></a>

## UE::LevelSnapshots::Private::TBaseComponentRestorer::AddToCorrectComponentArray

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/BaseComponentRestorer.h, строка 136 · function

```
void UE::LevelSnapshots::Private::TBaseComponentRestorer::AddToCorrectComponentArray(const FComponentSnapshotData & ComponentData,UActorComponent * Component) const
```

AST · строки 136–158

```
138 Если (Component->CreationMethod != ComponentData.CreationMethod)
140   Записывает в Component->CreationMethod значение ComponentData.CreationMethod
141   Выбор ветви — switch(Component->CreationMethod)
143     Ветка EComponentCreationMethod::Instance
144       Вызывает ActorToRestore->AddInstanceComponent(Component)
145       Выходит из ближайшего цикла или switch — break;
146     Ветка EComponentCreationMethod::SimpleConstructionScript
147       Вызывает ActorToRestore->BlueprintCreatedComponents.AddUnique(Component)
148       Выходит из ближайшего цикла или switch — break;
149     Ветка EComponentCreationMethod::UserConstructionScript
150       Вызывает checkf(false, TEXT("Component created in construction script currently unsupported"))
151       Выходит из ближайшего цикла или switch — break;
153     Ветка EComponentCreationMethod::Native
154     Ветка default
155       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-883846"></a>

## UE::LevelSnapshots::Private::TBaseComponentRestorer::FindOrAllocateComponentForComponentOuter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/BaseComponentRestorer.h, строка 160 · function

```
UObject * UE::LevelSnapshots::Private::TBaseComponentRestorer::FindOrAllocateComponentForComponentOuter(const FSoftObjectPath & ComponentOuterPath) const
```

AST · строки 160–177

```
162 Цикл — for (auto CompIt = SnapshotData.ComponentData.CreateConstIterator(); CompIt; ++CompIt)
164   Объявляет — const FSoftObjectPath& SavedComponentPath = WorldData.SerializedObjectReferences[CompIt->Key];
165   Если (SavedComponentPath == ComponentOuterPath)
167     Объявляет — const int32 ReferenceIndex = CompIt->Key;
168     Объявляет — FSubobjectSnapshotData* SubobjectData = WorldData.Subobjects.Find(ReferenceIndex);
170     Возвращает ensure(SubobjectData) ? FindOrAllocateComponentInternal(ComponentOuterPath, *SubobjectData, CompIt->Value) : nullptr
175 Вызывает UE_LOGF(LogLevelSnapshots, Error, "Failed to find outer for component %ls", *ComponentOuterPath.ToString())
176 Возвращает nullptr
```

<a id="sym-883847"></a>

## UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::FExistingActorComponentRestorer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/ExistingActorComponentRestorer.cpp, строка 40 · prototype

```
UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::FExistingActorComponentRestorer(AActor * MatchedEditorActor,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache)
```

[Разбор связанной реализации](symbols-0884.md#sym-883856)

<a id="sym-883848"></a>

## UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::PreCreateComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/ExistingActorComponentRestorer.cpp, строка 43 · prototype

```
void UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::PreCreateComponent(FName ComponentName,UClass * ComponentClass,EComponentCreationMethod CreationMethod) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883857)

Комментарий исходника

```
~ Begin TBaseComponentRestorer Interface
```

<a id="sym-883849"></a>

## UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::PostCreateComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/ExistingActorComponentRestorer.cpp, строка 44 · prototype

```
void UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::PostCreateComponent(FSubobjectSnapshotData & SubobjectData,UActorComponent * RecreatedComponent) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883858)

<a id="sym-883850"></a>

## UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::IsRestoringIntoSnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/ExistingActorComponentRestorer.cpp, строка 45 · function

```
bool UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::IsRestoringIntoSnapshotWorld()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-883851"></a>

## UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::RemovedNewComponents

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/ExistingActorComponentRestorer.cpp, строка 48 · prototype

```
void UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::RemovedNewComponents(const FAddedAndRemovedComponentInfo & ComponentSelection) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883859)

<a id="sym-883852"></a>

## UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::RecreateMissingComponents

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/ExistingActorComponentRestorer.cpp, строка 49 · prototype

```
void UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::RecreateMissingComponents(const FAddedAndRemovedComponentInfo & ComponentSelection,const FPropertySelectionMap & SelectionMap,UPackage * LocalisationSnapshotPackage) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883860)

<a id="sym-883853"></a>

## UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::UpdateDetailsViewAfterUpdatingComponents

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/ExistingActorComponentRestorer.cpp, строка 50 · prototype

```
void UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::UpdateDetailsViewAfterUpdatingComponents() const
```

[Разбор связанной реализации](symbols-0884.md#sym-883861)

<a id="sym-883854"></a>

## UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::FindMatchingSubobjectIndex

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/ExistingActorComponentRestorer.cpp, строка 54 · prototype

```
TPair<int32,const FComponentSnapshotData * > UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::FindMatchingSubobjectIndex(const FString & ComponentName) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883863)

<a id="sym-883855"></a>

## UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::FDeferredComponentSerializationTask::FDeferredComponentSerializationTask

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/ExistingActorComponentRestorer.cpp, строка 62 · function

```
UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::FDeferredComponentSerializationTask::FDeferredComponentSerializationTask(FSubobjectSnapshotData * SubobjectData,UActorComponent * Snapshot,UActorComponent * Original)
```

AST · строки 62–67

```
63 Инициализирует — : SubobjectData(SubobjectData), Snapshot(Snapshot), Original(Original)
67 Пустое тело функции.
```

<a id="sym-883856"></a>

## UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::FExistingActorComponentRestorer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/ExistingActorComponentRestorer.cpp, строка 75 · function

```
UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::FExistingActorComponentRestorer(AActor * MatchedEditorActor,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache)
```

AST · строки 75–78

```
76 Инициализирует — : TBaseComponentRestorer<FExistingActorComponentRestorer>(MatchedEditorActor, MatchedEditorActor, WorldData) , Cache(Cache)
78 Пустое тело функции.
```

<a id="sym-883857"></a>

## UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::PreCreateComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/ExistingActorComponentRestorer.cpp, строка 80 · function

```
void UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::PreCreateComponent(FName ComponentName,UClass * ComponentClass,EComponentCreationMethod CreationMethod) const
```

AST · строки 80–83

```
82 Вызывает FLevelSnapshotsModule::GetInternalModuleInstance().OnPreRecreateComponent({ GetActorToRestore(), ComponentName, ComponentClass, CreationMethod })
```

<a id="sym-883858"></a>

## UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::PostCreateComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/ExistingActorComponentRestorer.cpp, строка 85 · function

```
void UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::PostCreateComponent(FSubobjectSnapshotData & SubobjectData,UActorComponent * RecreatedComponent) const
```

AST · строки 85–106

```
87 Объявляет — const TOptional<TNonNullPtr<AActor>> SnapshotActor = GetPreallocatedIfCached(GetOriginalActorPath(), Cache);
88 Вызывает checkf(SnapshotActor, TEXT("Snapshot actor was expected to be allocated at this point"))
90 Объявляет — const FSoftObjectPath RecreatedComponentPath(RecreatedComponent);
91 Объявляет — UActorComponent* SnapshotComponent = UE::LevelSnapshots::Private::FindMatchingComponent(SnapshotActor.GetValue(), RecreatedComponentPath);
92 Если (ensure(SnapshotComponent))
94   Объявляет — FSubobjectSnapshotCache& SubobjectCache = Cache.SubobjectCache.FindOrAdd(GetOriginalActorPath());
95   Записывает в SubobjectCache.EditorObject значение RecreatedComponent
97   Вызывает FLevelSnapshotsModule::GetInternalModuleInstance().OnPostRecreateComponent(RecreatedComponent)
98   Вызывает DeferredSerializationsTasks.Add({ &SubobjectData, SnapshotComponent, RecreatedComponent })
99   Вызывает RecreatedComponent->RegisterComponent()
101 Иначе
103   Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Failed to find snapshot counterpart for %ls", *RecreatedComponentPath.ToString())
104   Вызывает CompsWithMissingSnapshotCounterpart.Add(RecreatedComponent)
```

<a id="sym-883859"></a>

## UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::RemovedNewComponents

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/ExistingActorComponentRestorer.cpp, строка 108 · function

```
void UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::RemovedNewComponents(const FAddedAndRemovedComponentInfo & ComponentSelection) const
```

AST · строки 108–124

```
110 Перебор — for (const TWeakObjectPtr<UActorComponent>& ComponentToRemove : ComponentSelection.EditorWorldComponentsToRemove)
113   Если (ComponentToRemove.IsValid())
115     Вызывает ComponentToRemove->Modify()
116     Объявляет — const FRemoveComponentScope NotifySnapshotListeners(ComponentToRemove.Get());
118     Если (ComponentToRemove.IsValid())
120       Вызывает ComponentToRemove->DestroyComponent()
```

<a id="sym-883860"></a>

## UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::RecreateMissingComponents

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/ExistingActorComponentRestorer.cpp, строка 126 · function

```
void UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::RecreateMissingComponents(const FAddedAndRemovedComponentInfo & ComponentSelection,const FPropertySelectionMap & SelectionMap,UPackage * LocalisationSnapshotPackage) const
```

AST · строки 126–158

```
129 Вызывает ensureMsgf(DeferredSerializationsTasks.Num() == 0, TEXT("RecreateMissingComponents is expected to only be once per instance"))
130 Вызывает DeferredSerializationsTasks.Empty()
134 Перебор — for (const TWeakObjectPtr<UActorComponent>& CurrentComponentToRestore : ComponentSelection.SnapshotComponentsToAdd)
136   Объявляет — const FName NameOfComponentToRecreate = CurrentComponentToRestore->GetFName();
138   Объявляет — const TPair<int32, const FComponentSnapshotData*> ComponentInfo = FindMatchingSubobjectIndex(NameOfComponentToRecreate.ToString());
139   Объявляет — const int32 ReferenceIndex = ComponentInfo.Key;
140   Объявляет — FSubobjectSnapshotData* SubobjectData = GetWorldData().Subobjects.Find(ReferenceIndex);
141   Если (ensure(SubobjectData))
143     Объявляет — const FSoftObjectPath& ComponentPath = GetWorldData().SerializedObjectReferences[ReferenceIndex];
144     Вызывает FindOrAllocateComponentInternal(ComponentPath, *SubobjectData, *ComponentInfo.Value)
149 Перебор — for (const FDeferredComponentSerializationTask& Task : DeferredSerializationsTasks)
151   Объявляет — const FRestoreObjectScope FinishRestore = PreSubobjectRestore_EditorWorld(Task.Snapshot, Task.Original, GetWorldData(), Cache, SelectionMap, LocalisationSnapshotPackage);
152   Вызывает FApplySnapshotToEditorArchive::ApplyToEditorWorldObjectRecreatedWithArchetype(*Task.SubobjectData, GetWorldData(), Cache, Task.Original, SelectionMap)
154 Перебор — for (UActorComponent* Fail : CompsWithMissingSnapshotCounterpart)
156   Вызывает Fail->DestroyComponent()
```

<a id="sym-883861"></a>

## UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::UpdateDetailsViewAfterUpdatingComponents

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/ExistingActorComponentRestorer.cpp, строка 160 · function

```
void UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::UpdateDetailsViewAfterUpdatingComponents() const
```

AST · строки 160–166

```
162 Ветка препроцессора — #if WITH_EDITOR
163   Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
164   Вызывает LevelEditor.BroadcastComponentsEdited()
```

<a id="sym-883862"></a>

## UE::LevelSnapshots::Private::Internal::ComponentListToString

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/ExistingActorComponentRestorer.cpp, строка 168 · function

```
FString UE::LevelSnapshots::Private::Internal::ComponentListToString(const FActorSnapshotData & SnapshotData,const FWorldSnapshotData & WorldData)
```

AST · строки 168–178

```
170 Объявляет — FString Result;
171 Цикл — for (auto CompIt = SnapshotData.ComponentData.CreateConstIterator(); CompIt; ++CompIt)
173   Объявляет — const int32 ReferenceIndex = CompIt->Key;
174   Объявляет — const FSoftObjectPath& SavedComponentPath = WorldData.SerializedObjectReferences[ReferenceIndex];
175   Обновляет Result операцией += с FString::Printf(TEXT("%s "), *SavedComponentPath.ToString())
177 Возвращает Result
```

<a id="sym-883863"></a>

## UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::FindMatchingSubobjectIndex

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/ExistingActorComponentRestorer.cpp, строка 180 · function

```
TPair<int32,const FComponentSnapshotData * > UE::LevelSnapshots::Private::Internal::FExistingActorComponentRestorer::FindMatchingSubobjectIndex(const FString & ComponentName) const
```

AST · строки 180–195

```
182 Цикл — for (auto CompIt = GetSnapshotData().ComponentData.CreateConstIterator(); CompIt; ++CompIt)
184   Объявляет — const int32 ReferenceIndex = CompIt->Key;
185   Объявляет — const FSoftObjectPath& SavedComponentPath = GetWorldData().SerializedObjectReferences[ReferenceIndex];
186   Объявляет — const FString SavedComponentName = UE::LevelSnapshots::Private::ExtractLastSubobjectName(SavedComponentPath);
187   Если (SavedComponentName.Equals(ComponentName))
189     Возвращает TPair<int32, const FComponentSnapshotData*>(ReferenceIndex, &CompIt->Value)
193 Вызывает UE_LOGF(LogLevelSnapshots, Warning, "Failed to component data for %ls (Components: [%ls])", *ComponentName, *ComponentListToString(GetSnapshotData(), GetWorldData()))
194 Возвращает TPair<int32, const FComponentSnapshotData*>(INDEX_NONE, nullptr)
```

<a id="sym-883864"></a>

## UE::LevelSnapshots::Private::AddAndRemoveComponentsSelectedForRestore

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/ExistingActorComponentRestorer.cpp, строка 198 · function

```
void UE::LevelSnapshots::Private::AddAndRemoveComponentsSelectedForRestore(AActor * MatchedEditorActor,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,const FPropertySelectionMap & SelectionMap,UPackage * LocalisationSnapshotPackage)
```

Границы Ctags · строки 198–212

```
200 Если (const FAddedAndRemovedComponentInfo* ComponentSelection = SelectionMap.GetObjectSelection(MatchedEditorActor).GetComponentSelection())
202   Объявляет — Internal::FExistingActorComponentRestorer Restorer(MatchedEditorActor, WorldData, Cache);
203   Вызывает Restorer.RemovedNewComponents(*ComponentSelection)
204   Вызывает Restorer.RecreateMissingComponents(*ComponentSelection, SelectionMap, LocalisationSnapshotPackage)
206   Объявляет — const bool bChangedHierarchy = ComponentSelection->SnapshotComponentsToAdd.Num() > 0 || ComponentSelection->EditorWorldComponentsToRemove.Num() > 0;
207   Если (bChangedHierarchy)
209     Вызывает Restorer.UpdateDetailsViewAfterUpdatingComponents()
```

<a id="sym-883865"></a>

## UE::LevelSnapshots::Private::Internal::FRecreatedActorComponentRestorer::FRecreatedActorComponentRestorer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/RecreatedActorComponentRestorer.cpp, строка 20 · function

```
UE::LevelSnapshots::Private::Internal::FRecreatedActorComponentRestorer::FRecreatedActorComponentRestorer(AActor * RecreatedEditorActor,const FSoftObjectPath & OriginalActorPath,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache)
```

AST · строки 20–23

```
21 Инициализирует — : TBaseComponentRestorer<FRecreatedActorComponentRestorer>(RecreatedEditorActor, OriginalActorPath, WorldData) , Cache(Cache)
23 Пустое тело функции.
```

<a id="sym-883866"></a>

## UE::LevelSnapshots::Private::Internal::FRecreatedActorComponentRestorer::PreCreateComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/RecreatedActorComponentRestorer.cpp, строка 26 · function

```
void UE::LevelSnapshots::Private::Internal::FRecreatedActorComponentRestorer::PreCreateComponent(FName,UClass *,EComponentCreationMethod) const
```

AST · строки 26–27

```
27 Пустое тело функции.
```

<a id="sym-883867"></a>

## UE::LevelSnapshots::Private::Internal::FRecreatedActorComponentRestorer::PostCreateComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/RecreatedActorComponentRestorer.cpp, строка 29 · function

```
void UE::LevelSnapshots::Private::Internal::FRecreatedActorComponentRestorer::PostCreateComponent(FSubobjectSnapshotData & SubobjectData,UActorComponent * RecreatedComponent) const
```

AST · строки 29–34

```
31 Объявляет — FSubobjectSnapshotCache& SubobjectCache = Cache.SubobjectCache.FindOrAdd(GetOriginalActorPath());
32 Записывает в SubobjectCache.EditorObject значение RecreatedComponent
33 Вызывает RecreatedComponent->RegisterComponent()
```

<a id="sym-883868"></a>

## UE::LevelSnapshots::Private::Internal::FRecreatedActorComponentRestorer::IsRestoringIntoSnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/RecreatedActorComponentRestorer.cpp, строка 36 · function

```
bool UE::LevelSnapshots::Private::Internal::FRecreatedActorComponentRestorer::IsRestoringIntoSnapshotWorld()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–39

```
38 Возвращает false
```

<a id="sym-883869"></a>

## UE::LevelSnapshots::Private::AllocateMissingComponentsForRecreatedActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/RecreatedActorComponentRestorer.cpp, строка 45 · function

```
void UE::LevelSnapshots::Private::AllocateMissingComponentsForRecreatedActor(AActor * RecreatedEditorActor,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache)
```

Границы Ctags · строки 45–49

```
47 Объявляет — Internal::FRecreatedActorComponentRestorer Restorer(RecreatedEditorActor, RecreatedEditorActor, WorldData, Cache);
48 Вызывает Restorer.RecreateSavedComponents()
```

<a id="sym-883870"></a>

## UE::LevelSnapshots::Private::Internal::FSnapshotActorComponentRestorer::FSnapshotActorComponentRestorer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/SnapshotActorComponentRestorer.cpp, строка 20 · function

```
UE::LevelSnapshots::Private::Internal::FSnapshotActorComponentRestorer::FSnapshotActorComponentRestorer(AActor * SnapshotActor,const FSoftObjectPath & OriginalActorPath,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache)
```

AST · строки 20–23

```
21 Инициализирует — : TBaseComponentRestorer<FSnapshotActorComponentRestorer>(SnapshotActor, OriginalActorPath, WorldData) , Cache(Cache)
23 Пустое тело функции.
```

<a id="sym-883871"></a>

## UE::LevelSnapshots::Private::Internal::FSnapshotActorComponentRestorer::PreCreateComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/SnapshotActorComponentRestorer.cpp, строка 26 · function

```
void UE::LevelSnapshots::Private::Internal::FSnapshotActorComponentRestorer::PreCreateComponent(FName,UClass *,EComponentCreationMethod) const
```

AST · строки 26–27

```
27 Пустое тело функции.
```

<a id="sym-883872"></a>

## UE::LevelSnapshots::Private::Internal::FSnapshotActorComponentRestorer::PostCreateComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/SnapshotActorComponentRestorer.cpp, строка 29 · function

```
void UE::LevelSnapshots::Private::Internal::FSnapshotActorComponentRestorer::PostCreateComponent(FSubobjectSnapshotData & SubobjectData,UActorComponent * RecreatedComponent) const
```

AST · строки 29–33

```
31 Объявляет — FSubobjectSnapshotCache& SubobjectCache = Cache.SubobjectCache.FindOrAdd(GetOriginalActorPath());
32 Записывает в SubobjectCache.SnapshotObject значение RecreatedComponent
```

<a id="sym-883873"></a>

## UE::LevelSnapshots::Private::Internal::FSnapshotActorComponentRestorer::IsRestoringIntoSnapshotWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/SnapshotActorComponentRestorer.cpp, строка 35 · function

```
bool UE::LevelSnapshots::Private::Internal::FSnapshotActorComponentRestorer::IsRestoringIntoSnapshotWorld()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-883874"></a>

## UE::LevelSnapshots::Private::AllocateMissingComponentsForSnapshotActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/SnapshotActorComponentRestorer.cpp, строка 44 · function

```
void UE::LevelSnapshots::Private::AllocateMissingComponentsForSnapshotActor(AActor * SnapshotActor,const FSoftObjectPath & OriginalActorPath,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache)
```

Границы Ctags · строки 44–48

```
46 Объявляет — Internal::FSnapshotActorComponentRestorer Restorer(SnapshotActor, OriginalActorPath, WorldData, Cache);
47 Вызывает Restorer.RecreateSavedComponents()
```

<a id="sym-883875"></a>

## UE::LevelSnapshots::Private::AddAndRemoveComponentsSelectedForRestore

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/SnapshotComponentUtil.h, строка 18 · prototype

```
void UE::LevelSnapshots::Private::AddAndRemoveComponentsSelectedForRestore(AActor * MatchedEditorActor,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache,const FPropertySelectionMap & SelectionMap,UPackage * LocalisationSnapshotPackage)
```

[Разбор связанной реализации](symbols-0884.md#sym-883864)

Комментарий исходника

```
Adds and removes components on an actor that exists in the snapshot world (and existed the snapshot were applied).
```

<a id="sym-883876"></a>

## UE::LevelSnapshots::Private::AllocateMissingComponentsForRecreatedActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/SnapshotComponentUtil.h, строка 21 · prototype

```
void UE::LevelSnapshots::Private::AllocateMissingComponentsForRecreatedActor(AActor * RecreatedEditorActor,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache)
```

[Разбор связанной реализации](symbols-0884.md#sym-883869)

Комментарий исходника

```
Recreates all components an actor recreated in the editor world.
```

<a id="sym-883877"></a>

## UE::LevelSnapshots::Private::AllocateMissingComponentsForSnapshotActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Component/SnapshotComponentUtil.h, строка 24 · prototype

```
void UE::LevelSnapshots::Private::AllocateMissingComponentsForSnapshotActor(AActor * SnapshotActor,const FSoftObjectPath & OriginalActorPath,FWorldSnapshotData & WorldData,FSnapshotDataCache & Cache)
```

[Разбор связанной реализации](symbols-0884.md#sym-883874)

Комментарий исходника

```
Recreates all components on the actor in the snapshot world.
```

<a id="sym-883878"></a>

## UE::LevelSnapshots::Private::FApplySnapshotPropertiesScope::FApplySnapshotPropertiesScope

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Scope/ApplySnapshotPropertiesScope.cpp, строка 7 · function

```
UE::LevelSnapshots::Private::FApplySnapshotPropertiesScope::FApplySnapshotPropertiesScope(const FApplySnapshotPropertiesParams & InParams)
```

Границы Ctags · строки 7–12

```
11 Вызывает FLevelSnapshotsModule::GetInternalModuleInstance().OnPreApplySnapshotProperties(InParams)
```

<a id="sym-883879"></a>

## UE::LevelSnapshots::Private::FApplySnapshotPropertiesScope::~FApplySnapshotPropertiesScope

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Scope/ApplySnapshotPropertiesScope.cpp, строка 14 · function

```
UE::LevelSnapshots::Private::FApplySnapshotPropertiesScope::~FApplySnapshotPropertiesScope()
```

Границы Ctags · строки 14–17

```
16 Вызывает FLevelSnapshotsModule::GetInternalModuleInstance().OnPostApplySnapshotProperties(Params)
```

<a id="sym-883880"></a>

## UE::LevelSnapshots::Private::FApplySnapshotPropertiesScope::FApplySnapshotPropertiesScope

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Scope/ApplySnapshotPropertiesScope.h, строка 20 · prototype

```
UE::LevelSnapshots::Private::FApplySnapshotPropertiesScope::FApplySnapshotPropertiesScope(const FApplySnapshotPropertiesParams & InParams)
```

[Разбор связанной реализации](symbols-0884.md#sym-883878)

<a id="sym-883881"></a>

## UE::LevelSnapshots::Private::FApplySnapshotPropertiesScope::~FApplySnapshotPropertiesScope

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Scope/ApplySnapshotPropertiesScope.h, строка 21 · prototype

```
UE::LevelSnapshots::Private::FApplySnapshotPropertiesScope::~FApplySnapshotPropertiesScope()
```

[Разбор связанной реализации](symbols-0884.md#sym-883879)

<a id="sym-883882"></a>

## UE::LevelSnapshots::Private::FApplySnapshotToActorScope::FApplySnapshotToActorScope

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Scope/ApplySnapshotToActorScope.cpp, строка 7 · function

```
UE::LevelSnapshots::Private::FApplySnapshotToActorScope::FApplySnapshotToActorScope(const FApplySnapshotToActorParams & Params)
```

Границы Ctags · строки 7–12

```
11 Вызывает FLevelSnapshotsModule::GetInternalModuleInstance().OnPreApplySnapshotToActor(Params)
```

<a id="sym-883883"></a>

## UE::LevelSnapshots::Private::FApplySnapshotToActorScope::~FApplySnapshotToActorScope

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Scope/ApplySnapshotToActorScope.cpp, строка 14 · function

```
UE::LevelSnapshots::Private::FApplySnapshotToActorScope::~FApplySnapshotToActorScope()
```

Границы Ctags · строки 14–17

```
16 Вызывает FLevelSnapshotsModule::GetInternalModuleInstance().OnPostApplySnapshotToActor(Params)
```

<a id="sym-883884"></a>

## UE::LevelSnapshots::Private::FApplySnapshotToActorScope::FApplySnapshotToActorScope

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Scope/ApplySnapshotToActorScope.h, строка 20 · prototype

```
UE::LevelSnapshots::Private::FApplySnapshotToActorScope::FApplySnapshotToActorScope(const FApplySnapshotToActorParams & Params)
```

[Разбор связанной реализации](symbols-0884.md#sym-883882)

<a id="sym-883885"></a>

## UE::LevelSnapshots::Private::FApplySnapshotToActorScope::~FApplySnapshotToActorScope

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Scope/ApplySnapshotToActorScope.h, строка 21 · prototype

```
UE::LevelSnapshots::Private::FApplySnapshotToActorScope::~FApplySnapshotToActorScope()
```

[Разбор связанной реализации](symbols-0884.md#sym-883883)

<a id="sym-883886"></a>

## UE::LevelSnapshots::Private::FRemoveComponentScope::FRemoveComponentScope

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Scope/RemoveComponentScope.cpp, строка 9 · function

```
UE::LevelSnapshots::Private::FRemoveComponentScope::FRemoveComponentScope(UActorComponent * RemovedComponent)
```

Границы Ctags · строки 9–14

```
13 Вызывает FLevelSnapshotsModule::GetInternalModuleInstance().OnPreRemoveComponent(RemovedComponent)
```

<a id="sym-883887"></a>

## UE::LevelSnapshots::Private::FRemoveComponentScope::~FRemoveComponentScope

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Scope/RemoveComponentScope.cpp, строка 16 · function

```
UE::LevelSnapshots::Private::FRemoveComponentScope::~FRemoveComponentScope()
```

Границы Ctags · строки 16–19

```
18 Вызывает FLevelSnapshotsModule::GetInternalModuleInstance().OnPostRemoveComponent(Params)
```

<a id="sym-883888"></a>

## UE::LevelSnapshots::Private::FRemoveComponentScope::FRemoveComponentScope

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Scope/RemoveComponentScope.h, строка 20 · prototype

```
UE::LevelSnapshots::Private::FRemoveComponentScope::FRemoveComponentScope(UActorComponent * RemovedComponent)
```

[Разбор связанной реализации](symbols-0884.md#sym-883886)

<a id="sym-883889"></a>

## UE::LevelSnapshots::Private::FRemoveComponentScope::~FRemoveComponentScope

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Restoration/Scope/RemoveComponentScope.h, строка 21 · prototype

```
UE::LevelSnapshots::Private::FRemoveComponentScope::~FRemoveComponentScope()
```

[Разбор связанной реализации](symbols-0884.md#sym-883887)

<a id="sym-883890"></a>

## ULevelSnapshotsSettings::Get

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Settings/LevelSnapshotsSettings.cpp, строка 8 · function

```
ULevelSnapshotsSettings * ULevelSnapshotsSettings::Get()
```

AST · строки 8–11

```
10 Возвращает GetMutableDefault<ULevelSnapshotsSettings>()
```

<a id="sym-883891"></a>

## ULevelSnapshotsSettings::PostInitProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Settings/LevelSnapshotsSettings.cpp, строка 13 · function

```
void ULevelSnapshotsSettings::PostInitProperties()
```

AST · строки 13–20

```
15 Объявляет — using namespace UE::LevelSnapshots;
16 Вызывает UObject::PostInitProperties()
18 Вызывает UpdateDecimalComparisionPrecision(FloatComparisonPrecision, DoubleComparisonPrecision)
19 Записывает в Private::GHashSettings значение HashSettings
```

<a id="sym-883892"></a>

## ULevelSnapshotsSettings::PostEditChangeProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/Settings/LevelSnapshotsSettings.cpp, строка 23 · function

```
void ULevelSnapshotsSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 23–39

```
25 Объявляет — using namespace UE::LevelSnapshots;
27 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(ULevelSnapshotsSettings, FloatComparisonPrecision) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(ULevelSnapshotsSettings, DoubleComparisonPrecision))
30   Вызывает UpdateDecimalComparisionPrecision(FloatComparisonPrecision, DoubleComparisonPrecision)
33 Если (PropertyChangedEvent.MemberProperty && PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(ULevelSnapshotsSettings, HashSettings))
35   Записывает в Private::GHashSettings значение HashSettings
38 Вызывает UObject::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-883893"></a>

## UE::LevelSnapshots::Private::ActorGroupRestoration::AddActorGroupSupport

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/ActorGroupRestoration.cpp, строка 17 · function

```
void UE::LevelSnapshots::Private::ActorGroupRestoration::AddActorGroupSupport(UE::LevelSnapshots::Private::FLevelSnapshotsModule & Module)
```

AST · строки 17–26

```
19 Объявляет — const FProperty* bLocked = AGroupActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(AGroupActor, bLocked));
20 Объявляет — const FProperty* GroupActors = AGroupActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(AGroupActor, GroupActors));
21 Объявляет — const FProperty* SubGroups = AGroupActor::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(AGroupActor, SubGroups));
22 Если (ensure(bLocked && GroupActors && SubGroups))
24   Вызывает Module.AddExplicitilySupportedProperties({ bLocked, GroupActors, SubGroups })
```

<a id="sym-883894"></a>

## UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::RegisterActorsWithGroup

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/ActorGroupRestoration.cpp, строка 36 · function

```
void UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::RegisterActorsWithGroup(AGroupActor & GroupActor,TArray<TObjectPtr<TActor>> & Actors)
```

AST · строки 36–56

```
38 Объявляет — const ULevel* GroupLevel = GroupActor.GetLevel();
39 Цикл — for (auto ActorIt = Actors.CreateIterator(); ActorIt; ++ActorIt)
41   Объявляет — AActor* Actor = *ActorIt;
42   Если (Actor == nullptr)
45     Вызывает ActorIt.RemoveCurrent()
46     Переходит к следующей итерации — continue;
49   Объявляет — const ULevel* ActorLevel = Actor->GetLevel();
50   Если (ensure(ActorLevel == GroupLevel))
53     Вызывает GroupActor.Add(*Actor)
```

<a id="sym-883895"></a>

## UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::UnregisterActorsFromGroup

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/ActorGroupRestoration.cpp, строка 59 · function

```
void UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::UnregisterActorsFromGroup(AGroupActor & GroupActor,TArray<TObjectPtr<TActor>> & Actors)
```

AST · строки 59–68

```
61 Перебор — for (AActor* Actor : Actors)
63   Если (ensureMsgf(Actor != nullptr, TEXT("GroupActor is not supposed to contain nullptr elements (maybe snapshot restored it incorrectly?)")))
65     Записывает в Actor->GroupActor значение nullptr
```

<a id="sym-883896"></a>

## UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::AreEquivalent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/ActorGroupRestoration.cpp, строка 71 · function

```
bool UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::AreEquivalent(ULevelSnapshot * Snapshot,const TArray<TObjectPtr<TActor>> & EditorData,const TArray<TObjectPtr<TActor>> & SnapshotData) const
```

AST · строки 71–89

```
73 Цикл — for (int32 SnaphshotIdx = 0; SnaphshotIdx < SnapshotData.Num(); ++SnaphshotIdx)
75   Если (SnapshotData[SnaphshotIdx] != nullptr // Could not be resolved, e.g. due to Level change? && !HasEquivalentEditorActor(Snapshot, SnapshotData[SnaphshotIdx], EditorData))
78     Возвращает false
81 Цикл — for (int32 EditorIdx = 0; EditorIdx < EditorData.Num(); ++EditorIdx)
83   Если (!HasEquivalentSnapshotActor(Snapshot, EditorData[EditorIdx], SnapshotData))
85     Возвращает false
88 Возвращает true
```

<a id="sym-883897"></a>

## UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::HasEquivalentEditorActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/ActorGroupRestoration.cpp, строка 92 · function

```
bool UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::HasEquivalentEditorActor(ULevelSnapshot * Snapshot,AActor * SnapshotActor,const TArray<TObjectPtr<TActor>> & EditorActors) const
```

AST · строки 92–102

```
94 Цикл — for (int32 i = 0; i < EditorActors.Num(); ++i)
96   Если (AreActorsEquivalent(SnapshotActor, EditorActors[i], Snapshot->GetSerializedData(), Snapshot->GetCache()))
98     Возвращает true
101 Возвращает false
```

<a id="sym-883898"></a>

## UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::HasEquivalentSnapshotActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/ActorGroupRestoration.cpp, строка 104 · function

```
bool UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::HasEquivalentSnapshotActor(ULevelSnapshot * Snapshot,AActor * EditorActor,const TArray<TObjectPtr<TActor>> & SnapshotActors) const
```

AST · строки 104–114

```
106 Цикл — for (int32 i = 0; i < SnapshotActors.Num(); ++i)
108   Если (AreActorsEquivalent(SnapshotActors[i], EditorActor, Snapshot->GetSerializedData(), Snapshot->GetCache()))
110     Возвращает true
113 Возвращает false
```

<a id="sym-883899"></a>

## UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::GetHiddenDummyActorInWorld

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/ActorGroupRestoration.cpp, строка 116 · function

```
AActor * UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::GetHiddenDummyActorInWorld(UWorld & World)
```

Возвращает результат World.GetWorldSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–120

```
119 Возвращает World.GetWorldSettings()
```

<a id="sym-883900"></a>

## UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::FActorGroupRestoration

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/ActorGroupRestoration.cpp, строка 124 · function

```
UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::FActorGroupRestoration()
```

Передаёт управление check с аргументами GroupActorsProperty && SubGroupsProperty. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает check(GroupActorsProperty && SubGroupsProperty)
```

<a id="sym-883901"></a>

## UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::ShouldConsiderPropertyEqual

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/ActorGroupRestoration.cpp, строка 129 · function

```
EPropertyComparison UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::ShouldConsiderPropertyEqual(const FPropertyComparisonParams & Params) const
```

AST · строки 129–151

```
132 Если (Params.LeafProperty == GroupActorsProperty || Params.LeafProperty == SubGroupsProperty)
134   Объявляет — const AGroupActor* EditorActor = Cast<AGroupActor>(Params.WorldActor);
135   Объявляет — const AGroupActor* SnapshotActor = Cast<AGroupActor>(Params.SnapshotActor);
136   Вызывает check(EditorActor && SnapshotActor)
138   Если (Params.LeafProperty == GroupActorsProperty)
140     Возвращает AreEquivalent(Params.Snapshot, EditorActor->GroupActors, SnapshotActor->GroupActors) ? EPropertyComparison::TreatEqual : EPropertyComparison::TreatUnequal
145   Возвращает AreEquivalent(Params.Snapshot, EditorActor->SubGroups, SnapshotActor->SubGroups) ? EPropertyComparison::TreatEqual : EPropertyComparison::TreatUnequal
150 Возвращает EPropertyComparison::CheckNormally
```

<a id="sym-883902"></a>

## UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::PreRemoveActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/ActorGroupRestoration.cpp, строка 153 · function

```
void UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::PreRemoveActor(const FPreRemoveActorParams & Params)
```

AST · строки 153–175

```
155 Если (AGroupActor* GroupActor = Cast<AGroupActor>(Params.ActorToRemove))
159   Вызывает GroupActor->GroupActors.Reset()
160   Вызывает GroupActor->SubGroups.Reset()
162 Иначе
162   Если (AGroupActor* OwningActor = Cast<AGroupActor>(Params.ActorToRemove->GroupActor))
164     Объявляет — AActor* DummyActor = GetHiddenDummyActorInWorld(*OwningActor->GetWorld());
167     Если (const FPropertySelection* Selection = Params.SelectedProperties.GetObjectSelection(OwningActor).GetPropertySelection() ; Selection && Selection->IsPropertySelected(nullptr, GroupActorsProperty) && DummyActor)
171       Вызывает OwningActor->GroupActors.Add(DummyActor)
172       Вызывает ActorsWithDummyChild.Add(OwningActor)
```

<a id="sym-883903"></a>

## UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::PostRemoveActors

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/ActorGroupRestoration.cpp, строка 177 · function

```
void UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::PostRemoveActors(const FPostRemoveActorsParams & Params)
```

AST · строки 177–189

```
180 Перебор — for (TWeakObjectPtr<AGroupActor> GroupActor : ActorsWithDummyChild)
182   Если (GroupActor.IsValid())
184     Объявляет — AActor* DummyActor = GetHiddenDummyActorInWorld(*GroupActor->GetWorld());
185     Вызывает GroupActor->GroupActors.Remove(DummyActor)
188 Вызывает ActorsWithDummyChild.Reset()
```

<a id="sym-883904"></a>

## UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::PreApplySnapshotToActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/ActorGroupRestoration.cpp, строка 191 · function

```
void UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::PreApplySnapshotToActor(const FApplySnapshotToActorParams & Params)
```

AST · строки 191–210

```
193 Если (AGroupActor* GroupActor = Cast<AGroupActor>(Params.Actor))
195   Объявляет — const FRestorableObjectSelection Selection = Params.SelectedProperties.GetObjectSelection(GroupActor);
201   Если (Selection.GetPropertySelection() && Selection.GetPropertySelection()->IsPropertySelected(nullptr, GroupActorsProperty))
203     Вызывает UnregisterActorsFromGroup(*GroupActor, GroupActor->GroupActors)
205   Если (Selection.GetPropertySelection() && Selection.GetPropertySelection()->IsPropertySelected(nullptr, SubGroupsProperty))
207     Вызывает UnregisterActorsFromGroup(*GroupActor, GroupActor->SubGroups)
```

<a id="sym-883905"></a>

## UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::PostApplySnapshotToActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/ActorGroupRestoration.cpp, строка 212 · function

```
void UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::PostApplySnapshotToActor(const FApplySnapshotToActorParams & Params)
```

AST · строки 212–226

```
214 Если (AGroupActor* GroupActor = Cast<AGroupActor>(Params.Actor))
217   Вызывает GroupActor->GetWorld()->ActiveGroupActors.AddUnique(GroupActor)
219   Вызывает RegisterActorsWithGroup(*GroupActor, GroupActor->GroupActors)
220   Вызывает RegisterActorsWithGroup(*GroupActor, GroupActor->SubGroups)
224   Вызывает GroupActor->Remove(*Cast<AGroupActor>(Params.Actor))
```

<a id="sym-883906"></a>

## UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::CanRecreateMissingActor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/ActorGroupRestoration.cpp, строка 228 · function

```
FFilterResultData UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::CanRecreateMissingActor(const FCanRecreateActorParams & Params)
```

AST · строки 228–242

```
230 Если (Params.Class == AGroupActor::StaticClass())
232   Если (const TOptional<TNonNullPtr<AActor>> SnapshotActor = Params.DeserializeFromSnapshotFunc())
234     Объявляет — const AGroupActor* AsGroupActor = Cast<AGroupActor>(SnapshotActor->Get());
235     Вызывает check(AsGroupActor)
236     Возвращает Algo::AllOf(AsGroupActor->GroupActors, [](AActor* Actor){ return Actor != nullptr; }) ? EFilterResult::DoNotCare : EFilterResult::Disallow
241 Возвращает EFilterResult::DoNotCare
```

<a id="sym-883907"></a>

## UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::CanRecreateMissingActor::__anone1ccae2f0102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/ActorGroupRestoration.cpp, строка 236 · function

```
UE::LevelSnapshots::Private::ActorGroupRestoration::FActorGroupRestoration::CanRecreateMissingActor::__anone1ccae2f0102(AActor* Actor)
```

Лямбда AST · строки 236–236

```
236 Захват лямбды — []
236 Возвращает Actor != nullptr
```

<a id="sym-883908"></a>

## UE::LevelSnapshots::Private::ActorGroupRestoration::Register

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/ActorGroupRestoration.cpp, строка 246 · function

```
void UE::LevelSnapshots::Private::ActorGroupRestoration::Register(FLevelSnapshotsModule & Module)
```

AST · строки 246–255

```
248 Ветка препроцессора — #if WITH_EDITORONLY_DATA
249   Вызывает AddActorGroupSupport(Module)
250   Объявляет — const TSharedRef<FActorGroupRestoration> ActorGroupSupport = MakeShared<FActorGroupRestoration>();
251   Вызывает Module.RegisterRestorationListener(ActorGroupSupport)
252   Вызывает Module.RegisterGlobalActorFilter(ActorGroupSupport)
253   Вызывает Module.RegisterPropertyComparer(AGroupActor::StaticClass(), ActorGroupSupport)
```

<a id="sym-883909"></a>

## UE::LevelSnapshots::Private::ActorGroupRestoration::Register

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/ActorGroupRestoration.h, строка 9 · prototype

```
void UE::LevelSnapshots::Private::ActorGroupRestoration::Register(FLevelSnapshotsModule & Module)
```

[Разбор связанной реализации](symbols-0884.md#sym-883908)

<a id="sym-883910"></a>

## UE::LevelSnapshots::Private::ActorLabelRestoration::AddActorLabelSupport

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/ActorLabelRestoration.cpp, строка 14 · function

```
void UE::LevelSnapshots::Private::ActorLabelRestoration::AddActorLabelSupport(ILevelSnapshotsModule & Module)
```

AST · строки 14–21

```
16 Объявляет — const FProperty* ActorLabel = AActor::StaticClass()->FindPropertyByName(TEXT("ActorLabel"));
17 Если (ensure(ActorLabel))
19   Вызывает Module.AddExplicitilySupportedProperties({ ActorLabel })
```

<a id="sym-883911"></a>

## UE::LevelSnapshots::Private::ActorLabelRestoration::FActorGroupRestoration::FActorGroupRestoration

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/ActorLabelRestoration.cpp, строка 29 · function

```
UE::LevelSnapshots::Private::ActorLabelRestoration::FActorGroupRestoration::FActorGroupRestoration()
```

Передаёт управление ensure с аргументами ActorLabel. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает ensure(ActorLabel)
```

<a id="sym-883912"></a>

## UE::LevelSnapshots::Private::ActorLabelRestoration::FActorGroupRestoration::PostApplySnapshotProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/ActorLabelRestoration.cpp, строка 35 · function

```
void UE::LevelSnapshots::Private::ActorLabelRestoration::FActorGroupRestoration::PostApplySnapshotProperties(const FApplySnapshotPropertiesParams & Params)
```

AST · строки 35–48

```
37 Объявляет — const bool bNeedsToUpdateActorLabel = Params.bWasRecreated || (ensureMsgf(Params.PropertySelection, TEXT("Supposed to be valid when !bWasRecreated")) && Params.PropertySelection.GetValue()->IsPropertySelected(nullptr, ActorLabel));
40 Если (AActor* const RestoredActor = Cast<AActor>(Params.Object); RestoredActor && bNeedsToUpdateActorLabel)
44   Объявляет — FPropertyChangedEvent PropertyEvent(ActorLabel);
45   Вызывает RestoredActor->PostEditChangeProperty(PropertyEvent)
46   Вызывает FCoreDelegates::OnActorLabelChanged.Broadcast(RestoredActor)
```

<a id="sym-883913"></a>

## UE::LevelSnapshots::Private::ActorLabelRestoration::Register

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/ActorLabelRestoration.cpp, строка 53 · function

```
void UE::LevelSnapshots::Private::ActorLabelRestoration::Register(FLevelSnapshotsModule & Module)
```

AST · строки 53–59

```
55 Ветка препроцессора — #if WITH_EDITOR // Actor labels are an editor only property
56   Вызывает AddActorLabelSupport(Module)
57   Вызывает Module.RegisterRestorationListener(MakeShared<FActorGroupRestoration>())
```

<a id="sym-883914"></a>

## UE::LevelSnapshots::Private::ActorLabelRestoration::Register

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/ActorLabelRestoration.h, строка 9 · prototype

```
void UE::LevelSnapshots::Private::ActorLabelRestoration::Register(FLevelSnapshotsModule & Module)
```

[Разбор связанной реализации](symbols-0884.md#sym-883913)

<a id="sym-883915"></a>

## UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::FAssetUserDataRestoration

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/AssetUserDataRestoration.cpp, строка 28 · function

```
UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::FAssetUserDataRestoration()
```

AST · строки 28–32

```
29 Инициализирует — : AssetUserDataProperty(CastField<FArrayProperty>(UActorComponent::StaticClass()->FindPropertyByName(TEXT("AssetUserData"))))
31 Вызывает check(AssetUserDataProperty)
```

<a id="sym-883916"></a>

## UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::PreTakeObjectSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/AssetUserDataRestoration.cpp, строка 34 · function

```
void UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::PreTakeObjectSnapshot(const FPreTakeObjectSnapshotEvent & Params)
```

Передаёт управление RemoveTransientAssetUserData с аргументами Params.Object. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает RemoveTransientAssetUserData(Params.Object)
```

<a id="sym-883917"></a>

## UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::PostTakeObjectSnapshot

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/AssetUserDataRestoration.cpp, строка 38 · function

```
void UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::PostTakeObjectSnapshot(const FPostTakeObjectSnapshotEvent & Params)
```

Передаёт управление AddBackTransientAssetUserData с аргументами Params.Object. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает AddBackTransientAssetUserData(Params.Object)
```

<a id="sym-883918"></a>

## UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::PreApplyFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/AssetUserDataRestoration.cpp, строка 43 · function

```
void UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::PreApplyFilters(const FPreApplyFiltersParams & Params)
```

AST · строки 43–49

```
45 Вызывает RemoveTransientAssetUserData(Params.EditorObject)
46 Вызывает RemoveTransientAssetUserDataFromSnapshotObject(Params.SnapshotObject, Params.EditorObject)
```

<a id="sym-883919"></a>

## UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::PostApplyFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/AssetUserDataRestoration.cpp, строка 50 · function

```
FPostApplyFiltersResult UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::PostApplyFilters(const FPostApplyFiltersParams & Params)
```

AST · строки 50–55

```
52 Вызывает AddBackTransientAssetUserData(Params.EditorObject)
54 Возвращает {}
```

<a id="sym-883920"></a>

## UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::PreApplySnapshotProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/AssetUserDataRestoration.cpp, строка 57 · function

```
void UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::PreApplySnapshotProperties(const FApplySnapshotPropertiesParams & Params)
```

Передаёт управление RemoveTransientAssetUserData с аргументами Params.Object. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает RemoveTransientAssetUserData(Params.Object)
```

<a id="sym-883921"></a>

## UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::PostApplySnapshotProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/AssetUserDataRestoration.cpp, строка 61 · function

```
void UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::PostApplySnapshotProperties(const FApplySnapshotPropertiesParams & Params)
```

Передаёт управление AddBackTransientAssetUserData с аргументами Params.Object. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает AddBackTransientAssetUserData(Params.Object)
```

<a id="sym-883922"></a>

## UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::RemoveTransientAssetUserDataFromSnapshotObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/AssetUserDataRestoration.cpp, строка 70 · function

```
void UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::RemoveTransientAssetUserDataFromSnapshotObject(UObject * SnapshotObject,const UObject * EditorCounterpart)
```

AST · строки 70–85

```
76 Если (const TArray<UAssetUserData*>* RemovedFromEditorCounterpart = RemovedAssetUserData.Find(EditorCounterpart))
78   Объявляет — const TScriptInterface<IInterface_AssetUserData> AssetUserDataInterface = SnapshotObject;
79   Вызывает checkf(RemovedFromEditorCounterpart, TEXT("Should be valid because EditorCounterpart must have implemented IInterface_AssetUserData as there is data for it!"))
80   Перебор — for (const UAssetUserData* EditorAssetUserData : *RemovedFromEditorCounterpart)
82     Вызывает AssetUserDataInterface->RemoveUserDataOfClass(EditorAssetUserData->GetClass())
```

<a id="sym-883923"></a>

## UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::RemoveTransientAssetUserData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/AssetUserDataRestoration.cpp, строка 87 · function

```
void UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::RemoveTransientAssetUserData(UObject * Object)
```

AST · строки 87–110

```
89 Объявляет — const TScriptInterface<IInterface_AssetUserData> AssetUserDataInterface = Object;
90 Если (!AssetUserDataInterface)
92   Завершает вызов без значения
95 Объявляет — TArray<UAssetUserData*> TransientObjects;
96 Вызывает ForEachTransientAssetUserData(AssetUserDataInterface, [&TransientObjects](UAssetUserData* Data) { TransientObjects.Add(Data); })
101 Если (!TransientObjects.IsEmpty())
103   Перебор — for (UAssetUserData* Data : TransientObjects)
105     Вызывает AssetUserDataInterface->RemoveUserDataOfClass(Data->GetClass())
108   Вызывает RemovedAssetUserData.Add(Object, MoveTemp(TransientObjects))
```

<a id="sym-883924"></a>

## UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::RemoveTransientAssetUserData::__anon0dab87620102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/AssetUserDataRestoration.cpp, строка 97 · function

```
UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::RemoveTransientAssetUserData::__anon0dab87620102(UAssetUserData* Data)
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — [&TransientObjects]
98 Вызывает TransientObjects.Add(Data)
```

<a id="sym-883925"></a>

## UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::AddBackTransientAssetUserData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/AssetUserDataRestoration.cpp, строка 112 · function

```
void UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::AddBackTransientAssetUserData(UObject * Object)
```

AST с фрагментами · строки 112–124

```
114 Объявляет — TArray<UAssetUserData*> TransientDataToRestore;
115 Если (RemovedAssetUserData.RemoveAndCopyValue(Object, TransientDataToRestore))
117   Объявляет — const TScriptInterface<IInterface_AssetUserData> AssetUserDataInterface(Object);
118   Вызывает checkf(AssetUserDataInterface, TEXT("Interface cast should have worked in RemoveTransientAssetUserData"))
119   Перебор — for (UAssetUserData* Data : TransientDataToRestore)
121     Вызывает AssetUserDataInterface->AddAssetUserData(Data)
```

<a id="sym-883926"></a>

## UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::ForEachTransientAssetUserData

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/AssetUserDataRestoration.cpp, строка 126 · function

```
void UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::ForEachTransientAssetUserData(const TScriptInterface<IInterface_AssetUserData> & AssetUserDataInterface,TFunctionRef<void (UAssetUserData * TransientAssetUserData)> ProcessData)
```

AST · строки 126–159

```
128 Объявляет — auto IsTransient = [](UAssetUserData* Data) { UPackage* Package = Data ? Data->GetPackage() : nullptr; return Data && (Data->HasAnyFlags(RF_Transient) || Package->HasAnyFlags(RF_Transient)); };
134 Если (const TArray<UAssetUserData*>* Array = AssetUserDataInterface->GetAssetUserDataArray())
136   Перебор — for (UAssetUserData* AssetUserData : *Array)
138     Если (IsTransient(AssetUserData))
140       Вызывает ProcessData(AssetUserData)
145 Иначе
145   Если (UActorComponent* Component = Cast<UActorComponent>(AssetUserDataInterface.GetObject()))
148     Объявляет — FScriptArrayHelper AssetUserDataArray(AssetUserDataProperty, AssetUserDataProperty->ContainerPtrToValuePtr<void>(Component));
149     Цикл — for (int32 i = 0; i < AssetUserDataArray.Num(); ++i)
151       Объявляет — void* ElementPtr = AssetUserDataArray.GetRawPtr(i);
152       Объявляет — TObjectPtr<UAssetUserData>* TypedPtr = static_cast<TObjectPtr<UAssetUserData>*>(ElementPtr);
153       Если (IsTransient(TypedPtr->Get()))
155         Вызывает ProcessData(TypedPtr->Get())
```

<a id="sym-883927"></a>

## UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::ForEachTransientAssetUserData::__anon0dab87620202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/AssetUserDataRestoration.cpp, строка 129 · function

```
UE::LevelSnapshots::Private::AssetUserDataRestoration::FAssetUserDataRestoration::ForEachTransientAssetUserData::__anon0dab87620202(UAssetUserData* Data)
```

Лямбда AST · строки 129–132

```
128 Захват лямбды — []
130 Объявляет — UPackage* Package = Data ? Data->GetPackage() : nullptr;
131 Возвращает Data && (Data->HasAnyFlags(RF_Transient) || Package->HasAnyFlags(RF_Transient))
```

<a id="sym-883928"></a>

## UE::LevelSnapshots::Private::AssetUserDataRestoration::Register

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/AssetUserDataRestoration.cpp, строка 162 · function

```
void UE::LevelSnapshots::Private::AssetUserDataRestoration::Register(FLevelSnapshotsModule & Module)
```

AST · строки 162–168

```
164 Объявляет — const TSharedRef<FAssetUserDataRestoration> AssetUserDataRestoration = MakeShared<FAssetUserDataRestoration>();
165 Вызывает Module.RegisterTakeSnapshotListener(AssetUserDataRestoration)
166 Вызывает Module.RegisterSnapshotFilterExtender(AssetUserDataRestoration)
167 Вызывает Module.RegisterRestorationListener(AssetUserDataRestoration)
```

<a id="sym-883929"></a>

## UE::LevelSnapshots::Private::AssetUserDataRestoration::Register

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/AssetUserDataRestoration.h, строка 9 · prototype

```
void UE::LevelSnapshots::Private::AssetUserDataRestoration::Register(FLevelSnapshotsModule & Module)
```

[Разбор связанной реализации](symbols-0884.md#sym-883928)

<a id="sym-883930"></a>

## UE::LevelSnapshots::Private::AttachParentShowsTransformPropertiesFix::FAttachParentShowsTransformProperties::MakeAdditionalPropertiesToFilter

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/AttachParentShowsTransformProperties.cpp, строка 39 · function

```
TArray<FLevelSnapshotPropertyChain> UE::LevelSnapshots::Private::AttachParentShowsTransformPropertiesFix::FAttachParentShowsTransformProperties::MakeAdditionalPropertiesToFilter() const
```

AST · строки 39–49

```
41 Объявляет — const FLevelSnapshotPropertyChain RelativeLocation = RelativeLocationProperty;
42 Объявляет — const FLevelSnapshotPropertyChain RelativeRotation = RelativeRotationProperty;
43 Объявляет — const FLevelSnapshotPropertyChain RelativeScale = RelativeScaleProperty;
44 Объявляет — TArray<FLevelSnapshotPropertyChain> Result { RelativeLocation, RelativeRotation, RelativeScale };
45 Вызывает AddStructProperties(RelativeLocation, CastField<FStructProperty>(RelativeLocationProperty), Result)
46 Вызывает AddStructProperties(RelativeRotation, CastField<FStructProperty>(RelativeRotationProperty), Result)
47 Вызывает AddStructProperties(RelativeScale, CastField<FStructProperty>(RelativeScaleProperty), Result)
48 Возвращает Result
```

<a id="sym-883931"></a>

## UE::LevelSnapshots::Private::AttachParentShowsTransformPropertiesFix::FAttachParentShowsTransformProperties::AddStructProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/AttachParentShowsTransformProperties.cpp, строка 51 · function

```
void UE::LevelSnapshots::Private::AttachParentShowsTransformPropertiesFix::FAttachParentShowsTransformProperties::AddStructProperties(const FLevelSnapshotPropertyChain & BaseChain,const FStructProperty * Property,TArray<FLevelSnapshotPropertyChain> & Result) const
```

AST · строки 51–57

```
53 Цикл — for (TFieldIterator<const FProperty> RelativeLocPropIt(CastField<FStructProperty>(RelativeLocationProperty)->Struct); RelativeLocPropIt; ++RelativeLocPropIt)
55   Вызывает Result.Emplace(BaseChain.MakeAppended(*RelativeLocPropIt))
```

<a id="sym-883932"></a>

## UE::LevelSnapshots::Private::AttachParentShowsTransformPropertiesFix::FAttachParentShowsTransformProperties::FAttachParentShowsTransformProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/AttachParentShowsTransformProperties.cpp, строка 61 · function

```
UE::LevelSnapshots::Private::AttachParentShowsTransformPropertiesFix::FAttachParentShowsTransformProperties::FAttachParentShowsTransformProperties()
```

Передаёт управление check с аргументами AttachParentProperty && RelativeLocationProperty && RelativeRotationProperty && RelativeScaleProperty. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает check(AttachParentProperty && RelativeLocationProperty && RelativeRotationProperty && RelativeScaleProperty)
```

<a id="sym-883933"></a>

## UE::LevelSnapshots::Private::AttachParentShowsTransformPropertiesFix::FAttachParentShowsTransformProperties::PostApplyFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/AttachParentShowsTransformProperties.cpp, строка 66 · function

```
FPostApplyFiltersResult UE::LevelSnapshots::Private::AttachParentShowsTransformPropertiesFix::FAttachParentShowsTransformProperties::PostApplyFilters(const FPostApplyFiltersParams & Params)
```

AST · строки 66–74

```
68 Если (Params.SelectedProperties.ShouldSerializeProperty(nullptr, AttachParentProperty))
70   Возвращает { AdditionalPropertiesToFilter, {} }
73 Возвращает {}
```

<a id="sym-883934"></a>

## UE::LevelSnapshots::Private::AttachParentShowsTransformPropertiesFix::Register

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/AttachParentShowsTransformProperties.cpp, строка 77 · function

```
void UE::LevelSnapshots::Private::AttachParentShowsTransformPropertiesFix::Register(FLevelSnapshotsModule & Module)
```

AST · строки 77–80

```
79 Вызывает Module.RegisterSnapshotFilterExtender(MakeShared<FAttachParentShowsTransformProperties>())
```

<a id="sym-883935"></a>

## UE::LevelSnapshots::Private::AttachParentShowsTransformPropertiesFix::Register

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/AttachParentShowsTransformProperties.h, строка 28 · prototype

```
void UE::LevelSnapshots::Private::AttachParentShowsTransformPropertiesFix::Register(FLevelSnapshotsModule & Module)
```

[Разбор связанной реализации](symbols-0884.md#sym-883934)

Комментарий исходника

```
By default only modified properties are shown. However in the below case we show the transform properties (Location,
Rotation, and Scale) if one of the selected properties is the AttachParent.

1. Create cube
2. Rotate it to 40 degrees
 3. Take a snapshot
 4. Create new empty actor
5. Attach cube to empty actor
6. Rotate empty actor by 10 degrees
7. Apply the snapshot

Result: After applying, the cube has a diff because its rotation is 50 degrees.

The reason is because before applying the only thing that was different was the cube's attach parent. When the
parent actor is removed, its world-space transform is retained; actors are removed first and then the properties
of modified actors are saved. The solution is to add the cube's transform properties even though they're equal to
the snapshot version. Users will see the property in the UI and can opt to not restore it.
```

<a id="sym-883936"></a>

## UE::LevelSnapshots::FClassRestorationSkipper::IsActorDesirableForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/ClassRestorationSkipper.cpp, строка 8 · function

```
UE::LevelSnapshots::ISnapshotRestorabilityOverrider::ERestorabilityOverride UE::LevelSnapshots::FClassRestorationSkipper::IsActorDesirableForCapture(const AActor * Actor)
```

Границы Ctags · строки 8–20

```
10 Объявляет — const FSkippedClassList& SkippedClasses = GetSkippedClassListCallback.Execute();
11 Цикл — for (UClass* ActorClass = Actor->GetClass(); ActorClass; ActorClass = ActorClass->GetSuperClass())
13   Если (SkippedClasses.SkippedClasses.Contains(ActorClass))
15     Возвращает ERestorabilityOverride::Disallow
19 Возвращает ERestorabilityOverride::DoNotCare
```

<a id="sym-883937"></a>

## UE::LevelSnapshots::FClassRestorationSkipper::IsComponentDesirableForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/ClassRestorationSkipper.cpp, строка 22 · function

```
UE::LevelSnapshots::ISnapshotRestorabilityOverrider::ERestorabilityOverride UE::LevelSnapshots::FClassRestorationSkipper::IsComponentDesirableForCapture(const UActorComponent * Component)
```

Границы Ctags · строки 22–34

```
24 Объявляет — const FSkippedClassList& SkippedClasses = GetSkippedClassListCallback.Execute();
25 Цикл — for (UClass* ComponentClass = Component->GetClass(); ComponentClass; ComponentClass = ComponentClass->GetSuperClass())
27   Если (SkippedClasses.SkippedClasses.Contains(ComponentClass))
29     Возвращает ERestorabilityOverride::Disallow
33 Возвращает ERestorabilityOverride::DoNotCare
```

<a id="sym-883938"></a>

## UE::LevelSnapshots::Private::FCollisionRestoration::Register

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/CollisionRestoration.cpp, строка 13 · function

```
void UE::LevelSnapshots::Private::FCollisionRestoration::Register(FLevelSnapshotsModule & Module)
```

Границы Ctags · строки 13–20

```
15 Объявляет — const TSharedRef<FCollisionRestoration> CollisionPropertyFix = MakeShared<FCollisionRestoration>();
17 Вызывает Module.RegisterSnapshotLoader(CollisionPropertyFix)
18 Вызывает Module.RegisterRestorationListener(CollisionPropertyFix)
19 Вызывает Module.RegisterPropertyComparer(UStaticMeshComponent::StaticClass(), CollisionPropertyFix)
```

<a id="sym-883939"></a>

## UE::LevelSnapshots::Private::FCollisionRestoration::FCollisionRestoration

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/CollisionRestoration.cpp, строка 22 · function

```
UE::LevelSnapshots::Private::FCollisionRestoration::FCollisionRestoration()
```

Границы Ctags · строки 22–29

```
24 Записывает в BodyInstanceProperty значение FindFProperty<FProperty>(UPrimitiveComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(UPrimitiveComponent, BodyInstance))
25 Записывает в ObjectTypeProperty значение FindFProperty<FProperty>(FBodyInstance::StaticStruct(), FName("ObjectType"))
26 Записывает в CollisionEnabledProperty значение FindFProperty<FProperty>(FBodyInstance::StaticStruct(), FName("CollisionEnabled"))
27 Записывает в CollisionResponsesProperty значение FindFProperty<FProperty>(FBodyInstance::StaticStruct(), FName("CollisionResponses"))
28 Вызывает check(BodyInstanceProperty && ObjectTypeProperty && CollisionEnabledProperty && CollisionResponsesProperty)
```

<a id="sym-883940"></a>

## UE::LevelSnapshots::Private::FCollisionRestoration::ShouldConsiderPropertyEqual

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/CollisionRestoration.cpp, строка 31 · function

```
UE::LevelSnapshots::IPropertyComparer::EPropertyComparison UE::LevelSnapshots::Private::FCollisionRestoration::ShouldConsiderPropertyEqual(const FPropertyComparisonParams & Params) const
```

Границы Ctags · строки 31–63

```
33 Если (Params.LeafProperty == BodyInstanceProperty)
35   Объявляет — UStaticMeshComponent* SnapshotObject = Cast<UStaticMeshComponent>(Params.SnapshotObject);
36   Объявляет — UStaticMeshComponent* WorldObject = Cast<UStaticMeshComponent>(Params.WorldObject);
37   Ветка препроцессора — #if UE_BUILD_DEBUG
39     Вызывает check(SnapshotObject)
40     Вызывает check(WorldObject)
43   Если (HaveNonDefaultCollisionPropertiesChanged(Params, SnapshotObject, WorldObject))
45     Возвращает EPropertyComparison::CheckNormally
49   Объявляет — const FBodyInstance& SnapshotBody = SnapshotObject->BodyInstance;
50   Объявляет — const FBodyInstance& WorldBody = WorldObject->BodyInstance;
51   Объявляет — const bool bDidDefaultCollisionPropertiesChange = SnapshotBody.GetCollisionEnabled() != WorldBody.GetCollisionEnabled() || SnapshotBody.GetObjectType() != WorldBody.GetObjectType() || SnapshotBody.GetCollisionResponse() != WorldBody.GetCollisionResponse();
56   Объявляет — const bool bDefaultCollisionConfigIsEqual = SnapshotObject->bUseDefaultCollision == WorldObject->bUseDefaultCollision;
57   Объявляет — const bool bUseDefaultCollision = SnapshotObject->bUseDefaultCollision;
58   Возвращает bDefaultCollisionConfigIsEqual && (bUseDefaultCollision || !bDidDefaultCollisionPropertiesChange) ? EPropertyComparison::TreatEqual : EPropertyComparison::CheckNormally
62 Возвращает EPropertyComparison::CheckNormally
```

<a id="sym-883941"></a>

## __anon663e0cf50111::UpdateCollisionProfile

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/CollisionRestoration.cpp, строка 67 · function

```
void __anon663e0cf50111::UpdateCollisionProfile(UPrimitiveComponent * PrimitiveComponent)
```

AST · строки 67–74

```
69 Ветка препроцессора — #if WITH_EDITOR
70   Вызывает PrimitiveComponent->UpdateCollisionProfile()
71   Ветка препроцессора — #else
72     Вызывает PrimitiveComponent->BodyInstance.LoadProfileData(false)
```

<a id="sym-883942"></a>

## UE::LevelSnapshots::Private::FCollisionRestoration::PostLoadSnapshotObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/CollisionRestoration.cpp, строка 77 · function

```
void UE::LevelSnapshots::Private::FCollisionRestoration::PostLoadSnapshotObject(const FPostLoadSnapshotObjectParams & Params)
```

Границы Ctags · строки 77–84

```
79 Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Params.SnapshotObject))
82   Вызывает UpdateCollisionProfile(PrimitiveComponent)
```

<a id="sym-883943"></a>

## UE::LevelSnapshots::Private::FCollisionRestoration::PostApplySnapshotProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/CollisionRestoration.cpp, строка 86 · function

```
void UE::LevelSnapshots::Private::FCollisionRestoration::PostApplySnapshotProperties(const FApplySnapshotPropertiesParams & Params)
```

Границы Ctags · строки 86–94

```
88 Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Params.Object))
92   Вызывает UpdateCollisionProfile(PrimitiveComponent)
```

<a id="sym-883944"></a>

## UE::LevelSnapshots::Private::FCollisionRestoration::HaveNonDefaultCollisionPropertiesChanged

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/CollisionRestoration.cpp, строка 96 · function

```
bool UE::LevelSnapshots::Private::FCollisionRestoration::HaveNonDefaultCollisionPropertiesChanged(const FPropertyComparisonParams & Params,UStaticMeshComponent * SnapshotObject,UStaticMeshComponent * WorldObject) const
```

Границы Ctags · строки 96–110

```
98 Объявляет — void* SnapshotValuePtr = BodyInstanceProperty->ContainerPtrToValuePtr<void>(SnapshotObject);
99 Объявляет — void* EditorValuePtr = BodyInstanceProperty->ContainerPtrToValuePtr<void>(WorldObject);
100 Цикл — for (TFieldIterator<FProperty> FieldIt(FBodyInstance::StaticStruct()); FieldIt; ++FieldIt)
102   Объявляет — const FProperty* Property = *FieldIt;
103   Объявляет — const bool bIsAffectedByDefaultCollision = Property == ObjectTypeProperty || Property == CollisionEnabledProperty || Property == CollisionResponsesProperty;
104   Если (!bIsAffectedByDefaultCollision && !AreSnapshotAndOriginalPropertiesEquivalent(Params.Snapshot, Property, SnapshotValuePtr, EditorValuePtr, SnapshotObject->GetOwner(), WorldObject->GetOwner()))
106     Возвращает true
109 Возвращает false
```

<a id="sym-883945"></a>

## UE::LevelSnapshots::Private::FCollisionRestoration::Register

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/CollisionRestoration.h, строка 24 · prototype

```
void UE::LevelSnapshots::Private::FCollisionRestoration::Register(FLevelSnapshotsModule & Module)
```

[Разбор связанной реализации](symbols-0884.md#sym-883938)

<a id="sym-883946"></a>

## UE::LevelSnapshots::Private::FCollisionRestoration::FCollisionRestoration

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/CollisionRestoration.h, строка 26 · prototype

```
UE::LevelSnapshots::Private::FCollisionRestoration::FCollisionRestoration()
```

[Разбор связанной реализации](symbols-0884.md#sym-883939)

<a id="sym-883947"></a>

## UE::LevelSnapshots::Private::FCollisionRestoration::ShouldConsiderPropertyEqual

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/CollisionRestoration.h, строка 29 · prototype

```
EPropertyComparison UE::LevelSnapshots::Private::FCollisionRestoration::ShouldConsiderPropertyEqual(const FPropertyComparisonParams & Params) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883940)

Комментарий исходника

```
~ Begin IPropertyComparer Interface
```

<a id="sym-883948"></a>

## UE::LevelSnapshots::Private::FCollisionRestoration::PostLoadSnapshotObject

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/CollisionRestoration.h, строка 33 · prototype

```
void UE::LevelSnapshots::Private::FCollisionRestoration::PostLoadSnapshotObject(const FPostLoadSnapshotObjectParams & Params)
```

[Разбор связанной реализации](symbols-0884.md#sym-883942)

Комментарий исходника

```
~ Begin ISnapshotLoader Interface
```

<a id="sym-883949"></a>

## UE::LevelSnapshots::Private::FCollisionRestoration::PostApplySnapshotProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/CollisionRestoration.h, строка 37 · prototype

```
void UE::LevelSnapshots::Private::FCollisionRestoration::PostApplySnapshotProperties(const FApplySnapshotPropertiesParams & Params)
```

[Разбор связанной реализации](symbols-0884.md#sym-883943)

Комментарий исходника

```
~ Begin IRestorationListener Interface
```

<a id="sym-883950"></a>

## UE::LevelSnapshots::Private::FCollisionRestoration::HaveNonDefaultCollisionPropertiesChanged

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/CollisionRestoration.h, строка 42 · prototype

```
bool UE::LevelSnapshots::Private::FCollisionRestoration::HaveNonDefaultCollisionPropertiesChanged(const FPropertyComparisonParams & Params,UStaticMeshComponent * SnapshotObject,UStaticMeshComponent * WorldObject) const
```

[Разбор связанной реализации](symbols-0884.md#sym-883944)

<a id="sym-883951"></a>

## UE::LevelSnapshots::Private::EngineTypesRestorationFence::AddSoftObjectPathSupport

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/EngineTypesRestorationFence.cpp, строка 25 · function

```
void UE::LevelSnapshots::Private::EngineTypesRestorationFence::AddSoftObjectPathSupport(ILevelSnapshotsModule & Module)
```

AST · строки 25–39

```
30 Объявляет — UStruct* SoftObjectClassPath = FindObject<UStruct>(nullptr, TEXT("/Script/CoreUObject.SoftObjectPath"));
31 Если (!ensureMsgf(SoftObjectClassPath, TEXT("Investigate why this class could not be found")))
33   Завершает вызов без значения
36 Объявляет — TSet<const FProperty*> SoftObjectPathProperties;
37 Вызывает Algo::Transform(TFieldRange<const FProperty>(SoftObjectClassPath), SoftObjectPathProperties, [](const FProperty* Prop) { return Prop;} )
38 Вызывает Module.AddExplicitilySupportedProperties(SoftObjectPathProperties)
```

<a id="sym-883952"></a>

## UE::LevelSnapshots::Private::EngineTypesRestorationFence::AddSoftObjectPathSupport::__anon0fa402750102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/EngineTypesRestorationFence.cpp, строка 37 · function

```
UE::LevelSnapshots::Private::EngineTypesRestorationFence::AddSoftObjectPathSupport::__anon0fa402750102(const FProperty* Prop)
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — []
37 Возвращает Prop
```

<a id="sym-883953"></a>

## UE::LevelSnapshots::Private::EngineTypesRestorationFence::AddAttachParentSupport

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/EngineTypesRestorationFence.cpp, строка 41 · function

```
void UE::LevelSnapshots::Private::EngineTypesRestorationFence::AddAttachParentSupport(ILevelSnapshotsModule & Module)
```

AST · строки 41–52

```
44 Объявляет — const FProperty* AttachParent = USceneComponent::StaticClass()->FindPropertyByName(FName("AttachParent"));
45 Объявляет — const FProperty* AttachSocketName = USceneComponent::StaticClass()->FindPropertyByName(FName("AttachSocketName"));
47 Объявляет — const FProperty* RootComponent = AActor::StaticClass()->FindPropertyByName(FName("RootComponent"));
48 Если (ensure(AttachParent && AttachSocketName))
50   Вызывает Module.AddExplicitilySupportedProperties({ AttachParent, AttachSocketName, RootComponent })
```

<a id="sym-883954"></a>

## UE::LevelSnapshots::Private::EngineTypesRestorationFence::AddMediaPlateSupport

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/EngineTypesRestorationFence.cpp, строка 54 · function

```
void UE::LevelSnapshots::Private::EngineTypesRestorationFence::AddMediaPlateSupport(ILevelSnapshotsModule & Module)
```

AST · строки 54–67

```
56 Объявляет — UStruct* MediaPlateComponentClass = FindObject<UStruct>(nullptr, TEXT("/Script/MediaPlate.MediaPlateComponent"));
57 Если (!MediaPlateComponentClass)
59   Завершает вызов без значения
62 Объявляет — const FProperty* MediaPlaylistProperty = MediaPlateComponentClass->FindPropertyByName(TEXT("MediaPlaylist"));
63 Если (ensure(MediaPlaylistProperty))
65   Вызывает Module.AddExplicitilySupportedProperties({ MediaPlaylistProperty })
```

<a id="sym-883955"></a>

## UE::LevelSnapshots::Private::EngineTypesRestorationFence::DisableIrrelevantBrushSubobjects

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/EngineTypesRestorationFence.cpp, строка 69 · function

```
void UE::LevelSnapshots::Private::EngineTypesRestorationFence::DisableIrrelevantBrushSubobjects(ILevelSnapshotsModule & Module)
```

AST · строки 69–79

```
71 Ветка препроцессора — #if WITH_EDITORONLY_DATA
73   Объявляет — const FProperty* BrushBuilder = ABrush::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ABrush, BrushBuilder));
74   Если (ensure(BrushBuilder))
76     Вызывает Module.AddExplicitlyUnsupportedProperties({ BrushBuilder })
```

<a id="sym-883956"></a>

## UE::LevelSnapshots::Private::EngineTypesRestorationFence::DisableIrrelevantWorldSettings

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/EngineTypesRestorationFence.cpp, строка 81 · function

```
void UE::LevelSnapshots::Private::EngineTypesRestorationFence::DisableIrrelevantWorldSettings(ILevelSnapshotsModule & Module)
```

AST · строки 81–89

```
84 Объявляет — const FProperty* NavigationSystemConfig = AWorldSettings::StaticClass()->FindPropertyByName(FName("NavigationSystemConfig"));
85 Если (ensure(NavigationSystemConfig))
87   Вызывает Module.AddExplicitlyUnsupportedProperties({ NavigationSystemConfig })
```

<a id="sym-883957"></a>

## UE::LevelSnapshots::Private::EngineTypesRestorationFence::DisableIrrelevantMaterialInstanceProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/EngineTypesRestorationFence.cpp, строка 91 · function

```
void UE::LevelSnapshots::Private::EngineTypesRestorationFence::DisableIrrelevantMaterialInstanceProperties(ILevelSnapshotsModule & Module)
```

AST · строки 91–99

```
94 Объявляет — const FProperty* BasePropertyOverrides = UMaterialInstance::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMaterialInstance, BasePropertyOverrides));
95 Если (ensure(BasePropertyOverrides))
97   Вызывает Module.AddExplicitlyUnsupportedProperties({ BasePropertyOverrides })
```

<a id="sym-883958"></a>

## UE::LevelSnapshots::Private::EngineTypesRestorationFence::DisableIrrelevantActorProperties

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/EngineTypesRestorationFence.cpp, строка 101 · function

```
void UE::LevelSnapshots::Private::EngineTypesRestorationFence::DisableIrrelevantActorProperties(ILevelSnapshotsModule & Module)
```

AST · строки 101–118

```
103 Ветка препроцессора — #if WITH_EDITORONLY_DATA
104   Объявляет — const FProperty* ActorGuid = AActor::StaticClass()->FindPropertyByName(FName("ActorGuid"));
105   Если (ensure(ActorGuid))
107     Вызывает Module.AddExplicitlyUnsupportedProperties({ ActorGuid })
113 Объявляет — const FProperty* SpawnCollisionHandlingMethod = AActor::StaticClass()->FindPropertyByName(FName("SpawnCollisionHandlingMethod"));
114 Если (ensure(SpawnCollisionHandlingMethod))
116   Вызывает Module.AddExplicitlyUnsupportedProperties({ SpawnCollisionHandlingMethod })
```

<a id="sym-883959"></a>

## UE::LevelSnapshots::Private::EngineTypesRestorationFence::DisableClothingSimulationFactory

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/EngineTypesRestorationFence.cpp, строка 120 · function

```
void UE::LevelSnapshots::Private::EngineTypesRestorationFence::DisableClothingSimulationFactory(ILevelSnapshotsModule & Module)
```

AST с фрагментами · строки 120–130

```
122 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // This property is directly set by RegisterComponent and similar functions... we have no chance of restoring this property properly const FProperty* ClothingSimulationFactory = USkeletalMeshComponent::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USkeletalMeshComponent, ClothingSimulationFactory));
125 Если (ensure(ClothingSimulationFactory))
127   Вызывает Module.AddExplicitlyUnsupportedProperties({ ClothingSimulationFactory })
129 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-883960"></a>

## UE::LevelSnapshots::Private::EngineTypesRestorationFence::RegisterSpecialEngineTypeSupport

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/EngineTypesRestorationFence.cpp, строка 132 · function

```
void UE::LevelSnapshots::Private::EngineTypesRestorationFence::RegisterSpecialEngineTypeSupport(FLevelSnapshotsModule & Module)
```

AST · строки 132–155

```
135 Вызывает AddSoftObjectPathSupport(Module)
136 Вызывает AddAttachParentSupport(Module)
137 Вызывает AddMediaPlateSupport(Module)
138 Вызывает DisableIrrelevantBrushSubobjects(Module)
139 Вызывает DisableIrrelevantWorldSettings(Module)
140 Вызывает DisableIrrelevantMaterialInstanceProperties(Module)
141 Вызывает DisableIrrelevantActorProperties(Module)
142 Вызывает DisableClothingSimulationFactory(Module)
145 Вызывает FCollisionRestoration::Register(Module)
146 Вызывает GridPlacementRestoration::Register(Module)
147 Вызывает ActorGroupRestoration::Register(Module)
148 Вызывает SpecialActorPropertySupport::Register(Module)
149 Вызывает AttachParentShowsTransformPropertiesFix::Register(Module)
150 Вызывает LevelInstanceRestoration::Register(Module)
151 Вызывает MaterialInstanceSupport::Register(Module)
152 Вызывает ActorLabelRestoration::Register(Module)
153 Вызывает PCGRestoration::Register(Module)
154 Вызывает AssetUserDataRestoration::Register(Module)
```

<a id="sym-883961"></a>

## UE::LevelSnapshots::Private::EngineTypesRestorationFence::RegisterSpecialEngineTypeSupport

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/EngineTypesRestorationFence.h, строка 10 · prototype

```
void UE::LevelSnapshots::Private::EngineTypesRestorationFence::RegisterSpecialEngineTypeSupport(FLevelSnapshotsModule & Module)
```

[Разбор связанной реализации](symbols-0884.md#sym-883960)

Комментарий исходника

```
Adds support for special cases for misc engine types
```

<a id="sym-883962"></a>

## UE::LevelSnapshots::Private::Internal::FGridPlacementRestoration::Register

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/GridPlacementRestoration.cpp, строка 24 · function

```
void UE::LevelSnapshots::Private::Internal::FGridPlacementRestoration::Register(FLevelSnapshotsModule & Module)
```

AST · строки 24–28

```
26 Объявляет — const TSharedRef<FGridPlacementRestoration> GridPlacementFix = MakeShared<FGridPlacementRestoration>();
27 Вызывает Module.RegisterPropertyComparer(AActor::StaticClass(), GridPlacementFix)
```

<a id="sym-883963"></a>

## UE::LevelSnapshots::Private::Internal::FGridPlacementRestoration::FGridPlacementRestoration

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/GridPlacementRestoration.cpp, строка 30 · function

```
UE::LevelSnapshots::Private::Internal::FGridPlacementRestoration::FGridPlacementRestoration()
```

AST · строки 30–34

```
32 Записывает в GridPlacementProperty значение AActor::StaticClass()->FindPropertyByName(FName("GridPlacement"))
33 Вызывает check(GridPlacementProperty)
```

<a id="sym-883964"></a>

## UE::LevelSnapshots::Private::Internal::FGridPlacementRestoration::ShouldConsiderPropertyEqual

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/GridPlacementRestoration.cpp, строка 36 · function

```
IPropertyComparer::EPropertyComparison UE::LevelSnapshots::Private::Internal::FGridPlacementRestoration::ShouldConsiderPropertyEqual(const FPropertyComparisonParams & Params) const
```

AST · строки 36–44

```
38 Если (Params.LeafProperty == GridPlacementProperty)
40   Возвращает EPropertyComparison::CheckNormally
43 Возвращает EPropertyComparison::CheckNormally
```

<a id="sym-883965"></a>

## UE::LevelSnapshots::Private::GridPlacementRestoration::Register

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/GridPlacementRestoration.cpp, строка 50 · function

```
void UE::LevelSnapshots::Private::GridPlacementRestoration::Register(FLevelSnapshotsModule & Module)
```

Границы Ctags · строки 50–55

```
52 Ветка препроцессора — #if WITH_EDITORONLY_DATA
53   Вызывает Internal::FGridPlacementRestoration::Register(Module)
```

<a id="sym-883966"></a>

## UE::LevelSnapshots::Private::GridPlacementRestoration::Register

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/GridPlacementRestoration.h, строка 9 · prototype

```
void UE::LevelSnapshots::Private::GridPlacementRestoration::Register(FLevelSnapshotsModule & Module)
```

[Разбор связанной реализации](symbols-0884.md#sym-883965)

<a id="sym-883967"></a>

## UE::LevelSnapshots::Private::LevelInstanceRestoration::FLevelInstanceRestoration::IsComponentDesirableForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/LevelInstanceRestoration.cpp, строка 17 · function

```
ERestorabilityOverride UE::LevelSnapshots::Private::LevelInstanceRestoration::FLevelInstanceRestoration::IsComponentDesirableForCapture(const UActorComponent * Component)
```

AST · строки 17–24

```
21 Возвращает Component->GetOwner()->IsA<ALevelInstance>() ? ERestorabilityOverride::Allow : ERestorabilityOverride::DoNotCare
```

<a id="sym-883968"></a>

## UE::LevelSnapshots::Private::LevelInstanceRestoration::Register

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/LevelInstanceRestoration.cpp, строка 27 · function

```
void UE::LevelSnapshots::Private::LevelInstanceRestoration::Register(ILevelSnapshotsModule & Module)
```

AST · строки 27–31

```
29 Объявляет — const TSharedRef<FLevelInstanceRestoration> LevelInstanceSupport = MakeShared<FLevelInstanceRestoration>();
30 Вызывает Module.RegisterRestorabilityOverrider(LevelInstanceSupport)
```

<a id="sym-883969"></a>

## UE::LevelSnapshots::Private::LevelInstanceRestoration::Register

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/LevelInstanceRestoration.h, строка 12 · prototype

```
void UE::LevelSnapshots::Private::LevelInstanceRestoration::Register(ILevelSnapshotsModule & Module)
```

[Разбор связанной реализации](symbols-0884.md#sym-883968)

<a id="sym-883970"></a>

## UE::LevelSnapshots::Private::MaterialInstanceSupport::FMaterialInstancePropertyComparer::FMaterialInstancePropertyComparer

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/MaterialInstanceSupport.cpp, строка 24 · function

```
UE::LevelSnapshots::Private::MaterialInstanceSupport::FMaterialInstancePropertyComparer::FMaterialInstancePropertyComparer()
```

Передаёт управление check с аргументами Property_ScalarParameterValues && Property_VectorParameterValues && Property_DoubleVectorParameterValues && Property_TextureParameterValues && Property_RuntimeVirtualTextureParameterValues && Property_FontParameterValues. Сам вызов записан как отдельная инструкция.

AST · строки 24–32

```
26 Вызывает check(Property_ScalarParameterValues && Property_VectorParameterValues && Property_DoubleVectorParameterValues && Property_TextureParameterValues && Property_RuntimeVirtualTextureParameterValues && Property_FontParameterValues)
```

<a id="sym-883971"></a>

## UE::LevelSnapshots::Private::MaterialInstanceSupport::FMaterialInstancePropertyComparer::ShouldConsiderPropertyEqual

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/MaterialInstanceSupport.cpp, строка 34 · function

```
EPropertyComparison UE::LevelSnapshots::Private::MaterialInstanceSupport::FMaterialInstancePropertyComparer::ShouldConsiderPropertyEqual(const FPropertyComparisonParams & Params) const
```

AST · строки 34–52

```
37 Объявляет — const bool bIsCustomProperty = Params.LeafProperty == Property_ScalarParameterValues || Params.LeafProperty == Property_VectorParameterValues || Params.LeafProperty == Property_DoubleVectorParameterValues || Params.LeafProperty == Property_TextureParameterValues || Params.LeafProperty == Property_RuntimeVirtualTextureParameterValues || Params.LeafProperty == Property_FontParameterValues;
44 Если (bIsCustomProperty)
46   Возвращает AreArraysTransmutation(Params, CastFieldChecked<FArrayProperty>(Params.LeafProperty), Params.SnapshotContainer, Params.WorldContainer) ? EPropertyComparison::TreatEqual : EPropertyComparison::TreatUnequal
51 Возвращает EPropertyComparison::CheckNormally
```

<a id="sym-883972"></a>

## UE::LevelSnapshots::Private::MaterialInstanceSupport::FMaterialInstancePropertyComparer::AreArraysTransmutation

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/MaterialInstanceSupport.cpp, строка 54 · function

```
bool UE::LevelSnapshots::Private::MaterialInstanceSupport::FMaterialInstancePropertyComparer::AreArraysTransmutation(const FPropertyComparisonParams & Params,const FArrayProperty * Property,void * SnapshotContainerPtr,void * WorldContainerPtr) const
```

AST · строки 54–76

```
56 Объявляет — void* SnapshotValuePtr = Property->ContainerPtrToValuePtr<void>(SnapshotContainerPtr);
57 Объявляет — void* WorldValuePtr = Property->ContainerPtrToValuePtr<void>(WorldContainerPtr);
59 Объявляет — FScriptArrayHelper SnapshotArray(Property, SnapshotValuePtr);
60 Объявляет — FScriptArrayHelper WorldArray(Property, WorldValuePtr);
61 Если (SnapshotArray.Num() != WorldArray.Num())
63   Возвращает false
66 Цикл — for (int32 i = 0; i < SnapshotArray.Num(); ++i)
68   Объявляет — void* SnapshotElementValuePtr = SnapshotArray.GetRawPtr(i);
69   Если (!ContainsEquivalentElement(Params, Property, SnapshotElementValuePtr, WorldArray))
71     Возвращает false
75 Возвращает true
```

<a id="sym-883973"></a>

## UE::LevelSnapshots::Private::MaterialInstanceSupport::FMaterialInstancePropertyComparer::ContainsEquivalentElement

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/MaterialInstanceSupport.cpp, строка 78 · function

```
bool UE::LevelSnapshots::Private::MaterialInstanceSupport::FMaterialInstancePropertyComparer::ContainsEquivalentElement(const FPropertyComparisonParams & Params,const FArrayProperty * Property,void * SnapshotElementValuePtr,FScriptArrayHelper & WorldArray) const
```

AST · строки 78–89

```
80 Цикл — for (int32 j = 0; j < WorldArray.Num(); ++j)
82   Объявляет — void* WorldElementValuePtr = WorldArray.GetRawPtr(j);
83   Если (AreSnapshotAndOriginalPropertiesEquivalent(Params.Snapshot, Property->Inner, SnapshotElementValuePtr, WorldElementValuePtr, Params.SnapshotActor, Params.WorldActor))
85     Возвращает true
88 Возвращает false
```

<a id="sym-883974"></a>

## UE::LevelSnapshots::Private::MaterialInstanceSupport::Register

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/MaterialInstanceSupport.cpp, строка 92 · function

```
void UE::LevelSnapshots::Private::MaterialInstanceSupport::Register(FLevelSnapshotsModule & Module)
```

AST · строки 92–96

```
94 Объявляет — const TSharedRef<FMaterialInstancePropertyComparer> MaterialInstancePropertyComparer = MakeShared<FMaterialInstancePropertyComparer>();
95 Вызывает Module.RegisterPropertyComparer(UMaterialInstance::StaticClass(), MaterialInstancePropertyComparer)
```

<a id="sym-883975"></a>

## UE::LevelSnapshots::Private::MaterialInstanceSupport::Register

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/MaterialInstanceSupport.h, строка 9 · prototype

```
void UE::LevelSnapshots::Private::MaterialInstanceSupport::Register(FLevelSnapshotsModule & Module)
```

[Разбор связанной реализации](symbols-0884.md#sym-883974)

<a id="sym-883976"></a>

## UE::LevelSnapshots::Private::PCGRestoration::FPCGRestoration::FPCGRestoration

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/PCGRestoration.cpp, строка 21 · function

```
UE::LevelSnapshots::Private::PCGRestoration::FPCGRestoration::FPCGRestoration()
```

AST · строки 21–28

```
22 Инициализирует — : PCGVolumeClass(FindObject<UClass>(nullptr, TEXT("/Script/PCG.PCGVolume")))
24 Ветка препроцессора — #if WITH_EDITOR
25   Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("PCG"));
26   Вызывает ensureMsgf(!Plugin || !Plugin->IsEnabled() || PCGVolumeClass, TEXT("PCG plugin is enabled but failed to find APCGVolume class. Was the class renamed?"))
```

<a id="sym-883977"></a>

## UE::LevelSnapshots::Private::PCGRestoration::FPCGRestoration::IsComponentDesirableForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/PCGRestoration.cpp, строка 30 · function

```
ERestorabilityOverride UE::LevelSnapshots::Private::PCGRestoration::FPCGRestoration::IsComponentDesirableForCapture(const UActorComponent * Component)
```

AST · строки 30–39

```
32 Объявляет — const bool bIsOnPCGVolumne = PCGVolumeClass // Do not restore generated mesh components attached to APCGVolume && Component->IsA<UStaticMeshComponent>() && Component->GetOwner()->GetClass() == PCGVolumeClass;
36 Возвращает bIsOnPCGVolumne ? ERestorabilityOverride::Disallow : ERestorabilityOverride::DoNotCare
```

<a id="sym-883978"></a>

## UE::LevelSnapshots::Private::PCGRestoration::Register

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/PCGRestoration.cpp, строка 42 · function

```
void UE::LevelSnapshots::Private::PCGRestoration::Register(FLevelSnapshotsModule & Module)
```

AST · строки 42–45

```
44 Вызывает Module.RegisterRestorabilityOverrider(MakeShared<FPCGRestoration>())
```

<a id="sym-883979"></a>

## UE::LevelSnapshots::Private::PCGRestoration::Register

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/PCGRestoration.h, строка 10 · prototype

```
void UE::LevelSnapshots::Private::PCGRestoration::Register(FLevelSnapshotsModule & Module)
```

[Разбор связанной реализации](symbols-0884.md#sym-883978)

<a id="sym-883980"></a>

## UE::LevelSnapshots::Restorability::Private::Internal::DoesActorHaveSupportedClass

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/SnapshotRestorability.cpp, строка 31 · function

```
bool UE::LevelSnapshots::Restorability::Private::Internal::DoesActorHaveSupportedClass(const UClass * ActorClass)
```

AST · строки 31–44

```
33 Объявляет — const TSet<UClass*> UnsupportedClasses = { ALevelScriptActor::StaticClass(), // The level blueprint. Filtered out to avoid external map errors when saving a snapshot. ADefaultPhysicsVolume::StaticClass(), // Does not show up in world outliner; always spawned with world. // Until proper landscape support is implemented, let's completely ignore landscapes to avoid capturing incomplete data ALandscapeProxy::StaticClass(), ALandscapeGizmoActor::StaticClass() };
43 Возвращает Algo::AllOf(UnsupportedClasses, [ActorClass](UClass* Class) { return !ActorClass->IsChildOf(Class); })
```

<a id="sym-883981"></a>

## UE::LevelSnapshots::Restorability::Private::Internal::DoesActorHaveSupportedClass::__anonba436bec0102

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/SnapshotRestorability.cpp, строка 43 · function

```
UE::LevelSnapshots::Restorability::Private::Internal::DoesActorHaveSupportedClass::__anonba436bec0102(UClass* Class)
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — [ActorClass]
43 Возвращает !ActorClass->IsChildOf(Class)
```

<a id="sym-883982"></a>

## UE::LevelSnapshots::Restorability::Private::Internal::DoesActorHaveSupportedClassForRemoving

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/SnapshotRestorability.cpp, строка 46 · function

```
bool UE::LevelSnapshots::Restorability::Private::Internal::DoesActorHaveSupportedClassForRemoving(const AActor * Actor)
```

AST · строки 46–58

```
48 Объявляет — const TSet<UClass*> UnsupportedClasses = { AWorldSettings::StaticClass(), // Every sublevel creates a world settings. We do not want to be respawning them // Until proper landscape support is implemented, let's completely ignore landscapes to avoid capturing incomplete data ALandscapeProxy::StaticClass(), ALandscapeGizmoActor::StaticClass() };
57 Возвращает Algo::AllOf(UnsupportedClasses, [Actor](UClass *Class) { return !Actor->IsA(Class); })
```

<a id="sym-883983"></a>

## UE::LevelSnapshots::Restorability::Private::Internal::DoesActorHaveSupportedClassForRemoving::__anonba436bec0202

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/SnapshotRestorability.cpp, строка 57 · function

```
UE::LevelSnapshots::Restorability::Private::Internal::DoesActorHaveSupportedClassForRemoving::__anonba436bec0202(UClass *Class)
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — [Actor]
57 Возвращает !Actor->IsA(Class)
```

<a id="sym-883984"></a>

## UE::LevelSnapshots::Restorability::Private::Internal::DoesComponentHaveSupportedClassForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/SnapshotRestorability.cpp, строка 60 · function

```
bool UE::LevelSnapshots::Restorability::Private::Internal::DoesComponentHaveSupportedClassForCapture(const UActorComponent * Component)
```

AST · строки 60–68

```
62 Объявляет — const TSet<UClass*> UnsupportedClasses = { UBillboardComponent::StaticClass(), // Attached to all editor actors > It always has a different name so we will never be able to match it. };
67 Возвращает Algo::AllOf(UnsupportedClasses, [Component](UClass *Class) { return !Component->IsA(Class); })
```

<a id="sym-883985"></a>

## UE::LevelSnapshots::Restorability::Private::Internal::DoesComponentHaveSupportedClassForCapture::__anonba436bec0302

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/SnapshotRestorability.cpp, строка 67 · function

```
UE::LevelSnapshots::Restorability::Private::Internal::DoesComponentHaveSupportedClassForCapture::__anonba436bec0302(UClass *Class)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — [Component]
67 Возвращает !Component->IsA(Class)
```

<a id="sym-883986"></a>

## UE::LevelSnapshots::Restorability::Private::Internal::DoesSubobjecttHaveSupportedClassForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/SnapshotRestorability.cpp, строка 70 · function

```
bool UE::LevelSnapshots::Restorability::Private::Internal::DoesSubobjecttHaveSupportedClassForCapture(const UObject * Subobject)
```

AST · строки 70–79

```
72 Объявляет — const TSet<UClass*> UnsupportedClasses = { UBrushBuilder::StaticClass(), // Does not have state. Referenced by AVolumes, ABrushes, e.g. APostProcessVolume or ALightmassImportanceVolume UNavigationSystemConfig::StaticClass() };
78 Возвращает Algo::AllOf(UnsupportedClasses, [Subobject](UClass *Class) { return !Subobject->IsA(Class); })
```

<a id="sym-883987"></a>

## UE::LevelSnapshots::Restorability::Private::Internal::DoesSubobjecttHaveSupportedClassForCapture::__anonba436bec0402

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/SnapshotRestorability.cpp, строка 78 · function

```
UE::LevelSnapshots::Restorability::Private::Internal::DoesSubobjecttHaveSupportedClassForCapture::__anonba436bec0402(UClass *Class)
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — [Subobject]
78 Возвращает !Subobject->IsA(Class)
```

<a id="sym-883988"></a>

## UE::LevelSnapshots::Restorability::Private::Internal::GetParentComponent

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/SnapshotRestorability.cpp, строка 81 · function

```
USceneComponent * UE::LevelSnapshots::Restorability::Private::Internal::GetParentComponent(const UActorComponent * Component)
```

AST · строки 81–92

```
83 Если (const USceneComponent* AsSceneComponent = Cast<USceneComponent>(Component))
85   Объявляет — const bool bIsParentValid = AsSceneComponent && AsSceneComponent->GetAttachParent() && Component->GetOwner() != nullptr && AsSceneComponent->GetAttachParent()->GetOwner() == Component->GetOwner();
89   Возвращает bIsParentValid ? AsSceneComponent->GetAttachParent() : nullptr
91 Возвращает nullptr
```

<a id="sym-883989"></a>

## UE::LevelSnapshots::Restorability::IsActorDesirableForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/SnapshotRestorability.cpp, строка 95 · function

```
bool UE::LevelSnapshots::Restorability::IsActorDesirableForCapture(const AActor * Actor)
```

Границы Ctags с фрагментами · строки 95–130

```
97 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(IsActorDesirableForCapture)
99 Если (!IsValid(Actor) || !Private::Internal::DoesActorHaveSupportedClass(Actor->GetClass()))
101   Возвращает false
104 Объявляет — bool bSomebodyAllowed = false;
105 Объявляет — const TArray<TSharedRef<ISnapshotRestorabilityOverrider>>& Overrides = UE::LevelSnapshots::Private::FLevelSnapshotsModule::GetInternalModuleInstance().GetOverrides();
106 Перебор — for (const TSharedRef<ISnapshotRestorabilityOverrider>& Override : Overrides)
108   Объявляет — const ISnapshotRestorabilityOverrider::ERestorabilityOverride Result = Override->IsActorDesirableForCapture(Actor);
109   Обновляет bSomebodyAllowed операцией |= с Result == ISnapshotRestorabilityOverrider::ERestorabilityOverride::Allow
110   Если (Result == ISnapshotRestorabilityOverrider::ERestorabilityOverride::Disallow)
112     Возвращает false
116 Если (bSomebodyAllowed)
118   Возвращает true
121 Возвращает !Actor->IsTemplate() // Should never happen, but we never want CDOs && !Actor->HasAnyFlags(RF_Transient) // Don't add transient actors in non-play worlds
			&& Actor->HasAnyFlags(RF_Transactional)				// Non transactional actors are usually modified by some other system, e.g. UChildActorComponent's child actor is not transactional
124 Ветка препроцессора — #if WITH_EDITOR
125   Фрагмент с неоднозначным синтаксисом — && Actor->IsEditable() && Actor->IsListedInSceneOutliner() // Only add actors that are allowed to be selected and drawn in editor && !FActorEditorUtils::IsABuilderBrush(Actor)
129 Операция — ;
```

<a id="sym-883990"></a>

## UE::LevelSnapshots::Restorability::IsActorRestorable

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/SnapshotRestorability.cpp, строка 132 · function

```
bool UE::LevelSnapshots::Restorability::IsActorRestorable(const AActor * Actor)
```

Границы Ctags · строки 132–136

```
134 Объявляет — const bool bIsChildActor = Actor->GetParentComponent() != nullptr;
135 Возвращает !bIsChildActor && IsActorDesirableForCapture(Actor)
```

<a id="sym-883991"></a>

## UE::LevelSnapshots::Restorability::IsComponentDesirableForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/SnapshotRestorability.cpp, строка 138 · function

```
bool UE::LevelSnapshots::Restorability::IsComponentDesirableForCapture(const UActorComponent * Component)
```

Границы Ctags с фрагментами · строки 138–173

```
140 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(IsComponentDesirableForCapture)
142 Если (!IsValid(Component))
144   Возвращает false
147 Объявляет — bool bSomebodyAllowed = false;
148 Объявляет — const TArray<TSharedRef<ISnapshotRestorabilityOverrider>>& Overrides = UE::LevelSnapshots::Private::FLevelSnapshotsModule::GetInternalModuleInstance().GetOverrides();
149 Перебор — for (const TSharedRef<ISnapshotRestorabilityOverrider>& Override : Overrides)
151   Объявляет — const ISnapshotRestorabilityOverrider::ERestorabilityOverride Result = Override->IsComponentDesirableForCapture(Component);
152   Обновляет bSomebodyAllowed операцией |= с Result == ISnapshotRestorabilityOverrider::ERestorabilityOverride::Allow
153   Если (Result == ISnapshotRestorabilityOverrider::ERestorabilityOverride::Disallow)
155     Возвращает false
159 Объявляет — constexpr bool bAllowUserContructionScriptComps = false;
160 Объявляет — const bool bIsAllowed = // Components created in construction script are not supported Component->CreationMethod != EComponentCreationMethod::UserConstructionScript && Private::Internal::DoesComponentHaveSupportedClassForCapture(Component) && !Component->HasAnyFlags(RF_Transient)
165 Ветка препроцессора — #if WITH_EDITORONLY_DATA
169   Фрагмент с неоднозначным синтаксисом — && (Component == Component->GetOwner()->GetRootComponent() || FComponentEditorUtils::CanEditComponentInstance(Component, Private::Internal::GetParentComponent(Component), bAllowUserContructionScriptComps))
171 Операция — ;
172 Возвращает bSomebodyAllowed || bIsAllowed
```

<a id="sym-883992"></a>

## UE::LevelSnapshots::Restorability::IsSubobjectClassDesirableForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/SnapshotRestorability.cpp, строка 175 · function

```
bool UE::LevelSnapshots::Restorability::IsSubobjectClassDesirableForCapture(const UClass * SubobjectClass)
```

Границы Ctags · строки 175–179

```
177 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(IsSubobjectClassDesirableForCapture)
178 Возвращает Private::Internal::DoesSubobjecttHaveSupportedClassForCapture(SubobjectClass) && !UE::LevelSnapshots::Private::FLevelSnapshotsModule::GetInternalModuleInstance().ShouldSkipSubobjectClass(SubobjectClass)
```

<a id="sym-883993"></a>

## UE::LevelSnapshots::Restorability::IsSubobjectDesirableForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/SnapshotRestorability.cpp, строка 181 · function

```
bool UE::LevelSnapshots::Restorability::IsSubobjectDesirableForCapture(const UObject * Subobject)
```

Границы Ctags · строки 181–192

```
183 Вызывает checkf(!Subobject->IsA<UClass>(), TEXT("Do you have a typo in your code?"))
185 Если (const UActorComponent* Component = Cast<UActorComponent>(Subobject))
187   Возвращает IsComponentDesirableForCapture(Component)
190 Возвращает IsSubobjectClassDesirableForCapture(Subobject->GetClass()) && !Subobject->HasAnyFlags(RF_Transient)
```

<a id="sym-883994"></a>

## UE::LevelSnapshots::Restorability::IsPropertyDesirableForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/SnapshotRestorability.cpp, строка 194 · function

```
bool UE::LevelSnapshots::Restorability::IsPropertyDesirableForCapture(const FProperty * Property)
```

Границы Ctags · строки 194–211

```
196 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(IsPropertyDesirableForCapture)
198 Объявляет — const bool bIsExplicitlyIncluded = IsPropertyExplicitlySupportedForCapture(Property);
199 Объявляет — const bool bIsExplicitlyExcluded = IsPropertyExplicitlyUnsupportedForCapture(Property);
202 Объявляет — const uint64 EditablePropertyFlag = CPF_Edit;
203 Объявляет — const bool bIsObjectProperty = CastField<FObjectPropertyBase>(Property) != nullptr;
206 Объявляет — const bool bIsAllowed = !bIsExplicitlyExcluded && (bIsExplicitlyIncluded || !bIsObjectProperty // Legacy / safety reasons: allow all non-object properties || (bIsObjectProperty && Property->HasAnyPropertyFlags(EditablePropertyFlag)));
210 Возвращает bIsAllowed
```

<a id="sym-883995"></a>

## UE::LevelSnapshots::Restorability::IsPropertyExplicitlyUnsupportedForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/SnapshotRestorability.cpp, строка 213 · function

```
bool UE::LevelSnapshots::Restorability::IsPropertyExplicitlyUnsupportedForCapture(const FProperty * Property)
```

Границы Ctags · строки 213–217

```
215 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(IsPropertyExplicitlyUnsupportedForCapture)
216 Возвращает LevelSnapshots::Private::FLevelSnapshotsModule::GetInternalModuleInstance().IsPropertyExplicitlyUnsupported(Property)
```

<a id="sym-883996"></a>

## UE::LevelSnapshots::Restorability::IsPropertyExplicitlySupportedForCapture

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/SnapshotRestorability.cpp, строка 219 · function

```
bool UE::LevelSnapshots::Restorability::IsPropertyExplicitlySupportedForCapture(const FProperty * Property)
```

Границы Ctags · строки 219–223

```
221 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(IsPropertyExplicitlySupportedForCapture)
222 Возвращает LevelSnapshots::Private::FLevelSnapshotsModule::GetInternalModuleInstance().IsPropertyExplicitlySupported(Property)
```

<a id="sym-883997"></a>

## UE::LevelSnapshots::Restorability::ShouldConsiderMatchedActorForRestoration

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/SnapshotRestorability.cpp, строка 225 · function

```
bool UE::LevelSnapshots::Restorability::ShouldConsiderMatchedActorForRestoration(const FCanModifyMatchedActorParams & Params,FText * ExclusionReason)
```

Границы Ctags · строки 225–228

```
227 Возвращает LevelSnapshots::Private::FLevelSnapshotsModule::GetInternalModuleInstance().CanModifyMatchedActor(Params, ExclusionReason)
```

<a id="sym-883998"></a>

## UE::LevelSnapshots::Restorability::ShouldConsiderRemovedActorForRecreation

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/SnapshotRestorability.cpp, строка 230 · function

```
bool UE::LevelSnapshots::Restorability::ShouldConsiderRemovedActorForRecreation(const FCanRecreateActorParams & Params,FText * ExclusionReason)
```

Границы Ctags · строки 230–242

```
235 Объявляет — const bool bTransacts = (Params.ObjectFlags& RF_Transactional) != 0;
236 Объявляет — const bool bWereFlagsSaved = Params.ObjectFlags != 0 // Objects usually have at least one flag so if it's 0 then it is very likely the flags were not saved... // ... support for saving flags was added some time before ClassArchetypeRefactor. We check against ClassArchetypeRefactor for the unlikely case that in the future an object really has no flags. || Params.WorldData.SnapshotVersionInfo.GetSnapshotCustomVersion() >= FSnapshotCustomVersion::ClassArchetypeRefactor;
240 Возвращает (bTransacts || !bWereFlagsSaved) && LevelSnapshots::Private::FLevelSnapshotsModule::GetInternalModuleInstance().CanRecreateActor(Params, ExclusionReason)
```

<a id="sym-883999"></a>

## UE::LevelSnapshots::Restorability::ShouldConsiderNewActorForRemoval

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/SnapshotRestorability.cpp, строка 244 · function

```
bool UE::LevelSnapshots::Restorability::ShouldConsiderNewActorForRemoval(const AActor * Actor,FText * ExclusionReason)
```

Границы Ctags · строки 244–249

```
246 Возвращает Private::Internal::DoesActorHaveSupportedClassForRemoving(Actor) && IsActorDesirableForCapture(Actor) && LevelSnapshots::Private::FLevelSnapshotsModule::GetInternalModuleInstance().CanDeleteActor(Actor, ExclusionReason)
```

<a id="sym-884000"></a>

## UE::LevelSnapshots::Restorability::IsRestorableProperty

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/Private/SpecialSupport/SnapshotRestorability.cpp, строка 251 · function

```
bool UE::LevelSnapshots::Restorability::IsRestorableProperty(const FProperty * LeafProperty)
```

Границы Ctags · строки 251–273

```
253 Объявляет — using namespace UE::LevelSnapshots::Private;
254 Вызывает SCOPED_SNAPSHOT_CORE_TRACE(IsRestorableProperty)
257 Объявляет — const uint64 UnsavedProperties = CPF_Deprecated | CPF_Transient;
259 Объявляет — const int64 UneditableFlags = CPF_DisableEditOnInstance;
263 Объявляет — const uint64 RequiredFlags = CPF_Edit;
265 Объявляет — FLevelSnapshotsModule& Module = FLevelSnapshotsModule::GetInternalModuleInstance();
266 Объявляет — const bool bIsExplicitlyIncluded = Module.IsPropertyExplicitlySupported(LeafProperty);
267 Объявляет — const bool bIsExplicitlyExcluded = Module.IsPropertyExplicitlyUnsupported(LeafProperty);
268 Объявляет — const bool bPassesDefaultChecks = !LeafProperty->HasAnyPropertyFlags(UnsavedProperties | UneditableFlags) && LeafProperty->HasAllPropertyFlags(RequiredFlags);
272 Возвращает bIsExplicitlyIncluded || (!bIsExplicitlyExcluded && bPassesDefaultChecks)
```

